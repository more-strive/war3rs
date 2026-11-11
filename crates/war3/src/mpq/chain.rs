//! Storm 档案链生命周期**写侧**产品化（E-0098 主契约 + E-0044 插入序/参形）。
//!
//! 读侧（0x1f850 查档编排、探查环、本地盘门）已由 [`super::lookup`]（E-0093）
//! 产品化，其 `Node`/`Volume` 视图的四个字段当时标注「写方语义未决，装配层显式
//! 给值」：+0x114（禁本地盘回退）、+0x150（volume 间接）、+0x154（前缀串）、
//! +0x258（跳过计数）。本模块按 E-0098 的字段写序实现这些字段的全部写方——
//! 266 基准开档 / 268 文件开档三出口 / 293 重开与嵌套挂载 / 0x23070 别名开档 /
//! 0x221e0 ±1 开关计数——以及 FILEREC 读函数（0x20110）与流式顺序读状态机。
//!
//! 对象族定案（E-0098 RTTI 名串直读）：`ARCHIVEREC@SFile@Storm`（0x25cB 档案链
//! 节点）× `FILEREC`（0x20600 池文件节点）——同偏移字段双语义是**两类对象**：
//! +0x118 档侧=插入序键 / 文侧=父 block 表项；+0x150 档侧=源档指针（别名）/
//! 文侧=流式状态标签；+0x154 档侧=自身名内联串 / 文侧=顺序读字节累加器。
//!
//! 适用范围（沿 E-0098）：静态字节结构与字段写序。显式未决不实现：`[0x1505771c]`
//! .bss 全局写方、回调对 setter/消费方、`0x7de0` 体、`0x2b830` flags 位语义、
//! `0x1f0c0/0x1f2f0` 名折叠与开档查找体、`0x1e600` 析构体内部、0x23070/0x22a90
//! 序号归属、FILEREC 池 +0x158 头部逐槽语义（+0x24/+0x1c 已证）。
//!
//! 证据锚：`docs/evidence/e0098.md`、`evidence/summaries/e0098-storm-chain-life.txt`
//! （断言 102/102）、`docs/evidence/e0044.md`（0x20af0 插入段/266 入口段/293 全量）、
//! `evidence/summaries/e0044-mpq-priority.txt`。

use std::path::{Path, PathBuf};

use super::lookup::{self, LocaleKey, Node, Outcome as LookupOutcome, Volume};
use super::{Archive, BlockEntry, CryptTable, FLAG_ENCRYPTED, FLAG_FIX_KEY};

// ---------------------------------------------------------------------------
// 地址锚（recording 常量：Storm.dll RVA，image_base 0x15000000；E-0098 逐址登记）
// ---------------------------------------------------------------------------

/// Storm!266 基准开档（E-0044 导出锚 RVA=0x22820，仅序号导出）。
pub const FN_OPEN_BASE_266: u32 = 0x2_2820;
/// Storm!293 重开/嵌套挂载（RVA=0x22ae0）。
pub const FN_REOPEN_293: u32 = 0x2_2ae0;
/// Storm!268 文件开档三出口（RVA=0x22d20）。
pub const FN_OPEN_FILE_268: u32 = 0x2_2d20;
/// 内部别名开档（导出表无指向，按内部函数登记；0x23070）。
pub const FN_ALIAS_ARCHIVE: u32 = 0x2_3070;
/// FILEREC 读函数体（0x20110..0x203ba）。
pub const FN_READ_FILE: u32 = 0x2_0110;
/// +0x258 开关计数器（sete+lea [eax*2-1]+add [ecx+0x258]，E-0048 的 0x22207 为指令中段）。
pub const FN_SWITCH_COUNTER: u32 = 0x2_21e0;
/// 模式全局 setter：`[0x1504c44c]=arg1`（ret 0x4 恒 1）。
pub const FN_MODE_SETTER: u32 = 0x2_2220;
/// FILEREC 池分配/初始化（尺寸 arg+0x158；0x20520 入文件列表）。
pub const FN_POOL_ALLOC: u32 = 0x2_0600;
/// 关闭（哨兵 0x150494d0；+0x144 dec 至 0 → 0x1e600 析构+0x2be40 释放）。
pub const FN_CLOSE: u32 = 0x2_1610;
/// 关闭广播（文件列表头 [0x150494c8] 遍历，[node+0x24]==目标档 → [node+0x1c]=flag）。
pub const FN_BROADCAST: u32 = 0x2_05c0;
/// 五参转发 0x23260（尾转发形状，ret 0x14；目标体未解=边界）。
pub const FN_FWD: u32 = 0x2_3240;
/// 档案链降序插入（0x20af0；266/293 调用、0x23070 内联同口径）。
pub const FN_CHAIN_INSERT: u32 = 0x2_0af0;
/// FILEREC 文件列表插入（0x20520）。
pub const FN_LIST_INSERT: u32 = 0x2_0520;

/// 临界区对象（EnterCS/LeaveCS IAT 0x15041120/0x15041124 的实参）。
pub const LOCK_CS: u32 = 0x1504_c2fc;
/// 档案链链头（首个=最高键节点；0x1f850 查找起点）。
pub const CHAIN_HEAD: u32 = 0x1504_94bc;
/// 档案链尾哨兵（0x20af0 插入位兜底）。
pub const CHAIN_SENTINEL: u32 = 0x1504_94b8;
/// FILEREC 文件列表头（0x205c0 广播遍历起点）。
pub const FILELIST_HEAD: u32 = 0x1504_94c8;
/// FILEREC 池/列表头（0x20600）。
pub const FILEPOOL_HEAD: u32 = 0x1504_94cc;
/// 文件列表尾哨兵（0x21610 NULL 兜底）。
pub const FILELIST_SENTINEL: u32 = 0x1504_94d0;
/// 模式全局（0x1f850 flags 缺省源之一；写点 0x22226）。
pub const GLOBAL_MODE: u32 = 0x1504_c44c;
/// crypt 表就绪哨兵（==0 → 0x1fae0(0x100001) 懒初始化；266@0x22889/268@0x22d91）。
pub const CRYPT_TABLE_READY: u32 = 0x1504_c458;
/// 268 成功回调函数指针槽（stdcall(名, cookie)；setter/消费方未决）。
pub const CB_FN_SLOT: u32 = 0x1504_c2f4;
/// 268 成功回调 cookie 槽。
pub const CB_ARG_SLOT: u32 = 0x1504_c2f8;
/// 流式使能全局（.bss 无初值；写方未决——268 挂载 +0x14c 的取值源）。
pub const STREAM_GLOBAL: u32 = 0x1505_771c;
/// RTTI 名串：`.?AUARCHIVEREC@SFile@Storm@@`。
pub const NAME_ARCHIVEREC: u32 = 0x1504_b5bc;
/// RTTI 名串：`.?AUFILEREC@@`。
pub const NAME_FILEREC: u32 = 0x1504_b5fc;
/// 本地盘绝对形串 `":\\"`（0x1f030 用）。
pub const STR_COLONSLASH: u32 = 0x1504_37b0;

