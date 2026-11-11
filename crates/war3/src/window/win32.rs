//! Win32 真后端（feature="win32"）：E-0012 契约的 FFI 落地。
//!
//! 仅转录已证调用形状；wndproc 由调用方供给（本层不造占位过程——
//! 原版两 wndproc 的消息面在 E-0018/E-0087，运行时实现另刀）。
//! 图标/光标句柄按调用序记忆：E-0012 中 Load* 先于 Register*，注册结构
//! 消费最近一次装载结果（原档存 `local_34` 字段后注册，同序）。

#[cfg(feature = "win32")]
mod imp {
    use super::super::backend::{CursorName, WindowApi};
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleA;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExA, LoadCursorA, LoadImageA, RegisterClassA, RegisterClassExA, ShowWindow,
        WNDCLASSA, WNDCLASSEXA, WNDPROC,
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
                    1,                   // IMAGE_ICON（E-0012 实参；u32 别名）
                    0,                   // cx（E-0012 实参）
                    0,                   // cy（E-0012 实参）
                    0x40,                // fuLoad=LR_DEFAULTSIZE（E-0012 实参；u32 别名）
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
                    CursorName::Id(id) => {
                        LoadCursorA(instance(), id as *const u8)
                    }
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
                    lpszMenuName: std::ptr::null(),      // E-0012：0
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
}

#[cfg(feature = "win32")]
pub use imp::Win32;

#[cfg(not(feature = "win32"))]
mod imp_stub {
    //! 非 win32 档的空占位类型：默认档可编译引用此模块；契约断言只走
    //! Recording 后端，真后端在 feature 门内。
    pub struct Win32;
}

#[cfg(not(feature = "win32"))]
pub use imp_stub::Win32;
