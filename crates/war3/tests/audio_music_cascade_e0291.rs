//! 静音旗停播级联模型验收向量（E-0291 取证注记十六③⑤＋十八④＋二十③；audio
//! 台账轮 100·AUDIO-SILENCECAS-W 2026-12-20·tr-audio 可写刀⑤消费落码）。
//!
//! 证据契约（在档，零新取证——消费窗零 REA job）：
//! - 权威面＝`docs/evidence/e0291.md` 取证注记十六③⑤（级联链与常量面·轮 92）、
//!   注记十八④（判定门/装载臂/停后重装臂 own-body·轮 93）、注记二十③（参数化
//!   重布防体死体候选·轮 94）；callee join＝e0279.md 增补⑳③（L659 收尾体/L655
//!   STOP_INNER/L656 延迟释放体）＋E-0129 事实④。
//! - 摘要检查计数：`evidence/summaries/audio-hitcc-ev.txt` 235/235（sha256
//!   `a521feb3…d034`）/`audio-hitcc2-ev.txt` 223/223（`37d0d330…e58a`）/
//!   `audio-hitcc3-ev.txt` 92/92（`7564da49…e43e`）。
//! - 模型来源＝在库探针 PIN SEQ 机械引用（`evidence/parsers/probe_audio_hitcc_ev.py`
//!   ＋`probe_audio_hitcc2_ev.py`）：模型逐句转录、钉值机械引用，期望值绝不取自
//!   本实现输出（测试内期望表逐条自注记/探针原文转抄）。
//! - 勘误候选（本窗登记）：布防间隔字「0x3d4ccccd=0.08f」注记＝值换算误——f32
//!   解码 0x3d4ccccd＝0.05（0.08f 位形 0x3da3d70a）；hex 三档机读一致＝权威。
//!
//! 验收向量：V0 体锚/extent 钉＋引用站表；V1 旗门等值路 edx 门；V2 差集路判定门
//! 假；V3 差集路级联全链（杀柄序＋双清＋B 停播＋主句柄保持）；V4 旗≠0→装载臂；
//! V5 判定门三臂；V6 停链助手主句柄 0/检查体 0 臂；V7 收尾布防（杀柄反序＋布防
//! 四存储）；V8 B 体停播面；V9 装载臂七臂矩阵；V10 停后重装臂；V11 间隔字勘误
//! 候选机械解码；V12 位字差集联动端到端（进程位字串行闸）＋director 级联链面
//! 回归（轮 104 接线刀翻面·原 regress_director_toggle_unchanged R82 钉形已被替换）。
//! `--nocapture` 输出 `MUSIC-CASCADE` 行。

use war3::audio::category::{self, MusicEntry, WordView, WORD_INITIAL};
use war3::audio::music_cascade;
use war3::audio::music_cascade::{
    finalize_and_arm, flag_gate, load_arm, resume_reload, stop_chain_assistant, stop_predicate,
    stop_single_handle, CascadeEvent, CascadeHooks, GateOutcome, LoadArmOutcome, MusicCascadeState,
    ARM_DELAY_VALUE, BODY_PINS, FN_FLAG_GATE, FN_KILL_HANDLE, FN_LOAD_ARM, FN_MUSIC_LOAD_LIGHT,
    FN_MUSIC_LOOKUP, FN_PARAM_ARM, FN_PLAY_SUBMIT, FN_RESUME_RELOAD, FN_RETRY_HOST, FN_STOP_CHAIN,
    FN_STOP_PREDICATE, FN_STOP_SINGLE, FN_TIMER_ARM, FN_TIMER_CALLBACK, GATE_E9_SITES,
    LOAD_ARM_E9_HOSTS, PREDICATE_E8_HOSTS, RESUMEMUSIC_NATIVE, STOPMUSIC_THUNK,
    STOP_CHAIN_REF_SITES, STOP_SINGLE_REF_SITE, TIMER_INTERVAL_F32, TIMER_INTERVAL_WORD,
};
use war3::audio::{AudioDirector, BackendCall, LoopFrameState, RecordingBackend, StopScope};

/// 类别位字进程单源串行闸（V12 行程共享进程位字；同 `audio_silence_band_e0279_r82`
/// 串行闸形）。
static AUDIO_WORD_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
fn audio_word_guard() -> std::sync::MutexGuard<'static, ()> {
    AUDIO_WORD_LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

// ---------------------------------------------------------------------------
// 注入面替身（检查/杀柄/定时/清核记录 + RecordingBackend 停播面）
// ---------------------------------------------------------------------------

/// 级联替身记录面（检查/杀柄/定时/清核调用序＋事件＋后端停播序＋配置返回值）。
struct Harness {
    checker_ret: u32,
    checker_calls: Vec<u32>,
    kills: Vec<u32>,
    timer_calls: Vec<(u32, u32)>,
    timer_next: u32,
    clear_core_ret: u32,
    clear_core_calls: Vec<u32>,
    events: Vec<CascadeEvent>,
    backend: RecordingBackend,
}

