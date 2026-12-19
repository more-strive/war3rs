//! menuflow 装配·菜单雾/背景模型美术/Logo 精灵（E-0304/E-0235/E-0183；2026-12-11 自 `assemble.rs` 外移）。

use super::*;

/// E-0304 增补四契约 5：背景模型批场景雾——`UI\MiscData.txt`（链读＝补丁档覆盖序）节 `MenuZFog` 的第
/// [`SPRITE_LAYER_VERSION`] 组（引擎装载器 `FUN_6f2c2d10` 逐键读元组第 `[0x6fb592f0]` 项；本安装＝
/// 线性·起 0·终 7000·密 1·色 (178,178,204)，运行期读数逐字段相等）。档缺席／节缺席／组越界＝`None`
/// （如实承载：有灯无雾）并落诊断行。
pub(super) fn load_menu_fog(
    chain: &mut ArchiveChain,
    gamedir: &Path,
) -> Option<crate::render::model_shading::SceneFog> {
    let path = "UI\\MiscData.txt";
    let fog = match chain_read(chain, gamedir, path) {
        Ok(bytes) => {
            match crate::render::model_shading::SceneFog::from_miscdata(
                &bytes,
                "MenuZFog",
                SPRITE_LAYER_VERSION as usize,
            ) {
                Ok(fog) => {
                    println!(
                        "MODEL3D-BG-FOG ok path={path} section=MenuZFog index={SPRITE_LAYER_VERSION} mode={} start={} end={} density={} color=({},{},{})",
                        fog.mode,
                        fog.start,
                        fog.end,
                        fog.density,
                        (fog.color[0] * 255.0).round() as u32,
                        (fog.color[1] * 255.0).round() as u32,
                        (fog.color[2] * 255.0).round() as u32
                    );
                    Some(fog)
                }
                Err(e) => {
                    println!("MODEL3D-BG-FOG-PENDING reason=parse detail={e} (有灯无雾)");
                    None
                }
            }
        }
        Err(e) => {
            println!("MODEL3D-BG-FOG-PENDING reason=chain-read path={path} detail={e} (有灯无雾)");
            None
        }
    };
    fog
}

