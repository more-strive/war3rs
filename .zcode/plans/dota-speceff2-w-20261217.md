# DOTA-SPECEFF2-W 任务记录（2026-12-17，DotA 样本技能效果体消费落码·接棒判死窗）

## 目标

接棒判死窗 DOTA-SPECEFF-W：消化其留盘件并把 `docs/DOTA_STATUS.md` §4「具体技能效果｜明确缺口」的首批闭合面落库。逐类先查库，证据闭合的效果体落码进 `spell/effect.rs` 承载形；证据不闭合的类逐类登记证据缺口沿留。零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台；不写猜测回退。

## 开工对账

- 调度基点 `e0977e75`；开工 `git fetch` 后 HEAD＝origin/main＝`e0977e75`（同点，无前移）。
- 前身窗现态：`ListSessions` 命中 `sess_6f47eff5-7d0d-45a8-89f9-9bebf9c53e42`（status=unknown，updatedAt 2026-12-16T17:53:08Z＝本地 12-17 01:53）；`git log` 零 SPECEFF 提交＝判死三证齐（updatedAt 停滞／不可达态／产出未落库），无复活撞车。`ReadSession` 按 id 直读被拒（outside trusted scope），改经 `ListSessions` 取状态。
- 任务书所指项目记忆 `war3rs-battle-spell-vt394-vs-vt3c0` 实际文件名无前缀（`battle-spell-vt394-vs-vt3c0.md`），已读并照做：效果体查 `vt+0x3c0` 与 SimpleSpell 五路，不查 `vt+0x394`。
- 基准身份（路径只作 `sha256sum` 实参）：`Game.dll` `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`、`War3.exe` `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`，与 E-0310 头一致；`tasklist` 无 War3.exe 进程。
- REA 桥自核：`node D:/tools/rea-snapshots/rea-job.mjs --status`＝驱动未运行、Ghidra 桥冷、队列 32。本窗为纯消费写码窗、零 job，不依赖桥；是否预热留用户裁决。
- 同名警示核对：battle 台账／`spell::precast` 域的 `U-S20`（能力名↔驻留 id 不对拍）与本窗 `U-S20`（效果体未逐类落地）同名异域，零触碰前者。
- 取号：HEAD 台账真身末节现读 R433。BATTLE-UIREAL-EV（`sess_f53efeb0`）与本窗前身同批卸载（updatedAt 停本地 01:53:50、零落库），其留盘件 `evidence/parsers/probe_battle_uireal_ev.py`／`evidence/summaries/battle-uireal-ev-r434.txt` 文件名带 r434，属在途预占未落库。本窗按「先落库保号、后到让号」取 R434，并在台账节登记让号指引（UIREAL 接棒窗按末节现读顺延）。

## 前身窗留盘件复核（逐块对照证据档；结论＝合格接手）

| 留盘件 | 复核依据 | 结论 |
| --- | --- | --- |
| `crates/war3/src/world_runtime/spell/effect.rs`（M） | E-0310 增补三 Q3 表 `AHhb`/`AUdc` 行；emu 摘要 V32–V36；探针 `eval_target_kind`／`run_holybolt` | 合格 |
| `spell/effect/aoe_scan.rs`（新） | E-0169 增补九 T2/T3 全转录逐句；增补十 定谳③-1..③-4 | 合格 |
| `spell/effect/missile_hit.rs`（新） | E-0169 增补九 T1 全转录逐句；增补十 定谳③-5..③-7、⑤ | 合格 |
| `spell/mod.rs`（M，头注） | 与上三者一致 | 合格 |
| `crates/war3/tests/battle_spell_effectbody_e0310_e0169.rs`（新，10 测） | 期望值与输入值自摘要行／探针源／转录字节机械解析；四份摘要 LF 归一 sha256 钉 | 合格 |
| `crates/war3/tests/battle_spell_closure_e0310.rs`（M，三条旧钉） | 随 `holy_bolt_apply` 签名变更同步；全仓调用方普查仅此一处（余为 `effect.rs` 自身与新套件） | 合格 |
| `.zcode/plans/dota-speceff-w-20261217.md`（新） | 内容与代码、证据一致 | 接收入库，文末追记接棒注记 |
| `.local/dota-speceff-w/`（inc_*＋assemble.py） | 内容与代码、证据一致 | 作底稿；本窗在 `.local/dota-speceff2-w/` 重写增量件（接棒注记＋现读验证数＋让号指引），原件零触碰 |

