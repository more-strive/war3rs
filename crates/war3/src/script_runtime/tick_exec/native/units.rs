//! 单位创建、状态和订单 native。

use crate::jass::slot_kind;
use crate::script_runtime::stream_vm::{NativeUnsupported, Slot};

use super::super::PLAYER_HANDLE_BASE;
use super::{
    handle_arg, handle_slot, null_slot, player_slot_of, real_arg, unsupported, TickExecCore,
};

/// `[unit+0x64]` Q4 位门（jgap-ev-static §Q4 0x6f67b66b..0x6f67b778 直录；
/// 与 E-0318 `unit_field_bits::FLAGS_64_FOOD_*`（0x200/0x300）同域并存）。
mod flags64 {
    /// bit8→FUN_6f23e630(基型,0)@旧主（else-if 对首选）。
    pub const TECH_RELEASE_STRUCTURES: u32 = 0x8;
    /// bit0x10→FUN_6f249350(基型)@旧主（bit8 未置时 else-if 次选）。
    pub const TECH_RELEASE_ALT: u32 = 0x10;
    /// bit1→FUN_6f24d520(基型,0)@新主（else-if 对首选）。
    pub const TECH_GRANT_STRUCTURES: u32 = 0x1;
    /// bit2→FUN_6f23ddd0(基型)@新主（bit1 未置时 else-if 次选）。
    pub const TECH_GRANT_ALT: u32 = 0x2;
    /// bit0x800→⑥ 旧主 +0x80 掩码格减（FUN_6f662900 面）。
    pub const FOOD_MADE_OLD: u32 = 0x800;
    /// bit0x200→⑦ 旧主人口退（FUN_6f662960→neg→FUN_6f23dac0 面）。
    pub const FOOD_USED_OLD: u32 = 0x200;
    /// bit0x100→⑦ 新主人口计（同原语对；emu E6b 旧 −3/新 +3 位级）。
    pub const FOOD_USED_NEW: u32 = 0x100;
    /// bit0x400→⑧ 新主 +0x80 掩码格加（同⑥形）。
    pub const FOOD_MADE_NEW: u32 = 0x400;
}

/// AI guard 域位站（e0278 增补（JGAP-EV）§Q6 直录＋JGAP-Q5-W 消费窗补录）。
pub mod guard_bits {
    /// `[unit+0x5c]` bit0x100＝死亡/移除族位（FUN_6f88e130 门②）。
    pub const FLAGS_5C_DEAD_REMOVED: u32 = 0x100;
    /// `[unit+0x5c]` bit4＝回收标记位（FUN_6f88e130 `or 4` 写站 0x6f88e1da）。
    pub const FLAGS_5C_RECYCLE_MARK: u32 = 0x4;
    /// `[unit+0x248]` bit4＝SUMMONED（e0327 D4 位域互证；置位→招募门不过）。
    pub const CLASS_248_SUMMONED: u32 = 0x4;
    /// `[能力+0x20]` bit1＝选旗（FUN_6f6608c0 走查写站；emu E8 置旗支写后=2）。
    pub const ABILITY_FLAG20_SELECT: u32 = 0x2;
    /// 中立玩家槽 0xc（FUN_6f88e130 owner 门 `cmp eax,0xc`）。
    pub const NEUTRAL_SLOT: i32 = 0xc;
    /// 掩码对全 1＝空链（`[x]&[x+4]==0xffffffff`——§Q6 双掩码对 {+0,+4} 门）。
    pub const MASK_PAIR_EMPTY: u32 = 0xffff_ffff;
    /// FUN_6f88e130 eb 支广播循环槽界（`cmp edi,0xc; jl`）。
    pub const PLAYER_SLOT_LOOP_END: i32 = 0xc;
}

/// 深尾段 0xd01a2 所有权变更事件记录结构（Q4 摘要 0x6f67ba40..ba6d 六字段
/// 直录：{tag 0x6fa4bb2c, 0, key 0xd01a2, unit, 旧槽, 新槽}）。`unit vt+0x10`
/// post 派发深体=依赖接口沿留——本结构只承载不点火。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnerChangeEvent {
    /// `[ebp-0x48]` tag 0x6fa4bb2c。
    pub tag: u32,
    /// `[ebp-0x44]` 恒 0（asm 原样直写）。
    pub zero: u32,
    /// `[ebp-0x40]` 事件键 0xd01a2。
    pub key: u32,
    /// `[ebp-0x3c]` 单位句柄。
    pub unit: i32,
    /// `[ebp-0x38]` 旧主槽。
    pub old_slot: i32,
    /// `[ebp-0x34]` 新主槽。
    pub new_slot: i32,
}

/// SetUnitOwner 所有权转移站登记面（FUN_6f67b5b0 体级消费——e0269 增补
/// （JGAP-EV）Q4；每次跨主转移恰一条，①同主快路零副作用零登记）。callee
/// 深体一律依赖接口沿留：本记录只登记门命中面＋算子 delta＋终写事实。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnerTransferRecord {
    pub unit: i32,
    /// `[unit+0x58]` 旧值（终写前）。
    pub old_slot: i32,
    /// `[unit+0x58]` 终写值（0x6f67b842）。
    pub new_slot: i32,
    /// native 包装实参形（补记九）：JASS bool 第三参。
    pub flag: i32,
    /// 包装常数第三实参（0x6f1f7870 尾 push 1→栈参 [ebp+0x10]）。
    pub flag3: i32,
    /// ③ `[新玩家+0x268]==0`（USER 控制器）门命中（FUN_6f03f7a0+vt+0x98 臂沿留）。
    pub attach_user_branch: bool,
    /// ④ 选区支：true=FUN_6f673200(0xd0004)→FUN_6f662bf0 重建支；
    /// false=FUN_6f656750 支（两臂深体沿留）。
    pub selection_reissue_branch: bool,
    /// ⑤ 科技树对偶四支（[unit+0x64] 位门两 else-if 对；基型 [unit+0x30]；
    /// 四 callee 深体沿留）。
    pub tech_release_bit8: bool,
    pub tech_release_bit10: bool,
    pub tech_grant_bit1: bool,
    pub tech_grant_bit2: bool,
    /// ⑤′ 型别顶替生效值（None=基型 [unit+0x30]；仅 ⑥⑦⑧ 消费）。
    pub type_override: Option<i32>,
    /// ⑥ 旧主 `[+0x80]` 掩码格 delta（bit0x800 门；FUN_6f662900 面，可 0）。
    pub food_made_old_delta: Option<i32>,
    /// ⑧ 新主 `[+0x80]` 掩码格 delta（bit0x400 门；两侧后随 `[+0x248]`
    /// 无符号 max 上限维护——格/上限产品面见 TickExecCore 字段）。
    pub food_made_new_delta: Option<i32>,
    /// ⑦ 旧主人口 delta（bit0x200；FUN_6f662960→neg→FUN_6f23dac0 面）。
    pub food_used_old_delta: Option<i32>,
    /// ⑦ 新主人口 delta（bit0x100；e0327 D4.2 同原语互证）。
    pub food_used_new_delta: Option<i32>,
    /// ⑨ 本机槽门 `[host+0x28]==旧槽` 命中（FUN_6f6ad4e0 臂沿留）。
    pub local_slot_gate_hit: bool,
    /// ⑨ `[unit+0x248]` bit0x10→FUN_6f67ff30(1) 臂（沿留）。
    pub local_arm_bit10: bool,
    /// ⑨ `[unit+0x248]` bit0x40→FUN_6f680380(1) 臂（沿留）。
    pub local_arm_bit40: bool,
    /// 深尾段 0xd01a2 事件记录结构（vt+0x10 post 派发沿留）。
    pub ownership_event: OwnerChangeEvent,
}

