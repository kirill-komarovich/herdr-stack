use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_herdr-stack"))
        .args(args)
        .env_remove("HERDR_STACK_LOG")
        .output()
        .expect("herdr-stack runs")
}

#[test]
fn tail_mode_is_selected_by_argv_and_says_what_it_is_missing() {
    let output = run(&["tail"]);
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("HERDR_STACK_LOG"), "tail said {stderr}");
}

#[test]
fn the_tui_refuses_to_start_without_a_terminal() {
    let output = run(&[]);
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("needs a terminal"), "{stderr}");
}

#[test]
fn the_skill_flag_prints_a_skill_file_and_nothing_else() {
    for (args, name) in [
        (&["--skill"][..], "herdr-stack"),
        (&["--skill", "manifest"][..], "herdr-stack-manifest"),
    ] {
        let output = run(args);
        assert_eq!(output.status.code(), Some(0), "{args:?}");
        assert!(output.stderr.is_empty(), "{args:?}");
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            stdout.starts_with(&format!("---\nname: {name}\n")),
            "{args:?} said {stdout}"
        );
    }
}

#[test]
fn unknown_argv_exits_non_zero_with_a_usage_line() {
    for args in [
        &["serve"][..],
        &["--help"][..],
        &["tail", "extra"][..],
        &["--skill", "nope"][..],
    ] {
        let output = run(args);
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert!(output.stdout.is_empty(), "{args:?}");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.contains("usage: herdr-stack"),
            "{args:?} said {stderr}"
        );
    }
}
