//! Backend on top of the `tlottie` Rust crate linked statically.

use std::time::Duration;

use gtk::gdk;
use gtk::gio;
use gtk::glib;

use super::{Frame, Info};

pub struct Renderer(tlottie::CPURenderer);

impl Renderer {
    pub fn open(file: &gio::File) -> (Self, Info) {
        let json = super::load_json(file);

        let options = tlottie::ParseOptions {
            channel_order: tlottie::ChannelOrder::Bgra,
            ..Default::default()
        };
        let composition =
            tlottie::Composition::parse_with_options(&json, &tlottie::Limits::default(), &options)
                .expect("LottieAnimationPaintable: unsupporded file type");

        let info = Info {
            frame_delay: Duration::from_secs_f64(1.0 / composition.frame_rate as f64),
            totalframe: composition.frame_count() as usize,
            default_size: (composition.width as i32, composition.height as i32),
        };

        (Self(tlottie::CPURenderer::new(composition)), info)
    }

    pub fn render(&mut self, frame_num: usize, width: i32, height: i32) -> Frame {
        let mut pixels = vec![0u32; width as usize * height as usize];

        let options = tlottie::RenderOptions {
            antialias: true,
            ..Default::default()
        };
        if let Err(err) = self.0.render(
            frame_num as f32,
            &mut pixels,
            width as u32,
            height as u32,
            options,
        ) {
            glib::g_warning!("gtk-rlottie", "tlottie render failed: {err:?}");
        }

        Frame {
            bytes: glib::Bytes::from_owned(U32Pixels(pixels)),
            format: gdk::MemoryFormat::B8g8r8a8Premultiplied,
        }
    }
}

struct U32Pixels(Vec<u32>);

impl AsRef<[u8]> for U32Pixels {
    fn as_ref(&self) -> &[u8] {
        // SAFETY: any initialized u32 slice is valid as bytes.
        unsafe { std::slice::from_raw_parts(self.0.as_ptr() as *const u8, self.0.len() * 4) }
    }
}
