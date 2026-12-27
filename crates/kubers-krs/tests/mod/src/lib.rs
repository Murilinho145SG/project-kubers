//! Does something else at every height, for the tests to try.

use kubers_mod::{BlockUse, Mod, SetBlockError, log, register, say};

struct Tryout {
    uses: u32,
}

impl Mod for Tryout {
    fn start() -> Self {
        log("started");
        Self { uses: 0 }
    }

    fn save(&self) -> Vec<u8> {
        format!("{} uses", self.uses).into_bytes()
    }

    fn load(&mut self, saved: &[u8]) {
        let saved = str::from_utf8(saved).expect("no text");
        let (uses, _) = saved.split_once(' ').expect("no uses");
        self.uses = uses.parse().expect("no number");
    }

    fn block_used(&mut self, used: BlockUse) -> bool {
        self.uses += 1;
        let place = used.place;
        match place.y {
            0 => say(&format!("use {} of {:?}", self.uses, place.block())),
            1 => {
                assert_eq!(place.set_block("minecraft:stone"), Ok(()));
                let unknown = place.set_block("no such");
                assert_eq!(unknown, Err(SetBlockError::UnknownBlock));
            }
            2 => panic!("on purpose"),
            3 => {
                let mut number = 1_u32;
                while number != 0 {
                    number = number.rotate_left(1);
                }
            }
            _ => return false,
        }
        true
    }
}

register!(Tryout);