/// 玩家域 guard 链记录（e0278 增补（JGAP-EV）§Q6：`[玩家+0x2d4/0x2d8]` 双
/// 掩码对 {+0,+4}＋FUN_6f044150 容器首取实体——walker 序内部读数不可见＝
/// 显式供给（`FindAbilityEntry` 先例形）；写方=AI guard 域本体沿留）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct GuardChainRecord {
    /// `[+0x2d4]`（`lo & hi == 0xffffffff`＝空链——emu E9a「对全 1」）。
    pub mask_lo: u32,
    /// `[+0x2d8]`。
    pub mask_hi: u32,
    /// FUN_6f044150（句柄活性取体，e0269 补记六）容器首取实体；None＝
    /// 迭代 miss（空链或无实体）。
    pub head: Option<i32>,
}

/// FUN_6f893810 guard 注册站登记面（FUN_6f89ea30/FUN_6f8aa520 深体＝依赖
/// 接口沿留——本记录只登记门命中面，不建模注册语义本体；emu E9a/E9b 对拍）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuardRegistrationRecord {
    pub unit: i32,
    /// FUN_6f89ea30(guard,unit) 站实参（guard 实体；None＝掩码对空或
    /// FUN_6f6698f0 miss——emu E9a 零站面）。
    pub guard_head: Option<i32>,
    /// FUN_6f8aa520(第二实体,unit) 站实参（`[ebx+0x34]&[ebx+0x30]` 门＋
    /// FUN_6f044150 首取；None＝门未命中零站——emu E9b 后半命中面）。
    pub second_head: Option<i32>,
}

/// FUN_6f6608c0 选区掩码走查站登记面（vt+0xc4/0xc8 通知槽深体＝沿留）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuardFlagsWalkRecord {
    pub unit: i32,
    /// true＝flag≠0 支（`or 2`＋vt+0xc8；emu E8 写后旗=2）；false＝flag=0
    /// 支（`and ~2`＋vt+0xc4——JGAP-Q5-W 补录）。
    pub set: bool,
    /// 走查成员序（产品＝abilities 键序；引擎链序未证＝逐成员独立写站
    /// 集合语义序无关）。`[能力+0x3c]` 门深体域沿留（缺省 0=全通过）。
    pub members: Vec<i32>,
}

/// FUN_6f88e130 guard 刷新/中立招募站登记面（FUN_6f88ca30/6f88cb10/
/// 6f898560/6f635580 深体＝依赖接口沿留——本记录只登记门序与站命中面）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuardRefreshRecord {
    pub unit: i32,
    /// 三门早退面：None＝走到主线；Some(1)＝`[unit+0x5c]` bit0x100 门；
    /// Some(2)＝vt+0x114 返值 bit0x10 门（显式输入缺省 false）。
    pub early_exit: Option<u8>,
    /// FUN_6f88ca30(unit) 站（owner==0xc∧`[unit+0x248]` bit4==0 门命中）。
    pub neutral_recruit_call: bool,
    /// FUN_6f46f440(unit,键) 命中（键=FUN_6f5c6050(1,0,1,1)——体未逐＝
    /// e0253 未决②沿留，显式输入缺省 miss）。
    pub ability_hit: bool,
    /// FUN_6f88cb10(unit) 站（ebx≠0 门命中）。
    pub refresh_call: bool,
    /// FUN_6f898560(guard,unit) 站（主线 guard 链非空支）。
    pub guard_notify_call: bool,
    /// `or [unit+0x5c],4` 置位发生（bit4 未置∧主线 guard 链非空）。
    pub set_mark: bool,
    /// FUN_6f6608c0(unit,1) 置旗走查（置位后早出口路径）。
    pub set_flags_walk: bool,
    /// eb 支广播循环 FUN_6f635580(unit;guard,1) 站实参序（十二槽升序窗内
    /// guard 实体；本窗补录尾段——ebx≠0 门后 `cmp edi,0xc` 界）。
    pub broadcasts: Vec<i32>,
}

impl TickExecCore {
    /// 创建站登记单点（E-0336 增补（一）＋EV5 面④＋EV6 面①②⑤ C-EV6-1/2/5）：
    /// 全镜像带无条件尾站 `vt[0x8c](4,0,0)` 的 0x502 包装 `FUN_6f630f20` 恰 5 E8 站：
    /// 1. `0x6f1def2e` ∈ `FUN_6f1deef0`（`CreateUnit` 漏斗，共享 `CreateUnit`/`CreateUnitAtLoc`/
    ///    `CreateUnitByName`〔`0x6f1defd0`〕/`CreateUnitAtLocByName`〔`0x6f1defa0`〕四名）；
    /// 2. `0x6f1dd93d`（`'ngol'`）与 `0x6f1dd965`（`'ugol'`）∈ `FUN_6f1dd900`（`CreateBlightedGoldmine`）；
    /// 3. `0x6f1ddaeb` ∈ `FUN_6f1ddab0`（`CreateCorpse`，包装后立即转尸体——归死亡/造尸域）；
    /// 4. `0x6f2229ef` ∈ `FUN_6f222910`（`PlaceRandomUnit` 池抽取体）。
    ///
    /// 以上产品入口（除 `CreateCorpse` 归死亡/造尸域外）成功后同调本单点；登记载荷自
    /// [`crate::world_runtime::unit_anim::init_slk::UnitInitTable`]（[`Self::install_unit_init_table`]
    /// 宿主供给；沿留⑤接线后 `TickExecCore` 直接持有）按单位型别填充真实 SLK `init 块`
    /// （`UnitData.slk` `movetp`＋`UnitUI.slk` `walk`/`run`/`scaleBull`，仅 `unit_id` 未命中类型表时
    /// 退 `0`/`0.0f`——F5-3/E4-1；**表未安装退缺省零**＝EV6 前现状保守形，不回退既有契约）。
    /// 呈现宿主消费后再跑 `create_station`（出生→站立两站＋尾站 `vt[0x8c](4,0,0)` 截队至深 1
    /// `[stand]`）。
    ///
    /// **无尾站分流（勘正旧注记把 ByName/PlaceRandomUnit/CreateBlightedGoldmine 归入无尾站的误述）**：
    /// `FUN_6f65a140` 全镜像恰 31 E8 站（31/31 CFG 定界闭合），其余 30 站中 0 站带无条件 `(4,0,0)`
    /// （唯二异形后继＝`[10]` `'Aegm'` 条件 `(4,0,1)` 与 `[22]` `CAbilityExhume` 腐朽 `(2,0x200,1)`）；
    /// 真正直调共享体无尾站的 JASS 创建 native 为 **`RestoreUnit`**（`0x6f227d20@0x6f227d92`），
    /// 不得调本函数，走 [`Self::mark_direct_birth_station`] 直调无尾站登记。
    ///
    /// 零请求断言面（证据）：`h==0`＝共享体返 0（包装空路径 `je 0x6f630f57` 不投尾站）或串/位置/玩家/池门
    /// 拒（`FUN_6f1c2870`／`FUN_6f1d0010`／`FUN_6f1d03d0`）不建单位 ⇒ **不登记、零新增请求**。
    pub(crate) fn mark_creation_station(&mut self, h: i32) {
        if h == 0 {
            return;
        }
        let pending = match self.units.get(&h).map(|rec| rec.unit_id as u32) {
            Some(unit_id) => self
                .unit_init_table
                .as_ref()
                .map(|table| table.birth_stand_pending_for(unit_id))
                .unwrap_or_default(),
            None => crate::world_runtime::unit_attrs::UnitBirthStandPending::default(),
        };
        self.unit_attrs.mark_birth_stand_pending(h, pending);
    }

