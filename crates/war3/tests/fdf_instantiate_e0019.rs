//! E-0019 帧创建管线消费：FDF 定义装载 → 运行时 FrameTree 桥接验收面。
//!
//! 证据锚：E-0019（管线总图）/E-0173（boot·会话·派发·名字登记）/
//! E-0225（包装三通道·谱系门·重复守卫）/E-0085②④+E-0100（Layer 值域·
//! 字段写面）/E-0168①⑤（Layer/UseXxx 消费链·CTextFrame 包装）/
//! E-0222③（SetPoint 写方）/E-0116（定义树）。断言只对事件/字段/树结构，
//! 不做视觉推断；未证面以事件缺失（不冒充）承载。

mod common;

use std::path::Path;
use war3::fdf::dfa::Dfa;
use war3::fdf::instantiate::scope::{ScopeKind, ScopeLookup, ScopeRegistry};
use war3::fdf::instantiate::{
    AttrEvent, InstantiateError, LoadPipeline, PipelineEvent, RouteDispatch, WrapperOutcome,
};
use war3::fdf::tree::{Definitions, FrameTree, TreeCompiler};
use war3::fdf::value::ValueFaces;
use war3::frametype::FrameTypes;
use war3::mpq::{crypt::CryptTable, Archive};
use war3::pe::PeImage;

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const GAME_DLL_SHA: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

