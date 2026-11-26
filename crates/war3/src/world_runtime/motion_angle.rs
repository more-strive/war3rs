//! 角度主臂（E-0250 增补四事实Y.1／落码契约 C3 消费；2026-11-26 B2 写码窗）。
//!
//! fba0 段 0x6f11fcc6..0x6f11fd16：`[comp+0x58]=|v|=软开方(OUT_B.y²+OUT_B.x²)`
//! →[`angle_of`]（FUN_6f1b6f70）→`[comp+0x5c]=out`。**门比较量是 |v| 不是
//! v²**（勘正候选 6）。
//!
//! acos 核 FUN_6f052db0（132 条；asm＝`evidence/summaries/e0250e-bodies-asm.txt`）：
//! `|x|` 位型≤0x3f7e8000（=0.994140625，509/512）支＝`x·2^30` 位型（指数
//! +30）→FUN_6f052f30 定点化→`(n>>20)&0x3ff` 查表 0x6f954fd0 线性插值
//! （负数经镜像地址：`0x6f955fd0−4·idx`＝表内 1024−idx 号字作基、
//! `0x6f955fcc−4·idx`＝表内 1023−idx 号字作斜率、基值取 `π·2^29−表值`），
//! 结果 ×2^−29；否则 `bits(1.0)−|x|` 位差（＝(1−|x|)·2^24 的整数计数）按
//! 前导零数分八度、顶三位细分查表 0x6f955fd8，结果 ×2^−34；`x<0` 时
//! `π−结果`（0x6fb59454；0x6f052efc 的减数是**已缩放**的 dst 值，FUN_6f0528b0
//! 截断式软减）。
//!
//! 定点化 FUN_6f052f30＝向零截断的 float→int（|v|<1→0）；前导零数
//! FUN_6f052b50＝`leading_zeros`（e0211／e0250／e0257 三档一致登记，
//! `softfloat::int_to_f32` 同源转录）。两表随 B1 产物入库，本模块逐词转录并
//! 由测试对产物锁定。
//!
//! **验证口径**：独立 oracle＝`evidence/parsers/probe_e0250f_acos_model.py`
//! （只照 asm 与两表写的位级模型，摘要 `e0250f-acos-model.txt`）——抽样扫描
//! 逐位相等；对 IEEE acos 的偏差＝表的固有精度（实测首支 ≤8.07e-5、尾支
//! ≤3.89e-5，同模型）。Ghidra 伪码与 xrefs 待桥（非阻塞）。

use super::softfloat::{int_to_f32, soft_div, soft_sub};

/// 角度门比较数 DAT_6fb59390（位型 0x3727C5AC＝1e-5；`|v|` 与 `|r|` 同门）。
pub const ANGLE_GATE_BITS: u32 = 0x3727_c5ac;
/// 2π DAT_6fb5945c（`y<0` 支折叠）。
pub const TWO_PI: f32 = f32::from_bits(0x40c9_0fdb);
/// π DAT_6fb59454（acos 核负数支折叠）。
pub const PI: f32 = f32::from_bits(0x4049_0fdb);

