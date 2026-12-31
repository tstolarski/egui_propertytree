use std::borrow::Cow;

use crate::PropertyDisplay;
use crate::default_impls::{simple_field_impl, simple_field_impl_accessory, simple_field_impl_accessory_renamed, simple_field_unit_enum};


simple_field_impl_accessory!(egui::Pos2, "Pos2", x, y);
simple_field_impl_accessory!(egui::Vec2, "Vec2", x, y);

simple_field_impl!(egui::Rect, "Rect", min, max);

simple_field_unit_enum!(egui::Align, "Align", Min, Center, Max);

simple_field_impl_accessory_renamed!(egui::Align2, "Align2", [ 0[0] ] = ("horizontal", "{:?}"), [ 0[1] ] = ("vertical", "{:?}"));


impl PropertyDisplay for egui::Color32 {
    fn type_name() -> Cow<'static, str> {
        Cow::Borrowed("Color32")
    }

    fn accessory_text(&self) -> Cow<'static, str> {
        Cow::Owned(format!("#{:02X}{:02X}{:02X}{:02X}", self.r(), self.g(), self.b(), self.a()))
    }

    fn accessory_ui(&self, context: &crate::field::FieldContext, ui: &mut egui::Ui) {
        let font_id = egui::TextStyle::Body.resolve(ui.style());
        let font_size: f32 = font_id.size;
        let (rect, _response) = ui.allocate_exact_size(
            egui::Vec2::splat(font_size),
            egui::Sense::empty()
        );

        ui.painter().rect_filled(rect, 2.0, *self);
        context.settings.field_accessory_label(ui, &format!("#{:02X}{:02X}{:02X}{:02X}", self.r(), self.g(), self.b(), self.a()));
    }

    fn expanded_ui(&self, _context: &crate::field::FieldContext, ui: &mut egui::Ui) -> egui::Response {
        let mut copy = *self;
        ui.scope(|ui| {
            ui.disable();
            ui.color_edit_button_srgba(&mut copy)
        }).inner
    }

    fn expanded_ui_mut(&mut self, _context: &crate::field::FieldContext, ui: &mut egui::Ui) -> egui::Response {
        ui.color_edit_button_srgba(self)
    }
}
