//! 单人菜单 case 域（E-0148：27 case+模式选择/布防写点/档案管理 handler）。
use super::*;

/// CSinglePlayerMenu 槽3（事件分发器）体 VA（E-0064 e64b）。
pub const DISPATCH_SINGLE_PLAYER: u32 = 0x6f2d_2a80;

/// 五模式入口 `FUN_6f2e4580(模式id)`：子屏清 FUN_6f2b3160 + `this+0x2c0=id` +
/// `this+0x2c4` 门 + 音频 tag0x11 + `FUN_6f2ec6b0(0,0)`——**与 E-0064 槽30 全局
/// 入场 id 表为两套独立编号（本屏内部模式 id）**（E-0122 事实②）。
pub const FN_MODE_SELECT: u32 = 0x6f2e_4580;
/// 模式 id 存放字段（`this+0x2c0`）。
pub const MODE_ID_FIELD: u32 = 0x2c0;
/// 模式门字段（`this+0x2c4`；case0x5 门控 `==0 → FUN_6f2ec620(1)`）。
pub const MODE_GATE_FIELD: u32 = 0x2c4;

/// 模式应用/入场分流 `FUN_6f2ec620`（E-0064 槽30「分流」体级定案，E-0122 事实③）：
/// param≠`this+0x2c4` → FUN_6f2b3160 清屏；param≠0 → FUN_6f2af430(1,0) 入场；
/// param==0 → 音频 tag0x10。
pub const FN_MODE_APPLY: u32 = 0x6f2e_c620;
/// 模式通知 `FUN_6f2ec6b0`（(0,0) 模式选择路 / (1,1) 档案添加成功路）。
pub const FN_MODE_NOTIFY: u32 = 0x6f2e_c6b0;

/// 五模式按钮→内部模式 id（E-0122 事实②；Cancel 携 id 2 且先发点击音）。
pub const MODE_IDS: [(u32, u32, &str); 6] = [
    (0x00, 7, "CampaignButton"),
    (0x01, 0xe, "LoadSavedButton"),
    (0x02, 0xd, "ViewReplayButton"),
    (0x03, 5, "SkirmishButton"),
    (0x04, 6, "CustomCampaignButton"),
    (0x06, 2, "CancelButton"),
];

/// case0x9 与 case0xd 共块对（LAB_6f2d2dec；可见位测 FUN_6f0be360(1)→FUN_6f2ec620(0)）。
pub const SHARED_BLOCK_SELECT: (u32, u32) = (0x09, 0x0d);

/// SP 退场路 case 号（0x1a：离场旗标 `_DAT_6fb662e8|=1` + `SetScreen([esi+0x2c0])`
/// ——分发体内联调用，CALLERS host 0x6f2d2a80 同址行 call_va 0x6f2d2aab，E-0063；
/// 字段驱动 SetScreen 目标=模式 id（[`MODE_IDS`] 值即屏枚举）。
pub const SP_EXIT_CASE: u32 = 0x1a;

/// case0x15 handler 体 VA（FUN_6f2c8e30：隐藏 this+0x2b8 对象（vt+0xd0）→
/// `FUN_6f2e9660(2,0,0,0)` 查层 2 时长→`FUN_6f7c0480(d,0x1a,this,0)`——
/// **0x1a 布防站一**；E-0270 事实③）。
pub const SP_ARM_015_HANDLER: u32 = 0x6f2c_8e30;
/// case0x16 handler 体 VA（FUN_6f2c8d60：隐藏 +0x2b8 与 +0x290 双对象后同式
/// 布防 0x1a——**0x1a 布防站二/入场直达承载**；E-0270 事实③）。
pub const SP_ARM_016_HANDLER: u32 = 0x6f2c_8d60;
/// case0x14 handler 体 VA（FUN_6f2d94a0：退场侧——隐藏 +0x290+
/// `FUN_6f2e9660(3,0,0,0)`→布防 tag 0x1b〔屏重载〕；E-0270 事实③）。
pub const SP_ARM_014_HANDLER: u32 = 0x6f2d_94a0;

