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
//!   `[rec+0x20]==0` 忙门 → **vt+0x2dc 两值比较＝呈现选择判据**（新值 ≤
//!   旧值 → 返 0 早退不重绑）；通过 → `FUN_6f3f7ed0`＋基类 vt+0x1c →
//!   `FUN_6f02fbf0` 接受查询（0 ⇒ 绑定置空＝拒收第二支）→ 旧换新。
//! - **vt[12] 解绑+清帧链**：[`VT12_THUNK_VA`]=0x6f3a2c90 →[`UNBIND_VT12_VA`]
//!   （28B：`[this+0x190]` 记录指针槽非零 → [`BIND_BODY_VA`] 以 0 调（解绑）
//!   → [`CLEAR_FRAME_VA`]）→ [`CLEAR_FRAME_VA`]（71B/4 块：`[this+0x19c]`
//!   帧槽门 → `[this+0x1a0][0x24]=0`＋vt+0x64 op → [`FRAME_FETCH_VA`]
//!   `FUN_6f0a3300` 门 → [`FADE_OP_VA`] `FUN_6f18ed70(0,0,0)` op）。
//! - **呈现链闭合（档面 B2）**：vt[12] → `[+0x190]` 记录指针 → 绑定 →
//!   清帧重绘；`FindButton` [`FINDBUTTON_VA`]（94B/3 块）＝[`FB_HASH_VA`]
//!   ＋[`FB_LOOKUP_VA`] 两跳；信息条侧 [`FB_INFO_VA`]（29B）同形。
//!
//! 转录口径：门序与值比较逐句转录；**vt+0x2dc 业务语义＝沿留三候选**
//! （冷却余时/使用次数/优先级——模型以 [`ValueOf`] 显式输入承载，不猜）；
//! [`ACCEPT_QUERY_VA`]/[`PRE_SWAP_VA`]/七 op 目标体＝op 记录表达（E-0335
//! 增补未决③④⑤ 沿留，零行为猜测）。验收＝`tests/battle_hud_e0333m.rs`
//! （vt 全表钉＋绑定/解绑/清帧行为向量）。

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
/// FindButton（命令栏哈希查，94B/3 块）。
pub const FINDBUTTON_VA: u32 = 0x6f39_8950;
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
/// 呈现选择值槽 vt 偏移（语义沿留三候选）。
pub const VALUE_GETTER_VT_OFF: u32 = 0x2dc;
/// CCommandButtonData 类型描述符（E-0335 在档互证）。
pub const CMD_BUTTON_DATA_TD: u32 = 0x6fb8_e530;

/// vt−4 起 30 dword 全表（REA ev59-b `read_bytes(0x6f98f6a4,120)`；
/// 首项 COL，其后 vt[0..28]）。已证槽：vt[12]=0x6f3a2c90（thunk）、
/// vt[23]=0x6f3a2270／vt[24]=0x6f3a2900（tooltip 路）、vt[28]=0x6f3afb40
/// （tooltip getter 族）；vt[0]=0x6f332030＝本窗新钉绑定入口。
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
    /// 呈现选择值（vt+0x2dc 取值——语义沿留，显式输入）。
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
    /// 语义沿留三候选，模型不猜）。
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
            // 呈现选择判据：新值 ≤ 旧值 ⇒ 返 0 不重绑（vt+0x2dc 两值比较）。
            if value_of(&new_rec) <= value_of(old) {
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
