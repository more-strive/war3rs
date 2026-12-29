//! war3map.w3i 分段字段流解析族（E-0212 事实A13 深消费 + 未决③ 处置，刀15）。
//!
//! 依赖：游标与错误面见 [`super::fmt`]；版本门上限 [`super::W3I_VERSION_MAX`]（根格式头族）。
use super::fmt::{FmtCursor, MapFmtError};
use super::W3I_VERSION_MAX;

// ===== 刀15：W3I 分段字段流解析族（E-0212 事实A13 深消费 + 未决③ 处置） =====
//
// 证据：FUN_6f708620 全文 14350 字符（raw e0212i 在库）+ 读原语 dcb0/d4c0/d4f0
// （raw e0212d15e）+ 六图走查锚（摘要定谳二）。版本门 ver>25 拒；@4/@8 双 u32
// = v>15 才读的 struct+0/+4（未决③：定位定谳，语义 UNPROVEN）；v∈{18,19} 跳过
// +0x44c/+0x1e48 两 cstr 域（不读）；EOF=引擎软缺省（DotA v25 力段后截断实证）。

/// w3i 分段门缺省（引擎 param_1 运行值=FUN_6f709f70 传 *(ctx+8)，未取；
/// 产品面显式暴露，语料对拍取 3=全段）。
pub const W3I_SEGMENTS_FULL: u32 = 3;

/// w3i 计数段（引擎计数读软缺省 → count=None 不入项；DotA v25 尾段缺席实证）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct W3iCountedList<T> {
    /// u32 计数（None=读时流尾软缺省，引擎计 0）。
    pub count: Option<u32>,
    pub items: Vec<T>,
}

/// w3i 玩家条目（引擎分配 stride 0x84；流上消费 32+len(name)+1）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct W3iPlayer {
    /// d460×3 + d490：+0x00/+0x04/+0x08/+0x0c。
    pub fields_a: [Option<u32>; 4],
    /// cstr max 0x61 @+0x10。
    pub name: Vec<u8>,
    /// d520×2：+0x6c/+0x70。
    pub fields_e: [Option<u32>; 2],
    /// ver>4: d490×2 @+0x74/+0x78。
    pub fields_g: [Option<u32>; 2],
}

/// w3i 力条目（引擎分配 stride 0x6c；流上消费 8+len(name)+1）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct W3iForce {
    /// d490×2 @+0x00/+0x04。
    pub fields: [Option<u32>; 2],
    /// cstr max 0x61 @+0x08。
    pub name: Vec<u8>,
}

/// w3i 升级可用性条目（ver≥12；分配 stride 0xa4）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct W3iUpgradeAvail {
    /// d460 @+0x00。
    pub a: Option<u32>,
    /// cstr max 100 @+0x04。
    pub name: Vec<u8>,
    /// d460 @+0x68（行值数 n1）。
    pub n1: Option<u32>,
    /// n1 × d460 @+0x6c..。
    pub ids: Vec<Option<u32>>,
    /// 第二计数（行数 m）。
    pub m: Option<u32>,
    /// m ×（d490 @+0 + n1 × d490 @+4..；分配 stride 0x2c）。
    pub rows: Vec<W3iAvailRow>,
}

/// w3i 升级可用性行。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct W3iAvailRow {
    pub a: Option<u32>,
    pub vals: Vec<Option<u32>>,
}

/// w3i 科技可用性条目（ver≥24；分配 stride 0x78）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct W3iTechAvail {
    /// d460 @+0x00。
    pub a: Option<u32>,
    /// cstr max 100 @+0x04。
    pub name: Vec<u8>,
    /// d460（组数 n2）。
    pub n2: Option<u32>,
    /// n2 ×（d460 n3 + n3 行，每行 d490×2=8B，流序 +4 先 / +0 后）。
    pub groups: Vec<Vec<[Option<u32>; 2]>>,
}

/// w3i 尾段集（param_1 门：≥1 玩家；≥2 力；≥3 科技/升级/可用性）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct W3iSegmentData {
    /// param_1≥1（无条件计数读，软缺省）。
    pub players: W3iCountedList<W3iPlayer>,
    /// param_1≥2（ver<3 → count=None 空段，引擎 FUN_6f6f09e0 缺省径）。
    pub forces: W3iCountedList<W3iForce>,
    /// param_1≥3 且 ver≥6（ver<6 → count=None）。
    pub teches: W3iCountedList<[Option<u32>; 4]>,
    /// param_1≥3 且 ver≥7（ver<7 → count=None）。
    pub upgrades: W3iCountedList<[Option<u32>; 2]>,
    /// param_1≥3 且 ver≥12（ver<12 → count=None）。
    pub upgrade_avails: W3iCountedList<W3iUpgradeAvail>,
    /// param_1≥3 且 ver≥24（否则 count=None）。
    pub tech_avails: W3iCountedList<W3iTechAvail>,
}

