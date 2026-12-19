//! 控制组键派发模型：键码→支路纯函数＋控制组写入契约常量面（E-0328
//! 增补五十三定谳①／①-b／①-d／①-e 消费，2026-12-20 CTRLGROUP-W2；
//! 纯消费零新取证）。
//!
//! # 证据链（E-0328 增补五十三·`docs/evidence/e0328.md`）
//!
//! - **本体**＝[`super::selection::FN_GROUP_DEFINE_UI`]（FUN_6f376360·
//!   主代码 [0x6f376360,0x6f376bef) 2191B/634 条 sha 56915e49…2116）＝
//!   CSelectMode slot3 路由器 0x40060064 臂**事件总处理体**
//!   （this=CSelectMode·arg=evt·ret 4·控制组键支只是其数字键支——
//!   R578 业务名精化定谳）。
//! - **派发三支**（[evt+0x10] 键码 k）：k>0x113→default 尾 0x6f3769b8／
//!   k∈{0x112,0x113}→键态段 0x6f37693f／k−2≤0x37（无符号 ja 门）→
//!   字节表 [0x6f376c20+k−2]→跳表 [0x6f376bf0+4×表值]（三指令站
//!   0x6f3763f6 sub/0x6f3763f9 cmp/0x6f3763fc ja→movzx 0x6f376402→
//!   jmp 0x6f376409）。
//! - **数字键→控制组号**＝0x30('0')→9·0x31('1')→0·0x32('2')→1·…·
//!   0x39('9')→8（十臂 `mov [ebp-0x10],组号` 机读·跳表项 1..10）；键
//!   2→表值 0→跳表项 0→键态支；键 3..0x2f（45 键）→表值 11→跳表项
//!   11→default 臂 0x6f3769b5（字节表直方图 {0:1·1..10:各 1·11:45}）。
//! - **写入原语**＝FUN_6f2753f0（83B/38 ret 8·E8 callers 恰 2 全在本体
//!   0x6f3765ac/0x6f37688b）：n=[ebp+8] 组号；n≥0xa 退出＝组号域 0..9；
//!   edi=this+(n×5+0x37)×4＝this+0xDC+n×20 的 CUnitSet→call [vt+0xc]
//!   清空→count=snap[+4] 为 0 退出→环 i<min(count,0xc)＝每组上限
//!   12 单位→call [vt+4](unit,0,1) 逐个加入。
//! - **快照原语**＝FUN_6f272320（32B/12 ret 8）：n<0xa→ecx=
//!   this+(n×5+5)×4＝this+0x14+n×20→FUN_6f275d90(&snap)
//!   （[`super::selection::FN_SELECTION_SNAPSHOT`] 单一源）——与写入区
//!   偏移恰差十组 0xC8。
//! - **双击判定**（S3 段·组唤回成功后）：t=FUN_6f154da0()
//!   （GetTickCount×0.001f）；组号==[this+0xc] ∧ [this+0x10]+0.5f>t
//!   （[0x6f950d88] 位型 0000003f）→命中：主单位 FUN_6f272380 非空 ∧
//!   FUN_6f037810 有效才走 FUN_6f34dae0 相机跟随（运行期接线沿留），
//!   **[this+0xc]=-1 复位不依赖主单位门**（伪码 dump
//!   `evidence/parsers/_dump/e0260/0x6f376360.c` 机读）；未命中→
//!   [this+0xc]=组号·[this+0x10]=t。
//!
//! # 转录说明
//!
//! - 派发纯函数 [`route_ctrl_key`] 按引擎判定序逐支转录（cmp 0x113 ja 门→
//!   0x112/0x113 直落键态段→sub 2／cmp 0x37 ja 门→字节表→跳表→
//!   臂组号表）；[`BYTE_TABLE`]／[`JUMP_TABLE`]／[`ARM_GROUPS`] 为
//!   .text 数据岛（[0x6f376bef,0x6f376c60)）静态表逐项转录，验收入口
//!   ＝探针 `evidence/parsers/probe_e0328_cinegate_ev41.py` E1i 钉值
//!   （P 表 `arms`／`keymap`／`dispatch_ins`／`jump_table`／
//!   `byte_table`／`byte_table_hist` 同源字节）。
//! - 槽址算术 [`snapshot_slot`]／[`write_slot`] 按原体 `(n×5+K)×4`
//!   形态逐句转录（K=5 快照／K=0x37 写入），域外返 None＝引擎退出支。
//! - 双击状态 [`CtrlGroupDblClickState::note`] 按伪码 dump 命中/未命中
//!   两支字段更新规则转录；f32 加法/比较用宿主 f32（SSE addss/comiss
//!   同型）；**f32 NaN 语义**：comiss 有序比较，NaN 全落未命中支
//!   （宿主 Rust `>` 同为有序比较，同型）。
//!
//! # 边界（未证不实现·沿留＝E-0328 可写刀⑦边界明列·组唤回静态面已由
//!   R579 取证增补五十四闭合·落码消费沿留归可写刀⑧域窗）
//!
//! 1. **不接线事件管线**：本模块不消费 [evt+0x10] 事件对象、不建
//!    CSelectMode 对象账（this 指针域）、不调用在局门 FUN_6f30e9a0／
//!    CGameState 本机槽链——运行期接线沿留（E-0328 沿留①）。
//! 2. **选集容器不实现**：写入原语体的 CUnitSet 清空/逐个加入循环
//!    （[vt+0xc]／[vt+4]）不在此承载（存储层=[`super::selection::
//!    GroupStore`]；原体组链变更段逐句未取）。
//! 3. **键态段 S4/4×4 表热键回落支 S5/组唤回体 FUN_6f379b40 逐支/
//!    FUN_6f3752c0 总分派体逐支/FUN_6f0576f0 参数业务名**均沿留
//!    （E-0328 可写刀⑦边界明列；组唤回/总分派体静态面已由 R579 取证
//!    增补五十四闭合，落码消费归可写刀⑧）——[`CtrlKeyRoute::KeyState`]/
//!    [`CtrlKeyRoute::Default`] 只承载支路归属，不展开段内行为。
//! 4. **相机跟随副作用不建模**：命中支 FUN_6f34dae0（对象位置→相机
//!    跟随体·e0340 join）沿留；本模块只承载判定与字段更新。
//!
//! # 组唤回谓词面（可写刀⑧·E-0328 增补五十四定谳①消费）
//!
//! - FUN_6f379b40 own-body 543 条 SEQ（真界 [0x6f379b40,0x6f37a14c)
//!   1548B sha 4992b47e…）＝组号域 **0..10 十一组**（unsigned ja >0xa
//!   拒·与写入支 n<0xa＝0..9 恰差一）＋预算 q(0) 真→12−FUN_6f272610：
//!   12＋门族序＋模式字节 3 保持臂六重门＋三容器 CAgentPtr<CUnit>
//!   释放（ev42 gates 钉值同源）。
//! - **谓词组合以伪码 dump 为准**：主环门族＝OR 组合（未死 ∧ (bit0==0
//!   ∨ f4 ∨ f5)）；保持臂六重门＝全清极性（==0 通过）；单收集数组
//!   两臂 append（查重仅 f4!=0 臂）——正文「容器 A/B」为双臂标签。
//! - 预算公式行为承载＝[`super::selection::recall`]（SEL_BUDGET 同源
//!   12−count:12）；本段承载站点钉值＋谓词纯函数，选集容器接线沿留
//!   （FUN_6f373c00 快照核 2121B 未逐支）。

