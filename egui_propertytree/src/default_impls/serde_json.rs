
use std::borrow::Cow;

use crate::{PropertyDisplay, field::{FieldContext, FieldKind}};


impl PropertyDisplay for serde_json::Value {
    fn type_name() -> Cow<'static, str> {
        Cow::Borrowed("Value")
    }

    fn accessory_text(&self) -> Cow<'static, str> {
        match self {
            serde_json::Value::Null => Cow::Borrowed("null"),
            serde_json::Value::Bool(value) => Cow::Borrowed(if *value { "true" } else { "false" }),
            serde_json::Value::Number(number) => PropertyDisplay::accessory_text(number),
            serde_json::Value::String(value) => PropertyDisplay::accessory_text(value),
            serde_json::Value::Array(values) => Cow::Owned(format!("Array {{{}}}", values.len())),
            serde_json::Value::Object(map) => PropertyDisplay::accessory_text(map),
        }
    }

    fn is_expandable(&self) -> bool {
        match self {
            serde_json::Value::Null => false,
            serde_json::Value::Bool(_) => false,
            serde_json::Value::Number(_) => false,
            serde_json::Value::String(_) => true,
            serde_json::Value::Array(_) => true,
            serde_json::Value::Object(_) => true,
        }
    }

    fn expanded_ui(&self, context: &FieldContext, ui: &mut egui::Ui) -> egui::Response {
        match self {
            serde_json::Value::Null => ui.label("null"),
            serde_json::Value::Bool(value) => ui.label(if *value { "true" } else { "false" }),
            serde_json::Value::Number(number) => PropertyDisplay::expanded_ui(
                number,
                context,
                ui
            ),
            serde_json::Value::String(value) => PropertyDisplay::expanded_ui(
                value,
                context,
                ui
            ),
            serde_json::Value::Array(values) => PropertyDisplay::expanded_ui(
                values,
                context,
                ui
            ),
            serde_json::Value::Object(map) => PropertyDisplay::expanded_ui(
                map,
                context,
                ui
            ),
        }
    }

    fn expanded_ui_mut(&mut self, context: &FieldContext, ui: &mut egui::Ui) -> egui::Response {
        match self {
            serde_json::Value::Null => ui.label("null"),
            serde_json::Value::Bool(value) => ui.label(if *value { "true" } else { "false" }),
            serde_json::Value::Number(number) => PropertyDisplay::expanded_ui_mut(
                number,
                context,
                ui
            ),
            serde_json::Value::String(value) => PropertyDisplay::expanded_ui_mut(
                value,
                context,
                ui
            ),
            serde_json::Value::Array(values) => PropertyDisplay::expanded_ui_mut(
                values,
                context,
                ui
            ),
            serde_json::Value::Object(map) => PropertyDisplay::expanded_ui_mut(
                map,
                context,
                ui
            ),
        }
    }
}

impl PropertyDisplay for serde_json::Number {
    fn type_name() -> Cow<'static, str> {
        Cow::Borrowed("Number")
    }

    fn accessory_text(&self) -> Cow<'static, str> {
        Cow::Owned(format!("{}", self))
    }

    fn is_expandable(&self) -> bool {
        false
    }

    fn expanded_ui(&self, _context: &FieldContext, ui: &mut egui::Ui) -> egui::Response {
        ui.label(format!("{}", self))
    }

    fn expanded_ui_mut(&mut self, _context: &FieldContext, ui: &mut egui::Ui) -> egui::Response {
        ui.label(format!("{}", self))
    }
}

impl PropertyDisplay for serde_json::Map<String, serde_json::Value> {
    fn type_name() -> Cow<'static, str> {
        todo!()
    }

    fn accessory_text(&self) -> Cow<'static, str> {
        Cow::Owned(format!("Map {{{}}}", self.len()))
    }

    fn is_expandable(&self) -> bool {
        true
    }

    fn expanded_ui(&self, context: &FieldContext, ui: &mut egui::Ui) -> egui::Response {
        ui.vertical(|ui| {
            for (key, value) in self.iter() {
                value.field_ui(&FieldContext {
                    depth: context.depth.saturating_add(1),
                    name: Cow::Borrowed(key),
                    kind: FieldKind::PublicGeneral,
                    settings: context.settings.clone(),
                }, ui);
            }
        }).response
    }

    fn expanded_ui_mut(&mut self, context: &FieldContext, ui: &mut egui::Ui) -> egui::Response {
        ui.vertical(|ui| {
            for (key, value) in self.iter_mut() {
                value.field_ui_mut(&FieldContext {
                    depth: context.depth.saturating_add(1),
                    name: Cow::Borrowed(key),
                    kind: FieldKind::PublicGeneral,
                    settings: context.settings.clone(),
                }, ui);
            }
        }).response
    }
}
