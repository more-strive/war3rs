//! 静音旗停播级联模型（E-0291 取证注记十六③⑤＋十八④＋二十③；audio 台账轮 100
//! 落码 AUDIO-SILENCECAS-W·tr-audio 可写刀⑤·纯模型层）。
//!
//! ① 定位：类别位字 bit9 清/置原语（R82 已落码 [`super::category::WordView`]
//!    `clear`/`raise` 形）E9 尾跳站 {0x6f339a54/0x6f339ae6} 进入主静音旗
//!    [0x6fb6949c] 写门 `FUN_6f339290`：旗值 0 支＝**停播级联**（判定门
//!    `FUN_6f33a250` → 音乐停链助手 `FUN_6f33b120` → 单句柄停播体 B
//!    `FUN_6f144e00` → stop_sample `FUN_6f1712d0`；检查体未过支延迟重试布防
//!    `FUN_6f339be0`），旗值≠0 支＝装载臂 `FUN_6f33c360`（屏乐装载/播放提交；
//!    common.j ResumeMusic native `0x6f1f32d0` 尾跳同臂）；停后重装臂
//!    `FUN_6f339af0`（`ecx=1` 尾跳装载臂）＝停止后立即重装载语义。JASS native
//!    StopMusic（thunk `0x6f1f81f0`，注记十八③ 正名）尾跳停链助手＝注册分派
//!    间接频道。
//! ② 证据锚：
//!    - 级联链与常量面：`docs/evidence/e0291.md` 取证注记十六③⑤（旗门/停链
//!      助手/B 全 SEQ 钉＋三全局句柄 {0x6fbe61cc/0x6fbe61d0/0x6fbe5b5c}＋杀柄
//!      `FUN_6f057790`〔e0328/E-0129 既档 join〕/定时 `FUN_6f057d50`〔E-0170〕）、
//!      注记十八④（判定门/装载臂/停后重装臂 own-body＋E8/E9 宿主全归容）、
//!      注记二十③（参数化重布防体 `FUN_6f339c60`＝E8/E9/dword 三通道全零＝死体
//!      候选）。
//!    - 摘要：`evidence/summaries/audio-hitcc-ev.txt`（235/235·sha256
//!      `a521feb3…d034`）/`audio-hitcc2-ev.txt`（223/223·`37d0d330…e58a`）/
//!      `audio-hitcc3-ev.txt`（92/92·`7564da49…e43e`）。
//!    - 探针 PIN（SEQ 机读源）：`evidence/parsers/probe_audio_hitcc_ev.py`
//!      （旗门/停链助手/B/收尾体全 SEQ＋位字原语尾跳钉）＋
//!      `probe_audio_hitcc2_ev.py`（判定门/装载臂/停后重装臂 SEQ）。
//!    - callee 既档：`docs/evidence/e0279.md` 增补⑳③（L659 收尾体语义 join／
//!      L655 `FUN_6f33d940` 按旗选类停播体／L656 `FUN_6f33a300` 延迟释放体）、
//!      `docs/evidence/e0129.md` 事实④（清挂起/定时/停止链）、E-0170。
//! ③ 机械转录：七体逐句（[`BODY_PINS`] 钉表＋各转录函数按 SEQ 分支方向逐条
//!    落码）——等值路 edx 门、杀柄序（停链助手布防→挂起／收尾体挂起→布防，
//!    机读反序）、布防旗 1/0 异形（收尾体 1／装载臂重布防 0）、主句柄不清零
//!    （B 体 SEQ 零 [0x6fbe5b5c] 写站）均机读承载。停播面走
//!    [`AudioBackend::stop`]（[`StopScope::Handle`]＝`FUN_6f1712d0` 形单源复用）；
//!    未证语义 callee（检查体/杀柄/定时/清核/播放提交/查找）注入替身＋事件承载。
//! ④ 勘误候选＋未决（不补猜）：
//!    - **勘误候选＝布防间隔字「0x3d4ccccd=0.08f」注记**：hex 三档（E-0129 事实
//!      ④/e0279 增补⑳③/注记十六）机读一致，f32 解码＝0.05（0.08f 位形
//!      0x3da3d70a）＝值换算误；历史节原文不回改，本窗消费注记登记
//!      （[`TIMER_INTERVAL_WORD`]/[`TIMER_INTERVAL_F32`]）。
//!    - 检查体 `FUN_6f144c10`（15B/7 ret_cc1·callee 0x6f170260）＝e0279 增补⑳③
//!      「C1/C2/C3 共同判定门源，全库高频」，本体语义未证→[`CascadeHooks::checker`]
//!      注入替身。
//!    - 旗门第二实参 edx（SEQ `test edx,edx; je ret` 等值路门）业务语义未证→
//!      转录为显式参数；位字原语尾跳站实参态（ecx/edx）未证→宿主接线取 edx=0
//!      ＝等值零联动面（轮 104 接线刀·登记未决承沿留③）。
//!    - 播放提交旗字 [0x6fb694a0]（[`SUBMIT_FLAG_WORD`]）、清核 `FUN_6f32df30`/
//!      装载轻量面 `FUN_6f33d840`/查找实参语义→事件承载不解释；JASS native 面
//!      （StopMusic/ResumeMusic）入口实参态未证；`FUN_6f339c60` 死体候选运行期
//!      间接通道沿留（注记二十③ 承原样）。
//! ⑤ 承载边界（audio 台账轮 104 AUDIO-HOSTWIRE-W 接线刀裁决落档）：状态＝**进程级
//!    单源** [`CASCADE_STATE`]（引擎侧旗 [0x6fb6949c]/主句柄 [0x6fbe5b5c]/挂起
//!    [0x6fbe61d0]/布防槽 [0x6fbe61cc] 全为进程全局·地址锚在档；产品不持逐实例
//!    副本＝[`super::category::WordView`] 承载形乙同族，轮 82 先例）；
//!    [`super::AudioDirector`] 零级联字段（`master_alt_gate: bool`＝单源读出镜像，
//!    同步点＝`apply_audio_toggle` 接线站）；bit9 停链臂已由 `FUN_6f33d870` 形
//!    （`StopScope::AllMusic`）换级联链面（旗门 `FUN_6f339290` 形·R82 全停面沿守
//!    `leave_screen`/`stop_screen_music`）；临界区（[`CS_OBJECT_B`]·EnterCS
//!    `0x6f1577e0`/LeaveCS `0x6f158440`）单线程模型不仿真；运行期/真设备归
//!    TR-HARNESS。

