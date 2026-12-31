//! 绑定族：接收会话与渲染资产域 → 装载 → 建树 → 挂 arena（`impl HudRuntime` 分文件承载）。

use super::*;

impl HudRuntime {
    /// 绑定（接收 GameSession + 渲染资产域 → 装载→建树→挂 arena）。
    /// 逐档/逐名缺失进 [`HudBindReport`]；语料根不可用（Game.dll 缺失/
    /// 编译器失败）返 [`HudBindError`]。
    pub fn bind(session: &GameSession, ctx: HudAssetContext) -> Result<Self, HudBindError> {
        // 引擎侧字面依据：Game.dll → DFA + 值面（frameui_e0216 同装载链）。
        let game_path = ctx.install_root.join("Game.dll");
        let game = std::fs::read(&game_path)
            .map_err(|e| HudBindError::Pe(format!("{}：{e}", game_path.display())))?;
        let pe = PeImage::parse(&game).map_err(|e| HudBindError::Pe(format!("{e:?}")))?;
        let dfa = Dfa::from_pe(&pe).map_err(|e| HudBindError::Pe(format!("{e:?}")))?;
        let faces = ValueFaces::from_pe(&pe).map_err(|e| HudBindError::Pe(format!("{e:?}")))?;

        // 覆盖序开档（在场性入报告；缺档如实记录，链上其余档继续）。
        let crypt = CryptTable::new();
        let mut archives = Vec::new();
        let mut report = HudBindReport::default();
        for name in MPQ_CHAIN {
            let path = ctx.install_root.join(name);
            let present = path.exists();
            report.archives_present.push((name, present));
            if present {
                let arc = Archive::open(&path)
                    .map_err(|e| HudBindError::Pe(format!("{name} 打开失败：{e}")))?;
                archives.push((name.to_string(), arc));
            }
        }

        // 裸名纹理解析域（E-0183① 映射链：FDF 裸名→war3skins.txt 键→皮肤
        // 值路径；生效档=链首中〔E-0130：War3Patch.mpq 副本，E-0040 注册
        // 值〕）：war3skins.txt 首中读取 → `assetflow::AssetFlow` 装载
        // （[Skins] 生产者+域门序，既有产品面零重实现）；域门=ctx.skin。
        // 缺档/开流失败=解析域 None（裸名保持缺失上报，不猜补）。
        let mut skins = None;
        let mut skins_bytes = None;
        for (_source, arc) in archives.iter_mut() {
            if let Ok(data) = arc.read_file(&crypt, b"UI\\war3skins.txt") {
                skins_bytes = Some(data);
                break;
            }
        }
        if let Some(bytes) = skins_bytes {
            let paths: Vec<PathBuf> = MPQ_CHAIN
                .iter()
                .map(|n| ctx.install_root.join(n))
                .filter(|p| p.exists())
                .collect();
            if let Ok(mut flow) = crate::assetflow::AssetFlow::open(&paths) {
                flow.install_skins_content(&bytes);
                flow.set_active_skin(ctx.skin.as_deref());
                skins = Some(flow);
            }
        }

        // FDF 域装载：逐档链首中（E-0130 规则行走；缺失记录不致命——
        // 后续建树失败会以原因归因）。
        let mut documents = Vec::new();
        for path in HUD_FDF_DOMAIN {
            let mut hit: Option<(String, Vec<u8>)> = None;
            for (source, arc) in archives.iter_mut() {
                if let Ok(data) = arc.read_file(&crypt, path.as_bytes()) {
                    hit = Some((source.clone(), data));
                    break;
                }
            }
            match hit {
                Some((source, data)) => {
                    let text = String::from_utf8(data)
                        .map_err(|e| HudBindError::Compiler(format!("{path} 非 UTF-8：{e}")))?;
                    let doc = crate::fdf::parse(&text).map_err(|e| {
                        HudBindError::Compiler(format!("{path} 解析失败：{} {}", e.line, e.message))
                    })?;
                    report.fdf_loaded.push(FdfSource {
                        path: (*path).to_string(),
                        source,
                    });
                    documents.push(doc);
                }
                None => report.fdf_missing.push((*path).to_string()),
            }
        }

        // 编译器：一次建表 39 名共用（frameui_e0216 先例）。
        let compiler =
            TreeCompiler::new(documents).map_err(|e| HudBindError::Compiler(e.to_string()))?;

        // 39 名绑定（两遍，序保持 FRAMES 注册表序）：
        // 遍一=顶层声明建树（TreeCompiler::resolved 只含顶层 Frame 声明）→
        // DefNode 投影 → 挂合成根；遍二=嵌套声明名（build 不可达）回 arena
        // 名字查找——其帧实体已随所属顶层帧子树建出（E-0209⑤ 深度1 三名；
        // SimpleBuildTimeIndicator 同名双声明=后建覆盖，未决④）。
        let mut arena = FrameArena::new();
        let hud_root = arena.frame_new(
            None,
            0,
            0,
            crate::fdf::cframe::targets::CFRAME_VT_MAIN,
            crate::fdf::cframe::targets::CFRAME_VT_SUB,
            None, // 工程挂点不占名（模块头声明）
        );
        let source_of_archive = |archive: &str, report: &HudBindReport| -> String {
            report
                .fdf_loaded
                .iter()
                .find(|s| s.path.ends_with(archive))
                .map(|s| s.source.clone())
                .unwrap_or_default()
        };
        let mut slots: Vec<Option<HudFrameBinding>> = Vec::with_capacity(39);
        let mut nested_pending: Vec<usize> = Vec::new();
        for f in crate::hudframes::FRAMES {
            let (archive, _) = crate::hudframes::fdf_archive(f.name)
                .unwrap_or_else(|| panic!("{} 无 FDF 映射（E-0209⑤ 39/39 应命中）", f.name));
            let built = match compiler.build(f.name, &dfa, &faces) {
                Ok(tree) => tree,
                Err(_) => {
                    // 先占位（嵌套声明候选），遍二裁决。
                    slots.push(None);
                    nested_pending.push(slots.len() - 1);
                    continue;
                }
            };
            let def_root = def_node_from_tree(&built, built.root());
            let built_frames = count_def_frames(&def_root);
            // 包装为无名 Layer 折叠容器 → attach_defs 把帧本身挂 hud_root 下
            // （attach_defs 只走 children，直接传帧节点会丢帧自身）。
            let wrapper = DefNode {
                fdf_kind: None,
                name: None,
                children: vec![def_root],
                tree_id: None,
            };
            let ids = arena.attach_defs(hud_root, &wrapper);
            let frame = *ids.last().expect("attach_defs 至少建一帧");
            slots.push(Some(HudFrameBinding {
                name: f.name,
                tree: Some(built),
                frame,
                archive,
                source: source_of_archive(archive, &report),
                built_frames,
                nested: false,
            }));
        }
        // 遍二：嵌套声明名按 arena 名字查找（顶层全建后执行，不依赖 FRAMES 序）。
        for &i in &nested_pending {
            let f = &crate::hudframes::FRAMES[i];
            let (archive, _) = crate::hudframes::fdf_archive(f.name).expect("上面已命中");
            match arena.find_child(f.name) {
                Some(frame) => {
                    // 后代帧数（信息面；不含自身——自身已计入顶层子树）。
                    let built_frames = count_subtree(&arena, frame).saturating_sub(1);
                    slots[i] = Some(HudFrameBinding {
                        name: f.name,
                        tree: None,
                        frame,
                        archive,
                        source: source_of_archive(archive, &report),
                        built_frames,
                        nested: true,
                    });
                }
                None => {
                    let why = format!("非顶层声明且所属顶层帧子树内无此名（嵌套声明解析失败）");
                    report.frames_failed.push((f.name.to_string(), why));
                }
            }
        }
        let mut bindings: Vec<HudFrameBinding> = slots.into_iter().flatten().collect();
        report.frames_bound = bindings.len();
        // arena 总数=合成根+顶层子树帧数（嵌套名的 built_frames 不重复计入）。
        report.arena_frames = 1 + bindings
            .iter()
            .filter(|b| !b.nested)
            .map(|b| b.built_frames)
            .sum::<usize>();
        // DIALOG 背板机制（机制①②③，e0209 消费注记五 定谳；CDialog ctor
        // bd750 子填父形的 bind 期模拟——CDialog 基构五类全族适用，语料
        // 不变量「DIALOG 背板子帧零布局输入」为门）。
        report.dialog_backdrops_applied = apply_dialog_backdrop_mechanism(&mut bindings);

        // simple 族 19 类布局域登记（ctor 侧形状：矩形零承载/+0x54 零清——
        // 类级直证=E-0209② 总表 slot3=0x6f0bd920；刀E SimpleLayoutRuntime
        // 承载，含嵌套声明三名——帧实体已随所属子树建出）。notify_gate
        // 构造初值未证（刀E unresolved_e②）——取 false：不触发未证的
        // 体序④ 额外通知（显式工程选择，不伪造 +0x64≠0 行为）。
        let mut slot3_layout = SimpleLayoutRuntime::new();
        for b in &bindings {
            if let Slot3Route::SimpleFamilyLayout = route_slot3(b.name, SLOT3_CENSUS_EVT) {
                slot3_layout.register(&arena, b.frame, b.name, false);
            }
        }

        // 槽3 派发运行期：只绑 slot55 命名帧（名→偏移有据），且**限定所属
        // 类帧子树**（arena 名表为平面域，跨树同名时不得误绑）；原始无名帧
        // （Timer +0x198/+0x194、Log +0x168、Script +0x16c、Cinematic +0x1b4、
        // Quest +0x17c/+0x18c、Chat +0x198）保持未绑，由调用方显式喂偏移帧。
        let mut slot3_events = Slot3EventRuntime::new();
        for (root_name, slot, frame_name) in [
            (
                "Multiboard",
                Slot3FrameSlot::MultiboardBackdrop,
                "MultiboardBackdrop",
            ),
            (
                "Multiboard",
                Slot3FrameSlot::MultiboardList,
                "MultiboardListContainer",
            ),
            (
                "ChatDialog",
                Slot3FrameSlot::ChatRadio0,
                "ChatPlayerRadioButton",
            ),
            (
                "ChatDialog",
                Slot3FrameSlot::ChatRadio1,
                "ChatAlliesRadioButton",
            ),
            (
                "ChatDialog",
                Slot3FrameSlot::ChatRadio2,
                "ChatObserversRadioButton",
            ),
            (
                "ChatDialog",
                Slot3FrameSlot::ChatRadio3,
                "ChatEveryoneRadioButton",
            ),
            ("ChatDialog", Slot3FrameSlot::ChatMenu, "ChatPlayerMenu"),
            (
                "AllianceSlot",
                Slot3FrameSlot::AllianceUnits,
                "UnitsCheckBox",
            ),
            ("AllianceSlot", Slot3FrameSlot::AllianceGold, "GoldText"),
            ("AllianceSlot", Slot3FrameSlot::AllianceLumber, "LumberText"),
        ] {
            let root = bindings
                .iter()
                .find(|b| b.name == root_name)
                .map(|b| b.frame);
            if let Some(frame) = root.and_then(|r| find_descendant(&arena, r, frame_name)) {
                slot3_events.bind(slot, frame);
            }
        }

        // CEscMenu builds the backdrop separately from the 39-frame HUD table (E-0167④).
        let esc_backdrop = compiler
            .build("EscMenuBackdrop", &dfa, &faces)
            .ok()
            .map(|tree| {
                let wrapper = DefNode {
                    fdf_kind: None,
                    name: None,
                    children: vec![def_node_from_tree(&tree, tree.root())],
                    tree_id: None,
                };
                let frames = arena.attach_defs(hud_root, &wrapper);
                let frame = *frames.last().expect("EscMenuBackdrop root");
                (tree, frame)
            });
        let snapshot = session.hud_snapshot();
        let ui_built = session.lifecycle().ui_built();
        let selection = selection::SelectionRuntime::from_bindings(&bindings);
        let mut rt = HudRuntime {
            ctx,
            snapshot,
            ui_built,
            arena,
            hud_root,
            bindings,
            esc_backdrop,
            upper_multiplayer: false,
            upper_skin: Default::default(),
            indicator: Default::default(),
            quest_view: Default::default(),
            report,
            slot3_layout,
            slot3_events,
            result_variant: None,
            result_code_cache: None,
            world: None,
            selection,
            builtin_commands: Vec::new(),
            archives,
            crypt,
            skins,
            texture_presence: std::collections::HashMap::new(),
            texture_verify_reads: 0,
        };
        // 绑定期显隐初值=按绑定快照相位求值（动态层·层 4 的同一规则；
        // 非 Ending 会话——如装载链尾 WaitWorld——结果屏隐藏位在身）。
        rt.apply_result_visibility();
        // ctor 期初始隐藏成员（CGameUI ctor 直建后随即 vt+0xd0——
        // FIRST_FRAME_CTOR_HIDDEN；与结果屏同一隐藏位承载，独立于相位）。
        rt.apply_ctor_hidden_visibility();
        rt.builtin_commands = rt.load_builtin_commands();
        Ok(rt)
    }
}
