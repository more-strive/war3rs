//! 地图显示名提取（E-0316 增补 S9ROWS-EV 闭未决2 半边：`FUN_6f76dfc0` 体逐句，
//! 2026-12-07 S9ROWS-W 消费；纯核零取证——向量＝`evidence/summaries/s9rows-ev-static.txt`
//! Q4 段，摘要 sha256 `2d6e89df…8499`）。
//!
//! 原版控制流（`FUN_6f76dfc0(out[edx], 路径[ecx])`）：
//! 1. 空名 → 返 0（站 `0x6f76dfda` 前置门）；
//! 2. 显示名缓存 `0x6fbee080` 查 `FUN_6f76a610`（0x6f76dfda）→ 命中直取；
//! 3. 未命中 `FUN_6f769a90` 建记录（0x6f76dfed）＋ `FUN_6f6f0e90(record+0x18, 路径)`
//!    装载（0x6f76dff9）→ **装载失败 `FUN_6f76cb10` 移除**（0x6f76e008）＋虚析构＋返 0
//!    ——失败不入缓存（记录已移除，逐次重装）；
//! 4. 门 `[record+0x8c]&0x4000` → `FUN_6f705370` 二次门（0x6f76e020/2c，门败返 0
//!    ——记录**留在缓存**，逐次重门）；
//! 5. 成功 `rep movsd ecx=0x1f`（0x7c 字节）`record+0x18`→out（0x6f76e039..43）返 1。
//!
//! **沿留（显式输入承载，不猜）**：
//! - 装载内环 `FUN_6f6f0e90`（0x6f6f Storm wrapper 域）未逐句——`load` 闭包＝调用方
//!   装载承载（产品＝`MapArchive::read("war3map.w3i")`＋`parse_w3i_info` cstr_08 名域），
//!   返回 `(名原始字节, 记录门旗 [record+0x8c])`；产品装载体门旗传 0（旗产自沿留装载
//!   面，未钉），门支由测试合成闭包覆盖；
//! - 二次门 `FUN_6f705370` 体未取证——`second_gate` 闭包＝显式输入（产品装载体旗 0
//!   ⇒ 门支不可达）；
//! - `FUN_6f76dba0`＝E9 尾跳别名→本函数（勘误候选在档）；战役专用装载体 `0x6f76dbb0`
//!   沿留——本模块只承载地图显示名面。
//!
//! 名字节承载：记录名域为定长 0x7c 结构（拷出按 0x7c 上限截取），内容按 C 串语义
//! 取首 NUL 前字节、lossy UTF-8（原版 out 为 NUL 填充缓冲，消费方按 C 串读）。

use std::collections::HashMap;

/// `rep movsd ecx=0x1f` 拷贝上限（0x7c 字节；站 0x6f76e039..43）。
pub const DISPLAY_NAME_MAX_BYTES: usize = 0x7c;

/// 记录门旗位（`[record+0x8c]` bit0x4000 → `FUN_6f705370` 二次门；站 0x6f76e020）。
pub const RECORD_FLAG_SECOND_GATE: u32 = 0x4000;

/// 显示名缓存记录（`0x6fbee080` 记录承载：名域 +0x18、门旗域 +0x8c）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DisplayNameRecord {
    /// `record+0x18` 名域原始字节（≤[`DISPLAY_NAME_MAX_BYTES`]，NUL 填充承载原样保留）。
    pub name_bytes: Vec<u8>,
    /// `record+0x8c` 门旗（产自沿留装载面——显式输入）。
    pub flags: u32,
}

impl DisplayNameRecord {
    /// C 串语义显示名（首 NUL 前、lossy UTF-8）。
    pub fn display_str(&self) -> String {
        let end = self
            .name_bytes
            .iter()
            .position(|&b| b == 0)
            .unwrap_or(self.name_bytes.len());
        String::from_utf8_lossy(&self.name_bytes[..end]).into_owned()
    }
}

/// 显示名路径缓存（`0x6fbee080` 承载；键＝路径原文）。
#[derive(Debug, Default)]
pub struct DisplayNameCache {
    entries: HashMap<String, DisplayNameRecord>,
}

impl DisplayNameCache {
    pub fn new() -> Self {
        Self::default()
    }

    /// 缓存记录数（测试/走查读面）。
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// 缓存记录读面（走查/测试：记录名域与门旗域的字节级核对）。
    pub fn record(&self, path: &str) -> Option<&DisplayNameRecord> {
        self.entries.get(path)
    }

