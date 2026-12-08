use sanmin::book::Principle;
use sanmin::models::{
    AssemblyState, Enterprise, GovernmentTask, LandValuation, PolityState, PopularDecision,
    democracy_demo, livelihood_demo, nationalism_demo,
};
use sanmin::republic::{self, CITIZENS, NEW_RULE, OLD_RULE};

const HELP: &str = "\
單獨指定主義即可執行內建示範，也可以輸入自己的資料。

模擬 民族 登記=甲族/東村一家 登記=乙族/南村一家 聯合=甲族 聯合=乙族
模擬 民權 選舉=甲 創制=水利法 複決=水利法 罷免=甲
模擬 民權主義 創製=水利法 復決=水利法→水利修正法
模擬 民權 分工=行政 分工=立法 分工=司法 分工=考試 分工=監察
模擬 民生 10000 1000000 1
模擬 民生 資本 4000 5
模擬 共和國 110
模擬 共和國 100

民族與民權從空白狀態開始，依參數順序執行。
三個主義皆可用簡稱或全名。創製亦作創制，復決亦作複決。
複決輸入單一法名表示廢止，以箭頭連接舊、新法名表示修正。
地價試算依序輸入申報素地價、後來素地價、示例年稅率，建物等人工改良另行補償。
資本試算依序輸入淨收益、示例所得稅率。金額以整元計，稅率以整數百分比計。
共和國的三張複決票依阿山、阿海、阿禾排序，1 為贊成，0 為反對，預設為 110。";

pub(super) fn simulate(args: &[&str]) -> Result<String, String> {
    let Some((name, values)) = args.split_first() else {
        return Ok(HELP.to_owned());
    };
    if *name == "共和國" {
        return republic_story(values);
    }
    let principle = name
        .parse::<Principle>()
        .map_err(|error| format!("{error}\n{HELP}"))?;
    match (principle, values) {
        (Principle::Nationalism, []) => Ok(nationalism_demo()),
        (Principle::Democracy, []) => Ok(democracy_demo()),
        (Principle::Livelihood, []) => Ok(livelihood_demo()),
        (Principle::Nationalism, steps) => {
            CivicSession::Nationalism(Default::default()).run_steps(steps)
        }
        (Principle::Democracy, steps) => {
            CivicSession::Democracy(Default::default()).run_steps(steps)
        }
        (Principle::Livelihood, values) => livelihood(values),
    }
}

fn republic_story(args: &[&str]) -> Result<String, String> {
    const BALLOT_HELP: &str =
        "請輸入三張複決票，例如「模擬 共和國 110」。依阿山、阿海、阿禾排序，1 贊成，0 反對。";
    let input = match args {
        [] => "110",
        [input] => input,
        _ => return Err(BALLOT_HELP.into()),
    };
    let digits: [u8; 3] = input.as_bytes().try_into().map_err(|_| BALLOT_HELP)?;
    if !digits.iter().all(|digit| matches!(digit, b'0' | b'1')) {
        return Err(BALLOT_HELP.into());
    }
    let votes = digits.map(|digit| digit == b'1');
    let story = republic::simulate(votes)?;
    let roster = CITIZENS
        .into_iter()
        .zip(votes)
        .map(|((name, group), yes)| {
            let vote = if yes { "贊成" } else { "反對" };
            format!("{name}（{group}）{vote}")
        })
        .collect::<Vec<_>>()
        .join("、");
    let verdict = if story.referendum.passed() {
        "通過"
    } else {
        "否決"
    };
    let republic::Sale {
        rule,
        base_land_value,
        total_price,
        improvements,
        bare_land_value,
        natural_increment,
        owner,
        public,
    } = story.sale;
    Ok(format!(
        "共和國｜一票改變土地分帳\n\
         民族　本例依《中國國民黨第一次全國代表大會宣言》的民族平等主張設計領票資格。三位公民每人每案一票。\n\
         選舉　{election}，{representative}當選代表。\n\
         複決　阿禾提出將現行《{OLD_RULE}》改為《{NEW_RULE}》。\n\
         開票　{roster}。{referendum}，修法{verdict}。\n\
         民生　成交總價 {total_price} 元，扣除私人改良 {improvements} 元，素地價為 {bare_land_value} 元。原素地價 {base_land_value} 元，自然增值 {natural_increment} 元。\n\
         分帳　成交適用《{rule}》。地主實收 {owner} 元，公庫入帳 {public} 元。\n\
         罷免　{recall}，代表席位{office}，現行地價法為《{final_rule}》。\n\
         對讀　sanmin 讀 民權 6　／　sanmin 讀 民生 2\n\
         人物、金額與表決門檻為教學設定。贊成票多於反對票即通過。",
        election = story.election,
        representative = story.representative,
        referendum = story.referendum,
        recall = story.recall,
        office = story.final_officeholder.unwrap_or("出缺"),
        final_rule = story.final_rule,
    ))
}

