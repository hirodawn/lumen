//! Themes and font installation for lumen.

use eframe::egui;

pub struct Theme {
    pub name: &'static str,
    pub visuals: egui::Visuals,
}

pub fn themes() -> Vec<Theme> {
    let mut dark = egui::Visuals::dark();
    dark.panel_fill = egui::Color32::from_rgb(24, 26, 35);
    dark.faint_bg_color = egui::Color32::from_rgb(30, 33, 44);
    dark.extreme_bg_color = egui::Color32::from_rgb(16, 18, 26);

    let mut light = egui::Visuals::light();
    light.panel_fill = egui::Color32::from_rgb(250, 250, 246);
    light.faint_bg_color = egui::Color32::from_rgb(240, 240, 234);

    let mut midnight = egui::Visuals::dark();
    midnight.panel_fill = egui::Color32::from_rgb(10, 12, 20);
    midnight.faint_bg_color = egui::Color32::from_rgb(18, 22, 34);
    midnight.extreme_bg_color = egui::Color32::BLACK;

    let mut paper = egui::Visuals::light();
    paper.panel_fill = egui::Color32::from_rgb(245, 241, 232); // sepia-ish
    paper.faint_bg_color = egui::Color32::from_rgb(236, 230, 218);

    vec![
        Theme { name: "Dark", visuals: dark },
        Theme { name: "Midnight", visuals: midnight },
        Theme { name: "Light", visuals: light },
        Theme { name: "Paper", visuals: paper },
    ]
}

pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();

    // Try to add a nicer proportional font and a CJK-capable font from the system.
    // We attempt common macOS / Linux paths; if missing, egui keeps its defaults.
    try_install(&mut fonts, "SystemUI", &[
        "/System/Library/Fonts/Helvetica.ttc",
        "/System/Library/Fonts/PingFang.ttc",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    ]);
    try_install(&mut fonts, "SystemMono", &[
        "/System/Library/Fonts/Menlo.ttc",
        "/System/Library/Fonts/SFNSMono.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
    ]);

    if fonts.font_data.contains_key("SystemUI") {
        fonts
            .families
            .entry(egui::FontFamily::Proportional)
            .or_default()
            .insert(0, "SystemUI".to_string());
    }
    if fonts.font_data.contains_key("SystemMono") {
        fonts
            .families
            .entry(egui::FontFamily::Monospace)
            .or_default()
            .insert(0, "SystemMono".to_string());
    }

    ctx.set_fonts(fonts);
}

fn try_install(fonts: &mut egui::FontDefinitions, name: &str, paths: &[&str]) {
    for path in paths {
        if let Ok(data) = std::fs::read(path) {
            fonts.font_data.insert(
                name.to_string(),
                egui::FontData::from_owned(data).into(),
            );
            return;
        }
    }
}
