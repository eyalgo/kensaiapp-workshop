//! Required core dependency boundary.
use std::process::Command;

#[test]
fn core_production_dependencies_follow_qc5() {
    let output = Command::new("cargo")
        .args(["metadata", "--format-version", "1", "--no-deps", "--locked"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("cargo metadata starts");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let metadata: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("metadata is JSON");
    let package = metadata["packages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|package| package["name"] == "ka-desk-core")
        .unwrap();
    for dependency in package["dependencies"].as_array().unwrap() {
        if !dependency["kind"].is_null() {
            continue;
        }
        let name = dependency["name"].as_str().unwrap();
        if name == "mockall" {
            assert_eq!(dependency["optional"], true);
            assert_eq!(
                package["features"]["testing"],
                serde_json::json!(["dep:mockall"])
            );
            assert!(
                package["features"]["default"].is_null(),
                "testing mocks must not be enabled by default"
            );
        } else {
            assert_eq!(name, "serde", "QC-5 forbids production dependency {name}");
        }
    }
}
