//! 区域条目池内层闭环（E-0231 增补（WSIM-EV7 R237）§WS25＋增补（WSIM-EV8
//! R239）§WS26＋增补（WSIM-EV8B R240）增量消费；对局台账 R238 WSIM-W5 纯消费
//! 写码窗＋R241 WSIM-W6 纯消费写码窗 2026-12-11——零 REA job、零新 E-ID、零
//! War3.exe 启动/attach、零运行期探针、零视觉判读）。
//!
//! 权威面＝`docs/evidence/e0231.md`「增补（WSIM-EV7·R237）」§WS25＋「增补
//! （WSIM-EV8·R239）」§WS26（三 raw 对读候选定谳）＋「增补（WSIM-EV8B·R240）」
//! （候选 b 体级勘正／候选 c 普查收口）＋「增补（WSIM-EV9·R242）」§WS29 ②⑤
//! （内层两件体级＋句柄域内原语对体级——R243 WSIM-W7 消费落注）＋「增补
//! （WSIM-EV10·R244）」§WS30 ⑩⑪（表尾站对字节全等孪生＋前保留区扩容原语
//! 体级＋掩码合成全形——R245 WSIM-W8 消费落注）＋「增补（WSIM-EV11·R246）」
//! §WS31 ③⑤（grow 助体四体＋prov/comp 六汇聚旁站体体级）＋「增补
//! （WSIM-EV12·R248）」§WS32 ①（六旁站调用链新站十件体级——R249 WSIM-W9
//! 消费落注）；期望值源＝
//! `evidence/summaries/e0231-ev7-static.txt`（sha256 `29646bd8…d457a`，90/90）＋
//! `evidence/summaries/e0231-ev8-static.txt`（sha256 `a9178033…a5012`，56/56）＋
//! `evidence/summaries/e0231-ev8b-static.txt`（sha256 `d6b6ae06…5e97`，82/82）＋
//! `evidence/summaries/e0231-ev9-static.txt`（sha256 `d2f37fcf…25a5`，159/159，
//! 四份双跑同哈希）；探针 `evidence/parsers/probe_e0231ev7_static.py`／
//! `probe_e0231ev8_static.py`／`probe_e0231ev8b_static.py`／
//! `probe_e0231ev9_static.py`＋`evidence/parsers/probe_e0231ev10_static.py`
//! （129/129）＋`probe_e0231ev11_static.py`（134/134）＋
//! `probe_e0231ev12_static.py`（64/64）；raw 八件
//! `evidence/raw/out-20261211111221-ws16l-ev7a-poolinner-ynkq.json`／
//! `out-20261211111342-ws16m-ev7b-poolvt-3q7e.json`／
//! `out-20261211111436-ws16n-ev7c-vt0c-return-0tr2.json`／
//! `out-20261211111521-ws16o-ev7d-tailtarget-afbz.json`＋R240 四件
//! `out-20261211131253-ws16p-ev8a-handledomain-7xfa.json`／
//! `out-20261211131258-ws16q-ev8b-lqueue-reg-lp1i.json`／
//! `out-20261211131655-ws16r-ev8c-regface-id-axqx.json`／
//! `out-20261211132553-ws16s-ev8d-provhosts-ja5q.json`＋R242 四件
//! `out-20261211224031-ws16t-ev9a-arms-x8h5.json`／
//! `out-20261211224036-ws16u-ev9b-inner-tjhe.json`／
//! `out-20261211224040-ws16v-ev9c-handle-xstn-kine.json`／
//! `out-20261211224622-ws16w-ev9d-asm-face-i7tz.json`＋R246 五件
//! `out-20261212005044-ws18a-ev11a-provbodies-sz8j.json`／
//! `out-20261212005102-ws18b-ev11b-schedbodies-4vw7.json`／
//! `out-20261212005108-ws18c-ev11c-growhelpers-3kzy.json`／
//! `out-20261212005453-ws18d-ev11d-tailjoin-qr2a.json`／
//! `out-20261212005714-ws18e-ev11e-aggsides-ec5t.json`＋R248 三件
//! `out-20261212013431-ws19a-ev12a-sidebodies-dloy.json`／
//! `out-20261212013436-ws19b-ev12b-callers-vtable-flags-0wqp.json`／
//! `out-20261212013849-ws19c-ev12c-dualwrite-caller-gq4n.json`＋R244 五件
//! `out-20261211234644-ws17a-ev10a-stations-sjk0.json`／
//! `out-20261211234644-ws17b-ev10b-timerface-s0ax.json`／
//! `out-20261211235612-ws17c-ev10c-xrefs-tails-y3ru.json`／
//! `out-20261211235725-ws17d-ev10d-tailasm-fctg.json`／
//! `out-20261212000034-ws17e-ev10e-growasm-c0pn.json`（subject.sha256＝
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
//! # raw 对读补记候选→定谳（R239 WS26 三条裁决＋R240 增量；本窗 R241 消费落注）
//!
//! - **ⓐ 分配失败支共用尾递增**：`FUN_6f0fa2d0` 三条出口（新建成功
//!   `0x6f0fa2fb` INC／freelist 弹出 fall-through／分配失败支站 `0x6f0fa2f4`
//!   JZ 同落共用尾 `0x6f0fa30c`）**全递增 [池+0x18]＝池取请求总次数
//!   （不分成败，非「成功借出计数」）**〔R239 WS26ⓐ 定谳；raw ws16n [2] asm〕
//!   ——见 [`POOL_TAKE_SIMPLE_COUNT_STATIONS`]；
//! - **ⓑ 单站双进站＝两支同形复登记**：`FUN_6f1a79b0` 在绑定体内单站
//!   `0x6f1a7720` 双进站：−2 键支顺序直落＋实值键支 `[描述符+0x28]==−1` 经
//!   `0x6f1a773d` JZ 回跳，序号≠−1 走第三出口（`[obj+0x18]` 序号直写、跳过
//!   复登记）＝「序号槽无描述符指定时复登记」两支同形〔R239 WS26ⓑ 定谳；
//!   raw ws16o [1] asm〕；**体级勘正（R240，裁决归消费窗注释级＝R241 落注）**：
//!   体 54B＝序号补配体——按 `[obj+0x14]` 句柄符号位选正/负序数计数器后置
//!   递增写 `[obj+0x18]`＝**序号计数器分配非表再登记**——见
//!   [`FN_HANDLE_REREGISTER`]；
//! - **ⓒ 汇聚原语定性**：读方族代表双体伪码均 `FUN_6f041860`→`FUN_6f041c60`
//!   （＝[`QUERY_CELL_BOUNDS_FN_JOIN`] 同址）出格区间写 `[q+0x24..+0x30]`
//!   （raw ws16m [2]）；`FUN_6f041860`＝**四分量逐元素软乘原语**（120B；RET
//!   0x4＝ECX 出参/EDX=a[]/栈=b[]；四站软乘 0x6f0527e0〔R65〕），callers 恰
//!   16＝读方族十函数 10/10 全汇聚＋prov/comp 域 6 站＝**汇聚原语非分发站**
//!   〔R239 WS26ⓒ 定谳〕；`FUN_6f041c60`＝格域换算原语**全族直调**（callers
//!   恰 19，前 10＝族全函；非软乘原语中转）＋`FUN_6f041940`＝族私有尾站
//!   （callers 恰＝十函数本身）〔R240 普查收口〕——见 [`FN_QUERY_SOFTMUL`]／
//!   [`QUERY_CELL_BOUNDS_FN_JOIN`]／[`FN_QUERY_FAMILY_TAIL_GATE`]。
//!
//! # 未决/沿留（不越证）
//!
//! - ~~`FUN_6f1ae160`/`FUN_6f1ae240`（句柄分配内原语对：查占/自动分配）体未逐
//!   〔R240 起沿留细一级〕~~／~~`FUN_6f041e30`/`FUN_6f041d60`（查询下发内层
//!   两级）体未逐〔R240〕~~——**WS29 ②⑤（R242）体级收口＝R243 落注**（见
//!   [`FN_HANDLE_ALLOC_PROBE`]/[`FN_HANDLE_ALLOC_AUTO`]/[`FN_QUERY_DISPATCH_INNER`]/[
//!   `FN_QUERY_CELL_WALK`]）；CPmRegion vt 余七槽体未逐；读方族十函数全域逐体＝
//!   面外；
//! - `[CIpse+0x234]` 槽业务名未钉；池释放侧 freelist 回插体未逐；
//! - `FUN_6f041a60` 掩码合成 `[请求+0x44]` 语义名与 `0x10000<<n` 键域归属
//!   （E-0267 §4 邻域）沿留〔R242/R245——全形机械式已落注（WS30 ⑪，emu
//!   5 向量对拍），语义名不取〕；~~表拷贝尾站对 `FUN_6f041f40`/`FUN_6f1092a0`
//!   体未逐；`FUN_6f1a7430`（表扩容原语）在档面未核~~——**WS30 ⑩（R244）
//!   体级收口＝R245 落注**（见 [`FN_STRIDE8_FILL_QUERY`]/[`FN_TABLE_GROW_PRIMITIVE`]）；
//!   ~~R244 沿留新面＝`FUN_6f1a7410`/`6f1a73f0`/`6f1a75c0`（6f1a7430 EH 头/
//!   清零回调三助体）体未逐~~——**WS31 ③（R246）体级收口＝R249 落注**（见
//!   [`FN_GROW_EH_FRAME_HELPER`]/[`FN_GROW_EH_TYPE_HELPER`]/[`TABLE_GROW_ZERO_FILL_FN`] 注）；
//!   ~~`QUERY_SOFTMUL_CROSS_STATIONS` 六旁站体未逐~~——**WS31 ⑤（R246）六体
//!   体级＋WS32 ①（R248）调用链新站体级＝R249 落注**（见「WS31 ⑤ 六汇聚
//!   旁站体＋WS32 ① 调用链」节）；R248 新登记沿留＝6f053a90 软浮点换算对
//!   伴站调用形、6f0fa0c0/6f1b6dd0 内部（E-0267 §4 域界沿守——只登记调用
//!   形）、6f045060 上游 callers、dff0 条件提交体（R246 原样）；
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
/// `0x6f0fa30c`）。**R239 WS26ⓐ 定谳**：三条出口（新建成功／freelist 弹出
/// fall-through／分配失败支 JZ `0x6f0fa2f4`→`0x6f0fa30c`）全递增 [池+0x18]
/// ＝**池取请求总次数（不分成败）**，非「成功借出计数」。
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
/// `FN_WORLD_TO_CELL_BOUNDS` 同址 join；raw ws16m [2] 对读）。**R240 普查
/// 收口**：callers 恰 [`QUERY_CELL_BOUNDS_CALLER_COUNT`]（R230 c-region raw
/// 复钉；前 10 恰=读方族全函逐位对合）＝格域换算原语**全族直调、非
/// [`FN_QUERY_SOFTMUL`] 中转**。
pub const QUERY_CELL_BOUNDS_FN_JOIN: u32 = RegionWriteChainStations::FN_WORLD_TO_CELL_BOUNDS;
/// 格域换算原语 callers 恰 19（前 10＝读方族全函；R240）。
pub const QUERY_CELL_BOUNDS_CALLER_COUNT: u32 = 19;
/// 四分量逐元素软乘原语（FUN_6f041860；120B `[0x6f041860,0x6f0418d7)`；
/// `RET 0x4`＝ECX 出参/EDX=a[]/栈=b[]；四站软乘 0x6f0527e0〔R65〕——
/// **R239 WS26ⓒ 定谳**）。callers 恰 16＝读方族十函数 10/10 全汇聚＋
/// prov/comp 域 [`QUERY_SOFTMUL_CROSS_STATIONS`] 六站＝**汇聚原语非分发站**
/// （格域换算原语对：软乘矩形域→[`QUERY_CELL_BOUNDS_FN_JOIN`] floor/trunc
/// 格区间）。
pub const FN_QUERY_SOFTMUL: u32 = 0x6f04_1860;
/// 软乘原语体长（120B）。
pub const QUERY_SOFTMUL_SIZE: u32 = 120;
/// 软乘原语 prov/comp 旁站六（0x6f108780/0x6f1096d0/0x6f109bc0/0x6f10bfc0/
/// 0x6f10cc20/0x6f11d0b0；**六体体级收口＝WS31 ⑤〔R246；R249 落注〕，其
/// 调用链新站体级＝WS32 ①〔R248〕——见下节**；FUN_6f041860 消费面面外
/// 判读维持）。
pub const QUERY_SOFTMUL_CROSS_STATIONS: [u32; 6] = [
    0x6f10_8780,
    0x6f10_96d0,
    0x6f10_9bc0,
    0x6f10_bfc0,
    0x6f10_cc20,
    0x6f11_d0b0,
];

