//! E-0234 提交带全家（原语包装族 g..j/实现面 k..l/渲染态真身 m——
//! 2026-11-15 提交带班三刀承载；从 device/mod.rs 按职责拆出〔文件体量纪律〕）。
//!
//! 证据链（探针三件双跑同哈希）：
//! - **g..j 事实A**（`probe_e0234_submitband.py` 36/36）：提交原语=CGxDevice
//!   虚槽薄包装族（`DAT_6fbc5420` 设备+双计数器 6fbc543c/6fbc5440+槽 26-30/38
//!   尾跳）；`6f7712e0`=__ftol2；`0x6fa7401c`=TSHashTable COL。
//! - **k..l 事实1-5**（`probe_e0234_submitimpl.py` 25/25）：基类统计累加器/
//!   GL 绘制站（glDrawElements+0x1403+条件 glFinish）/D3D DrawIndexedPrimitive
//!   （[this+0x584] vt+0x148=E-0226 字段对合）/图元计数公式三表/predraw
//!   双后端五连同构。
//! - **m 事实1-6**（`probe_e0234_predraw.py` 30/30）：GL predraw 四域签名/
//!   纹理单元环+混合模式表对六档/裁剪矩形并集/渲染态脏 flush/纹理级暂存。

// ---------------------------------------------------------------------------
// 提交带原语包装族（E-0234 g..j 事实A 消费——2026-11-15 提交带消费刀；
// 探针 probe_e0234_submitband.py 36/36 双跑同哈希 54b9afe7…）
// ---------------------------------------------------------------------------

/// 槽26（vt+0x68）：提交区间进——包装 `FUN_6f0e35b0`（`[0x6fbc543c]++`＋当前
/// 设备（`DAT_6fbc5420`）虚槽 26 尾跳；阴影提交端 6f0dc380 首调）。设备侧
/// 实现体（基 0x6f0e5bc0/GL 0x6f0f17a0/D3D 0x6f0eea50）**未逐**——槽语义=
/// 包装调用面证据级。
pub const SLOT_SUBMIT_BAND_BEGIN: usize = 26;
/// 槽27（vt+0x6c）：纹理提交进——包装 `FUN_6f0e3550`（`[0x6fbc5440]++`＋尾跳
/// 槽 27；参数=纹理柄，`FUN_6f0e3520(param)` 三连之首）。
pub const SLOT_TEX_SUBMIT_BEGIN: usize = 27;
/// 槽28（vt+0x70）：纹理提交核心——包装 `FUN_6f0e3540`（纯尾跳无计数；三连
/// 中位）。
pub const SLOT_TEX_SUBMIT_CORE: usize = 28;
/// 槽29（vt+0x74）：纹理提交出——包装 `FUN_6f0e3640`（`[0x6fbc5440]--`＋尾跳
/// 槽 29；三连尾位）。
pub const SLOT_TEX_SUBMIT_END: usize = 29;
/// 槽30（vt+0x78）：提交区间出——包装 `FUN_6f0e3670`（asm 定谳：`MOV ECX,
/// [0x6fbc5420]; DEC [0x6fbc543c]; MOV EAX,[ECX]; JMP [EAX+0x78]`——尾跳非
/// call）。
pub const SLOT_SUBMIT_BAND_END: usize = 30;
/// 槽38（vt+0x98）：绑定辅助——包装 `FUN_6f0e34b0`（纯尾跳；阴影提交端
/// `DAT_6fbc53c4`+绑定对之一）。三表同值 0x6f0e5840（[`SHARED_SLOTS`] 成员）。
pub const SLOT_TEX_BIND_AUX: usize = 38;

/// 提交带包装体行（E-0234 g..j 事实A：薄包装=「全局计数器配对 ++/−−＋当前
/// 设备虚槽尾跳」形；双计数器 543c（区间对 35b0/3670）/5440（纹理提交对
/// 3550/3640）=提交嵌套深度）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SubmitBandWrapper {
    /// 包装体 VA。
    pub va: u32,
    /// 目标设备虚槽。
    pub slot: usize,
    /// 计数器写（`(地址, ±1)`；None=纯尾跳无计数）。
    pub counter: Option<(u32, i32)>,
}

/// 提交带包装族六行（E-0234 g/j raw 逐体；6f0e3520=纹理提交三连编排
/// {3550→3540→3640}，非独立包装不入表）。
pub const SUBMIT_BAND_WRAPPERS_E0234: [SubmitBandWrapper; 6] = [
    SubmitBandWrapper {
        va: 0x6f0e_35b0,
        slot: SLOT_SUBMIT_BAND_BEGIN,
        counter: Some((0x6fbc_543c, 1)),
    },
    SubmitBandWrapper {
        va: 0x6f0e_3670,
        slot: SLOT_SUBMIT_BAND_END,
        counter: Some((0x6fbc_543c, -1)),
    },
    SubmitBandWrapper {
        va: 0x6f0e_3550,
        slot: SLOT_TEX_SUBMIT_BEGIN,
        counter: Some((0x6fbc_5440, 1)),
    },
    SubmitBandWrapper {
        va: 0x6f0e_3640,
        slot: SLOT_TEX_SUBMIT_END,
        counter: Some((0x6fbc_5440, -1)),
    },
    SubmitBandWrapper {
        va: 0x6f0e_3540,
        slot: SLOT_TEX_SUBMIT_CORE,
        counter: None,
    },
    SubmitBandWrapper {
        va: 0x6f0e_34b0,
        slot: SLOT_TEX_BIND_AUX,
        counter: None,
    },
];

/// 包装体 VA → 行查询（E-0234 g..j 消费面：调用站按 VA 归型）。
pub fn submit_band_wrapper(va: u32) -> Option<SubmitBandWrapper> {
    SUBMIT_BAND_WRAPPERS_E0234
        .iter()
        .copied()
        .find(|w| w.va == va)
}

/// 纹理提交三连编排体（`FUN_6f0e3520(param)`：3550(param)→3540→3640——
/// E-0234 g raw；独立常量供调用站对合）。
pub const TEX_SUBMIT_RELAY_E0234: u32 = 0x6f0e_3520;

