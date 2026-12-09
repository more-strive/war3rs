//! E-0313 增补（FXENV-EV3）落码契约 **E13** 验收套件——贴花复用表 `[coll+0x14]` 四链
//! （2026-12-09 FHDECAL-W 对局线纯消费写码窗，对局台账 R213；零 REA job、零新 E-ID、
//! 零 War3.exe 启动/attach、零运行期探针、零视觉判读）。
//!
//! 权威面：`docs/evidence/e0313.md`「增补（FXENV-EV3）」D 节＋F 节契约表 E13 行——
//! ① create LIFO 尾弹／② 装填失败回推返 −1／③ destroy 无条件压尾／④ 完结压下标；
//! ④ 遍历方向的权威＝E-0300 增补十五 §A.1＋增补十六 C8（`FUN_6f7426d0` 计数逆序）。
//!
//! 验收向量（「期望值绝不取自本实现输出」）：
//! - **站钉**＝`evidence/summaries/e0313c-fxenv-ev3-static.txt` §1 五函数首指令字节门
//!   ＋ §7 八行（逐行机械解析，对 Game.dll 字节；LF 归一 sha256 身份钉）；
//! - **行为向量**＝`evidence/summaries/e0313-fx-env-emu.txt` D2（真字节执行台 90/90；
//!   探针 `evidence/parsers/probe_e0313_fx_env_emu.py::section_d_ubr` 的
//!   d2_create_fail／d2_slot_reuse_no_cap／d2_destroy_alias 三检输入与读数）；
//! - **逆序遍历**＝`evidence/summaries/e0300-splat-host-ev-static.txt` C8 行文字＋
//!   `FUN_6f7426d0` 环站字节（静态源；在库无「同帧多条完结」的 emu 向量）。
//!
//! 语料门：`testdata/…/Game.dll` 缺席时站钉段 skip-with-reason（不静默绿）；行为向量段
//! 不依赖语料。消费窗零 REA job。

#![allow(dead_code)]

mod common;

use std::path::Path;

use war3::jass::slot_kind;
use war3::script_runtime::stream_vm::{NativeBridge, Slot};
use war3::script_runtime::tick_exec::TickExecCore;
use war3::world_runtime::fx_env::image_splat::{
    ImageRecord, ImageSplatManager, UberSplatDataRow, UbersplatRecord, IMG_FLAG_DIRTY,
    IMG_FLAG_OCCUPIED, IMG_FLAG_VISIBLE,
};
use war3::world_runtime::fx_env::pack_argb_bytes;

const EVIDENCE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../evidence");
const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

const STATIC_SUMMARY: &str = "summaries/e0313c-fxenv-ev3-static.txt";
/// EV3 静态摘要 76/76（详情档增补头注登记值）。
const STATIC_SHA_LF: &str = "283b08dbadb8a28295f579e3cbd4b87518e784179f5bf9b038d22cbe76a42d38";
const EMU_SUMMARY: &str = "summaries/e0313-fx-env-emu.txt";
/// 原班执行台摘要 90/90（详情档取证件登记值）。
const EMU_SHA_LF: &str = "1483ba5a8c2e05aa883f151534a1256e58c7f417b6445ef817652ab574a5aa1b";
const HOST_SUMMARY: &str = "summaries/e0300-splat-host-ev-static.txt";
/// E-0300 增补十六 SPLAT-HOST-EV 静态摘要 67/67（登记值）。
const HOST_SHA_LF: &str = "b1b8ca3e96b0161c94697f6d2f68a063a7f5e8acc8cd742275401f8f2f281a86";
/// 基准目标 `Game.dll`。
const GAME_DLL_SHA: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn sha256_lf(b: &[u8]) -> String {
    let mut lf = b.to_vec();
    lf.retain(|&c| c != b'\r');
    hex(&common::sha256(&lf))
}

fn read_evidence(rel: &str) -> Vec<u8> {
    let p = Path::new(EVIDENCE).join(rel);
    match std::fs::read(&p) {
        Ok(b) => b,
        Err(e) => panic!("证据件缺失（不静默绿）：{} — {}", p.display(), e),
    }
}

fn lines_lf(b: &[u8]) -> Vec<String> {
    String::from_utf8_lossy(b)
        .lines()
        .map(|l| l.to_string())
        .collect()
}

/// 取含 `needle` 的首行（缺失即 panic＝钉不静默）。
fn line_with<'a>(lines: &'a [String], needle: &str) -> &'a str {
    lines
        .iter()
        .find(|l| l.contains(needle))
        .map(|l| l.as_str())
        .unwrap_or_else(|| panic!("摘要钉行缺失：{needle}"))
}

fn game_dll() -> Option<Vec<u8>> {
    let path = Path::new(INSTALL).join("Game.dll");
    if !path.exists() {
        eprintln!("skip-with-reason: corpus missing: {}", path.display());
        return None;
    }
    let data = std::fs::read(&path).expect("读 Game.dll");
    assert_eq!(
        hex(&common::sha256(&data)),
        GAME_DLL_SHA,
        "Game.dll sha256 ≠ 基线"
    );
    Some(data)
}

