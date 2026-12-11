//! 闪电管理器·LightningManager 运行期（增删/颜色/回调几何/advance；
//! 2026-12-11 自 `lightning.rs` 外移；私有方法升 `pub(super)`＝原 lightning 内私有等价）。

use super::*;

/// 闪电管理器（`[FUN_6f770f50()+0x34]`；句柄=`索引 + 1`，`0`＝空）。
#[derive(Debug, Clone)]
pub struct LightningManager {
    pub table: LightningDataTable,
    pub records: Vec<LightningRecord>,
    pub free_indices: Vec<usize>,
    /// **E9b/E13l 全局噪声向量容器**（引擎 `[0x6fbf16a8..0x6fbf16b4)` 12B＝
    /// {count, cap, 数据指针@+0x8＝[`ADDR_NOISE_CONTAINER_BUF`] `[0x6fbf16b0]`}；
    /// EV3 §B 勘正消费：**清零站 [`ST_NOISE_CONTAINER_ZERO`] 0x6f87b589 在一次性惰
    /// 初始化支内**（门 [`ADDR_NOISE_LAZY_GATE`] bit0 置位后永不再执行）＝CRT atexit
    /// 进程级析构登记（释放器 [`FN_NOISE_ATEXIT_RELEASER`]＝Storm 型化释放
    /// `FUN_6f1205ce(ptr, '.?AVC3Vector@NTempest@@'@0x6fb7df54, −2, 0)`，E-0328 族
    /// 对合）＋容器三 dword 首用清零——EV2「每帧体清」读法勘正。填充方＝生成核
    /// `FUN_6f87a410` 每记录二次写入；**EV4 §E 填充体逐指令定谳（E13q）**＝折线点列
    /// 重填：A=[rec+0..0x8]／B=[rec+0xc..0x14] 端点→len=sqrt（cvtps2pd→CRT sqrt→
    /// f64 域精确）→段数 n=[`FN_TRUNC_HELPER`] 截断→(double)(unsigned) 修正表
    /// [`ADDR_DOUBLE_CORRECTION_TABLE`] {0.0@+0, 2^32@+8}→resize [`FN_NOISE_RESIZE`]
    /// (点数=n+1)→点0←A/点n←B（各 12B）→内点 i=1..n−1：p=A+d×(i×inv)（f64 乘→
    /// cvtpd2ps→f32）＋三轴抖动（RNG [`ADDR_SEGMENT_RNG_SLOT`] 经
    /// [`FN_NOISE_RNG_NEXT`]：u&0x7fffff|0x3f800000∈[1,2)，u<0→2.0f−x／u≥0→x−2.0f
    /// ⇒ (−1,1) 对称）×amp（NoiseScale×len）加点（调用普查＝sqrt/trunc/resize 恰 1、
    /// RNG 恰 3）；混合环（[`MIX_RING_BEGIN`..`MIX_RING_END`]）
    /// ＝rec 点×0.75f（[`ADDR_MIX_CONST_REC_075`]）＋**[0x6fbf16b0] 容器数据指针
    /// buf**×0.25f（[`ADDR_MIX_CONST_BUF_025`]）——e0313 行 198 精确化，12B/段步进。
    /// 产品 `Vec` 首用即分配＝引擎内存管理机制无观察差）。
    pub blend_buffer: Vec<[f32; 3]>,
    /// **E12 闪电专用 RNG 槽**（引擎 `0x6fbf16a0`，`{值, 索引字}`，核＝[`TableRng`]）。
    /// 开局状态定谳 `{0, 0}`（FXENV-EV3 B 节：播种站 `FUN_6f019200` `init(0)`、
    /// CRT 初始化表 `0x6f9509c8` 注册＝BSS 零态；EV2 T4 的 `{0xee721ed6, 0x34708874}`
    /// 是 T3 单台 18 步残留，emu S 节勘误定谳）。`seed_segment_rng`/`set_segment_rng_state`
    /// 保留显式覆盖口。**独立性＝六槽普查定谳（E12b；FHRES-EV §C／static §3/§3.1）**：不与
    /// JASS 全局流 `[0x6fbc5fb0]` 共用，且六槽各态独立——本槽＝闪电专用流（恰 4 站）；同族
    /// `0x6fbe4044` 'SpRi'＝媒体·动画选序（原「精灵选序」句所指槽；E-0306/E-0332）、`0x6fbe610c`
    /// ＝音频域（含 GetTickCount 再播种）、`0x6fbe3f74`＝随机数支撑库内部流、`0x6fbe3f94`＝
    /// 实例渲染·特效带变差流、`0x6fbe6dc4`＝帧带流（E-0328/EV3 B 引用普查）。
    pub segment_rng: Option<TableRng>,
    /// 审计轨迹：地面高查询序 `(x, y)`（验证先终点后起点）。
    pub ground_z_log: Vec<(f32, f32)>,
    /// 审计轨迹：可见性查询序 `(x, y)`（验证先起点后终点）。
    pub visibility_log: Vec<(f32, f32)>,
    /// 审计轨迹：`advance` 逐帧处理序（壳 `FUN_6f87b640` 逆序遍历观察，emu M.order）。
    pub advance_order_log: Vec<usize>,
}

