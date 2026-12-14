//! WS30 双微体、三臂旁站、ThresholdLis 域与 CAgentTimer 调度上壳对（WSIM-EV10 R244 / WSIM-W8 R245）。

// ── WS30 双微体＋三臂旁站双体（WSIM-EV10 R244 取证；WSIM-W8 R245 消费
//    落注；纯登记面——engine 域不建模） ──
//
// 权威面＝`docs/evidence/e0231.md` 增补（WSIM-EV10·R244）§WS30 ①②③⑧⑨；
// 期望值源＝`evidence/summaries/e0231-ev10-static.txt`（sha256
// `b2bcdaa3…f23a4`，129/129 双跑同哈希）＋raw 五件
// `evidence/raw/out-20261211234644-ws17a-ev10a-stations-sjk0.json`／
// `…-ws17b-ev10b-timerface-s0ax.json`／`…-ws17c-ev10c-xrefs-tails-y3ru.json`／
// `…-ws17d-ev10d-tailasm-fctg.json`／`…-ws17e-ev10e-growasm-c0pn.json`＋
// 在库 R242 ws16w（e9e0 尾链推序钉值源）；探针
// `evidence/parsers/probe_e0231ev10_static.py`（129/129）＋
// `probe_e0231ev10_emu.py`（23/23，共享台 uc_emu32.py 在仓件）。

/// int 写原语孪生·直写形（0x6f039940；24B `[0x6f039940,0x6f039957)`；
/// E-0255 L159 AGILE int 写原语 0x6f039900 对合）：`MOV EDX,[ECX+0x78]`
/// 旧值（站 [`PROV_INT_WRITE_TWIN_OLD_READ`]）→`MOV EAX,[EBP+0x8]` 栈参
/// 新值→`MOV [ECX+0x78],EAX` 直写（站 [`PROV_INT_WRITE_TWIN_WRITE`]）→
/// `CALL 0x6f10d5d0`（站 [`PROV_INT_WRITE_TWIN_EMIT`]＝整数差报
/// [`FN_PROV_INT_EMITTER`] join）→RET 0x4；**孪生定性＝0x6f039900 同形异径**
/// （6f039900＝容器经 FUN_6f037350 句柄解析后写 [resolved+0x78]，本体＝
/// 已解析对象直写省解析）；**零引用站＝遗留构建变体候选**（callers=[]＋
/// REA xrefs=[]＋零桥 E8/E9 站=0＋dword 指针字=0＝非 vtable 槽值——
/// `region_pool_inner::POOL_TAKE_SIMPLE`/[`FN_INSERT_WRAPPER_F1_ORPHAN`]
/// 零引用判读同款；与 6f11eb30 纯虚槽进入形区分＝后者宿主类已闭＝
/// CPoPosBh@NIpse vt+0x28（WS31 ⑦〔R246；R249 落注〕），本体无在档宿主面）。
pub const FN_PROV_INT_WRITE_TWIN_DIRECT: u32 = 0x6f03_9940;
/// 孪生直写形体长（24B）。
pub const PROV_INT_WRITE_TWIN_DIRECT_SIZE: u32 = 24;
/// 孪生直写形旧值读站（`MOV EDX, dword ptr [ECX + 0x78]`）。
pub const PROV_INT_WRITE_TWIN_OLD_READ: u32 = 0x6f03_9943;
/// 孪生直写形直写站（`MOV dword ptr [ECX + 0x78], EAX`）。
pub const PROV_INT_WRITE_TWIN_WRITE: u32 = 0x6f03_994c;
/// 孪生直写形差报调用站（`CALL 0x6f10d5d0`）。
pub const PROV_INT_WRITE_TWIN_EMIT: u32 = 0x6f03_994f;

