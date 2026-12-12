//! E-0318 单位状态与属性 native 族（140 名）世界运行态契约与聚合根。
//!
//! 严格按 `docs/evidence/e0318.md`（U1–U8、勘正 K-1..K-4、未决①..⑩）与
//! `evidence/summaries/e0318-unit-{static,uemu}.txt` 落码：
//! - `UNIT_ATTRS_NATIVES` 钉死 140 名有序表与入口 VA（sha1 对齐静态探针）；
//! - `UnitAttrState` 持有 CUnit 扩展字段面、型别数据面、商店/单位池、事件泵与边界事件流；
//! - `UnitKernelRecorder` 供 T01–T27 真字节向量逐调用序对拍。
//!
//! E-0340EV2 增补二消费（WSIM-W10，2026-12-12；纯注记/登记面零行为改动）：
//! ① CUnit+0x248 ＝ **单位分类位和**（12 词位表 `0x6fb69e98`，
//!   [`predicates::CLASS_WORD_BIT_TABLE_6FB69E98`]；记录侧 FUN_6f666c10 位 OR→
//!   record+0x1c8＝record[0x72]，morph/初始化器经 FUN_6f65aea0 struct+0x5c 拷贝）；
//!   CUnit+0x24c ＝ **targType&0x1e**（[`predicates::TARGTYPE_LOAD_MASK_0X1E`]；
//!   记录侧 record+0x1b4＝record[0x6d]，morph 经 FUN_6f67c110 条件 setter）。
//!   Balance 记录 +0x380 复合型别词串五 token 槽 {c1 armor→rec+0x24c,
//!   c2 artillery→+0x254, c3 melee→+0x248, c4 ranged→+0x250, c5 caster→+0x258}
//!   ＝记录侧（W1'：不并入 CUnit 建模，消费方沿留）。join＝E-0309
//!   `[unit+0x248]&0x200` ward 店拒／E-0257 fact E bit3·5·7。
//! ② FUN_6f653220 ＝ CUnit 类型替换（morph/Chaos）实现体定谳（[`morph_chain_va`]）。
//! ④ A1/A2 宿主翻正（[`unit_lifecycle_va`]）——位串生产链＝出生零 init（ctor）→
//!   记录拷贝（morph/初始化器）→存档读回（存档流）；A2「强候选 13 站」收窄为
//!   正证据域 {ctor 2＋存档流 2＋morph 1}。证据＝`docs/evidence/e0340.md` 增补二
//!   ＋`evidence/summaries/e0340ev2-attack-domain-close-static.txt`（sha256
//!   64cbb5bf…34f97）。
//!
//! E-0340EV3 增补三消费（WSIM-W11，2026-12-12；纯注记/登记面零行为改动）：
//! ① 分隔串两串分立勘误（12 词位/targType/blighted 遍＝`0x6fa4ad60" ,-\t"`；
//!   五槽/abilList 遍＝`0x6f9b7c08" ,-_\t"` 含下划线——增补二①「分隔符
//!   0x6fa4ad60」对五槽遍不成立；e0340.md 勘误注记一）。
//! ② 五槽读方普查（记录五 token 槽 +0x248..+0x258）：读形 `8b ?? 48/4c/50/54/58
//!   02 00 00` 524 唯一站全 TRUE_READ＋221 宿主（同偏移跨对象域沿守——不把
//!   502 站宿主直当五槽消费者，W5 契约面）；fourCC 五值 .text 零命中＝无立即数
//!   比较消费者；五 getter 族 {FUN_6f6760d0(+0x250)/FUN_6f652b80(+0x258)/
//!   FUN_6f64cae0(+0x24c)/FUN_6f64cb40(+0x254)/FUN_6f6716b0(+0x248)}＝哈希查表
//!   形＋FUN_6f667900 复合门（`([+0x254]&[+0x250])==0xffffffff→0`）＝五槽
//!   消费面定谳。
//! ③ getter 族 68 体定性＝objdb 哈希查表包装体族（FUN_6f17a710 键哈希→
//!   `DAT_6fbec48c+(DAT_6fbec494&hash)*0xc` 桶走查→node[0]==hash∧node[5]==id
//!   双键；62 哈希形＋6 非查表；25 体 node 偏移映射 node[N]=record+4N——
//!   morph struct 填充 +0x184←FUN_6f680d40(node+0x21C)/+0x188←FUN_6f6786e0
//!   (node+0x220)）。
//! ④ morph 链精名沿留维持：CUnit+0x2f8/0x2fc＝morph 步⑦ selection/动画域
//!   回调对（UCOMISS 相等门→FUN_6f64c6a0〔0.15/1.0 阈值臂〕/不等臂
//!   FUN_6f64c780〔0.01/1.0＋二次比较臂〕经 FUN_6f18edb0 包装）；源链
//!   node+0x21C/+0x220→struct+0x184/+0x188→写站 0x6f65351d/0x6f65352a；
//!   unitUI 侧业务列名 resolver 深链未决＝沿留。证据＝`docs/evidence/e0340.md`
//!   增补三＋勘误注记一＋消费注记二＋
//!   `evidence/summaries/e0340ev3-attack-domain-leftovers-static.txt`（sha256
//!   5d1aed59…ccbb）＋`e0340ev3-slk-column-join.txt`（sha256 c93c1489…961f）。
//!
//! E-0340EV 增补四消费（WSIM-W12/R257，2026-12-12；纯注记/登记面零行为改动）：
//! ⑤ 绑定总表 FUN_6f693130 全形定谳（asm raw n 1451 行；bsev13 系 raw d/n）：
//!   CALL FUN_6f689500 站数=161（134 规则对＋武器段循环 27；首绑定反转形
//!   +0x38=unitID）；绑定原语 FUN_6f689500(row,cell,name)＝cell+0 名串
//!   FUN_6f17bdf0/cell+4 列键（ctx=FUN_6f68ec90）；单例=CUnitCustomData
//!   （ctor FUN_6f682ae0，PDB "…/unit/../Data.h":0x74）；resolver 链
//!   FUN_6f68ec90→FUN_6f6995b0→父行递归→tagged 缺省（FUN_6f17c1a0/
//!   FUN_6f17bf30）。定谳列名机械提取 134 对（九钉＋）：+0x38 unitID/+0x44
//!   race/+0x98 formation/+0xd4 targType/+0x1ac type/+0x1b8 goldcost/
//!   +0x374 Primary/+0x380 upgrades/+0x3d4 preventPlace/+0x3e0 requirePlace/
//!   +0x3f8 collision/+0x47c walk/+0x488 run/+0x494 armor/+0x8cc unitAbilID/
//!   +0x8e4 abilList。
//! **勘误升格（①②旧记法对齐）**：+0x380＝**'upgrades' 列**（非「复合型别
//!   词串」——列名串定谳）；'type'=+0x1ac（12 词位遍输入）；**+0x1AC/+0x380
//!   非同列值双拷**（同一行引用两不同列）；五 token 槽 switch 站序 {1→rec
//!   +0x24c/2→+0x254/3→+0x248/4→+0x250/5→+0x258}＝五槽循环直证维持（装载体
//!   FUN_6f64e810 五槽输入列定谳＝'upgrades' 列值）。增补三⑤⑥闭账＝两
//!   float 列名 **walk/run**（④「unitUI 侧业务列名 resolver 深链未决」收窄）、
//!   两 Balance 列 **preventPlace/requirePlace**。morph flagword 位表
//!   （FUN_6f652c80 体级；沿留③ 位语义收账）：0x1 型A/0x2 型B/0x20 子旗透传/
//!   0x40 跳过型态迁移/0x100 计食物占用/0x400 计食物使用/0x1000 跳过食物
//!   记账；morph 两大体逐句（FUN_6f653220 全形/FUN_6f652c80 食物链余项）
//!   沿留 R257。沿留⑤ FUN_6f667900 结构闭＝`[+0x254]&[+0x250]==0xffffffff→0`
//!   else 尾调 FUN_6f044150（业务名维持未证）。证据＝`docs/evidence/e0340.md`
//!   增补四＋`evidence/summaries/bsev13-20261212.txt`（sha256 ff24f7b4…614ed）。

