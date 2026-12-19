//! HUD 显隐四态发射门（E-0328 增补四③〔ShowInterface `FUN_6f356480` 体级与
//! 显隐写入面〕消费；可写刀②；纯消费零 REA job 零 War3.exe 启动/attach
//! 零运行期探针 零视觉判读）。
//!
//! 消费面＝[`crate::world_runtime::misc_ui_flow::CinematicUiState`]（记录面
//! ——此前全 crates 无 HUD 消费，e0328 增补四③⑥）到 HUD 发射链的门控：
//! ①**四支帧面 journal**（[`show_interface_ops`]＝ShowInterface 体级逐站
//! 承载：入口补间取消前置门＋隐藏/显示两支的聊天条/控制权面/小地图/帧槽/
//! alpha/状态终值）；②**首帧发射门**（[`gate_first_frame`]＝四态决策——
//! state 0=引擎启动默认未证〔EV3 未决〕→门不生效、3=hidden→发射
//! （CinematicPanel 显＝引擎 `vt+0xd4`）、4=shown→抑制（隐＝`vt+0xd0`）、
//! 1/2=补间中态→维持〔完成站待核沿留〕）；③**产品消费**
//! ＝CinematicPanel 显隐面（E-0177 极性·[`HudRuntime::apply_cinematic_visibility`]
//! 既有面）由 [`gate_first_frame`] 驱动。
//!
//! **极性裁定（2026-12-19 R556 BATTLE-CINEGATEPOL-W 落码）**：初版把态
//! 3→抑制（隐）／4→发射（显），与引擎体级方向相反——E-0246 批 u
//! SEQ_6f356480（262 条·probe_e246u_callees_ev.py 三跑同哈希）机器读数＝
//! 隐藏支〔态 3〕对 `[+0x400]` 调 `vt+0xd4`（显·alpha 0xff）／显示支〔态 4〕
//! 调 `vt+0xd0`（隐·alpha 0），e0246 消费注记·批 v 勘正候选③裁定成立，
//! 本件按裁定翻转（裁定注记落 `docs/evidence/e0328.md`；id0x1e 桩 STUB_SEQ
//! 16 条施隐原语同向互证）。
//!
//! **R561 消费（2026-12-19 BATTLE-CINEWIRE-W·E-0328 增补三十七五面）**：
//! ①帧级 alpha 写面原语 `FUN_6f09ca50`（72B/31·[`FRAME_ALPHA_APPLY_VA`]＝
//! `[+0xac]` 帧 alpha 字节写站＋Unchanged 门＝arg2==0∧当前==arg1→no-op＋
//! `vt+0xa4` 写后通知＋子链递归）；②journal 六站补录（显示支
//! `[+0x41c]/[+0x424]`=(0xff,0)·`[+0x400]`=(0,0)；隐藏支 X 形互反
//! (0,0)×2＋(0xff,0)）＋辅助体站定谳（显示支 `[+0x3ac]`→SetMultiboard
//! `0x6f356bf0`／`[+0x3a8]`→SetLeaderboard `0x6f356900` 重挂·非空门；
//! 隐藏支两帧 `vt+0xd0` 直隐）；③三帧计数承载落位＝显示支 direct 形
//! `[+0x428]/[+0x3ec]/[+0x3f0]/[+0x3e4]` 各随 `mov [ecx+0x90],1`＋
//! `vt+0x68`（替换初版 FrameShowTrio 计数承载）＋补间支隔站形载/调站对；
//! ④完成链闭链＝CFadeTimer（COL `0x6fa863b4`·vt `0x6f9899c8` slot3=tick）
//! →alpha 求值（p=clamp((now−start)/duration,0,1)·state0=255.0×p 上行／
//! state1=255.0×(1−p) 下行）→超时→收尾（state0→(0xff,0)／state1→(0,0)→
//! 清理→完成事件尾跳回调 vt+0xc）→CGameUI vt[3] `0x6f3519c0`→id0x1e 臂→
//! 桩 `0x6f351980`（态 2→4/其余→3·panel_gate `[+0xac]≠0xff` 施隐）＝
//! e0246 批 v 候选④闭合。
//!
//! **R562 消费（2026-12-19 BATTLE-CINEWIRE-W 续棒·E-0328 增补三十八③＝
//! R560 沿留⑤「三帧族消费接线」）**：帧族业务名定谳承载（引擎侧名字串/
//! RTTI 断言锚，非观感推断）——三帧槽 `[+0x3ec]/[+0x3f0]/[+0x3e4]`＝
//! **CSimpleMessageFrame**（ctor 0x6f0c1ac0·vt 0x6f95cf38·CGameUI.cpp
//! @0x194 断言锚三连）；`[+0x41c]/[+0x424]`＝**CFrame**（壳/体两件·vt
//! 单源复用 frame_slot14::CFRAME_BASE_VT 0x6f95a760）；`[+0x428]`＝
//! **'SimpleConsole'**（名串锚 0x6f98c594）；`[+0x374]` 通道＝
//! **CSimpleFadeTimer**（ctor/tick/求值体三件·与 CFadeTimer 两类分立）＝
//! [`cgameui_ctor_frame_slots`] 建帧槽序记录面（CGameUI ctor
//! FUN_6f349fa0 6120B/1461 extent·七存槽站址序）＝三帧族消费接线的装配
//! 序对拍锚；R560 定谳① tag 门语义（tick 入参门 tag==0→proceed）＝
//! [`tick_proceeds`]＋[`TW_TAG_OFF`] 语义注记。
//!
//! **证据边界（沿留不猜）**：`[+0x3f4]/[+0x400]` 槽内帧与三帧族的
//! **实例序/显示位置/内容写方映射未证＝不推断**（EV3 明令「不得由偏移
//! 位置推断」——R560 类名定谳走 ctor 名字串/RTTI 断言锚引擎侧证据，
//! 实例序仍无锚）；CSimpleMessageFrame 三帧的内容写方域未取证＝沿留；
//! `+0x90`/`vt+0x68-64` 对偶的**语义名未证**＝R560 未决②（帧消费域窗）；
//! `[+0x428]` SimpleConsole 走 `vt+0x68/64` 显隐原语——到产品 flags 位
//! 映射未证＝不接 CinematicPanel 同族消费；补间体
//! `FUN_6f32e050/6f32e080/6f322670/6f322330` raw MISSING＝站名沿留（EV3
//! U-H3）；state==2 忙态（R471 busy2 判域）语义名未证＝域窗；求值
//! f32→字节转换指令未转录＝模型 f32 公式面承载（端点 0/255 钉值·中点
//! 不钉）；gate 首帧门 1/2=补间中态仍维持现显隐（完成站桩是完成时点
//! 语义·见 [`event30_stub`]）。

