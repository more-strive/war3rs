//! 名字查找域：哈希桶线性探测（大小写不敏感、`/`≡`\\`）、locale 中性优先
//! 语义、全表取证迭代（名字字典反查）。

use super::{Archive, HashEntryInfo, HASH_ENTRY_DELETED, HASH_ENTRY_FREE};
use crate::crypt;

impl Archive {
    /// 按桶下标迭代全部哈希表条目（含 FREE/DELETED 哨兵，用 [`HashEntryInfo::is_valid`] 判别）。
    /// 研究线用：名字字典反查（对候选名算 name1/name2 与全表比对）
    pub fn hash_entries(&self) -> impl Iterator<Item = (usize, HashEntryInfo)> + '_ {
        self.hash_table.iter().enumerate().map(|(i, e)| {
            (
                i,
                HashEntryInfo {
                    name1: e.name1,
                    name2: e.name2,
                    locale: e.locale,
                    platform: e.platform,
                    block_index: e.block_index,
                },
            )
        })
    }

    /// 按文件名查块索引（线性探测匹配，大小写不敏感，`/` 与 `\` 等价）。
    ///
    /// 同名多 locale 条目：优先中性（locale 0），否则取首个有效同名条目——
    /// 保护图常给 war3map.j 挂非零 locale 甩开"只认中性条目"的工具，
    /// StormLib 的打开语义就是"中性优先，退而求其次"
    pub fn find(&self, name: &str) -> Option<usize> {
        let mask = self.hash_table.len() - 1;
        let mut idx = (crypt::hash_string(name, crypt::hash_type::TABLE_OFFSET) as usize) & mask;
        let name1 = crypt::hash_string(name, crypt::hash_type::NAME_A);
        let name2 = crypt::hash_string(name, crypt::hash_type::NAME_B);
        let mut fallback: Option<usize> = None;
        for _ in 0..self.hash_table.len() {
            let e = &self.hash_table[idx];
            if e.name1 == name1 && e.name2 == name2 && e.block_index < HASH_ENTRY_DELETED {
                if e.locale == 0 {
                    return Some(e.block_index as usize);
                }
                fallback = fallback.or(Some(e.block_index as usize));
            }
            if e.block_index == HASH_ENTRY_FREE {
                break;
            }
            idx = (idx + 1) & mask;
        }
        fallback
    }
}
