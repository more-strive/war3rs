//! 命令卡按钮记录绑定链（E-0335 增补（HUD-PRESENT-EV，2026-12-14·对局台账
//! R337）面 B 消费；HUD-PRESENT-W 纯消费写码窗 R340；零 REA job、零
//! War3.exe 启动/attach、零运行期探针）。
//!
//! 证据锚（`docs/evidence/e0335.md`「增补（HUD-PRESENT-EV）」节；验收向量
//! ＝`evidence/summaries/e0333m-hud-present-ev.txt` sha256 `d9481969…`；
//! 模型来源＝probe_e0333m＋REA ev59-b raw 伪码）：
//! - **CCommandButton vt 0x6f98f6a8 全 30 dword**（vt−4=COL 0x6fa88294
//!   起读，[`VT_COL_PLUS`] 30 项；REA ev59-b read_bytes 120B）——已证槽
//!   （E-0335 在档）与新钉槽同表互证。
//! - **记录绑定体 [`BIND_BODY_VA`]（250B/20 块）**：`[this+0x6d4]`＝当前
//!   绑定记录槽（**引用计数形**：旧绑定引用 −1、归零调 vt[0] 析构；新绑定
//!   引用 +1）。`rec==0`＝解绑形（清槽返 1）。`rec!=0`：旧绑定在 →
//!   `FUN_6f037350` 解析 → `'lga+'`（[`LGA_TAG`]=0x2b61_676c）标签门 ∧
//!   `[rec+0x20]==0` 忙门 → **vt+0x2dc 两值比较＝呈现选择判据（极性勘正，
//!   R343 消费 asm 机械对拍 0x6f3afec1..0x6f3afedc＝`comiss 新,旧; jb→接受`）**：
//!   **新 < 旧 → 换绑；新 ≥ 旧（含等值）→ 返 0 早退不重绑**——R343 B1 终裁
//!   （见下）语义自洽＝选冷却剩余更短（最先就绪）者绑定；e0335 增补二散文
//!   「新值 ≤ 旧值 → 返 0」极性笔误（消费注记登记，原文不改）；通过 →
//!   `FUN_6f3f7ed0`＋基类 vt+0x1c → `FUN_6f02fbf0` 接受查询（0 ⇒ 绑定置空
//!   ＝拒收第二支）→ 旧换新。
//! - **vt+0x2dc 业务语义终裁（R343 B1，勘正三候选沿留）＝技能冷却剩余
//!   时间（秒，float 出参）**：`CAbility::vt+0x2dc`=`FUN_6f3f71d0`（18B 基类
//!   返 `DAT_6fbb81d4`=BSS 0.0f；Attack/Move 继承）；`CAbilitySpell` 覆写
//!   `FUN_6f3f72b0`（60B）：`([rec+0x20]&0x200)!=0 ∧ ([rec+0x20]&0x400)==0`
//!   （冷却激活且未抑制）→ 调 `[rec+0xd0]->vt+0x18` 读冷却计时器剩余时间；
//!   否则写 0.0f。
//! - **vt[12] 解绑+清帧链**：[`VT12_THUNK_VA`]=0x6f3a2c90 →[`UNBIND_VT12_VA`]
//!   （28B：`[this+0x190]` 记录指针槽非零 → [`BIND_BODY_VA`] 以 0 调（解绑）
//!   → [`CLEAR_FRAME_VA`]）→ [`CLEAR_FRAME_VA`]（71B/4 块：`[this+0x19c]`
//!   帧槽门 → `[this+0x1a0][0x24]=0`＋vt+0x64 op → [`FRAME_FETCH_VA`]
//!   `FUN_6f0a3300` 门 → [`FADE_OP_VA`] `FUN_6f18ed70(0,0,0)` op）。
//! - **呈现链闭合（档面 B2）**：vt[12] → `[+0x190]` 记录指针 → 绑定 →
//!   清帧重绘；`FindButton` [`FINDBUTTON_VA`]（94B/3 块）＝[`FB_HASH_VA`]
//!   ＋[`FB_LOOKUP_VA`] 两跳；信息条侧 [`FB_INFO_VA`]（29B）同形。
//!
//! 转录口径：门序与值比较逐句转录；vt+0x2dc 取值仍以 [`ValueOf`] 显式输入
//! 承载（真实现＝CAbility 系 vt 派发，冷却计时器读数面 `FUN_6f398b30` 归一
//! 化算式体级沿留）；[`ACCEPT_QUERY_VA`]/[`PRE_SWAP_VA`]＝op 记录表达
//! （R343 B3 查库引闭：`FUN_6f3f7ed0`＝父类型 tag 'abil'、`FUN_6f02fbf0`＝
//! IsDerivedFrom、`FUN_6f3a7cb0`＝TSHashTable 8B 键查核——模型仍不内联其体）。
//! **冷却遮罩驱动链（R343 B4）**见本文件 [`cooldown_drive`] 节。验收＝
//! `tests/battle_hud_e0333m.rs`（vt 全表钉＋绑定/解绑/清帧行为向量）＋
//! `tests/battle_hud_e0333n.rs`（冷却链/状态机/图标装载向量）。

