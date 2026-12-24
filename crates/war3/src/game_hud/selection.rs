//! 选中态底部 HUD 呈现与控件命中（E-0333 空选增补＋E-0264 CInfoBar 构造锚
//! ＋E-0209 SimpleInfoPanel 域＋E-0328 本地选集；2026-12-17 消费窗）。
//!
//! 输入单一源＝`WorldStateSnapshot.selection` 经 [`HudRuntime::apply_world`]
//! 投影的 [`HudWorldData`]（[`SelectedEntityFace`] 已有字段；数值优先复用
//! `vitals`）。只实现已有证据覆盖的状态，资源与布局复用现有 FDF、皮肤解析
//! 与 HUD 提交通路；未证内容保持缺席并登记：
//!
//! - **空选（E-0333 增补 2026-12-17）**：`FUN_6f3a9d20` 普通刷新计数 0 且当前
//!   对象空 ⇒ `FUN_6f38f4c0` 清信息栏：Detail 切索引 7（隐藏旧帧＋显遮盖帧
//!   `[+0x14c]`＋隐藏文字 `[+0x150]`）。遮盖帧尺寸/锚/UV 沿用既有首帧发射
//!   （`ConsoleInventoryCoverTexture` 皮肤键、BR 锚 x=0.6、0.128×0.175、
//!   UV `(0.31640625,0,1,1)`）。`FUN_6f34e0c0` 另有清命令栏（`FUN_6f38f300`：
//!   4×3 十二格逐格 `[+0x90]=0`＋隐藏＋清绑定 `[+0x190]=0`）与清肖像尾段；
//!   本窗把命令栏清理挂到选集目标变化/清空沿（联动时机仍属 e0333 未决）。
//! - **对象详情（E-0264／E-0333）**：CInfoBar ctor 按名占位 0 当前/1 Unit/
//!   2 Building/3 Cargo/4 Group/5 Item/6 Destructable/7 clear；
//!   `FUN_6f3b1220(idx)` 切换旧帧隐藏＋新帧显示（[`portrait::switch_detail`]
//!   模型直用）。单选单位（包括建筑）按运行期标志切换详情；
//!   doo `DooFamily::Destructable` → Destructable；多选 → Group（39 名注册
//!   表内无 Group 帧，索引占位不发射）；其余（载货/物品/未知对象表
//!   来源）当前投影无判别字段 → 清空详情（未决）。
//! - **肖像（E-0333 增补 HUD-EV4／D1）**：`FUN_6f3bd260` 的 HP/MP 双条刷新
//!   模型（[`portrait::bars::refresh_bars`]）由 `SelectedEntityFace.vitals`
//!   驱动：HP 需 `life`/`max_life`，MP 需 `mana`/`max_mana` 且上限门 >0；缺
//!   任一读数即缺席（不补零、不猜）。肖像模型外观路径（`portraitModelPath`
//!   与对象/类型键）无数据源 → 不发射模型内容。条纹理/几何仍无帧绑定 →
//!   只透出读数（文本/数值/色），不伪造 quad。
//! - **命令按钮（E-0333 CMD-BAR-EV3）**：CCommandBar 为代码建帧域（39 名外）；
//!   ctor 4 列 × 3 行十二格（宽 0x3e32b021／高 0x3e041894、BR 锚 8 偏移
//!   -0.00473/0.002）。命令内容装配链数据源未建模（`WorldStateSnapshot`
//!   无命令卡列表）→ 无内容输入时十二格保持清空、零命中；显式
//!   [`HudRuntime::bind_command_cells`] 为后续命令装配任务提供输入面，选集目标
//!   变化/清空时按 `FUN_6f38f300` 清空全部十二格。网格形参序与锚常数语义
//!   （e0333 未决）以 ctor 常数＋均分几何承载，命中域同源。

use super::*;
use crate::world_entities::{DooFamily, EntityId};
use crate::world_state::UnitVitals;

/// 详情索引（E-0264 CInfoBar ctor 序）。
pub const DETAIL_INDEX_UNIT: u32 = 1;
pub const DETAIL_INDEX_BUILDING: u32 = 2;
pub const DETAIL_INDEX_CARGO: u32 = 3;
pub const DETAIL_INDEX_GROUP: u32 = 4;
pub const DETAIL_INDEX_ITEM: u32 = 5;
pub const DETAIL_INDEX_DESTRUCTABLE: u32 = 6;

