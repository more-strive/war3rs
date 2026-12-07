//! E-0278 增补（JGAP-EV）§Q5 blight 地形写方域消费验收
//! （2026-12-07 JGAP-Q6-W 纯消费写码窗，对局台账 R152）。
//!
//! 覆盖（预期值机械解析自 `evidence/summaries/jgap-ev-static.txt` §Q5 [PASS]
//! 行与全 26 条体档＋JGAP-Q6-W 消费窗零桥 capstone 补录〔0x6f1f3f80 全 32 条、
//! FUN_6f472160 尾段、0x6f473a70 全 69 条、0x6f1f4030 全 35 条、FUN_6f472530、
//! FUN_6f472320 尾——读数入 e0278.md 消费注记〕；模型＝转录，消费窗零 REA job）：
//! - ① `FUN_6f473110` blight 域序列化写体：七字段序 dword/dword/f32/f32/f32/
//!   dword/dword（`FUN_6f04e1d0`/`FUN_6f0527d0` 同体写原语）＋vt 0x6f9adca0
//!   槽 20 锚＋`0x6f473160` 中段标号非入口；
//! - ② `FUN_6f472160` SetBlightLoc 写方核链：本体 0x6f1f3f80 门序（player/
//!   loc 双门静默）＋slot byte 掩码 `1u16<<(slot&31)`＋恒 +64 形半径对齐＋
//!   tile 核调用站（体未逐＝依赖接口）＋add 布防 / add==0 移除 stat 对；
//! - ③ `0x6f473a70` 刷写原语：负→0、上界钳 [W-1]/[H-1]（cmovb 无符号）、
//!   flag 分支行循环（`FUN_6f2332d0`/`FUN_6f2334f0`）、y0>y1 零行；
//!   SetBlightRect 升级面（mask=value 实参、布防仅 add≠0）；
//! - 显式沿留：tile 核逐格判式与行填 callee 体（行站记录承载）＝未决 1/2。

use std::path::Path;

use war3::jass::{slot_kind, NATIVE_TABLE};
use war3::save::content::{
    blight_domain_save_write, BlightDomainSaveFace, BLIGHT_SAVE_FIELDS, BLIGHT_VT_BASE,
    FN_BLIGHT_SAVE_WRITE,
};
use war3::script_runtime::stream_vm::{NativeBridge, Slot};
use war3::script_runtime::tick_exec::TickExecCore;
use war3::world_runtime::player_trig_geom::blight_core::{
    align_blight_radius, blight_brush_6f473a70, blight_loc_write_6f472160, blight_slot_mask,
    BLIGHT_EVENT_4FB0000, BLIGHT_REMOVE_STAT_TAGS, FN_BLIGHT_BRUSH, FN_BLIGHT_EVENT_CALLBACK,
    FN_BLIGHT_LOC_CORE, FN_BLIGHT_POINT_CORE, FN_BLIGHT_RECT_CORE, FN_BLIGHT_TILE_CORE,
    FN_BRUSH_ROW_FILL_CLEAR, FN_BRUSH_ROW_FILL_SET, TILE_CORE_BRUSH_SITES,
};

fn repo_root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn sl_i(v: i32) -> Slot {
    Slot {
        kind: slot_kind::INTEGER,
        value: v,
    }
}

fn sl_r(v: f32) -> Slot {
    Slot {
        kind: slot_kind::REAL,
        value: v.to_bits() as i32,
    }
}

fn sl_h(v: i32) -> Slot {
    Slot {
        kind: slot_kind::HANDLE,
        value: v,
    }
}

fn sl_b(v: bool) -> Slot {
    Slot {
        kind: slot_kind::BOOLEAN,
        value: i32::from(v),
    }
}

fn call_ok(core: &mut TickExecCore, name: &str, args: &[Slot]) -> Slot {
    core.try_call(name, args)
        .unwrap_or_else(|e| panic!("native {name} 应成功，实际错误：{e:?}"))
}