// 对象/缓冲尺寸（E-0098 §0 调试分配实参形状）。
/// ARCHIVEREC 对象尺寸（0x2b830(8,0x25c,'…ARCHIVEREC…',-2)）。
pub const ARCHIVEREC_SIZE: usize = 0x25c;
/// FILEREC 池对象尺寸 = arg+0x158（0x20618）。
pub const FILEREC_TAIL_SIZE: usize = 0x158;
/// 266 头缓冲容量（0x2b830(0,0x1050,'SFile.cpp',0x20) → +0x138）。
pub const HEADER_BUF_CAP: u32 = 0x1050;
/// 293 嵌套档头缓冲容量（0x2b830(0x20,0x11aa,'SFile.cpp',0) → +0x138）。
pub const NESTED_BUF_CAP: u32 = 0x20;
/// 268 挂载 FILEREC 缓冲容量（→ +0x138）。
pub const MOUNT_BUF_CAP: u32 = 0x1000;
/// `#501` 路径拷贝上限（+0x8/+0x154 别档内联串、0x1f850 前缀拼同上限）。
pub const PATH_CAP: usize = 0x104;

/// OS 句柄无效值（+0x110 池初值/挂载写值；293 的 `cmp imm8 0xff` 符号扩展判据）。
pub const HANDLE_INVALID: u32 = 0xffff_ffff;

// SetLastError 值（E-0044/0098 登记；2/0x3ee 复用 lookup 常量）。
/// NULL 实参断言（266 入口/0x23070 源档 NULL）。
pub const LAST_ERROR_INVALID_PARAM: u32 = 0x57;
/// 266 flags bit0 且未命中（E-0044 入口段）。
pub const LAST_ERROR_OPEN_FAILED: u32 = 0xf;
/// 头解析/插入失败（266 返回 0 时的 SetLastError 值未登记——模型记 0 并显式注明）。
pub const LAST_ERROR_UNREGISTERED: u32 = 0;

/// Storm 开档/读面错误：仅携带 SetLastError 值（返回 0 形）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StormError {
    pub last_error: u32,
}

/// `#501` 内联串拷贝：截断到 `cap` 字节（NUL 终止语义在原文，模型存净串）。
fn copy_cap(src: &[u8], cap: usize) -> Vec<u8> {
    let n = src.len().min(cap);
    src[..n].to_vec()
}

/// 268 挂载的父 block 表项引用（+0x118 写方，E-0044 未决②闭合）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockSlot {
    /// 卷 block 表内的序号。
    pub index: u32,
    /// 盘上 16B 条目（offset/disk_size/real_size/flags）。
    pub entry: BlockEntry,
    /// `[block+0x18]`：内存块表扩展字段门（0x22fff `cmp [block+0x18],0`）——
    /// 超出盘上 16B 条目，写方未决；268 挂载 +0x14c 的门控源。
    pub ext18: u32,
}

/// ARCHIVEREC（0x25c 档案链节点；字段=写方逐点登记，非字节布局重建。
/// 持有卷读面 `Archive`（非 Debug/Clone），本结构亦不派生）。
pub struct ArchiveRec {
    /// +0x118 插入序键：266=arg2 / 293 嵌套=arg3@0x22c75 / 0x23070=arg3@0x23138。
    /// 0x20af0 按**有符号**降序插入；FILEREC 同偏移为父 block 表项（两族异义）。
    pub key: i32,
    /// +0x8 路径内联串：266=开档名（#501 cap 0x104）/ 293 嵌套=#501(name) /
    /// 0x23070=源路径（#501）。cap 见 [`PATH_CAP`]。
    pub path: Vec<u8>,
    /// +0x10c OS 句柄：266=CreateFileA 直开；293 嵌套=[卷+0x10c] 共享@0x22c3f；
    /// 0x23070=[源+0x10c] 共享@0x23127。模型以合成句柄号记录（真柄值=运行期）。
    pub os_handle: u32,
    /// +0x110 flags bit1 布尔（0x22a01）；293 嵌套=[卷+0x110] 继承@0x22c53。
    pub flag_bit1: bool,
    /// +0x114 flags bit2 布尔（0x22a1d/0x22c6c）；0x1f850 消费=禁本地盘回退
    /// （E-0093 `Volume::local_fallback_blocked` 的写方）。
    pub flag_bit2: bool,
    /// +0x130 archive_pos：266=0@0x22a36；293 嵌套=[block+0] 父档数据偏移@0x22caf。
    pub archive_pos: u32,
    /// +0x134 档大小：266=GetFileSize@0x22a4e；293 嵌套=[block+8]+[block+0]@0x22cc0。
    pub file_size: u32,
    /// +0x138 头缓冲容量：266=0x1050@0x22a30；293 嵌套=0x20@0x22ca1。
    pub header_buf_cap: u32,
    /// +0x144 引用计数（0x21660 dec 至 0 → 0x1e600 析构+0x2be40 释放）。
    /// 档侧写方未证（293 嵌套建档仅证 +0x148=1——E-0098 字段清单将 0x22c7b 归
    /// +0x144，与字节 `c7 83 48 01…` 实写 +0x148 不符，勘误候选记入详情档）。
    pub refcount: u32,
    /// +0x148 嵌套挂载引用：建档=1（0x22c7b/0x2315a）；268 挂载 inc 父卷@0x23024；
    /// 0x23070 inc 源档@0x23164。读侧 0x7de0 列表辅助（体未解）作用于文侧同偏移。
    pub mount_refs: u32,
    /// +0x14c 父 FILEREC（仅 293 嵌套写@0x22c85）；基准/别名档不写（堆初始化行为
    /// 未决，模型取 None）。
    pub parent_file: Option<usize>,
    /// +0x150 源档案指针：0x23070 唯一写方（`89 b7`@0x23145）——0x1f850 volume
    /// 间接的源。基准/嵌套档不写（堆初始化行为未决）。
    pub source_archive: Option<usize>,
    /// +0x154 自身名内联串：0x23070 `lea+`#501@0x2313e-0x23155（cap 0x7fffffff）——
    /// 0x1f850 前缀拼接的源。其余档型不写。
    pub self_name: Option<Vec<u8>>,
    /// +0x258 开关计数：建档清零三点（0x22a57/0x22c62/0x2314b）；0x221e0 ±1；
    /// 0x1f850 `jg` 跳过正计数节点=E-0093 `Node::skip` 的写方。
    pub switch_counter: i32,
    /// 卷读面（E-0006 已产品化的双表/扇区尺寸——+0x124/+0x128 消费字段的产品化
    /// 载体）。293 嵌套/别名的表解析属运行期行为，本刀不实现（None，读侧视图
    /// 相应跳过 MPQ 探查）。
    pub volume: Option<Archive>,
    /// 开档路径（模型：FILEREC 扇区读经路径重开取数；+0x8 的载体即此值）。
    pub open_path: PathBuf,
}