/// 索引 → 39 名注册表内 Detail 帧名（Group 无独立帧；0/7 非目标）。
pub const DETAIL_FRAME_NAMES: [Option<&'static str>; portrait::DETAIL_SLOTS] = [
    None,
    Some("SimpleInfoPanelUnitDetail"),
    Some("SimpleInfoPanelBuildingDetail"),
    Some("SimpleInfoPanelCargoDetail"),
    None,
    Some("SimpleInfoPanelItemDetail"),
    Some("SimpleInfoPanelDestructableDetail"),
];

/// CCommandBar ctor 几何（FUN_6f37fc80；E-0333 CMD-BAR-EV3）。
pub const COMMAND_COLS: usize = 4;
pub const COMMAND_ROWS: usize = 3;
pub const COMMAND_CELLS: usize = COMMAND_COLS * COMMAND_ROWS;
pub const CMD_BAR_WIDTH_BITS: u32 = 0x3e32_b021;
pub const CMD_BAR_HEIGHT_BITS: u32 = 0x3e04_1894;
pub const CMD_BAR_ANCHOR_SLOT: u32 = 8;
pub const CMD_BAR_ANCHOR_X_BITS: u32 = 0xbbf1_a9fc;
pub const CMD_BAR_ANCHOR_Y_BITS: u32 = 0x3b03_126f;

/// CInfoBar ctor 几何（FUN_6f380f40；E-0264 消费注记 ctor 补读：相对锚通道
/// `FUN_6f0bd8a0(this, [esp]=0.309375f, [esp+4]=0, arg1, 6, 6)` 站
/// `0x6f380fc4`——六参信封按栈位转录，**参序不硬猜**＝own 槽 6(下左)↔
/// rel(arg1) 槽 6(下左) 偏移 (0.309375, 0) 读法；宽/高＝bd960/bd7c0 常量
/// 位型）。arg1=父域帧（CGameUI 自身帧/SimpleConsole 同矩形——
/// `FUN_6f0bd750(SimpleConsole, CGameUI+0xb4, 1)` 填满，E-0333 C-EV10-5）。
/// 八个 Detail 索引槽帧由 CInfoBar ctor 按名建齐（E-0333 增补 2026-12-17
/// §L144）＝Detail 子树走查宿主=本矩形（first_frame 消费）。
pub const INFO_BAR_ANCHOR_X_BITS: u32 = 0x3e9e_6666; // 0.309375f
pub const INFO_BAR_WIDTH_BITS: u32 = 0x3e40_a3d7; // 0.188125f
pub const INFO_BAR_HEIGHT_BITS: u32 = 0x3de9_999a; // 0.1140625f
pub const INFO_BAR_ANCHOR_SLOT: u32 = 6;

/// 选集分类（由已投影数据可判的呈现类）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectionClass {
    /// 空选（已解析与待解析选集均为空）→ 背包遮盖。
    Empty,
    /// 选集非空但全部待解析（无已解析对象）→ 不发射遮盖、不呈现面板。
    Pending,
    /// 未标为建筑的脚本单位。
    Unit,
    /// 对象数据标为建筑，和当前是否显示生产队列分开。
    Building,
    /// 载货（当前投影无判别字段，保留类位）。
    Cargo,
    /// 多选（Group 索引 4；注册表无帧）。
    Group,
    /// 物品（同上保留）。
    Item,
    /// doo 造物。
    Destructable,
    /// 已解析但当前投影无详情类判别（对象表来源等）。
    Unsupported,
}