use super::backend::{AudioBackend, StopScope};
use super::global::{MASTER_ALT_GATE, MASTER_FLAGS, MUSIC_HANDLES, PENDING_MUSIC};

// ---------------------------------------------------------------------------
// 体址/extent 钉表（注记十六/十八/二十机读值；SEQ 源＝探针 PIN）
// ---------------------------------------------------------------------------

/// 旗门/存体 `FUN_6f339290`（主静音旗 [0x6fb6949c] 写门·46B/15 ret_cc2·位字原语
/// E9 尾跳目标；[`super::category::MUSIC_ENTRY`] 同址）。
pub const FN_FLAG_GATE: u32 = 0x6f33_9290;
/// 判定门 `FUN_6f33a250`（28B/10 ret_cc4·「主句柄在∧检查体通过」谓词）。
pub const FN_STOP_PREDICATE: u32 = 0x6f33_a250;
/// 音乐停链助手 `FUN_6f33b120`（99B/25 ret_cc13·三全局句柄面）。
pub const FN_STOP_CHAIN: u32 = 0x6f33_b120;
/// 单句柄停播体 B `FUN_6f144e00`（37B/13 ret_cc11）。
pub const FN_STOP_SINGLE: u32 = 0x6f14_4e00;
/// 收尾体/定时布防 `FUN_6f339be0`（115B/23 ret_cc13；e0279 增补⑳③ L659 join）。
pub const FN_FINALIZE_ARM: u32 = 0x6f33_9be0;
/// 装载臂 `FUN_6f33c360`（182B/49 ret_cc10·E8 零＝纯尾跳频道）。
pub const FN_LOAD_ARM: u32 = 0x6f33_c360;
/// 停后重装臂 `FUN_6f339af0`（51B/10 jmp_tail_cc13·停止后立即重装载语义）。
pub const FN_RESUME_RELOAD: u32 = 0x6f33_9af0;
/// 参数化重布防体 `FUN_6f339c60`（82B/21 ret_cc14·三通道全零死体候选·注记二十③；
/// 判定门→主句柄门→`FUN_6f145a20`→重布防（[0x6fbe61d4]=esi 参数化延时））。
pub const FN_PARAM_ARM: u32 = 0x6f33_9c60;
/// 检查体 `FUN_6f144c10`（15B/7 ret_cc1·共同判定门源·本体语义未证）。
pub const FN_CHECKER: u32 = 0x6f14_4c10;
/// 收尾体布防宿主 `FUN_6f33bb90`（134B/47 ret_cc10·ptm·站 0x6f33bc0c→收尾体；
/// e0279.md:655 `FUN_6f33d940` 九站 caller 族机读复验）。
pub const FN_RETRY_HOST: u32 = 0x6f33_bb90;
/// 杀柄原语 `FUN_6f057790`（e0328/E-0129 既档 join）。
pub const FN_KILL_HANDLE: u32 = 0x6f05_7790;
/// 定时建柄包装 `FUN_6f057d50`（E-0170 既档）。
pub const FN_TIMER_ARM: u32 = 0x6f05_7d50;
/// 定时布防回调 `FUN_6f3308e0`（306B/72 ret_cc14·收尾体定时布防回调＝运行期可达
/// 频道·注记十六③）。
pub const FN_TIMER_CALLBACK: u32 = 0x6f33_08e0;
/// stop_sample+set_sample_volume `FUN_6f1712d0`（e0129⑧ 既档 join）。
pub const FN_STOP_SAMPLE: u32 = 0x6f17_12d0;
/// 播放提交原语 `FUN_6f145020`（E-0129⑥ 既档 join）。
pub const FN_PLAY_SUBMIT: u32 = 0x6f14_5020;
/// 屏乐装载轻量面 `FUN_6f33d840`（35B/11 ret_cc13）。
pub const FN_MUSIC_LOAD_LIGHT: u32 = 0x6f33_d840;
/// 清核 `FUN_6f32df30`（25B/10 ret_cc7·轻量面·语义未证）。
pub const FN_CLEAR_CORE: u32 = 0x6f32_df30;
/// 延迟释放/引用计数体 `FUN_6f33a300`（60B/9blk·e0279 增补⑳③ L656）。
pub const FN_CHAIN_RELEASE: u32 = 0x6f33_a300;
/// Miles shutdown 邻域 `FUN_6f145a20`（49B/16·轮 94 新钉）。
pub const FN_MILES_NEIGHBOR: u32 = 0x6f14_5a20;
/// 屏乐装载查找 `FUN_6f33b540`（[`super::chain::SCREEN_MUSIC_LOOKUP`] 同址）。
pub const FN_MUSIC_LOOKUP: u32 = super::chain::SCREEN_MUSIC_LOOKUP;
/// 按旗选类停播体 `FUN_6f33d940`（[`super::chain::STOP_INNER`] 同址）。
pub const FN_STOP_INNER: u32 = super::chain::STOP_INNER;
/// JASS native StopMusic 实现 thunk（12B/5 jmp_tail_cc4·注记十八③ 正名·
/// 注册分派间接频道）。
pub const STOPMUSIC_THUNK: u32 = 0x6f1f_81f0;
/// common.j ResumeMusic native（e0324 既档·E9 尾跳装载臂）。
pub const RESUMEMUSIC_NATIVE: u32 = 0x6f1f_32d0;
/// B 体临界区对象（EnterCS `0x6f1577e0`/LeaveCS `0x6f158440`；单线程模型不仿真）。
pub const CS_OBJECT_B: u32 = 0x6fbd_a770;

