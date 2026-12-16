# DOTA-SPECEFF-W 任务记录（2026-12-17，DotA 样本技能效果体消费落码·首批闭合面）

## 目标

消费 `docs/DOTA_STATUS.md` §4「具体技能效果｜明确缺口」（`crates/war3/src/world_runtime/spell/mod.rs` 头注 `U-S20`）：逐类先查库，证据闭合的效果体落码进 `spell/effect.rs` 承载形；不闭合的类逐类登记证据缺口沿留。零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。

## 开工对账

- 调度基点 `db66ccc9`；开工 `git fetch` 后 HEAD＝origin/main＝`8b6daab2`（班中 `7c9fd34b` AUDIO-STUB-EV／`f905d3c0` RENDER-MTX8-EV／`8b6daab2` BATTLE-QCLS-EV2）；落库前再 fetch＝`e0977e75`（再添 `b1b210ac` RENDER-MTX9-EV／`ec5ef1d2` DOTA-TICK-W／`e0977e75` FONT-EV6）。六笔均与本窗文件面零交集。
- `docs/DOTA_STATUS.md` §4「具体技能效果」行开工现文未变＝任务面未被消费。
- 基准身份（`sha256sum` 路径只作实参）：`Game.dll` `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`、`War3.exe` `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`，与 E-0310 头一致；`tasklist` 无 War3.exe 进程。
- REA 桥自核：`node D:/tools/rea-snapshots/rea-job.mjs --status`＝驱动未运行、Ghidra 桥冷、队列 29。本窗为纯消费写码窗、零 job，未用桥也未另开零桥取证。
- 同名警示核对：battle 台账／`spell::precast` 域的 `U-S20`（能力名↔驻留 id 不对拍）与本窗 `U-S20`（效果体未逐类落地）同名异域，本窗零触碰前者。
- 任务书所指项目记忆 `war3rs-battle-spell-vt394-vs-vt3c0.md` 带前缀文件名不存在，实际文件＝同目录 `battle-spell-vt394-vs-vt3c0.md`（已读并照做：效果体查 `vt+0x3c0` 与 SimpleSpell 五路，不查 `vt+0x394`）。

## 证据 ID 与资源/REA 依赖

| E-ID | 节 | 本窗消费面 | 摘要钉值（LF 归一 sha256，套件装载即核） |
| --- | --- | --- | --- |
| E-0310 | 增补三 Q3（第 1/2 点、表 `AHhb`/`AUdc` 行） | 真实生效槽勘正；两表八组目标位；神圣之光治疗/伤害体；17 代表簇槽钉 | `e0310-us1-us2-us4-static.txt` `70483d08…a5977c`（81/81）；`e0310-us1-us2-us4-emu.txt` `ea271473…951932`（51/51，V32–V36） |
| E-0169 | 增补九（R416 定谳①②、T1/T2/T3 全转录）；增补十（R417 定谳③-1..⑦、⑤） | AOE 扫圆核 `0x6f56a7f0`、逐目标回调 `0x6f573b10`（壳 `0x6f573c10`）、雷击弹体命中体 `0x6f56b690`、slot167 透传薄壳 `0x6f3ede60`、二段转发 `0x6f46e090`、订单受理门 `0x6f654740` 站形、`'BPSE'` 键 | `ability-host-names-ev.txt` `a514d124…575a2b`（78/78）；`ability-tail-ev.txt` `2bda2887…0399d7a`（70/70） |
| E-0240 | 班B（`0x6f685690` 九域）、班C（`0x6f6b19e0` 即时域、`0x6f6af530` 逐目标应用） | 构造器实参序（amount 指针／dt 位掩码／源／flags／weapontype）；`0x6f661060` 十一参空间枚举请求同形；尾段 `0x6f662780`→`0x6f6510a0` | `parallel-ev-damage-20261116_master.txt`（详情档无 sha256 登记，套件只做原句在场核） |
| E-0340 | 增补二（`CUnit+0x248` 分类位和 12 词位表） | undead 位 `0x2` | —（详情档原句在场核） |

资源依赖：零（纯源码消费，不读语料）。REA 依赖：零。

## 查库结论＝逐类闭合状态（开工现读）

「注记级」＝`evidence/parsers/probe_e0310_us1_us2_us4_static.py` L395–411 的硬编码描述串：只有槽址被真字节钉住，描述内容未被机械核验，不构成可落码证据。

**46 个 `vt+0x3c0` 直接覆盖类：完整清单在库零登记**——同探针 L331–348 在内存算出 `vt3c0_overrides` 却只打印计数，具名者仅 `AHwe`/`AOsf`/`AEsf` 三类。

