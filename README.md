# gtk-rlottie-rs

gtk Widget that renders lottie animations and telegram stickers using rlottie

use `cargo run --example hello` to run example

Rendering backends are selected by cargo features. Features are additive, so pick
one with `default-features = false`; if several are enabled the first in this
table wins.

| Feature | Renderer | Where it comes from |
|---|---|---|
| `backend-tlottie` (default) | tlottie, the renderer of Telegram Desktop since 7.2.0 (<https://github.com/dkaraush/tlottie>) | system `libtlottie` (`libtlottie-devel`, pkg-config `tlottie`), C API |
| `backend-tlottie-bundled` | the same tlottie | `tlottie` Rust crate v1.0.6 from git, linked statically; no system library, needs network once (`cargo fetch`) |
| `backend-rlottie` | rlottie (<https://github.com/desktop-app/rlottie>) | system `librlottie` (`librlottie-devel`, pkg-config `rlottie`) through the `rlottie` crate with `default-features = false` |
| `backend-rlottie-vendored` | Samsung rlottie | `rlottie/vendor-samsung`: sources are cloned and built with cmake during the build (network, git, cmake) |
| `backend-rlottie-vendored-telegram` | Telegram rlottie fork | `rlottie/vendor-telegram`: same, from msrd0/rlottie-telegram |

Distribution packages use the system libraries (`backend-tlottie`, or
`backend-rlottie`); Flatpak or a single-file binary uses `backend-tlottie-bundled`
(or `backend-rlottie-vendored*`). `backend-rlottie` needs `rlottie-sys` with the
`include_paths` build.rs fix (newer than 0.2.12 from crates.io), see
<https://codeberg.org/msrd0/rlottie-rs>.

Example: `cargo build --no-default-features --features backend-tlottie-bundled`.

Animations for examples are taken from the [Unigram repo](https://github.com/UnigramDev/Unigram/tree/develop/Unigram/Unigram/Assets/Animations)

## License

The upstream repository does not state a license. This fork is distributed
under GPL-3.0-or-later, as declared in `Cargo.toml` (same as Paper Plane).
