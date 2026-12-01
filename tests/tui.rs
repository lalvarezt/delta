// These run the delta binary, which prints nothing when CI runs the Linux ARM tests under emulation
// with cross.
#![cfg(all(
    feature = "gitu",
    not(all(target_os = "linux", any(target_arch = "arm", target_arch = "aarch64")))
))]

use std::process::{Command, Output};
use std::{env, fs, process};

#[test]
fn test_gitu_is_an_alias_of_tui() {
    for arg in ["--version", "--help"] {
        assert_eq!(delta(&["--gitu", arg]), delta(&["--tui", arg]));
    }
}

#[test]
fn test_tui_help_uses_tui() {
    // --tui, as delta 0.22.0 ran the TUI, still does.
    for tui in ["tui", "--tui"] {
        let help = String::from_utf8(delta(&[tui, "--help"]).stdout).unwrap();
        assert!(help.contains("Usage: delta tui"), "{}", help);
    }
}

#[test]
fn test_agent_instructions_are_the_tuis() {
    let dir = env::temp_dir().join(format!("delta-test-agent-instructions-{}", process::id()));
    fs::create_dir(&dir).unwrap();
    let repo = git2::Repository::init(&dir).unwrap();
    let mut config = git2::Config::open(&repo.path().join("config")).unwrap();
    let instructions = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_delta"))
            .current_dir(&dir)
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .args(args)
            .output()
            .unwrap()
    };
    config.set_bool("delta.experimental", false).unwrap();
    let alias_disabled = instructions(&["--agent-instructions"]);
    let tui_disabled = instructions(&["tui", "--agent-instructions"]);
    config.set_bool("delta.experimental", true).unwrap();
    let alias_enabled = instructions(&["--agent-instructions"]);
    let tui_enabled = instructions(&["tui", "--agent-instructions"]);
    drop(config);
    drop(repo);
    fs::remove_dir_all(&dir).unwrap();

    assert_eq!(alias_disabled, tui_disabled);
    assert_eq!(alias_disabled.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&alias_disabled.stderr).contains("experimental"));
    assert_eq!(alias_enabled, tui_enabled);
    assert!(alias_enabled.status.success(), "{:?}", alias_enabled);
    let text = String::from_utf8(alias_enabled.stdout).unwrap();
    assert!(text.starts_with("---\nname: "), "{}", text);
}

fn delta(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_delta"))
        .args(args)
        .output()
        .unwrap()
}
