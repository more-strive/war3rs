//! E-0302 第 59 轮修订契约 7／9／10＋第 62 轮增补契约 9 消费：看板参考向量、看板四臂、旗标位 0x40 修正
//! （`anima.rs` 已超 1000 行——新增代码落本子模块；纯消费零新取证）。
//!
//! **证据契约（`docs/evidence/e0302.md`「落码契约（第 59 轮修订）」9／10、「落码契约（第 62 轮增补）」9）**：
//! - 参考向量（契约 9）：`v = target − eye`（当前帧相机对，模型根空间）；`|v|² ≥ 2⁻²²` ⇒ `c = v/|v|`，否则
//!   `c = v`；无 CAMS 的界面态 `c = (0,0,−1)`（0 路 eye=(0,0,1)、target=(0,0,0)，事实㉘）。
//! - 数值约定：引擎 12 浮点行主序 3×4（行向量约定：行 0..2＝基向量、行 3＝平移）＝本模块 [`Row34`]；与产品
//!   [`Xform`]（列主序 4×4）的关系 `R[i*3+j] = X[i*4+j]`（引擎行 i＝产品的第 i 基向量列）、`R[9+k] = X[12+k]`；
//!   与 [`PaletteEntry`] 是同一数列（经 [`super::xform_to_palette_entry`]）。
//! - 看板四臂（事实⑭；分派＝节点旗标字节 `&0x38`，跳转表 `@0x6f77fcbc`）：`M`＝进入臂时的栈顶、
//!   `D=diag(|M行0|,|M行1|,|M行2|)`，结果只换 3×3（`N·D`）、平移行保留（[`billboard_arm`]）——
//!   - `0x08`：`f=normalize(M行0)`、`r=normalize(cross(−c,f))`、`u=cross(f,r)`，`N={f;u;r}`；
//!   - `0x10`：`f=normalize(M行1)`，余同，`N={u;f;r}`；
//!   - `0x20`：`n=normalize((−c.x,c.y,0))`，`N={(n.x,−n.y,0);(n.y,n.x,0);(0,0,1)}`；
//!   - `0x38`：`i=−c`（不归一化）、`o2=normalize((−i.y,i.x,0))`、`o3=cross(i,o2)`，`N={i;o2;o3}`；
//!   - 其余（含仅 0x40）无看板。施加位＝[`super::node_step`]（`0x08／0x10／0x20` 在旋转体之后、`0x38` 在之前）。
//! - 旗标位 0x40（契约 10；事实⑱，消费体 `FUN_6f77e210`，在 `T(−P)` 之后、调色板拷贝之前）：先 `b450`
//!   （栈顶 ← {根单位行}·D——引擎行 i 的 j 分量 ← normalize(根行)_i[j] × |栈顶行 j|；产品形＝列 i 的 j 分量 ←
//!   normalize(根列_i)[j] × |当前列 j|），再平移行 `x −= c.x×10`、`y −= c.y×10`、`z = 根平移行z − c.z×10`
//!   （[`lock_z_fix`]）。
//! - 验收：`tests/anima_billboard_e0302.rs`（`evidence/summaries/e0302-billboard-emu.txt` J／K 节、
//!   `e0302-billboard-chain.txt` C／D 节、`e0302-billboard-fixed.txt` B–E 节的引擎真实执行读数）。
//!
//! **边界（如实，未证处不建模）**：「不继承」臂（旗标低三位）与门二支不进菜单契约（契约 12）；相机锚定位 0x80
//! （`FUN_6f77e020`）不在证据面。世界骨架按事实 69 绑定旗标，菜单仍沿用文件值（语料两档见 K 节）。
//! 参考向量零向量时各臂归一化的结果是语料外输入
//! （引擎出 inf／NaN），产品同样不设防。

use super::{PaletteEntry, Xform, IDENTITY};

/// E-0302 事实 69，FUN_6f775d10。文件标志与节点 +0xb1 的朝向位编码不同。
fn bound_flags(raw: u32) -> u32 {
    let arm = if raw & 8 != 0 {
        0x38
    } else if raw & 0x10 != 0 {
        8
    } else if raw & 0x20 != 0 {
        0x10
    } else if raw & 0x40 != 0 {
        0x20
    } else {
        0
    };
    (raw & 0x87) | arm
}

#[test]
fn world_node_flag_priority() {
    // E-0302 事实 69，0x6f775d12..56，低三位和 bit7 直传。
    for (raw, arm) in [
        (0, 0),
        (8, 0x38),
        (0x10, 8),
        (0x20, 0x10),
        (0x40, 0x20),
        (0x78, 0x38),
        (0x70, 8),
        (0x60, 0x10),
    ] {
        assert_eq!(bound_flags(0x187 | raw), 0x87 | arm);
    }
}

