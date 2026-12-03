//! game_client 菜单鼠标相位验收（ev-menu-mouse 写码窗 2026-11-17）：
//! `CARGO_BIN_EXE_game_client` 子进程——`--input-script` mouse/move/wheel
//! token（main.rs 文法既有域）→ 归一化路由（E-0174）→ 布局命中（E-0244×
//! E-0222）→ 槽55→屏槽3 case 分发（E-0102）→ 切屏/拒绝/模态门结构化行。
//!
//! 坐标来源=装配期 `MOUSE-CANDIDATES` 行（布局求值单一源，SlotQuadEval）——
//! 探针段先跑一行取 SinglePlayerButton/OptionsButton 真实矩形中心，再喂
//! 脚本向量（零手工坐标）。覆盖面：点击切换/错钮断裂/不命中/拖出/滚轮
//! 登记/移动钳制行。
//!
//! 语料门：testdata 安装根缺失即 skip（带原因行，不静默）。headless 面
//! 不触 GPU；窗口化真机验证归 TR-HARNESS/他机。

use std::path::Path;
use std::process::Command;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// 安装根语料门（Game.dll+四 MPQ）。
fn install_ready() -> bool {
    let root = Path::new(CORPUS);
    if !root.join("Game.dll").is_file() {
        return false;
    }
    ["war3.mpq", "War3x.mpq", "War3xLocal.mpq", "War3Patch.mpq"]
        .iter()
        .all(|n| root.join(n).is_file())
}

