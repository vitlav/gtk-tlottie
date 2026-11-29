use gtk::gio;
use gtk_tlottie::backend::Renderer;

/// Renders a frame of a Telegram sticker (.tgs) with the system renderer.
#[test]
fn render_tgs() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/examples/animations/AuthorizationStateWaitRegistration.tgs"
    );
    let file = gio::File::for_path(path);

    let (mut renderer, info) = Renderer::open(&file);
    assert!(info.totalframe > 1);
    assert!(info.default_size.0 > 0 && info.default_size.1 > 0);

    let frame = renderer.render(info.totalframe / 2, 128, 128);
    assert_eq!(frame.bytes.len(), 128 * 128 * 4);
    assert!(frame.bytes.as_chunks::<4>().0.iter().any(|px| px[3] != 0));
}
