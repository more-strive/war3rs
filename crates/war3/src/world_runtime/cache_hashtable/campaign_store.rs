//! E-0319 增补 Q8B-EV5 §③④：三层缓存布局（`CampaignDataReg` / `MissionDataReg` 五型独立
//! 子表，同步补闭未决⑧）、`FUN_6f206b10` 版本门与 `FUN_6f1fbe80`/`FUN_6f1fd040` 新格式读写
//! 镜像（契约 C33 后半＋C34；2026-12-08 Q8B-W4 纯消费写码窗）。
//!
//! 证据锚：
//! - `docs/evidence/e0319.md` 增补（Q8B-EV5，R189，`6869918a`）G3/G4；
//! - `evidence/summaries/e0319q8e-ev5-static.txt`（G3/G4 段，52/52 PASS，sha256
//!   `722f9c9e2e8a06231ad667113b71470cab8021b849a5c9b8aca693ad9861b3e6`）；
//! - 写读原语单源＝[`crate::save::content::prim_va`]（`WireWriter`/`WireReader`）。
//!
//! 机械转录说明：
//! - **`CampaignDataReg`（`0x48`B，`vt 0x6f96fe8c`）**：`+0x1c` 内嵌
//!   `TSHashTable<MissionDataReg, HASHKEY_STRIPACKED>`（`0x28`B），`+0x44` = `mission_count`
//!   （`FUN_6f214ff0` 新建 Mission 时 `inc [esi+0x44]`）。
//! - **`MissionDataReg`（`0xf8`B，`vt 0x6f96fe70`，ctor `FUN_6f201e80` 138B）**：五组同构
//!   `(table @ +off, u32 count @ +off+0x28)`（步长 `0x2c`）——Int/Real/Bool/Unit/String，
//!   RTTI 全闭，**正式补闭 E-0319 未决⑧**；其中 String 子表受 `FUN_6f206b10` 版本门
//!   `FUN_6f2f20e0(store) = [store+0x238] >= 0x1778`（6008）控制。
//! - **`FUN_6f1fbe80`（270B 读）与 `FUN_6f1fd040`（198B 写）镜像**：读侧**先越界门**
//!   `[store+0x14] > [store+0x10]`，**再毒化门** `count > 0xffff0` 写 `[store+0x14]=limit+1`，
//!   循环用 16 位计数 `movzx eax, bx`，名读越界时 `cmova` 置空；写侧先占 4B 零计数→上限
//!   `0xffff0`→逐项写名(`0x100` cap)/`+0x44`/`+0x1c`→`FUN_6f04edf0` 回填计数。
//!
//! 显式未决边界：
//! - `GameCacheUnitReg` 复合字段反序列化深体 `FUN_6f1fcc80`/`FUN_6f206d10` 未入档（EV5
//!   沿留维护「按需后补」）：标量四型（Int/Real/Bool/String）提供完整 wire 编解码，Unit
//!   子表在 `unit_count != 0` 时返回显式 [`CampaignWireError::UnitPayloadUnexpanded`]，不猜测。

use crate::save::content::{prim_va, ContentError, WireReader, WireWriter};

use super::container::{CAMPAIGN_DATA_REG_BASE_SIZE, COUNT_POISON_THRESHOLD};
use super::gamecache::StoredKind;

/// `CampaignDataReg` 载荷偏移布局（`0x48`B，`vt 0x6f96fe8c`）。
pub mod campaign_reg_layout {
    /// 基体字节数。
    pub const SIZE: u32 = super::CAMPAIGN_DATA_REG_BASE_SIZE;
    /// 内嵌 `TSHashTable<MissionDataReg, HASHKEY_STRIPACKED>` 偏移（`0x28`B）。
    pub const MISSION_TABLE: u32 = 0x1c;
    /// `mission_count: u32` 偏移（`FUN_6f214ff0` 递增，写侧 `FUN_6f1fd040` 写出，读侧
    /// `FUN_6f1fbe80`/`FUN_6f206980` 读入）。
    pub const MISSION_COUNT: u32 = 0x44;
}

