//! LAN 会话生成与网络事件投递链最小模型（`glue::lansession`，E-0271 消费刀）。
//!
//! 证据：E-0271（事实① MM case3 三段体——FUN_6f2b3110 对话框栈 push /
//! FUN_6f30eda0 注册 thin / **FUN_6f30e610 LAN 会话生成体**：会话单例→
//! `+0x22c8="unknown"` 缺省名（strncpy 0x80）→平台标识
//! {BLIZ, IX86, 0x1b}→"Warcraft III"/"Warcraft III: Reign of Chaos" 双串→
//! FUN_6f313340→**FUN_6f840080(&buf)**：==1→会话挂接 {+0x2288=obj,
//! +0x228c=buf, +0x2264=FUN_6f840010()&0xff}+FUN_6f83fa50+
//! FUN_6f840d70("Maps\\Download\\", 回调对)；else→**FUN_6f2fda50(1,{5},1)
//! 失败投递**；事实② FUN_6f2d8880 通用装载原语 9 参载荷形状+**尾接同一
//! 会话生成尾**；事实③④ CLoading 槽3 三分支+`+0x1f0` 装载预算消费）×
//! E-0270（CEventTimer 布防/传播器机制面共域）×E-0114/E-0121（MM case 族
//! kind 消费面——本模块只投递，分发归 [`crate::glue::evtrt`]）。
//!
//! **建模边界（未证处不实现）**：
//! - 逐网络消息→事件号/kind 值映射=**P3 未证面**（E-0271 未决①）——本模块
//!   只登记已证投递载荷 {5}（失败支），其余消息族 Pending；
//! - FUN_6f840080/FUN_6f840010/FUN_6f83fa50 会话挂接三体**已逐**（E-0271
//!   增补·MENU-EV3：tag 分派/连接门/错误码 {1,4,6}/vt+0x94 状态字节/vt+0xc
//!   转发——[`provider_attach`] 纯核承载，读数仍显式输入：菜单相位无网络栈，
//!   [`LanGate`] 承载声明不变）；
//! - 网络泵（FUN_6f30ba60→FUN_6f30b940 入队→泵→屏槽3）为异步域——模型以
//!   **同步内联合成回投**承载（消费方立即 `dispatch_case`，注记在
//!   [`FAILURE_DELIVERY`]）；
//! - CLoading 槽3 三分支与 `+0x1f0` 预算消费=常量登记（执行面=装载帧泵
//!   〔每装载帧经槽55 驱动〕未建模，归 loading/game_session 既有域）。

/// `CAdvancedOptionsDisplay`（屏 8/11 高级选项显示子屏）`SetFlags` 文本面（E-0331 增补 Q6）。
pub mod advopt_display;
/// 屏 8 `CLocalMultiplayerJoin` case 4 选中房间联动链纯数据（E-0331 增补 Q8/Q10/Q11）。
pub mod lmjoin_sel_e0331;

// ─────────────────────────
// 活档锚常量（E-0271①②③④）
// ─────────────────────────

/// MM case3 handler 体 VA（FUN_6f2d9110 三段：push+注册+会话生成）。
pub const FN_MM_LAN_CASE3: u32 = 0x6f2d_9110;
/// 对话框栈 push 原语（FUN_6f2b3110：`this+0x4c4` 深度++；首入（旧值 0）→
/// FUN_6f7c0f10+FUN_6f7c0c20(0)+**清离场旗 bit0**+FUN_6f09dd80）。
pub const FN_DIALOG_STACK_PUSH: u32 = 0x6f2b_3110;
/// 观察者注册 thunk（FUN_6f30eda0(this,0)——通用，callers 100+）。
pub const FN_REGISTER_THUNK: u32 = 0x6f30_eda0;
/// LAN 会话生成体（FUN_6f30e610）。
pub const FN_LAN_SESSION_GEN: u32 = 0x6f30_e610;
/// CDataStore 网络事件投递原语（FUN_6f2fda50(param1,payload,param3)——
/// CDataStore 构造+FUN_6f30ba60(channel,payload,count)；唯一 caller=
/// 0x6f30e826 在 FUN_6f30e610 内）。
pub const FN_NET_DELIVERY: u32 = 0x6f2f_da50;
/// 网络队列入队薄壳（FUN_6f30ba60→FUN_6f30b940(channel,…,count)；E-0271
/// 增补·刀二域界定谳）。
pub const FN_NET_QUEUE: u32 = 0x6f30_ba60;
/// 通用装载原语（FUN_6f2d8880，9 参；callers={MM case5 Credits, MM case6
/// 测试图}；**尾接 FUN_6f30eda0+FUN_6f30e610——与 MM case3/BN init 同一
/// 会话生成尾**）。
pub const FN_GENERIC_LOAD: u32 = 0x6f2d_8880;

