//! Example of a struct with named fields, with `PropertyDisplay` implemented using the derive macro.
//! 
//! To show the struct in a property tree, pass a reference to [`egui_propertytree::PropertyTree::new`]:
//! ```rs
//! ui.add(
//!     egui_propertytree::PropertyTree::new(
//!         &ExampleNamedStruct::default()
//!     )
//! );
//! ```
//! 
//! This example can't be edited within the demo application, it is for illustrative purposes only!
//! You can select the "JSON" option at the top to see how your own structures might look.

#[derive(egui_propertytree::PropertyDisplay)]
pub struct ExampleEguiTypes {
    pub pos2: egui::Pos2,
    pub rect: egui::Rect,
    pub align: egui::Align,
    pub align2: egui::Align2,
    pub color32: egui::Color32,

    // Example of how nested types can integrate accessory UI from their contained types
    pub option_color32: Option<egui::Color32>,
}

impl Default for ExampleEguiTypes {
    fn default() -> Self {
        Self {
            pos2: egui::pos2(1.0, 2.0),
            rect: egui::Rect::from_center_size(
                egui::pos2(5.0, 5.0),
                egui::vec2(2.5, 2.0)
            ),
            align: egui::Align::Min,
            align2: egui::Align2::RIGHT_CENTER,
            color32: egui::Color32::RED,

            option_color32: Some(egui::Color32::BLUE),
        }
    }
}


// Constructor for demo purposes, PropertyTree can work with any reference.
pub fn create() -> ExampleEguiTypes {
    ExampleEguiTypes::default()
}

/// Example of how to display the property tree in your UI code
/// 
/// This function is actually used directly in this demo!
pub fn display(ui: &mut egui::Ui, example: &ExampleEguiTypes) {
    ui.add(
        egui_propertytree::PropertyTree::new(
            example
        )
    );
}

/// Example of using PropertyTreeMut to make an editable property tree.
/// Enable "Mutable" at the top to show what this looks like.
pub fn display_mut(ui: &mut egui::Ui, example: &mut ExampleEguiTypes) {
    ui.add(
        egui_propertytree::PropertyTreeMut::new(
            example
        )
    );
}
