//! CReplayPanel 帧建主体消费面模型层（`glue::gameui::replay_panel`；E-0273 增补·
//! MENU-MAPLIST10-EV〔menu 台账 R512〕×增补·MENU-MAPLIST11-EV〔R515〕消费写码窗
//! MENU-REPLAYPANEL-W，menu 台账 R516，2026-12-20；纯消费零 REA job 零 War3.exe
//! 零运行期探针 零视觉判读）。
//!
//! ①**定位**：对局内回放面板（FDF `SimpleReplayPanel`＝`CReplayPanel`，CCommandBar
//!   ctor 在局门控惰建）的 CSimpleFrame 族 slot9 帧初装钩契约、slot9 帧建主体装配序
//!   模型、观察者九臂分派路由、创建路径与帧工厂契约、分态贴图原语语义、tick 计时与
//!   速度倍率标签纯函数。**零执行面**：不建帧、不转发事件、不做装配步骤的实际执行；
//!   运行期接线（惰建时机/tick 墙钟源）沿留不取。
//!
//! ②**证据锚**（`docs/evidence/e0273.md` 增补·MENU-MAPLIST10-EV／MENU-MAPLIST11-EV；
//!   摘要 `evidence/summaries/menu-maplist10-ev.txt` 488/488 与
//!   `menu-maplist11-ev.txt` 376/376；探针 `evidence/parsers/probe_menu_maplist10_ev.py`
//!   ／`probe_menu_maplist11_ev.py`；验收入口＝两探针复跑对拍）：
//!   - slot9 帧建主体 `FUN_6f397660` [0x6f397660,0x6f397b5e) 329 条 1278B ret 8（八段
//!     SEG0–SEG7·体 sha256 [`SLOT9_BODY_SHA256`]）；观察者分派体 `FUN_6f3a0660`
//!     [0x6f3a0660,0x6f3a07d0) 368B（派发段 20＋臂段 89＋跳表 9×dword）。
//!   - 钩契约：唯一带返回值检查站 0x6f09084d∈帧工厂 `FUN_6f0907f0` 五步序；两栈参
//!     （arg1=创建者上下文透传／arg2=工厂局部串槽指针）；频度＝每建帧实例恰一次；
//!     门空返 0＝vt[2](1) 析构返 NULL·零重试。
//!   - 创建路径：CCommandBar ctor `FUN_6f37fc80` 在局门 `FUN_6f30e9a0()≠0`（
//!     [基址+0x610]==1）→惰建代理 `FUN_6f090a60('SimpleReplayPanel',this)`→
//!     [CCommandBar+0x15c]；getter `FUN_6f355620`＝[this+0x3c8]→[+0x15c]。
//!
//! ③**机械/语义转录**：装配序＝SEG1/SEG6 语义形状级 [`BuildStep`] 计划（查得分支+
//!     显式输入 hud_flags 承载 ebx）；分派＝`[event+8]−0xe0064` 无符号界检＋跳表路由；
//!     tick/速度标签＝纯函数 f32 位型承载（引擎序逐句）；分态贴图＝三定理分支计划。
//!     事件码与臂名＝读码推断（机读 callee 站为准）；工厂 fn 经 [`super::UI_FACTORY_TABLE`]
//!     const join 单源（不复制 0x6f348eb0 值——套件断言对合）。
//!
//! ④**显式未决/UNPROVEN**（不猜，登记面）：R515 沿留①–⑤原编号不自取（实质覆写 11 体
//!   逐体 SEQ／事件递送形／惰建代理产物类身份／宿主未解 8 站／运行期余面）；SEG0 EH/GS
//!   序言不建模（工程面）；`tick_hms` 的 x87 扩展精度中间态沿留（f32 位型承载·向量用
//!   非边界值）；装配步骤的运行期执行归渲染/接线域窗。
//!
//! 验收＝`tests/menu_replay_panel_e0273.rs`＋lib 内建测。

// ─────────────────────────
// 帧初装钩契约（E-0273 MAPLIST11 ①）
// ─────────────────────────

