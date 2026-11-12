//! E-0094 证据检查：零桥收口追加段活档互证（并行窗W2，撞面仲裁后独有面）。
//!
//! 期望值取自 `docs/evidence/e0094.md` 事实①②⑥ + 尾部收口注记（本窗零桥
//! 活档直读登记）与 `evidence/summaries/e0094-event-dispatch.txt`（104 断言），
//! 不从实现输出倒推。广播三族/上冒对/槽3/槽9/构建器/覆写①②模型面的互证
//! 归 `tests/glue_hostface_e0094.rs`（并行窗L），本测试零重复。语料缺失/
//! 任何一处活档字节与编入常量不符 = 测试红，不做跳过。
//!
//! 零桥活档直读登记事实（e0094.md 尾收口注记）：
//! - 槽14-24 别名 thunk：10 标准形 9 字节 `55 8B EC 8B 01 5D FF 60 10`
//!   （+int3 填充），槽17 = DAT_6fbb9d84 重定向变体 19 字节；
//! - xref 计数字节复验：槽4 体 VA 恰 157、槽5 体恰 1272、槽14 基体数据
//!   87 + 代码 3（E8×2+E9×1）、FUN_6f09cd50 恰 4 调用点（全 E8）；
//! - 层拆解链 FUN_6f098f50：AU 标记串 ".?AULAYERNODE@CLayer@@"、
//!   全局释放四联 cmp/clear 对（0x6fbb9d88/8c/90/94）、焦点全局读
//!   0x6f09910a、拆解事件键 0x40070064 写镜像 +0x8（0x6f0990c0）；
//! - 槽19 收口：薄壳 0x6f0beea0 → 真体 0x6f0be530（查询键 0x4009006b +
//!   静态镜像 0x6fb66488 + 槽4 派发，实参为事件结构非 LPMSG）；
//! - 泵外框收口：外框头 0x6f1532b0、尾段 0x6f153346（je 泵环头）、
//!   填充界唯一写点 0x6f1536a1（压入体 0x6f153651）、回绕 helper
//!   0x6f153640、退出对立即数 13/10、槽基立即数恰 2、外框调用点恰 2。

mod common;

use common::sha256;
use std::path::Path;
use war3::glue::evtchain::{
    layer_teardown, pump_frame, slot19, slot19_hit_test, thunk_forms, xrefs, Slot19Outcome,
    CCONTROL_EXPECTED_SLOTS, PARENT_VISIBILITY_PAIR,
};
use war3::glue::{events, gluemgr, hostface};
use war3::pe::PeImage;
use war3::rtti;
use war3::window::pump;

const GAME_DLL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/Game.dll"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn load() -> Vec<u8> {
    let path = Path::new(GAME_DLL);
    assert!(path.exists(), "缺基准目标 Game.dll");
    let data = std::fs::read(path).expect("Game.dll 读取失败");
    assert_eq!(
        hex(&sha256(&data)),
        GAME_DLL_SHA256,
        "Game.dll 哈希与登记不符"
    );
    data
}

/// 活档读 VA 字节。
fn read_va(image: &PeImage<'_>, va: u32, len: usize) -> Vec<u8> {
    let rva = image.va_to_rva(va).expect("VA 转 RVA 失败");
    image.read(rva, len).expect("活档字节读取失败").to_vec()
}

