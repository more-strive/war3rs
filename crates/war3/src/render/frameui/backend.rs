//! GPU 呈现后端：WGSL 着色器+几何装配+纹理分批（TextureRun/MAX_QUADS_PER_BATCH）+FramePipeline（E-0216 呈现环）。
use super::*;
use crate::render::texture::ui_sampler_descriptor;

// ─────────────────────────
// 多 quad 批管线（S1 BlitPipeline 同族；WARP 离屏验证 + 在窗内容钩子共用）
// ─────────────────────────

/// 着色器共享段（顶点+绑定声明；两片段变体拼装，见 [`shader_src`]）。
const SHADER_HEAD: &str = r#"
struct VsOut {
    @builtin(position) pos: vec4f,
    @location(0) uv: vec2f,
    @location(1) color: vec4f,
};

@vertex
fn vs(@location(0) pos: vec2f, @location(1) uv: vec2f, @location(2) color: vec4f) -> VsOut {
    var out: VsOut;
    out.pos = vec4f(pos, 0.0, 1.0);
    out.uv = uv;
    out.color = color;
    return out;
}

@group(0) @binding(0) var tex: texture_2d<f32>;
@group(0) @binding(1) var samp: sampler;
"#;

/// 片段变体（非 sRGB 目标）：直通采样×顶点色。
const SHADER_FS_PLAIN: &str = r#"
@fragment
fn fs(in: VsOut) -> @location(0) vec4f {
    return textureSample(tex, samp, in.uv) * in.color;
}
"#;

/// 带 alpha test 的片段变体模板（BLEND 档 2/ALPHAKEY 档 1/ADD 档 3 共用
/// 形；RENDER-EV-90-C 档 1/3 落码扩形）：discard 前置=alpha test 面——
/// `glAlphaFunc(GL_GREATER, trunc(ref[fmt])×1/255)`（E-0234 alpha 六表
/// {255,192,4,4,4,4}；GL_GREATER 严格大于过检 ⇒ ≤ref 丢弃）。
/// `{THRESHOLD}`=discard 阈值字面，由 `alpha_test_ref_e0234`（产品单源
/// 转录，engine 公式 trunc(ref)×0.003921569）f32 最短回环 Display 生成
/// ——WGSL 十进制字面解析回同一 f32，阈值数值零手抄（档 2/3=4/255、
/// 档 1=192/255）。混合方程本体=管线固定状态（E-0234 混合表对逐档，见
/// [`FramePipeline::pipeline_for_mode`]；α 通道=两段合成承载逐档，见
/// [`FramePipeline`] 字段注），shader 不参与。
const SHADER_FS_ALPHA_TEST_TEMPLATE: &str = r#"
@fragment
fn fs(in: VsOut) -> @location(0) vec4f {
    let out = textureSample(tex, samp, in.uv) * in.color;
    if (out.a <= {THRESHOLD}) { discard; }
    return out;
}
"#;

/// 片段变体（sRGB 目标补偿）：输出前先做 sRGB→线性逆传递（IEC 61966-2-1
/// 标准分段式），抵消目标格式写侧的线性→sRGB 硬件 encode——呈现值贴近
/// 非 sRGB 目标契约（**WARP 实测逐通道有界偏差 ≤1/255**：写侧 encode 的
/// 硬件实现与标准逆式在 8-bit 量化边界非精确互逆，逐位全等不成立不冒充；
/// 无补偿偏差可达 ~60/255）。原版固定管线 GL（E-0022/E-0106 状态面）无
/// 帧缓冲 gamma 转换；gamma 消费在显示 ramp（E-0175：SetDeviceGammaRamp
/// 设备面），故 sRGB surface 上的忠实呈现=取消逐像素 encode，而非引入它。
/// 有界锚由 render_direct_e0216 WARP 测试承载；真机 surface 格式族归
/// TR-HARNESS 沿留。
const SHADER_FS_SRGB: &str = r#"
fn srgb_decode(c: f32) -> f32 {
    return select(pow((c + 0.055) / 1.055, 2.4), c / 12.92, c <= 0.04045);
}

@fragment
fn fs(in: VsOut) -> @location(0) vec4f {
    let out = textureSample(tex, samp, in.uv) * in.color;
    return vec4f(srgb_decode(out.r), srgb_decode(out.g), srgb_decode(out.b), out.a);
}
"#;

/// sRGB 变体的 alpha test 形（decode 前 alpha test——GL 序=alpha test 在
/// 混合前对片源 alpha 生效；decode 只作用于输出 RGB）。
const SHADER_FS_SRGB_ALPHA_TEST_TEMPLATE: &str = r#"
fn srgb_decode(c: f32) -> f32 {
    return select(pow((c + 0.055) / 1.055, 2.4), c / 12.92, c <= 0.04045);
}

@fragment
fn fs(in: VsOut) -> @location(0) vec4f {
    let out = textureSample(tex, samp, in.uv) * in.color;
    if (out.a <= {THRESHOLD}) { discard; }
    return vec4f(srgb_decode(out.r), srgb_decode(out.g), srgb_decode(out.b), out.a);
}
"#;

/// alpha test 阈值 → WGSL 十进制字面（f32 最短回环 Display——解析回同一
/// f32，见 [`SHADER_FS_ALPHA_TEST_TEMPLATE`]；输入=`alpha_test_ref_e0234`
/// 归一值）。
fn alpha_test_literal(ref_value: f32) -> String {
    format!("{ref_value}")
}

