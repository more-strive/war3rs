//! TEAMCOLOR-W 消费刀（E-0279 增补（SPLAT-EV）A/B/C 消费；世界渲染台账 w44 第㉕轮）。
//!
//! 验收向量＝`evidence/summaries/splat-ev-static.txt` 第 59–65 行（S10 七检；该摘要
//! 无 `##` 节标题、逐行「[PASS] S… 」），预期值全机械解析自该文件（不手抄）；转录
//! 依据＝`evidence/parsers/probe_splat_ev_static.py` §10（不改）。**证据档位＝静态
//! 钉转录（无执行台向量）**——断言与测试名标「静态钉级」。
//!
//! 面：(a) 键匹配替换纯核（材质表视图＋slot_set＋两形门＋MDLX 适配）；(b) 双槽替换
//! 算子＋逐层有效纹理表＋站点表；(c) 灰阶回退改按队色输入（texture_slot 签名）；
//! (d) 逐实例绑定（build_with_team／bind_with_team）。

use std::path::Path;

use war3::model::{Geoset, Material, MaterialLayer, MdlxModel, Texture};
use war3::render::entity_render::{EntityRenderRegistry, ModelResource, PartTexture};
use war3::render::model3d::{ModelMesh, TeamColorMeshInput};
use war3::render::team_colors::player_index as pi;
use war3::render::team_colors::texture_slot as ts;
use war3::render::team_colors::{assemble, SkinBases};
use war3::render::LayerAnimTable;
use war3::world_entities::EntityId;

// ─────────────────────────
// 验收向量机械解析（splat-ev-static.txt S10 第 59–65 行）
// ─────────────────────────

/// 摘要文件定位（测试 crate cwd=workspace 成员目录，向上找仓库根）。
fn summary_text() -> String {
    for root in ["../../", "../../../", "./"] {
        let p = Path::new(root).join("evidence/summaries/splat-ev-static.txt");
        if p.is_file() {
            return std::fs::read_to_string(&p).expect("读摘要");
        }
    }
    panic!("splat-ev-static.txt 不在 ../../evidence/summaries/");
}

/// S10 向量行（1 基行号 59..=65 → 文本行）。
fn s10_lines() -> Vec<String> {
    let text = summary_text();
    let lines: Vec<&str> = text.lines().collect();
    (59..=65)
        .map(|n| lines[n - 1].to_string())
        .collect::<Vec<_>>()
}

/// 摘要行首 "[PASS] S10 " 前缀自证（机械解析前提）。
#[test]
fn s10_vector_lines_are_pass_records() {
    let lines = s10_lines();
    assert_eq!(lines.len(), 7, "S10 七检（第 59–65 行）");
    for (i, line) in lines.iter().enumerate() {
        assert!(
            line.starts_with("[PASS] S10 "),
            "向量第 {} 行非 S10 检查行: {line}",
            59 + i
        );
    }
}

/// 从摘要文本抽 hex 串（0x 前缀形）。
fn hex_tokens(line: &str) -> Vec<String> {
    let bytes = line.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let rest = &line[i..];
        let tok_len = if rest.starts_with("0x") {
            rest[2..]
                .find(|c: char| !c.is_ascii_hexdigit())
                .map_or(rest.len() - 2, |e| e + 2)
        } else {
            0
        };
        if tok_len > 2 {
            out.push(rest[..tok_len].to_string());
            i += tok_len;
        } else {
            i += 1;
        }
    }
    out
}

/// hex token → u32。
fn hex_u32(tok: &str) -> u32 {
    let body = tok.trim_start_matches("0x");
    u32::from_str_radix(body, 16).expect("hex token")
}

