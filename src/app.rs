use crate::{
    db::{self, Cell, DbObject, Page, Request, Response, Structure},
    theme,
};
use egui::{Color32, RichText};
use std::{
    path::PathBuf,
    sync::mpsc::{Receiver, Sender},
};
#[derive(PartialEq, Clone, Copy)]
enum Tab {
    Data,
    Structure,
}
pub struct ViewerApp {
    tx: Sender<Request>,
    rx: Receiver<Response>,
    path: Option<PathBuf>,
    objects: Vec<DbObject>,
    selected: Option<String>,
    tab: Tab,
    page: Option<Page>,
    structure: Option<Structure>,
    offset: i64,
    status: String,
    loading: bool,
    table_search: String,
    row_search: String,
    sort_column: Option<usize>,
    sort_ascending: bool,
    selected_cell: Option<(String, String)>,
}
impl ViewerApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::apply(&cc.egui_ctx);
        let (tx, rx) = db::spawn_worker();
        Self {
            tx,
            rx,
            path: None,
            objects: vec![],
            selected: None,
            tab: Tab::Data,
            page: None,
            structure: None,
            offset: 0,
            status: "Готово".into(),
            loading: false,
            table_search: String::new(),
            row_search: String::new(),
            sort_column: None,
            sort_ascending: true,
            selected_cell: None,
        }
    }
    fn open(&mut self, path: PathBuf) {
        self.loading = true;
        self.status = "Открытие базы данных…".into();
        let _ = self.tx.send(Request::Open(path));
    }
    fn select(&mut self, name: String) {
        self.selected = Some(name.clone());
        self.offset = 0;
        self.page = None;
        self.loading = true;
        let _ = self.tx.send(Request::Fetch(name, 0));
    }
    fn poll(&mut self, ctx: &egui::Context) {
        while let Ok(r) = self.rx.try_recv() {
            self.loading = false;
            match r {
                Response::Opened(p, o) => {
                    self.path = Some(p);
                    self.objects = o;
                    self.selected = None;
                    self.page = None;
                    self.status = "Подключено · только чтение".into();
                }
                Response::Page(p) => {
                    self.page = Some(p);
                    self.status = "Данные загружены".into();
                }
                Response::Structure(s) => {
                    self.structure = Some(s);
                }
                Response::Error(e) => self.status = format!("Ошибка: {e}"),
            }
            ctx.request_repaint();
        }
    }
    fn open_dialog(&mut self) {
        if let Some(p) = rfd::FileDialog::new()
            .add_filter("SQLite database", &["db", "sqlite", "sqlite3"])
            .add_filter("All files", &["*"])
            .pick_file()
        {
            self.open(p)
        }
    }
}
impl eframe::App for ViewerApp {
    fn ui(&mut self, root_ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = root_ui.ctx().clone();
        theme::apply(&ctx);
        self.poll(&ctx);
        let time = ctx.input(|i| i.time);
        ctx.request_repaint_after(std::time::Duration::from_millis(40));
        let full = root_ui.max_rect();
        root_ui.painter().rect_filled(full, 0, theme::BG);
        let drift = (time * 0.22).sin() as f32;
        let pulse = ((time * 0.7).sin() * 0.5 + 0.5) as u8;
        radial_glow(
            root_ui.painter(),
            egui::pos2(
                full.left() + full.width() * (0.2 + drift * 0.04),
                full.top() + 270.0,
            ),
            310.0,
            Color32::from_rgb(73, 87, 255),
            82 + pulse / 2,
        );
        radial_glow(
            root_ui.painter(),
            egui::pos2(full.right() - 45.0, full.bottom() - 75.0 - drift * 35.0),
            360.0,
            Color32::from_rgb(137, 60, 255),
            94 + pulse,
        );
        let dropped = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .map(|f| f.path().to_path_buf())
                .next()
        });
        if let Some(p) = dropped {
            self.open(p)
        }
        egui::Panel::top("top")
            .frame(
                egui::Frame::new()
                    .fill(Color32::from_rgba_unmultiplied(17, 17, 38, 235))
                    .stroke(egui::Stroke::new(1.0, Color32::from_rgb(49, 43, 90)))
                    .inner_margin(egui::Margin::symmetric(16, 8)),
            )
            .show(root_ui, |ui| {
                let drag_rect = ui.max_rect();
                let drag = ui.interact(
                    drag_rect,
                    ui.scope_id().with("titlebar_drag"),
                    egui::Sense::click_and_drag(),
                );
                if drag.drag_started() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                }
                if drag.double_clicked() {
                    let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
                }
                ui.horizontal(|ui| {
                    ui.label(RichText::new("◉").size(24.).color(theme::PURPLE));
                    ui.label(RichText::new("SQLite Viewer").size(17.).strong());
                    ui.add_space(6.0);
                    ui.label(RichText::new("v0.1.0").size(11.).color(theme::MUTED));
                    ui.add_space(14.);
                    if gradient_button(ui, "▱  Открыть файл", [145.0, 34.0], true).clicked()
                    {
                        self.open_dialog()
                    }
                    ui.add_space(8.);
                    let path_response = ui.label(
                        RichText::new(
                            self.path
                                .as_ref()
                                .map(|p| p.display().to_string())
                                .unwrap_or_else(|| {
                                    "Перетащите файл сюда или выберите базу данных".into()
                                }),
                        )
                        .color(theme::MUTED),
                    );
                    path_response.on_hover_text(
                        self.path
                            .as_ref()
                            .map(|p| p.display().to_string())
                            .unwrap_or_default(),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if chrome_button(ui, "×", Color32::from_rgb(210, 83, 110)).clicked() {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                        let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                        if chrome_button(ui, if maximized { "❐" } else { "□" }, theme::PURPLE)
                            .clicked()
                        {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
                        }
                        if chrome_button(ui, "—", theme::PURPLE).clicked() {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                        }
                        ui.add_space(10.0);
                        let (c, s) = if self.loading {
                            (Color32::YELLOW, "Загрузка")
                        } else if self.path.is_some() {
                            (Color32::from_rgb(52, 205, 150), "Только чтение")
                        } else {
                            (theme::MUTED, "Не подключено")
                        };
                        ui.colored_label(c, format!("● {s}"));
                    });
                });
            });
        egui::Panel::left("objects")
            .resizable(true)
            .default_size(240.)
            .min_size(190.)
            .frame(theme::card())
            .show(root_ui, |ui| {
                ui.horizontal(|ui| {
                    ui.heading("Таблицы");
                    ui.label(RichText::new(format!("{}", self.objects.len())).color(theme::MUTED));
                });
                ui.separator();
                ui.add(
                    egui::TextEdit::singleline(&mut self.table_search).hint_text("⌕  Поиск таблиц"),
                );
                if self.objects.is_empty() {
                    ui.label(RichText::new("Откройте базу данных").color(theme::MUTED));
                }
                let mut chosen = None;
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for o in &self.objects {
                        if !self.table_search.is_empty()
                            && !o
                                .name
                                .to_lowercase()
                                .contains(&self.table_search.to_lowercase())
                        {
                            continue;
                        }
                        let active = self.selected.as_deref() == Some(&o.name);
                        let label = match o.count {
                            Some(n) => format!("▦  {}     {}", o.name, n),
                            None => format!("◇  {}  · view", o.name),
                        };
                        if gradient_button(ui, &label, [ui.available_width(), 38.0], active)
                            .clicked()
                        {
                            chosen = Some(o.name.clone());
                        }
                    }
                });
                if let Some(n) = chosen {
                    self.select(n)
                }
            });
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(Color32::from_rgba_unmultiplied(10, 11, 25, 166))
                    .inner_margin(egui::Margin::same(10)),
            )
            .show(root_ui, |ui| {
                let rect = ui.max_rect();
                radial_glow(
                    ui.painter(),
                    egui::pos2(rect.right() - 45.0, rect.bottom() - 20.0),
                    190.0,
                    Color32::from_rgb(112, 64, 240),
                    64,
                );
                radial_glow(
                    ui.painter(),
                    egui::pos2(rect.left() + 25.0, rect.top() + 80.0),
                    150.0,
                    Color32::from_rgb(47, 83, 220),
                    48,
                );
                ui.horizontal(|ui| {
                    for (t, label) in [(Tab::Data, "▦  Данные"), (Tab::Structure, "⬡  Структура")]
                    {
                        let clicked =
                            gradient_button(ui, label, [126.0, 38.0], self.tab == t).clicked();
                        if clicked {
                            self.tab = t;
                            if t == Tab::Structure {
                                if let Some(n) = &self.selected {
                                    let _ = self.tx.send(Request::Structure(n.clone()));
                                }
                            }
                        }
                    }
                });
                ui.add_space(8.);
                if self.path.is_none() {
                    ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
                        ui.add_space(110.);
                        let (icon_rect, _) =
                            ui.allocate_exact_size(egui::vec2(120.0, 112.0), egui::Sense::hover());
                        draw_database_icon(ui, icon_rect.center(), time as f32);
                        ui.add_space(14.);
                        ui.heading("Ваша база данных — в одном окне");
                        ui.label(
                            RichText::new(
                                "Перетащите SQLite-файл сюда или нажмите кнопку, чтобы открыть его",
                            )
                            .color(theme::MUTED),
                        );
                        ui.add_space(18.);
                        if gradient_button(ui, "▱  Открыть файл", [178.0, 42.0], true).clicked()
                        {
                            self.open_dialog()
                        }
                    });
                    return;
                }
                if self.selected.is_none() {
                    ui.centered_and_justified(|ui| ui.label("Выберите таблицу слева"));
                    return;
                }
                if self.tab == Tab::Data {
                    if let Some(page) = self.page.clone() {
                        let mut p = page.clone();
                        if let Some(col) = self.sort_column.filter(|i| *i < p.columns.len()) {
                            p.rows.sort_by(|a, b| {
                                let av = cell_text(a.get(col));
                                let bv = cell_text(b.get(col));
                                let order = match (av.parse::<f64>(), bv.parse::<f64>()) {
                                    (Ok(a), Ok(b)) => a.total_cmp(&b),
                                    _ => av.to_lowercase().cmp(&bv.to_lowercase()),
                                };
                                if self.sort_ascending {
                                    order
                                } else {
                                    order.reverse()
                                }
                            });
                        }
                        if !self.row_search.is_empty() {
                            let needle = self.row_search.to_lowercase();
                            p.rows.retain(|row| {
                                row.iter().any(|cell| {
                                    cell_text(Some(cell)).to_lowercase().contains(&needle)
                                })
                            });
                        }
                        let mut export_clicked = false;
                        ui.horizontal(|ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut self.row_search)
                                    .desired_width(250.0)
                                    .hint_text("⌕  Поиск в строках страницы"),
                            );
                            if ui.button("Экспорт CSV").clicked() {
                                export_clicked = true;
                            }
                            ui.label(
                                RichText::new(format!(
                                    "{} строк · фильтр на этой странице",
                                    p.rows.len()
                                ))
                                .small()
                                .color(theme::MUTED),
                            );
                        });
                        if export_clicked {
                            match export_csv(&p) {
                                Ok(Some(path)) => {
                                    self.status = format!("CSV сохранён: {}", path.display())
                                }
                                Ok(None) => {}
                                Err(e) => self.status = format!("Ошибка экспорта CSV: {e}"),
                            }
                        }
                        let mut sort_request = None;
                        let mut opened_cell = None;
                        egui::ScrollArea::both()
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                egui_extras::TableBuilder::new(ui)
                                    .striped(true)
                                    .resizable(true)
                                    .column(egui_extras::Column::initial(70.).at_least(50.))
                                    .columns(
                                        egui_extras::Column::initial(170.).at_least(80.),
                                        p.columns.len().saturating_sub(1),
                                    )
                                    .header(30., |mut h| {
                                        for (index, c) in p.columns.iter().enumerate() {
                                            h.col(|ui| {
                                                let arrow = if self.sort_column == Some(index) {
                                                    if self.sort_ascending {
                                                        " ↑"
                                                    } else {
                                                        " ↓"
                                                    }
                                                } else {
                                                    ""
                                                };
                                                if ui
                                                    .button(
                                                        RichText::new(format!("{c}{arrow}"))
                                                            .strong(),
                                                    )
                                                    .on_hover_text("Нажмите, чтобы сортировать")
                                                    .clicked()
                                                {
                                                    sort_request = Some(index);
                                                }
                                            });
                                        }
                                    })
                                    .body(|mut body| {
                                        for row in &p.rows {
                                            body.row(28., |mut r| {
                                                for (index, cell) in row.iter().enumerate() {
                                                    r.col(|ui| match cell {
                                                        Cell::Null => {
                                                            let response = ui.add(
                                                                egui::Label::new(
                                                                    RichText::new("NULL")
                                                                        .color(theme::MUTED)
                                                                        .italics(),
                                                                )
                                                                .sense(egui::Sense::click()),
                                                            );
                                                            if response.clicked() {
                                                                opened_cell = Some((
                                                                    p.columns
                                                                        .get(index)
                                                                        .cloned()
                                                                        .unwrap_or_default(),
                                                                    "NULL".to_owned(),
                                                                ));
                                                            }
                                                        }
                                                        Cell::Blob(n) => {
                                                            let value = format!("<BLOB {n} bytes>");
                                                            let response = ui.add(
                                                                egui::Label::new(
                                                                    RichText::new(value.clone())
                                                                        .color(Color32::from_rgb(
                                                                            178, 145, 255,
                                                                        )),
                                                                )
                                                                .sense(egui::Sense::click()),
                                                            );
                                                            if response.clicked() {
                                                                opened_cell = Some((
                                                                    p.columns
                                                                        .get(index)
                                                                        .cloned()
                                                                        .unwrap_or_default(),
                                                                    value,
                                                                ));
                                                            }
                                                        }
                                                        Cell::Text(s) => {
                                                            let response =
                                                                ui
                                                                    .add(
                                                                        egui::Label::new(s)
                                                                            .truncate()
                                                                            .sense(
                                                                                egui::Sense::click(
                                                                                ),
                                                                            ),
                                                                    )
                                                                    .on_hover_text(s);
                                                            if response.clicked() {
                                                                opened_cell = Some((
                                                                    p.columns
                                                                        .get(index)
                                                                        .cloned()
                                                                        .unwrap_or_default(),
                                                                    s.clone(),
                                                                ));
                                                            }
                                                        }
                                                    });
                                                }
                                            });
                                        }
                                    });
                            });
                        ui.add_space(6.);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!(
                                    "{} строк · {} мс",
                                    self.objects
                                        .iter()
                                        .find(|o| Some(o.name.as_str()) == self.selected.as_deref())
                                        .and_then(|o| o.count)
                                        .unwrap_or(0),
                                    p.elapsed_ms
                                ))
                                .color(theme::MUTED),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if p.has_more && ui.button("Следующая →").clicked() {
                                        self.offset += 1000;
                                        if let Some(n) = &self.selected {
                                            let _ = self
                                                .tx
                                                .send(Request::Fetch(n.clone(), self.offset));
                                            self.loading = true;
                                        }
                                    }
                                    if self.offset > 0 && ui.button("← Назад").clicked() {
                                        self.offset = (self.offset - 1000).max(0);
                                        if let Some(n) = &self.selected {
                                            let _ = self
                                                .tx
                                                .send(Request::Fetch(n.clone(), self.offset));
                                            self.loading = true;
                                        }
                                    }
                                    ui.label(format!("Страница {}", self.offset / 1000 + 1));
                                },
                            );
                        });
                        if let Some(index) = sort_request {
                            if self.sort_column == Some(index) {
                                self.sort_ascending = !self.sort_ascending;
                            } else {
                                self.sort_column = Some(index);
                                self.sort_ascending = true;
                            }
                        }
                        if opened_cell.is_some() {
                            self.selected_cell = opened_cell;
                        }
                    } else {
                        ui.centered_and_justified(|ui| ui.spinner());
                    }
                } else if let Some(s) = &self.structure {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        ui.heading("Колонки");
                        egui::Grid::new("cols").striped(true).show(ui, |ui| {
                            ui.strong("Имя");
                            ui.strong("Тип");
                            ui.strong("Ограничения");
                            ui.end_row();
                            for c in &s.columns {
                                ui.label(&c.name);
                                ui.label(if c.data_type.is_empty() {
                                    "—"
                                } else {
                                    &c.data_type
                                });
                                ui.label(format!(
                                    "{}{}",
                                    if c.pk > 0 {
                                        format!("PK{}", c.pk)
                                    } else {
                                        String::new()
                                    },
                                    if c.not_null { "  NOT NULL" } else { "" }
                                ));
                                ui.end_row();
                            }
                        });
                        ui.add_space(16.);
                        ui.heading("Индексы");
                        for i in &s.indexes {
                            ui.label(format!(
                                "{}{}  ({})",
                                i.name,
                                if i.unique { " · UNIQUE" } else { "" },
                                i.columns
                            ));
                        }
                        ui.add_space(16.);
                        ui.heading("Внешние ключи");
                        if s.foreign_keys.is_empty() {
                            ui.label(RichText::new("Нет внешних ключей").color(theme::MUTED));
                        }
                        for f in &s.foreign_keys {
                            ui.label(format!("{} → {}.{}", f.from, f.table, f.to));
                        }
                    });
                } else {
                    ui.centered_and_justified(|ui| ui.spinner());
                }
            });
        egui::Panel::bottom("status")
            .frame(
                egui::Frame::new()
                    .fill(Color32::from_rgb(14, 15, 31))
                    .inner_margin(egui::Margin::symmetric(18, 8)),
            )
            .show(root_ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&self.status).color(
                        if self.status.starts_with("Ошибка") {
                            Color32::LIGHT_RED
                        } else {
                            theme::MUTED
                        },
                    ));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new("SQLite · Read Only").color(theme::MUTED));
                    });
                });
            });
        if self.loading {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
        if let Some((column, value)) = &mut self.selected_cell {
            let mut open = true;
            egui::Window::new(format!("Ячейка · {column}"))
                .open(&mut open)
                .resizable(true)
                .default_width(560.0)
                .show(&ctx, |ui| {
                    ui.label(RichText::new(format!("Колонка: {column}")).color(theme::MUTED));
                    ui.add(
                        egui::TextEdit::multiline(value)
                            .code_editor()
                            .desired_width(f32::INFINITY)
                            .desired_rows(14),
                    );
                    if ui.button("Копировать значение").clicked() {
                        ui.ctx().copy_text(value.clone());
                    }
                });
            if !open {
                self.selected_cell = None;
            }
        }
    }
}

