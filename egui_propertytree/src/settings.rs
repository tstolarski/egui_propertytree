
/// Trait that allows surfacing settings that fields can read.
/// 
/// You can use a struct that implements this trait with
/// [`crate::PropertyTree::with_settings`] to have more control over
/// how fields are drawn.
/// 
/// If you just want a simple implementation for most cases, use [`PropertyTreeSettings`].
pub trait PropertyTreeSettingProvider {
    /// What depth at which the tree should start with its branches expanded.
    /// 
    /// Beyond this depth, any further branches are closed by default.
    fn default_open_depth(&self) -> u32;

    /// Function that draws the UI for an identifier based on its name.
    fn field_identifier_label(&self, ui: &mut egui::Ui, text: &str) -> egui::Response {
        ui.label(egui::RichText::new(text).strong())
    }

    /// Function that draws the UI for the text parts of the accessory part of a field.
    /// 
    /// Custom implementations of [`crate::PropertyDisplay::accessory_ui`] can use this to show
    /// text in the same style as if the function were not implemented, while respecting any user
    /// settings overrides.
    fn field_accessory_label(&self, ui: &mut egui::Ui, text: &str) -> egui::Response {
        ui.label(egui::RichText::new(text).italics())
    }
}

/// Default implementation of PropertyTreeSettingProvider
pub struct PropertyTreeSettings {
    pub default_open_depth: u32
}

impl Default for PropertyTreeSettings {
    fn default() -> Self {
        Self {
            default_open_depth: 3
        }
    }
}

impl PropertyTreeSettingProvider for PropertyTreeSettings {
    fn default_open_depth(&self) -> u32 {
        self.default_open_depth
    }
}