fn va_bytes<'a>(img: &'a war3::pe::PeImage<'a>, va: u32, n: usize) -> &'a [u8] {
    let rva = img
        .va_to_rva(va)
        .unwrap_or_else(|| panic!("VA {va:#010x} 不在镜像"));
    img.read(rva, n)
        .unwrap_or_else(|| panic!("读 {va:#010x} 失败"))
}

// ── 场景合成（探针 section_d_ubr 的 SLK 行与失败集同参） ──

/// `slk_row(name, scale, birth, pause, decay)`：Dir=Textures、file 缺省 `name.blp`。
fn row(name: &str, file: &str, scale: f32, birth: f32, pause: f32, decay: f32) -> UberSplatDataRow {
    UberSplatDataRow {
        name: name.into(),
        comment: String::new(),
        dir: "Textures".into(),
        file: file.into(),
        texture_path: format!("Textures\\{file}"),
        scale,
        birth_time: birth,
        pause_time: pause,
        decay: decay,
        blend_mode: 0,
        start_color: 0,
        middle_color: 0,
        end_color: 0,
        sound: String::new(),
    }
}

/// D2 三行＋纹理失败集（`SSSS`／`FRAC`／`BADX`=file "bad"；`NOPE` 无行）。
fn d2_scene() -> ImageSplatManager {
    let mut mgr = ImageSplatManager::new();
    mgr.ubersplat_table
        .insert_row(row("SSSS", "SSSS.blp", 1.0, 0.5, 60.0, 2.25));
    mgr.ubersplat_table
        .insert_row(row("FRAC", "FRAC.blp", 3.0, 0.3, 1.7, 0.0));
    mgr.ubersplat_table
        .insert_row(row("BADX", "bad", 1.0, 0.5, 60.0, 2.25));
    mgr.fail_textures.insert("Textures\\bad".to_string());
    mgr
}

/// 探针 `create(0, 0, name, rgba, fp, nb)` 的缺省旗形。
fn create(mgr: &mut ImageSplatManager, name: &str, rgba: [i32; 4]) -> i32 {
    mgr.create_ubersplat(
        0.0, 0.0, name, rgba[0], rgba[1], rgba[2], rgba[3], false, false,
    )
}

/// D2 前段 h0..h4（探针 `create` 五次：SSSS 基准／FRAC 越界色／SSSS 三组标志）。
fn d2_create_h0_h4(mgr: &mut ImageSplatManager) {
    let c = [10, 20, 30, 40];
    let h = [
        mgr.create_ubersplat(100.0, 200.0, "SSSS", c[0], c[1], c[2], c[3], false, false),
        mgr.create_ubersplat(-7.25, 8.5, "FRAC", 0x1FF, 2, 3, 4, false, false),
        mgr.create_ubersplat(0.0, 0.0, "SSSS", c[0], c[1], c[2], c[3], true, false),
        mgr.create_ubersplat(0.0, 0.0, "SSSS", c[0], c[1], c[2], c[3], false, true),
        mgr.create_ubersplat(0.0, 0.0, "SSSS", c[0], c[1], c[2], c[3], true, true),
    ];
    assert_eq!(h, [0, 1, 2, 3, 4], "D2 空表路径连建句柄 0..4");
}

/// 合成一条有效贴花记录（推进核 `FUN_6f73ec80` 的输入面；色差无关本套件）。
fn rec(
    image_slot: i32,
    phase: u32,
    elapsed: i32,
    birth: i32,
    paused: i32,
    total: i32,
    hold: bool,
) -> UbersplatRecord {
    UbersplatRecord {
        phase_start_tick: elapsed,
        total_ticks: total,
        delta1_argb: [0; 4],
        delta2_argb: [0; 4],
        image_slot,
        start_color: 0xFFFF_0000,
        current_color: 0xFFFF_0000,
        end_color: 0x0000_00FF,
        birth_ticks: birth,
        paused_ticks: paused,
        decay_ticks: total - birth - paused,
        paused_flag_48: hold,
        phase_4c: phase,
    }
}

/// 合成一枚已占用的内建图像槽（type 4）。
fn img(path: &str) -> ImageRecord {
    ImageRecord {
        image_type: 4,
        flags: IMG_FLAG_OCCUPIED | IMG_FLAG_VISIBLE | IMG_FLAG_DIRTY,
        const_height: 0.0,
        pos: [0.0; 3],
        origin_xy: [0.0; 2],
        size_xy: [2.0; 2],
        subdiv_xy: [1; 2],
        color: 0xFFFF_FFFF,
        texture_path: Some(path.to_string()),
    }
}

fn slot_i(v: i32) -> Slot {
    Slot {
        kind: slot_kind::INTEGER,
        value: v,
    }
}