// ── WS31 ⑤ 六汇聚旁站体＋WS32 ① 调用链新站＋WS31 ③ grow 助体（WSIM-EV11
//    R246／WSIM-EV12 R248 取证；WSIM-W9 R249 消费落注；纯登记面——E-0267
//    §4 域界沿守：6f0fa0c0/6f1b6dd0 内部不展开，只登记调用形） ──
//
// 权威面＝`docs/evidence/e0231.md` 增补（WSIM-EV11·R246）§WS31 ③⑤＋增补
// （WSIM-EV12·R248）§WS32 ①；期望值源＝raw `evidence/raw/
// out-20261212005714-ws18e-ev11e-aggsides-ec5t.json`（六旁站体 asm）＋
// `out-20261212013431-ws19a-ev12a-sidebodies-dloy.json`（调用链新站十件
// asm）＋`out-20261212005108-ws18c-ev11c-growhelpers-3kzy.json`（grow 助体）
// sha256 直钉；探针 `evidence/parsers/probe_e0231ev11_static.py`／
// `probe_e0231ev12_static.py`。六体共享骨架＝seed→6f041860 四分量软乘汇聚
// →6f041c60 floor/trunc 格区间＝R239 WS26ⓒ「汇聚原语非分发站」判读体级
// 坐实；读方族十函数（6f03f9c0..6f0413e0 连号段）与六旁站分立两面确认
// （WS31 ⑤）。

/// 格域标记写体（FUN_6f108780；WS31 ⑤ 体级；216B；provider 参数形 RET 0xc、
/// `[ebp+0x10]→[+0x68]` 直 seed；raw ws18e asm）：`6f053b90` **int→float
/// 换算/浮点指数标度打包** ×4 rect 四角（站族 `0x6f1087a4..0x6f1087cb`——
/// E-0211 L456 体真相＋L1169 测试向量三源 join＝WS31 ⑤「float→int」方向
/// 勘正＝`e0231.md` 勘误注记三 (a)）→[`FN_QUERY_SOFTMUL`] 汇聚（站
/// `0x6f1087f1`）→[`FN_GRID_WINDOW_REMARK`] 格窗重标（站
/// [`GRID_MARK_WRITER_REMARK`]）→双循环 `[域+0x28]` 基＋stride8
/// `LEA [ECX+EAX*8]`（站 `0x6f108834`）→`[cell+6]=CL` 写（站
/// [`GRID_MARK_WRITER_CELL6`])。
pub const FN_GRID_MARK_WRITER: u32 = 0x6f10_8780;
/// 格域标记写体体长（216B）。
pub const GRID_MARK_WRITER_SIZE: u32 = 216;
/// 格窗重标调用站（`CALL 0x6f1081d0`）。
pub const GRID_MARK_WRITER_REMARK: u32 = 0x6f10_8803;
/// 格 cell 通道字节写站（`MOV dword ptr [ECX + 0x6], ...` 域）。
pub const GRID_MARK_WRITER_CELL6: u32 = 0x6f10_883e;

