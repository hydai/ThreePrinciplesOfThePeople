use sanmin::book::{PREFACE, Principle};
use std::process::{Command, Output};

fn invoke(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_sanmin"))
        .args(args)
        .output()
        .expect("執行 sanmin")
}

fn success(args: &[&str]) -> String {
    let output = invoke(args);
    assert!(
        output.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn full_book_prints_every_transcript_in_order() {
    let full = success(&["讀", "全書"]);
    let mut remaining = full.as_str();
    for text in std::iter::once(PREFACE.text).chain(
        Principle::ALL
            .into_iter()
            .flat_map(Principle::chapters)
            .map(|ch| ch.transcript.text),
    ) {
        let (heading, rest) = remaining.split_once(text).expect("整篇原文應依次出現");
        assert!(!heading.trim().is_empty() && heading.trim().lines().count() == 1);
        remaining = rest;
    }
    assert!(remaining.is_empty());
}

#[test]
fn arguments_and_scenarios_can_be_selected_from_the_command_line() {
    for ch in Principle::ALL.into_iter().flat_map(Principle::chapters) {
        let name = ch.principle.to_string();
        let number = ch.number.to_string();
        let first = success(&["導讀", &name, &number, "1"]);
        assert!(first.contains(ch.passages().unwrap()[0].text));
        for (scenario_number, scenario) in ["1", "2"].iter().zip(&ch.lesson.scenarios) {
            let result = success(&["推演", &name, &number, scenario_number]);
            assert!(result.contains(scenario.label) && result.contains(&scenario.run()));
        }
    }
}

#[test]
fn republic_ballots_determine_the_law_applied_to_the_same_sale() {
    for (ballots, law, settlement) in [
        (
            ["000", "001", "010", "100"],
            "成交適用《增值歸地主》",
            "地主實收 160 元，公庫入帳 0 元",
        ),
        (
            ["011", "101", "110", "111"],
            "成交適用《自然漲價歸公》",
            "地主實收 120 元，公庫入帳 40 元",
        ),
    ] {
        for ballot in ballots {
            let result = success(&["模擬", "共和國", ballot]);
            assert!(result.contains(law), "{ballot}: {result}");
            assert!(result.contains(settlement), "{ballot}: {result}");
        }
    }
}

#[test]
fn republic_default_matches_110_and_points_back_to_both_lectures() {
    let result = success(&["模擬", "共和國"]);
    assert_eq!(result, success(&["模擬", "共和國", "110"]));
    assert!(result.contains("讀 民權 6"));
    assert!(result.contains("讀 民生 2"));
    assert!(success(&["模擬"]).contains("模擬 共和國"));
    assert!(success(&["--help"]).contains("模擬 共和國"));
}

#[test]
fn invalid_input_returns_a_diagnostic_and_failure_status() {
    for args in [
        &["讀", "民生", "5"][..],
        &["導讀", "自序", "0"],
        &["推演", "民權", "6", "3"],
        &["模擬", "民生", "10000", "1000000", "-1"],
        &["模擬", "共和國", ""],
        &["模擬", "共和國", "10"],
        &["模擬", "共和國", "1110"],
        &["模擬", "共和國", "012"],
        &["模擬", "共和國", "票"],
        &["模擬", "共和國", "110", "100"],
    ] {
        let output = invoke(args);
        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
        assert!(!output.stderr.is_empty());
    }
}