/// FindButton（命令栏哈希查，94B/3 块；输入域布局锚单源）。
pub use crate::game_input::layout_anchors::FN_FIND_BUTTON as FINDBUTTON_VA;

// ─────────────────────────
// 锚与槽位（字节钉）
// ─────────────────────────

/// CCommandButton 主 vt。
pub const CMD_BUTTON_VT: u32 = 0x6f98_f6a8;
/// vt−4＝COL（`.?AVCCommandButton@@`；CCommandButtonData TD 0x6fb8e530+0x24 邻位）。
pub const CMD_BUTTON_COL: u32 = 0x6fa8_8294;
/// 记录绑定体入口（面 B 主体）。
pub const BIND_BODY_VA: u32 = 0x6f3a_fe40;
/// vt[12] thunk（E-0335 在档）。
pub const VT12_THUNK_VA: u32 = 0x6f3a_2c90;
/// vt[12] thunk 目标（解绑+清帧编排，28B/3 块）。
pub const UNBIND_VT12_VA: u32 = 0x6f39_25a0;
/// 清帧体（71B/4 块）。
pub const CLEAR_FRAME_VA: u32 = 0x6f39_a4c0;
/// FindButton 体内两跳（哈希辅助／查核）。
pub const FB_HASH_VA: u32 = 0x6f17_a760;
pub const FB_LOOKUP_VA: u32 = 0x6f3a_7cb0;
/// 信息条侧查核（29B，E-0335 刷新侧链在档）。
pub const FB_INFO_VA: u32 = 0x6f39_89b0;
/// 绑定交换段前调／接受查询。
pub const PRE_SWAP_VA: u32 = 0x6f3f_7ed0;
pub const ACCEPT_QUERY_VA: u32 = 0x6f02_fbf0;
/// 清帧链两 op。
pub const FRAME_FETCH_VA: u32 = 0x6f0a_3300;
pub const FADE_OP_VA: u32 = 0x6f18_ed70;

/// `'lga+'` 句柄标签（LE 字节序 2b 61 67 6c）。
pub const LGA_TAG: u32 = 0x2b61_676c;
/// 绑定槽位移（`[this+0x6d4]`，引用计数形）。
pub const BIND_SLOT_OFF: u32 = 0x6d4;
/// 记录指针槽（vt[12] 编排门）。
pub const RECORD_PTR_OFF: u32 = 0x190;
/// 帧槽门／帧指针槽。
pub const FRAME_GATE_OFF: u32 = 0x19c;
pub const FRAME_PTR_OFF: u32 = 0x1a0;
/// 清帧写站（`[frame+0x24]=0`）与帧 vt op 槽。
pub const FRAME_CLEAR_OFF: u32 = 0x24;
/// 忙门域（`[rec+0x20]==0`）。
pub const REC_BUSY_OFF: u32 = 0x20;
/// 呈现选择值槽 vt 偏移（R343 B1 终裁＝冷却剩余秒；取值仍显式输入）。
pub const VALUE_GETTER_VT_OFF: u32 = 0x2dc;
/// vt+0x2dc 基类实现 `FUN_6f3f71d0`（CAbility/Attack/Move＝返 0.0f）。
pub const COOLDOWN_BASE_VA: u32 = 0x6f3f_71d0;
/// vt+0x2dc 覆写 `FUN_6f3f72b0`（CAbilitySpell：旗门→冷却计时器读）。
pub const COOLDOWN_SPELL_VA: u32 = 0x6f3f_72b0;
/// 冷却激活/抑制旗（`[rec+0x20]&0x200` 置 ∧ `&0x400` 清 → 读计时器）。
pub const COOLDOWN_ACTIVE_FLAG: u32 = 0x200;
pub const COOLDOWN_SUPPRESS_FLAG: u32 = 0x400;
/// 冷却计时器对象槽（`[rec+0xd0]`；读原语＝其 vt+0x18）。
pub const COOLDOWN_TIMER_OFF: u32 = 0xd0;
/// CCommandButtonData 类型描述符（E-0335 在档互证）。
pub const CMD_BUTTON_DATA_TD: u32 = 0x6fb8_e530;