/// 按目标格式+alpha test 档取着色器源（`alpha_test`=E-0234 alpha ref 归一
/// 值：`None`=无 alpha test（不透明管）；`Some`=discard `out.a <= 阈值`
/// ——档 2/3/载体=4/255、档 1=192/255，单源 `alpha_test_ref_e0234`；sRGB
/// 变体=写侧 encode 抵消，见 [`SHADER_FS_SRGB`]）。
fn shader_src(srgb_target: bool, alpha_test: Option<f32>) -> String {
    let fs = match (srgb_target, alpha_test) {
        (false, None) => SHADER_FS_PLAIN.to_string(),
        (false, Some(t)) => {
            SHADER_FS_ALPHA_TEST_TEMPLATE.replace("{THRESHOLD}", &alpha_test_literal(t))
        }
        (true, None) => SHADER_FS_SRGB.to_string(),
        (true, Some(t)) => {
            SHADER_FS_SRGB_ALPHA_TEST_TEMPLATE.replace("{THRESHOLD}", &alpha_test_literal(t))
        }
    };
    format!("{SHADER_HEAD}{fs}")
}

/// DrawList → 顶点/索引载荷（CPU 预换算 NDC；像素空间顶行在上）——
/// [`FramePipeline::render_list_to_rgba8`]（离屏+read back 面）与直接绘制
/// 路径（[`crate::render::gpu_ui`]）共用的几何装配面。顶点布局=pos+UV+
/// 顶点色（8 float/顶点），4 顶点+6 索引/quad；索引 u16 ⇒ 单批上限
/// 16384 quad（[`MAX_QUADS_PER_BATCH`] 承载，超限列表由调用方分段绘制）。
pub fn assemble_quad_geometry(list: &DrawList, vp_w: f32, vp_h: f32) -> (Vec<f32>, Vec<u16>) {
    let mut verts: Vec<f32> = Vec::with_capacity(list.quads.len() * 32);
    let mut indices: Vec<u16> = Vec::with_capacity(list.quads.len() * 6);
    assemble_quad_geometry_into(list, vp_w, vp_h, &mut verts, &mut indices);
    (verts, indices)
}

/// [`assemble_quad_geometry`] 的复用承载面（资源生命周期刀B，纯工程零
/// 语义改动）：清空并复用调用方缓冲容量（帧循环稳态零堆分配——直绘路径
/// [`crate::render::gpu_ui::GpuUiRenderer`] 的持久 scratch 消费面）。逐
/// quad 算术与返回值版**单点同源**（返回值版即本函数包装），输出逐字节
/// 相等由测试承载。
pub fn assemble_quad_geometry_into(
    list: &DrawList,
    vp_w: f32,
    vp_h: f32,
    verts: &mut Vec<f32>,
    indices: &mut Vec<u16>,
) {
    verts.clear();
    indices.clear();
    verts.reserve(list.quads.len() * 32);
    indices.reserve(list.quads.len() * 6);
    for quad in &list.quads {
        debug_assert!(
            verts.len() / 8 <= u16::MAX as usize - 4,
            "u16 索引域：单批 >16384 quad 须由 texture_runs 分段"
        );
        let base = (verts.len() / 8) as u16;
        let [x0, y0, x1, y1] = quad.dst;
        let [uv_tl, uv_tr, uv_br, uv_bl] = quad.corner_uvs();
        let corners = [
            (x0, y0, uv_tl[0], uv_tl[1]),
            (x1, y0, uv_tr[0], uv_tr[1]),
            (x1, y1, uv_br[0], uv_br[1]),
            (x0, y1, uv_bl[0], uv_bl[1]),
        ];
        for (px, py, u, v) in corners {
            verts.push((px / vp_w) * 2.0 - 1.0); // NDC x
            verts.push(1.0 - (py / vp_h) * 2.0); // NDC y（顶行在上 → 翻转）
            verts.push(u);
            verts.push(v);
            verts.extend_from_slice(&quad.color);
        }
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
}

/// 连续同纹理绘制段（直接绘制路径的批量面）。**painter 序保持**：段按
/// DrawList 序扫描产出，段内/段间顺序均不变——同纹理连续 quad 合并为一次
/// draw call，与逐 quad 绘制在无混合（S1 先例）/无深度（FramePipeline 面）
/// 下逐位等价；纹理交替处不合并（bind group 换绑即分段）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextureRun {
    /// [`DrawList::textures`] 下标。
    pub texture: u32,
    /// 段首 quad 下标。
    pub start: u32,
    /// 段内 quad 数。
    pub count: u32,
}

/// u16 索引域单批 quad 上限（4 顶点/quad ⇒ 65536/4）。
pub const MAX_QUADS_PER_BATCH: usize = 16384;

/// 扫描 DrawList 产出连续同纹理绘制段（`max_quads_per_batch` 上限切段，
/// 防御取 `max(1)`）。纯函数。
pub fn texture_runs(list: &DrawList, max_quads_per_batch: usize) -> Vec<TextureRun> {
    let mut runs = Vec::new();
    texture_runs_into(list, max_quads_per_batch, &mut runs);
    runs
}

/// [`texture_runs`] 的复用承载面（资源生命周期刀C：直绘路径持久 scratch
/// 消费，clear+容量复用；扫描算术与返回值版单点同源）。
pub fn texture_runs_into(list: &DrawList, max_quads_per_batch: usize, out: &mut Vec<TextureRun>) {
    let max = (max_quads_per_batch.max(1)) as u32;
    out.clear();
    out.reserve(list.quads.len().min(16));
    for (i, quad) in list.quads.iter().enumerate() {
        let i = i as u32;
        match out.last_mut() {
            Some(run)
                if run.texture == quad.texture && run.count < max && run.start + run.count == i =>
            {
                run.count += 1;
            }
            _ => out.push(TextureRun {
                texture: quad.texture,
                start: i,
                count: 1,
            }),
        }
    }
}

/// runs 实际引用的纹理下标去重序（首见序；资源生命周期刀C 的惰性建组面
/// ——纹理表含未被本帧引用的项〔atlas 页集等〕时只为引用项建 bind
/// group）。纯函数。
pub fn run_texture_indices(runs: &[TextureRun]) -> Vec<u32> {
    let mut indices = Vec::new();
    run_texture_indices_into(runs, &mut indices);
    indices
}