fn export_csv(page: &Page) -> Result<Option<PathBuf>, std::io::Error> {
    let Some(path) = rfd::FileDialog::new()
        .set_file_name("export.csv")
        .add_filter("CSV", &["csv"])
        .save_file()
    else {
        return Ok(None);
    };
    let mut csv = String::new();
    let mut write_record = |values: Vec<String>| {
        csv.push_str(
            &values
                .into_iter()
                .map(|v| format!("\"{}\"", v.replace('"', "\"\"")))
                .collect::<Vec<_>>()
                .join(","),
        );
        csv.push_str("\r\n");
    };
    write_record(page.columns.clone());
    for row in &page.rows {
        write_record(
            row.iter()
                .map(|cell| match cell {
                    Cell::Null => String::new(),
                    Cell::Text(s) => s.clone(),
                    Cell::Blob(n) => format!("<BLOB {n} bytes>"),
                })
                .collect(),
        );
    }
    std::fs::write(&path, csv)?;
    Ok(Some(path))
}

fn cell_text(cell: Option<&Cell>) -> String {
    match cell {
        Some(Cell::Null) | None => String::new(),
        Some(Cell::Text(s)) => s.clone(),
        Some(Cell::Blob(n)) => format!("<BLOB {n} bytes>"),
    }
}