use super::selection::{
    enqueue_define_control_group, recall, GroupStore, RecallGateReadings, RecallOutcome,
    RecallReject, SelectionMember, SelectionSet, WirePair, FN_GROUP_DEFINE_UI, FN_GROUP_RECALL_UI,
};
use crate::netcmd::chain::{CommandOutbox, OutboundEntry, OutboxReject, SendGateReadings};

// ===== 引擎锚（E-0328 增补五十三定谳①／①-b／①-d；测试字节/表锚单一源） =====

/// 事件总处理体＝[`FN_GROUP_DEFINE_UI`]（selection 域单一源·不再复制锚）。
pub const FN_CSELECT_EVENT_HANDLER: u32 = FN_GROUP_DEFINE_UI;
/// 组唤回 UI 写方（S3 段入口·E8 caller 恰 1＝本体站 0x6f3768a5；
/// selection 域单一源）。
pub const FN_GROUP_RECALL: u32 = FN_GROUP_RECALL_UI;
/// 控制组写入原语（FUN_6f2753f0·R578 首钉 83B/38 ret 8）。
pub const FN_GROUP_WRITE: u32 = 0x6f27_53f0;
/// 控制组快照原语（FUN_6f272320·32B/12 ret 8）。
pub const FN_GROUP_SNAPSHOT: u32 = 0x6f27_2320;
/// switch 跳表基址（.text 数据岛·12×dword @0x6f376bf0）。
pub const JUMP_TABLE_ADDR: u32 = 0x6f37_6bf0;
/// 字节映射表基址（.text 数据岛·56×byte @0x6f376c20）。
pub const BYTE_TABLE_ADDR: u32 = 0x6f37_6c20;
/// 键态段入口（跳表项 0／顶层 0x112/0x113 落点·S4 段 0x6f37693f）。
pub const KEY_STATE_ENTRY: u32 = 0x6f37_693f;
/// default 臂（跳表项 11 落点·0x6f3769b5；续落 default 尾）。
pub const DEFAULT_ARM: u32 = 0x6f37_69b5;
/// default 尾（顶层 ja 门落点·S5 段 0x6f3769b8）。
pub const DEFAULT_TAIL: u32 = 0x6f37_69b8;
/// 双击阈值常量槽（[0x6f950d88]=0.5f·位型 LE 0000003f）。
pub const DOUBLE_CLICK_WINDOW_ADDR: u32 = 0x6f95_0d88;
/// 派发三指令站（sub/cmp/ja；E1i `dispatch_ins` 钉）。
pub const DISPATCH_SITES: [u32; 3] = [0x6f37_63f6, 0x6f37_63f9, 0x6f37_63fc];
/// movzx 字节表站／jmp 跳表站（E1i `dispatch_ins` 钉）。
pub const DISPATCH_MOVCVT_SITES: [u32; 2] = [0x6f37_6402, 0x6f37_6409];

// ===== .text 数据岛静态表（E1i 钉值逐项转录·探针 P 表同源） =====

/// switch 跳表 12 项（@0x6f376bf0：项 0=键态支·项 1..10=数字键臂·
/// 项 11=default 臂）。
pub const JUMP_TABLE: [u32; 12] = [
    0x6f37_693f,
    0x6f37_6410,
    0x6f37_6419,
    0x6f37_6422,
    0x6f37_642b,
    0x6f37_6434,
    0x6f37_643d,
    0x6f37_6446,
    0x6f37_644f,
    0x6f37_6458,
    0x6f37_6461,
    0x6f37_69b5,
];

/// 字节映射表 56 项（@0x6f376c20·索引=k−2）：0→跳表项 0（键 2）·
/// 1..10→数字键臂（键 0x30..0x39）·11→default（键 3..0x2f 共 45 键）。
pub const BYTE_TABLE: [u8; 56] = [
    0, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11,
    11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 1, 2,
    3, 4, 5, 6, 7, 8, 9, 10,
];

/// 十臂组号表（跳表项 1..10→`mov [ebp-0x10],组号` 立即数·E1i `arms`
/// 机读序）：0x30('0')→9·0x31('1')→0·…·0x39('9')→8。
pub const ARM_GROUPS: [u8; 10] = [9, 0, 1, 2, 3, 4, 5, 6, 7, 8];

// ===== (a) 键码→支路纯函数 =====

/// 键码派发支路（`[evt+0x10]` 键码 k 的产品面归属）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CtrlKeyRoute {
    /// 键态段（0x6f37693f）：k∈{0x112,0x113} 顶层直落，或 k==2 经字节表
    /// 表值 0→跳表项 0。
    KeyState,
    /// 数字键臂（0x6f376410..0x6f376461）：写组号 [ebp-0x10] 后走组写入/
    /// 快照键支（S1..S3·本模块不展开段内行为）。
    Digit {
        /// 控制组号（0..9）。
        group: u8,
    },
    /// default（臂 0x6f3769b5 或尾 0x6f3769b8）：不消费。
    Default,
}

