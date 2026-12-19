//! Vista de tabela de um CSV, TSV ou JSONL (RFC 0020): outra vista do texto da aba.
//!
//! A tabela é lida do texto da aba ([`tea_table::Table`]) e relida quando ele muda. Editar uma célula não mexe na
//! tabela: devolve uma troca no texto ([`Action::Edit`]), que o editor aplica como qualquer edição (desfazer,
//! salvar, aviso de não salvo). Ordenar e filtrar mudam só a ordem em que as linhas aparecem.

use std::borrow::Cow;

use iced::keyboard::key::Named;
use iced::widget::{Id, button, checkbox, column, container, mouse_area, operation, row, scrollable, space, text, text_input};
use tea_core::style;
use iced::{Alignment, Color, Element, Fill, Font, Length, Task, Theme};
use tea_table::{Edit, EditError, Format, JsonKind, RowRef, Table};

/// Linhas lidas para achar a largura de cada coluna.
const WIDTH_SAMPLE: usize = 200;
/// Largura de uma coluna, em caracteres: medida pela amostra até `MAX_CHARS`; arrastando, até `MAX_DRAG_CHARS`.
const MIN_CHARS: usize = 3;
const MAX_CHARS: usize = 40;
const MAX_DRAG_CHARS: f32 = 300.0;
/// A alça de arrastar a largura, na borda direita de cada cabeçalho, em pixels.
const HANDLE: f32 = 6.0;

#[derive(Debug, Clone)]
pub enum Msg {
    Scrolled { x: f32, y: f32, height: f32 },
    Select(RowRef, usize),
    StartEdit(RowRef, usize),
    EditInput(String),
    CommitEdit,
    Sort(usize),
    Filter(String),
    Key(Named),
    /// Ctrl+C (`false`: as linhas escolhidas como TSV, ou a célula) e Ctrl+Shift+C (`true`: as linhas como CSV).
    Copy(bool),
    ShowText,
    /// Clique no número de uma linha: escolhe a linha (com Shift, de onde estava até ela).
    SelectRow(usize),
    /// Ctrl+A, ou clique no `#`: todas as linhas que aparecem.
    SelectAll,
    /// O Shift foi apertado ou solto.
    Shift(bool),
    /// CSV e TSV: a primeira linha é ou não o cabeçalho.
    ToggleHeader(bool),
    /// Arrastar a borda de uma coluna: começa, o mouse anda (x na vista), solta.
    ResizeStart(usize),
    ResizeMove(f32),
    ResizeEnd,
    /// Dois cliques na borda: a largura volta à medida pela amostra.
    AutoFit(usize),
    /// Linhas e colunas (RFC 0020, opção C): uma linha nova depois da escolhida (ou no fim); apagar as linhas
    /// escolhidas (ou a da célula); uma coluna nova depois da escolhida (ou no fim); apagar a coluna da célula.
    AddRow,
    DeleteRows,
    AddColumn,
    DeleteColumn,
}

/// O que o editor faz depois de uma mensagem da tabela.
pub enum Action {
    None,
    Task(Task<Msg>),
    /// Trocar estes bytes do texto (já validados; em ordem, sem se sobrepor). O editor aplica todos como um passo
    /// só no desfazer, e a tabela é relida.
    Edit(Vec<Edit>),
    /// Voltar para o texto, com o cursor neste byte (a célula escolhida), se houver.
    ShowText(Option<usize>),
    /// Mudar a seleção pede foco no editor (as setas só valem com a aba focada).
    Focus(Task<Msg>),
}

/// Arrastando a borda da coluna `col`: onde o mouse estava no começo (o primeiro movimento diz) e a largura de
/// então, em caracteres.
struct Resize {
    col: usize,
    from_x: Option<f32>,
    from_width: f32,
}

struct Editing {
    row: RowRef,
    col: usize,
    value: String,
}

pub struct TableView {
    format: Format,
    table: Table,
    /// O texto do qual a tabela foi lida, e a revisão dele no editor.
    text: String,
    revision: u64,
    /// A aba mostra a tabela (senão, o texto).
    pub showing: bool,
    sort: Option<(usize, bool)>,
    /// CSV e TSV: a primeira linha é o cabeçalho.
    header: bool,
    filter: String,
    /// As linhas que aparecem (índices em `table.rows`), na ordem da tela.
    order: Vec<usize>,
    selected: Option<(RowRef, usize)>,
    /// Linhas escolhidas (pelo número, Shift ou Ctrl+A): de uma posição a outra em `order`, nas duas direções.
    /// `bool`: com o cabeçalho na cópia (o clique no `#`).
    rows: Option<(usize, usize, bool)>,
    shift: bool,
    editing: Option<Editing>,
    resize: Option<Resize>,
    /// Larguras que o usuário arrastou, por coluna (em caracteres); valem por cima da medida.
    custom: Vec<Option<f32>>,
    /// Erro da última edição (JSON inválido...), mostrado na barra até a próxima ação.
    error: Option<String>,
    /// A célula a escolher quando a tabela for relida (a linha ou a coluna que acabou de entrar).
    pending: Option<(RowRef, usize)>,
    /// Só para ler (o resultado de uma consulta): estas são as colunas, mesmo sem nenhuma linha.
    fixed: Option<Vec<String>>,
    scroll: (f32, f32),
    viewport: f32,
    /// O tamanho da fonte do editor (o editor atualiza antes de cada mensagem), para saber a altura das linhas.
    pub font_size: f32,
    widths: Vec<f32>,
    body_id: Id,
    header_id: Id,
    input_id: Id,
}