/// 会话缺省名（`+0x22c8`，strncpy 0x80；"unknown"）。
pub const SESSION_DEFAULT_NAME: &str = "unknown";
/// 会话缺省名字段偏移。
pub const SESSION_NAME_FIELD: u32 = 0x22c8;
/// 平台标识 'BLIZ'（0x424c495a）。
pub const PLATFORM_BLIZ: u32 = 0x424c_495a;
/// 平台标识 'IX86'（0x49583836）。
pub const PLATFORM_IX86: u32 = 0x4958_3836;
/// 平台版本（0x1b）。
pub const PLATFORM_VERSION: u32 = 0x1b;
/// 产品串对（Ordinal_501 双拷）。
pub const PRODUCT_STRINGS: [&str; 2] = ["Warcraft III", "Warcraft III: Reign of Chaos"];
/// 下载目录回调对挂接路径（FUN_6f840d70("Maps\\Download\\", FUN_6f30eae0,
/// FUN_6f30eb00)）。
pub const DOWNLOAD_CALLBACK_PATH: &str = "Maps\\Download\\";
/// 下载回调对（〔开始, 结束〕；FUN_6f30eae0/FUN_6f30eb00）。
pub const DOWNLOAD_CALLBACKS: [u32; 2] = [0x6f30_eae0, 0x6f30_eb00];
/// 会话挂接三字段（FUN_6f840080==1 支：+0x2288=obj/+0x228c=buf/
/// +0x2264=FUN_6f840010()&0xff）。
pub const SESSION_ATTACH_FIELDS: [u32; 3] = [0x2288, 0x228c, 0x2264];

/// 已证失败投递载荷（E-0271①：FUN_6f2fda50(1, local_2b8, 1)——channel=1、
/// 载荷 {5}、count=1）。**kind 域=事件结构 +0x14**（CDataStore 投递载荷设定，
/// E-0271①跨域确认）；投递后经网络泵落 MM 槽3 case **0x15**（kind 0/5→
/// 取串 0x100+FUN_6f29e8f0 回退支——E-0114/E-0121 表）。同步内联合成=网络
/// 泵异步性的模型承载（注记见模块头）。
pub const FAILURE_DELIVERY: NetworkDelivery = NetworkDelivery {
    channel: 1,
    payload: [5],
    target_case: 0x15,
};

/// CLoading 槽3（0x6f2d1f00）三分支体（E-0271③；E-0102「零 case」勘误候选
/// ——执行面=装载帧泵未建模，常量登记）。
pub const LOADING_DISPATCH: u32 = 0x6f2d_1f00;
/// Loading 槽3 case0：增量装载推进（FUN_6f2da460——取标识+队列 2 的幂扩容
/// {+0x1d0 上限/+0x1d4 计数/+0x1d8 数组/+0x1dc 容量}+投递 FUN_6f2e7960）。
pub const LOADING_CASE0_INCREMENTAL: u32 = 0x6f2d_a460;
/// Loading 槽3 case1：预算消费（FUN_6f2d58b0——`remaining=+0x1f0−
/// (FUN_6f154da0()−+0x1ec)`；>0→FUN_6f2ed9d0(remaining)；≤0/会话完→
/// FUN_6f2e72b0(2) 满标度+FUN_6f2cdba0）。
pub const LOADING_CASE1_BUDGET: u32 = 0x6f2d_58b0;
/// Loading 槽3 case2：完成体（FUN_6f2cdba0——拆 timer FUN_6f7c0420+满标度
/// 投递+FUN_6f30ecf0）。
pub const LOADING_CASE2_COMPLETE: u32 = 0x6f2c_dba0;
/// 装载时间预算字段（`+0x1f0`；槽55 初始化算式 Σ 文本长×0.1+3.0 钳 300——
/// E-0238⑦ 写入侧）。
pub const LOADING_BUDGET_FIELD: u32 = 0x1f0;
/// 预算上次时间戳字段（`+0x1ec`）。
pub const LOADING_BUDGET_LAST_TIME_FIELD: u32 = 0x1ec;

