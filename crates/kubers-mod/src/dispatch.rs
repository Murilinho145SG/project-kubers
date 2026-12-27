//! Has the right part of a mod know what happened in the game.

use std::cell::RefCell;
use std::rc::Rc;

use crate::content::{BlockEvent, ItemEvent, MobEvent};
use crate::event::{
    Broken, Changed, Died, Eaten, Hit, ItemUsed, Mined, MobHurt, MobUsed, Placed, Pressed, Stepped,
    Think, Tick, Updated, Used,
};
use crate::registry::Handlers;
use crate::watch::{
    Being, Breaking, Chat, Command, EverySecond, Hurt, Joined, Killed, Placing, Spawning, Using,
};
use crate::wire::{Reader, Writer};
use crate::{Button, Cause, Mob, MobKind, Place, Player, Registry, hook, host, state};

thread_local! {
    static HANDLERS: RefCell<Rc<Handlers>> = RefCell::default();
}

/// Takes in what the mod adds, in place of what it did before.
pub(crate) fn register(start: impl Fn(&mut Registry)) -> Registry {
    let mut game = Registry::default();
    start(&mut game);
    HANDLERS.set(Rc::new(std::mem::take(&mut game.handlers)));
    game
}

/// Not borrowed, for what is told may bring about more.
pub(crate) fn handlers() -> Rc<Handlers> {
    HANDLERS.with_borrow(Rc::clone)
}

/// Gives whether the mod did anything.
pub(crate) fn tell_block(block: &str, event: BlockEvent) -> bool {
    let handlers = handlers();
    let Some(known) = handlers.blocks.get(block) else {
        return false;
    };
    let place = event.place();
    if matches!(event, BlockEvent::Placed(_)) {
        // What was there before is gone, even when nobody said so.
        state::forget_block(place);
    }
    let is_broken = matches!(event, BlockEvent::Broken(_));
    let did = known.handler.is_some_and(|handler| (handler.0)(event));
    if is_broken {
        state::forget_block(place);
    } else if let Some(ticks) = known.ticks {
        // Goes on as it was if it is waiting already. What the block did may have
        // been to go away.
        let _ = place.wake_after(ticks);
    }
    did
}

pub(crate) fn tell_item(item: &str, event: ItemEvent) -> bool {
    let handler = handlers().items.get(item).copied();
    handler.is_some_and(|handler| (handler.0)(event))
}

pub(crate) fn tell_mob(mob: &Mob, event: MobEvent) -> bool {
    let handler = handlers().mobs.get(mob.kind().id()).copied();
    handler.is_some_and(|handler| (handler.0)(event))
}

