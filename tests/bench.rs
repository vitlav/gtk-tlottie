use std::time::Instant;

use gtk::gio;
use gtk_rlottie::backend::Renderer;

/// Renders all frames of the files from `BENCH_FILES` (colon-separated) and
/// prints the time per frame. Writes the middle frame to `BENCH_OUT`.
/// Run: `BENCH_FILES=a.tgs:b.json cargo test --release --test bench -- --ignored --nocapture`.
#[test]
#[ignore]
fn bench() {
    let Ok(files) = std::env::var("BENCH_FILES") else {
        return;
    };
    let out = std::env::var("BENCH_OUT").ok();

    for (n, path) in files.split(':').enumerate() {
        let (mut renderer, info) = Renderer::open(&gio::File::for_path(path));
        let size = 256;

        let start = Instant::now();
        let mut frames = 0;
        for _ in 0..3 {
            for frame in 0..info.totalframe {
                renderer.render(frame, size, size);
                frames += 1;
            }
        }
        let per_frame = start.elapsed().as_secs_f64() * 1000.0 / frames as f64;
        println!("{path}: {frames} frames, {per_frame:.3} ms/frame at {size}x{size}");

        if let Some(out) = &out {
            let frame = renderer.render(info.totalframe / 2, size, size);
            std::fs::write(format!("{out}.{n}"), &*frame.bytes).unwrap();
        }
    }
}