/// `ShowInterface` 体（E-0328 增补四③·E-0231a raw）。
pub const SHOW_INTERFACE_VA: u32 = 0x6f35_6480;
/// `[CGameUI+0x180]` 界面态槽（四态写站 `0x6f356503/5cd/7a3/86a`·c78680
/// 010000+imm 小端）。
pub const INTERFACE_STATE_OFF: u32 = 0x180;
/// `[CGameUI+0x1ac]` 控制权槽（`FUN_6f34ebd0` 写面）。
pub const USER_CONTROL_OFF: u32 = 0x1ac;
/// `[CWorldFrame+0x1c0]=!flag`（经 `[+0x3bc]`）。
pub const WORLD_UC_OFF: u32 = 0x1c0;
/// `[CGameUI+0x1b0]`（`EnableUserUI`；flag=0 支清零）。
pub const USER_UI_OFF: u32 = 0x1b0;
/// `[CGameUI+0x28c]` 字幕偏好（`ForceCinematicSubtitles` 域）。
pub const SUBTITLES_OFF: u32 = 0x28c;
/// 控制权面体（`FUN_6f34ebd0(flag,1,1)`——EV3 两支各一调）。
pub const USER_CONTROL_FACE_VA: u32 = 0x6f34_ebd0;
/// alpha 体（`FUN_6f0b9db0`：隐藏支 0／显示支 0xff）。
pub const ALPHA_VA: u32 = 0x6f0b_9db0;
/// CMinimap 对象槽（`[+0x3c0]`；写 `+0x624`/`+0x61c`）。
pub const MINIMAP_SLOT_OFF: u32 = 0x3c0;
/// 帧槽偏移（EV3 隐藏支在档四槽；`[+0x3f4]` 槽内帧**到帧名映射未证＝不推断**）。
pub const FRAME_SLOT_3F4: u32 = 0x3f4;
/// CSimpleMessageFrame 实例槽三连（R560 定谳③：同族 ctor
/// [`SIMPLE_MESSAGE_FRAME_CTOR_VA`]·CGameUI.cpp@0x194 断言锚三连
/// {0x1dd/0x1e4/0x1f5}B·建帧窗 0x6f34af24/b029/b244；**实例序/显示位置
/// 映射未证＝不推断**）。
pub const FRAME_SLOT_3EC: u32 = 0x3ec;
pub const FRAME_SLOT_3F0: u32 = 0x3f0;
pub const FRAME_SLOT_3E4: u32 = 0x3e4;
/// 隐藏支深槽（`[+0x400] vt+0xd4`；槽内帧**到帧名映射未证＝不推断**）。
pub const FRAME_SLOT_400: u32 = 0x400;
/// 'SimpleConsole' 帧槽（R560 ctor 名字锚：名串 [`SIMPLE_CONSOLE_NAME_VA`]
/// →FUN_6f324ad0 解析→FUN_6f090a60 建载·站 0x6f34a86f-87d）。
pub const FRAME_SLOT_428: u32 = 0x428;
/// 帧级 alpha 写面站槽（增补三十七 E4 六站补录；R560 定谳③＝**CFrame
/// 实例槽两连**（TD `.?AVCFrame@@`·vt 同 frame_slot14::CFRAME_BASE_VT
/// 0x6f95a760·分配壳 [`CFRAME_SHELL_VA`]/体 [`CFRAME_BODY_VA`]；**实例
/// 序映射未证＝不推断**）。
pub const FRAME_SLOT_41C: u32 = 0x41c;
pub const FRAME_SLOT_424: u32 = 0x424;
/// 辅助体帧槽（multiboard/leaderboard 持有槽·业务名=e0311 SetMultiboard/
/// SetLeaderboard join·槽内帧到帧名映射未证＝不推断）。
pub const FRAME_SLOT_3AC: u32 = 0x3ac;
pub const FRAME_SLOT_3A8: u32 = 0x3a8;
/// 帧 alpha 字节域（`FUN_6f09ca50` 写站 `mov byte ptr [esi+0xac],bl`；
/// 0xff=满·id30 桩 panel_gate 读同一字节）。
pub const FRAME_ALPHA_OFF: u32 = 0xac;
/// 帧级 alpha 写面原语体（`FUN_6f09ca50`·72B/31 ret 8）。
pub const FRAME_ALPHA_APPLY_VA: u32 = 0x6f09_ca50;
/// 写后通知虚调（`vt+0xa4`＝slot41）。
pub const FRAME_ALPHA_NOTIFY_VT_OFF: u32 = 0xa4;
/// 显示支辅助体重挂体（SetMultiboard·e0311 业务名 join；非空门）。
pub const SHOW_MULTIBOARD_VA: u32 = 0x6f35_6bf0;
/// 显示支辅助体重挂体（SetLeaderboard；null 门共享尾 `0x6f3568e8`）。
pub const SHOW_LEADERBOARD_VA: u32 = 0x6f35_6900;
/// 隐藏支辅助体直隐站（`[+0x3ac]` vt+0xd0·站址锚）。
pub const HIDE_MULTIBOARD_STUB_VA: u32 = 0x6f35_6773;
/// 隐藏支辅助体直隐站（`[+0x3a8]` vt+0xd0·站址锚）。
pub const HIDE_LEADERBOARD_STUB_VA: u32 = 0x6f35_6785;
/// CFadeTimer 虚表（COL `0x6fa863b4`→TD『.?AVCFadeTimer@@』；六槽）。
pub const FADE_TIMER_VT_VA: u32 = 0x6f98_99c8;
/// tick 体（vt slot3·74B/26 ret 4；caller 三通道 E8/E9=0＋全镜像 dword 恰 1）。
pub const FADE_TICK_VA: u32 = 0x6f33_1f70;
/// alpha 求值体（163B/48·tick 唯一 callee）。
pub const FADE_EVAL_VA: u32 = 0x6f32_2430;
/// 收尾体（104B/37·完成事件尾跳回调 vt+0xc）。
pub const FADE_FINISH_VA: u32 = 0x6f33_e070;
/// 复位族体（115B/37·vt 写＋内件清＋flag0 收尾不派回调）。
pub const FADE_RESET_VA: u32 = 0x6f31_c250;
/// 补间注册原语体（85B/27·旧柄清→timer 机→五域存储）。
pub const FADE_REGISTER_VA: u32 = 0x6f7c_0480;
/// 补间上行体（state=0·115B/39 ret 0x10）。
pub const FADE_TWEEN_UP_VA: u32 = 0x6f32_22b0;
/// 补间下行体（state=1·同构对 diff 恰 4 站）。
pub const FADE_TWEEN_DOWN_VA: u32 = 0x6f32_25f0;
/// CGameUI 全局事件块（`+8`=`0x6fb69680`＝事件 id 槽）。
pub const EVENT_BLOCK_VA: u32 = 0x6fb6_9678;
pub const EVENT_BLOCK_ID_VA: u32 = 0x6fb6_9680;
/// CGameUI vt[3] 完成事件分派体。
pub const CGAMEUI_VT3_DISPATCH_VA: u32 = 0x6f35_19c0;
/// id0x1e 桩（态 2→4/其余→3·panel_gate `[+0xac]≠0xff` 施隐）。
pub const EVENT30_STUB_VA: u32 = 0x6f35_1980;
/// 补间通道偏移（CGameUI +0x2a8/+0x2ec/+0x330 三通道＝CFadeTimer 族；
/// +0x374 异形通道＝**CSimpleFadeTimer**（R560 定谳②：ctor/tick/求值体
/// 三件＋CGameUI.cpp@0x818 断言锚·与 CFadeTimer 两类分立）。
pub const TWEEN_CHANNEL_2A8_OFF: u32 = 0x2a8;
pub const TWEEN_CHANNEL_2EC_OFF: u32 = 0x2ec;
pub const TWEEN_CHANNEL_330_OFF: u32 = 0x330;
pub const TWEEN_CHANNEL_374_OFF: u32 = 0x374;
/// 补间六字段偏移（CFadeTimer 记录面·增补三十七 E2）。
pub const TW_START_OFF: u32 = 0x28;
pub const TW_DURATION_OFF: u32 = 0x2c;
pub const TW_STATE_OFF: u32 = 0x34;
pub const TW_FRAME_OFF: u32 = 0x38;
pub const TW_CALLBACK_OFF: u32 = 0x3c;
/// `[+0x40]` tag＝CKeyEvent id（R560 定谳①：到期 thunk 传
/// `&CKeyEvent{+8=tag,+0x10=delay}`→tick 入参门 `[arg1+8]==0` 即
/// tag==0→proceed＝ShowInterface 补间族注册 arg2=0 正常执行；tag≠0
/// 事件臂注册者 tick 早退 ret 0——见 [`FadeTweenRecord::tick_proceeds`]）。
pub const TW_TAG_OFF: u32 = 0x40;
/// 补间支 `[+0x428]` 隔站形载/调站（fadein 支·增补三十七 E4）。
pub const TWEEN_PAIR_LOAD_FADEIN_VA: u32 = 0x6f35_64f7;
pub const TWEEN_PAIR_CALL_FADEIN_VA: u32 = 0x6f35_6519;
/// 补间支 `[+0x428]` 隔站形载/调站（fadeout 支）。
pub const TWEEN_PAIR_LOAD_FADEOUT_VA: u32 = 0x6f35_6797;
pub const TWEEN_PAIR_CALL_FADEOUT_VA: u32 = 0x6f35_67b9;

