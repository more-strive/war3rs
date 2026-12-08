//! fdf 帧名工厂注册/查找/实例化链＋资源栏矩形缺省面（E-0333 增补
//! （HUD-EV7）落码契约 G3 消费；HUD-W8 纯消费写码窗，2026-12-08；零 REA
//! job、零 War3.exe 启动/attach、零运行期探针）。
//!
//! 档位＝**站钉转录档**（static 摘要 §6 全站＋双表形检 20/19；全 39 条目
//! 名册＝E-0165 在档旧统读，本窗精化两表结构）。
//! 验收＝`tests/battle_hud_e0333h.rs`（e0333h 摘要 §6 逐站解析钉＋查找/
//! 缺省矩形向量）。
//!
//! - **双哈希映射注册**（CGameUI ctor [`CGAMEUI_CTOR_VA`] 内站序）：站
//!   [`REG1_SITE`] `mov ecx,0x6fb69720`（[`TABLE1`] 菜单对话框族 0x14 条）
//!   →[`REG1_BODY_VA`]（映射 [`MAP1_VA`]）；站 [`REG2_SITE`]
//!   `mov ecx,0x6fb69810`（[`TABLE2`] 对局 UI 族 0x13 条）→[`REG2_BODY_VA`]
//!   （映射 [`MAP2_VA`]）；注册体内映射站 [`REG_INTERNAL_SITES`]；映射查/
//!   插 [`MAP_QUERY_VA`]/[`MAP_INSERT_VA`]（node+0x18=工厂 fn/node+0x1c=0）。
//! - **条目布局**＝`{名@+0, 工厂fn@+4, 0@+8}×12B`（**相位锚定**＝从注册
//!   表基起步进读——坑实录①：任意偏移直读必错位）。
//! - **查找器**＝[`FINDER1_VA`]/[`FINDER2_VA`]（22 条各）：命中返
//!   `[node+0x18]` 工厂 fn、出参 `[node+0x1c]`=0；miss→缺省表①
//!   `[type*4+DEFAULT_TABLE_FINDER1_VA]`（**非全零**＝H6/K18 修）／缺省
//!   表② `[type*4+DEFAULT_TABLE_VA]`（21 型统一两步装载体＝
//!   [`DEFAULT_LOADER_CTORS`]；全 21 体零锚零尺寸原语＝无锚语义负结论，
//!   H6 承载）。
//! - **实例化**＝[`INSTANTIATE_VA`]（64 条）：查名→`call eax` 工厂派发
//!   （0x6f09079c）→[`INST_HELPER1_VA`]/[`INST_HELPER2_VA`]→`[vt+0xdc]`
//!   （slot55）初装（0x6f0907c3）、失败 `[vt+0xd8]`(1)。
//! - **工厂**＝[`RESOURCE_BAR_FACTORY_VA`]（42 条）：`push 0x53/0x164`→
//!   Storm!401 [`STORM_ALLOC_401_VA`]（file [`RESOURCE_BAR_FILE`]）→
//!   [`RESOURCE_BAR_CTOR_VA`] ctor→ret。
//! - **屏上锚＝负结论三通道**（无代码锚站定谳）：①ResourceBar.fdf 全文
//!   （[`RESOURCE_BAR_FDF_SHA16`]）帧级无 Anchor（全文 Anchor 恰
//!   [`FDF_ANCHOR_TOTAL`] 全在子 Texture/String 模板）②实例化链零锚原语
//!   调用③锚原语 [`ANCHOR_PRIMITIVE_VA`] 全镜像 347 站/146 宿主普查＝栏
//!   体本体带零锚站。
//! - **栏体矩形缺省面**＝根容器原点 (0,0)＋fdf 宽高
//!   （[`FDF_RESOURCE_BAR_W`]×[`FDF_RESOURCE_BAR_H`]）；CFrame 基 ctor
//!   [`CFRAME_BASE_CTOR_VA`] 几何域零初始化（[+0xa0..+0xb4]=0）。顶中居中
//!   视觉的机制面＝装载体外（H6 负结论定谳收窄）；产品宿主矩形＝显式输入
//!   维持（R142 口径，消费接口不变）。
//!
//! **旧统读精化注记**＝`hudframes::REGISTRY`（`0x6fb69720..0x6fb698f4`
//! stride 0xc×39）＝[`TABLE1`]（20 条）＋[`TABLE2`]（19 条）**连续承载**
//! （0x6fb69720+20×12=0x6fb69810）——E-0165 单表统读与两表注册并存不互
//! 斥，本模块为精化面。

