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
