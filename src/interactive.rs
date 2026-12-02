mod models;
mod reader;

use sanmin::{book::Principle, republic::CITIZENS};
use std::io::{self, BufRead, Write};

enum Navigation {
    Home,
    Quit,
    Io(io::Error),
}

impl From<io::Error> for Navigation {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

type Result<T> = std::result::Result<T, Navigation>;

struct Menu<R, W> {
    input: R,
    output: W,
}

impl<R: BufRead, W: Write> Menu<R, W> {
    fn show(&mut self, text: &str) -> Result<()> {
        self.output.write_all(text.as_bytes())?;
        if !text.ends_with('\n') {
            writeln!(self.output)?;
        }
        Ok(())
    }

    fn input(&mut self, prompt: &str) -> Result<String> {
        write!(self.output, "{prompt} › ")?;
        self.output.flush()?;
        let mut line = String::new();
        if self.input.read_line(&mut line)? == 0 {
            return Err(Navigation::Quit);
        }
        match line.trim() {
            "b" | "B" | "主選單" => Err(Navigation::Home),
            "q" | "Q" | "離開" => Err(Navigation::Quit),
            value => Ok(value.to_owned()),
        }
    }

    fn choose(&mut self, question: &str, choices: &[&str]) -> Result<usize> {
        writeln!(self.output, "\n{question}")?;
        for (index, choice) in choices.iter().enumerate() {
            writeln!(self.output, "  {}. {choice}", index + 1)?;
        }
        loop {
            let value = self.input("輸入編號")?;
            if let Ok(n) = value.parse::<usize>()
                && (1..=choices.len()).contains(&n)
            {
                return Ok(n - 1);
            }
            writeln!(self.output, "請選 1 到 {} 之間的編號。", choices.len())?;
        }
    }

    fn command(&mut self, args: &[&str]) -> Result<()> {
        match crate::run(args) {
            Ok(text) | Err(text) => self.show(&text),
        }
    }

    fn home(&mut self) -> Result<()> {
        match self.choose(
            "主選單　你想先做什麼？",
            &[
                "投票決定 40 元歸誰（三人共和國）",
                "選一講閱讀、看導讀或推演",
                "用自己的資料模擬民族、民權或民生",
                "離開",
            ],
        )? {
            0 => self.republic(),
            1 => reader::browse(self),
            2 => models::explore(self),
            _ => Err(Navigation::Quit),
        }
    }

    fn republic(&mut self) -> Result<()> {
        loop {
            self.show("\n三人共和國｜土地成交後，自然增值 40 元。現行法讓地主取得這筆錢。\n現在由你替三位公民投票，決定是否改為「自然漲價歸公」。")?;
            let mut votes = String::with_capacity(CITIZENS.len());
            for (name, _) in CITIZENS {
                let choice =
                    self.choose(&format!("{name}這一票怎麼投？"), &["贊成修法", "反對修法"])?;
                votes.push(if choice == 0 { '1' } else { '0' });
            }
            self.command(&["模擬", "共和國", &votes])?;
            self.show(&format!("重跑這組選票　cargo run -- 模擬 共和國 {votes}"))?;
            loop {
                let chapter = match self.choose(
                    "接下來想做什麼？",
                    &[
                        "重新投票，比較分帳",
                        "對讀民權第六講　人民如何改法？",
                        "對讀民生第二講　地價如何分帳？",
                        "回主選單",
                    ],
                )? {
                    0 => break,
                    1 => Principle::Democracy.chapter(6),
                    2 => Principle::Livelihood.chapter(2),
                    _ => return Ok(()),
                };
                reader::open_chapter(self, chapter.expect("對讀講次收錄於本書"))?;
            }
        }
    }
}

pub(super) fn start(input: impl BufRead, output: impl Write) -> io::Result<()> {
    let mut menu = Menu { input, output };
    writeln!(
        menu.output,
        "三民主義｜互動選單\n輸入編號後按 Enter。隨時輸入 b 回主選單，或 q 離開。"
    )?;
    loop {
        match menu.home() {
            Ok(()) | Err(Navigation::Home) => {}
            Err(Navigation::Quit) => return writeln!(menu.output, "\n已離開互動選單。"),
            Err(Navigation::Io(error)) => return Err(error),
        }
    }
}
