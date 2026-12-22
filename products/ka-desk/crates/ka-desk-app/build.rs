//! Builds the page, then the Tauri context with an app manifest that names exactly the seven
//! commands the page may call (QC-26).

use std::path::PathBuf;
use std::process::Command;

/// The page's whole reach into the core.
const COMMANDS: [&str; 7] = [
    "read_view",
    "add_instance",
    "choose_instance_core",
    "remove_instance",
    "copy_path",
    "open_kensaiapp_help",
    "open_project",
];

/// The web package's folder, beside the crates folder.
fn web_folder() -> PathBuf {
    let manifest = std::env::var_os("CARGO_MANIFEST_DIR").expect("cargo sets the manifest folder");
    PathBuf::from(manifest).join("../../web")
}

/// Runs one `pnpm` command in the web package and stops the build with pnpm's own words.
fn pnpm(web: &std::path::Path, arguments: &[&str]) {
    let status = Command::new("pnpm")
        // Corepack selects the pinned pnpm from the process's working directory.
        .current_dir(web)
        .args(arguments)
        .status()
        .unwrap_or_else(|error| panic!("could not start pnpm: {error}"));
    assert!(status.success(), "pnpm {arguments:?} failed: {status}");
}

fn main() {
    let web = web_folder();
    for watched in ["src", "index.html", "vite.config.ts"] {
        println!("cargo:rerun-if-changed={}", web.join(watched).display());
    }
    pnpm(&web, &["exec", "vite", "build"]);
    // The test build embeds its own page, so it exists before the crate compiles.
    if std::env::var_os("CARGO_FEATURE_TEST_BRIDGE").is_some() {
        pnpm(
            &web,
            &[
                "exec",
                "vite",
                "build",
                "--mode",
                "test-bridge",
                "--outDir",
                "dist-test-bridge",
                "--emptyOutDir",
            ],
        );
    }

    let manifest = tauri_build::AppManifest::new().commands(&COMMANDS);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(manifest))
        .expect("the Tauri build failed");
}
