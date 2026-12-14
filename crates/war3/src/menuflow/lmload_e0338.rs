//! 读档局装载链登记面＋屏 11 StartGame 交接门（E-0338 增补 LMLOAD-EV 定谳；
//! LMLOAD-W 消费刀，菜单台账 R190，2026-12-11）。
//!
//! # 证据契约
//!
//! 权威面＝`docs/evidence/e0338.md`「增补（LMLOAD-EV 2026-12-11 读档局装载链纯取证窗）」
//! ①–③＋未决项；机械钉值＝`evidence/summaries/e0338ev4-lmload-ev.txt`（**110/110 PASS**，
//! 7,862 B，sha256 `226a1d8e…5658c`；探针 `evidence/parsers/probe_e0338ev4_lmload_ev.py`，
//! raw `evidence/raw/out-20261211051404-e0338e-lmload-bodies-mxyd.json`）。
//! 本模块逐条转录摘要 S1–S8 的地址/常量/序（钉值不重算、不升级不降级）；语义名未取证处
//! （`FUN_6f283320` 12 参形逐参名、续臂 `edx` 常量业务名、`TeamSetup` `+0x34/+0x38` 名）
//! 一律按地址登记，不猜。
//!
//! # 行为面边界（本模块唯一生产消费点）
//!
//! 登记面本身**零行为**；唯一被生产码消费的是屏 11 `StartGame` 臂的交接门
//! [`start_handoff_allowed`]／[`start_handoff_source`]（`runtime.rs` 屏 11 `(11,0)` 臂）。
//! 该门的证据来源＝S6：原版 `FUN_6f2dc570` **create/load 两态不分叉**（本臂零装载请求
//! 填充、零会话生成、零通知）——装载链经会话通道后继，故读档源（`return_screen=10`）
//! 与新对局源（`return_screen=8`）同臂同交接；R185 产品门 `return_screen != 10` 的排除
//! 属**产品侧工程声明**而非原版形，本刀按 S6＋S3 放宽。
//!
//! **读档局装载链产品承载（LMLOAD-SAVEDGAME-W 2026-12-11 接线）**：世界相位
//! 装载入口按 `FUN_6f282fc0` 存档局支路由（门 `[ecx+0xa0]&0x200`＝
//! [`LM_LOAD_FLAGS_LITERAL`] 同值位）——交接载荷携 `game_type_flags`（S3 双形
//! flags：读档源 0x200／创房源 1），`game_session::savedgame` 承载 S5/S7 安装
//! 记录＋CSaveGame 读面（E-0329③ `FUN_6f2dbb90` 同原语域）＋嵌入地图链，推进
//! 世界相位。仍登记不造：`FUN_6f2c5980`（存档装载准备）体、`FUN_6f283320`
//! 12 参形逐参语义（`+0x379/+0x37c/+0x404/+0x430` 值域＝未决③）、存档内容→
//! 世界状态应用（`world_state` 域沿留）——真版 `.w3z`（内容域帧未开档）
//! 读失败显式，不静默补默认行为。

// ===== S1：装载请求填充族（四址克隆，0xF0 步进；单人屏四源） =====

/// 装载请求填充体族入口步进（S1：`0x6f2d8790 → 0x6f2d8880 → 0x6f2d8970 → 0x6f2d8a60`）。
pub const LOAD_REQUEST_FILL_STRIDE: u32 = 0xF0;
/// 每体指令数（S1 `insn-count`：四体皆 81 条）。
pub const LOAD_REQUEST_FILL_INSNS: usize = 81;
/// 体内 `ret` 指令下标（S1：四体皆 `ret@[20, 29, 80]`）。
pub const LOAD_REQUEST_FILL_RET_OFFSETS: [usize; 3] = [20, 29, 80];
/// 成功支 `ret` 立即数（S1 尾序：`mov eax,1; …; ret 0x24`＝stdcall 清 0x24 字节）。
pub const LOAD_REQUEST_FILL_RET_BYTES: u8 = 0x24;
/// 跨体共享被调集合大小（S1 `callee-sets-equal`：`n=8`，四体同址共享零克隆被调）。
pub const LOAD_REQUEST_FILL_CALLEES: usize = 8;
/// delta 归一后唯一分叉的指令下标（S1 `normalized-1diff`：`diffs=[69]`＝尾通知 `mov edx,<送达码>`）。
pub const LOAD_REQUEST_FILL_FORK_INDEX: usize = 69;
/// 尾通知键（S1 尾序：`mov ecx,0x40090064; call FUN_6f30eda0`＝屏 slot3 事件通道）。
pub const LOAD_REQUEST_FILL_NOTIFY_KEY: u32 = 0x40090064;
/// 会话生成 tag（S1 尾序：`mov ecx,'LOOP'(0x4c4f4f50); call FUN_6f30e610`）。
pub const LOAD_REQUEST_FILL_SESSION_TAG: u32 = 0x4c4f4f50;

