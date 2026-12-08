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

#[allow(dead_code)]
mod common;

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
    // BLIGHT-W2 R160 勘正：vt 实基=0x6f9adca8（写体槽=vt+0x48=0x6f9adcf0 数值
    // 不变）；旧基 0x6f9adca0=InstanceGenerator<CEffectBlight> 尾槽（dump 基）。
    assert_eq!(BLIGHT_VT_BASE, 0x6f9a_dca8, "vt 实基（R160 勘正）");
    assert_eq!(
        war3::save::content::BLIGHT_VT_LEGACY_DUMP_BASE,
        0x6f9a_dca0,
        "旧 dump 基=InstanceGenerator<CEffectBlight> 尾槽"
    );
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
    assert!(got.contains_key(&(2, 2)), "对齐中心 (256,256) 所在 128 格");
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

// ===== BLIGHT-W2（R160 增补（BLIGHT-EV2）契约消费 C-B1..C-B7，2026-12-07） =====

use war3::save::content::{
    blight_domain_save_read, BLIGHT_REF_WALK_ORDER, FN_BLIGHT_REF_WALK, FN_BLIGHT_SAVE_READ,
};
use war3::world_runtime::player_trig_geom::blight_core::{
    blight_tile_core_fill, effect_step_6f472930, grid_cell_of, row_fill_clear, row_fill_set,
    tile_core_esi, tile_core_outcome_cells, BlightCellGrid, GridGeom, TileBranch,
    BUILD_DOMAIN_CONSUME_SITES, DESTRUCT_CLASS_TAG, DESTRUCT_FLAG_KILLED, DESTRUCT_VISITOR_CHAIN,
    EFFECT_FLOATMINI_VT, EFFECT_GENERATOR_SINGLETON, EFFECT_MSG_PERIODIC, EFFECT_PUMP_RECORD,
    EFFECT_STEP_STAT_TAG, EFFECT_VT_BASE, EFFECT_VT_LEGACY_DUMP_BASE, FN_BUILD_CONSUME_HOST_1,
    FN_DESTRUCT_DEATH_DISPATCH, FN_DESTRUCT_KILL_CORE, FN_DESTRUCT_TAG_GETTER,
    FN_EFFECT_MESSAGE_GATE, FN_EFFECT_REARM, FN_EFFECT_REDISPATCH_WALK, FN_EFFECT_STEP,
    FN_EFFECT_WALK_FLAGS, FN_GRID_XFORM_6F1CE680, FN_IS_POINT_BLIGHTED, FN_PATH_BIT_READ_6F030E80,
    FN_PATH_BIT_WRITE_6F0304F0, FN_ROW_WINDOW_TABLE_6F231EA0, FN_TWO_POINT_BRUSH_6F473A10,
    FN_VISITOR_TAG_CMP, FOURCC_XBLI, PATH_BIT_0X20_READERS, TILE_CORE_CROSS_RECTS,
    TILE_CORE_ROWDIRECT_SITES, TILE_CORE_SINGLE_RECT, TILE_CORE_SINGLE_TAIL_SITE,
    VT_SLOT_DESTRUCT_KILL,
};

/// W2 网格几何（origin=0/invScale=1/128 缩放形——字段值域沿留，宿主显式供给）。
fn w2_geom(w: i32, h: i32) -> GridGeom {
    GridGeom {
        origin: [0.0, 0.0],
        inv_scale: [1.0 / 128.0, 1.0 / 128.0],
        wh: (w, h),
        log2_w: 0,
    }
}

/// C-B1：tile 核三分支判式（esi≤1 单格 2×2／esi==2 十字盘五矩形／esi≥3 行窗
/// 双行填）＋寻路位站锚。
#[test]
fn w2_tile_core_three_branches() {
    let geom = w2_geom(512, 512);
    // esi=0/1：单格支（同一矩形站 0x6f473983——radius≤0 不空刷，R160 推翻
    // 产品旧「radius≤0→零格」退化面）。
    for esi in [0, 1] {
        let out = blight_tile_core_fill(&geom, 4, 7, esi, true, 2, None);
        assert_eq!(out.branch, TileBranch::Single, "esi={esi} 单格支");
        assert_eq!(out.brush_calls.len(), 1, "esi={esi} 恰一矩形");
        assert_eq!(
            out.brush_calls[0].cells_in,
            [3, 6, 4, 7],
            "x:[cx−1,cx]×y:[cy−1,cy]"
        );
        assert_eq!(
            out.brush_calls[0].row_fill_fn, FN_BRUSH_ROW_FILL_SET,
            "add=true 置位原语"
        );
    }
    // esi==2：十字盘五矩形（B 节 push 序逐站解出）。
    let out2 = blight_tile_core_fill(&geom, 4, 7, 2, true, 2, None);
    assert_eq!(out2.branch, TileBranch::Cross);
    assert_eq!(out2.brush_calls.len(), 5);
    let want: [(u32, [i32; 4]); 5] = [
        (0x6f47_3355, [1, 6, 6, 7]), // x:[cx−3,cx+2]×y:[cy−1,cy]
        (0x6f47_336e, [2, 5, 5, 5]), // x:[cx−2,cx+1]×y:[cy−2,cy−2]
        (0x6f47_3382, [2, 8, 5, 8]), // x:[cx−2,cx+1]×y:[cy+1,cy+1]
        (0x6f47_339e, [3, 4, 4, 4]), // x:[cx−1,cx]×y:[cy−3,cy−3]
        (0x6f47_33b3, [3, 9, 4, 9]), // x:[cx−1,cx]×y:[cy+2,cy+2]
    ];
    for (i, (_site, rect)) in want.iter().enumerate() {
        assert_eq!(
            out2.brush_calls[i].cells_in, *rect,
            "十字盘矩形 {i}（cx=4,cy=7）"
        );
    }
    assert_eq!(TILE_CORE_CROSS_RECTS.len(), 5);
    assert_eq!(TILE_CORE_SINGLE_RECT, (0x6f47_3983, [-1, -1, 0, 0]));
    // 站表常量锚（B 节站址序）。
    let sites: Vec<u32> = TILE_CORE_CROSS_RECTS.iter().map(|(s, _)| *s).collect();
    assert_eq!(
        sites,
        [
            0x6f47_3355,
            0x6f47_336e,
            0x6f47_3382,
            0x6f47_339e,
            0x6f47_33b3
        ]
    );
    // esi≥3：显式行窗表→双行填直调站（外层钳 x0<0→0、x1≥W→W；行对
    // (edi−1,edi)；add=false 镜像 FUN_6f2334f0 站形）。
    let win = [(7, -5, 5)]; // 行 cy、偏移 ±5
    let out3 = blight_tile_core_fill(&geom, 4, 7, 3, true, 2, Some(&win));
    assert_eq!(out3.branch, TileBranch::RowWindow);
    assert_eq!(out3.row_fill_calls.len(), 2, "双行填对");
    let (set1, set2, clr1, clr2) = TILE_CORE_ROWDIRECT_SITES;
    assert_eq!(set1, 0x6f47_3699);
    assert_eq!(set2, 0x6f47_36a7);
    assert_eq!(clr1, 0x6f47_3818);
    assert_eq!(clr2, 0x6f47_3826);
    assert_eq!(
        out3.row_fill_calls[0],
        (set1, 6, -1, 9),
        "row=edi−1、x0−1=−1（外层钳后 x0=0 再减 1＝引擎直录形；callee 内层 cmovs 钳负）"
    );
    assert_eq!(
        out3.row_fill_calls[1],
        (set2, 7, -1, 9),
        "row=edi（两站同 x0−1 直录形；callee 内层钳负）"
    );
    let out3c = blight_tile_core_fill(&geom, 4, 7, 3, false, 2, Some(&win));
    assert_eq!(out3c.row_fill_calls[0].0, clr1, "flag==0 镜像 FUN_6f2334f0");
    assert_eq!(out3c.row_fill_calls[1].0, clr2);
    // row_window=None（表内容沿留）＝esi≥3 支不产站。
    let out3n = blight_tile_core_fill(&geom, 4, 7, 3, true, 2, None);
    assert!(out3n.row_fill_calls.is_empty(), "行窗表沿留＝空站");
    // esi 钉值：tile_core_esi=int(r'/128)（软除＋f→i）。
    assert_eq!(tile_core_esi(align_blight_radius(0.0)), 0);
    assert_eq!(tile_core_esi(align_blight_radius(128.0)), 1);
    assert_eq!(tile_core_esi(align_blight_radius(256.0)), 2);
    assert_eq!(
        tile_core_esi(align_blight_radius(300.0)),
        2,
        "r'=256（+64 形对齐）"
    );
    assert_eq!(tile_core_esi(align_blight_radius(384.0)), 3);
    // 软 fmod 位型（E-0330 12ulp 商偏差域实测）：383+64=447→余 63→384→esi=3
    // （+64 门半整上收形——383 与 384 同支，位型以软浮点实测为准）。
    assert_eq!(
        tile_core_esi(align_blight_radius(383.0)),
        3,
        "软 fmod 位型实测：447−fmod(447,128)=384→esi=3"
    );
    // 格集展开：esi==2 十字盘合计 24 格（12+4+4+2+2）。
    let cells = tile_core_outcome_cells(&out2);
    assert_eq!(
        cells.len(),
        24,
        "十字盘格数（横条 12＋上下条 4×2＋单行 2×2）"
    );
    assert!(cells.contains(&(4, 7)), "中心格∈横条");
    // 寻路位站锚（公共纪律：常量锚并本测）。
    assert_eq!(FN_GRID_XFORM_6F1CE680, 0x6f1c_e680);
    assert_eq!(
        FN_ROW_WINDOW_TABLE_6F231EA0, 0x6f23_1ea0,
        "行窗表生成器（沿留）"
    );
    assert_eq!(
        FN_TWO_POINT_BRUSH_6F473A10, 0x6f47_3a10,
        "两点刷写辅助体（死码候选）"
    );
    assert_eq!(TILE_CORE_SINGLE_TAIL_SITE, 0x6f47_39ee, "单格支公共尾站");
}

/// C-B2：行填对 u16 per-cell 值语义（OR 玩家掩码多玩家位共存／AND-0x8000
/// 清全部玩家位保 bit15）＋钳形（row≥H jae 退、x0 负→0、x1≥W−1 钳）。
#[test]
fn w2_row_fill_pair_semantics() {
    let mut grid: BlightCellGrid = BlightCellGrid::new();
    // 置位：两玩家位 OR 共存（引擎 or u16,value 直录）。
    row_fill_set(&mut grid, 3, 2, 4, 8, 8, 0x0002);
    row_fill_set(&mut grid, 3, 2, 4, 8, 8, 0x0004);
    assert_eq!(grid[&(2, 3)], 0x0006, "多玩家位 OR 共存");
    assert_eq!(grid[&(4, 3)], 0x0006);
    // 清位：AND 0x8000 清全部玩家位（不对称——非清自身位）。
    row_fill_clear(&mut grid, 3, 2, 4, 8, 8);
    assert!(
        !grid.contains_key(&(2, 3)),
        "清位后空掩码删条目（产品 bit15 恒 0）"
    );
    // bit15 保留形：手工置 bit15 后清位不删条目。
    grid.insert((5, 3), 0x8002);
    row_fill_clear(&mut grid, 3, 5, 5, 8, 8);
    assert_eq!(grid.get(&(5, 3)), Some(&0x8000), "AND 0x8000 保留 bit15");
    // 钳形：x0 负→0（cmovs）、x1≥W−1→W−1（dec+cmp+cmovge）。
    let mut g2: BlightCellGrid = BlightCellGrid::new();
    row_fill_set(&mut g2, 0, -3, 100, 8, 8, 0x0001);
    assert_eq!(g2[&(0, 0)], 0x0001, "x0 负→0");
    assert_eq!(g2[&(7, 0)], 0x0001, "x1 钳 W−1=7");
    assert!(!g2.contains_key(&(8, 0)), "钳外不写");
    // row≥H jae 退（无符号形：负 row 转大无符号亦退）。
    let mut g3: BlightCellGrid = BlightCellGrid::new();
    row_fill_set(&mut g3, 8, 0, 2, 8, 8, 0x0001);
    row_fill_set(&mut g3, -1, 0, 2, 8, 8, 0x0001);
    assert!(g3.is_empty(), "row≥H／负 row 全退");
}

/// C-B3：0x6f1ce680 坐标变换转录（origin/invScale 缩放形＋sar31/not/and
/// 无分支钳位型）。
#[test]
fn w2_grid_cell_xform() {
    let geom = w2_geom(8, 8);
    // 基本换算：int((x−0)×1/128)。
    assert_eq!(grid_cell_of(&geom, 0.0, 0.0), (0, 0));
    assert_eq!(grid_cell_of(&geom, 127.9, 0.0), (0, 0), "f→i 截断");
    assert_eq!(grid_cell_of(&geom, 128.0, 256.0), (1, 2));
    // 负值→0（sar31=−1→not=0→and 0）：引擎无分支钳下界形。
    assert_eq!(grid_cell_of(&geom, -100.0, -1.0), (0, 0));
    // 正超界→W−1/H−1（sar31=0→not=−1→and 界）。
    assert_eq!(grid_cell_of(&geom, 1.0e9, -1.0e9), (7, 0));
    // origin/invScale 显式形（C-B3 公式面——字段值域沿留的缩放验证）。
    let g2 = GridGeom {
        origin: [1024.0, -256.0],
        inv_scale: [1.0 / 64.0, 1.0 / 256.0],
        wh: (100, 50),
        log2_w: 0,
    };
    assert_eq!(
        grid_cell_of(&g2, 1088.0, 0.0),
        (1, 1),
        "(1088−1024)/64=1、(0−(−256))/256=1"
    );
    // f→i 截断（FUN_6f052f30 trunc 形）：y 分量 128/256=0.5→0。
    assert_eq!(grid_cell_of(&g2, 1088.0, -128.0), (1, 0));
}

/// C-B4：CEffectBlight 七字段枚举序定谳消费——vt 实基勘正＋写/读序对拍
/// ＋ref 走查捕获源序。
#[test]
fn w2_effect_save_read_write_order() {
    assert_eq!(
        EFFECT_VT_BASE, 0x6f9a_dca8,
        "CEffectBlight vt 实基（R160 勘正）"
    );
    assert_eq!(
        EFFECT_VT_LEGACY_DUMP_BASE, 0x6f9a_dca0,
        "旧 dump 基＝InstanceGenerator<CEffectBlight> 尾槽"
    );
    assert_eq!(FN_BLIGHT_SAVE_READ, 0x6f47_2f40, "读对偶体（vt+0x4c）");
    assert_eq!(FN_BLIGHT_REF_WALK, 0x6f47_2a20, "ref 走查体（vt+0x44）");
    assert_eq!(
        BLIGHT_REF_WALK_ORDER,
        [0x20, 0x38, 0x3c, 0x44, 0x4c, 0x54, 0x58],
        "捕获源枚举序（FloatMini 三子对象；序列化环走 f32 镜像）"
    );
    // 写→读往返：序全同（写 28B＝读 7×dword 位型）。
    let face = BlightDomainSaveFace {
        fields: [
            0x1122_3344,
            0x0000_0001,
            3.5f32.to_bits(),
            (-2.0f32).to_bits(),
            0.25f32.to_bits(),
            0x0000_00ff,
            0xa5a5_5a5a,
        ],
    };
    let mut w = war3::save::content::WireWriter::new();
    blight_domain_save_write(&mut w, &face);
    let bytes = w.into_bytes();
    assert_eq!(bytes.len(), 28);
    let mut rd = war3::save::content::WireReader::new(&bytes);
    let mut back = BlightDomainSaveFace { fields: [0; 7] };
    blight_domain_save_read(&mut back, &mut rd).expect("读应完整");
    assert_eq!(back.fields, face.fields, "写/读序全同＝枚举序定谳");
}

/// C-B5：0x4fb0000 可破坏物访客链转录记录（tag/致死槽/旗/动作核＋三核布防站）。
#[test]
fn w2_destruct_visitor_chain() {
    assert_eq!(DESTRUCT_CLASS_TAG, 0x2b77_3364, "FUN_6f6a4440 mov eax 直书");
    assert_eq!(FN_DESTRUCT_TAG_GETTER, 0x6f6a_4440);
    assert_eq!(FN_DESTRUCT_KILL_CORE, 0x6f6a_63f0, "动作核（12 条）");
    assert_eq!(DESTRUCT_FLAG_KILLED, 0x100, "[obj+0x20] 已致死旗");
    assert_eq!(VT_SLOT_DESTRUCT_KILL, 0x98, "可破坏物致死槽");
    assert_eq!(FN_DESTRUCT_DEATH_DISPATCH, 0x6f6a_6d60, "死亡状态投递体");
    assert_eq!(FN_VISITOR_TAG_CMP, 0x6f02_fbf0, "tag 同判原语");
    let ch = DESTRUCT_VISITOR_CHAIN;
    assert_eq!(ch.enum_mask, BLIGHT_EVENT_4FB0000);
    assert_eq!(ch.callback, FN_BLIGHT_EVENT_CALLBACK);
    assert_eq!(ch.tag, DESTRUCT_CLASS_TAG);
    assert_eq!(ch.kill_core, FN_DESTRUCT_KILL_CORE);
    assert_eq!(ch.killed_flag, DESTRUCT_FLAG_KILLED);
    assert_eq!(ch.kill_slot, VT_SLOT_DESTRUCT_KILL);
    // 布防三核登记站（FUN_6f472160/6f472320/6f472530 dword 引用面——F 节）。
    assert_eq!(
        war3::world_runtime::player_trig_geom::blight_core::VISITOR_CALLBACK_ARM_SITES,
        [0x6f47_2293, 0x6f47_2475, 0x6f47_2773]
    );
    assert_eq!(
        war3::world_runtime::player_trig_geom::blight_core::FN_SPACE_ENUM_RADIUS,
        0x6f02_f3c0,
        "布防核（E-0269 域归属）"
    );
}

/// C-B6：周期泵/步进体转录——r'=f32([+0x54])×[+0x50] 位型＋arg==0 不步进＋
/// 泵站记录常量。
#[test]
fn w2_effect_step_pump() {
    // arg≠0：步数 +1；r'=f32(steps)×mult。
    let o1 = effect_step_6f472930(0, 32.0, 1, true, 2);
    assert_eq!(o1.steps, 1);
    assert_eq!(f32::from_bits(o1.radius_step_bits), 32.0, "f32(1)×32.0");
    let o2 = effect_step_6f472930(4, 16.0, 1, true, 0x0002);
    assert_eq!(o2.steps, 5);
    assert_eq!(f32::from_bits(o2.radius_step_bits), 80.0, "f32(5)×16.0");
    assert!(o2.flag, "域旗透传（[+0x38]≠0 setne 形）");
    assert_eq!(o2.mask, 0x0002, "u16 掩码透传（[+0x58] movzx）");
    // arg==0：步数不变（cmp/je 形——移除重驱 walk push 0 支）。
    let o0 = effect_step_6f472930(7, 16.0, 0, false, 0);
    assert_eq!(o0.steps, 7);
    assert_eq!(f32::from_bits(o0.radius_step_bits), 112.0);
    // 泵站记录。
    assert_eq!(EFFECT_MSG_PERIODIC, 0x0d01c1);
    assert_eq!(
        EFFECT_PUMP_RECORD.message_slot, 0x0c,
        "vt+0x0c 消息门（实基偏移）"
    );
    assert_eq!(EFFECT_PUMP_RECORD.gate, FN_EFFECT_MESSAGE_GATE);
    assert_eq!(
        FN_EFFECT_MESSAGE_GATE, 0x6f47_3050,
        "消息门体（cmp 0xd01c1→步进）"
    );
    assert_eq!(EFFECT_PUMP_RECORD.rearm, FN_EFFECT_REARM);
    assert_eq!(FN_EFFECT_REARM, 0x6f47_3b10, "重布防体（vt 归属沿留）");
    assert_eq!(EFFECT_PUMP_RECORD.step_fn, FN_EFFECT_STEP);
    assert_eq!(FN_EFFECT_STEP, 0x6f47_2930);
    assert_eq!(
        EFFECT_PUMP_RECORD.step_call_sites,
        [0x6f40_5fcb, 0x6f47_2c5d, 0x6f47_3067, 0x6f47_3b4b],
        "步进体 E8 调用者 4 站（G 节）"
    );
    assert_eq!(
        EFFECT_PUMP_RECORD.redispatch_walk,
        FN_EFFECT_REDISPATCH_WALK
    );
    assert_eq!(FN_EFFECT_REDISPATCH_WALK, 0x6f47_2bf0);
    assert_eq!(EFFECT_PUMP_RECORD.walk_flags, FN_EFFECT_WALK_FLAGS);
    assert_eq!(FN_EFFECT_WALK_FLAGS, 0x6f47_2bd0);
    // 效果对象域锚。
    assert_eq!(FOURCC_XBLI, 0x5862_6c69, "'Xbli'");
    assert_eq!(EFFECT_GENERATOR_SINGLETON, 0x6fbe_7988, "工厂单例槽");
    assert_eq!(
        EFFECT_FLOATMINI_VT, 0x6f96_fd80,
        "FloatMini vt（TIMER-W2 互证）"
    );
    assert_eq!(
        war3::world_runtime::player_trig_geom::blight_core::EFFECT_CAGENT_BASE_VT,
        0x6f95_254c,
        "CAgent 基 vt（TIMER-W2 互证）"
    );
    assert_eq!(EFFECT_STEP_STAT_TAG, 0x6f47_2ab0, "清理支 stat 通知 tag");
    assert_eq!(
        war3::world_runtime::player_trig_geom::blight_core::EFFECT_STEP_CLEANUP_TH,
        0x6fb5_9398,
        "清理支阈值槽（C-B14 值域定谳=0.001f）"
    );
}

// ===== BLIGHT-W3（R166 增补（BLIGHT-EV3）契约消费 C-B8..C-B14，2026-12-08） =====

