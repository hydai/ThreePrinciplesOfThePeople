//! 用同一場複決連起民權第六講與民生第二講。人物、票數門檻與價格是教學設定。

use std::{collections::BTreeSet, fmt};

use crate::models::{LandValuation, Polity, PopularDecision};

/// 公民名冊的順序也是命令列三張選票的順序。族群由公民自述。
pub const CITIZENS: [(&str, &str); 3] = [("阿山", "山族"), ("阿海", "海族"), ("阿禾", "河族")];
pub const OLD_RULE: &str = "增值歸地主";
pub const NEW_RULE: &str = "自然漲價歸公";

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Tally {
    pub yes: usize,
    pub no: usize,
}

impl Tally {
    pub fn passed(&self) -> bool {
        self.yes > self.no
    }
}

impl fmt::Display for Tally {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} 票贊成、{} 票反對", self.yes, self.no)
    }
}

/// 每案按公民代號領票。開票時交出票匭的所有權，同一票匭至此結束收票。
///
/// ```compile_fail,E0382
/// use sanmin::republic::票匭;
/// let mut 箱 = 票匭::依名冊(["阿山", "阿海"]);
/// 箱.投票("阿山", true).unwrap();
/// let 結果 = 箱.開票();
/// 箱.投票("阿海", false).unwrap();
/// ```
#[derive(Debug)]
pub struct 票匭<'a> {
    待投: BTreeSet<&'a str>,
    票數: Tally,
}

impl<'a> 票匭<'a> {
    pub fn 依名冊(names: impl IntoIterator<Item = &'a str>) -> Self {
        Self {
            待投: names.into_iter().collect(),
            票數: Tally::default(),
        }
    }

    /// 替名冊上的公民在本案記下一票。
    ///
    /// # Errors
    ///
    /// 公民不在名冊上，或已在本案投過票時回傳錯誤，票數不變。
    pub fn 投票(&mut self, 公民: &str, 贊成: bool) -> Result<(), &'static str> {
        if !self.待投.remove(公民) {
            return Err("未列入名冊或已在本案投票");
        }
        if 贊成 {
            self.票數.yes += 1;
        } else {
            self.票數.no += 1;
        }
        Ok(())
    }

    pub fn 開票(self) -> Tally {
        self.票數
    }
}

fn vote(votes: [bool; 3]) -> Result<Tally, &'static str> {
    let mut ballot = 票匭::依名冊(CITIZENS.map(|(name, _)| name));
    for ((name, _), yes) in CITIZENS.into_iter().zip(votes) {
        ballot.投票(name, yes)?;
    }
    Ok(ballot.開票())
}

#[derive(Debug)]
pub struct Sale {
    pub rule: &'static str,
    pub base_land_value: u64,
    pub total_price: u64,
    pub improvements: u64,
    pub bare_land_value: u64,
    pub natural_increment: u64,
    pub owner: u64,
    pub public: u64,
}

struct LandAccount {
    previous_bare_value: u64,
    treasury: u64,
}

fn land_rule(polity: &Polity<'_>) -> Result<&'static str, &'static str> {
    match (polity.has_law(OLD_RULE), polity.has_law(NEW_RULE)) {
        (true, false) => Ok(OLD_RULE),
        (false, true) => Ok(NEW_RULE),
        _ => Err("交易需要一項有效的地價法"),
    }
}

impl LandAccount {
    /// improvements 是本次總成交價中所有私人改良的現值。前次比較基準也採素地價。
    fn settle(
        &mut self,
        polity: &Polity<'_>,
        total_price: u64,
        improvements: u64,
    ) -> Result<Sale, &'static str> {
        let bare_land_value = total_price
            .checked_sub(improvements)
            .ok_or("私人改良現值超過成交總價")?;
        let base_land_value = self.previous_bare_value;
        let natural_increment = LandValuation {
            declared: base_land_value,
        }
        .public_increment(bare_land_value);
        let rule = land_rule(polity)?;
        let public = if rule == NEW_RULE {
            natural_increment
        } else {
            0
        };
        self.treasury = self.treasury.checked_add(public).ok_or("公庫金額溢位")?;
        self.previous_bare_value = bare_land_value;
        Ok(Sale {
            rule,
            base_land_value,
            total_price,
            improvements,
            bare_land_value,
            natural_increment,
            owner: total_price - public,
            public,
        })
    }
}

