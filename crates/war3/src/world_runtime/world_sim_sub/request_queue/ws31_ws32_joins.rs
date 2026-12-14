//! WS31/WS32 登记面、执行域链 join 与交叉互证/负普查（WSIM-EV11/EV12 / WSIM-W9 R249）。

use crate::world_runtime::motion_dispatch;

// ── WS31 prov 域四体＋调度域四体＋WS32 类属/取消旗写读闭环（WSIM-EV11
//    R246／WSIM-EV12 R248 取证；WSIM-W9 R249 消费落注；纯登记面——engine
//    域不建模，维持 R231/R233 取舍） ──
//
// 权威面＝`docs/evidence/e0231.md` 增补（WSIM-EV11·R246）§WS31 ①②④⑥⑦＋
// 增补（WSIM-EV12·R248）§WS32 ①③④⑤⑥；期望值源＝
// `evidence/summaries/e0231-ev11-static.txt`（sha256 `e115d62c…bb98e`，
// 134/134 双跑同哈希）＋`evidence/summaries/e0231-ev12-static.txt`（sha256
// `df69b27f…97e58`，64/64 双跑同哈希）＋raw `evidence/raw/
// out-20261212005044-ws18a-ev11a-provbodies-sz8j.json`（R246）＋
// `out-20261212013431-ws19a-ev12a-sidebodies-dloy.json`／
// `out-20261212013436-ws19b-ev12b-callers-vtable-flags-0wqp.json`／
// `out-20261212013849-ws19c-ev12c-dualwrite-caller-gq4n.json`（R248）sha256
// 直钉；探针 `evidence/parsers/probe_e0231ev11_static.py`／
// `probe_e0231ev12_static.py`。

/// ThresholdLis/FloatListener 域**双旗装载体**（FUN_6f045060；WS32 ⑥ 体级；
/// 46B `[0x6f045060,0x6f04508d)`；RET 0x8；raw ws19c asm）：`(ECX=holder,
/// v1, v2)`——`6f037350([holder+0x8],[holder+0xc])` 句柄解析（站
/// [`PROV_DOUBLE_FLAG_RESOLVE`]，WS31 ② 同原语）→lis→
/// [`FN_PROV_DIR_WRITE_VARIANT`]`(lis,v1,flag=0)`（站
/// [`PROV_DOUBLE_FLAG_DIR_CALL`]＝dir=[lis+0x54] 延迟写、跳 dff0 条件提交）
/// →[`FN_PROV_L_WRITE_VARIANT`]`(lis,v2,flag=1)`（站
/// [`PROV_DOUBLE_FLAG_L_CALL`]＝L=[lis+0x50] 提交写、flag=1＝dff0 条件提交）
/// ＝E-0247 L180 dir/L 字段表 join 闭环（dir 延迟写＋L 提交写的装载体顺序）；
/// **e5b0/e660 自身 callers＝单一共享本体**（WS32 ⑥ procedure_callers 两件
/// 各恰 [0x6f045060]；上游 callers 未取＝R248 沿留）。
pub const FN_PROV_DOUBLE_FLAG_LOADER: u32 = 0x6f04_5060;
/// 双旗装载体体长（46B）。
pub const PROV_DOUBLE_FLAG_LOADER_SIZE: u32 = 46;
/// 句柄解析调用站（`CALL 0x6f037350`）。
pub const PROV_DOUBLE_FLAG_RESOLVE: u32 = 0x6f04_506a;
/// dir 臂调用站（`CALL 0x6f10e5b0`，flag=0）。
pub const PROV_DOUBLE_FLAG_DIR_CALL: u32 = 0x6f04_5078;
/// L 臂调用站（`CALL 0x6f10e660`，flag=1）。
pub const PROV_DOUBLE_FLAG_L_CALL: u32 = 0x6f04_5084;

/// dff0 双上游·**dir=[lis+0x54] 直写变体**（FUN_6f10e5b0；WS31 ① 体级；
/// 24B `[0x6f10e5b0,0x6f10e5c7)`；RET 0x8；raw ws18a asm）：`(ECX=lis,
/// 栈=v, flag)`——flag 门 `CMP dword ptr [EBP+0xc],0x0`（站
/// [`PROV_DIR_WRITE_GATE`]）→`[lis+0x54]=v`（站 [`PROV_DIR_WRITE_STATION`]）
/// →flag≠0→`CALL 0x6f10dff0` 条件提交（站 [`PROV_DIR_WRITE_COMMIT`]）＝
/// E-0247 L180 FloatListener 字段 **dir=[lis+0x54]** 槽 join（改方向 dir 后
/// 条件重收敛）。
pub const FN_PROV_DIR_WRITE_VARIANT: u32 = 0x6f10_e5b0;
/// dir 直写变体体长（24B）。
pub const PROV_DIR_WRITE_VARIANT_SIZE: u32 = 24;
/// dir 变体 flag 门站（`CMP dword ptr [EBP + 0xc], 0x0`）。
pub const PROV_DIR_WRITE_GATE: u32 = 0x6f10_e5b3;
/// dir 变体直写站（`MOV dword ptr [ECX + 0x54], EAX`）。
pub const PROV_DIR_WRITE_STATION: u32 = 0x6f10_e5ba;
/// dir 变体条件提交站（`CALL 0x6f10dff0`）。
pub const PROV_DIR_WRITE_COMMIT: u32 = 0x6f10_e5bf;

