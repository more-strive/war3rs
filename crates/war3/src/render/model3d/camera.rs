//! 模型相机、键轨与视图投影。

use crate::model::Camera;

use super::pipeline::uniform_bytes;
use super::Model3dRenderer;

/// 列主序 4×4（wgpu uniform 布局）。
pub type Mat4 = [f32; 16];

pub fn mat_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [0.0f32; 16];
    for c in 0..4 {
        for r in 0..4 {
            out[c * 4 + r] = a[r] * b[c * 4]
                + a[4 + r] * b[c * 4 + 1]
                + a[8 + r] * b[c * 4 + 2]
                + a[12 + r] * b[c * 4 + 3];
        }
    }
    out
}

/// 透视（OpenGL 裁剪空间约定；fov=垂直弧度）。工程承载——原版相机支
/// 透视构造器见 [`perspective_e0295`]（E-0295⑥⑦）。
pub fn perspective(fov: f32, aspect: f32, near: f32, far: f32) -> Mat4 {
    let f = 1.0 / (fov / 2.0).tan();
    let nf = 1.0 / (near - far);
    [
        f / aspect,
        0.0,
        0.0,
        0.0,
        0.0,
        f,
        0.0,
        0.0,
        0.0,
        0.0,
        (far + near) * nf,
        -1.0,
        0.0,
        0.0,
        2.0 * far * near * nf,
        0.0,
    ]
}

/// E-0295②：层插入缺省宿主矩形 `DAT_6f964260`＝{0,0,1,1}（read_bytes 64B
/// 直证，其后即字符串区）——w30 刀10 曾以它钉定角层带正交域的字节级锚。
/// **2026-12-01 E-0306 勘误落定**：角层模型 authored 坐标域＝屏矩形 UI 域
/// x∈[0,0.8]、y∈[0,0.6]（事实②：`TopRightPanel-Expansion` G[01] x∈[0.785,0.800]
/// y∈[0,0.600]、TopLeft G[05] x∈[−0.003,0.0116]——原版右缘竖条贴屏幕右缘），
/// 角层正交域不再从本矩形导出（消费刀＝menuflow/window.rs 角层支
/// `ortho_e0233(0,0.8,0,0.6,500,−500)`；详 `e0306.md` 契约 5、`e0233.md`
/// 勘误落定注记）。字节锚事实本身保留（运行期帧矩形值仍属读点配方）。
pub const LAYER_DEFAULT_HOST_RECT_E0295: [f32; 4] = [0.0, 0.0, 1.0, 1.0];

/// E-0295⑥⑦：`FUN_6f0d31d0` 透视构造器公式转录（体级字节直证）。
/// 与 [`perspective`]（GL 式工程承载）两处差异：
/// - fov 修正式：`tan_half = tan(p1·0.5/√(p2²+1))`——原版以
///   `1/√(aspect²+1)` 因子修正 fov 域（**p2=帧 rect 宽/高**——E-0295
///   增补注记五勘误候选〔w51：`FUN_6f190210` asm 字节公式
///   `([rect+0xc]−[rect+4])/([rect+8]−[rect])`=X 界/Y 界；原⑥注文
///   「高/宽」作废——对角 fov 语义仅 w/h 读法自洽〕，实参序
///   `FUN_6f0d31d0(+0x114, aspect, +0xcc, +0xac)`）；
/// - z 域 D3D 型：`m[11]=+1`、`m[10]=(n+f)/(f−n)`、`m[14]=−2fn/(f−n)`。
/// **已接线**（w46 消费刀+w51 aspect 轴序勘正落地）：fov 单位域闭
/// （E-0297⑱——+0x114=CAMS FieldOfView 位级浮点零换算）⇒
/// [`bg_camera_mvp_e0295`]/[`Model3dRenderer::set_camera`] 菜单背景
/// 相机支消费本式。
pub fn perspective_e0295(fov_param: f32, w_over_h: f32, near: f32, far: f32) -> Mat4 {
    let k = (1.0 / (w_over_h * w_over_h + 1.0).sqrt()) * fov_param * 0.5;
    let t = k.tan();
    let nf = 1.0 / (far - near);
    [
        1.0 / (t * w_over_h),
        0.0,
        0.0,
        0.0,
        0.0,
        1.0 / t,
        0.0,
        0.0,
        0.0,
        0.0,
        (near + far) * nf,
        1.0,
        0.0,
        0.0,
        far * -2.0 * near * nf,
        0.0,
    ]
}

