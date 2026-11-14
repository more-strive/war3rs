//! 世界初始化序模型——`FUN_6f1c5bb0`（世界启动编排，5041B）+尾四体可执行转录
//! （E-0231 事实A 十三段；体全文=evidence/raw/out-20261112083545-e0212i〔E-0212〕，
//! 内层 callee 46 体=evidence/raw/out-20261114051332-e0231a）。
//!
//! 对应原版步骤：启动体 FUN_6f2848d0 双校验通过后以 `旗标&0x80000` 调入的本编排——
//! 游戏对象安置（Data.h per-slot）→世界初始化→会话切换/旗标写入→JASS VM 会话建立→
//! 终段编排（对局状态旗）→计时域清零+事件 0x80300。
//!
//! 观测通道双轨：非交互 callee 按原序走 [`WorldStartHost::call`]（VA 单源）；
//! 交互面（返回值/外域写）为具名钩。尾四体 [`finalize_start`]/[`lazy_get_001c`]/
//! [`clear_timer_fire_event`]/[`cgameui_face`] 内联转录于本模块。
//!
//! 边界（勿越）：返回值口径=编排终门 local_888（调用方判 `!=0`；反编译 void 伪影，
//! 读法注记）——本模块以 [`Result`] 承载：`Ok`=终门非零，`Err` 载短路点诊断
//! （**模型层派生自静态控制流**，原版不返回该信息）；「'lga+' 对象遍历/CGameUI
//! 域写/镜头复位」等外域写=钩不猜；本模块不自驱、不触会话对象本体（开战提交面
//! =事实B，另刀）。[`WorldStartEffects`] 透出第 12 段 FUN_6f30f6e0 的实参
//! （env+0x22a8/0x22ac 写方输入）供持有方（crate::world_runtime）施加到时钟域
//! ——也是模型层接线（原版由被调方直接写 env）。
//!
//! 落位：lib.rs 正式注册（2026-11-14 运行时班）；持有/推进对象=crate::world_runtime。

