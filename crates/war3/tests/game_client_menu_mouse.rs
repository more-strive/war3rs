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

/// 滚轮/移动：case12 滚轮臂=菜单面无消费方（登记行）；移动=钳制缓存行。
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
        out.contains("MOUSE-WHEEL at_x=400 delta=120 noted-not-routed reason=no-menu-consumer"),
        "滚轮登记行（消费方沿留）"
    );
    assert!(out.contains("SCREENSET final-current=2"), "停留 MM");
}
