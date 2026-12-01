//! 0xa0 槽回退对象注册与回退绘制设备站（CliffFallback；E-0300 增补十 B／E 节消费·W11 写码窗；
//! 增补十一 C／F.3 节消费·W13 写码窗：首建 `FUN_6f713250` 与六类归属勘正 W12-4；零新 REA job）。
//! 回退对象集与逐对象 GL 调用流在此落码；类号 state／fmt 表消费见
//! [`crate::render::terrain_cliff_glstate::fallback_class`]。
//!
//! # 证据契约（摘要 `evidence/summaries/e0300-w10-statetable-probe.txt` 一节 B 表／三节 ＋
//! `evidence/summaries/e0300-w12-zbounds-predicates.txt` 三节 Q3b）
//!
//! | 体 | 式 | 本层转录 |
//! |---|---|---|
//! | `FUN_6f737310(对象)` | 格式 `(0,3)` 交错色；色分支 `obj+0x84==obj+0x54`⇒常量色 `obj+0x88`／stride 4，否则逐顶点／stride 0；顶点流 `(pos=obj+0x54,count=obj+0x58,0xc, normal=obj+0x68,0xc, color,stride, 0,0, uv=obj+0x78,8, 0,0)`；`FUN_6f704950(texobj=obj+0x4c,state,fmt)`；`FUN_6f0e3520(mode=4,count=obj+0x94,idx=obj+0x98)` | [`fallback_calls`] |
//! | `FUN_6f737400(类号,子模式)` | 逐槽：`f&1` active、类号匹配、子模式 1⇒`!(f&0x200)`／2⇒`(f&0x200)`／其它不过滤、`((f&0x40)∨load∨(f&0x20))`、`f&4` 可见 | [`FallbackRegistry::iter_gate`] |
//! | `FUN_6f70c2c0` ctor | 清零 `ctx+0x2c4/+0x2c8/+0x2cc` | [`FallbackRegistry::new`] |
//! | `FUN_6f713250(tex,sz,org,pos,classId)` 首建 | `FUN_6f70d8e0` 恰 2 调用方之一（8 callers）；建槽写 `classId`、`flags=0x3`（active\|bit1）与纹理 | [`FallbackRegistry::create_slot`] |
//! | `FUN_6f721e40(ctx,srcIdx)` 克隆追加 | 找空槽否则追加（`ctx+0x2c8++`，元素 ctor `FUN_6f70d8e0`）；复制源槽、克隆 `+0x4c`（`FUN_6f04f200`）、`or [slot+4],9`（bit0 active｜bit3 标记；首建 `0x3` 克隆后为 `0xb`） | [`FallbackRegistry::clone_append`]·[`FallbackRegistry::clone_slot`] |
//! | `FUN_6f721fd0(manager,casterIdx)` spawn | 由 `CGhostImage::vt[24]` `FUN_6f6bd110@0x6f6bd394` 读 `CUnit+0x2d0`（UberSplat 句柄，非 shadowIndex；W12-4）→分配 0x50 记录、复制字段、push `src_rec[+0x2c]`→`FUN_6f721e40` | [`FallbackRegistry::spawn`] |
//! | `FUN_6f736750(idx)` remove | `esi=idx*0xa0`；销毁 `+0x4c`（`FUN_6f04f1a0`）、清 bit0 | [`FallbackRegistry::remove`] |
//! | `FUN_6f73ed40` mark-all | 全槽置 bit3（0x8） | [`FallbackRegistry::mark_all`] |
//! | `FUN_6f721540` dtor | 逐槽销毁 `+0x58/+0x68/+0x78/+0x88/+0x98`＋逐 active `FUN_6f736750`、释放数组 | 文档（`Drop` 即释放） |
//!
//! # 0xa0 六类归属总表（增补十一 C / W12-4 勘正）
//!
//! - `class 0`（[`CLASS_SHADOW`]）：单位／装饰影（`6f76d6d0/74db30` 建，`FUN_6f737620` 绘，`state=0x9`）；
//! - `class 1`（[`CLASS_SELECTION_CIRCLE`]）：选择圈（`6f76d5f0/74da00` 建，`6f76f060` case 9 绘，`state=0x9`）；
//! - `class 2/3/5`（[`CLASS_MARKER_2`]/[`CLASS_MARKER_3`]/[`CLASS_MARKER_5`]）：地面指示／标记（`state=0xd`）；
//! - `class 4`（[`CLASS_UBERSPLAT`]）：UberSplat（`6f7290b0/74de40` 建，`FUN_6f736980@0x6f7369a7` 与 `FUN_6f7378d0` 绘，`state=0x8`；原 W11 注「地形裙」已按 W12-4 勘正）。
//!
//! # 边界（如实）
//!
//! - 槽内 0xa0 字节的原始布局只按消费域建模（类号／旗标／纹理／顶点数／索引数／色分支），
//!   其余字段不落。
//! - 实际对局中各单位／施法者创建与克隆的运行期时序实值与逐对象像素实值仍归运行期 J6（他机配方）。

