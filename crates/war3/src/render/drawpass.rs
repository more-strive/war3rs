//! E-0274 消费刀：菜单模型几何提交与材质合成链的**消费端形状**（纯数据零 wgpu）。
//!
//! 证据契约（evidence/e0274.md；全部为消费端公式/结构转录，写方=未决①②归
//! 求值域接口，本模块不越界补写方）：
//! - 事实① 段循环 asm：渲染对象 `+0xc8` 段计数/`+0xcc` 段数组（8B 条目
//!   `{mode dword, count dword}`）/`+0xe0` u16 索引流游标；逐段
//!   `游标 += count×2` 字节。设备图元域={0..5}，经 GL 枚举表
//!   `DAT_6fb66d8c {0,1,3,4,5,6}`（E-0234 k..l）；型 6+ 越界垫 0。
//!   **PTYP dword→mode 恒等写方未证（未决①）**——本模块按语料域 {0..5}
//!   承载并断言，PTYP=4→mode=4 当前全语料零反例，不宣称已证恒等。
//! - 事实③ 逐趟色算：色基 0x10 步条目 `{+0 基色 dword RGBA, +4/+5/+6=×B/×G/×R
//!   标量字节}`；`out.RGB = ((基.通道×标量)+0xff)>>8 & 0xff`（≈/255 舍入调制）、
//!   `out.A = 基.A`；再 `out.A = 帧字节数组[趟帧偏移] × 基.A / 0xff`
//!   （0x80808081 魔数除法=精确 /255，乘积 ≤255²=65025<2¹⁶）。帧字节写方
//!   =未决②归求值域，本模块作显式输入。
//! - 事实③ 双通道色提交：趟标志 bit0 置位 → 3710(2=全调制色)+3710(1=alpha<<24)；
//!   清零 → 3710(1=全色)+3710(2=0)。载荷打包字节序未证——以结构化枚举承载，
//!   不发明 dword 打包。
//! - 事实④ 提交门：子项门 `child+0x10==0 ∧ 基色 alpha 字节≠0`；趟可见性门=
//!   帧字节≠0；绘制次数=可见趟数×段数（两路径互证：趟外段内/段外趟内）。
//! - 事实④ 排序：q2（简路，0x18 步记录）先按键 `[obj+0x120]` 升序、同键按
//!   视距²升序（FUN_6f1378d0）；q1（繁路，0x14 步记录）FUN_6f137d50：
//!   kind3（flags&3==3）组优先；bit1（=2）组内按渲染对象指针→登记序→
//!   记录 5 dword 逐字节；非 bit1 组同构 memcmp。
//! - 事实⑤ UV 双通道（FUN_6f138ee0）：`uvX = (obj 流使能位==0 || 趟索引==-1)
//!   ? 无 : 表[索引]`；UV 表 0x2c 步、+8=UV 数组（8B=f32 对）。
//!   FUN_6f13ac70 批可合判：全部可见趟共享同 UV 索引对与同帧字节→可合批。
//! - 事实⑥ 菜单入口链（FUN_6f7637e0）：0x3c 步条目带（首条目跳 4），
//!   在场门 `[条目+0x30]==0 ∧ [条目-4]≠0`；scale 选择
//!   `byte[条目+0x34]&2 ? 1.5f(0x3fc00000) : 1.0f`。
//! - 事实⑦⑧ 菜单语料互证：菜单 8 模型全单材质单层⇒每模型趟数=可见 geoset
//!   数；uv_slot ∈ {-1}∪[0,UVAS)（-1=无指定↔绘制端 -1=无流语义对合）；
//!   MainMenu3d 材质 g27 uv_slot=1 而 g27 仅 1 UVAS 集=**原版自带越界引用**
//!   （重建侧按域检查拒绝并计数为如实承载）。
//! - 不消费面（如实）：filter→blend 映射写方未证（未决②）不落码；菜单路径
//!   灯光/雾运行期开关值未证不占位。

use std::cmp::Ordering;

use crate::model::{Geoset, MdlxModel};

