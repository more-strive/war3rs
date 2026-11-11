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

/// 加速键表项投影（raw：`DAT_6fbda9e8 + i*4` 项指针 → 记录 `+0x10` hWnd /
/// `+0x18` hAccTable；此处拍平为值）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AccelItem {
    /// 项记录 `+0x10`（目标窗）。
    pub hwnd: u32,
    /// 项记录 `+0x18`（加速键表；0=无表，raw `hAccTable != 0` 守卫跳过）。
    pub accel: u32,
}

/// 预滤运行时读数（`DAT_*` 全局快照 + 三个体未证查询的读数）。
///
/// raw 中 `DAT_6fbda9e4`/`DAT_6fbda9d4` 计数**每轮重读**（循环内改动可见）；
/// 抽象以快照承载，重入改动沿 e0104.md 未决④登记。
#[derive(Debug, Clone, Default)]
pub struct PrefilterRuntime {
    /// `DAT_6fbda9c8` 总门（0=关：返 0，无任何调用）。
    pub total_gate: u32,
    /// `DAT_6fb66fa4` 加速键段使能位（raw 伪码直读）。
    pub accel_enable: u32,
    /// `DAT_6fbda9e4/e8` 加速键表。
    pub accel_items: Vec<AccelItem>,
    /// `DAT_6fbda9d4` sink 计数。
    pub sink_count: u32,
    /// `DAT_6fbda9a8` 中继窗（0=无中继）。
    pub relay_hwnd: u32,
    /// `FUN_6f14d670()` 焦点窗读数（体未证——E-0117 未触，沿留）。
    pub focused_hwnd: u32,
    /// `FUN_6f151f90() != 0` = `GetPropA(hwnd,"OsGuiPointer")` 非空
    /// （备选路第一门——E-0117 事实④）。
    pub alt_gate_a: bool,
    /// `FUN_6f14a790(0x10) != 0` = 能力位 `[this+0x44]&0x10`
    /// （备选路第二门——E-0117 事实④）。
    pub alt_gate_b: bool,
    /// `FUN_6f14a0e0()` = `GetParent([this+4])` 备选路焦点读数
    /// （E-0117 事实④）。
    pub alt_focus_hwnd: u32,
}

/// 预滤 IO 面（被调效果；记录实现属测试设施，win32 接线属 E-0099 未决②沿）。
pub trait PrefilterIo {
    /// `TranslateAcceleratorA(hWnd, hAccTable, msg)`；非 0=已翻译。
    fn translate_accelerator(&mut self, hwnd: u32, accel: u32, msg: &mut UiMsg) -> bool;
    /// sink 循环单步：UI 分发器 `FUN_6f14e350`（this = `[0x6fbda9d8+esi*4]`
    /// 数组元素本身——E-0117 事实④定案，e0104.md 未决④收口）。
    fn ui_sink_dispatch(&mut self, msg: &mut UiMsg) -> bool;
    /// `SendMessageA(DAT_6fbda9a8, 0x407, 0, msg)` 中继（msg_id=0x407 由本层传）。
    fn relay(&mut self, msg_id: u32, msg: &UiMsg);
}

