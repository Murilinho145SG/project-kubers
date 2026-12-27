//! A shop: `/shop` opens a screen with buttons, which trade emeralds for things.

use kubers_mod::{Button, ButtonPress, CommandUse, Item, Mod, Player, names, register};

// Gives screens::SHOP and all else that mod.toml has.
names!();

use screens::shop::{buttons, texts};

const EMERALD: Item = Item::named("minecraft:emerald");
const IRON: Item = Item::named("minecraft:iron_ingot");

/// A trade: what the player gives, and what for.
struct Trade {
    button: Button,
    gives: (Item, u32),
    gets: (Item, u32),
}

/// Add more here, and their buttons in mod.toml.
static TRADES: [Trade; 4] = [
    Trade {
        button: buttons::BREAD,
        gives: (EMERALD, 1),
        gets: (Item::named("minecraft:bread"), 8),
    },
    Trade {
        button: buttons::TORCHES,
        gives: (EMERALD, 1),
        gets: (Item::named("minecraft:torch"), 16),
    },
    Trade {
        button: buttons::APPLE,
        gives: (EMERALD, 5),
        gets: (Item::named("minecraft:golden_apple"), 1),
    },
    Trade {
        button: buttons::SELL,
        gives: (IRON, 8),
        gets: (EMERALD, 1),
    },
];

struct Shop;

fn open(player: &Player) {
    let money = format!("Emeralds: {}", player.count(&EMERALD));
    // It fails only for players who have left.
    let _ = player.open_screen(&screens::SHOP, &[(&texts::MONEY, &money)]);
}

impl Mod for Shop {
    fn start() -> Self {
        Self
    }

    fn command_used(&mut self, used: CommandUse) {
        open(&used.player);
    }

    fn button_pressed(&mut self, pressed: ButtonPress) {
        let player = &pressed.player;
        let Some(trade) = TRADES.iter().find(|trade| trade.button == pressed.button) else {
            return;
        };
        let (given, price) = &trade.gives;
        let (got, count) = &trade.gets;
        if player.take(given, *price).is_err() {
            player.show(&format!("That takes {price} of {given}"));
        } else if let Err(error) = player.give(got, *count) {
            player.say(&format!("The shop is out of order: {error}"));
        }
        // Shows how much is left.
        open(player);
    }
}

register!(Shop);

#[cfg(test)]
mod tests {
    use kubers_mod::testing::Game;

    use super::*;

    #[test]
    fn emeralds_buy_bread() {
        let mut game = Game::<Shop>::new();
        let bread = Item::named("minecraft:bread");
        assert_eq!(game.player().give(&EMERALD, 1), Ok(()));
        game.use_command("shop");
        assert_eq!(game.opened(), ["shop"]);
        assert_eq!(game.shown(), ["Emeralds: 1"]);

        game.press(&buttons::BREAD, None);
        assert_eq!(game.player().count(&bread), 8);
        assert_eq!(game.player().count(&EMERALD), 0);

        // Nothing comes of nothing.
        game.press(&buttons::BREAD, None);
        assert_eq!(game.player().count(&bread), 8);
    }
}