/// 运行无头菜单子进程（语料经 --datadir 显式给）。
fn run_menu(script: &str) -> (i32, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_game_client"))
        .arg("--headless")
        .arg("--datadir")
        .arg(CORPUS)
        .arg("--input-script")
        .arg(script)
        .output()
        .expect("game_client 子进程启动失败");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

/// 从装配 stdout 提取注册控件矩形（MOUSE-CANDIDATES 行；探针段单源）。
fn probe_rect(out: &str, screen: u8, name: &str) -> Option<[i32; 4]> {
    let want = format!("MOUSE-CANDIDATES screen={screen} name={name} ");
    for line in out.lines() {
        if let Some(rest) = line.strip_prefix(&want) {
            let Some(rect) = rest.split("rect=[").nth(1) else {
                continue;
            };
            let body = rect.trim_end_matches(']');
            let nums: Vec<i32> = body
                .split(',')
                .filter_map(|s| s.trim().parse().ok())
                .collect();
            if nums.len() == 4 {
                return Some(nums.try_into().ok()?);
            }
        }
    }
    None
}

fn center(r: [i32; 4]) -> (i32, i32) {
    ((r[0] + r[2]) / 2, (r[1] + r[3]) / 2)
}

/// 探针：SP/Options 按钮矩形非退化且在宿主域（交付物=实际可操作控件清单）。
#[test]
fn probe_candidates_rows_are_machine_readable() {
    if !install_ready() {
        println!("SKIP game_client_menu_mouse: install root corpus missing ({CORPUS})");
        return;
    }
    let (_code, out) = run_menu("@0:key:09:down");
    let sp = probe_rect(&out, 2, "SinglePlayerButton").expect("SinglePlayerButton 候选行");
    assert!(sp[2] > sp[0] && sp[3] > sp[1], "SP 矩形非退化 {sp:?}");
    assert!(
        sp[0] >= 0 && sp[1] >= 0 && sp[2] <= 800 && sp[3] <= 600,
        "SP 矩形在宿主域 {sp:?}"
    );
    let op = probe_rect(&out, 2, "OptionsButton").expect("OptionsButton 候选行");
    assert!(op[2] > op[0] && op[3] > op[1], "Options 矩形非退化 {op:?}");
    assert!(out.contains("SCREEN-CLOSURE screen=2 "), "屏闭合审计行在场");
    assert!(out.contains("DIALOG-BUILD ok "), "DialogWar3 装配行在场");
}

/// 点击 SP 按钮中心：case0 → 延迟写 4 → 切 SP 屏（E-0114/E-0121②/E-0122）。
#[test]
fn click_single_player_button_switches_to_sp() {
    if !install_ready() {
        println!("SKIP: corpus missing");
        return;
    }
    let (_c, out) = run_menu("@0:key:09:down");
    let sp = probe_rect(&out, 2, "SinglePlayerButton").expect("SP 候选行");
    let (cx, cy) = center(sp);
    let script = format!(
        "@0:key:09:down;@1:move:{cx}:{cy};@2:mouse:l:down:{cx}:{cy};@3:mouse:l:up:{cx}:{cy}"
    );
    let (code, out) = run_menu(&script);
    assert_eq!(code, 0, "退出码 0；stdout=\n{out}");
    assert!(out.contains("MOUSE-PRESS btn=0"), "按下登记行");
    assert!(
        out.contains(&format!(
            "MOUSE-CLICK-FIRED screen=2 case=0x0 btn=0 name=SinglePlayerButton"
        )),
        "fire 行（0x40090064→槽55→屏槽3）"
    );
    assert!(
        out.contains("CASE-DISPATCHED screen=2 case=0x0"),
        "case 分发行"
    );
    assert!(
        out.contains("SCREEN-SWITCHED from=2 to=4 path=delayed-main-0x250"),
        "延迟写 4→SP 屏"
    );
    assert!(out.contains("SCREENSET final-current=4"), "终态=SP");
    assert!(out.contains("MOUSE-TALLY"), "鼠标记账行在场");
}

/// 点 Options 按钮中心：case4 → 延迟写 3 → 切 Options 屏。
#[test]
fn click_options_button_switches_to_options() {
    if !install_ready() {
        println!("SKIP: corpus missing");
        return;
    }
    let (_c, out) = run_menu("@0:key:09:down");
    let op = probe_rect(&out, 2, "OptionsButton").expect("Options 候选行");
    let (cx, cy) = center(op);
    let script = format!("@0:key:09:down;@1:mouse:l:down:{cx}:{cy};@2:mouse:l:up:{cx}:{cy}");
    let (code, out) = run_menu(&script);
    assert_eq!(code, 0, "退出码 0；stdout=\n{out}");
    assert!(
        out.contains("MOUSE-CLICK-FIRED screen=2 case=0x4 btn=0 name=OptionsButton"),
        "Options fire 行"
    );
    assert!(
        out.contains("SCREEN-SWITCHED from=2 to=3 path=delayed-main-0x250"),
        "延迟写 3→Options 屏"
    );
}

/// 错钮：左按下/右抬起=同钮链断裂拒绝（E-0174）——零分发不切屏。
#[test]
fn wrong_button_release_is_rejected() {
    if !install_ready() {
        println!("SKIP: corpus missing");
        return;
    }
    let (_c, probe) = run_menu("@0:key:09:down");
    let (cx, cy) = center(probe_rect(&probe, 2, "SinglePlayerButton").expect("SP 候选行"));
    let script = format!("@0:key:09:down;@1:mouse:l:down:{cx}:{cy};@2:mouse:r:up:{cx}:{cy}");
    let (code, out) = run_menu(&script);
    assert_eq!(code, 0);
    assert!(
        out.contains("MOUSE-REJECT btn=2 reason=release-without-press"),
        "同钮链断裂拒绝行（断裂钮=抬起侧右键 btn2）"
    );
    assert!(!out.contains("MOUSE-CLICK-FIRED"), "零 fire");
    assert!(out.contains("SCREENSET final-current=2"), "停留 MM");
}

/// 不命中：点击空白处=HIT-MISS（候选域=槽55 注册控件∧布局矩形）。
#[test]
fn click_outside_any_control_misses() {
    if !install_ready() {
        println!("SKIP: corpus missing");
        return;
    }
    let (code, out) = run_menu("@0:key:09:down;@1:mouse:l:down:5:5;@2:mouse:l:up:5:5");
    assert_eq!(code, 0);
    assert!(
        out.contains("MOUSE-HIT-MISS screen=2 press=(5, 5) reason=no-registered-control-at-point"),
        "不命中结构化行"
    );
    assert!(out.contains("SCREENSET final-current=2"), "停留 MM");
}

/// 拖出：按下在控件内、抬起在控件外=同钮校验失败（drag-out，E-0244 槽15）。
#[test]
fn drag_out_of_button_does_not_fire() {
    if !install_ready() {
        println!("SKIP: corpus missing");
        return;
    }
    let (_c, probe) = run_menu("@0:key:09:down");
    let (cx, cy) = center(probe_rect(&probe, 2, "SinglePlayerButton").expect("SP 候选行"));
    let script = format!("@0:key:09:down;@1:mouse:l:down:{cx}:{cy};@2:mouse:l:up:10:10");
    let (code, out) = run_menu(&script);
    assert_eq!(code, 0);
    assert!(
        out.contains("MOUSE-CLICK-NONE screen=2 btn=0 frame=SinglePlayerButton release=(10, 10) reason=drag-out"),
        "拖出失败面结构化行"
    );
    assert!(out.contains("SCREENSET final-current=2"), "停留 MM");
}

/// 滚轮/移动：case12 滚轮臂（MM 无消费方 → `consumed=false` 登记行；
/// 7271d848 LAN 刀把滚轮接屏 9/10 后，登记行改为 `screen={cur} … consumed=…`
/// 形——E-0322④ CListBoxWar3 滚轮锚）；移动=钳制缓存行。
#[test]
fn wheel_and_move_are_structured_not_silent() {
    if !install_ready() {
        println!("SKIP: corpus missing");
        return;
    }
    let (code, out) = run_menu("@0:key:09:down;@1:move:2000:3000;@2:wheel:400:120");
    assert_eq!(code, 0);
    assert!(
        out.contains("MOUSE-MOVE raw=(2000,3000) clamped=(801.000,601.000)"),
        "case9 视口 ±1.0 钳制行"
    );
    assert!(
        out.contains(
            "MOUSE-WHEEL screen=2 at_x=400 delta=120 \
             consumed=false (scrollbar inactive or non-list screen)"
        ),
        "滚轮登记行（MM 无消费方，消费方沿留）"
    );
    assert!(out.contains("SCREENSET final-current=2"), "停留 MM");
}

// ─────────────────────────────────────────────────────────────────────────
// 设置屏交互子进程验收（2026-11-19 设置交互窗；契约见
// `.zcode/plans/menu-settings-resource-pipeline-20261119.md` P1 节）
// ─────────────────────────────────────────────────────────────────────────

/// 运行无头菜单子进程（**隔离偏好后端**：`--prefs-store memory`——写集落盘
/// 只进内存后端，零真注册表副作用；OK 面验收必须用此入口）。
fn run_menu_memory(script: &str) -> (i32, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_game_client"))
        .arg("--headless")
        .arg("--datadir")
        .arg(CORPUS)
        .arg("--prefs-store")
        .arg("memory")
        .arg("--input-script")
        .arg(script)
        .output()
        .expect("game_client 子进程启动失败");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

/// 设置交互全链（真坐标）：MM→OptionsButton（case0x4）→Options 屏重进读回
/// →SoundButton（tab case0x2）→OKButton（case0x3 写集落盘）→延迟 +0x180=2
/// 回 MM（E-0289⑤ / E-0120①② / E-0121④ / E-0166 槽3 注册对）。
#[test]
fn options_tab_ok_mouse_chain_persists_write_set() {
    if !install_ready() {
        println!("SKIP options_chain: corpus missing ({CORPUS})");
        return;
    }
    // 探针取真实矩形（布局求值单源；零手工坐标）。
    let (_c, probe) = run_menu("@0:key:09:down");
    let (ox, oy) = center(probe_rect(&probe, 2, "OptionsButton").expect("OptionsButton 候选行"));
    let (sx, sy) = center(probe_rect(&probe, 3, "SoundButton").expect("SoundButton 候选行"));
    let (kx, ky) = center(probe_rect(&probe, 3, "OKButton").expect("OKButton 候选行"));
    let script = format!(
        "@0:key:09:down;@1:move:{ox}:{oy};@2:mouse:l:down:{ox}:{oy};@3:mouse:l:up:{ox}:{oy};\
@5:move:{sx}:{sy};@6:mouse:l:down:{sx}:{sy};@7:mouse:l:up:{sx}:{sy};\
@9:move:{kx}:{ky};@10:mouse:l:down:{kx}:{ky};@11:mouse:l:up:{kx}:{ky}"
    );
    let (code, out) = run_menu_memory(&script);
    assert_eq!(code, 0, "退出码 0；stdout=\n{out}");
    // 入口=MM case0x4（E-0121①）→ 屏 3。
    assert!(
        out.contains("MOUSE-CLICK-FIRED screen=2 case=0x4 btn=0 name=OptionsButton"),
        "OptionsButton fire 行"
    );
    assert!(
        out.contains("SCREEN-SWITCHED from=2 to=3 path=delayed-main-0x250"),
        "延迟写 3 → Options 屏"
    );
    // 重进读回（E-0289⑤ 装载体在切入时重走；引擎衔接见任务档未决⑤）。
    assert!(
        out.contains("PREF-RELOADED store=memory selector=all why=options-reentry"),
        "切入重载落盘值"
    );
    assert!(
        out.contains("OPTIONS-PREFS-REINIT why=delayed-main-0x250 events=38"),
        "重走初值装载（32 序 + vt10c 5）"
    );
    // tab 切换=SoundButton case0x2（E-0166 注册对 Sound=2）。
    assert!(
        out.contains("CASE-DISPATCHED screen=3 case=0x2"),
        "SoundButton→case2 分发"
    );
    // OK=写集落盘（写集 {0x1a,0x1b,0x1c,0x1d,0x1e,5,9,10} ∩ 控件态 → 十进制
    // id 26/27/28/29/30/5）+ 音频 + 延迟 2。
    for id in [5u32, 26, 27, 28, 29, 30] {
        assert!(
            out.contains(&format!("PREF-SAVED id={id} store=memory")),
            "写集落盘 id={id}（0x{id:x}）"
        );
    }
    assert!(
        out.contains("CASE-DISPATCHED screen=3 case=0x3"),
        "OKButton→case3 分发"
    );
    assert!(
        out.contains("SCREEN-SWITCHED from=3 to=2 path=delayed-options-0x180"),
        "OK 延迟 +0x180=2 回 MM（E-0121②）"
    );
    assert!(out.contains("SCREENSET final-current=2"), "终态 MM");
}

/// Cancel=放弃修改：延迟尾段同目标回 MM，**零落盘**（E-0121④ 回滚语义）。
#[test]
fn options_cancel_mouse_chain_writes_nothing() {
    if !install_ready() {
        println!("SKIP options_cancel_chain: corpus missing ({CORPUS})");
        return;
    }
    let (_c, probe) = run_menu("@0:key:09:down");
    let (ox, oy) = center(probe_rect(&probe, 2, "OptionsButton").expect("OptionsButton 候选行"));
    let (cx, cy) = center(probe_rect(&probe, 3, "CancelButton").expect("CancelButton 候选行"));
    let script = format!(
        "@0:key:09:down;@1:move:{ox}:{oy};@2:mouse:l:down:{ox}:{oy};@3:mouse:l:up:{ox}:{oy};\
@5:move:{cx}:{cy};@6:mouse:l:down:{cx}:{cy};@7:mouse:l:up:{cx}:{cy}"
    );
    let (code, out) = run_menu_memory(&script);
    assert_eq!(code, 0, "退出码 0；stdout=\n{out}");
    assert!(
        out.contains("CASE-DISPATCHED screen=3 case=0x4"),
        "CancelButton→case4 分发"
    );
    assert!(
        out.contains("SCREEN-SWITCHED from=3 to=2 path=delayed-options-0x180"),
        "Cancel 尾段同 OK 目标（E-0121④）"
    );
    assert!(
        !out.contains("PREF-SAVED"),
        "Cancel 零落盘（回读存储，不写集）"
    );
    assert!(out.contains("SCREENSET final-current=2"), "终态 MM");
}
