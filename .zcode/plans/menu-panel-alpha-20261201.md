# 菜单取证窗（2026-12-01）：按钮列面板族「应画而未画」根因取证（帧 alpha 初值取 SEQS[0]＋同序列脏门不修复；E-0307）——任务记录

日期：2026-12-01。窗口：菜单取证窗（纯取证：零 REA job、零 War3.exe 启动／attach、零 `crates/` 行为码改动；`menu_preview` 自产程序可运行，取帧沿 M9 配方）。

任务来源：M9 收班点交的未决项。用户在看过 M9 稳态截图后问「按钮背后是不是应该还有一块底板」。M9 当时的答复边界是「事实②（角层域/左缘条）之外的件需要新取证——G[02]/G[07] 的顶点域与绑定姿态；不能凭观感加码」。本窗把「观感」换成机械读数。

## 开工核对

- HEAD：`1f50fbc8`（M9 收班提交后）；工作树含他窗在途改动（`render/terrain_cliff_*`、`.zcode/plans/parallel-*`）——一律不碰、不入库。
- 纪律：本窗只新增测试与文档；调试期一次性 `println` 补丁写入 `render/model3d.rs` 后立即以备份回滚（`git status` 无该文件改动）。
- 语料：`testdata/WarcraftIIIFrozenThrone`（War3Patch.mpq／War3x.mpq 在档）。

## 取证方法（三通道）

1. **语料/门值通道**（可复现、入库）：`crates/war3/tests/menu_panel_alpha_e0307.rs`——初值取样面、Stand 记录集、GEOA 绘制门、alpha ref 阈值、帧 alpha 乘积，五组断言。
2. **离屏像素通道**（WARP，临时探查，读数入库、测试不入库）：真实语料纹理＋真骨架＋真正交，逐件渲染计「非清屏像素」。摘录 `evidence/summaries/e0307-panel-pixels.txt`。
3. **现场像素通道**（`menu_preview.exe` M9 终包＋既有诊断钩子 `WAR3_EXP_PART_TR`＋`drive_m9.py` 取 800×600 稳态帧）：四组绘制集对照，量面板域差分。

## 读数汇总

- 几何：G[02] 绑定姿态 y∈[0.772,1.097]（屏上方之外）→`Plane02` 位移轨 −0.594891 → 钳尾 y∈[0.177,0.502]、x∈[0.557,0.957] → **px x[557,800] y[98,423]**，z=498.367；四顶点按产品公式复算全部有限、在屏内；全部三角形 CCW；PTYP 全为三角形族。
- 纹理：面板族 `filter=2`＋`tex=2`（`…MetalPieces-Expansion.blp`，256×256 Argb4444），整图 RGB 近黑（众数 (0,0,0)）、alpha mean 126.2；G[02] 的 UV 窗 alpha 恒 187（0.733）⇒ 若画出，背景 170 应压到 45（v 不翻转）／89（翻转）。
- 像素（现场）：`基线 vs 除面板件全画` → **面板域 mean=0.14／max=5／越阈 0.0%**；`只画面板件 vs 全不画` → **同域 0.0%**；`只画右缘条` 贡献 9663 px；`整族六件` 仅 9 px。
- 像素（离屏逐件）：part#0=7200、#1=7800、#9–13=2990/1728/1791/3690/4446 px；**part#2–8 恒 0 片元**；part#1 与 part#2 的管线 `(mode=2, LEQUAL, write=false, cull=true)` 逐位相同；顶点写回 `out=[0.55712,0.17742896,498.367]`。
- 变量排除：不透明纯红替换纹理、正交 y 翻转、正交域放大到 x[−1,2] y[−1,2]、顶点骨骼索引改写——四项全仍零片元。

## 根因（E-0307 事实④）