/// [obj+0x78] XOR 翻转原语（0x6f10d670；24B `[0x6f10d670,0x6f10d687)`）：
/// 旧值读（站 `0x6f10d673`）→`MOV EAX,[EBP+0x8]` 栈参→`XOR [ECX+0x78],EAX`
/// 翻转（站 [`PROV_INT_XOR_FLIP_XOR`]）→`CALL 0x6f10d5d0`（站
/// [`PROV_INT_XOR_FLIP_EMIT`]）→RET 0x4；callers=[]＋xrefs=[]＋零桥双扫描=0
/// ＝零引用站同款判读（遗留构建变体候选）。
pub const FN_PROV_INT_XOR_FLIP: u32 = 0x6f10_d670;
/// XOR 翻转原语体长（24B）。
pub const PROV_INT_XOR_FLIP_SIZE: u32 = 24;
/// XOR 翻转站（`XOR dword ptr [ECX + 0x78], EAX`）。
pub const PROV_INT_XOR_FLIP_XOR: u32 = 0x6f10_d679;
/// XOR 翻转原语差报调用站。
pub const PROV_INT_XOR_FLIP_EMIT: u32 = 0x6f10_d67f;

/// 'gis^' 三臂通知分发体（0x6f10ac50；141B `[0x6f10ac50,0x6f10acdc)`；三臂
/// [`FN_PROV_LER_DISPATCH_SELF`]/[`FN_PROV_LER_DISPATCH_ARM2`]/[
/// `FN_PROV_LER_DISPATCH_ARM1`] 旁站宿主）：当前项门 `CMP EDI,[ESI+0x20]`
/// （站 [`PROV_ARMSIDE_GIS_CUR_GATE`]；EDI=param_1）→同项支 `CALL [EAX+0x10]`
/// 虚调即返（站 `0x6f10ac63`）→置 bit23 `OR [ESI+0x4c],0x800000`（站
/// [`PROV_ARMSIDE_GIS_BIT_SET_STATION`]）→旗门三臂（bit10 `TEST 0x400` 站
/// `0x6f10ac73`→自投 `PROV_ARMSIDE_GIS_ARM_CALLS[0]`；bit8 `0x100` 站
/// `0x6f10ac8b`→臂2 [1]；bit9 `0x200` 站 `0x6f10aca3`→臂1 [2]；三臂投
/// 'gis^'×`[param_1+0x1c]`）→撤销门（param_1==[this+0x1c] ∧ `[entry+0x10]`
/// bit0==0→`CALL 0x6f109ef0`，站 `0x6f10accb`）→清 bit23 `AND 0xff7fffff`
/// （站 [`PROV_ARMSIDE_GIS_BIT_CLEAR_STATION`]）→RET 0x4；**进入形＝1 直调
/// 站（0x6f11f510 体内 0x6f11f52b）＋21 个 .rdata vtable 槽值＝22 xrefs＝
/// 广泛虚槽非孤儿**（E-0250e 在档七槽全中＋十五新槽；宿主＝CPoPosBh@NIpse
/// vt+0x48 薄宿主，WS31 ⑦①〔R246；R249 落注〕——见
/// [`FN_CPOPOSBH_VT48_GIS_HOST`]）。
pub const FN_PROV_ARMSIDE_GIS_DISPATCH: u32 = 0x6f10_ac50;
/// 'gis^' 分发体体长（141B）。
pub const PROV_ARMSIDE_GIS_SIZE: u32 = 141;
/// 报头键（'gis^'＝0x5e736967；LE 值序读法——E-0278 在档同键）。
pub const PROV_ARMSIDE_GIS_TAG: u32 = 0x5e73_6967;
/// 旗 dword 槽（`[this+0x4c]`——bit23 置位/清除与 bit10/8/9 旗门同槽）。
pub const PROV_ARMSIDE_GIS_FLAG_SLOT: u32 = 0x4c;
/// 置位旗（bit23＝0x800000）。
pub const PROV_ARMSIDE_GIS_BIT_SET: u32 = 0x80_0000;
/// 清除掩码（`AND 0xff7fffff`）。
pub const PROV_ARMSIDE_GIS_BIT_CLEAR: u32 = 0xff7f_ffff;
/// 三臂旗门掩码（bit10/bit8/bit9＝自投/臂2/臂1 序）。
pub const PROV_ARMSIDE_GIS_ARM_FLAG_GATES: [u32; 3] = [0x400, 0x100, 0x200];
/// 三臂调用站（自投 af00／臂2 ace0／臂1 ade0 序）。
pub const PROV_ARMSIDE_GIS_ARM_CALLS: [u32; 3] = [0x6f10_af00, 0x6f10_ace0, 0x6f10_ade0];
/// 当前项门站（`CMP EDI, dword ptr [ESI + 0x20]`）。
pub const PROV_ARMSIDE_GIS_CUR_GATE: u32 = 0x6f10_ac5a;
/// 置 bit23 站。
pub const PROV_ARMSIDE_GIS_BIT_SET_STATION: u32 = 0x6f10_ac6c;
/// 清 bit23 站（`AND dword ptr [ESI + 0x4c], 0xff7fffff`）。
pub const PROV_ARMSIDE_GIS_BIT_CLEAR_STATION: u32 = 0x6f10_acd0;
/// 撤销门调用站（`CALL 0x6f109ef0`）。
pub const PROV_ARMSIDE_GIS_UNDO_STATION: u32 = 0x6f10_accb;
/// 通知值槽（`[param_1+0x1c]`——三臂投值源）。
pub const PROV_ARMSIDE_GIS_VALUE_SLOT: u32 = 0x1c;