/// 模型装配公共路（Background/角层同源——mesh+纹理解码+骨架+组链；
/// 2026-11-19 装配消费刀：自 Background 段抽出，角层 TopLeft/TopRight
/// 复用同路）。
pub(super) fn assemble_model_art(
    tag: &str,
    m: &crate::model::MdlxModel,
    chain: &mut ArchiveChain,
    gamedir: &Path,
) -> (
    crate::render::ModelMesh,
    Vec<crate::render::TexturePayload>,
    Option<crate::render::Skeleton>,
    crate::render::anima::VertexNodeMap,
) {
    // 菜单路径构造：层动画表（E-0303 契约 10／11）只接菜单（`build` 留给对局实体路径）。
    let mesh = crate::render::ModelMesh::build_menu(m);
    let mut tex_fail = 0usize;
    let mut textures = Vec::new();
    for path in &mesh.texture_paths {
        let load = super::super::runtime::chain_read(chain, gamedir, path)
            .map_err(|e| e.to_string())
            .and_then(|raw| {
                crate::assetflow::decode_blp_bytes(&raw, 0).map_err(|e| format!("{e:?}"))
            })
            .and_then(|surface| {
                let w = surface.width;
                let h = surface.height;
                crate::render::rgba8_payload(&surface.pixels, 0)
                    .map(move |rgba| (w, h, rgba))
                    .map_err(|e| format!("{e:?}"))
            });
        match load {
            Ok((w, h, rgba)) => textures.push(crate::render::TexturePayload {
                width: w,
                height: h,
                rgba,
            }),
            Err(e) => {
                tex_fail += 1;
                println!("MODEL3D-TEX-FAIL[{tag}] path={path} detail={e}");
                // 对位垫（1×1 白）：texture_slot=texture_paths 下标。
                textures.push(crate::render::TexturePayload {
                    width: 1,
                    height: 1,
                    rgba: vec![255, 255, 255, 255],
                });
            }
        }
    }
    println!(
        "MODEL3D-{tag} ok geosets={} materials={} cameras={} verts={} tris_src={} parts={} tex={} tex_fail={} idx_expanded={} uv_slot_rej={} line_prim_segs={} flipbook={} flip_tex={}",
        m.geosets.len(),
        m.materials.len(),
        m.cameras.len(),
        m.geosets.iter().map(|g| g.positions.len()).sum::<usize>(),
        m.geosets.iter().map(|g| g.indices.len()).sum::<usize>(),
        mesh.parts.len(),
        mesh.texture_paths.len(),
        tex_fail,
        mesh.indices.len(),
        mesh.uv_slot_rejected,
        mesh.line_prim_segments,
        // E-0303 契约 10：翻页轨启用门与翻页键登记进纹理表的槽数（tex 已含）。
        if mesh.layer_anim.flipbook_enabled() {
            "on"
        } else {
            "off"
        },
        mesh.layer_anim.flipbook_texture_count(),
    );
    let skeleton = crate::render::Skeleton::build(m);
    let vertex_nodes = match crate::render::anima::resolve_vertex_nodes(m, &skeleton) {
        Ok(vn) => {
            println!(
                "MODEL3D-SKEL[{tag}] ok nodes={} period_ms={} skinned_verts={} multi_group_verts={}",
                skeleton.node_count(),
                skeleton.period_ms,
                vn.node_of_vertex.len(),
                vn.multi_group_vertices
            );
            vn
        }
        Err(e) => {
            println!("MODEL3D-SKEL[{tag}]-PENDING reason=group-resolve:{e:?}");
            crate::render::anima::VertexNodeMap::default()
        }
    };
    (mesh, textures, Some(skeleton), vertex_nodes)
}
/// Logo 精灵装配（MainMenu 屏 2——E-0124 L12 SPRITE "WarCraftIIILogo"）：
/// FDF `BackgroundArt` 直告 .mdl 路径 → 字面开档 miss 则扩展名切换 .mdx
/// （E-0183 装载链改写输入面）→ MDLX 解析 → 结构门（单 geoset 4 顶点平面
/// quad〔语料锚〕，否则结构化行+None 不猜）。纹理=tex_paths[0]（BLP 装载
/// 走 walk_and_load 的 load_cache_misses 统一面）。
pub(super) fn assemble_logo_sprite(
    resolver: &dyn crate::audio::NameResolver,
    slot2: Option<&ScreenVisual>,
    chain: &mut ArchiveChain,
    gamedir: &Path,
) -> Option<super::super::runtime::LogoSprite> {
    let slot = slot2?;
    // 帧在场门（矩形载体——SetPoint TOPLEFT MainMenuFrame 0.13/0.04）。
    slot.tree.named("WarCraftIIILogo").next().or_else(|| {
        println!("LOGO-ASSEMBLE-PENDING reason=sprite-frame-absent name=WarCraftIIILogo");
        None
    })?;
    // 资产源=**代码侧版本化键**（e0166 事实①：`"MainMenuLogo_V%d"` 经
    // FUN_6f324ad0→vt+0xe8 安装；生效档 FDF L13 BackgroundArt 已注释化
    // ——FDF 直告路在语料不可达，单一源=注册表）。键=MainMenuLogo_V{版本}
    // （SPRITE_LAYER_VERSION 同源 DAT_6fb592f0=1）；值=war3skins [Default]
    // （e0233①：V1→WarCraftIIILogo_exp.mdl）→ .mdx 变体（E-0183）。
    let key = format!("MainMenuLogo_V{SPRITE_LAYER_VERSION}");
    let art = resolver.resolve(&key).or_else(|| {
        println!("LOGO-ASSEMBLE-PENDING reason=versioned-key-miss key={key}");
        None
    })?;
    let bytes = chain_read(chain, gamedir, &art).or_else(|e1| {
        let lowered = art.to_ascii_lowercase();
        let mdx = if lowered.ends_with(".mdl") {
            format!("{}mdx", &art[..art.len() - 3])
        } else {
            art.clone()
        };
        chain_read(chain, gamedir, &mdx).map_err(|e2| {
            println!("LOGO-ASSEMBLE-PENDING reason=open-miss mdl={e1} mdx={e2} art={art}");
            e2
        })
    });
    let bytes = match bytes {
        Ok(b) => b,
        Err(_) => return None,
    };
    let model = match crate::model::parse(&bytes) {
        Ok(m) => m,
        Err(e) => {
            println!("LOGO-ASSEMBLE-PENDING reason=parse detail={e:?}");
            return None;
        }
    };
    let quad_ok = model.geosets.len() == 1
        && model.geosets[0].positions.len() == 4
        && model.geosets[0].indices.len() == 6;
    if !quad_ok {
        println!(
            "LOGO-ASSEMBLE-PENDING reason=not-quad geosets={} verts={} (结构锚=1 geoset/4 顶点/6 索引)",
            model.geosets.len(),
            model
                .geosets
                .first()
                .map(|g| g.positions.len())
                .unwrap_or(0)
        );
        return None;
    }
    // 段表/G1/G2 走 ModelMesh::build 单一源（顺带产出 tex_paths）。
    let mesh = crate::render::ModelMesh::build(&model);
    let texture_path = mesh.texture_paths.first().cloned()?;
    // 内容包围盒＝文件 MODL 界（E-0297 事实㉕：CSpriteFrame 尺寸源；契约 5／7
    // 落屏几何源）。无 MODL 界＝尺寸不可求值 ⇒ 内容无效、不发射（契约 12 末句）。
    let header = model.header.as_ref().or_else(|| {
        println!("LOGO-ASSEMBLE-PENDING reason=no-modl-bounds art={art}");
        None
    })?;
    let sequences: Vec<String> = model.sequences.iter().map(|s| s.name.clone()).collect();
    println!(
        "LOGO-ASSEMBLE ok art={art} geosets=1 verts=4 texture={texture_path} sequences={} bounds=({:.5},{:.5})..({:.5},{:.5})",
        sequences.len(),
        header.bounds_min[0],
        header.bounds_min[1],
        header.bounds_max[0],
        header.bounds_max[1]
    );
    Some(super::super::runtime::LogoSprite {
        texture_path,
        sequences,
        bounds: (header.bounds_min, header.bounds_max),
    })
}