/// 非交互 callee 地址表（按十三段出现序分组注释；交互钩的 VA 亦在此注明）。
#[allow(dead_code)] // 锚表=文档面（lib pub 域无警；保留=tests `#[path]` 双编译消费方零警）
pub mod callee {
    pub const F_6F023E00: u32 = 0x6f023e00;
    pub const F_6F024AF0: u32 = 0x6f024af0;
    pub const T_6F7E2E40: u32 = 0x6f7e2e40;
    pub const F_6F1E9A50: u32 = 0x6f1e9a50;
    pub const F_6F30EA50: u32 = 0x6f30ea50; // 交互：gate_flag
    pub const F_6F026190: u32 = 0x6f026190; // 交互：置 exists
    pub const F_6F2F20E0: u32 = 0x6f2f20e0; // 交互：get_build
    pub const F_6F1C62B0: u32 = 0x6f1c62b0; // 交互：current_map_path
    pub const F_6F051310: u32 = 0x6f051310;
    pub const F_6F1BFBA0: u32 = 0x6f1bfba0; // 交互：campaign_name
    pub const F_6F1CB4E0: u32 = 0x6f1cb4e0;
    pub const F_6F1BB290: u32 = 0x6f1bb290;
    pub const F_6F76DD60: u32 = 0x6f76dd60;
    pub const F_6F214220: u32 = 0x6f214220;
    pub const F_6F20E230: u32 = 0x6f20e230;
    pub const F_6F229DA0: u32 = 0x6f229da0;
    pub const F_6F1BBD70: u32 = 0x6f1bbd70;
    pub const F_6F76E960: u32 = 0x6f76e960; // 交互：world_init（世界初始化本体，E-0212 A9）
    pub const F_6F76EE40: u32 = 0x6f76ee40;
    pub const F_6F632370: u32 = 0x6f632370;
    pub const T_6F68B420: u32 = 0x6f68b420;
    pub const T_6F6AAAC0: u32 = 0x6f6aaac0;
    pub const F_6F706140: u32 = 0x6f706140;
    pub const F_6F76EEE0: u32 = 0x6f76eee0;
    pub const F_6F68B6D0: u32 = 0x6f68b6d0;
    pub const T_6F691190: u32 = 0x6f691190;
    pub const T_6F68EDB0: u32 = 0x6f68edb0;
    pub const F_6F632260: u32 = 0x6f632260;
    pub const F_6F02FCF0: u32 = 0x6f02fcf0; // 交互：session_switch_reset（复位回调=F_6F1C9460）
    pub const F_6F1C9460: u32 = 0x6f1c9460;
    pub const F_6F35C420: u32 = 0x6f35c420;
    pub const F_6F76E2D0: u32 = 0x6f76e2d0; // 交互：gate_0x104
    pub const F_6F1C6260: u32 = 0x6f1c6260;
    pub const F_6F76E8D0: u32 = 0x6f76e8d0; // 交互：mapset_ready
    pub const F_6F76F7C0: u32 = 0x6f76f7c0;
    pub const F_6F1CCCC0: u32 = 0x6f1cccc0; // 8 文件 SHA-1
    pub const F_6F76E670: u32 = 0x6f76e670; // 交互：extras_pending（与 F_6F1E7790 合成）
    pub const F_6F1E7790: u32 = 0x6f1e7790;
    pub const F_6F1C3230: u32 = 0x6f1c3230;
    pub const F_6F7E3200: u32 = 0x6f7e3200; // 交互：jass_session（回调 F_6F2698B0/F_6F269860）
    pub const F_6F2698B0: u32 = 0x6f2698b0;
    pub const F_6F269860: u32 = 0x6f269860;
    pub const F_6F1C31A0: u32 = 0x6f1c31a0;
    pub const F_6F21E5A0: u32 = 0x6f21e5a0;
    pub const F_6F89D040: u32 = 0x6f89d040;
    pub const F_6F33A340: u32 = 0x6f33a340;
    pub const F_6F34F3A0: u32 = 0x6f34f3a0; // CGameUI getter（尾体交互）
    pub const F_6F30D610: u32 = 0x6f30d610;
    pub const F_6F186D60: u32 = 0x6f186d60;
    pub const F_6F0308B0: u32 = 0x6f0308b0;
    pub const F_6F04D3B0: u32 = 0x6f04d3b0; // 交互：read_byte
    pub const F_6F1B8AB0: u32 = 0x6f1b8ab0;
    pub const F_6F04D460: u32 = 0x6f04d460; // 交互：read_u32（两处）
    pub const F_6F356480: u32 = 0x6f356480;
    pub const F_6F357EC0: u32 = 0x6f357ec0;
    pub const F_6F3558E0: u32 = 0x6f3558e0;
    pub const F_6F366E10: u32 = 0x6f366e10;
    pub const F_6F39D7B0: u32 = 0x6f39d7b0;
    pub const F_6F30EA80: u32 = 0x6f30ea80;
    pub const F_6F35A220: u32 = 0x6f35a220; // 循环次数=读段产物（交互：loop_count）
    pub const F_6F30F6E0: u32 = 0x6f30f6e0; // 交互：rate_idx_param（env+0x22a8/0x22ac 写方）
    pub const F_6F76F860: u32 = 0x6f76f860;
    pub const F_6F34EBD0: u32 = 0x6f34ebd0;
    pub const F_6F1CBF80: u32 = 0x6f1cbf80;
    pub const F_6F0210A0: u32 = 0x6f0210a0; // 交互：probe_0210a0
    pub const F_6F1BBF60: u32 = 0x6f1bbf60;
    // —— 尾体 FUN_6f1cd100（终段编排）内层 ——
    pub const F_6F6A05C0: u32 = 0x6f6a05c0;
    pub const F_6F030AB0: u32 = 0x6f030ab0;
    pub const F_6F2537D0: u32 = 0x6f2537d0;
    pub const F_6F030ED0: u32 = 0x6f030ed0;
    pub const F_6F232390: u32 = 0x6f232390;
    pub const F_6F3618F0: u32 = 0x6f3618f0;
    pub const F_6F364A40: u32 = 0x6f364a40;
    pub const F_6F233E90: u32 = 0x6f233e90;
    pub const F_6F36FFB0: u32 = 0x6f36ffb0;
    pub const F_6F630F60: u32 = 0x6f630f60; // 'lga+' 遍历计数（交互：lga_sweep）
    pub const F_6F0BD630: u32 = 0x6f0bd630;
    pub const F_6F1C96B0: u32 = 0x6f1c96b0;
    pub const F_6F7E38C0: u32 = 0x6f7e38c0;
    pub const F_6F34DA20: u32 = 0x6f34da20; // 交互：camera_clear_pan（[mgr+0x2c]=0）
    pub const F_6F356F30: u32 = 0x6f356f30;
    pub const F_6F27CF10: u32 = 0x6f27cf10;
    pub const F_6F0E3180: u32 = 0x6f0e3180; // 交互：gfx_adapter_ok（!=-1）
    pub const F_6F057510: u32 = 0x6f057510;
    pub const F_6F1C3330: u32 = 0x6f1c3330;
    pub const F_6F24D440: u32 = 0x6f24d440; // 交互：has_pending_result
    pub const F_6F3C2890: u32 = 0x6f3c2890;
    // —— 尾体 2/3/4 内层 ——
    pub const F_6F1C1380: u32 = 0x6f1c1380;
    pub const F_6F268720: u32 = 0x6f268720;
    pub const F_6F266E10: u32 = 0x6f266e10; // 事件 0x80300 发射
    pub const F_6F354FC0: u32 = 0x6f354fc0;
}

