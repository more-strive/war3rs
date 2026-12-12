# REPLKEY-FIX-W replaceable 键面扩修复窗（render 台账第 82 轮·转对账核转＋套件锚补齐）

日期：2026-12-13。零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读。全量未跑（多窗口令 2026-12-05）。

## 对账结论（本窗核心记录）：主面已被并行窗消费落库

- 开工对账（tr-render 前沿＝第 81 轮 SPLAT-STRIP-W15，台账末节实读一致）后按任务书铺证据面与设计期间，班中实测**同任务书同面的另一窗（CAM-TREEFIX-W）已落库**：
  - 提交 `96322bef`（battle 台账 **R289**，开工实读前沿 R288 被占＝让号实取）：`entity_model_source.rs`（`tree_replaceable`＋`TEXFILE_COLUMN`/`TEXID_COLUMN`）＋`game_frame.rs`（`complete_replaceables`＋`from_reader_with_replaceables`，装载域等价承载声明）＋`world_scene.rs`（destructable 域穿线）。
  - 其验证：GPU 读回俯视白 19.2%→0.0%＋地面白 4.1%→0.0%（用户报障「俯视白块」已修复）＋lib 1128/1128＋render_team_color_e0279 19/19＋rustfmt clean。
- 按项目「任务书范围可能已被并行窗消费」先例（FOCUS7/R193/AUDIO-W5R）：**零重复落码**——本窗未写入任何行为代码（entity_model_source/game_frame/world_scene 三件设计稿只停在本记录，未触盘面）；任务书预取 render 台账第 82 轮，R289 走 battle 台账，两台账零撞号。
- 本窗收窄余面＝**R289 套件机械锚补齐**（R289 未加任何键 32/34 测试锚——其套件 19/19 全为既有数）＋e0279 消费注记登记（档账欠账补齐）。

## 证据 ID 与依赖（查库先行，命中即引零重证）

- e0279 增补㉖①–⑥（WSIM-EV23 R288）：键 32/34 语义＝DestructableData.slk X8 texID（匹配键，记录 +0x5c）＋X9 texFile（无扩展名干→FUN_6f6fe6d0 剥扩展+后缀表 {".tga",".blp"}→+0x64 常态/+"Blight"→+0x60；空与 '_' 头→双槽 0）；树行锚六枚（probe S7 anchors）；胜出档 War3Patch.mpq 209563B sha256 `f84e8717…44e3b`。
- e0279 增补㉕（R287）：模型侧 TEXS replaceable=32/34 path 空＝白垫根因；AshenTree2S.mdx 2,745B sha256 `b81a999d1853d9ed…`；AshenTree.blp 87,864B（G3）。
- e0252 事实⑤.2：后缀表 {".tga",".blp"} 序（产品单源 `terrain_model_load::resolve_texture_path`）。
- R289 提交（96322bef）＝消费对象；R286 设计（cam-tilewh2-w 记录 §6）＝队色承载面权威文本。

## 本窗实现范围（收窄后）

- `crates/war3/tests/render_team_color_e0279.rs` 扩段「R289 键 32/34 树纹理面机械锚」：
  - synthetic SLK 行锚（S7 anchors 机械转录：六枚三元组→`tree_replaceable` 精确断言＋texID '-'→None）；
  - 真档链锚（SKIP_ENV 门）：War3Patch.mpq DestructableData.slk 字节数/哈希钉＋六锚 `tree_replaceable`；war3.mpq AshenTree2S.mdx 字节数/哈希前缀钉＋TEXS 占位键面＋修复前 `from_reader` 占位零槽（白垫根因回归锚）＋修复后 `from_reader_with_replaceables` 槽命中/载荷非白垫/`tex_failed` 零＋AshenTree.blp 87,864B G3 钉。
- `docs/evidence/e0279.md` 消费注记九（HEAD blob 追加：R289 落码消费确认＋套件锚补齐＋对账发现移交）。
- 零触碰：R289 已落库三件源码（`entity_model_source.rs`/`game_frame.rs`/`world_scene.rs`——本窗零行为改动）、model3d.rs（i/crlf 存储形）、EVIDENCE.md/TRACKS.md（索引 token 归收班窗）、CAM/menu/compiler/soundinfo 各窗域。

## 对账发现移交（R290 起候选；非裁决，登记供复核）

