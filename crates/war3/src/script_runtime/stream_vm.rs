//! 指令流最小解释器（E-0211 增补J3/K 消费；FUN_6f7f1a20 臂级转录）。
//!
//! **操作数约定（逐臂对读伪码定谳）**：`word0 = op<<24 | a<<16 | b<<8 | c`，
//! `a`（引擎 `pbVar2[2]`）=目的/主槽，`b`（`pbVar2[1]`）与 `c`（`pbVar2[0]`）
//! =操作数槽——三地址形 `a = b op c`；一元与条件跳转作用于 `a` 槽。
//!
//! **只实现臂级证据闭合的 opcode**（全集见
//! `evidence/summaries/e0211j-execchain.txt` §4）：字面量装槽 0x0c
//! （`slot[a]={型=b, 值=word1}`；串型走 intern 助手未取）、槽拷贝 0x0d、
//! 布尔 and/or 0x18/0x19、相等 0x1a/0x1b（按 `kind[b]` 分派：bool=非零
//! 等价，real/串臂助手未取，**其余型=整值直比**）、序比较 0x1c..0x1f
//! （`kind[b]==4` 整比，否则浮直比——四臂无助手）、算术 0x20..0x24
//! （按 **`kind[c]`** 分派、结果型取 `kind[b]`；0x23 除数 0→**返回码 7**，
//! 0x24 模数 0→值 0 的不对称如实转录）、取负/非 0x25/0x26（a 槽原位）、
//! 返回 0x27（返回值=帧槽 0 值）、跳转 0x02/0x2b 与条件跳转 0x29/0x2a
//! （目标=装载遍 pc 表〔槽号→字下标〕）。
//!
//! **引擎 switch 无 default**：未列臂的 opcode 直落=空操作（0x04 声明域
//! 终止字、0x28 跳转槽标记在函数入口起跑时即如此穿过）。本模块区分两类：
//! 引擎无臂→空操作（[`engine_has_arm`] 为假）；引擎有臂而本模块未转录→
//! [`VmError::UnsupportedOp`]。`0x17` 转换实参槽中的 integer（E-0211 K⑥）。
//! real +−×＝IEEE 软浮点同标准语义、real 除＝近似倒数表位保留、real
//! 相等＝容差 0.001f、串相等＝intern id 同构——增补N；**串拼接 0x20＝
//! 字面量域优先+core 串堆 intern（RCString 族——堆宿主=TickExecCore，
//! 2026-12-11 迁）——增补R**；数组读写 0x10/0x12
//! ＝惰性存储+容量界读+**0x12 串数组写监视回调B（E-0242，经
//! [`NativeBridge::on_string_array_write`]）**——增补O；0x08/0x16 增补L、
//! 0x0f 增补M——见上）。
//!
//! **增补K 扩臂**（`evidence/summaries/e0211k-compilerchain.txt`——发射体
//! 与解释器对读）：变量声明 0x05/0x06（局部）/0x07（全局）`{a=型,
//! word1=symref}`（FUN_6f7e2c30 建节点 {名,型,值 0}——未初始化直至写）、
//! 变量读 0x0e（双查局部优先全局；未初始化→**返回码 6**）、变量写 0x11
//! （`node←slots[a]`）、实参压栈 0x13（`型==0`→返回码 6）/形参出栈 0x14/
//! 弹参 0x0b、**native 调用 0x15**（word1=symref→名→[`NativeBridge`]
//! 取 argc/返回型；实参自参数栈弹出；返回值→**槽 0**——FUN_6f7ef590 编组
//! 与 FUN_6f7e9450 发射对合；让出旗标 inst+0x34/+0x3c→返 3/4 未建模）。
//! **变量域模型**：局部=按名帧内表（引擎=帧 +0x94 内嵌 ScriptDataTable），
//! 全局=[`VmSession`] 跨函数共享（引擎=Instance +0x285c）——键=symref 经
//! resolver 解出的**名**；解析失败→[`VmError::UnresolvedSymbol`]（产品面
//! 结构化；引擎侧名查失败路径未取证）。重定义（0x05 先探后建的探针用途）
//! 未取证——产品=覆盖插入。
//!
//! **帧栈与 0x16 JASS 调用（增补L 收口 J3-⑥/K⑤/K⑨——FUN_6f7f1810/2fb0/
//! 3100/3020 体级）**：[`Frame`]＝{实参栈, 局部表, 边界旗标}。运行入口
//! （run-by-name）压**边界帧**（引擎 +0xb8≠0=运行边界——0x27 于此帧=整次
//! 运行完成，返回值=槽 0 经 out 参数）。**0x16**＝FUN_6f7f1810：名查→
//! 进入字（FuncAddr 节点+0x18）；**返回地址槽 `{型:1, 值:pc 字下标}` 压
//! 调用方实参栈**（FUN_6f7f3020(offset,1)→FUN_6f7f3100 槽三元组压栈）；
//! 新帧 {实参栈空, 局部表新, +0xb8=0, +4=调用方链} 入栈；pc=进入字。
//! **0x27**＝解释器：边界帧→返 1（out=槽 0）；否则弹帧（局部表随帧弃
//! ——引擎侧 FUN_6f7ec780/4b0 引用计数拆除，产品无引用计数=直接 drop）、
//! 自**新栈顶**（=调用方）弹返回地址槽（FUN_6f7f2fb0：depth−1 读栈
//! {+0x18,+0x1c,+0x20}）、pc=值。**实参不搬移**：调用方栈原位（0x08 经
//! 帧链 +4 读 `stack[depth−b]`）；恢复后调用方 `0x0b,argc` 自清。
//! **槽 0=共享返回寄存器**（Instance 级 256 槽数组跨帧共享；调用方寄存器
//! 被被调方覆写=引擎同形——0x13 实参先压栈故子集无跨调用活寄存器）。
//! **0x08 形参声明**＝发射体 FUN_6f7e9cc0（NodeParam vt+8 vtable 直证——
//! 勘正 K 摘要 9300 标签）：`{a=型, b=栈距, imm=symref}`；b=该形参之后的
//! 形参数+2（首参 b=N+1、末参 b=2——含返回地址槽的栈顶起算 1 基距；
//! 引擎经节点 +0x2c/+0x28〔ctor −1 基〕记账，运行期不变式由 0x08 臂+
//! 实参压栈序钉定）；声明落**被调帧**局部表（初始化=真，值=调用方槽值）。
//!
//! op 预算=派发条数（主环 `while 计数 < instance+0x44`；300000=引擎硬编码
//! 调用值），耗尽→返回码 [`crate::jass::EXIT_OP_LIMIT`]。

use std::collections::BTreeMap;

/// real 相等容差（DAT_6fb59398 实测位型 0x3a83126f=0.001f；FUN_6f03f960）。
const REAL_EQ_EPSILON: f32 = 0.001;

