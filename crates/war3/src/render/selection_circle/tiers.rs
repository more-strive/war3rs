//! 选圈分档链（E-0264 增补节 ⑨；盘上源文件身份沿留→生效档值见 [`super::config`]）。
//!
//! `FUN_6f703a70(ecx=&{scaleX,scaleY}, edx=出参名缓冲, [ebp+8]=容量 0x104, [ebp+0xc]=Dotted 旗)`
//! （**真签名勘误**，E-0264 增补二：产品旧头注「edx=容量、[栈] a1」两槽位互换——四站 push 序
//! 一致：先 push Dotted 后 push 0x104，edx=lea 栈缓冲）：
//! 1. `m = scaleX > scaleY ? scaleX : scaleY`（`comiss xmm0,xmm1`→`ja` 保 X，否则取 Y）；
//! 2. `n = FUN_6f701fb0('SelectionCircle','NumSizes',0)`（出参预置 0）；
//! 3. `tier = n−1`；`n−1 ≤ 0` 不进循环；`for i in 0..n−1`：`sprintf("Size%02d", i)`→
//!    `thr = FUN_6f701dd0('SelectionCircle', 键, 0)`（出参预置 0.0）→ **`thr > m` 即 `tier=i` 退出**；
//! 4. `sprintf("Texture%s%02d", dotted≠0 ? "Dotted" : "", tier)`→`FUN_6f7020d0('SelectionCircle',
//!    纹理键, 名缓冲, 0)` 安装（`FUN_6f18afb0` 返 0 即止，否则 `FUN_7002c0(名缓冲, 容量)`）。
//!
//! 比较方向＝已钉函数体字节（`comiss xmm0,[ebp-0x210]; ja`——**阈值 > max 取档**）；w25 R3 消费刀的
//! 旧式「max > 阈值」为读反，按 E-0264 增补节 ⑨ 改向（执行台 §1 20 例定谳＝增补二 K1，销案）。
//! 档值与纹理名＝Profile 文档显式输入（盘上源文件身份沿留→生效档值由 [`super::config`]
//! 按 E-0130 生效链读数承接；E-0095 ProfileInternal 原语仅锚地址）。

/// 三读包装（档数读／阈值读／纹理安装——FUN_6f701fb0／6f701dd0／6f7020d0；宿主＝
/// [`super::FN_SHAPE_ANCHOR`]）。
pub const FN_TIER_READS: [u32; 3] = [0x6f70_1fb0, 0x6f70_1dd0, 0x6f70_20d0];
/// ProfileInternal int 读（FUN_6f18aff0——E-0095；仅锚地址）。
pub const FN_PROFILE_READ_INT: u32 = 0x6f18_aff0;
/// ProfileInternal float 读（FUN_6f18b030——E-0095；仅锚地址）。
pub const FN_PROFILE_READ_FLOAT: u32 = 0x6f18_b030;
/// ProfileInternal 安装（FUN_6f18afb0——E-0095；仅锚地址）。
pub const FN_PROFILE_INSTALL: u32 = 0x6f18_afb0;
/// Profile 文档管理器 `[0x6fbed44c]`（三读包装的 ecx）。
pub const DAT_PROFILE_MGR: u32 = 0x6fbe_d44c;
/// 键串 'NumSizes'@0x6fa5738c。
pub const STR_NUM_SIZES: u32 = 0x6fa5_738c;
/// 格式串 'Size%02d'@0x6fa573a4。
pub const STR_SIZE_FMT: u32 = 0x6fa5_73a4;
/// 变体串 'Dotted'@0x6fa57614（dotted≠0）。
pub const STR_DOTTED: u32 = 0x6fa5_7614;
/// 格式串 'Texture%s%02d'@0x6fa5761c。
pub const STR_TEXTURE_FMT: u32 = 0x6fa5_761c;
/// 空串 @0x6f950d90（dotted==0 的 `%s` 实参）。
pub const STR_EMPTY: u32 = 0x6f95_0d90;
/// sprintf 缓冲容量（两处 `push 0x104`）。
pub const SPRINTF_CAP: u32 = 0x104;