/// 一条体 extent/尾形钉（[`BODY_PINS`] 行；注记十六/十八/二十机读值）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BodyPin {
    /// 体名（转录函数对位）。
    pub name: &'static str,
    /// 起址。
    pub start: u32,
    /// 体长（字节）。
    pub size: u32,
    /// 指令数。
    pub count: u32,
    /// 尾形（探针 kind）。
    pub kind: &'static str,
}

/// 体 extent/尾形钉表（机读；sha256 见任务记录 `.zcode/plans/audio-silencecas-w-20261220.md`）。
pub const BODY_PINS: [BodyPin; 10] = [
    BodyPin {
        name: "flag_gate",
        start: 0x6f33_9290,
        size: 46,
        count: 15,
        kind: "ret_cc2",
    },
    BodyPin {
        name: "stop_predicate",
        start: 0x6f33_a250,
        size: 28,
        count: 10,
        kind: "ret_cc4",
    },
    BodyPin {
        name: "stop_chain",
        start: 0x6f33_b120,
        size: 99,
        count: 25,
        kind: "ret_cc13",
    },
    BodyPin {
        name: "stop_single",
        start: 0x6f14_4e00,
        size: 37,
        count: 13,
        kind: "ret_cc11",
    },
    BodyPin {
        name: "finalize_arm",
        start: 0x6f33_9be0,
        size: 115,
        count: 23,
        kind: "ret_cc13",
    },
    BodyPin {
        name: "load_arm",
        start: 0x6f33_c360,
        size: 182,
        count: 49,
        kind: "ret_cc10",
    },
    BodyPin {
        name: "resume_reload",
        start: 0x6f33_9af0,
        size: 51,
        count: 10,
        kind: "jmp_tail_cc13",
    },
    BodyPin {
        name: "param_arm",
        start: 0x6f33_9c60,
        size: 82,
        count: 21,
        kind: "ret_cc14",
    },
    BodyPin {
        name: "checker",
        start: 0x6f14_4c10,
        size: 15,
        count: 7,
        kind: "ret_cc1",
    },
    BodyPin {
        name: "retry_host",
        start: 0x6f33_bb90,
        size: 134,
        count: 47,
        kind: "ret_cc10",
    },
];

