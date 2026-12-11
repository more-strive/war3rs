//! 玩家属性、资源、联盟和科技查询的 native。

use crate::jass::slot_kind;
use crate::script_runtime::stream_vm::{NativeUnsupported, Slot};
use crate::script_runtime::tick_exec::FireStation;
use crate::script_runtime::trigger_events::{self, DispatchOutcome, EvalInput};

use super::super::{TriggerJournalOp, PLAYER_HANDLE_BASE};
use super::{handle_arg, handle_slot, null_slot, player_slot_of, TickExecCore};

/// `RemovePlayer` 臂内 fire 站（VM 在场——条件叶经续体通道同步调码，E-0211 增补Z
/// U1）：收尾＝容器 +0x270=2（6f24bee0 主支末步——在全部目标的 fire 之后）。
#[derive(Debug)]
pub(crate) struct PlayerResultStation {
    slot: i32,
}

impl FireStation for PlayerResultStation {
    fn name(&self) -> &str {
        "RemovePlayer"
    }

    fn anchor(&self) -> u32 {
        0x6f1f_2db0
    }

    fn finish(self: Box<Self>, core: &mut TickExecCore) -> Result<Slot, NativeUnsupported> {
        core.map_host.slot_states.insert(self.slot, 2);
        Ok(null_slot())
    }
}

