//! 主菜单预览包装配收口+可复现双跑验收（写码班·刀A，2026-11-13；新文件不并
//! 既有套件）。全部消费已落库面，零新取证零新 E-ID——本档是**工程装配面**
//! 测试：对 package-milestone 的产物程序（`menu_preview` bin）做 headless
//! 实跑断言（AGENTS：验证只认实跑输出）。
//!
//! 消费 E-ID/产品面：
//! - **E-0218**（installroot 定位→七件身份校验→四档开链）：bin 启动链
//!   `--datadir` 注入安装根，实跑过身份门即 `INSTALL-ROOT ok` 行+退出码 0。
//! - **E-0008/E-0059/E-0166**（SetScreen 状态机/工厂链/槽55；screenmgr 支持
//!   域）：支持域 15 屏（首批 4∪扩屏 9∪装载屏 1∪BN 主屏 1）全装配——
//!   Title=NO-DRAW 显式行、其余 14 屏 SCREEN-BUILT；支持域外 9 屏装配期
//!   `UNSUPPORTED-SCREEN` 显式行（零静默收口，常量消费不另立清单）；
//!   `SCREENSET supported=` 与 screenmgr 常量同源（15，随常量伸缩）。
//! - **E-0216①④/E-0223⑤/E-0224③**（帧树呈现/纹理 flags 采样器/6 索引模板
//!   ——`render::gpu_ui` 直绘路径）：bin 在窗呈现面接线（本刀收口＝e0216
//!   消费注记三·沿留①）的逐位等价由 `render_direct_e0216.rs` 承载；本档只
//!   断言 headless 侧零 BLOCKED（呈现失败面不触）。
//! - **E-0217/E-0150/E-0105/E-0224①②③**（GlyphCache/FreeType/FRIZQT 锚/
//!   行高行进+双对象域+quad 装配——`render::atlas`）：`FONT ok` 行与
//!   `TEXT-EMIT` 行在案（真图集出字，glyph-quads>0 至少一屏；按钮标签
//!   布局机未证面由各行 skipped= 计数承载＝0984e29 工程沿留声明）。
//! - **PROJECT「里程碑打包」条款**（可复现双跑）：同输入两次 headless 实跑
//!   stdout 逐字节相等（REPRO 同构断言——ps1 `package-milestone` 的
//!   `REPRO result=match` 是**产物哈希**维，本档钉**结构化输出**维，互不
//!   代替）。
//!
//! 活档门：语料缺席 skip-with-reason（任务书口径，循 preview_runtime 先例）；
//! 语料在档但身份不符时 bin 以码 3 退出（E-0218 失败面），断言如实挂。

use std::path::Path;
use std::process::Command;

use war3::glue::screenmgr::{SUPPORTED_SCREENS, UNSUPPORTED_SCREENS};

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// 语料在场性（缺席=skip-with-reason；bin 自带七件身份门无需重复断言）。
fn corpus_present() -> bool {
    let ok = Path::new(INSTALL).join("Game.dll").exists();
    if !ok {
        eprintln!("skip-with-reason: 真档缺失 {INSTALL:?}（语料未就位）");
    }
    ok
}

/// headless 实跑一次（stdout+stderr 合收——bin 的结构化行全走 stdout，
/// stderr 只会有 panic 面；合收可在 panic 时一并暴露）。
fn run_headless() -> (i32, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_menu_preview"))
        .arg("--headless")
        .arg("--datadir")
        .arg(INSTALL)
        .output()
        .expect("menu_preview 子进程启动失败");
    let mut text = String::from_utf8_lossy(&out.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&out.stderr));
    (out.status.code().unwrap_or(-1), text)
}

/// ─────────────────────────
/// ① 装配收口冒烟：14 屏支持域全装配/支持域外显式行/字体+出字在案/零 BLOCKED
/// ─────────────────────────
#[test]
fn headless_assembly_closure_smoke() {
    if !corpus_present() {
        return;
    }
    let (code, text) = run_headless();
    assert_eq!(code, 0, "headless 退出码 0（装配链零 panic）：\n{text}");
    assert!(
        !text.contains("BLOCKED"),
        "装配链零 BLOCKED 行（安装根/语料/字体/呈现失败面全不触）"
    );

    // E-0218 定位链。
    assert!(
        text.contains("INSTALL-ROOT ok "),
        "INSTALL-ROOT ok 行在案（E-0218 定位→校验→开链实跑）"
    );
    // E-0217/E-0150/E-0105 字体链。
    assert!(
        text.contains("FONT ok face=FRIZQT__.TTF"),
        "FONT ok 行在案（FRIZQT 真档装载+layout_line 探针）"
    );

    // 支持域 15 屏：Title=NO-DRAW 显式行；其余 14 屏 SCREEN-BUILT 全装配。
    assert!(
        text.contains("NO-DRAW screen=0 reason=pure-code-title"),
        "Title 纯代码屏显式 NO-DRAW 行"
    );
    for i in SUPPORTED_SCREENS {
        if i == 0 {
            continue;
        }
        assert!(
            text.contains(&format!("SCREEN-BUILT index={i} ")),
            "支持域屏 {i} SCREEN-BUILT 行在案（全装配）"
        );
        // E-0224 出字面：每装配屏 TEXT-EMIT 行在案（skipped 计数承载
        // 按钮标签布局机未证面——零静默）。
        assert!(
            text.contains(&format!("TEXT-EMIT screen={i} ")),
            "支持域屏 {i} TEXT-EMIT 结构化行在案"
        );
    }
    // 真图集出字至少一屏非零（语料实测=screen 4 SinglePlayerMenu 标题帧）。
    let any_glyphs = text.lines().any(|l| {
        if !l.starts_with("TEXT-EMIT") {
            return false;
        }
        l.split("glyph-quads=")
            .nth(1)
            .and_then(|s| s.split(' ').next())
            .and_then(|v| v.parse::<u32>().ok())
            .is_some_and(|n| n > 0)
    });
    assert!(
        any_glyphs,
        "至少一屏 TEXT-EMIT glyph-quads>0（真图集出字实跑）"
    );

    // 支持域外 9 屏装配期显式行（零静默收口，本刀新增面）。
    for i in UNSUPPORTED_SCREENS {
        assert!(
            text.contains(&format!("UNSUPPORTED-SCREEN screen={i} ")),
            "支持域外屏 {i} UNSUPPORTED-SCREEN 显式行在案"
        );
    }
    // SCREENSET 与 screenmgr 常量同源。
    assert!(
        text.contains(&format!(
            "SCREENSET built=[{}] supported={}",
            SUPPORTED_SCREENS
                .iter()
                .filter(|&&i| i != 0)
                .map(|i| i.to_string())
                .collect::<Vec<_>>()
                .join(","),
            SUPPORTED_SCREENS.len(),
        )),
        "SCREENSET built/supported 与支持域常量一致（陈旧硬编码 13 已收口）"
    );
}

/// ─────────────────────────
/// ② 可复现双跑（同构断言）：同输入两次 headless 实跑 stdout 逐字节相等
/// ─────────────────────────
#[test]
fn headless_double_run_repro() {
    if !corpus_present() {
        return;
    }
    let (code1, text1) = run_headless();
    let (code2, text2) = run_headless();
    assert_eq!(code1, 0, "首跑退出码 0：\n{text1}");
    assert_eq!(code2, 0, "次跑退出码 0：\n{text2}");
    assert_eq!(
        text1, text2,
        "双跑结构化输出逐字节一致（PROJECT「里程碑打包」可复现口径的输出维；\
         产物哈希维=ps1 package-milestone REPRO result=match）"
    );
}