/// 旗门 E9 上游恰两站 {站, 宿主}（位字原语尾跳·注记十六③机读）。
pub const GATE_E9_SITES: [(u32, u32); 2] = [
    (0x6f33_9a54, 0x6f33_99d0), // clear 体（R82 WordView.clear 原语形）
    (0x6f33_9ae6, 0x6f33_9a60), // raise 体
];
/// 判定门 E8 恰七站宿主（注记十八④ 全归容）。
pub const PREDICATE_E8_HOSTS: [u32; 7] = [
    0x6f32_9be0, // e0213:573 同体邻
    0x6f33_08e0, // 定时布防回调
    0x6f33_9290, // 旗门
    0x6f33_9be0, // 收尾体
    0x6f33_9c60, // 参数化重布防（死体候选）
    0x6f33_b670, // e0129④ 清挂起句柄
    0x6f33_d870, // e0129④ 音乐全停
];
/// 装载臂 E9 恰四站宿主（注记十八④·E8 零＝纯尾跳频道）。
pub const LOAD_ARM_E9_HOSTS: [u32; 4] = [
    0x6f1f_32d0, // common.j ResumeMusic native
    0x6f33_9290, // 旗门旗≠0 支
    0x6f33_9af0, // 停后重装臂
    0x6f33_e1c0, // e0213:573 门桩
];
/// 停链助手引用恰三站 {站, 宿主, 通道}（注记十六③）。
pub const STOP_CHAIN_REF_SITES: [(u32, u32, &'static str); 3] = [
    (0x6f33_0953, 0x6f33_08e0, "E8"), // 定时布防回调＝运行期可达频道
    (0x6f1f_81f7, 0x6f1f_81f0, "E9"), // StopMusic thunk＝注册分派间接频道
    (0x6f33_92b8, 0x6f33_9290, "E9"), // 旗门旗==0 支尾调
];
/// B 体唯一引用站（尾调站∈停链助手·E8/dword 全零＝可达性全挂宿主）。
pub const STOP_SINGLE_REF_SITE: u32 = 0x6f33_b17c;

// ---------------------------------------------------------------------------
// 全局锚（引擎进程全局；新锚四件＋同址既档别名）
// ---------------------------------------------------------------------------

/// 主静音旗 [0x6fb6949c]（[`MASTER_ALT_GATE`] 同址＝屏乐独立锁存·注记十六读法
/// 「主静音旗」；`FUN_6f339290` 写）。
pub const MAIN_MUTE_FLAG: u32 = MASTER_ALT_GATE;
/// 主句柄 [0x6fbe5b5c]（[`MUSIC_HANDLES`] 同址）。
pub const MAIN_HANDLE: u32 = MUSIC_HANDLES;
/// 挂起句柄 [0x6fbe61d0]（[`PENDING_MUSIC`] 同址）。
pub const PENDING_HANDLE: u32 = PENDING_MUSIC;
/// 布防句柄槽 [0x6fbe61cc]（定时建柄返回值写站·新锚；三全局句柄族第三件）。
pub const ARMED_HANDLE: u32 = 0x6fbe_61cc;
/// 布防延时槽 [0x6fbe61d4]（收尾体/装载臂写 0x3e8；参数化重布防体写 esi·未证）。
pub const ARM_DELAY: u32 = 0x6fbe_61d4;
/// 布防旗槽 [0x6fbe5b54]（收尾体写 1／装载臂重布防写 0＝机读异形）。
pub const ARM_FLAG: u32 = 0x6fbe_5b54;
/// 布防延时值 0x3e8＝1000（收尾体/装载臂同值机读）。
pub const ARM_DELAY_VALUE: u32 = 0x3e8;
/// 布防间隔字 0x3d4ccccd（收尾体/装载臂同值机读·f32 解码 [`TIMER_INTERVAL_F32`]）。
pub const TIMER_INTERVAL_WORD: u32 = 0x3d4c_cccd;
/// 间隔字 f32 解码＝0.05（**勘误候选**：证据档「=0.08f」注记值换算误——0.08f 位形
/// 0x3da3d70a；hex 三档机读一致＝权威，历史节原文不回改，见模块头 ④）。
pub const TIMER_INTERVAL_F32: f32 = 0.05;
/// 播放提交 edx 实参旗字 [0x6fb694a0]（装载臂 `mov edx,[0x6fb694a0]`·语义未证新锚；
/// category.rs 文件镜像读法注记「邻字段 0x6fb694a0」同址）。
pub const SUBMIT_FLAG_WORD: u32 = 0x6fb6_94a0;
/// 类别位字 [0x6fb694a4]（[`MASTER_FLAGS`] 同址·R82 进程单源承载）。
pub const MASTER_WORD: u32 = MASTER_FLAGS;

// ---------------------------------------------------------------------------
// 状态镜像＋注入面＋事件
// ---------------------------------------------------------------------------

/// 级联状态镜像（引擎进程全局 DAT_ 系的产品承载＝**进程级单源**
/// [`CASCADE_STATE`] 的镜像结构；承载形裁决＝轮 104 接线刀，见模块头 ⑤）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MusicCascadeState {
    /// 主静音旗 [0x6fb6949c]。
    pub alt_gate: u32,
    /// 主句柄 [0x6fbe5b5c]。
    pub main_handle: u32,
    /// 挂起句柄 [0x6fbe61d0]。
    pub pending_handle: u32,
    /// 布防句柄槽 [0x6fbe61cc]。
    pub armed_handle: u32,
    /// 布防延时槽 [0x6fbe61d4]。
    pub arm_delay: u32,
    /// 布防旗槽 [0x6fbe5b54]。
    pub arm_flag: u32,
    /// 音乐活动门 [0x6fbe5b60]（[`super::global::MUSIC_ACTIVE`] 同址）。
    pub music_active: u32,
    /// 装载失败旗标 [0x6fb69494]（[`super::global::MUSIC_LOAD_FAILED`] 同址）。
    pub load_failed: u32,
    /// 变体收集计数 [0x6fbe5f7c]（[`super::global::VARIANT_COUNT`] 同址）。
    pub variant_count: u32,
    /// 播放提交 edx 旗字 [0x6fb694a0]（语义未证·原样透传）。
    pub submit_flag_word: u32,
    /// master 对象指针 [0x6fb69490]（[`super::global::MASTER_OBJECT`] 同址）。
    pub master_object: u32,
}