/// 引擎预滤（`FUN_6f14db00` raw 伪码逐行转录）；返回消费位——泵据此出环。
///
/// 返回 1 当且仅当：加速键命中且非「KEYDOWN+VK_DELETE 特例」提前返，或 sink
/// 命中，或加速键命中走特例（保持 1）；中继（0x407）在 sink 循环后、仅当
/// `DAT_6fbda9a8 != 0` 且未提前返。
pub fn engine_prefilter(io: &mut impl PrefilterIo, rt: &PrefilterRuntime, msg: &mut UiMsg) -> bool {
    if rt.total_gate == 0 {
        // 总门关：返 0（raw 首分支）
        return false;
    }
    let mut consumed = false;
    if rt.accel_enable != 0 && !rt.accel_items.is_empty() {
        // 加速键段（计数每轮重读——快照承载）；逐项：hAccTable!=0 守卫
        for item in &rt.accel_items {
            if item.accel != 0 {
                // 焦点条件：项 hWnd==焦点窗 或 备选三查询路（体未证）
                let focused = item.hwnd == rt.focused_hwnd
                    || (rt.alt_gate_a && rt.alt_gate_b && item.hwnd == rt.alt_focus_hwnd);
                if focused && io.translate_accelerator(item.hwnd, item.accel, msg) {
                    consumed = true;
                    if msg.message != wmsg::WM_KEYDOWN {
                        return true; // 已消费：无 sink、无中继（raw 提前返 1）
                    }
                    if msg.wparam != vk::DELETE {
                        return true;
                    }
                    // KEYDOWN+VK_DELETE 特例：继续 sink 循环+中继，保持返 1
                    break;
                }
            }
        }
        // 循环走完未命中：consumed 保持 false（raw 显式归 0）
    }
    // sink 循环（DAT_6fbda9d4；任一非 0 → 消费且停）
    for _ in 0..rt.sink_count {
        if io.ui_sink_dispatch(msg) {
            consumed = true;
            break;
        }
    }
    if rt.relay_hwnd != 0 {
        io.relay(targets::RELAY_MSG, msg);
    }
    consumed
}

// ---------------------------------------------------------------------------
// UI 键路由分发器（E-0087 ① + E-0094 ④⑤：FUN_6f14e350 raw 逐行）
// ---------------------------------------------------------------------------

/// UI 对象投影（`FUN_6f149710` 解析结果的消费字段，偏移按 raw）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UiObject {
    /// `+0x4` 标志位（位 [`targets::OBJ_FLAGS_NO_ACTIVATE`]=RETURN 不激活）。
    pub flags: u32,
    /// `+0x10` 类型（4/10=字符宿主；6/10/0x10/0x14=激活路）。
    pub obj_type: u32,
    /// `+0x14` 子窗句柄（`GetWindowLongA(child, GWL_ID)` 取柄）。
    pub child_hwnd: u32,
}

/// 分发器 IO 面（被调效果；thiscall 链在测试以记录器承载）。
pub trait UiDispatchIo {
    /// `FUN_6f149710(hwnd)`：hwnd→窗口对象解析（体=E-0094 ⑤：子表
    /// `[this+0x18]` 计数 / `[this+0x1c]` 数组逐个 `child->vt+0x4C` 槽19）。
    fn resolve(&mut self, hwnd: u32) -> Option<UiObject>;
    /// `GetWindowLongA(child_hwnd, GWL_ID(-0x10)) & 4`（ESC 链第三门；
    /// 仅 type==4 时调用，raw 汇编次序）。
    fn gwl_id_and4(&mut self, child_hwnd: u32) -> bool;
    /// `FUN_6f14b7c0(this)`（ESC 激活链；this=分发器管理器，返回值直返）。
    fn esc_activate(&mut self) -> bool;
    /// `FUN_6f14af70(obj, (char)wparam)`（type4 字符插入；this=obj）。
    fn char_type4(&mut self, obj: &UiObject, ch: u8) -> bool;
    /// `FUN_6f14afa0(obj, (char)wparam)`（type10 字符插入；this=obj）。
    fn char_type10(&mut self, obj: &UiObject, ch: u8) -> bool;
    /// `FUN_6f14d370()` = `MessageBeep(0)`（无效输入哔声）。
    fn message_beep(&mut self);
    /// 激活路 `obj->vt+0x1C`（槽7 激活/默认动作；this=obj）。
    fn activate_default(&mut self, obj: &UiObject) -> bool;
    /// 焦点门 `FUN_6f14b050`（`this+4 == FUN_6f14d670()`）。
    fn tab_focus_gate(&mut self) -> bool;
    /// 修饰键三态探针 `FUN_6f14d8b0(ecx)`（ecx∈{0,1,2}→VK {0x11,0x10,
    /// 0x12}、其他→VK 0 仍查询；`GetKeyState`&0xf000——E-0117 事实④定案，
    /// 形状 [`modifier_vk`]/[`modifier_state`]）。
    fn modifier_probe(&mut self, which: u32) -> bool;
    /// 列表内焦点步 `FUN_6f14bca0`（±1 环绕；this=管理器）。
    fn list_focus_step(&mut self) -> bool;
    /// 兄弟遍历 `FUN_6f14d190(this, arg)`（arg=探针 `d8b0(1)` 结果）。
    fn sibling_walk(&mut self, arg: bool) -> bool;
    /// `IsDialogMessageA(this+4 hwnd, msg)`（默认尾；返回其值）。
    fn is_dialog_message(&mut self, hwnd: u32, msg: &UiMsg) -> bool;
}

