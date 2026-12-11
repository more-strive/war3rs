//! 闪电条带·E13o 设备 vt 三表＋安装体/purecall＋E13r 五槽 resolve 双后端对偶
//! ＋E13aa slot13/slot3 体界与 GetDC 链（SPLAT-STRIP-EV4 §C/EV5 §1/EV6 §D/EV8 §10；
//! 2026-12-11 自 `lightning_strip.rs` 外移）。

// ── E13o 设备 vt 三表 resolve＋槽体表（SPLAT-STRIP-EV4 §C）／E13p 冲刷链登记面
//    （§D）（GL 命名面归设备带 E-0254 不越证；产品设备带不建模＝登记面注记） ──

/// 设备类层级三 vtable（EV4 §3.1；池名标签＝分配点源文件名，Storm 命名约定）：
/// CGxDevice 基（ctor FUN_6f0e3ee0 站 0x6f0e3f09 写）←CGxDeviceD3d（内层 ctor 双站
/// 0x6f0e80f8/0x6f0e8310 写；外层 FUN_6f0e85b0 分配 0x1EF8 B）←CGxDeviceOpenGL
/// （内层 FUN_6f0e8630 站 0x6f0e8638/0x6f0e87c9 写；外层 FUN_6f0e8900 分配 0xBFC B）。
pub const VT_CGXDEVICE_BASE: u32 = 0x6f95_d738;
pub const VT_CGXDEVICE_D3D: u32 = 0x6f95_d87c;
pub const VT_CGXDEVICE_OPENGL: u32 = 0x6f95_d960;
/// 池名标签串地址（分配点源文件名）：D3d `CGxDeviceD3d\CGxDeviceD3d.cpp`＝0x6f95d93c／
/// GL `CGxDeviceOpenGL\CGxDeviceOpenGl.cpp`＝0x6f95da14。
pub const ADDR_POOL_LABEL_D3D: u32 = 0x6f95_d93c;
pub const ADDR_POOL_LABEL_GL: u32 = 0x6f95_da14;
/// 单例安装体 `FUN_6f0e2f50`（EV4 §3.1）：`sub esi,0` 选择器 esi=1→D3d ctor（站
/// [`ST_DEVICE_CTOR_D3D_CALL`]）／0→GL ctor（[`ST_DEVICE_CTOR_GL_CALL`]）／其余→
/// 复用 [`ADDR_DEVICE_SINGLETON`] 现有单例；安装站 [`ST_DEVICE_SINGLETON_INSTALL`]；
/// 销毁双站 0x6f0e3131/0x6f0e3c50（vt+8 析构后清零）。
pub const FN_DEVICE_SINGLETON_INSTALLER: u32 = 0x6f0e_2f50;
pub const ST_DEVICE_SINGLETON_INSTALL: u32 = 0x6f0e_2fbd;
pub const ST_DEVICE_CTOR_D3D_CALL: u32 = 0x6f0e_2fa7;
pub const ST_DEVICE_CTOR_GL_CALL: u32 = 0x6f0e_2fb6;
/// 基类纯虚槽族 thunk `0x6f771134`（`jmp [0x6f94e484]`＝MSVCR120!_purecall，IAT
/// 解析在档；EV4 §3.1：vt+0x04/0x24/0x30/0x34/0x38 全族）。
pub const PURECALL_THUNK: u32 = 0x6f77_1134;
pub const PURECALL_SLOTS: [u32; 5] = [0x04, 0x24, 0x30, 0x34, 0x38];

// ── E13r 基 vt 纯虚槽族业务命名＝五槽 resolve 双后端对偶（SPLAT-STRIP-EV5 §1；
//    语义命名非符号名；GL 对偶与 slot9 两域＝EV5 新证，D3d 三槽名 E-0226 在档引用；
//    GL 命名面归设备带 E-0254 不越证＝本表为命名/目标体登记面） ──

/// 设备域窗口句柄偏移双域（EV5 §1.2）：GL **+0x578**＝GetDC 实参域（hWnd）／
/// D3d **+0x574**＝MapWindowPoints 源窗口（E-0226 在档同址）＝两后端同槽异域。
/// **E13aa/EV6 §D 写方新锚**＝主窗创建体内 `mov [edi+0x578],eax`（站
/// [`ST_DEVICE_HWND_WRITE`]），读域＝slot9 getter（[`DEVICE_VT_SLOT_RESOLVE`] 行 2）＋
/// GetDC 链体 push（[`ST_GETDC_ARG_PUSH`]）。
pub const DEVICE_FIELD_HWND_GL: u32 = 0x578;
pub const DEVICE_FIELD_HWND_D3D: u32 = 0x574;