/// `MissionDataReg` 布局与身份常量（`0xf8`B，ctor `FUN_6f201e80` 138B/26 条）。
pub mod mission_reg_layout {
    /// 结构总大小 `0xf8`B（`0x1c + 5 * 0x2c`）。
    pub const SIZE: u32 = 0xf8;
    /// 虚表 `0x6f96fe70`。
    pub const VT: u32 = 0x6f96_fe70;
    /// COL `0x6fa76144`。
    pub const COL: u32 = 0x6fa7_6144;
    /// RTTI 修饰名。
    pub const RTTI: &str = ".?AUMissionDataReg@@";
    /// 构造体 `FUN_6f201e80`（138B/26 条）。
    pub const FN_CTOR: u32 = 0x6f20_1e80;
    /// 单组 `(TSHashTable 0x28B + u32 count 4B)` 步长。
    pub const SUBTABLE_STRIDE: u32 = 0x2c;
    /// 计数槽相对所属子表偏移。
    pub const COUNT_REL_OFFSET: u32 = 0x28;
}

/// Mission 查找/新建体 `FUN_6f214ff0`（59B/28 条 `ret 8`；`CampaignDataReg+0x44` 唯一递增值源）。
pub const FN_MISSION_FIND_OR_CREATE: u32 = 0x6f21_4ff0;
/// Mission 按名查找体 `FUN_6f223780`。
pub const FN_MISSION_FIND_BY_NAME: u32 = 0x6f22_3780;
/// `MissionDataReg` 反序列化体 `FUN_6f206b10`（157B/50 条）。
pub const FN_MISSION_DATA_DESERIALIZE: u32 = 0x6f20_6b10;
/// store 存档版本号 getter `FUN_6f2f20e0`（7B/2 条：`mov eax,[ecx+0x238]; ret`）。
pub const FN_STORE_GET_VERSION: u32 = prim_va::FN_STORE_GET_VERSION;
/// store 版本号字段偏移 `[store + 0x238]`。
pub const STORE_VERSION_OFFSET: u32 = 0x238;
/// `FUN_6f206b10` String 计数与子表版本门下界（`>= 0x1778` = 6008）。
pub const MISSION_STRING_MIN_VERSION: u32 = 0x1778;

/// 新格式装载体 `FUN_6f1fbe80`（270B/86 条）。
pub const FN_NEW_FORMAT_READ: u32 = 0x6f1f_be80;
/// 新格式写侧镜像 `FUN_6f1fd040`（198B/63 条）。
pub const FN_NEW_FORMAT_WRITE: u32 = 0x6f1f_d040;
/// Mission 表写侧 `FUN_6f1fd540`（`FUN_6f1fd040` 对 `+0x1c` 写出）。
pub const FN_MISSION_TABLE_WRITE: u32 = 0x6f1f_d540;
/// Real 4B 位型读包装 `FUN_6f0527b0`（32B/18 条，调 `FUN_6f04d490` 写 `*edx`）。
pub const FN_REAL_READ_4B: u32 = prim_va::FN_READ_FLOAT;
/// `GameCacheUnitReg` 复合字段反序列化深体 A/B（未入档显式边界）。
pub const FN_UNIT_PAYLOAD_DESERIALIZE_A: u32 = 0x6f1f_cc80;
pub const FN_UNIT_PAYLOAD_DESERIALIZE_B: u32 = 0x6f20_6d10;
/// String 子表读后串 intern 写入原语 `FUN_6f051310`。
pub const FN_STRING_INTERN_STORE: u32 = 0x6f05_1310;
/// Campaign/Mission/标量名缓冲上限（`push 0x100`）。
pub const NEW_FORMAT_NAME_CAP: usize = 0x100;
/// String 子表值缓冲上限（`FUN_6f04dcb0(0x800)`）。
pub const STRING_VALUE_CAP: usize = 0x800;

/// `MissionDataReg` 单张类型子表规格（EV5 G4 五表 RTTI 全闭，补闭 E-0319 未决⑧）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MissionSubtableSpec {
    /// 对应 GameCache 五型。
    pub kind: StoredKind,
    /// 子表在 `MissionDataReg` 内偏移。
    pub table_offset: u32,
    /// 计数槽在 `MissionDataReg` 内偏移（`table_offset + 0x28`）。
    pub count_offset: u32,
    /// 子表构造体 VA（`FUN_6f201e80` 顺序调用）。
    pub ctor_va: u32,
    /// 子表虚表 VA。
    pub vt_va: u32,
    /// 子表 RTTI 修饰名。
    pub rtti: &'static str,
    /// 子表装载函数 VA（`FUN_6f206b10` 顺序调用）。
    pub loader_va: u32,
    /// 子表新建条目函数 VA。
    pub item_new_va: u32,
    /// 版本门下界（仅 String 子表为 `Some(0x1778)`）。
    pub min_store_version: Option<u32>,
}