/// 一次级联内 callee 面的可观察事件（未证语义原语＝事件承载不解释；停播面走
/// [`AudioBackend::stop`] 不进事件）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CascadeEvent {
    /// 检查体 `FUN_6f144c10` 调用（实参＝主句柄；三个调用面共用记录）。
    CheckerCalled(u32),
    /// 播放提交 `FUN_6f145020`（装载臂主句柄支：ecx=主句柄/edx=旗字或 cmovne
    /// 覆写〔esi≠0→检查体返回 0〕/栈参 {eax=0, master 对象, −1}）。
    PlaySubmit {
        handle: u32,
        edx: u32,
        master_object: u32,
        pushed_minus1: i32,
        pushed_eax: u32,
    },
    /// 屏乐装载查找 `FUN_6f33b540`（装载臂无主句柄支：ecx=0/edx=0/栈参 {−1,0,0}）。
    ScreenMusicLookup { ecx: u32, edx: u32, stack: [i32; 3] },
    /// 装载轻量面 `FUN_6f33d840` 尾跳（无主句柄支·变体计数 0）。
    MusicLoadLight,
    /// 清核 `FUN_6f32df30` 调用（装载臂·ecx=音乐活动门）。
    ClearCore(u32),
    /// 按旗选类停播 `FUN_6f33d940`（停后重装臂·edx=1；本体语义 e0279 增补⑳③ L655）。
    StopInner { active: u32, flag: u32 },
    /// 延迟释放/引用计数体 `FUN_6f33a300`（停后重装臂）。
    ChainRelease(u32),
}

/// 级联注入面（未证语义原语替身＋事件记录＋停播后端）。
pub struct CascadeHooks<'a> {
    /// 检查体 `FUN_6f144c10` 替身（实参＝主句柄；返回非零＝通过）。
    pub checker: &'a mut dyn FnMut(u32) -> u32,
    /// 杀柄原语 `FUN_6f057790` 替身（产品自由面·e0328/E-0129 既档）。
    pub kill: &'a mut dyn FnMut(u32),
    /// 定时建柄包装 `FUN_6f057d50` 替身（调用形 ecx=回调 `FUN_6f3308e0`/edx=0/
    /// [esp]=间隔字·两站同形机读；返回值写布防句柄槽）。
    pub timer_arm: &'a mut dyn FnMut(u32, u32) -> u32,
    /// 清核 `FUN_6f32df30` 替身（返回非零＝装载臂 ret 门）。
    pub clear_core: &'a mut dyn FnMut(u32) -> u32,
    /// 事件记录。
    pub events: &'a mut Vec<CascadeEvent>,
    /// 停播后端（B 体 `FUN_6f1712d0` 面＝[`StopScope::Handle`] 单源复用）。
    pub backend: &'a mut dyn AudioBackend,
}

/// 旗门/存体 `FUN_6f339290` 的分支产物。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GateOutcome {
    /// 等值路 edx==0 纯 ret／判定门零支 ret（零级联）。
    Ret,
    /// 停播级联（判定门通过→停链助手 [`FN_STOP_CHAIN`]）。
    StopCascade,
    /// 装载臂（旗≠0 支 [`FN_LOAD_ARM`]·entry_arg=0）。
    LoadArm,
}