/// CSimpleFrame 族 slot9＝建帧期一次性初装钩（bool 返回·两栈参；R511『渲染覆写体』
/// CControl slot9 跨表同号错接已由 R512 勘正①撤——本族基值＝CSimpleFrame slot9 缺省桩）。
pub const HOOK_SLOT: usize = 9;

/// `CSimpleFrame::slot9` 缺省桩＝`mov eax,1; ret 8` @0x6f0b9650（dword 引用 34＝未覆写类数）。
pub const HOOK_DEFAULT_STUB: u32 = 0x6f0b_9650;

/// 唯一带返回值检查站（紧随 `test eax,eax`/`jne`）＝帧工厂钩调用。
pub const HOOK_CALL_SITE: u32 = 0x6f090_84d;

/// 两栈参语义（MAPLIST11 ①）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HookArg {
    /// arg1＝创建者上下文（惰建代理 `FUN_6f090a60(名,arg1)` 的 arg1 原样透传）。
    CreatorContext,
    /// arg2＝工厂局部串槽指针（[ebp-4]·初值 0）。
    FactoryLocalStringSlot,
}

/// 钩调用契约（频度与零返回语义＝MAPLIST11 ① 机证：工厂／代理／调用侧三体零相关后跳·
/// 调用各恰 1＝零重试）。
pub const HOOK_CONTRACT: (&str, &str, [HookArg; 2]) = (
    "once-per-frame-instance",
    "zero-return: tear-down via vt[2](1), return NULL, no retry",
    [HookArg::CreatorContext, HookArg::FactoryLocalStringSlot],
);

// ─────────────────────────
// 帧工厂与注册表（E-0273 MAPLIST11 ①；工厂 fn 经 UI_FACTORY_TABLE join）
// ─────────────────────────

/// 帧工厂 `FUN_6f0907f0` [0x6f0907f0,0x6f090873) ret_cc13 57 条 131B（E8 恰 3·体内零后跳）
/// 五步序：①[节点+0x12c] 工厂 fn（缺→[`FACTORY_FINDER`] 按节点名／空串补缺省·E-0333 ⑥
/// join）→`call eax` 得新帧；②[帧+0x78]=[节点+0x28] 属主回指针；③`FUN_6f096160` apply 型
/// 处理器派发（FDF 定义施加）；④`帧->vt[9](透传栈参,&局部串)`←站 [`HOOK_CALL_SITE`]；
/// ⑤返非 0→eax=帧·ret 4；返 0→vt[2](1) 析构·xor eax·ret 4。
pub const FRAME_FACTORY: u32 = 0x6f090_7f0;
pub const FRAME_FACTORY_END: u32 = 0x6f090_873;
/// 工厂 fn 缺席查找器 `FUN_6f090e90`（按节点名查注册表／空串补缺省·E-0333 ⑥ join）。
pub const FACTORY_FINDER: u32 = 0x6f090_e90;
/// apply 型处理器派发体 `FUN_6f096160`（31 条·E-0325 join）。
pub const FACTORY_APPLY_DISPATCH: u32 = 0x6f096_160;