/// 通用装载原语 9 参载荷对象写形状（E-0271②：{+0x0=param_1, +0x4=param_8,
/// +0x8(byte)=param_5, +0xc=param_3, +0x10=param_4, +0x14(0x104)=name,
/// +0x118=param_9 strncpy/0→FUN_6f090b00(0x10) 取串, +0x128=param_6,
/// +0x12c=param_7}；`param_3&0x200`→Ordinal_289(0,name,1) 在档校验；Credits
/// 路参数=(buf2,1,0,2,0,0,this+0x210,"Blizzard")——E-0273①）。
pub const LOAD_PAYLOAD_FIELDS: [u32; 9] = [0x0, 0x4, 0x8, 0xc, 0x10, 0x14, 0x118, 0x128, 0x12c];

// ─────────────────────────
// E-0323 局域网四屏全链真字节锚与纯逻辑原语（C1–C5）
// ─────────────────────────

/// `FUN_6f840080` 网络提供器 4CC：Battle.net（`'BNET'`→`0x6f847440`；E-0323①）。
/// E-0341 增补 EV22 事实E22-① 工厂链体级贯通：`847440`（Ordinal_401(0x7dc,
/// "NetProviderBNET.cpp",400) 分配）→`846f30` ctor（基 `84e250`＋vft 写站
/// `0x6f846f70`＝`Net::NetProviderBNET::vftable` `0x6fa67580`〔全文件 dword 恰 2
/// 引用＝ctor `0x6f846f72`＋析构侧候选 `0x6f8470cc`〕＋零填 +0x694..+0x7d8＋
/// `858290`→[+0x2b4]=8B 组件对象）→`6fbf018c` 注册＋单例 0xe 写入→尾
/// `83fa50` slot3 分派＝唯一静态 UI 站（44 站 getter 普查唯一 [+0xc] 虚调，
/// 唯一 E8 caller 0x6f30e7ea∈`FUN_6f30e610`）。E-0341 增补 EV22 续 事实E22-⑥
/// 组件定谳：[+0x2b4] 8B 组件＝**`Net::NetClient` 实例**（组件 ctor `FUN_6f858290`
/// 15B 写 vft `0x6fa678d8`＝真主表 18 槽，COL `0x6facf61c` sig=0 offset=0＋TD
/// `0x6fbb7444`＝`.?AUNetClient@Net@@`；callers 恰 3＝三 provider 类族公共组件
/// {0x6f845970 LOOP/0x6f846f30 BNET/0x6f84a360 LTCP}，BASE 不建）；真 slot12
/// (+0x30)=`FUN_6f85a400`／真 slot13 (+0x34)=`FUN_6f864a50`（`84ed30` 尾跳真
/// 目标＝85a400、`852150` 尾跳真目标＝864a50 双孪生闭合）。
pub const PROVIDER_BNET: u32 = 0x424e_4554;
/// `FUN_6f840080` 网络提供器 4CC：本地回环（`'LOOP'`→`0x6f845d60`；E-0323①）。
pub const PROVIDER_LOOP: u32 = 0x4c4f_4f50;
/// `FUN_6f840080` 网络提供器 4CC：局域网 TCP/IP（原版 tag 串＝`'NPCT'`
/// 0x5443504e→构造器 0x6f84ab40〔E-0271 增补·MENU-EV3 §L1〕；产品常量名
/// 写作 PROVIDER_TCPN——同一 dword、字节序命名之差，不改名；E-0323①）。
pub const PROVIDER_TCPN: u32 = 0x5443_504e;
/// `FUN_6f840080` 提供器工厂入口 VA（E-0323①）。
pub const FN_NET_PROVIDER_ATTACH: u32 = 0x6f84_0080;
/// `CLocalMultiplayerJoin` 统一延迟切屏体 VA（勘正 E-0125：`+0x17c=target`＋保存偏好 `0x41`＋淡出→case `0xb`→case `0xd`；E-0323②）。
pub const FN_LM_JOIN_DELAYED_SWITCH: u32 = 0x6f2e_4350;
/// `CLocalMultiplayerLoad::slot55` VA（`0x6f2be0e0`；补齐 E-0243 缺失屏，E-0323④）。
pub const FN_LM_LOAD_SLOT55: u32 = 0x6f2b_e0e0;
/// `LMCreate` 速度滑条文本更新体 VA（`0x6f2e6440`；E-0323③）。
pub const FN_LM_CREATE_GAME_SPEED: u32 = 0x6f2e_6440;
/// `LMCreate` 右侧双面板切换体 VA（`0x6f2e9410`；E-0323③）。
pub const FN_LM_CREATE_PANEL_SWITCH: u32 = 0x6f2e_9410;
/// 局域网本地玩家名偏好 id（`LMJoin::slot55` 读 `0x41`、`FUN_6f2e4350` 写 `0x41`；E-0323②）。
pub const LAN_PLAYER_NAME_PREF_ID: u32 = 0x41;
/// 局域网端口偏好 id（`LMJoin::slot55` 读 `0x2f`→`FUN_6f840df0`；E-0323②）。
pub const LAN_GAME_PORT_PREF_ID: u32 = 0x2f;
/// `PlayerNameEditBox` 最大字节数（`FUN_6f0b05f0(0xf)`；E-0323②）。
pub const LAN_PLAYER_NAME_MAX_CHARS: usize = 15;
/// `ChatEditBox` 最大字节数（`FUN_6f0b05f0(0xfe)`；E-0323⑤）。
pub const CHAT_EDIT_MAX_CHARS: usize = 0xfe;

