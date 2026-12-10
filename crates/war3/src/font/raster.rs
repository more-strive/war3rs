//! E-0217 栅格消费接口产品化：字形栅格化运行时（`fontraster` 门内，真 FreeType 后端）。
//!
//! 证据契约：
//! - **E-0217**（docs/evidence/e0217.md + evidence/summaries/e0217-glyphtail.txt）：
//!   事实② 逐行执行器 FUN_6f0d7e30——对齐 this+0x68 三态（0=左/1=中 宽×0.5 取负/
//!   2=右 −宽）、最大宽断行 FUN_6f0d6e10、发射 FUN_6f0da870(char*, len, &rect, &x,
//!   &旗标)；事实③ 字形缓存 FUN_6f0d76d0(size,char)——**键=(size<<16)|char（u32 打包）**、
//!   命中（node[6]&2）返 **advance=float（node[7]）**、未命中走栅格真身 0x6f7c1xxx
//!   FreeType 包装带（FUN_6f7c1980/6f7c1ac0）。
//! - **E-0150**（docs/evidence/e0150.md）：事实① 栅格化器=静态链接 FreeType 2 定案
//!   （0x6f7c 带）；事实② face 装载链 FUN_6f0e1bd0——Storm 整档内存读 →
//!   **FT_Select_Charmap(FT_ENCODING_UNICODE)**（立即数位点 0x6f0e1c59）；
//!   事实③ FUN_6f0e1200 face 度量初始化直读 units_per_EM/ascender/descender。
//! - **E-0128/E-0150**：字形度量 26.6 定点→float 换算 ×1/64
//!   （[`crate::font::GLYPH_METRICS_SCALE`]）。
//! - **E-0111**：码点解析 FUN_6f0d8780 返回码族（0=|c 色/1=|r 复位/2=行断）——
//!   本模块**不实现**（返回码族在案、渲染侧装配面未开），文本按字面字符处理。
//!
//! 重建侧形态（E-0217「栅格消费接口定案」：缓存键/advance float/FreeType 后端三项
//! 直接对合；[`freetype`] crate =0.7.2〔sys 0.20.1 源码编 FreeType 2.13.2〕，
//! 版本钉死见 crates/war3/Cargo.toml——栅格位图逐像素随上游版本变）。
//!
//! ## 未决（不实现/接口留白，补证走「查库→投 job→登记」循环）
//! 1. FUN_6f7c1980/6f7c1ac0 体（FreeType 包装层参数面，E-0217 未决②）——load/render
//!    旗标（hinting 等）未证，本模块取 FT2 公开默认 `FT_LOAD_RENDER`。
//! 2. FUN_6f0da870 体中段（字形 quad UV/颜色装配，E-0217 未决①）——目的矩形取
//!    FT2 公开语义（bitmap_left/bitmap_top/宽/行），Y 轴按基线向上直录；全局分辨率
//!    缩放（行高/(this+0x44)+0x1b0 修正）不实现。
//! 3. FUN_6f0d8e40（断点函数）未开——断行实现=贪心首超断（无空格偏好等断点规则）。
//!    **〔E-0224 事实④ 已闭合，2026-11-13 线E-1〕**：断点偏好=词首站回退+站后空白
//!    吞除+硬断优先（`crate::font::markup_walk` 产品化；本模块 `layout_line`
//!    仍为 E-0217 字面单行面、原样保留）。
//! 4. 行高 FUN_6f0d0310(this+0x1c 取负)/行进 this+0x6c+this+0x1c 语义未证——
//!    [`GlyphCache::layout_line`] 为单行接口，不含行高/行进。
//!    **〔E-0224 事实① 已闭合，2026-11-13 线E-1〕**：行高/行进/首行基线/总高=
//!    本模块 [`line_metrics`]（追加段）；`layout_line` 单行面原样保留。
//! 5. |c/|r/|n 码点解析（E-0111 FUN_6f0d8780 返回码族在案）不实现——见上。
//! 6. ~~缓存键 char 段为 16 位（E-0217 键形）：非 BMP 码点折入低 16 位（原版对非
//!    BMP 的处理不在案）~~ **〔E-0236⑦ 收口，2026-11-16〕**：`FUN_6f0d76d0` 键
//!    =`(size<<0x10)|(char&0xffff)`——**显式 `&0xffff`** 折叠（引擎走查为字节/
//!    DBCS 域 ≤0xFFFF，掩码=防御性），kern 对表同式 `char1<<16|char2`。本模块
//!    [`glyph_cache_key`] 与体逐位同式（非"打包巧合"）。
//! 7. ~~缺字（FT_Get_Char_Index=0 → .notdef）引擎侧行为未证——本模块按 FT2 默认
//!    渲染 .notdef~~ **〔E-0217⑦ 定谳，2026-12-10 FONT-EV 消费刀〕**：引擎侧
//!    `FUN_6f0e2b10` idx==0 直接返 0（站 0x6f0e2b4b）→ `FUN_6f0d9360` assert+
//!    返 0 → `FUN_6f0dd110` 记录析构+返 NULL → 调用方门控「节点==0 ∥ 节点+0x3c==0
//!    → 步进整段跳过」——**全链无 .notdef 替换、无回退字形，缺字字符在文本发射
//!    层完全消失**。本模块已按定谳改造：`render_glyph` 先查
//!    `FT_Get_Char_Index`（[`freetype`] FFI，`FUN_6f7c1980` 包装形），idx==0 返
//!    [`RasterError::MissingGlyph`]（不栅格化不插缓存）；`layout_line`/
//!    `layout_markup` 对缺字字符步进跳过。
//! 8. ~~TEXTBLOCK 垂直对齐位（bit3/5/4，E-0217 事实①）不在本面（仅水平三态）~~
//!    **〔E-0217⑧ 定谳闭，2026-12-10〕**：垂直对齐全链（解码→旗标翻译器→
//!    ctx 写方→`FUN_6f0db0c0` 三式消费站）已产品化于
//!    [`crate::font::textblock`] 追加段（E-0217⑧ 消费面；本模块单行面保持
//!    水平 [`Align`] 三态不变）。