/// 第 59 行：FUN_6f186f40 薄壳（[obj+0x20]→6f134530(1,edx=纹理,[ebp+8]=匹配键)）——静态钉级。
#[test]
fn s10_line59_shell_gate_and_dispatch() {
    let line = &s10_lines()[0];
    // 体名 FUN_6f186f40、门字段 0x20、被调 6f134530、栈旗 1 全自该行解析。
    assert!(line.contains("FUN_6f186f40"), "{line}");
    assert!(line.contains("[obj+0x20]→6f134530"), "{line}");
    assert!(line.contains("(1,edx=纹理,[ebp+8]=匹配键)"), "{line}");
    assert_eq!(ts::FN_MATCH_APPLY, 0x6f18_6f40, "施加原语 FUN_6f186f40");
    assert_eq!(ts::MODEL_INNER_GATE_OFF, 0x20, "[obj+0x20] 外体门字段");
    assert_eq!(ts::FN_INNER_DISPATCH, 0x6f13_4530, "内体分派 6f134530");
    // 栈旗 1（A 节：栈{匹配键, 1}——第二栈参常量由该行 (1,… 记号钉）。
    assert_eq!(ts::STACK_FLAG, 1, "栈旗（A 节 栈{{匹配键, 1}}）");
    // player_index 既有常量与 A 节定谳同体（FN_TEXTURE_SLOT_SET 参向勘正后的同一原语）。
    assert_eq!(
        pi::FN_TEXTURE_SLOT_SET,
        ts::FN_MATCH_APPLY,
        "两模块同体标识"
    );
}

/// 第 60 行：门 [model+0x94]&0x10→6f1328c0／else 6f1329b0——静态钉级。
#[test]
fn s10_line60_mode_gate_shapes() {
    let line = &s10_lines()[1];
    assert!(
        line.contains("[model+0x94]&0x10→6f1328c0／else 6f1329b0"),
        "{line}"
    );
    assert_eq!(ts::MODEL_MODE_FLAGS_OFF, 0x94, "[inner+0x94] 模式旗字段");
    assert_eq!(ts::MODE_QUEUE_BIT, 0x10, "bit4 门值");
    assert_eq!(ts::FN_QUEUED_FORM, 0x6f13_28c0, "队列形 6f1328c0");
    assert_eq!(ts::FN_DIRECT_FORM, 0x6f13_29b0, "直写形 6f1329b0");
    // 两形门（bit4 语义与队列冲刷时机未取证——只落门与形名，不解释）。
    assert_eq!(ts::apply_shape(ts::MODE_QUEUE_BIT), ts::ApplyShape::Queued);
    assert_eq!(ts::apply_shape(0), ts::ApplyShape::Direct);
    assert_eq!(
        ts::apply_shape(0xffff_ffef),
        ts::ApplyShape::Direct,
        "bit4 清零＝直写"
    );
    assert_eq!(
        ts::apply_shape(0xffff_ffff),
        ts::ApplyShape::Queued,
        "bit4 置位＝队列"
    );
}

/// 第 61 行：材质表 {count+0xc,base+0x10} 步长 0x2c、ID dword ×2（+0x14/+0x18）——静态钉级。
#[test]
fn s10_line61_material_layout() {
    let line = &s10_lines()[2];
    assert!(line.contains("count+0xc,base+0x10"), "{line}");
    assert!(line.contains("0x2c"), "{line}");
    assert!(line.contains("+0x14/+0x18"), "{line}");
    assert_eq!(ts::MAT_TABLE_COUNT_OFF, 0xc, "材质表 count 偏移");
    assert_eq!(ts::MAT_TABLE_BASE_OFF, 0x10, "材质表 base 偏移");
    assert_eq!(ts::MAT_RECORD_STRIDE, 0x2c, "材质记录步长");
    assert_eq!(
        ts::MAT_RECORD_ID0_OFF,
        0x14,
        "首个 ID dword（直写形匹配键）"
    );
    assert_eq!(
        ts::MAT_RECORD_ID1_OFF,
        0x18,
        "第二 ID dword（队列形扫描；含义未取证）"
    );
    assert_eq!(ts::GEOSET_MAT_TABLE_OFF, 0x38, "[geoset+0x38] 材质表指针");
    assert_eq!(ts::MODEL_GEOSET_COUNT_OFF, 0x2c, "[inner+0x2c] geoset 计数");
    assert_eq!(ts::MODEL_GEOSET_BASE_OFF, 0x30, "[inner+0x30] geoset 指针");
}

/// 第 62 行：ID@+0x14 比较→纹理槽 +0x1c 写（FUN_6f04f200 加引用）——静态钉级。
#[test]
fn s10_line62_write_body() {
    let line = &s10_lines()[3];
    assert!(line.contains("ID@+0x14"), "{line}");
    assert!(line.contains("+0x1c"), "{line}");
    assert!(line.contains("FUN_6f04f200"), "{line}");
    assert_eq!(ts::MAT_RECORD_TEXTURE_OFF, 0x1c, "纹理槽偏移");
    assert_eq!(ts::FN_TEX_ADD_REF, 0x6f04_f200, "加引用原语");
    assert_eq!(ts::FN_WRITE_BODY, 0x6f13_5bf0, "写体 6f135bf0");
    assert_eq!(ts::FN_QUEUED_MATCHER, 0x6f13_2ca0, "队列形匹配器 6f132ca0");
}