/// `LMCreate` `GameSpeedSlider`（`FUN_6f2e6440`）滑条整数档 → 本地化串键（E-0323③）。
pub fn game_speed_key(value: u8) -> &'static str {
    match value {
        0 => "SLOW",
        1 => "NORMAL",
        2 => "FAST",
        _ => "UNKNOWN",
    }
}

/// 屏 11 聊天行缓冲上限（`snprintf(行[ebp-0x254], 0x14f, …)`＝335 字节含 NUL——
/// 行串最长 334 字节；E-0325 增补四事实④ F-static）。
pub const CHAT_LINE_BUFFER_BYTES: usize = 0x14f;
/// 规整输出上限（`FUN_6f2a2300(…, 出, 0xff)`＝出缓冲 260B、串长 254 字节＋NUL；同上）。
pub const CHAT_MSG_SANITIZED_CAP_BYTES: usize = 0xfe;
/// 规整体 `FUN_6f2a2300`（旗 0x600 剥除循环；E-0325 增补四事实④）。
pub const SANITIZE_CHAT_MSG_FN: u32 = 0x6f2a_2300;
/// 屏 11 接收行臂 `case 9` 体 `FUN_6f2c92e0`（E-0125 / 增补四事实④）。
pub const CHAT_RECEIVE_CASE_FN: u32 = 0x6f2c_92e0;
/// 剥除扫描原语 `FUN_6f0cf4f0`（旗 0x200=色设/复位、0x400=行断、0x600=转义 `||`）。
pub const CHAT_STRIP_SCAN_FN: u32 = 0x6f0c_f4f0;

/// 规整体 `FUN_6f2a2300`（增补四事实④ F-static；契约 C-HIST2-6）：
/// `FUN_6f0cf4f0(串, 长, 旗 0x600, 出, 上限 0xff, &剥除计数)` 一遍，有剥除再循环至无；
/// 码点分派跳表 `0x6f0cf648`＝{色设 0／复位 1→旗 0x200、行断 2→旗 0x400、
/// 转义 3（`||`）→旗 0x600}——旗含对应位即跳过该记号并剥除计数＋1；其余（畸形 `|X`
/// 字面回退、普通字符）原样拷贝。输出截 254 字节（UTF-8 码点内不截半——引擎按字节
/// 截，本模型按字符边界向下取，登记消费注记）。
pub fn sanitize_chat_message(msg: &str) -> String {
    use crate::font::{MarkupParser, MarkupToken};
    let mut cur = msg.to_owned();
    loop {
        let mut out = String::with_capacity(cur.len());
        let mut stripped = 0usize;
        let mut p = MarkupParser::new(&cur);
        loop {
            let (tok, used) = p.next_token(false, false);
            match tok {
                MarkupToken::End => break,
                // 剥除类（旗 0x600 全含：色设/复位 0x200、行断 0x400、转义 `||` 0x600）：
                // 跳过整个记号。
                MarkupToken::ColorSet(_)
                | MarkupToken::ColorReset
                | MarkupToken::LineBreak
                | MarkupToken::Escape => {
                    stripped += 1;
                }
                // 其余原样拷贝（消费字节逐一保留——畸形回退的 `|` 字面含于源字节）。
                MarkupToken::Char(_) => out.push_str(&cur[p.byte_pos() - used..p.byte_pos()]),
            }
        }
        cur = out;
        if stripped == 0 {
            break;
        }
    }
    cap_utf8(cur, CHAT_MSG_SANITIZED_CAP_BYTES)
}