/// 近似倒数表（0x6f952fc0 起 1025×u32——FUN_6f053ff0 索引=(mant>>13)∈
/// 0..1023 并取 idx+1 成对消费〔DAT_6f952fc0 与 +4 的 DAT_6f952fc4 同址
/// 错位索引〕；read_bytes 直读转录）。
const RECIP_TABLE: [u32; 1025] = [
    0x00800000, 0x007fc011, 0x007f8041, 0x007f4091, 0x007f0100, 0x007ec190, 0x007e823e, 0x007e430c,
    0x007e03fa, 0x007dc506, 0x007d8632, 0x007d477d, 0x007d08e7, 0x007cca70, 0x007c8c17, 0x007c4ddd,
    0x007c0fc2, 0x007bd1c6, 0x007b93e8, 0x007b5628, 0x007b1887, 0x007adb04, 0x007a9d9f, 0x007a6057,
    0x007a232e, 0x0079e623, 0x0079a936, 0x00796c66, 0x00792fb4, 0x0078f31f, 0x0078b6a8, 0x00787a4e,
    0x00783e11, 0x007801f1, 0x0077c5ef, 0x00778a0a, 0x00774e41, 0x00771296, 0x0076d707, 0x00769b95,
    0x0076603f, 0x00762506, 0x0075e9e9, 0x0075aee9, 0x00757405, 0x0075393d, 0x0074fe92, 0x0074c402,
    0x0074898f, 0x00744f37, 0x007414fb, 0x0073dadb, 0x0073a0d6, 0x007366ee, 0x00732d20, 0x0072f36e,
    0x0072b9d8, 0x0072805c, 0x007246fc, 0x00720db7, 0x0071d48d, 0x00719b7e, 0x0071628a, 0x007129b1,
    0x0070f0f2, 0x0070b84e, 0x00707fc5, 0x00704756, 0x00700f02, 0x006fd6c8, 0x006f9ea9, 0x006f66a3,
    0x006f2eb8, 0x006ef6e7, 0x006ebf30, 0x006e8793, 0x006e5010, 0x006e18a7, 0x006de157, 0x006daa21,
    0x006d7305, 0x006d3c02, 0x006d0519, 0x006cce49, 0x006c9792, 0x006c60f5, 0x006c2a71, 0x006bf406,
    0x006bbdb4, 0x006b877b, 0x006b515b, 0x006b1b54, 0x006ae565, 0x006aaf90, 0x006a79d2, 0x006a442e,
    0x006a0ea2, 0x0069d92f, 0x0069a3d4, 0x00696e91, 0x00693966, 0x00690454, 0x0068cf5a, 0x00689a78,
    0x006865ae, 0x006830fb, 0x0067fc61, 0x0067c7df, 0x00679374, 0x00675f21, 0x00672ae6, 0x0066f6c2,
    0x0066c2b5, 0x00668ec1, 0x00665ae3, 0x0066271d, 0x0065f36e, 0x0065bfd6, 0x00658c55, 0x006558ec,
    0x00652599, 0x0064f25e, 0x0064bf39, 0x00648c2b, 0x00645934, 0x00642654, 0x0063f38a, 0x0063c0d7,
    0x00638e3a, 0x00635bb4, 0x00632944, 0x0062f6eb, 0x0062c4a8, 0x0062927b, 0x00626064, 0x00622e64,
    0x0061fc79, 0x0061caa5, 0x006198e6, 0x0061673e, 0x006135ab, 0x0061042e, 0x0060d2c7, 0x0060a175,
    0x00607039, 0x00603f13, 0x00600e02, 0x005fdd06, 0x005fac20, 0x005f7b50, 0x005f4a94, 0x005f19ee,
    0x005ee95d, 0x005eb8e1, 0x005e887b, 0x005e5829, 0x005e27ec, 0x005df7c4, 0x005dc7b1, 0x005d97b3,
    0x005d67ca, 0x005d37f5, 0x005d0835, 0x005cd889, 0x005ca8f2, 0x005c7970, 0x005c4a02, 0x005c1aa8,
    0x005beb63, 0x005bbc32, 0x005b8d15, 0x005b5e0d, 0x005b2f18, 0x005b0038, 0x005ad16b, 0x005aa2b3,
    0x005a740f, 0x005a457e, 0x005a1701, 0x0059e898, 0x0059ba43, 0x00598c02, 0x00595dd4, 0x00592fba,
    0x005901b3, 0x0058d3c0, 0x0058a5e0, 0x00587814, 0x00584a5a, 0x00581cb5, 0x0057ef22, 0x0057c1a3,
    0x00579437, 0x005766de, 0x00573998, 0x00570c65, 0x0056df45, 0x0056b238, 0x0056853e, 0x00565856,
    0x00562b82, 0x0055fec0, 0x0055d211, 0x0055a574, 0x005578ea, 0x00554c73, 0x0055200e, 0x0054f3bc,
    0x0054c77c, 0x00549b4e, 0x00546f33, 0x0054432a, 0x00541733, 0x0053eb4f, 0x0053bf7d, 0x005393bc,
    0x0053680e, 0x00533c72, 0x005310e8, 0x0052e56f, 0x0052ba09, 0x00528eb5, 0x00526372, 0x00523841,
    0x00520d22, 0x0051e214, 0x0051b718, 0x00518c2e, 0x00516155, 0x0051368e, 0x00510bd8, 0x0050e134,
    0x0050b6a1, 0x00508c1f, 0x005061af, 0x00503750, 0x00500d02, 0x004fe2c5, 0x004fb899, 0x004f8e7f,
    0x004f6475, 0x004f3a7d, 0x004f1096, 0x004ee6bf, 0x004ebcfa, 0x004e9345, 0x004e69a1, 0x004e400e,
    0x004e168b, 0x004ded1a, 0x004dc3b8, 0x004d9a68, 0x004d7128, 0x004d47f9, 0x004d1eda, 0x004cf5cc,
    0x004cccce, 0x004ca3e0, 0x004c7b03, 0x004c5236, 0x004c2979, 0x004c00cd, 0x004bd831, 0x004bafa4,
    0x004b8729, 0x004b5ebd, 0x004b3661, 0x004b0e15, 0x004ae5d9, 0x004abdad, 0x004a9591, 0x004a6d85,
    0x004a4589, 0x004a1d9c, 0x0049f5bf, 0x0049cdf2, 0x0049a635, 0x00497e87, 0x004956e9, 0x00492f5a,
    0x004907db, 0x0048e06b, 0x0048b90b, 0x004891bb, 0x00486a79, 0x00484347, 0x00481c25, 0x0047f511,
    0x0047ce0d, 0x0047a718, 0x00478033, 0x0047595c, 0x00473295, 0x00470bdc, 0x0046e533, 0x0046be98,
    0x0046980d, 0x00467191, 0x00464b23, 0x004624c5, 0x0045fe75, 0x0045d834, 0x0045b201, 0x00458bde,
    0x004565c9, 0x00453fc3, 0x004519cc, 0x0044f3e3, 0x0044ce08, 0x0044a83d, 0x0044827f, 0x00445cd1,
    0x00443730, 0x0044119e, 0x0043ec1b, 0x0043c6a5, 0x0043a13f, 0x00437be6, 0x0043569c, 0x0043315f,
    0x00430c31, 0x0042e712, 0x0042c200, 0x00429cfc, 0x00427807, 0x0042531f, 0x00422e46, 0x0042097a,
    0x0041e4bc, 0x0041c00d, 0x00419b6b, 0x004176d7, 0x00415251, 0x00412dd8, 0x0041096e, 0x0040e511,
    0x0040c0c1, 0x00409c80, 0x0040784c, 0x00405425, 0x0040300d, 0x00400c01, 0x003fe804, 0x003fc413,
    0x003fa031, 0x003f7c5b, 0x003f5893, 0x003f34d8, 0x003f112b, 0x003eed8b, 0x003ec9f8, 0x003ea673,
    0x003e82fb, 0x003e5f90, 0x003e3c32, 0x003e18e1, 0x003df59d, 0x003dd267, 0x003daf3d, 0x003d8c20,
    0x003d6911, 0x003d460e, 0x003d2319, 0x003d0030, 0x003cdd54, 0x003cba85, 0x003c97c3, 0x003c750d,
    0x003c5265, 0x003c2fc9, 0x003c0d3a, 0x003beab7, 0x003bc841, 0x003ba5d8, 0x003b837b, 0x003b612b,
    0x003b3ee8, 0x003b1cb1, 0x003afa86, 0x003ad868, 0x003ab657, 0x003a9451, 0x003a7259, 0x003a506c,
    0x003a2e8c, 0x003a0cb8, 0x0039eaf1, 0x0039c936, 0x0039a787, 0x003985e4, 0x0039644d, 0x003942c3,
    0x00392145, 0x0038ffd2, 0x0038de6c, 0x0038bd12, 0x00389bc4, 0x00387a82, 0x0038594c, 0x00383822,
    0x00381703, 0x0037f5f1, 0x0037d4eb, 0x0037b3f0, 0x00379301, 0x0037721e, 0x00375147, 0x0037307c,
    0x00370fbc, 0x0036ef08, 0x0036ce5f, 0x0036adc3, 0x00368d32, 0x00366cac, 0x00364c32, 0x00362bc4,
    0x00360b61, 0x0035eb0a, 0x0035cabe, 0x0035aa7e, 0x00358a49, 0x00356a1f, 0x00354a01, 0x003529ee,
    0x003509e7, 0x0034e9eb, 0x0034c9fa, 0x0034aa15, 0x00348a3a, 0x00346a6b, 0x00344aa7, 0x00342aef,
    0x00340b41, 0x0033eb9f, 0x0033cc08, 0x0033ac7b, 0x00338cfa, 0x00336d84, 0x00334e19, 0x00332eb9,
    0x00330f64, 0x0032f01a, 0x0032d0da, 0x0032b1a6, 0x0032927d, 0x0032735e, 0x0032544a, 0x00323541,
    0x00321643, 0x0031f750, 0x0031d867, 0x0031b989, 0x00319ab6, 0x00317bee, 0x00315d30, 0x00313e7d,
    0x00311fd4, 0x00310136, 0x0030e2a3, 0x0030c41a, 0x0030a59c, 0x00308728, 0x003068bf, 0x00304a60,
    0x00302c0b, 0x00300dc2, 0x002fef82, 0x002fd14d, 0x002fb322, 0x002f9502, 0x002f76ec, 0x002f58e0,
    0x002f3ade, 0x002f1ce7, 0x002efefa, 0x002ee117, 0x002ec33f, 0x002ea570, 0x002e87ac, 0x002e69f2,
    0x002e4c42, 0x002e2e9c, 0x002e1100, 0x002df36e, 0x002dd5e7, 0x002db869, 0x002d9af5, 0x002d7d8c,
    0x002d602c, 0x002d42d6, 0x002d258a, 0x002d0848, 0x002ceb10, 0x002ccde2, 0x002cb0bd, 0x002c93a3,
    0x002c7692, 0x002c598b, 0x002c3c8e, 0x002c1f9a, 0x002c02b0, 0x002be5d0, 0x002bc8fa, 0x002bac2d,
    0x002b8f6a, 0x002b72b1, 0x002b5601, 0x002b395b, 0x002b1cbe, 0x002b002b, 0x002ae3a2, 0x002ac722,
    0x002aaaab, 0x002a8e3e, 0x002a71da, 0x002a5580, 0x002a3930, 0x002a1ce8, 0x002a00aa, 0x0029e476,
    0x0029c84b, 0x0029ac29, 0x00299010, 0x00297401, 0x002957fb, 0x00293bfe, 0x0029200b, 0x00290421,
    0x0028e840, 0x0028cc68, 0x0028b099, 0x002894d4, 0x00287917, 0x00285d64, 0x002841ba, 0x00282619,
    0x00280a81, 0x0027eef2, 0x0027d36c, 0x0027b7ef, 0x00279c7b, 0x00278111, 0x002765af, 0x00274a56,
    0x00272f06, 0x002713be, 0x0026f880, 0x0026dd4b, 0x0026c21e, 0x0026a6fb, 0x00268be0, 0x002670ce,
    0x002655c5, 0x00263ac4, 0x00261fcc, 0x002604dd, 0x0025e9f7, 0x0025cf1a, 0x0025b445, 0x00259979,
    0x00257eb5, 0x002563fb, 0x00254948, 0x00252e9f, 0x002513fe, 0x0024f965, 0x0024ded6, 0x0024c44e,
    0x0024a9cf, 0x00248f59, 0x002474eb, 0x00245a86, 0x00244029, 0x002425d5, 0x00240b89, 0x0023f146,
    0x0023d70b, 0x0023bcd8, 0x0023a2ae, 0x0023888c, 0x00236e72, 0x00235461, 0x00233a58, 0x00232057,
    0x0023065f, 0x0022ec6e, 0x0022d287, 0x0022b8a7, 0x00229ecf, 0x00228500, 0x00226b39, 0x0022517a,
    0x002237c3, 0x00221e15, 0x0022046e, 0x0021ead0, 0x0021d13a, 0x0021b7ac, 0x00219e26, 0x002184a7,
    0x00216b31, 0x002151c3, 0x0021385d, 0x00211f00, 0x002105a9, 0x0020ec5b, 0x0020d315, 0x0020b9d7,
    0x0020a0a1, 0x00208773, 0x00206e4c, 0x0020552e, 0x00203c17, 0x00202308, 0x00200a01, 0x001ff102,
    0x001fd80a, 0x001fbf1b, 0x001fa633, 0x001f8d53, 0x001f747a, 0x001f5baa, 0x001f42e1, 0x001f2a20,
    0x001f1166, 0x001ef8b4, 0x001ee00a, 0x001ec768, 0x001eaecd, 0x001e963a, 0x001e7dae, 0x001e652a,
    0x001e4cad, 0x001e3439, 0x001e1bcb, 0x001e0365, 0x001deb07, 0x001dd2b0, 0x001dba61, 0x001da219,
    0x001d89d9, 0x001d71a0, 0x001d596f, 0x001d4145, 0x001d2922, 0x001d1107, 0x001cf8f3, 0x001ce0e7,
    0x001cc8e2, 0x001cb0e4, 0x001c98ee, 0x001c80ff, 0x001c6917, 0x001c5136, 0x001c395d, 0x001c218b,
    0x001c09c1, 0x001bf1fe, 0x001bda41, 0x001bc28c, 0x001baadf, 0x001b9338, 0x001b7b99, 0x001b6401,
    0x001b4c70, 0x001b34e6, 0x001b1d63, 0x001b05e8, 0x001aee73, 0x001ad706, 0x001abfa0, 0x001aa840,
    0x001a90e8, 0x001a7997, 0x001a624d, 0x001a4b0a, 0x001a33ce, 0x001a1c99, 0x001a056a, 0x0019ee43,
    0x0019d723, 0x0019c00a, 0x0019a8f8, 0x001991ec, 0x00197ae8, 0x001963ea, 0x00194cf3, 0x00193604,
    0x00191f1b, 0x00190838, 0x0018f15d, 0x0018da89, 0x0018c3bb, 0x0018acf4, 0x00189634, 0x00187f7b,
    0x001868c8, 0x0018521c, 0x00183b77, 0x001824d9, 0x00180e42, 0x0017f7b1, 0x0017e126, 0x0017caa3,
    0x0017b426, 0x00179db0, 0x00178740, 0x001770d8, 0x00175a75, 0x0017441a, 0x00172dc5, 0x00171776,
    0x0017012e, 0x0016eaed, 0x0016d4b2, 0x0016be7e, 0x0016a850, 0x00169229, 0x00167c08, 0x001665ee,
    0x00164fdb, 0x001639cd, 0x001623c7, 0x00160dc6, 0x0015f7cd, 0x0015e1d9, 0x0015cbec, 0x0015b606,
    0x0015a026, 0x00158a4c, 0x00157478, 0x00155eab, 0x001548e5, 0x00153324, 0x00151d6a, 0x001507b7,
    0x0014f209, 0x0014dc62, 0x0014c6c2, 0x0014b127, 0x00149b93, 0x00148605, 0x0014707d, 0x00145afc,
    0x00144581, 0x0014300c, 0x00141a9d, 0x00140534, 0x0013efd2, 0x0013da76, 0x0013c520, 0x0013afd0,
    0x00139a86, 0x00138542, 0x00137005, 0x00135acd, 0x0013459c, 0x00133071, 0x00131b4c, 0x0013062d,
    0x0012f114, 0x0012dc01, 0x0012c6f4, 0x0012b1ed, 0x00129cec, 0x001287f1, 0x001272fc, 0x00125e0e,
    0x00124925, 0x00123442, 0x00121f65, 0x00120a8e, 0x0011f5bd, 0x0011e0f2, 0x0011cc2d, 0x0011b76d,
    0x0011a2b4, 0x00118e00, 0x00117953, 0x001164ab, 0x00115009, 0x00113b6d, 0x001126d7, 0x00111247,
    0x0010fdbc, 0x0010e937, 0x0010d4b9, 0x0010c03f, 0x0010abcc, 0x0010975f, 0x001082f7, 0x00106e95,
    0x00105a39, 0x001045e2, 0x00103191, 0x00101d46, 0x00100901, 0x000ff4c1, 0x000fe087, 0x000fcc53,
    0x000fb824, 0x000fa3fb, 0x000f8fd8, 0x000f7bba, 0x000f67a2, 0x000f5390, 0x000f3f83, 0x000f2b7c,
    0x000f177a, 0x000f037e, 0x000eef88, 0x000edb97, 0x000ec7ab, 0x000eb3c6, 0x000e9fe5, 0x000e8c0b,
    0x000e7836, 0x000e6466, 0x000e509c, 0x000e3cd7, 0x000e2918, 0x000e155e, 0x000e01aa, 0x000dedfb,
    0x000dda52, 0x000dc6ae, 0x000db310, 0x000d9f77, 0x000d8be3, 0x000d7855, 0x000d64cc, 0x000d5149,
    0x000d3dcb, 0x000d2a53, 0x000d16df, 0x000d0371, 0x000cf009, 0x000cdca6, 0x000cc948, 0x000cb5ef,
    0x000ca29c, 0x000c8f4e, 0x000c7c06, 0x000c68c2, 0x000c5584, 0x000c424b, 0x000c2f18, 0x000c1bea,
    0x000c08c1, 0x000bf59d, 0x000be27e, 0x000bcf65, 0x000bbc51, 0x000ba942, 0x000b9638, 0x000b8334,
    0x000b7034, 0x000b5d3a, 0x000b4a45, 0x000b3755, 0x000b246b, 0x000b1185, 0x000afea5, 0x000aebc9,
    0x000ad8f3, 0x000ac622, 0x000ab356, 0x000aa08f, 0x000a8dcd, 0x000a7b10, 0x000a6859, 0x000a55a6,
    0x000a42f9, 0x000a3050, 0x000a1dac, 0x000a0b0e, 0x0009f874, 0x0009e5e0, 0x0009d351, 0x0009c0c6,
    0x0009ae41, 0x00099bc0, 0x00098945, 0x000976ce, 0x0009645c, 0x000951f0, 0x00093f88, 0x00092d25,
    0x00091ac7, 0x0009086e, 0x0008f61a, 0x0008e3cb, 0x0008d181, 0x0008bf3b, 0x0008acfb, 0x00089abf,
    0x00088889, 0x00087657, 0x0008642a, 0x00085201, 0x00083fde, 0x00082dbf, 0x00081ba6, 0x00080991,
    0x0007f781, 0x0007e575, 0x0007d36f, 0x0007c16d, 0x0007af70, 0x00079d78, 0x00078b84, 0x00077995,
    0x000767ab, 0x000755c6, 0x000743e6, 0x0007320a, 0x00072033, 0x00070e60, 0x0006fc93, 0x0006eaca,
    0x0006d905, 0x0006c746, 0x0006b58b, 0x0006a3d4, 0x00069223, 0x00068076, 0x00066ecd, 0x00065d2a,
    0x00064b8b, 0x000639f0, 0x0006285a, 0x000616c9, 0x0006053c, 0x0005f3b4, 0x0005e231, 0x0005d0b2,
    0x0005bf37, 0x0005adc2, 0x00059c50, 0x00058ae4, 0x0005797c, 0x00056818, 0x000556b9, 0x0005455e,
    0x00053408, 0x000522b7, 0x0005116a, 0x00050021, 0x0004eedd, 0x0004dd9e, 0x0004cc63, 0x0004bb2c,
    0x0004a9fa, 0x000498cc, 0x000487a3, 0x0004767e, 0x0004655e, 0x00045442, 0x0004432a, 0x00043217,
    0x00042108, 0x00040ffe, 0x0003fef8, 0x0003edf6, 0x0003dcf9, 0x0003cc01, 0x0003bb0c, 0x0003aa1c,
    0x00039930, 0x00038849, 0x00037766, 0x00036687, 0x000355ad, 0x000344d7, 0x00033405, 0x00032338,
    0x0003126f, 0x000301aa, 0x0002f0e9, 0x0002e02d, 0x0002cf75, 0x0002bec1, 0x0002ae12, 0x00029d67,
    0x00028cc0, 0x00027c1d, 0x00026b7f, 0x00025ae4, 0x00024a4e, 0x000239bd, 0x0002292f, 0x000218a6,
    0x00020821, 0x0001f7a0, 0x0001e723, 0x0001d6aa, 0x0001c636, 0x0001b5c5, 0x0001a559, 0x000194f1,
    0x0001848e, 0x0001742e, 0x000163d3, 0x0001537b, 0x00014328, 0x000132d9, 0x0001228e, 0x00011247,
    0x00010204, 0x0000f1c5, 0x0000e18b, 0x0000d154, 0x0000c122, 0x0000b0f3, 0x0000a0c9, 0x000090a3,
    0x00008081, 0x00007062, 0x00006048, 0x00005032, 0x00004020, 0x00003012, 0x00002008, 0x00001002,
    0x00000000,
];

