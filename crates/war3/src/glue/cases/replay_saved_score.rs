//! ViewReplay/LoadSaved/ScoreScreen/Title 四屏 case 域（E-0126+E-0162 Title 事件面）。
use super::*;

/// ViewReplay 槽3（事件分发器）体 VA（=events.rs 屏 13 slot3_va）。
pub const DISPATCH_VIEW_REPLAY: u32 = 0x6f2d_30e0;
/// LoadSaved 槽3 体 VA（=events.rs 屏 14 slot3_va）。
pub const DISPATCH_LOAD_SAVED: u32 = 0x6f2d_1d80;
/// ScoreScreen 槽3 体 VA（=events.rs 屏 12 slot3_va）。
pub const DISPATCH_SCORE_SCREEN: u32 = 0x6f2d_2950;
/// Title 槽3 体 VA（=events.rs 屏 0 slot3_va；57 槽族槽3 基线体——**无
/// switch**，E-0102 未决②闭合）。
pub const DISPATCH_TITLE: u32 = 0x6f2d_30c0;

/// 游戏模式全局 `DAT_6fb69028` 第四写点族（E-0126 事实①；E-0123
/// [`GAME_MODE_WRITE_POINTS`] 三值 {2,7,4} 之外）。VR case6/LS case5=4
/// （与 CustomCampaign case5 同值同形——回放/读档退场路复用 4 值）；
/// SS 行为 case0xd 收敛退场族 FUN_6f2e2790 写 **0x11**（首个带 guard 的
/// 写点：重入门门 `DAT_6fb69028 != 0x11`+读 `(mode!=7)` 分流；与 CGlueMgr
/// 构造期两成员 0x11 初值惯例同值〔E-0004〕，成员与全局是否同址未证记档）。
/// Title/SS 分发器本体不写（探针断言）。
pub const GAME_MODE_WRITE_POINTS_E0126: [(&str, u32, u32); 3] = [
    ("ViewReplay", 0x06, 4),
    ("LoadSaved", 0x05, 4),
    ("ScoreScreenExit", 0x0d, 0x11),
];
/// SS 退场族重入门 guard 值（`DAT_6fb69028 != 0x11`）——空闲/退出哨兵。
pub const GAME_MODE_SENTINEL_IDLE: u32 = 0x11;
/// SS 退场族体（事实①③）：guard → FUN_6f76ecd0 音频停+旗|=1+FUN_6f2dea40+
/// FUN_6f2c0920((mode!=7))+FUN_6f2c2d10 三层精灵重建+**SetScreen**+
/// FUN_6f0ca020(0) vt+0xd4+`DAT_6fb69028=0x11`+FUN_6f023e00+FUN_6f023310(0xc,2)。
pub const FN_SS_EXIT_FAMILY: u32 = 0x6f2e_2790;

/// 弹窗确认路孪生对（事实⑦：VR case4 ≡ LS case3，函数 token 多重集全等，
/// 探针断言剔自身名）。注销+`param+0x14` 分支 {==1 且 this[3]==0x200→
/// FUN_6f1bb0f0+FUN_6f22fb40+FUN_6f283320(0x200 联机 GameSetup 形)；
/// ==1 其他→弹窗 0x20+FUN_6f283320(9 参)；else→弹窗 0x100+FUN_6f29e8f0+
/// FUN_6f30d6f0+FUN_6f7c0e00(3)}。
pub const TWIN_POPUP_CONFIRM_VR_LS: (u32, u32) = (0x6f2c_c180, 0x6f2c_b820);
/// 弹窗路孪生对（事实⑦：VR case5 ≡ LS case4）：注销(0)/(1)+
/// `param+0x14`∈{0/5→弹窗 0x100；1→FUN_6f30eda0+FUN_6f30f960；else→弹窗+
/// FUN_6f7c0e00(3)}。
pub const TWIN_POPUP_RESULT_VR_LS: (u32, u32) = (0x6f2d_3e60, 0x6f2d_3b90);

/// VR Cancel 直切族（事实③：E-0121 延迟切屏 write/read 机制**不在四屏**；
/// 参数 4=E-0064 槽21 N 表 ViewReplay 同值→SinglePlayer 族目标）。
pub const FN_CANCEL_SWITCH_VR: u32 = 0x6f2e_4650;
/// LS Cancel 直切族（槽21 N 表 LoadSaved 同值参数 4）。
pub const FN_CANCEL_SWITCH_LS: u32 = 0x6f2e_4290;
/// 直切目标屏号（两 Cancel 同参 4=SinglePlayerMenu）。
pub const CANCEL_SWITCH_TARGET_SCREEN: u32 = 4;

/// 槽30 入场 id（E-0064 表：ViewReplay=9/LoadSaved=8）。
pub const SLOT30_ENTRY_ID_VIEW_REPLAY: u32 = 9;
pub const SLOT30_ENTRY_ID_LOAD_SAVED: u32 = 8;
/// 入场 thunk 目标（VR case8 携 id **10**/LS case7 携 id **9**——自屏槽30
/// 入场 id 的 +1；id+1 业务语义=E-0126 未决⑦）。
pub const FN_ENTRY_THUNK_E0126: u32 = 0x6f2e_9660;

/// CSaveGame 主 vtable VA（E-0076；事实⑥ LS case0 装载失败路的消费锚）。
pub const CSAVEGAME_VTABLE_VA: u32 = 0x6f96_5c60;
/// CSaveGame 槽75 虚槽偏移（vt+0x12c；主表 0x6f965c60+300 零桥活档直读定案）。
pub const CSAVEGAME_SLOT75_OFFSET: u32 = 0x12c;
/// 槽75 IdReg 注册体（FUN_6f1c44f0：FUN_6f04d150(1,s___AUIdReg___,0xfffffffe)
/// 入列三槽 {ptr,cap,ptr}）。
pub const FN_IDREG_REGISTER: u32 = 0x6f1c_44f0;

