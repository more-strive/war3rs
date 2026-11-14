//! 消息泵 + 引擎预滤 + UI 键路由分发器 + CGlueMgr 投递链——契约层产品化
//! （`window::pump`，E-0104；零桥写码刀，纯消费在库证据）。
//!
//! 证据链：E-0087（`evidence/summaries/e0061-msg-dispatch.txt`：第二经典泵
//! `FUN_6f15336e..0x6f15347e` 91 指令逐行 + 分发器 `FUN_6f14e350` 115 指令
//! 逐行）+ E-0094（`evidence/summaries/e0094-event-dispatch.txt`：预滤
//! `FUN_6f14db00`、投递链槽4/5/观察者哈希、跳表 15 路字节表）+ 五件 raw
//! 伪码逐行复读（`out-…-e94a…` 19 体 / `e94b` `FUN_6f0562e0` / `e94c`
//! `FUN_6f056300`/`FUN_6f14b050` / `e94e` `FUN_6f056340`）；消费勘误三则与
//! 逐分支证据指认见 `docs/evidence/e0104.md`。
//!
//! 结构（默认档纯契约：trait + 基体函数 + 常量锚；记录实现属测试设施，
//! win32 真消息循环接线属 E-0099 未决②沿）：
//! - [`targets`]：VA/字段/常量锚（防漂移）；
//! - [`UiMsg`]：MSG 布局投影（E-0087 ①）；
//! - [`run_pump`]：第二经典泵循环体逐分支转录；
//! - [`engine_prefilter`]：`FUN_6f14db00` 预滤链转录；
//! - [`ui_dispatch`]：`FUN_6f14e350` 分发器转录（跳表字节表在码）；
//! - [`deliver_event`]/[`slot4_deliver_base`]/[`slot5_dispatch_base`]/
//!   [`ObserverModel`]：CGlueMgr 投递链基体（槽14-24 别名→槽4→槽5→观察者哈希）。
//!
//! **未证处不实现**（e0104.md 未决①-⑧；②③④⑤⑥⑦⑧已由 E-0115/E-0117
//! 钉死——观察者布局级产品化归 `window::observer`〔E-0133〕、泵尾环形
//! 队列/空闲链/预滤三查询/修饰键语义本文件 E-0137 段承载）：仅剩泵外框
//! 入口（`[ebp+8/0xc/0x10]`、`[ebp-0x10]` 未定界——以宿主态透传，未决①）
//! 与其业务命名——调用形状按锚记录，语义不猜。

use std::collections::VecDeque;

use super::wndproc::msg as wmsg;

// ===== 子模块（2026-11-14 规范一致性重构拆出；crate::window::pump::* 经 re-export 路径零变） =====

pub mod deliver;
pub mod prefilter;
pub mod uidispatch;

pub use deliver::*;
pub use prefilter::*;
pub use uidispatch::*;

