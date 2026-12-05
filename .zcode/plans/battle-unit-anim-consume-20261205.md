# UANIM-W 任务记录（2026-12-05：E-0332 落码契约 1–8 消费——单位动画链＝标签词表与两套分词→媒体记录→请求与请求环→选序→序列初始化→每帧推进与队尾→全局钟→采样输入→引擎侧请求方与 JASS 桥映射）

## 目标

纯消费写码窗（对局线）：消费 `docs/evidence/e0332.md`「落码契约」第 1–8 条（先落第 9 条的两处修正）。零 REA job、零 War3.exe 启动／attach、零新 E-ID。

## 开工核对（2026-12-05）

- 目标二进制：`testdata/WarcraftIIIFrozenThrone/Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`、`Storm.dll` sha256 `f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb`（与 E-0332 头部在档一致；本窗零字节取证，仅核身份）。
- `HEAD = d09058b6`（本地 main 领先 `origin/main = 4b94aef2` 四笔：`07ec75a9` 用户令、`02ddab12` M-TEXT-W、`f6e41eac` BOOLEXPR-W R99、`d09058b6` 菜单台账）；工作树净（仅派工档两件未入库）。对局台账末节＝R99（BOOLEXPR-W）——本窗收班轮号按提交序取。
- 三摘要（`evidence/summaries/e0332-unitanim-{static,corpus,emu}.txt`）在档即验收向量源；`docs/evidence/e0332.md`（`4b94aef2`）文末尚无消费注记、无更新增补。
- 用户令核对：`07ec75a9`「多窗口开发不要全量跑」已入库——本窗验证走定向口径（任务书「正式数走隔离树全量」一句按此令执行，见「验证结果」）。

## 证据 ID 与依赖

| 证据 | 用途 |
|---|---|
| E-0332（事实①–⑫、Q1–Q6、落码契约 1–9、验收向量表与 H4 位型表、闭合口径、勘误候选 1–10、未决 1–8） | 权威契约 |
| `evidence/summaries/e0332-unitanim-static.txt`（S0–S8） | S2.2 词表 64 项＋登记站；S8.1–S8.38 请求方实参表（测试机械解析） |
| `evidence/summaries/e0332-unitanim-corpus.txt`（C1–C10） | 742 件 5131 条媒体记录对拍（MPQ 缺席即 skip） |
| `evidence/summaries/e0332-unitanim-emu.txt`（A–I） | B2–B7／D 词表与分词、E1–E9 请求环与按索引体、F1 16 抽、G1–G13 时间推进、H0/H3/H4 采样、I1/I2 决策表（测试机械解析） |
| `evidence/parsers/probe_e0332_unitanim_{static,corpus,emu}.py` | 台架与独立模型（`ClockModel`、D/E/I 场景）的转录依据 |
| 上游只引不重取 | E-0306 事实⑲⑳㉑、E-0302 事实①②④⑪⑫⑳㉔㉕㉖ 与第 56/57/61 轮修订落码契约、E-0276、E-0318 ⑨ |

被作废、不作前提的读法：E-0299 ⑤「态值→kind 表→0x8c 表」；E-0318 ④「Rarity 1→旗 0x10」；E-0302 ③⑩「选择入口不可达」外推到对局路径。

## 资源／REA 依赖

- 无 REA 依赖（零 job）。资源依赖：`testdata/WarcraftIIIFrozenThrone` 四 MPQ（语料测试；缺席 skip）与 `Game.dll`（字节门；缺席 skip）。

## 证据契约（写码前先定；验收输入／预期一律自摘要机械解析，不手抄）

