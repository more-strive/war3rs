//! E-0165 产品锚：CLoading 槽55 `FUN_6f2bd430` 残面对合（刀C）。
//!
//! 证据（`docs/evidence/e0165.md` §B2 + 摘要活档 + raw e64a 复核）：
//! - **13 顺序绑定对表**（§B2「顺序绑定勘误（对 E-0124）」：FUN_6f09ef40
//!   调用数=**13**，绑定落点 +0x188..+0x1b8 步 4 恰 13 字段；勘误 E-0124
//!   「×11」；摘要 `evidence/summaries/e0165-splash-static.txt` §⑨ 机械转录；
//!   名↔字段 = Loading.fdf 'Loading' 子树声明序，与 e0124 帧树对合〔§互证
//!   「13 绑定↔Loading.fdf 子树」〕）。顶层 'LoadingPlayerSlot' 独立帧
//!   **不入**顺序绑定（§⑨ 尾注：玩家槽数组带按名另取）。
//! - **三段非空门**（raw e64a 伪码机械形状：+0x188/+0x18c/+0x190 →
//!   +0x194/+0x198/+0x19c/+0x1a0 → +0x1a4/+0x1a8/+0x1ac/+0x1b0/+0x1b4/
//!   +0x1b8；段间任一字段空即整体短路退出）。
//! - **+0x1e4 双分支帧调用矩阵**（§B2：近战路 MeleePanel vt+0xd4 /
//!   CustomPanel vt+0xd0 / MinimapImage vt+0xd0；自定义战役路 MeleePanel
//!   vt+0xd0 / CustomPanel vt+0xd4——按 13 绑定表字段归属 + raw e64a 伪码
//!   94/95/133/137/138 行机械定案；e0165.md 正文括号内字段偏移系笔误，
//!   E-0177 勘误候选已按绑定表勘正。**形状级落地**：显/隐极性不标——
//!   E-0165 §⑥ 原口径〔vt+0xd0 显〕与 E-0177 勘误候选〔vt+0xd4=显示/
//!   0xd0=隐藏，三行为证据〕相反，归归属窗复核）。
//! - **CLoadingPlayerSlot 数组带全链**（§B2：构造 FUN_6f2eb0a0 / 容器原语
//!   FUN_6f2df750 / 消费 FUN_6f2e7960〔槽11 每帧，+0x1e4==0 门〕/ 字段
//!   四件套 +0x1c0 槽数 / +0x1c4 数组 / +0x1cc 游标 / +0x1d4 ready 计数 /
//!   +0x1d8 ready 字节流 / 槽对象玩家 id 域 +0x178 / 拆除族）。
//! - 真档对合：基档 war3.mpq `UI\FrameDef\Glue\Loading.fdf` 4114B
//!   （E-0007/E-0124 前缀 `bd3d037d8982`）+ 生效档 War3xLocal.mpq
//!   （E-0130 全哈希登记；E-0166 ⑥：20 帧声明同数）。
//!
//! LoadingBar 进度值写方=运行期（E-0165 未决③，E-0206 收窄中）——不实现
//! 不猜，本测试零进度值断言。

mod common;

use common::sha256;
use std::path::Path;
use war3::fdf::cframe::{def_node_from_tree, DefNode, FrameArena};
use war3::fdf::dfa::Dfa;
use war3::fdf::frontend;
use war3::fdf::slot55::{
    bind_loading_staged, loading_targets, loading_visibility_calls, BindEvent, LoadingVtCall,
    LOADING_STAGE_GATES, LOADING_TABLE,
};
use war3::fdf::tree::Definitions;
use war3::fdf::value::ValueFaces;
use war3::glue::overrides;
use war3::mpq::{crypt::CryptTable, Archive};
use war3::pe::PeImage;

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
/// 基档 Loading.fdf：E-0007/E-0124/E-0166 登记前缀（12 位；全哈希未登记）。
const LOADING_FDF_BASE_SHA_PREFIX: &str = "bd3d037d8982";
/// 生效档 Loading.fdf：E-0130 生效清单全哈希（War3xLocal.mpq，4114B）。
const LOADING_FDF_LOCAL_SHA256: &str =
    "ae5ed0b09aa64d9b93c55330c7dfe8d970f75d2e5f1f60bb1440653da76b4d19";
