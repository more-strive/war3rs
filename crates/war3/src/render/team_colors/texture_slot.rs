//! 键匹配替换纯核（E-0279 增补（SPLAT-EV）A/B 节消费，2026-12-06 TEAMCOLOR-W）。
//!
//! 权威面＝`docs/evidence/e0279.md`「增补（SPLAT-EV）」A/B/C 三节；验收向量＝
//! `evidence/summaries/splat-ev-static.txt` 第 59–65 行（S10 七检，预期值机械解析）。
//! **证据档位＝静态钉转录，没有执行台向量**——常量与形名按静态钉，注释与测试标
//! 「静态钉级」。
//!
//! - **施加原语 `FUN_6f186f40(model, edx=纹理句柄, [esp+4]=材质 replaceableId 匹配键)` ret 4**
//!   （A 节；S10 第 59 行）：外体门 `[model+0x20]` 非零 ⇒
//!   `FUN_6f134530(ecx=[model+0x20], edx=纹理, 栈{匹配键, 1})`。
//! - **内体分派 `FUN_6f134530`**：门 `[inner+0x94]&0x10` ⇒ 队列形
//!   `FUN_6f1328c0`（`FUN_6f132ca0` 匹配→`FUN_6f135bf0` 写→`FUN_6f197840`／
//!   `FUN_6f136e20` 入队）／否则直写形 `FUN_6f1329b0`（匹配→`FUN_6f135bf0` 写）。
//!   **bit4 的语义与队列冲刷时机未取证——只落门与形名，不解释**；入队体语义
//!   同未取证（[`ApplyOutcome::queued_gates`] 只记门命中）。
//! - **写体 `FUN_6f135bf0(geoset, edx=键, [ebp+8]=纹理)`**：材质表 `[geoset+0x38]`
//!   {count +0xc, base +0x10}、材质步长 0x2c、匹配 `材质+0x14 == 键`（+0x14 为
//!   首个 ID dword）→纹理写 `材质+0x1c`（`FUN_6f04f200` thiscall 加引用＋旧柄
//!   释放）。队列形的 `FUN_6f132ca0` 扫 +0x14/+0x18 两 dword（geoset 级门），
//!   写体仍只认 +0x14——id1 独命中 geoset 入门集、不产写记录。
//! - geoset 数组＝`[inner+0x2c]` 计数／`[inner+0x30]` 指针。
//!
//! **未取证沿留（登记不改）**：+0x18 第二 ID dword 的含义（适配 [`MdlxLayerKey::id1`]
//! ＝显式输入缺省 0）；键 0x15/0x16（`FUN_6f336dd0` 克隆与皮肤带：`FUN_6f6fe6d0` 装
//! →`FUN_6f0a3300(model,0x15/0x16)` 子对象）、0x15（`FUN_6f36d230`，装载族
//! `[ebx+0x1c8]` 名注册 `FUN_6f051310`）、0x1f（`FUN_6f5da930`，
//! `FUN_6f6a0ad0(obj,0x1f)`）与运行期解析值键（`FUN_6f6a6d90`，`FUN_6f6a22c0`）
//! 的纹理语义不在证据内——只登记常量不实现；零旧柄的释放守卫未取证（产品按
//! 「旧纹理非零才计释放」承载，登记）。
//!
//! **MDLX 适配语义**：以「层引用的 TEXS 记录的 replaceable＝匹配键」为匹配
//! （B 节：MDLX 材质 replaceableId 1=TeamColor、2=TeamGlow 由匹配键字节背书，
//! S10 第 64 行）；适配器逐层给出 {replaceable, texture_id}，纹理句柄映射由
//! 调用方显式闭包承载。

use crate::model::MdlxModel;

// ===== 常量锚（S10 第 59–62 行静态钉；A 节） =====

