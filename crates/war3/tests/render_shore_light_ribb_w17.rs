//! W17-W 世界渲染消费刀验收（E-0300 增补十三 A–G ＋ E-0235 增补·W16 事实㊶–㊸；w44⑯；纯消费零 REA job）。
//!
//! 证据锚：`evidence/summaries/e0300-w16-shore-ribb-static.txt`
//! （sha256 `785c1c1728066e337be48a1a2fe1dcb48464cce9e370df4c950c74311afb1d7b`，`PASS=123 / FAIL=0`）。
//!
//! 验收面：
//! 1. W16 摘要 sha256 与 `PASS=123 / FAIL=0` 完整性钉死；
//! 2. Q1 岸波条目链（`0x14` 槽扩容清零、模型名仅日志、默认模型 `0x6fb66e34`、`"stand"` 回调）、
//!    `FUN_6f7231a0` 12 例真字节对拍（含 `1.9992→2` / `1.5→1` / 越界 `-1`）、高度解码、
//!    `FUN_6f715110`/`6f12ef70` 毫秒步进与早退门、五类渲染树队列 `0→1→2→3(RIBB)→4→子节点`；
//! 3. Q2 `CGxuLight` 容器构造（`6f0cb500`/`6f0cb5a0`）、`FUN_6f0cc190` 4 项真字节对拍、
//!    `FUN_6f0cc650` 8 槽选灯（`key % 8191`、`1+d·B+d²·A`、`n=min(cap,k)` 强制补零至 8 槽、
//!    脏标记＋最近格键短路）与 `FUN_6f73a830` 块中心提交；
//! 4. Q3 `RIBB` 丝带配置（`19b0e0` 缺省宽 10.0、脏位 3）、逐帧（`19c520` 寿命复位/过期弹出/
//!    `emit=len*dt+acc` 与 `ceil(emit-1)+1` 余量回写）、发射（`19ae90`）、绘制（`19bc20` 无段早退、
//!    步长 `0x14`、u16 索引数 `2n+2`、alpha `<<24`）及场景入口 `0x6f1396d0` 与渲染树第 3 类 pass 联动；
//! 5. `GEOSET_UNSUPPORTED` 维持 8 项边界不变。

mod common;

use std::path::Path;

use common::sha256;
use war3::render::ribbon::{
    render_scene_ribbons, NodeMat3x4, RibbonConfig, RibbonDeviceOp, RibbonEmitter,
    RibbonMaterialLayer, FN_RIBB_CONFIGURE, FN_RIBB_CTOR_CLEAR, FN_RIBB_EMIT_CORNERS,
    FN_RIBB_FRAME_UPDATE, FN_RIBB_POP_OLD, FN_RIBB_RENDER, FN_RIBB_SCENE_LOOP,
    RIBB_DEFAULT_UV_RECT, RIBB_DEFAULT_WIDTH, RIBB_DIRTY_GEOM_COLOR, RIBB_DRAW_MODE_STRIP,
    RIBB_OBJECT_STRIDE, RIBB_SEGMENT_RING_STRIDE, RIBB_VERTEX_FORMAT_A, RIBB_VERTEX_FORMAT_B,
    RIBB_VERTEX_STRIDE,
};
use war3::render::scene_lights::{
    cell_hash_bucket, cell_key_trunc, submit_block_center_lights, AttenCoeffs, CgxuLight,
    CgxuLightArray, CgxuLightArrayHdr, LightCellSelector, SlotApply, BLOCK_LIGHT_REQ_COUNT,
    FN_CGXU_LIGHT_ARRAY_APPEND, FN_CGXU_LIGHT_ARRAY_CTOR_BASE, FN_CGXU_LIGHT_ARRAY_CTOR_DERIVED,
    FN_CGXU_LIGHT_SELECT, FN_TERRAIN_BLOCK_LIGHT_SUBMIT, LIGHT_CELL_HASH_MOD,
    LIGHT_SLOT_COUNT_E0235, TILE_SCALE_E0235, VFT_CGXU_LIGHT_ARRAY_BASE,
    VFT_CGXU_LIGHT_ARRAY_BASE_SLOT0, VFT_CGXU_LIGHT_ARRAY_DERIVED,
    VFT_CGXU_LIGHT_ARRAY_DERIVED_SLOT0, VFT_CGXU_LIGHT_NODE_SLOTS,
};
use war3::render::terrain_block_bounds::BlockSphere;
use war3::render::terrain_geoset::GEOSET_UNSUPPORTED;
use war3::render::terrain_water_geom::shore_sprite::{
    decode_shore_height, plan_shore_sprite_entry, sample_shore_grid, shore_grid_cell_axis,
    shore_steps_ms, sort_render_queue_by_dist_sq_desc, step_sprite_anim_tree,
    submit_shore_sprite_slots, submit_sprite_render_tree, tick_shore_sprite_slots,
    RenderPassObject, RenderQueueCategory, ShoreEntryContainer, ShoreSpriteSlot, SpriteAnimNode,
    SpriteEventEntry, SpriteRenderNode, DEFAULT_SPRITE_MODEL_GLOBAL_VA, FN_RENDER_PASS0_MAIN,
    FN_RENDER_PASS1_0X68, FN_RENDER_PASS2_0X04, FN_RENDER_PASS3_RIBB, FN_RENDER_PASS4_EVENT,
    FN_RENDER_QUEUE_PUSH, FN_SHORE_GRID_SAMPLE, FN_SHORE_STAND_CALLBACK, FN_SPRITE_RENDER_TREE,
    RENDER_PASS1_STRIDE, RENDER_PASS2_STRIDE, RENDER_PASS3_RIBB_STRIDE, RENDER_PASS4_EVENT_STRIDE,
    RENDER_QUEUE_ENTRY_STRIDE, SHORE_ENTRY_STRIDE, SPRITE_FLAG_RENDERABLE, STAND_SEQ_NAME,
};
use war3::render::terrain_water_table::ShoreWaveFlags;