/// 标记清零＋四通道静态表体（FUN_6f1096d0；WS31 ⑤ 体级；343B；provider
/// 参数形；raw ws18e asm）：`[cell+7]=0`（站 `0x6f1097a2`）→
/// [`FN_FOURNEIGH_KEY_PROBE`] ×4（**固定表** [`GRID_FOURCHANNEL_FIXED_TABLE`]
/// ＋偏移 [`GRID_FOURCHANNEL_OFFSETS`] 0/2/4/6，站族
/// `0x6f1097b5..0x6f1097ef`）。
pub const FN_MARK_CLEAR_FOURCHANNEL: u32 = 0x6f10_96d0;
/// 标记清零＋四通道静态表体体长（343B）。
pub const MARK_CLEAR_FOURCHANNEL_SIZE: u32 = 343;
/// 格 cell 尾字节清零站（`MOV byte ptr [ECX + 0x7], 0x0` 域）。
pub const MARK_CLEAR_CELL7: u32 = 0x6f10_97a2;

/// 同骨架参数化体（FUN_6f109bc0；WS31 ⑤ 体级；325B；provider 参数形；raw
/// ws18e asm）：[`FN_FOURNEIGH_CELL_PROBE`] ×4（更新源=param_2，偏移同
/// 0/2/4/6，站族 `0x6f109c9f..0x6f109cd1`）。
pub const FN_PARAM_FOURCHANNEL: u32 = 0x6f10_9bc0;
/// 参数化四通道体体长（325B）。
pub const PARAM_FOURCHANNEL_SIZE: u32 = 325;

/// prov 请求域装载体（FUN_6f10bfc0；WS31 ⑤ 体级；314B；RET 0x8；[+0x94]
/// 链形 seed 链 `[self+0x94]→[+0x2c]→[+0x68]`；raw ws18e asm）：
/// `[self+0x40]=param`/`[self+0x44]=[ESI+0x94]`（站 `0x6f10bfd0`/
/// `0x6f10bfdc`）→`6f10d790` live 读＋`6f03ebf0` **参数化现位求值器
/// pos(v)={base+vel·v}**（站 `0x6f10bfe3`/`0x6f10bfef`——E-0314 L74 坐标链
/// emu 36 对象×5 域逐位＋E-0250 L235 事实B＋e0231 L1626 逆变换三源 join，
/// 公式面体级在档）→软加×2/软减×2（`6f0529d0`/`6f0528b0`）→
/// [`FN_QUERY_SOFTMUL`]（站 `0x6f10c084`）→旧域释放
/// [`FN_ENTRY_RANGE_REMOVE`]→[`QUERY_CELL_BOUNDS_FN_JOIN`] 格区间（站
/// `0x6f10c0b7`）→`MOVDQU [self+0x24]` 16B 窗＋`[self+0x34]=域值`（站
/// `0x6f10c0d3`/`0x6f10c0ee`）＝WS21 描述符 {+0x24,+0x28} 同款窗写域。
pub const FN_PROV_REQUEST_DOMAIN_FILLER: u32 = 0x6f10_bfc0;
/// prov 请求域装载体体长（314B）。
pub const PROV_REQUEST_DOMAIN_FILLER_SIZE: u32 = 314;

/// prov 域差汇聚派发体（FUN_6f10cc20；WS31 ⑤ 体级；183B；RET 0x8；同
/// [+0x94] 链形 seed 链；raw ws18e asm）：[`FN_QUERY_SOFTMUL`]（站
/// `0x6f10ccaa`）＋[`QUERY_CELL_BOUNDS_FN_JOIN`]（站 `0x6f10ccba`）→尾
/// `CALL 0x6f0faed0`（站 [`PROV_DIFF_AGG_RESWEEP`]＝
/// [`FN_DOMAIN_VIEWPORT_RESWEEP`] 视窗矩形变更扫）。
pub const FN_PROV_DIFF_AGG_DISPATCH: u32 = 0x6f10_cc20;
/// prov 域差汇聚派发体体长（183B）。
pub const PROV_DIFF_AGG_DISPATCH_SIZE: u32 = 183;
/// 视窗矩形变更扫调用站（`CALL 0x6f0faed0`）。
pub const PROV_DIFF_AGG_RESWEEP: u32 = 0x6f10_ccc9;

/// comp 形孪生（FUN_6f11d0b0；WS31 ⑤ 体级；318B；RET 0x10；[+0x94] 链形；
/// raw ws18e asm）：[`FN_PROV_REQUEST_DOMAIN_FILLER`] 同构＋附加域
/// `+0x50=word [ebp+0x10]`/`+0x52=byte [ebp+0x14]`（站 `0x6f11d0f9`/
/// `0x6f11d100`）。
pub const FN_COMP_TWIN_FILLER: u32 = 0x6f11_d0b0;
/// comp 形孪生体长（318B）。
pub const COMP_TWIN_FILLER_SIZE: u32 = 318;

/// **格窗重标体**（FUN_6f1081d0；WS32 ① 体级；122B `[0x6f1081d0,0x6f108249)`；
/// RET 0x8；raw ws19a asm）：`(dest, rect4f)`——4×（`6f053a90(&src[i])`→
/// `6f052f30()`）软浮点换算（站族 [`GRID_WINDOW_REMARK_SOFTPAIRS`]；
/// 6f052f30＝E-0269「乘+指数取整」在档，6f053a90＝软浮点换算对伴站调用形
/// 沿留——R248 沿留移交）→写 `{[dest+0]=v(rect+0), [dest+4]=v(rect+4),
/// [dest+8]=v(rect+8)+1, [dest+0xc]=v(rect+0xc)+1}`＝**cell 窗 max 边 +1
/// 闭区间化**（写站族 [`GRID_WINDOW_REMARK_WRITES`]）。
pub const FN_GRID_WINDOW_REMARK: u32 = 0x6f10_81d0;
/// 格窗重标体体长（122B）。
pub const GRID_WINDOW_REMARK_SIZE: u32 = 122;
/// 软浮点换算对站族（4× `CALL 0x6f053a90`＋`CALL 0x6f052f30` 序对）。
pub const GRID_WINDOW_REMARK_SOFTPAIRS: [u32; 8] = [
    0x6f10_81e2,
    0x6f10_81e9,
    0x6f10_81f7,
    0x6f10_81fe,
    0x6f10_820b,
    0x6f10_8212,
    0x6f10_821e,
    0x6f10_8225,
];
/// 四槽写站族（[dest+0]/+4/+8/+0xc 序；+8/+0xc＝max 边 INC+1）。
pub const GRID_WINDOW_REMARK_WRITES: [u32; 4] =
    [0x6f10_823c, 0x6f10_8237, 0x6f10_8231, 0x6f10_8240];