/// 档案添加 `FUN_6f2c7060`（`Ordinal_506(新名)==0`→取串 0x200+FUN_6f29e8f0(0x1c)；
/// 成功→profile 系 FUN_6f214220/…+FUN_6f2ec6b0(1,1)；E-0060/E-0026 互证）。
pub const PROFILE_ADD_HANDLER: u32 = 0x6f2c_7060;
/// 档案删除确认 `FUN_6f2cdf80`（选中档 FUN_6f291d50→取串 0x200+Ordinal_578 构串+
/// FUN_6f29e8f0(0xe)）。
pub const PROFILE_DELETE_HANDLER: u32 = 0x6f2c_df80;

// ---------------------------------------------------------------------------
// 档案族体级参数（E-0122 事实④＋E-0273 事实⑤；体反编译在档
// `evidence/raw/out-20261111084415-e121a-spcases-376d.json`）
// ---------------------------------------------------------------------------

/// 弹窗显示编排实参（`FUN_6f29e8f0(kind 令牌 p1, callback p2, p3, p4, p5)`；
/// E-0246 事实② 定谳：p1＝单例 `[0x5d]` 回投令牌、p2＝回投目标（本族恒屏 4 自身）、
/// p3＝`FUN_6f29c500` 模板选择 {0,1,2,3}、p4→单例 `[0x61]`、p5≠0→`FUN_6f30ecd0`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PopupArgs {
    /// p1：回投令牌（关闭后回投屏槽3 的 case 号）。
    pub kind: u32,
    /// p3：`FUN_6f29c500` 模板选择（0/1/2/3；2＝question）。
    pub mode: u32,
    /// p4：单例 `[0x61]` 写值。
    pub p4: u32,
    /// p5：非 0 → 尾调 `FUN_6f30ecd0`。
    pub p5: u32,
}

/// Add 空名弹窗：`FUN_6f29e8f0(0x1c,this,0,4,1)`（`0x6f2c7060` 空名支；体级在档）。
pub const PROFILE_ADD_POPUP: PopupArgs = PopupArgs {
    kind: 0x1c,
    mode: 0,
    p4: 4,
    p5: 1,
};
/// Delete 确认弹窗：`FUN_6f29e8f0(0xe,this,2,4,1)`（`0x6f2cdf80`；p3=2＝question 模板
/// ——E-0273 事实⑤ 读法，模板值域 {0,1,2,3} 见 E-0246 事实②）。
pub const PROFILE_DELETE_POPUP: PopupArgs = PopupArgs {
    kind: 0xe,
    mode: 2,
    p4: 4,
    p5: 1,
};

/// 两站取串缓冲容量 `FUN_6f090b00(0x200)`（E-0246 事实① 定谳=按名取串原语，
/// 参数＝缓冲容量非窗型；本地化键未取证——E-0246 未决③ 沿留）。
pub const PROFILE_STRING_BUFFER_SIZE: u32 = 0x200;

/// 新名读取 `FUN_6f0aedf0`（E-0273 事实⑤ 记「新名域」；体级未取证——屏 4 语境下
/// 与 `case0xb` 存在性门同源，见 `docs/evidence/e0122.md` 事实⑤）。
pub const FN_PROFILE_NEW_NAME: u32 = 0x6f0a_edf0;
/// 档案存在性判定 `FUN_6f222d20(name)`：返回 0＝不存在（`0x6f2c7060` 建档支门）。
pub const FN_PROFILE_EXISTS: u32 = 0x6f22_2d20;
/// 选中档获取 `FUN_6f291d50`（Delete 与三装备链共用；返回 0＝无选中）。
pub const FN_PROFILE_SELECTED_ROW: u32 = 0x6f29_1d50;
/// 档名在行对象内的偏移（`FUN_6f2cdf80` 的 `Ordinal_578(...,row+8)`）。
pub const PROFILE_ROW_NAME_OFFSET: u32 = 0x8;