/// dff0 双上游·**L=[lis+0x50] 解引用写变体**（FUN_6f10e660；WS31 ① 体级；
/// 26B `[0x6f10e660,0x6f10e679)`；RET 0x8；raw ws18a asm）：`(ECX=lis,
/// 栈=&v, flag)`——flag 门（站 `0x6f10e663`）→`MOV EAX,[EAX]` 解参（站
/// `0x6f10e66a`）→`[lis+0x50]=*v`（站 [`PROV_L_WRITE_STATION`]）→同款
/// dff0 条件提交（站 [`PROV_L_WRITE_COMMIT`]）＝E-0247 L180 字段 **L（阈值）**
/// 槽 join（改阈值 L 后条件重收敛）——「零元」正名候选锚（[`FN_THRESHOLD_LIS_PREDICATE`] 注）。
pub const FN_PROV_L_WRITE_VARIANT: u32 = 0x6f10_e660;
/// L 解引用写变体体长（26B）。
pub const PROV_L_WRITE_VARIANT_SIZE: u32 = 26;
/// L 变体解参站（`MOV EAX, dword ptr [EAX]`）。
pub const PROV_L_WRITE_DEREF: u32 = 0x6f10_e66a;
/// L 变体解引用写站（`MOV dword ptr [ECX + 0x50], EAX`）。
pub const PROV_L_WRITE_STATION: u32 = 0x6f10_e66c;
/// L 变体条件提交站（`CALL 0x6f10dff0`）。
pub const PROV_L_WRITE_COMMIT: u32 = 0x6f10_e671;
/// FloatListener 域双字段槽（dir=[lis+0x54]／L=[lis+0x50]——E-0247 L180
/// 字段表单源 join；R246/R248 两体写槽对合）。
pub const FLOAT_LISTENER_DIR_SLOT: u32 = 0x54;
pub const FLOAT_LISTENER_L_SLOT: u32 = 0x50;

/// ac50 'gis^' 分发体宿主＝**CPoPosBh@NIpse vt+0x48 薄宿主**（FUN_6f11f510；
/// WS31 ⑦① 体级；32B `[0x6f11f510,0x6f11f52f)`；RET 0x4；raw ws18a asm；
/// e0250e L548 `+0x048 0x6f960a1c: 0x6f11f510`∈CPoPosBh vtable 段在档）：
/// `CMP [ECX+0xbc],arg` 同条目门（站 [`CPOPOSBH_VT48_CUR_GATE`]）→相等→
/// `CALL 0x6f11ea40` 快路（站 [`CPOPOSBH_VT48_QUICK_CALL`]）→RET；否则 arg
/// 重装 `[EBP+0x8]=EAX`→**`JMP 0x6f10ac50` 尾跳**（站
/// [`CPOPOSBH_VT48_TAILJMP`]）＝WS30 ②「1 直调站」本体＝尾跳形直进。
pub const FN_CPOPOSBH_VT48_GIS_HOST: u32 = 0x6f11_f510;
/// CPoPosBh vt+0x48 薄宿主体长（32B）。
pub const CPOPOSBH_VT48_HOST_SIZE: u32 = 32;
/// 同条目门站（`CMP EAX, dword ptr [ECX + 0xbc]`）。
pub const CPOPOSBH_VT48_CUR_GATE: u32 = 0x6f11_f516;
/// 快路调用站（`CALL 0x6f11ea40`）。
pub const CPOPOSBH_VT48_QUICK_CALL: u32 = 0x6f11_f51e;
/// 尾跳站（`JMP 0x6f10ac50`）。
pub const CPOPOSBH_VT48_TAILJMP: u32 = 0x6f11_f52b;

/// 6f11f510 同条目**快路体**（FUN_6f11ea40；WS31 ④ 体级；35B
/// `[0x6f11ea40,0x6f11ea62)`；raw ws18d asm；与 [`FN_PROV_DOUBLE_FLAG_LOADER`]
/// 上游同域＝prov 道 +0xbc 条目族）：`CALL 0x6f11f530`（站
/// [`PROV_QUICK_LANE_CANCEL_CALL`]＝[`FN_PROV_CANCEL_THIN`] 取消旗写方）→
/// `CALL 0x6f11e850`（站 [`PROV_QUICK_LANE_ORIENT_CALL`]＝
/// [`FN_PROV_ORIENTATION_QUERY`] 朝向查询）→非零门→`PUSH &this[0xc0]`＋
/// `CALL 0x6f11f280`（站 [`PROV_QUICK_LANE_ADVANCE_CALL`]＝E-0323 ⑹ 属性
/// 动画推进体在档命中即引）＝+0xc0 组推进。
pub const FN_PROV_QUICK_LANE: u32 = 0x6f11_ea40;
/// 快路体体长（35B）。
pub const PROV_QUICK_LANE_SIZE: u32 = 35;
/// 快路体三调用站（取消旗薄变体／朝向查询／属性动画推进序）。
pub const PROV_QUICK_LANE_CANCEL_CALL: u32 = 0x6f11_ea43;
pub const PROV_QUICK_LANE_ORIENT_CALL: u32 = 0x6f11_ea4a;
pub const PROV_QUICK_LANE_ADVANCE_CALL: u32 = 0x6f11_ea5c;

/// **CRlProperty::LoadFieldsFromStream(reader) 形定谳**（FUN_6f10d700；
/// WS31 ⑦＋WS32 ④ 体级；62B `[0x6f10d700,0x6f10d73d)`；raw ws18a asm；
/// CRlProperty@NIpse vt+0x28——e0250e L347 `+0x028 0x6f960534: 0x6f10d700`
/// ∈段 [0x6f96050c,0x6f960558) RTTI .?AVCRlProperty@NIpse@@ 在档）：
/// 头站 `CALL 0x6f10a480`（站 [`CRRLPROP_LOAD_HEADER_CALL`]＝
/// [`FN_CRRLPROP_LOAD_HEADER`] 装载头段，ECX=this=dest、栈=src=reader）→
/// `6f10a580` ×2（dest+0x50/+0x60；站 `0x6f10d715`/`0x6f10d71f`）→
/// `6f0527b0` 写穿（dest+0x70；站 `0x6f10d729`）→尾 `JMP 0x6f04d4f0`
/// （arg=dest+0x74，站 `0x6f10d739`）＝四组 (+0x50/+0x60/+0x70/+0x74)
/// 逐组读入；WS29 ⑨「b7c0 头站」类属面闭合。
pub const FN_CPRLPROPERTY_LOAD_FIELDS: u32 = 0x6f10_d700;
/// LoadFieldsFromStream 体长（62B）。
pub const CPRLPROPERTY_LOAD_FIELDS_SIZE: u32 = 62;
/// 装载头段调用站（`CALL 0x6f10a480`）。
pub const CRRLPROP_LOAD_HEADER_CALL: u32 = 0x6f10_d70b;

