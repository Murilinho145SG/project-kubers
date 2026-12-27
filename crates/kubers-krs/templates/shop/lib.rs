//! A shop: `/shop` opens a screen with buttons, which trade emeralds for things.

use kubers_mod::prelude::*;

/// A screen that belongs to no block. A button with an item shows that, and its name
/// when players point at it.
#[screen(
    title(en_us = "Shop", pt_br = "Loja"),
    inventory = true, // shows what the player carries below
)]
struct Shop {
    #[label(at = (8, 20), color = 0x1F7A1F)]
    money: Label,
    #[button(at = (8, 34), item = items::BREAD,
        name(en_us = "8 bread for 1 emerald", pt_br = "8 pães por 1 esmeralda"))]
    bread: Button,
    #[button(at = (32, 34), item = items::TORCH,
        name(en_us = "16 torches for 1 emerald", pt_br = "16 tochas por 1 esmeralda"))]
    torches: Button,
    #[button(at = (56, 34), item = items::GOLDEN_APPLE,
        name(en_us = "A golden apple for 5 emeralds", pt_br = "Uma maçã dourada por 5 esmeraldas"))]
    apple: Button,
    #[button(at = (98, 34), size = (70, 20), name(en_us = "Sell iron", pt_br = "Vender ferro"))]
    sell: Button,
}

/// So many of an item.
type Much = (Item, u32);

impl Shop {
    /// What the player gives for a button, and what they get.
    fn trade(&self, button: &Button) -> Option<(Much, Much)> {
        Some(if *button == self.bread {
            ((items::EMERALD, 1), (items::BREAD, 8))
        } else if *button == self.torches {
            ((items::EMERALD, 1), (items::TORCH, 16))
        } else if *button == self.apple {
            ((items::EMERALD, 5), (items::GOLDEN_APPLE, 1))
        } else if *button == self.sell {
            ((items::IRON_INGOT, 8), (items::EMERALD, 1))
        } else {
            return None;
        })
    }
}

fn show(player: &Player) -> Result {
    let money = player.count(items::EMERALD);
    Shop::open(player, |shop| shop.money.set(format!("Emeralds: {money}")))
}

impl ScreenEvents for Shop {
    fn pressed(&mut self, e: &Pressed) -> Result {
        let Some(((given, price), (got, count))) = self.trade(&e.button) else {
            return Ok(());
        };
        if e.player.take(&given, price).is_ok() {
            e.player.give(got, count)?;
        } else {
            e.player.show(&format!("That takes {price} of {given}"));
        }
        // Shows how much is left.
        show(&e.player)
    }
}

/// Where the mod starts: says all that it adds to the game.
#[kubers_mod::main]
fn start(game: &mut Registry) {
    game.screen::<Shop>();
    game.command("shop", |e| show(&e.player));
}

#[cfg(test)]
mod tests {
    use kubers_mod::testing::Game;

    use super::*;

    #[test]
    fn emeralds_buy_bread() {
        let mut game = Game::new(start);
        assert_eq!(game.player().give(items::EMERALD, 1), Ok(()));
        game.use_command("/shop");
        assert_eq!(game.opened(), ["shop"]);
        assert_eq!(game.shown(), ["Emeralds: 1"]);

        game.press_on::<Shop>("bread");
        assert_eq!(game.player().count(items::BREAD), 8);
        assert_eq!(game.player().count(items::EMERALD), 0);

        // Nothing comes of nothing.
        game.press_on::<Shop>("bread");
        assert_eq!(game.player().count(items::BREAD), 8);
    }
}
