//! Which commands there are, by what the game says of itself. Games are told of
//! those that their player may use, and then help with writing them.

use std::collections::{BTreeMap, HashMap};

use std::slice::from_ref;

use serde::Deserialize;

use super::read::{COMMANDS, LACKING};
use crate::bytes::Put;
use crate::catalog::Catalog;
use crate::frame::{Frames, frame, packet};
use crate::operators::{BUILDER, OWNER};
use crate::server::Shared;

/// The game's own commands.
#[derive(Debug, Deserialize)]
pub(crate) struct Rules {
    children: BTreeMap<String, Node>,
}

#[derive(Debug, Clone, Default, Deserialize)]
struct Node {
    #[serde(default)]
    children: BTreeMap<String, Node>,
    /// Whether a command can end here.
    #[serde(default)]
    executable: bool,
    /// What is to be written here, unless it is the very name of the node.
    parser: Option<String>,
    #[serde(default)]
    properties: Properties,
    /// Where it goes on.
    redirect: Option<Vec<String>>,
    permissions: Option<Permissions>,
}

#[derive(Debug, Clone, Default, Deserialize)]
struct Properties {
    registry: Option<String>,
    #[serde(rename = "type")]
    kind: Option<String>,
    amount: Option<String>,
    min: Option<f64>,
    max: Option<f64>,
}

#[derive(Debug, Clone, Deserialize)]
struct Permissions {
    permission: Option<Permission>,
}

#[derive(Debug, Clone, Deserialize)]
struct Permission {
    level: Option<String>,
}

impl Node {
    /// What someone has to be to use it.
    fn level(&self) -> u8 {
        let Some(asked) = &self.permissions else {
            return 0;
        };
        let level = asked.permission.as_ref().and_then(|it| it.level.as_deref());
        match level {
            Some("moderators") => 1,
            Some("gamemasters") => 2,
            Some("admins") => 3,
            // The owner may do what is not understood.
            _ => OWNER,
        }
    }
}

impl Rules {
    /// What someone has to be to use a command, if the game has it.
    pub(super) fn level(&self, name: &str) -> Option<u8> {
        self.children.get(name).map(Node::level)
    }
}

/// The nodes as they are sent, each with the numbers of others.
#[derive(Default)]
struct Tree<'a> {
    nodes: Vec<(&'a str, &'a Node, Vec<usize>)>,
    /// The number of each by the way that leads to it.
    ways: HashMap<Vec<String>, usize>,
}

impl<'a> Tree<'a> {
    fn add(&mut self, way: &[String], name: &'a str, node: &'a Node) -> usize {
        let number = self.nodes.len();
        self.nodes.push((name, node, Vec::new()));
        let command = way.get(1).map(String::as_str);
        let lacks = |name: &str| {
            let is_it = |(of, all): &(&str, &[&str])| Some(*of) == command && all.contains(&name);
            LACKING.iter().any(is_it)
        };
        for (name, child) in &node.children {
            if !lacks(name) {
                let way = [way, from_ref(name)].concat();
                let child = self.add(&way, name, child);
                self.nodes[number].2.push(child);
            }
        }
        self.ways.insert(way[1..].to_vec(), number);
        number
    }

    fn put(&self, catalog: &Catalog) -> Option<Frames> {
        const NAME: u8 = 1;
        const ARGUMENT: u8 = 2;
        const CAN_END: u8 = 4;
        const GOES_ON: u8 = 8;
        const FOR_FEW: u8 = 32;
        let mut packet = packet(catalog.numbers.play_to.commands);
        packet.count(self.nodes.len());
        for (number, (name, node, children)) in self.nodes.iter().enumerate() {
            let goes_on = match &node.redirect {
                Some(way) => self.ways.get(way).copied(),
                // The game writes nothing for those that go back to the beginning.
                None if children.is_empty() && !node.executable && number > 0 => Some(0),
                None => None,
            };
            let kind = match &node.parser {
                _ if number == 0 => 0,
                Some(_) => ARGUMENT,
                None => NAME,
            };
            let flags = [
                (node.executable, CAN_END),
                (goes_on.is_some(), GOES_ON),
                (node.level() > 0, FOR_FEW),
            ];
            let flags = flags.iter().filter(|(is_so, _)| *is_so);
            packet.byte(kind + flags.map(|(_, flag)| flag).sum::<u8>());
            packet.count(children.len());
            for child in children {
                packet.count(*child);
            }
            if let Some(there) = goes_on {
                packet.count(there);
            }
            if number > 0 {
                packet.string(name);
            }
            if let Some(parser) = &node.parser {
                packet.var(catalog.known("command_argument_type", parser)?);
                node.properties.put(parser, &mut packet);
            }
        }
        // Where it begins.
        packet.count(0);
        Some(frame(&packet))
    }
}

impl Properties {
    fn is(it: Option<&String>, what: &str) -> bool {
        it.is_some_and(|it| it == what)
    }

    /// Each kind of argument has its own form.
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the game wrote them from numbers of that size"
    )]
    fn put(&self, parser: &str, packet: &mut Vec<u8>) {
        let is = |it: &Option<String>, what| Self::is(it.as_ref(), what);
        let ends = [self.min, self.max];
        let flags = u8::from(self.min.is_some()) + 2 * u8::from(self.max.is_some());
        match parser {
            "brigadier:string" => packet.var(match self.kind.as_deref() {
                Some("word") => 0,
                Some("phrase") => 1,
                _ => 2,
            }),
            "brigadier:double" | "brigadier:float" | "brigadier:integer" | "brigadier:long" => {
                packet.byte(flags);
                for end in ends.into_iter().flatten() {
                    match parser {
                        "brigadier:double" => packet.double(end),
                        "brigadier:float" => packet.float(end as f32),
                        "brigadier:integer" => packet.int(end as i32),
                        _ => packet.long(end as i64),
                    }
                }
            }
            "minecraft:entity" => {
                let is_single = u8::from(is(&self.amount, "single"));
                packet.byte(is_single + 2 * u8::from(is(&self.kind, "players")));
            }
            "minecraft:score_holder" => packet.flag(is(&self.amount, "multiple")),
            "minecraft:time" => packet.int(self.min.unwrap_or_default() as i32),
            _ => {
                if let Some(registry) = &self.registry {
                    packet.string(registry);
                }
            }
        }
    }
}

impl Shared {
    /// The commands that someone may use who is allowed that much, those of mods
    /// among them. Nothing if the game does not say how to tell of them.
    pub(crate) fn commands(&self, level: u8) -> Option<Frames> {
        let mut root = Node::default();
        for name in COMMANDS.iter().map(|(name, _)| *name) {
            let node = self.catalog.rules.children.get(name);
            if let Some(node) = node.filter(|node| node.level() <= level) {
                root.children.insert(name.to_owned(), node.clone());
            }
        }
        for command in &self.mods.commands {
            if !command.is_for_operators || level >= BUILDER {
                // Whatever words come after it.
                let words = Node {
                    executable: true,
                    parser: Some("brigadier:string".to_owned()),
                    ..Node::default()
                };
                let node = Node {
                    children: [("words".to_owned(), words)].into(),
                    executable: true,
                    ..Node::default()
                };
                root.children.insert(command.name.clone(), node);
            }
        }
        let mut tree = Tree::default();
        tree.add(&[String::new()], "", &root);
        tree.put(&self.catalog)
    }
}
