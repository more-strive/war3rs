//! `init 块` 真实 SLK 链：`UnitData.slk`/`UnitUI.slk`/`UnitBalance.slk` → 类型表 → `UnitBirthStandPending`
//! / `SideInitSources`（E-0336 增补 UANIM-EV6 面⑤ C-EV6-5；UANIM-W7 纯消费写码，2026-12-08）。
//!
//! 证据契约（`docs/evidence/e0336.md`「增补（UANIM-EV6）」§(五)；摘要
//! `evidence/summaries/e0336e-uanim-ev6-static.txt` 面⑤ F5-1..F5-3 与
//! `evidence/summaries/e0336e-uanim-ev6-emu.txt` E4-1）：
//! - **推翻 R141（UANIM-EV4 §(六)）「`[block+0x184/0x188]` 帧栈残留拷贝」定谳**：EV4 仅扫 `mov` 遗漏
//!   `FUN_6f65aea0` 体内两条 x87 写站 `0x6f65b0ad fstp [ebx+0x184]`（`d99b84010000`）与
//!   `0x6f65b0bc fstp [ebx+0x188]`（`d99b88010000`）；彻底退役 R124/R141「缺省零登记」与「帧栈残留」近似。
//! - **五列完整字节链**（`FUN_6f66b8b8..0x6f66b906` → `FUN_6f693130` → `FUN_6f64e810` 写入 `[0x6fbec48c]`
//!   哈希表 → 五 getter 经 `FUN_6f17a710` 查表读出 → `FUN_6f65aea0`/`FUN_6f66c930` 写回 `CUnit`）：
//!   1. `units\UnitData` `"movetp"`（`0x6fa4dfe0`）→ `FUN_6f667c10`（复用 `motion_pathfind::movetp_mapping`）
//!      → `[rec+0x1a8]`（`FUN_6f65b3c0`）→ `[blk+0x6c]`@`0x6f65b00b` → `[unit+0x1fc]`；
//!   2. `units\unitUI` `"scaleBull"`（`0x6fa4e220`）→ `[rec+0x1a4]`（`FUN_6f679fd0`）→ `[unit+0x280]` bit4@`0x6f66ca02`；
//!   3. `units\unitUI` `"walk"`（`0x6fa4e254`）→ `[rec+0x21c]`@`0x6f64f18e`（`FUN_6f680d40`）→ `[blk+0x184]`@`0x6f65b0ad` → `[unit+0x2f8]`；
//!   4. `units\unitUI` `"run"`（`0x6fa4e25c`）→ `[rec+0x220]`@`0x6f64f1a0`（`FUN_6f6786e0`）→ `[blk+0x188]`@`0x6f65b0bc` → `[unit+0x2fc]`；
//!   5. `units\UnitBalance` `"spd"`（`0x6fa4e118`）→ `[rec+0x1d4]`（`FUN_6f64d5f0`）→ `[blk+0x68]`@`0x6f65af68`
//!      → K5 门（`FUN_6f66c930@0x6f66d597` 判 `≠ 0.0f` 才武装 kind1/4/8/7 切换回调）。
//! - **未命中语义（F5-3 / E4-1）**：仅 `unit_id` 未命中类型表时四枚 getter 退 `0`/`0.0f`（`xor eax,eax`/`fldz`），
//!   `spd` getter 退 `[0x6fbb81d4] = 0.0f`。
//!
//! 边界（如实，未证处不外推）：地图 `war3map.w3u` 对五列的单图覆写暂留给上层对象库合并输入（本表支持标准
//! `UnitObjDb` 装载与显式条目录入）；四字节键采用 JASS fourCC 大端整数口径（如 `b"hfoo"` → `0x68666f6f`），
//! 哈希复用单源 `crate::world_runtime::attack_tail_slots::hash_4cc`（`FUN_6f17a710`）。

use std::collections::{BTreeMap, BTreeSet};

use crate::objdb::{StdBand, UnitObjDb};
use crate::world_runtime::attack_tail_slots::hash_4cc;
use crate::world_runtime::motion_pathfind::movetp_mapping;
use crate::world_runtime::unit_attrs::{UnitBirthInit, UnitBirthStandPending};

