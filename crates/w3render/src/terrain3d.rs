//! 地形 3D（轨道⑧ R4）：w3e 高度场 → 带深度的三角面 + 真贴图 + 水面。
//!
//! 与 [`crate::terrain`]（俯视烘焙）的分工，两边**互不替代**：
//!
//! | 路径 | 产物 | 用途 |
//! |---|---|---|
//! | [`crate::terrain::bake`] | 一张 2D 位图（每地块 N×N 像素） | 俯视客户端、小地图、CI 像素回归 |
//! | 本模块 | 每地块 4 顶点 2 三角形的**三角面** | 可转视角的斜视出图，也是单位进画面的地面 |
//!
//! # 为什么按地表类型分批，而不是整图一张贴图
//!
//! 战3 的地表贴图本身就是**变体库**：一张页里 4×4 个 64×64 变体块，每个地块
//! 整块显示其中一个（见 [`crate::terrain_art`]）。3D 路径照抄这个语义：
//! 每一类地表用**整页**当纹理，地块四角的 UV 落进自己那块变体里。于是
//! - 一张页只上传一次（9 种地表 = 9 张纹理），不会变成"每地块一张纹理"；
//! - 相邻地块用同一页的相邻块，接缝天然对得上（俯视路径要靠近似混合做的事，
//!   这里靠原始 UV 直接成立）。
//!
//! 缺图的类型回退成 `tile_color` 的纯色 + 高度明暗——美术缺席只降级不阻断，
//! 与 `bake` 的纪律一致。
//!
//! # 水面是独立一层，不是地面的一种颜色
//!
//! 水格的 `ground_height` 是**水底**，`water_height` 是水面，DotA 实测两者差
//! 112 世界单位。把水画成"地面染色"会让整条河看着像块平地；这里把水面当
//! 第二层三角面画在水面高度上、半透明压在水底之上——于是能从上方看穿水看到
//! 河床，岸边则是水线切断的硬边。四角里非水的角用水底高度，水面因此会
//! 顺着岸线收窄，而不是给岸边糊一层水膜。
//!
//! # 装饰物（R4.1）是一层独立的「摆放」
//!
//! 地形只负责地面与水面。树、岩石、建筑这些装饰物不是地形的一部分，它们是
//! **独立的模型**摆在世界坐标上（`war3map.doo` 的 x/y/z + 朝向 + 缩放）。
//! [`render_scene`] 在画完地面与水面后，把每个模型按各自的摆放矩阵画进
//! **同一块画布**——于是深度遮挡、光照、混合全都天然一致，不需要单独的
//! "地面阴影层"或"单位层"。
//!
//! 绘制顺序是「地面（不透明）→ 水面（半透明）→ 装饰物」：装饰物最后画，
//! 靠 z-buffer 正确遮挡地形，不会被水膜盖住。
//!
//! # 本刀不做崖壁
//!
//! DotA 6.83d 实测：全图高差 17 世界单位、相邻 tilepoint 最大落差 9 世界单位、
//! tile 内高差最多 3——**没有一处陡壁**，它的"高低"全是缓坡。所以本模块不生成
//! 竖直崖面：高度场连续，硬插竖面只会造出原图没有的台阶。崖壁要等带悬崖的
//! 真地图（战役图）再按 `layer_height` 分层做，见 `docs/ART3D.md` §4 R4。

use std::collections::BTreeMap;

use w3formats::w3e::{Terrain, TILE_SIZE};

use crate::color::{tile_color, water_color, Rgba};
use crate::model::{
    self, Blend, LayerState, ModelTexture, Placement, Screen, Target, Vertex, View,
};
use crate::raster::Raster;
use crate::terrain_art::TileArt;

mod cliff;
mod geom;
/// GPU 上屏的纯几何转换（W7）：把 [`collect`] 的世界坐标批次转成
/// 顶点/索引数组——不含任何 bevy 类型，app 层拿去建 Mesh
#[cfg(feature = "window")]
pub(crate) mod gpu;

