//! 档案链记录类型族：StormError/BlockSlot/ArchiveRec/FileRec/OpenedFile/ArchiveChain（E-0098/E-0110 布局转录）。
use super::*;

/// Storm 开档/读面错误：仅携带 SetLastError 值（返回 0 形）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StormError {
    pub last_error: u32,
}

/// `#501` 内联串拷贝：截断到 `cap` 字节（NUL 终止语义在原文，模型存净串）。
pub(crate) fn copy_cap(src: &[u8], cap: usize) -> Vec<u8> {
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
    pub(crate) fn volume_of<'a>(&'a self, chain: &'a [ArchiveRec]) -> Option<&'a Archive> {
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
    pub(crate) fn pooled() -> Self {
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
    pub(crate) next_handle: u32,
    /// 0x7de0 列表辅助调用记录（体未解=显式边界；仅记调用事实供断言）。
    pub list_helper_calls: Vec<(u32, u32)>,
}