use super::switch::{ordered_equal, SideInitSources};

/// SLK 注册表串 VA：`units\UnitData`。
pub const SLK_TABLE_UNIT_DATA_VA: u32 = 0x6fa4_afd0;
/// SLK 注册表串 VA：`units\unitUI`。
pub const SLK_TABLE_UNIT_UI_VA: u32 = 0x6f98_090c;
/// SLK 注册表串 VA：`units\UnitAbilities`。
pub const SLK_TABLE_UNIT_ABILITIES_VA: u32 = 0x6fa4_afbc;
/// SLK 注册表串 VA：`units\UnitWeapons`。
pub const SLK_TABLE_UNIT_WEAPONS_VA: u32 = 0x6fa4_afa8;
/// SLK 注册表串 VA：`units\UnitBalance`。
pub const SLK_TABLE_UNIT_BALANCE_VA: u32 = 0x6fa4_af94;

/// 类型表哈希装载体 `FUN_6f64e810`（写 `[0x6fbec48c]`/`[0x6fbec494]`）。
pub const FN_LOAD_UNIT_TYPE_TABLE: u32 = 0x6f64_e810;
/// `init 块` 填充体 `FUN_6f65aea0`（写 `[blk+0x68/0x6c/0x184/0x188]`）。
pub const FN_BUILD_INIT_BLOCK: u32 = 0x6f65_aea0;
/// `movetp` getter `FUN_6f65b3c0`（读 `[rec+0x1a8]`；miss 返 `0`）。
pub const FN_GET_MOVETP: u32 = 0x6f65_b3c0;
/// `scaleBull` getter `FUN_6f679fd0`（读 `[rec+0x1a4]`；miss 返 `0`）。
pub const FN_GET_SCALE_BULL: u32 = 0x6f67_9fd0;
/// `walk` getter `FUN_6f680d40`（读 `[rec+0x21c]`；miss `fldz` 返 `0.0f`）。
pub const FN_GET_WALK: u32 = 0x6f68_0d40;
/// `run` getter `FUN_6f6786e0`（读 `[rec+0x220]`；miss `fldz` 返 `0.0f`）。
pub const FN_GET_RUN: u32 = 0x6f67_86e0;
/// `spd` getter `FUN_6f64d5f0`（读 `[rec+0x1d4]`；miss 返 `[0x6fbb81d4]=0.0f`；K5 门）。
pub const FN_GET_SPD: u32 = 0x6f64_d5f0;

/// 写站：`FUN_6f65aea0@0x6f65b00b mov [ebx+0x6c], eax`（`89436c`）。
pub const SITE_MOV_BLOCK_6C: u32 = 0x6f65_b00b;
/// 写站：`FUN_6f65aea0@0x6f65b0ad fstp dword ptr [ebx+0x184]`（`d99b84010000`）。
pub const SITE_FSTP_BLOCK_184: u32 = 0x6f65_b0ad;
/// 写站：`FUN_6f65aea0@0x6f65b0bc fstp dword ptr [ebx+0x188]`（`d99b88010000`）。
pub const SITE_FSTP_BLOCK_188: u32 = 0x6f65_b0bc;
/// 装载写站：`FUN_6f64e810@0x6f64f18e fstp dword ptr [ebx+0x21c]`（`d99b1c020000`）。
pub const SITE_LOAD_FSTP_WALK_21C: u32 = 0x6f64_f18e;
/// 装载写站：`FUN_6f64e810@0x6f64f1a0 fstp dword ptr [ebx+0x220]`（`d99b20020000`）。
pub const SITE_LOAD_FSTP_RUN_220: u32 = 0x6f64_f1a0;

/// 五列 SLK→Schema→类型表→init 块→CUnit 静态链记录（F5-1 机械对拍用）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SlkColumnChain {
    pub col: &'static str,
    pub col_str_va: u32,
    pub schema_off: u32,
    pub bind_va: u32,
    pub schema_getter: u32,
    pub rec_off: u32,
    pub type_getter: u32,
    pub block_off: Option<u32>,
    pub write_va: u32,
    pub unit_off: Option<u32>,
}