/// Add 建档成功支的 profile 系调用序（E-0273 事实⑤；SP4ROWS-EV 勘误② 订正
/// `FUN_6f229930(name,0)`＝**按名选当前档**〔flag=0 不建〕非「清域」；链序
/// `FUN_6f209e60`(盘面新建＋追加)→`FUN_6f229930`(选当前)→`FUN_6f2de470`(行
/// 生成)→`FUN_6f2f0f60`(刷新批站)，E-0122 增补事实⑧⑪⑬＋raw 体级复读）。
pub const PROFILE_ADD_CHAIN: [u32; 5] = [
    0x6f21_4220, // FUN_6f214220(name)   档案集合单例（勘误①＝惰性取，无视实参）
    0x6f20_9e60, // FUN_6f209e60(name)   盘面新建＋单例追加
    0x6f22_9930, // FUN_6f229930(name,0) 按名选当前档（勘误②）
    0x6f2d_e470, // FUN_6f2de470         行生成
    0x6f2f_0f60, // FUN_6f2f0f60         刷新批站（vt+0x10c ×8）
];
/// Add 成功支的 `FUN_6f2ec6b0(1,1)` 模式通知实参（E-0122 事实④）。
pub const PROFILE_ADD_MODE_NOTIFY: (u32, u32) = (1, 1);
/// Add 成功支的 `AddProfileButton` 使能写实参（`(**[this+0x284]+0x10c)(0)`——E-0122 事实④
/// 只给实参 `0`；**`0` 的语义（禁用/使能）未取证**，仅以同族 `FUN_6f2dd2c0`
/// 「存在→0／不存在→1」为**类比参照**，不作定谳；消费面按实参原样承载。
pub const PROFILE_ADD_BUTTON_ENABLE_WRITE: u32 = 0;
/// `AddProfileButton` 字段（E-0166 事实② 槽55 三元组）。
pub const PROFILE_ADD_BUTTON_FIELD: u32 = 0x284;

// ---------------------------------------------------------------------------
// 档案板行生成/刷新批站（E-0122 增补〔SP4ROWS-EV〕事实⑩⑪⑬；摘要
// evidence/summaries/e0122b-sp4rows-ev.txt §F1/F4b；SP4ROWS-W 消费刀 2026-12-10）
// ---------------------------------------------------------------------------

/// 行生成 `FUN_6f2de470`（事实⑪ 体级全解）：slot94 全清→清 `+0x2b4` 标题→
/// 逐行 `[List vt+0x164](item,−1)` 尾追加→`i==0 ∨ Storm!509(entry,当前)==0`→
/// 标题＝entry＋`[List vt+0x14c](i,0)`（首行先选、当前档匹配项后覆盖）。
pub const PROFILE_ROW_REBUILD: u32 = 0x6f2d_e470;
/// 刷新批站 `FUN_6f2f0f60`（事实⑬）：`FUN_6f214220→FUN_6f20d830`＝[单例+4]
/// （行计数）>0 setg→8 站 `vt+0x10c`（勘误③＝焦点位传播器 slot67；实参原样
/// 承载不派生显隐）。
pub const PROFILE_REFRESH_BATCH: u32 = 0x6f2f_0f60;
/// `vt+0x10c` 批站 8 站字段表（事实⑬＝摘要 F1 汇编恰 8 站：
/// `{+0x28c,+0x288,+0x2b0,+0x294,+0x298,+0x29c,+0x2a4,+0x2ac}`）。
pub const PROFILE_BATCH_FOCUS_FIELDS: [u32; 8] =
    [0x28c, 0x288, 0x2b0, 0x294, 0x298, 0x29c, 0x2a4, 0x2ac];
/// `ProfileNameText` 字段（事实⑩ 绑定表 `+0x2b4`＝`FUN_6f09ef40` 直查帧）。
pub const PROFILE_NAME_TEXT_FIELD: u32 = 0x2b4;
/// `ProfilePanel` 字段（事实⑩ 绑定表 `+0x278`）。
pub const PROFILE_PANEL_FIELD: u32 = 0x278;
/// 运行期工厂列表帧字段（事实⑩ `+0x280`＝`FUN_6f0909c0("ListBoxWar3",
/// ProfileListContainer,0,0,0)` 创建——war3.mpq 基版 FDF 无 LISTBOX 帧）。
pub const PROFILE_LIST_FIELD: u32 = 0x280;

// ---------------------------------------------------------------------------
// `NewProfileEditBox` 槽 55 初始化两写站＋三事件注册站（E-0166 事实② 门结构；
// 原始汇编 `0x6f2bfb54..0x6f2bfb91`
// `evidence/raw/out-20261112014252-e166a-bind55-fields-253c.json`）
// ---------------------------------------------------------------------------

