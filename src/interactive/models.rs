use std::io::{BufRead, Write};

use super::{Menu, Result};
use crate::simulation::CivicSession;

pub(super) fn explore<R: BufRead, W: Write>(menu: &mut Menu<R, W>) -> Result<()> {
    loop {
        match menu.choose(
            "你想操作哪一種模型？",
            &[
                "民族｜登記家族，讓宗族加入聯合團體",
                "民權｜選代表、訂法律、查五院分工",
                "民生｜試算地價與公庫收入",
                "返回主選單",
            ],
        )? {
            0 => civic_session(
                menu,
                "民族",
                CivicSession::Nationalism(Default::default()),
                national_step,
            )?,
            1 => civic_session(
                menu,
                "民權",
                CivicSession::Democracy(Default::default()),
                democratic_step,
            )?,
            2 => livelihood(menu)?,
            _ => return Ok(()),
        }
    }
}

fn name<R: BufRead, W: Write>(
    menu: &mut Menu<R, W>,
    prompt: &str,
    reserved: Option<char>,
) -> Result<String> {
    loop {
        let value = menu.input(prompt)?;
        let value = value.trim();
        if value.is_empty() {
            menu.show("請輸入名稱。")?;
        } else if let Some(c) = reserved.filter(|c| value.contains(*c)) {
            menu.show(&format!("名稱裡的「{c}」會與操作格式衝突，請換個名稱。"))?;
        } else {
            return Ok(value.to_owned());
        }
    }
}

fn national_step<R: BufRead, W: Write>(menu: &mut Menu<R, W>) -> Result<Option<String>> {
    let step = match menu.choose(
        "想讓哪個團體加入？",
        &["登記一個家族", "讓宗族加入聯合團體", "選其他模擬"],
    )? {
        0 => {
            let clan = name(menu, "這個家族屬於哪個宗族？例如林氏", Some('/'))?;
            let family = name(menu, "家族叫什麼名字？例如東村一家", None)?;
            format!("登記={clan}/{family}")
        }
        1 => format!(
            "聯合={}",
            name(menu, "要加入聯合團體的已登記宗族叫什麼名字？", None)?
        ),
        _ => return Ok(None),
    };
    Ok(Some(step))
}

fn democratic_step<R: BufRead, W: Write>(menu: &mut Menu<R, W>) -> Result<Option<String>> {
    let step = match menu.choose(
        "想行使哪一項權力？",
        &[
            "選舉代表",
            "罷免代表",
            "創制新法",
            "複決修改現行法",
            "複決廢止現行法",
            "查看五院分工",
            "選其他模擬",
        ],
    )? {
        0 => format!("選舉={}", name(menu, "你想選誰當代表？", None)?),
        1 => format!("罷免={}", name(menu, "你想罷免哪位現任代表？", None)?),
        2 => format!(
            "創制={}",
            name(menu, "新法律叫什麼名字？例如水利法", Some('→'))?
        ),
        3 => {
            let old = name(menu, "要修改哪部現行法律？", Some('→'))?;
            let new = name(menu, "修正後的法律叫什麼名字？", Some('→'))?;
            format!("複決={old}→{new}")
        }
        4 => format!("複決={}", name(menu, "要廢止哪部現行法律？", Some('→'))?),
        5 => {
            let duties = ["行政", "立法", "司法", "考試", "監察"];
            let index = menu.choose("想知道哪一項治權由誰辦理？", &duties)?;
            format!("分工={}", duties[index])
        }
        _ => return Ok(None),
    };
    Ok(Some(step))
}

fn civic_session<R: BufRead, W: Write>(
    menu: &mut Menu<R, W>,
    principle: &str,
    mut session: CivicSession,
    prompt: impl Fn(&mut Menu<R, W>) -> Result<Option<String>>,
) -> Result<()> {
    menu.show(&format!(
        "開始新的{principle}模擬。每次操作會接續上一步，離開這項模擬後重新開始。"
    ))?;
    while let Some(step) = prompt(menu)? {
        match session.apply(&step) {
            Ok(result) => menu.show(&result)?,
            Err(reason) => menu.show(&format!("操作失敗。{reason}。"))?,
        }
    }
    Ok(())
}

fn integer<R: BufRead, W: Write>(menu: &mut Menu<R, W>, prompt: &str, max: u64) -> Result<String> {
    loop {
        let value = menu.input(prompt)?;
        if let Ok(n) = value.trim().parse::<u64>()
            && n <= max
        {
            return Ok(n.to_string());
        }
        if max == 100 {
            menu.show("請輸入 0 至 100 的整數百分比。")?;
        } else {
            menu.show("請輸入可表示為整元的非負整數金額。")?;
        }
    }
}

fn livelihood<R: BufRead, W: Write>(menu: &mut Menu<R, W>) -> Result<()> {
    loop {
        match menu.choose(
            "想試算什麼？",
            &[
                "土地漲價後，多少歸公？",
                "比較公營與私營事業的公庫收入",
                "選其他模擬",
            ],
        )? {
            0 => {
                let old = integer(menu, "申報時的素地價是多少元？例如 10000", u64::MAX)?;
                let new = integer(
                    menu,
                    "後來的素地價是多少元？例如 1000000，建物與改良另計",
                    u64::MAX,
                )?;
                let tax = integer(menu, "示例年稅率是多少百分比？例如 1", 100)?;
                menu.command(&["模擬", "民生", &old, &new, &tax])?;
            }
            1 => {
                let profit = integer(menu, "事業的淨收益是多少元？例如 4000", u64::MAX)?;
                let tax = integer(menu, "私營事業的示例所得稅率是多少百分比？例如 5", 100)?;
                menu.command(&["模擬", "民生", "資本", &profit, &tax])?;
            }
            _ => return Ok(()),
        }
    }
}