/// 设备图元枚举表 `DAT_6fb66d8c`（E-0234 k..l 零桥钉值；GL 枚举域）。
/// 设备域 mode {0..5} → {POINTS, LINES, LINE_STRIP, TRIANGLES,
/// TRIANGLE_STRIP, TRIANGLE_FAN}；**型 6+ 越界垫 0**（同证据口径）。
pub const DEVICE_PRIM_TABLE: [u32; 6] = [0, 1, 3, 4, 5, 6];

/// 设备域上限（含）；越界（≥6）垫 0（E-0274 事实①）。
pub fn device_primitive(mode: u32) -> u32 {
    if (mode as usize) < DEVICE_PRIM_TABLE.len() {
        DEVICE_PRIM_TABLE[mode as usize]
    } else {
        0
    }
}

/// 段条目（渲染对象 `+0xcc` 段数组 8B 条目的消费端形状；E-0274 事实①）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SegEntry {
    /// 段条目[0]（=文件 PCNT 语义域的消费端读数；段写方=FUN_6f13b940
    /// 〔E-0285 刀三〕——合并 run 的 mode 实值支=残余未决，按语料域 {0..5}
    /// 承载）。
    pub mode: u32,
    /// 段条目[1]（=该段 u16 索引数；游标推进 `count×2` 字节）。
    pub count: u32,
}

// ─────────────────────────
// E-0285 消费（段条目写方/类身份/构建体——2026-11-19 刀 B）
// ─────────────────────────

/// **模合并表 local_30={1,1,0,0,1,0,0,1}**（E-0285 刀三：FUN_6f13b940 段
/// 计数环）——`count++ ⟺ (mode≠前值) ∨ 表[mode]==0`：
/// **PTYP∈{0,1,4,7}=同模连续段合并**（run 内不再计段）；
/// **PTYP∈{2,3,5,6}=逐条目各一段**。
pub const PTYP_SEGMENT_MERGE_TABLE: [bool; 8] =
    [true, true, false, false, true, false, false, true];

/// 段计数（模合并规则——FUN_6f13b940 段计数环消费端）。
pub fn segment_count_from_ptyps(ptyps: &[u32]) -> usize {
    let mut count = 0usize;
    let mut prev: Option<u32> = None;
    for &mode in ptyps {
        assert!(
            mode < PTYP_SEGMENT_MERGE_TABLE.len() as u32,
            "PTYP 值域 <8（模合并表域）"
        );
        if prev != Some(mode) || !PTYP_SEGMENT_MERGE_TABLE[mode as usize] {
            count += 1;
        }
        prev = Some(mode);
    }
    count
}

/// 活档锚常量（E-0285）：渲染对象域类身份与构建体。
pub mod renderobj {
    /// CGeosetData ctor（FUN_6f1216a0；RTTI vtable 符号）。
    pub const FN_GEOSETDATA_CTOR: u32 = 0x6f12_16a0;
    /// CModelComplex_ ctor（FUN_6f1219c0；+0xa0 置 -1）。
    pub const FN_MODEL_COMPLEX_CTOR: u32 = 0x6f12_19c0;
    /// 渲染对象构建体（FUN_6f131320：池标签 HGEOSET/HGEOSETDATA 分配对+doc
    /// 直拷 +0x104/+0x108/+0x11c+聚合环+派生指针段写+u16 索引 rebase+UV
    /// 0x2c memcpy+pow2 容量+边界均值合并+登记尾）。
    pub const FN_RENDER_OBJECT_BUILDER: u32 = 0x6f13_1320;
    /// 段条目写方（FUN_6f13b940：模合并段计数+段数组 pow2 cap 0x20+趟容器
    /// 0x2c 带+0xffff assert 门）。
    pub const FN_SEGMENT_WRITER: u32 = 0x6f13_b940;
    /// 池标签分配原语（FUN_6f04d150(0,"HGEOSET"/"HGEOSETDATA",…)）。
    pub const FN_POOL_ALLOC: u32 = 0x6f04_d150;
    /// 段数组容量 pow2 上限（FUN_6f13b940：<0x20 取低幂，≥0x20 垫 0x20）。
    pub const SEG_ARRAY_POW2_CAP: u32 = 0x20;
    /// 登记尾容量 pow2 上限（FUN_6f131320 尾：调用者数组扩容 cap 0x40）。
    pub const REG_ARRAY_POW2_CAP: u32 = 0x40;
    /// 段条目默认初始化（新段 {mode=3,count=0}——FUN_6f13b940）。
    pub const DEFAULT_SEG_ENTRY: super::SegEntry = super::SegEntry { mode: 3, count: 0 };
}