/// 惰建代理 `FUN_6f090a60` [0x6f090a60,0x6f090a96) 22 条（注册表名查→节点+0x48 bit27 门→
/// 工厂；E-0193 join；17 caller 名表全钉＝站·宿主·名串）。
pub const LAZY_PROXY: u32 = 0x6f090_a60;
/// 代理侧按名查注册表原语 `FUN_6f06aef0`（表＝[`PROXY_REGISTRY_TABLE`]·E-0193 join）。
pub const PROXY_NAME_LOOKUP: u32 = 0x6f06_aef0;
/// 代理侧节点注册表全局 0x6fbb9cfc（E-0193 join；与 [`REGISTRY_ENTRY`] 条目体分立）。
pub const PROXY_REGISTRY_TABLE: u32 = 0x6fbb_9cfc;
/// 注册表条目 .data 0x6fb698e8＝{名 0x6f98b7fc 'SimpleReplayPanel'·工厂 fn·0}。
pub const REGISTRY_ENTRY: u32 = 0x6fb69_8e8;
pub const REGISTRY_NAME_PTR: u32 = 0x6f98b_7fc;
/// 工厂包装 `FUN_6f348eb0` [0x6f348eb0,0x6f348f26) 42 条＝`new(0x1AC,'CReplayPanel.h':0x5a)`
/// →ctor；与 [`super::UI_FACTORY_TABLE`] `SimpleReplayPanel` 行 const join（套件对合）。
pub const FACTORY_WRAPPER: u32 = 0x6f348_eb0;
pub const FACTORY_WRAPPER_END: u32 = 0x6f348_f26;
/// 面板分配尺寸（Storm!#401 实参）。
pub const PANEL_ALLOC: u32 = 0x1AC;
/// ctor `FUN_6f383b90` [0x6f383b90,0x6f383c2a) ret_cc6 47 条 154B（E8 恰 1 {0x6f348eff}）。
pub const PANEL_CTOR: u32 = 0x6f383_b90;
pub const PANEL_CTOR_END: u32 = 0x6f383_c2a;
/// ctor 唯一 E8 站（包装体 new 之后调 ctor 的站）。
pub const PANEL_CTOR_CALL_SITE: u32 = 0x6f348_eff;

/// 创建路径步骤表（CCommandBar ctor 门控惰建；MAPLIST11 ①）：
/// 门 `FUN_6f30e9a0()≠0`（[基址+0x610]==1 在局判定·E-0213 join）→
/// `FUN_6f090a60('SimpleReplayPanel', this=CCommandBar)`→[CCommandBar+0x15c]＝帧或 NULL；
/// 消费侧 getter `FUN_6f355620`＝[this+0x3c8]→[+0x15c]（R512 既钉空判）。
pub const CREATION_GATE: u32 = 0x6f30e_9a0;
pub const CREATION_NAME: &str = "SimpleReplayPanel";
pub const CCMD_BAR_SLOT_OFF: u32 = 0x15c;
pub const CCMD_BAR_BACK_REF_OFF: u32 = 0x3c8;
pub const PANEL_GETTER: u32 = 0x6f355_620;
/// 在局门承载（[基址+0x610]==1；产品读数显式输入）。
pub fn creation_gate_open(in_match: bool) -> bool {
    in_match
}

// ─────────────────────────
// slot9 帧建主体（E-0273 MAPLIST10 ①）
// ─────────────────────────

/// slot9 帧建主体体界（329 条 1278B·单 ret 8 @0x6f397b5b·两栈参体内零读）。
pub const SLOT9_BODY: u32 = 0x6f397_660;
pub const SLOT9_BODY_END: u32 = 0x6f397_b5e;
/// 体字节 sha256（探针机械钉·套件直读 PE 复算对拍）。
pub const SLOT9_BODY_SHA256: &str =
    "da1252e608cb1f0417fe3b1c59aeb3432436752efffbfb755d936fdedf33db04";

/// 八段拆分（段界取 call 站相界·条数守恒 329；#起/#止/条数＝摘要 SEG 表）。
pub const SEG_PLAN: [(usize, usize, usize); 8] = [
    (0, 16, 17),    // SEG0 EH/GS 序言（工程面不建模）
    (17, 39, 23),   // SEG1 查帧门＋进度条范围
    (40, 90, 51),   // SEG2 钮 0
    (91, 140, 50),  // SEG3 钮 1
    (141, 190, 50), // SEG4 钮 2
    (191, 240, 50), // SEG5 钮 3
    (241, 315, 75), // SEG6 文本帧/视野菜单/勾选框
    (316, 328, 13), // SEG7 尾声
];