use crate::render::terrain_cliff_device::{DeviceCall, VertexFormat, VertexStream};
use crate::render::terrain_cliff_glstate::{fallback_class, FALLBACK_BLEND_MODE, FALLBACK_DRAW_MODE};
use crate::render::terrain_cliff_model::TextureKey;
use crate::render::terrain_cliff_shadow::fallback_gate;

pub use crate::render::terrain_cliff_shadow::{FN_FALLBACK, FN_FALLBACK_DRAW};

// ── 地址锚 ──

/// `FUN_6f713250`（首建 0xa0 槽：`FUN_6f70d8e0` 恰 2 调用方之一，写 `flags=0x3`）。
pub const FN_CREATE_SLOT: u32 = 0x6f71_3250;
/// `FUN_6f65a0f0`（`CUnit+0x2d0` 赋 UberSplat 句柄；全库 3 调用方）。
pub const FN_UNIT_ASSIGN_UBERSPLAT: u32 = 0x6f65_a0f0;
/// `FUN_6f7290b0`（`push classId=4` 调 `FUN_6f713250` 并写 `ubersplat_rec[+0x2c]`）。
pub const FN_UBERSPLAT_CREATE: u32 = 0x6f72_90b0;
/// `FUN_6f6bd110`（`CGhostImage::vt[24]`，0x6f6bd394 克隆消费链宿主）。
pub const FN_GHOST_CLONE_VT24: u32 = 0x6f6b_d110;
/// `FUN_6f70c2c0`（槽表 ctor：清零 2c4／2c8／2cc）。
pub const FN_REGISTRY_CTOR: u32 = 0x6f70_c2c0;
/// `FUN_6f721540`（槽表 dtor）。
pub const FN_REGISTRY_DTOR: u32 = 0x6f72_1540;
/// `FUN_6f721e40`（克隆追加）。
pub const FN_CLONE_APPEND: u32 = 0x6f72_1e40;
/// `FUN_6f721fd0`（spawn：施法者槽→克隆追加）。
pub const FN_SPAWN: u32 = 0x6f72_1fd0;
/// `FUN_6f734a80`（追加槽）。
pub const FN_APPEND_SLOT: u32 = 0x6f73_4a80;
/// `FUN_6f70d8e0`（槽元素 ctor）。
pub const FN_SLOT_ELEM_CTOR: u32 = 0x6f70_d8e0;
/// `FUN_6f736750`（remove 槽）。
pub const FN_REMOVE_SLOT: u32 = 0x6f73_6750;
/// `FUN_6f73ed40`（mark-all）。
pub const FN_MARK_ALL: u32 = 0x6f73_ed40;
/// `FUN_6f04f200`（纹理对象克隆）。
pub const FN_TEXTURE_CLONE: u32 = 0x6f04_f200;
/// `FUN_6f04f1a0`（纹理对象销毁）。
pub const FN_TEXTURE_DESTROY: u32 = 0x6f04_f1a0;

