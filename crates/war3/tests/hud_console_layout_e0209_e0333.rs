//! 控制台整体布局×阵营皮肤审计套件（CONSOLE-LAYOUT-W 2026-12-21 写码窗；
//! CONSOLE-FINAL-AUDIT-W 2026-12-22 增补第五分辨率 1024×768＋区域覆盖/凹口
//! 边界断言；纯消费零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读）。
//!
//! # 权威面（验收向量=语料直读＋在档位型，非实现输出）
//!
//! - **E-0209 CAM-EV3 ⑦**（`evidence/summaries/cam-ev3-static.txt` T7）：
//!   `ConsoleUI.fdf` 生效档（War3Patch，sha16 `76a3208eef2cbfa8`）9 个
//!   Texture 面全声明（顶带 5/底带 4），锚/宽高/TexCoord 直用语料值，
//!   `AlphaMode "ALPHAKEY"` 全带；`ResourceBar.fdf`（sha16
//!   `88a62703a9a8a023`）3 图标（GoldIcon TL(0,−0.003125)/LumberIcon
//!   TL(0.0859375)/SupplyIcon TL(0.17265625)）。本套件以套件内常量重抄
//!   语料值并机械对拍发射面（语料档直读 sha 门在 `hud_console_tex_e0209`）。
//! - **E-0333 C-EV10-5**（`evidence/summaries/e0333k-hud-ev10-static.txt`
//!   S6.56 机读锚站表）：`ResourceBarFrame` 锚站 `0x6f34ac85`＝锚 2(上右)↔
//!   `CGameUI+0xb4` 锚 2(上右) 偏移 (0,0)；`UpperButtonBarFrame` 锚站
//!   `0x6f34acbd`＝**锚 0(上左)↔锚 0(上左) 偏移 (0,0)**（站序寄存器流
//!   `ecx=eax`＝S6.49 存 `[CGameUI+0x3d0]` 的同一 eax；e0333.md C-EV10-5
//!   叙事「同 2↔2」系转写偏差＝勘误候选已登记）；`CCommandBar` 锚站
//!   `0x6f34aba0`＝锚 8(下右)↔`[CGameUI+0x428]`(SimpleConsole) 锚 8(下右)
//!   偏移 (−0.007375, 0.002)。SimpleConsole `FUN_6f0bd750` 填满 CGameUI
//!   ＝屏矩形（父域帧语义同矩形）。
//! - **E-0333 增补 2026-12-17**（`evidence/summaries/hud-empty-selection-static.txt`）：
//!   空选遮盖帧 ctor `FUN_6f380f40` 站 `0x6f3811ba`＝`FUN_6f0bd830(帧, 8,
//!   0.6, 0, 1)`（bd830 参序轴名=RENDER-TAIL3-EV U-1 定谳：arg2=offsetX、
//!   arg3=offsetY）＝绝对点锚：遮盖帧槽 8(下右) 角钉 UI 点 (0.6, 0)；
//!   尺寸 `0x3e03126f/0x3e333333`=0.128×0.175；UV 原始浮点序
//!   `(0.31640625, 0, 1, 1)` 按 E-0223 纹理坐标写法＝DrawQuad
//!   `[u0,v0,u1,v1]`；皮肤键 `ConsoleInventoryCoverTexture`。
//! - **E-0333 §Q2 增补 MINIMAP-NORMBOX-EV2 §A2**：CMinimap 两锚 ctor 期
//!   声明（站钉 `0x6f34aa44..aa63`/`aa68..aaa0`）＝own 6(下左) (0.009375,
//!   0.006875)／own 2(上右) (0.14875, 0.145)——NormBox 解算单源
//!   `game_hud::minimap::normbox_supply::norm_box_from_scale`。
//! - **E-0264 消费注记 ctor 补读**：CInfoBar（`FUN_6f380f40`）相对锚通道
//!   站 `0x6f380fc4`（own 6(下左)↔rel 6(下左) 偏移 (0.309375, 0)·参序注记
//!   在 [`war3::game_hud::selection::INFO_BAR_ANCHOR_X_BITS`]）＋宽/高位型
//!   `0x3e40a3d7/0x3de9999a`＝0.188125×0.1140625；八个 Detail 索引槽帧由
//!   CInfoBar ctor 按名建齐（E-0333 增补 2026-12-17）＝Detail 子树走查宿主
//!   ＝CInfoBar 矩形。
//! - **E-0183① 皮肤链**：FDF 裸名 → `war3skins.txt` [皮肤] 节值 →
//!   `UI\Console\<皮肤>\<皮肤>UITile0N(.blp)` 变体在档检查（覆盖序
//!   E-0130 首中）。四皮肤节值语料直读（本窗 probe 台账）：
//!   ConsoleTexture01..04/ConsoleInventoryCoverTexture/UpperMenuButtonTexture
//!   五键全在四节。
//! - **UpperButtonBar.fdf**（sha16 `f185b4f4dc4d7eca`，HUD-PRESENT-EV2 C4）：
//!   框 `Width 0.34/Height 0.022`；四 SIMPLEBUTTON `Width 0.085/Height
//!   0.022`；Quests `SetPoint TOPLEFT,框,TOPLEFT,0.002,0`、Menu/Allies/Chat
//!   `SetPoint LEFT,前邻,RIGHT,0,0`（Y 链经中行模板组 {3,4,5} 求值＝
//!   E-0222② 槽表语义）。

