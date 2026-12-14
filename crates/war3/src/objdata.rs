//! 对象数据装载链静态契约（E-0229 面1①④ + 增补面2-A/2-B/面1 + E-0211 面3）。
//!
//! 证据：E-0229（docs/evidence/e0229.md——选择器宿主 FUN_6f17c020 全解与失败面
//! 汇编钉定、消费端 22 站、HDBFIELD/HDBENTRY 命名索引构造器与匿名 get-or-create
//! 21 站、描述符表 0x6fa4dde8 七条 0x28B 全 decode、七数据库标准带 ctor 体级全表、
//! war3map 自定义对象消费环与地图侧链、增补勘正一/勘正二；摘要
//! `evidence/summaries/e0229-objdata-hm3w-w3f.txt` §D1-§D8 断言 108/108 +
//! `evidence/summaries/e0229-slkdb-playchain.txt` §B1-§B6）+ E-0211 面3
//! （扩展名表 @0x6f965e68 stride 8 六项、getter `mov eax,imm32;ret` 体、
//! war3map 拼名装载体 FUN_6f1c0710/FUN_6f1ccd70 与双校验编排宿主）。
//!
//! 只做**静态表与模型常量**（对齐 assetreg/camstate/netcmd 风格）：VA/偏移/
//! 调用形状/字节锚/纯语义查询原语；运行期行为（装载时序、注册执行、单例初始化
//! 次序）不实现（e0229 未决13，环境阻塞清单）。与刀F1 零交集：本刀只做装载链，
//! 不做 SLK/.db 格式解析（状态机/单元格布局归 F1，本模块不涉及）。
//! 字节锚已对 testdata Game.dll 实读核验（本刀测试复测同值）。

// ---------------------------------------------------------------------------
// ① 选择器宿主 FUN_6f17c020（全局 .slk/.db 档入口；E-0229 面1①+增补面1）
// ---------------------------------------------------------------------------

/// 选择器宿主（0x6f17c020..0x6f17c14a，桥 resolve 定界）：`Ordinal_501(buf)` 拷
/// 基名（in_ECX）→ cmov 段追加 `".slk"`（in_EDX==0）/`".db"`（in_EDX≠0）→
/// [`FN_READ_BLOCK`] 读档 → 按扩展名分翼构造 → 尾部整理+注册。
pub const FN_SELECTOR_HOST: u32 = 0x6f17_c020;
/// 选择器体界终点（排他）。
pub const SELECTOR_END: u32 = 0x6f17_c14a;
/// 读档原语（FUN_6f048c10；E-0211 同锚）。callers 全表见 [`READ_BLOCK_CONSUMERS`]。
pub const FN_READ_BLOCK: u32 = 0x6f04_8c10;
/// CSLKDatabase 构造+解析翼（Ordinal_401(100,"HDATABASE") 分配后调用）。
pub const FN_CSLK_DATABASE_CTOR: u32 = 0x6f17_ac40;
/// CSLKDatabase 分配尺寸（`Ordinal_401(100,"HDATABASE",…)`）。
pub const CSLK_ALLOC_SIZE: u32 = 100;
/// CDBDatabase 构造翼（.db 二进制镜像；Ordinal_401(0x68,"HDATABASE")）。
pub const FN_CDB_DATABASE_CTOR: u32 = 0x6f17_aa40;
/// CDBDatabase 分配尺寸。
pub const CDB_ALLOC_SIZE: u32 = 0x68;
/// 分配标签串 `"HDATABASE"`（两翼共用）。
pub const STR_HDATABASE: u32 = 0x6f96_44cc;
/// 尾部整理体（构造成功后、注册前）。
pub const FN_DB_FIXUP: u32 = 0x6f17_cb90;
/// 注册体（成功尾；返回注册句柄入 EAX）。
pub const FN_DB_REGISTER: u32 = 0x6f04_f1c0;
/// 拼名缓冲尺寸（cmov 段 `mov ecx,0x104`）。
pub const SELECTOR_NAME_BUF: u32 = 0x104;
/// 扩展名串 `".slk"`（全库唯一引用站=选择器 cmov 段 imm32）。
pub const STR_SLK_EXT: u32 = 0x6f96_45ac;
/// 扩展名串 `".db"`（同上）。
pub const STR_DB_EXT: u32 = 0x6f96_45b4;

/// cmov 扩展名二选一段（24B，@0x6f17c060；E-0229 §B1/E-0211 §4 逐字节一致）：
/// `mov ecx,0x104; mov edx,.db; sub ecx,eax; test esi,esi; push ecx;
/// mov ecx,.slk; cmovne ecx,edx; push ecx`——in_EDX≠0（esi≠0/ZF=0）选 `.db`。
pub const CMOV_SEG_VA: u32 = 0x6f17_c060;
/// cmov 段字节锚（24B）。
pub const CMOV_SEG: [u8; 24] = [
    0xb9, 0x04, 0x01, 0x00, 0x00, 0xba, 0xb4, 0x45, 0x96, 0x6f, 0x2b, 0xc8, 0x85, 0xf6, 0x51, 0xb9,
    0xac, 0x45, 0x96, 0x6f, 0x0f, 0x45, 0xca, 0x51,
];

/// 读档调用站（`CALL FUN_6f048c10` @0x6f17c09b；增补面1 汇编钉定）。
pub const SELECTOR_READ_CALL_SITE: u32 = 0x6f17_c09b;
/// 读档失败落点（`TEST EAX,EAX; JZ 0x6f17c131`——跳过构造/注册直落尾声 EAX=0，
/// 无异常无部分状态）。
pub const SELECTOR_FAIL_FALLTHROUGH: u32 = 0x6f17_c131;
/// 失败句柄值（读档失败直落 EAX=0；分配失败支注册空句柄 0——两失败面同值）。
pub const HANDLE_FAIL: u32 = 0;

/// 选择器装载结果模型（失败面汇编钉定的三态；E-0229 增补面1）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectorOutcome {
    /// 读档失败：JZ 直落尾声，返回 0 句柄（跳过构造/注册，无部分状态）。
    ReadFailed,
    /// 分配失败：`XOR ESI,ESI` → 注册空句柄 0。
    AllocFailed,
    /// 成功：构造+整理+注册，返回注册句柄（非 0）。
    Registered(u32),
}

impl SelectorOutcome {
    /// 句柄值口径（两失败面=0；成功=注册句柄原值）。
    pub fn handle(self) -> u32 {
        match self {
            SelectorOutcome::ReadFailed | SelectorOutcome::AllocFailed => HANDLE_FAIL,
            SelectorOutcome::Registered(h) => h,
        }
    }
}

/// 选择器结果三态判定（FUN_6f17c020 失败面模型）：读档失败优先于分配失败
/// （读档失败支根本不进入构造/注册）。
pub fn selector_outcome(read_ok: bool, alloc_ok: bool, registered: u32) -> SelectorOutcome {
    if !read_ok {
        SelectorOutcome::ReadFailed
    } else if !alloc_ok {
        SelectorOutcome::AllocFailed
    } else {
        SelectorOutcome::Registered(registered)
    }
}

// ---------------------------------------------------------------------------
// ② 消费端站点表（E-0229 面1① 桥 callers 全录）
// ---------------------------------------------------------------------------

