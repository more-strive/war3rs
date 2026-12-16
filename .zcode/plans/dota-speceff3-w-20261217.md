# DOTA-SPECEFF3-W 任务记录（2026-12-17，DotA 样本技能效果体消费落码续批·接棒卸出窗）

## 目标

消费 `docs/DOTA_STATUS.md` §4「具体技能效果｜明确缺口」续批：以 SPECEFF2 首批（`3e286575`）已落类为基，逐类查库，证据闭合且首批未落的类落码进 `spell/effect.rs`（沿用首批承载形与测试钉法）；不闭合的类逐类登记沿留，不写猜测、不投 REA job。零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。

## 开工对账

- 调度基点 `c62daeb4`；开工 `git fetch` 后 HEAD＝origin/main＝`c62daeb4`（同点）；班中前移两笔：`7da4c3d1`（AUDIO-R68-EV，音频域）与 `6e9f5d57`（DOTA-TAVERN-W，DotA 酒馆域测试件与文档：落 `docs/DOTA_STATUS.md`／`e0211.md`／`e0250.md`／`e0328.md`，未取台账号、未动前沿行），均与本窗文件面零交集。
- 前身窗现态：`ListSessions` 命中 DOTA-SPECEFF2-W 完整 id `sess_36f3b738-9cb5-4f44-bf7c-bb61e42e74f7`（status=idle，updatedAt 2026-12-16T20:21:31Z＝本地 12-17 04:21），其首批 `3e286575` 已落库＝已收班卸出、无复活续跑、无撞车（未发 SendMessage 探活＝额度节约令）。首代窗 `sess_6f47eff5-…` status=unknown、updatedAt 停 17:53Z、零落库，其留盘件已由 R434 消化。
- 基准身份（路径只作 `sha256sum` 实参）：`Game.dll` `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`、`War3.exe` `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`，与 E-0310 头一致；`tasklist` 无 War3.exe 进程。
- REA 桥自核：`node D:/tools/rea-snapshots/rea-job.mjs --status`＝驱动未运行、Ghidra 桥冷、队列 34。本窗为纯消费写码窗、零 job，未预热桥。
- 任务书所指记忆 `war3rs-battle-spell-vt394-vs-vt3c0` 实际文件名无前缀（`battle-spell-vt394-vs-vt3c0.md`），已读并照做。
- 同名警示核对：`U-S20`（效果体未逐类落地）与 battle 台账／`spell::precast` 的 `U-S20`（能力名↔驻留 id）同名异域，零触碰后者。
- 取号：落位前现读台账真身（HEAD blob）末节＝R435（BATTLE-UIREAL2-EV，`c62daeb4`；班中两次前移后复读仍为 R435）＝取 R436（R435 沿留移交所标「R436 起」＝下一可用号，无在途预占）。

## 证据 ID 与资源/REA 依赖

| E-ID | 节 | 本窗消费面 |
| --- | --- | --- |
| E-0264 | 增补十三⑦（RENDER-TAIL-EV R114；摘要 `evidence/summaries/render-tail-ev-20261216.txt`，306/306 PASS＝增补十七登记 LF 归一 sha256 `ddf2c6f2…4ef76`） | 地形高度采样器 `FUN_6f634b40`：extent `[0x6f634b40,0x6f634bc7)` 135B/48 条·bare ret·尾垫 `cc×9`·零间接存储·两处幻术字节钉·三调站·`×(1/32f)` 机械对拍 5 向量＋underflow |
| E-0310 | 增补三 Q3 表（17 代表簇）＋静态/emu 两摘要 | 逐类槽钉与注记；`AEbl` 行引 `0x6f634b40`（注记级） |
| E-0231 | 增补 WS16（`evidence/summaries/e0231-ws16-static.txt`） | 「浮点位域除 32＋下溢归零门」正名＝`motion_cluster::flush_div32` 单源；`mgr+0x6c/+0x70`＝地图矩形左下角（E-0250 增补 G Z1 join） |
| 在库 raw | `out-20261115004306-e0234a-shadow-vt-discovery-et34.json`、`out-20261115043331-e0234h-mgr-writers-g7jy.json` 的 `procedure_callees` 记录 | 三条 callee 清单（见消费勘正候选四） |