/// D3D 前向 view 基（w46 消费刀承载面）：与 [`look_at_z_up`]（GL 约定，
/// view −z 前向）**同 x/y 行、第三行取反**（z 行=前向 `at−eye`）——
/// `perspective_e0295` 的 `m[11]=+1`（D3D z 域，可见区 z_view∈[n,f]>0）
/// 在矩阵代数上强制前向=+z；x/y 行保持 ⇒ 屏幕方位不变（无镜像/翻转）。
/// **w51 契约对合（E-0295 增补注记五·事实⑮）**：原版基构造器
/// `FUN_6f0d2ad0`（f=norm(at−eye)、s=norm(cross(f,up))、u=norm(cross(s,f))，
/// 行=(s,u,f)，平移=尾调 FUN_6f1ab2d0 写 −(s,u,f)·eye）与本式**逐元素
/// 等价**（up∥ẑ 前提——up 源域=未决④，缺省 (0,0,0,1) 型假设承载）⇒
/// view 基非根因，本刀不改基；等价性由
/// `view_basis_FUN_6f0d2ad0_contract_e0295w51` 测试锁定。
/// 消费方= [`bg_camera_mvp_e0295`]（菜单背景支）。
pub fn look_at_d3d_z_up(eye: [f32; 3], at: [f32; 3]) -> Mat4 {
    let gl = look_at_z_up(eye, at);
    // 第三行（index 2/6/10）与平移 z 项（index 14）取反；x/y 行与列 3 不动。
    let mut m = gl;
    m[2] = -m[2];
    m[6] = -m[6];
    m[10] = -m[10];
    m[14] = -m[14];
    m
}

/// 菜单背景相机 MVP（w46 消费刀+w51 aspect 轴序勘正，单一源）：
/// `透视×相机基`复合（E-0295⑦——`mat_mul(P, V)` 列主序）＝
/// [`perspective_e0295`]（原版 `FUN_6f0d31d0`：fov 修正式+D3D z 域
/// 〔**2026-11-25 勘正**：原注「wgpu NDC z∈[0,1] 同形」不成立——z 行是
/// GL 域式（z/w∈[−1,+1]），须经 [`ndc_z_unit_range`] 适配〕）×
/// [`look_at_d3d_z_up`]（≡原版
/// `FUN_6f0d2ad0` 基，见其注记）。fov/near/far=相机记录域直传
/// （E-0297⑮⑱：CAMS 三 float 零换算；near=文件域，见 [`SceneCamera`]）；
/// **aspect＝帧 rect 宽/高＝运行期宿主客户区值**（E-0295 事实⑮——
/// `FUN_6f0d31d0(+0x114, aspect, …)` p2 即帧 rect 宽/高；取证基准
/// 800/600＝装配缺省，**2026-12-04 拉伸跟随刀参数化**：调用方传实际
/// 宽高〔E-0295 增补注记五勘误候选——w46 的 600/800 高/宽读法致
/// vFOV/hFOV 双倒置 ~48°/~37° vs 原版 36°/46.8°，w51 asm 字节公式
/// 直证后勘正〕）。[`Model3dRenderer::set_camera`] 消费面；
/// 世界场景相机（E-0254 域）不经此面。
pub fn bg_camera_mvp_e0295(camera: &SceneCamera, aspect: f32) -> Mat4 {
    ndc_z_unit_range(&mat_mul(
        &perspective_e0295(camera.fov, aspect, camera.near, camera.far),
        &look_at_d3d_z_up(camera.eye, camera.at),
    ))
}

