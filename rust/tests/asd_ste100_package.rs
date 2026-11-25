//! Package provenance checks: no Python runtime or live network required.
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{fs, path::PathBuf};

fn package() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../plugins/asd-ste100")
}

#[test]
fn upstream_copies_match_recorded_digests_and_license_is_installable() {
    let root = package();
    let manifest: Value =
        serde_json::from_slice(&fs::read(root.join("upstream.json")).unwrap()).unwrap();
    assert_eq!(
        manifest["repository"],
        "https://github.com/danyuchn/asd-ste100-skill"
    );
    assert_eq!(
        manifest["revision"],
        "d714e5364e16825dbb6fe7194671d6a435e9fb3f"
    );
    for (path, entry) in manifest["unchanged_files"].as_object().unwrap() {
        let digest = format!("{:x}", Sha256::digest(fs::read(root.join(path)).unwrap()));
        assert_eq!(digest, entry["sha256"].as_str().unwrap(), "{path}");
    }
    let license = fs::read_to_string(root.join("skills/asd-ste100/LICENSE")).unwrap();
    assert!(license.contains("Copyright (c) 2026 Dustin Yuchen Teng"));
    assert_eq!(license, fs::read_to_string(root.join("LICENSE")).unwrap());
}

#[test]
fn adaptation_keeps_relaxed_default_and_required_resources() {
    let skill_root = package().join("skills/asd-ste100");
    let text = fs::read_to_string(skill_root.join("SKILL.md")).unwrap();
    for required in [
        "Default to **Relaxed STE**",
        "Strict only on explicit request",
        "## Explain a new topic",
        "preserve all code blocks, inline code, commands",
        "## Optional linter",
        "In relaxed mode, tense changes are optional clarity edits",
        "asking for reasoning does not request strict STE",
        "Mode: <selected mode: Relaxed or Strict>",
        "author: Dustin Yuchen Teng; adapted by Bharath Kumar Ravichandran",
    ] {
        assert!(text.contains(required), "missing: {required}");
    }
    for obsolete in ["infer it from the text type", "In STE-flavored mode, flag"] {
        assert!(!text.contains(obsolete), "stale policy: {obsolete}");
    }
    for file in [
        "references/writing-rules.md",
        "examples/before-after.md",
        "examples/linter-edge-cases.md",
        "scripts/ste-lint.py",
        "LICENSE",
    ] {
        assert!(skill_root.join(file).is_file(), "missing resource: {file}");
    }
}
