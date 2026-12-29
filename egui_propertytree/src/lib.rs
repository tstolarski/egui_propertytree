
use std::borrow::Cow;

pub use egui_propertytree_derive::PropertyDisplay;


mod default_impls;
pub mod widgets;

pub use widgets::PropertyTree;


pub trait PropertyDisplay {
    fn type_name() -> Cow<'static, str>;

    /// Text that appears after the field name in the property line, e.g. the type name or literal.
    /// 
    /// For more customizability you can override [`Self::accessory_ui`].
    fn accessory_text(&self) -> Cow<'static, str>;

    /// UI that appears after the field name in the property line.
    /// 
    /// If you don't need any kind of special UI, prefer overriding [`Self::accessory_text`].
    fn accessory_ui(&self, ui: &mut egui::Ui) {
        ui.label(self.accessory_text());
    }

    /// Whether this field can be "expanded".
    /// Usually true for structs and struct enums, may be false for unit/scalar types.
    fn is_expandable(&self) -> bool;

    /// The UI this should show when expanded in read-only mode.
    fn expanded_ui(&self, ui: &mut egui::Ui) -> egui::Response;

    /// The UI this should show when expanded in read-write mode.
    fn expanded_ui_mut(&mut self, ui: &mut egui::Ui) -> egui::Response;
}
