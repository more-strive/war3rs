//! Q3 多面板向量驱动（探针 `run_q3_multiboard` L572–L731，30 组）。
//!
//! `get_cell(r, c)` 调用点的坐标同样取自探针原文；缺省图标＝探针 rig 的皮肤查表替身
//! （`FUN_6f324ad0` 挂钩返回值——引擎真值来自皮肤表，产品侧为供给面）。

#![allow(dead_code)]

use super::driver::*;
use super::harness::*;
use super::probe::*;
use war3::world_runtime::quest_board::multiboard::{
    Multiboard, MultiboardElementData, MultiboardFrame, MultiboardItem,
};
use war3::world_runtime::quest_board::{pack_argb, MultiboardFrameEvent, QuestBoardState};

/// 探针 `get_cell` 返回元组的同序观察。
#[derive(Debug, Clone)]
struct Cell {
    value: String,
    color: u32,
    show_value: bool,
    show_icon: bool,
    icon: String,
    width: u32,
}

/// `CMB_GetElement` 0x6f3c0ab0：坐标取自第 `k` 个 `get_cell(…)` 调用点源文（不前进游标）。
fn cell_at(
    st: &QuestBoardState,
    mb: u32,
    uses: &[(usize, String)],
    k: usize,
    env: &Env,
) -> Option<Cell> {
    let (line, src) = &uses[k];
    let a = eval(&format!("({src})"), env);
    let it = a.items();
    assert_eq!(it.len(), 2, "get_cell 两实参 @L{line}");
    st.multiboards
        .get_element(mb, it[0].as_i64() as i32, it[1].as_i64() as i32)
        .map(|e| Cell {
            value: e.value.clone(),
            color: e.value_color,
            show_value: e.show_value,
            show_icon: e.show_icon,
            icon: e.icon.clone(),
            width: e.width.to_bits(),
        })
}

/// 消费下一个 `get_cell(…)` 调用点。
fn get_cell(
    st: &QuestBoardState,
    mb: u32,
    uses: &[(usize, String)],
    ui: &mut usize,
    env: &Env,
) -> Option<Cell> {
    let c = cell_at(st, mb, uses, *ui, env);
    *ui += 1;
    c
}