fn slot_r(v: f32) -> Slot {
    Slot {
        kind: slot_kind::REAL,
        value: v.to_bits() as i32,
    }
}

fn slot_b(v: bool) -> Slot {
    Slot {
        kind: slot_kind::BOOLEAN,
        value: i32::from(v),
    }
}

fn slot_h(v: i32) -> Slot {
    Slot {
        kind: slot_kind::HANDLE,
        value: v,
    }
}

fn slot_s(v: i32) -> Slot {
    Slot {
        kind: slot_kind::STRING,
        value: v,
    }
}

fn repo_root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// JASS 桥调用取句柄/整型返回值。
fn native(core: &mut TickExecCore, name: &str, args: &[Slot]) -> i32 {
    core.try_call(name, args)
        .unwrap_or_else(|e| panic!("{name}: {e:?}"))
        .value
}

/// 探针 `create(0, 0, name, rgba, 0, 0)` 的 native 形（字面量下标 s）。
fn create_native(core: &mut TickExecCore, s: i32) -> i32 {
    native(
        core,
        "CreateUbersplat",
        &[
            slot_r(100.0),
            slot_r(200.0),
            slot_s(s),
            slot_i(10),
            slot_i(20),
            slot_i(30),
            slot_i(40),
            slot_b(false),
            slot_b(false),
        ],
    )
}

// ══════════════════════════ 验收来源身份 ══════════════════════════

/// 三摘要 LF 归一 sha256 身份钉＋尾行计数＋D2／C8 钉行在档（行为向量来源）。
#[test]
fn e13_evidence_identity() {
    let st = read_evidence(STATIC_SUMMARY);
    assert_eq!(
        sha256_lf(&st),
        STATIC_SHA_LF,
        "EV3 静态摘要（详情档增补头注）"
    );
    let emu = read_evidence(EMU_SUMMARY);
    assert_eq!(
        sha256_lf(&emu),
        EMU_SHA_LF,
        "原班执行台摘要（详情档取证件）"
    );
    let host = read_evidence(HOST_SUMMARY);
    assert_eq!(
        sha256_lf(&host),
        HOST_SHA_LF,
        "E-0300 增补十六 SPLAT-HOST-EV 摘要"
    );

    let st = lines_lf(&st);
    assert!(
        st.iter().any(|l| l.trim() == "checks: 76 / 76"),
        "EV3 静态 76/76 尾行"
    );
    let emu = lines_lf(&emu);
    assert!(
        emu.iter().any(|l| l.trim() == "checks: 90 / 90"),
        "原班执行台 90/90 尾行"
    );
    // D2 头行：全链 CreateUbersplat→…→槽分配→装填→内建图像
    assert!(line_with(&emu, "## D2 地面贴花 7 native")
        .contains("FUN_6f713ca0→FUN_6f7290b0→FUN_6f713250"));
    // ① 弹末元素（LIFO）＋无固定上限
    let l = line_with(&emu, "槽分配 FUN_6f713ca0：空闲表");
    assert!(
        l.contains("非空则弹末元素（LIFO）") && l.contains("本例连建到句柄 135）=True"),
        "{l}"
    );
    // ② 纹理装载失败回收入空闲表＋SLK 无此行不建槽
    let l = line_with(&emu, "纹理装载失败 → 图像槽创建返 −1 → 贴花槽回收入空闲表");
    assert!(
        l.contains("槽号 5 被下一次创建复用") && l.contains("不建槽=True"),
        "{l}"
    );
    // ③ h≥计数忽略＋压入空闲表
    let l = line_with(&emu, "DestroyUbersplat(h)→FUN_6f736910");
    assert!(
        l.contains("h≥计数（含 −1）→ 忽略") && l.contains("并把 h 压入空闲表=True"),
        "{l}"
    );
    // ③ 双销别名怪癖
    let l = line_with(&emu, "同句柄连销两次");
    assert!(
        l.contains(
            "空闲表出现重复 135 → 之后两次 CreateUbersplat 得到同一句柄（别名同一记录）=True"
        ),
        "{l}"
    );
    let host = lines_lf(&host);
    assert!(
        host.iter().any(|l| l.trim() == "-- PASS=67 FAIL=0"),
        "SPLAT-HOST-EV 67/67 尾行"
    );
}

// ════════════════ E13 字节站对拍（static §1 五函数门＋§7 八行） ════════════════