/// 'dne^' 三臂通知分发体（0x6f10ae60；121B `[0x6f10ae60,0x6f10aed8)`；无参
/// thiscall）：双目标空门 `[this+0x30]`（站 `0x6f10ae63`）∨`[this+0x40]`
/// （站 `0x6f10ae69`）→bit22 反相门（`SHR 0x16`＋`NOT`＋`TEST AL,1`，站
/// `0x6f10ae72`/`0x6f10ae75`/`0x6f10ae77`）→置 bit22 `OR 0x400000`（站
/// `0x6f10ae7b`）→旗门三臂（byte 域）：bit5 `TEST byte [ESI+0x4c],0x20`
/// （站 `0x6f10ae82`）→臂1 `CALL 0x6f10ade0('dne^',0,0)`（站
/// `PROV_ARMSIDE_DNE_ARM_CALLS[0]`=0x6f10ae91）／bit4 `0x10`（站
/// `0x6f10ae96`）→臂2 `CALL 0x6f10ace0`（站 [1]=0x6f10aea7）／bit6 `0x40`
/// （站 `0x6f10aeac`）→自投 `CALL 0x6f10af00('dne^',0)`（站 [2]=0x6f10aebb）
/// →bit20 撤销门（站 `0x6f10aec0`→`CALL 0x6f109ef0` 站 `0x6f10aecb`）→清
/// bit22 `AND 0xffbfffff`（站 `0x6f10aed0`）→RET（无栈参）；**进入形＝
/// e0278 摘链对私有**（callers=REA xrefs 恰 `PROV_ARMSIDE_DNE_ENTRY_SITES` 全表
/// ，体内 call 站 0x6f10afc7/0x6f10b027；E-0278「先 0x6f10af80 摘 list1」
/// 在档 join）；**'dne^'(0x5e656e64)＝'^'(0x5e) 尾键族第四键新面**
/// （le4 机械转写；E-0267 §4 域界同标注）。
pub const FN_PROV_ARMSIDE_DNE_DISPATCH: u32 = 0x6f10_ae60;
/// 'dne^' 分发体体长（121B）。
pub const PROV_ARMSIDE_DNE_SIZE: u32 = 121;
/// 报头键（'dne^'＝0x5e656e64；LE 值序读法——'^' 尾键族第四键新面）。
pub const PROV_ARMSIDE_DNE_TAG: u32 = 0x5e65_6e64;
/// 置位旗（bit22＝0x400000）。
pub const PROV_ARMSIDE_DNE_BIT_SET: u32 = 0x40_0000;
/// 清除掩码（`AND 0xffbfffff`）。
pub const PROV_ARMSIDE_DNE_BIT_CLEAR: u32 = 0xffbf_ffff;
/// 三臂旗门 byte 掩码（bit5/bit4/bit6＝臂1/臂2/自投序）。
pub const PROV_ARMSIDE_DNE_ARM_FLAG_BYTES: [u8; 3] = [0x20, 0x10, 0x40];
/// 三臂调用站（臂1 ade0／臂2 ace0／自投 af00 序——旗门 bit5/4/6 序）。
pub const PROV_ARMSIDE_DNE_ARM_CALLS: [u32; 3] = [0x6f10_ade0, 0x6f10_ace0, 0x6f10_af00];
/// bit20 撤销门旗（0x100000）。
pub const PROV_ARMSIDE_DNE_UNDO_FLAG: u32 = 0x10_0000;
/// 进入站对（e0278 摘链对私有＝REA xrefs 全表；体内 call 站
/// 0x6f10afc7/0x6f10b027）。
pub const PROV_ARMSIDE_DNE_ENTRY_SITES: [u32; 2] = [0x6f10_af80, 0x6f10_afe0];