/// 键码→支路（FUN_6f376360 头段判定序逐支转录）：
///
/// 判定序＝cmp k,0x113 ja default 尾 → 0x112/0x113 直落键态段 →
/// sub 2／cmp 0x37 ja default 尾（k−2 无符号；k<2 下溢同落）→
/// 字节表 [k−2] → 跳表 → 臂（表值 0=键态支·1..10=组号臂·11=default 臂）。
pub fn route_ctrl_key(key: u32) -> CtrlKeyRoute {
    // 顶层门：k>0x113 → default 尾（cmp 0x113/ja）。
    if key > KEY_STATE_DIRECT_MAX {
        return CtrlKeyRoute::Default;
    }
    // 0x112/0x113 不进表，直落键态段（cmp 0x112/jb 进表门外的带内支）。
    if key >= KEY_STATE_DIRECT_MIN {
        return CtrlKeyRoute::KeyState;
    }
    // 表门：k−2 无符号 >0x37 → default 尾（sub 2/cmp 0x37/ja；k∈{0,1}
    // 下溢为大无符号数同落此门）。
    let idx = key.wrapping_sub(2);
    if idx > BYTE_TABLE_INDEX_MAX {
        return CtrlKeyRoute::Default;
    }
    match BYTE_TABLE[idx as usize] {
        0 => CtrlKeyRoute::KeyState,
        // 表值 11 → 跳表项 11 → default 臂（0x6f3769b5，续落尾）。
        DEFAULT_TABLE_VALUE => CtrlKeyRoute::Default,
        v => CtrlKeyRoute::Digit {
            group: ARM_GROUPS[(v - 1) as usize],
        },
    }
}

/// 顶层键态带下界（k≥0x112 直落键态段；cmp 0x112 门）。
pub const KEY_STATE_DIRECT_MIN: u32 = 0x112;
/// 顶层键态带上界＝ja 门值（k>0x113 → default 尾）。
pub const KEY_STATE_DIRECT_MAX: u32 = 0x113;
/// 字节表索引上界（k−2 无符号 ≤0x37 进表；表长 56=0x38）。
pub const BYTE_TABLE_INDEX_MAX: u32 = 0x37;
/// default 表值（键 3..0x2f 共 45 键 → 跳表项 11）。
pub const DEFAULT_TABLE_VALUE: u8 = 11;

// ===== (b) 控制组写入契约常量面（定谳①-d） =====

/// 组号域（FUN_6f2753f0 `n≥0xa` 退出＝有效 0..9；**写入/快照原语域**
/// ——组唤回 FUN_6f379b40 域为 0..10 十一组〔[`super::selection::
/// GROUP_INDEX_MAX`]·组 10=空〕，两域不同原语不同界）。
pub const GROUP_WRITE_DOMAIN: u8 = 0xa;
/// 每组上限（FUN_6f2753f0 环 i<min(count,0xc)＝12 单位）。
pub const GROUP_CAP: u32 = 0xc;
/// 组槽 stride（快照/写入两区同为 n×20B＝(n×5)×4）。
pub const GROUP_SLOT_STRIDE: u32 = 0x14;
/// 快照读区基偏移（FUN_6f272320：this+(n×5+5)×4＝this+0x14+n×20）。
pub const GROUP_SNAPSHOT_REGION_OFF: u32 = 0x14;
/// 写入区基偏移（FUN_6f2753f0：this+(n×5+0x37)×4＝this+0xDC+n×20；
/// 与快照区恰差十组 0xC8）。
pub const GROUP_WRITE_REGION_OFF: u32 = 0xdc;
/// 快照区槽址（n<0xa → container+0x14+n×20；域外 None＝引擎退出支）。
/// `container`=[player+0x34] 选集容器基址（显式输入承载）。
pub fn snapshot_slot(container: u32, n: u8) -> Option<u32> {
    if n >= GROUP_WRITE_DOMAIN {
        return None;
    }
    Some(container + GROUP_SNAPSHOT_REGION_OFF + GROUP_SLOT_STRIDE * n as u32)
}

/// 写入区槽址（n<0xa → container+0xDC+n×20；域外 None）。
/// `container` 同 [`snapshot_slot`]。
pub fn write_slot(container: u32, n: u8) -> Option<u32> {
    if n >= GROUP_WRITE_DOMAIN {
        return None;
    }
    Some(container + GROUP_WRITE_REGION_OFF + GROUP_SLOT_STRIDE * n as u32)
}

/// 双击窗口（[0x6f950d88]=0.5f；`prev_time+0.5f>t` 判定第二比较项）。
pub const DOUBLE_CLICK_WINDOW: f32 = 0.5;
/// CSelectMode 双击账字段偏移：[this+0xc]=上次组号。
pub const PREV_GROUP_OFF: u32 = 0xc;
/// [this+0x10]=上次时刻（秒·GetTickCount×0.001f）。
pub const PREV_TIME_OFF: u32 = 0x10;
/// 命中复位值（[this+0xc]←−1·伪码 `0xffffffff`）。
pub const DOUBLE_CLICK_HIT_RESET: i32 = -1;

/// 组唤回双击账（CSelectMode [this+0xc]/[this+0x10] 两域的产品面；
/// 宿主对象不建模——字段更新规则逐支转录）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CtrlGroupDblClickState {
    /// 上次组号（命中复位 [`DOUBLE_CLICK_HIT_RESET`]）。
    pub prev_group: i32,
    /// 上次时刻（秒）。
    pub prev_time: f32,
}

impl Default for CtrlGroupDblClickState {
    fn default() -> Self {
        // 初值未在档（引擎 ctor 段未取）——零值承载，业务初态沿留。
        CtrlGroupDblClickState {
            prev_group: 0,
            prev_time: 0.0,
        }
    }
}

impl CtrlGroupDblClickState {
    /// 组唤回后的双击账更新（FUN_6f376360 S3 段两支转录）：
    ///
    /// 命中（`prev_group==组号 ∧ prev_time+0.5f>t`）→ `[this+0xc]=-1`
    /// （**复位不依赖主单位门**——伪码 dump：FUN_6f272380 非空 ∧
    /// FUN_6f037810 有效才走 FUN_6f34dae0 相机跟随，复位在其后无条件
    /// 执行）；返 true=命中（相机跟随副作用沿留·调用方承载）。
    /// 未命中 → `[this+0xc]=组号·[this+0x10]=t`；返 false。
    pub fn note(&mut self, group: u8, now: f32) -> bool {
        if self.prev_group == group as i32 && self.prev_time + DOUBLE_CLICK_WINDOW > now {
            self.prev_group = DOUBLE_CLICK_HIT_RESET;
            true
        } else {
            self.prev_group = group as i32;
            self.prev_time = now;
            false
        }
    }
}

// ===== (c) 组唤回契约常量与谓词面（可写刀⑧消费·E-0328 增补五十四定谳①：
// FUN_6f379b40 own-body 543 条 SEQ〔真界 1548B sha 4992b47e…〕·ev42 探针
// E1 gates 钉值同源；伪码 dump `evidence/parsers/_dump/e0260/0x6f379b40.c`
// 机读逐句） =====

