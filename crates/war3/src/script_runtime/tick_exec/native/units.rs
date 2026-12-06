//! 单位创建、状态和订单 native。

use crate::jass::slot_kind;
use crate::script_runtime::stream_vm::{NativeUnsupported, Slot};

use super::super::PLAYER_HANDLE_BASE;
use super::{
    handle_arg, handle_slot, null_slot, player_slot_of, real_arg, unsupported, TickExecCore,
};

impl TickExecCore {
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

            // SetUnitOwner 0x6f1f7870（E-0269 补记九 体级）：unit/player
            // 双解析门→FUN_6f67b5b0([player+0x30]=槽字节, flag, 1)——写
            // 原语体未逐（生效条件未证）=结构化拒（禁猜 owner 写效果）。
            "SetUnitOwner" => Err(unsupported(
                name,
                "ownership 写原语 FUN_6f67b5b0 体未逐（双解析门+槽字节实参形状在档——e0269 补记九）",
                0x6f1f_7870,
            )),

            // ===== E-0211 增补Y 单位面（2026-11-16 JASS 执行闭环班·刀三；
            // 体级取证 e0211y-unit-callees）+E-0253 世界成型升级 =====
            // FUN_6f1deef0（Hplayer;IRRR)Hunit：FUN_6f1fba70 门→玩家解析
            // 〔FUN_6f1d03d0，ECX 折叠〕失败**返 null**（无单位无错——
            // nullgate 窗 ddef6c33 M1 互证）→FUN_6f0527e0(fourCC 键)→工厂
            // FUN_6f630f20(x,y,face)→FUN_6f2651d0(unit,0) 句柄注册——产品=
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
                // 出生→站立创建站登记（E-0336 增补（一）：CreateUnit native→工厂 FUN_6f630f20@0x6f630f36 经共享
                // 建单位体 FUN_6f65a140 ⇒ 初始化体尾段站 0x6f66ceb9＝出生→站立(record,1,1)；同体初始化写入随
                // 登记携带——init 块/移动记录产品无承载＝缺省零登记，真值＝UANIM-EV4/运行期沿留）。
                // 其余创建入口（CreateUnitAtLoc/CreateBlightedGoldmine/CreateUnitByName/
                // CreateUnitAtLocByName/RestoreUnit/PlaceRandomUnit/units.doo 放置/训练完成/造尸）的
                // FUN_6f65a140 30 方逐一归属＝UANIM-EV4，不接（见 e0336.md 消费注记二）。
                if h != 0 {
                    self.unit_attrs.mark_birth_stand_pending(
                        h,
                        crate::world_runtime::unit_attrs::UnitBirthStandPending::default(),
                    );
                }
                Ok(handle_slot(h))
            }
            // FUN_6f1def50（Hplayer;IHlocation;R→Hunit）：location 解析器
            // FUN_6f1d0010→null→返 null（EAX=0 残留）→读 `[loc+0x24]=x/
            // [loc+0x28]=y`→**尾调 FUN_6f1deef0(player,unitid,&x,&y,face)=
            // CreateUnit 本体**（E-0253 §3 契约=薄包装转发）。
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
                drop(rec);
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
            // FUN_6f1f2980（e0253 §5）：unit 门→FUN_6f892d20=真体非桩
            // （FUN_6f893810+FUN_6f6608c0(0)+FUN_6f88e130——AI guard 域
            // 6f89* 高段）——AI 域后置。
            "RecycleGuardPosition" => Err(unsupported(
                name,
                "AI guard 域 FUN_6f892d20 三调用体未逐（E-0278 面⑥）",
                0x6f1f_2980,
            )),
            // FUN_6f1f3f80（e0253 §6）：player+loc 双门→slot byte→
            // FUN_6f472160 写方（softfloat 坐标对+FUN_6f473180 blight tile
            // 核+FUN_6f02f3c0 事件布防 0x4fb0000）——blight 地形域深体。
            "SetBlightLoc" => Err(unsupported(
                name,
                "blight 地形写方 FUN_6f473160/6f473180 域未逐（E-0278 面⑦）",
                0x6f1f_3f80,
            )),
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
            // FUN_6f1dd900（e0253 §3+E-0278 面⑦ 288B 字节）：player 门
            // （miss→0）→缺省朝向 DAT_6fb5943c（0.01746 rad）→**mov edx,
            // 0x6E676F6C='ngol' fourCC**（e0253「四CC 形吞」收口）→工厂
            // FUN_6f630f20 族（CreateUnit 同体）→vt+0x84 槽→能力记录链
            // FUN_6f4b88a0(0,0,1,1)+FUN_6f46f440（fourCC 仍形吞=未决④）+
            // FUN_6f4c7090 施加→句柄。产品=CreateUnit 记录面（缺省朝向
            // 装载形与能力链不建模=注记）。
            "CreateBlightedGoldmine" => {
                let owner = player_slot_of(handle_arg(args, 0));
                let h = self.create_unit_world(
                    owner,
                    0x6E676F6C_i32,
                    real_arg(args, 1),
                    real_arg(args, 2),
                    real_arg(args, 3),
                );
                Ok(handle_slot(h))
            }
            _ => return None,
        })
    }
}