// ── WS30 ThresholdLis 域（FloatListener 域＋收敛候选提交体＋'sil^' 差报
//    发射体＋阈值谓词；R244 取证、R245 消费落注；纯登记面） ──

/// FloatListener_OnChange（0x6f10dc00；**在档命中即引零重证**＝E-0247 事实
/// 三端到端在档＋e0310 摘要 172B 全体 sha256 `d71afea3…7458`；'sil^' 发射
/// 体 callers 之一）。本体面归 E-0247 域不建模。
pub const FN_FLOAT_LISTENER_ON_CHANGE: u32 = 0x6f10_dc00;

/// ThresholdLis 收敛候选提交体（FUN_6f10dff0；134B `[0x6f10dff0,0x6f10e075)`；
/// callers 恰 [`THRESHOLD_LIS_LIVE_COMMIT_CALLERS`]＝体未逐沿留）：头站
/// TARGET getter `CALL 0x6f10e1d0`（站 [`THRESHOLD_LIS_LIVE_COMMIT_GETTER`]＝
/// [`PROV_TARGET_GETTER_TRIPLE`] 三体之一）→空门 `TEST ESI,ESI`＋旗门
/// `TEST byte [ESI+0x4f],0x1`（站 [`THRESHOLD_LIS_LIVE_COMMIT_FLAG_GATE`]）→
/// 撤销支 `CALL 0x6f109ef0`（站 `0x6f10e06b`）→live 读 `CALL 0x6f10d790`
/// （站 `0x6f10e011`＝E-0323 ⑸ 读链 join）→软乘 `CALL 0x6f0527e0`（站
/// `0x6f10e01d`；rate `[target+0x7c]`）→软加 `CALL 0x6f0529d0`（站
/// `0x6f10e029`；base `[target+0x78]`）→钳 `[+0x80,+0x84]`→尾投
/// `CALL 0x6f10df50`（站 [`THRESHOLD_LIS_LIVE_COMMIT_TAIL`]；ECX=this、
/// 栈=&钳值）＝**头三站同算法形第四实例**（[`FN_PROV_LIVE_COMMIT`] ea90／
/// [`FN_PROV_QUANTIZER`] e9e0 同族；[`FN_PROV_FLOAT_SETTER`] 头部收敛提交
/// 前置同域）。
pub const FN_THRESHOLD_LIS_LIVE_COMMIT: u32 = 0x6f10_dff0;
/// 收敛候选提交体体长（134B）。
pub const THRESHOLD_LIS_LIVE_COMMIT_SIZE: u32 = 134;
/// 收敛候选提交体 callers 恰 2（双上游体级＝WS31 ①〔R246；R249 落注〕：
/// [`FN_PROV_DIR_WRITE_VARIANT`]（dir=[lis+0x54] 直写变体）＋
/// [`FN_PROV_L_WRITE_VARIANT`]（L=[lis+0x50] 解引用写变体）；两体自身
/// callers＝单一共享 [`FN_PROV_DOUBLE_FLAG_LOADER`]（WS32 ⑥）——上游链
/// 全闭）。
pub const THRESHOLD_LIS_LIVE_COMMIT_CALLERS: [u32; 2] = [0x6f10_e5b0, 0x6f10_e660];
/// TARGET getter 调用站（`CALL 0x6f10e1d0`）。
pub const THRESHOLD_LIS_LIVE_COMMIT_GETTER: u32 = 0x6f10_dffa;
/// 旗门站（`TEST byte ptr [ESI + 0x4f], 0x1`——`[target+0x4f]` bit0）。
pub const THRESHOLD_LIS_LIVE_COMMIT_FLAG_GATE: u32 = 0x6f10_e005;
/// 尾投站（`CALL 0x6f10df50`）。
pub const THRESHOLD_LIS_LIVE_COMMIT_TAIL: u32 = 0x6f10_e05e;

