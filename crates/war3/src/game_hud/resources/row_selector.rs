//! 维护阈值表行选择子输入面（E-0333 增补 Q-C 契约直转录；R355）。
//!
//! 原版链（`FUN_6f029470` 写方·唯一相对引用 `0x6f028034`∈启动体
//! `FUN_6f027fb0`）：源序号探测（`FUN_6f029930` 按档名 `'War3.mpq'`/
//! `'War3X.mpq'` 大小写不敏感写 `[0x6fbb80e0]` 源表）→ profile 串
//! （`FUN_6f0475b0(5)` Storm 序数包装）以 `'.'+".w3g"` 结尾 ⇒ 回放路径
//! `FUN_6f2f2830` 读文件头魔法——魔法 0／`0x57415233` ⇒ 写 0（RoC），
//! 否则写源序号（TFT）；非 `.w3g` ⇒ 直接写源序号。
//!
//! 行语义（Q1②）：选择子 0/2/−1 ⇒ 缺省行 0；1 ⇒ 行 1（War3X 源序号
//! 1＝TFT 行）。语料覆盖序（CAM-SHOREEV R332）：war3(0)/War3X(1)/
//! War3XLocal(3)/War3Patch(8)。
//!
//! 产品承载＝安装档存在性探测（启动期一次）＋回放支纯函数（回放
//! profile 串供给产品侧未接线＝`is_replay=false` 直通支，回放闸接线
//! 沿留照录）；同源模型在档 `crate::replay::gate_dat`（E-0039 版本闸
//! 复算 0/1 形）。

use std::path::Path;

/// 回放文件头 WAR3 魔法（`crate::replay::MAGIC_WAR3` 同值；Q-C 契约
/// 「魔法 0／0x57415233 ⇒ 写 0」）。
pub const REPLAY_MAGIC_WAR3: u32 = crate::replay::MAGIC_WAR3;

/// 行选择子判定（Q-C 直转录）：非回放 ⇒ 源序号直通；回放 ∧ 魔法
/// `None`（头部未读出）／0／WAR3 ⇒ 0（RoC 行）；回放其它魔法 ⇒ 源序号。
pub fn row_selector_for(is_replay: bool, magic: Option<u32>, source_index: i32) -> i32 {
    if !is_replay {
        return source_index;
    }
    match magic {
        None | Some(0) | Some(REPLAY_MAGIC_WAR3) => 0,
        Some(_) => source_index,
    }
}

/// 安装档探测产物（启动期一次）。
#[derive(Clone, Debug)]
pub struct RowSelectorProbe {
    /// 行选择子输入值（War3x.mpq 在 ⇒ 1＝TFT 行；否则 0）。
    pub selector: i32,
    /// 结构化行（`HUD-ROW-SELECTOR …`）。
    pub line: String,
}

/// 安装档存在性探测（Q-C 源序号侧的产品承载）：`install_root` 下按
/// 档名大小写不敏感找 `War3x.mpq`（TFT 源·序号 1）／`war3.mpq`
/// （RoC 源·序号 0）。两档皆无 ⇒ 0＋`noted` 行（缺省行 0 承载）。
pub fn detect_source_index(install_root: &Path) -> RowSelectorProbe {
    let mut has_war3 = false;
    let mut has_war3x = false;
    if let Ok(entries) = std::fs::read_dir(install_root) {
        for entry in entries.flatten() {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if name.eq_ignore_ascii_case("War3x.mpq") {
                has_war3x = true;
            } else if name.eq_ignore_ascii_case("war3.mpq") {
                has_war3 = true;
            }
        }
    }
    let (selector, noted) = if has_war3x {
        (1, "War3x.mpq present => TFT source index 1 (row 1)")
    } else if has_war3 {
        (0, "war3.mpq present => RoC source index 0 (row 0)")
    } else {
        (
            0,
            "neither war3.mpq nor War3x.mpq found => default 0 (row 0)",
        )
    };
    RowSelectorProbe {
        selector,
        line: format!(
            "selector={} war3={} war3x={} ({})",
            selector, has_war3, has_war3x, noted
        ),
    }
}