use war3::world_runtime::camera_fog::fog_map::bresenham_circle_spans;
use war3::world_runtime::player_trig_geom::blight_core::{
    blight_tile_core_fill as w3_fill, build_blight_monitor_6f41cac0, build_blight_sync_6f41da10,
    effect_step_cleanup_reached, effect_step_full_6f472930, row_window_table,
    world_rect_row_6f4736ac, world_rect_single_6f473988, BuildBlightSyncOutcome,
    BLIGHT_CLASS_REGISTRATION, BLIGHT_PARENT_TAG, BUILD_MONITOR_CALL_SITES, BUILD_SYNC_CALL_SITE,
    CLASS_REG_STUB_CALLER, EFFECT_FIELD_PERIOD, EFFECT_FIELD_STEPS, EFFECT_FIELD_STEP_INCREMENT,
    EFFECT_FIELD_TARGET_RADIUS, EFFECT_STEP_CLEANUP_THRESHOLD, FN_ABILITY_ATTACH_6F46DD80,
    FN_ABILITY_CREATE_6F3C5870, FN_ABILITY_KEY_BUILD_A_6F3F8360, FN_ABILITY_KEY_BUILD_B_6F3F7FB0,
    FN_ABILITY_REMOVE_6F471160, FN_BLIGHT_GRID_RECONCILE_6F233960, FN_BUILD_CONSUME_HOST_2,
    FN_EFFECT_STEP_BODY_END, FN_FIND_ABILITY_6F46F440, FN_GENERATOR_DISPOSE_CANDIDATE_6F473080,
    FN_LEND_CHAIN_CORE_6F1012B0, FN_MISMATCH_NOTIFY_6F66EA60, FN_NOISE_PRODUCER_6F2322B0,
    FN_POINT_UNWRAP_6F03B720, FN_ROW_WINDOW_CACHE_6F231E40, FN_ROW_WINDOW_REBUILD_6F2331D0,
    FN_SPAN_ARRAY_GROW_6F232C20, FN_TERRAIN_UPLOAD_6F233DC0, FN_UNIT_FALLBACK_6F038AE0,
    FN_UNIT_NOTIFY_BLIGHTED_6F67CEB0, FN_UNIT_NOTIFY_PLAIN_6F67D180, FN_UPLOAD_SINK_6F770710,
    FN_WORLD_BOUNDS_6F76D960, FN_WORLD_BOUNDS_CORE_6F724E60, GENERATOR_VT, GRID_UPLOAD_MASK_BIT15,
    LEND_MANAGER_SLOT, ROW_WINDOW_CACHE_BASE, ROW_WINDOW_CACHE_CAPACITY,
    TILE_CORE_ROW_TABLE_CALL_WINDOW, UNIT_FLAG_GATE_0X10, UNIT_MISMATCH_GATES,
    VT_SLOT_ABILITY_INIT_84, VT_SLOT_UNIT_POSITION_B8, WORLD_REBUILD_SITES_ADD,
    WORLD_REBUILD_SITES_CLEAR, WORLD_REBUILD_SITES_SINGLE,
};

/// C-B8：行窗表生成式（FUN_6f231ea0 消费形＋fog 单源镜像位等价＋tile 核
/// 集成双行填）。
#[test]
fn w3_row_window_table_generation() {
    // 生成链常量（EV3 ①库引：缓存槽→Bresenham 重建→扩 Span→tile 核调用窗）。
    assert_eq!(FN_ROW_WINDOW_TABLE_6F231EA0, 0x6f23_1ea0);
    assert_eq!(FN_ROW_WINDOW_CACHE_6F231E40, 0x6f23_1e40, "缓存槽取数体");
    assert_eq!(FN_ROW_WINDOW_REBUILD_6F2331D0, 0x6f23_31d0, "八分弧重建体");
    assert_eq!(ROW_WINDOW_CACHE_CAPACITY, 0x6fbe_47a8, "DAT 容量槽");
    assert_eq!(ROW_WINDOW_CACHE_BASE, 0x6fbe_47ac, "DAT 基址槽");
    assert_eq!(FN_SPAN_ARRAY_GROW_6F232C20, 0x6f23_2c20, "扩 Span（8B/行）");
    assert_eq!(
        TILE_CORE_ROW_TABLE_CALL_WINDOW,
        (0x6f47_35e4, 0x6f47_3611),
        "tile 核调用形站窗（EV2 B 节）"
    );
    // 2r+1 行窗（EV2 消费形：行 edi=max(cy−r,0)..min(cy+r,H)、跨度 idx=edi−cy+r）。
    let win = row_window_table(3, 10, 32);
    assert_eq!(win.len(), 7, "2r+1=7 行");
    assert_eq!(win[0], (7, -1, 1), "首行 dy=−3");
    assert_eq!(
        win[3],
        (10, -3, 3),
        "中心行 Span[r]={{−r,+r}}（e0259 §127）"
    );
    assert_eq!(win[6], (13, -1, 1), "尾行 dy=+3");
    // 与 fog 单源位等价（生成式共享 bresenham_circle_spans——e0323 B3.4–B3.6
    // 锁面；对称性结构锚）。
    let spans = bresenham_circle_spans(3);
    assert_eq!(spans.len(), 7);
    for (i, &(row, dx0, dx1)) in win.iter().enumerate() {
        assert_eq!(row, 7 + i as i32, "行序=cy−r+i");
        assert_eq!((dx0, dx1), (spans[i][0], spans[i][1]), "表内容=单源镜像");
        assert_eq!((dx0, dx1), (spans[6 - i][0], spans[6 - i][1]), "对称");
        assert!(dx0 <= 0 && dx1 >= 0);
    }
    // 行窗剪裁：cy=1、h=4 → 行 0..=4（r0=max(−2,0)=0、r1=min(4,4)=4；
    // idx=edi−cy+r=edi+2∈[2,6]——跨度基跳过 max(0,r−cy)=2 行）。
    let clipped = row_window_table(3, 1, 4);
    assert_eq!(clipped.len(), 5);
    assert_eq!(clipped[0].0, 0);
    assert_eq!((clipped[0].1, clipped[0].2), (spans[2][0], spans[2][1]));
    assert_eq!(clipped[4].0, 4);
    // r≤0 → 空表（生成器空域——tile 核 esi≥3 支不会到达）。
    assert!(row_window_table(0, 5, 32).is_empty());
    // tile 核集成：表喂 esi=3 支产双行填站对 (row−1,row)；行窗全窗 7 行→14 站。
    let geom = w2_geom(64, 64);
    let out = w3_fill(&geom, 20, 10, 3, true, 2, Some(&win));
    assert_eq!(out.branch, TileBranch::RowWindow);
    assert_eq!(out.row_fill_calls.len(), 14, "7 行×双行填");
    let (set1, set2, clr1, _clr2) = TILE_CORE_ROWDIRECT_SITES;
    assert_eq!(
        out.row_fill_calls[0],
        (set1, 6, win[0].1 + 20 - 1, 20 + win[0].2)
    );
    assert_eq!(
        out.row_fill_calls[1],
        (set2, 7, win[0].1 + 20 - 1, 20 + win[0].2)
    );
    assert_eq!(
        out.row_fill_calls[13],
        (set2, 13, win[6].1 + 20 - 1, 20 + win[6].2),
        "末行 (edi,edi) 对"
    );
    let outc = w3_fill(&geom, 20, 10, 3, false, 2, Some(&win));
    assert_eq!(outc.row_fill_calls[0].0, clr1, "flag==0 镜像");
}

/// C-B9：0x6f41 两建造体站级转录（监视/同步对四臂×2＋常量钉）。
#[test]
fn w3_build_monitor_sync_pair() {
    // 常量钉（EV3 ②）。
    assert_eq!(FN_BUILD_CONSUME_HOST_1, 0x6f41_cac0, "监视体");
    assert_eq!(FN_BUILD_CONSUME_HOST_2, 0x6f41_da10, "同步体");
    assert_eq!(FN_UNIT_FALLBACK_6F038AE0, 0x6f03_8ae0);
    assert_eq!(FN_POINT_UNWRAP_6F03B720, 0x6f03_b720);
    assert_eq!(VT_SLOT_UNIT_POSITION_B8, 0xb8, "[unit vt+0xb8] 位置提供者");
    assert_eq!(FN_MISMATCH_NOTIFY_6F66EA60, 0x6f66_ea60);
    assert_eq!(UNIT_MISMATCH_GATES, [0x0200_0000, 0x0400_0000]);
    assert_eq!(UNIT_FLAG_GATE_0X10, 0x10);
    assert_eq!(VT_SLOT_ABILITY_INIT_84, 0x84, "[ability vt+0x84] 初始化槽");
    assert_eq!(FN_ABILITY_KEY_BUILD_A_6F3F8360, 0x6f3f_8360);
    assert_eq!(FN_ABILITY_KEY_BUILD_B_6F3F7FB0, 0x6f3f_7fb0);
    assert_eq!(FN_FIND_ABILITY_6F46F440, 0x6f46_f440);
    assert_eq!(FN_ABILITY_REMOVE_6F471160, 0x6f47_1160);
    assert_eq!(FN_ABILITY_CREATE_6F3C5870, 0x6f3c_5870);
    assert_eq!(FN_ABILITY_ATTACH_6F46DD80, 0x6f46_dd80);
    assert_eq!(FN_UNIT_NOTIFY_BLIGHTED_6F67CEB0, 0x6f67_ceb0);
    assert_eq!(FN_UNIT_NOTIFY_PLAIN_6F67D180, 0x6f67_d180);
    assert_eq!(
        BUILD_MONITOR_CALL_SITES,
        [0x6f3f_b7c7, 0x6f40_654c, 0x6f41_9072, 0x6f41_daa6],
        "监视体 E8 调用者恰 4 站"
    );
    assert_eq!(BUILD_SYNC_CALL_SITE, 0x6f64_c9f8, "同步体恰 1 站（0x6f64）");
    // 监视体臂①：expected==actual → 静默（零写面）。
    let m = build_blight_monitor_6f41cac0(true, true, false, true, true, true, true);
    assert!(m.silent && !m.gated_out && !m.blighted_support && !m.plain_side);
    let m = build_blight_monitor_6f41cac0(false, false, true, false, false, false, false);
    assert!(m.silent, "期望=实测=0（0x10 置）同静默");
    // 监视体臂②：失配×门 0x4000000 缺 → 静默跳过（gated_out）。
    let m = build_blight_monitor_6f41cac0(true, false, false, true, true, false, false);
    assert!(m.gated_out && !m.silent && !m.plain_side && !m.blighted_support);
    // 监视体臂③：失配非 blighted（actual=0）→ and ~bit0x80 支。
    let m = build_blight_monitor_6f41cac0(true, false, false, true, true, true, false);
    assert!(m.plain_side && !m.silent && !m.gated_out);
    // 监视体臂③'：前置通知返 0 → 仍进施加（FUN_6f66ea60==0 跳门）。
    let m = build_blight_monitor_6f41cac0(true, false, false, false, false, false, false);
    assert!(m.plain_side, "通知 0＝门组整体跳过");
    // 监视体臂④：失配 blighted（actual=1）∧FindAbility 命中 → 摘除＋or bit0x80。
    let m = build_blight_monitor_6f41cac0(false, true, false, true, true, true, true);
    assert!(m.blighted_support && m.ability_removed);
    // 监视体臂④'：FindAbility 未命中 → 摘除站不达、仍置位＋通知。
    let m = build_blight_monitor_6f41cac0(false, true, false, true, true, true, false);
    assert!(m.blighted_support && !m.ability_removed);
    // 同步体臂①：esi==0∧found → 摘除。
    assert_eq!(
        build_blight_sync_6f41da10(false, true, true, false),
        BuildBlightSyncOutcome::NoAbilityArg { removed: true }
    );
    // 同步体臂②：esi==0∧未found → 零写。
    assert_eq!(
        build_blight_sync_6f41da10(false, false, true, false),
        BuildBlightSyncOutcome::NoAbilityArg { removed: false }
    );
    // 同步体臂③：缺支 → 建＋vt+0x84 初始化＋FUN_6f46dd80 挂通知。
    assert_eq!(
        build_blight_sync_6f41da10(true, false, true, false),
        BuildBlightSyncOutcome::AbilityCreated {
            init_slot: VT_SLOT_ABILITY_INIT_84,
            attach: FN_ABILITY_ATTACH_6F46DD80
        }
    );
    // 同步体臂④：双全∧实测∧门通 → bit0x80 清＋FUN_6f41cac0 重入监视。
    assert_eq!(
        build_blight_sync_6f41da10(true, true, true, false),
        BuildBlightSyncOutcome::ClearedAndMonitored
    );
    // 同步体臂④'：双全∧实测=0 → 保持；双全∧0x10 置 → 保持。
    assert_eq!(
        build_blight_sync_6f41da10(true, true, false, false),
        BuildBlightSyncOutcome::Kept
    );
    assert_eq!(
        build_blight_sync_6f41da10(true, true, true, true),
        BuildBlightSyncOutcome::Kept
    );
}

/// C-B10：'Xbli' 注册/派发通道常量钉（EV3 ③⑧——EV2 归并形退役锚）。
#[test]
fn w3_registry_dispatch_channel() {
    let r = BLIGHT_CLASS_REGISTRATION;
    assert_eq!(r.stub, 0x6f47_30b0, "注册桩（6 条无序言碎片）");
    assert_eq!(r.parent_tag_getter, 0x6f02_19a0, "mov eax,0x2b773361;ret");
    assert_eq!(r.parent_tag, 0x2b77_3361, "父 tag（BE='+w3a'）");
    assert_eq!(BLIGHT_PARENT_TAG, 0x2b77_3361);
    assert_eq!(r.own_tag, 0x5862_6c69, "'Xbli'");
    assert_eq!(r.register, 0x6f03_08c0, "Agile tag 注册站");
    assert_eq!(r.factory, 0x6fbe_7988, "工厂单例＝域对象栈参");
    assert_eq!(r.caller, 0x6f46_95ee, "桩唯一调用者（E-0333 call 带）");
    assert_eq!(CLASS_REG_STUB_CALLER, 0x6f46_95ee);
    // EV2 归并形退役锚：FUN_6f473080 体实止 0x6f4730a4（注册桩≠其含入）。
    assert_eq!(
        FN_GENERATOR_DISPOSE_CANDIDATE_6F473080, 0x6f47_3080,
        "EV2「含入=FUN_6f473080」＝find_entry 回溯归并形（体止 0x6f4730a4）"
    );
    // 借出链（EV3 ⑧）：核体＋BSS 单例槽＋生成器 vt 三槽。
    assert_eq!(FN_LEND_CHAIN_CORE_6F1012B0, 0x6f10_12b0, "借出链核 30 条");
    assert_eq!(
        LEND_MANAGER_SLOT, 0x6fbc_5fb0,
        "BSS 单例（无文件镜像＝[mgr+0x10] 静态不可达）"
    );
    assert_eq!(GENERATOR_VT, 0x6f9a_dc98, "生成器 vt");
    // create 槽零 E8 成因＝纯虚调面（vt slot0 唯一 imm 引用＝vt 槽本身）。
    assert_eq!(
        war3::world_runtime::player_trig_geom::blight_core::EFFECT_GENERATOR_SINGLETON,
        r.factory
    );
}

/// C-B11：死码定谳零消费面（注记锚——四通道全零不落码；callee 活性站表对合）。
#[test]
fn w3_dead_code_adjudication() {
    assert_eq!(FN_TWO_POINT_BRUSH_6F473A10, 0x6f47_3a10, "死码体入口");
    assert_eq!(
        FN_GENERATOR_DISPOSE_CANDIDATE_6F473080, 0x6f47_3080,
        "第二死码候选（同判据登记不消费）"
    );
    // callee 0x6f473a70 活（E8 9 站＝三核 8 站＋死码体内 0x6f473a5a）——
    // TILE_CORE_BRUSH_SITES 第 7 站即死码体内站（∉FUN_6f473180，R160 勘正）。
    assert_eq!(TILE_CORE_BRUSH_SITES.len(), 7);
    assert_eq!(
        TILE_CORE_BRUSH_SITES[6], 0x6f47_3a5a,
        "第 7 站＝死码体内站（EV3 D 节 9 站表末位对合）"
    );
    assert_eq!(
        FN_BLIGHT_BRUSH, 0x6f47_3a70,
        "刷写原语活（EV3 D 节：E8 9 站含死码体内站）"
    );
}

/// C-B12：esi≥3 支世界重建公式（y-first rect＋origin 对显式输入＋软链位型）。
#[test]
fn w3_world_rect_rebuild() {
    assert_eq!(
        FN_WORLD_BOUNDS_6F76D960, 0x6f76_d960,
        "四界 getter（edx=0 支）"
    );
    assert_eq!(FN_WORLD_BOUNDS_CORE_6F724E60, 0x6f72_4e60, "四界核");
    assert_eq!(
        WORLD_REBUILD_SITES_ADD,
        (0x6f47_36ac, 0x6f47_37a4),
        "flag≠0 支站窗"
    );
    assert_eq!(
        WORLD_REBUILD_SITES_CLEAR,
        (0x6f47_382b, 0x6f47_391f),
        "flag==0 镜像支站窗"
    );
    assert_eq!(
        WORLD_REBUILD_SITES_SINGLE,
        (0x6f47_3988, 0x6f47_39f6),
        "单格支站窗"
    );
    // origin=(0,0)：edi=5/x0c=2/x1c=6 → y-first {512,128,768,896}（全整确位型）。
    let r = world_rect_row_6f4736ac(5, 2, 6, [0.0, 0.0]);
    assert_eq!(r, [512.0, 128.0, 768.0, 896.0], "y-first 四元组");
    assert!(r[0] < r[2] && r[1] < r[3], "y_min<y_max ∧ x_min<x_max");
    // 基面加合（origin 对＝CFogOfWarMap +0x48/+0x44 运行期值——显式输入）：
    // origin=[−1024,−2048]（origin_x=−1024、origin_y=−2048）。
    let r = world_rect_row_6f4736ac(5, 2, 6, [-1024.0, -2048.0]);
    assert_eq!(
        r,
        [
            512.0 - 2048.0, // y_min=4×128+origin_y
            128.0 - 1024.0, // x_min=1×128+origin_x
            768.0 - 2048.0, // y_max=6×128+origin_y
            896.0 - 1024.0, // x_max=7×128+origin_x
        ],
        "origin_y 进 y 侧／origin_x 进 x 侧（+0x44/+0x48 语义）"
    );
    // 单格支：对齐中心 ±128 不加基面（y-first 同构）。
    let s = world_rect_single_6f473988(128.0, 384.0);
    assert_eq!(s, [256.0, 0.0, 512.0, 256.0]);
    // x1 端含式双证（EV3 ⑤）：世界跨 (x1c+1)×128＝x_max 即 0x6f0304f0 实参序。
    assert_eq!(
        world_rect_row_6f4736ac(1, 1, 1, [0.0, 0.0]),
        [0.0, 0.0, 256.0, 256.0],
        "edi=1/x0c=1/x1c=1（单行单格窗）"
    );
}

/// C-B13：bit15 位域机制承载（上传掩码/清除保留/噪点同表双生产者勘正候选面）。
#[test]
fn w3_bit15_upload_face() {
    assert_eq!(
        FN_BLIGHT_GRID_RECONCILE_6F233960, 0x6f23_3960,
        "对账写回体（157 条）"
    );
    assert_eq!(FN_TERRAIN_UPLOAD_6F233DC0, 0x6f23_3dc0, "上传驱动（14 条）");
    assert_eq!(FN_UPLOAD_SINK_6F770710, 0x6f77_0710, "渲染上传接收核");
    assert_eq!(FN_NOISE_PRODUCER_6F2322B0, 0x6f23_22b0, "噪点 |=0x7fff 核");
    assert_eq!(GRID_UPLOAD_MASK_BIT15, 0x8000);
    // 上传掩码形：mask=u16([+0x3c])|0x8000（恒置位）。
    let base: u16 = 0x0002;
    assert_eq!(base | GRID_UPLOAD_MASK_BIT15, 0x8002);
    // 清除保留（FUN_6f2334f0 AND 0x8000——C-B2 已落，本处对 bit15 渲染面
    // 语义复锚）：bit15 存活格清玩家位后仍留 0x8000。
    let mut grid: BlightCellGrid = std::collections::BTreeMap::new();
    row_fill_set(&mut grid, 0, 0, 2, 8, 8, 0x8000 | 0x0002);
    row_fill_clear(&mut grid, 0, 0, 2, 8, 8);
    for (_, v) in grid.iter() {
        assert_eq!(*v, 0x8000, "玩家位清零、bit15 保留＝上传参与位存活");
    }
    // 噪点同表共存（FUN_6f2322b0 `or word,0x7fff` 站位等价）：|0x7fff 不触
    // bit15（双生产者勘正候选面——e0259 §58）。
    let v = 0x8000u16 | 0x0004;
    assert_eq!(v | 0x7fff, 0x8000 | 0x7fff, "bit15 不被噪点支清除");
    assert_eq!(0x8000u16 & 0x7fff, 0, "噪点位域=bits0-14（与 bit15 分立）");
}

/// C-B14：收敛阈值 0.001f＋扩张动画模型（清理谓词位型＋全体流门/收尾）。
#[test]
fn w3_effect_step_cleanup_threshold() {
    // 阈值位型（0x6fb59398 文件镜像 u32=0x3a83126f）。
    assert_eq!(EFFECT_STEP_CLEANUP_THRESHOLD.to_bits(), 0x3a831_26f);
    assert_eq!(EFFECT_STEP_CLEANUP_THRESHOLD, 0.001);
    // 体末址补录（EV2 记 65 条＝计数口径差）。
    assert_eq!(FN_EFFECT_STEP_BODY_END, 0x6f47_2a0d);
    // 动画模型字段语义（EV3 ⑦）。
    assert_eq!(EFFECT_FIELD_TARGET_RADIUS, 0x40, "[+0x40] 目标半径");
    assert_eq!(EFFECT_FIELD_STEP_INCREMENT, 0x50, "[+0x50] 每步增量");
    assert_eq!(EFFECT_FIELD_PERIOD, 0x48, "[+0x48] 周期");
    assert_eq!(EFFECT_FIELD_STEPS, 0x54, "[+0x54] 步数");
    // 清理谓词：|d|<0.001 → 收尾（comiss 0x6fb59398 ja）。
    assert!(effect_step_cleanup_reached(100.0, 100.0), "|d|=0<0.001");
    assert!(
        effect_step_cleanup_reached(100.0005, 100.0),
        "|d|=0.0005<0.001"
    );
    // r'>target → 收尾（comiss jbe 反门——越过目标面）。
    assert!(effect_step_cleanup_reached(100.5, 100.0), "r'>target");
    // r'<target 且 |d|≥阈值 → 继续。
    assert!(!effect_step_cleanup_reached(50.0, 99.0), "扩张中（|d|=49）");
    assert!(!effect_step_cleanup_reached(0.0, 128.0), "首步（步数 0）");
    // 全体流：gate 关=清理检查整支跳过（cmp [+0x30],0 je）。
    let o = effect_step_full_6f472930(0, 64.0, 1, true, 2, 32.0, false);
    assert!(!o.cleanup_gate && !o.cleanup_reached && !o.disarm);
    assert_eq!(o.stat_walk, 0);
    assert_eq!(f32::from_bits(o.step.radius_step_bits), 64.0, "步进段单源");
    // gate 开∧到达（steps=3→r'=192>target=128）→ 撤布防＋stat tag 走查。
    let o = effect_step_full_6f472930(2, 64.0, 1, true, 2, 128.0, true);
    assert!(o.cleanup_gate && o.cleanup_reached && o.disarm);
    assert_eq!(
        o.stat_walk, EFFECT_STEP_STAT_TAG,
        "FUN_6f02f230 edx=0x6f472ab0 通知走查"
    );
    // gate 开∧未到达 → 不收尾。
    let o = effect_step_full_6f472930(0, 32.0, 1, true, 2, 128.0, true);
    assert!(o.cleanup_gate && !o.cleanup_reached && !o.disarm && o.stat_walk == 0);
}