impl Harness {
    fn new() -> Self {
        Self {
            checker_ret: 0,
            checker_calls: Vec::new(),
            kills: Vec::new(),
            timer_calls: Vec::new(),
            timer_next: 0x777,
            clear_core_ret: 0,
            clear_core_calls: Vec::new(),
            events: Vec::new(),
            backend: RecordingBackend::new(),
        }
    }

    /// 停播调用面（BackendCall::Stop 序）。
    fn stops(&self) -> Vec<StopScope> {
        self.backend
            .calls
            .iter()
            .filter_map(|c| match c {
                BackendCall::Stop(s) => Some(*s),
                _ => None,
            })
            .collect()
    }

    /// 布防四存储逐项断言（收尾体形 flag=1／装载臂形 flag=0 由调用方给预期）。
    fn assert_arm(&self, st: &MusicCascadeState, flag: u32, tag: &str, addr: &str) {
        assert_eq!(st.load_failed, 1, "{} [{}]: load_failed", tag, addr);
        assert_eq!(st.arm_delay, ARM_DELAY_VALUE, "{} [{}]: delay", tag, addr);
        assert_eq!(st.arm_flag, flag, "{} [{}]: arm_flag", tag, addr);
        assert_eq!(
            st.armed_handle, self.timer_next,
            "{} [{}]: armed=timer ret",
            tag, addr
        );
        assert_eq!(
            self.timer_calls,
            vec![(FN_TIMER_CALLBACK, TIMER_INTERVAL_WORD)],
            "{} [{}]: timer call shape (ecx=callback, [esp]=interval word)",
            tag,
            addr
        );
    }
}

/// 在调用方作用域展开 CascadeHooks（闭包局部活期＝调用方作用域；各替身闭包按
/// edition 2021 逐字段精确捕获 disjoint 面）。
macro_rules! make_hooks {
    ($h:expr, $name:ident) => {
        let checker_ret = $h.checker_ret;
        let timer_next = $h.timer_next;
        let clear_core_ret = $h.clear_core_ret;
        let mut checker = |x: u32| {
            $h.checker_calls.push(x);
            checker_ret
        };
        let mut kill = |x: u32| $h.kills.push(x);
        let mut timer = |cb: u32, word: u32| {
            $h.timer_calls.push((cb, word));
            timer_next
        };
        let mut clear = |x: u32| {
            $h.clear_core_calls.push(x);
            clear_core_ret
        };
        let mut $name = CascadeHooks {
            checker: &mut checker,
            kill: &mut kill,
            timer_arm: &mut timer,
            clear_core: &mut clear,
            events: &mut $h.events,
            backend: &mut $h.backend,
        };
    };
}

// ---------------------------------------------------------------------------
// V0 体锚/extent 钉＋引用站表（注记十六/十八/二十机读值转抄·绝不取自实现输出）
// ---------------------------------------------------------------------------

