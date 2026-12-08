//! 講次順序沿用 1924 年講本。講稿與講中模型在這裡配對。
use crate::{
    arguments::{Step, outlines},
    lectures::{LECTURES, Lecture},
};
use std::{fmt, ops::Range, str::FromStr};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Principle {
    Nationalism,
    Democracy,
    Livelihood,
}

impl Principle {
    pub const ALL: [Self; 3] = [Self::Nationalism, Self::Democracy, Self::Livelihood];

    fn range(self) -> Range<usize> {
        match self {
            Self::Nationalism => 0..6,
            Self::Democracy => 6..12,
            Self::Livelihood => 12..16,
        }
    }

    pub fn chapters(self) -> impl ExactSizeIterator<Item = Chapter> {
        self.range()
            .zip(outlines(self))
            .enumerate()
            .map(move |(index, (slot, outline))| Chapter {
                principle: self,
                number: index + 1,
                transcript: &TRANSCRIPTS[slot],
                lesson: &LECTURES[slot],
                outline,
            })
    }

    pub fn chapter(self, number: usize) -> Option<Chapter> {
        self.chapters().nth(number.checked_sub(1)?)
    }
}

impl fmt::Display for Principle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Nationalism => "民族主義",
            Self::Democracy => "民權主義",
            Self::Livelihood => "民生主義",
        })
    }
}

impl FromStr for Principle {
    type Err = String;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        match name {
            "民族" | "民族主義" => Ok(Self::Nationalism),
            "民權" | "民權主義" => Ok(Self::Democracy),
            "民生" | "民生主義" => Ok(Self::Livelihood),
            _ => Err(format!("找不到「{name}」。可選民族、民權、民生。")),
        }
    }
}

pub struct Transcript {
    pub date: &'static str,
    pub text: &'static str,
}

/// 除錯輸出只列講演日期，全文仍由 `text` 閱讀。
impl fmt::Debug for Transcript {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Transcript")
            .field("date", &self.date)
            .finish_non_exhaustive()
    }
}

macro_rules! transcript {
    ($filename:literal, $date:literal) => {
        Transcript {
            date: $date,
            text: include_str!(concat!("../corpus/", $filename, ".txt")),
        }
    };
}

pub const PREFACE: Transcript = transcript!("preface", "1924-03-30");

const TRANSCRIPTS: [Transcript; LECTURES.len()] = [
    transcript!("nationalism-1", "1924-01-27"),
    transcript!("nationalism-2", "1924-02-03"),
    transcript!("nationalism-3", "1924-02-10"),
    transcript!("nationalism-4", "1924-02-17"),
    transcript!("nationalism-5", "1924-02-24"),
    transcript!("nationalism-6", "1924-03-02"),
    transcript!("democracy-1", "1924-03-09"),
    transcript!("democracy-2", "1924-03-16"),
    transcript!("democracy-3", "1924-03-23"),
    transcript!("democracy-4", "1924-04-13"),
    transcript!("democracy-5", "1924-04-20"),
    transcript!("democracy-6", "1924-04-26"),
    transcript!("livelihood-1", "1924-08-03"),
    transcript!("livelihood-2", "1924-08-10"),
    transcript!("livelihood-3", "1924-08-17"),
    transcript!("livelihood-4", "1924-08-24"),
];

#[derive(Clone, Copy, Debug)]
pub struct Chapter {
    pub principle: Principle,
    pub number: usize,
    pub transcript: &'static Transcript,
    pub lesson: &'static Lecture,
    pub(crate) outline: &'static [Step],
}

impl fmt::Display for Chapter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}第{}講", self.principle, self.number)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_lesson_points_back_to_its_source() {
        let mut total = 0;
        for (principle, count) in Principle::ALL.into_iter().zip([6, 6, 4]) {
            assert_eq!(principle.chapters().len(), count);
            for chapter in principle.chapters() {
                assert!(
                    chapter.transcript.text.contains(chapter.lesson.anchor),
                    "{chapter}"
                );
                total += 1;
            }
            assert!(principle.chapter(0).is_none());
            assert!(principle.chapter(count + 1).is_none());
        }
        assert_eq!(total, LECTURES.len());
    }
}