/// C-B7：寻路位 0x20 读写对站级锚＋IsPointBlighted 薄包装＋0x6f41 两建造
/// 消费站。
#[test]
fn w2_path_bit_reader_sites() {
    assert_eq!(FN_PATH_BIT_WRITE_6F0304F0, 0x6f03_04f0, "写原语（dl=0x20）");
    assert_eq!(FN_PATH_BIT_READ_6F030E80, 0x6f03_0e80, "读原语（位参打包）");
    assert_eq!(
        FN_IS_POINT_BLIGHTED, 0x6f1e_8250,
        "薄包装（native 表 1299 行对合）"
    );
    let entry = NATIVE_TABLE
        .iter()
        .find(|e| e.name == "IsPointBlighted")
        .expect("在表");
    assert_eq!(entry.fn_va, 0x6f1e_8250);
    assert_eq!(entry.sig, "(RR)B");
    assert_eq!(
        PATH_BIT_0X20_READERS,
        [0x6f1e_825d, 0x6f41_cb16, 0x6f41_da8e, 0x6f6a_39d4],
        "0x20 位读者恰 4 站（N12）"
    );
    assert_eq!(
        BUILD_DOMAIN_CONSUME_SITES,
        [0x6f41_cb16, 0x6f41_da8e],
        "0x6f41 建造域两站（深体沿留＝建筑窗接口）"
    );
    assert_eq!(FN_BUILD_CONSUME_HOST_1, 0x6f41_cac0, "站 0x6f41cb16 含入体");
}

/// 行为面（BLIGHT-W2）：SetBlightLoc esi 分段（esi≤2 定谳矩形精确化／esi≥3
/// 近似沿留）＋radius≤0→esi=0→单格 2×2（推翻旧零格退化面）＋玩家掩码格网
/// 位写（OR 共存/清除全清）。
#[test]
fn w2_set_blight_loc_branches() {
    let mut core = TickExecCore::new();
    let p1 = player(&mut core, 1);
    let p2 = player(&mut core, 2);
    fn grid(core: &TickExecCore) -> &BlightCellGrid {
        &core.player_trig_geom().geom.blight_cells
    }
    // esi=0（radius=0）：单格支 2×2（格心=对齐中心/128＝(2,2)）。
    let loc0 = location(&mut core, 256.0, 256.0);
    call_ok(
        &mut core,
        "SetBlightLoc",
        &[sl_h(p1), sl_h(loc0), sl_r(0.0), sl_b(true)],
    );
    let got: Vec<(i32, i32)> = grid(&core).keys().copied().collect();
    assert_eq!(got.len(), 4, "radius=0→esi=0→2×2（R160 定谳）");
    for c in [(1, 1), (1, 2), (2, 1), (2, 2)] {
        assert!(got.contains(&c), "单格支矩形含 {c:?}");
    }
    assert_eq!(grid(&core)[&(2, 2)], 0x0002, "slot1 掩码 2");
    // esi=1（radius 64→r'=128）：第二单格支 2×2（域内点 (640,512)→格 (5,4)，
    // 与前者不重叠；默认 TerrainDomain=[0,1024]×[0,768] margin=128）。
    let loc1 = location(&mut core, 640.0, 512.0);
    call_ok(
        &mut core,
        "SetBlightLoc",
        &[sl_h(p2), sl_h(loc1), sl_r(64.0), sl_b(true)],
    );
    let got1: Vec<(i32, i32)> = grid(&core).keys().copied().collect();
    assert_eq!(got1.len(), 4 + 4, "esi=1→又一 2×2（域内不重叠）");
    for c in [(4, 3), (4, 4), (5, 3), (5, 4)] {
        assert!(got1.contains(&c), "第二单格支矩形含 {c:?}（got1={got1:?}）");
    }
    assert_eq!(grid(&core)[&(5, 4)], 0x0004, "slot2 掩码 4");
    // esi=2（radius 300→r'=256）：十字盘 24 格（原 U-M12 近似换定谳矩形；
    // 输入 (500,500)→对齐中心 (512,512) 格 (4,4)——cx,cy≥3 取全 24 格形，
    // 近负域中心的负偏移角被刷写原语钳＝引擎忠实收缩形）。
    let loc2 = location(&mut core, 500.0, 500.0);
    call_ok(
        &mut core,
        "SetBlightLoc",
        &[sl_h(p1), sl_h(loc2), sl_r(300.0), sl_b(true)],
    );
    let got2: Vec<(i32, i32)> = grid(&core).keys().copied().collect();
    let cross: Vec<(i32, i32)> = {
        let mut v = Vec::new();
        for gy in 3..=4 {
            for gx in 1..=6 {
                v.push((gx, gy));
            }
        }
        for gx in 2..=5 {
            v.push((gx, 2));
            v.push((gx, 5));
        }
        for gx in 3..=4 {
            v.push((gx, 1));
            v.push((gx, 6));
        }
        v
    };
    let cross_count = cross.iter().filter(|c| got2.contains(c)).count();
    assert_eq!(cross_count, 24, "esi=2 十字盘 24 格全写（格心 (4,4)）");
    // 与既有 8 格交叠＝横条含第二单格支 2×2 全部（(4,3),(4,4),(5,3),(5,4)）。
    assert_eq!(
        got2.len(),
        8 + 24 - 5,
        "总格数＝8 既有＋24 十字盘−5 交叠（横条 4＋上条 (2,2)）"
    );
    // 同格双玩家 OR 共存：slot2 单格支叠上十字盘西北角格 (1,1)。
    let loc3 = location(&mut core, 320.0, 384.0);
    call_ok(
        &mut core,
        "SetBlightLoc",
        &[sl_h(p2), sl_h(loc3), sl_r(64.0), sl_b(true)],
    );
    let rec = core
        .player_trig_geom()
        .geom
        .blight_loc_log
        .last()
        .expect("记录应在库")
        .clone();
    assert_eq!(
        rec.center_aligned,
        [384.0, 384.0],
        "对齐中心（320→384＝+64 门）"
    );
    assert_eq!(
        grid(&core)[&(3, 3)],
        0x0002 | 0x0004,
        "单格支 [2,2,3,3] 交叠十字盘横条格 (3,3)——OR 共存（C-B2）"
    );
    // add=false：清除支=AND 0x8000 清全部玩家位（含他玩家位）。
    call_ok(
        &mut core,
        "SetBlightLoc",
        &[sl_h(p1), sl_h(loc3), sl_r(64.0), sl_b(false)],
    );
    assert!(
        !grid(&core).contains_key(&(3, 3)),
        "清除全清（AND 0x8000，产品 bit15 恒 0＝删条目）"
    );
    // esi≥3（radius 600→r'=640→esi=5）：行窗表沿留＝U-M12 圆域近似（在案面；
    // 域内点 (640,512)——圆域被 blight_bounds 钳界内）。
    let loc4 = location(&mut core, 640.0, 512.0);
    call_ok(
        &mut core,
        "SetBlightLoc",
        &[sl_h(p1), sl_h(loc4), sl_r(600.0), sl_b(true)],
    );
    let rec4 = core
        .player_trig_geom()
        .geom
        .blight_loc_log
        .last()
        .expect("记录应在库")
        .clone();
    assert_eq!(rec4.radius_aligned.to_bits(), 640.0f32.to_bits(), "r'=640");
    let approx =
        war3::world_runtime::misc_ui_flow::world_aux::blight_disc_cells(640.0, 512.0, 640.0, None);
    assert!(!approx.is_empty(), "esi≥3 近似面在案（非空）");
    assert!(
        grid(&core).keys().any(|k| approx.contains(k)),
        "esi≥3 格效果经近似面写入"
    );
}

/// 行为面（BLIGHT-W2）：SetBlight 共核 esi 分段＋SetBlightPoint 对齐形
/// 格量化（非对齐世界点 x=100→格 1——与 floor 直接量化差 {0,1} 面锁定）。
#[test]
fn w2_set_blight_and_point_align() {
    let mut core = TickExecCore::new();
    let p1 = player(&mut core, 1);
    // SetBlight radius=0→单格支 2×2（对齐中心 (0,0)→格 (0,0)）。
    call_ok(
        &mut core,
        "SetBlight",
        &[sl_h(p1), sl_r(0.0), sl_r(0.0), sl_r(0.0), sl_b(true)],
    );
    let got: Vec<(i32, i32)> = core
        .player_trig_geom()
        .geom
        .blight_cells
        .keys()
        .copied()
        .collect();
    // 对齐中心 (0,0)→单格支矩形 [−1,−1,0,0]——负半边被刷写原语 0x6f473a70
    // 负→0 钳（R152 直录 test+cmovs）＝引擎忠实形 1 格；cx≥1 时全 2×2
    // （w2_set_blight_loc_branches 第一段 (256,256)→4 格对证）。
    assert_eq!(got.len(), 1, "esi=0 单格支（(0,0) 中心＝负半边被原语钳）");
    assert!(got.contains(&(0, 0)), "余格 (0,0)");
    // SetBlightPoint：非对齐点 x=100 → 对齐形格 1（align(100)=128）。
    call_ok(
        &mut core,
        "SetBlightPoint",
        &[sl_h(p1), sl_r(100.0), sl_r(300.0), sl_b(true)],
    );
    let got = &core.player_trig_geom().geom.blight_cells;
    assert!(
        got.contains_key(&(1, 2)),
        "对齐形格量化：x=100→格 1（align 128）、y=300→格 2（align 256）"
    );
    assert_eq!(
        war3::world_runtime::misc_ui_flow::world_aux::blight_cell_aligned(100.0, 300.0),
        (1, 2),
        "对齐形函数直验"
    );
    assert_eq!(
        war3::world_runtime::misc_ui_flow::world_aux::blight_cell_of(100.0, 300.0),
        (0, 2),
        "floor 直接量化语义不动（fmod 分解测试锚——差 0/1 面在案）"
    );
    // 对齐点两者同格（幂等域）。
    assert_eq!(
        war3::world_runtime::misc_ui_flow::world_aux::blight_cell_aligned(256.0, 256.0),
        (2, 2)
    );
    assert_eq!(
        war3::world_runtime::misc_ui_flow::world_aux::blight_cell_of(256.0, 256.0),
        (2, 2)
    );
}

// ===== BLIGHT-W4（R173 增补（BLIGHT-EV4）契约消费 C-B15..C-B23，2026-12-08） =====
//
// 预期值机械解析自 `evidence/summaries/blight-ev4-static.txt`（77,858 B，
// sha256 f2a206c4…ff400，23/23 PASS）：表类断言（生成器 3 槽/CEffectBlight 30
// 槽/54 子 tag）在测试期解析摘要枚举直拍，不手抄；站级/谓词断言锚 [PASS] 行
// 与体档行在档。注记类（C-B15/20/21/22）＝常量组与注记；机制类
//（C-B16/17/18/19/23）＝转录函数与常量。

use war3::world_runtime::player_trig_geom::blight_core::{
    carry_flag_set_arg_branch, create_flag_query_6f66ea60, white_mask_6f233df0,
    white_mask_alliance_fields, ABILITY_CREATE_CALLER, ABILITY_CREATE_KEY_SITE,
    ABILITY_CREATE_LEND_SITE, ABILITY_CREATE_TAGCMP_SITE, ABILITY_CREATE_TAGRES_SITE,
    ABILITY_KEY_ABLR, ABILITY_KEY_ACRG, ABILITY_KEY_BABR, AGILE_TABLE_SLOT, ATTACH_CTX_SLOTS,
    ATTACH_GATE_BIT, ATTACH_GATE_SITE, ATTACH_REC_SLOTS, ATTACH_VT_KIND_SLOT,
    BIT15_CLEAR_RETAIN_SITE, BIT15_NOISE_AVOID_SITE, BIT15_UPLOAD_FORCE_SITE,
    BIT15_WRITE_MOVZX_SITE, BIT15_WRITE_SHL_SITE, BIT15_WRITE_SLOT_SITE, CARRY_CENSUS_TEST,
    CARRY_CENSUS_TOTAL, CARRY_CLEAR_CALLERS, CARRY_FLAG_PROTOCOL, CARRY_SET_CALLERS,
    CGAMESTATE_SLOT, EFFECT_CLASS_RECORD_ADDR, EFFECT_COL_FIELD, EFFECT_COL_VALUE, EFFECT_VT_SLOTS,
    FN_ABILITY_KEY_ACRG_6F57B380, FN_ANGLE_TO_WORLD_6F7203E0, FN_GENERATOR_DESTROY_6F472B80,
    FN_GENERATOR_POOL_MGMT_6F472A90, FN_HANDLE_RESOLVE_6F037350, FN_KIND_SELECTOR_6F66EF30,
    FN_LEND_EVENT_CORE_6F0F3470, FN_LEND_EVENT_HANDLER_6F0307E0, FN_LEND_HIT_BODY_6F03A760,
    FN_LEND_MISS_FALLBACK_6F102450, FN_LEND_Q_FREE_POP_6F03A170, FN_LEND_RESOLVER_6F02F040,
    FN_LOCAL_MASK_INIT_6F233DF0, FN_OBSERVER_QUERY_6F039860, FN_PLAYER_SLOT_RESOLVE_6F1C3330,
    FN_QUEUE_ITER_6F044150, GENERATOR_COL_FIELD, GENERATOR_COL_VALUE, GENERATOR_VT_SLOTS,
    KINDSEL_TABLE_BASE, KINDSEL_TABLE_CAP, KINDSEL_VALUE_SLOT, LEND_INSTANCE_SLOT, LEND_Q_VT,
    LEND_Q_VT_SLOT17, LEND_Q_VT_SLOT3, LEND_RESOLVER_DEFAULT, LEND_RESOLVER_OVERWRITE_SITE,
    LEND_SITE_HASH, LEND_SITE_HIT, LEND_SITE_MASK, LEND_SITE_MGR, LEND_SITE_MISS,
    LEND_WRAPPER_TAIL_SITE, MASK_12P_SITE, MASK_FULL_SITE, MASK_OBSERVER_SITE, MASK_SLOT_SITE,
    MASK_STATUS_SITE, NOTIFYQ_MASK_BIT16, NOTIFYQ_MASK_BIT27, NOTIFYQ_MASK_BIT7, NOTIFYQ_SITE_ARG,
    NOTIFYQ_SITE_BIT16, NOTIFYQ_SITE_BIT27, NOTIFY_CLEAR_CALLERS, NOTIFY_FLAG_BIT,
    NOTIFY_QUERY_E8_CALLERS, NOTIFY_QUERY_E9_TAIL, NOTIFY_SET_CALLERS, NOTIFY_SHARED_TAIL,
    REMOVE_GATE_BIT, REMOVE_GATE_SITE, REMOVE_OR_SITE, REMOVE_QUEUE_NOTIFY_SLOT, REMOVE_QUEUE_SLOT,
    SYNC_CALL_SITE, SYNC_HOST_6F64C990, SYNC_HOST_CALLERS, SYNC_HOST_CALL_TABLE, SYNC_KIND1_ARM,
    SYNC_KIND3_ARM, SYNC_KINDSEL_SITE, SYNC_KIND_FALLBACK_SLOT, SYNC_KIND_VT_SLOT,
    SYNC_SETENL_SITE, W3A_BEXP_STUB, W3A_CHILD_TAGS, W3A_HDLR_CALL, W3A_NON_STUB_CALLERS,
    W3A_PARENT_TAG_AGA, W3A_ROOT_REG_SITE, WHITE_MASK_12_PLAYERS, WHITE_MASK_ALL_OPEN,
};

/// 摘要机械解析：`slotN (+0xXX) = 0xVALUE` 枚举（节标后首个连续段）。
fn parse_slot_values(lines: &[&str], marker: &str) -> Vec<u32> {
    let start = lines
        .iter()
        .position(|l| l.contains(marker))
        .unwrap_or_else(|| panic!("摘要缺节标：{marker}"));
    let mut out = Vec::new();
    for line in &lines[start + 1..] {
        let t = line.trim();
        let Some(rest) = t.strip_prefix("slot") else {
            if !out.is_empty() {
                break;
            }
            continue;
        };
        let Some(v) = rest
            .split('=')
            .nth(1)
            .and_then(|s| s.trim().strip_prefix("0x"))
        else {
            break;
        };
        out.push(u32::from_str_radix(v, 16).expect("槽值 hex"));
    }
    out
}

/// 摘要机械解析：`0xVALUE 'TAG'` 子 tag 枚举。
fn parse_w3a_tags(lines: &[&str], marker: &str) -> Vec<u32> {
    let start = lines
        .iter()
        .position(|l| l.contains(marker))
        .unwrap_or_else(|| panic!("摘要缺节标：{marker}"));
    let mut out = Vec::new();
    for line in &lines[start + 1..] {
        let t = line.trim();
        let Some(hex) = t.strip_prefix("0x") else {
            if !out.is_empty() {
                break;
            }
            continue;
        };
        out.push(u32::from_str_radix(&hex[..8], 16).expect("tag hex"));
    }
    out
}

fn ev4_summary() -> String {
    std::fs::read_to_string(repo_root().join("evidence/summaries/blight-ev4-static.txt"))
        .expect("blight-ev4 摘要在库")
}

/// C-B15：GEN-VT 边界定谳（生成器 vt 恰 3 槽＋CEffectBlight vt 30 槽表＋COL
/// 封界＋勘误候选字节基——表类机械对拍摘要枚举）。
#[test]
fn w4_gen_vt_boundary() {
    assert_eq!(GENERATOR_VT, 0x6f9a_dc98, "生成器 vt（C-B10 复锚）");
    assert_eq!(
        GENERATOR_COL_FIELD + 4,
        GENERATOR_VT,
        "COL 场在 vt 前一 dword"
    );
    assert_eq!(GENERATOR_COL_VALUE, 0x6fa9_06c8);
    assert_eq!(EFFECT_COL_FIELD, GENERATOR_VT + 0xc, "3 槽后沿=COL 封界");
    assert_eq!(EFFECT_COL_VALUE, 0x6fa9_0670);
    assert_eq!(EFFECT_COL_FIELD + 4, EFFECT_VT_BASE, "CEffectBlight vt 基");
    assert_eq!(
        EFFECT_VT_BASE + 0x78,
        EFFECT_CLASS_RECORD_ADDR,
        "+0x78 类记录锚"
    );
    // 机械对拍：生成器 3 槽表（GV 节「生成器 vt 实槽表」）。
    let st = ev4_summary();
    let lines: Vec<&str> = st.lines().collect();
    let gen = parse_slot_values(&lines, "生成器 vt 实槽表");
    assert_eq!(gen.len(), 3, "生成器 vt 恰 3 槽");
    assert_eq!(GENERATOR_VT_SLOTS, gen.as_slice(), "3 槽表（GV 直录）");
    assert_eq!(GENERATOR_VT_SLOTS[0], 0x6f47_2c80, "slot0=create");
    assert_eq!(
        GENERATOR_VT_SLOTS[1], FN_GENERATOR_DESTROY_6F472B80,
        "slot1=destroy"
    );
    assert_eq!(
        GENERATOR_VT_SLOTS[2], FN_GENERATOR_POOL_MGMT_6F472A90,
        "slot2=池管理"
    );
    // 机械对拍：CEffectBlight vt 30 槽表（GV 节「起槽值枚举」）。
    let eff = parse_slot_values(&lines, "起槽值枚举");
    assert_eq!(eff.len(), 30, "CEffectBlight vt 30 槽");
    assert_eq!(EFFECT_VT_SLOTS, eff.as_slice(), "30 槽表（GV 直录）");
    // 五锚（消息门/tag getter/ref 走查/写体/读对偶）。
    assert_eq!(EFFECT_VT_SLOTS[3], FN_EFFECT_MESSAGE_GATE, "vt+0x0c 消息门");
    assert_eq!(EFFECT_VT_SLOTS[7], 0x6f47_2d90, "vt+0x1c 'Xbli' tag getter");
    assert_eq!(EFFECT_VT_SLOTS[17], 0x6f47_2a20, "vt+0x44 ref 走查体");
    assert_eq!(EFFECT_VT_SLOTS[18], 0x6f47_3110, "vt+0x48 七字段写体");
    assert_eq!(
        EFFECT_VT_SLOTS[18], FN_BLIGHT_SAVE_WRITE,
        "save 域写体交叉（W1 复锚）"
    );
    assert_eq!(EFFECT_VT_SLOTS[19], 0x6f47_2f40, "vt+0x4c 读对偶");
    // 勘误候选字节基：EV3「生成器 vt slot11」值所在址=CEffectBlight vt+0x1c。
    assert_eq!(EFFECT_VT_BASE + 0x1c, 0x6f9a_dcc4);
    assert_eq!(EFFECT_VT_SLOTS[7], 0x6f47_2d90, "slot7 即勘误候选值所在槽");
    // 摘要锚（GV 节 [PASS] 行＋槽枚举行＋死码 vt 零出现）。
    for anchor in [
        "[PASS] GV.生成器 vt 恰 3 槽={create 0x6f472c80, slot1, slot2=0x6f472a90 尾槽}",
        "[PASS] GV.勘误候选字节基：EV3「生成器 vt slot11」值 0x6f472d90 的所在址 0x6f9adcc4=CEffectBlight vt+0x1c",
        "      slot7 (+0x1c) = 0x6f472d90",
        "      → .text 指针段止于 slot30（+0x78 处值 0x66664543 非 .text）",
        "      dump [0x6f9adc90,0x6f9ade40) 内出现=无",
    ] {
        assert!(st.contains(anchor), "ev4 摘要缺锚：{anchor}");
    }
}

