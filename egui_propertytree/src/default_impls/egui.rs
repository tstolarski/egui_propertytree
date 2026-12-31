use std::borrow::Cow;

use crate::default_impls::{simple_field_impl, simple_field_impl_accessory, simple_field_impl_accessory_renamed, simple_field_unit_enum};


simple_field_impl_accessory!(egui::Pos2, "Pos2", x, y);
simple_field_impl_accessory!(egui::Vec2, "Vec2", x, y);

simple_field_impl!(egui::Rect, "Rect", min, max);

simple_field_unit_enum!(egui::Align, "Align", Min, Center, Max);

simple_field_impl_accessory_renamed!(egui::Align2, "Align2", [ 0[0] ] = ("horizontal", "{:?}"), [ 0[1] ] = ("vertical", "{:?}"));