/// 第 63 行：FUN_6f186f40 调用 7 站 5 宿主（计数表）——静态钉级。
#[test]
fn s10_line63_call_site_hosts() {
    let line = &s10_lines()[4];
    assert!(line.contains("7 站 5 宿主"), "{line}");
    let detail = line.split("  ").last().expect("计数表在行尾双空格后");
    // 机械解析 [('0x6f336dd0', 2), …] 元组表。
    let mut parsed: Vec<(u32, usize)> = Vec::new();
    let mut body = detail;
    while let Some(a) = body.find("('0x") {
        let end = body[a..].find(')').expect("元组闭合") + a;
        let tup = &body[a + 2..end];
        let mut it = tup.split(", ");
        let addr = hex_u32(it.next().expect("站址").trim_matches('\''));
        let count: usize = it.next().expect("站数").parse().expect("站数数字");
        parsed.push((addr, count));
        body = &body[end + 1..];
    }
    assert_eq!(parsed.len(), 5, "5 宿主");
    assert_eq!(parsed.iter().map(|(_, c)| c).sum::<usize>(), 7, "7 站");
    let pinned: Vec<(u32, usize)> = ts::CALL_SITE_HOSTS.iter().copied().collect();
    assert_eq!(pinned, parsed, "站点表逐元组同值（含顺序）");
    // B 节键族登记（纹理语义不在证据内——只登记不实现）。
    assert_eq!(
        ts::KEY_CLONE_SKIN,
        [0x15, 0x16],
        "FUN_6f336dd0 克隆与皮肤带键"
    );
    assert_eq!(ts::KEY_LOAD_FAMILY, 0x15, "FUN_6f36d230 装载族键");
    assert_eq!(
        ts::KEY_LOAD_1F,
        0x1f,
        "FUN_6f5da930 键（B 节体名；S10 第 63 行宿主回溯记 0x6f5da920）"
    );
}

/// 第 64 行：FUN_6f339390 双槽（TeamColor[0x6fbe6188]→匹配键1／TeamGlow[0x6fbe61a0]→2）——静态钉级。
#[test]
fn s10_line64_dual_slot_keys() {
    let line = &s10_lines()[5];
    assert!(line.contains("TeamColor[0x6fbe6188]→匹配键1"), "{line}");
    assert!(line.contains("TeamGlow[0x6fbe61a0]→2"), "{line}");
    assert_eq!(
        ts::KEY_TEAM_COLOR,
        1,
        "TeamColor 匹配键（MDLX replaceableId 1 背书）"
    );
    assert_eq!(
        ts::KEY_TEAM_GLOW,
        2,
        "TeamGlow 匹配键（MDLX replaceableId 2 背书）"
    );
    assert_eq!(ts::TEAM_COLOR_ARRAY, 0x6fbe_6188, "TeamColor 名数组");
    assert_eq!(ts::TEAM_GLOW_ARRAY, 0x6fbe_61a0, "TeamGlow 名数组");
    // player_index 既有数组常量同值（既有消费链对合）。
    assert_eq!(pi::DAT_TEAM_COLOR_ARRAY, ts::TEAM_COLOR_ARRAY);
    assert_eq!(pi::DAT_TEAM_GLOW_ARRAY, ts::TEAM_GLOW_ARRAY);
    assert_eq!(
        pi::FN_APPLY_TEAM_TEXTURES,
        0x6f33_9390,
        "双槽施加 FUN_6f339390"
    );
}