/// SS tab 点击音（case0..4 首调；FUN_6f33b500=0x6f33b500 是另一体——E-0158
/// FN_CLICK_SOUND，勿混）。
pub const FN_SS_TAB_SOUND: u32 = 0x6f33_bc20;
/// SS tab 切换体（事实⑨）：旧 tab(<4) vt+0xd4 隐/新 tab vt+0xd0 显
/// （`ScoreScreenTabButton%d`/`ScoreScreenTabText%d`）+FUN_6f0bd8a0 槽位装配+
/// 诊断串 `Glue/CScoreScreen.cpp:0x854`+列头重建循环+`this+0x188=param`+
/// 排序重放（`[0x18c]==0`→FUN_6f2ed400 else FUN_6f2ecd30）+尾派发四体
/// {0:FUN_6f2b5d60,1:FUN_6f2b6350,2:FUN_6f2b52a0,3:FUN_6f2b6020}（未决②）。
pub const FN_SS_TAB_SWITCH: u32 = 0x6f2e_7ed0;
/// SS 列点击音（case5..9/0xa 首调）。
pub const FN_SS_COLUMN_SOUND: u32 = 0x6f33_b410;
/// SS 列排序体（事实⑨）：0x20 选中列翻转+`*(this+0x198+tab*4)`=排序键+
/// 按 tab 取键四体+逐玩家（`this+0x184`）行装配+Ordinal_403 释放——
/// **E-0102 未决⑤在此闭合：列头数第二界=5，Overview=4 列/其余 tab=5 列
/// 由 `(param!=0)+4` 定档**（经 [`SS_COLUMN_HEADER_FORMAT`] 首 %d 灌入——
/// 活档字面量实名，摘要模板写法 `ScoreScreen{(param!=0)+4}ColumnHeader%d`
/// 为组合形记法）。
pub const FN_SS_COLUMN_SORT: u32 = 0x6f2e_cd30;
/// 列头名格式串（活档 NUL 终止单命中；首 %d=(param!=0)+4 即 4/5 定档）。
pub const SS_COLUMN_HEADER_FORMAT: &str = "ScoreScreen%dColumnHeader%d";
/// Overview tab 列头数（4 列）。
pub const SS_COLUMN_COUNT_OVERVIEW: u32 = 4;
/// 其余 tab 列头数（5 列）。
pub const SS_COLUMN_COUNT_OTHER: u32 = 5;
/// 锦标赛列替换字面量（`param==0 && col==3 && *(DAT_6fbe4238+0x3d8)!=0` 时
/// 替换 Overview 第 3 列头名）。
pub const SS_TOURNAMENT_COLUMN_LITERAL: &str = "OVERVIEW_COLUMN3_TOURNAMENT";
/// SS case0xb 通知/计时族体（0.15f+0xc；E-0125 case2 FUN_6f7c04xx 同族）。
pub const FN_SS_NOTIFY_TIMER: u32 = 0x6f7c_0480;
/// 0.15f IEEE-754 位型（case0xb 首实参字面量 0x3e19999a）。
pub const SS_NOTIFY_INTERVAL_F32_BITS: u32 = 0x3e19_999a;
/// SS case0xc 六子帧组隐藏 wrapper 内层（`this[0x68]` 门+六路
/// `this+0x5c..+0x62` vt+0x10c 使能+vt+0xd4 隐；param=0 反路对称）。
pub const FN_SS_SIXFRAME_TOGGLE: u32 = 0x6f2e_9800;
/// SS case0xd 退场/再战路体（DAT_6fbe4238 门两路——==0 直退；非 0
/// **旗 `&=0xfffffffe` 清位**→FUN_6f1c2330 判→旗|=1 回置+FUN_6f1c1cb0(1,0)；
/// 两路收敛 [`FN_SS_EXIT_FAMILY`]。系列首见清位重置回置形，事实②）。
pub const FN_SS_EXIT_ROUTE: u32 = 0x6f2c_6d60;
/// SS 槽21（ESC/取消）体：门 `(*(this+0x288)+0xb0)&3` 且事件+0x10∈
/// {0x200,0x201}→FUN_6f33b500 点击音+FUN_6f2c6d60（=case0xd 同体，
/// E-0064 事实③对合）。
pub const SLOT21_SCORE_SCREEN: u32 = 0x6f2d_7970;
/// SS case0xe 拆除族体：空谓词+FUN_6f31f1d0+FUN_6f2e13b0×`this+0x184`
/// 玩家数+FUN_6f2e9e70（四内层=E-0194 事实②，见 [`SS_TEARDOWN_MAIN`] 族）。
pub const FN_SS_TEARDOWN: u32 = 0x6f2e_f090;

// —— SS case0xe 拆除族四内层 + 触发源（E-0194 事实①②；E-0126 未决③④、
//    E-0060 未决④余半 收口）——
/// 拆除族·当前面板空谓词（66B）：`return DAT_6fbe61ec == 0`。
pub const SS_TEARDOWN_EMPTY_PRED: u32 = 0x6f33_e1b0;
pub const SS_TEARDOWN_EMPTY_PRED_BYTES: u32 = 66;
/// 拆除族·当前对象切换器（188B）：`in_ECX != DAT_6fbe61ec` → 写全局 +
/// `FUN_6f3350c0`/`FUN_6f3c0880` 刷新对。
pub const SS_TEARDOWN_SWITCHER: u32 = 0x6f31_f1d0;
pub const SS_TEARDOWN_SWITCHER_BYTES: u32 = 188;
/// 拆除族·逐玩家清理（297B）：`FUN_6f2c1740(p)` → `this+0x20c` 表逐项
/// `vt+0xf4` → `FUN_6f31f0d0(0)`/`FUN_6f12fa70`；调用方按 `this+0x184`
/// 玩家数循环。
pub const SS_TEARDOWN_PLAYER_CLEAN: u32 = 0x6f2e_13b0;
pub const SS_TEARDOWN_PLAYER_CLEAN_BYTES: u32 = 297;
pub const SS_TEARDOWN_PLAYER_TABLE_OFF: u32 = 0x20c;
pub const SS_TEARDOWN_PLAYER_VT_OFF: u32 = 0xf4;
pub const SS_TEARDOWN_PLAYER_COUNT_OFF: u32 = 0x184;
/// 拆除族·拆除主（964B）：空谓词门 + `FUN_6f0be5a0(1,0/1/2)` 三位清 +
/// 版本化名解析对 `FUN_6f324ad0` + `FUN_6f0a62a0`。
pub const SS_TEARDOWN_MAIN: u32 = 0x6f2e_9e70;
pub const SS_TEARDOWN_MAIN_BYTES: u32 = 964;
/// TeamColor 面板当前对象全局（空谓词与切换器共用）。
pub const TEAM_COLOR_CURRENT_VA: u32 = 0x6fbe_61ec;
/// case0xe 触发源（E-0194 事实①）：`ScoreScreenTeamColorButton`
/// （名串 0x6f985afc）→ 槽55 direct 事件 0xe → 字段 `+0x27c`；FDF
/// `GLUEBUTTON` depth3。名/事件/字段与 [`super::super::fdf::slot55`]
/// SCORE_SCREEN_TABLE 同值（测试跨表断言）。
pub const SS_TEAM_COLOR_BUTTON: &str = "ScoreScreenTeamColorButton";
pub const SS_TEAM_COLOR_BUTTON_NAME_VA: u32 = 0x6f98_5afc;
pub const SS_TEAM_COLOR_FIELD: u32 = 0x27c;
pub const SS_TEAM_COLOR_EVENT: u32 = 0x0e;
pub const SS_TEAM_COLOR_DIRECT_KEY: u32 = 0x4009_0064;
/// 玩家行上限（E-0194 事实③；12=玩家行，E-0061 已坐实）。
pub const SS_PLAYER_ROW_LIMIT: u32 = 12;

