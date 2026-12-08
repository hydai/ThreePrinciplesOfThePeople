//! 民權第六講　人民如何開動政府，又如何把已交出去的權收回？
//! 先讀只能推出、不能收回的機器，再看第四節的人民操縱與政府出力。
//! 第五節讓四個政權改變同一份公職與法律紀錄；第六節把政務分交五個機關。
//! 瑞士、美國部分州與中國考試監察的淵源取自本講。具體投票程序依講末交代保留給立法。
//! 水廠產能與最後的門檻對照為編者設例。
//!
//! 對讀底本 `corpus/democracy-6.txt`。
use super::第四講::直接政權;
use crate::models::{GovernmentTask, Polity, PopularDecision};
use crate::三民主義::節;
use std::collections::BTreeSet;

/// 原文第 1–2 段。
fn 機器可以拆換但政府須繼續辦事() {
    let 待辦 = [("開庭", "法官"), ("供水", "水務員"), ("發放薪資", "出納")];
    let 停擺的公務 = |留任: &[&str]| {
        待辦
            .iter()
            .filter(|(_, 承辦人)| !留任.contains(承辦人))
            .map(|(事, _)| *事)
            .collect::<Vec<_>>()
    };
    assert_eq!(停擺的公務(&[]), ["開庭", "供水", "發放薪資"]);
    assert_eq!(停擺的公務(&["水務員", "出納"]), ["開庭"]);
    // 講者把法律稱作政府使用的工具。機件可停機重造，憲法的改造牽涉
    // 活人及連續的政事，他藉此解釋美國憲法沿用而工業設備屢次換代。
}

/// 原文第 3–7 段。
fn 推出並且收得回來() {
    use PopularDecision::*;
    let mut 官職 = Polity::default();
    官職.apply(Elect("經辦人")).unwrap();
    assert_eq!(官職.officeholder, Some("經辦人"));
    官職.apply(Recall("經辦人")).unwrap();
    assert_eq!(官職.officeholder, None);
    // 早期蒸汽機須有人反覆扳動，講中小孩使它往復自如。
    // 這裡的兩個操作方向，是人民可使人就任，也可使同一個人去職。
}

/// 原文第 8–12 段。
fn 大貓門也能讓小貓通過() {
    // 牛頓開兩個貓門是講者說理用的軼事。門寬與貓身寬是教學數例。
    let 通得過 = |門寬: u16, 身寬: u16| 身寬 <= 門寬;
    let 大門 = 30;
    assert!(通得過(大門, 26) && 通得過(大門, 12));
    assert!(!通得過(15, 26));
    // 軌距一經鋪設，改軌要重做整條線的基礎設施。
    let 須改的路段 =
        |既有軌距: &[u16], 新規格: u16| 既有軌距.iter().filter(|&&距| 距 != 新規格).count();
    assert_eq!(須改的路段(&[100, 100, 100], 140), 3);
    assert_eq!(須改的路段(&[], 140), 0);
    // 兩例共同質問，沿用先進者的既有做法，是否同時沿用它尚未解決的問題。
}

#[derive(Debug)]
pub struct 公共供水 {
    pub 每日能力: u64,
    開啟: bool,
}
impl 公共供水 {
    pub fn 新設(每日能力: u64) -> Self {
        Self {
            每日能力,
            開啟: false,
        }
    }
    pub fn 操縱開關(&mut self, 供水: bool) {
        self.開啟 = 供水;
    }
    pub fn 實供(&self, 需要: u64) -> u64 {
        if self.開啟 {
            self.每日能力.min(需要)
        } else {
            0
        }
    }
}

/// 原文第 13–16 段。
fn 操縱機器與機器出力() {
    let mut 水廠 = 公共供水::新設(10_000);
    let 需要 = 8_000;
    assert_eq!(水廠.實供(需要), 0);
    水廠.操縱開關(true);
    assert_eq!(水廠.實供(需要), 8_000);
    水廠.操縱開關(false);
    assert_eq!(水廠.實供(需要), 0);
    // 講中的輪船、電燈、飛機也以此分開操縱與出力。工程師不必親身供應馬力，
    // 人民亦可支配公共事務的方向，由有能力的政府完成工作。
}