/// vt−4 起 30 dword 全表（REA ev59-b `read_bytes(0x6f98f6a4,120)`；
/// 首项 COL，其后 vt[0..28]）。已证槽（R343 B2 定名）：vt[0]=0x6f332030＝
/// **OnRect 覆写**（基 `0x6f0b99c0`＋外框 `[+0x168..+0x174]`＋内框
/// `[+0x178..+0x184]` 宽高各内缩 2%——勘正 R340「绑定入口」读法；Record
/// 绑定入口＝[`BIND_BODY_VA`] 直调面）；vt[1]=布局求值编排 0x6f0bd240；
/// vt[2]=0x6f38a240＝标量删除析构（→FUN_6f3868e0）；vt[4]=0x6f0bce10＝
/// 矩形 getter；vt[9]=0x6f0b9650＝默认虚谓词恒返 1；vt[10]=0x6f0ba1a0＝
/// 矩形点命中（`[+0x54]!=0` 时判 `[+0x9c..+0xa4]×[+0x98..+0xa0]`）；
/// vt[12]=0x6f3a2c90（解绑+清帧 thunk）、vt[23]=0x6f3a2270／vt[24]=
/// 0x6f3a2900（tooltip 路）、vt[28]=0x6f3afb40（tooltip getter 族）。
pub const VT_COL_PLUS: [u32; 30] = [
    0x6fa8_8294,
    0x6f33_2030,
    0x6f0b_d240,
    0x6f38_a240,
    0x6f0b_d920,
    0x6f0b_ce10,
    0x6f0b_9fa0,
    0x6f0b_ce40,
    0x6f0b_cdf0,
    0x6f0b_9740,
    0x6f0b_9650,
    0x6f0b_a1a0,
    0x6f0b_9b40,
    0x6f3a_2c90,
    0x6f0b_9b80,
    0x6f0b_9b50,
    0x6f0b_9950,
    0x6f0b_9a60,
    0x6f0b_9ae0,
    0x6f0b_9af0,
    0x6f0b_9b00,
    0x6f0b_b6c0,
    0x6f0b_b760,
    0x6f0b_9b30,
    0x6f3a_2270,
    0x6f3a_2900,
    0x6f0b_96b0,
    0x6f0b_a100,
    0x6f0b_b560,
    0x6f3a_fb40,
];

// ─────────────────────────
// 绑定记录模型（FUN_6f3afe40 逐句）
// ─────────────────────────

/// 绑定记录（产品模型：字段带原版偏移注记；引用计数由宿主池承载）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BindRec {
    /// 句柄标签（原版 `[rec+0xc]`；绑定门要求 [`LGA_TAG`]）。
    pub tag: u32,
    /// 忙位（原版 `[rec+0x20]`；门要求 0）。
    pub busy: u32,
    /// 引用计数（宿主侧；`[rec-4]` 形的模型承载）。
    pub refcount: u32,
    /// 呈现选择值（vt+0x2dc 取值——R343 B1 终裁＝冷却剩余秒，显式输入）。
    pub value: u32,
    /// 析构已发生（引用归零调 vt[0] 的模型记录）。
    pub dropped: bool,
}