    /// 直调无尾站创建站登记单点（E-0336 增补（UANIM-EV6）面② C-EV6-2＋消费注记五沿留⑤
    /// 接线，2026-12-09 UNIT-ATTR-AEGM-W）：`RestoreUnit`（`0x6f227d20@0x6f227d92` 直调共享建
    /// 单位体 `FUN_6f65a140`，无 `FUN_6f630f20` 包装、无尾站 `vt[0x8c](4,0,0)`）专用——登记进
    /// [`crate::world_runtime::unit_attrs::UnitAttrState::direct_birth_stand_pending`] 并行队列
    /// （与包装路径 `birth_stand_pending` 分立），呈现宿主
    /// [`crate::world_runtime::unit_anim::present::UnitAnimHost::take_requests`] 消费后按
    /// `request_birth_stand(&media, true)` 施加（保持深 2 `[(0x200,0,[0]),(0,4,[4])]`、首帧
    /// `birth(0)`＝E3-2 真字节），**绝不**并入 `create_station`。载荷口径同
    /// [`Self::mark_creation_station`]（SLK 类型表按型别填真值；缺表/未命中退缺省零）。
    /// `h==0`＝共享体空路径返 0 ⇒ 不登记。
    pub(crate) fn mark_direct_birth_station(&mut self, h: i32) {
        if h == 0 {
            return;
        }
        let pending = match self.units.get(&h).map(|rec| rec.unit_id as u32) {
            Some(unit_id) => self
                .unit_init_table
                .as_ref()
                .map(|table| table.birth_stand_pending_for(unit_id))
                .unwrap_or_default(),
            None => crate::world_runtime::unit_attrs::UnitBirthStandPending::default(),
        };
        self.unit_attrs.mark_direct_birth_stand_pending(h, pending);
    }

    /// 以真实 SLK 类型表 [`crate::world_runtime::unit_anim::init_slk::UnitInitTable`] 填充 `init 块` 后登记
    /// 创建站（C-EV6-5：仅 `unit_id` 未命中类型表时退 `0`/`0.0f`）。
    pub fn mark_creation_station_from_init_table(
        &mut self,
        h: i32,
        table: &crate::world_runtime::unit_anim::init_slk::UnitInitTable,
    ) {
        if h == 0 {
            return;
        }
        let pending = self
            .units
            .get(&h)
            .map(|rec| table.birth_stand_pending_for(rec.unit_id as u32))
            .unwrap_or_default();
        self.unit_attrs.mark_birth_stand_pending(h, pending);
    }

