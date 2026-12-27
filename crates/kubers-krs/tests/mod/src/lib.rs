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
