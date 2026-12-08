//! 玩家槽种族域＋皮肤选择链（E-0333 增补（HUD-EV6）契约 F5／E-0209 沿留
//! ③④ 消费；HUD-W7 纯消费写码窗，2026-12-07；零 REA job、零 War3.exe
//! 启动/attach、零运行期探针）。
//!
//! 档位＝**整函数钉转录档**（12 槽重算 44／选择器 46／slot5 apply 235 条
//! 与登记摘要逐函数对拍；`[r+0x260]` 写站恰 37、FUN_6f354240 接收者铁证
//! 与 callers=6 在钉）。验收＝`tests/battle_hud_e0333g.rs`（e0333g 摘要
//! §7 站钉＋行为向量）。
//!
//! - **种族域对象身份**（E-0209 沿留③定谳消费）：`[槽记录+0x260]`＝玩家
//!   槽记录域（`FUN_6f1c3330(容器+0x58, idx)` 访问器在档）；dword 写站恰
//!   37。域值域＝{0 缺省} ∪ {1..4 随机支} ∪ 查表值（表值域＝.data 运行期
//!   数据＝显式输入）。
//! - **12 槽重算体** [`recompute_all`] `FUN_6f1cc390`（44 条钉全解码；
//!   唯一调用方＝FUN_6f1c7fe0 世界启动编排，E-0183 在档）：逐槽
//!   `[+0x260]=0` 清 → 观察格门 `FUN_6f039860([槽+0xf0])`（EV1① 格读
//!   原语在档）≠0 ⇒ `[+0x25c] = ([+0x25c] & 0x40) | 1`（**bit0 置、
//!   bit6 保留、其余位清**——位机非「或 1」）→ `masked=[+0x25c] &
//!   0xffffffbf`（bit6 排除）→ bit5（0x20）判支：
//!   - **随机支**（bit5=1）：`[0x6fbc5fb0]` RNG 单例（E-0269 锚）→
//!     `FUN_6f199400` → `shld ecx,eax,2`＝`rng >> 30` → 值=`(rng>>30)+1`
//!     ∈ {1,2,3,4}；
//!   - **查表支**：键表 `0x6f965bd8`／值表 `0x6f965bdc`（5×8B 键值对，
//!     逐项 `cmp [eax*8+键表], masked`；内容＝.data 运行期＝显式输入）
//!     命中 ⇒ 值=值表项；五项皆不中 ⇒ 保持 0。
//! - **动态写面** `FUN_6f354240@0x6f354305`（273 条钉深体沿留；接收者=
//!   槽记录——`FUN_6f1c3330` 调用恰 2 铁证；callers=6＝0x6f353xxx 玩家
//!   设置带 4＋FUN_6f1f1ad0＋FUN_6f251820）：`[esi+0x260]=edi` 单站
//!   动态写＝[`set_slot_race`] 承载（深体其余＝依赖接口沿留）。
//! - **种族→皮肤选择器** [`select_skin`] `FUN_6f1cc520`（本机槽
//!   `[CGameWar3+0x28 u16]`→槽记录→`[+0x260]`）：值−1 ≤ 4（即 1..5）⇒
//!   跳转表 `0x6f1cc570` 五臂；缺省（0 或域外）⇒ 臂 0＝Human 名；五臂
//!   名指针槽 `0x6f965e98/a0/a4/b0/b8`（.data 运行期＝显式输入）→尾跳
//!   `FUN_6f3392c0` SetActiveSkin（E-0183/E-0209 在档；语义勘正见
//!   [`crate::assetreg`]）。
//! - **CGameWar3 slot5 apply 体** [`apply_band`] `FUN_6f1c58b0`（235 条
//!   钉；vt `0x6f965d58` 槽5、类名 `.?AVCGameWar3@@`、6 槽）：版本化读
//!   带全序（读原语族＝named 接口沿留）→**体中** `FUN_6f1cc520` 选择器
//!   →CGameUI 观察槽 `FUN_6f350ed0`→**双事件 `0x1788`/`0x178a`**（
//!   Storm!401 `FUN_6f120628(0xc, "…"@0x6f9660c8, 0x9d, 0)` 惰建 0xcB
//!   块 `{0,−1,0}`；全局 `0x6fbe4224`/`0x6fbe4368`；块尾指针表项）→
//!   `[CGameUI+0x3dc]`→`FUN_6f3b3020`（事件1 后）→`[CGameUI+0x28c]=0`
//!   （事件2 载荷）→`[+0x334]` 读→版本门 `0x177e`（< ⇒ `FUN_6f1c1040`
//!   变换写 `[+0x338]`；≥ ⇒ 直读）→`[+0x3c4]` 读→`[+0x32c]=1`→
//!   `FUN_6f1b8d80`→`[+0x3f0]`→版本门 `0x1182`（≥ ⇒ `[+0x400]`）→
//!   版本门 `0x11dc`（≥ ⇒ `[+0x2bc]`）→ret 4。
//! - **皮肤域补全**（E-0209 沿留④）：`FUN_6f323b70` 门壳（22 条：读
//!   `[0x6fbe5d88]`==0 ⇒ 0、非零尾跳查询）＋`FUN_6f323b90` getter（
//!   `[0x6fbe5c6c]` CustomSkin 域门读）＋**`0x6fbe5da4`＝皮肤注册表
//!   查询宿主全局（本窗新钉）**——常量与 E-0147「以新宿主+名」语义勘正
//!   翻面落 [`crate::assetreg`]（§⑧）。
//!
//! 边界：`FUN_6f1c7fe0`（世界启动编排）、`FUN_6f039860`（观察格读）、
//! `FUN_6f199400`（RNG 抽取体）、`FUN_6f1c3330`（槽记录访问器，在档）、
//! `FUN_6f3392c0`（SetActiveSkin）、读带原语族
//! `FUN_6f04d4f0/420/490/460/6f1b8ba0/6f1b8840/6f1b8930/6f1b89b0/
//! 6f1b8c80/6f1b8d80/6f1b8b30/6f1b86c0/6f1c1040/6f2f20e0`、`FUN_6f350ed0`
//! （CGameUI 观察槽）、`FUN_6f3b3020`、`FUN_6f120628`（Storm!401）＝
//! 依赖接口/显式输入沿留，不猜不冒充。