/// 渲染态八连体（`FUN_6f0e1380`=8×`FUN_6f0e11d0`；单元=条件门
/// `[ECX+8]≠0 ∧ [ECX]≠0`→`FUN_6f0e38a0(0,0x100,0x100)`——E-0234 j raw；
/// ECX 对象域未定性=沿留）。
pub const RENDER_STATE_OCTET_E0234: u32 = 0x6f0e_1380;
pub const RENDER_STATE_UNIT_E0234: u32 = 0x6f0e_11d0;

// ---------------------------------------------------------------------------
// 提交带实现面（E-0234 k..l 消费——2026-11-15 绘制站刀；探针
// probe_e0234_submitimpl.py 25/25 双跑同哈希 9ac0cab1…）
// ---------------------------------------------------------------------------

/// 引擎图元型域（k..l 事实4：GL 枚举表 `DAT_6fb66d8c` 值域=枚举本体；
/// 型 6 越界=垫 0 不入域）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrimKind {
    /// 型 0→GL_POINTS(0)。
    Points = 0,
    /// 型 1→GL_LINES(1)。
    Lines = 1,
    /// 型 2→GL_LINE_STRIP(3)。
    LineStrip = 2,
    /// 型 3→GL_TRIANGLES(4)。
    Triangles = 3,
    /// 型 4→GL_TRIANGLE_STRIP(5)。
    TriangleStrip = 4,
    /// 型 5→GL_TRIANGLE_FAN(6)。
    TriangleFan = 5,
}

/// 每图元顶点数表（`DAT_6fb665e8` 前六项零桥钉值 {1,2,1,3,1,1}——
/// k..l 事实4；索引=[`PrimKind`] 判别值）。
pub const PRIM_VERTS_PER_E0234: [u32; 6] = [1, 2, 1, 3, 1, 1];
/// 退化修正减表（`DAT_6fb66600` 前六项 {0,0,1,0,2,2}——LINE_STRIP−1/
/// TRI_STRIP·FAN−2 标准图元计数代数）。
pub const PRIM_DEGENERATE_SUB_E0234: [i32; 6] = [0, 0, 1, 0, 2, 2];
/// 引擎型→GL 枚举表（`DAT_6fb66d8c` 前七项 {0,1,3,4,5,6,0}；末位=型 6
/// 越界垫，不入 [`PrimKind`] 域）。
pub const PRIM_GL_MODE_E0234: [u32; 6] = [0, 1, 3, 4, 5, 6];

/// 图元计数公式（k..l 事实4：`FUN_6f0e5b70` 转录——`DIV≠1 才除`，后减退化
/// 修正；`count`=索引/顶点数、`kind`=图元型）。
pub fn prim_count_e0234(count: u32, kind: PrimKind) -> i32 {
    let k = kind as usize;
    let div = PRIM_VERTS_PER_E0234[k];
    let n = if div != 1 { count / div } else { count };
    n as i32 - PRIM_DEGENERATE_SUB_E0234[k]
}

/// 基类统计累加器域（k..l 事实1：槽 26/27/28 基表体的可执行子集）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SubmitBandStats {
    /// `[this+0x5c]` 绘制调用累计（槽 26 基体 `+=param`）。
    pub draw_acc_05c: i32,
    /// `[this+0x60]` 图元数累计（槽 28 基体 `+=prim_count(暂存)`）。
    pub prims_acc_060: i32,
    /// `[this+0x64]` 调用计数（槽 28 基体 `+=1`）。
    pub calls_064: i32,
    /// `[this+0x74]` 图元型暂存（槽 27 基体）。
    pub kind_staged_074: u32,
    /// `[this+0x78]` 数量暂存（槽 27 基体）。
    pub count_staged_078: u32,
}

impl SubmitBandStats {
    /// 槽 26 基体（`5bc0(param)`：绘制累计 +=param）。
    pub fn band_begin_05c(&mut self, param: i32) {
        self.draw_acc_05c += param;
    }
    /// 槽 27 基体（`5bd0(kind,count)`：暂存对）。
    pub fn tex_submit_stage_074_078(&mut self, kind: u32, count: u32) {
        self.kind_staged_074 = kind;
        self.count_staged_078 = count;
    }
    /// 槽 28 基体（`5ba0`：图元累计 +=prim_count(暂存) + 调用计数++；
    /// 暂存型越界（≥6）=不猜，返 None 不累加）。
    pub fn tex_submit_core_060_064(&mut self) -> Option<i32> {
        let kind = PrimKind::try_from(self.kind_staged_074).ok()?;
        let p = prim_count_e0234(self.count_staged_078, kind);
        self.prims_acc_060 += p;
        self.calls_064 += 1;
        Some(p)
    }
}

impl TryFrom<u32> for PrimKind {
    type Error = ();
    fn try_from(v: u32) -> Result<Self, Self::Error> {
        Ok(match v {
            0 => PrimKind::Points,
            1 => PrimKind::Lines,
            2 => PrimKind::LineStrip,
            3 => PrimKind::Triangles,
            4 => PrimKind::TriangleStrip,
            5 => PrimKind::TriangleFan,
            _ => return Err(()),
        })
    }
}

/// GL 绘制站形状（k..l 事实2：槽 28 `FUN_6f0f1750` 的重建侧等价形——
/// 暂存三元组消费点+调用序）。GL 端逐参=glDrawElements 实参直转录。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GlDrawCallE0234 {
    /// `mode=DAT_6fb66d8c[[this+0xbc0]]`（引擎型→GL 枚举）。
    pub mode: u32,
    /// `count=[this+0xbc4]`（索引数）。
    pub count: u32,
    /// `type=0x1403`（GL_UNSIGNED_SHORT——恒定字面量）。
    pub index_type: u32,
    /// `indices=[this+0xbc8]`（模型输入；设备内存域）。
    pub indices: u32,
    /// `[this+0x504]&0x20==0 → glFinish()` 门读数（false=门开调 glFinish）。
    pub finish_gate_open: bool,
}