use std::collections::BTreeMap;

pub mod appearance;
pub mod movement;
pub mod pool_events;
pub mod predicates;
pub mod provider_publish;
mod registry;
pub mod state;

pub use registry::UNIT_ATTRS_NATIVES;

/// E-0318 140 名有序表 sha1（静态探针 Q1-04）。
pub const UNIT_ATTRS_NAMES_SHA1: &str = "8b8277e126580af12b3e048166cf83fe8e12a621";
/// E-0318 140 名 `name=fn` 钉址表 sha1（静态探针 Q1-07）。
pub const UNIT_ATTRS_VA_SHA1: &str = "ab92099013d490ab0db36a3f4538c770f8eb0f98";

/// CUnit `+0x0c` 4CC 魔数（tag 校验体 11 个共用）。
pub const UNIT_TAG_MAGIC: u32 = 0x2b61_676c;
/// `GetUnitFacing` 弧度→度板载常量（`0x6fb59460`，T17）。
pub const RAD2DEG: f32 = 57.29578;
/// `SetUnitFacing` / `PlaceRandomUnit` / `RestoreUnit` 度→弧度板载常量（`0x6fb5943c`，T17）。
pub const DEG2RAD: f32 = 0.0174533;
/// `SetUnitFlyHeight` `<= 0.0` 夹取下界常量（`0x6fb5939c`，T05）。
pub const FLY_HEIGHT_CLAMP_MIN: f32 = 0.01;
/// `GetUnitDefaultMoveSpeed` 基值（`0x6f64d5f0` 300.0，E-0318 ②）。
pub const DEFAULT_MOVE_SPEED_BASE: f32 = 300.0;
/// 单位池句柄基址（独立于 `ITEM_HANDLE_BASE=0x2F00_0000`、`ITEMPOOL_HANDLE_BASE=0x2F10_0000`）。
pub const UNITPOOL_HANDLE_BASE: i32 = 0x2F20_0000;
/// 枚举过滤 ctx 槽号（E-0318 V3/K-7：槽 7，与 E-0263 FilterUnitEvent 槽 7 互证）。
pub const CTX_FILTER_SLOT: i32 = 7;

/// E-0318 关键门址、内核址与常量址钉（Game.dll ImageBase `0x6f000000`）。
pub mod unit_attrs_va {
    pub const GATE_UNIT: u32 = 0x6f1d_1550;
    pub const GATE_UNIT_TAG: u32 = 0x6f03_7350;
    pub const GATE_GROUP: u32 = 0x6f1c_fb10;
    pub const GATE_FORCE: u32 = 0x6f1c_f750;
    pub const GATE_LOCATION: u32 = 0x6f1d_0010;
    pub const GATE_PLAYER: u32 = 0x6f1d_03d0;
    pub const GATE_RECT: u32 = 0x6f1d_0790;
    pub const GATE_REGION: u32 = 0x6f1d_12d0;
    pub const GATE_POOL: u32 = 0x6f1d_1690;
    pub const GATE_WIDGET: u32 = 0x6f1d_17d0;
    pub const GATE_CACHE: u32 = 0x6f1c_f890;
    pub const GATE_BOOLEXPR: u32 = 0x6f1c_ec10;

    pub const SOFT_MUL: u32 = 0x6f05_27e0;
    pub const CONST_RAD2DEG: u32 = 0x6fb5_9460;
    pub const CONST_DEG2RAD: u32 = 0x6fb5_943c;
    pub const CONST_FLY_MIN: u32 = 0x6fb5_939c;
    pub const CONST_ZERO_BSS: u32 = 0x6fbb_81d4;

    pub const POS_BUILD_VEC: u32 = 0x6f03_b720;
    pub const POS_DIRECT_WRITE: u32 = 0x6f03_b630;
    pub const MOVE_INTERRUPT: u32 = 0x6f66_2cc0;
    pub const FACING_APPLY: u32 = 0x6f03_d5c0;
    pub const FLY_HEIGHT_SET: u32 = 0x6f67_af50;
    pub const PATHING_OFF_HELPER: u32 = 0x6f03_da80;
    pub const UNIT_STATE_CONVERT: u32 = 0x6f66_9b40;
    pub const PAUSE_TRUE: u32 = 0x6f67_a040;
    pub const PAUSE_FALSE: u32 = 0x6f67_a090;
    pub const PAUSE_TAIL: u32 = 0x6f35_99f0;
    pub const CONSTRUCTION_PROGRESS: u32 = 0x6f47_1810;
    pub const SUSPEND_DECAY_TAIL: u32 = 0x6f66_07d0;
    pub const FOOD_OWNER_STATE: u32 = 0x6f66_8890;
    pub const FOOD_MADE_TAIL: u32 = 0x6f66_2900;
    pub const FOOD_USED_TAIL: u32 = 0x6f66_2960;
    pub const FOOD_DELTA_COMMIT: u32 = 0x6f23_dac0;
    pub const RESET_COOLDOWN_TAIL: u32 = 0x6f47_1690;
    pub const TIMED_LIFE_FN: u32 = 0x6f1f_a950;
    pub const TIMED_LIFE_APPLY: u32 = 0x6f46_e1f0;
    pub const PLAYER_FROM_SLOT: u32 = 0x6f1c_3330;

