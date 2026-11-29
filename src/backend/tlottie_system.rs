//! Backend on top of the system libtlottie (C API, `tlottie.h`).

use std::time::Duration;

use gtk::gdk;
use gtk::gio;
use gtk::glib;

use super::{Frame, Info, Options};

#[repr(C)]
struct TLottieInstance {
    _private: [u8; 0],
}

#[repr(C)]
struct TLottieColorReplacement {
    source_color: u32,
    target_color: u32,
}

const TLOTTIE_FITZ_NONE: u32 = 0;
const TLOTTIE_CHANNEL_BGRA: u32 = 1;

extern "C" {
    fn tlottie_new_with_options(
        json_ptr: *const u8,
        json_len: usize,
        fitz_modifier: u32,
        replacements: *const std::ffi::c_void,
        replacements_len: usize,
        color_replacements: *const TLottieColorReplacement,
        color_replacements_len: usize,
        channel_order: u32,
    ) -> *mut TLottieInstance;
    fn tlottie_drop(renderer: *mut TLottieInstance);
    fn tlottie_width(renderer: *const TLottieInstance) -> u32;
    fn tlottie_height(renderer: *const TLottieInstance) -> u32;
    fn tlottie_frame_rate(renderer: *const TLottieInstance) -> f32;
    fn tlottie_frame_count(renderer: *const TLottieInstance) -> u32;
    fn tlottie_render(
        renderer: *mut TLottieInstance,
        frame: f32,
        width: u32,
        height: u32,
        out: *mut u32,
        out_len: usize,
        antialias: u32,
    ) -> i32;
}

pub struct Renderer(*mut TLottieInstance);

impl Renderer {
    pub fn open(file: &gio::File) -> (Self, Info) {
        Self::open_with_options(file, &Options::default())
    }

    pub fn open_with_options(file: &gio::File, options: &Options) -> (Self, Info) {
        let json = super::load_json(file);

        // TLOTTIE_FITZ_TYPE_12..TLOTTIE_FITZ_TYPE_6 are 1..5, as SkinTone.
        let fitz = options
            .skin_tone
            .map_or(TLOTTIE_FITZ_NONE, |tone| tone as u32);
        let colors: Vec<_> = options
            .color_replacements
            .iter()
            .map(|&(source_color, target_color)| TLottieColorReplacement {
                source_color,
                target_color,
            })
            .collect();

        // SAFETY: the pointers and lengths describe the live `json` and
        // `colors` buffers; no layer replacements are passed.
        let ptr = unsafe {
            tlottie_new_with_options(
                json.as_ptr(),
                json.len(),
                fitz,
                std::ptr::null(),
                0,
                if colors.is_empty() {
                    std::ptr::null()
                } else {
                    colors.as_ptr()
                },
                colors.len(),
                TLOTTIE_CHANNEL_BGRA,
            )
        };
        assert!(
            !ptr.is_null(),
            "LottieAnimationPaintable: unsupporded file type"
        );

        // SAFETY: `ptr` is a valid instance.
        let info = unsafe {
            Info {
                frame_delay: Duration::from_secs_f64(1.0 / tlottie_frame_rate(ptr) as f64),
                totalframe: tlottie_frame_count(ptr) as usize,
                default_size: (tlottie_width(ptr) as i32, tlottie_height(ptr) as i32),
            }
        };

        (Self(ptr), info)
    }

    pub fn render(&mut self, frame_num: usize, width: i32, height: i32) -> Frame {
        let mut pixels = vec![0u32; width as usize * height as usize];

        // SAFETY: `pixels` holds `width * height` words, `self.0` is valid.
        let status = unsafe {
            tlottie_render(
                self.0,
                frame_num as f32,
                width as u32,
                height as u32,
                pixels.as_mut_ptr(),
                pixels.len(),
                1,
            )
        };
        if status != 0 {
            glib::g_warning!("gtk-tlottie", "tlottie_render failed: {status}");
        }

        Frame {
            bytes: glib::Bytes::from_owned(U32Pixels(pixels)),
            format: gdk::MemoryFormat::B8g8r8a8Premultiplied,
        }
    }
}

impl Drop for Renderer {
    fn drop(&mut self) {
        // SAFETY: the instance came from `tlottie_new_with_options`.
        unsafe { tlottie_drop(self.0) }
    }
}

struct U32Pixels(Vec<u32>);

impl AsRef<[u8]> for U32Pixels {
    fn as_ref(&self) -> &[u8] {
        // SAFETY: any initialized u32 slice is valid as bytes.
        unsafe { std::slice::from_raw_parts(self.0.as_ptr() as *const u8, self.0.len() * 4) }
    }
}
