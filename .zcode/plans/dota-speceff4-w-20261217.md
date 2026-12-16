# DOTA-SPECEFF4-W 任务记录（2026-12-17，DotA 样本技能效果体消费落码第五批·接棒卸出窗）

## 目标

消费 `docs/DOTA_STATUS.md` §4「具体技能效果｜明确缺口」第五批（`crates/war3/src/world_runtime/spell/mod.rs` 头注 `U-S20`＝46 个 `vt+0x3c0` 直接覆盖类效果体及 SimpleSpell 五路 `vt+0x418/41c/420/424/428`）：以已落四批为基，查库先行；证据闭合且未落的类落码 `spell/effect.rs`，不闭合的类逐类登记沿留，不写猜测、不投 REA job。零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。

## 开工对账

- 调度基点 `16f8adc9`；开工 `git fetch` 后 HEAD＝origin/main＝`175d1596`（班中顶前移一笔＝AUDIO-R69-EV，`e0281.md` 14 行＋探针/摘要两件）；落库前再 fetch HEAD＝origin/main＝`b00946ac`（再前移两笔＝`42daf445` AUDIO-R69-EV 任务记录追记／`b00946ac` BATTLE-AGG040-EV＝battle R439，`e0213` 域＋探针/摘要两件）。三笔均与本窗文件面零交集，复核在新 HEAD 上复跑。
- 前身窗现态：`ListSessions`（标题词「DOTA」）取 DOTA-SPECEFF3-W 完整 id `sess_5fc1b3e5-0eda-48b0-8782-d98992b45886`，`ReadSession(summary)`＝status idle、无 executionId、updatedAt 2026-12-16T22:22:12Z（本地 12-17 06:22）；其 `a1c285ed`（R436）／`459c511d`（第三批）／`c7894663`（第四批）均在 HEAD＝已收班卸出、无复活撞车。其任务记录工作树与 HEAD 一致，`.local/dota-speceff3-w/` 只有脚本与交叉表工作件、无未登记取证产出。未发 SendMessage 探活（额度节约令）。
- `ListSessions` 另一条「DotA 样本技能效果体消费第五批开工」`sess_8f3ac458-1176-4055-9d70-8af2eb9a8104`：`ReadSession(summary)`＝running、updatedAt 跟随本轮＝本窗自身，非同面并发窗。盘面无 `dota-speceff4` 记录件＝任务面未被消费。
- 基准身份（`certutil -hashfile`，路径只作实参）：`War3.exe` `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`、`Game.dll` `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`，与 E-0310 头一致。
- REA 桥自核：`node D:/tools/rea-snapshots/rea-job.mjs --status`＝驱动未运行、Ghidra 桥冷、队列计数 38。本窗零 job、未预热桥、未开零桥取证（纯消费窗）。
- 任务书所指记忆 `war3rs-battle-spell-vt394-vs-vt3c0` 实际文件名无前缀（`battle-spell-vt394-vs-vt3c0.md`），已读并照做。
- 同名警示核对：`U-S20`（效果体）与 battle 台账／`spell::precast` 的 `U-S20`（能力名↔驻留 id）同名异域，零触碰后者。
- 盘面共享档 M 件（`e0059`/`e0213`/`e0264`/`e0323`/`e0333`、`tr-battle.md`、battle 台账）对 HEAD 均为纯删除形＝陈旧基（BLOBFILE 不回写），逐件核「工作树提及数 vs HEAD 提及数」零新增；现读一律取 HEAD blob。
- 必读档读法：AGENTS.md、`docs/COLLABORATION.md`、`docs/DOTA_STATUS.md` 全读；`tr-battle.md` 前沿行顶 40 行与台账末 60 行自 HEAD blob 现读（开工时末节 R438；落库前 HEAD 前移后末节 R439）；PROJECT.md、EVIDENCE.md、TRACKS.md、CONVENTIONS.md 本窗零码零登记未通读，只对 EVIDENCE.md 的 E-0169/0264/0310/0313/0336 行与 TRACKS.md 的 TR-BATTLE 指针行做定向检索。
- 取号：本批零行为改动、零落码＝沿第三、四批先例不落台账节、不占号。R439 班中已由 BATTLE-AGG040-EV（`b00946ac`）落库，其落库前的两件未跟踪探针/摘要本窗零触碰。