/// 跳表 0 路判定：索引=`type-6` ∈`[0,0xe]`（raw `83 c1 fa`=add ecx, imm8 0xfa
/// **符号扩展 -6**，即减 6；E-0094 ④ 口径「索引=type-6」）且索引字节表该位==0
/// （活档：仅 type∈{6,10,0x10,0x14}）。
pub fn is_activate_type(obj_type: u32) -> bool {
    let idx = obj_type.wrapping_sub(6); // raw add ecx,-6（imm8 0xfa 符号扩展）
    if idx > 0xE {
        return false; // raw `ja` → 默认路
    }
    targets::JUMPTABLE_INDEX_BYTES[idx as usize] == 0
}

/// UI 键路由分发器（`FUN_6f14e350` raw 逐行转录）；返回值=raw `eax`。
///
/// `this_hwnd` = 分发器管理器 `+0x4` 字段读数（焦点门比对值 + 默认尾
/// `IsDialogMessageA` 实参，raw `*(HWND*)(in_ECX+4)`）。
///
/// 分支次序（汇编锚）：ESC（`0x6f14e35a`）→ WM_CHAR（`0x6f14e396`，未处理
/// 哔声返 1 于 `0x6f14e3da/3e0`）→ VK_RETURN 激活（`0x6f14e3ea`）→ 焦点门+TAB
/// 修饰键路由（`0x6f14e432`）→ 默认尾 `IsDialogMessageA`（`0x6f14e493`）。
pub fn ui_dispatch(io: &mut impl UiDispatchIo, this_hwnd: u32, msg: &UiMsg) -> bool {
    // ① ESC+KEYDOWN：解析→type==4→GWL_ID&4 → FUN_6f14b7c0 直返其值
    if msg.wparam == vk::ESCAPE && msg.message == wmsg::WM_KEYDOWN {
        if let Some(obj) = io.resolve(msg.hwnd) {
            if obj.obj_type == 4 && io.gwl_id_and4(obj.child_hwnd) {
                return io.esc_activate();
            }
        }
    }
    // ② WM_CHAR：解析→type4/10 分流；返 0 → MessageBeep(0)+返 1；
    //    非 0 / type 其余 / 无对象 → 续落 ③（raw goto/直落 LAB_6f14e3ea）
    if msg.message == WM_CHAR {
        if let Some(obj) = io.resolve(msg.hwnd) {
            if obj.obj_type == 4 || obj.obj_type == 10 {
                let ch = msg.wparam as u8; // raw movsx（符号扩展入被调）
                let handled = if obj.obj_type == 4 {
                    io.char_type4(&obj, ch)
                } else {
                    io.char_type10(&obj, ch)
                };
                if !handled {
                    io.message_beep();
                    return true;
                }
            }
        }
    }
    // ③ VK_RETURN+KEYDOWN：解析→flags&0x40==0→跳表 0 路（激活）非 0 返 1
    if msg.wparam == vk::RETURN && msg.message == wmsg::WM_KEYDOWN {
        if let Some(obj) = io.resolve(msg.hwnd) {
            if obj.flags & targets::OBJ_FLAGS_NO_ACTIVATE == 0
                && is_activate_type(obj.obj_type)
                && io.activate_default(&obj)
            {
                // 槽7 返回非 0 → 1；返回 0 续落默认链（raw typed-case）
                return true;
            }
        }
    }
    // ④ 焦点门 + TAB+KEYDOWN 修饰键三态路由（无哔声返回路）
    if io.tab_focus_gate() && msg.wparam == vk::TAB && msg.message == wmsg::WM_KEYDOWN {
        if io.modifier_probe(0) {
            if io.list_focus_step() {
                return true; // raw 0x6f14e462
            }
        } else if !io.modifier_probe(2) {
            // raw：eax==0 → lea ecx,[eax+1] → 探针 1 → 结果作 d190 实参
            let arg = io.modifier_probe(1);
            if io.sibling_walk(arg) {
                return true; // raw 0x6f14e48d（无哔声）
            }
        }
    }
    // ⑤ 默认尾：IsDialogMessageA(this+4, msg) 返其值
    io.is_dialog_message(this_hwnd, msg)
}