    pub const MODEL_FETCH: u32 = 0x6f6a_0ad0;
    pub const INDICATOR_CTX: u32 = 0x6f34_f3a0;
    pub const INDICATOR_ADD: u32 = 0x6f36_4120;
    pub const COLOR_SET_HANDLE: u32 = 0x6f6a_1200;
    pub const COLOR_NOTIFY_TAIL: u32 = 0x6f35_99b0;
    pub const SCALE_SET: u32 = 0x6f18_ed50;
    pub const ANIM_COMMON_CORE: u32 = 0x6f1f_7280;
    pub const ANIM_BY_INDEX: u32 = 0x6f18_6820;
    pub const POINT_VALUE_TAIL: u32 = 0x6f67_3a80;
    pub const INVENTORY_PRED: u32 = 0x6f65_18d0;
    pub const INVENTORY_SIZE_TAIL: u32 = 0x6f66_dfe0;

    pub const TYPE_MASK_TABLE: u32 = 0x6f96_6448;
    pub const BUFF_REMOVE_CORE: u32 = 0x6f47_13d0;
    pub const ALARM_ATTR_QUERY: u32 = 0x6f3f_7ef0;
    pub const SLEEP_ATTR_QUERY: u32 = 0x6f4f_7900;
    pub const SLEEP_PERM_ATTR_QUERY: u32 = 0x6f4f_7b30;
    pub const SLEEP_ATTR_APPLY: u32 = 0x6f47_1160;
    pub const SLEEP_ADD_TAIL: u32 = 0x6f4e_3a00;
    pub const SLEEP_PERM_TAIL: u32 = 0x6f4e_3a60;
    pub const GROUP_ADD_UNIT: u32 = 0x6f20_9ef0;
    pub const GROUP_REMOVE_UNIT: u32 = 0x6f22_70f0;
    pub const ACQUIRE_RANGE_GET: u32 = 0x6f66_6a20;
    pub const EVENT_PUMP: u32 = 0x6f1e_5d90;
    pub const RESTORE_UNIT_CORE: u32 = 0x6f22_7cb0;
    pub const PLACE_RANDOM_CORE: u32 = 0x6f22_2910;

    // E-0318 增补一 V2/V3/V5/V6 深层体与 ctx 通道（Q2/Q3 真字节）。
    pub const DETECT_CORE: u32 = 0x6f66_e3b0;
    pub const CTX_GET: u32 = 0x6f1c_3200;
    pub const HANDLE_REGISTER: u32 = 0x6f26_51d0;
    pub const CTX_SLOT_PUSH: u32 = 0x6f26_b980;
    pub const CTX_SLOT_TOP: u32 = 0x6f26_b670;
    pub const CTX_SLOT_POP: u32 = 0x6f26_b710;
    pub const SHOW_COLLECT: u32 = 0x6f63_4510;
    pub const SHOW_REGISTRY: u32 = 0x6fbe_40a8;
    pub const SHOW_RELEASE: u32 = 0x6f12_05ce;
    pub const UNIT_NAME_RESOLVE: u32 = 0x6f21_4680;
    pub const RESTORE_REBUILD: u32 = 0x6f22_7cf0;
    pub const RALLY_KEY: u32 = 0x6f3f_8250;
    pub const RALLY_OBJ: u32 = 0x6f46_f440;
    pub const RALLY_REF: u32 = 0x6f3f_a1f0;
    pub const RALLY_VALID: u32 = 0x6f03_7810;
    pub const POOL_THRESHOLD: u32 = 0x6f88_06a0;
    pub const FOG_CELL: u32 = 0x6f1c_e680;
    pub const FOG_CORE: u32 = 0x6f1e_7e70;
}

/// E-0340EV2 ④：A1/A2 宿主翻正（CUnit/记录域生命周期四体定谳）。
pub mod unit_lifecycle_va {
    /// `FUN_6f643580` ＝ CUnit ctor（CSelectable::vftable→CUnit::vftable；
    /// `[0x92]/[0x93]=0` 出生零 init＋`[0x94]/[0x95]=−1` 哨兵对）＝2 站。
    pub const CUNIT_CTOR: u32 = 0x6f64_3580;
    /// `FUN_6f64e810` ＝ objdb 单位类型记录装载体（SLK 四源门
    /// {4=Balance,3=Weapons,2=Abilities,1=UI}；缺串 `"Unit '%s' missing from
    /// SLKs: %s%s%s%s"`；targType&0x1e→record[0x6d]；+0x380 分词双遍）＝4 站
    /// （**对象＝记录非 CUnit 实例——A2 翻正**）。
    pub const OBJDB_UNIT_RECORD_LOADER: u32 = 0x6f64_e810;
    /// `FUN_6f682b00` ＝ CUnitDatabase ctor（RTTI 直名；记录带 stride init
    /// `[0x91]=−1` 哨兵）＝4 站记录带 init（A2 翻正）。
    pub const CUNIT_DATABASE_CTOR: u32 = 0x6f68_2b00;
    /// `FUN_6f66f310` ＝ CUnit 存档流装载体（`CSaveGame.h` 路径串×2；
    /// +0x248/+0x24c 从存档流读入 `in_ECX[0x92]/[0x93]`；stat keys
    /// 0x80234..0x80258 置 0x400＋版本门 0x1784 加载 0x80319..0x80328）＝2 站。
    pub const CUNIT_SAVE_STREAM_LOADER: u32 = 0x6f66_f310;
    /// `FUN_6f66c930` ＝ CUnit 初始化器（A1 原样记法维持；
    /// R141/UANIM-EV4 §(六)）——位串写站＝记录拷贝侧。
    pub const CUNIT_INITIALIZER: u32 = 0x6f66_c930;
}

