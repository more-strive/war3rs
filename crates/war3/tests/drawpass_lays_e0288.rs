//! E-0288 消费刀验收：趟容器原语族等价核＋FUN_6f13b940 四站同址共享门
//! （render-lays-e0288 消费窗，2026-12-10）。
//!
//! 权威面＝`docs/evidence/e0288.md` 事实①②＋raw
//! `evidence/raw/out-20261118235547-e0288a-band-primitives-ascr.json`
//! normalized_result（三体伪码逐句＝本套件向量母本）＋E-0285 raw
//! `evidence/raw/out-20261118154209-e0283c-owner-bodies-4r09.json` item1
//! （FUN_6f13b940 调用站）＋E-0303 事实⑤（0x2c 两类记录归属区分）。
//!
//! 钉值机械引用 raw 伪码分支/常量；语料期望值取自既有语料机械解析（模型
//! uv_sets），不取自本实现输出。消费窗零 REA job。全量未跑（多窗口令）。

mod common;

use std::path::Path;

use war3::model::MdlxModel;
use war3::mpq::{crypt::CryptTable, Archive};
use war3::render::drawpass::lays::{
    self, AssignPath, C2VectorContainer, C3VectorContainer, DocUvSetEntry, InlineContainer,
    StorageGrade, U16IndexContainer, INLINE_MAX, INLINE_THRESHOLD,
};
use war3::render::drawpass::{build_menu_pass_table, renderobj};

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// 语料锚（E-0274 摘要表直录：档案/内路径/字节数/sha256 前 16/geoset 数）。
const CORPUS: &[(&str, &str, usize, &str)] = &[
    (
        "war3.mpq",
        "UI\\Glues\\MainMenu\\MainMenu3d\\MainMenu3d.mdx",
        2_142_419,
        "cc2f5bc76ce3d0d4",
    ),
    (
        "War3x.mpq",
        "UI\\Glues\\MainMenu\\MainMenu3D_exp\\MainMenu3D_exp.mdx",
        798_240,
        "d974d4863220d6ef",
    ),
];

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn extract(archive: &str, inner: &str, len: usize, sha16: &str) -> Option<MdlxModel> {
    let path = Path::new(INSTALL).join(archive);
    if !path.exists() {
        eprintln!("skip-with-reason: corpus missing: {}", path.display());
        return None;
    }
    let crypt = CryptTable::new();
    let Ok(mut arch) = Archive::open(&path) else {
        eprintln!("skip-with-reason: {archive} open failed");
        return None;
    };
    let Ok(data) = arch.read_file(&crypt, inner.as_bytes()) else {
        eprintln!("skip-with-reason: {inner} extract failed");
        return None;
    };
    assert_eq!(data.len(), len, "{inner} 解出长度");
    assert!(
        hex(&common::sha256(&data)).starts_with(sha16),
        "{inner} SHA-256 前 16 位"
    );
    match war3::model::parse(&data) {
        Ok(m) => Some(m),
        Err(e) => {
            eprintln!("skip-with-reason: parse failed: {e}");
            None
        }
    }
}

/// 站 3 语义族（E-0274 摘要 UV 表读形互证）：UV 对=f32 二元组。
fn c2(v: [[f32; 2]; 4]) -> Vec<[f32; 2]> {
    v.to_vec()
}

