use crate::models::{DisplayCase, FieldsType, Meta, Trait, Variant};
use proc_macro2::{Ident, TokenStream};
use quote::{ToTokens, quote};

pub fn gen_kind_enum(meta: &Meta) -> TokenStream {
    let kind_enum_definition = gen_definition(meta);
    let impl_kind_trait = gen_impl_kind_trait(meta);

    // Conditionally generate trait implementations based on skip_derive
    let impl_from_traits = if meta.kinded_attrs.should_skip(Trait::From) {
        quote!()
    } else {
        gen_impl_from_traits(meta)
    };

    let impl_display_trait = if meta.kinded_attrs.should_skip(Trait::Display) {
        quote!()
    } else {
        gen_impl_display_trait(meta)
    };

    let impl_from_str_trait = if meta.kinded_attrs.should_skip(Trait::FromStr) {
        quote!()
    } else {
        gen_impl_from_str_trait(meta)
    };

    quote!(
        #kind_enum_definition
        #impl_from_traits
        #impl_display_trait
        #impl_from_str_trait
        #impl_kind_trait
    )
}

fn gen_definition(meta: &Meta) -> TokenStream {
    let vis = &meta.vis;
    let kind_name = meta.kind_name();
    let traits = meta.derive_traits();
    let enum_attrs = meta.meta_attrs();
    let listed_kinds = meta
        .variants
        .iter()
        .filter_map(|variant| default_kind_value(&kind_name, variant));

    let variants_with_attrs: Vec<TokenStream> =
        meta.variants.iter().map(gen_variant_definition).collect();

    let maybe_case = meta.kinded_attrs.display;
    let as_str_match_branches = meta.variants.iter().map(|variant| {
        let variant_name = &variant.ident;
        let display_name = variant_display_name(variant, maybe_case);
        quote!(#kind_name::#variant_name { .. } => #display_name)
    });

    quote!(
        #[derive(#(#traits),*)]                                                // #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        #(#[#enum_attrs])*                                                     // #[serde(rename_all = "camelCase")]
        #vis enum #kind_name {                                                 // pub enum DrinkKind {
            #(#variants_with_attrs),*                                          //     #[default] Mate, Coffee, Tea
        }                                                                      // }

        impl #kind_name {                                                      // impl DrinkKind {
            pub fn all() -> &'static [#kind_name] {                            //     pub fn all() -> &'static [DrinkKind] {
                const { &[                                                     //         const { &[
                    #(#listed_kinds),*                                         //             DrinkKind::Mate, DrinkKind::Coffee, DrinkKind::Tea
                ] }                                                            //         ] }
            }                                                                  //     }

            /// Return the variant name as a static string.
            /// Respects the `display` and `rename` attributes,
            /// so the value always matches the `Display` output.
            pub const fn as_str(&self) -> &'static str {                       //     pub const fn as_str(&self) -> &'static str {
                match self {                                                   //         match self {
                    #(#as_str_match_branches),*                                //             DrinkKind::Mate { .. } => "Mate",
                }                                                              //         }
            }                                                                  //     }
        }                                                                      // }
    )
}

/// Get the display name for a variant: the custom rename if specified,
/// otherwise the variant name with the enum-level case conversion applied.
fn variant_display_name(variant: &Variant, maybe_case: Option<DisplayCase>) -> String {
    if let Some(ref rename) = variant.rename {
        rename.clone()
    } else {
        apply_maybe_case(variant.ident.to_string(), maybe_case)
    }
}

/// Generate a single variant definition with its attributes
fn gen_variant_definition(variant: &Variant) -> TokenStream {
    let variant_name = &variant.ident;
    let variant_attrs = &variant.attrs;
    let types = variant.kept_fields.iter().map(|field| &field.ty);
    let fields = gen_kept_fields(variant, types);

    quote!(
        #(#[#variant_attrs])*
        #variant_name #fields
    )
}