/// `CGameChatroom` `case 5`（`FUN_6f2dc3e0`）／`case 9`（`FUN_6f2c92e0`）聊天行格式化
/// （E-0323⑤ / E-0125③ / 增补四事实④）：`snprintf(0x14f, "|CFFFED312%s:|R %s", 名或"?",
/// 规整消息)`——发送者查无＝`"?"` 由调用方代入；行超长截 334 字节（缓冲 335 含 NUL）。
pub fn format_chat_line(player_name: &str, message: &str) -> String {
    let sender = if player_name.is_empty() {
        "?"
    } else {
        player_name
    };
    cap_utf8(
        format!("|CFFFED312{sender}:|R {message}"),
        CHAT_LINE_BUFFER_BYTES - 1,
    )
}

/// 按字符边界向下截到 `cap` 字节（`snprintf` 按字节截的 UTF-8 安全承载）。
fn cap_utf8(mut s: String, cap: usize) -> String {
    if s.len() > cap {
        let mut cut = cap;
        while cut > 0 && !s.is_char_boundary(cut) {
            cut -= 1;
        }
        s.truncate(cut);
    }
    s
}

/// `LMCreate::case0` / `LMLoad::case0`（`0x6f2cd111` / `0x6f2cd361`）按 `"GAMENAME"` 模板与玩家名格式化局名（上限 31 字节；E-0323③④）。
pub fn format_lan_game_name(template: &str, player_name: &str) -> String {
    let raw = if template.contains("%s") {
        template.replacen("%s", player_name, 1)
    } else if template.is_empty() {
        format!("{player_name}'s Game")
    } else {
        format!("{player_name} {template}")
    };
    let mut out = raw;
    if out.len() > 31 {
        let mut cut = 31;
        while cut > 0 && !out.is_char_boundary(cut) {
            cut -= 1;
        }
        out.truncate(cut);
    }
    out
}

// ─────────────────────────
// 会话挂接门与时间源（E-0271 增补·MENU-EV3；静态钉级消费）
// ─────────────────────────

/// 单例槽 0xe 已存在时的返回码（`mov eax,6`，0x6f84013c；§L1 singleton）。
pub const ATTACH_ERR_INITIALIZED: u32 = 6;
/// 未知 tag 或构造失败的返回码（`mov eax,4`，0x6f840131；§L1 errcode4）。
pub const ATTACH_ERR_UNKNOWN_OR_CTOR: u32 = 4;
/// 连接门返 1（成功）时的返回码（§L1 success）。
pub const ATTACH_OK: u32 = 1;

/// `provider_attach` 六出口（FUN_6f840080 形；错误码在 [`ATTACH_ERR_INITIALIZED`]
/// ／[`ATTACH_ERR_UNKNOWN_OR_CTOR`]／载荷 code 三族）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProviderAttachOutcome {
    /// 单例槽 0xe（FUN_6f04efb0(0xe)）已存在→返 6（已初始化）。
    AlreadyInitialized,
    /// 非 'BNET'/'LOOP'/'NPCT' 三 tag→返 4。
    UnknownTag,
    /// 构造失败→返 4。
    ConstructorFailed,
    /// 连接门返 r≠1→`[vt+0](this,1)` 拆＋`*arg3=0`→返该错误码。
    ConnectFailed {
        /// 连接门返回值（≠1；即返回的错误码）。
        code: u32,
        /// 拆除步已发生（`[vt+0](this,1)`）。
        teardown: bool,
        /// 门出参 buf 已清零（`*arg3=0`）。
        arg3_zeroed: bool,
    },
    /// 连接门返 1→FUN_6f8401f0(ecx=0x6fbf018c, provider) 注册＋
    /// FUN_6f04f010(0xe, provider) 单例写入→返 1。
    Attached {
        /// 注册步已发生（FUN_6f8401f0）。
        registered: bool,
        /// 单例写入已发生（FUN_6f04f010(0xe, …)）。
        singleton_write: bool,
        /// 返回值＝1。
        ret: u32,
    },
}

