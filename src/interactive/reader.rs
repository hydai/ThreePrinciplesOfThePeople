use super::{Menu, Result};
use sanmin::{
    arguments::{AlignError, Passage, preface_passages},
    book::{Chapter, PREFACE, Principle},
};
use std::io::{BufRead, Write};

pub(super) fn browse<R: BufRead, W: Write>(menu: &mut Menu<R, W>) -> Result<()> {
    loop {
        let index = menu.choose(
            "選一本講稿",
            &["民族主義", "民權主義", "民生主義", "自序", "回主選單"],
        )?;
        match index {
            0..=2 => {
                let principle = Principle::ALL[index];
                let chapters: Vec<_> = principle.chapters().collect();
                let mut choices: Vec<_> = chapters.iter().map(|ch| ch.lesson.subject).collect();
                choices.push("重選講稿");
                loop {
                    let n = menu.choose(&format!("{principle}｜選一講"), &choices)?;
                    let Some(&ch) = chapters.get(n) else { break };
                    open_chapter(menu, ch)?;
                }
            }
            3 => open_preface(menu)?,
            _ => return Ok(()),
        }
    }
}

pub(super) fn open_chapter<R: BufRead, W: Write>(menu: &mut Menu<R, W>, ch: Chapter) -> Result<()> {
    let title = ch.to_string();
    menu.show(&format!(
        "{title}　{}\n{}",
        ch.transcript.date, ch.lesson.thesis
    ))?;
    loop {
        match menu.choose(
            &title,
            &["從頭讀原文", "選一節看導讀與原文", "推演這一講", "返回上層"],
        )? {
            0 => read_pages(menu, &title, ch.transcript.text)?,
            1 => sections(menu, &title, ch.passages())?,
            2 => {
                let [first, second] = &ch.lesson.scenarios;
                let choice = menu.choose(
                    "想推演哪個情境？",
                    &[first.label, second.label, "比較兩種情境", "返回本講"],
                )?;
                let principle = ch.principle.to_string();
                let number = ch.number.to_string();
                match choice {
                    0 | 1 => {
                        menu.command(&["推演", &principle, &number, &(choice + 1).to_string()])?
                    }
                    2 => menu.command(&["推演", &principle, &number])?,
                    _ => {}
                }
            }
            _ => return Ok(()),
        }
    }
}

fn open_preface<R: BufRead, W: Write>(menu: &mut Menu<R, W>) -> Result<()> {
    menu.show(&format!("自序　{}", PREFACE.date))?;
    loop {
        match menu.choose("自序", &["從頭讀原文", "選一節看導讀與原文", "返回上層"])?
        {
            0 => read_pages(menu, "自序", PREFACE.text)?,
            1 => sections(menu, "自序", preface_passages())?,
            _ => return Ok(()),
        }
    }
}

fn sections<R: BufRead, W: Write>(
    menu: &mut Menu<R, W>,
    title: &str,
    passages: std::result::Result<Vec<Passage>, AlignError>,
) -> Result<()> {
    let passages = match passages {
        Ok(passages) => passages,
        Err(error) => return menu.show(&error.to_string()),
    };
    let labels: Vec<_> = passages
        .iter()
        .map(|p| format!("{}　{}", p.step.role, p.step.claim))
        .collect();
    let mut choices: Vec<_> = labels.iter().map(String::as_str).collect();
    choices.push("返回篇章");
    loop {
        let index = menu.choose(&format!("{title}｜選一節對讀原文"), &choices)?;
        let Some(p) = passages.get(index) else {
            return Ok(());
        };
        menu.show(p.step.claim)?;
        read_pages(menu, &format!("{title} 第 {} 節", index + 1), p.text)?;
    }
}

// 短頁在句末收束。遇到沒有句末標點的長引文則在完整字元處換頁。
fn pages(mut text: &str) -> Vec<&str> {
    let mut pages = Vec::new();
    while let Some((limit, _)) = text.char_indices().nth(500) {
        let end = text[..limit]
            .char_indices()
            .skip(320)
            .filter(|(_, ch)| matches!(ch, '。' | '？' | '！' | '\n'))
            .last()
            .map_or(limit, |(i, ch)| i + ch.len_utf8());
        let (page, rest) = text.split_at(end);
        pages.push(page);
        text = rest;
    }
    if !text.is_empty() {
        pages.push(text);
    }
    pages
}

fn read_pages<R: BufRead, W: Write>(menu: &mut Menu<R, W>, title: &str, text: &str) -> Result<()> {
    let pages = pages(text);
    let mut index = 0;
    while let Some(page) = pages.get(index) {
        menu.show(&format!(
            "{}　第 {}/{} 頁\n\n{}",
            title,
            index + 1,
            pages.len(),
            page
        ))?;
        if pages.len() == 1 {
            break;
        }
        let mut choices = Vec::new();
        if index + 1 < pages.len() {
            choices.push("下一頁");
        }
        if index > 0 {
            choices.push("上一頁");
        }
        choices.push("結束這次閱讀");
        match choices[menu.choose("翻頁", &choices)?] {
            "下一頁" => index += 1,
            "上一頁" => index -= 1,
            _ => break,
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pages_preserve_every_character_and_keep_long_paragraphs_readable() {
        for text in std::iter::once(PREFACE.text).chain(
            Principle::ALL
                .into_iter()
                .flat_map(Principle::chapters)
                .map(|ch| ch.transcript.text),
        ) {
            let chunks = pages(text);
            assert_eq!(chunks.concat(), text);
            assert!(
                chunks
                    .iter()
                    .all(|p| (1..=500).contains(&p.chars().count()))
            );
        }
    }
}