use std::num::NonZeroUsize;
use std::path::Path;

use war3::fdf::layout::UiScale;
use war3::game_hud::minimap::normbox_supply::norm_box_from_scale;
use war3::game_hud::selection::{
    command_bar_rect, info_bar_rect, CMD_BAR_ANCHOR_X_BITS, CMD_BAR_ANCHOR_Y_BITS,
    CMD_BAR_HEIGHT_BITS, CMD_BAR_WIDTH_BITS, INFO_BAR_ANCHOR_X_BITS, INFO_BAR_HEIGHT_BITS,
    INFO_BAR_WIDTH_BITS,
};
use war3::game_hud::{HudAssetContext, HudRuntime};
use war3::game_session::{LoadPolicy, LoadSession, StartOutcome};
use war3::world_entry::WorldEntryChain;

const DOTA: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/DotA v6.83d.w3x"
);
const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// 审计矩阵：近卫（槽 1→NightElf）× 天灾（槽 7→Undead）× 五分辨率
/// （CONSOLE-FINAL-AUDIT-W 2026-12-22 增补第五分辨率 1024×768＝4:3 恒等
/// 定标档 sx=sy=1280）。
/// 节名=war3skins [皮肤] 节大小写原形（E-0183①：0x6f965ea4="NightElf"）。
const SKINS: [&str; 2] = ["NightElf", "Undead"];
const RESOLUTIONS: [(u32, u32); 5] = [
    (800, 600),
    (1024, 768),
    (1280, 720),
    (1920, 1080),
    (2560, 1440),
];

fn dota_session() -> war3::game_session::GameSession {
    let path = Path::new(DOTA);
    assert!(path.exists(), "缺基准语料 DotA v6.83d.w3x");
    match LoadSession::new(
        path,
        LoadPolicy {
            base_files: &["war3map.w3i"],
        },
    )
    .run()
    {
        StartOutcome::Started(s) => s,
        other => panic!("DotA 会话链应 Started：{other:?}"),
    }
}

fn bound_rt(skin: &str, w: u32, h: u32) -> HudRuntime {
    let session = dota_session();
    match HudRuntime::bind(
        &session,
        HudAssetContext::new(CORPUS)
            .with_resolution(w, h)
            .with_skin(skin),
    ) {
        Ok(rt) => rt,
        Err(e) => panic!("HUD 绑定失败（{skin} {w}x{h}）：{e}"),
    }
}

fn f32bits(v: u32) -> f32 {
    f32::from_bits(v)
}

/// 语料重抄：ConsoleUI.fdf 九面（File, 锚槽, 偏移, 宽, 高, UV 窗）。
/// UV=DrawQuad `[u0,v0,u1,v1]`＝FDF `TexCoord left,right,top,bottom` 经
/// E-0085 0x1da/E-0223 映射（TEXCOORD_FDF_ORDER=[0,2,1,3]）。
#[rustfmt::skip]
const CONSOLE_FACES: [(&str, u32, (f32, f32), f32, f32, [f32; 4]); 9] = [
    // File,       锚槽(BL=6/BR=8/TL=0/TR=2), 偏移(UI),        宽,     高,     [u0,v0,u1,v1]
    ("01", 0, (0.0, 0.0),           0.256, 0.032, [0.0, 0.0, 1.0, 0.125]),          // 顶带 1 TL
    ("02", 0, (0.256, 0.0),         0.087, 0.032, [0.0, 0.0, 0.33984375, 0.125]),   // 顶带 2 TL
    ("02", 2, (-0.288, 0.0),        0.053, 0.032, [0.79296875, 0.0, 1.0, 0.125]),   // 顶带 2 TR
    ("03", 2, (-0.032, 0.0),        0.256, 0.032, [0.0, 0.0, 1.0, 0.125]),          // 顶带 3 TR
    ("04", 2, (0.0, 0.0),           0.032, 0.032, [0.0, 0.0, 1.0, 0.125]),          // 顶带 4 TR
    ("01", 6, (0.0, 0.0),           0.256, 0.176, [0.0, 0.3125, 1.0, 1.0]),          // 底带 1 BL
    ("02", 6, (0.256, 0.0),         0.256, 0.15,  [0.0, 0.4140625, 1.0, 1.0]),       // 底带 2 BL
    ("03", 8, (-0.032, 0.0),        0.256, 0.176, [0.0, 0.3125, 1.0, 1.0]),          // 底带 3 BR
    ("04", 8, (0.0, 0.0),           0.032, 0.176, [0.0, 0.3125, 1.0, 1.0]),          // 底带 4 BR
];