1. **词表**＝S2.2 的 64 项（`id ← 'word'`＋登记站）；整串大小写不敏感查表、表外取调用方缺省；JASS 侧只按空格切、逐词缺省 4；媒体侧按 `' \t\r\n",;'` 切、遇首个表外词即止。验收＝B2–B7、D。
2. **媒体记录**（每序列）：候选 id 集（媒体侧分词升序）、nonLooping 位、时长毫秒＝`(end−start)` u32 回绕、时长秒＝其 `/1000.0f`、权重＝`1.0f/(float)pow(2.0,rarity)`。验收＝C3 的逐条对拍口径（本窗以语料重算＝emu C1–C4 同口径）、C10 四模型。
3. **请求**（`FUN_6f186590`）：旗 `&=0xffffff`；记录旗 `&0xfc0`；`flag&3` 替换／排队；bit2 精确门、bit3 只留首候选、bit4/5 极端权重过滤；零匹配 ⇒ 环不变返 0.0；替换 ⇒ 截到深 1＋待初始化＋首 id 变则通知 −1；排队 ⇒ 摘滞留头、环尾记录循环 ∧ 无 bit1 ⇒ 丢弃；返回首候选时长秒。按索引体＝首 id −2、候选 `[idx]`、越界丢弃。验收＝E1–E9、D。
4. **序列初始化**（序列字 0xfffe 的那一帧）：环空 ⇒ SEQS[0]；否则按权重用全局精灵 RNG 抽一候选（单候选也抽一次）；随机起步（记录旗 0x40）⇒ 时刻＝区间起点＋`(计数槽+0x6b)&0xff` 且本帧不推进。验收＝F1/F2、G4 前置、G5。
5. **每帧推进**（`FUN_6f77a1e0`/`FUN_6f77ba30`/`FUN_6f77b8a0`）：`dt=int32(now−last)`；bit0x20 ⇒ dt=0 清位；暂停／掩码 ⇒ delta=0；否则 `delta = r>0 ? trunc(r+0.5f) : −trunc(0.5f−r)`，`r=rate×float32(dt)`；回绕核 i32 语义；全局钟 `g=(g+delta) mod dur`（u32 回绕；dur 0 ⇒ 0）。验收＝G1–G11。
6. **队尾推进**（`FUN_6f183970`）：循环回绕 ⇒ 深>1 弹头、否则重选重起；非循环结束 ⇒ 记录旗 0x400 或深>1 弹头、否则滞留标 `0x1000000` 停末帧；保持门按「开」建模（单位侧登记方未取证，未决 1）。验收＝G1–G4、E6–E8。
7. **采样输入**＝（媒体序列号，时间记录绝对时刻，全局钟数组）→ 现行采样核 `Skeleton::evaluate_in_sequence`。验收＝H0、H3、H4 十六行位型。
8. **引擎侧请求方**（接线面）：标签增删体、槽 +0x8c/+0x90、建精灵／换模型／出生站立／死亡腐朽消散请求体、两切换回调决策表、精灵事件登记／派发；JASS 四式＋`AddUnitAnimationProperties` 的请求向量。验收＝I1/I2、D、S8 单位归属站。
9. **两处修正**：`animation_rarity_flag` 极性（勘误候选 6）＝rarity 1→0x20、其余→0x10；对局实体路径旧入口 `Skeleton::evaluate` 改走契约 7。

## 实现范围

- 新子模块 `crates/war3/src/world_runtime/unit_anim/`（`mod.rs` 台架＝`UnitAnimGlobals`／`UnitAnim`／`draw`／采样输入；`wordtable.rs` 契约 1；`media.rs` 契约 2；`ring.rs` 契约 3/6；`engine.rs` 契约 8；`jass.rs` JASS 桥映射）；`world_runtime.rs` 仅 `pub mod unit_anim;`。
- `world_runtime/unit_attrs/`：`mod.rs` 记录面增 `anim_tags`／`anim_props` 与边界事件 `AnimRequest`；`appearance.rs` 稀有度极性修正＋五 native 经桥映射落证据定义的请求（`q4.rs` 分发不变）。
- `glue/seqreq.rs`：仅新增 `SpriteRng::from_state`（不改旧行为）。
- `render/entity_render.rs`：`snapshot` 采样改契约 7（`evaluate_in_sequence`＋骨调色板 `T(−P)·W`），另有状态入口 `snapshot_at`；`render/model3d/animation.rs`、`render/anima_seqclock.rs` 仅注记。
- 测试：新 `crates/war3/tests/battle_unit_anim_e0332.rs`；被证据推翻的旧锚改注（`battle_unit_attrs_e0318.rs` 稀有度旗两处、`entity_render_e0235.rs` 合成模型越尾锚）。

## 未决与未接项（登记，不猜）

- **保持门登记方**（未决 1）：`[精灵+0x6c]`／`[+0x70]` 的单位侧写方未取证——产品缺省门开；门关机制面（G12）仅作显式输入。
- **精灵旗标 0x4000000 写方与 `animProps` 装载来源**（未决 2）：旗标缺省未置；`animProps` 作显式输入（记录字段，缺省空）。
- **kind 8 事件面**（未决 3）：触发时机、结果槽 `cur` 语义、`FUN_6f677dd0`／`FUN_6f67f170`／`FUN_6f64c650` 体、`vt[0x98]` 体——`cur`／`moving` 的速度分量判据作显式输入。
- **运行期值**（未决 4）：首帧 delta（装载帧钟 vs 首个对局毫秒）、显式时间槽三写站时序、请求时 RNG 状态——`UnitAnim::new(load_clock_ms)` 与调用方 `now` 为显式输入。
- **未执行向量**（未决 5）：深队列排队判据（勘误候选 9＝环尾记录读法，产品按钉值转录并注明）、旗 bit12 换内容支、按索引体排队路、CAnim 旗 0x10 保存／恢复——不落，仅登记。
- **对局宿主矩阵与带基**（未决 6）：呈现侧（`frame3d`／`world_scene`）逐实例姿态接线未落——对局实体 GPU 路径是「每模型一份顶点缓冲、全实例共享一姿」，逐实例姿态需架构变更（另立刀）；本窗只留 `EntityRenderRegistry::snapshot_at` 有状态入口。
- **死亡／腐朽／消散四站的触发前置**：`FUN_6f672d60` 站 0x6f672e65／e98／ea9／ecb 的条件未逐——生命周期调用点不插，只提供模型级请求方原语。
- **采样容差边缘 2 例**（未决 7）与非单位归属站（未决 8）不在本窗面。