/// **四邻键探测＋通道双位旗写·键容器变体**（FUN_6f109830；WS32 ① 体级；
/// 212B `[0x6f109830,0x6f109903)`；RET 0x14；raw ws19a asm）：
/// `(ECX=容器宿主([+0x24c] 键容器), dest, cell, CL∈{0,2,4,6}, p14, p18)`——
/// `6f0f5b30` 四邻探 `{x,y}/{x+1,y}/{x+1,y+1}/{x,y+1}`（命中≠0；站族
/// [`FOURNEIGH_KEY_PROBE_CALLS`]）；全命中（败数 0）→不写；部分败→
/// `[dest+4]`＝`(~(0xC0000000>>CL)&旧)|0x80000000>>CL`；全败→
/// `|0x40000000>>CL`＝**[dest+4] 四通道双位域
/// bits(31,30)/(29,28)/(27,26)/(25,24)×CL 0/2/4/6＝WS31 ⑤固定表偏移
/// 0/2/4/6 的写方体级**（尾写站族 [`FOURNEIGH_KEY_PROBE_TAIL`]）。
pub const FN_FOURNEIGH_KEY_PROBE: u32 = 0x6f10_9830;
/// 四邻键探测·键容器变体体长（212B）。
pub const FOURNEIGH_KEY_PROBE_SIZE: u32 = 212;
/// 四邻探调用站族（`CALL 0x6f0f5b30` ×4）。
pub const FOURNEIGH_KEY_PROBE_CALLS: [u32; 4] =
    [0x6f10_9857, 0x6f10_9881, 0x6f10_98a3, 0x6f10_98c5];
/// 尾写站族（MOV EDX,0xc0000000/SHR EDX,CL/NOT/CMP ESI,4/MOV
/// EAX,0x80000000/AND [dest+4]/SHR EAX,CL/OR/MOV [dest+4] 序）。
pub const FOURNEIGH_KEY_PROBE_TAIL: [u32; 9] = [
    0x6f10_98d6,
    0x6f10_98db,
    0x6f10_98e5,
    0x6f10_98e2,
    0x6f10_98ec,
    0x6f10_98f1,
    0x6f10_98f4,
    0x6f10_98f6,
    0x6f10_98f8,
];
/// 全败旗值（0x40000000>>CL）。
pub const GRID_FOURCHANNEL_ALLFAIL: u32 = 0x4000_0000;
/// 部分败旗值（0x80000000>>CL）。
pub const GRID_FOURCHANNEL_FULL: u32 = 0x8000_0000;
/// 双位域掩码（0xC0000000>>CL 先 NOT 后 AND）。
pub const GRID_FOURCHANNEL_MASK: u32 = 0xC000_0000;
/// WS31 ⑤ 四通道静态表（0x6fb66dd8/ddc/de0/de4）。
pub const GRID_FOURCHANNEL_FIXED_TABLE: [u32; 4] =
    [0x6fb6_6dd8, 0x6fb6_6ddc, 0x6fb6_6de0, 0x6fb6_6de4];
/// 四通道 dword 偏移（0/2/4/6＝WS31 ⑤ 固定表偏移序）。
pub const GRID_FOURCHANNEL_OFFSETS: [u32; 4] = [0, 2, 4, 6];

/// **同尾写·格域直查变体**（FUN_6f109910；WS32 ① 体级；402B
/// `[0x6f109910,0x6f109aa1)`；RET 0x14；raw ws19a asm）：`(ECX=域对象
/// {+0x28 cell 基,+0x3c W,+0x40 H}, dest, CL, x, y)`——越界门 `[+0x3c]`/
/// `[+0x40]`（站 `0x6f109921`/`0x6f10992c` JNC）→cell=`[+0x28]+(W·y+x)·8`
/// 直查（站 `0x6f109930` IMUL/`0x6f109939` LEA）；越界/空 cell→计败；
/// `([cell+4]<<CL)&0xC0000000==0x80000000`→强返 0x80000000；
/// `==0x40000000`→计败；`[cell+6]≠0`→强返；四角同探→计数 1..3→写
/// [`GRID_FOURCHANNEL_FULL`]`>>CL`／4→写 [`GRID_FOURCHANNEL_ALLFAIL`]`>>CL`／
/// 0→不写，返值=同款位形——**830/910 对＝「格域四通道更新对」体级坐实
/// （尾写同款、探测源分立：键容器查询 vs cell 数组直查）**。
pub const FN_FOURNEIGH_CELL_PROBE: u32 = 0x6f10_9910;
/// 四邻探测·格域直查变体体长（402B）。
pub const FOURNEIGH_CELL_PROBE_SIZE: u32 = 402;

/// **条目数组区间移除体**（FUN_6f035c60；WS32 ① 体级；92B
/// `[0x6f035c60,0x6f035cbb)`；RET 0x8；raw ws19a asm）：`(this={+0xc 元素基
/// stride8,+0x1c 计数}, start, count)`——越界返 0（`CMP start,[+0x1c]`＋
/// JC，站 [`ENTRY_RANGE_REMOVE_OOB`]）；count 钳制（`LEA
/// EAX,[start+count]` vs 计数 JBE，站 [`ENTRY_RANGE_REMOVE_CLAMP`]）→尾段
/// `memmove`（IAT `[0x6f94e46c]`，站 [`ENTRY_RANGE_REMOVE_MEMMOVE`]）前移
/// ×8→`[+0x1c]−=count`（站 [`ENTRY_RANGE_REMOVE_SHRINK`]）→返 1＝WS31 ⑤
/// 「旧域释放」体级（6f10bfc0 域值更替消费）。
pub const FN_ENTRY_RANGE_REMOVE: u32 = 0x6f03_5c60;
/// 条目数组区间移除体体长（92B）。
pub const ENTRY_RANGE_REMOVE_SIZE: u32 = 92;
/// 越界判别跳站（`JC 0x6f035c79` 快路返 0；比较站 `CMP EDI, EDX` 在
/// `0x6f035c6d`）。
pub const ENTRY_RANGE_REMOVE_OOB: u32 = 0x6f03_5c6f;
/// count 钳制跳站（`JBE 0x6f035c88`；比较站 `CMP EAX, EDX` 在
/// `0x6f035c80`）。
pub const ENTRY_RANGE_REMOVE_CLAMP: u32 = 0x6f03_5c82;
/// memmove IAT 调用站（`CALL dword ptr [0x6f94e46c]`）。
pub const ENTRY_RANGE_REMOVE_MEMMOVE: u32 = 0x6f03_5ca4;
/// 计数收缩站（`SUB dword ptr [EBX + 0x1c], ESI`）。
pub const ENTRY_RANGE_REMOVE_SHRINK: u32 = 0x6f03_5cad;
/// memmove IAT 槽址（`[0x6f94e46c]`）。
pub const ENTRY_RANGE_REMOVE_IAT: u32 = 0x6f94_e46c;

/// **域视窗矩形变更扫**（FUN_6f0faed0；WS32 ① 体级；342B
/// `[0x6f0faed0,0x6f0fb025)`；RET 0x4；raw ws19a asm）：`(this=域 mgr,
/// new rect4)`——新旧 4 dword 全等→直返；并集（min/max 对）无效→
/// `6f0fa0c0(this,&old,0)`＋`6f0fa0c0(this,&new,0x1000000)` 直呼；有效→
/// `6f1b6dd0` 差分×2（旧侧/新侧 vs 并集，各≤4 子矩形；E-0267 L124「矩形
/// 差分至多 4 子矩形」在档）→逐子矩形 `6f0fa0c0(this,rect,flag)`（旧旗 0
/// ／新旗 0x1000000，站族 `0x6f0faff0`/`0x6f0faffc`）→尾 `MOVDQU
/// [this+0x1c]=new` 16B（站族 [`DOMAIN_VIEWPORT_RESWEEP_TAIL`]）。
/// **域界沿守（E-0267 §4）**：6f0fa0c0/6f1b6dd0 内部不展开（R248 任务⑤），
/// 本登记只落调用形；视窗四槽 [域+0x1c..] 16B 窗＝E-0267b 同布局命中。
pub const FN_DOMAIN_VIEWPORT_RESWEEP: u32 = 0x6f0f_aed0;
/// 域视窗矩形变更扫体长（342B）。
pub const DOMAIN_VIEWPORT_RESWEEP_SIZE: u32 = 342;
/// 新旗值（0x1000000＝新侧重扫旗；旧旗=0）。
pub const DOMAIN_VIEWPORT_NEW_FLAG: u32 = 0x100_0000;
/// 尾 16B 窗写站族（`MOVDQU XMM0,[EBX]`/`MOVDQU [EAX],XMM0`）。
pub const DOMAIN_VIEWPORT_RESWEEP_TAIL: [u32; 2] = [0x6f0f_b00b, 0x6f0f_b00f];