/// w3i 引擎分段字段流解析（FUN_6f708620 全文转录；`segments`=引擎 param_1 门）。
///
/// 域序/版本门详见 `evidence/summaries/e0212d15-w3e-w3i.txt` 定谳二。要点：
/// v>15 前导双 u32（未决③ 定位）；+0x44c/+0x1e48 两 0x104 cstr 为 v∈{18,19}
/// 不读（v<18 读入栈弃——流上消费相同，产品不留存）；EOF 软缺省沿引擎原语。
pub fn parse_w3i_info(buf: &[u8], segments: u32) -> Result<W3iInfo, MapFmtError> {
    let mut c = FmtCursor::new(buf);
    let version = c.u32().ok_or(MapFmtError::W3iTruncated {
        need: 4,
        at: 0,
        len: buf.len(),
    })?;
    if version > W3I_VERSION_MAX {
        return Err(MapFmtError::W3iVersionRejected { got: version });
    }
    // v>15：前导双 u32 -> struct+0/+4（未决③：仅此版本带存在，语义 UNPROVEN）。
    let lead = if version > 15 {
        let a = c.u32();
        let b = c.u32();
        Some((a, b))
    } else {
        None
    };
    let (cstr_08, _) = c.cstr(0x6d);
    let (cstr_a6, _) = c.cstr(0x61);
    let (cstr_107, _) = c.cstr(0x301);
    let cstr_75 = if version > 7 {
        Some(c.cstr(0x31).0)
    } else {
        None
    };
    if version < 4 {
        if version < 9 {
            let _ = c.u32();
            let _ = c.u32();
        }
    } else if version < 9 {
        for _ in 0..6 {
            let _ = c.u32();
        }
    }
    let mut player_slots = [[None, None]; 4];
    for slot in &mut player_slots {
        slot[0] = c.u32();
        slot[1] = c.u32();
    }
    let pre_414 = if version > 13 {
        Some([c.u32(), c.u32(), c.u32(), c.u32()])
    } else {
        None
    };
    let pre_408 = if version != 0 {
        Some([c.u32(), c.u32()])
    } else {
        None
    };
    let mut flags: u32 = 0;
    if version > 1 {
        if version < 9 {
            let _ = c.u32(); // legacy local_15c
        }
        flags = c.u32().unwrap_or(0);
        if version < 15 {
            flags |= 0x800; // 引擎强制（FUN_6f708620：ver<0xf |= 0x800）
        }
    }
    let byte_444 = if version > 7 { c.u8() } else { None };
    let mut u32_448 = None;
    let mut cstr_44c = None;
    let mut cstr_642 = None;
    let mut cstr_550 = None;
    let mut cstr_5b1 = None;
    if version > 9 {
        if version > 0x10 {
            u32_448 = c.u32();
        }
        if version < 0x12 {
            let _ = c.cstr(0x104); // 栈（流上消费，目标弃）
        } else if version > 0x13 {
            cstr_44c = Some(c.cstr(0x104).0); // v∈{18,19} 不读
        }
        cstr_642 = Some(c.cstr(0x1801).0);
        if version > 10 {
            cstr_550 = Some(c.cstr(0x61).0);
            cstr_5b1 = Some(c.cstr(0x91).0);
        }
    }
    let mut u32_1e44 = None;
    let mut cstr_1e48 = None;
    let mut cstr_203e = None;
    let mut cstr_1f4c = None;
    let mut cstr_1fad = None;
    if version > 12 {
        if version > 0x10 {
            u32_1e44 = c.u32();
        }
        if version < 0x12 {
            let _ = c.cstr(0x104);
        } else if version > 0x13 {
            cstr_1e48 = Some(c.cstr(0x104).0);
        }
        cstr_203e = Some(c.cstr(0x1801).0);
        cstr_1f4c = Some(c.cstr(0x61).0);
        cstr_1fad = Some(c.cstr(0x91).0);
    }
    let seg3840 = if version > 0x12 {
        Some([c.u32(), c.u32(), c.u32(), c.u32(), c.u32()])
    } else {
        None
    };
    let u32_3854 = if version > 0x14 { c.u32() } else { None };
    let cstr_3858 = if version > 0x15 {
        Some(c.cstr(0x20).0)
    } else {
        None
    };
    let byte_3878 = if version > 0x16 { c.u8() } else { None };
    let u32_3879 = if version > 0x18 { c.u32() } else { None };

    // 尾段（param_1 门）。
    let players = if segments >= 1 {
        let count = c.u32();
        let mut items = Vec::new();
        if let Some(n) = count {
            for _ in 0..n {
                items.push(W3iPlayer {
                    fields_a: [c.u32(), c.u32(), c.u32(), c.u32()],
                    name: c.cstr(0x61).0,
                    fields_e: [c.u32(), c.u32()],
                    fields_g: if version > 4 {
                        [c.u32(), c.u32()]
                    } else {
                        [None, None]
                    },
                });
            }
        }
        W3iCountedList { count, items }
    } else {
        W3iCountedList {
            count: None,
            items: Vec::new(),
        }
    };
    let mut forces = W3iCountedList {
        count: None,
        items: Vec::new(),
    };
    let mut teches = W3iCountedList {
        count: None,
        items: Vec::new(),
    };
    let mut upgrades = W3iCountedList {
        count: None,
        items: Vec::new(),
    };
    let mut upgrade_avails = W3iCountedList {
        count: None,
        items: Vec::new(),
    };
    let mut tech_avails = W3iCountedList {
        count: None,
        items: Vec::new(),
    };
    if segments >= 2 {
        if version < 3 {
            // 引擎 FUN_6f6f09e0() 缺省径：不读。
        } else {
            let count = c.u32();
            if let Some(n) = count {
                for _ in 0..n {
                    forces.items.push(W3iForce {
                        fields: [c.u32(), c.u32()],
                        name: c.cstr(0x61).0,
                    });
                }
            }
            forces.count = count;
        }
        if segments >= 3 {
            if version >= 6 {
                let count = c.u32();
                if let Some(n) = count {
                    for _ in 0..n {
                        teches.items.push([c.u32(), c.u32(), c.u32(), c.u32()]);
                    }
                }
                teches.count = count;
            }
            if version >= 7 {
                let count = c.u32();
                if let Some(n) = count {
                    for _ in 0..n {
                        upgrades.items.push([c.u32(), c.u32()]);
                    }
                }
                upgrades.count = count;
            }
            if version >= 12 {
                let count = c.u32();
                if let Some(n) = count {
                    for _ in 0..n {
                        let a = c.u32();
                        let name = c.cstr(100).0;
                        let n1 = c.u32();
                        let mut ids = Vec::new();
                        if let Some(k) = n1 {
                            for _ in 0..k {
                                ids.push(c.u32());
                            }
                        }
                        let m = c.u32();
                        let mut rows = Vec::new();
                        if let Some(rows_n) = m {
                            for _ in 0..rows_n {
                                let ra = c.u32();
                                let mut vals = Vec::new();
                                if let Some(k) = n1 {
                                    for _ in 0..k {
                                        vals.push(c.u32());
                                    }
                                }
                                rows.push(W3iAvailRow { a: ra, vals });
                            }
                        }
                        upgrade_avails.items.push(W3iUpgradeAvail {
                            a,
                            name,
                            n1,
                            ids,
                            m,
                            rows,
                        });
                    }
                }
                upgrade_avails.count = count;
            }
            if version >= 24 {
                let count = c.u32();
                if let Some(n) = count {
                    for _ in 0..n {
                        let a = c.u32();
                        let name = c.cstr(100).0;
                        let n2 = c.u32();
                        let mut groups = Vec::new();
                        if let Some(g) = n2 {
                            for _ in 0..g {
                                let n3 = c.u32();
                                let mut row = Vec::new();
                                if let Some(k) = n3 {
                                    for _ in 0..k {
                                        // 每行 d490×2（8B）：+4 先读、+0 后读（引擎写序）。
                                        let v4 = c.u32();
                                        let v0 = c.u32();
                                        row.push([v4, v0]);
                                    }
                                }
                                groups.push(row);
                            }
                        }
                        tech_avails.items.push(W3iTechAvail {
                            a,
                            name,
                            n2,
                            groups,
                        });
                    }
                }
                tech_avails.count = count;
            }
        }
    }
    Ok(W3iInfo {
        version,
        lead,
        cstr_08,
        cstr_a6,
        cstr_107,
        cstr_75,
        player_slots,
        pre_414,
        pre_408,
        flags,
        byte_444,
        u32_448,
        cstr_44c,
        cstr_642,
        cstr_550,
        cstr_5b1,
        u32_1e44,
        cstr_1e48,
        cstr_203e,
        cstr_1f4c,
        cstr_1fad,
        seg3840,
        u32_3854,
        cstr_3858,
        byte_3878,
        u32_3879,
        segments: W3iSegmentData {
            players,
            forces,
            teches,
            upgrades,
            upgrade_avails,
            tech_avails,
        },
        consumed: c.position(),
    })
}

