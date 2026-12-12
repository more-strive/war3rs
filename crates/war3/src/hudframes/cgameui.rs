//! CGameUI ctor 域契约表（E-0193 增补事实B/E/F/G：成员 27 行+建帧 7 行+注册站锚+ENDING_EMISSION）。

// ─────────────────────────
// CGameUI ctor 域契约（E-0193 增补事实B/E/F/G，2026-11-14 轮5/轮6）
// ─────────────────────────

/// CGameUI ctor（FUN_6f349fa0，6120B）逐成员契约行：this 槽（dword 索引）×
/// Ordinal_401 分配尺寸 × ctor VA × 定名。来源：Ghidra RTTI vtable 直名
/// （e0193a/e0193d batch_decompile 体首）或既有 E-ID 定名。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CGameUiMember {
    /// this 槽索引（this+slot*4）；`None`=不驻槽（ctor 临时体）。
    pub slot: Option<u16>,
    /// Ordinal_401 分配尺寸（字节；CGameUI.cpp 行号见 e0193d 摘要）。
    pub size: u32,
    /// ctor VA（FUN_ 直址；就地 vtable 成员=基构 FUN_6f055c90）。
    pub ctor: u32,
    /// RTTI/证据定名。
    pub name: &'static str,
    /// 定名来源标签（rtti=E-0193 增补直名；E-xxxx=既有档）。
    pub source: &'static str,
}