use crate::hudframes;

// ─────────────────────────
// 注册站（e0333h 摘要 §6 站钉）
// ─────────────────────────

/// CGameUI ctor（1461 条；vt [`CGAMEUI_VT`]、`[0x6fbe6350]=this` 站
/// [`CGAMEUI_THIS_SITE`]）。
pub const CGAMEUI_CTOR_VA: u32 = 0x6f34_9fa0;
pub const CGAMEUI_VT: u32 = 0x6f98_c3ec;
pub const CGAMEUI_THIS_SITE: u32 = 0x6f34_a304;
/// CGameUI this 全局。
pub const CGAMEUI_GLOBAL_VA: u32 = 0x6fbe_6350;
/// 工厂注册①/②站（ctor 内）。
pub const REG1_SITE: u32 = 0x6f34_a2f5;
pub const REG2_SITE: u32 = 0x6f34_a314;
/// 注册体（表基→映射填充）。
pub const REG1_BODY_VA: u32 = 0x6f09_0bd0;
pub const REG2_BODY_VA: u32 = 0x6f09_0c90;
/// 注册体内映射站（map1/map2 imm32）。
pub const REG_INTERNAL_SITES: [(u32, u32); 2] =
    [(0x6f09_0c02, 0x6fbb_9d24), (0x6f09_0cc2, 0x6fbb_9d4c)];
/// 映射查/插原语（node+0x18=工厂 fn/node+0x1c=0）。
pub const MAP_QUERY_VA: u32 = 0x6f09_2050;
pub const MAP_INSERT_VA: u32 = 0x6f09_1800;
/// 工厂 fn 节点域／零出参域。
pub const NODE_FN_OFF: usize = 0x18;
pub const NODE_ZERO_OFF: usize = 0x1c;

// ─────────────────────────
// 双表结构（相位锚定＝表基起步进读）
// ─────────────────────────

/// 工厂表条目步长（`{名, fn, 0}×12B`）。
pub const ENTRY_STRIDE: usize = 0xc;

/// 工厂表（静态 .rdata 面＋运行期映射）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FactoryTable {
    /// 表基（注册站 imm32；条目相位锚）。
    pub base: u32,
    /// 条目数。
    pub len: usize,
    /// 运行期哈希映射。
    pub map: u32,
    /// 注册体。
    pub register_body: u32,
    /// 族名。
    pub label: &'static str,
}

/// 表1＝菜单对话框族（20 条；AllianceSlot..ScriptDialog）。
pub const TABLE1: FactoryTable = FactoryTable {
    base: 0x6fb6_9720,
    len: 20,
    map: 0x6fbb_9d24,
    register_body: REG1_BODY_VA,
    label: "菜单对话框族",
};

/// 表2＝对局 UI 族（19 条；ConsoleUI/UpperButtonBarFrame/ResourceBarFrame/
/// SimpleInfoPanel* 12 族/SimpleHeroLevelBar..SimpleReplayPanel）。
pub const TABLE2: FactoryTable = FactoryTable {
    base: 0x6fb6_9810,
    len: 19,
    map: 0x6fbb_9d4c,
    register_body: REG2_BODY_VA,
    label: "对局 UI 族",
};

/// 双表（注册站序）。
pub const TABLES: [FactoryTable; 2] = [TABLE1, TABLE2];

/// 已钉条目（名/名串 VA/工厂 fn/条目站点）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TableEntry {
    pub name: &'static str,
    pub name_va: u32,
    pub factory: u32,
    pub site: u32,
}