/// GL 索引类型字面量（`0x1403`=GL_UNSIGNED_SHORT，k..l 事实2 直转录）。
pub const GL_UNSIGNED_SHORT_E0234: u32 = 0x1403;

/// GL 绘制站决策（槽 27 暂存镜像+槽 28 发射；`flag_504_20`=`[this+0x504]&0x20`
/// 读数）。型越界=不猜（None——发射域外位形不冒充）。
pub fn gl_draw_elements_e0234(
    kind: u32,
    count: u32,
    indices: u32,
    flag_504_20: bool,
) -> Option<GlDrawCallE0234> {
    let k = PrimKind::try_from(kind).ok()?;
    Some(GlDrawCallE0234 {
        mode: PRIM_GL_MODE_E0234[k as usize],
        count,
        index_type: GL_UNSIGNED_SHORT_E0234,
        indices,
        finish_gate_open: !flag_504_20,
    })
}

/// D3D 绘制站形状（k..l 事实3：槽 28 `FUN_6f0ee9f0`——设备指针
/// `[this+0x584]`（**E-0226「ec400 创建写站 ppDev=&this+0x584」字段对合**）
/// 的 IDirect3DDevice9 vt+0x148=DrawIndexedPrimitive 虚调+基暂存镜像
/// `+0x714/+0x718`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct D3DDrawCallE0234 {
    /// 设备对象指针（[this+0x584]）。
    pub device_584: u32,
    /// 虚表偏移（恒 0x148=IDirect3DDevice9::DrawIndexedPrimitive 槽）。
    pub vt_off: u32,
    /// 图元型镜像（[this+0x714]←[+0x74]）。
    pub kind_mirror_714: u32,
    /// 数量镜像（[this+0x718]←[+0x78]）。
    pub count_mirror_718: u32,
}

/// D3D 绘制站决策（模型输入=device/暂存镜像；虚调形状不产副作用）。
pub fn d3d_draw_indexed_primitive_e0234(
    device_584: u32,
    kind_staged: u32,
    count_staged: u32,
) -> D3DDrawCallE0234 {
    D3DDrawCallE0234 {
        device_584,
        vt_off: 0x148,
        kind_mirror_714: kind_staged,
        count_mirror_718: count_staged,
    }
}

/// predraw 链形状（k..l 事实5：双后端五连同构，尾步共享 `6f0e54f0`）。
pub struct PredrawChainE0234;
impl PredrawChainE0234 {
    /// GL 链（`6f0eaa30`）：五体 VA。
    pub const GL: [u32; 5] = [
        0x6f0e_ad80,
        0x6f0e_ac20,
        0x6f0e_aa60,
        0x6f0e_b230,
        0x6f0e_54f0,
    ];
    /// D3D 链（`6f0ef910`）：五体 VA。
    pub const D3D: [u32; 5] = [
        0x6f0e_fb60,
        0x6f0e_fac0,
        0x6f0e_f940,
        0x6f0e_fe30,
        0x6f0e_54f0,
    ];
}

// ---------------------------------------------------------------------------
// 渲染态真身面（E-0234 m 消费——2026-11-15 渲染态刀；探针
// probe_e0234_predraw.py 30/30 双跑同哈希 ad71e781…）
// ---------------------------------------------------------------------------

/// 混合模式→GL 源因子表（`DAT_6fb66c30` 前六档零桥钉值：ONE/SRC_ALPHA×3/
/// DST_COLOR×2——m 事实3；档 6/7 表值越界=域外垫不入域）。
pub const BLEND_SRC_E0234: [u32; 6] = [0x1, 0x302, 0x302, 0x302, 0x306, 0x306];
/// 混合模式→GL 目标因子表（`DAT_6fb66c48` 前六档：ZERO/ONE_MINUS_SRC_ALPHA×2/
/// ONE/ZERO/SRC_COLOR）。
pub const BLEND_DST_E0234: [u32; 6] = [0x0, 0x303, 0x303, 0x1, 0x0, 0x300];

/// 混合模式档（m 事实3 六档语义定名）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlendModeE0234 {
    /// 档 0=(ONE,ZERO)：不透明。
    Opaque = 0,
    /// 档 1/2=(SRC_ALPHA,ONE_MINUS_SRC_ALPHA)：标准 α。
    Alpha = 1,
    /// 档 3=(SRC_ALPHA,ONE)：加色 α。
    AdditiveAlpha = 3,
    /// 档 4=(DST_COLOR,ZERO)：乘色（目标调制）。
    ModulateDst = 4,
    /// 档 5=(DST_COLOR,SRC_COLOR)。
    DstSrcColor = 5,
}

/// 混合对查询（`glBlendFunc(SRC[mode], DST[mode])` 实参面；域外=Err 不猜）。
pub fn blend_pair_e0234(mode: u32) -> Result<(u32, u32), u32> {
    match mode {
        0 => Ok((BLEND_SRC_E0234[0], BLEND_DST_E0234[0])),
        1 | 2 => Ok((BLEND_SRC_E0234[1], BLEND_DST_E0234[1])),
        3 => Ok((BLEND_SRC_E0234[3], BLEND_DST_E0234[3])),
        4 => Ok((BLEND_SRC_E0234[4], BLEND_DST_E0234[4])),
        5 => Ok((BLEND_SRC_E0234[5], BLEND_DST_E0234[5])),
        other => Err(other),
    }
}

/// 纹理单元 env 模式（m 事实2：`glTexEnvi(TEXTURE_ENV, ENV_MODE,
/// (mode!=1)+0x2100)`——mode==1→GL_MODULATE(0x2100)/否则 GL_DECAL(0x2101)；
/// mode==0=单元禁用位形（glDisable(TEXTURE_2D)+DisableClientState））。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TexUnitEnvE0234 {
    /// mode 0：单元禁用（双 Disable）。
    Disabled,
    /// mode 1：GL_MODULATE=0x2100。
    Modulate,
    /// 其余：GL_DECAL=0x2101。
    Decal,
}