/// grow 助体·元素步长 getter（FUN_6f1a7410；WS31 ③ 体级；6B
/// `MOV EAX,0x174;RET`＝元素步长 372B；raw ws18c asm；ws17e 6f1a7430 体
/// 调用序机械对合——`CALL 6f1a7410` 站对 [`GROW_EH_FRAME_HELPER_CALLS`]＝
/// 栈上 {前保留 elems(8/0), 步长 0x174, 型常量} 装填链）＝WS30 ⑥「三助体」
/// 体级闭合（R244 沿留销账）。
pub const FN_GROW_EH_FRAME_HELPER: u32 = 0x6f1a_7410;
/// 元素步长常量（0x174＝372B）。
pub const GROW_EH_FRAME_ELEM_STRIDE: u32 = 0x174;
/// 帧助体调用站对（6f1a7430 体内）。
pub const GROW_EH_FRAME_HELPER_CALLS: [u32; 2] = [0x6f1a_7450, 0x6f1a_7481];

/// grow 助体·型常量 getter（FUN_6f1a73f0；WS31 ③ 体级；6B
/// `MOV EAX,0x6f964dfc;RET`＝.rdata 型常量槽值（RTTI/COL 族）；站对
/// [`GROW_EH_TYPE_HELPER_CALLS`]）。
pub const FN_GROW_EH_TYPE_HELPER: u32 = 0x6f1a_73f0;
/// 型常量槽值（0x6f964dfc）。
pub const GROW_EH_TYPE_CONST: u32 = 0x6f96_4dfc;
/// 型助体调用站对（6f1a7430 体内）。
pub const GROW_EH_TYPE_HELPER_CALLS: [u32; 2] = [0x6f1a_7458, 0x6f1a_7489];

/// 通用 memset 体（FUN_6f1a74d0；WS31 ③ 体级；123B `[0x6f1a74d0,
/// 0x6f1a754c)`；RET 0x4；raw ws18c asm）：`NEG EDX/AND 0x3` 头对齐（站
/// `0x6f1a74e0`/`0x6f1a74e5`）→头字节展开→4×byte 展宽 `OR EDX,EAX` 链
/// （站 `0x6f1a751a`/`0x6f1a7525`）→`CALL 0x6f1a7550` dword 循环内层（站
/// [`GENERIC_MEMSET_INNER_CALL`]＝[`FN_MEMSET_DWORD_INNER`]）→尾字节展开
/// →RET 0x4。
pub const FN_GENERIC_MEMSET: u32 = 0x6f1a_74d0;
/// 通用 memset 体体长（123B）。
pub const GENERIC_MEMSET_SIZE: u32 = 123;
/// 内层 dword 循环调用站（`CALL 0x6f1a7550`）。
pub const GENERIC_MEMSET_INNER_CALL: u32 = 0x6f1a_7529;

/// **memset 内层 dword 循环**（FUN_6f1a7550；WS32 ① 体级；72B
/// `[0x6f1a7550,0x6f1a7597)`；RET 0x4；raw ws19a asm）：`(ECX=dest,
/// EDX=fill, bytes=栈)`——`SHR EDI,0x2` dword 数（站
/// [`MEMSET_DWORD_INNER_SHR`]）→`ESI=dwords/4` 16B 组（站 `0x6f1a755d`）→
/// 16B×4 展开（站族 [`MEMSET_DWORD_INNER_LOOP`] 循环头）→1..3 余数展开
/// （站 `0x6f1a758a`/`0x6f1a758d`/`0x6f1a7590`）＝WS31 ③ 6f1a74d0 内层
/// 对合闭合。
pub const FN_MEMSET_DWORD_INNER: u32 = 0x6f1a_7550;
/// memset 内层 dword 循环体长（72B）。
pub const MEMSET_DWORD_INNER_SIZE: u32 = 72;
/// dword 数移位站（`SHR EDI, 0x2`）。
pub const MEMSET_DWORD_INNER_SHR: u32 = 0x6f1a_7558;
/// 16B 组循环头（`MOV dword ptr [ECX], EDX`）。
pub const MEMSET_DWORD_INNER_LOOP: u32 = 0x6f1a_7570;
/// 读方族私有尾站（FUN_6f041940；**R240**）——rect 合法门
/// `x0≤x1 ∧ y0≤y1`→[`FN_QUERY_DISPATCH_INNER`]`(域,rect)` 下发；callers 恰
/// [`QUERY_FAMILY_TEN`] 本身（caller 集即族定义）；callees 恰
/// [`FN_QUERY_DISPATCH_INNER`]。
pub const FN_QUERY_FAMILY_TAIL_GATE: u32 = 0x6f04_1940;
/// 尾站下发内层＝**视窗夹取→合法 rect 门→世代戳递增→逐格下发体**
/// （FUN_6f041e30；**WS29 ②体级收口〔R242；R243 落注〕**；178B
/// `[0x6f041e30,0x6f041ee1)`）：四分量夹取 vs `[域+0x54/+0x58/+0x5c/+0x60]`
/// （＝E-0267b `FUN_6f0fa0c0` 视窗四槽同布局命中）→严格合法门
/// `min_x<max_x ∧ min_y<max_y`→`[域+0xb4]++` 世代戳（E-0267b `mgr+0xb4`
/// 双代标同源）＋**写穿 `[[in_ECX+0x20]+0x38]=世代`**（＝E-0267 §4 检测站
/// `[entry+0x38]` 哨兵/世代域）→双循环逐格
/// [`FN_QUERY_CELL_WALK`]`(域, [域+0x3c]×row+col, 世代)`；callees 恰
/// [`FN_QUERY_CELL_WALK`]/callers 恰 [`FN_QUERY_FAMILY_TAIL_GATE`]＝族链封闭。
pub const FN_QUERY_DISPATCH_INNER: u32 = 0x6f04_1e30;
/// 视窗夹取体长（178B；体域 `[0x6f041e30,0x6f041ee1)`）。
pub const QUERY_DISPATCH_INNER_SIZE: u32 = 178;
/// 视窗四槽（`[域+0x54..+0x60]` 步 4——E-0267b `FUN_6f0fa0c0` 同四槽）。
pub const QUERY_VIEWPORT_SLOTS: [u32; 4] = [0x54, 0x58, 0x5c, 0x60];
/// 世代计数器槽（`[域+0xb4]`——E-0267b `mgr+0xb4` 双代标同源）。
pub const QUERY_GEN_COUNTER_SLOT: u32 = 0xb4;
/// 逐格行步长槽（`[域+0x3c]`×row+col）。
pub const QUERY_ROW_STRIDE_SLOT: u32 = 0x3c;

