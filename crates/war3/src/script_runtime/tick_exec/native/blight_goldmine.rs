//! `CreateBlightedGoldmine`（`FUN_6f1dd900`，`(Hplayer;IRRR)Hunit`）双体创建转录——对局台账
//! R199 沿留②消费（UNIT-CREATE-W，2026-12-09；纯消费零 REA job）。
//!
//! 证据契约（`docs/evidence/e0253.md` 消费注记四 C-GM-1..8）：
//! - **体字节**（288 B 读窗，体界 `0xb4`）：E-0278 面⑦ `read_bytes 0x6f1dd900 288`
//!   （`evidence/raw/out-20261118143247-e0278c-melee25c-60lq.json` 首条，evidence_id `ev_43e3db40…`）；
//! - **Ghidra 结构**：E-0253 §3（`evidence/summaries/ev-p2-melee71-bodies.txt` 行 23–63）；
//! - **站点／槽／类型**：E-0336 增补（UANIM-EV6）面② F2-1/F2-2；
//! - **隐藏槽**：E-0318 V5（`ShowUnit` 隐藏支＝`vt+0x84` 无实参 ⇒ `[+0x20]` bit0）；
//! - **中立被动槽 `0xf`**：E-0258 未决②定谳；**玩家解析门**：E-0251（`FUN_6f1d03d0` null ⇒ 0）；
//! - **包装尾站／句柄注册**：E-0336 增补（UANIM-EV5）面④、（UANIM-EV6）面③；
//! - **JASS 用法**：E-0253 §1 闭包 `BlightGoldMineForPlayerBJ`（「Create a Haunted Gold Mine to
//!   replace the Gold Mine」→ `CreateBlightedGoldmine` → `SetResourceAmount(newMine, …)`）。
//!
//! 机械转录（站址＝指令地址；每次调用**并存两体**，非按条件二选一）：
//! 1. `0x6f1dd908` 玩家解析门，null ⇒ 返 0（零单位零请求）；
//! 2. `0x6f1dd924` `rad = soft_mul(face, 0x3c8efa35)`；`0x6f1dd93d` 站①
//!    `FUN_6f630f20(ecx=0xf, edx='ngol', &x, &y, &rad)`——中立被动基座；返 0 ⇒ 返 0；
//! 3. `0x6f1dd94c` 基座 `vt[0x84]()`＝隐藏；
//! 4. `0x6f1dd965` 站② `FUN_6f630f20(ecx=byte [player+0x30], edx='ugol', 同三栈参)`——闹鬼金矿；
//!    返 0 ⇒ 返 0（基座已建成且保持隐藏，不回收）；
//! 5. `0x6f1dd978..0x6f1dd998` 能力键链；`0x6f1dd999..0x6f1dd9b3` 只为闹鬼矿注册句柄并返回。
//!
//! 未决（显式不落，C-GM-7）：能力键链 `FUN_6f4b88a0(0,0,1,1)`→`FUN_6f46f440(ecx=闹鬼矿, 键,0,0,1,1)`
//! ≠0→`FUN_6f4c7090(rec, 基座)`——键 fourCC＝E-0278 未决④，三体未逐；产品只登记两体配对
//! （`script_runtime::tick_exec::UnitRecord::haunted_mine_base`），不建能力记录，闹鬼矿侧
//! 资源量读写面同属未证。`UnitRecord.face` 沿 native 实参口径（度，同 `CreateUnit` 臂）。

use crate::world_runtime::ai::{FOURCC_GOLD_MINE, FOURCC_HAUNTED_GOLD_MINE};
use crate::world_runtime::harvest::PLAYER_NEUTRAL_PASSIVE;
use crate::world_runtime::unit_anim::creation_chain::{
    FN_HANDLE_REGISTER, FN_HANDLE_TABLE_GETTER, FN_SOFT_MUL,
};
use crate::world_runtime::unit_anim::engine::creation::FN_CREATE_WRAPPER;
use crate::world_runtime::unit_attrs::appearance::show_unit;