/// V0 体 extent/尾形钉表＋上游/引用站表。
#[test]
fn v0_body_pins_and_ref_sites() {
    let expect: [(&str, u32, u32, u32, &str); 10] = [
        // (名, 起, 体长, 指令数, 尾形)——注记十六③⑤/十八④/二十③ 机读值
        ("flag_gate", 0x6f33_9290, 46, 15, "ret_cc2"), // 注记十六③
        ("stop_predicate", 0x6f33_a250, 28, 10, "ret_cc4"), // 注记十八④
        ("stop_chain", 0x6f33_b120, 99, 25, "ret_cc13"), // 注记十六③
        ("stop_single", 0x6f14_4e00, 37, 13, "ret_cc11"), // 注记十六①
        ("finalize_arm", 0x6f33_9be0, 115, 23, "ret_cc13"), // 注记十六③
        ("load_arm", 0x6f33_c360, 182, 49, "ret_cc10"), // 注记十八④
        ("resume_reload", 0x6f33_9af0, 51, 10, "jmp_tail_cc13"), // 注记十八④
        ("param_arm", 0x6f33_9c60, 82, 21, "ret_cc14"), // 注记二十③
        ("checker", 0x6f14_4c10, 15, 7, "ret_cc1"),    // e0279.md:655 join
        ("retry_host", 0x6f33_bb90, 134, 47, "ret_cc10"), // 注记十六③ S6
    ];
    assert_eq!(BODY_PINS.len(), expect.len(), "钉表行数");
    for (pin, (name, start, size, count, kind)) in BODY_PINS.iter().zip(expect.iter()) {
        assert_eq!(pin.name, *name, "体名 [{}]", name);
        assert_eq!(pin.start, *start, "起址 [{}]", name);
        assert_eq!(pin.size, *size, "体长 [{}]", name);
        assert_eq!(pin.count, *count, "指令数 [{}]", name);
        assert_eq!(pin.kind, *kind, "尾形 [{}]", name);
    }
    assert_eq!(FN_FLAG_GATE, 0x6f33_9290);
    assert_eq!(FN_STOP_PREDICATE, 0x6f33_a250);
    assert_eq!(FN_STOP_CHAIN, 0x6f33_b120);
    assert_eq!(FN_STOP_SINGLE, 0x6f14_4e00);
    assert_eq!(FN_LOAD_ARM, 0x6f33_c360);
    assert_eq!(FN_RESUME_RELOAD, 0x6f33_9af0);
    assert_eq!(FN_PARAM_ARM, 0x6f33_9c60);
    assert_eq!(FN_RETRY_HOST, 0x6f33_bb90);
    assert_eq!(
        FN_KILL_HANDLE, 0x6f05_7790,
        "杀柄（e0328/E-0129 既档 join）"
    );
    assert_eq!(FN_TIMER_ARM, 0x6f05_7d50, "定时建柄包装（E-0170）");
    assert_eq!(FN_TIMER_CALLBACK, 0x6f33_08e0, "定时布防回调");
    assert_eq!(FN_PLAY_SUBMIT, 0x6f14_5020, "播放提交（E-0129⑥）");
    assert_eq!(FN_MUSIC_LOOKUP, 0x6f33_b540, "屏乐装载查找（chain 同址）");
    assert_eq!(FN_MUSIC_LOAD_LIGHT, 0x6f33_d840, "装载轻量面");
    assert_eq!(
        STOPMUSIC_THUNK, 0x6f1f_81f0,
        "StopMusic thunk（注记十八③ 正名）"
    );
    assert_eq!(
        RESUMEMUSIC_NATIVE, 0x6f1f_32d0,
        "ResumeMusic native（e0324）"
    );
    assert_eq!(
        GATE_E9_SITES,
        [(0x6f33_9a54, 0x6f33_99d0), (0x6f33_9ae6, 0x6f33_9a60)],
        "旗门 E9 上游恰两站（位字原语 clear/raise 尾跳·注记十六③）"
    );
    assert_eq!(
        PREDICATE_E8_HOSTS,
        [
            0x6f32_9be0,
            0x6f33_08e0,
            0x6f33_9290,
            0x6f33_9be0,
            0x6f33_9c60,
            0x6f33_b670,
            0x6f33_d870
        ],
        "判定门 E8 恰七站宿主（注记十八④）"
    );
    assert_eq!(
        LOAD_ARM_E9_HOSTS,
        [0x6f1f_32d0, 0x6f33_9290, 0x6f33_9af0, 0x6f33_e1c0],
        "装载臂 E9 恰四站宿主（注记十八④）"
    );
    assert_eq!(
        STOP_CHAIN_REF_SITES,
        [
            (0x6f33_0953, 0x6f33_08e0, "E8"),
            (0x6f1f_81f7, 0x6f1f_81f0, "E9"),
            (0x6f33_92b8, 0x6f33_9290, "E9")
        ],
        "停链助手引用恰三站（注记十六③）"
    );
    assert_eq!(
        STOP_SINGLE_REF_SITE, 0x6f33_b17c,
        "B 体唯一引用站（尾调站∈停链助手）"
    );
}

// ---------------------------------------------------------------------------
// V1–V4 旗门/存体（FUN_6f339290 SEQ 15 条转录）
// ---------------------------------------------------------------------------

/// V1 等值路 edx 门：edx==0 纯 ret（零改写零级联零事件）；edx≠0 进存路同分支。
#[test]
fn v1_gate_equal_path_edx_gate() {
    let mut st = MusicCascadeState {
        alt_gate: 1,
        main_handle: 0x1234,
        ..MusicCascadeState::default()
    };
    let mut rig = Harness::new();
    rig.checker_ret = 1; // 若误入级联支会露出
                         // 等值（alt_gate==ecx==1）∧ edx==0 → 纯 ret。
    {
        make_hooks!(rig, hooks);
        let out = flag_gate(&mut st, 1, 0, &mut hooks);
        assert_eq!(out, GateOutcome::Ret, "V1 [0x6f339290] 等值 edx==0 → ret");
    }
    assert_eq!(st.alt_gate, 1, "V1 等值零改写");
    assert!(rig.events.is_empty(), "V1 零事件");
    assert!(rig.checker_calls.is_empty(), "V1 判定门未走");
    assert!(rig.stops().is_empty(), "V1 零停播");
    // 等值 ∧ edx≠0 → 落存站（同值改写）＋按值分支：ecx=1 → 装载臂。
    {
        make_hooks!(rig, hooks);
        let out = flag_gate(&mut st, 1, 1, &mut hooks);
        assert_eq!(
            out,
            GateOutcome::LoadArm,
            "V1 [0x6f339290] 等值 edx≠0 → 存+装载臂"
        );
    }
    assert_eq!(st.alt_gate, 1, "V1 同值改写后值不变");
}

/// V2 差集路 ecx=0＋判定门假 → ret（存旗但零级联零杀柄零停播）。
#[test]
fn v2_gate_clear_predicate_false_is_ret() {
    let mut st = MusicCascadeState {
        alt_gate: 1,
        main_handle: 0x1234,
        armed_handle: 0x111,
        pending_handle: 0x222,
        ..MusicCascadeState::default()
    };
    let mut rig = Harness::new();
    rig.checker_ret = 0;
    {
        make_hooks!(rig, hooks);
        let out = flag_gate(&mut st, 0, 0, &mut hooks);
        assert_eq!(
            out,
            GateOutcome::Ret,
            "V2 [0x6f339290] 旗 0 支判定门假 → ret"
        );
    }
    assert_eq!(st.alt_gate, 0, "V2 旗已存 0");
    assert!(rig.kills.is_empty(), "V2 零杀柄（判定门假零级联）");
    assert!(rig.stops().is_empty(), "V2 零停播");
    assert!(rig.timer_calls.is_empty(), "V2 零布防");
    assert_eq!(
        rig.checker_calls,
        vec![0x1234],
        "V2 判定门检查体调用（ecx=主句柄）"
    );
    assert_eq!(st.armed_handle, 0x111, "V2 布防槽原样（未进停链助手）");
    assert_eq!(st.pending_handle, 0x222, "V2 挂起槽原样");
}

