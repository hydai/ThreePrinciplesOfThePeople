mod interactive;
mod simulation;

use sanmin::{
    arguments::{Passage, preface_passages},
    book::{Chapter, PREFACE, Principle},
};
use std::{
    env,
    fmt::Write as _,
    io::{self, IsTerminal, Write as _},
    process::ExitCode,
};

const USAGE: &str = "\
三民主義 · 孫文講，Rust 推演

  sanmin                          在終端機開啟互動選單
  sanmin 互動                     明確進入互動選單
  sanmin 目錄                     列出十六講與題旨
  sanmin 讀 <自序|全書>           閱讀自序或全書
  sanmin 讀 <主義> <講次>         閱讀一講原文
  sanmin 導讀 <主義> <講次> [節]  查看論證次序，指定一節可對讀整段原文
  sanmin 導讀 自序 [節]           查看自序的成書經過
  sanmin 推演 <主義> <講次> [1|2] 比較兩種情境，或只執行其中一種
  sanmin 模擬 [主義 [參數…]]      用自己的資料操作三大主義模型
  sanmin 模擬 共和國 [三張票]      改一張複決票，看土地增值如何分帳

主義可選民族、民權、民生。講次與節次從 1 起算。
例如「sanmin 推演 民生 3」會計算三年口糧之外可供出口的數量。
";

fn chapter(name: &str, number: &str) -> Result<Chapter, String> {
    let principle: Principle = name.parse()?;
    number
        .parse()
        .ok()
        .and_then(|n| principle.chapter(n))
        .ok_or_else(|| {
            format!(
                "{principle}的講次範圍為 1 至 {}。",
                principle.chapters().len()
            )
        })
}

fn contents() -> String {
    let mut output = String::from("三民主義　孫文\n\n自序\n");
    for principle in Principle::ALL {
        writeln!(output, "\n{principle}").unwrap();
        for ch in principle.chapters() {
            writeln!(
                output,
                "  {}　{}　{}",
                ch.number, ch.transcript.date, ch.lesson.subject
            )
            .unwrap();
        }
    }
    output.push_str(
        "\n互動選單　cargo run -- 互動\n試讀一講　sanmin 讀 民族 1\n跑一講　　sanmin 推演 民生 3\n全部指令　sanmin --help\n",
    );
    output
}

fn read(ch: Chapter) -> String {
    format!("{ch}　{}\n\n{}", ch.transcript.date, ch.transcript.text)
}

fn preface() -> String {
    format!("自序　{}\n\n{}", PREFACE.date, PREFACE.text)
}

fn guide(title: &str, passages: &[Passage], selection: &[&str]) -> Result<String, String> {
    let selected = match selection {
        [] => None,
        [number] => Some(
            number
                .parse::<usize>()
                .ok()
                .filter(|n| (1..=passages.len()).contains(n))
                .ok_or_else(|| format!("本篇節次為 1 至 {}。", passages.len()))?,
        ),
        _ => return Err("請輸入一個節次，或省略節次以列出整篇導讀。".into()),
    };
    let mut output = format!("{title}｜編者導讀\n");
    for (index, p) in passages.iter().enumerate() {
        let n = index + 1;
        if selected.is_none_or(|s| s == n) {
            let range = if p.first_paragraph == p.last_paragraph {
                p.first_paragraph.to_string()
            } else {
                format!("{}–{}", p.first_paragraph, p.last_paragraph)
            };
            writeln!(
                output,
                "\n第 {n} 節　{}　原文第 {range} 段\n{}",
                p.step.role, p.step.claim
            )
            .unwrap();
            if selected.is_some() {
                output.push('\n');
                output.push_str(p.text);
            }
        }
    }
    Ok(output)
}

fn run_lesson(ch: Chapter, selector: &[&str]) -> Result<String, String> {
    let options = &ch.lesson.scenarios;
    let cases = match selector {
        [] => &options[..],
        ["1"] => &options[..1],
        ["2"] => &options[1..],
        _ => return Err("情境可選 1、2，或省略以比較兩者。".into()),
    };
    let mut output = format!(
        "{ch}｜{}\n{}\n\n原文「{}」\n\nRust 教學情境（取自講稿的數例另有標示）\n",
        ch.lesson.subject, ch.lesson.thesis, ch.lesson.anchor
    );
    for scenario in cases {
        writeln!(output, "\n{}\n{}", scenario.label, scenario.run()).unwrap();
    }
    Ok(output)
}

fn run(args: &[&str]) -> Result<String, String> {
    match args {
        [] | ["目錄"] => Ok(contents()),
        ["--help" | "-h" | "說明"] => Ok(USAGE.into()),
        ["讀", "自序"] => Ok(preface()),
        ["讀", "全書"] => {
            let mut book = preface();
            for ch in Principle::ALL.into_iter().flat_map(Principle::chapters) {
                book.push('\n');
                book.push_str(&read(ch));
            }
            Ok(book)
        }
        ["讀", principle, n] => Ok(read(chapter(principle, n)?)),
        ["導讀", "自序", section @ ..] => {
            let passages = preface_passages().map_err(|e| e.to_string())?;
            guide("自序", &passages, section)
        }
        ["導讀", principle, n, section @ ..] => {
            let ch = chapter(principle, n)?;
            let passages = ch.passages().map_err(|e| e.to_string())?;
            guide(&ch.to_string(), &passages, section)
        }
        ["推演", principle, n, selection @ ..] => run_lesson(chapter(principle, n)?, selection),
        ["模擬", args @ ..] => simulation::simulate(args),
        _ => Err(USAGE.into()),
    }
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args().skip(1).collect();
    let args: Vec<_> = args.iter().map(String::as_str).collect();
    let result = if args == ["互動"]
        || (args.is_empty() && io::stdin().is_terminal() && io::stdout().is_terminal())
    {
        interactive::start(io::stdin().lock(), io::stdout().lock())
    } else {
        match run(&args) {
            Ok(mut output) => {
                if !output.ends_with('\n') {
                    output.push('\n');
                }
                io::stdout().lock().write_all(output.as_bytes())
            }
            Err(message) => {
                eprintln!("{message}");
                return ExitCode::from(2);
            }
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
