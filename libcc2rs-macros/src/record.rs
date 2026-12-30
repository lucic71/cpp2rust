// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::{Data, DeriveInput, Expr, Field, Fields, Generics, Ident, Type, parse_macro_input};

// The byte offset of `field` of struct `name`, given by its offset attribute.
pub fn offset(name: &Ident, field: &Field) -> Expr {
    let ident = field.ident.as_ref().unwrap();
    field
        .attrs
        .iter()
        .find(|attr| attr.path().is_ident("offset"))
        .unwrap_or_else(|| panic!("field `{name}::{ident}` has no #[offset(...)]"))
        .parse_args()
        .unwrap()
}

// `generics` with `bound` on each of its type parameters.
pub fn bounded(generics: &Generics, bound: proc_macro2::TokenStream) -> Generics {
    let mut generics = generics.clone();
    for param in generics.type_params_mut() {
        param.bounds.push(syn::parse_quote!(#bound));
    }
    generics
}

// Whether the type of `field` is a type parameter of `generics`.
fn is_type_param(generics: &Generics, field: &Field) -> bool {
    let Type::Path(path) = &field.ty else {
        return false;
    };
    path.qself.is_none()
        && generics
            .type_params()
            .any(|param| path.path.is_ident(&param.ident))
}

pub fn expand(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let vis = &input.vis;
    let Data::Struct(data) = &input.data else {
        panic!("derive(Record) is only supported on structs, `{name}` is not one");
    };
    let fields: Vec<_> = match &data.fields {
        Fields::Named(fields) => fields
            .named
            .iter()
            .map(|field| (field.ident.clone().unwrap(), offset(name, field)))
            .collect(),
        _ => Vec::new(),
    };
    // A field whose type is a type parameter is looked into through its
    // ByteRepr, as what it is is only known where the struct is used.
    let generic: Vec<Ident> = match &data.fields {
        Fields::Named(fields) => fields
            .named
            .iter()
            .filter(|field| is_type_param(&input.generics, field))
            .map(|field| field.ident.clone().unwrap())
            .collect(),
        _ => Vec::new(),
    };
    let offsets = format_ident!("__{}_offsets", name);
    let idents: Vec<_> = fields.iter().map(|(ident, _)| ident.clone()).collect();
    let values: Vec<_> = fields.iter().map(|(_, offset)| offset.clone()).collect();
    let generics = bounded(&input.generics, quote!(::libcc2rs::ByteRepr));
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();

    // The field that contains a byte is one that starts before it, usually
    // the last one, as fields are usually declared in the order of their
    // offsets.
    let locate = search_fields(&fields, &|ident| {
        let found = if generic.contains(ident) {
            quote! { ::libcc2rs::ByteRepr::object_at(
                &self.#ident, offset - Self::OFFSETS.#ident, ty) }
        } else {
            quote! { ::libcc2rs::__locate_field!(
                &self.#ident, offset - Self::OFFSETS.#ident, ty) }
        };
        quote! {
            if offset >= Self::OFFSETS.#ident {
                if let ::core::option::Option::Some(field) = #found {
                    return ::core::option::Option::Some(field);
                }
            }
        }
    });
    let locate_mut = search_fields(&fields, &|ident| {
        let found = if generic.contains(ident) {
            quote! { ::libcc2rs::ByteRepr::object_at_mut(
                &mut self.#ident, offset - Self::OFFSETS.#ident, ty) }
        } else {
            quote! { ::libcc2rs::__locate_field_mut!(
                &mut self.#ident, offset - Self::OFFSETS.#ident, ty) }
        };
        quote! {
            if offset >= Self::OFFSETS.#ident {
                if let ::core::option::Option::Some(field) = #found {
                    return ::core::option::Option::Some(field);
                }
            }
        }
    });
    let len_at = search_fields(&fields, &|ident| {
        let found = if generic.contains(ident) {
            quote! { ::libcc2rs::ByteRepr::len_at_offset(
                &self.#ident, offset - Self::OFFSETS.#ident) }
        } else {
            quote! { ::libcc2rs::__len_field!(
                &self.#ident, offset - Self::OFFSETS.#ident) }
        };
        quote! {
            if offset >= Self::OFFSETS.#ident {
                if let ::core::option::Option::Some(len) = #found {
                    return ::core::option::Option::Some(len);
                }
            }
        }
    });

    quote! {
        #[doc(hidden)]
        #[allow(non_camel_case_types)]
        #vis struct #offsets {
            #(pub #idents: usize,)*
        }

        impl #impl_generics ::libcc2rs::Record for #name #ty_generics #where_clause {
            type Offsets = #offsets;
            const OFFSETS: #offsets = #offsets { #(#idents: #values,)* };

            #[allow(unused_comparisons)]
            #[inline(always)]
            fn locate(
                &self,
                offset: usize,
                ty: ::std::any::TypeId,
            ) -> ::core::option::Option<&dyn ::std::any::Any> {
                if offset == 0 && ty == ::std::any::TypeId::of::<Self>() {
                    return ::core::option::Option::Some(self);
                }
                #locate
                ::core::option::Option::None
            }

            #[allow(unused_comparisons)]
            #[inline(always)]
            fn locate_mut(
                &mut self,
                offset: usize,
                ty: ::std::any::TypeId,
            ) -> ::core::option::Option<&mut dyn ::std::any::Any> {
                if offset == 0 && ty == ::std::any::TypeId::of::<Self>() {
                    return ::core::option::Option::Some(self);
                }
                #locate_mut
                ::core::option::Option::None
            }

            #[allow(unused_comparisons)]
            fn len_at(&self, offset: usize) -> ::core::option::Option<usize> {
                #len_at
                ::core::option::Option::None
            }
        }
    }
    .into()
}

// The searches of `fields`, from the last one to the first one, for the field
// that contains byte `offset`. Those in the second half of the fields are
// skipped if all of them start after the byte, which is checked against the
// smallest of their offsets, so the fields can be in any order.
fn search_fields(
    fields: &[(Ident, Expr)],
    search: &dyn Fn(&Ident) -> proc_macro2::TokenStream,
) -> proc_macro2::TokenStream {
    if fields.len() <= 4 {
        let searches = fields.iter().rev().map(|(ident, _)| search(ident));
        return quote! { #(#searches)* };
    }
    let (first, second) = fields.split_at(fields.len() / 2);
    let starts = second
        .iter()
        .map(|(ident, _)| quote! { Self::OFFSETS.#ident });
    let first = search_fields(first, search);
    let second = search_fields(second, search);
    quote! {
        if offset >= const { ::libcc2rs::__field::min_offset(&[#(#starts),*]) } {
            #second
        }
        #first
    }
}
