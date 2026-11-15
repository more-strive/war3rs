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