/// 进度回调值位形（FUN_6f2b3590 实参，装载进度回调体=E-0226 字形带⑤）。
#[allow(dead_code)] // 同 callee 注
pub mod progress {
    pub const P0_01: f32 = f32::from_bits(0x3C23_D70A);
    pub const P0_02: f32 = f32::from_bits(0x3CA3_D70A);
    pub const P0_05: f32 = f32::from_bits(0x3D4C_CCCD);
    pub const P0_1: f32 = f32::from_bits(0x3DCC_CCCD);
    pub const P0_25: f32 = f32::from_bits(0x3E80_0000);
}

/// build 分支门（FUN_6f2f20e0 返回值比较；0x17ab=1.27 构建）。
#[allow(dead_code)] // 同 callee 注
pub mod build_gate {
    pub const POST_17AA: u32 = 0x17aa;
    pub const POST_178A: u32 = 0x178a;
    pub const POST_1783: u32 = 0x1783;
}

/// 世界启动旗标位（启动体实参 `local_8c & 0x80000`）。
pub const WORLD_START_FLAG: u32 = 0x80000;

/// 会话对象（game+0x30 所指）被本序写入的域。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SessionState {
    /// [会话+0x34]（FUN_6f0210a0!=0 时 |=8）。
    pub flags_0034: u32,
    /// [会话+0x38]（旗标位 0x80000 |=；E-0212 装载核折叠同域）。
    pub flags_0038: u32,
}

/// 游戏对象（DAT_6fbe4238，Data.h:0x74 per-slot）被本序写入/读取的域。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GameObject {
    /// 单例在位（FUN_6f026190 惰建）。
    pub exists: bool,
    /// [game+0x24] build（FUN_6f2f20e0 写入）。
    pub build_0024: u32,
    /// [game+0x28] 槽 u16（尾体 FUN_6f36ffb0/F_6F1C3330/F_6F356F30 实参）。
    pub slot_0028: u16,
    /// [game+8]（尾体 F_6F1C96B0 实参）。
    pub field_0008: u32,
    /// [game+0x1c]（尾体 2 惰建门）。
    pub field_001c: u32,
    /// [game+0x334]（piVar1[0xcd]，FUN_6f1cbf80 门）。
    pub flag_00cd_0334: u32,
    /// [game+0x338]（piVar1[0xce]，FUN_6f1cbf80 实参）。
    pub field_00ce_0338: u32,
    /// [game+0x3e0]=piVar1[0xf8]（编排置 1；尾体再置 1；会话生命周期复位清 0）。
    pub running_03e0: i32,
    /// [game+0x324]（尾体置 1）。
    pub started_0324: i32,
    /// [game+0x3dc]（尾体置 1）。
    pub flag_03dc: i32,
    /// [game+0x3e4]（尾体清 0）。
    pub flag_03e4: i32,
    /// [game+0x3e8]（尾体 3 清 0=E-0231 事实A 计时域候选）。
    pub timer_03e8: i32,
    /// game+0x30 所指会话对象。
    pub session: SessionState,
}