/// 单个装载请求填充体的钉值行（S1）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LoadRequestFillSite {
    /// 体入口 VA。
    pub va: u32,
    /// 尾通知 `mov edx,<送达码>` 站（S1 `fork-imm`）。
    pub fork_site: u32,
    /// 送达码＝屏 slot3 case 号（`FUN_6f30eda0` 第二实参）。
    pub delivery_code: u32,
    /// 原版属主屏/case。
    pub owner: &'static str,
}

/// 四址填充族全表（S1，序＝0xF0 步进序）。
pub const LOAD_REQUEST_FILL_SITES: [LoadRequestFillSite; 4] = [
    LoadRequestFillSite {
        va: 0x6f2d8790,
        fork_site: 0x6f2d884a,
        delivery_code: 3,
        owner: "LoadSaved 屏 14 case0",
    },
    LoadRequestFillSite {
        va: 0x6f2d8880,
        fork_site: 0x6f2d893a,
        delivery_code: 0x14,
        owner: "MainMenu case5 Credits／case6 测试图",
    },
    LoadRequestFillSite {
        va: 0x6f2d8970,
        fork_site: 0x6f2d8a2a,
        delivery_code: 0x0d,
        owner: "Skirmish Play case11",
    },
    LoadRequestFillSite {
        va: 0x6f2d8a60,
        fork_site: 0x6f2d8b1a,
        delivery_code: 4,
        owner: "ViewReplay 屏 13 case0",
    },
];

// ===== S2：续臂三体（LS case3／VR case4／Skirmish case0xd） =====

/// 续臂三体骨架指令数（S2 `twin-*-skeleton`：202 vs 202，位址归 `#`＋`edx` 立即数归 `?`）。
pub const CONTINUATION_SKELETON_INSNS: usize = 202;
/// 存档支 CSaveGame 构造体（S2 `arm-call-CSaveGame 构造`；E-0060）。
pub const CONTINUATION_CSAVEGAME_CTOR: u32 = 0x6f1bb0f0;
/// 存档支联机 GameSetup 注册（S2 `arm-call-联机 GameSetup 注册`；记录 `+0x14` 路径名入 E-0076 槽 15）。
pub const CONTINUATION_ONLINE_SETUP_REGISTER: u32 = 0x6f22fb40;
/// 会话装配面（S2 `arm-call-会话装配面`＝12 参形／9 参形共用的 `FUN_6f283320`）。
pub const CONTINUATION_SESSION_ASSEMBLY: u32 = 0x6f283320;
/// 事件注销原语（S2 `arm-call-注销`＝`FUN_6f30fa20([event+0x10])`）。
pub const CONTINUATION_UNREGISTER: u32 = 0x6f30fa20;
/// 臂尾收尾体（S2 `arm-call-收尾`）。
pub const CONTINUATION_TAIL: u32 = 0x6f1bd940;
/// 存档支 `flags` 字面（S2：`记录 flags[+0xc]==0x200` 分支→12 参形；`!=0x200`→9 参形）。
pub const SAVED_GAME_FLAGS_LITERAL: u32 = 0x200;

/// 续臂单臂钉值行（S2）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContinuationArm {
    /// 臂体入口 VA。
    pub va: u32,
    /// 原版属主 case。
    pub owner: &'static str,
    /// 四站 `mov edx,<常量>` 值（＝`FUN_6f283320` 的 `edx` 实参；E-0338 G3-5 mode 域对合候选，
    /// 业务名沿留）。
    pub mode_edx: u32,
}

/// 续臂三体全表（S2；骨架逐条全等，唯一差＝`edx` 常量）。
pub const CONTINUATION_ARMS: [ContinuationArm; 3] = [
    ContinuationArm {
        va: 0x6f2cb820,
        owner: "LoadSaved case3",
        mode_edx: 4,
    },
    ContinuationArm {
        va: 0x6f2cc180,
        owner: "ViewReplay case4",
        mode_edx: 5,
    },
    ContinuationArm {
        va: 0x6f2cc4b0,
        owner: "Skirmish case0xd",
        mode_edx: 0x0e,
    },
];