/// 表2[02]＝`'ResourceBarFrame'→FUN_6f348db0`（@0x6fb69828）。
pub const RESOURCE_BAR_ENTRY: TableEntry = TableEntry {
    name: "ResourceBarFrame",
    name_va: 0x6f98_b658,
    factory: 0x6f34_8db0,
    site: 0x6fb6_9828,
};

/// 表2[01]＝`'UpperButtonBarFrame'→FUN_6f348090`（@0x6fb69820）。
pub const UPPER_BUTTON_BAR_ENTRY: TableEntry = TableEntry {
    name: "UpperButtonBarFrame",
    name_va: 0x6f98_b644,
    factory: 0x6f34_8090,
    site: 0x6fb6_9820,
};

/// 双表形检（摘要 §6：表1 20/20、表2 19/19＝{名(.rdata), fn(.text), 0}）。
pub const TABLE_SHAPE_CHECK: [(usize, usize); 2] = [(TABLE1.len, 20), (TABLE2.len, 19)];

/// 缺省表①（finder① miss 支读站 `[esi*4+0x6fb66230]`；**非全零**＝H6/K18
/// 修——EV7「空表实测」读法修，已钉条目见
/// [`FINDER1_DEFAULT_TABLE_NONZERO`]）；缺省表②
/// `[type*4+0x6fb66248]`＝21 型统一两步装载体（身份逐型＝
/// [`DEFAULT_LOADER_CTORS`]）。
pub const DEFAULT_TABLE_FINDER1_VA: u32 = 0x6fb6_6230;
pub const DEFAULT_TABLE_VA: u32 = 0x6fb6_6248;
pub const DEFAULT_TABLE_TYPES: usize = 21;

// ─────────────────────────
// 查找/实例化链
// ─────────────────────────

/// 查找器（22 条各；map1/map2 顺序查名）。
pub const FINDER1_VA: u32 = 0x6f09_0e30;
pub const FINDER2_VA: u32 = 0x6f09_0e90;
/// 实例化体（64 条）。
pub const INSTANTIATE_VA: u32 = 0x6f09_0750;
/// 实例化工厂派发站（`call eax`）。
pub const INST_CALL_SITE: u32 = 0x6f09_079c;
/// 实例化助手两体。
pub const INST_HELPER1_VA: u32 = 0x6f09_5a50;
pub const INST_HELPER2_VA: u32 = 0x6f09_1430;
/// 初装虚槽（slot55＝`[vt+0xdc]`）站／失败虚槽（`[vt+0xd8]`(1)）。
pub const INST_INSTALL_VT_OFF: usize = 0xdc;
pub const INST_INSTALL_SITE: u32 = 0x6f09_07c3;
pub const INST_FAILURE_VT_OFF: usize = 0xd8;

/// 查找模型（表序扫描表1→表2；`entries`＝宿主供给的已装订条目册——引擎
/// 读 .rdata，产品＝显式输入域）。命中返工厂 fn；miss ⇒ `None`（缺省表
/// 支＝装载体身份逐型沿留，产品不产值）。
pub fn find_factory(name: &str, entries: &[TableEntry]) -> Option<u32> {
    // 表序＝TABLE1→TABLE2；产品条目册按 (site) 升序承载两表连续布局。
    let mut ordered: Vec<&TableEntry> = entries.iter().collect();
    ordered.sort_by_key(|e| e.site);
    ordered.iter().find(|e| e.name == name).map(|e| e.factory)
}

/// 实例化链站序模型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InstantiateLog {
    /// `call eax` 工厂派发（0x6f09079c）。
    pub factory_called: bool,
    /// `[vt+0xdc]` slot55 初装站（0x6f0907c3）。
    pub slot55_installed: bool,
    /// 失败支 `[vt+0xd8](1)`（初装败）。
    pub failure_slot_d8: bool,
}

