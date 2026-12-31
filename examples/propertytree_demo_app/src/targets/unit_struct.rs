//! Example of a unit struct, with `PropertyDisplay` implemented using the derive macro.
//! It's probably quite unlikely you'd want a property tree for this, but the derive macro supports it.
//! 
//! To show the struct in a property tree, pass a reference to [`egui_propertytree::PropertyTree::new`]:
//! ```rs
//! ui.add(
//!     egui_propertytree::PropertyTree::new(
//!         &ExampleUnitStruct::default()
//!     )
//! );
//! ```
//! 
//! This example can't be edited within the demo application, it is for illustrative purposes only!
//! You can select the "JSON" option at the top to see how your own structures might look.

#[derive(Default)]
#[derive(egui_propertytree::PropertyDisplay)]
pub struct ExampleUnitStruct;


// Constructor for demo purposes, PropertyTree can work with any reference.
pub fn create() -> ExampleUnitStruct {
    ExampleUnitStruct  // Since this is a unit struct there's only one of them
}

/// Example of how to display the property tree in your UI code
/// 
/// This function is actually used directly in this demo!
pub fn display(ui: &mut egui::Ui, example: &ExampleUnitStruct) {
    ui.add(
        egui_propertytree::PropertyTree::new(
            example
        )
    );
}

/// Example of using PropertyTreeMut to make an editable property tree.
/// Enable "Mutable" at the top to show what this looks like.
pub fn display_mut(ui: &mut egui::Ui, example: &mut ExampleUnitStruct) {
    ui.add(
        egui_propertytree::PropertyTreeMut::new(
            example
        )
    );
}