/// x 的引擎近似倒数（FUN_6f053ff0 汇编逐指令转录：ECX=(((mant<<6)|
/// (mant<<19))>>13)|(mant<<19)；EDI=表[i]−(表[i]−表[i+1])×ECX 高 32 位
/// −指数域；+0x7e800000；符号位或；溢出符号掩码收尾）。
fn recip_approx(x: u32) -> u32 {
    let mant = x & 0x7f_ffff;
    let idx = (mant >> 13) as usize;
    let a = RECIP_TABLE[idx];
    let b = RECIP_TABLE[idx + 1];
    let m19 = mant.wrapping_shl(19);
    let c = ((((m19 >> 13) | m19) >> 13) | m19) as u32;
    let high = ((a.wrapping_sub(b)) as u32).wrapping_mul(c) >> 16 >> 16;
    let mut edi = a.wrapping_sub(high).wrapping_sub(x & 0x7f80_0000);
    edi = edi.wrapping_add(0x7e80_0000);
    let ebx = (x & 0x8000_0000) | edi;
    let mask = (!(((edi.wrapping_add(0xff80_0000)) as i32) >> 31)) as u32;
    mask & ebx
}

use crate::jass::stream::{Instr, LoadedStream, OP_END};
use crate::jass::{
    slot_kind, EXIT_COMPLETED, EXIT_DIV_BY_ZERO, EXIT_ERROR, EXIT_OP_LIMIT, EXIT_SUSPEND,
    EXIT_SYNC_WAIT, FN_INTERPRETER,
};

/// 值槽（Instance 256×0x28B 数组元素的产品面。引擎元素三字段：+0x18
/// 已提交型〔读侧〕/+0x1c 型〔写侧，解释器先写〕/+0x20 值；FUN_6f7ec660
/// 存值时把 +0x1c 提交到 +0x18——两相写提交后二者恒等，产品以〔型, 值〕
/// 二元承载。值宽 32 位，real 以 f32 位型承载）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Slot {
    pub kind: u8,
    pub value: i32,
}

impl Slot {
    /// real 槽取浮值（位型解释）。
    pub fn as_f32(self) -> f32 {
        f32::from_bits(self.value as u32)
    }
}

/// 调码壳 op 预算（E-0211 增补Z-3 C13，2026-12-07 消费）：调码体
/// `FUN_6f1bfac0` 第 3 栈参明写压栈＝`0x6f1bfb48 push 0x493e0`（G1.oplimit）——
/// 传 `FUN_6f7e2fa0(args=0, out, limit, a3, a4)`＝300000（emu H1 栈参钉）。解释
/// 器出口站全集恰 6（G1.exits）：1 正常 RETURN（0x6f7f2856）／2 op 预算耗尽
/// （0x6f7f1c4f——派发环头 pc 先推进再 cmp `[ebx+0x44]` 预算）／3 Sleep 让出
/// （0x6f7f282c）／4 sync wait（0x6f7f20a0）／6 未初始化读·压栈（0x6f7f202e）／
/// 7 除零·运行错（0x6f7f2874）——**无 0 号出口站**（状态 0=emu 注入面、引擎调
/// 码路不可达＝产品无需为 0 建行为；产品码 0 面＝结构化失败非引擎返回码）。
/// 数值与 [`crate::script_runtime::boot::BOOT_OP_LIMIT`] 同值：本常量承载「叶/
/// 嵌套调码壳预算」语义（域层 [`crate::script_runtime::tick_exec::
/// runtime::run_core_entry`] 与臂内 `run_nested_entry` 共用），boot 面语义归彼。
pub const CALL_SHELL_OP_LIMIT: u32 = 300_000;

/// 解释器退出（返回码域=FUN_6f7f1a20 实测）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VmExit {
    pub code: u32,
    /// 返回值（0x27 臂=帧槽 0 值；引擎写 *out 参数）。
    pub return_value: Option<i32>,
    /// 已派发条数（op 预算对账面）。
    pub dispatched: u32,
}

/// 执行错误（非引擎返回码的产品面失败）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VmError {
    /// 引擎有臂而本模块未转录（锚=引擎函数/助手 VA；语义未取证不伪造）。
    UnsupportedOp {
        op: u8,
        anchor: u32,
        what: &'static str,
    },
    /// symref 解析失败（装载侧 resolver 无该 id——产品面结构化）。
    UnresolvedSymbol { op: u8, symref: u32 },
    /// 0x15 native 名不在桥注册表（引擎侧 FUN_6f7e2fe0 查空路径未取证）。
    NativeUnknown { name: String },
    /// 0x15 桥结构化拒绝（NativeBridge::try_call——证据边界/未转录体；
    /// 锚=引擎 fn/证据位 VA）。
    NativeUnsupported {
        name: String,
        what: &'static str,
        anchor: u32,
    },
    /// 0x15 无桥（native 调用面未接线）。
    NativeBridgeMissing { name: String },
    /// 0x16 被调名不在编译登记表（引擎侧编译期已拒；运行期残流=FUN_6f7efbb0
    /// 返 0 后解引用=UB 未取证——产品面结构化）。
    UnknownFunction { name: String },
    /// 跳转目标槽无 pc 表项（装载遍记录缺失——引擎侧为表内旧值，
    /// 产品面显式失败）。
    JumpTargetMissing { slot: u32 },
    /// 体内撞 0x01（装载遍终止字；解释器无该臂——引擎侧直落继续取指即
    /// 越出流界，产品面显式失败）。
    EndInStream { word: usize },
    /// pc 越出双字指令边界（流截断）。
    Truncated { word: usize },
}

/// 引擎解释器 switch 的 case 集（FUN_6f7f1a20 伪码全表）。
pub const fn engine_has_arm(op: u8) -> bool {
    matches!(op, 0x02 | 0x05..=0x08 | 0x0b..=0x27 | 0x29..=0x2b)
}

fn bool_slot(v: bool) -> Slot {
    Slot {
        kind: slot_kind::BOOLEAN,
        value: i32::from(v),
    }
}

fn unsupported(op: u8, anchor: u32, what: &'static str) -> VmError {
    VmError::UnsupportedOp { op, anchor, what }
}

// ===== 增补K：变量域/native 桥/会话 =====

/// 变量单元（引擎节点 {+0x18 已提交型〔0=未初始化〕,+0x20 值/数组存储
/// 对象——标量值与数组存储共用 +0x20 域，按声明 op 分野}的产品面）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VarCell {
    /// 声明型（0x05/0x06/0x07 的 a 域）。
    pub kind: u8,
    pub value: i32,
    /// 引擎 +0x18==0 ⇒ 0x0e 读→返回码 6。
    pub initialized: bool,
    /// 数组存储（0x06/0x07 数组声明——引擎 +0x20 存储对象 {+8 容量,+0xc
    /// 数据}**惰性**：null=未分配〔读→0〕；首写 FUN_6f7f1470(idx+1,1) 生长
    /// ；元素=无型 32 位值〔型取声明〕）。标量恒 None。
    pub array: Option<Vec<i32>>,
}

