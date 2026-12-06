//! `CEditBox` 槽 66 滚动状态机纯核（E-0334 增补契约 C10；2026-12-06 M-TEXT-3
//! 纯消费写码窗，零新取证）。
//!
//! 权威面＝`docs/evidence/e0334.md`「增补（M-TEXT-EV2）」A 节全式与探针
//! `evidence/parsers/probe_e0334b_menu_text_ev2_emu.py` 的真字节执行台模型
//! `slot66_model`（V1–V13 全绿，133/133）；验收向量＝摘要
//! `evidence/summaries/e0334b-menu-text-ev2-emu.txt` B 节（位级）。本模块按
//! 该模型逐式转录（`slot66_model`＋`clamp_scroll` 两段 Python 读码模型即
//! asm 逐支对拍的承载形）：
//!
//! - 滚动态 `+0x22c` 迁移：ctor 不写（BSS 零）、Home(0x20a) 写 1（站
//!   0x6f0aefb2）、游标≤1 写 1、全文适配视口写 1、溢出且（态≠0→w_cursor>vw
//!   清 0）→（态=0 时 全文宽−vw>w_prev 置 1）；
//! - 左支＝`−w(前缀 max(游标−15,0))`（**15 字保留带**；前缀 0 时结果为
//!   `−0.0`——V3/V9 位级 0x80000000）；
//! - 右越界＝`vw×0.5−w_cursor`（边距常量 `0x6f95be1c`＝0.01f）；
//! - 第三分支＝态 1: `max(scroll_old, −w_prev)`／态 0: `min(scroll_old,
//!   vw−w_cursor−0.01)`（探针模型逐字：`scroll_old if scroll_old > bound
//!   else bound`／`scroll_old if bound > scroll_old else bound`）；
//! - 滚动域钳入＝容器 `+0x170/+0x178`（`clamp_scroll` asm 钳形：lo＝
//!   `max(0, min_x)`；`max_x ≤ lo` → 返 max_x；否则钳 `[min_x, max_x]`——
//!   V10 min_x=−10 时候选 −70 钳到 −10＝钳形下界本身，e0334 增补 A 节
//!   「[max(0,min_x),max_x]」为叙述简写；退化支（max_x≤lo）无独立向量，
//!   转录自探针 asm 读形并登记）；scroll_y＝同形钳(0)（±inf→恒 0）；
//! - GetRect 门＝容器布局子对象（`CScrollFrame` 覆写表 0x6f95aabc）槽 4
//!   `FUN_6f0bce10`：门闭（`+0x54`==0）→ 滚动域不动、槽 8 不调、SetPoint
//!   五站已发（V11）；rect 出参字段序＝**top/left/bottom/right**（坑实录
//!   §2：vw＝rect[3]−rect[1]＝right−left）；
//! - 槽 8（vt+0x20＝`FUN_6f09cf10`）实参＝(域A 位 2 禁用∨位 0x20 焦点)?1:0
//!   （V1 实参 0／V12 实参 1）；
//! - SetPoint 五站 x＝w 关系（门闭也发）：光标 `+0x258` 与尾帧 `+0x25c`
//!   LEFT←w；选区 `+0x264` LEFT←`+0x214`+w、RIGHT←`+0x218`+w；`+0x268`
//!   BOTTOMLEFT←`+0x218`+w（V13 选区端 103.5/107.5 位级）。选区端
//!   `+0x214`/`+0x218`＝选区两端实测前缀宽（ctor 清零站 0x6f0ae339/43；
//!   粘贴体 `FUN_6f0b0770` 写站 0x6f0b09b6/e9——产品无选择承载＝缺省 0，
//!   写方**登记接线点不造行为**）。
//!
//! 度量域注记：引擎槽 66 全式在引擎矩形域（测宽环 `FUN_6f17fb90` 出参与
//! GetRect 出参同域）；本核域无关（`measure` 闭包与 `vw`/margin 同域即可），
//! 产品接线按 UI 域折算（见 [`super::editbox`]）。

/// 槽 66 右缘边距常量（`0x6f95be1c`＝0.01f，摘要 A 节锚）。
pub const SLOT66_RIGHT_MARGIN: f32 = 0.01;

/// 左支保留带宽度（字符数；`max(游标−15,0)`，e0334 增补 A 节 ⑨）。
pub const SLOT66_KEEP_LEFT_CHARS: usize = 15;