/// 段表构建（G1/G2 不变式断言+模合并规则——E-0274 事实①×E-0285 刀三）。
///
/// - G1：`len(PTYP)==len(PCNT)`（段数组自洽）。
/// - G2：`sum(PCNT)==len(indices)`（u16 索引流全覆盖，游标终值闭合）。
/// - 模合并：`PTYP∈{0,1,4,7}` 同模连续段合并为一段（count=Σ run PCNT）；
///   `∈{2,3,5,6}` 逐条目一段——FUN_6f13b940 段计数环。
/// - mode 值域断言 {0..5}：越界=写方域证据缺席，拒绝承载（不静默垫）；
///   合并 run 的 mode=run 首值（实值写入支=残余未决，run 内同模首值承载）。
pub fn geoset_segments(gs: &Geoset) -> Vec<SegEntry> {
    assert_eq!(
        gs.primitive_types.len(),
        gs.primitive_counts.len(),
        "G1 段数组自洽（len(PTYP)==len(PCNT)）"
    );
    assert_eq!(
        gs.primitive_counts.iter().sum::<u32>() as usize,
        gs.indices.len(),
        "G2 索引流全覆盖（sum(PCNT)==len(indices)）"
    );
    let mut out: Vec<SegEntry> = Vec::new();
    for (&mode, &count) in gs.primitive_types.iter().zip(&gs.primitive_counts) {
        assert!(mode <= 5, "mode 值域 {{0..5}}（设备域承载；写方=未决①）");
        let merges = PTYP_SEGMENT_MERGE_TABLE[mode as usize];
        if merges && out.last().is_some_and(|s: &SegEntry| s.mode == mode) {
            out.last_mut().expect("checked").count += count;
        } else {
            out.push(SegEntry { mode, count });
        }
    }
    out
}

/// 段循环游标推进（事实① asm `LEA EBX,[EBX+EAX*0x2]`）：逐段 count×2 字节。
/// 返回每段起始 u16 下标（游标换算；段数组切片消费形状）。
pub fn segment_index_starts(segs: &[SegEntry]) -> Vec<u32> {
    let mut starts = Vec::with_capacity(segs.len());
    let mut cursor: u32 = 0;
    for s in segs {
        starts.push(cursor);
        cursor += s.count;
    }
    starts
}

/// 逐趟色算（事实③ 公式直转录）。
///
/// - `base`：0x10 步色基条目 +0 的基色（RGBA 通道分量）。
/// - `scalar_bgr`：+4/+5/+6 标量字节（证据序=×B/×G/×R；此处按 [r,g,b] 入参，
///   调用方按证据序映射）。
/// - `frame_byte`：帧字节数组 `[ctx+0x50]+趟帧偏移`（写方=未决②归求值域，
///   显式输入；三层精灵帧 0.5 等经求值域换算后入此）。
///
/// 输出通道分量 `[r,g,b,a]`：RGB=舍入调制 `((基×标量)+0xff)>>8 & 0xff`；
/// A=基.A 再乘帧字节 `/0xff`（0x80808081 魔数除法=精确整除 255）。
pub fn pass_color(base: [u8; 4], scalar_rgb: [u8; 3], frame_byte: u8) -> [u8; 4] {
    let modulate =
        |ch: u8, sc: u8| -> u8 { ((((ch as u32) * (sc as u32)) + 0xff) >> 8 & 0xff) as u8 };
    let r = modulate(base[0], scalar_rgb[0]);
    let g = modulate(base[1], scalar_rgb[1]);
    let b = modulate(base[2], scalar_rgb[2]);
    // 魔数除法域：乘积 ≤65025<2¹⁶，精确 ==/255 整除。
    let a = ((frame_byte as u32) * (base[3] as u32) / 0xff) as u8;
    [r, g, b, a]
}

