//! Tint the Alison Scorpion mark green/red/orange for the active-container
//! connectivity identifier.

use gtk4::gdk_pixbuf::prelude::*;
use gtk4::gdk_pixbuf::{Colorspace, Pixbuf, PixbufLoader};
use std::cell::RefCell;

/// Bundled 32×32 app mark (purple on transparent).
const SCORPION_PNG: &[u8] = include_bytes!("assets/scorpion.png");

thread_local! {
    static BASE: RefCell<Option<Pixbuf>> = const { RefCell::new(None) };
}

fn with_base<R>(f: impl FnOnce(&Pixbuf) -> R) -> R {
    BASE.with(|slot| {
        let mut slot = slot.borrow_mut();
        if slot.is_none() {
            let loader = PixbufLoader::new();
            loader.write(SCORPION_PNG).expect("scorpion png write");
            loader.close().expect("scorpion png close");
            *slot = Some(loader.pixbuf().expect("scorpion pixbuf"));
        }
        f(slot.as_ref().unwrap())
    })
}

/// Recolor non-transparent pixels to `rgb`, preserving alpha and edge softess
/// via the source luminance.
pub fn tinted(rgb: (u8, u8, u8)) -> Pixbuf {
    with_base(|src| {
        let w = src.width();
        let h = src.height();
        let dst = Pixbuf::new(Colorspace::Rgb, true, 8, w, h).expect("pixbuf");
        let src_bytes = src.read_pixel_bytes();
        let src_row = src.rowstride() as usize;
        let channels = src.n_channels() as usize;
        let (tr, tg, tb) = rgb;
        for y in 0..h as u32 {
            for x in 0..w as u32 {
                let si = y as usize * src_row + x as usize * channels;
                let a = if channels >= 4 {
                    src_bytes[si + 3]
                } else {
                    255
                };
                if a == 0 {
                    dst.put_pixel(x, y, 0, 0, 0, 0);
                    continue;
                }
                let sr = src_bytes[si] as u16;
                let sg = src_bytes[si + 1] as u16;
                let sb = src_bytes[si + 2] as u16;
                let lum = sr.max(sg).max(sb);
                dst.put_pixel(
                    x,
                    y,
                    ((tr as u16 * lum) / 255) as u8,
                    ((tg as u16 * lum) / 255) as u8,
                    ((tb as u16 * lum) / 255) as u8,
                    a,
                );
            }
        }
        dst
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_and_tints_scorpion_png() {
        let green = tinted((0x2E, 0xCC, 0x71));
        assert_eq!(green.width(), 32);
        assert_eq!(green.height(), 32);
        assert!(green.has_alpha());
        let bytes = green.read_pixel_bytes();
        let row = green.rowstride() as usize;
        let mut found = false;
        for y in 0..32 {
            for x in 0..32 {
                let i = y * row + x * 4;
                if bytes[i + 3] > 200 && bytes[i + 1] > bytes[i] {
                    found = true;
                    break;
                }
            }
        }
        assert!(found, "expected a green-tinted opaque pixel");
    }
}