// ─────────────────────────
// 引擎锚（e0333g 摘要 §7 站钉）
// ─────────────────────────

/// 12 槽种族域重算体 `FUN_6f1cc390`（44 条钉）。
pub const RECOMPUTE_VA: u32 = 0x6f1c_c390;
/// 种族→皮肤选择器 `FUN_6f1cc520`。
pub const SELECTOR_VA: u32 = 0x6f1c_c520;
/// CGameWar3 slot5 apply 体 `FUN_6f1c58b0`（235 条钉）。
pub const APPLY_BODY_VA: u32 = 0x6f1c_58b0;
/// CGameWar3 虚表 `0x6f965d58`（6 槽）与 apply=槽5（+0x10）。
pub const CGAMEWAR3_VT_VA: u32 = 0x6f96_5d58;
/// CGameWar3 RTTI 串 `.?AVCGameWar3@@`（体级身份钉）。
pub const CGAMEWAR3_RTTI: &str = ".?AVCGameWar3@@";
/// 本机槽读 `[CGameWar3+0x28]`（u16）。
pub const LOCAL_SLOT_OFF: usize = 0x28;
/// 槽记录访问器 `FUN_6f1c3330`（E-0213/E-0333⑤ 在档）。
pub const SELECT_RECORD_VA: u32 = 0x6f1c_3330;
/// 种族域槽 `[槽记录+0x260]`（写站恰 37）。
pub const RACE_FIELD_OFF: usize = 0x260;
/// 状态位槽 `[槽记录+0x25c]`。
pub const STATE_BITS_OFF: usize = 0x25c;
/// 观察格 `[槽记录+0xf0]`（门原语 `FUN_6f039860`，EV1① 在档）。
pub const OBSERVER_CELL_OFF: usize = 0xf0;
/// 观察格读原语 `FUN_6f039860`（named 沿留）。
pub const OBS_CELL_READ_VA: u32 = 0x6f03_9860;
/// RNG 单例全局 `[0x6fbc5fb0]`（E-0269 在档锚）与随机臂 `FUN_6f199400`。
pub const RNG_SINGLETON_VA: u32 = 0x6fbc_5fb0;
pub const RNG_DRAW_VA: u32 = 0x6f19_9400;
/// 种族键值表（5×8B：键 `[基+8k]`／值 `[基+8k+4]`；内容＝显式输入）。
pub const RACE_KEY_TABLE_VA: u32 = 0x6f96_5bd8;
pub const RACE_VALUE_TABLE_VA: u32 = 0x6f96_5bdc;
/// 键值表项数（`cmp eax,5 jb` 环界）。
pub const RACE_TABLE_ENTRIES: usize = 5;
/// 重算环 12 槽界（`cmp edi,0xc jb`）。
pub const SLOT_COUNT: usize = 12;
/// 状态位机常量：观察门置位形掩码 `0x40`（bit6 保留）＋置位 `|1`＋
/// 掩除 `0xffffffbf`＋随机支判位 `0x20`（bit5）。
pub const STATE_BIT6: u32 = 0x40;
pub const STATE_BITS_SET_MASK: u32 = 0xffff_ffbf;
pub const STATE_BIT5_RANDOM: u32 = 0x20;
/// 动态写站 `FUN_6f354240@0x6f354305`（接收者=槽记录铁证）。
pub const DYNAMIC_WRITE_VA: u32 = 0x6f35_4240;
pub const DYNAMIC_WRITE_SITE: u32 = 0x6f35_4305;
/// 选择器跳转表 `0x6f1cc570`（5 dword）与五臂皮肤名指针槽。
pub const SKIN_JUMP_TABLE_VA: u32 = 0x6f1c_c570;
pub const SKIN_NAME_SLOTS: [u32; 5] = [
    0x6f96_5e98,
    0x6f96_5ea0,
    0x6f96_5ea4,
    0x6f96_5eb0,
    0x6f96_5eb8,
];
/// SetActiveSkin `FUN_6f3392c0`（E-0183/E-0209 在档；语义勘正=查询宿主
/// 恒全局——见 [`crate::assetreg`]）。
pub const SET_ACTIVE_SKIN_VA: u32 = 0x6f33_92c0;
/// 双事件键与全局块槽（命名含十六进制字面量＝non-upper-case 惯用豁免）。
#[allow(non_upper_case_globals)]
pub const EVENT_KEY_0x1788: u32 = 0x1788;
#[allow(non_upper_case_globals)]
pub const EVENT_KEY_0x178A: u32 = 0x178a;
pub const EVENT_BLOCK_GLOBALS: [u32; 2] = [0x6fbe_4224, 0x6fbe_4368];
/// 事件块惰建 `FUN_6f120628`（Storm!401；`0xcB` 块、源行 `0x9d`、
/// 串 `0x6f9660c8`、块长 0xc）。
pub const STORM_ALLOC_VA: u32 = 0x6f12_0628;
pub const STORM_ALLOC_SIZE: u32 = 0xc;
pub const STORM_ALLOC_TAG: u32 = 0x9d;
pub const STORM_ALLOC_STR_VA: u32 = 0x6f96_60c8;
/// CGameUI 观察槽与尾调（named 沿留）。
pub const CGAMEUI_OBSERVER_VA: u32 = 0x6f35_0ed0;
pub const CGAMEUI_TAIL_VA: u32 = 0x6f3b_3020;
/// apply 版本门三值（`cmp esi,<v>`；esi=版本流读；命名含十六进制字面量
/// ＝non-upper-case 惯用豁免）。
#[allow(non_upper_case_globals)]
pub const VERSION_GATE_0x177E: u32 = 0x177e;
#[allow(non_upper_case_globals)]
pub const VERSION_GATE_0x1182: u32 = 0x1182;
#[allow(non_upper_case_globals)]
pub const VERSION_GATE_0x11DC: u32 = 0x11dc;