/// `MissionDataReg` 五张独立类型子表权威表（序＝`FUN_6f201e80` 构造序与 `FUN_6f206b10` 装载序）。
pub const MISSION_SUBTABLES: [MissionSubtableSpec; 5] = [
    MissionSubtableSpec {
        kind: StoredKind::Integer,
        table_offset: 0x1c,
        count_offset: 0x44,
        ctor_va: 0x6f1f_f320,
        vt_va: 0x6f96_fe0c,
        rtti: ".?AV?$TSHashTable@UGameCacheIntegerReg@@VHASHKEY_STRIPACKED@@@@",
        loader_va: 0x6f1f_c080,
        item_new_va: 0x6f22_0d10,
        min_store_version: None,
    },
    MissionSubtableSpec {
        kind: StoredKind::Real,
        table_offset: 0x48,
        count_offset: 0x70,
        ctor_va: 0x6f1f_f3a0,
        vt_va: 0x6f96_fe20,
        rtti: ".?AV?$TSHashTable@UGameCacheRealReg@@VHASHKEY_STRIPACKED@@@@",
        loader_va: 0x6f1f_c170,
        item_new_va: 0x6f22_0df0,
        min_store_version: None,
    },
    MissionSubtableSpec {
        kind: StoredKind::Boolean,
        table_offset: 0x74,
        count_offset: 0x9c,
        ctor_va: 0x6f1f_f2a0,
        vt_va: 0x6f96_fe34,
        rtti: ".?AV?$TSHashTable@UGameCacheBooleanReg@@VHASHKEY_STRIPACKED@@@@",
        loader_va: 0x6f1f_bf90,
        item_new_va: 0x6f22_0c30,
        min_store_version: None,
    },
    MissionSubtableSpec {
        kind: StoredKind::Unit,
        table_offset: 0xa0,
        count_offset: 0xc8,
        ctor_va: 0x6f1f_f4a0,
        vt_va: 0x6f96_fe48,
        rtti: ".?AV?$TSHashTable@UGameCacheUnitReg@@VHASHKEY_STRIPACKED@@@@",
        loader_va: 0x6f1f_c390,
        item_new_va: 0x6f22_0fb0,
        min_store_version: None,
    },
    MissionSubtableSpec {
        kind: StoredKind::Str,
        table_offset: 0xcc,
        count_offset: 0xf4,
        ctor_va: 0x6f1f_f420,
        vt_va: 0x6f96_fe5c,
        rtti: ".?AV?$TSHashTable@UGameCacheStringReg@@VHASHKEY_STRIPACKED@@@@",
        loader_va: 0x6f1f_c260,
        item_new_va: 0x6f22_0ed0,
        min_store_version: Some(MISSION_STRING_MIN_VERSION),
    },
];

/// `FUN_6f206b10` 版本门：`[store + 0x238] >= 0x1778`（6008）才读写第 5 组 String 计数与子表。
#[inline]
pub fn mission_includes_string_table(store_version_238: u32) -> bool {
    store_version_238 >= MISSION_STRING_MIN_VERSION
}

/// `FUN_6f206b10` 按版本号生成的反序列化计划（计数槽序＋子表装载序）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissionDeserializePlan {
    /// 是否激活 String 子表（`store_version >= 0x1778`）。
    pub include_strings: bool,
    /// 按序读入的计数槽偏移（4 或 5 项）。
    pub count_offsets: Vec<u32>,
    /// 按序调用的 `(table_offset, loader_va)`（4 或 5 项）。
    pub subtable_loaders: Vec<(u32, u32)>,
}