    pub(super) fn call_units(
        &mut self,
        name: &str,
        args: &[Slot],
    ) -> Option<Result<Slot, NativeUnsupported>> {
        Some(match name {
            // IsUnitType 0x6f1e8cc0（E-0269 增补段+e0269f 十五体批：
            // unit 解析 FUN_6f1d1550→null→false）。**枚举勘误**（common.j
            // 567..591 对齐）：case2=STRUCTURE（6f66ea60：+0x5c bit16）、
            // case3=FLYING（+0x1fc&2）、case4=GROUND（&0xd）——刀3 注记
            // 「case4=STRUCTURE」笔误。落码臂=直读域七组：0 HERO（+0x33
            // ∈A..Z〔=obj_id 首字母〕∧+0x5c bit30==0）、2 STRUCTURE
            //（+0x5c bit16）、3/4 位测、9/10/14..20 分类组（表
            // 0x6f966448 九项映射+0x248 位测——dump 在档）、0x19/0x1a。
            // 结构化拒维持：1 DEAD（vt+0x13c 虚调）、5..8（攻击旗标槽
            // [+0x218] 走查）、0xb..0xd/0x15..0x18（库存/增益走查族
            // 6f470xxx——体在档，内部结构未集成）。
            "IsUnitType" => {
                let ut = args.get(1).map(|s| s.value).unwrap_or(0);
                let Some(rec) = self.units.get(&handle_arg(args, 0)) else {
                    return Some(Ok(Slot {
                        kind: slot_kind::BOOLEAN,
                        value: 0,
                    }));
                };
                // 分类映射表（0x6f966448 九项 dump：{mask@+0, unittype@+4}×9）。
                const CLASS_TABLE: [(i32, u32); 9] = [
                    (9, 0x1),
                    (10, 0x4),
                    (14, 0x2),
                    (15, 0x8),
                    (16, 0x10),
                    (17, 0x20),
                    (18, 0x40),
                    (19, 0x80),
                    (20, 0x800),
                ];
                let first_char = ((rec.unit_id as u32) >> 24) as u8;
                match ut {
                    0 => Ok(Slot {
                        kind: slot_kind::BOOLEAN,
                        value: i32::from(
                            first_char.is_ascii_uppercase()
                                && rec.flags_5c & 0x4000_0000 == 0,
                        ),
                    }),
                    2 => Ok(Slot {
                        kind: slot_kind::BOOLEAN,
                        value: i32::from(rec.flags_5c & 0x1_0000 != 0),
                    }),
                    3 => Ok(Slot {
                        kind: slot_kind::BOOLEAN,
                        value: i32::from(rec.type_flags_1fc & 2 != 0),
                    }),
                    4 => Ok(Slot {
                        kind: slot_kind::BOOLEAN,
                        value: i32::from(rec.type_flags_1fc & 0xd != 0),
                    }),
                    9 | 10 | 14..=20 => {
                        let mask = CLASS_TABLE
                            .iter()
                            .find(|(v, _)| *v == ut)
                            .map(|(_, m)| *m)
                            .unwrap_or(0);
                        Ok(Slot {
                            kind: slot_kind::BOOLEAN,
                            value: i32::from(rec.class_bits_248 & mask != 0),
                        })
                    }
                    0x19 => Ok(Slot {
                        kind: slot_kind::BOOLEAN,
                        value: i32::from(rec.field_158 > 0),
                    }),
                    0x1a => Ok(Slot {
                        kind: slot_kind::BOOLEAN,
                        value: i32::from(rec.field_15c > 0),
                    }),
                    _ => Err(unsupported(
                        name,
                        "IsUnitType 该 unittype 臂=虚调/走查族（case 1/5..8/0xb..0xd/0x15..0x18——体在档 e0269f，内部结构未集成）",
                        0x6f1e_8cc0,
                    )),
                }
            }

            // SetUnitOwner 0x6f1f7870（E-0269 补记九 包装形状＋E-0269 增补
            // （JGAP-EV）Q4 写原语 FUN_6f67b5b0 体级消费，2026-12-07 R138）：
            // unit/player 双解析门（解析失败静默 void——void 返 native 包装
            // 门）→FUN_6f67b5b0(unit, 槽字节 [player+0x30], flag, **常数 1**)。
            // 逐站转录见 [`Self::owner_transfer_6f67b5b0`]；callee 深体一律
            // 依赖接口沿留（深尾段整体沿留＝0xd01a2 记录结构承载、vt+0x10
            // post 派发体不点火）。
            "SetUnitOwner" => {
                let unit = handle_arg(args, 0);
                let Some(owner) = self.units.get(&unit).map(|r| r.owner) else {
                    return Some(Ok(null_slot()));
                };
                let Some(new_slot) = player_slot_of(handle_arg(args, 1)) else {
                    return Some(Ok(null_slot()));
                };
                let flag = args.get(2).map(|s| s.value).unwrap_or(0);
                self.owner_transfer_6f67b5b0(unit, owner, new_slot, flag, 1);
                Ok(null_slot())
            }

            // ===== E-0211 增补Y 单位面（2026-11-16 JASS 执行闭环班·刀三；
            // 体级取证 e0211y-unit-callees）+E-0253 世界成型升级 =====
            // FUN_6f1deef0（Hplayer;IRRR)Hunit：FUN_6f1fba70 计时包装→玩家解析
            // 〔FUN_6f1d03d0，ECX 折叠〕失败**返 null**（无单位无错——
            // nullgate 窗 ddef6c33 M1 互证）→无单位无请求。**续段 0x6f1def0d..0x6f1def4f**
            // （E-0336 增补（UANIM-EV5）面④：`func_end=0x6f1def0d` 是首个 `jne` 目标＝ret 截断伪影）：
            // FUN_6f0527e0(&face, 0x6fb5943c) 软浮点度→弧换算（真实朝向归一在下游
            // CPoPosBh::vt[+0x4c] FUN_6f10c720，EV6 面③勘正）→edx=unitid→**FUN_6f630f20(站 0x6f1def2e)
            // =0x502 包装**→FUN_6f1c3200→FUN_6f2651d0(unit,0) 句柄注册——产品=
            // 新单位句柄+世界单位集行（工厂内层①=E-0210 域沿留承接，
            // 产品面=宿主注入形同 tick_exec 先例）。
            "CreateUnit" => {
                let owner = player_slot_of(handle_arg(args, 0));
                let h = self.create_unit_world(
                    owner,
                    handle_arg(args, 1),
                    real_arg(args, 2),
                    real_arg(args, 3),
                    real_arg(args, 4),
                );
                self.mark_creation_station(h);
                Ok(handle_slot(h))
            }
            // FUN_6f1def50（Hplayer;IHlocation;R→Hunit）：location 解析器
            // FUN_6f1d0010→null→返 null（EAX=0 残留、零请求）→读 `[loc+0x24]=x/
            // [loc+0x28]=y`→**尾调 FUN_6f1deef0(player,unitid,&x,&y,face)=
            // CreateUnit 本体**（E-0253 §3 契约=薄包装转发；E-0336 增补（UANIM-EV5）
            // 面④「变体漏斗全闭」）⇒ 与 CreateUnit 同漏斗、同创建站请求集。
            "CreateUnitAtLoc" => {
                let loc = self.location_of(handle_arg(args, 2));
                let Some(loc) = loc else {
                    return Some(Ok(handle_slot(0)));
                };
                let owner = player_slot_of(handle_arg(args, 0));
                let h = self.create_unit_world(
                    owner,
                    handle_arg(args, 1),
                    loc.x,
                    loc.y,
                    real_arg(args, 3),
                );
                self.mark_creation_station(h);
                Ok(handle_slot(h))
            }
            // FUN_6f1f7210：FUN_6f1d1550 单位解析→FUN_6f67a770(range)。
            "SetUnitAcquireRange" => {
                if let Some(rec) = self.units.get_mut(&handle_arg(args, 0)) {
                    rec.acquire_range = Some(real_arg(args, 1));
                }
                Ok(null_slot())
            }
            // FUN_6f1f7a80：**param<4 门**（unitstate 枚举域 0..3）→解析→
            // FUN_6f67c2b0(state,value)。
            "SetUnitState" => {
                let state = handle_arg(args, 1);
                if (0..4).contains(&state) {
                    if let Some(rec) = self.units.get_mut(&handle_arg(args, 0)) {
                        rec.states.insert(state, real_arg(args, 2));
                    }
                }
                Ok(null_slot())
            }
            // FUN_6f1f65e0：解析+会话 tag 门+FUN_6f66e8f0 类型门→
            // FUN_6f67bc50(amount)——门体产品面=记录承载（类型域沿留 Y-②）。
            "SetResourceAmount" => {
                if let Some(rec) = self.units.get_mut(&handle_arg(args, 0)) {
                    rec.resource_amount = Some(handle_arg(args, 1));
                }
                Ok(null_slot())
            }
            // FUN_6f1e9080（Hunit;S)B：FUN_6f1f1900 串→单查（miss 返 0）→
            // FUN_6f1e90a0（=IssueImmediateOrderById 尾）——订单查表域=
            // E-0210 边界未建模（Y-③）：产品记录 (串 id, 恒 true)。
            "IssueImmediateOrder" => {
                let order_id = handle_arg(args, 1);
                if let Some(rec) = self.units.get_mut(&handle_arg(args, 0)) {
                    rec.immediate_orders.push((order_id, true));
                }
                Ok(Slot {
                    kind: slot_kind::INTEGER,
                    value: 1,
                })
            }

            // ——世界单位读侧族（事实面A/E-0250 位置提供者对偶）——
            // FUN_6f1e6670：[unit+0x30] dword=fourCC 单位类型 id；失败返 0。
            "GetUnitTypeId" => Ok(handle_slot(match self.units.get(&handle_arg(args, 0)) {
                Some(rec) => rec.unit_id,
                None => 0,
            })),
            // FUN_6f1e66b0/6f1e66f0（E-0250）：vt+0xb8 位置提供者→运动管理器
            // 单例→提供者 +0x70/+0x74=现行 x/y。产品＝位置读穿函数
            // （增补六 C20：提供者现位实时算，不在提供者里回退放置事实）。
            "GetUnitX" => Ok(Slot {
                kind: slot_kind::REAL,
                value: self
                    .unit_position(handle_arg(args, 0))
                    .map(|p| p[0])
                    .unwrap_or(0.0)
                    .to_bits() as i32,
            }),
            "GetUnitY" => Ok(Slot {
                kind: slot_kind::REAL,
                value: self
                    .unit_position(handle_arg(args, 0))
                    .map(|p| p[1])
                    .unwrap_or(0.0)
                    .to_bits() as i32,
            }),
            // FUN_6f1e6280（Hunit→Hlocation）：unit 解析→null→null；vt+0xb8
            // （槽46 位置提供者——E-0250 读侧同槽互证）→FUN_6f03b720→buf 拷
            // →尾调 Location(x,y)。
            "GetUnitLoc" => {
                let Some([x, y]) = self.unit_position(handle_arg(args, 0)) else {
                    return Some(Ok(handle_slot(0)));
                };
                Ok(handle_slot(self.create_location(x, y)))
            }
            // FUN_6f1e3ba0：unit 解析→null→null；vt+0xec（槽59）→owner 对象
            // →FUN_6f1c3330 句柄化（E-0245 §5 槽位→玩家句柄原语复用互证）。
            "GetOwningPlayer" => {
                let v = self
                    .units
                    .get(&handle_arg(args, 0))
                    .map(|r| PLAYER_HANDLE_BASE.wrapping_add(r.owner))
                    .unwrap_or(0);
                Ok(handle_slot(v))
            }
            // FUN_6f1e47b0：双门（+agl 五件套+6f66e8f0）→同键 GetOrAdd→
            // miss 0/[rec+0x6c] 读返——Set/Get 读写对偶闭环。产品=resource_
            // amount 读（miss=0——引擎能力记录 miss 建链读零同值面）。
            "GetResourceAmount" => Ok(handle_slot(match self.units.get(&handle_arg(args, 0)) {
                Some(rec) => rec.resource_amount.unwrap_or(0),
                None => 0,
            })),
            // FUN_6f1f2f80：unit 解析→null 静默→vt+0x84+FUN_6f676f60(1,1)。
            // **移除域写方⑨沿留=记录形**：removed 旗承载（世界单位集口径
            // =旗 false 行）；引擎移除后句柄读侧语义未逐=沿留注记。落世界
            // 账本（U-B6）不移除实例——账本=落世界时点事实，移除面只在
            // 本记录旗（写方未证不猜账本删除语义）。
            "RemoveUnit" => {
                if let Some(rec) = self.units.get_mut(&handle_arg(args, 0)) {
                    rec.removed = true;
                }
                Ok(null_slot())
            }
            // ——能力记录域（事实面A：FUN_6f46f440 GetOrAdd 同原语三用）——
            // FUN_6f1fa510（Hunit;I→bool）：解析→null→false；**已有该记录→
            // 立即返 false（不重复施加门）**；miss→添加链→返 记录创建!=0。
            "UnitAddAbility" => {
                let unit_handle = handle_arg(args, 0);
                let ability = handle_arg(args, 1);
                let Some(rec) = self.units.get_mut(&unit_handle) else {
                    return Some(Ok(Slot {
                        kind: slot_kind::BOOLEAN,
                        value: 0,
                    }));
                };
                let added = !rec.abilities.contains_key(&ability);
                if added {
                    rec.abilities.insert(ability, 0);
                }
                // E-0310 S2：同步 spell 域 CAbility 容器（单一源）。
                if added {
                    self.spell_ensure_ability(unit_handle, ability);
                }
                Ok(Slot {
                    kind: slot_kind::BOOLEAN,
                    value: i32::from(added),
                })
            }
            // FUN_6f1fafa0（Hunit;BI→bool）：解析（null→0 静默）；miss→0；
            // 命中→`[rec+0x38] += permanent?1:-1`（permanent 引用计数）返 1。
            "UnitMakeAbilityPermanent" => {
                let unit = handle_arg(args, 0);
                let ability = handle_arg(args, 2);
                let permanent = args.get(1).map(|s| s.value != 0).unwrap_or(false);
                let ok = match self.units.get_mut(&unit) {
                    Some(rec) => match rec.abilities.get_mut(&ability) {
                        Some(count) => {
                            *count += if permanent { 1 } else { -1 };
                            true
                        }
                        None => false,
                    },
                    None => false,
                };
                if ok {
                    // E-0310 S2：spell 域 `perm_38` 引用计数单源同步。
                    self.spell_make_permanent(unit, ability, permanent);
                }
                return Some(Ok(Slot {
                    kind: slot_kind::BOOLEAN,
                    value: i32::from(ok),
                }));
            }

            // FUN_6f1f8150：player 门→串解析→FUN_6f1fbb70(1) 核（AI 管理器
            // FUN_6f2877b0+脚本档 FUN_6f287680(0x104) 双门→FUN_6f895040 AI
            // 脚本装载）——AI 脚本域后置。
            "StartMeleeAI" => Err(unsupported(
                name,
                "AI 脚本装载域 FUN_6f895040 后置（双门链在档——E-0278 面⑥）",
                0x6f1f_8150,
            )),
            // FUN_6f1f2980（e0253 §5；e0278 增补（JGAP-EV）§Q6＋本窗补录）：
            // FUN_6f1d1550 解析门→null 静默 ret（零副作用零返回）→命中尾跳
            // E9 0x6f892d20＝FUN_6f893810（guard 注册）→FUN_6f6608c0(unit,0)
            // （清旗支）→尾跳 FUN_6f88e130（guard 刷新）——AI guard 域高段
            // （0x6f89*）三原语串接；深体 callee（FUN_6f6698f0/FUN_6f89ea30/
            // FUN_6f8aa520/FUN_6f88ca30/6f88cb10/6f898560/6f635580）＝依赖
            // 接口沿留（站级记录承载，OwnerTransferRecord 先例形）。
            "RecycleGuardPosition" => {
                let handle = handle_arg(args, 0);
                if self.units.contains_key(&handle) {
                    self.recycle_guard_position_6f892d20(handle);
                }
                Ok(null_slot())
            }
            // FUN_6f1f3f80（e0253 §6＋e0278 增补（JGAP-EV）§Q5＋JGAP-Q6-W
            // 本体补录全 32 条，2026-12-07 R152 真臂）：player 门 0x6f1d03d0
            // （null je 静默 void）→slot byte `[player+0x30]`→mask=
            // `1u16<<(slot&31)` movzx（16 位移位）→loc 门 0x6f1d0010（null
            // 静默）→x=[loc+0x24]/y=[loc+0x28]→0x6f02f150 域钳→
            // `FUN_6f472160(ecx=&点, edx=radius, 栈 add/mask/0)`。核链
            // [`Self` 域 blight_loc_write_6f472160 站级转录]：中心/半径 128
            // 对齐→tile 核 FUN_6f473180（**BLIGHT-W2 R160 C-B1 三分支全形
            // 消费**：esi≤1 单格 2×2／esi==2 十字盘五矩形＝定谳精确格集；
            // esi≥3 行窗表 FUN_6f231ea0 生成式沿留＝该支保持 U-M12 圆域
            // 近似〔消费注记四登记〕）→add 布防 0x4fb0000/callback
            // 0x6f472880／add==0 移除 stat 对。radius≤0→esi=0→仍走单格支
            // 2×2（R160 定谳推翻产品旧「radius≤0→零格」退化面＝U-M12 防御
            // 非原版行为）。
            "SetBlightLoc" => {
                let Some(slot) = player_slot_of(handle_arg(args, 0)) else {
                    return Some(Ok(null_slot()));
                };
                let Some(loc) = self.location_of(handle_arg(args, 1)) else {
                    return Some(Ok(null_slot()));
                };
                let radius = real_arg(args, 2);
                let add = args.get(3).map(|s| s.value != 0).unwrap_or(false);
                let (cx, cy, bounds) = {
                    let dom = self.terrain_widget.terrain.domain();
                    let (cx, cy) = dom.clamp_xy(loc.x, loc.y);
                    let bounds = crate::script_runtime::misc_ui_flow_natives::blight_bounds(&dom);
                    (cx, cy, bounds)
                };
                let rec =
                    crate::world_runtime::player_trig_geom::blight_core::blight_loc_write_6f472160(
                        slot,
                        [cx, cy],
                        radius,
                        add,
                    );
                // tile 核三分支（BLIGHT-W2 R160 C-B1）：esi=int(r'/128)；格心=
                // 0x6f1ce680(对齐中心)＝对齐坐标/128 整除（C-B3 变换核
                // origin=0/invScale=1/128 缩放形——字段值域沿留注记见
                // blight_core GridGeom）。esi≥3 行窗表 FUN_6f231ea0 生成式
                // 沿留（表内容=显式输入未取证不猜）＝该支保持 U-M12 圆域
                // 最小读法（消费注记四登记）。
                use crate::world_runtime::player_trig_geom::blight_core as bcore;
                let esi = bcore::tile_core_esi(rec.radius_aligned);
                let gcx = (rec.center_aligned[0] / 128.0) as i32;
                let gcy = (rec.center_aligned[1] / 128.0) as i32;
                let geom = bcore::GridGeom {
                    origin: [0.0, 0.0],
                    inv_scale: [1.0 / 128.0, 1.0 / 128.0],
                    wh: (i32::MAX / 4, i32::MAX / 4),
                    log2_w: 0,
                };
                let outcome = bcore::blight_tile_core_fill(
                    &geom,
                    gcx,
                    gcy,
                    esi,
                    add,
                    rec.player_mask as u16,
                    None,
                );
                let player_mask16 = rec.player_mask as u16;
                let mut cells = bcore::tile_core_outcome_cells(&outcome);
                if outcome.branch == bcore::TileBranch::RowWindow {
                    cells = crate::world_runtime::misc_ui_flow::world_aux::blight_disc_cells(
                        cx,
                        cy,
                        rec.radius_aligned,
                        Some(bounds),
                    );
                }
                // 格界钳（引擎 0x6f1ce680 出参已钳格网界、callee 再钳——产品
                // 稀疏面以寻路格网 bounds 收口，负格/界外格无可观测写）。
                let (b0, b1, b2, b3) = bounds;
                cells.retain(|&(gx, gy)| gx >= b0 && gy >= b1 && gx <= b2 && gy <= b3);
                cells.sort_unstable();
                cells.dedup();
                self.player_trig_geom.geom.blight_loc_log.push(rec);
                self.apply_blight_cells(cells.into_iter(), add, player_mask16);
                Ok(null_slot())
            }
            // FUN_6f1fa700（e0253 §3）：unit 门→位置读→FUN_6f63a040 物品
            // 创建→双门→[item+0x20]|=0x100→句柄——CItem 域深体沿留。
            "UnitAddItemById" => Err(unsupported(
                name,
                "CItem 域深体未逐（创建链在档——e0253 §3）",
                0x6f1f_a700,
            )),
            // FUN_6f1e96a0（e0253 §3+E-0278 面⑦）：FUN_6f1f1900 串查
            // （miss→0）→FUN_6f1e96c0（unit+widget 双门→vt+0x64→
            // FUN_6f1e9710 下发核）——产品记录 {串 id,目标,恒 true}（同
            // IssueImmediateOrder Y-③ 注记：查表 miss 面未建模）。
            "IssueTargetOrder" => {
                if let Some(rec) = self.units.get_mut(&handle_arg(args, 0)) {
                    rec.target_orders
                        .push((handle_arg(args, 1), handle_arg(args, 2), true));
                }
                Ok(Slot {
                    kind: slot_kind::BOOLEAN,
                    value: 1,
                })
            }
            // FUN_6f1dd900（e0253 §3 消费注记四 C-GM-1..8；E-0278 面⑦ raw 288B＋E-0336 EV6 面②
            // F2-2）：player 门（miss→0）→站① 建 'ngol'（槽 0xf）→隐藏 vt[0x84]→站② 建 'ugol'
            // （调用者槽）——两体均经 FUN_6f630f20 带尾站 (4,0,0)，返回 'ugol' 句柄；逐站转录与
            // 能力键链未决（E-0278 未决④）见 `blight_goldmine` 子模块。
            "CreateBlightedGoldmine" => Ok(handle_slot(self.create_blighted_goldmine_6f1dd900(
                handle_arg(args, 0),
                real_arg(args, 1),
                real_arg(args, 2),
                real_arg(args, 3),
            ))),
            _ => return None,
        })
    }