const LOADING_FDF_SIZE: usize = 4114;

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

// ─────────────────────────
// 活档锚（git 管理摘要）
// ─────────────────────────

fn splash_static() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../evidence/summaries/e0165-splash-static.txt");
    std::fs::read_to_string(&path).expect("读 E-0165 静态摘要活档（git 管理档，应在仓库内）")
}

fn raw_bridge() -> String {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../evidence/summaries/e0165-raw-bridge.txt");
    std::fs::read_to_string(&path).expect("读 E-0165 raw 桥接摘要活档（git 管理档，应在仓库内）")
}

/// 摘要 §⑨ 行式 `  +0x188 <- LoadingBackground` → (字段偏移, 名) 序。
fn parse_section9(text: &str) -> Vec<(u32, String)> {
    let mut out = Vec::new();
    let mut in_sec = false;
    for line in text.lines() {
        let t = line.trim_start();
        if t.starts_with("== ⑨") {
            in_sec = true;
            continue;
        }
        if in_sec && t.starts_with("== 断言合计") {
            break;
        }
        if !in_sec {
            continue;
        }
        let Some((off, name)) = t.split_once("<-") else {
            continue;
        };
        if let Some(hexpart) = off.trim().strip_prefix("+0x") {
            if let Ok(offset) = u32::from_str_radix(hexpart.trim(), 16) {
                out.push((offset, name.trim().to_string()));
            }
        }
    }
    out
}

/// 摘要体分类行（行首 `  0x6f2e7960` 形）整行取回。
fn bridge_line(text: &str, va: &str) -> String {
    text.lines()
        .find(|l| l.trim_start().starts_with(va))
        .unwrap_or_else(|| panic!("raw-bridge 摘要缺 {va} 行"))
        .to_string()
}

// ─────────────────────────
// 锚①：13 顺序绑定对全表
// ─────────────────────────

/// 表头三元组：屏号 1 / 类名 CLoading / 槽55 体 VA（= overrides 表同位锚，
/// e0165-a raw procedure_info：entry=0x6f2bd430 length=1448 blocks=43）。
#[test]
fn loading_table_identity() {
    assert_eq!(LOADING_TABLE.index, 1, "builders/overrides Loading 屏号");
    assert_eq!(LOADING_TABLE.class, "CLoading");
    assert_eq!(LOADING_TABLE.slot55_va, 0x6f2b_d430);
    // 跨表锚：overrides 表 Loading 槽55 同址。
    assert_eq!(
        overrides::override_va(1, 55),
        Some(LOADING_TABLE.slot55_va),
        "overrides Loading 槽55 与绑定表同 VA（E-0064 同位对表）"
    );
    assert_eq!(loading_targets::SLOT55_VA, LOADING_TABLE.slot55_va);
}

