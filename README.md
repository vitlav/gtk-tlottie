# gtk-rlottie-rs

gtk Widget that renders lottie animations and telegram stickers using rlottie

use `cargo run --example hello` to run example

Rendering backends (cargo features, both use system libraries found via pkg-config):

- `backend-tlottie` (default): `libtlottie` (`libtlottie-devel`), the renderer of
  Telegram Desktop since 7.2.0 (<https://github.com/dkaraush/tlottie>), through its C API.
- `backend-rlottie`: `librlottie` (<https://github.com/desktop-app/rlottie>,
  `librlottie-devel`) through the `rlottie` crate with `default-features = false`
  (no vendored build). This needs `rlottie-sys` with the `include_paths` build.rs fix
  (newer than 0.2.12 from crates.io), see <https://codeberg.org/msrd0/rlottie-rs>.

Build with rlottie: `cargo build --no-default-features --features backend-rlottie`.

Animations for examples are taken from the [Unigram repo](https://github.com/UnigramDev/Unigram/tree/develop/Unigram/Unigram/Assets/Animations)

## License

The upstream repository does not state a license. This fork is distributed
under GPL-3.0-or-later, as declared in `Cargo.toml` (same as Paper Plane).