const W16_SUMMARY_REL: &str = "../../evidence/summaries/e0300-w16-shore-ribb-static.txt";
const W16_SUMMARY_SHA256: &str = "785c1c1728066e337be48a1a2fe1dcb48464cce9e370df4c950c74311afb1d7b";

fn hex_sha256(bytes: &[u8]) -> String {
    sha256(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>()
}

// ── 1. W16 权威摘要完整性钉死 ──

#[test]
fn w16_summary_sha256_and_pass_count_pinned() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(W16_SUMMARY_REL);
    let raw = std::fs::read(&path).expect("应能读取 W16 摘要文件");
    // 兼容 Windows autocrlf/git-archive 检出：归一化为仓库 LF blob 字节后再核对登记哈希。
    let text = String::from_utf8(raw)
        .expect("W16 摘要应为有效 UTF-8")
        .replace("\r\n", "\n");
    assert_eq!(
        hex_sha256(text.as_bytes()),
        W16_SUMMARY_SHA256,
        "e0300-w16-shore-ribb-static.txt（LF）sha256 必须与登记值一致"
    );
    assert!(
        text.contains("SUMMARY: PASS=123 FAIL=0"),
        "W16 摘要应包含 SUMMARY: PASS=123 FAIL=0"
    );
    assert_eq!(
        GEOSET_UNSUPPORTED.len(),
        5,
        "W19-W 销案 3 项后 GEOSET_UNSUPPORTED 剩 5 项"
    );
}

// ── 2. Q1：FUN_6f7231a0 12 例真字节对拍＋高度解码＋条目链＋五类渲染队列 ──