/// **逐格链走查＋世代推进＋漏报检体**（FUN_6f041d60；**WS29 ②体级收口**；
/// 200B `[0x6f041d60,0x6f041e27)`）：槽头表 `[域+`[`QUERY_SLOT_HEAD_TABLE_SLOT`]`]`
/// +idx×4 `&0xffffff`（＝E-0267 §5 槽头表同布局；0xffffff=空即返）→
/// `[域+0xb4]++`（逐格世代）→stride8 链走查 `[域+`[`QUERY_CHAIN_BASE_SLOT`]`]`
/// （＝E-0267 §5 空闲链同布局）：**高字节旗 [`QUERY_FLAG_TOMBSTONE`]=墓碑
/// 跳过／[`QUERY_FLAG_ENTER`]=enter 位**（E-0267 §4 同旗域）→条目 obj=
/// `[链+4]`；世代门 `[条目+0x38]∉{本格世代,本代世代,−1}`→**enter 位支**：
/// [`FN_QUERY_INTEREST_MASK`] 关注掩码合成 `& [请求+0x44] |
/// ([条目+0x40]>>0x1c)&1`（可通知旗 bit28）==0→[`FN_QUERY_REPORT_APPEND`]`(&{条目,0},1)`
/// 漏报上报→`[条目+0x38]`=世代；非 enter 支→`[条目+0x38]`=本格世代；
/// callees 恰 [`FN_QUERY_INTEREST_MASK`,`FN_QUERY_REPORT_APPEND`]／callers 恰
/// [`FN_QUERY_DISPATCH_INNER`]。
pub const FN_QUERY_CELL_WALK: u32 = 0x6f04_1d60;
/// 逐格走查体长（200B；体域 `[0x6f041d60,0x6f041e27)`）。
pub const QUERY_CELL_WALK_SIZE: u32 = 200;
/// 槽头表槽（`[域+0x28]`＋idx×4 `&0xffffff`＝E-0267 §5 同布局）。
pub const QUERY_SLOT_HEAD_TABLE_SLOT: u32 = 0x28;
/// stride8 链基槽（`[域+0x78]`＝E-0267 §5 空闲链同布局）。
pub const QUERY_CHAIN_BASE_SLOT: u32 = 0x78;
/// 墓碑旗（链节点高字节旗 0x2000000＝跳过；E-0267 §4 同旗域）。
pub const QUERY_FLAG_TOMBSTONE: u32 = 0x200_0000;
/// enter 位（链节点高字节旗 0x1000000＝enter 道；E-0267 §4 同旗域）。
pub const QUERY_FLAG_ENTER: u32 = 0x100_0000;
/// 槽头表空值掩码（`&0xffffff`＝0xffffff 即空返）。
pub const QUERY_SLOT_HEAD_EMPTY_MASK: u32 = 0x00ff_ffff;

/// **关注掩码合成体**（FUN_6f041a60；113B `[0x6f041a60,0x6f041ad0)`；callers
/// 恰 [`FN_QUERY_CELL_WALK`] 私有；**WS30 ⑪全形〔R244 emu 直跑真字节 5 向量
/// 机械验证；R245 落注〕**）：`掩码 = (0x10000 << (byte[this+0x3f] 高nib&7))
/// 〔键域项〕｜((高nib==1)<<低nib)〔bit17 选通单 bit〕｜(bit26[+0x34]?
/// 0x10000000:0x20000000)｜(bit25[+0x34]?0x4000000:0x8000000)｜(bit7[+0x3f]?
/// 0x1000000:0x2000000)`——**三个二选一位选择支方向 emu 定谳**：bit26==1→
/// **可通知旗 0x10000000**（E-0267 §4 NOTIFIABLE 同旗域）／0→bit29；
/// bit25==1→bit26（0x4000000）／0→bit27；byte bit7==1→**enter 位
/// 0x1000000**／0→墓碑域 0x2000000；`0x10000<<n`＝bit16..23 低旗域 nibble
/// 键域项（高nib==1 时 `(0x10000<<高nib)>>17&1` 补亮低 nib 单 bit＝bit17 项
/// 机械形）；转录＝[`query_interest_mask`]。**域界标注（E-0267 §4 邻域不越
/// 界）**：[请求+0x44] 被测域、byte[+0x3f] 选择器域、[+0x34] 旗 dword
/// （WS18「[条目+0x34]=(mask&0xffffff)|高字节|0x1000000」槽律在档）与三
/// 选择支业务语义名归属 E-0267 §4 请求/条目域——语义名不取（沿留）。
pub const FN_QUERY_INTEREST_MASK: u32 = 0x6f04_1a60;
/// 关注掩码合成体长（113B）。
pub const QUERY_INTEREST_MASK_SIZE: u32 = 113;
/// 关注掩码合成常量四（nibble 移位基／高旗取反三形）。
pub const QUERY_INTEREST_MASK_CONSTS: [u32; 4] = [0x1_0000, 0x1000_0000, 0x400_0000, 0x100_0000];

/// 关注掩码合成机械转录（asm 逐站 1:1；输入＝`[请求+0x3f]` 选择器字节／
/// `[请求+0x34]` 旗 dword）。emu 直跑 5 向量对拍在 `battle_wsimsub_e0231`
/// N 节——期望值源 emu 探针 `probe_e0231ev10_emu.py` C 组 VECT2（真字节
/// 直跑），不经本函数。
pub fn query_interest_mask(selector_byte: u8, flags_dword: u32) -> u32 {
    let hi = ((selector_byte >> 4) & 7) as u32;
    let lo = (selector_byte & 0xf) as u32;
    let key_field = 0x1_0000u32 << hi;
    let mut mask = key_field;
    // bit17 项：高 nib==1 时 (0x10000<<hi)>>17 位亮，补亮低 nib 单 bit。
    if (key_field >> 17) & 1 != 0 {
        mask |= 1u32 << lo;
    }
    // bit26 二选一：1→可通知旗 0x10000000／0→bit29（asm (2−bit)<<28）。
    mask |= if (flags_dword >> 26) & 1 != 0 {
        0x1000_0000
    } else {
        0x2000_0000
    };
    // bit25 二选一：1→0x4000000／0→bit27。
    mask |= if (flags_dword >> 25) & 1 != 0 {
        0x0400_0000
    } else {
        0x0800_0000
    };
    // byte bit7 二选一：1→enter 位 0x1000000／0→墓碑域 0x2000000。
    mask |= if (selector_byte >> 7) & 1 != 0 {
        0x0100_0000
    } else {
        0x0200_0000
    };
    mask
}

/// **stride8 追加表原语**（FUN_6f041af0；WS29 新登记；逐格走查漏报上报
/// 尾站）：容器 `{+0xc,+0x14,+0x18,+0x1c}`；[`FN_TABLE_GROW_PRIMITIVE`] 扩容；
/// 尾 [`FN_STRIDE8_FILL_QUERY`] 重复填充（**WS30 ⑩体级〔R244；R245 落注〕**
/// ＝59B 字节全等孪生对查询域实例；WS29 ⑦「尾拷贝」记法勘正成立＝
/// `e0231.md` 勘误注记二 (b)）。
pub const FN_QUERY_REPORT_APPEND: u32 = 0x6f04_1af0;
/// 追加表原语容器槽四（ stride8 表布局）。
pub const QUERY_REPORT_APPEND_CONTAINER_SLOTS: [u32; 4] = [0xc, 0x14, 0x18, 0x1c];

