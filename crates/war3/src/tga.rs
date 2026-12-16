//! TGA 解码（E-0046 消费·纹理面收尾刀：`FUN_6f6f0260` TGA 分支 + 后缀表）。
//!
//! 体级证据（`evidence/summaries/e0046-loader.txt`，全部只读消费）：
//! - **后缀表 `0x6fa53854`**=`".tga\0.blp\0"`——名字解析 `FUN_6f6f0640` 拼后缀
//!   逐一尝试，`.tga` 先查（bVar10 分支）、`.blp` 后查（bVar11 分支）；
//! - **头字段**（`local_44/42/40/3f`）：width=u16LE@12、height=u16LE@14、
//!   bpp=u8@16（`local_40`，`==0x18`（24）触发 `FUN_6f0549c0(0)` 特判）、
//!   descriptor=u8@17（`local_3f`，`bit5`→`local_640=desc>>5&1` 行序旗）；
//! - **行序翻转**：bit5==0（自底向上）→ 目的行=`height−1−row`；bit5==1 →
//!   原序（`puVar8==puVar9` 直通）；
//! - **拷贝环**：源 4 字节/像素步进（`puVar7+=4`），目的 BGRA 逐字节恒等
//!   （`src[0..4]→dst[0..4]`）——24bpp 先经 `FUN_6f0549c0(0)` 就地扩展成
//!   4 字节/像素再进同一拷贝环。
//!
//! **未证面（不实现不猜，登记沿留；2026-12-16 更新——装载核已落，见下节）**：
//! - ~~`FUN_6f0549c0` 转换体逐字节未逐~~ → 已由 E-0046 增补一体级闭合
//!   （α=0xFF 真身 `C6 07 FF` @0x6f054986，本文件引擎装载核段逐体转录）；
//! - ~~引擎读链 `FUN_6f055090/6f054f60/6f054ed0` 未逐~~ → 已由增补二–四闭合
//!   （头解析宿主/分发器/getter；像素区起点=FUN_6f0551e0 计算器）；
//! - RLE（imgtype 9/10）/色映射（cmtype≠0）/16bpp/灰度路径：**对 `decode`
//!   （FUN_6f6f0260 转录面）维持结构化拒绝不变**；引擎三路径全有实现
//!   （增补二定谳「产品侧结构化拒绝＝产品选择非引擎缺席」），引擎链转录见
//!   下节 `TgaContext`/`decode_engine`。
//!
//! ## 引擎装载核段（2026-12-16 TGA-FULL-W 消费·E-0046 增补一–五）
//!
//! 链形＝WorldEdit 族带 `FUN_6f6f0260` 的同链（头解析→分发器→装载体→getter，
//! 站 0x6f6f0352/0x6f6f0364/0x6f6f039a/0x6f6f03cc）＋旗形取渲染装载驱动
//! `FUN_6f195b50` 旗 3 形（位 0 扩容｜位 1 色映射后处理，字节钉 `6A 03`
//! @0x6f195ba4）。各装载器分别服务哪些资产＝沿留（不替调用方切换装载器）。
//! 逐体站址钉值与产品侧承载（P1–P6）见任务记录
//! `.zcode/plans/tga-full-w-20261216.md` 证据契约表。
//!
//! **32/伪8 承载裁决（2026-12-16 TGA-DECODE-ADJ-EV 消费裁决窗）**：装载体
//! 调用加 `bpp==0x18` 门（`FUN_6f6f0260` 反编译 `if (local_40 == '\x18')
//! FUN_6f0549c0(0)` 在档 raw job-9egq＋`FUN_6f195b50` census 无装载体站）——
//! 32/α8 源 α 链级保留＝与 [`decode`] 同真形；TGA-FULL-W 勘误候选①对
//! `decode()` 面=不成立（裁撤）、对 `decode_engine` 面=成立（本门修正）。
//! 自证门 `FUN_6f055a20` 全形两面同步落码（R130 32bpp·R131 补全 24bpp）：
//! 32bpp 唯一放行形=α8；24bpp 唯一放行形=α0＋矛盾归一形 α8（头解析
//! 0x8720012e 报告＋清声明·引擎非致命）；α∈{1..7} 两 bpp 同拒 0xf720007d。
//!
//! 语料存量（2026-11-16 普查，(listfile) 计数）：war3.mpq 319 名（档案实存
//! 异写，本机直取未通——消费注记在 e0046.md）；War3x.mpq 64 名
//! （PathTextures 族，真档锚两件在册）；War3Patch.mpq 0 名。
//!
//! 输出域=BGRA 字节序（与 E-0112 行变换 `FUN_6f0eb9b0` 的上传输入域同形；
//! RGBA8 转换归消费方 [`crate::render::texture::bgra_to_rgba`]）。

/// 解码产物（BGRA 8bit/通道，`w×h×4` 行主序、行序已按 descriptor bit5 归一
/// 为自顶向下——引擎拷贝环出口同域）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TgaImage {
    pub width: u16,
    pub height: u16,
    /// BGRA 字节（长度=width×height×4）。
    pub bgra: Vec<u8>,
}

/// 解码错误（每变体锚定证据面；结构化拒绝=未证路径不猜）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TgaError {
    /// 头部不足 18 字节（标准 TGA 头布局下界）。
    HeaderTooShort { len: usize },
    /// 色映射路径（cmtype≠0）零证据=结构化拒绝。
    ColorMapUnsupported { color_map_type: u8 },
    /// 非未压缩真彩（imgtype≠2）——RLE/灰度等零证据=结构化拒绝
    /// （引擎拷贝环按线性 `w×h×4` 读，仅 type 2 相容）。
    ImageTypeUnsupported { image_type: u8 },
    /// 非 24/32bpp（引擎仅 24bpp 特判+4 字节拷贝环两形；16bpp 打包位布局
    /// 零证据=E-0046 未决沿留同域）。
    BitsPerPixelUnsupported { bits: u8 },
    /// 装载前格式自证败（引擎 `FUN_6f055a20` 同门·0xf720007d；分发器返 0 →
    /// `FUN_6f6f0260` 无输出＝反编译 `iVar5` 门）：32bpp 唯一放行形=α 深度
    /// 声明 8（bpp−α==0x18）；`alpha_depth`=descriptor 低 4 位。
    FormatSelfCheckFailed { bits: u8, alpha_depth: u8 },
    /// 零尺寸（`w×h×4` 分配面退化；语料零样本=结构化拒绝）。
    ZeroSize,
    /// 像素区截断（`18+idlen+w×h×bytes` 越文件尾）。
    PixelDataOverrun { need: usize, have: usize },
}