// ===== S3：LAN 读档局入口直调形（屏 10 LMLoad case0） =====

/// 屏 10 `LMLoad` case0 入口（S3；callers 恰一＝`0x6f2d22f0` LMLoad slot3）。
pub const LM_LOAD_ENTRY: u32 = 0x6f2cd2e0;
/// 唯一 caller（S8 `callers-0x6f2cd2e0`）。
pub const LM_LOAD_ENTRY_CALLER: u32 = 0x6f2d22f0;
/// 直调 `FUN_6f283320` 的 call 站（S3 `flags-0x200-literal`：实参块含 `push 0x200`）。
pub const LM_LOAD_DIRECT_CALL_SITE: u32 = 0x6f2cd3df;
/// 直调 `flags` 字面（S3：`0x200`；与存档局位 `+0x200` 同值异域）。
pub const LM_LOAD_FLAGS_LITERAL: u32 = 0x200;
/// 直调第三实参（S3：`0xc`）。
pub const LM_LOAD_MODE_ARG: u32 = 0xc;
/// 存档会话对象字段（S3 `field-0x168`：屏持有指针 `[edi+0x168]`，与 VR case0 `param_8=this+0x168` 同域）。
pub const LM_LOAD_SESSION_OBJECT_FIELD: u32 = 0x168;
/// `[会话+0x400]` 在场门站（S3 `gate-0x400`：站×2，与 `FUN_6f282fc0` 存档局支同门同域）。
pub const LM_LOAD_PRESENCE_GATES: [u32; 2] = [0x6f2cd38a, 0x6f2cd3a3];
/// 存档会话对象在场门字段（S5 `gate-0x400` 同域）。
pub const LM_LOAD_PRESENCE_FIELD: u32 = 0x400;
/// 直调实参取自存档会话对象的字段域（S3：`+0x3e4`／`+0x379`／`+0x37c`／`+0x404`；逐参语义名沿留）。
pub const LM_LOAD_SESSION_FIELDS: [u32; 4] = [0x3e4, 0x379, 0x37c, 0x404];
/// 败支虚调槽（S3 `fail-vt+0x12c`＝槽 75 `IdReg` `FUN_6f1c44f0`；E-0126⑥）。
pub const LM_LOAD_FAIL_VT_SLOT: u32 = 0x12c;
/// 选中名 getter（S3：`FUN_6f29bf10`，空→取串 `0x200` 弹窗）。
pub const LM_LOAD_SELECTED_NAME_GETTER: u32 = 0x6f29bf10;
/// 存档装载准备体（S3 `存档装载准备(洞登记)`；**body 未取＝新洞**，不猜其角色）。
pub const LM_LOAD_SAVE_PREP: u32 = 0x6f2c5980;
/// 偏好玩家名读（S3：`FUN_6f023e60(0x41, …, 0x1000)`）。
pub const LM_LOAD_PLAYER_NAME_PREF: u32 = 0x41;
/// 成功支通知注册（S3 `double-register`：`FUN_6f30eda0(this,0)`＋`(this,1)`）。
pub const LM_LOAD_NOTIFY_REGISTER: u32 = 0x6f30eda0;
/// 入口尾体（S3 `尾`）。
pub const LM_LOAD_TAIL: u32 = 0x6f771125;

/// 局域网房主入口形（S3：`FUN_6f2cd000`＝LMCreate Play 主路与 `FUN_6f2cd2e0`＝LMLoad 为**孪生直调形**）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LanHostEntryForm {
    /// 入口 VA。
    pub va: u32,
    /// 直调 `FUN_6f283320` 的 `flags` 实参。
    pub flags: u32,
    /// 会话字段源。
    pub session_source: &'static str,
    /// 产品承载点（`runtime.rs` 屏 9／屏 10 臂）。
    pub product_arm: &'static str,
}

