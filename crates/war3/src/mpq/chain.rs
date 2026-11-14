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

// ===== 子模块（2026-11-14 规范一致性重构拆出；crate::mpq::chain::* 经 re-export 路径零变） =====

pub mod close;
pub mod open;
pub mod records;
pub mod reopen;

pub use records::*;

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
}

impl Default for ArchiveChain {
    fn default() -> Self {
        Self::new()
    }
}