/// CGameUI ctor 域成员全表（27 行；e0193d 摘要事实E 全表转录——四
/// CSimpleMessageFrame 各驻一槽、三 Mode 基构同体）。
pub const CGAMEUI_MEMBERS: &[CGameUiMember] = &[
    CGameUiMember {
        slot: Some(0xdd),
        size: 0x170,
        ctor: 0x6f31_8330,
        name: "CSimpleFadeTimer",
        source: "rtti",
    },
    CGameUiMember {
        slot: None,
        size: 0x8fc,
        ctor: 0x6f0b_6a00,
        name: "CSimpleTop",
        source: "rtti",
    },
    CGameUiMember {
        slot: Some(0xf6),
        size: 0x1c0,
        ctor: 0x6f0b_b2a0,
        name: "CSimpleButton",
        source: "rtti",
    },
    CGameUiMember {
        slot: Some(0xf2),
        size: 0x1c0,
        ctor: 0x6f37_fc80,
        name: "CCommandBar",
        source: "rtti",
    },
    CGameUiMember {
        slot: Some(0xf1),
        size: 0x154,
        ctor: 0x6f38_0f40,
        name: "CInfoBar",
        source: "rtti",
    },
    CGameUiMember {
        slot: Some(0xf7),
        size: 0x184,
        ctor: 0x6f38_0980,
        name: "CHeroBar",
        source: "rtti",
    },
    CGameUiMember {
        slot: Some(0xf8),
        size: 0x154,
        ctor: 0x6f38_3400,
        name: "CPeonBar",
        source: "rtti",
    },
    CGameUiMember {
        slot: Some(0x93),
        size: 0x100,
        ctor: 0x6f37_1aa0,
        name: "CSelectionManager",
        source: "rtti",
    },
    CGameUiMember {
        slot: Some(0x94),
        size: 0x8c,
        ctor: 0x6f37_1660,
        name: "CDragScrollManager",
        source: "rtti",
    },
    CGameUiMember {
        slot: Some(0xf9),
        size: 0x194,
        ctor: 0x6f0c_1ac0,
        name: "CSimpleMessageFrame",
        source: "rtti",
    },
    CGameUiMember {
        slot: Some(0xfc),
        size: 0x194,
        ctor: 0x6f0c_1ac0,
        name: "CSimpleMessageFrame",
        source: "rtti",
    },
    CGameUiMember {
        slot: Some(0xfa),
        size: 0x194,
        ctor: 0x6f0c_1ac0,
        name: "CSimpleMessageFrame",
        source: "rtti",
    },
    CGameUiMember {
        slot: Some(0xfb),
        size: 0x194,
        ctor: 0x6f0c_1ac0,
        name: "CSimpleMessageFrame",
        source: "rtti",
    },
    CGameUiMember {
        slot: Some(0x85),
        size: 0x34,
        ctor: 0x6f37_1a30,
        name: "CSelectMode",
        source: "rtti",
    },
    CGameUiMember {
        slot: Some(0x84),
        size: 0x38,
        ctor: 0x6f34_b7d0,
        name: "CTargetMode",
        source: "rtti",
    },
    CGameUiMember {
        slot: Some(0x88),
        size: 0x14,
        ctor: 0x6f3c_29b0,
        name: "CBuildMode",
        source: "rtti",
    },
    CGameUiMember {
        slot: Some(0x90),
        size: 0x10,
        ctor: 0x6f38_3b40,
        name: "CQuestMode",
        source: "rtti",
    },
    CGameUiMember {
        slot: Some(0x91),
        size: 0x10,
        ctor: 0x6f38_3e80,
        name: "CScriptDialogMode",
        source: "rtti",
    },
    CGameUiMember {
        slot: Some(0xef),
        size: 0x668,
        ctor: 0x6f35_efb0,
        name: "CWorldFrameWar3",
        source: "rtti",
    },
    CGameUiMember {
        slot: Some(0xf0),
        size: 0x818,
        ctor: 0x6f38_2140,
        name: "CMinimap",
        source: "rtti",
    },
    CGameUiMember {
        slot: Some(0xfd),
        size: 0x264,
        ctor: 0x6f38_35c0,
        name: "CPortraitButton",
        source: "rtti",
    },
    CGameUiMember {
        slot: Some(0xfe),
        size: 0x1c0,
        ctor: 0x6f38_44e0,
        name: "CTimeOfDayIndicator",
        source: "rtti",
    },
    CGameUiMember {
        slot: Some(0xff),
        size: 0x1ec,
        ctor: 0x6f37_f380,
        name: "CChatEditBar",
        source: "E-0215",
    },
    CGameUiMember {
        slot: Some(0x108),
        size: 0x134,
        ctor: 0x6f38_3f10,
        name: "ConsoleUI",
        source: "E-0209①",
    },
    CGameUiMember {
        slot: Some(0x86),
        size: 0xc,
        ctor: 0x6f05_5c90,
        name: "CDragSelectMode",
        source: "rtti-vtable",
    },
    CGameUiMember {
        slot: Some(0x87),
        size: 0xc,
        ctor: 0x6f05_5c90,
        name: "CDragScrollMode",
        source: "rtti-vtable",
    },
    CGameUiMember {
        slot: Some(0x89),
        size: 0xc,
        ctor: 0x6f05_5c90,
        name: "CSignalMode",
        source: "rtti-vtable",
    },
];

/// ctor 期帧直建路径分型（E-0193 增补事实B/F）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CtorFrameBuildKind {
    /// CFrame 容器工厂（FUN_6f0a1760(0)，E-0225 FrameDef 型表 FRAME[1]）；
    /// CALL 站点（e0193 增补节三免费挖得）。
    ContainerFactory(u32),
    /// 按名建帧（FUN_6f0909c0，E-0167 CEscMenu 先例）；(名串 VA, CALL 站点)。
    ByName(u32, u32),
    /// 按名注册表门控惰建代理（FUN_6f090a60：FUN_6f06aef0 名查节点+0x48
    /// bit27 门→FUN_6f0907f0 宿主+0x12c 缓存工厂）；(名串 VA, CALL 站点)。
    /// **门态未逐名验证**——ctor 期条件直建非无条件。
    GatedLazyProxy(u32, u32),
    /// 成员 ctor 直建（ConsoleUI，E-0209① 唯一直证同站）。
    MemberCtor,
}