/// 装载臂 `FUN_6f33c360` 的分支产物。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoadArmOutcome {
    /// 早退门/检查体非零/清核非零支 ret。
    Ret,
    /// 播放提交已发（entry_arg==0 支·零重布防）。
    Submitted,
    /// 播放提交已发＋定时重布防（entry_arg≠0 支·布防旗 0）。
    Rearmed,
    /// 装载轻量面尾跳（无主句柄·变体计数 0）。
    MusicLoadLight,
    /// 屏乐装载查找已发（无主句柄·变体计数≠0）。
    Lookup,
}

fn call_checker(handle: u32, hooks: &mut CascadeHooks) -> u32 {
    hooks.events.push(CascadeEvent::CheckerCalled(handle));
    (hooks.checker)(handle)
}

/// 判定门 [`FN_STOP_PREDICATE`] 转录（SEQ 10 条）：主句柄非零 ∧ 检查体通过。
pub fn stop_predicate(st: &MusicCascadeState, hooks: &mut CascadeHooks) -> bool {
    if st.main_handle == 0 {
        return false;
    }
    call_checker(st.main_handle, hooks) != 0
}

/// 旗门分支（SEQ 0x6f3392a2 起）：ecx==0 → 判定门/停链级联；ecx≠0 → 装载臂。
fn gate_branch(st: &mut MusicCascadeState, ecx: u32, hooks: &mut CascadeHooks) -> GateOutcome {
    if ecx == 0 {
        // call 0x6f33a250; test eax,eax; je ret; xor ecx,ecx; jmp 0x6f33b120
        if stop_predicate(st, hooks) {
            stop_chain_assistant(st, 0, hooks);
            GateOutcome::StopCascade
        } else {
            GateOutcome::Ret
        }
    } else {
        // xor ecx,ecx; jmp 0x6f33c360（装载臂 entry_arg=0）
        load_arm(st, 0, hooks);
        GateOutcome::LoadArm
    }
}

/// 旗门/存体 [`FN_FLAG_GATE`] 转录（SEQ 15 条）：ecx=新旗值；edx=第二实参
/// （等值路门·业务语义未证——非零时等值亦进存路）。
///
/// - `alt_gate != ecx`：存旗（`mov [0x6fb6949c],ecx`）后按新值分支；
/// - 等值且 edx==0：纯 ret（零改写零级联）；
/// - 等值且 edx≠0：落存站（同值改写）后同分支。
pub fn flag_gate(
    st: &mut MusicCascadeState,
    ecx: u32,
    edx: u32,
    hooks: &mut CascadeHooks,
) -> GateOutcome {
    if st.alt_gate != ecx {
        // jne 0x6f33929c 存
        st.alt_gate = ecx;
        gate_branch(st, ecx, hooks)
    } else if edx == 0 {
        // test edx,edx; je 0x6f3392bd(ret)
        GateOutcome::Ret
    } else {
        // 等值路 edx≠0 → 落 0x6f33929c 存（同值改写）＋同分支
        st.alt_gate = ecx;
        gate_branch(st, ecx, hooks)
    }
}

/// 音乐停链助手 [`FN_STOP_CHAIN`] 转录（SEQ 25 条）：`entry_arg`＝ecx 入参
/// （旗门尾调=0·native 面实参态未证）。
///
/// 主句柄空门 ret；杀柄（**先布防槽后挂起槽**·机读序）＋双清；检查体（ecx=主
/// 句柄）零→ret；非零→`test esi`：≠0→收尾布防 [`FN_FINALIZE_ARM`]（`jne` 旗臂），
/// ==0→尾调 B [`FN_STOP_SINGLE`]（ecx=主句柄重载）。
pub fn stop_chain_assistant(st: &mut MusicCascadeState, entry_arg: u32, hooks: &mut CascadeHooks) {
    if st.main_handle == 0 {
        return; // cmp [0x6fbe5b5c],0 → je ret
    }
    let armed = st.armed_handle;
    if armed != 0 {
        (hooks.kill)(armed); // call 0x6f057790（布防槽）
    }
    let pending = st.pending_handle;
    st.armed_handle = 0; // mov [0x6fbe61cc],0
    if pending != 0 {
        (hooks.kill)(pending); // call 0x6f057790（挂起槽）
    }
    let main = st.main_handle; // mov ecx,[0x6fbe5b5c] 重载
    st.pending_handle = 0; // mov [0x6fbe61d0],0
    if call_checker(main, hooks) == 0 {
        return; // test eax,eax; je ret
    }
    if entry_arg != 0 {
        // jne 0x6f339be0 旗臂
        finalize_and_arm(st, hooks);
        return;
    }
    // mov ecx,[0x6fbe5b5c]; jmp 0x6f144e00
    let main = st.main_handle;
    stop_single_handle(st, main, hooks);
}