资源依赖：零（纯源码消费；套件读 Game.dll **已登记 extent 内**字节，语料缺席 skip-with-reason）。REA 依赖：零。

## 查库结论＝逐类闭合状态（续批复核，开工现读）

「注记级」＝只有槽址被真字节钉住，描述为 `probe_e0310_us1_us2_us4_static.py` L395–411 硬编码串，不构成可落码证据。

| 4CC | 生效槽 | 闭合状态 | 证据缺口／在库线索 |
| --- | --- | --- | --- |
| `AHhb` | vt+0x424=`0x6f5b9fc0` | **执行级（部分）**，首批已落 | `0x6f668e40` 种族支；`vt+0x42c` 返非 0 支；魔免门；`kind=0` 支 |
| `AUdc` | vt+0x424=`0x6f5b74b0` | 目标类判定已落；施加体注记级 | 体级（raw 无 callee 记录） |
| `AHtb`/`ANfb` | vt+0x424=`0x6f56e3f0` | 命中侧共享核已落（首批） | 发射体 `0x6f56e3f0`、弹道核 `0x6f56ea20`、slot42/214/216 语义；在库 callee：`0x6f56ea20 → {0x6f56e3b0,0x6f56e3d0,0x6f56e3f0}` |
| `AHtc`/`AOws`/`AUfn` | `0x6f56e410`／`0x6f56da80` | 共享核已落（首批） | 三类自身效果体；挂 Buff 槽 `vt+0x430` 三体 |
| `AOsh`/`AUcs` | `0x6f4eda00`/`0x6f4edac0`/`0x6f4efba0` | 注记级 | 体级；`e0250g-agile-asm.txt` 仅记 `0x6f4efc92`/`0x6f4efd50` 两调用站属 `0x6f4efba0` |
| `AOcl` | `0x6f4ac2e0`/`0x6f4c4d00` | 注记级 | 体级；**在库线索**：E-0313 批 raw（`out-20261211120649-e0313u-splatstrip-ev8-f-9f1u.json`）有 `FUN_6f4c53e0` 伪码（跳链回调：`[+0x124] < trunc(DataB)` 门→`vt+0x42c()` 掩码→`vt+0x43c(target,mask)`→`0x6f4c4d00(this,next,0)`，未入文档）；`e0250e-cells-scan.txt` 单站钉 `0x6f4ac301 push 1.0f→call [eax]`、`0x6f4c4d65 mov edx,1.0f→0x6f0528b0` |
| `AEbl` | vt+0x418=`0x6f4abe80` | **转录级（共享核）本窗落**：`0x6f634b40` | 体级 `0x6f4abe80`；是否在 28 callers 内在库未登记 |
| `AHwe`/`AOsf` | `0x6f56f460`/`0x6f4efa60`（＋`0x6f4f7de0`） | 注记级 | 体级；在库 callee：`0x6f56f460 → {0x6f613920}`；raw 另记 `0x6f61393a` 终局调用站 |
| `Ablo` | `0x6f4ac020`/`0x6f49c530` | 注记级 | 体级；在库 callee：`0x6f49c530 → {0x6f4ac020,0x6f4d1a90}` |
| `Aply` | vt+0x424=`0x6f612f50` | 注记级（`e0250e` 单站钉 `0x6f612f6a push 0.0f→call [eax+0x124]`） | 体级；bit30 门与 `vt+0x43c` |
| `ANcl` | vt+0x418/424/428＝`0x6f4ac380`/`c390`/`c3a0`→`0x6f4d1510` | **执行级（部分）**：跟进体 V17/V18 已由 R78 `channel.rs::follow_through` 落 | `vt+0x398`（`0x6f4d1590`）等引导持续体 |
| `AHbz` | vt+0x418=`0x6f4abf10` | 停止/自停侧已落（V20–V22 `blizzard_stop`/`blizzard_ai_autostop`） | 入口体 `0x6f4abf10`、波次实体注入 `0x6f4be2c0` |
| `AHfs` | vt+0x418=`0x6f5b9850` | 收尾门已落（V23 `flame_strike_finish`） | 入口体（`e0250e` 单站钉 `0x6f5b987d push 1.0f→call 0x6f043700`）、火区 `0x6f5b6b50` |
| `AUdd` | vt+0x418=`0x6f5b71c0` | 注记级 | 体级 |
| `AEsf` | vt+0x3c0=`0x6f56ec80`（直接覆盖类） | 注记级 | 体级 |

