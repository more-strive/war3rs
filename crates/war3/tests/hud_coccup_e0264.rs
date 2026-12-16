//! E-0264 增补八（R103 RENDER-COCCUP-W）/九（R106 RENDER-OCCUP-W2）/十（R109
//! OCCUP-ORDER-EV）消费验收（COCCUP-W 纯消费写码窗·世界渲染线 w44 第 120 轮——
//! 零 REA job、零 War3.exe 启动/attach、零新 E-ID）。
//!
//! 权威面＝`docs/evidence/e0264.md` 增补八/九/十。预期值一律**机械解析**（不手抄）：
//! - 四摘要 sha256 钉（实算＝登记值对合·双跑同哈希维持）：render-ev103-occup-fam
//!   （104/104）/render-ev103b-trigger-ctx（33/33）/render-occup-w2-owner（11/11）/
//!   occup-order-ev-cargo（489/489·2643 行全文转录＝主体向量源）；
//! - 摘要站级关键句复读（§B/§B2/§C/§D/§D2/§D3）；
//! - Game.dll 字节门（在场且哈希过基线时实跑；缺席即 skip-with-reason 早退）：
//!   prologue/pre 站、getter 体字节、imm32 站、色双址、浮点常量位型、串、
//!   E8 谱、全镜像 dword 引用、RTTI COL/TD/CHD 链；
//! - 行为向量＝转录体两独立抄写对拍（套件侧逐向量内联式〔手步分支结果〕
//!   vs `game_hud::coccup` 实现）＋十进制近似钉。
//!
//! 口径：本套件零反汇编依赖（E8/dword 扫描为字节级）；探针 op-string 级钉由
//! 四摘要 sha256 锁探针自检（104+33+11+489）承载。

#![allow(dead_code)]

mod common;

use std::path::{Path, PathBuf};
use war3::game_hud::coccup as occ;
use war3::pe::PeImage;

/// `Game.dll` 基线（e0264.md 目标行）。
pub const GAME_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

const SUM_FAM: &str = "evidence/summaries/render-ev103-occup-fam.txt";
const SUM_FAM_SHA: &str = "f26e51d1c872a7abc288adc02490e73598dbc3bd1f788a1d1edf18b3c090aaf8";
const SUM_TRIG: &str = "evidence/summaries/render-ev103b-trigger-ctx.txt";
const SUM_TRIG_SHA: &str = "cbdb3fbcf14f93907f65cf66a422b4f200b5a2faec9430a115f88d3f533fdbe9";
const SUM_OWNER: &str = "evidence/summaries/render-occup-w2-owner.txt";
const SUM_OWNER_SHA: &str = "be2ffdd92a299259e9efd9a1ce64b6b8ecfb5e3b6c4849bb2cd747b10ccbd96d";
const SUM_CARGO: &str = "evidence/summaries/occup-order-ev-cargo.txt";
const SUM_CARGO_SHA: &str = "8d91f55ce837ee367dd54f764b281fe57114e3259f4a0dc82e6a1fa1b1a1fbc1";

pub fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// sha256（CR 剥除后——摘要按 LF 归一）。
fn sha256_lf(bytes: &[u8]) -> String {
    let lf: Vec<u8> = bytes.iter().copied().filter(|&b| b != b'\r').collect();
    hex(&common::sha256(&lf))
}

fn read_lf(rel: &str, pin: &str) -> String {
    let bytes = std::fs::read(repo_root().join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"));
    assert_eq!(sha256_lf(&bytes), pin, "{rel} sha256 ≠ 增补八/九/十登记值");
    let lf: Vec<u8> = bytes.into_iter().filter(|&b| b != b'\r').collect();
    String::from_utf8(lf).unwrap_or_else(|e| panic!("utf8 {rel}: {e}"))
}

static TEXTS: std::sync::OnceLock<[String; 4]> = std::sync::OnceLock::new();

/// 四摘要装载（索引＝0 fam /1 trig /2 owner /3 cargo；装载即核 sha256）。
fn sums() -> &'static [String; 4] {
    TEXTS.get_or_init(|| {
        [
            read_lf(SUM_FAM, SUM_FAM_SHA),
            read_lf(SUM_TRIG, SUM_TRIG_SHA),
            read_lf(SUM_OWNER, SUM_OWNER_SHA),
            read_lf(SUM_CARGO, SUM_CARGO_SHA),
        ]
    })
}

/// 摘要内含关键词的唯一行（前缀匹配计数恰 1）。
fn pin_line(src: &str, needle: &str) -> String {
    let hits: Vec<&str> = src.lines().filter(|l| l.contains(needle)).collect();
    assert_eq!(
        hits.len(),
        1,
        "摘要行不唯一或缺失：{needle} → {} 行",
        hits.len()
    );
    hits[0].to_string()
}

/// `Game.dll` 装载（缺席＝None；在场即核基线哈希）。
fn game_dll() -> Option<Vec<u8>> {
    let p = repo_root().join("testdata/WarcraftIIIFrozenThrone/Game.dll");
    let data = std::fs::read(p).ok()?;
    assert_eq!(
        hex(&common::sha256(&data)),
        GAME_SHA256,
        "Game.dll sha256 ≠ 基线"
    );
    Some(data)
}

// ── Game.dll 字节门 helper（无反汇编依赖） ──

