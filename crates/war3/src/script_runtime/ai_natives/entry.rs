//! AI 入口/难度族（6 名）＋ 线程/命令栈/发布版空桩（AI1/AI2 消费面）。
//!
//! 真字节验收：`evidence/summaries/e0330-ai-natives-emu.txt` A01–A12、B01–B16、C16–C19、D27–D28。

use crate::script_runtime::stream_vm::{NativeUnsupported, Slot};
use crate::script_runtime::tick_exec::TickExecCore;
use crate::world_runtime::ai::tactical::HeartbeatEvent;
use crate::world_runtime::ai::TimerOutcome;

use super::{
    bool_slot, current_ai_slot, handle_arg, int_arg, int_slot, null_slot, player_slot_of, real_arg,
};

pub fn dispatch(
    core: &mut TickExecCore,
    name: &str,
    args: &[Slot],
) -> Option<Result<Slot, NativeUnsupported>> {
    let slot: Slot = match name {
        // FUN_6f1db6d0：恒等映射（0=Newbie/1=Normal/2=Insane），未做范围钳制
        // （A01–A05：99→99、-1→-1）。
        "ConvertAIDifficulty" => int_slot(int_arg(args, 0)),
        // FUN_6f1e1500：player 解析→null→0；否则 [player+0x26c]（A06–A09）。
        "GetAIDifficulty" => {
            let v = match player_slot_of(handle_arg(args, 0)) {
                Some(s) => core.map_host.ai_difficulties.get(&s).copied().unwrap_or(0),
                None => 0,
            };
            int_slot(v)
        }
        // FUN_6f1db550 → 0x6f893ff0 → 0x6f89c990：null player 静默；12 槽 LIFO 满则丢弃。
        "CommandAI" => {
            if let Some(s) = player_slot_of(handle_arg(args, 0)) {
                core.ai
                    .player(s)
                    .cmds
                    .push(int_arg(args, 1), int_arg(args, 2));
            }
            null_slot()
        }
        // FUN_6f1f1ab0：null player 静默（A10）；否则 +0x1d8 有符号无下限计数（A11）。
        "PauseCompAI" => {
            if let Some(s) = player_slot_of(handle_arg(args, 0)) {
                let pause = args.get(1).is_some_and(|v| v.value != 0);
                core.ai.player(s).pause(pause);
            }
            null_slot()
        }
        // FUN_6f1f8100 / FUN_6f1f8150：**完全等价**（0x6f895040 从不读 is_melee）。
        // 脚本名实参＝`FUN_6f8a0b00(param_1)`：桥内解析字面量串表；运行期串
        // （拼接产物）不达桥→`None`（装载必败 NameUnavailable，不猜名）。
        // 本臂**只登记启动请求**——线程首跑在宿主 run／帧泵返回后由
        // `TickExecDomain::drive_ai_threads` 推进（native 臂内不可重入第二个 VM）。
        "StartCampaignAI" | "StartMeleeAI" => {
            if let Some(s) = player_slot_of(handle_arg(args, 0)) {
                // 二次启动幂等忽略（+0x248 已编译 → 跳过）；首启建 VM 并启 main。
                let script = args
                    .get(1)
                    .and_then(|v| core.literal_text(v.value))
                    .map(str::to_string);
                core.ai.start_ai_script(s, script);
            }
            null_slot()
        }
        // ===== AI 专属：线程 / 睡眠 / 命令栈 =====
        // Sleep (R)：**两段严格写序**（E-0330 增补二 §3.6／P01–P03 真字节）——
        // 先 `0x6f7e3b90` 写 TLS5 栈顶实例 `+0x34=1`（挂起旗），**后**
        // `FloatStat::Set` 写 `[thread+0x28]=dur`。产品对应面：先置
        // `core.ai_suspend`，后写 `AiThread::sleep_duration`。解释器 `0x15`
        // 返回后取旗返 3，`Run` 再按 `[+0x28]` 排 `0xd01bf`。
        // 无当前线程（`[+0x29c]` 无效）＝不置旗（空上下文 Sleep 属空守卫
        // void——G10 ②，`try_call_ai` 已在分派前拦下）。
        "Sleep" => {
            let secs = real_arg(args, 0);
            let s = current_ai_slot(core);
            let idx = core
                .ai
                .player_if(s)
                .map(|p| p.cur_thread_idx)
                .unwrap_or(-1);
            if let Ok(idx) = usize::try_from(idx) {
                if core.ai.player(s).threads.thread(idx).is_some() {
                    // ① 挂起旗（先）。
                    core.ai_suspend = true;
                    // ② 睡眠时长（后）。
                    if let Some(t) = core.ai.player(s).threads.thread_mut(idx) {
                        t.sleep_requested = Some(secs);
                        t.sleep_duration = secs;
                    }
                }
            }
            null_slot()
        }
        // StartThread (C)：满 6 槽**静默零副作用**（`S01`：0 分配/0 VM/0
        // Init/0 Run）；首空槽派生独立子实例（`0x28a8B` 子 `JassInstance`，
        // 共享父代码/全局/`<init>`、独立 pc 与帧栈），由 `Init@0x6f891030`
        // 尾同步直跑 `Run`——产品把该子实例登记到桥队列，VM 在 `0x15`
        // 收尾时嵌套跑完（`S04`：`[0x6fbf1854]`/`[+0x29c]` 栈式复原）。
        "StartThread" => {
            let code = args.first().map_or(0, |v| v.value as u32);
            let s = current_ai_slot(core);
            if let Some(idx) = core.ai.player(s).start_thread(code) {
                core.ai_spawn_queue.push_back((code, idx));
            }
            null_slot()
        }
        // CommandsWaiting (): +0x1dc count；空栈 0（B01）。
        "CommandsWaiting" => int_slot(cmds_of(core).len() as i32),
        // GetLastCommand (): 空栈 -1，否则 cmds[count-1]（B02/B06）。
        "GetLastCommand" => int_slot(cmds_of(core).last_command()),
        // GetLastData (): 空栈 -1，否则 datas[count-1]（B03/B06）。
        "GetLastData" => int_slot(cmds_of(core).last_data()),
        // PopLastCommand (): 仅 count>0 时 dec（B04/B07/B08）。
        "PopLastCommand" => {
            let s = current_ai_slot(core);
            core.ai.player(s).cmds.pop();
            null_slot()
        }
        // GetAiPlayer (): 有效 AI agent → 槽号，否则 -1（B10/B11）。
        // `[0x6fbf1854]` 为空（不在 `CAiThread::Run` 内）即无效 agent → -1。
        "GetAiPlayer" => int_slot(core.ai.current_slot.unwrap_or(-1)),
        // MeleeDifficulty (): 0x8000 优先→1，次判 0x10000→3，否则 2（B12–B15）。
        "MeleeDifficulty" => {
            let s = current_ai_slot(core);
            int_slot(core.ai.player(s).melee_difficulty())
        }
        // ===== 发布版空桩（单字节 ret / xor eax,eax; ret） =====
        // 8 枚 Debug*/DisplayText*：单字节 0xC3（无副作用）。
        "DebugS" | "DebugFI" | "DebugUnitID" | "DisplayText" | "DisplayTextI" | "DisplayTextII"
        | "DisplayTextIII" | "DebugBreak" => null_slot(),
        // DoAiScriptDebug / GetEnemyPower：恒返 0（D27）。
        "DoAiScriptDebug" => bool_slot(false),
        "GetEnemyPower" => int_slot(0),
        // SetMeleeAI / SetCampaignAI：0x4000 极性反转（C16）。
        "SetMeleeAI" => {
            let s = current_ai_slot(core);
            core.ai.player(s).set_melee(true);
            null_slot()
        }
        "SetCampaignAI" => {
            let s = current_ai_slot(core);
            core.ai.player(s).set_melee(false);
            null_slot()
        }
        // WaitGetEnemyBase (): 读 +0x2ec（W01/B16）。
        "WaitGetEnemyBase" => {
            let s = current_ai_slot(core);
            bool_slot(core.ai.player(s).wait_get_enemy_base() != 0)
        }
        _ => return None,
    };
    Some(Ok(slot))
}

