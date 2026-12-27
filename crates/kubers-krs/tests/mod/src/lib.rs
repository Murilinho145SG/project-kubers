//! Does something else at every height, for the tests to try.

use kubers_mod::{
    Block, BlockBreak, BlockPlace, BlockStep, BlockTimer, BlockUpdate, BlockUse, CommandUse, Item,
    ItemEat, ItemUse, Look, MobKill, Mod, Place, Player, WorldError, announce, command, dimension, is_day,
    is_raining, log, now, players, random, register,
};

/// Everything else that a mod can call.
fn more(place: Place, player: &Player) {
    announce(&format!(
        "{} {} {} {} {:?} {:?} {:?}",
        now(),
        dimension(),
        is_day(),
        is_raining(),
        command("good"),
        command("bad"),
        players().iter().map(Player::name).collect::<Vec<_>>()
    ));
    announce(&format!(
        "{:?} {:?} {:?} {} {}",
        place.look(),
        place.front(),
        place.offset(-9, 0, 0).front(),
        place.is_powered(),
        place.light()
    ));
    assert_eq!(place.set_look(&Look::PLAIN), Ok(()));
    assert_eq!(place.break_block(true), Ok(()));
    let stick = Item::named("minecraft:stick");
    assert_eq!(place.drop_item(&stick, 9), Ok(()));
    assert_eq!(place.particles("minecraft:heart", 4), Ok(()));
    assert_eq!(place.explode(2.5), Ok(()));
    announce(&format!(
        "{} {} {}",
        player.is_sneaking(),
        player.is_creative(),
        player.health()
    ));
    player.title("Big", "small");
    assert_eq!(player.teleport(place), Ok(()));
    player.heal(1.5);
    player.hurt(-2.0);
    assert_eq!(player.effect("minecraft:speed", 30, 2), Ok(()));
    player.experience(11);
}

struct Tryout {
    uses: u32,
}

impl Mod for Tryout {
    fn start() -> Self {
        log("started");
        assert!((-3..4).contains(&random(-3..4)));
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
        let BlockUse { place, player, .. } = used;
        match place.y {
            0 => player.say(&format!("use {} of {:?}", self.uses, place.block())),
            1 => {
                assert_eq!(place.set_block(&Block::named("minecraft:stone")), Ok(()));
                let unknown = place.set_block(&Block::named("no such"));
                assert_eq!(unknown, Err(WorldError::UnknownName));
            }
            2 => panic!("on purpose"),
            3 => {
                let mut number = 1_u32;
                while number != 0 {
                    number = number.rotate_left(1);
                }
            }
            4 => {
                let stick = Item::named("minecraft:stick");
                player.show(&format!(
                    "{} at {:?} holds {:?} of {}",
                    player.name(),
                    player.place(),
                    player.held(),
                    player.count(&stick)
                ));
                assert_eq!(player.give(&stick, 3), Ok(()));
                assert_eq!(player.take(&stick, u32::MAX), Err(WorldError::NotEnough));
                assert_eq!(place.wake_after(20), Err(WorldError::NotYours));
                assert_eq!(place.play_sound("a:bell"), Ok(()));
            }
            5 => more(place, &player),
            _ => return false,
        }
        true
    }

    fn item_eaten(&mut self, eaten: ItemEat) {
        announce(&format!("{} ate {}", eaten.player.name(), eaten.item));
    }

    fn block_stepped_on(&mut self, stepped: BlockStep) {
        announce(&format!("{} on {}", stepped.player.name(), stepped.block));
    }

    fn block_updated(&mut self, updated: BlockUpdate) {
        announce(&format!("{} updated at {:?}", updated.block, updated.place));
    }

    fn command_used(&mut self, used: CommandUse) {
        announce(&format!("/{} with {:?}", used.command, used.words));
    }

    fn player_joined(&mut self, player: Player) {
        announce(&format!("hello {}", player.name()));
    }

    fn mob_killed(&mut self, killed: MobKill) {
        announce(&format!("{} killed {}", killed.player.name(), killed.mob));
    }

    fn every_second(&mut self) {
        announce("a second");
    }

    fn block_placed(&mut self, placed: BlockPlace) {
        announce(&format!("{} placed {}", placed.player.name(), placed.block));
    }

    fn block_broken(&mut self, broken: BlockBreak) {
        announce(&format!("broken at {:?}", broken.place));
    }

    fn block_timer(&mut self, timer: BlockTimer) {
        announce(&format!("{} woke at {:?}", timer.block, timer.place));
    }

    fn item_used(&mut self, used: ItemUse) -> bool {
        announce(&format!("{} on {:?}", used.item, used.place));
        used.place.is_some()
    }
}

register!(Tryout);