fn u32_at(img: &PeImage, va: u32) -> u32 {
    let rva = img
        .va_to_rva(va)
        .unwrap_or_else(|| panic!("va {va:#x} 不在节内"));
    let b = img
        .read(rva, 4)
        .unwrap_or_else(|| panic!("read rva {rva:#x}"));
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

fn bytes_at(img: &PeImage, va: u32, n: usize) -> Vec<u8> {
    let rva = img
        .va_to_rva(va)
        .unwrap_or_else(|| panic!("va {va:#x} 不在节内"));
    img.read(rva, n)
        .unwrap_or_else(|| panic!("read rva {rva:#x}"))
        .to_vec()
}

fn cstr_va(img: &PeImage, va: u32) -> String {
    let rva = img
        .va_to_rva(va)
        .unwrap_or_else(|| panic!("va {va:#x} 不在节内"));
    img.cstr(rva, 128)
        .unwrap_or_else(|| panic!("cstr rva {rva:#x}"))
        .to_string()
}

/// `.text` 内 E8 rel32 指向 `target` 的站（E8-only；探针 e8_callers 同口径）。
fn e8_callers(img: &PeImage, target: u32) -> Vec<u32> {
    let base = img.image_base();
    let text = img.section(".text").expect("无 .text");
    let tva = base + text.virtual_address;
    let buf = img
        .read(
            text.virtual_address,
            text.virtual_size.min(text.raw_size) as usize,
        )
        .expect("读 .text");
    let mut out = Vec::new();
    for p in 0..buf.len().saturating_sub(5) {
        if buf[p] != 0xE8 {
            continue;
        }
        let rel = i32::from_le_bytes([buf[p + 1], buf[p + 2], buf[p + 3], buf[p + 4]]);
        if (tva + p as u32).wrapping_add(5).wrapping_add(rel as u32) == target {
            out.push(tva + p as u32);
        }
    }
    out.sort_unstable();
    out
}

/// 全镜像各节原始数据内等于 `needle` 的 LE dword 位置（探针 all-section 同口径）。
fn dword_refs_all(img: &PeImage, needle: u32) -> Vec<u32> {
    let base = img.image_base();
    let key = needle.to_le_bytes();
    let mut out = Vec::new();
    for sec in img.sections() {
        let len = sec.virtual_size.min(sec.raw_size) as usize;
        let buf = match img.read(sec.virtual_address, len) {
            Some(b) => b,
            None => continue,
        };
        for i in 0..buf.len().saturating_sub(3) {
            if &buf[i..i + 4] == &key[..] {
                out.push(base + sec.virtual_address + i as u32);
            }
        }
    }
    out.sort_unstable();
    out
}

// ─────────────────────────
// T7 四摘要装载与 PASS 钉（sha256 装载即核）
// ─────────────────────────

#[test]
fn t7_summary_pass_pins() {
    let [fam, trig, owner, cargo] = sums();
    assert!(
        pin_line(fam, "PASS 104 FAIL 0").contains("PASS 104 FAIL 0"),
        "fam 摘要 PASS 行"
    );
    assert!(
        pin_line(trig, "PASS 33 FAIL 0").contains("PASS 33 FAIL 0"),
        "trig 摘要 PASS 行"
    );
    assert!(
        pin_line(owner, "PASS 11 FAIL 0").contains("PASS 11 FAIL 0"),
        "owner 摘要 PASS 行"
    );
    assert!(
        pin_line(cargo, "PASS 489 FAIL 0").contains("PASS 489 FAIL 0"),
        "cargo 摘要 PASS 行"
    );
    // 增补十勘误候选两条在 cargo 摘要尾段照录（ERRATA CANDIDATES 节）。
    let errata = pin_line(cargo, "ERRATA CANDIDATES");
    assert!(errata.contains("slot15"), "勘误① slot15 记法在档");
    assert!(errata.contains("slot194"), "勘误② slot194 记法在档");
    // D3 占用数值源句（+0x74 写站谱三减站一加站一清站——总结段行）。
    let d3 = pin_line(cargo, "D3. occupancy number source = cargo");
    for needle in [
        "0x6f5824f8",
        "0x6f570063",
        "0x6f57dc65",
        "0x6f57dda2",
        "0x6f48a9a8",
    ] {
        assert!(d3.contains(needle), "D3 写站谱缺 {needle}");
    }
}

// ─────────────────────────
// T0 类身份与 slot 锚（字节门）
// ─────────────────────────

#[test]
fn t0_class_identity_and_slot_anchors() {
    let Some(data) = game_dll() else {
        return; // Game.dll 缺席＝skip-with-reason 早退
    };
    let img = PeImage::parse(&data).expect("Game.dll PE 解析");

    // COccupUI：[vt−4]=COL、COL+12=TD、TD+8 类名、CHD numBase=3（增补八 A）。
    assert_eq!(
        u32_at(&img, occ::COCCUP_UI_VT - 4),
        occ::COCCUP_UI_COL,
        "[vt−4]=COL"
    );
    assert_eq!(
        u32_at(&img, occ::COCCUP_UI_COL + 12),
        occ::COCCUP_UI_TD,
        "COL+12=TD"
    );
    assert_eq!(
        cstr_va(&img, occ::COCCUP_UI_TD + 8),
        ".?AVCOccupUI@@",
        "TD+8 类名"
    );
    assert_eq!(u32_at(&img, occ::COCCUP_UI_CHD + 8), 3, "CHD numBase=3");

    // COccupGrid：同链（增补十 C）。
    assert_eq!(
        u32_at(&img, occ::COCCUP_GRID_VT - 4),
        occ::COCCUP_GRID_COL,
        "grid [vt−4]=COL"
    );
    assert_eq!(
        cstr_va(&img, u32_at(&img, occ::COCCUP_GRID_COL + 12) + 8),
        ".?AVCOccupGrid@@"
    );
    // CAbilityCargoDrop vt−4=COL（增补十 A）。
    assert_eq!(u32_at(&img, occ::CARGO_DROP_VT - 4), occ::CARGO_DROP_COL);

    // slot28 槽值＝0x6f3abb40、+0x74=0 表尾；全镜像 dword 引用恰 1＝本槽（增补八 B）。
    let slot28 = u32_at(&img, occ::COCCUP_UI_VT + 0x70);
    assert_eq!(slot28, occ::SLOT28_BODY_VA, "vt+0x70 槽值");
    assert_eq!(u32_at(&img, occ::COCCUP_UI_VT + 0x74), 0, "vt+0x74=0 表尾");
    assert_eq!(
        dword_refs_all(&img, occ::SLOT28_BODY_VA),
        vec![occ::COCCUP_UI_VT + 0x70],
        "slot28 全镜像 dword 引用恰 1"
    );
    // 体前 8B pre 与 prologue 16B（fam 摘要 §B／occup 摘要 §D 头）。
    assert_eq!(
        bytes_at(&img, occ::SLOT28_BODY_VA - 8, 8),
        occ::SLOT28_PRE.to_vec(),
        "slot28 pre 8B"
    );
    assert_eq!(
        bytes_at(&img, occ::SLOT28_BODY_VA, 16),
        occ::SLOT28_PROLOGUE.to_vec(),
        "slot28 prologue 16B"
    );
    // 体长/条数口径（occup 摘要：661B/201 条——extent 站尾 0x6f3abdd4 ret）。
    // 钉两写站字节（C7 86 disp32 形·10B）：显支 `[+0x90]=1`@0x6f3abd8e、
    // 隐支 `[+0x90]=0`@0x6f3abda6（分支目标 0x6f3abda2＝`8b 06 8b ce`）。
    assert_eq!(
        bytes_at(&img, occ::SLOT28_SHOW_SITE, 10),
        [0xc7, 0x86, 0x90, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00],
        "显站 [+0x90]=1"
    );
    assert_eq!(
        bytes_at(&img, occ::SLOT28_HIDE_SITE, 4),
        [0x8b, 0x06, 0x8b, 0xce],
        "隐支分支目标 mov eax,[esi]; mov ecx,esi"
    );
    assert_eq!(
        bytes_at(&img, occ::SLOT28_HIDE_SITE + 4, 10),
        [0xc7, 0x86, 0x90, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        "隐站 [+0x90]=0"
    );

    // 'lga+' 门站 imm32（站 0x6f3abb6d：81 78 0c <0x2b61676c LE>＝cmp [eax+0xc], imm32）。
    assert_eq!(
        bytes_at(&img, 0x6f3a_bb6d, 7),
        [0x81, 0x78, 0x0c, 0x6c, 0x67, 0x61, 0x2b],
        "'lga+' cmp 站字节"
    );

    // 4CC getter 体（6B）。
    assert_eq!(
        bytes_at(&img, occ::ACAR_GETTER_VA, 6),
        occ::ACAR_GETTER_BYTES.to_vec(),
        "'Acar' getter"
    );
    assert_eq!(
        bytes_at(&img, occ::ADRO_LOOKUP_HELPER_VA, 6),
        [0xb8, 0x6f, 0x72, 0x64, 0x41, 0xc3],
        "'Adro' 查键助手"
    );
    assert_eq!(
        bytes_at(&img, occ::ADRO_CODE_GETTER_VA, 6),
        [0xb8, 0x6f, 0x72, 0x64, 0x41, 0xc3],
        "'Adro' 码 getter 同字节"
    );
    assert_eq!(
        bytes_at(&img, occ::DROP_ORDER_ID_BODY_VA, 6),
        occ::DROP_ORDER_ID_BODY_BYTES.to_vec(),
        "订单 id 体"
    );
    assert_eq!(
        bytes_at(&img, occ::BPLY_GETTER_VA, 6),
        occ::BPLY_GETTER_BYTES.to_vec(),
        "'Bply' getter"
    );
    // 4CC 键值（BE 读形）。
    assert_eq!(occ::ACAR_KEY, 0x4163_6172);
    assert_eq!(occ::ADRO_KEY, 0x4164_726f);
    assert_eq!(occ::ADVC_KEY, 0x4164_7663);
    assert_eq!(occ::BPLY_KEY, 0x4270_6c79);
    assert_eq!(occ::LGA_TAG, 0x2b61_676c);

    // g2 死亡位体 10B（E-0336 join）。
    assert_eq!(
        bytes_at(&img, occ::G2_VA, 10),
        occ::G2_BYTES.to_vec(),
        "g2 死亡位体"
    );
    // g5 pre 8B（ev103b 摘要 c 行）。
    assert_eq!(
        bytes_at(&img, occ::G5_VA - 8, 8),
        occ::G5_PROLOGUE.to_vec(),
        "g5 pre 8B"
    );
}

#[test]
fn t0_constant_and_color_pins() {
    let Some(data) = game_dll() else {
        return;
    };
    let img = PeImage::parse(&data).expect("Game.dll PE 解析");

    // 色双址（增补十 C：lit/unlit）。
    assert_eq!(
        u32_at(&img, occ::CELL_LIT_COLOR_ADDR),
        occ::CELL_LIT_COLOR,
        "[0x6fb69bb0]=0xFFFFF010"
    );
    assert_eq!(
        u32_at(&img, occ::CELL_UNLIT_COLOR_ADDR),
        occ::CELL_UNLIT_COLOR,
        "[0x6fb69bb4]=0x40808080"
    );

    // 浮点常量位型（值＝模型常量；位型直读对拍）。
    for (va, name, val) in [
        (occ::CLAMP_HALF_VA, "0.5f", occ::CLAMP_HALF),
        (occ::CLAMP_PAD_VA, "0.0425f", occ::CLAMP_PAD),
        (occ::CLAMP_EPS_VA, "0.004f", occ::CLAMP_EPS),
        (occ::GRID_MIN_WIDTH_VA, "0.03f", occ::GRID_MIN_WIDTH),
        (occ::GRID_GAP_VA, "0.002f", occ::GRID_GAP),
        (0x6f98_da8c, "0.0005f", statusbar_coeff()),
    ] {
        let bits = u32_at(&img, va);
        assert_eq!(f32::from_bits(bits), val, "{name}@{va:#x} 值面");
    }
    // 立即数位型（Resize 体 push 形）。
    assert_eq!(occ::GRID_CELL_HEIGHT_BITS, 0x3ba3_d70a, "0.005f 位型");
    assert_eq!(occ::GRID_CELL_MAX_BITS, 0x42c8_0000, "100.0f 位型");

    // 串常量（皮肤基名＝完整串；0x6f993050＝全构建路径，注册面记尾段）。
    assert_eq!(
        cstr_va(&img, occ::GRID_SKIN_BASE_VA),
        occ::GRID_SKIN_BASE,
        "皮肤基名串"
    );
    assert!(
        cstr_va(&img, occ::GRID_SOURCE_FILE_VA).ends_with(occ::GRID_SOURCE_FILE),
        "分配源串尾段"
    );
    assert!(cstr_va(&img, occ::GRID_SOURCE_FILE_VA).contains("COccupUI.cpp"));

    // 订单带减站（0x6f570063：29 47 74＝sub dword [edi+0x74], eax·disp8）。
    assert_eq!(
        bytes_at(&img, occ::BAND_SUB_SITE, 3),
        [0x29, 0x47, 0x74],
        "订单带减站 sub [edi+0x74]"
    );
    // 装载体加站（0x6f5824f8：01 46 74＝add dword [esi+0x74], eax·disp8）。
    assert_eq!(
        bytes_at(&img, occ::LOAD_ADD_SITE, 3),
        [0x01, 0x46, 0x74],
        "装载加站 add [esi+0x74]"
    );
    // 广播站 ff 50 70（call [eax+0x70]）——call 真站 0x6f3ac2ae·注册站
    // 0x6f3ac2ac＝序列首站 mov eax,[ecx]（8b 01）。
    assert_eq!(
        bytes_at(&img, occ::BROADCAST_CALL_SITE, 3),
        [0xff, 0x50, 0x70],
        "广播站 ff 50 70"
    );
    assert_eq!(
        bytes_at(&img, occ::BROADCAST_SEQ_SITE, 2),
        [0x8b, 0x01],
        "广播序列首站"
    );
    // wf+0xb4 副对象虚调站（call dword ptr [eax+0x10]＝ff 50 10）。
    assert_eq!(
        bytes_at(&img, 0x6f3a_bc97, 3),
        [0xff, 0x50, 0x10],
        "wf 副对象 vt+0x10 虚调站"
    );
    // CTextArea 取矩形体头 12B（movdqu 前段：+0x54 门）。
    assert_eq!(
        bytes_at(&img, occ::GET_RECT_VA, 12),
        [0x55, 0x8b, 0xec, 0x83, 0x79, 0x54, 0x00, 0x75, 0x06, 0x33, 0xc0, 0x5d],
        "取矩形体头（[+0x54] 门）"
    );
    // 状态等值体（FUN_6f30e9a0 尾站 cmp [ecx+0x610],1＝83 b9 10 06 00 00 01）。
    assert_eq!(
        bytes_at(&img, occ::STATE_EQ1_VA + 0x12, 7),
        [0x83, 0xb9, 0x10, 0x06, 0x00, 0x00, 0x01],
        "状态等值尾站"
    );
}

#[test]
fn t0_e8_census_and_broadcast() {
    let Some(data) = game_dll() else {
        return;
    };
    let img = PeImage::parse(&data).expect("Game.dll PE 解析");

    // SetLitCount E8 恰 3 站（增补十 C）。
    assert_eq!(
        e8_callers(&img, occ::GRID_SET_LIT_VA),
        occ::SET_LIT_CALLER_SITES.to_vec().also_sorted(),
        "SetLitCount E8 恰 3"
    );
    // Resize E8 恰 3 站。
    assert_eq!(
        e8_callers(&img, occ::GRID_RESIZE_VA),
        occ::RESIZE_CALLER_SITES.to_vec().also_sorted(),
        "Resize E8 恰 3"
    );
    // fba0 E8 恰 2 站（owner 摘要 census）。
    assert_eq!(
        e8_callers(&img, occ::DROP_ONE_VA),
        vec![0x6f56_fe93, 0x6f57_e114],
        "drop_one E8 恰 2"
    );
    // f480 E8 恰 3 站。
    assert_eq!(
        e8_callers(&img, occ::DROP_FOR_VA),
        vec![0x6f4a_fa1e, 0x6f4c_8ff1, 0x6f53_25ce],
        "drop_for E8 恰 3"
    );
    // 订单带 E8 恰 2 站（fba0/f480）。
    assert_eq!(
        e8_callers(&img, occ::ORDER_BAND_VA),
        vec![0x6f56_fc38, 0x6f57_04d2],
        "订单带 E8 恰 2"
    );
    // 解绑 E8 恰 5 站（增补八 C）。
    assert_eq!(
        e8_callers(&img, occ::UNBIND_VA),
        occ::UNBIND_CALLER_SITES.to_vec().also_sorted(),
        "解绑 E8 恰 5"
    );
    // 广播 E8 恰 1 站（增补八 D）。
    assert_eq!(
        e8_callers(&img, occ::BROADCAST_VA),
        vec![occ::BROADCAST_CALLER_SITE],
        "广播 E8 恰 1"
    );
    // 'Acar' getter 54 E8 callers 含 slot28 站（ev103b 摘要 a 行）。
    let acar = e8_callers(&img, occ::ACAR_GETTER_VA);
    assert_eq!(acar.len(), 54, "'Acar' getter 54 E8 callers");
    assert!(acar.contains(&0x6f3a_bb92), "含 slot28 站 0x6f3abb92");
    // 4CC 分派 getter 937 E8 callers（ev103b 摘要 b 行）。
    assert_eq!(
        e8_callers(&img, occ::UNIT_FIND_ABILITY_VA).len(),
        937,
        "FUN_6f46f440 937 E8 callers"
    );
}

#[test]
fn t0_dword_ref_census() {
    let Some(data) = game_dll() else {
        return;
    };
    let img = PeImage::parse(&data).expect("Game.dll PE 解析");

    // 'Adro' 码 getter 全镜像 dword 引用恰 1＝槽址 0x6fa13678（occup 摘要 A 行）。
    assert_eq!(
        dword_refs_all(&img, occ::ADRO_CODE_GETTER_VA),
        vec![0x6fa1_3678],
        "'Adro' 码 getter 引用恰 1"
    );
    // slot28 引用恰 1（t0_class 内也钉——此处独立复证）。
    assert_eq!(dword_refs_all(&img, occ::SLOT28_BODY_VA).len(), 1);
}

#[test]
fn t0_worldframe_ctextarea_chain() {
    let Some(data) = game_dll() else {
        return;
    };
    let img = PeImage::parse(&data).expect("Game.dll PE 解析");

    // wf ctor 站 0x6f35f004 写 [this+0xb4]=0x6f98ddb8（owner 摘要：+0xb4 vtable writes；
    // 真字节 c7 86 b4 00 00 00 <b8 dd 98 6f>＝mov dword [esi+0xb4], imm32）。
    let span = bytes_at(&img, 0x6f35_f004, 10);
    assert!(
        span.windows(4).any(|w| w == [0xb8, 0xdd, 0x98, 0x6f]),
        "ctor 站 imm 0x6f98ddb8"
    );
    // 副表 COL：offset 域=0xb4 自证、TD=.?AVCWorldFrameWar3@@（R108 EV68）。
    assert_eq!(
        u32_at(&img, 0x6f98_ddb8 - 4),
        0x6fa8_6c34,
        "副表 [vt−4]=COL"
    );
    assert_eq!(
        u32_at(&img, 0x6fa8_6c34 + 4),
        0xb4,
        "COL offset 域=0xb4 自证"
    );
    assert_eq!(u32_at(&img, 0x6fa8_6c34 + 12), 0x6fb8_da98, "COL TD");
    assert_eq!(cstr_va(&img, 0x6fb8_da98 + 8), ".?AVCWorldFrameWar3@@");
    // slot28 的 wf 读站（0x6f3abc85 mov ecx,[eax+0x3bc] 与 0x6f3abc8b mov eax,[ecx+0xb4]）。
    assert_eq!(
        bytes_at(&img, 0x6f3a_bc85, 6),
        [0x8b, 0x88, 0xbc, 0x03, 0x00, 0x00],
        "mov ecx,[eax+0x3bc]"
    );
    assert_eq!(
        bytes_at(&img, 0x6f3a_bc8b, 6),
        [0x8b, 0x81, 0xb4, 0x00, 0x00, 0x00],
        "mov eax,[ecx+0xb4]"
    );
}

#[test]
fn t0_order_table_join_adro_id() {
    // 跨库 join：0xd0050＝"unloadall"（E-0310 Q4·order_table 真字节提取表）。
    let hit = war3::world_runtime::spell::order_table::ORDER_TABLE
        .iter()
        .find(|(_, id)| *id == occ::ADRO_ORDER_ID);
    assert_eq!(hit, Some(&("unloadall", 0x000d_0050)), "0xd0050=unloadall");
    let unload = war3::world_runtime::spell::order_table::ORDER_TABLE
        .iter()
        .find(|(_, id)| *id == occ::UNLOAD_ORDER_ID);
    assert_eq!(unload, Some(&("unload", 0x000d_004f)), "0xd004f=unload");
}

// ── 套件侧小工具 ──

trait SortExt {
    fn also_sorted(self) -> Self;
}
impl SortExt for Vec<u32> {
    fn also_sorted(mut self) -> Self {
        self.sort_unstable();
        self
    }
}

/// statusbar 0.0005f（WIDTH_SCALE_COEFF；跨模块只读引用）。
fn statusbar_coeff() -> f32 {
    war3::game_hud::statusbar::WIDTH_SCALE_COEFF
}

// ─────────────────────────
// T1 COccupGrid::SetLitCount 三步（FUN_6f3b1d80；套件侧独立对拍）
// ─────────────────────────

#[test]
fn t1_set_lit_count_three_steps() {
    // V1 增容门＋首点亮（0→3：resize(3)→reset_all→last_lit=3→0..3 亮）。
    let mut g = occ::COccupGrid::default();
    g.set_lit_count(3);
    assert_eq!(
        (g.cell_count, g.array_count, g.last_lit),
        (3, 3, 3),
        "增容门三域"
    );
    for (i, c) in g.cells.iter().enumerate() {
        assert_eq!(
            c.as_ref().unwrap().color,
            occ::CELL_LIT_COLOR,
            "V1 格{i} 亮"
        );
    }
    // V2 记账门：n==last_lit 早退——外置色不被重置（0x6f3b1d9e je）。
    g.cells[0].as_mut().unwrap().color = 0xdead_beef;
    g.set_lit_count(3);
    assert_eq!(
        g.cells[0].as_ref().unwrap().color,
        0xdead_beef,
        "V2 记账门早退零重置"
    );
    assert_eq!(g.last_lit, 3);
    // V3 收缩点亮（3→1：无 resize·全格回色＋仅格 0 亮）。
    g.set_lit_count(1);
    assert_eq!((g.cell_count, g.last_lit), (3, 1), "V3 无 resize");
    assert_eq!(g.cells[0].as_ref().unwrap().color, occ::CELL_LIT_COLOR);
    assert_eq!(g.cells[1].as_ref().unwrap().color, occ::CELL_UNLIT_COLOR);
    assert_eq!(g.cells[2].as_ref().unwrap().color, occ::CELL_UNLIT_COLOR);
    // V4 增长点亮（1→5：resize(5) 新两格→全格回色→0..5 亮）。
    g.set_lit_count(5);
    assert_eq!(g.cell_count, 5);
    assert_eq!(g.last_lit, 5);
    for c in &g.cells {
        assert_eq!(c.as_ref().unwrap().color, occ::CELL_LIT_COLOR, "V4 全亮");
    }
    // V5 归零（5→0：全格回色＋零点亮）。
    g.set_lit_count(0);
    assert_eq!(g.last_lit, 0);
    for c in &g.cells {
        assert_eq!(
            c.as_ref().unwrap().color,
            occ::CELL_UNLIT_COLOR,
            "V5 全回色"
        );
    }
    // V6 ctor 站零效果：FUN_6f3b1d80(grid, 0)（0==last_lit 早退）。
    let mut d = occ::COccupGrid::default();
    d.set_lit_count(0);
    assert_eq!((d.cell_count, d.last_lit), (0, 0), "V6 ctor 站零效果");
}

#[test]
fn t1_gate_predicates() {
    // g1 逐站（word[+0x2e]&0x8000 → FUN_6f30e9a0==0 → flag1）。
    assert!(!occ::g1_hide(false, false, false), "g1 旗零→0");
    assert!(occ::g1_hide(true, false, false), "g1 旗置∧状态零→1");
    assert!(occ::g1_hide(true, true, false), "g1 旗置∧状态一∧flag1 零→1");
    assert!(!occ::g1_hide(true, true, true), "g1 全置→0");
    // g2 死亡位（>>8&1）。
    assert_eq!(occ::g2_death_bit(0x0000_0300), 1, "bit8 置→1");
    assert_eq!(occ::g2_death_bit(0x0000_0200), 0);
    assert_eq!(occ::g2_death_bit(0), 0);
    // g5（CGameUI≠0∧+0x1ac≠0∧+0x1b0≠0）。
    assert!(occ::g5_world_frame_ok(true, 1, 1));
    assert!(!occ::g5_world_frame_ok(false, 1, 1), "CGameUI 零→0");
    assert!(!occ::g5_world_frame_ok(true, 0, 1), "+0x1ac 零→0");
    assert!(!occ::g5_world_frame_ok(true, 1, 0), "+0x1b0 零→0");
    // FUN_6f30e9a0 语义（[ecx+0x610]==1 sete）。
    assert!(occ::state_eq1(1));
    assert!(!occ::state_eq1(0));
    assert!(!occ::state_eq1(2));
    // Bind 拒绑门与总宽式。
    assert!(occ::bind_reject_advc(occ::ADVC_KEY), "'Advc' 拒绑");
    assert!(!occ::bind_reject_advc(occ::ACAR_KEY), "'Acar' 可绑");
    let w = occ::bind_grid_total_width(2.0f32, 4.0f32);
    let w_expect = 2.0f32 * 4.0f32 * war3::game_hud::statusbar::WIDTH_SCALE_COEFF;
    assert_eq!(w.to_bits(), w_expect.to_bits(), "Bind 总宽式（0.0005f 系）");
}

// ─────────────────────────
// T2 COccupGrid::Resize 几何（FUN_6f3b1630）
// ─────────────────────────

#[test]
fn t2_resize_geometry() {
    // V1 增长＋几何（total_width=0.05·n=10·缺省粒度 8 → capacity 取整 16）。
    let mut g = occ::COccupGrid::default();
    g.default_gran = 8;
    g.total_width = 0.05;
    g.resize(10);
    assert_eq!(g.cell_count, 10);
    assert_eq!(g.array_count, 10);
    assert_eq!(g.array_capacity, 16, "10%8=2 → 10+(8−2)=16 取整");
    assert_eq!(
        g.width.to_bits(),
        0.05f32.to_bits(),
        "W=max(0.05,0.03)=0.05"
    );
    assert_eq!(
        g.height.to_bits(),
        occ::GRID_CELL_HEIGHT.to_bits(),
        "网格高 0.005f"
    );
    let cell_w = (0.05f32 - 9.0f32 * occ::GRID_GAP) / 10.0f32;
    for (i, c) in g.cells.iter().enumerate() {
        let c = c.as_ref().unwrap();
        assert_eq!(
            c.width.to_bits(),
            cell_w.to_bits(),
            "V1 格{i} 宽=(W−(n−1)×0.002f)/n"
        );
        assert_eq!(
            c.height.to_bits(),
            occ::GRID_CELL_HEIGHT.to_bits(),
            "V1 格{i} 高"
        );
        assert_eq!(
            c.max_value.to_bits(),
            occ::GRID_CELL_MAX.to_bits(),
            "V1 格{i} 上限 100.0f"
        );
        let (flag, x): (u32, f32) = if i == 0 { (0, 0.0) } else { (2, occ::GRID_GAP) };
        assert_eq!(c.anchor_flag, flag, "V1 格{i} 锚旗");
        assert_eq!(c.x_offset.to_bits(), x.to_bits(), "V1 格{i} 锚 x");
        assert!(c.texture_bound, "V1 格{i} 皮肤绑定有效门");
    }
    // V2 W 钳（total_width=0.01 < 0.03f → W=0.03）。
    let mut g = occ::COccupGrid::default();
    g.total_width = 0.01;
    g.resize(10);
    assert_eq!(g.width.to_bits(), 0.03f32.to_bits(), "V2 W 钳 0.03f");
    let cell_w2 = (0.03f32 - 9.0f32 * occ::GRID_GAP) / 10.0f32;
    assert_eq!(
        g.cells[3].as_ref().unwrap().width.to_bits(),
        cell_w2.to_bits(),
        "V2 格宽"
    );
    // V3 n=1：格宽=W（无间隙项）＋首格锚（0, 0.0f）。
    let mut g = occ::COccupGrid::default();
    g.total_width = 0.05;
    g.resize(1);
    let c = g.cells[0].as_ref().unwrap();
    assert_eq!(c.width.to_bits(), 0.05f32.to_bits(), "V3 格宽=W");
    assert_eq!(c.anchor_flag, 0);
    assert_eq!(c.x_offset.to_bits(), 0.0f32.to_bits());
    // V4 n=0：公共尾格数=0·零几何（宽/高保持）＋收缩臂全销毁。
    let mut g = occ::COccupGrid::default();
    g.total_width = 0.05;
    g.resize(4);
    g.width = 0.123;
    g.resize(0);
    assert_eq!(g.cell_count, 0);
    assert_eq!(g.width.to_bits(), 0.123f32.to_bits(), "V4 n=0 跳几何");
    assert!(
        g.cells.iter().all(|c| c.as_ref().unwrap().destroyed),
        "V4 收缩臂销毁"
    );
    // V5 收缩重几何（10→4：4..10 销毁·0..4 重几何 cell_w=(W−3×0.002f)/4）。
    let mut g = occ::COccupGrid::default();
    g.total_width = 0.05;
    g.resize(10);
    g.resize(4);
    assert_eq!(g.cell_count, 4);
    for i in 4..10 {
        assert!(g.cells[i].as_ref().unwrap().destroyed, "V5 格{i} 销毁");
    }
    let cell_w3 = (0.05f32 - 3.0f32 * occ::GRID_GAP) / 4.0f32;
    assert_eq!(
        g.cells[0].as_ref().unwrap().width.to_bits(),
        cell_w3.to_bits(),
        "V5 重几何"
    );
    // V6 粒度整除（gran=5·n=10 → 10%5==0 不进位 capacity=10）。
    let mut g = occ::COccupGrid::default();
    g.granularity = 5;
    g.resize(10);
    assert_eq!(g.array_capacity, 10, "V6 整除不进位");
    // V7 粒度 0＋缺省 0＝直取 n（U-5 未在档显式输入的确定退化形）。
    let mut g = occ::COccupGrid::default();
    g.resize(6);
    assert_eq!(g.array_capacity, 6, "V7 粒度未供给退化形");
}

// ─────────────────────────
// T3 slot28 每帧刷新流（FUN_6f3abb40）
// ─────────────────────────

fn gates_pass() -> occ::Slot28Gates {
    occ::Slot28Gates {
        g1: false,
        g2: false,
        g3: false,
        g4: true,
        g5: true,
        g6: Some((0.3, 0.35)),
    }
}

fn mk_frame<'g>(gates: occ::Slot28Gates, grid: &'g mut occ::COccupGrid) -> occ::Slot28Frame<'g> {
    occ::Slot28Frame {
        bind_ref_present: true,
        resolved_tag: Some(occ::LGA_TAG),
        active: true,
        acar_present: true,
        acar_live: true,
        occupied: 7,
        grid,
        grid_present: true,
        gates,
        wf_rect: Some([0.1, 0.2, 0.5, 0.6]),
        scaled_width: 0.3,
        scaled_height: 0.1,
    }
}