impl TableView {
    pub fn new(format: Format, text: &str, revision: u64) -> Self {
        let mut view = Self {
            format,
            table: Table::parse("", format, true),
            text: String::new(),
            revision: u64::MAX,
            showing: true,
            sort: None,
            header: !matches!(format, Format::Jsonl),
            filter: String::new(),
            order: Vec::new(),
            selected: None,
            rows: None,
            shift: false,
            editing: None,
            resize: None,
            custom: Vec::new(),
            error: None,
            pending: None,
            fixed: None,
            scroll: (0.0, 0.0),
            viewport: 600.0,
            font_size: 14.0,
            widths: Vec::new(),
            body_id: Id::unique(),
            header_id: Id::unique(),
            input_id: Id::unique(),
        };
        view.reload(text, revision);
        view
    }

    /// Uma tabela só para ler, de um JSONL em que todo objeto tem estas colunas.
    pub fn read_only(columns: Vec<String>, jsonl: &str) -> Self {
        let mut view = Self::new(Format::Jsonl, "", 0);
        view.fixed = Some(columns);
        view.reload(jsonl, 0);
        view
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// Relê a tabela do texto (o texto mudou: uma edição, outro programa).
    pub fn reload(&mut self, text: &str, revision: u64) {
        // Um CSV que agora tem outro separador continua com o de antes: o arquivo não muda de formato sozinho.
        self.table = Table::parse(text, self.format, self.header);
        if let Some(columns) = self.fixed.as_ref().filter(|_| self.table.columns.is_empty()) {
            self.table.columns = columns.clone();
        }
        self.text = text.to_string();
        self.revision = revision;
        self.widths = self.measure();
        self.custom.resize(self.table.columns.len(), None);
        if self.sort.is_some_and(|(c, _)| c >= self.table.columns.len()) {
            self.sort = None;
        }
        if let Some((RowRef::Row(r), _)) = self.selected
            && r >= self.table.rows.len()
        {
            self.selected = None;
        }
        self.refresh_order();
        if self.rows.is_some_and(|(a, b, _)| a.max(b) >= self.order.len()) {
            self.rows = None;
        }
        if let Some((row, col)) = self.pending.take()
            && col < self.table.columns.len()
            && (matches!(row, RowRef::Header) || matches!(row, RowRef::Row(r) if r < self.table.rows.len()))
        {
            self.selected = Some((row, col));
            self.rows = None;
        }
    }

    /// A linha (em `table.rows`) da célula escolhida.
    fn selected_row(&self) -> Option<usize> {
        match self.selected? {
            (RowRef::Row(r), _) => Some(r),
            _ => None,
        }
    }

    /// As linhas que "apagar" apaga: as escolhidas pelo número, ou a da célula.
    fn rows_to_delete(&self) -> Vec<usize> {
        match self.rows {
            Some((a, b, _)) => self.order[a.min(b)..=a.max(b).min(self.order.len().saturating_sub(1))].to_vec(),
            None => self.selected_row().into_iter().collect(),
        }
    }

    /// O nome de uma coluna nova que ainda não existe (`coluna 3`, `coluna 4`…).
    fn new_column_name(&self) -> String {
        (self.table.columns.len() + 1..)
            .map(|n| fl!("table-new-column", number = n))
            .find(|n| !self.table.columns.contains(n))
            .unwrap_or_default()
    }

    /// O resultado de uma operação: as trocas, ou o erro na barra.
    fn edits(&mut self, result: Result<Vec<Edit>, EditError>) -> Action {
        match result {
            Ok(edits) if edits.is_empty() => Action::None,
            Ok(edits) => Action::Edit(edits),
            Err(err) => {
                self.pending = None;
                self.error = Some(error_text(err));
                Action::None
            }
        }
    }

    /// Largura da coluna, em caracteres: a arrastada, ou a medida.
    fn width(&self, c: usize) -> f32 {
        self.custom.get(c).copied().flatten().or_else(|| self.widths.get(c).copied()).unwrap_or(10.0)
    }

    /// Escolhe a célula onde estava o cursor do texto (o byte `at`) e rola até ela.
    pub fn select_at(&mut self, at: usize) -> Action {
        let Some((row, col)) = self.table.locate(&self.text, at) else { return Action::None };
        self.selected = Some((row, col));
        self.rows = None;
        self.scroll_into_view(row)
    }

    fn measure(&self) -> Vec<f32> {
        (0..self.table.columns.len())
            .map(|c| {
                let header = self.table.columns[c].chars().count() + 2;
                let longest = self
                    .table
                    .rows
                    .iter()
                    .enumerate()
                    .take(WIDTH_SAMPLE)
                    .filter_map(|(i, _)| self.table.value(&self.text, RowRef::Row(i), c))
                    .map(|v| first_line(&v).chars().count())
                    .max()
                    .unwrap_or(0);
                header.max(longest).clamp(MIN_CHARS, MAX_CHARS) as f32
            })
            .collect()
    }

    pub(crate) fn value(&self, row: RowRef, col: usize) -> Option<Cow<'_, str>> {
        self.table.value(&self.text, row, col)
    }