/// V3 差集路 ecx=0＋判定门真 → 停播级联全链（事件序＝判定门检查→杀布防→杀挂起
/// →停链检查→B 停播；armed/pending 双清；主句柄保持）。
#[test]
fn v3_gate_clear_cascade_full_chain() {
    let mut st = MusicCascadeState {
        alt_gate: 1,
        main_handle: 0x1234,
        armed_handle: 0x111,
        pending_handle: 0x222,
        ..MusicCascadeState::default()
    };
    let mut rig = Harness::new();
    rig.checker_ret = 1;
    {
        make_hooks!(rig, hooks);
        let out = flag_gate(&mut st, 0, 0, &mut hooks);
        assert_eq!(
            out,
            GateOutcome::StopCascade,
            "V3 [0x6f339290→0x6f33b120] 级联"
        );
    }
    assert_eq!(st.alt_gate, 0, "V3 旗 0");
    // 杀柄序＝停链助手 SEQ：先布防槽 [0x6fbe61cc] 后挂起槽 [0x6fbe61d0]。
    assert_eq!(
        rig.kills,
        vec![0x111, 0x222],
        "V3 [0x6f33b120] 杀柄序 布防→挂起"
    );
    assert_eq!((st.armed_handle, st.pending_handle), (0, 0), "V3 双清");
    assert_eq!(
        st.main_handle, 0x1234,
        "V3 主句柄保持（B 体 SEQ 零 [0x6fbe5b5c] 写站）"
    );
    assert_eq!(
        rig.checker_calls,
        vec![0x1234, 0x1234],
        "V3 判定门+停链助手各一次检查体（ecx=主句柄）"
    );
    assert_eq!(
        rig.stops(),
        vec![StopScope::Handle(0x1234)],
        "V3 [0x6f144e00→0x6f1712d0] B 停播恰一次（StopScope::Handle 单源复用）"
    );
    assert!(rig.timer_calls.is_empty(), "V3 零布防（入参 0=立即停播支）");
}

/// V4 旗≠0 支 → 装载臂（entry_arg=0；无主句柄+零变体计数 → 轻量面尾跳）。
#[test]
fn v4_gate_raise_load_arm() {
    let mut st = MusicCascadeState {
        alt_gate: 0,
        ..MusicCascadeState::default()
    };
    let mut rig = Harness::new();
    {
        make_hooks!(rig, hooks);
        let out = flag_gate(&mut st, 1, 0, &mut hooks);
        assert_eq!(
            out,
            GateOutcome::LoadArm,
            "V4 [0x6f339290] 旗≠0 支 jmp 装载臂"
        );
    }
    assert_eq!(st.alt_gate, 1, "V4 旗存 1");
    assert_eq!(
        rig.events,
        vec![CascadeEvent::MusicLoadLight],
        "V4 [0x6f33c360→0x6f33d840] 无主句柄+变体计数 0 → 轻量面尾跳"
    );
    assert!(rig.stops().is_empty(), "V4 装载臂零停播");
}

// ---------------------------------------------------------------------------
// V5 判定门三臂（FUN_6f33a250 SEQ 10 条转录）
// ---------------------------------------------------------------------------

/// V5 判定门：主句柄 0→假（零检查体调用）；检查体 0→假；双非零→真。
#[test]
fn v5_predicate_three_arms() {
    let mut rig = Harness::new();
    // 主句柄 0：SEQ `mov ecx,[0x6fbe5b5c]; test; je` 短路（零检查体调用）。
    let st0 = MusicCascadeState::default();
    {
        make_hooks!(rig, hooks);
        assert!(
            !stop_predicate(&st0, &mut hooks),
            "V5 [0x6f33a250] 主句柄 0 → 假"
        );
    }
    assert!(rig.checker_calls.is_empty(), "V5 主句柄 0 短路零检查体调用");
    // 主句柄非零＋检查体 0 → 假。
    let st = MusicCascadeState {
        main_handle: 0x1234,
        ..MusicCascadeState::default()
    };
    rig.checker_ret = 0;
    {
        make_hooks!(rig, hooks);
        assert!(!stop_predicate(&st, &mut hooks), "V5 检查体 0 → 假");
    }
    // 双非零 → 真（`mov eax,1; ret`）。
    rig.checker_ret = 1;
    {
        make_hooks!(rig, hooks);
        assert!(stop_predicate(&st, &mut hooks), "V5 双非零 → 真");
    }
    assert_eq!(
        rig.checker_calls,
        vec![0x1234, 0x1234],
        "V5 检查体实参=主句柄"
    );
}

