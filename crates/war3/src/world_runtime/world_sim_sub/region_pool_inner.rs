//! 区域条目池内层闭环（E-0231 增补（WSIM-EV7 R237）§WS25 消费；对局台账 R238
//! WSIM-W5 纯消费写码窗 2026-12-11——零 REA job、零新 E-ID、零 War3.exe
//! 启动/attach、零运行期探针、零视觉判读）。
//!
//! 权威面＝`docs/evidence/e0231.md`「增补（WSIM-EV7·R237）」§WS25；期望值源＝
//! `evidence/summaries/e0231-ev7-static.txt`（sha256 `29646bd8…d457a`，90/90
//! 双跑同哈希）；探针 `evidence/parsers/probe_e0231ev7_static.py`；raw 四件
//! `evidence/raw/out-20261211111221-ws16l-ev7a-poolinner-ynkq.json`／
//! `out-20261211111342-ws16m-ev7b-poolvt-3q7e.json`／
//! `out-20261211111436-ws16n-ev7c-vt0c-return-0tr2.json`／
//! `out-20261211111521-ws16o-ev7d-tailtarget-afbz.json`（subject.sha256＝
//! Game.dll `e04d1716…0c3a`）。
//!
//! # WS25 取舍（纯登记面——引擎容器域不建模，维持 R231/R233 取舍）
//!
//! - **CPmRegion@NIpse 池对象构造体** `FUN_6f0f8930`（体级首开；**勘正**：
//!   WS21/R236「挂链」记法系 caller 侧误读——本体系构造体非挂链体）；
//! - **池取原语简形兄弟体** `FUN_6f0fa2d0`（零引用孤儿体）；
//! - **分配器在档 join**：`FUN_6f04d150`＝CDataAllocator::Allocate＝E-0017／
//!   E-0055／E-0115／E-0133 早档命中即引零重证（R232/R236 沿留「分配器体
//!   未开」实为查库缺口非证据空洞）；
//! - **[`FN_MGR_SLOT234_GETTER`]**（`FUN_6f108190`＝`[CIpse+0x234]` getter）与
//!   读方族 11 站＝Agile 空间查询域定性；
//! - **CPmRegion vftable 八槽＋vt+0x0c 纯尾跳 thunk＋句柄绑定体**——WS21 请求
//!   描述符 +0x24/+0x28 请求键的消费语义闭环；
//! - **工厂臂字节级**（E-0250G 分派臂站 `0x6f10210c` 补钉）。
//!
//! # raw 对读补记候选（本窗登记；事实行归取证窗裁决）
//!
//! - `FUN_6f0fa2d0` 分配失败支（分配基＝−4）经站 `0x6f0fa2f4` JZ 落共用尾
//!   `0x6f0fa30c`——**`INC [池+0x18]` 照走后返 0**（raw ws16n [2] asm＋[0]
//!   伪码双证；详情档 WS25 仅记「→返 0」）；
//! - `FUN_6f1a79b0` 在绑定体内为**单站 `0x6f1a7720` 双进站**：−2 键支直落
//!   ＋实值键支 `[+0x28]==−1` 经 `0x6f1a773d` JZ 回跳（raw ws16o [1] asm＋
//!   [0] 伪码双证；详情档仅挂 −2 键支下）；
//! - 读方族代表双体伪码均经 `FUN_6f041860`→`FUN_6f041c60`（＝
//!   [`QUERY_CELL_BOUNDS_FN_JOIN`] 同址）出格区间写 `[q+0x24..+0x30]`
//!   （raw ws16m [2]）。
//!
//! # 未决/沿留（不越证）
//!
//! - `FUN_6f1ae1c0`（句柄分配原语）/`FUN_6f1a79b0` 体未开（句柄域＝E-0267／
//!   E-0250G 交界）；CPmRegion vt 余七槽体未逐；读方族十函数全域逐体＝面外；
//! - `[CIpse+0x234]` 槽业务名未钉；池释放侧 freelist 回插体未逐；
//! - 两池类属对合未取证：CPmRegion@NIpse 池（`FUN_6f0f8fe0`，标签
//!   `0x6fb7e7f0`）与 E-0267 条目池 `FUN_6f0fa290`（标签
//!   `s___AV__CSiRequest_VCProximityMap__6fb7e7b4`）同形相异标签——不并称。