/// 交互面钩（非交互 callee 见 [`callee`]，走 [`call`](WorldStartHost::call)）。
#[allow(unused_variables)]
pub trait WorldStartHost {
    /// 非交互 callee 按原序回调（观测主通道）。
    fn call(&mut self, va: u32) {}
    /// 进度回调 FUN_6f2b3590(f)。
    fn progress(&mut self, value: f32) {}
    /// FUN_6f1c1cb0(0,0)：已有对局拆除（game.exists 置位时）。
    fn teardown_existing(&mut self, game: &mut GameObject) {}
    /// FUN_6f30ea50()&1（local_898 会话门）。
    fn gate_flag(&mut self) -> bool {
        false
    }
    /// FUN_6f2f20e0()：build/版本。
    fn get_build(&mut self) -> u32 {
        0
    }
    /// FUN_6f1c62b0()：当前地图路径（传 FUN_6f051310）。
    fn current_map_path(&mut self) -> u32 {
        0
    }
    /// FUN_6f1bfba0()：战役名串（非空→战役支）。
    fn campaign_name(&mut self) -> Option<String> {
        None
    }
    /// FUN_6f76e960(1,0)：世界初始化（E-0212 A9：.w3e 走查+w3i 旗标族+上下文装配）。
    fn world_init(&mut self) -> bool {
        false
    }
    /// FUN_6f02fcf0(FUN_6f1c9460)：会话切换+全局复位清扫（重入守卫域）。
    fn session_switch_reset(&mut self) -> bool {
        false
    }
    /// FUN_6f76e2d0(0x104)：会话门。
    fn gate_0x104(&mut self) -> bool {
        false
    }
    /// FUN_6f76e8d0()：地图集就绪探测。
    fn mapset_ready(&mut self) -> bool {
        false
    }
    /// FUN_6f76e670()/FUN_6f1e7790() 合成：任一非零→extras 未清（uVar2=0）。
    fn extras_pending(&mut self) -> bool {
        false
    }
    /// FUN_6f7e3200(F_6F2698B0, F_6F269860, uVar5, uVar2)：JASS VM 会话建立。
    fn jass_session(&mut self, arg: u32, extras_ok: bool) -> bool {
        false
    }
    /// FUN_6f1c3230(uVar2)→uVar5：JASS 会话实参打包（体 80B）。
    fn jass_arg(&mut self, extras_ok: bool) -> u32 {
        0
    }
    /// FUN_6f04d3b0(&b)：读段 byte。
    fn read_byte(&mut self) -> u8 {
        0
    }
    /// FUN_6f04d460(&u32)：读段 u32（两处：8b4/0x356480 门与 0x178a 门后 89c）。
    fn read_u32(&mut self) -> u32 {
        0
    }
    /// 读段产物 local_8a8（F_6F35A220 循环次数）。
    fn loop_count(&mut self) -> u32 {
        0
    }
    /// FUN_6f30f6e0 的 ECX clamp 输入（env+0x22a8/0x22ac 速率档写方实参）。
    fn rate_idx_param(&mut self) -> u32 {
        0
    }
    /// FUN_6f0210a0()!=0（会话+0x34|=8 门）。
    fn probe_0210a0(&mut self) -> bool {
        false
    }
    /// game vt+0x14 虚调（第 9 段）。
    fn game_vt14(&mut self, game: &mut GameObject) {}
    /// game+0x34 对象 vt+0x10 虚调（第 12 段）。
    fn game_obj34_vt10(&mut self, game: &mut GameObject) {}
    // —— 尾体交互 ——
    /// FUN_6f34f3a0()：CGameUI 在场（尾体 1/4 门）。
    fn cgameui_present(&mut self) -> bool {
        false
    }
    /// [CGameUI+0x3bc 对象+0x38c]=1：监听器脏旗（E-0213 锚）。
    fn set_listener_dirty(&mut self) {}
    /// 'lga+'(0x2b61676c) 且 +0x20==0 对象遍历（F_6F630C50 逐命中）。
    fn lga_sweep(&mut self) {}
    /// [镜头管理器+0x2c]=0（FUN_6f34da20 读后写）。
    fn camera_clear_pan(&mut self) {}
    /// FUN_6f30e9a0()!=0（在局门，尾体 1）。
    fn in_game_mode(&mut self) -> bool {
        false
    }
    /// FUN_6f0e3180()!=-1（gfx 适配器，尾体 1）。
    fn gfx_adapter_ok(&mut self) -> bool {
        false
    }
    /// FUN_6f24d440()!=0（尾体 1 收尾门）。
    fn has_pending_result(&mut self) -> bool {
        false
    }
}