## 验证结果

- **先红后绿**：新套件各用例的预期值全部自三摘要机械解析；落码过程中被测试抓红并修正的共 1 处产品缺陷（S8.30 `FUN_6f6a6050` 的 +0x90 路实参，见 e0332.md 消费注记「本窗自纠」），F1 位级向量／I1 决策表／E 节环读数均先红后绿。
- **新套件** `battle_unit_anim_e0332`：`test result: ok. 19 passed; 0 failed; 0 ignored`（`testdata` 在场——语料 742 件 5131 条、C10 四模型、S2／S8 锚址字节门均实跑，无静默 skip）。
- **同域定向（最终文件态；主目录 `target/` 与隔离树〔`git archive daf5db8b`＋本窗文件，独立 target，testdata junction〕两处同数；`cargo test -p war3 --no-fail-fast` 21 个二进制）**：**188 过／1 红**。

  | 套件 | 结果 |
  |---|---|
  | battle_unit_anim_e0332 | 19/19 |
  | battle_unit_attrs_e0318 | 7/7 |
  | entity_render_e0235 | 9/9 |
  | entity_model_binding_e0229_e0235 | 9/9 |
  | anima_seqclock_e0302 | 14/14 |
  | anima_sampler_e0302 | 14/14 |
  | anima_billboard_e0302 | 8/8 |
  | model_palette_e0260 | 5/5 |
  | jass_rng_core_e0253 | 15/15 |
  | native_coverage_audit_e0211 | 15/15 |
  | battle_player_trig_geom_e0327 | 6/6 |
  | battle_misc_ui_flow_e0328_bridge | 13/13 |
  | game_client_ai_g12_e0330 | 11/11 |
  | game_host_chain_e0212_e0209 | 5/5 |
  | menu_all_screens_seq_e0306 | 5/5 |
  | menu_corner_seq_e0306 | 7/7 |
  | menu_texanim_e0303 | 6/6 |
  | menu_lan_e0325 | 8/8 |
  | menu_timer_wallclock_e0270 | 5/5 |
  | evidence_index_format | 5/5（索引行改动后复跑同数） |
  | menu_panel_alpha_fix_e0307 | 2 过／**1 红** |

  红＝`menu_panel_alpha_fix_e0307::warp_top_right_panel_parts_render_nonzero_at_stand`（`menu_panel_alpha_fix_e0307.rs:625`：「既有可见件 part#9 像素数应对齐 E-0307 事实⑤基线」`left: 2991 / right: 2990`）——任务书所记既有红（重钉待用户裁决，照实留红；失败消息现报 part#9，任务书记 part#13）。本窗未触 `frameui`／呈现提交面，`anima_seqclock.rs` 只改注记，`EntityRenderRegistry` 无菜单消费方，判与本刀无关。
- **cargo check**：隔离树 `cargo check -p war3 --all-targets` EXIT=0（`Finished … in 1m 29s`），本窗触及文件零告警（树内既有告警 85 处／40 文件，全在他窗文件）。主目录同一命令两次被他窗在途改动挡住（EXIT=101：E0432 ×2 → E0373／E0599／E0502 ×4），不计入本窗读数。
- **clippy**：隔离树 `cargo clippy -p war3 --lib --test battle_unit_anim_e0332 --test battle_unit_attrs_e0318 --test entity_render_e0235` EXIT=0，**本窗新增／改动行零命中**；触及文件内既有告警 6 处均为 HEAD 旧代码行（`glue/seqreq.rs:82／217／220`、`render/entity_render.rs:46`〔`ModelResource`〕、`world_runtime/unit_attrs/mod.rs:826`、`tests/entity_render_e0235.rs:373`），不在本窗 diff 块内。另记：`--all-targets` clippy 在 HEAD 自身即红（`lib test` 9 处 deny 级：`render/anima/tests.rs` ×6、`ground_pass.rs` ×2、`terrain_model_load.rs` ×1），与本窗无关。**rustfmt**：新增 7 个 lib 文件＋测试文件＋`render/entity_render.rs` 单文件 `rustfmt --edition 2021 --check` 全过。
- **审计**：`native_coverage_audit_e0211` 15/15——native 覆盖审计零变化（五名动画 native 自 R64 起已有臂，本刀只改臂内行为），新增审计行／结构化拒行 0。
- **全量未跑（多窗口令，2026-12-05 `07ec75a9`）**：`./war3rs.ps1 test`／`build`、`cargo test --workspace` 均未跑，归收班/验收级。
- 过程留痕：主目录终态定向重跑首遍被邻窗在途改动挡住（`script_runtime/doodad_audio_natives.rs`／`item_natives.rs` 的 `tick_exec::Gate` 导入半更新，E0432；非本窗文件，未碰），待其自愈后复跑得上列读数；随后的主目录 `cargo check`／clippy 又被同一邻窗的另一批在途改动挡住（`variable_events.rs`／`trigger_events/dispatch.rs`，E0373／E0599／E0502），故改在隔离树取 check／clippy 读数——隔离树定向 21 套件与主目录逐套件同数。日志与隔离树留 `.local/uanim-w-20261205/`（不入库，收尾清理）。

