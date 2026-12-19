//! CGameUI `[+0x180]` 界面态域机纯状态机（`glue::gameui::cine_state`；E-0246 增补
//! 批 v 可写刀「CGameUI [0x180] 电影场景模式域机」消费写码窗 MENU-CGAMEUI-W，
//! menu 台账 R492，2026-12-19；纯消费零 REA job 零 War3.exe 零运行期探针
//! 零视觉判读）。
//!
//! ①**定位**：同一字段的两个证据名在此对账——E-0246 批 t⑤／批 x④ 称「电影
//!   场景模式状态机域」，E-0328 称界面态 `interface_state`
//! （[`crate::world_runtime::misc_ui_flow::CinematicUiState::interface_state`]）。
//! 本模块只收该域的**纯状态面**：值域、写方转移、读方门、vt[3] 事件进入链；
//! 显隐发射与通道体级归 [`crate::game_hud`]（本模块零发射，也不引用它——
//! `game_hud→glue` 已有依赖，反向引用成环）。
//!
//! ②**证据锚**（`docs/evidence/e0246.md` 增补批 t⑤／u③／v②／w①／x④、
//!   批 s③乙；摘要 `evidence/summaries/e246{v-runaway,w-armhosts,x-hotkeychain,
//!   t-domains,u-callees,s-naming}.txt`；探针 `evidence/parsers/probe_e246{v,w,s,
//!   u}_*_ev.py` SEQ 列表）：
//!   - CGameUI 主 vt `0x6f98c3ec` vt[3]＝分发体 `FUN_6f3519c0`〔P1 0x22C/176 条
//!     ＋跳表 `0x6f351bec` 33 项〕；id 0x1e→tbl[30]＝`0x6f351a01`→臂
//!     `mov [ebp+8],edx; pop ebp; jmp 0x6f351980`（E9 站 `0x6f351a05`；入臂前
//!     44 条零 ECX 写＝ECX=this=CGameUI 保持；全 .text E9→桩恰 1／E8 恰 0）。
//!   - **id0x1e 处理桩 `FUN_6f351980`**〔[0x6f351980,0x6f3519ba) 0x3A/16 条·体
//!     sha256 7b447b13…1636·ret 4@`0x6f3519b7`·垫 6cc〕；三站
//!     `0x6f351982`/`0x6f35198a`/`0x6f35199c`∈桩（批 w 勘正②＝不在
//!     `FUN_6f351690` 真体 [0x6f351690,0x6f351974) 215 条内；CGameUI 域不变）。
//!   - SetCinematicScene 后端 `FUN_6f355ef0`〔0xCA/61 条·ret 0x18·caller 恰 1
//!     ＝`0x6f1f48a9`∈JASS wrapper `FUN_6f1f4860`〕：模式门双 `je 0x6f355f7e`。
//!   - `[CGameUI+0x400]`＝帧 'CinematicPanel'（E-0193 ctor 建帧链
//!     `0x6f34b3a5`/`0x6f34b3aa`/`0x6f34b3b4`＝批 t⑤「旁路字幕帧」同站）；
//!     槽52 `vt+0xd0`＝隐（E-0177 极性）。
//!
//! ③**机械/语义转录**：桩逐句＝`xor eax,eax`→`cmp [ecx+0x180],2`→`mov esi,
//!   [ecx+0x400]`→`sete al`→`add eax,3`→`mov dl,[esi+0xac]`→`mov [ecx+0x180],
//!   eax`→`cmp dl,0xff`/`jae`→（`jae` 未过）`mov ecx,esi`/`call [eax+0xd0]`→
//!   `mov eax,1`/`ret 4`。即 **态 2→4、其余→3**（`sete al`＝相等置 1）；写回
//!   先于门与虚调；`[帧+0xac]≠0xff` 才对 CinematicPanel 施槽52；两支恒返 1。
//!   值域四态不复制——const join E-0328 单源（[`INTERFACE_FADEIN`] 等）。
//!
//! ④**显式未决/UNPROVEN**（不猜，登记面）：事件 id 0x1e 的注册方与触发条件
//!   未证（批 u SEQ_6f356480 两 fade 支 `push 0x1e; push esi; …; push [esi+
//!   0x400]` 以 CGameUI 为观察者对同帧注册＝同向候选，注册原语体未逐句）；
//!   CinematicPanel `+0xac` 字段语义与 `FUN_6f09ca50` 写面未证；id0 臂宿主
//!   `FUN_6f351690` 真体行为（CGameState 查询族／SEH）不建模；vt[3] 其余 32
//!   臂分发模型层＝下一刀；ShowInterface 体与 SetCinematicScene 两通道体级
//!   归 battle HUD 域。**勘正候选（归 battle HUD 域窗裁定，本模块零代修）**：
//!   既有 [`crate::game_hud::cine_gate::gate_first_frame`] 把态 4→CinematicPanel
//!   显、态 3→隐，与批 u SEQ_6f356480 体级读数（态 4 显示支对 `[+0x400]` 调
//!   `vt+0xd0` 隐、态 3 隐藏支调 `vt+0xd4` 显）方向相反。
//!
//! 验收＝`tests/gameui_cine_state_e0246v.rs`。