/// 面矩形（屏像素）＝锚点 UI 偏移×分轴定标＋宽高×定标（锚槽语义：
/// `anchor_point_px`/`rect_from_point` 同式——0/6=左缘、2/8=右缘反推）。
fn console_face_dst(face: usize, w: u32, h: u32) -> [f32; 4] {
    let (_, slot, (ox, oy), fw, fh, _) = CONSOLE_FACES[face];
    let sx = w as f32 / 0.8;
    let sy = h as f32 / 0.6;
    let (x0, x1) = match slot {
        0 | 6 => (ox * sx, ox * sx + fw * sx),
        _ => (w as f32 + ox * sx - fw * sx, w as f32 + ox * sx),
    };
    let (y0, y1) = match slot {
        0 | 2 => (oy * sy, oy * sy + fh * sy),
        _ => (h as f32 + oy * sy - fh * sy, h as f32 + oy * sy),
    };
    [x0, y0, x1, y1]
}

fn close(a: f32, b: f32, tol: f32) -> bool {
    (a - b).abs() <= tol
}

fn close4(a: [f32; 4], b: [f32; 4], tol: f32) -> bool {
    a.iter().zip(b).all(|(x, y)| close(*x, y, tol))
}

/// 九面集合对拍（不依赖发射序）：dst/UV 逐面容差匹配，恰一次；同集核对
/// 带片接缝/顶带中缝。
fn assert_console_faces(rt: &mut HudRuntime, skin: &str, w: u32, h: u32) {
    let (list, stats) = rt.first_frame();
    assert!(
        stats.missing_textures.is_empty(),
        "{skin} {w}x{h}: 缺失纹理 {:?}",
        stats.missing_textures
    );
    let sx = w as f32 / 0.8;
    let sy = h as f32 / 0.6;
    let tol = 0.05 * (sx / 1000.0);
    let prefix = format!("ui\\console\\{skin}\\{skin}uitile0").to_ascii_lowercase();
    let mut faces: Vec<([f32; 4], [f32; 4])> = list
        .quads
        .iter()
        .filter(|q| {
            list.textures
                .get(q.texture as usize)
                .map(|t| t.to_ascii_lowercase().contains(&prefix))
                .unwrap_or(false)
        })
        .map(|q| (q.dst, q.uv))
        .collect();
    assert_eq!(faces.len(), 9, "{skin} {w}x{h}: 九面 quad 数");
    for (i, (_, _, _, _, _, uv)) in CONSOLE_FACES.iter().enumerate() {
        let want_dst = console_face_dst(i, w, h);
        let want_uv = *uv;
        let hit = faces
            .iter()
            .position(|(dst, uv)| close4(*dst, want_dst, tol) && close4(*uv, want_uv, tol));
        assert!(
            hit.is_some(),
            "{skin} {w}x{h}: 面[{i}] dst 期望 {want_dst:?} uv 期望 {want_uv:?}，实得 {faces:?}"
        );
        faces.remove(hit.unwrap());
    }
    assert!(faces.is_empty(), "{skin} {w}x{h}: 多出面 {faces:?}");
    // ALPHAKEY=1 随表保留（重映射去重按 (路径,flags,mode) 键——四贴图条目
    // mode 全 1）。
    for (i, tex) in list.textures.iter().enumerate() {
        if tex.to_ascii_lowercase().contains(&prefix) {
            assert_eq!(
                list.texture_modes[i], 1,
                "{skin} {w}x{h}: {tex} 须保留 ALPHAKEY=1"
            );
            assert_eq!(list.texture_flags[i], 0x11, "{skin} {w}x{h}: {tex} flags");
        }
    }
    // 拼接关系：底带四片 x 区间连续覆盖 [0, W]（片 2 顶沿 0.15sy 高于其余
    // 0.176sy＝FDF 透明凹口，世界可见面——不裁不补）。
    let mut bottom: Vec<(f32, f32)> = list
        .quads
        .iter()
        .filter(|q| close(q.dst[3], h as f32, tol))
        .filter(|q| {
            list.textures
                .get(q.texture as usize)
                .map(|t| t.to_ascii_lowercase().contains(&prefix))
                .unwrap_or(false)
        })
        .map(|q| (q.dst[0], q.dst[2]))
        .collect();
    bottom.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    let seams = [
        (0.0, 0.256 * sx),
        (0.256 * sx, 0.512 * sx),
        (0.512 * sx, 0.768 * sx),
        (0.768 * sx, 0.8 * sx),
    ];
    for ((gx0, gx1), (wx0, wx1)) in bottom.iter().zip(seams.iter()) {
        assert!(
            close(*gx0, *wx0, tol) && close(*gx1, *wx1, tol),
            "{skin} {w}x{h}: 底带接缝 {bottom:?} 期望 {seams:?}"
        );
    }
    // 顶带中缝 [0.343sx, 0.459sx]＝消息区透明缺口（FDF 顶带 2 两段间距）。
    let mut top_sorted: Vec<(f32, f32)> = list
        .quads
        .iter()
        .filter(|q| {
            close(q.dst[1], 0.0, tol)
                && close(q.dst[3], 0.032 * sy, tol)
                && list
                    .textures
                    .get(q.texture as usize)
                    .map(|t| t.to_ascii_lowercase().contains(&prefix))
                    .unwrap_or(false)
        })
        .map(|q| (q.dst[0], q.dst[2]))
        .collect();
    top_sorted.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    assert_eq!(
        top_sorted.len(),
        5,
        "{skin} {w}x{h}: 顶带五片 {top_sorted:?}"
    );
    assert!(
        close(top_sorted[1].0, 0.256 * sx, tol)
            && close(top_sorted[1].1, 0.343 * sx, tol)
            && close(top_sorted[2].0, 0.459 * sx, tol)
            && close(top_sorted[2].1, 0.512 * sx, tol),
        "{skin} {w}x{h}: 顶带中缝 {top_sorted:?}"
    );
}

