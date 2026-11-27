//! E-0235 刀8/E-0276 ②/E-0235 ㉗/E-0274 ③④/E-0302 消费锚（菜单台账第 44 轮）：
//! GEOA 可见度门——按序列分帧求值 + 量化字节 + 绘制门。
//!
//! 真档锚（`testdata/` 在场时执行；缺席=skip-with-reason 早退）+ 合成钉值。
//! 真档事实：菜单角层两模型把各屏幕面板装在一件模型里、靠 KGAO 可见度轨
//! 分屏显示（每条「他屏」序列起点放 alpha=0 键；本屏序列段不放键 ⇒ 默认
//! 静态 alpha=1 可见）——SEQS[0]（装载态，E-0302）下 TopLeft 79 件仅 7 件
//! 可见、TopRight 57 件仅 11 件可见；背景 `_exp` 5 件单键轨（键在
//! Stand Alternate 起点）在 Stand 序列内无键 ⇒ 可见。

use std::path::Path;

use war3::model::{GeosetAnimation, KeyFrameF32, KeyTrackF32, MdlxModel, Sequence};
use war3::mpq::{crypt::CryptTable, Archive};
use war3::render::{
    quantize_byte, visibility_byte, GeosetAlphaTable, ModelMesh, FRAME_BYTE_DEFAULT,
};

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

const BG: (&str, &str, usize) = (
    "War3x.mpq",
    "UI\\Glues\\MainMenu\\MainMenu3D_exp\\MainMenu3D_exp.mdx",
    798_240,
);
const TL: (&str, &str, usize) = (
    "War3x.mpq",
    "UI\\Glues\\SpriteLayers\\Expansion\\TopLeftPanel-Expansion.mdx",
    360_016,
);
/// TopRight 生效档=War3Patch.mpq（覆盖序胜出，E-0233 事实①）。
const TR: (&str, &str, usize) = (
    "War3Patch.mpq",
    "UI\\Glues\\SpriteLayers\\Expansion\\TopRightPanel-Expansion.mdx",
    339_976,
);

fn extract(spec: (&str, &str, usize)) -> Option<MdlxModel> {
    let path = Path::new(INSTALL).join(spec.0);
    if !path.exists() {
        eprintln!("skip-with-reason: corpus missing: {}", path.display());
        return None;
    }
    let crypt = CryptTable::new();
    let Ok(mut arch) = Archive::open(&path) else {
        eprintln!("skip-with-reason: {} open failed", spec.0);
        return None;
    };
    let Ok(data) = arch.read_file(&crypt, spec.1.as_bytes()) else {
        eprintln!("skip-with-reason: {} extract failed", spec.1);
        return None;
    };
    assert_eq!(data.len(), spec.2, "档内字节数锚（E-0233 事实①）");
    match war3::model::parse(&data) {
        Ok(m) => Some(m),
        Err(e) => {
            eprintln!("skip-with-reason: parse failed: {e}");
            None
        }
    }
}

/// 量化锚（E-0235 事实㉗在档实测：0→0/0.25→63/0.5→127/1→255）。
#[test]
fn visibility_byte_e0235_27_anchors() {
    assert_eq!(visibility_byte(0.0), 0);
    assert_eq!(visibility_byte(0.25), 63);
    assert_eq!(visibility_byte(0.5), 127);
    assert_eq!(visibility_byte(1.0), 255);
    assert_eq!(visibility_byte(7.0), 255, "超界 clamp 到 1");
    assert_eq!(visibility_byte(-3.0), 0, "负值 clamp 到 0");
}

