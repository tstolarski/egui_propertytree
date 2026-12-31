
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

    fn is_expandable_mut(&self) -> bool {
        true
    }

    fn expanded_ui(&self, _context: &FieldContext, ui: &mut egui::Ui) -> egui::Response {
        ui.label(if *self { "true" } else { "false" })
    }

    fn expanded_ui_mut(&mut self, _context: &FieldContext, ui: &mut egui::Ui) -> egui::Response {
        ui.checkbox(self, if *self { "true" } else { "false" })
    }
}

macro_rules! impl_propertytree_integer_numeric {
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

            fn is_expandable_mut(&self) -> bool {
                true
            }

            fn expanded_ui(&self, _context: &FieldContext, ui: &mut egui::Ui) -> egui::Response {
                ui.label(format!("{}", self))
            }

            fn expanded_ui_mut(&mut self, _context: &FieldContext, ui: &mut egui::Ui) -> egui::Response {
                ui.add(egui::DragValue::new(self))
            }
        }
        )+
    }
}

impl_propertytree_integer_numeric!(u8, u16, u32, u64, usize);
impl_propertytree_integer_numeric!(std::num::NonZeroU8, std::num::NonZeroU16, std::num::NonZeroU32, std::num::NonZeroU64, std::num::NonZeroU128, std::num::NonZeroUsize);
impl_propertytree_integer_numeric!(i8, i16, i32, i64, isize);

// For some reason egui doesn't have u128 or i128 defined as Numeric, which is needed for DragValue.
// It also doesn't support the signed NonZero types, either.
// These are standard library number types though, so I want to be able to support them.
// To deal with this, we make a thin wrapper that allows them to be Numeric and use that for the mutability.
#[derive(Clone, Copy)]
#[derive(PartialEq)]
#[derive(PartialOrd)]
struct NumericWrapper<T>(T);

macro_rules! impl_numeric_wrapper_primitive {
    ($($typename:ty),+) => {
        $(
        impl egui::emath::Numeric for NumericWrapper<$typename> {
            const INTEGRAL: bool = true;

            const MIN: Self = Self(<$typename>::MIN);

            const MAX: Self = Self(<$typename>::MAX);

            fn to_f64(self) -> f64 {
                self.0 as f64
            }

            fn from_f64(num: f64) -> Self {
                Self(num as $typename)
            }
        }
        )+
    }
}

macro_rules! impl_numeric_wrapper_nonzero {
    ($($typename:ty),+) => {
        $(
        impl egui::emath::Numeric for NumericWrapper<$typename> {
            const INTEGRAL: bool = true;

            const MIN: Self = Self(<$typename>::MIN);

            const MAX: Self = Self(<$typename>::MAX);

            fn to_f64(self) -> f64 {
                self.0.get() as f64
            }

            fn from_f64(num: f64) -> Self {
                Self(<$typename>::new(num.round().max(1.0) as _).unwrap_or(<$typename>::MIN))
            }
        }
        )+
    }
}

macro_rules! impl_propertytree_integer_numeric_wrapper {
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

            fn is_expandable_mut(&self) -> bool {
                true
            }

            fn expanded_ui(&self, _context: &FieldContext, ui: &mut egui::Ui) -> egui::Response {
                ui.label(format!("{}", self))
            }

            fn expanded_ui_mut(&mut self, _context: &FieldContext, ui: &mut egui::Ui) -> egui::Response {
                let mut numeric_wrapper = NumericWrapper(*self);
                let response = ui.add(egui::DragValue::new(&mut numeric_wrapper));
                if response.changed() && numeric_wrapper.0 != *self {
                    *self = numeric_wrapper.0;
                }
                response
            }
        }
        )+
    }
}

impl_numeric_wrapper_primitive!(u128, i128);
impl_propertytree_integer_numeric_wrapper!(u128, i128);
impl_numeric_wrapper_nonzero!(std::num::NonZeroI8, std::num::NonZeroI16, std::num::NonZeroI32, std::num::NonZeroI64, std::num::NonZeroI128, std::num::NonZeroIsize);
impl_propertytree_integer_numeric_wrapper!(std::num::NonZeroI8, std::num::NonZeroI16, std::num::NonZeroI32, std::num::NonZeroI64, std::num::NonZeroI128, std::num::NonZeroIsize);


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

            fn is_expandable_mut(&self) -> bool {
                true
            }

            fn expanded_ui(&self, _context: &FieldContext, ui: &mut egui::Ui) -> egui::Response {
                ui.label(format!("{}", self))
            }

            fn expanded_ui_mut(&mut self, _context: &FieldContext, ui: &mut egui::Ui) -> egui::Response {
                ui.add(egui::DragValue::new(self))
            }
        }
        )+
    }
}

impl_propertytree_float!(f32, f64);