/// 纹理单元决策（m 事实2 单元环逐单元位形；`tex_obj`=设备槽0 虚调实参
/// 〔纹理对象〕与 `bind_name`=[obj+0x30] 由设备域供给——形状面以逻辑值承载）。
pub fn tex_unit_env_e0234(mode: u32) -> TexUnitEnvE0234 {
    match mode {
        0 => TexUnitEnvE0234::Disabled,
        1 => TexUnitEnvE0234::Modulate,
        _ => TexUnitEnvE0234::Decal,
    }
}

/// 裁剪矩形域（m 事实4：`FUN_6f0e6bc0` 的 dest 对象布局——`[0]`=active、
/// `[1..4]`=min_x/min_y/max_x/max_y、`[5]`=全视口宽、`[6]`=全视口高）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClipRectE0234 {
    /// 置活旗（`*param_1=1`）。
    pub active: bool,
    pub min_x: i32,
    pub min_y: i32,
    pub max_x: i32,
    pub max_y: i32,
    /// `[5]` 全视口宽（空交集复位用）。
    pub full_w: i32,
    /// `[6]` 全视口高。
    pub full_h: i32,
}

/// 裁剪并集（`FUN_6f0e6bc0` 直转录）：源矩形 `(x,y,x2,y2)` 有效（x<x2 ∧
/// y<y2）→与 dest 四向钳位合并（max(min)/min(max)）；无效→**复位全视口
/// {0,0,full_w,full_h}**（原文 dest[3]=dest[6]/dest[4]=dest[5]）。
pub fn clip_union_e0234(dest: &ClipRectE0234, src: (i32, i32, i32, i32)) -> ClipRectE0234 {
    let mut d = *dest;
    d.active = true;
    let (x, y, x2, y2) = src;
    if x < x2 && y < y2 {
        d.min_x = d.min_x.max(x);
        d.min_y = d.min_y.max(y);
        d.max_x = d.max_x.min(x2);
        d.max_y = d.max_y.min(y2);
    } else {
        d.min_x = 0;
        d.min_y = 0;
        d.max_x = d.full_w;
        d.max_y = d.full_h;
    }
    d
}

/// 渲染态脏机制形状（m 事实5+6：`54f0` flush+`5840` 暂存的 staged/shadow/
/// dirty 三域机制模型）。`stage`=5840 形（值入暂存+与影子比对置脏）；
/// `flush`=54f0 形（脏行逆序→差异→槽1 apply 回调（idx）→影子更新+行清+计数清）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderStateDirtyE0234 {
    /// 值源行（`[0x52c]+idx*0x14` 的行值三字段——形状面取单值）。
    pub staged: Vec<(u32, u32)>, // (idx, value)
    /// 影子表（`[0x538]+idx*0xc`）。
    pub shadow: Vec<(u32, u32)>,
}

impl RenderStateDirtyE0234 {
    /// `5840` 形：暂存+对影子比对（暂存值≠影子=脏——影子缺行亦脏；同值
    /// =不脏）。返回脏位。
    pub fn stage(&mut self, idx: u32, value: u32) -> bool {
        if let Some(p) = self.staged.iter().position(|(i, _)| *i == idx) {
            self.staged[p].1 = value;
        } else {
            self.staged.push((idx, value));
        }
        !self.shadow.iter().any(|(i, v)| *i == idx && *v == value)
    }
    /// `54f0` 形：flush——差异行（暂存≠影子）逆序回调槽1 apply(idx)，
    /// 影子更新+暂存清空。返回 apply 序列。
    pub fn flush(&mut self, mut apply: impl FnMut(u32)) -> Vec<u32> {
        let mut applied = Vec::new();
        let staged = std::mem::take(&mut self.staged);
        for (idx, value) in staged.iter().rev() {
            if !self.shadow.iter().any(|(i, v)| i == idx && v == value) {
                apply(*idx);
                applied.push(*idx);
                if let Some(p) = self.shadow.iter().position(|(i, _)| i == idx) {
                    self.shadow[p].1 = *value;
                } else {
                    self.shadow.push((*idx, *value));
                }
            }
        }
        applied
    }
}

// ---------------------------------------------------------------------------
// 渲染带终批（E-0234 n 消费——2026-11-16 设备真值六表族收编刀；探针
// probe_e0234_d3dwrap.py 11/11 双跑同哈希 d808ea20…）
// ---------------------------------------------------------------------------

/// alpha ref 表（n 事实1：`DAT_6fb66618` 六档零桥钉值 {255,192,4,4,4,4}——
/// `FUN_6f0e5200(mode)`=`*(表+mode*4)`；与混合表对同域索引：档 0=255/1=192/
/// 2-5=4。消费点=`eb230` `glAlphaFunc(GL_GREATER, trunc(表值)×1/255)`。
pub const ALPHA_REF_E0234: [u32; 6] = [255, 192, 4, 4, 4, 4];

/// alpha ref 取值（`6f0e5200` 直转录；域外=Err 不猜——表外索引未证）。
pub fn alpha_ref_e0234(mode: u32) -> Result<u32, u32> {
    match mode {
        0..=5 => Ok(ALPHA_REF_E0234[mode as usize]),
        other => Err(other),
    }
}

/// alpha ref→glAlphaFunc 实参（n 事实1+ m 事实2：`trunc(表值)×0.003921569`；
/// 域外=Err）。`mode` 与 [`blend_pair_e0234`] 同档域。
pub fn alpha_test_ref_e0234(mode: u32) -> Result<f32, u32> {
    alpha_ref_e0234(mode).map(|v| (v as f32) * 0.003_921_569)
}

/// "Gfx NoFog" 注册表门锚（n 事实2：`efd0` 一次性读
/// `Ordinal_423("Warcraft III","Gfx NoFog",0,&DAT_6fbc5ee0)`——Storm#423 族
/// =**E-0138 AllowLocalFiles 同族交叉**；一次性旗 `DAT_6fbc5edc`。偏好键
/// 语义归 prefs 交叉窗，此处仅 VA/串锚）。
pub const GFX_NOFOG_GATE_E0234: u32 = 0x6f0e_efd0;

