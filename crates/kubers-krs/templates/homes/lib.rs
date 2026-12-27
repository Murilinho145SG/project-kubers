//! Homes that players go back to, with commands. This mod adds no blocks and no
//! items, so players of a server do not need it.

use std::collections::BTreeMap;

use kubers_mod::kit::{Cooldowns, Paint};
use kubers_mod::prelude::*;
use kubers_mod::{announce, dimension};
use serde::{Deserialize, Serialize};

/// How many each player may have.
const MOST: usize = 5;

/// In seconds.
const WAIT: u32 = 10;

#[derive(Serialize, Deserialize)]
struct Home {
    place: Place,
    dimension: String,
}

/// Kept with the world, and when a new version of the mod takes over.
static HOMES: Saved<BTreeMap<Player, BTreeMap<String, Home>>> = Saved::new("homes");
static WAITS: Saved<Cooldowns<Player>> = Saved::new("waits");

/// `/home` alone is the one called home.
fn name_of(e: &Command) -> String {
    match e.words.trim() {
        "" => "home".to_owned(),
        name => name.to_owned(),
    }
}

/// What a command gives is said to who used it, and an `Err` in red.
fn set_home(e: &mut Command) -> Result<String, String> {
    let name = name_of(e);
    let place = e.player.place().ok_or("You are nowhere")?;
    let mut homes = HOMES.get();
    let homes = homes.entry(e.player.clone()).or_default();
    if homes.len() >= MOST && !homes.contains_key(&name) {
        return Err(format!("You have {MOST} homes already"));
    }
    let done = format!("Your home {} is here now", name.yellow());
    let dimension = dimension();
    homes.insert(name, Home { place, dimension });
    Ok(done)
}

fn go_home(e: &mut Command) -> Result<String, String> {
    let name = name_of(e);
    let homes = HOMES.get();
    let home = homes.get(&e.player).and_then(|homes| homes.get(&name));
    let home = home.ok_or_else(|| format!("You have no home {}", name.yellow()))?;
    if home.dimension != dimension() {
        return Err(format!("That one is in {}", home.dimension));
    }
    WAITS
        .get()
        .try_use(e.player.clone(), WAIT)
        .map_err(|left| format!("Wait another {left} seconds"))?;
    e.player
        .teleport(home.place)
        .and_then(|()| home.place.play_sound(sounds::ENTITY_ENDERMAN_TELEPORT))
        .map_err(|error| error.to_string())?;
    Ok(format!("Welcome to {}", name.yellow()))
}

fn list_homes(e: &mut Command) -> String {
    let homes = HOMES.get();
    let names = homes.get(&e.player).into_iter().flat_map(BTreeMap::keys);
    let names: Vec<_> = names.map(|name| name.yellow()).collect();
    if names.is_empty() {
        "You have no homes: make one with /sethome".to_owned()
    } else {
        format!("Your homes: {}", names.join(", "))
    }
}

fn clear_homes(_: &mut Command) {
    HOMES.get().clear();
    announce("All homes are gone");
}

fn welcome(e: &mut Joined) {
    if !HOMES.get().contains_key(&e.player) {
        let home = "/home".yellow();
        e.player
            .say(&format!("{home} brings you back where you wrote /sethome"));
    }
}

/// Where the mod starts: says all that it adds to the game.
#[kubers_mod::main]
fn start(game: &mut Registry) {
    game.command("sethome", set_home);
    game.command("home", go_home);
    game.command("homes", list_homes);
    game.command("clearhomes", clear_homes).operators_only();
    game.on(welcome);
}

#[cfg(test)]
mod tests {
    use kubers_mod::testing::Game;

    use super::*;

    const HERE: Place = Place { x: 5, y: 70, z: 5 };
    const THERE: Place = Place {
        x: 900,
        y: 30,
        z: 0,
    };

    #[test]
    fn players_get_back_home() {
        let mut game = Game::new(start);
        game.move_player(Some(HERE));
        game.use_command("/sethome mine");
        game.reopen();

        game.move_player(Some(THERE));
        game.use_command("/home mine");
        assert_eq!(game.player().place(), Some(HERE));

        // Not again right away.
        game.move_player(Some(THERE));
        game.use_command("/home mine");
        assert_eq!(game.player().place(), Some(THERE));
        game.pass(WAIT * 20);
        game.use_command("/home mine");
        assert_eq!(game.player().place(), Some(HERE));
    }

    #[test]
    fn a_home_in_another_world_is_not_mistaken_for_one_here() {
        let mut game = Game::new(start);
        game.move_player(Some(HERE));
        game.travel("minecraft:the_nether");
        game.use_command("/sethome");
        game.travel("minecraft:overworld");
        game.move_player(Some(THERE));
        game.use_command("/home");
        assert_eq!(game.player().place(), Some(THERE));
    }

    #[test]
    fn there_are_only_so_many_homes() {
        let mut game = Game::new(start);
        for number in 0..=MOST {
            game.use_command(&format!("/sethome {number}"));
        }
        let said = game.said();
        assert!(said.last().is_some_and(|last| last.contains("already")));
    }
}