/// E-0340EV2 ②：FUN_6f653220＝CUnit 类型替换（morph/Chaos）实现体定谳
/// （callers 12 站全 ability/order 域 0x6f4a/0x6f4e/0x6f52/0x6f57/0x6f58/
/// 0x6f60/0x6f62；代表站体级门见 [`morph_chain_va::MORPH_CALLER_REPRESENTATIVE`]）。
pub mod morph_chain_va {
    /// `FUN_6f653220` ＝ 类型替换实现体。门＝`param_1==[CUnit+0x30]` 直退
    /// （in_ECX＝CUnit：`[8]`=+0x20 旗／`[0x17]`=+0x5c 旗字／`[0xc]`=+0x30
    /// 类型 fourCC）。序＝①读旧 byte[+0x248]{bit0x10→FUN_6f67ff30(1)＝thunk
    /// 6f35a250／bit0x40→FUN_6f680380(1)＝thunk 6f35a270}→②旧类型 supply
    /// 调整→③记录 getter 族→栈结构→④逐域拷贝（+0x248←struct+0x5c；
    /// +0x24c←FUN_6f67c110(struct+0x78)＝targType&0x1e；+0x2f8/0x2fc 两 float
    /// ＝相等门选回调 FUN_6f64c6a0/6f64c780——精名沿留）→⑤AUAbilReplaceInfo
    /// 能力替换清单＋'AInv' 快表重查→⑥hero 型门（fourCC 高字节∈['A','Z']
    /// 0x1a 窗；hero 臂 FUN_6f50b930/FUN_6f26c800）→⑦选择/声音/HUD 刷新→
    /// ⑧FUN_6f1c3330([单例+0x28])→[P+0x34]≠0→FUN_6f274330(1)→⑨新
    /// byte[+0x248]&0x40→FUN_6f680380(0)。
    pub const MORPH_TYPE_REPLACE_CORE: u32 = 0x6f65_3220;
    /// `FUN_6f652c80(param_2, [CUnit+0x30], param_1)` ＝ 旧类型 supply 调整
    /// （D1p 减臂——峰值链 join 见 `crate::world_runtime::economy` 档头）。
    pub const MORPH_OLD_TYPE_SUPPLY_ADJUST: u32 = 0x6f65_2c80;
    /// `FUN_6f65aea0` ＝ 记录 getter 族装载体（in_EDX=slot→FUN_6f1c3330；
    /// →栈结构；struct+0x5c＝分类位和源／struct+0x78＝targType&0x1e 源）。
    pub const MORPH_RECORD_STRUCT_LOADER: u32 = 0x6f65_aea0;
    /// `FUN_6f67c110` ＝ +0x24c 条件 setter（在档；morph 拷贝站）。
    pub const TARGTYPE_CONDITIONAL_SETTER: u32 = 0x6f67_c110;
    /// `FUN_6f53b6f0` ＝ 'AInv' 快表常量体（morph ⑤ 重查站；
    /// FindAbility 转发 FUN_6f46f440——`attack_gate_hosts` R33 转录同源）。
    pub const AINV_QUICKTABLE_FOURCC: u32 = 0x6f53_b6f0;
    /// `FUN_6f4e2c00` ＝ callers 12 站代表站（订单体；`[this+0xdc]&[+0xd8]` 门
    /// ∧`[unit+0x5c]&0x100==0`→`FUN_6f653220([this+0xe4],0,1,1,1,1,1,0,0,0)`）。
    pub const MORPH_CALLER_REPRESENTATIVE: u32 = 0x6f4e_2c00;
}

/// E-0318 Q2..Q6 五大显式分桶（21 + 14 + 36 + 41 + 28 = 140）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UnitAttrBucket {
    Q2Movement,
    Q3State,
    Q4Appearance,
    Q5Predicates,
    Q6PoolEvents,
}

/// 入口句柄门分类（U1 / K-3）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UnitGateKind {
    Unit,
    UnitTag,
    LocationThenUnit,
    GroupAndUnit,
    Group,
    Pool,
    PoolAndPlayer,
    Player,
    CacheAndPlayer,
    EventPump,
    FilterSlot,
    None,
}

/// E-0318 权威注册表条目（140 名）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnitAttrNativeSpec {
    pub name: &'static str,
    pub fn_va: u32,
    pub bucket: UnitAttrBucket,
    pub gate: UnitGateKind,
    pub tag_checked: bool,
}

/// CUnit `+0x5c` 标志位常量（E-0318 CUnit 偏移表）。
pub mod unit_flags_5c {
    pub const LOADED: u32 = 0x0000_0010;
    pub const DECAY_GUARD_100: u32 = 0x0000_0100;
    pub const DECAY_MASK_C00: u32 = 0x0000_0c00;
    pub const EXPLODED: u32 = 0x0000_2000;
    pub const PAUSED: u32 = 1 << 21;
    pub const ILLUSION: u32 = 0x4000_0000;
}

/// CUnit `+0x20`/`+0x60`/`+0x64`/`+0x280` 字段位常量。
pub mod unit_field_bits {
    pub const FLAGS_20_HIDDEN: u32 = 0x0000_0001;
    pub const ATTR_20_BIT7: u32 = 0x0000_0080;
    pub const FLAGS_60_CREEP_GUARD: u32 = 0x0000_0004;
    pub const FLAGS_64_FOOD_ACTIVE: u32 = 0x0000_0200;
    pub const FLAGS_64_FOOD_MASK: u32 = 0x0000_0300;
    pub const FLAGS_280_ALT_ICON: u32 = 0x0000_0200;
}

/// `SetUnitLookAt` 记录项。
#[derive(Debug, Clone, PartialEq)]
pub struct UnitLookAt {
    pub bone: String,
    pub target_unit: i32,
    pub offset: [f32; 3],
}