impl TgaError {
    /// 失败原因短述（审计面；沿 `InstantiateError::reason` 惯例）。
    pub fn reason(&self) -> &'static str {
        match self {
            TgaError::HeaderTooShort { .. } => "头部不足 18 字节",
            TgaError::ColorMapUnsupported { .. } => "色映射路径零证据（结构化拒绝）",
            TgaError::ImageTypeUnsupported { .. } => "非未压缩真彩 type2（结构化拒绝）",
            TgaError::BitsPerPixelUnsupported { .. } => "非 24/32bpp（结构化拒绝）",
            TgaError::FormatSelfCheckFailed { .. } => "装载前格式自证败（32bpp 须声明 α 深度 8）",
            TgaError::ZeroSize => "零尺寸",
            TgaError::PixelDataOverrun { .. } => "像素区截断",
        }
    }
}

/// 解码未压缩真彩 TGA（imgtype==2、24bpp／32bpp·α 深度声明 8；行序按
/// descriptor bit5 归一）。
///
/// 转录 `FUN_6f6f0260` TGA 分支体序：头字段读→bpp 特判门→拷贝环（4 字节/
/// 像素、BGRA 恒等、bit5 行序翻转）。尾部附加字节（26 字节 TGA 2.0 footer
/// 等）按引擎面忽略——拷贝环只消费 `w×h×bytes`。
///
/// **32/伪8 承载真形（TGA-DECODE-ADJ-EV 裁决·2026-12-16）**：反编译字节级
/// `if (local_40 == '\x18') FUN_6f0549c0(0)`（e0046-loader 在档 raw job-9egq）
/// ＝装载体仅 bpp==24 调用——32bpp 不进装载体，FUN_6f055540 剥离链不可达，
/// 拷贝环 `dst[3]=src[3]`＝**源 α 保留**（TGA-FULL-W 勘误候选①对 decode()
/// 面=不成立）。自证门 `FUN_6f055a20`（增补二·分发臂 [2]/[4] 入口，与旗无
/// 关）bpp−(desc 低 4 位)==0x18：32bpp 唯一放行形=α8；24bpp 唯一放行形=α0
/// ＋矛盾归一形 α8（FUN_6f055090 尾段 0x8720012e 报告＋清声明后装载·引擎非
/// 致命）；α∈{1..7} 两 bpp 同拒（0xf720007d→分发器返 0→无输出·R131 自证门
/// 收口落码）。
pub fn decode(data: &[u8]) -> Result<TgaImage, TgaError> {
    if data.len() < 18 {
        return Err(TgaError::HeaderTooShort { len: data.len() });
    }
    let color_map_type = data[1];
    if color_map_type != 0 {
        return Err(TgaError::ColorMapUnsupported { color_map_type });
    }
    let image_type = data[2];
    if image_type != 2 {
        return Err(TgaError::ImageTypeUnsupported { image_type });
    }
    let id_len = data[0] as usize;
    let width = u16::from_le_bytes([data[12], data[13]]);
    let height = u16::from_le_bytes([data[14], data[15]]);
    let bits = data[16];
    let descriptor = data[17];
    if width == 0 || height == 0 {
        return Err(TgaError::ZeroSize);
    }
    let bytes_per_pixel = match bits {
        24 => 3usize,
        32 => 4usize,
        _ => return Err(TgaError::BitsPerPixelUnsupported { bits }),
    };
    // 自证门全形（FUN_6f055a20·增补二）：bpp−α==0x18 才放行；败=Storm!465
    // 报错→分发器返 0→FUN_6f6f0260 无输出（反编译 iVar5 门）。24bpp 低 4 位
    // ==8＝头解析矛盾归一形（FUN_6f055090 尾段 0x8720012e 报告＋清声明→按
    // α0 装载·引擎非致命报告）——decode() 无报告通道，按清声明后同形承载
    // （α=0xFF 输出与引擎一致）；其余 α∈{1..7} 与全部 32bpp 非 α8 形拒
    // （0xf720007d 同码·R131 自证门收口）。
    let alpha_depth = descriptor & 0xF;
    let effective_alpha = if bits == 24 && alpha_depth == 8 {
        0u8
    } else {
        alpha_depth
    };
    if bits as u32 - effective_alpha as u32 != 0x18 {
        return Err(TgaError::FormatSelfCheckFailed { bits, alpha_depth });
    }
    let (w, h) = (width as usize, height as usize);
    let src_len = w * h * bytes_per_pixel;
    let src_start = 18 + id_len;
    let have = data.len().saturating_sub(src_start);
    if have < src_len {
        return Err(TgaError::PixelDataOverrun {
            need: src_len,
            have,
        });
    }
    let src = &data[src_start..src_start + src_len];
    // bit5==0 → 自底向上：拷贝环目的行=height−1−row（E-0046 体）；bit5!=0
    // → 原序直通。行内字节序恒等（24bpp 扩展 α=0xFF 承载声明，模块头注记）。
    let flip = descriptor & 0x20 == 0;
    let mut bgra = vec![0u8; w * h * 4];
    for src_row in 0..h {
        let dst_row = if flip { h - 1 - src_row } else { src_row };
        let src_row_off = src_row * w * bytes_per_pixel;
        let dst_row_off = dst_row * w * 4;
        for x in 0..w {
            let s = src_row_off + x * bytes_per_pixel;
            let d = dst_row_off + x * 4;
            // 引擎拷贝环：dst[0..3]=src[0..3]（B,G,R 恒等）、dst[3]=α。
            bgra[d] = src[s];
            bgra[d + 1] = src[s + 1];
            bgra[d + 2] = src[s + 2];
            bgra[d + 3] = if bytes_per_pixel == 4 {
                src[s + 3]
            } else {
                0xFF
            };
        }
    }
    Ok(TgaImage {
        width,
        height,
        bgra,
    })
}

// ============================================================================
// 引擎装载核（E-0046 增补一–五消费·tga.cpp 图像装载上下文域）
// ============================================================================