/// C-B16：bit4='Acrg' 携带旗机制（键三件＋置/清对站级＋普查计数＋arg 支
/// 真值表＋两建体消费语义）。
#[test]
fn w4_carry_flag_protocol() {
    assert_eq!(ABILITY_KEY_BABR, 0x4261_6272, "'Babr'（监视体臂键）");
    assert_eq!(ABILITY_KEY_ABLR, 0x4162_6c72, "'Ablr'（同步体臂键）");
    assert_eq!(
        ABILITY_KEY_ACRG, 0x4163_7267,
        "'Acrg'（清位体臂键=bit4 业务键）"
    );
    assert_eq!(FN_ABILITY_KEY_BUILD_A_6F3F8360, 0x6f3f_8360);
    assert_eq!(FN_ABILITY_KEY_BUILD_B_6F3F7FB0, 0x6f3f_7fb0);
    assert_eq!(FN_ABILITY_KEY_ACRG_6F57B380, 0x6f57_b380);
    // 置/清对协议定谳值。
    let p = CARRY_FLAG_PROTOCOL;
    assert_eq!(p.key, ABILITY_KEY_ACRG);
    assert_eq!(p.key_getter, 0x6f57_b380);
    assert_eq!(p.set_body, 0x6f47_18c0);
    assert_eq!(p.set_site, 0x6f47_18c7, "or dword [esi+0x5c],0x10");
    assert_eq!(p.factory, 0x6f46_bca0);
    assert_eq!(p.factory_site, 0x6f47_18cb, "工厂 E8 唯一调用者站");
    assert_eq!(p.init_slot, VT_SLOT_ABILITY_INIT_84, "[记录 vt+0x84]");
    assert_eq!(p.attach, 0x6f46_dd80);
    assert_eq!(p.ctx_tag, 0x2b61_676c, "'+agl' 上下文门");
    assert_eq!(p.ctx_slots, [0x14, 0x18]);
    assert_eq!(p.rec_slots, [0x6c, 0x70], "arg==0 支双 −1 槽对");
    assert_eq!(p.clear_body, 0x6f46_e570);
    assert_eq!(p.clear_site, 0x6f46_e590, "and dword [esi+0x5c],0xffffffef");
    assert_eq!(p.remove, 0x6f47_1160);
    assert_eq!(p.gate_sites, [0x6f41_cb1f, 0x6f41_da97], "两建体 gate 站");
    assert_eq!(FN_HANDLE_RESOLVE_6F037350, 0x6f03_7350);
    // 调用者面。
    assert_eq!(
        CARRY_SET_CALLERS,
        [0x6f4f_a5eb, 0x6f58_24d9],
        "置位体 E8 恰 2 站"
    );
    assert_eq!(
        CARRY_CLEAR_CALLERS,
        [
            0x6f4e_2a01,
            0x6f57_0033,
            0x6f57_dc6a,
            0x6f57_de68,
            0x6f5c_8c7e,
            0x6f67_800e,
        ],
        "清位体 E8 恰 6 站"
    );
    // 普查：40 站＝测形 38＋置形 1＋清形 1（写站恰一对定谳）。
    assert_eq!(CARRY_CENSUS_TOTAL, 40);
    assert_eq!(CARRY_CENSUS_TEST, 38);
    assert_eq!(UNIT_FLAG_GATE_0X10, 0x10);
    // arg 支转录真值表（0x6f4718e8..0x6f47192e）。
    assert_eq!(
        carry_flag_set_arg_branch(true, true, true, [7, 9]),
        [7, 9],
        "全门通→记录 {{+0x6c,+0x70}}=[ctx+0x14,+0x18]"
    );
    assert_eq!(
        carry_flag_set_arg_branch(false, true, true, [7, 9]),
        [u32::MAX; 2],
        "arg==0→双 −1"
    );
    assert_eq!(
        carry_flag_set_arg_branch(true, false, true, [7, 9]),
        [u32::MAX; 2],
        "句柄解析 miss→双 −1"
    );
    assert_eq!(
        carry_flag_set_arg_branch(true, true, false, [7, 9]),
        [u32::MAX; 2],
        "'+agl' 门拦→双 −1"
    );
    // 消费语义：bit4 置 ⇒ 两建体实测臂计 0（FUN_6f030e80≠0∧bit4==0 始计
    // blighted；C-B9 build_blight_monitor 同形四象限）。
    let o = build_blight_monitor_6f41cac0(true, true, true, false, false, false, false);
    assert!(!o.actual, "bit4 置→actual=0（实测臂不计 blighted）");
    assert!(o.plain_side && !o.silent, "expected=true 失配→plain 支");
    let o = build_blight_monitor_6f41cac0(false, true, true, false, false, false, false);
    assert!(o.silent, "expected=false∧bit4 置→actual=0＝一致静默");
    let o = build_blight_monitor_6f41cac0(true, true, false, false, false, false, false);
    assert!(o.actual && o.silent, "bit4 清∧expected=true＝一致静默");
    let o = build_blight_monitor_6f41cac0(false, true, false, false, false, false, false);
    assert!(
        o.actual && o.blighted_support,
        "expected=false∧bit4 清→失配进 blighted 支"
    );
    // 摘要锚（J/B 节站级行＋disp8 形）。
    let st = ev4_summary();
    for anchor in [
        "[PASS] J.L1 清位体键构造 FUN_6f57b380=mov eax,IMM;ret 形",
        "[PASS] B.L1 普查含 blight 两建体已知站 0x6f41cb1f/0x6f41da97",
        "    0x6f4718c7: or dword ptr [esi + 0x5c], 0x10",
        "    0x6f46e590: and dword ptr [esi + 0x5c], 0xffffffef",
        "    0x6f4718cb: call 0x6f46bca0",
        "    0x6f46e57b: call 0x6f57b380",
        "普查总站数=40；测形（test/cmp）=38；置形（or/mov 0x10）=1；清形（and 0xFFFFFFEF）=1",
    ] {
        assert!(st.contains(anchor), "ev4 摘要缺锚：{anchor}");
    }
}

/// C-B17：[+0x3c] 本地玩家白掩码三臂（FUN_6f233df0 站级＋位型真值表＋联盟面）。
#[test]
fn w4_white_mask_three_arms() {
    assert_eq!(FN_LOCAL_MASK_INIT_6F233DF0, 0x6f23_3df0);
    assert_eq!(FN_OBSERVER_QUERY_6F039860, 0x6f03_9860);
    assert_eq!(FN_PLAYER_SLOT_RESOLVE_6F1C3330, 0x6f1c_3330);
    assert_eq!(CGAMESTATE_SLOT, 0x6fbe_4238);
    // 站表（E 节）。
    assert_eq!(MASK_STATUS_SITE, 0x6f23_3e0e, "test byte [ebx+0x24],1");
    assert_eq!(MASK_FULL_SITE, 0x6f23_3e16, "mov eax,0xffff（u16 −1 全开）");
    assert_eq!(MASK_OBSERVER_SITE, 0x6f23_3e23, "call FUN_6f039860");
    assert_eq!(MASK_12P_SITE, 0x6f23_3e2c, "mov eax,0xfff");
    assert_eq!(MASK_SLOT_SITE, 0x6f23_3e3b, "shl ax,cl");
    // 三臂真值表（位型）。
    assert_eq!(WHITE_MASK_ALL_OPEN, 0xffff);
    assert_eq!(WHITE_MASK_12_PLAYERS, 0x0fff);
    assert_eq!(
        white_mask_6f233df0(true, true, 3),
        0xffff,
        "状态位置→全开臂（u16 −1 编码=0xffff）"
    );
    assert_eq!(white_mask_6f233df0(true, false, 0), 0xffff);
    assert_eq!(
        white_mask_6f233df0(false, true, 3),
        0x0fff,
        "观察格≠0→12 玩家域 bits0..11"
    );
    assert_eq!(white_mask_6f233df0(false, false, 5), 1 << 5, "单人 1<<slot");
    assert_eq!(
        white_mask_6f233df0(false, false, 15),
        0x8000,
        "slot15=bit15 可达（C-B23 共用定谳承载）"
    );
    assert_eq!(
        white_mask_6f233df0(false, false, 16),
        0,
        "slot≥16 shl 位移出=0"
    );
    assert_eq!(white_mask_6f233df0(false, false, 31), 0);
    assert_eq!(
        white_mask_6f233df0(false, false, 47),
        0x8000,
        "shl count 掩 &31：slot47→count15→1<<15"
    );
    // 联盟面：[+0x3e]=掩码透传、[+0x40]=逐位 OR 累计。
    let (m, acc) = white_mask_alliance_fields(0b0101, |i| (1u16 << (i + 1)) | 0x8000);
    assert_eq!(m, 0b0101);
    assert_eq!(
        acc,
        (1 << 1) | 0x8000 | (1 << 3) | 0x8000,
        "位 0/3 玩家 +0x2e0 OR 累计"
    );
    let (_, acc0) = white_mask_alliance_fields(0, |_| 0xffff);
    assert_eq!(acc0, 0, "空联盟掩码→累计 0");
    // 摘要锚（E 节站表＋公式行）。
    let st = ev4_summary();
    for anchor in [
        "[PASS] E.L2 FUN_6f233df0 体含 {0xfff, 0xffff(＝u16 −1 全开臂), shl, FUN_6f039860 观察格门, [+0x24] 状态位} 五形",
        "0xfff=['0x6f233e2c']；0xffff(−1 臂)=['0x6f233e16']；shl=['0x6f233e3b']；6f039860=['0x6f233e23']；+0x24 站=['0x6f233e0e']",
        "0x6f233e3e: mov word ptr [ebx + 0x3c], ax",
        "0x6f233e44: mov ax, word ptr [esi + 0x2e0]",
        "0x6f233e7a: or word ptr [ebx + 0x40], ax",
    ] {
        assert!(st.contains(anchor), "ev4 摘要缺锚：{anchor}");
    }
}

/// C-B18：'+w3a' 家族表（54 子 tag 机械对拍＋父链 +aga 库引＋非桩站）。
#[test]
fn w4_w3a_family_table() {
    assert_eq!(BLIGHT_PARENT_TAG, 0x2b77_3361, "'+w3a'");
    assert_eq!(W3A_PARENT_TAG_AGA, 0x2b61_6761, "父 '+aga'（e0211 Z1）");
    assert_eq!(W3A_ROOT_REG_SITE, 0x6f02_1c8f, "根注册站");
    assert_eq!(W3A_BEXP_STUB, 0x6f1f_2b40);
    assert_eq!(W3A_HDLR_CALL, 0x6f1f_2bd1);
    assert_eq!(
        W3A_NON_STUB_CALLERS,
        [0x6f1d_301f, 0x6f1d_779f],
        "非注册桩形站恰 2"
    );
    assert_eq!(W3A_CHILD_TAGS.len(), 54);
    // 机械对拍：产品表 vs 摘要枚举（C 节直录，防手抄漂移）。
    let st = ev4_summary();
    let lines: Vec<&str> = st.lines().collect();
    let parsed = parse_w3a_tags(&lines, "子 tag 全集 54 枚");
    assert_eq!(parsed.len(), 54);
    assert_eq!(
        W3A_CHILD_TAGS,
        parsed.as_slice(),
        "54 子 tag 表（C 节枚举直录）"
    );
    // 家族谱锚。
    assert!(
        W3A_CHILD_TAGS.contains(&FOURCC_XBLI),
        "'Xbli'∈子集（注册桩 0x6f4730b0 站 0x6f4730b5）"
    );
    assert!(W3A_CHILD_TAGS.contains(&0x6245_7870), "'bExp'");
    assert!(W3A_CHILD_TAGS.contains(&0x6864_6c72), "'hdlr'");
    assert!(W3A_CHILD_TAGS.contains(&0x2b74_7267), "'+trg'");
    assert!(W3A_CHILD_TAGS.contains(&0x2b70_6c79), "'+ply'");
    assert!(W3A_CHILD_TAGS.contains(&0x4149_2d31), "'AI-1'");
    // 升序无重（摘要枚举序性质）。
    let mut sorted = W3A_CHILD_TAGS.to_vec();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), 54, "54 枚互异");
    // 摘要锚。
    for anchor in [
        "[PASS] C.L3 子 tag 集含 'Xbli'(0x58626c69)＋'bExp'(0x62457870)＋'hdlr'(0x68646c72)",
        "0x6f1d301f：factory=— own=— reg桩=False",
        "      站 0x6f4730b5：factory=0x6fbe7988 own=0x58626c69('Xbli') reg桩=True",
    ] {
        assert!(st.contains(anchor), "ev4 摘要缺锚：{anchor}");
    }
}

/// C-B19：通知族站级（创建旗查询谓词真值表＋薄对/共享尾＋建/挂/摘门位＋
/// 同步宿主 0x6f64c990 面闭合）。
#[test]
fn w4_notify_family() {
    // ①创建旗查询谓词（e0250 读法复钉：bit16∧(arg==0∨bit7清∨bit27置)）。
    assert!(!create_flag_query_6f66ea60(0x0000_0000, 1), "bit16 清→0");
    assert!(
        create_flag_query_6f66ea60(NOTIFYQ_MASK_BIT16, 0),
        "bit16∧arg==0→1"
    );
    assert!(
        create_flag_query_6f66ea60(NOTIFYQ_MASK_BIT16, 5),
        "bit16∧bit7 清→1（test al,al; jns）"
    );
    assert!(
        !create_flag_query_6f66ea60(NOTIFYQ_MASK_BIT16 | NOTIFYQ_MASK_BIT7, 5),
        "bit16∧bit7 置∧bit27 清→0"
    );
    assert!(
        create_flag_query_6f66ea60(
            NOTIFYQ_MASK_BIT16 | NOTIFYQ_MASK_BIT7 | NOTIFYQ_MASK_BIT27,
            5,
        ),
        "bit27 置→1"
    );
    assert_eq!(NOTIFYQ_MASK_BIT16, 0x0001_0000);
    assert_eq!(NOTIFYQ_MASK_BIT7, 0x80);
    assert_eq!(NOTIFYQ_MASK_BIT27, 0x0800_0000);
    assert_eq!(NOTIFYQ_SITE_BIT16, 0x6f66_ea66);
    assert_eq!(NOTIFYQ_SITE_ARG, 0x6f66_ea6d);
    assert_eq!(NOTIFYQ_SITE_BIT27, 0x6f66_ea77);
    assert_eq!(NOTIFY_QUERY_E8_CALLERS, 144);
    assert_eq!(NOTIFY_QUERY_E9_TAIL, 0x6f66_e554);
    // ②薄对＋共享尾（or 0x40／and 0xffffffbf 各 2 条 jmp 0x6f67fc20）。
    assert_eq!(NOTIFY_FLAG_BIT, 0x40);
    assert_eq!(NOTIFY_SHARED_TAIL, 0x6f67_fc20);
    assert_eq!(NOTIFY_SET_CALLERS.len(), 5, "ceb0 E8 恰 5 站");
    assert_eq!(NOTIFY_CLEAR_CALLERS.len(), 6, "d180 E8 恰 6 站");
    assert!(
        NOTIFY_SET_CALLERS.contains(&0x6f64_ca19),
        "同步宿主 kind1 臂"
    );
    assert!(
        NOTIFY_SET_CALLERS.contains(&0x6f64_ca36),
        "同步宿主 kind3 臂"
    );
    assert!(
        NOTIFY_CLEAR_CALLERS.contains(&0x6f64_c9a8),
        "同步宿主无kind臂"
    );
    assert!(
        NOTIFY_SET_CALLERS.contains(&0x6f41_cb7f),
        "监视体 blighted 支"
    );
    assert!(
        NOTIFY_CLEAR_CALLERS.contains(&0x6f41_cb94),
        "监视体 plain 支"
    );
    // ③能力建体头段＋唯一调用者。
    assert_eq!(ABILITY_CREATE_KEY_SITE, 0x6f3c_58a7, "call 0x6f3f7fb0");
    assert_eq!(ABILITY_CREATE_TAGRES_SITE, 0x6f3c_58b0, "call 0x6f0219f0");
    assert_eq!(ABILITY_CREATE_LEND_SITE, 0x6f3c_58d1, "call 0x6f1012b0");
    assert_eq!(ABILITY_CREATE_TAGCMP_SITE, 0x6f3c_58e8, "call 0x6f02fbf0");
    assert_eq!(ABILITY_CREATE_CALLER, 0x6f41_da3c, "唯一调用者=同步体缺支");
    // ④挂通知门位。
    assert_eq!(
        ATTACH_GATE_SITE, 0x6f46_ddaa,
        "test byte [ability+0x20],0x40"
    );
    assert_eq!(ATTACH_GATE_BIT, 0x40);
    assert_eq!(ATTACH_VT_KIND_SLOT, 0x1e0);
    assert_eq!(ATTACH_CTX_SLOTS, [0x14, 0x18]);
    assert_eq!(ATTACH_REC_SLOTS, [0x24, 0x28]);
    // ⑤摘除核门位（bit3=0x8）。
    assert_eq!(REMOVE_GATE_SITE, 0x6f47_1176, "test byte [ability+0x20],8");
    assert_eq!(REMOVE_GATE_BIT, 0x8);
    assert_eq!(REMOVE_OR_SITE, 0x6f47_117d);
    assert_eq!(REMOVE_QUEUE_SLOT, 0x1dc);
    assert_eq!(FN_QUEUE_ITER_6F044150, 0x6f04_4150);
    assert_eq!(REMOVE_QUEUE_NOTIFY_SLOT, 0x1a8);
    // ⑥同步宿主 0x6f64c990 面（EV3 BUILD_SYNC_CALL_SITE 宿主闭合）。
    assert_eq!(SYNC_HOST_6F64C990, 0x6f64_c990);
    assert_eq!(
        SYNC_HOST_CALLERS,
        [0x6f65_362b, 0x6f66_ce67],
        "宿主 E8 恰 2 站"
    );
    assert_eq!(SYNC_KIND_VT_SLOT, 0x368, "call [ability vt+0x368] 门");
    assert_eq!(SYNC_KIND_FALLBACK_SLOT, 0xe0);
    assert_eq!(SYNC_KINDSEL_SITE, 0x6f64_c9e7);
    assert_eq!(SYNC_SETENL_SITE, 0x6f64_c9f5, "cmp esi,2; sete dl");
    assert_eq!(SYNC_CALL_SITE, BUILD_SYNC_CALL_SITE, "0x6f64c9f8 复锚");
    assert_eq!(SYNC_KIND1_ARM, 0x6f64_ca34, "dec esi; je（kind==1）");
    assert_eq!(SYNC_KIND3_ARM, 0x6f64_ca25, "sub esi,2; je（kind==3）");
    assert_eq!(FN_KIND_SELECTOR_6F66EF30, 0x6f66_ef30);
    assert_eq!(KINDSEL_TABLE_CAP, 0x6fbe_c494);
    assert_eq!(KINDSEL_TABLE_BASE, 0x6fbe_c48c);
    assert_eq!(KINDSEL_VALUE_SLOT, 0x78, "命中返 [节点+0x78]");
    assert_eq!(SYNC_HOST_CALL_TABLE[1], 0x6f67_d180);
    assert_eq!(SYNC_HOST_CALL_TABLE[4], 0x6f66_ef30);
    assert_eq!(SYNC_HOST_CALL_TABLE[5], 0x6f41_da10);
    assert_eq!(SYNC_HOST_CALL_TABLE[7], 0x6f67_ceb0);
    assert_eq!(SYNC_HOST_CALL_TABLE[9], 0x6f67_ceb0);
    // 摘要锚（A/H 节站窗）。
    let st = ev4_summary();
    for anchor in [
        "[PASS] A.L4 FUN_6f66ea60 体含 0x10000/bit7-0x80/0x8000000 三掩码站",
        "0x10000 站=['0x6f66ea66']；0x80 站=[]；0x8000000 站=['0x6f66ea77']",
        "    0x6f67ceb0: or dword ptr [ecx + 0x20], 0x40",
        "    0x6f67d180: and dword ptr [ecx + 0x20], 0xffffffbf",
        "    0x6f64c9f8: call 0x6f41da10",
        "    0x6f64c9d2: call dword ptr [edx + 0x368]",
        "    0x6f66ef80: mov eax, dword ptr [ecx + 0x78]",
        "  [0x6f64c9f8 宿主 0x6f64c990（0x6f64 单位域同步触发面）] 0x6f64c990：E8 调用者 2 站=['0x6f65362b', '0x6f66ce67']",
    ] {
        assert!(st.contains(anchor), "ev4 摘要缺锚：{anchor}");
    }
}

/// C-B20：借出链闭合注记（解析器站级＋q vt 槽17 包装体两层＋[q+0x54] 取实例）。
#[test]
fn w4_lend_chain_closure() {
    assert_eq!(FN_LEND_RESOLVER_6F02F040, 0x6f02_f040, "[mgr+0x10] 装机体");
    assert_eq!(LEND_RESOLVER_DEFAULT, 0x6f10_2450, "缺省槽值");
    assert_eq!(
        LEND_RESOLVER_OVERWRITE_SITE, 0x6f03_1d31,
        "AGILE 初始化覆写站"
    );
    assert_eq!(AGILE_TABLE_SLOT, 0x6fbb_82bc);
    assert_eq!(LEND_SITE_MGR, 0x6f02_f04e, "mov edi,[0x6fbb82bc]");
    assert_eq!(LEND_SITE_HASH, 0x6f02_f05d, "call FUN_6f17a710");
    assert_eq!(LEND_SITE_MASK, 0x30, "[mgr+0x30] −1 门");
    assert_eq!(LEND_SITE_MISS, 0x6f02_f09a);
    assert_eq!(LEND_SITE_HIT, 0x6f02_f0ab);
    assert_eq!(FN_LEND_MISS_FALLBACK_6F102450, 0x6f10_2450);
    assert_eq!(FN_LEND_HIT_BODY_6F03A760, 0x6f03_a760);
    assert_eq!(FN_LEND_Q_FREE_POP_6F03A170, 0x6f03_a170);
    // q vt 槽位（包装体＋委托核两层＝e0211:847 读法精化非勘误）。
    assert_eq!(LEND_Q_VT, 0x6f95_288c);
    assert_eq!(LEND_Q_VT_SLOT3, 0x6f0f_2350, "vt+0xc");
    assert_eq!(LEND_Q_VT_SLOT17, 0x6f0f_3350, "vt+0x44 包装体");
    assert_eq!(FN_LEND_EVENT_CORE_6F0F3470, 0x6f0f_3470, "委托核=发事件核");
    assert_eq!(LEND_WRAPPER_TAIL_SITE, 0x6f0f_337a, "包装体尾 call 站");
    assert_eq!(LEND_INSTANCE_SLOT, 0x54, "调用方取实例=[q+0x54]");
    assert_eq!(FN_LEND_EVENT_HANDLER_6F0307E0, 0x6f03_07e0, "kind2 处理器");
    assert_eq!(
        FN_LEND_CHAIN_CORE_6F1012B0, 0x6f10_12b0,
        "借出链核（W3 复锚）"
    );
    assert_eq!(LEND_MANAGER_SLOT, 0x6fbc_5fb0, "BSS 单例（翻面闭合注记）");
    // 摘要锚（H 节）。
    let st = ev4_summary();
    for anchor in [
        "[PASS] H.L5 FUN_6f02f040 体四形＝AGILE 表 0x6fbb82bc＋fourCC 哈希 0x6f17a710＋miss→0x6f102450＋hit→0x6f03a760",
        "mgr 站=['0x6f02f04e']；hash 站=['0x6f02f05d']；miss 站=['0x6f02f09a']；hit 站=['0x6f02f0ab']",
        "[PASS] H.L5 q vt 0x6f95288c 槽17(+0x44)==0x6f0f3350",
        "      vt+0x0c = 0x6f0f2350",
        "      vt+0x44 = 0x6f0f3350",
        "      vt+0x4c 起 16B（vt 封界锚）= 'CAgentBase.cpp..'",
        "尾 call 0x6f0f3470（站 0x6f0f337a）",
        "0x6f3c58d6: mov edi, dword ptr [eax + 0x54]",
    ] {
        assert!(st.contains(anchor), "ev4 摘要缺锚：{anchor}");
    }
}