#[test]
fn q1_grid_sample_12cases_and_height_decode() {
    assert_eq!(FN_SHORE_GRID_SAMPLE, 0x6f72_31a0);
    assert_eq!(SHORE_ENTRY_STRIDE, 0x14);
    assert_eq!(DEFAULT_SPRITE_MODEL_GLOBAL_VA, 0x6fb6_6e34);
    assert_eq!(FN_SHORE_STAND_CALLBACK, 0x6f74_3c40);
    assert_eq!(STAND_SEQ_NAME, "stand");

    // W16 探针 e0300_w16_shore_ribb_probe.py L186..199 同一 12 例真字节对拍表
    let vals: Vec<u32> = (0u32..12).map(|i| (i * 977 + 13) & 0x3_ffff).collect();
    let cases: [([f32; 2], i32); 12] = [
        ([-128.0, -128.0], 13),
        ([-100.0, -60.0], 3921),
        ([0.0, 0.0], 4898),
        ([64.0, 64.0], 9783),
        ([63.9, 63.9], 9783), // t = (63.9+128)/128 + 0.5 = 1.99921875 -> 2 (半值取偶定点)
        ([127.0, 127.0], 9783),
        ([128.0, 128.0], 9783),
        ([-200.0, 0.0], 3921),
        ([0.0, -200.0], 990),
        ([191.0, 191.0], 9783),
        ([-64.5, 32.5], 4898),
        ([1.5, 2.5], 4898),
    ];
    for ([x, y], want) in cases {
        let got = sample_shore_grid(x, y, -128.0, -128.0, 3, 2, &vals);
        assert_eq!(
            got, want,
            "FUN_6f7231a0 ({x}, {y}) 采样结果应与 W16 真字节一致"
        );
    }

    // 显式半值取偶边界：1.9992 -> 2、1.5 -> 1、负向/正向越界 -> -1
    let delta_19992 = (1.9992f32 - 0.5) * 128.0;
    assert_eq!(shore_grid_cell_axis(delta_19992), 2);
    assert_eq!(shore_grid_cell_axis(128.0), 1); // t = 1.5 -> 1
    assert_eq!(shore_grid_cell_axis(-172.0), 0); // t = -0.84375 -> -0 = 0（仍在界内）
    assert_eq!(
        sample_shore_grid(-350.0, 0.0, -128.0, -128.0, 3, 2, &vals),
        -1
    ); // t = -1.234375 -> cx = -1 (无符号 > 3)
    assert_eq!(
        sample_shore_grid(400.0, 0.0, -128.0, -128.0, 3, 2, &vals),
        -1
    );
    assert_eq!(
        sample_shore_grid(0.0, 300.0, -128.0, -128.0, 3, 2, &vals),
        -1
    );

    // 高度解码：0.25 * ((v >> 9) & 0x3FFF) - 2048.0 + water_h + extra_h + 0.1
    let v = (8192u32 << 9) | 0x15; // (v>>9)&0x3FFF = 8192 -> 0.25*8192 - 2048 = 0.0
    let h = decode_shore_height(v, 32.0, 4.5);
    assert_eq!(h, 32.0 + 4.5 + 0.1f32);
    assert_eq!(
        h.to_bits(),
        (0.25f32 * (((v >> 9) & 0x3fff) as f32) - 2048.0 + 32.0 + 4.5 + 0.1f32).to_bits()
    );
}

