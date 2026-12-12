//! SM 控制台命令族承载面（E-0279 增补⑱ 落码＋增补⑲ 消费注记级对齐＝写码窗
//! AUDIO-W6＋消费窗 AUDIO-W7，2026-12-12）。
//!
//! ①定位：Sound Manager 控制台命令族 11 名的注册/注销/分发承载。重建体
//! `FUN_6f339df0` 经注册原语 `FUN_6f179ce0` 恰 11 站（`0x6f33a05a..0x6f33a18a`）
//! 注入命令名，拆除体 `FUN_6f33d380` 经注销原语 `FUN_6f179e60` 同 11 站
//! （`0x6f33d3b6..0x6f33d41a`）同序注销；注册键＝Storm!#580(名串,0,0,0) 64 位哈希
//! 高^低（非时间戳；`0x6f819136`＝STORM.DLL::Ordinal_580 6B 导入 thunk）＝增补⑲①
//! 定谳，分发查表键同源同形。分发面＝`Cheat(str)` 命令表命中（E-0328：
//! `0x6f1db0e0`→`0x6f179230`）；增补⑲③ 分发主入口 `FUN_6f179230` 381B 体级＝空∧
//! `'='` 复用缓存 `0x6fbe3b88`→Ordinal_504 分词（0x20 容量；五分隔符集＝E-0283④）
//! →Storm!#580(token,0,0,0) 哈希→`FUN_6f1793b0` 主表 `0x6fbe3c8c` 查询→miss
//! `"Invalid command %s."` 返 0／hit→`FUN_6f78a8c0` 参数解析→`FUN_6f1772e0` 分发
//! 尾段 **CALL [节点+0x40]＝回调**（`FUN_6f178cb0` memcpy 栈上装填）→Ordinal_403
//! 产物释放→Ordinal_501 `'='` 缓存回写 0x100 cap→返 1。产品以 [`TickExecCore`]
//! 已知名集合注入承载（[`register_console_commands`]/
//! [`unregister_console_commands`]→`register_cheat_command`/`unregister_cheat_command`）。
//!
//! ②证据锚：E-0279 增补⑱①–④（`docs/evidence/e0279.md`）＋确定性摘要
//! `evidence/summaries/e0279f-audio-ev6.txt`（自检 52/52；--write 双跑同 sha256
//! `d137cf7bf97f1cc370ee0e332fc0b4c50b191aeff7c60c9f5029b66119253971`）＋机械源
//! `evidence/parsers/probe_e0279f_audio_ev6.py`（REG_SITES/TEAR_SITES/X_DWORDS/
//! BODIES 四钉表）＋查库对合 raw `e0337eva`（FUN_6f339df0/FUN_6f33d380 全体伪码，
//! `ev_4314ef5c…`/`ev_45dc601d…`）＋分发域 E-0328 在档（`docs/evidence/e0328.md`）
//! ＋增补⑲①–⑤（AUDIO-EV7：探针 `evidence/parsers/probe_e0279g_audio_ev7.py` 自检
//! 351/351＋摘要 `evidence/summaries/e0279g-audio-ev7.txt`（--write 双跑同 sha256
//! `1d9caca0ebe5bd844440af15f77c70de4b4371809e055acd3ca032d47cbaa550`）；raw/job
//! `audio-ev7a..ev7e` 五+五件）。
//!
//! ③机械转录：[`SM_CONSOLE_COMMANDS`] 逐行＝摘要配对表 11 行（站址/名串址/名/旗/
//! X 槽/回调）＋TEAR_SITES 11 站按序对齐；真调用形＝`mov ecx,<名串>`＋`mov edx,<旗>`
//! ＋push 序 `(X,0,回调,0,0)`（X 按址传 dword 常量槽；字面 0 仅 SMReload/
//! SMUnloadCustomSLK 两行）。勘正⑯① 四记法无站对应件不造：`ChannelVolumes`/
//! `SMReloadCustomSLK`/`SMAmbience`/『ChannelVolume(0x6f3208a0)』（`0x6f3208a0`
//! ＝SMDisable 处理函数，原判维持）；`FUN_6f179ce0` callers 恰 6 宿主＝本族 11 站＋
//! 邻接 5 站（增补⑲①：{0x6f35d2d0/0x6f707f00/0x6f736280/0x6f743aa0/0x6f743ae0}——
//! 旧读 `FUN_6f736200` 与「6f743aa0×2 同宿主」按 EV7 REA 直查勘正候选
//! 0x6f736200/280＝登记开放〔增补⑲⑤⑦〕双读并录，界外非本族）。
//!
//! ④定谳消费与未决边界（增补⑲②④① 定谳面＝AUDIO-W7 注记级消费；增补⑱②「未定
//! 谳＝沿留」三件升级）：X dword 常量槽＝增补⑲② 四通道定谳——**X＝注册时按址快照
//! 的 dword 值源**→写表体 `FUN_6f179d50` 节点 +0x24 快拷贝（旗×4B）→分发参数解析
//! `FUN_6f78a8c0([节点+0x20 旗], +0x24/28/2c, 出参×3)` 消费面；快照值 8/3/4 业务
//! 语义沿留（`FUN_6f78a8c0` 未 dump）；`0x6f989c30/34` 零引用＝非 X 槽消费面（数据
//! 带残留，六件全谱承载维持）。处理体 callee 语义面八体已收口（增补⑲④：六体本窗
//! dump＋ps＝E-0129 事实⑤／SM3DVolumeScale＝增补⑬ 在档零重证；SMVerbose callee
//! ＝**1B 纯 RET 空体**＝零操作，VERBOSE 报告实际经处理体虚槽 call [ecx+0xc]）——
//! 回调不执行维持：宿主耦合＝Cheat 分发域 E-0328/U-M4 动态注册支未建模＝登记不造。
//! 注册/注销原语自身语义已定谳（增补⑲①）：重复注册＝同键（确定性哈希）GetOrAdd
//! 命中旧节点全域覆写（+0x24 旧拷贝块释放面静态不可证＝沿留）；未注册注销＝全链
//! 遍历零命中零操作静默返（幂等）；注销匹配键＝[节点+0x40]==回调指针（非名串）；
//! 同回调不同名＝多节点共存（+0x38 名串/+0x24 X 快照/+0x3c 标签/+0x40 回调＝节点
//! 层可区分＝AUDIO-W6「名集合承载不可区分面」升级材料）——产品名集合承载对同回调
//! 双名仍不可区分＝差异面如实保留；`0x6fbe3c8c` 静态表其余条目仍未逐条转录（不猜）；
//! 控制台运行期输入输出行为归 TR-HARNESS。