/// 组号上界门站（ev42 gates `group_ja_site`）。
pub const RECALL_GROUP_JA_SITE: u32 = 0x6f37_9ba3;
/// 组号 unsigned ja 门跳转靶（>0xa 拒＝0..10 十一组；e0262 既档 join）。
pub const RECALL_GROUP_JA_TARGET: u32 = 0x6f37_9b7e;
/// 预算公式站（ev42 gates `budget_site`：q(0) 真→`mov eax,0xc; sub eax,esi`
/// ＝12−FUN_6f272610(sel)；假→else 臂 `mov [ebp-0x1c],0xc`）。
pub const RECALL_BUDGET_SITE: u32 = 0x6f37_9beb;
/// q(0) 谓词调用站（ev42 gates `q0_call`；q=FUN_6f0576f0 sink 链谓词）。
pub const RECALL_Q0_CALL_SITE: u32 = 0x6f37_9bdf;
/// 组内 TRef 数组取站（ev42 gates `snap34_call`＝FUN_6f272340·全镜像
/// caller 恰 1＝组唤回专用原语）。
pub const RECALL_SNAP34_CALL_SITE: u32 = 0x6f37_9c14;
/// 应用体站（ev42 gates `apply120_call`＝FUN_6f379120）。
pub const RECALL_APPLY120_CALL_SITE: u32 = 0x6f37_9e85;
/// 快照构建核站（ev42 gates `snap3c00_call`＝FUN_6f373c00·模式字节 3
/// 九参形；本体 2121B 未逐支＝选集容器接线沿留）。
pub const RECALL_SNAP3C00_CALL_SITE: u32 = 0x6f37_9eca;
/// wire 组唤回发送站（ev42 gates `wire_call`＝FUN_6f69f8d0·全镜像
/// caller 恰 1＝0x18 包装族 join）。
pub const RECALL_WIRE_CALL_SITE: u32 = 0x6f37_a051;
/// Realize 站（ev42 gates `realize_call`＝FUN_6f2735e0）。
pub const RECALL_REALIZE_CALL_SITE: u32 = 0x6f37_a05e;
/// 刷新站（ev42 gates `refresh_call`＝FUN_6f3599f0）。
pub const RECALL_REFRESH_CALL_SITE: u32 = 0x6f37_a065;
/// slot101 总装虚调站（ev42 gates `slot101_call`＝vt+0x194 间接站·
/// 首单位 (1,1,0,0,-1) 形）。
pub const RECALL_SLOT101_SITE: u32 = 0x6f37_a02e;
/// 三数组释放 tag 槽（ev42 gates `tag`＝Ordinal_403 free 的 TD 描述符）。
pub const RECALL_AGENT_PTR_TAG: u32 = 0x6fb8_2838;
/// 释放元素类型描述符串（ev42 gates `tag_td`＝CAgentPtr<CUnit> 引计数
/// 智能指针·dec→0→vt[0]() 析构机证）。
pub const RECALL_AGENT_PTR_TD: &str = ".?AV?$CAgentPtr@VCUnit@@@@";

/// 组唤回关键 callee 全镜像 E8 caller 计数（ev42 `key_callers` 六项）。
pub const RECALL_KEY_CALLERS: [(&str, u32); 6] = [
    ("0x6f1ccf30", 51),
    ("0x6f24a530", 33),
    ("0x6f272380", 45),
    ("0x6f30e9a0", 124),
    ("0x6f34f3a0", 479),
    ("0x6f3a7730", 20),
];

/// 子选择旗 f4 提取（[u+0x5c]>>4&1）。
pub fn recall_flag_f4(field_5c: u32) -> bool {
    (field_5c >> 4) & 1 != 0
}

/// 子选择旗 f5 提取（[u+0x60]>>5&1）。
pub fn recall_flag_f5(field_60: u32) -> bool {
    (field_60 >> 5) & 1 != 0
}

/// 主环逐元素前置门读数（句柄/tag/活性·伪码 L91-96 三级）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecallScanPre {
    /// FUN_6f037350 句柄解析非零。
    pub handle_resolved: bool,
    /// [obj+0xc]=='lga+'（0x2b61676c）tag 门。
    pub is_live_agile: bool,
    /// [obj+0x20]==0 活性门。
    pub obj_active: bool,
}

/// 主环逐元素门族读数（伪码 L98-104 谓词输入·显式承载）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecallScanGateReadings {
    /// vt+0x13c()==0 未死。
    pub alive: bool,
    /// byte[u+0x20]&1 != 0（选择带 bit0）。
    pub sel_bit0_set: bool,
    /// f4=[u+0x5c]>>4&1。
    pub f4: bool,
    /// f5=[u+0x60]>>5&1。
    pub f5: bool,
    /// FUN_6f1ccf30(vt+0xec(), byte[player+0x30])!=0 归属门。
    pub owner_match: bool,
}

/// 主环逐元素支路（FUN_6f379b40 主环·伪码机读）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecallScanArm {
    /// 前置门败（句柄解析败／tag 败／活性门败）＝**零操作跳下一元素**
    /// （不落门败臂·不置失败旗）。
    Skip,
    /// 门族过∧归属门过∧f4==0＝收 u 自身（无查重·FUN_6f24a530 槽取＋
    /// FUN_6f1bde60 append）。
    CollectSelf,
    /// 门族过∧归属门过∧f4!=0＝收 FUN_6f46ffc0() 子选择目标 u2
    /// （FUN_6f037810 有效∧查重未命中才 append·查重遍历收集数组）。
    CollectSubtarget,
    /// 门族败／死亡／归属门败＝**门败臂** FUN_6f274c60(u, race, 0, 1)
    /// ＋失败旗 [ebp-0x30]=1。
    GateFail,
}

/// 主环逐元素判定（FUN_6f379b40 伪码 L100-134 控制流逐句转录）：
///
/// 门族＝**OR 组合**（未死 ∧ (bit0==0 ∨ f4 ∨ f5)）→ 归属门 → 双臂
/// 收集（f4 分流）。**单收集数组两臂 append**——`f4 真→容器 A／假→
/// 容器 B` 为取证正文双臂标签，伪码机读两臂 append 同一数组（查重仅
/// f4!=0 臂有）。
pub fn recall_scan_arm(pre: &RecallScanPre, gate: &RecallScanGateReadings) -> RecallScanArm {
    if !pre.handle_resolved || !pre.is_live_agile || !pre.obj_active {
        return RecallScanArm::Skip;
    }
    if gate.alive && (!gate.sel_bit0_set || gate.f4 || gate.f5) {
        if gate.owner_match {
            if gate.f4 {
                RecallScanArm::CollectSubtarget
            } else {
                RecallScanArm::CollectSelf
            }
        } else {
            RecallScanArm::GateFail
        }
    } else {
        RecallScanArm::GateFail
    }
}