/// 槽步长（字节）。
pub const SLOT_STRIDE: usize = 0xa0;
/// 槽旗 `f&1`：active。
pub const SLOT_ACTIVE: u32 = 1;
/// 槽旗 `f&2`：首建置位（`FUN_6f713250` 写 `flags=0x3`）。
pub const SLOT_CREATE_BIT1: u32 = 2;
/// 槽旗 `f&4`：可见。
pub const SLOT_VISIBLE: u32 = 4;
/// 槽旗 `f&0x20`：回退门第三析取项之一。
pub const SLOT_GATE_20: u32 = 0x20;
/// 槽旗 `f&0x40`：回退门第三析取项之一。
pub const SLOT_GATE_40: u32 = 0x40;
/// 槽旗 `f&0x200`：子模式分流位。
pub const SLOT_SUB200: u32 = 0x200;
/// 槽旗 bit3：mark-all／克隆追加标记。
pub const SLOT_MARKED: u32 = 8;
/// 首建 `FUN_6f713250` 的初始旗标（`0x3`＝`SLOT_ACTIVE | SLOT_CREATE_BIT1`）。
pub const CREATE_FLAGS: u32 = SLOT_ACTIVE | SLOT_CREATE_BIT1;
/// 克隆追加 `FUN_6f721e40` 的旗标或值（`or [slot+4],9`）。
pub const CLONE_FLAGS: u32 = SLOT_ACTIVE | SLOT_MARKED;

/// 0xa0 类 0：单位／装饰影（`6f76d6d0/74db30` 建，`FUN_6f737620` 绘，`state=0x9`；W12-4）。
pub const CLASS_SHADOW: u32 = 0;
/// 0xa0 类 1：选择圈（`6f76d5f0/74da00` 建，`6f76f060` case 9 绘，`state=0x9`）。
pub const CLASS_SELECTION_CIRCLE: u32 = 1;
/// 0xa0 类 2：地面指示／标记（`state=0xd`）。
pub const CLASS_MARKER_2: u32 = 2;
/// 0xa0 类 3：地面指示／标记（`state=0xd`）。
pub const CLASS_MARKER_3: u32 = 3;
/// 0xa0 类 4：UberSplat（`6f7290b0/74de40` 建，`6f736980`/`6f7378d0` 绘，`state=0x8`；W12-4）。
pub const CLASS_UBERSPLAT: u32 = 4;
/// 0xa0 类 5：地面指示／标记（`state=0xd`）。
pub const CLASS_MARKER_5: u32 = 5;

/// 回退对象（0xa0 槽的消费域）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FallbackObject {
    /// `+0` 类号（`CLASS_STATE`／`CLASS_FMT` 下标）。
    pub class: u32,
    /// `+4` 旗标。
    pub flags: u32,
    /// `+0x4c` 纹理对象键。
    pub texture: TextureKey,
    /// `+0x58` 顶点数（顶点流 count）。
    pub vertex_count: u32,
    /// `+0x94` 索引数（绘制 count）。
    pub index_count: u32,
    /// `obj+0x84==obj+0x54`：常量色分支。
    pub constant_color: bool,
}

impl FallbackObject {
    /// bit9 子模（`(flags>>9)&1`）。
    pub const fn bit9(&self) -> u32 {
        (self.flags >> 9) & 1
    }
}

/// 回退对象槽表（`ctx+0x2c8` count／`ctx+0x2cc` 数组；跨步 0xa0）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FallbackRegistry {
    slots: Vec<Option<FallbackObject>>,
}

impl FallbackRegistry {
    /// `FUN_6f70c2c0`：空表。
    pub fn new() -> Self {
        Self::default()
    }

    /// `ctx+0x2c8`：槽数（含空槽）。
    pub fn count(&self) -> usize {
        self.slots.len()
    }

    /// 活动槽数（`f&1`）。
    pub fn active(&self) -> usize {
        self.slots
            .iter()
            .filter(|s| s.as_ref().is_some_and(|o| o.flags & SLOT_ACTIVE != 0))
            .count()
    }

    /// 取槽。
    pub fn slot(&self, idx: usize) -> Option<&FallbackObject> {
        self.slots.get(idx).and_then(|s| s.as_ref())
    }