/// 单单位 E-0318 CUnit 字段面（与 `UnitRecord` 并存）。
#[derive(Debug, Clone)]
pub struct UnitAttrRecord {
    /// CUnit `+0x0c` 4CC 魔数（默认 `0x2b61676c`；置异值用于测试 tag 门拒）。
    pub tag_magic: u32,
    /// CUnit `+0x20`：bit0 = hidden。
    pub flags_20: u32,
    /// CUnit `+0x24`：共享视野玩家位图（E-0259）。
    pub vision_share_24: u32,
    /// CUnit `+0x2c+slot*4`：共享视野引用计数（E-0259）。
    pub vision_share_refs: [u32; 32],
    /// CUnit `+0x60`：bit2 = creep guard。
    pub flags_60: u32,
    /// CUnit `+0x64`：`0x200` 食物占用活跃位 / `0x300` 三态掩码。
    pub flags_64: u32,
    /// CUnit `+0x208`：翼高。
    pub fly_height_208: f32,
    /// `SetUnitFlyHeight` 末次传入速率。
    pub fly_height_rate: f32,
    /// CUnit `+0x27c`：用户自定义整数。
    pub user_data_27c: i32,
    /// CUnit `+0x280`：`0x200` alt icon 位。
    pub flags_280: u32,
    /// CUnit `+0x2d4`：顶点色 ARGB（默认 `0xFFFF_FFFF`）。
    pub vertex_color_2d4: u32,
    /// T13 警觉属性对象（`0x6f3f7ef0`）存在标志与 `+0x20` bit7。
    pub has_alarm_attr: bool,
    pub attr_alarm_flags_20: u32,
    /// T14/T21 睡眠属性对象（`0x6f4f7900`/`0x6f4f7b30`）存在标志与 `+0x20` bit7。
    pub has_sleep_attr: bool,
    pub has_sleep_perm_attr: bool,
    pub attr_sleep_flags_20: u32,
    /// 无敌 / 寻路碰撞 / 腐烂暂停状态。
    pub invulnerable: bool,
    pub pathing: bool,
    pub decay_suspended: bool,
    /// 建造进度（无符号 `0..=100`，T10）。
    pub construction_progress: u32,
    /// 弧度朝向（`vt+0x1c` 读出 / `0x6f03d5c0` 写入）。
    pub facing_rad: f32,
    /// 移动/转向窗/转向速覆写。
    pub move_speed_override: Option<f32>,
    pub prop_window_override: Option<f32>,
    pub turn_speed_override: Option<f32>,
    /// 队伍色 / 缩放 / 动画 / 朝向注视 / 集结点。
    pub team_color: Option<i32>,
    pub scale: [f32; 3],
    pub animation_name: Option<String>,
    pub animation_index: Option<i32>,
    pub animation_rarity_flag: Option<u32>,
    pub queued_animations: Vec<String>,
    pub animation_props: Vec<(String, bool)>,
    /// 单位动画标签表 `unit+0x2e0[]`（E-0332 事实①②；初值 `[0]`——CUnit 尾段初始化 `FUN_6f67f060`：`+0x2d8=1`）。
    pub anim_tags: Vec<u32>,
    /// 对象数据 `animProps` 词 id（型别记录 `[unit+0x30]`+0x100／+0x104 的显式输入镜像；装载来源未取证——
    /// E-0332 未决 2；缺省空）。
    pub anim_props: Vec<u32>,
    pub look_at: Option<UnitLookAt>,
    pub rally_point: Option<[f32; 2]>,
    pub rally_unit: Option<i32>,
    /// 救援状态。
    pub rescuable_by: BTreeMap<i32, bool>,
    pub rescue_range: Option<f32>,
    /// 商店单单位库存与槽位容量。
    pub stock_units: BTreeMap<i32, (i32, i32)>,
    pub type_slots: Option<i32>,
    /// 显式注册单位显示名（用于 `GetUnitName`；未注入时不捏造）。
    pub unit_name_override: Option<String>,
    /// 显式注入的 buff 计数（用于 `UnitCountBuffsEx` / `UnitHasBuffsEx` 测试与上层接入）。
    pub buff_count_override: Option<i32>,
    /// CUnit `+0x33` 主类字母（E-0318 V1；未注入时由 `unit_id >> 24` 派生）。
    pub main_class_byte: Option<u8>,
    /// `0x6f66e3b0` 侦测位图（显式输入；`IsUnitDetected` 按玩家字节测位，E-0318 V2）。
    pub detected_players: u32,
    /// `ShowUnit` 第一趟元素表（`0x6f634510` 收集面，E-0318 V5）。
    pub show_elements: Vec<i32>,
    /// `ShowUnit` 第二趟注册表侧元素表（`0x6fbe40a8` 复验面，E-0318 V5）。
    pub show_registry_elements: Vec<i32>,
    /// CUnit `+0xb4`：生命属性发布节点句柄（E-0264 增补⑥；0=未建）。
    pub life_attr_node: u32,
    /// CUnit `+0xd8`：法力属性发布节点句柄（E-0264 增补⑥；0=未建）。
    pub mana_attr_node: u32,
}

impl Default for UnitAttrRecord {
    fn default() -> Self {
        Self {
            tag_magic: UNIT_TAG_MAGIC,
            flags_20: 0,
            vision_share_24: 0,
            vision_share_refs: [0; 32],
            flags_60: 0,
            flags_64: 0,
            fly_height_208: 0.0,
            fly_height_rate: 0.0,
            user_data_27c: 0,
            flags_280: 0,
            vertex_color_2d4: 0xFFFF_FFFF,
            has_alarm_attr: true,
            attr_alarm_flags_20: 0,
            has_sleep_attr: true,
            has_sleep_perm_attr: true,
            attr_sleep_flags_20: 0,
            invulnerable: false,
            pathing: true,
            decay_suspended: false,
            construction_progress: 0,
            facing_rad: 0.0,
            move_speed_override: None,
            prop_window_override: None,
            turn_speed_override: None,
            team_color: None,
            scale: [1.0, 1.0, 1.0],
            animation_name: None,
            animation_index: None,
            animation_rarity_flag: None,
            queued_animations: Vec::new(),
            animation_props: Vec::new(),
            anim_tags: vec![0],
            anim_props: Vec::new(),
            look_at: None,
            rally_point: None,
            rally_unit: None,
            rescuable_by: BTreeMap::new(),
            rescue_range: None,
            stock_units: BTreeMap::new(),
            type_slots: None,
            unit_name_override: None,
            buff_count_override: None,
            main_class_byte: None,
            detected_players: 0,
            show_elements: Vec::new(),
            show_registry_elements: Vec::new(),
            life_attr_node: 0,
            mana_attr_node: 0,
        }
    }
}

/// 显式输入型别对象 `[+0x30]` 数据面（未加载 SLK 时缺省返回 0 / 基值）。
#[derive(Debug, Clone)]
pub struct UnitTypeDataFace {
    pub point_value: i32,
    pub food_made: i32,
    pub food_used: i32,
    pub base_level: i32,
    pub race_id: i32,
    pub default_move_speed: f32,
    pub hero_move_speed_bonus: f32,
    pub default_fly_height: f32,
    pub default_prop_window: f32,
    pub default_turn_speed: f32,
    pub default_acquire_range: f32,
    /// 型别对象 `+0x248` 分类掩码（`IsUnitIdType` 掩码臂；显式输入，缺省 0，E-0318 V2）。
    pub class_bits_248: u32,
}

impl Default for UnitTypeDataFace {
    fn default() -> Self {
        Self {
            point_value: 0,
            food_made: 0,
            food_used: 0,
            base_level: 0,
            race_id: 0,
            default_move_speed: DEFAULT_MOVE_SPEED_BASE,
            hero_move_speed_bonus: 0.0,
            default_fly_height: 0.0,
            default_prop_window: 0.0,
            default_turn_speed: 0.0,
            default_acquire_range: 0.0,
            class_bits_248: 0,
        }
    }
}

/// 单位池对象（`CreateUnitPool` / `DestroyUnitPool` / `UnitPool{Add,Remove}UnitType`）。
#[derive(Debug, Clone, PartialEq)]
pub struct UnitPoolRecord {
    pub handle: i32,
    pub entries: Vec<(i32, f32)>,
    pub destroy_requested: bool,
}

/// 统一事件泵槽（E-0318 ⑥：`0x6f1e5d90` 19 名事件取值；过滤单位改走 ctx 槽 7，V3）。
#[derive(Debug, Clone, Default)]
pub struct UnitEventPump {
    pub active: bool,
    pub slots: BTreeMap<String, i32>,
}