/// 选择器 FUN_6f17c020 消费端 22 站（桥 procedure_callers；§B5）。族群：
/// 0x6f2a6810（地图列表带）/0x6f32f2c0..0x6f32f960 六站（0x6f33 皮肤·版本化名
/// 前带）/0x6f63b2f0/0x6f66b840/0x6f68edb0（AbilityDB 惰性 getter FUN_6f68ea50
/// 内）/0x6f691190（UpgradeDB 惰性 getter）/0x6f6a4800/0x6f6c0670（CWEDatabase
/// ctor）/0x6f6c5900（CUnitDB 装载序被调）/0x6f6d7640·0x6f6d79b0·0x6f6d7af0
/// （.wts 带邻）/0x6f6e12d0/0x6f7653d0..0x6f7656c0 四站（记录表带全局单例
/// DAT_6fbee124/134 族）。
pub const SELECTOR_CONSUMERS: [u32; 22] = [
    0x6f2a_6810,
    0x6f32_f2c0,
    0x6f32_f490,
    0x6f32_f570,
    0x6f32_f6a0,
    0x6f32_f820,
    0x6f32_f960,
    0x6f63_b2f0,
    0x6f66_b840,
    0x6f68_edb0,
    0x6f69_1190,
    0x6f6a_4800,
    0x6f6c_0670,
    0x6f6c_5900,
    0x6f6d_7640,
    0x6f6d_79b0,
    0x6f6d_7af0,
    0x6f6e_12d0,
    0x6f76_53d0,
    0x6f76_55a0,
    0x6f76_5610,
    0x6f76_56c0,
];

/// 读档原语 FUN_6f048c10 callers 10 站（§D7 装载原语双消费带）：0x6f17c020（SLK
/// 选择器）+0x6f1c0710/0x6f1ccd70（双校验拼名装载体）+其余七站。
pub const READ_BLOCK_CONSUMERS: [u32; 10] = [
    0x6f16_94f0,
    0x6f17_c020,
    0x6f18_99f0,
    0x6f1c_0710,
    0x6f1c_cd70,
    0x6f1f_0910,
    0x6f1f_2190,
    0x6f7b_fa50,
    0x6f81_ab30,
    0x6f89_d6f0,
];

// ---------------------------------------------------------------------------
// ③ HDBFIELD/HDBENTRY 命名索引（E-0229 面1③+增补面2-A FUN_6f17bdf0）
// ---------------------------------------------------------------------------

/// 命名索引构造器（双翼共尾）：列方向（行 0 `'S'` 且值非空）→ `FUN_6f04d150(0,
/// "HDBFIELD")` 分配 CRowOrColumn 入**列哈希表**；行方向（列 0 `'S'`）同构 →
/// `"HDBENTRY"` 入**行哈希表**。callers={两翼 ctor}恰双翼。
pub const FN_NAMED_INDEX_BUILD: u32 = 0x6f17_dca0;
/// 列/行两张哈希表在库对象上的槽位（[this+0x10] 列 / [this+0x38] 行）。
pub const DB_HASH_TABLE_COLS: u32 = 0x10;
pub const DB_HASH_TABLE_ROWS: u32 = 0x38;
/// CRowOrColumn 对象字段：+8=Ordinal_590(名) 哈希。
pub const RC_HASH_FIELD: u32 = 0x8;
/// CRowOrColumn 对象字段：+0x1c=名指针。
pub const RC_NAME_FIELD: u32 = 0x1c;
/// CRowOrColumn 对象字段：+0x24=列/行号。
pub const RC_INDEX_FIELD: u32 = 0x24;
/// 命名分配标签 `"HDBENTRY"` 串（句柄型名；E-0211 定谳）。
pub const STR_HDBENTRY: u32 = 0x6f96_4538;
/// PDB 锚 `Database.cpp` 串。
pub const STR_DATABASE_CPP: u32 = 0x6f96_4570;
/// `.?AVCSLKDatabase@@` RTTI 串（xref 空=TD 经 COL 引用形态，E-0031 体系常态）。
pub const CSLK_DATABASE_RTTI_VA: u32 = 0x6fb8_163c;
/// HDBENTRY 串桥 xref 九站（Database.cpp 带内 CRUD 族带足迹 0x6f17bcad..
/// 0x6f17ddef；§B6）——CRUD 逐体未取（未决1）。
pub const HDBENTRY_XREF_SITES: [u32; 9] = [
    0x6f17_bcad,
    0x6f17_bcdc,
    0x6f17_bd37,
    0x6f17_bd6d,
    0x6f17_d0ea,
    0x6f17_d11b,
    0x6f17_d177,
    0x6f17_d1ad,
    0x6f17_ddef,
];

/// 匿名 HDBFIELD get-or-create（`FUN_6f17d6b0(hash)` 查空 → `FUN_6f04d150(0,
/// "HDBFIELD")` 分配 → FUN_6f17ab70 ctor id=-1；增补面2-A 体级定性）。
pub const FN_ANON_FIELD: u32 = 0x6f17_bdf0;
/// 匿名 get-or-create 内层哈希查体。
pub const FN_ANON_FIELD_LOOKUP: u32 = 0x6f17_d6b0;
/// 匿名条目 CRowOrColumn ctor（id=-1）。
pub const FN_RC_CTOR_ANON: u32 = 0x6f17_ab70;
/// 匿名条目 id 值（-1=无列号）。
pub const ANON_FIELD_ID: i32 = -1;
/// FUN_6f17bdf0 callers 21 站（§D7；含 CWEDatabase ctor/FUN_6f6ce7d0 accessor
/// ctor/记录表带注册族 0x6f766cb0/0x6f766f90 等）。
pub const ANON_FIELD_CONSUMERS: [u32; 21] = [
    0x6f02_5d90,
    0x6f2a_6810,
    0x6f68_94d0,
    0x6f68_9500,
    0x6f69_05d0,
    0x6f69_1070,
    0x6f69_1d60,
    0x6f69_44f0,
    0x6f6c_0670,
    0x6f6c_e7d0,
    0x6f6d_7640,
    0x6f6d_79b0,
    0x6f6d_7af0,
    0x6f6e_12d0,
    0x6f6e_7d60,
    0x6f6e_7db0,
    0x6f76_55a0,
    0x6f76_6cb0,
    0x6f76_6d90,
    0x6f76_6dc0,
    0x6f76_6f90,
];

// ---------------------------------------------------------------------------
// ④ 对象数据类型描述符表（E-0229 增补面2-A；E-0211 未决⑧ 闭合）
// ---------------------------------------------------------------------------

/// 描述符表首址（七条 0x28B 记录 + 两枚内嵌 8B 扩展名串槽；表前导
/// `"CacheAbilityData"`@0x6fa4ddd4，表尾接 CCustomObjectData.h 路径串@0x6fa4df10）。
pub const DESCRIPTOR_TABLE_VA: u32 = 0x6fa4_dde8;
/// 描述符记录步长。
pub const DESCRIPTOR_STRIDE: u32 = 0x28;
/// 表前导串 `"CacheAbilityData"`（代码引用站 0x6f689ddd）。
pub const STR_CACHE_ABILITY_DATA: u32 = 0x6fa4_ddd4;
/// 表前导串代码引用站。
pub const STR_CACHE_ABILITY_DATA_REF: u32 = 0x6f68_9ddd;

/// 描述符记录（按地图对象数据文件类型的描述符记录；非 vtable 单体、非回调
/// 注册表——E-0211 未决⑧「.w3h 邻接函数指针数组性质」就此体级定案）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DescriptorRecord {
    /// 记录基址（表内位置；基址差 0x28，记录 1/3 后各内嵌 8B 串槽故差 0x30）。
    pub base: u32,
    /// +0x00 COL 指针（**未解析**到 `.?AV` 类名——未决9）。
    pub col: u32,
    /// +0x04 ctor。
    pub ctor: u32,
    /// +0x0c WEUtilities 惰性单例 thunk（标准库相位）。
    pub thunk_standard: u32,
    /// +0x10 WEUtilities 惰性单例 thunk（自定义库相位）。
    pub thunk_custom: u32,
    /// +0x14 扩展名 getter（`mov eax,imm32;ret` 体；七 getter callers 全空
    /// =经本表媒介调用，「零直呼=纯虚分派」的机制载体）。
    pub getter: u32,
    /// 扩展名（含点）。
    pub ext: &'static str,
    /// getter 返回的扩展名串槽 VA（五项在 [`EXT_TABLE_VA`] 表，两项为内嵌槽）。
    pub ext_slot_va: u32,
}

