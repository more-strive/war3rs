//! 写侧落盘链（E-0092：ASYNCFILEOP 节点/桶+AsyncFile ctx/worker/transport+seq 计量/WorkerQueue/派发门+WriteSession 编排整合）。
use super::*;

// ---------------------------------------------------------------------------
// 写侧落盘链契约常量（E-0092 事实①②③④ 摘要定案面：ASYNCFILEOP 节点九字段/
// 8 桶序号表插查双基/AsyncFile ctx 对象族/OsTcp 传输链/工作者节点三字段/
// WriteFile IAT 槽——静态契约；运行期落盘行为不含、不越证据）
// ---------------------------------------------------------------------------

/// 源缓冲 +0xC 槽（E-0092 §5：块头 u16 类型 = 源 +0xC 低半字，取值在压缩泵
/// 写入侧——zlib 域归公开源码域 E-0081，静态未枚举；E-0080 raw 同槽 u32 =
/// 载荷写长，故类型 = 载荷长度低 16 位口径，见 E-0119 事实②）。
pub const CHUNK_SOURCE_LEN_OFF: u32 = 0xC;
/// ASYNCFILEOP +0x28 旗标实参域（E-0080 raw 块写入器两调用 × E-0092 事实①
/// 字段映射 param_6→+0x28）：0 = 8B 块头写、1 = 载荷写。
pub const WRITE_FLAG_HEADER: u32 = 0;
pub const WRITE_FLAG_PAYLOAD: u32 = 1;

// ---------------------------------------------------------------------------
// ASYNCFILEOP 节点与 8 桶序号表（E-0092 事实① raw FUN_6f878cc0 写入序）
// ---------------------------------------------------------------------------

/// ASYNCFILEOP 节点最小尺寸（回收器下限；不足时经 +0x24 回收器虚表槽 3
/// ——FUN_6f78a330(8,8) 家族——再分配到 0x30）。
pub const ASYNCFILEOP_MIN_SIZE: u32 = 0x30;
/// +0x00/+0x04：桶表侵入式链接对（分配时清零）。
pub const ASYNCFILEOP_OFF_LINK: [u32; 2] = [0x00, 0x04];
/// +0x08：序号（桶键；分配后由会话计数器回填，回收残留值即撞号查桶下标域）。
pub const ASYNCFILEOP_OFF_SEQ: u32 = 0x08;
/// +0x10/+0x14：64 位文件偏移（直入工作者 SetFilePointer 低/高双字）。
pub const ASYNCFILEOP_OFF_OFFSET: [u32; 2] = [0x10, 0x14];
/// +0x18：操作类型（写分发层首参）。
pub const ASYNCFILEOP_OFF_OP_KIND: u32 = 0x18;
/// 操作类型 0 = 写会话路（FUN_6f879dd0 五参转发）。
pub const ASYNCFILEOP_OP_KIND_WRITE_SESSION: u32 = 0;
/// 操作类型 1 = 通知绑定 post 路（FUN_6f879b00）。
pub const ASYNCFILEOP_OP_KIND_NOTIFY_POST: u32 = 1;
/// +0x1C：EDX 直通（写分发层 param_4 原样入节点——语义未证）。
pub const ASYNCFILEOP_OFF_EDX_PASSTHROUGH: u32 = 0x1c;
/// +0x20：长度。
pub const ASYNCFILEOP_OFF_LEN: u32 = 0x20;
/// +0x24：恒 0（raw 写入序在案）。
pub const ASYNCFILEOP_OFF_ZERO: u32 = 0x24;
/// +0x28：旗标（块写入器实参——0 块头/1 载荷，见 [`WRITE_FLAG_HEADER`]）。
pub const ASYNCFILEOP_OFF_FLAGS: u32 = 0x28;
/// +0x2C：buf。
pub const ASYNCFILEOP_OFF_BUF: u32 = 0x2c;
/// 序号 8 桶表桶数（(seq & 7) 分桶）。
pub const SEQ_BUCKET_COUNT: u32 = 8;
/// 每桶三字槽（0xC）步进。
pub const SEQ_BUCKET_STRIDE: u32 = 0xC;
/// 插入桶基：+0x5C + (seq & 7)×0xC（raw 表达式在案）。
pub const SEQ_BUCKET_INSERT_BASE_OFF: u32 = 0x5C;
/// 撞号查桶基：+0x64 +（回收节点残留序号 & 7)×0xC（raw 表达式在案）。
pub const SEQ_BUCKET_LOOKUP_BASE_OFF: u32 = 0x64;

// ---------------------------------------------------------------------------
// AsyncFile ctx 对象族 + 落盘链契约常量（E-0092 事实②③④ 摘要定案面）
// ---------------------------------------------------------------------------