/// 生成 `FUN_6f206b10` 反序列化执行计划（先读全部激活计数槽，再按同序装全部激活子表）。
pub fn mission_deserialize_plan(store_version_238: u32) -> MissionDeserializePlan {
    let include_strings = mission_includes_string_table(store_version_238);
    let active = if include_strings {
        &MISSION_SUBTABLES[..]
    } else {
        &MISSION_SUBTABLES[..4]
    };
    MissionDeserializePlan {
        include_strings,
        count_offsets: active.iter().map(|s| s.count_offset).collect(),
        subtable_loaders: active
            .iter()
            .map(|s| (s.table_offset, s.loader_va))
            .collect(),
    }
}

/// `FUN_6f214ff0` Mission find-or-create 对 `CampaignDataReg+0x44` 的递增值源模型。
/// 命中已有 Mission 返回 `false`（不递增）；未命中且 `create_if_missing` 为真则
/// `mission_count += 1` 返回 `true`；否则返回 `false`。
pub fn mission_find_or_create_step(
    existing_hit: bool,
    create_if_missing: bool,
    mission_count_44: &mut u32,
) -> bool {
    if existing_hit || !create_if_missing {
        return false;
    }
    *mission_count_44 = mission_count_44.wrapping_add(1);
    true
}

/// `FUN_6f1fbe80`（270B 新格式装载体）头门决策结果（`0x6f1fbeb5..0x6f1fbef2`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NewFormatReadGate {
    /// 门①越界先于毒化：`[store+0x14] > [store+0x10]`（`ja 0x6f1fbf7c`）直接返回。
    PosOverLimit { pos: u32, limit: u32 },
    /// 门②毒化：`count > 0xffff0` 置 `[store+0x14] = limit + 1` 并返回。
    Poisoned { count: u32, poison_0x14: u32 },
    /// `count == 0`（`test eax, eax; je 0x6f1fbf7b`）空循环返回。
    Empty,
    /// 进入 16 位计数循环（`inc ebx; movzx eax, bx; cmp eax, count; jb`）：
    /// 当 `count > 0xffff` 时 `bx` 回绕 0，仅靠循环内 `[store+0x14] > [store+0x10]` 跳出。
    Loop { count: u32, u16_counter_wraps: bool },
}

/// `FUN_6f1fbe80` 头门顺序逐句转录（**注意先越界后毒化**，见 EV5 G4 0x6f1fbeb5..0x6f1fbef2）。
pub fn new_format_read_header_gate(
    count: u32,
    pos_0x14: u32,
    limit_0x10: u32,
) -> NewFormatReadGate {
    if pos_0x14 > limit_0x10 {
        return NewFormatReadGate::PosOverLimit {
            pos: pos_0x14,
            limit: limit_0x10,
        };
    }
    if count > COUNT_POISON_THRESHOLD {
        return NewFormatReadGate::Poisoned {
            count,
            poison_0x14: limit_0x10.wrapping_add(1),
        };
    }
    if count == 0 {
        return NewFormatReadGate::Empty;
    }
    NewFormatReadGate::Loop {
        count,
        u16_counter_wraps: count > u32::from(u16::MAX),
    }
}

/// `FUN_6f1fbe80` 名读越界置空（`0x6f1fbf13..0x6f1fbf2c`：`cmp pos, limit; cmova ecx, 0;
/// mov byte [buf], cl`）：读完名字后若 `pos > limit`，首字节清零视为空串 `""`。
#[inline]
pub fn new_format_read_name_oob_clamp(name: &str, pos_0x14: u32, limit_0x10: u32) -> &str {
    if pos_0x14 > limit_0x10 {
        ""
    } else {
        name
    }
}

/// `FUN_6f1fd040` 写侧计数上限截断（`0x6f1fd085 cmp ebx, 0xffff0; jae backfill`）。
#[inline]
pub fn new_format_write_count_cap(total_entries: usize) -> u32 {
    total_entries.min(COUNT_POISON_THRESHOLD as usize) as u32
}

/// 新格式 Mission 线层载荷（标量四型全闭合；Unit 条目仅记录计数，载荷深体未展开沿留）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MissionWireEntry {
    pub name: String,
    pub integers: Vec<(String, i32)>,
    /// Real 按 `FUN_6f0527b0` 4B IEEE 位型承载。
    pub reals_bits: Vec<(String, u32)>,
    pub booleans: Vec<(String, u32)>,
    /// Unit 条目数（`>0` 时读侧报 [`CampaignWireError::UnitPayloadUnexpanded`]）。
    pub unit_count: u32,
    /// 仅 `store_version >= 0x1778` 参与编解码。
    pub strings: Vec<(String, String)>,
}

