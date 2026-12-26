fn main() {
    // Only the desktop shell has a Tauri side to build. The library — which is what
    // the CLI's `--compare` mode links — compiles with the `desktop` feature off and
    // never sees `tauri.conf.json`.
    if std::env::var_os("CARGO_FEATURE_DESKTOP").is_some() {
        // For Windows, Tauri links the Visual C++ runtime statically, so that the
        // window starts on a machine without it. It does that by putting an empty
        // `msvcrt.lib` on the link path, and in a build of the whole workspace that
        // path reaches the command line and every test beside it, none of which can
        // then link. A shipped window is a release build and keeps the static
        // runtime; a debug build runs where the runtime is installed.
        let debug = std::env::var("PROFILE").is_ok_and(|profile| profile == "debug");
        let mut windows = tauri_build::WindowsAttributes::new();
        if debug {
            windows = windows.static_vc_runtime(false);
        }
        let attributes = tauri_build::Attributes::new().windows_attributes(windows);
        if let Err(error) = tauri_build::try_build(attributes) {
            panic!("the window's Tauri side did not build: {error:#}");
        }
    }
}
