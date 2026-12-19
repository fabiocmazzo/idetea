//! Envolve um widget e, quando ativo, intercepta algumas teclas antes dele.
//!
//! Usado para o menu de autocomplete: com ele aberto, ↑/↓/Enter/Tab/Esc navegam
//! no menu em vez de mover o cursor do editor.
//!
//! Algumas teclas são da IDE e não chegam ao widget: Alt+←/→ (voltar/avançar), F4 e Shift+F4 (busca),
//! Ctrl+Shift+V (prévia) e Ctrl+Shift+A (iniciar um agente).
//!
//! Também mostra a mãozinha com Ctrl sobre o texto (Ctrl+clique vai para a definição): o widget
//! de edição só sublinha a palavra, sem trocar o ponteiro.

use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget, mouse, overlay, renderer};
use iced::keyboard::{self, key::Named};
use iced::{Element, Event, Length, Rectangle, Size, Vector};

pub struct KeyGate<'a, Message, Theme, Renderer> {
    content: Element<'a, Message, Theme, Renderer>,
    /// `None` = deixa a tecla passar.
    intercept: Option<Box<dyn Fn(Named) -> Option<Message> + 'a>>,
    /// Ctrl+letra (sem Alt): a letra em minúscula e se o Shift está apertado.
    ctrl: Option<CtrlKeys<'a, Message>>,
    /// Avisa quando o Shift é apertado ou solto (a tabela estende a seleção de linhas com ele).
    shift: Option<Box<dyn Fn(bool) -> Message + 'a>>,
    ctrl_enter: bool,
}

type CtrlKeys<'a, Message> = Box<dyn Fn(&str, bool) -> Option<Message> + 'a>;

impl<'a, Message, Theme, Renderer> KeyGate<'a, Message, Theme, Renderer> {
    pub fn new(content: impl Into<Element<'a, Message, Theme, Renderer>>) -> Self {
        Self { content: content.into(), intercept: None, ctrl: None, shift: None, ctrl_enter: false }
    }

    /// Intercepta Ctrl+letra (só quando `active`): a vista de tabela usa para copiar e desfazer.
    pub fn ctrl(mut self, active: bool, f: impl Fn(&str, bool) -> Option<Message> + 'a) -> Self {
        if active {
            self.ctrl = Some(Box::new(f));
        }
        self
    }

    /// Ctrl+Enter é da IDE (rodar a instrução de um `.sql`) e não chega ao widget.
    pub fn pass_ctrl_enter(mut self, on: bool) -> Self {
        self.ctrl_enter = on;
        self
    }

    /// Avisa cada mudança do Shift (só quando `active`).
    pub fn shift(mut self, active: bool, f: impl Fn(bool) -> Message + 'a) -> Self {
        if active {
            self.shift = Some(Box::new(f));
        }
        self
    }

    /// Liga a interceptação (só quando `active`).
    pub fn intercept(mut self, active: bool, f: impl Fn(Named) -> Option<Message> + 'a) -> Self {
        if active {
            self.intercept = Some(Box::new(f));
        }
        self
    }
}