/// Generate the kept fields of a variant with the given types or values: `{ caffeine: bool }`, `(true)`.
pub fn gen_kept_fields(
    variant: &Variant,
    contents: impl Iterator<Item = impl ToTokens>,
) -> TokenStream {
    if variant.kept_fields.is_empty() {
        return quote!();
    }

    match variant.fields_type {
        FieldsType::Named => {
            let names = variant.kept_fields.iter().map(|field| &field.member);
            quote!({ #(#names: #contents),* })
        }
        FieldsType::Unnamed | FieldsType::Unit => quote!((#(#contents),*)),
    }
}

/// Generate a kind with the default values of its kept fields, or `None` if they have no defaults.
fn default_kind_value(kind_name: &Ident, variant: &Variant) -> Option<TokenStream> {
    let variant_name = &variant.ident;
    let defaults: Option<Vec<_>> = variant
        .kept_fields
        .iter()
        .map(|field| field.default.as_ref())
        .collect();
    let fields = gen_kept_fields(variant, defaults?.into_iter());

    Some(quote!(#kind_name::#variant_name #fields))
}

fn gen_impl_from_traits(meta: &Meta) -> TokenStream {
    let kind_name = meta.kind_name();
    let generics = &meta.generics;
    let main_enum_with_generics = meta.main_enum_with_generics();

    quote!(
        impl #generics From<#main_enum_with_generics> for #kind_name {         // impl<T> From<Drink<T>> for DrinkKind {
            fn from(value: #main_enum_with_generics) -> #kind_name {           //     fn from(value: Drink<T>) -> DrinkKind {
                value.kind()                                                   //         value.kind()
            }                                                                  //     }
        }                                                                      // }

        impl #generics From<&#main_enum_with_generics> for #kind_name {        // impl<T> From<Drink<T>> for DrinkKind {
            fn from(value: &#main_enum_with_generics) -> #kind_name {          //     fn from(value: &Drink<T>) -> DrinkKind {
                value.kind()                                                   //         value.kind()
            }                                                                  //     }
        }                                                                      // }
    )
}

fn gen_impl_display_trait(meta: &Meta) -> TokenStream {
    let kind_name = meta.kind_name();

    quote!(
        impl core::fmt::Display for #kind_name {                                    // impl core::fmt::Display for DrinkKind {
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {  //     fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                f.write_str(self.as_str())                                          //         f.write_str(self.as_str())
            }                                                                       //     }
        }                                                                           // }
    )
}

fn apply_maybe_case(original: String, maybe_display_case: Option<DisplayCase>) -> String {
    if let Some(display_case) = maybe_display_case {
        display_case.apply(&original)
    } else {
        original
    }
}

fn gen_impl_from_str_trait(meta: &Meta) -> TokenStream {
    let kind_name = meta.kind_name();

    // A variant that cannot be made from its name still takes its names, so that they don't go to a similar one.
    let parsed = |variant: &Variant| match default_kind_value(&kind_name, variant) {
        Some(kind) => quote!(Ok(#kind)),
        None => {
            quote!(Err(::kinded::ParseKindError::from_type_and_string::<#kind_name>(s.to_owned())))
        }
    };

    // First priority: match custom renames (if any variant has a rename)
    let rename_match_branches: Vec<_> = meta
        .variants
        .iter()
        .filter_map(|variant| {
            variant.rename.as_ref().map(|rename| {
                let parsed = parsed(variant);
                quote!(#rename => return #parsed,)
            })
        })
        .collect();

    let original_match_branches = meta.variants.iter().map(|variant| {
        let parsed = parsed(variant);
        let name_str = variant.ident.to_string();
        quote!(#name_str => return #parsed,)
    });

    let alt_match_branches = meta.variants.iter().map(|variant| {
        let parsed = parsed(variant);
        let name_str = variant.ident.to_string();
        let alternatives = DisplayCase::all().map(|case| case.apply(&name_str));
        quote!(#(#alternatives)|* => return #parsed,)
    });

    // Only generate the rename match block if there are any renames
    let rename_match_block = if rename_match_branches.is_empty() {
        quote!()
    } else {
        quote!(
            // First try to match custom renames
            match s {
                #(#rename_match_branches)*
                _ => ()
            }
        )
    };

    quote!(
        impl ::core::str::FromStr for #kind_name {
            type Err = ::kinded::ParseKindError;

            fn from_str(s: &str) -> ::core::result::Result<Self, Self::Err> {
                #rename_match_block

                // Try to match the variants as they are (original names)
                match s {                                                      // match s {
                    #(#original_match_branches)*                               //     "HotMate" => Mate::HotMate,
                    _ => ()                                                    //      _ => (),
                }                                                              //

                // Now try to match all possible alternative spelling of
                // the variants
                match s {                                                      // match s {
                    #(#alt_match_branches)*                                    //     "hot_mate" | "HOT_MATE" | "hotMate" | .. => Mate::HotMate
                    _ => ()                                                    //      _ => ()
                }                                                              // }

                // If still no success, then return an error
                extern crate alloc;
                use alloc::borrow::ToOwned;
                let error = ::kinded::ParseKindError::from_type_and_string::<#kind_name>(s.to_owned());
                Err(error)
            }
        }
    )
}

fn gen_impl_kind_trait(meta: &Meta) -> TokenStream {
    let kind_name = meta.kind_name();

    quote!(
        impl ::kinded::Kind for #kind_name {
            fn all() -> &'static [#kind_name] {
                Self::all()
            }
        }
    )
}
