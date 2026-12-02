//! 按一九二四年講本順序編寫的 Rust 讀本，從 [自序] 開始閱讀。

#[path = "自序.rs"]
pub mod 自序;

#[path = "民族/mod.rs"]
pub mod 民族;

#[path = "民權/mod.rs"]
pub mod 民權;

/// 段首定位原文，題旨指出本節要回答的問題，函式演示實際論證或檢讀史料。
pub struct 節 {
    pub 段首: &'static str,
    pub 題旨: &'static str,
    pub 演算: fn(),
}

impl 節 {
    pub(crate) const fn new(段首: &'static str, 題旨: &'static str, 演算: fn()) -> Self {
        Self {
            段首, 題旨, 演算
        }
    }
}