/// A button was pressed on the screen of a block, or with no place on one that
/// belongs to none.
///
/// `of` has the mod's id in front, as the game tells it.
pub(crate) fn tell_button(of: &str, name: &str, player: Player, place: Option<Place>) {
    let handlers = handlers();
    let find = |buttons: &[&'static str]| buttons.iter().copied().find(|button| *button == name);
    if let Some(place) = place {
        if let Some((of, block)) = handlers.blocks.get_key_value(of)
            && let Some(name) = find(&block.buttons)
        {
            let place = Some(place);
            let button = Button { of, name, place };
            let pressed = Pressed { button, player };
            if let Some(place) = place {
                tell_block(of, BlockEvent::Pressed(place, pressed));
            }
        }
    } else if let Some((_, own)) = of.split_once(':')
        && let Some((of, screen)) = handlers.screens.get_key_value(own)
        && let Some(name) = find(&screen.buttons)
        && let Some(handler) = screen.handler
    {
        let button = Button { of, name, place };
        (handler.0)(&Pressed { button, player });
    }
}

pub(crate) fn tell_command(name: &str, mut event: Command) {
    let run = handlers().commands.get(name).cloned();
    if let Some(run) = run {
        run(&mut event);
    }
}

/// Has the mod know what happened, and gives whether it did anything. `kind` is
/// one of the numbers in `Event.java` of `kubers-krs`. One that is not here is
/// from a newer kubers, and none of the mod's business.
pub(crate) fn tell(kind: i32, about: &[u8]) -> bool {
    let mut about = Reader(about);
    let did = match kind {
        1..=4 | 7 | 8 | 14 => of_block(kind, &mut about),
        5 | 6 | 19 | 20 => of_item(kind, &mut about),
        15..=18 => of_mob(kind, &mut about),
        21..=27 => ask(kind, &mut about),
        _ => other(kind, &mut about).map(|()| true),
    };
    did.unwrap_or(false)
}

fn of_block(kind: i32, about: &mut Reader<'_>) -> Option<bool> {
    let block = about.text()?;
    let place = about.place()?;
    let event = match kind {
        1 => BlockEvent::Used(Used {
            place,
            player: about.player()?,
        }),
        2 => BlockEvent::Placed(Placed {
            place,
            player: about.player()?,
        }),
        3 => BlockEvent::Broken(Broken {
            place,
            player: about.player()?,
        }),
        4 => BlockEvent::Tick(Tick { place }),
        7 => BlockEvent::Stepped(Stepped {
            place,
            player: about.player()?,
        }),
        8 => BlockEvent::Updated(Updated { place }),
        _ => BlockEvent::Changed(Changed { place }),
    };
    Some(tell_block(&block, event))
}

fn of_item(kind: i32, about: &mut Reader<'_>) -> Option<bool> {
    let item = about.text()?;
    let event = match kind {
        5 => {
            let player = about.player()?;
            ItemEvent::Used(ItemUsed {
                place: place_or_none(about),
                player,
            })
        }
        6 => ItemEvent::Eaten(Eaten {
            player: about.player()?,
        }),
        19 => ItemEvent::Hit(Hit {
            mob: about.mob()?,
            place: about.place()?,
            half_hearts: about.decimal()?,
            player: about.player()?,
        }),
        _ => ItemEvent::Mined(Mined {
            block: about.text()?.into(),
            place: about.place()?,
            player: about.player()?,
        }),
    };
    Some(tell_item(&item, event))
}

fn of_mob(kind: i32, about: &mut Reader<'_>) -> Option<bool> {
    let mob = about.mob()?;
    let place = about.place()?;
    let told = mob.clone();
    let event = match kind {
        15 => MobEvent::Used(MobUsed {
            mob,
            place,
            player: about.player()?,
        }),
        16 => MobEvent::Hurt(MobHurt {
            mob,
            place,
            half_hearts: about.decimal()?,
            by: match about.number()? {
                0 => None,
                _ => Some(about.player()?),
            },
        }),
        17 => MobEvent::Died(Died { mob, place }),
        _ => MobEvent::Think(Think { mob, place }),
    };
    Some(tell_mob(&told, event))
}

fn other(kind: i32, about: &mut Reader<'_>) -> Option<()> {
    match kind {
        9 => {
            let name = about.text()?;
            let words = about.text()?;
            let player = about.player()?;
            tell_command(&name, Command { words, player });
        }
        10 => handlers().raise(&mut Joined {
            player: about.player()?,
        }),
        11 => handlers().raise(&mut Killed {
            mob: about.text()?.into(),
            place: about.place()?,
            player: about.player()?,
        }),
        12 => handlers().raise(&mut EverySecond {}),
        13 => {
            let (of, name) = (about.text()?, about.text()?);
            let player = about.player()?;
            tell_button(&of, &name, player, place_or_none(about));
        }
        28 => {
            let (block, place) = (about.text()?, about.place()?);
            // It comes at the end of the tick, when there may be another one that
            // began afresh.
            if place.block().is_none_or(|there| there.id() != block) {
                state::forget_block(place);
            }
        }
        29 => state::forget_mob(&about.mob()?),
        _ => return None,
    }
    Some(())
}

/// Asks the mod, and gives whether it has something against it or has left another
/// answer. So a mod that does not know a question has none.
fn ask(kind: i32, about: &mut Reader<'_>) -> Option<bool> {
    let handlers = handlers();
    Some(match kind {
        21 => {
            let mut e = Breaking {
                block: about.text()?.into(),
                place: about.place()?,
                player: about.player()?,
                is_cancelled: false,
            };
            handlers.raise(&mut e);
            e.is_cancelled
        }
        22 => {
            let mut e = Placing {
                block: about.text()?.into(),
                place: about.place()?,
                player: about.player()?,
                is_cancelled: false,
            };
            handlers.raise(&mut e);
            e.is_cancelled
        }
        23 => {
            let mut e = Using {
                block: about.text()?.into(),
                place: about.place()?,
                player: about.player()?,
                is_cancelled: false,
            };
            handlers.raise(&mut e);
            e.is_cancelled
        }
        24 => {
            let mut e = Spawning {
                kind: MobKind::from(about.text()?),
                place: about.place()?,
                is_cancelled: false,
            };
            handlers.raise(&mut e);
            e.is_cancelled
        }
        25 => {
            let mut e = Hurt {
                whom: being(about)?,
                place: about.place()?,
                half_hearts: about.decimal()?,
                cause: Cause::from_id(&about.text()?),
                by: being(about),
            };
            let before = e.half_hearts;
            handlers.raise(&mut e);
            host::answer(Writer::default().decimal(e.half_hearts));
            e.half_hearts.to_bits() != before.to_bits()
        }
        26 => {
            let mut e = Chat {
                text: about.text()?,
                player: about.player()?,
                is_cancelled: false,
            };
            let before = e.text.clone();
            handlers.raise(&mut e);
            // Without an answer, nobody gets to see it.
            if !e.is_cancelled {
                host::answer(Writer::default().text(&e.text));
            }
            e.is_cancelled || e.text != before
        }
        _ => hook::ask(about)?,
    })
}

/// A number says first what comes: 0 for nobody, 1 for a player.
fn being(about: &mut Reader<'_>) -> Option<Being> {
    Some(match about.number()? {
        0 => return None,
        1 => Being::Player(about.player()?),
        _ => Being::Mob(about.mob()?),
    })
}

/// A place that is only there when a number other than 0 says so.
fn place_or_none(about: &mut Reader<'_>) -> Option<Place> {
    match about.number()? {
        0 => None,
        _ => about.place(),
    }
}
