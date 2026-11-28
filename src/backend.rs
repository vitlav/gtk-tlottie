//! Lottie rendering backends: system `libtlottie` (the renderer of Telegram
//! Desktop, `backend-tlottie`), the `tlottie` crate built into the binary
//! (`backend-tlottie-bundled`) or `rlottie` (`backend-rlottie*`).

use std::io::Read;
use std::time::Duration;

use flate2::read::GzDecoder;
use gtk::gdk;
use gtk::gio;
use gtk::glib;
use gtk::prelude::*;

#[cfg(not(any(
    feature = "backend-tlottie",
    feature = "backend-tlottie-bundled",
    feature = "backend-rlottie",
    feature = "backend-rlottie-vendored",
    feature = "backend-rlottie-vendored-telegram"
)))]
compile_error!("enable one of the backend-* features, see README.md");

// Features are additive, so if several are enabled the first one wins:
// system tlottie, bundled tlottie, rlottie (system or vendored).
#[cfg(feature = "backend-tlottie")]
mod tlottie_system;
#[cfg(feature = "backend-tlottie")]
pub use tlottie_system::Renderer;

#[cfg(all(feature = "backend-tlottie-bundled", not(feature = "backend-tlottie")))]
mod tlottie_bundled;
#[cfg(all(feature = "backend-tlottie-bundled", not(feature = "backend-tlottie")))]
pub use tlottie_bundled::Renderer;

#[cfg(all(
    any(
        feature = "backend-rlottie",
        feature = "backend-rlottie-vendored",
        feature = "backend-rlottie-vendored-telegram"
    ),
    not(any(feature = "backend-tlottie", feature = "backend-tlottie-bundled"))
))]
mod rlottie;
#[cfg(all(
    any(
        feature = "backend-rlottie",
        feature = "backend-rlottie-vendored",
        feature = "backend-rlottie-vendored-telegram"
    ),
    not(any(feature = "backend-tlottie", feature = "backend-tlottie-bundled"))
))]
pub use self::rlottie::Renderer;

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