/// [`run_texture_indices`] 的复用承载面（刀C：直绘路径持久 scratch 消费，
/// clear+容量复用；去重序与返回值版单点同源）。
pub fn run_texture_indices_into(runs: &[TextureRun], out: &mut Vec<u32>) {
    out.clear();
    for run in runs {
        if !out.contains(&run.texture) {
            out.push(run.texture);
        }
    }
}

/// quad 纹理下标越界预检（绘制前统一暴露，与逐 quad 路径同错误面：取
/// painter 序首个越界 quad 的下标）。刀C：稠密/惰性两建组入口单源。
pub(crate) fn check_texture_bounds(
    list: &DrawList,
    textures: &[wgpu::Texture],
) -> Result<(), FrameRenderError> {
    if let Some(quad) = list
        .quads
        .iter()
        .find(|q| q.texture as usize >= textures.len())
    {
        return Err(FrameRenderError::TextureMissing {
            index: quad.texture,
        });
    }
    Ok(())
}

/// DrawList 光栅化失败原因。
#[derive(Debug)]
pub enum FrameRenderError {
    /// quad 纹理下标越界（DrawList 与纹理表不一致）。
    TextureMissing { index: u32 },
    /// read back 映射失败（设备/适配器异常；无头 WARP 下不应出现）。
    MapFailed,
}