/// 两形对表（S3：同直调形，差 `flags` 与会话字段源）。
pub const LAN_HOST_ENTRY_FORMS: [LanHostEntryForm; 2] = [
    LanHostEntryForm {
        va: 0x6f2cd000,
        flags: 1,
        session_source: "创房态（E-0323 屏 9 Play 主路）",
        product_arm: "(9,0) LMCreate Play",
    },
    LanHostEntryForm {
        va: 0x6f2cd2e0,
        flags: 0x200,
        session_source:
            "存档会话对象 `[edi+0x168]`（`+0x3e4/+0x379/+0x37c/+0x404`，`+0x400` 在场门）",
        product_arm: "(10,0) LMLoad OK",
    },
];

// ===== S4：`return_screen=10` 来源（DAT_6fb69028 写 0xa） =====

/// 屏 10 `LMLoad` case3 体（S4：callers 恰一＝`0x6f2d22f0`；kind==1 支写 `DAT_6fb69028=0xa`）。
pub const LM_LOAD_RETURN_SCREEN_WRITER: u32 = 0x6f2d4120;
/// `DAT_6fb69028=0xa` 写站（S4 `dat6fb69028=0xa`）。
pub const LM_LOAD_RETURN_SCREEN_WRITE_SITE: u32 = 0x6f2d41dc;
/// 写值（0xa＝屏 10 自身；消费后重置哨兵 `0x11`，见 `lan::LanChatroomState::consume_return_screen`）。
pub const LM_LOAD_RETURN_SCREEN_VALUE: u8 = 0x0a;
/// 会话退出原语（S4 `call-会话退出`＝`FUN_6f30ecd0(1)`）。
pub const LM_LOAD_SESSION_EXIT: u32 = 0x6f30ecd0;
/// 延迟切屏（S4 `call-延迟切屏`＝`FUN_6f2e4410(0xb)` 进屏 11）。
pub const LM_LOAD_DELAYED_SWITCH: u32 = 0x6f2e4410;
/// 延迟切屏目标（S4 `e4410-0xb`）。
pub const LM_LOAD_DELAYED_SWITCH_ARG: u8 = 0x0b;

// ===== S6：GameChatroom StartGame 臂收口（`FUN_6f2dc570`） =====