// ── E13aa slot13 GL 体界勘正＋主窗创建体新锚（SPLAT-STRIP-EV6 §D；EV5 §G5 销案） ──

/// slot13 GL 体 `FUN_6f0e7440` **实体界**＝[0x6f0e7440,0x6f0e74da)＝**154 B**（`ret 4`
/// 站 [`ST_GL_SLOT13_RET4`]＋0x6f0e74da..df int3×6 填充）；EV5 §A「[440,4dd) 157B」记法
/// 含尾填充＝**勘正候选归 EV5 归属窗**（e0313s 摘要 §1 slot13 行同步；本窗按端点落码，
/// 不改证据档字节；W44 修正表「读法以字节为准」先例）。EV5 §G5「4dd 以远零碎」销案＝
/// 体界内无剩余段。
pub const GL_SLOT13_BODY_BEGIN: u32 = 0x6f0e_7440;
pub const GL_SLOT13_BODY_END: u32 = 0x6f0e_74da;
pub const GL_SLOT13_BODY_LEN: u32 = 154;
pub const ST_GL_SLOT13_RET4: u32 = 0x6f0e_74d7;
/// **GL 设备 vt slot3 体 `0x6f0e74e0`**（E13ah/EV7 §E 归属勘正）：唯一全段 dword
/// 引用＝[`ADDR_GL_VT_SLOT3_ENTRY`] 0x6f95d96c＝GL vtable [`VT_CGXDEVICE_OPENGL`]
/// +0x0c＝**slot3**（与 slot13 vt+0x34 在表内相隔 10 槽——**非相邻函数关系**；
/// EV6 §D「0x6f0e74e0 起＝下一函数主窗创建体」记法只对「是主窗创建体」一半，漏了
/// 「它是 GL vt slot3 槽体」这层）。体界 [0x6f0e74e0, 0x6f0e75f1)＝**273B（0x111）**
/// （E13ar/EV8 §10.4 记法裁定＝三方一致：Ghidra range 含端 [0x6f0e74e0,0x6f0e75f0]
/// total_bytes=273＋零桥线性覆盖 273B；EV7 摘要 §5.3「377B」系探针手写字面量销案，
/// EV7 详情档「端点差 0x110＝272B」系把含端 range.end 误当开区间差 1，同 slot13
/// 「157B」先例）（`ret 0x14` [`ST_GL_SLOT3_RET`] 0x6f0e75d5＋失败路 ret 0x14
/// 0x6f0e75ee，末站 3B 止于 0x6f0e75f1，后随 int3×15）：先 `call` 基表 slot3
/// [`FN_BASE_VT_SLOT3_BODY`] 0x6f0e4f10（矩形复制到 +0x94/+0xa4）→
/// `mov [0x6fbc546c],1`→`call FUN_6f0e7d10`（主窗创建，[`ST_MAIN_WINDOW_CREATE_CALL`]）
/// →**`mov [edi+0x578],eax`（[`ST_DEVICE_HWND_WRITE`]＝hWnd 域写站，锚不受影响
/// 仍有效）**→test eax 非零门→[dev+0x94] 装载支→GetDC 链→七字段初始化→
/// `[0x6fbc5450]=arg`→`[0x6fbc546c]=0`→`ret 0x14`；失败路 `call [vt+0x10]`（slot4）。
pub const FN_MAIN_WINDOW_CREATE_BODY: u32 = 0x6f0e_74e0;
/// GL vt slot3 归属锚：dword 引用站 0x6f95d96c（＝GL vtable+0x0c）与体界。
pub const GL_VT_SLOT3_TARGET: u32 = 0x6f0e_74e0;
pub const ADDR_GL_VT_SLOT3_ENTRY: u32 = 0x6f95_d96c;
/// slot13 dword 引用站 0x6f95d994（＝GL vtable+0x34；slot3/slot13 相隔 13−3=10 槽）。
pub const ADDR_GL_SLOT13_ENTRY: u32 = 0x6f95_d994;
/// GL vt slot3 体界（E13ah 端点式；**E13ar 勘正＝尾端 0x6f0e75f1、长度 273B**——
/// 旧值 0x6f0e75f0/272B 系 Ghidra 含端 range.end 误当开区间差 1）。
pub const GL_SLOT3_BODY_BEGIN: u32 = 0x6f0e_74e0;
pub const GL_SLOT3_BODY_END: u32 = 0x6f0e_75f1;
/// GL vt slot3 体长＝273B（E13ar；D3d slot3 体 0x6f0ebf70 Ghidra total_bytes=122
/// 同口径参照）。
pub const GL_SLOT3_BODY_LEN: u32 = 273;
/// 基表 slot3 体 `FUN_6f0e4f10`（GL slot3 首调＝矩形复制到 +0x94/+0xa4）。
pub const FN_BASE_VT_SLOT3_BODY: u32 = 0x6f0e_4f10;
pub const ST_GL_SLOT3_BASE_CALL: u32 = 0x6f0e_74f7;
pub const ST_GL_SLOT3_RET: u32 = 0x6f0e_75d5;
pub const ST_GL_SLOT3_FAILPATH_RET: u32 = 0x6f0e_75ee;
/// D3d 对偶：D3d vtable [`VT_CGXDEVICE_D3D`] slot3＝0x6f0ebf70；同构站
/// `mov [ebx+0x578],eax`（[`ST_D3D_SLOT3_HWND_WRITE`] 0x6f0ebfc8）＋ret 0x14
/// ＝与 GL 同语义（E-0226 槽12/13 对偶域延伸）。
pub const FN_D3D_VT_SLOT3_BODY: u32 = 0x6f0e_bf70;
pub const ST_D3D_SLOT3_HWND_WRITE: u32 = 0x6f0e_bfc8;
pub const ST_MAIN_WINDOW_CREATE_CALL: u32 = 0x6f0e_750d;
pub const ST_MAIN_WINDOW_FLAG_SET: u32 = 0x6f0e_7501;
pub const ADDR_MAIN_WINDOW_FLAG: u32 = 0x6fbc_546c;
pub const ST_DEVICE_HWND_WRITE: u32 = 0x6f0e_7512;
/// GL GetDC 链体 `FUN_6f0e78b0`（设备初始化域；E-0254 事实B 宿主）关键站两钉：
/// `0x6f0e78b3` `ffb678050000` push [esi+0x578]（GetDC 实参域=hWnd）／`0x6f0e78b9`
/// `ff1520e8946f` call [0x6f94e820]＝USER32!GetDC（IAT 直读→[esi+0x57c]=HDC＝
/// E-0106 ⑩ gamma 链同域对合）。
pub const FN_GETDC_CHAIN_BODY: u32 = 0x6f0e_78b0;
pub const ST_GETDC_ARG_PUSH: u32 = 0x6f0e_78b3;
pub const ST_GETDC_CALL: u32 = 0x6f0e_78b9;
/// slot13 GL 体 MapWindowPoints 调用站 `0x6f0e7486`（`ff1530e8946f` call
/// [0x6f94e830]＝USER32!MapWindowPoints IAT 直读；前序 cvttss2si(+0xbf0/+0xbec)
/// 浮点截断）。
pub const ST_MAPWINDOWPOINTS_CALL: u32 = 0x6f0e_7486;
/// slot14 GL 体面积门两钉：`0x6f0f0a56` `0f2f0d8c0d956f` comiss xmm1,[0x6f950d8c]
/// ＝1.0f（=[`ADDR_F32_1_0`]）／`0x6f0f0a5d` `0f97c0` seta al（布尔）；体头钉
/// `0x6f0f0a30` movss xmm1,[ecx+0xbf0]＝(h−y)·(w−x)>1.0f 面积门（E-0300 在档）。
pub const ST_SURFACE_GATE_COMISS: u32 = 0x6f0f_0a56;
pub const ST_SURFACE_GATE_SETA: u32 = 0x6f0f_0a5d;
/// RTTI 型名串三件（EV5 §1.4 活档直读）：基 TD 0x6fb7e454 name@+8＝`.?AVCGxDevice@@`
/// （E-0106 锚对合）／D3d `.?AVCGxDeviceD3d@@` 命中 0x6fb7e48c／GL
/// `.?AVCGxDeviceOpenGl@@`（**小写 l**＝池名标签 0x6f95da14 同形）命中 0x6fb7e4a8。
pub const ADDR_RTTI_TD_BASE: u32 = 0x6fb7_e454;
pub const ADDR_RTTI_NAME_D3D: u32 = 0x6fb7_e48c;
pub const ADDR_RTTI_NAME_GL: u32 = 0x6fb7_e4a8;