/// ① 锚互证：本段与既有模块/hostface 同址（跨窗产品面零漂移断言）。
#[test]
fn anchors_cross_module_identity() {
    // xrefs：cd50 == hostface 值传递 helper。
    assert_eq!(
        xrefs::RENDER_INVALIDATE,
        hostface::targets::PASS_VALUE_HELPER
    );
    // thunk 形态：槽17 重定向全局 == gluemgr（E-0059）。
    assert_eq!(
        thunk_forms::SLOT17_GLOBAL as u32,
        gluemgr::SLOT17_REDIRECT_GLOBAL_VA
    );
    // 层拆解链体 == hostface LAYERNODE 压栈锚；焦点/父卸载槽与 E-0101 对合。
    assert_eq!(
        layer_teardown::LAYER_TEARDOWN,
        hostface::targets::SLOT14_LAYER_NODE_PUSH
    );
    assert_eq!(
        layer_teardown::FOCUS_GLOBAL,
        war3::glue::evtchain::targets::FOCUS_HOLDER_GLOBAL
    );
    assert_eq!(
        layer_teardown::FOCUS_GLOBAL as u32,
        gluemgr::FOCUS_HOLDER_GLOBAL_VA
    );
    assert_eq!(
        layer_teardown::PARENT_UNLOAD_VT,
        war3::glue::evtchain::targets::SLOT54_UNLOAD_VT
    );
    // 释放四联含接管者/活动控件两全局（E-0059/E-0101 锚）。
    let gs: Vec<usize> = layer_teardown::RELEASE_GLOBALS
        .iter()
        .map(|&(g, _)| g)
        .collect();
    assert!(gs.contains(&hostface::targets::BROADCAST_TAKEOVER_GLOBAL));
    assert!(gs.contains(&war3::glue::evtchain::targets::ACTIVE_CONTROL_GLOBAL));
    // 槽19 薄壳 == E-0101 CControl 八槽表槽19；查询键 == E-0102 TeamColor。
    assert_eq!(
        slot19::SLOT19_SHIM,
        CCONTROL_EXPECTED_SLOTS
            .iter()
            .find(|(s, _)| *s == 19)
            .unwrap()
            .1
    );
    assert_eq!(slot19::QUERY_KEY, events::KEY_TEAM_COLOR);
    assert_eq!(
        slot19::MIRROR_KEY_FIELD,
        pump::targets::EVENT_KEY_FIELD,
        "镜像键槽 == 事件结构 +0x8 键布位"
    );
    // 未决④：泵环头/槽基 == pump::targets（E-0104/E-0117）。
    assert_eq!(pump_frame::PUMP_LOOP, pump::targets::PUMP_LOOP);
    assert_eq!(pump_frame::RING_SLOT_BASE, pump::targets::RING_LOG_BASE);
    // 上冒目标 = 父槽 52/53（E-0059 命名族；hostface 同锚）。
    assert_eq!(PARENT_VISIBILITY_PAIR, (52, 53));
    assert_eq!(
        hostface::targets::SLOT52_SHOW_VT,
        war3::glue::evtchain::targets::SLOT52_SHOW_VT
    );
    assert_eq!(
        hostface::targets::SLOT53_HIDE_VT,
        war3::glue::evtchain::targets::SLOT53_HIDE_VT
    );
}

/// ② 活档直读：槽14-24 别名 thunk 形态（10 标准形 + 槽17 重定向变体）。
#[test]
fn live_alias_thunk_forms() {
    let data = load();
    let image = PeImage::parse(&data).expect("Game.dll 解析失败");
    for slot in pump::targets::DELIVER_SLOT_FIRST..=pump::targets::DELIVER_SLOT_LAST {
        let va = gluemgr::GLUEMGR_SLOTS[slot as usize];
        assert!(rtti::is_code(&image, va), "槽{slot} 体未落 .text");
        let blob = read_va(&image, va, 19);
        if slot as usize == thunk_forms::REDIRECT_SLOT {
            assert_eq!(
                &blob[..19],
                &thunk_forms::SLOT17_REDIRECT,
                "槽17 重定向 thunk 形态不符"
            );
        } else {
            assert_eq!(
                &blob[..9],
                &thunk_forms::STANDARD,
                "槽{slot} 标准 thunk 形态不符"
            );
            assert_eq!(
                &blob[9..12],
                &thunk_forms::TAIL_PADDING,
                "槽{slot} 尾随 int3 填充"
            );
        }
    }
}

