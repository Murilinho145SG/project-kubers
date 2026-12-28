//! The pictures in the window: those that players took, those of mods, and
//! landscapes for instances that have none yet.

use std::collections::HashMap;
use std::io::Cursor;
use std::sync::Arc;

use eframe::egui::{
    Color32, ColorImage, Context, CornerRadius, Id, Image, Rect, TextureHandle, TextureOptions, Ui,
    Vec2, pos2,
};
use image::{ImageReader, Limits};
use kubers_look::style;

use crate::jobs::{Asked, Wake};
use crate::scenery::landscape;
use crate::{Backend, Picture};

/// As large as a player's picture is ever shown, and that of a mod.
const LARGEST: u32 = 1200;
const LARGEST_ICON: u32 = 128;
/// The most memory that opening one may take, for some come from anywhere.
const MEMORY: u64 = 256 << 20;
/// How many are kept. Lists of mods go on without an end.
const MOST: usize = 240;
/// How long one takes to come once it is read, in seconds.
const COMES: f32 = 0.2;
/// How many are read at once, however fast the player scrolls.
const AT_ONCE: usize = 12;

#[derive(Default)]
pub(crate) struct Pictures(HashMap<Picture, Kept>);

/// What has become of a picture that was asked for.
pub(crate) enum Look<'a> {
    Waiting,
    /// There is none, or it cannot be shown.
    Missing,
    There(&'a TextureHandle),
}

struct Kept {
    asked: Asked<Option<TextureHandle>>,
    /// When it was last shown, counted in frames.
    seen: u64,
}

impl Pictures {
    fn get(
        &mut self,
        ctx: &Context,
        backend: &Arc<dyn Backend>,
        picture: Picture,
    ) -> Option<&TextureHandle> {
        match self.look(ctx, backend, picture) {
            Look::There(picture) => Some(picture),
            Look::Waiting | Look::Missing => None,
        }
    }

    /// Gives a picture once it is there, or tells that there is none.
    pub(crate) fn look(
        &mut self,
        ctx: &Context,
        backend: &Arc<dyn Backend>,
        picture: Picture,
    ) -> Look<'_> {
        let now = ctx.cumulative_pass_nr();
        if !self.0.contains_key(&picture) {
            let waiting = self
                .0
                .values_mut()
                .filter_map(|kept| match kept.asked.get() {
                    None => Some(()),
                    Some(_) => None,
                });
            if waiting.count() >= AT_ONCE {
                // One that is done has the window look again.
                return Look::Waiting;
            }
            self.make_room(now);
        }
        let kept = self.0.entry(picture).or_insert_with_key(|picture| {
            let (picture, backend, own) = (picture.clone(), backend.clone(), ctx.clone());
            // They belong to this window, and are read again for another.
            let wake = Wake::default();
            wake.set(Some(ctx.clone()));
            let largest = match picture {
                Picture::Taken(_) | Picture::Large(_) => LARGEST,
                Picture::Online(_) | Picture::Mod(_) => LARGEST_ICON,
            };
            let asked = Asked::new(&wake, move || {
                let image = read(&backend.picture(&picture)?, largest)?;
                Some(own.load_texture("picture", image, TextureOptions::LINEAR))
            });
            Kept { asked, seen: now }
        });
        kept.seen = now;
        match kept.asked.get() {
            None => Look::Waiting,
            Some(None) => Look::Missing,
            Some(Some(picture)) => Look::There(picture),
        }
    }

    /// Lets go of the one that was out of sight for longest, if there are many.
    fn make_room(&mut self, now: u64) {
        if self.0.len() < MOST {
            return;
        }
        let unseen = self.0.iter().filter(|(_, kept)| kept.seen + 1 < now);
        let oldest = unseen.min_by_key(|(_, kept)| kept.seen);
        if let Some(oldest) = oldest.map(|(picture, _)| picture.clone()) {
            self.0.remove(&oldest);
        }
    }

    /// Forgets what players may have changed, so that it is read again.
    pub(crate) fn refresh(&mut self) {
        self.0
            .retain(|picture, _| matches!(picture, Picture::Online(_) | Picture::Large(_)));
    }

    /// Paints a mod's picture, or its first letter.
    pub(crate) fn icon(
        &mut self,
        ui: &mut Ui,
        backend: &Arc<dyn Backend>,
        picture: Option<Picture>,
        name: &str,
        size: f32,
    ) {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), eframe::egui::Sense::hover());
        let id = Id::unique(("picture", &picture));
        let icon = picture.and_then(|picture| self.get(ui.ctx(), backend, picture));
        let shown = ui.ctx().animate_bool_with_time(id, icon.is_some(), COMES);
        if let Some(icon) = icon.filter(|_| shown >= 1.0) {
            fill(ui, rect, icon, CornerRadius::same(10), 1.0);
            return;
        }
        ui.painter().rect_filled(rect, 10.0, style::LINE);
        let letter = name.chars().find(|letter| letter.is_alphanumeric());
        let letter = letter.map_or_default(|letter| letter.to_uppercase().to_string());
        let letter = style::heading(&letter, size * 0.45).color(style::SOFT);
        ui.put(rect, eframe::egui::Label::new(letter).selectable(false));
        if let Some(icon) = icon {
            fill(ui, rect, icon, CornerRadius::same(10), shown);
        }
    }

    /// Paints the last picture that a player took, or a landscape that is
    /// always the same for a name.
    pub(crate) fn cover(
        &mut self,
        ui: &Ui,
        backend: &Arc<dyn Backend>,
        instance: &crate::Instance,
        rect: Rect,
    ) {
        let picture = Picture::Taken(instance.game.clone());
        let id = Id::unique(("picture", &picture));
        let picture = self.get(ui.ctx(), backend, picture);
        let shown = ui
            .ctx()
            .animate_bool_with_time(id, picture.is_some(), COMES);
        if shown < 1.0 {
            landscape(ui.painter(), rect, &instance.name);
        }
        if let Some(picture) = picture {
            fill(ui, rect, picture, CornerRadius::ZERO, shown);
        }
    }
}

fn read(bytes: &[u8], largest: u32) -> Option<ColorImage> {
    let mut limits = Limits::default();
    limits.max_alloc = Some(MEMORY);
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    reader.limits(limits);
    let image = reader.decode().ok()?;
    let image = if image.width().max(image.height()) > largest {
        image.thumbnail(largest, largest)
    } else {
        image
    };
    let image = image.to_rgba8();
    let size = [image.width() as usize, image.height() as usize];
    Some(ColorImage::from_rgba_unmultiplied(size, image.as_raw()))
}

/// Fills a place with a picture, cutting off what does not fit. It is there
/// by a part of one.
fn fill(ui: &Ui, rect: Rect, picture: &TextureHandle, corners: CornerRadius, shown: f32) {
    let size = picture.resolution_vec2();
    let scale = (rect.width() / size.x).max(rect.height() / size.y);
    let part = rect.size() / (size * scale);
    let uv = Rect::from_center_size(pos2(0.5, 0.5), part);
    Image::new(picture)
        .uv(uv)
        .tint(Color32::WHITE.gamma_multiply(shown))
        .corner_radius(corners)
        .paint_at(ui, rect);
}
