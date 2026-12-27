//! Homes that players go back to, with commands. This mod adds no blocks and no
//! items, so players of a server do not need it.

use std::collections::BTreeMap;

use kubers_mod::kit::{Cooldowns, Paint};
use kubers_mod::{CommandUse, Mod, Place, Player, announce, dimension, recall, register, remember};
use serde::{Deserialize, Serialize};

/// How many each player may have.
const MOST: usize = 5;

/// In seconds.
const WAIT: u32 = 10;

/// What the mod remembers.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Homes {
    homes: BTreeMap<Player, BTreeMap<String, Home>>,
    waits: Cooldowns<Player>,
}

#[derive(Serialize, Deserialize)]
struct Home {
    place: Place,
    dimension: String,
}

impl Homes {
    fn set(&mut self, player: &Player, name: &str) -> Result<String, String> {
        let place = player.place().ok_or("You are nowhere")?;
        let homes = self.homes.entry(player.clone()).or_default();
        if homes.len() >= MOST && !homes.contains_key(name) {
            return Err(format!("You have {MOST} homes already"));
        }
        let dimension = dimension();
        homes.insert(name.to_owned(), Home { place, dimension });
        Ok(format!("Your home {} is here now", name.yellow()))
    }

    fn go(&mut self, player: &Player, name: &str) -> Result<String, String> {
        let home = self.homes.get(player).and_then(|homes| homes.get(name));
        let home = home.ok_or_else(|| format!("You have no home {}", name.yellow()))?;
        if home.dimension != dimension() {
            return Err(format!("That one is in {}", home.dimension));
        }
        self.waits
            .try_use(player.clone(), WAIT)
            .map_err(|left| format!("Wait another {left} seconds"))?;
        player
            .teleport(home.place)
            .map_err(|error| error.to_string())?;
        // Nothing is lost without the sound.
        let _ = home.place.play_sound("minecraft:entity.enderman.teleport");
        Ok(format!("Welcome to {}", name.yellow()))
    }

    fn list(&self, player: &Player) -> String {
        let names = self.homes.get(player).into_iter().flat_map(BTreeMap::keys);
        let names: Vec<_> = names.map(|name| name.yellow()).collect();
        if names.is_empty() {
            "You have no homes: make one with /sethome".to_owned()
        } else {
            format!("Your homes: {}", names.join(", "))
        }
    }
}

impl Mod for Homes {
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

    fn command_used(&mut self, used: CommandUse) {
        let CommandUse {
            command,
            words,
            player,
            ..
        } = used;
        // `/home` alone is the one called home.
        let name = match words.trim() {
            "" => "home",
            name => name,
        };
        let answer = match command.as_str() {
            "sethome" => self.set(&player, name),
            "home" => self.go(&player, name),
            "homes" => Ok(self.list(&player)),
            "clearhomes" => {
                self.homes.clear();
                announce("All homes are gone");
                return;
            }
            _ => return,
        };
        match answer {
            Ok(done) => player.say(&done),
            Err(why_not) => player.say(&why_not.red()),
        }
    }

    fn player_joined(&mut self, player: Player) {
        if !self.homes.contains_key(&player) {
            player.say(&format!(
                "{} brings you back where you wrote /sethome",
                "/home".yellow()
            ));
        }
    }
}

register!(Homes);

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
        let mut game = Game::<Homes>::new();
        game.move_player(Some(HERE));
        game.use_command("sethome mine");
        game.reopen();

        game.move_player(Some(THERE));
        game.use_command("home mine");
        assert_eq!(game.player().place(), Some(HERE));

        // Not again right away.
        game.move_player(Some(THERE));
        game.use_command("home mine");
        assert_eq!(game.player().place(), Some(THERE));
        game.pass(WAIT * 20);
        game.use_command("home mine");
        assert_eq!(game.player().place(), Some(HERE));
    }

    #[test]
    fn a_home_in_another_world_is_not_mistaken_for_one_here() {
        let mut game = Game::<Homes>::new();
        game.move_player(Some(HERE));
        game.travel("minecraft:the_nether");
        game.use_command("sethome");
        game.travel("minecraft:overworld");
        game.move_player(Some(THERE));
        game.use_command("home");
        assert_eq!(game.player().place(), Some(THERE));
    }

    #[test]
    fn there_are_only_so_many_homes() {
        let mut game = Game::<Homes>::new();
        for number in 0..=MOST {
            game.use_command(&format!("sethome {number}"));
        }
        let said = game.said();
        assert!(said.last().is_some_and(|last| last.contains("already")));
    }
}