#[test]
fn console_faces_both_skins_five_resolutions() {
    for skin in SKINS {
        for (w, h) in RESOLUTIONS {
            let mut rt = bound_rt(skin, w, h);
            assert_console_faces(&mut rt, skin, w, h);
        }
    }
}

#[test]
fn resourcebar_commandbar_infobar_minimap_anchors_five_resolutions() {
    for (w, h) in RESOLUTIONS {
        let mut rt = bound_rt("nightelf", w, h);
        let sx = w as f32 / 0.8;
        let sy = h as f32 / 0.6;
        let tol = 0.05 * (sx / 1000.0);
        let (list, stats) = rt.first_frame();
        assert!(
            stats.missing_textures.is_empty(),
            "{w}x{h}: {:?}",
            stats.missing_textures
        );
        // 资源栏三图标（S6.47 锚 2↔2 (0,0)＋ResourceBar.fdf 图标锚）：
        // 栏右缘=屏右缘、栏左缘=W−0.33828125sx、图标 y=0.003125sy、
        // 宽 0.01640625×sx／高 0.01640625×sy（ResourceBarIconTemplate 双轴
        // UI 单位——分轴定标下宽屏非正方形，800×600 恒等）。
        let bar_left = w as f32 - 0.33828125 * sx;
        let icon_w = 0.01640625 * sx;
        let icon_h = 0.01640625 * sy;
        let icon_y = 0.003125 * sy;
        // 三图标纹理解析值＝[Default] GoldIcon/LumberIcon/SupplyIcon 节值
        // （UI\Feedback\Resources\Resource*.blp——裸名链 E-0183①）。
        let mut icons: Vec<[f32; 4]> = list
            .quads
            .iter()
            .filter(|q| {
                list.textures
                    .get(q.texture as usize)
                    .map(|t| t.contains("Resource") && !t.contains("UITile"))
                    .unwrap_or(false)
            })
            .map(|q| q.dst)
            .collect();
        icons.sort_by(|a, b| a[0].partial_cmp(&b[0]).unwrap());
        assert_eq!(icons.len(), 3, "{w}x{h}: 三图标 {icons:?}");
        for (i, want_x) in [0.0, 0.0859375, 0.17265625].iter().enumerate() {
            let want = [
                bar_left + want_x * sx,
                icon_y,
                bar_left + want_x * sx + icon_w,
                icon_y + icon_h,
            ];
            assert!(
                close4(icons[i], want, tol),
                "{w}x{h}: 图标[{i}] {:?} 期望 {want:?}（栏左缘 {bar_left}）",
                icons[i]
            );
        }
        // 命令栏矩形（S6.56 站 0x6f34aba0 锚 8↔SimpleConsole 锚 8 (−0.007375,
        // 0.002)）：右下角钉屏右下、宽高位型、整体在底带内。engine y-up 偏移
        // 在 y-down 屏像素换算＝底锚槽 y=屏底−off_y（anchor_point_px 同式）。
        let bar = command_bar_rect(w as f32, h as f32);
        let want_bar = [
            w as f32 + f32bits(CMD_BAR_ANCHOR_X_BITS) * sx - f32bits(CMD_BAR_WIDTH_BITS) * sx,
            h as f32 - f32bits(CMD_BAR_ANCHOR_Y_BITS) * sy - f32bits(CMD_BAR_HEIGHT_BITS) * sy,
            w as f32 + f32bits(CMD_BAR_ANCHOR_X_BITS) * sx,
            h as f32 - f32bits(CMD_BAR_ANCHOR_Y_BITS) * sy,
        ];
        assert!(
            close4(bar, want_bar, tol),
            "{w}x{h}: 命令栏 {bar:?} 期望 {want_bar:?}"
        );
        assert!(
            bar[1] >= h as f32 - 0.176 * sy - tol,
            "{w}x{h}: 命令栏须在底带内 y0={}",
            bar[1]
        );
        // CInfoBar 矩形（E-0264 ctor 位型）：下左锚 (0.309375, 0)、
        // 0.188125×0.1140625；整体在底带内、左缘在中间片区（≥0.256sx）。
        let ib = info_bar_rect(w as f32, h as f32);
        let want_ib = [
            f32bits(INFO_BAR_ANCHOR_X_BITS) * sx,
            h as f32 - f32bits(INFO_BAR_HEIGHT_BITS) * sy,
            (f32bits(INFO_BAR_ANCHOR_X_BITS) + f32bits(INFO_BAR_WIDTH_BITS)) * sx,
            h as f32,
        ];
        assert!(
            close4(ib, want_ib, tol),
            "{w}x{h}: 信息栏 {ib:?} 期望 {want_ib:?}"
        );
        assert!(
            ib[0] >= 0.256 * sx - tol && ib[1] >= h as f32 - 0.176 * sy - tol,
            "{w}x{h}: 信息栏须在底带中间片区 {ib:?}"
        );
        // 小地图 NormBox（§A2 位型）：整体在底带内、右缘在片 1 内（≤0.256sx）。
        let b = norm_box_from_scale(UiScale::from_size(w as f32, h as f32));
        let top = h as f32 - b.y1;
        let bottom = h as f32 - b.y0;
        assert!(
            top >= h as f32 - 0.176 * sy - tol
                && bottom <= h as f32 + tol
                && b.x0 >= 0.0
                && b.x1 <= 0.256 * sx + tol,
            "{w}x{h}: 小地图箱 x[{},{}] y[{top},{bottom}] 须在底带片 1 内",
            b.x0,
            b.x1
        );
    }
}

