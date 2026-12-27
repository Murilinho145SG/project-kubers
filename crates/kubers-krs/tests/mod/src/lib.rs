//! Does something else at every height, for the tests to try.

use kubers_mod::{
    Bar, Being, Block, BlockBreak, BlockPlace, BlockStep, BlockTimer, BlockUpdate, BlockUse,
    ButtonPress, ChatLine, CommandUse, ContentsChange, Direction, Fluid, Harm, HookAnswer,
    HookCall, Item, ItemEat, ItemHit, ItemMine, ItemUse, Look, MobDeath, MobHurt, MobKill, MobKind,
    MobSpawn, MobThink, MobUse, Mod, Place, Player, Screen, Slots, Tank, Text, Value, WorldError,
    announce, command, dimension, is_day, is_raining, log, now, players, random, register,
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

/// What blocks hold, and screens.
fn stores(place: Place, player: &Player) {
    let (ore, stick) = (Slots::named("ore"), Item::named("minecraft:stick"));
    announce(&format!("{:?}", place.contents(&ore)));
    assert_eq!(place.insert(&ore, &stick, 2), Err(WorldError::NoRoom));
    assert_eq!(place.extract(&ore, &stick, 2), Ok(()));
    assert_eq!((place.energy(), place.add_energy(9)), (Some(70), Ok(5)));
    assert_eq!(place.use_energy(8), Ok(()));
    assert_eq!(place.offer_item(Direction::Up, &stick, 7), Ok(5));
    let nothing = place.request_item(Direction::East, &stick, 7);
    assert_eq!(nothing, Err(WorldError::OutOfReach));
    assert_eq!(place.offer_energy(Direction::Down, 7), Ok(5));
    assert_eq!(place.set_bar(&Bar::named("fuel"), 1, 4), Ok(()));
    let status = Text::named("status");
    assert_eq!(place.set_text(&status, "Olá"), Ok(()));
    assert_eq!(player.open_block(place), Ok(()));
    assert_eq!(
        player.open_screen(&Screen::named("shop"), &[(&status, "hi")]),
        Ok(())
    );
}

/// Creatures.
fn mobs(place: Place, player: &Player) {
    let [imp, no_such] = ["tryout:imp", "no such"].map(MobKind::named);
    let all = place.mobs(2.5, None);
    let kinds: Vec<_> = all.iter().map(|mob| mob.kind().id()).collect();
    announce(&format!("{kinds:?}"));
    assert_eq!(place.summon(&imp), Err(WorldError::OutOfReach));
    assert_eq!(place.summon(&no_such), Err(WorldError::UnknownName));
    let pig = place
        .summon(&MobKind::named("minecraft:pig"))
        .expect("a pig");
    assert_eq!(pig, all[0]);
    announce(&format!("{:?} {}", pig.place(), pig.health()));
    let done = [
        pig.heal(1.0),
        pig.hurt(2.0),
        pig.effect("minecraft:glowing", 3, 1),
        pig.walk_to(place, 1.5),
        pig.teleport(place),
        pig.attack(player),
        pig.attack_mob(&all[1]),
        pig.calm(),
        pig.set_name("Bob"),
        pig.remove(),
    ];
    assert_eq!(done, [Ok(()); 10]);
    assert!(player.wears(&Item::named("tryout:hat")));
    assert!(!player.wears(&Item::named("tryout:rod")));
    player.wear_held(3);
}

/// Fluids, and a creature with a body of its own.
fn fluids(place: Place) {
    let (tank, lava) = (Tank::named("fuel"), Fluid::LAVA);
    announce(&format!("{:?}", place.fluid(&tank)));
    assert_eq!(place.add_fluid(&tank, &lava, 9), Ok(()));
    assert_eq!(place.use_fluid(&tank, &Fluid::WATER, 8), Ok(()));
    assert_eq!(place.offer_fluid(Direction::Up, &lava, 70), Ok(40));
    assert_eq!(place.request_fluid(Direction::Down, &lava, 60), Ok(40));
    let mob = &place.mobs(1.0, None)[0];
    assert_eq!(mob.play("wave"), Err(WorldError::UnknownName));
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
            6 => stores(place, &player),
            7 => mobs(place, &player),
            8 => fluids(place),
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

    fn button_pressed(&mut self, pressed: ButtonPress) {
        announce(&format!("{} at {:?}", pressed.button, pressed.place));
    }

    fn contents_changed(&mut self, changed: ContentsChange) {
        announce(&format!("{} has something else", changed.block));
    }

    fn mob_used(&mut self, used: MobUse) -> bool {
        announce(&format!("{} used", used.mob.kind()));
        false
    }

    fn mob_hurt(&mut self, hurt: MobHurt) {
        let by = hurt.by.as_ref().map(Player::name);
        announce(&format!("lost {} by {by:?}", hurt.half_hearts));
    }

    fn mob_died(&mut self, died: MobDeath) {
        announce(&format!("{} died at {}", died.mob.kind(), died.place.x));
    }

    fn mob_thinks(&mut self, thinks: MobThink) {
        announce(&format!("{} thinks", thinks.mob.kind()));
    }

    fn item_hit(&mut self, hit: ItemHit) {
        announce(&format!(
            "{} hit {} for {}",
            hit.item,
            hit.mob.kind(),
            hit.half_hearts
        ));
    }

    fn item_mined(&mut self, mined: ItemMine) {
        announce(&format!("{} mined {}", mined.item, mined.block));
    }

    fn may_break(&mut self, broken: BlockBreak) -> bool {
        broken.block.id() != "minecraft:bedrock"
    }

    fn may_place(&mut self, placed: BlockPlace) -> bool {
        placed.block.id() != "minecraft:tnt"
    }

    fn may_spawn(&mut self, spawn: MobSpawn) -> bool {
        spawn.kind.id() != "minecraft:bat"
    }

    fn hurting(&mut self, harm: Harm) -> f32 {
        match (&harm.whom, &harm.by) {
            (Being::Player(_), None) => harm.half_hearts / 2.0,
            _ => harm.half_hearts,
        }
    }

    fn chat(&mut self, line: ChatLine) -> Option<String> {
        (!line.text.is_empty()).then(|| format!("{} {}", line.text, line.player.name()))
    }

    fn hooked(&mut self, call: HookCall) -> HookAnswer {
        match call.hook.id() {
            "back" => HookAnswer::Take(call.takes.into_iter().rev().collect()),
            "more" => {
                let number = call.gives.as_ref().and_then(Value::whole);
                HookAnswer::Give((number.unwrap_or(0) + 1).into())
            }
            _ => HookAnswer::GoOn,
        }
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
