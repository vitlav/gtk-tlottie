# gtk-tlottie

gtk Widget that renders lottie animations and telegram stickers using tlottie

use `cargo run --example hello` to run example

Built on gtk-rs 0.11 (gtk4 0.11, glib 0.22); requires GTK >= 4.10 and Rust >= 1.92.

This is a fork of <https://github.com/paper-plane-developers/gtk-rlottie-rs>
(last upstream release v0.9.0) that switched from rlottie to tlottie.

Rendering backends are selected by cargo features (use `default-features = false`
to pick the bundled one; if both are enabled the system library wins). Both use
tlottie, the renderer of Telegram Desktop since 7.2.0 (<https://github.com/dkaraush/tlottie>).

| Feature | Where tlottie comes from |
|---|---|
| `backend-tlottie` (default) | system `libtlottie` (`libtlottie-devel`, pkg-config `tlottie`), C API |
| `backend-tlottie-bundled` | `tlottie` Rust crate v1.0.6 from git, linked statically; no system library, needs network once (`cargo fetch`) |

Distribution packages use `backend-tlottie`; Flatpak or a single-file binary uses
`backend-tlottie-bundled`.

Example: `cargo build --no-default-features --features backend-tlottie-bundled`.

Animated emoji can be drawn with a skin tone, as in Telegram Desktop:
`Animation::set_skin_tone(SkinTone::from_modifier('\u{1F3FD}'))` takes the
colors from the `fitz` table of the animation. `Animation::set_color_replacements()`
replaces exact `0xRRGGBB` colors. Both backends support them; set them right
after creating the widget, a later change reparses the animation
(`cargo run --example skin_tones`).

Animations for examples are taken from the [Unigram repo](https://github.com/UnigramDev/Unigram/tree/develop/Unigram/Unigram/Assets/Animations)

## License

The upstream repository does not state a license. This fork is distributed
under GPL-3.0-or-later, as declared in `Cargo.toml` (same as Paper Plane).