/// 会话挂接门纯核（FUN_6f840080(ecx=tag, edx=arg2, 栈 arg3=&buf) 六出口；
/// E-0271 增补·MENU-EV3 §L1——静态钉级，读数显式输入不内建真判定）。
///
/// 输入＝tag fourcc、单例槽 0xe 是否已存在、tag 构造器是否构造成功、
/// provider 连接门 `[vt+4](provider, arg2, arg3)` 返回值。门序：已存在→6；
/// 非 'BNET'(0x424e4554)/'LOOP'(0x4c4f4f50)/'NPCT'(0x5443504e)→4；构造败→4；
/// 连接门 r≠1→拆除＋arg3 清零＋返 r；r==1→注册＋单例写入＋返 1。
pub fn provider_attach(
    tag: u32,
    slot0e_exists: bool,
    ctor_ok: bool,
    connect_ret: u32,
) -> ProviderAttachOutcome {
    if slot0e_exists {
        return ProviderAttachOutcome::AlreadyInitialized;
    }
    match tag {
        PROVIDER_BNET | PROVIDER_LOOP | PROVIDER_TCPN => {}
        _ => return ProviderAttachOutcome::UnknownTag,
    }
    if !ctor_ok {
        return ProviderAttachOutcome::ConstructorFailed;
    }
    if connect_ret != ATTACH_OK {
        return ProviderAttachOutcome::ConnectFailed {
            code: connect_ret,
            teardown: true,
            arg3_zeroed: true,
        };
    }
    ProviderAttachOutcome::Attached {
        registered: true,
        singleton_write: true,
        ret: ATTACH_OK,
    }
}

/// `provider_attach` 结果折算生成体门读数（返 1 支＝[`LanGate::Attached`]，
/// 其余出口＝[`LanGate::Failed`]——失败投递 {5} 支）。
pub fn lan_gate_from_attach(outcome: &ProviderAttachOutcome) -> LanGate {
    match outcome {
        ProviderAttachOutcome::Attached { .. } => LanGate::Attached,
        _ => LanGate::Failed,
    }
}

/// 挂接状态字节纯核（FUN_6f840010＝单例 0xe→`[provider vt+0x94]` 尾跳取
/// 字节；无 provider→al=bl=0，有→读数＝显式输入字节——vt 面不在模型内）。
pub fn attach_status_byte(provider_present: bool, status: u8) -> u8 {
    if provider_present {
        status
    } else {
        0
    }
}

/// FUN_6f30e610 十站 tag 表·逐站钉 9 站（E-0271 增补·MENU-EV3 §L2 第 23–31
/// 行：站址→(tag, 名)；第 8 个 LOOP 站（E8 全集 10−9=1 差额）无逐站钉，
/// 不补猜——全集计数见 [`E8_TOTAL_CALLERS`]）。E-0341 增补 EV22 事实E22-①
/// BNET 行复核：`0x6f2c81e1`＝tag 装载指令起点（`mov ecx,0x424e4554`，E8 调站
/// `0x6f2c81e6`）∈`FUN_6f2c8120` BN init 臂（E-0273 join；体首
/// `FUN_6f2f0470("BNET_CONNECT_INIT")`→尾 `FUN_6f30e610`）——本站 E8 站址
/// 在 [`E8_TOTAL_CALLERS`] 全集与 [`TAG_SITES`] 装载起点两约定并存维持。
pub const TAG_SITES: [(u32, u32, &str); 9] = [
    (0x6f1c_d692, PROVIDER_LOOP, "LOOP"),
    (0x6f28_5188, PROVIDER_LOOP, "LOOP"),
    (0x6f2c_81e1, PROVIDER_BNET, "BNET"),
    (0x6f2d_876b, PROVIDER_LOOP, "LOOP"),
    (0x6f2d_885b, PROVIDER_LOOP, "LOOP"),
    (0x6f2d_894b, PROVIDER_LOOP, "LOOP"),
    (0x6f2d_8a3b, PROVIDER_LOOP, "LOOP"),
    (0x6f2d_912c, PROVIDER_TCPN, "NPCT"),
    (0x6f2e_dd5c, PROVIDER_LOOP, "LOOP"),
];
/// FUN_6f30e610 E8 callers 全集＝10（LOOP×8＋NPCT×1＝MM case3 LAN 0x6f2d912c
/// ＋BNET×1＝BN init 0x6f2c81e1；§L2 e8_total——逐站钉 9＋未逐站钉 LOOP 1）。
pub const E8_TOTAL_CALLERS: usize = 10;
/// LOOP 逐站钉数（8−1=7；差额站无地址钉）。
pub const TAG_SITES_LOOP_PINNED: usize = 7;