/// 双通道色提交通道 1 载荷（3710 ECX=1 支；事实③）。
/// 趟标志 bit0 置位 → `alpha<<24`；清零 → 全色。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorCommitCh1 {
    /// 全色（通道分量原样；dword 打包字节序未证，分量承载）。
    Full([u8; 4]),
    /// `alpha<<24`（asm 位形直证：alpha 字节左移 24）。
    AlphaShifted(u8),
}

/// 双通道色提交通道 2 载荷（3710 ECX=2 支；事实③）。
/// 趟标志 bit0 置位 → 全调制色；清零 → 0。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorCommitCh2 {
    Zero,
    /// 全调制色（`pass_color` 输出的 RGB 分量）。
    Modulated([u8; 3]),
}

/// 双通道色提交（FUN_6f13a180 asm 0x6f13a28d..0x6f13a2d6；FUN_6f13aba0
/// 同构读 `[ctx+0x20]&1`）：趟记录 +0x20 标志 bit0 → (2=调制色, 1=alpha<<24)；
/// 清零 → (1=全色, 2=0)。返回 (通道1载荷, 通道2载荷)。
pub fn double_channel_commit(
    pass_flag_bit0: bool,
    color: [u8; 4],
) -> (ColorCommitCh1, ColorCommitCh2) {
    if pass_flag_bit0 {
        (
            ColorCommitCh1::AlphaShifted(color[3]),
            ColorCommitCh2::Modulated([color[0], color[1], color[2]]),
        )
    } else {
        (ColorCommitCh1::Full(color), ColorCommitCh2::Zero)
    }
}

/// 提交门（事实④ FUN_6f1375c0 子项门）：`child+0x10==0 ∧
/// 基色 alpha 字节≠0`（色基条目 +3 alpha 分量）。
pub fn submit_gated(child_flag10: u32, base_alpha_byte: u8) -> bool {
    child_flag10 == 0 && base_alpha_byte != 0
}

/// 趟可见性门（事实④）：帧字节数组值 ≠0。
pub fn pass_visible(frame_byte: u8) -> bool {
    frame_byte != 0
}

/// 绘制次数（事实④ 两路径互证）：每模型实例=可见趟数×段数。
pub fn draw_call_count(visible_passes: usize, segments: usize) -> usize {
    visible_passes * segments
}

/// UV 双通道解析（事实⑤ FUN_6f138ee0）：`uvX = (obj 流使能位==0 ||
/// 趟索引==-1) ? 无 : 表[索引]`。返回 Some(表索引)/None（无流）。
pub fn resolve_uv_stream(obj_stream_enabled: bool, pass_uv_index: i32) -> Option<usize> {
    (obj_stream_enabled && pass_uv_index >= 0).then_some(pass_uv_index as usize)
}

/// 趟记录消费端读点汇总（事实⑤：0x2c 步趟记录，写方=未决②）。
/// 本结构=从文件域可推字段+未证字段显式输入的**消费面形状**：
/// - `uv_a`/`uv_b`：趟 +0x14/+0x18（-1=无；文件侧 layer.uv_slot
///   0xffffffff↔-1 语义对合，事实⑦）。
/// - `frame_byte`：趟 +0x1c 偏移所指帧字节（求值域产出，显式输入）。
/// - `flag_bit0`：趟 +0x20 bit0（双通道色倒置）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PassFace {
    pub uv_a: i32,
    pub uv_b: i32,
    pub frame_byte: u8,
    pub flag_bit0: bool,
}