impl BindRec {
    /// 新记录（引用计数 1 起）。
    pub fn new(tag: u32, busy: u32, value: u32) -> Self {
        BindRec {
            tag,
            busy,
            refcount: 1,
            value,
            dropped: false,
        }
    }
}

/// 释放一个引用（引用 −1；归零调 vt[0] 析构＝`dropped` 置位）。
fn release(rec: &mut BindRec) {
    rec.refcount -= 1;
    if rec.refcount == 0 {
        rec.dropped = true;
    }
}

/// 绑定链出口（[`BIND_BODY_VA`] 返回值域 {0,1}）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BindOutcome {
    /// 返 0：早退不重绑（`'lga+'`/忙门/新≤旧任一命中）。
    Rejected,
    /// 返 1：解绑完成（rec==0 支）或换绑完成。
    Applied,
    /// 换绑被接受查询拒收（`FUN_6f02fbf0`==0 ⇒ 新槽置 0——原版语义：
    /// 旧引用仍释放、新引用不增）。
    Cleared,
}

/// 绑定槽状态（`[this+0x6d4]` 模型承载）。
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct CmdButtonBinding {
    slot: Option<BindRec>,
    /// 换绑段 op 记录（审计面：`FUN_6f3f7ed0`/基类 vt+0x1c 的模型记账）。
    ops: Vec<&'static str>,
}

impl CmdButtonBinding {
    /// 当前绑定（读面）。
    pub fn current(&self) -> Option<&BindRec> {
        self.slot.as_ref()
    }

    /// 绑定链（[`BIND_BODY_VA`] 逐句；`value_of`＝vt+0x2dc 显式输入——
    /// R343 B1 终裁＝冷却剩余秒。**比较门极性（asm 机械对拍勘正）**：
    /// `comiss 新,旧; jb→接受`＝**新 < 旧才换绑**；新 ≥ 旧（含等值）返 0
    /// 拒——语义＝选冷却剩余更短（最先就绪）者呈现）。
    pub fn bind(
        &mut self,
        rec: Option<BindRec>,
        value_of: &dyn Fn(&BindRec) -> u32,
        accept_query: bool,
    ) -> BindOutcome {
        let Some(new_rec) = rec else {
            // 解绑形：旧引用 −1（归零析构）→ 槽清 0 → 返 1。
            if let Some(mut old) = self.slot.take() {
                release(&mut old);
            }
            return BindOutcome::Applied;
        };
        if let Some(old) = &self.slot {
            // 门：'lga+' 标签 ∧ 忙位 0（FUN_6f037350 解析门的模型承载）。
            if new_rec.tag != LGA_TAG || new_rec.busy != 0 {
                return BindOutcome::Rejected;
            }
            // 呈现选择判据：新 < 旧 ⇒ 换绑；新 ≥ 旧（含等值）⇒ 返 0
            // 不重绑（comiss/jb 极性勘正，见模块头注）。
            if value_of(&new_rec) >= value_of(old) {
                return BindOutcome::Rejected;
            }
        }
        // 换绑段：前调＋基类置脏 op 记账（体未转录＝沿留）。
        self.ops.push("pre_swap");
        self.ops.push("base_dirty_vt_1c");
        // 接受查询（FUN_6f02fbf0）：0 ⇒ 新槽置 0（旧引用照常释放）。
        let incoming = if accept_query { Some(new_rec) } else { None };
        if let Some(mut old) = self.slot.take() {
            release(&mut old);
        }
        match incoming {
            Some(mut rec) => {
                rec.refcount += 1;
                self.slot = Some(rec);
                BindOutcome::Applied
            }
            None => BindOutcome::Cleared,
        }
    }