/// native 结构化拒绝（锚=证据位；产品面——禁静默 0 槽替代执行）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NativeUnsupported {
    pub name: String,
    pub what: &'static str,
    pub anchor: u32,
}

/// 线程让步形状（解释器 `0x15` 臂返回后读的两枚实例旗标；S7.4）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThreadYield {
    /// `inst+0x34≠0` → 返回码 [`crate::jass::EXIT_SUSPEND`]（3）。
    Suspend,
    /// `inst+0x3c≠0` → 返回码 [`crate::jass::EXIT_SYNC_WAIT`]（4）。
    SyncWait,
}

/// native 调用桥（产品面：引擎 FUN_6f7ef590 按 callee {+0x20 参数数,+0x38
/// 返回型} 编组 cdecl 直调——本机禁跑，产品以宿主回调承载）。
pub trait NativeBridge {
    /// 名→（argc, 返回型码）。产品侧由 NATIVE_TABLE+sig 解析供给。
    fn info(&self, name: &str) -> Option<(u8, u8)>;
    /// 调用（args=自参数栈弹出的 argc 个值）；返回值（含型）→槽 0。
    fn call(&mut self, name: &str, args: &[Slot]) -> Slot;
    /// 运行期串堆 intern（E-0211 增补R；2026-12-11 堆迁 core 后的桥面）：
    /// native 返回串与 VM 拼接产物（0x20 臂）共用——堆宿主=`TickExecCore`
    /// （引擎=进程级 CStringManager 单例 `DAT_6fbb8748` 共享同形）。字面量
    /// 同内容同 id 由调用侧先查字面量域保证，本面只管堆域。
    fn intern_string(&mut self, text: &str) -> i32;
    /// 运行期串 id→内容（仅 `id>=RUNTIME_STRING_BASE` 堆域；字面量域经
    /// symref 侧表解析——两域分立同 E-0211 增补R 口径）。
    fn runtime_string_text(&self, id: i32) -> Option<String>;
    /// 结构化失败通道（默认=委派 `call` 恒成功——既有桥零改兼容）：
    /// 域内已实现面的证据边界（P② 等）与未转录 native（fn_va 在档）经
    /// 此返回 [`NativeUnsupported`]，VM 0x15 转 [`VmError::NativeUnsupported`]
    /// 中止运行（引擎侧对应失败面未取证——产品不吞错不静默 0 槽）。
    fn try_call(&mut self, name: &str, args: &[Slot]) -> Result<Slot, NativeUnsupported> {
        Ok(self.call(name, args))
    }
    /// 同步重入请求（增补M：TriggerExecute 动作环——桥在 `call` 内登记
    /// 待执行 JASS 函数的**进入字**〔引擎=动作对象持 FuncAddr 进入字，
    /// 动作环 FUN_6f27a5e0 逐节点虚调槽 7 同步执行〕；VM 于 0x15 返回后
    /// 立即取走并逐个跑完。默认空=无重入面）。
    fn take_reentrant_calls(&mut self) -> Vec<u32> {
        Vec::new()
    }
    /// 取走「线程让步」旗标（E-0330 增补二 S7.4：解释器 `0x15` 臂返回后读
    /// `inst+0x34`→返 3／`inst+0x3c`→返 4，二者均保留下一条指令的 pc 与
    /// 整个帧栈）。默认空＝无让步面（既有桥零改兼容）。
    fn take_thread_yield(&mut self) -> Option<ThreadYield> {
        None
    }
    /// 清让步旗标（解释器入口 `+0x34/+0x38/+0x3c` 清零——S7.4）。
    fn clear_thread_yield(&mut self) {}
    /// 取下一枚待跑子线程（`StartThread`→`Init` 同步直跑 `Run` 的进入字；
    /// 取出时桥已把当前线程上下文切到子线程槽）。默认空＝无子线程面。
    fn next_spawned_thread(&mut self) -> Option<u32> {
        None
    }
    /// 子线程跑完：复原父线程上下文（`[+0x29c]`／`[0x6fbf1854]` 栈式复原）。
    fn finish_spawned_thread(&mut self) {}
    /// 子线程返回码回抛（嵌套在 VM 内跑完，排程由运行窗外补做）。
    fn record_spawned_exit(&mut self, _exit: SpawnedThreadExit) {}
    /// 串数组写监视回调B（E-0242：解释器 case 0x12 值变化∧元素型==0xc 时
    /// 前置 EDX=1〔旧串替换出〕/后置 EDX=0〔新串写入〕——引擎经安装体
    /// FUN_6f7e38e0 挂 [Instance+0x28a0]、回调体 FUN_6f269860 按串值内容
    /// 名查 CGameState 域后通知订阅）。默认空=无监视面（既有桥零改兼容）；
    /// VariableEvent 消费方在实现内接
    /// [`crate::script_runtime::variable_events::notify_string_write`]。
    /// **C14（Z-3§2）**：本调用点＝VM-attended 边界——实现返回后解释器挂
    /// 续体泵（`settle_native`），实现臂内挂起的嵌套请求同步跑完回填（引擎
    /// 通知同步内联同形）。
    fn on_string_array_write(&mut self, _text: &str, _replaced_out: bool) {}

    // ===== native 臂内同步嵌套 VM 调用（E-0211 增补Z 未接项 U1／U4 消费——桥边界
    // 续体通道）=====
    /// VM 运行窗标记（[`StreamVm::run`] 入口 true／出口 false）。出口时桥须丢弃
    /// 未回填的挂起帧（零残留）。缺省空＝无续体面（既有桥零改兼容）。
    fn vm_attend(&mut self, _on: bool) {}
    /// 取挂起的嵌套调用请求（进入字）：native 臂内须同步调 JASS 函数的站（过滤叶／
    /// 条件叶／枚举动作）在返回结构化拒的同时登记请求；VM 于 0x15 臂返回后
    /// 取走、压边界帧跑完、经 [`Self::resume_nested`] 回填，直到取尽（挂起以拒因
    /// 为载体——不参与泵的调用方仍得结构化拒，无占位槽可泄漏）。**C14
    /// （Z-3§2）**：0x12 写监视通知调用返回后同泵（`notify_string_array_write`
    /// 已挂——通知调用点=VM-attended 边界，与 0x15 臂同构）。
    fn take_nested_call(&mut self) -> Option<u32> {
        None
    }
    /// 嵌套调用结局回填并续体：`Ok`＝本站完成的最终返回槽；`Err`＝续体再次挂起
    /// （同一拒因载体）或结构化拒。缺省＝桥无续体面。
    fn resume_nested(&mut self, _outcome: NestedOutcome) -> Result<Slot, NativeUnsupported> {
        Err(NativeUnsupported {
            name: String::new(),
            what: "桥无续体面（resume_nested 缺省——桥未实现续体通道）",
            anchor: 0,
        })
    }
    /// 重入排空逐条围栏（[`Self::take_reentrant_calls`] 取走的每条进入字运行前／
    /// 后各一调）：宿主借此界定逐动作的上下文窗（如 ctx 槽 2）。缺省空。
    fn reentrant_run_begin(&mut self, _entry: u32) {}
    fn reentrant_run_end(&mut self) {}
}

/// 嵌套调用结局（[`NativeBridge::resume_nested`] 实参）：`Unreachable`＝进入字不是
/// 本程序函数（E-0211 增补Z Z5 门②：句柄不解析→真且不调 VM）；`Ran`＝已在共享
/// 实例压边界帧跑完（解释器结局原样）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NestedOutcome {
    Unreachable,
    Ran(Result<VmExit, VmError>),
}

/// 跨函数执行会话：全局变量表（Instance +0x285c 同位）+native 桥
/// （运行期串堆=core 域，经桥 [`NativeBridge::intern_string`]／
/// [`NativeBridge::runtime_string_text`] 达——E-0211 增补R，2026-12-11 迁）。
pub struct VmSession<'h> {
    pub globals: BTreeMap<String, VarCell>,
    pub bridge: Option<&'h mut dyn NativeBridge>,
}

impl<'h> VmSession<'h> {
    pub fn new() -> Self {
        VmSession {
            globals: BTreeMap::new(),
            bridge: None,
        }
    }

    pub fn with_bridge(bridge: &'h mut dyn NativeBridge) -> Self {
        VmSession {
            globals: BTreeMap::new(),
            bridge: Some(bridge),
        }
    }
}

/// 运行期串堆（E-0211 增补R：RCString intern 族产品面）。
///
/// 引擎形：RCString 包装 `{vftable, node@+8}`，intern 节点
/// `{refcount@+4, …, cstr@+0x1c}`（访问器 FUN_6f0516f0）；拼接驱动
/// FUN_6f050d30（lhs 空→copy rhs/rhs 空→保 lhs）→FUN_6f051130
/// **4100B 栈缓冲**（首串拷上限 0x1001+次串无界 append——引擎依赖短串，
/// >4100 为栈溢出 UB 域**不复制**）→intern（FUN_6f0510b0 哈希查
/// FUN_6f052100/miss 建 FUN_6f051f70）。**intern 表=字面量串表同体**
/// （FUN_6f7eda90 id×0x10+表基与查建同表）⇒ 拼接产物与既有字面量同
/// 内容**同 id**——产品=内容寻址：字面量 id 域（编译器 symref 下标）
/// 优先，新内容入本堆取 `RUNTIME_STRING_BASE` 起 id；等价臂 id 比较语义
/// 自洽（intern 去重）。refcount 生命周期（6f0512e0/6f050a40/6f0515a0）
/// 对 VM 可观察语义无涉——存续期不回收（注记）。**宿主=TickExecCore**
/// （2026-12-11 迁入：引擎=进程级 CStringManager 单例 `DAT_6fbb8748`
/// 跨会话共享同形；native 返回串〔`out_string`〕与拼接臂同堆同 id 域）。
#[derive(Default, Debug)]
pub struct StringHeap {
    entries: Vec<String>,
    index: std::collections::HashMap<String, i32>,
}

/// 运行期串 id 基（字面量 symref 下标之上、i32 正域内）。
pub const RUNTIME_STRING_BASE: i32 = 0x7000_0000;

impl StringHeap {
    pub fn new() -> Self {
        Self::default()
    }

    /// 内容寻址 intern：同内容返同 id（引擎 intern 去重同构）。
    pub fn intern(&mut self, s: &str) -> i32 {
        if let Some(&id) = self.index.get(s) {
            return id;
        }
        let id = RUNTIME_STRING_BASE + self.entries.len() as i32;
        self.entries.push(s.to_string());
        self.index.insert(s.to_string(), id);
        id
    }

    /// id→内容（仅运行期域；字面量域经编译器 symref 侧表解析）。
    pub fn get(&self, id: i32) -> Option<&str> {
        if id < RUNTIME_STRING_BASE {
            return None;
        }
        self.entries
            .get((id - RUNTIME_STRING_BASE) as usize)
            .map(String::as_str)
    }
}

impl Default for VmSession<'_> {
    fn default() -> Self {
        Self::new()
    }
}