use std::collections::HashMap;
use std::fmt;
use std::marker::PhantomData;

use freetype::freetype::{
    FT_Done_Face, FT_Done_FreeType, FT_Encoding_ as FT_Encoding, FT_Face, FT_Get_Char_Index,
    FT_Init_FreeType, FT_Library, FT_Load_Char, FT_New_Memory_Face,
    FT_Pixel_Mode_ as FT_Pixel_Mode, FT_Select_Charmap, FT_Set_Pixel_Sizes, FT_LOAD_RENDER,
};
use freetype::succeeded;

/// E-0217 事实③ 字形缓存键：`(size<<16)|char`（u32 打包；size=像素高 16 位、
/// char=码点低 16 位）。**E-0236⑦ 收口**：原体 `FUN_6f0d76d0` 即
/// `(size<<0x10)|(char&0xffff)`——非 BMP 码点显式掩码折低 16 位，本函数逐位同式。
pub fn glyph_cache_key(size: u16, ch: char) -> u32 {
    ((size as u32) << 16) | ((ch as u32) & 0xFFFF)
}

/// 栅格化错误（ASCII 诊断——控制台 GBK 纪律）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RasterError {
    /// FreeType 返回非 0 错误码（原码透传）。
    Freetype(i32),
    /// 渲染产出了非 8bit 灰度（FT_PIXEL_MODE_GRAY）位图。
    UnexpectedPixelMode(u8),
    /// 缺字：`FT_Get_Char_Index(face, ch)==0`（E-0217⑦ 四级闸链第①级
    /// `FUN_6f0e2b10` idx==0 站 0x6f0e2b4b 的结构化对应——引擎侧装载核返 0、
    /// 记录解析返 NULL、调用方步进整段跳过，**无 .notdef 替换无回退字形**）。
    /// 消费方（布局/发射）按「该字符不出 advance 不出 quad」跳过处理。
    MissingGlyph(char),
}

impl fmt::Display for RasterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RasterError::Freetype(code) => write!(f, "freetype error code {code}"),
            RasterError::UnexpectedPixelMode(mode) => {
                write!(
                    f,
                    "unexpected FT pixel mode {mode} (expected GRAY=2, 8-bit)"
                )
            }
            RasterError::MissingGlyph(ch) => write!(
                f,
                "missing glyph: charmap index 0 for U+{:04X} (E-0217 no .notdef)",
                *ch as u32
            ),
        }
    }
}

impl std::error::Error for RasterError {}

/// FreeType 库包装（E-0150 事实①：栅格化本体=FreeType 2；每进程一个 FT_Library）。
///
/// 非线程安全（raw 指针承载，`!Send`/`!Sync`）；face 须由本库创建并在库之前释放
/// （生命周期由 [`FontFace<'a>`] 绑定）。
pub struct FreetypeLibrary {
    lib: FT_Library,
}

impl FreetypeLibrary {
    /// `FT_Init_FreeType`。
    pub fn init() -> Result<Self, RasterError> {
        let mut lib: FT_Library = std::ptr::null_mut();
        // SAFETY: lib 为 FT_Library 出参槽（可写指针），FT_Init_FreeType 按出参写入。
        let err = unsafe { FT_Init_FreeType(&mut lib) };
        if !succeeded(err) {
            return Err(RasterError::Freetype(err));
        }
        Ok(Self { lib })
    }

    /// 从内存 TTF 字节建 face（E-0150 事实②装载链对合：Storm 整档读 → 内存 face →
    /// **FT_Select_Charmap(FT_ENCODING_UNICODE)**——FUN_6f0e1bd0@0x6f0e1c59）。
    ///
    /// `ttf_bytes` 所有权移入返回的 [`FontFace`]（FT_New_Memory_Face 不拷贝缓冲，
    /// 堆缓冲由 face 持有至 FT_Done_Face；`Vec<u8>` 移动不迁移堆缓冲，无自指）。
    pub fn new_memory_face(&self, ttf_bytes: Vec<u8>) -> Result<FontFace<'_>, RasterError> {
        let mut raw: FT_Face = std::ptr::null_mut();
        // SAFETY: bytes 存活期=返回的 FontFace（所有权转入）；raw 为出参槽。
        let err = unsafe {
            FT_New_Memory_Face(
                self.lib,
                ttf_bytes.as_ptr(),
                ttf_bytes.len() as std::os::raw::c_long,
                0,
                &mut raw,
            )
        };
        if !succeeded(err) {
            return Err(RasterError::Freetype(err));
        }
        // SAFETY: raw 为刚创建的有效 FT_Face；FT_Select_Charmap 只读枚举参数。
        let err = unsafe { FT_Select_Charmap(raw, FT_Encoding::FT_ENCODING_UNICODE) };
        if !succeeded(err) {
            // SAFETY: 失败路径回收 face，防泄漏。
            unsafe { FT_Done_Face(raw) };
            return Err(RasterError::Freetype(err));
        }
        Ok(FontFace {
            raw,
            bytes: ttf_bytes,
            _lib: PhantomData,
        })
    }
}

impl Drop for FreetypeLibrary {
    fn drop(&mut self) {
        // SAFETY: lib 由 FT_Init_FreeType 创建、字段私有、Drop 单次执行；
        // FontFace<'a> 借用本库，Drop 顺序保证 face 先于库释放（借用检查强制）。
        unsafe { FT_Done_FreeType(self.lib) };
    }
}

/// face 度量三件（E-0150 事实③：FUN_6f0e1200 直读 FT_Face 字段
/// units_per_EM/ascender/descender 做 em→像素缩放——字段单位=字体单位）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FaceMetrics {
    pub units_per_em: u16,
    pub ascender: i16,
    pub descender: i16,
}