/// 时间源标度 0.001f（0x6f956678 常量；§L4 mul001）。
pub const TIME_SOURCE_SCALE: f32 = 0.001;

/// 时间源纯核（FUN_6f154da0＝KERNEL32!GetTickCount→movd/cvtdq2pd 有符号
/// dword→f64→`shr eax,0x1f` 索引符号修正表 {0.0, 2^32}@0x6f9517c0（负值加
/// 2^32）→×0.001f→cvtpd2ps 收 f32 秒）。
///
/// **有意口径**：乘法精度域摘要未钉到指令级——按「cvtpd2ps 收尾」读作
/// **f64 域乘**（乘数＝f32 常量 0.001 的 f64 精确加宽）后收 f32。
pub fn time_source_secs(tick: u32) -> f32 {
    let signed = tick as i32;
    // movd/cvtdq2pd：有符号 dword→f64；符号修正表第二项 2^32 只在负值
    // （高位 1）时加——两步合成＝无符号值域扩展。
    let mut secs = signed as f64;
    if signed < 0 {
        secs += 4_294_967_296.0;
    }
    (secs * f64::from(TIME_SOURCE_SCALE)) as f32
}

// ─────────────────────────
// 会话生成体域（最小模型）
// ─────────────────────────

/// 会话生成门读数（门语义已证＝E-0271 增补·MENU-EV3：FUN_6f840080 六出口
/// 错误码 {1,4,6}——[`provider_attach`] 纯核＋[`lan_gate_from_attach`] 折算；
/// 读数仍是**显式输入**——menuflow 菜单相位无网络栈→Failed 承载声明不变，
/// 运行期 provider 不在场面，非语义未证）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LanGate {
    /// FUN_6f840080(&buf)==1：会话挂接支。
    Attached,
    /// else 支：失败投递 {5}。
    #[default]
    Failed,
}

/// 一条网络事件投递（FUN_6f2fda50 形）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NetworkDelivery {
    /// 通道（FUN_6f30ba60 首参；失败支=1）。
    pub channel: u32,
    /// 载荷（kind 域=事件结构 +0x14 的设定源）。
    pub payload: [u32; 1],
    /// 落屏 case 号（网络泵→MM 槽3；kind 分发归 evtrt）。
    pub target_case: u32,
}

/// 会话生成结果（FUN_6f30e610 两支的最小承载）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionGenOutcome {
    /// 挂接支：三字段写+FUN_6f83fa50+下载回调对安装（形状级——三体细面
    /// 未证③，不展开）。E-0341 增补 EV22 事实E22-① fa50 细面闭：27B
    /// getter(0xe)→je→FF 52 0C 站 0x6f83fa66＝slot3 唯一静态 UI 站（44 站
    /// getter 普查唯一 [+0xc] 虚调；唯一 E8 caller 0x6f30e7ea∈FUN_6f30e610）；
    /// slot3 本体 `FUN_6f8473d0` 97B（[+0x698] 门→[+0x69c] 布防→847560+791300／
    /// else 850240(5)）。
    Attached {
        /// 会话缺省名（+0x22c8 strncpy 0x80）。
        name: &'static str,
        /// 下载回调对是否安装（FUN_6f840d70）。
        download_callbacks: bool,
    },
    /// 失败支：投递 {5}（kind=5→MM case0x15 回退支）。
    FailedDelivered(NetworkDelivery),
}