/// **域对象流装载头段**（FUN_6f10a480；WS32 ③ 体级；108B
/// `[0x6f10a480,0x6f10a4eb)`；RET 0x4；raw ws19a asm）：`(this=dest 域对象,
/// 栈=reader)`——`6f0527b0(reader,&dest+0x44)` float（站
/// [`CRRLPROP_HDR_FLOAT_CALL`]）→`6f04d4f0/6f04d4c0(reader,&dest+0x48/
/// +0x4c)` 双 dword（站 `0x6f10a49b`/`0x6f10a4a6`＝出参读原语对
/// [`FN_PROV_OUTPARAM_TWIN_D`]/[`FN_PROV_OUTPARAM_TWIN_F`] join）→
/// `6f10a4f0(&dest+0x24/+0x34, reader)` ×2 双子容器（站 `0x6f10a4af`/
/// `0x6f10a4b8`）→`ECX=[0x6fbc5fb0]`（全局 mgr；E-0247 eps 0x6fbc5fb0+0x28
/// 同 manager 面）＋`6f108da0(dest)`→句柄（站 `0x6f10a4c4`＝WS24 镜像族
/// 同列）→`6f10a3f0(reader, 句柄, dest)` ×2→`dest+0x1c/+0x20`（站
/// `0x6f10a4d0`/`0x6f10a4dd`，写站 `0x6f10a4d8`/`0x6f10a4e4`）；**callers
/// 11 站**（[`CRRLPROP_HDR_CALLERS`]，0x6f10d700∈中＝prov lane 重建族全景
/// join，本档 L1708 在档）。
pub const FN_CRRLPROP_LOAD_HEADER: u32 = 0x6f10_a480;
/// 装载头段体长（108B）。
pub const CRRLPROP_LOAD_HEADER_SIZE: u32 = 108;
/// float 读调用站（`CALL 0x6f0527b0`，&dest+0x44）。
pub const CRRLPROP_HDR_FLOAT_CALL: u32 = 0x6f10_a490;
/// 全局 mgr 装载站（`MOV ECX, dword ptr [0x6fbc5fb0]`）。
pub const CRRLPROP_HDR_MGR_LOAD: u32 = 0x6f10_a4bd;
/// 装载头段 callers 恰 11（0x6f10d700∈中；WS24 镜像对族 d2f0·d310/
/// dcb0·dce0/dd20 与 d700 头站同列）。
pub const CRRLPROP_HDR_CALLERS: [u32; 11] = [
    0x6f0f_2ad0,
    0x6f0f_2b80,
    0x6f10_b740,
    0x6f10_b780,
    0x6f10_d2f0,
    0x6f10_d310,
    0x6f10_d700,
    0x6f10_dcb0,
    0x6f10_dce0,
    0x6f10_dd20,
    0x6f11_ddc0,
];

/// 出参读原语对·dword 变体（FUN_6f04d4c0；WS31 ① 体级；48B；`(ECX=reader;
/// 栈=&out)`：`6f04d310(需 4)` 可用检查→`*out=[[+0x4]−[+0x8]+[+0x14]]`
/// dword 读→`[+0x14]+=4` 游标推进（站 [`PROV_OUTPARAM_CURSOR_STATIONS`]）
/// →失败支 out 不动（软缺省）→**返值=reader this**）。
pub const FN_PROV_OUTPARAM_TWIN_D: u32 = 0x6f04_d4c0;
/// 出参读原语对·dword 变体·read_bytes 直读形（FUN_6f04d4f0；WS31 ①；
/// 与 [`FN_PROV_OUTPARAM_TWIN_D`] **同目标孪生双独立实例**——双双 48B
/// 20 站、read_bytes 48/48 hex 对拍＝44 字节全等、仅 byte12 CALL rel32 异
/// （0x40 vs 0x10，同指 6f04d310）＝WS30 ⑥ 59B 全等判读同款第二实例；
/// WS29 ⑨「五连出参读／6f04d4f0 计数读」记法升级＝游标 dword 出参读原语，
/// 失败静默软缺省）。
pub const FN_PROV_OUTPARAM_TWIN_F: u32 = 0x6f04_d4f0;
/// 出参读原语对体长（双双 48B）。
pub const PROV_OUTPARAM_TWIN_SIZE: u32 = 48;
/// 游标推进站对（`[+0x14]+=4`；d4c0/d4f0 各一）。
pub const PROV_OUTPARAM_CURSOR_STATIONS: [u32; 2] = [0x6f04_d4e5, 0x6f04_d515];

