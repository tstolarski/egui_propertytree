//! Example of how multiple complex nested structs and enums can be all covered by PropertyTree.
//! This code is actually used directly as part of this demo app!
//! 
//! You may wish to look at some of the other demos in isolation first if this isn't clear.
//! 
//! This example can't be edited within the demo application, it is for illustrative purposes only!
//! You can select the "JSON" option at the top to see how your own structures might look.

use std::borrow::Cow;

// Type definitions
#[derive(egui_propertytree::PropertyDisplay)]
pub struct Town {
    pub year_established: u16,
    pub houses: Vec<House>,
}

#[derive(egui_propertytree::PropertyDisplay)]
pub struct House {
    pub house_number: u32,
    pub street_name: Cow<'static, str>,
    pub pets: Vec<Pet>,
    
    // These fields are private!
    mailbox_keycode: [u8; 4],
}

#[derive(egui_propertytree::PropertyDisplay)]
pub enum Pet {
    Dog(Dog),
    Cat(Cat),
}

#[derive(egui_propertytree::PropertyDisplay)]
pub struct Dog {
    pub name: &'static str,
    pub tail_wagging: bool,
    pub mood: Mood,
}

#[derive(egui_propertytree::PropertyDisplay)]
pub struct Cat {
    pub name: &'static str,
    pub sleeping: bool,
    pub mood: Mood,
}

#[derive(egui_propertytree::PropertyDisplay)]
pub enum Mood {
    Happy,
    Neutral,
    Sad,
}


// Constructor for demo purposes, PropertyTree can work with any reference.
pub fn create() -> Town {
    Town {
        year_established: 1965,
        houses: vec![
            House {
                house_number: 1,
                street_name: Cow::Borrowed("123 Pleasant Ave."),
                pets: vec![
                    Pet::Cat(Cat {
                        name: "Patrick",
                        sleeping: true,
                        mood: Mood::Happy,
                    }),
                    Pet::Cat(Cat {
                        name: "Mochi",
                        sleeping: false,
                        mood: Mood::Neutral,
                    }),
                ],

                mailbox_keycode: [4, 1, 6, 8],
            },
            House {
                house_number: 4,
                street_name: Cow::Owned("15 Smith St.".to_owned()),  // Owned for demonstration purposes
                pets: vec![
                    Pet::Dog(Dog {
                        name: "Sir Pupper",
                        tail_wagging: true,
                        mood: Mood::Happy,
                    }),
                ],

                mailbox_keycode: [1, 1, 2, 3]
            }
        ]
    }
}

/// Example of how to display the property tree in your UI code
/// 
/// This function is actually used directly in this demo!
pub fn display(ui: &mut egui::Ui, example: &Town) {
    ui.add(
        egui_propertytree::PropertyTree::new(
            example
        )
    );
}

/// Example of using PropertyTreeMut to make an editable property tree.
/// Enable "Mutable" at the top to show what this looks like.
pub fn display_mut(ui: &mut egui::Ui, example: &mut Town) {
    ui.add(
        egui_propertytree::PropertyTreeMut::new(
            example
        )
    );
}