/// 单句柄停播体 B [`FN_STOP_SINGLE`] 转录（SEQ 13 条）：句柄空门早退；
/// EnterCS([`CS_OBJECT_B`]) → [`AudioBackend::stop`]（[`StopScope::Handle`]＝
/// `FUN_6f1712d0` 形）→ LeaveCS 尾跳。**主句柄不清零**（SEQ 零 [0x6fbe5b5c]
/// 写站·机读）；临界区单线程模型不仿真（模块头 ⑤）。
pub fn stop_single_handle(_st: &MusicCascadeState, handle: u32, hooks: &mut CascadeHooks) {
    if handle == 0 {
        return; // test esi,esi → je ret
    }
    hooks.backend.stop(&StopScope::Handle(handle)); // call 0x6f1712d0(handle)
}

/// 收尾体/定时布防 [`FN_FINALIZE_ARM`] 转录（SEQ 23 条；e0279 增补⑳③ L659 语义
/// join）：杀柄（**先挂起槽后布防槽**·与停链助手反序·机读）＋双清；判定门不过→
/// ret；过→布防四存储 `[0x6fb69494]=1＋[0x6fbe61d4]=0x3e8＋[0x6fbe5b54]=1`＋
/// 定时（ecx=`FUN_6f3308e0`·间隔字 0x3d4ccccd）→布防句柄槽=返回值。
pub fn finalize_and_arm(st: &mut MusicCascadeState, hooks: &mut CascadeHooks) {
    let pending = st.pending_handle;
    if pending != 0 {
        (hooks.kill)(pending); // call 0x6f057790（挂起槽）
    }
    let armed = st.armed_handle;
    st.pending_handle = 0; // mov [0x6fbe61d0],0
    if armed != 0 {
        (hooks.kill)(armed); // call 0x6f057790（布防槽）
    }
    st.armed_handle = 0; // mov [0x6fbe61cc],0
    if !stop_predicate(st, hooks) {
        return; // test eax,eax; je ret（零布防）
    }
    st.load_failed = 1; // mov [0x6fb69494],1
    st.arm_delay = ARM_DELAY_VALUE; // mov [0x6fbe61d4],0x3e8
    st.arm_flag = 1; // mov [0x6fbe5b54],1
    let armed = (hooks.timer_arm)(FN_TIMER_CALLBACK, TIMER_INTERVAL_WORD);
    st.armed_handle = armed; // mov [0x6fbe61cc],eax
}

/// 装载臂 [`FN_LOAD_ARM`] 转录（SEQ 49 条）：`entry_arg`＝ecx 入参
/// （旗门旗≠0 支=0／停后重装臂=1·native 面实参态未证）。
///
/// 主静音旗==0 早退；音乐活动门≠0→清核（返非零 ret）；主句柄≠0→检查体（非零
/// ret／零→播放提交：edx=[`SUBMIT_FLAG_WORD`]·esi≠0 时 `cmovne edx,eax`＝检查体
/// 返回 0·栈参 {eax=0·master 对象·−1}；esi==0→ret·esi≠0→定时重布防
/// **布防旗 0**）；主句柄==0→变体计数 0→轻量面尾跳，≠0→查找全零参调用。
pub fn load_arm(
    st: &mut MusicCascadeState,
    entry_arg: u32,
    hooks: &mut CascadeHooks,
) -> LoadArmOutcome {
    if st.alt_gate == 0 {
        return LoadArmOutcome::Ret; // cmp [0x6fb6949c],0 → je ret
    }
    if st.music_active != 0 {
        hooks.events.push(CascadeEvent::ClearCore(st.music_active)); // call 0x6f32df30
        if (hooks.clear_core)(st.music_active) != 0 {
            return LoadArmOutcome::Ret; // test eax,eax; jne ret
        }
    }
    if st.main_handle != 0 {
        let check = call_checker(st.main_handle, hooks); // call 0x6f144c10
        if check != 0 {
            return LoadArmOutcome::Ret; // test eax,eax; jne ret
        }
        // 播放提交支（检查体返回恒 0＝本支前提）
        let edx = if entry_arg != 0 {
            check // cmovne edx,eax（esi≠0→检查体返回 0）
        } else {
            st.submit_flag_word // mov edx,[0x6fb694a0]
        };
        hooks.events.push(CascadeEvent::PlaySubmit {
            handle: st.main_handle, // mov ecx,[0x6fbe5b5c]
            edx,
            master_object: st.master_object, // push [0x6fb69490]
            pushed_minus1: -1,               // push -1
            pushed_eax: check,               // push eax（=0）
        }); // call 0x6f145020
        if entry_arg == 0 {
            return LoadArmOutcome::Submitted; // test esi,esi → je ret
        }
        // 定时重布防同族形（esi≠0·与收尾体差＝布防旗 0）
        st.load_failed = 1; // mov [0x6fb69494],1
        st.arm_delay = ARM_DELAY_VALUE; // mov [0x6fbe61d4],0x3e8
        st.arm_flag = 0; // mov [0x6fbe5b54],0
        let armed = (hooks.timer_arm)(FN_TIMER_CALLBACK, TIMER_INTERVAL_WORD);
        st.armed_handle = armed; // mov [0x6fbe61cc],eax
        return LoadArmOutcome::Rearmed;
    }
    // 无主句柄支
    if st.variant_count == 0 {
        hooks.events.push(CascadeEvent::MusicLoadLight); // pop esi; jmp 0x6f33d840
        return LoadArmOutcome::MusicLoadLight;
    }
    hooks.events.push(CascadeEvent::ScreenMusicLookup {
        ecx: 0,
        edx: 0,
        stack: [-1, 0, 0],
    }); // push 0;push 0;push -1;xor edx,edx;xor ecx,ecx; call 0x6f33b540
    LoadArmOutcome::Lookup
}