/// Profile 节名（`mov ecx,'SelectionCircle'`——串 VA 见 [`super::anchors::STR_SELECTIONCIRCLE`]）。
pub const SECTION: &str = "SelectionCircle";
/// 档数键。
pub const KEY_NUM_SIZES: &str = "NumSizes";
/// 档键格式串（C `sprintf` 形）。
pub const FMT_SIZE: &str = "Size%02d";
/// 纹理键格式串（C `sprintf` 形；`%s`＝变体串）。
pub const FMT_TEXTURE: &str = "Texture%s%02d";
/// 点线变体串。
pub const VARIANT_DOTTED: &str = "Dotted";
/// 平线变体串（空串）。
pub const VARIANT_PLAIN: &str = "";

/// Profile 文档的分档面（键值＝显式输入；缺键＝读体出参预置值）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShapeProfile<'a> {
    /// 'NumSizes'（`FUN_6f701fb0` 读出的 int；缺键 0）。
    pub num_sizes: i32,
    /// 'Size%02d' 逐档阈值（下标＝档序；越界＝缺键 0.0）。
    pub sizes: &'a [f32],
}

impl ShapeProfile<'_> {
    /// `Size%02d` 档阈值（`FUN_6f701dd0`：缺键＝出参预置 0.0）。
    pub fn threshold(&self, tier: i32) -> f32 {
        usize::try_from(tier)
            .ok()
            .and_then(|i| self.sizes.get(i).copied())
            .unwrap_or(0.0)
    }
}

/// 一次档比较（键＋阈值）。
#[derive(Debug, Clone, PartialEq)]
pub struct TierTest {
    /// `Size%02d` 键。
    pub key: String,
    /// 该键读出的阈值。
    pub threshold: f32,
}

/// 分档链结果（逐档迹＋落档）。
#[derive(Debug, Clone, PartialEq)]
pub struct TierChain {
    /// `max(scaleX,scaleY)`（`ja` 保 X 否则取 Y）。
    pub max_scale: f32,
    /// 'NumSizes'。
    pub num_sizes: i32,
    /// 落档（全不超＝`档数−1`）。
    pub tier: i32,
    /// 已比较的档（取到即止）。
    pub tested: Vec<TierTest>,
}

/// 档键（`sprintf("Size%02d", 档)`）。
pub fn size_key(tier: i32) -> String {
    format!("Size{tier:02}")
}

/// 纹理键（`sprintf("Texture%s%02d", dotted ? "Dotted" : "", 档)`）。
pub fn texture_key(tier: i32, dotted: bool) -> String {
    let variant = if dotted {
        VARIANT_DOTTED
    } else {
        VARIANT_PLAIN
    };
    format!("Texture{variant}{tier:02}")
}

/// 分档链转录（`FUN_6f703a70` 步骤 1–3）。
pub fn tier_chain(scale_x: f32, scale_y: f32, profile: &ShapeProfile<'_>) -> TierChain {
    // 6f703a8c comiss xmm0,xmm1；6f703aa5 ja 保 xmm0，否则 6f703aa7 取 xmm1（NaN 同落 Y）。
    let max_scale = if scale_x > scale_y { scale_x } else { scale_y };
    let num_sizes = profile.num_sizes;
    let last = num_sizes.wrapping_sub(1); // 6f703ac2 lea edi,[eax-1]
    let mut tier = last;
    let mut tested = Vec::new();
    if last > 0 {
        // 6f703ac5 test edi,edi；6f703ac7 jle 跳过循环（档数 ≤1 恒末档）
        let mut i = 0i32;
        loop {
            let key = size_key(i);
            let threshold = profile.threshold(i);
            tested.push(TierTest { key, threshold });
            // 6f703b0a comiss xmm0(阈值),[ebp-0x210](max)；6f703b11 ja → 档=i
            if threshold > max_scale {
                tier = i;
                break;
            }
            i += 1; // 6f703b13 inc esi
            if i >= last {
                break; // 6f703b14 cmp esi,edi；6f703b16 jl 继续
            }
        }
    }
    TierChain {
        max_scale,
        num_sizes,
        tier,
        tested,
    }
}