/// 五列完整链常量表（`e0336e-uanim-ev6-static.txt` 面⑤ F5-1 逐项对应）。
pub const SLK_COLUMN_CHAINS: [SlkColumnChain; 5] = [
    SlkColumnChain {
        col: "movetp",
        col_str_va: 0x6fa4_dfe0,
        schema_off: 0x0e0,
        bind_va: 0x6f69_3276,
        schema_getter: 0x6f69_5f00,
        rec_off: 0x1a8,
        type_getter: FN_GET_MOVETP,
        block_off: Some(0x06c),
        write_va: SITE_MOV_BLOCK_6C,
        unit_off: Some(0x1fc),
    },
    SlkColumnChain {
        col: "scaleBull",
        col_str_va: 0x6fa4_e220,
        schema_off: 0x41c,
        bind_va: 0x6f69_37dd,
        schema_getter: 0x6f69_7ac0,
        rec_off: 0x1a4,
        type_getter: FN_GET_SCALE_BULL,
        block_off: None,
        write_va: 0x6f66_ca02,
        unit_off: Some(0x280),
    },
    SlkColumnChain {
        col: "walk",
        col_str_va: 0x6fa4_e254,
        schema_off: 0x47c,
        bind_va: 0x6f69_387d,
        schema_getter: 0x6f69_9710,
        rec_off: 0x21c,
        type_getter: FN_GET_WALK,
        block_off: Some(0x184),
        write_va: SITE_FSTP_BLOCK_184,
        unit_off: Some(0x2f8),
    },
    SlkColumnChain {
        col: "run",
        col_str_va: 0x6fa4_e25c,
        schema_off: 0x488,
        bind_va: 0x6f69_3891,
        schema_getter: 0x6f69_79e0,
        rec_off: 0x220,
        type_getter: FN_GET_RUN,
        block_off: Some(0x188),
        write_va: SITE_FSTP_BLOCK_188,
        unit_off: Some(0x2fc),
    },
    SlkColumnChain {
        col: "spd",
        col_str_va: 0x6fa4_e118,
        schema_off: 0x2b4,
        bind_va: 0x6f69_3582,
        schema_getter: 0x6f69_8050,
        rec_off: 0x1d4,
        type_getter: FN_GET_SPD,
        block_off: Some(0x068),
        write_va: 0x6f65_af68,
        unit_off: None,
    },
];

/// 类型表单条记录中驱动动画 `init 块` 与 K5 门的五字段（镜像 `[0x6fbec48c]` 条目）。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct UnitInitRecord {
    /// `[rec+0x1a8]`：`UnitData.slk` `"movetp"` 经 `FUN_6f667c10` 映射的 9 档位掩码 → `[blk+0x6c]` → `[unit+0x1fc]`。
    pub movetp_1a8: u32,
    /// `[rec+0x21c]`：`UnitUI.slk` `"walk"`（f32）→ `[blk+0x184]` → `[unit+0x2f8]`。
    pub walk_21c: f32,
    /// `[rec+0x220]`：`UnitUI.slk` `"run"`（f32）→ `[blk+0x188]` → `[unit+0x2fc]`。
    pub run_220: f32,
    /// `[rec+0x1a4]`：`UnitUI.slk` `"scaleBull"`（int；`!= 0` 置 `[unit+0x280]` bit4）。
    pub scale_bull_1a4: u32,
    /// `[rec+0x1d4]`：`UnitBalance.slk` `"spd"`（f32）→ `[blk+0x68]`（K5 切换回调武装门）。
    pub spd_1d4: f32,
}

impl UnitInitRecord {
    /// 转为 `UnitSide::apply_side_init` 消费的 [`SideInitSources`]。
    pub const fn to_side_init_sources(self) -> SideInitSources {
        SideInitSources {
            block_184: self.walk_21c,
            block_188: self.run_220,
            block_6c: self.movetp_1a8,
            bit4_set: self.scale_bull_1a4 != 0,
        }
    }

    /// 转为创建站桥载体 [`UnitBirthInit`]。
    pub const fn to_birth_init(self) -> UnitBirthInit {
        UnitBirthInit {
            rooted: false,
            block_184: self.walk_21c,
            block_188: self.run_220,
            block_6c: self.movetp_1a8,
            bit4_set: self.scale_bull_1a4 != 0,
        }
    }

