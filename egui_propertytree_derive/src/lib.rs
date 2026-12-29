
extern crate proc_macro;

use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::{Data, DeriveInput, Fields, GenericParam, Ident, Index, parse_macro_input, parse_quote, spanned::Spanned};

#[proc_macro_derive(PropertyDisplay)]
pub fn derive_property_tree(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(input as DeriveInput);

    let name_ident = input.ident;
    let name_string = name_ident.to_string();
    let mut generics = input.generics;

    for parameter in &mut generics.params {
        if let GenericParam::Type(type_parameter) = parameter {
            type_parameter.bounds.push(parse_quote!(::egui_propertytree::PropertyDisplay));
        }
    }

    let (impl_stmt, generics, where_stmt) = generics.split_for_impl();

    let is_expandable = match &input.data {
        Data::Struct(data) => {
            !matches!(&data.fields, Fields::Unit)
        },
        Data::Enum(data) => {
            data.variants.iter().any(|variant| {
                !matches!(&variant.fields, Fields::Unit)
            })
        },
        _ => false,
    };

    let accessory = accessory_text_code(&name_string, &input.data);

    let expanded = struct_field_code(&name_string, &input.data, false);
    let expanded_mut = struct_field_code(&name_string, &input.data, true);

    let implementation = quote! {
        impl #impl_stmt ::egui_propertytree::PropertyDisplay for #name_ident #generics #where_stmt {
            fn type_name() -> ::std::borrow::Cow<'static, str> {
                ::std::borrow::Cow::Borrowed(#name_string)
            }

            fn accessory_text(&self) -> ::std::borrow::Cow<'static, str> {
                #accessory
            }

            fn is_expandable(&self) -> bool {
                #is_expandable
            }

            fn expanded_ui(&self, __propertytree_derive_field_context: &::egui_propertytree::field::FieldContext, __propertytree_derive_egui_ui: &mut ::egui::Ui) -> ::egui::Response {
                __propertytree_derive_egui_ui.vertical(|__propertytree_derive_egui_ui| {
                    #expanded
                }).response
            }

            fn expanded_ui_mut(&mut self, __propertytree_derive_field_context: &::egui_propertytree::field::FieldContext, __propertytree_derive_egui_ui: &mut ::egui::Ui) -> ::egui::Response {
                __propertytree_derive_egui_ui.vertical(|__propertytree_derive_egui_ui| {
                    #expanded_mut
                }).response
            }
        }
    };

    proc_macro::TokenStream::from(implementation)
}