/// AsyncFile ctx 链节点字段（链头 = [`SAVE_CONTEXT_CHAIN_VA`]）：
/// +0x8 next。
pub const CTX_NODE_OFF_NEXT: u32 = 0x8;
/// +0xC 键（分配/匹配两读法张力 = E-0092 未决①，沿留）。
pub const CTX_NODE_OFF_KEY: u32 = 0xc;
/// +0x10 通知（FUN_6f1645d0 绑 / FUN_6f1645f0 清，Interlocked 增减 +0x14）。
pub const CTX_NODE_OFF_NOTIFY: u32 = 0x10;
/// +0x14 引用计数/等待事件（拆除路径 WaitForSingleObject(-1) 等排空对象）。
pub const CTX_NODE_OFF_WAIT: u32 = 0x14;
/// +0x18/+0x1C 唤醒旗标对。
pub const CTX_NODE_OFF_WAKE: [u32; 2] = [0x18, 0x1c];
/// +0xC0 完成链表哨兵（自指链表；FUN_6f8790d0 完成节点插此）。
pub const CTX_COMPLETE_LIST_OFF: u32 = 0xc0;
/// AsyncFile ctx 对象尺寸（Ordinal_401 分配实参）。
pub const ASYNCFILE_CTX_SIZE: u32 = 200;
/// AsyncFile ctx 分配点源文件名（Ordinal_401 第二参）。
pub const ASYNCFILE_CTX_ALLOC_TAG: &str = "AsyncFile.cpp";
/// AsyncFile ctx 分配点行号（Ordinal_401 第三参）。
pub const ASYNCFILE_CTX_ALLOC_LINE: u32 = 0x116;
/// 会话 this+0x104 旗标（失败收尾 FUN_6f2f2d80 首检域；E-0092 事实③）。
pub const SESSION_CLOSE_FLAG_OFF: u32 = 0x104;

/// ctx 构造侧（构造 200B 对象 → 构造体 → 注册 → 传输接线 → 链查 → vcall）。
pub const FN_ASYNCFILE_CTX_CTOR: u32 = 0x6f87_91d0;
/// ctx 构造体（装 `AsyncFile::vftable` + 内嵌 `TInstanceRecycler<ASYNCFILEOP>`
/// + 0xC×8 回调队列 + +0xC0 哨兵链表）。
pub const FN_ASYNCFILE_CTX_INIT: u32 = 0x6f87_8760;
/// ctx 注册（管理器 +0x18 u16 序号分配〔回绕 +0x1C 旗标→全链撞号走查〕→
/// node+0xC=序号 → 插管理器 +0xC0 链）。
pub const FN_ASYNCFILE_CTX_REGISTER: u32 = 0x6f87_9720;
/// ctx 拆除（链查 → 栈锚 → WaitForSingleObject(0xffffffff) 等工作者排空 →
/// 复查 → vcall slot0(1)=析构）。
pub const FN_ASYNCFILE_CTX_TEARDOWN: u32 = 0x6f87_8ef0;
/// ctx 关闭（+0x14 域，拆除同构前半）。
pub const FN_ASYNCFILE_CTX_CLOSE: u32 = 0x6f87_9d10;
/// 六路控制分发器（case0 绑通知/case2 清通知/case3 唤醒/case4-5 post+释放）。
pub const FN_ASYNCFILE_CTL_DISPATCH: u32 = 0x6f87_94a0;
/// 完成投递（按序号查桶 → node+0x24=结果 → 插 ctx +0xC0 完成链表）。
pub const FN_ASYNCFILE_COMPLETE_POST: u32 = 0x6f87_90d0;
/// 通知绑定路径 post（op 类型 1：链查 → +0x10≠0 → 入队 → 传输提交）。
pub const FN_ASYNCFILE_NOTIFY_POST: u32 = 0x6f87_9b00;
/// 引用计数自增 thunk（→FUN_6f152c10 = LOCK 原子自增）。
pub const FN_ASYNCFILE_REFCOUNT_INC: u32 = 0x6f87_9700;
/// 引用计数自减（FUN_6f152ac0；减到 0 且 ctx+0x20 置位 → FUN_6f1587b0=
/// SetEvent 唤醒工作者）。
pub const FN_ASYNCFILE_REFCOUNT_DEC: u32 = 0x6f87_92e0;
/// 按序号摘链回收（FUN_6f78a5c0(node,0x30,`__AUASYNCFILEOP__`,-2)——
/// 节点类型名直证）。
pub const FN_ASYNCFILE_RECYCLE_SEQ: u32 = 0x6f87_8e00;
/// 传输投递守卫（ECX 空 → Ordinal_465(0x57)=E-0092 未决⑥）。
pub const FN_TRANSPORT_SUBMIT: u32 = 0x6f16_4310;
/// 传输投递体（EnterCS(+0x44) → 句柄[0x6C]==-1 门 → 0x34 节点入 +0x74 队列
/// → vcall vtable+0x28）。
pub const FN_TRANSPORT_SUBMIT_INNER: u32 = 0x6f16_81a0;
/// OsTcp 提交节点分配体（`Ordinal_401(0x34,"W32\OsTcp.cpp",0x146c)`）。
pub const FN_TRANSPORT_NODE_34: u32 = 0x6f16_2c40;
/// 传输提交守卫（失败回收对的提交侧）。
pub const FN_TRANSPORT_KICK: u32 = 0x6f16_42e0;
/// 传输提交体（`Ordinal_401(0x2c,"W32\OsTcp.cpp",0x1499)` 0x2C 节点 → 入
/// +0x80 队列 → vtable+0x14 kick → vtable+0x2c 分发）。
pub const FN_TRANSPORT_KICK_INNER: u32 = 0x6f16_4d90;
/// **AsyncFile 工作者线程主循环**：WaitForSingleObject(+0x8C) → 写队列(+0x78)
/// SetFilePointer(64 位偏移)+WriteFile → vcall vtable+0x1c → 读队列(+0x84)
/// ReadFile 同构 → vtable+0x20 → 句柄==-1 退出。
pub const FN_ASYNCFILE_WORKER_LOOP: u32 = 0x6f16_6c80;
/// IOCP 变体（OVERLAPPED=node+8；错误≠ERROR_IO_PENDING → 完成端口投递）。
pub const FN_WORKER_IOCP_VARIANT: u32 = 0x6f16_6300;
/// socket 变体（send 指针非空走 send+WSAGetLastError，否则 WriteFile）。
pub const FN_WORKER_SOCKET_VARIANT: u32 = 0x6f16_6370;
/// 文件接入（CreateFileA → `OsNet::FILECONNECT::vftable` 0x24B 对象 →
/// FUN_6f160860〔体未开，E-0092 未决④〕）。
pub const FN_FILE_CONNECT: u32 = 0x6f16_07a0;