/// 内存 face 包装（E-0150 事实②/事实③ FACEDATA 形态的重建侧：+0x20 句柄对应
/// raw FT_Face、+0x24 缓冲对应 `bytes`）。
pub struct FontFace<'a> {
    raw: FT_Face,
    /// FT_New_Memory_Face 的内存锚（FreeType 不拷贝；随本结构存活）。
    bytes: Vec<u8>,
    /// 库存活绑定（face 必须先于库释放）。
    _lib: PhantomData<&'a FreetypeLibrary>,
}

impl Drop for FontFace<'_> {
    fn drop(&mut self) {
        // SAFETY: raw 由 FT_New_Memory_Face 创建、Drop 单次；Drop::drop 先于字段
        // （bytes）释放执行。
        unsafe { FT_Done_Face(self.raw) };
    }
}

impl FontFace<'_> {
    /// face 度量三件（E-0150 事实③字段面）。
    pub fn metrics(&self) -> FaceMetrics {
        // SAFETY: raw 为有效 FT_Face；三字段为不可变标量字段。
        let rec = unsafe { &*self.raw };
        FaceMetrics {
            units_per_em: rec.units_per_EM,
            ascender: rec.ascender,
            descender: rec.descender,
        }
    }

    /// 底层 FT_Face 指针（供设备带/纹理上传消费方直取；调用方自负 FFI 安全——
    /// 不得在 cache 持有期间改变 size 状态后不重渲染）。
    pub fn raw(&self) -> FT_Face {
        self.raw
    }

    /// face 的源 TTF 字节（MPQ 抽取原档；FACEDATA +0x24 内存缓冲对应面）。
    pub fn ttf_bytes(&self) -> &[u8] {
        &self.bytes
    }
}

/// 一个缓存字形条目（E-0217 事实③：命中返回的度量面=advance float；位图=灰度 8bit）。
#[derive(Debug, Clone, PartialEq)]
pub struct GlyphEntry {
    /// 水平推进（26.6 定点 ×1/64 → float；E-0217 命中字段 node[7]、
    /// E-0128/E-0150 GLYPH_METRICS_SCALE）。
    pub advance: f32,
    /// 位图宽（像素）。
    pub width: u32,
    /// 位图行数（像素）。
    pub rows: u32,
    /// 左轴承（FT bitmap_left，基线坐标系像素）。
    pub bearing_x: i32,
    /// 上轴承（FT bitmap_top，基线上方为正——屏幕向 y 翻转属消费方未决②面）。
    pub bearing_y: i32,
    /// 灰度 8bit 位图（rows×width 行主序；FT pitch 已折平，负 pitch 的倒序流已转正）。
    pub bitmap: Vec<u8>,
}

/// 对齐三态（E-0217 事实②：执行器 this+0x68——0=左/1=中/2=右；TEXTBLOCK 壳
/// bit0/1/2→水平 0/1/2 同值域，事实①）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    /// 0=左。
    Left = 0,
    /// 1=中（宽×0.5 取负）。
    Center = 1,
    /// 2=右（−宽）。
    Right = 2,
}

impl Align {
    /// 行起点 x 偏移（E-0217 事实②对齐支：左 0/中 −宽×0.5/右 −宽）。
    pub fn start_x(self, line_width: f32) -> f32 {
        match self {
            Align::Left => 0.0,
            Align::Center => -line_width * 0.5,
            Align::Right => -line_width,
        }
    }
}

/// 行内一个放置字形（发射体 FUN_6f0da870(char*, len, &rect 基址, &x 偏移, &旗标)
/// 的行内子集产物：目的矩形+advance 派生笔位；quad UV/颜色装配=未决②不在本面）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlacedGlyph {
    /// 原字符。
    pub ch: char,
    /// 缓存键（=(size<<16)|char，E-0217 键形）。
    pub glyph_key: u32,
    /// 本字形 advance（像素；与缓存条目同值）。
    pub advance: f32,
    /// 笔位 x（行原点起算、未含对齐偏移；= 前序 advance 累计）。
    pub x: f32,
    /// 目的矩形左沿（= 笔位+左轴承，基线坐标系）。
    pub rect_x: f32,
    /// 目的矩形上沿（= 上轴承，基线上方为正）。
    pub rect_y_top: f32,
    /// 目的矩形宽（位图宽，像素）。
    pub width: u32,
    /// 目的矩形高（位图行数，像素）。
    pub rows: u32,
}

/// 一行布局产物（FUN_6f0d7e30 单行子集）。
#[derive(Debug, Clone, PartialEq)]
pub struct LineLayout {
    /// 行内字形四边形序（输入序）。
    pub quads: Vec<PlacedGlyph>,
    /// 行宽（= advance 累计；FUN_6f0d6e10 出宽 local_18 形）。
    pub width: f32,
    /// 对齐行起点 x 偏移（[`Align::start_x`] 产物；左 0/中 −宽×0.5/右 −宽）。
    pub start_x: f32,
    /// 本行消费的输入字节数（断行时 < text.len()；余文自 text[consumed_bytes..] 续行）。
    pub consumed_bytes: usize,
    /// 是否发生了最大宽断行（false=整串入行）。
    pub broke: bool,
}

/// 字形缓存（E-0217 事实③ FUN_6f0d76d0(size,char) 重建侧：键=(size<<16)|char、
/// 命中返 advance float 不重栅格、miss 渲染入缓存）。
///
/// 原版为 stpl 哈希×LRU×atlas（E-0150 事实④ 4 桶/上限 13/天际线放置）——本重建侧
/// 以 `HashMap` 承载同等键/值契约（容量与逐出策略属运行期性能面，不进契约）。
pub struct GlyphCache<'a> {
    face: FontFace<'a>,
    entries: HashMap<u32, GlyphEntry>,
    hits: u64,
    misses: u64,
    missing: u64,
}