fn accessory_text_code(name: &str, data: &Data) -> TokenStream {
    match data {
        Data::Enum(data) => {
            let branches: TokenStream = data.variants.iter().map(|variant| {
                let variant_ident = &variant.ident;
                
                let variant_subname = format!("{}::{}", name, variant_ident);

                match &variant.fields {
                    Fields::Named(_fields) => {
                        quote! {
                            Self::#variant_ident { .. } => {
                                ::std::borrow::Cow::Borrowed(#variant_subname)
                            }
                        }
                    },
                    Fields::Unnamed(_fields) => {
                        quote! {
                            Self::#variant_ident(..) => {
                                ::std::borrow::Cow::Borrowed(#variant_subname)
                            }
                        }
                    },
                    Fields::Unit => {
                        quote! {
                            Self::#variant_ident => {
                                ::std::borrow::Cow::Borrowed(#variant_subname)
                            }
                        }
                    },
                }
                
            }).collect();

            quote! {
                match self {
                    #branches
                }
            }
        },
        _ => quote! {
            ::std::borrow::Cow::Borrowed(#name)
        },
    }
}

fn struct_field_code(name: &str, data: &Data, mutable: bool) -> TokenStream {
    match data {
        Data::Struct(data) => {
            match &data.fields {
                Fields::Named(fields) => {
                    fields.named.iter().map(|field| {
                        let name_ident = &field.ident;
                        let name_string = name_ident.as_ref().map(|ident| ident.to_string()).unwrap_or_else(|| "<unnamed>".to_string());
                        
                        if mutable {
                            let field = quote_spanned!(field.span() => &mut self.#name_ident);
                            quote! {
                                ::egui_propertytree::PropertyDisplay::field_ui_mut(
                                    #field,
                                    &::egui_propertytree::field::FieldContext {
                                        name: ::std::borrow::Cow::Borrowed(#name_string),
                                        kind: ::egui_propertytree::field::FieldKind::PublicGeneral,
                                        depth: __propertytree_derive_field_context.depth.saturating_add(1),
                                        settings: __propertytree_derive_field_context.settings.clone(),
                                    },
                                    __propertytree_derive_egui_ui
                                );
                            }
                        } else {
                            let field = quote_spanned!(field.span() => &self.#name_ident);
                            quote!{
                                ::egui_propertytree::PropertyDisplay::field_ui(
                                    #field,
                                    &::egui_propertytree::field::FieldContext {
                                        name: ::std::borrow::Cow::Borrowed(#name_string),
                                        kind: ::egui_propertytree::field::FieldKind::PublicGeneral,
                                        depth: __propertytree_derive_field_context.depth.saturating_add(1),
                                        settings: __propertytree_derive_field_context.settings.clone(),
                                    },
                                    __propertytree_derive_egui_ui
                                );
                            }
                        }
                        
                    }).collect()
                },
                Fields::Unnamed(fields) => {
                    // If the tuple struct has only a single item, it's most likely a wrapper struct, so just show its content directly.
                    if fields.unnamed.len() == 1 {
                        let field = fields.unnamed.get(0).unwrap();

                        if mutable {
                            let field = quote_spanned!(field.span() => &mut self.0);
                            quote! {
                                ::egui_propertytree::PropertyDisplay::expanded_ui_mut(
                                    #field,
                                    __propertytree_derive_field_context,
                                    __propertytree_derive_egui_ui
                                );
                            }
                        } else {
                            let field = quote_spanned!(field.span() => &self.0);
                            quote!{
                                ::egui_propertytree::PropertyDisplay::expanded_ui(
                                    #field,
                                    __propertytree_derive_field_context,
                                    __propertytree_derive_egui_ui
                                );
                            }
                        }
                    } else {
                        fields.unnamed.iter().enumerate().map(|(index, field)| {
                            let name_string  = format!("{}", index);
                            let index = Index::from(index);
    
                            if mutable {
                                let field = quote_spanned!(field.span() => &mut self.#index);
                                quote! {
                                    ::egui_propertytree::PropertyDisplay::field_ui_mut(
                                        #field,
                                        &::egui_propertytree::field::FieldContext {
                                            name: ::std::borrow::Cow::Borrowed(#name_string),
                                            kind: ::egui_propertytree::field::FieldKind::PublicGeneral,
                                            depth: __propertytree_derive_field_context.depth.saturating_add(1),
                                            settings: __propertytree_derive_field_context.settings.clone(),
                                        },
                                        __propertytree_derive_egui_ui
                                    );
                                }
                            } else {
                                let field = quote_spanned!(field.span() => &self.#index);
                                quote!{
                                    ::egui_propertytree::PropertyDisplay::field_ui(
                                        #field,
                                        &::egui_propertytree::field::FieldContext {
                                            name: ::std::borrow::Cow::Borrowed(#name_string),
                                            kind: ::egui_propertytree::field::FieldKind::PublicGeneral,
                                            depth: __propertytree_derive_field_context.depth.saturating_add(1),
                                            settings: __propertytree_derive_field_context.settings.clone(),
                                        },
                                        __propertytree_derive_egui_ui
                                    );
                                }
                            }
                            
                        }).collect()
                    }

                },
                Fields::Unit => {
                    quote! {
                        __propertytree_derive_egui_ui.label(#name);
                    }
                },
            }
        },
        Data::Enum(data) => {
            let branches: TokenStream = data.variants.iter().map(|variant| {
                let variant_ident = &variant.ident;
                let variant_string = variant_ident.to_string();

                match &variant.fields {
                    Fields::Named(fields) => {
                        let field_names: Vec<Ident> = fields.named.iter().filter_map(|field| {
                            field.ident.clone()
                        }).collect();

                        let content: TokenStream = field_names.iter().map(|field| {
                            let name_string = field.to_string();

                            if mutable {
                                quote! {
                                    ::egui_propertytree::PropertyDisplay::field_ui_mut(
                                        #field,
                                        &::egui_propertytree::field::FieldContext {
                                            name: ::std::borrow::Cow::Borrowed(#name_string),
                                            kind: ::egui_propertytree::field::FieldKind::PublicGeneral,
                                            depth: __propertytree_derive_field_context.depth.saturating_add(1),
                                            settings: __propertytree_derive_field_context.settings.clone(),
                                        },
                                        __propertytree_derive_egui_ui
                                    );
                                }
                            } else {
                                quote!{
                                    ::egui_propertytree::PropertyDisplay::field_ui(
                                        #field,
                                        &::egui_propertytree::field::FieldContext {
                                            name: ::std::borrow::Cow::Borrowed(#name_string),
                                            kind: ::egui_propertytree::field::FieldKind::PublicGeneral,
                                            depth: __propertytree_derive_field_context.depth.saturating_add(1),
                                            settings: __propertytree_derive_field_context.settings.clone(),
                                        },
                                        __propertytree_derive_egui_ui
                                    );
                                }
                            }
                        }).collect();

                        quote! {
                            Self::#variant_ident { #(#field_names, )* } => {
                                #content
                            }
                        }
                    },
                    Fields::Unnamed(fields) => {
                        let field_names: Vec<Ident> = fields.unnamed.iter().enumerate().map(|(index, field)| {
                            let field_ident = Ident::new(
                                &format!("__variant_field_{index}"),
                                field.span(),
                            );

                            field_ident
                        }).collect();

                        // If the tuple enum has only one field, just include its content directly.
                        let content: TokenStream = if field_names.len() == 1 {
                            let field = field_names.get(0).unwrap();

                            if mutable {
                                quote! {
                                    ::egui_propertytree::PropertyDisplay::expanded_ui_mut(
                                        #field,
                                        __propertytree_derive_field_context,
                                        __propertytree_derive_egui_ui
                                    );
                                }
                            } else {
                                quote! {
                                    ::egui_propertytree::PropertyDisplay::expanded_ui(
                                        #field,
                                        __propertytree_derive_field_context,
                                        __propertytree_derive_egui_ui
                                    );
                                }
                            }
                        } else {
                            field_names.iter().enumerate().map(|(index, field)| {
                                let name_string = format!("{}", index);

                                if mutable {
                                    quote! {
                                        ::egui_propertytree::PropertyDisplay::field_ui_mut(
                                            #field,
                                            &::egui_propertytree::field::FieldContext {
                                                name: ::std::borrow::Cow::Borrowed(#name_string),
                                                kind: ::egui_propertytree::field::FieldKind::PublicGeneral,
                                                depth: __propertytree_derive_field_context.depth.saturating_add(1),
                                                settings: __propertytree_derive_field_context.settings.clone(),
                                            },
                                            __propertytree_derive_egui_ui
                                        );
                                    }
                                } else {
                                    quote!{
                                        ::egui_propertytree::PropertyDisplay::field_ui(
                                            #field,
                                            &::egui_propertytree::field::FieldContext {
                                                name: ::std::borrow::Cow::Borrowed(#name_string),
                                                kind: ::egui_propertytree::field::FieldKind::PublicGeneral,
                                                depth: __propertytree_derive_field_context.depth.saturating_add(1),
                                                settings: __propertytree_derive_field_context.settings.clone(),
                                            },
                                            __propertytree_derive_egui_ui
                                        );
                                    }
                                }
                            }).collect()
                        };

                        quote! {
                            Self::#variant_ident(#(#field_names, )*) => {
                                #content
                            }
                        }
                    },
                    Fields::Unit => {
                        quote! {
                            Self::#variant_ident => {
                                __propertytree_derive_egui_ui.label(#variant_string);
                            }
                        }
                    },
                }
                
            }).collect();

            quote! {
                match self {
                    #branches
                }
            }
        },
        Data::Union(_data) => unimplemented!(),
    }
}