/// **'agl' 门句柄槽同步体**（FUN_6f037be0；WS31 ② 体级；103B
/// `[0x6f037be0,0x6f037c46)`；raw ws18a asm；6f043530 slot9 伪码首 callee）：
/// `(ECX=流 reader, EDX=dest 槽)`——`6f04d490` 双 dword 读 ×2（站
/// [`CAGENT_TIMER_AGL_SYNC_READS`]；返值形读原语，WS32 ① 在库定谳＝E-0210
/// L51 job-f 读原语族＋E-0229/E-0319 用例）→`6f037350` 句柄解析（站
/// [`CAGENT_TIMER_AGL_SYNC_RESOLVE`]）→**`CMP [EAX+0xc],0x2b61676c`
/// 'agl' 门**（站 [`CAGENT_TIMER_AGL_SYNC_GATE`]）→'agl'→
/// [`FN_HANDLE_SLOT_INSTALL`]`(dest,[EAX+0x54])` 安装（站
/// [`CAGENT_TIMER_AGL_SYNC_INSTALL`]）；非 'agl'/解析败→旧槽对象引用释放
/// （`DEC [ECX+0x4]`＋零则 `CALL [[ECX]]` vt+0，站
/// `0x6f037c15`/`0x6f037c1c`）＋`[EDI]=0`；返 ESI。
pub const FN_CAGENT_TIMER_AGL_SYNC: u32 = 0x6f03_7be0;
/// 'agl' 门句柄槽同步体体长（103B）。
pub const CAGENT_TIMER_AGL_SYNC_SIZE: u32 = 103;
/// 双 dword 读站对（`CALL 0x6f04d490` ×2）。
pub const CAGENT_TIMER_AGL_SYNC_READS: [u32; 2] = [0x6f03_7bf0, 0x6f03_7bfb];
/// 句柄解析调用站（`CALL 0x6f037350`）。
pub const CAGENT_TIMER_AGL_SYNC_RESOLVE: u32 = 0x6f03_7c06;
/// 'agl' 门比较站（`CMP dword ptr [EAX + 0xc], 0x2b61676c`）。
pub const CAGENT_TIMER_AGL_SYNC_GATE: u32 = 0x6f03_7c2c;
/// 槽安装调用站（`CALL 0x6f0380b0`）。
pub const CAGENT_TIMER_AGL_SYNC_INSTALL: u32 = 0x6f03_7c3a;

/// **引用句柄槽安装原语**（FUN_6f0380b0；WS32 ① 体级；89B
/// `[0x6f0380b0,0x6f038108)`；RET 0x4；raw ws19a asm；E-0254 L78/E-0336
/// L395「绑引用」join 体级）：`(&slot, obj)`——obj 非空→`6f038ad0()`（站
/// [`HANDLE_SLOT_INSTALL_PREP`]）＋`obj→vt+0x1c(slot7)`（站
/// [`HANDLE_SLOT_INSTALL_SLOT7`]）→`6f02fbf0(全局, obj)` 适配门（站
/// [`HANDLE_SLOT_INSTALL_ADAPT`]；过→候选=obj，否则 0）→旧槽 `DEC [old+4]`
/// ＋零则 `CALL [old]` vt slot0 释放（站 [`HANDLE_SLOT_INSTALL_RELEASE`]）→
/// 新候选 `INC [obj+0x4]`（站 [`HANDLE_SLOT_INSTALL_INCREF`]）→写槽
/// `[&slot]=候选`（站 [`HANDLE_SLOT_INSTALL_STORE`]）→返 &slot。
pub const FN_HANDLE_SLOT_INSTALL: u32 = 0x6f03_80b0;
/// 引用句柄槽安装原语体长（89B）。
pub const HANDLE_SLOT_INSTALL_SIZE: u32 = 89;
/// 前置调用站（`CALL 0x6f038ad0`）。
pub const HANDLE_SLOT_INSTALL_PREP: u32 = 0x6f03_80bf;
/// vt slot7 虚调站（`CALL dword ptr [EDX + 0x1c]`）。
pub const HANDLE_SLOT_INSTALL_SLOT7: u32 = 0x6f03_80ca;
/// 适配门调用站（`CALL 0x6f02fbf0`）。
pub const HANDLE_SLOT_INSTALL_ADAPT: u32 = 0x6f03_80d1;
/// 旧槽引用释放站（`DEC dword ptr [ECX + 0x4]`＋零则 `CALL dword ptr [EAX]`）。
pub const HANDLE_SLOT_INSTALL_RELEASE: u32 = 0x6f03_80ea;
/// 新候选引用计数递增站（`INC dword ptr [EDI + 0x4]`）。
pub const HANDLE_SLOT_INSTALL_INCREF: u32 = 0x6f03_80fb;
/// 槽写站（`MOV dword ptr [EBX], ESI`）。
pub const HANDLE_SLOT_INSTALL_STORE: u32 = 0x6f03_80fe;

/// **CAgentTimerExtended vt slot9 装载体**（FUN_6f043590；WS31 ② 体级；
/// 54B `[0x6f043590,0x6f0435c3)`；RET 0x4；raw ws18a asm；Extended 表
/// 0x6f952aa0 slot9=0x6f043590＝timerelapsed B6 vt 表在档 join）：首站
/// `CALL 0x6f043530`（基类 slot9＝[`FN_CAGENT_TIMER_CLOCK_SEL_SHELL`]；站
/// [`CAGENT_TIMER_EXT_SLOT9_BASE_CALL`]）→`6f04d420` word 读 ×2
/// （this+0x14/+0x16；站 [`CAGENT_TIMER_EXT_SLOT9_WORD_READS`]；返值形读
/// 原语族，WS32 ① 在库定谳）→`6f0527b0` 写穿（this+0x18；站 `0x6f0435bb`）
/// ＝基类调度后续读两 word＋一 dword 全量恢复。
pub const FN_CPAGENT_TIMER_EXTENDED_SLOT9: u32 = 0x6f04_3590;
/// CAgentTimerExtended vt slot9 装载体体长（54B）。
pub const CAGENT_TIMER_EXT_SLOT9_SIZE: u32 = 54;
/// 基类 slot9 调用站（`CALL 0x6f043530`）。
pub const CAGENT_TIMER_EXT_SLOT9_BASE_CALL: u32 = 0x6f04_359b;
/// 两 word 读站对（`CALL 0x6f04d420` ×2）。
pub const CAGENT_TIMER_EXT_SLOT9_WORD_READS: [u32; 2] = [0x6f04_35a6, 0x6f04_35b1];