/// 槽 66 承载态（产品接线面＝引擎 `+0x22c`／容器 `+0x168..+0x17c`／游标
/// `+0x21c`／选区端 `+0x214/+0x218` 的显式输入形）。
#[derive(Debug, Clone, PartialEq)]
pub struct EditBoxScrollCarrier {
    /// 正文全长（字节；全文宽 `w_full` 测量输入）。
    pub text_len: usize,
    /// 游标字节偏移（`+0x21c−+0x1e4`；超长不在此钳——调用方界内使用）。
    pub cursor: usize,
    /// 滚动态（`+0x22c`；ctor 零初始化＝0，Home 写 1）。
    pub state: u32,
    /// 容器当前 scroll_x（`+0x168`；ctor ±inf 缺省下初值 0）。
    pub scroll_x: f32,
    /// 选区端实测前缀宽（`+0x214`；产品无选择承载＝ctor 0——写方接线点登记）。
    pub sel_start_w: f32,
    /// 选区端实测前缀宽（`+0x218`；同上）。
    pub sel_end_w: f32,
    /// 滚动域 min_x/max_x（容器 `+0x170/+0x178`；ctor ±inf）。
    pub min_x: f32,
    pub max_x: f32,
    /// 滚动域 min_y/max_y（容器 `+0x174/+0x17c`；ctor ±inf——scroll_y 恒 0）。
    pub min_y: f32,
    pub max_y: f32,
}

impl Default for EditBoxScrollCarrier {
    fn default() -> Self {
        Self {
            text_len: 0,
            cursor: 0,
            state: 0,
            scroll_x: 0.0,
            sel_start_w: 0.0,
            sel_end_w: 0.0,
            min_x: f32::NEG_INFINITY,
            max_x: f32::INFINITY,
            min_y: f32::NEG_INFINITY,
            max_y: f32::INFINITY,
        }
    }
}

impl EditBoxScrollCarrier {
    /// 由编辑框文本/游标建承载（余字段＝ctor 缺省）。
    pub fn from_editbox(text_len: usize, cursor: usize) -> Self {
        Self {
            text_len,
            cursor,
            ..Default::default()
        }
    }
}

/// 滚动域新值（⑩⑪ 站产物）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Slot66Scroll {
    /// scroll_x（`+0x168` 新值；钳入后）。
    pub x: f32,
    /// scroll_y（`+0x16c` 新值；候选恒 0 同形钳——±inf 域下恒 0）。
    pub y: f32,
    /// 滚动态（`+0x22c` 新值）。
    pub state: u32,
}

/// 槽 66 一轮全站产物（⑤⑦⑥门⑩⑪ 的可执行形）。
#[derive(Debug, Clone, PartialEq)]
pub struct Slot66Stations {
    /// ⑤ SetPoint 五站 x＝`[光标+0x258, 尾帧+0x25c, 选区LEFT, 选区RIGHT,
    /// +0x268 BOTTOMLEFT]`（门闭也发——V11）。
    pub setpoint_x: [f32; 5],
    /// ⑦ 槽 8 实参 `(禁用∨焦点)?1:0`；门闭＝未调＝`None`（V11/V12）。
    pub slot8_arg: Option<u32>,
    /// ⑩⑪ 滚动域新值；门闭＝不动＝`None`（V11）。
    pub scroll: Option<Slot66Scroll>,
}