/// 13 绑定对全表：名→字段→FDF 帧类型，与摘要 §⑨ 活档逐条对合；
/// 纯查族（裸查 FUN_6f09ef40）——全表零事件 id/零使能位/零注册通道
/// （CLoading 无按钮，§B2 装载体无 FUN_6f0bf020/0x6f0ac5f0 站点）。
#[test]
fn loading_table_thirteen_pairs_match_summary() {
    let summary_pairs = parse_section9(&splash_static());
    assert_eq!(
        summary_pairs.len(),
        13,
        "摘要 §⑨ = 13 对（勘误 E-0124「×11」）"
    );

    let expanded: Vec<_> = LOADING_TABLE.rows.iter().flat_map(|r| r.expand()).collect();
    assert_eq!(expanded.len(), 13, "产品表展开 = 13 行");
    for (row, (off, name)) in expanded.iter().zip(summary_pairs.iter()) {
        assert_eq!(row.name, *name, "名序对合（声明序=绑定序）");
        assert_eq!(
            row.field,
            Some(*off),
            "{name} → +{off:#x}（e0165.md §B2 顺序绑定）"
        );
        assert_eq!(row.event, None, "纯查族无事件");
        assert!(!row.enable_gate, "无使能位");
        assert!(!row.column_channel, "无注册通道");
    }
    // 字段区间 +0x188..+0x1b8 步 4 恰 13 槽位（§B2 机械事实）。
    for (i, row) in expanded.iter().enumerate() {
        assert_eq!(
            row.field,
            Some(0x188 + 4 * i as u32),
            "第 {i} 绑定步 4 连续"
        );
    }
    // 顶层 'LoadingPlayerSlot' 不入顺序绑定（§⑨ 尾注）。
    assert!(expanded
        .iter()
        .all(|r| !r.name.starts_with("LoadingPlayerSlot")));
}

/// 名→FDF 帧类型（e0124 帧树 ②：SPRITE×3/FRAME×3/TEXT×7）。
#[test]
fn loading_table_kinds() {
    let expected = [
        ("LoadingBackground", "SPRITE"),
        ("LoadingBar", "SPRITE"),
        ("LoadingBarText", "TEXT"),
        ("LoadingCustomPanel", "FRAME"),
        ("LoadingTitleText", "TEXT"),
        ("LoadingSubtitleText", "TEXT"),
        ("LoadingText", "TEXT"),
        ("LoadingMeleePanel", "FRAME"),
        ("MinimapImage", "SPRITE"),
        ("LoadingMeleeMapName", "TEXT"),
        ("LoadingMeleeGameTypeLabel", "TEXT"),
        ("LoadingMeleeGameTypeValue", "TEXT"),
        ("LoadingMeleePlayerContainer", "FRAME"),
    ];
    let expanded: Vec<_> = LOADING_TABLE.rows.iter().flat_map(|r| r.expand()).collect();
    for (row, (name, kind)) in expanded.iter().zip(expected.iter()) {
        assert_eq!((row.name.as_str(), row.kind.as_str()), (*name, *kind));
    }
}

// ─────────────────────────
// 锚②：三段非空门 + 分段执行
// ─────────────────────────

/// 门分区：3/4/6 三段拼起来恰为 13 字段原序（raw e64a 伪码 46/60-61/75-77 行）。
#[test]
fn loading_stage_gates_partition() {
    assert_eq!(LOADING_STAGE_GATES.len(), 3);
    let gates_flat: Vec<u32> = LOADING_STAGE_GATES.concat();
    assert_eq!(gates_flat.len(), 13);
    for (i, off) in gates_flat.iter().enumerate() {
        assert_eq!(*off, 0x188 + 4 * i as u32);
    }
    assert_eq!(LOADING_STAGE_GATES[0], &[0x188, 0x18c, 0x190]);
    assert_eq!(LOADING_STAGE_GATES[1], &[0x194, 0x198, 0x19c, 0x1a0]);
    assert_eq!(
        LOADING_STAGE_GATES[2],
        &[0x1a4, 0x1a8, 0x1ac, 0x1b0, 0x1b4, 0x1b8]
    );
}

fn loading_arena_with(skip: &[&str]) -> FrameArena {
    let names_kinds = [
        ("LoadingBackground", "SPRITE"),
        ("LoadingBar", "SPRITE"),
        ("LoadingBarText", "TEXT"),
        ("LoadingCustomPanel", "FRAME"),
        ("LoadingTitleText", "TEXT"),
        ("LoadingSubtitleText", "TEXT"),
        ("LoadingText", "TEXT"),
        ("LoadingMeleePanel", "FRAME"),
        ("MinimapImage", "SPRITE"),
        ("LoadingMeleeMapName", "TEXT"),
        ("LoadingMeleeGameTypeLabel", "TEXT"),
        ("LoadingMeleeGameTypeValue", "TEXT"),
        ("LoadingMeleePlayerContainer", "FRAME"),
    ];
    let mut arena = FrameArena::new();
    let defs = DefNode {
        fdf_kind: Some("FRAME".into()),
        tree_id: None,
        name: Some("Loading".into()),
        children: names_kinds
            .iter()
            .filter(|(n, _)| !skip.contains(n))
            .map(|(n, k)| DefNode {
                fdf_kind: Some((*k).into()),
                tree_id: None,
                name: Some((*n).to_string()),
                children: vec![],
            })
            .collect(),
    };
    let _root = arena.build_from_defs(&defs);
    arena
}

