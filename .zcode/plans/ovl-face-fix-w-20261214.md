# OVL-FACE-FIX-W overlay 放置域承载/深度域接线修复窗任务记录（实取 battle 台账 R330＝任务书预取 R328 班中被 R327/R328/R329 三窗先落库占用＝三度让号改号；LF）

## 目标
消费两轮沿留首选修复面（用户报障「地面观感」链续）：
1. R304 CAM-PLACEMENT-W 修复契约／R305 CAM-OVLEMPTY-W 沿留①（台账现文；任务书原书「R305 CAM-PLACEMENT-W」号位漂移＝R304=PLACEMENT/R305=OVLEMPTY 以台账现文为准）：**OverlayFace 放置域承载落码＝write_coverage_tile API 声明**（R305 沿留①原文「footprint pathing 位图 SLK 列对应面取证＋write_coverage_tile API 声明」的落码半）。
2. R322 CAM-WATERDEPTH-W 沿留①：**overlay 带真实投影接线（深度域 reopening）**——overlay 侧（本窗文件域）；textured/diagnostic 侧不在本窗文件域（terrain_textured.rs/terrain_gpu.rs），登记沿留。

## 证据 ID（查库先行·全部在库零新证）
- **E-0298**（e0298.md）：事实⑥⑦（wpm 位映射/读方折叠 FUN_6f726960/写方 FUN_6f737a70 首个 gate 命中平面整字节替换）；事实⑧（写方调用域负结果＝FUN_6f737a70 恰两站）；四期 O/P/Q（两域分立）；OVL-BUCKET-EV 增补 §1–§5（gate 透传勘误候选＝gate=0xffffffff 全四平面@0x6f717a70 站；桶 16 泛滥根因＝rec0 误绑退役；§3 K 引擎反事实＝装载期 ctx+0x17c 全零→空桶组；§5 FUN_6f7251e0 桶→纹理按桶值索引）；增补二（FUN_6f73cdd0 面 OR/CLEAR 原语在档）。
- **E-0249**（e0249.md 45 行）：FUN_6f74e120 footprint 标记体摘要（32.0 子格域戳记，DAT_6fb6a724=0x42000000=32.0；FUN_6f7203a0 戳记值域；FUN_6f742780 脏区标记）。
- **E-0252**（e0252.md 事实②③）：覆盖网格 ctx+0x17c 4B/子格 dword；计数器网格 ctx+0x18c 8B/子格 u64=6×5-bit（DAT_6fa58360 六行 {mask,shift,flag}={(0x1f,0,0x1),(0x3e0,5,0x4),(0x7c00,10,0x2),(0xf8000,15,0x10),(0x1f00000,20,0x20),(0x3e00000,25,0x40)}）；**FUN_6f712f50=计数增减（5-bit 饱和 0x1f）+字节装配 fold&0x88|非零行 flag→FUN_6f737a70 落格**；桶选择（bit7→桶 16；常规支 {bit0→4,bit1→2,bit2→1,bit3→8} 位组合=桶 0..15；替代支 bit5→17/19、bit4→18）。
- **R304 ev32-a raw**（evidence/raw/out-20261213052230-ev32-a-writers-pjsk.json 在库）：FUN_6f74e120 全伪码 4,376B＝本窗放置写语义直接依据：类 local_2c∈{2,4,8}（vt+0x150≠0→2；+0x84 bit10 0x400→8；否则 4）；类 8→FUN_6f737a70(x,y,gate=8, val)（val=活∧类8∧+0x17c≠0∧pathing 字节非零→戳记|0x80，否则 0＝清平面）；类 2/4→FUN_6f712f50(x,y,类,戳记,活死)；footprint 高维≠0→附加 FUN_6f712f50(x,y,2,0x40,活死)。
- **E-0300 增补十 A/B**（e0300.md 2202–2262）：设备态六位机位（base=0x7f/极性 base&~record&bit；bit2=DepthFunc LEQUAL/ALWAYS、bit3=DepthMask；投影 pass record=0→LEQUAL+写开）；E-0268 面②四段序 ①→③（覆盖层与地面带同 pass）。
- **E-0323/E-0254**（headless 相机域既有接线＝game_camera::from_state→write_view_proj 同源形，ground/water 已接）。

## 资源/REA 依赖
零 REA job 零新 E-ID（写码窗纪律）；语料 MPQ 直读走既有测试通道（corpus 三图 BootyBay/IceCrown/Forestwalk）。

## 未决项（登记，不猜）
1. **footprint 位图 SLK 列对应面取证**（R304/R305 沿留）＝引擎侧问题（FUN_6f74e120 param_1+0x180 位图的装载源列），需 REA 取证窗；本窗 API 以显式入参承载（stamp/pathing_nonzero 调用方供给）。
2. **FUN_6f712f50 体级伪码未在库**（e0252 事实②1 摘要级）：arg3/arg4 角色两读冲突（R304 摘要「类,alpha」vs e0252「param_4 选行 flag」）＝本窗计数器路径按 flag 选行承载＋回写 gate 未逐＝plane0 落格产品声明（精确平面域归其体取证沿留）。
3. **类 2/4 计数路径 arg 映射**（(类,戳记,活死) 到 (row_flag,val,inc) 的引擎映射）＝随未决 2 沿留；本窗 footprint_stamp_cell 只落类 8 全证臂。
4. **doo 实例→放置坐标锚→footprint 位图真实接线**＝依赖未决 1＋在途窗 geoset 实测件收口（render_terrain_geoset_e0300.rs `frame3d_geoset_under_real_overlay` 断言 overlaid>0 依赖现 ground14 源＝本窗不触该件）→ **from_map_file 覆盖源切换＝登记接线点**（切换时同窗改该实测件预期）。
5. **textured/diagnostic 真实投影接线**（R322 沿留①余项）＝terrain_textured.rs/terrain_gpu.rs 非本窗文件域，登记。
6. overlay 带间 record 差量记录（与地面带同 pass 同态为无带间切换证据下的承载声明）＝沿留登记。
7. 带宽位门（alpha/color 混合细节）＝R314 沿留①（引擎 α表消费证据件）归其域窗。