pub fn run(probe: &str, calls: &[Call]) -> (Got, Env) {
    let mb_handle = num_after(probe, "mb_proxy if mach.mu.reg_read(xr.UC_X86_REG_ECX) ==") as u32;
    let mbi_handle = num_after(probe, "mbi if mach.mu.reg_read(xr.UC_X86_REG_ECX) ==") as u32;
    let skin = str_after(probe, "def_icon_ptr = write_cstr(m, ");
    let uses = get_cell_uses(probe);
    let mut ui = 0usize;
    let mut st = QuestBoardState::new();
    let mut env = Env::new();
    // rig 缓冲指针占位（`c_buf` 的值另取自 `m.w32(c_buf, …)`）。
    env.insert("c_buf".to_string(), Py::None);
    let mut got = Got::new();
    let mut cur = Cursor::new(calls);

    // 3.1 构造初值（L576–L596）。
    cur.skip(0x6F200A20); // CMultiboardWar3 ctor 0x6f200a20
    let proxy = Multiboard::new();
    rec(
        &mut got,
        "q3_proxy_vt",
        Py::i(Multiboard::ENGINE_VTABLE as i64),
    );
    rec(
        &mut got,
        "q3_proxy_inits",
        tup(&[
            Py::i(proxy.displayed as i64),
            Py::i(proxy.minimized as i64),
            Py::i(proxy.title_color as i64),
            Py::i(proxy.row_count as i64),
            Py::i(proxy.col_count as i64),
        ]),
    );
    cur.skip(0x6F200990); // CMultiboardItemWar3 ctor 0x6f200990
    let item0 = MultiboardItem::new();
    rec(
        &mut got,
        "q3_itemproxy_vt",
        Py::i(MultiboardItem::ENGINE_VTABLE as i64),
    );
    rec(
        &mut got,
        "q3_itemproxy_inits",
        tup(&[
            Py::i(item0.board.unwrap_or(0) as i64),
            Py::i(item0.row as i64),
            Py::i(item0.col as i64),
        ]),
    );
    cur.skip(0x6F3BF210); // CMultiboard ctor 0x6f3bf210
    {
        let frame = MultiboardFrame::new(&skin);
        rec(
            &mut got,
            "q3_mb_vt",
            Py::i(MultiboardFrame::ENGINE_VTABLE as i64),
        );
        rec(
            &mut got,
            "q3_mb_def_color_styles",
            tup(&[
                Py::i(frame.default_color as i64),
                Py::i(frame.default_show_value as i64),
                Py::i(frame.default_show_icon as i64),
            ]),
        );
        rec(
            &mut got,
            "q3_mb_def_width_003",
            Py::i(frame.default_width.to_bits() as i64),
        );
        rec(&mut got, "q3_mb_def_icon", Py::s(&frame.default_icon));
    }
    cur.skip(0x6F3BF360); // CMultiboardElementData ctor 0x6f3bf360
    rec(
        &mut got,
        "q3_elem_ctor_width_001",
        Py::i(MultiboardElementData::new().width.to_bits() as i64),
    );
    let mb = st.multiboards.create();
    env.insert("mb".to_string(), Py::i(mb as i64));
    st.multiboards.set_skin_default_icon(&skin);
    // rig：`m.w32(mb + 0x1AC, mb_list)`＋`m.w32(mb_proxy + 0x24, mb)`＝懒建门 0x6f2143d0 建帧。
    st.multiboards.ensure_frame(mb);

    // 3.2 0×0 板先写缺省，再 3×2、写格、扩至 4×3（L610–L632）。
    let a = cur.take(0x6F3C1E00, &env);
    assert_eq!(a.len(), 1);
    assert!(st.multiboards.set_items_value(mb, a[0].as_str()));
    let a = cur.take(0x6F3C1C70, &env);
    assert_eq!(a.len(), 1);
    assert!(st.multiboards.set_items_icon(mb, a[0].as_str()));
    // 缺省色：实参为 rig 缓冲指针，值取自 `m.w32(c_buf, 0x…)`。
    let buf_color = num_after(probe, "m.w32(c_buf,") as u32;
    let a = cur.take(0x6F3C1DE0, &env);
    assert_eq!(a.len(), 1);
    assert!(st.multiboards.set_items_value_color(mb, buf_color));
    let a = cur.take(0x6F3C1E60, &env);
    assert_eq!(a.len(), 1);
    assert!(st
        .multiboards
        .set_items_width(mb, f32::from_bits(a[0].as_u32())));
    let a = cur.take(0x6F3C1F70, &env);
    assert_eq!(a.len(), 1);
    assert!(st.multiboards.set_row_count(mb, a[0].as_i64() as i32));
    let a = cur.take(0x6F3C18F0, &env);
    assert_eq!(a.len(), 1);
    assert!(st.multiboards.set_col_count(mb, a[0].as_i64() as i32));
    {
        let f = st.multiboards.frame(mb).unwrap();
        rec(
            &mut got,
            "q3_dim_3x2",
            tup(&[
                Py::i(f.row_count_field as i64),
                Py::i(f.col_count as i64),
                Py::i(f.rows.len() as i64),
            ]),
        );
    }
    let rows_n = num_after(probe, "for r in range(");
    let cols_n = num_after(probe, "for c in range(");
    for r in 0..rows_n {
        for c in 0..cols_n {
            let mut e = env.clone();
            e.insert("r".to_string(), Py::i(r));
            e.insert("c".to_string(), Py::i(c));
            let a = cur.peek_args(0x6F3C1D80, &e);
            assert_eq!(a.len(), 3, "写格三实参");
            assert_eq!(a[0], Py::i(r), "行下标与循环变量一致");
            assert_eq!(a[1], Py::i(c), "列下标与循环变量一致");
            assert!(st
                .multiboards
                .set_element_value(mb, r as i32, c as i32, a[2].as_str()));
        }
    }
    cur.advance();
    let a = cur.take(0x6F3C1F70, &env);
    assert_eq!(a.len(), 1, "扩行实参");
    assert!(st.multiboards.set_row_count(mb, a[0].as_i64() as i32));
    let a = cur.take(0x6F3C18F0, &env);
    assert_eq!(a.len(), 1, "扩列实参");
    assert!(st.multiboards.set_col_count(mb, a[0].as_i64() as i32));
    cur.skip(0x6F3C0AB0); // get_cell 函数体内的查格调用

    let c11 = get_cell(&st, mb, &uses, &mut ui, &env).expect("格(1,1)在场");
    rec(&mut got, "q3_expand_keep_R1C1", Py::s(&c11.value));
    let c30 = get_cell(&st, mb, &uses, &mut ui, &env).expect("格(3,0)在场");
    rec(
        &mut got,
        "q3_expand_newrow_has_defval",
        tup(&[
            Py::s(&c30.value),
            Py::i(c30.color as i64),
            Py::s(&c30.icon),
            Py::i(c30.width as i64),
        ]),
    );
    let c02 = get_cell(&st, mb, &uses, &mut ui, &env).expect("格(0,2)在场");
    rec(
        &mut got,
        "q3_expand_newcol_empty_val",
        tup(&[
            Py::s(&c02.value),
            Py::i(c02.color as i64),
            Py::s(&c02.icon),
            Py::i(c02.width as i64),
        ]),
    );
    for name in ["q3_get_oob_row", "q3_get_oob_col", "q3_get_neg_row"] {
        let c = get_cell(&st, mb, &uses, &mut ui, &env);
        rec(&mut got, name, opt(c.map(|c| Py::s(&c.value))));
    }

    // 3.3 单格 setter（L665–L670）。
    let a = cur.take(0x6F3C1D50, &env);
    assert_eq!(a.len(), 3, "showValue 三实参");
    assert!(st.multiboards.set_element_show_value(
        mb,
        a[0].as_i64() as i32,
        a[1].as_i64() as i32,
        a[2].as_i64() != 0
    ));
    let a = cur.take(0x6F3C1D20, &env);
    assert_eq!(a.len(), 3, "showIcon 三实参");
    assert!(st.multiboards.set_element_show_icon(
        mb,
        a[0].as_i64() as i32,
        a[1].as_i64() as i32,
        a[2].as_i64() != 0
    ));
    let a = cur.take(0x6F3C1C40, &env);
    assert_eq!(a.len(), 3, "icon 三实参");
    assert!(st.multiboards.set_element_icon(
        mb,
        a[0].as_i64() as i32,
        a[1].as_i64() as i32,
        a[2].as_str()
    ));
    let a = cur.take(0x6F3C1E30, &env);
    assert_eq!(a.len(), 3, "width 三实参");
    assert!(st.multiboards.set_element_width(
        mb,
        a[0].as_i64() as i32,
        a[1].as_i64() as i32,
        f32::from_bits(a[2].as_u32())
    ));
    let c11 = get_cell(&st, mb, &uses, &mut ui, &env).unwrap();
    rec(
        &mut got,
        "q3_single_cell_setters",
        tup(&[
            Py::i(c11.show_value as i64),
            Py::i(c11.show_icon as i64),
            Py::s(&c11.icon),
            Py::i(c11.width as i64),
        ]),
    );

    // 代理句柄：rig `m.w32(mbi + 0x24, mb_proxy)`／`(+0x28, R)`／`(+0x2C, C)`＝MultiboardGetItem 坐标。
    let irow = num_after(probe, "m.w32(mbi + 0x28,");
    let icol = num_after(probe, "m.w32(mbi + 0x2C,");
    let mbi = st
        .multiboards
        .create_item(mb, irow as i32, icol as i32)
        .expect("建代理句柄");
    let a = cur.take(0x6F1F1280, &env);
    assert_eq!(a.len(), 5, "MultiboardSetItemValueColor 五实参");
    assert_eq!(a[0].as_u32(), mbi_handle, "句柄↔mbi");
    assert!(st.multiboards.set_item_value_color(
        mbi,
        pack_argb(
            a[1].as_i64() as i32,
            a[2].as_i64() as i32,
            a[3].as_i64() as i32,
            a[4].as_i64() as i32
        )
    ));
    let c11 = get_cell(&st, mb, &uses, &mut ui, &env).unwrap();
    rec(&mut got, "q3_item_argb_pack", Py::i(c11.color as i64));

    // 批量样式（L681–L686）。
    let a = cur.take(0x6F3C24D0, &env);
    assert_eq!(a.len(), 1);
    assert!(st.multiboards.set_items_show_value(mb, a[0].as_i64() != 0));
    let a = cur.take(0x6F3C2430, &env);
    assert_eq!(a.len(), 1);
    assert!(st.multiboards.set_items_show_icon(mb, a[0].as_i64() != 0));
    {
        let f = st.multiboards.frame(mb).unwrap();
        rec(
            &mut got,
            "q3_bulk_style_defaults",
            tup(&[
                Py::i(f.default_show_value as i64),
                Py::i(f.default_show_icon as i64),
            ]),
        );
    }
    // 探针该行四次查格：`(get_cell(0, 0)[2], get_cell(0, 0)[3], get_cell(3, 2)[2],
    // get_cell(3, 2)[3])`——逐次消费调用点。
    let c00 = get_cell(&st, mb, &uses, &mut ui, &env).unwrap();
    let c00b = get_cell(&st, mb, &uses, &mut ui, &env).unwrap();
    let c32 = get_cell(&st, mb, &uses, &mut ui, &env).unwrap();
    let c32b = get_cell(&st, mb, &uses, &mut ui, &env).unwrap();
    rec(
        &mut got,
        "q3_bulk_style_applied",
        tup(&[
            Py::i(c00.show_value as i64),
            Py::i(c00b.show_icon as i64),
            Py::i(c32.show_value as i64),
            Py::i(c32b.show_icon as i64),
        ]),
    );

    // 3.4 缩列 4×3→4×1（L688–L689）。
    let a = cur.take(0x6F3C18F0, &env);
    assert_eq!(a.len(), 1, "缩列实参");
    assert!(st.multiboards.set_col_count(mb, a[0].as_i64() as i32));
    let c00 = get_cell(&st, mb, &uses, &mut ui, &env).unwrap();
    let c20 = get_cell(&st, mb, &uses, &mut ui, &env).unwrap();
    let c01 = get_cell(&st, mb, &uses, &mut ui, &env);
    rec(
        &mut got,
        "q3_shrink_col_4x1",
        tup(&[
            Py::i(st.multiboards.frame(mb).unwrap().col_count as i64),
            Py::s(&c00.value),
            Py::s(&c20.value),
            opt(c01.map(|c| Py::s(&c.value))),
        ]),
    );

    // 3.5 缩行 4×1→1×1：原版递增下标残留（L691–L707）。
    let a = cur.take(0x6F3C1F70, &env);
    assert_eq!(a.len(), 1, "缩行实参");
    assert!(st.multiboards.set_row_count(mb, a[0].as_i64() as i32));
    {
        let f = st.multiboards.frame(mb).unwrap();
        rec(
            &mut got,
            "q3_shrink_row_bug_field",
            Py::i(f.row_count_field as i64),
        );
        rec(
            &mut got,
            "q3_shrink_row_bug_list_cnt",
            Py::i(f.rows.len() as i64),
        );
    }
    // `[get_cell(i, 0)[0] for i in range(got_list_cnt)]`：同一静态调用点按列表实存
    // 计数逐次求值（循环变量 i 绑定后不前进游标，循环毕前进一格）。
    let cnt = st.multiboards.frame(mb).unwrap().rows.len();
    let mut survivors = Vec::new();
    for i in 0..cnt {
        env.insert("i".to_string(), Py::i(i as i64));
        survivors.push(Py::s(
            &cell_at(&st, mb, &uses, ui, &env).expect("残留行在场").value,
        ));
    }
    env.remove("i");
    ui += 1;
    rec(&mut got, "q3_shrink_row_bug_survivors", Py::List(survivors));
    assert_eq!(ui, uses.len(), "get_cell 调用点须全部消费");

    // 3.6 最小化／显示／压制（L709–L730）。
    let events = |st: &QuestBoardState| -> Py {
        Py::List(
            st.hud
                .multiboard_frame_events
                .iter()
                .map(|(id, ev)| {
                    assert_eq!(*id, mb, "帧事件须属本面板");
                    Py::s(match ev {
                        MultiboardFrameEvent::Minimize => "MIN",
                        MultiboardFrameEvent::Expand => "MAX",
                    })
                })
                .collect(),
        )
    };
    let a = cur.take(0x6F1F11A0, &env);
    assert_eq!(a, vec![Py::i(mb_handle as i64), Py::Int(1)]);
    st.multiboard_minimize(mb, true);
    let a = cur.take(0x6F1E7F90, &env);
    assert_eq!(a, vec![Py::i(mb_handle as i64)]);
    rec(
        &mut got,
        "q3_min_set1",
        tup(&[
            Py::i(st.multiboards.get(mb).unwrap().minimized as i64),
            events(&st),
        ]),
    );
    let a = cur.take(0x6F1F11A0, &env);
    assert_eq!(a, vec![Py::i(mb_handle as i64), Py::Int(0)]);
    st.multiboard_minimize(mb, false);
    let a = cur.take(0x6F1E7F90, &env);
    assert_eq!(a, vec![Py::i(mb_handle as i64)]);
    rec(
        &mut got,
        "q3_min_set0",
        tup(&[
            Py::i(st.multiboards.get(mb).unwrap().minimized as i64),
            events(&st),
        ]),
    );
    let a = cur.take(0x6F1E7F90, &env);
    assert_eq!(a, vec![Py::Int(0)], "null 句柄读");
    rec(
        &mut got,
        "q3_min_null",
        Py::i(st.multiboards.get(0).map(|b| b.minimized).unwrap_or(false) as i64),
    );
    let a = cur.take(0x6F1E7F70, &env);
    assert_eq!(a, vec![Py::Int(0)], "null 句柄读");
    rec(
        &mut got,
        "q3_disp_null",
        Py::i(st.multiboards.get(0).map(|b| b.displayed).unwrap_or(false) as i64),
    );
    // rig：`m.w32(gui + 0x3AC, mb)`＝CGameUI+0x3ac 预置为本面板帧。
    st.hud.active_multiboard = Some(mb);
    let set_log = |st: &QuestBoardState| -> Py {
        Py::List(
            st.hud
                .multiboard_set_log
                .iter()
                .map(|o| opt(o.map(|v| Py::i(v as i64))))
                .collect(),
        )
    };
    let a = cur.take(0x6F357EC0, &env);
    assert_eq!(a, vec![Py::Int(1)]);
    st.multiboard_suppress_display(a[0].as_i64() != 0);
    rec(
        &mut got,
        "q3_suppress_set1",
        tup(&[Py::i(st.hud.multiboard_suppressed as i64), set_log(&st)]),
    );
    let a = cur.take(0x6F357EC0, &env);
    assert_eq!(a, vec![Py::Int(0)]);
    st.multiboard_suppress_display(a[0].as_i64() != 0);
    rec(
        &mut got,
        "q3_suppress_set0",
        tup(&[Py::i(st.hud.multiboard_suppressed as i64), set_log(&st)]),
    );
    assert!(cur.done(), "Q3 段 m.call 调用点须全部消费");

    (got, env)
}