/// 批可合判（事实④ FUN_6f13ac70）：全部可见趟共享同 UV 索引对
/// （+0x14/+0x18）与同帧字节 → 可合批（FUN_6f13a390 单设流多趟画）；
/// 否则逐趟立即式（FUN_6f13a180）。空集=无趟（返 false 与原版空带一致由
/// 调用方保证；本函数对空切片返 true 会被 `draw_call_count`×0 吸收）。
pub fn batch_mergeable(visible_passes: &[PassFace]) -> bool {
    match visible_passes.split_first() {
        None => true,
        Some((first, rest)) => rest.iter().all(|p| {
            p.uv_a == first.uv_a && p.uv_b == first.uv_b && p.frame_byte == first.frame_byte
        }),
    }
}

/// q2 简路记录（事实④ FUN_6f137af0：0x18 步 {+0 型,+4=[obj+0x120] 键,
/// +8=视距²,+0xc=对象}）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Q2Record {
    pub kind: u32,
    pub key: u32,
    pub view_dist_sq: u32,
    pub object: u32,
}

/// q2 比较器（FUN_6f1378d0）：先按键升序，同键按视距²升序。
pub fn q2_compare(a: &Q2Record, b: &Q2Record) -> Ordering {
    a.key.cmp(&b.key).then(a.view_dist_sq.cmp(&b.view_dist_sq))
}

/// q1 繁路记录（事实④：0x14 步 {+0 child,+1 flags（bit0=[obj+0x104]≠0
/// 调色板门）,+2 可见趟序,+3 登记序,+4 趟容器+4}；比较器另读渲染对象
/// 指针与「记录 5 dword」逐字节域——以 `object`/`record5` 显式承载）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Q1Record {
    pub child: u32,
    pub flags: u8,
    pub visible_pass_seq: u8,
    pub reg_seq: u8,
    /// 渲染对象指针（bit1 组内第一比较键）。
    pub object: u32,
    /// 记录 5 dword 逐字节比较域（比较器终段）。
    pub record5: [u32; 5],
}

/// q1 比较器（FUN_6f137d50）：
/// - kind3（`flags&3==3`）组优先（升序：kind3 在前）。
/// - bit1（`flags&2`）组内按：渲染对象指针→登记序→记录 5 dword 逐字节。
/// - 非 bit1 组：同构 memcmp（记录 5 dword 逐字节）。
pub fn q1_compare(a: &Q1Record, b: &Q1Record) -> Ordering {
    let kind3 = |r: &Q1Record| r.flags & 3 == 3;
    match (kind3(a), kind3(b)) {
        (true, false) => return Ordering::Less,
        (false, true) => return Ordering::Greater,
        _ => {}
    }
    if a.flags & 2 != 0 {
        // bit1 组：对象指针→登记序→记录 5 dword。
        a.object
            .cmp(&b.object)
            .then(a.reg_seq.cmp(&b.reg_seq))
            .then(record5_compare(&a.record5, &b.record5))
    } else {
        record5_compare(&a.record5, &b.record5)
    }
}

/// 记录 5 dword 逐字节比较（比较器终段；字节序按 dword 内存小端逐字节，
/// 即先比 dword 低字节—— memcmp 语义）。
fn record5_compare(a: &[u32; 5], b: &[u32; 5]) -> Ordering {
    for (&x, &y) in a.iter().zip(b.iter()) {
        let xb = x.to_le_bytes();
        let yb = y.to_le_bytes();
        match xb.cmp(&yb) {
            Ordering::Equal => continue,
            non_eq => return non_eq,
        }
    }
    Ordering::Equal
}

/// 菜单模型带条目（事实⑥ FUN_6f7637e0：0x3c 步条目，首条目跳 4 的带头
/// 结构由调用方承载；本结构=逐条目消费面读点）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MenuBandEntryFace {
    /// `[条目-4]` 带头在场域（≠0 门）。
    pub gate_minus4: u32,
    /// `[条目+0x30]` 在场门（==0 通过）。
    pub present30: u32,
    /// `byte[条目+0x34]` scale 选择旗。
    pub flags34: u8,
}

/// 菜单条目在场门（事实⑥）：`[条目+0x30]==0 ∧ [条目-4]≠0`。
pub fn menu_entry_active(e: &MenuBandEntryFace) -> bool {
    e.present30 == 0 && e.gate_minus4 != 0
}

