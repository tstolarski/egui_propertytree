
pub mod named_struct;
pub mod struct_enum;
pub mod tuple_enum;
pub mod unit_enum;
pub mod unit_struct;
pub mod unnamed_struct;


#[derive(PartialEq, Eq)]
pub enum Target {
    NamedStruct,
    UnnamedStruct,
    UnitStruct,
    StructEnum,
    TupleEnum,
    UnitEnum,
    Json,
}

pub struct TargetSelector {
    pub current_target: Target,
    pub json_text: String,
}

impl Default for TargetSelector {
    fn default() -> Self {
        Self {
            current_target: Target::NamedStruct,
            json_text: "".to_owned(),
        }
    }
}

impl TargetSelector {
    pub fn selector_ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.current_target, Target::NamedStruct, "Struct with named fields");
            ui.selectable_value(&mut self.current_target, Target::UnnamedStruct, "Struct with unnamed fields");
            ui.selectable_value(&mut self.current_target, Target::UnitStruct, "Unit struct");
            ui.selectable_value(&mut self.current_target, Target::StructEnum, "Enum with struct variants");
            ui.selectable_value(&mut self.current_target, Target::TupleEnum, "Enum with tuple variants");
            ui.selectable_value(&mut self.current_target, Target::UnitEnum, "Enum with unit variants");
            ui.selectable_value(&mut self.current_target, Target::Json, "JSON");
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