/// 实例化（查名命中→工厂派发→初装/失败；`factory`＝查找产物）。
pub fn instantiate(factory: Option<u32>, install_ok: bool) -> InstantiateLog {
    match factory {
        Some(_) if install_ok => InstantiateLog {
            factory_called: true,
            slot55_installed: true,
            failure_slot_d8: false,
        },
        Some(_) => InstantiateLog {
            factory_called: true,
            slot55_installed: false,
            failure_slot_d8: true,
        },
        None => InstantiateLog {
            factory_called: false,
            slot55_installed: false,
            failure_slot_d8: false,
        },
    }
}

// ─────────────────────────
// 资源栏工厂与缺省矩形面
// ─────────────────────────

/// 资源栏工厂（42 条）：`push 0x53/0x164`→Storm!401→ctor→ret。
pub const RESOURCE_BAR_FACTORY_VA: u32 = 0x6f34_8db0;
/// 工厂分配行号/字节数（`push 0x53`／`push 0x164`）。
pub const RESOURCE_BAR_ALLOC_LINE: u32 = 0x53;
pub const RESOURCE_BAR_ALLOC_SIZE: u32 = 0x164;
/// Storm!401 分配原语。
pub const STORM_ALLOC_401_VA: u32 = 0x6f12_0628;
/// 分配文件串。
pub const RESOURCE_BAR_FILE: &str = "ui/CResourceBar.h";
/// CResourceBar ctor。
pub const RESOURCE_BAR_CTOR_VA: u32 = 0x6f38_3c30;

/// ResourceBar.fdf 全文 sha16（1584B；语料档直读锚）。
pub const RESOURCE_BAR_FDF_SHA16: &str = "88a62703a9a8a023";
/// fdf 帧 Anchor 总数（全文恰 8＝全在子 Texture/String 模板内）。
pub const FDF_ANCHOR_TOTAL: usize = 8;
/// 锚原语（E-0140①/E-0222③ 域；347 站/146 宿主普查＝栏体零锚站）。
pub const ANCHOR_PRIMITIVE_VA: u32 = 0x6f0b_d8a0;
pub const ANCHOR_SITE_TOTAL: usize = 347;
pub const ANCHOR_HOST_TOTAL: usize = 146;

/// CFrame 基 ctor（84 条；几何域零初始化 [+0xa0..+0xb4]=0）。
pub const CFRAME_BASE_CTOR_VA: u32 = 0x6f0b_8c00;
/// 几何域零初始化区间（起含止不含）。
pub const GEOM_ZERO_RANGE: (usize, usize) = (0xa0, 0xb4);

/// 栏体 fdf 宽/高（声明段钉；无 Anchor＝EV6 §10 首段检查→全文复核）。
pub const FDF_RESOURCE_BAR_W: f32 = 0.338_281_25;
pub const FDF_RESOURCE_BAR_H: f32 = 0.021_8;

/// 栏体矩形缺省面＝根容器原点 (0,0)＋fdf 宽高（`(x, y, w, h)`）。
///
/// 屏上锚＝负结论三通道定谳（无代码锚站）；顶中居中机制面＝装载体外
/// （父挂接/走查域）＝H6 负结论定谳收窄（[`DEFAULT_LOADER_NO_ANCHOR_NOTE`]）；
/// 产品宿主矩形＝显式输入维持（R142 口径，消费接口不变）。
pub fn resource_bar_default_rect() -> (f32, f32, f32, f32) {
    (0.0, 0.0, FDF_RESOURCE_BAR_W, FDF_RESOURCE_BAR_H)
}

// ─────────────────────────
// 缺省装载体负结论（H6＝HUD-EV8 ⑤定谳；e0333i 摘要 §5 站钉）
// ─────────────────────────

/// finder① 缺省表（0x6fb66230）非全零已钉条目（K18 修承载；EV7 原文归
/// 归属窗裁决；[06]/[07] 与装载体 [00]/[01] 同目）。
pub const FINDER1_DEFAULT_TABLE_NONZERO: [(usize, u32); 6] = [
    (1, 0x6f0a_1760),
    (3, 0x6f08_e670),
    (4, 0x6f08_ecb0),
    (5, 0x6f08_ed40),
    (6, 0x6f08_edd0),
    (7, 0x6f08_e700),
];