impl SelectionClass {
    /// 稳定标签（测试/记录）。
    pub fn label(self) -> &'static str {
        match self {
            SelectionClass::Empty => "empty",
            SelectionClass::Pending => "pending",
            SelectionClass::Unit => "unit",
            SelectionClass::Building => "building",
            SelectionClass::Cargo => "cargo",
            SelectionClass::Group => "group",
            SelectionClass::Item => "item",
            SelectionClass::Destructable => "destructable",
            SelectionClass::Unsupported => "unsupported",
        }
    }

    /// 不含运行期生产状态的 CInfoBar Detail 索引。
    pub fn detail_index(self) -> Option<u32> {
        match self {
            SelectionClass::Empty | SelectionClass::Pending | SelectionClass::Unsupported => None,
            SelectionClass::Unit | SelectionClass::Building => Some(DETAIL_INDEX_UNIT),
            SelectionClass::Cargo => Some(DETAIL_INDEX_CARGO),
            SelectionClass::Group => Some(DETAIL_INDEX_GROUP),
            SelectionClass::Item => Some(DETAIL_INDEX_ITEM),
            SelectionClass::Destructable => Some(DETAIL_INDEX_DESTRUCTABLE),
        }
    }

    /// E-0333 Q-B / E-0256 增补十：FUN_6f3a9d20 与 FUN_6f3ad030。
    /// 载货优先，单选单位 +0x5c 两位任一置位走索引 2。其余能力查询
    /// （+0x324/+0x32c/+0x94）尚无快照输入，不能用 isbldg 代替。
    pub(super) fn active_detail(self, face: Option<&SelectedEntityFace>) -> Option<u32> {
        let production = face
            .and_then(|f| f.attrs.as_ref())
            .is_some_and(|a| a.flags_5c & (0x0200_0000 | 0x0400_0000) != 0);
        match self.detail_index() {
            Some(DETAIL_INDEX_UNIT) if production => Some(DETAIL_INDEX_BUILDING),
            index => index,
        }
    }
}

/// 选集投影分类（纯函数）。多选（已解析 >1）→ Group；单对象按脚本单位面/
/// doo 族判别；脚本单位建筑域=对象数据 `ubdg` isbldg（SELINFO-PORTRAIT-W
/// 升级——DotA 酒馆 n008/能量圈 ncop 真档 isbldg=1）；无判别字段 →
/// Unsupported。
pub fn classify(world: &HudWorldData) -> SelectionClass {
    if world.selection.is_empty() {
        return if world.unresolved_selection.is_empty() {
            SelectionClass::Empty
        } else {
            SelectionClass::Pending
        };
    }
    if world.selection.len() > 1 {
        return SelectionClass::Group;
    }
    let face = &world.selection[0];
    if face.unit.is_some() {
        return match face.obj.as_ref().and_then(|o| o.is_building) {
            Some(true) => SelectionClass::Building,
            _ => SelectionClass::Unit,
        };
    }
    match face.placement.and_then(|p| p.family) {
        Some(DooFamily::Destructable) => SelectionClass::Destructable,
        _ => SelectionClass::Unsupported,
    }
}

/// 条读数（E-0333 HUD-EV4 D1 刷新核产物；`text`/`colour` 原样承载）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BarReadout {
    pub current: u32,
    pub maximum: u32,
    pub text: String,
    pub colour: u32,
}

/// 肖像呈现面（模型外观内容未证不发射；读数缺项＝None）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PortraitView {
    /// 肖像槽在选中态是否激活（当前只有 Unit 类有已证刷新面）。
    pub present: bool,
    /// HP 条读数（缺 `life`/`max_life` → None）。
    pub hp: Option<BarReadout>,
    /// MP 条读数（缺 `mana`/`max_mana` 或上限 ≤0 → None）。
    pub mp: Option<BarReadout>,
}

/// 当前详情帧呈现（活跃且在 arena 中可见）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DetailFrameView {
    /// CInfoBar Detail 索引（1..=6）。
    pub index: u32,
    /// 帧名（`SimpleInfoPanel*`）。
    pub name: &'static str,
    /// arena 帧 ID。
    pub frame: FrameId,
}

/// 选中态呈现快照（`HudRuntime::selection_view` 输出）。
#[derive(Debug, Clone, PartialEq)]
pub struct SelectionView {
    /// 选集分类。
    pub class: SelectionClass,
    /// 主选对象实体（空/待解析 → None）。
    pub entity: Option<EntityId>,
    /// 主选对象数据面（SELINFO-PORTRAIT-W：信息视图投影源；空/待解析=None）。
    pub face: Option<SelectedEntityFace>,
    /// CInfoBar 当前 Detail 索引（空/清空 = 7）。
    pub detail_index: u32,
    /// 活跃 Detail 帧（无/未可见 → None）。
    pub detail_frame: Option<DetailFrameView>,
    /// 肖像读数。
    pub portrait: PortraitView,
    /// 命令栏十二格绑定（显式命令记录；None=未绑定）。
    pub command_bindings: [Option<u32>; COMMAND_CELLS],
    /// 命令栏十二格命中矩形（仅已显示且已绑定格有值）。
    pub command_hits: [Option<[f32; 4]>; COMMAND_CELLS],
    /// 空选背包遮盖是否在发射条件内。
    pub cover: bool,
}