## 证据 ID 与资源/REA 依赖

| E-ID | 节 | 本窗关系 |
| --- | --- | --- |
| E-0310 | 增补三 Q3 表、消费注记三/四 | 逐类槽钉与注记的出处；只读引用，零新增消费 |
| E-0169 | 增补九/十 T1–T3 | 首批已落三共享核的依据；零触碰 |
| E-0264 | 增补十三⑦ | 续批已落地形高度采样器的依据；零触碰 |
| E-0231／E-0240／E-0340 | WS16／班B 班C／增补二 | 首批、续批已落面的依据；零触碰 |
| E-0313／E-0336 | EV10 静态摘要 G1／unitanim EV4 静态摘要 | 两处局部窗口（见查库复核④）；未消费 |

资源依赖：零（不读语料）。REA 依赖：零。

## 查库复核（第五批，开工现读；两条独立通道）

1. **全量交叉表重跑**：复用前身窗 `.local/dota-speceff3-w/xref_effect_slots.py`（RTTI→虚表，272 个 `CAbilitySpell` 派生类 × 12 槽 → 854 个效果槽函数，逐地址对 raw 伪码/汇编、文档/摘要/探针提及、crates 三面），输出改落 `.local/dota-speceff4-w/`。结果与第四批 `effect_slot_xref.tsv` **逐字节相同**（sha256 `2001661841b472be6bb92787f2c72c9a22daf235a1bf9df89d6fc761b116f2c7`）：272 类／46 直接覆盖类／854 函数；raw 解析 2461 份；有伪码 20／仅文档 156／全无 678／crates 引用 42。
2. **增量超集扫描** `.local/dota-speceff4-w/b5check.py`（四节）：
   - ① `git diff c7894663..HEAD` 新增 4134 行（开工时点 3462 行，落库前 HEAD 复跑；`e0213`/`e0281`/`e0302`/`e0328` 四证据档＋四探针＋四摘要＋`dota_tavern_select_e0328.rs`；`evidence/raw` 零变化）对 854 函数与 60 个关注地址**零命中**。
   - ② 盘面 M／未跟踪证据件**零新增提及**（落库前 HEAD 复跑七件；开工时点九件，含 agg040 续棒在途两件，均零命中）。
   - ③ 全 evidence 树 JSON 文本级扫描 4777 件（raw 之外含 jobs/snapshots/experiments）：60 个关注地址中 51 个有出现、9 个零出现；带体级词语境的恰为已知 13 个＝下表 2 的 11 件＋`0x6f4c53e0`（`AOcl` 跳链回调伪码）＋`0x6f4ac3b0`（morph 域宿主，不在 854 集内，非效果槽函数）。G1 所列体/核全部只有清单/引用语境。
   - ④ 文档/摘要提及行语境：汇编形提及只有单站钉（`e0250e-cells-scan.txt` 的 `fn=… push/mov` 行）与两处**局部窗口**＝`e0336d-unitanim-ev4-static.txt` 的 `FUN_6f5b94b0` 体头窗（≤14 条）与 `e0313w-splatstrip-ev10-static.txt` G1 的 `0x6f4c6e10@0x6f4c6e72` 同构窗（9 条）。两者都不是体级转录。已落面自 `a1c285ed` 起零变动（`git diff --stat a1c285ed..HEAD` 对 spell 源与四套件为空）。

**结论：零可落。** 按前四批的闭合标准（证据档体级转录＋探针字节钉，或执行向量），已落类之外没有任何一个类的效果体达标。未登记伪码与局部窗口不构成写码窗可消费的已登记证据，不在写码窗内登记后自用。同面连续第五批同一结论。

## 逐类闭合状态（开工现读；与第三批逐类表一致，本批零变化）

「注记级」＝只有槽址被真字节钉住，描述为 `probe_e0310_us1_us2_us4_static.py` 硬编码串，不构成可落码证据。