/// 背景 `_exp`：五条单键 KGAO（键在 Stand Alternate 起点 t=95333）——
/// Stand 序列内无键 ⇒ 默认静态 alpha=1 可见；Stand Alternate 序列内键=0
/// ⇒ 隐藏（E-0276 ②「帧数 0=无轨返 0→取默认值」的语料对合——旧读法
/// 「单键=恒值」会把这五件在全序列判隐）。
#[test]
fn bg_exp_single_key_tracks_are_per_sequence() {
    let Some(model) = extract(BG) else {
        return;
    };
    let mesh = ModelMesh::build(&model);
    assert_eq!(mesh.part_geoset, (0..18).collect::<Vec<u32>>());
    assert_eq!(mesh.geoset_alpha.sequence_count(), 3);
    // SEQS[0]=Stand [0,33333) 循环（装载态，E-0302）。
    assert_eq!(mesh.geoset_alpha.sequence_interval(0), Some((0, 33_333)));
    assert_eq!(
        mesh.geoset_alpha.sequence_frame_time(0, 110_000.0),
        Some(110_000.0 % 33_333.0),
        "循环序列帧内时间=真模"
    );
    let none: &[u32] = &[];
    for t in [0, 10_001, 33_332] {
        assert!(
            mesh.geoset_alpha.hidden_parts(0, t, none).is_empty(),
            "Stand t={t}: 全部件可见"
        );
    }
    for t in [0, 500, 33_332] {
        assert_eq!(
            mesh.geoset_alpha.hidden_parts(1, t, none),
            vec![1, 2, 15, 16, 17],
            "Stand Alternate 帧内 t={t}: 五件隐藏"
        );
    }
    // 穹顶 gs[14] 无 GEOA 记录=恒可见（两序列）。
    assert!(mesh.geoset_alpha.visible(14, 0, 0, none));
    assert!(mesh.geoset_alpha.visible(14, 1, 0, none));
    // 仅颜色（flags=0x2）无 KGAO 的三件=恒可见。
    for g in [6usize, 12, 13] {
        assert!(
            mesh.geoset_alpha.visible(g, 1, 0, none),
            "gs[{g}] 仅色 GEOA"
        );
    }
}

/// TopLeft 角层：SEQS[0]=Death [0,667)（62 条全非循环）；该序列下仅
/// gs[0..=6] 可见（无 GEOA 六件+仅色 GEOA 一件），其余 72 件隐藏——旧路径
/// 79 件全画=各屏幕面板叠压主菜单背景（天空被压暗的直接根因）。
#[test]
fn corner_topleft_seqs0_visible_set() {
    let Some(model) = extract(TL) else {
        return;
    };
    assert_eq!(model.sequences.len(), 62);
    assert_eq!(model.sequences[0].name, "Death");
    assert_eq!(model.sequences[0].interval, (0, 667));
    assert!(
        model.sequences.iter().all(|s| s.non_looping != 0),
        "角层序列全非循环"
    );
    let mesh = ModelMesh::build(&model);
    assert_eq!(mesh.parts.len(), 79);
    let none: &[u32] = &[];
    let visible = |seq: usize, t: i64| -> Vec<usize> {
        (0..79)
            .filter(|&i| mesh.geoset_alpha.visible(i, seq, t, none))
            .collect()
    };
    for t in [0, 1, 666, 5_000] {
        assert_eq!(visible(0, t), (0..7).collect::<Vec<_>>(), "Death t={t}");
    }
    assert_eq!(mesh.geoset_alpha.hidden_parts(0, 0, none).len(), 72);
    // 非循环序列钳尾：帧内时间不越区间长。
    assert_eq!(
        mesh.geoset_alpha.sequence_frame_time(0, 5_000.0),
        Some(667.0)
    );
    // 序列 5=MainMenu Stand：TopLeft 可见集与 Death 同。
    assert_eq!(model.sequences[5].name, "MainMenu Stand");
    assert_eq!(visible(5, 0), (0..7).collect::<Vec<_>>());
}

/// TopRight 角层（生效档 War3Patch.mpq）：SEQS[0]=Death 下 11 件可见；
/// MainMenu Stand 序列另加 gs[2..=6,8] 六件（本屏面板）。
#[test]
fn corner_topright_seqs0_visible_set() {
    let Some(model) = extract(TR) else {
        return;
    };
    assert_eq!(model.sequences.len(), 62);
    assert_eq!(model.sequences[0].name, "Death");
    let mesh = ModelMesh::build(&model);
    assert_eq!(mesh.parts.len(), 57);
    let none: &[u32] = &[];
    let visible = |seq: usize, t: i64| -> Vec<usize> {
        (0..57)
            .filter(|&i| mesh.geoset_alpha.visible(i, seq, t, none))
            .collect()
    };
    let death = vec![0, 1, 9, 10, 11, 12, 13, 20, 21, 22, 23];
    assert_eq!(visible(0, 0), death, "Death 态可见集");
    let mut mm = death.clone();
    mm.extend([2, 3, 4, 5, 6, 8]);
    mm.sort_unstable();
    assert_eq!(model.sequences[5].name, "MainMenu Stand");
    assert_eq!(visible(5, 0), mm, "MainMenu Stand 态可见集");
}