/// 引擎报错码族（E-0046 增补四「域报错码族全谱」·14 码，可判别：码值＋短名）。
///
/// 任务书言 15、证据全谱登记 14 码（连续段 `0xf7200081` 零在档）——以证据档
/// 为准，0081 登记沿留不建模。`AlphaDepthZeroMismatch`/`HeadAlphaContradiction`
/// 两码为引擎非致命报告（Storm!465 报错后清声明继续装载），经
/// [`TgaContext::reports`] 记录、不作 Err 返回。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TgaEngineError {
    /// `0xf7200077` RLE 展开像素计数超 w×h（FUN_6f055220 溢出臂 @0x6f0552c3）。
    RlePixelOverflow,
    /// `0xf7200078` 格式码 0＝无图像数据（分发器码 0 臂 @0x6f054f97）。
    NoImageData,
    /// `0xf720007a` 格式码 3 黑白（分发器臂 @0x6f054fcc；码 11 RLE 解出后
    /// 同上下文二次装载同码——增补四注记）。
    BlackAndWhiteUnsupported,
    /// `0xf720007b` 格式码 4..8 TGA 保留（共同失败臂 0x6f05504f；格式码
    /// >0xB 越出 LUT 0x6f055078 落同臂）。
    ReservedImageType,
    /// `0xf720007c` 16bpp 专属拒绝（FUN_6f055a20 自证败·bpp==0x10 分派站）。
    BitsPerPixel16,
    /// `0xf720007d` 自证败非 16bpp 形（bpp−α≠0x18）；getter FUN_6f054ed0
    /// bpp≠0x20 复用同码。
    FormatSelfCheckFailed,
    /// `0xf720007e` 流未接入（分发器 `[this+0]`==0 门）。
    StreamNotAttached,
    /// `0xf720007f` 像素 buffer 空（FUN_6f054e90 校验/FUN_6f054ed0 getter
    /// 双体复用）。
    PixelBufferEmpty,
    /// `0xf7200080` 色映射类型 >1（FUN_6f055090 门·站 0x6f055102）。
    ColorMapTypeInvalid,
    /// `0xf7200082` α 深度非 0/8（FUN_6f055540，返 0）。
    AlphaDepthInvalid,
    /// `0xf7200083` 格式码 9..11 进像素装载体（FUN_6f0549c0 门·站 0x6f0549da）。
    CompressedCodeInLoadBody,
    /// `0xf7200084` 码 1/9 子格式门败（分发器 idx1 臂 `[this+9]`==1 门）。
    ColorMapTypeMismatch,
    /// `0x8720012d` α 声明 0 ∧ bpp≠24（FUN_6f055540·报错＋bpp−=8＋剥离
    /// 重排继续＝非致命报告；uc V2c 读数）。
    AlphaDepthZeroMismatch,
    /// `0x8720012e` bpp==24 ∧ α==8 矛盾头（FUN_6f055090 尾段·报错＋清声明
    /// 后继续＝非致命报告）。
    HeadAlphaContradiction,
    /// 源流截断（**产品侧结构化承载，非引擎 14 码族成员**：引擎经 Storm!269
    /// 返回值语义沿留不猜；RLE 源耗尽同形承载——引擎 memcpy 对块尾无界读，
    /// 语义未证）。`need`=所需字节、`have`=文件内可读字节。
    Truncated { need: usize, have: usize },
}

impl TgaEngineError {
    /// 引擎报错码值（`Truncated` 为产品侧承载＝None）。
    pub fn code(&self) -> Option<u32> {
        match self {
            TgaEngineError::RlePixelOverflow => Some(0xf720_0077),
            TgaEngineError::NoImageData => Some(0xf720_0078),
            TgaEngineError::BlackAndWhiteUnsupported => Some(0xf720_007a),
            TgaEngineError::ReservedImageType => Some(0xf720_007b),
            TgaEngineError::BitsPerPixel16 => Some(0xf720_007c),
            TgaEngineError::FormatSelfCheckFailed => Some(0xf720_007d),
            TgaEngineError::StreamNotAttached => Some(0xf720_007e),
            TgaEngineError::PixelBufferEmpty => Some(0xf720_007f),
            TgaEngineError::ColorMapTypeInvalid => Some(0xf720_0080),
            TgaEngineError::AlphaDepthInvalid => Some(0xf720_0082),
            TgaEngineError::CompressedCodeInLoadBody => Some(0xf720_0083),
            TgaEngineError::ColorMapTypeMismatch => Some(0xf720_0084),
            TgaEngineError::AlphaDepthZeroMismatch => Some(0x8720_012d),
            TgaEngineError::HeadAlphaContradiction => Some(0x8720_012e),
            TgaEngineError::Truncated { .. } => None,
        }
    }

    /// 失败原因短述（审计面；与 [`TgaError::reason`] 同惯例）。
    pub fn reason(&self) -> &'static str {
        match self {
            TgaEngineError::RlePixelOverflow => "RLE 展开像素计数超 w×h",
            TgaEngineError::NoImageData => "格式码 0＝无图像数据",
            TgaEngineError::BlackAndWhiteUnsupported => "格式码 3 黑白（结构化拒绝）",
            TgaEngineError::ReservedImageType => "格式码 4..8 TGA 保留",
            TgaEngineError::BitsPerPixel16 => "16bpp 专属拒绝",
            TgaEngineError::FormatSelfCheckFailed => "装载前格式自证败（bpp−α≠24）",
            TgaEngineError::StreamNotAttached => "流未接入",
            TgaEngineError::PixelBufferEmpty => "像素 buffer 空",
            TgaEngineError::ColorMapTypeInvalid => "色映射类型 >1",
            TgaEngineError::AlphaDepthInvalid => "α 深度非 0/8",
            TgaEngineError::CompressedCodeInLoadBody => "格式码 9..11 进像素装载体",
            TgaEngineError::ColorMapTypeMismatch => "码 1/9 色映射类型≠1 门败",
            TgaEngineError::AlphaDepthZeroMismatch => "α 声明 0 ∧ bpp≠24（非致命报告）",
            TgaEngineError::HeadAlphaContradiction => "bpp==24 ∧ α==8 矛盾头（非致命报告）",
            TgaEngineError::Truncated { .. } => "源流截断（产品侧承载）",
        }
    }
}

/// 色映射项字节宽＝`ceil(min(项深/3, 8)×3/8)`（FUN_6f055090 表装载站
/// @tga.cpp:0x51 与 FUN_6f0551e0 色映射段同式；0x55555556 有符号 ÷3）。
fn cmap_entry_bytes(depth: u32) -> usize {
    let units = (depth as usize / 3).min(8);
    (units * 3).div_ceil(8)
}

/// `ceil(bpp/8)`＝每像素字节数（装载体分配公式 sar3 站）。
fn bytes_per_pixel(bpp: u32) -> usize {
    (bpp as usize).div_ceil(8)
}

