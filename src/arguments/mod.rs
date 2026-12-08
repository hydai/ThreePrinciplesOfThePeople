//! 段首錨點把編者的論證綱要連回連續的原文。圖說、演講附記與檔尾換行都在所屬段內。
mod democracy;
mod livelihood;
mod nationalism;

use crate::book::{Chapter, PREFACE, Principle};
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Role {
    Definition,
    Claim,
    Evidence,
    Analogy,
    Objection,
    Proposal,
    Note,
}

impl fmt::Display for Role {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Definition => "釋義",
            Self::Claim => "立論",
            Self::Evidence => "舉證",
            Self::Analogy => "比喻",
            Self::Objection => "辨難",
            Self::Proposal => "主張",
            Self::Note => "附記",
        })
    }
}

#[derive(Debug)]
pub struct Step {
    pub(crate) anchor: &'static str,
    pub role: Role,
    pub claim: &'static str,
}

const fn step(anchor: &'static str, role: Role, claim: &'static str) -> Step {
    Step {
        anchor,
        role,
        claim,
    }
}

#[derive(Debug)]
pub struct Passage {
    pub step: &'static Step,
    pub first_paragraph: usize,
    pub last_paragraph: usize,
    pub text: &'static str,
}

/// 編者綱要的段首無法依序對上講稿。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlignError {
    /// 前一個段首之後找不到這個段首。
    MissingAnchor(&'static str),
    /// 第一個段首不在講稿開篇。
    MissingOpening,
}

impl fmt::Display for AlignError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingAnchor(anchor) => write!(f, "講稿段首無法對應「{anchor}」"),
            Self::MissingOpening => f.write_str("導讀缺少開篇段落"),
        }
    }
}

impl std::error::Error for AlignError {}

pub(crate) fn outlines(principle: Principle) -> &'static [&'static [Step]] {
    match principle {
        Principle::Nationalism => &nationalism::OUTLINES,
        Principle::Democracy => &democracy::OUTLINES,
        Principle::Livelihood => &livelihood::OUTLINES,
    }
}

impl Chapter {
    /// 依編者綱要把本講講稿切成各節。
    ///
    /// # Errors
    ///
    /// 綱要的段首無法依序在講稿中找到時，回傳 [`AlignError`]。
    pub fn passages(&self) -> Result<Vec<Passage>, AlignError> {
        align(self.transcript.text, self.outline)
    }
}

/// 依成書經過把自序切成各節。
///
/// # Errors
///
/// 段首無法依序在自序中找到時，回傳 [`AlignError`]。
pub fn preface_passages() -> Result<Vec<Passage>, AlignError> {
    const STEPS: &[Step] = &[
        step(
            "自《建國方略》",
            Role::Evidence,
            "孫文交代《國家建設》原擬八冊、各冊完稿程度，以及草稿與參考書在廣州兵變中焚毀的經過。",
        ),
        step(
            "茲值國民黨改組",
            Role::Proposal,
            "改組後重開講席，由黃昌穀筆記、鄒魯讀校。孫文解釋先印民族主義的緣由，並請讀者補其闕遺。",
        ),
        step("民國十三年三月三十日", Role::Note, "署序日期、地點與用印。"),
    ];
    align(PREFACE.text, STEPS)
}

fn align(text: &'static str, steps: &'static [Step]) -> Result<Vec<Passage>, AlignError> {
    // 每個位置也是前一段群的結尾。保留分隔符，讓所有切片相接可還原全文。
    let mut starts = Vec::with_capacity(steps.len() + 1);
    let mut byte = 0;
    let mut paragraph_count = 0;
    for paragraph in text.split_inclusive("\n\n") {
        let next = steps.get(starts.len());
        if next.is_some_and(|s| paragraph.trim_start().starts_with(s.anchor)) {
            starts.push((paragraph_count, byte));
        }
        paragraph_count += 1;
        byte += paragraph.len();
    }
    if let Some(missing) = steps.get(starts.len()) {
        return Err(AlignError::MissingAnchor(missing.anchor));
    }
    if starts.first() != Some(&(0, 0)) {
        return Err(AlignError::MissingOpening);
    }
    starts.push((paragraph_count, byte));
    Ok(steps
        .iter()
        .zip(starts.windows(2))
        .map(|(step, bounds)| {
            let (first, start) = bounds[0];
            let (last, end) = bounds[1];
            Passage {
                step,
                first_paragraph: first + 1,
                last_paragraph: last,
                text: &text[start..end],
            }
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(original: &str, passages: &[Passage]) {
        let reassembled: String = passages.iter().map(|p| p.text).collect();
        assert_eq!(original, reassembled);
        for passage in passages {
            assert!(passage.first_paragraph <= passage.last_paragraph);
            assert_eq!(
                original
                    .split("\n\n")
                    .filter(|p| p.trim_start().starts_with(passage.step.anchor))
                    .count(),
                1,
                "{}",
                passage.step.anchor
            );
        }
    }

    #[test]
    fn misaligned_outlines_report_which_anchor_failed() {
        const OPENING: &[Step] = &[step("甲", Role::Claim, "")];
        const LATE_START: &[Step] = &[step("乙", Role::Claim, "")];
        const UNKNOWN: &[Step] = &[step("甲", Role::Claim, ""), step("丙", Role::Claim, "")];
        assert_eq!(align("甲\n\n乙", OPENING).map(|p| p.len()), Ok(1));
        assert_eq!(
            align("甲\n\n乙", LATE_START).err(),
            Some(AlignError::MissingOpening)
        );
        let error = align("甲\n\n乙", UNKNOWN).err();
        assert_eq!(error, Some(AlignError::MissingAnchor("丙")));
        assert_eq!(error.unwrap().to_string(), "講稿段首無法對應「丙」");
    }

    #[test]
    fn following_every_argument_reconstructs_the_entire_edition() {
        check(PREFACE.text, &preface_passages().unwrap());
        for chapter in Principle::ALL.into_iter().flat_map(Principle::chapters) {
            let passages = chapter
                .passages()
                .unwrap_or_else(|e| panic!("{chapter}：{e}"));
            check(chapter.transcript.text, &passages);
        }
    }
}
