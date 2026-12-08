//! 民生四講，從「人怎樣維持生活」循次讀到土地、糧食與衣服。
//! 各講沿講稿的段序排列。展示用的價格、產量和比例在各節註明出處。

/// 孫文在食、衣兩講並舉的四項基本生活需要。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum 生活需要 {
    食,
    衣,
    住,
    行,
}

#[path = "第一講.rs"]
pub mod 第一講;

#[path = "第二講.rs"]
pub mod 第二講;

#[path = "第三講.rs"]
pub mod 第三講;

#[path = "第四講.rs"]
pub mod 第四講;
