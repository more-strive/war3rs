//! E2 闪电管理器与 `Splats\LightningData.slk`（E-0313 Q2；`e0313-fx-env-emu.txt` B1–B5）
//! ＋E9 段几何生成核（E-0313 增补 D 节；`e0313b-fxenv-ev2-emu.txt` T3 4/4）。
//!
//! 关键证据锚：
//! - `Splats\LightningData.slk`（`War3x.mpq`，14 列×15 行；读器 `FUN_6f766cb0` 查 13 列，未读 `version`）；
//! - 纹理路径=`Dir + "\\" + file`（**`Dir == ""` 仍拼 `"\\"`**）；`file` 缺失不装纹理但 `valid = true`；
//! - `AddLightning` 先取终点 `(x2,y2)` 后取起点 `(x1,y1)` 地面高；`checkVisibility=true` 先测起点后测终点；
//! - 句柄=`索引 + 1`（`0`=空）；颜色打包无钳制 `cvttss2si(c*255) & 0xff`；getter 走软浮点 `fdiv(byte, 255)`；
//! - `DestroyLightning` 双销别名怪癖精确复刻（不判已销，重复压空闲表）；
//! - **E9 生成核 `FUN_6f87a410`**：段点数 `n = trunc(len/ASL + 2.0f) + 1`（divss＋addss＋trunc）；
//!   `len = sqrt(d·d)` 走 cvtss2sd→`_libm_sse2_sqrt_precise`→cvtsd2ss（f64 精度路径）；
//!   `inv = 1.0f/(n−1)`＝1/段数；乘序＝先 `d×(float)i`、再 `×inv` 两步 f32；噪声
//!   `f=(rand & 0x7fffff) | 0x3f800000 ∈[1,2)`、`rand<0 ⇒ 2−f 否则 f−2 ∈(−1,1]`；
//!   `pts[i] = A + d×i×inv + noise×(NoiseScale×len)`；`pts[0]=A`、`pts[n−1]=B`；
//! - **专用 RNG 槽 `0x6fbf16a0`**（≠ JASS 全局流 `[0x6fbc5fb0]`）：核与 E-0253 增补二·4 同式
//!   （复用 [`TableRng`]）；**开局状态与播种站未取证**（静态摘要 §5 四站 imm32 引用中
//!   `0x6f019203` 未定性；执行台 T4 记录的 `{0xee721ed6, 0x34708874}` 是 T3 跑完 18 步后的
//!   末状态＝同台残留）——产品做成显式输入，**不设开局默认值**，未播种时生成返 `None`；
//! - 每帧体 `FUN_6f87b3b0`（fmod 相位／脏位门／0.75·0.25 抖动）只有概述级转录、无执行台向量
//!   ＝未消费（FXENV-EV3 待配向量）；`Duration` 无逐帧消费定谳（仅元数据＋getter）。

use std::collections::BTreeMap;

use crate::script_runtime::jass_rng::TableRng;
use crate::slk::{parse_slk, SlkError};
use crate::world_runtime::softfloat::{int_to_f32, soft_div};

use super::{
    cvttss2si_i32, pack_argb_unclamped_f32, slk_cell_f32, slk_cell_i32, slk_cell_str,
    slk_header_map,
};

/// `CLightningInfo`（`vt = 0x6fa5a6ec`）单行记录。
#[derive(Debug, Clone, PartialEq)]
pub struct LightningDataRow {
    pub name: String,
    pub comment: String,
    pub dir: String,
    pub file: String,
    /// `Dir + "\\" + file`（当 `file` 非空；`Dir == ""` 仍拼 `"\\"`）；`file` 缺失则 `None`。
    pub texture_path: Option<String>,
    pub avg_seg_len: f32,
    pub width: f32,
    /// `+0x28` ARGB dword（各列低字节：`A<<24|R<<16|G<<8|B`）。
    pub color: u32,
    pub noise_scale: f32,
    pub tex_coord_scale: f32,
    pub duration: f32,
    /// `+0x54` 有效旗（SLK 命中为 `true`，兜底为 `false`）。
    pub valid: bool,
}

