use super::kind_enum::gen_kept_fields;
use crate::models::{FieldsType, Meta, Variant};
use proc_macro2::{Ident, TokenStream};
use quote::{format_ident, quote};

pub fn gen_main_enum_extra(meta: &Meta) -> TokenStream {
    let fn_kind = gen_fn_kind(meta);
    let main_enum_with_generics = meta.main_enum_with_generics();
    let generics = &meta.generics;

    let impl_kinded_trait = gen_impl_kinded_trait(meta);

    quote!(
        impl #generics #main_enum_with_generics {                              // impl<T> Drink<T> {
            #fn_kind                                                           //     fn kind(&self) -> DrinkKind { ... }
        }                                                                      // }

        #impl_kinded_trait                                                     // impl<T> ::kinded::Kinded for Drink<T> { .. }
    )
}

fn gen_fn_kind(meta: &Meta) -> TokenStream {
    let name = &meta.ident;
    let kind_name = meta.kind_name();
    let match_branches = meta
        .variants
        .iter()
        .map(|variant| gen_match_branch(name, &kind_name, variant));

    quote!(
        pub const fn kind(&self) -> #kind_name {                               // pub const fn kind(&self) -> DrinkKind {
            match self {                                                       //     match self {
                #(#match_branches),*                                           //         Drink::Coffee(..) => DrinkKind::Coffee,
            }                                                                  //     }
        }                                                                      // }
    )
}

fn gen_match_branch(name: &Ident, kind_name: &Ident, variant: &Variant) -> TokenStream {
    let variant_name = &variant.ident;

    if !variant.kept_fields.is_empty() {
        let members = variant.kept_fields.iter().map(|field| &field.member);
        let bindings: Vec<Ident> = (0..variant.kept_fields.len())
            .map(|i| format_ident!("kept_{i}"))
            .collect();
        let fields = gen_kept_fields(variant, bindings.iter().map(|b| quote!(*#b)));

        // Drink::Tea { caffeine: kept_0, .. } => DrinkKind::Tea { caffeine: *kept_0 }
        return quote!(
            #name::#variant_name { #(#members: #bindings,)* .. } => #kind_name::#variant_name #fields
        );
    }

    let variant_destruct = match variant.fields_type {
        FieldsType::Named => quote!({ .. }),
        FieldsType::Unnamed => quote!((..)),
        FieldsType::Unit => quote!(),
    };

    quote!(
        #name::#variant_name #variant_destruct => #kind_name::#variant_name
    )
}

fn gen_impl_kinded_trait(meta: &Meta) -> TokenStream {
    let kind_name = meta.kind_name();
    let main_enum_with_generics = meta.main_enum_with_generics();
    let generics = &meta.generics;

    quote!(
        impl #generics ::kinded::Kinded for #main_enum_with_generics {         // impl<T> ::kinded::Kinded for Drink<T> {
            type Kind = #kind_name;                                            //     type Kind = DrinkKind;
                                                                               //
            fn kind(&self) -> #kind_name {                                     //     fn kind(&self) -> DrinkKind {
                self.kind()                                                    //         self.kind()
            }                                                                  //     }
        }                                                                      // }
    )
}
