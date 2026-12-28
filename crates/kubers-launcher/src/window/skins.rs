//! What the player looks like: the skin of the account in use, in large, and
//! all others that they have collected.

use std::collections::HashMap;
use std::path::PathBuf;

use eframe::egui::{
    Context, Key, Painter, Rect, Response, ScrollArea, Sense, TextEdit, TextureHandle, Ui, vec2,
};
use kubers_look::icon::Icon;
use kubers_look::tip::Tip;
use kubers_look::{menu, style};

use super::tiles::{Tiles, card, inside, outline};
use super::{Screen, Window, label, nothing, soft};
use crate::body::{self, Pose};
use crate::jobs::Asked;
use crate::{Account, Skin, scenery};

/// How wide the skin in use is shown, at least and at most.
const STAGE: (f32, f32) = (216.0, 300.0);
/// The least width of a skin in the collection, and its height.
const TILE: (f32, f32) = (148.0, 214.0);
const NAME: f32 = 40.0;
/// How far players are turned when nobody points at them.
const TURN: f32 = 0.5;
const DOWN: f32 = 0.16;
/// How far a drag turns them, in radians for each point.
const DRAG: f32 = 0.012;

#[derive(Default)]
pub(super) struct Page {
    /// The player whose skin is wanted.
    player: String,
    /// How far the large one was turned by hand.
    turned: f32,
    /// The name being typed for a skin, given what that is known by.
    name: Option<(String, String)>,
    files: Option<Asked<Vec<PathBuf>>>,
}

/// The skins as the graphics card has them.
#[derive(Default)]
pub(super) struct Textures {
    skins: HashMap<String, TextureHandle>,
    shadow: Option<TextureHandle>,
}

impl Textures {
    fn of(&mut self, ctx: &Context, skin: &Skin) -> &TextureHandle {
        let known = self.skins.entry(skin.id.clone());
        known.or_insert_with(|| body::texture(ctx, skin))
    }

    /// As [`Textures::of`], with the outline of a body for no skin.
    fn of_account(&mut self, ctx: &Context, skin: Option<&Skin>) -> &TextureHandle {
        if let Some(skin) = skin {
            return self.of(ctx, skin);
        }
        self.shadow.get_or_insert_with(|| body::shadow(ctx))
    }
}

impl Window {
    /// The skin that an account wears.
    fn worn_by(&self, account: &Account) -> Option<Skin> {
        let id = account.skin.as_ref()?;
        self.skins.iter().find(|skin| skin.id == *id).cloned()
    }

    /// Paints the face of an account's skin, or one made of its name.
    pub(super) fn face(&mut self, painter: &Painter, rect: Rect, account: &Account) {
        match self.worn_by(account) {
            Some(skin) => {
                let skin = self.textures.of(painter.ctx(), &skin);
                body::face(painter, rect, skin);
            }
            None => scenery::face(painter, rect, &account.name),
        }
    }

    pub(super) fn skins(&mut self, ui: &mut Ui) {
        let labels = self.labels;
        ui.label(style::heading(labels.skins, 26.0));
        ui.add_space(4.0);
        self.take_files(ui.ctx());
        let whole = ui.available_rect_before_wrap();
        let wide = (whole.width() * 0.34).clamp(STAGE.0, STAGE.1);
        let (stage, rest) = whole.split_left_right_at_x(whole.left() + wide);
        let account = self.accounts.iter().find(|account| account.is_used);
        let account = account.cloned();
        let worn = account.as_ref().and_then(|account| self.worn_by(account));
        self.stage(ui, stage, account.as_ref(), worn.as_ref());

        let rest = rest.with_min_x(rest.left() + 18.0);
        ui.scope_builder(eframe::egui::UiBuilder::new().max_rect(rest), |ui| {
            self.skin_sources(ui);
            ui.add_space(8.0);
            let skins = self.skins.clone();
            if skins.is_empty() {
                nothing(ui, Icon::Skin, labels.no_skins, labels.no_skins_about);
                return;
            }
            let area = ScrollArea::vertical().id_salt("skins");
            let tiles = Tiles::new(ui, TILE.0, TILE.1);
            tiles.scroll(ui, area, skins.len(), |ui, rect, at| {
                let skin = &skins[at];
                let is_worn = worn.as_ref().is_some_and(|worn| worn.id == skin.id);
                self.skin(ui, rect, skin, is_worn);
            });
        });
    }