// ---------------------------------------------------------------------------
// CGlueMgr 投递链（E-0094 ①：槽14-24→槽4→槽5→观察者哈希）
// ---------------------------------------------------------------------------

/// CGlueMgr 事件结构投影（E-0094 ① 已知字段；未知字段不投影）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlueEvent {
    /// `+0x8` 事件键（观察者哈希桶键；派发命中时被节点 `+0xC` 载荷号
    /// 回写——E-0115 事实②定案，模型 `window::observer`〔E-0133〕）。
    pub key: u32,
    /// `+0xC` 分发宿主（槽4 基体写入）。
    pub host: usize,
    /// `+0x14` 掩码/种类位。
    pub mask_bits: u32,
    /// `+0x24` float 坐标。
    pub x: f32,
    /// `+0x28` float 坐标。
    pub y: f32,
}

impl Default for GlueEvent {
    fn default() -> Self {
        GlueEvent {
            key: 0,
            host: 0,
            mask_bits: 0,
            x: 0.0,
            y: 0.0,
        }
    }
}

/// 投递链宿主面（槽5/观察者哈希环境）。
///
/// 字节偏移不落码：`FUN_6f056300`（undefined4\* 视图：`this[1]`=+4 引用计数、
/// `this[2]`=+8 守卫、`*this`=+0 vt 自删）与 `FUN_6f056340`（char\* 视图：
/// byte+0 旗标 / byte+1 掩码 / ushort+2 计数 / int+4 桶表）对 +0/+4 互斥
/// ——e0104.md 未决⑥，以摘要字段名抽象承载。
pub trait GlueDelivery {
    /// 槽5 守卫：`this[2] != 0`（失败返 0，无副作用）。
    fn slot5_guard(&mut self) -> bool;
    /// `this[1]++`（引用计数，派发期间持有）。
    fn refcount_inc(&mut self);
    /// `this[1]--`；返回回落后的计数值（归零触发自删）。
    fn refcount_dec(&mut self) -> u32;
    /// 引用计数归零自删（`vt[0]` 析构，raw `(**(code**)*in_ECX)()`）。
    fn self_delete(&mut self);
    /// 观察者哈希派发 `FUN_6f056340(key, event)`（桶序遍历+回调+摘链/重排）。
    fn observer_walk(&mut self, key: u32, ev: &mut GlueEvent) -> bool;
}

/// 槽界判定：槽14-24=11 同形别名 thunk（E-0094 ①；槽号被丢弃）。
pub fn is_deliver_slot(slot: u16) -> bool {
    (targets::DELIVER_SLOT_FIRST..=targets::DELIVER_SLOT_LAST).contains(&slot)
}

