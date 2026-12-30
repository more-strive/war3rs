//! NativeBridge 的接管顺序、参数槽与未实现回报。

use crate::jass::{self, slot_kind};
use crate::script_runtime::stream_vm::{NativeBridge, NativeUnsupported, NestedOutcome, Slot};

use super::{TickExecCore, TriggerJournalOp, PLAYER_HANDLE_BASE};

pub(crate) mod blight_goldmine;
pub(super) mod collections;
mod event_context;
mod game_state;
mod map_setup;
mod math;
/// native 臂内同步嵌套 VM 调用——核侧续体（E-0211 增补Z U1／U4）。
pub(crate) mod nested;
mod players;
mod presentation;
mod timers;
pub(crate) mod units;

/// Convert* 恒等族块界（E-0211 增补T：0x6f1db6d0..0x6f1db9f0 连续 44 个
/// native 全域 `return param_1`——块字节读 `55 8B EC 8B 45 08 5D C3` 每
/// 0x10 对齐 0xCC 填充 + 44 体伪码全等；块界内 NATIVE_TABLE 条目即本族）。
pub const CONVERT_BLOCK_LO: u32 = 0x6f1d_b6d0;
/// 块尾开区间（0x6f1db9f0=CopySaveGame，非本族）。
pub const CONVERT_BLOCK_HI: u32 = 0x6f1d_b9f0;

/// 名→块内恒等族判定（机械推导=NATIVE_TABLE fn_va 落块界；表内该带 44 条
/// sig 全形 `(I)H*;`——枚举句柄值即整值本身）。
pub fn is_convert_identity(name: &str) -> bool {
    jass::native(name).is_some_and(|e| e.fn_va >= CONVERT_BLOCK_LO && e.fn_va < CONVERT_BLOCK_HI)
}

/// sig 参数数（与 jass_runtime/jass_trigger 测试同口径的机械解析：`;` 跳过、
/// `H`+小写串=handle 单参、`B/C/I/R/S/V` 单字母各一参——E-0211 消费注记
/// 「签名参数文法第四形态」全扫描规则）。
pub fn sig_argc(sig: &str) -> usize {
    let body = &sig[1..sig.find(')').unwrap()];
    let b = body.as_bytes();
    let mut n = 0;
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b';' | b' ' => i += 1,
            b'H' => {
                i += 1;
                while i < b.len() && b[i].is_ascii_lowercase() {
                    i += 1;
                }
                n += 1;
            }
            b'B' | b'C' | b'I' | b'R' | b'S' | b'V' => {
                i += 1;
                n += 1;
            }
            _ => i += 1,
        }
    }
    n
}

/// sig 返回槽型（`)` 后首字母——尾分号变体同解析；H/C→handle 型）。
pub fn sig_ret(sig: &str) -> u8 {
    let r = &sig[sig.find(')').unwrap() + 1..];
    match r.as_bytes().first() {
        Some(b'B') => slot_kind::BOOLEAN,
        Some(b'I') => slot_kind::INTEGER,
        Some(b'R') => slot_kind::REAL,
        Some(b'S') => slot_kind::STRING,
        Some(b'H') | Some(b'C') => slot_kind::HANDLE,
        _ => 0,
    }
}

/// 触发器域 native 名集（增补M 对象域——经 [`crate::script_runtime::trigger_host::TriggerHost::call`] 单一分派）。
const TRIGGER_DOMAIN: &[&str] = &[
    "CreateTrigger",
    "Condition",
    "And",
    "Or",
    "Not",
    "TriggerAddCondition",
    "TriggerAddAction",
    "TriggerExecute",
    "TriggerExecuteWait",
    "TriggerEvaluate",
    "DestroyTrigger",
    "TriggerClearActions",
];

/// 玩家句柄→槽号（E-0211 增补W：FUN_6f1d03d0 解析器=句柄表查找+tag 门
/// 0x2b61676c——产品近似=PLAYER_HANDLE_BASE+slot 稳定句柄域判别〔W-④〕；
/// 域外=None ⇒ setter 静默 no-op / GetPlayerId 返 0，与解析失败返 0 同形）。
pub(super) fn player_slot_of(handle: i32) -> Option<i32> {
    let slot = handle.checked_sub(PLAYER_HANDLE_BASE)?;
    (0..0x1000).contains(&slot).then_some(slot)
}