#[test]
fn t3_slot28_flow_and_gates() {
    // 尾 B 族四支（绑定引用零／解析零／tag 非 'lga+'／活性门败）——抄宽站未达。
    let mut g = occ::COccupGrid::default();
    let mut f = mk_frame(gates_pass(), &mut g);
    f.bind_ref_present = false;
    let r = occ::slot28_refresh(f);
    assert!(
        matches!(r.outcome, occ::Slot28Outcome::UnbindTailB),
        "尾B 绑定引用零"
    );
    assert!(r.grid_screen.is_none(), "尾B 未达抄宽段");
    let mut g = occ::COccupGrid::default();
    let mut f = mk_frame(gates_pass(), &mut g);
    f.resolved_tag = None;
    assert!(
        matches!(
            occ::slot28_refresh(f).outcome,
            occ::Slot28Outcome::UnbindTailB
        ),
        "尾B 解析零"
    );
    let mut g = occ::COccupGrid::default();
    let mut f = mk_frame(gates_pass(), &mut g);
    f.resolved_tag = Some(0x4161_746b); // 'Aatk'（非 'lga+'）
    assert!(
        matches!(
            occ::slot28_refresh(f).outcome,
            occ::Slot28Outcome::UnbindTailB
        ),
        "尾B tag 败"
    );
    let mut g = occ::COccupGrid::default();
    let mut f = mk_frame(gates_pass(), &mut g);
    f.active = false;
    assert!(
        matches!(
            occ::slot28_refresh(f).outcome,
            occ::Slot28Outcome::UnbindTailB
        ),
        "尾B 活性门"
    );
    // 尾 A 族两支（'Acar' 零／FUN_6f037810 零）。
    let mut g = occ::COccupGrid::default();
    let mut f = mk_frame(gates_pass(), &mut g);
    f.acar_present = false;
    assert!(
        matches!(
            occ::slot28_refresh(f).outcome,
            occ::Slot28Outcome::UnbindTailA
        ),
        "尾A 'Acar' 零"
    );
    let mut g = occ::COccupGrid::default();
    let mut f = mk_frame(gates_pass(), &mut g);
    f.acar_live = false;
    let r = occ::slot28_refresh(f);
    assert!(
        matches!(r.outcome, occ::Slot28Outcome::UnbindTailA),
        "尾A 活性链"
    );
    assert!(r.grid_screen.is_none(), "尾A 未达抄宽段");
    // 六门逐败 → Hidden（g1/g2/g3 非·g4/g5/g6 零）——装载在门前已发生。
    for (name, gates) in [
        (
            "g1",
            occ::Slot28Gates {
                g1: true,
                ..gates_pass()
            },
        ),
        (
            "g2",
            occ::Slot28Gates {
                g2: true,
                ..gates_pass()
            },
        ),
        (
            "g3",
            occ::Slot28Gates {
                g3: true,
                ..gates_pass()
            },
        ),
        (
            "g4",
            occ::Slot28Gates {
                g4: false,
                ..gates_pass()
            },
        ),
        (
            "g5",
            occ::Slot28Gates {
                g5: false,
                ..gates_pass()
            },
        ),
        (
            "g6",
            occ::Slot28Gates {
                g6: None,
                ..gates_pass()
            },
        ),
    ] {
        let mut g = occ::COccupGrid::default();
        let r = occ::slot28_refresh(mk_frame(gates, &mut g));
        assert!(
            matches!(r.outcome, occ::Slot28Outcome::Hidden),
            "{name} 败→Hidden"
        );
        assert_eq!(g.last_lit, 7, "{name} 装载已在门前发生");
        assert!(r.grid_screen.is_some(), "{name} 抄宽段已达");
    }
    // 显支＋装载（occupied=7 → resize(7) 几何 W=0.03；抄宽读数为装载后值）。
    let mut g = occ::COccupGrid::default();
    let r = occ::slot28_refresh(mk_frame(gates_pass(), &mut g));
    let occ::Slot28Outcome::Shown(anchor) = r.outcome else {
        panic!("显支应 Shown");
    };
    assert_eq!(g.last_lit, 7, "装载站 0x6f3abbc5");
    assert_eq!(g.width.to_bits(), 0.03f32.to_bits(), "装载触发 resize 几何");
    assert_eq!(
        r.grid_screen,
        Some((g.scaled_width(), g.scaled_height())),
        "抄宽段读数（装载后）"
    );
    assert_eq!(
        r.grid_screen,
        Some((0.03, 0.005)),
        "缩放 1.0 下＝(W, 0.005f)"
    );
    // arg2＝n（0.2f+0.15f 上圆整 0x3EB33334）非 0.35 字面量（0x3EB33333）——手步十进
    // 制近似另钉（T4 V1 同源）。
    assert_eq!(
        anchor.arg2.to_bits(),
        (0.2f32 + 0.15f32).to_bits(),
        "V1 arg2（n 求和）"
    );
    assert_eq!(anchor.arg3.to_bits(), (0.35f32 - occ::CLAMP_EPS).to_bits());
    // grid_present=false 门：只跳装载·显支照走（站 0x6f3abbc0 je）。
    let mut g = occ::COccupGrid::default();
    let mut f = mk_frame(gates_pass(), &mut g);
    f.grid_present = false;
    let r = occ::slot28_refresh(f);
    assert_eq!(g.last_lit, 0, "门只门装载");
    assert!(matches!(r.outcome, occ::Slot28Outcome::Shown(_)));
    assert_eq!(r.grid_screen, Some((0.0, 0.0)), "空网格读数");
    // wf_rect=None → 零矩形（取矩形返 0·slot28 不查返回值）。
    let mut g = occ::COccupGrid::default();
    let mut f = mk_frame(gates_pass(), &mut g);
    f.wf_rect = None;
    let occ::Slot28Outcome::Shown(anchor) = occ::slot28_refresh(f).outcome else {
        panic!("零矩形仍显");
    };
    assert_eq!(anchor.arg2.to_bits(), 0.0f32.to_bits(), "零矩形 arg2=0");
    assert_eq!(
        anchor.arg3.to_bits(),
        (-occ::CLAMP_EPS).to_bits(),
        "零矩形 arg3=−0.004f"
    );
}