/// 命令栏单格（`[+0x90]` 显示位与 `[+0x190]` 绑定记录）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CommandCell {
    pub shown: bool,
    pub record: Option<u32>,
}

/// 选集目标键（变化沿＝清命令栏/切详情）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SelectionKey {
    pub class: SelectionClass,
    pub entity: Option<EntityId>,
}

/// 选集运行期态（`HudRuntime` 字段；由 `apply_world` 同步）。
#[derive(Debug, Clone)]
pub struct SelectionRuntime {
    /// CInfoBar Detail 模型（索引＋七帧槽；`frames[0]`=当前帧）。
    pub bar: portrait::InfoBar,
    /// 最近一次 `switch_detail` 产生的隐藏/显示操作。
    pub last_ops: Vec<portrait::DetailOp>,
    /// 命令栏十二格。
    pub cells: [CommandCell; COMMAND_CELLS],
    /// 最近同步的选集目标。
    pub last_target: Option<SelectionKey>,
    /// 选集目标变化次数（每次＝一次命令栏清理沿）。
    pub target_changes: u32,
    /// 肖像 SetUnit 门序运行期（SELINFO-PORTRAIT-FACE-W：
    /// `portrait_face::SetUnitRuntime`——忙位/去抖/隐位清/条帧显隐尾门）。
    pub portrait_runtime: super::portrait_face::SetUnitRuntime,
}

impl SelectionRuntime {
    /// 绑定后初始化：Detail 七帧槽按名字占用（frames[1..=6]＝各
    /// `SimpleInfoPanel*` 帧 ID；0 当前空；索引初值 7 清空）。
    pub fn from_bindings(bindings: &[HudFrameBinding]) -> Self {
        let mut frames = [0u32; portrait::DETAIL_SLOTS];
        for (idx, name) in DETAIL_FRAME_NAMES.iter().enumerate() {
            let Some(name) = name else { continue };
            if let Some(b) = bindings.iter().find(|b| b.name == *name) {
                frames[idx] = b.frame.0;
            }
        }
        SelectionRuntime {
            bar: portrait::InfoBar {
                index: portrait::DETAIL_CLEAR_INDEX,
                frames,
            },
            last_ops: Vec::new(),
            cells: [CommandCell::default(); COMMAND_CELLS],
            last_target: None,
            target_changes: 0,
            portrait_runtime: super::portrait_face::SetUnitRuntime::default(),
        }
    }
}

/// `switch_detail` 帧旗宿主（本窗不持独立 `[+0x90]` 槽，旗面直接镜像到
/// arena `flags_c` 位0；见 [`HudRuntime::sync_selection_state`]）。
struct NoFlags;

impl portrait::FrameFlags for NoFlags {
    fn flag(&mut self, _frame: u32) -> Option<&mut u32> {
        None
    }
}

/// 命令栏矩形（屏像素；ctx 宽高）。CCommandBar ctor：BR 锚 8 偏移
/// （-0.00473, 0.002）×定标，宽高 ctor 常量×定标。
pub fn command_bar_rect(ctx_w: f32, ctx_h: f32) -> [f32; 4] {
    let sx = ctx_w / 0.8;
    let sy = ctx_h / 0.6;
    let w = f32::from_bits(CMD_BAR_WIDTH_BITS) * sx;
    let h = f32::from_bits(CMD_BAR_HEIGHT_BITS) * sy;
    let ax = f32::from_bits(CMD_BAR_ANCHOR_X_BITS) * sx;
    let ay = f32::from_bits(CMD_BAR_ANCHOR_Y_BITS) * sy;
    let p = emission::anchor_point_px(CMD_BAR_ANCHOR_SLOT, ax, ay, [0.0, 0.0, ctx_w, ctx_h]);
    emission::rect_from_point(CMD_BAR_ANCHOR_SLOT, p, w, h)
}