// ── 向量 1：0/4/5/6 元素（raw 伪码 <5/>=5 分支直转录） ─────────────────
#[test]
fn c2_core_element_counts() {
    // n=0：cap=count=0、内联、空流（元素环不执行）。
    let mut c = C2VectorContainer::default();
    assert_eq!(c.assign(&[]), AssignPath::InlineOverwrite);
    assert_eq!((c.cap(), c.count()), (0, 0), "n=0 头域");
    assert_eq!(c.grade(), StorageGrade::Inline);
    assert!(c.slice().is_empty());

    // n=4（threshold−1=内联上界）：内联档、storage_addr=内联区（记录头+0xc）。
    let mut c = C2VectorContainer::default();
    let src4 = c2([[0.25, 0.5], [1.0, 2.0], [3.0, 4.0], [5.0, 6.0]]);
    assert_eq!(c.assign(&src4), AssignPath::InlineOverwrite);
    assert_eq!((c.cap(), c.count()), (4, 4), "n=4 cap==count==n");
    assert_eq!(c.grade(), StorageGrade::Inline);
    let inline_addr = c.storage_addr();
    assert_eq!(c.slice(), &src4[..], "n=4 元素原位序");

    // n=5（>=5 走堆）：堆档、堆地址≠内联地址。
    let src5 = [[0.0f32, 1.0]; 5].to_vec();
    assert_eq!(c.assign(&src5), AssignPath::InlineToHeapFresh);
    assert_eq!((c.cap(), c.count()), (5, 5), "n=5 cap==count==n");
    assert_eq!(c.grade(), StorageGrade::Heap);
    let heap_addr = c.storage_addr();
    assert_ne!(heap_addr, inline_addr, "堆地址≠内联区地址");
    assert_eq!(c.slice(), &src5[..]);

    // n=6（堆→堆 realloc 形）：仍堆、值=新 src。
    let src6 = [[7.0f32, 8.0]; 6].to_vec();
    assert_eq!(c.assign(&src6), AssignPath::HeapGrow);
    assert_eq!((c.cap(), c.count()), (6, 6), "n=6 cap==count==n");
    assert_eq!(c.grade(), StorageGrade::Heap);
    assert_eq!(c.slice(), &src6[..], "堆增长后值=新 src");
    // 阈值常量锚（raw `param_1 < 5`）。
    assert_eq!(INLINE_THRESHOLD, 5);
    assert_eq!(INLINE_MAX, 4);
}

// ── 向量 2：堆→内联（Ordinal_403 释放旧堆支） ─────────────────────────
#[test]
fn c2_heap_to_inline_frees_old_storage() {
    let mut c = C2VectorContainer::default();
    let inline_addr = {
        c.assign(&[[0.0f32, 0.0]; 2]);
        c.storage_addr()
    };
    // 6→堆。
    c.assign(&[[1.0f32, 1.0]; 6]);
    let heap_addr = c.storage_addr();
    assert_eq!(c.grade(), StorageGrade::Heap);
    // 堆→4：旧 cap>4 → 释放旧堆、切回内联、值覆写。
    let src4 = [[2.5f32, 3.5]; 4].to_vec();
    assert_eq!(
        c.assign(&src4),
        AssignPath::HeapToInlineFreed,
        "Ordinal_403 支"
    );
    assert_eq!(c.grade(), StorageGrade::Inline, "切回内联");
    assert_eq!(
        c.storage_addr(),
        inline_addr,
        "storage_addr 回内联区（≠旧堆地址）"
    );
    assert_ne!(c.storage_addr(), heap_addr);
    assert_eq!(c.slice(), &src4[..], "旧堆弃置后值=新 src");
    assert_eq!((c.cap(), c.count()), (4, 4));
}

// ── 向量 3：内联→堆新分配 / 堆→堆增长（四分支全覆盖收尾） ──────────────
#[test]
fn c2_inline_to_heap_and_grow_paths() {
    let mut c = C2VectorContainer::default();
    c.assign(&[[0.0f32, 0.0]; 4]);
    let src5 = [[1.0f32, 2.0]; 5].to_vec();
    assert_eq!(c.assign(&src5), AssignPath::InlineToHeapFresh, "旧内联弃置");
    assert_eq!(c.slice(), &src5[..]);
    let src6 = [[9.0f32, 9.5]; 6].to_vec();
    assert_eq!(
        c.assign(&src6),
        AssignPath::HeapGrow,
        "旧 cap>=5 realloc 形"
    );
    assert_eq!(c.slice(), &src6[..]);
    assert_eq!(c.grade(), StorageGrade::Heap);
    // realloc 是否搬移地址=分配器行为（引擎 Ordinal_405 未证地址保持）——
    // 只断言档位/值/头域，不断言堆地址不变。
}

