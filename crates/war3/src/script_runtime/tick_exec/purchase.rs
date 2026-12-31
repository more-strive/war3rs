//! 售卖单位购买执行域：`'Aneu'`（Sell Units）能力售表＋事件核
//! `FUN_6f407f90` 站序的产品承载（DOTA-PURCHASE-W，2026-12-17）。
//!
//! # ① 定位
//!
//! 玩家在酒馆命令卡点可售英雄按钮→售卖订单（id＝售表槽值）→本域执行购买
//! （产出英雄→扣款→发射 `EVENT_PLAYER_UNIT_SELL` 0x8030d）→地图出售触发器
//! 真求值。产品入口＝[`TickExecDomain::execute_purchase`]；按钮动作入口
//! （HUD 域）与选择快照（识别所选酒馆）是上游两个接线面——本域只消费
//! （售卖方句柄，购买方槽，订单 id）三元组，不读 DotA 坐标/英雄列表/玩家槽
//! 常量（禁地图硬编码旁路）。
//!
//! # ② 证据锚
//!
//! - **事件核体**：`FUN_6f407f90`（E-0256 增补十/十一登记＋dump
//!   `evidence/parsers/_dump/e0256-k/0x6f407f90.c`＝CAbilityBaseSell 子类
//!   slot3 覆写〔vt-only＝虚槽承载；id<0xc‖id==0xd01c1→基类透传〕）——
//!   站序机械转录面。
//! - **售表来源**：单位数据 `Sellunits` 字段（E-0308 字段清单；DotA 12 酒馆
//!   `Units\NeutralUnitFunc.txt` 清单=E-0323 OPENING-A 事实 B）——产品
//!   profile 带文本表未装载（DOTA_STATUS 既有缺口）＝显式输入承载。
//! - **读侧/发射**：`GetSoldUnit 0x6f1e4b60` 键 0x8030d 匹配臂（E-0269 §8
//!   字节直读，已落码）；fire 核 `FUN_6f245080(key,source)` 带键 unit 源臂
//!   （E-0263 §5/§7，{0x8030d..0x80318}）；`GetSellingUnit`＝事件泵显式槽
//!   （未决⑦供给形，先例 `dota_buy_hero` 车道）。
//! - **退款原语**：`FUN_6f23db10/6f23db50`（E-0309 增补二 Y 系真字节——先金
//!   后木；引擎玩家资源 ×10 存储约定=E-0245 §6 `FUN_6f1cbea0`）。购买核
//!   孪生体 `FUN_6f407cd0`（物品，E-0309 增补二 Y1–Y11 向量族）＝同族站序
//!   互证。
//! - **创建漏斗**：产出 `FUN_6f650cb0`＋落地 `FUN_6f65a140(…,0x502,…)`（
//!   E-0256 §8.2「完成动作体不再沿留」；0x502 包装=CreateUnit 同漏斗
//!   E-0336 面④）——产品＝[`TickExecCore::create_unit_world`] 单漏斗承载。
//!
//! # ③ 机械/语义转录说明
//!
//! 体级站序（dump 全文，按序）：保留键与族门过滤→售表扫描（12 槽 `+0xCC` 起，槽值非 0 且等于
//! 订单 id 的首槽；miss→返 0）→买家代理解析（`FUN_6f35e390(evt+0xc)`，空→
//! 返 0）→买方槽=`vt+0x64()`→vt+0x300 门（返 0 放行）→`FUN_6f1c3330` 玩家
//! →vt+0x310 门（≠0 放行）→宿主位姿三元→`FUN_6f65b3c0()==0x10` 旗→产出
//! （0→`FUN_6f3589e0(0)`、返 1 不扣款无事件）→取价→退款三连（-金/-木/第三）
//! →落地（返句柄；0 时距离门照跑、后续站跳过）→`FUN_6f5e35e0` 距离门→
//! 落地非 0 支：`FUN_6f673710`→`[player+600]+=1`→`FUN_6f3e80e0(订单 id)`→
//! `FUN_6f46f440('Aneu')`→`FUN_6f3f9370` GetBuyer→`FUN_6f65f1a0(单位,buyer)`
//! →返 1。
//!
//! **单位侧 PostSale 已落码（E-0309 增补二 `SellItem_PostSale@0x6f3e80e0`
//! 全文＋E-0256 dump 0x6f407f90 调用点）**：完成路径已过 `FUN_6f66ec30`
//! 族门且落地非 0，故调用 `SellItem_PostSale(seller_ability; order_id)` 的
//! 已知 id 谓词成立；产品以 [`SellStock`]（12 槽 `ShopStock` 同构模型，
//! 单位售卖 `'Aneu'` 与物品 `'Asid'` 共用 +0xCC/+0x98/+0x100/+0x1C4/+0x47C/
//! +0x480 布局，E-0318 Q3-20..23）承载，自槽 11 向下查首个同 id 槽→软减
//! 1.0→夹取写入→仅在未 armed 且余时 0.0 时 arm(stockRegen)→`|stock|<0.001`
//! 置售罄位。查无槽/空库=无动作（引擎查无无动作）。库存由显式载体登记
//! （[`TickExecCore::register_sell_stock`]）或地图 `AddUnitToStock` 原语
//! 上架（[`TickExecCore::add_sell_stock_unit`]，核心 `0x6f3d92f0` 全文已
//! 转录）建立；开局酒馆初始库存由 `Sellunits`/`StockMax` 自动灌槽的引擎
//! 初始化语义未证，不伪造（[`SellStock`] 缺省空）。
//!
//! **显式输入承载（未转录站，禁猜）**：vt+0x300/vt+0x310 门条件（物品孪生
//! 有 Y 向量、单位臂无）、`FUN_6f66ec30` 训练族门读数（哈希桶
//! `DAT_6fbec48c` 产品面缺席）、取价体 `FUN_6f3e54f0`（单价数据源未证——
//! 地图单位数据未装载）、产出失败因、`FUN_6f65b3c0()==0x10` 旗语义（疑复活
//! 判别＝E-0256 §8.2 复活臂，未证）、距离门站（单位臂选择子/实参角色未
//! 转录；I13 契约属物品流程）、`FUN_6f65f1a0` 键序/双键面（单键 0x8030d
//! 承载）、GetBuyingUnit 事件载荷字段（未决⑦）。买家扣款玩家上下文=
//! decompile 推断（`FUN_6f1c3330(买方槽)` 先取；原语隐式玩家寻址未逐），
//! 可观察量（GetPlayerState 差=单价）为产品钉值。
//!
//! # ④ 显式未决/UNPROVEN 边界
//!
//! 复活臂未建模（DotA 酒馆买已死英雄=复活，判别体未转录）；金木充足门未
//! 建模（单位臂未证——物品臂 SellGate/CanAfford 契约不外推）；单位侧库存
//! 预检门（无库存/补货中拒绝）未证且未建模（购买核 0x6f407f90 无库存检查；
//! 仅售后扣减已有槽，无槽无动作）；PostSale 的 `refresh 0x6f3e4860` 展示
//! 刷新面/`RemoveUnitFromStock 0x6f40ec30` 体级/补货计时器事件循环未建模；
//! 购买落地尾通知先于出售事件（E-0250、E-0267）。在 DotA 中，地图的区域
//! 进入动作 `QP1` 负责英雄登记、选择、镜头切换和公告。公告使用
//! `GetUnitName` 的地图 Profile 显示名（E-0318）。
//! 发射体双键面/`GetBuyingUnit` 载荷未决⑦。