impl<'a> GlyphCache<'a> {
    /// 以 face 建缓存（初始零条目）。
    pub fn new(face: FontFace<'a>) -> Self {
        Self {
            face,
            entries: HashMap::new(),
            hits: 0,
            misses: 0,
            missing: 0,
        }
    }

    /// 底层 face（度量/直取 FFI 面）。
    pub fn face(&self) -> &FontFace<'a> {
        &self.face
    }

    /// 缓存条目数。
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// 缓存是否为空。
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// 命中计数（运行期观测面；E-0217 未决⑤原版命中率不在案，此为重建侧自测面）。
    pub fn hits(&self) -> u64 {
        self.hits
    }

    /// 未命中计数。
    pub fn misses(&self) -> u64 {
        self.misses
    }

    /// 缺字计数（E-0217⑦ 消费刀：charmap 索引 0、未栅格化未插缓存的装载失败
    /// 次数——观测面，对合引擎侧 `FUN_6f0dd110` 返 NULL 路不计 LRU 插入）。
    pub fn missing(&self) -> u64 {
        self.missing
    }

    /// 字形索引查询（`FUN_6f7c1980`＝FT Get_Char_Index 包装形：face/charmap 空
    /// 门→0；重建侧由 freetype FFI 直查）。0=charmap 未命中（缺字，E-0217⑦）。
    pub fn char_index(&self, ch: char) -> u32 {
        // SAFETY: face 为有效 FT_Face（构造于 FreetypeLibrary）；FT_Get_Char_Index
        // 只读 face 的 charmap 域。
        unsafe { FT_Get_Char_Index(self.face.raw, ch as u32 as std::os::raw::c_ulong) }
    }

    /// 取字形：命中返 advance 同源条目（E-0217：命中 node[6]&2 → advance=node[7]，
    /// 不重栅格）；未命中按 FT2 渲染入缓存（栅格真身=FreeType 包装带，E-0217/E-0150）。
    pub fn get_or_render(&mut self, size: u16, ch: char) -> Result<&GlyphEntry, RasterError> {
        let key = glyph_cache_key(size, ch);
        if self.entries.contains_key(&key) {
            self.hits += 1;
            return Ok(self
                .entries
                .get(&key)
                .expect("contains_key 刚核过（键恒等）"));
        }
        self.misses += 1;
        let entry = self.render_glyph(size, ch)?;
        self.entries.insert(key, entry);
        Ok(self
            .entries
            .get(&key)
            .expect("条目刚插入即在缓存（键恒等）"))
    }

    /// miss 路径渲染（size 设定→FT_Load_Char(FT_LOAD_RENDER)→度量/位图取出）。
    ///
    /// **缺字门（E-0217⑦ 定谳，2026-12-10 消费刀）**：先查
    /// `FT_Get_Char_Index`（`FUN_6f7c1980` 包装形）——索引 0（charmap 未命中）
    /// 即返 [`RasterError::MissingGlyph`]，不栅格化不插缓存。对应引擎四级闸链
    /// 第①级 `FUN_6f0e2b10` idx==0 站 0x6f0e2b4b：`test/jne/xor/ret 0x10`
    /// （`*out=0` 预清）——后续级 `FUN_6f0d9360` assert+返 0、`FUN_6f0dd110`
    /// 记录析构+返 NULL 在重建侧同折为本 Err（缺字记录不存在于缓存带）。
    ///
    /// 尺寸设定取 FT2 公开语义 `FT_Set_Pixel_Sizes(0, size)`；引擎侧 em→像素缩放
    /// （FUN_6f0e1200）与本调用的精确对齐未证（未决①——load/render 旗标面）。
    fn render_glyph(&mut self, size: u16, ch: char) -> Result<GlyphEntry, RasterError> {
        if self.char_index(ch) == 0 {
            self.missing += 1;
            return Err(RasterError::MissingGlyph(ch));
        }
        let raw = self.face.raw;
        // SAFETY: raw 为有效 FT_Face；FT_Set_Pixel_Sizes 只改本 face 尺寸态。
        let err = unsafe { FT_Set_Pixel_Sizes(raw, 0, size as u32) };
        if !succeeded(err) {
            return Err(RasterError::Freetype(err));
        }
        // SAFETY: 同上；FT_LOAD_RENDER=默认旗标+渲染（8bit 灰度；未决①）。
        let err = unsafe {
            FT_Load_Char(
                raw,
                ch as u32 as std::os::raw::c_ulong,
                FT_LOAD_RENDER as i32,
            )
        };
        if !succeeded(err) {
            return Err(RasterError::Freetype(err));
        }
        // SAFETY: glyph 槽随 face 存活且 FT_Load_Char 刚写入；此后至字段拷出无 FT 调用。
        let slot = unsafe { &*(*raw).glyph };
        let bitmap = &slot.bitmap;
        let gray = FT_Pixel_Mode::FT_PIXEL_MODE_GRAY as u8;
        if bitmap.pixel_mode != gray {
            return Err(RasterError::UnexpectedPixelMode(bitmap.pixel_mode));
        }
        let rows = bitmap.rows as usize;
        let width = bitmap.width as usize;
        let mut pixels = Vec::new();
        if rows > 0 && width > 0 {
            pixels.resize(rows * width, 0u8);
            let pitch = bitmap.pitch as isize;
            for r in 0..rows {
                // 负 pitch=自底向上流（FT2 语义）：行 r（顶起算）位于
                // buffer + (rows-1-r)*|pitch|；折平为顶起行主序。
                let src_off = if pitch >= 0 {
                    r as isize * pitch
                } else {
                    (rows as isize - 1 - r as isize) * -pitch
                };
                // SAFETY: buffer 随位图存活；src_off 在 [0, rows*|pitch|) 界内、
                // 每行拷 width 字节不越位图缓冲。
                let src = unsafe { bitmap.buffer.offset(src_off) };
                let dst = &mut pixels[r * width..(r + 1) * width];
                unsafe { std::ptr::copy_nonoverlapping(src, dst.as_mut_ptr(), width) };
            }
        }
        Ok(GlyphEntry {
            // 26.6 定点 ×1/64 → float（E-0128/E-0150 GLYPH_METRICS_SCALE）。
            advance: slot.metrics.horiAdvance as f32 / 64.0,
            width: bitmap.width,
            rows: bitmap.rows,
            bearing_x: slot.bitmap_left,
            bearing_y: slot.bitmap_top,
            bitmap: pixels,
        })
    }

    /// 单行布局（FUN_6f0d7e30 语义子集）：逐字符 advance 累计推进、最大宽断行
    /// （FUN_6f0d6e10 形——贪心首超断，断点偏好未决③）、对齐三态
    /// （this+0x68：左/中 宽×0.5 取负/右 −宽）。
    ///
    /// - 至少放置一个字符（防零宽行死循环；首字符超宽仍放置后断行）。
    /// - 文本按字面字符处理（|c/|r/|n 解析=未决⑤不实现）。
    /// - 行高/行进（未决④）不在单行面，由消费方驱动多行。
    /// - **缺字字符步进整段跳过（E-0217⑦ 定谳，2026-12-10 消费刀）**：
    ///   `FUN_6f0dd110` 返 NULL ∥ 记录+0x3c==0 → 该字符不出 advance 不出 quad
    ///   （测宽站 @0x6f0db730/0x6f0dba37 与发射体带站集 {0x6f0daa7f, 0x6f0dac0d,
    ///   0x6f0db727, 0x6f0dba2e} 全同形 je 跳过）；`consumed_bytes` 对跳过字符
    ///   仍前进＝产品工程面选择（引擎侧无对应字段，沿留注记见任务记录）。
    pub fn layout_line(
        &mut self,
        text: &str,
        font_size: u16,
        max_width: f32,
        align: Align,
    ) -> Result<LineLayout, RasterError> {
        let mut quads = Vec::new();
        let mut pen = 0.0f32;
        let mut consumed_bytes = 0usize;
        let mut broke = false;
        for ch in text.chars() {
            let entry = match self.get_or_render(font_size, ch) {
                Ok(entry) => entry,
                Err(RasterError::MissingGlyph(_)) => {
                    // E-0217⑦ 门控：缺字字符整段跳过——不推笔位、不产 quad。
                    consumed_bytes += ch.len_utf8();
                    continue;
                }
                Err(e) => return Err(e),
            };
            let advance = entry.advance;
            if !quads.is_empty() && pen + advance > max_width {
                broke = true;
                break;
            }
            quads.push(PlacedGlyph {
                ch,
                glyph_key: glyph_cache_key(font_size, ch),
                advance,
                x: pen,
                rect_x: pen + entry.bearing_x as f32,
                rect_y_top: entry.bearing_y as f32,
                width: entry.width,
                rows: entry.rows,
            });
            pen += advance;
            consumed_bytes += ch.len_utf8();
        }
        Ok(LineLayout {
            quads,
            width: pen,
            start_x: align.start_x(pen),
            consumed_bytes,
            broke,
        })
    }

    // ─────────────────────────
    // E-0111 markup 感知行布局（追加段，2026-11-13 P1 前端实装班续班·线二消费刀）
    // ─────────────────────────

    /// markup 感知行布局（E-0111 事实①②逐码点解析产品化；2026-11-13 线二消费刀）。
    ///
    /// 输入 `(text, font_flags, 对齐, 宽度, base_color)` → 产行序，行内字形带
    /// 目的矩形+字形键+顶点色。解析与行规则状态机=单次转录在
    /// [`crate::font::markup_walk`]（无门，与默认档发射面 render::frameui 共用）；
    /// 本方法只注入度量源（真栅格 advance，E-0217 事实③缓存）并把行回填成
    /// 完整目的矩形（bearing 经缓存条目——全为命中，不重栅格）。
    ///
    /// - 顶点色=`|cRRGGBB` 值（[`crate::font::unpack_markup_color`]；alpha 位
    ///   语义两层并立：解析层恒 0xff 无重放=E-0111 增补未决 a 收口；**发射层
    ///   alpha 恒基色 ctx+0x2f**=E-0224 事实③ 精化——`markup_walk` 已按发射
    ///   层实装，本方法行产物同源）。
    /// - 既有 [`GlyphCache::layout_line`] 零改动（字面文本单行面，继续可用）；
    ///   无 markup 文本经本方法与 `layout_line` 行宽逐字同值（测试对拍）。
    /// - 模块头未决⑤（"|c/|r/|n 解析不实现"）由本追加段收窄为已产品化；
    ///   行高 FUN_6f0d0310/行进 this+0x6c+0x1c（未决④）原「仍沿留」口径由
    ///   **E-0224 事实①〔问③〕闭合**（2026-11-13 线E-1：等价形四件=本模块
    ///   [`line_metrics`] 追加段；本方法仍产结构化行序不排 y——行进消费方
    ///   经 [`line_metrics`]/`markup_line_height` 取缺省）。
    pub fn layout_markup(
        &mut self,
        text: &str,
        font_size: u16,
        max_width: f32,
        align: crate::font::MarkupAlign,
        font_flags: u32,
        base_color: [f32; 4],
    ) -> Result<Vec<MarkupLine>, RasterError> {
        let mut err: Option<RasterError> = None;
        let mut raw_rows: Vec<Vec<crate::font::MarkupRowChar>> = Vec::new();
        let mut raw_widths: Vec<f32> = Vec::new();
        {
            let mut advance_of = |ch: char| -> f32 {
                match self.get_or_render(font_size, ch) {
                    Ok(entry) => entry.advance,
                    // E-0217⑦ 门控：缺字字符零宽（不走查不计数——markup_walk
                    // 的字符流承载形；回填段按缺字过滤不产 quad）。
                    Err(RasterError::MissingGlyph(_)) => 0.0,
                    Err(e) => {
                        if err.is_none() {
                            err = Some(e);
                        }
                        0.0
                    }
                }
            };
            let mut on_row = |row: &crate::font::MarkupRow| {
                // kern 对差值已由 markup_walk 内联施加（E-0234⑦ kern 感知刀）。
                raw_rows.push(row.chars.clone());
                raw_widths.push(row.width);
            };
            crate::font::markup_walk(
                text,
                font_flags,
                base_color,
                max_width,
                &mut advance_of,
                &mut on_row,
            );
        }
        if let Some(e) = err {
            return Err(e);
        }
        let mut lines = Vec::with_capacity(raw_rows.len());
        for (chars, width) in raw_rows.iter().zip(&raw_widths) {
            let mut quads = Vec::with_capacity(chars.len());
            for rc in chars {
                // 回填目的矩形：条目已在走查时入缓存（全命中，不重栅格）；
                // x/advance 取走查累计（与度量源同值）。
                // E-0217⑦ 门控：缺字字符不产 quad（走查已零宽——行宽不受影响，
                // 该字符在发射层完全消失，与门控站「不出 advance 不出 quad」同形）。
                let entry = match self.get_or_render(font_size, rc.ch) {
                    Ok(entry) => entry,
                    Err(RasterError::MissingGlyph(_)) => continue,
                    Err(e) => return Err(e),
                };
                quads.push(PlacedGlyphColored {
                    glyph: PlacedGlyph {
                        ch: rc.ch,
                        glyph_key: glyph_cache_key(font_size, rc.ch),
                        advance: rc.advance,
                        x: rc.x,
                        rect_x: rc.x + entry.bearing_x as f32,
                        rect_y_top: entry.bearing_y as f32,
                        width: entry.width,
                        rows: entry.rows,
                    },
                    color: rc.color,
                });
            }
            lines.push(MarkupLine {
                quads,
                width: *width,
                start_x: align.start_x(*width),
            });
        }
        Ok(lines)
    }
}