/// 投递入口（槽14-24 别名 thunks 基类行为）：槽号丢弃 → 槽4 基体 → 槽5。
///
/// 槽界外调用是契约违例（raw 无此路径）：debug 断言，release 与 raw 同形
/// 直接路由。
pub fn deliver_event(
    host: &mut impl GlueDelivery,
    slot: u16,
    dispatch_host: usize,
    ev: &mut GlueEvent,
) {
    debug_assert!(is_deliver_slot(slot), "槽14-24 外无投递 thunk（E-0094 ①）");
    slot4_deliver_base(host, dispatch_host, ev);
}

/// 槽4 基体（`FUN_6f0991f0` raw：`*(event+0xC)=this` → `FUN_6f0562e0`：
/// `vt+0x14`（槽5）`( *(event+8), event )`——首参为键**值**非指针）。
///
/// 返回类型为单元：槽4/桥均为 void（raw `FUN_6f0991f0`/`FUN_6f0562e0` 无返回
/// 传播），槽5 返回值在基链内被丢弃。
pub fn slot4_deliver_base(host: &mut impl GlueDelivery, dispatch_host: usize, ev: &mut GlueEvent) {
    ev.host = dispatch_host;
    let key = ev.key; // FUN_6f0562e0 首参 = *(event+8)（值）
    slot5_dispatch_base(host, key, ev);
}

/// 槽5 基体（`FUN_6f056300` raw：守卫 `this[2]!=0` → `this[1]++` →
/// `FUN_6f056340(key,event)` → `this[1]--` → 归零则 `vt[0]` 自删 → 返派发值；
/// 守卫失败返 0）。
pub fn slot5_dispatch_base(host: &mut impl GlueDelivery, key: u32, ev: &mut GlueEvent) -> bool {
    if !host.slot5_guard() {
        return false;
    }
    host.refcount_inc();
    let dispatched = host.observer_walk(key, ev);
    if host.refcount_dec() == 0 {
        host.self_delete();
    }
    dispatched
}

/// 观察者回调脚本步（确定性模型的回调结果；`ReenterRegister` 模拟回调期间
/// 经槽2 注册面新增观察者——计数增长供 walk 收尾重排条件观测）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HandlerOutcome {
    /// 仅返回值。
    Done(bool),
    /// 回调期间重入注册（count += 1）后返回。
    ReenterRegister(bool),
}

/// 观察者桶节点投影（raw 节点消费字段：`+4` 键 / `+8` handler 对象 /
/// `+0xC` 回写值；handler 空=消亡节点）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObsNode {
    /// 节点 `+4`（与事件键比对）。
    pub key: u32,
    /// 节点 `+0xC`（命中时回写事件 `+0x8` 键字段——值语义未决⑦）。
    pub value: u32,
    /// 节点 `+8` handler 对象（None=消亡节点，raw `node[+8]==0` 分支）。
    pub handler: Option<usize>,
}

/// 观察者哈希表确定性模型（`FUN_6f056340` 控制流转录；物理侵入式环形链以
/// 索引序 Vec 承载，遍历次序保持；字段偏移未决⑥不落码）。
#[derive(Debug, Clone, Default)]
pub struct ObserverModel {
    /// 旗标（char\*视图 byte+0）：true=摘链模式（消亡节点摘链释放），
    /// false=保留 + 收尾计数增长时重排。
    pub unlink_flag: bool,
    /// 槽5 守卫读数（`this[2]`，非 0 为过）。
    pub guard: u32,
    /// 引用计数（`this[1]`）。
    pub refcount: u32,
    /// 桶表（桶数=掩码；桶索引=`键&(掩码-1)`）。
    pub buckets: Vec<Vec<ObsNode>>,
    /// 观察者计数（ushort 视图；walk 中可被回调重入增长）。
    pub count: u16,
    /// 回调结果脚本（按回调发生序消费；耗尽按 false）。
    pub handler_results: VecDeque<HandlerOutcome>,
    /// 调用/效果记录（断言面）。
    pub calls: Vec<ObsCall>,
    /// 自删已发生。
    pub self_deleted: bool,
}

