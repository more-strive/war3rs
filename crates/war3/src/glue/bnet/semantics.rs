//! ChatPanel 67 路深语义名表（E-0118：named/shape 构造器+CHATPANEL_CASE_SEMANTICS+查询——与 cases 并行的语义面）。
// ---------------------------------------------------------------------------
// ChatPanel 67 路深语义名表（E-0118 case 语义摘要逐 case 消费；2026-11-12
// 消费窗线三认领块②）。`CHATPANEL_CASES` 是 case→handler VA 机械表，本表
// 是并行语义表：`name: Some` = 摘要内可证业务名（串锚/原语消费锚直映），
// `name: None` = 形状级（定性=摘要「调」带转录，不冒充实名）。
// ---------------------------------------------------------------------------

/// 一路 ChatPanel case 的深语义。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChatPanelCaseSemantics {
    /// case 号（与 [`CHATPANEL_CASES`] 同号空间）。
    pub case_id: u32,
    /// 业务名（摘要内串锚/实名消费锚可证；不可证=None）。
    pub name: Option<&'static str>,
    /// 形状/语义注记（E-0118 case 语义摘要逐行转录）。
    pub shape: &'static str,
}

const fn named(case_id: u32, name: &'static str, shape: &'static str) -> ChatPanelCaseSemantics {
    ChatPanelCaseSemantics {
        case_id,
        name: Some(name),
        shape,
    }
}

const fn shape(case_id: u32, shape: &'static str) -> ChatPanelCaseSemantics {
    ChatPanelCaseSemantics {
        case_id,
        name: None,
        shape,
    }
}