// —— E-0294 事实②③（2026-11-25 字体线消费刀·纯消费零新 job）：SS 站带
//    装配环（FUN_6f2b52a0 八站静态形＝站带字体+金白颜色装配）+ 站体产串链
//    （FUN_6f2efb20→FUN_6f2a2540 换行格式化→测宽→截断+省略号）。——

/// 站带装配环体（e0294 事实②：`FUN_6f2b52a0`＝CScoreScreen 站带字体+颜色
/// 装配环；＝font::face_load `CONTROL_INSTALL_RING_FN` 同体，callers=
/// {`FN_SS_TAB_SWITCH` tab 体, `SS_STATION_BODY_FN` 站体}）。
pub const SS_STATION_RING_FN: u32 = 0x6f2b_52a0;
/// 环体范围（`[0x6f2b52a0,+0x538)`＝1336B/32 块）。
pub const SS_RING_BODY_SPAN: u32 = 0x538;
/// 站取器（`FUN_6f2c1740(idx)`＝`idx*0x6c+*(this+0x1a4)`——0x6cB 站记录带；
/// E-0194 拆除族逐玩家清理同体〔`super::super::glue::teamcolor::
/// PLAYER_CLEAN_INNER_VA`〕）。
pub const SS_STATION_ACCESSOR_FN: u32 = 0x6f2c_1740;
/// 站记录步长（0x6cB 带；**全字段布局已取＝E-0294 增补 FONT-EV2 未决③
/// 收口**——布局表/采集链/门控读见 `super::score_station`；本文件只留
/// 消费面四域 +0/+0x10/+0x2c/+0x5c 原登记）。
pub const SS_STATION_RECORD_STRIDE: u32 = 0x6c;
/// 站表宿主域（`this+0x1a4`；分配方沿留——见 `score_station`
/// `SS_STATION_BAND_ALLOCATOR_LOCATED`）。
pub const SS_STATION_TABLE_OFF: u32 = 0x1a4;
/// 站记录域：描述符 id（`+0`——宿主表 `this+0x230` 以 `*station` 为下标取
/// 帧）。**E-0294 增补 FONT-EV2 勘正定性**：+0＝站序号（Loop1 预编号
/// @0x6f2c27f0＋Loop2 逐站重写 @0x6f2c286c 同值双写）——描述符 id 与站序号
/// 同域同值，两读法合并。
pub const SS_STATION_DESC_ID_OFF: u32 = 0x0;
/// 站记录域：序号（`+0x10`——==-1 隐藏；否则显示+设字 `+0x10+1`）。
/// **E-0294 增补 FONT-EV2 值源**：`[slot+0x278]` @0x6f2c288f。
pub const SS_STATION_INDEX_OFF: u32 = 0x10;
/// 站记录域：色门（`+0x2c`——==0→白/非 0→暖白，e0294 事实① 站体对）。
/// **E-0294 增补 FONT-EV2 值源**：`sete(FUN_6f039860(slot+0x40)==0)`
/// @0x6f2c28ae-b1。
pub const SS_STATION_COLOR_GATE_OFF: u32 = 0x2c;
/// 站记录域：tab2 列值指针（`+0x5c`）。**E-0294 增补 FONT-EV2 勘正定性**：
/// 旧读法「帧指针[5]」作废——+0x5c 为**值指针→int[5]**（四列值数组之一，
/// 经已备指针逐元素写；建站方只写 [1..5]，[0] 写方不在本体沿留）。
pub const SS_STATION_FRAMES_OFF: u32 = 0x5c;
/// 帧槽数（站记录 `+0x5c` 帧指针[5]；次环「i==0 三连+其余单站」的 5 槽装配
/// 面——逐槽语义未逐体，未决③ 深度受限保持结构化）。
pub const SS_STATION_FRAME_SLOTS: usize = 5;
/// 宿主表四域（`this+0x1b0`（`+8+id*0xc`→帧槽[5]）/`+0x230`/`+0x23c`/
/// `+0x248`）。
pub const SS_HOST_TABLE_OFFS: [u32; 4] = [0x1b0, 0x230, 0x23c, 0x248];

/// 一个装配站的静态形（e0294 事实② 零桥扫描：每站「配置高→MasterFont 解析
/// →SetFont→配置高→缩放」五调用带站址锚）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SsRingStation {
    /// 站序（0..8）。
    pub index: usize,
    /// `MOV ECX,0x6f97756c "MasterFont"` 站址。
    pub masterfont_site: u32,
    /// 金/白 PUSH 站址对 `[金站, 白站]`（仅 2/4/6/8 号站后随——FUN_6f0aa210
    /// 静态站=4，每站 `PUSH DAT_6fb69428/PUSH DAT_6fb69420` 成对分支择一；
    /// 色值=font::statecolor 三色族）。
    pub color_push_sites: Option<[u32; 2]>,
}

/// 装配环八站静态表（e0294 事实② 定形；运行期站数=`this+0x184` 计数域）。
pub const SS_RING_STATIONS: [SsRingStation; 8] = [
    SsRingStation {
        index: 0,
        masterfont_site: 0x6f2b_5442,
        color_push_sites: None,
    },
    SsRingStation {
        index: 1,
        masterfont_site: 0x6f2b_549b,
        color_push_sites: Some([0x6f2b_547e, 0x6f2b_54d8]),
    },
    SsRingStation {
        index: 2,
        masterfont_site: 0x6f2b_5524,
        color_push_sites: None,
    },
    SsRingStation {
        index: 3,
        masterfont_site: 0x6f2b_557e,
        color_push_sites: Some([0x6f2b_5561, 0x6f2b_55bb]),
    },
    SsRingStation {
        index: 4,
        masterfont_site: 0x6f2b_5607,
        color_push_sites: None,
    },
    SsRingStation {
        index: 5,
        masterfont_site: 0x6f2b_5661,
        color_push_sites: Some([0x6f2b_5644, 0x6f2b_569e]),
    },
    SsRingStation {
        index: 6,
        masterfont_site: 0x6f2b_56da,
        color_push_sites: None,
    },
    SsRingStation {
        index: 7,
        masterfont_site: 0x6f2b_5730,
        color_push_sites: Some([0x6f2b_5713, 0x6f2b_5769]),
    },
];

/// 配置高读次数（`FUN_6f02a2f0`×16——每站双读：SetName 前高+缩放前高）。
pub const SS_RING_CONFIG_HEIGHT_READS: usize = 16;
/// 缩放调用数（`FUN_6f0bd7c0`×8——每站一次）。
pub const SS_RING_SCALE_CALLS: usize = 8;
/// 站取器调用数（`FUN_6f2c1740`×2——双环：首环四域 max 追踪+次环逐站装配）。
pub const SS_RING_ACCESSOR_CALLS: usize = 2;
/// 环体唯一 SetText 形站址（`FUN_6f0aa0e0`×1 @0x6f2b577f——尾站序号设字；
/// 描述性文本写方不在环体，在站体 `SS_STATION_BODY_FN`）。
pub const SS_RING_TAIL_SETTEXT_SITE: u32 = 0x6f2b_577f;