| 4CC | RTTI 类 | 生效槽 | 闭合状态 | 缺口 |
| --- | --- | --- | --- | --- |
| `AHhb` | CAbilityHolyBolt | vt+0x424=`0x6f5b9fc0` | **执行级（部分）**：目标类判定 V32＋治疗/伤害体 V34–V36 → 已落 | `0x6f668e40`（GetUnitRace 核）返非 0 支；`vt+0x42c` 返非 0 支；魔免门真体；`kind=0` 支 |
| `AUdc` | CAbilityDeathCoil | vt+0x424=`0x6f5b74b0` | **执行级（部分）**：目标类判定 V33 → 已落 | 施加体（负治疗弹道／伤害弹道）仅注记；种族支同上 |
| `AHtb`/`ANfb` | CAbilityThunderBolt/FireBolt | vt+0x424=`0x6f56e3f0` | **转录级（共享核）**：弹体命中/终局处理 `0x6f56b690` → 已落 | 发射体 `0x6f56e3f0`、弹道核 `0x6f56ea20`、slot42/214/216 语义、两句柄对施法者/目标归属 |
| `AHtc`/`AOws`/`AUfn` | CAbilityThunderClap/Stomp/FrostNova | vt+0x428=`0x6f56e410`／vt+0x424=`0x6f56da80` | **转录级（共享核）**：AOE 扫圆 `0x6f56a7f0`＋逐目标回调 `0x6f573b10` → 已落 | 三类各自的体、挂 Buff 槽 `vt+0x430`（`0x6f562000`/`0x6f561d10`/`0x6f561b30`）、震屏、`0x6f661060` 十一参逐参语义 |
| `AOsh`/`AUcs` | Shockwave/CarrionSwarm | vt+0x418=`0x6f4eda00` | 注记级，未落 | `0x6f4eda00`/`0x6f4edac0`/线波核 `0x6f4efba0` 体级 |
| `AOcl` | ChainLightning | vt+0x424=`0x6f4ac2e0` | 注记级，未落 | 跳链核 `0x6f4c4d00` 体级 |
| `AEbl` | Blink | vt+0x418=`0x6f4abe80` | 注记级，未落 | 体级＋落点核 `0x6f634b40` |
| `AHwe`/`AOsf` | WaterElemental/SpiritWolf | vt+0x3c0=`0x6f56f460`/`0x6f4efa60` | 注记级，未落（直接覆盖类） | 体级＋清旧狼 `0x6f4f7de0` |
| `Ablo` | Bloodlust | vt+0x424=`0x6f4ac020` | 注记级，未落 | 体级＋buff `0x6f49c530` |
| `Aply` | Polymorph | vt+0x424=`0x6f612f50` | 注记级，未落（E-0250 扫描仅钉 `0x6f612f6a push 0x6fbb81d4→call [eax+0x124]` 一站） | bit30 门与变形槽 `vt+0x43c` |
| `AHbz`/`AHfs`/`ANcl`/`AUdd`/`AEsf` | Blizzard/FlameStrike/Channel/DeathAndDecay/Starfall | vt+0x418 等（`AEsf` 为直接覆盖类 vt+0x3c0=`0x6f56ec80`） | S11 引导模型已落 `spell/channel.rs`（V15–V24）；**效果体本身**注记级，未落 | 波次实体注入 `0x6f4be2c0`、火区、效应实体体级 |

任务书预估「首批 10–15 类」；在库实况只支持上述两类执行级与两组共享核的转录级，落码范围按实况收窄，其余不写猜测回退。

## 实现范围

- `crates/war3/src/world_runtime/spell/effect.rs`（增量）
  - `target_kind_index`／`target_kind`：`0x6f5c5210(ecx=表, edx=施法者, target)` 三位下标 `(enemy<<2)|(ally<<1)|undead`（V32/V33 八组合枚举序；undead＝`CUnit+0x248` 的 `0x2` 位）。
  - `holy_bolt_apply(kind, ethereal, data_a, ethereal_bonus)`：`+1` 治疗 `DataA`（虚无乘加成）、`-1` 伤害 `DataA/2` 带 dt 位掩码位 13；**撤掉旧「非亡灵全额无旗」支与 `undead` 入参**。
  - `EffectOp::Damage.flags` → `dt_bitmask`；`DAMAGE_FLAG_UNDEAD` → `HOLY_BOLT_DT_BITMASK`；新增 `FN_TARGET_KIND`、`UNIT_CLASS_UNDEAD`；声明两子模块；头注补消费段与勘正段。