/// 崖面规划面（宿主装载模型/贴图后经 `Prop` 通道进场；地面抑制由
/// `Options::cliffs` 走同一份 [`cliff::plan`]）
pub use cliff::{plan as cliff_plan, CliffPlan, CliffTile};
#[cfg(test)]
mod tests;

// 几何都在 `geom` 里；这里只留出图流程
use geom::{
    blight_mix, blight_texture, corner_overlays, deepest_water, ground_quad, height_range,
    shadow_quad, solid, tile_blight, tile_key, variation, water_quad,
};

/// 水面默认不透明度：能看穿到河床，又不至于让水在俯视角下消失
const WATER_ALPHA: f32 = 0.62;
/// 水面深浅分档数（每档一张 1×1 贴图；颜色是色相变化，标量 shade 表达不了）
const WATER_BANDS: u8 = 8;

/// 出图参数
#[derive(Debug, Clone)]
pub struct Options {
    pub width: u32,
    pub height: u32,
    pub background: Rgba,
    /// 绕 Z 轴的观察方位角（0 = 从 +X 看，与 [`crate::model::Options`] 同约定）
    pub yaw_deg: f32,
    /// 俯视角（90 = 正俯视，0 = 平视）
    pub pitch_deg: f32,
    /// 每世界单位像素数；`0` = 按整张地图自动取景
    pub scale: f32,
    /// 取景中心（世界坐标）。`None` = 整张地图居中；给点则把该点放到画布中心，
    /// 配合 `scale` 就是"放大看某一处"
    pub center: Option<[f32; 2]>,
    /// 地表类型过渡层（R4.3）：关掉回到按地块硬切（对照/排查用）
    pub overlays: bool,
    /// 距离雾（R4.5）：值来自地图 w3i；`None` = 不雾。开了的话建议把
    /// 背景也设成雾色（远景与空画布连成一片）
    pub fog: Option<model::Fog>,
    /// 水面真贴图（R4.6）：`None` = 回退「按深度分 8 档」的程序配色
    pub water: Option<crate::water_art::WaterArt>,
    /// 岸浪（R5.3）：`None` = 不画白浪。给了就按水陆边界自动摆
    pub shore: Option<crate::shore::ShoreArt>,
    /// 地图动画时钟（毫秒）：水面据此选帧（装饰物另有逐实例相位，不经这里）
    pub time_ms: f32,
    /// 按屏幕足迹选 mip 级（R5.5）：关掉是「永远第 0 级」的对照/排查档
    pub mip: bool,
    /// 崖面 tile 挖地面（S6 地形支柱第二刀）：开 = 崖面模型的顶面接管
    /// 地面 quad（`cliff::plan` 的抑制位图）。崖面模型本体由宿主经
    /// `props` 通道进场——两侧走同一份纯函数，永不漂移
    pub cliffs: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            width: 1024,
            height: 1024,
            background: Rgba::rgb(0x0b, 0x0d, 0x10),
            yaw_deg: 35.0,
            pitch_deg: 52.0,
            scale: 0.0,
            center: None,
            overlays: true,
            fog: None,
            water: None,
            shore: None,
            time_ms: 0.0,
            mip: true,
            cliffs: false,
        }
    }
}

/// 渲染统计：验收断言比"看着像"可靠
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Stats {
    pub ground_triangles: usize,
    pub water_triangles: usize,
    /// 铺上真地形贴图的地块数
    pub textured_tiles: usize,
    /// 画上去的阴影贴花数（R4.4）
    pub shadow_quads: usize,
    /// 发出过渡层（R4.3）的地块数
    pub overlay_tiles: usize,
    /// 过渡层三角形数（每层每地块 2 个）
    pub overlay_triangles: usize,
    /// 回退程序配色的地块数
    pub fallback_tiles: usize,
    pub water_tiles: usize,
    /// 水面用了真贴图（R4.6）时的帧数与当前帧号；`0` = 走的回退配色
    pub water_frames: usize,
    pub water_frame: usize,
    /// 岸浪（R5.3）：摆了几段、真正画出了多少粒子面片、多少段因为没有对应
    /// 模型而缺席。`shore_segments == 0` 是「这张图没有水陆交界」而非「坏了」
    pub shore_segments: usize,
    pub shore_particles: usize,
    pub shore_uncovered: usize,
    /// 崖面（S6 地形支柱第二刀）：被挖掉地面的崖 tile 数
    /// （`cliffs == false` 时恒 0——开关与统计同源）
    pub cliff_tiles: usize,
    /// 地图高度范围（世界单位），给"地形是不是平的"这类判断留证据
    pub z_min: f32,
    pub z_max: f32,
    /// 真正画进画面的装饰物数
    pub props_drawn: usize,
    /// 装饰物的三角形总数
    pub prop_triangles: usize,
    /// 装饰物画出的粒子面片数（R5.2）。火盆、旗子、瀑布这类模型靠它才有"动"
    pub prop_particles: usize,
    /// 吃了贴图动画（TXAN）的材质层数（R5.6）：水流/岩浆/法阵靠它动
    pub prop_uv_layers: usize,
    /// 因为出画/整块透明/零网格零粒子被跳过的装饰物数
    pub props_skipped: usize,
}

