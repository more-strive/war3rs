//! E-0313 E4（天气）、E5（图像/贴花）与 E6（漂浮文字）真字节对拍子套件。

use war3::world_runtime::fx_env::image_splat::{
    ImageRecord, ImageSplatManager, UberSplatDataRow, IMG_FLAG_RENDER_ALWAYS,
    IMG_FLAG_UBERSPLAT_LINK,
};
use war3::world_runtime::fx_env::texttag::{TextTagPool, TEXTTAG_POOL_CAPACITY, TT_FLAG_DESTROYED};
use war3::world_runtime::fx_env::weather::{WeatherManager, WARNING_BAD_WEATHER_EFFECT};
use war3::world_runtime::fx_env::{bswap_u32, cvttss2si_i32, pack_argb_bytes};

fn fourcc_be(cc: &[u8; 4]) -> u32 {
    u32::from_be_bytes(*cc)
}

/// 探针 C1/C2 用的合成 effectId（JASS 整数 `0x526C6169` = `"Rlai"`；真档
/// `TerrainArt\Weather.slk` 21 行中**无此 id**，未登记 id 不设门原样入记录）。
const PROBE_RLAI: u32 = 0x526C_6169;

#[test]
fn e4_weather_grid_clamp_enable_sound_remove_reuse() {
    let mut wm = WeatherManager::new([-2048.0, -1024.0, 4096.0, 3072.0]);
    // rect = None → 返 None 且不惰建管理器
    assert_eq!(wm.add_weather_effect(None, PROBE_RLAI), None);
    assert!(!wm.initialized);

    // 首次有效调用惰建 13×9=117 格网；首条句柄 0；0x526C6169 翻转 0x69616c52
    let h0 = wm
        .add_weather_effect(Some([0.0, 0.0, 1024.0, 512.0]), PROBE_RLAI)
        .unwrap();
    assert!(wm.initialized);
    assert_eq!((wm.cols, wm.rows, wm.cells.len()), (13, 9, 117));
    assert_eq!(h0, 0);
    let r0 = wm.get(h0).unwrap();
    assert_eq!(r0.effect_id_mem, 0x6961_6C52);
    assert_eq!(r0.effect_id_mem, bswap_u32(0x526C_6169));
    assert_eq!(r0.cell_indices, vec![38, 39, 47, 48, 56, 57]);
    assert!(!r0.enabled);

    // 越界 rect → 钳到地图界覆盖全 117 格
    let h1 = wm
        .add_weather_effect(
            Some([-99999.0, -99999.0, 99999.0, 99999.0]),
            fourcc_be(b"RAhr"),
        )
        .unwrap();
    assert_eq!(h1, 1);
    assert_eq!(wm.get(h1).unwrap().cell_indices.len(), 117);
    assert_eq!(wm.get(h1).unwrap().rect, [-2048.0, -1024.0, 4096.0, 3072.0]);

    // 退化 rect（x1>x2 且 y1>y2 且跨格界，钳制不改序）→ 0 格，记录与句柄照建（探针 C1：[1024,512,0,0]）
    let h2 = wm
        .add_weather_effect(Some([1024.0, 512.0, 0.0, 0.0]), PROBE_RLAI)
        .unwrap();
    assert_eq!(h2, 2);
    assert!(wm.get(h2).unwrap().cell_indices.is_empty());
    assert_eq!(wm.get(h2).unwrap().rect, [1024.0, 512.0, 0.0, 0.0]);

    // 小数 rect（记录保留原值，格下标 cvttss2si 截断）
    let h3 = wm
        .add_weather_effect(Some([10.5, 20.25, 1024.9, 512.1]), PROBE_RLAI)
        .unwrap();
    assert_eq!(wm.get(h3).unwrap().rect, [10.5, 20.25, 1024.9, 512.1]);
    assert_eq!(
        wm.get(h3).unwrap().cell_indices,
        vec![38, 39, 47, 48, 56, 57]
    );

    // 跨格线窄 rect (511.9, 511.9, 512, 512) → 2×2=4 格
    let h4 = wm
        .add_weather_effect(Some([511.9, 511.9, 512.0, 512.0]), PROBE_RLAI)
        .unwrap();
    assert_eq!(wm.get(h4).unwrap().cell_indices.len(), 4);

    // 地图右上角单点 rect → 末格 116
    let h5 = wm
        .add_weather_effect(Some([4096.0, 3072.0, 4096.0, 3072.0]), fourcc_be(b"XXXX"))
        .unwrap();
    assert_eq!(wm.get(h5).unwrap().cell_indices, vec![116]);

    // C2 Enable：同旗去重、总开关=0/1 音区回调、音名 "-" 不回调、未知句柄警告
    wm.table.set_ambient_sound(0x6961_6C52, "RainAmbient");
    wm.table
        .set_ambient_sound(bswap_u32(fourcc_be(b"RAhr")), "-");
    wm.master_switch = false;
    assert!(wm.enable_weather_effect(h0, true));
    assert_eq!(wm.proto_enable_log.len(), 6);
    assert_eq!(wm.sound_events.len(), 1);
    let ev0 = &wm.sound_events[0];
    assert_eq!(ev0.sound_name, "RainAmbient");
    assert!(!ev0.effective_flag);
    assert_eq!(
        (ev0.center_x, ev0.center_y, ev0.width, ev0.height),
        (512.0, 256.0, 1024.0, 512.0)
    );

    // 重复 Enable(h0, true) 去重零触碰
    let n_log = wm.proto_enable_log.len();
    assert!(wm.enable_weather_effect(h0, true));
    assert_eq!(wm.proto_enable_log.len(), n_log);
    assert_eq!(wm.sound_events.len(), 1);

    // 切 false 再开总开关=1 切 true → effective_flag = true
    assert!(wm.enable_weather_effect(h0, false));
    wm.master_switch = true;
    assert!(wm.enable_weather_effect(h0, true));
    assert!(wm.sound_events.last().unwrap().effective_flag);

    // AmbientSound="-" 不发回调
    let n_snd = wm.sound_events.len();
    assert!(wm.enable_weather_effect(h1, true));
    assert_eq!(wm.sound_events.len(), n_snd);

    // 未知句柄 → 本地化警告串
    assert!(!wm.enable_weather_effect(77, true));
    assert_eq!(
        wm.warnings.last().map(String::as_str),
        Some(format!("{WARNING_BAD_WEATHER_EFFECT}: 77").as_str())
    );

    // Remove 退化条 h2（末条 h5 搬至槽 2）：序 [0, 1, 5, 3, 4]
    wm.proto_release_log.clear();
    assert!(wm.remove_weather_effect(h2));
    assert!(wm.proto_release_log.is_empty());
    // 再删首条 h0（末条 h4 搬至槽 0）：序 [4, 1, 5, 3]
    assert!(wm.remove_weather_effect(h0));
    let order: Vec<u32> = wm.records.iter().map(|r| r.handle).collect();
    assert_eq!(order, vec![4, 1, 5, 3]);
    assert_eq!(wm.proto_release_log.len(), 6);

    // 删除已删句柄 → 警告串
    assert!(!wm.remove_weather_effect(0));
    assert_eq!(
        wm.warnings.last().map(String::as_str),
        Some(format!("{WARNING_BAD_WEATHER_EFFECT}: 0").as_str())
    );

    // 最小未用非负整数复用：删 0、2 后依次复用 0、2
    let r_a = wm
        .add_weather_effect(Some([0.0, 0.0, 10.0, 10.0]), PROBE_RLAI)
        .unwrap();
    let r_b = wm
        .add_weather_effect(Some([0.0, 0.0, 10.0, 10.0]), PROBE_RLAI)
        .unwrap();
    assert_eq!((r_a, r_b), (0, 2));
}