    /// ownership 写原语 FUN_6f67b5b0 体级转录（thiscall ECX=unit；栈参
    /// (new_slot, flag, flag3)——e0269 增补（JGAP-EV）Q4 逐站；asm 地址序
    /// 0x6f67b5b0..0x6f67babf）。①同主快路零副作用零登记（emu E6a）；跨主
    /// 走 ②–⑪ 站：门命中面与算子 delta 入 [`OwnerTransferRecord`]，callee
    /// 深体依赖接口沿留；终写 `[unit+0x58]`=新槽（emu E6b：人口对两次位级
    /// ＋终写）。
    fn owner_transfer_6f67b5b0(
        &mut self,
        unit: i32,
        old_slot: i32,
        new_slot: i32,
        flag: i32,
        flag3: i32,
    ) {
        // ① 同主快路（0x6f67b5e3 `cmp esi,edi; je 0x6f67baae` 尾 epilogue）：
        // 零副作用零登记（emu E6a：零人口调用＋[unit+0x58] 保持）。
        if new_slot == old_slot {
            return;
        }
        // ② 双解析（0x6f67b5f5–612：FUN_6f1c3200 会话→FUN_6f1c3330 旧/新槽
        // →玩家对象）。产品=槽键读面；引擎 `[edi+0x268]` 无门直引面由包装门
        // 保证非空＝注记沿留（不建 null 臂）。
        let (base_type, flags_5c, class_bits) = match self.units.get(&unit) {
            Some(r) => (r.unit_id, r.flags_5c, r.class_bits_248),
            None => return,
        };
        let (flags_20, flags_64) = match self.unit_attrs.record(unit) {
            Some(r) => (r.flags_20, r.flags_64),
            None => (0, 0),
        };
        // ⑤′ 能力记录 +0xe0 型别顶替（0x6f67b6b3–6e2：FUN_6f61be20(1,0,1,1)
        // →FUN_6f46f440→vt+0x368 门≠0→[rec+0xe0]；vt 门=依赖接口沿留，命中
        // 面=显式输入）。仅 ⑥⑦⑧ 消费顶替型（⑤ 用基型）。
        let type_override = self.owner_transfer_type_override.get(&unit).copied();
        let food_type = type_override.unwrap_or(base_type);
        let (food_made, food_used) = self
            .unit_attrs
            .type_data_of(food_type)
            .map(|t| (t.food_made, t.food_used))
            .unwrap_or((0, 0));
        // ③ USER 控制器门（0x6f67b619 `[新玩家+0x268]==0`→sete；读序同
        // GetPlayerController：players_state→session_controllers→缺省 5）。
        // FUN_6f03f7a0(unit+0x164,旗)+vt+0x98 臂=沿留。
        let attach_user_branch = self
            .map_host
            .players_state
            .get(&new_slot)
            .map(|r| r.controller)
            .or_else(|| self.map_host.session_controllers.get(&new_slot).copied())
            .unwrap_or(5)
            == 0;
        // ④ 选区支门（0x6f67b638：`[unit+0x20] bit0==0 ∧ [unit+0x5c]
        // bit0x100==0`→FUN_6f673200（ecx=0xd0004 选区事件键，edx=旧槽，栈
        // 0/1/1）→FUN_6f662bf0；否则 FUN_6f656750——两臂深体沿留）。
        let selection_reissue_branch = (flags_20 & 0x1) == 0 && (flags_5c & 0x100) == 0;
        // ⑤ 科技树对偶（0x6f67b66b–6b3：[unit+0x64] 位门两 else-if 对，
        // 基型=[unit+0x30]——bit8/bit0x10@旧主、bit1/bit2@新主；四 callee
        // FUN_6f23e630/6f249350/6f24d520/6f23ddd0 深体沿留）。
        let tech_release_bit8 = flags_64 & flags64::TECH_RELEASE_STRUCTURES != 0;
        let tech_release_bit10 = !tech_release_bit8 && flags_64 & flags64::TECH_RELEASE_ALT != 0;
        let tech_grant_bit1 = flags_64 & flags64::TECH_GRANT_STRUCTURES != 0;
        let tech_grant_bit2 = !tech_grant_bit1 && flags_64 & flags64::TECH_GRANT_ALT != 0;
        // ⑥⑦⑧ delta 面（位门→FUN_6f662900/6f662960 面；缺 type_data=0 同
        // GetUnitFoodMade/Used miss 面）。站随位必跑（delta 0 也登记）。
        let food_made_old_delta =
            (flags_64 & flags64::FOOD_MADE_OLD != 0).then_some(food_made.wrapping_neg());
        let food_used_old_delta =
            (flags_64 & flags64::FOOD_USED_OLD != 0).then_some(food_used.wrapping_neg());
        let food_used_new_delta = (flags_64 & flags64::FOOD_USED_NEW != 0).then_some(food_used);
        let food_made_new_delta = (flags_64 & flags64::FOOD_MADE_NEW != 0).then_some(food_made);
        // ⑥ 旧主 `[+0x80]` 格减＋`[+0x248]` 无符号 max 上限维护
        //（0x6f67b6e5–72f：FUN_6f039860/900 对＋cmp/jbe 门——32 位回绕）。
        if let Some(delta) = food_made_old_delta {
            let cell = self.player_food_made_cells.entry(old_slot).or_insert(0);
            *cell = cell.wrapping_add(delta);
            let new_cell = *cell;
            let cap = self.player_food_made_caps.entry(old_slot).or_insert(0);
            if (new_cell as u32) > (*cap as u32) {
                *cap = new_cell;
            }
        }
        // ⑦ 人口转移（0x6f67b732/74f：FUN_6f662960→neg→FUN_6f23dac0 面=
        // adjust_player_food_used——e0327 D4.2 同原语互证；emu E6b 位级）。
        if let Some(delta) = food_used_old_delta {
            self.adjust_player_food_used(old_slot, delta);
        }
        if let Some(delta) = food_used_new_delta {
            self.adjust_player_food_used(new_slot, delta);
        }
        // ⑧ 新主 `[+0x80]` 格加＋上限维护（0x6f67b76f–7b4，同⑥形）。
        if let Some(delta) = food_made_new_delta {
            let cell = self.player_food_made_cells.entry(new_slot).or_insert(0);
            *cell = cell.wrapping_add(delta);
            let new_cell = *cell;
            let cap = self.player_food_made_caps.entry(new_slot).or_insert(0);
            if (new_cell as u32) > (*cap as u32) {
                *cap = new_cell;
            }
        }
        // ⑨ 本机槽门（0x6f67b7b4/7bb：FUN_6f6ad4e0(unit) 沿留；
        // `[host+0x28]` u16==旧槽→[unit+0x248] bit0x10→FUN_6f67ff30(1)·
        // bit0x40→FUN_6f680380(1)——臂沿留，登记门面）。
        let local_slot_gate_hit = self.local_slot_host28 == Some(old_slot);
        let local_arm_bit10 = local_slot_gate_hit && (class_bits & 0x10 != 0);
        let local_arm_bit40 = local_slot_gate_hit && (class_bits & 0x40 != 0);
        // ⑪ 终写（0x6f67b842 `[unit+0x58]=新槽`；前站 FUN_6f66b670（flag3 门
        // =包装常数 1 恒命中，臂沿留）、后站 FUN_6f03ee00/6f03f620（+0x164
        // 双挂）、FUN_6f676620/6f6aa8e0、选区集双读+FUN_6f0528b0 f32 差+
        // FUN_6f653170（FUN_6f64d6f0/660 深体未取＝集值未钉，差不可算）、
        // FUN_6f1ccf30——全沿留）。深尾段（race 门/0x80000·0x40000 位站/
        // 0xd01a2 post/vt +0xb4·+0x194·+0x1cc 三站/尾链含 `[unit+0x5c]&~4`
        // 尾写）=整体依赖接口沿留；0xd01a2 记录结构（0x6f67ba40–ba6d）承载。
        if let Some(rec) = self.units.get_mut(&unit) {
            rec.owner = new_slot;
        }
        self.owner_transfers.push(OwnerTransferRecord {
            unit,
            old_slot,
            new_slot,
            flag,
            flag3,
            attach_user_branch,
            selection_reissue_branch,
            tech_release_bit8,
            tech_release_bit10,
            tech_grant_bit1,
            tech_grant_bit2,
            type_override,
            food_made_old_delta,
            food_made_new_delta,
            food_used_old_delta,
            food_used_new_delta,
            local_slot_gate_hit,
            local_arm_bit10,
            local_arm_bit40,
            ownership_event: OwnerChangeEvent {
                tag: 0x6fa4_bb2c,
                zero: 0,
                key: 0xd01a2,
                unit,
                old_slot,
                new_slot,
            },
        });
    }
}