/// LAN 会话生成体域（生成结果驻留态）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LanSession {
    /// 已生成（生成体至少跑过一次）。
    pub generated: bool,
    /// 缺省名写入态（"unknown"）。
    pub default_name: bool,
    /// 平台标识三元组写入态。
    pub platform_written: bool,
    /// 产品双串写入态。
    pub product_written: bool,
    /// 挂接支结果（None=失败投递已发）。
    pub attached: Option<AttachedInfo>,
}

/// 挂接支信息。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AttachedInfo {
    /// 下载回调对已安装（Maps\Download\ 回调对）。
    pub download_callbacks: bool,
}

impl LanSession {
    /// 会话生成体（FUN_6f30e610 最小模型：固定域写 + 门两支）。
    ///
    /// 固定域（无论门结果，生成体先写）：缺省名 "unknown"→+0x22c8、平台标识
    /// {BLIZ, IX86, 0x1b}、产品双串；门（[`LanGate`] 显式输入）：
    /// Attached→挂接三字段+下载回调对；Failed→**FUN_6f2fda50(1,{5},1)**。
    pub fn generate(&mut self, gate: LanGate) -> SessionGenOutcome {
        self.generated = true;
        self.default_name = true;
        self.platform_written = true;
        self.product_written = true;
        match gate {
            LanGate::Attached => {
                self.attached = Some(AttachedInfo {
                    download_callbacks: true,
                });
                SessionGenOutcome::Attached {
                    name: SESSION_DEFAULT_NAME,
                    download_callbacks: true,
                }
            }
            LanGate::Failed => {
                self.attached = None;
                SessionGenOutcome::FailedDelivered(FAILURE_DELIVERY)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 失败支投递载荷钉值：channel 1、payload {5}、落屏 case 0x15（E-0271①
    /// FUN_6f30e610 内 FUN_6f2fda50(1,local_2b8,1) 锚）。
    #[test]
    fn failure_delivery_anchor() {
        assert_eq!(FAILURE_DELIVERY.channel, 1);
        assert_eq!(FAILURE_DELIVERY.payload, [5]);
        assert_eq!(FAILURE_DELIVERY.target_case, 0x15);
    }

    /// 平台标识三元组（0x424c495a='BLIZ'/0x49583836='IX86'/0x1b）。
    #[test]
    fn platform_id_anchors() {
        assert_eq!(PLATFORM_BLIZ, 0x424c_495a);
        assert_eq!(PLATFORM_IX86, 0x4958_3836);
        assert_eq!(PLATFORM_VERSION, 0x1b);
        // 语义序=MSB→LSB（0x424c495a 读作 'BLIZ'——原版 dword 常量同形）。
        assert_eq!(PLATFORM_BLIZ.to_be_bytes(), *b"BLIZ");
        assert_eq!(PLATFORM_IX86.to_be_bytes(), *b"IX86");
    }

    /// 生成体两支：固定域写恒发生；门 Attached→挂接+回调对，Failed→投递 {5}。
    #[test]
    fn generate_two_branches() {
        let mut s = LanSession::default();
        let out = s.generate(LanGate::Failed);
        assert!(s.generated && s.default_name && s.platform_written && s.product_written);
        assert_eq!(
            out,
            SessionGenOutcome::FailedDelivered(FAILURE_DELIVERY),
            "失败支=投递 {{5}}"
        );
        assert!(s.attached.is_none());

        let mut s2 = LanSession::default();
        let out2 = s2.generate(LanGate::Attached);
        assert_eq!(
            out2,
            SessionGenOutcome::Attached {
                name: "unknown",
                download_callbacks: true,
            }
        );
        assert!(s2.attached.is_some_and(|a| a.download_callbacks));
    }

    /// CLoading 槽3 三分支与预算字段常量（E-0271③④——执行面未建模的登记面）。
    #[test]
    fn loading_dispatch_constants() {
        assert_eq!(LOADING_DISPATCH, 0x6f2d_1f00);
        assert_eq!(LOADING_CASE0_INCREMENTAL, 0x6f2d_a460);
        assert_eq!(LOADING_CASE1_BUDGET, 0x6f2d_58b0);
        assert_eq!(LOADING_CASE2_COMPLETE, 0x6f2c_dba0);
        assert_eq!(LOADING_BUDGET_FIELD, 0x1f0);
        assert_eq!(LOADING_BUDGET_LAST_TIME_FIELD, 0x1ec);
    }
}
