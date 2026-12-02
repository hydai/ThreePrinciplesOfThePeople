# 孫中山用 Rust 重寫三民主義

翻開民權第一講。君主想修宮苑，三位居民裡有兩位想修水渠。保持君命、選票與現狀相同，只換掉制度，最後動工的是哪一項？

```rust
use sanmin::三民主義::民權::第一講::{
    公共工程::{修宮苑, 修水渠},
    實際興辦,
    決議制度::{人民表決, 君主裁決},
};

let 君命 = 修宮苑;
let 民意 = [修水渠, 修宮苑, 修水渠];
let 現狀 = 修宮苑;

assert_eq!(實際興辦(君主裁決, 君命, &民意, 現狀), 修宮苑);
assert_eq!(實際興辦(人民表決, 君命, &民意, 現狀), 修水渠);
```

孫文從「管理眾人的事」講到民權。工程與選票是編者的例子。決定結果的分支、計票與平票處理都可以在這一講的 Rust 裡讀到。[讀民權第一講](src/三民主義/民權/第一講.rs) · [對照原文](corpus/democracy-1.txt)

## Rust 正文

底本是孫文在廣州講授的 1924 年《三民主義》。先讀自序裡八冊手稿的命運，再依講次讀下去。點篇名可開啟 Rust 原始檔，點「原文」可對讀講稿。[自序](src/三民主義/自序.rs) · [原文](corpus/preface.txt)

| 講次 | 民族主義 | 民權主義 | 民生主義 |
| --- | --- | --- | --- |
| 第一講 | [主義、國家與民族](src/三民主義/民族/第一講.rs) · [原文](corpus/nationalism-1.txt) | [誰有管理眾人之事的力量](src/三民主義/民權/第一講.rs) · [原文](corpus/democracy-1.txt) | [民生與社會進化](src/三民主義/民生/第一講.rs) · [原文](corpus/livelihood-1.txt) |
| 第二講 | [政治壓迫與經濟帳](src/三民主義/民族/第二講.rs) · [原文](corpus/nationalism-2.txt) | [個人與國家的自由](src/三民主義/民權/第二講.rs) · [原文](corpus/democracy-2.txt) | [平均地權與節制資本](src/三民主義/民生/第二講.rs) · [原文](corpus/livelihood-2.txt) |
| 第三講 | [民族思想的傳承與散失](src/三民主義/民族/第三講.rs) · [原文](corpus/nationalism-3.txt) | [平等線畫在哪裡](src/三民主義/民權/第三講.rs) · [原文](corpus/democracy-3.txt) | [從田裡的收成到各戶的飯桌](src/三民主義/民生/第三講.rs) · [原文](corpus/livelihood-3.txt) |
| 第四講 | [民族自決與世界大同](src/三民主義/民族/第四講.rs) · [原文](corpus/nationalism-4.txt) | [代議制度的經驗與限制](src/三民主義/民權/第四講.rs) · [原文](corpus/democracy-4.txt) | [從纖維、關稅到人人有衣](src/三民主義/民生/第四講.rs) · [原文](corpus/livelihood-4.txt) |
| 第五講 | [家族、宗族與國族的聯合](src/三民主義/民族/第五講.rs) · [原文](corpus/nationalism-5.txt) | [權與能如何分工](src/三民主義/民權/第五講.rs) · [原文](corpus/democracy-5.txt) | |
| 第六講 | [恢復民族地位以後](src/三民主義/民族/第六講.rs) · [原文](corpus/nationalism-6.txt) | [人民四權與政府五權](src/三民主義/民權/第六講.rs) · [原文](corpus/democracy-6.txt) | |

民生講稿止於第四講。每個檔案按原文鋪陳定義、史例、反駁和主張。讀有數量的主張，可以改變輸入觀察邊界。讀歷史或價值判斷，可以追問孫文採用了哪些前提、他舉的例子能支持哪一步。每節函式上方標有原文段號，篇末的 `各節` 依序列出段首、題旨與函式。[講本版本與附圖](corpus/SOURCES.md)

## 執行書中的論證

專案採用 Rust 1.100.1、Edition 2024，僅使用標準函式庫。下列測試會列出每篇的原文段號與節名，依次執行書中的算例、制度操作及史料核對。

```sh
cargo test --locked --offline --lib 全書逐節 -- --nocapture
```

自序與十六講共 387 個原文段落，編為 136 節。逐節測試核對段首與順序，並統計涵蓋的原文段數。完整測試另會將各節接回整篇底本，檢查算例的邊界條件與命令列行為。[全書目錄](src/三民主義/mod.rs) · [對讀測試](src/三民主義/對讀.rs)

```sh
cargo test --locked --offline
cargo fmt --all -- --check
cargo clippy --locked --offline --all-targets -- -D warnings
shasum -a 256 -c corpus/SHA256SUMS
```

想用選單翻閱原文、替三人共和國投票或自行試算地價，在終端機執行 `cargo run` 即可。[互動選單與指令](docs/命令列.md)

## 授權

| 內容 | 使用條款 |
| --- | --- |
| 原創 Rust 程式碼、測試與文件中的 Rust 範例 | **MIT**。重用程式碼時請保留著作權與授權聲明。[MIT 全文](LICENSE) |
| `corpus/` 的 17 篇講稿轉錄、編校與補註 | **CC BY-SA 4.0**。轉載請保留署名、來源及授權連結，註明所作修改。分享改作時須依相同或相容的授權釋出。孫文原作屬公有領域。[逐篇來源與署名](corpus/SOURCES.md) · [授權全文](LICENSES/CC-BY-SA-4.0.txt) |
| `corpus/figures/` 的三張「平等」圖 | Great Brightstar 重繪，以 **CC0 1.0** 釋出，可複製、修改與再散布，包括商業使用。[逐圖來源](corpus/SOURCES.md#民權第三講附圖) · [CC0 全文](LICENSES/CC0-1.0.txt) |
