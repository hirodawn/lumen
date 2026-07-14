//! Render Markdown into egui UI with proper typography.
//!
//! Paragraphs use a per-token RichText approach so that inline styles
//! (bold/italic/strikethrough/code) compose cleanly while wrapping at word
//! boundaries. Code blocks use LayoutJob for per-token syntax coloring.

use eframe::egui;
use eframe::egui::{Color32, FontFamily, FontId, Ui};
use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use std::sync::OnceLock;

struct Palette {
    text: Color32,
    strong: Color32,
    heading: Color32,
    h1: Color32,
    code_fg: Color32,
    code_bg: Color32,
    quote: Color32,
    muted: Color32,
    rule: Color32,
    accent: Color32,
    link: Color32,
}

fn palette(ui: &Ui) -> Palette {
    let v = &ui.style().visuals;
    let is_dark = v.dark_mode;
    Palette {
        text: v.text_color(),
        strong: v.strong_text_color(),
        heading: if is_dark { Color32::from_rgb(150, 190, 255) } else { Color32::from_rgb(28, 78, 158) },
        h1: if is_dark { Color32::from_rgb(255, 180, 120) } else { Color32::from_rgb(190, 90, 20) },
        code_fg: if is_dark { Color32::from_rgb(170, 235, 175) } else { Color32::from_rgb(20, 100, 55) },
        code_bg: v.code_bg_color,
        quote: if is_dark { Color32::from_rgb(165, 175, 195) } else { Color32::from_rgb(85, 95, 115) },
        muted: v.weak_text_color(),
        rule: v.noninteractive().bg_stroke.color,
        accent: v.selection.bg_fill,
        link: if is_dark { Color32::from_rgb(120, 200, 255) } else { Color32::from_rgb(40, 110, 200) },
    }
}

struct SyntaxAssets {
    ss: syntect::parsing::SyntaxSet,
    ts: syntect::highlighting::ThemeSet,
}

fn syntax() -> &'static SyntaxAssets {
    static S: OnceLock<SyntaxAssets> = OnceLock::new();
    S.get_or_init(|| SyntaxAssets {
        ss: syntect::parsing::SyntaxSet::load_defaults_newlines(),
        ts: syntect::highlighting::ThemeSet::load_defaults(),
    })
}

#[derive(Clone, Copy, Default)]
struct Flags {
    bold: bool,
    italic: bool,
    strike: bool,
    code: bool,
    link: bool,
}

struct Token {
    text: String,
    flags: Flags,
}

struct Ctx {
    styles: Vec<Flags>, // running composite, last pushed applied
    tokens: Vec<Token>,
    list_stack: Vec<(bool, u64)>,
    in_code: bool,
    code_lang: String,
    code_buf: String,
    quote_depth: usize,
    heading: Option<(HeadingLevel, f32)>,
    in_table: bool,
    table_rows: Vec<Vec<String>>,
    is_item: bool,
    para_open: bool,
}

pub fn render_markdown(ui: &mut Ui, src: &str, font_size: f32, max_width: f32) {
    let pal = palette(ui);
    let mut opts = Options::empty();
    opts.insert(Options::ENABLE_TABLES);
    opts.insert(Options::ENABLE_STRIKETHROUGH);
    opts.insert(Options::ENABLE_TASKLISTS);
    let parser = Parser::new_ext(src, opts);

    let mut ctx = Ctx {
        styles: Vec::new(),
        tokens: Vec::new(),
        list_stack: Vec::new(),
        in_code: false,
        code_lang: String::new(),
        code_buf: String::new(),
        quote_depth: 0,
        heading: None,
        in_table: false,
        table_rows: Vec::new(),
        is_item: false,
        para_open: false,
    };

    ui.spacing_mut().item_spacing.y = 5.0;

    for event in parser {
        match event {
            Event::Start(tag) => ctx.start(ui, tag, &pal, font_size, max_width),
            Event::End(end) => ctx.end(ui, end, &pal, font_size, max_width),
            Event::Text(t) => ctx.text(t.into_string()),
            Event::Code(c) => {
                ctx.push_flag(Flags { code: true, ..Default::default() });
                ctx.text(c.into_string());
                ctx.styles.pop();
            }
            Event::SoftBreak | Event::HardBreak => ctx.flush_block(ui, &pal, font_size, max_width),
            _ => {}
        }
    }
    ctx.flush_block(ui, &pal, font_size, max_width);
}

