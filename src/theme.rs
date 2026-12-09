use egui::{Color32, Visuals};
pub const BG: Color32 = Color32::from_rgb(11, 12, 25);
pub const PANEL: Color32 = Color32::from_rgb(22, 23, 43);
pub const PANEL2: Color32 = Color32::from_rgb(29, 28, 56);
pub const PURPLE: Color32 = Color32::from_rgb(126, 91, 255);
pub const TEXT: Color32 = Color32::from_rgb(226, 225, 249);
pub const MUTED: Color32 = Color32::from_rgb(142, 143, 180);
pub fn apply(ctx: &egui::Context) {
    let mut v = Visuals::dark();
    v.panel_fill = BG;
    v.window_fill = PANEL;
    v.override_text_color = Some(TEXT);
    v.selection.bg_fill = Color32::from_rgb(75, 53, 160);
    v.widgets.noninteractive.bg_fill = PANEL;
    v.widgets.inactive.bg_fill = PANEL2;
    v.widgets.hovered.bg_fill = Color32::from_rgb(56, 45, 104);
    v.widgets.active.bg_fill = PURPLE;
    v.widgets.noninteractive.corner_radius = egui::CornerRadius::same(10);
    v.widgets.inactive.corner_radius = egui::CornerRadius::same(10);
    v.widgets.hovered.corner_radius = egui::CornerRadius::same(10);
    ctx.set_visuals(v);
}
pub fn card() -> egui::Frame {
    egui::Frame::new()
        .fill(Color32::from_rgba_unmultiplied(22, 23, 43, 190))
        .stroke(egui::Stroke::new(1.0, Color32::from_rgb(48, 45, 83)))
        .corner_radius(egui::CornerRadius::same(16))
        .inner_margin(12)
}
