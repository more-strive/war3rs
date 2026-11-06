//! 物品商店 dummy↔物品映射（轨道⑩ S3，2026-11-06 定案）。
//!
//! DotA 6.83d 的物品货架是 **h0XX dummy 单位**（222 刀定案：六店
//! `Sellunits` 静态货架），玩家点买走的是「单位」，真物品由脚本
//! `SELL` 处理器现场换给（消费点 `UnitAddItemById(SFI, FQ0[F4O])`）。
//! 映射表本体在 `InitTrig_Recipe_Definitions` 系函数的**字面量平行
//! 数组**里：条目 `set FP0[GO0]=<h0XX>`（dummy）紧邻
//! `set FQ0[GO0]=<I0XX>`（真物品），121 对（h011→I00A = Boots of
//! Speed：G00 图标 BTNBootsOfSpeed / FU0 价 450 与游戏常识双互证）。
//!
//! 解析走**行级扫描**而非 JASS AST：该表是地图打包器机器生成的刚性
//! 七行块（FT0/FR0/FP0/FQ0/G00/GI0/FU0 逐行 set），字符串模式比 AST
//! 遍历更贴它的生成纹路；四码域校验（h0/I0 前缀）拒伪命中。

use std::collections::BTreeMap;

/// 解析脚本文本 → `dummy 四码 → 真物品四码`。
///
/// 只认「`set FP0[GO0]=<十进制>` 下一行就是 `set FQ0[GO0]=<十进制>`」
/// 且两侧四码分别落 h0XX / I0XX 域的相邻对——recipe 表里 FP0=0 的
/// 组件位与其他数组用途天然排除。GO0 计数器语义（条目游标）不影响
/// 相邻性判定，不做下标追踪
pub fn parse_shop_item_map(text: &str) -> BTreeMap<[u8; 4], [u8; 4]> {
    let mut out = BTreeMap::new();
    let mut lines = text.lines().map(str::trim);
    while let Some(l) = lines.next() {
        let Some(dummy) = set_int(l, b"FP0") else {
            continue;
        };
        let Some(next) = lines.next() else {
            break;
        };
        let Some(item) = set_int(next, b"FQ0") else {
            continue;
        };
        if is_unit_code(dummy) && is_item_code(item) {
            out.insert(dummy.to_be_bytes(), item.to_be_bytes());
        }
    }
    out
}

/// `set <arr>[...]=<十进制>` 的值；数组名/下标形状不敏感（GO0 游标写入
/// 的机器纹路），只认 `set <arr>` 前缀
fn set_int(line: &str, arr: &[u8]) -> Option<u32> {
    let rest = line.strip_prefix("set ")?;
    if !rest.starts_with(std::str::from_utf8(arr).expect("数组名 ASCII")) {
        return None;
    }
    let v = rest.split('=').nth(1)?;
    v.parse::<u32>().ok()
}

/// h0XX 域（dummy 单位）：`h` `0` 前缀 + 高位在 ASCII 可打印区
fn is_unit_code(v: u32) -> bool {
    let b = v.to_be_bytes();
    b[0] == b'h' && b[1] == b'0' && b[2].is_ascii_alphanumeric() && b[3].is_ascii_alphanumeric()
}

/// I0XX 域（自定义物品）：`I` `0` 前缀
fn is_item_code(v: u32) -> bool {
    let b = v.to_be_bytes();
    b[0] == b'I' && b[1] == b'0' && b[2].is_ascii_alphanumeric() && b[3].is_ascii_alphanumeric()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rc(s: &str) -> [u8; 4] {
        let b = s.as_bytes();
        [b[0], b[1], b[2], b[3]]
    }

    fn dec(s: &str) -> u32 {
        u32::from_be_bytes(rc(s))
    }

    /// 刚性七行块的机器纹路（真实条目节选形态）：FT0/FR0 在前，FP0 与
    /// FQ0 相邻，G00/GI0/FU0 在后——解析只锚相邻对，前后行天然不干扰
    #[test]
    fn parses_rigid_block_pattern() {
        let text = "\
set GO0=GO0+1\n\
set FT0[GO0]=1227895377\n\
set FR0[GO0]=1227895375\n\
set FP0[GO0]=1747988785\n\
set FQ0[GO0]=1227894849\n\
set G00[GO0]=\"ReplaceableTextures\\\\CommandButtons\\\\BTNBootsOfSpeed.blp\"\n\
set GI0[GO0]=0\n\
set FU0[GO0]=450\n\
set G40=GO0\n";
        let m = parse_shop_item_map(text);
        assert_eq!(m.get(&rc("h011")), Some(&rc("I00A")), "Boots of Speed 锚");
        assert_eq!(m.len(), 1);
    }

    /// 拒伪三面：FP0=0 组件位、FQ0 非 I0 域、FP0 与 FQ0 不相邻
    #[test]
    fn rejects_non_adjacent_and_out_of_domain() {
        let text = "\
set FP0[GO0]=0\n\
set FQ0[GO0]=1227894849\n\
set FP0[GO0]=1747988785\n\
set FT0[GO0]=1227895377\n\
set FQ0[GO0]=1227894849\n";
        let m = parse_shop_item_map(text);
        // 第一对：FP0=0 非单位域拒；第二对：中间插了 FT0（不相邻）拒
        assert!(m.is_empty(), "应零命中：{m:?}");
    }

    /// 十进制↔四码换算自证（防 swap_bytes 之类手滑）
    #[test]
    fn decimal_domain_roundtrip() {
        assert_eq!(dec("h011"), 1747988785);
        assert_eq!(dec("I00A"), 1227894849);
        assert!(is_unit_code(dec("h011")));
        assert!(is_item_code(dec("I00A")));
        assert!(!is_item_code(dec("h011")));
    }
}
