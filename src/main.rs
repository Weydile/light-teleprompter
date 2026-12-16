#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

use std::sync::Arc;

use eframe::egui::{self, Color32, FontId, Key, Modifiers, RichText, Stroke, ViewportCommand};
use serde::{Deserialize, Serialize};
use unicode_segmentation::UnicodeSegmentation;

const BACKGROUND: Color32 = Color32::from_rgb(15, 19, 22);
const CHROME: Color32 = Color32::from_rgb(25, 32, 36);
const TEXT: Color32 = Color32::from_rgb(234, 240, 237);
const MUTED: Color32 = Color32::from_rgb(164, 178, 176);
const ACCENT: Color32 = Color32::from_rgb(145, 225, 193);
const GUIDE: Color32 = Color32::from_rgb(32, 47, 46);
const WORDS_PER_MINUTE_RANGE: std::ops::RangeInclusive<f32> = 30.0..=400.0;
const FONT_RANGE: std::ops::RangeInclusive<f32> = 20.0..=80.0;

#[derive(Deserialize, Serialize)]
#[serde(default)]
struct Settings {
    script: String,
    words_per_minute: f32,
    font_size: f32,
    always_on_top: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            script: "Привет! Это ваш суфлёр.\n\nОткройте «Редактор», чтобы вставить свой сценарий. Нажмите пробел, чтобы запустить или приостановить прокрутку.\n\nЧитайте по выделенной строке. Скорость и размер текста можно менять прямо во время чтения.\n\nКогда будете готовы, переставьте окно поближе к камере. Удачной записи!".into(),
            words_per_minute: 130.0,
            font_size: 36.0,
            always_on_top: true,
        }
    }
}

#[derive(Default)]
struct Playback {
    offset: f32,
    end: f32,
    running: bool,
}

impl Playback {
    fn toggle(&mut self) {
        if self.end <= 0.0 {
            return;
        }
        if self.offset >= self.end {
            self.offset = 0.0;
        }
        self.running = !self.running;
    }

    fn reset(&mut self) {
        self.offset = 0.0;
        self.running = false;
    }

    fn seek(&mut self, offset: f32) {
        self.offset = offset.clamp(0.0, self.end);
        if self.offset >= self.end {
            self.running = false;
        }
    }

    fn resize_track(&mut self, end: f32) {
        let progress = if self.end > 0.0 {
            self.offset / self.end
        } else {
            0.0
        };
        self.end = end;
        self.seek(end * progress);
    }

    fn automatic_scroll(
        &self,
        elapsed_seconds: f32,
        words_per_minute: f32,
        word_count: usize,
    ) -> f32 {
        let duration_seconds = word_count.max(1) as f32 / words_per_minute * 60.0;
        self.end * (elapsed_seconds / duration_seconds)
    }
}

struct ScriptLayout {
    width: f32,
    font_size: f32,
    pixels_per_point: f32,
    galley: Arc<egui::Galley>,
    line_height: f32,
    word_count: usize,
}

struct Teleprompter {
    settings: Settings,
    editing: bool,
    focus_editor: bool,
    playback: Playback,
    layout: Option<ScriptLayout>,
}

impl Teleprompter {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut settings: Settings = cc
            .storage
            .and_then(|storage| eframe::get_value(storage, eframe::APP_KEY))
            .unwrap_or_default();
        settings.words_per_minute = settings.words_per_minute.clamp(
            *WORDS_PER_MINUTE_RANGE.start(),
            *WORDS_PER_MINUTE_RANGE.end(),
        );
        settings.font_size = settings
            .font_size
            .clamp(*FONT_RANGE.start(), *FONT_RANGE.end());

        let mut visuals = egui::Visuals::dark();
        visuals.override_text_color = Some(TEXT);
        visuals.panel_fill = BACKGROUND;
        visuals.extreme_bg_color = BACKGROUND;
        visuals.widgets.inactive.weak_bg_fill = Color32::from_rgb(44, 55, 60);
        visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(58, 73, 77);
        visuals.selection.bg_fill = Color32::from_rgb(47, 100, 85);
        cc.egui_ctx.set_visuals(visuals);
        cc.egui_ctx.style_mut(|style| {
            style.spacing.item_spacing = egui::vec2(10.0, 8.0);
            style.spacing.button_padding = egui::vec2(10.0, 5.0);
        });
        set_window_level(&cc.egui_ctx, settings.always_on_top);

