# egui_propertytree

This is a library that allows easy creation of egui "property tree" widgets for examining structures, similar to what you might find in Visual Studio.
This allows you to see the structure and contents of data in the same way that you might through `#[derive(Debug)]`, but as an interactive egui widget.

It provides implementations for the majority of built-in types and a derive macro to allow your own structures to easily be added.

This project is not endorsed by or directly associated with the upstream `egui` project.

# Compatibility table

| `egui_propertytree` | `egui` |
| --- | --- |
| 0.1 | 0.32 |