/// 尾体 1：FUN_6f1cd100 终段编排（this=game；体=e0231a raw）。
///
/// 置 game+0x3e0=1/+0x324=1/+0x3dc=1/+0x3e4=0；'lga+' 暂停域对象遍历；
/// CGameUI 监听器脏旗；镜头平移清零；在局门内 F_6F356F30/F_6F27CF10。
pub fn finalize_start(game: &mut GameObject, host: &mut dyn WorldStartHost) {
    use callee::*;
    game.running_03e0 = 1;
    host.progress(0.0);
    host.call(F_6F6A05C0);
    host.call(F_6F030AB0);
    host.progress(0.0);
    host.call(F_6F2537D0);
    host.progress(0.0);
    host.call(F_6F030ED0);
    host.progress(0.0);
    host.progress(progress::P0_02);
    host.call(F_6F34F3A0);
    host.progress(progress::P0_05);
    host.progress(0.0);
    host.call(F_6F232390);
    host.call(F_6F3618F0);
    host.progress(0.0);
    host.call(F_6F364A40);
    host.progress(0.0);
    host.call(F_6F233E90);
    host.progress(0.0);
    host.call(F_6F36FFB0);
    host.set_listener_dirty(); // [CGameUI+0x3bc]+0x38c=1
    host.progress(0.0);
    host.progress(progress::P0_05);
    host.progress(0.0);
    host.progress(0.0);
    host.call(F_6F630F60);
    host.lga_sweep(); // 'lga+'∧+0x20==0 遍历（F_6F630C50 逐命中）
    host.call(F_6F0BD630);
    host.call(F_6F1C96B0); // 实参=game.field_0008
    host.call(F_6F7E38C0);
    host.call(F_6F34EBD0); // 实参=[CGameUI+0x1ac],1,1
    host.progress(progress::P0_1);
    host.call(F_6F34DA20);
    host.camera_clear_pan(); // [mgr+0x2c]=0
    host.progress(0.0);
    if host.in_game_mode() {
        host.call(F_6F356F30); // 实参=game.slot_0028
        host.call(F_6F27CF10);
    }
    game.started_0324 = 1;
    game.flag_03dc = 1;
    game.flag_03e4 = 0;
    if host.gfx_adapter_ok() {
        host.call(F_6F057510); // 0.4,0.3
    }
    host.call(F_6F1C3330); // 实参=game.slot_0028
    if host.has_pending_result() {
        host.call(F_6F3C2890);
    }
}

/// 尾体 2：FUN_6f1c3200——game+0x1c 惰建 getter（返回字段值）。
pub fn lazy_get_001c(game: &mut GameObject, host: &mut dyn WorldStartHost) -> u32 {
    if game.field_001c == 0 {
        host.call(callee::F_6F1C1380);
        host.call(callee::F_6F268720);
    }
    game.field_001c
}

/// 尾体 3：FUN_6f266ae0——game+0x3e8 清零+发事件 0x80300。
pub fn clear_timer_fire_event(game: &mut GameObject, host: &mut dyn WorldStartHost) {
    game.timer_03e8 = 0;
    host.call(callee::F_6F266E10); // (0x80300, 0)
}

/// 尾体 4：FUN_6f3599f0——CGameUI 在场→F_6F354FC0。
pub fn cgameui_face(_game: &GameObject, host: &mut dyn WorldStartHost) {
    if host.cgameui_present() {
        host.call(callee::F_6F354FC0);
    }
}