查库方法与定谳：

1. **静态摘要**（`e0310-us1-us2-us4-static.txt` §3）对 17 个代表类（`Q3.Rep.*` 行）只机械钉槽址（vt／394／3c0／418／424／428）与两张目标位表，`|` 后描述＝探针硬编码串。
2. **emu 摘要**（51 向量）涉效果体者仅 V32–V36（`AHhb`/`AUdc`）与 V15–V24（引导五类：跟进、停、自停、收尾门）。
3. **全库 raw 机械扫描**（2461 份 JSON，取带 procedure/address 且含伪码或汇编的记录，地址落 27 个目标体各自 `−0x1800..+0x3000` 邻域）：族邻 78 函数有伪码，**27 个目标体本身零在库伪码／汇编转录**。
4. **全库唯一「已体级登记且首批未落」的面＝`FUN_6f634b40` 地形高度采样器**（E-0264 增补十三⑦），即 Q3 表 `AEbl` 行所引之核。
5. 结论：任务书「续批目标 10–15 类」按实况收窄为 **1 核（转录级·零执行向量）**；前身窗「余类须取证窗补证」经独立复核成立。再派同面写码窗＝零可落。

## 实现范围

- `crates/war3/src/world_runtime/spell/effect/terrain_sample.rs`（新）：`FUN_6f634b40(ecx=&x, edx=&y)` 逐句转录 48 条——x 路 `0x6f0528b0(ecx=&[ebp-4], edx=&x, 栈=&mgr[+0x6c])`→幻术→`0x6f052f30` 向零截断→`esi`；y 路（`mgr+0x70`、`edi=&y`）同构→`eax`；`0x6f76e560(ecx=int_x, edx=int_y, 栈=0)` 地形高查取（结果显式输入）。幻术位门**复用单源** `motion_cluster::flush_div32`（E-0231 WS16 正名；与 E-0264⑦探针 `_sanitize` 机械模型及两站指令语义逐位同式），子原语单源 `math::softfloat::{soft_sub, soft_f32_to_i32}`（CONVENTIONS §1，不另起炉灶）。截断无 floor（区别于 `player_trig_geom::geom_region` 的 `trunc(floor(…))` 区域格量化）。承载 `TerrainSampleStep`／`TERRAIN_SAMPLE_STEPS`（动作序）／`sample_index`／`terrain_sample_plan`／`terrain_height_sample`。
- `spell/effect.rs`：头注续批段与显式边界更新；`pub mod terrain_sample;`。
- `spell/mod.rs`：头注 `effect` 条目与 `U-S20` 边界更新。
- `crates/war3/tests/battle_spell_effectbody_e0264.rs`（新，7 测）：摘要 LF 归一 sha256 钉；探针 ⑦ 节 15 条 `check` 逐条机械解析↔产品常量；⑩ 节 5 向量＋underflow 自源码解析，另以位型扫 2048 点对拍单源≡指令语义独立转录；已登记 extent 内字节对 Game.dll 直读（探针六处字节钉同址对合、E8 五站目标、七站地址序＝动作序；语料缺席 skip-with-reason）；场景手推（原点取 E-0250 增补 G Booty Bay 四角）；`AEbl` 行注记级隶属原句。

模型为显式输入的纯函数，**尚未接线进对局运行链**。

## 消费勘正（登记于 `docs/evidence/e0310.md` 消费注记四，取证原文不翻）

1. **勘正候选三**：Q3 表 `AEbl` 行与静态摘要 `Q3.Rep.AEbl` 行「经 `0x6f634b40` 计算合法落点／Clamp/pathable `0x6f634b40`」与真字节相抵——`0x6f634b40` 实为**地形高度采样器**（E-0264 增补十三⑦体级：零间接存储、不就地改写调用方点、返回 `0x6f76e560` 地形高），落点钳制不在本体。`AEbl` 体 `0x6f4abe80` 是否在其 28 callers 内在库未登记（该核在库具名 caller 仅 worldrender 站 `0x6f57026b`）＝隶属仍为注记级。
2. **勘正候选四（callee 方向）**：Q3 表 `AHtb`/`ANfb` 行「`0x6f56e3f0` … → `0x6f56ea20`」与 `Ablo` 行「`0x6f4ac020` … 经 `0x6f49c530` 施加」：在库 raw（E-0234a/h `procedure_callees`）记 `0x6f56ea20 → {0x6f56e3b0,0x6f56e3d0,0x6f56e3f0}`、`0x6f49c530 → {0x6f4ac020,0x6f4d1a90}`、`0x6f56f460 → {0x6f613920}`——调用方向与表述相反或为互调，待体级转录裁定。