impl Default for LightningManager {
    fn default() -> Self {
        Self {
            table: LightningDataTable::default(),
            records: Vec::new(),
            free_indices: Vec::new(),
            blend_buffer: Vec::new(),
            segment_rng: Some(TableRng::from_state(0, 0)),
            ground_z_log: Vec::new(),
            visibility_log: Vec::new(),
            advance_order_log: Vec::new(),
        }
    }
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
            points: Vec::new(),
            verts_b: Vec::new(),
            uv: Vec::new(),
            index_words: Vec::new(),
            uv_phase: 0.0,
            texture_path: row.texture_path,
            active: true,
            // E13b：ctor FUN_6f879ed0 站 0x6f879f7d/0x6f879f87 写 [rec+0x80]/[rec+0x84]=0
            // 零初始化（+0x88 ctx 域随记录零态）。
            strip_slot80: 0,
            strip_callback: 0,
            strip_callback_ctx: 0,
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
    pub(super) fn get_channel(&self, handle: i32, shift: u32) -> f32 {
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

    // ===== E13b 条带提交回调装配面（FHRES-EV §B；e0313m §2.5b 钉） =====

    /// **索引式装配体 `FUN_6f87b200`**（0x6f87b200..0x6f87b221，ret 0xc；头钉
    /// `558bec8b4908`）：按管理器记录表 `[ecx+eax*4]` 取记录（站 `0x6f87b210`
    /// `mov eax,[ecx+eax*4]`），写 `[rec+0x88]=ctx`（站 `0x6f87b213`）→
    /// `[rec+0x84]=callback`（站 `0x6f87b219`）。引擎 E8 调用面恰一站
    /// `0x6f76f5af`∈`FUN_6f76f5a0`（0x6f76f5xx 柄壳族，业务未定谳＝沿留）。
    pub fn install_strip_callback_indexed(
        &mut self,
        index: usize,
        callback: u32,
        ctx: u32,
    ) -> bool {
        let Some(rec) = self.records.get_mut(index) else {
            return false;
        };
        rec.strip_callback_ctx = ctx; // 0x6f87b213 mov [eax+0x88],esi（先写 ctx）
        rec.strip_callback = callback; // 0x6f87b219 mov [eax+0x84],edx（后写 callback）
        true
    }

    // ===== E9 段几何生成（E-0313 增补 D 节；emu T3 4/4） =====

    /// 播种专用 RNG（`FUN_6f1ae7e0` init；E-0322 钉值 `{seed, (seed%61)<<2 | …}`）。
    /// 引擎开机默认＝播种站 `FUN_6f019200` 的 `init(0)`（E12），本方法供显式覆盖。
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
    /// **病态输入（E9c；引擎侧定谳＝FHRES-EV §A／static §1／emu V0–V5）**——引擎对 ASL
    /// `[rec+0x18]` 无零守卫（0x6f87a480 `divss` 前守卫站 0），截断助手 inf/NaN 支返 `EAX=0`
    /// （0x6f771475）⇒ `n=eax+1` 分三类边界：
    /// - **A 类 `n==1`**（ASL=0 → len÷0＝±inf／`len` 非有限〔NaN·±inf〕／−1<len÷ASL<1；emu V1/V2/V3）
    ///   ＝`pts[0]=A` 后 `pts[n−1]=pts[0]` 以 B 覆写首元素（负索引折回）、中段环出口
    ///   `cmp i,(n−1)=0` 对自增 i 永不成立＝**无界环**（281 步 RNG 截停仍在环；每轮 3 RNG＋
    ///   12B 点写 `array+12i` 前进＝**越界写推进域**，配额外 canary 变字实证）；
    /// - **B 类 `n≤0`**（trunc≤−1；emu V4 `ASL=−1.4`／V5 `ASL=−1`）＝**崩溃域**：`n=0` 走 resize
    ///   `FUN_6f0d3620` 零释放三清（array=NULL）→ `pts[0]` 首存 `[NULL]`（执行台零页映射＝落零页；
    ///   真机零页不映射＝首存即崩）＋`pts[n−1]` 野写 `0xfffffff4` 崩 @0x6f87a500；`n<0` 走 grow
    ///   助手 `12×count` 回绕巨请求（双拒：realloc+alloc）→ count 先写 → 填充环自 array=0 零写
    ///   崩 @0x6f0d36ce；
    /// - **C 类 `n≥2`**＝正常路径（emu V0 基线复钉：trunc=7／n=8／18 步 RNG／末态
    ///   `{0xee721ed6, 0x34708874}`／`pts[0]=A`、`pts[7]=B`）。
    ///
    /// **产品保护面（显式口径，非引擎复刻）**：截断后 `n<2` 返 `None` 不产几何、不加断言、
    /// 不写猜测分支——引擎三类病态**全部无守卫走向崩溃域、无 `None` 等价物**；本条只升注释，
    /// 行为面（点数公式／RNG 步进／`n<2` 分支）零改动。
    ///
    /// **EV4 §E 逐指令对合（E13q）**：体 [0x6f87a410,0x6f87a6bd) 685B 全转录＝折线点列
    /// 重填——段数截断站 0x6f87a48d（[`FN_TRUNC_HELPER`]）→(double)(unsigned) 修正表
    /// [`ADDR_DOUBLE_CORRECTION_TABLE`]（`shr ecx,0x1f`@0x6f87a4ad 逻辑移＋
    /// `addsd [ecx*8+表]`@0x6f87a4b5/0x6f87a60e；C 类 n≥2 域值恒等＝产品 `as f32`
    /// 转换无观察差，负域＝E9c 守卫面不达）→resize（[`FN_NOISE_RESIZE`]，点数）→
    /// 端点装填/内点 lerp/三轴抖动（RNG [`ADDR_SEGMENT_RNG_SLOT`]）逐式＝上文契约
    /// 文字承载，行为零改动。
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

    /// 对句柄记录跑生成核并步进专用 RNG。开局默认已按 E12 播种 `{0,0}`；
    /// `segment_rng` 为 `None` 仅显式置空可达（防御路径，非引擎态）。
    /// 完整每帧链路（相位/脏位门/UV 装配/抖动）走 [`LightningManager::advance`]。
    pub fn generate_geometry(&mut self, handle: i32) -> Option<Vec<[f32; 3]>> {
        let rec = self.get(handle)?.clone();
        let mut rng = self.segment_rng.take()?;
        let pts = Self::geometry_core(&rec, &mut rng);
        self.segment_rng = Some(rng);
        pts
    }

    // ===== E9b 每帧链路（E-0313 增补 FXENV-EV3 A 节；emu F 5/U 16/M 2） =====

    /// **管理器逐记录壳 `FUN_6f87b640(mgr, dt)`**：`[mgr+4]` 计数、**逆序 dec 遍历**
    /// i=count−1→0；`[mgr+0x28]` 旗表 0 跳过（＝`active=false`，销毁记录整帧不参与，
    /// 含相位推进）；dt 值传参逐记录同值（emu M.order 处理序 [slot2, slot0]）。
    /// 引擎调用边＝环境总推进 `FUN_6f770670` 尾段 0x6f770705。
    ///
    /// `segment_rng == None` 仅显式置空可达（引擎槽恒已初始化），整帧跳过＝防御路径。
    pub fn advance(&mut self, dt: f32) {
        let Some(rng) = self.segment_rng.as_mut() else {
            return;
        };
        for i in (0..self.records.len()).rev() {
            if !self.records[i].active {
                continue;
            }
            Self::advance_record(&mut self.records[i], rng, &mut self.blend_buffer, dt);
            self.advance_order_log.push(i);
        }
    }

    /// **每帧体 `FUN_6f87b3b0(rec, dt)`**（EV3 A 节全式；返回＝重生成/抖动是否执行）：
    ///
    /// ① fmod 相位：`TexCoordScale == 0 → uv_phase = 0`（ucomiss 相等支，±0 同判）；
    /// 否则 f32 和 `dt + uv_phase`（addss 先行）→ cvtps2pd → CRT fmod（f64，保号可负
    /// 无钳制，NaN 除数走 fmod 支得 NaN）→ double→f32 舍入存回。
    /// ② 脏位门：`dirty` 时重生成（生成核写入点向量，resize 精确配额 count=cap=n），
    /// UV/索引装配仅在缓存键失配（引擎 `cmp 2n,[esi+0x68]`＝UV cap；产品 `uv.len()`
    /// 在每次装配后恒==cap，故等价）时执行——**缓存命中帧重生成照跑**；然后清脏
    /// （0x6f87b558 两路汇合）。装配：`inv=1/(2n−2)`、主环 `u=(float)edx×inv`、
    /// `pair[2k]=(u,0.0)`、`pair[2k+1]=(u,1.0)`、索引字身份序、尾段常量覆写 4 对
    /// `(0,0.5)×2`/`(1.0,0.5)×2`、`verts_b` 12B 零填充不写值。
    /// ③ 每帧无条件：全局缓冲（惰初始化门产品无观察差）二次生成（同 RNG 流）→
    /// 混合环 i=1..n−1（点 0 锚定）：`rec[i]=rec[i]×0.75f+buf[i]×0.25f`（各自 mulss
    /// 先行、addss 合成，两步 f32）。
    ///
    /// 病态输入（截断后 `n<2`，仅 ASL≤0/非有限 len 可达）：引擎侧**无守卫**——`n==1` 入无界环
    /// 越界写推进（V1–V3）、`n≤0` 入崩溃域（V4/V5），无 `None` 等价物（E9c；FHRES-EV §A／emu
    /// V0–V5）⇒ 产品不写猜测分支——①已推进，②③不动、脏位保持、返 `false`（消费注记二口径延续）。
    /// `Duration`(+0x44) 无逐帧消费（EV3 A 节复核），本函数零触碰。
    pub(super) fn advance_record(
        rec: &mut LightningRecord,
        rng: &mut TableRng,
        blend_buffer: &mut Vec<[f32; 3]>,
        dt: f32,
    ) -> bool {
        // ① fmod 相位（0x6f87b3c2 ucomiss/la/test 0x44/jnp；清 0 支 vs fmod 支）
        if rec.tex_coord_scale == 0.0 {
            rec.uv_phase = 0.0;
        } else {
            let sum = dt + rec.uv_phase;
            rec.uv_phase = (f64::from(sum) % f64::from(rec.tex_coord_scale)) as f32;
        }
        // ② 脏位门（0x6f87b3fc cmp [esi+0x48],0; je 0x6f87b55f）
        if rec.dirty {
            let Some(pts) = Self::geometry_core(rec, rng) else {
                return false; // 病态输入：引擎无守卫入崩溃域（E9c V1–V5），余段不动（脏位保持）
            };
            let n = pts.len();
            rec.points = pts;
            // UV/索引装配（0x6f87b411..b554；缓存键 0x6f87b442 cmp 2n,[esi+0x68]）
            if 2 * n != rec.uv.len() {
                let inv = 1.0f32 / ((2 * n - 2) as f32);
                let mut uv = vec![[0.0f32; 2]; 2 * n];
                for k in 0..n {
                    let edx = 2 * k;
                    let u = (edx as f32) * inv;
                    uv[edx] = [u, 0.0];
                    uv[edx + 1] = [u, 1.0];
                }
                // 尾段常量覆写 4 对（0x6f87b4ee v=0.5f / 0x6f87b51d u=1.0f）
                uv[0] = [0.0, 0.5];
                uv[1] = [0.0, 0.5];
                uv[2 * n - 2] = [1.0, 0.5];
                uv[2 * n - 1] = [1.0, 0.5];
                rec.uv = uv;
                rec.index_words = (0..(2 * n) as u16).collect();
                // +0x58 12B 元素 resize 零填充；本帧体不写值（emu U.vecB-zero）
                rec.verts_b = vec![[0.0f32; 3]; 2 * n];
            }
            rec.dirty = false; // 0x6f87b558 mov [esi+0x48],0（两路汇合清脏）
        }
        // ③ 每帧无条件（0x6f87b55f..b638）：缓冲惰初始化门（产品首用即分配；
        // E13l 勘正＝清零站 0x6f87b589 在一次性支内、门置位后永不再执行）→
        // 二次生成（0x6f87b5a1 push 0x6fbf16a8；同 RNG 流）→ 抖动混合环
        // （0x6f87b5d0 读 [0x6fbf16b0] 容器数据指针＝buf；rec 点×0.75f
        // [0x6f9654a0]＋buf×0.25f [0x6f9517a0]，12B/段步进）
        let Some(buf_pts) = Self::geometry_core(rec, rng) else {
            return false; // 病态输入：同②不猜分支（引擎侧同入崩溃域，E9c；净帧点数恒≥2，实际不可达）
        };
        *blend_buffer = buf_pts;
        let n = rec.points.len();
        // 混合环 i=1..n−1（点 0 锚定不抖）：各自 mulss 先行、addss 合成，两步 f32
        for i in 1..n {
            let p = rec.points[i];
            let b = blend_buffer[i];
            rec.points[i] = [
                p[0] * 0.75 + b[0] * 0.25,
                p[1] * 0.75 + b[1] * 0.25,
                p[2] * 0.75 + b[2] * 0.25,
            ];
        }
        true
    }
}