fn real_arg(args: &[Slot], idx: usize) -> f32 {
    args.get(idx)
        .map(|s| f32::from_bits(s.value as u32))
        .unwrap_or(0.0)
}

fn handle_arg(args: &[Slot], idx: usize) -> i32 {
    args.get(idx).map(|s| s.value).unwrap_or(0)
}

fn handle_slot(h: i32) -> Slot {
    Slot {
        kind: slot_kind::HANDLE,
        value: h,
    }
}

fn null_slot() -> Slot {
    Slot { kind: 0, value: 0 }
}

fn unsupported(name: &str, what: &'static str, anchor: u32) -> NativeUnsupported {
    NativeUnsupported {
        name: name.to_string(),
        what,
        anchor,
    }
}

impl NativeBridge for TickExecCore {
    fn info(&self, name: &str) -> Option<(u8, u8)> {
        jass::native(name).map(|e| (sig_argc(e.sig) as u8, sig_ret(e.sig)))
    }

    fn intern_string(&mut self, text: &str) -> i32 {
        self.strings.intern(text)
    }

    fn runtime_string_text(&self, id: i32) -> Option<String> {
        self.strings.get(id).map(str::to_string)
    }

    fn try_call(&mut self, name: &str, args: &[Slot]) -> Result<Slot, NativeUnsupported> {
        // 物品域已证 native（E-0309 I1–I6＋增补一消费；2026-12-02 I2-W）。
        if let Some(res) = crate::script_runtime::item_natives::try_call_item(self, name, args) {
            return res;
        }
        // 触发器域（增补M）：单一分派经 TriggerHost::call；同步跟踪 AddCondition/AddAction 包装句柄供 E-0327 Remove* 卸载。
        if TRIGGER_DOMAIN.contains(&name) {
            // 臂内 `TriggerEvaluate`（VM 在场）＝续体通道：带叶条件同步嵌套求值
            // （E-0211 增补Z C6／C2——未接项 U1 闭合）；VM 不在场（直调桥）走下方
            // 宿主层一次性判定（含叶结构化拒）。
            if name == "TriggerEvaluate" && self.vm_attended() {
                return self.trigger_evaluate_in_arm(handle_arg(args, 0));
            }
            return match self.host.call(name, args) {
                Ok(slot) => {
                    let out = slot.unwrap_or_else(null_slot);
                    if name == "TriggerAddCondition" {
                        crate::script_runtime::player_trig_geom_natives::sync_legacy_add_condition(
                            self,
                            handle_arg(args, 0),
                            handle_arg(args, 1),
                            out.value,
                        );
                    } else if name == "TriggerAddAction" {
                        let entry = args.get(1).map(|s| s.value as u32).unwrap_or(0);
                        crate::script_runtime::player_trig_geom_natives::sync_legacy_add_action(
                            self,
                            handle_arg(args, 0),
                            entry,
                            out.value,
                        );
                    } else if name == "TriggerClearActions" {
                        // 包装句柄随载荷析构失效（E-0245 Q2 清链）——摘除本触发器的
                        // action_wrappers 映射，旧句柄不再解析到后来同入口的新动作。
                        crate::script_runtime::player_trig_geom_natives::sync_legacy_clear_actions(
                            self,
                            handle_arg(args, 0),
                        );
                    }
                    Ok(out)
                }
                Err(e) => Err(unsupported(name, e.what, e.anchor)),
            };
        }
        // 英雄域 20 个已证 native（E-0308 H1–H6）。
        if let Some(res) = crate::script_runtime::hero_natives::try_call_hero(self, name, args) {
            return res;
        }
        // 任务/排行榜/多面板域 75 native（E-0311 Q1–Q6）。
        if let Some(res) =
            crate::script_runtime::quest_board_natives::try_call_quest_board(self, name, args)
        {
            return res;
        }
        // 技能/施法/订单域已证 native（E-0310 S1–S6；2026-12-02 S2-W）。
        if let Some(res) = crate::script_runtime::spell_natives::try_call_spell(self, name, args) {
            return res;
        }
        // 地形通行与形变＋Widget 生命与坐标 16 native（E-0314 T1–T5；2026-12-02 T2-W）。
        if let Some(res) =
            crate::script_runtime::terrain_widget_natives::try_call_terrain_widget(self, name, args)
        {
            return res;
        }
        // 视觉环境与特效 61 native（E-0313 E1–E6；2026-12-02 E2-W）。
        if let Some(res) = crate::script_runtime::fx_env_natives::try_call_fx_env(self, name, args)
        {
            return res;
        }
        // 游戏缓存/同步存储/哈希表＋存档句柄序列化 122 native（E-0319 H1–H6；2026-12-02 G2-W）。
        if let Some(res) = crate::script_runtime::cache_hashtable_natives::try_call_cache_hashtable(
            self, name, args,
        ) {
            return res;
        }
        // 单位状态与属性 140 native（E-0318 U1–U8；2026-12-02 U2-W；UnitResetCooldown 由 spell_natives 先接管）。
        if let Some(res) =
            crate::script_runtime::unit_attrs_natives::try_call_unit_attrs(self, name, args)
        {
            return res;
        }
        // 镜头 37 ＋ 战争迷雾/可见性 24 ＝ 61 native（E-0323 C1–C5；2026-12-03 C2-W）。
        if let Some(res) =
            crate::script_runtime::camera_fog_natives::try_call_camera_fog(self, name, args)
        {
            return res;
        }
        // 可破坏物/装饰物/可跟踪物 33 ＋ 声音/音乐 37 ＋ 跨族 4 ＝ 74 native（E-0324 D1–D5；2026-12-03 D2-W）。
        if let Some(res) =
            crate::script_runtime::doodad_audio_natives::try_call_doodad_audio(self, name, args)
        {
            return res;
        }
        // 玩家 24 ＋ 触发器/条件/事件 32 ＋ 组/点/矩形/区域 23 ＋ 计时器/时间 8 ＝ 87 native（E-0327 P1–P5；2026-12-03 P2-W）。
        if let Some(res) =
            crate::script_runtime::player_trig_geom_natives::try_call_player_trig_geom(
                self, name, args,
            )
        {
            return res;
        }
        // AI 脚本域 130 native（E-0330 AI1–AI8；2026-12-03 AI2-W）。
        if let Some(res) = crate::script_runtime::ai_natives::try_call_ai(self, name, args) {
            return res;
        }
        // 非 AI 剩余六族 152/153 native（E-0328 M1–M5；2026-12-03 M2-W）。
        if let Some(res) =
            crate::script_runtime::misc_ui_flow_natives::try_call_misc_ui_flow(self, name, args)
        {
            return res;
        }
        match name {
            // FUN_6f1e27a0→FUN_6f1e6ec0=`return param_1`（面2 定案——句柄值
            // 恒等；返回型按 sig=I）。
            "GetHandleId" => Ok(Slot {
                kind: slot_kind::INTEGER,
                value: args.first().map(|s| s.value).unwrap_or(0),
            }),
            // Convert* 恒等族（E-0211 增补T）：块 0x6f1db6d0..0x6f1db9f0
            // 44 体全 `return param_1`（cdecl 字节形 55 8B EC 8B 45 08 5D C3
            // ×0x10 对齐）——枚举句柄值=实参整值原样；返回型按 sig=H*。
            // 〈init〉common.j 全局常量带（PLAYER_COLOR_RED..=BROWN 等 33 名
            // 引用面）由此解锁；无界检查（引擎体无界检查=如实转录）。
            _ if is_convert_identity(name) => Ok(handle_slot(handle_arg(args, 0))),
            _ => self
                .call_timers(name, args)
                .or_else(|| self.call_collections(name, args))
                .or_else(|| self.call_math(name, args))
                .or_else(|| self.call_players(name, args))
                .or_else(|| self.call_map_setup(name, args))
                .or_else(|| self.call_units(name, args))
                .or_else(|| self.call_event_context(name))
                .or_else(|| self.call_presentation(name, args))
                .or_else(|| self.call_game_state(name, args))
                .unwrap_or_else(|| match jass::native(name) {
                    Some(e) => Err(unsupported(
                        name,
                        if e.ai_only {
                            "仅 AI 块注册（fn=空桩 0x6f70a0c0）"
                        } else {
                            "注册 fn 在档，实现体未取证/未转录"
                        },
                        e.fn_va,
                    )),
                    None => Err(unsupported(
                        name,
                        "native 名不在注册表（NATIVE_TABLE 1291）",
                        0,
                    )),
                }),
        }
    }

