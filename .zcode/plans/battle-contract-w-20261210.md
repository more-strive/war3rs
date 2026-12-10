# BATTLE-CONTRACT-W 对局线纯消费写码窗任务记录（2026-12-10，battle 台账 R218）

## 目标（任务书要点）

对账消费对局线多批「就绪交后续纯消费写码窗」的增补契约。候选契约清单四批：①R65 B10-EV＝K-1 勘误改码（`entity_store::death_gate_e0247`／`trigger_events::death_gate` 的 0.1f→0.4f＋0.005f 带改码、`receive_damage.rs` 注记同步）＋S7–S9／I7–I9／H7 契约；②R70 S3-EV＝S10–S13；③R73 HIT-EV＝I13–I17 与 E-0308 增补二＝H8–H12；④R75 PO1/S14/S15（对账确认是否已被后续窗消费，已消费则跳过）。开工第一动作＝对账；单一窗交付 3–6 件契约，余量登记移交不硬塞。

## 号位与开工核对

- 台账末节实读＝**R217**（FHSTRIP-EV，2026-12-10）→ 本窗认领 **R218**；本窗开工时 HEAD=`0588e3bf`，窗内他窗先落 `fb8a7586`（FHSTRIP-EV R217 记录面勘正），提交时以 CAS 实落为准、落号前重核台账尾。
- 目标哈希核符：War3.exe `487622DFEE2D…5E0F2`、Game.dll `E04D1716603C…D0C3A`（testdata/WarcraftIIIFrozenThrone）。
- `python -I scripts/window_stage.py sentinel --fix`＝SENTINEL: clean；工作树他窗在途（MENU-SCROLLBTN-W＝glue/textarea 系＋menuflow/lan/chat_area＋tests/menu_chat_scrollbar_*；render/frameui editbox/text 系）零触碰零卷入。
- 零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读、不建 worktree。

## 对账清单（逐契约判定与依据）

| 批 | 契约 | 判定 | 依据（消费注记/认领块＋代码实态） |
|---|---|---|---|
| ① | K-1 勘误（0.1f→0.4f＋0.005f 带） | **已消费→跳过** | e0247.md 消费注记四（R75 UNIT-QB-K1-W，2026-12-03）＝勘误契约全清单落码；现态 `entity_store/battle.rs`（目录化后落位）四常量＋`death_band_fire`＋四参 `death_gate_e0247`、`trigger_events.rs:744-770` 同值双落码、`receive_damage.rs:565` armed 前提，实态在树 |
| ① | S7–S9（订单旗标表/两核/20 变体） | **已消费→跳过** | e0310.md 认领块 SPELL-CLOSURE-W（R78）消费增补二；现态 `spell/command_bar.rs`（GetOrderFlags/RegisterOrder）、`spell/issue_core.rs`（issue_pt_core/issue_tgt_core）、`spell/order_variants.rs` 在树 |
| ① | I7–I9（阈值生成/过滤核/商店） | **已消费→跳过** | e0309.md 消费注记二（R77 HERO-ITEM-W）完整消费增补二；现态 `item/random.rs`（rand_threshold/place_random_item/choose_random_item）、`item/shop.rs`（ShopStock 全链）在树 |
| ① | H7（GetHeroProperName 全链） | **已消费→跳过** | e0308.md 消费注记二（R77）消费增补一；现态 `hero/proper_name.rs`（format_proper_name/proper_name_gates_pass/allocate_name）在树 |
| ② | S10–S13（超距追击/引导波次/效果分发/冷却余时） | **已消费→跳过** | 同上 R78 认领块消费增补三；现态 `spell/{chase,channel,effect,skill}.rs` 在树 |
| ③ | I13–I17（距离门/顾客选择/买家查找/能力装载/初始化） | **已消费→跳过** | e0309.md 消费注记二（R77）完整消费增补四（I13–I19；I18＝未决 U-I18 非契约）；现态 `item/shop.rs`（sale_range_gate/service_mask/pick_buyer/get_buyer/base_init/count_47c）在树 |
| ③ | H8–H12（击杀分经验/等级衰减/复活/回复核/Profile） | **已消费→跳过** | e0308.md 消费注记二（R77）完整消费增补二；现态 `hero/{exp,profile,revive,regen}.rs`（exp_collect/xp_factor/altar_revive/allocate_revive_slot/RegenStat）在树 |
| ④ | PO1（完成站状态机/事件/退款） | **已消费→跳过** | e0256.md 消费注记四（R75 PROD-ATK-GATH-W，同日全量消费）；现态 `production_queue/complete_station.rs`（OnEvent 链式减法分派）在树 |
| ④ | S14/S15（含 S16 盾与移动） | **已消费→跳过** | e0310.md 认领块（R78）消费增补四 S14–S16；现态 `spell/order_getters.rs`（六键门）、`spell/shield.rs` 在树 |