#[test]
fn upper_buttons_top_left_anchor_five_resolutions() {
    // 锚站 0x6f34acbd 锚 0↔0 (0,0)＝框上左钉定（e0333k S6.56 机读站表）；
    // 四钮 [0.002sx + i·0.085sx, 0, +0.085sx, 0.022sy]（UpperButtonBar.fdf）。
    for (w, h) in RESOLUTIONS {
        let rt = bound_rt("undead", w, h);
        let sx = w as f32 / 0.8;
        let sy = h as f32 / 0.6;
        let tol = 0.05 * (sx / 1000.0);
        let bounds = rt.upper_button_bounds();
        for (i, rect) in bounds.iter().enumerate() {
            let x0 = 0.002 * sx + i as f32 * 0.085 * sx;
            let want = [x0, 0.0, x0 + 0.085 * sx, 0.022 * sy];
            let rect = rect.unwrap_or_else(|| panic!("{w}x{h}: 按钮[{i}] 未解矩形"));
            assert!(
                close4(rect, want, tol),
                "{w}x{h}: 按钮[{i}] {rect:?} 期望 {want:?}"
            );
        }
    }
}

/// 面矩形与条带矩形相交判定（含容差；正面积才相交——贴边不算）。
fn rects_overlap(a: [f32; 4], b: [f32; 4], tol: f32) -> bool {
    a[0] < b[2] - tol && b[0] < a[2] - tol && a[1] < b[3] - tol && b[1] < a[3] - tol
}