/// acos 核第一支插值表（0x6f954fd0 起 1025×u32；格点步长 2⁻¹⁰、值域
/// 2²⁹ 定点；`w[idx]` 与 `w[idx+1]` 共享词插值）。
#[rustfmt::skip]
const ACOS_TABLE_1: [u32; 1025] = [
    0x3243f6a8, 0x323bf6a8, 0x3233f6a7, 0x322bf6a6, 0x3223f6a3, 0x321bf69e, 0x3213f696, 0x320bf68b,
    0x3203f67d, 0x31fbf66b, 0x31f3f655, 0x31ebf639, 0x31e3f618, 0x31dbf5f1, 0x31d3f5c3, 0x31cbf58f,
    0x31c3f553, 0x31bbf50f, 0x31b3f4c2, 0x31abf46c, 0x31a3f40d, 0x319bf3a4, 0x3193f331, 0x318bf2b2,
    0x3183f228, 0x317bf192, 0x3173f0ef, 0x316bf03f, 0x3163ef82, 0x315beeb7, 0x3153eddd, 0x314becf4,
    0x3143ebfc, 0x313beaf4, 0x3133e9db, 0x312be8b1, 0x3123e776, 0x311be628, 0x3113e4c9, 0x310be356,
    0x3103e1cf, 0x30fbe034, 0x30f3de85, 0x30ebdcc1, 0x30e3dae7, 0x30dbd8f8, 0x30d3d6f1, 0x30cbd4d4,
    0x30c3d29f, 0x30bbd052, 0x30b3cdec, 0x30abcb6d, 0x30a3c8d5, 0x309bc623, 0x3093c356, 0x308bc06d,
    0x3083bd6a, 0x307bba4a, 0x3073b70d, 0x306bb3b3, 0x3063b03c, 0x305baca7, 0x3053a8f3, 0x304ba51f,
    0x3043a12c, 0x303b9d19, 0x303398e5, 0x302b9490, 0x30239019, 0x301b8b80, 0x301386c4, 0x300b81e5,
    0x30037ce3, 0x2ffb77bc, 0x2ff37270, 0x2feb6cff, 0x2fe36768, 0x2fdb61aa, 0x2fd35bc6, 0x2fcb55bb,
    0x2fc34f88, 0x2fbb492c, 0x2fb342a8, 0x2fab3bfa, 0x2fa33522, 0x2f9b2e20, 0x2f9326f2, 0x2f8b1f9a,
    0x2f831815, 0x2f7b1064, 0x2f730886, 0x2f6b007a, 0x2f62f841, 0x2f5aefd8, 0x2f52e741, 0x2f4ade7a,
    0x2f42d583, 0x2f3acc5b, 0x2f32c302, 0x2f2ab978, 0x2f22afbb, 0x2f1aa5cc, 0x2f129ba9, 0x2f0a9152,
    0x2f0286c8, 0x2efa7c08, 0x2ef27113, 0x2eea65e8, 0x2ee25a87, 0x2eda4eef, 0x2ed2431f, 0x2eca3718,
    0x2ec22ad8, 0x2eba1e5f, 0x2eb211ac, 0x2eaa04c0, 0x2ea1f798, 0x2e99ea36, 0x2e91dc98, 0x2e89cebe,
    0x2e81c0a7, 0x2e79b253, 0x2e71a3c1, 0x2e6994f0, 0x2e6185e1, 0x2e597692, 0x2e516704, 0x2e495735,
    0x2e414725, 0x2e3936d4, 0x2e312640, 0x2e29156a, 0x2e210451, 0x2e18f2f4, 0x2e10e152, 0x2e08cf6c,
    0x2e00bd41, 0x2df8aad0, 0x2df09819, 0x2de8851a, 0x2de071d4, 0x2dd85e46, 0x2dd04a70, 0x2dc83650,
    0x2dc021e7, 0x2db80d34, 0x2daff836, 0x2da7e2ec, 0x2d9fcd57, 0x2d97b776, 0x2d8fa147, 0x2d878acb,
    0x2d7f7401, 0x2d775ce8, 0x2d6f4581, 0x2d672dc9, 0x2d5f15c2, 0x2d56fd69, 0x2d4ee4bf, 0x2d46cbc3,
    0x2d3eb275, 0x2d3698d4, 0x2d2e7edf, 0x2d266496, 0x2d1e49f9, 0x2d162f06, 0x2d0e13bd, 0x2d05f81e,
    0x2cfddc28, 0x2cf5bfda, 0x2ceda335, 0x2ce58636, 0x2cdd68df, 0x2cd54b2e, 0x2ccd2d22, 0x2cc50ebc,
    0x2cbceffa, 0x2cb4d0dc, 0x2cacb161, 0x2ca49189, 0x2c9c7153, 0x2c9450c0, 0x2c8c2fcd, 0x2c840e7a,
    0x2c7becc8, 0x2c73cab5, 0x2c6ba841, 0x2c63856a, 0x2c5b6232, 0x2c533e97, 0x2c4b1a98, 0x2c42f635,
    0x2c3ad16d, 0x2c32ac40, 0x2c2a86ad, 0x2c2260b3, 0x2c1a3a53, 0x2c12138b, 0x2c09ec5a, 0x2c01c4c1,
    0x2bf99cbe, 0x2bf17452, 0x2be94b7b, 0x2be12238, 0x2bd8f88a, 0x2bd0ce6f, 0x2bc8a3e8, 0x2bc078f3,
    0x2bb84d8f, 0x2bb021bd, 0x2ba7f57c, 0x2b9fc8ca, 0x2b979ba8, 0x2b8f6e15, 0x2b874010, 0x2b7f1198,
    0x2b76e2ae, 0x2b6eb34f, 0x2b66837d, 0x2b5e5336, 0x2b562279, 0x2b4df146, 0x2b45bf9d, 0x2b3d8d7c,
    0x2b355ae3, 0x2b2d27d2, 0x2b24f447, 0x2b1cc043, 0x2b148bc4, 0x2b0c56cb, 0x2b042155, 0x2afbeb64,
    0x2af3b4f5, 0x2aeb7e09, 0x2ae3469f, 0x2adb0eb6, 0x2ad2d64d, 0x2aca9d65, 0x2ac263fb, 0x2aba2a11,
    0x2ab1efa4, 0x2aa9b4b5, 0x2aa17942, 0x2a993d4c, 0x2a9100d1, 0x2a88c3d1, 0x2a80864b, 0x2a78483f,
    0x2a7009ab, 0x2a67ca90, 0x2a5f8aec, 0x2a574ac0, 0x2a4f0a09, 0x2a46c8c8, 0x2a3e86fd, 0x2a3644a5,
    0x2a2e01c1, 0x2a25be50, 0x2a1d7a51, 0x2a1535c5, 0x2a0cf0a9, 0x2a04aafd, 0x29fc64c1, 0x29f41df4,
    0x29ebd695, 0x29e38ea4, 0x29db4621, 0x29d2fd09, 0x29cab35d, 0x29c2691c, 0x29ba1e45, 0x29b1d2d8,
    0x29a986d3, 0x29a13a37, 0x2998ed03, 0x29909f35, 0x298850cd, 0x298001cb, 0x2977b22e, 0x296f61f5,
    0x2967111f, 0x295ebfac, 0x29566d9b, 0x294e1aeb, 0x2945c79b, 0x293d73ac, 0x29351f1c, 0x292cc9ea,
    0x29247416, 0x291c1d9f, 0x2913c685, 0x290b6ec6, 0x29031662, 0x28fabd58, 0x28f263a7, 0x28ea0950,
    0x28e1ae50, 0x28d952a8, 0x28d0f656, 0x28c8995a, 0x28c03bb4, 0x28b7dd61, 0x28af7e63, 0x28a71eb7,
    0x289ebe5d, 0x28965d55, 0x288dfb9e, 0x28859936, 0x287d361e, 0x2874d254, 0x286c6dd8, 0x286408a9,
    0x285ba2c6, 0x28533c2e, 0x284ad4e1, 0x28426cde, 0x283a0425, 0x28319ab3, 0x2829308a, 0x2820c5a7,
    0x28185a0a, 0x280fedb3, 0x280780a0, 0x27ff12d1, 0x27f6a445, 0x27ee34fb, 0x27e5c4f3, 0x27dd542b,
    0x27d4e2a4, 0x27cc705b, 0x27c3fd50, 0x27bb8984, 0x27b314f3, 0x27aa9f9f, 0x27a22986, 0x2799b2a7,
    0x27913b02, 0x2788c295, 0x27804960, 0x2777cf62, 0x276f549b, 0x2766d909, 0x275e5cac, 0x2755df82,
    0x274d618b, 0x2744e2c7, 0x273c6334, 0x2733e2d1, 0x272b619e, 0x2722df9a, 0x271a5cc4, 0x2711d91b,
    0x2709549e, 0x2700cf4d, 0x26f84927, 0x26efc22a, 0x26e73a56, 0x26deb1aa, 0x26d62825, 0x26cd9dc7,
    0x26c5128e, 0x26bc867a, 0x26b3f98a, 0x26ab6bbc, 0x26a2dd10, 0x269a4d86, 0x2691bd1c, 0x26892bd1,
    0x268099a4, 0x26780696, 0x266f72a3, 0x2666ddcd, 0x265e4812, 0x2655b170, 0x264d19e8, 0x26448178,
    0x263be81f, 0x26334ddd, 0x262ab2b0, 0x26221697, 0x26197992, 0x2610dba0, 0x26083cc0, 0x25ff9cf1,
    0x25f6fc31, 0x25ee5a81, 0x25e5b7de, 0x25dd1449, 0x25d46fc0, 0x25cbca42, 0x25c323ce, 0x25ba7c64,
    0x25b1d402, 0x25a92aa7, 0x25a08053, 0x2597d505, 0x258f28bb, 0x25867b74, 0x257dcd30, 0x25751dee,
    0x256c6dac, 0x2563bc6a, 0x255b0a26, 0x255256e0, 0x2549a297, 0x2540ed49, 0x253836f6, 0x252f7f9d,
    0x2526c73c, 0x251e0dd3, 0x25155360, 0x250c97e3, 0x2503db5b, 0x24fb1dc6, 0x24f25f24, 0x24e99f73,
    0x24e0deb2, 0x24d81ce1, 0x24cf59fe, 0x24c69608, 0x24bdd0ff, 0x24b50ae1, 0x24ac43ad, 0x24a37b62,
    0x249ab1ff, 0x2491e783, 0x24891bec, 0x24804f3b, 0x2477816d, 0x246eb282, 0x2465e278, 0x245d114e,
    0x24543f04, 0x244b6b98, 0x24429709, 0x2439c156, 0x2430ea7e, 0x24281280, 0x241f395a, 0x24165f0c,
    0x240d8394, 0x2404a6f1, 0x23fbc922, 0x23f2ea26, 0x23ea09fc, 0x23e128a2, 0x23d84618, 0x23cf625d,
    0x23c67d6e, 0x23bd974b, 0x23b4aff3, 0x23abc765, 0x23a2dd9e, 0x2399f2a0, 0x23910667, 0x238818f2,
    0x237f2a42, 0x23763a54, 0x236d4927, 0x236456ba, 0x235b630b, 0x23526e1a, 0x234977e6, 0x2340806c,
    0x233787ac, 0x232e8da5, 0x23259255, 0x231c95ba, 0x231397d5, 0x230a98a3, 0x23019823, 0x22f89654,
    0x22ef9335, 0x22e68ec4, 0x22dd8900, 0x22d481e8, 0x22cb797a, 0x22c26fb5, 0x22b96498, 0x22b05822,
    0x22a74a51, 0x229e3b23, 0x22952a98, 0x228c18ae, 0x22830564, 0x2279f0b8, 0x2270daa9, 0x2267c336,
    0x225eaa5d, 0x2255901d, 0x224c7474, 0x22435762, 0x223a38e4, 0x223118fa, 0x2227f7a2, 0x221ed4da,
    0x2215b0a1, 0x220c8af5, 0x220363d6, 0x21fa3b42, 0x21f11137, 0x21e7e5b4, 0x21deb8b7, 0x21d58a3f,
    0x21cc5a4b, 0x21c328d8, 0x21b9f5e6, 0x21b0c173, 0x21a78b7e, 0x219e5404, 0x21951b05, 0x218be07f,
    0x2182a470, 0x217966d7, 0x217027b2, 0x2166e700, 0x215da4c0, 0x215460ef, 0x214b1b8c, 0x2141d495,
    0x21388c0a, 0x212f41e8, 0x2125f62d, 0x211ca8d9, 0x211359e9, 0x210a095c, 0x2100b730, 0x20f76364,
    0x20ee0df5, 0x20e4b6e3, 0x20db5e2c, 0x20d203ce, 0x20c8a7c7, 0x20bf4a15, 0x20b5eab8, 0x20ac89ac,
    0x20a326f1, 0x2099c285, 0x20905c66, 0x2086f492, 0x207d8b08, 0x20741fc6, 0x206ab2c9, 0x20614411,
    0x2057d39c, 0x204e6167, 0x2044ed71, 0x203b77b8, 0x2032003a, 0x202886f6, 0x201f0bea, 0x20158f13,
    0x200c1070, 0x20029000, 0x1ff90dbf, 0x1fef89ad, 0x1fe603c8, 0x1fdc7c0d, 0x1fd2f27a, 0x1fc9670e,
    0x1fbfd9c8, 0x1fb64aa3, 0x1facb9a0, 0x1fa326bc, 0x1f9991f5, 0x1f8ffb49, 0x1f8662b5, 0x1f7cc839,
    0x1f732bd2, 0x1f698d7e, 0x1f5fed3b, 0x1f564b06, 0x1f4ca6df, 0x1f4300c2, 0x1f3958ae, 0x1f2faea1,
    0x1f260298, 0x1f1c5492, 0x1f12a48c, 0x1f08f284, 0x1eff3e79, 0x1ef58867, 0x1eebd04d, 0x1ee21628,
    0x1ed859f7, 0x1ece9bb7, 0x1ec4db66, 0x1ebb1901, 0x1eb15488, 0x1ea78df6, 0x1e9dc54a, 0x1e93fa82,
    0x1e8a2d9c, 0x1e805e94, 0x1e768d6a, 0x1e6cba1a, 0x1e62e4a2, 0x1e590cff, 0x1e4f3331, 0x1e455733,
    0x1e3b7904, 0x1e3198a1, 0x1e27b608, 0x1e1dd136, 0x1e13ea29, 0x1e0a00df, 0x1e001555, 0x1df62788,
    0x1dec3776, 0x1de2451d, 0x1dd8507a, 0x1dce598a, 0x1dc4604b, 0x1dba64ba, 0x1db066d5, 0x1da66699,
    0x1d9c6403, 0x1d925f11, 0x1d8857c0, 0x1d7e4e0e, 0x1d7441f7, 0x1d6a337a, 0x1d602293, 0x1d560f3f,
    0x1d4bf97c, 0x1d41e148, 0x1d37c69e, 0x1d2da97d, 0x1d2389e2, 0x1d1967c9, 0x1d0f4331, 0x1d051c15,
    0x1cfaf274, 0x1cf0c64a, 0x1ce69794, 0x1cdc6650, 0x1cd2327a, 0x1cc7fc0f, 0x1cbdc30d, 0x1cb38771,
    0x1ca94936, 0x1c9f085b, 0x1c94c4dc, 0x1c8a7eb7, 0x1c8035e7, 0x1c75ea6a, 0x1c6b9c3d, 0x1c614b5c,
    0x1c56f7c5, 0x1c4ca174, 0x1c424865, 0x1c37ec96, 0x1c2d8e04, 0x1c232caa, 0x1c18c886, 0x1c0e6194,
    0x1c03f7d1, 0x1bf98b3a, 0x1bef1bcb, 0x1be4a980, 0x1bda3456, 0x1bcfbc4b, 0x1bc54159, 0x1bbac37e,
    0x1bb042b6, 0x1ba5befd, 0x1b9b3851, 0x1b90aeac, 0x1b86220c, 0x1b7b926d, 0x1b70ffcb, 0x1b666a23,
    0x1b5bd170, 0x1b5135af, 0x1b4696dc, 0x1b3bf4f3, 0x1b314ff1, 0x1b26a7d1, 0x1b1bfc8f, 0x1b114e28,
    0x1b069c98, 0x1afbe7da, 0x1af12fea, 0x1ae674c5, 0x1adbb666, 0x1ad0f4ca, 0x1ac62fec, 0x1abb67c7,
    0x1ab09c58, 0x1aa5cd9a, 0x1a9afb8a, 0x1a902622, 0x1a854d5f, 0x1a7a713b, 0x1a6f91b4, 0x1a64aec3,
    0x1a59c865, 0x1a4ede96, 0x1a43f150, 0x1a39008f, 0x1a2e0c4e, 0x1a231489, 0x1a18193c, 0x1a0d1a61,
    0x1a0217f3, 0x19f711ee, 0x19ec084d, 0x19e0fb0c, 0x19d5ea24, 0x19cad592, 0x19bfbd50, 0x19b4a159,
    0x19a981a8, 0x199e5e39, 0x19933705, 0x19880c08, 0x197cdd3c, 0x1971aa9d, 0x19667425, 0x195b39ce,
    0x194ffb93, 0x1944b96f, 0x1939735c, 0x192e2955, 0x1922db54, 0x19178953, 0x190c334d, 0x1900d93c,
    0x18f57b1a, 0x18ea18e2, 0x18deb28d, 0x18d34816, 0x18c7d977, 0x18bc66a9, 0x18b0efa7, 0x18a5746b,
    0x1899f4ed, 0x188e7129, 0x1882e917, 0x18775cb2, 0x186bcbf3, 0x186036d4, 0x18549d4d, 0x1848ff5a,
    0x183d5cf2, 0x1831b60f, 0x18260aab, 0x181a5abe, 0x180ea642, 0x1802ed30, 0x17f72f81, 0x17eb6d2e,
    0x17dfa62f, 0x17d3da7e, 0x17c80a14, 0x17bc34e8, 0x17b05af4, 0x17a47c30, 0x17989894, 0x178cb01a,
    0x1780c2b9, 0x1774d06a, 0x1768d924, 0x175cdce1, 0x1750db97, 0x1744d53f, 0x1738c9d1, 0x172cb945,
    0x1720a392, 0x171488b0, 0x17086897, 0x16fc433e, 0x16f0189c, 0x16e3e8a9, 0x16d7b35c, 0x16cb78ad,
    0x16bf3891, 0x16b2f300, 0x16a6a7f2, 0x169a575c, 0x168e0136, 0x1681a576, 0x16754413, 0x1668dd02,
    0x165c703b, 0x164ffdb3, 0x16438561, 0x1637073a, 0x162a8334, 0x161df946, 0x16116965, 0x1604d385,
    0x15f8379e, 0x15eb95a4, 0x15deed8c, 0x15d23f4c, 0x15c58ad8, 0x15b8d025, 0x15ac0f29, 0x159f47d6,
    0x15927a23, 0x1585a604, 0x1578cb6c, 0x156bea50, 0x155f02a3, 0x1552145a, 0x15451f68, 0x153823c1,
    0x152b2158, 0x151e1820, 0x1511080d, 0x1503f111, 0x14f6d31f, 0x14e9ae2a, 0x14dc8224, 0x14cf4f00,
    0x14c214b0, 0x14b4d325, 0x14a78a52, 0x149a3a27, 0x148ce298, 0x147f8394, 0x14721d0e, 0x1464aef5,
    0x1457393b, 0x1449bbd0, 0x143c36a5, 0x142ea9a9, 0x142114cd, 0x14137801, 0x1405d333, 0x13f82654,
    0x13ea7152, 0x13dcb41c, 0x13ceeea1, 0x13c120cf, 0x13b34a94, 0x13a56bdf, 0x1397849e, 0x138994bc,
    0x137b9c29, 0x136d9ad1, 0x135f90a0, 0x13517d82, 0x13436165, 0x13353c34, 0x13270ddb, 0x1318d644,
    0x130a955b, 0x12fc4b0b, 0x12edf73e, 0x12df99de, 0x12d132d5, 0x12c2c20d, 0x12b4476e, 0x12a5c2e1,
    0x1297344f, 0x12889ba0, 0x1279f8bc, 0x126b4b8a, 0x125c93f1, 0x124dd1d7, 0x123f0523, 0x12302dbb,
    0x12214b84, 0x12125e64, 0x1203663e, 0x11f462f6, 0x11e55472, 0x11d63a93, 0x11c7153d, 0x11b7e451,
    0x11a8a7b2, 0x11995f42, 0x118a0ae0, 0x117aaa6d, 0x116b3dc9, 0x115bc4d3, 0x114c3f6a, 0x113cad6b,
    0x112d0eb5, 0x111d6323, 0x110daa93, 0x10fde4e1, 0x10ee11e6, 0x10de317d, 0x10ce4380, 0x10be47c8,
    0x10ae3e2e, 0x109e2687, 0x108e00ac, 0x107dcc73, 0x106d89b0, 0x105d3837, 0x104cd7dd, 0x103c6874,
    0x102be9ce, 0x101b5bbb, 0x100abe0c, 0x0ffa108f, 0x0fe95313, 0x0fd88564, 0x0fc7a74f, 0x0fb6b89e,
    0x0fa5b91b, 0x0f94a88f, 0x0f8386c1, 0x0f725377, 0x0f610e77, 0x0f4fb784, 0x0f3e4e61, 0x0f2cd2cf,
    0x0f1b448c, 0x0f09a358, 0x0ef7eef0, 0x0ee6270e, 0x0ed44b6c, 0x0ec25bc3, 0x0eb057c7, 0x0e9e3f2f,
    0x0e8c11ac, 0x0e79cef0, 0x0e6776aa, 0x0e550885, 0x0e42842e, 0x0e2fe94e, 0x0e1d3789, 0x0e0a6e86,
    0x0df78de5, 0x0de49546, 0x0dd18446, 0x0dbe5a80, 0x0dab1789, 0x0d97baf8, 0x0d84445d, 0x0d70b348,
    0x0d5d0743, 0x0d493fd7, 0x0d355c88, 0x0d215cd7, 0x0d0d4041, 0x0cf9063f, 0x0ce4ae47, 0x0cd037ca,
    0x0cbba234, 0x0ca6ecec, 0x0c921756, 0x0c7d20d0, 0x0c6808b2, 0x0c52ce50, 0x0c3d70f7, 0x0c27efee,
    0x0c124a76, 0x0bfc7fc9, 0x0be68f1b, 0x0bd07797, 0x0bba3861, 0x0ba3d096, 0x0b8d3f49, 0x0b768384,
    0x0b5f9c48, 0x0b48888d, 0x0b31473e, 0x0b19d73d, 0x0b02375f, 0x0aea666c, 0x0ad26321, 0x0aba2c2b,
    0x0aa1c029, 0x0a891da8, 0x0a704327, 0x0a572f12, 0x0a3ddfc0, 0x0a245378, 0x0a0a8865, 0x09f07ca0,
    0x09d62e25, 0x09bb9ad8, 0x09a0c07d, 0x09859cbc, 0x096a2d1a, 0x094e6ef5, 0x09325f89, 0x0915fbe2,
    0x08f940e2, 0x08dc2b35, 0x08beb753, 0x08a0e177, 0x0882a599, 0x0863ff6a, 0x0844ea4b, 0x08256147,
    0x08055f06, 0x07e4ddc3, 0x07c3d744, 0x07a244c8, 0x07801ef5, 0x075d5dc9, 0x0739f883, 0x0715e586,
    0x06f11a3f, 0x06cb8af9, 0x06a52abb, 0x067deb09, 0x0655bba8, 0x062c8a51, 0x0602424a, 0x05d6cbeb,
    0x05aa0c05, 0x057be315, 0x054c2c3c, 0x051abbe3, 0x04e75de2, 0x04b1d2ec, 0x0479ccf1, 0x043ee9c0,
    0x0400aaf7, 0x03be6929, 0x03773e5c, 0x0329df72, 0x02d45031, 0x027338fa, 0x02001557, 0x016a1171,
    0x00100000,
];

