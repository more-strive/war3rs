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

/// 档案添加 `FUN_6f2c7060`（Ordinal_506 上限判定：0→POPUP 0x200+FUN_6f29e8f0(0x1c)；
/// 成功→profile 系 FUN_6f214220/…+FUN_6f2ec6b0(1,1)；E-0060/E-0026 互证）。
pub const PROFILE_ADD_HANDLER: u32 = 0x6f2c_7060;
/// 档案删除确认 `FUN_6f2cdf80`（选中档 FUN_6f291d50→POPUP 0x200+Ordinal_578 构串+
/// FUN_6f29e8f0(0xe)）。
pub const PROFILE_DELETE_HANDLER: u32 = 0x6f2c_df80;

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
        "添加档案：Ordinal_506 上限判定→POPUP 0x200+FUN_6f29e8f0(0x1c)；成功→profile 系+FUN_6f2ec6b0(1,1)"),
    fdf(0x08, "DeleteProfileButton", PROFILE_DELETE_HANDLER, Confidence::Definite,
        "删除档案确认：选中档→POPUP 0x200+Ordinal_578 构串+FUN_6f29e8f0(0xe)"),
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
