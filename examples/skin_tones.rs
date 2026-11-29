use gtk::glib;
use gtk::prelude::*;
use gtk_tlottie::{self as tlt, SkinTone};

const APP_ID: &str = "com.github.yuraiz.RltSkinTones";
const HAND: &str = "examples/animations/AuthorizationStateWaitRegistration.tgs";

const TONES: [Option<SkinTone>; 6] = [
    None,
    Some(SkinTone::Type12),
    Some(SkinTone::Type3),
    Some(SkinTone::Type4),
    Some(SkinTone::Type5),
    Some(SkinTone::Type6),
];

fn main() {
    let app = gtk::Application::builder().application_id(APP_ID).build();
    app.connect_activate(build_ui);
    app.run();
}

fn hand() -> tlt::Animation {
    let animation = tlt::Animation::from_filename(HAND);
    animation.set_size_request(96, 96);
    animation.set_loop(true);
    animation.play();
    animation
}

fn build_ui(app: &gtk::Application) {
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 6);

    // Set right after creation: the file is parsed once.
    for tone in TONES {
        let animation = hand();
        animation.set_skin_tone(tone);
        row.append(&animation);
    }

    // The gray sleeve made red.
    let animation = hand();
    animation.set_color_replacements(&[(0x707070, 0xff0000)]);
    row.append(&animation);

    // Changed while playing: the animation is reloaded.
    let animation = hand();
    row.append(&animation);
    let mut index = 0;
    glib::timeout_add_seconds_local(1, move || {
        index = (index + 1) % TONES.len();
        animation.set_skin_tone(TONES[index]);
        glib::ControlFlow::Continue
    });

    let window = gtk::ApplicationWindow::builder()
        .application(app)
        .title("Skin tones")
        .child(&row)
        .build();
    window.present();
}