/// 世界启动编排短路点（按控制流出现序；每点=原版一处 `if` 门）。
///
/// 双假合取门（段 8 会话门∧切换、段 11 mapset∧JASS）报先读的一侧——原版无此
/// 诊断，短路点归属是模型层从静态控制流派生的（见档头「边界」）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorldStartFailure {
    /// 第 6 段：FUN_6f76e960(1,0) 世界初始化返 0（后续全部止步）。
    WorldInit,
    /// 第 8 段：会话门 FUN_6f30ea50()&1==0（切换体 FUN_6f02fcf0 仍已被调用）。
    SessionGate,
    /// 第 8 段：FUN_6f02fcf0 会话切换+复位清扫返 0。
    SessionSwitch,
    /// 第 10 段：FUN_6f76e2d0(0x104) 返 0（旗标位 0x80000 已先写入会话 +0x38）。
    Gate0x104,
    /// 第 11 段：FUN_6f76e8d0 地图集未就绪（JASS 会话 FUN_6f7e3200 仍已被调用）。
    MapsetNotReady,
    /// 第 11 段：FUN_6f7e3200 JASS VM 会话建立返 0。
    JassSession,
}

/// 成功路径透出（模型层接线面，非原版返回值）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorldStartEffects {
    /// 第 12 段 FUN_6f30f6e0 的 ECX 实参（[`WorldStartHost::rate_idx_param`]）：
    /// env+0x22a8/0x22ac 写方输入，持有方施加到时钟域（[`crate::worldclock::set_rate_tier`]）。
    pub rate_tier_param: u32,
}