/// 一个摆在地形上的模型（装饰物 / 可破坏物）。
///
/// 只带渲染要用的东西：模型、它的贴图表、摆放矩阵、采样时刻。**路径解析、
/// 归档读取、贴图解码都在调用方**（工具层）——渲染 crate 不碰 MPQ，
/// 这条边界从 R1 起就没破过。
pub struct Prop<'a> {
    pub mdx: &'a w3assets::mdx::Mdx,
    pub textures: &'a [Option<ModelTexture>],
    pub place: Placement,
    /// 采样时刻（模型时间，毫秒）。R4.2 起由调用方按「stand 序列起点 +
    /// (地图钟 + 逐实例相位) mod 时长」给出——树的风摆就来自它；模型没有
    /// 序列时 `None`（绑定姿势）
    pub time: Option<f32>,
    /// 阴影贴花半径（世界单位，落地圆影的半边长）。`None` = 这个摆放不投影。
    /// 半径策略（模型 XY 包围盒）在调用方——渲染层只管画
    pub shadow: Option<f32>,
}

impl Stats {
    /// 地块总数（铺图 + 回退）
    pub fn tiles(&self) -> usize {
        self.textured_tiles + self.fallback_tiles
    }
}

/// 只画地形（没有装饰物）
pub fn render(terrain: &Terrain, art: Option<&TileArt>, opts: &Options) -> (Raster, Stats) {
    render_scene(terrain, art, &[], None, opts)
}

