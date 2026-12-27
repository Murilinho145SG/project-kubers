//! Does something else at every height, for the tests to try.

use kubers_mod::prelude::*;
use kubers_mod::{announce, command, dimension, is_day, is_raining, log, now, players, random};

const STICK: Item = Item::named("minecraft:stick");

/// How often any box was used.
static USES: Saved<u32> = Saved::new("uses");

#[block(id = "box")]
struct Crate {
    #[slot(at = (8, 20))]
    ore: Slot,
    #[tank(at = (30, 20), holds = 1000)]
    tank: Tank,
    #[energy(holds = 100)]
    energy: Energy,
    #[bar(at = (60, 20))]
    fuel: Bar,
    #[label(at = (80, 20))]
    status: Label,
    #[button(at = (80, 40), name = "Go")]
    go: Button,
    #[look]
    lit: Look,
    /// How often this one was used.
    uses: u32,
}

#[screen(title = "Shop")]
struct Shop {
    #[label(at = (8, 20))]
    status: Label,
    #[button(at = (8, 40), name = "Buy")]
    buy: Button,
}

#[block(ticks = 7)]
struct Clock;

#[item]
struct Rod;

#[material(id = "tin", durability = 9, armor(helmet = 1))]
struct OfTin;

#[item(armor = Helmet, material = OfTin)]
struct Hat;

#[item(food(hunger = 1))]
struct Pie;

#[mob(animal, body = Pig)]
struct Imp {
    uses: u32,
}

/// Everything else that a mod can call.
fn more(place: Place, player: &Player) {
    assert!((-3..4).contains(&random(-3..4)));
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
        "{:?} {:?} {} {}",
        place.front(),
        place.offset(-9, 0, 0).front(),
        place.is_powered(),
        place.light()
    ));
    assert_eq!(place.break_block(true), Ok(()));
    assert_eq!(place.drop_item(STICK, 9), Ok(()));
    assert_eq!(place.particles(particles::HEART, 4), Ok(()));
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
    assert_eq!(player.effect(effects::SPEED, 30, 2), Ok(()));
    player.experience(11);
}

impl Crate {
    /// What blocks hold, and screens.
    fn stores(&self, place: Place, player: &Player) {
        announce(&format!("{:?}", self.ore.contents()));
        assert_eq!(self.ore.add(STICK, 2), Err(WorldError::NoRoom));
        assert_eq!(self.ore.take(STICK, 2), Ok(()));
        assert_eq!((self.energy.amount(), self.energy.add(9)), (70, 5));
        assert_eq!(self.energy.take(8), Ok(()));
        assert_eq!(place.offer_item(Direction::Up, STICK, 7), Ok(5));
        let nothing = place.request_item(Direction::East, STICK, 7);
        assert_eq!(nothing, Err(WorldError::OutOfReach));
        assert_eq!(place.offer_energy(Direction::Down, 7), Ok(5));
        self.fuel.set(1, 4);
        self.status.set("Olá");
        assert_eq!(player.open_block(place), Ok(()));
        assert_eq!(Shop::open(player, |shop| shop.status.set("hi")), Ok(()));
        assert!(self.lit.is_shown());
        self.lit.hide();
    }

    /// Fluids, and a creature with a body of its own.
    fn fluids(&self, place: Place) {
        announce(&format!("{:?}", self.tank.content()));
        assert_eq!(self.tank.add(fluids::LAVA, 9), Ok(()));
        assert_eq!(self.tank.take(fluids::WATER, 8), Ok(()));
        let offered = place.offer_fluid(Direction::Up, fluids::LAVA, 70);
        assert_eq!(offered, Ok(40));
        let got = place.request_fluid(Direction::Down, fluids::LAVA, 60);
        assert_eq!(got, Ok(40));
        let mob = &place.mobs(1.0, None)[0];
        assert_eq!(mob.play("wave"), Err(WorldError::UnknownName));
    }
}

/// Creatures.
fn mobs(place: Place, player: &Player) {
    let all = place.mobs(2.5, None);
    let kinds: Vec<_> = all.iter().map(|mob| mob.kind().id()).collect();
    announce(&format!("{kinds:?}"));
    assert_eq!(place.summon(Imp::MOB), Err(WorldError::OutOfReach));
    let no_such = place.summon(MobKind::named("no such"));
    assert_eq!(no_such, Err(WorldError::UnknownName));
    let pig = place.summon(mobs::PIG).expect("a pig");
    assert_eq!(pig, all[0]);
    announce(&format!("{:?} {}", pig.place(), pig.health()));
    let done = [
        pig.heal(1.0),
        pig.hurt(2.0),
        pig.effect(effects::GLOWING, 3, 1),
        pig.walk_to(place, 1.5),
        pig.teleport(place),
        pig.attack(player),
        pig.attack_mob(&all[1]),
        pig.calm(),
        pig.set_name("Bob"),
        pig.remove(),
    ];
    assert_eq!(done, [Ok(()); 10]);
    assert!(player.wears(Hat));
    assert!(!player.wears(Rod));
    player.wear_held(3);
}