    fn call(&mut self, name: &str, args: &[Slot]) -> Slot {
        self.try_call(name, args).unwrap_or_else(|_| null_slot())
    }

    // ===== native 臂内同步嵌套 VM 调用（E-0211 增补Z U1／U4——native/nested.rs）=====

    fn vm_attend(&mut self, on: bool) {
        self.nested_vm_attend(on);
    }

    fn take_nested_call(&mut self) -> Option<u32> {
        self.nested_take_call()
    }

    fn resume_nested(&mut self, outcome: NestedOutcome) -> Result<Slot, NativeUnsupported> {
        self.nested_resume(outcome)
    }

    fn take_reentrant_calls(&mut self) -> Vec<u32> {
        let items = self.host.take_pending_actions();
        if items.is_empty() {
            return Vec::new();
        }
        // 0x15 尾重入排空（嵌套 TriggerExecute 动作环）——非空才落档
        // （每次 native 调用尾都会询问，空=零边）。条目的槽 2 窗口上下文交围栏
        // （`reentrant_run_begin`／`_end`——E-0211 增补Z U4）。
        let entries: Vec<u32> = items.iter().map(|p| p.entry).collect();
        self.journal_push(TriggerJournalOp::ReentrantDrain {
            entries: entries.clone(),
        });
        self.nested_reentrant_batch(&items);
        entries
    }

