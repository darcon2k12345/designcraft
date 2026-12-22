//! Help › About Patronus Design: tabs About · Contributors · Models. About is the splash with the
//! Patronus mark, version, and Request Support button; Contributors and Models are the compiled-in
//! credits (`crate::credits`).

use egui::{Color32, Rect, Sense, Stroke, pos2, vec2};
use patronusdesign_engine::links;
use serde_json::json;

use crate::DesignApp;
use crate::theme::{Tokens, semibold};

/// Patronus Design accent colour (the green of its shield icon).
pub const BRAND: Color32 = Color32::from_rgb(0x4f, 0xc3, 0x6a);
/// Colour of the Request Support buttons (high-contrast blue for white text).
pub const SUPPORT_BG: Color32 = Color32::from_rgb(0x25, 0x63, 0xeb);
const SUPPORT_BG_HOVER: Color32 = Color32::from_rgb(0x1d, 0x4e, 0xd8);

/// The About window's tabs, in `UiState::about_tab` order (`help.about {tab}` names them in lowercase).
pub const ABOUT_TABS: [&str; 3] = ["About", "Contributors", "Models"];

/// Paint the Patronus badge (a rounded square with a "P") into `rect`, centred and square.
pub fn paint_mark(ui: &egui::Ui, rect: Rect, color: Color32) {
    let side = rect.width().min(rect.height());
    let r = Rect::from_center_size(rect.center(), vec2(side, side));
    ui.painter().rect_filled(r, side * 0.22, color);
    ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, "P", egui::FontId::proportional(side * 0.62), Color32::WHITE);
}

/// An envelope glyph (drawn in code) for Request Support buttons.
pub fn paint_mail_icon(p: &egui::Painter, c: egui::Pos2, s: f32, color: Color32) {
    let body = Rect::from_center_size(c, vec2(s, s * 0.72));
    let stroke = Stroke::new((s * 0.11).max(1.2), color);
    p.rect_stroke(body, s * 0.12, stroke, egui::StrokeKind::Inside);
    let mid = pos2(body.center().x, body.center().y + s * 0.06);
    p.line_segment([pos2(body.left() + s * 0.08, body.top() + s * 0.08), mid], stroke);
    p.line_segment([pos2(body.right() - s * 0.08, body.top() + s * 0.08), mid], stroke);
}

/// The Request Support button's size for `label`: `min`, widened when the label would not fit inside it.
pub fn support_button_size(ctx: &egui::Context, label: &str, min: egui::Vec2) -> egui::Vec2 {
    let galley = crate::rtl::plain(ctx, label, semibold((min.y * 0.42).max(11.0)), Color32::WHITE);
    egui::vec2(min.x.max(min.y * 0.5 + 8.0 + galley.size().x + min.y), min.y)
}

/// The Request Support button. Returns true when clicked. `size` is the minimum: a longer label
/// widens the button (see `support_button_size`) rather than spilling out of it.
pub fn support_button(ui: &mut egui::Ui, label: &str, size: egui::Vec2) -> bool {
    let size = support_button_size(ui.ctx(), label, size);
    let icon = size.y * 0.5;
    let font = semibold((size.y * 0.42).max(11.0));
    let galley = crate::rtl::plain(ui.ctx(), label, font, Color32::WHITE);
    let total = icon + 8.0 + galley.size().x;
    let (r, resp) = ui.allocate_exact_size(size, Sense::click());
    let resp = resp.on_hover_text(links::SUPPORT_EMAIL).on_hover_cursor(egui::CursorIcon::PointingHand);
    let fill = if resp.hovered() { SUPPORT_BG_HOVER } else { SUPPORT_BG };
    ui.painter().rect_filled(r, size.y / 2.0, fill);
    let x0 = r.center().x - total / 2.0;
    paint_mail_icon(ui.painter(), pos2(x0 + icon / 2.0, r.center().y), icon, Color32::WHITE);
    ui.painter().galley(pos2(x0 + icon + 8.0, r.center().y - galley.size().y / 2.0), galley, Color32::WHITE);
    resp.clicked()
}