fn gradient_button(
    ui: &mut egui::Ui,
    text: &str,
    size: [f32; 2],
    selected: bool,
) -> egui::Response {
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(size[0], size[1]), egui::Sense::click());
    let painter = ui.painter();
    let rounding = egui::CornerRadius::same(12);
    if response.hovered() {
        painter.rect_filled(
            rect.expand(3.0),
            rounding,
            Color32::from_rgba_unmultiplied(112, 72, 255, 32),
        );
    }
    let left = if selected && response.is_pointer_button_down_on() {
        [78.0, 51.0, 188.0]
    } else if selected {
        [112.0, 77.0, 239.0]
    } else if response.hovered() {
        [74.0, 53.0, 139.0]
    } else {
        [39.0, 30.0, 78.0]
    };
    let right = if selected && response.hovered() {
        [115.0, 83.0, 248.0]
    } else if selected {
        [65.0, 43.0, 163.0]
    } else if response.hovered() {
        [70.0, 48.0, 133.0]
    } else {
        [52.0, 37.0, 103.0]
    };
    let bottom_left = [left[0] * 0.72, left[1] * 0.72, left[2] * 0.86];
    let bottom_right = [right[0] * 0.72, right[1] * 0.72, right[2] * 0.86];
    let phase = ((ui.ctx().input(|i| i.time) as f32 * 0.48) % 1.35) - 0.18;
    let color_at = |x: f32, y: f32| {
        let mut rgb = [0u8; 3];
        for i in 0..3 {
            let top = left[i] + (right[i] - left[i]) * x;
            let bottom = bottom_left[i] + (bottom_right[i] - bottom_left[i]) * x;
            let base = top + (bottom - top) * y;
            let shimmer = if response.hovered() {
                (1.0 - ((x - phase) / 0.28).abs()).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let lift = [42.0, 29.0, 67.0][i] * shimmer;
            rgb[i] = (base + lift).clamp(0.0, 255.0).round() as u8;
        }
        Color32::from_rgb(rgb[0], rgb[1], rgb[2])
    };
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(rect.center(), color_at(0.5, 0.5));
    let radius = 12.0_f32.min(rect.height() * 0.45);
    let mut outline = Vec::with_capacity(28);
    for (cx, cy, start) in [
        (rect.right() - radius, rect.top() + radius, -90.0_f32),
        (rect.right() - radius, rect.bottom() - radius, 0.0),
        (rect.left() + radius, rect.bottom() - radius, 90.0),
        (rect.left() + radius, rect.top() + radius, 180.0),
    ] {
        for step in 0..=6 {
            let angle = (start + step as f32 * 15.0).to_radians();
            outline.push(egui::pos2(
                cx + radius * angle.cos(),
                cy + radius * angle.sin(),
            ));
        }
    }
    for point in &outline {
        let x = ((point.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
        let y = ((point.y - rect.top()) / rect.height()).clamp(0.0, 1.0);
        mesh.colored_vertex(*point, color_at(x, y));
    }
    for i in 0..outline.len() {
        mesh.add_triangle(0, 1 + i as u32, 1 + ((i + 1) % outline.len()) as u32);
    }
    painter.add(egui::Shape::mesh(mesh));
    painter.rect_stroke(
        rect,
        rounding,
        egui::Stroke::new(1.0, Color32::from_rgba_unmultiplied(178, 149, 255, 110)),
        egui::StrokeKind::Inside,
    );
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        text,
        egui::FontId::proportional(14.0),
        Color32::WHITE,
    );
    response
}

fn radial_glow(
    painter: &egui::Painter,
    center: egui::Pos2,
    radius: f32,
    color: Color32,
    alpha: u8,
) {
    const SEGMENTS: usize = 64;
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(
        center,
        Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha),
    );
    let rings = [(0.42_f32, alpha * 2 / 3), (0.75, alpha / 3), (1.0, 0)];
    for (ring_radius, ring_alpha) in rings {
        for i in 0..SEGMENTS {
            let angle = std::f32::consts::TAU * i as f32 / SEGMENTS as f32;
            let point = center + egui::vec2(angle.cos(), angle.sin()) * (radius * ring_radius);
            mesh.colored_vertex(
                point,
                Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), ring_alpha),
            );
        }
    }
    for i in 0..SEGMENTS {
        let a = 1 + i as u32;
        let b = 1 + ((i + 1) % SEGMENTS) as u32;
        mesh.add_triangle(0, a, b);
    }
    for ring in 0..2 {
        let inner = 1 + (ring * SEGMENTS) as u32;
        let outer = inner + SEGMENTS as u32;
        for i in 0..SEGMENTS as u32 {
            let next = (i + 1) % SEGMENTS as u32;
            mesh.add_triangle(inner + i, outer + i, outer + next);
            mesh.add_triangle(inner + i, outer + next, inner + next);
        }
    }
    painter.add(egui::Shape::mesh(mesh));
}