- 构造期 `part_colors` 的帧 alpha ＝ `frame_alpha(layer_alpha, byte_at(i, 0, 0, &[]))`——**序列号硬编码 0（SEQS[0]＝`Death`）**；面板族在 `Death` 里不可见 ⇒ 初值 0。
- 逐帧修复门 `dirty = byte_at(i, active_seq, 本帧) != byte_at(i, active_seq, 上帧)`——**同序列两次取样**，序列内 GEOA 恒定 ⇒ 恒为假 ⇒ 初值 0 永不写回。
- 片元 `alpha = texel.a × frame_alpha`，`discard` 门 `alpha <= u.alpha_ref(=4/255)` ⇒ 0 ≤ 0.0157 ⇒ 整件丢弃。
- 语料分档（`menu_panel_alpha_e0307`）：初值零 **46 件**、255 **5 件**〔0,20–23〕、无记录 **6 件**〔1,9–13〕；Stand 记录集 11 件含面板族；`visible(2,5,1000)=true`；帧 alpha `G[02]=0.000000` vs `G[01]=1.000000`。
- 与像素面严格对应：**出像素的件＝初值非 0 或无数值的件**，零值件全不出——两条独立通道互证。

## 影响面

- 所有走 `ModelMesh::build_menu` 的菜单 3D 层（背景 18 件、TopLeft 79 件、TopRight 57 件）同源：凡「`Death` 里不可见」的装饰件在菜单全生命周期内永不显形。右缘条与下角饰（`Death` 集内）不受影响——这正是现场画面「其余都对，就是缺面板」的形态。

## 修复契约候选（交写码窗，本窗不动码）

1. 初值取样域＝当前活动序列＋当前帧（或首帧强制全量重写）。
2. 脏门比较对象＝已上传值（逐部件记录上次写入的 frame_alpha）。
3. `set_active_sequence` 触发全量 alpha 重写。
4. 验收：面板域出现压暗矩形（期望 luma≈45 或 ≈89 两档），与「移除该件」差分 ≥80 灰阶（当前 5）。

## 未决

- ① 纹理 v 行序（决定暗化台 45 还是 89）——修复后回拍定谳。
- ② G[05]/G[06] 多骨组钳尾域与像素面未对拍。
- ③ `e0307-panel-geom.txt` 中 G[09]/G[10] tail 域（x 负）与像素（x[698,799]）矛盾，疑多骨等权平均读法问题。
- ④ 本窗零行为码，故当前包面板族仍不显形。

## 验收

- `menu_panel_alpha_e0307` 1/1 绿（双跑同哈希 `78c321fa…`）；`menu_panel_geom_e0307` 1/1 绿；`evidence_index_format` 5/5 绿。
- 临时探查测试（`zz_*`）已全部删除；工作树只留本窗两份正式锁与三份摘要。

## 收班

- **全量门**：`cargo test --workspace` EXIT=0，**319 块 3221 passed／0 failed／0 ignored**（落盘 `.local/menu-panel-geom-20261201/gate-cargo.log`；较 M9 收班的 316 块 3203 多出 3 块 18 例＝本窗两套件＋他窗同期新增套件）。`cargo check --workspace --all-targets` EXIT=0。
- **三套件复验**（提交后同参）：`evidence_index_format` 5/5 绿、`menu_panel_alpha_e0307` 1/1 绿、`menu_panel_geom_e0307` 1/1 绿。
- **提交**：`663c48f3`（8 件：`docs/evidence/e0307.md`、`crates/war3/tests/menu_panel_alpha_e0307.rs`、`crates/war3/tests/menu_panel_geom_e0307.rs`、三份摘要、任务记录、台账第 77 节）。
- **索引行夹带注记**：`docs/EVIDENCE.md` 的 E-0307 行与外层计数（305→306）在提交前被**他窗并发提交** `27efff47`（世界渲染 w44⑩）夹带入库——内容与本窗改动逐字相同（其余七列与 `evidence_index_format` 5/5 复核一致），故本窗不再重复提交该文件；引用时以 `663c48f3` 的其余八件为准。
- **推送**：`05208cbf..663c48f3`（含他窗在途提交 `27efff47`）。
- **工作树**：本窗零残留（`zz_*` 探查测试全删；`render/model3d.rs` 调试补丁已回滚，`git status` 无该文件）；他窗在途件（`terrain_cliff_*`、`parallel-development-prompts-*`）原样保留未入库。
- **下一入口**：写码窗落「修复契约候选」三条并按验收判据回拍；取证窗余项＝纹理 v 行序定谳（决定暗化台 45／89）、G[05]/G[06] 多骨组域对拍、G[09]/G[10] tail 表与像素矛盾。
