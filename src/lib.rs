#![cfg_attr(doctest, doc = include_str!("../README.md"))]
//! 孫文《三民主義》一九二四年講本的可執行讀本。
//! 從 [三民主義] 閱讀 Rust 正文，從 [book] 查閱講本與日期。

pub mod arguments;
pub mod book;
pub mod lectures;
pub mod models;
pub mod republic;
#[path = "三民主義/mod.rs"]
pub mod 三民主義;