/// CInfoBar 矩形（屏像素；ctx 宽高）。ctor 相对锚：own 槽 6(下左)↔父域帧
/// 槽 6(下左) 偏移 (0.309375, 0)（E-0264 ctor 补读；参序注记见
/// [`INFO_BAR_ANCHOR_X_BITS`]），宽高 ctor 常量×定标。Detail 子树走查宿主。
pub fn info_bar_rect(ctx_w: f32, ctx_h: f32) -> [f32; 4] {
    let sx = ctx_w / 0.8;
    let sy = ctx_h / 0.6;
    let w = f32::from_bits(INFO_BAR_WIDTH_BITS) * sx;
    let h = f32::from_bits(INFO_BAR_HEIGHT_BITS) * sy;
    let ax = f32::from_bits(INFO_BAR_ANCHOR_X_BITS) * sx;
    let p = emission::anchor_point_px(INFO_BAR_ANCHOR_SLOT, ax, 0.0, [0.0, 0.0, ctx_w, ctx_h]);
    emission::rect_from_point(INFO_BAR_ANCHOR_SLOT, p, w, h)
}

/// 十二格矩形（4 列 × 3 行均分；行序自上而下、列序自左而右——网格形参序
/// 未证（E-0333 CMD-BAR-EV3 未决②），以 ctor 4×3 事实＋均分承载，命中域
/// 与呈现同源）。
pub fn command_cell_rects(bar: [f32; 4]) -> [[f32; 4]; COMMAND_CELLS] {
    let [x0, y0, x1, y1] = bar;
    let cw = (x1 - x0) / COMMAND_COLS as f32;
    let ch = (y1 - y0) / COMMAND_ROWS as f32;
    std::array::from_fn(|i| {
        let col = i % COMMAND_COLS;
        let row = i / COMMAND_COLS;
        let cx = x0 + col as f32 * cw;
        let cy = y0 + row as f32 * ch;
        [cx, cy, cx + cw, cy + ch]
    })
}

fn blank_portrait() -> portrait::Portrait {
    portrait::Portrait {
        busy: 0,
        object: 1,
        type_key: 0,
        hp_frame: 1,
        mp_frame: 2,
        // 哨兵缓存对：强制首刷产出文本/色操作。
        hp_cache: (u32::MAX, u32::MAX),
        mp_cache: (u32::MAX, u32::MAX),
        mgr: 0,
        pending_1e4: 0,
        pending_200: 0,
        pending_21c: 0,
    }
}

fn bar_unit(
    life: f32,
    max_life: f32,
    hide_hp: bool,
    mana_gate: f32,
    mana_cur: f32,
    mana_max: f32,
) -> portrait::bars::BarUnit {
    portrait::bars::BarUnit {
        record: Some(portrait::UnitView {
            tag: portrait::UNIT_TAG,
            flags_20: 0,
        }),
        alive: true,
        hide_hp,
        life,
        max_life,
        mana_gate,
        mana_cur,
        mana_max,
    }
}

fn derive_hp(vitals: &UnitVitals) -> Option<BarReadout> {
    let (Some(life), Some(max_life)) = (vitals.life, vitals.max_life) else {
        return None;
    };
    if !life.is_finite() || !max_life.is_finite() {
        return None;
    }
    let mut p = blank_portrait();
    let mut ops = Vec::new();
    portrait::bars::refresh_bars(
        &mut p,
        &bar_unit(life, max_life, false, 0.0, 0.0, 0.0),
        &portrait::bars::BarEnv::default(),
        &mut ops,
    );
    let text = ops.iter().rev().find_map(|op| match op {
        portrait::bars::BarOp::Text(portrait::bars::BarId::Hp, s) => Some(s.clone()),
        _ => None,
    })?;
    let colour = ops.iter().rev().find_map(|op| match op {
        portrait::bars::BarOp::Colour(portrait::bars::BarId::Hp, c) => Some(*c),
        _ => None,
    })?;
    Some(BarReadout {
        current: p.hp_cache.0,
        maximum: p.hp_cache.1,
        text,
        colour,
    })
}