    /// The account in use, as it looks in the game.
    fn stage(&mut self, ui: &mut Ui, rect: Rect, account: Option<&Account>, worn: Option<&Skin>) {
        let labels = self.labels;
        card(ui, rect, None);
        let (place, words) = rect.split_top_bottom_at_y(rect.bottom() - 150.0);
        let id = ui.scope_id().with("stage");
        let response = ui.interact(place, id, Sense::drag());
        self.skins_page.turned += response.drag_delta().x * DRAG;
        // It lets go of its turn little by little.
        if !response.dragged() && self.skins_page.turned.abs() > 0.001 {
            let step = ui.input(|input| input.stable_dt.min(0.1));
            self.skins_page.turned *= (-step * 1.6).exp();
            ui.ctx().request_repaint();
        }
        let pose = Pose {
            turn: self.skins_page.turned - TURN * 0.7,
            down: DOWN,
            swing: 0.0,
        };
        let place = place.shrink2(vec2(20.0, 22.0));
        let is_slim = worn.is_some_and(|skin| skin.is_slim);
        let texture = self.textures.of_account(ui.ctx(), worn);
        body::paint(ui.painter(), place, texture, is_slim, pose);
        let words = words.shrink2(vec2(18.0, 10.0));
        let words = eframe::egui::UiBuilder::new().max_rect(words);
        ui.scope_builder(words, |ui| {
            let name = account.map_or(labels.no_account, |account| &account.name);
            ui.add(label(style::heading(name, 19.0)));
            let Some(skin) = worn else {
                ui.label(soft(labels.usual_skin));
                if account.is_none()
                    && ui
                        .add(style::action(Icon::AddAccount, labels.add))
                        .clicked()
                {
                    self.go(Screen::Accounts);
                }
                return;
            };
            self.skin_name(ui, skin);
            ui.horizontal(|ui| {
                ui.set_min_height(36.0);
                if style::switch(ui, skin.is_slim).clicked() {
                    self.reshape(skin, !skin.is_slim);
                }
                ui.add(label(labels.slim_arms.into()));
                let take_off = style::action(Icon::Close, "");
                if ui.add(take_off).tip(labels.take_off).clicked() {
                    self.change(|backend| backend.wear(None));
                }
            });
        });
    }

    /// The name of a skin, to be typed over.
    fn skin_name(&mut self, ui: &mut Ui, skin: &Skin) {
        let typed = &mut self.skins_page.name;
        if typed.as_ref().is_none_or(|(id, _)| *id != skin.id) {
            *typed = Some((skin.id.clone(), skin.name.clone()));
        }
        let Some((_, name)) = typed else {
            return;
        };
        let field = TextEdit::singleline(name)
            .hint_text(self.labels.name)
            .prefix(Icon::Rename.image(14.0, style::SOFT))
            .margin(vec2(10.0, 6.0))
            .char_limit(40)
            .desired_width(f32::INFINITY);
        if !ui.add(field).lost_focus() {
            return;
        }
        let name = name.trim().to_owned();
        if name.is_empty() {
            self.skins_page.name = None;
        } else if name != skin.name {
            let (id, is_slim) = (skin.id.clone(), skin.is_slim);
            self.change(move |backend| backend.change_skin(&id, &name, is_slim));
        }
    }

    fn reshape(&mut self, skin: &Skin, is_slim: bool) {
        let (id, name) = (skin.id.clone(), skin.name.clone());
        self.change(move |backend| backend.change_skin(&id, &name, is_slim));
    }

