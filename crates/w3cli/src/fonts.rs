//! CJK UI 字体发现与装载（S6-W6b，第二百九十八刀）。
//!
//! 探针定案（mpq list 实证，假设档第三次修正）：中文版字体真身 =
//! **war3.mpq `Fonts\` 目录**（DFHeiMd.ttf 华康黑体 1.6MB 等 6 件），
//! **不是**安装目录（本机安装根目录无任何字体文件——立项时的假设档
//! 被证伪）。提取件按 testdata 惯例放本地 `testdata/fonts/`（gitignore，
//! 与地图/MPQ 同纪律，不入库）。
//!
//! 装载语义：字节原样上交（宿主 [`w3render::app::WatchConfig::font`] 槽
//! 接收），TTF/OTF magic 校验挡错件；缺席 = `None`（窗口回退内置字体，
//! 全 ASCII——211 先例，中文显示为后续刀升级）。
//!
//! 宿主一行接线（`WatchArgs` 透传）挂起：main.rs 现处地形窗在途面
//! （no_cliffs 小刀），落库后跟随——本模块先行独立可测。

use std::path::PathBuf;

/// 中文版 UI 主字体文件名（war3.mpq `Fonts\` 原名——华康黑体 Medium）
pub const FONT_FILE: &str = "DFHeiMd.ttf";

/// 本地提取件路径（testdata 惯例：CARGO_MANIFEST_DIR 相对，props.rs 同款）
pub fn testdata_font_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/fonts")
        .join(FONT_FILE)
}

/// TTF/OTF magic（头 4 字节）：`00 01 00 00` TrueType、`OTTO` OpenType、
/// `true`/`ttcf`（苹果系/集合——原版字体族可能带，如实放行）
pub fn is_ttf(bytes: &[u8]) -> bool {
    bytes.len() >= 4
        && matches!(
            &bytes[..4],
            [0x00, 0x01, 0x00, 0x00] | b"OTTO" | b"true" | b"ttcf"
        )
}

/// 装载 UI 字体：读本地提取件 + magic 校验；缺席/坏件 `None`（窗口
/// 回退内置字体，不挡开窗）
pub fn load_ui_font() -> Option<std::sync::Arc<[u8]>> {
    let bytes = std::fs::read(testdata_font_path()).ok()?;
    is_ttf(&bytes).then_some(bytes.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// magic 四族各验一档 + 截断/空件拒绝
    #[test]
    fn ttf_magic_table() {
        assert!(is_ttf(&[0x00, 0x01, 0x00, 0x00, 0xFF]));
        assert!(is_ttf(b"OTTOxyz"));
        assert!(is_ttf(b"true1234"));
        assert!(is_ttf(b"ttcf"));
        assert!(!is_ttf(&[0x00, 0x01, 0x00])); // 3 字节截断
        assert!(!is_ttf(b"PNG "));
        assert!(!is_ttf(b""));
    }

    /// 真语料锁：本地提取件（1.6MB 华康黑体）可装载、magic 过、
    /// 字节数与 mpq list 报告一致。缺席 = 静默跳过（语料门禁空转惯例）
    #[test]
    fn local_extracted_font_loads() {
        let Some(f) = load_ui_font() else {
            eprintln!("skip: testdata/fonts/{FONT_FILE} 不在场（fetch 后复跑）");
            return;
        };
        assert!(is_ttf(&f), "提取件应为合法 TTF");
        assert_eq!(f.len(), 1_603_592, "war3.mpq Fonts\\DFHeiMd.ttf 原始尺寸");
    }
}
