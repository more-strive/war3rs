//! 放置链搜索核（C28 消费；2026-12-02 B9-W 写码窗，纯消费零新取证）。
//!
//! 证据：`docs/evidence/e0250.md` 增补八 C28；`evidence/summaries/e0250j-pathclose-asm.txt`
//! `FUN_6f0f6940`／`FUN_6f0f67b0`／`FUN_6f03be10`；真字节对拍
//! `evidence/summaries/e0250j-pathclose-emu.txt` Sec 1（`probe_e0250j_pathclose_emu.py`
//! `py_ring_cells`／`py_ring_search`）。全部在 provider 域（世界÷32）。
//!
//! # 面
//!
//! - [`ring_search`]＝`FUN_6f0f6940` 环形回退核：退化矩形首格返回输入角，否则四边
//!   逆时针环扫（沿 `FUN_6f0f77d0/7980/7ce0/7b30` 顶点轮换 mode 0..3），首次可放格
//!   `out_flag=0` 返回格心 `(cell+0.5)`、`out_flag=1` 返回整格；预算耗尽失败。
//! - [`slot_cat`]＝slot 四档分类（与 [`super::ctx::classify_radius_tier`] 同式）。
//! - [`nonunit_search`]＝非单位支 `FUN_6f03be10→FUN_6f0f67b0`：5 轮外扩（首半宽 8.0、
//!   外扩 4.0），每轮采样一次，空格首轮命中返回格心、全阻 5 轮失败。
//! - [`deferred_ring_search`]＝`FUN_6f11b410` seed=-1 透传环扫（嵌套计数 0）。
//!
//! # 边界
//!
//! - 非单位支的 20 次内环采样几何（`FUN_6f0f67b0` 内 `0x6f0f5ad0` 逐点）未建模——仅
//!   覆盖均匀空格／均匀全阻两类真字节向量（空格格心命中、全阻逐轮失败）；非均匀子矩形
//!   采样登记未决。
//! - 大半径 8 邻扩展（`FUN_6f0f8110/8240/8370`）不在本核范围（沿留）。

/// 环形回退搜索的整数矩形：`(y0, x0, y1, x1)` 为 provider 浮点角（内部按
/// `FUN_6f041c60` 取 `floor`）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RingRect {
    pub y0: f32,
    pub x0: f32,
    pub y1: f32,
    pub x1: f32,
}

/// slot 四档分类（`FUN_6f0f6940`/`FUN_6f0f67b0`/`FUN_6f114c20` 同式）：
/// `<0.5→0`、`[0.5,1.0)→1`、`[1.0,1.5)→2`、`≥1.5→3`（NaN 落最后档）。
pub fn slot_cat(val: f32) -> u8 {
    if 0.5_f32 > val {
        0
    } else if 1.0_f32 > val {
        1
    } else if 1.5_f32 > val {
        2
    } else {
        3
    }
}

/// 单 mode 的四边环扫整格序列（`FUN_6f0f77d0/7980/7ce0/7b30` 顶点轮换起点：
/// `0=上/1=左/2=下/3=右`）。`c0=floor(y0)`、`c1=floor(x0)`、`c2=floor(y1)+1`、`c3=floor(x1)+1`。
fn ring_cells(c0: i32, c1: i32, c2: i32, c3: i32, mode: u8) -> Vec<(i32, i32)> {
    let mut top = Vec::new();
    let mut x = c3 - 2;
    while x >= c1 {
        top.push((x, c2 - 1));
        x -= 1;
    }
    let mut left = Vec::new();
    let mut y = c2 - 2;
    while y >= c0 {
        left.push((c1, y));
        y -= 1;
    }
    let mut bot = Vec::new();
    let mut x = c1 + 1;
    while x < c3 {
        bot.push((x, c0));
        x += 1;
    }
    let mut right = Vec::new();
    let mut y = c0 + 1;
    while y < c2 {
        right.push((c3 - 1, y));
        y += 1;
    }
    match mode {
        0 => {
            let mut v = top;
            v.extend(left);
            v.extend(bot);
            v.extend(right);
            v
        }
        1 => {
            let mut v = left;
            v.extend(bot);
            v.extend(right);
            v.extend(top);
            v
        }
        2 => {
            let mut v = bot;
            v.extend(right);
            v.extend(top);
            v.extend(left);
            v
        }
        _ => {
            let mut v = right;
            v.extend(top);
            v.extend(left);
            v.extend(bot);
            v
        }
    }
}