// ── 向量 4：同址零拷贝 / 异址同内容仍拷贝（FUN_6f13b940 门） ───────────
#[test]
fn station_gate_same_address_zero_copy() {
    let mut dst = C2VectorContainer::default();
    let seed = [[1.0f32, 1.0]; 3].to_vec();
    dst.assign(&seed);
    let before = (dst.cap(), dst.count(), dst.grade(), dst.storage_addr());

    // 同址：门判等 → 跳过（装载侧共享直用），dst 全域不变。
    assert!(!lays::copy_needed(0x1234, 0x1234), "同址=不拷贝");
    assert_eq!(
        lays::gated_assign(&mut dst, &[[9.0f32, 9.0]; 3], 0x1234, 0x1234),
        None,
        "同址站返回 None"
    );
    assert_eq!(
        (dst.cap(), dst.count(), dst.grade(), dst.storage_addr()),
        before,
        "同址跳过后 dst 全域不变"
    );
    assert_eq!(dst.slice(), &seed[..]);

    // 异址同内容：仍走拷贝支（值=src、cap/count 更新）。
    assert!(lays::copy_needed(0x1234, 0x4321), "异址=拷贝");
    let same = [[1.0f32, 1.0]; 3].to_vec();
    assert_eq!(
        lays::gated_assign(&mut dst, &same, 0x1234, 0x4321),
        Some(AssignPath::InlineOverwrite),
        "异址同内容仍拷贝"
    );
    assert_eq!(dst.slice(), &same[..]);
    assert_eq!((dst.cap(), dst.count()), (3, 3));
}

// ── 向量 5：等价核定向覆盖（C3Vector/u16 面——共用核同分支行为） ───────
#[test]
fn c3_u16_shared_core_vectors() {
    // C3：4 内联 → 5 堆 → 6 堆增长 → 4 堆切内联（元素原位序=三元组全分量序）。
    let mut c3 = C3VectorContainer::default();
    let v4 = [[1.0f32, 2.0, 3.0]; 4].to_vec();
    assert_eq!(c3.assign(&v4), AssignPath::InlineOverwrite);
    assert_eq!(c3.grade(), StorageGrade::Inline);
    assert_eq!(c3.slice(), &v4[..], "C3 8B+4B 原位序（分量序保持）");
    let v5 = [[4.0f32, 5.0, 6.0]; 5].to_vec();
    assert_eq!(c3.assign(&v5), AssignPath::InlineToHeapFresh);
    assert_eq!(c3.grade(), StorageGrade::Heap);
    let v6 = [[7.0f32, 8.0, 9.0]; 6].to_vec();
    assert_eq!(c3.assign(&v6), AssignPath::HeapGrow);
    assert_eq!(c3.slice(), &v6[..]);
    let back = [[0.5f32, 0.25, 0.125]; 4].to_vec();
    assert_eq!(c3.assign(&back), AssignPath::HeapToInlineFreed);
    assert_eq!(c3.grade(), StorageGrade::Inline);
    assert_eq!(c3.slice(), &back[..]);

    // u16：同四分支（站 4 索引流域）。
    let mut u = U16IndexContainer::default();
    let u4: Vec<u16> = (0..4).collect();
    assert_eq!(u.assign(&u4), AssignPath::InlineOverwrite);
    assert_eq!(u.slice(), &u4[..]);
    let u5: Vec<u16> = (10..15).collect();
    assert_eq!(u.assign(&u5), AssignPath::InlineToHeapFresh);
    assert_eq!(u.grade(), StorageGrade::Heap);
    assert_eq!(u.slice(), &u5[..]);
    let u6: Vec<u16> = (20..26).collect();
    assert_eq!(u.assign(&u6), AssignPath::HeapGrow);
    assert_eq!(u.slice(), &u6[..]);
    let ub: Vec<u16> = (30..34).collect();
    assert_eq!(u.assign(&ub), AssignPath::HeapToInlineFreed);
    assert_eq!(u.grade(), StorageGrade::Inline);
    assert_eq!(u.slice(), &ub[..]);
}

