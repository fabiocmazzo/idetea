//! Um plugin visto pela IDE: uma extensão como as de dentro, com o painel desenhado pelo `tea-declarative-ui`.

use std::path::{Path, PathBuf};
use std::time::Duration;

use iced::futures::channel::mpsc;
use iced::widget::{column, text};
use iced::{Element, Fill, Subscription, Task, Theme};
use tea_core::icons::Icon;
use tea_core::{Context, CoreEvent, Extension, PanelId};
use tea_declarative_ui::{Document, Limits, Media, MediaLimits, Rendered, State, UiMessage};

use crate::manifest::Manifest;
use crate::process;
use crate::runtime::{Event, HostRequest, Instance, RunOutput, UiAction};

#[derive(Debug, Clone)]
pub enum Message {
    Ui(UiMessage),
    /// Terminou um `host.run`. `counted`: ocupava uma das vagas (os recusados não ocupam).
    RunDone(RunOutput, bool),
    CheckMedia,
    MediaReloaded(u64, Box<Media>),
}

pub struct PluginExtension {
    /// `&'static` como o das extensões de dentro: o texto vive até o fim do programa (um por plugin).
    id: &'static str,
    panel: Option<PanelId>,
    manifest: Option<Manifest>,
    dir: PathBuf,
    root: PathBuf,
    instance: Option<Instance>,
    doc: Option<Result<Document, String>>,
    state: State,
    /// Por que o plugin está desligado (manifesto ruim, erro ao carregar, trap, prazo estourado).
    failed: Option<String>,
    /// `host.run` em andamento.
    running: usize,
    /// Tema da IDE (cores do Markdown).
    theme: Option<Theme>,
    /// O Markdown do painel, já lido.
    rendered: Rendered,
    media: Media,
    panel_revision: u64,
    media_loading: bool,
}