/// 屏 11 `StartGame` 臂体（S6；E-0125 未决① 落地）。
pub const START_GAME_ARM: u32 = 0x6f2dc570;
/// 网络槽门体（S6：NONE 哨兵＋玩家记录 stride `0x304`；`usercall ECX=槽`＝签名伪影候选，E-0206 先例）。
pub const START_GAME_NET_SLOT_GATE: u32 = 0x6f30e890;
/// NONE 魔数哨兵（S6 `none-magic`）。
pub const START_GAME_NONE_MAGIC: u32 = 0x4e4f4e45;
/// 玩家记录步进（S6 `stride-0x304`）。
pub const START_GAME_RECORD_STRIDE: u32 = 0x304;
/// 槽域字段（S6 `278-28c`：`{+0x278<3 门, +0x28c 值}`）。
pub const START_GAME_SLOT_GATE_FIELDS: [u32; 2] = [0x278, 0x28c];
/// TeamSetup getter（S6／S7：`FUN_6f2821e0`→`DAT_6fbe4fe0`；E-0102⑦）。
pub const START_GAME_TEAMSETUP_GETTER: u32 = 0x6f2821e0;
/// 阵容记录组 getter（S6／S7：`lea eax,[ecx+0x18]; ret`＝`{基+0x18/计数+0x1c/数组+0x20}`）。
pub const START_GAME_ROSTER_GETTER: u32 = 0x6f287280;
/// 阵容记录步进（S6 `walk-stride-9`）。
pub const START_GAME_ROSTER_STRIDE: usize = 9;
/// 阵容记录占用字节下标（S6 `byte-slots-2-4`：`[+2]==2` 计占用）。
pub const START_GAME_ROSTER_OCCUPIED_INDEX: usize = 2;
/// 阵容记录队伍字节下标（S6：`[+4]` 队伍号）。
pub const START_GAME_ROSTER_TEAM_INDEX: usize = 4;
/// 占用标记值（S6：`[+2]==2`）。
pub const START_GAME_ROSTER_OCCUPIED: u8 = 2;
/// 裁判队号（S6：`==0xc` 裁判队计数）。
pub const START_GAME_REFEREE_TEAM: u8 = 0xc;
/// 门域 getter（S6／S7：`mov eax,[ecx+0xc]; ret`）。
pub const START_GAME_GATE_FIELD_GETTER: u32 = 0x6f2820b0;
/// 非法阵容弹窗实参（S6：`弹窗(0,0,0,4,0)`——与 Skirmish 地图门 `(0,0,0,4,1)` 差末参）。
pub const START_GAME_ILLEGAL_POPUP_ARGS: [u32; 5] = [0, 0, 0, 4, 0];
/// 取串原语（S6：非法支取串 `0x200`）。
pub const START_GAME_STRING_FETCH: u32 = 0x6f090b00;
/// 弹窗体（S6）。
pub const START_GAME_POPUP: u32 = 0x6f29e8f0;
/// 合法支隐面板虚调槽（S6 `vt+0x10c-hide`：隐 AdvancedOptions 面板）。
pub const START_GAME_HIDE_PANEL_VT_SLOT: u32 = 0x10c;
/// `+0x610` latch 通知体（S6／S7：latch 比对相等→尾跳 `0x6f83fa30` provider-0xe 转发族）。
/// E-0341 增补 EV22 事实E22-① 体级定谳：31B（getter(**0xd**)→[+0x10]→[+8]→
/// `cmp esi,[eax+0x610]` latch 门→**je rel32** 站 `0x6f30d5da`→`0x6f83fa30`
/// 〔条件跳非尾跳〕）；唯一 E8 caller `0x6f2dc6d0`∈`FUN_6f2dc570`＝case0
/// StartGame 臂（E-0341 fact④ join）。
pub const START_GAME_LATCH_NOTIFY: u32 = 0x6f30d5c0;
/// latch 字段（S7：`cmp esi,[…+0x610]`）。
pub const START_GAME_LATCH_FIELD: u32 = 0x610;
/// provider-0xe 转发族头（S7；`FUN_6f84ed30` 伪码名＝归属伪影登记）。
/// E-0341 增补 EV22 事实E22-① 孪生收口（E-0338 未决⑥⑦闭）定谳：22B 无 +0x610
/// 门变体＝getter(0xe)→je→尾 E9 `0x6f83fa40`→`FUN_6f84ed30`（11B＝组件 vt
/// slot12 尾跳，与 `FUN_6f852150` slot13 孪生）；E8/E9/dword 三通道零引用＝
/// **死代码变体**（唯一到达路＝`0x6f30d5c0` 的 je）；上记「伪码名归属伪影」
/// 升级定谳＝Ghidra 伪码归属伪影第三起（batch_decompile fa30 返 30d5c0 名／
/// callers fa30 返 2dc570 合并体边＝字节面权威两体分立）。E-0341 增补 EV22 续
/// 事实E22-⑥ 尾跳真目标体级：`84ed30`→**`FUN_6f85a400`**（122B＝真 slot12：
/// state==4 门∧远端会话旗→`FUN_6f855bb0`）、`852150`→**`FUN_6f864a50`**（真
/// slot13：state∈{4,5} 门→`FUN_6f855f30`）——双孪生闭合；组件类定谳＝
/// `Net::NetClient`（组件 vft `0x6fa678d8` 真 18 槽）。
pub const START_GAME_PROVIDER_FORWARD: u32 = 0x6f83fa30;
/// TeamSetup 两单存体（S6：`[+0x34]=0`／`[+0x38]=0`）。
pub const START_GAME_TEAMSETUP_CLEAR: [u32; 2] = [0x6f286d40, 0x6f286d60];
/// TeamSetup 清零字段（S7：`mov [ecx+0x34],eax`／`mov [ecx+0x38],eax`；语义名沿留）。
pub const START_GAME_TEAMSETUP_FIELDS: [u32; 2] = [0x34, 0x38];
/// 臂尾体（S6 `尾`）。
pub const START_GAME_TAIL: u32 = 0x6f771125;

/// `StartGame` 臂门序单步（S6 全转录序）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StartGameGateStep {
    /// 体/站 VA。
    pub va: u32,
    /// 步骤角色。
    pub role: &'static str,
}