        Self {
            settings,
            editing: false,
            focus_editor: false,
            playback: Playback::default(),
            layout: None,
        }
    }

    fn toggle_editor(&mut self) {
        self.editing = !self.editing;
        self.playback.running = false;
        self.focus_editor = self.editing;
    }

    fn shortcuts(&mut self, ctx: &egui::Context) {
        let switch_view = ctx.input_mut(|input| {
            input.consume_key(Modifiers::COMMAND, Key::Enter)
                || (self.editing && input.consume_key(Modifiers::NONE, Key::Escape))
        });
        if switch_view {
            self.toggle_editor();
        } else if !self.editing
            && !ctx
                .memory(|memory| memory.focused())
                .is_some_and(|id| egui::TextEdit::load_state(ctx, id).is_some())
        {
            if ctx.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Space)) {
                self.playback.toggle();
            }
            if ctx.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Home)) {
                self.playback.reset();
            }
        }
    }

    fn header(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("header")
            .frame(egui::Frame::new().fill(CHROME).inner_margin(12))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if ui
                        .button(if self.editing {
                            "К чтению"
                        } else {
                            "Редактор"
                        })
                        .clicked()
                    {
                        self.toggle_editor();
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .checkbox(&mut self.settings.always_on_top, "Поверх окон")
                            .changed()
                        {
                            set_window_level(ctx, self.settings.always_on_top);
                        }
                    });
                });
            });
    }

    fn controls(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("controls")
            .frame(egui::Frame::new().fill(CHROME).inner_margin(12))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let play = self.playback.end > 0.0;
                    let caption = if self.playback.running {
                        "Пауза"
                    } else {
                        "Пуск"
                    };
                    let button = egui::Button::new(RichText::new(caption).color(BACKGROUND))
                        .fill(ACCENT)
                        .min_size(egui::vec2(78.0, 0.0));
                    if ui
                        .add_enabled(play, button)
                        .on_hover_text("Пробел")
                        .clicked()
                    {
                        self.playback.toggle();
                    }
                    if ui.button("С начала").on_hover_text("Home").clicked() {
                        self.playback.reset();
                    }
                    let mut offset = self.playback.offset;
                    ui.spacing_mut().slider_width = (ui.available_width() - 42.0).max(40.0);
                    if ui
                        .add_enabled(
                            self.playback.end > 0.0,
                            egui::Slider::new(&mut offset, 0.0..=self.playback.end)
                                .show_value(false),
                        )
                        .on_hover_text("Позиция в сценарии")
                        .changed()
                    {
                        self.playback.seek(offset);
                    }
                    let progress = if self.playback.end > 0.0 {
                        100.0 * self.playback.offset / self.playback.end
                    } else {
                        0.0
                    };
                    ui.label(RichText::new(format!("{progress:.0}%")).color(MUTED));
                });

                ui.horizontal(|ui| {
                    ui.label("Скорость");
                    let speed = egui::DragValue::new(&mut self.settings.words_per_minute)
                        .range(WORDS_PER_MINUTE_RANGE)
                        .fixed_decimals(0)
                        .speed(1.0)
                        .suffix(" слов/мин");
                    ui.add(speed).on_hover_text(
                        "Средняя скорость по всему сценарию. Перетащите или нажмите для ввода",
                    );
                    ui.separator();
                    ui.label("Шрифт");
                    let size = egui::DragValue::new(&mut self.settings.font_size)
                        .range(FONT_RANGE)
                        .fixed_decimals(0)
                        .speed(0.5)
                        .suffix(" pt");
                    ui.add(size)
                        .on_hover_text("Перетащите или нажмите для ввода");
                });
            });
    }

    fn editor(&mut self, ui: &mut egui::Ui) {
        let edit_id = ui.make_persistent_id("script_input");
        egui::ScrollArea::vertical()
            .auto_shrink([false; 2])
            .show(ui, |ui| {
                let response = ui.add_sized(
                    ui.available_size(),
                    egui::TextEdit::multiline(&mut self.settings.script)
                        .id(edit_id)
                        .desired_width(f32::INFINITY)
                        .font(FontId::proportional(18.0))
                        .hint_text("Вставьте или напишите сценарий"),
                );
                if std::mem::take(&mut self.focus_editor) {
                    response.request_focus();
                }
                if response.changed() {
                    self.layout = None;
                    self.playback.reset();
                }
            });
    }

    fn reader(&mut self, ui: &mut egui::Ui) {
        let (rect, response) = ui.allocate_exact_size(ui.available_size(), egui::Sense::hover());
        let text = self.settings.script.trim();
        if text.is_empty() {
            self.playback = Playback::default();
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                "Добавьте сценарий в редакторе",
                FontId::proportional(17.0),
                MUTED,
            );
            return;
        }

        let width = (rect.width() - 48.0).max(1.0).floor();
        let font_size = self.settings.font_size;
        let pixels_per_point = ui.ctx().pixels_per_point();
        if self.layout.as_ref().is_none_or(|layout| {
            layout.width != width
                || layout.font_size != font_size
                || layout.pixels_per_point != pixels_per_point
        }) {
            let font = FontId::proportional(font_size);
            let line_height = ui.fonts_mut(|fonts| fonts.row_height(&font));
            let mut job = egui::text::LayoutJob::simple(text.to_owned(), font, TEXT, width);
            job.halign = egui::Align::Center;
            let galley = ui.fonts_mut(|fonts| fonts.layout_job(job));
            self.layout = Some(ScriptLayout {
                width,
                font_size,
                pixels_per_point,
                galley,
                line_height,
                word_count: text.unicode_words().count(),
            });
        }

        let layout = self.layout.as_ref().unwrap();
        let end = (layout.galley.size().y - layout.line_height).max(0.0);
        if self.playback.end != end {
            self.playback.resize_track(end);
            ui.ctx().request_repaint();
        }
        let scroll = if response.hovered() {
            ui.input(|input| input.smooth_scroll_delta.y)
        } else {
            0.0
        };
        let advance = if self.playback.running {
            self.playback.automatic_scroll(
                ui.input(|input| input.stable_dt.min(0.1)),
                self.settings.words_per_minute,
                layout.word_count,
            )
        } else {
            0.0
        };
        self.playback.seek(self.playback.offset + advance - scroll);
        if self.playback.running {
            ui.ctx().request_repaint();
        }

        let guide_y = rect.top() + rect.height() * 0.34;
        let half_line = layout.line_height * 0.5;
        let painter = ui.painter().with_clip_rect(rect);
        let band = egui::Rect::from_min_max(
            egui::pos2(rect.left(), guide_y - half_line),
            egui::pos2(rect.right(), guide_y + half_line),
        );
        painter.rect_filled(band, 4.0, GUIDE);
        painter.vline(
            rect.left() + 1.0,
            band.y_range(),
            Stroke::new(2.0_f32, ACCENT),
        );
        painter.galley(
            egui::pos2(rect.center().x, guide_y - half_line - self.playback.offset),
            Arc::clone(&layout.galley),
            TEXT,
        );
    }
}

