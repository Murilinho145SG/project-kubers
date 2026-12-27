//! The part of `kubers-mod` that runs while a mod is compiled. What each of
//! these does is told in `kubers-mod`, which hands them on.

mod entry;
mod kind;
mod names;
mod settings;

use proc_macro::TokenStream;

use crate::kind::Kind;

/// Where a mod starts, and what it is called.
#[proc_macro_attribute]
pub fn main(settings: TokenStream, start: TokenStream) -> TokenStream {
    entry::expand(settings.into(), start.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

fn declare(kind: Kind, settings: TokenStream, declared: TokenStream) -> TokenStream {
    kind::expand(kind, settings.into(), declared.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// A kind of block.
#[proc_macro_attribute]
pub fn block(settings: TokenStream, declared: TokenStream) -> TokenStream {
    declare(Kind::Block, settings, declared)
}

/// A kind of item.
#[proc_macro_attribute]
pub fn item(settings: TokenStream, declared: TokenStream) -> TokenStream {
    declare(Kind::Item, settings, declared)
}

/// A kind of creature.
#[proc_macro_attribute]
pub fn mob(settings: TokenStream, declared: TokenStream) -> TokenStream {
    declare(Kind::Mob, settings, declared)
}

/// A kind of fluid.
#[proc_macro_attribute]
pub fn fluid(settings: TokenStream, declared: TokenStream) -> TokenStream {
    declare(Kind::Fluid, settings, declared)
}

/// What tools and armor are made of.
#[proc_macro_attribute]
pub fn material(settings: TokenStream, declared: TokenStream) -> TokenStream {
    declare(Kind::Material, settings, declared)
}

/// A screen that belongs to no block.
#[proc_macro_attribute]
pub fn screen(settings: TokenStream, declared: TokenStream) -> TokenStream {
    declare(Kind::Screen, settings, declared)
}

/// Only for `kubers-mod` itself: gives a constant for each name in one of its
/// files.
#[doc(hidden)]
#[proc_macro]
pub fn names_from(input: TokenStream) -> TokenStream {
    names::expand(input.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}