/// 第 65 行：FUN_6f339390 调用 7 宿主（C 节勘误：较旧读多 0x6f335140）——静态钉级。
#[test]
fn s10_line65_seven_shell_hosts() {
    let line = &s10_lines()[6];
    assert!(line.contains("7 宿主"), "{line}");
    let detail = line.split("  ").last().expect("宿主表在行尾双空格后");
    let parsed: Vec<u32> = hex_tokens(detail).iter().map(|t| hex_u32(t)).collect();
    assert_eq!(parsed.len(), 7, "7 宿主（C 节勘误）");
    let pinned: Vec<u32> = ts::APPLY_SHELL_HOSTS.iter().copied().collect();
    assert_eq!(pinned, parsed, "宿主表逐址同值（含顺序）");
    assert!(
        parsed.contains(&0x6f33_5140),
        "勘误新增宿主 0x6f335140（FUN_6f335e90 邻域）"
    );
    assert!(
        parsed.contains(&0x6f3b_d260),
        "SetUnit 肖像宿主（(d) 引擎形锚）"
    );
    // hex_tokens 对 0x 前缀的机械性自证。
    assert_eq!(hex_tokens("a 0x6f335140 b"), vec!["0x6f335140".to_string()]);
}

// ─────────────────────────
// 消费链环境合成（照搬 battle_upres_e0264 同族构造）
// ─────────────────────────

fn env(count: u32, game: Option<pi::GameStateView>) -> pi::ColorIndexEnv {
    pi::ColorIndexEnv {
        family_count: count,
        teamcolor_panel_current: 0,
        domain_self: 0xA0,
        domain_ally_of_local: 0xA1,
        domain_slot_ge_c: 0xA2,
        domain_other: 0xA3,
        game,
    }
}

fn game(local: u16, slots: &[(u32, i32, u32)], allied: &[(u32, u32)]) -> pi::GameStateView {
    pi::GameStateView {
        local_slot: local,
        slot_records: slots
            .iter()
            .map(|&(s, color, flag)| {
                (
                    s,
                    pi::SlotRecord {
                        color_264: color,
                        local_flag: flag,
                    },
                )
            })
            .collect(),
        alliance_passive: allied.iter().copied().collect(),
    }
}

// ─────────────────────────
// (a) 键匹配替换纯核（静态钉级）
// ─────────────────────────

fn rec(id0: u32, id1: u32, texture: u32) -> ts::MaterialRecord {
    ts::MaterialRecord { id0, id1, texture }
}

/// 直写形：逐 geoset 扫全部记录、id0==键命中即写（+0x1c 纹理槽）；写记录六元组与
/// 加引用/释放计数——静态钉级。
#[test]
fn slot_set_direct_writes_and_counts() {
    let mut table = ts::RuntimeMaterialTable {
        geosets: vec![
            ts::GeosetMaterials {
                records: vec![rec(1, 0, 11), rec(2, 0, 12)],
            },
            ts::GeosetMaterials {
                records: vec![rec(0, 0, 21), rec(1, 0, 22)],
            },
            ts::GeosetMaterials {
                records: vec![rec(3, 0, 31)],
            },
        ],
    };
    let out = ts::slot_set(&mut table, 1, 0xaa, ts::ApplyShape::Direct);
    assert_eq!(out.shape, ts::ApplyShape::Direct);
    // 命中＝(geoset 0, 记录 0) 与 (geoset 1, 记录 1)；无命中 geoset 2 零写。
    assert_eq!(out.writes.len(), 2);
    assert_eq!(
        out.writes[0],
        ts::SlotWrite {
            geoset: 0,
            record: 0,
            old_texture: 11,
            new_texture: 0xaa,
            add_refs: 1,
            releases: 1,
        }
    );
    assert_eq!(
        out.writes[1],
        ts::SlotWrite {
            geoset: 1,
            record: 1,
            old_texture: 22,
            new_texture: 0xaa,
            add_refs: 1,
            releases: 1,
        }
    );
    // 表已就地改写（+0x1c 槽位）。
    assert_eq!(table.geosets[0].records[0].texture, 0xaa);
    assert_eq!(table.geosets[1].records[1].texture, 0xaa);
    assert_eq!(table.geosets[2].records[0].texture, 31, "无命中不动");
    // 队列门空（直写形无 FUN_6f132ca0 门）。
    assert!(out.queued_gates.is_empty());
    // 零旧柄＝不计释放（零柄守卫未取证＝产品口径登记）。
    let mut t2 = ts::RuntimeMaterialTable {
        geosets: vec![ts::GeosetMaterials {
            records: vec![rec(1, 0, 0)],
        }],
    };
    let out2 = ts::slot_set(&mut t2, 1, 0xbb, ts::ApplyShape::Direct);
    assert_eq!(out2.writes[0].releases, 0, "零旧柄释放守卫（登记口径）");
    assert_eq!(out2.writes[0].add_refs, 1);
}

