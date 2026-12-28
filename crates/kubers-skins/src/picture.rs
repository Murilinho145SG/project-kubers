//! Reading skins, and making old ones like new ones.

use std::io::Cursor;

use image::{ImageFormat, ImageReader, Limits, Rgba, RgbaImage, imageops};

/// How wide and high a skin is, in pixels.
pub const SIZE: u32 = 64;
/// How high they were before Minecraft 1.8.
const OLD: u32 = 32;

/// A skin as the game takes it, whatever it was read from.
pub(crate) struct Picture {
    pub(crate) image: RgbaImage,
    /// Whether it leaves empty what only wide arms need.
    pub(crate) is_slim: bool,
}

/// Reads a picture, if it is a skin.
pub(crate) fn read(bytes: &[u8]) -> Option<Picture> {
    let mut limits = Limits::default();
    limits.max_image_width = Some(SIZE);
    limits.max_image_height = Some(SIZE);
    let mut reader = ImageReader::with_format(Cursor::new(bytes), ImageFormat::Png);
    reader.limits(limits);
    let mut image = reader.decode().ok()?.to_rgba8();
    let is_slim = match (image.width(), image.height()) {
        (SIZE, SIZE) => image.get_pixel(54, 20)[3] == 0,
        (SIZE, OLD) => {
            image = renew(&image);
            false
        }
        _ => return None,
    };
    // The game shows no holes in the body, only in what is worn over it.
    for (left, top, wide, high) in [(0, 0, 32, 16), (0, 16, 64, 16), (16, 48, 32, 16)] {
        for (x, y) in places(left, top, wide, high) {
            image.get_pixel_mut(x, y)[3] = 255;
        }
    }
    Some(Picture { image, is_slim })
}

/// Gives an old skin a left arm and leg, which are the right ones mirrored.
fn renew(old: &RgbaImage) -> RgbaImage {
    let mut new = RgbaImage::new(SIZE, SIZE);
    imageops::replace(&mut new, old, 0, 0);
    // Each limb is six faces: where they are now, where they go, and how big.
    for (from, to) in [((0, 16), (16, 48)), ((40, 16), (32, 48))] {
        for (x, y, goes_to, wide, high) in [
            (4, 0, 4, 4, 4),
            (8, 0, 8, 4, 4),
            (0, 4, 8, 4, 12),
            (4, 4, 4, 4, 12),
            (8, 4, 0, 4, 12),
            (12, 4, 12, 4, 12),
        ] {
            let face = imageops::crop_imm(old, from.0 + x, from.1 + y, wide, high).to_image();
            let face = imageops::flip_horizontal(&face);
            let place = (i64::from(to.0 + goes_to), i64::from(to.1 + y));
            imageops::replace(&mut new, &face, place.0, place.1);
        }
    }
    // Old programs filled what is around the hat instead of leaving it empty.
    let hat = || places(32, 0, 32, 16);
    if hat().all(|(x, y)| new.get_pixel(x, y)[3] >= 128) {
        for (x, y) in hat() {
            new.put_pixel(x, y, Rgba([0; 4]));
        }
    }
    new
}

fn places(left: u32, top: u32, wide: u32, high: u32) -> impl Iterator<Item = (u32, u32)> {
    (top..top + high).flat_map(move |y| (left..left + wide).map(move |x| (x, y)))
}

pub(crate) fn write(image: &RgbaImage) -> image::ImageResult<Vec<u8>> {
    let mut bytes = Cursor::new(Vec::new());
    image.write_to(&mut bytes, ImageFormat::Png)?;
    Ok(bytes.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED: Rgba<u8> = Rgba([200, 0, 0, 255]);
    const BLUE: Rgba<u8> = Rgba([0, 0, 200, 255]);

    fn png(image: &RgbaImage) -> Vec<u8> {
        write(image).unwrap()
    }

    #[test]
    fn slim_arms_are_told_by_what_they_leave_empty() {
        let mut skin = RgbaImage::from_pixel(64, 64, RED);
        assert!(!read(&png(&skin)).unwrap().is_slim);
        for (x, y) in places(54, 20, 2, 12) {
            skin.put_pixel(x, y, Rgba([0; 4]));
        }
        assert!(read(&png(&skin)).unwrap().is_slim);
    }

    #[test]
    fn old_skins_get_the_other_arm_mirrored_and_no_hat_of_one_color() {
        let mut old = RgbaImage::from_pixel(64, 32, RED);
        // The outer edge of the front of the right arm.
        old.put_pixel(44, 20, BLUE);
        let new = read(&png(&old)).unwrap();
        assert!(!new.is_slim);
        assert_eq!(*new.image.get_pixel(36 + 3, 52), BLUE);
        assert_eq!(*new.image.get_pixel(36, 52), RED);
        assert_eq!(new.image.get_pixel(40, 8)[3], 0);
    }

    #[test]
    fn other_pictures_are_no_skins() {
        for (wide, high) in [(64, 48), (32, 32), (128, 128)] {
            assert!(read(&png(&RgbaImage::new(wide, high))).is_none());
        }
        assert!(read(b"not a picture").is_none());
    }
}