/// 一个带顶点色的放置字形（E-0111 染色语义×E-0217 放置形的合成产物；
/// 目的矩形=行原点+笔位+轴承，基线坐标系同 [`PlacedGlyph`]）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlacedGlyphColored {
    /// 放置字形（目的矩形/字形键/advance）。
    pub glyph: PlacedGlyph,
    /// 顶点色 `[r,g,b,a]` 0..1（两层并立：解析层 alpha 恒 ff 无重放=E-0111；
    /// **发射层 alpha 恒基色 ctx+0x2f**=E-0224 事实③——`markup_walk` 已按
    /// 发射层实装〔基色 alpha=1.0 时两层同值〕；|r 复位=基色入参）。
    pub color: [f32; 4],
}

/// 一行 markup 布局产物（E-0111 事实①②：显式/宽度断行后的发射行；行内
/// 字形序带顶点色，行基色重启已应用；断行=E-0224 事实④ 升级面）。行进值
/// 不在本面——消费方按结构化行序排 y，缺省行进取 [`line_metrics`]（E-0224
/// 事实①〔问③〕闭合，原「未取证沿留」口径收口）。
#[derive(Debug, Clone, PartialEq)]
pub struct MarkupLine {
    /// 行内带色字形序（输入序）。
    pub quads: Vec<PlacedGlyphColored>,
    /// 行宽（=advance 累计）。
    pub width: f32,
    /// 对齐行起点 x 偏移（[`crate::font::MarkupAlign::start_x`] 产物）。
    pub start_x: f32,
}

