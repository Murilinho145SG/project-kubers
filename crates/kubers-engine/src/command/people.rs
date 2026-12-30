//! Commands about who is on the server, and about the server itself.

use std::sync::Arc;

use super::whom::{Takes, Whom};
use super::words::Words;
use super::{By, Command, Done, Fault, Runner, Source};
use crate::catalog::Catalog;
use crate::phrase::Phrase;
use crate::players::Player;

/// A command of this kind, by what there is to do.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Rule {
    MakeOperator(Whom),
    EndOperator(Whom),
    Kick(Whom, Option<String>),
    /// Says who plays, with their numbers or without.
    List(bool),
    Save,
    Stop,
}

pub(super) fn op(words: &mut Words<'_>, catalog: &Catalog) -> Result<Command, Fault> {
    let whom = Whom::read(words, Takes::Players, catalog)?;
    Ok(Command::Rule(Rule::MakeOperator(whom)))
}

pub(super) fn deop(words: &mut Words<'_>, catalog: &Catalog) -> Result<Command, Fault> {
    let whom = Whom::read(words, Takes::Players, catalog)?;
    Ok(Command::Rule(Rule::EndOperator(whom)))
}

pub(super) fn kick(words: &mut Words<'_>, catalog: &Catalog) -> Result<Command, Fault> {
    let whom = Whom::read(words, Takes::Players, catalog)?;
    let reason = words.has_more();
    let reason = reason.then(|| words.message().map(str::to_owned));
    Ok(Command::Rule(Rule::Kick(whom, reason.transpose()?)))
}

pub(super) fn list(words: &mut Words<'_>, _: &Catalog) -> Result<Command, Fault> {
    let has_uuids = words.one_of_or(&[("uuids", true)], false)?;
    Ok(Command::Rule(Rule::List(has_uuids)))
}

pub(super) fn save(words: &mut Words<'_>, _: &Catalog) -> Result<Command, Fault> {
    // All of it is safely there afterwards either way.
    words.one_of_or(&[("flush", ())], ())?;
    Ok(Command::Rule(Rule::Save))
}

impl Runner<'_> {
    pub(super) fn run_rule(&self, rule: &Rule, source: &Source) -> Result<Vec<Done>, Fault> {
        let shared = self.shared;
        match rule {
            Rule::MakeOperator(whom) => self.change_operators(whom, true, source),
            Rule::EndOperator(whom) => self.change_operators(whom, false, source),
            Rule::Kick(whom, reason) => {
                let reason = reason.as_ref().map_or_else(
                    || Phrase::own("multiplayer.disconnect.kicked", []),
                    Phrase::plain,
                );
                let kicked = whom.players(self, source)?.into_iter().map(|player| {
                    player.outbox.send(shared.goodbye(&reason));
                    player.outbox.close();
                    let with = [Phrase::plain(&player.name), reason.clone()];
                    Done::News(Phrase::own("commands.kick.success", with))
                });
                Ok(kicked.collect())
            }
            Rule::List(has_uuids) => {
                let mut names: Vec<_> = shared
                    .players
                    .all()
                    .iter()
                    .map(|player| match has_uuids {
                        true => format!("{} ({})", player.name, crate::people::dashed(player.uuid)),
                        false => player.name.clone(),
                    })
                    .collect();
                names.sort_unstable();
                let with = [
                    Phrase::number(names.len()),
                    Phrase::number(shared.settings.most_players),
                    Phrase::plain(names.join(", ")),
                ];
                Ok(vec![Done::Answer(Phrase::own(
                    "commands.list.players",
                    with,
                ))])
            }
            // It would wait for the mod, which waits for this.
            Rule::Save if matches!(self.by, By::Mod) => Err(Fault::missing("save-all for mods")),
            Rule::Save => {
                shared
                    .save()
                    .map_err(|error| Fault::new(error.to_string()))?;
                Ok(vec![Done::News(Phrase::own("commands.save.success", []))])
            }
            Rule::Stop => {
                shared.ending.notify_one();
                Ok(vec![Done::News(Phrase::own("commands.stop.stopping", []))])
            }
        }
    }

    /// Whom that is about, also those who do not play now.
    fn known(&self, whom: &Whom, source: &Source) -> Result<Vec<(u128, String)>, Fault> {
        let known = |player: Arc<Player>| (player.uuid, player.name.clone());
        match (whom.players(self, source), whom.named()) {
            (Ok(players), _) => Ok(players.into_iter().map(known).collect()),
            (Err(_), Some(name)) if kubers_core::is_player_name(name) => {
                Ok(vec![(kubers_core::offline_uuid(name), name.to_owned())])
            }
            (Err(fault), _) => Err(fault),
        }
    }

    fn change_operators(
        &self,
        whom: &Whom,
        is_one: bool,
        source: &Source,
    ) -> Result<Vec<Done>, Fault> {
        let (shared, note) = (self.shared, self.shared.settings.note);
        let mut done = Vec::new();
        for (uuid, name) in self.known(whom, source)? {
            let changed = if is_one {
                shared.operators.add(uuid, &name)
            } else {
                shared.operators.remove(uuid)
            };
            let fault = |error| Fault::new(format!("The operators cannot be written: {error}"));
            if !changed.map_err(fault)? {
                continue;
            }
            if let Some(player) = shared.players.find(uuid) {
                shared.tell_rights(&player.outbox, uuid);
            }
            let which = if is_one {
                // Until the engine asks Mojang, a name is all that tells players apart.
                note(&format!(
                    "whoever comes in under the name {name} is an operator now, for this engine asks nobody who they are"
                ));
                "commands.op.success"
            } else {
                "commands.deop.success"
            };
            done.push(Done::News(Phrase::own(which, [Phrase::plain(name)])));
        }
        if done.is_empty() {
            return Err(Fault::new(if is_one {
                "Nothing changed. The player already is an operator"
            } else {
                "Nothing changed. The player is not an operator"
            }));
        }
        Ok(done)
    }
}