fn leak(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

impl PluginExtension {
    /// Plugin na pasta `dir` (o manifesto já lido, ou o erro dele).
    pub fn new(dir: &Path, manifest: Result<Manifest, String>) -> Self {
        let folder = dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let (id, manifest, failed) = match manifest {
            Ok(m) => (m.id.clone(), Some(m), None),
            Err(e) => (folder, None, Some(e)),
        };
        let panel = manifest.as_ref().and_then(|m| m.panel.as_ref()).map(|_| PanelId(leak(format!("plugin.{id}"))));
        Self {
            id: leak(id),
            panel,
            manifest,
            dir: dir.to_path_buf(),
            root: PathBuf::new(),
            instance: None,
            doc: None,
            state: State::default(),
            failed,
            running: 0,
            theme: None,
            rendered: Rendered::default(),
            media: Media::default(),
            panel_revision: 0,
            media_loading: false,
        }
    }

    fn name(&self) -> &str {
        self.manifest.as_ref().map_or(self.id, |m| m.name.as_str())
    }

    /// O plugin falhou: desliga e avisa. A instância não é mais usada (pode ter ficado num estado ruim).
    fn fail(&mut self, error: String, ctx: &mut Context) {
        ctx.notify(fl!("plugin-failed", name = self.name().to_string(), error = error.clone()));
        self.instance = None;
        self.failed = Some(error);
    }

    /// `[plugins.<id>]` do config (global + projeto) em JSON; `{}` sem nada.
    fn read_config(&self) -> String {
        let global = tea_core::config::global_config_path();
        let project = tea_core::config::project_config_path(&self.root);
        let config = tea_core::config::Config::load(global.as_deref(), Some(&project));
        config.plugins.get(self.id).and_then(|t| serde_json::to_string(t).ok()).unwrap_or_else(|| "{}".into())
    }

    /// Começa um `host.run` numa thread; o resultado volta como [`Message::RunDone`].
    fn start_run(&mut self, id: u32, command: crate::runtime::Command) -> Task<Message> {
        if self.running >= process::MAX_RUNNING {
            let out = process::refused(id, fl!("plugin-run-busy", max = process::MAX_RUNNING));
            return Task::done(Message::RunDone(out, false));
        }
        self.running += 1;
        log(self.id, &format!("rodando {} {:?}", command.program, command.args));
        let (tx, rx) = iced::futures::channel::oneshot::channel();
        let root = self.root.clone();
        std::thread::spawn(move || {
            let _ = tx.send(process::run(&root, id, &command));
        });
        Task::perform(rx, move |out| {
            Message::RunDone(out.unwrap_or_else(|_| process::refused(id, "thread".into())), true)
        })
    }

    fn apply(&mut self, result: Result<Vec<HostRequest>, String>, ctx: &mut Context) -> Task<Message> {
        let requests = match result {
            Ok(r) => r,
            Err(e) => {
                self.fail(e, ctx);
                return Task::none();
            }
        };
        let mut tasks = Vec::new();
        for r in requests {
            match r {
                HostRequest::Notify(t) => ctx.notify(format!("{}: {t}", self.name())),
                HostRequest::RegisterCommand { id, title } => {
                    if id.strip_prefix(self.id).is_some_and(|rest| rest.starts_with('.')) {
                        ctx.register_command(id, title);
                    } else {
                        log(self.id, &fl!("plugin-command-prefix", id = id, prefix = self.id));
                    }
                }
                HostRequest::OpenFile { path, line, column } => {
                    tea_declarative_ui::open_file(&self.root, &path, line.into(), column.into(), ctx);
                }
                HostRequest::SetPanel(json) => {
                    self.panel_revision += 1;
                    self.media_loading = false;
                    let doc = tea_declarative_ui::parse(json.as_bytes(), &Limits::default());
                    // Imagens e sprites vêm da pasta do projeto, com os mesmos limites da UI dos agentes.
                    self.media = match &doc {
                        Ok(d) => Media::load(&self.root, d, &MediaLimits::default()),
                        Err(_) => Default::default(),
                    };
                    if let Ok(d) = &doc {
                        self.rendered = Rendered::new(d);
                        match &self.doc {
                            Some(Ok(_)) => self.state.apply(d),
                            _ => self.state = State::new(d),
                        }
                    }
                    self.doc = Some(doc);
                }
                HostRequest::ShowPanel => {
                    if let Some(panel) = self.panel {
                        ctx.show_panel(panel);
                    }
                }
                HostRequest::Log(t) => log(self.id, &t),
                HostRequest::Run { id, command } => tasks.push(self.start_run(id, command)),
                HostRequest::RunTooBig(id) => {
                    tasks.push(Task::done(Message::RunDone(process::refused(id, fl!("plugin-run-too-big")), false)));
                }
            }
        }
        Task::batch(tasks)
    }

    /// Manda um evento ao plugin (se ele estiver ligado).
    fn send(&mut self, event: &Event, ctx: &mut Context) -> Task<Message> {
        let Some(instance) = &mut self.instance else { return Task::none() };
        let result = instance.on_event(event);
        self.apply(result, ctx)
    }

    fn check_media(&mut self) -> Task<Message> {
        let Some(Ok(doc)) = &self.doc else { return Task::none() };
        if self.media_loading || !doc.image_paths().iter().any(|path| {
            let stamp = std::fs::symlink_metadata(self.root.join(path)).ok().map(|m| (m.len(), m.modified().ok()));
            stamp != self.media.file(path)
        }) {
            return Task::none();
        }
        self.media_loading = true;
        let (root, doc, revision) = (self.root.clone(), doc.clone(), self.panel_revision);
        Task::perform(async move { Media::load(&root, &doc, &MediaLimits::default()) },
            move |media| Message::MediaReloaded(revision, Box::new(media)))
    }

    fn relative(&self, path: &Path) -> String {
        path.strip_prefix(&self.root).unwrap_or(path).to_string_lossy().into_owned()
    }
}

fn log(id: &str, text: &str) {
    if std::env::var_os("IDETEA_PLUGIN_LOG").is_some() {
        eprintln!("[plugin {id}] {text}");
    }
}

fn media_ticks() -> mpsc::UnboundedReceiver<Message> {
    let (tx, rx) = mpsc::unbounded();
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_secs(1));
        if tx.unbounded_send(Message::CheckMedia).is_err() {
            break;
        }
    });
    rx
}

impl Extension for PluginExtension {
    type Message = Message;

