//! UI 键路由分发器（E-0094 ③：UiObject/is_activate_type/ui_dispatch 跳表面）。
use super::*;

/// UI 对象投影（`FUN_6f149710` 解析结果的消费字段，偏移按 raw）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UiObject {
    /// `+0x4` 标志位（位 [`targets::OBJ_FLAGS_NO_ACTIVATE`]=RETURN 不激活）。
    pub flags: u32,
    /// `+0x10` 类型（4/10=字符宿主；6/10/0x10/0x14=激活路）。
    pub obj_type: u32,
    /// `+0x14` 子窗句柄（`GetWindowLongA(child, GWL_ID)` 取柄）。
    pub child_hwnd: u32,
}

/// 分发器 IO 面（被调效果；thiscall 链在测试以记录器承载）。
pub trait UiDispatchIo {
    /// `FUN_6f149710(hwnd)`：hwnd→窗口对象解析（体=E-0094 ⑤：子表
    /// `[this+0x18]` 计数 / `[this+0x1c]` 数组逐个 `child->vt+0x4C` 槽19）。
    fn resolve(&mut self, hwnd: u32) -> Option<UiObject>;
    /// `GetWindowLongA(child_hwnd, GWL_ID(-0x10)) & 4`（ESC 链第三门；
    /// 仅 type==4 时调用，raw 汇编次序）。
    fn gwl_id_and4(&mut self, child_hwnd: u32) -> bool;
    /// `FUN_6f14b7c0(this)`（ESC 激活链；this=分发器管理器，返回值直返）。
    fn esc_activate(&mut self) -> bool;
    /// `FUN_6f14af70(obj, (char)wparam)`（type4 字符插入；this=obj）。
    fn char_type4(&mut self, obj: &UiObject, ch: u8) -> bool;
    /// `FUN_6f14afa0(obj, (char)wparam)`（type10 字符插入；this=obj）。
    fn char_type10(&mut self, obj: &UiObject, ch: u8) -> bool;
    /// `FUN_6f14d370()` = `MessageBeep(0)`（无效输入哔声）。
    fn message_beep(&mut self);
    /// 激活路 `obj->vt+0x1C`（槽7 激活/默认动作；this=obj）。
    fn activate_default(&mut self, obj: &UiObject) -> bool;
    /// 焦点门 `FUN_6f14b050`（`this+4 == FUN_6f14d670()`）。
    fn tab_focus_gate(&mut self) -> bool;
    /// 修饰键三态探针 `FUN_6f14d8b0(ecx)`（ecx∈{0,1,2}→VK {0x11,0x10,
    /// 0x12}、其他→VK 0 仍查询；`GetKeyState`&0xf000——E-0117 事实④定案，
    /// 形状 [`modifier_vk`]/[`modifier_state`]）。
    fn modifier_probe(&mut self, which: u32) -> bool;
    /// 列表内焦点步 `FUN_6f14bca0`（±1 环绕；this=管理器）。
    fn list_focus_step(&mut self) -> bool;
    /// 兄弟遍历 `FUN_6f14d190(this, arg)`（arg=探针 `d8b0(1)` 结果）。
    fn sibling_walk(&mut self, arg: bool) -> bool;
    /// `IsDialogMessageA(this+4 hwnd, msg)`（默认尾；返回其值）。
    fn is_dialog_message(&mut self, hwnd: u32, msg: &UiMsg) -> bool;
}

/// 跳表 0 路判定：索引=`type-6` ∈`[0,0xe]`（raw `83 c1 fa`=add ecx, imm8 0xfa
/// **符号扩展 -6**，即减 6；E-0094 ④ 口径「索引=type-6」）且索引字节表该位==0
/// （活档：仅 type∈{6,10,0x10,0x14}）。
pub fn is_activate_type(obj_type: u32) -> bool {
    let idx = obj_type.wrapping_sub(6); // raw add ecx,-6（imm8 0xfa 符号扩展）
    if idx > 0xE {
        return false; // raw `ja` → 默认路
    }
    targets::JUMPTABLE_INDEX_BYTES[idx as usize] == 0
}

