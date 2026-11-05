//! 装载屏数据 —— w3i 装载屏五字段过墙到渲染层的成品形态
//!
//! 解析在 w3formats（`w3i::MapInfo` 的 `loading_screen_*` 五字段），
//! TRIGSTR 解析与贴图解码在宿主（w3cli：wts 解析 + MDX 四象限提取 +
//! BLP/TGA 解码）完成，渲染层只收纯数据——本 crate 不依赖 w3map/w3mpq，
//! MPQ 一个字节都进不来（依赖纪律，见 crate 根文档）。
//!
//! 本模块**无 feature 门**：`LoadingScreen` 要出现在 w3cli 非 window 编译
//! 单元的函数签名里（lib/bin 双根），门后类型会让其中一根编译失败。

/// 一块装载屏图：贴图 + 它覆盖的屏幕归一化矩形。
///
/// 装载屏 MDX 通常是 1~4 个全屏 quad 各挂一张贴图
/// （DotA v6.83d 实测：`LoadingScreen.mdx` 四象限 TL/TR/BL/BR），
/// 不走完整模型管线——由宿主从 geoset 顶点提取矩形。
#[derive(Debug, Clone)]
pub struct LoadingImage {
    /// 已解码 RGBA（BLP 与 TGA 殊途同归，都装进这个通用图壳）
    pub texture: w3formats::blp::Texture,
    /// 屏幕归一化矩形 `(x0, y0, x1, y1)`；MDX 习惯 **y 向上**，
    /// 渲染端换算 UI 坐标时自行翻转
    pub rect: [f32; 4],
}

/// 装载屏全量数据；`title`/`subtitle`/`text` 为空串时不渲染对应文本。
///
/// `images` 为空 = 纯文本装载屏（w3i `loading_screen_id >= 0` 的预置官方
/// 装载屏本阶段没有贴图映射表，也落在这里）。
#[derive(Debug, Clone, Default)]
pub struct LoadingScreen {
    pub title: String,
    pub subtitle: String,
    pub text: String,
    pub images: Vec<LoadingImage>,
}