/// 四链字节站：详情档 D 节四站段地址在档＋static §1 五函数首指令字节门＋§7 八行逐行
/// 机械解析对 Game.dll 基线字节（两处 `e8` 另核 call 目标＝入口链）。
#[test]
fn e13_station_pins_static_s1_s7() {
    // 契约行与 D 节站段（详情档原文）
    let doc = lines_lf(&std::fs::read(repo_root().join("docs/evidence/e0313.md")).unwrap());
    let row = line_with(&doc, "| **E13** |");
    assert!(
        row.contains("create LIFO 尾弹／装填失败回推返 −1／destroy 无条件压尾／完结压下标")
            && row.contains("static §7"),
        "{row}"
    );
    let d0 = doc
        .iter()
        .position(|l| l.starts_with("### D. Q4 贴花完结记录复用表四链"))
        .expect("D 节标题在档");
    let d1 = doc
        .iter()
        .position(|l| l.starts_with("### E. Q5 差报方向字节定谳"))
        .expect("E 节标题在档");
    let d_body = doc[d0..d1].concat();
    for needle in [
        "存槽号非指针",
        "0x6f713d30..7c",
        "0x6f713ddc..e1d",
        "0x6f73695d..6d",
        "0x6f74275a..69",
    ] {
        assert!(d_body.contains(needle), "D 节站段缺失：{needle}");
    }

    // §1 五函数首指令字节门（机械解析）
    let st = lines_lf(&read_evidence(STATIC_SUMMARY));
    let mut pins: Vec<(u32, String, String)> = Vec::new();
    for name in [
        "FUN_6f713ca0",
        "FUN_6f736910",
        "FUN_6f7426d0",
        "FUN_6f76d800",
        "FUN_6f76f020",
    ] {
        let l = line_with(&st, &format!("  {name} 0x"));
        let mut it = l.split_whitespace();
        assert_eq!(it.next(), Some(name), "{l}");
        let va = u32::from_str_radix(it.next().unwrap().trim_start_matches("0x"), 16).unwrap();
        let head = it.next().unwrap().trim_start_matches("head=").to_string();
        pins.push((va, head, name.to_string()));
    }

    // §7 八行（机械解析：`[0xVA] = HEX  # 注`）
    let i7 = st
        .iter()
        .position(|l| l.starts_with("## §7 "))
        .expect("§7 标题在档");
    let mut s7: Vec<(u32, String, String)> = Vec::new();
    for l in &st[i7 + 1..] {
        let t = l.trim();
        if t.is_empty() || t.starts_with("checks:") {
            break;
        }
        let (a, rest) = t.trim_start_matches('[').split_once("] = ").unwrap();
        let (bx, note) = rest.split_once('#').unwrap();
        s7.push((
            u32::from_str_radix(a.trim_start_matches("0x"), 16).unwrap(),
            bx.trim().to_string(),
            note.trim().to_string(),
        ));
    }
    assert_eq!(s7.len(), 8, "§7 八行");
    // 四链各站地址＝D 节站段内点（① 0x6f713d30..7c／② 0x6f713ddc..e1d／
    // ③ 0x6f73695d..6d／④ 0x6f74275a..69）
    let vas: Vec<u32> = s7.iter().map(|p| p.0).collect();
    assert!(vas.contains(&0x6f713d37) && vas.contains(&0x6f713e1d));
    assert!(vas.contains(&0x6f73691a) && vas.contains(&0x6f73696d));
    assert!(vas.contains(&0x6f742769));
    assert!((0x6f713d30..=0x6f713d7c).contains(&0x6f713d37));
    assert!((0x6f713ddc..=0x6f713e1d).contains(&0x6f713e1d));
    assert!((0x6f73695d..=0x6f73696d).contains(&0x6f73696d));
    assert!((0x6f74275a..=0x6f742769).contains(&0x6f742769));

    // Game.dll 基线字节（语料门：缺席 skip-with-reason）
    let Some(data) = game_dll() else {
        return;
    };
    let im = war3::pe::PeImage::parse(&data).expect("Game.dll PE 解析");
    assert_eq!(im.image_base(), 0x6f00_0000, "Game.dll 映像基址");
    for (va, want, name) in &pins {
        assert_eq!(
            hex(va_bytes(&im, *va, want.len() / 2)),
            *want,
            "§1 {name} 首指令字节门 @{va:#x}"
        );
    }
    for (va, bx, note) in &s7 {
        let got = va_bytes(&im, *va, bx.len() / 2);
        assert_eq!(hex(got), *bx, "§7 [{va:#x}] {note}");
        if bx == "e8" {
            // 入口链：CreateUbersplat 核尾 call FUN_6f713ca0／DestroyUbersplat 核尾 call FUN_6f736910
            let full = va_bytes(&im, *va, 5);
            let rel = i32::from_le_bytes([full[1], full[2], full[3], full[4]]);
            let target = (*va as i64 + 5 + rel as i64) as u32;
            let want = if note.contains("FUN_6f713ca0") {
                0x6f71_3ca0
            } else if note.contains("FUN_6f736910") {
                0x6f73_6910
            } else {
                panic!("未知 e8 注：{note}")
            };
            assert_eq!(target, want, "入口链 call 目标 [{va:#x}] {note}");
        }
    }
}

// ════════════════ ① create LIFO 尾弹（V-E13-1／V-E13-2） ════════════════

