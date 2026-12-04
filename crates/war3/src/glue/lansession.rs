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
//! - FUN_6f840080/FUN_6f840010/FUN_6f83fa50 会话挂接三体细面未逐（未决③）
//!   ——outcome 为**显式输入**（[`LanGate`]），不内建判定；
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
pub const PROVIDER_BNET: u32 = 0x424e_4554;
/// `FUN_6f840080` 网络提供器 4CC：本地回环（`'LOOP'`→`0x6f845d60`；E-0323①）。
pub const PROVIDER_LOOP: u32 = 0x4c4f_4f50;
/// `FUN_6f840080` 网络提供器 4CC：局域网 TCP/IP（`'TCPN'`→`0x6f84ab40`；E-0323①）。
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

/// `CGameChatroom` `case 5`（`FUN_6f2dc3e0`）聊天发送回显格式化（E-0323⑤ / E-0125③）。
pub fn format_chat_line(player_name: &str, message: &str) -> String {
    let sender = if player_name.is_empty() {
        "?"
    } else {
        player_name
    };
    format!("|CFFFED312{sender}:|R {message}")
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
// 会话生成体域（最小模型）
// ─────────────────────────

/// 会话生成门读数（**显式输入**——FUN_6f840080 门语义未证〔E-0271 未决③〕，
/// 不内建判定；menuflow 菜单相位无网络栈→Failed 承载声明）。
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
    /// 未证③，不展开）。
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