## 验证结果（聚焦口径，全量未跑〔多窗口令〕）

| 命令 | 退出码 | 读数 |
| --- | --- | --- |
| `cargo test --workspace --test battle_spell_effectbody_e0264 --test battle_spell_effectbody_e0310_e0169 --test battle_spell_closure_e0310 --test battle_spell_e0310` | 0 | `battle_spell_closure_e0310` 10 passed/0 failed；`battle_spell_e0310` 8/0；`battle_spell_effectbody_e0264` 7/0；`battle_spell_effectbody_e0310_e0169` 10/0 |
| `cargo test --workspace --lib spell::effect` | 0 | 19 passed/0 failed（1182 filtered out） |
| `cargo check -p war3` | 0 | 零警告 |
| `rustfmt --edition 2021 --check`（`effect.rs`／`mod.rs`／`terrain_sample.rs`／新套件） | 0 | 四文件全 0 |

- 日志：`.local/dota-speceff3-w/` 下 `check.log`、`check-final.log`、`test-integ.log`（首跑）至 `test-integ4.log`（终跑）、`test-lib.log`、`fmt-final.log`。终跑构建期仅 `Compiling war3` 一件，未出现整库重编；新套件 Game.dll 字节门实跑（无 SKIP_ENV）。
- 自检红三轮全在测试侧解析，产品行为自首轮未变：①探针 `check` 语句首引号串是检查名本身，且 detail 实参重复站址；②向量表片段包装少补一个右括号；③`g_height_call` 钉站＝`push 0` 起始站（早于 call 操作码 6 字节）与 11 字节钉内 `e8` 下标。
- lib 测试目标 3 条既有警告（`unused variable: len`／`push`×2）不在本窗文件。
- `TMP`/`TEMP` 指向 `.local/dota-speceff3-w/tmp`（TEMP 根直写被拦先例）。
- `evidence_index_format` 未跑：EVIDENCE.md／TRACKS.md 索引 token 零触碰。

## 未决项＝逐类证据缺口（沿留取证窗）

- **G1** 逐类体级转录（R434①原样＋本窗细化）：`AHtb`/`ANfb` 发射体 `0x6f56e3f0`＋弹道核 `0x6f56ea20`（在库 callee `0x6f56e3b0`/`0x6f56e3d0`/`0x6f56e3f0`）；`AUdc` 体 `0x6f5b74b0`；`AHtc`/`AOws` `0x6f56e410`；`AUfn` `0x6f56da80`；`AOsh`/`AUcs` `0x6f4eda00`/`0x6f4edac0`/`0x6f4efba0`；`AOcl` `0x6f4ac2e0`/`0x6f4c4d00`（可自在库伪码 `FUN_6f4c53e0` 起）；`AEbl` 体 `0x6f4abe80`；`AHwe` `0x6f56f460`；`AOsf` `0x6f4efa60`＋`0x6f4f7de0`；`Ablo` `0x6f4ac020`＋`0x6f49c530`；`Aply` `0x6f612f50`；`vt+0x430` 三挂 Buff 体 `0x6f562000`/`0x6f561d10`/`0x6f561b30`；`vt+0x42c` 逐类取值器。
- **G2** uc_emu32 执行向量：三核 `0x6f56a7f0`/`0x6f573b10`/`0x6f56b690`；`0x6f5c5210` 的 `0x6f668e40` 返非 0 支；`AHhb` 体 kind=0 支与魔免门；`0x6f634b40`（本窗转录级零向量）。
- **G3** 引导类效果入口：`0x6f4abf10`＋波次实体注入 `0x6f4be2c0`、`0x6f5b9850` 火区、`0x6f5b71c0`、直接覆盖类 `0x6f56ec80`。
- **G4** 勘正候选三／四裁定（见上节）。
- **G5** E-0169 R416 沿留①②原样（`0x6f661060` 十一参语义；slot47 两句柄对归属＝运行期他机）。
- **G6** `spell/effect` 产品面接线进对局运行链（施法状态机→效果体→伤害包/治疗/挂 Buff 的宿主接线）＝后续接线窗。
- **G0** 46 个 `vt+0x3c0` 直接覆盖类完整清单机械枚举登记（R434 原样）。

