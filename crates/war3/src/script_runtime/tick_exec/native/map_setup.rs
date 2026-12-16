//! 地图设置、玩家槽和起始位置的 native。

use crate::jass::slot_kind;
use crate::script_runtime::stream_vm::{NativeUnsupported, Slot};

use super::super::{StartLocationRecord, PLAYER_HANDLE_BASE};
use super::{handle_arg, handle_slot, null_slot, player_slot_of, real_arg, TickExecCore};

impl TickExecCore {
    pub(super) fn call_map_setup(
        &mut self,
        name: &str,
        args: &[Slot],
    ) -> Option<Result<Slot, NativeUnsupported>> {
        Some(match name {
            // ===== E-0211 增补V：config/main 体面（宿主单例+呈现域记录） =====
            // FUN_6f1f5f20：ECX=串 id→FUN_6f1fba20 解析链→地图信息对象
            // （[host+0x30]）+0x4 经 FUN_6f051310 RCString 引用赋值。产品=
            // 实参串 id 原样（TRIGSTR/wts 解析链归 mapload 窗——锚注记）。
            "SetMapName" => {
                self.map_host.name_id = Some(handle_arg(args, 0));
                Ok(null_slot())
            }
            // FUN_6f1f5e90 同形双体：+0x10（Description 字段 setter）。
            "SetMapDescription" => {
                self.map_host.description_id = Some(handle_arg(args, 0));
                Ok(null_slot())
            }
            // FUN_6f1f64a0：`mov eax,[0x6fbe4238]; mov [eax+0x44],ecx`
            // ——host+0x44 dword 直写（24B 字节消歧）。
            "SetPlayers" => {
                self.map_host.players = Some(handle_arg(args, 0));
                Ok(null_slot())
            }
            // FUN_6f1f6b70：`mov ecx,[host]; lea ecx,[ecx+0x98];
            // call FUN_6f1cbb20(param)`——队伍数组重定尺寸器（增=清零新
            // 槽/减=逐槽析构，终途 this[1]=param）。产品=计数承载。
            "SetTeams" => {
                self.map_host.teams = Some(handle_arg(args, 0));
                Ok(null_slot())
            }
            // FUN_6f1f56a0：`mov al,[ebp+8]; mov [ecx+0x48],al`——地图
            // 信息对象+0x48 **byte** 写（低 8 位承载）。
            "SetGamePlacement" => {
                self.map_host.placement = Some(handle_arg(args, 0) & 0xff);
                Ok(null_slot())
            }
            // FUN_6f1df300→FUN_6f1cd480（host thiscall）：记录基=host+
            // index*0x2c；x@+0xac/y@+0xb0（间接读 real 位型）、旗@+0xd0=1。
            // 无界检查如实（引擎越界=域外原始写 UB；产品=BTreeMap 任意 index）。
            "DefineStartLocation" => {
                let index = handle_arg(args, 0);
                self.map_host.start_locations.insert(
                    index,
                    StartLocationRecord {
                        x: real_arg(args, 1),
                        y: real_arg(args, 2),
                        defined: true,
                        ..StartLocationRecord::default()
                    },
                );
                Ok(null_slot())
            }

            "Player" => Ok(handle_slot(
                PLAYER_HANDLE_BASE.wrapping_add(handle_arg(args, 0)),
            )),
            // ===== E-0211 增补W config 路径十名（2026-11-16 JASS 执行闭环
            // 班；体级取证 e0211w-cfgpath-callees.txt；公共前缀=FUN_6f1d03d0
            // 玩家句柄解析器——解析失败静默 no-op，产品=玩家句柄域判别）=====
            // FUN_6f1f6300：解析→obj+0x274 = startLocIndex。
            "SetPlayerStartLocation" => {
                if let Some(slot) = player_slot_of(handle_arg(args, 0)) {
                    self.map_host
                        .players_state
                        .entry(slot)
                        .or_default()
                        .assign_start_location(handle_arg(args, 1));
                }
                Ok(null_slot())
            }

            // FUN_6f1e2790（Ghidra 未分析体——字节直读定谳）：host+0x30 地图
            // 信息对象+0x34 清 bit3（GAME_TYPE_BLIZ=8）。+0x34 写方=map load
            // 域未取 W-①——显式输入缺省 0。
            "GetGameTypeSelected" => Ok(handle_slot(
                self.map_host.game_type_selected.unwrap_or(0) & !0x8,
            )),
            // FUN_6f1f6b40：门=host≠0 ∧ which<0xc ∧ count<0xc →FUN_6f1cbf10
            // →FUN_6f1cb550 重定尺寸（容器沿留 W-③——计数承载+数组同步）。
            "SetStartLocPrioCount" => {
                let (which, count) = (handle_arg(args, 0), handle_arg(args, 1));
                if (0..0xc).contains(&which) && (0..0xc).contains(&count) {
                    let rec = self.map_host.start_locations.entry(which).or_default();
                    rec.prio_count = Some(count);
                    rec.prio.resize(count as usize, (0, 0));
                }
                Ok(null_slot())
            }
            // FUN_6f1f6b00→FUN_6f1cbf30：门=which<0xc ∧ index<0xc ∧ other<0xc
            // ∧ prio<3；entry=[rec+0xbc]+index*8={other, prio}（原生数组越
            // 界写形态=容量外写由 Count 先行保证，产品=Vec 索引安全承载）。
            "SetStartLocPrio" => {
                let (which, index, other, prio) = (
                    handle_arg(args, 0),
                    handle_arg(args, 1),
                    handle_arg(args, 2),
                    handle_arg(args, 3),
                );
                if (0..0xc).contains(&which)
                    && (0..0xc).contains(&index)
                    && (0..0xc).contains(&other)
                    && (0..3).contains(&prio)
                {
                    let rec = self.map_host.start_locations.entry(which).or_default();
                    if rec.prio.len() <= index as usize {
                        rec.prio.resize(index as usize + 1, (0, 0));
                    }
                    rec.prio[index as usize] = (other, prio);
                }
                Ok(null_slot())
            }

            // FUN_6f1e2780（字节直读）：`mov eax,[0x6fbe4238]; mov eax,
            // [eax+0x30]; movzx eax,byte[eax+0x47]`——byte(host+0x30 地图信息
            // 对象+0x47)。写方=装载/大厅域沿留——显式输入缺省 0。
            "GetGameSpeed" => Ok(handle_slot(self.map_host.game_speed.unwrap_or(0))),
            // FUN_6f1e7960：`dword([host+0x34 对象]+0x14)`——雾旗域第四对象
            // （写方=会话域沿留）；返回原 dword（JASS B 非 0 即真）。
            "IsFogEnabled" => Ok(Slot {
                kind: slot_kind::BOOLEAN,
                value: self.map_host.fog_enabled.unwrap_or(0),
            }),
            // FUN_6f1e7970：同链 **+0x10**。
            "IsFogMaskEnabled" => Ok(Slot {
                kind: slot_kind::BOOLEAN,
                value: self.map_host.fog_mask_enabled.unwrap_or(0),
            }),
            // FUN_6f1fb6d0：`mov eax,[0x6fb592f0]; ret`——全局版本 dword，
            // **静态镜像=0xffffffff（-1 哨兵）如实**；运行期写方沿留
            // （Booty Bay TFT 会话预期注入 1；-1≠0 同走非 ROC 分支）。
            "VersionGet" => Ok(handle_slot(self.map_host.version.unwrap_or(-1))),

            // ===== E-0253 melee 71 名首批消费（2026-11-17 世界成型刀；全表=
            // docs/evidence/e0253.md §9——逐名锚内注；未列名走 catch-all
            // 结构化拒）=====
            // ——开局位置族（事实面E：值域门 i>0xb→0；开局位表=[host+0xac
            // +i*0x2c]{+0x00 x,+0x04 y} stride 0x2c——E-0211V DefineStartLocation
            // 写侧同表；未定义槽读=引擎原始内存读，产品缺省 0.0f=显式注记）——
            // FUN_6f1e4000：解析→[player+0x274]（SetPlayerStartLocation 写侧
            // E-0211W 同域对偶）；失败返 0。
            "GetPlayerStartLocation" => {
                Ok(handle_slot(match player_slot_of(handle_arg(args, 0)) {
                    Some(slot) => self
                        .map_host
                        .players_state
                        .get(&slot)
                        .map(|r| r.start_location)
                        .unwrap_or(0),
                    None => 0,
                }))
            }
            // FUN_6f1e5650：i>0xb→0；[host+0xac+i*0x2c]。
            "GetStartLocationX" => {
                let i = handle_arg(args, 0);
                Ok(Slot {
                    kind: slot_kind::REAL,
                    value: if (0..=0xb).contains(&i) {
                        self.map_host
                            .start_locations
                            .get(&i)
                            .map(|r| r.x)
                            .unwrap_or(0.0)
                            .to_bits() as i32
                    } else {
                        0
                    },
                })
            }
            // FUN_6f1e5670：同门；[host+0xb0+i*0x2c]。
            "GetStartLocationY" => {
                let i = handle_arg(args, 0);
                Ok(Slot {
                    kind: slot_kind::REAL,
                    value: if (0..=0xb).contains(&i) {
                        self.map_host
                            .start_locations
                            .get(&i)
                            .map(|r| r.y)
                            .unwrap_or(0.0)
                            .to_bits() as i32
                    } else {
                        0
                    },
                })
            }
            // FUN_6f1e5600：同门→Location(x,y)（双读→产生侧单一源）。
            "GetStartLocationLoc" => {
                let i = handle_arg(args, 0);
                if !(0..=0xb).contains(&i) {
                    return Some(Ok(handle_slot(0)));
                }
                let (x, y) = match self.map_host.start_locations.get(&i) {
                    Some(r) => (r.x, r.y),
                    None => (0.0, 0.0),
                };
                Ok(handle_slot(self.create_location(x, y)))
            }

            // FUN_6f1e7e50（mapflag→bool）：[host+0x30]+0x38 位测 `& flag`；
            // 无值域门（任意 flag 直测）；缺省 0=无旗置位（写方沿留）。
            "IsMapFlagSet" => {
                let flags = self.map_host.map_flags.unwrap_or(0);
                Ok(Slot {
                    kind: slot_kind::BOOLEAN,
                    value: i32::from(flags & (handle_arg(args, 0) as u32) != 0),
                })
            }
            _ => return None,
        })
    }
}