fn derive_mp(vitals: &UnitVitals) -> Option<BarReadout> {
    let (Some(mana), Some(max_mana)) = (vitals.mana, vitals.max_mana) else {
        return None;
    };
    if !mana.is_finite() || !max_mana.is_finite() || !(max_mana > 0.0) {
        return None;
    }
    let mut p = blank_portrait();
    let mut ops = Vec::new();
    portrait::bars::refresh_bars(
        &mut p,
        &bar_unit(0.0, 0.0, true, max_mana, mana, max_mana),
        &portrait::bars::BarEnv::default(),
        &mut ops,
    );
    let text = ops.iter().rev().find_map(|op| match op {
        portrait::bars::BarOp::Text(portrait::bars::BarId::Mp, s) => Some(s.clone()),
        _ => None,
    })?;
    Some(BarReadout {
        current: p.mp_cache.0,
        maximum: p.mp_cache.1,
        text,
        // K8：刷新路 MP 零色写 ⇒ 恒懒建底色。
        colour: portrait::bars::MP_BASE_COLOR,
    })
}

/// 肖像读数投影（纯函数）：Unit/Building 类激活（D1 刷新核门序无单位类门
/// 〔E-0333 增补（HUD-EV4）Q7 五门＝忙位/wrapper/解析/标签/位20——机器事实〕
/// ＋`FUN_6f3a9d20` Building 分派既档；建筑=脚本单位域〔酒馆 n008 等〕有
/// vitals 读数）；缺项保持 None。
pub fn portrait_view(class: SelectionClass, face: Option<&SelectedEntityFace>) -> PortraitView {
    if !matches!(class, SelectionClass::Unit | SelectionClass::Building) {
        return PortraitView::default();
    }
    let Some(face) = face else {
        return PortraitView::default();
    };
    let (hp, mp) = match face.vitals.as_ref() {
        Some(vitals) => (derive_hp(vitals), derive_mp(vitals)),
        None => (None, None),
    };
    PortraitView {
        present: true,
        hp,
        mp,
    }
}

fn contains([x0, y0, x1, y1]: [f32; 4], [x, y]: [f32; 2]) -> bool {
    x0 <= x && x < x1 && y0 <= y && y < y1
}

impl HudRuntime {
    /// 选集目标同步（`apply_world` 落账后调用）：目标变化沿清命令栏十二格
    /// （`FUN_6f38f300` 语义：`[+0x90]=0`＋隐藏＋`[+0x190]=0`）；Detail 按
    /// 分类切索引（`FUN_6f3b1220`／`portrait::switch_detail`），并把活跃帧
    /// 可见位镜像到 arena `flags_c` 位0（其余详情帧隐藏）。幂等：同数据重施加
    /// 零切换、零清格。
    pub(super) fn sync_selection_state(&mut self) {
        let Some(world) = self.world.as_ref() else {
            return;
        };
        let class = classify(world);
        let entity = world.selection.first().map(|f| f.entity);
        let key = SelectionKey {
            class,
            entity: if matches!(class, SelectionClass::Empty | SelectionClass::Pending) {
                None
            } else {
                entity
            },
        };
        if self.selection.last_target != Some(key) {
            for cell in &mut self.selection.cells {
                *cell = CommandCell::default();
            }
            self.selection.last_target = Some(key);
            self.selection.target_changes = self.selection.target_changes.saturating_add(1);
        }
        // 肖像 SetUnit 门序同步（SELINFO-PORTRAIT-FACE-W，2026-12-22）：选集
        // 刷新链逐次驱动（引擎＝选择→脏标志→肖像总调度→SetUnit vt+0x110，
        // E-0333 Q-B 选择→脏链；去抖对在身重入零装载＝门序第 4 支）。驱动域
        // ＝Unit/Building 类（D1 刷新核五门无单位类门＝机器事实，酒馆/能量圈
        // 等建筑域脚本单位同面）；其余类无已证肖像刷新分派＝运行期态保持
        // 不猜。
        if matches!(class, SelectionClass::Unit | SelectionClass::Building) {
            if let Some(face) = world.selection.first() {
                let input = super::portrait_face::set_unit_face(face.entity, Some(face));
                let unit_view = face.unit.is_some().then_some(portrait::UnitView {
                    tag: portrait::UNIT_TAG,
                    flags_20: 0,
                });
                self.selection.portrait_runtime.sync(&input, unit_view);
            }
        }
        // 切换详情不改变选集目标键，保留同一目标的命令绑定。
        let target = class
            .active_detail(world.selection.first())
            .unwrap_or(portrait::DETAIL_CLEAR_INDEX);
        let mut ops = Vec::new();
        {
            let mut no_flags = NoFlags;
            portrait::switch_detail(&mut self.selection.bar, target, &mut no_flags, &mut ops);
        }
        for op in &ops {
            let (id, hidden) = match *op {
                portrait::DetailOp::Hide(id) => (id, true),
                portrait::DetailOp::Show(id) => (id, false),
            };
            let fid = FrameId(id);
            if !self.arena.alive(fid) {
                continue;
            }
            let flags = &mut self.arena.body_mut(fid).flags_c;
            if hidden {
                *flags |= 1;
            } else {
                *flags &= !1u32;
            }
        }
        // 同步全部已绑详情帧可见位＝仅当前活跃帧可见（覆盖初值/清空沿）。
        let frames = self.selection.bar.frames;
        let active = frames[0];
        for &id in frames.iter().skip(1) {
            if id == 0 {
                continue;
            }
            let fid = FrameId(id);
            if !self.arena.alive(fid) {
                continue;
            }
            let flags = &mut self.arena.body_mut(fid).flags_c;
            if id == active {
                *flags &= !1u32;
            } else {
                *flags |= 1;
            }
        }
        self.selection.last_ops = ops;
    }