/// 当前 AI 玩家的命令栈只读视图（缺省空栈）。
fn cmds_of(core: &TickExecCore) -> &crate::world_runtime::ai::CmdStack {
    match core.ai.player_if(core.ai.current_slot.unwrap_or(0)) {
        Some(p) => &p.cmds,
        None => empty_cmds(),
    }
}

static EMPTY_CMDS: std::sync::OnceLock<crate::world_runtime::ai::CmdStack> =
    std::sync::OnceLock::new();

fn empty_cmds() -> &'static crate::world_runtime::ai::CmdStack {
    EMPTY_CMDS.get_or_init(crate::world_runtime::ai::CmdStack::new)
}

/// `CAiThread::OnTimer@0x6f8924a0` 的暂停门（E-0330 Q2.3 / A12）：
/// `[CAiPlayer+0x1d8] != 0`（含负值）→重排 `1.0s`（`0x6fbb81d8`）不执行；
/// `== 0`→放行 Run；空槽→无线程。
///
/// 调用方＝`world_runtime::ai::drive::AiThreadDrive::thread_timer`（`0xd01bf` 的
/// **显式**事件入口——`ScheduleTimer@0x6f892360` 与投递链未取证，产品没有自发
/// 定时源）。本函数只判门、不动运行上下文（上下文切换归驱动的运行窗）。
pub fn on_thread_timer(core: &mut TickExecCore, slot: i32, thread_idx: usize) -> ThreadTimerAction {
    let pause = core.ai.player(slot).pause_count;
    core.ai
        .player(slot)
        .threads
        .thread_mut(thread_idx)
        .map(|t| match t.on_timer(pause) {
            TimerOutcome::Reschedule(secs) => ThreadTimerAction::Reschedule(secs),
            TimerOutcome::Run => ThreadTimerAction::Run,
        })
        .unwrap_or(ThreadTimerAction::NoThread)
}

/// `0xd01bf` 定时回调结果（门判定；重排的执行与 Run 的推进归驱动）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ThreadTimerAction {
    Reschedule(f32),
    Run,
    NoThread,
}

/// 供审计/测试用：确认 `0xd01bf` 归 [`HeartbeatEvent::ThreadTimer`]。
pub fn is_thread_timer_event(id: u32) -> bool {
    HeartbeatEvent::classify(id) == HeartbeatEvent::ThreadTimer
}