impl super::Skeleton {
    /// 世界模型的绑定入口。保留 MDX 原记录，只有骨架自持的副本用运行期旗。
    pub(in crate::render) fn build_world(model: &crate::model::MdlxModel) -> Self {
        let mut sk = Self::build(model);
        for node in &mut sk.nodes {
            node.flags = bound_flags(node.flags);
        }
        // E-0302 事实 65，FUN_6f7753f0，E-0235 GEOA +0x34 bit0。
        for bone in &model.bones {
            if model
                .geoset_animations
                .get(bone.tail[1] as usize)
                .is_some_and(|g| g.flags & 1 != 0)
            {
                if let Ok(i) = sk.band_ids.binary_search(&bone.node.object_id) {
                    sk.nodes[i].flags |= 0x40;
                }
            }
        }
        sk
    }
}

/// 引擎式 12 浮点行主序 3×4（行向量约定：行 0..2＝基向量，行 3＝平移）。
pub type Row34 = [f32; 12];

/// 无 CAMS 的界面态参考向量（第 62 轮事实㉘：0 路 eye=(0,0,1)、target=(0,0,0) ⇒ `c＝normalize(target−eye)`）。
pub const NO_CAMERA_C: [f32; 3] = [0.0, 0.0, -1.0];
/// 参考向量归一化门（`FUN_6f77cc30`：`|v|² ≥ [0x6f95a884]`＝2⁻²² 才归一化）。
const REF_EPS: f32 = 2.384_185_8e-7;
/// 旗标位 0x40 修正的平移系数（`FUN_6f77e210`：`[0x6f97b4a0]`＝10.0f）。
const LOCK_Z_OFFSET: f32 = 10.0;

/// 逐帧看板输入（契约 9／10）：参考向量＋模型世界矩阵。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Facing {
    /// 参考向量 c（模型根空间）。
    pub c: [f32; 3],
    /// 模型世界矩阵（行走器入口的矩阵栈顶＝根节点的父矩阵；其各行单位向量与平移行供旗标位 0x40 修正读取——
    /// `FUN_6f77a650` 的备份窗口）。菜单路径恒等。
    pub root: Xform,
}

/// 契约 9：`v = target − eye`；`|v|² ≥ 2⁻²²` ⇒ `v/|v|`，否则保持差值。
pub fn reference_vector(eye: [f32; 3], target: [f32; 3]) -> [f32; 3] {
    let v = [target[0] - eye[0], target[1] - eye[1], target[2] - eye[2]];
    let n2 = v[0] * v[0] + v[1] * v[1] + v[2] * v[2];
    if n2 >= REF_EPS {
        let inv = 1.0 / n2.sqrt();
        [v[0] * inv, v[1] * inv, v[2] * inv]
    } else {
        v
    }
}

impl Facing {
    /// 有 CAMS：当前帧相机对（产品 `SceneCamera` 的 eye／at——相机键轨采样值加静态偏移，模型根空间）。
    pub fn camera(eye: [f32; 3], target: [f32; 3]) -> Self {
        Self {
            c: reference_vector(eye, target),
            root: IDENTITY,
        }
    }

    /// 无 CAMS 的界面态：`c = (0,0,−1)`。
    pub fn no_camera() -> Self {
        Self {
            c: NO_CAMERA_C,
            root: IDENTITY,
        }
    }

    /// 换模型世界矩阵（菜单路径不用；对拍引擎「根矩阵」向量时给非恒等根）。
    pub fn with_root(self, root: &Xform) -> Self {
        Self {
            root: *root,
            ..self
        }
    }

    pub fn reference(&self) -> [f32; 3] {
        self.c
    }
}

/// 列主序 4×4 → 引擎式行主序 3×4。
pub fn xform_to_row34(m: &Xform) -> Row34 {
    let mut r = [0.0; 12];
    for i in 0..3 {
        for j in 0..3 {
            r[i * 3 + j] = m[i * 4 + j];
        }
    }
    r[9..12].copy_from_slice(&m[12..15]);
    r
}