/// Storm 流替身（产品侧承载 P2·有界游标）：Storm!253/265/267/269/271/280
/// 语义沿留不猜；本游标只承载头 18 字节读（FUN_6f120724 站形）、id 段跳过、
/// 色映射表读、码 2 臂整块读、码 10 臂剩余读的偏移算术。
struct TgaStream<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> TgaStream<'a> {
    fn new(data: &'a [u8]) -> Self {
        TgaStream { data, pos: 0 }
    }

    fn read_exact(&mut self, n: usize) -> Result<&'a [u8], TgaEngineError> {
        let start = self.pos;
        let end = start + n;
        if end > self.data.len() {
            return Err(TgaEngineError::Truncated {
                need: end,
                have: self.data.len(),
            });
        }
        self.pos = end;
        Ok(&self.data[start..end])
    }

    /// 跳到绝对偏移（Storm!271 seek 候选；增补三勘正笔：两装载臂 seek 到
    /// FUN_6f0551e0 像素数据段起点）。
    fn seek(&mut self, abs: usize) -> Result<(), TgaEngineError> {
        if abs > self.data.len() {
            return Err(TgaEngineError::Truncated {
                need: abs,
                have: self.data.len(),
            });
        }
        self.pos = abs;
        Ok(())
    }

    /// 读至多 `n` 字节返回实际可读段（Storm!269 读原语替身；截断由调用方
    /// 判 need/have）。
    fn read(&mut self, n: usize) -> &'a [u8] {
        let end = (self.pos + n).min(self.data.len());
        let start = self.pos;
        self.pos = end;
        &self.data[start..end]
    }

    /// 读至流尾（码 10 臂压缩块承载；块长度=剩余流——Storm!265 tell 语义
    /// 沿留·门不承载 P3，任务记录未决①）。
    fn read_rest(&mut self) -> &'a [u8] {
        let start = self.pos;
        self.pos = self.data.len();
        &self.data[start..]
    }
}

/// 引擎 TGA 装载上下文（tga.cpp 域对象；字段=ctx 偏移镜像，E-0046 增补一–三）。
///
/// 头 18 字节自 `[ctx+0x8]` 起直通镜像（FUN_6f055090 域映射全表）；`reports`
/// 为 Storm!465 非致命报告码的引擎序记录（0x8720012d/0x8720012e 两码经此
/// 承载，不作 Err）。
#[derive(Debug, Clone, Default)]
pub struct TgaContext {
    /// Storm!465 非致命报告码记录（引擎顺序；0x8720012d/0x8720012e）。
    pub reports: Vec<u32>,
    /// `[ctx+0x00]` 流接入旗（Storm!267 接入站形）。
    pub stream_attached: bool,
    /// `[ctx+0x04]` 像素 buffer（引擎=分配指针；本转录=拥有 Vec）。
    pub pixel_buf: Vec<u8>,
    /// `[ctx+0x08]` id 段长度（头镜像 byte0）。
    pub id_len: u32,
    /// `[ctx+0x09]` 色映射类型（头镜像 byte1）。
    pub color_map_type: u32,
    /// `[ctx+0x0A]` 格式码＝imgtype 直通（头镜像 byte2；FUN_6f055220 完成尾
    /// `-=8`：10→2/11→3）。
    pub format_code: u32,
    /// `[ctx+0x0B]` 色映射首索引 origin（u16，头镜像 byte3..5）。
    pub cmap_origin: u16,
    /// `[ctx+0x0D]` 色映射表长（u16，头镜像 byte5..7）。
    pub cmap_len: u16,
    /// `[ctx+0x0F]` 色映射项深（头镜像 byte7）。
    pub cmap_depth: u32,
    /// `[ctx+0x14]` 宽（u16，头镜像 byte12..14）。
    pub width: u16,
    /// `[ctx+0x16]` 高（u16，头镜像 byte14..16）。
    pub height: u16,
    /// `[ctx+0x18]` bpp（头镜像 byte16）。
    pub bpp: u32,
    /// `[ctx+0x19]` descriptor（头镜像 byte17）。
    pub desc: u32,
    /// `[ctx+0x1C]` id 段块（FUN_6f055600 复位对象；内容读/跳过承载同游标
    /// 算术·Storm 读原语语义沿留）。
    pub id_block: Vec<u8>,
    /// `[ctx+0x3C]` 尺寸场（码 2 臂 `:=ceil(bpp/8)×h×w`；装载核尾段
    /// `:=w×h×4`＝下游消费步长）。
    pub size_field: u32,
    /// `[ctx+0x40]` 色映射表（装载站分配；展开核尾段清 0）。
    pub cmap_table: Vec<u8>,
}

impl TgaContext {
    /// 色映射装载旗位 1（位 0 扩容｜位 1 色映射后处理＝FUN_6f195b50 旗 3
    /// 字节钉 `6A 03` @0x6f195ba4；增补二旗语义闭合）。
    pub const FLAG_EXPAND_COLOR_MAP: u32 = 0x2;
    /// 位 0 扩容旗（装载臂 ebx=1 门·FUN_6f055340 站 0x6f055343）。
    pub const FLAG_ALPHA_SLOT: u32 = 0x1;

    /// `FUN_6f055090` 头解析宿主（123 条·增补三）：复位（FUN_6f054aa0 站
    /// 0x6f055096）→流接入（Storm!267 站 0x6f05509f）→18 字节头镜像→id 段
    /// （零长支 `[+0x1C]`=0；>0 分配 @tga.cpp:0x44→`[+0x1C]`）→色映射类型门
    /// （>1→0xf7200080 站 0x6f055102；==0→`[+0x40]`=0；==1→表装载四站
    /// @tga.cpp:0x51）→尾段矛盾头归一（bpp==24∧α==8→报错 0x8720012e＋清
    /// 声明）→返 1。
    fn head_parse(&mut self, stream: &mut TgaStream<'_>) -> Result<(), TgaEngineError> {
        *self = TgaContext::default(); // FUN_6f054aa0 复位语义（buffer/流/id 块/色映射表释放）
        self.stream_attached = true; // Storm!267 流接入站 0x6f05509f
        let head = stream.read_exact(18)?; // FUN_6f120724 读 18 字节三站
        self.id_len = head[0] as u32; // [+0x08]
        self.color_map_type = head[1] as u32; // [+0x09]
        self.format_code = head[2] as u32; // [+0x0A]
        self.cmap_origin = u16::from_le_bytes([head[3], head[4]]); // [+0x0B]
        self.cmap_len = u16::from_le_bytes([head[5], head[6]]); // [+0x0D]
        self.cmap_depth = head[7] as u32; // [+0x0F]
        self.width = u16::from_le_bytes([head[12], head[13]]); // [+0x14]
        self.height = u16::from_le_bytes([head[14], head[15]]); // [+0x16]
        self.bpp = head[16] as u32; // [+0x18]
        self.desc = head[17] as u32; // [+0x19]
                                     // id 段：零长支 [+0x1C]:=0；>0 分配 @tga.cpp:0x44→[+0x1C]（游标前进
                                     // id_len——内容读/跳过承载同游标算术，Storm 读原语语义沿留）。
        if self.id_len > 0 {
            let id = stream.read_exact(self.id_len as usize)?;
            self.id_block = id.to_vec();
        }
        // 色映射类型门。
        match self.color_map_type {
            0 => self.cmap_table.clear(), // [+0x40]=0
            1 => {
                // 表装载四站 @tga.cpp:0x51：项字节=ceil(min(项深/3,8)×3/8)×表长
                let need = cmap_entry_bytes(self.cmap_depth) * self.cmap_len as usize;
                let tbl = stream.read_exact(need)?;
                self.cmap_table = tbl.to_vec();
            }
            _ => return Err(TgaEngineError::ColorMapTypeInvalid), // 0xf7200080 站 0x6f055102
        }
        // 尾段矛盾头归一：bpp==24 ∧ desc 低4==8 → 报错 0x8720012e＋清声明→返 1。
        if self.bpp == 0x18 && self.desc & 0xF == 8 {
            self.reports.push(0x8720_012e);
            self.desc &= !0xF;
        }
        Ok(())
    }