/// 空表路径＝新槽 `idx=[coll+8]++`；复用表非空＝尾弹（最近释放槽最先复用）。
#[test]
fn e13_c1_create_lifo_tail_pop() {
    let mut mgr = ImageSplatManager::new();
    mgr.ubersplat_table
        .insert_row(row("T", "t.blp", 1.0, 0.5, 60.0, 2.25));

    // V-E13-1：新管理器连建 4（D2「否则追加新记录」）
    let hs: Vec<i32> = (0..4)
        .map(|_| create(&mut mgr, "T", [1, 2, 3, 4]))
        .collect();
    assert_eq!(hs, vec![0, 1, 2, 3], "空表路径句柄＝槽号 0..3");
    assert!(mgr.ubersplat_free.is_empty(), "复用表空");
    assert_eq!(mgr.ubersplats.len(), 4, "[coll+8] 计数 4");

    // V-E13-2：销 0、2、1 → free=[0,2,1]；连建尾弹 1、2、0；再建落新槽 4
    mgr.destroy_ubersplat(0);
    mgr.destroy_ubersplat(2);
    mgr.destroy_ubersplat(1);
    assert_eq!(mgr.ubersplat_free, vec![0, 2, 1], "destroy 尾压序");
    let popped: Vec<i32> = (0..3)
        .map(|_| create(&mut mgr, "T", [1, 2, 3, 4]))
        .collect();
    assert_eq!(popped, vec![1, 2, 0], "LIFO 尾弹（最近释放槽 1 最先复用）");
    assert!(mgr.ubersplat_free.is_empty());
    assert_eq!(create(&mut mgr, "T", [9, 9, 9, 9]), 4, "表空后再建＝新槽 4");
    assert_eq!(mgr.ubersplats.len(), 5);

    // 推演向量（D1 首空扫描＋D2 内建图像创建的合成，无直接 emu 读数）：三次 destroy 释放的
    // 图像槽 0/2/1 的占用位已清，重装时内建图像按「首个占用位为 0 的槽」依次取 0、1、2。
    for (h, image) in [(1, 0), (2, 1), (0, 2), (3, 3), (4, 4)] {
        assert_eq!(
            mgr.ubersplat(h).unwrap().image_slot,
            image,
            "重装槽 {h} 的内建图像槽"
        );
    }
    // 被弹槽重装后记录＝新一次装填（D2 别名向量同形：第二次装填的颜色覆写记录）
    assert_eq!(
        mgr.ubersplat(1).unwrap().start_color,
        pack_argb_bytes(1, 2, 3, 4)
    );
    assert_eq!(
        mgr.ubersplat(4).unwrap().start_color,
        pack_argb_bytes(9, 9, 9, 9)
    );
}

// ════════════════ ② 装填失败回推返 −1（V-E13-3＝D2 d2_create_fail／slot_reuse(a)） ════════════════

/// D2 h5/h6：BADX（纹理装载失败）→ −1 且槽 5 回推表尾；NOPE（SLK 无此行）→ −1 不触表。
fn d2_fail_pair(mgr: &mut ImageSplatManager) -> (i32, i32) {
    let h5 = create(mgr, "BADX", [1, 1, 1, 1]);
    let h6 = create(mgr, "NOPE", [1, 1, 1, 1]);
    (h5, h6)
}

#[test]
fn e13_c2_fill_fail_pushback_returns_neg1() {
    let mut mgr = d2_scene();
    d2_create_h0_h4(&mut mgr);
    let loads = mgr.tex_load_log.len();

    // V-E13-3a：纹理装载失败 → 装填返 0 → 槽号回推表尾 → or eax,-1
    let h5 = create(&mut mgr, "BADX", [1, 1, 1, 1]);
    assert_eq!(h5, -1, "d2_create_fail(e)：返 −1");
    assert_eq!(
        mgr.ubersplat(5).unwrap().image_slot,
        -1,
        "d2_create_fail(e)：rec5[+0x2c]=−1"
    );
    // 内建图像创建实参与装载旗（D2 create_args／tex_loads：Textures\bad、type 4 → 旗 2）
    assert_eq!(
        mgr.tex_load_log.last(),
        Some(&("Textures\\bad".to_string(), 2)),
        "d2_create_fail(e)：tex_loads==[(Textures\\bad, 2, …)]"
    );
    assert_eq!(mgr.tex_load_log.len(), loads + 1);
    // 空表路径新槽已追加（[coll+8]=6）后回推：[count, free]=[6, 1]
    assert_eq!(mgr.ubersplats.len(), 6, "d2_create_fail(f)：计数 6");
    assert_eq!(mgr.ubersplat_free, vec![5], "槽号 5 回推表尾（0x6f713e1d）");
    // 失败的内建图像槽停在「可见未占用」（D1：位域停在 2、+0x4c=0，下次立即复用）
    assert_eq!(mgr.images.len(), 6);
    assert_eq!(mgr.images[5].flags, IMG_FLAG_VISIBLE);
    assert!(mgr.images[5].texture_path.is_none());

    // V-E13-3b：SLK 无此行 → 触表前返 −1（不占槽、不动复用表、不试装纹理）
    let h6 = create(&mut mgr, "NOPE", [1, 1, 1, 1]);
    assert_eq!(h6, -1, "d2_create_fail(f)：返 −1");
    assert!(mgr.ubersplat_table.get("NOPE").is_none());
    assert_eq!(
        mgr.tex_load_log.len(),
        loads + 1,
        "d2_create_fail(f)：create_args==[]"
    );
    assert_eq!(mgr.ubersplats.len(), 6);
    assert_eq!(
        mgr.ubersplat_free,
        vec![5],
        "d2_create_fail(f)：[count, free]=[6, 1] 不动"
    );

    // V-E13-3c：下一次创建复用槽 5，内建图像重得图像槽 5
    let h7 = create(&mut mgr, "SSSS", [1, 2, 3, 4]);
    assert_eq!(h7, 5, "d2_slot_reuse_no_cap(a)：槽号 5 被下一次创建复用");
    assert_eq!(mgr.ubersplat(5).unwrap().image_slot, 5, "rec5[+0x2c]=5");
    assert_eq!(mgr.images[5].flags, 0x0b, "重装后内建图像位域 0xb");
    assert!(mgr.ubersplat_free.is_empty());
    assert_eq!(mgr.ubersplats.len(), 6, "复用不增计数");
}

