//! What stands in the brackets of a block's or a screen's fields.

use super::{About, BlockSettings, Color, Fills, Ingredient, Name, settings};
use crate::{Fluid, Item};

settings! {
    /// `#[slot(...)]`: see [`Slot`](crate::Slot).
    SlotSettings {
        /// Where the first one is on the screen.
        at((u16, u16));
        /// How many there are, across and down.
        size((u16, u16));
    }
    /// `#[tank(...)]`: see [`Tank`](crate::Tank).
    TankSettings {
        /// Where it is on the screen.
        at((u16, u16));
        /// How large it is there.
        size((u16, u16));
        /// How much goes in: a bucket is 1000.
        holds(u32);
    }
    /// `#[energy(...)]`: see [`Energy`](crate::Energy).
    EnergySettings {
        /// How much goes in.
        holds(u32);
        /// How much cables may bring in a tick, if not as much as fits.
        takes(u32);
        /// How much it gives to all around it in a tick.
        gives(u32);
    }
    /// `#[bar(...)]`: see [`Bar`](crate::Bar).
    BarSettings {
        /// Where it is on the screen.
        at((u16, u16));
        /// How large it is there.
        size((u16, u16));
        /// Which way, if not as an arrow.
        fills(Fills);
        /// Its color.
        color(into Color);
    }
    /// `#[label(...)]`: see [`Label`](crate::Label).
    LabelSettings {
        /// Where it is on the screen.
        at((u16, u16));
        /// Its color.
        color(into Color);
        /// What is there until the mod writes something else: a text, or one for
        /// each language.
        says(into Name);
    }
    /// `#[button(...)]`: see [`Button`](crate::Button).
    ButtonSettings {
        /// Where it is on the screen.
        at((u16, u16));
        /// How large it is there.
        size((u16, u16));
        /// What is written on it: a text, or one for each language.
        name(into Name);
        /// What is drawn on it in place of the name.
        item(into Item);
    }
    /// `#[look(...)]`: see [`Look`](crate::Look).
    LookSettings {
        /// The light that the block gives then, if another.
        light(u8);
    }
    /// `#[screen(...)]`, and `screen(...)` of a block.
    ScreenSettings [buttons: Buttons] {
        /// What is written on top, if not the name of the block: a text, or one
        /// for each language.
        title(into Name);
        /// Whether it shows what the player carries.
        inventory(bool);
        /// How wide it is, if not as wide as others.
        width(u16);
        /// How high it is, if not as high as it has to be.
        height(u16);
    }
}

impl BarSettings {
    /// It shows the energy of the block by itself.
    #[must_use]
    pub fn shows_energy(mut self) -> Self {
        self.about.set("shows", "energy");
        self
    }
}

/// Who may do what with slots or a tank, besides the mod.
macro_rules! limited {
    ($($settings:ident: $of:ty;)*) => {$(
        #[expect(clippy::return_self_not_must_use, reason = "macros call them")]
        impl $settings {
            /// Pipes only put in.
            pub fn input(mut self) -> Self {
                self.about.set("kind", "input");
                self
            }

            /// Players and pipes only take out.
            pub fn output(mut self) -> Self {
                self.about.set("kind", "output");
                self
            }

            /// Pipes stay out.
            pub fn private(mut self) -> Self {
                self.about.set("kind", "private");
                self
            }

            /// What goes in, if not everything.
            pub fn only(mut self, these: Vec<$of>) -> Self {
                self.about.set("takes", these);
                self
            }
        }
    )*};
}

limited! {
    SlotSettings: Ingredient;
    TankSettings: Fluid;
}

/// The names of the buttons that something has.
pub(crate) type Buttons = Vec<&'static str>;

/// Where blocks have their screens: only those with something on them have one.
fn screen(block: &mut BlockSettings) -> &mut ScreenSettings {
    block.screen.get_or_insert_default()
}

macro_rules! shown {
    ($($(#[$about:meta])* $part:ident $settings:ident $section:literal;)*) => {
        #[expect(clippy::return_self_not_must_use, reason = "macros call them")]
        impl BlockSettings {
            $($(#[$about])*
            pub fn $part(
                mut self,
                name: &'static str,
                about: impl FnOnce($settings) -> $settings,
            ) -> Self {
                let shown = screen(&mut self);
                *shown = std::mem::take(shown).$part(name, about);
                self
            })*
        }

        #[expect(clippy::return_self_not_must_use, reason = "macros call them")]
        impl ScreenSettings {
            $($(#[$about])*
            pub fn $part(
                mut self,
                name: &'static str,
                about: impl FnOnce($settings) -> $settings,
            ) -> Self {
                if $section == "buttons" {
                    self.buttons.push(name);
                }
                let about = about($settings::default()).about;
                self.about.add($section, name, about);
                self
            })*
        }
    };
}

shown! {
    /// Something that fills up.
    bar BarSettings "bars";
    /// A text.
    label LabelSettings "texts";
    /// A button.
    button ButtonSettings "buttons";
}

#[expect(clippy::return_self_not_must_use, reason = "macros call them")]
impl BlockSettings {
    /// How its screen is, if it is not to be as usual.
    pub fn screen(mut self, about: impl FnOnce(ScreenSettings) -> ScreenSettings) -> Self {
        let shown = screen(&mut self);
        *shown = about(std::mem::take(shown));
        self
    }

    /// Slots for items.
    pub fn slot(
        mut self,
        name: &'static str,
        about: impl FnOnce(SlotSettings) -> SlotSettings,
    ) -> Self {
        let about = about(SlotSettings::default()).about;
        self.about.add("slots", name, about);
        self
    }

    /// A tank for a fluid.
    pub fn tank(
        mut self,
        name: &'static str,
        about: impl FnOnce(TankSettings) -> TankSettings,
    ) -> Self {
        let about = about(TankSettings::default()).about;
        self.about.add("tanks", name, about);
        self
    }

    /// Its energy.
    pub fn energy(
        mut self,
        _: &'static str,
        about: impl FnOnce(EnergySettings) -> EnergySettings,
    ) -> Self {
        let about = about(EnergySettings::default()).about;
        self.about.set("energy", about.0);
        self
    }

    /// Another way for it to look.
    pub fn look(
        mut self,
        name: &'static str,
        about: impl FnOnce(LookSettings) -> LookSettings,
    ) -> Self {
        let about = about(LookSettings::default()).about;
        self.about.add("looks", name, about);
        self
    }

    /// All that was said, and the buttons that there are.
    pub(crate) fn finish(mut self) -> (About, Buttons) {
        let Some(screen) = self.screen else {
            return (self.about, Buttons::new());
        };
        self.about.set("screen", screen.about.0);
        (self.about, screen.buttons)
    }
}