| 4CC | 生效槽 | 闭合状态 | 证据缺口 |
| --- | --- | --- | --- |
| `AHhb` | vt+0x424=`0x6f5b9fc0` | 执行级（部分），首批已落 | `0x6f668e40` 种族支；`vt+0x42c` 返非 0 支；魔免门；`kind=0` 支 |
| `AUdc` | vt+0x424=`0x6f5b74b0` | 目标类判定已落；施加体注记级 | 体级 |
| `AHtb`/`ANfb` | vt+0x424=`0x6f56e3f0` | 命中侧共享核已落（首批） | 发射体 `0x6f56e3f0`、弹道核 `0x6f56ea20`、slot42/214/216 语义 |
| `AHtc`/`AOws`/`AUfn` | `0x6f56e410`／`0x6f56da80` | 共享核已落（首批） | 三类自身效果体；挂 Buff 槽 `vt+0x430` 三体 |
| `AOsh`/`AUcs` | `0x6f4eda00`/`0x6f4edac0`/`0x6f4efba0` | 注记级 | 体级 |
| `AOcl` | `0x6f4ac2e0`/`0x6f4c4d00` | 注记级 | 体级；在库未登记伪码 `FUN_6f4c53e0` 可作取证起点 |
| `AEbl` | vt+0x418=`0x6f4abe80` | 所引核 `0x6f634b40` 转录级已落（续批） | 体级 `0x6f4abe80`；是否在核的 28 callers 内未登记 |
| `AHwe`/`AOsf` | `0x6f56f460`/`0x6f4efa60`（＋`0x6f4f7de0`） | 注记级 | 体级 |
| `Ablo` | `0x6f4ac020`/`0x6f49c530` | 注记级 | 体级 |
| `Aply` | vt+0x424=`0x6f612f50` | 注记级（单站钉） | 体级；bit30 门与 `vt+0x43c` |
| `ANcl` | vt+0x418/424/428→`0x6f4d1510` | 跟进体已落（R78） | `vt+0x398`（`0x6f4d1590`）等引导持续体 |
| `AHbz` | vt+0x418=`0x6f4abf10` | 停止/自停侧已落 | 入口体 `0x6f4abf10`、波次实体注入 `0x6f4be2c0` |
| `AHfs` | vt+0x418=`0x6f5b9850` | 收尾门已落 | 入口体、火区 `0x6f5b6b50` |
| `AUdd` | vt+0x418=`0x6f5b71c0` | 注记级 | 体级 |
| `AEsf` | vt+0x3c0=`0x6f56ec80` | 注记级（直接覆盖类） | 体级 |

## 未决项＝未闭类逐类清单（沿留取证窗）

**表 1｜46 个 `vt+0x3c0` 直接覆盖类＝23 个实现，库内伪码/汇编数全为 0**（第五批重跑同值；类名去 `CAbility` 前缀）

| `vt+0x3c0` 实现 | 类数 | 类 | 库内面 |
| --- | --- | --- | --- |
| `0x6f3eca50` | 1 | ItemRevealMap | 无 |
| `0x6f4ae020` | 1 | Avatar | 无 |
| `0x6f4ae140` | 1 | Battlestations | 摘要 |
| `0x6f4ae2d0` | 1 | BerserkerRage | 证据档、摘要 |
| `0x6f4ae3f0` | 1 | StandDown | 无 |
| `0x6f4ef7a0` | 1 | Revenge | 无 |
| `0x6f4ef7c0` | 2 | HowlOfTerror、Roar | 摘要 |
| `0x6f4efa60` | 2 | SpiritTroll、SpiritWolf | 证据档、摘要、探针 |
| `0x6f531500` | 1 | ItemChangeTOD | 摘要 |
| `0x6f5315b0` | 14 | AvengerForm、BearForm、Burrow、ChemicalRage、CorporealForm、EtherealForm、Metamorphosis、Morph、Mount、Phoenix、RavenForm、RoboGoblin、StoneForm、Submerge | 无 |
| `0x6f531670` | 1 | Retrain | 无 |
| `0x6f56ec30` | 1 | CargoDropInstant | 证据档、摘要 |
| `0x6f56ec80` | 1 | Starfall（`AEsf`） | 摘要、探针 |
| `0x6f56ef60` | 1 | Tranquility | 摘要、探针 |
| `0x6f56f210` | 1 | Voodoo | 摘要 |
| `0x6f56f460` | 9 | LavaMonster、MechanicalCritter、Scout、SpiritOfVengeance、SummonGrizzly、SummonQuillbeast、SummonWarEagle、WaterElemental（`AHwe`）、WateryMinion | 证据档、摘要、探针 |
| `0x6f56f570` | 1 | Whirlwind | 无 |
| `0x6f56f6f0` | 1 | WindWalk | 无 |
| `0x6f5baff0` | 1 | DivineShield | 摘要 |
| `0x6f613390` | 1 | Immolation | 摘要 |
| `0x6f613630` | 1 | MeatDrop | 无 |
| `0x6f613670` | 1 | MirrorImage | 摘要 |
| `0x6f613920` | 1 | SummonPhoenix | 证据档 |