/// **stride8 重复填充原语·查询域实例**（FUN_6f041f40；**WS30 ⑩体级收口
/// 〔R244；R245 落注〕**；59B；callers 恰 [`FN_QUERY_REPORT_APPEND`] 私有＝
/// R242 对合）：`(ECX=this{+0xc 数据基,+0x1c 容量}, start_idx, src_ptr,
/// count)→把 *src_ptr/*[src_ptr+4] 双 dword 重复填入 [data+idx×8]/[+4] 槽
/// idx∈[start, min(start+count, 容量))`（循环内源不推进＝**fill 非 copy**；
/// CMOVB `0f42fa` 容量钳＋JAE `731a` 空域门；`RET 0xc` 尾 `c20c00`＝三栈参；
/// **E-0235「重复填 n 份」语义 join**＝WS29 ⑦「尾拷贝」记法勘正成立）。
pub const FN_STRIDE8_FILL_QUERY: u32 = 0x6f04_1f40;
/// **stride8 重复填充原语·句柄域实例**（FUN_6f1092a0；与
/// [`FN_STRIDE8_FILL_QUERY`] **前 59B hex 118 字符全等**〔含 `RET 0xc` 尾
/// `c20c00`——raw ws17b read_bytes 双件对读，机械对拍在
/// `battle_wsimsub_e0231` N 节〕＝**两独立实例非同体**（同源异址孪生；
/// callers 恰 [`FN_HANDLE_TABLE_GROW`] 私有＝R242 对合））。
pub const FN_STRIDE8_FILL_HANDLE: u32 = 0x6f10_92a0;
/// 孪生对体长（59B；双体同）。
pub const STRIDE8_FILL_SIZE: u32 = 59;
/// 孪生对前 59B hex（118 字符；摘要 S6 钉值＝raw ws17b read_bytes 对读；
/// 测试对拍面不入产品逻辑）。
pub const STRIDE8_FILL_HEX_59: &str = "558bec8b45088b5510538bd903d0578b7b1c3bd70f42fa3bc7731a568b750c908b530c8b0e890cc28b4e04894cc204403bc772ec5e5f5b5dc20c00";

