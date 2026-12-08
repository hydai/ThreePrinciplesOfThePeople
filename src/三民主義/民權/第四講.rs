//! 民權第四講　革命之後，把選票交給人民，人民究竟能辦哪些事？
//! 本講先比較列強建國時的中央、地方與選民，再列人民能親自完成的操作。
//! 瑞士、美國各州、俾斯麥的例子保留孫文講演當時的時點。
//! 比較選民和代表意見的三人票數是編者的示例。
//! 第三節把同一種聯邦名稱放在兩個不同起點，先問哪裡本來就有共同決定。
//!
//! 對讀底本 `corpus/democracy-4.txt`。
use crate::三民主義::節;
use std::collections::BTreeSet;

// 次序只供 BTreeSet 排列，不表示高下。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum 直接政權 {
    選舉,
    罷免,
    創製,
    復決,
}
use 直接政權::*;

/// 原文第 1–2 段。
fn 推翻帝位後人民取得哪些權() {
    let 革命所求 = BTreeSet::from([選舉, 罷免, 創製, 復決]);
    let 代議制已給 = BTreeSet::from([選舉]);
    let 尚缺: BTreeSet<_> = 革命所求.difference(&代議制已給).copied().collect();
    assert_eq!(尚缺, BTreeSet::from([罷免, 創製, 復決]));
    // 孫文告誡只從譯書認識歐美民權的聽眾，要盤點可操作的權，不能只看革命口號。
}

// 次序只供 BTreeSet 排列，不表示高下。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum 公務 {
    幣制,
    對外訂約,
    國防,
    地方建設,
}
use 公務::*;

#[derive(Default)]
struct 聯邦契約 {
    列給中央: BTreeSet<公務>,
}
impl 聯邦契約 {
    fn 各邦可自行決定(&self, 事: 公務) -> bool {
        !self.列給中央.contains(&事)
    }
}

/// 原文第 3–6 段。
fn 十三邦把什麼交給中央() {
    // 在孫文的敘事裡，傑佛遜信人民自治，漢彌爾頓憂暴民與分裂。以締約權比較兩端。
    let 各自為邦 = 聯邦契約::default();
    let 建立中央 = 聯邦契約 {
        列給中央: BTreeSet::from([幣制, 對外訂約, 國防]),
    };
    assert!(各自為邦.各邦可自行決定(對外訂約));
    assert!(!建立中央.各邦可自行決定(對外訂約));
    assert!(建立中央.各邦可自行決定(地方建設));
}

/// 原文第 7–9 段。
fn 先分再合與由分而合() {
    // 數字計算能各自對外決定的政治單位。中國以三省示意十三邦和諸省的起點差別。
    // 表中每個位置是一個地方，值是有權對外簽約者的編號。
    let 決定中心數 =
        |地方各自向誰請命: &[usize]| 地方各自向誰請命.iter().collect::<BTreeSet<_>>().len();
    let 美國各邦各自決定: Vec<_> = (1..=13).collect();
    let 美國各邦共推中央 = [0; 13];
    assert_eq!(
        (決定中心數(&美國各邦各自決定), 決定中心數(&美國各邦共推中央)),
        (13, 1)
    );
    let 中國三省共屬中央 = [0; 3];
    let 中國三省各自獨立 = [1, 2, 3];
    assert_eq!(
        (決定中心數(&中國三省共屬中央), 決定中心數(&中國三省各自獨立)),
        (1, 3)
    );
    // 講中擔心「聯省自治」給既有割據以名義，兩地都叫聯邦卻可能沿相反方向改變。
}

/// 原文第 10–12 段。
fn 中央的權限與人民的資格分別擴張() {
    let 憲法 = 聯邦契約 {
        列給中央: BTreeSet::from([幣制, 對外訂約, 國防]),
    };
    assert!(憲法.各邦可自行決定(地方建設));
    let 有產男選民 = BTreeSet::from(["有產男性"]);
    let 一般男性 = BTreeSet::from(["有產男性", "其他男性"]);
    let 擴及女性 = BTreeSet::from(["有產男性", "其他男性", "女性"]);
    assert!(有產男選民.is_subset(&一般男性));
    assert_eq!(
        擴及女性.difference(&一般男性).collect::<Vec<_>>(),
        [&"女性"]
    );
    // 三個集合只重述講者挑出的資格變化；聯邦列權並沒有自動消除選民門檻。
}

