//! O resultado de uma consulta (RFC 0032) na grade da vista de tabela (RFC 0020), só para ler: ordenar, filtrar,
//! escolher e copiar.
//!
//! Vive num painel, longe do editor: quem diz se o teclado é da grade é o último clique ([`Zone`]).

use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget, mouse, overlay, renderer};
use iced::keyboard::{self, key::Named};
use iced::{Element, Event, Font, Length, Rectangle, Renderer, Size, Task, Theme, Vector};

use crate::table_view::{Action, Msg, TableView};

/// Mensagem da grade. Opaca para quem está de fora.
#[derive(Debug, Clone)]
pub struct GridMessage(Msg);

pub struct ResultGrid(TableView);

impl ResultGrid {
    /// `jsonl`: um objeto por linha, todos com estas colunas, nesta ordem.
    pub fn new(columns: Vec<String>, jsonl: &str) -> Self {
        Self(TableView::read_only(columns, jsonl))
    }

    /// Chegaram mais linhas: o texto inteiro de novo. A ordem, o filtro e a escolha ficam.
    pub fn set(&mut self, jsonl: &str) {
        self.0.reload(jsonl, 0);
    }

    pub fn update(&mut self, message: GridMessage, font_size: f32) -> Task<GridMessage> {
        self.0.font_size = font_size;
        match self.0.update(message.0) {
            Action::Task(task) | Action::Focus(task) => task.map(GridMessage),
            Action::None | Action::Edit(_) | Action::ShowText(_) => Task::none(),
        }
    }

    pub fn view<'a>(&'a self, font: Font, font_size: f32, theme: &Theme) -> Element<'a, GridMessage> {
        Element::new(Zone { content: self.0.view(font, font_size, theme), wants: Box::new(|key| self.0.wants(key)) }).map(GridMessage)
    }
}

/// Dá as teclas à grade depois de um clique nela, até um clique fora ou outro atalho da IDE.
struct Zone<'a> {
    content: Element<'a, Msg>,
    wants: Box<dyn Fn(Named) -> bool + 'a>,
}

#[derive(Default)]
struct State {
    focused: bool,
    shift: bool,
}

impl Widget<Msg, Theme, Renderer> for Zone<'_> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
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
        shell: &mut Shell<'_, Msg>,
        viewport: &Rectangle,
    ) {
        let taken = shell.is_event_captured();
        self.content.as_widget_mut().update(&mut tree.children[0], event, layout, cursor, renderer, clipboard, shell, viewport);
        let state = tree.state.downcast_mut::<State>();
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(_)) => state.focused = cursor.is_over(layout.bounds()),
            Event::Keyboard(
                keyboard::Event::ModifiersChanged(m)
                | keyboard::Event::KeyPressed { modifiers: m, .. }
                | keyboard::Event::KeyReleased { modifiers: m, .. },
            ) if state.shift != m.shift() => {
                state.shift = m.shift();
                shell.publish(Msg::Shift(m.shift()));
            }
            _ => {}
        }
        // O campo do filtro usa as setas e o Ctrl+C dele.
        if taken || shell.is_event_captured() || !state.focused {
            return;
        }
        let Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) = event else { return };
        let message = match key {
            keyboard::Key::Named(named) if !modifiers.command() && !modifiers.alt() && (self.wants)(*named) => Some(Msg::Key(*named)),
            keyboard::Key::Character(c) if modifiers.command() && !modifiers.alt() => match (c.to_lowercase().as_str(), modifiers.shift()) {
                ("c", csv) => Some(Msg::Copy(csv)),
                ("a", false) => Some(Msg::SelectAll),
                _ => None,
            },
            _ => None,
        };
        if let Some(message) = message {
            shell.publish(message);
            shell.capture_event();
        } else if modifiers.command() && !matches!(key, keyboard::Key::Named(Named::Control | Named::Super | Named::Shift)) {
            // Outro atalho (ir para o terminal, para o editor): o teclado é de quem ele chamar.
            state.focused = false;
        }
    }

    fn mouse_interaction(&self, tree: &Tree, layout: Layout<'_>, cursor: mouse::Cursor, viewport: &Rectangle, renderer: &Renderer) -> mouse::Interaction {
        self.content.as_widget().mouse_interaction(&tree.children[0], layout, cursor, viewport, renderer)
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
    ) -> Option<overlay::Element<'b, Msg, Theme, Renderer>> {
        self.content.as_widget_mut().overlay(&mut tree.children[0], layout, renderer, viewport, translation)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced_test::simulator;

    const ROWS: &str = "{\"id\":1,\"nome\":\"ana\"}\n{\"id\":2,\"nome\":null}\n";

    fn grid(rows: &str) -> ResultGrid {
        ResultGrid::new(vec!["id".into(), "nome".into()], rows)
    }

    #[test]
    fn no_rows_still_shows_the_columns() {
        let mut g = grid("");
        assert!(simulator(g.view(Font::MONOSPACE, 13.0, &Theme::Dark)).find("nome").is_ok());
        g.set(ROWS);
        assert!(simulator(g.view(Font::MONOSPACE, 13.0, &Theme::Dark)).find("ana").is_ok());
    }

    #[test]
    fn it_only_reads() {
        let mut g = grid(ROWS);
        let _ = g.update(GridMessage(Msg::Select(tea_table::RowRef::Row(0), 1)), 13.0);
        for key in [Named::Enter, Named::F2, Named::Delete] {
            assert!(matches!(g.0.update(Msg::Key(key)), Action::None), "{key:?}");
        }
        for m in [Msg::AddRow, Msg::DeleteRows, Msg::AddColumn, Msg::DeleteColumn, Msg::StartEdit(tea_table::RowRef::Row(0), 0)] {
            assert!(matches!(g.0.update(m), Action::None));
        }
        let mut ui = simulator(g.view(Font::MONOSPACE, 13.0, &Theme::Dark));
        assert!(ui.find(fl!("table-add-row").as_str()).is_err());
    }

    #[test]
    fn keys_belong_to_the_grid_only_after_a_click_in_it() {
        let g = grid(ROWS);
        let press = |ui: &mut iced_test::Simulator<'_, GridMessage>| {
            ui.tap_key(Named::ArrowDown);
        };
        let keys = |ui: iced_test::Simulator<'_, GridMessage>| ui.into_messages().filter(|m| matches!(m.0, Msg::Key(_))).count();
        let mut ui = simulator(g.view(Font::MONOSPACE, 13.0, &Theme::Dark));
        press(&mut ui);
        assert_eq!(keys(ui), 0);
        let mut ui = simulator(g.view(Font::MONOSPACE, 13.0, &Theme::Dark));
        ui.click("ana").unwrap();
        press(&mut ui);
        assert_eq!(keys(ui), 1);
    }
}