/// NDC z 域适配（2026-11-25 勘误，随 near=文件域消费勘误连带）：原版
/// `FUN_6f0d31d0` 的 z 行是 GL 域式（`z/w=(n+f)/(f−n)−2fn/((f−n)·z_view)`，
/// 可见区映 **[−1,+1]**）而 `m[11]=+1`（w=+z_view）。wgpu 裁剪体 z/w∈
/// **[0,1]**——原样送入则 z/w<0 的视段（视深 n..2fn/(n+f)）被近平面裁掉，
/// 等效近裁剪落在 `2fn/(n+f)`（n=100→199.7；n=331→659.0）而非 n。本函数
/// 做域变换 `z'=(z+w)/2`（行 2 ← 0.5·行 2+0.5·行 3）：可见区精确映到
/// [0,1]、近裁剪=n、远裁剪=f；x/y/w 行不动（屏幕方位与深度序不变，仅
/// 近平面与深度精度归位）。纯坐标域换算（证据矩阵式×后端裁剪体语义），
/// 不含行为参数；原版 GL 装载翻转支（`FUN_6f0f1010`，E-0254 事实C）的
/// 最终深度域归属=沿留未决，不影响「可见区映满深度域」这一等价性。
pub fn ndc_z_unit_range(m: &Mat4) -> Mat4 {
    let mut out = *m;
    for c in 0..4 {
        out[c * 4 + 2] = 0.5 * m[c * 4 + 2] + 0.5 * m[c * 4 + 3];
    }
    out
}

/// 正交投影（FUN_6f0d30f0 转录——E-0216④/E-0233③/E-0293②：16 float 列主
/// `m0=2/(x1−x0)、m12=−(x0+x1)/(x1−x0)、m5/m13 同构 y、m10/m14 同构 z、
/// m15=1 余 0`）。z 约定两站（E-0233 第 72 轮增补节勘正——旧注「两条 z 约定
/// 并存」作废）：**合成站**（`FUN_6f175550` 层遍历二，实参 `(层矩形, 0, 500)`，
/// z∈[0,500]）随后被**帧站**（CSpriteFrame 槽 11，(c1−cx,…,−500,+500) 再 z 列
/// ×−1 ⇒ NDC z=−z/500，z=+500 最近）完整重装覆盖——三层帧的最终变换取帧站
/// （E-0304 增补六 事实㊳）。消费形：角层＝`ortho(0,0.8,0,0.6,500,−500)`＋
/// [`ndc_z_unit_range`]（menuflow/window.rs；E-0306 契约 5）。
pub fn ortho_e0233(x0: f32, x1: f32, y0: f32, y1: f32, z0: f32, z1: f32) -> Mat4 {
    let mut m = [0.0f32; 16];
    m[0] = 2.0 / (x1 - x0);
    m[5] = 2.0 / (y1 - y0);
    m[10] = 2.0 / (z1 - z0);
    m[12] = -(x0 + x1) / (x1 - x0);
    m[13] = -(y0 + y1) / (y1 - y0);
    m[14] = -(z0 + z1) / (z1 - z0);
    m[15] = 1.0;
    m
}