// ─────────────────────────
// 种族域模型
// ─────────────────────────

/// 单槽读数（显式输入：引擎槽记录域投影）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SlotInputs {
    /// `[+0xf0]` 观察格门（`FUN_6f039860` 结果）。
    pub observer_cell_nonzero: bool,
    /// `[+0x25c]` 状态位（重算前值）。
    pub state_bits: u32,
    /// 随机支抽值（`FUN_6f199400` 返回的完整 u32；产品仅消费高 2 位）。
    pub rng_draw: u32,
}

/// 种族键值表（显式输入；`键=位型模式、值=种族域值`）。
pub type RaceTable = [(u32, u32); RACE_TABLE_ENTRIES];

/// 单槽重算出口（种族域值＋状态位写回——引擎在观察门后写 `[+0x25c]`）。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SlotRecompute {
    /// `[+0x260]` 种族域值（清 0 后按支写入）。
    pub race: u32,
    /// `[+0x25c]` 状态位（观察门非零时＝`(原值 & 0x40) | 1`，否则原值）。
    pub state_bits: u32,
}

/// `FUN_6f1cc390` 单槽步（44 条钉逐站转录；见模块头位机式）。
pub fn recompute_slot(inputs: &SlotInputs, table: &RaceTable) -> SlotRecompute {
    // 0x6f1cc3a7：[+0x260] = 0（先清）。
    let mut race = 0u32;
    // 0x6f1cc3b1..0x6f1cc3c6：观察门 ≠0 ⇒ 位机（&0x40)|1（写回槽）。
    let state_bits = if inputs.observer_cell_nonzero {
        (inputs.state_bits & STATE_BIT6) | 1
    } else {
        inputs.state_bits
    };
    // 0x6f1cc3cc..0x6f1cc3d8：masked=[+0x25c] & 0xffffffbf；bit5 判支。
    let masked = state_bits & STATE_BITS_SET_MASK;
    if masked & STATE_BIT5_RANDOM != 0 {
        // 随机支：shld ecx,eax,2 = rng>>30；值 = (rng>>30)+1。
        race = (inputs.rng_draw >> 30) + 1;
    } else {
        // 查表支：键=masked 命中 ⇒ 值；五项皆不中 ⇒ 保持 0。
        for (key, value) in table.iter() {
            if *key == masked {
                race = *value;
                break;
            }
        }
    }
    SlotRecompute { race, state_bits }
}