fn player(core: &mut TickExecCore, slot: i32) -> i32 {
    call_ok(core, "Player", &[sl_i(slot)]).value
}

fn location(core: &mut TickExecCore, x: f32, y: f32) -> i32 {
    call_ok(core, "Location", &[sl_r(x), sl_r(y)]).value
}

/// 证据锚：NATIVE_TABLE 形状＋static 摘要 §Q5 [PASS] 3 行＋体档关键行全在。
#[test]
fn e0278q5_evidence_anchors() {
    let entry = NATIVE_TABLE
        .iter()
        .find(|e| e.name == "SetBlightLoc")
        .expect("SetBlightLoc 应在 NATIVE_TABLE");
    assert_eq!(entry.fn_va, 0x6f1f_3f80, "SetBlightLoc fn_va 漂移");
    assert_eq!(
        entry.sig, "(Hplayer;Hlocation;RB)V",
        "四参签名（radius+add）"
    );

    let st = std::fs::read_to_string(repo_root().join("evidence/summaries/jgap-ev-static.txt"))
        .expect("static 摘要在库");
    for anchor in [
        "[PASS] Q5.6f473160 零 E8 调用者",
        "[PASS] Q5.6f473160 含入 FUN_6f473110  0x6f473110",
        "[PASS] Q5.6f473180 唯一 E8 调用者=0x6f472288  ['0x6f472288']",
        "[PASS] Q5.0x6f473a70 调用面=loc/rect 两核+6f473180 体内",
        "定谳：ecx=blight 域对象(this)、[ebp+8]=流写器；FUN_6f04e1d0 写 dword {+0x20,+0x38,+0x54}、FUN_6f0527d0 写 f32 {+0x40,+0x48,+0x50}",
        "→ vt 基=0x6f9adca0（+0x50=槽20——SaveGame 序列化环 call [eax+0x50] 域）",
        "0x6f473110: push ebp",
        "0x6f473175: ret 4",
        "0x6f473a70（E-0327 U3 荒地迷雾刷写）E8 调用者：0x6f4724ca/0x6f472765（∈FUN_6f472160/FUN_6f472530=SetBlightLoc/SetBlightRect 核）",
    ] {
        assert!(st.contains(anchor), "static 摘要缺锚：{anchor}");
    }
}

/// ① `FUN_6f473110` 七字段序＋写体转录：字节序 dword,dword,f32,f32,f32,dword,
/// dword（28 B）；vt/标号锚。
#[test]
fn q5_blight_save_write_transcription() {
    assert_eq!(FN_BLIGHT_SAVE_WRITE, 0x6f47_3110, "写体入口 FUN_6f473110");
    assert_ne!(
        FN_BLIGHT_SAVE_WRITE, 0x6f47_3160,
        "0x6f473160=体中段标号非入口（jgap §Q5 勘正面）"
    );
    assert_eq!(BLIGHT_VT_BASE, 0x6f9a_dca0, "vt 基（+0x50=槽 20）");
    assert_eq!(
        BLIGHT_SAVE_FIELDS,
        [
            (0x20, false),
            (0x38, false),
            (0x40, true),
            (0x48, true),
            (0x50, true),
            (0x54, false),
            (0x58, false),
        ],
        "七字段序（e1d0/27d0 交替——§Q5 0x6f47311c..0x6f47316d 直录）"
    );
    let face = BlightDomainSaveFace {
        fields: [
            0xdead_beef,
            0x0000_0120,
            1.0f32.to_bits(),
            2.5f32.to_bits(),
            (-0.5f32).to_bits(),
            0x0000_0040,
            0x5555_aaaa,
        ],
    };
    let mut w = war3::save::content::WireWriter::new();
    blight_domain_save_write(&mut w, &face);
    let out = w.into_bytes();
    assert_eq!(out.len(), 28, "七字段×4B");
    // dword 域 LE 直写（FUN_6f04e1d0）；f32 域 IEEE LE（FUN_6f0527d0）。
    assert_eq!(&out[0..4], &0xdead_beefu32.to_le_bytes(), "+0x20 dword");
    assert_eq!(&out[4..8], &0x0000_0120u32.to_le_bytes(), "+0x38 dword");
    assert_eq!(&out[8..12], &1.0f32.to_le_bytes(), "+0x40 f32");
    assert_eq!(&out[12..16], &2.5f32.to_le_bytes(), "+0x48 f32");
    assert_eq!(&out[16..20], &(-0.5f32).to_le_bytes(), "+0x50 f32");
    assert_eq!(&out[20..24], &0x0000_0040u32.to_le_bytes(), "+0x54 dword");
    assert_eq!(
        &out[24..28],
        &0x5555_aaaau32.to_le_bytes(),
        "+0x58 dword（尾段=0x6f473160 标号域）"
    );
}

