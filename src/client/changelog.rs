use std::fs;
use std::path::PathBuf;

use eframe::egui::{
    self, Color32, CornerRadius, CursorIcon, FontFamily, FontId, Frame, Id, Margin, Order,
    Response, RichText, Sense, Stroke, Vec2,
};
use egui_phosphor_icons::icons;

// ============================================================================
// EDITABLE CHANGELOG CONTENT (Update these static strings on each new release)
// ============================================================================
pub const CURRENT_VERSION: &str = "v0.1.2";

pub const ADDITIONS: &[&str] = &[
    "Alt+W Global Shortcut: Summon or hide Net-Latch instantly from anywhere.",
    "Resident Background Mode: Closing the window keeps Wi-Fi failover running silently.",
    "Background Run Toggle: Enable or disable background mode from the Networks menu.",
];

pub const BUG_FIXES: &[&str] = &[
    "Fixed active SSID display when a connected Wi-Fi link drops packets.",
    "Preserved cooldown tracking across #1 -> #2 -> #3 backup failover queues.",
];
// ============================================================================

fn seen_version_file() -> PathBuf {
    if let Ok(appdata) = std::env::var("APPDATA") {
        PathBuf::from(appdata).join("netlatch").join("seen_version.txt")
    } else {
        PathBuf::from("seen_version.txt")
    }
}

/// Checks once per app session whether this version is being opened for the first time.
fn is_first_open_of_current_version() -> bool {
    let path = seen_version_file();
    let seen = fs::read_to_string(&path).unwrap_or_default();

    if seen.trim() == CURRENT_VERSION {
        return false;
    }

    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(path, CURRENT_VERSION);
    true
}

/// Standalone Changelog Popup component attached to a trigger widget (e.g. the version badge).
/// - Opens automatically by default the first time a user launches `CURRENT_VERSION`.
/// - Also appears anytime the user hovers (or clicks) the version badge.
pub fn show_changelog_popup(ui: &mut egui::Ui, trigger_resp: &Response) {
    let init_id = Id::unique("changelog_init_flag");
    let open_id = Id::unique("changelog_pinned_open");

    // Initialize first-time-open state once on startup using egui memory
    let mut pinned_open = ui.ctx().data_mut(|data| {
        let initialized = data.get_temp::<bool>(init_id).unwrap_or(false);
        if !initialized {
            let first_open = is_first_open_of_current_version();
            data.insert_temp(init_id, true);
            data.insert_temp(open_id, first_open);
            first_open
        } else {
            data.get_temp::<bool>(open_id).unwrap_or(false)
        }
    });

    if trigger_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    if trigger_resp.clicked() {
        pinned_open = !pinned_open;
        ui.ctx().data_mut(|d| d.insert_temp(open_id, pinned_open));
    }

    if !pinned_open && !trigger_resp.hovered() {
        return;
    }

    let figtree = FontFamily::Name("Figtree".into());
    let text_primary = Color32::from_rgb(15, 23, 42);
    let text_muted = Color32::from_rgb(100, 116, 139);
    let track_bg = Color32::from_rgb(241, 245, 249);
    let border_subtle = Color32::from_rgb(226, 232, 240);
    let accent_blue = Color32::from_rgb(37, 99, 235);
    let accent_blue_bg = Color32::from_rgb(239, 246, 255);
    let accent_blue_border = Color32::from_rgb(191, 219, 254);
    let emerald_green = Color32::from_rgb(22, 163, 74);

    let card_width = 330.0;
    let anchor_x = (trigger_resp.rect.right() - card_width).max(16.0);
    let anchor_y = trigger_resp.rect.bottom() + 8.0;

    let mut dismiss_clicked = false;

    let area_resp = egui::Area::new(Id::unique("changelog_popup_area"))
        .order(Order::Foreground)
        .fixed_pos(egui::pos2(anchor_x, anchor_y))
        .show(ui.ctx(), |ui| {
            Frame::NONE
                .fill(Color32::WHITE)
                .stroke(Stroke::new(1.0, border_subtle))
                .corner_radius(CornerRadius::same(10))
                .inner_margin(Margin::symmetric(14, 12))
                .show(ui, |ui| {
                    ui.set_width(card_width - 28.0);
                    ui.set_max_width(card_width - 28.0);

                    // Popup Header
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!("What's New in {CURRENT_VERSION}"))
                                .font(FontId::new(13.5, figtree.clone()))
                                .color(text_primary),
                        );

                        Frame::NONE
                            .fill(accent_blue_bg)
                            .stroke(Stroke::new(1.0, accent_blue_border))
                            .corner_radius(CornerRadius::same(99))
                            .inner_margin(Margin::symmetric(6, 1))
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new("NEW")
                                        .font(FontId::new(10.0, figtree.clone()))
                                        .color(accent_blue),
                                );
                            });

                        if pinned_open {
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.style_mut().visuals.widgets.hovered.weak_bg_fill = track_bg;
                                    let got_it_btn = egui::Button::new(
                                        RichText::new("Got it")
                                            .font(FontId::new(11.5, figtree.clone()))
                                            .color(accent_blue),
                                    )
                                    .fill(accent_blue_bg)
                                    .stroke(Stroke::new(1.0, accent_blue_border))
                                    .corner_radius(CornerRadius::same(6));

                                    if ui.add(got_it_btn).clicked() {
                                        dismiss_clicked = true;
                                    }
                                },
                            );
                        }
                    });

                    ui.add_space(8.0);
                    let (sep, _) = ui.allocate_exact_size(
                        Vec2::new(ui.available_width(), 1.0),
                        Sense::hover(),
                    );
                    ui.painter().rect_filled(sep, 0.0, border_subtle);
                    ui.add_space(8.0);

                    // Additions list
                    if !ADDITIONS.is_empty() {
                        ui.label(
                            RichText::new(format!("{}  Additions", icons::CHECK_CIRCLE.as_str()))
                                .font(FontId::new(12.0, figtree.clone()))
                                .color(emerald_green),
                        );
                        ui.add_space(4.0);

                        for item in ADDITIONS {
                            ui.label(
                                RichText::new(format!("•  {item}"))
                                    .font(FontId::new(11.5, figtree.clone()))
                                    .color(text_primary),
                            );
                            ui.add_space(2.0);
                        }
                    }

                    // Bug Fixes list
                    if !BUG_FIXES.is_empty() {
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new(format!("{}  Bug Fixes", icons::INFO.as_str()))
                                .font(FontId::new(12.0, figtree.clone()))
                                .color(accent_blue),
                        );
                        ui.add_space(4.0);

                        for item in BUG_FIXES {
                            ui.label(
                                RichText::new(format!("•  {item}"))
                                    .font(FontId::new(11.5, figtree.clone()))
                                    .color(text_muted),
                            );
                            ui.add_space(2.0);
                        }
                    }
                });
        });

    if pinned_open {
        let card_rect = area_resp.response.rect;
        let badge_rect = trigger_resp.rect;
        let clicked_outside = ui.ctx().input(|i| {
            i.pointer.any_click()
                && i.pointer
                    .interact_pos()
                    .is_some_and(|pos| !card_rect.contains(pos) && !badge_rect.contains(pos))
        });

        if dismiss_clicked || clicked_outside {
            ui.ctx().data_mut(|d| d.insert_temp(open_id, false));
        }
    }
}