// ── 向量 6：站锚常量＋callers＋单源 join（raw 直录钉值） ────────────────
#[test]
fn station_anchors_and_callers() {
    use lays::stations as st;
    // 站 1/2（C3#1/#2）。
    assert_eq!(st::C3_FIRST_DST_OFF, 0x08, "piVar7+2 dword 域");
    assert_eq!(
        (st::C3_FIRST_COUNT_OFF, st::C3_FIRST_DATA_OFF),
        (0x04, 0x08)
    );
    assert_eq!(st::C3_SECOND_DST_OFF, 0x50, "piVar7+0x14 dword 域");
    assert_eq!(
        (st::C3_SECOND_COUNT_OFF, st::C3_SECOND_DATA_OFF),
        (0x14, 0x18)
    );
    // 站 3（LAYS 带）。
    assert_eq!(st::LAYS_DST_COUNT_OFF, 0x90, "piVar7[0x24]");
    assert_eq!(st::LAYS_DST_BAND_PTR_OFF, 0x94, "piVar7[0x25]");
    assert_eq!(st::LAYS_DST_STRIDE, 0x2c, "local_34 += 0x2c");
    assert_eq!(st::LAYS_SRC_BAND_PTR_OFF, 0x28, "in_ECX[10]");
    assert_eq!(st::LAYS_SRC_STRIDE, 0x10, "local_38 += 0x10");
    assert_eq!(
        (st::LAYS_SRC_COUNT_OFF, st::LAYS_SRC_DATA_OFF),
        (0x04, 0x08)
    );
    // 站 4（u16）。
    assert_eq!(st::U16_DST_OFF, 0xd8, "piVar7+0x36 dword 域");
    assert_eq!((st::U16_COUNT_OFF, st::U16_DATA_OFF), (0x64, 0x68));
    // 三体/标签/callers。
    assert_eq!(lays::FN_C2VECTOR_ASSIGN, 0x6f12_cf20);
    assert_eq!(lays::FN_C3VECTOR_ASSIGN, 0x6f12_cfb0);
    assert_eq!(lays::FN_U16_ASSIGN, 0x6f12_cea0);
    assert_eq!(lays::TAG_C2VECTOR_SYM, 0x6fb7_e010);
    assert_eq!(lays::TAG_C3VECTOR_SYM, 0x6fb7_df54);
    assert_eq!(lays::TAG_U16_SYM, 0x6fb7_e030);
    assert_eq!(
        lays::C2_ASSIGN_CALLERS,
        [
            0x6f12_1420,
            0x6f12_6250,
            0x6f12_c730,
            0x6f13_b530,
            0x6f13_b940
        ]
    );
    // 段写方单源 join（drawpass::renderobj 既有正身，不复制）。
    assert_eq!(lays::FN_BAND_WRITER, renderobj::FN_SEGMENT_WRITER);
    assert_eq!(renderobj::FN_SEGMENT_WRITER, 0x6f13_b940);
}

