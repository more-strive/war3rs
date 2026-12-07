//! 软浮点 ABI 族（E-0250 增补三消费；FUN_6f0527e0 家族位级转录；纯消费零新
//! 取证，2026-11-17）。
//!
//! 2026-12-07 架构刀 R3：自 `world_runtime/softfloat.rs` 迁入本层，**内容逐字
//! 不变**（只加本注）。原位置保留 `pub use` 兼容，故 49 个消费方零改动。
//! 迁移原因＝`render/vstream_station.rs` 消费 `soft_add`/`soft_mul`，使渲染层
//! 反向依赖世界层内部模块；中立算术不该由任一侧持有。
//!
//! 全族=**截断式软浮点**：尾数 24/25 位窗、AND 截断无舍入位、变移位归一——
//! 跨机确定性算术族，无 IEEE RN（asm 全转录在 `evidence/parsers/_dump/
//! e0250-c3/asm_6f05*.txt` 与 `_dump/e0250-d1/asm_6f05*.txt`）。分支面：
//! 尾数域零（精确 2 的幂）→指数合成臂；指数域零（零/真次正规）→0（mul）或
//! 对侧直取（add/sub）。RCP 表 0x6f952fc0=1025×u32 共享词插值（asm
//! `[EDX*4]` 字粒度——摘要【一】「idx*8」步距读法系笔误，asm 为准）。
//!
//! 勘误注（登记归 E-0250 档）：sub 大值直胜门=指数差 ≥23<<23（asm 比较数
//! 0x0B800000=23<<23；摘要「184<<23」系 0x0B800000 误读）。