// ── 帧族类名定谳面（R560 增补三十八③·CGameUI ctor 建帧名字锚） ─────────

/// CSimpleMessageFrame 同族 ctor（R560：`[0x6f0c1ac0,0x6f0c1bf3)` 307B/39·
/// vt [`SIMPLE_MESSAGE_FRAME_VT_VA`]·TD `.?AVCSimpleMessageFrame@@`）。
pub const SIMPLE_MESSAGE_FRAME_CTOR_VA: u32 = 0x6f0c_1ac0;
/// CSimpleMessageFrame 虚表（R560）。
pub const SIMPLE_MESSAGE_FRAME_VT_VA: u32 = 0x6f95_cf38;
/// 'SimpleConsole' 名串（R560 ctor 名字锚·`[+0x428]` 槽建载名）。
pub const SIMPLE_CONSOLE_NAME_VA: u32 = 0x6f98_c594;
/// CFrame 分配壳（R560：`[0x6f0a1760,0x6f0a17e6)` 134B/48·CFrame.cpp@0x168）。
pub const CFRAME_SHELL_VA: u32 = 0x6f0a_1760;
/// CFrame 体（R560：`[0x6f0a0b80,0x6f0a0ce3)` 355B/70·CFrame.cpp@0xe2B）。
pub const CFRAME_BODY_VA: u32 = 0x6f0a_0b80;
/// CFrame vt＝0x6f95a760——**单源复用** [`crate::game_hud::frame_slot14::
/// CFRAME_BASE_VT`]（E-0333 域既档同表·不另立常量）。
/// CSimpleFadeTimer（`[+0x374]` 通道类·R560 定谳②）主 vt（ctor 写站
/// `mov [edi],0x6f98993c`）。
pub const SIMPLE_FADE_TIMER_VT_VA: u32 = 0x6f98_993c;
/// CSimpleFadeTimer 内嵌 CEventTimer vt（ctor 写站 `mov [edi+0x124],
/// 0x6f9899ac`）。
pub const SIMPLE_FADE_TIMER_EMBEDDED_VT_VA: u32 = 0x6f98_99ac;
/// CSimpleFadeTimer ctor（R560：`[0x6f318330,0x6f318409)` 217B/47 SEH 形·
/// CGameUI.cpp@0x818 断言锚·R471 两臂布局对合）。
pub const SIMPLE_FADE_TIMER_CTOR_VA: u32 = 0x6f31_8330;
/// CSimpleFadeTimer tick（内嵌表 slot3·84B/28·`lea ecx,[esi-0x124]` 外壳回指）。
pub const SIMPLE_FADE_TIMER_TICK_VA: u32 = 0x6f33_1fc0;
/// CSimpleFadeTimer alpha 求值体（270B/75·caller 恰 1=0x6f331fdd）。
pub const SIMPLE_FADE_TIMER_EVAL_VA: u32 = 0x6f32_24e0;
/// CGameUI ctor（R560 extent 新钉：`[0x6f349fa0,0x6f34b788)` 6120B/1461·
/// ctor 清零站 0x6f349ff7·CinematicPanel 建帧链 0x6f34b3a5/aa/b4 既档 join）。
pub const CGAMEUI_CTOR_VA: u32 = 0x6f34_9fa0;
/// CGameUI ctor 七帧存槽写站（站址序见 [`cgameui_ctor_frame_slots`]）。
pub const CGAMEUI_SLOT_STORE_424: u32 = 0x6f34_a79e;
pub const CGAMEUI_SLOT_STORE_428: u32 = 0x6f34_a884;
pub const CGAMEUI_SLOT_STORE_41C: u32 = 0x6f34_a94a;
pub const CGAMEUI_SLOT_STORE_374: u32 = 0x6f34_a9fb;
pub const CGAMEUI_SLOT_STORE_3E4: u32 = 0x6f34_af61;
pub const CGAMEUI_SLOT_STORE_3F0: u32 = 0x6f34_b060;
pub const CGAMEUI_SLOT_STORE_3EC: u32 = 0x6f34_b27b;