/// 菜单条目 scale 选择（事实⑥）：`byte[条目+0x34]&2 ? 1.5f : 1.0f`
/// （1.5f=0x3fc00000）。
pub fn menu_entry_scale(e: &MenuBandEntryFace) -> f32 {
    if e.flags34 & 2 != 0 {
        1.5
    } else {
        1.0
    }
}

/// 趟面构建结果（模型级）：每 geoset 一趟（菜单语料全单材质单层⇒趟数=
/// geoset 数，事实⑦互证）；越界 uv_slot 拒绝并计数（原版数据怪癖如实承载：
/// MainMenu3d g27 uv_slot=1 仅 1 UVAS 集——引擎直读形行为未证=写方域，
/// 重建侧拒绝不静默）。
#[derive(Debug, Default)]
pub struct MenuPassTable {
    /// 成功构建的趟面（按 geoset 序）。
    pub passes: Vec<PassFace>,
    /// uv_slot 域检查拒绝计数（越界引用；如实承载非错误）。
    pub uv_slot_rejected: usize,
    /// 段表（按 geoset 序；与 passes 同序对应——单层语料 1:1）。
    pub segments: Vec<Vec<SegEntry>>,
}

/// 从模型构建菜单趟面+段表（事实⑦⑧消费端：单材质单层语料的装载侧投影；
/// 多层材质语料（菜单 8 模型外）不经此构建——写方=未决②）。
pub fn build_menu_pass_table(model: &MdlxModel) -> MenuPassTable {
    let mut out = MenuPassTable::default();
    for gs in &model.geosets {
        if gs.positions.is_empty() || gs.indices.is_empty() {
            continue;
        }
        out.segments.push(geoset_segments(gs));
        let uv_count = gs.uv_sets.len() as u32;
        let layer = model
            .materials
            .get(gs.material_index() as usize)
            .and_then(|m| m.layers.first());
        let Some(layer) = layer else {
            // 层缺席=装载回退域（model3d 同口径）；不构成趟。
            continue;
        };
        // uv_slot 文件域 0xffffffff ↔ 绘制端 -1=无流（事实⑦语义对合）。
        let uv_a = if layer.uv_slot == 0xffff_ffff {
            -1
        } else {
            layer.uv_slot as i32
        };
        if uv_a >= 0 && uv_a >= uv_count as i32 {
            // 原版自带越界引用（怪癖普查计数非不变式）：拒绝+计数。
            out.uv_slot_rejected += 1;
            continue;
        }
        // 菜单语料 KMTA 层=0（零动画 alpha）⇒帧字节/标志=显式缺省输入
        // （写方=未决②）；alpha_f32 恒非 0 装载侧，帧字节以 255（全可见）
        // 承载由调用方覆写——此处给显式常量并注明来源。
        out.passes.push(PassFace {
            uv_a,
            uv_b: -1,
            frame_byte: MENU_PASS_FRAME_BYTE_DEFAULT,
            flag_bit0: false,
        });
    }
    out
}

/// 菜单语料帧字节缺省（事实⑧：菜单 8 模型 alpha_f32≈1.0 为主、KMTA=0；
/// 帧字节数组写方=未决②，全可见 255=调用方可覆写的显式承载值）。
pub const MENU_PASS_FRAME_BYTE_DEFAULT: u8 = 0xff;

#[cfg(test)]
mod tests {
    use super::*;

    /// 事实③ 色算公式字节级锚（手工复算）：
    /// R=200×128：((200×128)+255)>>8 = 25855>>8 = 100。
    /// A：帧 0x80 × 基 A 0xff /255 = 128×255/255 = 128。
    #[test]
    fn pass_color_formula_pins() {
        let out = pass_color([200, 100, 50, 255], [128, 255, 0], 0x80);
        assert_eq!(out[0], 100, "R=((200×128)+255)>>8&0xff");
        assert_eq!(out[1], 100, "G=((100×255)+255)>>8&0xff=100");
        assert_eq!(out[2], 0, "B=50×0→0");
        assert_eq!(out[3], 128, "A=0x80×0xff/0xff");
        // 标量全 255 ⇒ RGB≈(x×255+255)>>8=x（+255 舍入=x 当 x<256）。
        let ident = pass_color([1, 127, 254, 200], [255, 255, 255], 255);
        assert_eq!(ident[..3], [1, 127, 254]);
        assert_eq!(ident[3], 200, "帧 255 ⇒ A=基.A");
    }

