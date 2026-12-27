//! `#[block]`, `#[item]` and all others that stand on a struct.

use proc_macro2::TokenStream;
use quote::{format_ident, quote, quote_spanned};
use syn::spanned::Spanned;
use syn::{Attribute, Error, Expr, ExprLit, Field, Fields, Ident, ItemStruct, Lit, Result};

use crate::entry::mod_id;
use crate::settings::Settings;

/// What fields of a block or a screen may stand for.
const PARTS: [&str; 7] = ["slot", "tank", "energy", "bar", "label", "button", "look"];

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Kind {
    Block,
    Item,
    Mob,
    Fluid,
    Material,
    Screen,
}

/// A field that is more than something to remember.
struct Part {
    kind: Ident,
    settings: Settings,
}

/// `BigLamp` is `big_lamp`.
fn snake(name: &str) -> String {
    let mut snake = String::new();
    let mut before = '_';
    for each in name.trim_start_matches("r#").chars() {
        if each.is_uppercase() && before != '_' && !before.is_uppercase() {
            snake.push('_');
        }
        snake.extend(each.to_lowercase());
        before = each;
    }
    snake
}

/// The id: that of the struct, unless the author has another.
fn id_of(declared: &ItemStruct, settings: &mut Settings) -> Result<String> {
    let id = match settings.take("id") {
        None => snake(&declared.ident.to_string()),
        Some(Expr::Lit(ExprLit {
            lit: Lit::Str(id), ..
        })) => id.value(),
        Some(other) => {
            return Err(Error::new(
                other.span(),
                "an id is a text, such as \"oven\"",
            ));
        }
    };
    let is_id = id.starts_with(|first: char| first.is_ascii_lowercase())
        && id
            .chars()
            .all(|each| each.is_ascii_lowercase() || each.is_ascii_digit() || each == '_');
    if is_id {
        Ok(id)
    } else {
        Err(Error::new(
            declared.ident.span(),
            format!(
                "\"{id}\" cannot be an id: it takes small letters, digits and _, starting \
                 with a letter; id = \"...\" gives it another"
            ),
        ))
    }
}

/// Takes the attribute off a field that says what it stands for.
fn part_of(field: &mut Field) -> Result<Option<Part>> {
    let is_part = |attribute: &Attribute| PARTS.iter().any(|part| attribute.path().is_ident(part));
    let Some(index) = field.attrs.iter().position(is_part) else {
        return Ok(None);
    };
    let attribute = field.attrs.remove(index);
    let settings = match &attribute.meta {
        syn::Meta::Path(_) => Settings::none(),
        meta => meta.require_list()?.parse_args()?,
    };
    let kind = attribute.path().require_ident()?.clone();
    if let Some(second) = field.attrs.iter().find(|other| is_part(other)) {
        return Err(Error::new(second.span(), "a field stands for one thing"));
    }
    Ok(Some(Part { kind, settings }))
}

/// How a struct is described, made and remembered, field by field.
#[derive(Default)]
struct Body {
    describe: TokenStream,
    make: TokenStream,
    keep: TokenStream,
    has_data: bool,
}