/// CAgentTimer 栈临时对象析构体（FUN_6f042e10；WS31 ② 体级；101B；非
/// thunk；raw ws18a/b asm）：`[ESI]=0x6f95254c` 派生表重盖（站
/// `0x6f042e39`）→`CALL 0x6f0434f0` 清理（站 [`CAGENT_TIMER_DTOR_CANCEL`]
/// ＝[`FN_PROV_CANCEL_PRIMITIVE`]）→`[ESI+8]` 引用释放（DEC+vt+0；站
/// `0x6f042e56`/`0x6f042e5d`）→`[ESI]=0x6f95214c` 基表重盖（站
/// `0x6f042e5f`）＝WS9「CAgentTimer vt 装填站宿主 0x6f042e10」体级正名。
pub const FN_CAGENT_TIMER_DTOR: u32 = 0x6f04_2e10;
/// CAgentTimer 栈临时析构体体长（101B）。
pub const CAGENT_TIMER_DTOR_SIZE: u32 = 101;
/// 清理调用站（`CALL 0x6f0434f0`）。
pub const CAGENT_TIMER_DTOR_CANCEL: u32 = 0x6f04_2e46;
/// CAgentTimer 派生 vtable（12 dword 解码 WS31 ②：slot0=0x6f031fb0〔WS9
/// join〕/slot2=0x6f042fc0 ScheduleImpl〔E-0310/timerev3 join〕/slot4=
/// 0x6f0433c0·slot6=0x6f0438c0〔timerelapsed B7 join〕/**slot9=0x6f043530
/// clock_sel 分派上壳＝vt slot9 新钉**/slot10=0x6fa6bf54）。
pub const CAGENT_TIMER_VT: u32 = 0x6f95_254c;
/// vt slot9 槽址（`[0x6f952570]`）。
pub const CAGENT_TIMER_VT_SLOT9: u32 = 0x6f95_2570;
/// vt slot9 槽值（＝[`FN_CAGENT_TIMER_CLOCK_SEL_SHELL`]）。
pub const CAGENT_TIMER_VT_SLOT9_TARGET: u32 = 0x6f04_3530;

/// **InstanceGenerator<CBuffCripple> vt+0x4c（slot19）**（FUN_6f4c0c90；
/// WS32 ④ 体级；277B；raw ws18b asm 在库＋ws19b 机械解码；**双钉**＝
/// wsimsub §C census 行 `vft=0x6f9cfa98 s19(+4c)=0x6f4c0c90`＋ws19b xref
/// `0x6f9cfae4`＝0x6f9cfa98+0x4c **算术互证**；唯一 caller 0x6f5cea60）：
/// 流装载体 `(this=generator, [EBP+0x8]=reader)`——`6f5132b0(reader)` 基
/// 装载先呼（同 slot 姊妹体＝InstanceGenerator<CBuffCreepThunderClap> s19
/// census join）→`6f0527b0(reader,&[EBP+8])`→内嵌组件 vt slot0 虚调
/// （`[EDI+0xf0]`，arg=&float temp；组件类属沿留）→`6f473de0(reader,
/// &this+0xf8)`→`6f2f20e0(reader)` vs **0x179f（6047）版本门**（E-0319 已
/// 档 0x1778=6008 同族新值）→CAgentTimer 栈临时 slot9 装载→复门→
/// `[EDI+0x30]` owner 空则 `6f038ae0` 回退→`[owner+0x1e8]`/`6f4bc1d0` 门→
/// `[EDI+0x20]` bit9 |=0x200（站 `0x6f4c0d6f`）/`&=0xfffffdff` 清（站
/// `0x6f4c0d8a`）。**沿留**：[EDI+0xf0] 内嵌组件子对象类（vt slot0）与
/// [EDI+0x30] owner 回退对象类（R248 沿留移交）。
pub const FN_INSTGEN_CBUFFCRIPPLE: u32 = 0x6f4c_0c90;
/// InstanceGenerator<CBuffCripple> 体长（277B）。
pub const INSTGEN_CBUFFCRIPPLE_SIZE: u32 = 277;
/// vtable 基址（wsimsub §C census 行；slot19=+0x4c）。
pub const INSTGEN_CBUFFCRIPPLE_VFT: u32 = 0x6f9c_fa98;
/// slot19 槽址（＝vft+0x4c 算术互证双钉；ws19b xref 第二站）。
pub const INSTGEN_CBUFFCRIPPLE_SLOT19_ADDR: u32 = 0x6f9c_fae4;
/// 唯一 caller（WS32 ④ procedure_callers 恰 1）。
pub const INSTGEN_CBUFFCRIPPLE_CALLER: u32 = 0x6f5c_ea60;
/// 版本门值（0x179f＝6047；E-0319 0x1778=6008 同族新值）。
pub const INSTGEN_VERSION_GATE_6047: u32 = 0x179f;