// ─────────────────────────
// E-0224 事实① 行高/行进度量（追加段，2026-11-13 主菜单视觉闭合班·线E-1 消费刀，
// 纯消费零新取证）：E-0217 未决④/P1 线二沿留「行高/行进未取证」由
// docs/evidence/e0224.md 事实①闭合——FUN_6f0d0310 双模原语（ECX 非零恒等/
// 零则 ×DAT_6fbbd358 半元舍入）+FUN_6f0da630 写站 + FUN_6f0d7e30 行进带 +
// FUN_6f0db0c0 总高，重建侧等价形四件（行高/行距/首行基线/总高）。
// ─────────────────────────

/// 行高度量四件（E-0224 事实① 重建侧等价形）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineMetrics {
    /// 行高 `ctx+0x1c = max(ctx+0x18, 2.0/DAT_6fbbd358)`（FUN_6f0da630 写站；
    /// `ctx+0x18`=帧高链值——槽66 FUN_6f0999d0 形，FIXEDSIZE 时改面像素高/
    /// 缩放〔FUN_6f0cf000 等价值，由调用方入参承载〕）。
    pub line_height: f32,
    /// 行距 `ctx+0x6c`（FUN_6f0da630 param_9＝FUN_6f17f6e0→FUN_6f0cece0
    /// 第 5 参——**槽66 路径恒 0**）。
    pub line_spacing: f32,
    /// 行进（FUN_6f0d7e30 逐行 `y -= FUN_6f0d0310(ctx+0x6c + ctx+0x1c)`，
    /// 恒等域内＝行距+行高）。
    pub line_advance: f32,
    /// 首行基线（FUN_6f0d7e30 `y = FUN_6f0d0310(^(ctx+0x1c) XOR 0x80000000)`
    /// ＝−行高；引擎 y-up 原点=帧文本顶，屏幕 y-down 消费方取负）。
    pub first_baseline: f32,
}