/// 停后重装臂 [`FN_RESUME_RELOAD`] 转录（SEQ 10 条·注记十八④「停止后立即重装载
/// 语义」）：音乐活动门≠0→按旗选类停播（edx=1）＋延迟释放＋活动门清零；尾
/// `mov ecx,1` 尾跳装载臂（entry_arg=1）。
pub fn resume_reload(st: &mut MusicCascadeState, hooks: &mut CascadeHooks) -> LoadArmOutcome {
    if st.music_active != 0 {
        hooks.events.push(CascadeEvent::StopInner {
            active: st.music_active,
            flag: 1,
        }); // mov edx,1; call 0x6f33d940
        hooks
            .events
            .push(CascadeEvent::ChainRelease(st.music_active)); // mov ecx,[0x6fbe5b60]; call 0x6f33a300
        st.music_active = 0; // mov [0x6fbe5b60],0
    }
    load_arm(st, 1, hooks) // mov ecx,1; jmp 0x6f33c360
}

// ---------------------------------------------------------------------------
// 宿主承载：级联状态进程级单源（轮 104 AUDIO-HOSTWIRE-W 承载形裁决——
// [`super::category::WordView`] 承载形乙同族·轮 82 先例）
// ---------------------------------------------------------------------------

impl MusicCascadeState {
    /// 零初值（引擎 BSS 形常量；进程单源初值与测试复位共用）。
    pub const ZEROED: Self = Self {
        alt_gate: 0,
        main_handle: 0,
        pending_handle: 0,
        armed_handle: 0,
        arm_delay: 0,
        arm_flag: 0,
        music_active: 0,
        load_failed: 0,
        variant_count: 0,
        submit_flag_word: 0,
        master_object: 0,
    };
}

/// 级联状态进程级单源（引擎侧旗 [0x6fb6949c]＝[`MAIN_MUTE_FLAG`]/主句柄
/// [0x6fbe5b5c]＝[`MAIN_HANDLE`]/挂起句柄 [0x6fbe61d0]＝[`PENDING_HANDLE`]/布防
/// 句柄槽 [0x6fbe61cc]＝[`ARMED_HANDLE`] 等全为进程全局，七体转录原语同读同写；
/// 产品不持逐实例副本——[`super::category::WordView`] 承载形乙同族裁决，audio
/// 台账轮 104）。序序取 Mutex＝多字段结构镜像（引擎单线程进程；测试串行闸配套）。
static CASCADE_STATE: std::sync::Mutex<MusicCascadeState> =
    std::sync::Mutex::new(MusicCascadeState::ZEROED);

/// 单源读（镜像克隆面；`master_alt_gate` 读出镜像同源）。
pub fn cascade_state() -> MusicCascadeState {
    CASCADE_STATE
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
}

/// 单源直写（整体替换；测试装配与 [`reset_cascade_state`] 配套）。
pub fn set_cascade_state(st: MusicCascadeState) {
    *CASCADE_STATE.lock().unwrap_or_else(|e| e.into_inner()) = st;
}

/// 单源原位改写（接线站形——引擎各原语同读同写一进程全局；宿主接线
/// `drive_music_cascade`/主句柄承载点/句柄清面共用）。
pub fn cascade_with<R>(f: impl FnOnce(&mut MusicCascadeState) -> R) -> R {
    let mut st = CASCADE_STATE.lock().unwrap_or_else(|e| e.into_inner());
    f(&mut st)
}

/// 复位零初值（引擎 BSS 形；测试装配对齐用，与 [`super::category::reset_to_initial`]
/// 双单源配套）。
pub fn reset_cascade_state() {
    set_cascade_state(MusicCascadeState::ZEROED);
}