use crate::world_runtime::player_trig_geom::geom_region::{
    LgaResolveChainStations, RegionWriteChainStations,
};

// ── WS25·CPmRegion@NIpse 池对象构造体（FUN_6f0f8930——「挂链」记法勘正） ──

/// CPmRegion@NIpse 池对象构造体（FUN_6f0f8930；体级首开 WS25）。
///
/// **勘正**：WS21/R236 记法「FUN_6f0f8930 挂链」系 caller 侧误读——本体系
/// 构造体非挂链体（R236 旧常量名 `FN_POOL_LINK` 于 R238 正名为本常量）。
/// `MOV EAX,ECX` 返 this（站 `0x6f0f8937`）。
pub const FN_POOL_OBJECT_CTOR: u32 = 0x6f0f_8930;
/// 构造体体长（86B；体域 [0x6f0f8930,0x6f0f8986)）。
pub const POOL_OBJECT_CTOR_SIZE: u32 = 86;
/// 构造体返回站（`RET`）。
pub const POOL_OBJECT_CTOR_RET_STATION: u32 = 0x6f0f_8985;
/// 构造体 callers 恰二（摘要 S5 序：借出新建支＋池取简形兄弟体）。
pub const POOL_OBJECT_CTOR_CALLERS: [u32; 2] =
    [super::region_pool::FN_POOL_POP, FN_POOL_TAKE_SIMPLE];
/// `NIpse::CPmRegion::vftable`（构造体 vt 存储值；八槽见
/// [`CPMREGION_VFTABLE_SLOTS`]）。
pub const CPMREGION_VFTABLE: u32 = 0x6f96_0008;
/// 构造体 vt 存储站（`MOV [ECX],0x6f960008`）。
pub const POOL_OBJECT_CTOR_VT_STATION: u32 = 0x6f0f_895c;
/// 构造体 dword 存储数（含 vt 存储；摘要 S1 `store_count`）。
pub const POOL_OBJECT_CTOR_STORE_COUNT: u32 = 12;
/// 构造体 −1 哨兵值。
pub const POOL_OBJECT_CTOR_SENTINEL: u32 = 0xffff_ffff;
/// −1 哨兵槽对（in_ECX[5]/[6]＝+0x14/+0x18）——与句柄绑定体
/// [`BIND_OBJ_HANDLE_SLOT`]/[`BIND_OBJ_SEQ_SLOT`] 同槽（vt+0x0c thunk 进站
/// ECX＝本类对象）。
pub const POOL_OBJECT_CTOR_SENTINEL_SLOTS: [u32; 2] = [0x14, 0x18];
/// −1 哨兵存储站对。
pub const POOL_OBJECT_CTOR_SENTINEL_STATIONS: [u32; 2] = [0x6f0f_894e, 0x6f0f_8955];
/// 构造体零清槽（9 槽：+0x04..+0x10／+0x1c..+0x28／+0x34；站序同
/// [`POOL_OBJECT_CTOR_ZERO_STATIONS`]）。
pub const POOL_OBJECT_CTOR_ZERO_SLOTS: [u32; 9] =
    [0x4, 0x8, 0xc, 0x10, 0x1c, 0x20, 0x24, 0x28, 0x34];
/// 构造体零清站（9 站；raw ws16l [1] asm 序）。
pub const POOL_OBJECT_CTOR_ZERO_STATIONS: [u32; 9] = [
    0x6f0f_8930,
    0x6f0f_8939,
    0x6f0f_8940,
    0x6f0f_8947,
    0x6f0f_8962,
    0x6f0f_8969,
    0x6f0f_8970,
    0x6f0f_8977,
    0x6f0f_897e,
];
/// 构造不清槽（+0x2c/+0x30——与 `FUN_6f0f8fe0` 的 +0x8/+0xc 零清并读＝
/// 两槽无清零方在档，观察登记；偏移 join：WS18 CSiRequest 模板装填直写槽
/// `CSI_REQUEST_SLOT_MGR`=0x2c／`CSI_REQUEST_SLOT_LGA_OBJ`=0x30——
/// 观察登记，语义归取证窗）。
pub const POOL_OBJECT_CTOR_UNCLEARED_SLOTS: [u32; 2] = [0x2c, 0x30];