/// 调用目标 VA/字段/常量锚（raw 伪码与汇编逐值；契约常量，不做 FFI）。
pub mod targets {
    // ---- 第二经典泵（E-0087 ②；e0061-msg-dispatch.txt §② 汇编逐行） ----
    /// 泵循环头 `FUN_6f15336e`（跳入式，ebp 帧属外框）。
    pub const PUMP_LOOP: usize = 0x6F15_336E;
    /// 泵 span 末（`..0x6f15347e`，91 指令，3 ret）。
    pub const PUMP_SPAN_END: usize = 0x6F15_347E;
    /// `[0x6f94e884]` = PeekMessageA 导入 thunk。
    pub const PEEK_MESSAGE: usize = 0x6F94_E884;
    /// `[0x6f94e850]` = GetMessageA 导入 thunk。
    pub const GET_MESSAGE: usize = 0x6F94_E850;
    /// `[0x6f94e854]` = TranslateMessage 导入 thunk。
    pub const TRANSLATE_MESSAGE: usize = 0x6F94_E854;
    /// `[0x6f94e858]` = DispatchMessageA 导入 thunk。
    pub const DISPATCH_MESSAGE: usize = 0x6F94_E858;
    /// 退出对 A `0x6fbdab7c`（每步复查的 cmp 前项）。
    pub const EXIT_PAIR_HEAD: usize = 0x6FBD_AB7C;
    /// 退出对 B `0x6fbdab78`（环形记录队列填充界——E-0117 事实②定案；
    /// 写方=泵外框，业务命名归 harness）。
    pub const EXIT_PAIR_TAIL: usize = 0x6FBD_AB78;
    /// WM_QUIT 路宿主态槽写入值（raw `mov [edi],0xe`，在泵 span 内）。
    pub const QUIT_STATE_SLOT: u32 = 0xE;
    /// PeekMessageA 移除标志实参 0（PM_NOREMOVE 探询）。
    pub const PEEK_FLAGS: u32 = 0;
    /// 空闲链门 `0x6fb673ec`（==0 才走链，raw `cmp [0x6fb673ec],0 / jne`）。
    pub const IDLE_FLAG: usize = 0x6FB6_73EC;
    /// 空闲链探针 `FUN_6f155870` = 读空闲件表头 `[0x6fb684c8]`（E-0117 事实③）。
    pub const IDLE_PROBE: usize = 0x6F15_5870;
    /// 空闲链工作体一 `FUN_6f1552e0` = 读 `[0x6fbdac04]`（E-0117 事实③）。
    pub const IDLE_WORK_A: usize = 0x6F15_52E0;
    /// 空闲链工作体二 `FUN_6f155860` = `Sleep(ecx)`（IAT 0x6f94e188——
    /// 空闲轮询节流兜底，E-0117 事实③）。
    pub const IDLE_WORK_B: usize = 0x6F15_5860;
    /// 出环尾序一 `FUN_6f1536d0`（ecx=3=字段序→写槽+0x10 第五字段、
    /// edx=[ebp-0x10]=值；追赶填充——E-0117 事实②定案，模型见 [`RingLog16`]）。
    pub const PUMP_TAIL_PRE: usize = 0x6F15_36D0;
    /// 出环尾序二 `FUN_6f1535a0`（thiscall，实参=[ebp+8/0xc/0x10]=五出参；
    /// 环形队列弹出——E-0117 事实②定案，模型见 [`RingLog16::pop`]）。
    pub const PUMP_TAIL_HOST: usize = 0x6F15_35A0;
    /// 尾序一固定实参（raw `mov ecx,3`）。
    pub const PUMP_TAIL_PRE_ECX: usize = 3;

    // ---- 引擎预滤（E-0094 ③；e94a raw FUN_6f14db00 伪码逐行） ----
    /// 引擎预滤 `FUN_6f14db00`（泵经 ecx 传 msg 调用）。
    pub const ENGINE_PREFILTER: usize = 0x6F14_DB00;
    /// `DAT_6fbda9c8` 总门（0=关：返 0，无任何调用）。
    pub const PREFILTER_TOTAL_GATE: usize = 0x6FBD_A9C8;
    /// `DAT_6fb66fa4` 加速键段使能位（raw 伪码直读；摘要未列）。
    pub const PREFILTER_ACCEL_ENABLE: usize = 0x6FB6_6FA4;
    /// `DAT_6fbda9e4` 加速键表计数（raw 每轮重读）。
    pub const PREFILTER_ACCEL_COUNT: usize = 0x6FBD_A9E4;
    /// `DAT_6fbda9e8` 加速键表基址（项为指针）。
    pub const PREFILTER_ACCEL_TABLE: usize = 0x6FBD_A9E8;
    /// `DAT_6fbda9d4` sink 循环计数（raw 每轮重读）。
    pub const PREFILTER_SINK_COUNT: usize = 0x6FBD_A9D4;
    /// `DAT_6fbda9a8` 中继窗（0=无中继）。
    pub const PREFILTER_RELAY_HWND: usize = 0x6FBD_A9A8;
    /// 加速键项记录 +0x10 = hWnd。
    pub const ACCEL_ITEM_HWND: usize = 0x10;
    /// 加速键项记录 +0x18 = hAccTable。
    pub const ACCEL_ITEM_HACCTABLE: usize = 0x18;
    /// 中继消息号（raw `SendMessageA(DAT_6fbda9a8, 0x407, 0, msg)`）。
    pub const RELAY_MSG: u32 = 0x407;
    /// 焦点窗查询 `FUN_6f14d670`（体未证；TAB 焦点门同源）。
    pub const PREFILTER_FOCUS_QUERY: usize = 0x6F14_D670;
    /// 备选路查询一 `FUN_6f151f90` = `GetPropA(hwnd, "OsGuiPointer")`
    /// （IAT 0x6f94e770、字面串 0x6f962234——E-0117 事实④）。
    pub const PREFILTER_ALT_A: usize = 0x6F15_1F90;
    /// 备选路查询二 `FUN_6f14a790` = 能力位测试 `([this+0x44]&arg)!=0`
    /// （实参 0x10；E-0117 事实④）。
    pub const PREFILTER_ALT_B: usize = 0x6F14_A790;
    /// 备选路查询二实参（raw 0x10）。
    pub const PREFILTER_ALT_B_ARG: u32 = 0x10;
    /// 备选路焦点读数 `FUN_6f14a0e0` = `GetParent([this+4])`
    /// （IAT 0x6f94e7b8——E-0117 事实④）。
    pub const PREFILTER_ALT_C: usize = 0x6F14_A0E0;