pub(super) enum CivicSession {
    Nationalism(AssemblyState<String>),
    Democracy(PolityState<String>),
}

impl CivicSession {
    pub(super) fn apply(&mut self, step: &str) -> Result<String, &'static str> {
        let (action, value) = step
            .split_once('=')
            .map(|(action, value)| (action.trim(), value.trim()))
            .filter(|(action, value)| !action.is_empty() && !value.is_empty())
            .ok_or("請以「操作=對象」指定步驟")?;
        match self {
            Self::Nationalism(assembly) => national_step(assembly, action, value),
            Self::Democracy(polity) => democratic_step(polity, action, value),
        }
    }

    fn run_steps(mut self, steps: &[&str]) -> Result<String, String> {
        let mut lines = Vec::with_capacity(steps.len());
        for (index, step) in steps.iter().enumerate() {
            let result = self.apply(step);
            let label = format!("第 {} 步「{step}」", index + 1);
            match result {
                Ok(message) => lines.push(format!("{label}　{message}")),
                Err(reason) => {
                    lines.push(format!("{label}失敗。{reason}。"));
                    return Err(lines.join("\n"));
                }
            }
        }
        Ok(lines.join("\n"))
    }
}

fn national_step(
    assembly: &mut AssemblyState<String>,
    action: &str,
    value: &str,
) -> Result<String, &'static str> {
    match action {
        "登記" => {
            let (clan, family) = value
                .split_once('/')
                .map(|(clan, family)| (clan.trim(), family.trim()))
                .filter(|(clan, family)| !clan.is_empty() && !family.is_empty())
                .ok_or("登記格式為「登記=宗族/家族」")?;
            if !assembly.register_family(clan.to_owned(), family.to_owned()) {
                return Err("此家族已在該宗族登記");
            }
        }
        "聯合" => {
            if !assembly.join_assembly(value.to_owned()) {
                return Err("只有已登記家族且尚未加入的宗族可加入聯合團體");
            }
        }
        _ => return Err("民族模擬可使用登記或聯合"),
    }
    Ok(format!(
        "聯合團體現涵蓋 {} 家。",
        assembly.represented_families()
    ))
}

fn democratic_step(
    polity: &mut PolityState<String>,
    action: &str,
    value: &str,
) -> Result<String, &'static str> {
    let decision = match action {
        "選舉" => PopularDecision::Elect(value),
        "罷免" => PopularDecision::Recall(value),
        "創製" | "創制" if value.contains('→') => {
            return Err("創制請指定一個法名，箭頭供複決修法使用");
        }
        "創製" | "創制" => PopularDecision::Enact(value),
        "復決" | "複決" => match value.split_once('→') {
            Some((old, new)) => {
                let (old, new) = (old.trim(), new.trim());
                if old.is_empty() || new.is_empty() || new.contains('→') {
                    return Err("修法格式為「複決=舊法→新法」");
                }
                PopularDecision::Amend { old, new }
            }
            None => PopularDecision::Repeal(value),
        },
        "分工" => {
            let task = match value {
                "行政" => GovernmentTask::Administer,
                "立法" => GovernmentTask::Legislate,
                "司法" => GovernmentTask::Adjudicate,
                "考試" => GovernmentTask::Examine,
                "監察" => GovernmentTask::Censure,
                _ => return Err("治權分為行政、立法、司法、考試、監察"),
            };
            return Ok(format!("由{}辦理。", task.responsible_yuan()));
        }
        _ => return Err("民權模擬可使用選舉、罷免、創制、複決或分工"),
    };
    polity.apply(decision)?;
    let state = match decision {
        PopularDecision::Elect(_) | PopularDecision::Recall(_) => {
            match polity.officeholder.as_deref() {
                Some(name) => format!("現由{name}任職。"),
                None => "公職出缺。".to_owned(),
            }
        }
        PopularDecision::Enact(law) => format!("《{law}》生效。"),
        PopularDecision::Repeal(law) => format!("《{law}》已廢止。"),
        PopularDecision::Amend { old, new } => {
            format!("《{old}》已廢止，修正後的《{new}》生效。")
        }
    };
    Ok(state)
}

