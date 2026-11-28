use std::io::Read;

use flate2::read::GzDecoder;

/// Renders a frame of a Telegram sticker (.tgs) with the system rlottie.
#[test]
fn render_tgs() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/examples/animations/AuthorizationStateWaitRegistration.tgs"
    );
    let data = std::fs::read(path).unwrap();
    let mut json = String::new();
    GzDecoder::new(&*data).read_to_string(&mut json).unwrap();

    let mut animation = rlottie::Animation::from_data(json, "render_tgs", "").unwrap();
    assert!(animation.totalframe() > 1);

    let mut surface = rlottie::Surface::new(rlottie::Size::new(128, 128));
    animation.render(animation.totalframe() / 2, &mut surface);
    assert!(surface.data().iter().any(|px| px.a != 0));
}