/// ③ 活档直读：槽4 桥体与槽5 调用桥关键指令（E-0104 锚的字节级复验）。
#[test]
fn live_slot4_bridge_bytes() {
    let data = load();
    let image = PeImage::parse(&data).expect("Game.dll 解析失败");
    // 槽4 桥：push ebp; mov ebp,esp; mov eax,[ebp+8]; mov [eax+0xC],ecx;
    // mov [ebp+8],eax; pop ebp; jmp FUN_6f0562e0（E9）。
    let bridge = read_va(&image, pump::targets::SLOT4_DELIVER as u32, 18);
    assert_eq!(
        &bridge[..9],
        &[0x55, 0x8B, 0xEC, 0x8B, 0x45, 0x08, 0x89, 0x48, 0x0C],
        "槽4 桥体 `mov [eax+0xC],ecx` 宿主登记指令不符"
    );
    assert_eq!(bridge[13], 0xE9, "槽4 桥尾 E9");
    let rel = i32::from_le_bytes([bridge[14], bridge[15], bridge[16], bridge[17]]);
    assert_eq!(
        pump::targets::SLOT4_DELIVER as i64 + 18 + rel as i64,
        pump::targets::SLOT_DISPATCH_HELPER as i64,
        "槽4 桥尾跳目标 != FUN_6f0562e0"
    );
    // 槽5 调用桥 FUN_6f0562e0：mov eax,[ebp+8]; mov edx,[ecx]; push eax;
    // push [eax+8]; call [edx+0x14]（首参=键值、次参=event）。
    let helper = read_va(&image, pump::targets::SLOT_DISPATCH_HELPER as u32, 0x10);
    assert_eq!(&helper[3..6], &[0x8B, 0x45, 0x08], "mov eax,[ebp+8]");
    assert_eq!(&helper[6..8], &[0x8B, 0x11], "mov edx,[ecx]（vtable）");
    assert_eq!(&helper[8..9], &[0x50], "push eax（event）");
    assert_eq!(&helper[9..12], &[0xFF, 0x70, 0x08], "push [eax+8]（键值）");
    assert_eq!(
        &helper[12..15],
        &[0xFF, 0x52, 0x14],
        "call [edx+0x14]（槽5）"
    );
}

/// ④ 活档直读：层拆解链尾段锚（AU 串/释放四联/焦点读/拆解事件键）。
#[test]
fn live_layer_teardown_anchors() {
    let data = load();
    let image = PeImage::parse(&data).expect("Game.dll 解析失败");
    // 层拆解链 FUN_6f098f50：AU 标记串实为 RTTI 型名。
    let au = read_va(&image, layer_teardown::AU_MARKER_LAYER as u32, 24);
    assert_eq!(&au[..22], b".?AULAYERNODE@CLayer@@");
    assert_eq!(au[22], 0, "NUL 终止");
    // 全局释放四联：cmp/clear 对（esi=this 形）逐全局。
    let body = read_va(&image, layer_teardown::LAYER_TEARDOWN, 0x2c0);
    for &(g, _vt) in layer_teardown::RELEASE_GLOBALS.iter() {
        let cmp: Vec<u8> = [0x3Bu8, 0x35]
            .iter()
            .chain((g as u32).to_le_bytes().iter())
            .copied()
            .collect();
        let clear: Vec<u8> = [0xC7u8, 0x05]
            .iter()
            .chain((g as u32).to_le_bytes().iter())
            .chain([0x00, 0x00, 0x00, 0x00].iter())
            .copied()
            .collect();
        assert!(
            body.windows(cmp.len()).any(|w| w == cmp),
            "释放四联 cmp [{g:#x}] 未在体内"
        );
        assert!(
            body.windows(clear.len()).any(|w| w == clear),
            "释放四联 clear [{g:#x}]=0 未在体内"
        );
    }
    // 焦点全局读（0x6f09910a：mov eax,[0x6fbb9d98]）。
    let focus = read_va(&image, 0x6f09910a, 5);
    assert_eq!(
        &focus[..],
        &[0xA1, 0x98, 0x9D, 0xBB, 0x6F],
        "焦点持有者全局读"
    );
    // 拆解事件键写镜像 +0x8（0x6f0990c0：mov dword [0x6fb66350], 0x40070064）。
    let td = read_va(&image, 0x6f0990c0, 10);
    assert_eq!(
        &td[..],
        &[0xC7, 0x05, 0x50, 0x63, 0xB6, 0x6F, 0x64, 0x00, 0x07, 0x40],
        "拆解事件键 0x40070064 写镜像 +0x8"
    );
    assert_eq!(
        layer_teardown::TEARDOWN_EVENT_MIRROR + slot19::MIRROR_KEY_FIELD,
        0x6FB6_6350,
        "镜像键槽布位同槽19 族（+0x8）"
    );
}