/// 区域覆盖与凹口边界（CONSOLE-FINAL-AUDIT-W 2026-12-22；E-0209 CAM-EV3 ⑦
/// 语料值＋E-0333 位型单源，五分辨率）：
/// ① 底带中间片凹口条 `[0.256sx,0.512sx]×[H−0.176sy,H−0.15sy]`＝FDF 底带
///    片 2（高 0.15sy）与其余片（0.176sy）的透明差条——**零控制台面 quad
///    与其相交**（世界可见面＝场景穿透的有意区，禁裁禁补）；
/// ② 各内容区域边界：CInfoBar⊂中间片、肖像双条⊂底带（x 跨片 1/2 边界＝
///    D1 位型事实，只断底带）、命令栏⊂右片（tile03∪04）、NormBox⊂片 1、
///    空选遮盖⊂底带、顶钮带⊂顶带连续段（≤0.343sx）。
#[test]
fn console_region_coverage_and_boundaries_five_resolutions() {
    use war3::game_hud::selection_info::portrait_bar_rects_for;
    for (w, h) in RESOLUTIONS {
        let sx = w as f32 / 0.8;
        let sy = h as f32 / 0.6;
        let tol = 0.05 * (sx / 1000.0);
        let wf = w as f32;
        let hf = h as f32;
        let band_top = hf - 0.176 * sy;
        // 节名=war3skins 原形大小写（E-0183①：0x6f965ea4="NightElf"；
        // skin_domains 域表键=节名原形——小写实参回落 [Default]＝Human 贴图，
        // R649 既有套件先例同口径）。
        let mut rt = bound_rt("NightElf", w, h);
        let (list, stats) = rt.first_frame();
        assert!(
            stats.missing_textures.is_empty(),
            "{w}x{h}: {:?}",
            stats.missing_textures
        );
        let prefix = "ui\\console\\NightElf\\NightElfUITile0".to_ascii_lowercase();
        let face_rects: Vec<[f32; 4]> = list
            .quads
            .iter()
            .filter(|q| {
                list.textures
                    .get(q.texture as usize)
                    .map(|t| t.to_ascii_lowercase().contains(&prefix))
                    .unwrap_or(false)
            })
            .map(|q| q.dst)
            .collect();
        assert_eq!(face_rects.len(), 9, "{w}x{h}: 九面在场");
        // ① 凹口条＝零面相交（面 1/3/4 x 区间在条外；面 2 顶沿=条底沿）。
        let notch = [0.256 * sx, band_top, 0.512 * sx, hf - 0.15 * sy];
        for (i, r) in face_rects.iter().enumerate() {
            assert!(
                !rects_overlap(*r, notch, tol),
                "{w}x{h}: 面[{i}] {:?} 侵入底带凹口条 {notch:?}",
                r
            );
        }
        // 凹口条两侧面（片 1 右缘/片 3 左缘）恰贴条界（接缝零缝零叠）。
        let left_piece = face_rects
            .iter()
            .find(|r| close(r[2], 0.256 * sx, tol) && close(r[3], hf, tol))
            .unwrap_or_else(|| panic!("{w}x{h}: 底带片 1 缺席 {face_rects:?}"));
        let right_piece = face_rects
            .iter()
            .find(|r| close(r[0], 0.512 * sx, tol) && close(r[3], hf, tol))
            .unwrap_or_else(|| panic!("{w}x{h}: 底带片 3 缺席 {face_rects:?}"));
        assert!(
            close(left_piece[1], band_top, tol) && close(left_piece[2], 0.256 * sx, tol),
            "{w}x{h}: 片 1 {:?}",
            left_piece
        );
        assert!(
            close(right_piece[0], 0.512 * sx, tol) && close(right_piece[1], band_top, tol),
            "{w}x{h}: 片 3 {:?}",
            right_piece
        );
        // ② CInfoBar ⊂ 中间片 [0.256sx,0.512sx]×band。
        let ib = info_bar_rect(wf, hf);
        assert!(
            ib[0] >= 0.256 * sx - tol
                && ib[2] <= 0.512 * sx + tol
                && ib[1] >= band_top - tol
                && ib[3] <= hf + tol,
            "{w}x{h}: 信息栏 {ib:?} ⊄ 中间片"
        );
        // ② 肖像双条 ⊂ 底带（D1 位型：x 0.214375sx 起＝跨片 1/2 边界是
        //    位型事实，只断底带包容）。
        for (i, r) in portrait_bar_rects_for(wf, hf).iter().enumerate() {
            assert!(
                r[0] >= -tol && r[2] <= wf + tol && r[1] >= band_top - tol && r[3] <= hf + tol,
                "{w}x{h}: 肖像条[{i}] {r:?} ⊄ 底带"
            );
        }
        // ② 命令栏 ⊂ 右片 [0.512sx, W]×band。
        let bar = command_bar_rect(wf, hf);
        assert!(
            bar[0] >= 0.512 * sx - tol
                && bar[2] <= wf + tol
                && bar[1] >= band_top - tol
                && bar[3] <= hf + tol,
            "{w}x{h}: 命令栏 {bar:?} ⊄ 右片"
        );
        // ② NormBox ⊂ 片 1 [0, 0.256sx]×band。
        let b = norm_box_from_scale(UiScale::from_size(wf, hf));
        let nb = [b.x0, hf - b.y1, b.x1, hf - b.y0];
        assert!(
            nb[0] >= -tol && nb[2] <= 0.256 * sx + tol && nb[1] >= band_top - tol,
            "{w}x{h}: NormBox {nb:?} ⊄ 片 1"
        );
        // ② 空选遮盖 ⊂ 底带（bd830 槽 8 (0.6,0)·0.128×0.175）。
        let cover = [(0.6 - 0.128) * sx, hf - 0.175 * sy, 0.6 * sx, hf];
        assert!(
            cover[0] >= -tol && cover[2] <= wf + tol && cover[1] >= band_top - tol,
            "{w}x{h}: 遮盖 {cover:?} ⊄ 底带"
        );
        // ② 顶钮带 ⊂ 顶带连续段 [0, 0.343sx]×[0, 0.032sy]。
        let bounds = rt.upper_button_bounds();
        for (i, rect) in bounds.iter().enumerate() {
            let rect = rect.unwrap_or_else(|| panic!("{w}x{h}: 按钮[{i}] 未解矩形"));
            assert!(
                rect[2] <= 0.343 * sx + tol && rect[3] <= 0.032 * sy + tol,
                "{w}x{h}: 按钮[{i}] {rect:?} ⊄ 顶带连续段"
            );
        }
    }
}

