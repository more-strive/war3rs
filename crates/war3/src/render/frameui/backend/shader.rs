//! FramePipeline WGSL 着色器源与 alpha test 阈值模板。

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
pub(super) fn shader_src(srgb_target: bool, alpha_test: Option<f32>) -> String {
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