/// ② slot byte 掩码（本体 0x6f1f3f95..0x6f1f3fa1 `mov edx,1; shl dx,cl;
/// movzx esi,dx` 直录）：16 位移位 count&31，slot≥16 全位移出=0。
#[test]
fn q5_blight_slot_mask() {
    assert_eq!(blight_slot_mask(0), 1);
    assert_eq!(blight_slot_mask(1), 2);
    assert_eq!(blight_slot_mask(12), 4096, "十二槽广播域上限内");
    assert_eq!(blight_slot_mask(15), 32768);
    assert_eq!(blight_slot_mask(16), 0, "16 位移出");
    assert_eq!(blight_slot_mask(31), 0);
    assert_eq!(blight_slot_mask(33), 2, "count&31=1（x86 掩数语义）");
    assert_eq!(blight_slot_mask(32), 1);
}

/// ② 半径对齐（FUN_6f472160 第三软算 0x6f472225..0x6f472258：恒 +64，无中心
/// 符号门）——期望位型独立算术预演（f32 域 add/fmod/sub 精确向量）。
#[test]
fn q5_align_blight_radius_vectors() {
    for (v, want) in [
        (0.0f32, 0.0f32),
        (1.0f32, 0.0f32),
        (64.0f32, 128.0f32),
        (100.0f32, 128.0f32),
        (128.0f32, 128.0f32),
        (192.0f32, 256.0f32),
        (256.0f32, 256.0f32),
    ] {
        assert_eq!(
            align_blight_radius(v).to_bits(),
            want.to_bits(),
            "align_blight_radius({v}) 位型 {want}"
        );
    }
    // 与中心对齐形分立：中心 ±64 门（geom_region 单源）对 -190 取 -64 支，
    // 半径恒 +64——负半径向量 -64 → t=soft_add(-64,64)=**-0.0f**（软加精确
    // 抵消符号沿首操作数＝e0231 elapsed=-0.0f 同族软浮点语义，emu T2 先例）
    // → fmod(-0.0,128)=-0.0 → soft_sub(-0.0,-0.0)=-0.0f（位型 0x80000000）。
    assert_eq!(
        align_blight_radius(-64.0).to_bits(),
        0x8000_0000u32,
        "软浮点精确抵消位型（引擎真值，非 +0.0）"
    );
}