- `crates/war3/src/world_runtime/spell/effect/aoe_scan.rs`（新）
  - `scan_flags`＝`(targs&0xffff0fff)|0x10000|arg3?0x8000`；`EnumerateRequest::stack_args`＝十一栈参 `(回调壳, 记录, 0xb, Area, x, y, 0x1d, 旗, 施法者, -1, 0x1f)`；`aoe_scan`＝扫圆核 `0x6f56a7f0` 逐句（惰解施法者→Area→slot167 透传门→记录清零与 `[0]=abil`→枚举→尾段两调）。
  - `aoe_target_apply`＝逐目标回调 `0x6f573b10` 逐句（slot71 门→slot194＋订单受理门→有效支取 DataA／缺省支取 0.0→归属惰解→slot267→伤害包构造（复用 `world_runtime::damage::WidgetDamageData` 单源）→承伤槽→门→`record[id+1]`→slot69 过滤→有效支挂 Buff）。
- `crates/war3/src/world_runtime/spell/effect/missile_hit.rs`（新）：`missile_hit`＝`0x6f56b690` 逐句（句柄对 A→门→`[this+0xb0]` 非零则 Spell Shield 拦截→slot42 终局／主效果路首调→句柄对 B→五连门→`'BPSE'` `Unit_FindAbility(unit_a; 'BPSE',0,0,1,1)`→有则就地构造＋slot216，无则借缺省记录→slot214→二段转发）。两句柄对以 `unit_a`/`unit_b` 中性命名。
- `crates/war3/src/world_runtime/spell/mod.rs`：头注 `effect` 条目与 `U-S20` 边界更新。
- `crates/war3/tests/battle_spell_effectbody_e0310_e0169.rs`（新，10 测）：四份摘要 sha256 钉；期望值与输入值自摘要/探针源/转录字节机械解析（V32/V33 表、V34–V36 三行、代表簇 17 行逐类对合、T1/T2/T3 的 rel32 目标／imm8／imm32／间接槽／分支目标／压栈序／extent 字节数、E-0240 原句）。
- `crates/war3/tests/battle_spell_closure_e0310.rs`：`effect_core_vectors` 的三条旧钉按 V36 真字节配置改写（去 `undead` 入参、`flags`→`dt_bitmask`）。

模型均为显式输入的纯函数（沿用 `channel.rs` 的动作序承载形），**尚未接线进对局运行链**。

## 消费勘正（登记于 `docs/evidence/e0310.md` 消费注记三与 `docs/evidence/e0169.md` 消费注记，取证原文不翻）

1. R78（4665b706）落码的 `holy_bolt_apply`「非亡灵→全额 `DataA`、无旗」支无证据且与 V36 相抵：探针 `run_holybolt(-1, False, 400.0)` 目标未写 `+0x248`（非亡灵）、`+0x158=0`，真字节仍产 `('BuildDmg', 200.0, '0x2000')`——伤害支不读亡灵位。已撤。
2. E-0310 增补三「旗标 `0x2000`/`0x40000`」实为 `0x6f685690` 构造器第 2 栈参＝dt 位掩码（E-0240 班B「`+0x14 dt 位掩码 1<<(dt&31)`」、班C 站形、探针钩子读位 `r32(a+4)`），即位 13／位 18；E-0169 回调的 slot267（`vt+0x42c`）返回值同落此位。
3. 消费期互证：T3 十一栈参压栈序与 E-0240 班C `FUN_6f661060(LAB_6f6af6b0, &ctx, 0xb, 半径, x, y, 0x1d, param_6, 源, -1, 0x1f)` 逐位同形。

## 验证结果（聚焦口径，全量未跑〔多窗口令〕）

| 命令 | 退出码 | 读数 |
| --- | --- | --- |
| `cargo test --workspace --test battle_spell_effectbody_e0310_e0169 --test battle_spell_closure_e0310 --test battle_spell_e0310` | 0 | `battle_spell_closure_e0310` 10 passed/0 failed；`battle_spell_e0310` 8/0；`battle_spell_effectbody_e0310_e0169` 10/0 |
| `cargo test --workspace --lib spell::effect` | 0 | 16 passed/0 failed（1182 filtered out） |
| `cargo check -p war3` | 0 | 零警告 |
| `rustfmt --edition 2021 --check`（mod.rs／effect.rs／aoe_scan.rs／missile_hit.rs／两套件） | 0 | 六文件全 0 |