/// D3D 纹理级 setter 形状（n 事实4：`ef460(stage,value)`——脏域门
/// `[0x1348+stage*8]==-1 ∨ [0x134c+stage*8]!=value`→设备（`[this+0x584]`，
/// E-0226 对合）`vt+0x104`=IDirect3DDevice9::SetTextureStageState 虚调+
/// 双脏域写回）。
pub const D3D_STAGE_SETTER_E0234: u32 = 0x6f0e_f460;
/// D3D 纹理级 setter 虚表偏移（IDirect3DDevice9::SetTextureStageState）。
pub const D3D_STAGE_SETTER_VT_OFF_E0234: u32 = 0x104;

// ---------------------------------------------------------------------------
// GL 状态域深读（E-0234 m raw 深读消费——2026-11-15 状态域刀；m 轮签名级
// 升级为参数级：雾域 eac20 全参数面+深度域 eaa60 渲染态位解码）
// ---------------------------------------------------------------------------

/// 雾模式表（`DAT_6fb66c60` 前三档零桥钉值：GL_LINEAR/GL_EXP/GL_EXP2；
/// 域 0..=2——后续 dword 为邻表渗入不入域）。`glFogi(GL_FOG_MODE=0xb65,
/// 表[模式])`。
pub const FOG_MODE_E0234: [u32; 3] = [0x2601, 0x800, 0x801];

/// 雾模式查询（域外=Err 不猜）。
pub fn fog_mode_e0234(mode: u32) -> Result<u32, u32> {
    match mode {
        0..=2 => Ok(FOG_MODE_E0234[mode as usize]),
        other => Err(other),
    }
}

/// 雾参数暂存域（m 深读：eac20 暂存/影备偏移对——mode@0x374/start@0x378/
/// end@0x37c/density@0x380/color RGBA 字节@0x384..0x387；影备 0x4f0..0x500）。
///
/// **字段名勘正（E-0304 增补四事实㉔，2026-11-29）**：按 `glFogf` 实参的 pname 常量定名——
/// `+0x378→glFogf(0xB63 GL_FOG_START)`、`+0x37c→glFogf(0xB64 GL_FOG_END)`、
/// `+0x380→glFogf(0xB62 GL_FOG_DENSITY)`（同步体 `FUN_6f0eac20@0x6f0eac77/cd3`、回放
/// `FUN_6f0ea500@0x6f0ea884/8ae` 两站同序）。旧标「+0x378 密度／+0x380 起点」沿 E-0022 三位轮换
/// （E-0056 已挂起重读），GL 发射数值不变、仅字段名；运行期互证＝`UI\MiscData.txt`
/// `[MenuZFog]` 第 2 组（起 0／终 7000／密 1）与主菜单设备读数逐字段相等。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FogParamsE0234 {
    /// `[0x374]` 模式（0..=2）。
    pub mode: u32,
    /// `[0x378]` 起点（`glFogf(0xb63 GL_FOG_START)`）。
    pub start: f32,
    /// `[0x37c]` 终点（`glFogf(0xb64 GL_FOG_END)`）。
    pub end: f32,
    /// `[0x380]` 密度（`glFogf(0xb62 GL_FOG_DENSITY)`）。
    pub density: f32,
    /// `[0x384..0x387]` RGBA 字节（GL_FOG_COLOR=0xb66——×1/255 归一发射）。
    pub color: [u8; 4],
}

/// 雾域单条 GL 发射（eac20 逐字段脏检查产物；体序＝mode→start→end→density→color）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FogCallE0234 {
    /// `glFogi(0xb65, 表[mode])`。
    Mode(u32),
    /// `glFogf(0xb63, start)`。
    Start(f32),
    /// `glFogf(0xb64, end)`。
    End(f32),
    /// `glFogf(0xb62, density)`。
    Density(f32),
    /// `glFogfv(0xb66, [R,G,B,A]×1/255)`。
    Color([f32; 4]),
}

/// 雾域逐字段脏检查（eac20 直转录：字段≠影备才发射；色比较键=色域首字节
/// `[0x384]` vs 影备 `[0x500]`——同值不发射）。模式越界=该字段跳过（不猜）。
pub fn fog_calls_e0234(staged: &FogParamsE0234, shadow: &FogParamsE0234) -> Vec<FogCallE0234> {
    let mut out = Vec::new();
    if staged.mode != shadow.mode {
        if let Ok(m) = fog_mode_e0234(staged.mode) {
            out.push(FogCallE0234::Mode(m));
        }
    }
    if staged.start != shadow.start {
        out.push(FogCallE0234::Start(staged.start));
    }
    if staged.end != shadow.end {
        out.push(FogCallE0234::End(staged.end));
    }
    if staged.density != shadow.density {
        out.push(FogCallE0234::Density(staged.density));
    }
    if staged.color[0] != shadow.color[0] {
        let n = staged.color.map(|b| b as f32 * 0.003_921_569);
        out.push(FogCallE0234::Color(n));
    }
    out
}

