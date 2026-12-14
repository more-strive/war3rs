# CAM-SHOREEV-CLOSEOUT 任务记录（2026-12-14，对局线 **R332**〔开工实读台账末节 R331 顺延零撞号〕）

## 目标

worktree 收口窗：把死窗 / 半窗遗留的未提交件按归属处置干净，不留半件、不留编译不过的树。

本窗性质＝**收口窗**，不是新取证轮：
- CAM-SHOREEV（R324 号位预占）在取证件落库前死窗 → 遗留 job / raw / 探针 / 摘要未登记；
- 另有他窗两笔漏改与一处陈磁盘面。

## 开工对账

- 哈希实跑一致：War3.exe `487622df…5e0f2` / Game.dll `e04d1716…0c3a`。
- 哨兵：`python -I scripts/window_stage.py sentinel` → `SENTINEL: clean (index == HEAD tree)`。
- 共享热桥：pid=36660 在，spool 队列 0（最近三件为 status 探测）。
- 台账末节现读 R331（OVL-FP-SLK-EV2）→ 顺延取号 **R332** 零撞号。
- 开工 HEAD `c1382587`；`origin/main` 与 HEAD 同步（零未推）。

## 未提交件归属甄别（八未跟踪 + 四 modified）

| 件 | 归属 | 处置 |
|---|---|---|
| `evidence/jobs/ev53-a-shore-draw-discovery.json`／`ev53-b-shore-draw-bodies.json` | CAM-SHOREEV 死窗（探针注释自称 R324；`.local/cam-shoreev/` 存对应 raw 与 err.log；spool done 两份 595B/967B 请求档同时间戳） | **入仓** |
| `evidence/raw/out-20261214012441-ev53-a-…-l2y1.json` | 同上（103,498B） | **入仓** |
| `.local/cam-shoreev/ev53b-raw.json`（外部工作区） | 同上，ev53-b 应答本体 76,154B，从未进仓 | **收进仓** `evidence/raw/out-20261214013017-ev53-b-shore-draw-bodies-1lwn.json`（按 spool `started` 时间戳命名） |
| `evidence/parsers/probe_e0300ev22_shoreslk.py` | 同上（自称 v1，实测自检 1/16＝两处真 bug） | **修 bug → v2 → 入仓** |
| `evidence/summaries/e0300ev22-shoreslk.txt` | 同上（1/16 脏产物） | **重生成后入仓**（18/18） |
| `.zcode/plans/cam-finish-brief-20261212.md` | CAM-EV3（2026-12-12）任务书（两阶段：取证窗＋写码窗） | **入仓**（补录笔更正首判）：任务书是下一窗的输入契约，长期挂未跟踪会随窗口死亡丢失 |
| `evidence/jobs/ev30-c-template.json`＋`evidence/raw/out-20261213015857-ev30-c-template-x2j2.json` | CAM-EV3 遗留：三个 `read_bytes`（`0x6fa581e0` 48B 帧描述符表 / `0x6fa583c4` 16B `{0,1,0,1}` / `0x6fa583d4` 16B `{0,0,1,1}`） | **入仓**（补录笔更正首判）：`evidence/README.md` 制度 1「仓库是唯一产地」＋制度 3「raw 输出保留原名」；三值与 E-0249 事实②/E-0252 事实①/E-0298 §112/E-0300 L227 已档值逐字一致＝重跑复核件，不单独立 E-ID |
| `crates/war3/tests/render_terrain_geoset_e0300.rs` | R318（`747180ef`）加 `TerrainLayer::Geoset.water` 字段时**漏改 5 处测试字面** → HEAD 该套件**编译不过**（实测 5×E0063 `missing field water`） | **补 5 处 `water: None`**（唯一改动，零语义） |
| `crates/war3/src/menuflow/maplist/minimap.rs` | 并行会话（"点击创建游戏时卡顿"）修复的**兜底侧**：`ensure_minimap_art` 由 `open_install_root_default`（重跑 7 件约 950MB SHA-256，实测 3.46s）改 `locate_from_exe_path`＋`open_archive_chain`。注入侧（`assemble.rs:714 set_minimap_art`）已随 `2e4acb4c` 入仓 | **入仓**（补齐该修复） |
| `.zcode/plans/teamcolor-pi-w-20261213.md` | TEAMCOLOR-PI-W 收尾核验的「提交后回填」占位句 → 实际提交信息 | **入仓**（回填件） |
| `docs/evidence/e0165.md` | 盘面为 `2e4acb4c` **之前**的陈旧基（158 行 vs HEAD 163 行，diff 恰为 LOADING-SCREEN-W 消费注记二 5 行） | **还原 HEAD**（`git checkout --`；陈旧基点会静默删除他窗已落库内容） |
| `logo.png`（仓库根 1.35MB 1024×1024） | 非项目产物（全库 rs/plans/docs 零引用；项目图片产物归 `dist/` 或 `.local/`） | **零触碰**（不入仓、不删；属用户环境物） |

## 本窗落定（详目＝`docs/evidence/e0300.md` 增补二十二）