    /// `FUN_6f0551e0` 像素数据段文件偏移计算器（25 条）：`0x12` 头＋id 段
    /// `[+0x8]`＋色映射段 `ceil(min([+0xF]/3,8)×3/8)×[+0xD]`（÷3 魔法数站
    /// 0x6f0551e3、min 钳站 0x6f055204、`[+0xD]` 读站 0x6f055207）。
    fn pixel_data_offset(&self) -> usize {
        0x12 + self.id_len as usize + cmap_entry_bytes(self.cmap_depth) * self.cmap_len as usize
    }

    /// `FUN_6f055a20` 装载前格式自证（17 条·分发臂 [2]/[4] 入口先跑）：
    /// `bpp−(desc&0xF)==0x18` 才放行；败：bpp==0x10→0xf720007c／其他→
    /// 0xf720007d（Storm!465 站 0x6f055a48）。
    fn format_self_check(&self) -> Result<(), TgaEngineError> {
        if self.bpp.saturating_sub(self.desc & 0xF) == 0x18 {
            return Ok(());
        }
        if self.bpp == 0x10 {
            Err(TgaEngineError::BitsPerPixel16)
        } else {
            Err(TgaEngineError::FormatSelfCheckFailed)
        }
    }

    /// `FUN_6f054f60` 格式分发器：`[+0]`==0→0xf720007e；LUT `0x6f055078`
    /// =[0,1,2,3,5,5,5,5,5,1,4,3]＋跳转表 `0x6f055060` 六臂；终点 0x6f05505d
    /// （增补一/二/四）。
    fn dispatch(&mut self, flag: u32, stream: &mut TgaStream<'_>) -> Result<(), TgaEngineError> {
        if !self.stream_attached {
            return Err(TgaEngineError::StreamNotAttached); // 0xf720007e
        }
        match self.format_code {
            0 => Err(TgaEngineError::NoImageData), // 站 0x6f054f97
            1 | 9 => {
                // idx1 臂：[+9]==1 门（败→0xf7200084）→FUN_6f0552e0。
                if self.color_map_type != 1 {
                    return Err(TgaEngineError::ColorMapTypeMismatch);
                }
                self.load_secondary(flag, stream)
            }
            2 => {
                // idx2 臂：分发臂 [2] 入口先跑 FUN_6f055a20→尺寸场→码 2 臂。
                self.format_self_check()?;
                self.size_field =
                    (bytes_per_pixel(self.bpp) * self.height as usize * self.width as usize) as u32;
                self.load_uncompressed_arm(flag, stream)
            }
            3 | 11 => Err(TgaEngineError::BlackAndWhiteUnsupported), // 站 0x6f054fcc
            10 => {
                // idx4 臂：分发臂 [4] 入口先跑 FUN_6f055a20→码 10 臂。
                self.format_self_check()?;
                self.load_rle_arm(flag, stream)
            }
            // idx5（码 4..8 保留）与 >0xB（越出 LUT）落共同失败臂 0x6f05504f。
            _ => Err(TgaEngineError::ReservedImageType),
        }
    }

    /// `FUN_6f0552e0` 码 1/9 二级分发（38 条）：尺寸场→码<9→FUN_6f055340／
    /// ≥9→FUN_6f055410（色映射 RLE 码 9 先解 RLE 再展开）；栈参位 1∧码==1→
    /// FUN_6f054c60 色映射展开（旗站 0x6f055323、展开站 0x6f055330）。
    ///
    /// 尺寸场站「尺寸 `[+0x3C]`→」读/写方向登记文未逐站（任务记录未决②）：
    /// 按链路闭合性承载为写（与码 2 臂公式同）。
    fn load_secondary(
        &mut self,
        flag: u32,
        stream: &mut TgaStream<'_>,
    ) -> Result<(), TgaEngineError> {
        self.size_field =
            (bytes_per_pixel(self.bpp) * self.height as usize * self.width as usize) as u32;
        if self.format_code < 9 {
            self.load_uncompressed_arm(flag, stream)?;
        } else {
            self.load_rle_arm(flag, stream)?;
        }
        // 位 1 ∧ 码==1 → 色映射展开（码 9 先经 RLE 臂完成尾码−=8 变 1 再同门；
        // FUN_6f054c60 返 0 被调用方丢弃）。
        if flag & TgaContext::FLAG_EXPAND_COLOR_MAP != 0 && self.format_code == 1 {
            self.cmap_expand();
        }
        Ok(())
    }

    /// `FUN_6f055340` 码 2 装载臂（80 条 @tga.cpp:0xe4=228）：位 0 扩容门
    /// （arg1 位 0∧desc 低 4==0→ebx=1，站 0x6f055343）；分配
    /// `w×h×(ceil(bpp/8)+ebx)`→`[+4]`（0x6f0553b8）；Storm!269 读入 buffer
    /// 偏移 `w×h×ebx`（站 0x6f0553da）；ebx=1→装载核原地前移展开＋α=0xFF
    /// （站 0x6f0553fd·旗 0）。
    fn load_uncompressed_arm(
        &mut self,
        flag: u32,
        stream: &mut TgaStream<'_>,
    ) -> Result<(), TgaEngineError> {
        let bytes = bytes_per_pixel(self.bpp);
        let count = self.width as usize * self.height as usize;
        let ebx = if flag & TgaContext::FLAG_ALPHA_SLOT != 0 && self.desc & 0xF == 0 {
            1usize
        } else {
            0
        };
        let mut buf = vec![0u8; count * (bytes + ebx)];
        stream.seek(self.pixel_data_offset())?; // Storm!271 跳到像素数据起点（增补三勘正笔）
        let want = self.size_field as usize;
        let got = stream.read(want);
        let src_off = count * ebx;
        if got.len() < want {
            return Err(TgaEngineError::Truncated {
                need: self.pixel_data_offset() + src_off + want,
                have: stream.data.len(),
            });
        }
        buf[src_off..src_off + want].copy_from_slice(got);
        self.pixel_buf = buf;
        if ebx == 1 {
            // FUN_6f0548c0(this, dst=buffer 头, src=buffer+w×h, 0) 原地前移展开。
            let mut buf = std::mem::take(&mut self.pixel_buf);
            self.pixel_load_core_inplace(&mut buf, src_off);
            self.pixel_buf = buf;
        }
        Ok(())
    }