    /// 双通道提交两态（事实③ asm 位形）。
    #[test]
    fn double_channel_two_states() {
        let c = [10, 20, 30, 200];
        assert_eq!(
            double_channel_commit(false, c),
            (ColorCommitCh1::Full(c), ColorCommitCh2::Zero)
        );
        assert_eq!(
            double_channel_commit(true, c),
            (
                ColorCommitCh1::AlphaShifted(200),
                ColorCommitCh2::Modulated([10, 20, 30])
            )
        );
    }

    /// q2 比较器（键升序→视距²升序）。
    #[test]
    fn q2_ordering() {
        let mk = |key: u32, d: u32| Q2Record {
            kind: 0,
            key,
            view_dist_sq: d,
            object: 0,
        };
        assert_eq!(q2_compare(&mk(1, 9), &mk(2, 0)), Ordering::Less);
        assert_eq!(q2_compare(&mk(1, 5), &mk(1, 6)), Ordering::Less);
        assert_eq!(q2_compare(&mk(1, 5), &mk(1, 5)), Ordering::Equal);
        assert_eq!(q2_compare(&mk(2, 1), &mk(1, 9)), Ordering::Greater);
    }

    /// q1 比较器：kind3 优先；bit1 组对象指针→登记序；非 bit1 memcmp。
    #[test]
    fn q1_ordering() {
        let mk = |flags: u8, obj: u32, reg: u8, r5: [u32; 5]| Q1Record {
            child: 0,
            flags,
            visible_pass_seq: 0,
            reg_seq: reg,
            object: obj,
            record5: r5,
        };
        // kind3（flags&3==3）优先于普通。
        assert_eq!(
            q1_compare(&mk(3, 9, 9, [0; 5]), &mk(0, 0, 0, [9; 5])),
            Ordering::Less
        );
        // bit1 组内：对象指针先于登记序。
        assert_eq!(
            q1_compare(&mk(2, 1, 9, [0; 5]), &mk(2, 2, 0, [0; 5])),
            Ordering::Less
        );
        assert_eq!(
            q1_compare(&mk(2, 1, 9, [0; 5]), &mk(2, 1, 0, [0; 5])),
            Ordering::Greater
        );
        // 非 bit1：记录 5 dword 逐字节（首 dword 低字节先行）。
        let mut lo = [0u32; 5];
        lo[0] = 0x0000_0100; // 低字节 0x00
        let mut hi = [0u32; 5];
        hi[0] = 0x0000_0200; // 低字节 0x00，次字节 0x02 > 0x01
        assert_eq!(
            q1_compare(&mk(0, 0, 0, lo), &mk(0, 0, 0, hi)),
            Ordering::Less
        );
    }

    /// 批可合判（同 UV 对+同帧字节）与段游标/绘制次数。
    #[test]
    fn batch_and_counts() {
        let p = |a: i32, fb: u8| PassFace {
            uv_a: a,
            uv_b: -1,
            frame_byte: fb,
            flag_bit0: false,
        };
        assert!(batch_mergeable(&[p(0, 255), p(0, 255)]));
        assert!(!batch_mergeable(&[p(0, 255), p(1, 255)]), "UV 对不同");
        assert!(!batch_mergeable(&[p(0, 255), p(0, 128)]), "帧字节不同");
        let segs = [
            SegEntry { mode: 4, count: 30 },
            SegEntry { mode: 4, count: 6 },
        ];
        assert_eq!(segment_index_starts(&segs), vec![0, 30]);
        assert_eq!(draw_call_count(2, 2), 4, "可见趟×段");
        assert!(submit_gated(0, 1));
        assert!(!submit_gated(1, 1), "child+0x10≠0 拒");
        assert!(!submit_gated(0, 0), "基 alpha=0 拒");
        assert!(pass_visible(1));
        assert!(!pass_visible(0));
    }