use crate::world_runtime::misc_ui_flow::{
    INTERFACE_FADEIN, INTERFACE_FADEOUT, INTERFACE_HIDDEN, INTERFACE_SHOWN,
};
/// 显示支辅助体（fade≤0 支）。
pub const SHOW_SUPPORT_VA: u32 = 0x6f35_4fc0;
/// 显示支前置体（`FUN_6f34e0c0`/`FUN_6f392740`）。
pub const SHOW_PRE_A_VA: u32 = 0x6f34_e0c0;
pub const SHOW_PRE_B_VA: u32 = 0x6f39_2740;
/// 隐藏支清 UI 带体（`FUN_6f378420`——`FUN_6f34ebd0` flag=0 支尾调）。
pub const UI_CLEAR_VA: u32 = 0x6f37_8420;
/// 补间臂体（raw MISSING＝站名沿留·EV3 U-H3）。
pub const TWEEN_HIDE_ARM_VA: u32 = 0x6f32_2670;
pub const TWEEN_SHOW_ARM_VA: u32 = 0x6f32_2330;
pub const TWEEN_CANCEL_A_VA: u32 = 0x6f32_e050;
pub const TWEEN_CANCEL_B_VA: u32 = 0x6f32_e080;

/// `ShowInterface` 体级帧面 op（journal 化·偏移承载不映射帧名）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShowInterfaceOp {
    /// 入口 `[+0x180]∈{1,2}` → 补间取消（`FUN_6f32e050×3/6f32e080`·体沿留）。
    TweenCancelPreGate,
    /// 聊天条门（`[+0x3fc]+0x1dc` 非零 → `FUN_6f392060(0)`；门值运行期域）。
    ChatBarClearGate,
    /// 控制权面 `FUN_6f34ebd0(flag,1,1)`（写 `+0x1ac`/世界 `+0x1c0`；flag=1
    /// 另写世界 `+0x1c4`、flag=0 清 `+0x1b4`＋`FUN_6f378420()`）。
    UserControlFace { flag: bool },
    /// CMinimap 面（`[+0x3c0]` 写 `+0x624`/`+0x61c`）。
    MinimapFace { write_624: i32, write_61c: i32 },
    /// 帧槽虚调（`vt+0xd0` 隐／`vt+0xd4` 清显——E-0177 极性）。
    FrameVt { slot_off: u32, vt_off: u32 },
    /// 帧槽子对象字节＋虚调（`+0x90=0/1` ＋ `vt+0x64` 隐／`vt+0x68` 显）；
    /// 在档槽域＝三帧 CSimpleMessageFrame（[`FRAME_SLOT_3EC/3F0/3E4`]）＋
    /// SimpleConsole（[`FRAME_SLOT_428`]）——`+0x90`/`vt+0x68-64` 对偶的
    /// **语义名未证＝沿留**（R560 未决②·极性同 E-0177 形态）。
    FrameByte90Vt {
        slot_off: u32,
        value: u32,
        vt_off: u32,
    },
    /// 显示支「三帧 +0x90=1/vt+0x68」计数承载——增补三十七 E4 落位后本
    /// 变体不再发射（三帧组＝direct 形 `[+0x3ec]/[+0x3f0]/[+0x3e4]`，见
    /// [`ShowInterfaceOp::FrameByte90Vt`]）；枚举值保留供历史序列化。
    FrameShowTrio { count: u32 },
    /// alpha 面（隐藏 0／显示 0xff；根 alpha push 站 `0x6f3565c8`/`0x6f356868`）
    AlphaSet { value: u8 },
    /// 支体站（`FUN_6f354fc0`/`FUN_6f34e0c0`/`FUN_6f392740`/`FUN_6f378420`；
    /// 帧级 alpha 写面 `FUN_6f09ca50` 增补三十七后以 [`FrameAlphaCall`] 站
    /// 粒度承载）。
    SupportBody { va: u32 },
    /// `[+0x180]` 终值（1/2/3/4）。
    StateWrite { state: i32 },
    /// 补间臂（fade>0 支；`va`=臂体·`pair_load_va`/`pair_call_va`＝臂支
    /// `[+0x428]` 隔站形 `+0x90=1`/`vt+0x68` 载站/调站对（增补三十七 E4））。
    TweenArm {
        va: u32,
        pair_load_va: u32,
        pair_call_va: u32,
    },
    /// 帧级 alpha 写面站（`FUN_6f09ca50`·增补三十七 E4 六站：arg1=alpha
    /// arg2=force；站址锚＝显示支 `0x6f3565fe/61e/63b`·隐藏支
    /// `0x6f356898/8b5/8d5`）。
    FrameAlphaCall {
        slot_off: u32,
        alpha: u8,
        force: bool,
    },
    /// 显示支辅助体重挂站（`[+0x3ac]`/`[+0x3a8]` 非空门→call 辅助体；
    /// 增补三十七 E4·站址锚 `0x6f3566bd`/`0x6f3566d3`）。
    FrameGuardCall { slot_off: u32, va: u32 },
}