    fn refresh_order(&mut self) {
        let needle = self.filter.to_lowercase();
        let mut order: Vec<usize> = (0..self.table.rows.len())
            .filter(|&r| {
                needle.is_empty()
                    || (0..self.table.columns.len()).any(|c| {
                        self.value(RowRef::Row(r), c).is_some_and(|v| v.to_lowercase().contains(&needle))
                    })
            })
            .collect();
        if let Some((col, ascending)) = self.sort {
            let key = |r: usize| self.value(RowRef::Row(r), col).map(Cow::into_owned);
            order.sort_by(|&a, &b| compare_cells(key(a).as_deref(), key(b).as_deref(), ascending));
        }
        self.order = order;
    }

    pub fn update(&mut self, msg: Msg) -> Action {
        if !matches!(msg, Msg::Scrolled { .. } | Msg::EditInput(_)) {
            self.error = None;
        }
        if self.fixed.is_some()
            && matches!(
                msg,
                Msg::StartEdit(..) | Msg::AddRow | Msg::DeleteRows | Msg::AddColumn | Msg::DeleteColumn | Msg::ToggleHeader(_) | Msg::ShowText
            )
        {
            return Action::None;
        }
        match msg {
            Msg::Scrolled { x, y, height } => {
                let moved_x = (x - self.scroll.0).abs() > 0.5;
                self.scroll = (x, y);
                self.viewport = height;
                if moved_x {
                    return Action::Task(operation::scroll_to(
                        self.header_id.clone(),
                        operation::AbsoluteOffset { x: Some(x), y: None },
                    ));
                }
                Action::None
            }
            Msg::Select(row, col) => {
                self.selected = Some((row, col));
                self.rows = None;
                self.editing = None;
                Action::Focus(Task::none())
            }
            Msg::SelectRow(r) => {
                let Some(p) = self.order.iter().position(|&o| o == r) else { return Action::None };
                self.rows = match self.rows {
                    Some((anchor, _, _)) if self.shift => Some((anchor, p, false)),
                    _ => Some((p, p, false)),
                };
                self.selected = Some((RowRef::Row(r), self.selected.map_or(0, |(_, c)| c)));
                self.editing = None;
                Action::Focus(Task::none())
            }
            Msg::SelectAll => {
                if !self.order.is_empty() && self.editing.is_none() {
                    self.rows = Some((0, self.order.len() - 1, true));
                }
                Action::Focus(Task::none())
            }
            Msg::Shift(on) => {
                self.shift = on;
                Action::None
            }
            Msg::ToggleHeader(on) => {
                if matches!(self.format, Format::Jsonl) || on == self.header {
                    return Action::None;
                }
                self.header = on;
                // Outras colunas: a ordem, a escolha e as larguras eram das de antes.
                self.sort = None;
                self.selected = None;
                self.rows = None;
                self.editing = None;
                self.custom.clear();
                let text = std::mem::take(&mut self.text);
                self.reload(&text, self.revision);
                Action::None
            }
            Msg::ResizeStart(col) => {
                self.resize = Some(Resize { col, from_x: None, from_width: self.width(col) });
                Action::None
            }
            Msg::ResizeMove(x) => {
                let char_w = self.font_size * 0.6;
                let Some(r) = &mut self.resize else { return Action::None };
                let from = *r.from_x.get_or_insert(x);
                let width = (r.from_width + (x - from) / char_w).clamp(MIN_CHARS as f32, MAX_DRAG_CHARS);
                let col = r.col;
                if let Some(w) = self.custom.get_mut(col) {
                    *w = Some(width);
                }
                Action::None
            }
            Msg::ResizeEnd => {
                self.resize = None;
                Action::None
            }
            Msg::AutoFit(col) => {
                self.resize = None;
                if let Some(w) = self.custom.get_mut(col) {
                    *w = None;
                }
                Action::None
            }
            Msg::StartEdit(row, col) => self.start_edit(row, col),
            Msg::EditInput(value) => {
                if let Some(e) = &mut self.editing {
                    e.value = value;
                }
                Action::None
            }
            Msg::CommitEdit => {
                let Some(e) = self.editing.take() else { return Action::None };
                // No cabeçalho, renomear a coluna (no JSONL, a chave em todo objeto).
                let result = match e.row {
                    RowRef::Header if self.table.columns.get(e.col) == Some(&e.value) => Ok(Vec::new()),
                    RowRef::Header => self.table.rename_column(&self.text, e.col, &e.value),
                    row => self.table.edit(&self.text, row, e.col, &e.value).map(|edit| vec![edit]),
                };
                match result {
                    Ok(edits) if edits.iter().all(|edit| self.text[edit.range.clone()] == edit.text) => Action::None,
                    Ok(edits) => Action::Edit(edits),
                    Err(err) => {
                        self.error = Some(error_text(err));
                        // Continua editando, para corrigir.
                        self.editing = Some(e);
                        Action::Task(operation::focus(self.input_id.clone()))
                    }
                }
            }
            Msg::AddRow => {
                self.editing = None;
                let at = self.selected_row().map_or(self.table.rows.len(), |r| r + 1);
                self.pending = Some((RowRef::Row(at), self.selected.map_or(0, |(_, c)| c)));
                let result = self.table.insert_row(&self.text, at);
                self.edits(result)
            }
            Msg::DeleteRows => {
                self.editing = None;
                let rows = self.rows_to_delete();
                if rows.is_empty() {
                    return Action::None;
                }
                self.rows = None;
                self.selected = None;
                let result = self.table.delete_rows(&self.text, &rows);
                self.edits(result)
            }
            Msg::AddColumn => {
                self.editing = None;
                let at = self.selected.map_or(self.table.columns.len(), |(_, c)| c + 1);
                let named = self.table.header.is_some() || matches!(self.format, Format::Jsonl);
                // Com nome, a célula do nome fica escolhida: Enter renomeia.
                self.pending = Some((if named { RowRef::Header } else { RowRef::Row(0) }, at));
                let name = self.new_column_name();
                let result = self.table.insert_column(&self.text, at, &name);
                self.edits(result)
            }
            Msg::DeleteColumn => {
                self.editing = None;
                let Some((_, col)) = self.selected else { return Action::None };
                self.selected = None;
                self.sort = None;
                let result = self.table.delete_column(&self.text, col);
                self.edits(result)
            }
            Msg::Sort(col) => {
                self.sort = match self.sort {
                    Some((c, true)) if c == col => Some((col, false)),
                    Some((c, false)) if c == col => None,
                    _ => Some((col, true)),
                };
                self.refresh_order();
                Action::None
            }
            Msg::Filter(filter) => {
                self.filter = filter;
                self.refresh_order();
                Action::None
            }
            Msg::Key(key) => self.key(key),
            Msg::Copy(csv) => {
                if let Some((a, b, with_header)) = self.rows {
                    let rows: Vec<usize> = self.order[a.min(b)..=a.max(b)].to_vec();
                    let separator = if csv { ',' } else { '\t' };
                    return Action::Task(iced::clipboard::write(self.table.copy_rows(&self.text, &rows, separator, with_header)));
                }
                match self.selected.and_then(|(r, c)| self.value(r, c)) {
                    Some(v) => Action::Task(iced::clipboard::write(v.into_owned())),
                    None => Action::None,
                }
            }
            Msg::ShowText => {
                let at = self.selected.and_then(|(r, c)| {
                    let row = match r {
                        RowRef::Header => self.table.header.as_ref()?,
                        RowRef::Row(i) => self.table.rows.get(i)?,
                    };
                    Some(row.cells.get(c).cloned().flatten().map_or(row.end, |cell| cell.span.start))
                });
                Action::ShowText(at)
            }
        }
    }