**表 2｜11 个「raw 伪码在库、未登记」的效果槽函数**（本批独立通道③逐件复现）

| 地址 | 所属类与槽 | 伪码来源 | 现状 |
| --- | --- | --- | --- |
| `0x6f3ebc50` | Renew／Repair／Restoration 的 `vt+0x420` | `out-20261117070355-e0258-g-credit-2ha8.json` | 仅 E-0336 站级提及 |
| `0x6f3ebef0` | 同三类 `vt+0x424` | 同上 | 零提及 |
| `0x6f4c6e10` | ChainLightning／HealingWave 的 `vt+0x43c` | `out-20261212083439-e0313v-splatstrip-ev9-a-a9v4.json` | E-0313 EV10 登记槽位归属＋`@0x6f4c6e72` 九条同构窗，体未转录 |
| `0x6f5306d0` | ItemGiveGold 的 `vt+0x428` | `out-20261117070739-e0258-m-take-ogq4.json` | 零提及 |
| `0x6f5afae0` | ForkedLightning 的 `vt+0x438` | `out-20261211120149-e0313u-splatstrip-ev8-b-ug6s.json` | 零提及 |
| `0x6f5b6250` | ForkedLightning 的 `vt+0x434` | 同上 | 零提及 |
| `0x6f5c0a90` | ForkedLightning 的 `vt+0x430` | `out-20261211120150-e0313u-splatstrip-ev8-c-cuda.json` | 零提及 |
| `0x6f5b94b0` | Exhume 的 `vt+0x428` | `out-20261116165728-ev-p2-deathsource-j-callers-uznz.json` | E-0336 站级提及＋≤14 条体头窗，体未转录 |
| `0x6f60b170` | ManaBurn 的 `vt+0x438` | `out-20261211120151-e0313u-splatstrip-ev8-d-hxux.json` | 零提及 |
| `0x6f6103e0` | ManaBurn 的 `vt+0x434` | 同上 | 零提及 |
| `0x6f617990` | ManaBurn 的 `vt+0x430` | 同上 | 零提及 |

**缺口清单**：

- **G0** 表 1 的 46 类清单探针化登记（已机械枚举，未经探针双跑登记）。
- **G1** 逐类体级转录：`AHtb`/`ANfb` 发射体 `0x6f56e3f0`＋弹道核 `0x6f56ea20`；`AUdc` 体 `0x6f5b74b0`；`AHtc`/`AOws` `0x6f56e410`；`AUfn` `0x6f56da80`；`AOsh`/`AUcs` `0x6f4eda00`/`0x6f4edac0`/`0x6f4efba0`；`AOcl` `0x6f4ac2e0`/`0x6f4c4d00`；`AEbl` 体 `0x6f4abe80`；`AHwe` `0x6f56f460`；`AOsf` `0x6f4efa60`＋`0x6f4f7de0`；`Ablo` `0x6f4ac020`＋`0x6f49c530`；`Aply` `0x6f612f50`；`vt+0x430` 三挂 Buff 体 `0x6f562000`/`0x6f561d10`/`0x6f561b30`；`vt+0x42c` 逐类取值器。
- **G2** uc_emu32 执行向量：三核 `0x6f56a7f0`/`0x6f573b10`/`0x6f56b690`；`0x6f5c5210` 的 `0x6f668e40` 返非 0 支；`AHhb` 体 kind=0 支与魔免门；`0x6f634b40`（转录级零向量）。
- **G3** 引导类效果入口：`0x6f4abf10`＋波次实体注入 `0x6f4be2c0`、`0x6f5b9850` 火区、`0x6f5b71c0`、直接覆盖类 `0x6f56ec80`。
- **G4** 勘正候选三／四裁定（`AEbl` 行「计算合法落点」读法；两处调用方向）。
- **G5** E-0169 R416 沿留①②原样（`0x6f661060` 十一参语义；slot47 两句柄对归属＝运行期他机）。
- **G6** `spell/effect` 产品面接线进对局运行链＝后续接线窗。
- **G7** 未做：按 DotA 实际引用的基能力排取证优先级（需解析 `war3map.w3a` 基能力码列并与 4CC↔RTTI 类表对拍）。
- **G8** `docs/evidence/e0264.md` 消费注记回写（增补十三⑦→`spell::effect::terrain_sample`）；该档仍为陈旧基 M 件，待归属窗回写。