/// 面板字段偏移（slot9 存站/ctor/观察者臂共用面）。
pub const OFF_STATUS_BAR: u32 = 0x130;
pub const OFF_ELAPSED: u32 = 0x150;
pub const OFF_SPEED_LABEL: u32 = 0x154;
pub const OFF_VISION_MENU: u32 = 0x158;
pub const OFF_FOG_CHECKBOX: u32 = 0x148;
pub const OFF_CAMERA_CHECKBOX: u32 = 0x14c;
pub const OFF_BUTTONS_BASE: u32 = 0x134;
/// 内嵌 CObserver 位移（RTTI 多继承·观察者臂 panel＝观察者−0x124）。
pub const OFF_OBSERVER_EMBED: u32 = 0x124;
/// 事件注册对基址（`0x6f0bb810(码,&[esi+0x124])`／`0x6f0b4070(0xe0069,&[esi+0x124],1)`）。
pub const OFF_EVENT_PAIR: u32 = 0x124;
/// ctor 周期注册句柄槽（RCString@[esi+0x15c]→`0x6f7c0480(&[esi+0x15c],0xe006b,obs,1,0.3f)`）。
pub const OFF_TIMER_HANDLE: u32 = 0x15c;

/// 四钮参数表（SEG2–SEG5 循环 k=0..3；行号＝CReplayPanel.cpp new 行·图标/提示键名串
/// @地址＝摘要逐字）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ButtonSpec {
    pub src_row: u32,
    pub event: u32,
    pub field_off: u32,
    pub icon: &'static str,
    pub icon_ptr: u32,
    pub icon_disabled: &'static str,
    pub icon_disabled_ptr: u32,
    pub tooltip_key: &'static str,
    pub tooltip_key_ptr: u32,
}

/// 四钮全表（摘要 MAPLIST10 行「钮 0..钮 3」逐字）。
pub const BUTTON_SPECS: [ButtonSpec; 4] = [
    ButtonSpec {
        src_row: 105,
        event: 0xe0064,
        field_off: 0x134,
        icon: "ReplayPauseIcon",
        icon_ptr: 0x6f993c20,
        icon_disabled: "ReplayPauseIconDisabled",
        icon_disabled_ptr: 0x6f993c30,
        tooltip_key: "REPLAY_TOOLTIP_PAUSE",
        tooltip_key_ptr: 0x6f993c48,
    },
    ButtonSpec {
        src_row: 114,
        event: 0xe0065,
        field_off: 0x138,
        icon: "ReplaySpeedUpIcon",
        icon_ptr: 0x6f993c60,
        icon_disabled: "ReplaySpeedUpIconDisabled",
        icon_disabled_ptr: 0x6f993c74,
        tooltip_key: "REPLAY_TOOLTIP_SPEED_UP",
        tooltip_key_ptr: 0x6f993c90,
    },
    ButtonSpec {
        src_row: 123,
        event: 0xe0066,
        field_off: 0x13c,
        icon: "ReplaySpeedDownIcon",
        icon_ptr: 0x6f993ca8,
        icon_disabled: "ReplaySpeedDownIconDisabled",
        icon_disabled_ptr: 0x6f993cbc,
        tooltip_key: "REPLAY_TOOLTIP_SPEED_DOWN",
        tooltip_key_ptr: 0x6f993cd8,
    },
    ButtonSpec {
        src_row: 132,
        event: 0xe0067,
        field_off: 0x140,
        icon: "ReplayRestartIcon",
        icon_ptr: 0x6f993cf4,
        icon_disabled: "ReplayRestartIconDisabled",
        icon_disabled_ptr: 0x6f993d08,
        tooltip_key: "REPLAY_TOOLTIP_RESTART",
        tooltip_key_ptr: 0x6f993d24,
    },
];

/// 布点体常量（`FUN_6f39b7c0` 34 条＝0x6f0bd960(钮,0.032f)→0x6f0bd7c0(钮,0.032f)→
/// 0x6f0bd8a0(钮,锚6,面板,锚6,x=(float)k×0.0346f,y=0.003f,1)＝四钮右锚并列）。
pub const BUTTON_SIZE: f32 = 0.032;
pub const BUTTON_STRIDE_X: f32 = 0.0346;
pub const BUTTON_BASE_Y: f32 = 0.003;
/// 右锚槽（锚点表 6＝RIGHT；两侧同槽）。
pub const ANCHOR_RIGHT: usize = 6;

/// 钮 k 的 SetPoint (x, y)（x=(float)k×0.0346f·y=0.003f）。
pub fn button_pos(k: usize) -> (f32, f32) {
    ((k as f32) * BUTTON_STRIDE_X, BUTTON_BASE_Y)
}