use crate::world_runtime::misc_ui_flow::{
    INTERFACE_FADEIN, INTERFACE_FADEOUT, INTERFACE_HIDDEN, INTERFACE_SHOWN,
};

/// 值域钉（批 x④「值域全谱 {1,2,3,4}」＝E-0328 四态常量；两表漂移即编译红）。
const _: () = assert!(
    INTERFACE_FADEOUT == 1
        && INTERFACE_FADEIN == 2
        && INTERFACE_HIDDEN == 3
        && INTERFACE_SHOWN == 4
);

/// VA 锚（全部循档；vt 基与分发体 VA 自 `cmd_observer::va` const join 单源）。
pub mod targets {
    use crate::cmd_observer::va::{CGAMEUI_VTABLE, FN_KEY_DISPATCHER};
    use crate::world_runtime::misc_ui_flow::{
        INTERFACE_FADEIN, INTERFACE_FADEOUT, INTERFACE_HIDDEN, INTERFACE_SHOWN,
    };

    /// CGameUI 主 vtable `0x6f98c3ec`（批 u S2／批 v S2／批 t④）。
    pub const CGAMEUI_VT: u32 = CGAMEUI_VTABLE;
    /// vt[3] 槽事件分发体 `FUN_6f3519c0`。
    pub const VT3_DISPATCHER: u32 = FN_KEY_DISPATCHER;
    /// 分发体界检上界（`cmp eax,0x20; ja`）＝33 项跳表的最大 id。
    pub const VT3_JUMP_TABLE_MAX_ID: u32 = 0x20;
    /// 分发体 33 项跳表基址 `0x6f351bec`。
    pub const VT3_JUMP_TABLE: u32 = 0x6f35_1bec;
    /// id0x1e 事件号（跳表第 30 项）。
    pub const ID30_EVENT_ID: u32 = 0x1e;
    /// id0x1e 跳表项序（tbl[30]）。
    pub const ID30_TABLE_INDEX: usize = 30;
    /// id0x1e 臂 `0x6f351a01`（`mov [ebp+8],edx; pop ebp; jmp rel32`）。
    pub const ID30_ARM: u32 = 0x6f35_1a01;
    /// id0x1e 臂尾跳站（E9 rel32→[`ID30_STUB`]；全 .text 唯一进入通道）。
    pub const ID30_ARM_JMP_SITE: u32 = 0x6f35_1a05;
    /// id0x1e 处理桩 `0x6f351980`（序言-less `xor eax,eax` 直落；16 条 0x3A）。
    pub const ID30_STUB: u32 = 0x6f35_1980;
    /// 桩真尾（`ret 4`@`0x6f3519b7` 之后；其后垫 6cc→分发体）。
    pub const ID30_STUB_END: u32 = 0x6f35_19ba;
    /// 桩尾 `ret 4` 站。
    pub const ID30_STUB_RET_SITE: u32 = 0x6f35_19b7;
    /// 桩内 `jae` 合并点（`mov eax,1`）。
    pub const ID30_RET_ONE_SITE: u32 = 0x6f35_19b1;
    /// 读门站 `cmp dword ptr [ecx+0x180],2`。
    pub const MODE_CMP_SITE: u32 = 0x6f35_1982;
    /// 帧槽读站 `mov esi,[ecx+0x400]`。
    pub const PANEL_LOAD_SITE: u32 = 0x6f35_198a;
    /// 写站 `mov dword ptr [ecx+0x180],eax`。
    pub const MODE_WRITE_SITE: u32 = 0x6f35_199c;
    /// 槽52 虚调站 `call dword ptr [eax+0xd0]`（this＝`[CGameUI+0x400]`）。
    pub const PANEL_HIDE_CALL_SITE: u32 = 0x6f35_19ab;
    /// id0 臂宿主 `FUN_6f351690` 真体起〔[0x6f351690,0x6f351974) 215 条·零
    /// `[+0x180]` 访问〕。
    pub const ID0_ARM_HOST: u32 = 0x6f35_1690;
    /// id0 臂宿主真体尾（其后垫 12cc 至 [`ID30_STUB`]）。
    pub const ID0_ARM_HOST_END: u32 = 0x6f35_1974;
    /// CGameUI ctor 界面态清零站（批 t⑤）。
    pub const CTOR_MODE_ZERO_SITE: u32 = 0x6f34_9ff7;
    /// CinematicPanel ctor 名串站／建帧站／存槽站（E-0193）。
    pub const PANEL_NAME_VA: u32 = 0x6f98_b618;
    pub const PANEL_BUILD_CALL_SITE: u32 = 0x6f34_b3aa;
    pub const PANEL_STORE_SITE: u32 = 0x6f34_b3b4;
    /// SetCinematicScene 后端 `FUN_6f355ef0` 与其 JASS wrapper `FUN_6f1f4860`。
    pub const SCENE_BACKEND: u32 = 0x6f35_5ef0;
    pub const SCENE_WRAPPER: u32 = 0x6f1f_4860;
    /// wrapper→后端调用站（后端 E8 caller 恰 1）。
    pub const SCENE_BACKEND_CALL_SITE: u32 = 0x6f1f_48a9;
    /// 后端模式门载站 `mov eax,[esi+0x180]`。
    pub const SCENE_MODE_LOAD_SITE: u32 = 0x6f35_5ef6;
    /// 后端 `cmp eax,1`／`cmp eax,3` 双站（各随 `je` 旁路臂）。
    pub const SCENE_MODE_CMP1_SITE: u32 = 0x6f35_5efc;
    pub const SCENE_MODE_CMP3_SITE: u32 = 0x6f35_5f01;
    /// 后端旁路臂入口（`movss xmm0,[ebp+0x1c]`）。
    pub const SCENE_BYPASS_ARM: u32 = 0x6f35_5f7e;
    /// 旁路臂尾调 `FUN_6f3b3370`（写通道乙；this＝`[CGameUI+0x400]`）。
    pub const SCENE_BYPASS_TARGET: u32 = 0x6f3b_3370;
    /// 常路编排体 `FUN_6f3afd10`（写通道甲；this＝`[CGameUI+0x3f4]`）。
    pub const SCENE_NORMAL_TARGET: u32 = 0x6f3a_fd10;
    /// 常路壳尾段 `FUN_6f357690`。
    pub const SCENE_TAIL: u32 = 0x6f35_7690;
    /// 常路惰读偏好 id（`push 0x21`＝'nomidi'）。
    pub const SCENE_PREF_ID: u32 = 0x21;
    /// ShowInterface 体 `FUN_6f356480`（E-0328／批 u③）。
    pub const SHOW_INTERFACE: u32 = 0x6f35_6480;
    /// ShowInterface 四写站→值（升址序＝SEQ 序；批 t⑤ 站集／批 u③ SEQ）。
    pub const SHOW_INTERFACE_WRITE_SITES: [(u32, i32); 4] = [
        (0x6f35_6503, INTERFACE_FADEIN),
        (0x6f35_65cd, INTERFACE_SHOWN),
        (0x6f35_67a3, INTERFACE_FADEOUT),
        (0x6f35_686a, INTERFACE_HIDDEN),
    ];
}