/// ctor 期帧直建行（this 槽×名×路径）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CtorFrameBuild {
    pub slot: u16,
    pub name: &'static str,
    pub kind: CtorFrameBuildKind,
}

/// ctor 期帧直建表（7 行，**ctor 体序**；e0193a 事实B+e0193d 事实F 转录——
/// 体序=伪码行序：+0x109 容器→SimpleConsole(+0x10a)→ConsoleUI(+0x108)→
/// +0x107 容器→ResourceBarFrame(+0xf3)→UpperButtonBarFrame(+0xf4)→
/// CinematicPanel(+0x100)；容器站点 0x6f34a797/0x6f34a943——全链体序单调
/// a797<a87d<a920<a943<ac5f<ac97<b3aa）。
pub const CGAMEUI_CTOR_FRAMES: &[CtorFrameBuild] = &[
    CtorFrameBuild {
        slot: 0x109,
        name: "CFrame@+0x109",
        kind: CtorFrameBuildKind::ContainerFactory(0x6f34_a797),
    },
    CtorFrameBuild {
        slot: 0x10a,
        name: "SimpleConsole",
        kind: CtorFrameBuildKind::GatedLazyProxy(0x6f98_c594, 0x6f34_a87d),
    },
    CtorFrameBuild {
        slot: 0x108,
        name: "ConsoleUI",
        kind: CtorFrameBuildKind::MemberCtor,
    },
    CtorFrameBuild {
        slot: 0x107,
        name: "CFrame@+0x107",
        kind: CtorFrameBuildKind::ContainerFactory(0x6f34_a943),
    },
    CtorFrameBuild {
        slot: 0xf3,
        name: "ResourceBarFrame",
        kind: CtorFrameBuildKind::GatedLazyProxy(0x6f98_b658, 0x6f34_ac5f),
    },
    CtorFrameBuild {
        slot: 0xf4,
        name: "UpperButtonBarFrame",
        kind: CtorFrameBuildKind::GatedLazyProxy(0x6f98_b644, 0x6f34_ac97),
    },
    CtorFrameBuild {
        slot: 0x100,
        name: "CinematicPanel",
        kind: CtorFrameBuildKind::ByName(0x6f98_b618, 0x6f34_b3aa),
    },
];

/// ctor 期直建帧的初始隐藏行（CGameUI ctor 体序内：建帧站之后随即对帧对象
/// 虚调 `vt+0xd0`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CtorFrameHide {
    /// this 槽索引（dword；帧对象指针存 `this+slot*4`——与 [`CtorFrameBuild::slot`]
    /// 同一记法）。
    pub slot: u16,
    /// 帧名（∈ [`CGAMEUI_CTOR_FRAMES`]）。
    pub name: &'static str,
    /// `call dword ptr [eax+0xd0]` 站点（EAX=帧对象 vtable、ECX=帧对象）。
    pub hide_site: u32,
}

/// ctor 期直建后**随即隐藏**的帧行（2026-12-12 WORLD-BLANK 定因窗登记；零新
/// REA job——事实源=在库 raw `e0193a-cgameui-frames` 的 CGameUI ctor 伪码
/// 〔FUN_6f349fa0：`in_ECX[0x100]=FUN_6f0909c0(…)` 后紧跟 `(*(*in_ECX[0x100]+0xd0))()`〕
/// ＋Game.dll 字节直读机械锚）。
///
/// 字节链（Game.dll sha256 `e04d1716…0c3a` 直读；站点序无分支无门）：
/// `0x6f34b3a5  B9 18 B6 98 6F        mov ecx,0x6f98b618`（名串 `CinematicPanel`）
/// `0x6f34b3aa  E8 11 56 D4 FF        call 0x6f0909c0`（按名建帧）
/// `0x6f34b3b4  89 87 00 04 00 00     mov [edi+0x400],eax`
/// `0x6f34b3e8  8B 8F 00 04 00 00     mov ecx,[edi+0x400]`
/// `0x6f34b3ee  8B 01                 mov eax,[ecx]`
/// `0x6f34b3f0  FF 90 D0 00 00 00     call dword ptr [eax+0xd0]`
///
/// 极性＝E-0177 定谳 `vt+0xd0`（CFrame 槽52）＝隐藏（三行为证据；E-0167
/// CEscMenu ctor「全 vt+0xd0=初始隐藏」同向先例）——即 CinematicPanel 在
/// CGameUI ctor 期**建完即隐藏**，首帧不发射；其显示面（过场模式族触发）
/// 未取证＝不建模不猜。
pub const CGAMEUI_CTOR_HIDE: &[CtorFrameHide] = &[CtorFrameHide {
    slot: 0x100,
    name: "CinematicPanel",
    hide_site: 0x6f34_b3f0,
}];