/// C-B21＋C-B22＋C-B23：四界同源注记（T 原语常量）＋死码定谳升格（注记面）＋
/// bit15 玩家 15 位共用（四站复钉＋怪癖承载）。
#[test]
fn w4_bounds_bit15_deadcode() {
    // C-B21：T 原语常量登记（零新代码注记面）。
    assert_eq!(FN_ANGLE_TO_WORLD_6F7203E0, 0x6f72_03e0);
    assert_eq!(FN_WORLD_BOUNDS_CORE_6F724E60, 0x6f72_4e60);
    // C-B22：死码定谳升格（常量值不变——注记面）。
    assert_eq!(FN_GENERATOR_DISPOSE_CANDIDATE_6F473080, 0x6f47_3080);
    assert_eq!(FN_TWO_POINT_BRUSH_6F473A10, 0x6f47_3a10);
    // C-B23：bit15 四站复钉。
    assert_eq!(BIT15_WRITE_SLOT_SITE, 0x6f1f_3f92);
    assert_eq!(BIT15_WRITE_SHL_SITE, 0x6f1f_3f9a);
    assert_eq!(BIT15_WRITE_MOVZX_SITE, 0x6f1f_3fa1);
    assert_eq!(BIT15_CLEAR_RETAIN_SITE, 0x6f23_3528);
    assert_eq!(BIT15_NOISE_AVOID_SITE, 0x6f23_2347);
    assert_eq!(BIT15_UPLOAD_FORCE_SITE, 0x6f23_3dcb);
    // blight_slot_mask 位型沿守（bits0..15=玩家 0..15）。
    assert_eq!(blight_slot_mask(15), 0x8000, "slot15=bit15 可达");
    assert_eq!(blight_slot_mask(16), 0, "slot16 位移出=0");
    assert_eq!(blight_slot_mask(0), 1);
    // 怪癖承载：玩家 15 置位后清路（AND 0x8000）残留 bit15。
    let mut grid: BlightCellGrid = std::collections::BTreeMap::new();
    row_fill_set(&mut grid, 0, 0, 1, 8, 8, blight_slot_mask(15) as u16);
    assert_eq!(grid.get(&(0, 0)), Some(&0x8000), "玩家 15 置位=bit15");
    row_fill_clear(&mut grid, 0, 0, 1, 8, 8);
    assert_eq!(
        grid.get(&(0, 0)),
        Some(&0x8000),
        "清路残留 bit15＝玩家 15 腐地不可经清路清除怪癖"
    );
    // 白掩码 0xfff 制下 bit15 仅由上传强制位呈现。
    assert_eq!(WHITE_MASK_12_PLAYERS & GRID_UPLOAD_MASK_BIT15, 0);
    assert_eq!(
        WHITE_MASK_12_PLAYERS | GRID_UPLOAD_MASK_BIT15,
        0x8fff,
        "上传 mask=u16(+0x3c)|0x8000 恒含 bit15"
    );
    // 摘要锚（F/D/I 节）。
    let st = ev4_summary();
    for anchor in [
        "[PASS] F.L6 FUN_6f724e60 体恰 4× call FUN_6f7203e0",
        "[PASS] D.L7 FUN_6f473080 四通道（E8/E9/.text imm/全文件 imm）全零＝死码定谳",
        "    E8 直调站=0 []",
        "[PASS] I.L8-a 清写保留形：FUN_6f2334f0 体含 AND 0x8000",
        "0x8000 站=['0x6f233528']",
        "0x7fff 站=['0x6f232347']",
        "0x8000 站=['0x6f233dcb']",
        "slot byte 站=['0x6f1f3f92']；shl dx,cl 站=['0x6f1f3f9a']；movzx 站=['0x6f1f3fa1']",
    ] {
        assert!(st.contains(anchor), "ev4 摘要缺锚：{anchor}");
    }
}

// ===== BLIGHT-W5（R180 增补（BLIGHT-EV5）契约消费 C-B24..C-B29，2026-12-08） =====
//
// 预期值机械解析自 `evidence/summaries/blight-ev5-static.txt`（41,722 B，27/27
// PASS；G1/G2/G3/G4/P 节）与 `blight-ev5-slk.txt`（11,668 B，8/8 PASS）：十六
// 分支键对表与 23 生效成员名面在测试期解析摘要直拍（不手抄）；体界/站级断言锚
// [PASS] 行与体档行在档。C-B25 行为面以单源
// `game_hud::portrait::handle_pool::resolve` 对拍（本窗不复制句柄层，期望值按
// 登记位形独立推导）；C-B28 哈希面以单源 `attack_tail_slots::hash_4cc` 常量对拍。

use war3::game_hud::portrait::handle_pool as hp;
use war3::world_runtime::attack_tail_slots;
use war3::world_runtime::player_trig_geom::blight_core as bc;

fn ev5_static() -> String {
    std::fs::read_to_string(repo_root().join("evidence/summaries/blight-ev5-static.txt"))
        .expect("blight-ev5 静态摘要在库")
}

fn ev5_slk() -> String {
    std::fs::read_to_string(repo_root().join("evidence/summaries/blight-ev5-slk.txt"))
        .expect("blight-ev5 slk 摘要在库")
}

/// 摘要机械解析：`'K1'/'K2' -> 0xTARGET` 十六分支行（键＝小端 4CC 原文）。
fn parse_ipse_branches(st: &str) -> Vec<(u32, u32, u32)> {
    let lines: Vec<&str> = st.lines().collect();
    let start = lines
        .iter()
        .position(|l| l.contains("十六分支键对表"))
        .unwrap_or_else(|| panic!("ev5 摘要缺十六分支节标"));
    let mut out = Vec::new();
    for line in &lines[start + 1..] {
        let t = line.trim();
        if t.starts_with('[') {
            break;
        }
        let Some((lhs, rhs)) = t.split_once("->") else {
            if !out.is_empty() {
                break;
            }
            continue;
        };
        let keys = parse_quoted_4cc(lhs);
        assert_eq!(keys.len(), 2, "键对字面解析：{t}");
        let target = u32::from_str_radix(rhs.trim().trim_start_matches("0x"), 16)
            .unwrap_or_else(|_| panic!("分支目标 hex：{t}"));
        out.push((keys[0], keys[1], target));
    }
    out
}

/// 单引号 4CC 字面 → 小端拼装 u32（摘要按「小端字节序原文」登记）。
fn parse_quoted_4cc(s: &str) -> Vec<u32> {
    let bytes = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] != b'\'' {
            i += 1;
            continue;
        }
        let start = i + 1;
        let mut end = start;
        while end < bytes.len() && bytes[end] != b'\'' {
            end += 1;
        }
        let lit = &s[start..end];
        assert_eq!(lit.len(), 4, "4CC 字面须 4 字节：{lit}");
        let b = lit.as_bytes();
        out.push(u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
        i = end + 1;
    }
    out
}

/// 摘要机械解析：effective 生效成员名面（`-- effective 读取与键检索` 段内
/// `<path>  winner=` 行）。
fn parse_effective_members(txt: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut in_block = false;
    for line in txt.lines() {
        if line.contains("effective 读取与键检索") {
            in_block = true;
            continue;
        }
        if !in_block {
            continue;
        }
        if line.starts_with("-- ") {
            break;
        }
        if let Some(pos) = line.find("  winner=") {
            out.push(line[..pos].trim().to_string());
        }
    }
    out
}

/// C-B24：'Acrg' 键借出工厂 FUN_6f46bca0 站级全链（G1 定谳）＋tag 门/引用计数
/// 对真值表。
#[test]
fn w5_acrg_factory_chain() {
    assert_eq!(bc::ACRG_FACTORY_BODY, (0x6f46_bca0, 0x6f46_bd64));
    assert_eq!(bc::ACRG_FACTORY_INSNS, 68);
    assert_eq!(
        bc::ACRG_FACTORY_E8_CALLERS,
        [0x6f47_18cb],
        "E8 恰 1 站、E9 零"
    );
    let c = bc::ACRG_FACTORY_CHAIN;
    assert_eq!(c.body, bc::ACRG_FACTORY_BODY);
    assert_eq!(c.insns, 68);
    assert_eq!(c.key_getter, 0x6f57_b380, "'Acrg' 键 getter");
    assert_eq!(c.key_getter, bc::FN_ABILITY_KEY_ACRG_6F57B380);
    assert_eq!(c.key_getter_sites, [0x6f46_bcd7, 0x6f46_bce6], "体内两站");
    assert_eq!(c.node_resolve, 0x6f02_19f0, "注册节点解析");
    assert_eq!(c.node_resolve_site, 0x6f46_bcde);
    assert_eq!(c.generator_slot, 0x70, "[节点+0x70] 生成器对象");
    assert_eq!(c.generator_push_site, 0x6f46_bce3, "e0239 事实2 锚字节复钉");
    assert_eq!(c.generator_domain, 0x6f03_8b20, "生成器槽域（e0264）");
    assert_eq!(c.generator_domain_site, 0x6f46_bcf0);
    assert_eq!(c.borrow_core, 0x6f10_12b0, "借出核");
    assert_eq!(c.borrow_core, bc::FN_LEND_CHAIN_CORE_6F1012B0, "借出链单源");
    assert_eq!(c.borrow_site, 0x6f46_bd04);
    assert_eq!(c.borrow_edx, 1, "edx=1（lea edx,[esi+1]，esi=0）");
    assert_eq!(c.borrow_stack, [1, -1], "栈参 (1,−1)");
    assert_eq!(c.instance_slot, bc::LEND_INSTANCE_SLOT, "实例槽 [q+0x54]");
    assert_eq!(c.instance_slot, 0x54);
    assert_eq!(c.instance_read_site, 0x6f46_bd09);
    assert_eq!(c.tag_getter_slot, 0x1c, "实例 vt slot7 tag getter");
    assert_eq!(c.tag_getter_site, 0x6f46_bd1b);
    assert_eq!(c.is_derived, 0x6f02_fbf0, "is-derived('Acrg')");
    assert_eq!(c.is_derived_site, 0x6f46_bd22);
    assert_eq!(c.refs_slot, 4, "[实例+4] 引用计数");
    assert_eq!(c.refs_inc_site, 0x6f46_bd2b);
    assert_eq!(c.refs_dec_site, 0x6f46_bd3b);
    // 行为：tag 门通过→返实例（引用计数 inc/dec 对净不变）。
    let o = bc::acrg_factory_instance_6f46bca0(0xb0_0000, bc::ABILITY_KEY_ACRG, 3);
    assert_eq!(o.instance, 0xb0_0000, "tag 通过→返实例");
    assert!(o.tag_ok);
    assert_eq!(o.refs_after, 3, "inc→dec 对净不变");
    assert!(!o.destroyed);
    // refs 归零 ⇒ dec 触 vt slot0 析构（指针仍按 mov eax,esi 返回）。
    let o = bc::acrg_factory_instance_6f46bca0(0xb0_0000, bc::ABILITY_KEY_ACRG, 0);
    assert_eq!(o.instance, 0xb0_0000);
    assert!(o.destroyed, "refs==0→析构站 0x6f46bd40/0x6f46bd44");
    assert_eq!(o.refs_after, 0);
    // tag 不符 ⇒ 返 0、不触计数（他键 'Xbli' 与 'Ablr' 两例）。
    for other in [0x5862_6c69_u32, bc::ABILITY_KEY_ABLR] {
        let o = bc::acrg_factory_instance_6f46bca0(0xb0_0000, other, 3);
        assert_eq!(o.instance, 0, "tag≠'Acrg'→返 0");
        assert!(!o.tag_ok);
        assert_eq!(o.refs_after, 3, "不计引用计数");
        assert!(!o.destroyed);
    }
    // 借出无实例（[q+0x54]==0）⇒ 返 0。
    let o = bc::acrg_factory_instance_6f46bca0(0, bc::ABILITY_KEY_ACRG, 3);
    assert_eq!(o.instance, 0);
    assert!(!o.tag_ok);
    // 摘要锚（G1 体档行）。
    let st = ev5_static();
    for anchor in [
        "[PASS] G1.a 体长 68 条、体=[0x6f46bca0,0x6f46bd64)、末 ret",
        "[PASS] G1.b E8 恰 1 站 0x6f4718cb（置位体）、E9 零",
        "    0x6f46bce3: push dword ptr [eax + 0x70]",
        "    0x6f46bcf0: call 0x6f038b20",
        "    0x6f46bd09: mov ebx, dword ptr [eax + 0x54]",
        "    0x6f46bd2b: inc dword ptr [ebx + 4]",
        "    0x6f46bd22: call 0x6f02fbf0",
    ] {
        assert!(st.contains(anchor), "ev5 摘要缺锚：{anchor}");
    }
}

/// C-B25：句柄表查找体 FUN_6f037350（G2 体级）＝bit31 双表／条目边界／−2 哨兵
/// ／+0x18 tag 门；行为面与单源句柄层对拍。
#[test]
fn w5_handle_table_dual_bit31() {
    assert_eq!(bc::FN_HANDLE_RESOLVE_6F037350, 0x6f03_7350);
    assert_eq!(bc::HANDLE_RESOLVE_BODY, (0x6f03_7350, 0x6f03_73be));
    assert_eq!(bc::HANDLE_RESOLVE_INSNS, 47);
    assert_eq!(bc::HANDLE_RESOLVE_E8_CALLERS, 1064, "全库最热句柄原语");
    assert_eq!(bc::HANDLE_RESOLVE_E9_TAILS, 8);
    assert_eq!(bc::HANDLE_TABLE_SINGLETON, 0x6fbe_40a8);
    assert_eq!(bc::HANDLE_MAIN_TABLE_SLOT, 0xc);
    assert_eq!(bc::HANDLE_MAIN_CAP_SLOT, 0x1c);
    assert_eq!(bc::HANDLE_REV_TABLE_SLOT, 0x2c);
    assert_eq!(bc::HANDLE_REV_CAP_SLOT, 0x3c);
    assert_eq!(bc::HANDLE_ENTRY_STRIDE, 8);
    assert_eq!(bc::HANDLE_ENTRY_OBJECT_SLOT, 4);
    assert_eq!(bc::HANDLE_DELETED_SENTINEL, -2);
    assert_eq!(bc::HANDLE_TAG_SLOT, 0x18);
    assert_eq!(bc::HANDLE_BIT31_MASK, 0x8000_0000);
    assert_eq!(bc::HANDLE_REV_INDEX_MASK, 0x7fff_ffff);
    assert_eq!(bc::HANDLE_HIT_TAIL_SITES, [0x6f03_73a7, 0x6f03_73ba]);
    // 单源对拍：共用句柄层常量 vs 本站级登记（同一 FUN_ 两层不各立数）。
    assert_eq!(hp::POOL_VA, bc::HANDLE_TABLE_SINGLETON);
    assert_eq!(hp::POOL_LOW_TABLE_OFF as u32, bc::HANDLE_MAIN_TABLE_SLOT);
    assert_eq!(hp::POOL_LOW_BOUND_OFF as u32, bc::HANDLE_MAIN_CAP_SLOT);
    assert_eq!(hp::POOL_NEG_TABLE_OFF as u32, bc::HANDLE_REV_TABLE_SLOT);
    assert_eq!(hp::POOL_NEG_BOUND_OFF as u32, bc::HANDLE_REV_CAP_SLOT);
    assert_eq!(hp::SLOT_VALID, bc::HANDLE_DELETED_SENTINEL);
    assert_eq!(hp::ENTRY_TAG_OFF as u32, bc::HANDLE_TAG_SLOT);
    assert_eq!(hp::ENTRY_STRIDE as u32, bc::HANDLE_ENTRY_STRIDE);
    assert_eq!(hp::RESOLVE_BODY_VA, bc::FN_HANDLE_RESOLVE_6F037350);
    // 行为对拍：期望按登记位形独立推导（不含单源实现），逐例对比 resolve。
    let low = [
        (bc::HANDLE_DELETED_SENTINEL, 0x1000_u32),
        (0, 0x2000),
        (bc::HANDLE_DELETED_SENTINEL, 0x3000),
    ];
    let neg = [(bc::HANDLE_DELETED_SENTINEL, 0x4000_u32), (0, 0x5000)];
    let pool = hp::HandlePool {
        low: &low,
        low_bound: 3,
        neg: &neg,
        neg_bound: 2,
    };
    let tag_of = |obj: u32| match obj {
        0x1000 => 0x2b61_676c, // 'lga+'
        0x2000 => 0x5862_6c69, // 'Xbli'
        0x3000 | 0x4000 => bc::ABILITY_KEY_ACRG,
        _ => 0x2b61_676c,
    };
    let expect = |handle: u32, tag: u32| -> u32 {
        let (table, bound, idx) = if handle & bc::HANDLE_BIT31_MASK != 0 {
            (
                &neg[..],
                2usize,
                (handle & bc::HANDLE_REV_INDEX_MASK) as usize,
            )
        } else {
            (&low[..], 3usize, handle as usize)
        };
        if idx >= bound {
            return 0;
        }
        let (slot, obj) = table[idx];
        if slot != bc::HANDLE_DELETED_SENTINEL || obj == 0 || tag_of(obj) != tag {
            return 0;
        }
        obj
    };
    let cases = [
        (0_u32, 0x2b61_676c_u32, "主表命中"),
        (0, bc::ABILITY_KEY_ACRG, "主表 tag 不符"),
        (1, 0x5862_6c69, "主表槽值≠−2"),
        (2, bc::ABILITY_KEY_ACRG, "主表第三槽命中"),
        (3, 0x2b61_676c, "主表越界（==cap）"),
        (0x8000_0000, bc::ABILITY_KEY_ACRG, "bit31 选修订表命中"),
        (0x8000_0001, 0x6000_0000, "修订表槽值≠−2"),
        (0x8000_0002, 0x2b61_676c, "修订表越界（==cap）"),
        (0x7fff_ffff, 0x2b61_676c, "无 bit31 大索引→主表越界"),
        (0xffff_ffff, 0x2b61_676c, "bit31+全 1 索引→修订表越界"),
        (0x8000_0000, 0x2b61_676c, "修订表 tag 不符"),
    ];
    for (handle, tag, label) in cases {
        assert_eq!(
            hp::resolve(&pool, &tag_of, handle, tag),
            expect(handle, tag),
            "句柄解析对拍（{label}）：handle={handle:#x} tag={tag:#x}"
        );
    }
    // 修订表命中样例显式核（bit31 掩去后 idx=0）。
    assert_eq!(
        hp::resolve(&pool, &tag_of, 0x8000_0000, bc::ABILITY_KEY_ACRG),
        0x4000
    );
    // 摘要锚（G2 体档行）。
    let st = ev5_static();
    for anchor in [
        "[PASS] G2.a 体 47 条、体=[0x6f037350,0x6f0373be)、末 ret",
        "    0x6f03735d: shr edi, 0x1f",
        "    0x6f037364: cmp ecx, dword ptr [esi + 0x1c]",
        "    0x6f03736c: cmp dword ptr [eax + ecx*8], -2",
        "    0x6f037380: cmp edx, dword ptr [esi + 0x3c]",
        "    0x6f037395: and ecx, 0x7fffffff",
        "    0x6f0373a3: cmp dword ptr [ecx + 0x18], ebx",
        "    0x6f0373ba: cmove eax, ecx",
    ] {
        assert!(st.contains(anchor), "ev5 摘要缺锚：{anchor}");
    }
}

/// C-B26：槽17 参数面与包装调用顺序（G3 三件＋P.j 包装参数面精化）。
#[test]
fn w5_slot17_param_wrapper() {
    assert_eq!(bc::FN_SLOT17_TAG_AGL_GETTER_6F0F2F20, 0x6f0f_2f20);
    assert_eq!(bc::FN_SLOT17_TAG_AGA_GETTER_6F0F2F30, 0x6f0f_2f30);
    assert_eq!(bc::FN_SLOT17_DISPATCH_6F0F2F00, 0x6f0f_2f00);
    assert_eq!(bc::FN_SLOT17_EVENT_WALK_6F0F2E50, 0x6f0f_2e50);
    assert_eq!(bc::SLOT17_Q_STORE_SLOT, 0x50);
    assert_eq!(bc::SLOT17_DISPATCH_ARG_OFFSET, 0x108);
    assert_eq!(bc::SLOT17_EVENT_JUMP_BASE, 0x6f0f_2ee8);
    assert_eq!(bc::SLOT17_EVENT_JUMP_SITE, 0x6f0f_2e75);
    assert_eq!(bc::SLOT17_EVENT_ARMS, 6);
    assert_eq!(bc::SLOT17_PARAM_TAG_SLOTS, [0xc, 0x10], "参数对象 tag 槽对");
    // 参数 tag 域与 q 初装同族（q 分配体写的正是这两槽）。
    assert_eq!(bc::Q_INIT_TAGS[0].0, bc::SLOT17_PARAM_TAG_SLOTS[0]);
    assert_eq!(bc::Q_INIT_TAGS[1].0, bc::SLOT17_PARAM_TAG_SLOTS[1]);
    assert_eq!(bc::Q_INIT_TAGS[0].1, 0x2b61_676c, "'+agl'");
    assert_eq!(bc::Q_INIT_TAGS[1].1, 0x2b61_6761, "'+aga'");
    assert_eq!(bc::Q_INIT_TAGS[0].1, bc::CARRY_CTX_TAG_AGL);
    assert_eq!(bc::Q_INIT_TAGS[1].1, bc::W3A_PARENT_TAG_AGA);
    // 包装体四站序（getter→派发→getter→尾委托）。
    assert_eq!(
        bc::SLOT17_CALL_SITES,
        [0x6f0f_3359, 0x6f0f_336a, 0x6f0f_3372, 0x6f0f_337a]
    );
    assert_eq!(bc::LEND_Q_VT_SLOT17, 0x6f0f_3350, "vt+0x44 包装体");
    assert_eq!(bc::LEND_WRAPPER_TAIL_SITE, bc::SLOT17_CALL_SITES[3]);
    assert_eq!(bc::FN_LEND_EVENT_CORE_6F0F3470, 0x6f0f_3470, "尾委托核");
    // 调用序转录：存→条件派发→尾委托。
    let p = bc::slot17_wrapper_6f0f3350(0x1111, 0x2222);
    assert_eq!(p.agl, 0x1111, "[param+0xc]＝'+agl' 读值");
    assert_eq!(p.stored, 0x1111, "[q+0x50]←agl");
    assert_eq!(p.dispatch, Some([0x1111, 0]), "非零支栈参 (实例, 0)");
    assert_eq!(p.aga, 0x2222, "[param+0x10]＝'+aga' 读值");
    assert_eq!(p.tail_arg, 0x2222, "尾委托 push [param+0x10]");
    let p0 = bc::slot17_wrapper_6f0f3350(0, 0x2222);
    assert_eq!(p0.stored, 0);
    assert_eq!(p0.dispatch, None, "零支 je 0x6f0f336f 跳过派发壳");
    assert_eq!(p0.tail_arg, 0x2222, "零支仍走尾委托");
    // 派发壳：零→ret 8 直回；非零→+0x108 尾跳事件表遍历体。
    assert_eq!(bc::slot17_dispatch_6f0f2f00(0), None);
    assert_eq!(bc::slot17_dispatch_6f0f2f00(0x1000), Some(0x1108));
    // 摘要锚（G3 三件＋P.j）。
    let st = ev5_static();
    for anchor in [
        "[PASS] G3.a 0x6f0f2f00 体 11 条、末 ret 8",
        "    0x6f0f2f0a: add eax, 0x108",
        "    0x6f0f2f13: jmp 0x6f0f2e50",
        "[PASS] G3.c 0x6f0f2f20 体 2 条 = mov eax,[ecx+0xc]; ret",
        "[PASS] G3.d 0x6f0f2f30 体 2 条 = mov eax,[ecx+0x10]; ret",
        "    0x6f0f335e: mov dword ptr [esi + 0x50], eax",
        "    0x6f0f3363: je 0x6f0f336f",
        "    0x6f0f3372: call 0x6f0f2f30",
        "    0x6f0f337a: call 0x6f0f3470",
        "[PASS] G3.e 0x6f0f2e50 规范入口（前字节 0xCC）＋事件跳表站",
    ] {
        assert!(st.contains(anchor), "ev5 摘要缺锚：{anchor}");
    }
}