/// OsTcp 提交节点尺寸（提交路）。
pub const OSTCP_NODE_SIZE_SUBMIT: u32 = 0x34;
/// OsTcp 提交队列偏移。
pub const OSTCP_QUEUE_SUBMIT_OFF: u32 = 0x74;
/// OsTcp kick 节点尺寸（提交收尾路）。
pub const OSTCP_NODE_SIZE_KICK: u32 = 0x2c;
/// OsTcp kick 队列偏移。
pub const OSTCP_QUEUE_KICK_OFF: u32 = 0x80;

/// 工作者队列节点（与 ASYNCFILEOP 字段错位一跳——转换发生在 OsTcp 队列 →
/// 工作者队列之间，E-0092 未决③）：+0x10/+0x14 64 位文件偏移。
pub const WORKER_NODE_OFF_OFFSET: [u32; 2] = [0x10, 0x14];
/// 工作者节点 +0x28 长度。
pub const WORKER_NODE_OFF_LEN: u32 = 0x28;
/// 工作者节点 +0x30 buf。
pub const WORKER_NODE_OFF_BUF: u32 = 0x30;
/// 写完成回调 vtable 偏移。
pub const WORKER_WRITE_DONE_VT_OFF: u32 = 0x1c;
/// 读完成回调 vtable 偏移。
pub const WORKER_READ_DONE_VT_OFF: u32 = 0x20;
/// IOCP 变体错误门（错误≠此值 → PostQueuedCompletionStatus）。
pub const ERROR_IO_PENDING: u32 = 0x3e5;

/// WriteFile IAT 槽 VA（E-0092 事实③：xrefs 恰 11 址、7 容器全解）。
pub const WRITEFILE_IAT_VA: u32 = 0x6f94_e174;
/// WriteFile IAT 槽内 4B 冻结转写（文件序字节；LE u32 = 0x00b56f00）。
pub const WRITEFILE_IAT_SLOT_BYTES: [u8; 4] = [0x00, 0x6f, 0xb5, 0x00];
/// Game.dll 加载基址（E-0092 事实⑥：IAT 槽值 0x00b56f00 为本映像 RVA，
/// +0x6F000000 → 0x6fb56f00 落 Game.dll 自身 `.rdata` 导入名表（hint+名
/// "WriteFile"）——基址证实口径）。
pub const GAME_IMAGE_BASE: u32 = 0x6f00_0000;

// ---------------------------------------------------------------------------
// 写侧编排模型层（E-0092 事实①-⑥ 编排面；并行窗G——会话序号推进/回绕 ×
// 工作者完成回调契约 × 写分发门序 × 失败路径动作 × 块头·载荷中继实参 ×
// 控制分发器六路分支。消费上方契约常量段〔SW 让面保留段收编〕+ 在库
// raw；运行期时序不含，未决①-⑥沿留不实现）
// ---------------------------------------------------------------------------