/// 两段注册站点（E-0193 增补事实A/G）：39 名表 20+19 两段装填 + 两哈希表
/// 宿主 .data 相邻单例对。
pub const REGISTRAR_A: (u32, u32, u32, u32) = (0x6f34_a2f5, 0x6fb6_9720, 0x6fbb_9d24, 0x6f09_0bd0);
pub const REGISTRAR_B: (u32, u32, u32, u32) = (0x6f34_a314, 0x6fb6_9810, 0x6fbb_9d4c, 0x6f09_0c90);
// (MOV ECX 站点, 表基 VA, 表宿主单例 VA, 装填器 VA)

/// 会话驱动的结果屏动态发射集（E-0177 G1/G2 + E-0193 增补节三/四，2026-11-14
/// 动态 HUD 班）。
///
/// 完整链（对局内路径，E-0177 触发链定案）：
/// `FUN_6f1c2a90`（对局结束 UI 入口，**one-shot**：this+0x324 未结束直返）
/// → `FUN_6f34f3a0` 取 CGameUI → 对局内支 → **`FUN_6f34f2c0` 惰性 getter**
/// （CGameUI+0x22c 空 → `FUN_6f380880` CGameOverMenu ctor——**GameResultDialog
/// 帧唯一按名创建点**（`FUN_6f0909c0`，父=CGameUI；39 名注册表外的 GOM 链，
/// E-0193 增补节三事实H 重定性）→ 注册确认/取消投递码 0/1 → 存槽）
/// → `FUN_6f3b3040(结果码,0,1,1)` → `FUN_6f3b3060` 文案/按钮变体（结果码
/// 0..3 路由旗帧对 +0x170/+0x174 显隐）→ **`FUN_6f356ac0(GOM,1)` 模态菜单
/// 切换 → slot9 onActivate `FUN_6f38bd20` → `FUN_6f391970(1)` →
/// GameResultDialog 帧 `vt+0xd4` 显示**；失活 slot10 `FUN_6f390a60` →
/// `FUN_6f391970(0)` → `vt+0xd0` 隐藏（极性=「0xd4=显/0xd0=隐」定谳，
/// 单一源 [`crate::glue::gameover::frame_vt`]；模型承载=arena `flags_c` 位0
/// 〔cframe `OFF_VISIBLE_GATE` 0xb0 & 3 域，槽9 守卫同源〕）。
///
/// 模型差异注记（不冒充原版）：原版帧体 Ending 期才惰建即显示；本表帧在
/// 结构绑定层恒在场（39 名域），动态面以显示位承载——非 Ending 相位隐藏位
/// 在身，Ending 相位显示位在身。
///
/// **沿留（快照无结果码）**：`FUN_6f3b3060` 的按钮级变体（0=Continue 可用/
/// 1=Restart 可用/2=两者/3=仅 Quit；旗帧 +0x170/+0x174 显隐+Quit 恒显）需要
/// 结果码输入——`HudSnapshot` 无该字段（E-0177 未决③：`FUN_6f1c3360` 返回
/// 域逐值未证），不猜：本表只承载对话框级显隐。
pub const ENDING_EMISSION: &[&str] = &["GameResultDialog"];
