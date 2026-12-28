//! What to look for: the site, mods or modpacks, and what they have to be like.

use eframe::egui::{Align, ComboBox, Key, Layout, Sides, TextEdit, Ui, vec2};
use kubers_core::{Help, Kind, Loader, Order, Query, Site};
use kubers_look::icon::Icon;
use kubers_look::style;
use kubers_look::tip::Tip;

use super::Window;
use crate::jobs::Asked;
use crate::{Answer, Instance, Search, Version, Within};

/// What the player has chosen.
pub(super) struct Filters {
    pub(super) kind: Kind,
    /// The version of Minecraft that a modpack has to be for.
    pub(super) version: Option<String>,
    /// Whether mods that the instance has are left out.
    pub(super) hides_installed: bool,
    /// Whether the player wants to type now what to look for.
    pub(super) wants_text: bool,
    site: Site,
    loader: Option<Loader>,
    query: Query,
    /// What is in the field, which counts only once it is searched for.
    text: String,
    versions: Option<Asked<Answer<Vec<Version>>>>,
}

impl Default for Filters {
    fn default() -> Self {
        Self {
            kind: Kind::Mod,
            version: None,
            hides_installed: false,
            wants_text: false,
            site: Site::Modrinth,
            loader: None,
            query: Query::default(),
            text: String::new(),
            versions: None,
        }
    }
}

impl Filters {
    /// What to ask for, given the instance that mods are for.
    pub(super) fn search(&self, instance: Option<&Instance>) -> Search {
        let mods = instance.filter(|_| self.kind == Kind::Mod);
        // Where only one kind loads, there is nothing to choose.
        let can_choose = mods.is_none_or(|instance| instance.help == Help::LoadsAll);
        Search {
            site: self.site,
            within: mods.map_or_else(
                || Within::Version(self.version.clone()),
                |instance| Within::Instance(instance.folder.clone()),
            ),
            loader: self.loader.filter(|_| can_choose),
            query: self.query.clone(),
        }
    }

    /// Looks for modpacks, or for mods.
    pub(super) fn switch(&mut self, kind: Kind) {
        self.kind = kind;
        let topics = kind.topics();
        self.query.topic = self.query.topic.filter(|topic| topics.contains(topic));
    }
}

impl Window {
    /// The name of the screen, with what is looked for and where.
    pub(super) fn discover_head(&mut self, ui: &mut Ui) {
        let labels = self.labels;
        let filters = &mut self.discover.filters;
        let mut kind = filters.kind;
        Sides::new().height(38.0).show(
            ui,
            |ui| {
                ui.label(style::heading(labels.discover, 26.0));
                ui.add_space(8.0);
                ui.selectable_value(&mut kind, Kind::Mod, labels.mods);
                ui.selectable_value(&mut kind, Kind::Pack, labels.packs);
            },
            |ui| {
                // From right to left.
                ui.selectable_value(&mut filters.site, Site::CurseForge, "CurseForge");
                ui.selectable_value(&mut filters.site, Site::Modrinth, "Modrinth");
            },
        );
        if kind != filters.kind {
            filters.switch(kind);
        }
    }

