//! Lottie rendering backends: system `libtlottie` (the renderer of Telegram
//! Desktop, `backend-tlottie`) or the `tlottie` crate built into the binary
//! (`backend-tlottie-bundled`).

use std::io::Read;
use std::time::Duration;

use flate2::read::GzDecoder;
use gtk::gdk;
use gtk::gio;
use gtk::glib;
use gtk::prelude::*;

#[cfg(not(any(feature = "backend-tlottie", feature = "backend-tlottie-bundled")))]
compile_error!("enable one of the features: backend-tlottie, backend-tlottie-bundled");

// Features are additive: if both are enabled, the system library wins.
#[cfg(feature = "backend-tlottie")]
mod tlottie_system;
#[cfg(feature = "backend-tlottie")]
pub use tlottie_system::Renderer;

#[cfg(all(feature = "backend-tlottie-bundled", not(feature = "backend-tlottie")))]
mod tlottie_bundled;
#[cfg(all(feature = "backend-tlottie-bundled", not(feature = "backend-tlottie")))]
pub use tlottie_bundled::Renderer;

/// Parse-time customization of an animation.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Options {
    /// Skin tone taken from the `fitz` table of the animation.
    pub skin_tone: Option<crate::SkinTone>,
    /// Pairs of `0xRRGGBB` colors: source and target.
    pub color_replacements: Vec<(u32, u32)>,
}

/// Parameters of a loaded animation.
pub struct Info {
    pub frame_delay: Duration,
    pub totalframe: usize,
    pub default_size: (i32, i32),
}

/// A rendered frame: pixels and their memory format.
pub struct Frame {
    pub bytes: glib::Bytes,
    pub format: gdk::MemoryFormat,
}

/// Reads a Lottie JSON from a plain or gzip-compressed (`.tgs`) file.
pub fn load_json(file: &gio::File) -> Vec<u8> {
    let data = file
        .load_contents(gio::Cancellable::NONE)
        .expect("LottieAnimationPaintable: file not found")
        .0;

    if data.starts_with(&[0x1f, 0x8b]) {
        let mut json = Vec::new();
        GzDecoder::new(&*data)
            .read_to_end(&mut json)
            .expect("LottieAnimationPaintable: unsupporded file type");
        json
    } else {
        data.to_vec()
    }
}
