//! 单位放置 z 地形采样模型（E-0249 面② FUN_6f71f0c0 消费）。

// ===== 地形 z 采样（E-0249 面② 消费·FUN_6f71f0c0/FUN_6f7279d0/FUN_6f72c2f0） =====

/// 单位放置 z 的地形采样模型（owned——`update_script_units` 时点无 w3e 存续）。
///
/// 消费面=E-0249 面② 事实E 引擎调用参数=7 的 **flat+level 支**逐式转录
/// （探针 f64 位级验收向量=位级可表示值集；本实现 f32=引擎机械域）：
/// `h = h14×0.25 − 2048.0 + (byte10&0xf)×128.0 − 256.0`（−256.0=运行值
/// DAT_6fbede6c 语料裁决——写方未逐=R3 注记；byte10 低 4 位=level，E-0249
/// 勘正①「level_nibble 命名=flag 字节纹理下标」的消费侧勘正）；cell=
/// `int((world−origin)×0.0078125)`、右/下边界钳 width−2；双线性=
/// `min(c0..c3) + Σ(ci−min)·wi`（四角序 {(0,0),(1,0),(0,1),(1,1)}——
/// rec0 f2=292.625 位级锚定谳）。
///
/// **显式残差**（不猜不吞）：悬崖角型加成（param_4&2：'H'→+128/'R'→+64/
/// 'S'→+32|96|64——82/1994 悬崖域）与附加层求和（param_4&4：ctx+4 计数×
/// 0x78 步层）未实现——悬崖角落采样=flat 域近似（E-0249 全域对拍 1912/1994
/// ≤0.13 的 flat 支口径）；附加层=运行期形变（初始态零层=本模型时点语义）。
pub struct TerrainZModel {
    width: u32,
    height: u32,
    origin: (f32, f32),
    /// 逐角点 h14（short_a&0x3fff）。
    h14: Vec<u16>,
    /// 逐角点 level（byte10&0xf——E-0249 勘正① 语义勘正承载）。
    level: Vec<u8>,
}

impl TerrainZModel {
    /// 由 w3e 结构层物化（v≥11+原点双 float 在档；缺任一=None——单位 z
    /// 域缺席由 [`SceneAudit::unit_no_terrain_z`] 承载）。
    ///
    /// 原点=v>10 头部双 u32（E-0249 事实D 定谳：float 世界原点 xy——
    /// `TerrainRenderData::tail10` 原样 raw 位型消费）。
    pub fn from_terrain_data(data: &crate::render::terrain::TerrainRenderData) -> Option<Self> {
        if data.version < 11 {
            return None;
        }
        let (ox, oy) = data
            .tail10
            .map(|(a, b)| (f32::from_bits(a), f32::from_bits(b)))?;
        let mut h14 = Vec::with_capacity(data.tiles.len());
        let mut level = Vec::with_capacity(data.tiles.len());
        for t in &data.tiles {
            h14.push(t.ground14());
            level.push(t.byte10 & 0xf);
        }
        (!h14.is_empty()).then_some(TerrainZModel {
            width: data.width,
            height: data.height,
            origin: (ox, oy),
            h14,
            level,
        })
    }

    /// 世界 xy → 地形 z（flat+level 支；域外〔cell<0/格子越界〕=None——
    /// 引擎越界报错支 FUN_6f771125 域）。
    pub fn sample(&self, x: f32, y: f32) -> Option<f32> {
        // cell = int((world−origin)×0.0078125)（1 tile=128 世界单位）。
        let cx = ((x - self.origin.0) * 0.007_812_5) as i64;
        let cy = ((y - self.origin.1) * 0.007_812_5) as i64;
        if cx < 0 || cy < 0 {
            return None;
        }
        // 右/下边界钳（E-0249：==w→w−1，w=引擎存储口径 width−1 ⇒ max=width−2）。
        let cx = (cx as u32).min(self.width.saturating_sub(2)) as usize;
        let cy = (cy as u32).min(self.height.saturating_sub(2)) as usize;
        let w = self.width as usize;
        let corner = |ix: usize, iy: usize| -> f32 {
            let i = iy * w + ix;
            self.h14[i] as f32 * 0.25 - 2048.0 + self.level[i] as f32 * 128.0 - 256.0
        };
        let c = [
            corner(cx, cy),
            corner(cx + 1, cy),
            corner(cx, cy + 1),
            corner(cx + 1, cy + 1),
        ];
        let lo = c.iter().copied().fold(f32::INFINITY, f32::min);
        let fx = (x - (self.origin.0 + cx as f32 * 128.0)) / 128.0;
        let fy = (y - (self.origin.1 + cy as f32 * 128.0)) / 128.0;
        let mut z = lo;
        z += (c[0] - lo) * (1.0 - fy) * (1.0 - fx);
        z += (c[1] - lo) * (1.0 - fy) * fx;
        z += (c[2] - lo) * fy * (1.0 - fx);
        z += (c[3] - lo) * fy * fx;
        Some(z)
    }
}