#[test]
fn e5_image_and_ubersplat_pools_and_u5_policy() {
    // 细分公式 512/128/100 → 6/3/2；Shadows 前缀
    assert_eq!(ImageRecord::calc_subdiv(512.0), 6);
    assert_eq!(ImageRecord::calc_subdiv(128.0), 3);
    assert_eq!(ImageRecord::calc_subdiv(100.0), 2);
    assert_eq!(
        ImageRecord::resolve_texture_path("bad", 0),
        "ReplaceableTextures\\Shadows\\bad"
    );
    assert_eq!(
        ImageRecord::resolve_texture_path("ReplaceableTextures\\Splats\\Force01", 2),
        "ReplaceableTextures\\Splats\\Force01"
    );

    let mut mgr = ImageSplatManager::new();
    mgr.fail_textures.insert("bad".to_string());

    let h0 = mgr.create_image(
        "ReplaceableTextures\\Splats\\Force01",
        256.0,
        256.0,
        99.0,
        10.0,
        20.0,
        30.0,
        1.0,
        2.0,
        3.0,
        2,
    );
    let h1 = mgr.create_image(
        "ReplaceableTextures\\Splats\\Force01",
        512.0,
        128.0,
        1.0,
        -5.0,
        6.0,
        0.0,
        1.0,
        2.0,
        3.0,
        2,
    );
    let h2_fail = mgr.create_image("bad", 64.0, 64.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0);
    // 失败槽 2 被立即复用，且 type 4 装载旗 = 2
    let h3 = mgr.create_image(
        "ReplaceableTextures\\Splats\\Force01",
        100.0,
        100.0,
        0.0,
        0.0,
        0.0,
        0.0,
        0.0,
        0.0,
        0.0,
        4,
    );
    assert_eq!((h0, h1, h2_fail, h3), (0, 1, -1, 2));
    assert_eq!(mgr.image(h1).unwrap().subdiv_xy, [6, 3]);
    assert_eq!(mgr.image(h3).unwrap().subdiv_xy, [2, 2]);
    assert_eq!(mgr.image(h3).unwrap().flags, 0x0B);
    assert_eq!(
        mgr.tex_load_log[1],
        ("ReplaceableTextures\\Splats\\Force01".into(), 1)
    );
    assert_eq!(
        mgr.tex_load_log[2],
        ("ReplaceableTextures\\Shadows\\bad".into(), 1)
    );
    assert_eq!(
        mgr.tex_load_log[3],
        ("ReplaceableTextures\\Splats\\Force01".into(), 2)
    );

    // DestroyImage: 0xb → 0xa，线性复用首个未占槽 1，满池追加 3
    mgr.destroy_image(h1);
    assert_eq!(mgr.image(h1).unwrap().flags, 0x0A);
    assert!(mgr.image(h1).unwrap().texture_path.is_none());
    assert_eq!(mgr.tex_release_count, 1);
    let h4 = mgr.create_image("shad", 256.0, 256.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0);
    let h5 = mgr.create_image("img", 64.0, 64.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 2);
    assert_eq!((h4, h5), (1, 3));

    // D1 setters 逐位序列
    mgr.set_image_position(h0, 11.0, 22.0, 33.0);
    assert_eq!(mgr.image(h0).unwrap().pos, [11.0, 22.0, 33.0]);
    assert_eq!(mgr.image(h0).unwrap().flags, 0x0B);
    mgr.set_image_constant_height(h0, true, 500.0);
    assert_eq!(mgr.image(h0).unwrap().flags, 0x1B);
    mgr.set_image_constant_height(h0, false, 501.0);
    assert_eq!(mgr.image(h0).unwrap().flags, 0x0B);
    mgr.set_image_color(h0, 0x1AA, 0x2BB, 0x3CC, 0x4DD);
    assert_eq!(mgr.image(h0).unwrap().color, 0xDDAA_BBCC);
    mgr.set_image_render(h0, true);
    assert_eq!(mgr.image(h0).unwrap().flags, 0x2B);
    mgr.set_image_render_always(h0, true);
    assert_eq!(mgr.image(h0).unwrap().flags, 0x6B);
    mgr.set_image_type(h0, 7);
    assert_eq!(mgr.image(h0).unwrap().image_type, 7);
    mgr.show_image(h0, false);
    assert_eq!(mgr.image(h0).unwrap().flags, 0x69);
    mgr.show_image(h0, true);
    assert_eq!(mgr.image(h0).unwrap().flags, 0x6B);

    // SetImageAboveWater: D1 真字节 4 组位型 + U-5 默认安全入口（bit10=0）
    let mut log = Vec::new();
    for slot3 in [false, true] {
        for flag in [false, true] {
            mgr.set_image_above_water_raw(h0, flag, slot3);
            log.push(mgr.image(h0).unwrap().flags);
        }
    }
    assert_eq!(log, vec![0x06B, 0x26B, 0x46B, 0x66B]);
    mgr.set_image_above_water(h0, true);
    assert_eq!(mgr.image(h0).unwrap().flags, 0x26B);

    // U-5 安全口径：-1 与越界句柄 40 静默忽略，零越界写
    let snap = mgr.image(h0).unwrap().clone();
    mgr.set_image_type(-1, 99);
    mgr.set_image_type(40, 123);
    assert_eq!(mgr.image(h0).unwrap(), &snap);
    assert_eq!(mgr.images.len(), 4);

    // ===== D2 Ubersplat =====
    let ticks = |v: f32| cvttss2si_i32(v * 256.0);
    mgr.ubersplat_table.insert_row(UberSplatDataRow {
        name: "TEST".into(),
        comment: String::new(),
        dir: "Textures".into(),
        file: "SPLAT.blp".into(),
        texture_path: "Textures\\SPLAT.blp".into(),
        scale: 3.0,
        birth_time: 0.5,
        pause_time: 60.0,
        decay: 2.25,
        blend_mode: 0,
        start_color: 0,
        middle_color: 0,
        end_color: 0,
        sound: String::new(),
    });
    mgr.ubersplat_table.insert_row(UberSplatDataRow {
        name: "FAIL".into(),
        comment: String::new(),
        dir: "Textures".into(),
        file: "bad".into(),
        texture_path: "bad".into(),
        scale: 2.0,
        birth_time: 0.5,
        pause_time: 1.0,
        decay: 1.0,
        blend_mode: 0,
        start_color: 0,
        middle_color: 0,
        end_color: 0,
        sound: String::new(),
    });

    let c0 = pack_argb_bytes(10, 20, 30, 40);
    let u0 = mgr.create_ubersplat(-7.25, 8.5, "TEST", 10, 20, 30, 40, false, false);
    let u1 = mgr.create_ubersplat(0.0, 0.0, "TEST", 10, 20, 30, 40, true, false);
    let u2 = mgr.create_ubersplat(0.0, 0.0, "TEST", 10, 20, 30, 40, false, true);
    let u3 = mgr.create_ubersplat(0.0, 0.0, "TEST", 10, 20, 30, 40, true, true);
    assert_eq!((u0, u1, u2, u3), (0, 1, 2, 3));
    let r0 = mgr.ubersplat(u0).unwrap();
    assert_eq!(r0.total_ticks, ticks(0.5) + ticks(60.0) + ticks(2.25));
    assert_eq!(
        (r0.start_color, r0.current_color, r0.end_color),
        (c0, c0, c0)
    );
    assert_eq!((r0.paused_flag_48, r0.phase_4c), (false, 0));
    // 内建图像槽参数：type=4, size=(6,6), origin=(3,3), pos=(-7.25,8.5,0)
    let img_u0 = mgr.image(r0.image_slot).unwrap();
    assert_eq!(img_u0.image_type, 4);
    assert_eq!(img_u0.size_xy, [6.0, 6.0]);
    assert_eq!(img_u0.origin_xy, [3.0, 3.0]);
    assert_eq!(img_u0.pos, [-7.25, 8.5, 0.0]);
    // 标志组合
    assert_eq!(
        (
            mgr.ubersplat(u1).unwrap().paused_flag_48,
            mgr.ubersplat(u1).unwrap().phase_4c
        ),
        (true, 0)
    );
    assert_eq!(
        (
            mgr.ubersplat(u2).unwrap().paused_flag_48,
            mgr.ubersplat(u2).unwrap().phase_4c
        ),
        (false, 1)
    );
    assert_eq!(
        (
            mgr.ubersplat(u3).unwrap().paused_flag_48,
            mgr.ubersplat(u3).unwrap().phase_4c
        ),
        (true, 1)
    );
    assert_eq!(mgr.ubersplat(u3).unwrap().total_ticks, ticks(2.25));

    // 纹理失败：贴花槽 4 立即回收，下次创建仍得 4；未知名返 -1
    assert_eq!(
        mgr.create_ubersplat(0.0, 0.0, "FAIL", 1, 1, 1, 1, false, false),
        -1
    );
    assert_eq!(
        mgr.create_ubersplat(0.0, 0.0, "NOPE", 1, 1, 1, 1, false, false),
        -1
    );
    let u4 = mgr.create_ubersplat(0.0, 0.0, "TEST", 1, 2, 3, 4, false, false);
    assert_eq!(u4, 4);

    // 无固定上限连建到 135 + 双销别名怪癖
    let mut last = u4;
    while last < 135 {
        last = mgr.create_ubersplat(0.0, 0.0, "TEST", 1, 2, 3, 4, false, false);
    }
    assert_eq!(last, 135);
    mgr.destroy_ubersplat(135);
    mgr.destroy_ubersplat(135);
    let alias_a = mgr.create_ubersplat(0.0, 0.0, "TEST", 1, 2, 3, 4, false, false);
    let alias_b = mgr.create_ubersplat(0.0, 0.0, "TEST", 1, 2, 3, 4, false, false);
    assert_eq!((alias_a, alias_b), (135, 135));

    // SetUbersplatRender 置图像位 2 (0x4)
    let img_slot = mgr.ubersplat(u0).unwrap().image_slot;
    mgr.set_ubersplat_render(u0, true);
    assert_ne!(
        mgr.image(img_slot).unwrap().flags & IMG_FLAG_UBERSPLAT_LINK,
        0
    );

    // ResetUbersplat 三相位
    mgr.ubersplat_mut(u0).unwrap().phase_4c = 0;
    mgr.ubersplat_mut(u0).unwrap().phase_start_tick = 999;
    mgr.reset_ubersplat(u0);
    assert_eq!(mgr.ubersplat(u0).unwrap().phase_start_tick, 0);
    mgr.ubersplat_mut(u0).unwrap().phase_4c = 1;
    mgr.reset_ubersplat(u0);
    assert_eq!(mgr.ubersplat(u0).unwrap().phase_start_tick, ticks(0.5));
    mgr.ubersplat_mut(u0).unwrap().phase_4c = 2;
    mgr.reset_ubersplat(u0);
    assert_eq!(
        mgr.ubersplat(u0).unwrap().phase_start_tick,
        ticks(0.5) + ticks(60.0)
    );

    // FinishUbersplat（D2 精确向量：rc48=[0,2], rec4=15488, delta2=[200;4], +0x34=pack(C)）
    {
        let rec = mgr.ubersplat_mut(u0).unwrap();
        rec.start_color = c0;
        rec.current_color = pack_argb_bytes(110, 120, 130, 140);
        rec.end_color = pack_argb_bytes(210, 220, 230, 240);
        rec.birth_ticks = 128;
        rec.paused_ticks = 15360;
        rec.paused_flag_48 = false;
        rec.phase_4c = 0;
        rec.phase_start_tick = 0;
        rec.delta1_argb = [0; 4];
    }
    mgr.finish_ubersplat(u0);
    let rec = mgr.ubersplat(u0).unwrap();
    assert_ne!(
        mgr.image(img_slot).unwrap().flags & IMG_FLAG_RENDER_ALWAYS,
        0
    );
    assert_eq!((rec.paused_flag_48, rec.phase_4c), (false, 2));
    assert_eq!(rec.phase_start_tick, 15488);
    assert_eq!(rec.delta2_argb, [200, 200, 200, 200]);
    assert_eq!(rec.delta1_argb, [0, 0, 0, 0]);
    assert_eq!(rec.current_color, c0);
}