/// **非槽方法＝共享版本括号分派帮助体**（FUN_6f3c4e30；WS32 ④ 体级；
/// 197B；raw ws18b asm 在库＋ws19b 机械解码；**「宿主类属」问题消解**＝
/// 39 站 callers（0x6f400820..0x6f401f30×6/0x6f4c05c0..0x6f4c0b70×6/
/// 0x6f4fcec0..0x6f4fd1e0×3/0x6f5132b0/0x6f5415d0..0x6f541f20×7/
/// 0x6f581f60..0x6f582ee0×7/0x6f5cdf10..0x6f5ce9d0×6/0x6f6216d0/
/// 0x6f63c0f0/0x6f89ceb0）全 .text、xrefs 无 .rdata vtable 项、wsimsub §C
/// census 全表无行、search_bytes vtable dword 形零命中＝自由帮助体跨
/// InstanceGenerator/loader 族共享）：`(this=store/reader 版本对象,
/// EDX=括号记录{lo,hi,handler})`——`6f2f20e0(this)`（＝[store+0x238] 存档
/// 版本 getter，E-0319 L222 7B 体在档 join）×2 vs `[rec+0]/[rec+4]`：
/// v<lo→返 this；lo≤v≤hi→`[rec+8]->vt+0x24(slot9)(this)`（可空门）；v>hi→
/// CAgentTimer 栈临时 slot9 装载（arg=this）。**沿留**：[rec+0x8] 括号记录
/// handler 对象类（vt slot9 接受 store this；39 caller 构造面未走——R248
/// 沿留移交）。
pub const FN_VERSION_BRACKET_HELPER: u32 = 0x6f3c_4e30;
/// 共享版本括号分派帮助体体长（197B）。
pub const VERSION_BRACKET_HELPER_SIZE: u32 = 197;
/// 帮助体 callers 恰 39（WS32 ④ procedure_callers；全 .text 非槽）。
pub const VERSION_BRACKET_HELPER_CALLER_COUNT: u32 = 39;
/// 帮助体 xrefs 恰 41（39 callers＋体内 call 站 2；无 .rdata vtable 项）。
pub const VERSION_BRACKET_HELPER_XREF_COUNT: u32 = 41;

/// **条目取消旗（cancel）置位值**（WS32 ⑤ 语义名落定＝`e0231.md` 勘误注记
/// 三 (b)；＝[`ENTRY_FLAG_SUPPRESS`] 同值——位形 join 对合：写方
/// `OR dword [entry+0x10],0x10000` 幂等置旗，读方 fire 门两测）。
pub const PROV_CANCEL_FLAG_SET: u32 = 0x1_0000;

/// **取消/注销原语＝取消旗写方**（FUN_6f0434f0；WS32 ⑤ 体级；59B
/// `[0x6f0434f0,0x6f04352b)`；raw ws19a asm；E-0264 V5 HitFlashDebounce/
/// E-0313 s13 定时器注销「6f0434f0」在档 join＝CAgentTimer 族 cancel
/// 正名）：`(this=条目包装)`——关联条目 `[this+0xc]` 非空且幂等门
/// `TEST byte [entry+0x12],0x1`（站 [`PROV_CANCEL_PRIM_IDEM`]，已置跳过）→
/// **`OR dword [entry+0x10],0x10000`**（站 [`PROV_CANCEL_PRIM_SET`]）→断链
/// `[this+0xc]=0`（站 [`PROV_CANCEL_PRIM_UNLINK`]）→关联对象
/// `[this+0x8]` 引用释放（DEC+vt slot0；站 [`PROV_CANCEL_PRIM_RELEASE`]）→
/// `[this+0x10]&=0xfffffff9` 清 bit1/bit2（站 [`PROV_CANCEL_PRIM_MASK`]）。
pub const FN_PROV_CANCEL_PRIMITIVE: u32 = 0x6f04_34f0;
/// 取消/注销原语体长（59B）。
pub const PROV_CANCEL_PRIMITIVE_SIZE: u32 = 59;
/// 幂等门站（`TEST byte ptr [EAX + 0x12], 0x1`——EAX=[this+0xc] 条目）。
pub const PROV_CANCEL_PRIM_IDEM: u32 = 0x6f04_34fa;
/// 取消旗置位站（`OR dword ptr [EAX + 0x10], 0x10000`）。
pub const PROV_CANCEL_PRIM_SET: u32 = 0x6f04_3500;
/// 断链站（`MOV dword ptr [ESI + 0xc], 0x0`）。
pub const PROV_CANCEL_PRIM_UNLINK: u32 = 0x6f04_3507;
/// 关联对象引用释放站（`DEC dword ptr [ECX + 0x4]`＋零则 `CALL dword ptr [EAX]`）。
pub const PROV_CANCEL_PRIM_RELEASE: u32 = 0x6f04_3515;
/// bit1/bit2 清除站（`AND dword ptr [ESI + 0x10], 0xfffffff9`）。
pub const PROV_CANCEL_PRIM_MASK: u32 = 0x6f04_3525;

/// **+0xbc 槽取消原语薄变体**（FUN_6f11f530；WS32 ⑤ 体级；28B
/// `[0x6f11f530,0x6f11f54b)`；RET；raw ws19a asm）：`[this+0xbc]` 非空→
/// `OR [entry+0x10],0x10000`（站 [`PROV_CANCEL_THIN_SET`]）→
/// `[this+0xbc]=0`（站 [`PROV_CANCEL_THIN_UNLINK`]）。
pub const FN_PROV_CANCEL_THIN: u32 = 0x6f11_f530;
/// +0xbc 槽取消原语薄变体体长（28B）。
pub const PROV_CANCEL_THIN_SIZE: u32 = 28;
/// 薄变体置旗站（`OR dword ptr [EAX + 0x10], 0x10000`）。
pub const PROV_CANCEL_THIN_SET: u32 = 0x6f11_f53a;
/// 薄变体断链站（`MOV dword ptr [ECX + 0xbc], 0x0`）。
pub const PROV_CANCEL_THIN_UNLINK: u32 = 0x6f11_f541;