/// 队列形：FUN_6f132ca0 匹配门扫 +0x14/+0x18 两 dword，写体仍只认 +0x14——
/// id1 独命中 geoset 入门集不产写记录——静态钉级。
#[test]
fn slot_set_queued_gate_scans_both_ids() {
    let mut table = ts::RuntimeMaterialTable {
        geosets: vec![
            // id0 独命中：写 + 门。
            ts::GeosetMaterials {
                records: vec![rec(1, 0, 11)],
            },
            // id1 独命中：门命中、写体零写（FUN_6f135bf0 只认 +0x14）。
            ts::GeosetMaterials {
                records: vec![rec(0, 1, 21)],
            },
            // 全不命中。
            ts::GeosetMaterials {
                records: vec![rec(3, 3, 31)],
            },
        ],
    };
    let out = ts::slot_set(&mut table, 1, 0xcc, ts::ApplyShape::Queued);
    assert_eq!(out.shape, ts::ApplyShape::Queued);
    assert_eq!(out.writes.len(), 1, "写体单键匹配——只写 id0 命中记录");
    assert_eq!(out.writes[0].geoset, 0);
    assert_eq!(out.queued_gates, vec![0, 1], "门集含 id1 独命中 geoset");
    assert_eq!(
        table.geosets[1].records[0].texture, 21,
        "id1 命中不触发写体"
    );
    // 直写形下同一形状：id1 独命中既不写也不入门集。
    let mut t2 = ts::RuntimeMaterialTable {
        geosets: vec![ts::GeosetMaterials {
            records: vec![rec(0, 1, 21)],
        }],
    };
    let out2 = ts::slot_set(&mut t2, 1, 0xcc, ts::ApplyShape::Direct);
    assert!(out2.writes.is_empty() && out2.queued_gates.is_empty());
}

/// 外体 [model+0x20] 门与 bit4 形分派（apply_to_model）——静态钉级。
#[test]
fn apply_to_model_gate_and_shape() {
    // 门零（inner None）＝无施加面：空结果。
    let mut no_inner = ts::ModelApplyGate { inner: None };
    let out = ts::apply_to_model(&mut no_inner, 1, 0xff);
    assert!(out.writes.is_empty() && out.queued_gates.is_empty());
    // bit4 置位 → 队列形；清零 → 直写形。
    let mut queued = ts::ModelApplyGate {
        inner: Some(ts::InnerModelBody {
            mode_flags: 0x10,
            table: ts::RuntimeMaterialTable {
                geosets: vec![ts::GeosetMaterials {
                    records: vec![rec(1, 0, 1)],
                }],
            },
        }),
    };
    let out_q = ts::apply_to_model(&mut queued, 1, 0x77);
    assert_eq!(out_q.shape, ts::ApplyShape::Queued);
    assert_eq!(out_q.writes.len(), 1);
    let mut direct = ts::ModelApplyGate {
        inner: Some(ts::InnerModelBody {
            mode_flags: 0,
            table: ts::RuntimeMaterialTable {
                geosets: vec![ts::GeosetMaterials {
                    records: vec![rec(1, 0, 1)],
                }],
            },
        }),
    };
    let out_d = ts::apply_to_model(&mut direct, 1, 0x77);
    assert_eq!(out_d.shape, ts::ApplyShape::Direct);
}

// ─────────────────────────
// (a) MDLX 适配（replaceable=匹配键）
// ─────────────────────────

/// 合成模型：TEXS {常规, TeamColor, TeamGlow, 键域外}×1 材质×1 geoset（层 texture_id 0..3）。
fn synth_team_model() -> MdlxModel {
    let mut m = MdlxModel::default();
    m.textures = vec![
        Texture {
            replaceable: 0,
            path: "Textures\\Base.blp".into(),
            flags: 3,
        },
        Texture {
            replaceable: 1,
            path: String::new(),
            flags: 0,
        },
        Texture {
            replaceable: 2,
            path: String::new(),
            flags: 0,
        },
        // 其余 replaceable 值（站点键域外的例：装载族键 0x15）维持灰阶。
        Texture {
            replaceable: 0x15,
            path: String::new(),
            flags: 0,
        },
    ];
    let layer = |id: u32| MaterialLayer {
        filter_mode: 0,
        shading_flags: 0,
        texture_id: id,
        uv_slot: 0xffff_ffff,
        alpha_u32: 0xffff_ffff,
        alpha_f32: 1.0,
        flipbook: None,
        alpha_track: None,
    };
    m.materials.push(Material {
        priority: 0,
        flags1: 0,
        layers: vec![layer(0), layer(1), layer(2)],
    });
    let mut gs = Geoset::default();
    gs.positions = vec![[0.0; 3]; 3];
    gs.indices = vec![0, 1, 2];
    gs.primitive_types = vec![4];
    gs.primitive_counts = vec![3];
    gs.uv_sets.push(vec![[0.0; 2]; 3]);
    m.geosets.push(gs);
    m
}