## 实现范围
- `crates/war3/src/render/terrain_overlay/placement.rs`（新）：`OverlayPlacementState`（ctx+0x17c dword 网格＋ctx+0x18c u64 计数器网格镜像；装载期全零＝e0298 §3 K）＋`write_plane_cell`（FUN_6f737a70 直译）＋`write_counter_cell`（FUN_6f712f50 等价：flag 选行 5-bit 饱和＋装配 fold&0x88|flags）＋`footprint_stamp_cell`（FUN_6f74e120 类 8 臂直译：gate=8 戳记|0x80/清 0）＋`coverage_bytes(gate)`（FUN_6f726960 全网格折叠）＋`write_coverage_tile`（R305 沿留①命名 API＝类 8 放置戳记声明面）。
- `terrain_overlay/mesh.rs`：`OverlayFace.origin` 字段＋`from_coverage` 构造（覆盖网格→mesh 渲染 link；from_map_file 委托共享尾）。
- `terrain_overlay/gpu.rs`：投影管线（view_proj uniform＋origin/32.0 标度 params＋LEQUAL+写开＝增补十 A record=0）＋`new_with_projection`＋`write_view_proj`（water 同形列主序 f32×16）＋draw_all 管线选择；`new` 签名不变（在途件/既有套件零扰动，验证面 Always+写关保持）。
- `bin/game_client/headless.rs`（非禁单接线面）：overlay 构建切 `new_with_projection`＋cam_frame 块 `write_view_proj`（ground/water 同形）；windowed.rs＝CAM 窗域零触碰（接线点登记）。
- 套件：`tests/render_terrain_overlay_placement.rs`（新）。
- **零触碰**：windowed.rs/terrain.rs/terrain_geoset_gpu.rs/world_entry.rs（CAM 域）；encode.rs/frame3d/encode.rs（他窗在途）；render_terrain_geoset_e0300.rs（他窗在途＋5）；compiler 系/soundinfo 系/e0340/e0250/e0341/EVIDENCE.md/TRACKS.md。

## 验证
cargo check -p war3 --lib --features render＋新套件＋render_terrain_overlay_wpm_e0298＋render_terrain_overlay_e0282＋render_terrain_overlay_block_e0299＋render_terrain_geoset_e0300（他窗在途版只读跑）定向＋rustfmt 触及件幂等＋行尾守恒逐件核；离屏读数＝像素统计；**全量未跑（多窗口令 2026-12-05）**。

## 验证结果（实际输出；全量未跑〔多窗口令 2026-12-05〕）
- `cargo check -p war3 --lib --features render` EXIT=0（首验 14.23s）；`cargo check -p war3 --bin game_client --features render` EXIT=0（9.46s）。
- 新套件 `cargo test --workspace --test render_terrain_overlay_placement`＝**8 passed; 0 failed**（0.46–0.75s）：装载期空反事实／gate 首命中平面替换／桶 16 路由＋清平面／计数器 5-bit 饱和装配／from_coverage link（语料域）＋from_map_file 源钉值守门／GPU 投影面像素统计（戳记格 1024 px＝32×32 精确域，RGB=191/A=255 混合式对拍）／验证面构造形保持。
- `cargo test --workspace --lib`＝**1177 passed; 0 failed**（93.75s；含他窗在途/在库 lib 变更同树读数）。
- 邻域四套件红族归因（均非本窗）：wpm_e0298 6P/2F＝TEMP 根写拒 code 5（环境面，套件自身 helper 直写 TEMP 根）；e0282 7P/1F＋geoset_e0300 5P/1F＝R322 台账已档「HEAD 同字节同数红」wgpu 30.0.2 漂移族；block_e0299 9P/3F＝**stash 隔离基线复跑同 3F**（本窗四件 stash 后基线同红＝非本窗）。geoset `frame3d_geoset_under_real_overlay`（他窗在途件）在本树 PASS＝本窗零破坏实证。
- rustfmt 触及六件 `--check` 幂等 CLEAN；行尾守恒逐件核＝mesh.rs CR=314/314 全行、headless.rs CR=556/556 全行（CRLF 检出形原样），terrain_overlay.rs/placement.rs/gpu.rs/套件 CR=0 纯 LF（原样）。
- 班中 HEAD 六度前移（5b91fd8d WSIM-W30 R327／4070b1f4 INDEX-W25／aa9de6e7 WSIM-EV34 R328／86108b3d MENU-EV41 R244／f3df0da1 RENDER-EV-97／e1675688 HUD-CONSOLEFIX-W R329）＝逐笔账目核对零涉本窗触及件；验证读数取自 aa9de6e7 前后同树（触及件零变）。

## 账目
docs/evidence/e0298.md 消费注记（BLOBFILE，CRLF blob 追加）＋.zcode/plans/battle-parity-ledger.md R330 节（BLOBFILE，LF blob 追加 4950→4959 行）＋docs/tracks/tr-battle.md 前沿行 R330 插入第 7 行（BLOBFILE，149→150 行）＋本记录（LF）。