/// 帧树多 quad 批管线：顶点（NDC pos + UV + 顶点色，CPU 预换算）逐 quad
/// 四角 + 六索引；**采样=E-0223⑤ UI 生产端契约**（LINEAR min/mag+`&0x10`
/// 单层禁 mip→lod 钳 [0,0]，经 [`crate::render::texture::ui_sampler_descriptor`]
/// 单源；寻址平铺位 0xC→双轴 REPEAT、缺省双轴 CLAMP_TO_EDGE——扩展活路径
/// 同形）；**sRGB 目标=写侧 encode 抵消变体**（[`SHADER_FS_SRGB`]：原版
/// 固定管线无帧缓冲 gamma，呈现值不随目标格式 sRGB 性漂移）。
/// **混合=逐纹理 AlphaMode 消费（E-0223⑤ 语义×E-0234 表对）**：mode 0
/// （DISABLE）＝不透明管（混合/alpha test 双关）；mode 2（BLEND）＝
/// RGB `(SRC_ALPHA, ONE_MINUS_SRC_ALPHA)`+α 通道覆盖累加
/// `(ONE, ONE_MINUS_SRC_ALPHA)`（UI-BLEND-A-FIX-W：目标 α＝覆盖度，两段
/// 合成 RGB 等价充要条件——E-0223 注记六载体框架延伸）+alpha test ref
/// 4/255 discard（E-0234 混合/alpha 六表族档 2 零桥钉值，
/// `blend_pair_e0234`/`alpha_test_ref_e0234` 单源）；mode 1（ALPHAKEY）＝
/// 档 2 同因子对+ref 192/255 discard、mode 3（ADD）＝(SRC_ALPHA, ONE)
/// 加色+α 不贡献覆盖度（RENDER-EV-90-C，见 [`FramePipeline`] 字段注）。
/// mode 经
/// [`DrawList::texture_modes`] 逐纹理携带（空/短表＝全 0＝旧「混合关闭」
/// 行为——外部手构列表缺省）。
/// **批链收口（E-0223 RENDER-EV-84a 事实①–⑤）**：未决⑤a「UI 批 flush 体
/// （AlphaMode→GL 状态 setter）零体」读法推翻——施加体存在＝`FUN_6f0c0260`
/// （唯一 caller＝`FUN_6f0b7c90`＝CSimpleTop〔COL 0x6fa6f914／主表
/// 0x6f95c768〕槽12 编排：+0x194 注册链回调汇入→槽内 qsort 按纹理池句柄
/// 聚批〔比较器 `FUN_6f0c1470`＝`*a−*b`〕→逐槽 flush）→设备槽38
/// （`FUN_6f0e34b0`）暂存→ctx+0x3a0→predraw `FUN_6f0eb230`
/// glBlendFunc/glAlphaFunc 施加；本层 mode 2＝引擎档 2 精确同值（RGB
/// 对/alpha ref 零桥钉值）。批记录（0x1C）＝{+0x00 纹理池句柄, +0x04 顶点
/// 缓存, +0x08 UV, +0x0C AlphaMode, +0x10 色指针, +0x14 3D 深度测试使能旗
/// `[CSimpleRegion+0x7c]&2`, +0x18 归一化 NDC 深度 `[CSimpleRegion+0x80]`
/// 〔ctor 缺省 `1.0f`〕}（RENDER-EV-95 事实② 勘正 EV84a「平铺位/尺度」
/// 误名；本层 `texture_flags` 承载的是 `FUN_6f0c11e0` UI 采样寻址平铺位
/// `0xC`，与 `rec+0x14` 不同域）——本层逐纹理 `texture_modes` 携带与批记录
/// +0x0C 同构；批轨 texenv=record +0x04=1（MODULATE，E-0223 84a 事实③）＝
/// 本层 `tex×color` shader 同形。
/// **池域收口（RENDER-EV-92/93/94 `(d″)` 全闭）**：批槽次级块
/// `CGxStringBatch`（`TAllocatorHashTable<BATCHEDRENDERFONTDESC,HASHKEY_NONE,96>`，
/// 构造期 adjusted vft `0x6f95d4f4`／拆机基形 `0x6f95d4e0`）＋
/// `CDataAllocator.cpp` 具名池家族 `{d150/d1f0/d0f0}`（管理器 `0x6fbba1d0`）＋
/// `.data` 七组 12B `TSExplicitList` 锚带（`0x6fb66554..0x6fb665b0`，桶条目
/// `{+0 link_offset,+4/+8 内嵌哨兵 TSLink}`）＋`STRINGVIEWMATRICES` 全局表
/// `0x6fbbd360`＋顶层关机链 `FUN_6f027700→6f174d50→6f175df0→6f0cf420` 均为
/// 引擎 C++ 内存管理细节，与本层 Rust `Vec` 承载正交（零行为差）。
/// 承载差登记（RENDER-EV-90-C/96-C 精化；①②注记级维持、③档 1/3 落码+档
/// 4/5 与 backdrop BlendAll 沿留）：①引擎槽内 qsort 重排聚批（比较器
/// `FUN_6f0c1470`＝`*a−*b`，键=纹理池句柄）vs 本层 painter 序连续段
/// （`texture_runs` 不重排）——引擎跨纹理 flush 序=句柄升序（运行期堆址序，
/// 静态不可复现）＋槽分配结构=注册链入链站运行期沿留（第 86/87 轮 `(b″)`），
/// 产品单 DrawList 与引擎 50 槽批序无在档映射，任何重排=猜测，维持登记
/// （无重叠/不透明面两序等价；重叠半透跨纹理序差=登记面）；②**UI 投影 z
/// 映射与 `record[0]` bit2 极性勘正（RENDER-EV-95 事实①② 收口，勘正 EV87
/// L461 bit2 极性倒置）**：三条 UI 正交链闭式已全闭（链 1 `FUN_6f175550`
/// `(0,+500)`→`z_depth=z/500`；链 2 `FUN_6f190000` `(-500,+500)`+列 2×−1→
/// `z_ndc=-z/500`，callers 恰 3 含 `CSimpleTop` 槽11 `FUN_6f0b7e50`；链 3
/// 文本 `FUN_6f0d6990`/`6f0e0740` `(-1,+1)`→`z_ndc=+z`；GL 双负相消
/// `6f0f1010`/`6f0f0f30`＋`glDepthRange(0,1)`）；`CSimpleTop` 槽11 覆盖链 1
/// 为链 2 后，槽12 `FUN_6f0c0260` 发射 `z_engine=rec+0x18×(-500.0)`
/// （`[0x6f95ce5c]=-500.0f`）⇒ `z_ndc=+rec+0x18`、`z_depth=(rec+0x18+1)/2`。
/// 按 `e0234:300` 有效态公式 `eff=(1<<b)&~block&0x7f`（`record[0]` 为强制关
/// 掩码）：**常态 2D HUD/菜单**（`[+0x7c]&2==0`）保持 `record[0]=0xf`（强制
/// 关 bit2 ⇒ `eff_bit2=0`）→ **`GL_ALWAYS(0x207)`**（无视缺省 `1.0f→1.0`，
/// 恒绘于 3D 场景之上）⇒ **常态 2D UI 全域与本层无深度缓冲严格等价**；
/// 仅**世界空间 3D 血条/状态条**（`CStatBar`/`CHeroLevelBar` slot31
/// `FUN_6f3b06a0` 写 `[+0x80]` 并置 `or [+0x7c],2`；`CUnitTip` slot28
/// `FUN_6f3b0700` 写 `[+0x80]`）清 bit2 得 `record[0]=0xb`（`eff_bit2=1`）→
/// **`GL_LEQUAL(0x203)`** 与 3D 场景深度缓冲遮挡测试——两段合成 UI 层无场景
/// 深度面（且 3D 血条上游 3D→NDC 调用站在 EV95 沿留②）＝架构不可达维持
/// 登记；③引擎六档 HighlightAlphaMode（E-0085⑤ 0..5）经批记录 +0x0C→flush
/// fmt 透传六表（E-0234 表族；直发轨逐片 fmt=BlendAll 布尔 `{false→0,
/// true→2}` 两档化，RENDER-EV-85 事实③——`walk.rs emit_backdrop` 当前传
/// mode 0，承载缺席作为候选登记，见 e0223 消费注记九/十）——本层已落码档 1
/// （ALPHAKEY 同因子对+ref 192/255 discard）/档 3（ADD (SRC_ALPHA, ONE)+
/// α 不贡献覆盖度，见 [`FramePipeline::pipeline_alphakey`]/
/// [`FramePipeline::pipeline_add`]）；档 4/5（MODULATE/MODULATE2X）＝目的
/// 缓冲反馈乘（RGB×dst／2·RGB×dst，E-0234 表对档 4/5）架构不可达（UI 层
/// 目标不含场景）＋语料零声明＝不透明臂沿留登记。
/// 绘制序＝DrawList 序（painter；无深度缓冲）。
pub struct FramePipeline {
    /// 不透明管线（AlphaMode 0=DISABLE——混合/alpha test 双关，E-0234
    /// `eb230` 档 0 面；4/5 承载沿留亦走本臂，见
    /// [`FramePipeline::pipeline_for_mode`]）。
    pipeline: wgpu::RenderPipeline,
    /// BLEND 档 2 管线（AlphaMode 2：RGB `(SRC_ALPHA, ONE_MINUS_SRC_ALPHA)`
    /// ＋α 通道覆盖累加 `(ONE, ONE_MINUS_SRC_ALPHA)`（UI-BLEND-A-FIX-W）+
    /// alpha test ref 4/255 discard——E-0234 表对档 2，见
    /// [`SHADER_FS_ALPHA_TEST_TEMPLATE`]）。
    pipeline_blend2: wgpu::RenderPipeline,
    /// ALPHAKEY 档 1 管线（RENDER-EV-90-C）：E-0234 表对档 1=(0x302,0x303)
    /// ＝与档 2 同因子对（blend 态同 [`Self::pipeline_blend2`]）＋alpha
    /// ref 192/255 discard（E-0234 alpha 表档 1——色键阈值，见
    /// [`SHADER_FS_ALPHA_TEST_TEMPLATE`]）；α 通道覆盖累加同 blend2（档 1
    /// RGB 因子=档 2 ⇒ 两段合成 RGB 等价证明同式）。
    pipeline_alphakey: wgpu::RenderPipeline,
    /// ADD 档 3 管线（RENDER-EV-90-C）：E-0234 表对档 3=(0x302,1)=
    /// (SRC_ALPHA, ONE)＝加色（引擎单段 F'=F+src·a）；α 通道 (ZERO, ONE)=
    /// 加色 quad 不贡献覆盖度（引擎 α 无下游消费〔84a 事实⑤〕＝承载自由
    /// 度；与覆盖累加任意交错序 RGB 逐项等价，推导见 [`FramePipeline`]
    /// 头注）。alpha ref 档 3=4＝档 2 同值 ⇒ shader 模块复用 blend2。
    pipeline_add: wgpu::RenderPipeline,
    /// 合成纯色载体档管线（[`SOLID_FILL_BLEND_MODE`]）：同一 blend 着色器，RGB 因子
    /// 同档 2，α 通道＝覆盖累加 `(ONE, ONE_MINUS_SRC_ALPHA)`。
    pipeline_solid_fill: wgpu::RenderPipeline,
    bind_group_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    sampler_repeat: wgpu::Sampler,
}

