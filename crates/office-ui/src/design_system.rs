//! Shared StrudelOffice visual language and reusable egui primitives.
//!
//! The module deliberately contains only small, allocation-light drawing helpers.
//! Product screens own their state and actions; this module owns visual consistency.
use eframe::egui;

pub const ORANGE: egui::Color32 = egui::Color32::from_rgb(238, 105, 35);
pub const ORANGE_HOVER: egui::Color32 = egui::Color32::from_rgb(255, 132, 65);
pub const ORANGE_SOFT: egui::Color32 = egui::Color32::from_rgb(255, 238, 228);
pub const DARK_CANVAS: egui::Color32 = egui::Color32::from_rgb(20, 21, 24);
pub const DARK_SURFACE: egui::Color32 = egui::Color32::from_rgb(29, 30, 34);
pub const DARK_ELEVATED: egui::Color32 = egui::Color32::from_rgb(37, 39, 44);
pub const LIGHT_CANVAS: egui::Color32 = egui::Color32::from_rgb(242, 244, 247);
pub const LIGHT_SURFACE: egui::Color32 = egui::Color32::WHITE;
pub const LIGHT_ELEVATED: egui::Color32 = egui::Color32::from_rgb(248, 249, 251);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Product {
    Text,
    Sheets,
    Slides,
}
impl Product {
    pub const fn name(self) -> &'static str {
        match self { Self::Text => "StrudelText", Self::Sheets => "StrudelSheets", Self::Slides => "StrudelSlides" }
    }
    pub const fn descriptor(self) -> &'static str {
        match self { Self::Text => "Document", Self::Sheets => "Workbook", Self::Slides => "Presentation" }
    }
    pub const fn accent(self) -> egui::Color32 { ORANGE }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Density { Comfortable, Compact }
