//! What stands in the brackets of an attribute: `name = "Oven", front,
//! food(hunger = 5)`. Each is a method of the settings in `kubers-mod`, so the
//! compiler itself says when there is none, and which was meant.

use proc_macro2::TokenStream;
use quote::{ToTokens, quote, quote_spanned};
use syn::ext::IdentExt;
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::{Expr, Ident, LitStr, Result, Token, parenthesized, token};

/// Settings whose values are choices, which are then written without where they
/// are from: `sound = Wood`.
const CHOICES: [(&str, &str); 9] = [
    ("sound", "BlockSound"),
    ("tier", "Tier"),
    ("level", "Tier"),
    ("body", "Body"),
    ("fills", "Fills"),
    ("ground", "Ground"),
    ("armor", "Armor"),
    ("material", "Material"),
    ("tool", "Tool"),
];

/// Texts for players, which may be one for each language of the game:
/// `name(en_us = "Lamp", pt_br = "Lâmpada")`.
const TEXTS: [&str; 4] = ["name", "title", "tooltip", "says"];

/// Settings that take several things of more than one type, each of which becomes
/// what is wanted.
const LISTS: [&str; 3] = ["only", "drops", "boxes"];

pub(crate) struct Settings(Vec<Setting>);

struct Setting {
    key: Ident,
    value: Value,
}

enum Value {
    /// It is enough that it is there.
    Flag,
    Is(Box<Expr>),
    /// Settings of its own.
    Has(Settings),
    /// A text by languages.
    Texts(Vec<(Ident, LitStr)>),
}

impl Parse for Settings {
    fn parse(input: ParseStream<'_>) -> Result<Self> {
        let settings = Punctuated::<Setting, Token![,]>::parse_terminated(input)?;
        Ok(Self(settings.into_iter().collect()))
    }
}

impl Parse for Setting {
    fn parse(input: ParseStream<'_>) -> Result<Self> {
        let key = Ident::parse_any(input)?;
        let value = if input.peek(Token![=]) {
            input.parse::<Token![=]>()?;
            Value::Is(input.parse()?)
        } else if input.peek(token::Paren) {
            let inside;
            parenthesized!(inside in input);
            if TEXTS.iter().any(|text| key == text) {
                let texts = Punctuated::<Text, Token![,]>::parse_terminated(&inside)?;
                Value::Texts(texts.into_iter().map(|text| (text.0, text.1)).collect())
            } else {
                Value::Has(inside.parse()?)
            }
        } else {
            Value::Flag
        };
        Ok(Self { key, value })
    }
}

/// `en_us = "Lamp"`.
struct Text(Ident, LitStr);

impl Parse for Text {
    fn parse(input: ParseStream<'_>) -> Result<Self> {
        let language = Ident::parse_any(input)?;
        input.parse::<Token![=]>()?;
        Ok(Self(language, input.parse()?))
    }
}

impl Settings {
    pub(crate) fn none() -> Self {
        Self(Vec::new())
    }

    /// Takes out the value of a setting that the macro itself deals with.
    pub(crate) fn take(&mut self, key: &str) -> Option<Expr> {
        let index = self
            .0
            .iter()
            .position(|setting| setting.key == key && matches!(setting.value, Value::Is(_)))?;
        match self.0.remove(index).value {
            Value::Is(value) => Some(*value),
            _ => None,
        }
    }
}

/// The calls, to be written after what they are for.
impl ToTokens for Settings {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        for Setting { key, value } in &self.0 {
            let span = key.span();
            let choices = CHOICES.iter().find(|(name, _)| key == name);
            tokens.extend(match value {
                Value::Flag => quote_spanned!(span=> .#key()),
                Value::Has(settings) => quote_spanned!(span=> .#key(|it| it #settings)),
                Value::Texts(texts) => {
                    let texts = texts.iter().map(|(language, text)| {
                        let language = language.to_string();
                        quote!((#language, #text))
                    });
                    quote_spanned!(span=> .#key([#(#texts),*]))
                }
                Value::Is(value) if LISTS.iter().any(|list| key == list) => list(key, value),
                Value::Is(value) => {
                    let value = if let Some((_, of)) = choices {
                        let of = Ident::new(of, span);
                        quote! {{
                            #[allow(unused_imports)]
                            use ::kubers_mod::#of::*;
                            #value
                        }}
                    } else {
                        quote!(#value)
                    };
                    quote_spanned!(span=> .#key(#value))
                }
            });
        }
    }
}

/// What is no list written down there and then has to be right as it is.
fn list(key: &Ident, value: &Expr) -> TokenStream {
    let span = key.span();
    if let Expr::Array(array) = value {
        let each = array.elems.iter();
        quote_spanned!(span=> .#key(::std::vec![#(::core::convert::Into::into(#each)),*]))
    } else {
        quote_spanned!(span=> .#key(#value))
    }
}
