//! Backend on top of the system librlottie (via the `rlottie` crate).

use std::time::Duration;

use gtk::gdk;
use gtk::gio;
use gtk::glib;
use gtk::prelude::*;

use super::{Frame, Info};

pub struct Renderer(rlottie::Animation);

impl Renderer {
    pub fn open(file: &gio::File) -> (Self, Info) {
        let json = String::from_utf8(super::load_json(file))
            .expect("LottieAnimationPaintable: unsupporded file type");
        let cache_key = file
            .basename()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();

        let animation = rlottie::Animation::from_data(json, cache_key, "")
            .expect("LottieAnimationPaintable: unsupporded file type");
        let size = animation.size();

        let info = Info {
            frame_delay: Duration::from_secs_f64(1.0 / animation.framerate()),
            totalframe: animation.totalframe(),
            default_size: (size.width as i32, size.height as i32),
        };

        (Self(animation), info)
    }

    pub fn render(&mut self, frame_num: usize, width: i32, height: i32) -> Frame {
        let size = rlottie::Size::new(width as usize, height as usize);
        let mut surface = rlottie::Surface::new(size);

        self.0.render(frame_num, &mut surface);

        Frame {
            bytes: glib::Bytes::from_owned(surface),
            format: gdk::MemoryFormat::B8g8r8a8,
        }
    }
}
