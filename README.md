# egui_propertytree

[[crates.io]](https://crates.io/crates/egui_propertytree)
[[docs.rs]](https://docs.rs/egui_propertytree)
[[web demo]](https://tstolarski.github.io/egui_propertytree)

> [!WARNING]
> This crate is new, and the full extent of its design details have not been fully decided upon yet.
> Trait requirements, implementation details, and so on are expected to change at this stage.

This is a library that allows easy creation of egui "property tree" widgets for examining structures, similar to what you might find in Visual Studio.
This allows you to see the structure and contents of data in the same way that you might through `#[derive(Debug)]`, but as an interactive egui widget.

It provides implementations for the majority of built-in types and a derive macro to allow your own structures to easily be added.

This project is not endorsed by or directly associated with the upstream `egui` project.

# Usage

Derive `PropertyDisplay` on any types you would like to be usable within the tree:
```rs
#[derive(egui_propertytree::PropertyDisplay)]
pub struct MyStruct {
    pub my_field_a: f32,
    pub my_field_b: i32,
}
```

Then you can add the `PropertyTree` widget and pass it a reference to any type that implements `PropertyDisplay`:
```rs
ui.add(
    egui_propertytree::PropertyTree::new(
        &MyStruct {
            my_field_a: 1.0,
            my_field_b: 2,
        }
    )
);
```

# Building example app

Clone the repository, and run `cargo run --release -p propertytree_demo_app`.

To compile for web, ensure you have the `wasm32-unknown-unknown` target installed, install [Trunk](https://trunk-rs.github.io/trunk/) using `cargo install --locked trunk`, then use `trunk serve` to debug or `trunk build` to build to the `dist` folder.

# Licence
`egui_propertytree` is licensed under [MIT](./LICENSE-MIT) or [Apache-2.0](./LICENSE-APACHE).

# Compatibility table

| `egui_propertytree` | `egui` |
| --- | --- |
| 0.1 | 0.31 |