/// 'sil^' 差报条件发射体（FUN_6f10df50；147B `[0x6f10df50,0x6f10dfe2)`；
/// callers=[`FN_FLOAT_LISTENER_ON_CHANGE`, `FN_THRESHOLD_LIS_LIVE_COMMIT`]
/// ＝**FloatListener 域与 dff0 收敛域共享发射体**）：栈 cookie DAT_6fb6a774
/// （站 `0x6f10df56`＝E-0169 join 同 [`FN_PROV_INT_EMITTER`]）→阈值判定
/// `CALL 0x6f10e9a0`（站 [`THRESHOLD_LIS_EMITTER_PREDICATE_CALL`]）→返 0→
/// **出界支距离监视 `CALL 0x6f10e380`**（站 [`THRESHOLD_LIS_EMITTER_OOB`]＝
/// R240 在档零重证）→返 1→撤销 `CALL 0x6f109ef0`（站
/// [`THRESHOLD_LIS_EMITTER_UNDO`]）＋报体满写窗 [`PROV_REPORT_WINDOW_BYTES`]
/// （0x2C＝+0x00..+0x28 十一 dword——raw ws17c 站级机械解码：+0x00=
/// 'sil^'(0x5e6c6973)／+0x04/+0x08='ltr`'(0x6072746c)×2〔le4 机械转写〕／
/// +0x0c=this(ESI)／+0x10..+0x1f=0（MOVDQU 16B 站 `0x6f10dfaa`）／+0x20=0
/// （站 `0x6f10df95`）／+0x24=−1（站 `0x6f10dfa3`）／+0x28=−1（站
/// `0x6f10df9c`）＝整数差报同构 0x2C 报体；**WS30 ⑥「报体满写窗 0x28／
/// +0x20/+0x24=−1」记法勘正候选＝`e0231.md` 勘误注记二 (d)**——本窗消费期
/// 对拍发现）→[this+0x30] 空门（站 `0x6f10dfaf`）→`[目标]->vt+0x20(&报)`
/// 直投（站 [`THRESHOLD_LIS_EMITTER_DIRECT`]）→RET 0x4；'sil^'/'ltr`' 标签
/// 对＝E-0278 L1360 在档→**NIpse::CPoReThresholdLis（0x6f960724）＝
/// ThresholdLis（阈值监听）provider 域 join**（'`'(0x60) 尾族＝E-0267 §4
/// 同域；E-0247 FloatListener 命名同域互证）。
pub const FN_THRESHOLD_LIS_EMITTER: u32 = 0x6f10_df50;
/// 'sil^' 发射体体长（147B）。
pub const THRESHOLD_LIS_EMITTER_SIZE: u32 = 147;
/// 'sil^' 发射体 callers 恰 2（dc00 在档＋dff0 新收口）。
pub const THRESHOLD_LIS_EMITTER_CALLERS: [u32; 2] = [0x6f10_dc00, 0x6f10_dff0];
/// 报头键（'sil^'＝0x5e6c6973；LE 值序读法）。
pub const THRESHOLD_LIS_EMITTER_TAG_HEAD: u32 = 0x5e6c_6973;
/// 报键对（'ltr`'＝0x6072746c ×2——报+0x04/+0x08）。
pub const THRESHOLD_LIS_EMITTER_TAG_PAIR: u32 = 0x6072_746c;
/// 阈值判定调用站（`CALL 0x6f10e9a0`）。
pub const THRESHOLD_LIS_EMITTER_PREDICATE_CALL: u32 = 0x6f10_df67;
/// 撤销调用站（阈值返 1 支）。
pub const THRESHOLD_LIS_EMITTER_UNDO: u32 = 0x6f10_df72;
/// 出界支距离监视调用站（阈值返 0 支）。
pub const THRESHOLD_LIS_EMITTER_OOB: u32 = 0x6f10_dfcd;
/// 直投站（`CALL dword ptr [EAX + 0x20]`）。
pub const THRESHOLD_LIS_EMITTER_DIRECT: u32 = 0x6f10_dfb9;