/// 基 vt 纯虚槽族 resolve 行（EV5 §1.1；slot N＝vt+N·4 序号约定＝slot1/9/12/13/14）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeviceVtSlotResolve {
    /// vt 槽偏移。
    pub slot: u32,
    /// CGxDevice 基表目标体（全族＝[`PURECALL_THUNK`]）。
    pub base: u32,
    /// CGxDeviceD3d 表目标体。
    pub d3d: u32,
    /// CGxDeviceOpenGL 表目标体。
    pub gl: u32,
    /// 语义名（EV5 §1 命名定谳；语义命名非符号名）。
    pub name: &'static str,
    /// 双后端对偶域注记。
    pub note: &'static str,
}

/// 基 vt 纯虚槽族五槽业务命名表（EV5 §1：基表全 [`PURECALL_THUNK`] _purecall 强制
/// 后端实现，D3d/GL 派生目标体 resolve＝零 E8 caller 纯虚派发域；slot12/13 GL 体界
/// 29B/157B/61B＝摘要转录；slot9 双体 7B＝`mov eax,[ecx+±hWnd 域]; ret`）。
pub const DEVICE_VT_SLOT_RESOLVE: [DeviceVtSlotResolve; 5] = [
    DeviceVtSlotResolve {
        slot: 0x04,
        base: PURECALL_THUNK,
        d3d: 0x6f0e_f170,
        gl: 0x6f0e_a310,
        name: "apply（通道施加）",
        note: "＝[DEVICE_VT_SLOT_BODIES] 首行 apply 站（E13p 通道语义表承载）",
    },
    DeviceVtSlotResolve {
        slot: 0x24,
        base: PURECALL_THUNK,
        d3d: 0x6f0e_c230,
        gl: 0x6f0e_78a0,
        name: "GetWindowHandle（hWnd getter）",
        note: "GL 体 mov eax,[ecx+0x578]（[DEVICE_FIELD_HWND_GL]=GetDC 实参域，[ST_GETDC_ARG_PUSH]/[ST_GETDC_CALL] 域锚）/D3d mov eax,[ecx+0x574]（[DEVICE_FIELD_HWND_D3D]=MapWindowPoints 源窗口，E-0226）；双体 7B",
    },
    DeviceVtSlotResolve {
        slot: 0x30,
        base: PURECALL_THUNK,
        d3d: 0x6f0e_cc50,
        gl: 0x6f0f_0a70,
        name: "GetRenderTargetRect（渲染目标矩形 getter）",
        note: "GL 29B＝movdqu [ecx+0xbe4]→[out] 4 dword（视口矩形域 dev+0xbe4..0xbf3）ret 4/D3d this+0x720..0x72c 直拷（E-0226）＝两域异址同语义",
    },
    DeviceVtSlotResolve {
        slot: 0x34,
        base: PURECALL_THUNK,
        d3d: 0x6f0e_cce0,
        gl: 0x6f0e_7440,
        name: "GetClientScreenOrigin（客户区屏幕坐标 getter）",
        note: "GL 154B 实体 [GL_SLOT13_BODY_BEGIN,GL_SLOT13_BODY_END)＝cvttss2si(+0xbf0/+0xbec)→MapWindowPoints（[ST_MAPWINDOWPOINTS_CALL] IAT）→cvtdq2ps 回浮点出参（EV6 §D 体界勘正＝EV5「157B」含尾填充）/D3d MapWindowPoints(this+0x574,NULL)（E-0226）＝逐语义对偶",
    },
    DeviceVtSlotResolve {
        slot: 0x38,
        base: PURECALL_THUNK,
        d3d: 0x6f0e_cb40,
        gl: 0x6f0f_0a30,
        name: "CheckDeviceSurface（设备面有效/恢复门）",
        note: "GL 61B＝(h−y)·(w−x)>1.0f comiss+seta 布尔（[ST_SURFACE_GATE_COMISS]/[ST_SURFACE_GATE_SETA]，E-0300 视口面积门）/D3d TestCooperativeLevel+GetClientRect 最小化门+Reset 链（E-0226/E-0175）＝两后端同答「设备面当前可用否/恢复」",
    },
];
/// wrapper 派发站字节 re-pin（EV4 §3.3）：FUN_6f0e34b0 `call [eax+0x98]`＝
/// [`ST_DISPATCH_VT98`]（b082 站）／FUN_6f0e38d0 `call [eax+0x64]`＝
/// [`ST_DISPATCH_VT64`]（b08c 站）／FUN_6f0e35b0 `call [ebx+0x68]`＝
/// [`ST_DISPATCH_VT68`]（b0b5 站）／FUN_6f0e3670 尾跳 `jmp [eax+0x78]`＝
/// [`ST_DISPATCH_VT78_TAILJMP`]（b0ca 站）＝EV3 双计数器谱字节级对合。
pub const ST_DISPATCH_VT98: u32 = 0x6f0e_34b9;
pub const ST_DISPATCH_VT64: u32 = 0x6f0e_38d9;
pub const ST_DISPATCH_VT68: u32 = 0x6f0e_362e;
pub const ST_DISPATCH_VT78_TAILJMP: u32 = 0x6f0e_367e;