    /// The field to type in. Tells whether to search, even for the same again.
    pub(super) fn search_field(&mut self, ui: &mut Ui) -> bool {
        let labels = self.labels;
        let filters = &mut self.discover.filters;
        let hint = match filters.kind {
            Kind::Mod => labels.search_hint,
            Kind::Pack => labels.pack_hint,
        };
        let size = vec2(ui.available_width(), 36.0);
        // The button comes first, for the field takes the rest.
        let layout = Layout::right_to_left(Align::Center);
        let is_asked = ui.allocate_ui_with_layout(size, layout, |ui| {
            let button = ui.add(style::main_action(Icon::Search, labels.search));
            let field = TextEdit::singleline(&mut filters.text)
                .hint_text(hint)
                .prefix(Icon::Search.image(16.0, style::SOFT))
                .margin(vec2(10.0, 7.0))
                .desired_width(ui.available_width());
            let field = ui.add(field);
            if std::mem::take(&mut filters.wants_text) {
                field.request_focus();
            }
            let is_entered = field.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter));
            let is_emptied = field.changed() && filters.text.is_empty();
            is_entered || is_emptied || button.clicked()
        });
        if is_asked.inner {
            filters.text.trim().clone_into(&mut filters.query.text);
        }
        is_asked.inner
    }

    /// The lists to choose from. Gives the instance that is chosen.
    pub(super) fn filters(
        &mut self,
        ui: &mut Ui,
        instances: &[&Instance],
        chosen: Option<&Instance>,
    ) -> Option<Instance> {
        let (labels, words) = (self.labels, self.words);
        let versions = self.pack_versions();
        let filters = &mut self.discover.filters;
        let mut instance = chosen.cloned();
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
            let is_mods = filters.kind == Kind::Mod;
            if is_mods {
                let name = |one: &Instance| format!("{} · {}", one.name, one.minecraft);
                let all = instances
                    .iter()
                    .map(|one| (Some((*one).clone()), name(one)));
                list(ui, "instance", 190.0, &mut instance, all).tip(labels.install_in);
            } else {
                let any = (None, labels.any_version.to_owned());
                let each = versions.into_iter().map(|version| {
                    let name = format!("Minecraft {version}");
                    (Some(version), name)
                });
                let all = std::iter::once(any).chain(each);
                list(ui, "version", 150.0, &mut filters.version, all);
            }
            let topics = filters.kind.topics().iter();
            let topics = topics.map(|topic| (Some(*topic), words.topic(*topic).to_owned()));
            let any = (None, labels.any_topic.to_owned());
            let all = std::iter::once(any).chain(topics);
            list(ui, "topic", 160.0, &mut filters.query.topic, all);
            let takes_both = instance
                .as_ref()
                .is_some_and(|one| one.help == Help::LoadsAll);
            if !is_mods || takes_both {
                let loaders = [Loader::NeoForge, Loader::Fabric];
                let loaders = loaders.map(|loader| (Some(loader), loader.to_string()));
                let any = (None, labels.any_loader.to_owned());
                let all = std::iter::once(any).chain(loaders);
                list(ui, "loader", 125.0, &mut filters.loader, all);
            }
            let orders = Order::ALL.into_iter();
            let orders = orders.map(|order| (order, words.order(order).to_owned()));
            list(ui, "order", 150.0, &mut filters.query.order, orders);
            if is_mods {
                ui.checkbox(&mut filters.hides_installed, labels.hide_installed);
            }
        });
        instance
    }

    /// The versions of Minecraft that kubers can run modpacks for.
    fn pack_versions(&mut self) -> Vec<String> {
        let filters = &mut self.discover.filters;
        if filters.kind == Kind::Mod {
            return Vec::new();
        }
        let backend = &self.backend;
        let versions = filters.versions.get_or_insert_with(|| {
            let backend = backend.clone();
            Asked::new(&self.wake, move || backend.versions())
        });
        let Some(Ok(versions)) = versions.get() else {
            return Vec::new();
        };
        let fitting = versions
            .iter()
            .filter(|version| version.is_finished && version.help != Help::Nothing);
        fitting.map(|version| version.minecraft.clone()).collect()
    }
}

/// A list to choose one thing from, that shows what is chosen.
fn list<T: PartialEq>(
    ui: &mut Ui,
    id: &str,
    width: f32,
    chosen: &mut T,
    all: impl Iterator<Item = (T, String)>,
) -> eframe::egui::Response {
    let all: Vec<_> = all.collect();
    let name = all.iter().find(|(each, _)| each == chosen);
    let name = name.map_or("", |(_, name)| name.as_str()).to_owned();
    let list = ComboBox::from_id_salt(id)
        .width(width)
        .height(440.0)
        .truncate();
    let list = list.selected_text(name).show_ui(ui, |ui| {
        for (each, name) in all {
            ui.selectable_value(chosen, each, name);
        }
    });
    list.response
}

#[cfg(test)]
mod tests {
    use kubers_core::Topic;

    use super::*;

    #[test]
    fn a_topic_that_modpacks_do_not_have_is_let_go() {
        let mut filters = Filters::default();
        filters.query.topic = Some(Topic::Magic);
        filters.switch(Kind::Pack);
        assert_eq!(filters.query.topic, Some(Topic::Magic));
        filters.query.topic = Some(Topic::Quests);
        filters.switch(Kind::Mod);
        assert_eq!(filters.query.topic, None);
    }
}