// ---------------------------------------------------------------------------
// V6–V8 停链助手/收尾布防/B 体
// ---------------------------------------------------------------------------

/// V6 停链助手：主句柄 0 即 ret（零杀柄）；检查体 0 → 杀柄双清后零停播零布防。
#[test]
fn v6_stop_chain_guards() {
    // 主句柄 0：SEQ `cmp [0x6fbe5b5c],0 → je ret`。
    let mut st = MusicCascadeState {
        armed_handle: 0x111,
        pending_handle: 0x222,
        ..MusicCascadeState::default()
    };
    let mut rig = Harness::new();
    {
        make_hooks!(rig, hooks);
        stop_chain_assistant(&mut st, 0, &mut hooks);
    }
    assert!(rig.kills.is_empty(), "V6 主句柄 0 空门零杀柄");
    assert_eq!(
        (st.armed_handle, st.pending_handle),
        (0x111, 0x222),
        "V6 槽原样"
    );
    // 主句柄非零＋检查体 0：杀柄双清照走（SEQ 0x6f33b12c..b15a），停播/布防零。
    let mut st = MusicCascadeState {
        main_handle: 0x1234,
        armed_handle: 0x111,
        pending_handle: 0x222,
        ..MusicCascadeState::default()
    };
    let mut rig = Harness::new();
    rig.checker_ret = 0;
    {
        make_hooks!(rig, hooks);
        stop_chain_assistant(&mut st, 0, &mut hooks);
    }
    assert_eq!(rig.kills, vec![0x111, 0x222], "V6 检查体前杀柄序 布防→挂起");
    assert_eq!((st.armed_handle, st.pending_handle), (0, 0), "V6 双清");
    assert!(rig.stops().is_empty(), "V6 检查体 0 零停播");
    assert!(rig.timer_calls.is_empty(), "V6 检查体 0 零布防");
}

/// V7 收尾布防（FUN_6f339be0 SEQ 23 条）：杀柄反序（先挂起后布防）＋判定门真→
/// 布防四存储（flag=1）＋timer 实参形状；判定门假 → 零布防。
#[test]
fn v7_finalize_arm_shape() {
    let mut st = MusicCascadeState {
        main_handle: 0x1234,
        armed_handle: 0x111,
        pending_handle: 0x222,
        ..MusicCascadeState::default()
    };
    let mut rig = Harness::new();
    rig.checker_ret = 1;
    rig.timer_next = 0x5150;
    {
        make_hooks!(rig, hooks);
        finalize_and_arm(&mut st, &mut hooks);
    }
    assert_eq!(
        rig.kills,
        vec![0x222, 0x111],
        "V7 [0x6f339be0] 杀柄序 挂起→布防（与停链助手机读反序）"
    );
    assert_eq!(st.pending_handle, 0, "V7 挂起槽清零");
    rig.assert_arm(&st, 1, "V7", "0x6f339be0");
    assert_eq!(
        st.armed_handle, 0x5150,
        "V7 布防句柄槽=timer 返回值（先清零后回写 eax·SEQ 0x6f339c08/0x6f339c4d）"
    );
    // 判定门假 → 零布防（杀柄双清照走）。
    let mut st = MusicCascadeState {
        main_handle: 0x1234,
        armed_handle: 0x111,
        pending_handle: 0x222,
        ..MusicCascadeState::default()
    };
    let mut rig = Harness::new();
    rig.checker_ret = 0;
    {
        make_hooks!(rig, hooks);
        finalize_and_arm(&mut st, &mut hooks);
    }
    assert_eq!(rig.kills, vec![0x222, 0x111], "V7 判定门假杀柄照走");
    assert!(rig.timer_calls.is_empty(), "V7 判定门假零布防");
    assert_eq!(st.load_failed, 0, "V7 判定门假零存储");
    assert_eq!(
        (st.armed_handle, st.pending_handle),
        (0, 0),
        "V7 判定门假双清落地（零布防回写）"
    );
}

/// V8 B 体（FUN_6f144e00 SEQ 13 条）：句柄 0 零停播；非零恰一次
/// StopScope::Handle；主句柄不清零。
#[test]
fn v8_stop_single_shape() {
    let st = MusicCascadeState {
        main_handle: 0x1234,
        ..MusicCascadeState::default()
    };
    let mut rig = Harness::new();
    {
        make_hooks!(rig, hooks);
        stop_single_handle(&st, 0, &mut hooks);
    }
    assert!(
        rig.stops().is_empty(),
        "V8 [0x6f144e00] 句柄 0 → 早退零停播"
    );
    {
        make_hooks!(rig, hooks);
        stop_single_handle(&st, 0x1234, &mut hooks);
    }
    assert_eq!(
        rig.stops(),
        vec![StopScope::Handle(0x1234)],
        "V8 [0x6f144e00→0x6f1712d0] 停播恰一次"
    );
    assert_eq!(st.main_handle, 0x1234, "V8 主句柄不清零（SEQ 零写站）");
}

// ---------------------------------------------------------------------------
// V9 装载臂七臂矩阵（FUN_6f33c360 SEQ 49 条转录）
// ---------------------------------------------------------------------------