// ── WS25·池取原语简形兄弟体（FUN_6f0fa2d0——零引用孤儿） ──

/// CPmRegion 池取原语简形兄弟体（FUN_6f0fa2d0；`FUN_6f0f8fe0` 的无附加
/// 变体：无特征字写、无虚调）。
///
/// freelist `[池+0x14]` 弹出（非空→`[池+0x14]=*EDI`）／空则
/// `FUN_6f04d150([EBP+8],s___AVCPmRegion_NIpse___6fb7e7f0,−2)`→
/// [`FN_POOL_OBJECT_CTOR`] 构造→`[池+0x18]++`；**返回＝分配基+0x4＝对象
/// 指针**（池节点带 4B 空闲链头域＝E-0115「节点+0 复用为空闲链域」对合）；
/// 分配失败哨兵 −4→返 0；**callers=[]／xrefs=[]＝零引用孤儿体**（疑遗留
/// 构建变体，零运行期进站证据）。
pub const FN_POOL_TAKE_SIMPLE: u32 = 0x6f0f_a2d0;
/// 简形体体长（72B；体域 [0x6f0fa2d0,0x6f0fa318)）。
pub const POOL_TAKE_SIMPLE_SIZE: u32 = 72;
/// 简形体孤儿判据（`procedure_callers`=[] ∧ `xrefs`=[] 双验）。
pub const POOL_TAKE_SIMPLE_ORPHAN: bool = true;
/// freelist 头装载站（`MOV EDI,[ESI+0x14]`）。
pub const POOL_TAKE_SIMPLE_FREE_LOAD_STATION: u32 = 0x6f0f_a2d7;
/// 分配实参压栈站（`PUSH -0x2`／`PUSH 0x6fb7e7f0`）。
pub const POOL_TAKE_SIMPLE_ALLOC_TAG_STATIONS: [u32; 2] = [0x6f0f_a2de, 0x6f0f_a2e0];
/// 分配调用站（`CALL 0x6f04d150`）。
pub const POOL_TAKE_SIMPLE_ALLOC_CALL_STATION: u32 = 0x6f0f_a2e8;
/// 分配基 −4 判别站（`LEA ECX,[EDI+0x4]`／`TEST ECX,ECX`／`JZ 0x6f0fa30c`）。
pub const POOL_TAKE_SIMPLE_FAIL_TEST_STATIONS: [u32; 3] = [0x6f0f_a2ef, 0x6f0f_a2f2, 0x6f0f_a2f4];
/// 构造调用站（`CALL 0x6f0f8930`）。
pub const POOL_TAKE_SIMPLE_CTOR_STATION: u32 = 0x6f0f_a2f6;
/// 借出计数自增站对（`INC [ESI+0x18]`：新建支 `0x6f0fa2fb`／共用尾
/// `0x6f0fa30c`——弹出支与**分配失败支**同落共用尾＝raw 对读补记候选）。
pub const POOL_TAKE_SIMPLE_COUNT_STATIONS: [u32; 2] = [0x6f0f_a2fb, 0x6f0f_a30c];
/// 返回站对（`RET 0x4`：新建支／共用尾）。
pub const POOL_TAKE_SIMPLE_RET_STATIONS: [u32; 2] = [0x6f0f_a304, 0x6f0f_a315];
/// 对象在池节点内的偏移（`LEA EAX,[EDI+0x4]`＝分配基+4）。
pub const POOL_OBJECT_OFFSET_IN_NODE: u32 = 0x4;
/// 分配失败哨兵（分配基＝−4；+4 后恰 0＝返 0 判别形）。
pub const POOL_ALLOC_FAIL_BASE: u32 = 0xffff_fffc;
/// 池对象 RTTI 名串地址（`s___AVCPmRegion_NIpse___6fb7e7f0`）。
pub const POOL_OBJECT_RTTI_ADDR: u32 = 0x6fb7_e7f0;

