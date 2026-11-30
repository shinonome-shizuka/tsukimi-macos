#[cfg(target_os = "macos")]
fn configure_bundle() {
    let Some(resources) = std::env::current_exe()
        .ok()
        .and_then(|exe| Some(exe.parent()?.parent()?.join("Resources")))
        .filter(|dir| dir.join("gschemas.compiled").is_file())
    else {
        return;
    };

    // Before GTK or the Tokio runtime starts any threads.
    unsafe {
        std::env::set_var("GSETTINGS_SCHEMA_DIR", resources);
        if let Some(share) = option_env!("TSUKIMI_MACOS_SHAREDIR") {
            let system = std::env::var_os("XDG_DATA_DIRS")
                .unwrap_or_else(|| "/usr/local/share:/usr/share".into());
            let dirs = std::iter::once(std::path::PathBuf::from(share))
                .chain(std::env::split_paths(&system));
            if let Ok(paths) = std::env::join_paths(dirs) {
                std::env::set_var("XDG_DATA_DIRS", paths);
            }
        }
    }
}

fn main() -> gtk::glib::ExitCode {
    #[cfg(target_os = "macos")]
    configure_bundle();
    tsukimi::run()
}