    // ---- UI 键路由分发器（E-0087 ① + E-0094 ④⑤） ----
    /// UI 分发器 `FUN_6f14e350`（115 指令；sink 循环与预滤共用）。
    pub const UI_DISPATCHER: usize = 0x6F14_E350;
    /// hwnd 解析器 `FUN_6f149710`（体=E-0094 ⑤：子表槽19 命中测试）。
    pub const HWND_RESOLVER: usize = 0x6F14_9710;
    /// ESC 激活链 `FUN_6f14b7c0`（返回值直返）。
    pub const ESC_CHAIN: usize = 0x6F14_B7C0;
    /// type4 字符插入 `FUN_6f14af70`。
    pub const CHAR_TYPE4: usize = 0x6F14_AF70;
    /// type10 字符插入 `FUN_6f14afa0`。
    pub const CHAR_TYPE10: usize = 0x6F14_AFA0;
    /// 无效输入哔声 `FUN_6f14d370`（= MessageBeep(0)，E-0087 ①）。
    pub const MESSAGE_BEEP: usize = 0x6F14_D370;
    /// TAB 焦点门 `FUN_6f14b050`（this+4==FUN_6f14d670()）。
    pub const TAB_FOCUS_GATE: usize = 0x6F14_B050;
    /// 修饰键三态探针 `FUN_6f14d8b0`（两段体：which→VK {0→0x11/1→0x10/
    /// 2→0x12/其他→0}→`GetKeyState`&0xf000——E-0117 事实④定案，形状见
    /// [`modifier_vk`]/[`modifier_state`]）。
    pub const MODIFIER_PROBE: usize = 0x6F14_D8B0;
    /// 列表内焦点步 `FUN_6f14bca0`（槽22/23 设/取索引；体概证未逐参）。
    pub const LIST_FOCUS_STEP: usize = 0x6F14_BCA0;
    /// 兄弟遍历 `FUN_6f14d190`（+0x30 序；体概证未逐参）。
    pub const SIBLING_TAB_WALK: usize = 0x6F14_D190;
    /// `GetWindowLongA` 索引（raw -0x10；公开 SDK=GWL_ID）。
    pub const GWL_ID: i32 = -0x10;
    /// RETURN 激活跳表索引字节表 `0x6f14e4ac`（raw 活档直读 15 字节）。
    pub const JUMPTABLE_INDEX_TABLE: usize = 0x6F14_E4AC;
    /// RETURN 激活跳表路目标表 `0x6f14e4a4`（4 字节/路）。
    pub const JUMPTABLE: usize = 0x6F14_E4A4;
    /// 激活路目标 `0x6f14e427`（0 路：调槽7）。
    pub const ACTIVATE_ROUTE: usize = 0x6F14_E427;
    /// 默认路目标 `0x6f14e432`（1 路：落默认链）。
    pub const DEFAULT_ROUTE: usize = 0x6F14_E432;
    /// UI 对象 +0x4 标志位字段。
    pub const OBJ_FLAGS_FIELD: usize = 0x4;
    /// UI 对象 +0x10 类型字段。
    pub const OBJ_TYPE_FIELD: usize = 0x10;
    /// UI 对象 +0x14 子窗句柄字段（GWL_ID 取柄）。
    pub const OBJ_CHILD_HWND_FIELD: usize = 0x14;
    /// +0x4 位 0x40（置位=RETURN 不激活，raw `test [edx+4],0x40 / jne 默认路`）。
    pub const OBJ_FLAGS_NO_ACTIVATE: u32 = 0x40;
    /// 跳表索引字节表活档（E-0094 ④ 直读；索引=type-6，0=激活路）。
    pub const JUMPTABLE_INDEX_BYTES: [u8; 15] = [0, 1, 1, 1, 0, 1, 1, 1, 1, 1, 0, 1, 1, 1, 0];
    /// 激活路 type 集（字节 0 位 + 6；raw typed-case {6,10,0x10,0x14}）。
    pub const ACTIVATE_TYPES: [u32; 4] = [6, 10, 0x10, 0x14];