/// 设备 vt 槽目标体行（EV4 §3.2 三表 resolve ▲ 行＋apply 站；GL 命名面归设备带
/// E-0254 不越证）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeviceVtSlotBody {
    /// vt 槽偏移。
    pub slot: u32,
    /// CGxDevice 基表目标体。
    pub base: u32,
    /// CGxDeviceD3d 表目标体。
    pub d3d: u32,
    /// CGxDeviceOpenGL 表目标体。
    pub gl: u32,
    /// 槽体语义（EV4 §3.4 转录摘要句；GL 命名面不越证）。
    pub note: &'static str,
}

/// 设备 vt 槽体表（EV4 §3.2/§3.4 本窗五槽：apply 站 vt+0x04＝基 [`PURECALL_THUNK`]
/// 纯虚强制后端实现／0x78 D3d＝E9 尾跳回基体别名入口）。
pub const DEVICE_VT_SLOT_BODIES: [DeviceVtSlotBody; 5] = [
    DeviceVtSlotBody {
        slot: 0x04,
        base: PURECALL_THUNK,
        d3d: 0x6f0e_f170,
        gl: 0x6f0e_a310,
        note: "apply 站：GL ch0-3 通道施加（493B）/D3d ch0-4（349B）＝E13p 通道语义表",
    },
    DeviceVtSlotBody {
        slot: 0x64,
        base: 0x6f0e_7030,
        d3d: 0x6f0e_7030,
        gl: 0x6f0e_7030,
        note: "三表同体 29B＝[dev+0x228]=arg（条带尾段 b08c vt+0x64(2) 目标域）",
    },
    DeviceVtSlotBody {
        slot: 0x68,
        base: 0x6f0e_5bc0,
        d3d: 0x6f0e_ea50,
        gl: 0x6f0f_17a0,
        note: "基 12B 计数体 [dev+0x5c]+=arg（ret 0x34＝13 栈参）/D3d 461B 绘制提交（先调基计数＋实参镜像 DAT_6fbc5ea0..＋纹理级绑定 FUN_6f0edd10([dev+0x228],0x4000,&[dev+0x6c0+slot*4],0xc000,dev+0x6d8)＋D3D 对象 vt +0x30/+0x164/+0x190）/GL 301B 绘制提交（先调基计数＋增容门 [dev+0xb88]<arg0＋实参镜像 DAT_6fbc5f74..＋FUN_6f0f1370＋扩展门 DAT_6fbc5df8≠0→(*DAT_6fbc5dfc)(0,slot)）",
    },
    DeviceVtSlotBody {
        slot: 0x78,
        base: 0x6f0e_5c50,
        d3d: 0x6f0e_eeea,
        gl: 0x6f0f_1b60,
        note: "基 1B 空 ret（CC padding 至 5c5c）＝基/D3d 实效 no-op/D3d 5B E9 尾跳回基体＝别名入口（e9ab6dffff）/GL 29B 扩展门 DAT_6fbc5df8≠0→尾跳 [0x6fbc5e00] 扩展分派表",
    },
    DeviceVtSlotBody {
        slot: 0x98,
        base: 0x6f0e_5840,
        d3d: 0x6f0e_5840,
        gl: 0x6f0e_5840,
        note: "三表同体 749B＝UV 区镜像+变更侦测（arg=&[rec+0x20] UV 区 6 dword→[dev+0x38c..0x3a3]，对 [dev+0x508..0x51f] 逐 dword 比对→[dev+0x520]=changed?1:0）",
    },
];
