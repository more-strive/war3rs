//! WS29 prov 臂内九件体级登记面（WSIM-EV9 R242 / WSIM-W7 R243）。

// ── WS29 prov 臂内九件体级登记面（WSIM-EV9 R242 取证；WSIM-W7 R243 消费
//    落注；纯登记面——engine 域不建模，维持 R231/R233 取舍） ──
//
// 权威面＝`docs/evidence/e0231.md` 增补（WSIM-EV9·R242）§WS29 ①②⑤⑥⑧⑨；
// 期望值源＝`evidence/summaries/e0231-ev9-static.txt`（sha256 `d2f37fcf…25a5`，
// 159/159 双跑同哈希）＋raw 四件 `evidence/raw/out-20261211{224031-ws16t…/
// 224036-ws16u…/224040-ws16v…/224622-ws16w…}.json`；探针
// `evidence/parsers/probe_e0231ev9_static.py`。三臂报体满写窗＝raw ws16w
// asm 全列表逐站机械解码（报基址=`LEA EDX,[EBP-0x30]` 传参站），钉值不经
// 产品代码。

/// TARGET 槽 getter 三体（FUN_6f10d4a0/6f10e1d0/6f10e1c0——各 4B
/// `MOV EAX,[ECX+0x40];RET` 字节全等三独立实例；`[obj+0x40]`＝臂1 目标域＝
/// E-0247/crossnotify 在档 `[watcher+0x40]`＝TARGET 对合；同形异址＝E-0250
/// 软减族「同算法独立体」判读第三实例）。
pub const PROV_TARGET_GETTER_TRIPLE: [u32; 3] = [0x6f10_d4a0, 0x6f10_e1d0, 0x6f10_e1c0];
/// getter 体长（三体各 4B）。
pub const PROV_TARGET_GETTER_SIZE: u32 = 4;
/// getter 读槽（`[ECX+0x40]`＝TARGET 域）。
pub const PROV_TARGET_GETTER_SLOT: u32 = 0x40;
/// getter 返回站三（各体 `RET`＝入口+3；raw ws16w asm）。
pub const PROV_TARGET_GETTER_RET_STATIONS: [u32; 3] = [0x6f10_d4a3, 0x6f10_e1d3, 0x6f10_e1c3];

/// 整数差报发射体（FUN_6f10d5d0；132B `[0x6f10d5d0,0x6f10d653)`；E-0247
/// 「整数差报孪生」体级收口＋E-0248/E-0255 命中对合）：值变化门
/// `param_1==[this+0x78]` 即不发（站 [`PROV_INT_EMITTER_GATE_STATION`]）→
/// 报体满写窗 [`PROV_REPORT_WINDOW_BYTES`]（0x2C＝+0..+0x28）：+0=
/// 'orp^'(0x5e70726f)／+4='glf`'(0x60666c67)／+8='clf`'(0x60666c63)〔'`'
/// 0x60 尾族＝E-0267 §4 同域〕／+0xc=this／+0x10=param_1 旧值／+0x14..
/// +0x20 零（MOVDQU 站 [`PROV_INT_EMITTER_ZERO_STATION`]）／+0x24/+0x28=−1；
/// 直投支 `param_2!=0`→`target->vt+0x20(&报)`（站
/// [`PROV_INT_EMITTER_DIRECT_STATION`]）／走查支→`FUN_6f10d800(&报)`（站
/// [`PROV_INT_EMITTER_WALK_STATION`]＝E-0240 差报分发 join）；RET 0x8；栈
/// cookie DAT_6fb6a774（E-0169 join）。
pub const FN_PROV_INT_EMITTER: u32 = 0x6f10_d5d0;
/// 整数差报发射体体长（132B）。
pub const PROV_INT_EMITTER_SIZE: u32 = 132;
/// 值变化门站（`param_1==[this+0x78]` 等值即不发）。
pub const PROV_INT_EMITTER_GATE_STATION: u32 = 0x6f10_d5e6;
/// 报头首键写站（'orp^'；'glf`'/'clf`' 随后同形）。
pub const PROV_INT_EMITTER_HEAD_STATION: u32 = 0x6f10_d5eb;
/// 报中段 16B 零写 MOVDQU 站。
pub const PROV_INT_EMITTER_ZERO_STATION: u32 = 0x6f10_d617;
/// 直投站（`param_2!=0` 门后 `CALL [target->vt+0x20]`）。
pub const PROV_INT_EMITTER_DIRECT_STATION: u32 = 0x6f10_d628;
/// 走查支调用站（`CALL FUN_6f10d800`＝E-0240 差报分发 join）。
pub const PROV_INT_EMITTER_WALK_STATION: u32 = 0x6f10_d63f;
/// 差报报体满写窗字节数（0x2C＝+0..+0x28 十一 dword——WS29 B2/B5 机械解码；
/// E-0247 增补二「36B 差报」记法勘正＝`e0247.md` 勘误注记一 (a)）。
pub const PROV_REPORT_WINDOW_BYTES: u32 = 0x2c;
/// 发射体 callers 恰 4（AGILE int 写原语 0x6f039900＝E-0255 在档＋int 写
/// 原语孪生 [`FN_PROV_INT_WRITE_TWIN_DIRECT`]＋'ler^' 键对臂 0x6f10d240＋
/// XOR 翻转原语 [`FN_PROV_INT_XOR_FLIP`]——两原语体 WS30 ①体级〔R244；R245
/// 落注〕＝零引用站遗留构建变体候选）。
pub const PROV_INT_EMITTER_CALLERS: [u32; 4] = [0x6f03_9900, 0x6f03_9940, 0x6f10_d240, 0x6f10_d670];