    /// Where skins come from: the player's files, and other players.
    fn skin_sources(&mut self, ui: &mut Ui) {
        let labels = self.labels;
        ui.horizontal(|ui| {
            let is_free = self.skins_page.files.is_none();
            let add = style::main_action(Icon::AddFile, labels.add_skin);
            if ui.add_enabled(is_free, add).clicked() {
                // The system's window has to be asked for in this thread, and
                // waited for in another.
                let asked = rfd::AsyncFileDialog::new()
                    .add_filter("PNG", &["png"])
                    .pick_files();
                self.skins_page.files = Some(Asked::new(&self.wake, move || {
                    let files = pollster::block_on(asked).unwrap_or_default();
                    files.iter().map(|file| file.path().to_owned()).collect()
                }));
            }
            let field = TextEdit::singleline(&mut self.skins_page.player)
                .hint_text(labels.player_name)
                .prefix(Icon::Account.image(16.0, style::SOFT))
                .margin(vec2(10.0, 7.0))
                .char_limit(16)
                .desired_width((ui.available_width() - 76.0).min(220.0));
            let field = ui.add(field);
            let is_entered = field.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter));
            let player = self.skins_page.player.trim().to_owned();
            let copy = style::action(Icon::Download, "");
            let copy = ui.add_enabled(!player.is_empty(), copy);
            if copy.tip(labels.copy_skin).clicked() || (is_entered && !player.is_empty()) {
                self.skins_page.player.clear();
                self.news.clear();
                self.change(move |backend| backend.add_skin_of(&player));
            }
        });
        ui.label(soft(labels.skins_about));
    }

    /// Takes in files that were chosen, or dropped on the window.
    fn take_files(&mut self, ctx: &Context) {
        let mut files: Vec<PathBuf> = ctx.input(|input| {
            let dropped = input.raw.dropped_files.iter();
            dropped.map(|file| file.path().to_owned()).collect()
        });
        match self.skins_page.files.take().map(Asked::take) {
            Some(Ok(chosen)) => files.extend(chosen),
            Some(Err(asked)) => self.skins_page.files = Some(asked),
            None => {}
        }
        if !files.is_empty() {
            self.news.clear();
            self.change(move |backend| backend.add_skins(&files));
        }
    }

    /// One of the collection. It turns to whoever points at it, and walks.
    fn skin(&mut self, ui: &mut Ui, rect: Rect, skin: &Skin, is_worn: bool) {
        let response = ui.interact(rect, ui.scope_id().with(&skin.id), Sense::click());
        card(ui, rect, Some(&response));
        if is_worn {
            outline(ui, rect, 1.0);
        }
        let ctx = ui.ctx().clone();
        let is_lit = response.contains_pointer() || response.has_focus();
        let lit = ctx.animate_bool_with_time(response.id, is_lit, 0.25);
        let mut swing = 0.0;
        if lit > 0.0 {
            #[expect(clippy::cast_possible_truncation, reason = "it goes around in circles")]
            let beat = (ctx.input(|input| input.time) * 6.0 % std::f64::consts::TAU) as f32;
            swing = beat.sin() * 0.55 * lit;
            ctx.request_repaint();
        }
        let pose = Pose {
            turn: -TURN * (1.0 - lit),
            down: DOWN,
            swing,
        };
        let (place, name) = rect.split_top_bottom_at_y(rect.bottom() - NAME);
        let texture = self.textures.of(&ctx, skin);
        let place = place.shrink2(vec2(10.0, 10.0));
        body::paint(ui.painter(), place, texture, skin.is_slim, pose);
        inside(ui, name.shrink2(vec2(14.0, 6.0)), |ui| {
            if is_worn {
                ui.add(Icon::Good.image(15.0, style::KUBERS));
            }
            ui.add(label(style::heading(&skin.name, 14.0)));
        });
        self.skin_menu(&response, skin, is_worn);
        if response.clicked() && !is_worn {
            let id = skin.id.clone();
            self.change(move |backend| backend.wear(Some(&id)));
        }
    }

    fn skin_menu(&mut self, response: &Response, skin: &Skin, is_worn: bool) {
        let labels = self.labels;
        menu::on(response, |menu| {
            let id = skin.id.clone();
            if is_worn {
                if menu.offers(Icon::Close, labels.take_off) {
                    self.change(|backend| backend.wear(None));
                }
            } else if menu.offers(Icon::Skin, labels.wear) {
                self.change(move |backend| backend.wear(Some(&id)));
            }
            let arms = if skin.is_slim {
                labels.widen_arms
            } else {
                labels.slim_arms
            };
            if menu.offers(Icon::Account, arms) {
                self.reshape(skin, !skin.is_slim);
            }
            menu.part();
            if menu.warns_if(true, Icon::Remove, labels.remove) {
                let id = skin.id.clone();
                self.change(move |backend| backend.remove_skin(&id));
            }
        });
    }
}