/// acos 核第二支表（0x6f955fd8 起；算法可达下标 0..137——前导零数
/// ∈[15,32] 时 `8·nlz−120 | 顶三位` ≤136，故取 138 词；B1 产物档 160 词，
/// 其后 22 词为别的常量不入表）。
#[rustfmt::skip]
const ACOS_TABLE_3: [u32; 138] = [
    0x7fffffff, 0x7c02e080, 0x77cd2500, 0x73705280, 0x6ee7cb80, 0x6a2df780, 0x653bee80, 0x60090280,
    0x5a8a0600, 0x57a99180, 0x54b02c80, 0x519b1c80, 0x4e671f80, 0x4b103e80, 0x47919900, 0x43e50a00,
    0x4002ab00, 0x3dfa2940, 0x3be00300, 0x39b24ac0, 0x376eb140, 0x35126a80, 0x329a01c0, 0x30012000,
    0x2d422e40, 0x2bd236c0, 0x2a55c500, 0x28cb7b80, 0x2731b900, 0x25868240, 0x23c76680, 0x21f15380,
    0x20005540, 0x1efc2c20, 0x1def2fe0, 0x1cd869c0, 0x1bb6b260, 0x1a88a340, 0x194c8260, 0x18002400,
    0x16a0bca0, 0x15e8c940, 0x152a9860, 0x14657b80, 0x1398a1a0, 0x12c30d80, 0x11e38680, 0x10f88380,
    0x10000aa0, 0x0f7df900, 0x0ef77dc0, 0x0e6c1d70, 0x0ddb4460, 0x0d443f60, 0x0ca63160, 0x0c000480,
    0x0b505300, 0x0af45a50, 0x0a9542f0, 0x0a32b570, 0x09cc4980, 0x09618050, 0x08f1bdb0, 0x087c3d00,
    0x08000150, 0x07bef8e0, 0x077bbb98, 0x07360bc8, 0x06ed9f98, 0x06a21d68, 0x065316b8, 0x06000090,
    0x05a82810, 0x057a2be0, 0x054aa050, 0x051959b0, 0x04e623d0, 0x04b0bf58, 0x0478de20, 0x043e1de8,
    0x04000028, 0x03df7bfc, 0x03bddd64, 0x039b0588, 0x0376cf78, 0x03510e6c, 0x03298b1c, 0x03000014,
    0x02d413dc, 0x02bd15c8, 0x02a55000, 0x028cacb8, 0x027311cc, 0x02585f94, 0x023c6efc, 0x021f0ee0,
    0x02000004, 0x01efbdf0, 0x01deeea6, 0x01cd82b8, 0x01bb67b2, 0x01a8872c, 0x0194c586, 0x01800002,
    0x016a09e8, 0x015e8ade, 0x0152a7fc, 0x01465658, 0x013988e2, 0x012c2fc6, 0x011e377a, 0x010f876e,
    0x01000000, 0x00f7def6, 0x00ef7751, 0x00e6c15b, 0x00ddb3d8, 0x00d44395, 0x00ca62c2, 0x00c00000,
    0x00b504f3, 0x00b504f3, 0x00b504f3, 0x00b504f3, 0x00800000, 0x00800000, 0x00800000, 0x00800000,
    0x005a8279, 0x005a8279, 0x005a8279, 0x005a8279, 0x005a8279, 0x005a8279, 0x005a8279, 0x005a8279,
    0x00000000, 0x00000000,
];