/// 布防钮装配计划支（SEG2–SEG5 语义形状）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildStep {
    /// SEG1 查帧门（'ReplayStatusBar'→[esi+0x130]；未查得＝尾声返 0 支）。
    StatusbarLookup,
    /// 设范围 `FUN_6f0bc270(条,0,duration_ms×0.001f)`（E-0264 join；[+0xac0] 整数承载
    /// ·duration_ms 语义名＝读码推断）。
    StatusbarRange,
    /// 条 `vt[27](0)` 归零（tick 臂副产品：vt[27](float)＝进度位置 setter）。
    StatusbarZero,
    /// 四钮循环（k=0..3 全 [`BUTTON_SPECS`]）。
    Buttons,
    /// 'ReplayElapsedTime'→[+0x150]→置渲染文本（空串·E-0111 join）。
    ElapsedLabel,
    /// 'ReplaySpeedMultiplier'→[+0x154]→`0x6f3bae40` 速度文本刷新。
    SpeedLabel,
    /// 'ReplayVisionMenu'→[+0x158]→域B 0x80 置位×2→挂父→箭头右锚→0xe0069 注册→重填。
    VisionMenuChain,
    /// Fog/Camera 勾选框互斥置态（ebx=[[0x6fbe4238]+0x34]{+0x10≠0∨+0x14≠0}）。
    Checkboxes { fog_state: bool, camera_state: bool },
    /// 尾声（mov eax,1 与门空支汇合→ret 8）。
    Epsilon,
}

/// slot9 装配计划（SEG1/SEG6 语义形状级；`statusbar_present`=查帧门读数·`hud_flags`=
/// [[0x6fbe4238]+0x34]{+0x10≠0∨+0x14≠0} 显式输入）。未查得＝空计划（返 0 支）。
pub fn build_plan(statusbar_present: bool, hud_flags: bool) -> Vec<BuildStep> {
    if !statusbar_present {
        return Vec::new();
    }
    vec![
        BuildStep::StatusbarLookup,
        BuildStep::StatusbarRange,
        BuildStep::StatusbarZero,
        BuildStep::Buttons,
        BuildStep::ElapsedLabel,
        BuildStep::SpeedLabel,
        BuildStep::VisionMenuChain,
        BuildStep::Checkboxes {
            fog_state: hud_flags,
            camera_state: !hud_flags,
        },
        BuildStep::Epsilon,
    ]
}

/// 装配结局（查得＝全建返 1；未查得＝尾声返 0）。
pub fn build_outcome(statusbar_present: bool) -> bool {
    statusbar_present
}

// ─────────────────────────
// 观察者九臂分派（E-0273 MAPLIST11 ②）
// ─────────────────────────

/// 观察者分派体 `FUN_6f3a0660` [0x6f3a0660,0x6f3a07d0) 368B（派发段 20＋臂段 89＋跳表
/// 9×dword；体 sha256 [`OBSERVER_BODY_SHA256`]）＝观察者子表 0x6f993ba4 slot3。
pub const OBSERVER_DISPATCH: u32 = 0x6f3a0_660;
pub const OBSERVER_DISPATCH_END: u32 = 0x6f3a0_7d0;
pub const OBSERVER_BODY_SHA256: &str =
    "7760a7eff15aeb2c93398c79108f91c0bc4f8887cf9f60e14df63bccf2371e41";
/// 观察者子表（ctor 内嵌 CObserver vt）＝slot3 分派。
pub const OBSERVER_VTABLE: u32 = 0x6f993_ba4;
/// 跳表 9×dword [0x6f3a07ac,0x6f3a07d0)。
pub const OBSERVER_JUMP_TABLE: u32 = 0x6f3a0_7ac;
/// 事件码基（idx=[event+8]−0xe0064；>8→default）。
pub const EVENT_BASE: u32 = 0xe0064;