#[test]
fn q1_plan_tick_anim_gate_and_five_pass_render_queue() {
    assert_eq!(FN_SPRITE_RENDER_TREE, 0x6f13_9190);
    assert_eq!(FN_RENDER_PASS0_MAIN, 0x6f13_75c0);
    assert_eq!(FN_RENDER_PASS1_0X68, 0x6f13_7540);
    assert_eq!(FN_RENDER_PASS2_0X04, 0x6f13_74c0);
    assert_eq!(FN_RENDER_PASS3_RIBB, 0x6f13_7790);
    assert_eq!(FN_RENDER_PASS4_EVENT, 0x6f13_7460);
    assert_eq!(FN_RENDER_QUEUE_PUSH, 0x6f13_7af0);
    assert_eq!(
        (
            RENDER_PASS1_STRIDE,
            RENDER_PASS2_STRIDE,
            RENDER_PASS3_RIBB_STRIDE,
            RENDER_PASS4_EVENT_STRIDE,
            RENDER_QUEUE_ENTRY_STRIDE
        ),
        (0x68, 0x4, 0x164, 0x24, 0x18)
    );

    // 规划体：空名跳过；非空名仅作日志、实例走默认模型 + "stand" 回调
    let mut slot = ShoreSpriteSlot {
        slot_id: 7,
        container: ShoreEntryContainer::new(1, 2),
    };
    assert!(plan_shore_sprite_entry(&mut slot, "", 100, 0, 10.0, 1.0).is_none());
    // rec0 = 0x2000_0000 仅作合法解码输入
    let created = plan_shore_sprite_entry(
        &mut slot,
        "Doodads\\Terrain\\ShoreWave.mdl",
        101,
        0,
        12.0,
        1.25,
    )
    .expect("非空名应追加 0x14 条目");
    assert_eq!(created.model_path, "Doodads\\Terrain\\ShoreWave.mdl");
    assert_eq!(created.null_status_va, DEFAULT_SPRITE_MODEL_GLOBAL_VA);
    assert_eq!(created.anim_callback, FN_SHORE_STAND_CALLBACK);
    assert_eq!(created.replay_sequence, "stand");
    assert_eq!(slot.container.used, 1);

    // 动画树门序：先 6f77a360 早退 0 视为未完成（即使 bit4 置位也不触事件）
    let tree_anim = SpriteAnimNode {
        sprite_id: 101,
        model_id: 500,
        flags: SPRITE_FLAG_RENDERABLE,
        children: vec![(
            1,
            SpriteAnimNode {
                sprite_id: 102,
                model_id: 501,
                flags: 0,
                children: vec![],
                events: vec![],
            },
        )],
        events: vec![SpriteEventEntry {
            callback_id: 0xdead,
            callback_arg: 42,
            active: true,
        }],
    };
    let mut evs = Vec::new();
    let done_early = step_sprite_anim_tree(&tree_anim, 33, &mut |_, _| false, &mut evs);
    assert!(!done_early, "模型动画早退 0 必须视为未完成");
    assert!(evs.is_empty(), "早退时不得触发事件表");

    // 模型动画返回 true + bit4 置位 -> 递归可见子节点并触发事件
    let mut stepped_models = Vec::new();
    let done_ok = step_sprite_anim_tree(
        &tree_anim,
        33,
        &mut |mid, steps| {
            stepped_models.push((mid, steps));
            true
        },
        &mut evs,
    );
    assert!(done_ok);
    assert_eq!(stepped_models, vec![(500, 33), (501, 33)]);
    assert_eq!(evs.len(), 1);
    assert_eq!((evs[0].callback_id, evs[0].callback_arg), (0xdead, 42));

    // 逐帧体：trunc(dt*1000) 毫秒步 + 高度写 entry.z + 变换透传两未知标量
    assert_eq!(shore_steps_ms(0.0169), 16);
    let mut slots = vec![ShoreSpriteSlot {
        slot_id: 0,
        container: ShoreEntryContainer::new(1, 1),
    }];
    {
        let e = slots[0].container.append_slot();
        e.sprite_id = 101;
        e.x = 0.0;
        e.y = 0.0;
        e.z = 0.0;
        e.angle_rad = 1.5;
    }
    let vals: Vec<u32> = (0u32..12).map(|i| (i * 977 + 13) & 0x3_ffff).collect();
    let flags = ShoreWaveFlags {
        waves_enabled: true,
        cliff_shore_waves: true,
        rolling_shore_waves: false,
    };
    let cam_eye = [7.25, -3.5, 100.0];
    let cam_target = [0.0, 0.0, 0.0];
    let report = tick_shore_sprite_slots(
        flags,
        0.0169,
        -128.0,
        -128.0,
        3,
        2,
        &vals,
        10.0,
        2.0,
        cam_eye,
        cam_target,
        &mut slots,
        |_| Some(tree_anim.clone()),
        |_, _| true,
    );
    assert_eq!(report.steps_ms, 16);
    assert_eq!(report.incomplete_anim_count, 0);
    assert_eq!(report.out_of_bounds_samples, 0);
    assert_eq!(report.xform_writes.len(), 1);
    let expected_z = decode_shore_height(4898, 10.0, 2.0);
    assert_eq!(slots[0].container.active_entries()[0].z, expected_z);
    assert_eq!(report.xform_writes[0].angle_rad, 1.5);
    assert_eq!(report.xform_writes[0].cam_eye, cam_eye);
    assert_eq!(report.xform_writes[0].cam_target, cam_target);

    // 五类渲染树队列：0 -> 1(0x68) -> 2(0x4) -> 3(0x164 RIBB) -> 4(0x24) -> 子节点
    let render_root = SpriteRenderNode {
        sprite_id: 101,
        flags: SPRITE_FLAG_RENDERABLE,
        position: [10.0, 0.0, 0.0],
        pass1_items: vec![RenderPassObject {
            object_id: 201,
            position: [20.0, 0.0, 0.0],
        }],
        pass2_items: vec![RenderPassObject {
            object_id: 301,
            position: [30.0, 0.0, 0.0],
        }],
        pass3_ribbons: vec![RenderPassObject {
            object_id: 401,
            position: [40.0, 0.0, 0.0],
        }],
        pass4_events: vec![RenderPassObject {
            object_id: 501,
            position: [50.0, 0.0, 0.0],
        }],
        children: vec![SpriteRenderNode {
            sprite_id: 601,
            flags: 0, // bit4=0：仅 pass 0，不发 pass 1–4
            position: [5.0, 0.0, 0.0],
            pass1_items: vec![RenderPassObject {
                object_id: 999,
                position: [0.0; 3],
            }],
            pass2_items: vec![],
            pass3_ribbons: vec![],
            pass4_events: vec![],
            children: vec![],
        }],
    };
    let mut queue = submit_shore_sprite_slots(flags, &slots, [0.0, 0.0, 0.0], |_| {
        Some(render_root.clone())
    });
    let cats: Vec<(RenderQueueCategory, u32, f32)> = queue
        .iter()
        .map(|q| (q.category, q.object_id, q.dist_sq))
        .collect();
    assert_eq!(
        cats,
        vec![
            (RenderQueueCategory::Main, 101, 100.0),
            (RenderQueueCategory::Pass1Stride68, 201, 400.0),
            (RenderQueueCategory::Pass2Stride04, 301, 900.0),
            (RenderQueueCategory::Pass3Ribbon, 401, 1600.0),
            (RenderQueueCategory::Pass4Event, 501, 2500.0),
            (RenderQueueCategory::Main, 601, 25.0),
        ]
    );
    sort_render_queue_by_dist_sq_desc(&mut queue);
    assert_eq!(queue[0].object_id, 501);
    assert_eq!(queue.last().unwrap().object_id, 601);

    // 独立验证 bit4=0 的直调树跳过 pass 1–4
    let mut q_gated = Vec::new();
    submit_sprite_render_tree(&render_root.children[0], [0.0; 3], &mut q_gated);
    assert_eq!(q_gated.len(), 1);
    assert_eq!(q_gated[0].category, RenderQueueCategory::Main);
}