use crate::script_runtime::boot::CompiledProgram;
use crate::script_runtime::stream_vm::VmError;
use crate::script_runtime::trigger_events::{self, DispatchOutcome};
use crate::world_runtime::item::shop::{ItemDefaults, ShopStock};

use super::{CtxSlot3, TickExecCore, TickExecDomain, TriggerJournalOp};

/// 售表槽界（`FUN_6f407f90` 扫描上界：`0xb < uVar3` 失败＝槽 0..11 共
/// 12 槽；`+0xCC` 起 6 dword×2 行）。
pub const SELL_TABLE_SLOTS: usize = 12;

/// `'Aneu'`（Sell Units）能力实例的产品面：售卖方宿主＋12 槽售表。
///
/// 售表数据源＝单位数据 `Sellunits` 字段（E-0308 字段清单；DotA 清单=E-0323
/// 事实 B）。引擎侧该表驻能力实例 `+0xCC` 起 12 dword；产品 profile 带文本
/// 表未装载（DOTA_STATUS 既有缺口）＝装载方（HUD 命令卡窗/宿主）显式登记。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SellUnitsAbility {
    /// 售卖方单位句柄（能力宿主＝酒馆）。
    pub owner: i32,
    /// 售表（下标=槽位 0..12；`0`=空槽——扫描跳过）。
    pub sell_table: Vec<i32>,
}

impl SellUnitsAbility {
    /// `FUN_6f407f90` 售表扫描转录：槽值非 0 且等于 `unit_id` 的首槽下标
    /// （0..12）；miss=`None`（引擎返 0＝零产出零事件零扣款）。
    pub fn find_slot(&self, unit_id: i32) -> Option<usize> {
        self.sell_table
            .iter()
            .take(SELL_TABLE_SLOTS)
            .position(|&id| id != 0 && id == unit_id)
    }
}