impl Density {
    pub const fn control_height(self) -> f32 { match self { Self::Comfortable => 32.0, Self::Compact => 26.0 } }
    pub const fn horizontal_gap(self) -> f32 { match self { Self::Comfortable => 8.0, Self::Compact => 5.0 } }
    pub const fn vertical_gap(self) -> f32 { match self { Self::Comfortable => 7.0, Self::Compact => 4.0 } }
    pub const fn button_padding(self) -> egui::Vec2 { match self { Self::Comfortable => egui::vec2(10.0, 6.0), Self::Compact => egui::vec2(7.0, 4.0) } }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusTone { Neutral, Accent, Success, Warning, Danger }
impl StatusTone {
    pub const fn color(self, dark: bool) -> egui::Color32 {
        match self {
            Self::Neutral => if dark { egui::Color32::from_rgb(175, 180, 190) } else { egui::Color32::from_rgb(93, 99, 110) },
            Self::Accent => ORANGE,
            Self::Success => egui::Color32::from_rgb(35, 166, 105),
            Self::Warning => egui::Color32::from_rgb(202, 137, 34),
            Self::Danger => egui::Color32::from_rgb(211, 72, 72),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface { Canvas, Panel, Elevated, Inset }
impl Surface {
    pub const fn color(self, dark: bool) -> egui::Color32 {
        match (self, dark) {
            (Self::Canvas, true) => DARK_CANVAS,
            (Self::Panel, true) => DARK_SURFACE,
            (Self::Elevated, true) => DARK_ELEVATED,
            (Self::Inset, true) => egui::Color32::from_rgb(16, 17, 20),
            (Self::Canvas, false) => LIGHT_CANVAS,
            (Self::Panel, false) => LIGHT_SURFACE,
            (Self::Elevated, false) => LIGHT_ELEVATED,
            (Self::Inset, false) => egui::Color32::from_rgb(235, 237, 241),
        }
    }
}

pub fn is_dark(ui: &egui::Ui) -> bool { ui.visuals().dark_mode }

/// Draws the consistent application identity and document state in a title row.
pub fn product_identity(ui: &mut egui::Ui, product: Product, file_name: &str, dirty: bool) {
    let dark = ui.visuals().dark_mode;
    ui.horizontal_centered(|ui| {
        ui.label(egui::RichText::new(product.name()).strong().size(17.0).color(product.accent()));
        ui.separator();
        ui.label(egui::RichText::new(file_name).size(13.0));
        if dirty {
            ui.label(egui::RichText::new("●").size(10.0).color(StatusTone::Warning.color(dark)));
            ui.label(egui::RichText::new("Unsaved").small().weak());
        }
    });
}

/// A compact, consistently padded toolbar group with a small caption.
pub fn toolbar_group<R>(ui: &mut egui::Ui, title: &str, add_contents: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let mut result = None;
    ui.vertical(|ui| {
        result = Some(ui.horizontal(|ui| add_contents(ui)).inner);
        ui.label(egui::RichText::new(title).size(10.0).weak());
    });
    result.expect("toolbar group always executes its contents")
}

/// Draw a section title with an optional muted explanation.
pub fn section_heading(ui: &mut egui::Ui, title: &str, description: Option<&str>) {
    ui.vertical(|ui| {
        ui.label(egui::RichText::new(title).strong().size(14.0));
        if let Some(description) = description {
            ui.label(egui::RichText::new(description).small().weak());
        }
    });
}

/// Draw a small status label using semantic tone colors.
pub fn status_pill(ui: &mut egui::Ui, text: &str, tone: StatusTone) {
    let color = tone.color(is_dark(ui));
    egui::Frame::new()
        .fill(color.gamma_multiply(if is_dark(ui) { 0.18 } else { 0.12 }))
        .stroke(egui::Stroke::new(1.0, color.gamma_multiply(0.35)))
        .corner_radius(egui::CornerRadius::same(5))
        .inner_margin(egui::Margin::symmetric(7, 3))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(text).size(11.0).color(color));
        });
}

/// Draws a restrained metric with a large value and a muted caption.
pub fn metric(ui: &mut egui::Ui, value: impl Into<String>, caption: &str) {
    ui.vertical(|ui| {
        ui.label(egui::RichText::new(value.into()).strong().size(20.0));
        ui.label(egui::RichText::new(caption).small().weak());
    });
}

/// Draw a neutral empty state; callers provide a real action if one is available.
pub fn empty_state(ui: &mut egui::Ui, title: &str, description: &str) {
    ui.vertical_centered(|ui| {
        ui.add_space(18.0);
        ui.label(egui::RichText::new(title).strong().size(16.0));
        ui.add_space(3.0);
        ui.label(egui::RichText::new(description).weak());
        ui.add_space(18.0);
    });
}

/// Shared panel frame. The frame does not allocate or retain document data.
pub fn surface_frame(surface: Surface, dark: bool) -> egui::Frame {
    let fill = surface.color(dark);
    let border = if dark { egui::Color32::from_rgb(55, 57, 63) } else { egui::Color32::from_rgb(222, 225, 231) };
    egui::Frame::new()
        .fill(fill)
        .stroke(egui::Stroke::new(1.0, border))
        .corner_radius(egui::CornerRadius::same(7))
        .inner_margin(egui::Margin::same(10))
}

/// Apply consistent compact or comfortable spacing to a child UI.
pub fn apply_density(ui: &mut egui::Ui, density: Density) {
    ui.spacing_mut().item_spacing = egui::vec2(density.horizontal_gap(), density.vertical_gap());
    ui.spacing_mut().button_padding = density.button_padding();
    ui.spacing_mut().interact_size.y = density.control_height();
}

/// A standard action button; disabled state and tooltip are handled by egui.
pub fn action_button(ui: &mut egui::Ui, label: &str, enabled: bool, primary: bool) -> egui::Response {
    let button = if primary {
        egui::Button::new(egui::RichText::new(label).color(egui::Color32::WHITE).strong())
            .fill(ORANGE)
            .stroke(egui::Stroke::NONE)
    } else {
        egui::Button::new(label)
    };
    ui.add_enabled(enabled, button)
}

/// Draw a separator and a compact group caption for ribbon-like toolbars.
pub fn ribbon_separator(ui: &mut egui::Ui, label: &str) {
    ui.separator();
    ui.vertical(|ui| {
        ui.add_space(3.0);
        ui.label(egui::RichText::new(label).small().weak());
    });
    ui.separator();
}

/// Draw a document/workbook/slide property row with aligned label and value.
pub fn property_row(ui: &mut egui::Ui, label: &str, value: &str) {
    ui.horizontal(|ui| {
        ui.allocate_ui_with_layout(
            egui::vec2(112.0, 22.0),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| { ui.label(egui::RichText::new(label).small().weak()); },
        );
        ui.label(egui::RichText::new(value).size(12.0));
    });
}

/// Compute a sensible number of inspector columns without forcing a narrow window.
pub fn inspector_columns(available_width: f32, min_column_width: f32, max_columns: usize) -> usize {
    if !available_width.is_finite() || !min_column_width.is_finite() || min_column_width <= 0.0 || max_columns == 0 {
        return 1;
    }
    ((available_width.max(0.0) / min_column_width).floor() as usize).clamp(1, max_columns)
}

/// Truncate a long file label by Unicode characters, preserving both ends.
pub fn compact_file_label(value: &str, max_chars: usize) -> String {
    let count = value.chars().count();
    if count <= max_chars { return value.to_owned(); }
    if max_chars < 5 { return value.chars().take(max_chars).collect(); }
    let left = (max_chars - 1) / 2;
    let right = max_chars - left - 1;
    let first: String = value.chars().take(left).collect();
    let last: String = value.chars().skip(count - right).collect();
    format!("{first}…{last}")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn products_share_one_brand_accent() {
        assert_eq!(Product::Text.accent(), Product::Sheets.accent());
        assert_eq!(Product::Sheets.accent(), Product::Slides.accent());
    }
    #[test] fn product_names_are_stable() {
        assert_eq!(Product::Text.name(), "StrudelText");
        assert_eq!(Product::Sheets.name(), "StrudelSheets");
        assert_eq!(Product::Slides.name(), "StrudelSlides");
    }
    #[test] fn density_is_compact_without_negative_spacing() {
        for density in [Density::Comfortable, Density::Compact] {
            assert!(density.control_height() > 0.0);
            assert!(density.horizontal_gap() >= 0.0);
            assert!(density.vertical_gap() >= 0.0);
        }
    }
    #[test] fn inspector_columns_respect_bounds() {
        assert_eq!(inspector_columns(100.0, 250.0, 4), 1);
        assert_eq!(inspector_columns(900.0, 250.0, 4), 3);
        assert_eq!(inspector_columns(2000.0, 250.0, 4), 4);
        assert_eq!(inspector_columns(f32::NAN, 250.0, 4), 1);
    }
    #[test] fn compact_labels_preserve_both_ends() {
        assert_eq!(compact_file_label("very-long-document-name.stext", 12), "very-….stext");
        assert_eq!(compact_file_label("short", 12), "short");
    }
    #[test] fn compact_labels_handle_small_limits() {
        assert_eq!(compact_file_label("StrudelOffice", 3), "Str");
        assert_eq!(compact_file_label("StrudelOffice", 0), "");
    }
    #[test] fn surface_roles_are_distinct() {
        assert_ne!(Surface::Canvas.color(true), Surface::Panel.color(true));
        assert_ne!(Surface::Panel.color(false), Surface::Inset.color(false));
    }
}