/// 域偏移（`CGameUI+off`／`CinematicPanel+off`）。
pub mod domain {
    /// 界面态 `[CGameUI+0x180]`（ctor 清零→0）。
    pub const MODE: u32 = 0x180;
    /// CinematicPanel 帧槽 `[CGameUI+0x400]`。
    pub const PANEL: u32 = 0x400;
    /// CinematicPanel 门字节 `[帧+0xac]`。
    pub const PANEL_GATE_BYTE: u32 = 0xac;
    /// 门字节禁用值（`cmp dl,0xff; jae` 跳过虚调；无符号比较——字节域内
    /// 即「≠0xff 才施」）。
    pub const PANEL_GATE_DISABLE: u8 = 0xff;
    /// 槽52 虚调偏移 `vt+0xd0`（CFrame 隐藏·E-0177 极性）。
    pub const PANEL_HIDE_VT_OFF: u32 = 0xd0;
    /// 槽52（`0xd0 / 4`）。
    pub const PANEL_HIDE_SLOT: usize = 52;
    /// 肖像槽 `[CGameUI+0x3f4]`（SetCinematicScene 常路编排 this）。
    pub const SCENE_PORTRAIT_SLOT: u32 = 0x3f4;
    /// 偏好缓存 `[CGameUI+0x28c]`（常路惰读 0x21 的零回退读出）。
    pub const SCENE_PREF_CACHE: u32 = 0x28c;
}