/// 全名在树：13 全绑（FUN_6f2bd430 全通过三门的完整装载形态）。
#[test]
fn bind_loading_staged_full() {
    let mut arena = loading_arena_with(&[]);
    let mut domain = war3::fdf::slot55::FieldDomain::new();
    let out = bind_loading_staged(&mut domain, &mut arena);
    assert_eq!(domain.bound_count(), 13, "13 字段全挂");
    assert_eq!(
        out.iter()
            .filter(|e| matches!(e, BindEvent::FieldAttached { .. }))
            .count(),
        13
    );
    assert_eq!(
        out.iter()
            .filter(|e| matches!(e, BindEvent::NameMissed { .. }))
            .count(),
        0
    );
    // 首末对抽查（绑定序=声明序）。
    let first = out.iter().find_map(|e| match e {
        BindEvent::FieldAttached { name, offset, .. } => Some((name.clone(), *offset)),
        _ => None,
    });
    assert_eq!(
        first,
        Some(("LoadingBackground".into(), 0x188)),
        "首绑=LoadingBackground→+0x188"
    );
    assert_eq!(
        domain.get(0x1b8).is_some(),
        true,
        "末绑 LoadingMeleePlayerContainer"
    );
}

/// 门短路形状：段内查名返 0 → 该段后的段不再尝试（原版：字段写 0 → 门见 0
/// 整体退出）。
#[test]
fn bind_loading_staged_gate_short_circuit() {
    // 段2 缺 LoadingTitleText（+0x198）：段1 3 绑全成、段2 绑 3/4、段3 零尝试。
    let mut arena = loading_arena_with(&["LoadingTitleText"]);
    let mut domain = war3::fdf::slot55::FieldDomain::new();
    let out = bind_loading_staged(&mut domain, &mut arena);
    assert_eq!(domain.bound_count(), 6, "段1 3 + 段2 3（TitleText 空门）");
    let missed: Vec<&str> = out
        .iter()
        .filter_map(|e| match e {
            BindEvent::NameMissed { name } => Some(name.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(missed, ["LoadingTitleText"]);
    assert!(domain.get(0x1a4).is_none(), "段3 未尝试（MeleePanel 不绑）");

    // 段1 缺 LoadingBar（+0x18c）：仅段1 尝试，段2/段3 零尝试。
    let mut arena = loading_arena_with(&["LoadingBar"]);
    let mut domain = war3::fdf::slot55::FieldDomain::new();
    let _ = bind_loading_staged(&mut domain, &mut arena);
    assert_eq!(domain.bound_count(), 2, "段1 内 2 绑（Bar 空门）");
    assert!(domain.get(0x194).is_none(), "段2 未尝试");
}

// ─────────────────────────
// 锚③：+0x1e4 双分支矩阵（形状级）
// ─────────────────────────

/// 矩阵形状（raw e64a 伪码定案；极性不落——E-0177 勘误候选归归属窗）：
/// 近战路 MeleePanel(0xd4)→CustomPanel(0xd0)→MinimapImage(0xd0)；
/// 自定义路 MeleePanel(0xd0)→CustomPanel(0xd4)。
#[test]
fn visibility_matrix_shape() {
    let melee = loading_visibility_calls(false);
    assert_eq!(
        melee,
        &[
            LoadingVtCall {
                name: "LoadingMeleePanel",
                field: 0x1a4,
                vt_off: 0xd4,
            },
            LoadingVtCall {
                name: "LoadingCustomPanel",
                field: 0x194,
                vt_off: 0xd0,
            },
            LoadingVtCall {
                name: "MinimapImage",
                field: 0x1a8,
                vt_off: 0xd0,
            },
        ],
        "近战支路（+0x1e4==0）调用序〔e0165.md §B2 矩阵，字段归属按 13 绑定表勘正〕"
    );
    let custom = loading_visibility_calls(true);
    assert_eq!(
        custom,
        &[
            LoadingVtCall {
                name: "LoadingMeleePanel",
                field: 0x1a4,
                vt_off: 0xd0,
            },
            LoadingVtCall {
                name: "LoadingCustomPanel",
                field: 0x194,
                vt_off: 0xd4,
            },
        ],
        "自定义/战役支路（+0x1e4!=0）：d4/d0 对换，无 MinimapImage 调用"
    );
    // 两支路调用名域 ⊆ 13 绑定表（矩阵作用帧均为已绑字段）。
    let expanded: Vec<_> = LOADING_TABLE.rows.iter().flat_map(|r| r.expand()).collect();
    for call in loading_visibility_calls(false)
        .iter()
        .chain(loading_visibility_calls(true))
    {
        assert_eq!(
            expanded
                .iter()
                .find(|r| r.field == Some(call.field))
                .map(|r| r.name.as_str()),
            Some(call.name),
            "矩阵帧 {} 与绑定表 +{:#x} 对合",
            call.name,
            call.field
        );
    }
    // 旗标写方锚（§B2：FUN_6f76e060(0,0,0)!=0 → 路径缓冲判定 → this+0x1e4）。
    assert_eq!(loading_targets::OFF_CUSTOM_PRESENT, 0x1e4);
    assert_eq!(loading_targets::CUSTOM_PRESENT_WRITER, 0x6f76_e060);
}

// ─────────────────────────
// 锚④：CLoadingPlayerSlot 数组带全链事实
// ─────────────────────────

/// 数组带 VA 锚 + 字段四件套 + 拆除族（e0165.md §B2 数组带全链；
/// 消费体/构造体行与 raw-bridge 摘要活档对合）。
#[test]
fn player_slot_band_facts_match_bridge_summary() {
    let bridge = raw_bridge();
    // 消费体行：+0x1e4==0 门；+0x1cc 游标 < +0x1d4 计数：ready 字节流
    // +0x1d8[i] 与各槽 +0x178 id 匹配→FUN_6f2e8b10(1)。
    let consumer = bridge_line(&bridge, "0x6f2e7960");
    for needle in [
        "+0x1e4==0",
        "+0x1cc 游标 < +0x1d4 计数",
        "+0x1d8[i]",
        "+0x178",
        "FUN_6f2e8b10(1)",
    ] {
        assert!(
            consumer.contains(needle),
            "消费体行缺「{needle}」：{consumer}"
        );
    }
    // 构造体行：扩容 count+0xc + 逐槽 ctor FUN_6f2a7bb0。
    let band = bridge_line(&bridge, "0x6f2eb0a0");
    assert!(
        band.contains("扩容 count+0xc"),
        "构造体行缺扩容 slack：{band}"
    );
    assert!(band.contains("FUN_6f2a7bb0"), "构造体行缺槽 ctor：{band}");
    // 删除析构行：+0x1d8 tag 'E_' 与 +0x1c4 数组释放。
    let dtor = bridge_line(&bridge, "0x6f2ab678");
    assert!(
        dtor.contains("+0x1d8 tag 'E_'") && dtor.contains("+0x1c4 tag '.PAVCLoadingPlayerSlot@@'"),
        "删除析构行缺两 tag 释放：{dtor}"
    );

    // 产品常量与证据对合。
    use war3::fdf::slot55::loading_targets as t;
    assert_eq!(t::BAND_CTOR, 0x6f2e_b0a0, "数组带构造体");
    assert_eq!(t::PLAYER_SLOT_CTOR, 0x6f2a_7bb0, "CLoadingPlayerSlot ctor");
    assert_eq!(
        t::PLAYER_SLOT_VT,
        0x6f98_3570,
        "CLoadingPlayerSlot::vftable"
    );
    assert_eq!(
        t::CONTAINER_GROW,
        0x6f2d_f750,
        "扩容原语（realloc→alloc 回退）"
    );
    assert_eq!(t::CONSUMER_EVERY_FRAME, 0x6f2e_7960, "槽11 每帧消费体");
    assert_eq!(t::READY_HIGHLIGHT, 0x6f2e_8b10, "就绪高亮体");
    assert_eq!(t::RTTI_TAG_VA, 0x6fb8_9d48, "new[] tag 串地址");
    assert_eq!(t::RTTI_TAG, ".PAVCLoadingPlayerSlot@@");
    assert_eq!(t::GROW_SLACK, 0xc, "扩容余量 count+0xc");
    // 字段四件套+1（E-0064 字段面至此全部有名）。
    assert_eq!(t::OFF_SLOT_COUNT, 0x1c0, "槽数");
    assert_eq!(t::OFF_SLOT_ARRAY, 0x1c4, "数组");
    assert_eq!(t::OFF_READY_CURSOR, 0x1cc, "游标");
    assert_eq!(t::OFF_READY_COUNT, 0x1d4, "ready 计数");
    assert_eq!(t::OFF_READY_STREAM, 0x1d8, "ready 字节流");
    assert_eq!(t::SLOT_PLAYER_ID, 0x178, "槽对象玩家 id 域");
    // 拆除族。
    assert_eq!(t::CLOADING_DTOR_DEL, 0x6f2a_b620);
    assert_eq!(t::HOLDER_DTOR_DEL, 0x6f2a_d1e0);
    assert_eq!(t::HOLDER_CLEAR, 0x6f2b_1190);
    assert_eq!(
        t::ARRAY_DELETE_THUNKS,
        [0x6f2a_9780, 0x6f2a_9de0],
        "两 23B 数组删除小体（零桥字节定案）"
    );
    // 观察者计数：raw/摘要=FUN_6f039860（e0165.md 正文「6f039660」为笔误，
    // 与 E-0196/E-0213 观察者族同址互证）。
    assert_eq!(t::OBSERVER_COUNT, 0x6f03_9860);
}

// ─────────────────────────
// 锚⑤：真档对合（war3.mpq 基档 + War3xLocal 生效档）
// ─────────────────────────

fn game_grammar() -> (Dfa, ValueFaces) {
    let p = Path::new(INSTALL).join("Game.dll");
    let bytes = std::fs::read(&p).expect("读 Game.dll");
    assert_eq!(
        hex(&sha256(&bytes)),
        GAME_DLL_SHA256,
        "Game.dll 哈希与 E-0165 登记目标不符"
    );
    let pe = PeImage::parse(&bytes).expect("Game.dll PE 解析");
    (
        Dfa::from_pe(&pe).expect("DFA"),
        ValueFaces::from_pe(&pe).expect("ValueFaces"),
    )
}

/// 基档 Loading.fdf（E-0124 帧树锚定档）。
fn loading_fdf_base() -> Vec<u8> {
    let mut archive = Archive::open(&Path::new(INSTALL).join("war3.mpq")).expect("war3.mpq");
    let crypt = CryptTable::new();
    archive
        .read_file(&crypt, b"UI\\FrameDef\\Glue\\Loading.fdf")
        .expect("基档 Loading.fdf")
}

/// 文档序递归收集 Frame 声明 (类型, 名)。
fn walk_frame_decls(doc: &war3::fdf::Document) -> Vec<(String, String)> {
    use war3::fdf::{Entry, Stmt};
    fn block(b: &war3::fdf::Block, out: &mut Vec<(String, String)>) {
        for e in &b.entries {
            match e {
                Entry::Frame(f) => {
                    out.push((f.kind.clone(), f.name.clone()));
                    block(&f.body, out);
                }
                Entry::Element(el) => block(&el.body, out),
                Entry::Layer { body, .. } => block(body, out),
                Entry::Property { .. } => {}
            }
        }
    }
    let mut out = Vec::new();
    for s in &doc.stmts {
        match s {
            Stmt::Frame(f) => {
                out.push((f.kind.clone(), f.name.clone()));
                block(&f.body, &mut out);
            }
            Stmt::Template(el) => block(&el.body, &mut out),
            _ => {}
        }
    }
    out
}

/// 顶层帧对（'Loading' + 'LoadingPlayerSlot'，e0124 帧树：深度 {0:2}）。
fn top_level_frames(doc: &war3::fdf::Document) -> Vec<(String, String)> {
    use war3::fdf::Stmt;
    doc.stmts
        .iter()
        .filter_map(|s| match s {
            Stmt::Frame(f) => Some((f.kind.clone(), f.name.clone())),
            _ => None,
        })
        .collect()
}

/// 基档：4114B/哈希前缀；'Loading' 子树 13 声明序=绑定表原序；
/// LoadingPlayerSlot 顶层独立帧（子树 5 声明，不入绑定）；全档 20 声明。
#[test]
fn base_loading_fdf_subtree_order_matches_table() {
    let (dfa, _faces) = game_grammar();
    let data = loading_fdf_base();
    assert_eq!(data.len(), LOADING_FDF_SIZE, "E-0007/E-0124 尺寸");
    assert!(
        hex(&sha256(&data)).starts_with(LOADING_FDF_BASE_SHA_PREFIX),
        "基档哈希前缀（E-0007 12 位登记）"
    );
    let doc = frontend::parse(&dfa, &data).expect("基档 Loading.fdf 解析");

    let tops = top_level_frames(&doc);
    assert_eq!(
        tops,
        vec![
            ("FRAME".to_string(), "Loading".to_string()),
            ("FRAME".to_string(), "LoadingPlayerSlot".to_string())
        ],
        "两顶层帧（e0124 帧树 ②）"
    );

    let all = walk_frame_decls(&doc);
    assert_eq!(all.len(), 20, "帧声明总数 20（深度分布 {{0:2,1:6,2:12}}）");
    // 'Loading' 子树（含根）= 前 14 条声明；其后为 LoadingPlayerSlot 子树 6 条。
    let loading_subtree = &all[..14];
    let lps_subtree = &all[14..];
    assert_eq!(
        loading_subtree[0],
        ("FRAME".to_string(), "Loading".to_string())
    );
    assert_eq!(
        lps_subtree[0],
        ("FRAME".to_string(), "LoadingPlayerSlot".to_string())
    );

    // 13 绑定对：名序与（名, 类型）逐条对合。
    let expanded: Vec<_> = LOADING_TABLE.rows.iter().flat_map(|r| r.expand()).collect();
    for (row, (kind, name)) in expanded.iter().zip(loading_subtree[1..].iter()) {
        assert_eq!(row.name, *name, "基档声明序=绑定序");
        assert_eq!(row.kind, *kind, "{name} 帧类型");
    }
    // LoadingPlayerSlot 子树 5 后代（e0124 帧树：HIGHLIGHT/BACKDROP/3 TEXT）。
    let lps_descendants: Vec<&str> = lps_subtree[1..].iter().map(|(_, n)| n.as_str()).collect();
    assert_eq!(
        lps_descendants,
        [
            "LoadingPlayerSlotReadyHighlight",
            "LoadingPlayerSlotBackdrop",
            "LoadingPlayerSlotLevel",
            "LoadingPlayerSlotName",
            "LoadingPlayerSlotRace"
        ]
    );
}

/// 生效档 War3xLocal（E-0130 全哈希；E-0166 ⑥ 同帧数）：顶层对与
/// 'Loading' 子树 13 名序与基档一致。
#[test]
fn effective_loading_fdf_same_declaration_order() {
    let (dfa, _faces) = game_grammar();
    let p = Path::new(INSTALL).join("War3xLocal.mpq");
    let mut archive = Archive::open(&p).expect("War3xLocal.mpq");
    let crypt = CryptTable::new();
    let data = archive
        .read_file(&crypt, b"UI\\FrameDef\\Glue\\Loading.fdf")
        .expect("生效档 Loading.fdf（explode 扇区，E-0166 ⑥ 工具注记）");
    assert_eq!(data.len(), LOADING_FDF_SIZE, "生效档同长 4114B");
    assert_eq!(
        hex(&sha256(&data)),
        LOADING_FDF_LOCAL_SHA256,
        "E-0130 生效清单全哈希"
    );
    let doc = frontend::parse(&dfa, &data).expect("生效档解析");
    let all = walk_frame_decls(&doc);
    assert_eq!(all.len(), 20, "E-0166 ⑥：20 帧声明同数");

    // 基档 vs 生效档：声明名序全同（本测试现场对合——E-0165 绑定↔语料
    // 链两档通吃；逐行字节差异归 E-0166 未决⑥ 语料窗，不在此断言）。
    let base = {
        let base_data = loading_fdf_base();
        let base_doc = frontend::parse(&dfa, &base_data).expect("基档再解析");
        walk_frame_decls(&base_doc)
    };
    let names = |decls: &Vec<(String, String)>| -> Vec<String> {
        decls.iter().map(|(_, n)| n.clone()).collect()
    };
    assert_eq!(names(&all), names(&base), "两档声明名序全同");

    // 13 绑定对与生效档声明序亦逐一成立。
    let expanded: Vec<_> = LOADING_TABLE.rows.iter().flat_map(|r| r.expand()).collect();
    for (row, (kind, name)) in expanded.iter().zip(all[1..14].iter()) {
        assert_eq!(row.name, *name);
        assert_eq!(row.kind, *kind);
    }
}

/// 全链：真档帧树（TreeCompiler 含 StandardTemplates）→ staged 绑定 13 全中。
#[test]
fn real_tree_staged_bind_all_thirteen() {
    let (dfa, faces) = game_grammar();
    let crypt = CryptTable::new();
    let mut archive = Archive::open(&Path::new(INSTALL).join("war3.mpq")).expect("war3.mpq");
    let toc = archive
        .read_file(&crypt, b"UI\\FrameDef\\FrameDef.toc")
        .expect("FrameDef.toc");
    let mut paths: Vec<String> = std::str::from_utf8(&toc)
        .expect("TOC UTF-8")
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    assert_eq!(paths.len(), 63, "E-0010 TOC 项数");
    paths.extend(
        [
            "UI\\FrameDef\\Glue\\StandardTemplates.fdf",
            "UI\\FrameDef\\Glue\\BattleNetTemplates.fdf",
            "UI\\FrameDef\\UI\\EscMenuTemplates.fdf",
        ]
        .map(str::to_owned),
    );
    let defs = Definitions::from_archive(&mut archive, &crypt, &paths).expect("语料装载");
    assert_eq!(defs.sources().len(), 66);
    let compiler = defs.compiler().expect("编译器");
    let tree = compiler
        .build("Loading", &dfa, &faces)
        .expect("Loading 定义树");
    let node = def_node_from_tree(&tree, tree.root());
    let mut arena = FrameArena::new();
    let _root = arena.build_from_defs(&node);
    let mut domain = war3::fdf::slot55::FieldDomain::new();
    let out = bind_loading_staged(&mut domain, &mut arena);
    assert_eq!(domain.bound_count(), 13, "真档 13 名全解析（三门全过）");
    assert_eq!(
        out.iter()
            .filter(|e| matches!(e, BindEvent::NameMissed { .. }))
            .count(),
        0
    );
}
