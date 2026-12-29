//! Example of a struct with unnamed fields, with `PropertyDisplay` implemented using the derive macro.
//!
//! The code to show this in a UI would be:
//! ```rs
//! ui.add(
//!     egui_propertytree::PropertyTree::new(
//!         &ExampleUnnamedStruct::default()
//!     )
//! );
//! ```
//!  
//! This example can't be edited within the demo application, it is for illustrative purposes only!
//! You can select the "JSON" option at the top to see how your own structures might look.

#[derive(egui_propertytree::PropertyDisplay)]
pub struct ExampleUnnamedStruct (
    pub f32,
    u32
);

impl Default for ExampleUnnamedStruct {
    fn default() -> Self {
        Self (
            3.0, u32::MAX
        )
    }
}