    /// `FUN_6f055410` 码 10/11 压缩装载臂（110 条 @tga.cpp:0xf8/0xfe/0x109）：
    /// ebx 同构（站 0x6f055525 前窗与 FUN_6f055340 逐字节同构）；Storm!265
    /// tell 站 0x6f055479＋尺寸站 0x6f055482＋`tell−尺寸==−1` 门 0x6f055489
    /// （**门不承载·P3**：Storm!265 tell 候选语义沿留）；Storm!269 读压缩块→
    /// FUN_6f055220 展开（站 0x6f0554e8）→free 块（0x6f0554fe）→ebx=1→装载
    /// 核 α 扩展（0x6f055525）。
    fn load_rle_arm(
        &mut self,
        flag: u32,
        stream: &mut TgaStream<'_>,
    ) -> Result<(), TgaEngineError> {
        let bytes = bytes_per_pixel(self.bpp);
        let count = self.width as usize * self.height as usize;
        let ebx = if flag & TgaContext::FLAG_ALPHA_SLOT != 0 && self.desc & 0xF == 0 {
            1usize
        } else {
            0
        };
        let mut buf = vec![0u8; count * (bytes + ebx)];
        stream.seek(self.pixel_data_offset())?;
        let block = stream.read_rest();
        let src_off = count * ebx;
        {
            let mut tail = &mut buf[src_off..];
            self.rle_expand(block, &mut tail)?;
        }
        self.pixel_buf = buf;
        if ebx == 1 {
            let mut buf = std::mem::take(&mut self.pixel_buf);
            self.pixel_load_core_inplace(&mut buf, src_off);
            self.pixel_buf = buf;
        }
        Ok(())
    }

    /// `FUN_6f055220` RLE 解码核（80 条·增补二）：控制字节符号位分派
    /// （读站 0x6f055256、jns 站 0x6f05525c）——负=游程 `(bl&0x7F)+1` 次单
    /// 像素循环 memcpy（站 0x6f055273）；正=字面 `bl+1` 像素一次性 memcpy
    /// （字面长站 0x6f05528a、memcpy 站 0x6f055296）；像素计数 w×h 递减（尾
    /// 站 0x6f0552a8）、溢出→0xf7200077（站 0x6f0552c3）返 0；完成尾格式码
    /// −=8（站 0x6f0552b1：10→2/11→3）。
    ///
    /// 源耗尽→`Truncated`（产品承载·引擎 memcpy 对块尾无界读语义未证）；
    /// 溢出判取先于写（失败臂返 0 后 buffer 整体丢弃，部分写不可观测）。
    fn rle_expand(&mut self, src: &[u8], dst: &mut [u8]) -> Result<(), TgaEngineError> {
        let bytes = bytes_per_pixel(self.bpp);
        let total = self.width as usize * self.height as usize;
        let mut si = 0usize;
        let mut di = 0usize;
        let mut pixels = 0usize;
        while pixels < total {
            let Some(&bl) = src.get(si) else {
                return Err(TgaEngineError::Truncated {
                    need: (total - pixels) * bytes,
                    have: si,
                });
            };
            si += 1;
            if bl & 0x80 != 0 {
                // 负=游程：(bl&0x7F)+1 次重复单像素。
                let n = (bl & 0x7F) as usize + 1;
                let px = src.get(si..si + bytes).ok_or(TgaEngineError::Truncated {
                    need: bytes,
                    have: src.len() - si,
                })?;
                if pixels + n > total {
                    return Err(TgaEngineError::RlePixelOverflow); // 0xf7200077
                }
                si += bytes;
                for _ in 0..n {
                    dst[di..di + bytes].copy_from_slice(px);
                    di += bytes;
                }
                pixels += n;
            } else {
                // 正=字面：bl+1 个像素一次性 memcpy。
                let n = bl as usize + 1;
                let need = n * bytes;
                if pixels + n > total {
                    return Err(TgaEngineError::RlePixelOverflow); // 0xf7200077
                }
                let lit = src.get(si..si + need).ok_or(TgaEngineError::Truncated {
                    need,
                    have: src.len() - si,
                })?;
                dst[di..di + need].copy_from_slice(lit);
                si += need;
                di += need;
                pixels += n;
            }
        }
        // 完成尾：格式码 −=8（10→2／11→3＝引擎格式码与 TGA imgtype 直通）。
        self.format_code -= 8;
        Ok(())
    }

    /// `FUN_6f054c60` 色映射→真彩展开核（117 条 @tga.cpp:0x72/0x7c/0x7d）：
    /// 目标深度=`(desc&0xF)+0x18`（站 0x6f054c7e）；分配=w×h×目标字节
    /// （Storm!401 行号锚 0x72·真字节 uc V4a allocs=[6]）；逐像素：索引=
    /// `byte[旧游标]`、游标步进=ceil(bpp/8)（站 0x6f054d3a·uc V4d bpp=16
    /// 步长 2 读首字节）、查表偏移=`(索引−origin)×项步长`（站 0x6f054cea
    /// `sub ebx,origin`＝origin 为减·32 位回绕）、memcpy 拷贝宽=项步长
    /// （站 0x6f054d11 push eax·uc V4c 目标 32 拷 3 尾字节 0）、dst 步进=
    /// 目标字节（站 0x6f054d28）；尾段：bpp:=目标深度＋`[+9]`word:=0x200
    /// （`mov word [esi+9],0x200` 站 0x6f054d8e＝`[+9]` 色映射类型:=0、
    /// `[+0xA]` 格式码:=2）＋`[+0xD]`word:=0＋`[+0x40]`:=0（站 0x6f054d85）＋
    /// `[+0x3C]`:=w×h×目标字节（站 0x6f054da2）；free 旧 buffer（行号锚
    /// 0x7c）+色映射表（0x7d）两笔（uc V4a frees=2）；返值=尾段复算残值
    /// w×h×目标字节被调用方丢弃（登记文「返 0」＝0x6f054d72 站观察）。
    ///
    /// 索引越界（含索引<origin 的 32 位回绕）：引擎读表外堆内存（uc V4e
    /// memcpy 照发）＝不可转录域，本转录 skip（目标字节保持分配零）登记沿留。
    fn cmap_expand(&mut self) {
        let target_depth = (self.desc & 0xF) + 0x18;
        let target_bytes = bytes_per_pixel(target_depth);
        let src_stride = bytes_per_pixel(self.bpp); // 索引读步长=ceil(bpp/8)（站 0x6f054d3a）
        let count = self.width as usize * self.height as usize;
        let table = std::mem::take(&mut self.cmap_table);
        let origin = self.cmap_origin as u32;
        let entry = cmap_entry_bytes(self.cmap_depth);
        let indices = std::mem::take(&mut self.pixel_buf);
        let mut out = vec![0u8; count * target_bytes];
        for i in 0..count {
            let Some(&idx) = indices.get(i * src_stride) else {
                break;
            };
            let base = (idx as u32).wrapping_sub(origin) as usize * entry;
            if let Some(src) = table.get(base..base + entry) {
                out[i * target_bytes..i * target_bytes + entry].copy_from_slice(src);
            }
        }
        self.pixel_buf = out;
        // 尾段：bpp:=深度＋[+9]word:=0x200（cmtype=0·code=2）＋[+0xD]=0＋
        // [+0x40]=0＋[+0x3C]:=w×h×目标字节；free 旧 buffer＋色映射表
        // （take/drop 承载）。
        self.bpp = target_depth;
        self.color_map_type = 0;
        self.format_code = 2;
        self.cmap_len = 0;
        self.size_field = (count * target_bytes) as u32;
    }