// ════════════════ ③ destroy 无条件压尾＋双销别名怪癖（V-E13-4..9） ════════════════

/// D2 d2_slot_reuse_no_cap(b)＋d2_destroy_alias(a..d) 全程：连建至 135 → 首销 → 双销 →
/// 越界/−1 无操作 → 两次创建别名同一记录。
#[test]
fn e13_c3_destroy_unconditional_push_alias_quirk() {
    let mut mgr = d2_scene();
    d2_create_h0_h4(&mut mgr);
    let (h5, h6) = d2_fail_pair(&mut mgr);
    assert_eq!((h5, h6), (-1, -1));
    let mut last = create(&mut mgr, "SSSS", [1, 2, 3, 4]);
    assert_eq!(last, 5);

    // V-E13-4：无固定上限（再连建 130 → 句柄 6..135；计数 136）
    for k in 6..136 {
        last = create(&mut mgr, "SSSS", [1, 2, 3, 4]);
        assert_eq!(last, k, "连建句柄 {k}");
    }
    assert_eq!((mgr.ubersplats.len(), last), (136, 135));
    assert!(mgr.ubersplat_free.is_empty());
    // D2：rec[k][+0x2c]==k（k∈{50,99,100,135}）＋前段各槽
    for k in [0, 1, 2, 3, 4, 5, 50, 99, 100, 135] {
        assert_eq!(
            mgr.ubersplat(k).unwrap().image_slot,
            k,
            "D2 rec[{k}][+0x2c]=={k}"
        );
    }

    // V-E13-5（alias a）：首销——释放内建图像（+0x2c:=−1、图像位域 0xB→0xA、纹理释放）＋压尾
    let rel0 = mgr.tex_release_count;
    mgr.destroy_ubersplat(135);
    assert_eq!(mgr.ubersplat(135).unwrap().image_slot, -1);
    assert_eq!(mgr.images.len(), 136);
    assert_eq!(mgr.image(135).unwrap().flags, 0x0a, "img135[+4]==0xA");
    assert_eq!(mgr.tex_release_count, rel0 + 1, "纹理引用释放一次");
    assert_eq!(
        mgr.ubersplat_free,
        vec![135],
        "[count, free]=[136, 1]、free[0]=135"
    );

    // V-E13-6（alias b）：同句柄再销——索引无条件再压尾（无图像不释放）
    mgr.destroy_ubersplat(135);
    assert_eq!(mgr.ubersplat_free, vec![135, 135], "空闲表出现重复 135");
    assert_eq!(mgr.tex_release_count, rel0 + 1, "无图像 ⇒ 零释放");

    // V-E13-7（alias c）：越界与 −1 无操作
    mgr.destroy_ubersplat(500);
    mgr.destroy_ubersplat(-1);
    assert_eq!(mgr.ubersplat_free, vec![135, 135]);
    assert_eq!(mgr.ubersplats.len(), 136);

    // V-E13-8（alias d）：两次创建尾弹同一槽号 → 别名同一记录
    let h8 = create(&mut mgr, "SSSS", [1, 2, 3, 4]);
    let h9 = create(&mut mgr, "SSSS", [5, 6, 7, 8]);
    assert_eq!((h8, h9), (135, 135), "两次 CreateUbersplat 得到同一句柄");
    assert!(mgr.ubersplat_free.is_empty(), "free 计数 0");
    assert_eq!(
        mgr.ubersplat(135).unwrap().start_color,
        pack_argb_bytes(5, 6, 7, 8),
        "别名同一记录：第二次装填覆写 +0x30"
    );
    // h9 的内建图像槽号不作断言：引擎装填入口先释旧槽（0x6f7290bd→FUN_6f732ba0）后首空
    // 扫描重得 135，该释放未在证据库成文登记（消费注记十四 U-E13-1），产品未落。

    // V-E13-9：句柄＝槽号、−1＝空、越界＝无记录
    assert!(mgr.ubersplat(-1).is_none());
    assert!(mgr.ubersplat_mut(-1).is_none());
    assert!(mgr.ubersplat(136).is_none());
    assert!(mgr.ubersplat(135).is_some());
    assert!(mgr.ubersplat(0).is_some());
    assert_eq!(create(&mut mgr, "NOPE", [1, 1, 1, 1]), -1, "未知名返 −1");
}