    /// `FUN_6f713250(tex, sz, org, pos, classId)` 首建槽：找空槽否则追加，写入 `class`、
    /// `flags = CREATE_FLAGS (0x3)` 与纹理／流元数据。
    pub fn create_slot(
        &mut self,
        class: u32,
        texture: TextureKey,
        vertex_count: u32,
        index_count: u32,
        constant_color: bool,
    ) -> usize {
        let obj = FallbackObject {
            class,
            flags: CREATE_FLAGS,
            texture,
            vertex_count,
            index_count,
            constant_color,
        };
        match self.slots.iter().position(|s| s.is_none()) {
            Some(i) => {
                self.slots[i] = Some(obj);
                i
            }
            None => {
                self.slots.push(Some(obj));
                self.slots.len() - 1
            }
        }
    }

    /// `FUN_6f721e40(ctx, srcIdx)` 按槽号克隆：复制 `src_idx` 槽、以 `cloned_texture`（`FUN_6f04f200`）
    /// 替换纹理，并 `or flags, 9`（首建 `0x3` 克隆后为 `0xb`）。源槽空或越界返 `None`。
    pub fn clone_slot(&mut self, src_idx: usize, cloned_texture: TextureKey) -> Option<usize> {
        let mut copy = self.slot(src_idx)?.clone();
        copy.texture = cloned_texture;
        Some(self.clone_append(&copy))
    }

    /// `FUN_6f721e40(ctx,srcIdx)`：找空槽否则追加；复制源槽并 `or flags,9`。
    pub fn clone_append(&mut self, src: &FallbackObject) -> usize {
        let mut copy = src.clone();
        copy.flags |= CLONE_FLAGS;
        match self.slots.iter().position(|s| s.is_none()) {
            Some(i) => {
                self.slots[i] = Some(copy);
                i
            }
            None => {
                self.slots.push(Some(copy));
                self.slots.len() - 1
            }
        }
    }

    /// `FUN_6f721fd0(manager,casterIdx)`：模板槽（`caster[+0x2c]`）→克隆追加。
    pub fn spawn(&mut self, template: &FallbackObject) -> usize {
        self.clone_append(template)
    }

    /// `FUN_6f736750(idx)`：销毁槽（纹理销毁 `FUN_6f04f1a0`）并清 bit0。
    pub fn remove(&mut self, idx: usize) -> Option<FallbackObject> {
        let slot = self.slots.get_mut(idx)?;
        let mut obj = slot.take()?;
        obj.flags &= !SLOT_ACTIVE;
        Some(obj)
    }

    /// `FUN_6f73ed40`：全槽置 bit3。
    pub fn mark_all(&mut self) {
        for slot in self.slots.iter_mut().flatten() {
            slot.flags |= SLOT_MARKED;
        }
    }

    /// `FUN_6f737400(类号,子模式)` 的槽过滤序（槽下标）。
    pub fn iter_gate(&self, class: u32, sub_mode: u32, load_flag: bool) -> Vec<usize> {
        self.slots
            .iter()
            .enumerate()
            .filter_map(|(i, s)| {
                let o = s.as_ref()?;
                fallback_gate(o.flags, sub_mode, o.class == class, load_flag).then_some(i)
            })
            .collect()
    }
}

/// `FUN_6f737310(对象)` 的调用流：格式 (0,3)→`bind(texobj,state,fmt)`→顶点流→
/// `draw(4,count,idx)`→结束批。类号越表＝`None`。
pub fn fallback_calls(obj: &FallbackObject) -> Option<Vec<DeviceCall>> {
    let class = fallback_class(obj.class, obj.bit9())?;
    Some(vec![
        DeviceCall::SetVertexFormat(VertexFormat::FALLBACK),
        DeviceCall::BindTexture {
            key: obj.texture.clone(),
            state: class.state,
            blend: FALLBACK_BLEND_MODE,
        },
        DeviceCall::EmitVertexStream(VertexStream::fallback(
            obj.vertex_count,
            obj.constant_color,
        )),
        DeviceCall::DrawIndexed {
            mode: FALLBACK_DRAW_MODE,
            count: obj.index_count,
        },
        DeviceCall::EndBatch,
    ])
}