    /// 菜单条目门+scale（事实⑥）。
    #[test]
    fn menu_entry_gates_and_scale() {
        let mk = |g: u32, p30: u32, f34: u8| MenuBandEntryFace {
            gate_minus4: g,
            present30: p30,
            flags34: f34,
        };
        assert!(menu_entry_active(&mk(1, 0, 0)));
        assert!(!menu_entry_active(&mk(0, 0, 0)), "条目-4==0 拒");
        assert!(!menu_entry_active(&mk(1, 1, 0)), "条目+0x30≠0 拒");
        assert_eq!(menu_entry_scale(&mk(1, 0, 0b10)), 1.5);
        assert_eq!(menu_entry_scale(&mk(1, 0, 0b01)), 1.0);
    }

    /// 设备枚举表+越界垫 0。
    #[test]
    /// E-0285 刀三：模合并表+段计数规则（FUN_6f13b940 段计数环）。
    #[test]
    fn pttyp_segment_merge_rules() {
        // 表域：{0,1,4,7}=同模合并；{2,3,5,6}=逐条目。
        assert_eq!(
            PTYP_SEGMENT_MERGE_TABLE,
            [true, true, false, false, true, false, false, true]
        );
        // PTYP=4 连续 run 合并为一段。
        assert_eq!(segment_count_from_ptyps(&[4, 4, 4]), 1);
        // PTYP=3 连续条目逐段。
        assert_eq!(segment_count_from_ptyps(&[3, 3]), 2);
        // 混合：4,4,3,4 → 段=1(4run)+1(3)+1(4)=3。
        assert_eq!(segment_count_from_ptyps(&[4, 4, 3, 4]), 3);
        // 模切换各计。
        assert_eq!(segment_count_from_ptyps(&[0, 1, 4]), 3);
        // 空=0 段。
        assert_eq!(segment_count_from_ptyps(&[]), 0);
        // 默认段条目 {3,0}。
        assert_eq!(renderobj::DEFAULT_SEG_ENTRY, SegEntry { mode: 3, count: 0 });
        assert_eq!(renderobj::FN_SEGMENT_WRITER, 0x6f13_b940);
        assert_eq!(renderobj::FN_RENDER_OBJECT_BUILDER, 0x6f13_1320);
        assert_eq!(renderobj::FN_GEOSETDATA_CTOR, 0x6f12_16a0);
        assert_eq!(renderobj::FN_MODEL_COMPLEX_CTOR, 0x6f12_19c0);
        assert_eq!(renderobj::SEG_ARRAY_POW2_CAP, 0x20);
        assert_eq!(renderobj::REG_ARRAY_POW2_CAP, 0x40);
    }

    /// 合并 run 的段表构建（geoset_segments 模合并支——合成 geoset）。
    #[test]
    fn geoset_segments_merge_runs() {
        let mut gs = Geoset::default();
        gs.primitive_types = vec![4, 4, 3, 4];
        gs.primitive_counts = vec![10, 6, 8, 12];
        gs.indices = vec![0u16; 36];
        let segs = geoset_segments(&gs);
        assert_eq!(segs.len(), 3, "4run+3+4 三段");
        assert_eq!(segs[0], SegEntry { mode: 4, count: 16 }, "run count=Σ");
        assert_eq!(segs[1], SegEntry { mode: 3, count: 8 });
        assert_eq!(segs[2], SegEntry { mode: 4, count: 12 });
        assert_eq!(segment_index_starts(&segs), vec![0, 16, 24]);
    }

    fn device_prim_table() {
        assert_eq!(device_primitive(0), 0);
        assert_eq!(device_primitive(4), 5, "mode4→GL_TRIANGLE_STRIP(0x0005)");
        assert_eq!(device_primitive(5), 6, "mode5→GL_TRIANGLE_FAN");
        assert_eq!(device_primitive(6), 0, "型 6+ 垫 0");
    }
}