/// `ShowInterface(flag, fade)` 四支 journal（EV3 逐站＋R561 增补三十七
/// 站址序精化；入口态取 `ui` 现值——前置补间取消门 `[+0x180]∈{1,2}`）。
///
/// 站址序锚（增补三十七 E4/R557 四态写站）：显示支 fade≤0 段
/// `0x5c8(根alpha push)→0x5cd(态写)→0x5ee(+0x428)→0x5fe/61e/63b(帧级α
/// 三站)→0x658/662(minimap)→0x683/698/6ad(三帧)→0x6bd/6d3(辅助重挂)`；
/// 隐藏支 fade≤0 段 `0x706/710(minimap)→0x73a/74f/764(三帧)→0x773/785
/// (辅助直隐)→0x868(根alpha push)→0x86a(态写)→0x88b(+0x428)→0x898/8b5/8d5
/// (帧级α三站)`。根 alpha push 与态写交错（态写落 push 与 call 站之间）
/// ＝journal 聚合站序不定，序维持 EV3 转录域。
pub fn show_interface_ops(
    ui: &crate::world_runtime::misc_ui_flow::CinematicUiState,
    flag: bool,
    fade: f32,
) -> Vec<ShowInterfaceOp> {
    let mut ops = Vec::new();
    if ui.interface_state == INTERFACE_FADEOUT || ui.interface_state == INTERFACE_FADEIN {
        ops.push(ShowInterfaceOp::TweenCancelPreGate);
    }
    if flag {
        // 显示支：前置体＋控制权面(1,1,1)。
        ops.push(ShowInterfaceOp::SupportBody { va: SHOW_PRE_A_VA });
        ops.push(ShowInterfaceOp::UserControlFace { flag: true });
        ops.push(ShowInterfaceOp::SupportBody { va: SHOW_PRE_B_VA });
        if fade > 0.0 {
            // fadein：补间后返回（小地图恢复完成站待核＝沿留）。
            ops.push(ShowInterfaceOp::StateWrite {
                state: INTERFACE_FADEIN,
            });
            ops.push(ShowInterfaceOp::TweenArm {
                va: TWEEN_SHOW_ARM_VA,
                pair_load_va: TWEEN_PAIR_LOAD_FADEIN_VA,
                pair_call_va: TWEEN_PAIR_CALL_FADEIN_VA,
            });
        } else {
            // shown：alpha 0xff＋[+0x428] 三帧显组＋帧级 alpha 三站＋
            // minimap＋三帧 direct 形＋辅助体重挂（站址序）。
            ops.push(ShowInterfaceOp::StateWrite {
                state: INTERFACE_SHOWN,
            });
            ops.push(ShowInterfaceOp::AlphaSet { value: 0xff });
            ops.push(ShowInterfaceOp::FrameByte90Vt {
                slot_off: FRAME_SLOT_428,
                value: 1,
                vt_off: 0x68,
            });
            ops.push(ShowInterfaceOp::FrameAlphaCall {
                slot_off: FRAME_SLOT_41C,
                alpha: 0xff,
                force: false,
            });
            ops.push(ShowInterfaceOp::FrameAlphaCall {
                slot_off: FRAME_SLOT_424,
                alpha: 0xff,
                force: false,
            });
            ops.push(ShowInterfaceOp::FrameAlphaCall {
                slot_off: FRAME_SLOT_400,
                alpha: 0,
                force: false,
            });
            ops.push(ShowInterfaceOp::MinimapFace {
                write_624: 1,
                write_61c: 1,
            });
            ops.push(ShowInterfaceOp::SupportBody {
                va: SHOW_SUPPORT_VA,
            });
            for &slot in &[FRAME_SLOT_3EC, FRAME_SLOT_3F0, FRAME_SLOT_3E4] {
                ops.push(ShowInterfaceOp::FrameByte90Vt {
                    slot_off: slot,
                    value: 1,
                    vt_off: 0x68,
                });
            }
            ops.push(ShowInterfaceOp::FrameGuardCall {
                slot_off: FRAME_SLOT_3AC,
                va: SHOW_MULTIBOARD_VA,
            });
            ops.push(ShowInterfaceOp::FrameGuardCall {
                slot_off: FRAME_SLOT_3A8,
                va: SHOW_LEADERBOARD_VA,
            });
        }
    } else {
        // 隐藏支：聊天条门＋控制权面(0,1,1)＋小地图隐藏＋帧槽隐藏。
        ops.push(ShowInterfaceOp::ChatBarClearGate);
        ops.push(ShowInterfaceOp::UserControlFace { flag: false });
        ops.push(ShowInterfaceOp::MinimapFace {
            write_624: 0,
            write_61c: 1,
        });
        ops.push(ShowInterfaceOp::FrameVt {
            slot_off: FRAME_SLOT_3F4,
            vt_off: 0xd0,
        });
        for &slot in &[FRAME_SLOT_3EC, FRAME_SLOT_3F0, FRAME_SLOT_3E4] {
            ops.push(ShowInterfaceOp::FrameByte90Vt {
                slot_off: slot,
                value: 0,
                vt_off: 0x64,
            });
        }
        ops.push(ShowInterfaceOp::FrameVt {
            slot_off: FRAME_SLOT_3AC,
            vt_off: 0xd0,
        });
        ops.push(ShowInterfaceOp::FrameVt {
            slot_off: FRAME_SLOT_3A8,
            vt_off: 0xd0,
        });
        if fade > 0.0 {
            ops.push(ShowInterfaceOp::StateWrite {
                state: INTERFACE_FADEOUT,
            });
            ops.push(ShowInterfaceOp::TweenArm {
                va: TWEEN_HIDE_ARM_VA,
                pair_load_va: TWEEN_PAIR_LOAD_FADEOUT_VA,
                pair_call_va: TWEEN_PAIR_CALL_FADEOUT_VA,
            });
        } else {
            ops.push(ShowInterfaceOp::StateWrite {
                state: INTERFACE_HIDDEN,
            });
            ops.push(ShowInterfaceOp::AlphaSet { value: 0 });
            ops.push(ShowInterfaceOp::FrameByte90Vt {
                slot_off: FRAME_SLOT_428,
                value: 0,
                vt_off: 0x64,
            });
            ops.push(ShowInterfaceOp::FrameAlphaCall {
                slot_off: FRAME_SLOT_41C,
                alpha: 0,
                force: false,
            });
            ops.push(ShowInterfaceOp::FrameAlphaCall {
                slot_off: FRAME_SLOT_424,
                alpha: 0,
                force: false,
            });
            ops.push(ShowInterfaceOp::FrameAlphaCall {
                slot_off: FRAME_SLOT_400,
                alpha: 0xff,
                force: false,
            });
            ops.push(ShowInterfaceOp::FrameVt {
                slot_off: FRAME_SLOT_400,
                vt_off: 0xd4,
            });
        }
    }
    ops
}