/// **取消旗写方普查 18 站**（WS32 ⑤＝ws19b search_bytes `OR dword
/// [reg+0x10],0x10000` 两 ModRM 形（`81 48/49 10 00 00 01`）全 .text
/// 14+4 站；word/byte 小形（`66 83 48..4f 12 01`／`c6 48..4f 12 01`）
/// 14 式全零＝**写方独占 dword OR imm32 形**）：站序＝81 48 形 14 站
/// （0x6f043500/0x6f043bf2/0x6f043c68/0x6f0f9232/0x6f109e4f 排队体〔本档
/// L1708 在档 join〕/0x6f109efa 撤销体/0x6f109fb0/0x6f109fc5/0x6f11df4f/
/// 0x6f11dfcf/0x6f11e047/0x6f11e067/0x6f11f2c9〔6f11f280＝L1708「+0x12
/// 字节&1 门」同旗读方〕/0x6f11f53a）＋81 49 形 4 站（0x6f043a79/
/// 0x6f0fb179/0x6f10abb9/0x6f11e4b9）。**12 体逐句已闭（WSIM-EV13 ⑦
/// 〔R256〕；R257 落注）**＝布尔 setter 孪生×4／槽清取消×3／重排取消×4
/// 〔含 FUN_6f043b70 周期重臂体 2 站〕／复合停走 FUN_6f109f90；余 4 站＝
/// 在档体 {FUN_6f0434f0（[`FN_PROV_CANCEL_PRIMITIVE`]）／FUN_6f109e40·
/// FUN_6f109ef0（R248 L1708 join）／FUN_6f11f510（CPoPosBh vt+0x48）}＝
/// 普查 18 站全归因（FUN_6f11f280 内 OR 0x10000 站语义＝E-0323 ⑹ 域维持）。
pub const PROV_CANCEL_FLAG_CENSUS: [u32; 18] = [
    0x6f04_3500,
    0x6f04_3bf2,
    0x6f04_3c68,
    0x6f0f_9232,
    0x6f10_9e4f,
    0x6f10_9efa,
    0x6f10_9fb0,
    0x6f10_9fc5,
    0x6f11_df4f,
    0x6f11_dfcf,
    0x6f11_e047,
    0x6f11_e067,
    0x6f11_f2c9,
    0x6f11_f53a,
    0x6f04_3a79,
    0x6f0f_b179,
    0x6f10_abb9,
    0x6f11_e4b9,
];

/// **朝向查询体**（FUN_6f11e850；WS32 ① 体级；496B `[0x6f11e850,
/// 0x6f11ea3f)`；raw ws19a asm；[`FN_PROV_QUICK_LANE`] 快路第二门）：
/// 栈 cookie `[0x6fb6a774]`（站 `0x6f11e856`＝E-0169 join 同
/// [`FN_PROV_INT_EMITTER`]）→软浮点角度链（`6f0527e0` 乘/`6f0529d0` 加/
/// `6f054290`/`6f0528b0` 减＋`6f1b6f70` 角度表查询，E-0250 comp 角度域
/// join）＋常量窗 clamp（`MOVSS XMM0,[0x6fb59468]` 站
/// [`PROV_ORIENT_CLAMP_CONST`]；`0x6fbb81d4` 下界/`0x6fb5945c` 上界）＋
/// fallback `[this+0x8c]`；**'orp^'(0x5e70726f) 查询记录**（站
/// [`PROV_ORIENT_TAG_STATION`]＝`[-0x30]=0x5e70726f`＋`[-0x2c]=0x60706268`＋
/// `[-0x28]=0x60627065`＋this＋常量＋零窗＋−1×2——**尾 ^ fourCC 族新钉**
/// （'gis^'/'dne^' 同形；le4 机械转写，E-0267 §4 域界同标注））→
/// `[this+0xa8]` 数组逐项 `vt+0x20(slot8)` 查询（站
/// [`PROV_ORIENT_LOOP_HEAD`]/[`PROV_ORIENT_VT8_CALL`]；`[obj+0x30]&2` 门；
/// 命中 EBX++/`[-0x50]=idx`）→零命中支差值回填→`6f11e680(this,&a,&b)`
/// 提交（站 [`PROV_ORIENT_COMMIT`]）→`[this+0xd4]` 写回（站
/// [`PROV_ORIENT_WRITEBACK_D4`])→`6f11fe70`（站 [`PROV_ORIENT_FE70_CALL`]
/// ＝体未逐沿留）→`[this+0xd8]` 写回（站 [`PROV_ORIENT_WRITEBACK_D8`]）→
/// 返 `[-0x4c]&1`。**沿留**：'orp^' 记录域两 dword 业务面、6f11e680 提交
/// 体/6f11fe70 体/[this+0xd4·0xd8] 写回消费方、常量窗三槽语义名（R248
/// 沿留移交——调用形登记未展开）。
pub const FN_PROV_ORIENTATION_QUERY: u32 = 0x6f11_e850;
/// 朝向查询体体长（496B）。
pub const PROV_ORIENT_SIZE: u32 = 496;
/// 朝向查询体栈 cookie 装载站（`MOV EAX, dword ptr [0x6fb6a774]`）。
pub const PROV_ORIENT_COOKIE: u32 = 0x6f11_e856;
/// clamp 常量装载站（`MOVSS XMM0, dword ptr [0x6fb59468]`）。
pub const PROV_ORIENT_CLAMP_CONST: u32 = 0x6f11_e8a8;
/// 'orp^' 记录首键写站（`MOV dword ptr [EBP + -0x30], 0x5e70726f`）。
pub const PROV_ORIENT_TAG_STATION: u32 = 0x6f11_e96c;
/// 查询循环头站（`MOV ECX, dword ptr [EDI + 0xa8]`）。
pub const PROV_ORIENT_LOOP_HEAD: u32 = 0x6f11_e9a7;
/// vt slot8 虚调站（`CALL dword ptr [EAX + 0x20]`）。
pub const PROV_ORIENT_VT8_CALL: u32 = 0x6f11_e9c6;
/// 提交调用站（`CALL 0x6f11e680`）。
pub const PROV_ORIENT_COMMIT: u32 = 0x6f11_ea02;
/// 写回站一（`MOV dword ptr [EDI + 0xd4], EAX`）。
pub const PROV_ORIENT_WRITEBACK_D4: u32 = 0x6f11_ea0f;
/// 尾调站（`CALL 0x6f11fe70`；体未逐沿留）。
pub const PROV_ORIENT_FE70_CALL: u32 = 0x6f11_ea1c;
/// 写回站二（`MOV dword ptr [EDI + 0xd8], EAX`）。
pub const PROV_ORIENT_WRITEBACK_D8: u32 = 0x6f11_ea28;

