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

/// As large as a picture is ever shown.
const LARGEST: u32 = 1200;

#[derive(Default)]
pub(crate) struct Pictures(HashMap<Picture, Asked<Option<TextureHandle>>>);

impl Pictures {
    fn get(
        &mut self,
        ctx: &Context,
        backend: &Arc<dyn Backend>,
        picture: Picture,
    ) -> Option<&TextureHandle> {
        let asked = self.0.entry(picture).or_insert_with_key(|picture| {
            let (picture, backend, own) = (picture.clone(), backend.clone(), ctx.clone());
            // They belong to this window, and are read again for another.
            let wake = Wake::default();
            wake.set(Some(ctx.clone()));
            Asked::new(&wake, move || {
                let image = read(&backend.picture(&picture)?)?;
                Some(own.load_texture("picture", image, TextureOptions::LINEAR))
            })
        });
        asked.get()?.as_ref()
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

fn read(bytes: &[u8]) -> Option<ColorImage> {
    let image = image::load_from_memory(bytes).ok()?;
    let image = if image.width().max(image.height()) > LARGEST {
        image.thumbnail(LARGEST, LARGEST)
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