/// 单价承载（引擎取价体 `FUN_6f3e54f0(unit_id, 买方槽, &金,&木,&第三)` 未
/// 转录＋地图单位数据未装载＝显式输入；DotA 英雄实价待单位数据面，两支
/// 不裁定——先例 `dota_buy_hero` 点值双支）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PurchasePrices {
    /// 金价（引擎第一退款 `-金`）。
    pub gold: i32,
    /// 木价（引擎第二退款 `-木`）。
    pub lumber: i32,
}

/// vt+0x300 门码：金不足（E-0256 增补十一 `FUN_6f3dc780` 金比较支返 8）。
pub const SELL_GATE_GOLD_INSUFFICIENT: u32 = 8;

/// vt+0x300 门码：木不足（E-0256 增补十一 `FUN_6f3dc780` 木比较支返 9）。
pub const SELL_GATE_LUMBER_INSUFFICIENT: u32 = 9;

/// 可负担门（vt+0x300 单位售卖臂，E-0256 增补十一 `FUN_6f3dc780`）：
/// 当前玩家态（`FUN_6f039860()/10`，即已除 ×10 的显示量）低于金价→
/// 8；金足而低于木价→9；皆足→0。金先于木。
pub fn affordability_sell_gate(gold_have: i32, lumber_have: i32, prices: &PurchasePrices) -> u32 {
    if gold_have < prices.gold {
        SELL_GATE_GOLD_INSUFFICIENT
    } else if lumber_have < prices.lumber {
        SELL_GATE_LUMBER_INSUFFICIENT
    } else {
        0
    }
}

/// 购买请求（售卖订单三元组＋显式门载体）。
///
/// 门/旗字段=未转录站的显式载体（见模块头 ③/④）：缺省放行使产品路径
/// 可达，测试可置值钉拒绝支；引擎真实门条件转录前，非缺省值不主张引擎
/// 语义。
#[derive(Debug, Clone, PartialEq)]
pub struct PurchaseRequest {
    /// 售卖方单位句柄（所选酒馆——选择快照上游面供给）。
    pub seller: i32,
    /// 购买订单 id＝售表槽值（evt+8）。
    pub unit_id: i32,
    /// 购买方玩家槽（[evt+0xc] 代理解析的产品供给形；`None`=解析空＝引擎
    /// `local_14==0` 早退面）。
    pub buyer_slot: Option<i32>,
    /// 单价（显式承载）。
    pub prices: PurchasePrices,
    /// `FUN_6f66ec30` 训练族门读数（哈希桶 `DAT_6fbec48c` 产品面缺席＝
    /// 显式；假→基类透传＝零产出）。
    pub family_gate_ok: bool,
    /// vt+0x300 门返码（0=放行；非 0=引擎返 0 早退面，码值透传进报告）。
    pub sell_gate_code: u32,
    /// vt+0x310 门返值（≠0=放行；0=引擎跳产出返 0 面）。
    pub train_gate_pass: bool,
    /// 产出失败支（`FUN_6f650cb0`→0：`FUN_6f3589e0(0)`、返 1、不扣款无
    /// 事件；失败因未转录＝显式）。
    pub production_blocked: bool,
    /// GetBuyer 解析结果（`FUN_6f46f440('Aneu')` 缺席或 GetBuyer 空→0＝
    /// 显式；发射照发〔dump 无条件调用〕）。
    pub buyer_resolved: Option<i32>,
    /// 落地朝向（引擎 `FUN_6f65a140` 第三实参=`&DAT_6fbb81d4`=0.0f 常量钉
    /// 〔E-0328 消费注记一·5〕，语义槽位未钉＝按钉值承载；测试不断言朝向）。
    pub face: f32,
    /// 源活性门读数（"dcsw" vt+0x1c——发射帧显式输入，先例 `emit_unit_death`）。
    pub source_valid: bool,
}

impl PurchaseRequest {
    /// 缺省放行门＋空单价的请求骨架（单价必须显式给——禁默认价）。
    pub fn new(seller: i32, unit_id: i32, buyer_slot: i32) -> Self {
        PurchaseRequest {
            seller,
            unit_id,
            buyer_slot: Some(buyer_slot),
            prices: PurchasePrices::default(),
            family_gate_ok: true,
            sell_gate_code: 0,
            train_gate_pass: true,
            production_blocked: false,
            buyer_resolved: None,
            face: 0.0,
            source_valid: true,
        }
    }
}

/// 拒绝站（站序=体级早退面；引擎静默返 0）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PurchaseRejection {
    /// 售卖方无售表面或售表扫描 miss（返 0）。
    SellTableMiss,
    /// 保留事件键或 `FUN_6f66ec30` 训练族门未过（基类透传＝产品记 0）。
    FamilyGate,
    /// 买家代理解析空（返 0）。
    BuyerUnresolved,
    /// vt+0x300 门非 0（返 0；码值见 [`PurchaseReport::gate_code`]）。
    SellGate,
    /// vt+0x310 门返 0（跳产出，返 0）。
    TrainGate,
    /// 售卖方缺位（宿主单位面缺席＝产出位置无源；引擎位姿三元取自宿主
    /// vt+0xb8 活单位恒有位——本臂=宿主数据缺口显式拒，非引擎行为面）。
    SellerUnpositioned,
}