    // ---- CGlueMgr 投递链（E-0094 ①；raw 四体伪码逐行） ----
    /// 槽4 投递基体 `FUN_6f0991f0`。
    pub const SLOT4_DELIVER: usize = 0x6F09_91F0;
    /// 槽5 派发基体 `FUN_6f056300`。
    pub const SLOT5_DISPATCH: usize = 0x6F05_6300;
    /// 槽5 调用桥 `FUN_6f0562e0`（`vt+0x14(*(event+8), event)`）。
    pub const SLOT_DISPATCH_HELPER: usize = 0x6F05_62E0;
    /// 观察者哈希桶派发 `FUN_6f056340`。
    pub const OBSERVER_WALK: usize = 0x6F05_6340;
    /// 收尾重排 `FUN_6f055fd0`（旗标==0 ∧ 计数增长；门=计数≥掩码×4 ∧
    /// 掩码<0x40——E-0115 事实⑤定案，模型 `window::observer`〔E-0133〕）。
    pub const OBSERVER_REGROW: usize = 0x6F05_5FD0;
    /// 摘链后节点释放 `FUN_6f04d1f0`（池 freelist 入栈——E-0115 事实⑤
    /// 定案，模型 `window::observer::NodePool`〔E-0133〕）。
    pub const NODE_FREE: usize = 0x6F04_D1F0;
    /// 观察者回调槽（raw `(*(node+8))->vt+0xC` = 槽3，实参=event）。
    pub const HANDLER_VT_SLOT3: usize = 0xC;
    /// 槽4 虚表偏移（别名 thunk 尾跳目标 `[vt+0x10]`）。
    pub const SLOT4_VT_OFFSET: usize = 0x10;
    /// 槽5 虚表偏移（`FUN_6f0562e0` 调 `[vt+0x14]`）。
    pub const SLOT5_VT_OFFSET: usize = 0x14;
    /// 事件结构 +0x8 = 事件键（观察者桶键；派发中被节点值回写）。
    pub const EVENT_KEY_FIELD: usize = 0x8;
    /// 事件结构 +0xC = 分发宿主（槽4 基体写入）。
    pub const EVENT_HOST_FIELD: usize = 0xC;
    /// 事件结构 +0x14 = 掩码/种类位。
    pub const EVENT_MASK_FIELD: usize = 0x14;
    /// 事件结构 +0x24 = float 坐标（`FUN_6f3a2e10` 消费实证）。
    pub const EVENT_X_FIELD: usize = 0x24;
    /// 事件结构 +0x28 = float 坐标。
    pub const EVENT_Y_FIELD: usize = 0x28;
    /// 投递别名槽界（槽14-24 = 11 同形 thunk，槽号丢弃）。
    pub const DELIVER_SLOT_FIRST: u16 = 14;
    /// 投递别名槽上界（含）。
    pub const DELIVER_SLOT_LAST: u16 = 24;
    /// 别名 thunk 数（14..=24）。
    pub const DELIVER_SLOT_COUNT: usize = 11;

