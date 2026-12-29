
use std::borrow::Cow;

use crate::PropertyDisplay;
use crate::field::FieldContext;


impl PropertyDisplay for bool {
    fn type_name() -> Cow<'static, str> {
        Cow::Borrowed("bool")
    }

    fn accessory_text(&self) -> Cow<'static, str> {
        Cow::Borrowed(if *self { "true" } else { "false" })
    }

    fn is_expandable(&self) -> bool {
        false
    }

    fn expanded_ui(&self, _context: &FieldContext, ui: &mut egui::Ui) -> egui::Response {
        ui.label(if *self { "true" } else { "false" })
    }

    fn expanded_ui_mut(&mut self, _context: &FieldContext, ui: &mut egui::Ui) -> egui::Response {
        ui.label(if *self { "true" } else { "false" })
    }
}

macro_rules! impl_propertytree_integer {
    ($($typename:ty),+) => {
        $(
        impl PropertyDisplay for $typename {
            fn type_name() -> Cow<'static, str> {
                Cow::Borrowed(&stringify!($typename))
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
        )+
    }
}

impl_propertytree_integer!(u8, u16, u32, u64, u128, usize);
impl_propertytree_integer!(i8, i16, i32, i64, i128, isize);

macro_rules! impl_propertytree_float {
    ($($typename:ty),+) => {
        $(
        impl PropertyDisplay for $typename {
            fn type_name() -> Cow<'static, str> {
                Cow::Borrowed(&stringify!($typename))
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
        )+
    }
}

impl_propertytree_float!(f32, f64);
