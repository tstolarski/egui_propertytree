
extern crate proc_macro;

use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::{DeriveInput, GenericParam, parse_macro_input, parse_quote};

#[proc_macro_derive(PropertyTree)]
pub fn derive_property_tree(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(input as DeriveInput);

    let name = input.ident;
    let mut generics = input.generics;

    for parameter in &mut generics.params {
        if let GenericParam::Type(type_parameter) = parameter {
            type_parameter.bounds.push(parse_quote!(::egui_propertytree::PropertyTree));
        }
    }

    let (impl_stmt, generics, where_stmt) = generics.split_for_impl();

    let implementation = quote! {
        impl #impl_stmt ::egui_propertytree::PropertyTree for #name #generics #where_stmt {

        }
    };

    proc_macro::TokenStream::from(implementation)
}