/// 阈值谓词（FUN_6f10e9a0；49B `[0x6f10e9a0,0x6f10e9d0)`）：soft_sub
/// [`FN_SOFT_SUB`] **标准三参形单推**（站 [`THRESHOLD_LIS_PRED_SOFTSUB`]；
/// ECX=`&[EBP+0x8]` 自参槽复用=dst、EDX=param_1 值指针、栈=`&[this+0x50]`
/// 零元——与量化体尾链双推形对照＝单/双推两形并存实证）→abs 位
/// `AND EAX,0x7fffffff`（站 [`THRESHOLD_LIS_PRED_ABS`]）→`COMISS`（站
/// [`THRESHOLD_LIS_PRED_COMISS`]；XMM0=[`THRESHOLD_LIS_MGR_THRESHOLD_CELL`]
/// 装载站 `0x6f10e9b2`）vs |value−零元|→`SETA AL`（站 `0x6f10e9ca`）→
/// RET 0x4。
///
/// **双阈值源定谳（WS31 ⑥〔R246；R249 落注〕）＝两槽两源两谓词，非同一槽
/// 双读**：(a) `[0x6fbc5fd8]`＝E-0247 FloatListener 域 **eps（容差带半宽）**
/// 槽（e0247.md L180 在档；静态初始化器 `0x6f003450`/"0.005"@0x6f9612c0 经
/// 软 atof 0x6f053bf0→0x3ba3d70a=0.005f；盘面 BSS 零＝运行期赋值）——
/// 「mgr+0x28」＝0x6fbc5fb0+0x28 同址算术读法，语义名在档非未名槽；本谓词
/// 即 eps 邻域判定 `eps>|value−L|`（比较基址 `LEA EAX,[ECX+0x50]` 站
/// `0x6f10e9a6`）；(b) `DAT_6fb59470`＝另一源：常量池 ε＝0x3556bf95
/// ≈**8e-7**（0x3556bf95 位级复算 7.9965e-7——「2.13e-6/2.133e-6」旧记法
/// ＝换算笔误，裁定＝`e0250.md` 勘误注记〔R248〕；e0231.md L845/L1349
/// 「ε 门 [0x6fb59470]=8e-7」同档互证）＝timer walker 冲零容差＋R240 距离
/// 监视 6f10e380 `≥` 臂消费。「零元」记法域内正名候选＝[lis+0x50]＝
/// E-0247 在档字段 **L（阈值）**（e0250.md 对账注记；dff0 双上游写槽 join
/// dir=[lis+0x54]/L=[lis+0x50]＝WS31 ①闭环）。
pub const FN_THRESHOLD_LIS_PREDICATE: u32 = 0x6f10_e9a0;
/// 阈值谓词体长（49B）。
pub const THRESHOLD_LIS_PREDICATE_SIZE: u32 = 49;
/// 软减调用站（`CALL 0x6f0528b0`）。
pub const THRESHOLD_LIS_PRED_SOFTSUB: u32 = 0x6f10_e9ad;
/// abs 位站（`AND EAX, 0x7fffffff`）。
pub const THRESHOLD_LIS_PRED_ABS: u32 = 0x6f10_e9bc;
/// COMISS 站（mgr 阈值槽 vs |value−零元|）。
pub const THRESHOLD_LIS_PRED_COMISS: u32 = 0x6f10_e9c6;
/// mgr 静态基（`[0x6fbc5fb0]`＝WS30 ⑦ 读法；地址与 tick_consumers
/// `TIMER_FAMILY_ARRAY_SLOT_E0231` 同址——身份 join 观察，语义名沿留）。
pub const THRESHOLD_LIS_MGR_BASE: u32 = 0x6fbc_5fb0;
/// mgr 阈值槽（`[0x6fbc5fd8]`＝mgr 基+0x28 槽）。
pub const THRESHOLD_LIS_MGR_THRESHOLD_CELL: u32 = 0x6fbc_5fd8;