    /// `FUN_6f76dfc0` 半边提取：命中直取／未命中装载（失败移除不缓存）／门旗二次门
    /// （门败返 0 记录留）/成功 0x7c 上限入缓存并返 C 串名。
    pub fn extract<L, G>(&mut self, path: &str, load: L, second_gate: G) -> Option<String>
    where
        L: FnOnce(&str) -> Option<(Vec<u8>, u32)>,
        G: Fn(&DisplayNameRecord) -> bool,
    {
        // 1. 空名 → 返 0。
        if path.is_empty() {
            return None;
        }
        // 2. 缓存查（命中直取）。
        let record = match self.entries.get(path) {
            Some(r) => r.clone(),
            None => {
                // 3. 未命中：装载失败 → 移除语义＝不入缓存，返 0。
                let (name_bytes, flags) = load(path)?;
                let mut name_bytes = name_bytes;
                name_bytes.truncate(DISPLAY_NAME_MAX_BYTES);
                let record = DisplayNameRecord { name_bytes, flags };
                self.entries.insert(path.to_string(), record.clone());
                record
            }
        };
        // 4. 门旗 0x4000 → 二次门（门败返 0，记录留缓存）。
        if record.flags & RECORD_FLAG_SECOND_GATE != 0 && !second_gate(&record) {
            return None;
        }
        // 5. 成功：0x7c 字节拷贝返 1。
        Some(record.display_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rec(name: &[u8], flags: u32) -> Option<(Vec<u8>, u32)> {
        Some((name.to_vec(), flags))
    }

    #[test]
    fn empty_path_returns_none() {
        let mut c = DisplayNameCache::new();
        assert!(c.extract("", |_| rec(b"x", 0), |_| true).is_none());
        assert!(c.is_empty());
    }

    #[test]
    fn miss_loads_and_caches_hit_direct() {
        let mut c = DisplayNameCache::new();
        let mut loads = 0usize;
        let name = c
            .extract(
                "Maps\\a.w3x",
                |p| {
                    loads += 1;
                    assert_eq!(p, "Maps\\a.w3x");
                    rec(b"Lost Temple\0\0", 0)
                },
                |_| true,
            )
            .expect("装载成功返名");
        assert_eq!(name, "Lost Temple");
        assert_eq!(loads, 1);
        assert_eq!(c.len(), 1);
        // 命中直取：装载闭包不再被调（FnOnce 闭包二次传＝不可复用，改传 None 装载器验证命中不装载）。
        let again = c
            .extract("Maps\\a.w3x", |_| None, |_| true)
            .expect("命中直取不装载");
        assert_eq!(again, "Lost Temple");
    }

    #[test]
    fn load_failure_not_cached_retry_reloads() {
        let mut c = DisplayNameCache::new();
        assert!(c.extract("Maps\\bad.w3x", |_| None, |_| true).is_none());
        assert!(c.is_empty(), "装载失败不入缓存（移除语义）");
        // 逐次重装：再次调用重新装载（成功后入缓存）。
        let name = c
            .extract("Maps\\bad.w3x", |_| rec(b"ok\0", 0), |_| true)
            .expect("重装成功");
        assert_eq!(name, "ok");
        assert_eq!(c.len(), 1);
    }

    #[test]
    fn second_gate_fail_returns_none_record_stays() {
        let mut c = DisplayNameCache::new();
        let name = c.extract(
            "Maps\\g.w3x",
            |_| rec(b"Gates\0", RECORD_FLAG_SECOND_GATE),
            |r| r.name_bytes.starts_with(b"Gates"),
        );
        assert!(name.is_some(), "门过＝返名");
        // 同记录换闭门：门败返 None 但记录留缓存（不重装载——FnOnce None 装载器命中即可证）。
        assert!(c.extract("Maps\\g.w3x", |_| None, |_| false).is_none());
        assert_eq!(c.len(), 1, "门败记录留在缓存");
    }

    #[test]
    fn copy_cap_is_0x7c_bytes() {
        let long = vec![b'a'; 0xa0];
        let mut c = DisplayNameCache::new();
        let name = c
            .extract("Maps\\long.w3x", |_| rec(&long, 0), |_| true)
            .expect("长名截取");
        assert_eq!(name.len(), DISPLAY_NAME_MAX_BYTES);
        assert_eq!(
            c.record("Maps\\long.w3x")
                .expect("记录在缓存")
                .name_bytes
                .len(),
            0x7c
        );
    }

    #[test]
    fn nul_terminated_display_str() {
        let r = DisplayNameRecord {
            name_bytes: vec![b'a', b'b', 0, b'c'],
            flags: 0,
        };
        assert_eq!(r.display_str(), "ab");
    }
}