/// 七条描述符记录（表序；**记录序≠工厂 case 序**——两序的逐对映射未在证据面，
/// 见 [`OPEN_ITEMS`]）。
pub const DESCRIPTOR_RECORDS: [DescriptorRecord; 7] = [
    DescriptorRecord {
        base: 0x6fa4_dde8,
        col: 0x6fac_725c,
        ctor: 0x6f68_8100,
        thunk_standard: 0x6f69_5cb0,
        thunk_custom: 0x6f69_61a0,
        getter: 0x6f68_c970,
        ext: ".w3u",
        ext_slot_va: 0x6f96_5e70,
    },
    DescriptorRecord {
        base: 0x6fa4_de10,
        col: 0x6fac_71dc,
        ctor: 0x6f68_80d0,
        thunk_standard: 0x6f69_5ca0,
        thunk_custom: 0x6f69_6190,
        getter: 0x6f68_c960,
        ext: ".w3t",
        ext_slot_va: 0x6fa4_de38,
    },
    DescriptorRecord {
        base: 0x6fa4_de40,
        col: 0x6fac_72a8,
        ctor: 0x6f68_7fe0,
        thunk_standard: 0x6f69_5c60,
        thunk_custom: 0x6f69_6150,
        getter: 0x6f68_c920,
        ext: ".w3a",
        ext_slot_va: 0x6f96_5e88,
    },
    DescriptorRecord {
        base: 0x6fa4_de68,
        col: 0x6fac_72f4,
        ctor: 0x6f68_8010,
        thunk_standard: 0x6f69_5c70,
        thunk_custom: 0x6f69_6160,
        getter: 0x6f68_c930,
        ext: ".w3h",
        ext_slot_va: 0x6fa4_de90,
    },
    DescriptorRecord {
        base: 0x6fa4_de98,
        col: 0x6fac_7340,
        ctor: 0x6f68_8130,
        thunk_standard: 0x6f69_5cc0,
        thunk_custom: 0x6f69_61b0,
        getter: 0x6f68_c980,
        ext: ".w3q",
        ext_slot_va: 0x6f96_5e90,
    },
    DescriptorRecord {
        base: 0x6fa4_dec0,
        col: 0x6fac_738c,
        ctor: 0x6f68_8070,
        thunk_standard: 0x6f69_5c80,
        thunk_custom: 0x6f69_6170,
        getter: 0x6f68_c940,
        ext: ".w3b",
        ext_slot_va: 0x6f96_5e78,
    },
    DescriptorRecord {
        base: 0x6fa4_dee8,
        col: 0x6fac_73d8,
        ctor: 0x6f68_80a0,
        thunk_standard: 0x6f69_5c90,
        thunk_custom: 0x6f69_6180,
        getter: 0x6f68_c950,
        ext: ".w3d",
        ext_slot_va: 0x6f96_5e80,
    },
];

/// 扩展名槽表首址（stride 8 六项：.doo/.w3u/.w3b/.w3d/.w3a/.w3q；E-0211 面3。
/// 前邻槽 0x6f965e58=".w3e"/0x6f965e60=".wpm" 域界归属另见 mapload 刀1 勘正
/// 注记，本表口径=六项）。
pub const EXT_TABLE_VA: u32 = 0x6f96_5e68;
/// 扩展名槽表步长。
pub const EXT_TABLE_STRIDE: u32 = 8;
/// 扩展名槽表六项（表序）。`.w3u/.w3b/.w3d/.w3a/.w3q` 每项恰 3 引用站=双校验
/// 编排（FUN_6f1c07e0/FUN_6f1cce00 内各 1）+getter（§B4 扩展名表消费定案）；
/// `.doo` 不在该三站口径内。
pub const EXT_TABLE: [(&str, u32); 6] = [
    (".doo", 0x6f96_5e68),
    (".w3u", 0x6f96_5e70),
    (".w3b", 0x6f96_5e78),
    (".w3d", 0x6f96_5e80),
    (".w3a", 0x6f96_5e88),
    (".w3q", 0x6f96_5e90),
];
/// 描述符表内嵌扩展名串槽（记录 1/3 后各一枚；getter 返回字面=xref 双向钉定）。
pub const INLINE_EXT_SLOTS: [(&str, u32); 2] = [(".w3t", 0x6fa4_de38), (".w3h", 0x6fa4_de90)];
/// getter 体长度（`b8 <imm32> c3` = `mov eax,&扩展名串槽; ret`）。
pub const GETTER_BODY_LEN: usize = 6;

/// 按扩展名查描述符记录。
pub fn descriptor_by_ext(ext: &str) -> Option<&'static DescriptorRecord> {
    DESCRIPTOR_RECORDS.iter().find(|r| r.ext == ext)
}

/// 按 getter VA 反查描述符记录。
pub fn descriptor_by_getter(getter_va: u32) -> Option<&'static DescriptorRecord> {
    DESCRIPTOR_RECORDS.iter().find(|r| r.getter == getter_va)
}

/// 按扩展名查 getter VA。
pub fn getter_for_ext(ext: &str) -> Option<u32> {
    descriptor_by_ext(ext).map(|r| r.getter)
}

/// 按扩展名查串槽 VA（描述符七项=表五项+内嵌两项全表查询）。
pub fn ext_slot_for_ext(ext: &str) -> Option<u32> {
    descriptor_by_ext(ext).map(|r| r.ext_slot_va)
}

// ---------------------------------------------------------------------------
// ⑤ 七数据库标准带（E-0229 增补面2-A 体级全表；§D5）
// ---------------------------------------------------------------------------

/// 标准数据库带行：ctor 体 + 主档 SLK 基名 + 键列名（经选择器 FUN_6f17c020 装载）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DbStandard {
    /// RTTI 类名（E-0002 CBattleNetGlueData 域/E-0229 §D5）。
    pub name: &'static str,
    /// ctor 体 VA。
    pub ctor: u32,
    /// 主档 SLK 基名（无扩展名；选择器拼 `.slk`/`.db` 后缀）。
    pub base_slk: &'static str,
    /// 键列名（`None`=元表无键列）。
    pub key: Option<&'static str>,
}

/// 七数据库标准带 + 元表 CBuffMetaDB（§D5 全表）。CUnitDB 主档为 profile 档
/// `Units\UnitUI`，另有四辅 SLK（见 [`CUNITDB_AUX_SLKS`]）。
pub const DB_STANDARD_BAND: [DbStandard; 8] = [
    DbStandard {
        name: "CUnitDB",
        ctor: 0x6f6c_0380,
        base_slk: "Units\\UnitUI",
        key: Some("unitUIID"),
    },
    DbStandard {
        name: "CAbilityDB",
        ctor: 0x6f6b_f400,
        base_slk: "Units\\AbilityData",
        key: Some("alias"),
    },
    DbStandard {
        name: "CBuffDB",
        ctor: 0x6f6b_f500,
        base_slk: "Units\\AbilityBuffData",
        key: Some("alias"),
    },
    DbStandard {
        name: "CDestructableDB",
        ctor: 0x6f6b_f810,
        base_slk: "Units\\DestructableData",
        key: Some("DestructableID"),
    },
    DbStandard {
        name: "CDoodadDB",
        ctor: 0x6f6b_f8f0,
        base_slk: "Doodads\\Doodads",
        key: Some("doodID"),
    },
    DbStandard {
        name: "CItemDB",
        ctor: 0x6f6b_fae0,
        base_slk: "Units\\ItemData",
        key: Some("itemID"),
    },
    DbStandard {
        name: "CUpgradeDB",
        ctor: 0x6f6c_04e0,
        base_slk: "Units\\UpgradeData",
        key: Some("upgradeid"),
    },
    DbStandard {
        name: "CBuffMetaDB",
        ctor: 0x6f6b_f580,
        base_slk: "Units\\AbilityBuffMetaData",
        key: None,
    },
];