/// 首帧发射门决策。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FirstFrameGate {
    /// 态未设（0）——引擎启动默认显隐未证（EV3 未决）＝门不生效，产品维持
    /// 既有 ctor 隐藏形。
    Unset,
    /// 补间中态（1=fadeout／2=fadein）——完成站待核＝维持当前显隐。
    Unchanged,
    /// 抑制门——HUD 显示态（4·`INTERFACE_SHOWN`）＝CinematicPanel 隐
    /// （引擎显示支 `[+0x400] vt+0xd0`＋alpha 0·E-0177 极性）。
    Suppress,
    /// 发射门——HUD 隐藏态（3·`INTERFACE_HIDDEN`）＝CinematicPanel 显
    /// （引擎隐藏支 `[+0x400] vt+0xd4`＋alpha 0xff）。
    Emit,
}

/// 四态→首帧发射门（EV3 体级语义＋极性裁定 2026-12-19 R556＝E-0246 批 u
/// SEQ_6f356480 逐站机器读数：态 3 隐藏支 `[+0x400] vt+0xd4` 显／态 4 显示
/// 支 `vt+0xd0` 隐——初版映射与引擎方向相反，按 e0246 消费注记·批 v 勘正
/// 候选③裁定翻转。`interface_state`＝[`INTERFACE_STATE_OFF`] 槽值域
/// {0,1,2,3,4}）。返（决策，判据注记）。
///
/// R561 注记精化（增补三十七 E3 完成链闭合）：态 1/2 补间中态的首帧门仍
/// 维持现显隐——完成站桩（[`event30_stub`]）是补间完成时点的语义（态迁移
/// 2→4/其余→3＋panel_gate），不改变补间进行中的首帧决策。
pub fn gate_first_frame(interface_state: i32) -> (FirstFrameGate, &'static str) {
    match interface_state {
        0 => (
            FirstFrameGate::Unset,
            "state unset: engine default unproven",
        ),
        INTERFACE_FADEOUT | INTERFACE_FADEIN => (
            FirstFrameGate::Unchanged,
            "tween in flight: completion chain proven R558 (event30 stub on finish)",
        ),
        INTERFACE_HIDDEN => (
            FirstFrameGate::Emit,
            "hidden gate (fade<=0, flag=0): panel shown (vt+0xd4)",
        ),
        INTERFACE_SHOWN => (
            FirstFrameGate::Suppress,
            "shown gate (fade<=0, flag!=0): panel hidden (vt+0xd0)",
        ),
        _ => (FirstFrameGate::Unset, "state out of domain"),
    }
}

// ─────────────────────────
// 帧级 alpha 写面原语＋CFadeTimer 补间链产品模型（R561·E-0328 增补三十七
// E1/E2/E3 面——记录/决策承载，零运行期行为声明）
// ─────────────────────────

/// `FUN_6f09ca50` Unchanged 门（增补三十七 E1：`arg2==0`〔force 无〕∧
/// 当前 `[+0xac]`==arg1 → no-op 早退；`0x6f09ca5e/62/68` 站序）。返 true=
/// no-op（不施写）。
pub fn frame_alpha_unchanged(current_alpha: u8, alpha: u8, force: bool) -> bool {
    !force && current_alpha == alpha
}

/// CFadeTimer tick 入参门（R560 定谳①）：到期 thunk 传
/// `&CKeyEvent{+8=tag,+0x10=delay}`（E-0170 事实①同链）→
/// `[arg1+8]==0` 即 tag==0→proceed＝ShowInterface 补间族注册 arg2=0
/// 正常执行（alpha 求值→超时判别→完成站）；tag≠0 事件臂注册者 tick
/// 早退 ret 0。
pub fn tick_proceeds(tag: u32) -> bool {
    tag == 0
}

/// CFadeTimer `state` 域（`[esi+0x34]`）：0=上行（alpha 终值 0xff）／
/// 1=下行（终值 0）／2=忙态锁（补间体忙门与收尾体早退门同判 `==2`·
/// R471 busy2 判域·语义名未证＝域窗沿留）。
pub const TW_STATE_UP: u32 = 0;
pub const TW_STATE_DOWN: u32 = 1;
pub const TW_STATE_BUSY2: u32 = 2;

/// 补间请求门判定（增补三十七 E2 门三件）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TweenRequestGate {
    /// 帧柄空（`test edi,edi` 门）。
    FrameEmpty,
    /// 时长 ==0.0f（ucomiss `[0x6f950d84]`+lahf/test ah,0x44/jnp 等值门；
    /// 0.0f=00000000 机读）。
    ZeroDuration,
    /// 忙态（`[+0x34]==2` → 跳收尾体；收尾早退门同判＝后续体级流未转录
    /// ＝沿留）。
    BusyFinish,
    /// 三门全过＝写六字段＋`FUN_6f7c0480` 注册。
    Accepted,
}

/// CFadeTimer 补间记录（六字段面·增补三十七 E2：`+0x28` 注册时 now／
/// `+0x2c` 时长／`+0x34` 方向态／`+0x38` 帧柄／`+0x3c` 回调对象／`+0x40`
/// tag）。帧柄以偏移承载（**帧柄具体槽值未证＝不推断**）；tag 语义见
/// [`TW_TAG_OFF`]/[`tick_proceeds`]（R560：tag==0→tick proceed）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FadeTweenRecord {
    /// `[+0x28]`（补间体注册时 `FUN_6f154da0` now 写入）。
    pub start_ms: f32,
    /// `[+0x2c]` 时长。
    pub duration_ms: f32,
    /// `[+0x34]` 方向态（值域 [`TW_STATE_UP`]/[`TW_STATE_DOWN`]/
    /// [`TW_STATE_BUSY2`]）。
    pub state: u32,
    /// `[+0x38]` 帧柄（偏移承载不映射帧名）。
    pub frame_slot_off: u32,
    /// `[+0x3c]` 回调对象 va（0=空；ShowInterface 补间支=CGameUI 本体）。
    pub callback_va: u32,
    /// `[+0x40]` tag（ShowInterface 补间支=id 0x1e）。
    pub tag: u32,
}

impl FadeTweenRecord {
    /// 补间请求门三件（增补三十七 E2；返回首个未过门——引擎为逐门链）。
    pub fn request_gate(frame_slot_off: u32, duration_ms: f32, state: u32) -> TweenRequestGate {
        if frame_slot_off == 0 {
            return TweenRequestGate::FrameEmpty;
        }
        if duration_ms == 0.0 {
            return TweenRequestGate::ZeroDuration;
        }
        if state == TW_STATE_BUSY2 {
            return TweenRequestGate::BusyFinish;
        }
        TweenRequestGate::Accepted
    }