// ── 执行域链 join（R239 在档闭合三族；本模块零复制单源） ──

/// 族1 执行域目标＝CTriggerWar3 分发站（vt 槽3；join
/// `trigger_events::va::FN_DISPATCH_STATION`——e0211 P① 执行链全通在档）。
pub const F1_DISPATCH_JOIN: u32 = crate::script_runtime::trigger_events::va::FN_DISPATCH_STATION;
/// 族1 fire 门（join `tick_exec::va::FN_FAMILY1_FIRE`——E-0211 增补Q 源侧
/// walker 定谳同址）。
pub const F1_FIRE_JOIN: u32 = crate::script_runtime::tick_exec::va::FN_FAMILY1_FIRE;
/// 族3（comp）执行域目标＝vt 槽18 真体（join
/// `motion_dispatch::FN_VT48_TARGET`——CBhPoProjectile；CBhPoBehavior slot18=
/// ret 4 空桩＝[`crate::world_runtime::world_sim_sub::dispatch48::CBH_PO_BEHAVIOR_SLOT18`]）。
pub const F3_COMP_SLOT18_JOIN: u32 = motion_dispatch::FN_VT48_TARGET;
/// comp 到期回注闭环零元写站（FUN_6f11df40；callers 恰 [`COMP_ENQUEUE_ZERO_CELL_CALLERS`]
/// ＝[`motion_dispatch::ensure_follow_up_3a0`] 单源进站；'e~jp' 键 join
/// [`motion_dispatch::KEY_FOLLOW_UP_EJP`]；**WS32 ⑤ 取消旗写方普查族成员**
/// ——站 `0x6f11df4f` `OR dword [entry+0x10],0x10000`＝到期旧条目取消；
/// 本体仍体未逐沿留）。
pub const COMP_ENQUEUE_ZERO_CELL: u32 = 0x6f11_df40;
/// comp 零元写站 callers 恰 1（ws16q [1]）。
pub const COMP_ENQUEUE_ZERO_CELL_CALLERS: [u32; 1] = [0x6f12_03a0];
/// comp 镜像兄弟体（FUN_6f11dfc0；callers 恰 [`COMP_MIRROR_SIBLING_CALLERS`]；
/// 体未逐＝沿留——ws16q [2] 新站化；**WS32 ⑤ 取消旗写方普查族成员**——站
/// `0x6f11dfcf` 同款置旗）。
pub const COMP_MIRROR_SIBLING: u32 = 0x6f11_dfc0;
/// comp 镜像兄弟体 callers 恰 2（ws16q [2]）。
pub const COMP_MIRROR_SIBLING_CALLERS: [u32; 2] = [0x6f11_fba0, 0x6f12_0130];
/// comp 入堆核（FUN_6f11e410；callers 恰 [`COMP_SIFT_UP_CALLERS`]——R239
/// 「WS24 表内＋0x6f11e140 新站」全站化）。
pub const COMP_SIFT_UP: u32 = 0x6f11_e410;
/// comp 入堆核 callers 恰 4（ws16q [4]）。
pub const COMP_SIFT_UP_CALLERS: [u32; 4] = [0x6f11_df40, 0x6f11_dfc0, 0x6f11_e140, 0x6f11_e1d0];
/// 族4 执行域＝直调分发器（join `prmaps_patrol::FN_FAMILY4_DISPATCHER`——
/// 族4 无 (l) 伴队，执行位已接线）。
pub const F4_DISPATCH_JOIN: u32 =
    crate::world_runtime::world_sim_sub::prmaps_patrol::FN_FAMILY4_DISPATCHER;

// ── 交叉互证与负普查（R240；登记面） ──

/// CBhPoProjectile vt+0x0c＝0x6f11f730（ws16r read_bytes `30f7116f`；
/// =`dispatch48::VFT_CBH_PO_PROJECTILE`+0x0c 槽＝`motion_dispatch::COMP_VT_0C_RESET`
/// 双源互证——**复位域非绑定体**：comp 不经 vt+0x0c 进句柄绑定，R240）。
pub const CBH_PO_PROJECTILE_VT0C_CROSS: u32 = motion_dispatch::COMP_VT_0C_RESET;
/// 句柄域 bit31 立即形写方双形全域零命中（R240 §G：`81 /r [reg+0x14],
/// 0x80000000` 组七形＋`C7 /0 [reg+0x14],0x80000000` 形七形，.text 9,752,576B
/// 全覆盖）——铸位源＝`region_pool_inner::FN_HANDLE_ALLOC` 负域
/// `OR EAX,0x80000000` 铸位＋ctor −1 哨兵（判读候选＝句柄域符号位；
/// ws16p/q 十四 pattern 零命中，测试直钉 raw）。登记面：位型负普查零建模。
pub const HANDLE_BIT31_IMM_FORM_PATTERNS: u32 = 14;