/// 动画请求载荷（E-0332 契约 3／⑨：JASS 动画 native 交请求体的输入形——媒体在场侧
/// `world_runtime::unit_anim` 解析候选）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnimRequest {
    /// 请求 id 向量（共核＝JASS 侧分词 id〔表外词取 4〕后接对象数据 animProps 词；槽重发＝标签表快照）。
    pub ids: Vec<u32>,
    /// 请求旗（`SetUnitAnimation` 0／`QueueUnitAnimation` 2／`SetUnitAnimationWithRarity` 稀有度旗 0x10／0x20）。
    pub flag: u32,
    /// 按索引请求的序列号（`SetUnitAnimationByIndex`；记录首 id −2、越界丢弃）。
    pub index: Option<u32>,
    /// 是否经 CUnit 槽 `+0x8c` 进入（主标签重发：标签表已被本调用改写）；假＝共核直交请求体、不写标签表。
    pub via_unit_slot: bool,
}

/// 单位初始化写入的来源面快照（`FUN_6f66c930`；R141/UANIM-EV4 §(六) 勘正读法）。
/// 产品侧 init 块/类型表项无承载＝登记时显式交入；**缺省零＝安全近似非真值**
/// （块+0x184/0x188＝帧栈残留拷贝——R141 静态定谳填充站零；块+0x6c 真值＝`FUN_6f65b3c0(记录)`
/// 类型表项，深体未转录＝显式输入沿留）。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct UnitBirthInit {
    /// init 块 `+0x184`（→ `[unit+0x2f8]`）。
    pub block_184: f32,
    /// init 块 `+0x188`（→ `[unit+0x2fc]`）。
    pub block_188: f32,
    /// **init 块 `+0x6c`**（→ `[unit+0x1fc]`；站 0x6f66cda7..cdac）＝`FUN_6f65b3c0(记录)`
    /// 返回值（类型表项——R141 勘正「移动记录+0x6c」读法；后续选择子链＝
    /// `unit_anim::switch::side_type_selector`→`movement_record_apply_slot`）。
    pub block_6c: u32,
    /// `[unit+0x280]` bit4（`FUN_6f679fd0(记录)`）。
    pub bit4_set: bool,
}

/// 出生→站立待施加的登记载荷（创建站→呈现宿主桥；E-0336 增补（一）：
/// 凡经共享建单位体 `FUN_6f65a140` 的创建路径都在初始化体尾段触发出生→站立(record, birth=1, ubersplat=1)——
/// 站 `0x6f66ceb9`）。与 [`AnimRequest`] 分立：出生→站立不是 JASS 动画 native 语义，加字段会改既有契约形
/// 与全部构造点（UANIM-W4 消费注记二「请求桥二选一」＝并列生命周期请求队列）。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct UnitBirthStandPending {
    /// 初始化写入来源面（同体 `FUN_6f66c930` 的写方，随出生→站立同站登记）。
    pub init: UnitBirthInit,
}

/// 边界调用事件记录（保留原版调用序与载荷，供诊断与单测对拍）。
#[derive(Debug, Clone, PartialEq)]
pub enum UnitBoundaryEvent {
    InterruptMove {
        unit: i32,
        arg: i32,
    },
    MoveOrder10 {
        unit: i32,
        x: f32,
        y: f32,
        args: [i32; 8],
    },
    DirectPosWrite {
        unit: i32,
        x: f32,
        y: f32,
        z: f32,
    },
    SetFacing {
        unit: i32,
        rad: f32,
        flag: i32,
    },
    SetFlyHeight {
        unit: i32,
        clamped_height: f32,
        rate: f32,
        selector: i32,
    },
    SetPathing {
        unit: i32,
        flag: bool,
    },
    SetLife {
        unit: i32,
        life: f32,
    },
    SetInvulnerable {
        unit: i32,
        flag: bool,
    },
    PauseUnit {
        unit: i32,
        flag: bool,
    },
    ConstructionProgress {
        unit: i32,
        clamped: u32,
    },
    SuspendDecay {
        unit: i32,
        suspend: bool,
        dispatched_msg: Option<u32>,
    },
    FoodDelta {
        unit: i32,
        owner_slot: i32,
        delta: i32,
    },
    DamagePoint {
        unit: i32,
        deferred: bool,
        delay: f32,
        radius: f32,
        x: f32,
        y: f32,
        amount: f32,
        attack: bool,
        ranged: bool,
        attack_type: i32,
        damage_type: i32,
        weapon_type: i32,
    },
    DamageTarget {
        unit: i32,
        target_widget: i32,
        amount: f32,
        attack: bool,
        ranged: bool,
        attack_type: i32,
        damage_type: i32,
        weapon_type: i32,
    },
    VertexColorNotify {
        unit: i32,
        argb: u32,
    },
    AddIndicator {
        unit: i32,
        argb: u32,
    },
    SetColor {
        unit: i32,
        color_id: i32,
    },
    SetScale {
        unit: i32,
        x: f32,
        y: f32,
        z: f32,
    },
    Animation {
        unit: i32,
        queued: bool,
        name: Option<String>,
        index: Option<i32>,
        rarity_flag: u32,
    },
    AnimationProperty {
        unit: i32,
        prop: String,
        add: bool,
    },
    /// 动画请求载荷（E-0332 契约 3／⑨；模型无关——媒体在场侧解析候选）。
    AnimRequest {
        unit: i32,
        request: AnimRequest,
    },
    LookAt {
        unit: i32,
        bone: String,
        target_unit: i32,
        offset: [f32; 3],
    },
    ResetLookAt {
        unit: i32,
    },
    ShowUnit {
        unit: i32,
        show: bool,
    },
    StockOp {
        unit: Option<i32>,
        unit_id: i32,
        current: i32,
        max: i32,
        remove: bool,
    },
    TypeSlots {
        unit: i32,
        slots: i32,
    },
    RemoveBuffs {
        unit: i32,
        stack_args: [i32; 9],
    },
    SleepOp {
        unit: i32,
        perm: bool,
        flag: bool,
        tail_va: Option<u32>,
    },
    WakeUp {
        unit: i32,
        arg0: i32,
        arg1: i32,
    },
    GroupEnumBoundary {
        group: i32,
        kind: &'static str,
        count_limit: Option<i32>,
    },
    RestoreUnitRequest {
        cache: i32,
        mission_key: String,
        key: String,
        stored_unit: i32,
        player_slot: i32,
        x: f32,
        y: f32,
        z: f32,
        facing_rad: f32,
    },
    PlaceRandomUnitRequest {
        pool: i32,
        player_slot: i32,
        x: f32,
        y: f32,
        facing_rad: f32,
    },
    Rescuable {
        unit: i32,
        player_slot: i32,
        flag: bool,
    },
    RescueRange {
        unit: i32,
        range: f32,
    },
    PlayerUnitsOwnerRequest {
        player_slot: i32,
        new_owner: i32,
    },
    TimedLifeAdjacent {
        unit: i32,
        buff_id: i32,
        duration: f32,
        food_delta: Option<i32>,
    },
}