// ── WS25·分配器在档 join（FUN_6f04d150＝CDataAllocator::Allocate） ──

/// 池标签分配原语在档身份（E-0017／E-0055／E-0115／E-0133 命中即引零重证）：
/// `FUN_6f04d150`＝`CDataAllocator::Allocate`——
/// `Ordinal_401(count*size+4,tag,"CDataAllocator.cpp",0x98)`＋空闲链弹出／
/// 空池扩容＋可选 memset（池标签分配原语全库同族）。地址＝
/// `super::region_pool::FN_POOL_ALLOC_NEW`。
pub const DATA_ALLOCATOR_SOURCE_FILE: &str = "CDataAllocator.cpp";
/// `Ordinal_401` 行号实参。
pub const DATA_ALLOCATOR_SOURCE_LINE: u32 = 0x98;
/// 池节点头域字节数（分配量 `count*size+4` 的 +4＝节点+0 空闲链域，E-0115）。
pub const DATA_ALLOC_NODE_HEADER_BYTES: u32 = 4;
/// 池标签分配 −2 形（`FUN_6f04d150(…,0xfffffffe)`）。
pub const DATA_ALLOC_TAG_NEG2: u32 = 0xffff_fffe;
/// 同模板池取体族 join（跨域命中即引——R237「沿留『体未开』先全库查」教训）：
/// CAgentBaseAbs q 池取体 `FUN_6f03a170`（E-0211 增补Z；blight_core 在档）与
/// CPmRegion 池弹出体 `FUN_6f0f8fe0` 容器槽同位（+0x14 空闲链／+0x18／+0x1c；
/// 特征字槽偏相异——q={+0xc,+0x10} '+agl'/'+'aga' vs CPmRegion={+0x10,+0x14}
/// 'amp^'/'rmp^'，各域各注其址）。
pub const SAME_TEMPLATE_POOL_TAKE_JOIN: u32 =
    crate::world_runtime::player_trig_geom::blight_core::FN_LEND_Q_FREE_POP_6F03A170;
/// 同模板容器槽位三联（q 池 `Q_FREE_CHAIN_SLOT`/`Q_COUNT_SLOT`/`Q_LIVE_SLOT`
/// ＝本池 `super::region_pool` 的 `POOL_FREELIST_SLOT`/`POOL_LENT_COUNT_SLOT`/
/// `POOL_INUSE_COUNT_SLOT`）。
pub const SAME_TEMPLATE_CONTAINER_SLOTS: [u32; 3] = [
    crate::world_runtime::player_trig_geom::blight_core::Q_FREE_CHAIN_SLOT,
    crate::world_runtime::player_trig_geom::blight_core::Q_COUNT_SLOT,
    crate::world_runtime::player_trig_geom::blight_core::Q_LIVE_SLOT,
];

// ── WS25·[CIpse+0x234] getter 与读方族（FUN_6f108190） ──