/// FUN_6f052f30：float→int 向零截断（指数域 <0x7f 即 |v|<1→0；移位量
/// `0x96−exp`，x86 移位对 32 取模——域外位形照算不入契约）。
pub fn fixed_trunc(v: f32) -> i32 {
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

/// 指数域缩放位型式（`and 0x7f800000; neg; sbb eax,eax; and n<<23; sub`）：
/// 指数域非零则指数减 n，否则原样。
fn scale_down_bits(f: u32, n: u32) -> u32 {
    let exp = f & 0x7f80_0000;
    let adj = if exp == 0 { 0 } else { n << 23 };
    f.wrapping_sub(adj)
}

/// π·2²⁹ 定点（0x6487ED51；负数镜像支基值）。
const PI_2P29: u32 = 0x6487_ed51;

/// acos 核 FUN_6f052db0（dst=ECX、src=EDX）。
pub fn soft_acos(x: f32) -> f32 {
    let src = x.to_bits();
    let abs = src & 0x7fff_ffff;
    if abs <= 0x3f7e_8000 {
        // |x| ≤ 0.994140625（509/512）：定点化＋表 1 插值（×2^30 位型＝指数 +30）。
        let n = fixed_trunc(f32::from_bits(src.wrapping_add(0x0f00_0000)));
        let ecx = {
            let eax = n.wrapping_add(0x3fff_ffff) as u32;
            if eax <= 0x7fff_fffe {
                // 域内恒走此支（|n| ≤ 0x3F800000 ⇒ eax ≤ 0x7E7FFFFF）。
                n as u32
            } else {
                let mut c = eax;
                c = ((c as i32) >> 31) as u32;
                c = !c;
                c &= 0x7fff_fffe;
                c.wrapping_sub(0x3fff_ffff)
            }
        };
        let idx = (((ecx as i32) >> 20) & 0x3ff) as u32;
        let shifted = ecx << 12;
        let frac = shifted | (shifted >> 20);
        let (base, slope) = if (ecx as i32) >= 0 {
            let i = idx as usize;
            (
                ACOS_TABLE_1[i],
                ACOS_TABLE_1[i].wrapping_sub(ACOS_TABLE_1[i + 1]),
            )
        } else {
            // 镜像：0x6f955fd0−4·idx＝表内 1024−idx 号字。
            let hi = 1024 - idx as usize; // = 表内下标（idx∈[8,1023]）
            let lo = hi - 1;
            let tab = ACOS_TABLE_1[hi];
            (
                PI_2P29.wrapping_sub(tab),
                ACOS_TABLE_1[lo].wrapping_sub(tab),
            )
        };
        let prod = (slope as u64) * (frac as u64);
        let val = base.wrapping_sub((prod >> 32) as u32);
        let f = int_to_f32(val as i32);
        return f32::from_bits(scale_down_bits(f.to_bits(), 29));
    }
    // |x| > 0.994140625：位差 edi＝(1.0−|x|)·2²⁴ 的整数计数（|x|>1 钳到 1.0）。
    let abs = if abs > 0x3f80_0000 { 0x3f80_0000 } else { abs };
    let mut edi = 0x3f80_0000u32.wrapping_sub(abs);
    let nlz = edi.leading_zeros();
    edi = if nlz >= 0x20 {
        0
    } else {
        (!edi).wrapping_shl(nlz)
    };
    let ecx = (nlz << 3).wrapping_sub(0x78) | (edi >> 0x1c);
    let fine = edi << 4;
    let i = ecx as usize;
    let base = ACOS_TABLE_3[i];
    let slope = base.wrapping_sub(ACOS_TABLE_3[i + 1]);
    let prod = (slope as u64) * (fine as u64);
    let val = base.wrapping_sub((prod >> 32) as u32);
    let scaled = scale_down_bits(int_to_f32(val as i32).to_bits(), 34);
    // 0x6f052efc..0x6f052f0d：负数支 `sub(dst, a=&π, b=ebx)`——减数是已缩放
    // 的 dst 值（[ebx] 刚写入 ecx），非缩放前的 [ebp−8]。
    if src & 0x8000_0000 != 0 {
        soft_sub(PI, f32::from_bits(scaled))
    } else {
        f32::from_bits(scaled)
    }
}

/// FUN_6f1b6f70 角度门＋折叠（`this={x,y}`、`mag=|v|`；角度∈[0,2π)，x 轴
/// 正向起算）。
///
/// `|mag| ≤ 1e-5`→零元；`r=acos(软除(x,mag))`；`|r| ≤ 1e-5`→零元；
/// `0>y`→`2π−r`（软减）否则 `r`。
pub fn angle_of(x: f32, y: f32, mag: f32, zero_cell: f32) -> f32 {
    if mag.to_bits() & 0x7fff_ffff <= ANGLE_GATE_BITS {
        return zero_cell;
    }
    let r = soft_acos(soft_div(x, mag));
    if r.to_bits() & 0x7fff_ffff <= ANGLE_GATE_BITS {
        return zero_cell;
    }
    if zero_cell > y {
        soft_sub(TWO_PI, r)
    } else {
        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn product_tables() -> (Vec<u32>, Vec<u32>) {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../evidence/summaries/e0250e-bodies-asm.txt"
        );
        let text = std::fs::read_to_string(path).expect("e0250e-bodies-asm.txt 在仓");
        let words = |header: &str| -> Vec<u32> {
            let mut out = Vec::new();
            let mut inside = false;
            for line in text.lines() {
                if line.starts_with("==== ") {
                    inside = line.starts_with(header);
                    continue;
                }
                if !inside {
                    continue;
                }
                let Some((_, rest)) = line.split_once(": ") else {
                    continue;
                };
                for w in rest.split_whitespace() {
                    if w.len() != 8 {
                        break;
                    }
                    match u32::from_str_radix(w, 16) {
                        Ok(v) => out.push(v),
                        Err(_) => break,
                    }
                }
            }
            out
        };
        (
            words("==== 常量/表 0x6f954fd0 起 1025 字"),
            words("==== 常量/表 0x6f955fd8 起 160 字"),
        )
    }

    fn scaled29(w: u32) -> u32 {
        scale_down_bits(int_to_f32(w as i32).to_bits(), 29)
    }

    #[test]
    fn acos_tables_match_b1_product() {
        let (t1, t3) = product_tables();
        assert_eq!(t1.len(), 1025, "表 1 全量 1025 词");
        assert_eq!(ACOS_TABLE_1.as_slice(), t1.as_slice(), "表 1 逐词锁定");
        assert_eq!(t3.len(), 160, "产物档表 3 段 160 词");
        assert_eq!(ACOS_TABLE_3.len(), 138, "算法可达下标 0..137");
        assert_eq!(
            &t3[..ACOS_TABLE_3.len()],
            ACOS_TABLE_3.as_slice(),
            "表 3 前 138 词锁定"
        );
        assert_eq!(&t3[136..139], &[0, 0, 0x2e64_2a25], "表尾两零后即别的常量");
        assert_eq!(ACOS_TABLE_1[0], 0x3243_f6a8, "π/2·2^29");
        assert_eq!(ACOS_TABLE_1[1024], 0x0010_0000);
    }

    #[test]
    fn acos_grid_points_exact_bits() {
        for k in 0..=1016usize {
            let x = k as f32 / 1024.0;
            assert_eq!(soft_acos(x).to_bits(), scaled29(ACOS_TABLE_1[k]), "k={k}");
            if k >= 1 {
                assert_eq!(
                    soft_acos(-x).to_bits(),
                    scaled29(PI_2P29.wrapping_sub(ACOS_TABLE_1[k])),
                    "k={k} 负数镜像"
                );
            }
        }
    }

    #[test]
    fn acos_anchor_bits() {
        assert_eq!(soft_acos(0.0).to_bits(), 0x3fc9_0fda, "acos(0)=T1[0]·2^-29");
        assert_eq!(soft_acos(1.0).to_bits(), 0);
        assert_eq!(soft_acos(-1.0).to_bits(), PI.to_bits());
        assert_eq!(soft_acos(2.0).to_bits(), 0, "|x|>1 钳到 1.0");
        assert_eq!(soft_acos(-2.0).to_bits(), PI.to_bits());
        let near = f32::from_bits(0x3f7f_ffff);
        let want = scale_down_bits(int_to_f32(0x005a_8279).to_bits(), 34);
        assert_eq!(soft_acos(near).to_bits(), want, "acos(1−2^−24)=2^−11.5");
    }

    /// 分支域：`|x|` 位型 ≤0x3F7E8000（=0.994140625，509/512）走表 1 支。
    fn first_branch(x: f32) -> bool {
        x.to_bits() & 0x7fff_ffff <= 0x3f7e_8000
    }

    /// 对 IEEE acos 的偏差上界＝独立位级模型
    /// （`evidence/parsers/probe_e0250f_acos_model.py`，摘要
    /// `e0250f-acos-model.txt`）在同一采样网格上的实测最大值加余量：表的固有
    /// 精度（10 位格点线性插值；首支在 |x|→0.994 处 f'' 陡增）。采样网格与
    /// 模型逐点相同。
    #[test]
    fn acos_close_to_ieee_and_monotonic() {
        let mut pts: Vec<(f32, f32)> = Vec::new();
        let mut max_first = 0.0f64;
        let mut max_tail = 0.0f64;
        fn note(x: f32, max_first: &mut f64, max_tail: &mut f64, pts: &mut Vec<(f32, f32)>) {
            let a = soft_acos(x);
            pts.push((x, a));
            let err = (a as f64 - (x as f64).acos()).abs();
            if first_branch(x) {
                *max_first = max_first.max(err);
            } else {
                *max_tail = max_tail.max(err);
            }
        }
        for i in -4000..=4000 {
            let x = i as f32 / 4000.0;
            note(x, &mut max_first, &mut max_tail, &mut pts);
        }
        for k in 1..=4000u32 {
            let d = (k * 0x17fff / 4000).max(1);
            for sign in [1.0f32, -1.0] {
                let x = sign * f32::from_bits(0x3f80_0000 - d);
                note(x, &mut max_first, &mut max_tail, &mut pts);
            }
        }
        pts.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (p, q) in pts.windows(2).map(|w| (w[0], w[1])) {
            assert!(
                q.1 <= p.1,
                "单调不增：x={} → {}：{} > {}",
                p.0,
                q.0,
                q.1,
                p.1
            );
        }
        eprintln!("acos max_err first-branch={max_first:e} tail={max_tail:e}");
        assert!(
            max_first < 8.1e-5,
            "首支最大误差={max_first:e}（模型 8.065612e-5）"
        );
        assert!(
            max_tail < 3.9e-5,
            "尾支最大误差={max_tail:e}（模型 3.883058e-5）"
        );
    }

    /// 独立 oracle 逐位对拍：模型只照 asm 与两表写、不参考本模块——摘要抽样
    /// 扫描（16001 点每 8 取 1）逐点等于 [`soft_acos`]。
    #[test]
    fn acos_matches_independent_model() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../evidence/summaries/e0250f-acos-model.txt"
        );
        let text = std::fs::read_to_string(path)
            .expect("e0250f-acos-model.txt 在仓（evidence/summaries/）");
        let mut checked = 0usize;
        for (ln, line) in text.lines().enumerate() {
            let Some((a, b)) = line.split_once(' ') else {
                continue;
            };
            if a.len() != 8 || b.len() != 8 {
                continue;
            }
            let (Ok(x), Ok(want)) = (u32::from_str_radix(a, 16), u32::from_str_radix(b, 16)) else {
                continue;
            };
            let got = soft_acos(f32::from_bits(x)).to_bits();
            assert_eq!(got, want, "行{}：x={a}", ln + 1);
            checked += 1;
        }
        assert_eq!(checked, 2001, "抽样行数");
    }

    #[test]
    fn fixed_trunc_truncates_toward_zero() {
        assert_eq!(fixed_trunc(0.99), 0);
        assert_eq!(fixed_trunc(-0.99), 0);
        assert_eq!(fixed_trunc(1.75), 1);
        assert_eq!(fixed_trunc(-1.75), -1);
        assert_eq!(fixed_trunc(768.0), 768);
        assert_eq!(fixed_trunc(0.75 * (1u32 << 30) as f32), 0x3000_0000);
        assert_eq!(fixed_trunc(-0.75 * (1u32 << 30) as f32), -0x3000_0000);
    }

    #[test]
    fn angle_gates_compare_magnitude_not_square() {
        let z = 0.25f32;
        assert_eq!(angle_of(0.0, 0.0, 0.0, z), z, "门不过=写零元 cell 值");
        assert_eq!(angle_of(9e-6, 0.0, 9e-6, z), z, "|v|≤1e-5");
        let a = angle_of(2e-5, 2e-5, 2e-5f32.hypot(2e-5), 0.0);
        assert!(
            (a - std::f32::consts::FRAC_PI_4).abs() < 1e-5,
            "|v|=2.83e-5 过门（v²=8e-10 不过）: {a}"
        );
        assert_eq!(angle_of(3e-5, 0.0, 3e-5, 0.0), 0.0, "r=acos(1)=0 过 r 门");
        assert_eq!(angle_of(1e-3, 0.0, 1e-3, 0.0), 0.0);
        let a = angle_of(0.0, -1e-3, 1e-3, 0.0);
        assert!((a - 4.712_389).abs() < 1e-5, "y<0: 2π−π/2={a}");
        let a1 = angle_of(-3.0, 4.0, 5.0, 0.0);
        let a2 = angle_of(3.0, -4.0, 5.0, 0.0);
        assert!((a1 - 2.214_297_4).abs() < 1e-5, "a1={a1}");
        assert!((a2 - 5.355_890).abs() < 1e-5, "a2={a2}");
        assert_ne!(a1, a2);
        assert_eq!(
            angle_of(0.0, 1.0, 1.0, 0.0).to_bits(),
            soft_acos(0.0).to_bits()
        );
        assert_eq!(
            angle_of(-1.0, 0.0, 1.0, 0.0).to_bits(),
            PI.to_bits(),
            "y=0 不折叠"
        );
    }
}