/// ② `FUN_6f472160` 核链纯函数：站级转录记录域（tile 核调用站/布防/移除）。
#[test]
fn q5_blight_loc_core_record() {
    let rec = blight_loc_write_6f472160(1, [200.0, 300.0], 300.0, true);
    assert_eq!(rec.player_mask, 2, "slot 1→mask=2");
    assert_eq!(rec.center_aligned, [256.0, 256.0], "两轴 128 对齐（单源）");
    assert_eq!(
        rec.radius_aligned.to_bits(),
        256.0f32.to_bits(),
        "恒 +64 形半径对齐"
    );
    assert!(rec.add);
    assert!(rec.event_armed, "add≠0 布防（0x6f4722ac 0x6f02f3c0）");
    assert_eq!(rec.tile_core.add, true);
    assert_eq!(rec.tile_core.player_mask, 2);
    assert_eq!(rec.tile_core.center_aligned, [256.0, 256.0]);
    assert_eq!(rec.tile_core.radius_aligned.to_bits(), 256.0f32.to_bits());
    assert_eq!(rec.remove_stat_tags, None);

    let rec0 = blight_loc_write_6f472160(1, [200.0, 300.0], 300.0, false);
    assert!(
        !rec0.event_armed,
        "add==0 不布防（0x6f47228f je 0x6f4722b8）"
    );
    assert_eq!(
        rec0.remove_stat_tags,
        Some([0x6f47_2bd0, 0x6f47_2bf0]),
        "移除路 stat tag 对（FUN_6f02f230 edx 直录）"
    );
    assert_eq!(
        rec0.tile_core.center_aligned, rec.center_aligned,
        "tile 核两支共达（分支在核返回后）"
    );
}

/// ③ `0x6f473a70` 刷写原语全形：负→0、上界钳、flag 分支、行循环含端、
/// y0>y1 零行、value 透传。
#[test]
fn q5_blight_brush_primitive() {
    // 钳形：缺省域 60×44 格（W-1=59/H-1=43）。
    let call = blight_brush_6f473a70((60, 44), true, 2, [-5, -3, 70, 50]);
    assert_eq!(call.cells_in, [-5, -3, 70, 50]);
    assert_eq!(
        call.cells_clamped,
        [0, 0, 59, 43],
        "负→0＋上界钳（cmovs/cmovb）"
    );
    assert_eq!(call.row_fill_fn, FN_BRUSH_ROW_FILL_SET);
    assert_eq!(FN_BRUSH_ROW_FILL_SET, 0x6f23_32d0);
    assert_eq!(
        call.row_calls.len(),
        44,
        "行循环 y0..=y1 含端（inc/cmp/jbe 回环）"
    );
    assert_eq!(call.row_calls[0], (0, 0, 59));
    assert_eq!(*call.row_calls.last().unwrap(), (43, 0, 59));
    assert_eq!(call.value, 2, "value 实参透传（三核调用面=玩家掩码）");

    // 清支：FUN_6f2334f0。
    let clear = blight_brush_6f473a70((60, 44), false, 2, [1, 1, 5, 3]);
    assert_eq!(clear.row_fill_fn, FN_BRUSH_ROW_FILL_CLEAR);
    assert_eq!(FN_BRUSH_ROW_FILL_CLEAR, 0x6f23_34f0);
    assert_eq!(clear.row_calls.len(), 3, "y=1..=3 三行");

    // y0>y1：cmp/ja 零行。
    let empty = blight_brush_6f473a70((60, 44), true, 2, [0, 10, 5, 2]);
    assert!(empty.row_calls.is_empty(), "y0>y1 跳过");

    // 无钳界（W=0→W-1=-1 无符号极大——不触发上界钳）。
    let noclamp = blight_brush_6f473a70((0, 0), true, 1, [3, 3, 3, 3]);
    assert_eq!(noclamp.cells_clamped, [3, 3, 3, 3]);
}