/// 模式字节 3 单目标保持臂六重门读数（伪码 L221-229·FUN_6f373c00
/// 回写模式==3 支）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeepSingleGateReadings {
    /// 应用数组恰 1（local_48==1）。
    pub collect_count_eq1: bool,
    /// ==FUN_6f272380() 主单位 getter 结果（旧选首项）。
    pub equals_prev_first: bool,
    /// FUN_6f037810 有效。
    pub valid: bool,
    /// vt+0x1b0() 非零。
    pub vt1b0_nonzero: bool,
    /// byte[u+0x20]&1==0（**==0 通过·与主环 OR 组合不同向**）。
    pub bit20_clear: bool,
    /// byte[u+0x5c]&0x10==0（f4 位清）。
    pub bit5c_bit4_clear: bool,
    /// byte[u+0x60]&0x20==0（f5 位清）。
    pub bit60_bit5_clear: bool,
    /// FUN_6f1ccf30(vt+0xec(), byte[player+0x30])!=0 归属门。
    pub owner_match: bool,
}

/// 模式字节 3 保持臂判定（六重门全过＝保持：FUN_6f271ab0(race, 该单位)；
/// 任一败＝清除环（FUN_6f34f3a0+FUN_6f3a7730 到清完）→
/// FUN_6f271ab0(race, NULL)）。
pub fn keep_single_gate(g: &KeepSingleGateReadings) -> bool {
    g.collect_count_eq1
        && g.equals_prev_first
        && g.valid
        && g.vt1b0_nonzero
        && g.bit20_clear
        && g.bit5c_bit4_clear
        && g.bit60_bit5_clear
        && g.owner_match
}

/// wire 组唤回发送条件（伪码 L276-280：FUN_6f2758f0 后 失败旗==0 才
/// FUN_6f69f8d0；FUN_6f2735e0 Realize 实参＝失败旗==0 布尔）。
pub fn recall_wire_send_on_no_fail(fail_flag: bool) -> bool {
    !fail_flag
}

// ===== (d) 组唤回/写入运行期接线（R582 沿留⑤消费·R580 沿留③域·对账式
// 挂接＝产品承载点对合证据序；wire「组号+4」/pair 映射语义未证＝显式
// 实参承载·沿留不猜） =====

/// 组唤回产品流（FUN_6f376360 S3 段产品序·证据闭合三段）：
/// ①三门＋预算＝[`recall`]（FUN_6f379b40 门族/预算/kind3 提交承载）；
/// ②Err＝组唤回返 0 形（调用方不做双击）；
/// ③Ok→双击账更新 [`CtrlGroupDblClickState::note`]（t=`now` 显式承载＝
/// FUN_6f154da0() GetTickCount×0.001f 产品供给）；返
/// [`RecallFlowOutcome`]（含命中标志）。
///
/// **相机跟随副作用不在此承载**——命中后由调用方经
/// [`camera_follow_on_hit`] 消费（FUN_6f34dae0 门链产品化·相机对象在
/// camstate 域）；wire 0x18 发送＝调用方经
/// `selection::enqueue_select_control_group`（byte 实参显式承载＝
/// 「组号+4」语义未证沿留·R582 沿留③）。
pub fn recall_flow(
    groups: &GroupStore,
    selection: &mut SelectionSet,
    dbl: &mut CtrlGroupDblClickState,
    index: u8,
    gate: &RecallGateReadings,
    now: f32,
) -> Result<RecallFlowOutcome, RecallReject> {
    let outcome = recall(groups, selection, index, gate)?;
    let dbl_hit = dbl.note(index, now);
    Ok(RecallFlowOutcome { outcome, dbl_hit })
}

/// 组唤回产品流结果（FUN_6f376360 S3 段两支审计面）。
#[derive(Debug, Clone, PartialEq)]
pub struct RecallFlowOutcome {
    /// 组唤回结果（读取/预算/应用报告）。
    pub outcome: RecallOutcome,
    /// 双击命中标志（true＝同组窗内重按——相机跟随消费入口）。
    pub dbl_hit: bool,
}

/// 相机跟随门链读数（FUN_6f34dae0·e0340:564 机读逐句）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CameraFollowGateReadings {
    /// 相机对象槽门（FUN_6f343250([CGameUI+0x254]) 非零＝target 门）。
    pub camera_present: bool,
    /// 句柄解析（FUN_6f037350 句柄体非零）。
    pub handle_resolved: bool,
    /// [h+0xc]=='lga+'（E-0319 join）。
    pub is_live_agile: bool,
    /// [h+0x20]==0 活性门。
    pub obj_active: bool,
    /// vt+0x100(0,4)!=0。
    pub vt100_nonzero: bool,
}

/// 相机跟随门链（FUN_6f34dae0 前置五门逐句转录）。
pub fn camera_follow_gate(g: &CameraFollowGateReadings) -> bool {
    g.camera_present && g.handle_resolved && g.is_live_agile && g.obj_active && g.vt100_nonzero
}

/// 双击命中相机跟随消费面（FUN_6f376360 S3 命中支＝主单位门
/// FUN_6f272380 非空 ∧ FUN_6f037810 有效→FUN_6f34dae0 相机跟随·
/// e0340:564；产品承载＝门链过→单位位置显式输入→`pan` 回调
/// （camstate 域 `camera.pan_to`＝PanCameraTo 产品面））。返 true＝
/// 跟随已触发；`unit_pos`=None（主单位门败）或门链败＝如实 false。
pub fn camera_follow_on_hit(
    hit: bool,
    gate: &CameraFollowGateReadings,
    unit_pos: Option<(f32, f32)>,
    pan: &mut dyn FnMut(f32, f32) -> bool,
) -> bool {
    if hit && camera_follow_gate(gate) {
        if let Some((x, y)) = unit_pos {
            return pan(x, y);
        }
    }
    false
}

