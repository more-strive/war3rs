//! impostor 单测：不依赖真资产（合成一面落地墙），守三件事——
//! 立足点锚定、内容寻址确定性、量化与 LRU 的账目。

use w3assets::mdx::material::{flags as mat_flags, FilterMode, Layer, Material};
use w3assets::mdx::{Geoset, Mdx};
use w3proto::EntityKind;

use super::*;

/// 一面立在原点、面朝相机的墙：x ∈ [-40,40]、z ∈ [0,80]（z=0 贴地）。
/// 相机 right=+x、up=北+抬头，墙面（y=0 平面）正对镜头，投影成矩形
fn wall() -> Mdx {
    Mdx {
        particles: Vec::new(),
        ribbons: Vec::new(),
        events: Vec::new(),
        texture_anims: Vec::new(),
        version: 800,
        header_offset: 0,
        chunks: Vec::new(),
        sequences: Vec::new(),
        textures: Vec::new(),
        global_sequences: Vec::new(),
        pivots: Vec::new(),
        nodes: Vec::new(),
        geosets: vec![Geoset {
            vertices: vec![
                [-40.0, 0.0, 0.0],
                [40.0, 0.0, 0.0],
                [40.0, 0.0, 80.0],
                [-40.0, 0.0, 80.0],
            ],
            normals: vec![[0.0, 1.0, 0.0]; 4],
            face_type_groups: vec![4],
            face_groups: vec![6],
            faces: vec![0, 1, 2, 0, 2, 3],
            vertex_groups: vec![0; 4],
            matrix_groups: vec![1],
            matrix_indices: vec![0],
            material_id: 0,
            selection_group: 0,
            selection_flags: 0,
            bounds_radius: 90.0,
            min_extent: [-40.0, 0.0, 0.0],
            max_extent: [40.0, 0.0, 80.0],
            uvs: vec![[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]],
            trailing: 0,
        }],
        geoset_anims: Vec::new(),
        materials: vec![Material {
            priority_plane: 0,
            flags: mat_flags::TWO_SIDED,
            layers: vec![Layer {
                filter_mode: FilterMode::None,
                shading_flags: 0,
                texture_id: 0,
                texture_animation_id: -1,
                coord_id: 0,
                alpha: 1.0,
                texture_track: Default::default(),
                alpha_track: Default::default(),
            }],
        }],
        trailing: 0,
    }
}

fn red_texture() -> ModelTexture {
    ModelTexture::new(2, 2, [255, 0, 0, 255].repeat(4))
}

fn wall_model() -> (Mdx, Vec<Option<ModelTexture>>) {
    (wall(), vec![Some(red_texture())])
}

fn pixel(im: &Impostor, x: u32, y: u32) -> [u8; 4] {
    let i = ((y * CANVAS_W + x) * 4) as usize;
    [im.rgba[i], im.rgba[i + 1], im.rgba[i + 2], im.rgba[i + 3]]
}

fn wall_key(yaw: u8) -> ImpostorKey {
    ImpostorKey {
        model: ModelRef::Kind(EntityKind::Melee, 0),
        act: act_index(Act::Stand),
        frame: None,
        yaw_bucket: yaw,
        // 68 = 影宽真值口径的圆盘测试档（半径 34——影合成测试像素几何
        // 不变；无影档 render 因 shadow=None 短路，此值无效果）
        shadow_w: 68,
    }
}

/// 立足点锚定：墙贴地（z=0 起），像素行从 FEET 向上铺——锚点上方是墙、
/// 锚点下方与两侧画布外全透明
#[test]
fn feet_anchor_puts_ground_row_at_feet_pixel() {
    let (mdx, texs) = wall_model();
    let im = render(&wall_key(0), &mdx, &texs, None);

    // 锚点正上方（墙身中部）应为墙身红（半兰伯特着色会压暗，只判主色与覆盖）
    let mid = pixel(&im, FEET[0] as u32, FEET[1] as u32 - 20);
    assert!(
        mid[0] > 120 && mid[1] == 0 && mid[3] == 255,
        "锚点上方 20px 应是墙身，实际 {mid:?}"
    );
    // 墙高 80 世界单位，俯视投影压到 ~49px：锚点上方 70px 处已出墙顶
    let above = pixel(&im, FEET[0] as u32, FEET[1] as u32 - 70);
    assert_eq!(above[3], 0, "墙顶之上应是透明");
    // 锚点下方（墙没有 z<0 的部分）透明
    let below = pixel(&im, FEET[0] as u32, (FEET[1] + 8.0) as u32);
    assert_eq!(below[3], 0, "立足点下方应透明（模型站在锚点上）");
    // 墙宽 ±40：锚点左侧 100px 处透明
    let left = pixel(&im, (FEET[0] - 100.0) as u32, FEET[1] as u32 - 20);
    assert_eq!(left[3], 0, "墙宽之外应透明");
}

/// 内容寻址确定性：同键两次光栅逐字节相同
#[test]
fn same_key_renders_identical_bytes() {
    let (mdx, texs) = wall_model();
    let a = render(&wall_key(0), &mdx, &texs, None);
    let b = render(&wall_key(0), &mdx, &texs, None);
    assert_eq!(a.rgba, b.rgba);
}

