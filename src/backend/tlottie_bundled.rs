//! Backend on top of the `tlottie` Rust crate linked statically.

use std::time::Duration;

use gtk::gdk;
use gtk::gio;
use gtk::glib;

use super::{Frame, Info, Options};
use crate::SkinTone;

pub struct Renderer(tlottie::CPURenderer);

impl Renderer {
    pub fn open(file: &gio::File) -> (Self, Info) {
        Self::open_with_options(file, &Options::default())
    }

    pub fn open_with_options(file: &gio::File, options: &Options) -> (Self, Info) {
        let json = super::load_json(file);

        let options = tlottie::ParseOptions {
            fitz_modifier: options
                .skin_tone
                .map_or(tlottie::FitzModifier::None, fitz_modifier),
            source_color_replacements: options
                .color_replacements
                .iter()
                .map(
                    |&(source_color, target_color)| tlottie::SourceColorReplacement {
                        source_color,
                        target_color,
                    },
                )
                .collect(),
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
            glib::g_warning!("gtk-tlottie", "tlottie render failed: {err:?}");
        }

        Frame {
            bytes: glib::Bytes::from_owned(U32Pixels(pixels)),
            format: gdk::MemoryFormat::B8g8r8a8Premultiplied,
        }
    }
}

fn fitz_modifier(tone: SkinTone) -> tlottie::FitzModifier {
    match tone {
        SkinTone::Type12 => tlottie::FitzModifier::Type12,
        SkinTone::Type3 => tlottie::FitzModifier::Type3,
        SkinTone::Type4 => tlottie::FitzModifier::Type4,
        SkinTone::Type5 => tlottie::FitzModifier::Type5,
        SkinTone::Type6 => tlottie::FitzModifier::Type6,
    }
}

struct U32Pixels(Vec<u32>);

impl AsRef<[u8]> for U32Pixels {
    fn as_ref(&self) -> &[u8] {
        // SAFETY: any initialized u32 slice is valid as bytes.
        unsafe { std::slice::from_raw_parts(self.0.as_ptr() as *const u8, self.0.len() * 4) }
    }
}