/// **两尺寸域前保留区扩容原语**（FUN_6f1a7430；**WS30 ⑩体级核验〔R244；
/// R245 落注〕**；158B `[0x6f1a7430,0x6f1a74cd)`；callers 恰 39＝
/// [`TABLE_GROW_CALLER_COUNT`]）：`(ECX=容器{+4 块柄,+8 总元数,+0xc 数据基,
/// +0x10 容量元数}, param_1 新容量, param_2)`——param_1≠[+0x10] 尺寸门（站
/// `0x6f1a743d`）→`EDI=[+0x8]−[+0x10]`（**前保留区**，站 `0x6f1a7445`）→
/// 零尺寸支（`EDI+param_1==0` 站 `0x6f1a744c`）：[`TABLE_GROW_FREE_FN`] 释放＋
/// 柄=−1（站 `0x6f1a7492`/`0x6f1a7497`）／[+4]==−1 首分配支：
/// [`TABLE_GROW_ALLOC_FN`]（站 `0x6f1a7475`）／重分配支：
/// [`TABLE_GROW_RESIZE_FN`](柄,新总量,头)（站 `0x6f1a746b`）→回写三槽
/// `[+0x10]=param_1`/`[+0xc]=柄+保留`/`[+0x8]=新总量`（站 `0x6f1a74a3`/
/// `0x6f1a74a6`/`0x6f1a74ac`）；param_2==0→[`TABLE_GROW_ZERO_FILL_FN`]
/// `(ECX=数据基,DL=0,新容量)` 清零回调（站 `0x6f1a74be`）；RET 0x8（站
/// `0x6f1a74cb`）；EH 头 [`TABLE_GROW_EH_HELPERS`]（WS31 ③ 体级闭合＝
/// 6B 常量 getter 对）；
/// **Ghidra「Ordinal_401/403/405」实指 0x6f120628/0x6f1205ce/0x6f12062e**
/// （0x6f120628＝E-0235 节点族「分配」在档 join；三支语义按支位对合——
/// Ghidra 序数名销案）；在档 callee 命中三源对合＝E-0211「FUN_6f1a7430
/// 重分配」／E-0235「6f1a7430(cap+扩)*4 重分配」／E-0278「CDynTable
/// push_back 扩容走」。
pub const FN_TABLE_GROW_PRIMITIVE: u32 = 0x6f1a_7430;
/// 扩容原语体长（158B）。
pub const TABLE_GROW_SIZE: u32 = 158;
/// 扩容原语容器槽四（块柄/总元数/数据基/容量元数）。
pub const TABLE_GROW_CONTAINER_SLOTS: [u32; 4] = [0x4, 0x8, 0xc, 0x10];
/// 扩容原语 callers 恰 39（R244 ws17b 计数）。
pub const TABLE_GROW_CALLER_COUNT: u32 = 39;
/// 扩容三支·重分配（Ghidra Ordinal_405 实指；柄,新总量,头）。
pub const TABLE_GROW_RESIZE_FN: u32 = 0x6f120_62e;
/// 扩容三支·首分配（Ghidra Ordinal_401 实指＝E-0235 节点族「分配」join）。
pub const TABLE_GROW_ALLOC_FN: u32 = 0x6f120_628;
/// 扩容三支·释放（Ghidra Ordinal_403 实指；零尺寸支＋柄=−1）。
pub const TABLE_GROW_FREE_FN: u32 = 0x6f120_5ce;
/// 清零回调（param_2==0 支；ECX=数据基、DL=0、栈=新容量）。**WS31 ③ 体级
/// 〔R246；R249 落注〕＝memset 小数快路壳**（81B `[0x6f1a75c0,0x6f1a7611)`；
/// raw ws18c asm）：`CMP EAX,0x10` 门（站 `0x6f1a75c6`）→<16→跳表
/// `JMP [EAX*4+0x6f1a7614]`（站 `0x6f1a75d1`）→1..15 展开字节→≥16→arg
/// 重装尾跳 `JMP 0x6f1a74d0`（站 `0x6f1a760c`＝[`FN_GENERIC_MEMSET`]）；
/// 调用站 `XOR DL,DL`＋`CALL 6f1a75c0`（`0x6f1a74bc`/`0x6f1a74be`）＝填零
/// 实参。
pub const TABLE_GROW_ZERO_FILL_FN: u32 = 0x6f1a_75c0;
/// EH 头对（帧助手 8B／异常头）＝[`FN_GROW_EH_FRAME_HELPER`]/[`FN_GROW_EH_TYPE_HELPER`]
/// （**WS31 ③ 体级收口〔R246；R249 落注〕**＝6B 常量 getter 对：元素步长
/// 0x174=372B／.rdata 型常量 0x6f964dfc——6f1a7430 体调用序机械对合）。
pub const TABLE_GROW_EH_HELPERS: [u32; 2] = [0x6f1a_7410, 0x6f1a_73f0];
/// 读方族十函数（getter callers 前 10＝复位体 `0x6f10b490` 除外；摘要 S2
/// 序——与 [`QUERY_MGR_GETTER_CALLERS`] 前 10 逐位对合，两 const 各自钉面：
/// 族定义／getter callers 全表）。
pub const QUERY_FAMILY_TEN: [u32; 10] = [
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
];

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
/// 句柄分配原语（FUN_6f1ae1c0）。**R240 体级**（raw ws16p [2] asm；
/// R237「体未开＝沿留」闭合）：ECX=绑对象；内嵌两域表——正
/// [`HANDLE_ALLOC_POS_TABLE_SLOTS`]／负 [`HANDLE_ALLOC_NEG_TABLE_SLOTS`]；
/// key=−1→自动分配（arg2 选域：0=正域/1=负域）；实值 key 按域查/占（负域
/// 剥位 `AND 0x7fffffff`／返回 [`HANDLE_ALLOC_NEG_CAST_STATIONS`] 站
/// `OR 0x80000000` 铸位）；内原语 [`FN_HANDLE_ALLOC_PROBE`] 查占／
/// [`FN_HANDLE_ALLOC_AUTO`] 自动分配；`RET 0xc`×4。**−2 键支＝负域自动
/// 句柄（bit31 置位）**与 WS24 描述符律 `+0x24=bit31?−2:−1` 对合。
pub const FN_HANDLE_ALLOC: u32 = 0x6f1a_e1c0;
/// 句柄分配正域表槽对（查占表 `[+0x40]`／自动分配表 `[+0x48]`）。
pub const HANDLE_ALLOC_POS_TABLE_SLOTS: [u32; 2] = [0x40, 0x48];
/// 句柄分配负域表槽三元（上下文 `[+0x20]`／查占表 `[+0x44]`／自动分配表
/// `[+0x4c]`）。
pub const HANDLE_ALLOC_NEG_TABLE_SLOTS: [u32; 3] = [0x20, 0x44, 0x4c];
/// 负域返回铸位站对（`OR EAX,0x80000000`：实值负 key 支／−1 键负域自动支）。
pub const HANDLE_ALLOC_NEG_CAST_STATIONS: [u32; 2] = [0x6f1a_e1e9, 0x6f1a_e222];
/// 句柄分配内原语·查占＝**指定 key 占位写原语**（FUN_6f1ae160；**WS29 ⑩
/// 体级收口〔R242；R243 落注〕**；86B `[0x6f1ae160,0x6f1ae1b5)`；callers 恰
/// [`FN_HANDLE_ALLOC`] 私有）：容量门 `[域+0x1c]≤key`→
/// [`FN_HANDLE_TABLE_GROW`]`(&{−1,0}, key−容量+1)` 扩容→
/// **`[数据+key×8]=0xfffffffe` 哨兵占位／`[+4]=param_1` 对象**→计数++→
/// 返 key。
pub const FN_HANDLE_ALLOC_PROBE: u32 = 0x6f1a_e160;
/// 指定 key 占位写原语体长（86B）。
pub const HANDLE_ALLOC_PROBE_SIZE: u32 = 86;
/// 占位哨兵值（`0xfffffffe`＝−2 哨兵形）。
pub const HANDLE_ALLOC_PROBE_SENTINEL: u32 = 0xffff_fffe;
/// 句柄分配内原语·自动分配＝**空闲链游标自动分配原语**（FUN_6f1ae240；
/// **WS29 ⑩体级收口**；103B `[0x6f1ae240,0x6f1ae2a6)`；callers 恒
/// [`FN_HANDLE_ALLOC`] 私有＝R240 对合）：游标 `*param_3==−1`→
/// [`FN_HANDLE_TABLE_GROW`]`(&{−2,0},1)` 尾扩 1 槽→返旧容量（=新槽号）；
/// 否则游标槽 `[数据+游标×8]`：**游标推进 `*param_3=*slot`（空闲链 next）／
/// `slot[1]=param_1` 对象／`slot[0]=−2` 占位**→计数++→返游标。
pub const FN_HANDLE_ALLOC_AUTO: u32 = 0x6f1a_e240;
/// 空闲链游标自动分配原语体长（103B）。
pub const HANDLE_ALLOC_AUTO_SIZE: u32 = 103;
/// **句柄表 stride8 扩容填充原语**（FUN_6f1080b0；WS29 新登记）：容器
/// `{+0xc,+0x14,+0x18,+0x1c}`；[`FN_TABLE_GROW_PRIMITIVE`] 扩容；尾
/// [`FN_STRIDE8_FILL_HANDLE`] 重复填充（**WS30 ⑩体级**＝与
/// [`FN_QUERY_REPORT_APPEND`] 尾 [`FN_STRIDE8_FILL_QUERY`] 59B 字节全等
/// 孪生对句柄域实例）。
pub const FN_HANDLE_TABLE_GROW: u32 = 0x6f10_80b0;
/// 句柄分配原语 callers 恰一＝[`FN_HANDLE_BIND`] 私有（R240 ws16p [5]）。
pub const HANDLE_ALLOC_CALLERS: [u32; 1] = [FN_HANDLE_BIND];
/// 句柄分配调用站恰三（−2 键支／实值键支／零描述符·−1 键支）。
pub const HANDLE_ALLOC_CALL_STATIONS: [u32; 3] = [0x6f1a_7716, 0x6f1a_772f, 0x6f1a_7753];
/// 序号补配体（FUN_6f1a79b0；**R240 体级** 54B `[0x6f1a79b0,0x6f1a79e5)`——
/// R237「体未开＝沿留」闭合）。绑定体内单调用站
/// [`HANDLE_REREGISTER_CALL_STATION`] 双进站＝R239 WS26ⓑ 定谳（−2 键支直落
/// ＋实值键支 `[+0x28]==−1` 回跳；序号≠−1 走第三出口 `[obj+0x18]` 直写、
/// 跳过本体＝「序号槽无描述符指定时复登记」两支同形）。
///
/// **体机制勘正（R240，裁决归消费窗注释级＝R241 本注落定）**＝按
/// `[obj+0x14]` 句柄符号位选臂：负支 `DAT_6fbe40a8+0x54`／正支 `+0x50`
/// 后置递增写 `[obj+0x18]`=旧值（站 [`HANDLE_REREGISTER_STATIONS`]）＝
/// **序号计数器分配非表再登记**——与绑定体新句柄支（`0x6f1a7748` 内联计数
/// 分配）同计数器同形。常量名锚定调用点语义（复登记），体级读法以本注为准。
pub const FN_HANDLE_REREGISTER: u32 = 0x6f1a_79b0;
/// 序号补配体体长（54B；体域 `[0x6f1a79b0,0x6f1a79e5)`——R240 ws16p [9] info）。
pub const HANDLE_REREGISTER_SIZE: u32 = 54;
/// 序号补配体八站（raw ws16p [1] asm 序＝R240 站表：符号位门 `0x6f1a79b3`／
/// 选臂跳 `0x6f1a79ba`／负支计数读+0x54 `0x6f1a79c3`／负支计数写
/// `0x6f1a79c9`／负支序号写 `0x6f1a79cd`／正支计数读+0x50 `0x6f1a79d8`／
/// 正支增量 `0x6f1a79db`(LEA)／正支序号写 `0x6f1a79e1`；正支计数写站
/// `0x6f1a79de` raw 在钉——R240 站表八站未列，注记不增删站表）。
pub const HANDLE_REREGISTER_STATIONS: [u32; 8] = [
    0x6f1a_79b3,
    0x6f1a_79ba,
    0x6f1a_79c3,
    0x6f1a_79c9,
    0x6f1a_79cd,
    0x6f1a_79d8,
    0x6f1a_79db,
    0x6f1a_79e1,
];
/// 复登记体调用站。
pub const HANDLE_REREGISTER_CALL_STATION: u32 = 0x6f1a_7720;
/// 复登记体 callers 恰一＝[`FN_HANDLE_BIND`] 私有（R240 ws16p [4]）。
pub const HANDLE_REREGISTER_CALLERS: [u32; 1] = [FN_HANDLE_BIND];
/// 句柄表单例（＝`LgaResolveChainStations::HANDLE_TABLE_SINGLETON` 同址）。
pub const HANDLE_TABLE_SINGLETON_JOIN: u32 = LgaResolveChainStations::HANDLE_TABLE_SINGLETON;
/// 句柄表序数计数器槽对（零描述符/−1 键支尾：句柄值＜0→负域 `[+0x54]`／
/// 否则正域 `[+0x50]` 自增后写 `[obj+0x18]`＝序号——句柄表单例新面槽）。
/// **第二消费者**＝序号补配体 [`FN_HANDLE_REREGISTER`] 同计数器同形
/// （R240 体级——双消费者单例槽）。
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
