//! Win32 真后端（feature="win32"）：E-0012 契约的 FFI 落地 + E-0104 泵
//! 契约的四消息 API 静态接线（`Win32Pump`——E-0099 未决②静态半边）。
//!
//! 仅转录已证调用形状；wndproc 由调用方供给（本层不造占位过程——
//! 原版两 wndproc 的消息面在 E-0018/E-0087，运行时实现另刀）。
//! 图标/光标句柄按调用序记忆：E-0012 中 Load* 先于 Register*，注册结构
//! 消费最近一次装载结果（原档存 `local_34` 字段后注册，同序）。
//! 泵侧运行期窗口验证沿留（E-0078 未决④）；默认档契约断言全走
//! `window::recording::RecordingPump`。

#[cfg(feature = "win32")]
mod imp {
    use super::super::backend::{CursorName, WindowApi};
    use super::super::pump::{
        engine_prefilter, PrefilterIo, PrefilterRuntime, PumpHost, RingLog16, UiMsg,
    };
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleA;
    use windows_sys::Win32::System::Threading::Sleep;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExA, DispatchMessageA, GetMessageA, LoadCursorA, LoadImageA, PeekMessageA,
        RegisterClassA, RegisterClassExA, SendMessageA, ShowWindow, TranslateAcceleratorA,
        TranslateMessage, MSG, WNDCLASSA, WNDCLASSEXA, WNDPROC,
    };

    /// Win32 后端。
    #[derive(Default)]
    pub struct Win32 {
        icon: usize,
        cursor: usize,
    }

    fn cstr_nul(s: &str) -> Vec<u8> {
        let mut v = Vec::with_capacity(s.len() + 1);
        v.extend_from_slice(s.as_bytes());
        v.push(0);
        v
    }

    type CVoid = core::ffi::c_void;

    fn instance() -> *mut CVoid {
        unsafe { GetModuleHandleA(std::ptr::null()) }
    }

    impl WindowApi for Win32 {
        fn get_module_handle(&mut self) -> u32 {
            instance() as u32
        }

        fn load_image_icon(&mut self, name: &str) -> u32 {
            let n = cstr_nul(name);
            let h = unsafe {
                LoadImageA(
                    instance(),
                    n.as_ptr(),
                    1,    // IMAGE_ICON（E-0012 实参；u32 别名）
                    0,    // cx（E-0012 实参）
                    0,    // cy（E-0012 实参）
                    0x40, // fuLoad=LR_DEFAULTSIZE（E-0012 实参；u32 别名）
                )
            };
            self.icon = h as usize;
            self.icon as u32
        }

        fn load_cursor(&mut self, name: CursorName) -> u32 {
            let h = unsafe {
                match name {
                    CursorName::File(f) => {
                        let n = cstr_nul(f);
                        LoadCursorA(instance(), n.as_ptr())
                    }
                    // 原档形状：回退支仍带模块实例（E-0012），非 NULL 实例惯用法。
                    CursorName::Id(id) => LoadCursorA(instance(), id as *const u8),
                }
            };
            self.cursor = h as usize;
            self.cursor as u32
        }

        fn register_class_ex(&mut self, style: u32, wndproc: usize, class: &str) -> u16 {
            let c = cstr_nul(class);
            unsafe {
                let wc = WNDCLASSEXA {
                    cbSize: std::mem::size_of::<WNDCLASSEXA>() as u32, // 原档 0x30
                    style,
                    lpfnWndProc: std::mem::transmute::<usize, WNDPROC>(wndproc),
                    cbClsExtra: 0,
                    cbWndExtra: 0,
                    hInstance: instance(),
                    hIcon: self.icon as *mut _,
                    hCursor: self.cursor as *mut _,
                    hbrBackground: std::ptr::null_mut(),
                    lpszMenuName: std::ptr::null(),
                    lpszClassName: c.as_ptr(),
                    hIconSm: std::ptr::null_mut(),
                };
                RegisterClassExA(&wc)
            }
        }

        fn register_class(&mut self, style: u32, wndproc: usize, class: &str) -> u16 {
            let c = cstr_nul(class);
            unsafe {
                let wc = WNDCLASSA {
                    style,
                    lpfnWndProc: std::mem::transmute::<usize, WNDPROC>(wndproc),
                    cbClsExtra: 0,
                    cbWndExtra: 0,
                    hInstance: instance(),
                    hIcon: std::ptr::null_mut(), // E-0012：BlizPlay 类 hIcon=0
                    hCursor: self.cursor as *mut _, // 调用方先 LoadCursorA(NULL,0x7f00)（E-0012）
                    hbrBackground: std::ptr::null_mut(), // E-0012：0
                    lpszMenuName: std::ptr::null(), // E-0012：0
                    lpszClassName: c.as_ptr(),
                };
                RegisterClassA(&wc)
            }
        }

        fn create_window_ex(
            &mut self,
            ex: u32,
            class: &str,
            title: &str,
            style: u32,
            x: i32,
            y: i32,
            w: i32,
            h: i32,
            param: u32,
        ) -> u32 {
            let c = cstr_nul(class);
            let t = cstr_nul(title);
            unsafe {
                CreateWindowExA(
                    ex, // WINDOW_EX_STYLE（u32 别名）
                    c.as_ptr(),
                    t.as_ptr(),
                    style, // WINDOW_STYLE（u32 别名）
                    x,
                    y,
                    w,
                    h,
                    std::ptr::null_mut(), // parent（E-0012：0）
                    std::ptr::null_mut(), // menu（E-0012：0）
                    instance(),
                    param as *const core::ffi::c_void,
                ) as u32
            }
        }

        fn show_window(&mut self, hwnd: u32, cmd: i32) {
            unsafe { ShowWindow(hwnd as *mut CVoid, cmd) };
        }
    }

    // -----------------------------------------------------------------------
    // 泵 Win32 真后端（E-0104 泵契约 × E-0099 未决②静态半边）：四消息
    // API FFI + 引擎侧状态承载。运行期窗口验证沿留（E-0078 未决④）。
    // -----------------------------------------------------------------------

    /// UI sink 注入面：引擎内部分发器 `FUN_6f14e350` 的 Rust 面（非
    /// FFI——`[0x6fbda9d8]` sink 数组元素的进程内等价物），调用方注入。
    pub type UiSink = Box<dyn FnMut(&mut UiMsg) -> bool>;

    /// 泵预滤 IO 的 FFI 面：`TranslateAcceleratorA`/中继 `SendMessageA`
    /// 真调用；sink 步进委托注入列表。
    struct Win32PrefilterIo<'a> {
        msg_raw: &'a mut MSG,
        sinks: &'a mut [UiSink],
        relay_hwnd: u32,
    }

    impl PrefilterIo for Win32PrefilterIo<'_> {
        fn translate_accelerator(&mut self, hwnd: u32, accel: u32, _msg: &mut UiMsg) -> bool {
            // raw：TranslateAcceleratorA(项 hWnd, 项 hAccTable, msg)（E-0094 ③）
            unsafe {
                TranslateAcceleratorA(hwnd as *mut CVoid, accel as *mut CVoid, self.msg_raw) != 0
            }
        }

        fn ui_sink_dispatch(&mut self, msg: &mut UiMsg) -> bool {
            // raw：sink 循环逐元素调 UI 分发器，任一非 0 停（E-0117 事实④）
            self.sinks.iter_mut().any(|f| f(msg))
        }

        fn relay(&mut self, msg_id: u32, msg: &UiMsg) {
            // raw：SendMessageA(DAT_6fbda9a8, 0x407, 0, msg 指针)
            unsafe {
                SendMessageA(
                    self.relay_hwnd as *mut CVoid,
                    msg_id,
                    0,
                    msg as *const UiMsg as isize,
                );
            }
        }
    }

    /// 泵 Win32 真后端：`PumpHost` 的 FFI 实现（PeekMessageA/GetMessageA/
    /// TranslateMessage/DispatchMessageA + 预滤 FFI 面）；引擎侧状态
    /// （环/空闲门/态槽）以字段承载——原版为 DAT_* 全局，本进程无对应
    /// 存储，由本类型作宿主。
    pub struct Win32Pump {
        /// 原始 MSG 缓冲（`UiMsg` 三字段投影源；lParam/time/pt 不投影——
        /// E-0104 分发器不读 lparam）。
        msg: MSG,
        /// 引擎环形记录队列（退出对=读游标/填充界；压入侧
        /// `window::input_wndproc`——E-0174 D7）。
        pub ring: RingLog16,
        /// 空闲链门快照（`DAT_6fb673ec`；引擎 wndproc WM_ACTIVATEAPP 写）。
        pub idle_gate: u32,
        /// 空闲探针读数（`FUN_6f155870`=空闲件表头非零；宿主设置）。
        pub idle_probe_on: bool,
        /// WM_QUIT 态槽写入记录（值 0xE）。
        pub quit_state: Option<u32>,
        /// 尾序计数。
        pub tail_count: u32,
        /// 预滤运行时（`DAT_*` 快照 + 三查询读数——E-0104 `PrefilterRuntime`）。
        pub prefilter_rt: PrefilterRuntime,
        /// UI sink 列表（空表+`sink_count=0` 即 raw 关闭态）。
        pub sinks: Vec<UiSink>,
    }

    impl Default for Win32Pump {
        fn default() -> Self {
            Self::new()
        }
    }

    impl Win32Pump {
        pub fn new() -> Self {
            Win32Pump {
                msg: unsafe { std::mem::zeroed() },
                ring: RingLog16::default(),
                idle_gate: 0,
                idle_probe_on: false,
                quit_state: None,
                tail_count: 0,
                prefilter_rt: PrefilterRuntime::default(),
                sinks: Vec::new(),
            }
        }

        /// 当前 MSG 的 `UiMsg` 投影（`[hwnd/message/wParam]`）。
        fn project(&self) -> UiMsg {
            UiMsg {
                hwnd: self.msg.hwnd as u32,
                message: self.msg.message,
                wparam: self.msg.wParam as u32,
            }
        }
    }

    impl PumpHost for Win32Pump {
        fn peek(&mut self, msg: &mut UiMsg) -> bool {
            // raw：PeekMessageA(msg,0,0,0,0)——PM_NOREMOVE 探询
            let has = unsafe {
                PeekMessageA(
                    &mut self.msg,
                    std::ptr::null_mut(),
                    0,
                    0,
                    super::super::pump::targets::PEEK_FLAGS,
                )
            } != 0;
            if has {
                *msg = self.project();
            }
            has
        }

        fn get(&mut self, msg: &mut UiMsg) -> bool {
            // raw：仅返回 0（WM_QUIT）出环；-1（错误）按 raw 形继续消费
            let r = unsafe { GetMessageA(&mut self.msg, std::ptr::null_mut(), 0, 0) };
            let ok = r != 0;
            if ok {
                *msg = self.project();
            }
            ok
        }

        fn translate(&mut self, _msg: &UiMsg) {
            unsafe { TranslateMessage(&self.msg) };
        }

        fn dispatch(&mut self, _msg: &UiMsg) {
            unsafe { DispatchMessageA(&self.msg) };
        }

        fn prefilter(&mut self, msg: &mut UiMsg) -> bool {
            let rt = self.prefilter_rt.clone();
            let relay_hwnd = rt.relay_hwnd;
            let mut io = Win32PrefilterIo {
                msg_raw: &mut self.msg,
                sinks: &mut self.sinks,
                relay_hwnd,
            };
            engine_prefilter(&mut io, &rt, msg)
        }

        fn exit_pair_changed(&mut self) -> bool {
            // raw：[0x6fbdab7c] != [0x6fbdab78]
            self.ring.read_cursor != self.ring.fill_bound
        }

        fn write_quit_state(&mut self, value: u32) {
            self.quit_state = Some(value);
        }

        fn idle_gate_open(&mut self) -> bool {
            // raw：cmp [0x6fb673ec],0 / jne 整链跳过——门==0 才走链
            self.idle_gate == 0
        }

        fn idle_probe(&mut self) -> bool {
            self.idle_probe_on
        }

        fn idle_work(&mut self) {
            // raw：FUN_6f1552e0（读 [0x6fbdac04]）→ FUN_6f155860=Sleep(探针值)
            // ——宿主侧无工件读数，按兜底节流形 Sleep（E-0117 事实③）
            unsafe { Sleep(1) };
        }

        fn exit_tail(&mut self) {
            self.tail_count += 1;
        }
    }
}

#[cfg(feature = "win32")]
pub use imp::{Win32, Win32Pump};

#[cfg(not(feature = "win32"))]
mod imp_stub {
    //! 非 win32 档的空占位类型：默认档可编译引用此模块；契约断言只走
    //! Recording 后端，真后端在 feature 门内。
    pub struct Win32;

    /// 泵真后端占位（非 win32 档不可构造——默认测试走
    /// `window::recording::RecordingPump`）。
    pub struct Win32Pump;
}

#[cfg(not(feature = "win32"))]
pub use imp_stub::{Win32, Win32Pump};
