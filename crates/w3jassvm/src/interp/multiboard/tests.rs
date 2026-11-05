//! multiboard 记账域测试。item 内容无读回 native——可观测面（行列/标题/
//! 显示位/memo 柄等）经 native 断言，记账态（格内容/旗标）直读内部表断言
//! （记账形状是给 3.9 客户端壳的契约，锁死防漂移）。

use crate::{Handle, Interp, Value};

// 声明面镜像 1.26 生效版（patch_common.j:2119-2160，逐字签名）
const NATIVES: &str = "
native CreateMultiboard takes nothing returns multiboard
native DestroyMultiboard takes multiboard lb returns nothing
native MultiboardDisplay takes multiboard lb, boolean show returns nothing
native IsMultiboardDisplayed takes multiboard lb returns boolean
native MultiboardMinimize takes multiboard lb, boolean minimize returns nothing
native IsMultiboardMinimized takes multiboard lb returns boolean
native MultiboardClear takes multiboard lb returns nothing
native MultiboardSetTitleText takes multiboard lb, string label returns nothing
native MultiboardGetTitleText takes multiboard lb returns string
native MultiboardSetTitleTextColor takes multiboard lb, integer red, integer green, integer blue, integer alpha returns nothing
native MultiboardGetRowCount takes multiboard lb returns integer
native MultiboardGetColumnCount takes multiboard lb returns integer
native MultiboardSetColumnCount takes multiboard lb, integer count returns nothing
native MultiboardSetRowCount takes multiboard lb, integer count returns nothing
native MultiboardSetItemsStyle takes multiboard lb, boolean showValues, boolean showIcons returns nothing
native MultiboardSetItemsValue takes multiboard lb, string value returns nothing
native MultiboardSetItemsValueColor takes multiboard lb, integer red, integer green, integer blue, integer alpha returns nothing
native MultiboardSetItemsWidth takes multiboard lb, real width returns nothing
native MultiboardSetItemsIcon takes multiboard lb, string iconPath returns nothing
native MultiboardGetItem takes multiboard lb, integer row, integer column returns multiboarditem
native MultiboardReleaseItem takes multiboarditem mbi returns nothing
native MultiboardSetItemStyle takes multiboarditem mbi, boolean showValue, boolean showIcon returns nothing
native MultiboardSetItemValue takes multiboarditem mbi, string val returns nothing
native MultiboardSetItemValueColor takes multiboarditem mbi, integer red, integer green, integer blue, integer alpha returns nothing
native MultiboardSetItemWidth takes multiboarditem mbi, real width returns nothing
native MultiboardSetItemIcon takes multiboarditem mbi, string iconFileName returns nothing
native MultiboardSuppressDisplay takes boolean flag returns nothing
";

fn load(src: &str) -> Interp<'static> {
    let prog = w3jass::parse(&format!("{NATIVES}\n{src}")).expect("语法");
    let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![prog]));
    let mut it = Interp::new();
    it.load(units);
    it.init_globals().expect("全局初始化");
    it.call("main").expect("main");
    it
}

fn handle_global(it: &Interp<'_>, name: &str) -> Handle {
    match it.global(name) {
        Some(Value::Handle(h)) => *h,
        o => panic!("{name} 应为句柄，实际 {o:?}"),
    }
}

fn bool_global(it: &Interp<'_>, name: &str) -> bool {
    match it.global(name) {
        Some(Value::Bool(b)) => *b,
        o => panic!("{name} 应为布尔，实际 {o:?}"),
    }
}

/// item 句柄 → (板句柄, row, col) 所在格内容快照（value/icon/宽/显示位/色）
fn item_state(
    it: &Interp<'_>,
    mbi: Handle,
) -> (String, String, f32, bool, bool, (i32, i32, i32, i32)) {
    let (b, row, col) = *it.multiboard.item_cells.get(&mbi.0).expect("item 在册");
    let board = it.multiboard.boards.get(&b).expect("板在册");
    let item = board.items.get(&(row, col)).expect("格在册");
    (
        item.value.to_string(),
        item.icon.to_string(),
        item.width,
        item.show_value,
        item.show_icon,
        item.color,
    )
}

