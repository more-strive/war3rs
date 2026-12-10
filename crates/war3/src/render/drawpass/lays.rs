//! E-0288 消费刀：趟容器原语族（Tempest 泛型内联容器拷贝）等价核与
//! FUN_6f13b940 调用站源/目标同址共享门（纯数据零 wgpu）。
//!
//! 证据契约（四段式）：
//! ① 定位：三体拷贝原语 `FUN_6f12cf20/6f12cfb0/6f12cea0` 的已证成功路径
//!    转录为 `{cap,count,ptr}` 等价数据面核，以及段写方 `FUN_6f13b940`
//!    四个拷贝站的同址门（`!=` 拷贝 / `==` 跳过＝装载侧共享直用）与 LAYS
//!    C2Vector 趟容器带（0x2c 步记录）组装。
//! ② 证据锚：`docs/evidence/e0288.md` 事实①②（raw
//!    `evidence/raw/out-20261118235547-e0288a-band-primitives-ascr.json`
//!    normalized_result 三体伪码＋callers）；FUN_6f13b940 调用站=E-0285 刀三
//!    （raw `evidence/raw/out-20261118154209-e0283c-owner-bodies-4r09.json`
//!    item1 全尸 7082B 复读）；0x2c 两类记录归属区分=E-0303 事实⑤。
//! ③ 机械转录：`<5` 内联（旧 cap>4 → `Ordinal_403` 释放旧堆切回内联）、
//!    `>=5` 走堆（旧 cap<5 → 旧 ptr 清零＋`Ordinal_405(0,…)` 新分配；旧
//!    cap≥5 → `Ordinal_405(旧,…)` realloc 形）；`ptr` 先写、`cap`=count 次
//!    之（先于元素环）、元素环逐元素原位按序拷贝（C2=两 dword 8B、C3=8B+
//!    4B、u16=2B）、`count` 最后写；每元素指针 null-check（分配失败=跳写、
//!    cap/count 仍置——失败路径等价见④U1）。assign 成功后
//!    `cap==count==n`；threshold=5 ⇒ 内联写入上界 4 元素（0x2c 记录
//!    12+4×8=44 恰合）。
//! ④ 显式未决：U1 分配失败路径行为等价（Rust Vec OOM=abort 不可复现）；
//!    U2 趟记录 UV 索引（+0x14/+0x18）装载侧覆写体；U3 混合档真实来源；
//!    U4 CGeosetData 生产对象身份（FUN_6f131320/6f13b940 callers 空——产品
//!    单对象装配 doc/dst 合一，拷贝级保留转录面不接 mesh 生产存储）；
//!    U5 CGeosetData+0x90/+0x94 写站（不在 6f13b940 体）；U6 cf20 四邻站。
//!
//! **0x2c 归属核对（不凭相同步长合并两类记录）**：本模块 LAYS 带条目宿主=
//! CGeosetData（+0x90 计数/+0x94 带指针）、写方=FUN_6f13b940 第一环、条目=
//! C2Vector 容器头（UV 对存储）；E-0303 趟记录宿主=CMaterialShared（+0x10
//! 带）、写方=FUN_6f12b100 append＋FUN_6f13ca00/FUN_6f1263c0 覆写、条目=
//! dword 字段 {+0xc=−1,+0x10=−1,+0x24=10,+0x28=10…}。两者步长同 0x2c 而
//! 宿主/调用点/字段语义均异——本模块类型不与
//! [`super::PassFace`]（趟记录消费面）共用形状。

use crate::render::drawpass::renderobj;

/// 内联阈值（raw 伪码 `param_1 < 5` → 内联分支；三体同构）。
pub const INLINE_THRESHOLD: usize = 5;

/// 内联写入上界（threshold−1：`<5` 档最大 4 元素；伪码内联区自 this+0xc 起，
/// `>=5` 恒走堆故第 5 槽永不落内联）。
pub const INLINE_MAX: usize = INLINE_THRESHOLD - 1;

/// FUN_6f12cf20（C2Vector 数组拷贝；stride 8B）。
pub const FN_C2VECTOR_ASSIGN: u32 = 0x6f12_cf20;
/// FUN_6f12cfb0（C3Vector 同构；stride 0xc）。
pub const FN_C3VECTOR_ASSIGN: u32 = 0x6f12_cfb0;
/// FUN_6f12cea0（u16 同构；stride 2B）。
pub const FN_U16_ASSIGN: u32 = 0x6f12_cea0;

