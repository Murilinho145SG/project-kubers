//! What the keyboard does in the window. The same keys are shown wherever the
//! mouse can do it.

use eframe::egui::{Context, Key, KeyboardShortcut, Modifiers, PointerButton};

/// Something that has keys of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Act {
    Back,
    Forward,
    Library,
    Discover,
    Skins,
    Accounts,
    Search,
    New,
    Play,
    Refresh,
    Keys,
}

const fn with(modifiers: Modifiers, key: Key) -> KeyboardShortcut {
    KeyboardShortcut::new(modifiers, key)
}

const KEYS: [(Act, KeyboardShortcut); 11] = [
    (Act::Library, with(Modifiers::COMMAND, Key::Num1)),
    (Act::Discover, with(Modifiers::COMMAND, Key::Num2)),
    (Act::Skins, with(Modifiers::COMMAND, Key::Num3)),
    (Act::Accounts, with(Modifiers::COMMAND, Key::Num4)),
    (Act::Search, with(Modifiers::COMMAND, Key::F)),
    (Act::New, with(Modifiers::COMMAND, Key::N)),
    (Act::Play, with(Modifiers::COMMAND, Key::Enter)),
    (Act::Refresh, with(Modifiers::NONE, Key::F5)),
    (Act::Back, with(Modifiers::ALT, Key::ArrowLeft)),
    (Act::Forward, with(Modifiers::ALT, Key::ArrowRight)),
    (Act::Keys, with(Modifiers::NONE, Key::F1)),
];

impl Act {
    pub(crate) fn all() -> impl Iterator<Item = Self> {
        KEYS.into_iter().map(|(act, _)| act)
    }

    /// Its keys, as they are written on this system's keyboards.
    pub(crate) fn keys(self, ctx: &Context) -> String {
        let own = KEYS.into_iter().find(|(act, _)| *act == self);
        own.map_or_default(|(_, keys)| ctx.format_shortcut(&keys))
    }

    /// What the player asks for now, with the keyboard or the buttons at the
    /// side of the mouse. While they type, some keys belong to the text.
    pub(crate) fn asked(ctx: &Context, is_typing: bool) -> Option<Self> {
        ctx.input_mut(|input| {
            if input.pointer.button_pressed(PointerButton::Extra1) {
                return Some(Self::Back);
            }
            if input.pointer.button_pressed(PointerButton::Extra2) {
                return Some(Self::Forward);
            }
            let moves = |act| matches!(act, Self::Back | Self::Forward);
            let mut keys = KEYS.iter().filter(|(act, _)| !is_typing || !moves(*act));
            let asked = keys.find(|(_, keys)| input.consume_shortcut(keys));
            let leaves = !is_typing && input.key_pressed(Key::Escape);
            asked.map(|(act, _)| *act).or(leaves.then_some(Self::Back))
        })
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui::{Event, Pos2, RawInput};

    use super::*;

    fn asked(event: Event, is_typing: bool) -> Option<Act> {
        let ctx = Context::default();
        let input = RawInput {
            events: vec![event],
            ..RawInput::default()
        };
        let mut asked = None;
        let mut output = ctx.run_ui(input, |ui| {
            asked = asked.or(Act::asked(ui.ctx(), is_typing));
        });
        output.textures_delta.clear();
        asked
    }

    fn press(key: Key, modifiers: Modifiers) -> Event {
        Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        }
    }

    #[test]
    fn the_buttons_at_the_side_of_the_mouse_go_back_and_forward() {
        let button = |button| Event::PointerButton {
            pos: Pos2::ZERO,
            button,
            pressed: true,
            modifiers: Modifiers::NONE,
        };
        let go = |which| asked(button(which), true);
        assert_eq!(go(PointerButton::Extra1), Some(Act::Back));
        assert_eq!(go(PointerButton::Extra2), Some(Act::Forward));
        assert_eq!(go(PointerButton::Primary), None);
    }

    #[test]
    fn typing_keeps_the_keys_that_texts_need() {
        let back = || press(Key::ArrowLeft, Modifiers::ALT);
        assert_eq!(asked(back(), false), Some(Act::Back));
        assert_eq!(asked(back(), true), None);
        let escape = || press(Key::Escape, Modifiers::NONE);
        assert_eq!(asked(escape(), false), Some(Act::Back));
        assert_eq!(asked(escape(), true), None);
        let control = Modifiers::COMMAND | Modifiers::CTRL;
        let search = press(Key::F, control);
        assert_eq!(asked(search, true), Some(Act::Search));
    }
}