impl Ctx {
    fn current_flags(&self) -> Flags {
        let mut f = Flags::default();
        for s in &self.styles {
            f.bold |= s.bold;
            f.italic |= s.italic;
            f.strike |= s.strike;
            f.code |= s.code;
            f.link |= s.link;
        }
        f
    }
    fn push_flag(&mut self, f: Flags) {
        self.styles.push(f);
    }

    fn start(&mut self, _ui: &mut Ui, tag: Tag, _pal: &Palette, font_size: f32, _max: f32) {
        match tag {
            Tag::Paragraph => {
                self.para_open = true;
            }
            Tag::Heading { level, .. } => {
                let size = match level {
                    HeadingLevel::H1 => font_size * 2.2,
                    HeadingLevel::H2 => font_size * 1.7,
                    HeadingLevel::H3 => font_size * 1.35,
                    HeadingLevel::H4 => font_size * 1.18,
                    HeadingLevel::H5 => font_size * 1.06,
                    HeadingLevel::H6 => font_size,
                };
                self.heading = Some((level, size));
                self.para_open = true;
            }
            Tag::CodeBlock(kind) => {
                self.flush_block(_ui, _pal, font_size, _max);
                self.in_code = true;
                self.code_buf.clear();
                self.code_lang = match kind {
                    pulldown_cmark::CodeBlockKind::Fenced(l) => l.into_string(),
                    _ => String::new(),
                };
            }
            Tag::List(start) => {
                self.flush_block(_ui, _pal, font_size, _max);
                self.list_stack.push((start.is_some(), start.unwrap_or(1)));
            }
            Tag::Item => {
                self.is_item = true;
                self.para_open = true;
            }
            Tag::Emphasis => self.push_flag(Flags { italic: true, ..Default::default() }),
            Tag::Strong => self.push_flag(Flags { bold: true, ..Default::default() }),
            Tag::Strikethrough => self.push_flag(Flags { strike: true, ..Default::default() }),
            Tag::BlockQuote(_) => {
                self.quote_depth += 1;
            }
            Tag::Table(_) => {
                self.flush_block(_ui, _pal, font_size, _max);
                self.in_table = true;
                self.table_rows.clear();
            }
            Tag::TableHead | Tag::TableRow => self.table_rows.push(Vec::new()),
            Tag::TableCell => {
                if let Some(r) = self.table_rows.last_mut() {
                    r.push(String::new());
                }
            }
            _ => {}
        }
    }

    fn end(&mut self, ui: &mut Ui, end: TagEnd, pal: &Palette, font_size: f32, max_width: f32) {
        match end {
            TagEnd::Paragraph => {
                self.flush_block(ui, pal, font_size, max_width);
                self.para_open = false;
            }
            TagEnd::Heading(_) => {
                self.flush_block(ui, pal, font_size, max_width);
                self.heading = None;
            }
            TagEnd::CodeBlock => {
                self.flush_code(ui, pal, font_size, max_width);
                self.in_code = false;
            }
            TagEnd::List(_) => {
                self.list_stack.pop();
            }
            TagEnd::Item => {
                self.flush_block(ui, pal, font_size, max_width);
                self.is_item = false;
            }
            TagEnd::Emphasis | TagEnd::Strong | TagEnd::Strikethrough => {
                self.styles.pop();
            }
            TagEnd::BlockQuote(_) => {
                if self.quote_depth > 0 {
                    self.quote_depth -= 1;
                }
            }
            TagEnd::Table => {
                self.flush_table(ui, pal, font_size);
                self.in_table = false;
            }
            TagEnd::TableHead | TagEnd::TableRow | TagEnd::TableCell => {}
            _ => {}
        }
    }

    fn text(&mut self, t: String) {
        if self.in_code {
            self.code_buf.push_str(&t);
            return;
        }
        if self.in_table {
            if let Some(r) = self.table_rows.last_mut() {
                if let Some(c) = r.last_mut() {
                    c.push_str(&t);
                }
            }
            return;
        }
        let flags = self.current_flags();
        // split into tokens at whitespace, keeping the trailing space attached
        for tok in split_tokens(&t) {
            if tok.is_empty() {
                continue;
            }
            self.tokens.push(Token { text: tok, flags });
        }
    }

