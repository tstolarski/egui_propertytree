
pub mod named_struct;
pub mod unnamed_struct;

#[derive(PartialEq, Eq)]
pub enum Target {
    NamedStruct,
    UnnamedStruct,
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
            ui.selectable_value(&mut self.current_target, Target::NamedStruct, "Named struct");
            ui.selectable_value(&mut self.current_target, Target::UnnamedStruct, "Unnamed struct");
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
            Target::Json => {
                ui.text_edit_multiline(&mut self.json_text);
            }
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