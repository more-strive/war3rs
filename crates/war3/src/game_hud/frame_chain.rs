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
//!   [`CFRAME_BASE_CTOR_VA`] 几何域零初始化（[+0xa0..+0xb4]=0）。屏上锚机
//!   制域＝**EV10（C-EV10-5）定谳闭合**：「顶中居中」假设证否——栏体屏
//!   上锚＝右上角钉定（[`RESOURCE_BAR_ANCHOR_SITE`]＝CGameUI ctor 父域代
//!   码施加；负结论三通道〔装载体/栏体带零锚站〕维持）；产品宿主矩形＝
//!   显式输入维持（R142 口径，消费接口不变），锚算式＝[`anchor_point`]
//!   供给面（文件尾 C-EV10-5 段）。
//!
//! **旧统读精化注记**＝`hudframes::REGISTRY`（`0x6fb69720..0x6fb698f4`
//! stride 0xc×39）＝[`TABLE1`]（20 条）＋[`TABLE2`]（19 条）**连续承载**
//! （0x6fb69720+20×12=0x6fb69810）——E-0165 单表统读与两表注册并存不互
//! 斥，本模块为精化面。
//!
//! **I4（HUD-EV9 ①③）登记面（零行为改动）**＝`Data.h` `0x8fc` 类完整
//! 身份＝`CUnitDatabase`（[`UNIT_DB_ALLOC_VA`] 段：分配/ctor/vt RTTI/
//! 全局槽/四张单位 SLK 表）＋`FUN_6f0faac0` 六通道静态孤儿/死码定谳
//! （[`DEAD_GETTER_BODY`]）＋K18① 裁决登记（[`K18_ADJUDICATION_NOTE`]；
//! 产品承载 [`FINDER1_DEFAULT_TABLE_NONZERO`]，EV9 已裁决成立）。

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
/// 缺省面＝装载体无锚语义（H6 负结论定谳维持，[`DEFAULT_LOADER_NO_ANCHOR_NOTE`]）；
/// **屏上锚＝EV10（C-EV10-5）定谳**：「顶中居中」假设证否——栏体屏上锚
/// ＝**右上角钉定**（CGameUI ctor 站 [`RESOURCE_BAR_ANCHOR_SITE`] 锚
/// 2(上右)↔CGameUI+0xb4 锚 2(上右) 偏移 (0,0) 立即布局，由父域 ctor 代
/// 码施加）；产品宿主矩形＝显式输入维持（R142 口径，消费接口不变），锚
/// 算式承载升级＝[`anchor_point`] 供给面（文件尾 C-EV10-5 段）。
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
/// 声明宽高（EV7 承载维持）；「顶中居中」机制域＝EV10 定谳闭合——屏上
/// 锚＝**右上角钉定**（CGameUI ctor 父域代码施加，[`RESOURCE_BAR_ANCHOR_SITE`]），
/// 「顶中」假设证否。finder② miss 路＝`return PTR_FUN_6fb66248[edx]`（界
/// 检查站＝调用方域沿留）。
pub const DEFAULT_LOADER_NO_ANCHOR_NOTE: &str = "缺省装载体 0x6fb66248 全 21 体零锚原语（FUN_6f0bd8a0）零尺寸原语（FUN_6f0bd7c0/FUN_6f0bd960）＝无锚语义（负结论）；无 Anchor 帧缺省矩形＝原点+声明宽高；屏上锚机制域＝EV10 定谳闭合：右上角钉定（CGameUI ctor 0x6f34ac85 锚2↔锚2 立即布局），「顶中」假设证否";

/// 旧统读（E-0165 单表 39 项）＝两表连续承载的对位断言输入。
pub const LEGACY_REGISTRY_BASE: u32 = hudframes::REGISTRY_BASE;
/// 精化恒等：表1 基＋表1 条数×步长＝表2 基（连续布局）。
pub fn tables_contiguous() -> bool {
    TABLE1.base + (TABLE1.len as u32) * ENTRY_STRIDE as u32 == TABLE2.base
}