/// 行高度量（E-0224 事实① 等价形：行高=max(帧高链值, 2.0/全局 Y 缩放)、行距 0、
/// 行进=行距+行高、首行基线=−行高）。
///
/// `frame_height`=帧高链值（槽66 FUN_6f0999d0 形解析结果；FIXEDSIZE 帧以
/// 面像素高/缩放等价值入参——引擎位 4 行高源切换）；`y_scale`=全局 Y 分辨率
/// 缩放因子（DAT_6fbbd358）。
pub fn line_metrics(frame_height: f32, y_scale: f32) -> LineMetrics {
    let line_height = crate::font::markup_line_height(frame_height, y_scale);
    LineMetrics {
        line_height,
        line_spacing: 0.0,
        line_advance: line_height,
        first_baseline: -line_height,
    }
}

impl LineMetrics {
    /// 总高（FUN_6f0db0c0：`(行−1)×ctx+0x6c + 行×ctx+0x1c` → ctx+0x84）。
    pub fn total_height(&self, lines: usize) -> f32 {
        if lines == 0 {
            0.0
        } else {
            (lines - 1) as f32 * self.line_spacing + lines as f32 * self.line_height
        }
    }
}

// ─────────────────────────
// E-0224① 字形图集打包器（追加段，2026-11-13 P1 续三班·线A 消费刀，纯消费零新
// 取证）：GlyphCache 位图 → atlas 页集（shelf/行打包）。发射侧消费见
// render::atlas::AtlasGlyphProvider（E-0224③ glyph_emit_slot 面）。
//
// **工程胶水声明（不冒充原版内部结构）**：原版 CGxFont 的位图管理/atlas 内部
// （GLYPHBITMAPDATA 节点布局、页组织、放置算法）**未取证**——E-0224 适用范围
// 明记「不含 CGxFont atlas 内部」；在案仅 E-0150 事实④「stpl 哈希×LRU×atlas
// （4 桶/上限 13/天际线放置）」存在性级 + E-0224③ GLYPHBITMAPDATA 节点四域
// {+0x48,+0x4c,+0x50,+0x54}/+0x40 读侧字段面。本结构只承载「页内子矩形供给
// UV 四域语义」这一重建侧接缝，放置算法取工程 shelf/行打包（非原版天际线），
// 页尺寸 256×256 对齐 E-0135 语料纹理惯例（幂次方、语料 BLP 常见 256 档）。
// ─────────────────────────

/// atlas 页像素数据（RGBA8 行主序顶行在前——`upload_rgba8_mips` 直接可传形；
/// mip0 单层：原版 mip 链证据面为 BLP 文件域〔E-0135〕，atlas 页运行期生成面
/// 未取证，工程取单层）。
///
/// 像素承载（工程胶水，非原版混合语义声明）：**coverage 四通道同值写**
/// （R=G=B=A=coverage）——E-0216 既有管线混合关闭（blend=None，S1 无混合
/// 语义取证），字形形状只能经 RGB 差异呈现（coverage×顶点色=真字形可见面）；
/// 原版混合语义取证后的承载形态归后续刀。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AtlasPage {
    /// 页宽（像素）。
    pub width: u32,
    /// 页高（像素）。
    pub height: u32,
    /// RGBA8 像素（width×height×4 字节）。
    pub pixels: Vec<u8>,
}

/// 页内一个字形放置记录（页内子矩形；行页坐标顶行在上）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AtlasPlacement {
    /// 页下标（`pages()` 序）。
    pub page: u32,
    /// 子矩形左沿（页内像素）。
    pub x: u32,
    /// 子矩形上沿（页内像素）。
    pub y: u32,
    /// 子矩形宽（像素）。
    pub width: u32,
    /// 子矩形高（像素）。
    pub height: u32,
}

/// shelf/行打包状态（单页：当前 shelf 基 y、shelf 内游标 x、当前 shelf 高）。
#[derive(Debug, Clone, Copy, Default)]
struct Shelf {
    next_y: u32,
    cursor_x: u32,
    shelf_h: u32,
}

/// 字形图集（E-0224① UV 四域语义的重建侧供给：GlyphCache 灰度位图 → 页集
/// shelf 打包；键=缓存键 `(size<<16)|char`，与 [`GlyphCache`] 同键形）。
///
/// 不变量：**已放置字形永不移动**（追加式 shelf；命中不重打包）——页下标/
/// 页内子矩形经一次放置即稳定，供跨帧纹理下标引用（`render::atlas` 面）。
#[derive(Debug, Clone, Default)]
pub struct GlyphAtlas {
    pages: Vec<AtlasPage>,
    placements: HashMap<u32, AtlasPlacement>,
    shelves: Vec<Shelf>,
    /// 页独占标记（`true`=超页/贴边字形的独占页，不参与 shelf 共享——共享
    /// 路径取末页放置，独占页若被复用会在 (0,0) 与独占字形重叠）。
    page_dedicated: Vec<bool>,
    page_size: u32,
}

/// shelf 间距（像素；工程选择：相邻字形 1px 分隔，配合子矩形 UV 精确边沿
/// ——最近邻采样下抗渗色；原版间距面未取证＝胶水声明内）。
const ATLAS_PADDING: u32 = 1;

impl GlyphAtlas {
    /// 空图集（页尺寸=目标页边长；E-0135 语料惯例 256 幂次方档为缺省推荐值，
    /// 由调用方传入）。
    pub fn new(page_size: u32) -> Self {
        Self {
            pages: Vec::new(),
            placements: HashMap::new(),
            shelves: Vec::new(),
            page_dedicated: Vec::new(),
            page_size,
        }
    }

    /// 页尺寸（边长）。
    pub fn page_size(&self) -> u32 {
        self.page_size
    }

    /// 页集（RGBA8 载荷；下标=放置记录 `page` 段）。
    pub fn pages(&self) -> &[AtlasPage] {
        &self.pages
    }

    /// 已放置字形数。
    pub fn len(&self) -> usize {
        self.placements.len()
    }

    /// 是否为空。
    pub fn is_empty(&self) -> bool {
        self.placements.is_empty()
    }