/// ② SetBlightLoc 臂（0x6f1f3f80）：门静默＋核链记录＋U-M12 圆域最小读法
/// 格效果经 apply_blight_cells 单源＋寻路位。
#[test]
fn q5_set_blight_loc_arm() {
    let mut core = TickExecCore::new();
    let p1 = player(&mut core, 1);
    // 门一：player 句柄域外→静默 void（0x6f1d03d0 null→je 0x6f1f3fd3）。
    let out = call_ok(
        &mut core,
        "SetBlightLoc",
        &[sl_h(0x1234_0000), sl_h(0), sl_r(300.0), sl_b(true)],
    );
    assert_eq!(out.value, 0, "player 门静默返 null 槽");
    assert!(
        core.player_trig_geom().geom.blight_loc_log.is_empty(),
        "门 miss＝零登记"
    );
    // 门二：loc 句柄域外→静默 void（0x6f1d0010 null→je 0x6f1f3fd2）。
    let out = call_ok(
        &mut core,
        "SetBlightLoc",
        &[sl_h(p1), sl_h(0x1234_0000), sl_r(300.0), sl_b(true)],
    );
    assert_eq!(out.value, 0, "loc 门静默返 null 槽");
    assert!(core.player_trig_geom().geom.blight_loc_log.is_empty());

    // 命中：radius 300 → r'=256；中心 (200,300)→(256,256)。
    let loc = location(&mut core, 200.0, 300.0);
    call_ok(
        &mut core,
        "SetBlightLoc",
        &[sl_h(p1), sl_h(loc), sl_r(300.0), sl_b(true)],
    );
    let rec = core
        .player_trig_geom()
        .geom
        .blight_loc_log
        .last()
        .expect("核链记录应在库")
        .clone();
    assert_eq!(
        rec.player_mask, 2,
        "slot 1→mask=2（[player+0x30] slot byte）"
    );
    assert_eq!(rec.center_in, [200.0, 300.0], "域钳后中心（0x6f02f150）");
    assert_eq!(rec.center_aligned, [256.0, 256.0]);
    assert_eq!(rec.radius_aligned.to_bits(), 256.0f32.to_bits());
    assert!(rec.event_armed);
    assert_eq!(
        rec.tile_core.center_aligned,
        [256.0, 256.0],
        "tile 核调用站（FUN_6f472288：ecx=grid、栈 add/mask/&点/&r'）"
    );
    // 格效果＝U-M12 圆域最小读法（blight_disc_cells×r'）——对齐中心所在格在集。
    let got = &core.player_trig_geom().geom.blight_cells;
    assert!(!got.is_empty(), "add 支格效果非空（U-M12 最小读法）");
    assert!(got.contains(&(2, 2)), "对齐中心 (256,256) 所在 128 格");
    // 寻路位经 apply_blight_cells 单源写（共享格网 bit 0x20）。
    assert_eq!(
        call_ok(&mut core, "IsPointBlighted", &[sl_r(300.0), sl_r(320.0)]).value,
        1,
        "寻路位 0x20 已写（格 (2,2) 域内点）"
    );

    // add==0：移除支（stat tag 对记录）＋格效果清除。
    call_ok(
        &mut core,
        "SetBlightLoc",
        &[sl_h(p1), sl_h(loc), sl_r(300.0), sl_b(false)],
    );
    let rec0 = core
        .player_trig_geom()
        .geom
        .blight_loc_log
        .last()
        .expect("核链记录应在库")
        .clone();
    assert!(!rec0.event_armed);
    assert_eq!(rec0.remove_stat_tags, Some([0x6f47_2bd0, 0x6f47_2bf0]));
    assert!(
        core.player_trig_geom().geom.blight_cells.is_empty(),
        "清支格效果（同 U-M12 域）"
    );
}