/// 施加原语（FUN_6f186f40：外体门→内体分派；ret 4）。
pub const FN_MATCH_APPLY: u32 = 0x6f18_6f40;
/// 内体分派（FUN_6f134530：bit4 门→队列形／直写形）。
pub const FN_INNER_DISPATCH: u32 = 0x6f13_4530;
/// 队列形（FUN_6f1328c0：匹配→写→入队）。
pub const FN_QUEUED_FORM: u32 = 0x6f13_28c0;
/// 直写形（FUN_6f1329b0：匹配→写）。
pub const FN_DIRECT_FORM: u32 = 0x6f13_29b0;
/// 队列形匹配器（FUN_6f132ca0：扫 +0x14/+0x18 两 dword）。
pub const FN_QUEUED_MATCHER: u32 = 0x6f13_2ca0;
/// 写体（FUN_6f135bf0：匹配 +0x14→纹理写 +0x1c）。
pub const FN_WRITE_BODY: u32 = 0x6f13_5bf0;
/// 队列形入队原语（FUN_6f197840——语义未取证，只登记）。
pub const FN_QUEUE_ENTRY_A: u32 = 0x6f19_7840;
/// 队列形入队原语（FUN_6f136e20——语义未取证，只登记）。
pub const FN_QUEUE_ENTRY_B: u32 = 0x6f13_6e20;
/// 旧纹理管理原语（FUN_6f132d10——A 节 `[geoset]` 旧纹理管理面，体未逐）。
pub const FN_OLD_TEX_MGMT_A: u32 = 0x6f13_2d10;
/// 旧纹理管理原语（FUN_6f132b90——同上）。
pub const FN_OLD_TEX_MGMT_B: u32 = 0x6f13_2b90;
/// 旧柄释放原语（FUN_6f04f1a0——零柄守卫未取证）。
pub const FN_OLD_TEX_RELEASE: u32 = 0x6f04_f1a0;
/// 纹理加引用原语（FUN_6f04f200 thiscall——每次命中写恰一次，S10 第 62 行）。
pub const FN_TEX_ADD_REF: u32 = 0x6f04_f200;

/// 外体门字段（`[model+0x20]` 非零门）。
pub const MODEL_INNER_GATE_OFF: usize = 0x20;
/// 内体模式旗字段（`[inner+0x94]`；bit4→队列形）。
pub const MODEL_MODE_FLAGS_OFF: usize = 0x94;
/// 队列形门位（bit4=0x10——语义未取证）。
pub const MODE_QUEUE_BIT: u32 = 0x10;
/// geoset 数组计数（`[inner+0x2c]`）。
pub const MODEL_GEOSET_COUNT_OFF: usize = 0x2c;
/// geoset 数组指针（`[inner+0x30]`）。
pub const MODEL_GEOSET_BASE_OFF: usize = 0x30;
/// geoset 材质表指针（`[geoset+0x38]`）。
pub const GEOSET_MAT_TABLE_OFF: usize = 0x38;
/// 材质表 count 偏移（`{count +0xc, base +0x10}`）。
pub const MAT_TABLE_COUNT_OFF: usize = 0xc;
/// 材质表 base 偏移。
pub const MAT_TABLE_BASE_OFF: usize = 0x10;
/// 材质记录步长（0x2c）。
pub const MAT_RECORD_STRIDE: usize = 0x2c;
/// 首个 ID dword 偏移（+0x14——直写形与写体匹配键）。
pub const MAT_RECORD_ID0_OFF: usize = 0x14;
/// 第二 ID dword 偏移（+0x18——队列形匹配器扫描；含义未取证）。
pub const MAT_RECORD_ID1_OFF: usize = 0x18;
/// 纹理槽偏移（+0x1c——`FUN_6f04f200` 加引用写入面）。
pub const MAT_RECORD_TEXTURE_OFF: usize = 0x1c;
/// `FUN_6f134530` 第二栈参常量（A 节 栈{匹配键, 1}）。
pub const STACK_FLAG: u32 = 1;