use crate::script_runtime::tick_exec::TickExecCore;

/// 一行 SM 控制台命令（E-0279 增补⑱② 配对表逐行；字段名按机械源
/// `REG_SITES`＝(站址, ecx 名串址, edx 旗, 栈参1 X, 回调)）。
pub struct SmConsoleCommand {
    /// 注册站（重建体 `FUN_6f339df0` 内 `call FUN_6f179ce0` 行址）。
    pub station: u32,
    /// 名串 VA（.rdata 常量带 `0x6f989c3c..0x6f989cb8`；邻接 `0x6f989cc8=
    /// 'MusicToggle'` 界外＝他注册族）。
    pub name_va: u32,
    /// 命令名（名串字节机械转写，互异 11 值）。
    pub name: &'static str,
    /// 旗（`edx` 实参，值域 {0,1,2}；语义沿留）。
    pub flag: u32,
    /// 栈参1 X：`Some(槽址)`＝按址传 dword 常量槽（槽值见 [`X_CONSTANT_SLOTS`]）；
    /// `None`＝`push 0` 字面零（仅 SMReload/SMUnloadCustomSLK 两行）。增补⑲② 定谳＝
    /// 注册时按址快照 dword 值源→节点 +0x24→分发参数解析消费面；快照值业务语义
    /// 沿留（`FUN_6f78a8c0` 未 dump）。
    pub x_slot: Option<u32>,
    /// 处理体 VA（回调；体级逐指令钉＝探针 BODIES 表，本模块只承载调用面注记
    /// [`Self::call_face`]，不执行）。
    pub callback: u32,
    /// 注销站（拆除体 `FUN_6f33d380` 内 `call FUN_6f179e60` 行址；注销序＝注册序）。
    pub teardown_station: u32,
    /// 处理体调用面注记（增补⑱③ 逐体行机械转写＋增补⑲④ 收口对齐——SMVerbose
    /// 行正名＝callee 1B 纯 RET 空体、报告经处理体虚槽完成）。
    pub call_face: &'static str,
}

