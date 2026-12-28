//! The pictures in the window: those that players took, those of mods, and
//! landscapes for instances that have none yet.

use std::collections::HashMap;
use std::sync::Arc;

use eframe::egui::{
    ColorImage, Context, CornerRadius, Image, Rect, TextureHandle, TextureOptions, Ui, Vec2, pos2,
};
use kubers_look::style;

use crate::jobs::{Asked, Wake};
use crate::scenery::landscape;
use crate::{Backend, Picture};

/// As large as a player's picture is ever shown, and that of a mod.
const LARGEST: u32 = 1200;
const LARGEST_ICON: u32 = 128;
/// How many are kept. Lists of mods go on without an end.
const MOST: usize = 240;
/// How many are read at once, however fast the player scrolls.
const AT_ONCE: usize = 12;

#[derive(Default)]
pub(crate) struct Pictures(HashMap<Picture, Kept>);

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
                return None;
            }
            self.make_room(now);
        }
        let kept = self.0.entry(picture).or_insert_with_key(|picture| {
            let (picture, backend, own) = (picture.clone(), backend.clone(), ctx.clone());
            // They belong to this window, and are read again for another.
            let wake = Wake::default();
            wake.set(Some(ctx.clone()));
            let largest = match picture {
                Picture::Taken(_) => LARGEST,
                Picture::Online(_) | Picture::Mod(_) => LARGEST_ICON,
            };
            let asked = Asked::new(&wake, move || {
                let image = read(&backend.picture(&picture)?, largest)?;
                Some(own.load_texture("picture", image, TextureOptions::LINEAR))
            });
            Kept { asked, seen: now }
        });
        kept.seen = now;
        kept.asked.get()?.as_ref()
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
            .retain(|picture, _| matches!(picture, Picture::Online(_)));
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
        let icon = picture.and_then(|picture| self.get(ui.ctx(), backend, picture));
        if let Some(icon) = icon {
            fill(ui, rect, icon, CornerRadius::same(10));
            return;
        }
        ui.painter().rect_filled(rect, 10.0, style::LINE);
        let letter = name.chars().find(|letter| letter.is_alphanumeric());
        let letter = letter.map_or_default(|letter| letter.to_uppercase().to_string());
        let letter = style::heading(&letter, size * 0.45).color(style::SOFT);
        ui.put(rect, eframe::egui::Label::new(letter).selectable(false));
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
        match self.get(ui.ctx(), backend, picture) {
            Some(picture) => fill(ui, rect, picture, CornerRadius::ZERO),
            None => landscape(ui.painter(), rect, &instance.name),
        }
    }
}

fn read(bytes: &[u8], largest: u32) -> Option<ColorImage> {
    let image = image::load_from_memory(bytes).ok()?;
    let image = if image.width().max(image.height()) > largest {
        image.thumbnail(largest, largest)
    } else {
        image
    };
    let image = image.to_rgba8();
    let size = [image.width() as usize, image.height() as usize];
    Some(ColorImage::from_rgba_unmultiplied(size, image.as_raw()))
}

/// Fills a place with a picture, cutting off what does not fit.
fn fill(ui: &Ui, rect: Rect, picture: &TextureHandle, corners: CornerRadius) {
    let size = picture.resolution_vec2();
    let scale = (rect.width() / size.x).max(rect.height() / size.y);
    let shown = rect.size() / (size * scale);
    let uv = Rect::from_center_size(pos2(0.5, 0.5), shown);
    Image::new(picture)
        .uv(uv)
        .corner_radius(corners)
        .paint_at(ui, rect);
}