    fn start_edit(&mut self, row: RowRef, col: usize) -> Action {
        if col >= self.table.columns.len() || self.fixed.is_some() {
            return Action::None;
        }
        self.selected = Some((row, col));
        let value = match row {
            // O nome da coluna (no JSONL, a chave; não há linha de cabeçalho no texto).
            RowRef::Header => self.table.columns[col].clone(),
            _ => self.table.raw(&self.text, row, col).map(Cow::into_owned).unwrap_or_default(),
        };
        self.editing = Some(Editing { row, col, value });
        Action::Focus(Task::batch([operation::focus(self.input_id.clone()), operation::select_all(self.input_id.clone())]))
    }

    /// Teclas com a aba focada e sem célula em edição (a edição tem as dela no campo).
    fn key(&mut self, key: Named) -> Action {
        if self.editing.is_some() {
            if key == Named::Escape {
                self.editing = None;
            }
            return Action::None;
        }
        let Some((row, col)) = self.selected else {
            if matches!(key, Named::ArrowDown | Named::ArrowUp | Named::ArrowLeft | Named::ArrowRight)
                && let Some(&first) = self.order.first()
            {
                self.selected = Some((RowRef::Row(first), 0));
            }
            return Action::None;
        };
        let pos = match row {
            RowRef::Header => None,
            RowRef::Row(r) => self.order.iter().position(|&o| o == r),
        };
        let last_col = self.table.columns.len().saturating_sub(1);
        let to_row = |p: Option<usize>| match p {
            None => RowRef::Header,
            Some(p) => RowRef::Row(self.order[p]),
        };
        let has_header = self.table.header.is_some();
        let new = match key {
            Named::ArrowLeft => (row, col.saturating_sub(1)),
            Named::ArrowRight => (row, (col + 1).min(last_col)),
            Named::ArrowUp | Named::ArrowDown if self.shift && pos.is_some() => {
                // Shift+↑/↓: estende as linhas escolhidas a partir da atual.
                let p = pos.unwrap_or(0);
                let to = if key == Named::ArrowUp { p.saturating_sub(1) } else { (p + 1).min(self.order.len() - 1) };
                let anchor = self.rows.map_or(p, |(a, _, _)| a);
                self.rows = Some((anchor, to, false));
                (to_row(Some(to)), col)
            }
            Named::ArrowUp => match pos {
                Some(0) if has_header => (RowRef::Header, col),
                Some(p) => (to_row(Some(p.saturating_sub(1))), col),
                None => (row, col),
            },
            Named::ArrowDown => match pos {
                None if !self.order.is_empty() => (to_row(Some(0)), col),
                Some(p) if p + 1 < self.order.len() => (to_row(Some(p + 1)), col),
                _ => (row, col),
            },
            Named::Enter | Named::F2 => {
                if row == RowRef::Header && !self.renames() {
                    return Action::None;
                }
                return self.start_edit(row, col);
            }
            Named::Delete if self.rows.is_some() => return self.update(Msg::DeleteRows),
            Named::Escape => {
                if self.rows.take().is_none() {
                    self.selected = None;
                }
                return Action::None;
            }
            _ => return Action::None,
        };
        if !(self.shift && matches!(key, Named::ArrowUp | Named::ArrowDown)) {
            self.rows = None;
        }
        self.selected = Some(new);
        self.scroll_into_view(new.0)
    }