/// 池标签 disp32 锚（raw 伪码直证）：C2Vector 模板名。
pub const TAG_C2VECTOR_SYM: u32 = 0x6fb7_e010;
/// C3Vector 模板名标签。
pub const TAG_C3VECTOR_SYM: u32 = 0x6fb7_df54;
/// u16 数组标签（`s__G_`）。
pub const TAG_U16_SYM: u32 = 0x6fb7_e030;

/// FUN_6f12cf20 静态 callers（raw procedure_callers 直录；0x6f13b940=段写方
/// 本窗转录面，余四邻站未逐体=U6）。
pub const C2_ASSIGN_CALLERS: [u32; 5] = [
    0x6f12_1420,
    0x6f12_6250,
    0x6f12_c730,
    0x6f13_b530,
    0x6f13_b940,
];

/// FUN_6f13b940 拷贝站寄存器域锚（raw e0283c item1 逐句直录）。
pub mod stations {
    /// 站 1：C3#1 dst=CGeosetData+0x08（门 `piVar7+2 != in_ECX`）。
    pub const C3_FIRST_DST_OFF: u32 = 0x08;
    /// 站 1 count 域（in_ECX[1]）。
    pub const C3_FIRST_COUNT_OFF: u32 = 0x04;
    /// 站 1 data 域（in_ECX[2]）。
    pub const C3_FIRST_DATA_OFF: u32 = 0x08;
    /// 站 2：C3#2 dst=+0x50（门 `piVar7+0x14 != in_ECX+4`）。
    pub const C3_SECOND_DST_OFF: u32 = 0x50;
    /// 站 2 count 域（in_ECX[5]）。
    pub const C3_SECOND_COUNT_OFF: u32 = 0x14;
    /// 站 2 data 域（in_ECX[6]）。
    pub const C3_SECOND_DATA_OFF: u32 = 0x18;
    /// 站 3：LAYS dst 带指针域（piVar7[0x25]）。
    pub const LAYS_DST_BAND_PTR_OFF: u32 = 0x94;
    /// 站 3：LAYS dst 带计数域（piVar7[0x24]；写方不在本函数体=U5）。
    pub const LAYS_DST_COUNT_OFF: u32 = 0x90;
    /// 站 3：dst 条目步长（local_34 += 0x2c）。
    pub const LAYS_DST_STRIDE: u32 = 0x2c;
    /// 站 3：src 带指针域（in_ECX[10]）。
    pub const LAYS_SRC_BAND_PTR_OFF: u32 = 0x28;
    /// 站 3：src 条目步长（local_38 += 0x10）。
    pub const LAYS_SRC_STRIDE: u32 = 0x10;
    /// 站 3：src 条目 count 域（iVar6+4 实参一）。
    pub const LAYS_SRC_COUNT_OFF: u32 = 0x04;
    /// 站 3：src 条目 data 域（iVar6+8 实参二）。
    pub const LAYS_SRC_DATA_OFF: u32 = 0x08;
    /// 站 4：u16 dst=+0xd8（门 `piVar7+0x36 != in_ECX+0x18`）。
    pub const U16_DST_OFF: u32 = 0xd8;
    /// 站 4 count 域（in_ECX[0x19]）。
    pub const U16_COUNT_OFF: u32 = 0x64;
    /// 站 4 data 域（in_ECX[0x1a]）。
    pub const U16_DATA_OFF: u32 = 0x68;
}

/// 拷贝站同址共享门（FUN_6f13b940 四站同构比较式）：源条目地址==目标条目
/// 地址 → 跳过拷贝（装载侧共享直用），否则走容器 assign。
pub fn copy_needed(src_entry_addr: usize, dst_entry_addr: usize) -> bool {
    src_entry_addr != dst_entry_addr
}

/// assign 分支路径（raw 伪码 `<5`/`>=5`×旧 cap 四分支的可观测转录面）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AssignPath {
    /// `<5` 且旧 cap≤4：内联覆写（无释放无分配）。
    InlineOverwrite,
    /// `<5` 且旧 cap>4：`Ordinal_403` 释放旧堆 → 切回内联。
    HeapToInlineFreed,
    /// `>=5` 且旧 cap<5：旧 ptr 清零 → `Ordinal_405(0,…)` 堆新分配（旧内联
    /// 数据弃置——内联属记录本身，无释放动作）。
    InlineToHeapFresh,
    /// `>=5` 且旧 cap≥5：`Ordinal_405(旧,…)` 堆再分配（realloc 形）。
    HeapGrow,
}

/// 存储档位（`ptr` 域所指的两档）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StorageGrade {
    /// 内联区（记录头+0xc 起定长区）。
    Inline,
    /// 堆块（`Ordinal_405` 分配）。
    Heap,
}