/// `Splats\LightningData.slk` 表（13 列读入器）。
#[derive(Debug, Clone, Default)]
pub struct LightningDataTable {
    rows: BTreeMap<String, LightningDataRow>,
}

impl LightningDataTable {
    /// 从 `Splats\LightningData.slk` 原文字节解析全部行（`FUN_6f766cb0` 13 列）。
    pub fn from_slk_bytes(bytes: &[u8]) -> Result<Self, SlkError> {
        let doc = parse_slk(bytes)?;
        let col_of = slk_header_map(&doc);
        let idx = |k: &str| col_of.get(&k.to_ascii_lowercase()).copied();
        let c_name = idx("Name");
        let c_comment = idx("comment");
        let c_dir = idx("Dir");
        let c_file = idx("file");
        let c_seg = idx("AvgSegLen");
        let c_w = idx("Width");
        let c_a = idx("A");
        let c_r = idx("R");
        let c_g = idx("G");
        let c_b = idx("B");
        let c_noise = idx("NoiseScale");
        let c_tex = idx("TexCoordScale");
        let c_dur = idx("Duration");

        let (max_row, _) = doc.extent();
        let mut rows = BTreeMap::new();
        for r in 1..=max_row {
            let Some(name) = c_name.and_then(|c| slk_cell_str(doc.cell(c, r))) else {
                continue;
            };
            if name.is_empty() {
                continue;
            }
            let dir = c_dir
                .and_then(|c| slk_cell_str(doc.cell(c, r)))
                .unwrap_or_default();
            let file_opt = c_file.and_then(|c| slk_cell_str(doc.cell(c, r)));
            let texture_path = file_opt
                .as_ref()
                .filter(|f| !f.is_empty())
                .map(|f| format!("{dir}\\{f}"));
            let a = c_a.map_or(0, |c| (slk_cell_i32(doc.cell(c, r)) as u32) & 0xFF);
            let rc = c_r.map_or(0, |c| (slk_cell_i32(doc.cell(c, r)) as u32) & 0xFF);
            let g = c_g.map_or(0, |c| (slk_cell_i32(doc.cell(c, r)) as u32) & 0xFF);
            let b = c_b.map_or(0, |c| (slk_cell_i32(doc.cell(c, r)) as u32) & 0xFF);
            let row = LightningDataRow {
                name: name.clone(),
                comment: c_comment
                    .and_then(|c| slk_cell_str(doc.cell(c, r)))
                    .unwrap_or_default(),
                dir,
                file: file_opt.unwrap_or_default(),
                texture_path,
                avg_seg_len: c_seg.map_or(0.0, |c| slk_cell_f32(doc.cell(c, r))),
                width: c_w.map_or(0.0, |c| slk_cell_f32(doc.cell(c, r))),
                color: (a << 24) | (rc << 16) | (g << 8) | b,
                noise_scale: c_noise.map_or(0.0, |c| slk_cell_f32(doc.cell(c, r))),
                tex_coord_scale: c_tex.map_or(0.0, |c| slk_cell_f32(doc.cell(c, r))),
                duration: c_dur.map_or(0.0, |c| slk_cell_f32(doc.cell(c, r))),
                valid: true,
            };
            rows.insert(name, row);
        }
        Ok(Self { rows })
    }

    pub fn insert_row(&mut self, row: LightningDataRow) {
        self.rows.insert(row.name.clone(), row);
    }