#[derive(Debug)]
pub struct Story {
    pub election: Tally,
    pub representative: &'static str,
    pub referendum: Tally,
    pub sale: Sale,
    pub recall: Tally,
    pub final_officeholder: Option<&'static str>,
    pub final_rule: &'static str,
}

/// 以固定的信任票、罷免票和同一筆土地交易，對照不同地價法複決票的效果。
///
/// # Errors
///
/// 任一步驟無法完成時，回傳該步驟的說明並停止推演：收票失敗、代表未當選、
/// 法律無法創制或修正、罷免對象未任職、私人改良現值超過成交總價、公庫溢位，
/// 或結算時沒有唯一有效的地價法。照目前的教學設定，八種複決票組合都能完成推演。
pub fn simulate(votes: [bool; 3]) -> Result<Story, &'static str> {
    use PopularDecision::*;
    let mut polity = Polity::default();
    polity.apply(Enact(OLD_RULE))?;

    let election = vote([true, true, false])?;
    if election.passed() {
        polity.apply(Elect("阿海"))?;
    }
    let representative = polity.officeholder.ok_or("代表未當選")?;

    let referendum = vote(votes)?;
    if referendum.passed() {
        polity.apply(Amend {
            old: OLD_RULE,
            new: NEW_RULE,
        })?;
    }
    let mut account = LandAccount {
        previous_bare_value: 100,
        treasury: 0,
    };
    let sale = account.settle(&polity, 160, 20)?;

    let recall = vote([true, true, false])?;
    if recall.passed() {
        polity.apply(Recall(representative))?;
    }
    let final_rule = land_rule(&polity)?;
    Ok(Story {
        election,
        representative,
        referendum,
        sale,
        recall,
        final_officeholder: polity.officeholder,
        final_rule,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_registered_citizen_has_one_vote_in_each_ballot() {
        let mut ballot = 票匭::依名冊(CITIZENS.map(|(name, _)| name));
        assert!(ballot.投票("訪客", true).is_err());
        for (name, _) in CITIZENS {
            ballot.投票(name, true).unwrap();
            assert!(ballot.投票(name, false).is_err());
        }
        assert_eq!(ballot.開票(), Tally { yes: 3, no: 0 });
        assert!(!Tally { yes: 1, no: 1 }.passed());
        assert!(!Tally::default().passed());
    }

    #[test]
    fn one_vote_changes_the_law_and_receipt_which_outlast_the_officeholder() {
        for (votes, yes, rule, owner, public) in [
            ([true, true, false], 2, NEW_RULE, 120, 40),
            ([true, false, false], 1, OLD_RULE, 160, 0),
        ] {
            let story = simulate(votes).unwrap();
            assert_eq!(story.referendum, Tally { yes, no: 3 - yes });
            assert_eq!(story.representative, "阿海");
            assert_eq!(story.final_officeholder, None);
            assert_eq!(story.final_rule, rule);
            assert_eq!(story.sale.rule, rule);
            assert_eq!(story.sale.bare_land_value, 140);
            assert_eq!(story.sale.natural_increment, 40);
            assert_eq!((story.sale.owner, story.sale.public), (owner, public));
        }
    }

    #[test]
    fn resales_compare_bare_values_and_count_each_increment_once() {
        let mut polity = Polity::default();
        polity.apply(PopularDecision::Enact(NEW_RULE)).unwrap();
        let mut account = LandAccount {
            previous_bare_value: 100,
            treasury: 0,
        };
        for (total, improvements, public) in
            [(160, 20, 40), (160, 20, 0), (180, 40, 0), (170, 40, 0)]
        {
            let sale = account.settle(&polity, total, improvements).unwrap();
            assert_eq!(sale.public, public);
            assert_eq!(sale.public + sale.owner, total);
        }
        assert_eq!((account.previous_bare_value, account.treasury), (130, 40));
    }

    #[test]
    fn rejected_sales_preserve_the_next_basis_and_public_balance() {
        let mut polity = Polity::default();
        polity.apply(PopularDecision::Enact(NEW_RULE)).unwrap();
        let mut account = LandAccount {
            previous_bare_value: 100,
            treasury: u64::MAX,
        };
        for (price, improvements) in [(160, 20), (10, 11)] {
            assert!(account.settle(&polity, price, improvements).is_err());
            assert_eq!(
                (account.previous_bare_value, account.treasury),
                (100, u64::MAX)
            );
        }
    }
}