/// 锁 A（管理器链锁）进/出对（`DAT_6fbf169c` 链操作包裹；E-0092 事实②③）。
pub const FN_LOCK_A_ENTER: u32 = 0x6f15_7840;
pub const FN_LOCK_A_LEAVE: u32 = 0x6f15_8460;
/// ctx 内嵌临界区进/出对（桶表操作包裹，E-0055 同族；事实①③）。
pub const FN_CTX_ENTER_CS: u32 = 0x6f15_77e0;
pub const FN_CTX_LEAVE_CS: u32 = 0x6f15_8440;
/// SetEvent 原语（唤醒旗标置位侧统一出口）。
pub const FN_SET_EVENT: u32 = 0x6f15_87b0;
/// WaitForSingleObject 原语（拆除/关闭传 0xffffffff 等工作者排空；事实②）。
pub const FN_WAIT_SINGLE_OBJECT: u32 = 0x6f15_8940;
/// LOCK 原子自增/自减原语对（`FUN_6f152c10`/`FUN_6f152ac0`；事实③）。
pub const FN_LOCK_ATOMIC_INC: u32 = 0x6f15_2c10;
pub const FN_LOCK_ATOMIC_DEC: u32 = 0x6f15_2ac0;
/// 通知绑定原语对（case0 绑 `FUN_6f1645d0` → ctx+0x10 / case2 清
/// `FUN_6f1645f0`；事实②）。
pub const FN_NOTIFY_BIND: u32 = 0x6f16_45d0;
pub const FN_NOTIFY_CLEAR: u32 = 0x6f16_45f0;
/// 回收器释放原语（`CDataRecycler.cpp:0x60`；耗尽走 vtable+0x10）。
pub const FN_RECYCLER_FREE: u32 = 0x6f78_a5c0;
/// `TInstanceRecycler` 子件构造原语（实参对见 [`ASYNCFILE_RECYCLER_INIT_ARGS`]）。
pub const FN_RECYCLER_SUBCTOR: u32 = 0x6f78_a330;
/// ctx 回调队列/桶表初始化原语（`FUN_6f771ab4(+0x5C, 0xC, 8, cbA, cbB)`）。
pub const FN_CALLBACK_QUEUE_INIT: u32 = 0x6f77_1ab4;
/// 内嵌 `TInstanceRecycler<ASYNCFILEOP>` 初始化实参对（`FUN_6f78a330(8,8)`）。
pub const ASYNCFILE_RECYCLER_INIT_ARGS: [u32; 2] = [8, 8];
/// ctx 构造体回调队列初始化回调对（事实②「0xC×8 回调队列」——与事实① 8 桶
/// 表为同一 0x60 字节区的两读法，按登记并存）。
pub const ASYNCFILE_CALLBACK_A_VA: u32 = 0x6f2f_18c0;
pub const ASYNCFILE_CALLBACK_B_VA: u32 = 0x6f2f_1b20;
/// 完成链表哨兵三元组（事实②：+0xBC=0、+0xC0=自指、+0xC4=~自指；
/// +0xC0 即 [`CTX_COMPLETE_LIST_OFF`]）。
pub const CTX_COMPLETED_SENTINEL_ZERO_OFF: u32 = 0xBC;
pub const CTX_COMPLETED_SENTINEL_SELF_OFF: u32 = 0xC0;
pub const CTX_COMPLETED_SENTINEL_NOT_SELF_OFF: u32 = 0xC4;
/// ctx 内嵌临界区偏移（活档指令 `lea ecx,[edi+0x3C]` 直锚；本窗零桥
/// 活档直读登记，仅作字段面注记）。
pub const ASYNCFILE_CTX_OFF_CRITICAL_SECTION: u32 = 0x3C;
/// ASYNCFILEOP 回收标签串 VA（`FUN_6f78a5c0` 第 3 参；Ghidra 符号
/// `s___AUASYNCFILEOP___6fb8a8bc`——活档实串为 RTTI 形名
/// `.?AUASYNCFILEOP@@`，节点类型=ASYNCFILEOP 三线互证的第三线）。
pub const ASYNCFILEOP_TAG_VA: u32 = 0x6fb8_a8bc;
/// 块写失败路径前检（事实⑤：`FUN_6f2f2f10` 先于会话门检查）。
pub const FN_WRITE_FAIL_PRE: u32 = 0x6f2f_2f10;
/// 块写失败路径调用的 ctx 拆除 thunk（字节级 `e9 rel32` →
/// [`FN_ASYNCFILE_CTX_TEARDOWN`]；本窗零桥活档直读登记）。
pub const FN_WRITE_FAIL_CTX_THUNK: u32 = 0x6f87_8c60;

// —— 工作者宿主对象字段（事实③；与工作者节点字段
// [`WORKER_NODE_OFF_OFFSET`] 分离）——

/// 工作者宿主：内嵌临界区 +0x44。
pub const WORKER_HOST_OFF_CRITICAL_SECTION: u32 = 0x44;
/// 工作者宿主：文件句柄 +0x6C（==-1 退出哨兵）。
pub const WORKER_HOST_OFF_FILE_HANDLE: u32 = 0x6C;
/// 工作者宿主：等待事件 +0x8C（主循环 WaitForSingleObject 对象）。
pub const WORKER_HOST_OFF_EVENT: u32 = 0x8C;
/// 工作者宿主：写队列 +0x78。
pub const WORKER_HOST_OFF_WRITE_QUEUE: u32 = 0x78;
/// 工作者宿主：读队列 +0x84。
pub const WORKER_HOST_OFF_READ_QUEUE: u32 = 0x84;
/// 工作者节点 buf 指针偏移（读路）。
pub const WORKER_READ_NODE_OFF_BUF: u32 = 0x28;
/// 工作者节点长度偏移（读路）。
pub const WORKER_READ_NODE_OFF_LEN: u32 = 0x24;
/// vcall 步进槽（vtable+0x18，每节点处理毕调用）。
pub const WORKER_VT_OFF_STEP: u32 = 0x18;
/// 句柄哨兵 -1（主循环退出门）。
pub const WORKER_EXIT_HANDLE: u32 = 0xFFFF_FFFF;
/// 无限等待实参（0xffffffff）。
pub const WAIT_INFINITE: u32 = 0xFFFF_FFFF;
/// `SetFilePointer` 起点（FILE_BEGIN=0，第四参）。
pub const SETFILEPOINTER_BEGIN: u32 = 0;

/// 会话序号计数器模型（ctx +0x54 计数器 × +0x58 回绕旗标；事实①）。
///
/// 推进语义：计数先自增后取值；u16 域回绕到 0 时置 +0x58 旗标——旗标一旦
/// 置位即闩锁（伪码 `(+0x58)==0 → 跳过走查` 原式），后续每次入队都先对
/// 撞号桶走查。**宽度张力注记（仲裁注记在档口径）**：契约登记 u16 域
/// （块头序号域，事实④/§5），活档/伪码实为 dword 宽度自增（`inc dword
/// [ctx+0x54]`）——单调/回绕旗标/8 桶语义不受宽度口径影响，沿留不裁决。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SessionSeqCounter {
    counter: u16,
    wrap_flag: bool,
}

impl SessionSeqCounter {
    pub const fn new() -> Self {
        Self {
            counter: 0,
            wrap_flag: false,
        }
    }

    /// 当前计数值（ctx +0x54）。
    pub const fn counter(&self) -> u16 {
        self.counter
    }

    /// 回绕闩锁旗标（ctx +0x58；构造体清零，与事实②构造链交叉）。
    pub const fn wrap_flag(&self) -> bool {
        self.wrap_flag
    }

