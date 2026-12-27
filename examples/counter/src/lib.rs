//! A block that counts how often it is used, and says what it stands on.

use kubers_mod::prelude::*;

#[block(
    name(en_us = "Counter", pt_br = "Contador"),
    hardness = 1,
    light = 7,
    sound = Wood
)]
struct Counter {
    /// Each block has its own. They are kept with the world, and when a new version
    /// of the mod takes over.
    clicks: u32,
}

impl BlockEvents for Counter {
    fn used(&mut self, e: &Used) -> Action {
        self.clicks += 1;
        let below = e.place.offset(0, -1, 0).block();
        let below = below.map_or("nothing".to_owned(), |block| block.to_string());
        let text = format!("{} clicks, standing on {below}", self.clicks);
        e.player.say(&text);
        Action::Done
    }
}

#[kubers_mod::main]
fn start(game: &mut Registry) {
    game.block::<Counter>();
}