/// MDLX 适配：层引用 TEXS 记录的 replaceable＝匹配键（id0）；id1 与 MDLX 字段对应
/// 未取证＝缺省 0——静态钉级。
#[test]
fn mdlx_adapter_layer_keys_and_runtime_table() {
    let model = synth_team_model();
    let keys = ts::mdlx_layer_keys(&model);
    assert_eq!(keys.len(), 1, "逐 geoset");
    assert_eq!(
        keys[0],
        vec![
            ts::MdlxLayerKey {
                replaceable: 0,
                texture_id: 0,
                id1: 0
            },
            ts::MdlxLayerKey {
                replaceable: 1,
                texture_id: 1,
                id1: 0
            },
            ts::MdlxLayerKey {
                replaceable: 2,
                texture_id: 2,
                id1: 0
            },
        ]
    );
    // 引擎形运行期表：texture_id→句柄映射显式闭包。
    let table = ts::runtime_table_from_mdlx(&model, |id| 1000 + id);
    assert_eq!(table.geosets.len(), 1);
    assert_eq!(
        table.geosets[0].records,
        vec![rec(0, 0, 1000), rec(1, 0, 1001), rec(2, 0, 1002)]
    );
    // 键匹配替换闭环：对适配表施加键 1 → replaceable==1 层记录的纹理槽被写。
    let mut table = ts::runtime_table_from_mdlx(&model, |id| 1000 + id);
    let out = ts::slot_set(
        &mut table,
        ts::KEY_TEAM_COLOR,
        0x5aa5,
        ts::ApplyShape::Direct,
    );
    assert_eq!(out.writes.len(), 1);
    assert_eq!(out.writes[0].record, 1, "replaceable==1 的层记录");
    assert_eq!(table.geosets[0].records[1].texture, 0x5aa5);
}

// ─────────────────────────
// (b) 双槽替换算子与逐层有效纹理表
// ─────────────────────────

/// 替换算子：键 1←TeamColor[索引]、键 2←TeamGlow[索引]（名字取自装配）；
/// 与既有 apply_team_textures 名字面同源——静态钉级。
#[test]
fn replacement_operators_dual_keys() {
    let team = assemble(&SkinBases::default());
    // idx=5：本机槽 3 记录在场、其余域 domain_other=5 → 索引 5。
    let mut e = env(16, Some(game(3, &[(3, 9, 0)], &[])));
    e.domain_other = 5;
    let ops = pi::replacement_operators(&team, 5, 0, &e).expect("索引在场");
    assert_eq!(ops[0].key, ts::KEY_TEAM_COLOR, "键 1←TeamColor");
    assert_eq!(ops[0].name, "TeamColor05");
    assert_eq!(ops[1].key, ts::KEY_TEAM_GLOW, "键 2←TeamGlow");
    assert_eq!(ops[1].name, "TeamGlow05");
    // 与既有名字面同源。
    let slots = pi::apply_team_textures(&team, 5, 0, &e).expect("同参应同解析");
    assert_eq!(ops[0].name, slots.team_color);
    assert_eq!(ops[1].name, slots.team_glow);
    // 消费链未定（本机槽记录缺）→ None（与 apply_team_textures 同步）。
    assert!(pi::replacement_operators(&team, 5, 0, &env(16, Some(game(3, &[], &[])))).is_none());
}