    /// 本入队是否需撞号桶走查（旗标闩锁即需）。
    pub const fn requires_wrap_scan(&self) -> bool {
        self.wrap_flag
    }

    /// 推进一拍（先自增后取值），返回新序号——分配给节点 +0x8 桶键并随
    /// 写分发层返回（块头 u16 序号域即此计数）。
    pub fn next(&mut self) -> u16 {
        self.counter = self.counter.wrapping_add(1);
        if self.counter == 0 {
            self.wrap_flag = true;
        }
        self.counter
    }
}

impl Default for SessionSeqCounter {
    fn default() -> Self {
        Self::new()
    }
}

/// 序号 → 桶下标（`(seq & 7)`，事实①）。
pub fn seq_bucket_index(seq: u16) -> u32 {
    (seq as u32) & (SEQ_BUCKET_COUNT - 1)
}

/// 序号 → 插入桶偏移（插基 `+0x5C + (seq&7)×0xC` 表达式）。
pub fn seq_bucket_insert_off(seq: u16) -> u32 {
    SEQ_BUCKET_INSERT_BASE_OFF + seq_bucket_index(seq) * SEQ_BUCKET_STRIDE
}

/// 键 → 撞号查桶偏移（查基 `+0x64 + (键&7)×0xC` 表达式；键=节点 +0x8
/// 回收残留序号的读法在 raw 伪码在案——两基相差 8，均按登记面保留）。
pub fn seq_bucket_lookup_off(key: u32) -> u32 {
    SEQ_BUCKET_LOOKUP_BASE_OFF + (key & (SEQ_BUCKET_COUNT - 1)) * SEQ_BUCKET_STRIDE
}

/// 工作者队列种类（事实③：写队列 +0x78 / 读队列 +0x84，主循环先写后读）。
///
/// **未决③字段错位一跳**：工作者节点取 buf/len 的偏移（写 {len@+0x28,
/// buf@+0x30}、读 {len@+0x24, buf@+0x28}）与会话侧 ASYNCFILEOP
/// {len@+0x20, buf@+0x2C} 不同——转换发生在 OsTcp 队列→工作者队列之间，
/// 两组偏移均按登记面保留，本模型不做对齐消解。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkerQueue {
    /// 写队列（+0x78）：SetFilePointer + WriteFile，完成回调 vtable+0x1C。
    Write,
    /// 读队列（+0x84）：SetFilePointer + ReadFile，完成回调 vtable+0x20。
    Read,
}

impl WorkerQueue {
    /// 工作者宿主对象上的队列偏移。
    pub const fn host_off(self) -> u32 {
        match self {
            Self::Write => WORKER_HOST_OFF_WRITE_QUEUE,
            Self::Read => WORKER_HOST_OFF_READ_QUEUE,
        }
    }

    /// 工作节点 buf 指针偏移（WriteFile/ReadFile 第二参源）。
    pub const fn node_buf_off(self) -> u32 {
        match self {
            Self::Write => WORKER_NODE_OFF_BUF, // +0x30
            Self::Read => WORKER_READ_NODE_OFF_BUF,
        }
    }

    /// 工作节点长度偏移（WriteFile/ReadFile 第三参源）。
    pub const fn node_len_off(self) -> u32 {
        match self {
            Self::Write => WORKER_NODE_OFF_LEN, // +0x28
            Self::Read => WORKER_READ_NODE_OFF_LEN,
        }
    }

    /// 完成 vcall 槽偏移（vtable 相对；实参 = 节点+8）。
    pub const fn completion_vt_off(self) -> u32 {
        match self {
            Self::Write => WORKER_WRITE_DONE_VT_OFF,
            Self::Read => WORKER_READ_DONE_VT_OFF,
        }
    }
}

/// 控制分发器分支（`FUN_6f8794a0` switch(param_3) 六路；事实②）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AsyncFileControlBranch {
    /// case 0：绑通知（`FUN_6f1645d0` → ctx+0x10；+0x18 置位 → SetEvent）。
    BindNotify,
    /// case 1：空支（落默认返 0）。
    Empty,
    /// case 2：清通知（`FUN_6f1645f0` → ctx+0x10=0；+0x1C 置位 → SetEvent）。
    ClearNotify,
    /// case 3：唤醒（链查 → +0x18 置位 → SetEvent）。
    Wake,
    /// case 4/5：post（`FUN_6f8790d0` 按序号取完成节点 → 插 +0xC0 链）+
    /// `FUN_6f8792e0` 释放。
    PostRelease,
    /// 其余：返 0。
    Default,
}

/// case 值 → 控制分发器分支（case 4 与 case 5 同支）。
pub fn asyncfile_control_branch(case: i32) -> AsyncFileControlBranch {
    match case {
        0 => AsyncFileControlBranch::BindNotify,
        1 => AsyncFileControlBranch::Empty,
        2 => AsyncFileControlBranch::ClearNotify,
        3 => AsyncFileControlBranch::Wake,
        4 | 5 => AsyncFileControlBranch::PostRelease,
        _ => AsyncFileControlBranch::Default,
    }
}

// —— 写分发门序模型（事实①/④：FUN_6f879dd0）——

/// [`FN_BIT_WRITE_SCHED`] 门序（登记序；末段失败支 = 投递失败回收对）。
pub const DISPATCH_GATE_STAGES: [&str; 7] = [
    "ECX空→返0",
    "锁A进",
    "DAT_6fbf169c 链查 node+0xC==this",
    "通知已绑门 +0x10≠0",
    "FUN_6f878cc0 入队（首参=操作类型0）",
    "FUN_6f879700 引用++",
    "FUN_6f164310 传输投递（失败→FUN_6f878e00 按序号回收+FUN_6f8792e0 引用--→seq=0）",
];

