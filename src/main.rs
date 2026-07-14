//! lumen — a beautiful native GUI Markdown editor built with egui.

#![allow(dead_code, unused_variables, unused_imports, unused_mut)]

use eframe::egui;
use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};

mod md;
mod theme;

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().collect();
    let path = args.get(1).map(|s| std::path::PathBuf::from(s));

    let initial_text = path
        .as_ref()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .unwrap_or_else(|| "# Untitled\n\nStart writing something *beautiful*.\n".to_string());

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("lumen")
        .with_inner_size([1100.0, 720.0])
        .with_min_inner_size([600.0, 400.0]);
    let _ = &mut viewport;

    let opts = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    let title = path
        .as_ref()
        .and_then(|p| p.file_name())
        .and_then(|n| n.to_str())
        .unwrap_or("untitled.md")
        .to_string();

    eframe::run_native(
        "lumen",
        opts,
        Box::new(move |cc| Ok(Box::new(Lumen::new(cc, initial_text, path, title)))),
    )
}

struct Lumen {
    text: String,
    path: Option<std::path::PathBuf>,
    title: String,
    dirty: bool,
    font_size: f32,
    show_editor: bool,
    show_preview: bool,
    split_ratio: f32,
    theme_index: usize,
    status: String,
    cursor: String,
}

impl Lumen {
    fn new(
        cc: &eframe::CreationContext<'_>,
        initial_text: String,
        path: Option<std::path::PathBuf>,
        title: String,
    ) -> Self {
        // Install fonts: use a nice default + a CJK-friendly font if available.
        theme::install_fonts(&cc.egui_ctx);
        let mut s = Self {
            text: initial_text,
            path,
            title,
            dirty: false,
            font_size: 15.0,
            show_editor: true,
            show_preview: true,
            split_ratio: 0.5,
            theme_index: 0,
            status: "ready".to_string(),
            cursor: "1:1".to_string(),
        };
        s.apply_theme(&cc.egui_ctx);
        s
    }

    fn apply_theme(&self, ctx: &egui::Context) {
        let themes = theme::themes();
        let t = &themes[self.theme_index % themes.len()];
        ctx.set_visuals(t.visuals.clone());
    }

    fn theme_name(&self) -> &str {
        let themes = theme::themes();
        themes[self.theme_index % themes.len()].name
    }

    fn save(&mut self) {
        if let Some(p) = &self.path {
            match std::fs::write(p, &self.text) {
                Ok(()) => {
                    self.dirty = false;
                    self.status = format!("saved {}", p.display());
                }
                Err(e) => self.status = format!("save failed: {e}"),
            }
        } else {
            self.status = "no path — use Save As".to_string();
        }
    }

    fn open(&mut self, ctx: &egui::Context) {
        if let Some(p) = rfd::FileDialog::new().add_filter("Markdown", &["md", "markdown", "txt"]).pick_file() {
            match std::fs::read_to_string(&p) {
                Ok(t) => {
                    self.text = t;
                    self.path = Some(p.clone());
                    self.title = p
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("file")
                        .to_string();
                    self.dirty = false;
                    self.status = format!("opened {}", p.display());
                }
                Err(e) => self.status = format!("open failed: {e}"),
            }
            let _ = ctx;
        }
    }

    fn save_as(&mut self) {
        if let Some(p) = rfd::FileDialog::new()
            .add_filter("Markdown", &["md", "markdown", "txt"])
            .set_file_name("untitled.md")
            .save_file()
        {
            match std::fs::write(&p, &self.text) {
                Ok(()) => {
                    self.path = Some(p.clone());
                    self.title = p
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("file")
                        .to_string();
                    self.dirty = false;
                    self.status = format!("saved {}", p.display());
                }
                Err(e) => self.status = format!("save failed: {e}"),
            }
        }
    }
}

impl eframe::App for Lumen {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.draw_menu(ctx);
        self.draw_status(ctx);

        // keyboard shortcuts
        ctx.input(|i| {
            let ctrl = i.modifiers.ctrl || i.modifiers.command;
            let shift = i.modifiers.shift;
            if ctrl && !shift && i.key_pressed(egui::Key::S) {
                self.save();
            }
            if ctrl && shift && i.key_pressed(egui::Key::S) {
                self.save_as();
            }
            if ctrl && !shift && i.key_pressed(egui::Key::O) {
                self.open(ctx);
            }
            if ctrl && i.key_pressed(egui::Key::Equals) {
                self.font_size = (self.font_size + 1.0).min(28.0);
            }
            if ctrl && i.key_pressed(egui::Key::Minus) {
                self.font_size = (self.font_size - 1.0).max(9.0);
            }
            if ctrl && i.key_pressed(egui::Key::E) {
                self.show_editor = !self.show_editor;
                if !self.show_editor && !self.show_preview {
                    self.show_preview = true;
                }
            }
            if ctrl && i.key_pressed(egui::Key::P) {
                self.show_preview = !self.show_preview;
                if !self.show_editor && !self.show_preview {
                    self.show_editor = true;
                }
            }
        });