/// 观察者面调用/效果记录。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ObsCall {
    /// 槽5 守卫读取（结果）。
    Guard(bool),
    /// 引用计数自增。
    RefInc,
    /// 哈希派发入口（键）。
    Walk(u32),
    /// 观察者回调（handler 对象 id；实参=event，返回前可能已回写事件键）。
    Handler(usize),
    /// 消亡节点摘链。
    Unlink,
    /// 摘链后节点释放（`FUN_6f04d1f0`）。
    NodeFree,
    /// 收尾重排（`FUN_6f055fd0`；旗标==0 ∧ 计数增长）。
    Regrow,
    /// 引用计数回落（回落后的值）。
    RefDec(u32),
    /// 引用计数归零自删。
    SelfDelete,
}

impl GlueDelivery for ObserverModel {
    fn slot5_guard(&mut self) -> bool {
        let ok = self.guard != 0;
        self.calls.push(ObsCall::Guard(ok));
        ok
    }

    fn refcount_inc(&mut self) {
        self.refcount += 1;
        self.calls.push(ObsCall::RefInc);
    }

    fn refcount_dec(&mut self) -> u32 {
        self.refcount -= 1;
        self.calls.push(ObsCall::RefDec(self.refcount));
        self.refcount
    }

    fn self_delete(&mut self) {
        self.self_deleted = true;
        self.calls.push(ObsCall::SelfDelete);
    }

    fn observer_walk(&mut self, key: u32, ev: &mut GlueEvent) -> bool {
        self.calls.push(ObsCall::Walk(key));
        let saved_count = self.count;
        let mut any = false;
        if !self.buckets.is_empty() {
            let idx = (key & (self.mask().wrapping_sub(1))) as usize;
            let mut nodes = std::mem::take(&mut self.buckets[idx]);
            let mut i = 0;
            while i < nodes.len() {
                let node = nodes[i];
                match node.handler {
                    None => {
                        if self.unlink_flag {
                            // 摘链 + 节点引用计数回落 + 释放（raw 旗标==1 路）
                            self.calls.push(ObsCall::Unlink);
                            nodes.remove(i);
                            self.calls.push(ObsCall::NodeFree);
                            continue; // 已移除，不前进
                        }
                        // 旗标≠1：保留跳过（raw goto LAB_6f05646a）
                    }
                    Some(handler) => {
                        if node.key == key {
                            self.calls.push(ObsCall::Handler(handler));
                            ev.key = node.value; // *(event+0x8)=节点+0xC 值回写
                            let outcome = self
                                .handler_results
                                .pop_front()
                                .unwrap_or(HandlerOutcome::Done(false));
                            match outcome {
                                HandlerOutcome::ReenterRegister(ret) => {
                                    self.count += 1; // 重入注册（槽2 面）
                                    if ret {
                                        any = true; // 非 0 累积，不中断遍历
                                    }
                                }
                                HandlerOutcome::Done(ret) => {
                                    if ret {
                                        any = true;
                                    }
                                }
                            }
                        }
                    }
                }
                i += 1;
            }
            self.buckets[idx] = nodes;
        }
        // 收尾：旗标==0 ∧ 入环计数快照 < 当前计数 → 重排（raw FUN_6f055fd0）
        if !self.unlink_flag && saved_count < self.count {
            self.calls.push(ObsCall::Regrow);
        }
        any
    }
}

impl ObserverModel {
    /// 桶数（=掩码；不变量 `buckets.len() == 桶数`，raw 索引直落物理表）。
    pub fn mask(&self) -> u32 {
        self.buckets.len() as u32
    }
}

// ---------------------------------------------------------------------------
// 泵尾环形记录队列（E-0117 事实②：FUN_6f1536d0/6f1535a0/0x6f153620 机械层）
// ---------------------------------------------------------------------------