/// 写分发层结果模型（门序各关口终态；成功返 seq、其余返 0）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DispatchOutcome {
    /// 会话指针空（ECX==0）→ 返 0。
    SessionNull,
    /// 链查未命中（无本会话 ctx）→ 返 0。
    ChainMiss,
    /// 命中但通知未绑（node+0x10==0）→ 不入队，返 0。
    NotifyUnbound,
    /// 入队 + 引用++ + 投递成功 → 返 seq。
    Submitted { seq: u16 },
    /// 投递失败 → 按序号回收节点 + 引用-- → 返 0。
    SubmitFailedRecycled { seq: u16 },
}

/// 写分发门序求值。`seq` 为入队原语分配的序号（仅后两态有效）。
pub fn write_dispatch_outcome(
    ecx_null: bool,
    chain_hit: bool,
    notify_bound: bool,
    submit_ok: bool,
    seq: u16,
) -> DispatchOutcome {
    if ecx_null {
        DispatchOutcome::SessionNull
    } else if !chain_hit {
        DispatchOutcome::ChainMiss
    } else if !notify_bound {
        DispatchOutcome::NotifyUnbound
    } else if submit_ok {
        DispatchOutcome::Submitted { seq }
    } else {
        DispatchOutcome::SubmitFailedRecycled { seq }
    }
}

// —— 失败路径动作模型（事实⑤：FUN_6f2f2c10）——

/// 块写失败路径动作（先 [`FN_WRITE_FAIL_PRE`]，后会话门
/// [`WRITE_SESSION_GATE_OFF`] 非 0 才拆 ctx 并清门）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockWriteFailAction {
    /// 会话门已 0（ctx 已不在）→ 无动作。
    Noop,
    /// 会话门非 0 → 经拆除 thunk 拆 AsyncFile ctx → 清 +0x100。
    TeardownCtxThenClearGate,
}

/// 失败路径求值（`FUN_6f2f2c10` 体内唯一分支）。
pub fn block_write_fail_action(session_active: bool) -> BlockWriteFailAction {
    if session_active {
        BlockWriteFailAction::TeardownCtxThenClearGate
    } else {
        BlockWriteFailAction::Noop
    }
}

// —— 块头/载荷中继实参模型（事实④/⑥：FUN_6f2f2a80 两调用点实参钉死）——

/// 块写入器的两型 [`FN_BIT_WRITE_RELAY`] 调用（实参钉死：头写
/// `(+0x210,+0x214, 8, 0, hdr)` / 载荷写 `(+0x210,+0x214, 源+0xC长度, 1, src)`；
/// 8B 块头类型 = `NetGameStore::ChunkHeader`〔RTTI 正名，事实⑥〕）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockWriteRelay {
    /// 8B 块头写。
    Header,
    /// 载荷写。
    Payload,
}

impl BlockWriteRelay {
    /// 中继长度实参（载荷写取源缓冲 [`CHUNK_SOURCE_LEN_OFF`] 槽的长度值）。
    pub const fn relay_len(self, payload_len: u32) -> u32 {
        match self {
            Self::Header => CHUNK_HEADER_LEN as u32,
            Self::Payload => payload_len,
        }
    }

    /// 中继旗标实参（→ 节点 [`ASYNCFILEOP_OFF_FLAGS`] 槽）。
    pub const fn relay_flag(self) -> u32 {
        match self {
            Self::Header => WRITE_FLAG_HEADER,
            Self::Payload => WRITE_FLAG_PAYLOAD,
        }
    }
}

// ---------------------------------------------------------------------------
// 写会话级整合（E-0092 认领刀·刀③）：编排模型层既有件（SessionSeqCounter/
// WorkerQueue 门序/BlockWriteRelay/失败路径/控制分发器）串成完整写会话，与
// E-0119 读侧回环对拍。
//
// **+0x54 宽度张力按档处置 = 沿留登记不猜**（e0092.md 仲裁注记口径：契约
// u16 域 vs 活档 dword 自增 `ff 46 54`——模型按契约 u16 承载，单调/回绕
// 旗标/8 桶语义不受宽度口径影响）。
//
// **边界（认领块硬边界）**：AsyncFile 真线程/IO 时机运行期行为后置——会话
// 缓冲为本模型镜像（真落盘 = AsyncFile 工作者域）；zlib 压缩泵本体不实现
// （E-0081 公开源码域转写归后续刀）——载荷以「压缩泵输出」为输入；
// G 窗既有口径段（上方两段）不重做只消费；E-0092 未决①-⑥原样沿留。
// ---------------------------------------------------------------------------

/// 槽 11 写会话开启体的 deflateInit2_ 薄壳调用点（E-0092 §5：deflate 初始化
/// 薄壳 [`FN_SESSION_SHELL_DEFLATE`] 全引擎**唯一**调用点——写侧 windowBits=15
/// 唯一实例的开启现场；`e8 rel32` 直锚见 tests/save_write_session_e0092.rs）。
pub const SLOT11_INIT_CALL_SITE: u32 = 0x6f2f_1df5;

