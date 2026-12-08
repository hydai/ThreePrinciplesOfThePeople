//! 每講取一個可以改變條件的問題。情境中的數量是教學假設，講中自帶的算例另行標明。

use crate::{
    models::LandValuation,
    三民主義::{
        民權::{
            第一講::{公共工程, 實際興辦, 決議制度},
            第三講::{人像, 立足與頭頂},
            第五講::{司機選路, 路線},
        },
        民生::第三講::可出口糧食,
    },
};
use std::collections::BTreeSet;

#[derive(Debug)]
pub struct Lecture {
    pub subject: &'static str,
    pub thesis: &'static str,
    pub anchor: &'static str,
    pub scenarios: [Scenario; 2],
}

#[derive(Debug)]
pub struct Scenario {
    pub label: &'static str,
    evaluate: fn() -> String,
}

impl Scenario {
    pub fn run(&self) -> String {
        (self.evaluate)()
    }
}

const fn scenario(label: &'static str, evaluate: fn() -> String) -> Scenario {
    Scenario { label, evaluate }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum GroupFormation {
    SharedCustoms,
    PoliticalConquest,
}

fn classify_formation(basis: GroupFormation) -> String {
    match basis {
        GroupFormation::SharedCustoms => "按本講的用語，共同生活與習慣逐漸形成的群體屬於「民族」。",
        GroupFormation::PoliticalConquest => {
            "按本講的用語，征服將土地置於同一政權之下，擴大的是「國家」的疆域。"
        }
    }
    .into()
}

fn trade_balance(imports: u32, exports: u32) -> String {
    use std::cmp::Ordering;
    match imports.cmp(&exports) {
        Ordering::Greater => format!("進口多於出口 {} 萬元，稱為入超。", imports - exports),
        Ordering::Less => format!("出口多於進口 {} 萬元，稱為出超。", exports - imports),
        Ordering::Equal => "進出口相抵。".into(),
    }
}

fn surviving_channels(written: bool, oral: bool) -> String {
    let surviving: Vec<_> = [("書籍", written), ("會黨口傳", oral)]
        .into_iter()
        .filter_map(|(channel, preserved)| preserved.then_some(channel))
        .collect();
    if surviving.is_empty() {
        "兩條傳承途徑都中斷。".into()
    } else {
        format!("仍可經由{}傳下這個觀念。", surviving.join("、"))
    }
}

fn international_union(equal_standing: &[bool; 3]) -> String {
    if equal_standing.iter().all(|equal| *equal) {
        "各方都能以平等地位參與，符合講中所說走向大同的前提。".into()
    } else {
        "仍有一方居於從屬地位。依本講的推論，應先恢復其民族自主。".into()
    }
}

fn common_assembly(delegations: &[&str; 3]) -> String {
    let represented: BTreeSet<_> = delegations.iter().collect();
    if represented.len() == 1 {
        "與會者都來自同一宗族，團結的範圍仍在族內。".into()
    } else {
        format!(
            "{} 個不同宗族共同議事，示範從族內互助擴大結合範圍的一步。",
            represented.len()
        )
    }
}

fn learning_program(preserved_learning: bool, studies_science: bool) -> String {
    match (preserved_learning, studies_science) {
        (true, true) => "保存固有道德與知識，也學習新科學，兩項工作皆已列入。",
        (true, false) => "已有傳承，尚缺學習外國科學的工作。",
        (false, true) => "已有科學學習，尚缺講中所重視的道德與知識傳承。",
        (false, false) => "傳承與學習兩項工作都尚未列入。",
    }
    .into()
}

fn public_works(制度: 決議制度) -> String {
    use 公共工程::{修宮苑, 修水渠};
    let 民意 = [修水渠, 修宮苑, 修水渠];
    let 工程 = 實際興辦(制度, 修宮苑, &民意, 修宮苑);
    format!("君主主張修宮苑，三位居民有兩位主張修水渠。實際興辦的工程是{工程:?}。")
}

fn freedom_to_set_tariffs(foreign_veto: bool) -> String {
    if foreign_veto {
        "個人可以自由往來，國家調整本國關稅仍受外國否決權所限。".into()
    } else {
        "個人可以自由往來，國家在這件事上也能自行決定。".into()
    }
}

fn equality_diagram(feet: [i32; 2], heights: [u32; 2]) -> String {
    let figures = [
        人像 {
            立足處: feet[0],
            身高: heights[0],
        },
        人像 {
            立足處: feet[1],
            身高: heights[1],
        },
    ];
    match 立足與頭頂(&figures) {
        (true, _) => "兩人站在同一水平線，符合講中所說立足點的平等。",
        (false, true) => "兩人的頭頂齊平，腳下高度卻不同。這對應講中的「平頭」圖。",
        (false, false) => "兩人的立足點不同，頭頂也未齊平。",
    }
    .into()
}

fn representative_bill(assembly_passed: bool) -> String {
    if assembly_passed {
        "議會已通過，法案可以執行。本情境中，人民藉代表參與這項決定。".into()
    } else {
        "議會未通過，法案停下。只具選舉權的人民無法直接使它生效。".into()
    }
}

fn drive_to_hongkou(main_road_minutes: u16, detour_minutes: u16) -> String {
    let route = |路名, 行車分鐘| 路線 {
        路名,
        通往: "虹口",
        行車分鐘,
        等候分鐘: 0,
    };
    let routes = [
        route("大路", main_road_minutes),
        route("繞道", detour_minutes),
    ];
    let chosen = 司機選路("虹口", &routes).expect("兩條路都通往虹口");
    format!(
        "乘客指定虹口，司機選擇{}，預計 {} 分鐘抵達。",
        chosen.路名,
        chosen.需時()
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Controlled {
    Officeholder,
    Law,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Operation {
    Establish,
    Reconsider,
}

fn popular_power(object: Controlled, operation: Operation) -> &'static str {
    match (object, operation) {
        (Controlled::Officeholder, Operation::Establish) => "選舉",
        (Controlled::Officeholder, Operation::Reconsider) => "罷免",
        (Controlled::Law, Operation::Establish) => "創製",
        (Controlled::Law, Operation::Reconsider) => "複決",
    }
}

fn four_powers(object: Controlled) -> String {
    let establish = popular_power(object, Operation::Establish);
    let reconsider = popular_power(object, Operation::Reconsider);
    format!("對此對象，人民可行使{establish}權與{reconsider}權。兩者都屬政權。")
}

fn cost_to_consumer(producer_price: u32, merchant_fee: u32, cooperative_cost: u32) -> String {
    let retail = u64::from(producer_price) + u64::from(merchant_fee);
    let cooperative = u64::from(producer_price) + u64::from(cooperative_cost);
    format!("每件經商人分配為 {retail} 元，經合作社分配為 {cooperative} 元。")
}

fn land_settlement(declared: u64, later: u64) -> String {
    let land = LandValuation { declared };
    let increment = land.public_increment(later);
    format!("地價從 {declared} 元變為 {later} 元，其中 {increment} 元是本例的漲價歸公額。")
}

fn granary(stock: u32, annual_need: u32) -> String {
    let export = 可出口糧食(stock, annual_need);
    format!("先留三年口糧。在庫 {stock} 石、每年需 {annual_need} 石，可供出口 {export} 石。")
}

struct Garment {
    protects_body: bool,
    presentable: bool,
    permits_work: bool,
}

impl Garment {
    fn assess(self) -> String {
        let unmet: Vec<_> = [
            ("護體", self.protects_body),
            ("美觀", self.presentable),
            ("方便工作", self.permits_work),
        ]
        .into_iter()
        .filter_map(|(need, met)| (!met).then_some(need))
        .collect();
        if unmet.is_empty() {
            "護體、美觀、方便工作，三種需要皆已滿足。".into()
        } else {
            format!("這件衣服還欠缺{}。", unmet.join("、"))
        }
    }
}

pub const LECTURES: [Lecture; 16] = [
    Lecture {
        subject: "民族怎樣形成？",
        thesis: "孫文從思想、信仰與力量解釋「主義」，再分辨民族與國家。他把血統、生活、語言、宗教與風俗列作民族形成的因素，並以各國人口的消長說明自己的危機感。",
        anchor: "用王道造成的團體，便是民族",
        scenarios: [
            scenario("長期共同生活形成習慣", || {
                classify_formation(GroupFormation::SharedCustoms)
            }),
            scenario("征服後改劃國界", || {
                classify_formation(GroupFormation::PoliticalConquest)
            }),
        ],
    },
    Lecture {
        subject: "從海關帳看經濟壓迫",
        thesis: "在孫文對當時中國的診斷中，政治、經濟與人口壓力同時存在。他從關稅受制、進出口差額、銀行和航運等處追問，為什麼有些損失在日常生活中不容易察覺。",
        anchor: "進口貨超過出口貨",
        scenarios: [
            scenario("進口一百萬、出口七十萬", || {
                trade_balance(100, 70)
            }),
            scenario("進口七十萬、出口一百萬", || {
                trade_balance(70, 100)
            }),
        ],
    },
    Lecture {
        subject: "民族意識如何傳下來？",
        thesis: "孫文追述明清以來書籍與會黨傳遞民族思想的經過，將禁書、組織瓦解及天下觀念與民族意識的消退連在一起。",
        anchor: "保存在文字裏頭的",
        scenarios: [
            scenario("書籍遭禁，會黨仍在口授", || {
                surviving_channels(false, true)
            }),
            scenario("書籍與口傳兩路都中斷", || {
                surviving_channels(false, false)
            }),
        ],
    },
    Lecture {
        subject: "世界大同需要什麼前提？",
        thesis: "孫文借歐戰與帝國擴張追問，強國要求弱小民族放棄民族主義時，雙方地位是否平等。他把各民族恢復地位與和平共處，列為通往世界大同的條件。",
        anchor: "民族自由平等的地位恢復起來",
        scenarios: [
            scenario("三個民族皆有平等地位", || {
                international_union(&[true, true, true])
            }),
            scenario("其中一方仍受支配", || {
                international_union(&[true, false, true])
            }),
        ],
    },
    Lecture {
        subject: "從宗族結合走向國族",
        thesis: "孫文主張先使人了解民族面臨的危機，再借既有的宗族聯繫擴大結合。他將這種團結與抵禦經濟壓迫的不合作相連。",
        anchor: "由宗族團體，結合成一個民族的大團體",
        scenarios: [
            scenario("三位代表出自同一宗族", || {
                common_assembly(&["甲", "甲", "甲"])
            }),
            scenario("三個宗族各派一名代表", || {
                common_assembly(&["甲", "乙", "丙"])
            }),
        ],
    },
    Lecture {
        subject: "恢復民族地位以後",
        thesis: "孫文一面談固有道德、知識與能力的傳承，一面以電力等例子說明應學習外國科學。他要求復強後的中國對弱小民族負起扶持之責。",
        anchor: "學外國之所長",
        scenarios: [
            scenario("保存固有知識，尚未學習近代科學", || {
                learning_program(true, false)
            }),
            scenario("在傳承之外增設科學學習", || {
                learning_program(true, true)
            }),
        ],
    },
    Lecture {
        subject: "誰有管理眾人之事的力量？",
        thesis: "孫文從「民」「權」「政治」立論，以洪荒、神權、君權與民權的歷史敘事說明政治權力的來源如何改變。",
        anchor: "民權就是人民的政治力量",
        scenarios: [
            scenario("兩方意見相異，工程由君主裁決", || {
                public_works(決議制度::君主裁決)
            }),
            scenario("兩方意見相異，工程交居民表決", || {
                public_works(決議制度::人民表決)
            }),
        ],
    },
    Lecture {
        subject: "個人自由與國家自由",
        thesis: "孫文對照歐洲爭取個人自由的歷史與當時中國面臨的外力約束。他認為中國當時最迫切的課題是組織起來，取得國家自主行動的自由。",
        anchor: "國家要得完全自由",
        scenarios: [
            scenario(
                "個人可自由往來，本國稅率受外國支配",
                || freedom_to_set_tariffs(true),
            ),
            scenario(
                "個人可自由往來，國家也能自主調整稅率",
                || freedom_to_set_tariffs(false),
            ),
        ],
    },
    Lecture {
        subject: "把平等線畫在哪裡？",
        thesis: "孫文用人的身高與腳下的地面作圖，區分相同的政治立足點與強求結果一律齊平。他從這個比喻進一步主張有能力者應為眾人服務。",
        anchor: "各人在政治上的立足點都是平等",
        scenarios: [
            scenario("身高不同，兩人站在同一地面", || {
                equality_diagram([0, 0], [160, 180])
            }),
            scenario("矮者墊高二十公分，讓頭頂齊平", || {
                equality_diagram([20, 0], [160, 180])
            }),
        ],
    },
    Lecture {
        subject: "代議制度的決定權在哪裡？",
        thesis: "孫文回顧美、法、英、德走過的不同道路，特別追問人民選出代表之後，還能如何參與決定。他把代議制度的侷限留給後兩講處理。",
        anchor: "由議會通過，才能執行",
        scenarios: [
            scenario("在講中描述的代議制，議會通過法案", || {
                representative_bill(true)
            }),
            scenario("在同一制度中，議會否決法案", || {
                representative_bill(false)
            }),
        ],
    },
    Lecture {
        subject: "虹口之行與權能區分",
        thesis: "乘客要去虹口，熟悉交通的司機決定怎麼走。孫文以這段乘車經驗區分決定目的的權力與執行事務的專業，藉以說明人民和政府的關係。",
        anchor: "車伕是有能而無權的",
        scenarios: [
            scenario(
                "去虹口的大路需二十五分鐘，繞道只需十五分鐘",
                || drive_to_hongkou(25, 15),
            ),
            scenario(
                "大路已疏通，需十分鐘，繞道仍需十五分鐘",
                || drive_to_hongkou(10, 15),
            ),
        ],
    },
    Lecture {
        subject: "人民四權與政府五權",
        thesis: "孫文將選舉、罷免、創製、複決列為人民的政權。人民可用複決改訂既有法律，使新法取代舊法。政府的治權則分行政、立法、司法、考試、監察五項。",
        anchor: "選舉權、罷免權、創製權和復決權",
        scenarios: [
            scenario("人民要掌握公職人員的任免", || {
                four_powers(Controlled::Officeholder)
            }),
            scenario("人民要掌握法律的創立與修廢", || {
                four_powers(Controlled::Law)
            }),
        ],
    },
    Lecture {
        subject: "改良生活如何推動社會變遷？",
        thesis: "孫文從人民生活的需要討論工業社會，與馬克思的階級鬥爭論辯。他列舉工業改良、交通公營、直接課稅及分配社會化，消費合作社就是其中一例。",
        anchor: "由社會組織團體來分配貨物",
        scenarios: [
            scenario(
                "成本十元，商人加價五元，合作社每件分配費兩元",
                || cost_to_consumer(10, 5, 2),
            ),
            scenario("合作社每件分配費也達五元", || {
                cost_to_consumer(10, 5, 5)
            }),
        ],
    },
    Lecture {
        subject: "哪一部分地價歸公？",
        thesis: "孫文以地主申報的價格作為徵稅與收買的依據，主張社會發展帶來的日後地價增額歸公。對工商業則提倡節制私人資本、發達國家資本。",
        anchor: "所漲高的九十九萬元",
        scenarios: [
            scenario(
                "講中定價一萬元、後漲至一百萬元的土地",
                || land_settlement(10_000, 1_000_000),
            ),
            scenario("同一筆土地定價後價格持平", || {
                land_settlement(10_000, 10_000)
            }),
        ],
    },
    Lecture {
        subject: "糧倉裡有多少米可以出口？",
        thesis: "孫文將耕者有其田、改良農業生產與分配連在一起。他提出先儲足國人三年所需的口糧，再將剩餘的糧食出口。",
        anchor: "要全國人民有三年之糧",
        scenarios: [
            scenario("年需一百石，現有二百石", || granary(200, 100)),
            scenario("年需一百石，現有三百五十石", || {
                granary(350, 100)
            }),
        ],
    },
    Lecture {
        subject: "一件衣服要滿足哪些需要？",
        thesis: "孫文從絲、麻、棉、毛及其加工談穿衣，回顧衣服護體、裝飾和顯示等級的用途。他主張配合人口與氣候供衣，還要讓做工的人穿得合用。",
        anchor: "能護體、能美觀、又能方便不礙於作工",
        scenarios: [
            scenario("衣服保暖好看，袖口卻妨礙工作", || {
                Garment {
                    protects_body: true,
                    presentable: true,
                    permits_work: false,
                }
                .assess()
            }),
            scenario("改妥袖口，保留保暖與外觀", || {
                Garment {
                    protects_body: true,
                    presentable: true,
                    permits_work: true,
                }
                .assess()
            }),
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_lecture_compares_distinct_conditions_and_results() {
        for lecture in LECTURES {
            let [first, second] = lecture.scenarios;
            assert_ne!(first.label, second.label, "{}", lecture.subject);
            assert_ne!(first.run(), second.run(), "{}", lecture.subject);
        }
    }

    #[test]
    fn three_year_reserve_includes_the_boundary() {
        assert_eq!(可出口糧食(299, 100), 0);
        assert_eq!(可出口糧食(300, 100), 0);
        assert_eq!(可出口糧食(301, 100), 1);
        assert_eq!(可出口糧食(u32::MAX, u32::MAX), 0);
    }

    #[test]
    fn driver_selects_the_faster_route_to_the_same_destination() {
        assert_eq!(
            drive_to_hongkou(25, 15),
            "乘客指定虹口，司機選擇繞道，預計 15 分鐘抵達。"
        );
        assert_eq!(
            drive_to_hongkou(10, 15),
            "乘客指定虹口，司機選擇大路，預計 10 分鐘抵達。"
        );
    }

    #[test]
    fn popular_powers_distinguish_officials_from_laws() {
        use Controlled::{Law, Officeholder};
        use Operation::{Establish, Reconsider};
        assert_eq!(popular_power(Officeholder, Establish), "選舉");
        assert_eq!(popular_power(Officeholder, Reconsider), "罷免");
        assert_eq!(popular_power(Law, Establish), "創製");
        assert_eq!(popular_power(Law, Reconsider), "複決");
    }
}