/// 辦理一項已議決的民意，回傳人民行使的政權。既有法律的修正與廢止都屬復決。
///
/// # Errors
///
/// 決議與共同體現狀不合時，回傳 [`PolityState::apply`](crate::models::PolityState::apply)
/// 的說明，共同體保持原樣。
pub fn 辦理民意<'a>(
    共同體: &mut Polity<'a>,
    決議: PopularDecision<'a>,
) -> Result<直接政權, &'static str> {
    use PopularDecision::*;
    use 直接政權::*;
    let 行使的權 = match 決議 {
        Elect(_) => 選舉,
        Recall(_) => 罷免,
        Enact(_) => 創製,
        Amend { .. } | Repeal(_) => 復決,
    };
    共同體.apply(決議)?;
    Ok(行使的權)
}

/// 原文第 17–19 段。
fn 人事與法律各有去來() {
    use PopularDecision::*;
    use 直接政權::*;
    let mut 共同體 = Polity::default();
    assert_eq!(辦理民意(&mut 共同體, Elect("甲")), Ok(選舉));
    assert_eq!(辦理民意(&mut 共同體, Enact("舊水利法")), Ok(創製));
    assert!(共同體.has_law("舊水利法"));
    let 修正案 = Amend {
        old: "舊水利法",
        new: "新水利法",
    };
    assert_eq!(辦理民意(&mut 共同體, 修正案), Ok(復決));
    assert!(!共同體.has_law("舊水利法") && 共同體.has_law("新水利法"));
    assert_eq!(共同體.officeholder, Some("甲"));
    assert_eq!(辦理民意(&mut 共同體, Recall("甲")), Ok(罷免));
    assert!(共同體.officeholder.is_none() && 共同體.has_law("新水利法"));
    assert_eq!(辦理民意(&mut 共同體, Repeal("新水利法")), Ok(復決));
    assert!(!共同體.has_law("新水利法"));
    // 同一法律已廢止，再次收件無法辦成復決。
    assert!(辦理民意(&mut 共同體, Repeal("新水利法")).is_err());
}

/// 原文第 20–22 段。
fn 政權之下各院各辦何事() {
    use GovernmentTask::*;
    // 民權第六講補圖：上排人民決定人與法，下排五種可交付的治事工作。
    let 五件公務 = [
        ("實施公共工程", Administer),
        ("制定法規", Legislate),
        ("審理爭訟", Adjudicate),
        ("考選人才", Examine),
        ("糾察官吏", Censure),
    ];
    let 分辦: Vec<_> = 五件公務
        .iter()
        .map(|(事, 責)| (*事, 責.responsible_yuan()))
        .collect();
    assert_eq!(
        分辦
            .iter()
            .map(|(_, 院)| *院)
            .collect::<BTreeSet<_>>()
            .len(),
        5
    );
    assert!(分辦.contains(&("糾察官吏", "監察院")));
    let 工程經費可動用 = |民意: &Polity, 受理院: &str, 預算: u64, 報價: u64| {
        (民意.has_law("公共工程法") && 受理院 == Administer.responsible_yuan() && 報價 <= 預算)
            .then_some(報價)
    };
    let mut 民意 = Polity::default();
    assert_eq!(工程經費可動用(&民意, "行政院", 100, 80), None);
    民意.apply(PopularDecision::Enact("公共工程法")).unwrap();
    assert_eq!(工程經費可動用(&民意, "行政院", 100, 80), Some(80));
    assert_eq!(工程經費可動用(&民意, "考試院", 100, 80), None);
    民意.apply(PopularDecision::Repeal("公共工程法")).unwrap();
    assert_eq!(工程經費可動用(&民意, "行政院", 100, 80), None);
}