/// TeamColor 名数组（`[0x6fbe6188]`——B 节/S10 第 64 行）。
pub const TEAM_COLOR_ARRAY: u32 = 0x6fbe_6188;
/// TeamGlow 名数组（`[0x6fbe61a0]`）。
pub const TEAM_GLOW_ARRAY: u32 = 0x6fbe_61a0;
/// 匹配键：TeamColor（MDLX replaceableId 1 由匹配键字节背书）。
pub const KEY_TEAM_COLOR: u32 = 1;
/// 匹配键：TeamGlow（replaceableId 2）。
pub const KEY_TEAM_GLOW: u32 = 2;

// ===== 站点表（B 节；S10 第 63/65 行机械值） =====

/// `FUN_6f186f40` 调用 7 站 5 宿主（S10 第 63 行计数表——(宿主入口, 站数)）。
/// 第 4 行宿主入口回溯记 `0x6f5da920`（探针 entry_of 无 int3 垫启发式在案）；
/// B 节体名＝`FUN_6f5da930`。
pub const CALL_SITE_HOSTS: [(u32, usize); 5] = [
    (0x6f33_6dd0, 2), // 克隆与皮肤带：键 0x15/0x16（FUN_6f6fe6d0 装→FUN_6f0a3300 子对象）
    (0x6f33_9390, 2), // 双槽施加：键 1（TeamColor）／键 2（TeamGlow）
    (0x6f36_d230, 1), // 装载族 [ebx+0x1c8] 名注册 FUN_6f051310：键 0x15
    (0x6f5d_a920, 1), // FUN_6f6a0ad0(obj,0x1f)：键 0x1f（B 节体名 FUN_6f5da930）
    (0x6f6a_6d90, 1), // 运行期解析值 FUN_6f6a22c0
];

/// `FUN_6f339390` 调用 7 宿主（S10 第 65 行——C 节勘误：较 e0279 事实③旧读
/// 「callers 6」多 `0x6f335140`，在总装体 `FUN_6f335e90` 邻域；旧读作废）。
pub const APPLY_SHELL_HOSTS: [u32; 7] = [
    0x6f33_5140,
    0x6f33_93e0,
    0x6f3b_2ce0,
    0x6f3b_3370,
    0x6f3b_d260, // SetUnit 肖像（逐实例施加宿主例）
    0x6f6a_1200,
    0x6f6b_d850,
];

/// 登记键：克隆与皮肤带（FUN_6f336dd0——纹理语义不在证据内，不实现）。
pub const KEY_CLONE_SKIN: [u32; 2] = [0x15, 0x16];
/// 登记键：装载族（FUN_6f36d230——同上）。
pub const KEY_LOAD_FAMILY: u32 = 0x15;
/// 登记键：FUN_6f5da930（同上）。
pub const KEY_LOAD_1F: u32 = 0x1f;

// ===== 施加形（A 节两形门） =====

/// 施加通道形（`FUN_6f134530` 门 `[inner+0x94]&0x10`）。
///
/// **bit4 的语义与队列冲刷时机未取证——只落门与形名，不解释**（静态钉级）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ApplyShape {
    /// 直写形 `FUN_6f1329b0`（bit4 清零）：匹配→`FUN_6f135bf0` 写。
    #[default]
    Direct,
    /// 队列形 `FUN_6f1328c0`（bit4 置位）：`FUN_6f132ca0` 匹配门（扫 +0x14/+0x18）
    /// →`FUN_6f135bf0` 写→`FUN_6f197840`/`FUN_6f136e20` 入队（入队体语义未取证）。
    Queued,
}

/// 施加形判读（bit4 置位＝队列形）。
///
/// 返回值只有两态；bit4 语义不解释（见枚举注记）。
#[must_use]
pub fn apply_shape(mode_flags: u32) -> ApplyShape {
    if mode_flags & MODE_QUEUE_BIT != 0 {
        ApplyShape::Queued
    } else {
        ApplyShape::Direct
    }
}

// ===== 运行期材质表视图 =====

/// 材质记录（0x2c 步长的读面——静态钉级）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MaterialRecord {
    /// +0x14 首个 ID dword（直写形与写体匹配键）。
    pub id0: u32,
    /// +0x18 第二 ID dword（队列形匹配器扫描；含义未取证——适配缺省 0）。
    pub id1: u32,
    /// +0x1c 纹理槽（旧纹理句柄读数）。
    pub texture: u32,
}

