
use std::borrow::Cow;

use crate::PropertyDisplay;
use crate::field::{FieldContext, FieldKind};


impl<T: PropertyDisplay> PropertyDisplay for &[T] {
    fn type_name() -> Cow<'static, str> {
        Cow::Owned(format!("&[{}]", T::type_name()))
    }

    fn accessory_text(&self) -> Cow<'static, str> {
        Cow::Owned(format!("&[{}] {{{}}}", T::type_name(), self.len()))
    }

    fn is_expandable(&self) -> bool {
        true
    }

    fn expanded_ui(&self, context: &FieldContext, ui: &mut egui::Ui) -> egui::Response {
        ui.vertical(|ui| {
            for (index, value) in self.iter().enumerate() {
                value.field_ui(&FieldContext {
                    name: Cow::Owned(format!("[{}]", index)),
                    kind: FieldKind::PublicGeneral,
                    depth: context.depth.saturating_add(1),
                    settings: context.settings.clone(),
                }, ui);
            }
        }).response
    }

    fn expanded_ui_mut(&mut self, context: &FieldContext, ui: &mut egui::Ui) -> egui::Response {
        ui.vertical(|ui| {
            for (index, value) in self.iter().enumerate() {
                value.field_ui(&FieldContext {
                    name: Cow::Owned(format!("[{}]", index)),
                    kind: FieldKind::PublicGeneral,
                    depth: context.depth.saturating_add(1),
                    settings: context.settings.clone(),
                }, ui);
            }
        }).response
    }
}

impl<T: PropertyDisplay> PropertyDisplay for &mut [T] {
    fn type_name() -> Cow<'static, str> {
        Cow::Owned(format!("&[{}]", T::type_name()))
    }

    fn accessory_text(&self) -> Cow<'static, str> {
        Cow::Owned(format!("&[{}] {{{}}}", T::type_name(), self.len()))
    }

    fn is_expandable(&self) -> bool {
        true
    }

    fn expanded_ui(&self, context: &FieldContext, ui: &mut egui::Ui) -> egui::Response {
        ui.vertical(|ui| {
            for (index, value) in self.iter().enumerate() {
                value.field_ui(&FieldContext {
                    name: Cow::Owned(format!("[{}]", index)),
                    kind: FieldKind::PublicGeneral,
                    depth: context.depth.saturating_add(1),
                    settings: context.settings.clone(),
                }, ui);
            }
        }).response
    }

    fn expanded_ui_mut(&mut self, context: &FieldContext, ui: &mut egui::Ui) -> egui::Response {
        ui.vertical(|ui| {
            for (index, value) in self.iter_mut().enumerate() {
                value.field_ui_mut(&FieldContext {
                    name: Cow::Owned(format!("[{}]", index)),
                    kind: FieldKind::PublicGeneral,
                    depth: context.depth.saturating_add(1),
                    settings: context.settings.clone(),
                }, ui);
            }
        }).response
    }
}


impl<T: PropertyDisplay> PropertyDisplay for [T] {
    fn type_name() -> Cow<'static, str> {
        Cow::Owned(format!("[{}]", T::type_name()))
    }

    fn accessory_text(&self) -> Cow<'static, str> {
        Cow::Owned(format!("[{}] {{{}}}", T::type_name(), self.len()))
    }

    fn is_expandable(&self) -> bool {
        true
    }

    fn expanded_ui(&self, context: &FieldContext, ui: &mut egui::Ui) -> egui::Response {
        ui.vertical(|ui| {
            for (index, value) in self.iter().enumerate() {
                value.field_ui(&FieldContext {
                    name: Cow::Owned(format!("[{}]", index)),
                    kind: FieldKind::PublicGeneral,
                    depth: context.depth.saturating_add(1),
                    settings: context.settings.clone(),
                }, ui);
            }
        }).response
    }

    fn expanded_ui_mut(&mut self, context: &FieldContext, ui: &mut egui::Ui) -> egui::Response {
        ui.vertical(|ui| {
            for (index, value) in self.iter_mut().enumerate() {
                value.field_ui_mut(&FieldContext {
                    name: Cow::Owned(format!("[{}]", index)),
                    kind: FieldKind::PublicGeneral,
                    depth: context.depth.saturating_add(1),
                    settings: context.settings.clone(),
                }, ui);
            }
        }).response
    }
}

impl<T: PropertyDisplay, const N: usize> PropertyDisplay for [T; N] {
    fn type_name() -> Cow<'static, str> {
        Cow::Owned(format!("[{}; {}]", T::type_name(), N))
    }

    fn accessory_text(&self) -> Cow<'static, str> {
        Cow::Owned(format!("[{}; {}]", T::type_name(), N))
    }

    fn is_expandable(&self) -> bool {
        true
    }

    fn expanded_ui(&self, context: &FieldContext, ui: &mut egui::Ui) -> egui::Response {
        PropertyDisplay::expanded_ui(&self[..], context, ui)
    }

    fn expanded_ui_mut(&mut self, context: &FieldContext, ui: &mut egui::Ui) -> egui::Response {
        PropertyDisplay::expanded_ui_mut(&mut self[..], context, ui)
    }
}

impl<T: PropertyDisplay> PropertyDisplay for Vec<T> {
    fn type_name() -> Cow<'static, str> {
        Cow::Owned(format!("Vec<{}>", T::type_name()))
    }

    fn accessory_text(&self) -> Cow<'static, str> {
        Cow::Owned(format!("Vec<{}> {{{}}}", T::type_name(), self.len()))
    }

    fn is_expandable(&self) -> bool {
        true
    }

    fn expanded_ui(&self, context: &FieldContext, ui: &mut egui::Ui) -> egui::Response {
        PropertyDisplay::expanded_ui(&self[..], context, ui)
    }

    fn expanded_ui_mut(&mut self, context: &FieldContext, ui: &mut egui::Ui) -> egui::Response {
        PropertyDisplay::expanded_ui_mut(&mut self[..], context, ui)
    }
}

impl<T: PropertyDisplay> PropertyDisplay for std::collections::VecDeque<T> {
    fn type_name() -> Cow<'static, str> {
        Cow::Owned(format!("VecDeque<{}>", T::type_name()))
    }

    fn accessory_text(&self) -> Cow<'static, str> {
        Cow::Owned(format!("VecDeque<{}> {{{}}}", T::type_name(), self.len()))
    }

    fn is_expandable(&self) -> bool {
        true
    }

    fn expanded_ui(&self, context: &FieldContext, ui: &mut egui::Ui) -> egui::Response {
        ui.vertical(|ui| {
            for (index, value) in self.iter().enumerate() {
                value.field_ui(&FieldContext {
                    name: Cow::Owned(format!("[{}]", index)),
                    kind: FieldKind::PublicGeneral,
                    depth: context.depth.saturating_add(1),
                    settings: context.settings.clone(),
                }, ui);
            }
        }).response
    }

    fn expanded_ui_mut(&mut self, context: &FieldContext, ui: &mut egui::Ui) -> egui::Response {
        ui.vertical(|ui| {
            for (index, value) in self.iter_mut().enumerate() {
                value.field_ui_mut(&FieldContext {
                    name: Cow::Owned(format!("[{}]", index)),
                    kind: FieldKind::PublicGeneral,
                    depth: context.depth.saturating_add(1),
                    settings: context.settings.clone(),
                }, ui);
            }
        }).response
    }
}