    fn id(&self) -> &'static str {
        self.id
    }

    fn activate(&mut self, ctx: &mut Context) -> Task<Message> {
        self.root = ctx.root().to_path_buf();
        if let (Some(panel), Some(m)) = (self.panel, &self.manifest) {
            let title = m.panel.as_ref().map(|p| p.title.clone()).unwrap_or_default();
            ctx.register_panel_hidden(panel, title, m.slot());
            ctx.panel_icon(panel, Icon::Preview);
        }
        if let Some(e) = self.failed.clone() {
            ctx.notify(fl!("plugin-failed", name = self.name().to_string(), error = e));
            return Task::none();
        }
        let Some(m) = &self.manifest else { return Task::none() };
        match Instance::load(&m.wasm_path(&self.dir), &self.root) {
            Ok(mut instance) => {
                log(self.id, &format!("carregado em {:?}", instance.load_time));
                instance.set_config(self.read_config());
                let result = instance.activate();
                self.instance = Some(instance);
                return self.apply(result, ctx);
            }
            Err(e) => self.fail(e, ctx),
        }
        Task::none()
    }

    fn on_command(&mut self, command: &str, ctx: &mut Context) -> Task<Message> {
        let Some(instance) = &mut self.instance else { return Task::none() };
        let result = instance.on_command(command);
        self.apply(result, ctx)
    }

    fn on_event(&mut self, event: &CoreEvent, ctx: &mut Context) -> Task<Message> {
        let event = match event {
            CoreEvent::Appearance { theme, .. } => {
                self.theme = Some(theme.clone());
                return Task::none();
            }
            CoreEvent::FileSaved(p) => Event::FileSaved(self.relative(p)),
            CoreEvent::ActiveFileChanged(p) => Event::ActiveFile(p.as_deref().map(|p| self.relative(p))),
            CoreEvent::ConfigReloaded => {
                let config = self.read_config();
                if let Some(instance) = &mut self.instance {
                    instance.set_config(config);
                }
                Event::ConfigChanged
            }
            _ => return Task::none(),
        };
        self.send(&event, ctx)
    }

    fn update(&mut self, message: Message, ctx: &mut Context) -> Task<Message> {
        match message {
            Message::Ui(UiMessage::Set { path, value }) => self.state.set(&path, value),
            Message::Ui(UiMessage::Open { path, line, column }) => {
                tea_declarative_ui::open_file(&self.root, &path, line, column, ctx);
            }
            Message::Ui(UiMessage::Link(url)) => tea_declarative_ui::follow(&url, &self.root, ctx),
            Message::Ui(UiMessage::Copy(code)) => return tea_declarative_ui::copy(code, ctx),
            // O painel de plugin não mostra o comentário nem os anexos.
            Message::Ui(UiMessage::Comment(_) | UiMessage::AttachScreenshot | UiMessage::AttachFile | UiMessage::RemoveAttachment(_)) => {}
            Message::Ui(UiMessage::ToggleSelect) => self.rendered.toggle_select(),
            Message::Ui(UiMessage::SelectText(id, action)) => self.rendered.act(&id, action),
            // Nem toca som, nem anima (o sprite fica no primeiro quadro).
            Message::Ui(UiMessage::Play(_) | UiMessage::Stop | UiMessage::SpritePause(_) | UiMessage::SpriteStep(_) | UiMessage::Shown { .. }) => {}
            Message::Ui(UiMessage::Press(source)) => {
                let Some(Ok(doc)) = &self.doc else { return Task::none() };
                let Some((name, values)) = self.state.press(doc, &source) else { return Task::none() };
                let values = serde_json::to_string(&values).unwrap_or_else(|_| "{}".into());
                let Some(instance) = &mut self.instance else { return Task::none() };
                let result = instance.on_action(&UiAction { name, source, values });
                return self.apply(result, ctx);
            }
            Message::CheckMedia => return self.check_media(),
            Message::MediaReloaded(revision, media) => {
                if revision == self.panel_revision {
                    self.media = *media;
                    self.media_loading = false;
                }
            }
            Message::RunDone(out, counted) => {
                if counted {
                    self.running = self.running.saturating_sub(1);
                }
                log(self.id, &format!("run {} terminou: {:?} {:?}", out.id, out.status, out.error));
                return self.send(&Event::RunFinished(out), ctx);
            }
        }
        Task::none()
    }

    fn subscription(&self) -> Subscription<Message> {
        if matches!(&self.doc, Some(Ok(doc)) if !doc.image_paths().is_empty()) {
            Subscription::run(media_ticks)
        } else {
            Subscription::none()
        }
    }

    fn view(&self, _panel: PanelId) -> Element<'_, Message> {
        let mut out = column![].spacing(12).padding(12).width(Fill);
        if let Some(e) = &self.failed {
            out = out.push(text(fl!("plugin-off", error = e.clone())).size(13).style(text::danger).width(Fill));
        }
        match &self.doc {
            Some(Ok(doc)) => {
                if let Some(title) = &doc.title {
                    out = out.push(text(title).size(16));
                }
                for w in &doc.warnings {
                    out = out.push(text(w).size(12).style(text::warning).width(Fill));
                }
                let theme = self.theme.clone().unwrap_or(Theme::Dark);
                // Imagens e o primeiro quadro dos sprites aparecem; som e animação seguem sem suporte (`Playback::unsupported`).
                out = out.push(
                    tea_declarative_ui::view(doc, &self.state, &self.rendered, &self.media, &tea_declarative_ui::Playback::unsupported(), &theme, false).map(Message::Ui),
                );
            }
            Some(Err(e)) => {
                out = out.push(text(fl!("plugin-bad-panel", error = e.clone())).size(13).style(text::danger).width(Fill));
            }
            None => {}
        }
        tea_core::style::scrollable(out).height(Fill).into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced_test::simulator;

    fn messages(ext: &PluginExtension, click: &str) -> Vec<Message> {
        let mut ui = simulator(ext.view(ext.panel.unwrap()));
        ui.click(click).unwrap();
        ui.into_messages().collect()
    }

    fn shows(ext: &PluginExtension, label: &str) -> bool {
        simulator(ext.view(ext.panel.unwrap())).find(label).is_ok()
    }

    #[test]
    fn installed_plugin_works_as_an_extension() {
        let Some(wasm) = crate::runtime::tests::example_wasm() else { return };
        let base = std::env::temp_dir().join(format!("idetea-plugins-{}", std::process::id()));
        let dir = base.join("plugins/contador");
        let project = base.join("projeto");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::create_dir_all(&project).unwrap();
        let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/plugins/contador/plugin.toml");
        std::fs::copy(example, dir.join("plugin.toml")).unwrap();
        std::fs::copy(&wasm, dir.join("contador.wasm")).unwrap();

        assert!(crate::discover(&base.join("plugins"), &["contador"])[0].failed.is_some(), "id já usado");
        let mut ext = crate::discover(&base.join("plugins"), &["git"]).remove(0);
        let mut ctx = Context::new(&project, None);
        let _ = ext.activate(&mut ctx);
        assert!(ext.failed.is_none(), "{:?}", ext.failed);
        let requests = ctx.into_requests();
        assert!(requests.iter().any(|r| matches!(r, tea_core::Request::RegisterCommand { id, .. } if id == "contador.zerar")));
        assert!(shows(&ext, "Valor: 0"));

        for m in messages(&ext, "+1") {
            let _ = ext.update(m, &mut Context::new(&project, None));
        }
        assert!(shows(&ext, "Valor: 1"), "o clique foi ao plugin e o painel voltou");

        // `host.run`: o resultado chega como mensagem e volta ao plugin, que mostra no painel.
        let _ = ext.on_command("contador.rodar", &mut Context::new(&project, None));
        assert_eq!(ext.running, 1);
        let out = RunOutput { id: 1, status: Some(0), stdout: "M src/main.rs\n".into(), stderr: String::new(), error: None };
        let _ = ext.update(Message::RunDone(out, true), &mut Context::new(&project, None));
        assert_eq!(ext.running, 0);
        assert!(shows(&ext, "M src/main.rs"));

        // Plugin preso: desligado, com o motivo no painel; a IDE segue.
        let mut ctx = Context::new(&project, None);
        let _ = ext.on_command("contador.travar", &mut ctx);
        assert!(ext.failed.is_some() && ext.instance.is_none());
        assert!(ctx.into_requests().iter().any(|r| matches!(r, tea_core::Request::Notify(_))));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn panel_images_are_loaded_from_the_project() {
        let project = std::env::temp_dir().join(format!("idetea-plugins-media-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&project);
        std::fs::create_dir_all(&project).unwrap();
        // PNG de 1x1 pixel.
        let png: &[u8] = &[
            0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52, 0x00, 0x00, 0x00, 0x01,
            0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1f, 0x15, 0xc4, 0x89, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x44, 0x41,
            0x54, 0x78, 0x9c, 0x63, 0xf8, 0xcf, 0xc0, 0xf0, 0x1f, 0x00, 0x05, 0x00, 0x01, 0xff, 0x89, 0x99, 0x3d, 0x1d, 0x00, 0x00,
            0x00, 0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
        ];
        std::fs::write(project.join("a.png"), png).unwrap();
        let panel = |path: &str| {
            let doc = serde_json::json!({
                "format": "idetea-ui", "version": 1,
                "components": [
                    { "id": "i", "component": "image", "path": path },
                    { "id": "t", "component": "text", "text": "resto do painel" }
                ]
            });
            HostRequest::SetPanel(doc.to_string())
        };

        let mut ext = PluginExtension::new(&project.join("p"), Err("sem manifesto".into()));
        ext.panel = Some(PanelId("plugin.teste"));
        ext.root = project.clone();
        let mut ctx = Context::new(&project, None);

        let _ = ext.apply(Ok(vec![panel("a.png")]), &mut ctx);
        assert!(matches!(ext.media.picture("a.png"), Some(Ok(_))), "a imagem sob a raiz do projeto foi lida");
        assert!(!shows(&ext, "a.png: loading…"), "sem o aviso de mídia vazia");
        assert!(shows(&ext, "resto do painel"));

        assert_eq!(iced::advanced::subscription::into_recipes(ext.subscription()).len(), 1);
        assert_eq!(ext.update(Message::CheckMedia, &mut ctx).units(), 0);

        std::fs::write(project.join("a.png"), b"changing").unwrap();
        assert_ne!(ext.update(Message::CheckMedia, &mut ctx).units(), 0);
        assert_eq!(ext.update(Message::CheckMedia, &mut ctx).units(), 0);
        let Some(Ok(doc)) = &ext.doc else { panic!("painel inválido") };
        let reloaded = Media::load(&project, doc, &MediaLimits::default());
        let revision = ext.panel_revision;
        let _ = ext.update(Message::MediaReloaded(revision, Box::new(reloaded.clone())), &mut ctx);
        assert!(matches!(ext.media.picture("a.png"), Some(Err(_))));
        assert_eq!(ext.update(Message::CheckMedia, &mut ctx).units(), 0);

        // Arquivo que falta: o erro no lugar da imagem, o resto do painel segue.
        let _ = ext.apply(Ok(vec![panel("falta.png")]), &mut ctx);
        assert!(matches!(ext.media.picture("falta.png"), Some(Err(_))));
        assert!(!shows(&ext, "falta.png: loading…"));
        assert!(shows(&ext, "resto do painel"));

        // Documento inválido: a mídia anterior é descartada.
        let _ = ext.apply(Ok(vec![HostRequest::SetPanel("{".into())]), &mut ctx);
        assert!(ext.media.picture("falta.png").is_none());
        let _ = ext.update(Message::MediaReloaded(revision, Box::new(reloaded)), &mut ctx);
        assert!(ext.media.picture("a.png").is_none());
        let text_panel = r#"{"format":"idetea-ui","version":1,"components":[{"id":"t","component":"text","text":"resto do painel"}]}"#;
        let _ = ext.apply(Ok(vec![HostRequest::SetPanel(text_panel.into())]), &mut ctx);
        assert!(iced::advanced::subscription::into_recipes(ext.subscription()).is_empty());
        let _ = std::fs::remove_dir_all(&project);
    }
}
