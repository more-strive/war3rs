//! 肖像内容域运行期接线（SELINFO-PORTRAIT-FACE-W，2026-12-22；纯消费零新
//! REA job、零 War3.exe 启动/attach、零视觉判读；承接 R649/R650 沿留）。
//!
//! # ① 定位
//!
//! 对局肖像与选中信息区内容的两件运行期面（R650 [`super::selection_info`]
//! 数据面/文本发射之上）：
//! 1. **SetUnit 门序运行期**（[`SetUnitRuntime`]）——E-0333 Q3①（契约 H18）
//!    ＋增补 Q-B（C6）的 `FUN_6f3bd260` 门序模型接入选集目标同步沿：忙位
//!    （`[肖像+0x260]`，装载编排写站 0x6f3afd4d／清零站 0x6f3924a9）、标签
//!    `'lga+'`、`[对象+0x20]`、隐位清肖像（`[wrapper+0x5c]&0x100`）、变体
//!    类型键（缺省 `[wrapper+0x30]`；`'PnUA'+0xa8` 覆盖域不在本面）、去抖
//!    （同 wrapper 同类型键 ⇒ 跳重装）、装载链（`FUN_6f3b2ce0` 路径 0 ⇒
//!    全静）、双条刷新站、条帧显隐尾门、出口引用 −1 归零析构。
//! 2. **双条条带发射**（[`strip_specs`]＋[`HudRuntime::
//!    append_portrait_bar_strips`]）——E-0333 增补（HUD-EV4）D1 懒建底色×
//!    `LAZY_*` 几何单源：条＝固定长底色块（刷新路无条宽写站＝D1 static §3
//!    站级普查，机器事实），文本与文本色归既有 R650 发射（本面只补底色条
//!    块载体）。
//!
//! # ② 证据锚
//!
//! - SetUnit 门序/显隐极性/去抖：e0333 Q3①（12 例）＋Q-B（'lga+' 域/三字段
//!   域归属/装载链/变体标签）；产品模型 `portrait::{set_unit,load_chain}`。
//! - 条块几何/底色：`portrait::bars::LAZY_*` 位型＋`HP_BASE_COLOR`
//!   0xff23cd00／`MP_BASE_COLOR` 0xffc3dbff（D1 懒建站序）；条显隐门＝
//!   SetUnit 尾段（HP：存活 ∧ `[wrapper+0x20]&8`；MP：`FUN_6f03ae60(
//!   wrapper+0xb8)`>0＝法力上限门——ncop manaN=−1000000 真档 ⇒ 隐）。
//! - 肖像模型路径源：`FUN_6f324cd0(类型键)`＝`[节点+0x38]`
//!   （'portraitModelPath'）——**1.27 语料值源零在档**（e0333 消费注记
//!   二十七①；本窗复读 `.local/selinfo` 提取带 grep 零命中）⇒ 装载链全静。
//!
//! # ③ 显式未决/UNPROVEN 边界（不伪造）
//!
//! - **肖像模型 3D 外观缺席**：单位族 `portraitModelPath` 值源零在档（机械
//!   事实）⇒ `SetUnit` 装载链路径 0 全静＝模型帧空；单位肖像初始装载源
//!   （非 SetUnit 通道）未取证；相机通道 5/6 回调体（`6f3a77b0`/`6f3a7760`）
//!   ＝线索级不进契约——肖像专用相机参数/视口域未证，本面零模型内容发射、
//!   零静态头像替代（任务令），3D 肖像渲染沿留取证窗。
//! - 条显隐门 `flags_20` 位 8（HP 隐支第二因子）＝数据面缺席（0 ⇒ 不触发
//!   ＝显），不猜位语义；存活门＝读数存在代理（vitals 缺席 ⇒ 条缺席）。
//! - 图标行/类别词/描述文案/等级条绑定/无敌屏上表达/buff＝R649①/R650③⑤
//!   沿留维持（无证据面不发射）。

use super::portrait;
use super::selection::{SelectionClass, SelectionView};
use crate::game_hud::data::SelectedEntityFace;
use crate::render::frameui::DrawList;
use crate::world_entities::EntityId;

// ─────────────────────────
// SetUnit 门序运行期
// ─────────────────────────