## 账目与收尾

- 共享文档增量自落位前一刻 HEAD blob 纯 LF 构造（`.local/dota-speceff3-w/assemble.py`，带 HEAD 前移闸），BLOBFILE＋显式 `--base`，提交前重 fetch 并重读台账末节（班中两次前移均被闸拦下后按新基点重建）。
- `docs/evidence/e0310.md`（认领块一行＋消费注记四）／`docs/DOTA_STATUS.md`（§4「具体技能效果」行＋§8 记录）／对局台账 R436 节／`docs/tracks/tr-battle.md`（前沿行 R436 置顶）／crates 三源件＋一套件／本记录。
- EVIDENCE.md／TRACKS.md 索引 token 零触碰。他窗在途件零触碰零代修零卷入（Codex M 面；UIREAL 与 FONT-EV7 留盘件）。`docs/DOTA_STATUS.md` 在本窗落账前曾为 DOTA-TAVERN-W 在途占用（§3 酒馆行与 §8 追加），本窗未碰其工作树副本，待其 `6e9f5d57` 落库后自新 HEAD blob 追加本窗增量。
- **一处回写接口（本窗不落笔）**：`docs/evidence/e0264.md` 消费注记（增补十三⑦→`spell::effect::terrain_sample`）——该档为 Codex 在途 M，零触碰，待归属窗回写。
- 域外观察（不落笔不改，供归属窗复核）：`render/healthbar.rs` 把 `FUN_6f0528b0` 记作「安全除原语」，`camstate/tween_registry.rs` 记作「量化核」，与单源 `math/softfloat.rs`（`FUN_6f0528b0` 软浮点减，E-0310 Q4 同读）相抵。
- 工作件留 `.local/dota-speceff3-w/`，不入仓。

## 第三批（续棒令，2026-12-17；零行为改动）

- **对账**：续棒令记现顶 `6e9f5d57`；开工 `git fetch` 后 HEAD＝origin/main＝`a1c285ed`（本窗续批在顶），自 `a1c285ed` 起 `docs/evidence` 与 `evidence/{summaries,parsers,raw}` 对本面零变化；落笔前再 fetch 前移一笔 `b33ce896`（BATTLE-SETTER-EV＝battle 台账 R437，e0213 域六件，与本面零交集）。同面无他窗（`ListSessions`「DOTA」：本窗、DOTA-TAVERN-W、DOTA-SPECEFF2-W 均 idle，首代窗与 DOTA-TICK-W 停更）＝本批不落台账节、不占号。
- **查库扩面**（前两批只核了 17 代表类与 5 引导类）：复用 `probe_e0310_us1_us2_us4_static.py` 的 `scan_cability_vtables`（RTTI→虚表），读全部 272 个 `CAbilitySpell` 派生类的 `vt+0x3c0/414/418/41c/420/424/428/42c/430/434/438/43c`，逐地址对三面：库内 raw 伪码／汇编记录（2461 份）、`docs/evidence`＋`evidence/summaries`＋`evidence/parsers` 提及、`crates/war3/src` 已落。脚本与全表留 `.local/dota-speceff3-w/`（`xref_effect_slots.py`、`xref.log`、`effect_slot_xref.tsv`）。**这是消费窗的查库现读，不是登记证据**；未经探针双跑，取证窗采用前须复核。
- **结果**：
  1. 直接覆盖 `vt+0x3c0` 的类恰 46 个（＝E-0310 增补三的计数复现），归并为 23 个不同实现（表 1）。**这 23 个实现地址在库伪码／汇编数全为 0**，文档面只有槽址钉与注记串。
  2. 效果槽函数全集 854 个（去两基实现 `0x6f3ecb70`／`0x6f3ecdb0`）：库内有伪码 20、仅文档提及 156、全无 678；`crates/war3/src` 引用 42（含首批已落与通用缺省）。
  3. 「有伪码」的 20 个里，8 个是直接子类虚表较短、越界读到的 CAgent 基类虚表（`0x6f950bd0`，E-0178 H2 的 24 槽）及其派生类（CCameraWar3／CControl 等）的槽成员，非效果体；1 个是售卖／采集族的 `vt+0xc` 事件槽覆写（E-0256 记）；余 11 个是真效果槽函数（表 2），**全部只有无关批次顺带反编译的 raw 伪码，证据档里没有任何一个有体级转录**。