// ─────────────────────────
// T4 锚制数学站向量（套件侧独立抄写＋手步十进制钉）
// ─────────────────────────

#[test]
fn t4_anchor_math_station_vectors() {
    // V1 带内（rect=[0.1,0.2,0.5,0.6]·s_w=0.3·s_h=0.1·out=(0.3,0.35)）：
    //   手步 a_rhs=0.4；a=0.4；u_cand=0.2425…；u=u_cand；m_cand=0.45；m=0.45；
    //   n_cand=0.35；n=0.35；f10=min(a,p1)=0.35→max(u)=0.35；px=min(m,p0)=0.3→max(n)=0.35。
    let got = occ::slot28_anchor_math((0.3, 0.35), [0.1, 0.2, 0.5, 0.6], 0.3, 0.1);
    let a = 0.5f32 - 0.1f32;
    let u = 0.1f32 + 0.1f32 + occ::CLAMP_PAD;
    let m = 0.6f32 - 0.15f32;
    let n = 0.2f32 + 0.15f32;
    let f10 = {
        let t = if a > 0.35f32 { 0.35f32 } else { a };
        if t > u {
            t
        } else {
            u
        }
    };
    let px = {
        let t = if m > 0.3f32 { 0.3f32 } else { m };
        if t > n {
            t
        } else {
            n
        }
    };
    assert_eq!(got.arg2.to_bits(), px.to_bits(), "V1 arg2");
    assert_eq!(
        got.arg3.to_bits(),
        (f10 - occ::CLAMP_EPS).to_bits(),
        "V1 arg3"
    );
    assert!(
        (got.arg2 - 0.35).abs() < 1e-6,
        "V1 手步 px≈0.35（clamp-up 至 n）"
    );
    assert!((got.arg3 - 0.346).abs() < 1e-6, "V1 手步 y≈0.346");

    // V2 双向钳（out=(0.5,0.1)）：px=min(m,p0)=0.45→keep；f10=min(a,p1)=0.1→max(u)=0.2425…。
    let got = occ::slot28_anchor_math((0.5, 0.1), [0.1, 0.2, 0.5, 0.6], 0.3, 0.1);
    let f10 = {
        let t = if a > 0.1f32 { 0.1f32 } else { a };
        if t > u {
            t
        } else {
            u
        }
    };
    let px = {
        let t = if m > 0.5f32 { 0.5f32 } else { m };
        if t > n {
            t
        } else {
            n
        }
    };
    assert_eq!(got.arg2.to_bits(), px.to_bits(), "V2 arg2（下钳至 m≈0.45）");
    assert_eq!(
        got.arg3.to_bits(),
        (f10 - occ::CLAMP_EPS).to_bits(),
        "V2 arg3（上钳至 u）"
    );
    assert!((got.arg2 - 0.45).abs() < 1e-6);
    assert!((got.arg3 - 0.2385).abs() < 1e-6);

    // V3 退化带 u==a（rect=[0.1,0.2,0.15,0.6]）：a=rect0=0.1；u_cand=0.2425…>a→u=a=0.1；
    //   f10=min(a,p1)=0.1→max(u)=0.1。
    let got = occ::slot28_anchor_math((0.3, 0.9), [0.1, 0.2, 0.15, 0.6], 0.3, 0.1);
    let a3 = 0.1f32; // rect0>0.05 → a=rect0
    let u3 = 0.1f32; // u_cand>a → u=a
    let m3 = 0.6f32 - 0.15f32;
    let n3 = 0.2f32 + 0.15f32;
    let f10 = {
        let t = if a3 > 0.9f32 { 0.9f32 } else { a3 };
        if t > u3 {
            t
        } else {
            u3
        }
    };
    let px = {
        let t = if m3 > 0.3f32 { 0.3f32 } else { m3 };
        if t > n3 {
            t
        } else {
            n3
        }
    };
    assert_eq!(got.arg2.to_bits(), px.to_bits(), "V3 arg2");
    assert_eq!(
        got.arg3.to_bits(),
        (f10 - occ::CLAMP_EPS).to_bits(),
        "V3 arg3"
    );
    assert!((got.arg3 - 0.096).abs() < 1e-6, "V3 y≈0.096");

    // V4 退化带 n==m（rect=[0.1,0.5,0.5,0.55]·hw=0.15）：m=rect1=0.5；n=min(0.65,m)=0.5；
    //   px=min(m,p0)=0.2→max(n)=0.5；f10=min(0.4,0.3)=0.3→max(u)=0.3。
    let got = occ::slot28_anchor_math((0.2, 0.3), [0.1, 0.5, 0.5, 0.55], 0.3, 0.1);
    let a4 = 0.5f32 - 0.1f32;
    let u4 = 0.1f32 + 0.1f32 + occ::CLAMP_PAD;
    let m4 = 0.5f32; // rect1>0.4 → m=rect1
    let n4 = 0.5f32; // 0.65>0.5 → n=m
    let f10 = {
        let t = if a4 > 0.3f32 { 0.3f32 } else { a4 };
        if t > u4 {
            t
        } else {
            u4
        }
    };
    let px = {
        let t = if m4 > 0.2f32 { 0.2f32 } else { m4 };
        if t > n4 {
            t
        } else {
            n4
        }
    };
    assert_eq!(got.arg2.to_bits(), px.to_bits(), "V4 arg2（n==m 带退化）");
    assert_eq!(
        got.arg3.to_bits(),
        (f10 - occ::CLAMP_EPS).to_bits(),
        "V4 arg3"
    );
    assert!((got.arg2 - 0.5).abs() < 1e-6);
    assert!((got.arg3 - 0.296).abs() < 1e-6);

    // V5 零矩形（无效 CTextArea 承载）：全钳至 0；arg2=0·arg3=−0.004f（精确）。
    let got = occ::slot28_anchor_math((0.7, 0.4), [0.0, 0.0, 0.0, 0.0], 0.1, 0.02);
    assert_eq!(got.arg2.to_bits(), 0.0f32.to_bits(), "V5 arg2=0");
    assert_eq!(
        got.arg3.to_bits(),
        (-occ::CLAMP_EPS).to_bits(),
        "V5 arg3=−0.004f"
    );

    // V6 NaN comiss 语义：rect0=NaN → a=rhs（无序→jbe 保 rhs）；u=NaN；
    //   f10=max(min(a,p1),u)=NaN；px 带正常。
    let got = occ::slot28_anchor_math((0.3, 0.35), [f32::NAN, 0.2, 0.5, 0.6], 0.3, 0.1);
    assert!(got.arg3.is_nan(), "V6 arg3 NaN（comiss 无序传播）");
    assert!((got.arg2 - 0.35).abs() < 1e-6, "V6 arg2 正常带");
}