/// 逐层有效纹理表：键命中＋有输入 ⇒ 队色纹理；无输入 ⇒ 全层维持——静态钉级。
#[test]
fn effective_layer_textures_with_and_without_input() {
    use pi::LayerEffectiveTexture::{KeepLayer, Replaced};
    let model = synth_team_model();
    let handles = pi::TeamTextureHandles {
        index: 5,
        color: 0x1111,
        glow: 0x2222,
    };
    assert_eq!(
        pi::effective_layer_textures(&model, Some(&handles)),
        vec![vec![
            KeepLayer,
            Replaced {
                key: 1,
                texture: 0x1111
            },
            Replaced {
                key: 2,
                texture: 0x2222
            }
        ]]
    );
    // 无队色输入 ⇒ 全层维持层自身（维持现状）。
    assert_eq!(
        pi::effective_layer_textures(&model, None),
        vec![vec![KeepLayer; 3]]
    );
    // replaceable 值域外（0x15）层维持。
    let mut m2 = synth_team_model();
    m2.materials[0].layers.push(MaterialLayer {
        filter_mode: 0,
        shading_flags: 0,
        texture_id: 3,
        uv_slot: 0xffff_ffff,
        alpha_u32: 0xffff_ffff,
        alpha_f32: 1.0,
        flipbook: None,
        alpha_track: None,
    });
    assert_eq!(
        pi::effective_layer_textures(&m2, Some(&handles))[0][3],
        KeepLayer,
        "键 0x15 纹理语义不在证据内＝维持"
    );
}

// ─────────────────────────
// (c) 灰阶回退改按队色输入
// ─────────────────────────

/// 建网格队色输入：两张队色路径先登记进纹理表（槽 0/1），常规路径随后；对局构造
/// 层动画表＝空表（与 build() 同口径——队色槽经部件槽承载）——静态钉级。
#[test]
fn build_with_team_slots_and_fallback() {
    let model = synth_team_model();
    let color_path = "ReplaceableTextures\\TeamColor\\TeamColor05.blp";
    let glow_path = "ReplaceableTextures\\TeamGlow\\TeamGlow05.blp";
    let with_team = ModelMesh::build_with_team(
        &model,
        &TeamColorMeshInput {
            index: 5,
            color_path: color_path.into(),
            glow_path: glow_path.into(),
        },
    );
    assert_eq!(with_team.parts.len(), 1);
    // 三路径：两张队色先登记（槽 0/1），常规路径随后（槽 2）。
    assert_eq!(with_team.texture_paths.len(), 3);
    assert_eq!(with_team.texture_paths[0], color_path);
    assert_eq!(with_team.texture_paths[1], glow_path);
    assert_eq!(with_team.texture_paths[2], "Textures\\Base.blp");
    // 部件配对层 0=常规路径 → 部件槽 2；层动画表＝空表（对局构造 build() 同口径，
    // 队色槽经部件槽/快照承载——team-facing 部件形见下一测与 (d) 绑定面）。
    assert_eq!(with_team.parts[0].texture_slot, Some(2));
    assert_eq!(
        with_team.layer_anim.texture_slot_of_id(1),
        None,
        "对局构造层表空"
    );
    // 无输入：replaceable 1/2 维持灰阶（None）——旧行为保持、零队色路径登记。
    let plain = ModelMesh::build(&model);
    assert_eq!(plain.texture_paths.len(), 1);
    assert_eq!(plain.texture_paths[0], "Textures\\Base.blp");
    assert_eq!(plain.layer_anim.texture_slot_of_id(1), None);
    assert!(plain.texture_paths.iter().all(|p| !p.contains("TeamColor")));
}

/// 部件配对层 0=replaceable 1 的建网格：部件槽=队色槽；无输入=灰阶回退——静态钉级。
#[test]
fn build_with_team_part_slot_binding() {
    let model = team_facing_model();
    let with_team = ModelMesh::build_with_team(
        &model,
        &TeamColorMeshInput {
            index: 5,
            color_path: TEAM_COLOR_PATH.into(),
            glow_path: TEAM_GLOW_PATH.into(),
        },
    );
    assert_eq!(
        with_team.parts[0].texture_slot,
        Some(0),
        "replaceable 1 层 0→队色槽（槽 0）"
    );
    // 无输入同模型：灰阶回退（E-0235 刀3 旧行为）。
    let plain = ModelMesh::build(&model);
    assert_eq!(plain.parts[0].texture_slot, None, "无输入=灰阶回退");
}