/// ③ SetBlightRect 升级面：mask=value 实参、布防仅 add≠0（`0x6f47276a: test
/// eax,eax; je`）、刷写原语站记录；C8.1 对齐向量与寻路位沿守。
#[test]
fn q5_set_blight_rect_upgrade() {
    let mut core = TickExecCore::new();
    let p0 = player(&mut core, 0);
    // C8.1 向量（e0327 套件沿守）：[-190,-65,63,193] -> [-128,-128,0,256]。
    let r_bl = call_ok(
        &mut core,
        "Rect",
        &[sl_r(-65.0), sl_r(-190.0), sl_r(193.0), sl_r(63.0)],
    )
    .value;
    call_ok(
        &mut core,
        "SetBlightRect",
        &[sl_h(p0), sl_h(r_bl), sl_b(true)],
    );
    let bw = core
        .player_trig_geom()
        .geom
        .blight_log
        .last()
        .copied()
        .expect("写记录应在库");
    assert_eq!(bw.aligned_rect, [-128.0, -128.0, 0.0, 256.0], "C8.1 对齐");
    assert_eq!(bw.player_mask, 1, "slot 0→mask=1（本体 0x6f1f406e..81）");
    assert_eq!(bw.path_bit, 0x20);
    assert!(bw.add_blight);
    assert!(bw.event_armed, "add≠0 布防（0x6f47276a test je）");
    assert_eq!(
        bw.brush_cells,
        [0, 0, 2, 0],
        "刷写钳后界 [x0,y0,x1,y1]（round 量化 x0=min_x→-1→0、y0=min_y→-1→0、\
         x1=max_x=256→2、y1=max_y=0→0；上界钳未触发——缺省域 60×44）"
    );
    let brush = core
        .player_trig_geom()
        .geom
        .blight_brush_log
        .last()
        .expect("刷写站记录应在库");
    assert_eq!(brush.value, 1, "value=玩家掩码");
    assert_eq!(brush.row_fill_fn, FN_BRUSH_ROW_FILL_SET);
    assert!(!brush.row_calls.is_empty());
    // 寻路位沿守（apply_blight_pathing_bit 单源）。
    assert_eq!(
        call_ok(
            &mut core,
            "IsTerrainPathable",
            &[sl_r(-64.0), sl_r(-64.0), sl_h(5)]
        )
        .value,
        1
    );
    // add==0：布防门关＋清支行填。
    call_ok(
        &mut core,
        "SetBlightRect",
        &[sl_h(p0), sl_h(r_bl), sl_b(false)],
    );
    let bw0 = core
        .player_trig_geom()
        .geom
        .blight_log
        .last()
        .copied()
        .unwrap();
    assert!(!bw0.event_armed, "add==0 不布防");
    let brush0 = core
        .player_trig_geom()
        .geom
        .blight_brush_log
        .last()
        .expect("刷写站记录应在库");
    assert_eq!(brush0.row_fill_fn, FN_BRUSH_ROW_FILL_CLEAR, "清支行填");
    assert!(
        core.player_trig_geom().geom.blight_cells.is_empty(),
        "圆域外清支零格"
    );
}

/// ②③ 常量锚总检（核/原语/调用面/事件/回调/tag 对/tile 核 7 站）。
#[test]
fn q5_core_va_anchors() {
    assert_eq!(FN_BLIGHT_LOC_CORE, 0x6f47_2160);
    assert_eq!(FN_BLIGHT_TILE_CORE, 0x6f47_3180);
    assert_eq!(FN_BLIGHT_BRUSH, 0x6f47_3a70);
    assert_eq!(
        FN_BLIGHT_POINT_CORE, 0x6f47_2320,
        "刷写站 0x6f4724ca 实属（归属勘正候选）"
    );
    assert_eq!(FN_BLIGHT_RECT_CORE, 0x6f47_2530);
    assert_eq!(BLIGHT_EVENT_4FB0000, 0x04fb_0000);
    assert_eq!(FN_BLIGHT_EVENT_CALLBACK, 0x6f47_2880);
    assert_eq!(BLIGHT_REMOVE_STAT_TAGS, [0x6f47_2bd0, 0x6f47_2bf0]);
    assert_eq!(
        TILE_CORE_BRUSH_SITES,
        [
            0x6f47_3355,
            0x6f47_336e,
            0x6f47_3382,
            0x6f47_339e,
            0x6f47_33b3,
            0x6f47_3983,
            0x6f47_3a5a,
        ],
        "tile 核体内 7 刷写站（jgap §Q5 直录）"
    );
}