复核要点五条（已写入台账 R434 节「接棒复核定谳」）：

1. T1 逐句对合 `missile_hit`：盾检门 `[+0xb0]≠0 ∧ edi≠0`→`0x6f46e2a0(edi,[+0xac],[+0xb0],0)` 非零→slot42 终局；主效果路 `unit_b==0`（`0x6f56b703 je`）与 `edi==0`（`0x6f56b70b je`）两早退确在字节里，其后四连门（`+0x5c&0x100`／`byte +0x20&8`／slot69 `al&8`／slot71）；`'BPSE'` 五栈参 `(0x42505345,0,0,1,1)`；slot214／slot216 实参序与 `0x6f46e090(ecx=edi; rec)` 全相合。
2. T2 逐句对合 `aoe_target_apply`：构造器站 `0x6f573b84..0x6f573ba1` 完整压栈序＝`(规格块, slot267 值, owner, flags, 0)` 五栈参，产品六参构造（`source, 0, flags, amount, dt_bitmask, 0`）逐位对合。增补九定谳②速记「此站两栈参形」系行文不精确——本窗新增登记为 e0169 消费注记的勘正候选（不翻原文）。承伤槽 `vt+0x120(&out,&packet,0,0)`、`record[slot59+1]=门后单位`、挂 Buff 门 `[ebp-4]==0` 全相合。
3. T3 逐句对合 `aoe_scan`：十一栈参逐位 `(回调壳,记录,0xb,Area,x,y,0x1d,旗,施法者,-1,0x1f)`；`0x6f3ede60(abil; arg1,arg2)`；memset `push 0x44/lea/push 0/push` 序；尾段 `0x6f662780(caster,&record[1],&0.0f)`→`0x6f6510a0(edx=&record[1]; arg1,arg2,&area)` 全相合。
4. emu 探针源核 `run_holybolt`：`0x6f5c5210` 挂桩直返 kind；`BuildDmg` 钩子 `(5,0)`＝五栈参、读位 `r32(a+4)`＝第 2 栈参；V36 夹具未写 `target+0x248`。两条消费勘正（伤害支不读亡灵位／`0x2000`＝dt 位掩码位 13）成立。
5. 新套件期望值全自摘要行、探针源、转录字节机械解析（rel32 目标自 `e8` 字节解码），无抄实现。

产品码零改动接手。

## 证据 ID 与资源/REA 依赖

| E-ID | 节 | 消费面 |
| --- | --- | --- |
| E-0310 | 增补三 Q3（第 1/2 点、表 `AHhb`/`AUdc` 行） | 真实生效槽勘正；两表八组目标位；神圣之光治疗/伤害体；17 代表簇槽钉 |
| E-0169 | 增补九（T1/T2/T3 全转录）；增补十（定谳③-1..⑦、⑤） | AOE 扫圆核、逐目标回调、雷击弹体命中体及七协作体站形 |
| E-0240 | 班B（`0x6f685690` 九域）、班C（即时域站形） | 构造器实参序；`0x6f661060` 十一参请求同形；尾段同形 |
| E-0340 | 增补二（`CUnit+0x248` 分类位和词位表） | undead 位 `0x2` |

资源依赖：零（纯源码消费，不读语料）。REA 依赖：零。

## 实现范围

接手的前身窗落码（零改动）：

- `spell/effect.rs`：`target_kind_index`／`target_kind`（`0x6f5c5210` 三位下标 `(enemy<<2)|(ally<<1)|undead`）；`holy_bolt_apply` 修正（撤「非亡灵全额无旗」支、签名去 `undead` 入参）；`EffectOp::Damage.flags`→`dt_bitmask`；声明两子模块。
- `spell/effect/aoe_scan.rs`：`scan_flags`／`aoe_scan`（`0x6f56a7f0`）／`aoe_target_apply`（`0x6f573b10`）。
- `spell/effect/missile_hit.rs`：`missile_hit`（`0x6f56b690`）。
- `spell/mod.rs` 头注；套件 `battle_spell_effectbody_e0310_e0169.rs`（新）；`battle_spell_closure_e0310.rs` 旧钉修正。

本窗新增＝文档层：`.zcode/plans/battle-parity-ledger.md` R434 节；`docs/tracks/tr-battle.md` 前沿行 R434；`docs/evidence/e0310.md` 认领行＋消费注记三；`docs/evidence/e0169.md` 消费注记；`docs/DOTA_STATUS.md` §4 行、依据表技能行、§8 记录；本记录；前身窗记录的接棒注记。