// ─────────────────────────
// I4 登记面（HUD-EV9 ①③；零行为改动；e0333j 摘要 §1/§3/§9 站钉）
// ─────────────────────────

/// `Data.h` `0x8fc` 类分配体（源串 [`UNIT_DB_SOURCE_VA`]＝
/// `…\ui\../Data.h`；分配大小 `0x8fc` 站 0x6f66b880）。
pub const UNIT_DB_ALLOC_VA: u32 = 0x6f66_b840;
/// 分配大小。
pub const UNIT_DB_ALLOC_SIZE: u32 = 0x8fc;
/// 分配大小站／分配源串 VA（S3.1 像内读数＝`d:\buildserver\3\work-git\
/// warcraft3-repository\war3\source\ui\../Data.h`）。
pub const UNIT_DB_ALLOC_SIZE_SITE: u32 = 0x6f66_b880;
pub const UNIT_DB_SOURCE_VA: u32 = 0x6f96_6118;
/// ctor 调用站与 ctor 体。
pub const UNIT_DB_CTOR_SITE: u32 = 0x6f66_b89f;
pub const UNIT_DB_CTOR_VA: u32 = 0x6f68_2b00;
/// ctor 虚表写站与虚表（RTTI `.?AVCUnitDatabase@@`＝S3.6 定名）。
pub const UNIT_DB_VT_WRITE_SITE: u32 = 0x6f68_2b15;
pub const UNIT_DB_VT: u32 = 0x6fa4_dcfc;
pub const UNIT_DB_RTTI: &str = ".?AVCUnitDatabase@@";
/// 全局实例槽写站与槽址。
pub const UNIT_DB_GLOBAL_SITE: u32 = 0x6f66_b8c4;
pub const UNIT_DB_GLOBAL_VA: u32 = 0x6fbe_c280;
/// 紧接装载的四张单位 SLK 表（S3.7 装载串）。
pub const UNIT_DB_SLK_TABLES: [&str; 4] = [
    "units\\UnitBalance",
    "units\\UnitWeapons",
    "units\\UnitAbilities",
    "units\\unitUI",
];

/// `FUN_6f0faac0` 六通道静态孤儿/死码定谳（EV9 ①）：两条体
/// [`DEAD_GETTER_BODY`]（`lea eax,[ecx+0x598]; ret`）；前体
/// `0x6f0faab0` 以 `c3`＋10×`cc` 封口（fallthrough 不可达，S1.2 字节
/// `b84801966f c3+10xCC`）；E8/E9／全镜像 dword／`.reloc` HIGHLOW／
/// `.text` 近基址窗 `[0x6f0fa9c0,0x6f0faac0)` imm32 五通道全零。
pub const DEAD_GETTER_VA: u32 = 0x6f0f_aac0;
pub const DEAD_GETTER_BODY: [&str; 2] = ["lea eax, [ecx + 0x598]", "ret"];
pub const DEAD_GETTER_PROLOGUE_HEX: &str = "b84801966fc3cccccccccccccccccccc";
pub const DEAD_GETTER_NEAR_WINDOW: (u32, u32) = (0x6f0f_a9c0, 0x6f0f_aac0);

/// K18① 裁决登记（EV9 ③在档裁决成立＝零行为改动注记；产品承载＝
/// [`FINDER1_DEFAULT_TABLE_NONZERO`] 六条已钉＋[`DEFAULT_TABLE_FINDER1_VA`]
/// 非全零读法，W9 已落）。EV7 原文归归属窗，本窗不改他档。
pub const K18_ADJUDICATION_NOTE: &str = "K18① 成立（EV9 裁决）：0x6fb66230[0..7] 非全零（6 项非零且 [6][7] 与 0x6fb66248[0][1] 同目）＝FINDER1_DEFAULT_TABLE_NONZERO 产品承载；K18② 见 panel_ctrl::K18_ADJUDICATION_NOTE（255B extent）";