/// X dword 常量槽六件（增补⑱② 全谱；增补⑲② 四通道定谳＝注册时按址快照 dword
/// 值源→节点 +0x24→分发参数解析消费面；快照值 8/3/4 业务语义沿留＝`FUN_6f78a8c0`
/// 未 dump；`0x6f989c30/34` 零引用＝非 X 槽消费面〔数据带残留，全谱承载维持〕；
/// 另 `0x6f989c20=0` 在档＝增补⑲②通道四普查带值）。
pub const X_CONSTANT_SLOTS: [(u32, u32); 6] = [
    (0x6f989c24, 8),
    (0x6f989c28, 3),
    (0x6f989c2c, 3),
    (0x6f989c30, 4),
    (0x6f989c34, 3),
    (0x6f989c38, 4),
];

/// X 常量槽值单源读（`0x6f989c30`/`0x6f989c34` 两槽增补⑲②通道四 xrefs 零引用＝
/// 非 X 槽消费面〔数据带残留，在档全谱承载维持〕；未列槽返 `None`）。
pub fn x_slot_value(slot: u32) -> Option<u32> {
    X_CONSTANT_SLOTS
        .iter()
        .find(|(va, _)| *va == slot)
        .map(|(_, v)| *v)
}

/// SM 控制台命令族配对表 11 行（站序＝注册序＝注销序＝表序）。
///
/// 逐行机械转录自增补⑱② 配对表＋探针 `REG_SITES`/`TEAR_SITES`；`call_face`
/// ＝增补⑱③ 逐体调用面（FUN_6f3399d0/FUN_6f339a60＝增补⑮ 写站两体、
/// FUN_6f145160＝增补⑬ 距离因子钳写体——在档零重证）＋增补⑲④ 收口对齐
/// （SMVerbose 行正名＝callee 1B 纯 RET 空体）。
pub const SM_CONSOLE_COMMANDS: [SmConsoleCommand; 11] = [
    SmConsoleCommand {
        station: 0x6f33a05a,
        name_va: 0x6f989c3c,
        name: "SMReload",
        flag: 0,
        x_slot: None,
        callback: 0x6f320970,
        teardown_station: 0x6f33d3b6,
        call_face: "call FUN_6f33c300（3 指令体）",
    },
    SmConsoleCommand {
        station: 0x6f33a079,
        name_va: 0x6f989c48,
        name: "ps",
        flag: 1,
        x_slot: Some(0x6f989c24),
        callback: 0x6f320920,
        teardown_station: 0x6f33d3c0,
        call_face: "栈上 [esp]=0x3f800000(1.0f)＋push 0x7f 大栈参构造→call FUN_6f144e30",
    },
    SmConsoleCommand {
        station: 0x6f33a098,
        name_va: 0x6f989c4c,
        name: "ptm",
        flag: 1,
        x_slot: Some(0x6f989c24),
        callback: 0x6f320950,
        teardown_station: 0x6f33d3ca,
        call_face: "call FUN_6f33bb90",
    },
    SmConsoleCommand {
        station: 0x6f33a0b7,
        name_va: 0x6f989c50,
        name: "SMLoadCustomSLK",
        flag: 1,
        x_slot: Some(0x6f989c24),
        callback: 0x6f320900,
        teardown_station: 0x6f33d3d4,
        call_face: "call FUN_6f33a6d0",
    },
    SmConsoleCommand {
        station: 0x6f33a0d0,
        name_va: 0x6f989c60,
        name: "SMUnloadCustomSLK",
        flag: 0,
        x_slot: None,
        callback: 0x6f320980,
        teardown_station: 0x6f33d3de,
        call_face: "call FUN_6f33d9d0（3 指令体）",
    },
    SmConsoleCommand {
        station: 0x6f33a0ef,
        name_va: 0x6f989c74,
        name: "SMEnable",
        flag: 1,
        x_slot: Some(0x6f989c28),
        callback: 0x6f3208c0,
        teardown_station: 0x6f33d3e8,
        call_face: "shl→call FUN_6f339a60 置位（站 0x6f3208d1＝AUDIO-W5R 移交件闭合）",
    },
    SmConsoleCommand {
        station: 0x6f33a10e,
        name_va: 0x6f989c80,
        name: "SMDisable",
        flag: 1,
        x_slot: Some(0x6f989c28),
        callback: 0x6f3208a0,
        teardown_station: 0x6f33d3f2,
        call_face: "shl→call FUN_6f3399d0 清位（e0279d 既有钉维持）",
    },
    SmConsoleCommand {
        station: 0x6f33a12d,
        name_va: 0x6f989c8c,
        name: "ChannelVolume",
        flag: 2,
        x_slot: Some(0x6f989c2c),
        callback: 0x6f320880,
        teardown_station: 0x6f33d3fc,
        call_face: "ecx=[ebp+8] 通道、[ebp+0xc] float→call FUN_6f33ccd0",
    },
    SmConsoleCommand {
        station: 0x6f33a14c,
        name_va: 0x6f989c9c,
        name: "SMEnvironment",
        flag: 1,
        x_slot: Some(0x6f989c24),
        callback: 0x6f3208e0,
        teardown_station: 0x6f33d406,
        call_face: "串空/null 门→call FUN_6f33afa0",
    },
    SmConsoleCommand {
        station: 0x6f33a16b,
        name_va: 0x6f989cac,
        name: "SMVerbose",
        flag: 1,
        x_slot: Some(0x6f989c28),
        callback: 0x6f320990,
        teardown_station: 0x6f33d410,
        call_face: "[ebp+8] 非零门→[0x6fb69490]=[0x6fbe5a4c]→call FUN_6f179f20（增补⑲④：1B 纯 RET 空体＝零操作，callers 恰 4 含本处理体 0x6f320990）→虚槽 call [ecx+0xc]＝报告打印形（VERBOSE 报告经处理体虚槽完成，非 callee 体）",
    },
    SmConsoleCommand {
        station: 0x6f33a18a,
        name_va: 0x6f989cb8,
        name: "SM3DVolumeScale",
        flag: 1,
        x_slot: Some(0x6f989c38),
        callback: 0x6f320860,
        teardown_station: 0x6f33d41a,
        call_face: "movss [esp]→call FUN_6f145160（增补⑬ 距离因子钳写体，负→0、>1→1.0f）",
    },
];