模型均为显式输入的纯函数，**尚未接线进对局运行链**。

## 未决项＝逐类证据缺口（原样沿留取证窗）

逐类闭合状态全表与 G0–G6 见 `.zcode/plans/dota-speceff-w-20261217.md`（前身窗起草）。摘要：

- 执行级已落：`AHhb`（目标类判定＋治疗/伤害体）、`AUdc`（目标类判定）。
- 转录级已落（共享核，零执行向量）：`AHtc`/`AOws`/`AUfn` 的 AOE 扫圆核＋逐目标回调；`AHtb`/`ANfb` 的弹道命中侧。
- 注记级未落（须体级转录）：`AHtb`/`ANfb` 发射体 `0x6f56e3f0`＋弹道核 `0x6f56ea20`；`AUdc` 体 `0x6f5b74b0`；`AHtc`/`AOws` 体 `0x6f56e410`；`AUfn` 体 `0x6f56da80`；`AOsh`/`AUcs`（`0x6f4eda00`/`0x6f4edac0`/`0x6f4efba0`）；`AOcl`（`0x6f4ac2e0`/`0x6f4c4d00`）；`AEbl`（`0x6f4abe80`/`0x6f634b40`）；`AHwe`（`0x6f56f460`）；`AOsf`（`0x6f4efa60`/`0x6f4f7de0`）；`Ablo`（`0x6f4ac020`/`0x6f49c530`）；`Aply`（`0x6f612f50`）。
- 引导五类 `AHbz`/`AHfs`/`ANcl`/`AUdd`/`AEsf`：S11 引导模型已在 `spell/channel.rs`，效果体本身注记级未落。
- G0 46 个直接覆盖类完整清单机械枚举登记；G2 `vt+0x430` 三挂 Buff 体与 `vt+0x42c` 逐类取值器；G3 三核等执行向量；G4 引导类效果体；G5 E-0169 R416/R417 沿留原样；G6 `spell/effect` 产品面接线进对局运行链（后续接线窗）。

本窗未新增可落码类：余类均须取证窗补证，写码窗不投 job。

## 验证结果（聚焦口径，全量未跑〔多窗口令〕）

| 命令 | 退出码 | 读数 |
| --- | --- | --- |
| `cargo test --workspace --test battle_spell_effectbody_e0310_e0169 --test battle_spell_closure_e0310 --test battle_spell_e0310` | 0 | `battle_spell_closure_e0310` 10 passed/0 failed；`battle_spell_e0310` 8/0；`battle_spell_effectbody_e0310_e0169` 10/0 |
| `cargo test --workspace --lib spell::effect` | 0 | 16 passed/0 failed（1182 filtered out） |
| `cargo check -p war3` | 0 | 零警告 |
| `rustfmt --edition 2021 --check`（`mod.rs`／`effect.rs`／`aoe_scan.rs`／`missile_hit.rs`／两套件） | 0 | 六文件全 0 |

- 日志：`.local/dota-speceff2-w/test-integ.log`、`verify2.log`、`fmt_*.log`。
- 集成读数为全 Fresh（`Finished in 0.29s`）：三 exe 构建于 01:44:25，晚于最晚源 `effect.rs` 的 01:43:56，与现行源对应；未出现整库重编。
- lib 测试目标 5 条既有警告（`duplicated attribute`、`unused variable: len`／`push`×2、`device_prim_table`）在 `glue/evtrt/opttabs.rs`、`menuflow/mouse/focus4_tests.rs`、`render/drawpass.rs`，不在本窗文件。
- `TMP`/`TEMP` 指向 `.local/dota-speceff2-w/tmp`（TEMP 根直写被拦先例）。
- `evidence_index_format` 未跑：EVIDENCE.md／TRACKS.md 索引 token 零触碰。

## 账目与收尾

- 共享文档增量自落位前一刻 HEAD blob 纯 LF 构造（`.local/dota-speceff2-w/assemble.py`），BLOBFILE＋显式 `--base`，提交前重 fetch 并重读台账末节。
- EVIDENCE.md／TRACKS.md 零触碰；他窗在途件零触碰零代修零卷入（Codex M 面、DOTA-TICK-W 留盘件、UIREAL 与 FONT-EV7 留盘件）。
- 工作件留 `.local/dota-speceff2-w/`，不入仓。