#[test]
fn inventory_cover_empty_selection_both_skins() {
    // 空选遮盖（E-0333 增补 2026-12-17）：bd830 槽 8 绝对点锚 (0.6, 0)＋
    // 0.128×0.175＋UV (0.31640625,0,1,1)＋BLEND 模式 2；发射序在控制台九面
    // 之后（画层=遮盖盖片面之上）。
    for skin in SKINS {
        let session = dota_session();
        let chain = WorldEntryChain::new(session, NonZeroUsize::new(2).unwrap(), 1);
        let base = chain.world_state();
        assert!(
            base.hud.phase.is_in_game(),
            "装载态=对局内相位（WaitWorld 口径）"
        );
        let mut rt = bound_rt(skin, 800, 600);
        rt.apply_world(&base, None);
        let (list, stats) = rt.first_frame();
        assert!(
            stats.missing_textures.is_empty(),
            "{skin}: {:?}",
            stats.missing_textures
        );
        let cover_idx = list
            .textures
            .iter()
            .position(|t| {
                t.to_ascii_lowercase().ends_with(
                    format!("{skin}uitile-inventorycover.blp")
                        .to_ascii_lowercase()
                        .as_str(),
                )
            })
            .unwrap_or_else(|| panic!("{skin}: 遮盖纹理不在表 {:?}", list.textures));
        assert_eq!(list.texture_modes[cover_idx], 2, "{skin}: 遮盖 BLEND=2");
        let quads: Vec<_> = list
            .quads
            .iter()
            .filter(|q| q.texture as usize == cover_idx)
            .collect();
        assert_eq!(quads.len(), 1, "{skin}: 恰一遮盖 quad");
        let q = quads[0];
        let want = [0.472 * 1000.0, 600.0 - 0.175 * 1000.0, 0.6 * 1000.0, 600.0];
        assert!(
            close4(q.dst, want, 0.05),
            "{skin}: 遮盖 {:?} 期望 {want:?}",
            q.dst
        );
        assert!(
            close4(q.uv, [0.31640625, 0.0, 1.0, 1.0], 1e-6),
            "{skin}: 遮盖 UV {:?}",
            q.uv
        );
        // 发射序：遮盖 quad 下标晚于全部九面（盖片之上）。
        let prefix = format!("ui\\console\\{skin}\\{skin}uitile0").to_ascii_lowercase();
        let last_face = list
            .quads
            .iter()
            .rposition(|q| {
                list.textures
                    .get(q.texture as usize)
                    .map(|t| t.to_ascii_lowercase().contains(&prefix))
                    .unwrap_or(false)
            })
            .unwrap();
        let cover_pos = list
            .quads
            .iter()
            .position(|q| q.texture as usize == cover_idx)
            .unwrap();
        assert!(
            cover_pos > last_face,
            "{skin}: 遮盖（{cover_pos}）须在九面（末 {last_face}）之上"
        );
    }
}