    /// 查放置（命中不重打包的读面；返回 `(页下标, 页内子矩形)`）。
    pub fn placement(&self, key: u32) -> Option<AtlasPlacement> {
        self.placements.get(&key).copied()
    }

    /// 确保字形入图集：缓存命中（[`GlyphCache::get_or_render`] 命中不重栅格）
    /// →图集命中不重打包；miss 路径栅格+shelf 追加放置。栅格失败原样上抛。
    ///
    /// 超页/贴边字形（`w>页边` 或 `h+间距>页边`——见 [`GlyphAtlas::place`]
    /// 边界注记）工程回退=独占页（边长=字形宽高取整到 2 的幂；FRIZQT 菜单
    /// 字号 ≤32px 远小于 256 页，正常路径不触发）。
    pub fn ensure_glyph(
        &mut self,
        cache: &mut GlyphCache<'_>,
        size: u16,
        ch: char,
    ) -> Result<AtlasPlacement, RasterError> {
        self.ensure_glyph_keyed(glyph_cache_key(size, ch), cache, size, ch)
    }

    /// 同 [`Self::ensure_glyph`]，放置记录按调用方给的 `key` 登记（多 face 共享图集：
    /// 键带面标记——`AtlasGlyphProvider` 的 CJK 路由；命中判定制同 `ensure_glyph`）。
    pub fn ensure_glyph_keyed(
        &mut self,
        key: u32,
        cache: &mut GlyphCache<'_>,
        size: u16,
        ch: char,
    ) -> Result<AtlasPlacement, RasterError> {
        if let Some(p) = self.placements.get(&key) {
            return Ok(*p); // 图集命中：不重打包、不重栅格。
        }
        let entry = cache.get_or_render(size, ch)?;
        // 空位图（空白字符 width/rows=0）仍占 1×1 放置位（UV 有界），不搬运。
        let placement = self.place(entry.width.max(1), entry.rows.max(1));
        self.blit(&placement, &entry.bitmap, entry.width, entry.rows);
        self.placements.insert(key, placement);
        Ok(placement)
    }

    /// shelf 放置（追加式；页满开新页，超页/贴边字形开独占页）。
    ///
    /// 边界（2026-11-15 字体度量刀）：`h+间距>页边`（含 `h==页边`）时
    /// shelf 垂直判 `next_y+h+pad<=页边` 恒假——旧形在此**无限开页**；与
    /// `w>页边` 一并归入独占页回退。`w==页边` 不越界（关行后 x=0 全宽落位），
    /// 维持共享路径。
    fn place(&mut self, w: u32, h: u32) -> AtlasPlacement {
        let page_size = self.page_size;
        if w > page_size || h + ATLAS_PADDING > page_size {
            // 独占页（工程回退；边长取 2 的幂上取——E-0135 幂次方惯例承载）。
            let side = (w.max(h)).next_power_of_two();
            let idx = self.pages.len() as u32;
            self.pages.push(AtlasPage {
                width: side,
                height: side,
                pixels: vec![0u8; (side * side * 4) as usize],
            });
            self.shelves.push(Shelf::default());
            self.page_dedicated.push(true);
            return AtlasPlacement {
                page: idx,
                x: 0,
                y: 0,
                width: w,
                height: h,
            };
        }
        // 常规 shelf：游标越界关行（y+=行高、游标归零、行高清零）；行基越界
        // 开新页。pad 计入占位（子矩形本身不含 pad）。末页为独占页时新开
        // 共享页（独占页不参与 shelf 共享——见 page_dedicated 注记）。
        if self.pages.is_empty() || *self.page_dedicated.last().unwrap() {
            self.push_page(page_size);
        }
        let mut idx = (self.pages.len() - 1) as u32;
        loop {
            let shelf = &mut self.shelves[idx as usize];
            let need = w + ATLAS_PADDING;
            if shelf.cursor_x + need > page_size {
                // 关行。
                shelf.next_y += shelf.shelf_h + ATLAS_PADDING;
                shelf.cursor_x = 0;
                shelf.shelf_h = 0;
            }
            if shelf.next_y + h + ATLAS_PADDING <= page_size {
                let p = AtlasPlacement {
                    page: idx,
                    x: shelf.cursor_x,
                    y: shelf.next_y,
                    width: w,
                    height: h,
                };
                let shelf = &mut self.shelves[idx as usize];
                shelf.cursor_x += need;
                shelf.shelf_h = shelf.shelf_h.max(h);
                return p;
            }
            // 页满：开新页再试。
            idx = self.push_page(page_size);
        }
    }

    /// 开新页（返回新页下标；共享页——独占页由 [`GlyphAtlas::place`] 边界
    /// 分支内联推送）。
    fn push_page(&mut self, page_size: u32) -> u32 {
        self.pages.push(AtlasPage {
            width: page_size,
            height: page_size,
            pixels: vec![0u8; (page_size * page_size * 4) as usize],
        });
        self.shelves.push(Shelf::default());
        self.page_dedicated.push(false);
        (self.pages.len() - 1) as u32
    }

    /// 灰度位图搬入页子矩形（coverage 四通道同值写——像素承载声明见
    /// [`AtlasPage`]；空位图无搬运）。
    fn blit(&mut self, p: &AtlasPlacement, bitmap: &[u8], w: u32, h: u32) {
        if w == 0 || h == 0 {
            return;
        }
        let page = &mut self.pages[p.page as usize];
        let stride = page.width * 4;
        for row in 0..h {
            let src = &bitmap[(row * w) as usize..(row * w + w) as usize];
            let dst_y = p.y + row;
            for col in 0..w {
                let cov = src[col as usize];
                let off = (dst_y * stride + (p.x + col) * 4) as usize;
                let px = &mut page.pixels[off..off + 4];
                px[0] = cov;
                px[1] = cov;
                px[2] = cov;
                px[3] = cov;
            }
        }
    }
}