/// SM 族 11 名注册（重建体 `FUN_6f339df0` 11 站 `0x6f33a05a..0x6f33a18a` 的产品
/// 面＝名集合注入形）：按表序逐名 [`TickExecCore::register_cheat_command`]。
///
/// 名集合层不保序（BTreeSet 承载）；注册序事实由表序承载（套件钉站序）。
///
/// 重复注册定谳（增补⑲①）：同键（确定性哈希）GetOrAdd 命中旧节点全域覆写——
/// 产品名集合重复注入＝幂等等价面，引擎全域覆写语义不入集合层＝差异面如实保留。
pub fn register_console_commands(core: &mut TickExecCore) {
    for cmd in SM_CONSOLE_COMMANDS.iter() {
        core.register_cheat_command(cmd.name);
    }
}

/// SM 族 11 名注销（拆除体 `FUN_6f33d380` 11 站 `0x6f33d3b6..0x6f33d41a` 的产品
/// 面）：按表序（＝注册序）逐名 [`TickExecCore::unregister_cheat_command`]。
///
/// 注销原语定谳（增补⑲①）：未注册名注销＝全链遍历零命中零操作静默返（幂等，
/// 产品名集合移除同幂等）；注销匹配键＝回调指针非名串；同回调不同名＝多节点共存
/// 一次全摘——产品名集合承载对同回调双名不可区分＝差异面如实保留。
pub fn unregister_console_commands(core: &mut TickExecCore) {
    for cmd in SM_CONSOLE_COMMANDS.iter() {
        core.unregister_cheat_command(cmd.name);
    }
}