/// T01–T27 真字节向量调用步迹（用于对拍原版门→vt→内核顺序与实参）。
#[derive(Debug, Clone, PartialEq)]
pub struct KernelTraceEntry {
    pub site: &'static str,
    pub target_va: u32,
    pub this_handle: i32,
    pub args: Vec<u32>,
}

/// 可选调用步迹记录器（`None` 时零开销，`Some` 时逐跳记录 T01–T27 对拍轨迹）。
#[derive(Debug, Clone, Default)]
pub struct UnitKernelTrace {
    pub steps: Vec<KernelTraceEntry>,
}

impl UnitKernelTrace {
    pub fn push(&mut self, site: &'static str, target_va: u32, this_handle: i32, args: &[u32]) {
        self.steps.push(KernelTraceEntry {
            site,
            target_va,
            this_handle,
            args: args.to_vec(),
        });
    }
}

/// 单位属性子域聚合根（挂在 `TickExecCore` 上）。
#[derive(Debug, Clone)]
pub struct UnitAttrState {
    pub records: BTreeMap<i32, UnitAttrRecord>,
    pub type_data: BTreeMap<i32, UnitTypeDataFace>,
    pub all_stock: BTreeMap<i32, (i32, i32)>,
    pub unit_pools: BTreeMap<i32, UnitPoolRecord>,
    next_pool_handle: i32,
    pub event_pump: UnitEventPump,
    pub events: Vec<UnitBoundaryEvent>,
    pub id_to_string: BTreeMap<i32, String>,
    /// ctx 槽栈（E-0318 V3：槽 7＝枚举过滤顶；`0x6f26b980`/`b670`/`b710`）。
    pub ctx_stacks: BTreeMap<i32, Vec<i32>>,
    /// ctx 对象表登记（`0x6f2651d0` 派生面：句柄 → 对象；V5 集结登记不占槽 7）。
    pub ctx_handles: BTreeMap<i32, i32>,
    /// 出生→站立待施加登记（E-0336 增补（一）创建站→呈现宿主桥；句柄升序——取走即清）。
    pub birth_stand_pending: BTreeMap<i32, UnitBirthStandPending>,
    /// 直调共享建单位体（无尾站）出生→站立待施加登记（E-0336 增补（UANIM-EV6）面②
    /// C-EV6-2＋消费注记五沿留⑤接线，2026-12-09 UNIT-ATTR-AEGM-W）：与
    /// [`Self::birth_stand_pending`] 分立的**并行生命周期队列**（先例＝消费注记二
    /// 「并列生命周期请求队列，非 AnimRequest 族」）——`RestoreUnit`
    /// （`0x6f227d20@0x6f227d92` 直调 `FUN_6f65a140`，无 `FUN_6f630f20` 包装、无尾站
    /// `vt[0x8c](4,0,0)`）等无尾站路径专用。呈现宿主按 `request_birth_stand(&media, true)`
    /// 施加（保持深 2、首帧 `birth(0)`＝E3-2 真字节），**绝不**并入包装路径
    /// `create_station`。句柄升序——取走即清。
    pub direct_birth_stand_pending: BTreeMap<i32, UnitBirthStandPending>,
    /// 可选调用轨迹记录（默认关闭，开启后逐调用记录供 T01–T27 检验）。
    pub trace: Option<UnitKernelTrace>,
}

impl Default for UnitAttrState {
    fn default() -> Self {
        Self::new()
    }
}

impl UnitAttrState {
    pub fn new() -> Self {
        Self {
            records: BTreeMap::new(),
            type_data: BTreeMap::new(),
            all_stock: BTreeMap::new(),
            unit_pools: BTreeMap::new(),
            next_pool_handle: UNITPOOL_HANDLE_BASE + 1,
            event_pump: UnitEventPump::default(),
            events: Vec::new(),
            id_to_string: BTreeMap::new(),
            ctx_stacks: BTreeMap::new(),
            ctx_handles: BTreeMap::new(),
            birth_stand_pending: BTreeMap::new(),
            direct_birth_stand_pending: BTreeMap::new(),
            trace: None,
        }
    }

    pub fn record(&self, unit: i32) -> Option<&UnitAttrRecord> {
        self.records.get(&unit)
    }

    pub fn record_or_default_mut(&mut self, unit: i32) -> &mut UnitAttrRecord {
        self.records.entry(unit).or_default()
    }

    pub fn register_type_data(&mut self, unit_id: i32, data: UnitTypeDataFace) {
        self.type_data.insert(unit_id, data);
    }

    pub fn type_data_of(&self, unit_id: i32) -> Option<&UnitTypeDataFace> {
        self.type_data.get(&unit_id)
    }

    pub fn register_id_string(&mut self, unit_id: i32, name: impl Into<String>) {
        self.id_to_string.insert(unit_id, name.into());
    }

    pub fn set_event_pump_active(&mut self, active: bool) {
        self.event_pump.active = active;
    }

    pub fn set_event_slot(&mut self, native_name: &str, value: i32) {
        self.event_pump.active = true;
        self.event_pump.slots.insert(native_name.to_string(), value);
    }

    pub fn clear_event_pump(&mut self) {
        self.event_pump.active = false;
        self.event_pump.slots.clear();
    }

    /// ctx 句柄登记（`0x6f2651d0(ctx, ref, 0)`：对象取其规范句柄并入对象表）。
    pub fn ctx_register_handle(&mut self, obj: i32) -> i32 {
        self.ctx_handles.insert(obj, obj);
        self.push_trace(
            "ctx_handle_register",
            unit_attrs_va::HANDLE_REGISTER,
            obj,
            &[obj as u32],
        );
        obj
    }

    /// ctx 槽压（`0x6f26b980`：先经 `0x6f2651d0` 派生句柄再入栈）。
    pub fn ctx_push(&mut self, slot: i32, obj: i32) -> i32 {
        let handle = self.ctx_register_handle(obj);
        self.ctx_stacks.entry(slot).or_default().push(handle);
        self.push_trace(
            "ctx_slot_push",
            unit_attrs_va::CTX_SLOT_PUSH,
            obj,
            &[slot as u32, handle as u32],
        );
        handle
    }