impl ArchiveRec {
    /// 池建档零值（266/293/别名建档的共同起点；+0/+4 链域清零=0x22c07/0x22c0d 形）。
    pub fn new_zeroed(path: Vec<u8>, key: i32, open_path: PathBuf) -> Self {
        Self {
            key,
            path,
            os_handle: HANDLE_INVALID,
            flag_bit1: false,
            flag_bit2: false,
            archive_pos: 0,
            file_size: 0,
            header_buf_cap: 0,
            refcount: 0,
            mount_refs: 0,
            parent_file: None,
            source_archive: None,
            self_name: None,
            switch_counter: 0,
            volume: None,
            open_path,
        }
    }

    /// 0x1f850/E-0093 读侧视图：volume 间接（+0x150 别名→源档卷，否则自身卷）。
    fn volume_of<'a>(&'a self, chain: &'a [ArchiveRec]) -> Option<&'a Archive> {
        match self.source_archive {
            Some(src) => chain.get(src).and_then(|s| s.volume.as_ref()),
            None => self.volume.as_ref(),
        }
    }
}

/// FILEREC（0x20600 池文件节点；字段=写方逐点登记）。
#[derive(Debug, Clone)]
pub struct FileRec {
    /// +0x24 属主档（0x205c0 广播键 `[node+0x24]==目标档`）。写点未证——装配层
    /// 显式给值（E-0098 未决：池 +0x158 头部逐槽语义仅证 +0x24/+0x1c）。
    pub owner: usize,
    /// +0x1c 广播标志（0x205e5 关闭广播写点）。
    pub broadcast_flag: u32,
    /// +0x8 路径（本地盘分支 #501；MPQ 挂载写序无 +0x8）。池清零序含 +0/+4（链域）。
    pub path: Option<Vec<u8>>,
    /// +0x10c 0x3a810 路径助手结果（仅本地盘分支写@0x22e35；池清零序含 +0x10c）。
    pub path_helper: Option<u32>,
    /// +0x110 OS 句柄：池初值=-1@0x20640；本地盘=CreateFileA 实柄；挂载=-1@0x22fd2
    /// （293 的 INVALID 判据）。
    pub os_handle: u32,
    /// +0x114 父卷：挂载@0x22f9f；池清零@0x2064a。0x20110 读函数经此取
    /// [卷+0x124]=扇区尺寸/[卷+0x128]=扇区表（消费对）。
    pub volume: Option<usize>,
    /// +0x118 父 block 表项（@0x22fdc；E-0044 未决②闭合）。0x20110 读函数经
    /// [block+8]=real_size 读钳制。
    pub block: Option<BlockSlot>,
    /// +0x11c 文件密钥（@0x22fb0；E-0007 公式同源：表 key−1/扇区 key+序号）。
    pub file_key: u32,
    /// +0x128 扇区数（@0x22fc1；`(real−1+sector)/sector`@0x22f46）。
    pub sector_count: u32,
    /// +0x12c 扇区偏移表（@0x22fe2；0xff00 门控 4*(n+1)@0x22f48；无压缩族=None；
    /// 池清零序含 +0x12c）。
    pub sector_table: Option<Vec<u32>>,
    /// +0x138 缓冲容量（挂载=0x1000@0x22fed；池清零序含 +0x138）。
    pub buf_cap: u32,
    /// +0x144 引用计数（挂载=1@0x22ff5；0x21660 dec 至 0 → 0x1e600 析构）。
    pub refcount: u32,
    /// +0x14c 流式使能门：本地盘=0@0x22e5b；挂载=`[block+0x18]!=0 →
    /// [0x1505771c]` 否则 0（0x22fff/0x23007/0x2300e）。0x20110 全部状态写由
    /// 本门 !=0 放行。
    pub stream_gate: bool,
    /// +0x150 流式状态 ∈{0,1,2}：挂载=1@0x2301a（E-0048 未决① imm 写=流式标签
    /// 非指针）；读函数 offset==0→2@0x20163、非顺序→1@0x201a5/0x202b2/0x20345。
    pub stream_state: u32,
    /// +0x154 顺序读累计字节（E-0048 未决②：`add [+0x154],reg` 三点
    /// 0x20221/0x202fc/0x203a6；清零=0x2015d「指针式写」实为赋 0）。
    pub stream_accum: u32,
}

impl FileRec {
    /// 0x20600 池初值（清零序 +0/+4/+0x10c/+0x110=-1/+0x114=0@0x2064a/+0x12c/+0x138；
    /// 0x20520 入文件列表@0x20679）。
    fn pooled() -> Self {
        Self {
            owner: 0,
            broadcast_flag: 0,
            path: None,
            path_helper: None,
            os_handle: HANDLE_INVALID,
            volume: None,
            block: None,
            file_key: 0,
            sector_count: 0,
            sector_table: None,
            buf_cap: 0,
            refcount: 0,
            stream_gate: false,
            stream_state: 0,
            stream_accum: 0,
        }
    }
}

/// 268 出口（E-0098 口径：0 失败 / **2=本地盘系** / **1=MPQ 系**；E-0044 摘要
/// 另有「2=就绪/1=新建」压连口径——两读法并存，地址级归属按 E-0098；不结论处
/// 不把 ret 值当独立契约断言，测试只断言分支形态）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpenedFile {
    /// ret 2：本地盘 CreateFileA 命中。流式（flags bit2）→ 句柄直出
    /// （*out=OS 句柄）；否则本地盘 FILEREC（+0x8 路径/+0x10c 助手/+0x110=柄/
    /// +0x144=1/+0x14c=0）。
    LocalDisk {
        stream_handle: Option<u32>,
        filerec: Option<usize>,
    },
    /// ret 1：MPQ 命中。流式 → CreateFileA(卷路径)+SetFilePointer([block+0])
    /// @0x22eb9 句柄直出；否则 FILEREC 挂载（写序见 [`ArchiveChain::open_file`]）。
    ArchiveHit {
        stream_handle: Option<u32>,
        filerec: Option<usize>,
    },
}

/// Storm 档案链：链/文件列表/模式全局/回调对的模型载体。
///
/// 链序模型：`order` 按键**有符号降序**存放 slab 序号（0x20af0 语义：自
/// `[0x150494bc]` 链头走 `[node+0x4]`，`current.key > new.key` 才前进（`jle` 停），
/// 等键新节点排在旧节点之前——E-0044 覆盖方向⑤）。文件列表模型：`files` 即
/// `[0x150494c8]` 遍历序（0x20600 池分配 + 0x20520 入表）。
pub struct ArchiveChain {
    /// crypt 表（266@0x22889/268@0x22d91 的 `[0x1504c458]==0 → 0x1fae0(0x100001)`
    /// 懒初始化；模型=构造即备）。
    pub crypt: CryptTable,
    /// ARCHIVEREC slab（链节点的载体；`order` 存放其序号）。
    pub archives: Vec<ArchiveRec>,
    /// 档案链降序序（[0x150494bc]+哨兵 0x150494b8 的模型）。
    pub order: Vec<usize>,
    /// FILEREC 列表（池 + [0x150494c8] 文件列表的模型；0x205c0 遍历序）。
    pub files: Vec<FileRec>,
    /// [0x1504c44c] 模式全局（写点 0x22226；293 mode 派生源之一）。
    pub mode_global: u32,
    /// [0x1505771c] 流式使能（.bss 运行期值，写方未决——装配层显式给值）。
    pub stream_global: bool,
    /// [0x1504c2f4] 回调函数指针 + [0x1504c2f8] cookie（setter/全部消费方未决；
    /// 268 出口合流 0x23032 在 LeaveCS 后 `ebx!=0`（成功）才调，stdcall(名,cookie)）。
    pub callback: Option<Box<dyn Fn(&[u8], u32)>>,
    pub callback_cookie: u32,
    /// 合成句柄号分配器（运行期 OS 句柄值的模型替身；写序/字段语义不受影响）。
    next_handle: u32,
    /// 0x7de0 列表辅助调用记录（体未解=显式边界；仅记调用事实供断言）。
    pub list_helper_calls: Vec<(u32, u32)>,
}