    /// Rola o corpo até a linha escolhida, se ela saiu da tela.
    fn scroll_into_view(&self, row: RowRef) -> Action {
        let RowRef::Row(r) = row else { return Action::None };
        let Some(p) = self.order.iter().position(|&o| o == r) else { return Action::None };
        let h = row_height(self.font_size);
        let top = p as f32 * h;
        let y = if top < self.scroll.1 {
            top
        } else if top + h > self.scroll.1 + self.viewport {
            top + h - self.viewport
        } else {
            return Action::None;
        };
        Action::Task(operation::scroll_to(self.body_id.clone(), operation::AbsoluteOffset { x: None, y: Some(y) }))
    }

    /// O cabeçalho tem nomes para mudar: CSV/TSV com cabeçalho, ou JSONL (as chaves).
    fn renames(&self) -> bool {
        self.fixed.is_none() && (self.table.header.is_some() || matches!(self.format, Format::Jsonl))
    }

    /// As teclas que a tabela quer quando a aba está focada.
    pub fn wants(&self, key: Named) -> bool {
        match key {
            Named::Escape => true,
            Named::ArrowUp | Named::ArrowDown | Named::ArrowLeft | Named::ArrowRight | Named::Enter | Named::F2 => {
                self.editing.is_none()
            }
            Named::Delete => self.editing.is_none() && self.rows.is_some(),
            _ => false,
        }
    }

    pub fn view(&self, font: Font, size: f32, theme: &Theme) -> Element<'_, Msg> {
        let palette = theme.extended_palette();
        let char_w = size * 0.6;
        let h = row_height(size);
        let number_w = (self.table.rows.last().map_or(1, |r| r.line + 1).to_string().len() as f32 + 1.0) * char_w + 12.0;
        let col_w = |c: usize| self.width(c) * char_w + 14.0;
        let total_w = number_w + (0..self.table.columns.len()).map(col_w).sum::<f32>();
        let muted = palette.background.base.text.scale_alpha(0.5);
        let selected_bg = palette.primary.weak.color.scale_alpha(0.35);
        let border = palette.background.strong.color;

        // Barra: voltar ao texto, filtro, contagem, erro.
        let count = if self.order.len() == self.table.rows.len() {
            fl!("table-rows", count = self.table.rows.len())
        } else {
            fl!("table-rows-filtered", shown = self.order.len(), count = self.table.rows.len())
        };
        let mut info = count;
        if let Some((c, asc)) = self.sort {
            info.push_str(&format!(
                " · {}",
                fl!("table-sorted", column = self.table.columns.get(c).cloned().unwrap_or_default(), arrow = if asc { "↑" } else { "↓" })
            ));
        }
        if let Some((a, b, _)) = self.rows {
            info.push_str(&format!(" · {}", fl!("table-rows-picked", count = (a.abs_diff(b) + 1))));
        }
        let editable = self.fixed.is_none();
        let mut bar = row![].spacing(10).align_y(Alignment::Center);
        if editable {
            bar = bar.push(button(text(fl!("table-show-text")).size(size * 0.9)).style(button::secondary).on_press(Msg::ShowText));
        }
        bar = bar.push(text_input(&fl!("table-filter"), &self.filter).on_input(Msg::Filter).size(size * 0.9).width(Length::Fixed(220.0)));
        if !matches!(self.format, Format::Jsonl) {
            bar = bar.push(checkbox(self.header).label(fl!("table-header-row")).text_size(size * 0.85).size(size * 0.9).on_toggle(Msg::ToggleHeader));
        }
        // Linhas e colunas: agem na célula escolhida (ou nas linhas escolhidas pelo número).
        let small = |label: String, msg: Option<Msg>| button(text(label).size(size * 0.85)).style(button::secondary).padding([2, 8]).on_press_maybe(msg);
        let has_rows = self.rows.is_some() || self.selected_row().is_some();
        bar = bar.push(editable.then(|| {
            row![
                small(fl!("table-add-row"), Some(Msg::AddRow)),
                small(fl!("table-delete-rows"), has_rows.then_some(Msg::DeleteRows)),
                small(fl!("table-add-column"), Some(Msg::AddColumn)),
                small(fl!("table-delete-column"), self.selected.is_some().then_some(Msg::DeleteColumn)),
            ]
            .spacing(4)
        }));
        bar = bar.push(text(info).size(size * 0.85).color(muted));
        if let Some(e) = &self.error {
            bar = bar.push(text(e.clone()).size(size * 0.85).color(palette.danger.base.color));
        }