**表 1｜46 个 `vt+0x3c0` 直接覆盖类（RTTI 类名去 `CAbility` 前缀）**

| `vt+0x3c0` 实现 | 类数 | 类 | 库内面（摘要／证据档／探针提及） | crates 已引址 |
| --- | --- | --- | --- | --- |
| `0x6f3eca50` | 1 | `ItemRevealMap` | 无 | 无 |
| `0x6f4ae020` | 1 | `Avatar` | 无 | 无 |
| `0x6f4ae140` | 1 | `Battlestations` | 摘要 | 无 |
| `0x6f4ae2d0` | 1 | `BerserkerRage` | 证据档、摘要 | 无 |
| `0x6f4ae3f0` | 1 | `StandDown` | 无 | 无 |
| `0x6f4ef7a0` | 1 | `Revenge` | 无 | 无 |
| `0x6f4ef7c0` | 2 | `HowlOfTerror`、`Roar` | 摘要 | 无 |
| `0x6f4efa60` | 2 | `SpiritTroll`、`SpiritWolf` | 证据档、摘要、探针 | 有 |
| `0x6f531500` | 1 | `ItemChangeTOD` | 摘要 | 无 |
| `0x6f5315b0` | 14 | `AvengerForm`、`BearForm`、`Burrow`、`ChemicalRage`、`CorporealForm`、`EtherealForm`、`Metamorphosis`、`Morph`、`Mount`、`Phoenix`、`RavenForm`、`RoboGoblin`、`StoneForm`、`Submerge` | 无 | 无 |
| `0x6f531670` | 1 | `Retrain` | 无 | 无 |
| `0x6f56ec30` | 1 | `CargoDropInstant` | 证据档、摘要 | 无 |
| `0x6f56ec80` | 1 | `Starfall` | 摘要、探针 | 有 |
| `0x6f56ef60` | 1 | `Tranquility` | 摘要、探针 | 无 |
| `0x6f56f210` | 1 | `Voodoo` | 摘要 | 无 |
| `0x6f56f460` | 9 | `LavaMonster`、`MechanicalCritter`、`Scout`、`SpiritOfVengeance`、`SummonGrizzly`、`SummonQuillbeast`、`SummonWarEagle`、`WaterElemental`、`WateryMinion` | 证据档、摘要、探针 | 有 |
| `0x6f56f570` | 1 | `Whirlwind` | 无 | 无 |
| `0x6f56f6f0` | 1 | `WindWalk` | 无 | 无 |
| `0x6f5baff0` | 1 | `DivineShield` | 摘要 | 无 |
| `0x6f613390` | 1 | `Immolation` | 摘要 | 无 |
| `0x6f613630` | 1 | `MeatDrop` | 无 | 无 |
| `0x6f613670` | 1 | `MirrorImage` | 摘要 | 无 |
| `0x6f613920` | 1 | `SummonPhoenix` | 证据档 | 无 |

**表 2｜11 个「raw 伪码在库、未登记」的效果槽函数**