/// 屏 7 `SlidingDoors` 帧的晚写引用计数字段（`CCampaignMenu [+0x3d4]`——E-0270 增补·
/// MENU-CAMPLOAD-EV 事实⑥；帧名经 [`crate::fdf::slot55::tables_ext::EXT_EXTRAS`] 屏 7 行 join）。
pub(super) const SLIDING_DOORS_FIELD_OFF: u32 = 0x3d4;

/// Campaign 屏（屏 7）`SlidingDoors` 淡入淡出精灵装配（E-0270 增补·MENU-CAMPLOAD-EV 事实⑥，
/// menu 台账 R513；2026-12-20 R514 消费）：FDF `SlidingDoors` SPRITE 帧 `BackgroundArt`
/// 直告 `.mdl` → 链读 miss 则扩展名切换 `.mdx`（E-0183，Logo 同型）→ MDLX 解析 → 逐序列
/// 运行时元数据（定时器 `(7,0x13)/(7,0x14)/(7,0x15)` 媒体时长源）。帧缺席/属性缺席/开档
/// miss/解析失败＝结构化行＋`None`（不猜）。精灵旗位与序列播放（渲染侧）不在本装配面
/// （R513 沿留③）。
pub(super) fn assemble_campaign_fade_sprite(
    slot7: Option<&ScreenVisual>,
    chain: &mut ArchiveChain,
    gamedir: &Path,
) -> Option<super::super::campfade::CampaignFadeSprite> {
    let slot = slot7?;
    // 帧名单源：E-0243 §② 屏 7 slot55 晚写引用计数字段 ("SlidingDoors",0x3d4)。
    let extra = crate::fdf::slot55::tables_ext::EXT_EXTRAS
        .iter()
        .find(|e| e.index == crate::menuflow::cornerseq::CAMPAIGN_SCREEN)?;
    let (frame_name, _) = extra
        .late_refcount_fields
        .iter()
        .find(|(_, off)| *off == SLIDING_DOORS_FIELD_OFF)?;
    let node = slot.tree.named(frame_name).next().or_else(|| {
        println!("CAMPAIGN-FADE-ASSEMBLE-PENDING reason=sprite-frame-absent name={frame_name}");
        None
    })?;
    let art = node
        .properties
        .iter()
        .find(|p| p.name == "BackgroundArt")
        .and_then(|p| p.values.first())
        .and_then(|v| match v {
            crate::fdf::Value::Str(s) => Some(s.clone()),
            _ => None,
        })
        .or_else(|| {
            println!(
                "CAMPAIGN-FADE-ASSEMBLE-PENDING reason=background-art-absent name={frame_name}"
            );
            None
        })?;
    let opened = chain_read(chain, gamedir, &art)
        .map(|bytes| (art.clone(), bytes))
        .or_else(|e1| {
            let lowered = art.to_ascii_lowercase();
            let mdx = if lowered.ends_with(".mdl") {
                format!("{}mdx", &art[..art.len() - 3])
            } else {
                art.clone()
            };
            chain_read(chain, gamedir, &mdx).map(|bytes| (mdx, bytes)).map_err(|e2| {
                println!("CAMPAIGN-FADE-ASSEMBLE-PENDING reason=open-miss mdl={e1} mdx={e2} art={art}");
                e2
            })
        });
    let (open_path, bytes) = match opened {
        Ok(hit) => hit,
        Err(_) => return None,
    };
    let model = match crate::model::parse(&bytes) {
        Ok(m) => m,
        Err(e) => {
            println!("CAMPAIGN-FADE-ASSEMBLE-PENDING reason=parse detail={e:?} art={art}");
            return None;
        }
    };
    let sequences: Vec<String> = model.sequences.iter().map(|s| s.name.clone()).collect();
    let sprite = super::super::campfade::CampaignFadeSprite {
        art,
        open_path,
        sequences,
        seq_meta: crate::seqreq::MediaSeqMeta::from_model(&model),
    };
    let durations = super::super::campfade::timer_durations(Some(&sprite));
    println!(
        "CAMPAIGN-FADE-ASSEMBLE ok frame={frame_name} art={} open={} bytes={} geosets={} sequences={} dur(0x13/0x15/0x14)={:.3}/{:.3}/{:.3}",
        sprite.art,
        sprite.open_path,
        bytes.len(),
        model.geosets.len(),
        sprite.sequences.len(),
        durations.delay_path_013,
        durations.back_teardown_015,
        durations.mission_tail_014
    );
    Some(sprite)
}