impl FramePipeline {
    pub fn new(device: &wgpu::Device, _queue: &wgpu::Queue, format: wgpu::TextureFormat) -> Self {
        // alpha test 阈值单源：E-0234 alpha 六表（档 1=192/档 2·3=4；
        // `alpha_test_ref_e0234`＝trunc(ref)×0.003921569 引擎公式转录）。
        let ref_alphakey =
            crate::render::device::alpha_test_ref_e0234(1).expect("E-0234 alpha 表档 1 恒域内");
        let ref_blend =
            crate::render::device::alpha_test_ref_e0234(2).expect("E-0234 alpha 表档 2 恒域内");
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("war3-s2-frameui"),
            source: wgpu::ShaderSource::Wgsl(Cow::Owned(shader_src(format.is_srgb(), None))),
        });
        let shader_blend = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("war3-s2-frameui-blend"),
            source: wgpu::ShaderSource::Wgsl(Cow::Owned(shader_src(
                format.is_srgb(),
                Some(ref_blend),
            ))),
        });
        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("war3-s2-frameui-bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("war3-s2-frameui-pl"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });
        fn vertex_state(module: &wgpu::ShaderModule) -> wgpu::VertexState<'_> {
            wgpu::VertexState {
                module,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: 32,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &[
                        wgpu::VertexAttribute {
                            format: wgpu::VertexFormat::Float32x2,
                            offset: 0,
                            shader_location: 0,
                        },
                        wgpu::VertexAttribute {
                            format: wgpu::VertexFormat::Float32x2,
                            offset: 8,
                            shader_location: 1,
                        },
                        wgpu::VertexAttribute {
                            format: wgpu::VertexFormat::Float32x4,
                            offset: 16,
                            shader_location: 2,
                        },
                    ],
                })],
            }
        }
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("war3-s2-frameui-pipeline"),
            layout: Some(&pipeline_layout),
            vertex: vertex_state(&shader),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    // AlphaMode 0=DISABLE（E-0223⑤）：混合/alpha test 双关
                    // ——E-0234 `eb230` 档 0 双 Disable 面。
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        // BLEND 档 2（E-0234 表对档 2 消费）：RGB=glBlendFunc(SRC_ALPHA,
        // ONE_MINUS_SRC_ALPHA)；alpha test ref 4/255 在 shader discard 承载
        // （见 [`SHADER_FS_ALPHA_TEST_TEMPLATE`]）。**α 通道=覆盖累加 `(ONE,
        // ONE_MINUS_SRC_ALPHA)`（UI-BLEND-A-FIX-W 推广，载体档同式）**——
        // 产品两段合成的 RGB 等价充要条件（目标 α＝覆盖度），沿档 2 单式
        // α 自混 `a²+d(1−a)` 时半透纹素渗漏 `a−a²` 场景（E-0223 注记六
        // 框架延伸）。α 因子定性精化（RENDER-EV-84a 事实⑤）：引擎真值=
        // glBlendFunc 非 separate 的 α 自混形（E-0011 导入面，静态闭合）；
        // 本层覆盖累加＝两段合成架构必要承载，非引擎同值承载。
        let blend2 = Some(wgpu::BlendState {
            color: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::SrcAlpha,
                dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                operation: wgpu::BlendOperation::Add,
            },
            alpha: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::One,
                dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                operation: wgpu::BlendOperation::Add,
            },
        });
        let pipeline_blend2 = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("war3-s2-frameui-pipeline-blend2"),
            layout: Some(&pipeline_layout),
            vertex: vertex_state(&shader_blend),
            fragment: Some(wgpu::FragmentState {
                module: &shader_blend,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: blend2,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        // ALPHAKEY 档 1（RENDER-EV-90-C；E-0234 表对档 1=(0x302,0x303)=
        // (SRC_ALPHA, ONE_MINUS_SRC_ALPHA)＝与档 2 同因子对——
        // BLEND_SRC/DST_E0234 档 1 与档 2 全等）：blend 态复用 blend2 同值
        // （Copy）；差面=alpha ref 档 1=192（色键阈值）→ shader discard
        // 阈值 192/255（`ref_alphakey` 单源字面）。α 通道=覆盖累加同
        // blend2（档 1 RGB 因子=档 2 ⇒ 两段合成 RGB 等价证明同式；引擎 α
        // 无下游消费〔84a 事实⑤〕=承载自由度）。
        let shader_alphakey = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("war3-s2-frameui-alphakey"),
            source: wgpu::ShaderSource::Wgsl(Cow::Owned(shader_src(
                format.is_srgb(),
                Some(ref_alphakey),
            ))),
        });
        let pipeline_alphakey = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("war3-s2-frameui-pipeline-alphakey"),
            layout: Some(&pipeline_layout),
            vertex: vertex_state(&shader_alphakey),
            fragment: Some(wgpu::FragmentState {
                module: &shader_alphakey,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: blend2,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        // ADD 档 3（RENDER-EV-90-C；E-0234 表对档 3=(0x302,1)=(SRC_ALPHA,
        // ONE)＝加色——引擎单段 F'=F+src·a）：RGB 因子入 UI 层目标累积；
        // α 通道 (ZERO, ONE)=加色 quad 不贡献覆盖度（引擎 α 无下游消费
        // 〔84a 事实⑤〕=承载自由度）——与覆盖累加（blend2）任意交错序
        // RGB 逐项等价：mode2 先 mode3 后＝target=q1·a1+q2·a2、cov=a1、
        // 合成=q1·a1+q2·a2+S(1−a1)＝引擎 F2；mode3 先 mode2 后＝target=
        // q1·a1+q2·a2(1−a1)＝引擎 F2'。alpha ref 档 3=4＝档 2 同值 ⇒
        // shader 模块复用 blend2。
        let add_blend = Some(wgpu::BlendState {
            color: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::SrcAlpha,
                dst_factor: wgpu::BlendFactor::One,
                operation: wgpu::BlendOperation::Add,
            },
            alpha: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::Zero,
                dst_factor: wgpu::BlendFactor::One,
                operation: wgpu::BlendOperation::Add,
            },
        });
        let pipeline_add = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("war3-s2-frameui-pipeline-add"),
            layout: Some(&pipeline_layout),
            vertex: vertex_state(&shader_blend),
            fragment: Some(wgpu::FragmentState {
                module: &shader_blend,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: add_blend,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        // 合成纯色载体档（`SOLID_FILL_BLEND_MODE`，LMCREATE-W）：同一 blend 着色器
        // （alpha test ref 4/255 同），RGB 因子同档 2；α 通道＝覆盖累加
        // `(ONE, ONE_MINUS_SRC_ALPHA)`——产品两段合成（UI 画入透明目标→
        // `quad::with_blend` `(ONE, ONE_MINUS_SRC_ALPHA)` 叠场景）与原版单段 GL 的
        // RGB 结果相等的充要条件＝目标 α 为覆盖度 `1−Π(1−a_k)`；档 2 单式的 α 自混
        // `a²+d(1−a)` 会让半透纯色叠不透明底残留 `a−a²` 场景渗漏、叠空底只剩 `a²`
        // 覆盖度。带纹理 BLEND quad 的同类渗漏已随 UI-BLEND-A-FIX-W 同式推广修闭
        // （mode 2 α 通道同覆盖累加；修前锚=render_direct_e0216 α 自混 191/t6 对照臂
        // 194/92，随锚重制退役）。α 因子定性精化（RENDER-EV-84a 事实⑤）：引擎
        // 真值=glBlendFunc 非 separate 自混形（静态闭合）；覆盖累加＝两段合成
        // 架构必要承载，非引擎同值承载。
        let blend_solid_fill = Some(wgpu::BlendState {
            color: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::SrcAlpha,
                dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                operation: wgpu::BlendOperation::Add,
            },
            alpha: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::One,
                dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                operation: wgpu::BlendOperation::Add,
            },
        });
        let pipeline_solid_fill = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("war3-s2-frameui-pipeline-solid-fill"),
            layout: Some(&pipeline_layout),
            vertex: vertex_state(&shader_blend),
            fragment: Some(wgpu::FragmentState {
                module: &shader_blend,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: blend_solid_fill,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        // 采样契约单源：E-0223⑤ UI 生产端 flags（LINEAR+单层禁 mip+寻址分流）。
        let sampler = device.create_sampler(&ui_sampler_descriptor(false));
        // 平铺位 0xC → 双轴 REPEAT（缺省 CLAMP_TO_EDGE 同上单源）。
        let sampler_repeat = device.create_sampler(&ui_sampler_descriptor(true));
        Self {
            pipeline,
            pipeline_blend2,
            pipeline_alphakey,
            pipeline_add,
            pipeline_solid_fill,
            bind_group_layout,
            sampler,
            sampler_repeat,
        }
    }

    /// 按逐纹理 AlphaMode 选管（E-0085⑤ 六档域：1=ALPHAKEY（色键 discard
    /// 192/255）/2=BLEND/3=ADD（加色）；0/缺省=不透明——0=DISABLE 引擎双
    /// Disable 面；合成纯色载体档 [`SOLID_FILL_BLEND_MODE`]〔产品内建值，
    /// 非原版枚举〕走载体管线；**4/5（MODULATE/MODULATE2X）＝承载沿留走
    /// 不透明臂**——引擎 RGB 语义=(DST_COLOR,ZERO)→src×dst／(DST_COLOR,
    /// SRC_COLOR)→2·src·dst＝目的缓冲反馈乘（含场景内容），两段合成 UI 层
    /// 目标不含场景＝架构不可达（E-0234 表对档 4/5 在库＋语料零声明，
    /// e0223 消费注记九登记））。
    fn pipeline_for_mode(&self, mode: u8) -> &wgpu::RenderPipeline {
        match mode {
            1 => &self.pipeline_alphakey,
            2 => &self.pipeline_blend2,
            3 => &self.pipeline_add,
            SOLID_FILL_BLEND_MODE => &self.pipeline_solid_fill,
            _ => &self.pipeline,
        }
    }

    /// 单纹理 bind group（寻址按纹理生产端 flags 分流：平铺位→REPEAT——
    /// E-0223⑤；flags 表缺席〔外部手构列表〕＝缺省 0x11=CLAMP_TO_EDGE）。
    /// 全部建组面的单源构造体（刀C：稠密/惰性两入口共用；刀D：直绘跨帧
    /// 缓存路径〔`crate::render::gpu_ui`〕经 pub(crate) 消费）。
    pub(crate) fn bind_group_for_texture(
        &self,
        device: &wgpu::Device,
        tex: &wgpu::Texture,
        flags: u8,
    ) -> wgpu::BindGroup {
        let sampler = if flags & UI_TEXTURE_FLAGS_TILE_BITS != 0 {
            &self.sampler_repeat
        } else {
            &self.sampler
        };
        let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("war3-s2-frameui-bg"),
            layout: &self.bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(sampler),
                },
            ],
        })
    }

    /// 每纹理 bind group（全表稠密面）。[`FramePipeline::render_list_to_rgba8`]
    /// 的共用面；纹理下标越界返回 [`FrameRenderError::TextureMissing`]。
    /// 在窗直绘路径走 [`FramePipeline::bind_groups_for_indices`]（runs 引用
    /// 面惰性建组，刀C）。
    pub fn bind_groups_for(
        &self,
        device: &wgpu::Device,
        list: &DrawList,
        textures: &[wgpu::Texture],
    ) -> Result<Vec<wgpu::BindGroup>, FrameRenderError> {
        check_texture_bounds(list, textures)?;
        let mut bind_groups = Vec::with_capacity(textures.len());
        for (i, tex) in textures.iter().enumerate() {
            let flags = list
                .texture_flags
                .get(i)
                .copied()
                .unwrap_or(UI_TEXTURE_FLAGS_BASE);
            bind_groups.push(self.bind_group_for_texture(device, tex, flags));
        }
        Ok(bind_groups)
    }

    /// 指定下标集的 bind group（runs 引用面惰性建组，资源生命周期刀C）：
    /// `indices` 与返回序一一对应——直绘路径只为
    /// [`run_texture_indices`] 实际引用的纹理建组，未引用表项（atlas 页集
    /// 等）零对象创建。像素契约：未引用纹理的 bind group 属「创建未绑定」
    /// 对象，不创建不改变输出帧（测试承载）。采样器分流/flags 语义与
    /// [`FramePipeline::bind_groups_for`] 单源（[`FramePipeline::
    /// bind_group_for_texture`]）。
    pub fn bind_groups_for_indices(
        &self,
        device: &wgpu::Device,
        list: &DrawList,
        textures: &[wgpu::Texture],
        indices: &[u32],
    ) -> Result<Vec<wgpu::BindGroup>, FrameRenderError> {
        let mut bind_groups = Vec::with_capacity(indices.len());
        for &i in indices {
            let tex = textures
                .get(i as usize)
                .ok_or(FrameRenderError::TextureMissing { index: i })?;
            let flags = list
                .texture_flags
                .get(i as usize)
                .copied()
                .unwrap_or(UI_TEXTURE_FLAGS_BASE);
            bind_groups.push(self.bind_group_for_texture(device, tex, flags));
        }
        Ok(bind_groups)
    }

    /// 在**已开的 render pass** 上按预计算纹理段直绘（直接绘制路径核心，
    /// [`crate::render::gpu_ui`] 消费）：绑定顶点/索引 buffer，逐段换绑+
    /// `draw_indexed`；**逐段按 [`DrawList::texture_modes`] 选管**（段内同
    /// 纹理⇒同 AlphaMode——E-0223 批记录逐纹理携带同构；mode 0=不透明/
    /// 1=ALPHAKEY/2=BLEND/3=ADD/0xff=载体，4/5 沿留走不透明臂）。`bind_groups`＝按下标稀疏表（`textures.len()` 槽位，
    /// `None`=未建组——本帧未引用；run 引用到 `None` 槽＝纹理下标越界，
    /// 返回 [`FrameRenderError::TextureMissing`]）；`modes`＝逐纹理 AlphaMode
    /// 表（短/缺＝全 0）；`runs` 由调用方经 [`texture_runs_into`] 预计算
    /// （painter 序保持）；`index_count`＝已写入索引数（0=仅绑定不绘制）。
    pub fn draw_runs_into_pass(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        runs: &[TextureRun],
        bind_groups: &[Option<wgpu::BindGroup>],
        vertex_buffer: &wgpu::Buffer,
        index_buffer: &wgpu::Buffer,
        index_count: u32,
        modes: &[u8],
    ) -> Result<(), FrameRenderError> {
        pass.set_vertex_buffer(0, vertex_buffer.slice(..));
        pass.set_index_buffer(index_buffer.slice(..), wgpu::IndexFormat::Uint16);
        if index_count == 0 {
            return Ok(());
        }
        for run in runs {
            let bg = bind_groups
                .get(run.texture as usize)
                .and_then(|slot| slot.as_ref())
                .ok_or(FrameRenderError::TextureMissing { index: run.texture })?;
            let mode = modes.get(run.texture as usize).copied().unwrap_or(0);
            pass.set_pipeline(self.pipeline_for_mode(mode));
            pass.set_bind_group(0, bg, &[]);
            let first = run.start * 6;
            let end = first + run.count * 6;
            pass.draw_indexed(first..end.min(index_count), 0, 0..1);
        }
        Ok(())
    }

    /// 把 `list` 光栅化到 `width×height` offscreen 目标并 read back RGBA8
    /// 行主序字节（顶行在前）。`textures` 与 [`DrawList::textures`] 下标对应
    /// （经 [`upload_rgba8_mips`] 上传）。清屏色透明 (0,0,0,0)＝**验证面约定**
    /// （α>0 覆盖度口径的消费方 runtime_host/game_hud 依赖透明底）；呈现环
    /// 清屏契约（不透明黑 0xff000000，E-0142⑦）由 shell `CLEAR_COLOR` 承载，
    /// 直绘路径经 `clear` 参数对拍时取同值。
    ///
    /// 这是**离屏+read back 验证面**（WARP 逐位口径，ADR-0002 审定点②）；
    /// 在窗/任意目标直绘（无 read back）走 [`crate::render::gpu_ui`]。
    pub fn render_list_to_rgba8(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        list: &DrawList,
        textures: &[wgpu::Texture],
        width: u32,
        height: u32,
    ) -> Result<Vec<u8>, FrameRenderError> {
        // 顶点/索引（CPU 预换算 NDC；像素空间顶行在上）。
        let (verts, indices) = assemble_quad_geometry(list, width as f32, height as f32);
        let vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-s2-frameui-vb"),
            size: verts.len().max(1) as u64 * 4,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let index_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-s2-frameui-ib"),
            size: indices.len().max(1) as u64 * 2,
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        if !verts.is_empty() {
            let mut bytes = Vec::with_capacity(verts.len() * 4);
            for f in &verts {
                bytes.extend_from_slice(&f.to_le_bytes());
            }
            queue.write_buffer(&vertex_buffer, 0, &bytes);
        }
        if !indices.is_empty() {
            let mut bytes = Vec::with_capacity(indices.len() * 2);
            for i in &indices {
                bytes.extend_from_slice(&i.to_le_bytes());
            }
            queue.write_buffer(&index_buffer, 0, &bytes);
        }
        // 每纹理 bind group（寻址按生产端 flags 分流——共用面，见
        // bind_groups_for）。
        let bind_groups = self.bind_groups_for(device, list, textures)?;
        let format = wgpu::TextureFormat::Rgba8Unorm;
        let target = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("war3-s2-frameui-offscreen"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("war3-s2-frameui-enc"),
        });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("war3-s2-frameui-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &target.create_view(&wgpu::TextureViewDescriptor::default()),
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.0,
                            g: 0.0,
                            b: 0.0,
                            a: 0.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                    depth_slice: None,
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_vertex_buffer(0, vertex_buffer.slice(..));
            pass.set_index_buffer(index_buffer.slice(..), wgpu::IndexFormat::Uint16);
            for (i, quad) in list.quads.iter().enumerate() {
                let bg = bind_groups.get(quad.texture as usize).ok_or(
                    FrameRenderError::TextureMissing {
                        index: quad.texture,
                    },
                )?;
                let mode = list
                    .texture_modes
                    .get(quad.texture as usize)
                    .copied()
                    .unwrap_or(0);
                pass.set_pipeline(self.pipeline_for_mode(mode));
                pass.set_bind_group(0, bg, &[]);
                pass.draw_indexed((i * 6) as u32..(i * 6 + 6) as u32, 0, 0..1);
            }
        }
        let bytes_per_row = width * 4;
        let padded = bytes_per_row.next_multiple_of(256);
        let readback = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-s2-frameui-readback"),
            size: (padded as u64) * height as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &target,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &readback,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded),
                    rows_per_image: None,
                },
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
        queue.submit(Some(encoder.finish()));
        let slice = readback.slice(..);
        slice.map_async(wgpu::MapMode::Read, |_| {});
        device
            .poll(wgpu::PollType::Wait {
                submission_index: None,
                timeout: None,
            })
            .map_err(|_| FrameRenderError::MapFailed)?;
        let data = slice
            .get_mapped_range()
            .map_err(|_| FrameRenderError::MapFailed)?;
        let mut out = Vec::with_capacity((bytes_per_row * height) as usize);
        for row in 0..height as usize {
            let start = row * padded as usize;
            out.extend_from_slice(&data[start..start + bytes_per_row as usize]);
        }
        drop(data);
        readback.unmap();
        Ok(out)
    }
}