/// w3i 引擎分段流解析产物（见 [`parse_w3i_info`]）。字段名=引擎目标偏移中性名
/// （+0x44c v≥20 语料语义锚：DotA 实读 `LoadingScreen.mdx`，语义命名仍不采）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct W3iInfo {
    /// @0 版本（门 ≤25）。
    pub version: u32,
    /// v>15 前导双 u32（struct+0/+4；未决③：None=v≤15 不存在该域）。
    pub lead: Option<(Option<u32>, Option<u32>)>,
    /// cstr max 0x6d @+0x08。
    pub cstr_08: Vec<u8>,
    /// cstr max 0x61 @+0xa6。
    pub cstr_a6: Vec<u8>,
    /// cstr max 0x301 @+0x107。
    pub cstr_107: Vec<u8>,
    /// cstr max 0x31 @+0x75（v>7）。
    pub cstr_75: Option<Vec<u8>>,
    /// 4×(u32,u32) @+0x420..+0x440。
    pub player_slots: [[Option<u32>; 2]; 4],
    /// v>13: 4×d4c0 @+0x414/+0x41c/+0x410/+0x418。
    pub pre_414: Option<[Option<u32>; 4]>,
    /// v≠0: 2×d4c0 @+0x408/+0x40c。
    pub pre_408: Option<[Option<u32>; 2]>,
    /// v>1: u32 flags @+0x440（v<15 强制 |0x800；读缺省计 0）。
    pub flags: u32,
    /// v>7: 1B @+0x444。
    pub byte_444: Option<u8>,
    /// v>17: u32 @+0x448。
    pub u32_448: Option<u32>,
    /// v≥20: cstr max 0x104 @+0x44c（v<18 读入栈弃；v∈{18,19} 不读 → None）。
    pub cstr_44c: Option<Vec<u8>>,
    /// v>9: cstr max 0x1801 @+0x642。
    pub cstr_642: Option<Vec<u8>>,
    /// v>10: cstr max 0x61 @+0x550。
    pub cstr_550: Option<Vec<u8>>,
    /// v>10: cstr max 0x91 @+0x5b1。
    pub cstr_5b1: Option<Vec<u8>>,
    /// v>17: u32 @+0x1e44。
    pub u32_1e44: Option<u32>,
    /// v≥20: cstr max 0x104 @+0x1e48（v∈{18,19} 不读 → None）。
    pub cstr_1e48: Option<Vec<u8>>,
    /// v>12: cstr max 0x1801 @+0x203e。
    pub cstr_203e: Option<Vec<u8>>,
    /// v>12: cstr max 0x61 @+0x1f4c。
    pub cstr_1f4c: Option<Vec<u8>>,
    /// v>12: cstr max 0x91 @+0x1fad。
    pub cstr_1fad: Option<Vec<u8>>,
    /// v>18: 5×4B @+0x3840..+0x3850。
    pub seg3840: Option<[Option<u32>; 5]>,
    /// v>20: u32 @+0x3854。
    pub u32_3854: Option<u32>,
    /// v>21: cstr max 0x20 @+0x3858。
    pub cstr_3858: Option<Vec<u8>>,
    /// v>22: 1B @+0x3878。
    pub byte_3878: Option<u8>,
    /// v>24: u32 @+0x3879（d4f0=4B）。
    pub u32_3879: Option<u32>,
    /// 尾段集（param_1 门）。
    pub segments: W3iSegmentData,
    /// 消费字节数（五图良构==文件长；DotA=638 残 1B，见摘要锚）。
    pub consumed: usize,
}

impl W3iInfo {
    /// E-0165, CLoading+0x1e4: preset index or a map-supplied loading model.
    pub fn has_custom_loading_screen(&self) -> bool {
        self.u32_448.is_some_and(|index| (index as i32) >= 0)
            || self.cstr_44c.as_ref().is_some_and(|path| !path.is_empty())
    }

    /// 未消费字节数（引擎软缺省段缺席残留；良构五图=0）。
    pub fn unconsumed(&self, len: usize) -> usize {
        len.saturating_sub(self.consumed)
    }
}