    /// 转为创建站待施加登记载荷 [`UnitBirthStandPending`]。
    pub const fn to_birth_stand_pending(self) -> UnitBirthStandPending {
        UnitBirthStandPending {
            init: self.to_birth_init(),
        }
    }

    /// K5 切换回调武装门（`FUN_6f66c930@0x6f66d597`：`[blk+0x68]` 与 `0.0f` 非有序相等才武装 kind1/4/8/7）。
    pub fn k5_arm_switch_gate(self) -> bool {
        !ordered_equal(self.spd_1d4, 0.0)
    }
}

/// 单位类型 `init 块` 查表（镜像 `[0x6fbec48c]`/`[0x6fbec494]`；仅未命中时退 `0`/`0.0f`）。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct UnitInitTable {
    records: BTreeMap<u32, UnitInitRecord>,
    rooted: BTreeSet<u32>,
}

impl UnitInitTable {
    pub fn new() -> Self {
        Self::default()
    }

    /// 4CC 哈希（复用单源 `attack_tail_slots::hash_4cc` = `FUN_6f17a710`）。
    pub fn fourcc_hash(unit_id: u32) -> u32 {
        hash_4cc(unit_id)
    }

    /// 从完整对象库 [`UnitObjDb`] 装载全部单位条目的五列 SLK 真值。
    pub fn from_objdb(db: &UnitObjDb) -> Self {
        Self::from_bands(
            db.band("UnitData"),
            db.band("UnitUI"),
            db.band("UnitBalance"),
        )
    }

    /// 从三张标准带（`UnitData`/`UnitUI`/`UnitBalance`）装载；单带缺席时该带对应列为 `0`/`0.0f`。
    pub fn from_bands(
        unit_data: Option<&StdBand>,
        unit_ui: Option<&StdBand>,
        unit_balance: Option<&StdBand>,
    ) -> Self {
        let mut keys: BTreeSet<[u8; 4]> = BTreeSet::new();
        for band in [unit_data, unit_ui, unit_balance].into_iter().flatten() {
            for k in band.row_keys() {
                if k.len() == 4 {
                    keys.insert([k[0], k[1], k[2], k[3]]);
                }
            }
        }
        let mut records = BTreeMap::new();
        for k in keys {
            let movetp_1a8 = unit_data
                .and_then(|b| b.cell(&k, b"movetp"))
                .and_then(|c| std::str::from_utf8(&c.value).ok())
                .map(|s| u32::from(movetp_mapping(s.trim()).0))
                .unwrap_or(0);
            let walk_21c = unit_ui
                .and_then(|b| b.cell(&k, b"walk"))
                .map(|c| parse_slk_f32(&c.value))
                .unwrap_or(0.0);
            let run_220 = unit_ui
                .and_then(|b| b.cell(&k, b"run"))
                .map(|c| parse_slk_f32(&c.value))
                .unwrap_or(0.0);
            let scale_bull_1a4 = unit_ui
                .and_then(|b| b.cell(&k, b"scaleBull"))
                .map(|c| c.as_cell().as_int() as u32)
                .unwrap_or(0);
            let spd_1d4 = unit_balance
                .and_then(|b| b.cell(&k, b"spd"))
                .map(|c| parse_slk_f32(&c.value))
                .unwrap_or(0.0);
            let unit_id = u32::from_be_bytes(k);
            records.insert(
                unit_id,
                UnitInitRecord {
                    movetp_1a8,
                    walk_21c,
                    run_220,
                    scale_bull_1a4,
                    spd_1d4,
                },
            );
        }
        Self {
            records,
            rooted: BTreeSet::new(),
        }
    }