// ---------------------------------------------------------------------------
// 提交带审计面（E-0234 提交带班消费——2026-11-15 审计刀；从 DrawList 派生
// 原版提交记账的等价形状，纯函数零 wgpu 路径改动）
// ---------------------------------------------------------------------------

/// 单纹理段的原版绘制调用形状（E-0234 k..l 事实2 GL 槽 28 发射面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SubmitRunAuditE0234 {
    /// [`DrawList::textures`] 下标。
    pub texture: u32,
    /// `mode=PRIM_GL_MODE[TRIANGLES]=4`（GL_TRIANGLES）。
    pub mode: u32,
    /// 索引数＝段内 quad 数×6（E-0224③ 六索引模板 {0,1,2,0,2,3}=两三角）。
    pub index_count: u32,
    /// 索引型恒 0x1403=GL_UNSIGNED_SHORT（u16 索引域）。
    pub index_type: u32,
    /// glFinish 门读数（`[0x504]&0x20==0`→开——模型输入，设备域供给）。
    pub finish_gate_open: bool,
}

/// 一帧 DrawList 的原版提交记账审计（基类统计域+逐段发射形状）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SubmitAuditE0234 {
    /// 基类统计（`SubmitBandStats`：+0x5c 绘制数/+0x60 图元数/+0x64 调用数）。
    pub stats: crate::render::device::SubmitBandStats,
    /// 逐纹理段发射形状（painter 序=texture_runs 产出序）。
    pub runs: Vec<SubmitRunAuditE0234>,
}