/// V9 装载臂矩阵：旗 0 早退／清核非零 ret／检查体非零 ret／播放提交 edx 两态＋
/// 重布防旗 0／轻量面／查找全零参。
#[test]
fn v9_load_arm_matrix() {
    // ① 旗 0 → ret（SEQ `cmp [0x6fb6949c],0 → je ret`）。
    let mut st = MusicCascadeState {
        alt_gate: 0,
        music_active: 9,
        main_handle: 0x1234,
        ..MusicCascadeState::default()
    };
    let mut rig = Harness::new();
    {
        make_hooks!(rig, hooks);
        let out = load_arm(&mut st, 1, &mut hooks);
        assert_eq!(out, LoadArmOutcome::Ret, "V9① 旗 0 早退");
    }
    assert!(rig.clear_core_calls.is_empty(), "V9① 清核未走");
    // ② 清核非零 → ret（SEQ `test eax,eax; jne ret`）。
    let mut st = MusicCascadeState {
        alt_gate: 1,
        music_active: 9,
        main_handle: 0x1234,
        ..MusicCascadeState::default()
    };
    let mut rig = Harness::new();
    rig.clear_core_ret = 7;
    {
        make_hooks!(rig, hooks);
        let out = load_arm(&mut st, 1, &mut hooks);
        assert_eq!(out, LoadArmOutcome::Ret, "V9② 清核非零 ret");
    }
    assert_eq!(rig.clear_core_calls, vec![9], "V9② 清核实参=音乐活动门");
    // ③ 检查体非零 → ret（SEQ `jne ret`）。
    let mut st = MusicCascadeState {
        alt_gate: 1,
        main_handle: 0x1234,
        ..MusicCascadeState::default()
    };
    let mut rig = Harness::new();
    rig.checker_ret = 1;
    {
        make_hooks!(rig, hooks);
        let out = load_arm(&mut st, 1, &mut hooks);
        assert_eq!(out, LoadArmOutcome::Ret, "V9③ 检查体非零 ret");
    }
    assert_eq!(
        rig.events,
        vec![CascadeEvent::CheckerCalled(0x1234)],
        "V9③ 播放提交未走（事件流＝检查体调用一次）"
    );
    // ④ 播放提交 entry=0：edx=旗字·零重布防。
    let mut st = MusicCascadeState {
        alt_gate: 1,
        main_handle: 0x1234,
        submit_flag_word: 0xabcd,
        master_object: 0x555,
        ..MusicCascadeState::default()
    };
    let mut rig = Harness::new();
    rig.checker_ret = 0;
    {
        make_hooks!(rig, hooks);
        let out = load_arm(&mut st, 0, &mut hooks);
        assert_eq!(out, LoadArmOutcome::Submitted, "V9④ entry=0 提交后 ret");
    }
    assert_eq!(
        rig.events,
        vec![
            CascadeEvent::CheckerCalled(0x1234),
            CascadeEvent::PlaySubmit {
                handle: 0x1234,
                edx: 0xabcd,
                master_object: 0x555,
                pushed_minus1: -1,
                pushed_eax: 0,
            },
        ],
        "V9④ [0x6f145020] 调用形（ecx=主句柄/edx=[0x6fb694a0]/栈参 {{eax=0,master,−1}}；检查体在前）"
    );
    assert!(rig.timer_calls.is_empty(), "V9④ entry=0 零重布防");
    // ⑤ 播放提交 entry=1：edx=cmovne 覆写（检查体返回 0）＋重布防（布防旗 0）。
    let mut st = MusicCascadeState {
        alt_gate: 1,
        main_handle: 0x1234,
        submit_flag_word: 0xabcd,
        master_object: 0x555,
        ..MusicCascadeState::default()
    };
    let mut rig = Harness::new();
    rig.checker_ret = 0;
    rig.timer_next = 0x5150;
    {
        make_hooks!(rig, hooks);
        let out = load_arm(&mut st, 1, &mut hooks);
        assert_eq!(out, LoadArmOutcome::Rearmed, "V9⑤ entry=1 提交＋重布防");
    }
    assert_eq!(
        rig.events,
        vec![
            CascadeEvent::CheckerCalled(0x1234),
            CascadeEvent::PlaySubmit {
                handle: 0x1234,
                edx: 0,
                master_object: 0x555,
                pushed_minus1: -1,
                pushed_eax: 0,
            },
        ],
        "V9⑤ esi≠0 → cmovne edx,eax（检查体返回 0；检查体在前）"
    );
    rig.assert_arm(&st, 0, "V9⑤", "0x6f33c360 重布防（布防旗 0 异形）");
    // ⑥ 无主句柄＋变体计数 0 → 轻量面尾跳。
    let mut st = MusicCascadeState {
        alt_gate: 1,
        ..MusicCascadeState::default()
    };
    let mut rig = Harness::new();
    {
        make_hooks!(rig, hooks);
        let out = load_arm(&mut st, 1, &mut hooks);
        assert_eq!(out, LoadArmOutcome::MusicLoadLight, "V9⑥ 轻量面");
    }
    assert_eq!(rig.events, vec![CascadeEvent::MusicLoadLight]);
    // ⑦ 无主句柄＋变体计数≠0 → 查找全零参。
    let mut st = MusicCascadeState {
        alt_gate: 1,
        variant_count: 3,
        ..MusicCascadeState::default()
    };
    let mut rig = Harness::new();
    {
        make_hooks!(rig, hooks);
        let out = load_arm(&mut st, 1, &mut hooks);
        assert_eq!(out, LoadArmOutcome::Lookup, "V9⑦ 查找");
    }
    assert_eq!(
        rig.events,
        vec![CascadeEvent::ScreenMusicLookup {
            ecx: 0,
            edx: 0,
            stack: [-1, 0, 0],
        }],
        "V9⑦ [0x6f33b540] 调用形（push 0;push 0;push −1;xor edx;xor ecx）"
    );
}