/// 执行帧（JassFrame 产品面：FUN_6f7ecf50 ctor {空域}+FUN_6f7f1810 调用
/// 帧初始化 {+0x8c=0 实参栈空, +0xb8=0 边界假}；FUN_6f7f2940 运行帧
/// +0xb8≠0=边界真）。局部表=帧 +0x94 内嵌 ScriptDataTable 同位；实参栈
/// =帧 +0x8c 深度/+0xc 数组（FUN_6f7f3100 压/FUN_6f7f2fb0 弹）。
///
/// `Clone/PartialEq` ＝挂起保存位置（[`VmResumeState`]）的承载要求：
/// 返回码 2/3/4 时帧栈原样留存，续跑时整体装回。
#[derive(Debug, Clone, PartialEq)]
pub struct Frame {
    /// 实参栈（0x13 压/0x0b 弹/0x16 返回地址槽压/0x27 弹——FUN_6f7f3020
    /// 经 3100 压 {型:1, 值:pc 字下标}）。
    pub arg_stack: Vec<Slot>,
    /// 帧内局部表（0x05/0x06/0x08 声明；0x0e/0x11 先此表后全局表）。
    pub locals: BTreeMap<String, VarCell>,
    /// 运行边界帧（0x27 于此帧=整次运行完成返 1——引擎 +0xb8≠0）。
    pub boundary: bool,
}

impl Frame {
    fn boundary_frame() -> Frame {
        Frame {
            arg_stack: Vec::new(),
            locals: BTreeMap::new(),
            boundary: true,
        }
    }

    fn call_frame() -> Frame {
        Frame {
            arg_stack: Vec::new(),
            locals: BTreeMap::new(),
            boundary: false,
        }
    }
}

/// 挂起/预算耗尽时的保存位置（引擎 `JassInstance+0x20` pc ＋ 256 槽数组 ＋
/// 帧链 `+0x2860/64/68` 的产品面快照）。
///
/// E-0330 增补二 §3.4/§3.6：返回码 2／3／4 时引擎**保留** `[inst+0x20]` 与
/// 双帧（`F01–F05`/`P04–P06` 实测），续跑自保存位置起、不再跑 `<init>`。
/// 产品以本结构把三者一并搬进 [`crate::world_runtime::ai::AiThread`]。
#[derive(Debug, Clone, PartialEq)]
pub struct VmResumeState {
    /// 下一条指令字下标（保存时 pc 已越过触发挂起的 `0x15`）。
    pub pc: usize,
    /// 槽数组（256 项；实例级跨帧共享——续跑必须整体恢复）。
    pub slots: Vec<Slot>,
    /// 帧栈（`frames[0]`=运行边界帧）。
    pub frames: Vec<Frame>,
}

/// `StartThread` 子线程一次同步直跑的结果（`Init@0x6f891030` 尾 `Run` 的
/// 产出；引擎在 `Run` 内即处置返回码，产品因嵌套在 VM 内而把结果回抛给桥，
/// 由驱动在运行窗外补做排程）。
#[derive(Debug, Clone, PartialEq)]
pub struct SpawnedThreadExit {
    /// 子线程目标 code（＝`StartThread` 实参，进入字）。
    pub code: u32,
    /// 解释器返回码（`1/2/3/4/5/6/7`）。
    pub exit: u32,
    /// 返回码 ∈{2,3,4} 时的保存位置（其余为 `None`）。
    pub resume: Option<VmResumeState>,
}

/// 最小解释器：槽数组（Instance 级跨帧共享）、pc（字下标）、帧栈。
/// 增补L：帧栈模型（0x16/0x27/0x08 帧链）+symref 侧表+共享会话。
pub struct StreamVm<'a, 's, 'h> {
    words: &'a [u32],
    loaded: &'a LoadedStream,
    slots: Vec<Slot>,
    pc: usize,
    dispatched: u32,
    /// symref id→名（编译器 symbol_names 侧表）。
    symbol_names: Option<&'a [String]>,
    /// 帧栈（frames[0]=运行边界帧；0x16 压/0x27 弹——Instance +0x2860/64/68
    /// 侵入链表同位）。
    frames: Vec<Frame>,
    /// 跨函数会话（全局表+native 桥；'s=本次借用，'h=桥内在期）。
    session: Option<&'s mut VmSession<'h>>,
}

impl<'a, 's, 'h> StreamVm<'a, 's, 'h> {
    /// 从函数入口起跑（FUN_6f7f2940 尾参=节点+0x18 入口的产品面；入口=
    /// 0x03 头后的声明域首字；起跑即压运行边界帧=FUN_6f7f2940 同形）。
    pub fn new(words: &'a [u32], loaded: &'a LoadedStream, entry_word: usize) -> Self {
        // 槽域：引擎寻址 (r+2)*0x28+{0x18,0x1c,0x20}——+2 是 Instance 数组
        // 基对齐（0x50=2*0x28），操作数值即槽下标。
        StreamVm {
            words,
            loaded,
            slots: vec![Slot { kind: 0, value: 0 }; 256],
            pc: entry_word,
            dispatched: 0,
            symbol_names: None,
            frames: vec![Frame::boundary_frame()],
            session: None,
        }
    }

    /// 接 symref 侧表（编译器产物；缺省=符号解析失败面）。
    pub fn with_symbols(mut self, names: &'a [String]) -> Self {
        self.symbol_names = Some(names);
        self
    }

    /// 接执行会话（全局表+native 桥）。
    pub fn with_session(mut self, session: &'s mut VmSession<'h>) -> Self {
        self.session = Some(session);
        self
    }

    fn name_of(&self, symref: u32) -> Option<&str> {
        self.symbol_names
            .and_then(|n| n.get(symref as usize))
            .map(|s| s.as_str())
    }

    /// 串槽 id→内容（E-0211 增补R）：字面量域=symref 侧表、运行期域=
    /// core 串堆（id≥RUNTIME_STRING_BASE，经桥只读面）。
    fn string_text(&self, id: i32) -> Option<String> {
        if id >= RUNTIME_STRING_BASE {
            self.session
                .as_ref()
                .and_then(|s| s.bridge.as_ref().map(|b| &**b))
                .and_then(|b| b.runtime_string_text(id))
        } else {
            self.name_of(id as u32).map(str::to_string)
        }
    }

    /// 串数组写监视回调B 转发（E-0242：引擎 [Instance+0x28a0] 回调
    /// FUN_6f269860——产品经会话桥 [`NativeBridge::on_string_array_write`]
    /// 承载；无桥/默认实现=零监视面）。**C14（Z-3§2，2026-12-07）**：通知
    /// 调用点＝VM-attended 边界（引擎 0x12 通知同步内联、臂尾 jmp 派发环头
    /// ——无延迟队列），与 0x15 臂同构：桥调用返回后挂 [`Self::settle_native`]
    /// 续体泵（通知消费方臂内挂起的嵌套请求在泵内压边界帧跑完回填；无挂起
    /// 请求时泵直返零代价）。泵的槽结局对本通知无意义＝弃（通知无返回槽）。
    fn notify_string_array_write(&mut self, text: &str, replaced_out: bool) {
        if let Some(bridge) = self
            .session
            .as_deref_mut()
            .and_then(|s| s.bridge.as_deref_mut())
        {
            bridge.on_string_array_write(text, replaced_out);
        }
        let _ = self.settle_native(Ok(Slot { kind: 0, value: 0 }));
    }

    /// 预置槽（测试/装配面；装槽族未转录，外部按臂语义供给）。
    pub fn set_slot(&mut self, r: u8, kind: u8, value: i32) {
        self.slots[r as usize] = Slot { kind, value };
    }

    /// 读槽（对账面）。
    pub fn slot(&self, r: u8) -> Slot {
        self.slots[r as usize]
    }

    fn fetch(&mut self) -> Result<Instr, VmError> {
        let pair = self
            .words
            .get(self.pc..self.pc + 2)
            .and_then(|p| p.split_first().map(|(a, rest)| (*a, rest[0])));
        match pair {
            Some((w0, w1)) => {
                self.pc += 2;
                Ok(Instr::decode(w0, w1))
            }
            None => Err(VmError::Truncated { word: self.pc }),
        }
    }

    fn jump_to(&mut self, slot: u32) -> Result<(), VmError> {
        match self.loaded.jump_table.get(slot as usize).copied().flatten() {
            Some(word) => {
                self.pc = word;
                Ok(())
            }
            None => Err(VmError::JumpTargetMissing { slot }),
        }
    }

    fn exit(&self, code: u32, return_value: Option<i32>) -> VmExit {
        VmExit {
            code,
            return_value,
            dispatched: self.dispatched,
        }
    }

    /// 取保存位置（引擎 `[inst+0x20]`/槽数组/帧链三件——挂起与续跑的承载面）。
    pub fn save_state(&self) -> VmResumeState {
        VmResumeState {
            pc: self.pc,
            slots: self.slots.clone(),
            frames: self.frames.clone(),
        }
    }

    /// 装回保存位置（续跑：跳过 `<init>` 与函数入口，直接自保存 pc 起算）。
    pub fn restore_state(&mut self, state: &VmResumeState) {
        self.pc = state.pc;
        self.slots = state.slots.clone();
        self.frames = state.frames.clone();
    }

    /// 压一层调用帧（`FUN_6f7e2fa0` 首跑的「双帧」形——`F01` 实测边界帧
    /// `+0xb8=1` 与调用帧双压；`code≠0` 线程入口循此）。
    pub fn push_call_frame(&mut self) {
        self.frames.push(Frame::call_frame());
    }

    /// 运行至退出（op 预算=派发条数上限，引擎 instance+0x44 同位；计数=
    /// **每次调用独立**——引擎 FUN_6f7f1a20 预算为调用局部参，重入调用各持
    /// 各的）。frames[0] 边界帧即本次运行的完成哨。
    ///
    /// 入口清让步旗标（`inst+0x34/+0x38/+0x3c` 清零——S7.4），避免上一次
    /// 运行的挂起旗泄漏到本次。
    pub fn run(&mut self, op_limit: u32) -> Result<VmExit, VmError> {
        self.dispatched = 0;
        if let Some(bridge) = self
            .session
            .as_deref_mut()
            .and_then(|s| s.bridge.as_deref_mut())
        {
            bridge.clear_thread_yield();
            // VM 运行窗（native 臂内续体通道——E-0211 增补Z U1；无续体面的桥零改）。
            bridge.vm_attend(true);
        }
        let out = self.dispatch_loop(op_limit);
        if let Some(bridge) = self
            .session
            .as_deref_mut()
            .and_then(|s| s.bridge.as_deref_mut())
        {
            bridge.vm_attend(false);
        }
        out
    }

    /// 共享实例压边界帧跑单个进入字（独立派发计数＝FUN_6f7f1a20 调用局部计数
    /// 同形——重入排空与续体泵共用的唯一嵌套执行面；FUN_6f7e2fa0 双帧形的
    /// 边界帧半体）。op 预算＝[`CALL_SHELL_OP_LIMIT`]（C13 调码壳预算承载）。
    fn run_nested_entry(&mut self, entry: u32) -> Result<VmExit, VmError> {
        let saved_pc = self.pc;
        let saved_dispatched = self.dispatched;
        self.dispatched = 0;
        self.frames.push(Frame::boundary_frame());
        self.pc = entry as usize;
        let nested = self.dispatch_loop(CALL_SHELL_OP_LIMIT);
        self.frames.pop();
        self.pc = saved_pc;
        self.dispatched = saved_dispatched;
        nested
    }

    /// native 结局落定——续体泵（E-0211 增补Z U1）：桥在结构化拒内挂起嵌套请求
    /// 时，逐请求压边界帧跑进入字、结局回填续体，直到取尽。证据侧对应＝调码体
    /// `FUN_6f1da9a0`→`FUN_6f1bfac0`（同一 Instance、先清出参、EAX＝状态码；
    /// C13 全形注记见 [`CALL_SHELL_OP_LIMIT`]——`FUN_6f1bfac0` 的
    /// `[ebp+0x10]` 缓存槽＝**临时子 VM 缓存槽**（0x6f7e2f40 派生／0x6f7e3900
    /// 销，E-0330 G9 对合；增补Z Z5 旧读法「返串槽」勘误退役），产品＝逐调
    /// 新建实例无缓存槽，1/2/6 体内销面＝drop、0/3/4/7「留槽调用方 eval 尾
    /// 销」面无产品对位＝结构面差异登记）。
    fn settle_native(
        &mut self,
        ret: Result<Slot, NativeUnsupported>,
    ) -> Result<Slot, NativeUnsupported> {
        let mut ret = ret;
        loop {
            let entry = match self
                .session
                .as_deref_mut()
                .and_then(|s| s.bridge.as_deref_mut())
            {
                Some(b) => b.take_nested_call(),
                None => None,
            };
            let Some(entry) = entry else {
                return ret;
            };
            // Z5 门②：进入字非本程序函数＝句柄不解析→真且不调 VM。
            let outcome = if self
                .loaded
                .funcs
                .iter()
                .any(|f| f.entry_word == entry as usize)
            {
                NestedOutcome::Ran(self.run_nested_entry(entry))
            } else {
                NestedOutcome::Unreachable
            };
            ret = match self
                .session
                .as_deref_mut()
                .and_then(|s| s.bridge.as_deref_mut())
            {
                Some(b) => b.resume_nested(outcome),
                None => return ret,
            };
        }
    }