// ── WS30 CAgentTimer 调度上壳对（AI 域 insert-wrapper 族上游；R244 取证、
//    R245 消费落注；纯登记面） ──
//
// ── WSIM-EV13 ③（R256）CAgentTimer 0.03f 周期键驱动链交叉注（R257 落注；
//    权威面=e0250.md 增补十③；产品承载注=motion_walk.rs 帧泵链序节；纯
//    登记面） ──

/// CAgentTimer 周期键 0x8026a（CGameState+0x294 内嵌实例；vftable 写站
/// 0x6f262c8f；slot2=ScheduleImpl 0x6f042fc0/slot3=fire 0x6f043ad0；订阅/
/// 注销对 FUN_6f26de60→FUN_6f043700(+0x294,&DAT_6fbb82c4,0x8026a,·,1,0)／
/// FUN_6f0434f0＝[`FN_PROV_CANCEL_PRIMITIVE`] 同族 cancel join）。事件分派
/// case 0x8026a 臂 FUN_6f26b620 首跑行走链泵＝产品 motion_due_batch 等价性
/// 判定锚（详注单源=motion_walk.rs，本档不复制）。
pub const GAME_STATE_TIMER_KEY_8026A: u32 = 0x8026a;

/// CTimerWar3 vt+0x08 ScheduleImpl（0x6f042fc0；**在档命中即引零重证**＝
/// E-0310「+0x40 游戏时队列/+0x44 实时队列/max(dur,1e-4f)/expire=queue.now+
/// dur」＋timerev3 J2「订阅 clock-sel 变体」eps 钳宿主；R242 callers join
/// 与 E-0310「插入 CTimerNode」对合）。本体面归 E-0310 域不建模。
pub const FN_CTIMER_WAR3_SCHEDULE_IMPL: u32 = 0x6f04_2fc0;

/// CAgentTimer 堆首入包装上壳（0x6f0432c0；137B `[0x6f0432c0,0x6f043348)`；
/// callers 恒 [`FN_CAGENT_TIMER_CLOCK_SEL_SHELL`] 私有＝[`FN_INSERT_WRAPPER_F1_ORPHAN`]
/// 注 6f043670 五 callers 之一收口）：`CALL 0x6f04d4f0` 首读（站
/// `0x6f0432d0`）→零门返 0（XOR EAX,EAX，站 `0x6f04333f`）→`CALL
/// 0x6f0527b0` 链 2 站（站 `0x6f0432e0`/`0x6f0432ea`）＋`CALL 0x6f04d4f0`
/// 链 3 站（站 `0x6f0432f5`/`0x6f043300`/`0x6f04330b`）喂值→5 参栈装填
/// （[EBP+8]=param_1／&[EBP-0x14]=param_2／[EBP-0x10] 按值=param_3／
/// &[EBP-0xc]=param_4／[EBP-0x8]=param_5）→AI 域堆首入 `CALL 0x6f043670`
/// （站 [`CAGENT_TIMER_SCHEDULE_SHELL_INSERT`]；ECX=EDX 入＝队——R242 堆首
/// 入包装体 join）→条目非零且 [EBP-0x18]≠0→周期旗 `OR [EAX+0x10],0x1`
/// （站 [`CAGENT_TIMER_SCHEDULE_SHELL_PERIODIC`]＝[`ENTRY_FLAG_PERIODIC`]
/// join）→RET 0x4；与 6f043670 条目装填槽律 {+0x18=param_1/+0x1c=*param_2/
/// +8=param_3/+4=due=*param_4/+0x14=param_5} 逐槽对合。
pub const FN_CAGENT_TIMER_SCHEDULE_SHELL: u32 = 0x6f04_32c0;
/// 堆首入包装上壳体长（137B）。
pub const CAGENT_TIMER_SCHEDULE_SHELL_SIZE: u32 = 137;
/// AI 域堆首入调用站（`CALL 0x6f043670`）。
pub const CAGENT_TIMER_SCHEDULE_SHELL_INSERT: u32 = 0x6f04_3328;
/// 周期旗置位站（`OR dword ptr [EAX + 0x10], 0x1`）。
pub const CAGENT_TIMER_SCHEDULE_SHELL_PERIODIC: u32 = 0x6f04_3333;