/// 装配环一步（e0294 事实② 两环体序的可执行形）。
#[derive(Debug, Clone, PartialEq)]
pub enum SsRingStep {
    /// 首环：站帧四域 {+4,+8,+0xc,+0x10} 跨站取 max 入栈阵（选中判定数据）。
    MaxTrackDomains,
    /// 次环逐站：配置高（双读）→MasterFont 解析→SetFont→缩放（八站）。
    StationFontInstall { station: usize },
    /// 颜色装配（FUN_6f0aa210×4：金/白成对分支择一——`argb` 取
    /// font::statecolor `ss_install_ring_color` 产物）。
    ColorApply { argb: u32 },
    /// 尾站序号设字（`FUN_6f0aa0e0`：`Ordinal_578(buf,0x20,"%d",
    /// station+0x10+1)`——纯数字序号，slot 1..4 槽文本；首槽 i==0 无设字
    /// 〔文本在建帧期已有，e0294 未决④〕）。
    TailIndexSetText { slot: u32 },
}

/// 装配环静态步序（e0294 事实② 零桥扫描定形：八站安装+四色站〔2/4/6/8 号
/// 站后随〕+尾站设字×1 调用站）。
///
/// `selected`＝四色站选中判定（首环 max 追踪的产出——站帧域语义未逐体
/// 〔未决③〕，此处显式输入）；`tail_slot`＝尾站序号设字的槽号（None＝首槽
/// i==0 无设字——文本在建帧期已有〔e0294 未决④〕）。深度受限处保持结构化，
/// 不写回退。
pub fn ss_station_ring_static_plan(selected: &[bool], tail_slot: Option<u32>) -> Vec<SsRingStep> {
    let mut out = vec![SsRingStep::MaxTrackDomains];
    let mut color_idx = 0usize;
    for station in SS_RING_STATIONS {
        out.push(SsRingStep::StationFontInstall {
            station: station.index,
        });
        if station.color_push_sites.is_some() {
            let sel = selected.get(color_idx).copied().unwrap_or(false);
            out.push(SsRingStep::ColorApply {
                argb: crate::font::statecolor::ss_install_ring_color(sel),
            });
            color_idx += 1;
        }
    }
    if let Some(slot) = tail_slot {
        out.push(SsRingStep::TailIndexSetText { slot });
    }
    out
}

/// SS 站体（e0294 事实③：`FUN_6f2efb20`——站帧色门→字体度量对→产串→
/// SetText→显隐+序号设字→`"ScoreScreenPlayer%s"` 名族×2+柄装配对）。
pub const SS_STATION_BODY_FN: u32 = 0x6f2e_fb20;
/// 产串体（`FUN_6f2a2540(0x3dee147b,高,buf,0x104)`——换行格式化→测宽→
/// 长度钳制+memcpy+截断环+省略号；见 [`ss_station_text_produce`]）。
pub const SS_TEXT_PRODUCE_FN: u32 = 0x6f2a_2540;
/// 产串体首参位型（0x3dee147b≈0.465f——测宽时间/标度参数，语义未逐体
/// 〔e0294 未决①〕）。
pub const SS_TEXT_PRODUCE_PARAM_BITS: u32 = 0x3dee_147b;
/// 产串缓冲容量（param_4=0x104；站体局部 `local_10c[260]`）。
pub const SS_TEXT_PRODUCE_BUF_CAP: usize = 0x104;
/// 换行格式化体（`FUN_6f2a2300`——`FUN_6f0cf4f0` 状态环+0x400/0x600
/// 双缓冲）。
pub const SS_LINE_WRAP_FN: u32 = 0x6f2a_2300;
/// 测宽包装（`FUN_6f17fa90`——`FUN_6f78a220` 求值上下文对+`FUN_6f0cefa0`
/// 字体引擎〔未逐体，e0294 未决①〕）。
pub const SS_MEASURE_WIDTH_FN: u32 = 0x6f17_fa90;
/// 省略号串 VA（`DAT_6f974f6c="..."`——`Ordinal_503` 尾接，容量 0x7fffffff）。
pub const SS_ELLIPSIS_LITERAL_VA: u32 = 0x6f97_4f6c;
/// 省略号字面量。
pub const SS_ELLIPSIS: &str = "...";
/// 截断环上限（至多 3 位——`FUN_6f050190`〔＝`FUN_6f050160(-1)`〕游标
/// 回退位清零；`FUN_6f050150`＝`FUN_6f050160(1)` 推进位为环前导）。
pub const SS_TRUNCATION_MAX_STEPS: usize = 3;
/// 玩家行名族格式串（站体 `Ordinal_578(buf,0x104,"ScoreScreenPlayer%s",
/// FUN_6f1c33b0())` ×2——`FUN_6f0a62a0` 柄装配对后随；%s 实参源
/// `FUN_6f1c33b0` 未逐体〔e0294 未决②〕）。
pub const SS_PLAYER_ROW_NAME_FORMAT: &str = "ScoreScreenPlayer%s";
/// CTextFrame::GetText intern（`FUN_6f0a99a0(param)`：`frame+0x1e8(param==0)/
/// +0x1ec`→Ordinal_507，CTextFrame.cpp:0x248——tab 体读回自帧文本域再
/// SetText＝**重施加刷新非新串源**，e0294 事实③ 定谳）。
pub const CTEXTFRAME_GETTEXT_INTERN_FN: u32 = 0x6f0a_99a0;
/// SS 域零按名取串负结论（e0294 事实③：安装环/站体/tab 体零 `FUN_6f090b00`
/// 调用——SS 域建帧文本不经按名取串原语；其消费面=弹窗/PlayerSlot 槽55 等
/// 他域〔E-0246①/E-0277②〕）。
pub const SS_DOMAIN_USES_GETSTR_PRIMITIVE: bool = false;

// ─────────────────────────────────────────────────────────────────────────────
// SS tab 尾派发填充体＋站记录消费面扩域（E-0294 增补段，2026-12-10 FONT-W 消费
// 刀；摘要=evidence/summaries/e0294-station-band.txt 121 断言；E-0126⑨ 尾派发
// {0:FUN_6f2b5d60,1:FUN_6f2b6350,2:FUN_6f2b52a0,3:FUN_6f2b6020} 三体逐体定谳）
// ─────────────────────────────────────────────────────────────────────────────