    /// alpha 求值（增补三十七 E3·`FUN_6f322430` 163B/48）：
    /// `p=clamp((now−start)/duration,0,1.0)`（钳站 `0x6f32247a/484`）→
    /// state0=上行 `255.0×p`／state1=下行 `255.0×(1−p)`（`0x6f956ab0`=
    /// 255.0）。f32 公式面承载——f32→字节转换指令未转录＝消费端显式
    /// （端点 0/255 不受舍入方向影响）。
    pub fn eval_alpha(&self, now_ms: f32) -> f32 {
        let p = ((now_ms - self.start_ms) / self.duration_ms).clamp(0.0, 1.0);
        match self.state {
            TW_STATE_UP => 255.0 * p,
            _ => 255.0 * (1.0 - p),
        }
    }

    /// 超时判别（增补三十七 E3·站 `0x6f331fa2`；比较方向沿探针摘要 E3
    /// 「now>start+duration」形）。
    pub fn expired(&self, now_ms: f32) -> bool {
        now_ms > self.start_ms + self.duration_ms
    }

    /// 收尾终值施写（增补三十七 E3·`FUN_6f33e070` state 门）：state0→
    /// `(0xff,false)`／state1→`(0,false)`；state==2 早退→None。
    /// 返（alpha, force）。
    pub fn finish_alpha(&self) -> Option<(u8, bool)> {
        match self.state {
            TW_STATE_UP => Some((0xff, false)),
            TW_STATE_DOWN => Some((0, false)),
            _ => None,
        }
    }

    /// 完成事件分派门（增补三十七 E3：收尾 arg≠0 门＋回调 `[+0x3c]` 非空
    /// 门→tag→全局事件块 `[`[`EVENT_BLOCK_ID_VA`]`]`→回调尾跳 vt+0xc）。
    /// 返 Some(tag)=完成事件已派发。
    pub fn finish_event(&self, finish_requested: bool) -> Option<u32> {
        if finish_requested && self.callback_va != 0 {
            Some(self.tag)
        } else {
            None
        }
    }
}

/// id0x1e 桩结果（增补三十七 E3 闭链·R557 STUB_SEQ）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Event30StubOutcome {
    /// 写回后的 `[CGameUI+0x180]` 态（写回在先：态 2→4〔shown〕／其余→3
    /// 〔hidden〕）。
    pub state_written: i32,
    /// panel_gate（帧 alpha≠0xff）门过→施隐 `vt+0xd0`（与显示支同帧同槽
    /// 同向）。
    pub panel_hidden_applied: bool,
}

/// id0x1e 完成桩产品面（桩 [`EVENT30_STUB_VA`]·vt[3] 分派体
/// [`CGAMEUI_VT3_DISPATCH_VA`]→id0x1e 臂）：态写回（2→4/其余→3·写回在先）
/// →panel_gate `[+0xac]≠0xff` →施隐。`ui.interface_state` 与 `frame_alpha`
/// 为显式输入。
pub fn event30_stub(
    ui: &mut crate::world_runtime::misc_ui_flow::CinematicUiState,
    frame_alpha: u8,
) -> Event30StubOutcome {
    let state_written = if ui.interface_state == INTERFACE_FADEIN {
        INTERFACE_SHOWN
    } else {
        INTERFACE_HIDDEN
    };
    ui.interface_state = state_written;
    let panel_hidden_applied = frame_alpha != 0xff;
    Event30StubOutcome {
        state_written,
        panel_hidden_applied,
    }
}

// ─────────────────────────
// CGameUI ctor 建帧槽序记录面（R562·E-0328 增补三十八③消费——三帧族
// 消费接线的装配序对拍锚；纯记录面，零运行期行为声明）
// ─────────────────────────

/// CGameUI ctor 建帧槽的帧类（R560 定谳③·名字串/RTTI 断言锚引擎侧证据，
/// 非观感推断）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CgameuiSlotFrameClass {
    /// `[+0x428]`＝'SimpleConsole'（名串 [`SIMPLE_CONSOLE_NAME_VA`] 锚）。
    SimpleConsole,
    /// `[+0x3ec]/[+0x3f0]/[+0x3e4]`＝CSimpleMessageFrame 三实例（同族
    /// ctor [`SIMPLE_MESSAGE_FRAME_CTOR_VA`]·CGameUI.cpp@0x194 断言锚三连）。
    SimpleMessageFrame,
    /// `[+0x41c]/[+0x424]`＝CFrame 两实例（壳 [`CFRAME_SHELL_VA`]/体
    /// [`CFRAME_BODY_VA`]·vt 同 frame_slot14::CFRAME_BASE_VT）。
    CFrame,
    /// `[+0x374]`＝CSimpleFadeTimer（ctor [`SIMPLE_FADE_TIMER_CTOR_VA`]·
    /// CGameUI.cpp@0x818 断言锚）。
    SimpleFadeTimer,
}

/// CGameUI ctor 建帧存槽站记录（R560 定谳③七站全钉）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CgameuiFrameSlotCtor {
    /// ctor 体内存槽写站址。
    pub station_va: u32,
    /// 帧槽偏移。
    pub slot_off: u32,
    /// 建帧类。
    pub class: CgameuiSlotFrameClass,
}