/// CAgentTimer clock_sel 分派上壳（0x6f043530；86B `[0x6f043530,0x6f043585)`；
/// callers 恰 [`CAGENT_TIMER_CLOCK_SEL_SHELL_CALLERS`] 三上游；**WS31 ②
/// slot9 新钉＝CAgentTimer vt（0x6f95254c，12 dword 解码）slot9=[0x6f952570]
/// ＝本体内**——slot9 族＝装载/恢复族：基类读旗字节调度／Extended 全量续读
/// 两 word＋一 dword）：
/// mgr=`[0x6fbb82bc]`（站 `0x6f043534`＝EvtSched 子系统单例，E-0231 在档
/// disp32 普查面）→前置 `CALL 0x6f037be0(param_1,&[this+8])`（站
/// `0x6f043544`＝[`FN_CAGENT_TIMER_AGL_SYNC`] 体级 WS31 ②）→`CALL 0x6f04d4f0`
/// 读 [this+0x10]（站
/// `0x6f043550`）→bit2 门 `TEST byte [ESI],0x4`（站 `0x6f043555`）分派
/// EDX=[mgr+0x44]（实时，站 `0x6f04355a`）/ [mgr+0x40]（游戏时，站
/// `0x6f043570`）＝**E-0310 同 mgr 槽对合**→[`FN_CAGENT_TIMER_SCHEDULE_SHELL`]
/// `(ECX=param_1, EDX=队, 栈arg=this)`（站 [`CAGENT_TIMER_CLOCK_SEL_SHELL_CALLS`]
/// 两支）→`[this+0xc]=条目`（站 `0x6f043566`/`0x6f04357c`）→RET 0x4。
pub const FN_CAGENT_TIMER_CLOCK_SEL_SHELL: u32 = 0x6f04_3530;
/// clock_sel 分派上壳体长（86B）。
pub const CAGENT_TIMER_CLOCK_SEL_SHELL_SIZE: u32 = 86;
/// clock_sel 分派上壳 callers 恰 3＝**1 直调＋2 vt slot9 固定槽虚调**
/// （WS31 ②〔R246；R249 落注〕负断言：两体零直调 6f043530——ws17c
/// procedure_callers 构成）：0x6f043590＝CAgentTimerExtended vt slot9 装载体
/// [`FN_CPAGENT_TIMER_EXTENDED_SLOT9`]；0x6f3c4e30＝共享版本括号分派帮助体
/// [`FN_VERSION_BRACKET_HELPER`]（非槽方法，WS32 ④）；0x6f4c0c90＝
/// InstanceGenerator<CBuffCripple> vt+0x4c slot19 [`FN_INSTGEN_CBUFFCRIPPLE`]
/// （WS32 ④）。
pub const CAGENT_TIMER_CLOCK_SEL_SHELL_CALLERS: [u32; 3] = [0x6f04_3590, 0x6f3c_4e30, 0x6f4c_0c90];
/// clock_sel 双队槽（mgr+0x44=实时／mgr+0x40=游戏时；E-0310 同槽对合）。
pub const CAGENT_TIMER_CLOCK_SLOTS: [u32; 2] = [0x44, 0x40];
/// 分派两支调用站（bit2 置/清序）。
pub const CAGENT_TIMER_CLOCK_SEL_SHELL_CALLS: [u32; 2] = [0x6f04_3561, 0x6f04_3577];