/// UI 键路由分发器（`FUN_6f14e350` raw 逐行转录）；返回值=raw `eax`。
///
/// `this_hwnd` = 分发器管理器 `+0x4` 字段读数（焦点门比对值 + 默认尾
/// `IsDialogMessageA` 实参，raw `*(HWND*)(in_ECX+4)`）。
///
/// 分支次序（汇编锚）：ESC（`0x6f14e35a`）→ WM_CHAR（`0x6f14e396`，未处理
/// 哔声返 1 于 `0x6f14e3da/3e0`）→ VK_RETURN 激活（`0x6f14e3ea`）→ 焦点门+TAB
/// 修饰键路由（`0x6f14e432`）→ 默认尾 `IsDialogMessageA`（`0x6f14e493`）。
pub fn ui_dispatch(io: &mut impl UiDispatchIo, this_hwnd: u32, msg: &UiMsg) -> bool {
    // ① ESC+KEYDOWN：解析→type==4→GWL_ID&4 → FUN_6f14b7c0 直返其值
    if msg.wparam == vk::ESCAPE && msg.message == wmsg::WM_KEYDOWN {
        if let Some(obj) = io.resolve(msg.hwnd) {
            if obj.obj_type == 4 && io.gwl_id_and4(obj.child_hwnd) {
                return io.esc_activate();
            }
        }
    }
    // ② WM_CHAR：解析→type4/10 分流；返 0 → MessageBeep(0)+返 1；
    //    非 0 / type 其余 / 无对象 → 续落 ③（raw goto/直落 LAB_6f14e3ea）
    if msg.message == WM_CHAR {
        if let Some(obj) = io.resolve(msg.hwnd) {
            if obj.obj_type == 4 || obj.obj_type == 10 {
                let ch = msg.wparam as u8; // raw movsx（符号扩展入被调）
                let handled = if obj.obj_type == 4 {
                    io.char_type4(&obj, ch)
                } else {
                    io.char_type10(&obj, ch)
                };
                if !handled {
                    io.message_beep();
                    return true;
                }
            }
        }
    }
    // ③ VK_RETURN+KEYDOWN：解析→flags&0x40==0→跳表 0 路（激活）非 0 返 1
    if msg.wparam == vk::RETURN && msg.message == wmsg::WM_KEYDOWN {
        if let Some(obj) = io.resolve(msg.hwnd) {
            if obj.flags & targets::OBJ_FLAGS_NO_ACTIVATE == 0
                && is_activate_type(obj.obj_type)
                && io.activate_default(&obj)
            {
                // 槽7 返回非 0 → 1；返回 0 续落默认链（raw typed-case）
                return true;
            }
        }
    }
    // ④ 焦点门 + TAB+KEYDOWN 修饰键三态路由（无哔声返回路）
    if io.tab_focus_gate() && msg.wparam == vk::TAB && msg.message == wmsg::WM_KEYDOWN {
        if io.modifier_probe(0) {
            if io.list_focus_step() {
                return true; // raw 0x6f14e462
            }
        } else if !io.modifier_probe(2) {
            // raw：eax==0 → lea ecx,[eax+1] → 探针 1 → 结果作 d190 实参
            let arg = io.modifier_probe(1);
            if io.sibling_walk(arg) {
                return true; // raw 0x6f14e48d（无哔声）
            }
        }
    }
    // ⑤ 默认尾：IsDialogMessageA(this+4, msg) 返其值
    io.is_dialog_message(this_hwnd, msg)
}

// ---------------------------------------------------------------------------
// CGlueMgr 投递链（E-0094 ①：槽14-24→槽4→槽5→观察者哈希）
// ---------------------------------------------------------------------------