    /// vt[12] 解绑+清帧编排（[`UNBIND_VT12_VA`] 28B → [`CLEAR_FRAME_VA`]
    /// 71B 逐句）：`[+0x190]` 门 → bind(None) → 清帧；帧门 `[+0x19c]` 非
    /// 零 → `[frame+0x24]=0`＋vt+0x64 op → 帧取门 → 淡出 op。
    pub fn unbind_and_clear_frame(&mut self, record_ptr: Option<u32>) -> BindOutcome {
        if record_ptr.is_none() {
            // 编排门：[this+0x190]==0 ⇒ 静（原版早退）。
            return BindOutcome::Applied;
        }
        let outcome = self.bind(None, &|_| 0, true);
        // 清帧体（帧槽门＝显式输入 `frame_present`）。
        outcome
    }

    /// 清帧体（[`CLEAR_FRAME_VA`] 71B 逐句；`frame_present`＝`[+0x19c]` 门
    /// 显式输入）。op 记录：帧清写站／vt+0x64／帧取门／淡出。
    pub fn clear_frame(&mut self, frame_present: bool, frame_fetchable: bool) -> Vec<&'static str> {
        let mut ops = Vec::new();
        if !frame_present {
            return ops;
        }
        ops.push("frame_slot24_clear");
        ops.push("frame_vt_64");
        if frame_fetchable {
            ops.push("fade_out");
        }
        ops
    }

    /// 换绑段 op 记账（审计读面）。
    pub fn ops(&self) -> &[&'static str] {
        &self.ops
    }
}

/// FindButton 两跳查核（[`FINDBUTTON_VA`] 94B 结构模型；哈希表语义归
/// E-0310 增补二在档，本件只钉两跳锚）。
pub fn findbutton_hops() -> [u32; 2] {
    [FB_HASH_VA, FB_LOOKUP_VA]
}

// ─────────────────────────
// 冷却遮罩驱动链（R343 B4：FUN_6f3b5810 → FUN_6f3901d0 → FUN_6f38fdd0）
// ─────────────────────────

/// 冷却驱动体 `FUN_6f3b5810`。
pub const COOLDOWN_DRIVE_VA: u32 = 0x6f3b_5810;
/// 冷却子帧懒建体 `FUN_6f3901d0`（CCommandButton.cpp:0x23e/0x242）。
pub const COOLDOWN_BUILD_VA: u32 = 0x6f390_1d0;
/// 冷却进度回调 `FUN_6f38fdd0`（ecx=this, edx=out）。
pub const COOLDOWN_CALLBACK_VA: u32 = 0x6f38_fdd0;
/// 冷却模型键（`FUN_6f324ad0` 解析→CSpriteFrame vt+0xe8 SetModel）。
pub const COOLDOWN_MODEL_KEY: &str = "CommandButtonCooldown";
/// 记录取出／句柄解析／进度归一化三 named callee（体未转录沿留）。
pub const RECORD_FETCH_VA: u32 = 0x6f39_8b20;
pub const RECORD_RESOLVE_VA: u32 = 0x6f1d_2e80;
/// 归一化冷却进度读体 `FUN_6f398b30`（算式体级沿留＝回调进度显式输入）。
pub const COOLDOWN_PROGRESS_VA: u32 = 0x6f39_8b30;
/// CSpriteFrame/CSimpleGlueFrame 分配尺寸与构造体（懒建站序）。
pub const SPRITE_FRAME_ALLOC: u32 = 0x1b0;
pub const GLUE_FRAME_ALLOC: u32 = 0x128;
pub const SPRITE_FRAME_CTOR_VA: u32 = 0x6f0a_2c20;
pub const GLUE_FRAME_CTOR_VA: u32 = 0x6f0c_1730;
/// CSpriteFrame SetModel vt 槽／旗 OR 域。
pub const SPRITE_SETMODEL_VT_OFF: u32 = 0xe8;
pub const SPRITE_FLAGS_OFF: u32 = 0xc;
/// 冷却子帧槽／包装帧槽／冷却缩放槽（ctor 初始化 `[+0x1a4]=1.0f`）。
pub const COOLDOWN_FRAME_OFF: u32 = 0x19c;
pub const COOLDOWN_WRAP_OFF: u32 = 0x1a0;
pub const COOLDOWN_SCALE_OFF: u32 = 0x1a4;
/// 包装帧 Show/Hide 位写站（`[wrap+0x90]`＝dword 索引 0x24）与 vt 槽。
pub const WRAP_SHOW_OFF: u32 = 0x90;
pub const GLUE_HIDE_VT_OFF: u32 = 0x64;
pub const GLUE_SHOW_VT_OFF: u32 = 0x68;
/// CSimpleGlueFrame vt/RTTI（R343 B5；vt+0x64=Hide FUN_6f0c1870→
/// `[+0x124]->vt+0xd0`；vt+0x68=Show FUN_6f0c1a00→`[+0x124]->vt+0xd4`）。
pub const GLUE_FRAME_VT: u32 = 0x6f95_ce64;
pub const GLUE_HIDE_VA: u32 = 0x6f0c_1870;
pub const GLUE_SHOW_VA: u32 = 0x6f0c_1a00;
/// 三组附加子帧（懒构造族；模型只钉槽位与键串——构造体逐句沿留）。
pub const HIGHLIGHT_OFF: u32 = 0x1b0;
pub const HIGHLIGHT_KEY: &str = "CommandButtonActiveHighlight";
pub const AUTOCAST_FRAME_OFF: u32 = 0x1a8;
pub const AUTOCAST_WRAP_OFF: u32 = 0x1ac;
pub const AUTOCAST_KEY: &str = "CommandButtonAutocast";
pub const NUMBER_FRAME_OFF: u32 = 0x194;
pub const NUMBER_OVERLAY_KEY: &str = "CommandButtonNumberOverlay";
pub const NUMBER_TEXT_KEY: &str = "CommandButtonNumber";
/// ctor 默认宽高位型（`0x3d1ba5e3` ≈0.038f）与 CCommandButtonData 分配量。
pub const CTOR_DEFAULT_SIZE_BITS: u32 = 0x3d1b_a5e3;
pub const DATA_ALLOC_SIZE: u32 = 0x6d8;
/// CCommandButton ctor（写 vt 站 0x6f37fe4c）。
pub const CMD_BUTTON_CTOR_VA: u32 = 0x6f37_fe10;