        // main area
        egui::CentralPanel::default().show(ctx, |ui| {
            let avail = ui.available_width();
            if self.show_editor && self.show_preview {
                let left = egui::Frame::group(ui.style())
                    .inner_margin(egui::Margin::same(8.0))
                    .stroke(egui::Stroke::NONE);
                egui::SidePanel::left("editor_panel")
                    .resizable(true)
                    .default_width(avail * self.split_ratio)
                    .show_inside(ui, |ui| {
                        left.show(ui, |ui| self.draw_editor(ui));
                    });
                egui::CentralPanel::default()
                    .show_inside(ui, |ui| self.draw_preview(ui));
            } else if self.show_editor {
                self.draw_editor(ui);
            } else {
                self.draw_preview(ui);
            }
        });
    }
}

impl Lumen {
    fn draw_menu(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("menu").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                ui.menu_button("File", |ui| {
                    if ui.button("Open…  (⌘O)").clicked() {
                        self.open(ctx);
                        ui.close_menu();
                    }
                    if ui.button("Save  (⌘S)").clicked() {
                        self.save();
                        ui.close_menu();
                    }
                    if ui.button("Save As…  (⌘⇧S)").clicked() {
                        self.save_as();
                        ui.close_menu();
                    }
                    if ui.button("New").clicked() {
                        self.text.clear();
                        self.path = None;
                        self.title = "untitled.md".to_string();
                        self.dirty = false;
                        ui.close_menu();
                    }
                });
                ui.menu_button("View", |ui| {
                    ui.checkbox(&mut self.show_editor, "Show editor");
                    ui.checkbox(&mut self.show_preview, "Show preview");
                    ui.separator();
                    ui.label("Font size:");
                    if ui.button("−").clicked() {
                        self.font_size = (self.font_size - 1.0).max(9.0);
                    }
                    ui.label(format!("{:.0} pt", self.font_size));
                    if ui.button("+").clicked() {
                        self.font_size = (self.font_size + 1.0).min(28.0);
                    }
                    ui.separator();
                    let themes = theme::themes();
                    ui.label("Theme:");
                    egui::ComboBox::from_id_salt("theme_combo")
                        .selected_text(self.theme_name())
                        .show_ui(ui, |ui| {
                            for (i, t) in themes.iter().enumerate() {
                                ui.selectable_value(&mut self.theme_index, i, t.name);
                            }
                        });
                });
                ui.menu_button("Help", |ui| {
                    ui.label("lumen — a beautiful Markdown editor");
                    ui.label("• Edit on the left, see live preview on the right");
                    ui.label("• ⌘+/- to zoom text");
                    ui.label("• ⌘E toggle editor (zen read)");
                    ui.label("• ⌘P toggle preview");
                    ui.label("• Drag the divider to resize");
                });

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let dirty = if self.dirty { " ● " } else { "" };
                    ui.label(
                        egui::RichText::new(format!("{dirty}{}", self.title))
                            .color(if self.dirty {
                                ctx.style().visuals.warn_fg_color
                            } else {
                                ctx.style().visuals.text_color()
                            }),
                    );
                });
            });
        });
    }

    fn draw_status(&self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(&self.status)
                        .color(ctx.style().visuals.noninteractive().fg_stroke.color)
                        .small(),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new(format!(
                            "{} pt  •  {} chars  •  {}",
                            self.font_size,
                            self.text.chars().count(),
                            self.cursor
                        ))
                        .small(),
                    );
                });
            });
        });
    }

    fn draw_editor(&mut self, ui: &mut egui::Ui) {
        ui.heading(
            egui::RichText::new("✎ Markdown source").color(ui.style().visuals.weak_text_color()),
        );
        ui.separator();
        let font_size = self.font_size;
        let mut te = egui::TextEdit::multiline(&mut self.text)
            .desired_width(f32::MAX)
            .desired_rows(20)
            .lock_focus(true)
            .font(egui::FontId::monospace(font_size))
            .code_editor();
        let out = te.show(ui);
        if out.response.changed() {
            self.dirty = true;
        }
        if let Some(c) = out.cursor_range {
            let p = c.primary.ccursor.index;
            let up_to = self.text.get(..p).unwrap_or("");
            let line = up_to.matches('\n').count() + 1;
            let col = up_to.rsplit('\n').next().map(|l| l.chars().count() + 1).unwrap_or(1);
            self.cursor = format!("{}:{}", line, col);
        }
    }

    fn draw_preview(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::both()
            .auto_shrink([false; 2])
            .show(ui, |ui| {
                let max_width = ui.available_width().max(200.0);
                md::render_markdown(ui, &self.text, self.font_size, max_width);
            });
    }
}

// Helper removed — using TextEdit::show output directly.