/// BJ 建板惯用法（CreateMultiboardBJ 体，生效版 Blizzard.j 实证）：
/// Create → SetRowCount(rows) → SetColumnCount(cols) → SetTitleText → Display(true)
#[test]
fn bj_wrapper_shape_builds_board() {
    let it = load(
        "
globals
multiboard mb = null
integer rows = -1
integer cols = -1
string title = \"x\"
boolean shown = false
boolean minimized = true
endglobals
function main takes nothing returns nothing
    set mb = CreateMultiboard()
    call MultiboardSetRowCount(mb, 3)
    call MultiboardSetColumnCount(mb, 13)
    call MultiboardSetTitleText(mb, \" \")
    call MultiboardDisplay(mb, true)
    call MultiboardMinimize(mb, true)
    set rows = MultiboardGetRowCount(mb)
    set cols = MultiboardGetColumnCount(mb)
    set title = MultiboardGetTitleText(mb)
    set shown = IsMultiboardDisplayed(mb)
    set minimized = IsMultiboardMinimized(mb)
endfunction",
    );
    let mb = handle_global(&it, "mb");
    let b = it.multiboard.boards.get(&mb.0).expect("板在册");
    assert_eq!((b.rows, b.cols), (3, 13), "BJ：13 列 3 行的 DotA 记分板");
    assert_eq!(b.title.as_ref(), " ");
    assert!(b.display, "包装层建即显示");
    assert!(b.minimize);
    assert_eq!(it.global("rows"), Some(&Value::Int(3)));
    assert_eq!(it.global("cols"), Some(&Value::Int(13)));
    assert_eq!(it.global("title"), Some(&Value::Str(" ".into())));
    assert_eq!(it.global("shown"), Some(&Value::Bool(true)));
    assert_eq!(it.global("minimized"), Some(&Value::Bool(true)));
}

/// GetItem 同格 memo 同柄；Release 后重取产新柄；已释放句柄写单项空转
#[test]
fn get_item_memo_release_rematerialize() {
    let it = load(
        "
globals
multiboard mb = null
multiboarditem a = null
multiboarditem b = null
multiboarditem c = null
boolean memo_same = false
boolean fresh_after_release = false
endglobals
function main takes nothing returns nothing
    set mb = CreateMultiboard()
    call MultiboardSetRowCount(mb, 2)
    call MultiboardSetColumnCount(mb, 2)
    set a = MultiboardGetItem(mb, 1, 1)
    set b = MultiboardGetItem(mb, 1, 1)
    set memo_same = a == b
    call MultiboardReleaseItem(a)
    set c = MultiboardGetItem(mb, 1, 1)
    set fresh_after_release = c != b
    call MultiboardSetItemValue(b, \"stale\")
    call MultiboardSetItemValue(c, \"live\")
endfunction",
    );
    assert!(bool_global(&it, "memo_same"), "同格两次取 = 同柄");
    assert!(bool_global(&it, "fresh_after_release"), "释放后重取 = 新柄");
    let c = handle_global(&it, "c");
    assert_eq!(
        item_state(&it, c).0,
        "live",
        "已释放句柄写入空转，活格是 live"
    );
    assert!(!it
        .multiboard
        .item_cells
        .contains_key(&handle_global(&it, "b").0));
}

/// 越界（含 0×0 板）与 null 防御面：GetItem 答 null、getter 零值、setter 空转
#[test]
fn bounds_and_null_defense() {
    let it = load(
        "
globals
multiboard mb = null
boolean zero_board = false
boolean ok_get = false
boolean oob_row = false
boolean neg_col = false
boolean null_board_get = false
integer null_rows = -1
string null_title = \"x\"
boolean null_shown = true
endglobals
function main takes nothing returns nothing
    set mb = CreateMultiboard()
    set zero_board = MultiboardGetItem(mb, 0, 0) == null
    call MultiboardSetRowCount(mb, 2)
    call MultiboardSetColumnCount(mb, 2)
    set ok_get = MultiboardGetItem(mb, 1, 1) != null
    set oob_row = MultiboardGetItem(mb, 2, 0) == null
    set neg_col = MultiboardGetItem(mb, 0, -1) == null
    set null_board_get = MultiboardGetItem(null, 0, 0) == null
    set null_rows = MultiboardGetRowCount(null)
    set null_title = MultiboardGetTitleText(null)
    set null_shown = IsMultiboardDisplayed(null)
    call MultiboardSetTitleText(null, \"x\")
    call MultiboardSetItemValue(null, \"x\")
    call MultiboardSetRowCount(mb, -5)
endfunction",
    );
    assert!(bool_global(&it, "zero_board"), "0×0 板取格 = null");
    assert!(bool_global(&it, "ok_get"));
    assert!(bool_global(&it, "oob_row"), "行 2 越界（0 基，行 < rows）");
    assert!(bool_global(&it, "neg_col"));
    assert!(bool_global(&it, "null_board_get"));
    assert_eq!(it.global("null_rows"), Some(&Value::Int(0)));
    assert_eq!(it.global("null_title"), Some(&Value::Str("".into())));
    assert_eq!(it.global("null_shown"), Some(&Value::Bool(false)));
    let mb = handle_global(&it, "mb");
    assert_eq!(it.multiboard.boards[&mb.0].rows, 0, "负行数钳 0");
}

/// 行列收缩裁界外格（含 memo），界内格柄不变；收到 0×0 全清
#[test]
fn resize_clips_out_of_range() {
    let it = load(
        "
globals
multiboard mb = null
multiboarditem r0c0 = null
multiboarditem r0c1 = null
boolean clipped = false
boolean kept_memo = false
boolean all_gone = false
endglobals
function main takes nothing returns nothing
    set mb = CreateMultiboard()
    call MultiboardSetRowCount(mb, 2)
    call MultiboardSetColumnCount(mb, 2)
    set r0c0 = MultiboardGetItem(mb, 0, 0)
    set r0c1 = MultiboardGetItem(mb, 0, 1)
    call MultiboardGetItem(mb, 1, 0)
    call MultiboardGetItem(mb, 1, 1)
    call MultiboardSetRowCount(mb, 1)
    set clipped = MultiboardGetItem(mb, 1, 0) == null
    set kept_memo = MultiboardGetItem(mb, 0, 1) == r0c1
    call MultiboardSetColumnCount(mb, 0)
    set all_gone = MultiboardGetItem(mb, 0, 0) == null
endfunction",
    );
    assert!(bool_global(&it, "clipped"), "裁行后界外格 = null");
    assert!(bool_global(&it, "kept_memo"), "界内格 memo 保留");
    assert!(bool_global(&it, "all_gone"), "收到 0×0 全清");
    let mb = handle_global(&it, "mb");
    assert!(
        it.multiboard.boards[&mb.0].items.is_empty(),
        "格内容连坐拆净"
    );
    let r0c0 = handle_global(&it, "r0c0");
    assert!(
        !it.multiboard.item_cells.contains_key(&r0c0.0),
        "item 映射同拆"
    );
}

/// bulk 写全部已物化格、单项写定位格；未物化格不受 bulk 波及（假设档）
#[test]
fn bulk_and_single_item_accounting() {
    let it = load(
        "
globals
multiboard mb = null
multiboarditem a = null
multiboarditem b = null
multiboarditem c = null
endglobals
function main takes nothing returns nothing
    set mb = CreateMultiboard()
    call MultiboardSetRowCount(mb, 2)
    call MultiboardSetColumnCount(mb, 2)
    set a = MultiboardGetItem(mb, 0, 0)
    set b = MultiboardGetItem(mb, 0, 1)
    set c = MultiboardGetItem(mb, 1, 0)
    call MultiboardSetItemsValue(mb, \"-\")
    call MultiboardSetItemsStyle(mb, false, true)
    call MultiboardSetItemsWidth(mb, 0.03)
    call MultiboardSetItemValue(c, \"K/D\")
    call MultiboardSetItemIcon(a, \"ReplaceableTextures\\\\CommandButtons\\\\BTNHero.blp\")
    call MultiboardSetItemValueColor(b, 255, 0, 0, 255)
    call MultiboardSetTitleTextColor(mb, 255, 255, 0, 0)
    call MultiboardSuppressDisplay(true)
endfunction",
    );
    let (a, b, c) = (
        handle_global(&it, "a"),
        handle_global(&it, "b"),
        handle_global(&it, "c"),
    );
    let sa = item_state(&it, a);
    assert_eq!(sa.0, "-", "bulk 值先铺");
    assert_eq!(
        sa.1.as_str(),
        "ReplaceableTextures\\CommandButtons\\BTNHero.blp"
    );
    assert_eq!(sa.2, 0.03);
    assert!(!sa.3 && sa.4, "bulk 显示位：值隐图标显");
    let sb = item_state(&it, b);
    assert_eq!(
        (sb.0.as_str(), sb.5),
        ("-", (255, 0, 0, 255)),
        "单项色只落本格"
    );
    let sc = item_state(&it, c);
    assert_eq!(sc.0, "K/D", "单项值覆盖 bulk");
    let mb = handle_global(&it, "mb");
    let board = &it.multiboard.boards[&mb.0];
    assert_eq!(board.items.len(), 3, "未物化的 (1,1) 不入册");
    assert_eq!(board.title_color, (255, 255, 0, 0));
    assert!(it.multiboard.suppress, "全局抑制旗标记账");
}

/// Clear 拆净格与 memo，行列/标题/显示位保留；重取产新柄
#[test]
fn clear_keeps_counts_drops_items() {
    let it = load(
        "
globals
multiboard mb = null
multiboarditem old = null
boolean fresh = false
integer rows = -1
integer cols = -1
string title = \"\"
endglobals
function main takes nothing returns nothing
    set mb = CreateMultiboard()
    call MultiboardSetRowCount(mb, 4)
    call MultiboardSetColumnCount(mb, 7)
    call MultiboardSetTitleText(mb, \"score\")
    call MultiboardDisplay(mb, true)
    set old = MultiboardGetItem(mb, 3, 6)
    call MultiboardClear(mb)
    set fresh = MultiboardGetItem(mb, 3, 6) != old
    set rows = MultiboardGetRowCount(mb)
    set cols = MultiboardGetColumnCount(mb)
    set title = MultiboardGetTitleText(mb)
endfunction",
    );
    assert!(bool_global(&it, "fresh"), "Clear 后 memo 拆除、重取新柄");
    assert_eq!(it.global("rows"), Some(&Value::Int(4)), "计数不动");
    assert_eq!(it.global("cols"), Some(&Value::Int(7)));
    assert_eq!(
        it.global("title"),
        Some(&Value::Str("score".into())),
        "标题保留"
    );
    let mb = handle_global(&it, "mb");
    let board = &it.multiboard.boards[&mb.0];
    // 上面 fresh 的 GetItem 又物化了一格——先拆再验不搞原地清洁，直接验旧格柄悬挂
    let old = handle_global(&it, "old");
    assert!(!it.multiboard.item_cells.contains_key(&old.0));
    assert_eq!(board.rows, 4);
}

/// 销毁隔离：板出表后一切空转，邻板与全局旗标不受牵连
#[test]
fn destroy_isolates_board() {
    let it = load(
        "
globals
multiboard mb1 = null
multiboard mb2 = null
multiboarditem i2 = null
boolean dead_get = false
integer dead_rows = -1
boolean alive_get = false
endglobals
function main takes nothing returns nothing
    set mb1 = CreateMultiboard()
    set mb2 = CreateMultiboard()
    call MultiboardSetRowCount(mb1, 1)
    call MultiboardSetColumnCount(mb1, 1)
    call MultiboardGetItem(mb1, 0, 0)
    call MultiboardSetRowCount(mb2, 1)
    call MultiboardSetColumnCount(mb2, 1)
    set i2 = MultiboardGetItem(mb2, 0, 0)
    call DestroyMultiboard(mb1)
    call DestroyMultiboard(mb1)
    set dead_get = MultiboardGetItem(mb1, 0, 0) == null
    set dead_rows = MultiboardGetRowCount(mb1)
    set alive_get = MultiboardGetItem(mb2, 0, 0) == i2
endfunction",
    );
    assert!(bool_global(&it, "dead_get"), "销毁后取格 = null");
    assert_eq!(it.global("dead_rows"), Some(&Value::Int(0)));
    assert!(bool_global(&it, "alive_get"), "邻板 memo 无恙");
    assert_eq!(it.multiboard.boards.len(), 1, "只有 mb2 在册");
    let i2 = handle_global(&it, "i2");
    assert!(it.multiboard.item_cells.contains_key(&i2.0));
}

/// 大整数行列计数往返（第三十二刀批量修回归锁）：as_num() 经 f32 在
/// 2^24 之上吞低位——SetRowCount(16777217) 必须原样读回
#[test]
fn large_row_count_survives() {
    let it = load(
        "
globals
multiboard mb = null
integer rows = -1
endglobals
function main takes nothing returns nothing
    set mb = CreateMultiboard()
    call MultiboardSetRowCount(mb, 16777217)
    set rows = MultiboardGetRowCount(mb)
endfunction",
    );
    assert_eq!(
        it.global("rows"),
        Some(&Value::Int(16777217)),
        "大计数不经 f32"
    );
}

/// 客户端读面（162 刀）：display 板提取——title/rows/cols/非空格；
/// handle 序定序、未显示板不入选、超长文本按字符钳制
#[test]
fn displayed_view_extracts_script_written_board() {
    let it = load(
        "
native CreateMultiboard takes nothing returns multiboard
native MultiboardSetTitleText takes multiboard lb, string s returns nothing
native MultiboardSetRowCount takes multiboard lb, integer rows returns nothing
native MultiboardSetColumnCount takes multiboard lb, integer cols returns nothing
native MultiboardSetItemValue takes multiboarditem mbi, string s returns nothing
native MultiboardGetItem takes multiboard lb, integer row, integer col returns multiboarditem
native MultiboardDisplay takes multiboard lb, boolean show returns nothing
globals
multiboard mb
multiboard hidden
endglobals
function main takes nothing returns nothing
    set hidden = CreateMultiboard()
    set mb = CreateMultiboard()
    call MultiboardSetTitleText(mb, \"SCORE\")
    call MultiboardSetRowCount(mb, 2)
    call MultiboardSetColumnCount(mb, 2)
    call MultiboardSetItemValue(MultiboardGetItem(mb, 0, 0), \"P\")
    call MultiboardSetItemValue(MultiboardGetItem(mb, 0, 1), \"K\")
    call MultiboardSetItemValue(MultiboardGetItem(mb, 1, 0), \"NEV\")
    call MultiboardDisplay(mb, true)
endfunction",
    );
    let v = it.multiboard_view().expect("有显示中的板");
    assert_eq!(v.title, "SCORE");
    assert_eq!((v.rows, v.cols), (2, 2));
    assert_eq!(
        v.cells,
        vec![
            (0, 0, "P".to_string()),
            (0, 1, "K".to_string()),
            (1, 0, "NEV".to_string()),
        ],
        "行优先序 + 非空格（(1,1) 未写不出现）"
    );
}

/// 无显示中的板 = None（隐藏板不入选）
#[test]
fn hidden_board_yields_none() {
    let it = load(
        "
native CreateMultiboard takes nothing returns multiboard
globals
multiboard mb
endglobals
function main takes nothing returns nothing
    set mb = CreateMultiboard()
endfunction",
    );
    assert!(
        it.multiboard_view().is_none(),
        "裸建板不显示（22 刀语料锚）"
    );
}