    pub fn get(&self, name: &str) -> Option<&LightningDataRow> {
        self.rows.get(name)
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}

/// 闪电实例记录（`0x8c` B，`FUN_6f879ed0`）。
#[derive(Debug, Clone, PartialEq)]
pub struct LightningRecord {
    pub start: [f32; 3],
    pub end: [f32; 3],
    pub avg_seg_len: f32,
    pub width: f32,
    pub color: u32,
    pub noise_scale: f32,
    pub tex_coord_scale: f32,
    pub duration: f32,
    pub dirty: bool,
    pub texture_path: Option<String>,
    pub active: bool,
}

/// 闪电管理器（`[FUN_6f770f50()+0x34]`；句柄=`索引 + 1`，`0`＝空）。
#[derive(Debug, Clone, Default)]
pub struct LightningManager {
    pub table: LightningDataTable,
    pub records: Vec<LightningRecord>,
    pub free_indices: Vec<usize>,
    /// **E9 闪电专用 RNG 槽**（引擎 `0x6fbf16a0`，`{值, 索引字}`，核＝[`TableRng`]）。
    /// 显式输入：**不设开局默认值**——专用槽的静态初始化与播种站未取证
    /// （静态摘要 §5 的 `0x6f019203` 一站未定性；执行台记录的 `{0xee721ed6, 0x34708874}`
    /// 是 T3 同台跑完 18 步后的末状态残留，非开局状态）。未播种时生成返 `None`。
    pub segment_rng: Option<TableRng>,
    /// 审计轨迹：地面高查询序 `(x, y)`（验证先终点后起点）。
    pub ground_z_log: Vec<(f32, f32)>,
    /// 审计轨迹：可见性查询序 `(x, y)`（验证先起点后终点）。
    pub visibility_log: Vec<(f32, f32)>,
}

impl LightningManager {
    pub fn new() -> Self {
        Self::default()
    }

    /// `AddLightning@0x6f1da010`：先取终点 `(x2, y2)` 后取起点 `(x1, y1)` 地面高，再走 `AddLightningEx`。
    #[allow(clippy::too_many_arguments)]
    pub fn add_lightning(
        &mut self,
        code_name: Option<&str>,
        check_visibility: bool,
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        mut ground_z: impl FnMut(f32, f32) -> f32,
        vis_fn: impl FnMut(f32, f32) -> bool,
    ) -> i32 {
        self.ground_z_log.push((x2, y2));
        let z2 = ground_z(x2, y2);
        self.ground_z_log.push((x1, y1));
        let z1 = ground_z(x1, y1);
        self.add_lightning_ex(code_name, check_visibility, x1, y1, z1, x2, y2, z2, vis_fn)
    }

    /// `AddLightningEx@0x6f1da090`。
    #[allow(clippy::too_many_arguments)]
    pub fn add_lightning_ex(
        &mut self,
        code_name: Option<&str>,
        check_visibility: bool,
        x1: f32,
        y1: f32,
        z1: f32,
        x2: f32,
        y2: f32,
        z2: f32,
        mut vis_fn: impl FnMut(f32, f32) -> bool,
    ) -> i32 {
        let Some(name) = code_name.filter(|s| !s.is_empty()) else {
            return 0;
        };
        if check_visibility {
            self.visibility_log.push((x1, y1));
            let v1 = vis_fn(x1, y1);
            if !v1 {
                self.visibility_log.push((x2, y2));
                if !vis_fn(x2, y2) {
                    return 0;
                }
            }
        }
        let Some(row) = self.table.get(name).filter(|r| r.valid).cloned() else {
            return 0;
        };
        let rec = LightningRecord {
            start: [x1, y1, z1],
            end: [x2, y2, z2],
            avg_seg_len: row.avg_seg_len,
            width: row.width,
            color: row.color,
            noise_scale: row.noise_scale,
            tex_coord_scale: row.tex_coord_scale,
            duration: row.duration,
            dirty: true,
            texture_path: row.texture_path,
            active: true,
        };
        let idx = if let Some(reuse) = self.free_indices.pop() {
            self.records[reuse] = rec;
            reuse
        } else {
            let i = self.records.len();
            self.records.push(rec);
            i
        };
        (idx + 1) as i32
    }

    /// `MoveLightning@0x6f1f0d60`：同序先终点后起点取地面高再走 `MoveLightningEx`。
    #[allow(clippy::too_many_arguments)]
    pub fn move_lightning(
        &mut self,
        handle: i32,
        check_visibility: bool,
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        mut ground_z: impl FnMut(f32, f32) -> f32,
        vis_fn: impl FnMut(f32, f32) -> bool,
    ) -> bool {
        if handle <= 0 {
            return false;
        }
        self.ground_z_log.push((x2, y2));
        let z2 = ground_z(x2, y2);
        self.ground_z_log.push((x1, y1));
        let z1 = ground_z(x1, y1);
        self.move_lightning_ex(handle, check_visibility, x1, y1, z1, x2, y2, z2, vis_fn)
    }