/// lookAt（Z 轴向上=war3 模型空间）。
pub fn look_at_z_up(eye: [f32; 3], at: [f32; 3]) -> Mat4 {
    let sub = |a: [f32; 3], b: [f32; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let norm = |v: [f32; 3]| {
        let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        [v[0] / l, v[1] / l, v[2] / l]
    };
    let cross = |a: [f32; 3], b: [f32; 3]| {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    };
    let zax = norm(sub(eye, at));
    let xax = norm(cross([0.0, 0.0, 1.0], zax));
    let yax = cross(zax, xax);
    [
        xax[0],
        yax[0],
        zax[0],
        0.0,
        xax[1],
        yax[1],
        zax[1],
        0.0,
        xax[2],
        yax[2],
        zax[2],
        0.0,
        -(xax[0] * eye[0] + xax[1] * eye[1] + xax[2] * eye[2]),
        -(yax[0] * eye[0] + yax[1] * eye[1] + yax[2] * eye[2]),
        -(zax[0] * eye[0] + zax[1] * eye[1] + zax[2] * eye[2]),
        1.0,
    ]
}

// ─────────────────────────
// E-0276 事实⑤ 消费：CAMS ctor 缺省（结构化钉值；未证域不进产品承载）
// ─────────────────────────

/// CAMS 运行期对象 ctor VA（FUN_6f837400——E-0235 未决10 收口）。
pub const CAMS_CTOR: u32 = 0x6f83_7400;
/// ctor 缺省 +0x60（0x447a0000=1000.0f——三 f32 域 {+0x5c,+0x60,+0x64}
/// 之二）。**语义勘正（2026-11-25，E-0295 事实⑱⑳）**：三 f32=fov/far/
/// near——本域=**far** 缺省（旧注「字段名未证」销案）。
pub const CAMS_CTOR_F32_0X60: f32 = 1000.0;
/// ctor 缺省 +0x64（0x41000000=8.0f——同域之三）=**near** 缺省（语义
/// 勘正同上；`SceneCamera::from_first` 文件域非正时的工程守卫值）。
pub const CAMS_CTOR_F32_0X64: f32 = 8.0;
/// ctor 四键轨槽头缺省 lineType（{+0x78,+0x90,+0xb4,+0xcc}=
/// {2,0xffffffff}×4——KCTR/KTTR/KCRL/KCVS；**2=Hermite**，E-0276 事实①
/// 基表勘正后口径）。
pub const CAMS_CTOR_TRACK_LINE_TYPE: u32 = 2;
/// ctor 四键轨槽头缺省 globalSeqId（0xffffffff=非全局序列）。
pub const CAMS_CTOR_TRACK_GSEQ_NONE: u32 = 0xffff_ffff;

/// 相机参数（CAMS[0] 消费形）。
///
/// **near/far=文件域零换算（2026-11-25 勘误·E-0295 事实⑱⑳+E-0297 运行期
/// 注记三）**：转换站 `FUN_6f13f240` 把 CAMS 节点三浮点 MOVSS 直传——
/// +0x5c=fov（轨 #4→+0x114）、+0x60=far（轨 #2→+0xac）、+0x64=near
/// （轨 #3→+0xcc）；运行期 `CCamera` 全字段转储实证 `_exp` 相机
/// +0xcc=**331.0**（文件域）/+0xac=70000.0。旧 `CAMERA_NEAR_RUNTIME_100`
/// （near=100「引擎侧常量」）=E-0297 运行期注记二**误读 +0x8c**（轨 id1
/// ctor 缺省 100.0，非近裁剪域）——本刀退役。文件域非正=不可用值，
/// 近裁剪落 ctor 缺省钉值 [`CAMS_CTOR_F32_0X64`]（工程守卫，语料零触：
/// `_exp`=331/基档=500）。
pub struct SceneCamera {
    pub eye: [f32; 3],
    pub at: [f32; 3],
    pub fov: f32,
    pub near: f32,
    pub far: f32,
}

impl SceneCamera {
    pub fn from_first(cam: &Camera) -> Self {
        Self {
            eye: cam.position,
            at: cam.target,
            fov: if cam.fov > 0.0 { cam.fov } else { 0.54 },
            near: if cam.near_clip > 0.0 {
                cam.near_clip
            } else {
                CAMS_CTOR_F32_0X64
            },
            far: if cam.far_clip > 0.0 {
                cam.far_clip
            } else {
                35000.0
            },
        }
    }

    /// 按时间采样模型相机键轨（P2 摄像机刀·镜头动画面：E-0235 刀5 消费+
    /// **E-0276 事实①基表升级**——KCTR/KTTR dim3 位移键轨经 [`sample_track`](crate::render::anima::sample_track) 基表求值〔lineType 2=Hermite/3=Bezier 真切线域；
    /// 真档锚 MainMenu3d KTTR=lt3 Bezier〕，f0=[0,0,0] 语料互证=相对偏移
    /// 加法承载；KCRL/KCVS dim1 只读投影进 [`CameraAnimFace`]——roll 无
    /// 矩阵消费面（未证），KCVS 语料零样本）。t=毫秒（KeyFrameF32.time
    /// u32 域）。
    pub fn animated_from(cam: &Camera, t_ms: f32) -> (Self, CameraAnimFace) {
        let mut eye = cam.position;
        let mut at = cam.target;
        let mut face = CameraAnimFace::default();
        if let Some(k) = &cam.translation {
            if let Some(v) = crate::render::anima::sample_track(k, t_ms).get(0..3) {
                for i in 0..3 {
                    eye[i] += v[i];
                }
                face.translation_sampled = true;
            }
        }
        if let Some(k) = &cam.target_translation {
            if let Some(v) = crate::render::anima::sample_track(k, t_ms).get(0..3) {
                for i in 0..3 {
                    at[i] += v[i];
                }
                face.target_translation_sampled = true;
            }
        }
        face.roll = cam
            .roll
            .as_ref()
            .and_then(|k| crate::render::anima::sample_track(k, t_ms).first().copied());
        face.visibility = cam
            .visibility
            .as_ref()
            .and_then(|k| crate::render::anima::sample_track(k, t_ms).first().copied());
        let mut s = Self::from_first(cam);
        s.eye = eye;
        s.at = at;
        (s, face)
    }
}

/// 相机键轨动画投影（KCRL/KCVS dim1——矩阵消费面未证，只读承载）。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct CameraAnimFace {
    /// KCRL roll 采样值（无键轨=None）。
    pub roll: Option<f32>,
    /// KCVS 可见性采样值（语料零样本——通道承载）。
    pub visibility: Option<f32>,
    pub translation_sampled: bool,
    pub target_translation_sampled: bool,
}