/// `[ECX+0x234]` getter（FUN_6f108190；7B `MOV EAX,[ECX+0x234]; RET`——站
/// `0x6f108190`/`0x6f108196`；与 `FUN_6f108280`＝[+0x238] 相邻槽对）。
///
/// R236 旧常量名 `FN_REQUEST_MGR_RESOLVE`（「请求管理器解析体·体未开」）于
/// R238 正名——WS21 双请求面：请求 1 经本 getter 取 `[CIpse+0x234]`、请求 2
/// 经 `FUN_6f108280` 取 `[CIpse+0x238]`；槽业务名未钉（沿留）。callers 恰
/// 11＝[`QUERY_MGR_GETTER_CALLERS`]（十函数族＋复位体）＝**Agile 空间查询域
/// 定性**。
pub const FN_MGR_SLOT234_GETTER: u32 = 0x6f10_8190;
/// getter 体长（7B；体域 [0x6f108190,0x6f108197)）。
pub const MGR_SLOT234_GETTER_SIZE: u32 = 7;
/// getter 槽偏移（`[ECX+0x234]`）。
pub const MGR_QUERY_SLOT: u32 = 0x234;
/// getter callers 恰 11（摘要 S2 序：`[0x6f03f9c0..0x6f0413e0]` 十函数族＋
/// `FUN_6f10b490` 复位体）。
pub const QUERY_MGR_GETTER_CALLERS: [u32; 11] = [
    0x6f03_f9c0,
    0x6f03_fc80,
    0x6f03_ff30,
    0x6f04_0200,
    0x6f04_04a0,
    0x6f04_0730,
    0x6f04_09d0,
    0x6f04_0d20,
    0x6f04_1060,
    0x6f04_13e0,
    0x6f10_b490,
];
/// 读方族成员数（callers 11 − 复位体 1＝十函数族；全域逐体＝面外）。
pub const QUERY_FAMILY_FUNCTION_COUNT: u32 = 10;
/// 读方族代表体一：查询对象创建支（FUN_6f03f9c0；699B）——
/// `DAT_6fbb82bc+0x5c/0x64/0x60` 数组管理＋`Ordinal_403(…,−2)` 释放重整＋
/// div32 位门＋软加 `FUN_6f0529d0`。
pub const FN_QUERY_OBJECT_CREATE: u32 = 0x6f03_f9c0;
/// 读方族代表体二：查询矩形量化支（FUN_6f0413e0；941B）——in_ECX 四 float
/// min/max 选择→soft_sub×4（`DAT_6fbb82bc+0x6c/0x70` 交替）→div32 位门×4
/// （`'05000080fd'` 内联族在册成员）→`FUN_6f052f30` trunc×4。
pub const FN_QUERY_RECT_QUANTIZE: u32 = 0x6f04_13e0;
/// AgileAgentQuery 数组 RTTI 名 token（代表体一释放重整站）。
pub const AGILE_AGENT_QUERY_RTTI: &str = "s__PAVAgileAgentQuery___6fb7a8c0";
/// 读方族代表体伪码内格区间出参核（`FUN_6f041c60`——与区域写链
/// `FN_WORLD_TO_CELL_BOUNDS` 同址 join；raw ws16m [2] 对读）。
pub const QUERY_CELL_BOUNDS_FN_JOIN: u32 = RegionWriteChainStations::FN_WORLD_TO_CELL_BOUNDS;

// ── WS25·CPmRegion vftable 八槽＋vt+0x0c 尾跳 thunk＋句柄绑定体 ──