/// float 写终端体级（FUN_6f10e2c0；98B `[0x6f10e2c0,0x6f10e321)`；E-0240
/// 写终端/E-0248 通用 float setter/E-0308 写回命中对合）：**新面＝头部收敛
/// 提交前置 CALL [`FN_PROV_LIVE_COMMIT`]**（站
/// [`PROV_FLOAT_SETTER_HEAD_STATION`]）→旧值 `[this+0x78]`→`[EBP-0x4]`→
/// 软加核 `FUN_6f0529d0`（站 [`PROV_FLOAT_SETTER_SOFTADD_STATION`]）→夹取
/// COMISS 对＋CMOVA（[+0x80,+0x84]；NaN 域＝两 COMISS 均不命中写软加原
/// 值）→写回 `[this+0x78]`→float 差报 `FUN_6f10e820(&现值,&旧值,0)`（站
/// [`PROV_FLOAT_SETTER_REPORT_STATION`]＝E-0240 差报尾钩 join）；RET 0x4。
pub const FN_PROV_FLOAT_SETTER: u32 = 0x6f10_e2c0;
/// float 写终端体长（98B）。
pub const PROV_FLOAT_SETTER_SIZE: u32 = 98;
/// 头部收敛提交前置调用站。
pub const PROV_FLOAT_SETTER_HEAD_STATION: u32 = 0x6f10_e2c8;
/// 软加核调用站（`CALL FUN_6f0529d0`；ECX=&param 槽,EDX=&[+0x78]）。
pub const PROV_FLOAT_SETTER_SOFTADD_STATION: u32 = 0x6f10_e2de;
/// 夹取 COMISS/CMOVA 站三（下界/上界 [+0x80,+0x84]；NaN 域写软加原值）。
pub const PROV_FLOAT_SETTER_CLAMP_STATIONS: [u32; 3] = [0x6f10_e2f7, 0x6f10_e2fa, 0x6f10_e305];
/// 钳值写回站（`[this+0x78]`=钳值）。
pub const PROV_FLOAT_SETTER_WRITEBACK_STATION: u32 = 0x6f10_e30c;
/// float 差报尾站（`CALL FUN_6f10e820(&现值,&旧值,0)`＝E-0240 join）。
pub const PROV_FLOAT_SETTER_REPORT_STATION: u32 = 0x6f10_e315;
/// float 写终端 callers 恰 3（0x6f03afb0＝E-0248 通用 float setter 在档）。
pub const PROV_FLOAT_SETTER_CALLERS: [u32; 3] = [0x6f03_afb0, 0x6f03_b0f0, 0x6f10_db90];