/// 购买结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PurchaseOutcome {
    /// 拒绝（未产出未扣款未发射）。
    Rejected(PurchaseRejection),
    /// 产出失败（`FUN_6f3589e0(0)`、返 1；不扣款无事件）。
    ProductionFailed,
    /// 完成（返 1；扣款/发射面见报告其余字段）。
    Completed,
}

/// 站序日志（机械钉值面：与 dump 站序一一对拍）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PurchaseStation {
    /// 售表扫描命中（槽下标）。
    SellTableHit(usize),
    /// 取价站（金，木；第三资源无产品面＝站记原值不扣）。
    PricesFetched(i32, i32),
    /// 退款站（-金，-木，-第三）。
    Refunded(i32, i32, i32),
    /// 落地站（售出单位句柄）。
    Landed(i32),
    /// 距离门站（`FUN_6f5e35e0`——登记形：单位臂选择子未转录，不执行）。
    DistanceGateRecorded,
    /// `FUN_6f673710` 站（体未转录＝登记形）。
    TailHelperRecorded,
    /// `[player+0x258]+=1` 计数站（机械增量钉；语义未证如实承载）。
    PlayerCounter600Bumped,
    /// 单位侧 PostSale 站（`FUN_6f3e80e0`——执行库存扣减/arm/售罄位，
    /// 查无槽无动作；站名保持既有回归对拍不变）。
    PostSaleRecorded,
    /// 发射站（售出单位，购买方句柄——0=无）。
    EmitSellUnit(i32, i32),
}

/// 购买执行报告。
#[derive(Debug, Clone, PartialEq)]
pub struct PurchaseReport {
    /// 结果。
    pub outcome: PurchaseOutcome,
    /// 售出单位句柄（未产出=0）。
    pub sold: i32,
    /// 售表命中槽位（miss=`None`）。
    pub slot: Option<usize>,
    /// vt+0x300 门码透传（拒绝站=SellGate 时非 0）。
    pub gate_code: u32,
    /// 实际扣款（完成时=请求单价；产出失败/拒绝=`None`）。
    pub charged: Option<PurchasePrices>,
    /// 站序日志（完成路径全序；拒绝/失败路径止于对应站）。
    pub stations: Vec<PurchaseStation>,
    /// 售卖事件发射报告（`None`=未到发射站）。
    pub emission: Option<SellEmissionReport>,
}

/// 售卖事件单键报告（激发核→分发站→动作环逐门结果；镜像
/// `DeathKeyReport`/`ItemKeyReport` 形）。
#[derive(Debug, Clone, PartialEq)]
pub struct SellKeyReport {
    /// 激发键（0x8030d）。
    pub key: u32,
    /// 在册门短路（`FUN_6f0566d0` 零注册——gate 先于 fire 核）。
    pub gate_short_circuit: bool,
    /// 源活性门读数（"dcsw"——显式输入回显）。
    pub source_valid: bool,
    /// 该键注册行数（含同触发器多行——去重前；去重沿守面见
    /// [`TickExecDomain::emit_sell_unit`] 注记）。
    pub rows: usize,
    /// 分发站逐触发器结果（注册序，去重后）。
    pub dispatched: Vec<(i32, DispatchOutcome)>,
    /// 动作执行（Fired+eval_passed 弹取——进入字→退出）。
    pub action_runs: Vec<(
        u32,
        Result<crate::script_runtime::stream_vm::VmExit, VmError>,
    )>,
}

/// 售卖事件发射报告（单键 0x8030d 承载——发射体双键面未证，见键常量注记）。
#[derive(Debug, Clone, PartialEq)]
pub struct SellEmissionReport {
    /// 售出单位句柄（CScriptEvent 源）。
    pub unit: i32,
    /// 购买方句柄（0=无）。
    pub buyer: i32,
    /// 单键报告。
    pub key: SellKeyReport,
}

/// `'Aneu'` 能力面登记表（键=售卖方单位句柄）。
pub(crate) type SellAbilityRegistry = std::collections::BTreeMap<i32, SellUnitsAbility>;

/// 单位售卖库存默认值（`vt+0x330` 补货时长／`vt+0x334` 缺省上限；列源＝
/// `Units\\UnitBalance.slk` 的 `StockRegen`/`StockMax`/`StockStart`，由宿主
/// 显式供给；缺档退 0，同 `UnitInitTable` 未命中先例）。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SellStockDefaults {
    pub stock_max: f32,
    pub stock_regen: f32,
    pub stock_start: f32,
}