impl ArchiveChain {
    pub fn new() -> Self {
        Self {
            crypt: CryptTable::new(),
            archives: Vec::new(),
            order: Vec::new(),
            files: Vec::new(),
            mode_global: 0,
            stream_global: false,
            callback: None,
            callback_cookie: 0,
            next_handle: 0x1000,
            list_helper_calls: Vec::new(),
        }
    }

    fn synth_handle(&mut self) -> u32 {
        self.next_handle += 4;
        self.next_handle
    }

    /// 链是否为空（293 mode 派生的「链空」判据 = 原文 `[0x150494bc]==0`）。
    pub fn chain_empty(&self) -> bool {
        self.order.is_empty()
    }

    // -- 0x20af0：档案链降序插入 ------------------------------------------

    /// 0x20af0 转录：摘除段（0x20da5..0x20dcd，已链节点先摘；fresh 建档链域清零
    /// →跳过）+ 查位段（0x20d7a..0x20da5，有符号 `jle` 停）+ 拼接段。恒返 1。
    pub fn chain_insert(&mut self, id: usize) -> bool {
        assert!(id < self.archives.len(), "0x20af0: 非法节点号");
        let key = self.archives[id].key;
        self.order.retain(|&x| x != id);
        let pos = self
            .order
            .iter()
            .position(|&x| self.archives[x].key <= key)
            .unwrap_or(self.order.len());
        self.order.insert(pos, id);
        true
    }

    // -- 0x221e0 / 0x22220 -------------------------------------------------

    /// 0x221e0 转录：EnterCS/LeaveCS（0x1504c2fc 锁）包裹 `sete`+`lea eax,[eax*2-1]`
    /// @0x221fe + `add [ecx+0x258],eax` @0x22205——arg2==0 → +1 否则 −1。恒返 1。
    pub fn switch_counter(&mut self, id: usize, arg2: i32) -> bool {
        let rec = self.archives.get_mut(id).expect("0x221e0: 非法节点号");
        rec.switch_counter += if arg2 == 0 { 1 } else { -1 };
        true
    }

    /// 0x22220 转录：`[0x1504c44c]=arg1`（ret 0x4 恒 1）。
    pub fn set_mode_global(&mut self, value: u32) -> bool {
        self.mode_global = value;
        true
    }

    // -- 293 mode 派生（0x22af3..0x22b2c） ---------------------------------

    /// bit0（全局&1）→|1 @0x22b03-0x22b07；bit1（全局&2）→|2 @0x22b14-0x22b19；
    /// 链空 ∧ 全局==0 → |1 @0x22b1c-0x22b2c。
    pub fn derive_reopen_mode(&self) -> u32 {
        let g = self.mode_global;
        let mut mode = if g & 1 != 0 { 1 } else { 0 };
        if g & 2 != 0 {
            mode |= 2;
        }
        if self.chain_empty() && g == 0 {
            mode |= 1;
        }
        mode
    }

    // -- 266：基准开档 -----------------------------------------------------

    /// Storm!266（0x22820；`#266(name, idx, flags, &slot)`，E-0044 参形）。
    ///
    /// 入口门（E-0044 入口段）：name==NULL/空 或 out==NULL → SetLastError(0x57)
    /// 返 0；flags bit0 且开卷未命中 → SetLastError(0xf)。开卷+表解析体
    /// （0x1f0c0 名折叠/查找——未决边界）由 E-0006 已验证的 [`Archive::open`]
    /// 承载；flags bit1/bit2 布尔、0x1050 头缓冲、+0x130=0、GetFileSize→+0x134、
    /// +0x258=0 的写序照 E-0098 §2 逐点落位，末段 0x20af0 入链，返回=插入结果。
    ///
    /// `handle`：CreateFileA 产物的模型替身（真柄值=运行期；字段语义不受影响）。
    pub fn open_archive(&mut self, path: &[u8], key: i32, flags: u32) -> Result<usize, StormError> {
        if path.is_empty() || path[0] == 0 {
            return Err(StormError {
                last_error: LAST_ERROR_INVALID_PARAM,
            });
        }
        let open_path =
            PathBuf::from(std::str::from_utf8(&copy_cap(path, PATH_CAP)).map_err(|_| {
                StormError {
                    last_error: LAST_ERROR_UNREGISTERED,
                }
            })?);
        // 模型替身：0x1f0c0 开卷（E-0006 已验证）。
        let volume = match Archive::open(&open_path) {
            Ok(a) => a,
            Err(_) => {
                if flags & 1 != 0 {
                    return Err(StormError {
                        last_error: LAST_ERROR_OPEN_FAILED,
                    });
                }
                return Err(StormError {
                    last_error: LAST_ERROR_UNREGISTERED,
                });
            }
        };
        // GetFileSize（0x22a40 call [0x1504115c]）→ +0x134（0x22a4e）。
        let file_size = std::fs::metadata(&open_path)
            .map(|m| m.len() as u32)
            .unwrap_or(0);

        let mut rec = ArchiveRec::new_zeroed(copy_cap(path, PATH_CAP), key, open_path);
        rec.os_handle = self.synth_handle(); // CreateFileA 模型替身
        rec.flag_bit1 = (flags >> 1) & 1 != 0; // 0x22a01
        rec.flag_bit2 = (flags >> 2) & 1 != 0; // 0x22a1d
        rec.header_buf_cap = HEADER_BUF_CAP; // 0x22a30（0x1050）
        rec.archive_pos = 0; // 0x22a36
        rec.file_size = file_size; // 0x22a4e
        rec.switch_counter = 0; // 0x22a57
        rec.volume = Some(volume);
        let id = self.archives.len();
        self.archives.push(rec);
        if !self.chain_insert(id) {
            return Err(StormError {
                last_error: LAST_ERROR_UNREGISTERED,
            });
        }
        Ok(id)
    }

    // -- 0x1f850 读侧视图 --------------------------------------------------