    // ---- 泵尾环形记录队列（E-0117 事实②；e0117-event-tail.txt 指令级） ----
    /// 记录数组基 `0x6fbdaa38`（16 槽 × stride 20B 五字段）。
    pub const RING_LOG_BASE: usize = 0x6FBD_AA38;
    /// 每槽字节数（五字段 0x4×5）。
    pub const RING_STRIDE: usize = 20;
    /// 每槽字段数（+0/+4/+8/+0xC/+0x10）。
    pub const RING_FIELDS: usize = 5;
    /// 队列深（索引 0xf→0 回绕）。
    pub const RING_DEPTH: u32 = 16;
    /// 回绕哨兵（`cmp esi,0xf`）。
    pub const RING_WRAP: u32 = 0xF;
    /// 字段填充体 `FUN_6f1536d0`（ecx=字段序〔0→+4/1→+8/2→+0xC/3→+0x10，
    /// 参与地址计算〕、edx=值；追赶填充至填充界，不动游标）。
    pub const RING_FILL_FIELD: usize = 0x6F15_36D0;
    /// 弹出体 `FUN_6f1535a0`（五出参；空门/回绕感知推进/非空恒返 1）。
    pub const RING_POP: usize = 0x6F15_35A0;
    /// 空判谓词 `0x6f153620`（`sete([读游标]==[填充界])`）。
    pub const RING_IS_EMPTY: usize = 0x6F15_3620;

    // ---- 空闲链三门（E-0117 事实③；单条体） ----
    /// 空闲件表头全局（`FUN_6f155870` = `mov eax,[0x6fb684c8]`）。
    pub const IDLE_LIST_HEAD: usize = 0x6FB6_84C8;
    /// 空闲链计数/工件全局（`FUN_6f1552e0` = `mov eax,[0x6fbdac04]`）。
    pub const IDLE_COUNTER: usize = 0x6FBD_AC04;
    /// `FUN_6f155860` = `Sleep(arg)`（IAT 0x6f94e188——空闲轮询节流兜底）。
    pub const SLEEP_THUNK: usize = 0x6F94_E188;

    // ---- 预滤三查询 + sink 装载（E-0117 事实④） ----
    /// `FUN_6f151f90` = `GetPropA(hwnd, "OsGuiPointer")`——引擎经窗口属性
    /// 挂 UI 对象指针（字面串 0x6f962234、IAT 0x6f94e770）。
    pub const GETPROPA_THUNK: usize = 0x6F94_E770;
    /// "OsGuiPointer" 字面串（活档 0x6f962234）。
    pub const OSGUI_POINTER_STR: usize = 0x6F96_2234;
    /// `FUN_6f14a0e0` = `GetParent([this+4])`（IAT 0x6f94e7b8）。
    pub const GETPARENT_THUNK: usize = 0x6F94_E7B8;
    /// sink 循环 UI 分发器对象数组（ecx=[0x6fbda9d8+esi*4]=元素本身；
    /// 计数 [0x6fbda9d4] 与 E-0104 口径对合）。
    pub const UI_DISPATCHER_ARRAY: usize = 0x6FBD_A9D8;
    /// `FUN_6f14a790` 能力位字段（`([this+0x44] & arg)!=0`）。
    pub const OBJ_CAPABILITY_FIELD: usize = 0x44;

    // ---- 修饰键两段体（E-0117 事实④尾；FUN_6f14d8b0 指令级） ----
    /// `FUN_6f14d8b0` IAT：`GetKeyState(VK)`。
    pub const GETKEYSTATE_THUNK: usize = 0x6F94_E8B0;
    /// 探针 which=0 → VK_CONTROL（0x11）。
    pub const MODIFIER_VK_CONTROL: u32 = 0x11;
    /// 探针 which=1 → VK_SHIFT（0x10）。
    pub const MODIFIER_VK_SHIFT: u32 = 0x10;
    /// 探针 which=2 → VK_MENU（0x12）。
    pub const MODIFIER_VK_MENU: u32 = 0x12;
    /// `test cx,ax` 掩码（GetKeyState 高位带 0xf000）。
    pub const KEYSTATE_MASK: u16 = 0xF000;
}