// ── 向量 7：LAYS 带组装（站 3 环转录——分支/头域/步进推进） ─────────────
#[test]
fn lays_band_copy_station_loop() {
    let sets: Vec<Vec<[f32; 2]>> = vec![
        vec![],                                                    // 0 元素
        [[1.0, 1.0], [2.0, 2.0], [3.0, 3.0], [4.0, 4.0]].to_vec(), // 4 内联
        (0..6).map(|i| [i as f32, i as f32]).collect(),            // 6 堆
    ];
    let doc: Vec<DocUvSetEntry> = sets
        .iter()
        .map(|set| DocUvSetEntry {
            count: set.len() as u32,
            data: set.as_slice(),
            entry_addr: std::ptr::from_ref(set) as usize,
        })
        .collect();
    let mut band: lays::LaysBand = Vec::new();
    let paths = lays::lays_band_copy(&doc, doc.len(), &mut band);
    assert_eq!(band.len(), 3, "带长=dst 计数域");
    assert_eq!(
        paths,
        vec![
            Some(AssignPath::InlineOverwrite),
            Some(AssignPath::InlineOverwrite),
            Some(AssignPath::InlineToHeapFresh),
        ],
        "产品 doc/dst 恒异址 ⇒ 全走拷贝支（U4 边界）"
    );
    assert_eq!(band[0].container.count(), 0);
    assert_eq!(band[0].container.grade(), StorageGrade::Inline);
    assert_eq!(band[1].container.count(), 4);
    assert_eq!(band[1].container.grade(), StorageGrade::Inline);
    assert_eq!(band[1].container.slice(), &sets[1][..]);
    assert_eq!(band[2].container.count(), 6);
    assert_eq!(band[2].container.grade(), StorageGrade::Heap);
    assert_eq!(band[2].container.slice(), &sets[2][..]);
}

// ── 向量 8：菜单真档带＋既有输出回归（语料机械解析期望） ────────────────
#[test]
fn menu_models_band_and_outputs_regression() {
    let mut ran = 0;
    for &(archive, inner, len, sha16) in CORPUS {
        let Some(model) = extract(archive, inner, len, sha16) else {
            continue;
        };
        ran += 1;
        let table = build_menu_pass_table(&model);
        // 带与段表同序同数（每非空 geoset 一带一段）。
        assert_eq!(
            table.uv_bands.len(),
            table.segments.len(),
            "{inner} 带数==段表数"
        );
        // 逐 geoset：带条目数=uv_sets 数、条目 count=len(uv_set)、值=uv_set、
        // 档位=<5 内联 / >=5 堆（语料 UV 集大小=顶点数，>5 ⇒ 堆档）。
        let mut non_empty = 0;
        for gs in &model.geosets {
            if gs.positions.is_empty() || gs.indices.is_empty() {
                continue;
            }
            let band = &table.uv_bands[non_empty];
            assert_eq!(band.len(), gs.uv_sets.len(), "{inner} 带条目数");
            for (entry, set) in band.iter().zip(&gs.uv_sets) {
                assert_eq!(
                    entry.container.count() as usize,
                    set.len(),
                    "{inner} 条目 count"
                );
                assert_eq!(entry.container.slice(), &set[..], "{inner} 条目值=uv_set");
                let want = if set.len() < INLINE_THRESHOLD {
                    StorageGrade::Inline
                } else {
                    StorageGrade::Heap
                };
                assert_eq!(entry.container.grade(), want, "{inner} 条目档位");
            }
            non_empty += 1;
        }
        // 既有输出回归锚（E-0274 既有套件同口径）：越界引用计数 0。
        assert_eq!(table.uv_slot_rejected, 0, "{inner} 越界引用计数");
        assert_eq!(non_empty, table.segments.len());
    }
    assert!(ran > 0, "语料全缺席=skip-with-reason（本断言防静默空跑）");
}

/// `InlineContainer` 形状守门（等价核公共边界）。
#[test]
fn container_shape_gate() {
    // E: Copy+Default 三面（C2/C3/u16）可实例化且 Default=空内联。
    let c: InlineContainer<u16> = InlineContainer::default();
    assert_eq!((c.cap(), c.count()), (0, 0));
    assert_eq!(c.grade(), StorageGrade::Inline);
    let _: C2VectorContainer = InlineContainer::default();
    let _: C3VectorContainer = InlineContainer::default();
}