/// `StartGame` 臂门序（S6 转录；**零装载请求填充、零会话生成、零通知**＝create/load 不分叉）。
pub const START_GAME_GATE_ORDER: [StartGameGateStep; 10] = [
    StartGameGateStep {
        va: 0x6f30e890,
        role: "网络槽门（NONE 哨兵 0x4e4f4e45＋记录 stride 0x304＋{+0x278<3,+0x28c}）",
    },
    StartGameGateStep {
        va: 0x6f2821e0,
        role: "TeamSetup getter（DAT_6fbe4fe0）",
    },
    StartGameGateStep {
        va: 0x6f287280,
        role: "阵容记录组 getter（lea eax,[ecx+0x18]）",
    },
    StartGameGateStep {
        va: 0x6f2820b0,
        role: "门域 getter（[ecx+0xc]）",
    },
    StartGameGateStep {
        va: 0x6f090b00,
        role: "非法阵容取串 0x200",
    },
    StartGameGateStep {
        va: 0x6f29e8f0,
        role: "非法阵容弹窗 (0,0,0,4,0)",
    },
    StartGameGateStep {
        va: 0x6f30d5c0,
        role: "合法支 +0x610 latch 通知（→0x6f83fa30 provider-0xe 转发族）",
    },
    StartGameGateStep {
        va: 0x6f286d40,
        role: "TeamSetup +0x34=0（单存体）",
    },
    StartGameGateStep {
        va: 0x6f286d60,
        role: "TeamSetup +0x38=0（单存体）",
    },
    StartGameGateStep {
        va: 0x6f771125,
        role: "臂尾",
    },
];

// ===== 产品对合面（零行为登记／交接门） =====

/// 产品已接线的填充体（S1 表内唯一有生产消费点的形）：Skirmish Play 臂
/// `loading_request_chain`（R185 前落，E-0338 G2 登记＋布防）。
pub const PRODUCT_WIRED_FILL_VA: u32 = 0x6f2d8970;
/// 产品未接线的姊妹形（LoadSaved 屏 14／MainMenu／ViewReplay 屏 13）——三屏装载执行面
/// 无世界相位承载，登记不接线（E-0338 增补 ③ 产品差距 2）。
pub const PRODUCT_UNWIRED_FILL_VAS: [u32; 3] = [0x6f2d8790, 0x6f2d8880, 0x6f2d8a60];
/// 屏 11 `StartGame` 臂交接放行源（S6：create/load 不分叉）：`8`＝创房/加入源、`10`＝读档源。
pub const START_HANDOFF_RETURN_SCREENS: [u8; 2] = [8, 10];

/// 屏 11 `StartGame` 臂交接门（S6 定谳：本臂不分叉 create/load，两源同交接）。
///
/// `8`＝`LMCreate` 创房／`LMJoin` 加入源（`open_hosted` 写 8），`10`＝`LMLoad` 读档源
/// （S4 `DAT_6fb69028=0xa`）；其余值非本臂可达态（退房消费后为哨兵 `0x11`，此时已离屏 11）。
pub fn start_handoff_allowed(return_screen: u8) -> bool {
    START_HANDOFF_RETURN_SCREENS.contains(&return_screen)
}

/// 交接登记行的来源标签（两源分立便于审计；读档源＝`S3` 直调形会话后继）。
pub fn start_handoff_source(return_screen: u8) -> &'static str {
    if return_screen == 10 {
        "lan-chatroom-start-load"
    } else {
        "lan-chatroom-start"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 交接门只放行两源（S6 不分叉），来源标签两源分立。
    #[test]
    fn start_handoff_gate_covers_both_sources_only() {
        assert!(start_handoff_allowed(8));
        assert!(start_handoff_allowed(10));
        for rs in [0u8, 1, 9, 11, 0x11, 0xff] {
            assert!(
                !start_handoff_allowed(rs),
                "return_screen={rs:#x} 非本臂可达态"
            );
        }
        assert_eq!(start_handoff_source(8), "lan-chatroom-start");
        assert_eq!(start_handoff_source(10), "lan-chatroom-start-load");
    }

    /// 四址族步进序与送达码（S1）自洽：相邻入口差恰 0xF0、送达码四值互异。
    #[test]
    fn fill_family_stride_and_codes() {
        for w in LOAD_REQUEST_FILL_SITES.windows(2) {
            assert_eq!(w[1].va - w[0].va, LOAD_REQUEST_FILL_STRIDE);
        }
        let mut codes: Vec<u32> = LOAD_REQUEST_FILL_SITES
            .iter()
            .map(|s| s.delivery_code)
            .collect();
        codes.sort_unstable();
        codes.dedup();
        assert_eq!(codes.len(), 4);
        assert_eq!(LOAD_REQUEST_FILL_SITES[2].va, PRODUCT_WIRED_FILL_VA);
        for va in PRODUCT_UNWIRED_FILL_VAS {
            assert!(LOAD_REQUEST_FILL_SITES.iter().any(|s| s.va == va));
        }
    }
}