/// 容器记录（{cap,count,ptr} 等价数据面）：引擎头三槽 `+0=cap/+4=count/
/// +8=ptr`＋内联区（头+0xc 起）。Rust 承载把内联区表示为定长槽（写入上界
/// [`INLINE_MAX`]）、堆档表示为 `Vec`（realloc≈容量重设，值全域重写）。
#[derive(Clone, Debug)]
pub struct InlineContainer<E: Copy + Default> {
    /// 头 +0：引擎语义=本档存储元素数（assign 成功后==count，非预留容量）。
    cap: u32,
    /// 头 +4：元素数（assign 元素环后最后写）。
    count: u32,
    /// 头 +8 所指存储（内联/堆两档）。
    storage: Storage<E>,
}

#[derive(Clone, Debug)]
enum Storage<E: Copy + Default> {
    /// 内联定长槽（写入上界 [`INLINE_MAX`]）。
    Inline([E; INLINE_MAX]),
    /// 堆块。
    Heap(Vec<E>),
}

/// C2Vector 面（FUN_6f12cf20；UV 对=f32 二元组 8B）。
pub type C2VectorContainer = InlineContainer<[f32; 2]>;
/// C3Vector 面（FUN_6f12cfb0；三元组 12B）。
pub type C3VectorContainer = InlineContainer<[f32; 3]>;
/// u16 索引流面（FUN_6f12cea0）。
pub type U16IndexContainer = InlineContainer<u16>;

impl<E: Copy + Default> Default for InlineContainer<E> {
    fn default() -> Self {
        Self {
            cap: 0,
            count: 0,
            storage: Storage::Inline([E::default(); INLINE_MAX]),
        }
    }
}

impl<E: Copy + Default> InlineContainer<E> {
    pub fn new() -> Self {
        Self::default()
    }

    /// 头 +0 等价域（assign 成功后==count）。
    pub fn cap(&self) -> u32 {
        self.cap
    }

    /// 头 +4 等价域。
    pub fn count(&self) -> u32 {
        self.count
    }

    /// 当前存储档位。
    pub fn grade(&self) -> StorageGrade {
        match &self.storage {
            Storage::Inline(_) => StorageGrade::Inline,
            Storage::Heap(_) => StorageGrade::Heap,
        }
    }

    /// `ptr` 域等价地址（引擎恒指存储：内联=头+0xc 槽首址；堆=堆块首址）。
    /// 本记录不可移动的前提下地址稳定（测试以引用后即读承载）。
    pub fn storage_addr(&self) -> usize {
        match &self.storage {
            Storage::Inline(buf) => buf.as_ptr() as usize,
            Storage::Heap(buf) => buf.as_ptr() as usize,
        }
    }

    /// 元素读面（`[ptr, ptr+count)` 消费形；消费者如 UV 双通道表条目
    /// +4=count/+8=UV 数组）。
    pub fn slice(&self) -> &[E] {
        let n = self.count as usize;
        match &self.storage {
            Storage::Inline(buf) => &buf[..n],
            Storage::Heap(buf) => &buf[..n],
        }
    }

    /// FUN_6f12cf20/6f12cfb0/6f12cea0 成功路径转录（分支序、头写序、元素
    /// 原位序、count 末写全保持；返回分支路径供验证观测）。
    pub fn assign(&mut self, src: &[E]) -> AssignPath {
        let n = src.len();
        let path;
        if n < INLINE_THRESHOLD {
            if self.cap > 4 {
                // 旧 cap>4=堆在册 → Ordinal_403 释放旧堆（值随 drop 弃置），
                // 切回内联（伪码 puVar2=in_ECX+3）。
                self.storage = Storage::Inline([E::default(); INLINE_MAX]);
                path = AssignPath::HeapToInlineFreed;
            } else {
                path = AssignPath::InlineOverwrite;
            }
        } else if self.cap < INLINE_THRESHOLD as u32 {
            // 旧 cap<5=内联在册 → 旧 ptr 清零（伪码 in_ECX[2]=0）后
            // Ordinal_405(0, n*stride) 堆新分配；旧内联数据弃置（无释放）。
            let mut heap: Vec<E> = Vec::new();
            heap.reserve_exact(n);
            self.storage = Storage::Heap(heap);
            path = AssignPath::InlineToHeapFresh;
        } else {
            // 堆→堆：Ordinal_405(旧, n*stride) 再分配（Vec 容量重设≈realloc；
            // 值随后全域重写）。
            if let Storage::Heap(buf) = &mut self.storage {
                if buf.capacity() < n {
                    buf.reserve_exact(n);
                }
            }
            path = AssignPath::HeapGrow;
        }
        self.cap = n as u32; // *in_ECX = param_1（先于元素环）
        match &mut self.storage {
            // 元素环：读已更新的 ptr，逐元素原位按序拷贝（引擎逐 dword 形）。
            Storage::Inline(buf) => {
                for (i, &v) in src.iter().enumerate() {
                    buf[i] = v;
                }
            }
            Storage::Heap(buf) => {
                buf.clear();
                buf.extend_from_slice(src);
            }
        }
        self.count = n as u32; // in_ECX[1] = param_1（最后写）
        path
    }
}