/// 滚动算术＋滚动域钳入（⑩⑪；探针 `slot66_model`＋`clamp_scroll` 逐式
/// 转录）。`measure(n)`＝前缀 `n` 字节宽（与 `vw`/`margin` 同域；槽 66 调用
/// 形＝测宽环旗标 0xC000）。返回 `(scroll_x 候选钳入后, scroll_y, 新态)`。
pub fn slot66_scroll_arith(
    text_len: usize,
    cursor: usize,
    state_in: u32,
    scroll_old: f32,
    vw: f32,
    margin: f32,
    measure: &dyn Fn(usize) -> f32,
    min_x: f32,
    max_x: f32,
    min_y: f32,
    max_y: f32,
) -> Slot66Scroll {
    let w_cur = measure(cursor);
    let w_full = measure(text_len);
    // 游标≤1：w_prev=0 且态写 1（后者同时置 +0x22c＝1，e0334 增补 A 节 ⑨）。
    let w_prev = if cursor > 1 { measure(cursor - 1) } else { 0.0 };
    let mut st = state_in;
    if cursor <= 1 {
        st = 1;
    }
    let new;
    if w_full <= vw {
        // 全文适配视口：scroll=0（正零）、态=1（V1 位级 0x0）。
        new = 0.0f32;
        st = 1;
    } else {
        if st != 0 && w_cur > vw {
            st = 0;
        }
        if st == 0 && w_full - vw > w_prev {
            st = 1;
        }
        if -scroll_old > w_prev {
            // 左支：15 字保留带（前缀 0 → −w = −0.0，V3/V9 位级）。
            let n15 = if cursor > SLOT66_KEEP_LEFT_CHARS {
                cursor - SLOT66_KEEP_LEFT_CHARS
            } else {
                0
            };
            new = -measure(n15);
        } else if (w_cur - vw) + margin <= -scroll_old {
            // 第三分支（右越界门未越）：态 1 取 max(scroll_old, −w_prev)、
            // 态 0 取 min(scroll_old, vw−w_cursor−margin)——IEEE ±0.0 相等
            // （V9：scroll_old=+0.0 对 bound=−0.0 判 `>` 为假 → 取 bound）。
            if st != 0 {
                let bound = -w_prev;
                new = if scroll_old > bound {
                    scroll_old
                } else {
                    bound
                };
            } else {
                let bound = (vw - w_cur) - margin;
                new = if bound > scroll_old {
                    scroll_old
                } else {
                    bound
                };
            }
        } else {
            // 右越界：半视口居中（0x6f950d88＝0.5f）。
            new = vw * 0.5 - w_cur;
        }
    }
    let x = clamp_scroll_domain_e0334b(new, min_x, max_x);
    let y = clamp_scroll_domain_e0334b(0.0, min_y, max_y);
    Slot66Scroll { x, y, state: st }
}

/// 滚动域钳入（探针 `clamp_scroll` asm 钳形逐式）：lo＝`max(0, min_x)`；
/// `max_x ≤ lo` → 返 max_x（退化支，无独立向量——登记）；否则钳
/// `[min_x, max_x]`（±inf 缺省透传——V10 下界钳形在案）。
pub fn clamp_scroll_domain_e0334b(cand: f32, min_x: f32, max_x: f32) -> f32 {
    let lo = if 0.0 <= min_x { min_x } else { 0.0 };
    if max_x <= lo {
        return max_x;
    }
    if cand > min_x {
        cand
    } else {
        min_x
    }
}

/// 槽 66 一轮全站（探针 B 节执行序⑤→⑦→⑥门→⑩⑪ 的纯核面）：
/// `rect`＝GetRect 出参（字段序 **top/left/bottom/right**；`None`＝门闭
/// `[+0x54]==0`）。门闭：滚动域不动、槽 8 不调、SetPoint 五站已发（V11）。
pub fn slot66_station_e0334b(
    carrier: &EditBoxScrollCarrier,
    rect: Option<[f32; 4]>,
    disabled: bool,
    focused: bool,
    margin: f32,
    measure: &dyn Fn(usize) -> f32,
) -> Slot66Stations {
    let w = measure(carrier.cursor);
    let setpoint_x = [
        w,
        w,
        carrier.sel_start_w + w,
        carrier.sel_end_w + w,
        carrier.sel_end_w + w,
    ];
    let Some(rect) = rect else {
        return Slot66Stations {
            setpoint_x,
            slot8_arg: None,
            scroll: None,
        };
    };
    // vw＝rect[3]−rect[1]＝right−left（字段序坑实录 §2）。
    let vw = rect[3] - rect[1];
    let scroll = slot66_scroll_arith(
        carrier.text_len,
        carrier.cursor,
        carrier.state,
        carrier.scroll_x,
        vw,
        margin,
        measure,
        carrier.min_x,
        carrier.max_x,
        carrier.min_y,
        carrier.max_y,
    );
    Slot66Stations {
        setpoint_x,
        // 槽 8 实参＝(域A 位 2 禁用∨位 0x20 焦点)?1:0（V1=0／V12=1）。
        slot8_arg: Some(u32::from(disabled || focused)),
        scroll: Some(scroll),
    }
}

/// 选区端锚 x（`+0x214/+0x218` 消费面；V13 位级：3.5+w=103.5、7.5+w=107.5）。
/// 返回 `(选区 LEFT x, 选区 RIGHT x, +0x268 BOTTOMLEFT x)`——后两者同取
/// `+0x218`+w。`+0x214/+0x218`＝选区两端实测前缀宽（粘贴体写方接线点登记）。
pub fn slot66_selection_anchors_e0334b(
    sel_start_w: f32,
    sel_end_w: f32,
    w: f32,
) -> (f32, f32, f32) {
    (sel_start_w + w, sel_end_w + w, sel_end_w + w)
}