impl BlockEvents for Crate {
    fn used(&mut self, e: &Used) -> Action {
        *USES.get() += 1;
        self.uses += 1;
        let Used { place, player, .. } = e;
        match place.y {
            0 => {
                let (uses, all) = (self.uses, *USES.get());
                player.say(&format!("use {uses}, {all} in all, of {:?}", place.block()));
            }
            1 => {
                assert_eq!(place.set_block(blocks::STONE), Ok(()));
                let unknown = place.set_block(Block::named("no such"));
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
                player.show(&format!(
                    "{} at {:?} holds {:?} of {}",
                    player.name(),
                    player.place(),
                    player.held(),
                    player.count(STICK)
                ));
                assert_eq!(player.give(STICK, 3), Ok(()));
                assert_eq!(player.take(STICK, u32::MAX), Err(WorldError::NotEnough));
                assert_eq!(place.wake_after(20), Err(WorldError::NotYours));
                assert_eq!(place.play_sound(Sound::named("a:bell")), Ok(()));
            }
            5 => more(*place, player),
            6 => self.stores(*place, player),
            7 => mobs(*place, player),
            8 => self.fluids(*place),
            10 => return Action::OpenScreen,
            _ => return Action::Pass,
        }
        Action::Done
    }

    fn placed(&mut self, e: &Placed) -> Result {
        announce(&format!("{} placed a box", e.player.name()));
        Ok(())
    }

    fn broken(&mut self, e: &Broken) -> Result {
        announce(&format!("broken at {:?}", e.place));
        Err(WorldError::NoRoom)
    }

    fn stepped(&mut self, e: &Stepped) -> Result {
        announce(&format!("{} on a box", e.player.name()));
        Ok(())
    }

    fn updated(&mut self, e: &Updated) -> Result {
        announce(&format!("updated at {:?}", e.place));
        Ok(())
    }

    fn changed(&mut self, _: &Changed) -> Result {
        announce("a box has something else");
        Ok(())
    }

    fn pressed(&mut self, e: &Pressed) -> Result {
        announce(&format!("go: {}", e.button == self.go));
        Ok(())
    }
}

impl BlockEvents for Clock {
    fn tick(&mut self, e: &Tick) -> Result {
        announce(&format!("woke at {:?}", e.place));
        Ok(())
    }
}

impl ScreenEvents for Shop {
    fn pressed(&mut self, e: &Pressed) -> Result {
        announce(&format!("buy: {}", e.button == self.buy));
        Ok(())
    }
}

impl ItemEvents for Rod {
    fn used(&mut self, e: &ItemUsed) -> Action {
        announce(&format!("rod on {:?}", e.place));
        if e.place.is_some() {
            Action::Done
        } else {
            Action::Pass
        }
    }

    fn hit(&mut self, e: &Hit) -> Result {
        announce(&format!("rod hit {} for {}", e.mob.kind(), e.half_hearts));
        Ok(())
    }

    fn mined(&mut self, e: &Mined) -> Result {
        announce(&format!("rod mined {}", e.block));
        Ok(())
    }
}

impl ItemEvents for Pie {
    fn eaten(&mut self, e: &Eaten) -> Result {
        announce(&format!("{} ate a pie", e.player.name()));
        Ok(())
    }
}

impl MobEvents for Imp {
    fn used(&mut self, _: &MobUsed) -> Action {
        self.uses += 1;
        announce(&format!("imp used {} times", self.uses));
        Action::Pass
    }

    fn hurt(&mut self, e: &MobHurt) -> Result {
        let by = e.by.as_ref().map(Player::name);
        announce(&format!("lost {} by {by:?}", e.half_hearts));
        Ok(())
    }

    fn died(&mut self, e: &Died) -> Result {
        announce(&format!("died at {} after {}", e.place.x, self.uses));
        Ok(())
    }

    fn think(&mut self, e: &Think) -> Result {
        announce(&format!("{} thinks", e.mob.kind()));
        Ok(())
    }
}

fn halve(e: &mut Hurt) {
    if matches!((&e.whom, &e.by), (Being::Player(_), None)) {
        e.half_hearts /= 2.0;
    }
}

fn sign(e: &mut Chat) {
    if e.text.is_empty() {
        e.cancel();
    } else {
        e.text = format!("{} {}", e.text, e.player.name());
    }
}

fn count_on(call: &mut HookCall) {
    let number = match call.gives {
        Some(Value::Whole(number)) => number,
        _ => 0,
    };
    call.give(number + 1);
}

#[kubers_mod::main]
fn start(game: &mut Registry) {
    log("started");
    game.block::<Crate>();
    game.block::<Clock>();
    game.item::<Rod>();
    game.item::<Hat>();
    game.item::<Pie>();
    game.mob::<Imp>();
    game.screen::<Shop>();
    game.command("home", |e: &mut Command| {
        format!("/home with {:?}", e.words)
    });
    game.command("fail", |_: &mut Command| Err::<(), _>("no luck"));
    game.on(|e: &mut Joined| announce(&format!("hello {}", e.player.name())));
    game.on(|e: &mut Killed| {
        announce(&format!("{} killed {}", e.player.name(), e.mob));
    });
    game.on(|_: &mut EverySecond| announce("a second"));
    game.on(|e: &mut Breaking| {
        if e.block == blocks::BEDROCK {
            e.cancel();
        }
    });
    game.on(|e: &mut Placing| {
        if e.block == blocks::TNT {
            e.cancel();
        }
    });
    game.on(|e: &mut Spawning| {
        if e.kind == mobs::BAT {
            e.cancel();
        }
    });
    game.on(halve);
    game.on(sign);
    game.hook("a.Thing", "back", |call| call.takes.reverse());
    game.hook("a.Thing", "more", count_on).at_end();
    game.hook("a.Thing", "none", |_| ());
}