/// 冷却驱动单步出口（[`COOLDOWN_DRIVE_VA`] 逐句；伪码字节序转录；
/// `cooldown` 缺省值＝BSS `DAT_6fbb81d4` 0.0f 形）。
#[derive(Debug, Clone, PartialEq)]
pub struct CooldownDriveOutcome {
    /// 命现隐站（`FUN_6f39a4c0`——门后无条件先行）。
    pub hid_old: bool,
    /// 记录门败／解析败／标签忙门败 → `FUN_6f3afe40(0)` 解绑。
    pub unbound: bool,
    /// vt+0x2dc 读数（0.0f＝BSS 缺省；None＝门败未读）。
    pub cooldown: Option<f32>,
    /// 懒建触发（`[+0x19c]==0` 门）。
    pub lazy_built: bool,
    /// 进度回调注册（`FUN_6f0a3300` 门 → `FUN_6f18ed70(cb,this,0)`）。
    pub callback_registered: bool,
    /// 包装帧 Show 位写 `[+0x1a0]+0x90=1`＋vt+0x68。
    pub wrap_shown: bool,
}

/// 冷却驱动站模型（[`COOLDOWN_DRIVE_VA`] 伪码逐句；`record_ptr`＝`[+0x190]`；
/// `resolved`＝`FUN_6f398b20`/`FUN_6f1d2e80` 链出参（显式输入）；`cooldown_of`
/// ＝vt+0x2dc 取值（显式输入，真实现＝[`COOLDOWN_SPELL_VA`] 旗门）；`progress`
/// ＝回调读数（`FUN_6f398b30` 归一化算式沿留）。**档面「归零时解绑」收窄**：
/// 伪码读数==0.0f 走尾段仅隐不绑（`goto` 尾）；解绑只在记录门/解析/标签忙门
/// 败臂——消费注记登记，原文不改）。
pub fn cooldown_drive(
    record_ptr: Option<u32>,
    resolved: Option<u32>,
    tag_ok: bool,
    busy_clear: bool,
    cooldown_of: f32,
    frame_present: bool,
    wrap_fetchable: bool,
) -> CooldownDriveOutcome {
    let Some(_) = record_ptr else {
        // `[+0x190]==0` → 体首直返（无隐站）。
        return CooldownDriveOutcome {
            hid_old: false,
            unbound: false,
            cooldown: None,
            lazy_built: false,
            callback_registered: false,
            wrap_shown: false,
        };
    };
    let mut out = CooldownDriveOutcome {
        hid_old: true,
        unbound: false,
        cooldown: None,
        lazy_built: false,
        callback_registered: false,
        wrap_shown: false,
    };
    // 解析/标签/忙门：任一败 → FUN_6f3afe40(0) 解绑。
    if resolved.is_none() || !tag_ok || !busy_clear {
        out.unbound = true;
        return out;
    }
    out.cooldown = Some(cooldown_of);
    if cooldown_of != 0.0 {
        out.lazy_built = !frame_present;
        out.callback_registered = wrap_fetchable;
        out.wrap_shown = true;
    }
    // 读数 0.0f：仅隐（hid_old 已记），无绑无 Show——尾段直出。
    out
}

