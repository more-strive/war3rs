# OVL-FP-SWITCH-W'' from_map_file 覆盖源切换落码窗任务记录（实取 battle 台账 R334＝任务书预取 R333 被并行窗 WSIM-EV35 29033fc1 先落库占用〔其开工实读前沿 R332 顺延取号零撞号〕＝按「先落库保号、后到让号」让号，台账末节现读 R333 顺延取号 R334 零撞号；LF）

## 目标

消费 OVL-FP-SLK-EV2（R331，c1382587 落库）沿留移交②＝**from_map_file 覆盖源切换接线窗**（R330 沿留②指针兑现；前置取证①＝R331 footprint 位图 SLK 列对应面已闭）。按 R331 §5 消费结论落码：引擎装载期/生成期不产生 SLK 驱动的放置位图——overlay 覆盖字节唯运行期计数平面（FUN_6f712f50 类 2/4，维缺省 1×1〔站 0x6f74d627〕）与平面 8 清写（uVar5=0）；from_map_file 覆盖源自 R314 ground14 色洗面切换为**引擎装载期空覆盖面**（装载基态=全零＝OVL-BUCKET-EV §3 K＋E-0298 事实⑧「ctx+0x17c 显示网格无装载期填充站」穷尽级负结论＋四期 Q 两域分立〔wpm=路径查询域 host+0x238、显示=plane0 截记两机制〕）。

## 证据 ID 与依赖（查库命中即引零重证）

- E-0298 增补三 §1/§3/§5⑦（R331 定谳面＝SLK 列负结论＋唯一 setter 死码＋桶 16 数据面双通道空）＋E-0298 事实⑥⑦⑧＋四期 O/P/Q（两域分立）
- OVL-BUCKET-EV §3 K（装载期 ctx+0x17c 全零反事实）＋§3 rec0 误绑定谳（桶 16 装载期泛滥根因维持零翻案）
- E-0252 事实②④（覆盖 dword 网格/桶判别/桶 16 钉值 0x80→0x10）＋E-0234 档 1/2（α表 {0x40,0x80,0xc0,0xff}=SRC_ALPHA 混合权威）
- R330 消费注记边界③（切换接线点在档＋钉值守门「本套件钉值随切换同步改钉」）＋R330 gpu.rs 投影面/混合公式（gpu_projection_face_pixel_stat 实证形）
- R314（ground14 色洗源＝被切换退役面）＋R305（装载期空前例形）＋R291（α 混合管线）
- 在库 join：CAM-OVLSRC/OVLFIX/OVLEMPTY/CLASSARG/OVLDOMAIN/WATERROW/WATERDEPTH 系定谳节＋ev52/ev57 系 raw＝零新 REA job 零新 E-ID

## 资源/REA 依赖

零 REA job（纯在库消费）；语料 war3.mpq（(2)BootyBay.w3m 提取——geoset 套件 TEMP 根直写被拦 code 5 环境面＝本窗改子目录写后真跑）；WARP 离屏（像素统计）。

## 实现范围（五件落码＋四件账目）

1. `crates/war3/src/render/terrain_overlay/mesh.rs`＝from_map_file 覆盖字节源切换：ground14 低 nibble 色洗环退役→装载期空覆盖（`vec![0; subgrid]` 经 from_coverage 共享尾＝装载基态全零引擎面）；结构面（w3e/origin/z 模型/子格域）原样承载；模块文档对齐（R314 洗面退役＋R331 §5 定谳消费＋放置域=from_coverage）。
2. `crates/war3/tests/render_terrain_overlay_placement.rs`＝钉值守门改钉：`from_map_file_coverage_source_pin_ground14`→`from_map_file_engine_load_state_pin`（引擎装载期空面钉：index_count==0＋subgrid/origin 承载）；套件头注 5 条目同步。
3. `crates/war3/tests/render_terrain_geoset_e0300.rs`＝`frame3d_geoset_under_real_overlay` 改形（R330 交接「overlaid>0 断言依赖现源」清账）：①TEMP 根直写→子目录（placement 套件同形＝code 5 环境护栏对齐）②from_map_file 断言=引擎装载期空面③覆盖承载=OverlayPlacementState 戳记块（write_coverage_tile 桶 16 域）→from_coverage④oracle=混合公式形（R291 α表/E-234 档1/2＋R330 GPU 投影面实证式：RGB=(c·a+dst·(255−a))/255、A=a+dst_a·(255−a)/255，±1 容差）——旧「直接覆写」oracle 形＝wgpu 漂移红族同因（composite 红族已档既有面本窗零触碰）。
4. `crates/war3/src/bin/game_client/headless.rs`＝空覆盖面护栏：index_count==0→不构建覆盖层管线（空计划=NoTextures 结构化拒域）＋结构化行显式降级；投影面构造原样。
5. `crates/war3/src/bin/game_client/world_build.rs`＝2.5b 陈旧注释对齐（「wpm 装载字节源」→装载期空引擎面＋放置域接线点）；SCENE-OVERLINE 行为零变化。

