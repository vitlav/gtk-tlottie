# gtk-rlottie-rs

gtk Widget that renders lottie animations and telegram stickers using rlottie

use `cargo run --example hello` to run example

The crate links to the system rlottie library found via pkg-config (`rlottie`),
the vendored build of the `rlottie` crate is disabled (`default-features = false`).
For Telegram stickers use the Telegram Desktop fork of rlottie
(<https://github.com/desktop-app/rlottie>, `librlottie-devel` in ALT Linux).
This needs `rlottie-sys` with the `include_paths` build.rs fix (newer than 0.2.12
from crates.io), see <https://codeberg.org/msrd0/rlottie-rs>.

Animations for examples are taken from the [Unigram repo](https://github.com/UnigramDev/Unigram/tree/develop/Unigram/Unigram/Assets/Animations)

## License

The upstream repository does not state a license. This fork is distributed
under GPL-3.0-or-later, as declared in `Cargo.toml` (same as Paper Plane).