    fn reentrant_run_begin(&mut self, entry: u32) {
        self.nested_reentrant_begin(entry);
    }

    fn reentrant_run_end(&mut self) {
        self.nested_reentrant_end();
    }

    // ===== E-0330 增补二：线程让步／子线程（S7.4／S01–S04）=====

    fn take_thread_yield(&mut self) -> Option<crate::script_runtime::stream_vm::ThreadYield> {
        if std::mem::take(&mut self.ai_suspend) {
            return Some(crate::script_runtime::stream_vm::ThreadYield::Suspend);
        }
        if std::mem::take(&mut self.ai_sync_wait) {
            return Some(crate::script_runtime::stream_vm::ThreadYield::SyncWait);
        }
        None
    }

    fn clear_thread_yield(&mut self) {
        // 解释器入口清 `+0x34/+0x38/+0x3c`（S7.4 实测）。
        self.ai_suspend = false;
        self.ai_sync_wait = false;
    }

    fn next_spawned_thread(&mut self) -> Option<u32> {
        let (code, idx) = self.ai_spawn_queue.pop_front()?;
        // 当前线程上下文切到子槽（`[+0x29c]`），父槽入栈待复原。
        let saved = self
            .ai
            .current_slot
            .map(|s| self.ai.player(s).cur_thread_idx)
            .unwrap_or(-1);
        self.ai_spawn_saved_idx.push(saved);
        if let Some(slot) = self.ai.current_slot {
            self.ai.player(slot).cur_thread_idx = idx as i32;
        }
        Some(code)
    }

    fn finish_spawned_thread(&mut self) {
        // 栈式复原父 `[+0x29c]`（S04：嵌套 StartThread 严格逆序复原）。
        let saved = self.ai_spawn_saved_idx.pop().unwrap_or(-1);
        if let Some(slot) = self.ai.current_slot {
            self.ai.player(slot).cur_thread_idx = saved;
        }
    }

    fn record_spawned_exit(&mut self, exit: crate::script_runtime::stream_vm::SpawnedThreadExit) {
        // 子线程槽号＝本层子线程（`next_spawned_thread` 已切好上下文）。
        let idx = self
            .ai
            .current_slot
            .map(|s| self.ai.player(s).cur_thread_idx)
            .filter(|i| *i >= 0)
            .map(|i| i as usize)
            .unwrap_or(0);
        self.ai_spawn_exits.push((idx, exit));
    }
}