/// live 值收敛提交体（FUN_6f10ea90；WS29 新体；体长未在摘要钉＝沿留）：
/// `FUN_6f10d790` live 读（E-0323 ⑸ 读链中间站）→软乘 `FUN_6f0527e0`
/// （rate `[+0x7c]`）→软加 `FUN_6f0529d0`（`[+0x78]`）→钳 `[+0x80,+0x84]`→
/// `[+0x78]`=钳值→尾调 [`PROV_LIVE_COMMIT_TAIL`] 提交体＝E-0323 ⑹「slot→
/// attr 快照回写」对合坐实（WS24 d7e0 callers 三站之一）；与
/// [`FN_PROV_QUANTIZER`] 头三站同算法形＝同族第三实例。
pub const FN_PROV_LIVE_COMMIT: u32 = 0x6f10_ea90;
/// 收敛提交尾调目标（FUN_6f10d7e0＝E-0323 ⑹ 提交体）。
pub const PROV_LIVE_COMMIT_TAIL: u32 = 0x6f10_d7e0;

/// 量化体体级（FUN_6f10e9e0；175B `[0x6f10e9e0,0x6f10ea8e)`；距离监视
/// [`PROV_PRODUCER_FORMS`] 第 7 站私有——callers 恰 1）：域门 COMISS 对
/// （下界≤param_2≤上界 `[+0x80,+0x84]`；站对
/// [`PROV_QUANTIZER_DOMAIN_STATIONS`]→JC 出域；**NaN 入参 CF=1→出域支**）
/// `*param_1=[`[`PROV_QUANTIZER_OUT_OF_BAND_CELL`]`]`（BSS 槽＝e0250 L328
/// 零镜像留界同款）→主支＝`FUN_6f10d790` live 读→软乘→软加→CMOVA 钳→
/// 钳值覆写 `[EBP+0xc]`→软减 [`FN_SOFT_SUB`]（站
/// [`PROV_QUANTIZER_SOFTSUB_STATION`]，EDX=param_2 原值指针；栈参双推＝
/// **两连三参调用共享双推的栈参链接形非四参 ABI——R244 emu 机械定谳，
/// 见 [`PROV_QUANTIZER_TAIL_CHAIN`] 注**）→尾 [`FN_SOFT_DIV`]→`*param_1`
/// 出参；RET 0x8。**量化体语义定谳（WS30 ⑧；R244 emu 23/23；WS29 ⑤销案）
/// ＝`*out=(v−clamp(base+rate·live))/rate`**。
pub const FN_PROV_QUANTIZER: u32 = 0x6f10_e9e0;
/// 量化体体长（175B）。
pub const PROV_QUANTIZER_SIZE: u32 = 175;
/// 域门 COMISS 站对（下界/上界）。
pub const PROV_QUANTIZER_DOMAIN_STATIONS: [u32; 2] = [0x6f10_e9f8, 0x6f10_ea02];
/// 出域支写站（`*param_1=[0x6fbb81d0]` BSS 槽）。
pub const PROV_QUANTIZER_OUT_OF_BAND_STATION: u32 = 0x6f10_ea74;
/// 出域支 BSS 槽（e0250 L328 零镜像留界同款）。
pub const PROV_QUANTIZER_OUT_OF_BAND_CELL: u32 = 0x6fbb_81d0;
/// 软减调用站（站址＝[`PROV_QUANTIZER_SOFTSUB_STATION`] 0x6f10ea55；EDX=
/// param_2 原值指针；双栈推序＝先推 `&[+0x7c]`(rate)→后推 `[EBP+0xc]`
/// (clamp)→CALL——残栈链接形，R244 emu 定谳）。
pub const PROV_QUANTIZER_SOFTSUB_STATION: u32 = 0x6f10_ea55;
/// 量化体 callers 恰 1（距离监视私有）。
pub const PROV_QUANTIZER_CALLERS: [u32; 1] = [0x6f10_e380];

