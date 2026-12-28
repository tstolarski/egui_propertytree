
use std::borrow::Cow;


pub trait PropertyTree {
    fn type_name() -> Cow<'static, str>;

    /// Text that appears after the field name in the property line, e.g. the type name or literal.
    /// 
    /// For more customizability you can override [`Self::accessory_ui`].
    fn accessory_text(&self) -> Cow<'static, str>;

    /// UI that appears after the field name in the property line.
    /// 
    /// If you don't need any kind of special UI, prefer overriding [`Self::accessory_text`].
    fn accessory_ui(&self, ui: &mut egui::Ui) {
        ui.label(self.accessory_text());
    }

    /// Whether this field can be "expanded".
    /// Usually true for structs and struct enums, may be false for unit/scalar types.
    fn is_expandable(&self) -> bool;

    /// The UI this should show when expanded.
    fn expanded_ui(&self, ui: &mut egui::Ui);
}

macro_rules! impl_propertytree_integer {
    ($($typename:ty),+) => {
        $(
        impl PropertyTree for $typename {
            fn type_name() -> Cow<'static, str> {
                Cow::Borrowed(&stringify!($typename))
            }

            fn accessory_text(&self) -> Cow<'static, str> {
                Cow::Owned(format!("{}", self))
            }

            fn is_expandable(&self) -> bool {
                false
            }

            fn expanded_ui(&self, ui: &mut egui::Ui){
                ui.label(format!("{}", self));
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
        impl PropertyTree for $typename {
            fn type_name() -> Cow<'static, str> {
                Cow::Borrowed(&stringify!($typename))
            }

            fn accessory_text(&self) -> Cow<'static, str> {
                Cow::Owned(format!("{}", self))
            }

            fn is_expandable(&self) -> bool {
                false
            }

            fn expanded_ui(&self, ui: &mut egui::Ui){
                ui.label(format!("{}", self));
            }
        }
        )+
    }
}

impl_propertytree_float!(f32, f64);

impl<T: PropertyTree> PropertyTree for [T] {
    fn type_name() -> Cow<'static, str> {
        Cow::Owned(format!("[{}]", T::type_name()))
    }

    fn accessory_text(&self) -> Cow<'static, str> {
        Cow::Owned(format!("[{}] {{{}}}", T::type_name(), self.len()))
    }

    fn is_expandable(&self) -> bool {
        true
    }

    fn expanded_ui(&self, ui: &mut egui::Ui) {
        for (index, value) in self.iter().enumerate() {
            ui.horizontal(|ui| {
                ui.label(format!("[{}]", index));
                // todo: rollout logic
                value.expanded_ui(ui);
            });
        }
    }
}

impl<T: PropertyTree, const N: usize> PropertyTree for [T; N] {
    fn type_name() -> Cow<'static, str> {
        Cow::Owned(format!("[{}; {}]", T::type_name(), N))
    }

    fn accessory_text(&self) -> Cow<'static, str> {
        Cow::Owned(format!("[{}; {}]", T::type_name(), N))
    }

    fn is_expandable(&self) -> bool {
        true
    }

    fn expanded_ui(&self, ui: &mut egui::Ui) {
        for (index, value) in self.iter().enumerate() {
            ui.horizontal(|ui| {
                ui.label(format!("[{}]", index));
                // todo: rollout logic
                value.expanded_ui(ui);
            });
        }
    }
}

impl<T: PropertyTree> PropertyTree for &[T] {
    fn type_name() -> Cow<'static, str> {
        Cow::Owned(format!("&[{}]", T::type_name()))
    }

    fn accessory_text(&self) -> Cow<'static, str> {
        Cow::Owned(format!("&[{}] {{{}}}", T::type_name(), self.len()))
    }

    fn is_expandable(&self) -> bool {
        true
    }

    fn expanded_ui(&self, ui: &mut egui::Ui) {
        for (index, value) in self.iter().enumerate() {
            ui.horizontal(|ui| {
                ui.label(format!("[{}]", index));
                // todo: rollout logic
                value.expanded_ui(ui);
            });
        }
    }
}

impl<T: PropertyTree> PropertyTree for Vec<T> {
    fn type_name() -> Cow<'static, str> {
        Cow::Owned(format!("Vec<{}>", T::type_name()))
    }

    fn accessory_text(&self) -> Cow<'static, str> {
        Cow::Owned(format!("Vec<{}> {{{}}}", T::type_name(), self.len()))
    }

    fn is_expandable(&self) -> bool {
        true
    }

    fn expanded_ui(&self, ui: &mut egui::Ui) {
        for (index, value) in self.iter().enumerate() {
            ui.horizontal(|ui| {
                ui.label(format!("[{}]", index));
                // todo: rollout logic
                value.expanded_ui(ui);
            });
        }
    }
}