fn seq(name: &str, interval: (u32, u32), non_looping: u32) -> Sequence {
    Sequence {
        name: name.into(),
        interval,
        move_speed: 0.0,
        non_looping,
        rarity: 0.0,
        sync_point: 0,
        extent: 0.0,
        bounds_min: [0.0; 3],
        bounds_max: [0.0; 3],
    }
}

fn key(time: u32, value: f32) -> KeyFrameF32 {
    KeyFrameF32 {
        time,
        values: vec![value],
        tangents: Vec::new(),
    }
}

fn anim(geoset_id: u32, static_alpha: f32, track: Option<KeyTrackF32>) -> GeosetAnimation {
    GeosetAnimation {
        alpha: static_alpha,
        flags: 0,
        color: [1.0; 3],
        geoset_id,
        color_track: None,
        alpha_track: track,
    }
}

/// 合成钉值：序列分帧/默认值/线型分派/非循环钳尾/全局序列取模。
#[test]
fn synthetic_sequence_scoped_alpha() {
    let mut model = MdlxModel::default();
    model.sequences = vec![seq("Loop", (0, 1_000), 0), seq("Once", (2_000, 3_000), 1)];
    model.global_sequences = vec![600];
    let keys = |line_type: u32, gseq: u32, ks: Vec<KeyFrameF32>| KeyTrackF32 {
        line_type,
        global_seq_id: gseq,
        frames: ks,
    };
    model.geoset_animations = vec![
        // gs0：hold 线型——键 0:0 / 500:1 / 2000:0。
        anim(
            0,
            1.0,
            Some(keys(
                0,
                0xffff_ffff,
                vec![key(0, 0.0), key(500, 1.0), key(2_000, 0.0)],
            )),
        ),
        // gs1：线性线型——同键（序列内 0..500 线性 0→1）。
        anim(
            1,
            1.0,
            Some(keys(
                1,
                0xffff_ffff,
                vec![key(0, 0.0), key(500, 1.0), key(2_000, 0.0)],
            )),
        ),
        // gs2：静态 alpha=0、无轨=恒隐藏。
        anim(2, 0.0, None),
        // gs3：全局序列轨（GLBS[0]=600）：键 0:0 / 300:1，时间取模。
        anim(3, 1.0, Some(keys(0, 0, vec![key(0, 0.0), key(300, 1.0)]))),
        // gs4：键只落在 Once 序列外（3100）⇒ 两序列内均无键=默认可见。
        anim(4, 1.0, Some(keys(0, 0xffff_ffff, vec![key(3_100, 0.0)]))),
        // gs7：静态 alpha=0，键只落在两序列外（3100）⇒ 域内无键取缺省 1.0（非静态值）。
        anim(7, 0.0, Some(keys(0, 0xffff_ffff, vec![key(3_100, 0.0)]))),
        // gs8：线性，键 100:1 / 500:0（Loop 内末键后回绕首键、首键前外推）。
        anim(
            8,
            1.0,
            Some(keys(1, 0xffff_ffff, vec![key(100, 1.0), key(500, 0.0)])),
        ),
    ];
    // gs5：无 GEOA 记录。
    let table = GeosetAlphaTable::build(&model, &[0, 1, 2, 3, 4, 5, 7, 8]);
    assert_eq!(table.len(), 8);

    // 色基 RGB（E-0303 运行期注记消费）：flags&0x2 色记录形=逐分量量化；
    // 无色记录/无 GEOA=缺省恒等白。
    model.geoset_animations.push(GeosetAnimation {
        alpha: 1.0,
        flags: 0x2,
        color: [0.5, 1.0, 0.0],
        geoset_id: 6,
        color_track: None,
        alpha_track: None,
    });
    let colored = GeosetAlphaTable::build(&model, &[6, 5]);
    assert_eq!(
        colored.base_color_at(0),
        [127, 255, 0],
        "静态色量化 floor 级（0.5→127，同 visibility_byte 锚）"
    );
    assert_eq!(colored.base_color_at(1), [255, 255, 255], "无记录=缺省白");
    assert_eq!(
        table.base_color_at(0),
        [255, 255, 255],
        "flags=0 件=缺省白（语料域 flags=0 全白锚）"
    );

    // Loop 序列 [0,1000)：帧内时间=真模。
    assert_eq!(table.sequence_frame_time(0, 1_500.0), Some(500.0));
    let none: &[u32] = &[];
    // gs0（hold）：帧A=时刻≤t 的末帧——t<500 取键(0)=0 隐藏；t=500 取
    // 键(500) 自身值=1 可见（键时刻边界=该键，非前一帧）。
    assert!(!table.visible(0, 0, 250, none));
    assert!(table.visible(0, 0, 500, none));
    assert!(
        !table.visible(0, 0, 1_250, none),
        "真模回绕帧内 t=250 ⇒ 隐藏"
    );
    // gs1（线性）：t=250 ⇒ 0.5 ⇒ 字节 127；t=125 ⇒ 0.25 ⇒ 63。
    assert_eq!(table.byte_at(1, 0, 250, none), Some(127));
    assert_eq!(table.byte_at(1, 0, 125, none), Some(63));
    assert_eq!(table.byte_at(1, 0, 0, none), Some(0));
    // Once 序列 [2000,3000) 非循环：键 2000:0 ⇒ 恒隐藏；帧内时间钳尾。
    assert!(!table.visible(0, 1, 0, none));
    assert!(!table.visible(0, 1, 999, none));
    assert_eq!(table.sequence_frame_time(1, 9_999.0), Some(1_000.0));
    // gs2：静态 0=恒隐藏；gs4：序列内无键=默认可见；gs5：无记录。
    assert!(!table.visible(2, 0, 0, none));
    assert!(table.visible(4, 0, 0, none));
    assert!(table.visible(4, 1, 0, none));
    assert!(table.visible(5, 0, 0, none));
    assert_eq!(table.alpha_at(5, 0, 0, none), None, "无 alpha 源");
    // gs3：全局序列轨（GLBS[0]=600，hold）——采样时刻＝累加钟 time_g（与序列、
    // 帧内时间无关）：time_g<300 取键(0)=0 隐藏；≥300 保持键(300)=1 可见。
    assert!(!table.visible(3, 0, 0, &[100]));
    assert!(table.visible(3, 0, 0, &[350]));
    assert!(
        !table.visible(3, 1, 0, &[100]),
        "time_g=100 ⇒ 隐藏（与序列无关）"
    );
    assert!(table.visible(3, 0, 0, &[350]), "time_g=350 ⇒ 可见");
    // E-0302 第 57 轮契约 3／5（2026-11-27 菜单第 58 轮刀②）。表内部件下标＝part_geosets
    // 位（gs7→6、gs8→7）。
    // gs7：静态 alpha=0 但轨的键（3100）落在两序列外 ⇒ 域内无键取缺省 **1.0**
    //（非静态值）⇒ 可见。
    assert_eq!(
        table.alpha_at(6, 0, 0, none),
        Some(war3::render::geoset_anim::KGAO_SAMPLE_DEFAULT)
    );
    assert!(
        table.visible(6, 0, 0, none),
        "域内无键=缺省 1.0，不是 GEOA 静态 0"
    );
    assert!(table.visible(6, 1, 0, none));
    // gs8（线性，键 100:1／500:0，Loop 长 1000）：末键后回绕首键——t=667：
    // a=键(500)、b=键(100)、跨度=100−500+1000=600、分母=167 ⇒ 0.2783 ⇒ 字节 70
    //（旧尾保持读法=0）；首键前外推——t=0：分母=0−100=−100 ⇒ −0.1667 ⇒ 钳 0。
    assert_eq!(table.byte_at(7, 0, 667, none), Some(70));
    assert_eq!(table.byte_at(7, 0, 0, none), Some(0));
    assert_eq!(table.byte_at(7, 0, 300, none), Some(127), "段内线性 0.5");
}