/// 量化体尾链真字节切片窗（`[start, end)`＝0x6f10ea45..0x6f10ea64；emu B 组
/// 全真字节执行 5 向量位级全过——ws16w asm 推序钉值＋emu 探针
/// `probe_e0231ev10_emu.py` B 组）：`PUSH &[EDI+0x7c]`(rate)→`PUSH
/// [EBP+0xc]`(clamp)→`CALL` [`FN_SOFT_SUB`]→sub `RET 0x4` 只清 1 参消费
/// 后推参→**残先推参 `&[+0x7c]` 恰成 div 栈arg1**→`CALL` [`FN_SOFT_DIV`]；
/// 双 RET 0x4 栈平衡机械实证。
pub const PROV_QUANTIZER_TAIL_CHAIN: (u32, u32) = (0x6f10_ea45, 0x6f10_ea64);

/// 软减原语（FUN_6f0528b0；**WS30 ⑧ emu 机械定谳〔R244；R245 落注〕**＝
/// ABI `(ECX=&dst, EDX=&minuend, 栈arg1=&subtrahend)→*dst=*a−*b`：b 取负
/// 号位 `XOR EAX,0x80000000` 对阶（站 `0x6f0528c4`＝E-0250 L301 对合）→
/// 尾 `MOV [ESI],EAX`＋返 &dst（`MOV EAX,ESI`）＋`RET 0x4` 只清 1 参——
/// emu A1 双推形 arg1=后推位／A1b 单推形与 E-0267 在档 ABI 一致；E-0267／
/// E-0253／E-0310 三源在档机械复核一致；编译器软浮点原语族成员（E-0254
/// 勘正在档）。
pub const FN_SOFT_SUB: u32 = 0x6f05_28b0;
/// 除法原语（FUN_6f052af0；**WS30 ⑧ emu 机械定谳**＝ABI `(ECX=&dst,
/// EDX=&numerator, 栈arg1=&denominator)→*dst=*a/*b`：`EDI=EDX`(分子)／
/// `ESI=ECX`(dst)／`EDX=[EBP+0x8]`(分母)→相等比较 JZ 快路 [`SOFT_DIV_EQUAL_FAST_STATION`]
/// `MOV [ESI],0x3f800000`（1.0f）／一般支 rcp `CALL 0x6f053ff0`（ECX=&分母）
/// ＋软乘 `CALL 0x6f0527e0`（EDX=分子）→`RET 0x4`；emu A2/A2b 机械复核）＝
/// **除法原语（E-0254「除 af0〔相等→1.0f 快路〕」在档对合）——WS29 ⑤
/// 「FUN_6f052af0 规格化」记法勘正成立＝`e0231.md` 勘误注记二 (a)**。
pub const FN_SOFT_DIV: u32 = 0x6f05_2af0;
/// 除法相等快路站（`MOV dword ptr [ESI], 0x3f800000`）。
pub const SOFT_DIV_EQUAL_FAST_STATION: u32 = 0x6f05_2b1d;