/// C-B27：bit15 渲染消费转发壳定谳（G4：本体为壳，真消费体＝FUN_6f73f140）。
#[test]
fn w5_bit15_render_forward() {
    assert_eq!(bc::FN_UPLOAD_SINK_6F770710, 0x6f77_0710);
    assert_eq!(bc::BIT15_RENDER_FORWARD_BODY, (0x6f77_0710, 0x6f77_072e));
    assert_eq!(bc::FN_UPLOAD_SINK_6F770710, bc::BIT15_RENDER_FORWARD_BODY.0);
    assert_eq!(bc::BIT15_RENDER_FORWARD_INSNS, 12);
    assert_eq!(bc::BIT15_RENDER_STACK_ARGS, 3, "ret 0xc＝3 栈参透传");
    assert_eq!(
        bc::BIT15_RENDER_FORWARD_SITES,
        [0x6f77_071e, 0x6f77_0725],
        "call 世界帧 ctx getter／call 真消费体"
    );
    assert_eq!(bc::FN_WORLD_FRAME_IMAGE_CTX_6F771060, 0x6f77_1060);
    assert_eq!(bc::FN_BIT15_RENDER_BODY_6F73F140, 0x6f73_f140);
    assert_eq!(
        bc::BIT15_RENDER_CALLER_SITE,
        0x6f233_de1,
        "唯一 E8 站∈FUN_6f233dc0 上传体"
    );
    assert_eq!(bc::FN_TERRAIN_UPLOAD_6F233DC0, 0x6f23_3dc0);
    // 归属翻面：壳体≠深体（两 VA 相异、壳体 12 条 ret 0xc 不承载四角表深体）。
    assert_ne!(
        bc::FN_UPLOAD_SINK_6F770710,
        bc::FN_BIT15_RENDER_BODY_6F73F140
    );
    assert_eq!(
        bc::FN_BIT15_RENDER_BODY_6F73F140 & 0xffff,
        0xf140,
        "真消费体址页内偏移（壳内 call 目标原值）"
    );
    // 摘要锚（G4 体档行）。
    let st = ev5_static();
    for anchor in [
        "[PASS] G4.a 体 12 条、末 ret 0xc",
        "[PASS] G4.b E8 恰 1 站 0x6f233de1（=FUN_6f233dc0 上传体内；e0259 §224 链 ✓）",
        "    0x6f77071e: call 0x6f771060",
        "    0x6f770725: call 0x6f73f140",
        "    0x6f77072b: ret 0xc",
    ] {
        assert!(st.contains(anchor), "ev5 摘要缺锚：{anchor}");
    }
}

/// C-B28：P 九件复钉（站级）＋三则勘误候选（FUN_6f1c3330 归并形／T 原语软加核
/// 站／kind 臂序 K1）＋q 域三件＋十六分支转移表机械对拍。
#[test]
fn w5_p_reconfirm_and_errata() {
    // ①哈希向量面：种子／LUT 站（产品实现单源＝attack_tail_slots::hash_4cc）。
    assert_eq!(bc::FN_HASH_4CC_6F17A710, 0x6f17_a710);
    assert_eq!(bc::HASH_4CC_BODY, (0x6f17_a710, 0x6f17_a75d));
    assert_eq!(bc::HASH_4CC_INSNS, 31);
    assert_eq!(bc::HASH_4CC_SEED_A, 0x7fed_7fed);
    assert_eq!(bc::HASH_4CC_SEED_B, 0xeeee_eeee);
    assert_eq!(bc::HASH_4CC_LUT_ADDR, 0x6f96_4420);
    assert_eq!(bc::HASH_4CC_LUT_SITES, [0x6f17_a735, 0x6f17_a73c]);
    assert_eq!(
        attack_tail_slots::HASH_4CC_LUT_VA,
        bc::HASH_4CC_LUT_ADDR,
        "LUT 址单源对拍"
    );
    assert_eq!(attack_tail_slots::HASH_4CC_LUT.len(), 16, "16×int LUT");
    // ②槽记录访问器＋归并形精化勘误候选（e0165 L41）。
    assert_eq!(bc::FN_SLOT_RECORD_ACCESSOR_6F1C3330, 0x6f1c_3330);
    assert_eq!(bc::SLOT_RECORD_BASE, 0x58);
    assert_eq!(bc::SLOT_RECORD_STRIDE, 4);
    assert_eq!(bc::SLOT_RECORD_BODY_END, 0x6f1c_333e, "真体末址");
    assert_eq!(bc::SLOT_RECORD_SUCCESSOR, 0x6f1c_3340, "后继独立体");
    assert_eq!(
        bc::SLOT_RECORD_BODY_END + 2,
        bc::SLOT_RECORD_SUCCESSOR,
        "int3 填充 2B"
    );
    // ③T 原语位构造＋软加核站。
    assert_eq!(bc::FN_ANGLE_TO_WORLD_6F7203E0, 0x6f72_03e0);
    assert_eq!(bc::ANGLE_WORLD_BODY, (0x6f72_03e0, 0x6f72_0407));
    assert_eq!(bc::ANGLE_WORLD_INSNS, 16);
    assert_eq!(bc::ANGLE_WORLD_OR_IMM, 0x11e00);
    assert_eq!(bc::ANGLE_WORLD_SHIFT, 0xe);
    assert_eq!(bc::ANGLE_WORLD_CONST_CELL, 0x6fbe_de8c);
    assert_eq!(bc::FN_SOFT_ADD_CORE_6F0529D0, 0x6f05_29d0);
    // ④十六分支转移表：摘要机械对拍（不手抄）。
    let st = ev5_static();
    let parsed = parse_ipse_branches(&st);
    assert_eq!(parsed.len(), 16, "摘要十六分支");
    assert_eq!(bc::IPSE_BRANCH_TABLE, parsed.as_slice(), "键对→callee 全表");
    assert_eq!(bc::IPSE_BODY, (0x6f10_2450, 0x6f10_266f));
    assert_eq!(bc::IPSE_INSNS, 211);
    assert_eq!(bc::IPSE_DEFAULT_SITE, 0x6f10_2668);
    assert_eq!(
        bc::FN_LEND_MISS_FALLBACK_6F102450,
        bc::IPSE_BODY.0,
        "缺省槽同体"
    );
    // 键对唯一（同键对不重复登记）＋查询面。
    let mut pairs: Vec<(u32, u32)> = bc::IPSE_BRANCH_TABLE
        .iter()
        .map(|(a, b, _)| (*a, *b))
        .collect();
    pairs.sort_unstable();
    pairs.dedup();
    assert_eq!(pairs.len(), 16, "十六键对互异");
    assert_eq!(
        bc::ipse_target_6f102450(0x5e61_6466, 0x5e61_6466),
        Some(0x6f0f_b7a0),
        "'fda^'/'fda^'"
    );
    assert_eq!(
        bc::ipse_target_6f102450(0x5e6c_6973, 0x606c_6b6c),
        Some(0x6f0f_b500),
        "'sil^'/'lkl`'"
    );
    assert_eq!(
        bc::ipse_target_6f102450(0x5e6c_6973, 0x6072_636d),
        None,
        "缺省臂"
    );
    assert_eq!(
        u32::from_le_bytes(*b"fda^"),
        0x5e61_6466,
        "键族打包形＝小端原文（与 BE 打包能力键不同族）"
    );
    // ⑤q 域三件（分配／tag 写／处理器三臂）。
    assert_eq!(bc::Q_ALLOC_BODY, (0x6f03_a170, 0x6f03_a20f));
    assert_eq!(bc::Q_ALLOC_INSNS, 54);
    assert_eq!(bc::Q_FREE_CHAIN_SLOT, 0x14, "自由链头 [容器+0x14]");
    assert_eq!(bc::Q_COUNT_SLOT, 0x18);
    assert_eq!(bc::Q_LIVE_SLOT, 0x1c);
    assert_eq!(
        bc::Q_ALLOC_SITES,
        [0x6f03_a1a9, 0x6f03_a1cb, 0x6f03_a1d3, 0x6f03_a1d8]
    );
    assert_eq!(bc::LEND_Q_VT, 0x6f95_288c, "新 q vt");
    assert_eq!(bc::Q_HIT_INSNS, 16);
    assert_eq!(bc::Q_HIT_TAG_SLOT, 0x10);
    assert_eq!(bc::Q_HIT_SOURCE_SLOT, 4);
    assert_eq!(bc::Q_HIT_CALL_SITE, 0x6f03_a76d);
    assert_eq!(bc::Q_HIT_TAG_WRITE_SITE, 0x6f03_a779);
    assert_eq!(bc::FN_LEND_HIT_BODY_6F03A760, 0x6f03_a760);
    assert_eq!(bc::FN_LEND_Q_FREE_POP_6F03A170, bc::Q_ALLOC_BODY.0);
    // ⑥处理器 kind 臂序（K1 勘误候选：首支=kind1）。
    assert_eq!(
        bc::SLOT17_EVENT_KIND_ARMS,
        [(1, 0x6f03_0831), (2, 0x6f03_0804), (3, 0x6f03_07ff)]
    );
    assert_eq!(bc::FN_LEND_EVENT_HANDLER_6F0307E0, 0x6f03_07e0);
    assert_eq!(bc::FN_KIND1_RECYCLE_6F02F0E0, 0x6f02_f0e0, "kind1 回收臂");
    assert_eq!(bc::SLOT17_EVENT_KIND_ARMS[0].1, 0x6f03_0831, "kind1 臂站");
    assert_eq!(bc::KIND1_SENTINEL_VALUE, 0x4019_0064);
    assert_eq!(bc::KIND1_SENTINEL_SITE, 0x6f02_f0f9);
    assert_eq!(bc::KIND1_SENTINEL_SLOTS, [0x6fb5_973c, 0x6fb5_9744]);
    assert_eq!(bc::KIND1_DISARM_SITE, 0x6f02_f12e);
    assert_eq!(bc::FN_MOUNT_CORE_6F038110, 0x6f03_8110);
    assert_eq!(
        bc::SLOT17_EVENT_KIND_ARMS[2].1,
        0x6f03_07ff,
        "kind3 尾跳挂接"
    );
    assert_eq!(bc::FN_Q_INSTANCE_WRITE_6F03AA50, 0x6f03_aa50);
    // 摘要锚（P 节体档行＋K1 判读）。
    for anchor in [
        "[PASS] P.a 哈希核 31 条、种子/LUT 站复钉（e0257 增补七）",
        "    0x6f17a714: mov esi, 0x7fed7fed",
        "    0x6f17a71a: mov edi, 0xeeeeeeee",
        "    0x6f17a735: mov ecx, dword ptr [ecx*4 + 0x6f964420]",
        "    0x6f17a73c: sub ecx, dword ptr [eax*4 + 0x6f964420]",
        "[PASS] P.c 槽访问器 6 条＝[ecx+idx*4+0x58] ret 4（e0213 复钉）",
        "[PASS] P.c2 e0165 L41",
        "后继独立体 0x6f1c3340（[ecx+8]+idx*4 访问器）",
        "[PASS] P.e T 原语 16 条",
        "软加核 0x6f0529d0 站新增",
        "[PASS] P.f q 分配 54 条",
        "    0x6f03a1e7: mov dword ptr [eax + 0xc], 0x2b61676c",
        "    0x6f03a1ee: mov dword ptr [eax + 0x10], 0x2b616761",
        "[PASS] P.g hit 16 条",
        "[PASS] P.h 十六分支 16 支（键对+call 目标机械提取）",
        "[PASS] P.i 处理器 41 条三支",
        "首支=kind1→0x6f030831 call 0x6f02f0e0",
        "哨兵写 [0x6fb5973c]=0x40190064/[0x6fb59744]=实例",
        "FUN_6f038110(实例,0) 卸挂接",
        "0x6f03aa50 复钉＝[q+0x54] 实例写站、非零 inc [实例+4]",
        "[PASS] P.j slot17 包装 21 条",
    ] {
        assert!(st.contains(anchor), "ev5 摘要缺锚：{anchor}");
    }
}

/// C-B29：键三件数据面身份（'Babr' 荒芜光环 buff＋'Ablr'/'Acrg' 零命中负结论
/// 带界＋'ACrg' 变体注记）。
#[test]
fn w5_key_data_plane() {
    // 键值形：三键＝getter imm 原值（BE 打包，与十六分支 LE 打包不同族）。
    assert_eq!(bc::ABILITY_KEY_BABR, u32::from_be_bytes(*b"Babr"));
    assert_eq!(bc::ABILITY_KEY_ABLR, u32::from_be_bytes(*b"Ablr"));
    assert_eq!(bc::ABILITY_KEY_ACRG, u32::from_be_bytes(*b"Acrg"));
    // 'Babr' 数据面定谳＝不死族荒芜光环 buff（AbilityBuffData row Y104）。
    assert_eq!(bc::BABR_BUFF_ROW, 104);
    assert_eq!(bc::BABR_ALIAS, "Babr");
    assert_eq!(bc::BABR_CODE, "Babr");
    assert_eq!(bc::BABR_COMMENTS, "AuraBlightRegen");
    assert_eq!(bc::BABR_SORT, "unit");
    assert_eq!(bc::BABR_RACE, "undead");
    assert_eq!(bc::BABR_SPELLDETAIL, "2");
    assert_eq!(
        bc::BABR_BUFF_ART,
        "ReplaceableTextures\\CommandButtons\\BTNRegenerationAura.blp"
    );
    assert_eq!(
        bc::BABR_TARGET_ART,
        "Abilities\\Spells\\Other\\GeneralAuraTarget\\GeneralAuraTarget.mdl"
    );
    assert_eq!(bc::BABR_TARGET_ATTACH, "origin");
    assert_eq!(bc::BABR_BUFF_TIP, "荒芜光环");
    assert!(bc::BABR_BUFF_UBERTIP.starts_with("该单位处在荒芜光环的作用之下"));
    // 'ACrg' 变体＝不同 4CC（不得混同）。
    assert_eq!(bc::ABILITY_KEY_ACRG_VARIANT, u32::from_be_bytes(*b"ACrg"));
    assert_ne!(bc::ABILITY_KEY_ACRG, bc::ABILITY_KEY_ACRG_VARIANT);
    assert_eq!(bc::ABILITY_KEY_ACRG_VARIANT, 0x4143_7267);
    assert_eq!(bc::ABILITY_KEY_ACRG, 0x4163_7267);
    assert_eq!(bc::ACRG_VARIANT_ROW, 446);
    assert_eq!(bc::ACRG_VARIANT_ALIAS, "ACrg");
    assert_eq!(bc::ACRG_VARIANT_CODE, "ANrf");
    assert_eq!(bc::ACRG_VARIANT_COMMENTS, "Rain of Fire (creep,greater)");
    assert_eq!(bc::ACRG_VARIANT_RACE, "creeps");
    assert_eq!(bc::ACRG_VARIANT_NAME, "火焰雨");
    assert_eq!(bc::ACRG_VARIANT_TIP, "火焰雨(|cffffcc00F|r)");
    // 负结论检索范围：23 生效成员名面机械对拍（'Ablr'/'Acrg' 零命中的界）。
    let slk = ev5_slk();
    let members = parse_effective_members(&slk);
    assert_eq!(members.len(), 23, "effective 生效成员恰 23 件");
    let got: Vec<&str> = members.iter().map(|s| s.as_str()).collect();
    assert_eq!(got.as_slice(), &bc::ABILITY_KEY_SCAN_MEMBERS[..]);
    assert!(
        bc::ABILITY_KEY_SCAN_MEMBERS.contains(&"Units\\AbilityBuffData.slk"),
        "'Babr' 阳性对照件在界内"
    );
    assert_eq!(bc::ABILITY_KEY_SCAN_FILTER, "ability|buff|worldeditstrings");
    // 摘要锚（SLK 探针 C 节）。
    for anchor in [
        "[PASS] C2 阳性对照 'Babr' 命中＝SLK row 1＋TXT 2（检索通道有效）",
        "X1=Babr X2=Babr X3=AuraBlightRegen",
        "X7=unit X8=undead",
        "Buffart=ReplaceableTextures\\CommandButtons\\BTNRegenerationAura.blp",
        "Bufftip=荒芜光环",
        "'Ablr' 0x41626c72：0 命中",
        "'Acrg' 0x41637267：0 命中",
        "[PASS] C5 'Ablr' 名面零命中（负结论带界＝全部 effective 名面件）",
        "[PASS] C6 'Acrg' 名面零命中（负结论带界＝全部 effective 名面件）",
        "[PASS] C7 变体 'ACrg' AbilityData row 在档",
        "扫描件数=23（effective 胜出读取；名面=路径含 ability|buff|worldeditstrings 的 .slk/.txt）",
    ] {
        assert!(slk.contains(anchor), "ev5 slk 摘要缺锚：{anchor}");
    }
}

// ===== BLIGHT-W6（R194 增补（BLIGHT-EV6）契约消费 C-B30..C-B35，2026-12-08） =====
//
// 预期值机械解析自三份确定性摘要（LF 归一 sha256 实算校验，不手抄）：
// - `evidence/summaries/blight-ev6-static.txt`（25/25 PASS，`b8bac9f3…36b6a`）
// - `evidence/summaries/blight-ev6-slk.txt`（7/7 PASS，`4622a269…2fb`）
// - `evidence/summaries/blight-ev6-emu.txt`（7/7 PASS，`82b281fb…4fc`）
// 消费窗零 REA job、零新 E-ID、零 War3.exe 启动/attach；公共单源复用
// `war3::math::softfloat::soft_add`（C-B32）与 `game_hud::portrait::handle_pool`（C-B34）。

