//! game_client 菜单相位验收（2026-11-16 P1 启动链/主菜单纵向窗）：`CARGO_BIN_EXE_
//! game_client` 子进程断言——`--map` 缺席菜单相位（boot→Title→MainMenu→
//! SinglePlayer→Options 纵向）的结构化行+退出码面。
//!
//! 证据（在库，零新取证）：E-0015/E-0008（boot 默认首屏=Title）、E-0126⑩
//! （Title 事件 1→SetScreen(2)）、E-0114（MM 34 case）/E-0121（延迟切屏闭环
//! case0x19/0x16）/E-0122（SP case0 延迟写 +0x250=4）、E-0064③（SP 槽21 N=2
//! 直切回 MM）、E-0167⑥（Options ESC=Cancel 同体→延迟写 +0x180=2）、
//! E-0029×E-0129（音频过渡编排）、E-0094 族（kbdnav）。消费面=screenmgr/evtrt
//! 产品面（menu.rs 档头证据契约）。
//!
//! 语料门：testdata 安装根（Game.dll+四 MPQ）缺失即 skip（带原因行，不静默）。
//! 无头面不触 GPU；窗口化真机开窗验证归 TR-HARNESS/他机（E-0131 口径）。

use std::path::Path;
use std::process::Command;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// 安装根语料门（Game.dll+四 MPQ；ARCHIVE_OPEN_TABLE 同名表）。
fn install_ready() -> bool {
    let root = Path::new(CORPUS);
    if !root.join("Game.dll").is_file() {
        return false;
    }
    ["war3.mpq", "War3x.mpq", "War3xLocal.mpq", "War3Patch.mpq"]
        .iter()
        .all(|n| root.join(n).is_file())
}