/// 公开 WinUser 键值对照（比对口径同 contract.rs；分发器分支实参，raw 字面）。
pub mod vk {
    pub const TAB: u32 = 0x09;
    pub const RETURN: u32 = 0x0D;
    pub const ESCAPE: u32 = 0x1B;
    pub const DELETE: u32 = 0x2E;
}

/// WM_CHAR（E-0087 ①：raw `cmp [esi+4],0x102`；wndproc::msg 未列故此处补）。
pub const WM_CHAR: u32 = 0x0102;

/// MSG 布局投影（E-0087 ①：`[esi]=hwnd/[esi+4]=message/[esi+8]=wParam`；
/// 分发器 115 指令体不读 lparam，故不投影该字段）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UiMsg {
    /// `[esi]` = 目标窗。
    pub hwnd: u32,
    /// `[esi+4]` = 消息号。
    pub message: u32,
    /// `[esi+8]` = 字参。
    pub wparam: u32,
}

// ---------------------------------------------------------------------------
// 第二经典泵（E-0087 ②：FUN_6f15336e..0x6f15347e 汇编逐行）
// ---------------------------------------------------------------------------

/// 泵宿主抽象——循环体环境面。
///
/// 退出对 `[0x6fbdab7c]/[0x6fbdab78]` =环形记录队列读游标/填充界
/// （E-0117 事实②；机械层 [`RingLog16`]）、空闲链门与两体（事实③）、
/// 出环尾序实参（`[ebp+8/0xc/0x10]`、`[ebp-0x10]`，外框入口未定界
/// ——e0104.md 未决①沿）均由宿主承载，业务语义不解释。
pub trait PumpHost {
    /// `PeekMessageA(msg, 0,0,0,0)`（PM_NOREMOVE 探询；thunk `[0x6f94e884]`）。
    /// 返回是否有待处理消息（raw `eax`→`edx`）。
    fn peek(&mut self, msg: &mut UiMsg) -> bool;
    /// `GetMessageA(msg, 0,0,0)`（thunk `[0x6f94e850]`）。返回 false = 取到
    /// WM_QUIT（raw 返回 0 → 态槽写 0xE 出环）。
    fn get(&mut self, msg: &mut UiMsg) -> bool;
    /// `TranslateMessage(msg)`（thunk `[0x6f94e854]`）。
    fn translate(&mut self, msg: &UiMsg);
    /// `DispatchMessageA(msg)`（thunk `[0x6f94e858]`）。
    fn dispatch(&mut self, msg: &UiMsg);
    /// 引擎预滤 `FUN_6f14db00`（泵经 ecx 传 msg；见 [`engine_prefilter`]）。
    /// 非 0 = 已消费 → 出环落尾（不 Translate/Dispatch）。
    fn prefilter(&mut self, msg: &mut UiMsg) -> bool;
    /// 退出对复查：`[0x6fbdab7c] != [0x6fbdab78]`。
    fn exit_pair_changed(&mut self) -> bool;
    /// WM_QUIT 路：宿主态槽写 value（raw `mov [edi],0xe`，值属泵 span）。
    fn write_quit_state(&mut self, value: u32);
    /// 空闲链门 `[0x6fb673ec] == 0`（raw：非 0 整链跳过）。
    fn idle_gate_open(&mut self) -> bool;
    /// 空闲链探针 `FUN_6f155870()` = 读空闲件表头 `[0x6fb684c8]`
    /// （E-0117 事实③）；返回非 0 才续工作体。
    fn idle_probe(&mut self) -> bool;
    /// 空闲链工作体 `FUN_6f1552e0()`（读 `[0x6fbdac04]`）→
    /// `FUN_6f155860(探针返回值)` = `Sleep`（节流兜底——E-0117 事实③）。
    fn idle_work(&mut self);
    /// 出环尾序：`FUN_6f1536d0(ecx=3, edx=[ebp-0x10])`（字段填充：
    /// 写槽+0x10）→ `FUN_6f1535a0(this, [ebp+8], [ebp+0xc], [ebp+0x10])`
    /// （弹出五出参；实参为未定界外框帧值，透传不解释——机械层
    /// [`RingLog16`]，E-0117 事实②）。
    fn exit_tail(&mut self);
}