| 地址 | 所属类与槽 | 伪码来源（无关批次顺带反编译） | 证据档现状 |
| --- | --- | --- | --- |
| `0x6f3ebc50` | `Renew`／`Repair`／`Restoration` 的 `vt+0x420` | `out-20261117070355-e0258-g-credit-2ha8.json` | 仅 E-0336 站级提及（0xd01da 触发全集的注册方） |
| `0x6f3ebef0` | 同三类 `vt+0x424` | 同上 | 零提及 |
| `0x6f4c6e10` | `ChainLightning`／`HealingWave` 的 `vt+0x43c` | `out-20261212083439-e0313v-splatstrip-ev9-a-a9v4.json` | E-0313 登记槽位归属（两表 slot271），体未转录 |
| `0x6f5306d0` | `ItemGiveGold` 的 `vt+0x428` | `out-20261117070739-e0258-m-take-ogq4.json` | 零提及 |
| `0x6f5afae0` | `ForkedLightning` 的 `vt+0x438` | `out-20261211120149-e0313u-splatstrip-ev8-b-ug6s.json` | 零提及 |
| `0x6f5b6250` | `ForkedLightning` 的 `vt+0x434` | 同上 | 零提及 |
| `0x6f5c0a90` | `ForkedLightning` 的 `vt+0x430` | `out-20261211120150-e0313u-splatstrip-ev8-c-cuda.json` | 零提及 |
| `0x6f5b94b0` | `Exhume` 的 `vt+0x428` | `out-20261116165728-ev-p2-deathsource-j-callers-uznz.json` | 仅 E-0336 站级提及（动画请求面） |
| `0x6f60b170` | `ManaBurn` 的 `vt+0x438` | `out-20261211120151-e0313u-splatstrip-ev8-d-hxux.json` | 零提及 |
| `0x6f6103e0` | `ManaBurn` 的 `vt+0x434` | 同上 | 零提及 |
| `0x6f617990` | `ManaBurn` 的 `vt+0x430` | 同上 | 零提及 |

- **结论：零可落。** 按前两批的闭合标准（证据档体级转录＋探针字节钉，或执行向量），已落类之外没有任何一个类的效果体达标。表 2 的 11 件是「raw 伪码在库、未登记」，写码窗不从未登记伪码落行为码；本批零 crates 改动、验证不适用（无代码变更）。
- **移交**：
  1. 取证窗最省力的起点＝表 2 的 11 件（已反编译在库，只需零桥 capstone 钉字节＋转录入档）与 R436 所列的连锁闪电跳链回调伪码 `FUN_6f4c53e0`；其后是表 1 的 23 个共享体与 17 代表类余体。
  2. G0（46 类完整清单登记）：表 1 已机械枚举，取证窗包成探针双跑登记即可。
  3. E-0340 增补①所列 morph 调用站（12 站，11 体有在库伪码）本窗顺带看过：按被调形态判断多为建造／科技替换类宿主而非技能效果体（本窗推断，未核槽位归属），其中没有一个落在 272 类的效果槽上，故不入表 2。
  4. 建议取证优先级按 DotA 实际引用的基能力排（需解析 `war3map.w3a` 的 `code` 列，本窗未做）。

## 第四批（续棒令，2026-12-17；零行为改动）

- **对账**：续棒令记现顶 `a167ed52`＝`git fetch` 后 HEAD 与 origin/main 同点。自 `459c511d` 起三笔提交全在他域（RENDER-MTX12-EV 两笔＝e0302 与 render 台账；DOTA-TAVERN-W 第二刀＝初始选择测试与 DOTA_STATUS §3），其新增 1491 行里本面关注地址（前两批 27 个体/核＋23 个直接覆盖实现＋11 个伪码在库效果槽函数）**零命中**。盘面在途证据件里只有 Codex 在途的 `e0264.md` 命中三个地址，都是 HEAD 既有的提及（`0x6f634b40`；第 516 行登记 `CAbilityBerserkerRage` 的 `vt+0x3c0`＝`0x6f4ae2d0`、`CAbilityCargoDropInstant` 的 `vt+0x3c0`＝`0x6f56ec30` 的槽位归属，无体级转录），不是在途新增。
- **复核**：全量交叉表重跑（272 类／46 直接覆盖类／854 效果槽函数；有伪码 20／仅文档 156／全无 678／crates 引用 42），逐函数状态表与第三批逐字节相同（`.local/dota-speceff3-w/effect_slot_xref.{b3,}.tsv` 对拍）。
- **结论：零可落**，与第三批同。已落面不变：`AHhb` 与 `AUdc` 的目标类判定、`AHhb` 治疗/伤害体、`AHtb`/`ANfb` 命中侧、`AHtc`/`AOws`/`AUfn` 共享核、`AEbl` 所引核、`ANcl` 跟进体、`AHbz`/`AHfs` 停止与收尾门。零 crates 改动、验证不适用、不落台账节。
- **同面已连续四批零可落**：取证落库前再派写码窗仍会是同一结论；取证起点见上节表 2。
