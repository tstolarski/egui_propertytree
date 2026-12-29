
pub mod named_struct;
pub mod struct_enum;
pub mod tuple_enum;
pub mod unit_enum;
pub mod unit_struct;
pub mod unnamed_struct;


#[derive(PartialEq, Eq)]
#[derive(Clone, Copy)]
pub enum Target {
    NamedStruct,
    UnnamedStruct,
    UnitStruct,
    StructEnum,
    TupleEnum,
    UnitEnum,
    Json,
}

impl Target {
    pub fn all() -> &'static [Target] {
        &[
            Self::NamedStruct,
            Self::UnnamedStruct,
            Self::UnitStruct,
            Self::StructEnum,
            Self::TupleEnum,
            Self::UnitEnum,
            Self::Json,
        ]
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::NamedStruct => "Struct with named fields",
            Self::UnnamedStruct => "Struct with unnamed fields",
            Self::UnitStruct => "Unit struct",
            Self::StructEnum => "Enum with struct variants",
            Self::TupleEnum => "Enum with tuple variants",
            Self::UnitEnum => "Enum with unit variants",
            Self::Json => "JSON (editable)",
        }
    }

    pub fn editable(&self) -> bool {
        match self {
            Self::Json => true,
            _ => false,
        }
    }
}

pub struct TargetSelector {
    pub current_target: Target,
    pub json_text: String,
}

impl Default for TargetSelector {
    fn default() -> Self {
        Self {
            current_target: Target::NamedStruct,
            json_text: include_str!("./serde_json.jsonc").to_owned(),
        }
    }
}

impl TargetSelector {
    pub fn selector_ui(&mut self, ui: &mut egui::Ui) {
        egui::ComboBox::from_label("Demo")
            .selected_text(self.current_target.label())
            .show_ui(ui, |ui| {
                for value in Target::all() {
                    ui.selectable_value(&mut self.current_target, *value, value.label());
                }
            });
    }

    pub fn text_ui(&mut self, ui: &mut egui::Ui) {
        match self.current_target {
            Target::NamedStruct => {
                let mut string = include_str!("./named_struct.rs");
                ui.text_edit_multiline(&mut string);
            },
            Target::UnnamedStruct => {
                let mut string = include_str!("./unnamed_struct.rs");
                ui.text_edit_multiline(&mut string);
            },
            Target::UnitStruct => {
                let mut string = include_str!("./unit_struct.rs");
                ui.text_edit_multiline(&mut string);
            },
            Target::StructEnum => {
                let mut string = include_str!("./struct_enum.rs");
                ui.text_edit_multiline(&mut string);
            },
            Target::TupleEnum => {
                let mut string = include_str!("./tuple_enum.rs");
                ui.text_edit_multiline(&mut string);
            },
            Target::UnitEnum => {
                let mut string = include_str!("./unit_enum.rs");
                ui.text_edit_multiline(&mut string);
            },
            Target::Json => {
                ui.text_edit_multiline(&mut self.json_text);
            },
        }
    }

    pub fn display_ui(&mut self, ui: &mut egui::Ui) {
        match self.current_target {
            Target::NamedStruct => {
                ui.add(
                    egui_propertytree::PropertyTree::new(
                        &named_struct::ExampleNamedStruct::default()
                    )
                );
            },
            Target::UnnamedStruct => {
                ui.add(
                    egui_propertytree::PropertyTree::new(
                        &unnamed_struct::ExampleUnnamedStruct::default()
                    )
                );
            },
            Target::UnitStruct => {
                ui.add(
                    egui_propertytree::PropertyTree::new(
                        &unit_struct::ExampleUnitStruct::default()
                    )
                );
            },
            Target::StructEnum => {
                ui.add(
                    egui_propertytree::PropertyTree::new(
                        &struct_enum::ExampleStructEnum::default()
                    )
                );
            },
            Target::TupleEnum => {
                ui.add(
                    egui_propertytree::PropertyTree::new(
                        &tuple_enum::ExampleTupleEnum::default()
                    )
                );
            },
            Target::UnitEnum => {
                ui.add(
                    egui_propertytree::PropertyTree::new(
                        &unit_enum::ExampleUnitEnum::default()
                    )
                );
            },
            Target::Json => {
                match serde_json::from_reader::<_, serde_json::Value>(json_comments::StripComments::new(self.json_text.as_bytes())) {
                    Ok(value) => {
                        ui.add(
                            egui_propertytree::PropertyTree::new(
                                &value
                            )
                        );
                    },
                    Err(error) => {
                        ui.label(format!("Error during deserialization: {error}"));
                    },
                }
            },
        }
    }
}