use super::TickExecCore;

/// 基座金矿类型 `'ngol'`（站 `0x6f1dd92c` `mov edx,'ngol'`，字节 `ba 6c 6f 67 6e`）——单源取
/// [`crate::world_runtime::ai::FOURCC_GOLD_MINE`]。
pub const BASE_MINE_ID: i32 = FOURCC_GOLD_MINE as i32;
/// 闹鬼金矿类型 `'ugol'`（站 `0x6f1dd95d` `mov edx,'ugol'`，字节 `ba 6c 6f 67 75`）——单源取
/// [`crate::world_runtime::ai::FOURCC_HAUNTED_GOLD_MINE`]。
pub const HAUNTED_MINE_ID: i32 = FOURCC_HAUNTED_GOLD_MINE as i32;
/// 基座金矿的持有槽（站 `0x6f1dd935` `mov ecx,0xf`，字节 `b9 0f 00 00 00`）——单源取
/// [`crate::world_runtime::harvest::PLAYER_NEUTRAL_PASSIVE`]。
pub const BASE_MINE_SLOT: i32 = PLAYER_NEUTRAL_PASSIVE;

/// 玩家解析门 `FUN_6f1d03d0(player)`（E-0251：解析失败返 0）。
pub const FN_PLAYER_RESOLVE: u32 = 0x6f1d_03d0;
/// 能力键构造体 `FUN_6f4b88a0(0,0,1,1)`（E-0278 未决④——键 fourCC 未定值）。
pub const FN_ABILITY_KEY_BUILD: u32 = 0x6f4b_88a0;
/// 能力记录查体 `FUN_6f46f440(ecx=单位, 键, 0, 0, 1, 1)`（E-0278 未决④）。
pub const FN_ABILITY_RECORD_FIND: u32 = 0x6f46_f440;
/// 闹鬼矿↔基座挂接体 `FUN_6f4c7090(ecx=记录, 基座)`（E-0278 未决④——体未逐）。
pub const FN_HAUNTED_LINK: u32 = 0x6f4c_7090;

/// `FUN_6f1dd900` 体内 E8 调用站全表（升序；站址＝指令地址，目标＝rel32 解码）。
pub const CALL_SITES_6F1DD900: [(u32, u32, &str); 9] = [
    (0x6f1d_d908, FN_PLAYER_RESOLVE, "玩家解析门（null ⇒ 返 0）"),
    (
        0x6f1d_d924,
        FN_SOFT_MUL,
        "度→弧 FUN_6f0527e0(&rad, &face, 0x6fb5943c)",
    ),
    (
        0x6f1d_d93d,
        FN_CREATE_WRAPPER,
        "站① 基座：FUN_6f630f20(0xf, 'ngol', &x, &y, &rad)",
    ),
    (
        0x6f1d_d965,
        FN_CREATE_WRAPPER,
        "站② 闹鬼矿：FUN_6f630f20([player+0x30], 'ugol', &x, &y, &rad)",
    ),
    (
        0x6f1d_d980,
        FN_ABILITY_KEY_BUILD,
        "能力键 FUN_6f4b88a0(0,0,1,1)（未决④）",
    ),
    (
        0x6f1d_d988,
        FN_ABILITY_RECORD_FIND,
        "FUN_6f46f440(ecx=闹鬼矿, 键,0,0,1,1)（未决④）",
    ),
    (
        0x6f1d_d994,
        FN_HAUNTED_LINK,
        "FUN_6f4c7090(ecx=记录, 基座)（未决④）",
    ),
    (
        0x6f1d_d99f,
        FN_HANDLE_TABLE_GETTER,
        "句柄表 FUN_6f1c3200([0x6fbe4238])",
    ),
    (
        0x6f1d_d9a9,
        FN_HANDLE_REGISTER,
        "FUN_6f2651d0(table, 闹鬼矿, 0)",
    ),
];