/// `FUN_6f0f6940` 环形回退核（provider 域）：见模块头。
///
/// 返回 `Some([x,y])`（`out_flag=0` 格心、`out_flag=1` 整格）；预算耗尽
/// （或空矩形且首个采样格受阻）返回 `None`（调用方保留原输出不改）。
pub fn ring_search<F>(
    rect: RingRect,
    mode: u8,
    budget: u32,
    out_flag: bool,
    mut blocked: F,
) -> Option<[f32; 2]>
where
    F: FnMut(i32, i32) -> bool,
{
    let (y0, x0, y1, x1) = (rect.y0, rect.x0, rect.y1, rect.x1);
    let mut rem = budget;
    if !(y1 > y0 && x1 > x0) {
        let cx = x0.floor() as i32;
        let cy = y0.floor() as i32;
        if !blocked(cx, cy) {
            // 退化矩形首格可放：返回输入角（不吸附格心）。
            return Some([x0, y0]);
        }
        rem = rem.saturating_sub(1);
    }
    let mut c0 = y0.floor() as i32;
    let mut c1 = x0.floor() as i32;
    let mut c2 = y1.floor() as i32 + 1;
    let mut c3 = x1.floor() as i32 + 1;
    while rem > 0 {
        c0 -= 1;
        c1 -= 1;
        c2 += 1;
        c3 += 1;
        rem -= 1;
        for (cx, cy) in ring_cells(c0, c1, c2, c3, mode) {
            if !blocked(cx, cy) {
                if out_flag {
                    return Some([cx as f32, cy as f32]);
                }
                return Some([cx as f32 + 0.5, cy as f32 + 0.5]);
            }
        }
    }
    None
}

/// 非单位支 `FUN_6f03be10→FUN_6f0f67b0`（provider 域）：5 轮外扩（首半宽 8.0 世界
/// ＝0.25 provider、外扩 4.0 世界＝0.125 provider），每轮采样一次；空格首轮命中返回
/// 格心 `(floor(pt)+0.5)`、全阻 5 轮失败返回 `None`（原坐标不改）。
///
/// 半宽随轮次外扩在本核中仅作记录（采样点＝矩形中心），20 次内环采样几何见模块头边界。
pub fn nonunit_search<F>(point: [f32; 2], mut blocked: F) -> Option<[f32; 2]>
where
    F: FnMut(i32, i32) -> bool,
{
    let mut _half = 8.0_f32 / 32.0;
    for _round in 0..5 {
        let cx = point[0].floor() as i32;
        let cy = point[1].floor() as i32;
        if !blocked(cx, cy) {
            return Some([cx as f32 + 0.5, cy as f32 + 0.5]);
        }
        _half += 4.0 / 32.0;
    }
    None
}

/// `FUN_6f11b410` 延迟条目环 seed=-1 透传：直接走 [`ring_search`]，嵌套计数恒 0。
/// 返回 `(结果, 嵌套计数)`。
pub fn deferred_ring_search<F>(
    seed: u32,
    rect: RingRect,
    mode: u8,
    budget: u32,
    out_flag: bool,
    blocked: F,
) -> (Option<[f32; 2]>, u32)
where
    F: FnMut(i32, i32) -> bool,
{
    if seed == u32::MAX {
        // seed=-1：透传，不再分配 0x2c 条目（嵌套计数不增）。
        return (ring_search(rect, mode, budget, out_flag, blocked), 0);
    }
    (None, 0)
}
