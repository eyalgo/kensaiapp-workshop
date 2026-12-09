//! Layer 2: the committed Tauri configuration, capability and manifests. Nothing here builds or
//! runs the program: each test reads a committed file (QC-19, QC-26, QC-40, CP-1, CP-35 to CP-38).

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use ka_desk_app::entrypoints::commands::REGISTERED;
use serde_json::Value;

fn crate_file(relative: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(relative)
}

fn read_text(relative: &str) -> String {
    fs::read_to_string(crate_file(relative)).unwrap_or_else(|error| panic!("{relative}: {error}"))
}

fn read_json(relative: &str) -> Value {
    serde_json::from_str(&read_text(relative)).unwrap_or_else(|error| panic!("{relative}: {error}"))
}

/// Every string anywhere in a JSON value.
fn strings_in(value: &Value, found: &mut Vec<String>) {
    match value {
        Value::String(text) => found.push(text.clone()),
        Value::Array(items) => items.iter().for_each(|item| strings_in(item, found)),
        Value::Object(fields) => fields.values().for_each(|field| strings_in(field, found)),
        _ => {}
    }
}

/// Every key anywhere in a JSON value.
fn keys_in(value: &Value, found: &mut Vec<String>) {
    match value {
        Value::Array(items) => items.iter().for_each(|item| keys_in(item, found)),
        Value::Object(fields) => {
            for (key, field) in fields {
                found.push(key.clone());
                keys_in(field, found);
            }
        }
        _ => {}
    }
}

#[test]
fn the_policy_holds_qc_19s_directives_and_names_no_tauri_added_source() {
    let config = read_json("tauri.conf.json");
    let policy = config["app"]["security"]["csp"]
        .as_object()
        .expect("the policy is written as directives");
    let directives: BTreeMap<&str, &str> = policy
        .iter()
        .map(|(name, sources)| (name.as_str(), sources.as_str().expect("sources are text")))
        .collect();

    assert_eq!(
        directives,
        BTreeMap::from([
            ("connect-src", "'none'"),
            ("default-src", "'none'"),
            ("font-src", "'self' https://fonts.gstatic.com"),
            ("script-src", "'self'"),
            ("style-src", "'self' https://fonts.googleapis.com"),
        ])
    );
    let written = directives.values().copied().collect::<Vec<_>>().join(" ");
    for added in [
        "unsafe-inline",
        "unsafe-eval",
        "ipc:",
        "ipc.localhost",
        "asset:",
        "sha256-",
        "nonce-",
    ] {
        assert!(!written.contains(added), "{added} is in the policy");
    }
}

#[test]
fn the_bundle_target_is_a_disk_image_and_the_signing_identity_is_a_dash() {
    let config = read_json("tauri.conf.json");

    assert_eq!(config["bundle"]["targets"], serde_json::json!(["dmg"]));
    assert_eq!(config["bundle"]["macOS"]["signingIdentity"], "-");
    assert_eq!(config["identifier"], "app.kensaiapp.ka-desk");
}

#[test]
fn there_is_no_updater_section_and_no_updater_dependency_anywhere() {
    let mut keys = Vec::new();
    keys_in(&read_json("tauri.conf.json"), &mut keys);
    assert!(keys.iter().all(|key| !key.contains("updater")), "{keys:?}");

    for manifest in [
        "Cargo.toml",
        "../ka-desk-core/Cargo.toml",
        "../../web/package.json",
    ] {
        assert!(
            !read_text(manifest).contains("updater"),
            "{manifest} names an updater"
        );
    }
}

#[test]
fn default_features_name_no_test_bridge() {
    let manifest = read_text("Cargo.toml");
    let default = manifest
        .lines()
        .find(|line| line.trim_start().starts_with("default"))
        .expect("the manifest states its default features");

    assert!(default.replace(' ', "").contains("default=[]"), "{default}");
    assert!(manifest.contains("test-bridge"), "the feature exists");
}

#[test]
fn the_capability_grants_none_of_the_forbidden_plugins() {
    let capability = read_json("capabilities/default.json");
    let mut granted = Vec::new();
    strings_in(&capability["permissions"], &mut granted);

    assert!(!granted.is_empty());
    for permission in &granted {
        let plugin = permission
            .split(':')
            .next()
            .expect("a permission has a name");
        for forbidden in [
            "shell",
            "fs",
            "http",
            "process",
            "opener",
            "updater",
            "dialog",
            "clipboard-manager",
        ] {
            assert_ne!(plugin, forbidden, "{permission} is granted to the page");
            assert!(
                !permission.starts_with(&format!("{forbidden}:")),
                "{permission}"
            );
        }
    }
}

#[test]
fn the_registered_commands_are_within_qc_26s_list() {
    let allowed = [
        "read_view",
        "add_instance",
        "choose_instance_core",
        "remove_instance",
        "copy_path",
        "open_kensaiapp_help",
        "open_project",
    ];
    assert_eq!(REGISTERED.len(), 7);
    assert!(REGISTERED.contains(&"open_project"));
    assert!(REGISTERED.iter().all(|name| allowed.contains(name)));

    let capability = read_json("capabilities/default.json");
    let mut granted = Vec::new();
    strings_in(&capability["permissions"], &mut granted);
    granted.sort();
    let mut expected: Vec<String> = REGISTERED
        .iter()
        .map(|name| format!("allow-{}", name.replace('_', "-")))
        .collect();
    expected.sort();
    assert_eq!(granted, expected);

    let build_script = read_text("build.rs");
    for name in REGISTERED {
        assert!(
            build_script.contains(&format!("\"{name}\"")),
            "{name} is not in build.rs"
        );
    }
}

#[test]
fn the_capability_grants_exactly_the_seven_registered_commands() {
    let capability = read_json("capabilities/default.json");
    let mut granted = Vec::new();
    strings_in(&capability["permissions"], &mut granted);
    assert_eq!(granted.len(), 7);
    assert!(granted.contains(&"allow-open-project".to_owned()));
    for permission in &granted {
        assert!(
            permission.starts_with("allow-"),
            "{permission} is not one of the app's own commands"
        );
        let plugin = permission
            .split(':')
            .next()
            .expect("a permission has a name");
        for forbidden in ["shell", "fs", "http", "process", "opener", "updater"] {
            assert_ne!(plugin, forbidden, "{permission}");
            assert!(
                !permission.starts_with(&format!("{forbidden}:")),
                "{permission}"
            );
        }
    }
}

#[test]
fn the_window_is_maximized_resizable_and_not_fullscreen() {
    let config = read_json("tauri.conf.json");
    let windows = config["app"]["windows"]
        .as_array()
        .expect("windows are listed");

    assert_eq!(windows.len(), 1);
    assert_eq!(windows[0]["maximized"], true);
    assert_eq!(windows[0]["resizable"], true);
    assert_eq!(windows[0]["fullscreen"], false);
}