1. **共享模型×异树皮分键候选**：`ensure_model` 缓存键仍按裸模型路径——语料内实证 ITtw 与 ATtr 共享模型 file（`Doodads\Terrain\AshenTree\AshenTree`，S7 锚）而 texFile 不同（Ice_Tree/AshenTree）＝ITtw 实例将复用首装载树皮（引擎＝逐模型对象施加面）。本图（DotA）无 ITtw 域＝R289 GPU 读回不受扰；多 tileset 图（Ice 树）域为候选偏差面。承载形候选＝缓存键扩 (path, 解析纹理路径)。
2. **后缀序面**：R289 形＝尾 .tga 原样/余拼 .blp 一次尝试；引擎 E-0252 事实⑤.2＝剥扩展后缀表 {".tga",".blp"} 序循环（产品单源 `resolve_texture_path`）。树语料域（全 .blp）结果等价；texFile 尾 ".blp" 行（若有）会拼成 `.blp.blp` 假名。候选＝改走 resolve_texture_path 单源。
3. **'_' 头门**：引擎记录构建体 FUN_6f6a2380 对 texFile 空**或 '_' 头**→双槽 0（0x6f6a2733 `cmp cl,0x5f` 钉）；R289 形无 '_' 门（'_' 头行会拼假名读档 miss→白垫——可观测量等价、机制异）。登记不催改。
4. **TEXS 原值改写面**：R289 `complete_replaceables` 置 replaceable=0（原值保留面＝其窗已自声明沿留）。
5. **队色承载面形歧（需仲裁）**：R286 设计文本＝mesh 级烘焙（`from_reader_with_team`＋`TeamColorMeshInput` 声明下标 12 中性、逐实例 owner=运行期沿留，探针已验装载链通）；R289 沿留②措辞＝「replaceable 1/2 队色 per-instance 施加（运行期槽面）」——两文本承载形不同（mesh 级 vs 逐实例）。本窗按纪律未落任何一形；建议 R290 队色窗开工前对齐 R286 原文（mesh 级烘焙＝其探针实证形）。

## 未决项

- 队色承载面（R286 设计×R289 沿留②形歧）＝R290 域，本窗零落码。
- 引擎 tileset→树纹理族映射表（多 tileset 域）＋Blight 变体切换（E-0259/E-0278 域）＝R289 沿留①原样。
- Doodads.slk（装饰族）texID/texFile 列面未取证＝装饰域树形白垫维持（增补㉖ 只定谳 DestructableData.slk）。

## 验证结果

- cargo check -p war3 --lib --features render EXIT=0（8.20s）。
- 定向套件 render_team_color_e0279：**22/22**（19 既有零回归＋3 新增 `r289_*`；班中 7 笔自检红全自身钉值/类型笔误——`&[u8;4]` 形/sha256 `[u8;32]` hex 对拍/NOVA 4CC/`mut` 闭包/临时借用——逐笔修正全绿＝自检红先核自己钉值先例）。
- rustfmt 触及件幂等 CLEAN（`--check` EXIT=0）；触及件 diff **210+/1-**（1 删除＝(d) 行扩 (e) 行）；rustfmt 后 worktree 形 LF＝git blob 形（i/lf）零翻转零整文件重写。
- world_scene_e0249 2/5（3 红全为临时盘根写拒绝 Os code 5＝2026-12-10 起本机环境面记忆在档；与 R289/本窗零因果；未代修他窗 helper——登记不扩面）。
- **全量未跑（多窗口令 2026-12-05）**。

## 班中实录

- 开工对账：哈希一致＋哨兵 clean＋tr-render 前沿 81 实读一致；证据面铺展（texture_slot_for/team_colors/world_scene/resolve_texture_path 单源/probe S7 anchors 全读）完成于设计定稿后。
- 撞车时序：本窗 Edit entity_model_source 首笔被拒（文件被改）→git status 定位三件在途改动→读 cam-finish-brief 全文（无树纹理面，排除）→grep 定位 cam-treefix-w-20261213.md（R289 认领）→其在途→对账窗口内其落库（96322bef）→按先例转核转。
- 本窗设计稿（未落盘）与 R289 形差异已折入「对账发现移交」，不再实施。
- 套件锚实现：CRLF 字节级拼接（splice_suite.py 行尾守卫 CRLF 789→970 零孤立行尾）＋五笔钉值修正＋rustfmt 折行归一（LTlt/OTtw 两 tuple 超 100 列）。
- 账目 blob 构造：build_blobs.py 三共享档行级守卫全过（e0279 注记九 212216→216009B 孤立 CR 1 保持；wledger 386482→390721B 纯追加；tr-render 前沿行手术恰 1 行变更 90310→91968B）。
