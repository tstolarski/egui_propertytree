use std::borrow::Cow;

use crate::PropertyDisplay;


impl<
    'a, T: PropertyDisplay
> PropertyDisplay for Cow<'a, T>
    where T: ToOwned + ?Sized, T::Owned: PropertyDisplay
{
    fn type_name() -> Cow<'static, str> {
        Cow::Owned(format!("Cow<{}>", T::type_name()))
    }

    fn accessory_text(&self) -> Cow<'static, str> {
        match self {
            Cow::Borrowed(value) => Cow::Owned(format!("Borrowed({})", value.accessory_text())),
            Cow::Owned(value) => Cow::Owned(format!("Owned({})", value.accessory_text())),
        }
    }

    fn accessory_ui(&self, context: &crate::field::FieldContext, ui: &mut egui::Ui) {
        match self {
            Cow::Borrowed(value) => {
                crate::default_impls::accessory_wrap_tightly(context, ui, "Borrowed(", *value, ")");
            },
            Cow::Owned(value) => {
                crate::default_impls::accessory_wrap_tightly(context, ui, "Owned(", value, ")");
            },
        }
    }

    fn expanded_ui(&self, context: &crate::field::FieldContext, ui: &mut egui::Ui) -> egui::Response {
        match self {
            Cow::Borrowed(value) => value.expanded_ui(context, ui),
            Cow::Owned(value) => value.expanded_ui(context, ui),
        }
    }

    fn expanded_ui_mut(&mut self, context: &crate::field::FieldContext, ui: &mut egui::Ui) -> egui::Response {
        match self {
            Cow::Borrowed(value) => {
                if ui.button("Make owned").clicked() {
                    self.to_mut().expanded_ui_mut(context, ui)
                } else {
                    value.expanded_ui(context, ui)
                }
            },
            Cow::Owned(value) => value.expanded_ui_mut(context, ui),
        }
    }
}