    /// 当前应发射的 Detail 帧（名＋帧 ID）：仅在局内且活跃帧可见时给出。
    pub(super) fn selection_detail_emission(&self) -> Option<(&'static str, FrameId)> {
        if !self.snapshot.phase.is_in_game() {
            return None;
        }
        let frames = &self.selection.bar.frames;
        let active_id = frames[0];
        if active_id == 0 {
            return None;
        }
        let idx = self.selection.bar.index as usize;
        let name = DETAIL_FRAME_NAMES.get(idx).copied().flatten()?;
        let fid = FrameId(active_id);
        if !self.arena.alive(fid) || self.arena.body(fid).flags_c & 1 != 0 {
            return None;
        }
        Some((name, fid))
    }

    /// 最近一次 Detail 切换操作的隐藏/显示序（测试/审计面）。
    pub fn selection_detail_ops(&self) -> &[portrait::DetailOp] {
        &self.selection.last_ops
    }

    /// 选集目标变化沿计数（每次变化伴随一次命令栏十二格清理）。
    pub fn selection_target_changes(&self) -> u32 {
        self.selection.target_changes
    }

    /// 选中态呈现快照（世界数据未施加 → None）。
    pub fn selection_view(&self) -> Option<SelectionView> {
        let world = self.world.as_ref()?;
        let class = classify(world);
        let face = world.selection.first();
        let entity = if matches!(class, SelectionClass::Empty | SelectionClass::Pending) {
            None
        } else {
            face.map(|f| f.entity)
        };
        let detail_index = self.selection.bar.index;
        let detail_frame = self
            .selection_detail_emission()
            .map(|(name, frame)| DetailFrameView {
                index: detail_index,
                name,
                frame,
            });
        let portrait = portrait_view(class, face);
        let command_bindings = std::array::from_fn(|i| {
            let cell = self.selection.cells[i];
            (cell.shown && cell.record.is_some())
                .then_some(cell.record)
                .flatten()
        });
        let command_hits = self.command_button_bounds();
        Some(SelectionView {
            class,
            entity,
            face: face.cloned(),
            detail_index,
            detail_frame,
            portrait,
            command_bindings,
            command_hits,
            cover: class == SelectionClass::Empty && self.snapshot.phase.is_in_game(),
        })
    }