/// tab0(Overview) 填充体（`FUN_6f2b5d60`，702B；E-0294 增补②-a）：
/// 站+0x44→int[4] 数值列；锦标赛旗 `[DAT_6fbe4238+0x3d8]≠0` 时列 3 值源改走
/// `FUN_6f1c3330→FUN_6f23e570`；首环 int[4] max 追踪→次环逐站逐列
/// 领先者判定（值==max ∧ ≠0→config 'ScoreScreenLarge' 领先支，否则
/// 'ScoreScreenNormal'）→MasterFont→SetFont→SetScale→SetColor→SetNumber→
/// vt+0xd4 显（进站先 vt+0xd0 隐，E-0177 极性）。
pub const FN_SS_TAB_FILL_OVERVIEW: u32 = 0x6f2b_5d60;

/// tab1 填充体（`FUN_6f2b6350`，613B；E-0294 增补②-b）：站+0x50→int[5]
/// 顺序列（无置换），esi 字节步 4 界 0x14，SetNumber 直推，配色金/白。
pub const FN_SS_TAB_FILL_TAB1: u32 = 0x6f2b_6350;

/// tab3 填充体（`FUN_6f2b6020`，801B；E-0294 增补②-c）：站+0x68→int[6]，
/// max 环源偏移 {+0,+4,+0x14,+0xc,+0x10}——列 2↔索引 5 置换；列 2=
/// `"%d/%d\n"` 双值格式产串→SetText，余列 SetNumber，配色金/白。
pub const FN_SS_TAB_FILL_TAB3: u32 = 0x6f2b_6020;

/// **tab 填充体负结论（E-0294 增补面④-b）**：三体皆为列值消费方（读
/// +0x44/+0x50/+0x68、写帧不写站）——建站方不在三体（e0294③ 候选排除；
/// e0126② 未展开项闭合）。
pub const SS_TAB_FILL_BODIES_ARE_CONSUMERS: bool = true;

/// 建站方（E-0294 增补 FONT-EV2 定谳收口——FONT-W 候选清单
/// `SS_STATION_BUILDER_CANDIDATES` 已移除，逐体定谳面落
/// `super::score_station`：主体=`FUN_6f2c2790`〔1115B〕＋站文本帧建帧体=
/// `FUN_6f2e67f0`〔2016B〕；候选 B 0x6f2b7160 撤销＝伪函数边界，真宿主
/// FUN_6f2b7180＝游戏创建屏控件按名绑定，与 CScoreScreen 站带无关）。

/// 站记录域：Overview 数值列值数组（`+0x44`→int[4]；E-0294 增补站记录
/// 消费面扩域）。
pub const SS_STATION_COL_VALUES_OFF: u32 = 0x44;

/// 站记录域：tab1 数值列值数组（`+0x50`→int[5]，顺序映射）。
pub const SS_STATION_TAB1_VALUES_OFF: u32 = 0x50;

/// 站记录域：tab3 列值数组（`+0x68`→int[6]；列 2↔索引 5 置换）。
pub const SS_STATION_TAB3_VALUES_OFF: u32 = 0x68;

/// tab 填充体尾派发 E8 站（E-0294 增补面②：tab0/tab1/tab3 唯一站=
/// tab 体 `FN_SS_TAB_SWITCH` 尾派发 @0x6f2e81bb/81d4/8206〔e0126⑨ 对合〕；
/// tab2〔安装环 `SS_STATION_RING_FN`〕双站=尾派发 0x6f2e81ed＋站体
/// `SS_STATION_BODY_FN` 0x6f2effe9〔e0294② 对合〕）。
pub const SS_TAB_FILL_DISPATCH_SITES: [u32; 4] = [
    0x6f2e_81bb, // tab0 → FN_SS_TAB_FILL_OVERVIEW
    0x6f2e_81d4, // tab1 → FN_SS_TAB_FILL_TAB1
    0x6f2e_81ed, // tab2 → SS_STATION_RING_FN（尾派发站）
    0x6f2e_8206, // tab3 → FN_SS_TAB_FILL_TAB3
];

/// 锦标赛旗宿主域（`DAT_6fbe4238+0x3d8`≠0→列 3 值源改走锦标赛加工带；
/// E-0294 增补②-a @0x6f2b5d94）。
pub const SS_TOURNAMENT_FLAG_HOST_ADDR: u32 = 0x6fbe_4238;

/// 锦标赛旗偏移（`+0x3d8`）。
pub const SS_TOURNAMENT_FLAG_OFF: u32 = 0x3d8;

/// tab0 锦标赛列值源第一跳（`FUN_6f1c3330` @0x6f2b5dff）。
pub const FN_SS_TOURNAMENT_COL_SRC: u32 = 0x6f1c_3330;

/// tab0 锦标赛列值加工（`FUN_6f23e570` @0x6f2b5e0a）。
pub const FN_SS_TOURNAMENT_COL_XFORM: u32 = 0x6f23_e570;

/// 领先者支 config 键（`'ScoreScreenLarge'` @0x6f985f44；列值==max ∧ ≠0 支）。
pub const SS_LEAD_CONFIG_KEY: &str = "ScoreScreenLarge";

/// 领先者支 config 键 VA（0x6f985f44）。
pub const SS_LEAD_CONFIG_KEY_VA: u32 = 0x6f98_5f44;

/// 非领先支 config 键（`'ScoreScreenNormal'` @0x6f985de4）。
pub const SS_NORMAL_CONFIG_KEY: &str = "ScoreScreenNormal";

/// 非领先支 config 键 VA（0x6f985de4）。
pub const SS_NORMAL_CONFIG_KEY_VA: u32 = 0x6f98_5de4;

/// tab3 列 2 双值格式串（`"%d/%d\n"` @0x6f985f58——`FUN_6f1205d4`〔_snprintf
/// 族〕产串 buf[0x400]，实参 a=数组[5]、b=数组[2]；E-0294 增补②-c）。
pub const SS_TAB3_COL2_FORMAT: &str = "%d/%d\n";

/// tab3 列 2 双值格式串 VA（0x6f985f58）。
pub const SS_TAB3_COL2_FORMAT_VA: u32 = 0x6f98_5f58;

/// tab3 列 2 产串缓冲容量（`FUN_6f1205d4(buf,0x400,…)`）。
pub const SS_TAB3_COL2_BUF_CAP: usize = 0x400;

/// SetNumber（`FUN_6f0aa0e0`＝`"%d"` @0x6f952fb0 产串 buf[0x20]→SetText 包装；
/// E-0294 增补面③-b 写站体裁决：三体列值全数值语义，SetText 仅 tab3 列 2）。
pub const FN_SS_SET_NUMBER: u32 = 0x6f0a_a0e0;

/// CTextFrame::SetText 本体（`FUN_6f0aa130`；E-0294 增补面③-a/E-0217 附带
/// 定谳：strlen 入口→frame+0x1e4 容量/+0x1e8 缓冲→原地 memcpy 或重分配
/// 〔CTextFrame.cpp:0x221〕→脏位 +0x224/+0x22c/+0x230/+0x23c→`FUN_6f0bd630
/// (+0xb4,1)`→+0x1ec=缓冲）。
pub const FN_SS_SET_TEXT_BODY: u32 = 0x6f0a_a130;