fn engine() -> (Dfa, ValueFaces, Vec<u8>) {
    let bytes = std::fs::read(Path::new(INSTALL).join("Game.dll")).unwrap();
    let sha = common::sha256(&bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>();
    assert_eq!(sha, GAME_DLL_SHA, "目标二进制身份");
    let pe = PeImage::parse(&bytes).unwrap();
    (
        Dfa::from_pe(&pe).unwrap(),
        ValueFaces::from_pe(&pe).unwrap(),
        bytes,
    )
}

fn pipeline(bytes: &[u8]) -> LoadPipeline {
    let pe = PeImage::parse(bytes).unwrap();
    let ft = FrameTypes::parse(&pe).unwrap();
    LoadPipeline::new(&ft).unwrap()
}

fn synthetic(docs: &str) -> (Dfa, ValueFaces, TreeCompiler) {
    let (dfa, faces, _) = engine();
    let docs: Vec<_> = docs
        .split("\n---DOC---\n")
        .map(|d| war3::fdf::parse(d).unwrap())
        .collect();
    (dfa, faces, TreeCompiler::new(docs).unwrap())
}

fn tree_of(compiler: &TreeCompiler, dfa: &Dfa, faces: &ValueFaces, root: &str) -> FrameTree {
    compiler.build(root, dfa, faces).unwrap()
}

/// T1 装载顺序（E-0173 事实①②④）：boot（主表+7 派生）→会话（主表幂等
/// 重建、派生表不动）。
#[test]
fn t1_boot_and_session_order() {
    let (_, _, bytes) = engine();
    let mut p = pipeline(&bytes);
    // boot journal：主表注册在前、7 派生建入在后（注册器体序）。
    let boot: Vec<&PipelineEvent> = p.log().iter().collect();
    assert!(matches!(
        boot[0],
        PipelineEvent::BootMainTableRegistered { types: 33 }
    ));
    let derived: Vec<_> = boot
        .iter()
        .filter_map(|e| match e {
            PipelineEvent::BootDerivedAdded { name, base } => Some((name.clone(), base.clone())),
            _ => None,
        })
        .collect();
    assert_eq!(derived.len(), 7, "E-0173 派生表 7 条");
    assert_eq!(p.variants().derived().len(), 7);
    assert_eq!(p.variants().type_names().len(), 40, "33 主 + 7 派生");
    assert!(derived
        .iter()
        .any(|(n, b)| n.starts_with("GLUE") && b == "BUTTON"));
    // 会话：主表幂等重建（计数 2）、派生表不动。
    p.begin_session();
    assert_eq!(p.variants().main_reg_count(), 2);
    assert_eq!(p.variants().derived().len(), 7);
    assert!(matches!(
        p.log().last(),
        Some(PipelineEvent::SessionMainRebuilt)
    ));
}

/// T2 工厂路由+包装桥接（E-0173 事实③⑤+E-0225 事实②④）。
#[test]
fn t2_route_dispatch_and_wrapper_channels() {
    let (_, _, bytes) = engine();
    let p = pipeline(&bytes);
    // GLUE 变体：派生兜底=基型工厂、type id=基型；位 0x2 → Glue 装入短路。
    let glue = p.route("GLUEBUTTON").unwrap();
    let RouteDispatch::Derived {
        base_index, node, ..
    } = &glue.dispatch
    else {
        panic!("GLUEBUTTON 应走派生兜底")
    };
    assert_eq!(*base_index, 3, "BUTTON=槽 3（type id=基型，E-0173 事实⑤）");
    assert!(
        glue.type_bits.unwrap() & 0x2 != 0,
        "基型掩码位 0x2（FRAME 谱系）"
    );
    assert!(glue.glue_factory.is_some(), "Glue 工厂装 IFD+0x100");
    assert_eq!(glue.wrapper, WrapperOutcome::GlueInstalled(node.factory_va));
    // 主表命中：TEXT → 按型默认包装表[6]=0x6f08edd0（跳板→FUN_6f0a9560
    // CTextFrame，E-0168 事实⑤/E-0225 事实④）。
    let text = p.route("TEXT").unwrap();
    assert!(matches!(
        text.dispatch,
        RouteDispatch::Main { index: 6, .. }
    ));
    assert_eq!(text.wrapper, WrapperOutcome::Default(0x6f08_edd0));
    // 真无默认包装三型（BASE）。
    let base = p.route("BASE").unwrap();
    assert_eq!(base.wrapper, WrapperOutcome::NoneNoDefault);
    // 轮3 全 miss。
    match p.route("NOT_A_TYPE") {
        Err(InstantiateError::UnrecognizedType { type_name, .. }) => {
            assert_eq!(type_name, "NOT_A_TYPE")
        }
        other => panic!("期望 Unrecognized，得 {other:?}"),
    }
    // SIMPLE 谱系（位 0x8000000）：SIMPLESTATUSBAR 位 0x2 缺 → 不装 Glue，
    // 包装走默认表续段（运行时 id 37 值非零）。
    let ssb = p.route("SIMPLESTATUSBAR").unwrap();
    assert!(ssb.glue_factory.is_none());
    assert_ne!(ssb.wrapper, WrapperOutcome::NoneNoDefault);
}

/// T3 属性环+字段写（E-0073 谱系门+E-0225⑥ 守卫+E-0085④ 写面）。
#[test]
fn t3_attribute_ring_field_writes() {
    let docs = concat!(
        "Frame \"BACKDROP\" \"B1\" {\n",
        "    Width 0.35,\n",
        "    Height 0.2,\n",
        "    Alpha 0.5,\n",
        "    SetPoint TOPLEFT, \"Parent\", TOPLEFT, 0.0, 0.0,\n",
        "}\n",
    );
    let (dfa, faces, compiler) = synthetic(docs);
    let tree = tree_of(&compiler, &dfa, &faces, "B1");
    let (_, _, bytes) = engine();
    let mut p = pipeline(&bytes);
    p.begin_session();
    let mut scope = ScopeRegistry::new("UI/FrameDef/Glue/Test");
    let root = p.instantiate(&tree, &mut scope).unwrap();
    let rt = p.runtime(root).unwrap();
    // Alpha：Backdrop 面 bit8 → 旗标 +0x50|=8、值槽 +0x9c=0.5（E-0085④）。
    assert_eq!(rt.fields.flag(0x50) & 0x8, 0x8);
    assert_eq!(rt.fields.f32_at(0x9c), Some(0.5));
    // Width/Height：双 setter 多名共体 → Ambiguous 只记不写（档头沿留）。
    assert!(p.log().iter().any(|e| matches!(
        e,
        PipelineEvent::Attr(AttrEvent::AmbiguousSlot { attr, .. }) if attr == "Width"
    )));
    assert_eq!(rt.fields.value(0x84), None);
    assert_eq!(rt.fields.value(0x88), None);
    // SetPoint：守卫放行（valB=1 可重复）+槽写入事件。
    assert!(p
        .log()
        .iter()
        .any(|e| matches!(e, PipelineEvent::AnchorWritten { .. })));
    // 重复违例面（FUN_6f07fa10）：守卫触发面=**原始块条目**——施加层
    //（fdf::apply）已把同块同名静默合并（宿主胜，E-0088 产品面），故管线
    // journal 不再见到重复；守卫以 AttrRing 单元面承载（分层事实注记入档）。
    // BACKDROP（槽 7）谱系掩码取静态表（ring 单元面，无需引擎件）。
    let bits = war3::fdf::registry::factory_targets::row_mask(
        &war3::fdf::registry::factory_targets::TYPE_CTOR_ROWS[7],
    );
    let mut ring = war3::fdf::instantiate::AttrRing::new(bits, None);
    let mut fields = war3::fdf::instantiate::ObjectFields::new();
    let v1 = war3::fdf::Value::Num("0.5".into());
    let v2 = war3::fdf::Value::Num("0.9".into());
    let e1 = ring.apply("Alpha", std::slice::from_ref(&v1), &mut fields);
    assert!(matches!(e1[0], AttrEvent::Applied { .. }));
    let e2 = ring.apply("Alpha", std::slice::from_ref(&v2), &mut fields);
    assert!(matches!(
        e2[0],
        AttrEvent::DuplicateRejected { ref attr, .. } if attr == "Alpha"
    ));
    assert_eq!(fields.f32_at(0x9c), Some(0.5), "违例不覆写");
    // 谱系门：SIMPLEFRAME 型收 TEXT 谱系专属属性 → FilteredBySpectrum
    //（FontHeight 注册行 bit 6=TEXT；SIMPLE 谱系掩码无位 6——Alpha 因
    // 双注册行〔bit 1 FRAME 谱系+bit 27 SIMPLE 谱系〕在两族都过门，不作
    // 过滤样本）。
    let docs3 = concat!(
        "Frame \"SIMPLEFRAME\" \"S1\" {\n",
        "    FontHeight 0.013,\n",
        "}\n",
    );
    let (dfa, faces, compiler) = synthetic(docs3);
    let tree = tree_of(&compiler, &dfa, &faces, "S1");
    let mut scope = ScopeRegistry::new("UI/FrameDef/Glue/Test");
    let root = p.instantiate(&tree, &mut scope).unwrap();
    assert!(p.log().iter().any(|e| matches!(
        e,
        PipelineEvent::Attr(AttrEvent::FilteredBySpectrum { attr, .. }) if attr == "FontHeight"
    )));
    assert_eq!(p.runtime(root).unwrap().fields.value(0x194), None);
}

/// T4 Layer/UseTexture/UseString+装配消费（E-0085② Layer 值域+E-0168①）。
#[test]
fn t4_layer_scope_bands_and_assembly() {
    let docs = concat!(
        "Frame \"FRAME\" \"Host\" {\n",
        "    Layer \"BACKGROUND\" {\n",
        "        UseString \"OK_TEXT\",\n",
        "        UseString \"OTHER\",\n",
        "    }\n",
        "    Layer \"ARTWORK\" {\n",
        "        UseString \"/abs/OK_TEXT\",\n",
        "    }\n",
        "    Layer \"5\" {\n",
        "    }\n",
        "}\n",
    );
    let (dfa, faces, compiler) = synthetic(docs);
    let tree = tree_of(&compiler, &dfa, &faces, "Host");
    let (_, _, bytes) = engine();
    let mut p = pipeline(&bytes);
    let mut scope = ScopeRegistry::new("UI/FrameDef/Glue/Sub/Host");
    // 父域上爬命中素材：OK_TEXT 登记在两级之上（Sub/Host → Sub → Glue 命中）。
    scope.register_string("UI/FrameDef/Glue/OK_TEXT", "爬域文案");
    scope.register_string("/abs/OK_TEXT", "绝对键文案");
    let root = p.instantiate(&tree, &mut scope).unwrap();
    let rt = p.runtime(root).unwrap();
    // 层号=末次 Layer 块头写入（`FUN_6f075c60` 写后无复位体——块头写方
    // 语义承载）：BACKGROUND=0 → ARTWORK=2 → 超域警告不改。
    assert_eq!(rt.layer_value, Some(2));
    // 命中两条（爬域+绝对形），miss 不入带。
    assert_eq!(rt.bands.strings().len(), 2);
    // miss → 错误面事件+跳过（E-0168①）。
    assert!(p.log().iter().any(|e| matches!(
        e,
        PipelineEvent::ScopeMiss {
            kind: "string",
            name,
            ..
        } if name == "OTHER"
    )));
    // ARTWORK=2：绝对形 /abs/OK_TEXT 直查命中。
    assert!(p.log().iter().any(|e| matches!(
        e,
        PipelineEvent::ScopeStringResolved { layer: 2, key, .. } if key == "/abs/OK_TEXT"
    )));
    // 超域层名（INT 形 5 > 4）→ 警告面。
    assert!(p
        .log()
        .iter()
        .any(|e| matches!(e, PipelineEvent::LayerValueInvalid { .. })));
    // 装配期：逐层消费先 layer 0 后 layer 2（FUN_6f0961f0 双循环序）。
    p.assemble(root, &scope);
    let applied: Vec<_> = p
        .log()
        .iter()
        .filter_map(|e| match e {
            PipelineEvent::TextApplied { layer, value, .. } => Some((*layer, value.clone())),
            _ => None,
        })
        .collect();
    assert_eq!(
        applied,
        vec![(0, "爬域文案".to_owned()), (2, "绝对键文案".to_owned())]
    );
}

/// T5 SetPoint 写方（E-0222③）：from 槽写入、同 from 后写者胜、锚名解析两面。
#[test]
fn t5_setpoint_writer_semantics() {
    let docs = concat!(
        "Frame \"FRAME\" \"Anchored\" {\n",
        "    SetPoint TOPLEFT, \"Ghost1\", BOTTOMRIGHT, 0.1, 0.2,\n",
        "    SetPoint TOPLEFT, \"Target\", TOPRIGHT, 0.3, 0.4,\n",
        "    SetPoint BOTTOM, \"Ghost2\", TOP, 0.0, 0.0,\n",
        "}\n",
        "Frame \"FRAME\" \"Target\" {\n",
        "}\n",
    );
    let (dfa, faces, compiler) = synthetic(docs);
    let tree = tree_of(&compiler, &dfa, &faces, "Anchored");
    let root_node = tree.node(tree.root()).unwrap();
    let (_, _, bytes) = engine();
    let mut p = pipeline(&bytes);
    let mut scope = ScopeRegistry::new("UI/Test");
    // 目标帧以纯代码建帧+登记（E-0024 前向引用=装配期解析承载）。
    let t1 = p.arena_mut().frame_new(None, 0, 0, 0, 0, Some("Target"));
    p.arena_mut().register_child_name("Target", t1);
    let root = p.instantiate(&tree, &mut scope).unwrap();
    let rt = p.runtime(root).unwrap();
    // 期望值取定义树自身解析（锚槽号=self-consistent，避免测试内猜槽表）。
    let points = &root_node.layout.points;
    assert_eq!(points.len(), 3, "SetPoint valB=1 可重复全放行");
    let last_tl = points
        .iter()
        .rev()
        .find(|sp| sp.anchor_from == points[0].anchor_from)
        .unwrap();
    let slots = rt.anchor_slots();
    let w = slots[last_tl.anchor_from].expect("TOPLEFT 槽有锚");
    // 同 from 后写者胜（bd8a0 旧锚注销覆写）+y 原样零翻转+to=第二锚。
    assert_eq!(w.name, "Target");
    assert_eq!(w.x, 0.3);
    assert_eq!(w.y, 0.4);
    assert_eq!(w.anchor_to as usize, last_tl.anchor_to);
    // 独立槽（BOTTOM）同样入表。
    let bottom = points.iter().rev().find(|sp| sp.name == "Ghost2").unwrap();
    assert!(slots[bottom.anchor_from].is_some());
    p.assemble(root, &scope);
    // 命中+miss 两面。
    assert!(p.log().iter().any(|e| matches!(
        e,
        PipelineEvent::AnchorBound {
            slot,
            name,
            relative,
            ..
        } if *slot == last_tl.anchor_from && name == "Target" && *relative == t1.0
    )));
    assert!(p.log().iter().any(|e| matches!(
        e,
        PipelineEvent::AnchorNameMiss { name, .. } if name == "Ghost2"
    )));
    let rt = p.runtime(root).unwrap();
    assert!(
        rt.anchor_slots()[bottom.anchor_from]
            .unwrap()
            .relative
            .is_none(),
        "miss 不回填"
    );
}

/// T6 真档端到端（war3.mpq 66 档→施加树→运行时帧；E-0019 管线总图收口）。
#[test]
fn t6_corpus_end_to_end_main_menu() {
    let (dfa, faces, bytes) = engine();
    let crypt = CryptTable::new();
    let mut archive = Archive::open(&Path::new(INSTALL).join("war3.mpq")).unwrap();
    let toc = archive
        .read_file(&crypt, b"UI\\FrameDef\\FrameDef.toc")
        .unwrap();
    let mut paths: Vec<String> = std::str::from_utf8(&toc)
        .unwrap()
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    assert_eq!(paths.len(), 63);
    paths.extend(
        [
            "UI\\FrameDef\\Glue\\StandardTemplates.fdf",
            "UI\\FrameDef\\UI\\EscMenuTemplates.fdf",
            "UI\\FrameDef\\Glue\\BattleNetTemplates.fdf",
        ]
        .map(str::to_owned),
    );
    let defs = Definitions::from_archive(&mut archive, &crypt, &paths).unwrap();
    let compiler = defs.compiler().unwrap();
    let tree = tree_of(&compiler, &dfa, &faces, "MainMenuFrame");
    let mut p = pipeline(&bytes);
    p.begin_session();
    let mut scope = ScopeRegistry::new("UI/FrameDef/Glue/MainMenu");
    let root = p.instantiate(&tree, &mut scope).unwrap();
    // 名字登记面：根与全部具名子帧可查（E-0173 事实⑥）。
    assert_eq!(p.arena().find_child("MainMenuFrame"), Some(root));
    let named_children = tree
        .nodes()
        .iter()
        .filter(|n| n.name.is_some() && n.id != tree.root())
        .count();
    assert!(
        named_children >= 10,
        "主菜单子帧规模（实测 {named_children}）"
    );
    for node in tree.nodes() {
        if let Some(name) = &node.name {
            let id = p
                .arena()
                .find_child(name)
                .unwrap_or_else(|| panic!("名字登记缺位：{name}"));
            assert!(p.arena().alive(id));
        }
    }
    // 属性环：语料面零未知名/零重复违例（原版 66 档全过解析的守卫面）。
    assert!(
        p.log().iter().all(|e| !matches!(
            e,
            PipelineEvent::Attr(AttrEvent::UnknownName { .. })
                | PipelineEvent::Attr(AttrEvent::DuplicateRejected { .. })
        )),
        "语料守卫面：{:?}",
        p.log()
            .iter()
            .filter(|e| matches!(
                e,
                PipelineEvent::Attr(AttrEvent::UnknownName { .. })
                    | PipelineEvent::Attr(AttrEvent::DuplicateRejected { .. })
            ))
            .collect::<Vec<_>>()
    );
    // 装配全树（锚解析+逐层消费）；字段写面/锚写面事件规模。
    p.assemble(root, &scope);
    let applied = p
        .log()
        .iter()
        .filter(|e| matches!(e, PipelineEvent::Attr(AttrEvent::Applied { .. })))
        .count();
    assert!(applied >= 5, "字段写面事件规模（实测 {applied}）");
    assert!(p
        .log()
        .iter()
        .any(|e| matches!(e, PipelineEvent::AnchorWritten { .. })));
}

/// T7 TEXT 型：CTextFrame 包装路由+Text→intern 槽（E-0168⑤+E-0085④）。
#[test]
fn t7_text_frame_intern() {
    let docs = concat!(
        "StringList {\n",
        "    GREETING \"欢迎\",\n",
        "}\n",
        "Frame \"TEXT\" \"T1\" {\n",
        "    Text \"GREETING\",\n",
        "}\n",
    );
    let (dfa, faces, compiler) = synthetic(docs);
    let tree = tree_of(&compiler, &dfa, &faces, "T1");
    let (_, _, bytes) = engine();
    let mut p = pipeline(&bytes);
    let mut scope = ScopeRegistry::new("UI/Test");
    let root = p.instantiate(&tree, &mut scope).unwrap();
    let rt = p.runtime(root).unwrap();
    // Text 属性 → StringDomain 解析文案 intern 落 +0x1e8（E-0111+E-0085④）。
    assert_eq!(
        rt.fields.value(0x1e8).and_then(|v| v.as_str()),
        Some("欢迎")
    );
    assert_eq!(rt.text.as_ref().map(|t| t.value.as_str()), Some("欢迎"));
    // 包装路由=默认表[6]（CTextFrame 跳板）。
    assert_eq!(rt.plan.wrapper, WrapperOutcome::Default(0x6f08_edd0));
}

/// T8 模板元素：具名 String 登记+自动入层（E-0168① 登记面+推点恰 2）。
#[test]
fn t8_element_registration_and_auto_enter() {
    let docs = concat!(
        "Frame \"FRAME\" \"Host2\" {\n",
        "    String \"S_LABEL\" {\n",
        "        Text \"标签\",\n",
        "    }\n",
        "    Layer \"ARTWORK\" {\n",
        "        String \"S_IN_LAYER\" {\n",
        "            Text \"层内\",\n",
        "        }\n",
        "    }\n",
        "}\n",
    );
    let (dfa, faces, compiler) = synthetic(docs);
    let tree = tree_of(&compiler, &dfa, &faces, "Host2");
    let (_, _, bytes) = engine();
    let mut p = pipeline(&bytes);
    let mut scope = ScopeRegistry::new("UI/Test");
    let root = p.instantiate(&tree, &mut scope).unwrap();
    // 具名 String：scope 登记（BLOCK_FONT 形）。
    assert_eq!(scope.string_count(), 2);
    assert!(matches!(
        scope.lookup(ScopeKind::String, "S_LABEL"),
        ScopeLookup::Hit { .. }
    ));
    let rt = p.runtime(root).unwrap();
    // S_LABEL 入层 0（宿主缺省层=0）；Layer ARTWORK 块内 S_IN_LAYER 入层 2
    //（+0x24 门语义未证=恒推承载，事件面记录层号）。
    assert_eq!(rt.bands.strings().len(), 2);
    let layers: Vec<i32> = rt.bands.strings().iter().map(|r| r.layer).collect();
    assert!(layers.contains(&0) && layers.contains(&2));
    assert!(p.log().iter().any(|e| matches!(
        e,
        PipelineEvent::StringAutoEntered { layer: 2, name, .. } if name == "S_IN_LAYER"
    )));
    // 装配期文本施加带值（FUN_6f095df0 置渲染文本模型面）。
    p.assemble(root, &scope);
    assert!(p.log().iter().any(|e| matches!(
        e,
        PipelineEvent::TextApplied { value, .. } if value == "层内"
    )));
}