/// E-0303 消费刀语料锚（2026-11-25 第 46 轮写码窗，零桥真档普查转永久锚）：
/// 菜单 8 模型 GEOA 全记录 **KGAC 零轨**（b7a0 无轨不写 ⇒ 色基全部件=
/// FUN_6f12ae10 缺省恒等白，E-0303 事实①的语料现实）；逐模型 GEOA 计数与
/// 非白静态色计数；MainMenu3d 穹顶 gs14 静态色=白（第 44 轮读数一致性互证）。
#[test]
fn menu_corpus_kgac_zero_anchor() {
    // (archive, inner, bytes, geoa_count, nonwhite_static)
    const MODELS: &[(&str, &str, usize, usize, usize)] = &[
        (
            "war3.mpq",
            "UI\\Glues\\MainMenu\\MainMenu3d\\MainMenu3d.mdx",
            2_142_419,
            12,
            7,
        ),
        (
            "War3x.mpq",
            "UI\\Glues\\MainMenu\\MainMenu3D_exp\\MainMenu3D_exp.mdx",
            798_240,
            8,
            3,
        ),
        (
            "War3x.mpq",
            "UI\\Glues\\SpriteLayers\\TopLeftPanel.mdx",
            344_228,
            67,
            1,
        ),
        (
            "War3x.mpq",
            "UI\\Glues\\SpriteLayers\\Expansion\\TopLeftPanel-Expansion.mdx",
            360_016,
            73,
            1,
        ),
        (
            "War3x.mpq",
            "UI\\Glues\\SpriteLayers\\TopRightPanel.mdx",
            319_376,
            43,
            1,
        ),
        (
            "War3Patch.mpq",
            "UI\\Glues\\SpriteLayers\\Expansion\\TopRightPanel-Expansion.mdx",
            339_976,
            51,
            1,
        ),
        (
            "war3.mpq",
            "UI\\Glues\\MainMenu\\WarCraftIIILogo\\WarCraftIIILogo.mdx",
            1_820,
            0,
            0,
        ),
        (
            "War3x.mpq",
            "UI\\Glues\\MainMenu\\WarCraftIIILogo_exp\\WarCraftIIILogo_exp.mdx",
            1_820,
            0,
            0,
        ),
    ];
    let is_white = |c: &[f32; 3]| c.iter().all(|&v| (v - 1.0).abs() < 1e-4);
    for (i, &(arc, inner, bytes, geoa_n, nonwhite_n)) in MODELS.iter().enumerate() {
        let Some(m) = extract((arc, inner, bytes)) else {
            continue; // 语料缺席 skip-with-reason（套件惯例）
        };
        assert_eq!(
            m.geoset_animations.len(),
            geoa_n,
            "GEOA 计数锚 [{arc} {inner}]"
        );
        for a in &m.geoset_animations {
            assert!(
                a.color_track.is_none(),
                "KGAC 零轨锚 [{arc}] gs={} 有轨",
                a.geoset_id
            );
        }
        let nonwhite = m
            .geoset_animations
            .iter()
            .filter(|a| a.flags & 0x2 != 0 && !is_white(&a.color))
            .count();
        assert_eq!(nonwhite, nonwhite_n, "非白静态色计数锚 [{arc}]");
        if i == 0 {
            let dome = m
                .geoset_animations
                .iter()
                .find(|a| a.geoset_id == 14)
                .expect("MainMenu3d 穹顶 gs14 GEOA 记录在档");
            assert_eq!(dome.flags & 0x2, 0x2, "穹顶记录=色记录形");
            assert!(
                is_white(&dome.color),
                "穹顶 gs14 静态色=白（无 tint，第 44 轮读数一致性互证）"
            );
            // 色基 RGB 锚（E-0303 运行期注记消费）：gs5 蓝静态色量化=
            // [128,203,253]——文件 f32 略低于十进制 129/255 等，floor 级
            // 量化的真值（引擎 FUN_6f77b7a0 同式 f32 运算逐位等价）；
            // 穹顶=白。
            let tbl = GeosetAlphaTable::build(&m, &[5, 14]);
            assert_eq!(
                tbl.base_color_at(0),
                [128, 203, 253],
                "gs5 静态色量化锚（f32 floor 真值）"
            );
            assert_eq!(tbl.base_color_at(1), [255, 255, 255], "穹顶=白");
        }
        if i == 3 || i == 5 {
            // TL_V1 gs4 / TR_V1 gs0：193 灰（运行期探针条目实测对合件）。
            let rec = m
                .geoset_animations
                .iter()
                .find(|a| a.flags & 0x2 != 0 && !is_white(&a.color))
                .expect("角层色记录件在档");
            let tbl = GeosetAlphaTable::build(&m, &[rec.geoset_id]);
            assert_eq!(
                tbl.base_color_at(0),
                [193, 193, 193],
                "角层 193 灰锚（=运行期条目实测，[{arc}]）"
            );
        }
    }
    // 帧字节缺省显式化（E-0303 事实②）+量化别名（b7a0 同式，E-0303①）。
    assert_eq!(FRAME_BYTE_DEFAULT, 255);
    let table = GeosetAlphaTable::default();
    assert!(
        table.visible(0, 0, 0, &[]),
        "无源部件=FRAME_BYTE_DEFAULT 255 恒可见"
    );
    for v in [0.0f32, 0.25, 0.5, 1.0] {
        assert_eq!(quantize_byte(v), visibility_byte(v), "量化别名同式");
    }
    assert_eq!(quantize_byte(0.5), 127);
}