/// 槽 11 会话开启 shell 实参族（E-0076 §2 会话对形态 + E-0081 参数契约；
/// 顺序 = FUN_6f886ec0 调用面登记序）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeflateOpenParams {
    /// 版本门串（[`ZLIB_VERSION`] "1.1.4"）。
    pub version: &'static str,
    /// z_stream 尺寸（[`Z_STREAM_SIZE`] 0x38）。
    pub stream_size: u32,
    /// 压缩等级（[`Z_DEFAULT_COMPRESSION_LEVEL`] 6）。
    pub level: u32,
    /// method（[`Z_DEFLATED`] 8）。
    pub method: u32,
    /// windowBits（[`SAVE_WINDOW_BITS`] 15——E-0092 §5 写侧唯一实例）。
    pub window_bits: u32,
    /// memLevel（[`SAVE_MEM_LEVEL`] 8）。
    pub mem_level: u32,
    /// strategy（[`Z_DEFAULT_STRATEGY`] 0）。
    pub strategy: u32,
}

/// 槽 11 开启契约实参（冻结值）。
pub const DEFLATE_OPEN_PARAMS: DeflateOpenParams = DeflateOpenParams {
    version: ZLIB_VERSION,
    stream_size: Z_STREAM_SIZE,
    level: Z_DEFAULT_COMPRESSION_LEVEL,
    method: Z_DEFLATED,
    window_bits: SAVE_WINDOW_BITS,
    mem_level: SAVE_MEM_LEVEL,
    strategy: Z_DEFAULT_STRATEGY,
};

/// ASYNCFILEOP 入队镜像快照（会话侧字段面；E-0092 事实① 九字段契约的
/// 会话级产物；`+0x1C EDX 直通` 的现场值块写路未钉——按 0 承载，未证沿留）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AsyncFileOpSnapshot {
    /// `+0x8` 序号（桶键 = [`SessionSeqCounter`] 分配值）。
    pub seq: u16,
    /// `+0x10/+0x14` 64 位文件偏移（中继时游标值）。
    pub offset: u64,
    /// `+0x18` 操作类型（块写路 = [`ASYNCFILEOP_OP_KIND_WRITE_SESSION`]）。
    pub op_kind: u32,
    /// `+0x1C` EDX 直通（块写路现场未钉，按 0 承载——未证沿留）。
    pub edx_passthrough: u32,
    /// `+0x20` 长度（中继长度实参）。
    pub len: u32,
    /// `+0x28` 旗标（[`WRITE_FLAG_HEADER`]/[`WRITE_FLAG_PAYLOAD`]）。
    pub flags: u32,
    /// 8 桶表插入偏移（`+0x5C + (seq&7)×0xC` 表达式产物，
    /// [`seq_bucket_insert_off`]）。
    pub bucket_insert_off: u32,
}

/// 写会话错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WriteSessionError {
    /// 会话门关（+0x100 已清/关闭旗标置位）——E-0092 事实⑤ 失败路径后的
    /// 不再写形态。
    SessionClosed,
}

/// 写会话级整合模型（E-0092 事实①④⑤⑥ 编排 + E-0080 raw 块写入器两调用点
/// 实参钉死 + E-0119 读侧对合端）。
///
/// 字段逐项对应会话对象登记域（E-0076 §2/E-0092 事实①⑤）；`archive` 为
/// 已落盘块流的模型镜像（真落盘 = [`FN_ASYNCFILE_WORKER_LOOP`] 域，运行期
/// 不建模）。压缩泵不实现（E-0081 转写归后续刀）——[`WriteSession::
/// write_chunk`] 以压缩泵输出载荷为输入。
#[derive(Debug, Clone, Default)]
pub struct WriteSession {
    /// `+0x100` 会话激活门（[`WRITE_SESSION_GATE_OFF`]）。
    pub gate_active: bool,
    /// `+0x104` 关闭旗标（[`SESSION_CLOSE_FLAG_OFF`]；失败收尾
    /// [`block_write_fail_action`] 域）。
    pub close_flag: bool,
    /// `+0x54/+0x58` 序号计数器（宽度张力沿留注记见 [`SessionSeqCounter`]）。
    pub seq: SessionSeqCounter,
    /// `+0x210/+0x214` 64 位文件偏移游标。
    pub cursor: FileOffsetCursor,
    /// `+0x20c` 块计数（[`BLOCK_COUNT_OFF`]）。
    pub block_count: u32,
    /// `+0x208` 末块载荷长（[`LAST_PAYLOAD_LEN_OFF`]）。
    pub last_payload_len: u32,
    /// 槽 14 回拷对镜像 {+0x21c, +0x220, +0x218}（[`SLOT14_ROLLBACK_COPIES`]
    /// dest←src 语义；恢复方向「回退嫌疑」未证——E-0076 未决⑤，只存快照）。
    pub rollback_copy: Option<(u32, u32, u32)>,
    /// AsyncFile ctx 已绑定（E-0092 事实②注册链 + 事实④ `node+0xC==this`
    /// 链查命中域）。
    pub ctx_bound: bool,
    /// 通知已绑（E-0092 事实④ `node+0x10≠0` 门——未绑 = 分发不入队）。
    pub notify_bound: bool,
    /// 已投递 ASYNCFILEOP 镜像序（头/载荷两条/块）。
    pub ops: Vec<AsyncFileOpSnapshot>,
    /// 写分发门序结果账（[`DispatchOutcome`] 序）。
    pub dispatches: Vec<DispatchOutcome>,
    /// 已落盘块流镜像（8B 头 + 载荷连续；= [`read_save_archive`] 的输入形）。
    pub archive: Vec<u8>,
}