        // Cabeçalho: os nomes; clicar ordena. Num CSV com cabeçalho, dois cliques editam o nome.
        let corner = container(text("#").size(size * 0.85).color(muted)).width(number_w).padding([4, 6]);
        let mut header = row![mouse_area(corner).on_press(Msg::SelectAll)];
        for (c, name) in self.table.columns.iter().enumerate() {
            let arrow = match self.sort {
                Some((s, true)) if s == c => " ↑",
                Some((s, false)) if s == c => " ↓",
                _ => "",
            };
            let is_selected = self.selected == Some((RowRef::Header, c));
            let cell: Element<'_, Msg> = if let Some(e) = self.editing.as_ref().filter(|e| e.row == RowRef::Header && e.col == c) {
                self.input(e, font, size, col_w(c))
            } else {
                let label = container(text(format!("{name}{arrow}")).size(size).font(Font { weight: iced::font::Weight::Bold, ..font }).wrapping(text::Wrapping::None))
                    .width(col_w(c) - HANDLE)
                    .height(h)
                    .padding([2, 6])
                    .clip(true)
                    .style(move |_| cell_style(is_selected.then_some(selected_bg), border));
                let mut area = mouse_area(label).on_press(Msg::Sort(c));
                if self.renames() {
                    area = area.on_double_click(Msg::StartEdit(RowRef::Header, c)).on_right_press(Msg::Select(RowRef::Header, c));
                }
                // A borda direita: arrastar muda a largura; dois cliques voltam à medida.
                let handle = mouse_area(container(space()).width(HANDLE).height(h).style(move |_| cell_style(None, border)))
                    .interaction(iced::mouse::Interaction::ResizingHorizontally)
                    .on_press(Msg::ResizeStart(c))
                    .on_double_click(Msg::AutoFit(c));
                row![area, handle].into()
            };
            header = header.push(cell);
        }
        let header = style::scrollable(header.width(total_w))
            .id(self.header_id.clone())
            .direction(scrollable::Direction::Horizontal(scrollable::Scrollbar::hidden()));

        // Corpo: só as linhas visíveis; espaços em cima e embaixo fazem a rolagem ter o tamanho todo.
        let first = ((self.scroll.1 / h).floor() as usize).min(self.order.len());
        let count = ((self.viewport / h).ceil() as usize + 2).min(self.order.len() - first);
        let mut body = column![space().height(first as f32 * h)];
        for &r in &self.order[first..first + count] {
            body = body.push(self.row_view(r, font, size, h, number_w, &col_w, total_w, selected_bg, border, muted, palette.danger.base.color));
        }
        body = body.push(space().height((self.order.len() - first - count) as f32 * h));
        let body = style::scrollable(body.width(total_w))
            .id(self.body_id.clone())
            .direction(scrollable::Direction::Both { vertical: style::scrollbar(), horizontal: style::scrollbar() })
            .on_scroll(|v| Msg::Scrolled { x: v.absolute_offset().x, y: v.absolute_offset().y, height: v.bounds().height })
            .width(Fill)
            .height(Fill);

        let all = column![container(bar).padding([6, 8]), header, body].width(Fill).height(Fill);
        match self.resize {
            // Arrastando: o mouse é seguido na vista inteira, e soltar em qualquer lugar termina.
            Some(_) => mouse_area(all)
                .on_move(|p| Msg::ResizeMove(p.x))
                .on_release(Msg::ResizeEnd)
                .interaction(iced::mouse::Interaction::ResizingHorizontally)
                .into(),
            None => all.into(),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn row_view<'a>(
        &'a self,
        r: usize,
        font: Font,
        size: f32,
        h: f32,
        number_w: f32,
        col_w: &dyn Fn(usize) -> f32,
        total_w: f32,
        selected_bg: Color,
        border: Color,
        muted: Color,
        danger: Color,
    ) -> Element<'a, Msg> {
        let data = &self.table.rows[r];
        let picked = self.rows.is_some_and(|(a, b, _)| {
            self.order[a.min(b)..=a.max(b).min(self.order.len().saturating_sub(1))].contains(&r)
        });
        let number = container(text((data.line + 1).to_string()).size(size * 0.85).color(muted))
            .width(number_w)
            .height(h)
            .padding([2, 6])
            .align_x(Alignment::End)
            .style(move |_| cell_style(picked.then_some(selected_bg), Color::TRANSPARENT));
        let mut line = row![mouse_area(number).on_press(Msg::SelectRow(r))];
        if let Some(err) = &data.error {
            // JSONL que não é um objeto: o texto da linha inteira, marcado.
            let raw = self.text.split('\n').nth(data.line).unwrap_or_default();
            let tip = format!("⚠ {}   {raw}", fl!("table-invalid-json", error = err.clone()));
            let label = text(tip).size(size).font(font).color(danger).wrapping(text::Wrapping::None);
            return line.push(container(label).width(total_w - number_w).height(h).padding([2, 6]).clip(true)).into();
        }
        for c in 0..self.table.columns.len() {
            let w = col_w(c);
            if let Some(e) = self.editing.as_ref().filter(|e| e.row == RowRef::Row(r) && e.col == c) {
                line = line.push(self.input(e, font, size, w));
                continue;
            }
            let value = self.value(RowRef::Row(r), c);
            let kind = self.table.json_kind(&self.text, RowRef::Row(r), c);
            let shown = value.as_deref().map(first_line).unwrap_or_default().to_string();
            let numeric = match kind {
                Some(k) => k == JsonKind::Number,
                None => !shown.is_empty() && shown.trim().parse::<f64>().is_ok(),
            };
            let mut label = text(shown).size(size).font(font).wrapping(text::Wrapping::None);
            if kind == Some(JsonKind::Null) {
                label = label.color(muted);
            }
            let is_selected = picked || self.selected == Some((RowRef::Row(r), c));
            let cell = container(label)
                .width(w)
                .height(h)
                .padding([2, 6])
                .clip(true)
                .align_x(if numeric { Alignment::End } else { Alignment::Start })
                .style(move |_| cell_style(is_selected.then_some(selected_bg), border));
            line = line.push(
                mouse_area(cell).on_press(Msg::Select(RowRef::Row(r), c)).on_double_click(Msg::StartEdit(RowRef::Row(r), c)),
            );
        }
        line.into()
    }

    fn input<'a>(&self, e: &'a Editing, font: Font, size: f32, width: f32) -> Element<'a, Msg> {
        text_input("", &e.value)
            .id(self.input_id.clone())
            .on_input(Msg::EditInput)
            .on_submit(Msg::CommitEdit)
            .font(font)
            .size(size)
            .padding([1, 5])
            .width(width.max(160.0))
            .into()
    }
}

