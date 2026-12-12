//! SM 控制台命令族承载面（E-0279 增补⑱ 落码＋增补⑲⑳ 消费注记级对齐＝写码窗
//! AUDIO-W6＋消费窗 AUDIO-W7/W8/W9，2026-12-12）。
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
//! `"Invalid command %s."` 返 0／hit→`FUN_6f78a8c0` 参数解析〔增补⑳① 体级＝761B
//! 51blk，callers 恰 `FUN_6f179230` 全引擎唯一；ABI＝(ECX=strtok 上下文值〔命令名
//! 后剩余串〕, 栈:[旗, +0x24 类型码数组, +0x28 缺省数组, +0x2c 缺省开关, &缓冲,
//! &尺寸, &串区]) RET 0x1c；入口复制本地帧续分词＝每命令独立解析全参、分词状态
//! 不回传 dispatch；SM 站 +0x2c 缺省开关恒 0→缺参＝解析失败静默返 0（"Invalid
//! command %s." 仅查表 miss 路径）；助体 `FUN_6f78a7b0` 分配/`FUN_6f78a820` 槽
//! 寻址/`FUN_6f78a730` 串区 grow〕→`FUN_6f1772e0` 分发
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
//! `audio-ev7a..ev7e` 五+五件）＋增补⑳①-⑤（AUDIO-EV8：探针
//! `evidence/parsers/probe_e0279h_audio_ev8.py` 自检 384/384＋摘要
//! `evidence/summaries/e0279h-audio-ev8.txt`〔补写定稿＝勘误注记一①：15202B 纯
//! LF 166 行，双跑同 sha256
//! `7cc8b959f9a197dc172aad179f268d4779dff6d67849c1322ab3e4729563d03c`
//! 接替旧 1B 标记 sha `01ba4719…546b`〔＝sha256("\n") 作废留痕；旧缺＝探针 main
//! 未调 build_summary 已补〕；正文面＝探针源内 build_summary §A–§F＝增补⑳①-⑤
//! 同源承载〕；raw/job `audio-ev8a..ev8i` 九+九件）。
//!
//! ③机械转录：[`SM_CONSOLE_COMMANDS`] 逐行＝摘要配对表 11 行（站址/名串址/名/旗/
//! X 槽/回调）＋TEAR_SITES 11 站按序对齐；真调用形＝`mov ecx,<名串>`＋`mov edx,<旗>`
//! ＋push 序 `(X,0,回调,0,0)`（X 按址传 dword 常量槽；字面 0 仅 SMReload/
//! SMUnloadCustomSLK 两行）。勘正⑯① 四记法无站对应件不造：`ChannelVolumes`/
//! `SMReloadCustomSLK`/`SMAmbience`/『ChannelVolume(0x6f3208a0)』（`0x6f3208a0`
//! ＝SMDisable 处理函数，原判维持）；`FUN_6f179ce0` callers 恰 6 宿主＝本族 11 站＋
//! 邻接 5 站（增补⑲①：{0x6f35d2d0/0x6f707f00/0x6f736280/0x6f743aa0/0x6f743ae0}
//! ＝增补⑳④ 勘误定谳：第三件＝`FUN_6f736280`〔三通道：xrefs 站 0x6f7362a9＋byte
//! 钉 `e8 32 3a a4 ff`＝CALL 0x6f179ce0＋体界 0x6f736200 [..,27c) 不含站/
//! `FUN_6f736280` 两段含站＋rcp 定位；`0x6f736200`＝独立真身仍在档〔E-0300 地形
//! 注册表追加 API〕不涉及；capstone 错位机理＝间隙函数边界未识别〕——AUDIO-W7
//! 「0x6f736200/280 双读并录登记开放〔增补⑲⑤⑦〕」就此闭账，界外非本族）。
//!
//! ④定谳消费与未决边界（增补⑲②④① 定谳面＝AUDIO-W7 注记级消费；增补⑱②「未定
//! 谳＝沿留」三件升级；X 语义解锁面＝增补⑳① AUDIO-W8 注记级消费）：X dword 常量
//! 槽＝增补⑲② 四通道定谳——**X＝注册时按址快照的 dword 值源**→写表体
//! `FUN_6f179d50` 节点 +0x24 快拷贝（旗×4B）→分发参数解析
//! `FUN_6f78a8c0([节点+0x20], +0x24/28/2c, 出参×3)` 消费面；快照值语义定谳（增补
//! ⑳①）＝**8→1 个字符串参／3→1 个 strtoul 整参／4→1 个 atof 浮点参**；
//! [`SmConsoleCommand::flag`]＝`edx` 实参→节点 +0x20＝**参数个数**（非布尔旗；
//! 类型码数组尺寸＝旗×4B）；`+0x24/28/2c`＝{类型码数组快照, 缺省值数组, 缺省开关}
//! （e0279d 旧模型「帮助串」勘正；SM 站后两者恒 NULL/0）。SM 站全谱＝ps/ptm/
//! SMLoadCustomSLK/SMEnvironment＝{8} 串参、SMEnable/SMDisable/SMVerbose＝{3}
//! 整参、SM3DVolumeScale＝{4} 浮点参、ChannelVolume＝{3,4} 双参〔定谳＝勘误注记
//! 一②：flag=2→类型码数组从 0x6f989c2c 拷 2 dword＝[3,4]＝(整参,浮点参)＝(通道,
//! 音量)——ev7c raw read_bytes(0x6f989c24,40) 复读逐 dword 0x6f989c2c=3/0x6f989c30
//! =4 字节级实证（0x6f989c3c/0x6f989c48 名串址旁证对合），处理体读参形 [ebp+8]
//! 通道 int/[ebp+0xc] 音量 float 对合维持〕；`0x6f989c30` 无注册站按址引用
//! （非 X 槽）但其值经上述数组第二元素被消费（定谳面）、`0x6f989c34` 仍无消费面
//! （数据带残留沿留）；类型码表全谱 2..8 已机械定谳（2＝串布尔 "1"/"true"/"on"／
//! 5＝atoi），SM 族现役仅 8/3/4，2/5 现役宿主＝5 邻接宿主注册带＝增补⑳⑥⑥ 沿留。处理体 callee 语义面八体已收口（增补⑲④：六体本窗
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
//!
//! ⑤登记面（增补⑳②③⑤＝AUDIO-W8 注记级消费；不在产品承载——回调不执行维持）：
//! 写表第二 caller `FUN_6f179d20` 35B＝哈希先行 trampoline（ECX=旗/EDX=X 槽址→
//! 转传 `FUN_6f179d50` 时 ECX=0＝节点 +0x38 名串 NULL；callers 恰 18＝0x6f35dxxx
//! 族＝E-0266 弃权族；代表站 `FUN_6f35d610` 两站 XOR byte 钉＝旗 0/X NULL）；第二
//! 表 `0x6fbe3cb4` 内层四体（`FUN_6f179410` 按标签/`FUN_6f1794a0` 按命令键/
//! `FUN_6f1771c0` 挂载/`FUN_6f17a320` 摘除＝主表同布局同构）；主表惰建
//! `FUN_6f178090`（mask=3 起步空桶自链哨兵）／扩容 `FUN_6f178cd0`（单桶链长>13→
//! mask*2+2，上限 0x1ffe）＝GetOrAdd 每 insert 检查。callee 下游十体 dump（按旗
//! 选类停播 `FUN_6f33d940`＝E-0129「按类停」体级闭合／延迟释放 `FUN_6f33a300`／
//! 起播裁决 `FUN_6f33ba00`〔VERBOSE 虚槽报告站＋音量 0 告警站＝E-0129⑥ 对合〕／
//! 薄宿主 `FUN_6f33d2a0`／收尾 `FUN_6f339be0`〔0.08f 屏乐重布防〕／SLK 装载薄壳
//! `FUN_6f32f420`／SysMessage 派发 `FUN_6f18cab0`／removeAll 同族 `FUN_6f32b530`
//! ＝SMReload/SMUnloadCustomSLK 共用清空通道／环境表查找 `FUN_6f332c00`／环境
//! 施加薄壳 `FUN_6f31f1b0`；`FUN_6f339670`/`FUN_6f057d50` 在档零重证＝E-0149·
//! E-0324·E-0170）。释放面＝清空入口 `FUN_6f178060` 25B 双表 removeAll(0)（主表
//! `0x6fbe3c8c`＋第二表 `0x6fbe3cb4`）＋`FUN_6f178220`/`FUN_6f1782b0` 各 143B
//! （param=0→虚槽 [vt+0]＝唯一静态可见释放通道）＋重复注册旧块指针直接覆盖无
//! Ordinal_403＝**维持「泄漏面静态不可证」**（vt+0 虚槽目标＝运行期 vtable 静态
//! 不可解）。沿留移交增补⑳⑥ 七件低优如实维持（`FUN_6f33ba00` 下游四体／判定门
//! 源三件／`FUN_6f31f1b0` 下游+`FUN_6f32f820`+`FUN_6f18cb00`／表族助体+第二表
//! 旁站+`FUN_6f78a840`／`FUN_6f174d50` 上游／X 类型码 2/5 现役宿主／
//! `FUN_6f324070` 哈希源槽值域）。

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
    /// 旗（`edx` 实参，值域 {0,1,2}）＝节点 +0x20＝分发参数解析第一栈参＝**参数
    /// 个数**（增补⑳① 语义升级，非布尔旗；SMReload/SMUnloadCustomSLK＝0 参、
    /// ChannelVolume＝2 参〔通道 int＋音量 float〕、其余＝1 参）。
    pub flag: u32,
    /// 栈参1 X：`Some(槽址)`＝按址传 dword 常量槽（槽值见 [`X_CONSTANT_SLOTS`]）；
    /// `None`＝`push 0` 字面零（仅 SMReload/SMUnloadCustomSLK 两行＝0 参数，类型码
    /// 数组空）。增补⑲② 定谳＝注册时按址快照 dword 值源→节点 +0x24（旗×4B＝类型
    /// 码数组）→分发参数解析消费面；快照值语义定谳（增补⑳①）＝8→1 个字符串参/
    /// 3→1 个 strtoul 整参/4→1 个 atof 浮点参（参数个数＝[`SmConsoleCommand::flag`]）。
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
/// 值源→节点 +0x24（旗×4B 类型码数组）→分发参数解析消费面；快照值语义定谳〔增补
/// ⑳①〕＝8→1 个字符串参/3→1 个 strtoul 整参/4→1 个 atof 浮点参——SM 族现役值域
/// {8,3,4}，类型码 2（串布尔 "1"/"true"/"on"）/5（atoi）已定谳但现役宿主＝5 邻接
/// 宿主注册带＝增补⑳⑥⑥ 沿留；`0x6f989c30` 无注册站按址引用（非 X 槽）但其值经
/// ChannelVolume 类型码数组（0x6f989c2c 起 2 dword＝[3,4]＝整参+浮点参）被消费＝
/// 字节级实证定谳（勘误注记一②）；`0x6f989c34` 仍无消费面〔数据带残留，全谱承载
/// 维持〕；另 `0x6f989c20=0` 在档＝增补⑲②通道四普查带值）。
pub const X_CONSTANT_SLOTS: [(u32, u32); 6] = [
    (0x6f989c24, 8),
    (0x6f989c28, 3),
    (0x6f989c2c, 3),
    (0x6f989c30, 4),
    (0x6f989c34, 3),
    (0x6f989c38, 4),
];

/// X 常量槽值单源读（返回值语义＝增补⑳① 定谳：8→1 个字符串参/3→1 个 strtoul
/// 整参/4→1 个 atof 浮点参；`0x6f989c30`/`0x6f989c34` 两槽增补⑲②通道四 xrefs
/// 零引用＝非 X 槽消费面〔`0x6f989c30` 值另经 ChannelVolume 类型码数组第二元素
/// 被消费＝字节级实证定谳（勘误注记一②）；`0x6f989c34` 数据带残留，在档全谱承载
/// 维持〕；未列槽返 `None`）。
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