/// ⑤ 活档字节计数：xref 归属四计数（157/1272/87+3/4）+ 基体三代码点 +
/// cd50 四调用点。
#[test]
fn live_xref_counts() {
    let data = load();
    let image = PeImage::parse(&data).expect("Game.dll 解析失败");
    fn count(data: &[u8], va: u32) -> usize {
        data.windows(4).filter(|w| *w == va.to_le_bytes()).count()
    }
    assert_eq!(
        count(&data, pump::targets::SLOT4_DELIVER as u32),
        xrefs::SLOT4_REF_COUNT,
        "槽4 体 VA 字节引用数（探针 157）"
    );
    assert_eq!(
        count(&data, pump::targets::SLOT5_DISPATCH as u32),
        xrefs::SLOT5_REF_COUNT,
        "槽5 体 VA 字节引用数（探针 1272）"
    );
    assert_eq!(
        count(&data, hostface::targets::SLOT14_BASE),
        xrefs::SLOT14_DATA_REF_COUNT,
        "槽14 基体数据引用（87=90-3 代码）"
    );
    assert_eq!(
        count(&data, xrefs::RENDER_INVALIDATE),
        0,
        "cd50 全为 rel32 调用（字节模式 0），以调用点集承载"
    );

    // .text 内 E8/E9 目标扫描：基体恰 3 代码点、cd50 恰 4 调用点。
    let text = image.section(".text").expect(".text 段");
    let rva0 = text.virtual_address;
    let sec = image
        .read(rva0, text.virtual_size as usize)
        .expect(".text 读");
    let text_va = image.image_base() + rva0;
    let rel_sites = |target: u32| -> Vec<u32> {
        let mut out = Vec::new();
        let mut i = 0;
        while i + 5 <= sec.len() {
            if sec[i] == 0xE8 || sec[i] == 0xE9 {
                let rel = i32::from_le_bytes([sec[i + 1], sec[i + 2], sec[i + 3], sec[i + 4]]);
                let site = text_va + i as u32;
                if site as i64 + 5 + rel as i64 == target as i64 {
                    out.push(site);
                }
            }
            i += 1;
        }
        out.sort_unstable();
        out
    };
    let base_sites = rel_sites(hostface::targets::SLOT14_BASE);
    assert_eq!(
        base_sites.len(),
        xrefs::SLOT14_CODE_REF_COUNT,
        "槽14 基体代码引用恰 3"
    );
    let mut expect: Vec<u32> = xrefs::SLOT14_CODE_REF_SITES.to_vec();
    expect.sort_unstable();
    assert_eq!(base_sites, expect, "基体三代码点（覆写三例）");
    assert_eq!(
        rel_sites(xrefs::RENDER_INVALIDATE),
        xrefs::CD50_REF_SITES.to_vec(),
        "cd50 恰 4 调用点"
    );
}