impl eframe::App for Teleprompter {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.shortcuts(ctx);
        self.header(ctx);
        if !self.editing {
            self.controls(ctx);
        }
        egui::CentralPanel::default().show(ctx, |ui| {
            if self.editing {
                self.editor(ui);
            } else {
                self.reader(ui);
            }
        });
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, eframe::APP_KEY, &self.settings);
    }
}

fn set_window_level(ctx: &egui::Context, pinned: bool) {
    ctx.send_viewport_cmd(ViewportCommand::WindowLevel(if pinned {
        egui::WindowLevel::AlwaysOnTop
    } else {
        egui::WindowLevel::Normal
    }));
}

fn main() -> eframe::Result {
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png"))
        .expect("embedded app icon must be a valid PNG");
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_app_id("light-teleprompter")
            .with_icon(icon)
            .with_inner_size([680.0, 340.0])
            .with_min_inner_size([410.0, 220.0])
            .with_always_on_top(),
        ..Default::default()
    };
    eframe::run_native(
        "Light Teleprompter",
        options,
        Box::new(|cc| Ok(Box::new(Teleprompter::new(cc)))),
    )
}

#[cfg(test)]
mod tests {
    use super::Playback;

    #[test]
    fn playback_pauses_at_end_and_restarts_from_beginning() {
        let mut playback = Playback {
            end: 120.0,
            ..Playback::default()
        };
        playback.toggle();
        playback.seek(30.0);
        playback.toggle();
        assert!(!playback.running);
        assert_eq!(playback.offset, 30.0);

        playback.toggle();
        playback.seek(150.0);
        assert!(!playback.running);
        assert_eq!(playback.offset, 120.0);

        playback.toggle();
        assert!(playback.running);
        assert_eq!(playback.offset, 0.0);
    }

    #[test]
    fn empty_range_stays_paused() {
        let mut playback = Playback::default();
        playback.toggle();
        playback.seek(-50.0);
        assert!(!playback.running);
        assert_eq!(playback.offset, 0.0);
    }

    #[test]
    fn words_per_minute_preserve_duration_and_progress_after_reflow() {
        let mut playback = Playback {
            end: 300.0,
            ..Playback::default()
        };
        playback.toggle();

        // A 120-word script at 120 words per minute takes 60 seconds.
        playback.seek(playback.automatic_scroll(15.0, 120.0, 120));
        assert_eq!(playback.offset, 75.0);

        playback.resize_track(600.0);
        assert_eq!(playback.offset, 150.0);
        playback.seek(playback.offset + playback.automatic_scroll(45.0, 120.0, 120));
        assert_eq!(playback.offset, 600.0);
        assert!(!playback.running);
    }
}