/// 装载体 21 条目地址表（全 .text；finder① 表 [06]/[07] 与本表
/// [00]/[01] 同目）。
pub const DEFAULT_LOADER_ENTRIES: [u32; DEFAULT_TABLE_TYPES] = [
    0x6f08_edd0,
    0x6f08_e700,
    0x6f08_e790,
    0x6f08_e7a0,
    0x6f08_e830,
    0x6f08_e8c0,
    0x6f08_e950,
    0x6f08_e9e0,
    0x6f08_ea70,
    0x6f08_eb00,
    0x6f08_eb90,
    0x6f08_ec20,
    0x6f08_ee70,
    0x6f08_ede0,
    0x6f08_ef00,
    0x6f08_ef90,
    0x6f08_f020,
    0x6f08_f0b0,
    0x6f08_f140,
    0x6f08_f1d0,
    0x6f08_f260,
];

/// 装载体 21 条目→ctor 表（19 枚 ctor；[00]=[13] 共用 0x6f0a3de0、
/// [02]=[03] 共用 0x6f0ac180；统一两步形＝Storm!401
/// （[`STORM_ALLOC_401_VA`]）分配＋单 ctor）。
pub const DEFAULT_LOADER_CTORS: [u32; DEFAULT_TABLE_TYPES] = [
    0x6f0a_3de0,
    0x6f0a_4700,
    0x6f0a_c180,
    0x6f0a_c180,
    0x6f0a_e290,
    0x6f0a_ae90,
    0x6f0a_3c20,
    0x6f0a_b630,
    0x6f0b_12e0,
    0x6f0a_c870,
    0x6f0a_cdf0,
    0x6f0a_a500,
    0x6f0a_66a0,
    0x6f0a_3de0,
    0x6f0a_bdc0,
    0x6f0b_2dc0,
    0x6f0b_37d0,
    0x6f0b_4350,
    0x6f0b_56e0,
    0x6f0b_24e0,
    0x6f0b_6a00,
];

/// entry[0] 本体＝4 条 thunk（jmp 站 0x6f08edd4→0x6f0a9560）。
pub const DEFAULT_LOADER_ENTRY0_JMP_SITE: u32 = 0x6f08_edd4;
pub const DEFAULT_LOADER_ENTRY0_TARGET: u32 = 0x6f0a_9560;
/// 全 21 体零锚原语（[`ANCHOR_PRIMITIVE_VA`]）零尺寸原语两址＝负结论
/// 载荷（全 21 体零调用＝实测 []）。
pub const SIZE_PRIMITIVE_VAS: [u32; 2] = [0x6f0b_d7c0, 0x6f0b_d960];

/// H6 负结论注记：缺省装载体无锚语义；无 Anchor 帧缺省矩形＝原点(0,0)＋
/// 声明宽高（EV7 承载维持）；「顶中居中」机制面＝装载体外（父挂接/走查
/// 域）＝沿留收窄。finder② miss 路＝`return PTR_FUN_6fb66248[edx]`（界
/// 检查站＝调用方域沿留）。
pub const DEFAULT_LOADER_NO_ANCHOR_NOTE: &str = "缺省装载体 0x6fb66248 全 21 体零锚原语（FUN_6f0bd8a0）零尺寸原语（FUN_6f0bd7c0/FUN_6f0bd960）＝无锚语义（负结论）；无 Anchor 帧缺省矩形＝原点+声明宽高；「顶中居中」机制面＝装载体外（父挂接/走查域）＝沿留";

/// 旧统读（E-0165 单表 39 项）＝两表连续承载的对位断言输入。
pub const LEGACY_REGISTRY_BASE: u32 = hudframes::REGISTRY_BASE;
/// 精化恒等：表1 基＋表1 条数×步长＝表2 基（连续布局）。
pub fn tables_contiguous() -> bool {
    TABLE1.base + (TABLE1.len as u32) * ENTRY_STRIDE as u32 == TABLE2.base
}