/// 站①（基座）调用站址（E-0336 `WRAPPER_6F630F20_SITES[0]`）。
pub const BASE_CREATE_SITE: u32 = 0x6f1d_d93d;
/// 基座隐藏虚调站 `call [eax+0x84]`（字节 `ff 90 84 00 00 00`）。
pub const HIDE_BASE_SITE: u32 = 0x6f1d_d94c;
/// 站②（闹鬼矿）调用站址（E-0336 `WRAPPER_6F630F20_SITES[1]`）。
pub const HAUNTED_CREATE_SITE: u32 = 0x6f1d_d965;
/// 隐藏虚槽偏移（CUnit `vt+0x84`，E-0318 V5）。
pub const VT_SLOT_HIDE: u32 = 0x84;

/// 体界（`0xb4` B；其后 `cc`×12 至邻体 `0x6f1dd9c0`）。
pub const BODY_BYTES: usize = 0xb4;
/// 读窗长度（E-0278 面⑦ `read_bytes` 请求 288）。
pub const RAW_WINDOW_BYTES: usize = 288;

impl TickExecCore {
    /// `FUN_6f1dd900` 双体创建（C-GM-1..8）：返闹鬼金矿 `'ugol'` 句柄；基座 `'ngol'` 不注册 JASS 句柄。
    pub(super) fn create_blighted_goldmine_6f1dd900(
        &mut self,
        player: i32,
        x: f32,
        y: f32,
        face: f32,
    ) -> i32 {
        // 0x6f1dd908 `call FUN_6f1d03d0`：玩家解析门——null ⇒ `test edi,edi; jne +5` 不成立，
        // 0x6f1dd913 `pop edi; mov esp,ebp; pop ebp; ret` 以 EAX=0 返回（零单位零请求）。
        let Some(owner) = super::player_slot_of(player) else {
            return 0;
        };
        // 站① 0x6f1dd93d：`FUN_6f630f20(ecx=0xf, edx='ngol', &x, &y, &rad)`——中立被动基座。
        // 两体共用同一 `(&rad, [ebp+0x10], [ebp+0xc])` 三栈参（两组 push 逐一同形）。
        let base = self.create_unit_world(Some(BASE_MINE_SLOT), BASE_MINE_ID, x, y, face);
        // 0x6f1dd942 `mov esi,eax; test esi,esi; je 0x6f1dd970`：共享体返 0 ⇒ 返 0，第二体不建
        // （产品面槽 0xf 恒有主 ⇒ 本支不可达；按引擎控制流保留）。
        if base == 0 {
            return 0;
        }
        // 包装尾站 0x6f630f51（共享体非空才投）＝创建站登记（同 `CreateUnit` 臂单点）。
        self.mark_creation_station(base);
        // 0x6f1dd94c `call [eax+0x84]`：基座隐藏——`ShowUnit` 隐藏支同槽（E-0318 V5），
        // 走同一产品原语（`[+0x20]` bit0 置位＋`vt_84` 站迹）。
        show_unit(&mut self.unit_attrs, base, false);
        // 站② 0x6f1dd965：`FUN_6f630f20(ecx=byte [player+0x30], edx='ugol', &x, &y, &rad)`。
        let haunted = self.create_unit_world(Some(owner), HAUNTED_MINE_ID, x, y, face);
        // 0x6f1dd96a `mov edi,eax; test edi,edi; jne 0x6f1dd978`：返 0 ⇒ 落 0x6f1dd970 返 0
        // （基座已建成并保持隐藏——引擎同形，不回收）。
        if haunted == 0 {
            return 0;
        }
        self.mark_creation_station(haunted);
        // 0x6f1dd978..0x6f1dd998 能力键链（C-GM-7）未证不落：只登记同次创建的两体配对。
        if let Some(rec) = self.units.get_mut(&haunted) {
            rec.haunted_mine_base = Some(base);
        }
        // 0x6f1dd999..0x6f1dd9b3：`FUN_6f1c3200`→`FUN_6f2651d0(table, 闹鬼矿, 0)`——只为闹鬼矿
        // 注册句柄并返回。
        haunted
    }
}