/// CPmRegion vftable 八槽（vftable@0x6f960008 的 read_bytes 32B 小端解码；
/// raw ws16m [0]）——vt+0x0c＝槽 3。
pub const CPMREGION_VFTABLE_SLOTS: [u32; 8] = [
    0x6f0f_aaa0,
    0x6f0f_9eb0,
    0x6f0f_8f20,
    0x6f0f_90e0,
    0x6f0f_9210,
    0x6f03_a750,
    0x6f03_a830,
    0x6f03_a970,
];
/// vftable COL 指针槽（vftable−4＝`[0x6f960004]`）与 COL 地址（read_bytes
/// 4B＝`cc0ca76f`；raw ws16o [4]）。
pub const CPMREGION_VFTABLE_COL_SLOT: u32 = 0x6f96_0004;
pub const CPMREGION_VFTABLE_COL: u32 = 0x6fa7_0ccc;
/// 池臂虚调槽（`[对象vt+0x0c]`——池 RTTI＝CPmRegion@NIpse 单类，R232/R236
/// 「vt+0x0c 逐类」收口为此一槽）。
pub const CPMREGION_POOL_ARM_VT_OFFSET: u32 = 0xc;
/// vt+0x0c 槽函数＝纯尾跳 thunk（FUN_6f0f90e0；9B `PUSH EBP/MOV EBP,ESP/
/// POP EBP/JMP→FUN_6f1a76f0`——E-0269 native 包装同款壳形）。
pub const FN_CPMREGION_VT0C_THUNK: u32 = 0x6f0f_90e0;
/// thunk 体长（9B）。
pub const VT0C_THUNK_SIZE: u32 = 9;
/// thunk 四站（raw ws16n [1] asm）。
pub const VT0C_THUNK_STATIONS: [u32; 4] = [0x6f0f_90e0, 0x6f0f_90e1, 0x6f0f_90e3, 0x6f0f_90e4];
/// 句柄绑定体（FUN_6f1a76f0；153B）——thunk 尾跳目标；ECX=绑对象/栈参=
/// 描述符（`[EBP+8]`，`RET 0x4`）。
pub const FN_HANDLE_BIND: u32 = 0x6f1a_76f0;
/// 绑定体体长（153B；体域 [0x6f1a76f0,0x6f1a7789)）。
pub const HANDLE_BIND_SIZE: u32 = 153;
/// 绑定体 callers 恰 12（句柄绑定共享体；池臂 thunk 为其一进站——摘要 S10 序）。
pub const HANDLE_BIND_CALLERS: [u32; 12] = [
    0x6f0f_44b0,
    0x6f0f_9040,
    0x6f0f_90e0,
    0x6f0f_deb0,
    0x6f10_8980,
    0x6f10_9f60,
    0x6f10_f090,
    0x6f11_27b0,
    0x6f11_5f90,
    0x6f11_6060,
    0x6f11_60e0,
    0x6f11_e080,
];
/// 绑对象句柄槽／序号槽（`[obj+0x14]`/`[obj+0x18]`——与构造体 −1 哨兵槽对
/// [`POOL_OBJECT_CTOR_SENTINEL_SLOTS`] 同槽）。
pub const BIND_OBJ_HANDLE_SLOT: u32 = 0x14;
pub const BIND_OBJ_SEQ_SLOT: u32 = 0x18;
/// 描述符请求键槽／序号槽（栈参 `+0x24`/`+0x28`——＝WS21 复位体请求描述符
/// `PROXY_DESC_SLOT_24`/`PROXY_DESC_SLOT_28` 同偏：描述符正是本绑定体的
/// 请求键域）。
pub const BIND_DESC_KEY_SLOT: u32 = 0x24;
pub const BIND_DESC_SEQ_SLOT: u32 = 0x28;
/// 请求键 −2（复登记支：`FUN_6f1ae1c0(对象,1,−1)`＋`FUN_6f1a79b0`）——＝
/// 复位体 `[+0x24]=bit31?−2:−1` 的 bit31 置支值。
pub const BIND_KEY_REREGISTER: u32 = 0xffff_fffe;
/// 请求键 −1（等价零描述符：新句柄支 `FUN_6f1ae1c0(对象,0,−1)`＋序数
/// 计数器分配）——＝复位体 bit31 清支值。
pub const BIND_KEY_NEW_HANDLE: u32 = 0xffff_ffff;
/// 句柄分配原语（FUN_6f1ae1c0；体未开＝沿留——句柄域 E-0267/E-0250G 交界）。
pub const FN_HANDLE_ALLOC: u32 = 0x6f1a_e1c0;
/// 句柄分配调用站恰三（−2 键支／实值键支／零描述符·−1 键支）。
pub const HANDLE_ALLOC_CALL_STATIONS: [u32; 3] = [0x6f1a_7716, 0x6f1a_772f, 0x6f1a_7753];
/// 复登记体（FUN_6f1a79b0；体未开＝沿留）——绑定体内单调用站双进站
/// （−2 键支直落／实值键支 `[+0x28]==−1` 回跳＝raw 对读补记候选）。
pub const FN_HANDLE_REREGISTER: u32 = 0x6f1a_79b0;
/// 复登记体调用站。
pub const HANDLE_REREGISTER_CALL_STATION: u32 = 0x6f1a_7720;
/// 句柄表单例（＝`LgaResolveChainStations::HANDLE_TABLE_SINGLETON` 同址）。
pub const HANDLE_TABLE_SINGLETON_JOIN: u32 = LgaResolveChainStations::HANDLE_TABLE_SINGLETON;
/// 句柄表序数计数器槽对（零描述符/−1 键支尾：句柄值＜0→负域 `[+0x54]`／
/// 否则正域 `[+0x50]` 自增后写 `[obj+0x18]`＝序号——句柄表单例新面槽）。
pub const HANDLE_TABLE_POS_COUNTER_SLOT: u32 = 0x50;
pub const HANDLE_TABLE_NEG_COUNTER_SLOT: u32 = 0x54;
/// 绑定体 `RET 0x4` 恰四站（四支各一；raw ws16o [1] asm）。
pub const HANDLE_BIND_RET_STATIONS: [u32; 4] = [0x6f1a_7728, 0x6f1a_7745, 0x6f1a_7774, 0x6f1a_7786];