/// 控制组写入拒绝（产品链两钳＋wire 面）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DefineReject {
    /// 组号域外（n≥GROUP_WRITE_DOMAIN＝FUN_6f2753f0 退出支·审计面经
    /// `Ok(None)` 承载·此变体留类型完备）。
    GroupOutOfRange,
    /// 组存储 assign 拒（selection 域域外＝同组号域门）。
    StoreReject,
    /// wire 0x17 入队拒（outbox 链路态）。
    WireEnqueue(OutboxReject),
}

/// 控制组写入产品链（FUN_6f376360 S1 写组支＝FUN_6f2753f0 写入原语
/// 83B/38 产品面）：①组号域钳制（n<GROUP_WRITE_DOMAIN＝0..9）；
/// ②每组上限钳制（GROUP_CAP=0xc＝环 i<min(count,0xc) 逐个加入形）；
/// ③存储覆写＝`GroupStore::assign`；④wire 0x17 入队＝
/// `enqueue_define_control_group`（`wire_mode`/`pairs` 显式承载——
/// FUN_6f69f5f0(组号,&B) 的载荷 pair 构造语义未证＝不猜·调用方按
/// 证据钉值供给）。`Ok(None)`＝域外未写（引擎退出支审计面）。
pub fn define_control_group_with_wire(
    groups: &mut GroupStore,
    selection: &SelectionSet,
    n: u8,
    outbox: &mut CommandOutbox,
    wire_mode: u8,
    pairs: &[WirePair],
    readings: &SendGateReadings,
) -> Result<Option<OutboundEntry>, DefineReject> {
    if n >= GROUP_WRITE_DOMAIN {
        return Ok(None);
    }
    let capped: Vec<SelectionMember> = selection
        .members()
        .iter()
        .take(GROUP_CAP as usize)
        .copied()
        .collect();
    groups.assign(n, &capped).ok_or(DefineReject::StoreReject)?;
    match enqueue_define_control_group(outbox, wire_mode, pairs, readings) {
        Ok(entry) => Ok(Some(entry)),
        Err(e) => Err(DefineReject::WireEnqueue(e)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 十臂组号（E1i `arms` 机读序逐项：跳表项 1..10→组号 9,0,..,8）。
    #[test]
    fn digit_arms_group_numbers() {
        let expect = [9u8, 0, 1, 2, 3, 4, 5, 6, 7, 8];
        assert_eq!(
            ARM_GROUPS, expect,
            "E1i arms 机读序 0x30('0')→9..0x39('9')→8"
        );
        // 键→组号全向量。
        for (i, &g) in ARM_GROUPS.iter().enumerate() {
            let key = 0x30 + i as u32;
            assert_eq!(
                route_ctrl_key(key),
                CtrlKeyRoute::Digit { group: g },
                "k={key:#x} → 组 {g}（E1i keymap）"
            );
        }
    }

    /// 表/直落两形键态支与 default 全支路。
    #[test]
    fn key_state_and_default_routes() {
        // 顶层直落键态段。
        assert_eq!(
            route_ctrl_key(0x112),
            CtrlKeyRoute::KeyState,
            "0x112 顶层直落"
        );
        assert_eq!(
            route_ctrl_key(0x113),
            CtrlKeyRoute::KeyState,
            "0x113 顶层直落"
        );
        // 键 2 表值 0 → 跳表项 0 键态支。
        assert_eq!(
            route_ctrl_key(2),
            CtrlKeyRoute::KeyState,
            "键 2 表值 0→跳表项 0"
        );
        // default 全形：顶层 ja（>0x113）、表门 ja（下溢/越界）、表值 11。
        assert_eq!(
            route_ctrl_key(0x114),
            CtrlKeyRoute::Default,
            ">0x113 顶层 ja"
        );
        assert_eq!(route_ctrl_key(0), CtrlKeyRoute::Default, "k−2 下溢 ja");
        assert_eq!(route_ctrl_key(1), CtrlKeyRoute::Default, "k−2 下溢 ja");
        assert_eq!(
            route_ctrl_key(3),
            CtrlKeyRoute::Default,
            "表值 11→default 臂"
        );
        assert_eq!(
            route_ctrl_key(0x2f),
            CtrlKeyRoute::Default,
            "0x2f 表值 11（表门带内末键）"
        );
        assert_eq!(
            route_ctrl_key(0x3a),
            CtrlKeyRoute::Default,
            "0x3a−2=0x38>0x37 ja"
        );
        assert_eq!(route_ctrl_key(0x111), CtrlKeyRoute::Default, "0x111 表门外");
    }

    /// 字节表直方图与跳表 12 项（E1i 钉值逐项）。
    #[test]
    fn tables_match_pins() {
        assert_eq!(JUMP_TABLE[0], KEY_STATE_ENTRY, "跳表项 0=键态支 0x6f37693f");
        assert_eq!(
            JUMP_TABLE[11], DEFAULT_ARM,
            "跳表项 11=default 臂 0x6f3769b5"
        );
        // 直方图 {0:1·1..10:各 1·11:45}。
        let mut hist = std::collections::BTreeMap::new();
        for &v in &BYTE_TABLE {
            *hist.entry(v).or_insert(0u32) += 1;
        }
        let expect: Vec<(u8, u32)> = (0..=10).map(|v| (v, 1)).chain([(11u8, 45)]).collect();
        let got: Vec<(u8, u32)> = hist.into_iter().collect();
        assert_eq!(got, expect, "E1i byte_table_hist {{0:1,1..10:各1,11:45}}");
        // 键→[表值,跳表目标]（E1i keymap 全 10 键）。
        for i in 0..10u32 {
            let key = 0x30 + i;
            let ti = BYTE_TABLE[(key - 2) as usize] as usize;
            assert!(
                (1..=10).contains(&ti),
                "k={key:#x} 表值 {ti}∈1..10（E1i keymap）"
            );
            assert_eq!(
                JUMP_TABLE[ti],
                0x6f37_6410 + 9 * (ti as u32 - 1),
                "k={key:#x} 跳表目标"
            );
        }
    }

    /// 槽址算术（原体 (n×5+K)×4 形态·域外 None）。
    #[test]
    fn slot_arithmetic() {
        // 快照槽：n=0→0x14·n=1→0x28·n=9→0x14+0xB4=0xC8。
        assert_eq!(snapshot_slot(0x1000_0000, 0), Some(0x1000_0014));
        assert_eq!(snapshot_slot(0x1000_0000, 1), Some(0x1000_0028));
        assert_eq!(snapshot_slot(0x1000_0000, 9), Some(0x1000_00c8));
        // 写入槽：n=0→0xDC·n=1→0xF0·n=9→0xDC+0xB4=0x190。
        assert_eq!(write_slot(0x1000_0000, 0), Some(0x1000_00dc));
        assert_eq!(write_slot(0x1000_0000, 1), Some(0x1000_00f0));
        assert_eq!(write_slot(0x1000_0000, 9), Some(0x1000_0190));
        // 与快照区恰差十组 0xC8。
        assert_eq!(
            GROUP_WRITE_REGION_OFF - GROUP_SNAPSHOT_REGION_OFF,
            0xc8,
            "两区偏移差 0xC8（十组）"
        );
        // 域外（n=0xa=GROUP_WRITE_DOMAIN）None＝引擎退出支。
        assert_eq!(snapshot_slot(0, GROUP_WRITE_DOMAIN), None);
        assert_eq!(write_slot(0, GROUP_WRITE_DOMAIN), None);
        assert_eq!(snapshot_slot(0, 0xff), None);
        assert_eq!(write_slot(0, 0xff), None);
    }

    /// 双击账两支（伪码 dump 机读：命中复位不依赖主单位门·未命中记账）。
    #[test]
    fn double_click_two_branches() {
        let mut st = CtrlGroupDblClickState::default();
        // 未命中（首按）：记组号+时刻。
        assert!(!st.note(3, 100.0));
        assert_eq!(st.prev_group, 3);
        assert_eq!(st.prev_time, 100.0);
        // 命中：同组 ∧ t<prev+0.5 → 复位 −1。
        assert!(st.note(3, 100.4));
        assert_eq!(st.prev_group, DOUBLE_CLICK_HIT_RESET);
        // 复位后同组不再命中（−1≠组号）。
        assert!(!st.note(3, 100.5));
        assert_eq!(st.prev_group, 3, "复位后再按=记新账");
        // 恰等窗沿不命中（严格 <：t==prev+0.5 落 else）。
        assert!(!st.note(3, 101.0));
        assert_eq!(st.prev_group, 3);
        assert_eq!(st.prev_time, 101.0);
        // 异组不命中。
        assert!(!st.note(4, 101.0));
        assert_eq!(st.prev_group, 4);
    }

    /// 主环门族真值表（伪码 L100-134 机读·OR 组合＋前置门 Skip＋单收集
    /// 数组两臂）。
    #[test]
    fn recall_scan_arm_truth_table() {
        let pre_ok = RecallScanPre {
            handle_resolved: true,
            is_live_agile: true,
            obj_active: true,
        };
        // 前置门逐级败＝Skip（零操作·不落门败臂·不置失败旗）。
        for pre in [
            RecallScanPre {
                handle_resolved: false,
                is_live_agile: true,
                obj_active: true,
            },
            RecallScanPre {
                handle_resolved: true,
                is_live_agile: false,
                obj_active: true,
            },
            RecallScanPre {
                handle_resolved: true,
                is_live_agile: true,
                obj_active: false,
            },
        ] {
            let g = RecallScanGateReadings {
                alive: true,
                sel_bit0_set: false,
                f4: false,
                f5: false,
                owner_match: true,
            };
            assert_eq!(
                recall_scan_arm(&pre, &g),
                RecallScanArm::Skip,
                "前置门败=Skip"
            );
        }
        let mk = |alive, b0, f4, f5, own| RecallScanGateReadings {
            alive,
            sel_bit0_set: b0,
            f4,
            f5,
            owner_match: own,
        };
        // OR 组合：bit0 清∨f4∨f5 任一真即过（未死前提）。
        assert_eq!(
            recall_scan_arm(&pre_ok, &mk(true, false, false, false, true)),
            RecallScanArm::CollectSelf,
            "bit0 清＝门族过·f4 假=收自身"
        );
        assert_eq!(
            recall_scan_arm(&pre_ok, &mk(true, true, false, false, true)),
            RecallScanArm::GateFail,
            "bit0 置∧f4=f5=0＝门族败"
        );
        assert_eq!(
            recall_scan_arm(&pre_ok, &mk(true, true, true, false, true)),
            RecallScanArm::CollectSubtarget,
            "f4 真=子选择臂"
        );
        assert_eq!(
            recall_scan_arm(&pre_ok, &mk(true, true, false, true, true)),
            RecallScanArm::CollectSelf,
            "f5 真=门族过·f4 假=收自身"
        );
        assert_eq!(
            recall_scan_arm(&pre_ok, &mk(false, false, false, false, true)),
            RecallScanArm::GateFail,
            "死亡=门败臂"
        );
        assert_eq!(
            recall_scan_arm(&pre_ok, &mk(true, false, false, false, false)),
            RecallScanArm::GateFail,
            "归属败=门败臂"
        );
        // f4/f5 提取位面（[u+0x5c]>>4&1／[u+0x60]>>5&1）。
        assert!(recall_flag_f4(0x10));
        assert!(!recall_flag_f4(0x0f));
        assert!(recall_flag_f5(0x20));
        assert!(!recall_flag_f5(0x1f));
    }

    /// 模式字节 3 保持臂六重门极性（伪码 L221-229·==0 通过）＋wire 条件。
    #[test]
    fn keep_single_gate_polarity() {
        let full = KeepSingleGateReadings {
            collect_count_eq1: true,
            equals_prev_first: true,
            valid: true,
            vt1b0_nonzero: true,
            bit20_clear: true,
            bit5c_bit4_clear: true,
            bit60_bit5_clear: true,
            owner_match: true,
        };
        assert!(keep_single_gate(&full), "六重全过=保持");
        // 每一重翻转＝败（全清极性·与主环 OR 组合不同向）。
        let mut g;
        g = full;
        g.collect_count_eq1 = false;
        assert!(!keep_single_gate(&g), "数组计数≠1");
        g = full;
        g.equals_prev_first = false;
        assert!(!keep_single_gate(&g), "≠旧选首项");
        g = full;
        g.valid = false;
        assert!(!keep_single_gate(&g), "无效");
        g = full;
        g.vt1b0_nonzero = false;
        assert!(!keep_single_gate(&g), "vt+0x1b0()==0");
        g = full;
        g.bit20_clear = false;
        assert!(!keep_single_gate(&g), "byte[+0x20]&1 置");
        g = full;
        g.bit5c_bit4_clear = false;
        assert!(!keep_single_gate(&g), "byte[+0x5c]&0x10 置");
        g = full;
        g.bit60_bit5_clear = false;
        assert!(!keep_single_gate(&g), "byte[+0x60]&0x20 置");
        g = full;
        g.owner_match = false;
        assert!(!keep_single_gate(&g), "归属败");
        // wire 发送条件（失败旗==0 才发）。
        assert!(recall_wire_send_on_no_fail(false));
        assert!(!recall_wire_send_on_no_fail(true));
    }

    /// 组唤回产品流（recall_flow 三段序：门拒不碰双击账·Ok 更新+命中标志）。
    #[test]
    fn recall_flow_sequence() {
        use super::super::selection::{
            GroupStore, RecallGateReadings, RecallReject, SelectionMember, SelectionSet,
        };
        let groups = GroupStore::new();
        let mut members5 = SelectionSet::new();
        members5.apply_with_budget(
            &super::super::selection::SelectionSnapshot::from_members(
                &(1..=5).map(SelectionMember).collect::<Vec<_>>(),
            ),
            0,
            1,
            12,
        );
        // 门拒（UI 不活跃）＝Err 且双击账未动。
        let mut dbl = CtrlGroupDblClickState::default();
        let err = recall_flow(
            &groups,
            &mut members5,
            &mut dbl,
            3,
            &RecallGateReadings {
                ui_active: false,
                replay_active: false,
                modal_gate_open: true,
            },
            100.0,
        );
        assert!(matches!(err, Err(RecallReject::UiInactive)), "门拒形");
        assert_eq!(dbl.prev_group, 0, "门拒不碰双击账");
        // Ok（模态门开·现选 5）＝预算 7＋双击账记账。
        let out = recall_flow(
            &groups,
            &mut members5,
            &mut dbl,
            3,
            &RecallGateReadings {
                ui_active: true,
                replay_active: false,
                modal_gate_open: true,
            },
            100.0,
        )
        .expect("三门过");
        assert_eq!(out.outcome.budget, 7, "预算 12−5=7");
        assert!(!out.dbl_hit, "首按不命中");
        assert_eq!(dbl.prev_group, 3);
        // 窗内同组重按＝命中。
        let out2 = recall_flow(
            &groups,
            &mut members5,
            &mut dbl,
            3,
            &RecallGateReadings {
                ui_active: true,
                replay_active: false,
                modal_gate_open: true,
            },
            100.3,
        )
        .expect("三门过");
        assert!(out2.dbl_hit, "窗内同组命中");
        assert_eq!(dbl.prev_group, DOUBLE_CLICK_HIT_RESET);
    }

    /// 相机跟随门链＋消费面（FUN_6f34dae0 五门＋主单位门产品化）。
    #[test]
    fn camera_follow_gate_and_consume() {
        let full = CameraFollowGateReadings {
            camera_present: true,
            handle_resolved: true,
            is_live_agile: true,
            obj_active: true,
            vt100_nonzero: true,
        };
        assert!(camera_follow_gate(&full), "五门全过");
        for k in 0..5 {
            let mut g = full;
            match k {
                0 => g.camera_present = false,
                1 => g.handle_resolved = false,
                2 => g.is_live_agile = false,
                3 => g.obj_active = false,
                _ => g.vt100_nonzero = false,
            }
            assert!(!camera_follow_gate(&g), "第 {k} 门翻转＝败");
        }
        // 消费面：命中∧门过∧位置在档→pan 触发。
        let mut called = 0u32;
        let fired = camera_follow_on_hit(true, &full, Some((10.0, 20.0)), &mut |x, y| {
            called += 1;
            assert_eq!((x, y), (10.0, 20.0));
            true
        });
        assert!(fired && called == 1, "命中跟随触发一次");
        // 未命中＝不触发。
        assert!(!camera_follow_on_hit(
            false,
            &full,
            Some((1.0, 2.0)),
            &mut |_, _| true
        ));
        // 门败＝不触发。
        let mut broken = full;
        broken.obj_active = false;
        assert!(!camera_follow_on_hit(
            true,
            &broken,
            Some((1.0, 2.0)),
            &mut |_, _| true
        ));
        // 主单位门败（位置 None）＝不触发。
        assert!(!camera_follow_on_hit(true, &full, None, &mut |_, _| true));
    }

    /// 控制组写入产品链（域钳/cap 钳/assign/wire 显式承载）。
    #[test]
    fn define_control_group_with_wire_sequence() {
        use super::super::selection::{SelectionMember, SelectionSet, WirePair};
        use crate::netcmd::chain::{CommandOutbox, SendGateReadings};
        let mut groups = GroupStore::new();
        // 域外（n=0xa）＝Ok(None) 引擎退出支·不写不发送。
        let mut ob0 = CommandOutbox::new();
        let sel0 = SelectionSet::new();
        let r0 = define_control_group_with_wire(
            &mut groups,
            &sel0,
            GROUP_WRITE_DOMAIN,
            &mut ob0,
            0,
            &[],
            &SendGateReadings::OPEN,
        )
        .expect("域外审计面");
        assert_eq!(r0, None, "域外＝未写未发送");
        // 域内：15 成员→cap 钳 12→assign 组 3＋0x17 入队（pairs 显式供给）。
        let members15: Vec<SelectionMember> = (1..=15).map(SelectionMember).collect();
        let mut sel15 = SelectionSet::new();
        sel15.apply_with_budget(
            &super::super::selection::SelectionSnapshot::from_members(&members15),
            0,
            1,
            15,
        );
        let pairs: Vec<WirePair> = (1..=12).map(|i| WirePair { a: i, b: 0 }).collect();
        let mut ob1 = CommandOutbox::new();
        let r1 = define_control_group_with_wire(
            &mut groups,
            &sel15,
            3,
            &mut ob1,
            3,
            &pairs,
            &SendGateReadings::OPEN,
        )
        .expect("域内写入+入队");
        assert!(r1.is_some(), "0x17 已入队");
        let stored = groups.read(3).expect("组 3 已写");
        assert_eq!(stored.members().len(), 12, "cap 钳 12（15→12）");
        assert_eq!(stored.members()[0], SelectionMember(1), "保序取前 12");
        assert_eq!(stored.members()[11], SelectionMember(12));
        // 发送门关＝WireEnqueue 拒（存储已写＝引擎序：写入在 wire 前）。
        let mut ob2 = CommandOutbox::new();
        let r2 = define_control_group_with_wire(
            &mut groups,
            &sel15,
            4,
            &mut ob2,
            4,
            &pairs,
            &SendGateReadings {
                slot_match: true,
                state_record: 1,
                queried_nonempty: true,
            },
        );
        assert!(
            matches!(r2, Err(DefineReject::WireEnqueue(_))),
            "门关入队拒"
        );
    }
}