/// 'ler^'² 差报三分投体级（WS29 ⑥；E-0247/crossnotify 命中对合；三体报头
/// 同形 +0/+4='ler^'(0x5e72656c)×2——**LE 值序读法，WS28 ⑥⑦ 'rel^' 记法
/// 勘正＝`e0231.md` 勘误注记一**；报体满写窗＝[`PROV_REPORT_WINDOW_BYTES`]）。
/// **1/0 位＝报 +0x10**（自投/臂2=0、臂1=1）；**报 +0xc=this 指针**（臂2/臂1
/// 写 ECX、自投写 0）＝E-0247「+0xc=1/0」读法勘正锚（`e0247.md` 勘误注记
/// 一 (b)）。三体：[`FN_PROV_LER_DISPATCH_SELF`]＝自投体（报+8=param_1/
/// +0x14=param_2/尾双 −1；`this->vt+0x20(&报)` 无空门；RET 0x8）／
/// [`FN_PROV_LER_DISPATCH_ARM2`]＝臂2 直投体（+0x18=param_3；目标
/// `[this+0x30]` 空门后 `目标->vt+0x20`；RET 0xc）／
/// [`FN_PROV_LER_DISPATCH_ARM1`]＝臂1 直投体（目标 `[this+0x40]`＝
/// crossnotify「[[watcher+0x40]]->vt+0x20」精确对合；RET 0xc）。
pub const FN_PROV_LER_DISPATCH_SELF: u32 = 0x6f10_af00;
/// 臂2 直投体（目标槽 `[this+0x30]`）。
pub const FN_PROV_LER_DISPATCH_ARM2: u32 = 0x6f10_ace0;
/// 臂1 直投体（目标槽 `[this+0x40]`＝TARGET 域）。
pub const FN_PROV_LER_DISPATCH_ARM1: u32 = 0x6f10_ade0;
/// 三体体长（自投 116B／臂2 118B／臂1 118B）。
pub const PROV_LER_DISPATCH_SIZES: [u32; 3] = [116, 118, 118];
/// 自投体报头 'ler^'² 写站对（报+0/+4；臂2/臂1 同值异站
/// 0x6f10ad05/0x6f10ad0c、0x6f10ae05/0x6f10ae0c）。
pub const PROV_LER_DISPATCH_SELF_HEAD_STATIONS: [u32; 2] = [0x6f10_af22, 0x6f10_af29];
/// 1/0 位写站三（报+0x10：自投=0／臂2=0／臂1=1——站序同
/// [`PROV_LER_DISPATCH_SIZES`]）。
pub const PROV_LER_DISPATCH_BIT10_STATIONS: [u32; 3] = [0x6f10_af37, 0x6f10_ad13, 0x6f10_ae13];
/// 报+0xc=this 写站对（臂2/臂1 写 ECX；自投该槽写 0＝站 0x6f10af30）。
pub const PROV_LER_DISPATCH_THIS_SLOT_STATIONS: [u32; 2] = [0x6f10_acf9, 0x6f10_adf9];
/// 报基址装载站对（`LEA EDX,[EBP-0x30]`＝满写窗 0x2C 机械锚）。
pub const PROV_LER_DISPATCH_BASE_LEA_STATIONS: [u32; 3] = [0x6f10_af13, 0x6f10_ad3f, 0x6f10_ae3f];
/// 自投体 callers 恰 3。
pub const PROV_LER_DISPATCH_SELF_CALLERS: [u32; 3] = [0x6f10_ac50, 0x6f10_ad60, 0x6f10_ae60];
/// 臂2 直投体 callers 恰 5（0x6f10a8d0＝挂接臂2 在档；0x6f10af80＝e0278
/// 摘 list1 站）。
pub const PROV_LER_DISPATCH_ARM2_CALLERS: [u32; 5] = [
    0x6f10_a8d0,
    0x6f10_ac50,
    0x6f10_ad60,
    0x6f10_ae60,
    0x6f10_af80,
];
/// 臂1 直投体 callers 恰 5（0x6f10a920＝挂接臂1 在档；0x6f10afe0＝e0278
/// 摘 list2 站）。
pub const PROV_LER_DISPATCH_ARM1_CALLERS: [u32; 5] = [
    0x6f10_a920,
    0x6f10_ac50,
    0x6f10_ad60,
    0x6f10_ae60,
    0x6f10_afe0,
];
/// 三臂共有 caller 双站（旁站对；**WS30 ②体级收口〔R244；R245 落注〕**＝
/// [`FN_PROV_ARMSIDE_GIS_DISPATCH`]（'gis^' 三臂通知分发体，21 vtable 槽
/// 广泛虚槽非孤儿）＋[`FN_PROV_ARMSIDE_DNE_DISPATCH`]（'dne^' 三臂通知
/// 分发体，e0278 摘链对私有））。
pub const PROV_LER_DISPATCH_SHARED_CALLERS: [u32; 2] = [0x6f10_ac50, 0x6f10_ae60];