    /// 主派发环（run 与重入排空共用；预算按传入 `op_limit` 对 `dispatched`
    /// 门控——重入方负责计数保存/复位/恢复）。
    fn dispatch_loop(&mut self, op_limit: u32) -> Result<VmExit, VmError> {
        loop {
            if self.dispatched >= op_limit {
                return Ok(self.exit(EXIT_OP_LIMIT, None));
            }
            let i = self.fetch()?;
            self.dispatched += 1;
            let (a, b, c) = (i.a as usize, i.b as usize, i.c as usize);
            let (kb, vb) = (self.slots[b].kind, self.slots[b].value);
            let (kc, vc) = (self.slots[c].kind, self.slots[c].value);
            match i.op {
                OP_END => return Err(VmError::EndInStream { word: self.pc - 2 }),
                0x0c => {
                    // 字面量装槽：slot[a] = {型=b, 值=word1}。型 6（串）=
                    // symref 直载（发射侧 NodeString FUN_6f7e9fe0 定谳 imm=
                    // intern symref；引擎运行期经 FUN_6f7f1540 intern——体
                    // 未取，产品承载面=symref id，串比较语义不在本面）。
                    self.slots[a] = Slot {
                        kind: i.b,
                        value: i.imm as i32,
                    };
                }
                // 槽拷贝：三字段从 b 槽到 a 槽。
                0x0d => self.slots[a] = self.slots[b],
                // 布尔 and：双非零判定（b==0 ∨ c==0 → 0）。
                0x18 => self.slots[a] = bool_slot(vb != 0 && vc != 0),
                // 布尔 or：双零判定（b==0 ∧ c==0 → 0）。
                0x19 => self.slots[a] = bool_slot(vb != 0 || vc != 0),
                0x1a | 0x1b => {
                    // ==/!=：按 kind[b] 分派（5=FUN_6f03f960；6=串引用
                    // FUN_6f7eda90+FUN_6f050c90；8=非零等价；他=整值直比）。
                    let eq = match kb {
                        slot_kind::REAL => {
                            // FUN_6f03f960：|a−b| < DAT_6fb59398（实测
                            // 0x3a83126f=0.001f）——非位相等，容差比较。
                            let (fb, fc) = (f32::from_bits(vb as u32), f32::from_bits(vc as u32));
                            (fb - fc).abs() < REAL_EQ_EPSILON
                        }
                        slot_kind::STRING => {
                            // FUN_6f050c90=串对象指针等（intern 同对象）；
                            // 产品=symref id 等价（编译器字面量 intern 同串
                            // 同 id——intern 语义同构）。运行期拼接串未建
                            // （串堆沿留）。
                            vb == vc
                        }
                        slot_kind::BOOLEAN => (vb != 0) == (vc != 0),
                        _ => vb == vc,
                    };
                    self.slots[a] = bool_slot(if i.op == 0x1a { eq } else { !eq });
                }
                0x1c..=0x1f => {
                    // <=/>=/</>：kind[b]==4 整比，否则浮直比（四臂无助手；
                    // 0x1c: b<=c；0x1d: c<=b；0x1e: b<c；0x1f: c<b）。
                    let res = if kb == slot_kind::INTEGER {
                        match i.op {
                            0x1c => vb <= vc,
                            0x1d => vc <= vb,
                            0x1e => vb < vc,
                            _ => vc < vb,
                        }
                    } else {
                        let (fb, fc) = (f32::from_bits(vb as u32), f32::from_bits(vc as u32));
                        match i.op {
                            0x1c => fb <= fc,
                            0x1d => fc <= fb,
                            0x1e => fb < fc,
                            _ => fc < fb,
                        }
                    };
                    self.slots[a] = bool_slot(res);
                }
                0x20 => {
                    // 加：kind[b]∈{4,5} 时按 kind[c]：4=整加（结果型=
                    // kind[b]）、5=FUN_6f0529d0；否则 6+6=串拼接；余=不存。
                    if kb == slot_kind::INTEGER || kb == slot_kind::REAL {
                        match kc {
                            slot_kind::INTEGER => {
                                self.slots[a] = Slot {
                                    kind: kb,
                                    value: vc.wrapping_add(vb),
                                };
                            }
                            slot_kind::REAL => {
                                // FUN_6f0529d0=IEEE-754 binary32 软加（尾数
                                // 对齐+移位）——产品=宿主 f32 同标准语义。
                                self.slots[a] = Slot {
                                    kind: kb,
                                    value: (f32::from_bits(vb as u32) + f32::from_bits(vc as u32))
                                        .to_bits()
                                        as i32,
                                };
                            }
                            _ => {}
                        }
                    } else if kb == slot_kind::STRING && kc == slot_kind::STRING {
                        // 增补R：拼接驱动 FUN_6f050d30（lhs 空→copy rhs/rhs
                        // 空→保 lhs——""+x=x 幂等）→FUN_6f051130 栈缓冲拼接
                        // →intern（6f0510b0 查建对）。**intern 表=字面量串表
                        // 同体**⇒ 产物先查字面量域（同串同 id），新内容经桥
                        // 入 core 串堆取 RUNTIME_STRING_BASE 起 id（2026-12-11
                        // 堆迁 core——native 返回串同堆同 id 域）；引擎 4100B
                        // 栈缓冲上限=UB 域不复制（注记）。无会话桥=结构化拒。
                        let b_text = self.string_text(vb);
                        let c_text = self.string_text(vc);
                        let (Some(b_text), Some(c_text)) = (b_text, c_text) else {
                            return Err(VmError::UnresolvedSymbol {
                                op: i.op,
                                symref: a as u32,
                            });
                        };
                        let combined = format!("{b_text}{c_text}");
                        let literal = self
                            .symbol_names
                            .and_then(|names| names.iter().position(|n| n == &combined))
                            .map(|idx| idx as i32);
                        let id = match literal {
                            Some(id) => id,
                            None => {
                                let Some(bridge) =
                                    self.session.as_mut().and_then(|s| s.bridge.as_deref_mut())
                                else {
                                    return Err(unsupported(
                                        i.op,
                                        0x6f05_0d30,
                                        "串拼接臂（无执行会话）",
                                    ));
                                };
                                bridge.intern_string(&combined)
                            }
                        };
                        self.slots[a] = Slot {
                            kind: slot_kind::STRING,
                            value: id,
                        };
                    }
                }
                0x21 => match kc {
                    // 减：按 kind[c]；4=整减（b-c，结果型=kind[b]）、
                    // 5=FUN_6f0528b0；余=不存。
                    slot_kind::INTEGER => {
                        self.slots[a] = Slot {
                            kind: kb,
                            value: vb.wrapping_sub(vc),
                        };
                    }
                    slot_kind::REAL => {
                        // FUN_6f0528b0=软减（右操作数符号位翻转后软加）。
                        self.slots[a] = Slot {
                            kind: kb,
                            value: (f32::from_bits(vb as u32) - f32::from_bits(vc as u32)).to_bits()
                                as i32,
                        };
                    }
                    _ => {}
                },
                0x22 => {
                    // 乘：按 kind[c]；4=整乘、5=FUN_6f0527e0、余=值 0
                    // （结果型恒=kind[b]）。
                    let value = match kc {
                        slot_kind::INTEGER => vb.wrapping_mul(vc),
                        slot_kind::REAL => {
                            // FUN_6f0527e0=软乘（定点尾数积+指数和）。
                            (f32::from_bits(vb as u32) * f32::from_bits(vc as u32)).to_bits() as i32
                        }
                        _ => 0,
                    };
                    self.slots[a] = Slot { kind: kb, value };
                }
                0x23 => {
                    // 除：按 kind[c]；4=除数 0→返回码 7，否则整除；5=除数
                    // ==DAT_6fbb81d4（.data BSS 尾运行期置值，除零除数
                    // 〔0.0f 推定〕）→7（判定先行），否则 FUN_6f052af0；
                    // 余=值 0（结果型恒=kind[b]）。
                    let value = match kc {
                        slot_kind::INTEGER => {
                            if vc == 0 {
                                return Ok(self.exit(EXIT_DIV_BY_ZERO, None));
                            }
                            vb.wrapping_div(vc)
                        }
                        slot_kind::REAL => {
                            if f32::from_bits(vc as u32) == 0.0f32 {
                                return Ok(self.exit(EXIT_DIV_BY_ZERO, None));
                            }
                            // FUN_6f052af0：位同（含 ±0/相等）→恰 1.0f；
                            // 否则 b × 引擎近似倒数(c)（FUN_6f053ff0 表法——
                            // 非 IEEE 除的舍入差按位保留）。
                            if vb == vc {
                                0x3f80_0000u32 as i32
                            } else {
                                let r = recip_approx(vc as u32);
                                (f32::from_bits(vb as u32) * f32::from_bits(r)).to_bits() as i32
                            }
                        }
                        _ => 0,
                    };
                    self.slots[a] = Slot { kind: kb, value };
                }
                0x24 => {
                    // 模：仅 kind[c]==4 且模数非 0；余（含模数 0）=值 0
                    // （与 0x23 除零→7 不对称；结果型恒=kind[b]）。
                    let value = if kc == slot_kind::INTEGER && vc != 0 {
                        vb.wrapping_rem(vc)
                    } else {
                        0
                    };
                    self.slots[a] = Slot { kind: kb, value };
                }
                0x25 => {
                    // 取负（a 槽原位）：4=负；5=符号位异或 0x80000000。
                    let s = self.slots[a];
                    let value = match s.kind {
                        slot_kind::INTEGER => s.value.wrapping_neg(),
                        slot_kind::REAL => (s.value as u32 ^ 0x8000_0000) as i32,
                        _ => s.value,
                    };
                    self.slots[a] = Slot {
                        kind: s.kind,
                        value,
                    };
                }
                0x26 => {
                    // 逻辑非（a 槽原位）：值<1→1（型不动）。
                    let s = self.slots[a];
                    self.slots[a] = Slot {
                        kind: s.kind,
                        value: i32::from(s.value < 1),
                    };
                }
                // 返回：边界帧→整次运行完成（引擎帧 +0xb8≠0 支：*out=槽 0
                // 值后返 1；C13 位型钉＝0x6f7f284c `mov eax,[ebx+0x70]`＋
                // `mov [ecx],eax`＝**帧槽 0 值 dword 原样单字透传、型字不写、
                // 无布尔钳制**〔G1.ret_arm；emu H1.bool_true/false/nonstd：
                // imm=1/0/7→*out=1/0/7〕——JASS 布尔 1/0 位型由编译器字面量
                // 发射保证，VM 全链不归一）；否则弹帧+自调用方栈弹返回地址槽
                // （FUN_6f7f2fb0：depth−1 读 {+0x18,+0x1c,+0x20}）→pc=值
                // （字下标；引擎=展平基+值*4）。局部表随帧弃（引擎侧引用计数
                // 拆除=FUN_6f7ec780/4b0，产品无引用计数=drop）。
                0x27 => {
                    let boundary = self.frames.last().is_some_and(|f| f.boundary);
                    if boundary {
                        return Ok(self.exit(EXIT_COMPLETED, Some(self.slots[0].value)));
                    }
                    self.frames.pop();
                    let ret = match self.frames.last_mut() {
                        Some(caller) => caller.arg_stack.pop(),
                        None => return Ok(self.exit(EXIT_COMPLETED, Some(self.slots[0].value))),
                    };
                    match ret {
                        Some(slot) => {
                            self.pc = slot.value as usize;
                        }
                        None => return Ok(self.exit(EXIT_COMPLETED, Some(self.slots[0].value))),
                    }
                }
                0x29 => {
                    // 条件跳转：a 槽值非 0→跳 word1 槽号。
                    if self.slots[a].value != 0 {
                        self.jump_to(i.imm)?;
                    }
                }
                0x2a => {
                    // 条件跳转：a 槽值==0→跳。
                    if self.slots[a].value == 0 {
                        self.jump_to(i.imm)?;
                    }
                }
                // 无条件跳转（case 2 与 0x2b 同臂）。
                0x02 | 0x2b => self.jump_to(i.imm)?,
                0x05 | 0x06 | 0x07 => {
                    // 变量声明：0x05/0x06 局部（0x05 引擎先 FUN_6f7e5820 探
                    // 存在——探针用途未取证，产品=覆盖插入）/0x07 全局；
                    // {a=声明型, word1=symref}；FUN_6f7e2c30 建 {名,型,值 0}
                    // ——未初始化直至写。局部落**当前帧**表（帧 +0x94 内嵌）。
                    let Some(name) = self.name_of(i.imm).map(|s| s.to_string()) else {
                        return Err(VmError::UnresolvedSymbol {
                            op: i.op,
                            symref: i.imm,
                        });
                    };
                    let cell = VarCell {
                        kind: i.a,
                        value: 0,
                        initialized: false,
                        array: None,
                    };
                    if i.op == 0x07 {
                        let Some(session) = self.session.as_deref_mut() else {
                            return Err(VmError::NativeBridgeMissing {
                                name: format!("全局表会话缺位：{name}"),
                            });
                        };
                        session.globals.insert(name, cell);
                    } else {
                        let Some(frame) = self.frames.last_mut() else {
                            return Ok(self.exit(EXIT_ERROR, None));
                        };
                        frame.locals.insert(name, cell);
                    }
                }
                0x08 => {
                    // 形参声明（FUN_6f7e9cc0 发射体——NodeParam vt+8 vtable
                    // 直证）：{a=型, b=栈距, word1=symref}；值=**调用方帧**
                    // 实参栈 `[depth−b]`（帧链 +4——实参不搬移、返回地址槽
                    // 在栈顶故 b 含其计数）；声明落当前帧局部表（初始化=真）。
                    // 引擎侧无调用方帧/越界=空指针算术 UB——产品并轨码 6。
                    let Some(name) = self.name_of(i.imm).map(|s| s.to_string()) else {
                        return Err(VmError::UnresolvedSymbol {
                            op: i.op,
                            symref: i.imm,
                        });
                    };
                    let n = self.frames.len();
                    let value = if n >= 2 {
                        let caller = &self.frames[n - 2];
                        let idx = caller.arg_stack.len().wrapping_sub(b);
                        match caller.arg_stack.get(idx) {
                            Some(slot) => slot.value,
                            None => return Ok(self.exit(EXIT_ERROR, None)),
                        }
                    } else {
                        return Ok(self.exit(EXIT_ERROR, None));
                    };
                    let Some(frame) = self.frames.last_mut() else {
                        return Ok(self.exit(EXIT_ERROR, None));
                    };
                    frame.locals.insert(
                        name,
                        VarCell {
                            kind: i.a,
                            value,
                            initialized: true,
                            array: None,
                        },
                    );
                }
                0x0b => {
                    // 弹 a 个实参（当前帧 frame+0x8c -= a——0x16 恢复后
                    // 调用方自清实参）。
                    let Some(frame) = self.frames.last_mut() else {
                        return Ok(self.exit(EXIT_ERROR, None));
                    };
                    let keep = frame.arg_stack.len().saturating_sub(a);
                    frame.arg_stack.truncate(keep);
                }
                0x0e => {
                    // 变量读：局部优先全局回落；未初始化（+0x18==0）→码 6；
                    // 名不在任一表=引擎 null 解引用面——产品并轨码 6。
                    let Some(name) = self.name_of(i.imm).map(|s| s.to_string()) else {
                        return Err(VmError::UnresolvedSymbol {
                            op: i.op,
                            symref: i.imm,
                        });
                    };
                    let cell = self
                        .frames
                        .last()
                        .and_then(|f| f.locals.get(&name))
                        .or_else(|| self.session.as_deref().and_then(|s| s.globals.get(&name)))
                        .cloned();
                    match cell {
                        Some(c) if c.initialized => {
                            self.slots[a] = Slot {
                                kind: i.b,
                                value: c.value,
                            };
                        }
                        _ => return Ok(self.exit(EXIT_ERROR, None)),
                    }
                }
                0x11 => {
                    // 变量写：node ← slot a 值。引擎 null 重铸站（E-0211 增补
                    // K⑥ §3：committed(+0x18)==2→param=entry+0x1c 声明型→
                    // FUN_6f7ec660(param, slot+0x20, ctx)——J3-126 对合）：
                    // 本侧两相模型下等价承载——cell.kind=声明型（0x05/0x06/0x07
                    // 声明 a 域）、值原样写入 initialized=true；读侧 0x0e 以
                    // 指令 b 域（编译期声明型）回装槽型⇒null 写后读出即声明
                    // 型+值 0，与引擎「committed 2→声明型重铸」观察等价（值
                    // 域零型检查一路直读同形）。C14 时位注记（Z-3§2
                    // G2.c11_order）：引擎 0x11 臂＝槽两相写 FUN_6f7ec660
                    // （0x6f7f1d9d）**先于** pair A 名查（0x6f7f1dcd）、尾
                    // 0x6f7f1dcf jmp 派发环头＝写先于名查激发同形；产品
                    // pair A 名查面无承载（E-0242 U-VE-3 沿留——串线写监视
                    // 整线无产品调用方）＝本臂纯写零通知（登记不建）。
                    let Some(name) = self.name_of(i.imm).map(|s| s.to_string()) else {
                        return Err(VmError::UnresolvedSymbol {
                            op: i.op,
                            symref: i.imm,
                        });
                    };
                    let value = self.slots[a].value;
                    let in_locals = self
                        .frames
                        .last()
                        .is_some_and(|f| f.locals.contains_key(&name));
                    if in_locals {
                        let Some(frame) = self.frames.last_mut() else {
                            return Ok(self.exit(EXIT_ERROR, None));
                        };
                        let Some(cell) = frame.locals.get_mut(&name) else {
                            return Ok(self.exit(EXIT_ERROR, None));
                        };
                        cell.value = value;
                        cell.initialized = true;
                    } else if let Some(session) = self.session.as_deref_mut() {
                        let cell = session.globals.entry(name).or_insert(VarCell {
                            kind: 0,
                            value: 0,
                            initialized: false,
                            array: None,
                        });
                        cell.value = value;
                        cell.initialized = true;
                    } else {
                        return Err(VmError::NativeBridgeMissing {
                            name: format!("变量写无会话：{name}"),
                        });
                    }
                }
                0x10 => {
                    // 数组元素读（解释器 case 0x10：symref→变量双查〔帧局部
                    // 优先全局〕；存储 null→值 0；否则 FUN_6f7ed050(槽 b 值)
                    // =容量界内取〔越界→0〕）；slot[a]={型=c, 值}。
                    let Some(name) = self.name_of(i.imm).map(|s| s.to_string()) else {
                        return Err(VmError::UnresolvedSymbol {
                            op: i.op,
                            symref: i.imm,
                        });
                    };
                    let cell = self
                        .frames
                        .last()
                        .and_then(|f| f.locals.get(&name))
                        .or_else(|| self.session.as_deref().and_then(|s| s.globals.get(&name)));
                    let value = match cell {
                        Some(c) => match &c.array {
                            Some(arr) => {
                                arr.get(self.slots[b].value as usize).copied().unwrap_or(0)
                            }
                            None => 0,
                        },
                        None => return Ok(self.exit(EXIT_ERROR, None)),
                    };
                    self.slots[a] = Slot { kind: i.c, value };
                }
                0x12 => {
                    // 数组元素写（解释器 case 0x12：**a=索引槽 b=值槽**——
                    // 与 NodeSet 发射体对合〔J3 摘要「arr[b]←a」a/b 倒置勘误〕；
                    // FUN_6f7f1470(idx+1,1) 惰性生长存储→FUN_6f7ec6c0(idx,值)
                    // 写入。**串数组写监视（E-0242）**：值变化（旧值≠新值）
                    // ∧元素型==0xc〔串，型域 9..0xc 门内——zeroscan asm 窗
                    // 0x6F7F1E7B/0x6F7F1EEC 双站〕时前置回调B(旧串,EDX=1)
                    // →存→后置(新串,EDX=0)；句柄型 0xb 引用计数臂
                    // （FUN_6f7ec9b0/6f7edb10）不在本面；case 0x11 标量写
                    // 只回调A=不激发（负观察）。
                    //
                    // **C14 通知时位（Z-3§2 G2 全序，2026-12-07 消费）**：引擎
                    // 0x12 臂＝changed 门（0x6f7f1e6d `cmp edx,eax;setne`）
                    // →前置 RELEASE(旧)（0x6f7f1e79..ecf）→元素写原语
                    // FUN_6f7ec6e0（0x6f7f1ecf..eda）→未变化 `je 0x6f7f1c3a`
                    // 直接回派发环（**只写零通知**）→后置 RETAIN(新)
                    // （0x6f7f1eea..f1a）→新键名查 pair A（0x6f7f1f3e..f63）
                    // →臂尾 0x6f7f1f63 `jmp 0x6f7f1c3a`＝派发环头（pc 于
                    // 0x6f7f1c3d inc）——**通知同步内联：解释器无延迟队列/
                    // 续体泵概念**，通知调用链内的嵌套 VM 执行（名查→路由→
                    // fire→动作环→0x16）同步完成后原地续跑下一条指令。产品
                    // 对应＝通知调用点为 VM-attended 边界（与 0x15 臂同构）：
                    // 续体泵挂通知调用返回后（见
                    // [`Self::notify_string_array_write`]）；新键名查 pair A
                    // 面产品无承载（E-0242 U-VE-3 沿留）。
                    let Some(name) = self.name_of(i.imm).map(|s| s.to_string()) else {
                        return Err(VmError::UnresolvedSymbol {
                            op: i.op,
                            symref: i.imm,
                        });
                    };
                    let idx = self.slots[a].value as usize;
                    let value = self.slots[b].value;
                    // 监视门读侧（存前）：元素声明型+旧元素（双查同 0x10——
                    // 局部优先全局；元素缺席=引擎存储 null 面）。
                    let (declared_kind, old_elem) = self
                        .frames
                        .last()
                        .and_then(|f| f.locals.get(&name))
                        .or_else(|| self.session.as_deref().and_then(|s| s.globals.get(&name)))
                        .map(|c| (c.kind, c.array.as_ref().and_then(|a| a.get(idx)).copied()))
                        .unwrap_or((0, None));
                    // 值变化门：旧值≠新值（引擎指针比——intern 同构下 id
                    // 等价内容等价，增补R 不变量注记）∧类型门：声明型==串。
                    let old_raw = old_elem.unwrap_or(0);
                    let watch = declared_kind == slot_kind::STRING && old_raw != value;
                    if watch {
                        // 前置（存前）：旧串替换出=1（ECX=旧串值）。元素缺席
                        // （引擎旧值 0=null）的名查行为未取证（U-VE-1）——
                        // 不可解析零通知，沿留注记。
                        if old_elem.is_some() {
                            if let Some(text) = self.string_text(old_raw) {
                                self.notify_string_array_write(&text, true);
                            }
                        }
                    }
                    let in_locals = self
                        .frames
                        .last()
                        .is_some_and(|f| f.locals.contains_key(&name));
                    if in_locals {
                        let Some(frame) = self.frames.last_mut() else {
                            return Ok(self.exit(EXIT_ERROR, None));
                        };
                        let Some(cell) = frame.locals.get_mut(&name) else {
                            return Ok(self.exit(EXIT_ERROR, None));
                        };
                        let arr = cell.array.get_or_insert_with(Vec::new);
                        if idx >= arr.len() {
                            arr.resize(idx + 1, 0);
                        }
                        arr[idx] = value;
                    } else if let Some(session) = self.session.as_deref_mut() {
                        let cell = session.globals.entry(name).or_insert(VarCell {
                            kind: 0,
                            value: 0,
                            initialized: false,
                            array: None,
                        });
                        let arr = cell.array.get_or_insert_with(Vec::new);
                        if idx >= arr.len() {
                            arr.resize(idx + 1, 0);
                        }
                        arr[idx] = value;
                    } else {
                        return Err(VmError::NativeBridgeMissing {
                            name: format!("数组写无会话：{name}"),
                        });
                    }
                    if watch {
                        // 后置（存后）：新串写入=0（ECX=新串值）。
                        if let Some(text) = self.string_text(value) {
                            self.notify_string_array_write(&text, false);
                        }
                    }
                }
                0x13 => {
                    // 实参压栈（槽 a；FUN_6f7f30c0 槽有效性检查==0→码 6——
                    // 两相写模型下型 0=未初始化；压当前帧 +0xc 栈）。
                    if self.slots[a].kind == 0 {
                        return Ok(self.exit(EXIT_ERROR, None));
                    }
                    let Some(frame) = self.frames.last_mut() else {
                        return Ok(self.exit(EXIT_ERROR, None));
                    };
                    frame.arg_stack.push(self.slots[a]);
                }
                0x14 => {
                    // 形参出栈到槽 a（当前帧循环栈）。
                    let popped = self.frames.last_mut().and_then(|f| f.arg_stack.pop());
                    match popped {
                        Some(s) => self.slots[a] = s,
                        None => return Ok(self.exit(EXIT_ERROR, None)),
                    }
                }
                0x0f => {
                    // 函数引用装槽（解释器 case 0xf：FUN_6f7e04a0(symref)→
                    // FUN_6f7efbb0(名)→节点+0x18=FuncAddr 进入字；
                    // slot[a]={型:3, 值:进入字}——FUN_6f7ec660(3,进入字,0)）。
                    // 名不在编译登记表=引擎侧 null 解引用 UB——产品结构化。
                    let Some(name) = self.name_of(i.imm).map(|s| s.to_string()) else {
                        return Err(VmError::UnresolvedSymbol {
                            op: i.op,
                            symref: i.imm,
                        });
                    };
                    let Some(target) = self
                        .loaded
                        .funcs
                        .iter()
                        .find(|f| f.name.as_deref() == Some(name.as_str()))
                    else {
                        return Err(VmError::UnknownFunction { name });
                    };
                    let entry = target.entry_word as i32;
                    self.slots[a] = Slot {
                        kind: slot_kind::CODE,
                        value: entry,
                    };
                }
                0x16 => {
                    // JASS 函数调用（FUN_6f7f1810）：名查→FuncAddr 进入字；
                    // 返回地址槽 {型:1, 值:pc 字下标} 压**当前帧**实参栈
                    // （FUN_6f7f3020(offset,1)→3100 压三元组）；新帧（实参
                    // 栈空+局部表新+非边界）入栈；pc=进入字。槽 0=返回值
                    // 寄存器（Instance 级共享，被调方写/调用方读）。
                    let Some(name) = self.name_of(i.imm).map(|s| s.to_string()) else {
                        return Err(VmError::UnresolvedSymbol {
                            op: i.op,
                            symref: i.imm,
                        });
                    };
                    let Some(target) = self
                        .loaded
                        .funcs
                        .iter()
                        .find(|f| f.name.as_deref() == Some(name.as_str()))
                    else {
                        return Err(VmError::UnknownFunction { name });
                    };
                    let entry = target.entry_word;
                    let ret_slot = Slot {
                        kind: 1,
                        value: self.pc as i32,
                    };
                    if let Some(frame) = self.frames.last_mut() {
                        frame.arg_stack.push(ret_slot);
                    }
                    self.frames.push(Frame::call_frame());
                    self.pc = entry;
                }
                0x15 => {
                    // native 调用：word1=symref→名→桥查 argc/返回型；实参
                    // 自栈顶弹 argc 个；返回值→槽 0（型=桥注册返回型）。
                    let Some(name) = self.name_of(i.imm).map(|s| s.to_string()) else {
                        return Err(VmError::UnresolvedSymbol {
                            op: i.op,
                            symref: i.imm,
                        });
                    };
                    let Some(session) = self.session.as_deref_mut() else {
                        return Err(VmError::NativeBridgeMissing { name });
                    };
                    let Some((argc, ret_kind)) = session
                        .bridge
                        .as_deref()
                        .and_then(|b| b.info(&name))
                        .map(|(ac, rk)| (ac as usize, rk))
                    else {
                        return Err(VmError::NativeUnknown { name });
                    };
                    let arg_source = match self.frames.last_mut() {
                        Some(frame) => &mut frame.arg_stack,
                        None => return Ok(self.exit(EXIT_ERROR, None)),
                    };
                    let start = arg_source.len().saturating_sub(argc);
                    let args: Vec<Slot> = arg_source.split_off(start);
                    let ret = match session.bridge.as_deref_mut() {
                        Some(b) => b.try_call(&name, &args),
                        None => return Err(VmError::NativeBridgeMissing { name }),
                    };
                    // 续体泵先行（臂内挂起的嵌套请求在此落定——E-0211 增补Z U1）。
                    let ret = self.settle_native(ret);
                    let ret = match ret {
                        Ok(slot) => slot,
                        Err(e) => {
                            return Err(VmError::NativeUnsupported {
                                name: e.name,
                                what: e.what,
                                anchor: e.anchor,
                            })
                        }
                    };
                    self.slots[0] = Slot {
                        kind: ret_kind,
                        value: ret.value,
                    };
                    // 0x15 收尾：同步重入排空（增补M：TriggerExecute 动作环
                    // FUN_6f27a5e0——逐动作节点虚调槽 7=同步执行 JASS 函数；
                    // 产品协议=桥在 call 内登记待执行进入字，VM 于 0x15 返回
                    // 后立即逐个压边界帧跑完——时序=引擎形〔动作 native 先于
                    // 0x15 后续指令〕。每次重入独立 op 预算与计数=
                    // FUN_6f7f1a20 调用局部计数同形；嵌套非码 1→中止排空
                    // 原样返回（动作环失败传播未取证——保守面沿留）。
                    let pending: Vec<u32> = match self.session.as_deref_mut() {
                        Some(s) => s
                            .bridge
                            .as_deref_mut()
                            .map(|b| b.take_reentrant_calls())
                            .unwrap_or_default(),
                        None => Vec::new(),
                    };
                    for entry in pending {
                        // 逐条围栏（宿主界定逐动作的上下文窗——ctx 槽 2，增补Z U4）。
                        if let Some(bridge) = self
                            .session
                            .as_deref_mut()
                            .and_then(|s| s.bridge.as_deref_mut())
                        {
                            bridge.reentrant_run_begin(entry);
                        }
                        let nested = self.run_nested_entry(entry);
                        if let Some(bridge) = self
                            .session
                            .as_deref_mut()
                            .and_then(|s| s.bridge.as_deref_mut())
                        {
                            bridge.reentrant_run_end();
                        }
                        match nested {
                            Ok(exit) if exit.code == EXIT_COMPLETED => {}
                            other => return other,
                        }
                    }
                    // 0x15 收尾②：子线程同步直跑（`StartThread@0x6f89dc10`→
                    // `Init@0x6f891030` 尾 `Run` 的嵌套形——S01–S04：子实例
                    // 独立 pc/槽数组/帧栈，共享父代码、全局表与 `<init>`；
                    // 嵌套严格栈式，内层跑完才回外层）。退出顺序天然逆序＝
                    // 引擎「先内后外」同形；子线程返回码不向父传播（引擎
                    // `Init` 直调 `Run` 后丢弃），但 ∈{2,3,4} 的保存位置与
                    // 返回码回抛给桥，由驱动在运行窗外补做排程。
                    loop {
                        let child = match self
                            .session
                            .as_deref_mut()
                            .and_then(|s| s.bridge.as_deref_mut())
                        {
                            Some(b) => b.next_spawned_thread(),
                            None => None,
                        };
                        let Some(entry) = child else { break };
                        let saved_pc = self.pc;
                        let saved_dispatched = self.dispatched;
                        let saved_slots = std::mem::take(&mut self.slots);
                        let saved_frames = std::mem::take(&mut self.frames);
                        self.slots = vec![Slot { kind: 0, value: 0 }; 256];
                        self.frames = vec![Frame::boundary_frame()];
                        self.pc = entry as usize;
                        self.dispatched = 0;
                        let nested = self.dispatch_loop(crate::script_runtime::boot::BOOT_OP_LIMIT);
                        let child_exit = match &nested {
                            Ok(e) => e.code,
                            Err(_) => EXIT_ERROR,
                        };
                        let child_state = self.save_state();
                        // 复原父实例（帧栈/槽/pc/计数四件整体换回）。
                        self.pc = saved_pc;
                        self.dispatched = saved_dispatched;
                        self.slots = saved_slots;
                        self.frames = saved_frames;
                        let resumable =
                            matches!(child_exit, EXIT_OP_LIMIT | EXIT_SUSPEND | EXIT_SYNC_WAIT);
                        if let Some(bridge) = self
                            .session
                            .as_deref_mut()
                            .and_then(|s| s.bridge.as_deref_mut())
                        {
                            bridge.finish_spawned_thread();
                            bridge.record_spawned_exit(SpawnedThreadExit {
                                code: entry,
                                exit: child_exit,
                                resume: resumable.then_some(child_state),
                            });
                            // 子线程的让步旗标不向父传播（引擎两实例分立）。
                            bridge.clear_thread_yield();
                        }
                        if let Err(e) = nested {
                            return Err(e);
                        }
                    }
                    // 0x15 收尾③：让步旗标判定（S7.4：`+0x34`→3、`+0x3c`→4
                    // ——此时 pc 已定位于 `0x15` 的下一条指令，帧栈为排空后
                    // 状态，二者随返回码一并保留）。
                    let pending_yield = match self
                        .session
                        .as_deref_mut()
                        .and_then(|s| s.bridge.as_deref_mut())
                    {
                        Some(b) => b.take_thread_yield(),
                        None => None,
                    };
                    match pending_yield {
                        Some(ThreadYield::Suspend) => return Ok(self.exit(EXIT_SUSPEND, None)),
                        Some(ThreadYield::SyncWait) => return Ok(self.exit(EXIT_SYNC_WAIT, None)),
                        None => {}
                    }
                }
                0x17 => {
                    let slot = &mut self.slots[a];
                    if slot.kind == 4 {
                        slot.value =
                            crate::math::softfloat::int_to_f32(slot.value).to_bits() as i32;
                        slot.kind = 5;
                    }
                }
                op if engine_has_arm(op) => {
                    return Err(unsupported(
                        op,
                        FN_INTERPRETER,
                        "引擎有臂未转录（装载/装槽/全局写/调用/循环族——证据未闭合）",
                    ));
                }
                // 引擎 switch 无该臂=直落空操作（0x04 声明域终止字、0x28
                // 参数记录等）。
                _ => {}
            }
        }
    }
}