/// 回放面板事件码族（名＝读码推断·自图标名/提示键/FDF 子帧名对合；0xe0068 本体与
/// ctor 零引用＝default 无动作）。
pub const EV_PAUSE: u32 = 0xe0064;
pub const EV_SPEED_UP: u32 = 0xe0065;
pub const EV_SPEED_DOWN: u32 = 0xe0066;
pub const EV_RESTART: u32 = 0xe0067;
/// 未用码（体内与 ctor 零引用·不自猜语义）。
pub const EV_UNUSED: u32 = 0xe0068;
pub const EV_VISION_MENU: u32 = 0xe0069;
pub const EV_FOG_CHECKBOX: u32 = 0xe006a;
/// ctor 周期注册码（0.3f·`0x6f7c0480(&[+0x15c],0xe006b,obs,1,0.3f)`）。
pub const EV_TICK: u32 = 0xe006b;
pub const EV_CAMERA_CHECKBOX: u32 = 0xe006c;

/// 臂语义类别（名＝读码推断·机读 callee 站为准）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArmKind {
    Pause,
    SpeedUp,
    SpeedDown,
    Restart,
    /// 0xe0068→default（无动作返 1）。
    Default,
    VisionMenu,
    FogToggle,
    Tick,
    CameraToggle,
}

/// 观察者臂路由行（callee/辅参＝摘要 MAPLIST11 臂表逐字）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObserverArm {
    pub event: u32,
    pub kind: ArmKind,
    /// 臂 callee（default 臂＝0）。
    pub callee: u32,
    /// 直调包装内层事件码（SpeedUp=0xa0084／SpeedDown=0xa0085）。
    pub inner_event: Option<u32>,
    pub note: &'static str,
}

/// 九臂全表（idx 0..8＝跳表序·摘要 MAPLIST11「臂表」逐字）。
pub const OBSERVER_ARMS: [ObserverArm; 9] = [
    ObserverArm {
        event: 0xe0064,
        kind: ArmKind::Pause,
        callee: 0x6f3a5480,
        inner_event: None,
        note: "暂停切换体 26 条（旗标异或翻转·暂停钮 vt[28](2,1)/(1,0)）",
    },
    ObserverArm {
        event: 0xe0065,
        kind: ArmKind::SpeedUp,
        callee: 0x6f350070,
        inner_event: Some(0xa0084),
        note: "加速直调包装 28 条（→FUN_6f3535c0）",
    },
    ObserverArm {
        event: 0xe0066,
        kind: ArmKind::SpeedDown,
        callee: 0x6f34e550,
        inner_event: Some(0xa0085),
        note: "减速直调包装 28 条（→FUN_6f353560）",
    },
    ObserverArm {
        event: 0xe0067,
        kind: ArmKind::Restart,
        callee: 0x6f1c9940,
        inner_event: None,
        note: "重开请求 FUN_6f1c9940(game,0,1,1,1)",
    },
    ObserverArm {
        event: 0xe0068,
        kind: ArmKind::Default,
        callee: 0,
        inner_event: None,
        note: "default 无动作返 1（零引用坐实）",
    },
    ObserverArm {
        event: 0xe0069,
        kind: ArmKind::VisionMenu,
        callee: 0x6f356f30,
        inner_event: None,
        note: "观察槽切换 arm 0x6f3a072f 41 条（12 槽表 [+0x17c+4*idx]·尾调重填）",
    },
    ObserverArm {
        event: 0xe006a,
        kind: ArmKind::FogToggle,
        callee: 0x6f3a7300,
        inner_event: None,
        note: "迷雾开关切换体 52 条（互斥双清）",
    },
    ObserverArm {
        event: 0xe006b,
        kind: ArmKind::Tick,
        callee: 0x6f3a7490,
        inner_event: None,
        note: "回放计时刷新体 82 条（E8 恰 1）",
    },
    ObserverArm {
        event: 0xe006c,
        kind: ArmKind::CameraToggle,
        callee: 0x6f3a73b0,
        inner_event: None,
        note: "相机开关切换体 26 条（FUN_6f1c1f00 使能 wrapper）",
    },
];