impl SellStockDefaults {
    fn as_item_defaults(self) -> ItemDefaults {
        ItemDefaults {
            stock_max: self.stock_max,
            stock_regen: self.stock_regen,
            stock_start: self.stock_start,
        }
    }
}

/// `'Aneu'` 单位售卖 12 槽库存（`0x6f3d92f0` 上架／`0x6f3e80e0` 售后与
/// `'Asid'` 物品库存同布局，复用 [`ShopStock`] 单源模型）。
///
/// 槽数据（`+0xCC` id／`+0x98` 标志／`+0x100+0x10i` 值对象／`+0x1C4+0x1Ci`
/// 计时器／`+0x47C` 计数／`+0x480` 年龄）与 `ShopStock` 字段一一对应；
/// 默认值按**出售单位类型**存放（`vt+0x330/0x334(itemType)` 取数据节点）。
/// 上架/售后语义只消费已登记默认值；未登记默认值的 id 售后无动作（不凭
/// 空数据伪造补货时长）。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SellStock {
    /// 12 槽库存模型（同 `'Asid'` 布局）。
    pub shop: ShopStock,
    defaults: std::collections::BTreeMap<u32, SellStockDefaults>,
}

impl SellStock {
    pub fn new() -> Self {
        Self::default()
    }

    /// 登记/覆盖某出售单位类型的库存默认值（`StockMax`/`StockRegen`）。
    pub fn register_defaults(&mut self, unit_id: u32, defaults: SellStockDefaults) {
        self.defaults.insert(unit_id, defaults);
    }

    /// 该单位类型的已登记默认值。
    pub fn defaults_of(&self, unit_id: u32) -> Option<SellStockDefaults> {
        self.defaults.get(&unit_id).copied()
    }

    /// `AddUnitToStock` 核心 `SellItem_AddItemToStock2@0x6f3d92f0`：与
    /// [`ShopStock::add_item_to_stock`] 同判据（计数 0→槽 0，否则 `[0,count)`
    /// 首个同 id，无则年龄最大槽；`max∈{0,-1}`→默认上限；清售罄位/cancel/
    /// `|max−stock|≥2e-7` 重臂；`cur==0` 置售罄位；全槽年龄 +1、落槽清零；
    /// 计数不写）。返回落槽下标。
    pub fn add_unit_to_stock(
        &mut self,
        unit_id: u32,
        current: i32,
        max: i32,
        defaults: SellStockDefaults,
    ) -> usize {
        self.defaults.insert(unit_id, defaults);
        self.shop
            .add_item_to_stock(unit_id, current, max, defaults.as_item_defaults())
    }

    /// `SellItem_PostSale@0x6f3e80e0`：`unit_id==0 || !known || 无同 id 槽 ||
    /// 无默认值` → 无动作（false）；否则自槽 11 向下首个同 id 槽，软减 1.0
    /// 夹取写入，`!armed && remaining==0.0` 才 arm(stockRegen)，
    /// `|stock| < 0.001` 置售罄位。
    pub fn post_sale(&mut self, unit_id: u32, known: bool) -> bool {
        if unit_id == 0 || !known {
            return false;
        }
        let Some(defaults) = self.defaults.get(&unit_id).copied() else {
            return false;
        };
        self.shop
            .post_sale(unit_id, known, defaults.as_item_defaults())
    }
}

/// 单位售卖库存登记表（键=售卖方单位句柄）。
pub(crate) type SellStockRegistry = std::collections::BTreeMap<i32, SellStock>;

/// `[player+0x258]` 计数站承载（键=玩家槽；机械增量=E-0256 增补十一 dump
/// `*(int *)(iVar2 + 600) += 1`；语义未证如实承载——不折算任何业务名）。
pub(crate) type PlayerCounter600 = std::collections::BTreeMap<i32, i32>;

impl TickExecCore {
    /// 登记/覆盖售卖方能力的售表面（装载方=HUD 命令卡窗/宿主；售表源=
    /// 单位数据 `Sellunits`，产品 profile 带未装载＝显式输入）。
    pub fn register_sell_ability(&mut self, ability: SellUnitsAbility) {
        self.sell_abilities.insert(ability.owner, ability);
    }

    /// 售表面读视图（按钮窗/执行域共用单源）。
    pub fn sell_ability(&self, owner: i32) -> Option<&SellUnitsAbility> {
        self.sell_abilities.get(&owner)
    }

    /// 登记/覆盖售卖方单位库存（显式库存载体；不凭 `Sellunits`/`StockMax`
    /// 自动灌槽——引擎单位库存初始化语义未证）。
    pub fn register_sell_stock(&mut self, owner: i32, stock: SellStock) {
        self.sell_stocks.insert(owner, stock);
    }

