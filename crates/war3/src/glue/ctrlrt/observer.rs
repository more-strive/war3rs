/// `FUN_6f0bf060` = 0x40090067 注册对本体（E-0198 ③：vt+8 虚调
/// `(0x40090067,p1,p2)` 注册 + `FUN_6f056e00` 注销 + `FUN_6f0566d0`
/// 查 + `FUN_6f0bf320(8)` 清域B——注册/注销/查询/清除四原语一体；
/// vt+8 与 E-0169 ④「vt[2] 三参注册」同槽互证）。
pub const ATTACH_BODY: u32 = 0x6f0b_f060;
/// 观察者挂接类别键。
pub const KEY_OBSERVER: u32 = 0x4009_0067;
/// `FUN_6f0be4f0` = 0x40090068 fire 本体（E-0198 ③：查询
/// `FUN_6f0566d0(0x40090068)` + `DAT_6fb664c4=0x40090068` 全局落值 +
/// fire；与槽60 基体中段 [`super::targets::SLOT60_MID`] 同址）。
pub const SLOT60_FIRE_BODY: u32 = 0x6f0b_e4f0;
/// fire 全局落值 `DAT_6fb664c4`。
pub const SLOT60_FIRE_GLOBAL: usize = 0x6fb6_64c4;
/// 注销体 `FUN_6f056e00`。
pub const UNREGISTER: u32 = 0x6f05_6e00;

// ---- 粘滞字写方带（E-0198 ④ 站级 + 2026-12-03 E-0169 增补① 勘正；运行期
// 消费沿留） ----

/// +0x1d8（域A 粘滞）=1 主站：`FUN_6f0932b0`（FDF setup-apply 带，入口
/// `55 8B EC`）连片四站。**2026-12-03 勘正**：旧址 0x6f093612/2e/4d/6c 为
/// **disp32 字段地址**（指令 `mov dword ptr [ebx+0x1d8],1` 的 disp32 操作数
/// 位点）；本表改为**指令起点** 0x6f093610/62c/64b/66a（E-0169 增补①）。
pub const STICKY_A_MAIN_SITES: [u32; 4] = [0x6f09_3610, 0x6f09_362c, 0x6f09_364b, 0x6f09_366a];
/// +0x1d0（域B 粘滞）+0x1c8/+0x1d4 拷贝带起点。
///
/// **2026-12-03 勘正**：旧址 0x6f0935ee 为 disp32 字段地址；指令起点
/// 0x6f0935ec（E-0169 增补① `+0x1c8..+0x1d4` 拷贝带首指令）。
/// 同带拷贝：`+0x1cc←[edi+0x12c]`、`+0x1d0←[edi+0x130]`、`+0x1d4←xmm0`、
/// `+0x1c8←[edi+0x128]`。
pub const STICKY_COPY_BAND: u32 = 0x6f09_35ec;
/// 粘滞字宿主（FDF setup-apply 带）体入口。
pub const STICKY_HOST: u32 = 0x6f09_32b0;
/// +0x1d8 全站计数（零桥 disp 扫描口径；勘正不改口径——站表只改指令起点
/// 表述，disp 站数仍 22）。
pub const STICKY_A_SITES_TOTAL: usize = 22;
/// +0x1d0 全站计数。
pub const STICKY_B_SITES_TOTAL: usize = 14;