/// 原文第 23–24 段。
fn 九權各從哪裡來() {
    use 直接政權::*;
    let 瑞士例 = BTreeSet::from([選舉, 創製, 復決]);
    let 西北各州增列 = [罷免];
    let 人民諸權: BTreeSet<_> = 瑞士例.into_iter().chain(西北各州增列).collect();
    assert_eq!(人民諸權, BTreeSet::from([選舉, 罷免, 創製, 復決]));
    // 按本講的比較，彈劾在歐美由立法機關兼掌，英國的考試只及普通文官。
    // 孫文舉中國的御史、諫議大夫、歷代考試說明這兩事也可各自成權。
    // 以同一批案子比較兩種分工。把普通文官的用人部門簡寫成「行政」，是本例的設計。
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    enum 分權 {
        三權兼辦,
        五權分立,
    }
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    enum 案件 {
        議決預算,
        彈劾官吏,
        任用文官,
        考選文官,
        審理訴訟,
    }
    use 案件::*;
    let 承辦機關 = |制度, 案| match (制度, 案) {
        (_, 議決預算) | (分權::三權兼辦, 彈劾官吏) => GovernmentTask::Legislate,
        (_, 任用文官) | (分權::三權兼辦, 考選文官) => GovernmentTask::Administer,
        (分權::五權分立, 彈劾官吏) => GovernmentTask::Censure,
        (分權::五權分立, 考選文官) => GovernmentTask::Examine,
        (_, 審理訴訟) => GovernmentTask::Adjudicate,
    };
    let 一批公務 = [議決預算, 彈劾官吏, 任用文官, 考選文官, 審理訴訟];
    let 交辦 = |制度| 一批公務.map(|案| 承辦機關(制度, 案).responsible_yuan());
    assert_eq!(
        交辦(分權::三權兼辦),
        ["立法院", "立法院", "行政院", "行政院", "司法院"]
    );
    assert_eq!(
        交辦(分權::五權分立),
        ["立法院", "監察院", "行政院", "考試院", "司法院"]
    );
    // 「院」沿用本書的職掌名稱。假設立法機關休會，哪幾案必須一起等到復會？
    let 立法休會時積下的案子 = |制度| {
        一批公務
            .into_iter()
            .zip(交辦(制度))
            .filter_map(|(案, 承辦)| (承辦 == "立法院").then_some(案))
            .collect::<Vec<_>>()
    };
    assert_eq!(立法休會時積下的案子(分權::三權兼辦), [議決預算, 彈劾官吏]);
    assert_eq!(立法休會時積下的案子(分權::五權分立), [議決預算]);
}

/// 原文第 25–28 段。
fn 權力類別與尚待立法的程序() {
    use 直接政權::*;
    // 留學生用五權憲法回答「人民有何權」。分屬不同型別，辦事的機關便不會被列進這張清單。
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    enum 審議 {
        待立法,
        未達門檻,
        通過,
    }
    let 能否成立 = |程序: &[(直接政權, usize)], 所行使的權, 贊成票| match 程序
        .iter()
        .find(|(權, _)| *權 == 所行使的權)
    {
        None => 審議::待立法,
        Some((_, 門檻)) if 贊成票 >= *門檻 => 審議::通過,
        Some(_) => 審議::未達門檻,
    };
    assert_eq!(能否成立(&[], 復決, 4), 審議::待立法);
    // 假設後來單獨為復決定了門檻。門檻數值屬本例，無法拿來裁決另一種政權。
    let 假設立法 = [(復決, 3)];
    assert_eq!(能否成立(&假設立法, 復決, 2), 審議::未達門檻);
    assert_eq!(能否成立(&假設立法, 復決, 3), 審議::通過);
    for 其餘 in [選舉, 罷免, 創製] {
        assert_eq!(能否成立(&假設立法, 其餘, 4), 審議::待立法);
    }
    // 講末指向廖仲愷所譯《全民政治》，底本附記為一九二四年八月廣州出版的《民權主義》。
}

/// 講稿次序；每個段首可對讀該節所據的原文。
pub const 各節: &[節] = &[
    節::new(
        "現在歐美的政治家同法律學者",
        "法律、機器與不中斷的政事",
        機器可以拆換但政府須繼續辦事,
    ),
    節::new("我在前兩次講演民權，便說歐", "能往也能返", 推出並且收得回來),
    節::new(
        "中國此刻正是改革時代，我們",
        "鐵路軌距與牛頓的貓門",
        大貓門也能讓小貓通過,
    ),
    節::new(
        "我在第一講中，已經把政治這",
        "水制、電鈕與政府能力",
        操縱機器與機器出力,
    ),
    節::new(
        "現在中國有了民權的思想，但",
        "人事去來與法律修廢",
        人事與法律各有去來,
    ),
    節::new(
        "人民有了這四個大權來管理政",
        "人民四權下的政府五權",
        政權之下各院各辦何事,
    ),
    節::new(
        "至於這九個權的材料",
        "瑞美民權與中西治權的來源",
        九權各從哪裡來,
    ),
    節::new(
        "我們在政權一方面主張四權",
        "講中定權，程序待立法",
        權力類別與尚待立法的程序,
    ),
];