/// 按类名查标准带行。
pub fn db_by_name(name: &str) -> Option<&'static DbStandard> {
    DB_STANDARD_BAND.iter().find(|d| d.name == name)
}

/// 七记录类 DB 懒单例 getter 面单行钉（E-0340EV 增补二十五⑦：同构 133B/5 块
/// SEH 访问器族 `if(!DAT){p=Ordinal_401(0x6f120628)(size,src,line,0,cookie);
/// p?ctor(p):0; DAT=p} 返 DAT`；分配失败→DAT=0 返 0 可重试形；源串
/// `WEUtilities.cpp`@0x6fa57448，行号集 0xd5b..0xd66〔0xd5f..0xd63 缺口＝
/// EV33⑨ MetaDB 访问器对带〕）。
pub struct DbGetterPin {
    /// DB 类名（与 [`DB_STANDARD_BAND`] 行名同源，交叉互锁）。
    pub db_name: &'static str,
    /// 懒单例 getter 体 VA（133B/5 块）。
    pub getter_va: u32,
    /// 单例槽 DAT_6fbed4xx 文件像 0（BSS `.data` 虚尾，运行期写入）。
    pub dat_slot_va: u32,
    /// ctor 首个 vftable 存储 imm（RTTI 链锚：vt−4→COL→+12→TD→+8=类名串）。
    pub vt_va: u32,
    /// 分配尺寸（Ordinal_401 第一参 imm）。
    pub alloc_bytes: u32,
    /// WEUtilities.cpp 源行号（Ordinal_401 行参 imm）。
    pub src_line: u32,
}

/// 七记录类 DB 懒单例 getter 族钉值表（E-0340EV 增补二十五⑦，WSIM-W31/R336
/// 消费落码；raw ev35b-b 在库、探针摘要 P10/P11 为权威）。CBuffMetaDB 行＝
/// 元数据库域（EV33⑨ 访问器对 6f7062d0/6f700560），不在本表＝两命名域分立。
/// ctor 与 [`DB_STANDARD_BAND`] 逐行一致（测试交叉互锁）；EV34③ 跳表语义
/// {表型1..5→CUnitDB〔记录类 int {1,0,2,3,4}〕／6→CItemDB／7→CAbilityDB／
/// 8→CBuffDB／9→CDestructableDB／10→CDoodadDB／11→CUpgradeDB} 的 getter
/// 目标即本表七体。
pub const DB_GETTER_PINS: [DbGetterPin; 7] = [
    DbGetterPin {
        db_name: "CUnitDB",
        getter_va: 0x6f70_6020,
        dat_slot_va: 0x6fbed_470,
        vt_va: 0x6fa5_272c,
        alloc_bytes: 0x1f0,
        src_line: 0xd5b,
    },
    DbGetterPin {
        db_name: "CItemDB",
        getter_va: 0x6f70_4510,
        dat_slot_va: 0x6fbed_47c,
        vt_va: 0x6fa5_2754,
        alloc_bytes: 0x1f0,
        src_line: 0xd5e,
    },
    DbGetterPin {
        db_name: "CAbilityDB",
        getter_va: 0x6f70_04d0,
        dat_slot_va: 0x6fbed_494,
        vt_va: 0x6fa5_2370,
        alloc_bytes: 0x1f0,
        src_line: 0xd64,
    },
    DbGetterPin {
        db_name: "CBuffDB",
        getter_va: 0x6f70_0b90,
        dat_slot_va: 0x6fbed_498,
        vt_va: 0x6fa5_277c,
        alloc_bytes: 0x1f0,
        src_line: 0xd65,
    },
    DbGetterPin {
        db_name: "CDestructableDB",
        getter_va: 0x6f70_2730,
        dat_slot_va: 0x6fbed_478,
        vt_va: 0x6fa5_27f4,
        alloc_bytes: 0x200,
        src_line: 0xd5d,
    },
    DbGetterPin {
        db_name: "CDoodadDB",
        getter_va: 0x6f70_2ac0,
        dat_slot_va: 0x6fbed_474,
        vt_va: 0x6fa5_27cc,
        alloc_bytes: 0x210,
        src_line: 0xd5c,
    },
    DbGetterPin {
        db_name: "CUpgradeDB",
        getter_va: 0x6f70_61b0,
        dat_slot_va: 0x6fbed_49c,
        vt_va: 0x6fa5_27a4,
        alloc_bytes: 0x1f0,
        src_line: 0xd66,
    },
];

/// 按类名查 getter 面钉值行。
pub fn db_getter_pin(name: &str) -> &'static DbGetterPin {
    DB_GETTER_PINS
        .iter()
        .find(|p| p.db_name == name)
        .expect("七记录类 DB getter 钉值行")
}

/// CUnitDB 装载序（FUN_6f6c0380）：profile 装载（FUN_6f6c0790）+四辅 .slk 逐档
/// 装载（FUN_6f6c5900）+种族表遍历（FUN_6f6c5880）。
pub const FN_CUNITDB_LOAD: u32 = 0x6f6c_0380;
/// CWEDatabase profile 档装载体（`(slk, key)` 两参）。
pub const FN_WE_PROFILE_LOAD: u32 = 0x6f6c_0790;
/// 辅库追加体（FUN_6f6c5900；选择器消费端 22 站之一）。
pub const FN_WE_AUX_LOAD: u32 = 0x6f6c_5900;
/// 字段注册体（FUN_6f6c5880；种族表 0x42 项逐项）。
pub const FN_WE_FIELD_REG: u32 = 0x6f6c_5880;
/// 种族表全局（PTR_DAT_6fa50f98；内容 dump 未取——未决12）。
pub const RACE_TABLE_VA: u32 = 0x6fa5_0f98;
/// 种族表项数（0x42）。
pub const RACE_TABLE_ENTRIES: u32 = 0x42;
/// 字段 accessor ctor（`Ordinal_578(buf,0x104,"%s%s",field,dbname)` 组合名 →
/// FUN_6f7029f0 → 匿名 HDBFIELD；匿名 get-or-create 消费站之一）。
pub const FN_WE_ACCESSOR_CTOR: u32 = 0x6f6c_e7d0;
/// CUnitDB 四辅 SLK（FUN_6f6c5900 逐档装载）。
pub const CUNITDB_AUX_SLKS: [&str; 4] = [
    "Units\\UnitData",
    "Units\\UnitBalance",
    "Units\\UnitAbilities",
    "Units\\UnitWeapons",
];

/// AbilityDB 惰性 getter（FUN_6f68ea50：TLS 会话 +0x40 槽空→构造；构造引用站
/// 'Units\AbilityData'@0x6fa4df60）。
pub const FN_ABILITYDB_LAZY: u32 = 0x6f68_ea50;
/// AbilityDB 构造体（FUN_6f6823a0；Ordinal_401(0x10,"…Data.h",0x74,0) 后）。
pub const FN_ABILITYDB_CONSTRUCT: u32 = 0x6f68_23a0;
/// AbilityDB TLS 会话槽位（+0x40）。
pub const ABILITYDB_TLS_SLOT: u32 = 0x40;
/// `"Units\AbilityData"` 串（引用站 {0x6f68edd4（FUN_6f68ea50 内）,0x6f6bf42f}）。
pub const STR_UNITS_ABILITYDATA: u32 = 0x6fa4_df60;
/// UpgradeDB 惰性 getter（FUN_6f691190：+0x24 槽空→FUN_6f681700 构造→
/// FUN_6f17c020("Units\UpgradeData")→vt+8 虚调入库）。
pub const FN_UPGRADEDB_LAZY: u32 = 0x6f69_1190;
/// UpgradeDB 构造体（FUN_6f681700）。
pub const FN_UPGRADEDB_CONSTRUCT: u32 = 0x6f68_1700;
/// UpgradeDB TLS 会话槽位（+0x24）。
pub const UPGRADEDB_TLS_SLOT: u32 = 0x24;