// ─────────────────────────
// T5 载货两算法（fba0/f480）
// ─────────────────────────

/// 造实例：槽 i＝(100+i, 0x1111)；counts/flags10/total 由用例覆写。
fn mk_inst(counts: [u32; 10], total: u32, valid_slots: usize) -> occ::CargoInstance {
    let mut inst = occ::CargoInstance::default();
    for i in 0..occ::CARGO_SLOT_COUNT {
        inst.slots[i] = if i < valid_slots {
            occ::CargoSlot {
                h0: 100 + i as u32,
                h1: 0x1111,
            }
        } else {
            occ::CargoSlot::EMPTY
        };
    }
    inst.counts = counts;
    inst.total = total;
    inst
}

fn resolve() -> impl Fn(&occ::CargoSlot) -> Option<u32> {
    |slot: &occ::CargoSlot| {
        if slot.h1 == 0x1111 {
            Some(slot.h0)
        } else {
            None
        }
    }
}

fn band_drop(
    size: i32,
) -> impl FnMut(&mut occ::CargoInstance, usize, Option<(u32, u32)>) -> occ::BandDrop {
    move |inst, slot, pair| {
        occ::order_band(
            inst,
            slot,
            pair,
            true,
            Some(0xd0050),
            (10.0, 20.0),
            (1.0, 2.0),
            size,
        )
    }
}