- 日志：`.local/dota-speceff-w/test-integ4.log`、`test-lib3.log`、`check-final3.log`。构建期仅 `Compiling war3` 一件（本窗改源所致），未见整库重编。
- 自检红三轮，全在测试侧，产品行为自首轮「摘要机械解析对合」起未变：①集成首轮 5 红＝解析钉值缺陷（`[PASS]` 的方括号被当成表首、`0x` 前缀未剥、`mov eax,` 后无空格、把 `0x6fbb81d4` 指针位型当成浮点值、二段转发薄壳钉块被我的脚本替换吃掉）；②lib 两红＝自身期望值笔误（`0x10000|0x8000` 误写 `0x19000`；死亡缠绕表下标 5、4 读错，两度订正）。
- lib 测试目标里的 5 条既有警告（`duplicated attribute`、`unused variable: len/push`、`device_prim_table`）不在本窗文件。
- `evidence_index_format` 未跑：EVIDENCE.md／TRACKS.md 索引 token 零触碰。

## 未决项＝逐类证据缺口（沿留取证窗）

- **G0** 46 个 `vt+0x3c0` 直接覆盖类完整清单的机械枚举与登记（272 派生类中 `vt+0x3c0 ∉ {0x6f3ecb70,0x6f3ecdb0}` 者）。
- **G1** 逐类效果体体级转录：`AHtb`/`ANfb` 发射体 `0x6f56e3f0`＋弹道核 `0x6f56ea20`；`AUdc` 体 `0x6f5b74b0`；`AHtc`/`AOws` 体 `0x6f56e410`；`AUfn` 体 `0x6f56da80`；其后 `AOsh`/`AUcs`（`0x6f4eda00`/`0x6f4edac0`/`0x6f4efba0`）、`AOcl`（`0x6f4ac2e0`/`0x6f4c4d00`）、`AEbl`（`0x6f4abe80`/`0x6f634b40`）、`AHwe`（`0x6f56f460`）、`AOsf`（`0x6f4efa60`/`0x6f4f7de0`）、`Ablo`（`0x6f4ac020`/`0x6f49c530`）、`Aply`（`0x6f612f50`）。
- **G2** 挂 Buff 槽 `vt+0x430` 三体 `0x6f562000`/`0x6f561d10`/`0x6f561b30`；能力 `vt+0x42c`（slot267）逐类取值器。
- **G3** 执行向量（uc_emu32）：三核 `0x6f56a7f0`/`0x6f573b10`/`0x6f56b690`；`0x6f5c5210` 的 `0x6f668e40` 返非 0 支；`AHhb` 体 `kind=0` 支、魔免门与 `vt+0x42c` 返非 0 支。
- **G4** 引导五类效果体（波次实体注入 `0x6f4be2c0`、火区、效应实体）。
- **G5** E-0169 R416 沿留①②原样（`0x6f661060` 十一参逐参语义与跳表各臂；slot47 两句柄对施法者/目标归属＝运行期他机）；R417 沿留①–⑥原样。
- **G6** `spell/effect` 产品面接线进对局运行链（施法状态机→效果体→伤害包/治疗/挂 Buff 的宿主接线）＝后续接线窗。

## 账目

`docs/evidence/e0310.md`（认领块一行＋消费注记三）／`docs/evidence/e0169.md`（消费注记）／`docs/DOTA_STATUS.md`（§4 行、依据表技能行、§8 记录）／`.zcode/plans/battle-parity-ledger.md`（R434 节）／`docs/tracks/tr-battle.md`（前沿行 R434 置顶）／crates 五源件＋一套件／本记录。共享文档增量自落位前一刻 HEAD blob（`e0977e75`）纯 LF 构造，BLOBFILE＋显式 `--base`；EVIDENCE.md／TRACKS.md 零触碰；他窗在途件零触碰零代修零卷入。

## 接棒注记（DOTA-SPECEFF2-W，2026-12-17）

- 本窗（`sess_6f47eff5`）于本地 01:53 停更、零落库，由接棒窗 DOTA-SPECEFF2-W 按死窗留盘件配方消化：上列留盘件逐块对照 E-0310 增补三 Q3、E-0169 增补九/十 T1–T3 转录与 emu 探针源复核，结论＝合格，**产品码零改动接手**；接棒复核记录见 `.zcode/plans/dota-speceff2-w-20261217.md`。
- 原文照录不改；与落库事实的三处出入以接棒窗为准：①落库窗名＝DOTA-SPECEFF2-W（本窗为起草窗）；②文档增量由接棒窗在 `.local/dota-speceff2-w/` 重写（增补接棒注记、R434 让号指引，e0169 消费注记增收「增补九『两栈参形』速记勘正候选」）；③验证读数经接棒窗复跑一致（三套件 10/0＋8/0＋10/0、lib 16/0、`cargo check -p war3` 零警告、rustfmt 六文件全 0）。
