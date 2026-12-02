use std::{
    io::Write,
    process::{Command, Stdio},
};

fn session(args: &[&str], input: &str) -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_sanmin"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "{:?}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn redirected_default_is_the_catalog_and_help_explains_interactive_mode() {
    assert_eq!(session(&[], ""), session(&["目錄"], ""));
    assert!(session(&["--help"], "").contains("互動"));
}

#[test]
fn retry_an_invalid_choice_then_change_one_vote() {
    // Main menu, then one vote each from 阿山, 阿海 and 阿禾.
    let result = session(&["互動"], "99\n1\noops\n1\n1\n2\n1\n1\n2\n2\nq\n");
    let first = "地主實收 120 元，公庫入帳 40 元";
    let second = "地主實收 160 元，公庫入帳 0 元";
    let (_, after_first) = result.split_once(first).expect("第一輪通過修法");
    assert!(after_first.contains(second), "第二輪否決修法");
    assert_eq!(result.matches(first).count(), 1);
    assert_eq!(result.matches(second).count(), 1);
}

#[test]
fn return_home_mid_ballot_then_start_a_fresh_vote() {
    let result = session(&["互動"], "1\n1\nb\n1\n2\n2\n2\nq\n");
    assert!(result.contains("0 票贊成、3 票反對"));
    assert_eq!(result.matches("地主實收 160 元，公庫入帳 0 元").count(), 1);
    assert!(!result.contains("地主實收 120 元，公庫入帳 40 元"));
}

#[test]
fn eof_and_quit_close_an_incomplete_ballot() {
    for inputs in ["", "1\n", "1\n1\n1\n", "1\n1\nq\n1\n1\n2\n"] {
        let result = session(&["互動"], inputs);
        assert!(!result.contains("成交適用《"), "{inputs:?}");
    }
}

#[test]
fn guided_lecture_scenarios_match_the_direct_command() {
    let result = session(&["互動"], "2\n3\n3\n3\n3\nq\n");
    let comparison = session(&["推演", "民生", "3"], "");
    assert!(result.contains(comparison.trim_end()));
}

#[test]
fn guided_land_valuation_accepts_custom_values_and_recovers_from_bad_input() {
    let result = session(&["互動"], "3\n3\n1\nabc\n200\n500\n101\n3\nq\n");
    let report = session(&["模擬", "民生", "200", "500", "3"], "");
    assert!(result.contains(report.trim_end()));
}

#[test]
fn rejected_recall_can_be_retried_without_restarting_the_session() {
    let result = session(&["互動"], "3\n2\n1\n阿海\n2\n阿禾\n2\n阿海\nq\n");
    let (_, after_election) = result.split_once("現由阿海任職").unwrap();
    let (_, after_rejection) = after_election.split_once("被罷免者並未擔任此職").unwrap();
    assert!(after_rejection.contains("公職出缺"));
}