// ── 3. Q2：CGxuLight 容器 4 项真字节对拍＋8 槽选灯补零＋格缓存短路＋6f73a830 ──

#[test]
fn q2_cgxulight_array_and_8slot_selector() {
    assert_eq!(FN_CGXU_LIGHT_ARRAY_CTOR_BASE, 0x6f0c_b500);
    assert_eq!(FN_CGXU_LIGHT_ARRAY_CTOR_DERIVED, 0x6f0c_b5a0);
    assert_eq!(FN_CGXU_LIGHT_ARRAY_APPEND, 0x6f0c_c190);
    assert_eq!(FN_CGXU_LIGHT_SELECT, 0x6f0c_c650);
    assert_eq!(FN_TERRAIN_BLOCK_LIGHT_SUBMIT, 0x6f73_a830);
    assert_eq!(VFT_CGXU_LIGHT_ARRAY_BASE, 0x6f95_d4a4);
    assert_eq!(VFT_CGXU_LIGHT_ARRAY_BASE_SLOT0, 0x6f0c_bc00);
    assert_eq!(VFT_CGXU_LIGHT_ARRAY_DERIVED, 0x6f95_d4ac);
    assert_eq!(VFT_CGXU_LIGHT_ARRAY_DERIVED_SLOT0, 0x6f0c_bc60);
    assert_eq!(
        VFT_CGXU_LIGHT_NODE_SLOTS,
        [0x6f0c_cb00, 0x6f0c_cb40, 0x6f0c_bd20, 0x6f0c_c080]
    );
    assert_eq!(LIGHT_CELL_HASH_MOD, 8191);
    assert_eq!(BLOCK_LIGHT_REQ_COUNT, 8);

    // 基构造 / 派生构造（种 1 零槽）
    let base = CgxuLightArray::new_base(CgxuLightArrayHdr { cap: 8, grow: 4 });
    assert_eq!(
        (base.vfptr, base.cap, base.grow, base.used),
        (0x6f95_d4a4, 8, 4, 0)
    );
    let derived = CgxuLightArray::new_derived(CgxuLightArrayHdr { cap: 8, grow: 4 });
    assert_eq!(
        (
            derived.vfptr,
            derived.cap,
            derived.grow,
            derived.used,
            derived.data[0]
        ),
        (0x6f95_d4ac, 8, 4, 1, 0)
    );

    // W16 真字节 4 项对拍：FUN_6f0cc190
    let mut arr = CgxuLightArray::new_base(CgxuLightArrayHdr { cap: 8, grow: 0 });
    arr.data[0] = 0xAAAA;
    arr.data[1] = 0xBBBB;
    arr.used = 2;
    assert!(arr.append_fill(Some(0x1122_3344), 3));
    assert_eq!(arr.used, 5);
    assert_eq!(
        arr.data,
        vec![
            0xAAAA,
            0xBBBB,
            0x1122_3344,
            0x1122_3344,
            0x1122_3344,
            0,
            0,
            0
        ]
    );
    // n=0 短路返回 true 且不动 used
    arr.used = 2;
    assert!(arr.append_fill(Some(0x1122_3344), 0));
    assert_eq!(arr.used, 2);

    // 扩容粒度 max(grow, deficit)
    let mut growing = CgxuLightArray::new_base(CgxuLightArrayHdr { cap: 2, grow: 5 });
    assert!(growing.append_fill(Some(0x77), 3));
    assert_eq!((growing.cap, growing.used), (7, 3));
    assert_eq!(growing.active_slots(), &[0x77, 0x77, 0x77]);

    // 8 槽选灯器：格键哈希 % 8191、衰减排序、n=min(cap,k)、强制补零至 8 槽、脏标记短路
    let k = cell_key_trunc([1280.0, 2304.0], 0.0, TILE_SCALE_E0235);
    assert_eq!(k, (2u32 << 16) | 1u32);
    assert_eq!(cell_hash_bucket(k), k % 8191);

    let mut lights = vec![
        CgxuLight {
            enabled: true,
            atten_gate: true,
            pos: [1280.0, 2304.0, 100.0], // r=0 -> score = 50/1 + 0 = 50
            unk_5: 0,
            unk_6: 0,
            base: 0.0,
            intensity: 50.0,
            weight: 0.0,
        },
        CgxuLight {
            enabled: true,
            atten_gate: true,
            pos: [1280.0, 2304.0, 100.0], // r=0 -> score = 120/1 + 5 = 125 (最高)
            unk_5: 0,
            unk_6: 0,
            base: 5.0,
            intensity: 120.0,
            weight: 0.0,
        },
        CgxuLight {
            enabled: true,
            atten_gate: true,
            pos: [0.0, 0.0, 1.0], // 点光原位 (0,0,1) 特判跳过（E-0304 ㉓）
            unk_5: 0,
            unk_6: 0,
            base: 999.0,
            intensity: 999.0,
            weight: 0.0,
        },
        CgxuLight {
            enabled: true,
            atten_gate: true,
            pos: [1290.0, 2304.0, 100.0], // r=10 -> 100/(100*0.1 + 10*0.5 + 1) = 100/16 = 6.25
            unk_5: 0,
            unk_6: 0,
            base: 1.0,
            intensity: 100.0,
            weight: 0.0,
        },
        CgxuLight {
            enabled: false,
            atten_gate: false,
            pos: [1280.0, 2304.0, 100.0], // 禁用跳过
            unk_5: 0,
            unk_6: 0,
            base: 1000.0,
            intensity: 1000.0,
            weight: 0.0,
        },
    ];
    let coeffs = AttenCoeffs { a: 0.1, b: 0.5 };
    // max_lights = 3 => cap=min(req=8, 3)=3，候选入堆 k=3（0/1/3）=> n=min(cap,k)=3，并强制补零至 8 槽
    let mut selector = LightCellSelector::new(0.0, TILE_SCALE_E0235, 3);
    let sphere = BlockSphere {
        center: [1280.0, 2304.0, 100.0],
        radius: 362.0,
    };
    let r1 = submit_block_center_lights(&mut selector, sphere, &mut lights, coeffs);
    assert!(!r1.short_circuited);
    assert!(!r1.cell_cache_hit);
    assert_eq!(r1.key, k);
    assert_eq!(r1.bucket, k % 8191);
    assert_eq!(r1.selected_indices, vec![1, 0, 3]);
    assert_eq!(r1.upload_actions.len(), LIGHT_SLOT_COUNT_E0235);
    assert_eq!(
        r1.upload_actions[0],
        SlotApply::SetLight { slot: 0, light: 1 }
    );
    assert_eq!(
        r1.upload_actions[1],
        SlotApply::SetLight { slot: 1, light: 0 }
    );
    assert_eq!(
        r1.upload_actions[2],
        SlotApply::SetLight { slot: 2, light: 3 }
    );
    for s in 3..8 {
        assert_eq!(r1.upload_actions[s], SlotApply::Disable { slot: s });
    }

    // 未标脏 + 同格重复查询 => 命中短路，不重复上传
    let r2 = submit_block_center_lights(&mut selector, sphere, &mut lights, coeffs);
    assert!(r2.short_circuited);
    assert!(r2.upload_actions.is_empty());

    // 标脏（未换帧）+ 同格查询 => 不短路但命中格缓存复用选中结果，再发 8 槽
    selector.mark_dirty();
    let r3 = submit_block_center_lights(&mut selector, sphere, &mut lights, coeffs);
    assert!(!r3.short_circuited);
    assert!(r3.cell_cache_hit);
    assert_eq!(r3.upload_actions.len(), 8);

    // 换格查询 => 不短路、缓存未命中、重算并补零至 8 槽
    let sphere2 = BlockSphere {
        center: [2560.0, 2304.0, 100.0],
        radius: 362.0,
    };
    let r4 = submit_block_center_lights(&mut selector, sphere2, &mut lights, coeffs);
    assert!(!r4.short_circuited);
    assert!(!r4.cell_cache_hit);
    assert_ne!(r4.key, r1.key);
    assert_eq!(r4.upload_actions.len(), 8);
}