/// 泵循环出口（raw 返回值语义）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PumpOutcome {
    /// GetMessageA==0（WM_QUIT）：宿主态槽写 [`targets::QUIT_STATE_SLOT`] 后
    /// 出环，raw 返 1。
    Quit,
    /// 预滤消费或退出对失配：尾序后出环，raw 返 1。
    ExitTail,
    /// 无消息空闲链走完返 0（外框续帧——入口未定界）。
    Idle,
}

impl PumpOutcome {
    /// raw 返回值（`mov eax,1` / `xor eax,eax`）。
    pub fn raw_return(self) -> u32 {
        match self {
            PumpOutcome::Quit | PumpOutcome::ExitTail => 1,
            PumpOutcome::Idle => 0,
        }
    }
}

/// 第二经典泵（`FUN_6f15336e..0x6f15347e`，E-0087 ②）循环体逐分支转录。
///
/// 分支次序（汇编锚）：进环探询（`0x6f153381`）→ **入口**退出对检查
/// （`0x6f15338b`，仅一次）→ 回环目标=pending 测试（`0x6f1533a0`，非入口对查）
/// → 无消息空闲链（`0x6f1533a2`）→ GetMessage==0 态槽 0xE（`0x6f1533b6/442`）
/// → 预滤非 0 直落尾（`0x6f1533c6`，无复查）→ 预滤 0 后复查（`0x6f1533cd`）
/// → Translate/Dispatch（`0x6f1533d9/3e3`）→ Dispatch 后复查（`0x6f1533f4`）
/// → 复探询（`0x6f153402`）→ 复查失配走尾、相等回 pending 测试
/// （`0x6f153406..0x6f153411`）。
pub fn run_pump(host: &mut impl PumpHost, msg: &mut UiMsg) -> PumpOutcome {
    let pending = host.peek(msg);
    // 入口退出对检查（仅一次；raw 0x6f153383..0x6f153391）
    if host.exit_pair_changed() {
        host.exit_tail();
        return PumpOutcome::ExitTail;
    }
    let mut pending = pending;
    loop {
        // 回环目标 = pending 测试（raw 0x6f1533a0 test edx,edx）
        if !pending {
            // 空闲链：门==0 → 探针；探针非 0 → 双工作体；返 0（raw 0x6f153455）
            if host.idle_gate_open() && host.idle_probe() {
                host.idle_work();
            }
            return PumpOutcome::Idle;
        }
        if !host.get(msg) {
            // WM_QUIT：态槽写 0xE，返 1（raw 0x6f153441）
            host.write_quit_state(targets::QUIT_STATE_SLOT);
            return PumpOutcome::Quit;
        }
        if host.prefilter(msg) {
            // 预滤消费：直落尾（raw 0x6f1533c6 jne，无退出对复查）
            host.exit_tail();
            return PumpOutcome::ExitTail;
        }
        // 预滤未消费：复查（raw 0x6f1533c8）
        if host.exit_pair_changed() {
            host.exit_tail();
            return PumpOutcome::ExitTail;
        }
        host.translate(msg);
        host.dispatch(msg);
        // Dispatch 后复查（raw 0x6f1533e9）
        if host.exit_pair_changed() {
            host.exit_tail();
            return PumpOutcome::ExitTail;
        }
        // 复探询（PM_NOREMOVE；raw 0x6f1533f6）
        pending = host.peek(msg);
        // 复查：失配走尾不回环，相等回 pending 测试（raw 0x6f153406..411）
        if host.exit_pair_changed() {
            host.exit_tail();
            return PumpOutcome::ExitTail;
        }
    }
}

// ---------------------------------------------------------------------------
// 引擎预滤（E-0094 ③：FUN_6f14db00 raw 伪码逐行）
// ---------------------------------------------------------------------------
