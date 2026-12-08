//! 《三民主義》講演中的三個可操作案例。團體名稱、法案例子和示例稅率由本程式設定。

use std::{
    borrow::Borrow,
    collections::{BTreeMap, BTreeSet},
    fmt::Write as _,
};

/// 民族第五講以家族、宗族為組織基礎，再由各宗族聯合。
/// 同一宗族內以家族名稱識別各家，重複登記只計一次。
pub type NationalAssembly<'a> = AssemblyState<&'a str>;

/// 名稱可借自批次資料，也可由互動過程自行持有。
#[derive(Debug, Default)]
pub struct AssemblyState<Name> {
    clans: BTreeMap<Name, BTreeSet<Name>>,
    joined: BTreeSet<Name>,
}

impl<Name: Ord> AssemblyState<Name> {
    pub fn register_family(&mut self, clan: Name, family: Name) -> bool {
        self.clans.entry(clan).or_default().insert(family)
    }

    pub fn join_assembly(&mut self, clan: Name) -> bool {
        self.clans.contains_key(&clan) && self.joined.insert(clan)
    }

    pub fn represented_families(&self) -> usize {
        self.joined.iter().map(|clan| self.clans[clan].len()).sum()
    }
}

pub fn nationalism_demo() -> String {
    let mut assembly = NationalAssembly::default();
    assembly.register_family("甲族", "東村一家");
    assembly.register_family("甲族", "西村一家");
    assembly.register_family("乙族", "南村一家");
    assembly.join_assembly("甲族");
    let before = assembly.represented_families();
    assembly.join_assembly("乙族");
    format!(
        "民族第五講｜從家族、宗族組成國族團體\n甲族推派代表時，聯合團體涵蓋 {before} 家。乙族加入後，共涵蓋 {} 家。",
        assembly.represented_families()
    )
}

/// 民權第六講將對人的選舉、罷免和對法的創制、複決交給人民。
/// 此處以一項公職和具名的法案記錄人民已議決的結果。
#[derive(Clone, Copy, Debug)]
pub enum PopularDecision<'a> {
    Elect(&'a str),
    Recall(&'a str),
    Enact(&'a str),
    Repeal(&'a str),
    Amend { old: &'a str, new: &'a str },
}

pub type Polity<'a> = PolityState<&'a str>;

/// 只有當選人與生效法律需要儲存，其他操作可以借用當下的輸入。
#[derive(Debug, Default)]
pub struct PolityState<Name> {
    pub officeholder: Option<Name>,
    laws: BTreeSet<Name>,
}

impl<Name: Ord + Borrow<str>> PolityState<Name> {
    /// 依人民的決議更新現任者與現行法律。
    ///
    /// # Errors
    ///
    /// 決議與現狀不合時回傳說明，現任者與法律都保持原樣：罷免的人並未任職、
    /// 創制已生效的法律、廢止或修正查無的法律，或修正後的名稱與原名相同、已為其他現行法律所用。
    pub fn apply<'a>(&mut self, decision: PopularDecision<'a>) -> Result<(), &'static str>
    where
        Name: From<&'a str>,
    {
        match decision {
            PopularDecision::Elect(name) => self.officeholder = Some(Name::from(name)),
            PopularDecision::Recall(name)
                if self.officeholder.as_ref().map(Borrow::borrow) == Some(name) =>
            {
                self.officeholder = None;
            }
            PopularDecision::Recall(_) => return Err("被罷免者並未擔任此職"),
            PopularDecision::Enact(law) => {
                if !self.laws.insert(Name::from(law)) {
                    return Err("法案已生效");
                }
            }
            PopularDecision::Repeal(law) => {
                if !self.laws.remove(law) {
                    return Err("查無這項現行法律");
                }
            }
            PopularDecision::Amend { old, new } => {
                if !self.has_law(old) {
                    return Err("查無這項現行法律");
                }
                if old == new {
                    return Err("請為新版本指定不同名稱");
                }
                if self.has_law(new) {
                    return Err("新法名稱已由其他現行法律使用");
                }
                self.laws.remove(old);
                self.laws.insert(Name::from(new));
            }
        }
        Ok(())
    }

    pub fn has_law(&self, law: &str) -> bool {
        self.laws.contains(law)
    }
}

/// 民權第六講的五個治權及其職掌。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GovernmentTask {
    Administer,
    Legislate,
    Adjudicate,
    Examine,
    Censure,
}

impl GovernmentTask {
    pub fn responsible_yuan(self) -> &'static str {
        match self {
            Self::Administer => "行政院",
            Self::Legislate => "立法院",
            Self::Adjudicate => "司法院",
            Self::Examine => "考試院",
            Self::Censure => "監察院",
        }
    }
}

pub fn democracy_demo() -> String {
    use GovernmentTask::*;
    use PopularDecision::*;
    let mut polity = Polity::default();
    polity.apply(Elect("林代表")).expect("此職可選舉");
    polity.apply(Enact("水利法")).expect("法案首次創制");
    let mut report = format!(
        "民權第六講｜人民掌政權，政府行治權\n選舉後由{}就任。人民創制水利法後，現行法律共 {} 部。",
        polity.officeholder.expect("已選出代表"),
        polity.laws.len(),
    );
    polity.apply(Repeal("水利法")).expect("法案已生效");
    polity.apply(Recall("林代表")).expect("代表已就任");
    write!(
        report,
        "\n人民複決廢止水利法後，現行法律共 {} 部。罷免後，該職{}。",
        polity.laws.len(),
        polity.officeholder.unwrap_or("出缺")
    )
    .unwrap();
    for (task, example) in [
        (Administer, "施行水利政策"),
        (Legislate, "制定法律"),
        (Adjudicate, "審理訴訟"),
        (Examine, "考選官員"),
        (Censure, "糾察官員"),
    ] {
        write!(report, "\n{example}由{}辦理。", task.responsible_yuan()).unwrap();
    }
    report
}