fn draw_database_icon(ui: &egui::Ui, center: egui::Pos2, time: f32) {
    let painter = ui.painter();
    let body = egui::Rect::from_center_size(center, egui::vec2(68.0, 66.0));
    radial_glow(painter, center, 70.0, Color32::from_rgb(136, 81, 255), 52);
    painter.rect_filled(
        body,
        egui::CornerRadius::same(15),
        Color32::from_rgb(45, 34, 104),
    );
    painter.rect_stroke(
        body,
        egui::CornerRadius::same(15),
        egui::Stroke::new(1.4, Color32::from_rgb(165, 137, 255)),
        egui::StrokeKind::Inside,
    );
    for y in [-17.0, 5.0, 27.0] {
        painter.add(egui::Shape::ellipse_filled(
            center + egui::vec2(0.0, y),
            egui::vec2(27.0, 9.0),
            Color32::from_rgb(131, 91, 255),
        ));
        painter.add(egui::Shape::ellipse_stroke(
            center + egui::vec2(0.0, y),
            egui::vec2(27.0, 9.0),
            egui::Stroke::new(1.2, Color32::from_rgb(205, 191, 255)),
        ));
    }
    let orbit_angle = time * 0.38;
    let orbit = (0..65)
        .map(|i| {
            let a = orbit_angle + i as f32 * std::f32::consts::TAU / 64.0;
            center + egui::vec2(a.cos() * 50.0, a.sin() * 20.0)
        })
        .collect::<Vec<_>>();
    painter.add(egui::Shape::line(
        orbit,
        egui::Stroke::new(1.6, Color32::from_rgba_unmultiplied(167, 139, 255, 170)),
    ));
}

fn chrome_button(ui: &mut egui::Ui, glyph: &str, accent: Color32) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(38.0, 30.0), egui::Sense::click());
    if response.hovered() {
        ui.painter().rect_filled(
            rect,
            egui::CornerRadius::same(7),
            accent.gamma_multiply(0.28),
        );
    }
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        glyph,
        egui::FontId::proportional(19.0),
        if response.hovered() {
            Color32::WHITE
        } else {
            theme::MUTED
        },
    );
    response
}