impl TickExecCore {
    pub(super) fn call_players(
        &mut self,
        name: &str,
        args: &[Slot],
    ) -> Option<Result<Slot, NativeUnsupported>> {
        Some(match name {
            // IsPlayerObserver 0x6f1e8170（E-0253 未决⑯收口/E-0269 增补段
            // asm）：player 解析 FUN_6f1d03d0→null→false→[player+0xf0] 嵌入
            // IntMiini kind 读（FUN_6f039860）。产品=观察者标志显式输入
            // 缺省 false（IntMini 运行期挂接=未决①同族）。
            "IsPlayerObserver" => {
                let v = match player_slot_of(handle_arg(args, 0)) {
                    Some(slot) => self.player_observers.get(&slot).copied().unwrap_or(false),
                    None => false,
                };
                Ok(Slot {
                    kind: slot_kind::BOOLEAN,
                    value: i32::from(v),
                })
            }

            // GetPlayerName 0x6f1e3d40（E-0269 补记八 字节 48B）：player
            // 解析门（FUN_6f1d03d0）→null→**返 0**（EAX 残留直证）；命中
            // →串 getter 链尾调（6f1ea930/6f1ea4x 体未逐）。名字域＝
            // `[player+0x24]` RCString（E-0327 A5 写侧 SetPlayerName
            // 0x6f1f6240→0x6f051310(player+0x24, name) 钉位）——产品=同字段
            // 读写对：读 [`Self::player_names`]；缺席=null 串 id 0（引擎会话
            // 初始化名字链未证——未决项，任务记录登记）。
            "GetPlayerName" => match player_slot_of(handle_arg(args, 0)) {
                None => Ok(Slot {
                    kind: slot_kind::INTEGER,
                    value: 0,
                }),
                Some(slot) => {
                    let id = self.player_names.get(&slot).copied().unwrap_or(0);
                    Ok(Slot {
                        kind: slot_kind::STRING,
                        value: id,
                    })
                }
            },

            // SetPlayerName 0x6f1f6240（E-0327 A5）：0x6f051310(player+0x24,
            // name)＝RCString 赋 `[player+0x24]`——产品=槽→实参串 id 原样
            // （与 map_host `name_id` 同型先例；native 无返回值）。
            "SetPlayerName" => {
                if let Some(slot) = player_slot_of(handle_arg(args, 0)) {
                    let id = args.get(1).map(|s| s.value).unwrap_or(0);
                    self.player_names.insert(slot, id);
                }
                Ok(null_slot())
            }

            // FUN_6f1f1e70：`mov ecx,[host]; push index; call FUN_6f1c3330`
            // （=`*(host+0x58+index*4)` 槽表读，无门）→FUN_6f1c3200（句柄表
            // 惰建 getter）→FUN_6f2651d0(obj,0) **幂等**注册（同对象返既有
            // 句柄——体级钉定）。产品=PLAYER_HANDLE_BASE+index 稳定句柄。
            // RemovePlayer(player, result)（FUN_6f1f2db0——E-0266 §2a：解析→
            // 失败静默→FUN_6f24bee0(result)；纯 JASS 通道唯一入口〔唯一
            // caller=注册带〕）。6f24bee0 主支（容器+0x270==1 PLAYING）：
            // 结果码落 PLAYER_STATE_GAME_RESULT=0 子格（容器+0x0 经 state
            // 原语）+布尔格 FUN_6f24cf30(result!=0)（+0xf0）+fire
            // {1→0x8020d,2→0x8020e}（源玩家绑定门）+出站命令广播（net
            // 面=journal）+容器+0x270=2；else 支：读格非零双检→清格。
            "RemovePlayer" => {
                let Some(slot) = player_slot_of(handle_arg(args, 0)) else {
                    return Some(Ok(null_slot())); // 解析失败静默（asm 直证）
                };
                let result = handle_arg(args, 1);
                self.journal_push(TriggerJournalOp::PlayerResultEmitted { slot, result });
                if self.map_host.slot_states.get(&slot).copied().unwrap_or(0) == 1 {
                    self.player_states.insert((slot, 0), result);
                    self.verdict_cells.insert(slot, result != 0);
                    let key = match result {
                        1 => Some(trigger_events::KEY_PLAYER_DEFEAT),
                        2 => Some(trigger_events::KEY_PLAYER_VICTORY),
                        _ => None, // NEUTRAL(3)/TIE(0)=零 fire（§3 fire 键集）
                    };
                    if let Some(key) = key {
                        self.journal_push(TriggerJournalOp::PlayerResultFireCore { key, slot });
                        let targets: Vec<i32> = self
                            .registry
                            .registered_for_player(key, slot)
                            .iter()
                            .map(|r| r.trigger)
                            .collect();
                        if self.vm_attended() {
                            // 臂内（VM 在场）：目标环走续体帧——带叶条件的触发器
                            // 条件函数同步调码、真则动作在 0x15 尾执行（槽 2 窗口＝
                            // 目标触发器）；站收尾在帧内（E-0211 增补Z U1 闭合）。
                            return Some(
                                self.fire_start_in_arm(
                                    Box::new(PlayerResultStation { slot }),
                                    targets.into_iter().map(|t| (t, key)).collect(),
                                )
                                .map(|_| null_slot()),
                            );
                        }
                        for t in targets {
                            let outcome = trigger_events::dispatch(
                                &mut self.host,
                                t,
                                key,
                                true,
                                EvalInput::Real,
                            );
                            self.journal_push(TriggerJournalOp::Dispatched {
                                trigger: t,
                                key,
                                outcome: outcome.clone(),
                            });
                            if let DispatchOutcome::Fired(r) = &outcome {
                                if r.eval_passed {
                                    // 入队（引擎=同步 fire→动作环 FUN_6f27a5e0
                                    // =TriggerExecute 嵌套协议同形；产品面=pending
                                    // 0x15 尾排空，fire ring 归泵不混）。
                                    self.host.enqueue_nested_actions(t);
                                }
                            }
                        }
                    }
                    self.map_host.slot_states.insert(slot, 2);
                } else if self.verdict_cell(slot) {
                    self.verdict_cells.insert(slot, false);
                    self.journal_push(TriggerJournalOp::PlayerResultCleared { slot });
                }
                Ok(null_slot())
            }

            // FUN_6f1f60d0：obj+0x264 = color。
            "SetPlayerColor" => {
                if let Some(slot) = player_slot_of(handle_arg(args, 0)) {
                    self.map_host.players_state.entry(slot).or_default().color =
                        handle_arg(args, 1);
                }
                Ok(null_slot())
            }
            // FUN_6f1f60f0：obj+0x268 = control；尾调 FUN_6f24d8a0（会话
            // +0x20 bit1 聚合——掩码源 FUN_6f039860/6f215590 未取 W-② 沿留）。
            "SetPlayerController" => {
                if let Some(slot) = player_slot_of(handle_arg(args, 0)) {
                    self.map_host
                        .players_state
                        .entry(slot)
                        .or_default()
                        .controller = handle_arg(args, 1);
                }
                Ok(null_slot())
            }
            // FUN_6f1f62a0：obj+0x25c = (old^new)&0x40 ^ new——bit6（=
            // RACE_PREF_USER_SELECTABLE 64）取旧值保留，余位=新值。
            "SetPlayerRacePreference" => {
                if let Some(slot) = player_slot_of(handle_arg(args, 0)) {
                    let new = handle_arg(args, 1) as u32;
                    let rec = self.map_host.players_state.entry(slot).or_default();
                    rec.race_flags = (rec.race_flags ^ new) & 0x40 ^ new;
                }
                Ok(null_slot())
            }
            // FUN_6f1f62d0：+0x25c bit6 独占写（真→|=0x40 / 假→&=!0x40）。
            "SetPlayerRaceSelectable" => {
                if let Some(slot) = player_slot_of(handle_arg(args, 0)) {
                    let rec = self.map_host.players_state.entry(slot).or_default();
                    if args.get(1).map(|s| s.value != 0).unwrap_or(false) {
                        rec.race_flags |= 0x40;
                    } else {
                        rec.race_flags &= !0x40;
                    }
                }
                Ok(null_slot())
            }
            // FUN_6f1f63e0：FUN_6f1bf6b0(team, obj+0x30 槽字节)——队伍成员
            // 登记容器体沿留 W-③，产品=记录面。
            "SetPlayerTeam" => {
                if let Some(slot) = player_slot_of(handle_arg(args, 0)) {
                    self.map_host.players_state.entry(slot).or_default().team =
                        Some(handle_arg(args, 1));
                }
                Ok(null_slot())
            }

            // FUN_6f1e3d20：读 obj+0x30 槽字节（解析失败返 0）。
            "GetPlayerId" => Ok(Slot {
                kind: slot_kind::INTEGER,
                value: player_slot_of(handle_arg(args, 0)).unwrap_or(0),
            }),

            // ===== E-0245 InitBlizzard 四族容器（联盟/槽状态/Rect/Force+
            // Filter/科技/四读侧；界外依赖=登记不实现——e0245.md §9）=====
            // FUN_6f1f6030（assembly 消歧）：源/目标玩家 FUN_6f1d03d0 双解析
            // （任一失败**静默返**）→flag==0 清位支 FUN_6f226de0 / ≠0 置位支
            // FUN_6f209b80——共用写原语 FUN_6f039900(mask|bit / mask&~bit)。
            // 写域=[源玩家+0x38 域根]+0x38+type·0x10 CAgentPtr 单元→对象
            // **+0x78 位掩码**（bit=目标玩家槽）。type∈{5,9} 追加两侧聚合
            // 重建+type∈{0,6,7} 分支特例（通知/UI/游戏结果/共享反查支=界外
            // 依赖接口未闭合，登记不实现）；无 type 值域门（无界如实）。
            "SetPlayerAlliance" => {
                let (Some(src), Some(dst)) = (
                    player_slot_of(handle_arg(args, 0)),
                    player_slot_of(handle_arg(args, 1)),
                ) else {
                    return Some(Ok(null_slot()));
                };
                let which = handle_arg(args, 2);
                let set = args.get(3).map(|s| s.value != 0).unwrap_or(false);
                let bit = 1u32 << (dst & 31);
                let mask = self.alliances.entry((src, which)).or_insert(0);
                *mask = if set { *mask | bit } else { *mask & !bit };
                Ok(null_slot())
            }
            // FUN_6f1e3c50（联盟域布局定谳体）：双解析（失败返 false）→
            // per-type 单元对象+0x78 掩码测位（NEG/SBB/NEG 归一 0/1）。
            "GetPlayerAlliance" => {
                let v = match (
                    player_slot_of(handle_arg(args, 0)),
                    player_slot_of(handle_arg(args, 1)),
                ) {
                    (Some(src), Some(dst)) => {
                        (self.alliance_mask(src, handle_arg(args, 2)) & (1u32 << (dst & 31))) != 0
                    }
                    _ => false,
                };
                Ok(Slot {
                    kind: slot_kind::BOOLEAN,
                    value: v as i32,
                })
            }
            // FUN_6f1f6320（assembly 定谳）：解析门（失败静默）+**param_2<0x1a
            // （26）值域门**（门外无写）→{0xf,0x10}=GOLD/LUMBER_GATHERED 值×10
            // （汇编写死两支同乘）→FUN_6f1cbea0(state,value)：{1,2}=GOLD/
            // LUMBER 再×10 且>10⁷ 钳 10⁷→写 +0x78 值槽（state 代理寻址
            // 实参形 Ghidra 吞=未决③，产品=值表）。
            "SetPlayerState" => {
                if let Some(slot) = player_slot_of(handle_arg(args, 0)) {
                    let state = handle_arg(args, 1);
                    if (0..0x1a).contains(&state) {
                        let mut v = handle_arg(args, 2)
                            .wrapping_mul(if state == 0xf || state == 0x10 { 10 } else { 1 });
                        if (1..=2).contains(&state) {
                            v = v.wrapping_mul(10);
                            if v > 10_000_000 {
                                v = 10_000_000;
                            }
                        }
                        self.player_states.insert((slot, state), v);
                    }
                }
                Ok(null_slot())
            }
            // FUN_6f1e3fe0：解析→**[player+0x270] dword 原样返回**；失败返
            // 0（=PLAYER_SLOT_STATE_EMPTY）。写方=会话/大厅域沿留（未决④）
            // ——显式输入，缺省空槽 EMPTY。
            "GetPlayerSlotState" => {
                let v = match player_slot_of(handle_arg(args, 0)) {
                    Some(slot) => self.map_host.slot_states.get(&slot).copied().unwrap_or(0),
                    None => 0,
                };
                Ok(handle_slot(v))
            }
            // FUN_6f1e3cc0：解析→**[player+0x268] dword**；**失败返 5**
            // （=MAP_CONTROL_NONE——common.j 值域闭环互证）。读序=config 带
            // SetPlayerController 写域记录优先（后写覆盖会话注入），次=
            // session_controllers 注入面，缺省 5（对象初值未证④——注记
            // 近似取解析失败返面同值）。
            "GetPlayerController" => {
                let v = match player_slot_of(handle_arg(args, 0)) {
                    Some(slot) => self
                        .map_host
                        .players_state
                        .get(&slot)
                        .map(|r| r.controller)
                        .or_else(|| self.map_host.session_controllers.get(&slot).copied())
                        .unwrap_or(5),
                    None => 5,
                };
                Ok(handle_slot(v))
            }

            // FUN_6f1e4200：解析门→FUN_6f215f40(techId,flags)=E-0229 objdb
            // 域依赖接口（体未取）→返回 **等级阈 1≤level**（param_3=(具体
            // only?0:8)|0x10）。等级查询域=显式注入面（缺省零科技——main
            // 期 level 0→false）。
            "GetPlayerTechResearched" => {
                let v = match player_slot_of(handle_arg(args, 0)) {
                    Some(slot) => {
                        let tech = handle_arg(args, 1);
                        let level = self.tech_levels.get(&(slot, tech)).copied().unwrap_or(0);
                        1 <= level
                    }
                    None => false,
                };
                Ok(Slot {
                    kind: slot_kind::BOOLEAN,
                    value: v as i32,
                })
            }
            // FUN_6f1f6410：解析门→FUN_6f211930(techId,1)=per-tech 记录
            // GetOrAdd（fourCC 哈希=E-0229 族互证；miss 建链=objdb/网域
            // 依赖界外）→**[记录+0x18]=max**；尾 CGameUI 门→FUN_6f354fc0
            // （UI 刷新=界外依赖注记）。
            "SetPlayerTechMaxAllowed" => {
                if let Some(slot) = player_slot_of(handle_arg(args, 0)) {
                    self.tech_max_allowed
                        .insert((slot, handle_arg(args, 1)), handle_arg(args, 2));
                }
                Ok(null_slot())
            }
            // FUN_6f1f3e60/3e70：单 callee 转发（FUN_6f412550/6f4125a0——
            // 物品栏/库存槽布局域体未取=依赖接口；产品=记录形）。
            "SetAllItemTypeSlots" => {
                self.map_host.item_type_slots = Some(handle_arg(args, 0));
                Ok(null_slot())
            }
            "SetAllUnitTypeSlots" => {
                self.map_host.unit_type_slots = Some(handle_arg(args, 0));
                Ok(null_slot())
            }

            // ——资源域读写对偶（事实面B：playerstate 值域门 <0x1a=26 与
            // SetPlayerState 同门；×10 存储约定三站：写×10〔E-0245 §6〕/
            // 读÷10/事件阈÷10 装配）——
            // FUN_6f1e4080：解析→param_2>0x19→0→FUN_6f039860 读→÷10 折算：
            // state∈{1,2}（GOLD/LUMBER）∨{0xf,0x10}（GOLD/LUMBER_GATHERED）→
            // 值÷10；其余恒等。产品=player_states 值表读（miss=0——引擎
            // +0x78 值槽未写读面）。未决③ state 代理寻址 Ghidra 吞=沿引。
            "GetPlayerState" => {
                let slot = player_slot_of(handle_arg(args, 0));
                let state = handle_arg(args, 1);
                if slot.is_none() || !(0..0x1a).contains(&state) {
                    return Some(Ok(Slot {
                        kind: slot_kind::INTEGER,
                        value: 0,
                    }));
                }
                let raw = self
                    .player_states
                    .get(&(slot.expect("守内"), state))
                    .copied()
                    .unwrap_or(0);
                let v = if (1..=2).contains(&state) || (0xf..=0x10).contains(&state) {
                    raw / 10
                } else {
                    raw
                };
                Ok(Slot {
                    kind: slot_kind::INTEGER,
                    value: v,
                })
            }
            // ——玩家杂读（事实面D）——
            // FUN_6f1e1500：player 解析→null→0；[player+0x26c] dword
            // （aidifficulty 读侧；写方沿留=显式输入）。
            "GetAIDifficulty" => {
                let v = match player_slot_of(handle_arg(args, 0)) {
                    Some(slot) => self
                        .map_host
                        .ai_difficulties
                        .get(&slot)
                        .copied()
                        .unwrap_or(0),
                    None => 0,
                };
                Ok(Slot {
                    kind: slot_kind::INTEGER,
                    value: v,
                })
            }
            // FUN_6f1e3d70：解析→null→**1（缺省 RACE_HUMAN 非零缺省）**；
            // [player+0x260] dword=显式注入面（会话写方沿留，缺省 0 注记）。
            "GetPlayerRace" => {
                let v = match player_slot_of(handle_arg(args, 0)) {
                    Some(slot) => self.map_host.races.get(&slot).copied().unwrap_or(0),
                    None => 1,
                };
                Ok(handle_slot(v))
            }
            // FUN_6f1e3150：host 门→FUN_6f30e990→**word[host+0x2a]**→尾段
            // 句柄化（FUN_6f1c3330 形）。产品=Player(local_slot)（缺省 0；
            // ⑮ +0x28/+0x2a 双 word 张力沿引=归属窗核）。
            "GetLocalPlayer" => Ok(handle_slot(
                PLAYER_HANDLE_BASE.wrapping_add(self.map_host.local_slot.unwrap_or(0)),
            )),

            // FUN_6f1e41c0：解析门→min(FUN_6f6ad2e0 全局上限, FUN_6f2486e0
            // 记录值)——**核未逐沿留**：产品=tech_max_allowed 记录值读
            // （miss=0；全局上限折叠未建模=沿留注记，E-0253 §9 #4）。
            "GetPlayerTechMaxAllowed" => {
                let v = match player_slot_of(handle_arg(args, 0)) {
                    Some(slot) => self
                        .tech_max_allowed
                        .get(&(slot, handle_arg(args, 1)))
                        .copied()
                        .unwrap_or(0),
                    None => 0,
                };
                Ok(handle_slot(v))
            }

            // FUN_6f1df100：player 门（FUN_6f1d03d0）+force 门
            // （FUN_6f1cf750——E-0245 同体）→FUN_6f039860() 掩码（E-0263
            // 同体算子取）→FUN_6f241240(flag,掩码) 核：flag≠0→
            // [player+0x328]=掩码+stat 广播对；flag==0→[player+0x328]=0+
            // 视野恢复（FUN_6f511f30 域沿留）。产品=暴露掩码域记录。
            "CripplePlayer" => {
                if let (Some(slot), Some(force)) = (
                    player_slot_of(handle_arg(args, 0)),
                    self.forces.get(&handle_arg(args, 1)),
                ) {
                    let mask = if handle_arg(args, 2) != 0 {
                        (force.mask & 0xffff) as u16
                    } else {
                        0
                    };
                    self.player_cripple_masks.insert(slot, mask);
                }
                Ok(null_slot())
            }

            // FUN_6f1e40e0：player 门∧[player+0x2d0]≠0 计数器容器门→
            // FUN_6f215f20(flag)=[容器+0x58]+(flag?[容器+0x54]:0)。计数器
            // 写方未证（未决③）=结构化拒（禁从 EntityStore 派生发明计数口径）。
            // FUN_6f1e40e0：player 门∧[player+0x2d0] CTechTree 门→
            // FUN_6f215f20(flag)=[树+0x58]+(flag?[树+0x54]:0)（R10 计数
            // 器写方四体已闭——E-0278 增补二）。产品=科技树计数域真读；
            // 分类器（配置键读 +0xb4）与生灭接线未转录=显式注入域（缺树
            // =门不过返 0——与引擎空树同面）。
            "GetPlayerStructureCount" => {
                let v = match player_slot_of(handle_arg(args, 0)) {
                    Some(slot) => match self.tech_trees.get(&slot) {
                        Some(tree) => {
                            let done = tree.done_structures;
                            let queued = if handle_arg(args, 1) != 0 {
                                tree.queued_structures
                            } else {
                                0
                            };
                            done + queued
                        }
                        None => 0,
                    },
                    None => 0,
                };
                Ok(Slot {
                    kind: slot_kind::INTEGER,
                    value: v,
                })
            }
            // FUN_6f1e4230（E-0278 面⑥+E-0278m asm）：player 门→
            // [ctx+0x2d0] 树门→host DAT 门（产品=会话装载恒开面注记）→
            // 串 id 解析→FUN_6f1c2870 名查（objdb 快照 U-D1 未集=
            // typed_unit_names 显式供给；miss→0）→旗装配 param_3?0x16:
            // 0x10（param_4→|8）→FUN_6f215f40 递归计数（旗选域/bit5 停/
            // bit3 第二族+旗|2——见 typed_unit_count）。
            "GetPlayerTypedUnitCount" => {
                let v = match player_slot_of(handle_arg(args, 0)) {
                    Some(slot) if self.tech_trees.contains_key(&slot) => {
                        let text = self
                            .literal_strings
                            .get(handle_arg(args, 1) as usize)
                            .cloned();
                        match text
                            .as_deref()
                            .and_then(|n| self.typed_unit_names.get(n).copied())
                        {
                            Some(fourcc) => {
                                let mut flags = if handle_arg(args, 2) != 0 { 0x16 } else { 0x10 };
                                if handle_arg(args, 3) != 0 {
                                    flags |= 8;
                                }
                                self.typed_unit_count(slot, fourcc, flags)
                            }
                            None => 0,
                        }
                    }
                    _ => 0,
                };
                Ok(Slot {
                    kind: slot_kind::INTEGER,
                    value: v,
                })
            }
            _ => return None,
        })
    }
}