/// CWEDatabase ctor（FUN_6f6c0670；World Editor 侧同走选择器；选择器消费端与
/// 匿名 HDBFIELD 消费端双在表）。
pub const FN_CWEDB_CTOR: u32 = 0x6f6c_0670;
/// CWEDatabase 布局（增补面1 字节化勘正主文「+2/+0x49/+0x47」误读）：
/// +0x8=库名（Ordinal_501 拷入）。
pub const CWEDB_NAME_FIELD: u32 = 0x8;
/// +0x4=库句柄（`FUN_6f17c020()` 结果）。
pub const CWEDB_DB_HANDLE_FIELD: u32 = 0x4;
/// +0x11c=键 HDBFIELD（`FUN_6f17bdf0()` 结果）。
pub const CWEDB_KEY_HDBFIELD_FIELD: u32 = 0x11c;
/// +0x124=键名（Ordinal_501 拷入）。
pub const CWEDB_KEY_NAME_FIELD: u32 = 0x124;
/// 辅库数组容量字段（条目 stride 0x108 `{+0 db 句柄,+4 名 260B}`）。
pub const CWEDB_AUX_CAP_FIELD: u32 = 0x10c;
/// 辅库数组计数字段。
pub const CWEDB_AUX_COUNT_FIELD: u32 = 0x110;
/// 辅库数组指针字段。
pub const CWEDB_AUX_ARRAY_FIELD: u32 = 0x114;
/// 辅库数组粒度字段。
pub const CWEDB_AUX_GRAN_FIELD: u32 = 0x118;
/// 辅库条目步长。
pub const CWEDB_AUX_STRIDE: u32 = 0x108;
/// 字段数组容量/计数/指针字段（条目 stride 0x6c `{+0 accessor,+4 kind,+8 名 100B}`）。
pub const CWEDB_FIELD_CAP_FIELD: u32 = 0x188;
pub const CWEDB_FIELD_COUNT_FIELD: u32 = 0x18c;
pub const CWEDB_FIELD_ARRAY_FIELD: u32 = 0x190;
/// 字段数组条目步长。
pub const CWEDB_FIELD_STRIDE: u32 = 0x6c;

// ---------------------------------------------------------------------------
// ⑥ 地图侧链（世界初始化前置带 → 走查 → 回调；E-0229 面1④+增补勘正二）
// ---------------------------------------------------------------------------

/// 世界初始化（FUN_6f76e960；= `crate::mapload::loadchain::FN_WORLD_INIT` 同体，
/// 本模块零依赖重登记）。
pub const FN_WORLD_INIT: u32 = 0x6f76_e960;
/// 地图侧链宿主（FUN_6f76e800，世界初始化前置带邻站；FUN_6f756c00 的 caller）。
pub const FN_MAPSIDE_HOST: u32 = 0x6f76_e800;
/// 地图侧走查壳（FUN_6f756c00，走查引擎 FUN_6f702d60 第七 caller）：`vt+0x58`
/// 门 → `this+0x9c=1` → [`FN_MAPSIDE_PREP`] → `vt+0x68` **三参虚调**（回调+ctx+
/// 旗标传入——走查驱动/回调安装面，**非扩展名取值**；扩展名取值由描述符表
/// getter 槽承载=增补勘正二）→ [`FN_WALK_ENGINE`] 走查 → `vt+0x90` 收尾。
pub const FN_MAPSIDE_SHELL: u32 = 0x6f75_6c00;
/// vt 门槽位（vt+0x58）。
pub const MAPSIDE_GATE_VT_OFF: u32 = 0x58;
/// 走查前置体（FUN_6f750fc0）。
pub const FN_MAPSIDE_PREP: u32 = 0x6f75_0fc0;
/// 旗标字段（this+0x9c，值 1 才走查）。
pub const MAPSIDE_FLAG_FIELD: u32 = 0x9c;
/// 三参虚调槽位（vt+0x68；`(FUN_6f75e870, ctx, 0)`）。
pub const MAPSIDE_DRIVE_VT_OFF: u32 = 0x68;
/// 收尾虚调槽位（vt+0x90）。
pub const MAPSIDE_TAIL_VT_OFF: u32 = 0x90;
/// 走查引擎（FUN_6f702d60；= `crate::mapload::loadchain::FN_WALK_ENGINE` 同体）。
pub const FN_WALK_ENGINE: u32 = 0x6f70_2d60;
/// 地图侧回调（FUN_6f75e870；下游两支未逐体，见 [`OPEN_ITEMS`]）。
pub const FN_MAPSIDE_CALLBACK: u32 = 0x6f75_e870;
/// 回调 EDX≠0 支：地图自定义对象合入体（`FUN_6f75b530(ctx,[param+4])`）。
pub const FN_MAP_MERGE: u32 = 0x6f75_b530;
/// 回调 EDX==0 支（FUN_6f7567e0）。
pub const FN_MAP_BASE: u32 = 0x6f75_67e0;

/// 地图侧回调分流（FUN_6f75e870 双相位）：in_EDX≠0 → 合入支；=0 → 基础支。
pub fn mapsid_callback_target(edx_nonzero: bool) -> u32 {
    if edx_nonzero {
        FN_MAP_MERGE
    } else {
        FN_MAP_BASE
    }
}

// ---------------------------------------------------------------------------
// ⑦ war3map 自定义对象消费环（E-0229 增补面2-B；含勘正一）
// ---------------------------------------------------------------------------

/// 消费环入口（FUN_6f6958a0；`"war3map"`@0x6f6958b6 引用站=`push imm32` 指向
/// [`STR_WAR3MAP`]，E-0212 A5/E-0229 §D6）。
pub const FN_CONSUMER_ENTRY: u32 = 0x6f69_58a0;
/// 入口体内 "war3map" 引用站（`68 34 0d 95 6f`）。
pub const CONSUMER_ENTRY_WAR3MAP_SITE: u32 = 0x6f69_58b6;
/// 类型工厂（FUN_6f6955f0：`switch(*(ctx+4))` 七类分配 + 基 init + 驱动走查壳）。
pub const FN_TYPE_FACTORY: u32 = 0x6f69_55f0;
/// 工厂 ctx 类型字段偏移（`*(ctx+4)`）。
pub const FACTORY_CTX_TYPE_OFF: u32 = 4;
/// 工厂分配尺寸（`Ordinal_401(0x8c,"…CCustomData.cpp",0xb3+type,…)`）。
pub const FACTORY_ALLOC_SIZE: u32 = 0x8c;
/// 工厂断言行号基（`0xb3+type`）。
pub const FACTORY_ASSERT_LINE_BASE: u32 = 0xb3;
/// 工厂基 init 体（FUN_6f6bf790）。
pub const FN_FACTORY_BASE_INIT: u32 = 0x6f6b_f790;
/// 工厂七类（case 序；E-0002 RTTI 名族/§D6）。
pub const FACTORY_TYPES: [(u32, &str); 7] = [
    (0, "CCustomUnitData"),
    (1, "CCustomItemData"),
    (2, "CCustomDestructableData"),
    (3, "CCustomDoodadData"),
    (4, "CCustomAbilityData"),
    (5, "CCustomBuffData"),
    (6, "CCustomUpgradeData"),
];

