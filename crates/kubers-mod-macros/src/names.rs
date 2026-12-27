//! What the game calls its own things.

use std::path::Path;
use std::{env, fs};

use proc_macro2::{Span, TokenStream};
use quote::{format_ident, quote};
use syn::parse::{Parse, ParseStream};
use syn::{Error, Ident, LitStr, Result, Token};

/// `Item "names/items.txt"`.
struct List {
    kind: Ident,
    path: LitStr,
}

impl Parse for List {
    fn parse(input: ParseStream<'_>) -> Result<Self> {
        let kind = input.parse()?;
        input.parse::<Token![,]>()?;
        let path = input.parse()?;
        Ok(Self { kind, path })
    }
}

pub(crate) fn expand(input: TokenStream) -> Result<TokenStream> {
    let List { kind, path } = syn::parse2(input)?;
    let folder = env::var("CARGO_MANIFEST_DIR").unwrap_or_default();
    let file = Path::new(&folder).join(path.value());
    let names = fs::read_to_string(&file)
        .map_err(|error| Error::new(path.span(), format!("{}: {error}", file.display())))?;
    let constants = names.split_whitespace().map(|name| {
        let constant = constant(name);
        // A `#` is for those that stand for several.
        let full = match name.strip_prefix('#') {
            Some(name) => format!("#minecraft:{name}"),
            None => format!("minecraft:{name}"),
        };
        let about = format!("`{full}`");
        quote! {
            #[doc = #about]
            pub const #constant: #kind = #kind::named(#full);
        }
    });
    let file = file.to_string_lossy();
    Ok(quote! {
        #(#constants)*
        // Has the compiler look again when the file changes.
        const _: &str = include_str!(#file);
    })
}

/// `entity.pig.death` is `ENTITY_PIG_DEATH`.
fn constant(name: &str) -> Ident {
    let name = name
        .trim_start_matches('#')
        .replace(['.', '-', '/'], "_")
        .to_ascii_uppercase();
    if name.starts_with(|first: char| first.is_ascii_digit()) {
        format_ident!("_{name}")
    } else {
        Ident::new(&name, Span::call_site())
    }
}
