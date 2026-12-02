//! 按一九二四年底本逐節對讀，執行同一節的 Rust 敘述。
use super::*;
use crate::{arguments::preface_passages, book::Principle};
use std::collections::BTreeSet;

#[test]
fn 全書逐節核對原文並執行() {
    let mut 講本 = std::iter::once(preface_passages()).chain(
        Principle::ALL
            .into_iter()
            .flat_map(Principle::chapters)
            .map(|講| 講.passages()),
    );
    let mut 節數 = 0;
    let mut 段落數 = 0;
    for (篇名, 各節) in 全書 {
        let 段群 = 講本.next().expect("本篇有對應底本").expect("底本分段");
        assert_eq!(各節.len(), 段群.len(), "{篇名}的節數");
        let mut 節名 = BTreeSet::new();
        for (節, 原文) in 各節.iter().zip(段群) {
            assert_eq!(節.段首, 原文.step.anchor, "{篇名}〈{}〉的段首", 節.題旨);
            assert!(!節.題旨.is_empty() && 節名.insert(節.題旨));
            eprintln!(
                "{篇名}　原文第 {}–{} 段　{}",
                原文.first_paragraph, 原文.last_paragraph, 節.題旨
            );
            (節.演算)();
            節數 += 1;
            段落數 += 原文.last_paragraph - 原文.first_paragraph + 1;
        }
    }
    assert!(講本.next().is_none(), "每篇底本都有 Rust 章節");
    assert_eq!((節數, 段落數), (136, 387));
}