/// doc 侧 UVAS 条目读形（FUN_6f13b940 站 3 源域：`iVar6=[ECX+0x28]+i*0x10`、
/// `count=[iVar6+4]`、`data=[iVar6+8]`）。`entry_addr`=源条目记录代表地址
/// （引擎=0x10 步记录址；产品=内层 {cap,len,ptr} Vec 记录头地址——同址门入参，
/// 产品 doc/dst 恒异址 ⇒ 全走拷贝支，见 U4）。
pub struct DocUvSetEntry<'a> {
    /// `[条目+4]`（UV 对数）。
    pub count: u32,
    /// `[条目+8]` 所指 UV 对流。
    pub data: &'a [[f32; 2]],
    /// 源条目记录代表地址（同址门入参）。
    pub entry_addr: usize,
}

/// CGeosetData LAYS 趟容器带条目（0x2c 步记录＝C2Vector 容器头；归属核对见
/// 模块头——与 E-0303 CMaterialShared 0x2c 趟记录两类不合并）。
#[derive(Clone, Debug, Default)]
pub struct LaysUvRecord {
    /// 条目头三槽＋内联区＝C2Vector 容器（UV 对存储）。
    pub container: C2VectorContainer,
}

/// LAYS 趟容器带（每 CGeosetData 一带；条目步 0x2c）。
pub type LaysBand = Vec<LaysUvRecord>;

/// FUN_6f13b940 第一环转录（站 3）：逐条目同址门＋C2Vector assign。返回逐
/// 条目分支（None=同址跳过）。
///
/// 引擎环界=dst 带计数 `piVar7[0x24]`（写方不在函数体=U5）——`dst_count`
/// 显式入参承载；产品装配传 doc 条目数。dst 带按 `dst_count` 重设（引擎带
/// 存储由带指针域指认，产品=新分配 Vec——差异=U4 边界内）。
pub fn lays_band_copy(
    doc: &[DocUvSetEntry<'_>],
    dst_count: usize,
    band: &mut LaysBand,
) -> Vec<Option<AssignPath>> {
    band.clear();
    band.resize_with(dst_count, Default::default);
    let mut paths = Vec::with_capacity(dst_count);
    for i in 0..dst_count {
        // local_34 += 0x2c / local_38 += 0x10 的条目地址推进。
        let dst_entry_addr = std::ptr::from_ref(&band[i]) as usize;
        let Some(entry) = doc.get(i) else {
            // 环界=dst 计数域；doc 缺条目=引擎越域（装载侧自洽由 U5 域承担）
            // ——显式拒绝面，不静默补空。
            paths.push(None);
            continue;
        };
        if !copy_needed(entry.entry_addr, dst_entry_addr) {
            paths.push(None); // 同址：装载侧共享直用，跳过拷贝。
            continue;
        }
        // 实参一=count=[条目+4]、实参二=data=[条目+8]（原样承载，不升不降）；
        // {count,data} 读形自洽=G 形不变式（引擎读形自洽由装载侧保证）。
        assert_eq!(
            entry.data.len(),
            entry.count as usize,
            "doc 条目 {{count,data}} 自洽（FUN_6f13b940 站 3 读形）"
        );
        paths.push(Some(band[i].container.assign(entry.data)));
    }
    paths
}

/// 拷贝站通用形（FUN_6f13b940 四站同构）：同址门＋容器 assign。返回 None=
/// 同址跳过（dst 不动）。
pub fn gated_assign<E: Copy + Default>(
    dst: &mut InlineContainer<E>,
    src: &[E],
    src_entry_addr: usize,
    dst_entry_addr: usize,
) -> Option<AssignPath> {
    if !copy_needed(src_entry_addr, dst_entry_addr) {
        return None;
    }
    Some(dst.assign(src))
}

/// FUN_6f13b940 本体锚（单源=[`renderobj::FN_SEGMENT_WRITER`]，同体不复制）。
pub const FN_BAND_WRITER: u32 = renderobj::FN_SEGMENT_WRITER;
