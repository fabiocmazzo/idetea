use super::*;
use connection::Tls;
use form::{Field, Msg};
use iced_test::simulator;
use tea_core::Request;

fn ext(name: &str) -> DatabaseExtension {
    let dir = std::env::temp_dir().join(format!("idetea-banco-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    DatabaseExtension { store: Store::new(dir.join("connections.toml")), ..DatabaseExtension::default() }
}

/// Uma mensagem, e os pedidos que ela fez ao app.
fn send(e: &mut DatabaseExtension, m: Message) -> Vec<Request> {
    let mut ctx = Context::new(std::path::Path::new("/p"), None);
    let _ = e.update(m, &mut ctx);
    ctx.into_requests()
}

fn edit(e: &mut DatabaseExtension, field: Field, s: &str) {
    send(e, Message::Form(Msg::Edit(field, s.into())));
}

fn opened(r: &[Request]) -> bool {
    r.iter().any(|r| matches!(r, Request::EditorTab(t) if t.key == FORM_TAB && t.focus))
}

fn closed(r: &[Request]) -> bool {
    r.iter().any(|r| matches!(r, Request::CloseEditorTab { key: FORM_TAB }))
}

fn asked(r: &[Request]) -> bool {
    r.iter().any(|r| matches!(r, Request::Dialog(_)))
}

fn sqlite(name: &str) -> Connection {
    Connection { name: name.into(), kind: Kind::Sqlite, path: "/tmp/x.db".into(), ..Connection::default() }
}

#[test]
fn a_new_connection_is_saved() {
    let mut e = ext("nova");
    assert!(simulator(e.view(PANEL)).find("Nenhuma conexão ainda.").is_ok());
    assert!(opened(&send(&mut e, Message::New)));
    send(&mut e, Message::Form(Msg::Kind(Kind::Sqlite)));
    send(&mut e, Message::Form(Msg::Save));
    {
        let mut ui = simulator(e.tab_view(FORM_TAB).unwrap());
        assert!(ui.find("Preencha este campo.").is_ok() && ui.find("Confira os campos marcados.").is_ok());
    }
    edit(&mut e, Field::Name, " loja ");
    edit(&mut e, Field::Path, "/tmp/loja.db");
    send(&mut e, Message::Form(Msg::Save));
    let run = e.run;
    let (c, old) = (e.form.as_ref().unwrap().connection(), None);
    let result = save(&e.store, old, &c, &Secret::default());
    let r = send(&mut e, Message::Saved { run, result });
    assert!(closed(&r) && e.form.is_none());
    assert!(simulator(e.view(PANEL)).find("loja").is_ok());
    assert!(e.list[0].read_only);
}

#[test]
fn names_do_not_repeat() {
    let mut e = ext("nomes");
    e.store.save(None, &sqlite("a")).unwrap();
    e.store.save(None, &sqlite("b")).unwrap();
    e.reload();
    send(&mut e, Message::Edit("a".into()));
    edit(&mut e, Field::Name, "b");
    send(&mut e, Message::Form(Msg::Save));
    assert!(simulator(e.tab_view(FORM_TAB).unwrap()).find("Já existe uma conexão com este nome.").is_ok());
    // O próprio nome pode.
    let mut f = Form::edit(sqlite("a"));
    assert!(f.check(&["a".into(), "b".into()]));
    assert_eq!(e.copy_of("a").unwrap().connection().name, "a (cópia)");
}

#[test]
fn typed_changes_are_not_lost() {
    let mut e = ext("mudou");
    e.store.save(None, &sqlite("a")).unwrap();
    e.reload();
    // Sem mudar nada, fecha direto.
    send(&mut e, Message::New);
    assert!(closed(&send(&mut e, Message::Form(Msg::Cancel))));
    send(&mut e, Message::New);
    edit(&mut e, Field::Name, "x");
    assert!(asked(&send(&mut e, Message::Form(Msg::Cancel))));
    assert!(asked(&send(&mut e, Message::Edit("a".into()))));
    // Pedir "nova" de novo só volta a ela.
    let r = send(&mut e, Message::New);
    assert!(opened(&r) && !asked(&r));
    assert_eq!(e.form.as_ref().unwrap().connection().name, "x");
    let mut ctx = Context::new(std::path::Path::new("/p"), None);
    let _ = e.on_event(&CoreEvent::EditorTabClose { key: FORM_TAB }, &mut ctx);
    assert!(asked(&ctx.into_requests()) && e.form.is_some());
    assert!(closed(&send(&mut e, Message::Discard(None))));
}

#[test]
fn the_url_fills_and_leaves_the_screen() {
    let mut f = Form::new();
    let _ = f.update(Msg::PasteUrl("postgres://ana:segredo@db.exemplo.com/loja".into()));
    let c = f.connection();
    assert_eq!((c.name.as_str(), c.host.as_str(), c.tls, f.password().reveal()), ("loja", "db.exemplo.com", Tls::Verify, "segredo"));
    assert!(!format!("{f:?}").contains("segredo"));
    let _ = f.update(Msg::PasteUrl("isto não é".into()));
    assert!(simulator(f.view()).find("Não é uma URL de banco. Exemplo: postgres://ana@localhost/loja").is_ok());
    assert_eq!(f.connection(), c, "uma URL errada não apaga nada");
}

#[test]
fn tls_follows_the_address_until_chosen() {
    let mut f = Form::new();
    assert_eq!(f.connection().tls, Tls::Off);
    let _ = f.update(Msg::Edit(Field::Host, "db.exemplo.com".into()));
    assert_eq!(f.connection().tls, Tls::Verify);
    let _ = f.update(Msg::Tls(Tls::Unverified));
    let _ = f.update(Msg::Edit(Field::Host, "outro.exemplo.com".into()));
    assert_eq!(f.connection().tls, Tls::Unverified);
}

#[test]
fn an_old_test_is_ignored() {
    let mut e = ext("teste");
    send(&mut e, Message::New);
    edit(&mut e, Field::User, "ana");
    let ok = Ok(Tested { version: "PostgreSQL 16".into(), took: std::time::Duration::from_millis(12) });
    e.form.as_mut().unwrap().testing(7);
    edit(&mut e, Field::User, "bia");
    send(&mut e, Message::Form(Msg::Tested(7, ok.clone())));
    let line = "Conectou: PostgreSQL 16 (12 ms)";
    assert!(simulator(e.tab_view(FORM_TAB).unwrap()).find(line).is_err(), "o teste era de outro usuário");
    e.form.as_mut().unwrap().testing(8);
    send(&mut e, Message::Form(Msg::Tested(8, ok)));
    assert!(simulator(e.tab_view(FORM_TAB).unwrap()).find(line).is_ok());
}

#[test]
fn the_stored_password_hint_follows_the_server() {
    let c = Connection { name: "a".into(), host: "um".into(), user: "ana".into(), ..Connection::default() };
    let mut f = Form::edit(c);
    assert!(f.has_stored_password());
    let _ = f.update(Msg::Edit(Field::Host, "outro".into()));
    assert!(!f.has_stored_password(), "a senha de um servidor não vai para outro");
}

// ---- Rodar SQL e a árvore ----------------------------------------------------

/// Uma extensão com estas conexões salvas.
fn with(name: &str, list: &[Connection]) -> DatabaseExtension {
    let mut e = ext(name);
    for c in list {
        e.store.save(None, c).unwrap();
    }
    e.reload();
    e
}

fn editor(path: Option<&str>, text: &str, selection: Option<&str>) -> EditorText {
    EditorText { path: path.map(Into::into), text: text.into(), line: 1, column: 1, selection: selection.map(Into::into) }
}

fn run_text(e: &mut DatabaseExtension, text: EditorText) -> Vec<Request> {
    let mut ctx = Context::new(std::path::Path::new("/p"), None);
    let _ = e.on_event(&CoreEvent::EditorText(text), &mut ctx);
    ctx.into_requests()
}

fn notes(r: &[Request]) -> Vec<&str> {
    r.iter().filter_map(|r| if let Request::Notify(n) = r { Some(n.as_str()) } else { None }).collect()
}

/// Liga o processo `link` a um host de mentira, que só fica vivo. As respostas, o teste inventa.
#[cfg(unix)]
fn attach(e: &mut DatabaseExtension, i: usize) -> u64 {
    let mut cmd = std::process::Command::new("/bin/sh");
    cmd.args(["-c", "cat >/dev/null"]);
    let opened = Session::open(cmd, &json!({ "op": "connect" }));
    let _ = e.attach(i, opened);
    e.links[i].id
}

#[cfg(unix)]
fn reply(e: &mut DatabaseExtension, link: u64, id: u64, reply: Reply) -> Vec<Request> {
    send(e, Message::Host { link, event: Event::Reply(id, reply) })
}

#[cfg(unix)]
fn page(rows: &[&str], more: bool) -> Reply {
    let column = session::Column { name: "nome".into(), kind: Some("text".into()) };
    let rows = rows.iter().map(|r| vec![Some(r.to_string())]).collect();
    Reply::Page(std::sync::Arc::new(session::Page { columns: Some(vec![column]), rows, more, ..Default::default() }))
}

#[test]
fn the_file_chooses_the_connection_once() {
    let mut e = with("escolha", &[sqlite("a"), sqlite("b")]);
    let r = run_text(&mut e, editor(Some("/p/x.sql"), "select 1", None));
    assert!(r.iter().any(|r| matches!(r, Request::Pick(p) if p.items.len() == 2)) && e.results.is_empty());
    send(&mut e, Message::LinkAndRun { name: "b".into(), editor: editor(Some("/p/x.sql"), "select 1", None) });
    assert_eq!(e.results[0].connection, "b");
    assert_eq!(e.connection_for(Some(Path::new("/p/x.sql"))).unwrap().name, "b");
    assert!(e.connection_for(Some(Path::new("/p/y.sql"))).is_none());
    // Com uma só, não há o que perguntar.
    let mut e = with("unica", &[sqlite("a")]);
    run_text(&mut e, editor(Some("/p/x.sql"), "select 1", None));
    assert_eq!(e.results[0].connection, "a");
}

#[test]
fn nothing_runs_without_a_statement() {
    let mut e = with("nada", &[sqlite("a")]);
    assert_eq!(notes(&run_text(&mut e, editor(Some("/p/x.sql"), "\n-- nada", None))), ["Ponha o cursor numa instrução SQL, ou selecione uma."]);
    assert_eq!(notes(&run_text(&mut e, editor(Some("/p/x.rs"), "fn main() {}", None))), ["Abra um arquivo .sql, ou selecione o SQL a rodar."]);
    assert!(e.results.is_empty());
    run_text(&mut e, editor(Some("/p/x.rs"), "let q = \"select 1\";", Some("select 1")));
    assert_eq!(e.results.len(), 1, "uma seleção vale em qualquer arquivo");
}

#[test]
fn writing_asks_first() {
    let mut e = with("escrita", &[Connection { read_only: false, ..sqlite("a") }]);
    assert!(asked(&run_text(&mut e, editor(None, "delete from loja", None))) && e.results.is_empty());
    assert!(!asked(&run_text(&mut e, editor(None, "delete from loja where id = 1", None))) && e.results.len() == 1);
    // Em somente leitura o banco recusa: não há o que perguntar.
    let mut e = with("leitura", &[sqlite("a")]);
    assert!(!asked(&run_text(&mut e, editor(None, "drop table loja", None))) && e.results.len() == 1);
}

#[cfg(unix)]
#[test]
fn a_query_shows_its_rows_and_asks_for_more() {
    let mut e = with("paginas", &[sqlite("a")]);
    run_text(&mut e, editor(None, "select nome from loja", None));
    let link = attach(&mut e, 0);
    let query = e.results[0].query.expect("o pedido foi mandado");
    reply(&mut e, link, query, page(&["ana"], true));
    {
        let mut ui = simulator(e.view(RESULTS));
        assert!(ui.find("ana").is_ok() && ui.find("Mais 500 linhas").is_ok());
    }
    send(&mut e, Message::Result("a".into(), results::Msg::More));
    assert!(e.results[0].busy());
    reply(&mut e, link, query + 1, page(&["bia"], false));
    let mut ui = simulator(e.view(RESULTS));
    assert!(ui.find("ana").is_ok() && ui.find("bia").is_ok() && ui.find("Mais 500 linhas").is_err());
}

#[cfg(unix)]
#[test]
fn a_dropped_connection_is_opened_again() {
    let mut e = with("caiu", &[sqlite("a")]);
    run_text(&mut e, editor(None, "select 1", None));
    let link = attach(&mut e, 0);
    let query = e.results[0].query.unwrap();
    reply(&mut e, link, query, Reply::Failed(Problem::Code(codes::LOST.into())));
    assert!(e.links.is_empty() && !e.results[0].busy());
    assert!(simulator(e.view(RESULTS)).find("A conexão com o servidor caiu. Tente de novo para reconectar.").is_ok());
    run_text(&mut e, editor(None, "select 1", None));
    assert_eq!(e.links.len(), 1);
    // Uma resposta atrasada do processo antigo não vale para o novo.
    reply(&mut e, link, query, page(&["velha"], false));
    assert!(e.results[0].busy());
    // E um processo que morre não deixa nada esperando.
    let link = attach(&mut e, 0);
    send(&mut e, Message::Host { link, event: Event::Ended });
    assert!(e.links.is_empty() && !e.results[0].busy());
}

#[cfg(unix)]
#[test]
fn a_typed_password_is_asked_once_and_again_if_wrong() {
    let c = Connection { name: "a".into(), host: "um".into(), user: "ana".into(), password: PasswordFrom::Ask, ..Connection::default() };
    let mut e = with("senha", &[c]);
    send(&mut e, Message::Toggle("a".into()));
    run_text(&mut e, editor(None, "select 1", None));
    assert!(e.links.is_empty(), "nada conecta antes da senha");
    assert!(simulator(e.view(PANEL)).find("A senha desta conexão. Vale até fechar a IDE.").is_ok());
    send(&mut e, Message::Password(Secret::new("x")));
    send(&mut e, Message::PasswordDone);
    assert_eq!(e.links.len(), 2, "a árvore e a consulta");
    let link = attach(&mut e, 0);
    reply(&mut e, link, session::CONNECT, Reply::Failed(Problem::Raw("senha errada".into())));
    assert!(e.passwords.is_empty());
    assert!(simulator(e.view(PANEL)).find("senha errada").is_ok());
    send(&mut e, Message::Tree("a".into(), tree::Msg::Retry));
    assert!(e.asking.is_some());
    send(&mut e, Message::PasswordCancel);
    assert!(e.asking.is_none());
}

#[test]
fn cancelling_before_connecting_ends_it() {
    let mut e = with("cancela", &[sqlite("a")]);
    run_text(&mut e, editor(None, "select 1", None));
    send(&mut e, Message::Result("a".into(), results::Msg::Cancel));
    assert!(e.links.is_empty() && !e.results[0].busy());
    assert!(simulator(e.view(RESULTS)).find("Cancelada.").is_ok());
}

#[cfg(unix)]
#[test]
fn a_second_run_waits_for_the_first() {
    let mut e = with("ocupada", &[sqlite("a")]);
    run_text(&mut e, editor(None, "select 1", None));
    attach(&mut e, 0);
    let first = e.results[0].id;
    let r = run_text(&mut e, editor(None, "select 2", None));
    assert_eq!((notes(&r).len(), e.results[0].id), (1, first));
}

#[cfg(unix)]
#[test]
fn the_tree_opens_by_levels() {
    let mut e = with("arvore", &[sqlite("a")]);
    send(&mut e, Message::Toggle("a".into()));
    let link = attach(&mut e, 0);
    let tables = json!({ "tables": [{ "schema": "main", "name": "loja", "kind": "table" }] });
    reply(&mut e, link, 2, Reply::Other(std::sync::Arc::new(tables)));
    assert!(simulator(e.view(PANEL)).find("loja").is_ok());
    send(&mut e, Message::Tree("a".into(), tree::Msg::Table { schema: "main".into(), table: "loja".into() }));
    let details = json!({ "columns": [{ "name": "id", "type": "INTEGER", "nullable": true, "key": true, "references": null }], "indexes": [] });
    reply(&mut e, link, 3, Reply::Other(std::sync::Arc::new(details)));
    assert!(simulator(e.view(PANEL)).find("INTEGER").is_ok());
    // Desconectar fecha a árvore e o processo.
    send(&mut e, Message::Disconnect("a".into()));
    assert!(e.links.is_empty() && simulator(e.view(PANEL)).find("loja").is_err());
}

#[test]
fn the_status_bar_names_the_connection() {
    let mut e = with("barra", &[Connection { read_only: false, ..sqlite("Dev") }]);
    let mut item = |path: &str| {
        let mut ctx = Context::new(std::path::Path::new("/p"), None);
        let _ = e.on_event(&CoreEvent::ActiveFileChanged(Some(path.into())), &mut ctx);
        ctx.into_requests().into_iter().find_map(|r| if let Request::StatusItem(i) = r { Some(i) } else { None }).unwrap()
    };
    assert_eq!(item("/p/x.sql").unwrap().text, "Dev (escrita)");
    assert!(item("/p/x.rs").is_none());
}

// ---- Os pedidos dos agentes --------------------------------------------------

mod agents_flow {
    use super::*;
    use crate::agents::{Event as Asked, Request as AgentRequest, panel::Msg as Agent, run::Done};
    use connection::Access;

    /// Uma extensão num projeto de verdade, para as respostas terem onde ficar.
    fn project(name: &str, list: &[Connection]) -> DatabaseExtension {
        let mut e = with(name, list);
        e.root = e.store.path().parent().unwrap().to_path_buf();
        std::fs::create_dir_all(e.root.join(".idetea/db")).unwrap();
        e
    }

    fn arrive(e: &mut DatabaseExtension, id: &str, fields: Value) -> Vec<Request> {
        let mut v = json!({ "format": "idetea-db", "version": 1, "source": "codex" });
        v.as_object_mut().unwrap().extend(fields.as_object().unwrap().clone());
        std::fs::write(e.root.join(format!(".idetea/db/{id}.json")), v.to_string()).unwrap();
        let mut r: AgentRequest = serde_json::from_value(v).unwrap();
        r.id = id.into();
        send(e, Message::Agent(Agent::Event(Asked::New(Box::new(r)))))
    }

    fn query(e: &mut DatabaseExtension, id: &str, sql: &str, write: bool) -> Vec<Request> {
        arrive(e, id, json!({ "op": "query", "connection": "dev", "sql": sql, "write": write, "limit": 200, "output": "jsonl", "max_time": 60 }))
    }

    /// A resposta que o agente leria.
    fn answer(e: &DatabaseExtension, id: &str) -> Option<Value> {
        serde_json::from_str(&std::fs::read_to_string(e.root.join(format!(".idetea/db/{id}.answer.json"))).ok()?).ok()
    }

    fn waiting(e: &DatabaseExtension, words: &str) -> bool {
        simulator(e.view(PANEL)).find(words).is_ok()
    }

    fn asks(r: &[Request]) -> bool {
        r.iter().any(|r| matches!(r, Request::PanelVisibility { id: PANEL, .. }))
    }

    #[test]
    fn a_query_waits_for_the_person() {
        let mut e = project("agente-pergunta", &[sqlite("dev")]);
        let r = query(&mut e, "a", "select '\u{202e}x'", false);
        assert!(!notes(&r).is_empty() && asks(&r));
        assert!(waiting(&e, "codex quer consultar dev") && waiting(&e, "select '\\u{202e}x'"));
        assert_eq!(answer(&e, "a"), None);
        send(&mut e, Message::Agent(Agent::Refuse("a".into())));
        assert_eq!(answer(&e, "a").unwrap()["code"], "refused");
        assert!(!waiting(&e, "codex quer consultar dev"));
        // O pedido recusado fica na lista, só com o SQL.
        send(&mut e, Message::Agent(Agent::ToggleLog));
        assert!(waiting(&e, "agora · dev · codex · recusada"));
    }

    #[test]
    fn allowed_queries_run_read_only() {
        let free = Connection { agents: Access::Read, ..sqlite("dev") };
        let mut e = project("agente-livre", std::slice::from_ref(&free));
        assert!(!asks(&query(&mut e, "a", "select 1", false)));
        assert!(waiting(&e, "codex está consultando dev…"));
        let done = Done { answer: agents::Answer { text: "{}\n".into(), rows: Some(1), ..Default::default() }, cancelled: false, connected: true };
        send(&mut e, Message::Agent(Agent::Done { id: "a".into(), done }));
        assert_eq!(answer(&e, "a").unwrap()["text"], "{}\n");
        // Escrever numa conexão em somente leitura nem chega à pessoa.
        assert!(!asks(&query(&mut e, "b", "delete from x", true)));
        assert!(answer(&e, "b").unwrap()["error"].as_str().unwrap().contains("somente leitura"));
        // Com escrita ligada, "liberado" volta a perguntar, até para ler.
        let mut e = project("agente-escrita", &[Connection { read_only: false, ..free }]);
        assert!(asks(&query(&mut e, "a", "select 1", false)));
        assert!(asks(&query(&mut e, "b", "delete from x", true)));
        assert!(waiting(&e, "codex quer ESCREVER em dev") && waiting(&e, "Sem WHERE: muda todas as linhas."));
    }

    #[test]
    fn what_is_off_does_not_exist() {
        let mut e = project("agente-off", &[Connection { agents: Access::Off, ..sqlite("dev") }, sqlite("outra")]);
        arrive(&mut e, "a", json!({ "op": "list" }));
        assert_eq!(answer(&e, "a").unwrap()["text"], "{\"access\":\"ask\",\"kind\":\"sqlite\",\"name\":\"outra\",\"read_only\":true}\n");
        query(&mut e, "b", "select 1", false);
        let off = answer(&e, "b").unwrap()["error"].as_str().unwrap().to_string();
        assert!(off.contains("Não há conexão"));
        // Desligada enquanto o pedido esperava: aprovar não vale mais.
        let mut e = project("agente-desligou", &[sqlite("dev")]);
        query(&mut e, "a", "select 1", false);
        e.store.save(Some("dev"), &Connection { agents: Access::Off, ..sqlite("dev") }).unwrap();
        e.reload();
        send(&mut e, Message::Agent(Agent::Allow("a".into())));
        assert_eq!(answer(&e, "a").unwrap()["code"], "invalid");
    }

    #[test]
    fn the_schema_is_allowed_once() {
        let mut e = project("agente-schema", &[sqlite("dev")]);
        let ask = json!({ "op": "schema", "connection": "dev" });
        assert!(asks(&arrive(&mut e, "a", ask.clone())));
        send(&mut e, Message::Agent(Agent::Allow("a".into())));
        assert!(!asks(&arrive(&mut e, "b", ask.clone())));
        assert!(asks(&query(&mut e, "c", "select 1", false)), "ver os nomes não libera os dados");
        // Editar a conexão desfaz a permissão.
        e.forget("dev", Some("dev"));
        assert!(asks(&arrive(&mut e, "d", ask)));
    }

    #[test]
    fn a_typed_password_is_asked_in_the_request() {
        let c = Connection { name: "dev".into(), host: "um".into(), user: "ana".into(), password: PasswordFrom::Ask, agents: Access::Read, ..Connection::default() };
        let mut e = project("agente-senha", &[c]);
        assert!(asks(&query(&mut e, "a", "select 1", false)));
        send(&mut e, Message::Agent(Agent::Password("a".into(), Secret::new("x"))));
        send(&mut e, Message::Agent(Agent::Allow("a".into())));
        assert_eq!(e.passwords.len(), 1);
        let done = Done { answer: agents::Answer::error("failed", "senha errada"), cancelled: false, connected: false };
        send(&mut e, Message::Agent(Agent::Done { id: "a".into(), done }));
        assert!(e.passwords.is_empty(), "uma senha errada não fica");
    }

    #[test]
    fn save_stays_in_sight_in_a_short_window() {
        let c = Connection { name: "dev".into(), host: "um".into(), user: "ana".into(), ..Connection::default() };
        let mut e = project("formulario-baixo", &[c]);
        send(&mut e, Message::Edit("dev".into()));
        let mut ui = iced_test::Simulator::with_size(iced::Settings::default(), [700.0, 260.0], e.tab_view(FORM_TAB).unwrap());
        ui.click("Salvar").unwrap();
        assert!(ui.into_messages().any(|m| matches!(m, Message::Form(Msg::Save))));
    }

    #[test]
    fn an_agent_that_leaves_takes_its_request() {
        let mut e = project("agente-foi", &[sqlite("dev")]);
        query(&mut e, "a", "select 1", false);
        send(&mut e, Message::Agent(Agent::Event(Asked::Gone("a".into()))));
        assert!(!waiting(&e, "codex quer consultar dev"));
        let r = send(&mut e, Message::Agent(Agent::Allow("a".into())));
        assert!(r.is_empty() && !waiting(&e, "codex está consultando dev…"));
    }

    #[test]
    fn a_proposed_connection_goes_through_the_form() {
        let mut e = project("agente-propoe", &[sqlite("dev")]);
        let ask = |name: &str| json!({ "op": "add", "name": name, "connection": { "kind": "sqlite", "path": "/tmp/n.db", "read_only": false, "agents": "read" } });
        arrive(&mut e, "a", ask("dev"));
        assert_eq!(answer(&e, "a").unwrap()["code"], "invalid");
        assert!(asks(&arrive(&mut e, "b", ask("nova"))) && e.form.is_none(), "o formulário não toma o teclado sozinho");
        assert!(opened(&send(&mut e, Message::Agent(Agent::Review("b".into())))));
        let c = e.form.as_ref().unwrap().connection();
        assert!(c.read_only && c.agents == Access::Ask, "o agente não libera o próprio acesso");
        assert!(simulator(e.tab_view(FORM_TAB).unwrap()).find("Proposta de codex. Confira o endereço antes de digitar a senha.").is_ok());
        send(&mut e, Message::Form(Msg::Save));
        let (run, result) = (e.run, save(&e.store, None, &c, &Secret::default()));
        send(&mut e, Message::Saved { run, result });
        assert_eq!(answer(&e, "b").unwrap()["code"], Value::Null);
        assert!(e.find("nova").is_some() && !waiting(&e, "codex propõe a conexão nova"));
        // Fechar sem salvar é recusar.
        arrive(&mut e, "c", ask("mais"));
        send(&mut e, Message::Agent(Agent::Review("c".into())));
        send(&mut e, Message::Form(Msg::Cancel));
        assert_eq!(answer(&e, "c").unwrap()["code"], "refused");
        assert!(e.find("mais").is_none());
    }
}
