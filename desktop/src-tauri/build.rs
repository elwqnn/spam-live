const COMMANDS: &[&str] = &[
    "get_status",
    "pair",
    "cancel_pair",
    "unlink",
    "set_folder",
    "set_autostart",
    "open",
    "tray_labels",
    "api",
    "browse",
    "restart",
    "set_overlay",
    "set_lang",
    "overlay_state",
    "overlay_decks",
    "overlay_pick",
    "overlay_hide",
];

fn main() {
    println!("cargo:rerun-if-env-changed=SPAM_SITE_URL");
    let release = std::env::var("PROFILE").is_ok_and(|p| p == "release");
    if release && !std::env::var("SPAM_SITE_URL").is_ok_and(|url| url.starts_with("https://")) {
        panic!("SPAM_SITE_URL must start with https:// in a release build");
    }
    let manifest = tauri_build::AppManifest::new().commands(COMMANDS);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(manifest)).expect("failed to run tauri-build")
}
