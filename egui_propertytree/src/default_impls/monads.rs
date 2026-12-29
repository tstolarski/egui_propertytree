use std::borrow::Cow;

use crate::PropertyDisplay;
use crate::field::FieldContext;


impl<T: PropertyDisplay> PropertyDisplay for Option<T> {
    fn type_name() -> Cow<'static, str> {
        Cow::Owned(format!("Option<{}>", T::type_name()))
    }

    fn accessory_text(&self) -> Cow<'static, str> {
        match self {
            Some(value) => Cow::Owned(format!("Some({})", value.accessory_text())),
            None => Cow::Borrowed("None")
        }
    }

    fn is_expandable(&self) -> bool {
        self.is_some()
    }

    fn expanded_ui(&self, context: &FieldContext, ui: &mut egui::Ui) -> egui::Response {
        match self {
            Some(value) => {
                value.expanded_ui(context, ui)
            },
            None => ui.label("None"),
        }
    }

    fn expanded_ui_mut(&mut self, context: &FieldContext, ui: &mut egui::Ui) -> egui::Response {
        match self {
            Some(value) => {
                value.expanded_ui_mut(context, ui)
            },
            None => ui.label("None"),
        }
    }
}

impl <T: PropertyDisplay, E: std::error::Error> PropertyDisplay for Result<T, E> {
    fn type_name() -> Cow<'static, str> {
        Cow::Owned(format!("Result<{}>", T::type_name()))
    }

    fn accessory_text(&self) -> Cow<'static, str> {
        match self {
            Ok(value) => Cow::Owned(format!("Ok({})", value.accessory_text())),
            Err(_) => Cow::Borrowed("Err")
        }
    }

    fn is_expandable(&self) -> bool {
        true
    }

    fn expanded_ui(&self, context: &FieldContext, ui: &mut egui::Ui) -> egui::Response {
        match self {
            Ok(value) => value.expanded_ui(context, ui),
            Err(error) => ui.label(format!("{error}")),
        }
    }

    fn expanded_ui_mut(&mut self, context: &FieldContext, ui: &mut egui::Ui) -> egui::Response {
        match self {
            Ok(value) => value.expanded_ui_mut(context, ui),
            Err(error) => ui.label(format!("{error}")),
        }
    }
}