/// 朝向真的进了画面：把墙转过 90°（侧对镜头），投影退化成线——
/// 与正面档的图必须不同
#[test]
fn yaw_bucket_changes_the_raster() {
    let (mdx, texs) = wall_model();
    let front = render(&wall_key(0), &mdx, &texs, None);
    let side = render(&wall_key(4), &mdx, &texs, None);
    assert_ne!(front.rgba, side.rgba);
    // 侧对镜头：墙缩到锚点附近一小条，原墙身中部不再被红覆盖
    let mid = pixel(&side, FEET[0] as u32, FEET[1] as u32 - 20);
    assert_eq!(mid[3], 0, "转 90° 后墙面侧对镜头，原位置应透明");
}

/// 帧桶量化：时间按 100ms 一桶取整，None（无序列）与 Some 要分键
#[test]
fn key_quantizes_frame_and_yaw() {
    let m = ModelRef::Kind(EntityKind::Hero, 1);
    let k = |t: Option<f32>| key(m, Act::Walk, t, 0.0, 0);
    assert_eq!(k(Some(0.0)).frame, Some(0));
    assert_eq!(k(Some(49.9)).frame, Some(0));
    assert_eq!(k(Some(50.0)).frame, Some(1));
    assert_eq!(k(None).frame, None);
    // None 与 Some(0) 必须是不同的键（绑定姿势 vs 序列首帧）
    assert_ne!(k(None), k(Some(0.0)));
    // yaw 往返：22.5° 桶量化无损，负角取模回 16 桶、整圈回 0 桶
    let one = std::f32::consts::TAU / 16.0;
    assert_eq!(yaw_bucket(0.0), 0);
    assert_eq!(yaw_bucket(one), 1);
    assert_eq!(yaw_bucket(one * 15.0), 15);
    assert_eq!(yaw_bucket(-one), 15);
    assert_eq!(yaw_bucket(std::f32::consts::TAU), 0);
    // 动作分档入键
    assert_ne!(
        key(m, Act::Stand, None, 0.0, 0).act,
        key(m, Act::Walk, None, 0.0, 0).act
    );
}

/// LRU 账目：超容量逐出最久未用；get 刷新时钟
#[test]
fn cache_evicts_least_recently_used() {
    let mut cache = ImpostorCache::with_cap(2);
    let ka = wall_key(0);
    let kb = wall_key(1);
    let kc = wall_key(2);
    cache.put(ka, Impostor { rgba: vec![1] });
    cache.put(kb, Impostor { rgba: vec![2] });
    assert!(cache.get(&ka).is_some()); // a 刷新
    cache.put(kc, Impostor { rgba: vec![3] }); // 逐出 b
    assert!(cache.get(&ka).is_some());
    assert!(cache.get(&kb).is_none(), "最久未用的 b 应被逐出");
    assert!(cache.get(&kc).is_some());
    assert_eq!(cache.len(), 2);
    // 被逐出的键进待领清单（窗口据此摘 GPU 句柄），领走即清空
    assert_eq!(cache.take_evicted(), vec![kb]);
    assert!(cache.take_evicted().is_empty());
    // 同键重插不扩容
    cache.put(ka, Impostor { rgba: vec![9] });
    assert_eq!(cache.len(), 2);
}

/// 窄墙（±5 宽）：让 ±34 的圆影在墙脚两侧露出来
fn narrow_wall() -> Mdx {
    let mut m = wall();
    let g = &mut m.geosets[0];
    g.vertices = vec![
        [-5.0, 0.0, 0.0],
        [5.0, 0.0, 0.0],
        [5.0, 0.0, 20.0],
        [-5.0, 0.0, 20.0],
    ];
    g.min_extent = [-5.0, 0.0, 0.0];
    g.max_extent = [5.0, 0.0, 20.0];
    m
}

/// 地面圆影：画进画布、落在模型脚边（窄墙外仍有影），无影对照同位置透明
#[test]
fn ground_shadow_composes_into_canvas() {
    let (_, texs) = wall_model();
    let mdx = narrow_wall();
    // 2×2 均匀半透明黑当影子贴图（真 Shadow.blp 是径向渐变，合成语义同）
    let shadow = ModelTexture::new(2, 2, [0, 0, 0, 160].repeat(4));
    let im = render(&wall_key(0), &mdx, &texs, Some(&shadow));
    // 模型脚边 +25px：影子覆盖区（模型只有 ±5 宽）——偏黑、半透明在场
    let p = pixel(&im, (FEET[0] + 25.0) as u32, FEET[1] as u32);
    assert!(p[3] >= 80, "影子应半透明在场（lerp 后 ≈100），实际 {p:?}");
    assert!(
        p[0] < 50 && p[1] < 50 && p[2] < 50,
        "影子应偏黑，实际 {p:?}"
    );
    // 无影对照：同位置透明
    let plain = render(&wall_key(0), &mdx, &texs, None);
    let q = pixel(&plain, (FEET[0] + 25.0) as u32, FEET[1] as u32);
    assert_eq!(q[3], 0, "无影档同位置应透明");
}