/// SetUnit 运行期态（引擎 `[肖像+…]`／wrapper 域的消费面投影；持续持有＝
/// 选集目标逐次同步间保持去抖对与忙位）。
#[derive(Debug, Clone)]
pub struct SetUnitRuntime {
    /// 引擎肖像域（`portrait::Portrait`——忙位/对象/类型键/缓存对/挂起槽）。
    pub portrait: portrait::Portrait,
    /// 最近一次 SetUnit 的 wrapper 代理（引用计数出口面）。
    pub wrapper: Option<portrait::Wrapper>,
    /// 最近一次门序调用记录（序＝指令序；测试/审计面）。
    pub last_ops: Vec<portrait::SetUnitOp>,
    /// 条帧显隐尾门投影（`[hp, mp]`；SetUnit 尾段 Hide/Show 消费后态）。
    pub bars_shown: [bool; 2],
    /// 肖像持有标志（`[+0x238]`＝wrapper——AssignObject 置位、清肖像复位；
    /// 同 wrapper 重入时的入口引用 +1 依据——引擎=调用方引用与肖像持有
    /// 分立，产品代理合并承载见 [`Self::sync`] 注记）。
    pub holding: bool,
    /// 最近一次装载链路径记录（外观查表回值原样；0＝全静——1.27 语料单位
    /// 恒此态）。
    pub last_load_path: u32,
}

impl Default for SetUnitRuntime {
    fn default() -> Self {
        SetUnitRuntime {
            portrait: blank_portrait(),
            wrapper: None,
            last_ops: Vec::new(),
            bars_shown: [false; 2],
            holding: false,
            last_load_path: 0,
        }
    }
}

/// 肖像域初值（`selection::blank_portrait` 同形——哨兵缓存对强制首刷；
/// 独立副本＝运行期态与投影面分立）。
fn blank_portrait() -> portrait::Portrait {
    portrait::Portrait {
        busy: 0,
        object: 1,
        type_key: 0,
        hp_frame: 1,
        mp_frame: 2,
        hp_cache: (u32::MAX, u32::MAX),
        mp_cache: (u32::MAX, u32::MAX),
        mgr: 0,
        pending_1e4: 0,
        pending_200: 0,
        pending_21c: 0,
    }
}

/// SetUnit 同步输入（选集面投影；显式输入域逐条注明缺席语义）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SetUnitFace {
    /// wrapper 标识（引擎 `[肖像+0x238]` 比对值＝wrapper 指针；产品＝实体
    /// 句柄位型，域内自洽即可——去抖比对是唯一消费）。
    pub wrapper_id: u32,
    /// 类型键 `[wrapper+0x30]`（fourCC LE u32；变体覆盖域缺席＝缺省值源）。
    pub type_key: u32,
    /// 外观查表路径（`FUN_6f324cd0(类型键)`＝`[节点+0x38]`；0＝未命中 ⇒
    /// 装载链全静——1.27 语料单位恒此态，值源沿留）。
    pub appearance_path: u32,
    /// 存活（引擎 `FUN_6f66ea60`；vitals 缺席=不可判 ⇒ false 尾门如实）。
    pub alive: bool,
    /// 法力上限（`FUN_6f03ae60(wrapper+0xb8)` 读数代理：vitals 优先、对象
    /// 面回退；两者缺席=0 ⇒ MP 条隐——尾段显隐门同式）。
    pub max_mana: f32,
    /// wrapper 旗标 `[wrapper+0x5c]`（隐位 0x100＝呈现抑制；产品数据面无
    /// 该域 ⇒ 0＝不触发清肖像支，不猜位）。
    pub flags_5c: u32,
    /// wrapper 位域 `[wrapper+0x20]`（位 8＝HP 段跳对象；产品数据面无该域
    /// ⇒ 0，不猜位）。
    pub flags_20: u32,
}

/// 选集面 → SetUnit 输入投影（纯函数；`appearance_path` 恒 0＝外观查表
/// 值源零在档，沿留面）。
pub fn set_unit_face(entity: EntityId, face: Option<&SelectedEntityFace>) -> SetUnitFace {
    let vitals = face.and_then(|f| f.vitals.as_ref());
    let obj = face.and_then(|f| f.obj.as_ref());
    let life = vitals.and_then(|v| v.life);
    let max_mana = vitals
        .and_then(|v| v.max_mana)
        .or(obj.and_then(|o| o.max_mana))
        .unwrap_or(0.0);
    SetUnitFace {
        wrapper_id: entity.get(),
        type_key: face.map(|f| u32::from_le_bytes(f.obj_id)).unwrap_or(0),
        appearance_path: 0,
        alive: life.is_some_and(|l| l > 0.0),
        max_mana,
        flags_5c: 0,
        flags_20: 0,
    }
}