#[test]
fn e6_texttag_pool_100_and_safe_double_destroy() {
    let mut pool = TextTagPool::new();
    assert_eq!(pool.slots.len(), TEXTTAG_POOL_CAPACITY);
    let mut created = Vec::new();
    for _ in 0..TEXTTAG_POOL_CAPACITY {
        created.push(pool.create_text_tag());
    }
    // 逆序 99→0 填满；第 101 次满池返 0
    let expected: Vec<i32> = (0..100).rev().collect();
    assert_eq!(created, expected);
    assert_eq!(pool.active_count, 100);
    assert_eq!(pool.create_text_tag(), 0);

    // 槽 5 初值检查
    let r5 = pool.get(5).unwrap();
    assert_eq!(r5.pos, [0.0; 3]);
    assert_eq!(r5.vel, [0.0; 3]);
    assert_eq!(r5.age, 0.0);
    assert_eq!(r5.lifespan.to_bits(), 0x42C8_0000); // 100.0
    assert_eq!(r5.fadepoint.to_bits(), 0x42B4_0000); // 90.0
    assert_eq!(r5.color, 0xFFFF_FFFF);
    assert_eq!(r5.alpha_aux_28, 0xFF);
    assert_eq!(r5.frame_id, 0);
    assert_eq!(r5.flags, 0x9);

    // 标量 setters + Suspended(bit1) 与 Visibility(bit2) 分离
    pool.set_age(5, 1.25);
    pool.set_lifespan(5, 20.0);
    pool.set_fadepoint(5, 15.0);
    pool.set_color(5, 0x111, 0x222, 0x333, 0x444);
    assert_eq!(pool.get(5).unwrap().color, 0x4411_2233);
    assert_eq!(pool.get(5).unwrap().alpha_aux_28, 0xFF);
    pool.set_permanent(5, false);
    assert_eq!(pool.get(5).unwrap().flags, 1);
    pool.set_velocity(5, 1.0, 2.0);
    assert_eq!(pool.get(5).unwrap().vel, [1.0, 2.0, 0.0]);
    pool.set_suspended(5, true);
    assert_eq!(pool.get(5).unwrap().flags, 1 | 2);
    pool.set_suspended(5, false);
    assert_eq!(pool.get(5).unwrap().flags, 1);

    // Pos / PosUnit / Text / Visibility
    pool.set_pos(5, 500.0, 600.0, 9.5, 0.0);
    assert_eq!(pool.get(5).unwrap().pos, [500.0, 600.0, 9.5]);
    pool.set_pos_unit(5, [3000.0, 4000.0, 5.0], 0.0, 2.5);
    assert_eq!(pool.get(5).unwrap().pos, [3000.0, 4000.0, 7.5]);
    pool.set_text(5, "Hello", 1.25);
    assert_ne!(pool.get(5).unwrap().frame_id, 0);
    assert_eq!(pool.get(5).unwrap().flags, 1);
    pool.set_visibility(5, false);
    assert_eq!(pool.get(5).unwrap().flags, 1 | 4);
    pool.set_visibility(5, true);
    assert_eq!(pool.get(5).unwrap().flags, 1);
    pool.set_visibility(100, false); // 越界忽略

    // DestroyTextTag：首次销毁置 0x11、删帧、入空闲栈、活跃减一；双销被 bit4 拦截
    assert!(pool.destroy_text_tag(5));
    assert_eq!(pool.active_count, 99);
    assert_eq!(pool.free_stack, vec![5]);
    assert_eq!(pool.get(5).unwrap().flags, 1 | TT_FLAG_DESTROYED);
    assert_eq!(pool.frame_delete_count, 1);
    assert!(!pool.destroy_text_tag(5));
    assert_eq!(pool.active_count, 99);
    assert_eq!(pool.free_stack, vec![5]);

    // 重建：先弹 5（重初 flags=9），再满池返 0
    assert_eq!(pool.create_text_tag(), 5);
    assert_eq!(pool.get(5).unwrap().flags, 9);
    assert_eq!(pool.active_count, 100);
    assert_eq!(pool.create_text_tag(), 0);
}