impl WriteSession {
    /// 槽 11 写会话开启（E-0076 §2 懒旗/回调对/shell 形态 + E-0092 事实②④
    /// ctx 注册与通知绑定）：gate 置位、计数器/游标/块计数清零、ctx 绑定 +
    /// 通知绑定（模型面——真线程/IO 后置）；shell 实参族 =
    /// [`DEFLATE_OPEN_PARAMS`]（唯一调用点 [`SLOT11_INIT_CALL_SITE`]）。
    pub fn open() -> Self {
        Self {
            gate_active: true,
            close_flag: false,
            seq: SessionSeqCounter::new(),
            cursor: FileOffsetCursor::new(),
            block_count: 0,
            last_payload_len: 0,
            rollback_copy: None,
            ctx_bound: true,
            notify_bound: true,
            ops: Vec::new(),
            dispatches: Vec::new(),
            archive: Vec::new(),
        }
    }

    /// 写分发门序求值（E-0092 事实④ [`DISPATCH_GATE_STAGES`]——会话级整合
    /// 中 ECX 空/链查 miss 两态不发生〔ctx 已绑定〕，投递成功即 Submitted）。
    fn dispatch(&mut self, seq: u16) -> DispatchOutcome {
        let outcome = write_dispatch_outcome(false, self.ctx_bound, self.notify_bound, true, seq);
        self.dispatches.push(outcome);
        outcome
    }

    /// 中继一拍（[`BlockWriteRelay`] 实参模型 → ASYNCFILEOP 快照 + 游标推进 +
    /// 块流镜像追加；E-0092 事实① 字段写入序 + E-0080 raw 两调用点实参）。
    fn relay(&mut self, which: BlockWriteRelay, bytes: &[u8], seq: u16) -> AsyncFileOpSnapshot {
        let snapshot = AsyncFileOpSnapshot {
            seq,
            offset: ((self.cursor.hi as u64) << 32) | self.cursor.lo as u64,
            op_kind: ASYNCFILEOP_OP_KIND_WRITE_SESSION,
            edx_passthrough: 0,
            len: which.relay_len(bytes.len() as u32),
            flags: which.relay_flag(),
            bucket_insert_off: seq_bucket_insert_off(seq),
        };
        self.ops.push(snapshot);
        self.cursor.advance(bytes.len() as u32);
        self.archive.extend_from_slice(bytes);
        snapshot
    }

    /// 块写入器会话级整合（E-0080 raw `FUN_6f2f2a80` 形态转录 + E-0119 事实②
    /// 长度恢复口径）：门序（gate 关 = [`WriteSessionError::SessionClosed`]）→
    /// 序号推进（[`SessionSeqCounter::next`]，回绕闩锁在计数器内）→ 8B 块头
    /// （kind = 载荷长低 16 位〔`src+0xC` 双口径，载荷 >0xFFFF 读侧不可恢复
    /// = E-0119 未决③域〕、seq、双校验折叠〔校验源 = 压缩泵域输入，
    /// 被哈希域未证 E-0092 未决②，原样承载〕）→ 头中继（8, 0）→ 载荷中继
    /// （len, 1）→ 块计数/末块长 + 提前 return 语义（[`FN_WRITE_TAIL`] 仅
    /// 门关/写败路走，E-0119 事实②）→ 写分发 Submitted{seq}。
    ///
    /// 返回 (块头, 头中继快照, 载荷中继快照)。
    pub fn write_chunk(
        &mut self,
        payload: &[u8],
        checksums: [u32; 2],
    ) -> Result<(ChunkHeader, AsyncFileOpSnapshot, AsyncFileOpSnapshot), WriteSessionError> {
        if !self.gate_active || self.close_flag {
            return Err(WriteSessionError::SessionClosed);
        }
        let seq = self.seq.next();
        let header = ChunkHeader::with_folds(payload.len() as u16, seq, checksums[0], checksums[1]);
        let hdr_snapshot = self.relay(BlockWriteRelay::Header, &header.encode(), seq);
        let payload_snapshot = self.relay(BlockWriteRelay::Payload, payload, seq);
        // 成功路径（E-0080 raw）：+0x20C++、+0x208=len 后提前 return。
        self.block_count += 1;
        self.last_payload_len = payload.len() as u32;
        let dispatch = self.dispatch(seq);
        debug_assert!(matches!(dispatch, DispatchOutcome::Submitted { .. }));
        Ok((header, hdr_snapshot, payload_snapshot))
    }

    /// 槽 14 回拷（E-0076 §2：+0x21c←+0x210、+0x220←+0x214、+0x218←+0x20c——
    /// 三对回拷快照；「写会话回退嫌疑」的恢复方向未证，本模型只存不恢复）。
    pub fn snapshot_rollback(&mut self) {
        self.rollback_copy = Some((self.cursor.lo, self.cursor.hi, self.block_count));
    }

    /// 块写失败路径动作（E-0092 事实⑤ [`block_write_fail_action`]：会话门
    /// 非 0 → 拆 AsyncFile ctx + 清 +0x100 + 关闭旗标 [+0x104]）。
    pub fn fail_block(&mut self) {
        if block_write_fail_action(self.gate_active)
            == BlockWriteFailAction::TeardownCtxThenClearGate
        {
            self.ctx_bound = false;
            self.gate_active = false;
            self.close_flag = true;
        }
    }

    /// 会话序号域现状（+0x54 计数/回绕闩锁旗标 +0x58）。
    pub fn seq_state(&self) -> (u16, bool) {
        (self.seq.counter(), self.seq.wrap_flag())
    }

    /// 会话缓冲（已落盘块流镜像；= 读侧 [`read_save_archive`] 可解析形）。
    pub fn archive_bytes(&self) -> &[u8] {
        &self.archive
    }
}
