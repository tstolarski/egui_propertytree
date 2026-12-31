use std::borrow::Cow;

use crate::PropertyDisplay;
use crate::field::{FieldContext, FieldKind};


impl PropertyDisplay for egui::Pos2 {
    fn type_name() -> Cow<'static, str> {
        Cow::Borrowed("Pos2")
    }

    fn accessory_text(&self) -> Cow<'static, str> {
        Cow::Owned(format!("Pos2({}, {})", self.x, self.y))
    }

    fn expanded_ui(&self, context: &crate::field::FieldContext, ui: &mut egui::Ui) -> egui::Response {
        ui.vertical(|ui| {
            self.x.field_ui(&FieldContext {
                name: Cow::Borrowed("x"),
                kind: FieldKind::PublicGeneral,
                depth: context.depth.saturating_add(1),
                settings: context.settings.clone(),
            }, ui);

            self.y.field_ui(&FieldContext {
                name: Cow::Borrowed("x"),
                kind: FieldKind::PublicGeneral,
                depth: context.depth.saturating_add(1),
                settings: context.settings.clone(),
            }, ui);
        }).response
    }

    fn expanded_ui_mut(&mut self, context: &crate::field::FieldContext, ui: &mut egui::Ui) -> egui::Response {
        ui.vertical(|ui| {
            self.x.field_ui_mut(&FieldContext {
                name: Cow::Borrowed("x"),
                kind: FieldKind::PublicGeneral,
                depth: context.depth.saturating_add(1),
                settings: context.settings.clone(),
            }, ui);

            self.y.field_ui_mut(&FieldContext {
                name: Cow::Borrowed("x"),
                kind: FieldKind::PublicGeneral,
                depth: context.depth.saturating_add(1),
                settings: context.settings.clone(),
            }, ui);
        }).response
    }
}