// ---------------------------------------------------------------------------
// V10 停后重装臂（FUN_6f339af0 SEQ 10 条转录）
// ---------------------------------------------------------------------------

/// V10 停后重装臂：活动门≠0 → 停播+延迟释放+活动门清零→装载臂 entry=1；
/// 活动门 0 → 直通装载臂；装载臂旗 0 早退在重装臂自身逻辑之后。
#[test]
fn v10_resume_reload_shape() {
    // 活动门非零＋旗 1：三事件＋清零＋装载臂走查。
    let mut st = MusicCascadeState {
        alt_gate: 1,
        music_active: 9,
        main_handle: 0x1234,
        ..MusicCascadeState::default()
    };
    let mut rig = Harness::new();
    rig.checker_ret = 1;
    {
        make_hooks!(rig, hooks);
        let out = resume_reload(&mut st, &mut hooks);
        assert_eq!(out, LoadArmOutcome::Ret, "V10 装载臂检查体非零 ret");
    }
    assert_eq!(
        rig.events,
        vec![
            CascadeEvent::StopInner { active: 9, flag: 1 },
            CascadeEvent::ChainRelease(9),
            CascadeEvent::CheckerCalled(0x1234),
        ],
        "V10 [0x6f33d940 edx=1＋0x6f33a300] 事件序（装载臂检查体在后）"
    );
    assert_eq!(st.music_active, 0, "V10 [0x6fbe5b60]=0");
    // 活动门零＋旗 0：直通装载臂旗 0 早退（重装臂自身逻辑先走）。
    let mut st = MusicCascadeState {
        alt_gate: 0,
        ..MusicCascadeState::default()
    };
    let mut rig = Harness::new();
    {
        make_hooks!(rig, hooks);
        let out = resume_reload(&mut st, &mut hooks);
        assert_eq!(out, LoadArmOutcome::Ret, "V10 活动门零直通装载臂旗 0 早退");
    }
    assert!(rig.events.is_empty(), "V10 活动门零零事件");
}

// ---------------------------------------------------------------------------
// V11 间隔字勘误候选机械解码
// ---------------------------------------------------------------------------

/// V11 布防间隔字：hex 0x3d4ccccd 三档机读一致＝权威；f32 解码 0.05（勘误候选＝
/// 证据档「=0.08f」注记值换算误·0.08f 位形 0x3da3d70a）。
#[test]
fn v11_interval_word_float_decode() {
    assert_eq!(
        TIMER_INTERVAL_WORD, 0x3d4c_cccd,
        "间隔字 hex（三档机读一致）"
    );
    let decoded = f32::from_bits(TIMER_INTERVAL_WORD);
    assert_eq!(decoded, TIMER_INTERVAL_F32, "常量与解码一致");
    assert_eq!(decoded, 0.05, "0x3d4ccccd f32 解码＝0.05（非 0.08）");
    assert_eq!(0.08f32.to_bits(), 0x3da3_d70a, "0.08f 位形＝0x3da3d70a");
    println!(
        "MUSIC-CASCADE V11 勘误候选：0x3d4ccccd={}（0.08f=0x3da3d70a·历史节原文不回改）",
        decoded
    );
}

// ---------------------------------------------------------------------------
// V12 位字差集联动端到端＋现行 director 面零漂移回归
// ---------------------------------------------------------------------------

