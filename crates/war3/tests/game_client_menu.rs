//! game_client 菜单相位验收（2026-11-16 P1 启动链/主菜单纵向窗；第 50 轮
//! boot 直达改写）：`CARGO_BIN_EXE_game_client` 子进程断言——`--map` 缺席
//! 菜单相位（boot→MainMenu→SinglePlayer→Options 纵向）的结构化行+退出码面。
//!
//! 证据（在库，零新取证）：E-0008（24 屏枚举/状态机）+第 49 轮运行期 A4
//! （boot 直达主菜单——零键盘输入先行+scr==2 首样本，Title 物理键盘门
//! 不设防；E-0126⑩ Title 事件 1→2 建模沿留）、E-0114（MM 34 case）/E-0121
//! （延迟切屏闭环 case0x19/0x16）/E-0122（SP case0 延迟写 +0x250=4）、
//! E-0064③（SP 槽21 N=2 直切回 MM）、E-0167⑥（Options ESC=Cancel 同体→
//! 延迟写 +0x180=2）、E-0029×E-0129（音频过渡编排）、E-0094 族（kbdnav）。
//! 消费面=screenmgr/evtrt 产品面（menu.rs 档头证据契约）。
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

/// 全纵向键脚本（工程演示序，非行为证据）：boot 直达 MM（第 50 轮）→SP→
/// MM→Options→MM（每条转换均有在库证据锚；见套件头注）。
const VERTICAL_SCRIPT: &str = "@0:key:09:down;@1:key:0d:down;@2:key:1b:down;@3:key:09:down;@4:key:09:down;@5:key:09:down;@6:key:0d:down;@7:key:1b:down";

#[test]
fn menu_vertical_boot_to_main_menu_and_back() {
    if !install_ready() {
        println!("SKIP game_client_menu: install root corpus missing ({CORPUS})");
        return;
    }
    let (code, out) = run_menu(&["--input-script", VERTICAL_SCRIPT]);
    assert_eq!(code, 0, "菜单相位纵向退出码 0；stdout=\n{out}");

    // boot 直达 MainMenu（第 50 轮 A4 运行期实证消费——零键盘输入先行）。
    assert!(
        out.contains("SCREEN-SWITCHED from=- to=2 path=boot-entry"),
        "boot 直达 MainMenu 缺行"
    );
    // Title 相位不设防：title-case1 过渡行不得出现（NO-DRAW screen=0 为装配
    // 期逐屏走查行，与 boot 入屏无关，不断言其缺席）。
    assert!(
        !out.contains("title-case1"),
        "boot 直达后 Title 过渡行不应出现"
    );
    // 首批四屏装配（E-0166 生效档）。
    assert!(out.contains("SCREEN-BUILT index=2 class=CMainMenu name=MainMenuFrame"));
    assert!(out.contains("SCREEN-BUILT index=3 class=COptionsMenu name=OptionsMenu"));
    assert!(out.contains("SCREEN-BUILT index=4 class=CSinglePlayerMenu name=SinglePlayerMenu"));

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

    // 终态=MainMenu（boot 直达后首屏音乐=屏 2 槽 {GlueMusic,GlueScreenLoop}；
    // 屏 0 槽 0=NoMusic 表事实由 preview_runtime_e0008_e0094 库级面锚定）。
    assert!(out.contains("SCREENSET final-current=2"));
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
    // 进程退出，menuflow 承载声明）：boot 直达 MM（第 50 轮）→Tab×6 焦点
    // ExitButton（注册序第 6 项）→Return 激活 → EXIT-REQUESTED +
    // exit-requested=true + 码 0。
    let script = "@0:key:09:down;@1:key:09:down;@2:key:09:down;@3:key:09:down;@4:key:09:down;@5:key:09:down;@6:key:0d:down";
    let (code, out) = run_menu(&["--input-script", script]);
    assert_eq!(
        code, 0,
        "退出链退出码 0；stdout=
{out}"
    );
    assert!(
        out.contains("EXIT-REQUESTED"),
        "MM case0xc 退出链结构化行（stdout=
{out}）"
    );
    assert!(out.contains("EXITED exit-requested=true"));
}