/// `FUN_6f737400(类号,子模式)` 的执行序：过门槽逐对象 [`fallback_calls`]。
pub fn fallback_pass_calls(
    reg: &FallbackRegistry,
    class: u32,
    sub_mode: u32,
    load_flag: bool,
) -> Vec<(usize, Vec<DeviceCall>)> {
    reg.iter_gate(class, sub_mode, load_flag)
        .into_iter()
        .filter_map(|i| {
            let obj = reg.slot(i)?;
            Some((i, fallback_calls(obj)?))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn obj(class: u32, flags: u32) -> FallbackObject {
        FallbackObject {
            class,
            flags,
            texture: TextureKey::DefaultBucket,
            vertex_count: 8,
            index_count: 12,
            constant_color: true,
        }
    }

    /// 地址锚与旗标。
    #[test]
    fn anchors() {
        assert_eq!(FN_REGISTRY_CTOR, 0x6f70c2c0);
        assert_eq!(FN_CLONE_APPEND, 0x6f721e40);
        assert_eq!(FN_SPAWN, 0x6f721fd0);
        assert_eq!(FN_REMOVE_SLOT, 0x6f736750);
        assert_eq!(FN_MARK_ALL, 0x6f73ed40);
        assert_eq!(FN_FALLBACK, 0x6f737400);
        assert_eq!(FN_FALLBACK_DRAW, 0x6f737310);
        assert_eq!(SLOT_STRIDE, 0xa0);
        assert_eq!(CLONE_FLAGS, 9);
    }

    /// 槽生命周期：克隆追加（or 9）／移除（清 bit0）／mark-all（bit3）／spawn 模板。
    #[test]
    fn registry_lifecycle() {
        let mut reg = FallbackRegistry::new();
        let i0 = reg.clone_append(&obj(4, SLOT_VISIBLE | SLOT_ACTIVE));
        assert_eq!(i0, 0);
        assert_eq!(reg.slot(0).unwrap().flags, SLOT_VISIBLE | SLOT_ACTIVE | SLOT_MARKED);
        assert_eq!(reg.count(), 1);
        let i1 = reg.spawn(&obj(2, SLOT_VISIBLE));
        assert_eq!(i1, 1);
        reg.mark_all();
        assert!(reg.slot(1).unwrap().flags & SLOT_MARKED != 0);
        let gone = reg.remove(0).unwrap();
        assert_eq!(gone.flags & SLOT_ACTIVE, 0);
        assert!(reg.slot(0).is_none());
        assert_eq!(reg.count(), 2, "remove 不压表");
        let i2 = reg.clone_append(&obj(4, SLOT_VISIBLE));
        assert_eq!(i2, 0, "空槽复用");
    }

    /// 回退门过滤（类号＋子模式）与逐对象调用流。
    #[test]
    fn gate_and_calls() {
        let mut reg = FallbackRegistry::new();
        reg.clone_append(&obj(4, SLOT_VISIBLE | SLOT_GATE_40 | SLOT_SUB200));
        reg.clone_append(&obj(4, SLOT_VISIBLE | SLOT_GATE_20));
        reg.clone_append(&obj(2, SLOT_VISIBLE | SLOT_GATE_40));
        assert_eq!(reg.iter_gate(4, 0, false), [0, 1]);
        assert_eq!(reg.iter_gate(4, 1, false), [1]);
        assert_eq!(reg.iter_gate(4, 2, false), [0]);
        assert_eq!(reg.iter_gate(2, 0, false), [2]);
        let pass = fallback_pass_calls(&reg, 4, 0, false);
        assert_eq!(pass.len(), 2);
        let calls = &pass[0].1;
        assert_eq!(calls.len(), 5);
        assert_eq!(calls[0], DeviceCall::SetVertexFormat(VertexFormat::FALLBACK));
        match &calls[1] {
            DeviceCall::BindTexture { state, blend, .. } => {
                assert_eq!((*state, *blend), (0x8, 2), "class 4 两行同值 0x8；bit9=1 选第二行仍 0x8");
            }
            other => panic!("{other:?}"),
        }
        assert_eq!(calls[4], DeviceCall::EndBatch);
    }
}
