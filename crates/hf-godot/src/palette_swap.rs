//! Native pixel work for the layered renderer. It does not read or write simulation state.

use godot::classes::{image::Format, Image};
use godot::prelude::*;

#[derive(GodotClass)]
#[class(init, base=RefCounted)]
struct PaletteSwap;

#[godot_api]
impl PaletteSwap {
    /// The script supplies interleaved old and new Color.to_rgba32() values.
    #[func]
    fn recolor(mut image: Gd<Image>, rgba_pairs: PackedInt64Array) {
        if image.is_empty() {
            return;
        }
        image.convert(Format::RGBA8);
        if rgba_pairs.len() < 2 {
            return;
        }
        let w = image.get_width();
        let h = image.get_height();
        let mipmaps = image.has_mipmaps();
        let mut data = image.get_data();
        // The script's original get_pixel/set_pixel loop visited only the base level.
        let base_len = (w as usize).saturating_mul(h as usize).saturating_mul(4);
        let Some(base) = data.as_mut_slice().get_mut(..base_len) else {
            return;
        };
        if swap_pixels(base, rgba_pairs.as_slice()) {
            image.set_data(w, h, mipmaps, Format::RGBA8, &data);
        }
    }
}

fn swap_pixels(pixels: &mut [u8], rgba_pairs: &[i64]) -> bool {
    let pairs: Vec<_> = rgba_pairs
        .chunks_exact(2)
        .rev()
        .map(|pair| {
            (
                (pair[0] as u32).to_be_bytes(),
                (pair[1] as u32).to_be_bytes(),
            )
        })
        .collect();
    let mut changed = false;
    for pixel in pixels.chunks_exact_mut(4) {
        if pixel[3] == 0 {
            continue;
        }
        let Some((_, to)) = pairs.iter().find(|(from, _)| from.as_slice() == pixel) else {
            continue;
        };
        if to.as_slice() != pixel {
            pixel.copy_from_slice(to);
            changed = true;
        }
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::swap_pixels;

    #[test]
    fn exact_rgba_pairs_do_not_chain_and_keep_other_pixels() {
        let mut pixels = [
            1, 2, 3, 255, // last duplicate key wins
            4, 5, 6, 255, // independently maps to another value
            1, 2, 3, 128, // same RGB, different alpha is not a match
            7, 8, 9, 0, // fully transparent is never recolored
            13, 14, // incomplete RGBA quartet is untouched
        ];
        let pairs = [
            0x0102_03ff,
            0x0a0a_0aff,
            0x0102_03ff,
            0x0405_06ff,
            0x0405_06ff,
            0x0b0c_0d80,
            0x0708_0900,
            0xdead_beef,
            0x0102_0380,
        ];
        assert!(swap_pixels(&mut pixels, &pairs));
        assert_eq!(
            pixels,
            [4, 5, 6, 255, 11, 12, 13, 128, 1, 2, 3, 128, 7, 8, 9, 0, 13, 14]
        );
    }

    #[test]
    fn no_matching_pair_makes_no_write_necessary() {
        let mut pixels = [1, 2, 3, 255, 7, 8, 9, 0];
        assert!(!swap_pixels(
            &mut pixels,
            &[0x0102_03ff, 0x0102_03ff, 0x0708_0900, 0xf0f0_f0ff],
        ));
        assert_eq!(pixels, [1, 2, 3, 255, 7, 8, 9, 0]);
    }
}