fn amount(input: &str, field: &str) -> Result<u64, String> {
    input
        .parse()
        .map_err(|_| format!("{field}須為可用 u64 表示的非負整數金額。"))
}

fn rate(input: &str) -> Result<u8, String> {
    input
        .parse::<u8>()
        .ok()
        .filter(|&value| value <= 100)
        .ok_or_else(|| "示例稅率須為 0 至 100 的整數百分比。".to_string())
}

fn livelihood(values: &[&str]) -> Result<String, String> {
    match values {
        ["資本", earnings, percent] => {
            let earnings = amount(earnings, "淨收益")?;
            let percent = rate(percent)?;
            let private = Enterprise::Private {
                income_tax_percent: percent,
            };
            Ok(format!(
                "淨收益 {earnings} 元。\n私營事業按 {percent}% 課稅，公庫收入 {} 元。\n國營事業淨收益歸公，公庫收入 {} 元。",
                private.public_revenue(earnings),
                Enterprise::Public.public_revenue(earnings)
            ))
        }
        ["資本", ..] => {
            Err("資本試算需輸入淨收益與稅率，例如「模擬 民生 資本 4000 5」。".to_owned())
        }
        [declared, later, percent] => {
            let declared = amount(declared, "申報地價")?;
            let later = amount(later, "後來地價")?;
            let percent = rate(percent)?;
            let land = LandValuation { declared };
            Ok(format!(
                "地主申報素地價 {declared} 元。\n照價徵稅按年稅率 {percent}% 計 {} 元。\n照價收買的素地價款為 {} 元，建物等人工改良另行補償。\n後來素地價 {later} 元，漲價歸公 {} 元。",
                land.annual_tax(percent),
                land.purchase_price(),
                land.public_increment(later)
            ))
        }
        _ => Err(
            "地價試算需輸入申報地價、後來地價與稅率，例如「模擬 民生 10000 1000000 1」。"
                .to_owned(),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_spellings_support_amendment_and_repeal() {
        for (enact, refer) in [("創製", "復決"), ("創制", "複決")] {
            let result = simulate(&[
                "民權主義",
                &format!("{enact}=水利法"),
                &format!("{refer}=水利法→水利修正法"),
                &format!("{refer}=水利修正法"),
            ])
            .unwrap();
            assert!(result.contains("《水利法》已廢止，修正後的《水利修正法》生效"));
            assert!(result.ends_with("《水利修正法》已廢止。"));
        }
        for invalid in ["復決=水利法→", "復決=→水利法", "複決=水利法→新法→三法"]
        {
            assert!(simulate(&["民權", "創製=水利法", invalid]).is_err());
        }
        for (short, full) in [
            ("民族", "民族主義"),
            ("民權", "民權主義"),
            ("民生", "民生主義"),
        ] {
            assert_eq!(simulate(&[short]), simulate(&[full]));
        }
    }

    #[test]
    fn failed_decision_includes_prior_results_and_stops_the_scenario() {
        let error = simulate(&["民權", "選舉=甲", "罷免=乙", "創制=水利法"]).unwrap_err();
        assert!(error.contains("現由甲任職"));
        assert!(error.contains("第 2 步") && error.contains("被罷免者並未擔任此職"));
        assert!(!error.contains("第 3 步"));
    }

    #[test]
    fn scenarios_accept_independent_inputs() {
        let nation = simulate(&["民族", "登記=丙族/一家", "登記=丙族/二家", "聯合=丙族"]).unwrap();
        assert!(nation.ends_with("現涵蓋 2 家。"));
        let land = simulate(&["民生", "200", "500", "3"]).unwrap();
        assert!(land.contains("計 6 元") && land.contains("歸公 300 元"));
        let capital = simulate(&["民生", "資本", "8000", "5"]).unwrap();
        assert!(capital.contains("收入 400 元") && capital.contains("收入 8000 元"));
    }

    #[test]
    fn malformed_steps_and_out_of_range_amounts_are_rejected() {
        assert!(simulate(&["民族", "登記=丙族/"]).is_err());
        assert!(simulate(&["民權", "創制= "]).is_err());
        assert!(simulate(&["民生", "-10", "90", "1"]).is_err());
        assert!(simulate(&["民生", "資本", "900", "101"]).is_err());
        assert!(simulate(&["民生", "資本", "18446744073709551616", "1"]).is_err());
    }
}