// ── WS25·工厂臂字节级（FUN_6f102000 `('amp^','rmp^')` 双键对臂） ──

/// 工厂臂字节窗（read_bytes 40B @0x6f1020ec；raw ws16m [3]）＝(窗基, 字节数)。
pub const FACTORY_ARM_BYTES_WINDOW: (u32, u32) = (0x6f102_0ec, 40);
/// 臂前序 epilogue 返回站（`MOV EAX,[EBP-4]/MOV ESP,EBP/POP EBP/RET`）。
pub const FACTORY_PREV_RET_STATION: u32 = 0x6f102_0f5;
/// 主键比较站（`CMP EAX,0x5e706d61('amp^')`＝池对象默认特征字主键）。
pub const FACTORY_CMP_PRIMARY_STATION: u32 = 0x6f102_0f6;
/// 主键不匹配跳转站（`JNE` rel8 +0x1b→[`FACTORY_MISS_TARGET`]）。
pub const FACTORY_JNE_PRIMARY_STATION: u32 = 0x6f102_0fb;
/// 伴键比较站（`CMP [ECX+4],0x5e706d72('rmp^')`＝默认特征字伴键；ECX+4＝
/// 描述对象伴键槽）。
pub const FACTORY_CMP_SECONDARY_STATION: u32 = 0x6f102_0fd;
/// 伴键不匹配跳转站（`JNE` rel8 +0x12→[`FACTORY_MISS_TARGET`]）。
pub const FACTORY_JNE_SECONDARY_STATION: u32 = 0x6f102_104;
/// 臂值压栈站（`PUSH EDX`——臂值透传为池取原语栈参臂门）。
pub const FACTORY_PUSH_ARM_STATION: u32 = 0x6f102_106;
/// 上下文装载站（`MOV EDX,ECX`——上下文＝描述对象）。
pub const FACTORY_MOV_EDX_CTX_STATION: u32 = 0x6f102_107;
/// 出参槽站（`LEA ECX,[EBP-4]`）。
pub const FACTORY_LEA_OUT_STATION: u32 = 0x6f102_109;
/// 调用站（`CALL` rel32——＝`super::region_pool::FACTORY_DUAL_KEY_SITE`；目标
/// ＝`FN_REGION_POOL_TAKE`）。键对命中即取池对象并以调用方 EDX 为臂（臂≠0
/// →vt+0x0c 句柄绑定）。
pub const FACTORY_CALL_STATION: u32 = 0x6f102_10c;
/// 调用相对位移（rel32＝−39681；`0x6f10210c+5−39681=0x6f0f8610`）。
pub const FACTORY_CALL_REL32: i32 = -39_681;
/// 键对不命中落点（两 `JNE` 同指；`0x6f1020fd+0x1b`＝`0x6f102106+0x12`）。
pub const FACTORY_MISS_TARGET: u32 = 0x6f102_118;
/// 调用后出参装载站（`MOV EAX,[EBP-4]`——池对象指针经出参槽返回）。
pub const FACTORY_OUT_LOAD_STATION: u32 = 0x6f102_111;