    /// `FUN_6f0549c0` TGA 上下文像素 buffer 装载体（62 条 @tga.cpp:0x141/0x145）：
    /// FUN_6f054e90 校验（`[+4]`==0→0xf720007f 站 0x6f054e97）→格式码∈
    /// [9,0xB]→0xf7200083（站 0x6f0549da）→desc 低 4≠0→FUN_6f055540（站
    /// 0x6f0549f3）→分配 `(ceil(bpp/8)+1)×w×h`（sar3→inc→imul）→装载核
    /// FUN_6f0548c0(新,旧,旗)（站 0x6f054a3f）→free 旧→`[+4]`=新（0x6f054a58）
    /// 返 1。三站旗全 0（`6A 00` 字节窗：0x6f02fa45/0x6f195a32/0x6f6f039a）。
    ///
    /// **链级可达面（TGA-DECODE-ADJ-EV 裁决后）**：调用方门=decode_engine_ctx
    /// `bpp==0x18`（FUN_6f6f0260 反编译门）——旗 3 形 24bpp 已由装载臂原地扩
    /// 展（尾段 bpp:=0x20），门内仅色映射展开核 bpp==24 残面与零尺寸退化面；
    /// `FUN_6f055540` 剥离支（低 4 位≠0）链级不可达＝体级转录保留（uc V2a/
    /// V2c/V2d 在档）。
    fn pixel_buffer_load_body(&mut self) -> Result<(), TgaEngineError> {
        if self.pixel_buf.is_empty() {
            return Err(TgaEngineError::PixelBufferEmpty); // FUN_6f054e90：0xf720007f
        }
        if (9..=11).contains(&self.format_code) {
            return Err(TgaEngineError::CompressedCodeInLoadBody); // 0xf7200083
        }
        if self.desc & 0xF != 0 {
            self.alpha_depth_normalize()?; // 站 0x6f0549f3
        }
        let bytes = bytes_per_pixel(self.bpp);
        let count = self.width as usize * self.height as usize;
        let mut new_buf = vec![0u8; count * (bytes + 1)]; // (ceil(bpp/8)+1)×w×h @0x141
        let old = std::mem::take(&mut self.pixel_buf);
        self.pixel_load_core(&mut new_buf, &old); // 站 0x6f054a3f（旗恒 0）
        self.pixel_buf = new_buf; // [+4]=新 0x6f054a58（free 旧＝drop）
        Ok(())
    }

    /// `FUN_6f0548c0` 像素装载核（94 条·双缓冲形）：逐像素
    /// `memmove(dst,src,bytes)`＋`*dst++=0xFF`（α=0xFF 真身 `C6 07 FF`
    /// @0x6f054986；旗 0 支）＋尾段三字段（`bpp:=0x20`／`desc:=(desc&0xF8)|8`
    /// ／`尺寸场:=w×h×4`）。站 0x6f054a3f（FUN_6f0549c0：dst=新分配、
    /// src=旧 buffer，两缓冲不相交）。
    ///
    /// **arg3≠0 支零转录（死支候选·三站旗全 0 字节窗 `6A 00`）**＝任务书④。
    fn pixel_load_core(&mut self, dst: &mut [u8], src: &[u8]) {
        let bytes = bytes_per_pixel(self.bpp);
        let count = self.width as usize * self.height as usize;
        for i in 0..count {
            let d = i * (bytes + 1);
            let s = i * bytes;
            let Some(slot) = dst.get_mut(d..d + bytes + 1) else {
                break;
            };
            let Some(px) = src.get(s..s + bytes) else {
                break;
            };
            slot[..bytes].copy_from_slice(px);
            slot[bytes] = 0xFF;
        }
        self.pixel_load_core_tail(count);
    }

    /// `FUN_6f0548c0` 原地前移形：装载臂 ebx=1 支（站 0x6f0553fd/0x6f055525）
    /// ——dst=buffer 头、src=buffer+`src_off`（w×h α 槽之后），dst 慢 src 快
    /// 的同 buffer 重叠 memmove（`copy_within`=memmove 语义·逐字节等价）。
    fn pixel_load_core_inplace(&mut self, buf: &mut [u8], src_off: usize) {
        let bytes = bytes_per_pixel(self.bpp);
        let count = self.width as usize * self.height as usize;
        for i in 0..count {
            let d = i * (bytes + 1);
            let s = src_off + i * bytes;
            if s + bytes > buf.len() || d + bytes + 1 > buf.len() {
                break;
            }
            buf.copy_within(s..s + bytes, d);
            buf[d + bytes] = 0xFF;
        }
        self.pixel_load_core_tail(count);
    }

    /// `FUN_6f0548c0` 尾段三字段（站 0x6f054996/0x6f0549a7）：`[+0x18]`:=0x20
    /// ＋`[+0x19]`:=(desc&0xF8)|8＋`[+0x3C]`:=w×h×4（shl2）。
    fn pixel_load_core_tail(&mut self, count: usize) {
        self.bpp = 0x20;
        self.desc = (self.desc & 0xF8) | 8;
        self.size_field = (count * 4) as u32;
    }