#[test]
fn t5_drop_one() {
    // V1 空计数早退（[+0x7c]==0 → [+0x20]&=~0x200）。
    let mut inst = mk_inst([0; 10], 0, 10);
    inst.flags = occ::CARGO_FLAG_UNLOADING;
    let out = occ::drop_one(&mut inst, None, &resolve(), band_drop(3));
    assert_eq!(out, occ::DropOneOutcome::EmptyClearedFlag);
    assert_eq!(inst.flags & occ::CARGO_FLAG_UNLOADING, 0, "早退臂清 0x200");

    // V2 递减归零即断（counts=[1,2,0..]·total=2·used=10）：槽 0 递减归零→Dropped{0}；
    //   槽 1 计数不动（扫描在断点止）。
    let mut inst = mk_inst([1, 2, 0, 0, 0, 0, 0, 0, 0, 0], 2, 2);
    inst.used_space = 10;
    let out = occ::drop_one(&mut inst, None, &resolve(), band_drop(3));
    let occ::DropOneOutcome::Dropped {
        slot,
        band,
        finished,
        rearmed,
    } = out
    else {
        panic!("V2 应 Dropped");
    };
    assert_eq!(slot, 0);
    assert_eq!((finished, rearmed), (false, true), "total 2→1 重布防");
    assert_eq!((inst.counts[0], inst.counts[1]), (0, 2), "槽 1 计数不动");
    assert_eq!((inst.flags10[0], inst.flags10[1]), (0, 0), "双旗清");
    assert_eq!(inst.total, 1);
    assert!(!inst.timer_a_armed, "+0x278 撤防");
    assert_eq!(band.used_before, 10, "订单带前值");
    assert_eq!(band.used_after, 7, "−=3");
    assert_eq!(
        band.target,
        occ::DropTarget::AdroPoint(10.0, 20.0),
        "order_match 落 Adro 点"
    );

    // V3 扫描途中所过槽均递减（counts=[3,1,0..]·total=2）：槽 0 递减 3→2 续扫、
    //   槽 1 归零→Dropped{1}；counts=[2,0,0..]。
    let mut inst = mk_inst([3, 1, 0, 0, 0, 0, 0, 0, 0, 0], 2, 2);
    let out = occ::drop_one(&mut inst, None, &resolve(), band_drop(0));
    let occ::DropOneOutcome::Dropped { slot, .. } = out else {
        panic!("V3 应 Dropped");
    };
    assert_eq!(slot, 1);
    assert_eq!((inst.counts[0], inst.counts[1]), (2, 0), "V3 槽 0 已递减");

    // V4 无归零直退（counts=[2,2,0..]·total=1）：双槽递减 2→1·零订单带调用。
    let mut inst = mk_inst([2, 2, 0, 0, 0, 0, 0, 0, 0, 0], 1, 2);
    let out = occ::drop_one(&mut inst, None, &resolve(), band_drop(3));
    assert_eq!(out, occ::DropOneOutcome::NoSlotZeroed, "V4 直退");
    assert_eq!((inst.counts[0], inst.counts[1]), (1, 1), "V4 双槽递减");
    assert_eq!(inst.total, 1, "V4 计数不变");

    // V5 rec==0 跳过（槽 0 解析零·槽 1 归零）。
    let mut inst = mk_inst([5, 1, 0, 0, 0, 0, 0, 0, 0, 0], 1, 2);
    inst.slots[0] = occ::CargoSlot {
        h0: 200,
        h1: 0x2222,
    }; // 解析→None
    let out = occ::drop_one(&mut inst, None, &resolve(), band_drop(3));
    let occ::DropOneOutcome::Dropped { slot, .. } = out else {
        panic!("V5 应 Dropped");
    };
    assert_eq!(slot, 1);
    assert_eq!(inst.counts[0], 5, "V5 槽 0 计数不动");

    // V6 计数零跳过（槽 0 rec 合法计数 0）。
    let mut inst = mk_inst([0, 1, 0, 0, 0, 0, 0, 0, 0, 0], 1, 2);
    let out = occ::drop_one(&mut inst, None, &resolve(), band_drop(3));
    let occ::DropOneOutcome::Dropped { slot, .. } = out else {
        panic!("V6 应 Dropped");
    };
    assert_eq!(slot, 1);

    // V7 终局支（total=1·counts=[1,0..]）：Dropped{finished:true, rearmed:false}。
    let mut inst = mk_inst([1, 0, 0, 0, 0, 0, 0, 0, 0, 0], 1, 1);
    let out = occ::drop_one(&mut inst, None, &resolve(), band_drop(3));
    let occ::DropOneOutcome::Dropped {
        finished, rearmed, ..
    } = out
    else {
        panic!("V7 应 Dropped");
    };
    assert_eq!((finished, rearmed), (true, false), "V7 终局");

    // V8 pair 无效跳过（槽 0 EMPTY·槽 1 归零）＋透传对进订单带。
    let mut inst = mk_inst([1, 1, 0, 0, 0, 0, 0, 0, 0, 0], 2, 1);
    inst.slots[0] = occ::CargoSlot::EMPTY;
    inst.slots[1] = occ::CargoSlot {
        h0: 101,
        h1: 0x1111,
    };
    let out = occ::drop_one(&mut inst, Some((9, 8)), &resolve(), band_drop(3));
    let occ::DropOneOutcome::Dropped { slot, band, .. } = out else {
        panic!("V8 应 Dropped");
    };
    assert_eq!(slot, 1, "V8 槽 0 pair 无效跳过");
    assert_eq!(band.target, occ::DropTarget::Pair(9, 8), "V8 透传对直通");
}

