use super::io::invalid;
use super::schema::WindowObservationFields;
use image::{GenericImageView, RgbaImage};
use katana_ui_core::native_ime_evidence::{Bounds, NativeFrameObservations};
use std::io;

const COLOR_STAR: &str = "\u{2b50}\u{fe0f}";
const CONTROL_STAR: &str = "\u{2606}";
const RGBA_CHANNELS: usize = 4;

pub(super) fn verify_glyph_pixels(
    root: &RgbaImage,
    observation: &WindowObservationFields,
) -> io::Result<()> {
    let crop = &observation.crop;
    let frame = &observation.measurement;
    verify_crop(
        root,
        glyph_bounds(frame, COLOR_STAR)?,
        (crop.width, crop.height),
        &crop.pixels,
    )?;
    verify_crop(
        root,
        glyph_bounds(frame, CONTROL_STAR)?,
        (crop.control_width, crop.control_height),
        &crop.control_pixels,
    )
}

fn glyph_bounds<'a>(frame: &'a NativeFrameObservations, glyph: &str) -> io::Result<&'a Bounds> {
    let mut hits = frame.hit_tests.iter().filter(|hit| hit.target == glyph);
    let hit = hits
        .next()
        .ok_or_else(|| invalid("missing glyph crop bounds"))?;
    if hits.next().is_some() {
        return Err(invalid("ambiguous glyph crop bounds"));
    }
    Ok(&hit.target_bounds)
}

fn verify_crop(
    root: &RgbaImage,
    bounds: &Bounds,
    size: (u32, u32),
    claimed: &[[u8; RGBA_CHANNELS]],
) -> io::Result<()> {
    let (width, height) = size;
    if size != (bounds.width, bounds.height) || !root_contains(root, bounds) {
        return Err(invalid("glyph crop bounds differ from root PNG dimensions"));
    }
    let actual = root.view(bounds.x, bounds.y, width, height);
    if !actual
        .pixels()
        .map(|(_, _, pixel)| pixel.0)
        .eq(claimed.iter().copied())
    {
        return Err(invalid("glyph crop does not match root PNG"));
    }
    Ok(())
}

fn root_contains(root: &RgbaImage, bounds: &Bounds) -> bool {
    bounds.width != 0
        && bounds.height != 0
        && bounds
            .x
            .checked_add(bounds.width)
            .is_some_and(|right| right <= root.width())
        && bounds
            .y
            .checked_add(bounds.height)
            .is_some_and(|bottom| bottom <= root.height())
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    #[test]
    fn reads_only_the_selected_root_pixels() -> io::Result<()> {
        let background = [0, 0, 0, 255];
        let foreground = [255, 240, 0, 255];
        let mut root = RgbaImage::from_pixel(2, 1, Rgba(background));
        root.put_pixel(1, 0, Rgba(foreground));
        let bounds = Bounds {
            x: 1,
            y: 0,
            width: 1,
            height: 1,
        };
        verify_crop(&root, &bounds, (1, 1), &[foreground])?;
        let Err(error) = verify_crop(&root, &bounds, (1, 1), &[background]) else {
            return Err(invalid("nonmatching window crop was accepted"));
        };
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        Ok(())
    }

    #[test]
    fn rejects_empty_mismatched_and_overflowing_bounds() {
        let root = RgbaImage::new(1, 1);
        let mut bounds = Bounds {
            x: 0,
            y: 0,
            width: 1,
            height: 1,
        };
        assert!(verify_crop(&root, &bounds, (0, 1), &[]).is_err());
        assert!(verify_crop(&root, &bounds, (2, 1), &[]).is_err());
        bounds.x = u32::MAX;
        assert!(verify_crop(&root, &bounds, (1, 1), &[]).is_err());
    }
}