/// 事件码→跳表下标（`(unsigned)(code−0xe0064) <= 8`→Some(idx)·越界＝None＝default）；
/// u32 wrapping 界检（0xe0063 减基下溢→大正数→None）。
pub fn dispatch_index(event_code: u32) -> Option<usize> {
    let idx = event_code.wrapping_sub(EVENT_BASE);
    if idx <= 8 {
        Some(idx as usize)
    } else {
        None
    }
}

/// 观察者臂路由（分派体语义形状：CGameUI 取得失败→返 0；idx 越界→default）。
pub fn observer_route(event_code: u32, game_ui_present: bool) -> Option<ArmKind> {
    if !game_ui_present {
        return None;
    }
    dispatch_index(event_code).map(|idx| OBSERVER_ARMS[idx].kind)
}

// ─────────────────────────
// tick 计时与速度标签（0xe006b 臂 FUN_6f3a7490／0x6f3bae40）
// ─────────────────────────

/// tick 臂体（82 条·E8 恰 1；ms 源 `FUN_6f30ee40`＝模块[0xd]→[+0x10]→[+8]→[+0x1c70]）。
pub const TICK_BODY: u32 = 0x6f3a7_490;
/// 计时格式串（@0x6f993db4·尾随换行照抄）。
pub const TICK_FORMAT: &str = "%02d:%02d:%02d\n";
/// 秒换算乘数常量（[摘要] (t×0.001f+0.5f) 取整·取整原语 0x6f7712e0）。
pub const TICK_MS_SCALE: f32 = 0.001;
/// tick 臂产物站：置渲染文本 0x6f0c1020([panel+0x150])；[panel+0x130]→vt[27](秒 float)
/// ＝进度位置 setter（R512 未决③ 副产品机读闭合）。
pub const TICK_TEXT_SETTER: u32 = 0x6f0c_1020;

/// 回放计时 H/M/S 换算（引擎序逐句：秒=(t_ms×0.001f+0.5f) 取整→H=秒÷3600→
/// M=余÷60→S=余；f32 位型承载·x87 扩展精度中间态沿留·向量用非边界值）。
pub fn tick_hms(t_ms: u32) -> (u32, u32, u32) {
    let secs = (t_ms as f32 * TICK_MS_SCALE + 0.5) as u32;
    let h = secs / 3600;
    let rem = secs % 3600;
    (h, rem / 60, rem % 60)
}

/// 速度倍率标签刷新体 `0x6f3bae40`（41 条·R512②）＝`FUN_6f30e420(&num,&den)` 读分数
/// →den==1 支 '%dX'／否则 '%d/%dX'（Storm!#578）→置渲染文本 [this+0x154]。
pub const SPEED_LABEL_BODY: u32 = 0x6f3ba_e40;
/// 速度标签格式（den==1→"{num}X"；否则"{num}/{den}X"）。
pub fn speed_label(num: i32, den: i32) -> String {
    if den == 1 {
        format!("{num}X")
    } else {
        format!("{num}/{den}X")
    }
}

// ─────────────────────────
// 分态贴图原语（E-0273 MAPLIST11 ④）
// ─────────────────────────

/// 分态贴图设置原语 `FUN_6f0bba40` [0x6f0bba40,0x6f0bbb37) ret_cc9 91 条 247B
/// （census 33 E8·dword 零）＝(钮, state, 名)。
pub const STATE_TEXTURE_PRIMITIVE: u32 = 0x6f0bb_a40;
/// 分态子帧槽基（[this+0x158+4*state]）。
pub const STATE_SUBFRAME_BASE_OFF: u32 = 0x158;
/// 名字完成端锚（直挂二路·E-0223 join）。
pub const STATE_NAME_COMPLETE: u32 = 0x6f0c_11e0;
/// CSimpleTexture ctor（(0,2,1)·E-0223 join）。
pub const SIMPLE_TEXTURE_CTOR: u32 = 0x6f0bf_bd0;
pub const SIMPLE_TEXTURE_CTOR_ARGS: (u32, u32, u32) = (0, 2, 1);
/// 惰建分配尺寸（'CSimpleButton.cpp':0x80 锚）。
pub const SIMPLE_TEXTURE_ALLOC: u32 = 0xE8;
/// 锚点对装配（E-0070 join）＝0x6f0bd750(贴图,钮,1)。
pub const STATE_ANCHOR_PAIR: u32 = 0x6f0bd_750;
/// 存态站＝0x6f0bbb40(钮,state,贴图)。
pub const STATE_STORE: u32 = 0x6f0bb_b40;