#[test]
fn t5_drop_for() {
    // V1 未命中（target=999）→ None·零改动。
    let mut inst = mk_inst([5, 3, 7, 0, 0, 0, 0, 0, 0, 0], 3, 3);
    let out = occ::drop_for(&mut inst, 999, &resolve(), band_drop(3));
    assert!(out.is_none(), "V1 遍尽回 0");
    assert_eq!(inst.counts, [5, 3, 7, 0, 0, 0, 0, 0, 0, 0], "V1 零改动");

    // V2 命中紧缩（target=101=槽 1·orig=3·used=10）：旗 |=4→band→清旗清计数→
    //   dec total→十计数 >3 递减（5→4·7→6）。**f480 先置 |4 再调订单带**——
    //   feb0 落点选择段读旗 4 置位 → 回退 host 位（字节序站 0x6f5704c5→0x6f5704d2）。
    let mut inst = mk_inst([5, 3, 7, 0, 0, 0, 0, 0, 0, 0], 3, 3);
    inst.used_space = 10;
    let (slot, band, finished) = occ::drop_for(&mut inst, 101, &resolve(), band_drop(3)).unwrap();
    assert_eq!(slot, 1);
    assert!(!finished, "V2 total 3→2");
    assert_eq!(
        inst.counts,
        [4, 0, 6, 0, 0, 0, 0, 0, 0, 0],
        "V2 紧缩（>3 递减）"
    );
    assert_eq!(inst.flags10[1] & occ::SLOT_FLAG_BIT4, 0, "V2 旗清");
    assert_eq!(inst.total, 2);
    assert_eq!(
        band.target,
        occ::DropTarget::HostPosition(1.0, 2.0),
        "V2 |4 先置→落点回退"
    );
    assert_eq!((band.used_before, band.used_after), (10, 7), "V2 减站");

    // V3 orig==0 保旗（counts[1]==0·rec 101）：|4 旗保留·零清零零紧缩。
    let mut inst = mk_inst([5, 0, 7, 0, 0, 0, 0, 0, 0, 0], 2, 3);
    let (slot, _band, finished) = occ::drop_for(&mut inst, 101, &resolve(), band_drop(3)).unwrap();
    assert_eq!(slot, 1);
    assert!(!finished);
    assert_eq!(
        inst.flags10[1] & occ::SLOT_FLAG_BIT4,
        occ::SLOT_FLAG_BIT4,
        "V3 |4 旗保留"
    );
    assert_eq!(inst.counts, [5, 0, 7, 0, 0, 0, 0, 0, 0, 0], "V3 计数不动");
    assert_eq!(inst.total, 2, "V3 total 不动");

    // V4 字节级怪癖：target==0 命中首个 pair 无效槽（解析 0 参与比对）。
    let mut inst = mk_inst([5, 3, 0, 0, 0, 0, 0, 0, 0, 0], 2, 2);
    // 槽 2 为 EMPTY（valid_slots=2）→ target=0 命中槽 2。
    let (slot, _band, _fin) = occ::drop_for(&mut inst, 0, &resolve(), band_drop(3)).unwrap();
    assert_eq!(slot, 2, "V4 target=0 命中空槽（0x6f57049a xor eax,eax）");
    assert_eq!(
        inst.flags10[2] & occ::SLOT_FLAG_BIT4,
        occ::SLOT_FLAG_BIT4,
        "V4 空槽旗照置"
    );

    // V5 终局支（total=1·命中后归零）。
    let mut inst = mk_inst([2, 0, 0, 0, 0, 0, 0, 0, 0, 0], 1, 1);
    let (_slot, _band, finished) = occ::drop_for(&mut inst, 100, &resolve(), band_drop(3)).unwrap();
    assert!(finished, "V5 终局");
    assert_eq!(inst.total, 0);
    assert_eq!(inst.counts[0], 0);
}