pub fn show(app: &mut DesignApp, ctx: &egui::Context) {
    if !app.ui.about {
        return;
    }
    let t = Tokens::get(ctx);
    let mut open_support = false;
    let area = egui::Id::unique("about");
    let instance = area.with("placement");
    let resp = crate::modal_drag::modal(ctx, area, instance).show(ctx, |ui| {
        ui.set_width(if app.ui.about_tab == 0 { 460.0 } else { 820.0_f32.min(ctx.content_rect().width() - 40.0).max(460.0) });
        // The tab row is the title row. The tabs register after the drag area, so they stay clickable.
        let margin = egui::Frame::popup(ui.style()).inner_margin;
        let top = ui.cursor().top();
        let title_row = Rect::from_min_max(
            pos2(ui.max_rect().left() - margin.leftf(), top - margin.topf()),
            pos2(ui.max_rect().right() + margin.rightf(), top + ui.spacing().interact_size.y),
        );
        crate::modal_drag::title_drag(ui, instance, title_row);
        ui.horizontal(|ui| {
            for (i, l) in ABOUT_TABS.iter().enumerate() {
                let i = i as u8;
                if ui.selectable_label(app.ui.about_tab == i, crate::rtl::widget(ui, crate::i18n::tr(&app.ui.language, l))).clicked() {
                    app.ui.about_tab = i;
                }
            }
        });
        ui.separator();
        if app.ui.about_tab != 0 {
            let h = 400.0_f32.min(ctx.content_rect().height() * 0.7).max(160.0);
            ui.allocate_ui_with_layout(vec2(ui.available_width(), h), egui::Layout::top_down(egui::Align::Min), |ui| {
                ui.set_min_height(h);
                if app.ui.about_tab == 1 {
                    crate::credits::contributors_ui(ui, &app.ui.language);
                } else {
                    crate::credits::models_ui(ui, &app.ui.language);
                }
            });
            ui.separator();
            ui.vertical_centered(|ui| {
                if ui.button(crate::rtl::widget(ui, crate::i18n::tr(&app.ui.language, "  Close  "))).clicked() {
                    app.ui.about = false;
                }
            });
            return;
        }
        ui.vertical_centered(|ui| {
            ui.add_space(8.0);
            let (r, _) = ui.allocate_exact_size(vec2(72.0, 72.0), Sense::hover());
            paint_mark(ui, r, BRAND);
            ui.add_space(6.0);
            ui.label(crate::rtl::widget(
                ui,
                egui::RichText::new(crate::i18n::tr(&app.ui.language, "Patronus Design")).font(semibold(26.0)).color(t.text_strong),
            ));
            crate::rtl::label(
                ui,
                egui::RichText::new(format!("{} {}", crate::i18n::tr(&app.ui.language, "Version"), env!("CARGO_PKG_VERSION")))
                    .size(12.0)
                    .color(t.text_dim),
            );
            ui.add_space(4.0);
            ui.label(crate::rtl::widget(
                ui,
                egui::RichText::new(crate::i18n::tr(&app.ui.language, "Page layout for print and screen — fast, open and scriptable."))
                    .size(13.0)
                    .color(t.text),
            ));
            ui.label(crate::rtl::widget(
                ui,
                egui::RichText::new(crate::i18n::tr(&app.ui.language, "Part of the Patronus suite of creative tools.")).size(12.0).color(t.text_dim),
            ));
            ui.add_space(16.0);
            if support_button(ui, crate::i18n::tr(&app.ui.language, "Request Support"), vec2(260.0, 40.0)) {
                open_support = true;
            }
            ui.add_space(4.0);
            ui.label(egui::RichText::new(links::SUPPORT_EMAIL).size(11.0).color(t.text_dim));
            ui.add_space(12.0);
            ui.label(crate::rtl::widget(
                ui,
                egui::RichText::new(crate::i18n::tr(&app.ui.language, "Open source. No telemetry.")).size(11.0).color(t.text_dim),
            ));
            ui.add_space(8.0);
            if ui.button(crate::rtl::widget(ui, crate::i18n::tr(&app.ui.language, "  Close  "))).clicked() {
                app.ui.about = false;
            }
        });
    });
    if resp.should_close() {
        app.ui.about = false;
    }
    if open_support {
        let _ = app.run("help.requestSupport", json!({}));
    }
}