/// 按工厂 case 查类名。
pub fn factory_class(case: u32) -> Option<&'static str> {
    FACTORY_TYPES
        .iter()
        .find(|(c, _)| *c == case)
        .map(|(_, name)| *name)
}

/// 自定义对象数据走查壳（FUN_6f6d7e50：`vt+0x10` 挂回调 → 走查引擎装载
/// war3map.&lt;ext&gt;。**勘正一**：非 .wts 走查壳——.wts 串表装载体是
/// FUN_6f6d7e70（E-0212 A3-11，另体）。
pub const FN_CUSTOM_WALK_SHELL: u32 = 0x6f6d_7e50;
/// .wts 串表装载体（FUN_6f6d7e70；**定谳** e0229 增补三 G-1：DAT_6fa522ec
/// =".wts" 字节证——Ordinal_501 拷贝基名→回扫 '.' 截扩展→拼 ".wts"→
/// Ordinal_279 开档→UTF-8 BOM EF BB BF 容忍→逐行）。
pub const WTS_LOADER_VA: u32 = 0x6f6d_7e70;
/// 走查壳回调挂载槽位（vt+0x10）。
pub const CUSTOM_WALK_HOOK_VT_OFF: u32 = 0x10;
/// .wgc 序列化写体（走查回调 .wgc 支真身，e0229 G-1：CDataStore 写原语
/// 族+FUN_6f70a600 分隔；头 {1,this}+this+0x114 计数×**288B 记录**逐 7 字段
/// {+0,+4,+8,+0xc,+0x10,+0x14,+0x18}）。
pub const FN_WGC_SERIALIZER: u32 = 0x6f6f_e010;
/// .mmp 序列化写体（.mmp 支真身，e0229 G-1：+4 计数×**16B 记录** 4 字段，
/// +0xc 经 FUN_6f04e1d0）。
pub const FN_MMP_SERIALIZER: u32 = 0x6f70_9e40;

/// SLK 剖面名白名单（e0229 增补四 H-2：0x6fa511d8 十二指针表，首项
/// 0x6fa51c2c="Profile"；宿主 FUN_6f6cb3b0=校验体——vt+0x14 读串逐
/// Ordinal_508 比对，失配早退）。
pub const SLK_PROFILE_WHITELIST: [&str; 12] = [
    "Profile",
    "UnitData",
    "UnitUI",
    "UnitBalance",
    "UnitAbilities",
    "UnitWeapons",
    "ItemData",
    "AbilityData",
    "AbilityBuffData",
    "DestructableData",
    "DoodadData",
    "UpgradeData",
];

/// w3u 记录头尺寸（e0229 H-1：24B 头{+0 objId,+4 level·variation,+8 cap,
/// +0xc modCount,+0x10 条目数组,+0x14 粒度}——相位循环 0x18 步进直证）。
pub const W3U_RECORD_HEADER_BYTES: usize = 0x18;
/// w3u 修改条目内存尺寸（e0229 H-1：FUN_6f6d8950 parse 相与 FUN_6f6e31b0
/// apply 相双源钉 0x418=1048B；**文件侧条目布局未证**——FUN_6f6d7c30/
/// FUN_6f6e2cb0 体未开，沿留）。
pub const W3U_MOD_ENTRY_BYTES: usize = 0x418;

// ─────────────────────────
// HDB CRUD 契约（e0229 增补十 N-1：五体全链；66+ 带估勘正=恰五体）
// ─────────────────────────

/// HDBENTRY 构造包装 A（FUN_6f17bc80：CDataAllocator tag "HDBENTRY"→ctor
/// FUN_6f17ab70→FUN_6f04f1c0 引用计数尾）。
pub const FN_HDBENTRY_WRAP_A: u32 = 0x6f17_bc80;
/// HDBENTRY 构造包装 B（FUN_6f17d0c0，param 变体同形）。
pub const FN_HDBENTRY_WRAP_B: u32 = 0x6f17_d0c0;
/// GetOrCreate 双合体 A（FUN_6f17bd00：FUN_6f17d6b0(键) 查→miss 则
/// alloc+ctor(−1)——查询/插入一体）。
pub const FN_HDB_GETORCREATE_A: u32 = 0x6f17_bd00;
/// GetOrCreate 双合体 B（FUN_6f17d140，param 变体）。
pub const FN_HDB_GETORCREATE_B: u32 = 0x6f17_d140;
/// HDBFIELD 批量构建环（FUN_6f17dca0：vt+0xc 计数→vt+0x14 逐行取名→
/// 'S' 且 +4 非零门→alloc "HDBFIELD"→CRowOrColumn vftable+{+8 句柄,+9 行号}）。
pub const FN_HDBFIELD_BUILDER: u32 = 0x6f17_dca0;
/// 分配标签串（"HDBENTRY"@0x6f964538 桥锚；"HDBFIELD" 在 6f17dca0 体内）。
pub const STR_HDBENTRY_BRIDGE: u32 = 0x6f96_4538;

// ─────────────────────────
// w3u 文件解析（e0229 增补四/五 消费：相位→24B 头→条目字段级）
// ─────────────────────────

/// w3u 修改条目值联合体（文件形态按 type 读：0=int／1=real／3=NUL 串
/// 〔引擎 buf 0x400〕；**type 2 读体 FUN_6f0527b0 未开**=原样 dword 承载）。
#[derive(Debug, Clone, PartialEq)]
pub enum W3uValue {
    Int(u32),
    Real(f32),
    /// type=2 原样 dword（读体未证不猜语义）。
    Code2(u32),
    Str(String),
}

/// 修改条目（e0229 I-1：{modId fourCC, type 0..3, 条件辅对, 值, 尾标}）。
#[derive(Debug, Clone, PartialEq)]
pub struct W3uMod {
    pub id: u32,
    pub vtype: u32,
    /// 辅对（vt+0x14(store,version) 门——**门语义未证**，由解析实参
    /// `extended` 承载，语料对拍裁决）；门关时引擎置零=文件不读。
    pub aux: Option<(u32, u32)>,
    pub value: W3uValue,
    /// 尾标 dword（证据直读：首 dword==0 时不读、引擎置零）。
    pub tail: Option<u32>,
}

/// 记录（24B 内存头六字段的文件侧形态：{objId, level, modCount, 条目…}）。
#[derive(Debug, Clone, PartialEq)]
pub struct W3uRecord {
    pub obj_id: u32,
    pub level: u32,
    pub mods: Vec<W3uMod>,
}

/// w3u 文件（双段=原版表/修改表，e0229 H-1 双数组形）。
#[derive(Debug, Clone, PartialEq)]
pub struct W3uFile {
    pub version: u32,
    pub original: Vec<W3uRecord>,
    pub custom: Vec<W3uRecord>,
}

/// 解析失败（消费位点+原因——结构化不 panic）。
#[derive(Debug, Clone, PartialEq)]
pub struct W3uParseError {
    pub consumed: usize,
    pub reason: String,
}

struct Cursor<'a> {
    b: &'a [u8],
    pos: usize,
}

impl Cursor<'_> {
    fn u32(&mut self) -> Result<u32, W3uParseError> {
        if self.pos + 4 > self.b.len() {
            return Err(W3uParseError {
                consumed: self.pos,
                reason: "EOF 读 u32".into(),
            });
        }
        let v = u32::from_le_bytes(self.b[self.pos..self.pos + 4].try_into().unwrap());
        self.pos += 4;
        Ok(v)
    }
    fn cstr(&mut self) -> Result<String, W3uParseError> {
        let end = self.b[self.pos..]
            .iter()
            .position(|b| *b == 0)
            .map(|i| self.pos + i)
            .ok_or(W3uParseError {
                consumed: self.pos,
                reason: "字符串无 NUL".into(),
            })?;
        let s = String::from_utf8_lossy(&self.b[self.pos..end]).into_owned();
        self.pos = end + 1;
        Ok(s)
    }
}

