
use std::borrow::Cow;

use egui::RichText;

pub use egui_propertytree_derive::PropertyDisplay;


mod default_impls;
pub mod field;
pub mod settings;
pub mod tree;

pub use tree::{PropertyTree, PropertyTreeMut};

use field::FieldContext;


/// A trait that determines how a type can be drawn in the property tree.
/// 
/// The most pertinent methods to define are [`Self::accessory_text`], which determines what text appears next
/// to the field name in the expandable field entry, and [`Self::expanded_ui`], which determines what is drawn
/// in the expanded field.
/// If your field can be represented without needing expansion, you can override [`Self::is_expandable`] and
/// return `false`.
/// 
/// You can define [`Self::accessory_ui`] if you want more control over how the accessory is drawn, for instance,
/// if your type is best represented by a graphic even in a small space (such as a colour).
/// 
/// Defining [`Self::expanded_ui_mut`] lets you make controls that modify the type in some way when a
/// [`PropertyTreeMut`] is used.
/// 
/// This trait is not yet completely stable and is subject to changes until the library is out of alpha/beta.
pub trait PropertyDisplay {
    fn type_name() -> Cow<'static, str>;

    /// Text that appears after the field name in the property line, e.g. the type name or literal.
    /// 
    /// For more customizability you can override [`Self::accessory_ui`].
    fn accessory_text(&self) -> Cow<'static, str>;

    /// UI that appears after the field name in the property line.
    /// 
    /// If you don't need any kind of special UI, prefer overriding [`Self::accessory_text`].
    fn accessory_ui(&self, _context: &FieldContext, ui: &mut egui::Ui) {
        ui.label(RichText::new(self.accessory_text()).italics().weak());
    }

    /// Whether this field can be "expanded".
    /// Usually true for structs and struct enums, may be false for unit/scalar types.
    fn is_expandable(&self) -> bool { 
        true
    }

    /// Whether this field can be "expanded" when in mutable mode.
    /// This is most useful for scalars, such as integers, where they may not be expandable normally
    /// but can be expanded for the purpose of editing when using [`crate::PropertyTreeMut`].
    fn is_expandable_mut(&self) -> bool { 
        self.is_expandable()
    }

    /// The UI this should show when expanded in read-only mode.
    fn expanded_ui(&self, context: &FieldContext, ui: &mut egui::Ui) -> egui::Response;

    /// The UI this should show when expanded in read-write mode.
    fn expanded_ui_mut(&mut self, context: &FieldContext, ui: &mut egui::Ui) -> egui::Response {
        self.expanded_ui(context, ui)
    }

    /// The "header UI", aka how the field looks on the line where it is collapsed.
    fn header_ui(&self, context: &FieldContext, ui: &mut egui::Ui) {
        ui.label(RichText::new(&*context.name).strong());

        self.accessory_ui(context, ui);
    }

    /// How this is drawn as a field
    fn field_ui(&self, context: &FieldContext, ui: &mut egui::Ui) -> egui::Response {
        let id = ui.make_persistent_id(&*context.name);

        if self.is_expandable() {
            egui::collapsing_header::CollapsingState::load_with_default_open(
                ui.ctx(),
                id,
                context.depth < context.settings.default_open_depth()
            ).show_header(ui, |ui| {
                self.header_ui(context, ui);
            }).body(|ui| {
                self.expanded_ui(context, ui);
            }).0
        } else {
            ui.horizontal(|ui| {
                // Create equivalent space that would have been made by the collapsing header
                let prev_item_spacing = ui.spacing_mut().item_spacing;
                ui.spacing_mut().item_spacing.x = 0.0;
                ui.allocate_space(
                    egui::vec2(ui.spacing().indent, ui.spacing().icon_width)
                );
                ui.spacing_mut().item_spacing = prev_item_spacing;

                self.header_ui(context, ui);
            }).response
        }
    }

    /// How this is drawn as a field (when mutable)
    fn field_ui_mut(&mut self, context: &FieldContext, ui: &mut egui::Ui) -> egui::Response {
        let id = ui.make_persistent_id(&*context.name);

        if self.is_expandable_mut() {
            egui::collapsing_header::CollapsingState::load_with_default_open(
                ui.ctx(),
                id,
                context.depth < context.settings.default_open_depth()
            ).show_header(ui, |ui| {
                self.header_ui(context, ui);
            }).body(|ui| {
                self.expanded_ui_mut(context, ui);
            }).0
        } else {
            ui.horizontal(|ui| {
                // Create equivalent space that would have been made by the collapsing header
                let prev_item_spacing = ui.spacing_mut().item_spacing;
                ui.spacing_mut().item_spacing.x = 0.0;
                ui.allocate_space(
                    egui::vec2(ui.spacing().indent, ui.spacing().icon_width)
                );
                ui.spacing_mut().item_spacing = prev_item_spacing;

                self.header_ui(context, ui);
            }).response
        }
    }
}