/// SetText 扩容断言行号（CTextFrame.cpp:0x221，E-0294 增补③-a 站
/// @0x6f0aa180 压栈值 0x221）。
pub const SS_SETTEXT_REALLOC_LINE: u32 = 0x221;

/// SetText 脏位族（frame+0x224/+0x22c/+0x230/+0x23c 四写站，E-0294 增补③-a
/// @0x6f0aa1ac/b6/c0/1fe；E-0275④ &2 支 setter 域同族）。
pub const SS_SETTEXT_DIRTY_OFFS: [u32; 4] = [0x224, 0x22c, 0x230, 0x23c];

/// SetText 后处理旗（`FUN_6f0a9490(0x100)` @0x6f0aa1ca）。
pub const SS_SETTEXT_POSTPROC_FLAG: u32 = 0x100;

/// SetText 文本缓冲域（frame+0x1e8 缓冲/0x1e4 容量/0x1ec 显示串——e0294③
/// GetText intern 读回域同族）。
pub const SS_SETTEXT_BUF_OFF: u32 = 0x1e8;
/// SetText 缓冲容量域。
pub const SS_SETTEXT_CAP_OFF: u32 = 0x1e4;
/// SetText 显示串域。
pub const SS_SETTEXT_ACTIVE_OFF: u32 = 0x1ec;

/// tab3 列 2 领先判定索引置换（E-0294 增补②-c：`esi==2→5`——列 2 的
/// max 判定与 `%d/%d\n` 实参 a 皆取数组[5]，站址 @0x6f2b61a6/b1ab）。
///
/// 输入=列下标（0..5），输出=max 环/领先判定用的源数组下标；置换表
/// {0→0, 1→1, 2→5, 3→3, 4→4}（max 环源偏移 {+0,+4,+0x14,+0xc,+0x10} 即
/// 列 0/1/2/3/4 ↔ 数组下标 0/1/5/3/4）。
pub fn ss_tab3_col_source_index(col: usize) -> usize {
    match col {
        2 => 5,
        other => other,
    }
}

/// 站体产串输出（e0294 事实③ `FUN_6f2a2540` 文本面三态；`Truncated.bytes`
/// ＝引擎 char 缓冲字节面——截断按字节域如实承载）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SsStationText {
    /// 空名门/测宽零/游标终值 0 → 空串（`*buf=0`）。
    Empty,
    /// 格式化长度 ≤ 游标终值 → 空串（`Ordinal_501` 支——e0294 摘要
    /// 「iVar1<=_Size→空串」）。
    EmptyByClamp,
    /// memcpy（**自原始名**，非格式化缓冲）+至多 3 位截断环+省略号尾接。
    Truncated { bytes: Vec<u8> },
}

/// 站体产串文本面（e0294 事实③ 体序转录；测宽核与游标步进语义未逐体
/// 〔未决①〕——`width_result`/`cursor_final`/`retreat_positions` 为显式
/// 输入，不建模推导）。
///
/// 体序：名非空门→换行格式化（`formatted_len`＝格式化后长度）→测宽非零门
/// （`width_result`）→游标推进环（`cursor_final`＝终值）→`formatted_len<=
/// cursor_final→空串`→`capacity<=cursor_final→copy_len=capacity-1`→
/// memcpy→截断环（位≤1 即断，至多 [`SS_TRUNCATION_MAX_STEPS`] 位清零）→
/// 尾接 `"..."`。
pub fn ss_station_text_produce(
    name: &str,
    width_result: usize,
    cursor_final: usize,
    formatted_len: usize,
    capacity: usize,
    retreat_positions: &[usize],
) -> SsStationText {
    if name.is_empty() || width_result == 0 || cursor_final == 0 {
        return SsStationText::Empty;
    }
    if formatted_len <= cursor_final {
        return SsStationText::EmptyByClamp;
    }
    let mut copy_len = cursor_final;
    if capacity <= cursor_final && capacity > 0 {
        copy_len = capacity - 1;
    }
    // memcpy(param_3, in_ECX 名, copy_len)——拷贝源为原始名。
    let mut bytes: Vec<u8> = name.as_bytes()[..copy_len.min(name.len())].to_vec();
    // 截断环（入环条件 copy_len>1）：游标回退位清零，位≤1 即断。
    if copy_len > 1 {
        for &pos in retreat_positions.iter().take(SS_TRUNCATION_MAX_STEPS) {
            if pos < bytes.len() {
                bytes[pos] = 0;
            }
            if pos <= 1 {
                break;
            }
        }
    }
    // Ordinal_503 尾接省略号（C 串语义：NUL 前缀截断后的有效文本+“...”）。
    let cut = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    let mut out = bytes[..cut].to_vec();
    out.extend_from_slice(SS_ELLIPSIS.as_bytes());
    SsStationText::Truncated { bytes: out }
}

/// 站体显隐+序号设字（e0294 事实③：`station+0x10==-1→vt+0xd0 隐；否则
/// vt+0xd4 显+FUN_6f0aa0e0(+0x10+1)`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SsStationVisibility {
    /// 序号 -1 → 隐藏（vt+0xd0）。
    Hidden,
    /// 显示（vt+0xd4）+序号设字 `+0x10+1`。
    Shown { slot_text: String },
}

/// 站体显隐判定（`index_field`＝站记录 `+0x10` 序号域）。
pub fn ss_station_visibility(index_field: i32) -> SsStationVisibility {
    if index_field == -1 {
        SsStationVisibility::Hidden
    } else {
        SsStationVisibility::Shown {
            slot_text: format!("{}", index_field + 1),
        }
    }
}

/// Title 槽3=57 槽族槽3 基线体，126B **无 switch**（事实⑩，E-0102 未决②
/// 闭合）：`*(param+8)==1` → [`FN_SETSCREEN`]，`return 1`——单一退场事件、
/// 零全局读写、零 case 表（本刀不为 Title 立 case 表）。构造期魔法常对
/// 0x40060064/0x400500c8 走类别键观察者通道（0x40060064=ButtonFrame 类别
/// 键族，E-0108），与槽3 的 0x40090064 族事件通道**分离**；事件 1 触发源
/// 未逐句（基线槽21 转发嫌疑=未决⑤）。
pub const TITLE_SLOT3_EVENT_EXIT: u32 = 1;
/// Title 槽21 体 VA（E-0126 勘误定案〔收口注记，E-0162 合扫窗〕：e0126 事实⑩
/// 「基线槽21=0x6f2ae570」为槽号笔误——0x6f2ae570=族基线**槽1** 析构薄壳；
/// Title slot21=**0x6f09b9b0**=族基线，尾跳对 fire 入口重派发槽4，非 Title
/// 专属转发体）。ESC（键码 0x200）在此无特化语义——本常量仅供结构化
/// 状态面锚定（kbdnav `EscStatus`），不承载行为。
pub const TITLE_SLOT21_BASELINE: u32 = 0x6f09_b9b0;
/// Title 槽3 体大小（字节）。
pub const TITLE_SLOT3_SIZE: u32 = 126;