// ===== E-0278 增补（JGAP-EV）§Q6 消费（2026-12-07 JGAP-Q5-W）：
// FUN_6f892d20 AI guard 域高段三原语串接（站级转录承载） =====

impl TickExecCore {
    /// `FUN_6f892d20` 三体串接（thiscall ecx=unit；§Q6 直录）：guard 注册
    /// （FUN_6f893810）→选区掩码走查 flag=0（FUN_6f6608c0 清旗支）→尾跳
    /// guard 刷新（FUN_6f88e130）。
    pub(crate) fn recycle_guard_position_6f892d20(&mut self, unit: i32) {
        self.guard_register_6f893810(unit);
        self.guard_flags_walk_6f6608c0(unit, false);
        self.guard_refresh_6f88e130(unit);
    }

    /// `FUN_6f893810` guard 域注册面（edi=unit；逐句直录）。FUN_6f044150＝
    /// 句柄活性取体（e0269 补记六；产品先例 motion_supply 同形）＝容器首取。
    pub(crate) fn guard_register_6f893810(&mut self, unit: i32) {
        // ① unit vt+0xec owner 槽 getter→FUN_6f1c3330 槽→玩家对象
        //（产品承载＝owner 槽键；玩家记录＝guard_chains 键域）。
        let owner_slot = self.units.get(&unit).map(|r| r.owner);
        // ② `[玩家+0x2d4]` 掩码对：全 1（空）→无实体；否则 FUN_6f044150
        //   首取→esi（guard 实体）。
        let chain_head = owner_slot.and_then(|slot| {
            self.guard_chains
                .get(&slot)
                .filter(|c| (c.mask_lo & c.mask_hi) != guard_bits::MASK_PAIR_EMPTY)
                .and_then(|c| c.head)
        });
        // ③ FUN_6f6698f0(unit)→ebx 单位侧实体（深体未逐＝显式输入缺省 0；
        //   emu E9a：链空支 FUN_6f6698f0 仍命中＝读面与链空分立）。
        let unit_side = self.unit_side_entities.get(&unit).copied().unwrap_or(0);
        // ④ 双实体齐（test esi∧test ebx 双门）→FUN_6f89ea30(guard,unit) 注册
        //   站——登记面=站实参（门不过=零站 None）；⑤ `[ebx+0x34]&[ebx+0x30]`
        //   ≠全 1→FUN_6f044150 首取→非 0→FUN_6f8aa520(第二实体,unit) 站。
        let guard_head = if chain_head.is_some() && unit_side != 0 {
            chain_head
        } else {
            None
        };
        let second_head = if guard_head.is_some() {
            self.unit_side_subchains
                .get(&unit)
                .filter(|c| (c.mask_lo & c.mask_hi) != guard_bits::MASK_PAIR_EMPTY)
                .and_then(|c| c.head)
        } else {
            None
        };
        self.guard_registrations.push(GuardRegistrationRecord {
            unit,
            guard_head,
            second_head,
        });
    }