fn sha256_lf_hex(bytes: &[u8]) -> String {
    let lf: Vec<u8> = bytes.iter().copied().filter(|&b| b != b'\r').collect();
    let digest = common::sha256(&lf);
    let mut out = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

fn load_ev6_pinned(rel_path: &str, want_lf_sha256: &str) -> String {
    let raw = std::fs::read(repo_root().join(rel_path))
        .unwrap_or_else(|e| panic!("读取 EV6 摘要失败 {rel_path}: {e}"));
    let got_sha = sha256_lf_hex(&raw);
    assert_eq!(
        got_sha, want_lf_sha256,
        "{rel_path} LF sha256 漂移：got={got_sha} want={want_lf_sha256}"
    );
    String::from_utf8(raw.into_iter().filter(|&b| b != b'\r').collect())
        .unwrap_or_else(|e| panic!("{rel_path} 非法 UTF-8: {e}"))
}

fn ev6_static() -> String {
    load_ev6_pinned(
        "evidence/summaries/blight-ev6-static.txt",
        bc::EV6_STATIC_SUMMARY_SHA256,
    )
}

fn ev6_slk() -> String {
    load_ev6_pinned(
        "evidence/summaries/blight-ev6-slk.txt",
        bc::EV6_SLK_SUMMARY_SHA256,
    )
}

fn ev6_emu() -> String {
    load_ev6_pinned(
        "evidence/summaries/blight-ev6-emu.txt",
        bc::EV6_EMU_SUMMARY_SHA256,
    )
}

fn parse_hex_u32(tok: &str) -> u32 {
    let s = tok
        .trim()
        .trim_matches('\'')
        .trim_matches('"')
        .strip_prefix("0x")
        .unwrap_or_else(|| panic!("期望 0x 前缀十六进制，实际={tok:?}"));
    u32::from_str_radix(s, 16).unwrap_or_else(|e| panic!("十六进制解析失败 {tok:?}: {e}"))
}

/// 解析 Python 列表 `['0x....', ...]`（含空列表 `[]`）。
fn parse_py_hex_list(bracket_expr: &str) -> Vec<u32> {
    let inner = bracket_expr
        .trim()
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .unwrap_or_else(|| panic!("期望 [...] 列表，实际={bracket_expr:?}"))
        .trim();
    if inner.is_empty() {
        return Vec::new();
    }
    inner.split(',').map(parse_hex_u32).collect()
}

/// 从体档头行 `[TAG] 体=[0xSTART,0xEND) N 条 ...` 解析 `(start, end, insns)`。
fn parse_body_header(st: &str, tag_prefix: &str) -> (u32, u32, usize) {
    let line = st
        .lines()
        .find(|l| l.contains(tag_prefix) && l.contains("体=["))
        .unwrap_or_else(|| panic!("ev6 static 缺体档头：{tag_prefix}"));
    let after_body = line
        .split_once("体=[")
        .unwrap_or_else(|| panic!("行缺 体=[：{line}"))
        .1;
    let (range_part, rest) = after_body
        .split_once(") ")
        .unwrap_or_else(|| panic!("行缺 ) ：{line}"));
    let (s_str, e_str) = range_part
        .split_once(',')
        .unwrap_or_else(|| panic!("范围缺逗号：{range_part}"));
    let insns_str = rest
        .split_whitespace()
        .next()
        .unwrap_or_else(|| panic!("缺条数：{rest}"));
    let insns: usize = insns_str
        .parse()
        .unwrap_or_else(|e| panic!("条数解析失败 {insns_str:?}: {e}"));
    (parse_hex_u32(s_str), parse_hex_u32(e_str), insns)
}

/// 解析 G5 Ipse 16 行：`  k0/k1 wrap=0x.. sget=0x.. pop=0x.. vt=0x.. RTTI=..`。
fn parse_ev6_ipse_proxies(st: &str) -> Vec<(u32, u32, u32, u32, u32, u32, String)> {
    let mut out = Vec::new();
    for line in st.lines() {
        let t = line.trim();
        if !t.contains(" wrap=0x") || !t.contains(" RTTI=") {
            continue;
        }
        let parts: Vec<&str> = t.split_whitespace().collect();
        assert_eq!(parts.len(), 6, "Ipse 代理行应为 6 列：{t}");
        let (k0s, k1s) = parts[0]
            .split_once('/')
            .unwrap_or_else(|| panic!("键对缺 /：{t}"));
        let k0b: [u8; 4] = k0s
            .as_bytes()
            .try_into()
            .unwrap_or_else(|_| panic!("key0 非 4B：{k0s:?}"));
        let k1b: [u8; 4] = k1s
            .as_bytes()
            .try_into()
            .unwrap_or_else(|_| panic!("key1 非 4B：{k1s:?}"));
        let wrap = parse_hex_u32(parts[1].strip_prefix("wrap=").expect("wrap="));
        let sget = parse_hex_u32(parts[2].strip_prefix("sget=").expect("sget="));
        let pop = parse_hex_u32(parts[3].strip_prefix("pop=").expect("pop="));
        let vt = parse_hex_u32(parts[4].strip_prefix("vt=").expect("vt="));
        let rtti = parts[5].strip_prefix("RTTI=").expect("RTTI=").to_string();
        out.push((
            u32::from_le_bytes(k0b),
            u32::from_le_bytes(k1b),
            wrap,
            sget,
            pop,
            vt,
            rtti,
        ));
    }
    out
}

/// 解析 G6 13 行消费类：`  消费类 <label>: vt=0x..[slot]=0x.. RTTI=..`。
fn parse_ev6_consumer_slots(st: &str) -> Vec<(String, u32, u32, u32, String)> {
    let mut out = Vec::new();
    for line in st.lines() {
        let Some(rest) = line.trim().strip_prefix("消费类 ") else {
            continue;
        };
        let (label, rhs) = rest
            .split_once(": vt=")
            .unwrap_or_else(|| panic!("消费类行缺 `: vt=`：{line}"));
        let (vt_and_slot, rtti_part) = rhs
            .split_once(" RTTI=")
            .unwrap_or_else(|| panic!("消费类行缺 ` RTTI=`：{line}"));
        let (vt_s, slot_and_fn) = vt_and_slot
            .split_once('[')
            .unwrap_or_else(|| panic!("缺 [：{vt_and_slot}"));
        let (slot_s, fn_s) = slot_and_fn
            .split_once("]=")
            .unwrap_or_else(|| panic!("缺 ]=：{slot_and_fn}"));
        let slot: u32 = slot_s
            .parse()
            .unwrap_or_else(|e| panic!("slot 解析失败 {slot_s:?}: {e}"));
        out.push((
            label.to_string(),
            parse_hex_u32(vt_s),
            slot,
            parse_hex_u32(fn_s),
            rtti_part.to_string(),
        ));
    }
    out
}

/// 解析 `blight-ev6-emu.txt` E1 锚点表：`锚点={0: ('0xc7000000', -32768.0), ...}` → `Vec<(u32, u32)>`。
fn parse_emu_e1_anchors(emu: &str) -> Vec<(u32, u32)> {
    let line = emu
        .lines()
        .find(|l| l.contains("FUN_6f7203e0 n=0..511：") && l.contains("锚点={"))
        .expect("ev6 emu 缺 E1 锚点行");
    let dict = line
        .split_once("锚点={")
        .expect("锚点={")
        .1
        .strip_suffix('}')
        .expect("尾 }");
    let mut out = Vec::new();
    for entry in dict.split("), ") {
        let entry = entry.trim().trim_end_matches(')');
        let (n_s, tup) = entry
            .split_once(": (")
            .unwrap_or_else(|| panic!("E1 锚点格式异常：{entry}"));
        let hex_s = tup
            .split_once(',')
            .unwrap_or_else(|| panic!("E1 元组缺逗号：{tup}"))
            .0;
        let n: u32 = n_s
            .trim()
            .parse()
            .unwrap_or_else(|e| panic!("n 解析失败 {n_s:?}: {e}"));
        out.push((n, parse_hex_u32(hex_s)));
    }
    out
}

/// 摘要校验：三份 EV6 摘要 LF sha256 钉＋Game.dll 身份＋总断言 PASS/FAIL 计数。
#[test]
fn w6_ev6_summary_sha256_pins() {
    let st = ev6_static();
    let slk = ev6_slk();
    let emu = ev6_emu();
    let game_sha =
        "Game.dll sha256 = e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
    assert!(st.contains(game_sha), "static 缺 Game.dll sha256");
    assert!(emu.contains(game_sha), "emu 缺 Game.dll sha256");
    assert!(
        st.contains("-- 断言 25 项：PASS=25 FAIL=0 --"),
        "static 断言汇总不匹配"
    );
    assert!(
        slk.contains("-- 断言 7 项：PASS=7 FAIL=0 --"),
        "slk 断言汇总不匹配"
    );
    assert!(
        emu.contains("-- 断言 7 项：PASS=7 FAIL=0 --"),
        "emu 断言汇总不匹配"
    );
}

/// C-B30（G1）：`FUN_6f0f2e50` 六路事件遍历＋下层 7 子体＋孪生体 `FUN_6f0f3220`＋emu E3 对拍。
#[test]
fn w6_c_b30_event_walk_and_twin() {
    let st = ev6_static();
    let emu = ev6_emu();

    // 1. 主体体界、条数、调用者、六路跳表、case1 四路跳表、孪生体跳表全部自摘要机械解析对拍。
    let (s, e, n) = parse_body_header(&st, "[FUN_6f0f2e50]");
    assert_eq!((s, e), bc::EVENT_WALK_BODY);
    assert_eq!(n, bc::EVENT_WALK_INSNS);
    assert_eq!(bc::EVENT_WALK_BODY.0, bc::FN_SLOT17_EVENT_WALK_6F0F2E50);

    let caller_line = st
        .lines()
        .find(|l| l.contains("0x6f0f2e50 调用者："))
        .expect("缺 0x6f0f2e50 调用者行");
    let (_, e8_rest) = caller_line.split_once("E8=").expect("E8=");
    let (e8_str, e9_str) = e8_rest.split_once(" E9=").expect("E9=");
    assert_eq!(parse_py_hex_list(e8_str), bc::EVENT_WALK_E8_CALLERS);
    assert_eq!(parse_py_hex_list(e9_str), bc::EVENT_WALK_E9_JUMPERS);

    let jtab_line = st
        .lines()
        .find(|l| l.contains("跳表 0x6f0f2ee8（6 项）= "))
        .expect("缺 6 路跳表行");
    let jtab_parsed = parse_py_hex_list(jtab_line.split_once("= ").unwrap().1);
    assert_eq!(jtab_parsed, bc::EVENT_WALK_JUMP_TABLE);
    for (arm, &jt) in bc::EVENT_WALK_ARMS.iter().zip(jtab_parsed.iter()) {
        assert_eq!(arm.jump_target, jt, "arm {} 跳表目标一致", arm.kind);
        let tag = format!("[G1.case{} FUN_{:08x}]", arm.kind, arm.callee);
        let (cs, ce, cn) = parse_body_header(&st, &tag);
        assert_eq!(cs, arm.callee, "arm {} 入口一致", arm.kind);
        assert_eq!(ce, arm.body_end, "arm {} 尾界一致", arm.kind);
        assert_eq!(cn, arm.insns, "arm {} 条数一致", arm.kind);
    }

    let c1_line = st
        .lines()
        .find(|l| l.contains("case1 四路跳表 0x6f0f25b8 = "))
        .expect("缺 case1 跳表行");
    assert_eq!(
        parse_py_hex_list(c1_line.split_once("= ").unwrap().1),
        bc::EVENT_CASE1_JUMP_TABLE
    );
    assert_eq!(bc::EVENT_CASE1_LIST_OFFSETS, [0x78, 0x88, 0x98, 0xa8]);

    for sub in bc::EVENT_WALK_SUB_BODIES {
        let tag = format!("[G1.sub {}（", sub.name);
        let (ss, se, sn) = parse_body_header(&st, &tag);
        assert_eq!((ss, se), sub.body, "子体 {} 界一致", sub.name);
        assert_eq!(sn, sub.insns, "子体 {} 条数一致", sub.name);
    }

    let (ts, te, tn) = parse_body_header(&st, "[G1.twin FUN_6f0f3220");
    assert_eq!((ts, te), bc::EVENT_WALK_TWIN_BODY);
    assert_eq!(tn, bc::EVENT_WALK_TWIN_INSNS);
    let twin_j_line = st
        .lines()
        .find(|l| l.contains("孪生体 0x6f0f3220 跳表 0x6f0f32e0 = "))
        .expect("缺孪生体跳表行");
    let twin_j_rhs = twin_j_line
        .split_once("= ")
        .unwrap()
        .1
        .split_once('（')
        .unwrap()
        .0;
    assert_eq!(
        parse_py_hex_list(twin_j_rhs),
        bc::EVENT_WALK_TWIN_JUMP_TABLE
    );
    assert_eq!(
        bc::EVENT_WALK_TWIN_JUMP_TABLE[2],
        bc::EVENT_WALK_TWIN_CASE2_SKIP
    );

    // 2. 机械解析 blight-ev6-emu.txt E3 结果并与 event_dispatch_6f0f2f00 / event_walk_6f0f2e50 逐值对拍。
    let e3_line = emu
        .lines()
        .find(|l| l.contains("arg0=0 后 sub1[+0x48]="))
        .expect("ev6 emu 缺 E3 结果行");
    let (lhs, rhs) = e3_line.split_once("；arg0=def 后 ").expect("E3 分隔");
    let want_v_zero = parse_hex_u32(lhs.split_once("sub1[+0x48]=").unwrap().1);
    let (sub0_s, sub1_s) = rhs.split_once(' ').expect("E3 sub0/sub1");
    let want_v_sub0 = parse_hex_u32(sub0_s.strip_prefix("sub0[+0x48]=").unwrap());
    let want_v_sub1 = parse_hex_u32(sub1_s.strip_prefix("sub1[+0x48]=").unwrap());

    let e3_entries = [
        bc::EventWalkEntry {
            kind: 5,
            arg0: 1,
            arg1: 0x1357_2468,
            arg2: 0,
            flags: 0,
        },
        bc::EventWalkEntry {
            kind: 6,
            arg0: 0,
            arg1: 0xdead_beef,
            arg2: 0,
            flags: 0,
        },
        bc::EventWalkEntry {
            kind: 5,
            arg0: 5,
            arg1: 0xcafe_babe,
            arg2: 0,
            flags: 0,
        },
    ];
    let mut subs = [
        bc::EventWalkSubSlot {
            present: true,
            ..Default::default()
        },
        bc::EventWalkSubSlot {
            present: true,
            ..Default::default()
        },
    ];
    // arg0 = 0 → FUN_6f0f2f00 早退零写
    assert_eq!(
        bc::event_dispatch_6f0f2f00(0, 0, false, &mut subs, &e3_entries),
        None
    );
    assert_eq!(subs[1].value_0x48, want_v_zero, "E3: arg0=0 早退零写");
    // arg0 = def → FUN_6f0f2e50 仅 entry0(case5) 写 sub1[+0x48]，kind=6 与 idx=5 均安全跳过
    let steps = bc::event_dispatch_6f0f2f00(0x1000, 0, false, &mut subs, &e3_entries)
        .expect("非零 def 进入遍历");
    assert_eq!(
        steps,
        vec![
            bc::EventWalkStep::Case5WriteValue {
                idx: 1,
                value: 0x1357_2468
            },
            bc::EventWalkStep::SkippedOutOfRangeKind { kind: 6 },
            bc::EventWalkStep::SkippedGate {
                kind: 5,
                reason: bc::EventWalkSkipReason::IndexOutOfRange
            },
        ]
    );
    assert_eq!(subs[0].value_0x48, want_v_sub0, "E3: sub0 未被误写");
    assert_eq!(subs[1].value_0x48, want_v_sub1, "E3: sub1 写入 0x13572468");

    // 3. case0..case4 双链挂摘对称模型与门控覆盖。
    let mut chain_subs = [
        bc::EventWalkSubSlot {
            present: true,
            ..Default::default()
        },
        bc::EventWalkSubSlot {
            present: true,
            ..Default::default()
        },
        bc::EventWalkSubSlot {
            present: false, // null slot
            ..Default::default()
        },
    ];
    let chain_entries = [
        // case0: flags bit0 置位 → -2 哨兵路径
        bc::EventWalkEntry {
            kind: 0,
            arg0: 0,
            arg1: 0,
            arg2: 0,
            flags: 1,
        },
        // case1: sub0 挂 subkind=2 (+0x98)；subkind=4 越界；null slot 拦截
        bc::EventWalkEntry {
            kind: 1,
            arg0: 0,
            arg1: 2,
            arg2: 0,
            flags: 0,
        },
        bc::EventWalkEntry {
            kind: 1,
            arg0: 0,
            arg1: 4,
            arg2: 0,
            flags: 0,
        },
        bc::EventWalkEntry {
            kind: 1,
            arg0: 2,
            arg1: 0,
            arg2: 0,
            flags: 0,
        },
        // case3: sub0 挂到 sub1 op=2 (+0x50)；op=9 不支持
        bc::EventWalkEntry {
            kind: 3,
            arg0: 0,
            arg1: 1,
            arg2: 2,
            flags: 0,
        },
        bc::EventWalkEntry {
            kind: 3,
            arg0: 0,
            arg1: 1,
            arg2: 9,
            flags: 0,
        },
        // case4: 摘 sub0 list2（不动 list1）
        bc::EventWalkEntry {
            kind: 4,
            arg0: 0,
            arg1: 0,
            arg2: 0,
            flags: 0,
        },
        // case3 op=3 (+0x60) 重挂，再 case2 flag=1 双摘
        bc::EventWalkEntry {
            kind: 3,
            arg0: 0,
            arg1: 1,
            arg2: 3,
            flags: 0,
        },
        bc::EventWalkEntry {
            kind: 2,
            arg0: 0,
            arg1: 1,
            arg2: 0,
            flags: 0,
        },
    ];
    let csteps = bc::event_walk_6f0f2e50(0, true, &mut chain_subs, &chain_entries);
    assert_eq!(
        csteps,
        vec![
            bc::EventWalkStep::Case0Borrow {
                entry_idx: 0,
                fallback_sentinel_neg2: true,
                arg2_present: true,
                sub_count_before: 3,
            },
            bc::EventWalkStep::Case1AttachList1 {
                idx: 0,
                subkind: 2,
                list_offset: 0x98,
            },
            bc::EventWalkStep::SkippedGate {
                kind: 1,
                reason: bc::EventWalkSkipReason::SubkindOutOfRange,
            },
            bc::EventWalkStep::SkippedGate {
                kind: 1,
                reason: bc::EventWalkSkipReason::NullSubSlot,
            },
            bc::EventWalkStep::Case3AttachList2 {
                idx_a: 0,
                idx_b: 1,
                op: 2,
                head_offset: 0x50,
            },
            bc::EventWalkStep::SkippedGate {
                kind: 3,
                reason: bc::EventWalkSkipReason::UnsupportedOp,
            },
            bc::EventWalkStep::Case4DetachList2 {
                idx: 0,
                detached_list2: true,
            },
            bc::EventWalkStep::Case3AttachList2 {
                idx_a: 0,
                idx_b: 1,
                op: 3,
                head_offset: 0x60,
            },
            bc::EventWalkStep::Case2DetachBoth {
                idx: 0,
                flag: 1,
                detached_list2: true,
                detached_list1: true,
            },
        ]
    );
    assert_eq!(chain_subs[0].list1_slot, None);
    assert_eq!(chain_subs[0].list2_link, None);
}

/// C-B31（G2）：`FUN_6f02f0e0` kind1 九步拆除链＋`CAgentDestroyEvent`＋`CEffectBlight` 槽13 & `+0x24` `CAgentTimer` 勘正＋emu E2 三情景对拍。
#[test]
fn w6_c_b31_kind1_recycle_chain() {
    let st = ev6_static();
    let emu = ev6_emu();

    // 1. 静态体界、调用者、静态事件对象与下游 6 体机械对拍。
    let (s, e, n) = parse_body_header(&st, "[FUN_6f02f0e0]");
    assert_eq!((s, e), bc::KIND1_RECYCLE_BODY);
    assert_eq!(n, bc::KIND1_RECYCLE_INSNS);
    assert_eq!(bc::KIND1_RECYCLE_BODY.0, bc::FN_KIND1_RECYCLE_6F02F0E0);

    let caller_line = st
        .lines()
        .find(|l| l.contains("0x6f02f0e0 调用者："))
        .expect("缺 0x6f02f0e0 调用者行");
    let (_, e8_rest) = caller_line.split_once("E8=").unwrap();
    let (e8_str, e9_str) = e8_rest.split_once(" E9=").unwrap();
    assert_eq!(parse_py_hex_list(e8_str), bc::KIND1_RECYCLE_E8_CALLERS);
    assert_eq!(parse_py_hex_list(e9_str), bc::KIND1_RECYCLE_E9_JUMPERS);

    assert_eq!(
        bc::AGENT_DESTROY_EVENT_STATIC + bc::AGENT_DESTROY_EVENT_ID_OFF,
        bc::KIND1_SENTINEL_SLOTS[0]
    );
    assert_eq!(
        bc::AGENT_DESTROY_EVENT_STATIC + bc::AGENT_DESTROY_EVENT_INST_OFF,
        bc::KIND1_SENTINEL_SLOTS[1]
    );
    assert_eq!(
        bc::EFFECT_VT_SLOTS[4],
        bc::FN_EFFECT_BLIGHT_SLOT4_6F0562E0,
        "CEffectBlight::slot4 单源对拍"
    );
    assert_eq!(
        bc::EFFECT_VT_SLOTS[13],
        bc::FN_EFFECT_BLIGHT_SLOT13_6F472BB0,
        "CEffectBlight::slot13 单源对拍"
    );
    assert_eq!(bc::KIND1_RECYCLE_STEPS.len(), 9);

    for (tag, want_body, want_insns) in [
        (
            "[G2.callee FUN_6f038510]",
            bc::CLEAR_SEC_OBSERVERS_BODY,
            bc::CLEAR_SEC_OBSERVERS_INSNS,
        ),
        (
            "[G2.callee FUN_6f056240]",
            bc::CLEAR_MAIN_OBSERVERS_BODY,
            bc::CLEAR_MAIN_OBSERVERS_INSNS,
        ),
        (
            "[G2.callee FUN_6f038110]",
            bc::MOUNT_CORE_BODY,
            bc::MOUNT_CORE_INSNS,
        ),
        (
            "[G2.callee FUN_6f03aa50]",
            bc::Q_INSTANCE_WRITE_BODY,
            bc::Q_INSTANCE_WRITE_INSNS,
        ),
        (
            "[G2.CEffectBlight::slot4 FUN_6f0562e0]",
            bc::EFFECT_BLIGHT_SLOT4_BODY,
            bc::EFFECT_BLIGHT_SLOT4_INSNS,
        ),
        (
            "[G2.CEffectBlight::slot13 FUN_6f472bb0]",
            bc::EFFECT_BLIGHT_SLOT13_BODY,
            bc::EFFECT_BLIGHT_SLOT13_INSNS,
        ),
    ] {
        let (bs, be, bn) = parse_body_header(&st, tag);
        assert_eq!((bs, be), want_body, "{tag} 体界一致");
        assert_eq!(bn, want_insns, "{tag} 条数一致");
    }

    for anchor in [
        "静态事件对象 0x6fb59734: vt=0x6f952270 RTTI=.?AVCAgentDestroyEvent@@ [id@+8]=0x40190064",
        "0x6fb5973c imm32=[('.text', '0x6f02f0fb')]；0x6fb59744 imm32=[('.text', '0x6f02f107')]",
        "CEffectBlight+0x24 内嵌对象 vt 0x6f95254c RTTI = .?AVCAgentTimer@@（勘正 EV2 L491 'CAgent 基 vt' 标注）",
        "0x6f472bb3: call 0x6f038610",
        "0x6f472bbc: jmp 0x6f0434f0",
    ] {
        assert!(st.contains(anchor), "ev6 static 缺 G2 锚：{anchor}");
    }
    assert_eq!(bc::EFFECT_BLIGHT_TIMER_OFF, 0x24);
    assert_eq!(bc::EFFECT_BLIGHT_TIMER_VT, 0x6f95_254c);
    assert_eq!(bc::EFFECT_BLIGHT_TIMER_RTTI, ".?AVCAgentTimer@@");
    assert_eq!(bc::AGENT_DESTROY_EVENT_VT, 0x6f95_2270);
    assert_eq!(bc::AGENT_DESTROY_EVENT_RTTI, ".?AVCAgentDestroyEvent@@");
    assert_eq!(
        bc::AGENT_DESTROY_EVENT_WRITE_IMM_SITES,
        [0x6f02_f0fb, 0x6f02_f107]
    );

    // 2. 机械解析 blight-ev6-emu.txt E2 三情景（CaseA/CaseB/CaseC）逐项对拍。
    let hook_projection = |evts: &[bc::Kind1RecycleEvent]| -> String {
        let parts: Vec<String> = evts
            .iter()
            .filter_map(|e| match *e {
                bc::Kind1RecycleEvent::Resolve { handle, tag } => {
                    Some(format!("('resolve', {handle}, {tag})"))
                }
                bc::Kind1RecycleEvent::BroadcastDestroySlot4 {
                    inst,
                    event_addr,
                    event_id,
                    payload_inst,
                } => Some(format!(
                    "('vt_slot4', {inst}, {event_addr}, {event_id}, {payload_inst})"
                )),
                bc::Kind1RecycleEvent::OnDestroySlot13 { inst } => {
                    Some(format!("('vt_slot13', {inst})"))
                }
                bc::Kind1RecycleEvent::VirtualDtorSlot0 { inst } => {
                    Some(format!("('vt_dtor', {inst})"))
                }
                _ => None,
            })
            .collect();
        format!("[{}]", parts.join(", "))
    };

    let inst_va: u32 = 268_435_696; // 0x100000f0（emu E2 实分配地址）
    let handle_in: u32 = 0x11;
    let tag_in: u32 = 0x2b61_676c;

    // Case A: refs = 1 -> 0 -> triggers vt_dtor
    let case_a_line = emu
        .lines()
        .find(|l| l.contains("CaseA(refs=1):"))
        .expect("ev6 emu 缺 CaseA");
    let out_a = bc::kind1_recycle_6f02f0e0(
        handle_in,
        tag_in,
        bc::Kind1RecycleState {
            q_resolved: true,
            q_instance_0x54: inst_va,
            inst_refs_0x04: 1,
            inst_mount_0x0c: 0xaaaa,
            inst_mount_0x10: 0xbbbb,
            inst_main_obs_0x08: 0x1111,
            inst_sec_obs_0x1c: 0x2222,
        },
    );
    let expected_a_tail = format!(
        "trace={} refs={} [+0xc]={:#x} [+0x10]={:#x} [q+0x54]={:#x}",
        hook_projection(&out_a.trace),
        out_a.state.inst_refs_0x04,
        out_a.state.inst_mount_0x0c,
        out_a.state.inst_mount_0x10,
        out_a.state.q_instance_0x54,
    );
    assert!(
        case_a_line.ends_with(&expected_a_tail),
        "CaseA 对拍失配：emu={case_a_line} vs got={expected_a_tail}"
    );
    assert!(out_a.destroyed);
    assert_eq!(out_a.state.inst_main_obs_0x08, 0);
    assert_eq!(out_a.state.inst_sec_obs_0x1c, 0);

    // Case B: refs = 2 -> 1 -> skips vt_dtor, still unmounts and clears [q+0x54]
    let case_b_line = emu
        .lines()
        .find(|l| l.contains("CaseB(refs=2):"))
        .expect("ev6 emu 缺 CaseB");
    let out_b = bc::kind1_recycle_6f02f0e0(
        handle_in,
        tag_in,
        bc::Kind1RecycleState {
            q_resolved: true,
            q_instance_0x54: inst_va,
            inst_refs_0x04: 2,
            inst_mount_0x0c: 0x1234,
            inst_mount_0x10: 0x5678,
            inst_main_obs_0x08: 0,
            inst_sec_obs_0x1c: 0,
        },
    );
    let expected_b_tail = format!(
        "trace={} refs={} [+0xc]={:#x} [+0x10]={:#x} [q+0x54]={:#x}",
        hook_projection(&out_b.trace),
        out_b.state.inst_refs_0x04,
        out_b.state.inst_mount_0x0c,
        out_b.state.inst_mount_0x10,
        out_b.state.q_instance_0x54,
    );
    assert!(
        case_b_line.ends_with(&expected_b_tail),
        "CaseB 对拍失配：emu={case_b_line} vs got={expected_b_tail}"
    );
    assert!(!out_b.destroyed);

    // Case C: [q+0x54] == 0 -> early return after resolve
    let case_c_line = emu
        .lines()
        .find(|l| l.contains("CaseC([q+0x54]==0):"))
        .expect("ev6 emu 缺 CaseC");
    let state_c_in = bc::Kind1RecycleState {
        q_resolved: true,
        q_instance_0x54: 0,
        inst_refs_0x04: 3,
        inst_mount_0x0c: 0x1234,
        inst_mount_0x10: 0x5678,
        inst_main_obs_0x08: 0x9999,
        inst_sec_obs_0x1c: 0x8888,
    };
    let out_c = bc::kind1_recycle_6f02f0e0(handle_in, tag_in, state_c_in);
    let expected_c_tail = format!("trace={}", hook_projection(&out_c.trace));
    assert!(
        case_c_line.ends_with(&expected_c_tail),
        "CaseC 对拍失配：emu={case_c_line} vs got={expected_c_tail}"
    );
    assert_eq!(out_c.state, state_c_in, "CaseC 早退零副作用");
    assert!(!out_c.destroyed);

    // 补充边界：q 未解析同样在步骤 ① 零副作用早退。
    let state_null_q = bc::Kind1RecycleState {
        q_resolved: false,
        q_instance_0x54: inst_va,
        ..state_c_in
    };
    let out_null_q = bc::kind1_recycle_6f02f0e0(handle_in, tag_in, state_null_q);
    assert_eq!(out_null_q.trace.len(), 1);
    assert_eq!(out_null_q.state, state_null_q);
    assert!(!out_null_q.destroyed);
}

/// C-B32（G3）：T 原语常量 `0x6fbede8c = -98304.0f` 闭合＋`angle_to_world_6f7203e0(n)` 全域 512 点 0 ULP 对拍。
#[test]
fn w6_c_b32_angle_to_world_closure() {
    let st = ev6_static();
    let emu = ev6_emu();

    // 1. 静态写站 thunk / _initterm / 双 imm 站 / 软加核体界对拍。
    let (ts, te, tn) = parse_body_header(&st, "[G3.thunk FUN_6f017d60]");
    assert_eq!((ts, te), bc::ANGLE_WORLD_CONST_INIT_BODY);
    assert_eq!(tn, bc::ANGLE_WORLD_CONST_INIT_INSNS);
    assert_eq!(
        bc::FN_ANGLE_WORLD_CONST_INIT_6F017D60,
        bc::ANGLE_WORLD_CONST_INIT_BODY.0
    );
    assert_eq!(bc::ANGLE_WORLD_CONST_INIT_IMM_I32 as u32, 0xfffe_8000);
    assert_eq!(bc::ANGLE_WORLD_CONST_INITTERM_SLOT, 0x6f95_086c);
    assert_eq!(bc::ANGLE_WORLD_CONST_IMM_SITES, [0x6f01_7d66, 0x6f72_03f4]);
    assert_eq!(bc::SOFT_ADD_CORE_BODY, (0x6f05_29d0, 0x6f05_2ae2));
    assert_eq!(bc::SOFT_ADD_CORE_INSNS, 108);
    assert_eq!(bc::FN_SOFT_ADD_CORE_6F0529D0, bc::SOFT_ADD_CORE_BODY.0);

    for anchor in [
        "0x6f017d60: mov edx, 0xfffe8000",
        "0x6f017d65: mov ecx, 0x6fbede8c",
        "0x6f017d6a: jmp 0x6f053b90",
        "_initterm 槽 [0x6f95086c] = 0x6f017d60；0x6fbede8c 全镜像 imm32 = [('.text', '0x6f017d66'), ('.text', '0x6f7203f4')]",
        "FUN_6f0529d0 体=[0x6f0529d0,0x6f052ae2) 108 条",
    ] {
        assert!(st.contains(anchor), "ev6 static 缺 G3 锚：{anchor}");
    }

    // 2. 机械解析 emu E1.a 常量位型与 E1.b 8 锚点。
    let e1a_line = emu
        .lines()
        .find(|l| l.contains("0x6f017d60 执行后 [0x6fbede8c] = "))
        .expect("ev6 emu 缺 E1.a 行");
    let emu_c_bits = parse_hex_u32(
        e1a_line
            .split_once("= ")
            .unwrap()
            .1
            .split_whitespace()
            .next()
            .unwrap(),
    );
    assert_eq!(bc::ANGLE_WORLD_CONST_BITS, emu_c_bits);
    assert_eq!(bc::ANGLE_WORLD_CONST_VALUE.to_bits(), emu_c_bits);
    assert_eq!(bc::ANGLE_WORLD_CONST_VALUE, -98_304.0f32);

    let anchors = parse_emu_e1_anchors(&emu);
    assert_eq!(anchors.len(), 8, "E1 应有 8 锚点");
    for (n, want_bits) in anchors {
        assert_eq!(
            bc::angle_to_world_6f7203e0(n).to_bits(),
            want_bits,
            "E1 锚点 n={n} 失配"
        );
    }

    // 3. 全域 n=0..=511 全部 512 点 0 ULP 对拍 128*(n-256) 与单源 soft_add。
    for n in 0u32..512 {
        let got = bc::angle_to_world_6f7203e0(n);
        let want = (128 * (n as i32 - 256)) as f32;
        assert_eq!(
            got.to_bits(),
            want.to_bits(),
            "FUN_6f7203e0 全域 n={n} 失配：got={:#010x} want={:#010x}",
            got.to_bits(),
            want.to_bits()
        );
        let direct = war3::math::softfloat::soft_add(
            f32::from_bits((n | bc::ANGLE_WORLD_OR_IMM) << bc::ANGLE_WORLD_SHIFT),
            bc::ANGLE_WORLD_CONST_VALUE,
        );
        assert_eq!(got.to_bits(), direct.to_bits(), "单源 soft_add 一致 n={n}");
    }
}

/// C-B33（G4）：`FUN_6f1c3330` 澄清注记（撤回 EV5 归并形误判＋`FUN_6f2bd430` 归位＋`e0165 L41` 实勘误候选；零新行为代码）。
#[test]
fn w6_c_b33_slot_accessor_clarification() {
    let st = ev6_static();

    let (s0, e0, n0) = parse_body_header(&st, "[G4.FUN_6f1c3330]");
    assert_eq!(s0, bc::FN_SLOT_RECORD_ACCESSOR_6F1C3330);
    assert_eq!(e0, bc::SLOT_RECORD_BODY_END);
    assert_eq!(n0, 6);

    let (s1, e1, n1) = parse_body_header(&st, "[G4.FUN_6f1c3340]");
    assert_eq!((s1, e1), bc::SLOT_RECORD_SUCCESSOR_BODY);
    assert_eq!(s1, bc::SLOT_RECORD_SUCCESSOR);
    assert_eq!(n1, bc::SLOT_RECORD_SUCCESSOR_INSNS);

    let succ_line = st
        .lines()
        .find(|l| l.contains("0x6f1c3340 E8="))
        .expect("缺 0x6f1c3340 E8 行");
    assert_eq!(
        parse_py_hex_list(succ_line.split_once("0x6f1c3340 E8=").unwrap().1),
        bc::SLOT_RECORD_SUCCESSOR_E8_CALLERS
    );

    let (ws, we, wn) = parse_body_header(&st, "[G4.FUN_6f2bd430 switch 窗]");
    assert_eq!((ws, we), bc::LOADING_RACE_SWITCH_WINDOW);
    assert_eq!(wn, bc::LOADING_RACE_SWITCH_WINDOW_INSNS);
    assert_eq!(bc::FN_LOADING_SLOT55_6F2BD430, 0x6f2b_d430);
    assert_eq!(
        bc::LOADING_RACE_SWITCH_CALL_SITES,
        [0x6f2b_d89f, 0x6f2b_d8ec]
    );
    assert_eq!(bc::LOADING_RACE_SWITCH_JUMP_BASE, 0x6f2b_d9d8);
    assert_eq!(bc::FN_SKIN_STRING_LOOKUP_6F324AD0, 0x6f32_4ad0);

    let j_line = st
        .lines()
        .find(|l| l.contains("FUN_6f2bd430 跳表 0x6f2bd9d8 = "))
        .expect("缺 FUN_6f2bd430 跳表行");
    assert_eq!(
        parse_py_hex_list(j_line.split_once("= ").unwrap().1),
        bc::LOADING_RACE_SWITCH_JUMP_TABLE
    );

    let str_line = st
        .lines()
        .find(|l| l.trim_start().starts_with("串表 = {"))
        .expect("缺五种族串表行");
    let inner = str_line
        .split_once("串表 = {")
        .unwrap()
        .1
        .strip_suffix('}')
        .unwrap();
    let parsed_strs: Vec<(u32, &str)> = inner
        .split(", ")
        .map(|kv| {
            let (k, v) = kv.split_once(": ").expect("串表 kv");
            (parse_hex_u32(k), v.trim_matches('\''))
        })
        .collect();
    assert_eq!(parsed_strs.as_slice(), &bc::LOADING_RACE_SKIN_STRINGS[..]);
}

/// C-B34（G5）：Ipse 16 代理类 RTTI 全表（与 `IPSE_BRANCH_TABLE` 1:1 对齐）＋`FUN_6f0f3470` 22 条站表＋共用句柄层引用。
#[test]
fn w6_c_b34_ipse_16_proxy_classes_and_6f0f3470() {
    let st = ev6_static();

    // 1. 机械解析 G5 16 行并与 IPSE_PROXY_CLASSES 逐字段对拍，再与 IPSE_BRANCH_TABLE 1:1 校验。
    let parsed = parse_ev6_ipse_proxies(&st);
    assert_eq!(parsed.len(), 16, "Ipse 代理类应恰 16 项");
    assert_eq!(bc::IPSE_PROXY_WRAP_INSNS, 22);
    for (i, ((k0, k1, wrap, sget, pop, vt, rtti), spec)) in
        parsed.iter().zip(bc::IPSE_PROXY_CLASSES.iter()).enumerate()
    {
        assert_eq!(
            (*k0, *k1, *wrap, *sget, *pop, *vt, rtti.as_str()),
            (
                spec.key0,
                spec.key1,
                spec.wrap_va,
                spec.sget_va,
                spec.pop_va,
                spec.vt_va,
                spec.rtti
            ),
            "Ipse 代理类第 {i} 项对拍失配"
        );
        // 与 W5 IPSE_BRANCH_TABLE 1:1 对齐
        assert_eq!(
            (spec.key0, spec.key1, spec.wrap_va),
            bc::IPSE_BRANCH_TABLE[i],
            "IPSE_PROXY_CLASSES[{i}] 与 IPSE_BRANCH_TABLE[{i}] 1:1 失配"
        );
        assert_eq!(
            bc::ipse_target_6f102450(spec.key0, spec.key1),
            Some(spec.wrap_va)
        );
    }

    // 2. FUN_6f0f3470 22 条站表与栈三元组纯函数。
    let (s, e, n) = parse_body_header(&st, "[G5.FUN_6f0f3470（");
    assert_eq!((s, e), bc::LEND_EVENT_CORE_BODY);
    assert_eq!(n, bc::LEND_EVENT_CORE_INSNS);
    assert_eq!(bc::LEND_EVENT_CORE_E8_CALLERS, [0x6f0f_337a]);
    assert_eq!(bc::LEND_EVENT_CORE_Q_SLOTS, [0x14, 0x18]);
    assert_eq!(bc::LEND_EVENT_CORE_KIND_IMM, 2);
    assert_eq!(bc::FN_IPSE_EVENT_ENQUEUE_6F107F80, 0x6f10_7f80);
    assert_eq!(
        bc::LEND_EVENT_CORE_SITES,
        [0x6f0f_3499, 0x6f0f_34a3, 0x6f0f_34ac]
    );
    assert_eq!(bc::LEND_EVENT_CORE_MGR_SLOT, bc::LEND_MANAGER_SLOT);
    assert_eq!(
        bc::lend_event_triple_6f0f3470(Some([0x1122, 0x3344])),
        [0x1122, 0x3344, 0]
    );
    assert_eq!(
        bc::lend_event_triple_6f0f3470(None),
        [0xffff_ffff, 0xffff_ffff, 0]
    );
    for anchor in [
        "0x6f0f3499: mov ecx, dword ptr [0x6fbc5fb0]",
        "0x6f0f34a3: push 2",
        "0x6f0f34ac: call 0x6f107f80",
        "[PASS] G5.b FUN_6f0f3470 22 条 ret 4、E8 唯一 0x6f0f337a、push 2→call 0x6f107f80([0x6fbc5fb0])",
    ] {
        assert!(st.contains(anchor), "ev6 static 缺 G5.b 锚：{anchor}");
    }

    // 3. 共用句柄层引用锚（引 R191 TIMER-EV4 ④，不复制句柄层）。
    assert_eq!(hp::POOL_VA, bc::HANDLE_TABLE_SINGLETON);
    assert_eq!(bc::HANDLE_TABLE_CTOR_6F02D4D0, 0x6f02_d4d0);
    assert_eq!(bc::HANDLE_TABLE_WRITE_SITE_6F02D620, 0x6f02_d620);
    assert_eq!(bc::HANDLE_TABLE_OWNER_SLOT_6FBE40A4, 0x6fbe_40a4);
    assert_eq!(bc::HANDLE_TABLE_DTOR_6F02E3C0, 0x6f02_e3c0);
}

/// C-B35（G6）：`'Ablr'`/`'Acrg'`/`'Babr'` 引擎侧 RTTI＋`IS_IN_CARGO` 与 13 宿主虚槽＋全 MPQ 521/534 扩扫带界。
#[test]
fn w6_c_b35_ability_engine_identities_and_full_mpq() {
    let st = ev6_static();
    let slk = ev6_slk();

    // 1. 正名 IS_IN_CARGO 与三件引擎侧 MSVC RTTI 锚机械核验。
    assert_eq!(bc::UNIT_FLAG_IS_IN_CARGO, bc::UNIT_FLAG_GATE_0X10);
    assert_eq!(bc::UNIT_FLAG_IS_IN_CARGO, 0x10);
    assert_eq!(bc::ABILITY_PARENT_TAG_ABIL, u32::from_be_bytes(*b"abil"));
    assert_eq!(bc::BUFF_PARENT_TAG_BAUR, u32::from_be_bytes(*b"BAUR"));

    for id in bc::BLIGHT_ABILITY_ENGINE_IDENTITIES {
        assert_eq!(
            id.key,
            u32::from_be_bytes(id.key_str.as_bytes().try_into().unwrap())
        );
        let line1 = format!(
            "  '{}' ({:#010x}): stub={:#010x} singleton={:#010x} parent={:#010x}({})",
            id.key_str, id.key, id.reg_stub_va, id.singleton_va, id.parent_tag, id.parent_tag_str
        );
        let line2 = format!(
            "    init@{:#010x}: mov dword ptr [{:#010x}], {:#010x} -> gen_vt={:#010x} RTTI={}",
            id.init_site_va,
            id.singleton_va,
            id.generator_vt_va,
            id.generator_vt_va,
            id.generator_rtti
        );
        let line3 = format!(
            "    inst_vt={:#010x} slot7={:#010x} RTTI={}",
            id.instance_vt_va, id.instance_slot7_va, id.instance_rtti
        );
        assert!(st.contains(&line1), "ev6 static 缺 G6 行1：{line1}");
        assert!(st.contains(&line2), "ev6 static 缺 G6 行2：{line2}");
        assert!(st.contains(&line3), "ev6 static 缺 G6 行3：{line3}");
    }

    // 2. 13 项宿主类虚槽 RTTI 机械解析对拍。
    let parsed_slots = parse_ev6_consumer_slots(&st);
    assert_eq!(parsed_slots.len(), 13, "消费类虚槽应恰 13 项");
    for (i, ((label, vt, slot, method, rtti), anchor)) in parsed_slots
        .iter()
        .zip(bc::CARGO_AND_BLIGHT_REGEN_HOST_SLOTS.iter())
        .enumerate()
    {
        assert_eq!(
            (label.as_str(), *vt, *slot, *method, rtti.as_str()),
            (
                anchor.label,
                anchor.vt_va,
                anchor.slot_idx,
                anchor.method_va,
                anchor.rtti
            ),
            "消费类虚槽第 {i} 项失配"
        );
    }

    // 3. 四 MPQ 全文本/表格语料扩扫（534 去重／521 解码／13 跳过）与 AbilityData.slk Y181 机械对拍。
    assert_eq!(
        bc::FULL_MPQ_TEXT_SCAN_DECODED + bc::FULL_MPQ_TEXT_SCAN_SKIPPED,
        bc::FULL_MPQ_TEXT_SCAN_TOTAL
    );
    let ext_total: usize = bc::FULL_MPQ_TEXT_SCAN_EXT_COUNTS.iter().map(|e| e.1).sum();
    let ext_decoded: usize = bc::FULL_MPQ_TEXT_SCAN_EXT_COUNTS.iter().map(|e| e.2).sum();
    assert_eq!(ext_total, bc::FULL_MPQ_TEXT_SCAN_TOTAL);
    assert_eq!(ext_decoded, bc::FULL_MPQ_TEXT_SCAN_DECODED);

    // 机械解析 'Babr': 4 档列表
    let babr_idx = slk
        .lines()
        .position(|l| l.trim() == "'Babr': 4 档")
        .expect("ev6 slk 缺 'Babr': 4 档");
    let slk_lines: Vec<&str> = slk.lines().collect();
    let parsed_babr_files: Vec<&str> = slk_lines[babr_idx + 1..babr_idx + 5]
        .iter()
        .map(|l| l.trim().split_once(" (").expect("档名 (mpq)").0)
        .collect();
    assert_eq!(
        parsed_babr_files.as_slice(),
        &bc::BABR_FULL_MPQ_HIT_FILES[..]
    );

    // 统计跳过件明细均为 EXPLODE_DELEGATED 且总数=13
    let skip_lines: Vec<&str> = slk
        .lines()
        .filter(|l| l.contains("EXPLODE_DELEGATED']"))
        .collect();
    assert_eq!(skip_lines.len(), bc::FULL_MPQ_TEXT_SCAN_SKIPPED);

    assert_eq!(bc::BABR_ABILITY_DATA_ROW, 181);
    assert_eq!(bc::BABR_ABILITY_DATA_ALIAS, "Aabr");
    assert_eq!(bc::BABR_ABILITY_DATA_CODE, "Aabr");
    assert_eq!(
        bc::BABR_ABILITY_DATA_COMMENTS,
        "Aura - Regeneration (Statue)"
    );
    assert_eq!(bc::BABR_ABILITY_DATA_SORT, "unit");
    assert_eq!(bc::BABR_ABILITY_DATA_BUFF_ID1, "Babr");
    assert_eq!(bc::ABLR_FULL_MPQ_EXACT_HITS, 0);
    assert_eq!(bc::ABLR_FULL_MPQ_CI_OTHER_HITS, 0);
    assert_eq!(bc::ACRG_FULL_MPQ_EXACT_HITS, 0);
    assert_eq!(bc::ACRG_FULL_MPQ_CI_OTHER_HITS, 3);

    for anchor in [
        "扫描界：四 MPQ listfile 去重后 534 件；解码 521 件；跳过 13 件",
        "按扩展名总数：{'.slk': 63, '.txt': 160, '.ini': 1, '.j': 5, '.ai': 219, '.fdf': 86}",
        "按扩展名解码：{'.slk': 63, '.txt': 160, '.ini': 0, '.j': 5, '.ai': 219, '.fdf': 74}",
        "'Ablr': 0 档",
        "'Acrg': 0 档",
        "'Ablr' ci-other: 0 档 -> []",
        "'Acrg' ci-other: 3 档 ->",
        "X1 (alias) = 'Aabr'",
        "X2 (code) = 'Aabr'",
        "X3 (comments) = 'Aura - Regeneration (Statue)'",
        "X8 (sort) = 'unit'",
        "X33 (BuffID1) = 'Babr'",
        "[PASS] S2 全部 .slk/.txt/.j/.ai 100% 解码零跳过",
        "[PASS] S4 Units\\AbilityData.slk Y181＝alias/code 'Aabr' ('Aura - Regeneration (Statue)') BuffID1='Babr'",
        "[PASS] S5 'Ablr' 全语料 521 档精确 0 命中且不区分大小写 0 命中（引擎内建类 CAbilityBlightRegen）",
        "[PASS] S6 'Acrg' 全语料 521 档精确 0 命中（异形仅 3 档 'ACrg' 火焰雨＝不同 4CC；引擎内建类 CAbilityCargo）",
    ] {
        assert!(slk.contains(anchor), "ev6 slk 摘要缺锚：{anchor}");
    }
}