fn error_text(err: EditError) -> String {
    match err {
        EditError::InvalidJson(m) => fl!("table-invalid-json", error = m),
        EditError::BrokenRow => fl!("table-broken-row"),
        EditError::OutOfRange => fl!("table-out-of-range"),
        EditError::DuplicateColumn => fl!("table-duplicate-column"),
        EditError::NoHeader => fl!("table-no-header"),
        EditError::EmptyName => fl!("table-empty-name"),
    }
}

fn row_height(size: f32) -> f32 {
    (size * 1.7).round()
}

fn first_line(v: &str) -> &str {
    v.split('\n').next().unwrap_or_default()
}

/// Números como números; o resto sem diferenciar maiúsculas; vazio por último nas duas ordens.
fn compare_cells(a: Option<&str>, b: Option<&str>, ascending: bool) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    match (a.filter(|s| !s.is_empty()), b.filter(|s| !s.is_empty())) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Greater,
        (Some(_), None) => Ordering::Less,
        (Some(a), Some(b)) => {
            let ord = match (a.trim().parse::<f64>(), b.trim().parse::<f64>()) {
                (Ok(x), Ok(y)) => x.partial_cmp(&y).unwrap_or(Ordering::Equal),
                _ => a.to_lowercase().cmp(&b.to_lowercase()),
            };
            if ascending { ord } else { ord.reverse() }
        }
    }
}