    /// `MoveLightningEx@0x6f1f0de0`。
    #[allow(clippy::too_many_arguments)]
    pub fn move_lightning_ex(
        &mut self,
        handle: i32,
        check_visibility: bool,
        x1: f32,
        y1: f32,
        z1: f32,
        x2: f32,
        y2: f32,
        z2: f32,
        mut vis_fn: impl FnMut(f32, f32) -> bool,
    ) -> bool {
        if handle <= 0 {
            return false;
        }
        if check_visibility {
            self.visibility_log.push((x1, y1));
            let v1 = vis_fn(x1, y1);
            if !v1 {
                self.visibility_log.push((x2, y2));
                if !vis_fn(x2, y2) {
                    return false;
                }
            }
        }
        let idx = (handle - 1) as usize;
        let Some(rec) = self.records.get_mut(idx) else {
            return false;
        };
        rec.start = [x1, y1, z1];
        rec.end = [x2, y2, z2];
        rec.dirty = true;
        true
    }

    /// `DestroyLightning@0x6f1df6d0 → FUN_6f87a930`：
    /// 原版双销别名怪癖精确复刻——不检查是否已失活，清旗并无条件压入 `free_indices`。
    pub fn destroy_lightning(&mut self, handle: i32) -> bool {
        if handle <= 0 {
            return false;
        }
        let idx = (handle - 1) as usize;
        let Some(rec) = self.records.get_mut(idx) else {
            return false;
        };
        rec.active = false;
        self.free_indices.push(idx);
        true
    }

    /// `SetLightningColor@0x6f1f5e00`（无钳制打包）。
    pub fn set_lightning_color(&mut self, handle: i32, r: f32, g: f32, b: f32, a: f32) -> bool {
        if handle <= 0 {
            return false;
        }
        let idx = (handle - 1) as usize;
        let Some(rec) = self.records.get_mut(idx) else {
            return false;
        };
        rec.color = pack_argb_unclamped_f32(r, g, b, a);
        true
    }

    /// `GetLightningColorA/R/G/B` 共享读核（`soft_div(int_to_f32(byte), 255.0f)`）。
    fn get_channel(&self, handle: i32, shift: u32) -> f32 {
        if handle <= 0 {
            return 0.0;
        }
        let idx = (handle - 1) as usize;
        let Some(rec) = self.records.get(idx) else {
            return 0.0;
        };
        let byte = ((rec.color >> shift) & 0xFF) as i32;
        soft_div(int_to_f32(byte), 255.0f32)
    }

    pub fn get_lightning_color_a(&self, handle: i32) -> f32 {
        self.get_channel(handle, 24)
    }
    pub fn get_lightning_color_r(&self, handle: i32) -> f32 {
        self.get_channel(handle, 16)
    }
    pub fn get_lightning_color_g(&self, handle: i32) -> f32 {
        self.get_channel(handle, 8)
    }
    pub fn get_lightning_color_b(&self, handle: i32) -> f32 {
        self.get_channel(handle, 0)
    }

    pub fn get(&self, handle: i32) -> Option<&LightningRecord> {
        if handle <= 0 {
            return None;
        }
        self.records.get((handle - 1) as usize)
    }

    // ===== E9 段几何生成（E-0313 增补 D 节；emu T3 4/4） =====

    /// 播种专用 RNG（`FUN_6f1ae7e0` init；E-0322 钉值 `{seed, (seed%61)<<2 | …}`）。
    pub fn seed_segment_rng(&mut self, seed: u32) {
        self.segment_rng = Some(TableRng::from_seed(seed));
    }

    /// 显式状态注入（宿主/测试固定口径）。
    pub fn set_segment_rng_state(&mut self, value: u32, index_word: u32) {
        self.segment_rng = Some(TableRng::from_state(value, index_word));
    }