    /// 售卖方单位库存只读视图（测试/HUD/音频诊断面）。
    pub fn sell_stock(&self, owner: i32) -> Option<&SellStock> {
        self.sell_stocks.get(&owner)
    }

    /// 售卖方单位库存可变视图（显式补货/测试注入面）。
    pub fn sell_stock_mut(&mut self, owner: i32) -> Option<&mut SellStock> {
        self.sell_stocks.get_mut(&owner)
    }

    /// `AddUnitToStock` 的产品库存上架面（`0x6f3d92f0`）：宿主售卖方须已
    /// 登记 `'Aneu'` 售表面（引擎 `Unit_FindAbility(unit,'Aneu')` 门）；否则
    /// 无能力宿主无动作返回 `None`。返回落槽下标。
    pub fn add_sell_stock_unit(
        &mut self,
        owner: i32,
        unit_id: u32,
        current: i32,
        max: i32,
        defaults: SellStockDefaults,
    ) -> Option<usize> {
        if !self.sell_abilities.contains_key(&owner) {
            return None;
        }
        let stock = self.sell_stocks.entry(owner).or_default();
        Some(stock.add_unit_to_stock(unit_id, current, max, defaults))
    }

    /// 登记某出售单位类型的单位库存默认值（宿主 `UnitBalance.slk` 列供给）。
    pub fn set_unit_stock_default(&mut self, unit_id: u32, defaults: SellStockDefaults) {
        self.unit_stock_defaults.insert(unit_id, defaults);
    }

    /// 已登记的出售单位类型库存默认值。
    pub fn unit_stock_default(&self, unit_id: u32) -> Option<SellStockDefaults> {
        self.unit_stock_defaults.get(&unit_id).copied()
    }

    /// `FUN_6f3e80e0` 产品调用（售卖方库存存在才执行；查无槽无动作）。
    pub(crate) fn post_sale_sell_stock(&mut self, owner: i32, unit_id: u32, known: bool) -> bool {
        let Some(stock) = self.sell_stocks.get_mut(&owner) else {
            return false;
        };
        stock.post_sale(unit_id, known)
    }

    /// `[player+0x258]` 计数读面（承载键=玩家槽）。
    pub fn player_counter_600(&self, slot: i32) -> i32 {
        self.player_counters_600.get(&slot).copied().unwrap_or(0)
    }

    /// 玩家资源扣款站（引擎原语 `FUN_6f23db10`/`FUN_6f23db50` 隐式玩家寻址
    /// 未逐；产品承载=值表写，×10 存储约定=E-0245 §6〔`FUN_6f1cbea0` 对
    /// state∈{1,2} ×10 钳 10⁷〕——扣款按同约定换算，可观察量=
    /// GetPlayerState 差=单价）。金 state=1、木 state=2；量非正不动。
    pub(crate) fn charge_player(&mut self, slot: i32, prices: &PurchasePrices) {
        for (state, amount) in [(1i32, prices.gold), (2, prices.lumber)] {
            if amount <= 0 {
                continue;
            }
            let scaled = amount.wrapping_mul(10);
            let cur = self.player_states.get(&(slot, state)).copied().unwrap_or(0);
            self.player_states
                .insert((slot, state), cur.wrapping_sub(scaled));
        }
    }
}