/// CGameUI ctor 建帧槽序（R560 定谳③七站·**站址序**＝ctor 体内装配序；
/// 顺带在案未承载＝邻槽 `[+0x420]` 写站 0x6f34a932 与浮点初值三枚
/// 0.2f@0x6f34ae3d/0.375f@0x6f34afb2/0.5f@0x6f34b1bd＝装配域窗沿留）。
pub fn cgameui_ctor_frame_slots() -> Vec<CgameuiFrameSlotCtor> {
    use CgameuiSlotFrameClass::*;
    vec![
        CgameuiFrameSlotCtor {
            station_va: CGAMEUI_SLOT_STORE_424,
            slot_off: FRAME_SLOT_424,
            class: CFrame,
        },
        CgameuiFrameSlotCtor {
            station_va: CGAMEUI_SLOT_STORE_428,
            slot_off: FRAME_SLOT_428,
            class: SimpleConsole,
        },
        CgameuiFrameSlotCtor {
            station_va: CGAMEUI_SLOT_STORE_41C,
            slot_off: FRAME_SLOT_41C,
            class: CFrame,
        },
        CgameuiFrameSlotCtor {
            station_va: CGAMEUI_SLOT_STORE_374,
            slot_off: TWEEN_CHANNEL_374_OFF,
            class: SimpleFadeTimer,
        },
        CgameuiFrameSlotCtor {
            station_va: CGAMEUI_SLOT_STORE_3E4,
            slot_off: FRAME_SLOT_3E4,
            class: SimpleMessageFrame,
        },
        CgameuiFrameSlotCtor {
            station_va: CGAMEUI_SLOT_STORE_3F0,
            slot_off: FRAME_SLOT_3F0,
            class: SimpleMessageFrame,
        },
        CgameuiFrameSlotCtor {
            station_va: CGAMEUI_SLOT_STORE_3EC,
            slot_off: FRAME_SLOT_3EC,
            class: SimpleMessageFrame,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world_runtime::misc_ui_flow::CinematicUiState;

    #[test]
    fn hide_ops_shape() {
        let mut ui = CinematicUiState::default();
        ui.show_interface(false, 0.0); // 先置 hidden 态（3∉{1,2}＝门不触发）。
        let ops = show_interface_ops(&ui, false, 0.0);
        assert_eq!(
            ops[0],
            ShowInterfaceOp::ChatBarClearGate,
            "入口态 3 不命中前置门"
        );
        // 入口态∈{1,2} 才命中前置补间取消。
        let mut mid = CinematicUiState::default();
        mid.interface_state = INTERFACE_FADEOUT;
        let ops_mid = show_interface_ops(&mid, false, 0.0);
        assert_eq!(ops_mid[0], ShowInterfaceOp::TweenCancelPreGate);
        assert!(ops.contains(&ShowInterfaceOp::ChatBarClearGate));
        assert!(ops.contains(&ShowInterfaceOp::UserControlFace { flag: false }));
        assert!(ops.contains(&ShowInterfaceOp::MinimapFace {
            write_624: 0,
            write_61c: 1
        }));
        assert!(ops.contains(&ShowInterfaceOp::FrameVt {
            slot_off: FRAME_SLOT_3F4,
            vt_off: 0xd0
        }));
        assert_eq!(
            ops.iter()
                .filter(|o| matches!(
                    o,
                    ShowInterfaceOp::FrameByte90Vt {
                        value: 0,
                        vt_off: 0x64,
                        ..
                    }
                ))
                .count(),
            3 + 1,
            "三帧＋[+0x428]"
        );
        assert!(ops.contains(&ShowInterfaceOp::StateWrite {
            state: INTERFACE_HIDDEN
        }));
        assert!(ops.contains(&ShowInterfaceOp::AlphaSet { value: 0 }));
        let ops2 = show_interface_ops(&CinematicUiState::default(), false, 0.5);
        assert!(ops2.contains(&ShowInterfaceOp::StateWrite {
            state: INTERFACE_FADEOUT
        }));
        assert!(ops2.contains(&ShowInterfaceOp::TweenArm {
            va: TWEEN_HIDE_ARM_VA,
            pair_load_va: TWEEN_PAIR_LOAD_FADEOUT_VA,
            pair_call_va: TWEEN_PAIR_CALL_FADEOUT_VA
        }));
        // R561 精化：帧级 alpha 六站替换初版单站 SupportBody。
        let ops_fade0 = show_interface_ops(&CinematicUiState::default(), false, 0.0);
        assert_eq!(
            ops_fade0
                .iter()
                .filter(|o| matches!(o, ShowInterfaceOp::FrameAlphaCall { .. }))
                .count(),
            3,
            "隐藏支帧级 alpha 三站"
        );
        assert!(ops_fade0.contains(&ShowInterfaceOp::FrameAlphaCall {
            slot_off: FRAME_SLOT_400,
            alpha: 0xff,
            force: false
        }));
        assert!(!ops_fade0.contains(&ShowInterfaceOp::SupportBody {
            va: FRAME_ALPHA_APPLY_VA
        }));
    }

    #[test]
    fn show_ops_shape() {
        let ops = show_interface_ops(&CinematicUiState::default(), true, 0.0);
        assert!(ops.contains(&ShowInterfaceOp::UserControlFace { flag: true }));
        assert!(ops.contains(&ShowInterfaceOp::StateWrite {
            state: INTERFACE_SHOWN
        }));
        assert!(ops.contains(&ShowInterfaceOp::AlphaSet { value: 0xff }));
        assert!(ops.contains(&ShowInterfaceOp::MinimapFace {
            write_624: 1,
            write_61c: 1
        }));
        // R561 精化：三帧计数承载→direct 形三站（增补三十七 E4）。
        assert_eq!(
            ops.iter()
                .filter(|o| matches!(
                    o,
                    ShowInterfaceOp::FrameByte90Vt {
                        value: 1,
                        vt_off: 0x68,
                        ..
                    }
                ))
                .count(),
            4,
            "显示支 [0x428]＋三帧 direct 形 vt+0x68 四站"
        );
        assert!(ops.contains(&ShowInterfaceOp::FrameGuardCall {
            slot_off: FRAME_SLOT_3AC,
            va: SHOW_MULTIBOARD_VA
        }));
        assert!(ops.contains(&ShowInterfaceOp::FrameGuardCall {
            slot_off: FRAME_SLOT_3A8,
            va: SHOW_LEADERBOARD_VA
        }));
        let ops2 = show_interface_ops(&CinematicUiState::default(), true, 0.5);
        assert!(ops2.contains(&ShowInterfaceOp::StateWrite {
            state: INTERFACE_FADEIN
        }));
        assert!(ops2.contains(&ShowInterfaceOp::TweenArm {
            va: TWEEN_SHOW_ARM_VA,
            pair_load_va: TWEEN_PAIR_LOAD_FADEIN_VA,
            pair_call_va: TWEEN_PAIR_CALL_FADEIN_VA
        }));
        // 入口补间取消门：现态 fadeout 时再调 → 前置取消。
        let mut mid = CinematicUiState::default();
        mid.interface_state = INTERFACE_FADEOUT;
        assert_eq!(
            show_interface_ops(&mid, false, 0.0)[0],
            ShowInterfaceOp::TweenCancelPreGate
        );
    }

    #[test]
    fn gate_shape() {
        assert_eq!(
            gate_first_frame(0),
            (
                FirstFrameGate::Unset,
                "state unset: engine default unproven"
            )
        );
        assert_eq!(gate_first_frame(1).0, FirstFrameGate::Unchanged);
        assert_eq!(gate_first_frame(2).0, FirstFrameGate::Unchanged);
        assert_eq!(gate_first_frame(3).0, FirstFrameGate::Emit);
        assert_eq!(gate_first_frame(4).0, FirstFrameGate::Suppress);
    }
}