/// 深度/杂项渲染态位域解码（m 深读：eaa60——暂存位字 `[0x38c]` vs 影备
/// `[0x508]`，位序经 `FUN_6f0eb3c0(暂存,影备,位序,&出值)` 逐位；本模型=
/// 位差异语义表）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DepthBitCallE0234 {
    /// 位 0：`glEnable/glDisable(0xb50)`——**0xb50=GL_LIGHTING**（u 轮勘误：
    /// 刀15 初记 DEPTH_TEST 有误；GL 枚举 0xb50=光照总开关）。
    Lighting(bool),
    /// 位 1：`FUN_6f0ea2d0()`=**NoFog 偏好读取体**（u 轮定谳：与 efd0 同构）
    /// ——值=`"Gfx NoFog"` 注册表读数；`0→glDisable(0xb60=GL_FOG)/≠0→
    /// glEnable`。**使能值=偏好读数非位值**（NoFog 偏好的 GL 实装点）。
    FogFromPref(bool),
    /// 位 2：`glDepthFunc((值==0)*4+0x203)`——值 0=GL_LEQUAL(0x203)/
    /// 非 0=GL_ALWAYS(0x207)。
    DepthFunc(u32),
    /// 位 3：`FUN_6f0ea4d0(值)`=**glDepthMask(值)+影子 `[0x574]`**（u 轮
    /// 定谳：位 3 真身=深度掩码，返先前影子值）。
    DepthMask(bool),
    /// 位 4：`glEnable/glDisable(0xb44=GL_CULL_FACE)`。
    CullFace(bool),
    /// 位 5：`glDrawBuffer(0x404=GL_FRONT/0x405=GL_BACK)`（u 轮勘误：
    /// 刀15 初记 BACK/FRONT_AND_BACK 有误）——**原文实参恒
    /// `eb3c0(0,0,5,…)`（双零字面量非暂存/影备）⇒ 位 5 恒无差异=本站点
    /// 死支**（分支不可达；建模保留枚举供位形对照，发射面永不出）。
    DrawBuffer(u32),
}

/// 渲染态位差异发射（eaa60 直转录；`staged_bits`/`shadow_bits`=位字，
/// `nofog_pref`=`"Gfx NoFog"` 偏好读数——位 1 的使能值源，u 轮定谳）。
/// 位比较原语=`FUN_6f0eb3c0`→`FUN_6f0ea2a0`（w 轮真身：
/// `(1<<(bit&0x1f) & ~shadow & staged)!=0`——staged-set∧shadow-clear；
/// eb3c0 双调=隐寄存器换位 XOR）。
/// 返回按位序的发射序；**位 5 不参与**——原文实参恒 `(0,0)`（双零字面量）
/// ⇒ 恒无差异=死支（见 [`DepthBitCallE0234::DrawBuffer`] 注记）。
pub fn depth_bit_calls_e0234(
    staged_bits: u32,
    shadow_bits: u32,
    nofog_pref: bool,
) -> Vec<DepthBitCallE0234> {
    let mut out = Vec::new();
    for bit in 0..5u32 {
        if (staged_bits >> bit) & 1 == (shadow_bits >> bit) & 1 {
            continue; // 位无差异不发射。
        }
        let val = (staged_bits >> bit) & 1;
        out.push(match bit {
            0 => DepthBitCallE0234::Lighting(val != 0),
            1 => DepthBitCallE0234::FogFromPref(nofog_pref),
            2 => DepthBitCallE0234::DepthFunc(if val == 0 { 0x203 } else { 0x207 }),
            3 => DepthBitCallE0234::DepthMask(val != 0),
            _ => DepthBitCallE0234::CullFace(val != 0),
        });
    }
    out
}

// ---------------------------------------------------------------------------
// GL 光照域深读（E-0234 m raw 深读消费——2026-11-16 光照刀；ead80 131L
// 参数级：八灯环+方向归一+双层色归一）
// ---------------------------------------------------------------------------

/// 灯数常量（ead80：`local_58=8` 环计数）。
pub const LIGHT_COUNT_E0234: usize = 8;
/// 灯枚举基（`local_68=0x4000`=GL_LIGHT0；灯 i=0x4000+i）。
pub const GL_LIGHT0_E0234: u32 = 0x4000;

/// 单灯暂存域（ead80 字段族：结构基 this+0x238、stride 0x170——本模型取
/// 逻辑字段）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LightStateE0234 {
    /// 使能位（`[-3]`，==0.0 判关）。
    pub enabled: bool,
    /// `[-2]` w 分量（==0.0=方向光/否则位置光）。
    pub w: f32,
    /// 位置/方向 xyz（`[-1]..[1]`——方向光路径经 **sqrt 归一**）。
    pub pos: [f32; 3],
    /// 漫反射 RGBA 字节（GL_DIFFUSE=0x1200）。
    pub diffuse: [u8; 4],
    /// 漫反射 scale（`[4]`——色=字节×scale×1/255 双层归一）。
    pub diffuse_scale: f32,
    /// 镜面 RGBA 字节（GL_SPECULAR=0x1201——尾段同构）。
    pub specular: [u8; 4],
    /// 镜面 scale（`[5]`）。
    pub specular_scale: f32,
}

/// 单灯 GL 发射（ead80 逐灯产物；发射条件=对应暂存/影子字段差）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LightCallE0234 {
    /// `glEnable/glDisable(0x4000+i)`（使能位差）。
    Enable(bool),
    /// `glLightfv(0x4000+i, 0x1203, v)`——**方向光**（w==0：xyz 归一化
    /// （`1/sqrt(x²+y²+z²)`，零向量原样）+w=0）。
    PositionDirectional([f32; 4]),
    /// `glLightfv(0x4000+i, 0x1203, v)`——位置光（w≠0：xyz 原样+w=1.0）。
    PositionPositional([f32; 4]),
    /// `glLightfv(0x4000+i, 0x1200, 漫反射)`——色=字节×scale×1/255。
    Diffuse([f32; 4]),
    /// `glLightfv(0x4000+i, 0x1201, 镜面)`——同构归一。
    Specular([f32; 4]),
    /// `glLightf(0x4000+i, 0x1208, v)`——GL_CONSTANT_ATTENUATION（u 轮
    /// 补全：全局对 0x36c/0x370 差时**逐灯**发射；刀16 初记「环境光对」
    /// 勘正）。
    ConstantAttenuation(f32),
    /// `glLightf(0x4000+i, 0x1209, v)`——GL_LINEAR_ATTENUATION。
    LinearAttenuation(f32),
}