/// ViewReplay 槽3 10 case 全表（{0,1,2,4..0xa} 缺 3；E-0126 摘要逐行转录。
/// 注册 OKButton=0/CancelButton=1；槽30 入场 id=9）。
pub const VIEW_REPLAY_CASES: [CaseEntry; 10] = [
    fdf(
        0x00,
        "OKButton",
        0x6f2c_d490,
        Confidence::Definite,
        "OK=开始回放：选中名 FUN_6f29be90→FUN_6f2d8a60(this,buf,0x100,0,1,0,0,this+0x168,0) 装载准备；==0→弹窗 0x200+Ordinal_578 版本串+FUN_6f29e8f0(0,0,0,4,1)",
    ),
    fdf(
        0x01,
        "CancelButton",
        FN_CANCEL_SWITCH_VR,
        Confidence::Definite,
        "Cancel=切屏族参数 4（E-0064 槽21 N 表 ViewReplay 同值→SinglePlayer 族）",
    ),
    nonfdf(
        0x02,
        0x6f2d_c0a0,
        Confidence::Definite,
        "回放信息/标题路：FUN_6f292200()==0→FUN_6f2e74c0(0)+FUN_6f0aa130(&DAT_6f950d90) 窗口标题；否则选中名+FUN_6f30eab0/e360+FUN_6f1bb7e0+FUN_6f283400→格式化标题 DAT_6f952fb0（格式串字节未逐字=未决①）",
    ),
    nonfdf(
        0x04,
        TWIN_POPUP_CONFIRM_VR_LS.0,
        Confidence::Definite,
        "弹窗确认路（≡LS case3 孪生，token 集全等）：注销+param+0x14 三分支（联机 GameSetup 0x200 形/弹窗 0x20 9 参形/弹窗 0x100 退场形）",
    ),
    nonfdf(
        0x05,
        TWIN_POPUP_RESULT_VR_LS.0,
        Confidence::Definite,
        "弹窗路（≡LS case4 孪生）：注销(0)/(1)+param+0x14∈{0/5→弹窗 0x100；1→FUN_6f30eda0+FUN_6f30f960；else→弹窗+FUN_6f7c0e00(3)}",
    ),
    nonfdf(
        0x06,
        0,
        Confidence::Definite,
        "inline LAN/对局退场块：注销+this[0x5d]=1+FUN_6f7c0c20(0)+FUN_6f09dd80+旗|=1+DAT_6fb69028=4（与 CustomCampaign case5 同值同形，E-0123）",
    ),
    nonfdf(
        0x07,
        0,
        Confidence::Definite,
        "inline：旗|=1+焦点音频 FUN_6f09cca0(1,0,0)",
    ),
    nonfdf(
        0x08,
        0x6f2a_f1f0,
        Confidence::Definite,
        "入场 thunk FUN_6f2e9660(2,0,this,10)——自屏槽30 id=9 的 +1（106B 薄壳；id+1 语义=未决⑦）",
    ),
    nonfdf(
        0x09,
        0,
        Confidence::Definite,
        "inline 焦点音频 tag7：vt+0xd4+FUN_6f02a2f0(0)+FUN_6f3222b0(this,vol,this,7)",
    ),
    nonfdf(
        0x0a,
        0,
        Confidence::Definite,
        "inline 退场路：旗|=1+SetScreen FUN_6f2e6520（≡LMJoin case0xd 同形）",
    ),
];

/// LoadSaved 槽3 10 case 全表（0..9；E-0126 摘要逐行转录。
/// 注册 OKButton=0/CancelButton=1；槽30 入场 id=8）。
pub const LOAD_SAVED_CASES: [CaseEntry; 10] = [
    fdf(
        0x00,
        "OKButton",
        0x6f2c_ce40,
        Confidence::Definite,
        "OK=装载选中存档：选中名 FUN_6f29bf10→会话门 FUN_6f76ecd0/6f76ed90+FUN_6f2f2830（CSaveGame 会话族邻域，E-0076）+FUN_6f1ce0f0/6f1ce170→FUN_6f2d8790(this,name,0x200,…)；==0→CSaveGame vt+0x12c 槽75 IdReg 注册+FUN_6f7c0e00(3)",
    ),
    fdf(
        0x01,
        "CancelButton",
        0x6f2c_8cb0,
        Confidence::Definite,
        "Cancel：FUN_6f76ecd0（音频会话停）+切屏族 FUN_6f2e4290(4)（槽21 N 表同值）",
    ),
    nonfdf(
        0x02,
        0x6f2d_bb90,
        Confidence::Definite,
        "存档装载准备路：FUN_6f292200 门+选中名→FUN_6f1bb0f0=CSaveGame 构造（E-0060 定案）→*(this+0x2ec)+0x658==1→FUN_6f22fb40（E-0076 槽15 联机 GameSetup 注册族；失败→槽75）→…+6×u32→this+0x2f8..0x30c",
    ),
    nonfdf(
        0x03,
        TWIN_POPUP_CONFIRM_VR_LS.1,
        Confidence::Definite,
        "弹窗确认路（≡VR case4 孪生，token 集全等）",
    ),
    nonfdf(
        0x04,
        TWIN_POPUP_RESULT_VR_LS.1,
        Confidence::Definite,
        "弹窗路（≡VR case5 孪生）",
    ),
    nonfdf(
        0x05,
        0,
        Confidence::Definite,
        "inline LAN/对局退场块（≡VR case6 同块）：注销+this[0x5d]=1+FUN_6f7c0c20(0)+FUN_6f09dd80+旗|=1+DAT_6fb69028=4",
    ),
    nonfdf(
        0x06,
        0,
        Confidence::Definite,
        "inline：旗|=1+焦点音频 FUN_6f09cca0(1,0,0)（≡VR case7 同形）",
    ),
    nonfdf(
        0x07,
        0x6f2a_f0b0,
        Confidence::Definite,
        "入场 thunk FUN_6f2e9660(2,0,this,9)——自屏槽30 id=8 的 +1（105B 薄壳；未决⑦）",
    ),
    nonfdf(
        0x08,
        0,
        Confidence::Definite,
        "inline 焦点音频 tag6：vt+0xd4+FUN_6f02a2f0(0)+FUN_6f3222b0(...,6)",
    ),
    nonfdf(
        0x09,
        0,
        Confidence::Definite,
        "inline 退场路：旗|=1+SetScreen FUN_6f2e6520",
    ),
];

