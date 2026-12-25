use std::process::Command;
const STORY: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../examples/glass-lantern.loom"
);
fn call(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_storyloom"))
        .args(args)
        .output()
        .unwrap()
}
#[test]
fn validate_and_replay() {
    assert!(call(&["validate", STORY]).status.success());
    let result = call(&["replay", STORY, "next", "next", "0", "back", "1"]);
    assert!(result.status.success());
    assert!(String::from_utf8_lossy(&result.stdout).contains("sending signals"));
    let choices = call(&["replay", STORY, "next", "next"]);
    assert!(String::from_utf8_lossy(&choices.stdout).contains("0: Give Mira"));
    let end = call(&[
        "replay", STORY, "next", "next", "0", "next", "next", "next", "0", "next", "next",
    ]);
    assert!(String::from_utf8_lossy(&end.stdout).contains("End"));
    for args in [
        vec!["validate", "/definitely-missing.loom"],
        vec!["replay", STORY, "bad"],
        vec!["replay", STORY, "0"],
        vec!["bad"],
        vec!["bad", STORY],
        vec!["bad", STORY, "next"],
    ] {
        assert!(!call(&args).status.success());
    }
}

#[test]
fn validates_complete_portable_project() {
    let path =
        std::env::temp_dir().join(format!("storyloom-cli-project-{}.json", std::process::id()));
    std::fs::write(
        &path,
        r#"{"format":"storyloom-project-v1","title":"Menu","source":"scene start|room\nend"}"#,
    )
    .unwrap();
    let result = call(&["validate-project", path.to_str().unwrap()]);
    assert!(result.status.success());
    assert!(String::from_utf8_lossy(&result.stdout).contains("Project valid"));
    std::fs::write(
        &path,
        r#"{"format":"storyloom-project-v1","title":"Menu","source":"scene start|room\ngo start"}"#,
    )
    .unwrap();
    assert!(
        !call(&["validate-project", path.to_str().unwrap()])
            .status
            .success()
    );
    std::fs::write(&path, "{}").unwrap();
    assert!(
        !call(&["validate-project", path.to_str().unwrap()])
            .status
            .success()
    );
    std::fs::remove_file(&path).unwrap();
    assert!(
        !call(&["validate-project", path.to_str().unwrap()])
            .status
            .success()
    );
}
