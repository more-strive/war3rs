//! SetScreen（FUN_6f2e6520）20 调用点与调用约定（E-0063，共享桥 2 job + 零桥汇编面
//! `evidence/summaries/e0063-setscreen.txt` + `e0063-callsites.txt`）。
//!
//! **调用约定定案**：`SetScreen(ECX=屏枚举, EDX=辅助参)`——ECX 是枚举**非 this**
//! （this/单例由体内 FUN_6f2c0920 自取）。规范装载 `xor edx,edx` + `lea ecx,[edx+K]`
//! （常量）或 `mov ecx,[esi+0xNNN]`（字段驱动）。
//!
//! **模型**：14 变量点=数据驱动切换——事件处理器对象构造时携带目标屏枚举字段，
//! 命中事件分支后 `or [0x6fb662e8],1`（切屏挂起全局标志，簇内共享习语）→
//! `SetScreen(字段枚举, 0)`。屏间跳转表是数据驱动而非每点硬编码。
//!
//! EDX 辅助参语义沿 E-0063 未决②留开（恒 0 观测）。

/// SetScreen 核心（CGlueMgr 屏幕切换，E-0008 体 0x6f2e6520-0x6f2e6755）。
pub const SETSCREEN_VA: u32 = 0x6f2e_6520;
/// 切屏挂起全局标志（事件簇共享习语 `or dword [0x6fb662e8], 1`；其余位面沿未决④）。
pub const SUSPEND_FLAG_VA: u32 = 0x6fb6_62e8;
/// CGlueMgr 单例访问器（SetScreen 体内自取 this）。
pub const SINGLETON_VA: u32 = 0x6f2c_0920;
/// 无屏哨兵（切屏中态/构造初值/失败态，E-0008）。
pub const NO_SCREEN: u32 = 0x11;

/// 变量点的枚举来源形态（E-0063 汇编面实录）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArgSource {
    /// 常量枚举：`lea ecx,[edx+K]`（`xor edx,edx` 前置）。
    Constant(u8),
    /// 处理器对象字段：`mov ecx,[基址+偏移]`。
    ObjectField { base: BaseReg, offset: u32 },
    /// 全局内存：`mov ecx,[0x6fb69028]`（FUN_6f2e2790 独有形态）。
    GlobalMemory(u32),
}

/// 字段基址寄存器（E-0063：esi 主族 + edi 单点）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BaseReg {
    Esi,
    Edi,
}

/// 一条 SetScreen 调用点（E-0063 全 20 处）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Caller {
    /// `call rel32` 指令 VA（活档可验：指令字节 E8 + rel32 → SETSCREEN_VA）。
    pub call_va: u32,
    /// 宿主函数 VA（11 处为 24 屏槽3 事件分发器覆写体，见 [`super::overrides`]）。
    pub host_va: u32,
    /// ECX 装载形态。
    pub arg: ArgSource,
}