impl TickExecDomain {
    /// 售卖单位购买执行（事件核 `FUN_6f407f90` 站序产品承载；证据契约与
    /// 显式载体边界见模块头）。
    ///
    /// 售表扫描 miss/族门/买家空/门拒＝早退返拒（零产出零扣款零发射——
    /// 引擎返 0 面）；产出失败＝返 [`PurchaseOutcome::ProductionFailed`]；
    /// 完成路径：产出（世界成型漏斗单承载）→扣款→落地→距离门/尾站/计数/
    /// PostSale 登记站→GetBuyer→发射 0x8030d（fire 窗口：源槽=售出单位、
    /// 事件泵 GetSellingUnit=售卖方〔未决⑦供给形〕、槽 3=Undetermined——
    /// E-0263 激发核压槽 3 形状在档、值面未钉）→逐触发器
    /// [`Self::fire_trigger`]→窗口收口清。
    pub fn execute_purchase(
        &mut self,
        program: &CompiledProgram<'_>,
        request: &PurchaseRequest,
    ) -> PurchaseReport {
        // 请求入边（事件核入口＝引擎订单到达能力实例；拒绝细目在报告）。
        self.core.journal_push(TriggerJournalOp::PurchaseRequested {
            seller: request.seller,
            buyer_slot: request.buyer_slot,
            unit_id: request.unit_id,
        });
        let rejected = |outcome, slot: Option<usize>| PurchaseReport {
            outcome,
            sold: 0,
            slot,
            gate_code: request.sell_gate_code,
            charged: None,
            stations: Vec::new(),
            emission: None,
        };
        let Some(ability) = self.core.sell_abilities.get(&request.seller) else {
            return rejected(
                PurchaseOutcome::Rejected(PurchaseRejection::SellTableMiss),
                None,
            );
        };
        // E-0256 0x6f407f90 先按 uint 过滤保留事件，再查族门，最后扫描售表。
        // 基类透传不属于本购买域，不报告命中槽。
        let order = request.unit_id as u32;
        if order < 0xc || order == 0xd01c1 || !request.family_gate_ok {
            return rejected(
                PurchaseOutcome::Rejected(PurchaseRejection::FamilyGate),
                None,
            );
        }
        let Some(slot) = ability.find_slot(request.unit_id) else {
            return rejected(
                PurchaseOutcome::Rejected(PurchaseRejection::SellTableMiss),
                None,
            );
        };
        // 买家代理解析（[evt+0xc]→FUN_6f35e390；空=返 0）。
        let Some(buyer_slot) = request.buyer_slot else {
            return rejected(
                PurchaseOutcome::Rejected(PurchaseRejection::BuyerUnresolved),
                Some(slot),
            );
        };
        // vt+0x300 门（0=放行）。
        if request.sell_gate_code != 0 {
            return rejected(
                PurchaseOutcome::Rejected(PurchaseRejection::SellGate),
                Some(slot),
            );
        }
        // vt+0x310 门（≠0=放行）。
        if !request.train_gate_pass {
            return rejected(
                PurchaseOutcome::Rejected(PurchaseRejection::TrainGate),
                Some(slot),
            );
        }
        // 产出失败支（FUN_6f650cb0→0：FUN_6f3589e0(0)、返 1 不扣款无事件）。
        if request.production_blocked {
            return rejected(PurchaseOutcome::ProductionFailed, Some(slot));
        }
        // 产出（世界成型漏斗：FUN_6f650cb0+FUN_6f65a140 单承载）。
        let Some(at) = self.core.unit_position(request.seller) else {
            return rejected(
                PurchaseOutcome::Rejected(PurchaseRejection::SellerUnpositioned),
                Some(slot),
            );
        };
        let sold = self.core.create_unit_world(
            Some(buyer_slot),
            request.unit_id,
            at[0],
            at[1],
            request.face,
        );
        self.core.mark_creation_station(sold);
        let mut stations = vec![PurchaseStation::SellTableHit(slot)];
        // 取价站（显式单价；第三资源无产品面＝随退款站记原值不扣）。
        stations.push(PurchaseStation::PricesFetched(
            request.prices.gold,
            request.prices.lumber,
        ));
        // 退款三连（先金后木＋第三；第三无承载面＝站记原值）。
        self.core.charge_player(buyer_slot, &request.prices);
        stations.push(PurchaseStation::Refunded(
            request.prices.gold,
            request.prices.lumber,
            0,
        ));
        // 落地（产出已带世界成型；句柄=售出单位）。
        stations.push(PurchaseStation::Landed(sold));
        // CUnit 初始化尾段以当前位置重新写 provider，开启通知（6f66d950）。
        self.notify_initial_region_position(program, sold);
        // 距离门站（登记形：单位臂选择子/实参角色未转录——不执行不猜）。
        stations.push(PurchaseStation::DistanceGateRecorded);
        // 落地非 0 支（产品漏斗不可失败；引擎 land==0 时跳过本支）。
        stations.push(PurchaseStation::TailHelperRecorded);
        *self.core.player_counters_600.entry(buyer_slot).or_insert(0) += 1;
        stations.push(PurchaseStation::PlayerCounter600Bumped);
        // 单位侧 PostSale 站（FUN_6f3e80e0：完成路径已过族门+落地非 0，
        // known id 谓词成立；查无槽/空库=无动作）。
        self.core.post_sale_sell_stock(request.seller, order, true);
        stations.push(PurchaseStation::PostSaleRecorded);
        // 发射站（GetBuyer 显式载体；发射照发——dump 无条件调用）。
        let buyer = request.buyer_resolved.unwrap_or(0);
        stations.push(PurchaseStation::EmitSellUnit(sold, buyer));
        self.core
            .journal_push(TriggerJournalOp::SellUnitEmitted { unit: sold, buyer });
        let emission =
            self.emit_sell_unit(program, sold, buyer, request.seller, request.source_valid);
        PurchaseReport {
            outcome: PurchaseOutcome::Completed,
            sold,
            slot: Some(slot),
            gate_code: request.sell_gate_code,
            charged: Some(request.prices),
            stations,
            emission: Some(emission),
        }
    }