账目：docs/evidence/e0298.md 消费注记二（BLOBFILE CRLF）＋.zcode/plans/battle-parity-ledger.md R334 节（BLOBFILE）＋docs/tracks/tr-battle.md 前沿行 R334（BLOBFILE）＋本件（LF）。

## 避雷遵守

windowed.rs/terrain.rs/terrain_geoset_gpu.rs/world_entry.rs＝CAM 窗域零触碰（windowed 恒不构建 overlay GPU＝接线零需求实证）；compiler 系零触碰；e0340/e0250/WSIM-EV35 battle 面零触碰；menu/tr-render/EVIDENCE/TRACKS 零触碰；soundinfo 零触碰；War3.exe 未启动未 attach；零视觉判读（离屏读数=像素统计）。

## 验证（定向；全量未跑〔多窗口令 2026-12-05〕）

班中 HEAD 前移一笔 29033fc1＝WSIM-EV35 R333 落库（其账目零涉本窗触及五件＝纯 docs/evidence 面，撞号源）＝验证基线随迁。

- `cargo check -p war3 --lib --features render` EXIT=0（8.39s）；`cargo check -p war3 --bin game_client --features render` EXIT=0（1.00s）
- `render_terrain_overlay_placement` **8/8**（新钉 `from_map_file_engine_load_state_pin` 真跑＝真图装载期空面断言绿）
- `render_terrain_geoset_e0300` **5/6**＝改形件 `frame3d_geoset_under_real_overlay` 本机**首跑真 PASS**（GEOSET-REPRO placement-stamp 768x384 stamped=16 w3e_sha256=`3e7529c3…`＝E-0249 在档钉值互证；此前本机 TEMP 根写拒静默 skip）；唯一红=`frame3d_geoset_layer_composite_and_overlay_order`＝R322/R330/R332 已档既有红族（wgpu 漂移面）零变化非本窗
- 同域回归红族全对齐既有基线：wpm e0298 6/8（2F=TEMP 根写拒已档环境面，panic 在提取写盘未触及本窗代码）＋e0282 7/8（1F=R322 已档）＋block e0299 9/12（3F=R330 stash 隔离已档）＋geoset_band2 6/8（2F=改码前 HEAD 态实测既有）
- 相机系（R314 验证集）零回归：camera_tick 10/10＋battle_camera_fog 6/6＋game_camera_render 3/3
- rustfmt 触及五件 --check CLEAN（headless/geoset 两件落盘修形后复检幂等）
- 行尾守恒：触及五件 `git ls-files --eol` i/lf 全保持；mesh.rs w/crlf=autocrlf 检出形（blob LF 提交归一不变）；共享档增量按 blob 形构造（台账/tr-battle 纯 LF、e0298 纯 CRLF）前缀 intact

## 未决项

1. **放置域覆盖生产端接线**＝运行期戳记驱动 OverlayPlacementState→from_coverage 的对局呈现链（运行期面＝他机运行期窗；本窗只落装载域源语义与放置域构造消费面）
2. windowed.rs 同形投影接线点（CAM 窗域）＝R330 沿留⑥原样接转
3. geoset 套件共享 map_file helper 与 wpm/source 套件 TEMP 根写拒环境面（three_maps 系 skip＝域窗按需；本窗仅改形件局部子目录化）
4. composite 红族（`frame3d_geoset_layer_composite_and_overlay_order` 直接覆写 oracle vs α 混合实际）归 wgpu 漂移面域窗原样
5. FUN_6f712f50 体级伪码＋类 2/4 臂 arg 映射（R330 边界②）沿留原样