    /// `FUN_6f6608c0` 选区掩码走查面（ecx=unit；栈参 flag；ret 4；§Q6＋本窗
    /// 补录直录）。能力链掩码对 `[unit+0x1e0]&[unit+0x1dc]`＝产品 abilities
    /// 键集承载（链关＝空表≡零成员零写站）；FUN_6f044150 迭代序内部读数
    /// 不可见＝键序（逐成员独立写站＝集合语义序无关）。
    pub(crate) fn guard_flags_walk_6f6608c0(&mut self, unit: i32, flag: bool) {
        let members: Vec<i32> = self
            .units
            .get(&unit)
            .map(|r| r.abilities.keys().copied().collect())
            .unwrap_or_default();
        for ab in &members {
            // `[能力+0x3c]≤0` 门（深体域沿留：缺省 0＝通过）；写站：
            // flag≠0→`or 2`＋vt+0xc8；flag=0→`and ~2`＋vt+0xc4（本窗补录）。
            if let Some(rec) = self.units.get_mut(&unit) {
                let flag_cell = rec.ability_flags_20.entry(*ab).or_insert(0);
                if flag {
                    *flag_cell |= guard_bits::ABILITY_FLAG20_SELECT;
                } else {
                    *flag_cell &= !guard_bits::ABILITY_FLAG20_SELECT;
                }
            }
        }
        self.guard_flags_walks.push(GuardFlagsWalkRecord {
            unit,
            set: flag,
            members,
        });
    }