/// 原文第 13–14 段。
fn 當權者讓步與革命反轉() {
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    enum 國會地位 {
        君主專斷,
        代議,
        拿破崙帝制,
    }
    use 國會地位::*;
    let 法國轉折 = [君主專斷, 代議, 拿破崙帝制];
    assert!(法國轉折.windows(2).any(|段| 段 == [代議, 拿破崙帝制]));
    // 講者把法國革命中對暴虐的反感與後來擁戴拿破崙相連；英國則讓出部分權限。
    let 英國已讓出的事項 = BTreeSet::from(["擴充選舉權", "部分屬地自治"]);
    let 仍要求的事項 = ["部分屬地自治", "完全獨立"];
    let 懸而未決: Vec<_> = 仍要求的事項
        .into_iter()
        .filter(|事| !英國已讓出的事項.contains(事))
        .collect();
    assert_eq!(懸而未決, ["完全獨立"]);
}

/// 原文第 15–17 段。
fn 國營鐵路與政府權力() {
    // 俾斯麥統合德意志並提前實施社會黨的若干經濟主張。領到公共事業利益的人，
    // 是否也因而有權撤換政府？把這兩張清單分開，便看得出孫文所說的「障礙」。
    use crate::models::Enterprise;
    let 工人待遇需款 = 50;
    let 能給付的養老保險 = |鐵路: Enterprise, 淨收益| 鐵路.public_revenue(淨收益).min(工人待遇需款);
    // 以相同收益比較如何支應工人保險，稅率、費用與全數撥用的設定屬編者。
    let 私營 = Enterprise::Private {
        income_tax_percent: 10,
    };
    assert_eq!(能給付的養老保險(私營, 100), 10);
    assert_eq!(能給付的養老保險(Enterprise::Public, 100), 50);
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    enum 改革 {
        收鐵路為國營,
        給予罷免權,
    }
    let 改革後 = |改革項目: &[改革]| {
        let mut 鐵路 = Enterprise::Private {
            income_tax_percent: 10,
        };
        let mut 人民掌握 = BTreeSet::from([選舉]);
        for 項目 in 改革項目 {
            match 項目 {
                改革::收鐵路為國營 => 鐵路 = Enterprise::Public,
                改革::給予罷免權 => {
                    人民掌握.insert(罷免);
                }
            }
        }
        (能給付的養老保險(鐵路, 100), 人民掌握)
    };
    assert_eq!(改革後(&[改革::收鐵路為國營]), (50, BTreeSet::from([選舉])));
    assert_eq!(
        改革後(&[改革::給予罷免權]),
        (10, BTreeSet::from([選舉, 罷免]))
    );
}

/// 原文第 18–19 段。
fn 在選舉之後增列直接政權() {
    let 代議制 = BTreeSet::from([選舉]);
    let 瑞士例 = BTreeSet::from([選舉, 創製, 復決]);
    let 美國部分州 = BTreeSet::from([選舉, 創製, 復決, 罷免]);
    assert_eq!(
        瑞士例.difference(&代議制).copied().collect::<BTreeSet<_>>(),
        BTreeSet::from([創製, 復決])
    );
    assert_eq!(
        美國部分州.difference(&瑞士例).copied().collect::<Vec<_>>(),
        [罷免]
    );
}

/// 原文第 20–21 段。
fn 誰的票使法案生效() {
    let 人民贊成 = [true, true, false];
    let 議會贊成 = [true, false, false];
    let 過半 = |諸票: &[bool]| 諸票.iter().filter(|&&票| 票).count() > 諸票.len() / 2;
    let 代議結果 = 過半(&議會贊成);
    let 交付人民直接表決的結果 = 過半(&人民贊成);
    assert!(!代議結果 && 交付人民直接表決的結果);
    // 孫文用中國議員賣票指出代理風險；提及俄國新制時也明說詳情尚待研究。
    // 例中選用多數決只為固定比較條件，法定程序在第六講仍然留待立法。
}

/// 講稿次序；每個段首可對讀該節所據的原文。
pub const 各節: &[節] = &[
    節::new(
        "照前幾次所講，我們知道歐美",
        "許諾與實得",
        推翻帝位後人民取得哪些權,
    ),
    節::new(
        "現在可以回顧美國對於英國的",
        "兩派如何建國",
        十三邦把什麼交給中央,
    ),
    節::new(
        "十多年來，我國一般文人志士",
        "聯省自治的起點",
        先分再合與由分而合,
    ),
    節::new(
        "美國獨立時候的十三邦毫不統",
        "聯邦列權與選民資格",
        中央的權限與人民的資格分別擴張,
    ),
    節::new(
        "講到歐洲的法國革命，當時也",
        "法國與英國的政治轉折",
        當權者讓步與革命反轉,
    ),
    節::new(
        "世界上經過了美國、法國革命",
        "俾斯麥先行採納社會改革",
        國營鐵路與政府權力,
    ),
    節::new(
        "現在就世界上民權發達一切經",
        "從代議走向直接民權",
        在選舉之後增列直接政權,
    ),
    節::new(
        "照現在世界上民權頂發達的國",
        "議會的票與公民的票",
        誰的票使法案生效,
    ),
];