/// 从 DrawList 派生原版提交记账等价形状（E-0234 提交带班证据链：
/// 每帧一次提交区间 `band_begin(1)`；每连续同纹理段一次纹理提交
/// `tex_submit_stage(TRIANGLES, 段×6)`+`core`（图元=段×2——六索引/3）；
/// 发射面=GL 槽 28 形状〔mode/count/0x1403〕。**审计派生面，非 wgpu 路径
/// 仪表化**——重建管线自身的绘制经 wgpu；本函数镜像原版记账代数）。
/// `flag_504_20`=glFinish 门设备读数（输入供给）。
pub fn submit_audit_e0234(list: &DrawList, flag_504_20: bool) -> SubmitAuditE0234 {
    use crate::render::device::{gl_draw_elements_e0234, PrimKind};
    let mut audit = SubmitAuditE0234::default();
    audit.stats.band_begin_05c(1); // 提交区间进（帧一次）
    for run in texture_runs(list, MAX_QUADS_PER_BATCH) {
        let index_count = run.count * 6;
        audit
            .stats
            .tex_submit_stage_074_078(PrimKind::Triangles as u32, index_count);
        let _ = audit.stats.tex_submit_core_060_064(); // 域内恒 Some
        let call = gl_draw_elements_e0234(
            PrimKind::Triangles as u32,
            index_count,
            run.start * 6, // 帧内索引元素偏移（设备指针域=模型输入注记）
            flag_504_20,
        )
        .expect("TRIANGLES 恒域内");
        audit.runs.push(SubmitRunAuditE0234 {
            texture: run.texture,
            mode: call.mode,
            index_count: call.count,
            index_type: call.index_type,
            finish_gate_open: call.finish_gate_open,
        });
    }
    audit
}