impl<Message, Theme, Renderer> Widget<Message, Theme, Renderer> for KeyGate<'_, Message, Theme, Renderer>
where
    Renderer: renderer::Renderer,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<keyboard::Modifiers>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(keyboard::Modifiers::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        self.content.as_widget_mut().layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        self.content.as_widget_mut().operate(&mut tree.children[0], layout, renderer, operation);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        if let Event::Keyboard(
            keyboard::Event::ModifiersChanged(m)
            | keyboard::Event::KeyPressed { modifiers: m, .. }
            | keyboard::Event::KeyReleased { modifiers: m, .. },
        ) = event
        {
            let held = tree.state.downcast_mut::<keyboard::Modifiers>();
            if held.control() != m.control() {
                // O ponteiro muda sem o mouse se mexer: precisa redesenhar.
                shell.request_redraw();
            }
            if let Some(f) = &self.shift
                && held.shift() != m.shift()
            {
                shell.publish(f(m.shift()));
            }
            *held = *m;
        }
        // Alt+←/→ são da IDE (voltar/avançar na navegação): o editor não os vê, então o evento
        // chega ao app sem estar "capturado".
        if let Event::Keyboard(keyboard::Event::KeyPressed {
            key: keyboard::Key::Named(Named::ArrowLeft | Named::ArrowRight),
            modifiers,
            ..
        }) = event
            && modifiers.alt()
            && !modifiers.control()
            && !modifiers.shift()
        {
            return;
        }
        // Ctrl+. / Ctrl+K / Ctrl+J dobram no widget; na IDE seguem o VS Code (correção rápida, acordes, painel de
        // baixo), e dobrar é Ctrl+Shift+[ e ]. O widget compara a tecla e o caractere produzido (AZERTY).
        if let Event::Keyboard(keyboard::Event::KeyPressed { key, modified_key, modifiers, .. }) = event
            && modifiers.control()
            && !modifiers.alt()
            && [key, modified_key].into_iter().any(
                |k| matches!(k, keyboard::Key::Character(c) if matches!(c.to_lowercase().as_str(), "." | "k" | "j")),
            )
        {
            return;
        }
        if self.ctrl_enter
            && let Event::Keyboard(keyboard::Event::KeyPressed { key: keyboard::Key::Named(Named::Enter), modifiers, .. }) = event
            && modifiers.command()
            && !modifiers.alt()
            && !modifiers.shift()
        {
            return;
        }
        // F4 e Shift+F4 são da IDE (próximo e anterior resultado da busca), mesmo com o editor focado.
        if let Event::Keyboard(keyboard::Event::KeyPressed { key: keyboard::Key::Named(Named::F4), modifiers, .. }) = event
            && !modifiers.control()
            && !modifiers.alt()
            && !modifiers.logo()
        {
            return;
        }
        // Ctrl+Shift+V e Ctrl+Shift+A também são da IDE (prévia de Markdown/SVG, iniciar um agente); o widget colaria
        // o texto ou selecionaria tudo.
        if let Event::Keyboard(keyboard::Event::KeyPressed { key: keyboard::Key::Character(c), modifiers, .. }) = event
            && modifiers.control()
            && modifiers.shift()
            && !modifiers.alt()
            && (c.eq_ignore_ascii_case("v") || c.eq_ignore_ascii_case("a"))
        {
            return;
        }
        if let (Some(f), Event::Keyboard(keyboard::Event::KeyPressed { key: keyboard::Key::Character(c), modifiers, .. })) =
            (&self.ctrl, event)
            && modifiers.control()
            && !modifiers.alt()
            && let Some(message) = f(&c.to_lowercase(), modifiers.shift())
        {
            shell.publish(message);
            shell.capture_event();
            return;
        }
        if let (Some(f), Event::Keyboard(keyboard::Event::KeyPressed { key: keyboard::Key::Named(named), .. })) =
            (&self.intercept, event)
            && let Some(message) = f(*named)
        {
            shell.publish(message);
            shell.capture_event();
            return;
        }
        self.content
            .as_widget_mut()
            .update(&mut tree.children[0], event, layout, cursor, renderer, clipboard, shell, viewport);
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let inner = self.content.as_widget().mouse_interaction(&tree.children[0], layout, cursor, viewport, renderer);
        let ctrl = tree.state.downcast_ref::<keyboard::Modifiers>().control();
        if ctrl && inner == mouse::Interaction::Text { mouse::Interaction::Pointer } else { inner }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.content.as_widget().draw(&tree.children[0], renderer, theme, style, layout, cursor, viewport);
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        self.content.as_widget_mut().overlay(&mut tree.children[0], layout, renderer, viewport, translation)
    }
}

impl<'a, Message, Theme, Renderer> From<KeyGate<'a, Message, Theme, Renderer>> for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Theme: 'a,
    Renderer: renderer::Renderer + 'a,
{
    fn from(gate: KeyGate<'a, Message, Theme, Renderer>) -> Self {
        Element::new(gate)
    }
}