/// 灯域发射决策（ead80 逐灯转录；`changed_*`=暂存/影子差读数——调用方按
/// 字段差供给，无差=None 不发射）。方向归一：`1/len`（len 与 1.0 差
/// <2.3841858e-07 时跳过归一——原文 epsilon 门）。
pub fn light_calls_e0234(
    light: &LightStateE0234,
    changed_enable: bool,
    changed_position: bool,
    changed_diffuse: bool,
    changed_specular: bool,
    attenuation: Option<(f32, f32)>,
) -> Vec<LightCallE0234> {
    let mut out = Vec::new();
    if changed_enable {
        out.push(LightCallE0234::Enable(light.enabled));
    }
    if changed_position {
        let [x, y, z] = light.pos;
        if light.w == 0.0 {
            // 方向光：xyz **取负**后归一（原文 fVar5=-[0]/fVar8=-[-1]/
            // fVar9=-[1]；len 与 1 差 <2.3841858e-7 跳过归一）。
            let (nx, ny, nz) = (-x, -y, -z);
            let len = nx * nx + ny * ny + nz * nz;
            let v = if (len - 1.0).abs() >= 2.384_185_8e-7 && len > 0.0 {
                let inv = 1.0 / len.sqrt();
                [nx * inv, ny * inv, nz * inv, 0.0]
            } else {
                [nx, ny, nz, 0.0]
            };
            out.push(LightCallE0234::PositionDirectional(v));
        } else {
            out.push(LightCallE0234::PositionPositional([x, y, z, 1.0]));
        }
    }
    let norm = |c: &[u8; 4], s: f32| {
        let k = s * 0.003_921_569;
        [
            c[2] as f32 * k,
            c[1] as f32 * k,
            c[0] as f32 * k,
            c[3] as f32 * k,
        ]
    };
    if changed_diffuse {
        out.push(LightCallE0234::Diffuse(norm(
            &light.diffuse,
            light.diffuse_scale,
        )));
    }
    if changed_specular {
        out.push(LightCallE0234::Specular(norm(
            &light.specular,
            light.specular_scale,
        )));
    }
    // 衰减对（u 轮补全：发射位于逐灯字段之后——体序尾段）。
    if let Some((c, l)) = attenuation {
        out.push(LightCallE0234::ConstantAttenuation(c));
        out.push(LightCallE0234::LinearAttenuation(l));
    }
    out
}

// ---------------------------------------------------------------------------
// 深度写唯一状态路 + 混合趟零深度写（2026-12-03 E-0234 增补 Q3 消费——
// 探针 probe_ui_audio_render_tail_static.py 90/90 + tail-emu.py 37/37 双跑
// 同哈希；E-0291 未决① 裁定）
// ---------------------------------------------------------------------------

/// 渲染态状态字 `+0x388`（与影备 `+0x504` 对；逐位经 `eb3c0` 求变值后落
/// `eaa60` 分派）。ctor `+0x388=0x7f`（活档指令起点 `0x6f0e43d7`——
/// `c7 86 88 03 00 00 7f`）。
pub const STATE_WORD_OFF: usize = 0x388;
/// 状态字影备偏移。
pub const STATE_SHADOW_OFF: usize = 0x504;
/// 状态块（逐趟记录）偏移（块 d0 = 第 0 dword；blend code = 块 `+0x14`）。
pub const STATE_BLOCK_OFF: usize = 0x38c;
/// 状态块影备偏移。
pub const STATE_BLOCK_SHADOW_OFF: usize = 0x508;
/// 深度掩码影子偏移（`FUN_6f0ea4d0` 去重门 `[dev+0x574]≠新值`）。
pub const DEPTH_MASK_SHADOW_OFF: usize = 0x574;
/// ctor 状态字初值（`0x6f0e43da` 活档：`0x7f`——bit0..bit6 全置，bit3=1）。
pub const STATE_WORD_INIT: u32 = 0x7f;
/// ctor 写站（活档字节 `c7 86 88 03 00 00 7f 00 00 00`——`mov dword
/// [0x388],0x7f`；指令起点 0x6f0e43d7）。
pub const STATE_WORD_INIT_SITE: u32 = 0x6f0e_43d7;

/// 位比较原语 `FUN_6f0ea2a0`（E-0234 增补③：`ea2a0(state,block,bit)=
/// ((1<<bit)&~block&state)!=0`——**块为强制关掩码**：块对应位=1 → 该位有效值
/// 被强制 0）。`FUN_6f0eb3c0(new,old,newBlock,oldBlock,bit,&out)` 用其求变值
/// 并回填 out。
pub fn state_bit_e0234(state_word: u32, block_word: u32, bit: u32) -> bool {
    ((1u32 << (bit & 0x1f)) & !block_word & state_word) != 0
}

/// 深度掩码有效值（`ea2a0` bit3 轮）：`((1<<3)&~block&state)!=0`——契约=
/// 保持 state bit3=1、块 d0 bit3=0；任何「混合趟关闭深度写」的实现均无字节
/// 证据（E-0234 增补⑦）。`ea4d0` 仅当 `[dev+0x574]≠新值` 才调 glDepthMask
/// 并回写（保存/恢复语义）。
pub fn depth_mask_value_e0234(state_word: u32, block_word: u32) -> bool {
    state_bit_e0234(state_word, block_word, 3)
}

/// glDepthMask 证据锚（E-0234 增补①）。
///
/// IAT 引用恰 3 站：`0x6f0ea4e8`（`FUN_6f0ea4d0` 变更门内 `ff15`）、
/// `0x6f0ea954`（`FUN_6f0ea500` 帧尾直发）、`0x6f7729d6`（`ff25` thunk）。
pub const GL_DEPTHMASK_IAT_SITES_E0234: [u32; 3] = [0x6f0e_a4e8, 0x6f0e_a954, 0x6f77_29d6];
/// glDepthMask 导入 thunk 指针槽（活档 `ff15 44e5946f` = `call [0x6f94e544]`）。
pub const GL_DEPTHMASK_IAT_SLOT_E0234: u32 = 0x6f94_e544;
/// 深度掩码设置体 `FUN_6f0ea4d0`（变更门 + 回写 `[0x574]`，返先前值）。
pub const DEPTH_MASK_SETTER_E0234: u32 = 0x6f0e_a4d0;
/// 深度写分派体 `FUN_6f0eaa60`（逐位 `eb3c0` 求变值；bit3 轮落 ea4d0）。
pub const STATE_APPLY_E0234: u32 = 0x6f0e_aa60;