/// id0x1e 臂处理桩的 op（序＝指令序）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Id30Op {
    /// `mov dword ptr [ecx+0x180],eax`（站 [`targets::MODE_WRITE_SITE`]）。
    ModeWrite {
        /// 写前态。
        old: i32,
        /// 写后态（[`id30_next_mode`]）。
        new: i32,
    },
    /// `call dword ptr [eax+0xd0]`（站 [`targets::PANEL_HIDE_CALL_SITE`]；
    /// this＝`[CGameUI+0x400]` CinematicPanel；槽52＝隐）。
    PanelHide,
}

/// id0x1e 臂返回值（两支同为 `mov eax,1`）。
pub const ID30_RET: u32 = 1;

/// id0x1e 臂转移核（`cmp [ecx+0x180],2; sete al; add eax,3`）：态
/// [`INTERFACE_FADEIN`]（2）→[`INTERFACE_SHOWN`]（4），其余→
/// [`INTERFACE_HIDDEN`]（3）。
pub const fn id30_next_mode(mode: i32) -> i32 {
    if mode == INTERFACE_FADEIN {
        INTERFACE_SHOWN
    } else {
        INTERFACE_HIDDEN
    }
}

/// CinematicPanel 门（`mov dl,[esi+0xac]; cmp dl,0xff; jae`）：门字节≠0xff
/// 才施槽52。
pub const fn panel_gate(panel_byte_ac: u8) -> bool {
    panel_byte_ac != domain::PANEL_GATE_DISABLE
}

/// id0x1e 臂处理桩 `FUN_6f351980` 全效应：态写回（先）→门过则对
/// CinematicPanel 施槽52（后）；恒返 [`ID30_RET`]。`mode`＝`[CGameUI+0x180]`，
/// `panel_byte_ac`＝`[[CGameUI+0x400]+0xac]`。
pub fn id30_arm(mode: &mut i32, panel_byte_ac: u8, out: &mut Vec<Id30Op>) -> u32 {
    let old = *mode;
    let new = id30_next_mode(old);
    *mode = new;
    out.push(Id30Op::ModeWrite { old, new });
    if panel_gate(panel_byte_ac) {
        out.push(Id30Op::PanelHide);
    }
    ID30_RET
}

/// vt[3] 分发是否落到 id0x1e 臂（界检 `cmp eax,0x20; ja` 域内且 id 相等；
/// 0x10064 以上走特支/域臂，不进跳表）。
pub const fn reaches_id30(event_id: u32) -> bool {
    event_id <= targets::VT3_JUMP_TABLE_MAX_ID && event_id == targets::ID30_EVENT_ID
}

/// SetCinematicScene 后端 `FUN_6f355ef0` 的写通道。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SceneChannel {
    /// 旁路臂 [`targets::SCENE_BYPASS_ARM`]：`[CGameUI+0x400]` CinematicPanel→
    /// `FUN_6f3b3370`（七栈参）。
    Bypass,
    /// 常路：arg1≠0→`[CGameUI+0x3f4]`→`FUN_6f3afd10`→惰读偏好 0x21→
    /// `FUN_6f357690` 壳尾段。
    Normal,
}

/// 后端模式门（`cmp eax,1; je`／`cmp eax,3; je`→旁路臂）：态 ∈
/// {[`INTERFACE_FADEOUT`], [`INTERFACE_HIDDEN`]}＝{1,3} 走旁路，其余走常路。
pub const fn scene_channel(mode: i32) -> SceneChannel {
    match mode {
        INTERFACE_FADEOUT | INTERFACE_HIDDEN => SceneChannel::Bypass,
        _ => SceneChannel::Normal,
    }
}

/// ShowInterface 入口补间取消门（`cmp eax,1; je`／`cmp eax,2; jne`）：态 ∈
/// {1,2} 取消进行中补间（体级 journal 归 [`crate::game_hud::cine_gate`]）。
pub const fn show_interface_tween_cancel_gate(mode: i32) -> bool {
    mode == INTERFACE_FADEOUT || mode == INTERFACE_FADEIN
}