/// 引擎式行主序 3×4 → 列主序 4×4。
pub fn row34_to_xform(r: &Row34) -> Xform {
    let mut m = IDENTITY;
    for i in 0..3 {
        for j in 0..3 {
            m[i * 4 + j] = r[i * 3 + j];
        }
    }
    m[12..15].copy_from_slice(&r[9..12]);
    m
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn unit(v: [f32; 3]) -> [f32; 3] {
    let inv = 1.0 / (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    [v[0] * inv, v[1] * inv, v[2] * inv]
}

fn row(m: &Row34, i: usize) -> [f32; 3] {
    [m[i * 3], m[i * 3 + 1], m[i * 3 + 2]]
}

fn len(v: [f32; 3]) -> f32 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

/// 引擎式行主序 3×4 积 `a·b`（`FUN_6f1aa2b0`：out=A·B，A 平移行＝0 ⇒ 原平移行保留）。
pub(super) fn mul_rows(a: &Row34, b: &Row34) -> Row34 {
    let mut o = [0.0; 12];
    for i in 0..3 {
        for j in 0..3 {
            o[i * 3 + j] = a[i * 3] * b[j] + a[i * 3 + 1] * b[3 + j] + a[i * 3 + 2] * b[6 + j];
        }
    }
    o[9..12].copy_from_slice(&b[9..12]);
    o
}

/// 行向量约定下的旋转施加 `M ← S(q)·M`（`FUN_6f1aac70`；S＝`quat_to_mat3` 的同一数列按行主序读——
/// 第 57 轮事实⑨：`this ← S·this`，S 的 9 元＝按 (x,y,z,w) 读的标准旋转阵的转置形）。
pub(super) fn apply_rotation(m: &mut Row34, q: &[f32; 4]) {
    let rot = super::quat_to_mat3(q);
    let mut s = [0.0; 12];
    s[..9].copy_from_slice(&rot);
    *m = mul_rows(&s, m);
}

/// 看板臂（事实⑭）：`arm`＝节点旗标 `&0x38`；`m`＝进入臂时的栈顶。结果只换 3×3＝`N·D`
/// （`FUN_6f87dce0(栈顶,4)` 取 `D=diag(|行0|,|行1|,|行2|)`，`FUN_6f780070` 栈顶 ← `N·栈顶`），平移行保留。
/// 非四臂取值（0／0x08／0x10／0x20／0x38 以外）不动。
pub fn billboard_arm(m: &mut Row34, arm: u32, c: &[f32; 3]) {
    let nc = [-c[0], -c[1], -c[2]];
    let n: [[f32; 3]; 3] = match arm {
        0x08 => {
            let f = unit(row(m, 0));
            let r = unit(cross(nc, f));
            let u = cross(f, r);
            [f, u, r]
        }
        0x10 => {
            let f = unit(row(m, 1));
            let r = unit(cross(nc, f));
            let u = cross(f, r);
            [u, f, r]
        }
        0x20 => {
            let n = unit([-c[0], c[1], 0.0]);
            [[n[0], -n[1], 0.0], [n[1], n[0], 0.0], [0.0, 0.0, 1.0]]
        }
        0x38 => {
            let o2 = unit([-nc[1], nc[0], 0.0]);
            let o3 = cross(nc, o2);
            [nc, o2, o3]
        }
        _ => return,
    };
    let d = [len(row(m, 0)), len(row(m, 1)), len(row(m, 2))];
    for i in 0..3 {
        for j in 0..3 {
            m[i * 3 + j] = n[i][j] * d[j];
        }
    }
}

/// 根矩阵备份窗口（`FUN_6f77a650`，事实⑯）：三个基向量的单位向量与平移行。
pub fn root_axes(root: &Xform) -> ([[f32; 3]; 3], [f32; 3]) {
    (
        [
            unit([root[0], root[1], root[2]]),
            unit([root[4], root[5], root[6]]),
            unit([root[8], root[9], root[10]]),
        ],
        [root[12], root[13], root[14]],
    )
}

/// 旗标位 0x40 修正（契约 10；`FUN_6f77e210(ecx=ctx, 根平移行 z)`）：先 `b450`——`FUN_6f87dce0(栈顶,4)` 取
/// `D=diag(|列0|,|列1|,|列2|)`、`FUN_6f780070` 栈顶 ← `{根单位行}·栈顶`（列 i 的 j 分量 ← `axes[i][j]·|列 j|`，
/// 平移行保留）；再平移行 `x −= c.x×10`、`y −= c.y×10`、`z = root_t.z − c.z×10`。
/// `axes[i]`＝根矩阵第 i 基向量的单位向量（[`root_axes`]）；按引擎式原样使用，不再归一化。
pub fn lock_z_fix(e: &mut PaletteEntry, c: [f32; 3], axes: &[[f32; 3]; 3], root_t: [f32; 3]) {
    let d = [
        len([e[0], e[1], e[2]]),
        len([e[3], e[4], e[5]]),
        len([e[6], e[7], e[8]]),
    ];
    for i in 0..3 {
        for j in 0..3 {
            e[i * 3 + j] = axes[i][j] * d[j];
        }
    }
    e[9] -= c[0] * LOCK_Z_OFFSET;
    e[10] -= c[1] * LOCK_Z_OFFSET;
    e[11] = root_t[2] - c[2] * LOCK_Z_OFFSET;
}