impl SetUnitRuntime {
    /// SetUnit 门序同步（选集目标逐次同步调用；引擎 SetUnit 由选择刷新链
    /// 逐次驱动——去抖对在身时重入零装载，与门序第 4 支同语义）。
    ///
    /// 引用计数代理承载（引擎＝调用方引用与肖像持有分立：SetUnit 出口 −1
    /// 恒发、重装支 +1；忙位例探针 2→1、析构例 1→0 调析构）：产品代理把
    /// 「肖像持有」折算为同 wrapper 重入时的入口 +1（[`Self::holding`]），
    /// 出口 −1 后代理余 1＝肖像持有面；换对象时旧代理 −1 归零析构＝尾段
    /// 换对象释放旧持有的代理承载。操作序与门序分支＝模型原样。
    pub fn sync(&mut self, input: &SetUnitFace, unit_view: Option<portrait::UnitView>) {
        let mut ops = Vec::new();
        let mut bars = Vec::new();
        let mut wrapper = match self.wrapper.take() {
            Some(mut w) if w.id == input.wrapper_id => {
                // 同 wrapper 重入：肖像持有人在身（holding）＝入口 +1（出口
                // −1 配平后代理余 1）；holding 缺席（首帧前态）＝调用方引用
                // 单持。显式输入域随本次调用刷新（引擎=wrapper 活对象现行
                // 字段被 SetUnit 现读——类型键/旗标域外部可变）。
                if self.holding {
                    w.refs = w.refs.wrapping_add(1);
                }
                w.type_key = input.type_key;
                w.flags_5c = input.flags_5c;
                w.flags_20 = input.flags_20;
                w.mana_pair = (input.wrapper_id, 0);
                w
            }
            Some(mut old) => {
                // 换对象：旧代理 −1（尾段换对象释放旧持有的代理承载）。
                old.refs = old.refs.wrapping_sub(1);
                if old.refs == 0 {
                    ops.push(portrait::SetUnitOp::Destroy(old.id));
                }
                new_wrapper(input)
            }
            None => new_wrapper(input),
        };
        let env = portrait::SetUnitEnv {
            variant_key: None, // 变体覆盖域＝'PnUA'+0xa8（本面缺席＝缺省键源）
            path: input.appearance_path,
            model_frame: 0,
            stored_model_frame: 0,
            color_object: 0,
            alive: input.alive,
            max_mana: input.max_mana,
            bars: portrait::bars::BarInputs {
                env: portrait::bars::BarEnv::default(),
                life: 0.0,
                max_life: 0.0,
                mana_cur: 0.0,
            },
        };
        portrait::set_unit(
            &mut self.portrait,
            Some(&mut wrapper),
            unit_view,
            &env,
            0,
            &mut ops,
            &mut bars,
        );
        self.wrapper = Some(wrapper);
        self.last_ops = ops;
        // 尾段消费：条帧显隐门投影、装载路径、持有标志、清肖像复位。
        for op in &self.last_ops {
            match *op {
                portrait::SetUnitOp::Show(id) if id == self.portrait.hp_frame => {
                    self.bars_shown[0] = true;
                }
                portrait::SetUnitOp::Hide(id) if id == self.portrait.hp_frame => {
                    self.bars_shown[0] = false;
                }
                portrait::SetUnitOp::Show(id) if id == self.portrait.mp_frame => {
                    self.bars_shown[1] = true;
                }
                portrait::SetUnitOp::Hide(id) if id == self.portrait.mp_frame => {
                    self.bars_shown[1] = false;
                }
                portrait::SetUnitOp::AssignObject => self.holding = true,
                portrait::SetUnitOp::Load(path, _) => self.last_load_path = path,
                portrait::SetUnitOp::Clear => {
                    self.portrait = blank_portrait();
                    self.holding = false;
                    self.last_load_path = 0;
                }
                _ => {}
            }
        }
    }
}

/// wrapper 代理构造（引擎字段域位型：句柄对＝实体句柄位型域内自洽；引用
/// 初值 1＝SetUnit 调用方引用；肖像持有折算见 [`SetUnitRuntime::sync`]）。
fn new_wrapper(input: &SetUnitFace) -> portrait::Wrapper {
    portrait::Wrapper {
        id: input.wrapper_id,
        handle_pair: (input.wrapper_id, 0),
        color_arg: 0,
        type_key: input.type_key,
        flags_5c: input.flags_5c,
        flags_20: input.flags_20,
        mana_pair: (input.wrapper_id, 0),
        refs: 1,
    }
}