    /// E-0093 `Node` 视图装配：+0x150 volume 间接（别名→源档）、+0x154 前缀串、
    /// +0x114 禁本地盘回退、+0x258>0 跳过——四个「写方未决」字段在此闭合。
    pub fn node_views(&self) -> Vec<Node<'_>> {
        self.order
            .iter()
            .map(|&id| {
                let rec = &self.archives[id];
                Node {
                    volume: rec.volume_of(&self.archives).map(|a| Volume {
                        archive: a,
                        local_fallback_blocked: rec.flag_bit2,
                    }),
                    prefix: rec.self_name.as_deref(),
                    skip: rec.switch_counter > 0,
                }
            })
            .collect()
    }

    // -- 268：文件开档三出口 ------------------------------------------------

    /// Storm!268（0x22d20）转录。0x1f850 查找（0x22db6，locale/平台中性）后：
    ///
    /// - Miss → SetLastError(链尽 2) 返 0；
    /// - 本地盘命中（E-0098 ret 2）：流式（flags bit2）→ 句柄直出；否则本地盘
    ///   FILEREC——0x20600 池清零序建档、+0x8 路径（#501）、+0x10c=0x3a810 助手
    ///   @0x22e35、+0x110=柄、+0x144=1@0x22e51、+0x14c=0@0x22e5b；
    /// - MPQ 命中（E-0098 ret 1）：流式 → CreateFileA(卷路径)+SetFilePointer(
    ///   [block+0])@0x22eb9 句柄直出；否则 **FILEREC 挂载**——basename=
    ///   strrchr(':')→strrchr('\\\\')（0x22ed6/0x22ee6）、文件密钥
    ///   `(block.offset−[卷+0x130]+HashString(basename,3))^block.real`
    ///   （0x20000 门控@0x22f12，E-0007 同源）、扇区数 `(real−1+sector)/sector`
    ///   @0x22f46、扇区表 0xff00 门控 4*(n+1)@0x22f48，写序 +0x114=父卷@0x22f9f /
    ///   +0x11c=密钥@0x22fb0 / +0x128=扇区数@0x22fc1 / +0x110=-1@0x22fd2 /
    ///   +0x118=父 block 表项@0x22fdc / +0x12c=扇区表@0x22fe2 / +0x138=0x1000 缓冲
    ///   @0x22fed / +0x144=1@0x22ff5 / +0x14c=`[block+0x18]!=0 → [0x1505771c]`
    ///   否则 0（0x22fff/0x23007/0x2300e）/ +0x150=1@0x2301a / inc [卷+0x148]
    ///   @0x23024。
    ///
    /// 出口合流 0x23032：LeaveCS 后 `ebx!=0`（成功）才调回调
    /// `call [0x1504c2f4](名,[0x1504c2f8])`（0x23041-0x23052，stdcall）。
    pub fn open_file(
        &mut self,
        name: &[u8],
        flags: u32,
        gamedir: &Path,
    ) -> Result<OpenedFile, StormError> {
        self.open_file_with_block_ext(name, flags, gamedir, 0)
    }

    /// [`open_file`] 的装配变体：显式给 `[block+0x18]` 扩展字段值（写方未决，
    /// E-0098 未决项——装配层显式给值惯例，同 [`lookup`] 的 Node 视图）。
    pub fn open_file_with_block_ext(
        &mut self,
        name: &[u8],
        flags: u32,
        gamedir: &Path,
        block_ext18: u32,
    ) -> Result<OpenedFile, StormError> {
        let outcome = {
            let views = self.node_views();
            lookup::lookup(
                &views,
                None,
                name,
                flags,
                LocaleKey::NEUTRAL,
                &gamedir.to_string_lossy(),
                &self.crypt,
            )
        };
        match outcome {
            LookupOutcome::Archive {
                node, block_index, ..
            } => {
                // node 是链视图序号（0x1f850 走查步数），须经 order 映射回 slab 号。
                let slab = self.order[node];
                // volume 间接（0x1f850：+0x150 非零→源档卷）：别名命中取源档。
                let volume_id = self.archives[slab].source_archive.unwrap_or(slab);
                let (block, archive_pos) = {
                    let vol = &self.archives[volume_id];
                    let block = vol
                        .volume
                        .as_ref()
                        .and_then(|a| a.block_table.get(block_index as usize).copied())
                        .ok_or(StormError {
                            last_error: lookup::LAST_ERROR_FILE_NOT_FOUND,
                        })?;
                    (block, vol.archive_pos)
                };
                if flags & lookup::QUERY_FLAG_STREAM != 0 {
                    // CreateFileA(卷路径) + SetFilePointer([block+0])@0x22eb9。
                    let handle = self.synth_handle();
                    self.notify_callback(name);
                    return Ok(OpenedFile::ArchiveHit {
                        stream_handle: Some(handle),
                        filerec: None,
                    });
                }
                self.mount_filerec(
                    volume_id,
                    block_index,
                    block,
                    archive_pos,
                    name,
                    block_ext18,
                )?;
                self.notify_callback(name);
                Ok(OpenedFile::ArchiveHit {
                    stream_handle: None,
                    filerec: Some(self.files.len() - 1),
                })
            }
            other => self.finish_non_archive(other, flags, gamedir),
        }
    }

    /// 268 出口合流（0x23032）：LeaveCS 后 `ebx!=0`（成功路径）才调
    /// `call [0x1504c2f4](名,[0x1504c2f8])`（0x23041-0x23052，stdcall 双参）。
    fn notify_callback(&mut self, name: &[u8]) {
        if let Some(cb) = &self.callback {
            let cookie = self.callback_cookie;
            cb(name, cookie);
        }
    }

    /// Local/Miss 出口的公共收尾（与 open_file 同形；拆出防重复）。
    fn finish_non_archive(
        &mut self,
        outcome: LookupOutcome,
        flags: u32,
        _gamedir: &Path,
    ) -> Result<OpenedFile, StormError> {
        match outcome {
            LookupOutcome::Miss { last_error } => Err(StormError { last_error }),
            LookupOutcome::Local { path } => {
                // CreateFileA（0x22de3 call [0x15041158]）模型替身。
                let file = std::fs::File::open(&path).map_err(|_| StormError {
                    last_error: lookup::LAST_ERROR_FILE_NOT_FOUND,
                })?;
                drop(file);
                let handle = self.synth_handle();
                if flags & lookup::QUERY_FLAG_STREAM != 0 {
                    self.notify_callback(path.as_bytes());
                    return Ok(OpenedFile::LocalDisk {
                        stream_handle: Some(handle),
                        filerec: None,
                    });
                }
                let mut rec = FileRec::pooled();
                rec.path = Some(copy_cap(path.as_bytes(), PATH_CAP)); // +0x8（规范化路径）
                rec.path_helper = Some(self.synth_handle()); // 0x3a810 助手@0x22e35 模型替身
                rec.os_handle = handle; // +0x110
                rec.refcount = 1; // +0x144 @0x22e51
                rec.stream_gate = false; // +0x14c=0 @0x22e5b
                let id = self.files.len();
                self.files.push(rec); // 0x20600 池 + 0x20520 入表
                self.notify_callback(path.as_bytes());
                Ok(OpenedFile::LocalDisk {
                    stream_handle: None,
                    filerec: Some(id),
                })
            }
            LookupOutcome::Archive { .. } => unreachable!("finish_non_archive 收 Archive 出口"),
        }
    }

    /// 268 挂载段（0x22ed0..0x23030）逐点写序。`name` 用于 basename 密钥派生；
    /// `block_ext18` 为 `[block+0x18]` 内存扩展字段的装配值（写方未决）。
    fn mount_filerec(
        &mut self,
        volume_id: usize,
        block_index: u32,
        block: BlockEntry,
        archive_pos: u32,
        name: &[u8],
        block_ext18: u32,
    ) -> Result<usize, StormError> {
        // basename：strrchr(':')→strrchr('\\')（0x22ed6/0x22ee6）。
        let base = super::base_name(name);
        // 文件密钥（E-0007 同源）：0x20000 门控@0x22f12。
        let mut key = self.crypt.hash_string(base, 3);
        if block.flags & FLAG_FIX_KEY != 0 {
            key = block.offset.wrapping_sub(archive_pos).wrapping_add(key) ^ block.real_size;
        }
        // 扇区数 (real−1+sector)/sector @0x22f46（原文形；real=0 时 =0，与
        // (real+sector−1)/sector 等价）。
        let sector = self.archives[volume_id]
            .volume
            .as_ref()
            .map(|a| a.sector_size())
            .unwrap_or(0x200);
        let sector_count = block.real_size.wrapping_sub(1).wrapping_add(sector) / sector;
        // 扇区偏移表：0xff00 门控 4*(n+1) @0x22f48（0x04000000 扇区 CRC 档的表尾
        // 全档 CRC dword 不在本门读数内——偏移项仍是前 n+1 个，E-0043）。
        let sector_table = if block.compression() != 0 && block.real_size != 0 {
            Some(self.read_volume_table(volume_id, block, key, sector_count as usize)?)
        } else {
            None
        };

        let mut rec = FileRec::pooled(); // 0x20600 池清零序
        rec.volume = Some(volume_id); // +0x114 @0x22f9f
        rec.file_key = key; // +0x11c @0x22fb0
        rec.sector_count = sector_count; // +0x128 @0x22fc1
        rec.os_handle = HANDLE_INVALID; // +0x110=-1 @0x22fd2
        rec.block = Some(BlockSlot {
            index: block_index,
            entry: block,
            ext18: block_ext18, // [block+0x18] 内存扩展字段：写方未决，装配层显式给值
        }); // +0x118 @0x22fdc
        rec.sector_table = sector_table; // +0x12c @0x22fe2
        rec.buf_cap = MOUNT_BUF_CAP; // +0x138=0x1000 @0x22fed
        rec.refcount = 1; // +0x144 @0x22ff5
        rec.stream_gate = false; // 先按 0；下方 0x22fff 门控修正
        rec.stream_state = 1; // +0x150=1 @0x2301a
        let id = self.files.len();
        self.files.push(rec);
        // +0x14c 门控：[block+0x18]!=0 → [0x1505771c]，否则 0（0x22fff/0x23007/0x2300e）。
        // ext18 装配层给值（写方未决）。
        let gate_on = self.files[id].block.as_ref().is_some_and(|s| s.ext18 != 0);
        self.files[id].stream_gate = gate_on && self.stream_global;
        // inc [父卷+0x148]（挂载引用）@0x23024。
        self.archives[volume_id].mount_refs += 1;
        Ok(id)
    }

    /// 挂载扇区表读取（模型：路径重开卷文件取数——OS 句柄读的替身；表区
    /// FLAG_ENCRYPTED 时 key−1 整块解密，E-0007）。
    fn read_volume_table(
        &self,
        volume_id: usize,
        block: BlockEntry,
        key: u32,
        n: usize,
    ) -> Result<Vec<u32>, StormError> {
        use std::io::{Read, Seek, SeekFrom};
        let path = self.archives[volume_id].open_path.clone();
        let mut f = std::fs::File::open(&path).map_err(|_| StormError {
            last_error: lookup::LAST_ERROR_FILE_NOT_FOUND,
        })?;
        let tbl_len = 4 * (n + 1);
        let mut raw = vec![0u8; tbl_len];
        f.seek(SeekFrom::Start(
            self.archives[volume_id].archive_pos as u64 + block.offset as u64,
        ))
        .map_err(|_| StormError {
            last_error: LAST_ERROR_UNREGISTERED,
        })?;
        f.read_exact(&mut raw).map_err(|_| StormError {
            last_error: LAST_ERROR_UNREGISTERED,
        })?;
        if block.flags & FLAG_ENCRYPTED != 0 {
            self.crypt.decrypt(&mut raw, key.wrapping_sub(1));
        }
        Ok(raw
            .chunks_exact(4)
            .map(|c| u32::from_le_bytes(c.try_into().unwrap()))
            .collect())
    }

    // -- 293：重开与嵌套挂载 ------------------------------------------------

    /// Storm!293（0x22ae0）转录。mode 派生三则 → 268 → 节点 `[+0x110]==INVALID`
    /// （`cmp imm8 0xff` 符号扩展，0x22b68）分流：
    ///
    /// - **INVALID（MPQ 挂载 FILEREC）**：`[block+0xc]&0x1ff00` 非零 → 0x21610 关
    ///   + SetLastError(0x3ee)@0x22cf9 返 0；否则嵌套档 ARCHIVEREC 0x25c 建档：
    ///   +0/+4 链域清零（0x22c07/0x22c0d）、+0x8=#501(name)、+0x10c=[卷+0x10c]@
    ///   0x22c3f、+0x110=[卷+0x110]@0x22c53、+0x258=0@0x22c62、+0x114=(flags>>2)&1
    ///   @0x22c6c、+0x118=arg2 键@0x22c75、+0x148=1@0x22c7b、+0x14c=父 FILEREC@
    ///   0x22c85、+0x138=0x20 缓冲@0x22ca1、+0x130=[block+0]@0x22caf、+0x134=
    ///   [block+8]+[block+0]@0x22cc0、0x20af0 入链、恒返 1；
    /// - **非 INVALID（本地盘 FILEREC：+0x110=实柄）**：0x21610 关旧节点@0x22b72 →
    ///   mode 重派生 → 0x1f030 本地盘存在性@0x22bb6（模型=路径存在检查；体未解=
    ///   边界）→ 266 重开（name,arg2,arg3,out）@0x22bc3，返回=266 结果。
    ///
    /// 293 的 mode 无 bit2（∈{1,2,3}），故 268 子调永不走流式句柄形态，
    /// `out` 恒为节点。
    pub fn reopen_archive(
        &mut self,
        name: &[u8],
        key: i32,
        flags: u32,
        gamedir: &Path,
    ) -> Result<usize, StormError> {
        let mode = self.derive_reopen_mode();
        let opened = self.open_file(name, mode, gamedir)?;
        let filerec = match opened {
            OpenedFile::ArchiveHit {
                stream_handle: None,
                filerec,
            }
            | OpenedFile::LocalDisk {
                stream_handle: None,
                filerec,
            } => filerec.expect("293：mode 无 bit2 时 out 恒为节点"),
            _ => unreachable!("293：mode 派生不含 bit2，268 不产流式句柄"),
        };
        let is_mount = self.files[filerec].os_handle == HANDLE_INVALID;
        if !is_mount {
            // 本地盘 FILEREC：关旧（0x21610@0x22b72）→ 0x1f030 → 266 重开。
            let path = self.files[filerec].path.clone().ok_or(StormError {
                last_error: LAST_ERROR_UNREGISTERED,
            })?;
            self.close_file(filerec);
            // 0x1f030 本地盘存在性（体未解——模型按存在性检查记录边界）。
            if !std::path::Path::new(std::str::from_utf8(&path).map_err(|_| StormError {
                last_error: LAST_ERROR_UNREGISTERED,
            })?)
            .exists()
            {
                return Err(StormError {
                    last_error: lookup::LAST_ERROR_FILE_NOT_FOUND,
                });
            }
            let id = self.open_archive(&path, key, flags)?;
            return Ok(id);
        }
        // 嵌套档路径：[block+0xc]&0x1ff00 非零 → 关 + SetLastError(0x3ee)@0x22cf9；
        // 否则嵌套 ARCHIVEREC 建档（0x22bdb..0x22ceb）。
        let slot = self.files[filerec]
            .block
            .clone()
            .expect("挂载 FILEREC 必有 block");
        if slot.entry.flags & 0x1_ff00 != 0 {
            self.close_file(filerec);
            return Err(StormError {
                last_error: lookup::LAST_ERROR_BLOCK_REJECTED,
            });
        }
        Ok(self.nested_archive_from_mount(filerec, name, key, flags))
    }

    /// 293 嵌套档建档段（0x22bdb..0x22ceb）独立面：入参=挂载 FILEREC（+0x110==-1、
    /// block 已过 0x1ff00 门）+ 293 实参。逐点写序：+0/+4 链域清零（0x22c07/0x22c0d）、
    /// +0x8=#501(name)（0x22c18-0x22c22）、+0x10c=[卷+0x10c]@0x22c3f、
    /// +0x110=[卷+0x110]@0x22c53、+0x258=0@0x22c62、+0x114=(flags>>2)&1@0x22c6c、
    /// +0x118=arg2 键@0x22c75、+0x148=1@0x22c7b、+0x14c=父 FILEREC@0x22c85、
    /// +0x138=0x20 缓冲@0x22ca1、+0x130=[block+0]@0x22caf、+0x134=[block+8]+[block+0]
    /// @0x22cc0、0x20af0 入链@0x22cc6、恒返 1@0x22cd8。表解析属运行期行为
    /// （嵌套档双表从父档存储读）——本刀不实现（volume=None）。
    pub fn nested_archive_from_mount(
        &mut self,
        filerec: usize,
        name: &[u8],
        key: i32,
        flags: u32,
    ) -> usize {
        let parent_volume = self.files[filerec].volume.expect("挂载 FILEREC 必有父卷");
        let slot = self.files[filerec]
            .block
            .clone()
            .expect("挂载 FILEREC 必有 block");
        let mut rec = ArchiveRec::new_zeroed(
            copy_cap(name, PATH_CAP),
            key,
            PathBuf::new(), // 嵌套档无独立 OS 路径（共享父卷句柄）
        );
        rec.os_handle = self.archives[parent_volume].os_handle; // +0x10c 共享父卷句柄
        rec.flag_bit1 = self.archives[parent_volume].flag_bit1; // +0x110 继承
        rec.flag_bit2 = (flags >> 2) & 1 != 0; // +0x114 @0x22c6c
        rec.mount_refs = 1; // +0x148 @0x22c7b
        rec.parent_file = Some(filerec); // +0x14c @0x22c85
        rec.header_buf_cap = NESTED_BUF_CAP; // +0x138=0x20 @0x22ca1
        rec.archive_pos = slot.entry.offset; // +0x130 @0x22caf
        rec.file_size = slot.entry.real_size.wrapping_add(slot.entry.offset); // +0x134 @0x22cc0
        let id = self.archives.len();
        self.archives.push(rec);
        self.chain_insert(id); // 0x20af0 @0x22cc6
        id // 恒返 1 @0x22cd8
    }

    // -- 0x23070：别名开档 ---------------------------------------------------

    /// 0x23070（内部函数，导出表无指向）转录：a1（源档）NULL 即断言 0x57；
    /// ARCHIVEREC 0x25c 建档（flags 8）+0/+4 清零、+0x8=#501(源路径)@0x23112 侧、
    /// +0x10c=[源+0x10c]@0x23127、+0x118=arg3 键@0x23138、+0x150=源档指针
    /// （`89 b7`@0x23145）、+0x154=arg2 名内联串（#501 cap 0x7fffffff@0x2313e-
    /// 0x23155）、+0x258=0@0x2314b、+0x148=1@0x2315a + inc [源+0x148]@0x23164、
    /// 自链头降序插入（同 0x20af0 口径@0x2316a）、恒返 1。
    pub fn alias_archive(
        &mut self,
        source: usize,
        name: &[u8],
        key: i32,
    ) -> Result<usize, StormError> {
        let src = self.archives.get(source).ok_or(StormError {
            last_error: LAST_ERROR_INVALID_PARAM,
        })?;
        let mut rec = ArchiveRec::new_zeroed(
            copy_cap(&src.path, PATH_CAP), // +0x8=#501(源路径)
            key,
            src.open_path.clone(),
        );
        rec.os_handle = src.os_handle; // +0x10c=[源+0x10c] 共享源句柄
        rec.source_archive = Some(source); // +0x150（0x23145）
        rec.self_name = Some(copy_cap(name, usize::MAX)); // +0x154 cap 0x7fffffff
        rec.mount_refs = 1; // +0x148=1 @0x2315a
                            // +0x258=0（0x2314b）在 new() 内。
        let id = self.archives.len();
        self.archives.push(rec);
        self.archives[source].mount_refs += 1; // inc [源+0x148] @0x23164
        self.chain_insert(id); // 自链头降序（0x2316a）
        Ok(id) // 恒返 1 @0x231ec
    }

    // -- 0x21610 / 0x205c0：文件关闭与广播 -----------------------------------

    /// 0x21610 文件侧转录：哨兵/NULL 兜底（0x150494d0@0x21623——模型=越界号
    /// 静默跳过）、+0x144 dec@0x21660、dec 至 0 → 0x1e600 析构+0x2be40 释放
    /// （析构体内部未解=边界；模型以 refcount 归 0 表达析构态，列表条目保留）。
    pub fn close_file(&mut self, id: usize) -> bool {
        let Some(rec) = self.files.get_mut(id) else {
            return false; // 哨兵/非法号：静默（0x21623 NULL 兜底形）
        };
        if rec.refcount > 0 {
            rec.refcount -= 1;
        }
        true
    }

    /// 0x205c0 转录：遍历 [0x150494c8] 文件列表，`[node+0x24]==目标档` →
    /// `[node+0x1c]=flag`（0x205d5/0x205e0/0x205e5）。
    pub fn broadcast_close(&mut self, archive_id: usize, flag: u32) {
        for f in &mut self.files {
            if f.owner == archive_id {
                f.broadcast_flag = flag;
            }
        }
    }

    // -- 0x20110：FILEREC 读函数 ---------------------------------------------

    /// 0x20110..0x203ba 转录（扇区粒度随机读）：
    ///
    /// - 流式标签段（全部由 +0x14c!=0 门控@0x2013e）：offset==0 → `0x7de0(&+0x148,1)`
    ///   （体未解=边界，记调用事实）+ 清累计@0x2015d + 状态 2@0x20163；
    ///   `[+0x154]!=offset` → 状态 1（0x201a5/0x202b2/0x20345 三路同形）；
    ///   状态 2 读完成 → `add [+0x154], 本次读长`（0x20221/0x202fc/0x203a6）。
    /// - 读钳制：`[block+8]`=real_size 上界（+0x118→[+8] 读钳制）。
    /// - 数据面：+0x114=卷 → [卷+0x124]=扇区尺寸/[卷+0x128]=扇区表（0x2016d-
    ///   0x20185）；0x20080 扇区对齐两处；0x1fbe0 读主链（E-0006）@0x202cc；
    ///   0x3f200 拷贝两处。扇区解密/解压按 E-0007（表 key−1/扇区 key+序号）与
    ///   mod.rs 既有标记分发（模型以路径重开卷取数——OS 句柄读替身）。
    ///
    /// 返回实际读字节数（0 = offset 越界/EOF）。
    pub fn read_file_rec(
        &mut self,
        id: usize,
        offset: u64,
        buf: &mut [u8],
    ) -> Result<usize, StormError> {
        let (volume_id, slot, key) = {
            let f = self.files.get(id).ok_or(StormError {
                last_error: lookup::LAST_ERROR_FILE_NOT_FOUND,
            })?;
            let vol = f.volume.ok_or(StormError {
                last_error: LAST_ERROR_UNREGISTERED,
            })?;
            let slot = f.block.clone().ok_or(StormError {
                last_error: LAST_ERROR_UNREGISTERED,
            })?;
            (vol, slot, f.file_key)
        };
        // 流式标签段（+0x14c 门控）。
        if self.files[id].stream_gate {
            let f = &mut self.files[id];
            if offset == 0 {
                // 0x7de0(&+0x148,1)——体未解，仅记调用事实（mode 1）。
                self.list_helper_calls.push((0x148, 1));
                f.stream_accum = 0; // 0x2015d
                f.stream_state = 2; // 0x20163
            } else if f.stream_accum != offset as u32 {
                f.stream_state = 1; // 0x201a5/0x202b2/0x20345 非顺序
            }
        }
        // 读钳制：[block+8]=real_size。
        let real = slot.entry.real_size as u64;
        if offset >= real {
            return Ok(0);
        }
        // 单块单元（0x01000000）：268 挂载虽按 0xff00 门读了「表」，但其 FILEREC
        // 读路径（0x20110 三路形态对应面）未被 E-0098 契约覆盖——显式报错不猜实现
        // （语料 58 例，E-0043；读面缺口登记 e0110.md 未决）。
        if slot.entry.flags & super::FLAG_SINGLE_UNIT != 0 {
            return Err(StormError {
                last_error: LAST_ERROR_UNREGISTERED,
            });
        }
        let want = (buf.len() as u64).min(real - offset) as usize;

        use std::io::{Read, Seek, SeekFrom};
        let sector = self.archives[volume_id]
            .volume
            .as_ref()
            .map(|a| a.sector_size())
            .unwrap_or(0x200) as u64;
        let archive_pos = self.archives[volume_id].archive_pos as u64;
        let path = self.archives[volume_id].open_path.clone();
        let mut f = std::fs::File::open(&path).map_err(|_| StormError {
            last_error: lookup::LAST_ERROR_FILE_NOT_FOUND,
        })?;

        let mut out = 0usize;
        if let Some(table) = &self.files[id].sector_table {
            // 0x200 族：扇区偏移表粒度读（n=+0x128；表=+0x12c）。
            let n = self.files[id].sector_count as u64;
            let first = offset / sector;
            let last = (offset + want as u64 - 1) / sector;
            for k in first..=last.min(n.saturating_sub(1)) {
                let k = k as usize;
                let start = table[k] as u64;
                let end = table[k + 1] as u64;
                if end <= start {
                    return Err(StormError {
                        last_error: LAST_ERROR_UNREGISTERED,
                    });
                }
                let mut data = vec![0u8; (end - start) as usize];
                f.seek(SeekFrom::Start(
                    archive_pos + slot.entry.offset as u64 + start,
                ))
                .map_err(|_| StormError {
                    last_error: LAST_ERROR_UNREGISTERED,
                })?;
                f.read_exact(&mut data).map_err(|_| StormError {
                    last_error: LAST_ERROR_UNREGISTERED,
                })?;
                if slot.entry.flags & FLAG_ENCRYPTED != 0 {
                    self.crypt.decrypt(&mut data, key.wrapping_add(k as u32));
                }
                // 末扇区实长（mod.rs 同式）。
                let mut real_len = sector as usize;
                if k as u64 == n - 1 {
                    let tail = real as usize & (sector as usize - 1);
                    if tail != 0 {
                        real_len = tail;
                    }
                }
                let plain = if data.len() == real_len {
                    data
                } else {
                    // 标记字节分发（FUN_15015bf0；mod.rs 既有产品面，E-0043）。
                    let marker = *data.first().ok_or(StormError {
                        last_error: LAST_ERROR_UNREGISTERED,
                    })?;
                    super::decompress_marked(marker, &data[1..], real_len, slot.entry.flags)
                        .map_err(|_| StormError {
                            last_error: LAST_ERROR_UNREGISTERED,
                        })?
                };
                // 0x3f200 拷贝：扇区内切片对齐调用方窗口。
                let sec_base = k as u64 * sector;
                let from = (offset.saturating_sub(sec_base)) as usize;
                let to = ((offset + want as u64).saturating_sub(sec_base)) as usize;
                let from = from.min(plain.len());
                let to = to.min(plain.len());
                if to > from {
                    buf[out..out + (to - from)].copy_from_slice(&plain[from..to]);
                    out += to - from;
                }
            }
        } else {
            // 无压缩族/无表：直读（block.offset 起；0x20080 对齐后的直读形）。
            let mut data = vec![0u8; want];
            f.seek(SeekFrom::Start(
                archive_pos + slot.entry.offset as u64 + offset,
            ))
            .map_err(|_| StormError {
                last_error: LAST_ERROR_UNREGISTERED,
            })?;
            f.read_exact(&mut data).map_err(|_| StormError {
                last_error: LAST_ERROR_UNREGISTERED,
            })?;
            buf[..want].copy_from_slice(&data);
            out = want;
        }
        // 状态 2 读完成 → 累计 += 本次读长（0x20221/0x202fc/0x203a6）。
        if self.files[id].stream_gate && self.files[id].stream_state == 2 {
            self.files[id].stream_accum += out as u32;
        }
        Ok(out)
    }
}

impl Default for ArchiveChain {
    fn default() -> Self {
        Self::new()
    }
}