/// 世界启动编排（FUN_6f1c5bb0(旗标&0x80000) 十三段转录）。
///
/// 返回=编排终门 local_888（JASS 会话成功且前序门全过的合取；调用方 FUN_6f2848d0
/// 判 `!=0`——反编译 void 伪影，返回寄存器读法注记）：`Ok`=终门非零（载透出面），
/// `Err`=终门零（载短路点）。失败时已执行段的钩照常发生（`game` 域写保留，
/// 如段 2 的 running_03e0=1 先于世界初始化门）。
#[allow(clippy::too_many_lines)]
pub fn world_start(
    game: &mut GameObject,
    host: &mut dyn WorldStartHost,
    flag_0x80000: bool,
    _hidden_ecx: u32, // F_6F024AF0/F_6F21E5A0/F_6F366E10/F_6F39D7B0 实参（值面不入观测）
    _hidden_edx: u32, // 第二处 F_6F051310 实参
) -> Result<WorldStartEffects, WorldStartFailure> {
    use callee::*;
    // 第 1 段：拆除已有对局+杂项初始化+JASS native 注册。
    host.progress(progress::P0_01);
    if game.exists {
        host.teardown_existing(game);
    }
    host.call(F_6F023E00);
    host.call(F_6F024AF0); // 实参=hidden_ecx
    host.call(T_6F7E2E40);
    host.call(F_6F1E9A50);
    let session_gate = host.gate_flag();
    // 第 2-4 段：游戏对象安置+build/slot/会话+运行旗。
    if !game.exists {
        game.exists = true; // FUN_6f026190 惰建（per-slot TLS 表写）
    }
    let build = host.get_build();
    game.build_0024 = build;
    game.running_03e0 = 1; // piVar1[0xf8]
    let _path = host.current_map_path();
    host.call(F_6F051310); // 实参=path（值面经钩观测）
                           // 第 5 段：战役支。
    let campaign = host.campaign_name();
    host.call(F_6F1CB4E0);
    if let Some(_name) = campaign.filter(|s| !s.is_empty()) {
        host.call(F_6F1BB290);
        host.call(F_6F76DD60);
        host.call(F_6F214220); // (name,0)
        host.call(F_6F20E230); // (name,0)
        host.call(F_6F229DA0);
        host.call(F_6F1BBD70);
        // 尾随 Ordinal_403 断言面（'AUCampaignScreenButton'）=编译器机制，不入观测。
    }
    // 第 6 段：世界初始化。
    let mut failure = Some(WorldStartFailure::WorldInit);
    if host.world_init() {
        // 第 7 段：十体子系统带。
        host.call(F_6F76EE40);
        host.call(F_6F632370);
        host.call(T_6F68B420);
        host.call(T_6F6AAAC0);
        host.call(F_6F706140);
        host.call(F_6F76EEE0);
        host.call(F_6F68B6D0);
        host.progress(progress::P0_1);
        host.call(T_6F691190);
        host.call(T_6F68EDB0);
        host.call(F_6F632260);
        // 第 8 段：会话切换+复位清扫（原版无条件调用后合取，不可短路）。
        let sw = host.session_switch_reset();
        failure = Some(if !session_gate {
            WorldStartFailure::SessionGate
        } else {
            WorldStartFailure::SessionSwitch
        });
        if session_gate & sw {
            // 第 9 段：旗标面。
            host.call(F_6F35C420);
            host.progress(progress::P0_1);
            host.game_vt14(game);
            host.call(F_6F051310); // 实参=hidden_edx
            host.progress(progress::P0_1);
            if flag_0x80000 {
                game.session.flags_0038 |= WORLD_START_FLAG;
            }
            // 第 10 段：会话门+"war3map"+SHA-1。
            failure = Some(WorldStartFailure::Gate0x104);
            if host.gate_0x104() {
                host.call(F_6F1C6260); // "war3map"
                host.progress(progress::P0_25);
                let mapset_ok = host.mapset_ready();
                host.call(F_6F76F7C0);
                host.call(F_6F1CCCC0); // (1,0) 8 文件 SHA-1
                let extras_ok = !host.extras_pending();
                // 第 11 段：JASS VM 会话建立（原版无条件调用后与 mapset 合取）。
                let jarg = host.jass_arg(extras_ok);
                let jass_ok = host.jass_session(jarg, extras_ok);
                failure = Some(if !mapset_ok {
                    WorldStartFailure::MapsetNotReady
                } else {
                    WorldStartFailure::JassSession
                });
                if mapset_ok & jass_ok {
                    // 第 12 段：build 分支+数据读段+速率档+会话旗。
                    if build > build_gate::POST_17AA {
                        host.call(F_6F1C31A0);
                        host.call(F_6F21E5A0); // 实参=hidden_ecx
                    }
                    host.progress(progress::P0_1);
                    host.call(F_6F89D040);
                    host.call(F_6F33A340);
                    host.call(F_6F34F3A0);
                    host.call(F_6F30D610);
                    host.call(F_6F186D60);
                    host.call(F_6F0308B0);
                    host.game_obj34_vt10(game);
                    let _byte = host.read_byte();
                    host.call(F_6F1B8AB0);
                    let v = host.read_u32();
                    if v == 0 {
                        host.call(F_6F356480); // (0,0)
                    }
                    let _v2 = if build > build_gate::POST_178A {
                        host.read_u32()
                    } else {
                        0
                    };
                    host.call(F_6F357EC0); // 实参=v2（值面经钩观测）
                    host.call(F_6F3558E0);
                    host.call(F_6F366E10); // 实参=hidden_ecx
                    if build > build_gate::POST_1783 {
                        host.call(F_6F39D7B0); // 实参=hidden_ecx
                    }
                    host.call(F_6F30EA80);
                    let n = host.loop_count();
                    for _ in 0..n {
                        host.call(F_6F35A220);
                    }
                    let rate_tier_param = host.rate_idx_param();
                    host.call(F_6F30F6E0);
                    host.call(F_6F76F860);
                    host.call(F_6F34EBD0); // (byte,1,1)
                    if game.flag_00cd_0334 != 0 {
                        host.call(F_6F1CBF80); // 实参=game.field_00ce_0338
                    }
                    if host.probe_0210a0() {
                        game.session.flags_0034 |= 8;
                    }
                    // 第 13 段：尾四体+收尾。
                    finalize_start(game, host);
                    let _ = lazy_get_001c(game, host);
                    clear_timer_fire_event(game, host);
                    cgameui_face(game, host);
                    host.call(F_6F1BBF60);
                    return Ok(WorldStartEffects { rate_tier_param });
                }
            }
        }
    }
    Err(failure.unwrap())
}