    /// `FUN_6f055540` desc 低 4 位（α 深度域）归一体（76 条）：低 4==0∧
    /// bpp==0x18→直通返 1（零 memmove·uc V2b）；==0∧bpp≠0x18→报错
    /// 0x8720012d 后**落入剥离继续路径**（uc V2c：bpp 32→24＋memmove 1 站
    /// ＝非致命报告＋同尾，非早退）；≠0∧≠8→报错 0xf7200082 返 0（uc V2d）；
    /// ==8→bpp−=8（`80 46 18 F8` @0x6f05559a）＋低 4 清 0＋旧 buffer 逐像素
    /// `memmove(dst=i×bytes′, src=i×(bytes′+1), bytes′)`（剥离站 0x6f0555cb；
    /// src 快 dst 慢＝源流每像素尾随字节剥离重排；被剥字节内部位序沿留不猜，
    /// 输出域按 FUN_6f0548c0 旗 0 支 0xFF 重承载）。
    fn alpha_depth_normalize(&mut self) -> Result<(), TgaEngineError> {
        let low = self.desc & 0xF;
        if low == 0 && self.bpp == 0x18 {
            return Ok(()); // 直通返 1（uc V2b：零 memmove）
        }
        if low != 0 && low != 8 {
            return Err(TgaEngineError::AlphaDepthInvalid); // 0xf7200082 返 0（uc V2d）
        }
        if low == 0 {
            // α 声明 0 ∧ bpp≠24：报 0x8720012d（非致命报告）后同剥离尾继续
            // （uc V2c：bpp 32→24＋剥离 1 站——早退承载为对拍修正）。
            self.reports.push(0x8720_012d);
        }
        // 共同剥离尾：bpp−=8＋低 4 清 0＋逐像素剥离重排（bytes′=ceil((bpp−8)/8)）。
        self.bpp -= 8;
        self.desc &= !0xF;
        let b2 = bytes_per_pixel(self.bpp);
        let count = self.width as usize * self.height as usize;
        let old = std::mem::take(&mut self.pixel_buf);
        let mut stripped = Vec::with_capacity(count * b2);
        for i in 0..count {
            let s = i * (b2 + 1);
            let Some(px) = old.get(s..s + b2) else { break };
            stripped.extend_from_slice(px);
        }
        // 剥离后逻辑长度 count×bytes′（引擎保持原分配容量、尾段陈旧不读
        // uc V2e——收敛为紧致承载，读取域等价）。
        self.pixel_buf = stripped;
        Ok(())
    }

    /// `FUN_6f054ed0` 像素 buffer 指针 getter（13 条）：`[+4]` 空→0xf720007f；
    /// bpp≠0x20→0xf720007d 返 0（装载核尾段 bpp:=0x20 的消费侧闭环）。
    fn pixel_buffer(&self) -> Result<&[u8], TgaEngineError> {
        if self.pixel_buf.is_empty() {
            return Err(TgaEngineError::PixelBufferEmpty); // 0xf720007f
        }
        if self.bpp != 0x20 {
            return Err(TgaEngineError::FormatSelfCheckFailed); // 0xf720007d
        }
        let count = self.width as usize * self.height as usize;
        Ok(&self.pixel_buf[..count * 4])
    }
}

/// 引擎装载核入口（E-0046 增补一–五消费）：完整读链
/// `FUN_6f055090→FUN_6f054f60→FUN_6f0552e0→[装载体 bpp==0x18 门]→FUN_6f054ed0`，
/// 旗＝渲染装载驱动 `FUN_6f195b50` 旗 3 形（位 0 扩容｜位 1 色映射后处理，
/// `6A 03` @0x6f195ba4）。输出 BGRA 8bit、`w×h×4`、自顶向下。
///
/// **装载体 bpp==0x18 门（TGA-DECODE-ADJ-EV 裁决落码·2026-12-16）**：
/// `FUN_6f6f0260` 反编译字节级 `if (local_40 == '\x18') FUN_6f0549c0(0)`
/// （e0046-loader 在档 raw job-9egq）＋`FUN_6f195b50` 无装载体站（增补一
/// census 恰 3 站不含）⇒ 32bpp 真彩（自证门放行形 32/α8）不进装载体＝
/// `FUN_6f055540` 剥离链链级不可达＝**源 α 保留**（TGA-FULL-W 勘误候选①对
/// decode_engine 面=成立，本门修正）。旗 3 形装载臂已就位 24bpp α=0xFF 扩展
/// （装载核尾段 bpp:=0x20），门下装载体仅色映射展开核 bpp==24 残面与零尺寸
/// 退化面可达（Storm!401 归零语义沿留·混合链残面登记）。
pub fn decode_engine(data: &[u8]) -> Result<TgaImage, TgaEngineError> {
    decode_engine_with_flag(
        data,
        TgaContext::FLAG_ALPHA_SLOT | TgaContext::FLAG_EXPAND_COLOR_MAP,
    )
}

/// 带旗入口（旗语义见 [`TgaContext`] 常量；WorldEdit 族带旗 0 形的色映射
/// 拒绝面＝既有 [`decode`] 的 `ColorMapUnsupported` 结构化拒绝同域）。
///
/// P1 行序归一：引擎装载核按文件序线性承载（desc bit5 保留于 `[+0x19]`，
/// 行序=消费方拷贝环/上传侧处理）；`TgaImage` 契约＝自顶向下——出口按
/// bit5 归一行序（产品呈现面，与 [`decode`] 同契约同翻转式）。
pub fn decode_engine_with_flag(data: &[u8], flag: u32) -> Result<TgaImage, TgaEngineError> {
    decode_engine_ctx(data, flag).map(|(img, _)| img)
}

/// 带上下文入口（审计面：`reports` 承载 0x8720012d/0x8720012e 非致命报告序，
/// `format_code`/`bpp`/`desc` 承载装载后的上下文终态——码 10/11 完成尾 −=8、
/// 装载核尾段 bpp:=0x20/desc|8）。
pub fn decode_engine_ctx(data: &[u8], flag: u32) -> Result<(TgaImage, TgaContext), TgaEngineError> {
    let mut stream = TgaStream::new(data);
    let mut ctx = TgaContext::default();
    ctx.head_parse(&mut stream)?; // FUN_6f055090
    ctx.dispatch(flag, &mut stream)?; // FUN_6f054f60

    // 装载体 bpp==0x18 门（TGA-DECODE-ADJ-EV 裁决落码）：FUN_6f6f0260 反编译
    // `if (local_40 == '\x18') FUN_6f0549c0(0)`＋FUN_6f195b50 census 无装载体
    // 站——32/α8 源 α 保留（装载臂 ebx=0 原样 4B/px），不经 FUN_6f055540 剥离。
    if ctx.bpp == 0x18 {
        ctx.pixel_buffer_load_body()?; // FUN_6f0549c0（门内可达面见入口 doc）
    }
    let buf = ctx.pixel_buffer()?.to_vec(); // FUN_6f054ed0 getter

    // P1：bit5==0（自底向上）→ 目的行=height−1−row（与 decode 同式）。
    let flip = ctx.desc & 0x20 == 0;
    let w = ctx.width as usize;
    let h = ctx.height as usize;
    let bgra = if flip && h > 1 {
        let mut rows = vec![0u8; w * h * 4];
        for src_row in 0..h {
            let dst_row = h - 1 - src_row;
            rows[dst_row * w * 4..(dst_row + 1) * w * 4]
                .copy_from_slice(&buf[src_row * w * 4..(src_row + 1) * w * 4]);
        }
        rows
    } else {
        buf
    };
    Ok((
        TgaImage {
            width: ctx.width,
            height: ctx.height,
            bgra,
        },
        ctx,
    ))
}