    /// **生成核 `FUN_6f87a410(rec, out)`**（E-0313 增补 D 节；`d = B − A`）：
    /// `len = sqrt(d·d)`——精度路径 `cvtss2sd → _libm_sse2_sqrt_precise → cvtsd2ss`
    /// ＝f64 开方后回 f32（点积 mulss×3＋addss×2 链，T3 对角支已逐位对拍；
    /// 非对角求和序向量未钉）；段点数 `n = trunc(len/ASL + 2.0f) + 1`；
    /// `pts[0]=A`、`pts[n−1]=B`；中间点 `i=1..n−2` 每点三次取随机数（专用 RNG 槽）：
    /// `f = (rand & 0x7fffff) | 0x3f800000 ∈[1,2)`，`rand<0 ⇒ 2.0f − f，否则 f − 2.0f`
    /// （∈(−1,1]，符号位选支）；`pts[i] = A + d×(float)i×inv + noise×(NoiseScale×len)`，
    /// `inv = 1.0f/(n−1)`＝1/段数，乘序＝先 `d×i`、再 `×inv` 两步 f32，噪声写回后
    /// 原地三分量各自加（**结合序依契约 D 节文字、非向量**——T3 起点 A=(0,0,0)
    /// 分不出「先加基向量再原地加噪声」与「A 加（基向量加噪声）」）。
    ///
    /// 病态输入（`avg_seg_len ≤ 0`／非有限 `len` 等）不加断言、不写猜测分支：
    /// 仅当截断后 `n < 2`（仅病态可达）返 `None` 不产几何，引擎侧对应行为未取证。
    pub fn geometry_core(rec: &LightningRecord, rng: &mut TableRng) -> Option<Vec<[f32; 3]>> {
        let d = [
            rec.end[0] - rec.start[0],
            rec.end[1] - rec.start[1],
            rec.end[2] - rec.start[2],
        ];
        let l2 = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
        let len = (f64::from(l2).sqrt()) as f32;
        let n = cvttss2si_i32(len / rec.avg_seg_len + 2.0f32) + 1;
        if !(n >= 2) {
            return None;
        }
        let n = n as usize;
        let inv = 1.0f32 / ((n - 1) as f32);
        let nsl = rec.noise_scale * len;
        let mut pts = Vec::with_capacity(n);
        pts.push(rec.start);
        for i in 1..n - 1 {
            let mut noise = [0.0f32; 3];
            for v in &mut noise {
                let r = rng.next_u32();
                // f=(rand & 0x7fffff) | 0x3f800000 ∈[1,2)；rand 符号位选支 ∈(−1,1]
                let f = f32::from_bits((r & 0x007F_FFFF) | 0x3F80_0000);
                *v = if r & 0x8000_0000 != 0 {
                    2.0f32 - f
                } else {
                    f - 2.0f32
                };
            }
            let fi = i as f32;
            // 乘序两步 f32：d×i 先、×inv 后；先 A 加基向量，再原地加噪声
            let mut p = [
                rec.start[0] + d[0] * fi * inv,
                rec.start[1] + d[1] * fi * inv,
                rec.start[2] + d[2] * fi * inv,
            ];
            p[0] += noise[0] * nsl;
            p[1] += noise[1] * nsl;
            p[2] += noise[2] * nsl;
            pts.push(p);
        }
        pts.push(rec.end);
        Some(pts)
    }

    /// 对句柄记录跑生成核并步进专用 RNG；未播种（开局状态未取证）返 `None`。
    /// 每帧体 `FUN_6f87b3b0`（TexCoordScale 相位／脏位门重生成／0.75·0.25 抖动）只有
    /// 概述级转录、无执行台向量＝未消费（FXENV-EV3 待配向量），本方法只承载生成核。
    pub fn generate_geometry(&mut self, handle: i32) -> Option<Vec<[f32; 3]>> {
        let rec = self.get(handle)?.clone();
        let mut rng = self.segment_rng.take()?;
        let pts = Self::geometry_core(&rec, &mut rng);
        self.segment_rng = Some(rng);
        pts
    }
}