/// ScoreScreen 槽3 15 case 全表（0..0xe；E-0126 摘要逐行转录）。
/// 注册 13 事件⊆case（E-0102 B/B2 机械提取：tab 循环 0..3+列双循环 5..9+
/// 单发 10/0xb/0xd/**0xe**；未注册 2 件=case4/0xc——E-0126 事实⑧「12 注册/
/// 未注册 3 件」与 E-0102 原始行 `reg: FUN_6f0bf020(0xe,…)` 冲突，按先档
/// 机械提取为准记勘误候选，归 E-0126 归属窗复核）。
pub const SCORE_SCREEN_CASES: [CaseEntry; 15] = [
    direct(
        0x00,
        0x6f0b_f020,
        FN_SS_TAB_SOUND,
        Confidence::Definite,
        "Tab0=Overview 总览：点击音+FUN_6f2e7ed0(0)",
    ),
    direct(
        0x01,
        0x6f0b_f020,
        FN_SS_TAB_SOUND,
        Confidence::Definite,
        "Tab1（注册循环 i<4→0..3 走 0x40090064）：点击音+FUN_6f2e7ed0(1)",
    ),
    direct(
        0x02,
        0x6f0b_f020,
        FN_SS_TAB_SOUND,
        Confidence::Definite,
        "Tab2：点击音+FUN_6f2e7ed0(2)",
    ),
    direct(
        0x03,
        0x6f0b_f020,
        FN_SS_TAB_SOUND,
        Confidence::Definite,
        "Tab3：点击音+FUN_6f2e7ed0(3)",
    ),
    nonfdf(
        0x04,
        FN_SS_TAB_SOUND,
        Confidence::Definite,
        "Tab4 未注册隐藏事件：点击音+FUN_6f2e7ed0(4)——分发分支与 0..3 共体",
    ),
    direct(
        0x05,
        0x6f0a_c5f0,
        FN_SS_COLUMN_SOUND,
        Confidence::Definite,
        "列0 排序（注册双循环 i+5→5..9 走 0x400c0064）：列点击音+this+0x18c=1+FUN_6f2ecd30(0,this+0x188)",
    ),
    direct(
        0x06,
        0x6f0a_c5f0,
        0,
        Confidence::Definite,
        "inline 列1 排序（同形 case5）：列点击音+0x18c=1+FUN_6f2ecd30(1,+0x188)",
    ),
    direct(
        0x07,
        0x6f0a_c5f0,
        0,
        Confidence::Definite,
        "inline 列2 排序（同形）：FUN_6f2ecd30(2,+0x188)",
    ),
    direct(
        0x08,
        0x6f0a_c5f0,
        0,
        Confidence::Definite,
        "inline 列3 排序（同形）：FUN_6f2ecd30(3,+0x188)",
    ),
    direct(
        0x09,
        0x6f0a_c5f0,
        0,
        Confidence::Definite,
        "inline 列4 排序（同形；5 列=5Column 族）：FUN_6f2ecd30(4,+0x188)",
    ),
    direct(
        0x0a,
        0x6f0a_c5f0,
        FN_SS_COLUMN_SOUND,
        Confidence::Definite,
        "列排序方向切换（0x400c0064 单发注册）：列点击音+this+0x18c=0+FUN_6f2e7ed0(*(this+0x188))",
    ),
    direct(
        0x0b,
        0x6f0b_f020,
        FN_SS_NOTIFY_TIMER,
        Confidence::Definite,
        "0.15f+0xc 通知/计时族（E-0125 case2 FUN_6f7c04xx 同族；0x40090064 注册）：FUN_6f7c0480(0x3e19999a,0xc,this,0)",
    ),
    nonfdf(
        0x0c,
        0x6f2d_afc0,
        Confidence::Definite,
        "六子帧组隐藏（无 FDF 注册=未决④）：FUN_6f2dafc0→FUN_6f2e9800(1)——this[0x68] 门+六路 this+0x5c..+0x62 vt+0x10c(0) 使能+vt+0xd4 隐（param=0 反路对称）",
    ),
    direct(
        0x0d,
        0x6f0b_f020,
        FN_SS_EXIT_ROUTE,
        Confidence::Definite,
        "退场/再战路（0x40090064 注册；槽21 取消路同体）：DAT_6fbe4238 门——==0→直退；非0→旗&=0xfffffffe 清位→FUN_6f1c2330→旗|=1 回置+FUN_6f1c1cb0(1,0)；收敛 FUN_6f2e2790 退场族（DAT_6fb69028=0x11 哨兵）",
    ),
    direct(
        0x0e,
        0x6f0b_f020,
        FN_SS_TEARDOWN,
        Confidence::Definite,
        "拆除族（0x40090064 注册——E-0126 事实⑧记「未注册」，勘误候选见表头注）：FUN_6f33e1b0+FUN_6f31f1d0+FUN_6f2e13b0×this+0x184 玩家数+FUN_6f2e9e70",
    ),
];

/// 按 case 号查 ViewReplay 表项。
pub fn view_replay_case(code: u32) -> Option<CaseEntry> {
    VIEW_REPLAY_CASES.iter().copied().find(|c| c.code == code)
}

/// 按 case 号查 LoadSaved 表项。
pub fn load_saved_case(code: u32) -> Option<CaseEntry> {
    LOAD_SAVED_CASES.iter().copied().find(|c| c.code == code)
}

/// 按 case 号查 ScoreScreen 表项。
pub fn score_screen_case(code: u32) -> Option<CaseEntry> {
    SCORE_SCREEN_CASES.iter().copied().find(|c| c.code == code)
}

// ---------------------------------------------------------------------------
// 第十二面：对局内选项三 Panel（CEscMenu 族）case 全表 + MainPanel +0x168
// 状态机业务名域（E-0167/E-0192 消费，2026-11-12 消费窗线三）。
//
// 证据：E-0192（45 case 调用形状全表+状态 setter FUN_6f3b1ea0 全体+值域
// {1..7}+case 源表=E-0167 摘要 A2-5；raw `out-20261112061106-e192a-esc-cases-
// d5eg.json`，Game.dll e04d1716）、E-0167（case 表源 A2-5+slot55 字段名 A2-3
// ×FDF 互证〔EscMenuMainPanel/Options/SaveGamePanel 三档〕+ESC 0x200 分流体
// FUN_6f3a1d30+CEscMenu ctor 按名建帧锚）。逐态业务名=**FDF 实名域**（E-0167
// A2-3 inFDF=过的帧名），非经验命名；证据不足处保持形状级标注。
//
// 只做静态表：case→handler VA→FDF 名源/定性、状态机值域→面板帧/矩形态、
// per-tab apply 分发族锚。运行期行为（分发执行/偏好应用/弹窗）不实现。
// ---------------------------------------------------------------------------