1. **ev53-a 渲染树槽位比较器**：`FUN_6f137af0` 192B/7 块＝三点差平方距离写 0x18 步长槽 `[+8]`；`[+0]=EDX` 分类键 / `[+0xc]=ECX` 节点 / `[+4]=param_2`；观察点三元 `DAT_6fbc6bd8/bdc/be0` xref 双通道各恰 3 站＝渲染树三推入宿主（为「消费注记十二 §3 push_render_queue 距观察点距离平方」补体级承证）。
2. **`FUN_6f1375c0`** 457B/29 块＝五类队列批量推入：门 `[+0x10]==0` ∧ 分类表字节；快路径 `FUN_6f1387e0()==0`（直接 `FUN_6f137af0`）／慢路径逐层写 0x14B 槽（`|2` 层不可见、`&1` 早退）。
3. **ev53-b 尾环与残体**：`FUN_6f198c00` 63B/6 块叶体（callers/callees 自指闭环）；`FUN_6f13a0e0` 409B 单记录绘制门＋设备态两件；`FUN_6f19dff0` 2,437B **设备态 12 矩阵批量提交**（`[+0x194]&0x200` 二选一：直写 vs `FUN_6f1aa2b0` 变换；`iVar3=([+0x194]>>3&1)+([+0x194]>>2&1)`；`FUN_6f0e3580([+0x88]*iVar3*6, …)`＋`FUN_6f19ebf0(&mat, iVar3*4, iVar1)`）；`FUN_6f13a0b0` 169B 三段壳。
4. **四专用推入体**：`FUN_6f137540` / `6f137790` / `6f1374c0` / `6f137460`＝计数门 `[+0xdc]` / `[+0xf4]` / `[+0xe8]` / `[+0xa8]`，非 distance 参数分别 0 / 0 / `[[ECX+0xec]][+0x38]` / 0。
5. **Water.slk 六岸波列真档锚（探针修复后）**：
   - 覆盖序生效档＝**War3X.mpq**：12,863B、sha256 `8c5b8580da80d00380db8c144ae8eb64730a07975de99eb11fa3222639bdf699`、`dims=(51,19)`＝1 表头 + **18 数据行**（`LSha..GSha` 13 行 + TFT 追加 `ZSha/ISha/OSha/KSha/JSha`）。
   - `War3Patch` / `War3XLocal` 均 MISSING；war3.mpq 为 47 列旧 RoC 版 11,876B sha256 `0017c9df7c030a6c50b1aae7034cb60311fbfb93438ea963070da56abafd13f0`（被覆盖）。
   - 列号：`height=2 / texFile=4 / numTex=9 / texRate=10 / alphaMode=12 / lighting=13 / cells=14 / shoreSFile=28 / shoreSVar=29 / shoreOCFile=30 / shoreOCVar=31 / shoreICFile=32 / shoreICVar=33`。
   - 全 18 行 `alphaMode=0`、`lighting=0..1`（`DSha/CSha/GSha` 为 0，其余 1）。
   - 岸波三组名＝`Shoreline` / `ShorelineOutsideCorner` / `ShorelineInsideCorner`；`OSha` 为例外行＝`OutlandShoreline` ×3 ＋ `texFile=ReplaceableTextures\TeamColor\TeamColor` ＋ `numTex=1` ＋ `height=-1.5`。
   - **四档 listfile（31,901B）与按名探针（5 前缀 × 4 后缀 = 80 形）全零命中**＝岸波资产名不在四档可达名集内（与增补十四 B「岸波 MDX 路径由 `FUN_6f128270` ecx 传入」一致：路径来源非本 SLK 字符串直读面）。
6. **勘正既有面**：增补二十一「Water.slk＝13 行一 tileset 字母一行」＝**war3.mpq（RoC）版**口径；TFT 生效果 18 行。产品 `render_terrain_water_e0300` WATER-ROW 13 行锚走 `AssetFlow`（按传入档集、非覆盖序）读 RoC 版——两版并存本身非错误，但「引擎生效果＝13 行」的措辞按本条收窄。

## 探针两 bug（本窗修，v1→v2）

1. **覆盖序方向 + key 错**：v1 `CHAIN` 目录按升序列表遍历（`War3.mpq→War3X→War3XLocal→War3Patch`）且每档固定 `key=8`（War3Patch 键值）。真覆盖序＝键值降序 `War3Patch(8)→War3XLocal(3)→War3X(1)→war3(0)`（E-0003 装载序 / E-0044 键序 / E-0130 面一语义），各档须用自身 key。旧版因此落到 war3.mpq 的 47 列 RoC 版。
2. **SLK 行列语义错**：v1 要求每个单元格都带 `X/Y`。真实 SLK 的 `X/Y` 是「当前单元格位置」、缺省继承前值（War3X 版每行只在 X1 出值、其余列靠 X 递增），v1 因此 6 岸波列全 `<nocol>`、自检 **1/16**。

修复后：**18/18 PASS**，`--write`/`--check` 双跑同哈希 sha256 `420eab1f40d1c8f33c4bce70b5ca3c63898d12be947fd99f93aaf4b35dc34afe`（6,282B）。