/// 逐 geoset 的材质记录表（`[geoset+0x38]` 表 {count +0xc, base +0x10} 展开形）。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct GeosetMaterials {
    /// 材质记录（步长 0x2c 的逐记录展开；顺序＝表内序）。
    pub records: Vec<MaterialRecord>,
}

/// 运行期材质表视图（`[inner+0x2c]` 计数／`[inner+0x30]` 指针的逐 geoset 展开）。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RuntimeMaterialTable {
    /// 逐 geoset（`[inner+0x30]` 数组序）。
    pub geosets: Vec<GeosetMaterials>,
}

/// 单条写记录（键命中一次的写面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SlotWrite {
    /// geoset 下标（表序）。
    pub geoset: usize,
    /// 记录下标（材质表序）。
    pub record: usize,
    /// 旧纹理（+0x1c 原值）。
    pub old_texture: u32,
    /// 新纹理（写入值）。
    pub new_texture: u32,
    /// 加引用次数（每次命中写＝`FUN_6f04f200` thiscall 加引用恰一次，S10 第 62 行）。
    pub add_refs: u32,
    /// 释放次数（旧纹理非零才计——零柄守卫未取证＝产品口径登记）。
    pub releases: u32,
}

/// 施加结果。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ApplyOutcome {
    /// 施加形（bit4 门判读）。
    pub shape: ApplyShape,
    /// 写记录（两形都只产自 id0==键命中——写体 `FUN_6f135bf0` 单键匹配）。
    pub writes: Vec<SlotWrite>,
    /// 队列形门命中 geoset 下标集（`FUN_6f132ca0` 扫 +0x14/+0x18；入队体语义
    /// 未取证，只记门命中；直写形恒空）。
    pub queued_gates: Vec<usize>,
}

/// 键匹配替换纯核：对材质表视图施加（键, 纹理）。
///
/// - 直写形：逐 geoset 逐记录 `id0 == key` 命中即写（+0x1c），逐命中加引用一次、
///   旧纹理非零再计释放一次。
/// - 队列形：先过 `FUN_6f132ca0` geoset 级匹配门（`id0 == key ∨ id1 == key`），
///   门命中 geoset 记入 [`ApplyOutcome::queued_gates`]；写体仍只认 +0x14——
///   id1 独命中 geoset 入门集、零写记录。
pub fn slot_set(
    table: &mut RuntimeMaterialTable,
    key: u32,
    texture: u32,
    shape: ApplyShape,
) -> ApplyOutcome {
    let mut out = ApplyOutcome {
        shape,
        writes: Vec::new(),
        queued_gates: Vec::new(),
    };
    for (gi, geoset) in table.geosets.iter_mut().enumerate() {
        // 队列形门（FUN_6f132ca0 扫 +0x14/+0x18 两 dword）——A 节「匹配→写→入队」
        // 序的门半边；入队体未取证，只记门命中。
        if shape == ApplyShape::Queued
            && geoset.records.iter().any(|r| r.id0 == key || r.id1 == key)
        {
            out.queued_gates.push(gi);
        }
        // 写体（FUN_6f135bf0：匹配 `材质+0x14 == 键` → 纹理写 材质+0x1c）。
        for (ri, rec) in geoset.records.iter_mut().enumerate() {
            if rec.id0 != key {
                continue;
            }
            let releases = u32::from(rec.texture != 0);
            out.writes.push(SlotWrite {
                geoset: gi,
                record: ri,
                old_texture: rec.texture,
                new_texture: texture,
                // 每次命中写＝FUN_6f04f200 thiscall 加引用恰一次（S10 第 62 行）。
                add_refs: 1,
                releases,
            });
            rec.texture = texture;
        }
    }
    out
}

/// 模型施加门视图（`FUN_6f186f40` 外体 `[model+0x20]` 非零门）。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ModelApplyGate {
    /// 内体（`[model+0x20]` 非零门——None＝门零＝无施加面）。
    pub inner: Option<InnerModelBody>,
}