/// 混合趟应用体 `FUN_6f0eb230`（E-0234 增补⑤：blend code=块 `+0x14`；
/// 0→双 Disable(0xbe2/0xbc0)；非 0→glEnable 0xbc0＋glBlendFunc（表
/// 0x6fb66c30/48）＋glAlphaFunc/纹理阶段；**全 102 条无 glDepthMask**）。
pub const BLEND_PASS_E0234: u32 = 0x6f0e_b230;
/// 混合趟块 blend code 偏移（`+0x14`；0=关混合）。
pub const BLEND_CODE_OFF: usize = 0x14;
/// 混合趟 glDepthMask 调用计数（静态 + 真跑均为 0——「混合趟关深度写」无
/// 字节证据，E-0234 增补⑤⑦）。
pub const BLEND_PASS_DEPTHMASK_CALLS_E0234: usize = 0;

/// 混合趟单步效果（`eb230` 体序）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlendPassOpE0234 {
    /// blend code==0：glDisable(GL_BLEND 0xbe2) + glDisable(GL_ALPHA_TEST 0xbc0)。
    DisableBlend,
    DisableAlphaTest,
    /// blend code!=0：glEnable(GL_ALPHA_TEST 0xbc0)。
    EnableAlphaTest,
    /// glBlendFunc(SRC[mode], DST[mode])（表 0x6fb66c30/48）。
    BlendFunc(u32, u32),
    /// glAlphaFunc(GL_GREATER, trunc(表值)×1/255)。
    AlphaFunc(u32),
}

/// 混合趟发射决策（`eb230` 直转录）：blend code==0 → 关混合双 Disable；
/// 非 0 → 开 α 测试＋混合对＋α 函数。**永不产生 glDepthMask**
/// （`BLEND_PASS_DEPTHMASK_CALLS_E0234=0`）。混合档域外（>5）=不猜，返 None。
pub fn blend_pass_e0234(blend_code: u32) -> Option<Vec<BlendPassOpE0234>> {
    if blend_code == 0 {
        return Some(vec![
            BlendPassOpE0234::DisableBlend,
            BlendPassOpE0234::DisableAlphaTest,
        ]);
    }
    let (src, dst) = blend_pair_e0234(blend_code).ok()?;
    let alpha = alpha_ref_e0234(blend_code).ok()?;
    Some(vec![
        BlendPassOpE0234::EnableAlphaTest,
        BlendPassOpE0234::BlendFunc(src, dst),
        BlendPassOpE0234::AlphaFunc(alpha),
    ])
}

/// SetStateBit 包装 `FUN_6f0e3480`（E-0234 增补④：调设备 `vt+0x94`
/// (arg1=ecx, arg2=edx)；仅两 caller `0x6f378928`（edx=0）与 `0x6f378970`
/// （edx=`FUN_6f0e3470` 返回状态值）——**静态无 bit3 单点关闭站**）。
pub const SET_STATE_BIT_WRAPPER_E0234: u32 = 0x6f0e_3480;
/// SetStateBit 包装虚表偏移（设备 vt+0x94）。
pub const SET_STATE_BIT_VT_OFF_E0234: u32 = 0x94;
/// 包装两 caller（静态；无 bit3 单点关闭）。
pub const SET_STATE_BIT_CALLERS_E0234: [u32; 2] = [0x6f37_8928, 0x6f37_8970];

/// 纯纹理通道装载器 `FUN_6f13ac00`（E-0291 未决① 裁定：callees 仅
/// `FUN_6f137c80`〔取层数 1/2〕+`FUN_6f137cc0`〔逐单元装载；n=2→实参 0/1
/// 两次，n=1→实参 0 一次〕；callers 3 = `0x6f13a2ef/0x6f13a421/0x6f13a737`；
/// **全函数无任何 0x6f94e* 设备/GL 调用**——u 轮「趟设置站」嫌疑撤销）。
pub const TEXTURE_CHANNEL_LOADER_E0234: u32 = 0x6f13_ac00;
/// 装载器取层数体（1/2）。
pub const TEX_LOADER_LAYER_COUNT_E0234: u32 = 0x6f13_7c80;
/// 装载器逐单元装载体。
pub const TEX_LOADER_UNIT_E0234: u32 = 0x6f13_7cc0;
/// 装载器三 caller（静态）。
pub const TEX_LOADER_CALLERS_E0234: [u32; 3] = [0x6f13_a2ef, 0x6f13_a421, 0x6f13_a737];

/// 深度写契约（E-0234 增补⑦ 可落码契约；重建侧实现须守）。
///
/// 1. 混合开启只用块 blend code（`+0x14`，0=关混合）；
/// 2. 深度测试/深度写保持 state bit3=1、块 d0 bit3=0（强制关掩码位=0 才允许
///    深度写生效）；
/// 3. 混合趟（`eb230`）零 glDepthMask——任何「混合趟关闭深度写」的实现均无
///    字节证据；
/// 4. `eaa60` 为深度写唯一状态路（逐位 `eb3c0` 求变值→`ea4d0` 变更门）。
///
/// GL 槽 `+0x34(6f0f0a90)/+0x40(6f0f0bf0)` 的 ea4d0 调用=临时强制 1 后恢复
/// 旧值（save/restore），不构成混合趟关深度写。
#[derive(Debug, Clone, Copy)]
pub struct DepthWriteContractE0234;

impl DepthWriteContractE0234 {
    /// 深度写唯一状态路：state bit3 与块 d0 bit3 掩码合成有效值。
    pub const fn effective_depth_write(state_word: u32, block_word: u32) -> bool {
        ((1u32 << 3) & !block_word & state_word) != 0
    }

    /// 混合趟零深度写断言（静态 + 真跑均 0）。
    pub const BLEND_PASS_DEPTH_WRITES: usize = 0;
}