// ─────────────────────────
// T6 落点规则／运输尺寸／显示触发／分派
// ─────────────────────────

#[test]
fn t6_drop_rule() {
    // V1 Adro 点（order_match∧adro∧旗无 4）。
    let (m, t) = occ::drop_point(None, 0, true, Some(0xd0050), (10.0, 20.0), (1.0, 2.0));
    assert!(m);
    assert_eq!(t, occ::DropTarget::AdroPoint(10.0, 20.0));
    // V2 非当前订单（0xd004f）→ host 位。
    let (m, t) = occ::drop_point(None, 0, true, Some(0xd004f), (10.0, 20.0), (1.0, 2.0));
    assert!(!m);
    assert_eq!(t, occ::DropTarget::HostPosition(1.0, 2.0));
    // V3 句柄对直通（arg2≠0 跳过选择段——match 照算）。
    let (m, t) = occ::drop_point(
        Some((5, 6)),
        0,
        true,
        Some(0xd0050),
        (10.0, 20.0),
        (1.0, 2.0),
    );
    assert!(m);
    assert_eq!(t, occ::DropTarget::Pair(5, 6));
    // V4 槽旗 4 → host 位。
    let (m, t) = occ::drop_point(None, 4, true, Some(0xd0050), (10.0, 20.0), (1.0, 2.0));
    assert!(m);
    assert_eq!(t, occ::DropTarget::HostPosition(1.0, 2.0));
    // V5 Adro 检索零 → host 位（order_match 需 adro_present）。
    let (m, t) = occ::drop_point(None, 0, false, Some(0xd0050), (10.0, 20.0), (1.0, 2.0));
    assert!(!m);
    assert_eq!(t, occ::DropTarget::HostPosition(1.0, 2.0));
    // V6 订单条目缺（None）→ host 位。
    let (m, t) = occ::drop_point(None, 0, true, None, (10.0, 20.0), (1.0, 2.0));
    assert!(!m);
    assert_eq!(t, occ::DropTarget::HostPosition(1.0, 2.0));
}

#[test]
fn t6_order_band_occupancy_and_unbind() {
    // V1 常规减站（10 −= 3 → 7·无隐桩）。
    let mut inst = occ::CargoInstance::default();
    inst.used_space = 10;
    let b = occ::order_band(
        &mut inst,
        0,
        None,
        true,
        Some(0xd0050),
        (10.0, 20.0),
        (1.0, 2.0),
        3,
    );
    assert_eq!((b.used_before, b.used_after), (10, 7));
    assert!(!b.unbind_triggered);
    // V2 空前置∧现零 → 隐桩（size 0 形——[ebp+0xc] 空旗∧现零双门）。
    let mut inst = occ::CargoInstance::default();
    inst.used_space = 0;
    let b = occ::order_band(
        &mut inst,
        0,
        None,
        true,
        Some(0xd0050),
        (10.0, 20.0),
        (1.0, 2.0),
        0,
    );
    assert_eq!((b.used_before, b.used_after), (0, 0));
    assert!(b.unbind_triggered, "空前置∧现零→FUN_6f5873c0");
    // V3 空前置∧现负 → 不隐（0 −= 3 = −3）。
    let mut inst = occ::CargoInstance::default();
    inst.used_space = 0;
    let b = occ::order_band(
        &mut inst,
        0,
        None,
        true,
        Some(0xd0050),
        (10.0, 20.0),
        (1.0, 2.0),
        3,
    );
    assert_eq!(b.used_after, -3);
    assert!(!b.unbind_triggered, "现零门败");
}

#[test]
fn t6_cargo_size_and_triggers() {
    // FUN_6f46fbf0 三支。
    assert_eq!(occ::cargo_size_of_unit(1, Some(2), 5), 2, "'Bply' 支优先");
    assert_eq!(occ::cargo_size_of_unit(1, None, 5), 5, "缺省支单位数据");
    assert_eq!(
        occ::cargo_size_of_unit(0, Some(2), 5),
        5,
        "arg1==0 跳 'Bply' 支"
    );
    assert_eq!(occ::cargo_size_of_unit(1, None, 0), -1, "两支皆空 → −1");
    // slot16 显示触发（容量≠0∧[+0x74]≠0）。
    assert!(occ::occupancy_show_gate(5, 3));
    assert!(!occ::occupancy_show_gate(0, 3), "容量零");
    assert!(!occ::occupancy_show_gate(5, 0), "已占零");
    // 装载体显示桩（空前置∧现非零）。
    assert!(occ::load_show_trigger(true, 3));
    assert!(!occ::load_show_trigger(false, 3), "非空前置");
    assert!(!occ::load_show_trigger(true, 0), "现零");
    // tick 分派（0x200）。
    assert!(occ::tick_dispatch(occ::CARGO_FLAG_UNLOADING));
    assert!(!occ::tick_dispatch(occ::CARGO_FLAG_ORDERBAND));
    // 货运接收端分派（FUN_6f587460 链式减法）。
    assert_eq!(occ::on_event_dispatch(0xd01c1), occ::OnEventArm::Slot197);
    assert_eq!(occ::on_event_dispatch(0xd01a0), occ::OnEventArm::Slot195);
    assert_eq!(
        occ::on_event_dispatch(0xd004f),
        occ::OnEventArm::DirectUnload
    );
    assert_eq!(occ::on_event_dispatch(0xd0144), occ::OnEventArm::Return1);
    assert_eq!(occ::on_event_dispatch(0xd01a2), occ::OnEventArm::Slot196);
    assert_eq!(occ::on_event_dispatch(0x1234), occ::OnEventArm::None);
}

#[test]
fn t6_layout_constants() {
    // 布局槽位钉（增补九 A／增补十 C——字节面常量自检）。
    assert_eq!(occ::CARGO_SLOT_BASE_OFF, 0x84);
    assert_eq!(occ::CARGO_SLOT_STRIDE, 0xc);
    assert_eq!(occ::CARGO_SLOT_COUNT, 10);
    assert_eq!(occ::CARGO_COUNT_BASE_OFF, 0x224);
    assert_eq!(occ::CARGO_FLAG10_BASE_OFF, 0x250);
    assert_eq!(occ::CARGO_USED_OFF, 0x74);
    assert_eq!(occ::CARGO_TOTAL_OFF, 0x7c);
    assert_eq!(occ::CARGO_TIMER_KEY, 0xd01c1);
    assert_eq!(occ::CARGO_TIMER_A_OFF, 0x278);
    assert_eq!(occ::CARGO_TIMER_B_OFF, 0x28c);
    assert_eq!(occ::HOST_ORDER_HEAD_OFF, 0x19c);
    assert_eq!(occ::ORDER_ENTRY_ID_OFF, 0x24);
    assert_eq!(occ::UNIT_POS_PAIR_OFF, 0x164);
    assert_eq!(occ::ADRO_TARGET_X_OFF, 0xf8);
    assert_eq!(occ::ADRO_TARGET_Y_OFF, 0x100);
    assert_eq!(occ::BPLY_SIZE_OFF, 0xe8);
    assert_eq!(occ::ADRO_ORDER_ID, 0xd0050);
    assert_eq!(occ::UNLOAD_ORDER_ID, 0xd004f);
    // 类常量与 statusbar 只读引用同值。
    assert_eq!(occ::COCCUP_UI_VT, 0x6f99_2fd8);
    assert_eq!(occ::COCCUP_UI_CTOR_VA, 0x6f38_3240);
    assert_eq!(occ::COCCUP_GRID_VT, 0x6f99_2f68);
    assert_eq!(occ::CELL_LIT_COLOR, 0xffff_f010);
    assert_eq!(occ::CELL_LIT_COLOR_ADDR, 0x6fb6_9bb0);
    // 槽对有效性门。
    let ok = occ::CargoSlot {
        h0: 0x1234,
        h1: 0x5678,
    };
    assert!(ok.pair_valid());
    assert!(!occ::CargoSlot::EMPTY.pair_valid());
}