/// ChatPanel 67 路语义全表（序=case 号升序，与摘要行序一致；每行可追溯到
/// `evidence/summaries/e0118-case-semantics.txt` ChatPanel 节）。
///
/// **E-0246 消费勘正（2026-11-17）**：FUN_6f090b00=按名取串原语（非弹窗
/// 构造）——本表行名/形状串中该函数一律按「取串」读；case 1/2/0xc/0xe
/// 「弹窗+…」标签**证伪**（体内零调用——实为状态写+FUN_6f0b0450 音频族+
/// FUN_6f2ddbd0）；0x2a/0x2d=取串站点钉值（0x40/BNET_NEWS_NEW_ITEM_COUNT、
/// 0x80/BNET_CHAT_INVITE_MESSAGE）。
pub const CHATPANEL_CASE_SEMANTICS: [ChatPanelCaseSemantics; 67] = [
    shape(0x00, "FUN_6f2e3c40 回调族（8 行）"),
    named(0x01, "状态写+音频族", "状态写+FUN_6f0b0450 音频+FUN_6f2ddbd0（E-0246 证伪：体内零取串/零弹窗调用）"),
    named(0x02, "状态写+音频族", "状态写+FUN_6f0b0450 音频+FUN_6f2ddbd0（E-0246 证伪：体内零取串/零弹窗调用）"),
    shape(0x03, "FUN_6f2e3c40 回调族（8 行）"),
    named(0x04, "偏好读+硬件探测弹窗族", "FUN_6f023e00/6f023ed0+FUN_6f025a70 硬件首配播种（E-0161）+弹窗"),
    named(0x07, "偏好读+硬件探测弹窗族", "同 case4 带形（FUN_6f025a70 消费实证）"),
    named(0x08, "GlueData 挂件族", "FUN_6f2c07c0+FUN_6f2c1880+FUN_6f2e3c40"),
    shape(0x0a, "FUN_6f2e8380 回调族（8 行）"),
    shape(0x0b, "FUN_6f2e8380 回调族（8 行）"),
    named(0x0c, "状态写+音频族", "状态写+FUN_6f0b0450 音频+FUN_6f2ddbd0（E-0246 证伪：体内零取串/零弹窗调用）"),
    shape(0x0d, "FUN_6f2ebda0 回调族（8 行）"),
    named(0x0e, "状态写+查名带", "状态写+查名带（E-0246 证伪：体内零取串/零弹窗调用）"),
    shape(0x0f, "FUN_6f2e8380 回调族（15 行）"),
    named(
        0x10,
        "BNET_STATUS_ANONSEARCH_CANCEL",
        "匿名搜索取消（串锚；FUN_6f29c040/6f29c0c0+FUN_6f30d990+FUN_6f791b10）",
    ),
    shape(0x11, "GlueData+FUN_6f2c1e30/6f2c2040 消费带（40 行）"),
    named(
        0x12,
        "列表盒选中项消费",
        "FUN_6f291d50=E-0160 选中项 getter 实消费+FUN_6f0b0450",
    ),
    shape(0x13, "13 行薄体（无外调记录）"),
    named(
        0x14,
        "动态 UI 装入族",
        "FUN_6f0573d0+FUN_6f0909c0（E-0059 工厂链）+FDF 帧创建族+FUN_6f291650",
    ),
    shape(0x15, "FUN_6f291650+FUN_6f2c4150 消费带（20 行）"),
    named(0x16, "动态 UI 装入族", "同 case14 带形+FUN_6f2c12c0+FUN_6f2ec430"),
    shape(0x17, "FUN_6f2c12c0+FUN_6f2c4150 消费带（20 行）"),
    named(0x18, "动态 UI 装入族", "同 case14 带形+FUN_6f2c1880"),
    shape(0x19, "FUN_6f291650+FUN_6f2c1880 消费带（23 行）"),
    named(
        0x1a,
        "私聊/屏蔽命令族",
        "串锚 \"/w %s %s\"+\"/squelch %s\"+\"/unsquelch %s\"（103 行+Ordinal_578 查名）",
    ),
    named(0x1b, "好友添加命令", "串锚 \"/f a %s\"（FUN_6f0aeda0+FUN_6f2e9b90）"),
    shape(0x1c, "FUN_6f2c25b0 消费带（9 行）"),
    shape(0x1d, "FUN_6f2c5b30+FUN_6f2b0270/6f2b3530 消费带（25 行）"),
    named(0x1e, "收尾组合体", "尾调 case0xf/0x1a/0xc 同族+FUN_6f33b500 点击音"),
    named(0x1f, "私聊命令族", "串锚 \"/w %s %s\"（57 行；FUN_6f2c19c0/6f2c19d0+FUN_6f291e20）"),
    named(
        0x20,
        "通道注册族",
        "FUN_6f30eda0 通道消费（E-0109 原语实证）+FUN_6f283a90",
    ),
    named(0x21, "CLAN_RANK_%d", "氏族阶串锚（FUN_6f2e9a90+FUN_6f840f40）"),
    named(
        0x22,
        "BNET_ANON_FIND_TITLE_SCHEDULED",
        "预约游戏搜索（串锚 99 行）+FUN_6f30eda0 通道注册（E-0109 原语消费）",
    ),
    named(0x23, "BNET_STATUS_ANONSEARCH_FOUND", "串锚（67 行；FUN_6f790960/6f790cc0）"),
    named(0x24, "BNET_STATUS_ANONSEARCH_JOINWAIT", "串锚（50 行薄体）"),
    shape(0x25, "FUN_6f2a22d0+FUN_6f2c21b0 消费带（17 行）"),
    shape(0x26, "FUN_6f2a22d0+FUN_6f2c21b0 消费带（17 行）"),
    named(0x27, "好友添加命令", "串锚 \"/f a %s\"（FUN_6f2b0270）"),
    named(0x28, "收尾组合体", "尾调 case1/2/0xc 同族三连"),
    shape(0x29, "FUN_6f2b0810 消费带（13 行）"),
    named(0x2a, "取串+查名带族", "FUN_6f090b00(0x40/BNET_NEWS_NEW_ITEM_COUNT)+FUN_6f28c3a0+SetText（E-0246 §B 钉值）"),
    named(0x2b, "网络注册族", "GlueData+FUN_6f30fa20（net 注册）"),
    shape(0x2c, "FUN_6f29c860/6f2aeaa0/6f2b3530/6f2d6650/6f2e1d50/6f2f10b0 六调带（43 行）"),
    named(0x2d, "取串+音带族", "FUN_6f090b00(0x80/BNET_CHAT_INVITE_MESSAGE)+FUN_6f0b5a40+FUN_6f2c3e70+FUN_6f2eaac0+FUN_6f33bc20（E-0246 §B 钉值）"),
    shape(0x2e, "FUN_6f0b5170+FUN_6f2eaac0 消费带（50 行）"),
    shape(0x2f, "FUN_6f2e9a90 消费带（13 行）"),
    named(0x30, "弹窗+音带族", "同 case2d 带形+FUN_6f2ea160+FUN_6f30d990"),
    named(0x31, "弹窗+音带族", "同 case30 带形（姊妹体）"),
    named(0x32, "网络注册族", "FUN_6f2e9b90+FUN_6f30fa20"),
    named(0x33, "CLAN_RANK_%d", "氏族阶串锚×2（弹窗带 32 行）"),
    named(
        0x34,
        "BNET_ANON_FIND_TITLE_SCHEDULED 搜索带",
        "串锚 +FORFEIT+BNET_STATUS_ANONSEARCH_SEARCH_SCHED（99 行；FUN_6f291f20/6f29bf80/6f29c040/6f29c0c0/6f29c120）",
    ),
    named(
        0x35,
        "BNET_STATUS_ANONSEARCH_FOUND 宿主带",
        "串锚（67 行）+FUN_6f14d670/14d910/14df10=E-0094 消息宿主族交互",
    ),
    named(
        0x36,
        "BNET_STATUS_ANONSEARCH_JOINWAIT 宿主带",
        "串锚（50 行）+FUN_6f30eda0 通道+FUN_6f2eeac0",
    ),
    shape(0x37, "GlueData+FUN_6f2dd1d0+FUN_6f30e9c0/6f30ecd0 网络带（56 行弹窗）"),
    named(0x38, "网络注册族", "FUN_6f29c4e0+FUN_6f2b10a0+GlueData+FUN_6f30fa20"),
    named(0x39, "弹窗+连接门族", "FUN_6f29c4e0+FUN_6f2b45e0+FUN_6f2eeac0+FUN_6f30fa20（弹窗）"),
    shape(0x3a, "FUN_6f09ca50 帧带（17 行）"),
    named(0x3b, "子帧追加带", "FUN_6f098390=AddChild（E-0017）+FUN_6f0984e0/6f098780/6f09c840（50 行）"),
    named(0x3c, "CControlSet 挂接体", "FUN_6f7c0e00=E-0070 ③定名（42 行）"),
    named(0x3d, "装配带", "FUN_6f09d2b0+FUN_6f0bd750=E-0140 装配体消费（30 行）"),
    shape(0x3e, "偏好/查询带：FUN_6f021fb0/6f022010/6f022250/6f04efb0/6f18b030/6f18b1a0（26 行）"),
    shape(0x3f, "FUN_6f2b4b40→FUN_6f2e3d90 转发（8 行）"),
    named(0x40, "CControlSet 挂接体", "FUN_6f7c0e00（同 case3c）"),
    named(0x41, "CControlSet 挂接体", "FUN_6f7c0e00（同 case3c）"),
    named(0x42, "定时器布防族", "FUN_6f2e9660+FUN_6f7c0480 布防原语（E-0162）+FUN_6f771125"),
    shape(0x43, "FUN_6f09ca50 帧带（同 case3a）"),
    named(0x44, "CControlSet 挂接体", "FUN_6f7c0e00（同 case3c）"),
    named(0x45, "定时器布防族", "同 case42 带形（姊妹体）"),
];

/// 按号查 ChatPanel 深语义行。
pub fn chatpanel_case_semantics(case_id: u32) -> Option<&'static ChatPanelCaseSemantics> {
    CHATPANEL_CASE_SEMANTICS
        .iter()
        .find(|c| c.case_id == case_id)
}
