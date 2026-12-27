//! A block that counts how often it is used, and says what it stands on.

use kubers_mod::{BlockUse, Mod, recall, register, remember};
use serde::{Deserialize, Serialize};

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Counter {
    clicks: u32,
}

impl Mod for Counter {
    fn start() -> Self {
        Self::default()
    }

    // Kept with the world, and when a new version of the mod takes over.
    fn save(&self) -> Vec<u8> {
        remember(self)
    }

    fn load(&mut self, saved: &[u8]) {
        *self = recall(saved);
    }

    fn block_used(&mut self, used: BlockUse) -> bool {
        self.clicks += 1;
        let below = used.place.offset(0, -1, 0).block();
        let below = below.map_or("nothing".to_owned(), |block| block.to_string());
        let text = format!("{} clicks, standing on {below}", self.clicks);
        used.player.say(&text);
        true
    }
}

register!(Counter);
