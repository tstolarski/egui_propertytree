
use std::borrow::Cow;

use crate::PropertyDisplay;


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

    fn expanded_ui(&self, ui: &mut egui::Ui) -> egui::Response {
        match self {
            serde_json::Value::Null => ui.label("null"),
            serde_json::Value::Bool(value) => ui.label(if *value { "true" } else { "false" }),
            serde_json::Value::Number(number) => PropertyDisplay::expanded_ui(number, ui),
            serde_json::Value::String(value) => PropertyDisplay::expanded_ui(value, ui),
            serde_json::Value::Array(values) => PropertyDisplay::expanded_ui(values, ui),
            serde_json::Value::Object(map) => PropertyDisplay::expanded_ui(map, ui),
        }
    }

    fn expanded_ui_mut(&mut self, ui: &mut egui::Ui) -> egui::Response {
        match self {
            serde_json::Value::Null => ui.label("null"),
            serde_json::Value::Bool(value) => ui.label(if *value { "true" } else { "false" }),
            serde_json::Value::Number(number) => PropertyDisplay::expanded_ui_mut(number, ui),
            serde_json::Value::String(value) => PropertyDisplay::expanded_ui_mut(value, ui),
            serde_json::Value::Array(values) => PropertyDisplay::expanded_ui_mut(values, ui),
            serde_json::Value::Object(map) => PropertyDisplay::expanded_ui_mut(map, ui),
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

    fn expanded_ui(&self, ui: &mut egui::Ui) -> egui::Response {
        ui.label(format!("{}", self))
    }

    fn expanded_ui_mut(&mut self, ui: &mut egui::Ui) -> egui::Response {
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

    fn expanded_ui(&self, ui: &mut egui::Ui) -> egui::Response {
        ui.vertical(|ui| {
            for (key, value) in self.iter() {
                ui.add(
                    crate::widgets::field::PropertyTreeField::new(
                        value,
                        key,
                        false
                    )
                );
            }
        }).response
    }

    fn expanded_ui_mut(&mut self, ui: &mut egui::Ui) -> egui::Response {
        ui.vertical(|ui| {
            for (key, value) in self.iter() {
                ui.add(
                    crate::widgets::field::PropertyTreeField::new(
                        value,
                        key,
                        false
                    )
                );
            }
        }).response
    }
}