// ── 4. Q3：RIBB 丝带配置/寿命复位/余量累加/四角发射/strip 2n+2 绘制与第 3 类 pass ──

#[test]
fn q3_ribb_configure_update_emit_draw_and_scene_pass() {
    assert_eq!(FN_RIBB_CTOR_CLEAR, 0x6f19_a750);
    assert_eq!(FN_RIBB_CONFIGURE, 0x6f19_b0e0);
    assert_eq!(FN_RIBB_FRAME_UPDATE, 0x6f19_c520);
    assert_eq!(FN_RIBB_POP_OLD, 0x6f19_ad00);
    assert_eq!(FN_RIBB_EMIT_CORNERS, 0x6f19_ae90);
    assert_eq!(FN_RIBB_RENDER, 0x6f19_bc20);
    assert_eq!(FN_RIBB_SCENE_LOOP, 0x6f13_96d0);
    assert_eq!(RIBB_OBJECT_STRIDE, 0x164);
    assert_eq!(RIBB_VERTEX_STRIDE, 0x14);
    assert_eq!(RIBB_SEGMENT_RING_STRIDE, 0x18);
    assert_eq!(RIBB_DEFAULT_WIDTH.to_bits(), 0x4120_0000);
    assert_eq!(RIBB_DIRTY_GEOM_COLOR, 3);
    assert_eq!((RIBB_VERTEX_FORMAT_A, RIBB_VERTEX_FORMAT_B), (0, 3));
    assert_eq!(RIBB_DRAW_MODE_STRIP, 4);

    let mut emitter = RibbonEmitter::new_cleared();
    emitter.configure(&RibbonConfig {
        emission_rate: 10.0,
        lifespan: 0.5,
        color_bgra: 0xab12_3456,
        uv_rect: RIBB_DEFAULT_UV_RECT,
        rows: 2,
        cols: 2,
        texture_slot: 0,
        heights: None,
        gravity: 0.0,
        materials: vec![RibbonMaterialLayer {
            cgx_mat: [1, 2, 3, 4, 5, 6],
            texture_id: 7,
            unshaded: false,
        }],
    });
    assert_eq!(emitter.inv_lifespan, 2.0); // 1 / 0.5
    assert_eq!(emitter.height_above, 10.0);
    assert_eq!(emitter.height_below, 10.0);
    assert_eq!(emitter.flags, 3);
    assert!(emitter.build_draw_batch().is_none(), "无边必须早退 None");

    // 第 1 帧：dt = 0.04s -> emit = 10 * 0.04 + 0 = 0.4 < 1.0 -> 不发射，余量回写 0.4
    let m1 = NodeMat3x4::from_translation([1.0, 0.0, 0.0]);
    let u1 = emitter.update_with_matrix(40, &m1);
    assert!(!u1.reset);
    assert_eq!(u1.emitted, 0);
    assert!((u1.emit_acc - 0.4).abs() < 1e-6);
    assert!(emitter.build_draw_batch().is_none());

    // 第 2 帧：dt = 0.09s (now=130ms) -> emit = 10 * 0.09 + 0.4 = 1.3 >= 1.0
    // -> floor(1.3 - 1.0) + 1 = 1 边，小数余量回写 0.3
    let m2 = NodeMat3x4::from_translation([4.0, 0.0, 0.0]);
    let u2 = emitter.update_with_matrix(130, &m2);
    assert!(!u2.reset);
    assert_eq!(u2.emitted, 1);
    assert_eq!(u2.active_segments, 1);
    assert!((u2.emit_acc - 0.3).abs() < 1e-5);
    let hframe = emitter.last_hermite.expect("发射后应记录 Hermite 控制帧");
    assert_eq!(hframe.p1_below, [4.0, -10.0, 0.0]);
    assert_eq!(hframe.p1_above, [4.0, 10.0, 0.0]);

    // 绘制批：n=1 -> 顶点与 u16 索引数均为 2n + 2 = 4，步长 0x14，alpha = 0xab << 24
    let batch = emitter.build_draw_batch().expect("有边应返回绘制批");
    assert_eq!(batch.segment_count, 1);
    assert_eq!(batch.material_layer_count, 1);
    assert_eq!(batch.vertex_stride, 0x14);
    assert_eq!(batch.vertices.len(), 2 + 2);
    assert_eq!(batch.indices, vec![0, 1, 2, 3]);
    assert_eq!(batch.color_bgra, 0xab12_3456);
    assert_eq!(batch.alpha_byte, 0xab);
    assert_eq!(batch.alpha_shifted, 0xab00_0000);
    assert_eq!(
        batch.ops[0],
        RibbonDeviceOp::SetVertexFormat {
            format_a: 0,
            format_b: 3
        }
    );
    assert_eq!(
        batch.ops[1],
        RibbonDeviceOp::BeginBatch {
            vertex_count: 4,
            vertex_stride: 0x14,
            color_base_bgra: 0xab12_3456
        }
    );
    assert_eq!(
        batch.ops[2],
        RibbonDeviceOp::BindIndexRing {
            index_count: 4,
            mode: 4
        }
    );
    assert_eq!(batch.ops.last(), Some(&RibbonDeviceOp::EndBatch));

    // 场景入口 0x6f1396d0 与渲染树第 3 类 pass 联动
    let empty_emitter = RibbonEmitter::new_cleared();
    let scene_batches = render_scene_ribbons(&[empty_emitter, emitter.clone()]);
    assert_eq!(scene_batches.len(), 1);
    assert_eq!(scene_batches[0].0, 1);
    assert_eq!(scene_batches[0].1.indices.len(), 4);

    // 寿命到期环复位：dt = 0.6s >= lifespan(0.5s) -> reset = true
    let mut emitter_reset = emitter.clone();
    emitter_reset.set_visible(false);
    let m_reset = NodeMat3x4::from_translation([20.0, 5.0, 0.0]);
    let u_reset = emitter_reset.update_with_matrix(730, &m_reset);
    assert!(u_reset.reset);
    assert_eq!(u_reset.active_segments, 0);
    assert_eq!((emitter_reset.head, emitter_reset.tail), (0, 0));
    assert_eq!(emitter_reset.cur_pos, [20.0, 5.0, 0.0]);
    assert_eq!(emitter_reset.emit_acc, 0.0);
    assert!(emitter_reset.build_draw_batch().is_none());

    // 过期边弹出（dt < lifespan，但旧边 age >= lifespan - dt）
    let mut emitter_pop = emitter;
    emitter_pop.set_visible(false);
    let u_mid = emitter_pop.update(430); // dt = 0.3s -> age < 0.5
    assert!(!u_mid.reset);
    assert_eq!(u_mid.popped, 0);
    assert_eq!(u_mid.active_segments, 1);
    let u_exp = emitter_pop.update(730); // dt = 0.3s -> age >= 0.5 - 0.3 -> 弹出
    assert!(!u_exp.reset);
    assert_eq!(u_exp.popped, 1);
    assert_eq!(u_exp.active_segments, 0);
}