fn body(kind: Kind, declared: &mut ItemStruct) -> Result<Body> {
    let mut body = Body::default();
    let fields = match &mut declared.fields {
        Fields::Named(fields) => &mut fields.named,
        Fields::Unit => return Ok(body),
        Fields::Unnamed(fields) => {
            return Err(Error::new(fields.span(), "each field needs a name"));
        }
    };
    for field in fields {
        let part = part_of(field)?;
        let Some(name) = field.ident.clone() else {
            continue;
        };
        let id = name.to_string().trim_start_matches("r#").to_owned();
        let of = &field.ty;
        match (kind, part) {
            (Kind::Block | Kind::Screen, Some(Part { kind, settings })) => {
                body.describe
                    .extend(quote_spanned!(kind.span()=> .#kind(#id, |it| it #settings)));
                body.make.extend(quote_spanned! {of.span()=>
                    #name: <#of as ::kubers_mod::content::Part>::part(Self::ID, #id, place),
                });
                // Nobody has to read one that only pipes or players have to do with.
                body.keep.extend(quote!(let _ = &self.#name;));
            }
            (Kind::Block | Kind::Mob, None) => {
                body.has_data = true;
                body.make
                    .extend(quote_spanned!(of.span()=> #name: data.get(#id),));
                body.keep
                    .extend(quote_spanned!(of.span()=> data.set(#id, &self.#name);));
            }
            (Kind::Screen, None) => {
                return Err(Error::new(
                    name.span(),
                    "a screen has labels, buttons and bars; a Saved remembers things",
                ));
            }
            _ => {
                return Err(Error::new(
                    name.span(),
                    "there is just one of it, which remembers nothing; a Saved does",
                ));
            }
        }
    }
    Ok(body)
}

pub(crate) fn expand(
    kind: Kind,
    settings: TokenStream,
    declared: TokenStream,
) -> Result<TokenStream> {
    let mut settings: Settings = syn::parse2(settings)?;
    let mut declared: ItemStruct = syn::parse2(declared)?;
    if !declared.generics.params.is_empty() {
        let span = declared.generics.span();
        return Err(Error::new(span, "the game knows no generics"));
    }
    let id = id_of(&declared, &mut settings)?;
    let full = format!("{}:{id}", mod_id());
    let body = body(kind, &mut declared)?;
    let name = declared.ident.clone();
    let is_plain = declared.fields.is_empty();
    let rest = match kind {
        Kind::Block => block(&name, &full, &settings, &body, is_plain),
        Kind::Item => item(&name, &full, &settings),
        Kind::Mob => mob(&name, &full, &settings, &body),
        Kind::Fluid => fluid(&name, &full, &settings),
        Kind::Material => material(&name, &id, &settings),
        Kind::Screen => screen(&name, &id, &settings, &body),
    };
    Ok(quote!(#declared #rest))
}

/// Constants of the struct itself, by what they are for.
fn constants(name: &Ident, all: &[(&str, &str, &str, String)]) -> TokenStream {
    let all = all.iter().map(|(constant, of, about, full)| {
        let (constant, of) = (format_ident!("{constant}"), format_ident!("{of}"));
        quote! {
            #[doc = #about]
            pub const #constant: ::kubers_mod::#of = ::kubers_mod::#of::named(#full);
        }
    });
    quote! {
        #[allow(dead_code)]
        impl #name { #(#all)* }
    }
}

/// Lets the struct itself stand for what it declares: `player.give(Ruby, 1)`.
fn stands_for(name: &Ident, of: &str, constant: &str) -> TokenStream {
    let (of, constant) = (format_ident!("{of}"), format_ident!("{constant}"));
    quote! {
        impl ::core::convert::From<#name> for ::kubers_mod::#of {
            fn from(_: #name) -> Self {
                <#name>::#constant
            }
        }
    }
}

/// Finds out whether the author has given it any events.
fn handler(of: &str) -> TokenStream {
    let of = format_ident!("{of}");
    quote! {
        fn handler() -> ::core::option::Option<::kubers_mod::content::#of> {
            #[allow(unused_imports)]
            use ::kubers_mod::content::{HasEvents as _, HasNone as _};
            (&&::kubers_mod::content::Probe::<Self, ::kubers_mod::content::#of>::new()).handler()
        }
    }
}

fn block(
    name: &Ident,
    full: &str,
    settings: &Settings,
    body: &Body,
    is_plain: bool,
) -> TokenStream {
    let constants = constants(
        name,
        &[
            ("BLOCK", "Block", "The block.", full.to_owned()),
            ("ITEM", "Item", "The item that places it.", full.to_owned()),
        ],
    );
    let plain = is_plain.then(|| {
        [
            stands_for(name, "Block", "BLOCK"),
            stands_for(name, "Item", "ITEM"),
        ]
    });
    let plain = plain.into_iter().flatten();
    let handler = handler("BlockHandler");
    let Body {
        describe,
        make,
        keep,
        has_data,
    } = body;
    quote! {
        #constants
        #(#plain)*
        impl ::kubers_mod::BlockType for #name {
            const ID: &'static str = #full;
            const HAS_DATA: bool = #has_data;

            fn describe(it: ::kubers_mod::BlockSettings) -> ::kubers_mod::BlockSettings {
                it #settings #describe
            }

            #[allow(unused_variables)]
            fn make(place: ::kubers_mod::Place, data: &::kubers_mod::content::Data) -> Self {
                let place = ::core::option::Option::Some(place);
                Self { #make }
            }

            #[allow(unused_variables)]
            fn keep(&self, data: &mut ::kubers_mod::content::Data) {
                #keep
            }

            #handler
        }
    }
}

fn item(name: &Ident, full: &str, settings: &Settings) -> TokenStream {
    let constants = constants(name, &[("ITEM", "Item", "The item.", full.to_owned())]);
    let plain = stands_for(name, "Item", "ITEM");
    let handler = handler("ItemHandler");
    quote! {
        #constants
        #plain
        impl ::kubers_mod::ItemType for #name {
            const ID: &'static str = #full;

            fn describe(it: ::kubers_mod::ItemSettings) -> ::kubers_mod::ItemSettings {
                it #settings
            }

            fn make() -> Self {
                Self
            }

            #handler
        }
    }
}

fn mob(name: &Ident, full: &str, settings: &Settings, body: &Body) -> TokenStream {
    let constants = constants(
        name,
        &[
            ("MOB", "MobKind", "The creature.", full.to_owned()),
            (
                "EGG",
                "Item",
                "The item that brings one.",
                format!("{full}_spawn_egg"),
            ),
        ],
    );
    let handler = handler("MobHandler");
    let Body {
        make,
        keep,
        has_data,
        ..
    } = body;
    quote! {
        #constants
        impl ::kubers_mod::MobType for #name {
            const ID: &'static str = #full;
            const HAS_DATA: bool = #has_data;

            fn describe(it: ::kubers_mod::MobSettings) -> ::kubers_mod::MobSettings {
                it #settings
            }

            #[allow(unused_variables)]
            fn make(data: &::kubers_mod::content::Data) -> Self {
                Self { #make }
            }

            #[allow(unused_variables)]
            fn keep(&self, data: &mut ::kubers_mod::content::Data) {
                #keep
            }

            #handler
        }
    }
}

fn fluid(name: &Ident, full: &str, settings: &Settings) -> TokenStream {
    let constants = constants(
        name,
        &[
            ("FLUID", "Fluid", "The fluid.", full.to_owned()),
            (
                "BUCKET",
                "Item",
                "A bucket of it.",
                format!("{full}_bucket"),
            ),
        ],
    );
    let plain = stands_for(name, "Fluid", "FLUID");
    quote! {
        #constants
        #plain
        impl ::kubers_mod::FluidType for #name {
            const ID: &'static str = #full;

            fn describe(it: ::kubers_mod::FluidSettings) -> ::kubers_mod::FluidSettings {
                it #settings
            }
        }
    }
}

/// These come along with the items made of them.
fn material(name: &Ident, id: &str, settings: &Settings) -> TokenStream {
    quote! {
        impl ::core::convert::From<#name> for ::kubers_mod::Material {
            fn from(_: #name) -> Self {
                ::kubers_mod::MaterialSettings::new(#id) #settings .into()
            }
        }
    }
}

fn screen(name: &Ident, id: &str, settings: &Settings, body: &Body) -> TokenStream {
    let handler = handler("ScreenHandler");
    let Body {
        describe,
        make,
        keep,
        ..
    } = body;
    quote! {
        impl ::kubers_mod::ScreenType for #name {
            const ID: &'static str = #id;

            fn describe(it: ::kubers_mod::ScreenSettings) -> ::kubers_mod::ScreenSettings {
                it #settings #describe
            }

            #[allow(unused_variables)]
            fn make() -> Self {
                let place = ::core::option::Option::None;
                Self { #make }
            }

            fn keep(&self) {
                #keep
            }

            #handler
        }
    }
}

#[cfg(test)]
mod tests {
    use quote::quote;

    use super::{Kind, expand, snake};

    #[test]
    fn structs_get_the_ids_of_the_game() {
        assert_eq!(snake("BigLamp"), "big_lamp");
        assert_eq!(snake("TNTBox2"), "tntbox2");
        assert_eq!(snake("r#Oven"), "oven");
    }

    #[test]
    fn what_makes_no_sense_is_said_where_it_is() {
        for (kind, settings, declared, said) in [
            (
                Kind::Item,
                quote!(),
                quote!(
                    struct Bun {
                        a: u8,
                    }
                ),
                "remembers nothing",
            ),
            (
                Kind::Block,
                quote!(id = "Big"),
                quote!(
                    struct Bun;
                ),
                "cannot be an id",
            ),
            (
                Kind::Block,
                quote!(),
                quote!(
                    struct Bun(u8);
                ),
                "needs a name",
            ),
            (
                Kind::Block,
                quote!(),
                quote!(
                    struct Bun<T>;
                ),
                "generics",
            ),
            (
                Kind::Screen,
                quote!(),
                quote!(
                    struct Shop {
                        a: u8,
                    }
                ),
                "Saved",
            ),
        ] {
            let error = expand(kind, settings, declared).expect_err(said);
            assert!(error.to_string().contains(said), "{error}");
        }
    }
}