/// ⑥ 活档直读：槽19 收口（薄壳/真体/查询键/镜像/派发）+ 泵外框收口
/// （外框头/尾/填充界写点/回绕 helper/立即数计数/调用点）。
#[test]
fn live_slot19_closure_and_pump_frame() {
    let data = load();
    let image = PeImage::parse(&data).expect("Game.dll 解析失败");
    // 槽19 薄壳：push [ebp+8]; call 真体; mov eax,1; pop ebp; ret 4。
    let shim = read_va(&image, slot19::SLOT19_SHIM, 0x12);
    assert_eq!(&shim[..6], &[0x55, 0x8B, 0xEC, 0xFF, 0x75, 0x08]);
    assert_eq!(shim[6], 0xE8, "薄壳 E8");
    let rel = i32::from_le_bytes([shim[7], shim[8], shim[9], shim[10]]);
    assert_eq!(
        slot19::SLOT19_SHIM as i64 + 0xb + rel as i64,
        slot19::SLOT19_BODY as i64,
        "薄壳 E8 → 真体 FUN_6f0be530"
    );
    assert_eq!(
        &shim[0x0b..0x10],
        &[0xB8, 0x01, 0x00, 0x00, 0x00],
        "真体返回值丢弃（恒返 1）"
    );
    // 真体：push 0x4009006b; mov esi,ecx; call FUN_6f0566d0; … push 0x6fb66488。
    let body = read_va(&image, slot19::SLOT19_BODY, 0x20);
    assert_eq!(
        &body[4..9],
        &[0x68, 0x6B, 0x00, 0x09, 0x40],
        "push 0x4009006b 查询键"
    );
    assert_eq!(body[0x0b], 0xE8, "真体查询 E8");
    let qrel = i32::from_le_bytes([body[0x0c], body[0x0d], body[0x0e], body[0x0f]]);
    assert_eq!(
        slot19::SLOT19_BODY as i64 + 0x10 + qrel as i64,
        slot19::OBSERVER_QUERY as i64,
        "查询门 E8 → FUN_6f0566d0"
    );
    let push = read_va(&image, 0x6f0be549, 5);
    assert_eq!(
        &push[..],
        &[0x68, 0x88, 0x64, 0xB6, 0x6F],
        "push 0x6fb66488（静态事件镜像）"
    );
    // 镜像字段六 VA 均可读且 = MIRROR_BASE+偏移。
    for (i, &field) in slot19::MIRROR_COPY_FIELDS.iter().enumerate() {
        assert_eq!(
            slot19::MIRROR_FIELD_VAS[i],
            slot19::MIRROR_BASE + field,
            "镜像字段 {field:#x} 布位"
        );
        assert!(image
            .va_to_rva(slot19::MIRROR_FIELD_VAS[i] as u32)
            .and_then(|r| image.read(r, 1).map(|_| ()))
            .is_some());
    }
    // 真体尾段：mov eax,[esi]; call [eax+0x10]（槽4 派发）。
    let disp = read_va(&image, 0x6f0be592, 6);
    assert_eq!(
        &disp[..],
        &[0x8B, 0x06, 0xFF, 0x50, 0x10, 0x5E],
        "槽4 派发 call [eax+0x10]"
    );

    // 泵外框（未决④）：头 + 尾 + 填充界写点 + 回绕 helper。
    let head = read_va(&image, pump_frame::OUTER_FRAME_HEAD, 0xe);
    assert_eq!(
        &head[..0xd],
        &[0x55, 0x8B, 0xEC, 0x83, 0xEC, 0x20, 0xA1, 0x1C, 0xAA, 0xBD, 0x6F, 0x89, 0x55],
        "外框头：prologue + mov eax,[0x6fbdaa1c] 门"
    );
    let tail = read_va(&image, pump_frame::OUTER_FRAME_TAIL as u32, 0xd);
    assert_eq!(
        &tail[..6],
        &[0xA1, 0x7C, 0xAB, 0xBD, 0x6F, 0x3B],
        "尾段 mov eax,[0x6fbdab7c]; cmp…"
    );
    assert_eq!(
        &tail[6..0xd],
        &[0x05, 0x78, 0xAB, 0xBD, 0x6F, 0x74, 0x1B],
        "cmp eax,[0x6fbdab78]; je（短跳）"
    );
    let je_target = pump_frame::OUTER_FRAME_TAIL as i64 + 0xd + tail[0xc] as i64;
    assert_eq!(
        je_target,
        pump_frame::PUMP_LOOP as i64,
        "je 目标=泵环头 0x6f15336e"
    );
    let fw = read_va(&image, 0x6f1536a1, 6);
    assert_eq!(
        &fw[..],
        &[0x89, 0x3D, 0x78, 0xAB, 0xBD, 0x6F],
        "填充界唯一写点 mov [0x6fbdab78],edi"
    );
    let wrap = read_va(&image, pump_frame::WRAP_OR_INC as u32, 0xc);
    assert_eq!(
        &wrap[..],
        &[0x83, 0xF9, 0x0F, 0x75, 0x03, 0x33, 0xC0, 0xC3, 0x8D, 0x41, 0x01, 0xC3],
        "回绕 helper：ecx==0xf→0 否则 ecx+1"
    );

    // 退出对立即数计数（E-0117 全扫 13/10 字节复验）+ 外框调用点恰 2 +
    // 槽基立即数恰 2。
    fn count(data: &[u8], va: u32) -> usize {
        data.windows(4).filter(|w| *w == va.to_le_bytes()).count()
    }
    assert_eq!(
        count(&data, pump::targets::EXIT_PAIR_HEAD as u32),
        pump_frame::READ_CURSOR_IMM_COUNT
    );
    assert_eq!(
        count(&data, pump::targets::EXIT_PAIR_TAIL as u32),
        pump_frame::FILL_BOUND_IMM_COUNT
    );
    assert_eq!(
        count(&data, pump_frame::RING_SLOT_BASE as u32),
        pump_frame::RING_BASE_IMM_SITES.len(),
        "槽基立即数恰 2（读=弹出体/写=压入体）"
    );
    let text = image.section(".text").expect(".text 段");
    let rva0 = text.virtual_address;
    let sec = image
        .read(rva0, text.virtual_size as usize)
        .expect(".text 读");
    let text_va = image.image_base() + rva0;
    let mut callers = Vec::new();
    let mut i = 0;
    while i + 5 <= sec.len() {
        if sec[i] == 0xE8 {
            let rel = i32::from_le_bytes([sec[i + 1], sec[i + 2], sec[i + 3], sec[i + 4]]);
            let site = text_va + i as u32;
            if site as i64 + 5 + rel as i64 == pump_frame::OUTER_FRAME_HEAD as i64 {
                callers.push(site);
            }
        }
        i += 1;
    }
    assert_eq!(
        callers,
        pump_frame::OUTER_FRAME_CALL_SITES.to_vec(),
        "外框恰 2 调用点"
    );
}

/// ⑦ 槽19 模型（未决⑤收口）：实参=事件结构（非 LPMSG），门关零效果。
#[test]
fn model_slot19_hit_test() {
    assert_eq!(slot19_hit_test(false), Slot19Outcome::QueryClosed);
    assert_eq!(
        slot19_hit_test(true),
        Slot19Outcome::MirrorAndDispatch {
            copied_fields: [0x10, 0x14, 0x18, 0x24, 0x28, 0x2C],
            key: events::KEY_TEAM_COLOR,
        }
    );
    // 拷贝集 ⊇ E-0094 登记事件结构已知四组中的掩码/坐标两组
    // （+0x14 掩码、+0x24/+0x28 坐标；+0x8 键为覆写位）。
    let fields = slot19::MIRROR_COPY_FIELDS;
    assert!(fields.contains(&0x14) && fields.contains(&0x24) && fields.contains(&0x28));
}
