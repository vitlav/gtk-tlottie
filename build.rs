fn main() {
    if std::env::var_os("CARGO_FEATURE_BACKEND_TLOTTIE").is_some() {
        pkg_config::Config::new()
            .probe("tlottie")
            .expect("Unable to find tlottie (libtlottie-devel)");
    }
}