/// 新格式 Campaign 线层载荷（`FUN_6f1fbe80` / `FUN_6f1fd040` 严格镜像）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CampaignWireEntry {
    pub name: String,
    /// `[CampaignDataReg + 0x44]` `mission_count`。
    pub mission_count_44: u32,
    pub missions: Vec<MissionWireEntry>,
}

/// 新格式镜像编解码错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CampaignWireError {
    /// 底层流截断或串未终结。
    Content(ContentError),
    /// 计数超过毒化阈 `0xffff0`。
    PoisonedCount(u32),
    /// 计数处于 `0x10000..=0xffff0` 区间，触发 `FUN_6f1fbe80` 16 位计数回绕门。
    CounterWrapAround(u32),
    /// Unit 子表条目非零：`FUN_6f1fcc80`/`FUN_6f206d10` 深体未入档（不猜载荷）。
    UnitPayloadUnexpanded { count: u32 },
}

impl From<ContentError> for CampaignWireError {
    fn from(e: ContentError) -> Self {
        Self::Content(e)
    }
}

fn write_capped_cstr(w: &mut WireWriter, s: &str, cap: usize) {
    let max_bytes = cap.saturating_sub(1);
    let bytes = s.as_bytes();
    let take = bytes.len().min(max_bytes);
    w.write_cstring(&bytes[..take]);
}

/// 按 `FUN_6f1fd040`＋`FUN_6f206b10` 镜像写序编码 Campaign 列表（标量四型全闭合；
/// `unit_count > 0` 返回 [`CampaignWireError::UnitPayloadUnexpanded`]）。
pub fn encode_new_format_campaigns(
    campaigns: &[CampaignWireEntry],
    store_version_238: u32,
) -> Result<Vec<u8>, CampaignWireError> {
    let mut w = WireWriter::new();
    let include_strings = mission_includes_string_table(store_version_238);
    let camp_count = new_format_write_count_cap(campaigns.len());
    // 占位 4B 计数（FUN_6f04e1d0(0) → 写毕 FUN_6f04edf0 回填，产物字节等值于直写 camp_count）。
    w.write_dword(camp_count);
    for camp in campaigns.iter().take(camp_count as usize) {
        write_capped_cstr(&mut w, &camp.name, NEW_FORMAT_NAME_CAP);
        w.write_dword(camp.mission_count_44);
        let m_count = new_format_write_count_cap(camp.missions.len());
        w.write_dword(m_count);
        for m in camp.missions.iter().take(m_count as usize) {
            if m.unit_count != 0 {
                return Err(CampaignWireError::UnitPayloadUnexpanded {
                    count: m.unit_count,
                });
            }
            write_capped_cstr(&mut w, &m.name, NEW_FORMAT_NAME_CAP);
            // FUN_6f206b10 对称序：先写 4（或 5）个子表计数，再按同序写各子表内容。
            w.write_dword(new_format_write_count_cap(m.integers.len()));
            w.write_dword(new_format_write_count_cap(m.reals_bits.len()));
            w.write_dword(new_format_write_count_cap(m.booleans.len()));
            w.write_dword(0); // unit_count = 0
            if include_strings {
                w.write_dword(new_format_write_count_cap(m.strings.len()));
            }
            // 子表 1: Int (FUN_6f1fc080)
            let n_int = new_format_write_count_cap(m.integers.len());
            w.write_dword(n_int);
            for (k, v) in m.integers.iter().take(n_int as usize) {
                write_capped_cstr(&mut w, k, NEW_FORMAT_NAME_CAP);
                w.write_dword(*v as u32);
            }
            // 子表 2: Real (FUN_6f1fc170 + FUN_6f0527b0)
            let n_real = new_format_write_count_cap(m.reals_bits.len());
            w.write_dword(n_real);
            for (k, bits) in m.reals_bits.iter().take(n_real as usize) {
                write_capped_cstr(&mut w, k, NEW_FORMAT_NAME_CAP);
                w.write_dword(*bits);
            }
            // 子表 3: Bool (FUN_6f1fbf90)
            let n_bool = new_format_write_count_cap(m.booleans.len());
            w.write_dword(n_bool);
            for (k, v) in m.booleans.iter().take(n_bool as usize) {
                write_capped_cstr(&mut w, k, NEW_FORMAT_NAME_CAP);
                w.write_dword(*v);
            }
            // 子表 4: Unit (FUN_6f1fc390，0 项)
            w.write_dword(0);
            // 子表 5: String (FUN_6f1fc260，受 >= 0x1778 版本门控制)
            if include_strings {
                let n_str = new_format_write_count_cap(m.strings.len());
                w.write_dword(n_str);
                for (k, v) in m.strings.iter().take(n_str as usize) {
                    write_capped_cstr(&mut w, k, NEW_FORMAT_NAME_CAP);
                    write_capped_cstr(&mut w, v, STRING_VALUE_CAP);
                }
            }
        }
    }
    Ok(w.into_bytes())
}