    /// 售卖事件发射（单键 0x8030d；镜像 [`TickExecDomain::emit_item_event`]
    /// 帧：在册门→`SellUnitFireCore`→fire 窗口〔源槽=售出单位、键、事件泵
    /// GetSellingUnit=售卖方、槽 3=Undetermined〕→逐触发器分发站→窗口收口
    /// 清）。发射体 `FUN_6f65f1a0` 双键面未证＝单键承载（键常量注记）。
    ///
    /// **去重沿守面**：`TriggerRegisterPlayerUnitEvent` 注册行在产品不绑
    /// whichPlayer（`native/timers.rs` 通用臂只给区域族与 PlayerEvent 三族
    /// 装绑定——E-0328 第三刀注记沿守面）；引擎分发按行玩家过滤，DotA 一
    /// 触发器×16 玩家行恰一行命中＝一触发器点火一次。产品行过滤未建模＝
    /// 同键同触发器去重（首见序）承载（先例 `dota_buy_hero` 车道 fire_sell
    /// 同法）；同触发器同键同玩家双注册的引擎多重点火面未建模（沿守界，
    /// `rows` 字段保留去重前行数观测）。
    pub fn emit_sell_unit(
        &mut self,
        program: &CompiledProgram<'_>,
        unit: i32,
        buyer: i32,
        seller: i32,
        source_valid: bool,
    ) -> SellEmissionReport {
        let key = trigger_events::KEY_PLAYER_UNIT_SELL;
        let rows = self.core.registry.registered_for(key);
        let mut seen = std::collections::BTreeSet::new();
        let targets: Vec<i32> = rows.iter().copied().filter(|t| seen.insert(*t)).collect();
        let report = if targets.is_empty() {
            SellKeyReport {
                key,
                gate_short_circuit: true,
                source_valid,
                rows: rows.len(),
                dispatched: Vec::new(),
                action_runs: Vec::new(),
            }
        } else {
            self.core.journal_push(TriggerJournalOp::SellUnitFireCore {
                key,
                source: unit,
                source_valid,
            });
            // fire 窗口：槽 3 形状在档〔E-0263 激发核压 this〕值面未钉＝
            // Undetermined（C12 红线：来源未定禁静默 0）。
            let saved_slot3 = self.core.ctx_slot3;
            self.core.ctx_slot3 = CtxSlot3::Undetermined;
            self.core.ctx_event_source = Some(unit);
            self.core.ctx_event_key = Some(key);
            // 事件泵显式槽（GetSellingUnit 读回源＝未决⑦供给形；先例
            // `dota_buy_hero` 车道 fire_sell）。窗口收口清。
            self.core
                .unit_attrs_mut()
                .set_event_slot("GetSellingUnit", seller);
            let mut dispatched = Vec::new();
            let mut action_runs = Vec::new();
            for trigger in targets {
                let (outcome, runs) = self.fire_trigger(program, trigger, key, source_valid);
                action_runs.extend(runs);
                dispatched.push((trigger, outcome));
            }
            self.core.ctx_slot3 = saved_slot3;
            self.core.ctx_event_source = None;
            self.core.ctx_event_key = None;
            self.core.unit_attrs_mut().clear_event_pump();
            SellKeyReport {
                key,
                gate_short_circuit: false,
                source_valid,
                rows: rows.len(),
                dispatched,
                action_runs,
            }
        };
        SellEmissionReport {
            unit,
            buyer,
            key: report,
        }
    }
}

#[cfg(test)]
mod affordability_gate_tests {
    use super::*;

    #[test]
    fn gold_short_is_code_8_and_checked_first() {
        let prices = PurchasePrices {
            gold: 250,
            lumber: 10,
        };
        assert_eq!(
            affordability_sell_gate(249, 0, &prices),
            SELL_GATE_GOLD_INSUFFICIENT
        );
        assert_eq!(affordability_sell_gate(0, 0, &prices), 8);
    }

    #[test]
    fn lumber_short_with_gold_enough_is_code_9() {
        let prices = PurchasePrices {
            gold: 250,
            lumber: 10,
        };
        assert_eq!(
            affordability_sell_gate(250, 9, &prices),
            SELL_GATE_LUMBER_INSUFFICIENT
        );
        assert_eq!(affordability_sell_gate(10_000, 0, &prices), 9);
    }

    #[test]
    fn affordable_is_zero() {
        let prices = PurchasePrices {
            gold: 250,
            lumber: 10,
        };
        assert_eq!(affordability_sell_gate(250, 10, &prices), 0);
        assert_eq!(affordability_sell_gate(400, 50, &prices), 0);
        let free = PurchasePrices { gold: 0, lumber: 0 };
        assert_eq!(affordability_sell_gate(0, 0, &free), 0);
    }
}
