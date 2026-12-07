//! Offline ARM64 setup. The embedded MSI owns installation and maintenance.
#![windows_subsystem = "windows"]

fn main() {
    // Retain a self-describing record so the independent release inspector
    // can extract the MSI from the finished PE and verify its exact bytes.
    let manifest = std::hint::black_box(concat!(
        "TR300:MSI:",
        env!("TR300_SETUP_SIZE"),
        ":",
        env!("TR300_SETUP_SHA256"),
        ":END"
    ));
    let payload = include_bytes!(env!("TR300_SETUP_MSI"));
    let entry = manifest
        .strip_prefix("TR300:MSI:")
        .and_then(|s| s.strip_suffix(":END"))
        .and_then(|s| s.split_once(':'));
    let Some((size, digest)) = entry else {
        std::process::exit(1620)
    };
    if size.parse::<usize>() != Ok(payload.len()) {
        std::process::exit(1620)
    }
    let code = tr300::update::run_native_setup(payload, digest);
    std::process::exit(code);
}