/// `FUN_6f0b0130`（`(editbox, 0xa, this, 1)`）——编辑框事件注册站一（语义未取证）。
pub const FN_EDITBOX_BIND_A: u32 = 0x6f0b_0130;
/// `FUN_6f0b0170`（`(editbox, 0x6, this, 1)`）——编辑框事件注册站二（语义未取证）。
pub const FN_EDITBOX_BIND_B: u32 = 0x6f0b_0170;
/// `FUN_6f0b01b0`（`(editbox, 0xb, this, 1)`）——编辑框事件注册站三（语义未取证）。
pub const FN_EDITBOX_BIND_C: u32 = 0x6f0b_01b0;
/// 三注册站实参（函数 VA, 事件号）——逐字节照录；各站语义待证（E-0122 未决面）。
pub const PROFILE_EDIT_EVENT_BINDS: [(u32, u32); 3] = [
    (FN_EDITBOX_BIND_A, 0x0a),
    (FN_EDITBOX_BIND_B, 0x06),
    (FN_EDITBOX_BIND_C, 0x0b),
];
/// `SetMaxChars` 实参：`FUN_6f0b05f0(0xf)`＝15（E-0315 事实⑤ `+0x1f0`）。
pub const PROFILE_EDIT_MAX_CHARS: usize = 0xf;
/// `SetText` 实参：`FUN_6f0b0450(&DAT_6f950d90, 1)`——`0x6f950d90`＝空串常量
/// （E-0008⑥），即初始文本＝空串。
pub const PROFILE_EDIT_INITIAL_TEXT: &str = "";
/// `[editbox+0x204] = 0` 写站（`0x6f2bfb91`；该字段语义未取证——ctor 与 FDF 属性面
/// 均无此偏移写方，显式保留）。
pub const PROFILE_EDIT_FIELD_204_VALUE: u32 = 0;
/// `FUN_6f0b05f0`（SetMaxChars）VA。
pub const FN_EDITBOX_SET_MAX_CHARS: u32 = 0x6f0b_05f0;
/// `FUN_6f0b0450`（SetText）VA。
pub const FN_EDITBOX_SET_TEXT: u32 = 0x6f0b_0450;