/// 近似倒数插值表（0x6f952fc0 起 1025×u32；`rcp_table_0x6f952fc0.hex` 直读
/// 转录；w[idx]=base、w[idx+1]=slope 共享词插值）。与 `script_runtime::
/// vm_exec::RECIP_TABLE` 同址同源（JASS real 除表=同一物理表；tests 锁定
/// 全量相等）。
const RCP_TABLE: [u32; 1025] = [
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

/// 指数域 ≥1 掩码门（`LEA EAX,[v+0xff800000]; SAR 31; NOT`）：v 指数域 ≥1 →
/// 0xffffffff，指数域 0（含溢出为 0 形）→ 0（结果冲零）。
fn exp_nonzero_mask(v: u32) -> u32 {
    !(((v.wrapping_add(0xff80_0000)) as i32) >> 31) as u32
}

/// FUN_6f0527e0 软浮点乘（截断式）。
///
/// 主臂：24 位有效数（隐位<<8 至 bit31）MUL 取高 32、bit31 进位变移位、
/// `>>7` 归位、`&0x7fffff` 截断；指数=ea+eb−0x3f800000+进位。尾数域零→
/// 指数合成臂（`exp | ma | mb | sign`）；指数域零→0。掩码门取**进位前**
/// 指数和（asm LEA 先于 ADD ECX,ESI）。
pub fn soft_mul(a: f32, b: f32) -> f32 {
    let ab = a.to_bits();
    let bb = b.to_bits();
    let sign = (ab ^ bb) & 0x8000_0000;
    let ea = ab & 0x7f80_0000;
    let eb = bb & 0x7f80_0000;
    let ma = ab & 0x007f_ffff;
    let mb = bb & 0x007f_ffff;
    if ma == 0 || mb == 0 {
        if ea == 0 || eb == 0 {
            return 0.0;
        }
        let exp = ea.wrapping_add(eb).wrapping_add(0xc080_0000);
        let r = exp | ma | mb | sign;
        return f32::from_bits(r & exp_nonzero_mask(exp));
    }
    let sa = 0x8000_0000u32 | (ma << 8);
    let sb = 0x8000_0000u32 | (mb << 8);
    let prod = u64::from(sa) * u64::from(sb);
    let exp_sum = ea.wrapping_add(eb).wrapping_add(0xc080_0000);
    let mut high = (prod >> 32) as u32;
    let carry = high >> 31;
    high >>= carry;
    high >>= 7;
    let mant = high & 0x007f_ffff;
    let exp = exp_sum.wrapping_add(carry << 23);
    let r = mant | exp | sign;
    f32::from_bits(r & exp_nonzero_mask(exp_sum))
}

/// add/sub 共核（FUN_6f0529d0 / FUN_6f0528b0；sub=b 翻号后同构）。
///
/// 25 位带符号有效数（`(m|0x800000)<<1` 符号化）对阶（SAR 移小方）→带符号和
/// →绝对值 NLZ（FUN_6f052b50）归一（shift=8−nlz，负则 SHL）→尾数 AND 截断、
/// 指数=max 方+(shift−1)。指数域零操作数→对侧直取；和=0→0；指数差 ≥23<<23
/// →大值直胜（无舍入）。
fn soft_addsub(abits: u32, bbits: u32, b_is_negated: bool) -> f32 {
    let ea = abits & 0x7f80_0000;
    let eb = bbits & 0x7f80_0000;
    if ea == 0 {
        // a 指数域零（零/次正规冲零）→结果=b 操作数位型。
        return f32::from_bits(bbits);
    }
    if eb == 0 {
        return f32::from_bits(abits);
    }
    let sig = |bits: u32| -> i32 {
        let s = (bits as i32) >> 31;
        let m = (((bits & 0x007f_ffff) | 0x0080_0000) << 1) as i32;
        (m ^ s) - s
    };
    let mut sa = sig(abits);
    let mut sb = sig(bbits);
    let d = eb as i32 - ea as i32;
    let result_exp = if d > 0 {
        if d >= 23 << 23 {
            return f32::from_bits(bbits);
        }
        sa >>= d >> 23;
        eb
    } else {
        if d <= -(23 << 23) {
            return f32::from_bits(abits);
        }
        sb >>= (-d) >> 23;
        ea
    };
    let sum = sa.wrapping_add(sb);
    if sum == 0 {
        return 0.0;
    }
    let sign = (sum as u32) & 0x8000_0000;
    let abs = sum.wrapping_abs() as u32;
    let nlz = abs.leading_zeros() as i32;
    let shift = 8 - nlz;
    let norm = if shift >= 0 {
        abs >> shift
    } else {
        abs << -shift
    };
    let mant = norm & 0x007f_ffff;
    let exp = result_exp.wrapping_add(((shift - 1) as u32) << 23);
    let _ = b_is_negated; // 翻号已在调用点并入 bbits；参数仅作语义注记载体。
    f32::from_bits(mant | exp | sign)
}

/// FUN_6f0529d0 软浮点加。
pub fn soft_add(a: f32, b: f32) -> f32 {
    soft_addsub(a.to_bits(), b.to_bits(), false)
}

/// FUN_6f0528b0 软浮点减（`*dst = *a − *b`；b 翻号后与 add 同构）。
pub fn soft_sub(a: f32, b: f32) -> f32 {
    soft_addsub(a.to_bits(), b.to_bits() ^ 0x8000_0000, true)
}

/// FUN_6f052af0 软浮点除：位相等→1.0（含 0/0=1 位钉）；否则 `a·rcp(b)`。
pub fn soft_div(a: f32, b: f32) -> f32 {
    if a.to_bits() == b.to_bits() {
        return f32::from_bits(0x3f80_0000);
    }
    soft_mul(a, soft_rcp(b))
}

/// FUN_6f053ff0 软浮点近似倒数（1025 词共享词插值表）。
///
/// `idx=mant>>13`；ECX 固定点舞步 `(esi>>13|esi)>>13|esi`（esi=mant<<19）；
/// `edi=w[idx] − high32((w[idx]−w[idx+1])·ecx) − 指数域 + 0x7e800000`；指数
/// 域 0 结果冲零（掩码门）。无指数零早退（rcp(0)=0x7f000000 族位型照算）。
pub fn soft_rcp(x: f32) -> f32 {
    let bits = x.to_bits();
    let mant = bits & 0x007f_ffff;
    let idx = (mant >> 13) as usize;
    let esi = mant << 19;
    let ecx = (((esi >> 13) | esi) >> 13) | esi;
    let base = RCP_TABLE[idx];
    let diff = base.wrapping_sub(RCP_TABLE[idx + 1]);
    let prod = u64::from(diff) * u64::from(ecx);
    let mut edi = base.wrapping_sub((prod >> 32) as u32);
    edi = edi.wrapping_sub(bits & 0x7f80_0000);
    edi = edi.wrapping_add(0x7e80_0000);
    let r = (bits & 0x8000_0000) | edi;
    f32::from_bits(r & exp_nonzero_mask(edi))
}

/// FUN_6f053510：上取整到整值浮点（ceil；纯位操作族；E-0333 增补（HUD-EV4）
/// emu §2 二十四定向＋200 随机点对拍 math.ceil 零失配）。
///
/// `|x|<1`（含 ±0）→ `+0.0f`（引擎经 `[0x6fbb81d4]`/`[0x6fbb81d8]` 两 BSS 单元，
/// −0.5 亦回 +0.0）；NaN/±inf/整值恒等；正分数 `trunc+1`、负分数 `trunc`。
/// 非规范 NaN 载荷位型恒等性未单证（体 63 条已钉，逐式转录沿留＝E-0333
/// 消费注记四未决⑤）。
pub fn soft_ceil(x: f32) -> f32 {
    if !x.is_finite() {
        return x;
    }
    if x.abs() < 1.0 {
        return 0.0;
    }
    let t = x.trunc();
    if t == x {
        return x;
    }
    if x < 0.0 {
        t
    } else {
        t + 1.0
    }
}

/// FUN_6f052f30：f32→i32 向零截断（纯位操作，无 FPU、无 FPCW 舍入模式依赖）。
///
/// 指数域 `<0x7f`（|v|<1）→0；`尾数|隐位` 按移位量 `0x96−exp` 右移（`exp≥0x96` 为左移），
/// x86 移位对 32 取模——域外位形（|v|≥2^31、NaN/Inf）照算不入契约；符号 XOR/SUB。
/// asm＝E-0269 job e0269b（`evidence/raw/out-20261118001923-e0269b-arm2-5vfo.json`）；
/// E-0330 增补三 §1/S4 钉「`int(dur)` 对任意 FPCW 恒截断」。与
/// `motion_angle::fixed_trunc` 同体（tests 以同源锁对拍）。
pub fn soft_f32_to_i32(v: f32) -> i32 {
    let bits = v.to_bits();
    let exp = ((bits >> 23) & 0xff) as i32;
    if exp < 0x7f {
        return 0;
    }
    let mant = (bits & 0x007f_ffff) | 0x0080_0000;
    let sign = ((bits as i32) >> 31) as u32;
    let shift = 0x96 - exp;
    let m = if shift >= 0 {
        mant >> (shift & 31)
    } else {
        mant.wrapping_shl(((-shift) & 31) as u32)
    };
    (sign ^ m).wrapping_sub(sign) as i32
}

/// FUN_6f053b30 软浮点小数部（`t − trunc(t)`；E-0330 增补三 §1）。
///
/// `e<0`（|t|<1）直返；`e≥23`（|t|≥2^23，整值）返 0；否则掩码
/// `0x80000000 sar (e+8)`＝位 [23−e..31] 取整数部分位型后 `soft_sub`——两操作数同号且
/// 相差小于一倍，Sterbenz 精确，本步无舍入。
pub fn soft_frac(t: f32) -> f32 {
    let q = t.to_bits();
    let e = ((q >> 23) & 0xff) as i32 - 127;
    if e < 0 {
        return t;
    }
    if e >= 23 {
        return 0.0;
    }
    let mask = ((0x8000_0000u32 as i32) >> (e + 8)) as u32;
    soft_sub(t, f32::from_bits(q & mask))
}

/// FUN_6f053df0 软浮点 `fmod(x, y)`（E-0330 增补三 §1；原 ABI `f(ecx=&out, edx=&x,
/// [esp+4]=&y)` ret 4，本产品以返回值代出参）。
///
/// `ay=|y|`→`soft_mul(x, soft_rcp(ay))`（商）→[`soft_frac`]→`soft_mul(·, ay)`，再单次
/// 夹回：`out≤0`（含 −0）且 `−ay≥out`→`soft_add(out, −ay)`；`out≥ay`→`soft_sub(out, ay)`。
/// 非零结果符号＝x 符号（运算链自然携带）；`|out|<|y|`；零结果恒 `+0.0`（x=−120/−240、
/// x=−0 时与 IEEE 的 −0 不同——真字节钉证，非 IEEE RN）。
///
/// **输入域**＝有限正规数（CAgentTimer／朝向归一化合同域）；NaN/Inf 未取证
/// （E-0330 增补三 §6 未决①），本函数不设该域分支、对其行为不作宣称。
pub fn soft_fmod(x: f32, y: f32) -> f32 {
    let ay = f32::from_bits(y.to_bits() & 0x7fff_ffff);
    let mut out = soft_mul(soft_frac(soft_mul(x, soft_rcp(ay))), ay);
    if out == 0.0 || out.is_sign_negative() {
        let neg_ay = -ay;
        if !(neg_ay < out) {
            out = soft_add(out, neg_ay);
        }
    } else if !(out < ay) {
        out = soft_sub(out, ay);
    }
    out
}

/// FUN_6f054340=isqrt32（16 迭代位恢复式整平方根；ECX 入、EAX 出）。
fn isqrt32(x: u32) -> u32 {
    let mut rem: u32 = 0;
    let mut root: u32 = 0;
    let mut radicand = x;
    for _ in 0..16 {
        let top = radicand >> 30;
        root <<= 1;
        rem = (rem << 2) | top;
        radicand <<= 2;
        if root < rem {
            rem = rem.wrapping_sub(root).wrapping_sub(1);
            root += 2;
        }
    }
    root >> 1
}

/// FUN_6f054290 软浮点开方。
///
/// 门：非正（含 −0）→0。guess=`0x3f800000 | ((isqrt(1.m 定点)−0xb504)·0xb505
/// >>8)`；factor=`(0x7f+floor(e′/2))<<23`，奇 e′ 或 0x3504f3（√2−1 尾数）；
/// 结果=`mul(factor, guess)`（精化一步=乘法尾）。
pub fn soft_sqrt(x: f32) -> f32 {
    let bits = x.to_bits();
    let pos_mask = !((bits as i32) >> 31) as u32;
    if bits.wrapping_mul(2) & pos_mask == 0 {
        return 0.0;
    }
    let e = ((bits >> 23) & 0xff) as i32;
    let m = bits & 0x007f_ffff;
    let radicand = 0x8000_0000u32 | (m << 8) | (m >> 15);
    let root = isqrt32(radicand);
    let guess = 0x3f80_0000u32 | ((root.wrapping_sub(0xb504).wrapping_mul(0xb505)) >> 8);
    let unbiased = e - 0x7f;
    let odd = unbiased & 1 != 0;
    let factor = (((0x7f + unbiased.div_euclid(2)) as u32) << 23) | if odd { 0x3504_f3 } else { 0 };
    soft_mul(f32::from_bits(factor), f32::from_bits(guess))
}

/// FUN_6f053b90=int32→f32 转换器（帧差整数转浮点原语；NLZ 归一+0x9e 指数基）。
pub fn int_to_f32(v: i32) -> f32 {
    if v == 0 {
        return 0.0;
    }
    let sign = (v as u32) & 0x8000_0000;
    let abs = v.wrapping_abs() as u32;
    let nlz = abs.leading_zeros() as i32;
    let shifted = if nlz < 8 {
        abs >> (8 - nlz)
    } else {
        abs << (nlz - 8)
    };
    let exp = (0x9e - nlz) as u32;
    f32::from_bits((exp << 23) | (shifted & 0x007f_ffff) | sign)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 表=hex 直读档全量锁定（独立锚：证据档逐字节）。
    #[test]
    fn rcp_table_matches_evidence_hex() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../evidence/summaries/e0250-rcp-table-0x6f952fc0.hex"
        );
        let hex = std::fs::read_to_string(path)
            .expect("rcp 表 hex 档在仓（evidence/summaries/——2026-11-18 自 gitignore 的 _dump/e0250-d1/ 入仓：原路径不入库=新 worktree 必红）");
        let data = hex.trim();
        assert_eq!(data.len(), 16_384, "8192B=16384 hex 字符");
        let words: Vec<u32> = (0..data.len() / 8)
            .map(|i| u32::from_str_radix(&data[i * 8..i * 8 + 8], 16).unwrap())
            .map(|w| w.swap_bytes()) // 档=小端字节流序，swap 回 u32。
            .collect();
        assert_eq!(words.len(), 2048);
        assert_eq!(&RCP_TABLE[..], &words[..1025], "前 1025 词=消费域全量");
        // 首末钉值（E-0250 增补三【一】：首项 base=0x00800000/slope=0x007fc011）。
        assert_eq!(RCP_TABLE[0], 0x0080_0000);
        assert_eq!(RCP_TABLE[1], 0x007f_c011);
        assert_eq!(RCP_TABLE[1024], 0x0);
    }

    #[test]
    fn rcp_exact_powers_of_two() {
        // rcp(1.0)：mant=0/idx=0/ecx=0 → edi=0x00800000−0x3f800000+0x7e800000
        // =0x3f800000 =1.0（位级精确）。
        assert_eq!(soft_rcp(1.0).to_bits(), 0x3f80_0000);
        // rcp(2.0)：指数域 0x40000000 → 0x3f000000 =0.5。
        assert_eq!(soft_rcp(2.0).to_bits(), 0x3f00_0000);
        assert_eq!(soft_rcp(-2.0).to_bits(), 0xbf00_0000, "符号位照传");
        // 代数界：rcp(x)·x ≈1（截断误差界内）。
        for x in [1.5f32, 3.75, 100.0, 0.01] {
            let r = soft_rcp(x);
            assert!((r * x - 1.0).abs() < 1e-5, "rcp({x})={r}");
        }
    }

    #[test]
    fn mul_exact_and_zero_arms() {
        assert_eq!(soft_mul(0.5, 0.5), 0.25, "精确可表示积");
        assert_eq!(soft_mul(3.0, 2.0), 6.0);
        assert_eq!(soft_mul(1.0, 7.5), 7.5, "ma=0 指数合成臂");
        assert_eq!(soft_mul(7.5, 1.0), 7.5);
        assert_eq!(soft_mul(0.0, 7.5), 0.0, "指数域零→0");
        assert_eq!(soft_mul(-2.0, 3.0), -6.0);
        // 截断式差异存在性：0.1·0.1 与 IEEE 不同位（软浮点无舍入位）——容差界。
        let r = soft_mul(0.1, 0.1);
        assert!((r - 0.01).abs() < 1e-6, "r={r}");
    }

    #[test]
    fn add_sub_exact_and_dominance_arms() {
        assert_eq!(soft_sub(1.0, 0.25), 0.75, "对阶+NLZ 归中（0x3f400000 路）");
        assert_eq!(soft_add(1.0, 1.0), 2.0);
        assert_eq!(soft_sub(1.0, 1.0), 0.0, "和=0→0");
        assert_eq!(soft_add(0.0, 5.5), 5.5, "a 指数域零→b 直取");
        assert_eq!(soft_sub(5.5, 0.0), 5.5, "b 指数域零→a 直取");
        // 大值直胜门=指数差 ≥23<<23（0x0B800000；勘误：非 184<<23）。
        let huge = f32::from_bits(0x5f00_0000); // 指数域差远超 23。
        let one = 1.0f32;
        assert_eq!(soft_add(one, huge), huge);
        assert_eq!(soft_sub(huge, one), huge);
        assert_eq!(soft_sub(one, huge), -huge, "sub 翻号 b 直取");
    }

    #[test]
    fn div_identity_pin() {
        assert_eq!(soft_div(7.0, 7.0), 1.0);
        assert_eq!(soft_div(0.0, 0.0), 1.0, "位相等→1（0/0=1 位钉）");
        assert_eq!(soft_div(0.0, 2.0), 0.0, "0·rcp(2)=0");
        let r = soft_div(1.0, 3.0);
        assert!((r - 1.0 / 3.0).abs() < 1e-6);
    }

    #[test]
    fn sqrt_exact_squares_and_signs() {
        assert_eq!(soft_sqrt(4.0), 2.0, "偶 e′ 因子路精确");
        assert_eq!(soft_sqrt(16.0), 4.0);
        assert_eq!(soft_sqrt(1.0), 1.0);
        assert_eq!(soft_sqrt(0.0), 0.0, "门：±0→0");
        assert_eq!(soft_sqrt(-4.0), 0.0, "门：负→0");
        let r = soft_sqrt(2.0);
        assert!((r - std::f32::consts::SQRT_2).abs() < 1e-5, "奇 e′ √2 位");
        // 2^-2=0.25：e′=−2 偶 → factor=2^-1。
        assert_eq!(soft_sqrt(0.25), 0.5);
    }

    #[test]
    fn int_to_f32_pins() {
        assert_eq!(int_to_f32(0), 0.0);
        assert_eq!(int_to_f32(1), 1.0);
        assert_eq!(int_to_f32(-1), -1.0);
        assert_eq!(int_to_f32(3), 3.0);
        assert_eq!(int_to_f32(10), 10.0);
        assert_eq!(int_to_f32(-100), -100.0);
    }

    #[test]
    fn isqrt32_known_values() {
        assert_eq!(isqrt32(0x8000_0000), 0xb504, "isqrt(2^31)=46340");
        assert_eq!(isqrt32(0xffff_ffff), 0xffff, "isqrt(2^32−1)=65535");
        assert_eq!(isqrt32(16), 4);
        assert_eq!(isqrt32(15), 3);
    }
}