fn cell_style(background: Option<Color>, border: Color) -> container::Style {
    container::Style {
        background: background.map(Into::into),
        border: iced::Border { color: border.scale_alpha(0.35), width: 0.5, radius: 0.0.into() },
        ..container::Style::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view(text: &str) -> TableView {
        TableView::new(Format::Csv(b','), text, 1)
    }

    #[test]
    fn header_can_be_a_row() {
        let mut t = view("a,b\n1,2\n");
        assert_eq!((t.table.columns.clone(), t.table.rows.len()), (vec!["a".to_string(), "b".into()], 1));
        let _ = t.update(Msg::ToggleHeader(false));
        assert_eq!((t.table.columns.clone(), t.table.rows.len()), (vec!["A".to_string(), "B".into()], 2));
        assert_eq!(t.value(RowRef::Row(0), 0).as_deref(), Some("a"));
        // Relido do texto (uma edição) continua sem cabeçalho.
        t.reload("a,b\n1,2\n3,4\n", 2);
        assert_eq!(t.table.rows.len(), 3);
    }

    #[test]
    fn picked_rows_follow_the_screen_order_and_shift() {
        let mut t = view("n\nc\na\nb\n");
        let _ = t.update(Msg::Sort(0));
        assert_eq!(t.order, [1, 2, 0], "a, b, c");
        let _ = t.update(Msg::SelectRow(1));
        let _ = t.update(Msg::Shift(true));
        let _ = t.update(Msg::SelectRow(0));
        assert_eq!(t.rows, Some((0, 2, false)), "de a até c, pela tela");
        let _ = t.update(Msg::Shift(false));
        let _ = t.update(Msg::SelectRow(2));
        assert_eq!(t.rows, Some((1, 1, false)), "sem Shift: só ela");
        // Shift+↓ estende a partir dela.
        let _ = t.update(Msg::Shift(true));
        let _ = t.update(Msg::Key(Named::ArrowDown));
        assert_eq!(t.rows, Some((1, 2, false)));
        let _ = t.update(Msg::Shift(false));
        let _ = t.update(Msg::Key(Named::Escape));
        assert_eq!(t.rows, None, "Esc tira as linhas antes da célula");
        assert!(t.selected.is_some());
        let _ = t.update(Msg::SelectAll);
        assert_eq!(t.rows, Some((0, 2, true)), "Ctrl+A: todas, com o cabeçalho na cópia");
    }

    #[test]
    fn dragging_a_border_sets_the_width_and_two_clicks_measure_again() {
        let mut t = view("nome\nana\n");
        t.font_size = 10.0; // 6 px por caractere
        let measured = t.width(0);
        let _ = t.update(Msg::ResizeStart(0));
        let _ = t.update(Msg::ResizeMove(100.0));
        let _ = t.update(Msg::ResizeMove(160.0));
        let _ = t.update(Msg::ResizeEnd);
        assert_eq!(t.width(0), measured + 10.0);
        t.reload("nome\nana\nbeatriz\n", 2);
        assert_eq!(t.width(0), measured + 10.0, "a largura arrastada fica depois de reler");
        let _ = t.update(Msg::AutoFit(0));
        assert_eq!(t.width(0), t.widths[0]);
    }

    #[test]
    fn the_text_cursor_picks_the_cell() {
        let text = "a,b\n1,2\n3,4\n";
        let mut t = view(text);
        let _ = t.select_at(text.find('4').unwrap());
        assert_eq!(t.selected, Some((RowRef::Row(1), 1)));
    }

    #[test]
    fn sort_and_filter_change_only_the_order() {
        let text = "nome,n\nbia,10\nana,9\nzé,\n";
        let mut t = view(text);
        assert_eq!(t.order, [0, 1, 2]);
        let _ = t.update(Msg::Sort(1));
        assert_eq!(t.order, [1, 0, 2], "9 antes de 10 (número), vazio por último");
        let _ = t.update(Msg::Sort(1));
        assert_eq!(t.order, [0, 1, 2], "10 antes de 9, vazio ainda por último");
        let _ = t.update(Msg::Sort(0));
        assert_eq!(t.order, [1, 0, 2]);
        let _ = t.update(Msg::Filter("AN".into()));
        assert_eq!(t.order, [1], "só ana tem \"an\" (sem diferenciar maiúsculas)");
        assert_eq!(t.text, text, "o texto não muda");
    }

    #[test]
    fn rows_and_columns_from_the_bar() {
        let text = "nome,n\nana,1\nbia,2\n";
        let mut t = view(text);
        // Linha nova depois da escolhida; depois de reler, a célula dela fica escolhida.
        let _ = t.update(Msg::Select(RowRef::Row(0), 1));
        let Action::Edit(edits) = t.update(Msg::AddRow) else { panic!() };
        let text = tea_table::apply_all(text, &edits);
        assert_eq!(text, "nome,n\nana,1\n,\nbia,2\n");
        t.reload(&text, 2);
        assert_eq!(t.selected, Some((RowRef::Row(1), 1)));
        // Apagar as linhas escolhidas pelo número (Delete).
        let _ = t.update(Msg::SelectRow(1));
        assert!(t.wants(Named::Delete));
        let Action::Edit(edits) = t.update(Msg::Key(Named::Delete)) else { panic!() };
        let text = tea_table::apply_all(&text, &edits);
        assert_eq!(text, "nome,n\nana,1\nbia,2\n");
        t.reload(&text, 3);
        // Coluna nova depois da escolhida, com o nome escolhido para renomear (Enter).
        let _ = t.update(Msg::Select(RowRef::Row(0), 0));
        let Action::Edit(edits) = t.update(Msg::AddColumn) else { panic!() };
        let text = tea_table::apply_all(&text, &edits);
        assert_eq!(text, format!("nome,{},n\nana,,1\nbia,,2\n", fl!("table-new-column", number = 3)));
        t.reload(&text, 4);
        assert_eq!(t.selected, Some((RowRef::Header, 1)));
        let _ = t.update(Msg::Key(Named::Enter));
        let _ = t.update(Msg::EditInput("obs".into()));
        let Action::Edit(edits) = t.update(Msg::CommitEdit) else { panic!() };
        let text = tea_table::apply_all(&text, &edits);
        assert_eq!(text, "nome,obs,n\nana,,1\nbia,,2\n");
        t.reload(&text, 5);
        let _ = t.update(Msg::Select(RowRef::Row(1), 2));
        let Action::Edit(edits) = t.update(Msg::DeleteColumn) else { panic!() };
        assert_eq!(tea_table::apply_all(&text, &edits), "nome,obs\nana,\nbia,\n");
    }

    #[test]
    fn jsonl_header_renames_the_key() {
        let text = "{\"id\": 1}\n{\"id\": 2, \"x\": 0}\n";
        let mut t = TableView::new(Format::Jsonl, text, 1);
        let _ = t.update(Msg::StartEdit(RowRef::Header, 0));
        let _ = t.update(Msg::EditInput("x".into()));
        assert!(matches!(t.update(Msg::CommitEdit), Action::Task(_)), "chave repetida: continua editando, com o erro");
        assert!(t.error.is_some());
        let _ = t.update(Msg::EditInput("codigo".into()));
        let Action::Edit(edits) = t.update(Msg::CommitEdit) else { panic!() };
        assert_eq!(tea_table::apply_all(text, &edits), "{\"codigo\": 1}\n{\"codigo\": 2, \"x\": 0}\n");
    }

    #[test]
    fn commit_returns_the_edit_and_reload_follows() {
        let text = "nome,n\nana,1\n";
        let mut t = view(text);
        let _ = t.update(Msg::StartEdit(RowRef::Row(0), 0));
        let _ = t.update(Msg::EditInput("ana, b".into()));
        let Action::Edit(edits) = t.update(Msg::CommitEdit) else { panic!("sem edição") };
        let new = tea_table::apply_all(text, &edits);
        assert_eq!(new, "nome,n\n\"ana, b\",1\n");
        t.reload(&new, 2);
        assert_eq!(t.value(RowRef::Row(0), 0).as_deref(), Some("ana, b"));
        // Sem mudança: nada a aplicar.
        let _ = t.update(Msg::StartEdit(RowRef::Row(0), 1));
        assert!(matches!(t.update(Msg::CommitEdit), Action::None));
    }

    #[test]
    fn invalid_json_keeps_editing_with_an_error() {
        let text = "{\"id\": 1}\n";
        let mut t = TableView::new(Format::Jsonl, text, 1);
        let _ = t.update(Msg::StartEdit(RowRef::Row(0), 0));
        let _ = t.update(Msg::EditInput("um".into()));
        assert!(matches!(t.update(Msg::CommitEdit), Action::Task(_)));
        assert!(t.error.is_some());
        assert!(t.editing.is_some());
    }

    #[test]
    fn arrows_move_in_screen_order() {
        let mut t = view("n\n3\n1\n2\n");
        let _ = t.update(Msg::Sort(0));
        let _ = t.update(Msg::Key(Named::ArrowDown));
        assert_eq!(t.selected, Some((RowRef::Row(1), 0)), "a primeira na tela é o 1");
        let _ = t.update(Msg::Key(Named::ArrowDown));
        assert_eq!(t.selected, Some((RowRef::Row(2), 0)));
        let _ = t.update(Msg::Key(Named::ArrowUp));
        let _ = t.update(Msg::Key(Named::ArrowUp));
        assert_eq!(t.selected, Some((RowRef::Header, 0)));
        let Action::ShowText(Some(at)) = t.update(Msg::ShowText) else { panic!() };
        assert_eq!(at, 0);
    }
}