/// CSinglePlayerMenu 槽3 27 case 全表（0x0..0x1c 缺 0xf/0x13；E-0122 摘要逐行转录。
/// 口径澄清：摘要行 `case 15/19` 为十六进制 0x15/0x19；详情档「无 15/19」为十进制
/// 口径=缺 0xf/0x13——与 E-0102 Known 集一致）。
pub const SINGLE_PLAYER_MENU_CASES: [CaseEntry; 27] = [
    fdf(0x00, "CampaignButton", FN_MODE_SELECT, Confidence::Definite,
        "模式选择 id=0x7（Campaign）：子屏清+this+0x2c0=id+音频 tag0x11+FUN_6f2ec6b0(0,0)"),
    fdf(0x01, "LoadSavedButton", FN_MODE_SELECT, Confidence::Definite,
        "模式选择 id=0xe（LoadSaved）"),
    fdf(0x02, "ViewReplayButton", FN_MODE_SELECT, Confidence::Definite,
        "模式选择 id=0xd（ViewReplay）"),
    fdf(0x03, "SkirmishButton", FN_MODE_SELECT, Confidence::Definite,
        "模式选择 id=0x5（Skirmish）"),
    fdf(0x04, "CustomCampaignButton", FN_MODE_SELECT, Confidence::Definite,
        "模式选择 id=0x6（CustomCampaign）"),
    nonfdf(0x05, 0, Confidence::Definite,
        "inline 门控：this+0x2c4==0 → FUN_6f2ec620(1)；否则落 case 9"),
    fdf(0x06, "CancelButton", FN_CLICK_SOUND, Confidence::Definite,
        "点击音（E-0029 锚）+FUN_6f2e4580(2)（Cancel 携 id 0x2）"),
    fdf(0x07, "AddProfileButton", PROFILE_ADD_HANDLER, Confidence::Definite,
        "添加档案：新名长度==0→取串 0x200+FUN_6f29e8f0(0x1c)；名已存在→全落空；否则档案链+FUN_6f2ec6b0(1,1)"),
    fdf(0x08, "DeleteProfileButton", PROFILE_DELETE_HANDLER, Confidence::Definite,
        "删除档案确认：选中档为空→全落空；否则取串 0x200+Ordinal_578 构串+FUN_6f29e8f0(0xe,this,2,4,1)"),
    fdf(0x09, "SelectProfileButton", 0x6f2d_b400, Confidence::Definite,
        "与 case 0xd 共块（LAB_6f2d2dec）：可见位测 FUN_6f0be360(1)→FUN_6f2ec620(0)（模式回退）"),
    nonfdf(0x0a, FN_CLICK_SOUND, Confidence::Definite,
        "点击音+FUN_6f2c7060 成功→FUN_6f2ec620(0)（继续战役进度路，E-0064 槽30 锚）"),
    nonfdf(0x0b, 0x6f2d_d2c0, Confidence::Definite,
        "Skirmish 装备链（FUN_6f214220/6f222d80+FUN_6f0aedf0）"),
    nonfdf(0x0c, 0x6f2d_c060, Confidence::Definite,
        "ViewReplay 装备链（FUN_6f214220/229930/291d50+FUN_6f2e8d20）"),
    nonfdf(0x0d, 0x6f2d_b400, Confidence::Definite,
        "与 case 9 共块（case 0x5 条件 goto 同点）"),
    nonfdf(0x0e, 0x6f2c_df10, Confidence::Definite,
        "LoadSaved 装载链（FUN_6f20d830/6f20fc20/6f214220——E-0064 槽30 锚+FUN_6f291d50+FUN_6f2dd2c0+FUN_6f2de470+FUN_6f2ec6b0）"),
    nonfdf(0x10, 0x6f2a_f430, Confidence::Definite,
        "入场 thunk 变体 0（FUN_6f2af430(0,0)+vt+0xd0(this+0x278)）"),
    nonfdf(0x11, 0x6f2a_f430, Confidence::Definite,
        "入场 thunk 变体 1（FUN_6f2af430(0,1)）"),
    nonfdf(0x12, 0x6f09_ca50, Confidence::Definite,
        "焦点音频族：FUN_6f09ca50+vt+0xd4(this+0x278)+FUN_6f09cca0(1,0,0)+音频 tag0x1b"),
    nonfdf(0x14, 0x6f2d_94a0, Confidence::Definite,
        "入场 thunk 族（FUN_6f2e9660）"),
    nonfdf(0x15, 0x6f2c_8e30, Confidence::Definite,
        "入场 thunk 族"),
    nonfdf(0x16, 0x6f2c_8d60, Confidence::Definite,
        "入场 thunk 族"),
    nonfdf(0x17, 0x6f09_ca50, Confidence::Definite,
        "音频应用：FUN_6f09ca50+vt+0xd4(this+0x290)+偏好读+音频 tag0x1b"),
    nonfdf(0x18, 0x6f09_ca50, Confidence::Definite,
        "音频应用（同 0x17，this+0x2b8 对象）"),
    nonfdf(0x19, 0x6f09_ca50, Confidence::Definite,
        "音频应用双发：双 FUN_6f09ca50+两对象 vt+0xd4+双音频 tag0x1b"),
    nonfdf(0x1a, FN_SETSCREEN, Confidence::Definite,
        "离场旗标 _DAT_6fb662e8|=1 + SetScreen——E-0120 Options case20/22 同一全局（跨屏统一退出门控）"),
    nonfdf(0x1b, 0x6f2b_4700, Confidence::Definite,
        "屏重载（FUN_6f09c700 FDF 基 loader 递归+FUN_6f7c0e00）——profile 变更后重建"),
    nonfdf(0x1c, 0x6f09_cca0, Confidence::Definite,
        "焦点音频族（FUN_6f09cca0(1,0,0)；E-0064 Skirmish 节流同族）"),
];

/// 按 case 号查 SinglePlayerMenu 表项。
pub fn single_player_case(code: u32) -> Option<CaseEntry> {
    SINGLE_PLAYER_MENU_CASES
        .iter()
        .copied()
        .find(|c| c.code == code)
}

// ---------------------------------------------------------------------------
// 对战与战役四屏槽3 51 case（E-0123；主契约 e0123.md + 摘要
// evidence/summaries/e0123-four-screens.txt；屏级语义第四~七屏）
// ---------------------------------------------------------------------------
