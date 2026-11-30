use std::io::Read;
use std::process::{Command, Stdio};

#[test]
fn a_closed_stdout_ends_the_process_without_a_panic() {
    // completions needs no items repo and prints far more than a pipe buffer.
    let mut child = Command::new(env!("CARGO_BIN_EXE_wska"))
        .args(["completions", "bash"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    drop(child.stdout.take());
    let mut stderr = String::new();
    child
        .stderr
        .take()
        .unwrap()
        .read_to_string(&mut stderr)
        .unwrap();
    child.wait().unwrap();
    assert!(!stderr.contains("panicked"), "{stderr}");
}

#[test]
fn resolve_prints_json_on_stdout() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path();
    let skill = root.join("skills/review");
    std::fs::create_dir_all(&skill).unwrap();
    std::fs::write(skill.join("SKILL.md"), "---\ndescription: Reviews.\n---\n").unwrap();
    std::fs::write(root.join("profiles.toml"), "").unwrap();
    std::fs::write(root.join("vendor.toml"), "").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_wska"))
        .args(["resolve", "--item", "review"])
        .env("WSKA_REPO", root)
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let items: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(items[0]["name"], "review");
    assert_eq!(items[0]["kind"], "skill");
    assert_eq!(items[0]["description"], "Reviews.");
    assert!(std::path::Path::new(items[0]["path"].as_str().unwrap()).is_absolute());
}