impl Model3dRenderer {
    /// 相机更新（E-0276 相机键轨消费·w30 刀8：KCTR/KTTR 逐帧采样后重写
    /// 全档 uniform 的 MVP+tone 对——alpha_ref 按档保持）。角层零相机模型
    /// 不经此面（固定相机工程承载维持）。**w46 消费刀+w51 勘正**：投影=
    /// [`bg_camera_mvp_e0295`]（原版 `FUN_6f0d31d0` 公式面〔E-0297⑤〕
    /// ×fov 单位域〔E-0297⑱：CAMS FieldOfView 位级浮点零换算〕×aspect
    /// 宽/高轴序〔E-0295 增补注记五勘误候选〕接线
    /// ——GL 式泛型 [`perspective`] 退役出此面）。**aspect 参数化
    /// （2026-12-04 拉伸跟随刀）**：E-0295⑮ p2=帧 rect 宽/高——运行期
    /// 宿主客户区值（调用方传 surface 宽/高；旧恒 800/600=取证基准值，
    /// 拉伸后背景恒按 4:3 投影=用户实测「有的元素不随窗口缩放」缺陷面）。
    pub fn set_camera(&mut self, camera: &SceneCamera, aspect: f32) {
        self.camera_view = look_at_d3d_z_up(camera.eye, camera.at);
        self.camera_proj = ndc_z_unit_range(&perspective_e0295(
            camera.fov,
            aspect,
            camera.near,
            camera.far,
        ));
        let mvp = mat_mul(&self.camera_proj, &self.camera_view);
        self.set_view_proj(&mvp, camera.near, camera.far);
        if let Some(p2) = &mut self.particles2 {
            p2.sync_uniforms(self.camera_proj, self.fog, self.shading_on);
        }
    }

    /// 直给视图-投影（E-0233① 收口+E-0216④ 消费·w30 刀10：band 层正交
    /// 路）。**2026-12-01 E-0306 勘误落定（M9 消费刀已改述）**：角层坐标域
    /// ＝屏矩形 UI 域 x∈[0,0.8]、y∈[0,0.6]（旧注「authored 于 x/y∈[0,1]
    /// 归一化屏幕域」作废——E-0306 事实②字节面）；z 行＝引擎帧站投影
    /// （`ortho_e0233(0,0.8,0,0.6, 500, −500)` 的 m10/m14 与帧站逐值相同，
    /// NDC z=−z/500、模型 z 越大越近——E-0304 增补六 事实㊳；合成站
    /// `ortho(…,0,500)` 被帧站覆盖，不是三层帧的最终变换）。消费方=
    /// menuflow/window.rs 角层支（经 [`ndc_z_unit_range`] 适配 wgpu 裁剪体）。
    /// tone_near/tone_far=uniform 布局兼容参数（E-0274③
    /// 调制消费刀后片元不再消费——布局与写侧 ABI 保持，缺省恒等承载
    /// 见 fs 注释）。
    pub fn set_view_proj(&mut self, mvp: &Mat4, tone_near: f32, tone_far: f32) {
        self.mvp = *mvp;
        for (i, (state, _)) in self.pipelines.iter().enumerate() {
            let udata = uniform_bytes(
                mvp,
                tone_near,
                tone_far,
                state.alpha_ref(),
                self.fog.as_ref(),
            );
            self.queue.write_buffer(&self.mode_uniforms[i], 0, &udata);
        }
        self.tone_near = tone_near;
        self.tone_far = tone_far;
    }

    /// 构造相机视角的单模型 MVP（=构造期 uniforms 同式——单/多实例组合
    /// 同源；宽高比 800/600 与构造面一致）。
    pub fn view_proj_of(camera: &SceneCamera) -> Mat4 {
        mat_mul(
            &perspective(camera.fov, 800.0 / 600.0, camera.near, camera.far),
            &look_at_z_up(camera.eye, camera.at),
        )
    }
}