#[test]
fn menu_boot_only_lands_on_main_menu() {
    if !install_ready() {
        println!("SKIP game_client_menu: install root corpus missing ({CORPUS})");
        return;
    }
    let (code, out) = run_menu(&[]);
    assert_eq!(code, 0, "boot-only 退出码 0；stdout=\n{out}");
    // 无脚本=boot 直达 MM 停驻（第 50 轮 A4：原版零输入即处主菜单）。
    assert!(out.contains("SCREEN-SWITCHED from=- to=2 path=boot-entry"));
    assert!(out.contains("SCREENSET final-current=2"));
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
        "@0:key:31:down;@1:key:09:down;@2:key:0d:down;@3:key:09:down;@4:key:0d:down",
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
/// 结构门）+TFT 贴图；绘制面＝E-0297 增补注记六「Logo 落屏落码契约」
/// （第 73 轮消费——旧锚「帧树 rect 静态退化＝跳过」已被第 60 轮勘误作废）。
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
        out.contains("LOGO-EMIT screen=2")
            && out.contains("bounds=(-0.11209,-0.05820)..(0.11146,0.05330)"),
        "内容定尺寸后发射＋MODL 界（E-0297 事实㉕／契约 2）"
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

/// 主菜单 RealmSelect 子面初始化隐藏（E-0166 槽55 汇编×E-0177 显隐极性消费；
/// 第 68 节——用户截图「主菜单左中部『取消／确定』常驻」）：装配期
/// `MM-REALM-SELECT-HIDDEN` 结构化行＋候选表不含两钮＋原两钮面位置
/// （OK [215,383,294,406]／Cancel [35,383,114,406]）悬停不入域、点击＝无
/// 注册控件命中（原版 `RealmSelect` 构造尾 `SetAlpha(0,0)`＋槽52 隐藏）。
#[test]
fn menu_realm_select_hidden_at_build() {
    if !install_ready() {
        println!("SKIP menu_realm_select_hidden: corpus missing ({CORPUS})");
        return;
    }
    let script = "@3:move:254:394;@5:mouse:l:down:254:394;@6:mouse:l:up:254:394;@8:move:74:394;@10:mouse:l:down:74:394;@11:mouse:l:up:74:394;@13:move:400:300";
    let (code, out) = run_menu(&["--input-script", script]);
    assert_eq!(code, 0, "stdout=\n{out}");
    let line = out
        .lines()
        .find(|l| l.starts_with("MM-REALM-SELECT-HIDDEN"))
        .expect("MM-REALM-SELECT-HIDDEN 结构化行缺席（E-0166 槽55 构造尾隐藏）");
    assert!(
        line.contains("frame=RealmSelect subtree=18 changed=true"),
        "RealmSelect 子树 18 帧构造即隐藏：{line}"
    );
    assert!(
        !out.contains("MOUSE-CANDIDATES screen=2 name=RealmSelect"),
        "候选表不含 RealmSelectOKButton／RealmSelectCancelButton"
    );
    for former in [("254", "394"), ("74", "394")] {
        assert!(
            out.contains(&format!(
                "MOUSE-HIT-MISS screen=2 press=({}, {}) reason=no-registered-control-at-point",
                former.0, former.1
            )),
            "原钮面位置 ({}, {}) 点击＝无注册控件命中",
            former.0,
            former.1
        );
    }
    assert!(
        !out.contains("frame=RealmSelectOKButton")
            && !out.contains("frame=RealmSelectCancelButton"),
        "两钮不入悬停／按压域"
    );
    assert!(
        !out.contains("MOUSE-CLICK-FIRED screen=2 case=0x12")
            && !out.contains("MOUSE-CLICK-FIRED screen=2 case=0x13"),
        "case 0x12／0x13 不被坐标点击触发"
    );
}

/// 主菜单 Logo 落屏（E-0297 增补注记六「Logo 落屏落码契约」消费；第 73 节）：
/// `WarCraftIIILogo` SPRITE 帧无 Width/Height ⇒ 尺寸＝内容包围盒（MODL 界）、
/// 原点＝帧矩形左下角 ⇒ quad dst=[17.91,18.20,241.46,129.70]（结构化行取整
/// `dst=[18,18,241,130]`）；旧跳过理由 `band-basis-writer-pending` 退役。
#[test]
fn menu_logo_emitted_at_content_bounds_e0297() {
    if !install_ready() {
        println!("SKIP menu_logo_emitted_e0297: corpus missing ({CORPUS})");
        return;
    }
    let (code, out) = run_menu(&[]);
    assert_eq!(code, 0, "stdout=\n{out}");
    let line = out
        .lines()
        .find(|l| l.starts_with("LOGO-EMIT screen=2"))
        .expect("LOGO-EMIT 结构化行缺席（E-0297 契约：内容定尺寸后发射）");
    assert!(line.contains("dst=[18,18,241,130]"), "{line}");
    assert!(line.contains("WarcraftIIIFTLogo.blp"), "{line}");
    assert!(
        !out.contains("LOGO-EMIT-SKIP reason=band-basis-writer-pending"),
        "作废理由（第 60 轮勘误）仍在发射"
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
    // 屏 2：6 个可见具名文字帧全接管（MasterFont 族→dfst）。
    // 旧锚 `frames=8` 随第 68 轮 deaf582a（E-0166 槽55 SetAlpha(0,0)＋槽52 隐藏 RealmSelect
    // 18 帧子树，含 OK/Cancel 两按钮文字帧；E-0177 极性）退为 6，6/6 全数接管零退化（M13 核实修正）。
    assert!(
        out.contains("TEXT-EMIT screen=2 frames=6") && out.contains("font-hooked=6"),
        "全帧接管计数（第 68 轮隐藏 RealmSelect 后为 6/6）"
    );
    assert!(
        out.contains("font-fallback=6"),
        "接管帧在选择面仍计 DefaultFallback（名 miss 语义）——hooked 独立计数"
    );
}
