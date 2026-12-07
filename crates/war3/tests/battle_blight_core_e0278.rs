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