## 实现范围

无。零 crates 改动、零共享档改动；账目只有本记录。

## 验证结果（零 crates 改动，cargo 门不适用；全量未跑〔多窗口令〕）

| 命令 | 退出码 | 读数 |
| --- | --- | --- |
| `python -I .local/dota-speceff4-w/xref_effect_slots.py D:/code/GameCode/war3rs` | 0 | 272／46／854；raw 解析 2461；有伪码 20／仅文档 156／全无 678／crates 引用 42 |
| `cmp` 本窗 TSV 对第四批 TSV | 0 | 逐字节相同，sha256 `2001661841b472be6bb92787f2c72c9a22daf235a1bf9df89d6fc761b116f2c7` |
| `python -I .local/dota-speceff4-w/b5check.py D:/code/GameCode/war3rs c7894663`（开工 `175d1596` 与落库前 `b00946ac` 各一跑） | 0／0 | 新增 3462→4134 行均零命中；盘面九件→七件均零新增提及；JSON 4777 件扫描 51 有出现／9 零出现、体级词语境 13 个全为已知面（两跑同值） |

- 定向套件（`battle_spell_closure_e0310` 等）未跑：本批零代码改动，沿第三、四批先例不占共享构建；上一次读数见 `dota-speceff3-w-20261217.md`（`a1c285ed`，四套件 7/7＋10/10＋10/10＋8/8），该面自 `a1c285ed` 起零变动。
- `evidence_index_format` 未跑：EVIDENCE.md／TRACKS.md 索引 token 零触碰。
- 工作件与日志留 `.local/dota-speceff4-w/`（`xref_effect_slots.py`、`effect_slot_xref.tsv`、`xref.log`、`b5check.py`、`b5check.log`），不入仓。

## 账目与收尾

- 账目＝本记录单文件（纯文档，零行为改动）。`docs/DOTA_STATUS.md` §4 行现文已是「余类只有槽址钉和注记串，须先补取证」，本批不改变该结论，零触碰；台账、`tr-battle.md` 前沿行、EVIDENCE.md、TRACKS.md 零触碰。
- 他窗在途件零触碰零代修零卷入（Codex M 面；BATTLE-CLOSURE-EV 续棒 R439 两件未跟踪；FONT-EV7、RENDER-MTX10 留盘件；DOTA-BUY-W 入口域）。

## 沿留移交

1. **同面不要再派写码窗**：取证落库前，写码窗零可落（第五批复核结论不变）。
2. **取证窗（技能效果体域）起点**：表 2 的 11 件（伪码已在库，只需零桥 capstone 钉字节＋转录入档＋探针双跑）→ `0x6f4c53e0` 跳链回调 → G1 所列体/核（先 `0x6f56e3f0`/`0x6f56ea20`/`0x6f5b74b0`/`0x6f56e410`/`0x6f56da80`）→ 表 1 的 23 个共享体 → `vt+0x430` 三体与 `vt+0x42c`。两处已登记的局部窗口（`0x6f5b94b0` 体头窗、`0x6f4c6e10@0x6f4c6e72` 同构窗）可作该两体的取证起点。
3. G0–G8 原样接转；取证落库后才轮到 `spell/effect` 接线窗。