    fn flush_block(&mut self, ui: &mut Ui, pal: &Palette, font_size: f32, max_width: f32) {
        let tokens = std::mem::take(&mut self.tokens);
        if tokens.is_empty() {
            return;
        }

        // quote framing
        let quote = self.quote_depth;
        let heading = self.heading;
        let is_item = self.is_item;
        let list_meta = self.list_stack.last().copied();

        let content = |ui: &mut Ui| {
            ui.set_max_width(max_width.max(60.0));
            if let Some((level, size)) = heading {
                render_heading(ui, &tokens, level, size, pal);
            } else {
                let prev = ui.spacing().item_spacing;
                ui.spacing_mut().item_spacing.x = 0.0;
                ui.horizontal_wrapped(|ui| {
                    for tok in &tokens {
                        render_token(ui, tok, font_size, pal);
                    }
                });
                ui.spacing_mut().item_spacing = prev;
                if is_item {
                    ui.add_space(0.0);
                }
            }
        };

        if quote > 0 {
            egui::Frame::none()
                .stroke(egui::Stroke::new(3.0_f32, pal.accent))
                .inner_margin(egui::Margin { left: 14.0, right: 8.0, top: 6.0, bottom: 6.0 })
                .show(ui, |ui| {
                    ui.set_max_width((max_width - 30.0).max(60.0));
                    content(ui);
                });
            ui.add_space(6.0);
        } else if is_item {
            let (ordered, n) = list_meta.unwrap_or((false, 1));
            let depth = self.list_stack.len().saturating_sub(1);
            let indent = depth as f32 * 22.0;
            ui.horizontal(|ui| {
                ui.add_space(indent);
                let bullet = if ordered { format!("{}.  ", n) } else { "•   ".to_string() };
                ui.label(
                    egui::RichText::new(bullet)
                        .color(pal.muted)
                        .monospace()
                        .size(font_size),
                );
                ui.vertical(|ui| {
                    ui.set_max_width((max_width - indent - 24.0).max(60.0));
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;
                        for tok in &tokens {
                            render_token(ui, tok, font_size, pal);
                        }
                    });
                });
            });
            ui.add_space(2.0);
            // bump number after rendering item
            if let Some((_, num)) = self.list_stack.last_mut() {
                *num += 1;
            }
        } else {
            content(ui);
            ui.add_space(6.0);
        }
    }

    fn flush_code(&mut self, ui: &mut Ui, pal: &Palette, font_size: f32, max_width: f32) {
        let code = std::mem::take(&mut self.code_buf);
        let lang = std::mem::take(&mut self.code_lang);
        let sa = syntax();
        let syntax = if lang.is_empty() {
            sa.ss.find_syntax_plain_text()
        } else {
            sa.ss
                .find_syntax_by_token(&lang)
                .or_else(|| sa.ss.find_syntax_by_extension(&lang))
                .unwrap_or_else(|| sa.ss.find_syntax_plain_text())
        };
        let is_dark = ui.style().visuals.dark_mode;
        let theme_name = if is_dark { "base16-ocean.dark" } else { "InspiredGitHub" };
        let theme = sa.ts.themes.get(theme_name).cloned();

        let frame = egui::Frame::group(ui.style())
            .fill(pal.code_bg)
            .stroke(egui::Stroke::new(1.0_f32, pal.rule))
            .inner_margin(egui::Margin::same(10.0))
            .rounding(egui::Rounding::same(6.0));

        frame.show(ui, |ui| {
            ui.set_max_width((max_width - 24.0).max(60.0));
            ui.spacing_mut().item_spacing.y = 0.0;
            if let Some(theme) = theme {
                use syntect::easy::HighlightLines;
                let mut h = HighlightLines::new(syntax, &theme);
                for raw in code.lines() {
                    let regions = h.highlight_line(raw, &sa.ss).unwrap_or_default();
                    let mut job = egui::text::LayoutJob::default();
                    job.wrap.max_width = (max_width - 30.0).max(60.0);
                    job.wrap.break_anywhere = true;
                    for (st, s) in regions {
                        let start = job.text.len();
                        job.text.push_str(s);
                        job.sections.push(egui::text::LayoutSection {
                            leading_space: 0.0,
                            byte_range: start..start + s.len(),
                            format: egui::TextFormat::simple(
                                FontId::monospace(font_size * 0.86),
                                synthect_to_egui(st),
                            ),
                        });
                    }
                    ui.label(job);
                }
            } else {
                for raw in code.lines() {
                    ui.label(
                        egui::RichText::new(raw)
                            .monospace()
                            .size(font_size * 0.86)
                            .color(pal.code_fg),
                    );
                }
            }
        });
        ui.add_space(6.0);
    }

    fn flush_table(&mut self, ui: &mut Ui, pal: &Palette, font_size: f32) {
        let rows = std::mem::take(&mut self.table_rows);
        if rows.is_empty() {
            return;
        }
        let cols = rows.iter().map(|r| r.len()).max().unwrap_or(0);
        if cols == 0 {
            return;
        }
        egui::Frame::group(ui.style())
            .stroke(egui::Stroke::new(1.0_f32, pal.rule))
            .rounding(egui::Rounding::same(6.0))
            .inner_margin(egui::Margin::same(6.0))
            .show(ui, |ui| {
                egui::Grid::new(format!("tbl_{}", rows.len()))
                    .striped(true)
                    .min_col_width(40.0)
                    .spacing([18.0, 5.0])
                    .show(ui, |ui| {
                        for (ri, row) in rows.iter().enumerate() {
                            for ci in 0..cols {
                                let cell = row.get(ci).cloned().unwrap_or_default();
                                let rt = egui::RichText::new(&cell).size(font_size);
                                let rt = if ri == 0 { rt.strong().color(pal.heading) } else { rt };
                                ui.label(rt);
                            }
                            ui.end_row();
                        }
                    });
            });
        ui.add_space(6.0);
    }
}