**定谳：四批候选契约无一「就绪未消费」——全部已被 R75/R77/R78 三窗消费。** 按任务书「已消费的跳过」零落码；写码窗按台账 R202 同型先例（E-0311-W：目标已全量消费→降级「审计复核＋注释时效回写」零行为变更窗）降级为消费裁决窗。

## 证据 ID 与资源依赖

E-0310（增补二/三/四）、E-0309（增补二/三/四/五）、E-0308（增补一/二）、E-0247（增补三 K-1 终裁＋消费注记四）、E-0256（增补八 PO1）；消费窗证据＝R75 UNIT-QB-K1-W／R75 PROD-ATK-GATH-W／R77 HERO-ITEM-W／R78 SPELL-CLOSURE-W（均 2026-12-03）。全部为在库证据引用，零新取证。

## 实现范围（零行为改动）

1. **对账定谳**（上表）＋**审计复核**：四批消费面产品符号按当前 HEAD 逐一 grep 实态命中（K-1 四常量/两函数、S 系九模块、I 系三模块、H 系五模块、PO1 完成站）。
2. **注释时效回写**：`docs/evidence/{e0310,e0309,e0308,e0247}.md` 各追加「对账裁决（2026-12-10 BATTLE-CONTRACT-W 消费裁决窗，battle 台账 R218）」节——每档 5 行（节头＋空行＋3 行正文；纯追加），记录该档候选契约的消费定谳、消费窗指针、当前代码落位与后续读数指针；e0247 档另记 `entity_store.rs`→`entity_store/` 目录化的行号失准注记（原文不改）。行尾按各档原形态（e0310/e0247 纯 CRLF、e0309/e0308 纯 LF），追加后行尾纯度复核通过。
3. 台账 R218 节＋本任务记录。
4. **零 crates/ 触碰**（rustfmt/行尾守恒对零改动不适用）；零 render/、零 bin/game_client/、零 glue/textarea、零 menu_resolution_*、零 docs/evidence/e02* 域外档（仅追加 e0310/e0309/e0308/e0247 四份任务书白名单档）。

## 验证结果（定向套件实际输出与退出码）

构建：`cargo test -p war3 --features render,fontraster` 14 测试件 `--no-run` EXIT=0（触及面＝docs，不涉 crates 行为改动；lib 同链编译零错；全量未跑）。执行：本机 target 测试二进制拒执行（exit 5 通道在案），走 `.local/run_test_temp.sh`（复制 TEMP 子路径执行），逐套件输出存 `.local/battle-contract-w-20261210/<套件>.out`。

| 套件 | 结果 | 退出码 |
|---|---|---|
| death_source_e0263（K-1 k1_band_vectors_lock 等） | 6 passed; 0 failed | 0 |
| battle_state_e0211_e0231（K-1 三态＋带内滞回） | 11 passed; 0 failed | 0 |
| jass_tick_exec_e0211_e0231（K-1 四参＋上沿向量） | 40 passed; 0 failed | 0 |
| receive_damage_e0240（K-1 互证） | 19 passed; 0 failed | 0 |
| battle_spell_closure_e0310（S7–S16） | 10 passed; 0 failed | 0 |
| battle_spell_e0310（S1–S6） | 8 passed; 0 failed | 0 |
| battle_item_e0309（I1–I24 含 shopchain/remain） | 40 passed; 0 failed | 0 |
| battle_hero_e0308（H7–H12） | 14 passed; 0 failed | 0 |
| battle_prod_attack_gather_r75（PO1） | 4 passed; 0 failed | 0 |
| battle_boolexpr_e0211（同域） | 93 passed; 0 failed | 0 |
| battle_input_e0335（同域） | 16 passed; 0 failed | 0 |
| battle_input_e0335b（同域） | 9 passed; 0 failed | 0 |
| battle_input_e0335c（同域） | 10 passed; 0 failed | 0 |
| battle_doodad_audio_e0324（同域） | 4 passed; 0 failed | 0 |

**合计 14 套件 284/284 全绿、退出码全 0**——四批已消费面在当前 HEAD（含他窗在途树）复核为绿。

## 沿留

- 任务书候选面无落码沿留（全部已消费，本轮闭账）。
- 四批各自取证未决维持归取证窗：U-S7（派生类逐类覆写值，E-0335 INPUT-EV2 收窄后仍沿留）等 U-S 系；U-I15/I16/I17/I18/I19；U-H2/H4/H5/H7；E-0247 ⑦⑧⑨；U-PO1..PO3。
- E-0333 HUD 屏上发射增补契约 C1–C6（R107）不属本窗候选清单＝未对账未认领，留后续对局窗（台账 R102 节移交面）。
- **全量未跑（多窗口令 2026-12-05）**：本窗只跑定向 14 套件＋触及面构建；`./war3rs.ps1 test`/`build` 未跑。