## 证据 ID / 依赖

- 新增：`E-0300` 增补二十二（本窗）。
- 引用即闭：E-0300 增补十三/十四（岸波 MDX 精灵呈现链＋四体闭合）、消费注记十二/十三（落码）、增补二十（`FUN_6f727df0` 四色列）、增补二十一（水行选择面）、E-0249 事实②（角偏移表）、E-0252 事实①（覆盖网格）、E-0298 §112、E-0300 L227、E-0003/E-0044/E-0130（覆盖序与键序）。
- 零 REA job（ev53-a/b 为死窗遗留、本窗只做登记；修复探针为纯语料）。

## 实现范围

- 纯取证补录 + 两处漏改补齐：**零行为逻辑改动**（geoset 套件仅补字段字面；minimap.rs 为他人已完成的等效能优化）。
- `.zcode/plans/cam-finish-brief-20261212.md` / `ev30-c` 两件维持不入仓（理由见上表）。

## 验证结果（实际输出，定向；全量未跑〔多窗口令 2026-12-05〕）

- `cargo check -p war3 --lib --features render` → **EXIT=0**（4.53s）。
- `cargo check -p war3 --test render_terrain_geoset_e0300 --features render`：
  - HEAD 版（还原后实测）→ **EXIT=101**，5 × `error[E0063]: missing field 'water' in initializer of 'TerrainLayer<'_>'`；
  - 补 5 处后 → **EXIT=0**（0.59s）。
- `cargo test -p war3 --test render_terrain_geoset_e0300 --features render` → **5 passed / 1 failed**；唯一红 `frame3d_geoset_layer_composite_and_overlay_order`：`桶格=覆盖层色（后画覆写）@0,0  left: [147, 188, 48, 255]  right: [0, 0, 0, 64]`＝R322 `cam-waterdepth-w-20261214.md`「本机既有 GPU oracle 红族（geoset composite／e0282 parity／wpm×2，wgpu 30.0.2 漂移面）」与 R330 台账同项，**非本窗引入**。
- `cargo test -p war3 --lib menuflow::lan::subscreen` → **8 passed / 0 failed**（9.83s；minimap 修复面）。
- `cargo test -p war3 --test render_terrain_water_e0300 --features render` → **11 passed / 0 failed**（WATER-ROW 13 行锚零回归）。
- 探针 `probe_e0300ev22_shoreslk.py`：`--write` → 18/18 PASS，`--check` → `CHECK OK` 同 sha256。
- 行尾守恒：`docs/evidence/e0300.md` blob 纯 CRLF（CR==LF，3392→3411）；台账 / `tr-battle` blob 纯 LF（CR=0），三档均前缀逐字节 intact。

## 账目

- `evidence/jobs/{ev53-a-shore-draw-discovery.json,ev53-b-shore-draw-bodies.json}`
- `evidence/raw/{out-20261214012441-ev53-a-shore-draw-discovery-l2y1.json,out-20261214013017-ev53-b-shore-draw-bodies-1lwn.json}`
- `evidence/parsers/probe_e0300ev22_shoreslk.py`（v2）
- `evidence/summaries/e0300ev22-shoreslk.txt`（重生成）
- `docs/evidence/e0300.md`（增补二十二，BLOBFILE）
- `crates/war3/tests/render_terrain_geoset_e0300.rs`（5 处 `water: None`）
- `crates/war3/src/menuflow/maplist/minimap.rs`
- `.zcode/plans/teamcolor-pi-w-20261213.md`（回填句）
- `.zcode/plans/battle-parity-ledger.md`（R332 节，BLOBFILE）
- `docs/tracks/tr-battle.md`（前沿行 R332，BLOBFILE）
- `.zcode/plans/cam-finish-brief-20261212.md`（CAM-FINISH 两阶段任务书，补录笔入仓）
- `evidence/jobs/ev30-c-template.json`＋`evidence/raw/out-20261213015857-ev30-c-template-x2j2.json`（补录笔入仓）
- 本记录（LF）
- 构造脚本留 `.local/closeout/` 不入仓。
- `EVIDENCE.md` / `TRACKS.md` 索引 token 归收班窗，零触碰。

## 沿留移交（R333 起）

1. **岸波帧动画接线的路径生产链**：增补十四 B `FUN_6f128270` 的 ecx 传入方体级（SLK 字符串直读已排除＝本条 §5 负结论）。
2. **`OSha` 特化行是否进 `lookup_with_fallback` 选行面**（TeamColor 纹理 + OutlandShoreline + `numTex=1`）。
3. R330 沿留②「from_map_file 覆盖源切换接线窗」（R331 §1/§3/§5⑦ 前置依据已落档）。
4. R331 沿留①③④原样维持。
5. `render_terrain_geoset_e0300` 唯一红（`frame3d_geoset_layer_composite_and_overlay_order` 桶格色）归 wgpu 漂移面域窗。
6. （**收口后补录笔撤销**）首判「`cam-finish-brief-20261212.md` 任务书类不入仓／`ev30-c` 重跑复核件不入仓」已更正为**随本窗入仓**，理由与判据见上表。
