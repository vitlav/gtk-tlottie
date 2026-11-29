use gtk::gio;
use gtk_tlottie::backend::{Options, Renderer};
use gtk_tlottie::SkinTone;

const SIZE: i32 = 256;
// Original skin color of the waving hand and its Fitzpatrick type 6
// replacement, both from the `fitz` table of the file.
const SKIN: u32 = 0xffd75d;
const SKIN_TYPE6: u32 = 0x5e483d;
// Gray of the sleeve, not in the `fitz` table.
const SLEEVE: u32 = 0x707070;

/// Renders the middle frame of the waving hand with the given options and
/// returns its premultiplied BGRA pixels.
fn render(options: &Options) -> Vec<[u8; 4]> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/examples/animations/AuthorizationStateWaitRegistration.tgs"
    );
    let (mut renderer, info) = Renderer::open_with_options(&gio::File::for_path(path), options);
    let frame = renderer.render(info.totalframe / 2, SIZE, SIZE);
    frame.bytes.as_chunks::<4>().0.to_vec()
}

/// Counts opaque pixels of the `0xRRGGBB` color, allowing for rounding.
fn count(pixels: &[[u8; 4]], rgb: u32) -> usize {
    let [_, r, g, b] = rgb.to_be_bytes();
    pixels
        .iter()
        .filter(|&&[pb, pg, pr, pa]| {
            pa == 255 && pr.abs_diff(r) <= 2 && pg.abs_diff(g) <= 2 && pb.abs_diff(b) <= 2
        })
        .count()
}

fn alpha(pixels: &[[u8; 4]]) -> Vec<u8> {
    pixels.iter().map(|px| px[3]).collect()
}

#[test]
fn skin_tone() {
    let plain = render(&Options::default());
    let toned = render(&Options {
        skin_tone: Some(SkinTone::Type6),
        ..Default::default()
    });

    assert!(count(&plain, SKIN) > 100);
    assert_eq!(count(&plain, SKIN_TYPE6), 0);
    assert_eq!(count(&toned, SKIN), 0);
    assert!(count(&toned, SKIN_TYPE6) > 100);
    // Only colors change: the shape and the sleeve stay as they are.
    assert_eq!(alpha(&plain), alpha(&toned));
    assert_eq!(count(&plain, SLEEVE), count(&toned, SLEEVE));
    assert!(count(&plain, SLEEVE) > 100);
}

#[test]
fn color_replacements() {
    const RED: u32 = 0xff0000;

    let plain = render(&Options::default());
    let replaced = render(&Options {
        color_replacements: vec![(SLEEVE, RED)],
        ..Default::default()
    });

    assert!(count(&plain, SLEEVE) > 100);
    assert_eq!(count(&plain, RED), 0);
    assert_eq!(count(&replaced, SLEEVE), 0);
    assert_eq!(count(&replaced, RED), count(&plain, SLEEVE));
    assert_eq!(alpha(&plain), alpha(&replaced));
    assert_eq!(count(&plain, SKIN), count(&replaced, SKIN));
}