/// V12 位字差集联动：clear(MUSIC)→MusicEntry{rebuild:false}→旗门 ecx=0 差集路
/// 级联停播；raise(MUSIC)→rebuild:true→旗门 ecx=1 差集路装载臂；同值重写零差集
/// 不触发（进程位字串行闸）。
#[test]
fn v12_word_view_diff_drives_gate() {
    let _w = audio_word_guard();
    category::reset_to_initial();
    let view = WordView;
    assert_eq!(view.get(), WORD_INITIAL, "V12 位字初值全开");
    // 清 bit9 → 差集清 → MusicEntry{rebuild:false}＝旗门 ecx=0 停链（R82 差集双态）。
    let applied = view.clear(category::MUSIC);
    assert_eq!(applied.cleared, category::MUSIC, "V12 bit9 差集清");
    assert_eq!(
        applied.music_entry(),
        Some(MusicEntry { rebuild: false }),
        "V12 清位臂→停链入口（category 单源双态）"
    );
    assert_eq!(view.get(), WORD_INITIAL & !category::MUSIC, "V12 位字已清");
    // 端到端：引擎锁存原为 1（旗≠0 域）→ ecx=0 差集路 → 级联停播。
    let mut st = MusicCascadeState {
        alt_gate: 1,
        main_handle: 0x1234,
        armed_handle: 0x111,
        pending_handle: 0x222,
        ..MusicCascadeState::default()
    };
    let mut rig = Harness::new();
    rig.checker_ret = 1;
    {
        make_hooks!(rig, hooks);
        let out = flag_gate(&mut st, 0, 0, &mut hooks);
        assert_eq!(out, GateOutcome::StopCascade, "V12 clear→级联停播");
    }
    assert_eq!(rig.stops(), vec![StopScope::Handle(0x1234)], "V12 停播面");
    // 置位 bit9 → 差集置 → MusicEntry{rebuild:true}＝旗门 ecx=1 装载臂。
    let applied = view.raise(category::MUSIC);
    assert_eq!(
        applied.music_entry(),
        Some(MusicEntry { rebuild: true }),
        "V12 置位臂→重建链入口"
    );
    let mut st = MusicCascadeState {
        alt_gate: 0,
        ..MusicCascadeState::default()
    };
    let mut rig = Harness::new();
    {
        make_hooks!(rig, hooks);
        let out = flag_gate(&mut st, 1, 0, &mut hooks);
        assert_eq!(out, GateOutcome::LoadArm, "V12 raise→装载臂");
    }
    // 同值重写差集空：不再触发（既有 CategoryApply 契约沿守）。
    let applied = view.raise(category::MUSIC);
    assert!(
        !applied.changed() && applied.music_entry().is_none(),
        "V12 同值零差集"
    );
    println!(
        "MUSIC-CASCADE V12 位字={} bit9 差集双态→旗门级联/装载臂 端到端",
        view.get()
    );
}

/// 同域回归：AudioDirector bit9 差集臂级联链面（audio 台账轮 104 AUDIO-HOSTWIRE-W
/// 接线刀翻面——R82 `StopScope::AllMusic`（`FUN_6f33d870` 形）臂已被旗门
/// `FUN_6f339290` 级联链面替换；喂柄级联＋置臂零站＋主句柄不清零机读）。
#[test]
fn regress_director_toggle_cascade_face() {
    let _w = audio_word_guard();
    category::reset_to_initial();
    music_cascade::reset_cascade_state();
    let mut director = AudioDirector {
        backend: RecordingBackend::new(),
        resolver: |_name: &str| -> Option<String> { None },
        master_flags: WordView,
        master_alt_gate: true,
        listener: [0.0; 3],
        cutoff_cap: 0.0,
        loop_frame: LoopFrameState {
            flag: false,
            handle: 0,
        },
        ui_volume: None,
        music_load_failed: false,
        session_present: false,
    };
    // 差集清臂（喂柄 main=0x1234/armed/pending 双槽——轮 100 V3 形）：级联停播面
    // ＝Stop(Handle(0x1234))（替换 R82 AllMusic）；主句柄不清零（B 体 SEQ 零
    // [0x6fbe5b5c] 写站·机读）；armed/pending 双清；锁存镜像清。
    music_cascade::set_cascade_state(MusicCascadeState {
        alt_gate: 1,
        main_handle: 0x1234,
        armed_handle: 0x111,
        pending_handle: 0x222,
        ..MusicCascadeState::default()
    });
    let applied = director.apply_audio_toggle(war3::prefs::AudioToggle {
        pref_id: 0x1a,
        mask: category::MUSIC,
        enable: false,
    });
    assert_eq!(applied.cleared, category::MUSIC);
    assert!(!director.master_alt_gate, "级联链面：差集清→锁存镜像清");
    assert_eq!(
        director.backend.calls,
        vec![BackendCall::Stop(StopScope::Handle(0x1234))],
        "级联链面（FUN_6f339290 形）——R82 AllMusic 臂已替换"
    );
    let st = music_cascade::cascade_state();
    assert_eq!(st.alt_gate, 0, "旗存 [0x6fb6949c]=0");
    assert_eq!(st.main_handle, 0x1234, "B 主句柄不清零（机读）");
    assert_eq!(st.armed_handle, 0, "布防槽双清");
    assert_eq!(st.pending_handle, 0, "挂起槽双清");
    // 差集置臂（装载臂·注记十八④ 旗门旗≠0 支）：检查体接线替身恒 1 →「检查体
    // 非零 ret」SEQ 机读支＝零后端站；锁存镜像置（调用面自 mark 起切片＝
    // RecordingBackend.calls 累积面）。
    let mark = director.backend.calls.len();
    let applied = director.apply_audio_toggle(war3::prefs::AudioToggle {
        pref_id: 0x1a,
        mask: category::MUSIC,
        enable: true,
    });
    assert_eq!(applied.raised, category::MUSIC);
    assert!(director.master_alt_gate, "级联链面：差集置→锁存镜像置");
    assert!(
        director.backend.calls[mark..].is_empty(),
        "置臂＝装载臂检查体非零 ret（SEQ 机读支·零后端站）"
    );
    assert_eq!(
        music_cascade::cascade_state().alt_gate,
        1,
        "旗存 [0x6fb6949c]=1"
    );
    music_cascade::reset_cascade_state();
}