/// 12 槽重算（环序＝引擎逐槽；`slots`/`table`＝显式输入）。
pub fn recompute_all(slots: &[SlotInputs], table: &RaceTable) -> [SlotRecompute; SLOT_COUNT] {
    let mut out = [SlotRecompute::default(); SLOT_COUNT];
    for (o, s) in out.iter_mut().zip(slots.iter().take(SLOT_COUNT)) {
        *o = recompute_slot(s, table);
    }
    out
}

/// 动态写面（`FUN_6f354240@0x6f354305`：`[esi+0x260]=edi`；接收者=槽
/// 记录——深体其余依赖接口沿留）。
pub fn set_slot_race(record: &mut u32, value: u32) {
    *record = value;
}

// ─────────────────────────
// 选择器
// ─────────────────────────

/// 皮肤名槽显式输入（`0x6f965e98/a0/a4/b0/b8` 运行期指针／名值）。
pub type SkinNameSlots = [u32; 5];

/// `FUN_6f1cc520`：种族域值 → 皮肤名槽下标（缺省臂 0＝Human 名槽）。
///
/// 体序：`race−1 ≤ 4`（`dec eax; cmp eax,4; ja 缺省`）⇒ 跳转表臂
/// `race−1`；否则臂 0。臂→名指针槽（[`SKIN_NAME_SLOTS`]）→SetActiveSkin。
pub fn skin_slot_for_race(race: u32) -> usize {
    if race >= 1 && race - 1 <= 4 {
        (race - 1) as usize
    } else {
        0
    }
}

/// 选择器决策面（本机槽→记录→种族域→名槽→SetActiveSkin 挂接请求；
/// 访问器/SetActiveSkin＝named 沿留）。
pub fn select_skin(local_slot: u16, race: u32, names: &SkinNameSlots) -> Option<u32> {
    let _ = local_slot; // FUN_6f1c3330 选择输入（访问器在档，产品面直收域值）
    let slot = skin_slot_for_race(race);
    names.get(slot).copied()
}

