//! A block that counts how often it is used, and says what it stands on.

use kubers_mod::{BlockUse, Mod, register, say};

struct Counter {
    clicks: u32,
}

impl Mod for Counter {
    fn start() -> Self {
        Self { clicks: 0 }
    }

    fn block_used(&mut self, used: BlockUse) -> bool {
        self.clicks += 1;
        let below = used.place.offset(0, -1, 0).block();
        let below = below.as_deref().unwrap_or("nothing");
        say(&format!("{} clicks, standing on {below}", self.clicks));
        true
    }
}

register!(Counter);