## 账目（收班）

- `docs/evidence/e0332.md` 文末追加「消费注记」（契约 1–9 逐条落点／被证据推翻的旧锚处置／本窗自纠／未接项 9 条／勘误候选处置表／本窗新观察 11–16／验证）。
- `docs/EVIDENCE.md` E-0332 行开发列 `未开发`→`落码待验（unit_anim；契约 1–9 全落）`（状态列不动）。
- 对局台账追加 `R100` 节；`docs/TRACKS.md` TR-BATTLE 两句（新增「已落码（battle R100…）」条＋R98 条「下一步」句改已消费）；`docs/matrix.md` E-0265 行加 E-0332 引用与 U-B 已闭；`README.md` 对局线「单位动画链写码在途」句改已落码待验。
- 未同步（归下一次账目窗，任务书限两句）：TRACKS「台账末节索引」行与 TR-BATTLE「前沿与下一入口」行仍停 R99／R86 时点。
- 本窗新观察 11–16（事实⑦ 第 3 式 OR 掩码不写回、⑩ 决策表一格笔误、D 节 `'Stand - 2'` 请求向量列、S8 压栈前提升址与两路）只登记不改原档，待取证窗定谳。

## 补充令对账（2026-12-05，收班提交 `ca20d90d` 之后；编排窗转达「多窗口开发不要全量跑」补充句）

- **作废三句**：「正式数（全量 --no-fail-fast 与 build）走隔离树」「红集对 GATE-W 读数逐套件对账」「基线：HEAD 全量门…以自己隔离树实跑为准」——未跑 `./war3rs.ps1 test`／`build`、未跑 `cargo test --workspace`（隔离树同）、未做 GATE-W 对账，与上「验证结果」口径一致。
- **台账与文件面**：追加前重读台账末节＝R99（BOOLEXPR-W）→ 本窗顺延 R100；`script_runtime/unit_attrs_natives/` 下只动了 `q4.rs`，`q5_q6.rs`（BOOLEXPR-2 文件面）与 `mod.rs` 未碰。
- **对账发现的缺口（如实记）**：任务书「验证」段「至少含」点名的回归清单里，`menu_layer_flipbook_e0303`／`menu_layer_alpha_e0303`／`world_scene_e0249`／`world_scene_e0281`／`world_scene_threemaps_e0282` 五件未进提交前的终态重跑清单；`cargo check` 只查了 `-p war3 --all-targets`、未按任务书查 `--workspace`。已在已提交 HEAD `ca20d90d` 的隔离树（`git archive ca20d90d`，独立 target，testdata junction，零叠加）补跑：
  - `cargo check --workspace --all-targets` EXIT=0（`war3`＋`war3-recorder`，`Finished … in 1m 30s`）。`war3-recorder` 只用 `war3::harness`，不涉本窗改动面；被改函数的调用方只有 `q4.rs`，`win32`／`harness`／`fontraster` 门后源码与测试不引用本窗改动面（grep 核对），故未另跑 `--all-features`。
  - 定向 **27 个二进制 216 过／1 红**（原 21 个逐套件同数＋补齐六件）：`menu_layer_flipbook_e0303` 9/9、`menu_layer_alpha_e0303` 4/4、`world_scene_e0249` 5/5、`world_scene_e0281` 4/4、`world_scene_threemaps_e0282` 2/2、`melee_stopmap_e0269` 4/4；红仍只有 e0307 那一例（消息同前）。停点表：`melee_stopmap_e0269` 对套件内嵌基线零变化（未设 `STOPMAP_OUT`／`STOPMAP_FRAMES`，默认帧窗）。
- 上述读数已回填 `e0332.md` 消费注记「验证」、台账 R100「验收」与 TRACKS R100 条；全量仍未跑（多窗口令）。日志 `.local/uanim-w-20261205/iso2_check_ws.log`／`iso2_test.log`。