/// E-0063 全 20 调用点（先六常量、后变量点，汇编面序）。
pub const CALLERS: [Caller; 20] = [
    Caller {
        call_va: 0x6f02_9715,
        host_va: 0x6f02_9710,
        arg: ArgSource::Constant(2),
    },
    Caller {
        call_va: 0x6f1c_2baf,
        host_va: 0x6f1c_2a90,
        arg: ArgSource::Constant(0xc),
    },
    Caller {
        call_va: 0x6f28_4a1b,
        host_va: 0x6f28_48d0,
        arg: ArgSource::Constant(1),
    },
    Caller {
        call_va: 0x6f28_5050,
        host_va: 0x6f28_4f90,
        arg: ArgSource::Constant(1),
    },
    Caller {
        call_va: 0x6f2d_30d1,
        host_va: 0x6f2d_30c0,
        arg: ArgSource::Constant(2),
    },
    Caller {
        call_va: 0x6f39_1f85,
        host_va: 0x6f39_1f50,
        arg: ArgSource::Constant(0xc),
    },
    Caller {
        call_va: 0x6f29_698b,
        host_va: 0x6f29_6850,
        arg: ArgSource::ObjectField {
            base: BaseReg::Esi,
            offset: 0x180,
        },
    },
    Caller {
        call_va: 0x6f2a_eda7,
        host_va: 0x6f2a_ed50,
        arg: ArgSource::ObjectField {
            base: BaseReg::Esi,
            offset: 0x168,
        },
    },
    Caller {
        call_va: 0x6f2d_0ff4,
        host_va: 0x6f2d_0db0,
        arg: ArgSource::ObjectField {
            base: BaseReg::Esi,
            offset: 0x168,
        },
    },
    Caller {
        call_va: 0x6f2d_1a85,
        host_va: 0x6f2d_19e0,
        arg: ArgSource::ObjectField {
            base: BaseReg::Esi,
            offset: 0x1b4,
        },
    },
    Caller {
        call_va: 0x6f2d_1e25,
        host_va: 0x6f2d_1d80,
        arg: ArgSource::ObjectField {
            base: BaseReg::Esi,
            offset: 0x174,
        },
    },
    Caller {
        call_va: 0x6f2d_208d,
        host_va: 0x6f2d_1f40,
        arg: ArgSource::ObjectField {
            base: BaseReg::Esi,
            offset: 0x174,
        },
    },
    Caller {
        call_va: 0x6f2d_220e,
        host_va: 0x6f2d_2140,
        arg: ArgSource::ObjectField {
            base: BaseReg::Esi,
            offset: 0x17c,
        },
    },
    Caller {
        call_va: 0x6f2d_23a1,
        host_va: 0x6f2d_22f0,
        arg: ArgSource::ObjectField {
            base: BaseReg::Esi,
            offset: 0x178,
        },
    },
    Caller {
        call_va: 0x6f2d_25ca,
        host_va: 0x6f2d_2410,
        arg: ArgSource::ObjectField {
            base: BaseReg::Edi,
            offset: 0x250,
        },
    },
    Caller {
        call_va: 0x6f2d_2aab,
        host_va: 0x6f2d_2a80,
        arg: ArgSource::ObjectField {
            base: BaseReg::Esi,
            offset: 0x2c0,
        },
    },
    Caller {
        call_va: 0x6f2d_3009,
        host_va: 0x6f2d_2ec0,
        arg: ArgSource::ObjectField {
            base: BaseReg::Esi,
            offset: 0x270,
        },
    },
    Caller {
        call_va: 0x6f2d_3185,
        host_va: 0x6f2d_30e0,
        arg: ArgSource::ObjectField {
            base: BaseReg::Esi,
            offset: 0x174,
        },
    },
    Caller {
        call_va: 0x6f2e_27f9,
        host_va: 0x6f2e_2790,
        arg: ArgSource::GlobalMemory(0x6fb6_9028),
    },
    Caller {
        call_va: 0x6f2e_41b1,
        host_va: 0x6f2e_4170,
        arg: ArgSource::ObjectField {
            base: BaseReg::Esi,
            offset: 0x174,
        },
    },
];

/// 六常量触发场景（E-0063 §2 表逐行）。
pub const CONSTANT_SCENES: [(u32, u8, &'static str); 6] = [
    (0x6f02_9715, 2, "启动序：引擎初始化后首屏切主菜单"),
    (0x6f1c_2baf, 0xc, "存档校验/装载流程尾切结算屏"),
    (0x6f39_1f85, 0xc, "对局结束侧切结算屏"),
    (0x6f28_4a1b, 1, "载入流切 Loading"),
    (0x6f28_5050, 1, "载入流姊妹点切 Loading"),
    (0x6f2d_30d1, 2, "返回主菜单"),
];

/// 全部调用点数（xref 恰 20，E-0008 计数==E-0063 精确一致锚）。
pub const CALLER_COUNT: usize = CALLERS.len();

/// 常量点条数。
pub fn constant_count() -> usize {
    CALLERS
        .iter()
        .filter(|c| matches!(c.arg, ArgSource::Constant(_)))
        .count()
}

/// 变量点条数（13 字段 + 1 全局）。
pub fn variable_count() -> usize {
    CALLER_COUNT - constant_count()
}