/// 分态贴图三定理分支（惰建一次性／名查直挂二路／失败析构返 0）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StateTextureOutcome {
    /// 子帧已建：0x6f0c11e0(子帧,名,0) 直挂→返 1。
    Direct,
    /// 子帧空：new(0xE8)→CSimpleTexture ctor(0,2,1)→名查（失败 vt[2](1) 返 0）→
    /// 锚点对装配→存态→返 1。
    LazyBuild,
    /// 名查失败：vt[2](1) 析构→返 0。
    NameMissTearDown,
}

/// 三支计划（`subframe_present`＝[+0x158+4*state] 读数·`name_resolves`＝名查结局）。
pub fn state_texture_plan(subframe_present: bool, name_resolves: bool) -> StateTextureOutcome {
    if subframe_present {
        StateTextureOutcome::Direct
    } else if !name_resolves {
        StateTextureOutcome::NameMissTearDown
    } else {
        StateTextureOutcome::LazyBuild
    }
}

// ─────────────────────────
// CSimpleFrame 族 slot9 覆写全表（E-0273 MAPLIST11 ① 族普查）
// ─────────────────────────

/// 族普查计数（COL 候选 3569→基链含 CSimpleFrame 61→主表 53→覆写 19 类 14 distinct）。
pub const COL_CANDIDATES: usize = 3569;
pub const CHAIN_CLASSES: usize = 61;
pub const PRIMARY_TABLE_CLASSES: usize = 53;
pub const OVERRIDE_CLASSES: usize = 19;
pub const DISTINCT_BODIES: usize = 14;
pub const DEFAULT_STUB_DWORD_REFS: usize = 34;

/// 实质覆写 11 体（类名·体·条数·vtable dword 引用数；摘要「实质覆写体表」逐字。
/// Icon 族行＝六类共享体（CInfoPanelIcon/IconArmor/IconDamage/IconFood/IconGold/Rank·
/// dw6＝六 vtable 槽指同体·摘要行逐字）。
pub const SUBSTANTIVE_OVERRIDES: [(&str, u32, usize, usize); 11] = [
    ("CInfoPanelBuildingDetail", 0x6f395a90, 260, 1),
    ("CInfoPanelCargoDetail", 0x6f395e70, 72, 1),
    ("CInfoPanelDestructableDetail", 0x6f395f80, 15, 1),
    ("CInfoPanelIcon*6shared", 0x6f395fb0, 79, 6),
    ("CInfoPanelIconAlly", 0x6f3960c0, 169, 1),
    ("CInfoPanelIconHero", 0x6f396330, 79, 1),
    ("CInfoPanelItemDetail", 0x6f396440, 23, 1),
    ("CInfoPanelUnitDetail", 0x6f396490, 350, 1),
    ("CReplayPanel", 0x6f397660, 329, 1),
    ("CResourceBar", 0x6f397b60, 285, 1),
    ("CUpperButtonBar", 0x6f398340, 111, 1),
];

/// 平凡覆写 3（`mov eax,1; ret 8` 与缺省桩同形）。
pub const TRIVIAL_OVERRIDES: [(&str, u32); 3] = [
    ("CBuildTimeIndicator", 0x6f393cd0),
    ("CProgressIndicator", 0x6f322950),
    ("CHeroLevelBar", 0x6f395a80),
];

// ─────────────────────────
// 单源 join
// ─────────────────────────

/// 注册表 join：`UI_FACTORY_TABLE` 既有 `SimpleReplayPanel` 行的工厂 VA＝[`FACTORY_WRAPPER`]。
pub fn registry_factory_join() -> Option<u32> {
    super::factory_by_name(CREATION_NAME).map(|f| f.factory_va)
}

#[cfg(test)]
mod tests;