/// LayerAnimTable 直建（KMTF 通道同口径）：registered_slot 同按队色输入换算。
#[test]
fn layer_anim_table_team_input() {
    let model = synth_team_model();
    let team = ts::TeamColorInput {
        index: 3,
        color_slot: 7,
        glow_slot: 9,
    };
    let layer = &model.materials[0].layers[0];
    // 常规路径层建表：TEXS 全表按队色输入换算（id1/id2 直接取输入槽）。
    let mut paths = vec!["Textures\\Base.blp".to_string()];
    let table = LayerAnimTable::build(&model, &[Some(layer)], &mut paths, Some(&team));
    assert_eq!(
        table.texture_slot_of_id(1),
        Some(7),
        "replaceable 1→输入队色槽"
    );
    assert_eq!(
        table.texture_slot_of_id(2),
        Some(9),
        "replaceable 2→输入队辉槽"
    );
    assert_eq!(table.texture_slot_of_id(0), Some(0), "常规路径槽不变");
    let mut paths2 = vec!["Textures\\Base.blp".to_string()];
    let table_none = LayerAnimTable::build(&model, &[Some(layer)], &mut paths2, None);
    assert_eq!(table_none.texture_slot_of_id(1), None, "无输入维持灰阶");
    assert_eq!(table_none.texture_slot_of_id(2), None);
}

// ─────────────────────────
// (d) 逐实例绑定
// ─────────────────────────

/// 部件配对层=replaceable 1 的模型（层 0 移除后层序 [TeamColor, TeamGlow]）。
fn team_facing_model() -> MdlxModel {
    let mut m = synth_team_model();
    m.materials[0].layers.remove(0);
    m
}

const TEAM_COLOR_PATH: &str = "ReplaceableTextures\\TeamColor\\TeamColor05.blp";
const TEAM_GLOW_PATH: &str = "ReplaceableTextures\\TeamGlow\\TeamGlow05.blp";

/// bind_with_team：队色输入烘焙进部件快照（Bound=队色路径）；无输入=灰阶回退——静态钉级。
#[test]
fn bind_with_team_snapshot_paths() {
    let team_model = team_facing_model();
    let mut reg = EntityRenderRegistry::new();
    let refs = [TEAM_COLOR_PATH, TEAM_GLOW_PATH];
    let report = reg
        .bind_with_team(
            EntityId::new(1),
            *b"hfoo",
            ModelResource::Present(team_model.clone()),
            &refs,
            &TeamColorMeshInput {
                index: 5,
                color_path: TEAM_COLOR_PATH.into(),
                glow_path: TEAM_GLOW_PATH.into(),
            },
        )
        .expect("绑定");
    assert_eq!(report.parts, 1);
    // 快照：部件 texture=Bound（队色路径；部件配对层 0=replaceable 1）。
    let snap = reg.snapshot(EntityId::new(1), 0).expect("快照");
    assert_eq!(snap.parts.len(), 1);
    match &snap.parts[0].texture {
        PartTexture::Bound { path, .. } => {
            assert_eq!(path, TEAM_COLOR_PATH, "部件层 0=replaceable 1→队色路径")
        }
        other => panic!("预期 Bound（队色槽），实得 {other:?}"),
    }
    // 无输入同模型：灰阶回退（E-0235 刀3 旧行为保持）。
    reg.destroy(EntityId::new(1)).expect("销毁");
    reg.bind(
        EntityId::new(2),
        *b"hfoo",
        ModelResource::Present(team_model),
        &refs,
    )
    .expect("无队色绑定");
    let snap2 = reg.snapshot(EntityId::new(2), 0).expect("快照");
    assert!(
        matches!(snap2.parts[0].texture, PartTexture::GrayFallback),
        "无队色输入=灰阶回退"
    );
}

/// bind_with_team 队色纹理未供给＝缺失面如实（Missing），不静默回退——静态钉级。
#[test]
fn bind_with_team_missing_supply_reports_missing() {
    let model = team_facing_model();
    let mut reg = EntityRenderRegistry::new();
    reg.bind_with_team(
        EntityId::new(3),
        *b"hfoo",
        ModelResource::Present(model),
        &[],
        &TeamColorMeshInput {
            index: 5,
            color_path: TEAM_COLOR_PATH.into(),
            glow_path: TEAM_GLOW_PATH.into(),
        },
    )
    .expect("绑定（纹理缺失不拒绑定——软记录面）");
    let snap = reg.snapshot(EntityId::new(3), 0).expect("快照");
    match &snap.parts[0].texture {
        PartTexture::Missing { path } => assert_eq!(path, TEAM_COLOR_PATH, "队色路径缺失面"),
        other => panic!("预期 Missing，实得 {other:?}"),
    }
}