// ─────────────────────────
// CGameWar3 slot5 apply 带
// ─────────────────────────

/// apply 读带字段序（版本化读带全序的模型承载；读原语族＝named 沿留，
/// 每项＝`(基, 写槽偏移, 读原语, 版本门)`——基 `this`=ebx、`sub`=
/// `esi=[this+0x20]` 子对象相对）。
pub const APPLY_BAND_FIELDS: [(&str, usize, &str, Option<u32>); 21] = [
    ("this", 0x004, "FUN_6f04d4f0", None),
    ("this", 0x008, "FUN_6f04d4f0", None),
    ("this", 0x01c, "FUN_6f1b8ba0", None),
    ("sub", 0x004, "FUN_6f1b8840", None), // esi=[this+0x20] 相对
    ("sub", 0x054, "FUN_6f1b8840", None),
    ("sub", 0x07c, "FUN_6f1b8840", None),
    ("this", 0x028, "FUN_6f04d420", None),
    ("this", 0x02c, "FUN_6f04d420", None),
    ("obj+0x30", 0x000, "vt+8", None), // [ebx+0x30] 对象 vt+8(stream)
    ("obj+0x34", 0x000, "vt+0xc", None), // [ebx+0x34] 对象 vt+0xc(stream)
    ("this", 0x0a8, "FUN_6f1b8930", None),
    ("this", 0x044, "FUN_6f04d490", None),
    ("this", 0x048, "FUN_6f04d490", None),
    ("this", 0x04c, "FUN_6f04d490", None),
    ("this", 0x054, "FUN_6f1b89b0", None),
    ("this", 0x050, "FUN_6f04d490", None),
    ("this", 0x098, "FUN_6f1b8c80", None),
    ("this", 0x3c0, "FUN_6f04d460", None),
    ("this", 0x334, "FUN_6f04d460", None),
    ("this", 0x3c4, "FUN_6f04d460", None),
    ("this", 0x3f0, "FUN_6f1b8d80", None),
];

/// apply 体序登记（站级决策链；体 235 条钉的相位表——版本门在版本流读
/// `FUN_6f2f20e0` 之后）。
pub const APPLY_PHASES: [&str; 9] = [
    "读带（APPLY_BAND_FIELDS 序）",
    "体中 FUN_6f1cc520 选择器（0x6f1c5987）",
    "CGameUI 观察槽 FUN_6f350ed0（0x6f1c599c）",
    "事件 0x1788（惰建→[0x6fbe4224]→FUN_6f3b3020([CGameUI+0x3dc])）",
    "事件 0x178a（惰建→[0x6fbe4368]→[CGameUI+0x28c]=0）",
    "[+0x338]：版本<0x177e ⇒ FUN_6f1c1040 变换写；≥ ⇒ 直读",
    "[+0x32c]=1 ＋ FUN_6f1b8d80→[+0x3f0]",
    "版本≥0x1182 ⇒ [+0x400]（FUN_6f1b8b30）",
    "版本≥0x11dc ⇒ [+0x2bc]（FUN_6f1b86c0）",
];

/// apply 版本门判定（`cmp esi,<gate>; jae/jb`——esi=版本流读）。
pub fn version_gate_passes(version: u32, gate: u32) -> bool {
    version >= gate
}

/// 事件块惰建面（全局==0 ⇒ Storm!401 建 `{0,−1,0}` 0xcB 块；引擎双全局
/// 分立——[`EVENT_BLOCK_GLOBALS`]）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EventBlock {
    pub key: u32,
    pub word4: i32,
    pub payload_ptr_set: bool,
}

/// 双事件键序（apply 体先 0x1788 后 0x178a；载荷分别为 3 / 0——
/// `[ebp+8]=3`、`[ebp-4]=0` 站序）。
pub const EVENT_KEYS_IN_ORDER: [u32; 2] = [EVENT_KEY_0x1788, EVENT_KEY_0x178A];
/// 双事件载荷值（`mov dword ptr [ebp+8],3`／`mov dword ptr [ebp-4],0`）。
pub const EVENT_PAYLOADS: [u32; 2] = [3, 0];