#[test]
fn info_bar_constants_and_detail_emission_host() {
    // CInfoBar 位型单源（E-0264 ctor 补读）＋Detail 发射宿主换线后的结构面：
    // 选中普通单位→详情帧在发射集（宿主=信息栏矩形；Detail 树零纹理面=
    // 结构事实，quad 零增量归因沿 hud_console_tex_e0209 口径）。
    assert_eq!(INFO_BAR_ANCHOR_X_BITS, 0x3e9e_6666);
    assert_eq!(INFO_BAR_WIDTH_BITS, 0x3e40_a3d7);
    assert_eq!(INFO_BAR_HEIGHT_BITS, 0x3de9_999a);
    let ib = info_bar_rect(800.0, 600.0);
    let want = [309.375, 600.0 - 114.0625, 309.375 + 188.125, 600.0];
    assert!(close4(ib, want, 0.01), "信息栏 {ib:?} 期望 {want:?}");
    // 宽屏代数（分轴定标）。
    let ib_w = info_bar_rect(1920.0, 1080.0);
    let sx = 1920.0 / 0.8;
    let sy = 1080.0 / 0.6;
    let want_w = [
        0.309375 * sx,
        1080.0 - 0.1140625 * sy,
        (0.309375 + 0.188125) * sx,
        1080.0,
    ];
    assert!(
        close4(ib_w, want_w, 0.05),
        "信息栏宽屏 {ib_w:?} 期望 {want_w:?}"
    );

    // Detail 发射宿主换线后：空选＝遮盖发射、详情缺席；选中脚本单位＝详情
    // 帧入发射集（几何面沿用 selection 套件既有行为向量，本测只钉发射集
    // 成员与 quad 结构增量）。
    let session = dota_session();
    let chain = WorldEntryChain::new(session, NonZeroUsize::new(2).unwrap(), 1);
    let base = chain.world_state();
    let mut rt = bound_rt("nightelf", 800, 600);
    rt.apply_world(&base, None);
    let (_, stats_empty) = rt.first_frame();
    assert!(
        !stats_empty
            .emission
            .iter()
            .any(|n| *n == "SimpleInfoPanelUnitDetail"),
        "空选：详情帧缺席"
    );
    // 选中显式脚本单位（hud_selection_state_e0333 同款显式快照）。
    use war3::world_entities::EntityId;
    use war3::world_state::ScriptUnitFace;
    let entity = EntityId::new(7);
    let mut snap = base.clone();
    snap.selection = vec![entity];
    snap.selection_from_script = true;
    snap.script_units = war3::world_state::ScriptUnitsFace {
        units: vec![ScriptUnitFace {
            entity,
            handle: 1,
            obj_id: *b"hfoo",
            owner: 0,
            team_color: None,
            x: 100.0,
            y: 200.0,
            face: 0.0,
        }]
        .into_boxed_slice(),
        ledger: 2,
    };
    rt.apply_world(&snap, None);
    let (list_sel, stats_sel) = rt.first_frame();
    assert!(
        stats_sel
            .emission
            .iter()
            .any(|n| *n == "SimpleInfoPanelUnitDetail"),
        "选中：详情帧入发射集 {:?}",
        stats_sel.emission
    );
    // 详情树零纹理面＝选中态 quad 数=空选 quad 数−遮盖 1（结构事实）。
    let cover_in_empty = stats_empty.quads;
    assert_eq!(
        list_sel.quads.len(),
        cover_in_empty - 1,
        "详情树零纹理面：选中态 quad 数=空选−遮盖"
    );
}