/// 画地形 + 装饰物 + 阴影贴花。`shadow` 是圆影贴图（`Textures\Shadow.blp`
/// 那种「纯黑 + 径向 alpha」的 64×64 渐变斑），`None` = 不画影层。
/// 装饰物按给定的摆放矩阵逐个画进同一块画布
pub fn render_scene(
    terrain: &Terrain,
    art: Option<&TileArt>,
    props: &[Prop<'_>],
    shadow: Option<&ModelTexture>,
    opts: &Options,
) -> (Raster, Stats) {
    let mut stats = Stats::default();
    let view = View::new(opts.yaw_deg, opts.pitch_deg);

    // 共享纯中间产物（W7）：离线光栅与 GPU 上屏吃同一份 [`collect`]——
    // 两侧走同一份纯函数，永不漂移（模块头同款纪律）
    let batches = collect(
        terrain,
        art,
        opts.water.as_ref(),
        opts.overlays,
        opts.cliffs,
        &mut stats,
    );
    let frame = framing(terrain, &view, opts);

    // 真贴图水面：帧是离线侧在此刻选的；GPU 侧是逐桶换贴图、几何复用
    // `batches.water_quads`（角 alpha 与四色已烘进顶点/颜色）
    let water_frame = opts.water.as_ref().map(|a| {
        stats.water_frames = a.frame_count();
        stats.water_frame = a.frame_index(opts.time_ms);
        a.frame_at(opts.time_ms).clone()
    });
    let mut water_tex: Option<Batch> = None;
    if let Some(tex) = &water_frame {
        for (q, cols) in &batches.water_quads {
            water_tex
                .get_or_insert_with(|| Batch::new(tex.clone()))
                .quad_tinted(*q, *cols);
        }
    }

    // 两趟：地面不透明（写深度）→ 水面混合（不写深度，靠地面写好的深度遮挡）。
    // 顺序不能反：水面读的是地面写下的深度，先画水就没有遮挡依据了
    let mut target = Target::new(opts.width, opts.height, opts.background);
    target.fog = opts.fog;
    target.mip = opts.mip;
    for batch in batches.ground.values() {
        batch.draw(&mut target, &view, frame, Blend::Opaque, 1.0);
    }
    // 过渡层在基准之上、水面之下：读基准写好的深度，自己不写——
    // 多层叠加互不遮挡，水面继续压在最上面
    for batch in batches.overlays.values() {
        batch.draw(&mut target, &view, frame, Blend::Alpha, 1.0);
    }
    for batch in batches.water_fallback.values() {
        batch.draw(&mut target, &view, frame, Blend::Alpha, WATER_ALPHA);
    }
    // 真贴图水面：不透明度由角 alpha 给，整体不再乘一个常数
    if let Some(batch) = &water_tex {
        batch.draw(&mut target, &view, frame, Blend::Alpha, 1.0);
    }

    // R5.3 岸浪：水面之后、阴影与装饰物之前——浪属于水面这一层，
    // 树的影子和树干都该盖住它。三段都是零网格的纯粒子模型，走的就是
    // 装饰物那条 `place::draw`，没有任何专用绘制路径
    if let Some(art) = &opts.shore {
        for seg in art.segments() {
            stats.shore_segments += 1;
            let Some(m) = art.model(seg.kind) else {
                stats.shore_uncovered += 1;
                continue;
            };
            let place = model::place::Placement {
                at: seg.at,
                yaw: seg.yaw,
                scale: 1.0,
            };
            let (s, _) = model::place::draw(
                &mut target,
                &view,
                Some(frame),
                &m.mdx,
                &m.textures,
                place,
                Some(art.time_at(seg.kind, opts.time_ms)),
                false,
            );
            stats.shore_particles += s.fx_particles;
        }
    }

    // R4.4 阴影贴花：水面之后、模型之前——影贴地/贴水，树干把它盖住。
    // 所有影共用一张贴图一批画完（alpha 混合不写深度，彼此无需排序）
    if let Some(tex) = shadow {
        let mut batch = Batch::new(ModelTexture::new(tex.width, tex.height, tex.rgba.clone()));
        for prop in props {
            let Some(r) = prop.shadow else { continue };
            batch.quad(shadow_quad(prop.place.at, r * prop.place.scale));
            stats.shadow_quads += 1;
        }
        batch.draw(&mut target, &view, frame, Blend::Alpha, 1.0);
    }

    // 装饰物最后画：z-buffer 会把它们和地形、水面对上，不需要额外的分层
    for prop in props {
        let (s, _) = model::place::draw(
            &mut target,
            &view,
            Some(frame),
            prop.mdx,
            prop.textures,
            prop.place,
            prop.time,
            true,
        );
        // 判"画没画上"要看网格 + 粒子两样：岸浪那种模型零网格、只有粒子，
        // 按网格判会把它算成"跳过"，统计就和画面说的不是一回事
        if s.geosets_drawn == 0 && s.fx_particles == 0 {
            stats.props_skipped += 1;
        } else {
            stats.props_drawn += 1;
        }
        stats.prop_triangles += s.triangles_drawn;
        stats.prop_particles += s.fx_particles;
        stats.prop_uv_layers += s.layers_uv_animated;
    }

    let raster = Raster {
        width: target.width,
        height: target.height,
        rgba: target.rgba,
    };
    (raster, stats)
}

/// [`collect`] 的产物：世界坐标的纯几何批次（未投影、未栅格化）。
///
/// W7 GPU 上屏吃同一份——离线 `render_scene` 只是在它之上叠「投影 +
/// 软件光栅」，窗口侧是在它之上叠「bevy Mesh + StandardMaterial」，
/// 两条消费路径不可能各算各的（模块头纪律的落点）
pub(crate) struct SceneBatches {
    /// 不透明地面，键 = (地表类型, 荒芜)
    ground: BTreeMap<(u8, bool), Batch>,
    /// 类型过渡层，键同上
    overlays: BTreeMap<(u8, bool), Batch>,
    /// 程序配色水面（无真贴图的回退），键 = 深度档
    water_fallback: BTreeMap<u8, Batch>,
    /// 真贴图水面几何：角 alpha 已进 `Gv.a`、角 RGB 在 `cols`
    /// （帧贴图另配——几何静止、只有帧在动，GPU 侧据此逐桶换贴图）
    water_quads: Vec<([Gv; 4], [[f32; 3]; 4])>,
}

/// 收集地形几何（地面 + 过渡层 + 水面）。崖面让位、荒芜调色、过渡层
/// 角衰减全在这里——离线与 GPU 共用的每一寸规则都在这一个函数里
pub(crate) fn collect(
    terrain: &Terrain,
    art: Option<&TileArt>,
    water_art: Option<&crate::water_art::WaterArt>,
    overlays_on: bool,
    cliffs_on: bool,
    stats: &mut Stats,
) -> SceneBatches {
    let (z_lo, z_hi) = height_range(terrain);
    stats.z_min = z_lo;
    stats.z_max = z_hi;
    let z_span = (z_hi - z_lo).max(1e-3);
    let deepest = deepest_water(terrain);

    let mut ground: BTreeMap<(u8, bool), Batch> = BTreeMap::new();
    let mut overlays: BTreeMap<(u8, bool), Batch> = BTreeMap::new();
    let mut water: BTreeMap<u8, Batch> = BTreeMap::new();
    let mut water_quads: Vec<([Gv; 4], [[f32; 3]; 4])> = Vec::new();

    // 崖面抑制位图（S6 地形支柱第二刀）：崖面模型顶面接管的 tile 不画
    // 地面 quad。与宿主摆崖面模型走同一份 `cliff::plan`（见模块注释）
    let cliff_plan = cliffs_on.then(|| cliff::plan(terrain));

    for row in 0..terrain.tile_height() {
        for col in 0..terrain.tile_width() {
            // 崖面 tile 让位（过渡层同拍跳过——崖面模型自带整块顶面）。
            // **水面照画**：河岸崖 tile 与水共存（DotA 424 个），水面
            // 独立于 ground_exists（HiveWE update_water 同规）
            let cliffed = cliff_plan
                .as_ref()
                .is_some_and(|p| p.suppress[row * terrain.tile_width() + col]);
            if cliffed {
                stats.cliff_tiles += 1;
            }
            if !cliffed {
                let key = tile_key(terrain, col, row);
                let (page, uv) = match art.and_then(|a| {
                    a.page_rgba(key)
                        .zip(a.block_uv(key, variation(terrain, col, row)))
                }) {
                    Some(((w, h, px), uv)) => (Some((w, h, px)), uv),
                    None => (None, ([0.0, 0.0], [1.0, 1.0])),
                };
                stats.fallback_tiles += usize::from(page.is_none());
                stats.textured_tiles += usize::from(page.is_some());

                // 荒芜（天灾领地）单独一批：调色必须落到**贴图像素**上，
                // 顶点 shade 是标量，只能调亮度不能把绿土压成灰褐
                let blighted = tile_blight(terrain, col, row);
                let batch = ground.entry((key, blighted)).or_insert_with(|| {
                    let tex = match (page, blighted) {
                        (Some((w, h, px)), false) => ModelTexture::new(w, h, px.to_vec()),
                        (Some((w, h, px)), true) => blight_texture(px, w, h),
                        // 1×1 纯色：UV 怎么变都是同一个颜色，高度感全靠顶点 shade
                        (None, false) => solid(tile_color(key)),
                        (None, true) => solid(blight_mix(tile_color(key))),
                    };
                    Batch::new(tex)
                });
                batch.quad(ground_quad(
                    terrain,
                    col,
                    row,
                    uv,
                    [1.0; 4],
                    z_lo,
                    z_span,
                    page.is_none(),
                ));
                stats.ground_triangles += 2;

                // R4.3 过渡层：角上有别的类型就再叠一层该类型的贴图，角 alpha
                // 沿对角衰减。缺图类型不叠（基准透出来，只降级不阻断）
                if overlays_on && page.is_some() {
                    let mut layered = false;
                    for (key, o_var, w) in corner_overlays(terrain, col, row) {
                        let Some((ow, oh, opx)) = art.and_then(|a| a.page_rgba(key)) else {
                            continue;
                        };
                        let Some(o_uv) = art.and_then(|a| a.block_uv(key, o_var)) else {
                            continue;
                        };
                        let o_batch = overlays.entry((key, blighted)).or_insert_with(|| {
                            let tex = if blighted {
                                blight_texture(opx, ow, oh)
                            } else {
                                ModelTexture::new(ow, oh, opx.to_vec())
                            };
                            Batch::new(tex)
                        });
                        o_batch.quad(ground_quad(terrain, col, row, o_uv, w, z_lo, z_span, false));
                        stats.overlay_triangles += 2;
                        layered = true;
                    }
                    if layered {
                        stats.overlay_tiles += 1;
                    }
                }
            }

            if let Some(mut q) = water_quad(terrain, col, row, deepest) {
                match water_art {
                    // 真贴图：深度 → 四色（RGB 乘贴图、A 给不透明度）。
                    // 角色烘焙进几何；帧贴图由消费方另配（离线=此刻选帧，
                    // GPU=逐桶换图）
                    Some(a) => {
                        let mut cols = [[1.0f32; 3]; 4];
                        for (i, d) in q.depth.iter().enumerate() {
                            let c = a.color_at(*d);
                            q.corners[i].a = c[3];
                            cols[i] = [c[0], c[1], c[2]];
                        }
                        water_quads.push((q.corners, cols));
                    }
                    // 回退：按深度分档的程序配色（R4 的老路）
                    None => {
                        let batch = water.entry(q.band).or_insert_with(|| {
                            let k = q.band as f32 / (WATER_BANDS - 1) as f32;
                            Batch::new(solid(water_color(k)))
                        });
                        batch.quad(q.corners);
                    }
                }
                stats.water_triangles += 2;
                stats.water_tiles += 1;
            }
        }
    }

    SceneBatches {
        ground,
        overlays,
        water_fallback: water,
        water_quads,
    }
}

/// 一批共用同一张贴图的三角形
struct Batch {
    tex: ModelTexture,
    verts: Vec<Gv>,
    faces: Vec<[u32; 3]>,
    /// 每个面的 RGB 乘子，与 `faces` 一一对应（`quad` 给白，水面给四色）
    tints: Vec<[f32; 3]>,
}

/// 一个待投影的顶点
#[derive(Debug, Clone, Copy)]
struct Gv {
    p: [f32; 3],
    uv: [f32; 2],
    shade: f32,
    /// 角 alpha（R4.3 过渡层；基准层/水面恒 1.0）
    a: f32,
}

impl Batch {
    fn new(tex: ModelTexture) -> Self {
        Self {
            tex,
            verts: Vec::new(),
            faces: Vec::new(),
            tints: Vec::new(),
        }
    }

    /// 四个角按 `[西南, 东南, 西北, 东北]` 入队；对角切分按批内序号交替，
    /// 免得整张图铺满同向斜纹（引擎也是交错切的）。
    ///
    /// 不带染色（地面/过渡层/程序配色水面）：每个面白光满乘。
    fn quad(&mut self, q: [Gv; 4]) {
        self.quad_tinted(q, [[1.0; 3]; 4]);
    }

    /// 同上，但四个角各带一个 RGB 乘子（R5.4 水面四色）。
    ///
    /// 每个面取它**三个角**的均值——原版是逐角插值到像素，这里退化成分片常数。
    /// 一格 128 世界单位、相邻角的水深差远小于 10/64/72 这几档阈值，
    /// 面内变化本来就很小，所以省掉逐顶点色的代价换共享光栅器不动。
    fn quad_tinted(&mut self, q: [Gv; 4], cols: [[f32; 3]; 4]) {
        let b = self.verts.len() as u32;
        self.verts.extend_from_slice(&q);
        let (sw, se, nw, ne) = (b, b + 1, b + 2, b + 3);
        let mean = |ids: [u32; 3]| {
            let mut c = [0.0f32; 3];
            for id in ids {
                let v = cols[(id - b) as usize];
                c[0] += v[0] / 3.0;
                c[1] += v[1] / 3.0;
                c[2] += v[2] / 3.0;
            }
            c
        };
        let (f1, f2) = if (self.faces.len() / 2).is_multiple_of(2) {
            ([sw, se, nw], [nw, se, ne])
        } else {
            ([sw, se, ne], [sw, ne, nw])
        };
        self.tints.push(mean(f1));
        self.tints.push(mean(f2));
        self.faces.push(f1);
        self.faces.push(f2);
    }

    fn draw(&self, target: &mut Target, view: &View, frame: Screen, blend: Blend, alpha: f32) {
        let screen: Vec<Vertex> = self
            .verts
            .iter()
            .map(|v| {
                let p = view.project(v.p);
                Vertex {
                    x: p[0] * frame.scale + frame.ox,
                    y: frame.oy - p[1] * frame.scale,
                    z: p[2],
                    u: v.uv[0],
                    v: v.uv[1],
                    shade: v.shade,
                    a: v.a,
                }
            })
            .collect();
        for (i, f) in self.faces.iter().enumerate() {
            let (a, b, c) = (f[0] as usize, f[1] as usize, f[2] as usize);
            if a >= screen.len() || b >= screen.len() || c >= screen.len() {
                continue;
            }
            let tint = self.tints.get(i).copied().unwrap_or([1.0; 3]);
            // 地面/水面都双面画：正交斜视下背面剔除只会制造空洞，
            // 而地形本来就是"从上面看"的封闭面。
            // 地形没有材质层记录 → 旗标走 `LayerState::default()`（吃光照/吃雾/正常深度）
            let st = LayerState {
                blend,
                alpha,
                tint,
                two_sided: true,
                ..LayerState::default()
            };
            target.triangle([screen[a], screen[b], screen[c]], &self.tex, st);
        }
    }
}

/// 取景：把地形包围盒的八个角投到视空间，等比缩放居中。
///
/// 用包围盒的角而不是逐个 tilepoint：投影是线性的，极值一定落在凸包的角上，
/// 1024×1024 的图跑 16 万次点的投影只为求 min/max 是白花的钱。
fn framing(t: &Terrain, view: &View, opts: &Options) -> Screen {
    let (z_lo, z_hi) = height_range(t);
    let (x0, y0) = (t.offset_left, t.offset_bottom);
    let (x1, y1) = (
        x0 + t.tile_width() as f32 * TILE_SIZE,
        y0 + t.tile_height() as f32 * TILE_SIZE,
    );
    let mut lo = [f32::INFINITY; 2];
    let mut hi = [f32::NEG_INFINITY; 2];
    for x in [x0, x1] {
        for y in [y0, y1] {
            for z in [z_lo, z_hi] {
                let p = view.project([x, y, z]);
                lo[0] = lo[0].min(p[0]);
                lo[1] = lo[1].min(p[1]);
                hi[0] = hi[0].max(p[0]);
                hi[1] = hi[1].max(p[1]);
            }
        }
    }
    let (span_x, span_y) = ((hi[0] - lo[0]).max(1e-3), (hi[1] - lo[1]).max(1e-3));
    let scale = if opts.scale > 0.0 {
        opts.scale
    } else {
        0.94 * (opts.width as f32 / span_x).min(opts.height as f32 / span_y)
    };
    // 取景中心：默认整图居中；指定了世界坐标就把它放到画布正中
    let (cx, cy) = match opts.center {
        Some([x, y]) => {
            let p = view.project([x, y, (z_lo + z_hi) * 0.5]);
            (p[0], p[1])
        }
        None => ((lo[0] + hi[0]) * 0.5, (lo[1] + hi[1]) * 0.5),
    };
    Screen {
        scale,
        ox: opts.width as f32 * 0.5 - cx * scale,
        oy: opts.height as f32 * 0.5 + cy * scale,
    }
}