/// 解析 w3u 字节流。`extended`=辅对门（vt+0x14 语义未证——语料对拍裁决：
/// 调用方按版本假设传入，命中精确 EOF 者即语料实证形）。
pub fn parse_w3u(bytes: &[u8], extended: bool) -> Result<W3uFile, W3uParseError> {
    let mut c = Cursor { b: bytes, pos: 0 };
    let version = c.u32()?;
    let read_record = |c: &mut Cursor| -> Result<W3uRecord, W3uParseError> {
        let obj_id = c.u32()?;
        let level = c.u32()?;
        let mod_count = c.u32()?;
        let mut mods = Vec::new();
        for _ in 0..mod_count {
            let id = c.u32()?;
            let vtype = c.u32()?;
            let aux = if extended {
                Some((c.u32()?, c.u32()?))
            } else {
                None
            };
            let value = match vtype {
                0 => W3uValue::Int(c.u32()?),
                1 => W3uValue::Real(f32::from_bits(c.u32()?)),
                2 => W3uValue::Code2(c.u32()?),
                3 => W3uValue::Str(c.cstr()?),
                other => {
                    return Err(W3uParseError {
                        consumed: c.pos,
                        reason: format!("未知条目类型 {other}"),
                    })
                }
            };
            let tail = if version != 0 { Some(c.u32()?) } else { None };
            mods.push(W3uMod {
                id,
                vtype,
                aux,
                value,
                tail,
            });
        }
        Ok(W3uRecord {
            obj_id,
            level,
            mods,
        })
    };
    let count_a = c.u32()?;
    let mut original = Vec::new();
    for _ in 0..count_a {
        original.push(read_record(&mut c)?);
    }
    let count_b = c.u32()?;
    let mut custom = Vec::new();
    for _ in 0..count_b {
        custom.push(read_record(&mut c)?);
    }
    if c.pos != bytes.len() {
        return Err(W3uParseError {
            consumed: c.pos,
            reason: format!("未精确 EOF：{} / {}", c.pos, bytes.len()),
        });
    }
    Ok(W3uFile {
        version,
        original,
        custom,
    })
}
// ─────────────────────────
// w3u 族对象文件 → 会话只读模型（辅对门裁决面；e0229 增补四/五/六 消费）
// ─────────────────────────
//
// **映射契约**（原始文件字段 → 运行时结构；全部=e0229 增补四 H-1/增补五 I-1
// 字段级转录，零语义新增）：
// - 文件键 = 扩展名（描述符表七槽单一源 [`DESCRIPTOR_RECORDS`]；扩展名↔工厂
//   case 序映射未证〔[`OPEN_ITEMS`]〕——运行时模型按扩展名键，不按类名键，
//   不猜语义归属）；
// - `u32@0` version → [`W3uFile::version`]；
// - 双段（原版表计数+记录、修改表计数+记录）→ [`W3uFile::original`]/
//   [`W3uFile::custom`]（双数组=e0229 H-1 双数组形；修改表可空=语料事实，
//   DotA w3a 1364+0）；
// - 记录 `{u32 objId, u32 level·variation, u32 modCount, 条目…}` →
//   [`W3uRecord`]（24B 内存头六字段的文件侧形态）；
// - 修改条目 `{u32 modId, u32 type 0..3, [辅对 2×u32], 值联合体, [u32 尾标]}`
//   → [`W3uMod`]。
//
// **辅对门承载**（vt+0x14 门语义未证）：语料钉值表 [`CORPUS_AUX_GATE`]
// （门按对象库类型——同版本门不一致=e0229 消费注记二语料发现）+ 双假设
// 裁决 [`parse_object_file_auto`]（恰一命中精确 EOF 者为实证形；零修改条目
// 形双门同构=门不可分辨；双门相异命中=歧义档拒）。

/// 语料钉值辅对门表（e0229 消费注记一/二 + 对象接入窗刀2 语料扩展：
/// Human01 w3u v1 关 / DotA v2 w3b 关、w3d 开、w3a 开 / **TFT 官方样例图
/// Monolith·AzureTowerDefense 刀2 裁决：w3u 关（38+34·95+96）、w3t 关
/// （0+1·34+3）、w3a 开（2+7·5+0，**ver=1 带辅对——门≠版本再实证**）——
/// **门按对象库类型**〔vt+0x14 各库虚实现不同，增补六沿留〕，非版本门；
/// w3u 三样本跨 ROC/TFT 全关）。`.w3h/.w3q` 语料零样本=门未知，不入表
/// （不猜）。
pub const CORPUS_AUX_GATE: [(&str, bool); 5] = [
    (".w3u", false),
    (".w3t", false),
    (".w3b", false),
    (".w3d", true),
    (".w3a", true),
];

/// 按扩展名查语料钉值门（`None`=语料零样本/未知扩展名）。
pub fn corpus_aux_gate(ext: &str) -> Option<bool> {
    CORPUS_AUX_GATE
        .iter()
        .find(|(e, _)| *e == ext)
        .map(|(_, g)| *g)
}

/// 双假设裁决产物。
#[derive(Debug, Clone, PartialEq)]
pub struct ObjectFileParse {
    /// 裁决命中的门值（`extended=true`=条目含辅对 2×u32）。
    pub extended: bool,
    /// 双门同构命中（零修改条目形：辅对无承载位，门值不携带文件信息）。
    pub gate_indifferent: bool,
    pub file: W3uFile,
}

/// w3u 族对象文件双假设解析（裁决原则=既有语料对拍方法论的运行时化：
/// 门关/门开两假设各自全档解析，恰一命中精确 EOF 者为实证形）。
///
/// 四态：单门命中 → 实证形；双门命中且结构相等（零修改条目）→ 门不可分辨
/// （`gate_indifferent=true`，`extended` 值不承载语义）；双门命中且结构相异
/// → 歧义档拒；双门皆拒 → 保留推进更远者的错误面。
pub fn parse_object_file_auto(bytes: &[u8]) -> Result<ObjectFileParse, W3uParseError> {
    let closed = parse_w3u(bytes, false);
    let opened = parse_w3u(bytes, true);
    match (closed, opened) {
        (Ok(file), Err(_)) => Ok(ObjectFileParse {
            extended: false,
            gate_indifferent: false,
            file,
        }),
        (Err(_), Ok(file)) => Ok(ObjectFileParse {
            extended: true,
            gate_indifferent: false,
            file,
        }),
        (Ok(a), Ok(b)) => {
            if a == b {
                // 零修改条目形：两假设消费逐字节同步、结构相等——门不可分辨。
                Ok(ObjectFileParse {
                    extended: false,
                    gate_indifferent: true,
                    file: a,
                })
            } else {
                Err(W3uParseError {
                    consumed: bytes.len(),
                    reason: format!(
                        "双门假设均命中精确 EOF 且结构相异（歧义档，{}B）",
                        bytes.len()
                    ),
                })
            }
        }
        (Err(e0), Err(e1)) => {
            // 保留推进更远（consumed 更大）假设的错误面；同深保留门关侧。
            let (c0, c1) = (e0.consumed, e1.consumed);
            let keep = if c1 > c0 { e1 } else { e0 };
            Err(W3uParseError {
                consumed: keep.consumed,
                reason: format!(
                    "双门假设皆拒（门关停 {}/{}，门开停 {}/{}；保留面：{}）",
                    c0,
                    bytes.len(),
                    c1,
                    bytes.len(),
                    keep.reason
                ),
            })
        }
    }
}

