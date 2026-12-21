//! 声音、镜头、对话与文本呈现的 native。

use crate::jass::slot_kind;
use crate::script_runtime::stream_vm::{NativeUnsupported, Slot};

use super::super::{
    DialogRecord, MapMusicState, TimedTextRecord, TimerDialogRecord, DIALOG_HANDLE_BASE,
    PLAYER_HANDLE_BASE,
};
use super::{
    handle_arg, handle_slot, null_slot, player_slot_of, real_arg, unsupported, TickExecCore,
};

impl TickExecCore {
    pub(super) fn call_presentation(
        &mut self,
        name: &str,
        args: &[Slot],
    ) -> Option<Result<Slot, NativeUnsupported>> {
        Some(match name {
            // ===== E-0211 增补X 音频+相机界面（2026-11-16 JASS 执行闭环班·
            // 刀二；体级取证见 e0211x 摘要；Miles 播放链=E-0129 域不建模，
            // 全记录面）=====
            // FUN_6f1de400（SII)Hsound：会话域→声音系统〔session+0x54〕
            // vt+0x1c 派发→FUN_6f02fbf0 门→FUN_6f0516f0(label)→工厂
            // FUN_6f21a980→FUN_6f2651d0 注册——产品=新声音句柄+MIDI 记录。
            "CreateMIDISound" => {
                let label_id = handle_arg(args, 0);
                let fade_in = handle_arg(args, 1);
                let fade_out = handle_arg(args, 2);
                let h =
                    self.alloc_sound_handle(true, label_id, false, false, false, fade_in, fade_out);
                crate::script_runtime::doodad_audio_natives::sync_legacy_create_midi(
                    self, h, label_id, fade_in, fade_out,
                );
                Ok(handle_slot(h))
            }
            // FUN_6f1de980（SBBBII)Hsound：同形（工厂 FUN_6f21a720+三旗）。
            "CreateSoundFromLabel" => {
                let label_id = handle_arg(args, 0);
                let looping = args.get(1).map(|s| s.value != 0).unwrap_or(false);
                let is_3d = args.get(2).map(|s| s.value != 0).unwrap_or(false);
                let stop_when_done = args.get(3).map(|s| s.value != 0).unwrap_or(false);
                let fade_in = handle_arg(args, 4);
                let fade_out = handle_arg(args, 5);
                let h = self.alloc_sound_handle(
                    false,
                    label_id,
                    looping,
                    is_3d,
                    stop_when_done,
                    fade_in,
                    fade_out,
                );
                crate::script_runtime::doodad_audio_natives::sync_legacy_create_from_label(
                    self,
                    h,
                    label_id,
                    looping,
                    is_3d,
                    stop_when_done,
                    fade_in,
                    fade_out,
                );
                Ok(handle_slot(h))
            }
            // FUN_6f1f8180：FUN_6f1d0b50 解析（声音句柄域）→FUN_6f30ee60
            // 门→FUN_6f222a00 派发——记录面 started（域外句柄静默 no-op）。
            "StartSound" => {
                let h = handle_arg(args, 0);
                if let Some(rec) = self.sounds.get_mut(&h) {
                    rec.started = true;
                }
                crate::script_runtime::doodad_audio_natives::sync_legacy_start_sound(self, h);
                Ok(null_slot())
            }
            // FUN_6f1f8200：解析→FUN_6f22c100(fadeout, kill)——记录面。
            "StopSound" => {
                let h = handle_arg(args, 0);
                let fade_out = args.get(1).map(|s| s.value != 0).unwrap_or(false);
                let kill = args.get(2).map(|s| s.value != 0).unwrap_or(false);
                if let Some(rec) = self.sounds.get_mut(&h) {
                    rec.stop_fadeout = fade_out;
                    rec.stop_kill = kill;
                }
                crate::script_runtime::doodad_audio_natives::sync_legacy_stop_sound(
                    self, h, fade_out, kill,
                );
                Ok(null_slot())
            }
            // FUN_6f1efcb0：解析→FUN_6f21d3d0——记录面。
            "KillSoundWhenDone" => {
                let h = handle_arg(args, 0);
                if let Some(rec) = self.sounds.get_mut(&h) {
                    rec.kill_when_done = true;
                }
                crate::script_runtime::doodad_audio_natives::sync_legacy_kill_when_done(self, h);
                Ok(null_slot())
            }
            // FUN_6f1f15b0（E-0269 §7 体级）：两调用薄包装
            // FUN_6f0516f0（RCString 串访问）+FUN_6f33afa0（声音环境施加域
            // =audio 域记录面）——**无门无返回**；静态 callers=[]（注册带
            // 唯一引用形）。产品=最近环境串 id 记录；混合/混响深体=audio
            // 域沿留（E-0182，不在此伪造）。
            "NewSoundEnvironment" => {
                self.sound_environment = Some(handle_arg(args, 0));
                Ok(null_slot())
            }

            // FUN_6f1e18a0/870/840/810：相机管理器 +0x4cc/+0x4d0/+0x4d4/
            // +0x4d8（=SetCameraBounds 折叠域四字段布局钉定）——折叠值=
            // 运行期矩阵后 min/max 静态不可折算，显式输入缺省 0.0（W-⑤）。
            "GetCameraBoundMinY" => Ok(Slot {
                kind: slot_kind::REAL,
                value: self.camera_fold(0).to_bits() as i32,
            }),
            "GetCameraBoundMinX" => Ok(Slot {
                kind: slot_kind::REAL,
                value: self.camera_fold(1).to_bits() as i32,
            }),
            "GetCameraBoundMaxY" => Ok(Slot {
                kind: slot_kind::REAL,
                value: self.camera_fold(2).to_bits() as i32,
            }),
            "GetCameraBoundMaxX" => Ok(Slot {
                kind: slot_kind::REAL,
                value: self.camera_fold(3).to_bits() as i32,
            }),

            // FUN_6f1e1a20：四臂跳表@0x6f1e1a74→键串 {left,right,top,bottom}
            // →FUN_6f02a380(section "CameraMargins", 键, 缺省 0)→int×128.0f
            // （0x6f95d80c）；t>3 default 臂=0.0。返回 real 位型。
            "GetCameraMargin" => Ok(Slot {
                kind: slot_kind::REAL,
                value: (self.camera_margins.margin(handle_arg(args, 0)).to_bits()) as i32,
            }),
            // FUN_6f1f4090：8 参按 `*param_N` 间接读（real 位型）拷 8×4B 栈块
            // →FUN_6f34f3a0(CGameUI getter)→FUN_6f34da20（[+0x254] 相机
            // 管理器）→FUN_6f345420 bounds 方法（四角变换+min/max 折叠存
            // +0x4cc..0x4d8——E-0213 体）→[CGameUI+0x3c0]≠0→FUN_6f3913b0
            // （监听器复位带）。变换=运行期角度矩阵（FUN_6f347b80：
            // DAT_6fb696f8=π/2−θ 覆写）——**运行期折叠已定谳可算**（
            // E-0211v FUN_6f347ae0/FUN_6f347b80 体级＋E-0323 增补 OPENING-A
            // 消费，2026-12-16 R419）：记录面保持＋折叠写相机边界四界
            // （无 CGameUI 零门＝E-0211v，恒施加）。
            "SetCameraBounds" => {
                let mut bounds = [0.0f32; 8];
                for (i, b) in bounds.iter_mut().enumerate() {
                    *b = real_arg(args, i);
                }
                self.presentation.camera_bounds = Some(bounds);
                self.camera_fog_mut().camera.apply_bounds_corners(bounds);
                Ok(null_slot())
            }
            // FUN_6f1f4940：FUN_6f34f3a0(1,0) 游戏对象门（TEST/JZ——零返仅
            // 分配失败域=显式输入 game_ui_alive）→[game+0x3bc] 光照域
            // FUN_6f366f10(day,night)：各自 [+0x338]/[+0x33c] 惰建+回调对
            // 安装（FUN_6f36ea90/6f362650 体未取=光照运行期域不建模）。
            "SetDayNightModels" => {
                if self.game_ui_alive {
                    let day_id = handle_arg(args, 0);
                    let night_id = handle_arg(args, 1);
                    self.presentation.day_model_id = Some(day_id);
                    self.presentation.night_model_id = Some(night_id);
                    let day_s = args
                        .first()
                        .filter(|s| s.kind == slot_kind::STRING)
                        .and_then(|s| self.literal_text(s.value))
                        .map(str::to_string);
                    let night_s = args
                        .get(1)
                        .filter(|s| s.kind == slot_kind::STRING)
                        .and_then(|s| self.literal_text(s.value))
                        .map(str::to_string);
                    self.fx_env.daynight.game_ui_alive = true;
                    self.fx_env
                        .daynight
                        .set_day_night_models(day_s.as_deref(), night_s.as_deref());
                } else {
                    self.fx_env.daynight.game_ui_alive = false;
                }
                Ok(null_slot())
            }
            // FUN_6f1f5ef0：`ECX=串 id; CMP random,0; CMOVNZ fade,-1;
            // CALL FUN_6f0516f0; JMP FUN_6f33ce60`（=DAT_6fbe5d80=fadeRate
            // 直写+Ordinal_501("Music") 域 intern——播放链 E-0129 域不建模）。
            "SetMapMusic" => {
                let random = args.get(1).map(|s| s.value != 0).unwrap_or(false);
                let fade_bits = if random {
                    0xFFFF_FFFF
                } else {
                    args.get(2).map(|s| s.value as u32).unwrap_or(0)
                };
                self.presentation.music = Some(MapMusicState {
                    music_id: handle_arg(args, 0),
                    random,
                    fade_bits,
                });
                Ok(null_slot())
            }

            // ——相机写方/Preloader 沿留记录面（事实面E）——
            // E-0253 / E-0323：6f1f4200 → 6f346440 直写目标，保留呈现记录。
            "SetCameraPosition" => {
                if self.game_ui_alive {
                    let xy = (real_arg(args, 0), real_arg(args, 1));
                    self.presentation.camera_position = Some(xy);
                    let camera = &mut self.camera_fog.camera;
                    camera.clear_controller();
                    camera.target_pos = [xy.0, xy.1, 0.0];
                    camera.pan_with_z_active = false;
                }
                Ok(null_slot())
            }
            // FUN_6f1f4250：无门直调 FUN_6f34da20(x,y)+FUN_6f346210(x,y)
            // （第二写方；实参形吞警戒=业务语义沿留 camstate 窗裁定）→输入记录。
            "SetCameraQuickPosition" => {
                self.presentation.camera_quick_position =
                    Some((real_arg(args, 0), real_arg(args, 1)));
                Ok(null_slot())
            }
            // FUN_6f1f2190（S）：FUN_6f0516f0 串解析→null/空串→静默；
            // FUN_6f048c10(buf,1) 装载原语双调+关联装载带（E-0221 Preload 域
            // 沿留）——产品=非 null 串 id 记录（空串字面量判别=串表面未建模，
            // 核无串解析面——注记沿留）。
            "Preloader" => {
                let id = handle_arg(args, 0);
                if id != 0 {
                    self.presentation.preloads.push(id);
                }
                Ok(null_slot())
            }
            // ——timerdialog UI 记录面（事实面E；UI 写方沿留）——
            // FUN_6f1deb90（Htimer→Htimerdialog）：timer 解析器 FUN_6f1d0dd0→
            // AGILE 借出→FUN_6f21a770 绑定→句柄注册→借出归还。**null timer
            // 收纳**（BJ 用法面 CreateTimerDialog(null)——E-0251 M1 AGILE 门
            // null 静默零崩溃注记）。
            "CreateTimerDialog" => {
                let timer = handle_arg(args, 0);
                let bound = if timer == 0 {
                    None
                } else if self.timers.contains_key(&timer) {
                    Some(timer)
                } else {
                    return Some(Ok(handle_slot(0)));
                };
                let h = self.next_timer_dialog_handle;
                self.next_timer_dialog_handle = self.next_timer_dialog_handle.wrapping_add(1);
                self.timer_dialogs.insert(
                    h,
                    TimerDialogRecord {
                        timer: bound,
                        title_id: None,
                        displayed: None,
                        real_time_remaining: None,
                    },
                );
                Ok(handle_slot(h))
            }
            // FUN_6f1f8ec0（Htimerdialog;S）：timerdialog 解析器 FUN_6f1d0c90→
            // null 静默→FUN_6f214810 门→FUN_6f1fba20 串域→FUN_6f3b44c0(title)
            // （UI 写方沿留）——产品=标题串 id 记录。
            "TimerDialogSetTitle" => {
                if let Some(rec) = self.timer_dialogs.get_mut(&handle_arg(args, 0)) {
                    rec.title_id = Some(handle_arg(args, 1));
                }
                Ok(null_slot())
            }
            // FUN_6f1e31d0（S→S）：FUN_6f1fba20 串域解析→miss→null；命中→
            // FUN_6f090b00(0x800)（E-0246 按名取串原语复用互证——键槽 0x800）。
            // 产品=会话无 UI 串表装载⇒全 miss 面→null（0）——取值核沿留
            // 注记（任务记录 U-B4 相邻）。
            "GetLocalizedString" => Ok(Slot {
                kind: slot_kind::STRING,
                value: 0,
            }),

            // ===== E-0278 melee 残 25 名臂（dialog/限时文本/锦标赛/作弊门/
            // TimerDialog/杂读——真实现与带证据结构化拒两类）=====
            // FUN_6f1dfa60：工厂（FUN_6f1012b0(1)[+0x54]→vt+0x1c ctor→
            // [obj+4] 引用计数+1→vt+0x78→句柄注册 FUN_6f2651d0(obj,0)）。
            "DialogCreate" => {
                let h = DIALOG_HANDLE_BASE.wrapping_add(self.next_dialog_handle);
                self.next_dialog_handle += 1;
                self.dialogs.insert(h, DialogRecord::default());
                Ok(handle_slot(h))
            }
            // FUN_6f1dfbe0：FUN_6f1d08d0 解析门（miss 静默）→FUN_6f1fba20
            // 串→FUN_6f22b910 核（FUN_6f2147e0 门→FUN_6f3b1c30 UI 文本框
            // 写——glue 域沿留=记录承载）。
            "DialogSetMessage" => {
                if let Some(rec) = self.dialogs.get_mut(&handle_arg(args, 0)) {
                    rec.message_id = Some(handle_arg(args, 1));
                }
                Ok(null_slot())
            }
            // FUN_6f1df9a0/FUN_6f1df9f0：解析门→FUN_6f1fba20 串→
            // FUN_6f209cc0 核（AddButton=热键 param_3/quit=0/计分=0；
            // AddQuitButton=热键 param_4/**quit 旗=1**/计分=param_2）→
            // 句柄注册返 button 句柄（miss 解析=0 句柄静默返）。
            "DialogAddButton" => {
                let bh =
                    self.dialog_add_button(handle_arg(args, 0), handle_arg(args, 2), false, None);
                Ok(handle_slot(bh))
            }
            "DialogAddQuitButton" => {
                let bh = self.dialog_add_button(
                    handle_arg(args, 0),
                    handle_arg(args, 3),
                    true,
                    Some(handle_arg(args, 1) != 0),
                );
                Ok(handle_slot(bh))
            }
            // FUN_6f1dfb70：player 解析门→**本地玩家门**（本地槽句柄化
            // FUN_6f1c3330(*(u16*)(DAT_6fbe4238+0x28))≠解析句柄即静默）→
            // dialog 解析门→FUN_6f30e9a0()==0 门→FUN_6f22be40(flag) 显示核
            // （glue 域沿留=记录承载）。
            "DialogDisplay" => {
                let local = PLAYER_HANDLE_BASE.wrapping_add(self.map_host.local_slot.unwrap_or(0));
                if handle_arg(args, 0) == local {
                    if let Some(rec) = self.dialogs.get_mut(&handle_arg(args, 1)) {
                        rec.displayed = Some(handle_arg(args, 2) != 0);
                    }
                }
                Ok(null_slot())
            }
            // FUN_6f1dfd90：player 门→玩家名前缀格式化
            // （FUN_6f24a890(1)+Ordinal_578(buf,0x400,串,1)）→
            // FUN_6f34f3a0/FUN_6f357640 HUD 写对（-1 通道全播；深体沿留
            // =记录承载；JASS real 按址传——x/y/duration 实参位）。
            "DisplayTimedTextFromPlayer" => {
                if let Some(slot) = player_slot_of(handle_arg(args, 0)) {
                    self.timed_texts.push(TimedTextRecord {
                        player_slot: slot,
                        x: real_arg(args, 1),
                        y: real_arg(args, 2),
                        duration: real_arg(args, 3),
                        text_id: handle_arg(args, 4),
                        prefix_player_name: true,
                    });
                }
                Ok(null_slot())
            }
            // FUN_6f1dfe70：player 门+**本地玩家门** FUN_6f249300
            // （本地槽==player 槽比对）→同写对（无前缀）。
            "DisplayTimedTextToPlayer" => {
                if let Some(slot) = player_slot_of(handle_arg(args, 0)) {
                    if slot == self.map_host.local_slot.unwrap_or(0) {
                        self.timed_texts.push(TimedTextRecord {
                            player_slot: slot,
                            x: real_arg(args, 1),
                            y: real_arg(args, 2),
                            duration: real_arg(args, 3),
                            text_id: handle_arg(args, 4),
                            prefix_player_name: false,
                        });
                    }
                }
                Ok(null_slot())
            }
            // FUN_6f1e5ae0（asm 手解 26B）：CALL FUN_6f1e5d90（ctx 键读者）
            // →`add eax,0x80200; cmp eax,0x80302`＝键 0x80302 门（不匹配
            // →xor eax→0）→FUN_6f1e5dd0（事件有效性 [+0x5c]≠0）→
            // `mov eax,[eax+0x20]` 返事件数据字段。产品=ctx_event_key 域
            // 挂接（GetTrainedUnit 同制）；锦标赛事件不 fire ⇒ 键不匹配
            // ⇒ 0（引擎非锦标赛期同面）。
            "GetTournamentFinishNowRule" => Ok(Slot {
                kind: slot_kind::INTEGER,
                value: match (self.ctx_event_key, self.ctx_event_field20) {
                    (Some(0x80302), Some(v)) => v,
                    _ => 0,
                },
            }),
            // FUN_6f1e5b10（asm 手解 26B）：同形；键 0x80301 门；返
            // [事件+0x20]（real 位型——返值 dword 直转）。
            "GetTournamentFinishSoonTimeRemaining" => Ok(Slot {
                kind: slot_kind::REAL,
                value: match (self.ctx_event_key, self.ctx_event_field20) {
                    (Some(0x80301), Some(v)) => v,
                    _ => 0,
                },
            }),
            // FUN_6f1e5b40（(Hplayer;)I，E-0278 面③＋增补 e 批未决②定谳）：
            // player 解析门→FUN_6f24d5e0 核＝FUN_6f661060(FUN_6f24d610,&out,
            // 0x18,byte[player+0x30]槽,6,0x1f) 走查累加返和（walker=SEH 通用
            // 对象枚举查询，e0250 沿留⑳——产品=owner==slot∧非 removed 行遍历，
            // 走查序引擎未钉〔和可交换〕=BTreeMap 句柄序）。visitor 体级（raw
            // e0278e 伪码全文）：[unit+0x5c]&0x40000000 跳过门**括全累加体**→
            // 贡献=FUN_6f66a020()+FUN_6f671380()+max(0,[[unit+0x1f0]+0x8c])
            // （英雄段门=race 字节 [+0x33]∈'A'..'Z'∧[+0x1f0]≠0〔伪码内冗余
            // 复测跳过门=外门括含，等价转录〕——产品承载=[+0x1f0]='AHer'
            // CAbilityHero 记录指针〔E-0308 FindAbility 快表 0x41486572〕=
            // rec.hero、[rec+0x8c]=HeroState.xp、race 门=is_hero_unit_id 同
            // 谓词〔obj_id 首字母，IsUnitType case0 同读法〕；hero 记录在册
            // ⟺is_hero_unit_id——引擎两门独立性的第三态面〔非英雄带英雄
            // 记录〕产品不构形=如实注记）。双 stat FUN_6f66a020/FUN_6f671380
            // 两体未入档＝依赖接口显式输入域（tournament_unit_stat_register
            // 注入；缺行=0 贡献，语义不猜）。max(0,·)=负英雄分钳 0。
            // player 门 None=解析失败返 0 同形（GetPlayerStructureCount 先例）。
            "GetTournamentScore" => {
                let sum = match player_slot_of(handle_arg(args, 0)) {
                    Some(slot) => self
                        .units
                        .iter()
                        .filter(|(_, rec)| rec.owner == slot && !rec.removed)
                        .map(|(handle, rec)| {
                            // 跳过门（幻象位 bit30）括全累加体：该员零贡献。
                            if rec.flags_5c & 0x4000_0000 != 0 {
                                return 0;
                            }
                            let (stat_a, stat_b) = self
                                .tournament_unit_stats
                                .get(handle)
                                .copied()
                                .unwrap_or((0, 0));
                            // 英雄段：race∈'A'..'Z'∧[+0x1f0]≠0→[[+0x1f0]+0x8c]，
                            // max(0,·) 正值钳。
                            let hero_score = match rec.hero.as_ref() {
                                Some(hero) => hero.xp.max(0),
                                None => 0,
                            };
                            stat_a + stat_b + hero_score
                        })
                        .sum::<i32>(),
                    None => 0,
                };
                Ok(Slot {
                    kind: slot_kind::INTEGER,
                    value: sum,
                })
            }
            // FUN_6f1e7fb0（asm 手解 30B）：mov ecx,0xd; call 解析器→
            // [eax+0x10]→[eax]→test→**flags 字节+4 bit0x40**（jz→0）。
            "IsNoDefeatCheat" => Ok(Slot {
                kind: slot_kind::BOOLEAN,
                value: (self.cheat_flags & 0x40 != 0) as i32,
            }),
            // FUN_6f1e7fe0（asm 手解 30B）：同形；**bit0x80**。
            "IsNoVictoryCheat" => Ok(Slot {
                kind: slot_kind::BOOLEAN,
                value: (self.cheat_flags & 0x80 != 0) as i32,
            }),
            // FUN_6f1f8de0：FUN_6f1d0c90 解析门（miss 静默）→FUN_6f22bea0
            // 核：绑定 timer FUN_6f214810()≠0 门→[+0x34]=flag+显/隐对
            // （**timer 未绑=门不写**；UI 链沿留=记录承载）。
            "TimerDialogDisplay" => {
                if let Some(rec) = self.timer_dialogs.get_mut(&handle_arg(args, 0)) {
                    if rec.timer.is_some() {
                        rec.displayed = Some(handle_arg(args, 1) != 0);
                    }
                }
                Ok(null_slot())
            }
            // FUN_6f1f8e00：解析门+绑定 timer 门→FUN_6f3b2d90 核：>0.0→
            // {shown=1,值}；≤0.0→双清零（None=清零/未置面）。
            "TimerDialogSetRealTimeRemaining" => {
                if let Some(rec) = self.timer_dialogs.get_mut(&handle_arg(args, 0)) {
                    if rec.timer.is_some() {
                        let v = real_arg(args, 1);
                        rec.real_time_remaining = if v > 0.0 { Some(v) } else { None };
                    }
                }
                Ok(null_slot())
            }

            // FUN_6f1da970：player 门→FUN_6f23e390 英雄数据数组重建
            // （[player+0x2e4/0x2e8/0x2ec] CAgentPtr<CUnit> 表——RTTI
            // __AUBestHeroData__）+FUN_6f23e570 惰性分缓存（+0x32c/0x330）。
            "CachePlayerHeroData" => Err(unsupported(
                name,
                "英雄数据域深体未逐（[player+0x2e4..0x2ec] 数组+0x32c/0x330 缓存——E-0278 面⑥）",
                0x6f1d_a970,
            )),
            // FUN_6f1e31a0：FUN_6f0516f0 串解析→ptr≠0∧非空门→
            // FUN_6f02a380(0) 偏好域 int getter（ECX=键串——GetCameraMargin
            // 同体）；空串/miss→0。产品=显式输入表（miss→0；串文本非空
            // 门=StringHeap 域沿留注记）。
            "GetLocalizedHotkey" => {
                let sid = handle_arg(args, 0);
                if sid == 0 {
                    return Some(Ok(Slot {
                        kind: slot_kind::INTEGER,
                        value: 0,
                    }));
                }
                Ok(Slot {
                    kind: slot_kind::INTEGER,
                    value: self.localized_hotkeys.get(&sid).copied().unwrap_or(0),
                })
            }
            _ => return None,
        })
    }
}