/// 运行 bin 子进程（无头菜单相位；语料经 --datadir 显式给）。
fn run_menu(args: &[&str]) -> (i32, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_game_client"))
        .arg("--headless")
        .arg("--datadir")
        .arg(CORPUS)
        .args(args)
        .output()
        .expect("game_client 子进程启动失败");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

/// 全纵向键脚本（工程演示序，非行为证据）：Title→MM→SP→MM→Options→MM
/// （每条转换均有在库证据锚；见套件头注）。
const VERTICAL_SCRIPT: &str = "@0:key:09:down;@1:key:09:down;@2:key:0d:down;@3:key:1b:down;@4:key:09:down;@5:key:09:down;@6:key:09:down;@7:key:0d:down;@8:key:1b:down";

#[test]
fn menu_vertical_boot_to_main_menu_and_back() {
    if !install_ready() {
        println!("SKIP game_client_menu: install root corpus missing ({CORPUS})");
        return;
    }
    let (code, out) = run_menu(&["--input-script", VERTICAL_SCRIPT]);
    assert_eq!(code, 0, "菜单相位纵向退出码 0；stdout=\n{out}");

    // boot 默认首屏=Title 屏 0（E-0015/E-0008 构造初值）。
    assert!(
        out.contains("SCREEN-SWITCHED from=- to=0 path=boot-entry"),
        "boot 入屏 Title 缺行"
    );
    // Title 事件 1→SetScreen(2)（E-0126⑩；导航键面承载=工程接线声明）。
    assert!(
        out.contains("SCREEN-SWITCHED from=0 to=2 path=title-case1"),
        "Title→MainMenu 缺行"
    );
    // 首批四屏装配（E-0166 生效档；Title=纯代码屏 NO-DRAW）。
    assert!(out.contains("SCREEN-BUILT index=2 class=CMainMenu name=MainMenuFrame"));
    assert!(out.contains("SCREEN-BUILT index=3 class=COptionsMenu name=OptionsMenu"));
    assert!(out.contains("SCREEN-BUILT index=4 class=CSinglePlayerMenu name=SinglePlayerMenu"));
    assert!(out.contains("NO-DRAW screen=0 reason=pure-code-title"));

    // MM case0 → 延迟写 +0x250=4 → pump 过渡入 SP（E-0114/E-0121②/E-0122）。
    assert!(out.contains("CASE-DISPATCHED screen=2 case=0x0"));
    assert!(out.contains("SCREEN-SWITCHED from=2 to=4 path=delayed-main-0x250"));

    // SP 槽21 N=2 直切回 MM（E-0064③；direct_switch 在 screenmgr 内部完成）。
    assert!(out.contains("ESC-ROUTED screen=4 handler=0x0 status=Executed"));
    assert!(out.contains("INTERNAL-SWITCH from=4 to=2"));
    assert!(out.contains("AUDIO-TRANSITION-SKIPPED reason=direct-switch-inside-screenmgr"));

    // MM case4 → 延迟写 3 → pump 过渡入 Options（E-0114/E-0121②）。
    assert!(out.contains("CASE-DISPATCHED screen=2 case=0x4"));
    assert!(out.contains("SCREEN-SWITCHED from=2 to=3 path=delayed-main-0x250"));

    // Options ESC=Cancel 同体（E-0167⑥）：回滚+返回尾段延迟写 +0x180=2 →
    // pump 过渡切回 MM；SUSPEND 前置（E-0121 case0x16 形）。
    assert!(
        out.contains("ESC-ROUTED screen=3 handler=0x6f297900 status=Executed"),
        "Options 槽21=Cancel 同体 handler 锚"
    );
    assert!(out.contains("SCREEN-SWITCHED from=3 to=2 path=delayed-options-0x180"));

    // 终态=MainMenu；首屏音乐槽 0=NoMusic（E-0029 表消费事实）。
    assert!(out.contains("SCREENSET final-current=2"));
    assert!(out.contains("AUDIO-ENTERED screen=0 outcome=NoMusic"));
    // 音频过渡序（E-0273 事实③证序——2026-11-18 收口：SetScreen 体内无前置
    // 离屏停，AUDIO-LEFT 行随旧假设移除）：屏 2/3 有入屏编排行；屏 4 走直切
    // 路（INTERNAL-SWITCH）=AUDIO-TRANSITION-SKIPPED 显式面（直切族音频序
    // 锚不闭合沿留，screenmgr 时序注记）。
    for s in [2u8, 3] {
        assert!(
            out.contains(&format!("AUDIO-ENTERED screen={s}")),
            "AUDIO-ENTERED screen={s} 缺行（入屏编排）"
        );
    }
    // 背景层（2026-11-18 菜单流程交付窗起 menuflow 统一装配）：三层结构化
    // 行+背景模型装载行（此前 SPRITE-LAYERS-PENDING 沿留面已收口）。
    assert!(out.contains("SPRITE-LAYERS version="));
    assert!(out.contains("MODEL3D-BG ok"), "背景模型装载行");
}

#[test]
fn menu_exit_chain_via_keyboard_quits() {
    if !install_ready() {
        println!("SKIP game_client_menu: install root corpus missing ({CORPUS})");
        return;
    }
    // Exit 链（E-0114② case0xc；E-0121 未决② sink 机械沿留——用户可见效果=
    // 进程退出，menuflow 承载声明）：Tab 入 MM→Tab×5 焦点 ExitButton（注册序
    // 第 6 项）→Return 激活 → EXIT-REQUESTED + exit-requested=true + 码 0。
    // 键序=Tab（Title→MM）+Tab×6（兄弟序步进至第 6 项 ExitButton）+Return。
    let script = "@0:key:09:down;@1:key:09:down;@2:key:09:down;@3:key:09:down;@4:key:09:down;@5:key:09:down;@6:key:09:down;@7:key:0d:down";
    let (code, out) = run_menu(&["--input-script", script]);
    assert_eq!(
        code, 0,
        "退出链退出码 0；stdout=
{out}"
    );
    assert!(out.contains("SCREEN-SWITCHED from=0 to=2 path=title-case1"));
    assert!(
        out.contains("EXIT-REQUESTED"),
        "MM case0xc 退出链结构化行（stdout=
{out}）"
    );
    assert!(out.contains("EXITED exit-requested=true"));
}

#[test]
fn menu_boot_only_rests_on_title() {
    if !install_ready() {
        println!("SKIP game_client_menu: install root corpus missing ({CORPUS})");
        return;
    }
    let (code, out) = run_menu(&[]);
    assert_eq!(code, 0, "boot-only 退出码 0；stdout=\n{out}");
    assert!(out.contains("SCREEN-SWITCHED from=- to=0 path=boot-entry"));
    // 无脚本=Title 入屏后停驻（屏 0 无 SetScreen 入口，NoSwitch）。
    assert!(out.contains("SCREENSET final-current=0"));
    assert!(out.contains("INPUT-SCRIPT absent"));
}

#[test]
fn menu_world_only_flags_are_structured_ignored() {
    if !install_ready() {
        println!("SKIP game_client_menu: install root corpus missing ({CORPUS})");
        return;
    }
    let (code, out) = run_menu(&["--open-gate", "--slots", "2", "--rate-tier", "1"]);
    assert_eq!(code, 0);
    assert!(
        out.contains("ARG-IGNORED-MENU flags=[--slots,--rate-tier,--open-gate]"),
        "世界模式旗标在菜单相位=结构化忽略行；stdout=\n{out}"
    );
}

#[test]
fn menu_unrouted_key_and_sp_mode_field_are_structured() {
    if !install_ready() {
        println!("SKIP game_client_menu: install root corpus missing ({CORPUS})");
        return;
    }
    let (code, out) = run_menu(&[
        "--input-script",
        "@0:key:09:down;@1:key:31:down;@2:key:09:down;@3:key:0d:down;@4:key:09:down;@5:key:0d:down",
    ]);
    assert_eq!(code, 0);
    // @1：MM 屏上非导航键（0x31='1'）→UNROUTED-KEY（E-0102 口径：不在库键
    // 不造键面——结构化行）。
    assert!(
        out.contains("UNROUTED-KEY face=unrouted screen=2"),
        "不在库键=结构化行不造键面；stdout=\n{out}"
    );
    // @2/@3：SinglePlayerButton 聚焦→case0 延迟写 +0x250=4→pump 过渡入 SP。
    assert!(out.contains("SCREEN-SWITCHED from=2 to=4 path=delayed-main-0x250"));
    // @4/@5：SP 屏内键面→模式字段写路径（E-0122② +0x2c0）→MODE-FIELD-WRITTEN
    // 显式不切屏（case0x1a 消费触发未证=E-0122⑤；id 值=注册序首钮语义，
    // 断言前缀不钉具体钮）。终态停 SP。
    assert!(
        out.contains("MODE-FIELD-WRITTEN screen=4 id="),
        "SP 模式字段写=结构化登记不自动切屏；stdout=\n{out}"
    );
    assert!(out.contains("SCREENSET final-current=4"));
}

/// Options 槽55 构建尾偏好初值装载（E-0289 事实⑤ 消费）：装配期
/// `OPTIONS-PREFS-INIT` 结构化行在场+装载面计数（38 事件=单例 1+序点
/// 32+vt10c 尾 5）+关键控件态落源（默认读 atol 域，值面随偏好装载态）。
#[test]
fn menu_options_prefs_init_at_build() {
    if !install_ready() {
        println!("SKIP menu_options_prefs_init: install root corpus missing ({CORPUS})");
        return;
    }
    let (code, out) = run_menu(&[]);
    assert_eq!(code, 0, "菜单相位退出码 0；stdout=\n{out}");
    let line = out
        .lines()
        .find(|l| l.starts_with("OPTIONS-PREFS-INIT"))
        .expect("OPTIONS-PREFS-INIT 结构化行缺席（E-0289 槽55 构建尾）");
    // 事件面：1（单例确保）+32（序点表）+5（vt10c 尾）=38。
    assert!(
        line.contains("events=38"),
        "装载事件计数 38（单例 1+序点 32+尾 5）：{line}"
    );
    assert!(line.contains("seq=32"), "序点表 32");
    assert!(line.contains("vt10c=5"), "vt10c 尾 5");
    // 四联音量 id 0..3 必在写集（装载序尾段 QuadVolumeSet）。
    assert!(line.contains("0x0="), "四联音量 id0 在写集：{line}");
    assert!(line.contains("0x3="), "四联音量 id3 在写集：{line}");
    // 滑条族 id 0x27 在写集（abs 形——值域随偏好态，非钉值断言）。
    assert!(line.contains("0x27="), "滑条 id 0x27 在写集：{line}");
}

/// MainMenu Logo 精灵装配链（e0166①+e0233①+E-0183 消费）：版本化键
/// MainMenuLogo_V1→war3skins [Default]→.mdx 变体→MDLX 解析（4 顶点 quad
/// 结构门）+TFT 贴图；绘制面=CSpriteUber 几何比例（E-0134 未决）结构化
/// 沿留行。
#[test]
fn menu_logo_sprite_assembly_chain() {
    if !install_ready() {
        println!("SKIP menu_logo_sprite: install root corpus missing ({CORPUS})");
        return;
    }
    let (code, out) = run_menu(&[]);
    assert_eq!(code, 0, "stdout=\n{out}");
    assert!(
        out.contains(r"LOGO-ASSEMBLE ok art=UI\Glues\MainMenu\WarCraftIIILogo_exp\WarCraftIIILogo_exp.mdl geosets=1 verts=4"),
        "版本化键解析+模型解析链（LOGO-ASSEMBLE 行）"
    );
    assert!(
        out.contains(r"texture=ReplaceableTextures\WorldEditUI\WarcraftIIIFTLogo.blp sequences=4"),
        "TFT 贴图+4 序列锚"
    );
    assert!(
        out.contains("LOGO-EMIT-SKIP reason=band-basis-writer-pending"),
        "帧树 rect 静态退化（E-0295③）——带条目 basis=E-0295 未决①，结构化沿留非静默"
    );
    assert!(
        out.contains("BN-GATE disabled=true count=2 outA=0x13"),
        "BN 可用门=禁用（E-0296：font.exp 第二记录提取出参 A==0x13——本语料）"
    );
}

/// BN/Realm 按钮禁用面（E-0296×E-0166 消费刀）：本语料门=禁用 ⇒
/// 悬停不入域（无 MOUSE-HOVER-ENTER）+点击结构化拒绝（control-disabled）。
#[test]
fn menu_bn_gate_disables_buttons() {
    if !install_ready() {
        println!("SKIP menu_bn_gate: corpus missing ({CORPUS})");
        return;
    }
    // BattleNetButton 带=实测 y∈[195,215]（单点扫描悬停行定标）。
    let script = "@1:key:09:down;@2:move:680:205;@4:mouse:l:down:680:205;@5:mouse:l:up:680:205;@6:move:400:300";
    let (code, out) = run_menu(&["--input-script", script]);
    assert_eq!(code, 0, "stdout=\n{out}");
    assert!(out.contains("BN-GATE disabled=true"), "门=禁用（装配期行）");
    assert!(
        !out.contains("MOUSE-HOVER-ENTER screen=2 frame=BattleNetButton"),
        "禁用控件不入悬停域（CControl 使能位门）"
    );
    assert!(
        !out.contains("MOUSE-PRESS-STATE screen=2 frame=BattleNetButton"),
        "禁用控件无按压高亮"
    );
    assert!(
        out.contains(
            "MOUSE-CLICK-NONE screen=2 btn=0 frame=BattleNetButton reason=control-disabled"
        ),
        "禁用控件点击=结构化拒绝不静默不下穿"
    );
    assert!(
        out.contains("BN-DISABLED-VIS frames=2"),
        "禁用视觉面行（E-0209② 四态背板换绑+E-0275⑤ 文字灰化——w32 刀 A）"
    );
}

/// 悬停/按压三态面（E-0275⑤ 消费·w30 刀7）：MM 屏悬停 SinglePlayerButton
/// →MOUSE-HOVER-ENTER/LEAVE 行+refresh 重走（结构化）；按压态行。
#[test]
fn menu_hover_press_state_lines() {
    if !install_ready() {
        println!("SKIP menu_hover_press: corpus missing ({CORPUS})");
        return;
    }
    let script =
        "@0:key:09:down;@1:key:09:down;@3:move:680:141;@5:mouse:l:down:680:141;@6:move:400:300";
    let (code, out) = run_menu(&["--input-script", script]);
    assert_eq!(code, 0, "stdout=\n{out}");
    assert!(
        out.contains("MOUSE-HOVER-ENTER screen=2 frame=SinglePlayerButton"),
        "悬停进入行（E-0169 MouseEnter=域A 0x10）"
    );
    assert!(
        out.contains("MOUSE-HOVER-LEAVE screen=2 frame=SinglePlayerButton"),
        "悬停离开行"
    );
    assert!(
        out.contains("MOUSE-PRESS-STATE screen=2 frame=SinglePlayerButton down=true"),
        "按压态行（域A bit2——域B∧按压高亮支输入）"
    );
}

/// MainMenu 版本串帧（E-0166④ 消费·w30 刀9）：代码建 CTextFrame@+0x24c
/// 文本="1.27.0.52240"（%d.%d.%d.%d 1/27/0/52240——日期戳死参），
/// BOTTOMRIGHT 锚（九宫槽 8）x=−0.0082，FRIZQT@0.015 父链缺省。
#[cfg(feature = "fontraster")]
#[test]
fn menu_version_text_frame() {
    if !install_ready() {
        println!("SKIP menu_version: corpus missing ({CORPUS})");
        return;
    }
    // 默认（无参）形态：装配期行在场。
    let (code, out) = run_menu(&[]);
    assert_eq!(code, 0, "stdout=\n{out}");
    assert!(
        out.contains("VERSION-EMIT screen=2 text=1.27.0.52240 quads=12"),
        "版本串 12 字符出字（{})",
        out.lines()
            .find(|l| l.starts_with("VERSION-EMIT"))
            .unwrap_or("缺行")
    );
    assert!(
        out.contains("right=791.8"),
        "BOTTOMRIGHT 锚 −0.0082×UI_SCALE（right=800−8.2）"
    );
    assert!(
        out.contains("px_h=15"),
        "CScreenFrame 缺省高 0.015×UI_SCALE=15px"
    );
}

/// CJK 字体接管（用户令 2026-11-19「跟随本机实测行为」·刀11）：dfst-m3u
/// 装载（尺寸锚 6221576B）+帧名 miss→接管——菜单中文以 dfst 字形出字。
#[cfg(feature = "fontraster")]
#[test]
fn menu_cjk_font_takeover() {
    if !install_ready() {
        println!("SKIP menu_cjk: corpus missing ({CORPUS})");
        return;
    }
    let (code, out) = run_menu(&[]);
    assert_eq!(code, 0, "stdout=\n{out}");
    assert!(
        out.contains(
            r#"CJK-FACE ok file=Fonts\dfst-m3u.ttf len=6221576 probe="单人模式"@16 width="#
        ),
        "dfst face 装载+CJK 栅格探针（{})",
        out.lines()
            .find(|l| l.starts_with("CJK-FACE"))
            .unwrap_or("缺行")
    );
    // 屏 2：8 个具名帧全接管（MasterFont 族→dfst）。
    assert!(
        out.contains("TEXT-EMIT screen=2 frames=8") && out.contains("font-hooked=8"),
        "全帧接管计数"
    );
    assert!(
        out.contains("font-fallback=8"),
        "接管帧在选择面仍计 DefaultFallback（名 miss 语义）——hooked 独立计数"
    );
}