/// 民生第二講的平均地權。兩個價格均為素地價，建物等人工改良另行補償。
#[derive(Clone, Copy, Debug)]
pub struct LandValuation {
    pub declared: u64,
}

impl LandValuation {
    pub fn public_increment(self, later_land_value: u64) -> u64 {
        later_land_value.saturating_sub(self.declared)
    }

    pub fn purchase_price(self) -> u64 {
        self.declared
    }

    /// 稅率由呼叫者提供，單位為百分比。示例金額以整元為單位，尾數捨去。
    pub fn annual_tax(self, percent: u8) -> u128 {
        u128::from(self.declared) * u128::from(percent) / 100
    }
}

/// 民生第二講把對私人所得課稅與發展國營實業並列。此例簡化為單一所得稅率。
#[derive(Debug)]
pub enum Enterprise {
    Private { income_tax_percent: u8 },
    Public,
}

impl Enterprise {
    pub fn public_revenue(&self, net_earnings: u64) -> u128 {
        match self {
            Self::Private { income_tax_percent } => {
                u128::from(net_earnings) * u128::from(*income_tax_percent) / 100
            }
            Self::Public => u128::from(net_earnings),
        }
    }
}

pub fn livelihood_demo() -> String {
    let land = LandValuation { declared: 10_000 };
    let later = 1_000_000;
    let private = Enterprise::Private {
        income_tax_percent: 10,
    };
    let earnings = 1000;
    format!(
        "民生第二講｜平均地權與節制資本\n照價收買的素地價款為地主自報的 {} 元，建物等人工改良另行補償。示例稅率 1% 時，年稅 {} 元。\n講中的素地漲至 {later} 元時，漲價歸公 {} 元。\n以淨收益 {earnings} 元比較，私營事業按示例所得稅率 10% 繳 {} 元，國營鐵路的淨收益 {} 元歸公。",
        land.purchase_price(),
        land.annual_tax(1),
        land.public_increment(later),
        private.public_revenue(earnings),
        Enterprise::Public.public_revenue(earnings)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn amendments_replace_only_the_old_law_after_all_checks_pass() {
        use PopularDecision::*;
        let mut polity = Polity::default();
        polity.apply(Enact("水利法")).unwrap();
        polity.apply(Enact("教育法")).unwrap();
        for (old, new) in [
            ("公路法", "公路修正法"),
            ("水利法", "水利法"),
            ("水利法", "教育法"),
        ] {
            assert!(polity.apply(Amend { old, new }).is_err());
            assert_eq!(polity.laws, BTreeSet::from(["水利法", "教育法"]));
        }
        polity
            .apply(Amend {
                old: "水利法",
                new: "水利修正法",
            })
            .unwrap();
        assert_eq!(polity.laws, BTreeSet::from(["水利修正法", "教育法"]));
    }

    #[test]
    fn joining_unites_registered_groups_without_counting_a_family_twice() {
        let mut assembly = NationalAssembly::default();
        assert!(!assembly.join_assembly("甲族"));
        assert!(assembly.register_family("甲族", "東村一家"));
        assert!(!assembly.register_family("甲族", "東村一家"));
        assert!(assembly.register_family("乙族", "南村一家"));
        assert_eq!(assembly.represented_families(), 0);
        assert!(assembly.join_assembly("甲族"));
        assert!(!assembly.join_assembly("甲族"));
        assert_eq!(assembly.represented_families(), 1);
        assert!(assembly.join_assembly("乙族"));
        assert_eq!(assembly.represented_families(), 2);
    }

    #[test]
    fn four_powers_change_only_the_affected_office_or_law() {
        use PopularDecision::*;
        let mut polity = Polity::default();
        polity.apply(Elect("甲")).unwrap();
        polity.apply(Enact("乙法")).unwrap();
        assert!(polity.apply(Recall("丙")).is_err());
        assert_eq!(polity.officeholder, Some("甲"));
        assert!(polity.apply(Enact("乙法")).is_err());
        polity.apply(Recall("甲")).unwrap();
        assert!(polity.officeholder.is_none());
        assert!(polity.has_law("乙法"));
        polity.apply(Repeal("乙法")).unwrap();
        assert!(!polity.has_law("乙法"));
        assert!(polity.apply(Repeal("乙法")).is_err());
    }

    #[test]
    fn declared_price_controls_tax_and_buyout_and_only_gains_accrue() {
        let land = LandValuation { declared: 10_000 };
        assert_eq!(land.purchase_price(), 10_000);
        assert_eq!(land.annual_tax(1), 100);
        assert_eq!(land.public_increment(1_000_000), 990_000);
        assert_eq!(land.public_increment(10_000), 0);
        assert_eq!(land.public_increment(8_000), 0);
        assert_eq!(
            LandValuation { declared: u64::MAX }.annual_tax(100),
            u128::from(u64::MAX)
        );
    }

    #[test]
    fn public_enterprise_and_private_tax_have_different_returns() {
        assert_eq!(Enterprise::Public.public_revenue(4000), 4000);
        assert_eq!(
            Enterprise::Private {
                income_tax_percent: 5
            }
            .public_revenue(4000),
            200
        );
    }
}