fn render_token(ui: &mut Ui, tok: &Token, font_size: f32, pal: &Palette) {
    let mut rt = egui::RichText::new(tok.text.clone()).size(font_size);
    let f = tok.flags;
    if f.code {
        rt = rt.monospace().color(pal.code_fg);
    } else {
        rt = rt.color(pal.text);
    }
    if f.bold {
        rt = rt.strong();
    }
    if f.italic {
        rt = rt.italics();
    }
    if f.strike {
        rt = rt.strikethrough();
    }
    if f.link {
        rt = rt.color(pal.link).underline();
    }
    ui.label(rt);
}

fn render_heading(ui: &mut Ui, tokens: &[Token], level: HeadingLevel, size: f32, pal: &Palette) {
    let color = match level {
        HeadingLevel::H1 => pal.h1,
        HeadingLevel::H2 => pal.heading,
        _ => pal.heading,
    };
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        for tok in tokens {
            let mut rt = egui::RichText::new(tok.text.clone()).size(size).color(color).strong();
            if tok.flags.italic {
                rt = rt.italics();
            }
            ui.label(rt);
        }
    });
    if level == HeadingLevel::H1 || level == HeadingLevel::H2 {
        ui.add_space(2.0);
        let (rect, _) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), 1.0),
            egui::Sense::hover(),
        );
        ui.painter().line_segment(
            [
                rect.left_top(),
                rect.right_top(),
            ],
            egui::Stroke::new(1.5_f32, pal.rule),
        );
    }
    ui.add_space(4.0);
}

/// Split text into whitespace-delimited tokens, keeping trailing/leading
/// whitespace attached to adjacent tokens so spacing is preserved.
fn split_tokens(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut buf = String::new();
    for c in s.chars() {
        if c == ' ' || c == '\t' {
            if !buf.is_empty() {
                buf.push(c);
                out.push(std::mem::take(&mut buf));
            } else if let Some(last) = out.last_mut() {
                last.push(c);
            } else {
                buf.push(c);
            }
        } else {
            buf.push(c);
        }
    }
    if !buf.is_empty() {
        out.push(buf);
    }
    out
}

fn synthect_to_egui(s: syntect::highlighting::Style) -> Color32 {
    if s.foreground.a == 0 {
        Color32::TRANSPARENT
    } else {
        Color32::from_rgb(s.foreground.r, s.foreground.g, s.foreground.b)
    }
}