    /// 命令栏十二格命中矩形（仅已绑定且显示、且当前选集可承载命令时为
    /// Some；空选/待解析/未知类全部 None）。
    pub fn command_button_bounds(&self) -> [Option<[f32; 4]>; COMMAND_CELLS] {
        let mut out = [None; COMMAND_CELLS];
        let Some(world) = self.world.as_ref() else {
            return out;
        };
        if classify(world).detail_index().is_none() {
            return out;
        }
        let rects = command_cell_rects(command_bar_rect(
            self.ctx.width as f32,
            self.ctx.height as f32,
        ));
        for (i, rect) in rects.into_iter().enumerate() {
            let cell = self.selection.cells[i];
            if cell.shown && cell.record.is_some() {
                out[i] = Some(rect);
            }
        }
        out
    }

    /// 命令栏命中测试（ctx 屏像素；与 [`Self::command_button_bounds`] 同源）。
    pub fn command_button_at(&self, point: [f32; 2]) -> Option<usize> {
        self.command_button_bounds()
            .iter()
            .position(|rect| rect.is_some_and(|r| contains(r, point)))
    }

    /// 显式命令记录绑定（后续命令装配任务的输入面）：先按 `FUN_6f38f300`
    /// 清空十二格，再绑定给定格；仅已解析对象类（Unit 等，`detail_index`
    /// 非空）接受，空选/待解析/未知类返 0。返回生效格数。
    pub fn bind_command_cells(&mut self, cells: &[(usize, u32)]) -> usize {
        self.clear_command_cells();
        let Some(world) = self.world.as_ref() else {
            return 0;
        };
        if classify(world).detail_index().is_none() {
            return 0;
        }
        for &(cell, record) in cells {
            if cell < COMMAND_CELLS && record != 0 {
                self.selection.cells[cell] = CommandCell {
                    shown: true,
                    record: Some(record),
                };
            }
        }
        self.selection
            .cells
            .iter()
            .filter(|c| c.shown && c.record.is_some())
            .count()
    }

    /// 清空命令栏十二格（显示位清、绑定清；空选清理沿同语义）。
    pub fn clear_command_cells(&mut self) {
        for cell in &mut self.selection.cells {
            *cell = CommandCell::default();
        }
    }

    /// 命令格 quad 矢量（DOTA-CMDBAR2-W 产品等价发射面；E-0333 CMD-BAR-EV3
    /// ctor 几何＝[`command_cell_rects`] 单源×已绑定显示格过滤）。
    ///
    /// **产品等价声明**（upper_button_draw/tip quads 同型先例）：按钮内容写
    /// 边四消费体（FUN_6f4a12b0/6f4af640/6f528cb0/6f570190）体级沿留
    /// （R467 登记）＝本面不冒充引擎调用序，按绑定记录×ctor 几何直发
    /// quad。`cell_textures`＝调用方挂载后的 per-cell 纹理下标矢量（序＝
    /// [`Self::command_button_bounds`] Some 格序；长度失配＝空矢量如实）：
    /// per-cell 纹理＝Art 真图标优先（DOTA-CMDBAR3-W：种族分档 txt Art 键
    /// 读侧真值——Hblm=BTNHeroBloodElfPrince/Oshd=BTNShadowHunter/Ulic=
    /// BTNLichVersion2/War3Patch 覆盖序/Ntin=BTNHeroTinker 本窗读数），
    /// 缺席→DefaultButton 兜底（B4k 兜底链在档 join：`war3skins.txt
    /// [Default] DefaultButton=…BTNTemp.blp` 真值键，BTNTemp.blp＝
    /// war3.mpq 7,229B 覆盖序命中）。在局门＝cover 同源相位。未绑定格零
    /// quad；清选/换目标随既有清理沿自然消隐。
    pub fn command_cell_quads(
        &self,
        cell_textures: &[u32],
    ) -> Vec<crate::render::frameui::DrawQuad> {
        if !self.snapshot.phase.is_in_game() {
            return Vec::new();
        }
        let rects: Vec<[f32; 4]> = self.command_button_bounds().into_iter().flatten().collect();
        if rects.len() != cell_textures.len() {
            return Vec::new(); // 下标矢量失配＝调用方面结构化空矢量如实。
        }
        rects
            .into_iter()
            .zip(cell_textures.iter())
            .map(|(rect, &texture)| crate::render::frameui::DrawQuad {
                dst: rect,
                uv: [0.0, 0.0, 1.0, 1.0],
                uv_corners: None,
                texture,
                color: [1.0; 4],
                frame_alpha: 1.0,
                z: None,
            })
            .collect()
    }
}