    /// `FUN_6f88e130` guard 刷新/中立招募面（esi=unit；逐句直录＋本窗补录
    /// 尾段十二槽广播循环）。深体站（FUN_6f88ca30/6f88cb10/6f898560/6f635580）
    /// ＝登记面承载。
    pub(crate) fn guard_refresh_6f88e130(&mut self, unit: i32) {
        let mut rec = GuardRefreshRecord {
            unit,
            early_exit: None,
            neutral_recruit_call: false,
            ability_hit: false,
            refresh_call: false,
            guard_notify_call: false,
            set_mark: false,
            set_flags_walk: false,
            broadcasts: Vec::new(),
        };
        // ① esi==0 门（产品解析门已过＝防御性承载）。
        let Some(unit_rec) = self.units.get(&unit) else {
            rec.early_exit = Some(0);
            self.guard_refreshes.push(rec);
            return;
        };
        let flags_5c = unit_rec.flags_5c;
        let class_bits = unit_rec.class_bits_248;
        let owner_slot = unit_rec.owner;
        // ② `[unit+0x5c]&0x100`（死亡/移除族位）→三门早退（0x6f88e228）。
        if flags_5c & guard_bits::FLAGS_5C_DEAD_REMOVED != 0 {
            rec.early_exit = Some(1);
            self.guard_refreshes.push(rec);
            return;
        }
        // ③ vt+0x114 返值 bit0x10→三门早退（vt 槽语义未证＝显式输入缺省
        //   false＝门通过，cheat_flags 先例形）。
        if self.vt114_flag10.get(&unit).copied().unwrap_or(false) {
            rec.early_exit = Some(2);
            self.guard_refreshes.push(rec);
            return;
        }
        // ④ owner==0xc∧`[unit+0x248]` bit4==0（非 SUMMONED）→FUN_6f88ca30 站
        //（中立守卫重挂域；e0327 D4 位域互证）。
        rec.neutral_recruit_call = owner_slot == guard_bits::NEUTRAL_SLOT
            && class_bits & guard_bits::CLASS_248_SUMMONED == 0;
        // ⑤ ebx=FUN_6f46f440(unit, FUN_6f5c6050(1,0,1,1))——键体未逐＝显式
        //   输入缺省 miss；产品消费面＝abilities 查重（域先例）。
        let guard_ability_key = self.guard_ability_key;
        rec.ability_hit = match guard_ability_key {
            Some(key) => self
                .units
                .get(&unit)
                .is_some_and(|r| r.abilities.contains_key(&key)),
            None => false,
        };
        // ⑥ ebx≠0→FUN_6f88cb10(unit) 站。
        rec.refresh_call = rec.ability_hit;
        // ⑦ owner→玩家→`[玩家+0x2d4]` 掩码对≠全 1→FUN_6f044150 非零→
        //   FUN_6f898560(guard,unit) 站。
        let guard_head = self
            .guard_chains
            .get(&owner_slot)
            .filter(|c| (c.mask_lo & c.mask_hi) != guard_bits::MASK_PAIR_EMPTY)
            .and_then(|c| c.head);
        rec.guard_notify_call = guard_head.is_some();
        if let Some(_head) = guard_head {
            // ⑧ `[unit+0x5c]&4==0`→`or 4`＋FUN_6f6608c0(unit,1)→早出口
            //（0x6f88e1ea）；bit4 已置→0x6f88e226 收尾（不置位不置旗）。
            if flags_5c & guard_bits::FLAGS_5C_RECYCLE_MARK == 0 {
                if let Some(r) = self.units.get_mut(&unit) {
                    r.flags_5c |= guard_bits::FLAGS_5C_RECYCLE_MARK;
                }
                rec.set_mark = true;
                rec.set_flags_walk = true;
                self.guard_refreshes.push(rec);
                self.guard_flags_walk_6f6608c0(unit, true);
                return;
            }
            self.guard_refreshes.push(rec);
            return;
        }
        // eb 支（0x6f88e1eb）：ebx≠0→十二槽广播循环（本窗补录尾段：
        // FUN_6f1c3330 槽→玩家→掩码对≠全 1→FUN_6f044150 非 0→
        // FUN_6f635580(unit;guard,1) 广播站；`inc edi; cmp 0xc; jl` 界）。
        if rec.ability_hit {
            for slot in 0..guard_bits::PLAYER_SLOT_LOOP_END {
                let head = self
                    .guard_chains
                    .get(&slot)
                    .filter(|c| (c.mask_lo & c.mask_hi) != guard_bits::MASK_PAIR_EMPTY)
                    .and_then(|c| c.head);
                if let Some(head) = head {
                    rec.broadcasts.push(head);
                }
            }
        }
        self.guard_refreshes.push(rec);
    }
}