// ════════════════ ④ 完结压下标（V-E13-10／V-E13-11） ════════════════

/// `FUN_6f7426d0` 环站（C8「[mgr+8] 计数逆序」文字的机械锚；站字节＝本窗只读直读 Game.dll
/// 基线，非摘要钉值——摘要只载「逆序」文字与 §7 done-push 0x6f742769）。
const HOST_LOOP_PINS: [(u32, &str); 5] = [
    (0x6f7426db, "8b5e08"),           // mov ebx,[esi+8]      计数取一次
    (0x6f7426ea, "4b"),               // dec ebx              下标＝计数−1 起递减
    (0x6f7426f6, "8b0c99"),           // mov ecx,[ecx+ebx*4]  取当前记录
    (0x6f7426fe, "85c0756a"),         // test eax,eax; jne  返 0 才压栈
    (0x6f74276c, "85db0f8573ffffff"), // test ebx,ebx; jne 回环（下标 0 止）
];

#[test]
fn e13_c4_completion_pushes_index_reverse() {
    // C8 摘要行（逆序遍历的文字权威）
    let host = lines_lf(&read_evidence(HOST_SUMMARY));
    let c8 = line_with(&host, "C8 FUN_6f7426d0 帧推进");
    assert!(
        c8.contains("[mgr+8] 计数逆序 × [mgr+0xc] 数组 → 6f73ec80"),
        "{c8}"
    );
    assert!(c8.contains("返 0→[mgr+0x14] 空闲栈压尾"), "{c8}");
    if let Some(data) = game_dll() {
        let im = war3::pe::PeImage::parse(&data).expect("Game.dll PE 解析");
        for (va, want) in HOST_LOOP_PINS {
            assert_eq!(
                hex(va_bytes(&im, va, want.len() / 2)),
                want,
                "FUN_6f7426d0 环站 @{va:#x}"
            );
        }
        // 回环目标＝环头 0x6f7426e7（mov ecx,[esi+0xc]）
        let j = va_bytes(&im, 0x6f74276e, 6);
        let rel = i32::from_le_bytes([j[2], j[3], j[4], j[5]]);
        assert_eq!(
            (0x6f74276eu32 as i64 + 6 + rel as i64) as u32,
            0x6f7426e7,
            "jne 回环目标"
        );
    }

    // V-E13-10：单条完结（EV2 T2 V4 完结形＝decay 态一帧完结；宿主侧读数与 E-0300 E3b 同形：
    // removed=[11]／freecnt=1／free[0]=0，1 号暂停冻结 slot=12、state=1、+4=256）。
    // 注：E3b 的 0 号原为 birth 态「单次大 dt 同帧级联」完结（E-0300 增补十五 §A），fx_env
    // 推进核未建同帧级联（消费注记十四 U-E13-3），故以 decay 态完结记录承载「返 0→压下标」。
    let mut mgr = ImageSplatManager::new();
    for _ in 0..13 {
        mgr.images.push(img("t"));
    }
    // 0 号：槽 11、state 2、elapsed 0、total 896（birth 256／pause 512／decay 128）
    mgr.ubersplats.push(rec(11, 2, 0, 256, 512, 896, false));
    // 1 号（E3b it_c 同参）：槽 12、state 1、paused=1、elapsed 256、birth 256／pause 0／decay 128
    mgr.ubersplats.push(rec(12, 1, 256, 256, 0, 384, true));
    assert_eq!(mgr.images[11].flags & IMG_FLAG_OCCUPIED, IMG_FLAG_OCCUPIED);
    mgr.advance_ubersplats(3.5);
    assert_eq!(
        mgr.ubersplat_free,
        vec![0],
        "E3b 同形：freecnt=1、free[0]=0"
    );
    let b = mgr.ubersplat(0).unwrap();
    assert_eq!(
        (b.image_slot, b.phase_start_tick),
        (-1, 0),
        "0 号 slot→−1、+4=0（T2.v4.done）"
    );
    let c = mgr.ubersplat(1).unwrap();
    assert_eq!(
        (c.image_slot, c.phase_4c, c.phase_start_tick),
        (12, 1, 256),
        "1 号冻结（slot=12、state=1、+4=256）"
    );
    assert_eq!(
        mgr.images[11].flags & IMG_FLAG_OCCUPIED,
        0,
        "0 号内建图像已释放"
    );
    assert_eq!(mgr.images[12].flags & IMG_FLAG_OCCUPIED, IMG_FLAG_OCCUPIED);

    // V-E13-11（静态源：C8 计数逆序）：下标 1、3、4 同帧完结 → 压尾序 [4,3,1]
    let mut mgr = ImageSplatManager::new();
    for k in 0..6 {
        mgr.images.push(img(&format!("t{k}")));
    }
    mgr.ubersplats.push(rec(0, 2, 0, 50, 0, 100, false)); // 完结（先销作预置空闲）
    mgr.ubersplats.push(rec(1, 2, 0, 50, 0, 100, false)); // 完结
    mgr.ubersplats.push(rec(2, 1, 10, 256, 512, 1024, true)); // 暂停冻结
    mgr.ubersplats.push(rec(3, 2, 0, 50, 0, 100, false)); // 完结
    mgr.ubersplats.push(rec(4, 2, 0, 50, 0, 100, false)); // 完结
    mgr.ubersplats.push(rec(-1, 2, 0, 0, 0, 0, false)); // 无图像：门①
                                                        // 预置一项空闲（0 号先销）＝复用表既有尾，验证完结下标压在其后
    mgr.destroy_ubersplat(0);
    assert_eq!(mgr.ubersplat_free, vec![0]);
    mgr.advance_ubersplats(1.0);
    assert_eq!(
        mgr.ubersplat_free,
        vec![0, 4, 3, 1],
        "逆序遍历：同帧完结下标大者先压尾"
    );
    for (k, slot) in [(1, -1), (3, -1), (4, -1)] {
        assert_eq!(
            (
                mgr.ubersplat(k).unwrap().image_slot,
                mgr.ubersplat(k).unwrap().phase_start_tick
            ),
            (slot, 0),
            "完结记录 {k}：slot→−1、+4=0"
        );
    }
    assert_eq!(mgr.ubersplat(2).unwrap().image_slot, 2, "未完结记录不动");
    assert_eq!(mgr.ubersplat(5).unwrap().image_slot, -1);
    assert_eq!(mgr.tex_release_count, 4, "销 0 号＋三条完结各释放一次");
    // 后续创建按 LIFO 尾弹：1、3、4，再弹预置的 0，再落新槽 6
    mgr.ubersplat_table
        .insert_row(row("T", "t.blp", 1.0, 0.5, 60.0, 2.25));
    let hs: Vec<i32> = (0..5)
        .map(|_| create(&mut mgr, "T", [1, 2, 3, 4]))
        .collect();
    assert_eq!(hs, vec![1, 3, 4, 0, 6], "压尾序决定复用序");
    assert!(mgr.ubersplat_free.is_empty());
}