    /// ctx 槽顶读（`0x6f26b670`：`[基址 + 计数*4 − 4]`；空栈返回 0）。
    pub fn ctx_top(&mut self, slot: i32) -> i32 {
        let value = self
            .ctx_stacks
            .get(&slot)
            .and_then(|s| s.last())
            .copied()
            .unwrap_or(0);
        self.push_trace(
            "ctx_slot_top",
            unit_attrs_va::CTX_SLOT_TOP,
            0,
            &[slot as u32, value as u32],
        );
        value
    }

    /// ctx 槽弹（`0x6f26b710(slot, flag)`：`flag != 0` 时 `0x6f2662e0` 释放句柄）。
    pub fn ctx_pop(&mut self, slot: i32, release: bool) -> i32 {
        let value = self
            .ctx_stacks
            .get_mut(&slot)
            .and_then(|s| s.pop())
            .unwrap_or(0);
        if release && value != 0 {
            self.ctx_handles.remove(&value);
        }
        self.push_trace(
            "ctx_slot_pop",
            unit_attrs_va::CTX_SLOT_POP,
            0,
            &[slot as u32, u32::from(release), value as u32],
        );
        value
    }

    /// `GetUnitRallyUnit 0x6f1e6530` 集结链（V5）：关键值 `0x6f3f8250(0,0,1,1)`
    /// → 对象 `0x6f46f440` → 引用 `0x6f3fa1f0` → 有效门 `0x6f037810` → ctx 取
    /// `0x6f1c3200` → 登记 `0x6f2651d0`（**不占槽 7**）→ 返回句柄。
    pub fn rally_ctx_chain(&mut self, unit: i32, obj: i32) -> i32 {
        self.push_trace("rally_key", unit_attrs_va::RALLY_KEY, unit, &[0, 0, 1, 1]);
        self.push_trace("rally_obj", unit_attrs_va::RALLY_OBJ, unit, &[obj as u32]);
        self.push_trace("rally_ref", unit_attrs_va::RALLY_REF, obj, &[]);
        self.push_trace("rally_valid", unit_attrs_va::RALLY_VALID, obj, &[]);
        self.push_trace("ctx_get", unit_attrs_va::CTX_GET, 0, &[0x6fbe_4238]);
        self.ctx_register_handle(obj)
    }

    pub fn create_unit_pool(&mut self) -> i32 {
        let handle = self.next_pool_handle;
        self.next_pool_handle += 1;
        self.unit_pools.insert(
            handle,
            UnitPoolRecord {
                handle,
                entries: Vec::new(),
                destroy_requested: false,
            },
        );
        handle
    }

    pub fn unit_pool(&self, handle: i32) -> Option<&UnitPoolRecord> {
        self.unit_pools
            .get(&handle)
            .filter(|p| !p.destroy_requested)
    }

    pub fn unit_pool_mut(&mut self, handle: i32) -> Option<&mut UnitPoolRecord> {
        self.unit_pools
            .get_mut(&handle)
            .filter(|p| !p.destroy_requested)
    }

    pub fn enable_trace(&mut self) {
        self.trace = Some(UnitKernelTrace::default());
    }

    pub fn take_trace(&mut self) -> Vec<KernelTraceEntry> {
        self.trace
            .as_mut()
            .map(|t| std::mem::take(&mut t.steps))
            .unwrap_or_default()
    }

    pub(crate) fn push_trace(
        &mut self,
        site: &'static str,
        target_va: u32,
        this_handle: i32,
        args: &[u32],
    ) {
        if let Some(trace) = self.trace.as_mut() {
            trace.push(site, target_va, this_handle, args);
        }
    }

    pub(crate) fn push_event(&mut self, ev: UnitBoundaryEvent) {
        self.events.push(ev);
    }

    /// 取走队列内全部 [`UnitBoundaryEvent::AnimRequest`]（E-0332 消费注记二：呈现侧媒体在场面的取用口）。
    /// 只取该族、按入队序返回 `(单位, 载荷)`；其余事件族**原序留在队列**（既有读取面不受影响）。
    pub fn take_anim_requests(&mut self) -> Vec<(i32, AnimRequest)> {
        let mut out = Vec::new();
        let mut keep = Vec::with_capacity(self.events.len());
        for ev in self.events.drain(..) {
            match ev {
                UnitBoundaryEvent::AnimRequest { unit, request } => out.push((unit, request)),
                other => keep.push(other),
            }
        }
        self.events = keep;
        out
    }

    /// 出生→站立待施加登记（E-0336 增补（一）创建站：初始化体尾段站 `0x6f66ceb9`＝出生→站立(record,1,1)；
    /// 同体初始化写方随登记携带）。同句柄重登记以最新载荷覆盖。
    pub fn mark_birth_stand_pending(&mut self, unit: i32, pending: UnitBirthStandPending) {
        self.birth_stand_pending.insert(unit, pending);
    }

    /// 取走全部出生→站立待施加登记（句柄升序；取走即清——呈现宿主取用口）。
    pub fn take_birth_stand_pending(&mut self) -> Vec<(i32, UnitBirthStandPending)> {
        std::mem::take(&mut self.birth_stand_pending)
            .into_iter()
            .collect()
    }

    /// 直调无尾站出生→站立登记（E-0336 增补（UANIM-EV6）面② C-EV6-2＋消费注记五沿留⑤
    /// 接线；登记站＝`TickExecCore::mark_direct_birth_station`——`RestoreUnit` 等直调
    /// `FUN_6f65a140` 无尾站路径）。同句柄重登记以最新载荷覆盖。
    pub fn mark_direct_birth_stand_pending(&mut self, unit: i32, pending: UnitBirthStandPending) {
        self.direct_birth_stand_pending.insert(unit, pending);
    }

    /// 取走全部直调无尾站登记（句柄升序；取走即清——呈现宿主取用口）。
    pub fn take_direct_birth_stand_pending(&mut self) -> Vec<(i32, UnitBirthStandPending)> {
        std::mem::take(&mut self.direct_birth_stand_pending)
            .into_iter()
            .collect()
    }

    /// 校验 CUnit tag 门（11 个 tag 校验体共用：`+0x0c == 0x2b61676c`）。
    pub fn check_tag_gate(&mut self, unit: i32) -> bool {
        let ok = self
            .records
            .get(&unit)
            .map_or(true, |r| r.tag_magic == UNIT_TAG_MAGIC);
        self.push_trace(
            "gate_tag",
            unit_attrs_va::GATE_UNIT_TAG,
            unit,
            &[if ok { 1 } else { 0 }],
        );
        ok
    }
}

/// 在 140 名权威表中按名查找。
pub fn lookup_unit_attr_native(name: &str) -> Option<&'static UnitAttrNativeSpec> {
    UNIT_ATTRS_NATIVES
        .binary_search_by_key(&name, |e| e.name)
        .ok()
        .map(|idx| &UNIT_ATTRS_NATIVES[idx])
}
