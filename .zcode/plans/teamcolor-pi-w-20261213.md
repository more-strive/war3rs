# TEAMCOLOR-PI-W：per-instance owner 队色逐实例接线窗（render 台账第 91 轮，2026-12-13）

## 目标

消费对象＝CAM-TSMMAP-CLOSE（battle 台账 R312，`924bd8d4`）沿留移交①＋R293 CAM-TEAMFACE-W（`a7b60bab`）沿留移交①兑现面：**per-instance owner 队色施加＝entity_render `bind_with_team` 逐实例面接线**。TEAMFACE 已落 game_frame/world_scene 施加面（mesh 级烘焙＝R286 设计原文形，全局声明下标 12），本刀＝entity_render 侧逐实例 owner 接线收尾：owner（队色下标，声明入参）→ corpus 队色输入 → 逐实体独立建网格。

## 开工对账

- fetch 后 HEAD `227ff7b5`（2026-12-13 19:44 MENU-W25 EV16 消费窗落库；比任务书快照 `924bd8d4` 新多笔＝MENU/WSIM 域均零涉本窗触及件）。
- certutil 核 War3.exe `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`／Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a` 一致。
- render 台账末节现读＝第 90 轮（RENDER-EV-90-C `51118338`）→本班顺延取**第 91 轮**；tr-render.md 前沿行现读 ⓪当前前沿＝第 90 轮一致零撞号。
- battle 台账现读＝R313（WSIM-W26 `fce4d278` 订正笔后）/R314（CAM-GSHADE-W 订正）已落库；本窗零 battle 台账触碰。
- 行尾口径实测：entity_render.rs／render_team_color_e0279.rs＝i/lf w/crlf（盘面 CRLF 检出）；tr-render.md＝i/lf w/lf；worldrender-parity-ledger.md＝i/lf w/crlf（blob LF）；e0279.md＝i/-text w/-text（**档内含一处字面 CR＝E-0283 分词器分隔符集 `" ,\r\t\n"` 引文，非行尾**——追加一律走脚本 LF 尾附，禁整文件行尾归一工具）。
- 工作树他窗未跟踪件：`.zcode/plans/cam-finish-brief-20261212.md`／`evidence/{jobs/raw}` ev30-c 系＝CAM/取证域零触碰零卷入。

## 证据 ID 与依赖（查库命中面，零新取证）

- **E-0279 增补（SPLAT-EV）A/B/C**（e0279.md L107..）：FUN_6f186f40 匹配键（1=TeamColor/2=TeamGlow）、FUN_6f339390 施加链 7 宿主（含 SetUnit 肖像 6f3bd260）、FN_RESOLVE_COLOR_INDEX=`0x6f31f0d0`（玩家槽→队色下标解析面，**未转录＝登记常量不实现**）。
- **E-0279 消费注记四**（TEAMCOLOR-W ㉕轮）：texture_slot_for/build_with_team/bind_with_team 落码面（(d) 逐实例绑定＝每实体独立建网格）。
- **E-0279 消费注记九**（REPLKEY-FIX-W 第 82 轮）对账发现⑤「队色承载面形歧」：R286 设计原文（mesh 级烘焙＋声明下标 12 中性＋逐实例 owner 沿留）×R289 沿留②措辞——R293 已按 R286 原文落 mesh 级面，本窗落 per-instance 面＝形歧两形各归其位收口。
- **R286（CAM-TILEWH2-W）/R293（CAM-TEAMFACE-W）/R312（CAM-TSMMAP-CLOSE）** battle 台账节：设计原文/落码面/沿留移交①现文。
- 在库单源：`team_colors::corpus_paths()`（32 路径谱＝TeamColor/TeamGlow 各 16，`%s%02u` 拼名）；`model3d::TeamColorMeshInput`；`ModelMesh::build_with_team`；`world_scene::set_team_input`（CAM 落码件只读核——同口径声明形引用，不反向改写）。

## 实现范围

- `crates/war3/src/render/entity_render.rs`（本窗文件域）：
  1. `BindError::TeamColorIndexOutOfRange` 新变体＋`reason()` 臂（队色下标越声明 16 谱＝结构化拒绝，不猜中性回退）。
  2. `owner_team_input(index: u32) -> Option<TeamColorMeshInput>`：corpus 32 谱下标配对解析（world_scene::set_team_input 同口径声明形；越域=None）。
  3. `EntityRenderRegistry::bind_with_owner(...)`：队色下标→`owner_team_input`→`bind_with_team` 逐实例建网格；越域＝`TeamColorIndexOutOfRange`。
- 套件：`crates/war3/tests/render_team_color_e0279.rs` (f) 节扩锚（逐实例 owner 接线机械锚三测试）。
- **零触碰**：world_scene.rs／game_frame.rs／world_build.rs（CAM 落码件只读核）；render 其余子域；EVIDENCE.md/TRACKS.md（索引 token 归收班窗）。

## 未决项

- owner 玩家槽→队色下标的引擎解析面（FUN_6f31f0d0 玩家色/联盟面）未转录——队色下标维持**声明入参**（与 `set_team_input` 同口径；12=中性被动沿 R286 声明推断标注），解析面归后续取证窗。
- world_scene 装配面接入 `bind_with_owner`（生产驱动消费）＝CAM 域窗面，本窗零触碰只登记。
- 引擎侧「模型是否跨单位共享、队列形何时冲刷」未取证（e0279 消费注记四 (d) 沿留维持）＝产品逐实例方案是产品架构面注记。

## 验证结果

（定向口径；**全量未跑（多窗口令 2026-12-05）**。以下只认实际输出。）

1. `cargo check -p war3 --lib --features render` → **EXIT=0**（8.65s，增量 check 无整库重编）。
2. `cargo test --workspace --test render_team_color_e0279` → **EXIT=0，25 passed; 0 failed; 0 ignored**（22 既有零回归＋(f) 节 3 新增锚：`owner_team_input_corpus_pair_anchors`／`bind_with_owner_per_instance_independence`／`bind_with_owner_out_of_range_structured_rejection`）。fmt 复原后复跑一次同读数。
3. rustfmt：entity_render.rs `--check` 首跑 CLEAN；render_team_color_e0279.rs 首跑 3 处偏差（assert_eq 折行/长实参拆行）→ 就地 `rustfmt --edition 2021` 后 CRLF 复原（wstage 先例）→ `--check` CLEAN。
4. 行尾守恒：entity_render.rs LF 793/CR 793、render_team_color_e0279.rs LF 1141/CR 1141＝uniform CRLF；e0279.md LF 尾附、档内字面 CR〔E-0283 分词器分隔符集引文〕计数守恒=1 零触碰；tr-render.md CR=0 保持；台账 blob CR=0。
5. lib 单测补跑面：entity_render.rs 无文件内单测（`#[cfg(test)]` 零）＝--lib 补跑不适用；`BindError` 新变体无 src 外部穷举匹配（grep `crates/war3/src` 实证零命中）。
6. 账目守卫：build_docs.py 三档 28 项断言 ALL GREEN（e0279 尾附/台账 R91 节/tr-render 前沿行；班中实录＝首跑红 1 笔「消费注记十 恰 1」＝**档内注记号现读已排到十六〔AUDIO-W15 等音频线七窗〕，本窗注记改取消费注记十七零撞号**＝查库先行勘误，非他窗新落库）。

## 收尾核验

- git status 复核：本窗文件六件（两 rust＋三共享档＋任务记录）＋.local 工作件不入仓；他窗未跟踪件（cam-finish-brief/ev30-c 系）零触碰。
- 提交＝`window_stage commit` temp-index 六件（两 rust 直件＋三共享档 blob 形＋本记录）；提交后 `git diff` 空＝盘面与库同步（SKIP-WORKTREE-SYNC 三档不覆盖＝盘面本即由同字节构造写入）。push 于本窗收班执行。
- 回填（2026-12-14 CAM-SHOREEV 收口窗 R332 实读补登）：提交＝`0a908302`（2026-12-13 19:58:03），六件清单与上句一致（entity_render.rs +71／render_team_color_e0279.rs +147／e0279.md +7／tr-render 2±1／worldrender 台账 +9／本记录 +54）。push 状态＝已在 `origin/main`（`git branch -r --contains 0a908302` → `origin/main`；收口窗开工 `git log origin/main..HEAD` 输出为空＝零未推提交）。