/// 消费环回调（FUN_6f6e8520：**parse/apply 双相位分发**，体仅 6 行）。
pub const FN_CUSTOM_WALK_CALLBACK: u32 = 0x6f6e_8520;
/// 回调 EDX≠0 支：apply 相（FUN_6f6e2c20；**未逐体**——未决10）。
pub const FN_APPLY_PHASE: u32 = 0x6f6e_2c20;
/// 回调 EDX==0 支：parse 相（FUN_6f6d7460；**未逐体**——未决10）。
pub const FN_PARSE_PHASE: u32 = 0x6f6d_7460;

/// 消费环回调分流（FUN_6f6e8520 双相位）：in_EDX≠0 → apply 相；=0 → parse 相。
pub fn consumer_callback_target(edx_nonzero: bool) -> u32 {
    if edx_nonzero {
        FN_APPLY_PHASE
    } else {
        FN_PARSE_PHASE
    }
}

/// 消费环/地图侧链调用边（静态 callers 定谳；§D6/面1④）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LoopEdge {
    pub from: u32,
    pub to: u32,
    /// 边形状（直呼 / 虚槽挂载 / 虚槽实参传入）。
    pub kind: EdgeKind,
}

/// 调用边形状（直呼 / 虚槽挂载 / 虚槽实参传入）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EdgeKind {
    /// 直接 call。
    Direct,
    /// 回调经虚槽挂载（携带 vt 槽位）。
    VtInstall(u32),
    /// 回调作为虚调实参传入（携带 vt 槽位）。
    VtArg(u32),
}

/// 消费环+地图侧链全边表（12 条；走查引擎为两链公共汇合点）。
pub const LOOP_EDGES: [LoopEdge; 12] = [
    // 消费环：入口→工厂→走查壳→（回调挂载+走查引擎）→回调双相位。
    LoopEdge {
        from: FN_CONSUMER_ENTRY,
        to: FN_TYPE_FACTORY,
        kind: EdgeKind::Direct,
    },
    LoopEdge {
        from: FN_TYPE_FACTORY,
        to: FN_CUSTOM_WALK_SHELL,
        kind: EdgeKind::Direct,
    },
    LoopEdge {
        from: FN_CUSTOM_WALK_SHELL,
        to: FN_CUSTOM_WALK_CALLBACK,
        kind: EdgeKind::VtInstall(CUSTOM_WALK_HOOK_VT_OFF),
    },
    LoopEdge {
        from: FN_CUSTOM_WALK_SHELL,
        to: FN_WALK_ENGINE,
        kind: EdgeKind::Direct,
    },
    LoopEdge {
        from: FN_CUSTOM_WALK_CALLBACK,
        to: FN_APPLY_PHASE,
        kind: EdgeKind::Direct,
    },
    LoopEdge {
        from: FN_CUSTOM_WALK_CALLBACK,
        to: FN_PARSE_PHASE,
        kind: EdgeKind::Direct,
    },
    // 地图侧链：世界初始化前置带→走查壳→（前置体+走查引擎+回调实参）→回调双支。
    LoopEdge {
        from: FN_MAPSIDE_HOST,
        to: FN_MAPSIDE_SHELL,
        kind: EdgeKind::Direct,
    },
    LoopEdge {
        from: FN_MAPSIDE_SHELL,
        to: FN_MAPSIDE_PREP,
        kind: EdgeKind::Direct,
    },
    LoopEdge {
        from: FN_MAPSIDE_SHELL,
        to: FN_WALK_ENGINE,
        kind: EdgeKind::Direct,
    },
    LoopEdge {
        from: FN_MAPSIDE_SHELL,
        to: FN_MAPSIDE_CALLBACK,
        kind: EdgeKind::VtArg(MAPSIDE_DRIVE_VT_OFF),
    },
    LoopEdge {
        from: FN_MAPSIDE_CALLBACK,
        to: FN_MAP_MERGE,
        kind: EdgeKind::Direct,
    },
    LoopEdge {
        from: FN_MAPSIDE_CALLBACK,
        to: FN_MAP_BASE,
        kind: EdgeKind::Direct,
    },
];

// ---------------------------------------------------------------------------
// ⑧ war3map 拼名装载体与双校验编排（E-0211 面3；装载链汇合关系）
// ---------------------------------------------------------------------------

/// rotate-3 xor 哈希链单体（FUN_6f1c0710，205B：`Ordinal_578(buf,0x104,"%s%s",
/// "war3map",ext)` 拼名 → [`FN_READ_BLOCK`] 存在/读档 → rotate-3 xor 哈希链；
/// = `crate::mapload::loadchain::FN_ROTATE_HASH_UNIT` 同体）。
pub const FN_ROTATE_HASH_UNIT: u32 = 0x6f1c_0710;
/// 读内容单体（FUN_6f1ccd70，111B → FUN_6f02b540；= FN_SHA1_UNIT 同体）。
pub const FN_SHA1_UNIT: u32 = 0x6f1c_cd70;
/// 双校验编排宿主一（FUN_6f1c07e0：4 文件编排；in_EDX≠0 追加 4=war3campaign
/// 变体）。
pub const FN_ROTATE_HASH_ORCH: u32 = 0x6f1c_07e0;
/// 双校验编排宿主二（FUN_6f1cce00）。
pub const FN_SHA1_ORCH: u32 = 0x6f1c_ce00;
/// 拼名格式串 `"%s%s"`。
pub const STR_FMT_SSS: u32 = 0x6f95_2d1c;
/// 基名 `"war3map"`（引用 15 站）。
pub const STR_WAR3MAP: u32 = 0x6f95_0d34;
/// 战役基名 `"war3campaign"`（引用 6 站：AI 带/战役存档带）。
pub const STR_WAR3CAMPAIGN: u32 = 0x6f95_0d24;
/// 拼名缓冲尺寸（Ordinal_578 cap）。
pub const NAMEASSEMBLY_BUF: u32 = 0x104;

// ---------------------------------------------------------------------------
// ⑨ 未决项登记（消费面显式；e0229.md 未决编号对位）
// ---------------------------------------------------------------------------

/// 本模块消费面的未决项显式登记（不猜；每条对位 e0229.md 未决编号或增补注记）。
pub const OPEN_ITEMS: &[(&str, &str)] = &[
    (
        "e0229-未决9",
        "描述符表 +0x00 COL 指针（0x6fac725c 等）未解析到 .?AV 类名；+0x08 与 \
         +0x18..+0x24 常量 fn 族未逐体",
    ),
    (
        "e0229-未决10",
        "FUN_6f6e2c20（apply 相）/FUN_6f6d7460（parse 相）未逐体——war3map.w3u 族 \
         4CC 记录布局读法归此（未决8 后半同域）",
    ),
    (
        "e0229-未决1",
        "HDBENTRY/HDBFIELD CRUD 全链逐体未取（0x6f17bc60/0x6f17d0xx..0x6f17ddef \
         九站带 66+ 体；本模块仅到构造器层）",
    ),
    (
        "本刀注记",
        "地图侧回调 FUN_6f75e870 下游（FUN_6f75b530 合入体/FUN_6f7567e0）未逐体",
    ),
    (
        "本刀注记",
        "描述符记录序（.w3u/.w3t/.w3a/.w3h/.w3q/.w3b/.w3d）与工厂 case 序\
         （Unit/Item/Destructable/Doodad/Ability/Buff/Upgrade）的逐对映射未在证据面",
    ),
    (
        "e0229-未决12",
        "FUN_6f6c5880 字段表（PTR_DAT_6fa50f98 起 0x42 项）内容 dump 未取",
    ),
    (
        "e0229-未决13",
        "运行期项（装载时序/失败路径行为/单例初始化次序）环境阻塞沿留",
    ),
];