// ════════════════ 入口链 native（V-E13-12） ════════════════

/// native `CreateUbersplat@0x6f1dee80`／`DestroyUbersplat@0x6f1df7f0` 经 JASS 桥走同一承载：
/// 句柄＝槽号、−1＝空、destroy 尾压、create 尾弹。
#[test]
fn e13_entry_chain_natives() {
    let mut core = TickExecCore::new();
    core.set_literal_strings(&["SSSS".into(), "NOPE".into()]);
    core.fx_env_mut()
        .image_splat
        .ubersplat_table
        .insert_row(row("SSSS", "SSSS.blp", 1.0, 0.5, 60.0, 2.25));

    assert_eq!(create_native(&mut core, 0), 0, "CreateUbersplat 返槽号");
    assert_eq!(create_native(&mut core, 0), 1);
    assert_eq!(create_native(&mut core, 1), -1, "未知名返 −1（空）");
    // DestroyUbersplat(−1)：h==−1 直返，不动复用表
    assert_eq!(native(&mut core, "DestroyUbersplat", &[slot_h(-1)]), 0);
    assert!(core.fx_env().image_splat.ubersplat_free.is_empty());
    native(&mut core, "DestroyUbersplat", &[slot_h(0)]);
    native(&mut core, "DestroyUbersplat", &[slot_h(1)]);
    assert_eq!(
        core.fx_env().image_splat.ubersplat_free,
        vec![0, 1],
        "native 尾压"
    );
    // create 尾弹 1
    assert_eq!(create_native(&mut core, 0), 1, "native 尾弹");
    assert_eq!(core.fx_env().image_splat.ubersplat_free, vec![0]);
    assert_eq!(
        core.fx_env().image_splat.ubersplat(1).unwrap().start_color,
        pack_argb_bytes(10, 20, 30, 40)
    );
}