/// 内体读面（`FUN_6f134530` 的 ecx 对象）。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct InnerModelBody {
    /// `[inner+0x94]` 模式旗（bit4→队列形；语义未取证）。
    pub mode_flags: u32,
    /// `[inner+0x2c]` 计数／`[inner+0x30]` 指针展开的材质表。
    pub table: RuntimeMaterialTable,
}

/// 模型级施加（外体门＋bit4 形分派＋键匹配替换）。
pub fn apply_to_model(gate: &mut ModelApplyGate, key: u32, texture: u32) -> ApplyOutcome {
    let Some(inner) = gate.inner.as_mut() else {
        return ApplyOutcome::default();
    };
    let shape = apply_shape(inner.mode_flags);
    let mut out = slot_set(&mut inner.table, key, texture, shape);
    out.shape = shape;
    out
}

// ===== MDLX 适配 =====

/// MDLX 层键（逐层适配面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MdlxLayerKey {
    /// 层引用 TEXS 记录的 replaceable＝匹配键（id0 承载；B 节字节背书键 1/2）。
    pub replaceable: u32,
    /// 层 texture_id（TEXS 下标——句柄映射由调用方闭包承载）。
    pub texture_id: u32,
    /// 第二 ID dword（+0x18）——与 MDLX 字段对应未取证＝显式输入；缺省 0。
    pub id1: u32,
}

/// MDLX→运行期表适配（读面）：逐 geoset（`model.geosets` 序）逐材质层给出
/// {replaceable, texture_id}。层 texture_id 越 TEXS 界＝该层不入视图（越界读
/// 不建模，登记）。
pub fn mdlx_layer_keys(model: &MdlxModel) -> Vec<Vec<MdlxLayerKey>> {
    model
        .geosets
        .iter()
        .map(|gs| {
            model
                .materials
                .get(gs.material_index() as usize)
                .map(|m| {
                    m.layers
                        .iter()
                        .filter_map(|l| {
                            let tex = model.textures.get(l.texture_id as usize)?;
                            Some(MdlxLayerKey {
                                replaceable: tex.replaceable,
                                texture_id: l.texture_id,
                                id1: 0,
                            })
                        })
                        .collect()
                })
                .unwrap_or_default()
        })
        .collect()
}

/// 适配到引擎形运行期表：`texture_of` 把 TEXS 下标映射成纹理句柄值（显式输入）。
/// id1 缺省 0（对应未取证）；层 texture_id 越 TEXS 界＝不入视图。
pub fn runtime_table_from_mdlx(
    model: &MdlxModel,
    mut texture_of: impl FnMut(u32) -> u32,
) -> RuntimeMaterialTable {
    RuntimeMaterialTable {
        geosets: model
            .geosets
            .iter()
            .map(|gs| GeosetMaterials {
                records: model
                    .materials
                    .get(gs.material_index() as usize)
                    .map(|m| {
                        m.layers
                            .iter()
                            .filter_map(|l| {
                                let tex = model.textures.get(l.texture_id as usize)?;
                                Some(MaterialRecord {
                                    id0: tex.replaceable,
                                    id1: 0,
                                    texture: texture_of(l.texture_id),
                                })
                            })
                            .collect()
                    })
                    .unwrap_or_default(),
            })
            .collect(),
    }
}

// ===== 队色输入（(c) 灰阶回退改按队色输入） =====

/// 队色输入（队色下标＋两张已装纹理在模型纹理表里的槽；`None`＝无输入＝维持
/// 灰阶回退）。层引用纹理 replaceable==1／2 且有输入 ⇒ 给对应队色槽；无输入 ⇒
/// 维持 None；其余 replaceable 值维持 None。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TeamColorInput {
    /// 队色下标（消费链落定的索引）。
    pub index: u32,
    /// 键 1（TeamColor）已装纹理的模型纹理表槽。
    pub color_slot: usize,
    /// 键 2（TeamGlow）已装纹理的模型纹理表槽。
    pub glow_slot: usize,
}