// ─────────────────────────
// C-EV10-5 宿主矩形登记面＝顶右锚定（HUD-EV10 §F 定谳；e0333k 摘要 §6＋emu E5）
// ─────────────────────────
//
// 「顶中居中」假设证否（EV10 §F）：栏体屏上锚＝**右上角钉定**，由父域
// ctor 代码施加（站 [`RESOURCE_BAR_ANCHOR_SITE`]＝锚 2(上右)↔CGameUI+
// 0xb4 锚 2(上右) 偏移 (0,0) 立即布局）——非缺省装载体（EV8⑤ 21 体零锚
// 负结论复验）、非栏体自身（EV7⑥ 三通道负结论复验，栏体带
// [0x6f348000,0x6f349fa0) 零锚站＝S6.54）；EV7⑥/EV8⑤/EV9「父挂接/走查
// 域机制面」沿留就此闭合。产品宿主矩形显式输入域维持（消费接口不变），
// 锚算式承载升级＝[`anchor_point`] 供给面（位级权威＝emu E5.1 52 向量
// 位型对拍在档；x87 臂 80 位和单次舍入＝产品 f32 逐站形沿留显式）。

/// 锚点 X 解析体（FUN_6f0ca6d0 67 条，三臂＋缺省臂；CFramePointRelative
/// vt slot1）。
pub const ANCHOR_X_RESOLVE_VA: u32 = 0x6f0c_a6d0;
/// 锚点 Y 解析体（FUN_6f0ca7d0 67 条同形；vt slot2）。
pub const ANCHOR_Y_RESOLVE_VA: u32 = 0x6f0c_a7d0;
/// 字节索引表（X 列 0x6f0ca7ac=`012012012`／Y 行 0x6f0ca8ac=`000111222`；
/// 跳表三臂各 3 项；S6.19）。
pub const ANCHOR_INDEX_TABLE_X_VA: u32 = 0x6f0c_a7ac;
pub const ANCHOR_INDEX_TABLE_Y_VA: u32 = 0x6f0c_a8ac;
/// X 列／Y 行字节索引表机械值（S6.19 解析载荷）。
pub const ANCHOR_INDEX_X: [u8; 9] = [0, 1, 2, 0, 1, 2, 0, 1, 2];
pub const ANCHOR_INDEX_Y: [u8; 9] = [0, 0, 0, 1, 1, 1, 2, 2, 2];
/// 九点表语义（字节索引表派生＝S6.20；0=上左…8=下右）。
pub const ANCHOR_NAMES: [&str; 9] = [
    "上左", "上中", "上右", "中左", "中中", "中右", "下左", "下中", "下右",
];
/// 中臂系数 0.5 常量 VA（0x6f950d88）。
pub const ANCHOR_MID_COEF_VA: u32 = 0x6f95_0d88;
/// 翻转旗符号掩码 VA（0x6f95a590；翻转非零＝X (c1,c3)→(0,c3−c1)／Y
/// (c0,c2)→(0,c2−c0) 归一，S6.21）。
pub const ANCHOR_FLIP_SIGN_MASK_VA: u32 = 0x6f95_a590;
/// 越界 id 缺省值槽（0x6fbba120；文件镜像读数 0.0＝.data 未初始化区，
/// 运行期初值＝EV10 移交沿留）。
pub const ANCHOR_DEFAULT_VALUE_VA: u32 = 0x6fbb_a120;
/// CFramePoint 类族虚表（S6.13：Relative 0x6f95d470／Absolute 0x6f95d45c／
/// 基类 CFramePoint 0x6f95d448）。
pub const CFRAME_POINT_REL_VT: u32 = 0x6f95_d470;
pub const CFRAME_POINT_ABS_VT: u32 = 0x6f95_d45c;
pub const CFRAME_POINT_BASE_VT: u32 = 0x6f95_d448;
/// CFramePointRelative 虚表四槽（S6.14：dtor／X 解析／Y 解析／取相对帧；
/// 表尾即串 'CFrame'）。
pub const CFRAME_POINT_REL_VT_SLOTS: [u32; 4] = [
    0x6f0c_a580,
    ANCHOR_X_RESOLVE_VA,
    ANCHOR_Y_RESOLVE_VA,
    0x6f0c_a620,
];
/// 锚对象 ctor（FUN_6f0ca670 24 条 ret 8；S6.15：`{vt, +4 相对帧,
/// +8 相对锚点 id, +0xc 第 1 偏移, +0x10 第 2 偏移}`）。
pub const CFRAME_POINT_REL_CTOR_VA: u32 = 0x6f0c_a670;
/// 父挂接原语（FUN_6f0bd750 34 条 ret 8；S6.22：锚 0(上左)↔parent 锚 0＋
/// 锚 8(下右)↔parent 锚 8 偏移 (0,0)＝填满父帧）。
pub const PARENT_ATTACH_VA: u32 = 0x6f0b_d750;
/// 全局布局待处理链（头 0x6fb6641c／计数 0x6fb66420>0 环；S6.23/S6.24）。
pub const LAYOUT_CHAIN_HEAD_VA: u32 = 0x6fb6_641c;
pub const LAYOUT_CHAIN_COUNT_VA: u32 = 0x6fb6_6420;
/// 布防入队体（FUN_6f0bd630 44 条＝帧挂入全局布局待处理链）。
pub const LAYOUT_QUEUE_PUSH_VA: u32 = 0x6f0b_d630;
/// 布局冲刷体（FUN_6f0bd6b0：[`LAYOUT_CHAIN_COUNT_VA`]>0 环→逐帧
/// [`LAYOUT_PER_FRAME_VA`]）。
pub const LAYOUT_FLUSH_VA: u32 = 0x6f0b_d6b0;
/// 逐帧布局体（FUN_6f0bd280 58 条：出链→九锚位环先布局各相对帧（递归）
/// →尾跳帧 vt slot1；S6.25）。
pub const LAYOUT_PER_FRAME_VA: u32 = 0x6f0b_d280;
/// 以名建帧（FUN_6f090a60 18 条：定义表 0x6fbb9cfc 查名→旗 0x8000000 门
/// →FUN_6f0907f0（父实参透传）；S6.26）。
pub const NAMED_CREATE_FRAME_VA: u32 = 0x6f09_0a60;
pub const NAMED_CREATE_DEF_TABLE_VA: u32 = 0x6fbb_9cfc;
/// CGameUI ctor 槽位（S6.28–S6.52）：SimpleConsole +0x428／ResourceBarFrame
/// +0x3cc／UpperButtonBarFrame +0x3d0／CinematicPanel +0x400；自身 CFrame
/// 基 +0xb4。
pub const CGAMEUI_SIMPLE_CONSOLE_OFF: usize = 0x428;
pub const CGAMEUI_RESOURCE_BAR_OFF: usize = 0x3cc;
pub const CGAMEUI_UPPER_BUTTON_BAR_OFF: usize = 0x3d0;
pub const CGAMEUI_CINEMATIC_PANEL_OFF: usize = 0x400;
pub const CGAMEUI_FRAME_BASE_OFF: usize = 0xb4;
/// SimpleConsole 建帧与父挂接站（S6.31/S6.35：FUN_6f090a60(name,0,0)→
/// FUN_6f0bd750(SimpleConsole, CGameUI+0xb4, 1)＝填满 CGameUI 帧；名实参
/// 经 FUN_6f324ad0 解析＝EV6§F 查询壳调用方之一）。
pub const SIMPLE_CONSOLE_CREATE_SITE: u32 = 0x6f34_a87d;
pub const SIMPLE_CONSOLE_NAME_RESOLVE_SITE: u32 = 0x6f34_a874;
pub const SIMPLE_CONSOLE_ATTACH_SITE: u32 = 0x6f34_a8ed;
/// ResourceBarFrame 建帧站（0x6f34ac5f FUN_6f090a60('ResourceBarFrame',
/// SimpleConsole, 0)＝父=[CGameUI+0x428]；S6.36–S6.38）。
pub const RESOURCE_BAR_CREATE_SITE: u32 = 0x6f34_ac5f;
/// **ResourceBarFrame 锚站（0x6f34ac85 FUN_6f0bd8a0＝锚 2(上右)↔CGameUI+
/// 0xb4 锚 2(上右) 偏移 (0,0) 立即布局旗 1；S6.40–S6.47 六栈参逐站＝
/// 「顶中居中」假设证否机械源）**。UpperButtonBarFrame 同 2↔2（S6.48/S6.49
/// 存 [CGameUI+0x3d0]）；CinematicPanel＝FUN_6f0909c0(name, CGameUI, 0,0,0)
/// 存 [CGameUI+0x400]（S6.50–S6.52）。
pub const RESOURCE_BAR_ANCHOR_SITE: u32 = 0x6f34_ac85;
/// CGameUI ctor 锚表 19 站（S6.55/S6.56；接收者 ecx 线性末定义＋六栈参逐
/// 站提取全等＝摘要 S6.56 清单为正身，本表只登站数与父挂接站数）。
pub const CGAMEUI_CTOR_ANCHOR_STATIONS: usize = 19;
pub const CGAMEUI_CTOR_PARENT_ATTACH_STATIONS: usize = 5;