// ─────────────────────────
// 双条条带发射规格（D1 懒建底色×几何单源）
// ─────────────────────────

/// 一枚条带发射规格（屏像素矩形＋ARGB 底色）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StripSpec {
    /// 屏像素 `[x0,y0,x1,y1]`（y-down；`portrait_bar_rects_for` 单源）。
    pub rect: [f32; 4],
    /// ARGB 底色（D1 懒建底色位型）。
    pub argb: u32,
}

/// 条带发射规格（纯函数）：`view`＝既有投影（读数存在＝条块存在——文本与
/// 条同源缺席）；条显隐尾门＝读数存在门承载（HP：`[+0x240]` 尾段显式门含
/// `[wrapper+0x20]&8` 因子——数据面缺席不触发＝显；MP：上限门 >0＝
/// `derive_mp` 同式——ncop 负上限真档 ⇒ None ⇒ 条隐）。序＝[HP, MP]。
pub fn strip_specs(
    class: SelectionClass,
    view: &super::selection_info::UnitInfoView,
    ctx_w: f32,
    ctx_h: f32,
) -> [Option<StripSpec>; 2] {
    use super::portrait::bars::{HP_BASE_COLOR, MP_BASE_COLOR};
    if !matches!(class, SelectionClass::Unit | SelectionClass::Building) {
        return [None, None];
    }
    let rects = super::selection_info::portrait_bar_rects_for(ctx_w, ctx_h);
    [
        view.hp.as_ref().map(|_| StripSpec {
            rect: rects[0],
            argb: HP_BASE_COLOR,
        }),
        view.mp.as_ref().map(|_| StripSpec {
            rect: rects[1],
            argb: MP_BASE_COLOR,
        }),
    ]
}

impl super::HudRuntime {
    /// 肖像 SetUnit 运行期读面（测试/审计）。
    pub fn selection_runtime_portrait(&self) -> &SetUnitRuntime {
        &self.selection.portrait_runtime
    }

    /// 肖像双条条带追加（DrawList 纹理表＋quad；**须在 bin 侧
    /// `HudTextureCache::refresh` 之前调用**＝纹理下标与载荷表同序对齐——
    /// 与命令卡图标同位发射级）。载体＝产品内建纯色档（`SOLID_WHITE_TEX_KEY`
    /// ＋`SOLID_FILL_BLEND_MODE`——LMCREATE-W 先例），色=D1 懒建底色。非在局
    /// ＝零追加。发射序＝文本之前（文本层叠条块上——bin 侧先条带后
    /// `selection_info_quads`）。
    pub fn append_portrait_bar_strips(&self, list: &mut DrawList) {
        if !self.snapshot.phase.is_in_game() {
            return;
        }
        let Some(view) = self.selection_view() else {
            return;
        };
        let local_slot = self.world.as_ref().map(|w| w.clock.local_slot_0610);
        let info = super::selection_info::info_view_of(&view, local_slot);
        let specs = strip_specs(
            view.class,
            &info,
            self.ctx.width as f32,
            self.ctx.height as f32,
        );
        if specs.iter().all(Option::is_none) {
            return;
        }
        let texture = list.textures.len() as u32;
        list.textures
            .push(crate::render::frameui::SOLID_WHITE_TEX_KEY.to_owned());
        list.texture_flags
            .push(crate::render::UI_TEXTURE_FLAGS_BASE);
        list.texture_modes
            .push(crate::render::frameui::SOLID_FILL_BLEND_MODE);
        for spec in specs.into_iter().flatten() {
            list.quads.push(crate::render::frameui::DrawQuad {
                dst: spec.rect,
                uv: [0.0, 0.0, 1.0, 1.0],
                uv_corners: None,
                texture,
                color: super::emission::argb_to_rgba(spec.argb),
                frame_alpha: 1.0,
                z: None,
            });
        }
    }
}

/// 条带规格读面（测试/审计；`SelectionView` 同源投影，本地槽缺席域）。
pub fn strip_specs_of_view(view: &SelectionView, ctx_w: f32, ctx_h: f32) -> [Option<StripSpec>; 2] {
    let info = super::selection_info::info_view_of(view, None);
    strip_specs(view.class, &info, ctx_w, ctx_h)
}