fn read_str(r: &mut WireReader<'_>) -> Result<String, CampaignWireError> {
    let bytes = r.read_cstring()?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

fn check_subtable_count(n: u32) -> Result<usize, CampaignWireError> {
    if n > COUNT_POISON_THRESHOLD {
        return Err(CampaignWireError::PoisonedCount(n));
    }
    Ok(n as usize)
}

/// 按 `FUN_6f1fbe80`＋`FUN_6f1fc580`＋`FUN_6f206b10` 读序解码 Campaign 列表。
pub fn decode_new_format_campaigns(
    data: &[u8],
    store_version_238: u32,
) -> Result<Vec<CampaignWireEntry>, CampaignWireError> {
    let mut r = WireReader::new(data);
    let include_strings = mission_includes_string_table(store_version_238);
    let camp_count = r.read_dword()?;
    match new_format_read_header_gate(camp_count, r.position() as u32, data.len() as u32) {
        NewFormatReadGate::PosOverLimit { .. } => {
            return Err(CampaignWireError::Content(ContentError::Truncated {
                need: 4,
                at: r.position(),
            }));
        }
        NewFormatReadGate::Poisoned { count, .. } => {
            return Err(CampaignWireError::PoisonedCount(count));
        }
        NewFormatReadGate::Empty => return Ok(Vec::new()),
        NewFormatReadGate::Loop {
            count,
            u16_counter_wraps: true,
        } => return Err(CampaignWireError::CounterWrapAround(count)),
        NewFormatReadGate::Loop {
            u16_counter_wraps: false,
            ..
        } => {}
    }

    let mut out = Vec::with_capacity(camp_count as usize);
    for _ in 0..camp_count {
        let name = read_str(&mut r)?;
        let mission_count_44 = r.read_dword()?;
        let m_count = check_subtable_count(r.read_dword()?)?;
        let mut missions = Vec::with_capacity(m_count);
        for _ in 0..m_count {
            let m_name = read_str(&mut r)?;
            let _c_int = r.read_dword()?;
            let _c_real = r.read_dword()?;
            let _c_bool = r.read_dword()?;
            let c_unit = r.read_dword()?;
            let _c_str = if include_strings {
                Some(r.read_dword()?)
            } else {
                None
            };

            let n_int = check_subtable_count(r.read_dword()?)?;
            let mut integers = Vec::with_capacity(n_int);
            for _ in 0..n_int {
                let k = read_str(&mut r)?;
                let v = r.read_dword()? as i32;
                integers.push((k, v));
            }
            let n_real = check_subtable_count(r.read_dword()?)?;
            let mut reals_bits = Vec::with_capacity(n_real);
            for _ in 0..n_real {
                let k = read_str(&mut r)?;
                let bits = r.read_dword()?;
                reals_bits.push((k, bits));
            }
            let n_bool = check_subtable_count(r.read_dword()?)?;
            let mut booleans = Vec::with_capacity(n_bool);
            for _ in 0..n_bool {
                let k = read_str(&mut r)?;
                let v = r.read_dword()?;
                booleans.push((k, v));
            }
            let n_unit = check_subtable_count(r.read_dword()?)?;
            if c_unit != 0 || n_unit != 0 {
                return Err(CampaignWireError::UnitPayloadUnexpanded {
                    count: c_unit.max(n_unit as u32),
                });
            }
            let mut strings = Vec::new();
            if include_strings {
                let n_str = check_subtable_count(r.read_dword()?)?;
                strings.reserve(n_str);
                for _ in 0..n_str {
                    let k = read_str(&mut r)?;
                    let v = read_str(&mut r)?;
                    strings.push((k, v));
                }
            }
            missions.push(MissionWireEntry {
                name: m_name,
                integers,
                reals_bits,
                booleans,
                unit_count: 0,
                strings,
            });
        }
        out.push(CampaignWireEntry {
            name,
            mission_count_44,
            missions,
        });
    }
    r.finish()?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn c33_mission_version_gate_plan() {
        assert!(!mission_includes_string_table(0x1777));
        assert!(mission_includes_string_table(0x1778));
        let pre = mission_deserialize_plan(0x1777);
        assert!(!pre.include_strings);
        assert_eq!(pre.count_offsets, vec![0x44, 0x70, 0x9c, 0xc8]);
        assert_eq!(
            pre.subtable_loaders,
            vec![
                (0x1c, 0x6f1f_c080),
                (0x48, 0x6f1f_c170),
                (0x74, 0x6f1f_bf90),
                (0xa0, 0x6f1f_c390),
            ]
        );
        let post = mission_deserialize_plan(0x1778);
        assert!(post.include_strings);
        assert_eq!(post.count_offsets, vec![0x44, 0x70, 0x9c, 0xc8, 0xf4]);
        assert_eq!(post.subtable_loaders.last(), Some(&(0xcc, 0x6f1f_c260)));
    }

    #[test]
    fn c34_read_gate_order_and_wire_mirror_roundtrip() {
        // 先判越界再判毒化（0x6f1fbeb5..0x6f1fbec7）。
        assert_eq!(
            new_format_read_header_gate(0xffff1, 0x101, 0x100),
            NewFormatReadGate::PosOverLimit {
                pos: 0x101,
                limit: 0x100
            }
        );
        assert_eq!(
            new_format_read_header_gate(0xffff1, 0x10, 0x100),
            NewFormatReadGate::Poisoned {
                count: 0xffff1,
                poison_0x14: 0x101
            }
        );
        assert_eq!(
            new_format_read_header_gate(0x10000, 0x10, 0x100),
            NewFormatReadGate::Loop {
                count: 0x10000,
                u16_counter_wraps: true
            }
        );
        assert_eq!(new_format_read_name_oob_clamp("camp", 0x101, 0x100), "");
        assert_eq!(new_format_read_name_oob_clamp("camp", 0x100, 0x100), "camp");

        // 新格式版本 >= 0x1778 含 String 子表往返；< 0x1778 略过 String 子表。
        let sample = vec![CampaignWireEntry {
            name: "OrcX.w3v".to_string(),
            mission_count_44: 1,
            missions: vec![MissionWireEntry {
                name: "Act1".to_string(),
                integers: vec![("Gold".to_string(), 750)],
                reals_bits: vec![("Hp".to_string(), 125.5f32.to_bits())],
                booleans: vec![("Cleared".to_string(), 1)],
                unit_count: 0,
                strings: vec![("Hero".to_string(), "Rexxar".to_string())],
            }],
        }];
        let wire_v6008 = encode_new_format_campaigns(&sample, 0x1778).unwrap();
        assert_eq!(
            decode_new_format_campaigns(&wire_v6008, 0x1778).unwrap(),
            sample
        );

        let wire_v6007 = encode_new_format_campaigns(&sample, 0x1777).unwrap();
        let dec_v6007 = decode_new_format_campaigns(&wire_v6007, 0x1777).unwrap();
        assert!(dec_v6007[0].missions[0].strings.is_empty());
        assert_eq!(
            dec_v6007[0].missions[0].integers,
            sample[0].missions[0].integers
        );

        // Unit 子表未展开显式报错。
        let mut with_unit = sample.clone();
        with_unit[0].missions[0].unit_count = 1;
        assert_eq!(
            encode_new_format_campaigns(&with_unit, 0x1778),
            Err(CampaignWireError::UnitPayloadUnexpanded { count: 1 })
        );
    }
}