/// 锚点九点解析（[`ANCHOR_INDEX_X`]/[`ANCHOR_INDEX_Y`] 三臂；S6.17/S6.18）：
/// X 臂＝左 c1／中 (c1+c3)×0.5〔系数 [`ANCHOR_MID_COEF_VA`]〕／右 c3；Y 臂
/// ＝上 c2／中 (c0+c2)×0.5／下 c0；`+偏移×尺度`；`id>8` ⇒ None（引擎臂
/// ＝缺省槽 [`ANCHOR_DEFAULT_VALUE_VA`] 读数＝宿主显式输入域，产品不代
/// 读）；`flip` ⇒ X 用 (0,c3−c1)／Y 用 (0,c2−c0) 归一（S6.21）。
///
/// 矩形槽序＝c0 下／c1 左／c2 上／c3 右（S6.17/S6.18 槽读数；相对帧
/// slot4 取矩形）。位型边界：中臂 SSE f32 逐站（本形即 f32 add+mul 各一
/// 舍入）；x87 臂（左/右/上/下＋偏移和）＝80 位和单次舍入，产品 f32 逐
/// 站形＝同式近似、位型权威＝emu E5.1 52 向量在档（沿留显式）。
pub fn anchor_point(
    rect: [f32; 4],
    id: u32,
    offset: (f32, f32),
    scale: f32,
    flip: bool,
) -> Option<[f32; 2]> {
    if id > 8 {
        return None;
    }
    let (c0, c1, c2, c3) = (rect[0], rect[1], rect[2], rect[3]);
    let (x1, x3, y0, y2) = if flip {
        (0.0, c3 - c1, 0.0, c2 - c0)
    } else {
        (c1, c3, c0, c2)
    };
    let fx = match ANCHOR_INDEX_X[id as usize] {
        0 => x1,
        1 => (x1 + x3) * 0.5,
        _ => x3,
    };
    let fy = match ANCHOR_INDEX_Y[id as usize] {
        0 => y2,
        1 => (y0 + y2) * 0.5,
        _ => y0,
    };
    Some([fx + offset.0 * scale, fy + offset.1 * scale])
}

/// 对局世界帧归一化矩形 [左, 下, 右, 上]。E-0193a 6f34a737..78c、
/// E-0333 S6.56：两锚点相对 CGameUI，偏移量单位是 UI 坐标。
pub fn world_viewport() -> [f32; 4] {
    use super::minimap::normbox_supply::WF_ANCHOR_Y_BITS;
    use crate::fdf::layout::{UI_SPACE_H, UI_SPACE_W};

    let root = [0.0, 0.0, UI_SPACE_H, UI_SPACE_W];
    let lower = f32::from_bits(WF_ANCHOR_Y_BITS);
    let upper = f32::from_bits(0xbca3_d70a);
    let [left, bottom] = anchor_point(root, 6, (0.0, lower), 1.0, false).unwrap();
    let [right, top] = anchor_point(root, 2, (0.0, upper), 1.0, false).unwrap();
    crate::world_entry::viewport_quad([bottom, left, top, right])
}