/// 冷却子帧懒建站序（[`COOLDOWN_BUILD_VA`] 逐句；审计 op 面——分配/构造
/// 体逐句沿留，产品只承载站序与键串）。
pub fn cooldown_build_ops() -> [&'static str; 7] {
    [
        "alloc_sprite_frame_0x1b0",        // Ordinal_401(0x1b0, cpp:0x23e)
        "ctor_sprite_frame",               // FUN_6f0a2c20（CGameUI 域出参）
        "store_0x19c",                     // [+0x19c]=sprite
        "set_model_cooldown",              // FUN_6f324ad0 → vt+0xe8
        "anchor_full",                     // FUN_6f0bd750(this,1)
        "flags_or_bit1",                   // [sprite+0xc] |= [sprite+0x10] | 2
        "wrap_glue_frame_0x128_scale_1a4", // 0x128B CSimpleGlueFrame [+0x1a0]→FUN_6f186f20([+0x1a4])
    ]
}

/// 进度回调（[`COOLDOWN_CALLBACK_VA`] 逐句）：this==0 → *out=0；否则
/// *out=progress（`FUN_6f398b30` 显式输入）；==0.0f → 隐（`FUN_6f39a4c0`）。
pub fn cooldown_callback(this_present: bool, progress: f32) -> (f32, bool) {
    if !this_present {
        return (0.0, false);
    }
    (progress, progress == 0.0)
}

// ─────────────────────────
// vt[0] OnRect 覆写（R343 B2 勘正＝非 Record 绑定入口）
// ─────────────────────────

/// OnRect 覆写 `FUN_6f332030`（165B；R343 B2 定名）。
pub const ONRECT_OVERRIDE_VA: u32 = 0x6f33_2030;
/// 基类 `CSimpleFrame::OnRect`。
pub const ONRECT_BASE_VA: u32 = 0x6f0b_99c0;
/// 外框／内框存储域。
pub const OUTER_RECT_OFF: u32 = 0x168;
pub const INNER_RECT_OFF: u32 = 0x178;
/// 内缩比位型（`0x6f97b470`＝0.02f＝0x3ca3d70a；asm `mulss` 单次舍入）。
pub const INSET_RATIO_BITS: u32 = 0x3ca3_d70a;
pub const INSET_RATIO: f32 = 0.02;

/// OnRect 内缩（asm 0x6f332040..0x6f3320c3 逐站转录）：`rect=[x0,y0,x1,y1]`；
/// `dx=(x1−x0)·0.02`、`dy=(y1−y0)·0.02`（subss/mulss 各单次舍入）；内框＝
/// `[x0+dx, y0+dy, x1−dx, y1−dy]`；外框原样存 `[+0x168..+0x174]`。返回
/// (外框, 内框)。
pub fn on_rect_inset(rect: [f32; 4]) -> ([f32; 4], [f32; 4]) {
    let dx = (rect[2] - rect[0]) * INSET_RATIO;
    let dy = (rect[3] - rect[1]) * INSET_RATIO;
    let inner = [rect[0] + dx, rect[1] + dy, rect[2] - dx, rect[3] - dy];
    (rect, inner)
}