/// 泵尾环形记录队列机械层模型（E-0117 事实②；`evidence/summaries/
/// e0117-event-tail.txt` 指令级）。
///
/// 布局：16 槽 × 20B 五字段（+0/+4/+8/+0xC/+0x10）；`read_cursor`=
/// `[0x6fbdab7c]`（弹出推进）、`fill_bound`=`[0x6fbdab78]`（填充界，
/// 写方=泵外框——e0104.md 未决①沿留，业务命名归 harness）。
///
/// **未实现**（e0137.md 边界）：两游标与五字段的业务语义（帧值/退出
/// 请求命名）；`[0x6fbdaa18]` 写点（0x6f153700 附体）。机械层按指令级
/// 全转录，零猜测。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RingLog16 {
    /// 16 槽五字段记录（0x6fbdaa38 起）。
    pub slots: [[u32; targets::RING_FIELDS]; targets::RING_DEPTH as usize],
    /// 读游标 `[0x6fbdab7c]`。
    pub read_cursor: u32,
    /// 填充界 `[0x6fbdab78]`（写方=泵外框）。
    pub fill_bound: u32,
}

impl Default for RingLog16 {
    fn default() -> Self {
        RingLog16 {
            slots: [[0; targets::RING_FIELDS]; targets::RING_DEPTH as usize],
            read_cursor: 0,
            fill_bound: 0,
        }
    }
}

impl RingLog16 {
    /// 空判谓词 `0x6f153620`：`sete([读游标]==[填充界])`。
    pub fn is_empty(&self) -> bool {
        self.read_cursor == self.fill_bound
    }

    /// 字段填充 `FUN_6f1536d0(ecx=字段序, edx=值)`：读游标==填充界（空）
    /// →不写直返；否则**追赶填充**——从读游标起逐槽 `[槽+4+field*4]=值`
    /// （字段序 0-based 自第二字段：0→+4/1→+8/2→+0xC/3→+0x10），游标
    /// 推进（0xf→0 回绕）直到追平填充界。**不动两游标**。
    ///
    /// 泵尾 tag 调用形 `FUN_6f1536d0(3, [ebp-0x10])` = 写每槽第五字段。
    pub fn fill_field(&mut self, field: usize, value: u32) {
        debug_assert!(
            field < targets::RING_FIELDS - 1,
            "字段序域 0..=3（第一字段无写点在案）"
        );
        let mut idx = self.read_cursor;
        while idx != self.fill_bound {
            self.slots[idx as usize][1 + field] = value;
            idx = if idx == targets::RING_WRAP {
                0
            } else {
                idx + 1
            };
        }
    }

    /// 弹出 `FUN_6f1535a0`：空→`None`（五出参不动）；否则读游标槽五字段
    /// 依次出参、读游标推进（0xf→0 回绕；两路 raw 均返 1）→`Some`。
    pub fn pop(&mut self) -> Option<[u32; targets::RING_FIELDS]> {
        if self.is_empty() {
            return None; // raw xor eax,eax
        }
        let idx = self.read_cursor as usize;
        let out = self.slots[idx];
        self.read_cursor = if self.read_cursor == targets::RING_WRAP {
            0
        } else {
            self.read_cursor + 1
        };
        Some(out)
    }
}

// ---------------------------------------------------------------------------
// 修饰键两段体（E-0117 事实④尾：FUN_6f14d8b0 指令级）
// ---------------------------------------------------------------------------

/// 修饰键第一段：which→VK 映射（cmp/dec 链 0x6f14d8b0-cc；非法 which→
/// VK 0——**仍走第二段查询**，非早退）。
pub fn modifier_vk(which: u32) -> u32 {
    match which {
        0 => targets::MODIFIER_VK_CONTROL,
        1 => targets::MODIFIER_VK_SHIFT,
        2 => targets::MODIFIER_VK_MENU,
        _ => 0,
    }
}

/// 修饰键第二段：`GetKeyState(VK)` 高位带判定（`test cx,ax` 掩码 0xf000
/// → `setne`）。
pub fn modifier_state(keystate: i16) -> bool {
    (keystate & targets::KEYSTATE_MASK as i16) != 0
}