    /// E-0336：init+178 遍历所有能力（6f66d3a8），工厂按别名记录的 code 分派。
    pub fn bind_root_abilities(
        &mut self,
        db: &UnitObjDb,
        abilities: &crate::objability::AbilityObjDb,
    ) {
        self.rooted.clear();
        let Some(band) = db.band("UnitAbilities") else {
            return;
        };
        for key in band.row_keys() {
            let Ok(id) = <[u8; 4]>::try_from(key) else {
                continue;
            };
            let Some(cell) = band.cell(key, b"abilList") else {
                continue;
            };
            // 6f9b7c08 分隔表，6f04f160 取前四字节。此处无物品/英雄槽数限制。
            let rooted = cell.value.split(|b| b" ,-_\t".contains(b)).any(|token| {
                let Some(alias) = token.get(..4) else {
                    return false;
                };
                abilities
                    .raw_cell(alias, b"code")
                    .is_some_and(|c| c.value.as_ref() == b"Aroo")
            });
            if rooted {
                self.rooted.insert(u32::from_be_bytes(id));
            }
        }
    }

    /// 创建时经 CAbilityRoot 初始化的单位类型。
    pub fn is_rooted(&self, unit_id: u32) -> bool {
        self.rooted.contains(&unit_id)
    }

    /// 显式录入或覆盖一条类型记录（合成对拍或地图覆盖注入）。
    pub fn insert(&mut self, unit_id: u32, rec: UnitInitRecord) {
        self.records.insert(unit_id, rec);
    }

    /// 已装载条目数。
    pub fn len(&self) -> usize {
        self.records.len()
    }

    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    /// 是否命中类型表。
    pub fn contains(&self, unit_id: u32) -> bool {
        self.records.contains_key(&unit_id)
    }

    /// 查五字段记录；未命中退全 `0`/`0.0f`（F5-3 / E4-1）。
    pub fn lookup(&self, unit_id: u32) -> UnitInitRecord {
        self.records.get(&unit_id).copied().unwrap_or_default()
    }

    /// `FUN_6f65b3c0`：`[rec+0x1a8]` `movetp` 掩码（miss 返 `0`）。
    pub fn movetp_6f65b3c0(&self, unit_id: u32) -> u32 {
        self.lookup(unit_id).movetp_1a8
    }

    /// `FUN_6f680d40`：`[rec+0x21c]` `walk`（miss `fldz` 返 `0.0f`）。
    pub fn walk_6f680d40(&self, unit_id: u32) -> f32 {
        self.lookup(unit_id).walk_21c
    }

    /// `FUN_6f6786e0`：`[rec+0x220]` `run`（miss `fldz` 返 `0.0f`）。
    pub fn run_6f6786e0(&self, unit_id: u32) -> f32 {
        self.lookup(unit_id).run_220
    }

    /// `FUN_6f679fd0`：`[rec+0x1a4]` `scaleBull`（miss 返 `0`）。
    pub fn scale_bull_6f679fd0(&self, unit_id: u32) -> u32 {
        self.lookup(unit_id).scale_bull_1a4
    }

    /// `FUN_6f64d5f0`：`[rec+0x1d4]` `spd`（K5 门；miss 返 `0.0f`）。
    pub fn spd_6f64d5f0(&self, unit_id: u32) -> f32 {
        self.lookup(unit_id).spd_1d4
    }

    /// 构造指定 `unit_id` 的 [`SideInitSources`]（miss 退全 `0`/`0.0f`）。
    pub fn side_init_sources_for(&self, unit_id: u32) -> SideInitSources {
        self.lookup(unit_id).to_side_init_sources()
    }

    /// 构造指定 `unit_id` 的 [`UnitBirthInit`]（miss 退全 `0`/`0.0f`）。
    pub fn birth_init_for(&self, unit_id: u32) -> UnitBirthInit {
        UnitBirthInit {
            rooted: self.is_rooted(unit_id),
            ..self.lookup(unit_id).to_birth_init()
        }
    }

    /// 构造指定 `unit_id` 的 [`UnitBirthStandPending`]（miss 退全 `0`/`0.0f`）。
    pub fn birth_stand_pending_for(&self, unit_id: u32) -> UnitBirthStandPending {
        UnitBirthStandPending {
            init: self.birth_init_for(unit_id),
        }
    }
}

/// SLK 实数格词法解析（同 `objdb::lexical_f32`：去前导空白解析 `f32`，非数/缺失退 `0.0f`）。
fn parse_slk_f32(raw: &[u8]) -> f32 {
    std::str::from_utf8(raw)
        .ok()
        .and_then(|s| s.trim().parse::<f32>().ok())
        .unwrap_or(0.0)
}
