//! `#[kubers_mod::main]`: what the game calls of a mod.

use std::env;

use proc_macro2::TokenStream;
use quote::quote;
use syn::{ItemFn, Result};

use crate::settings::Settings;

/// The mod's id, which is what Cargo calls it.
pub(crate) fn mod_id() -> String {
    env::var("CARGO_PKG_NAME")
        .unwrap_or_default()
        .replace('-', "_")
}

/// `big_lamps` is Big Lamps.
pub(crate) fn title(id: &str) -> String {
    let words = id.split('_').filter(|word| !word.is_empty()).map(|word| {
        let (first, rest) = word.split_at(word.chars().next().map_or(0, char::len_utf8));
        first.to_uppercase() + rest
    });
    words.collect::<Vec<_>>().join(" ")
}

pub(crate) fn expand(settings: TokenStream, start: TokenStream) -> Result<TokenStream> {
    let settings: Settings = syn::parse2(settings)?;
    let start: ItemFn = syn::parse2(start)?;
    let name = &start.sig.ident;
    let id = mod_id();
    let title = title(&id);
    Ok(quote! {
        #start

        const _: () = {
            fn about() -> ::kubers_mod::ModSettings {
                ::kubers_mod::ModSettings::new(
                    #id,
                    #title,
                    env!("CARGO_PKG_VERSION"),
                    env!("CARGO_PKG_DESCRIPTION"),
                ) #settings
            }

            #[unsafe(no_mangle)]
            extern "C" fn kubers_revision() -> i32 {
                ::kubers_mod::program::REVISION
            }

            #[unsafe(no_mangle)]
            extern "C" fn kubers_describe() -> i32 {
                ::kubers_mod::program::describe(about(), #name)
            }

            #[unsafe(no_mangle)]
            extern "C" fn kubers_start() {
                ::kubers_mod::program::start(#name);
            }

            #[unsafe(no_mangle)]
            extern "C" fn kubers_buffer(length: i32) -> *mut u8 {
                ::kubers_mod::program::buffer(length)
            }

            #[unsafe(no_mangle)]
            extern "C" fn kubers_save() -> i32 {
                ::kubers_mod::program::save()
            }

            #[unsafe(no_mangle)]
            extern "C" fn kubers_load() {
                ::kubers_mod::program::load();
            }

            #[unsafe(no_mangle)]
            extern "C" fn kubers_tell(kind: i32) -> i32 {
                ::kubers_mod::program::tell(kind)
            }
        };
    })
}
