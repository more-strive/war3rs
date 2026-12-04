# UANIM-EV 任务记录（2026-12-04 开工，对局线×世界渲染轨·纯取证）

> 本文件随窗推进改写；「验证结果」只认命令实际输出。

## 目标

把对局实体路径「单位动画态→模型序列→每帧时间推进→一帧采样」的证据闭合，给「对局实体动画写码窗」一份可落码契约：
Q1 序列选择链（`FUN_6f67bb90` 及下游如何由动画态得到序列、`FUN_6f6a0ae0` 按名还是按索引、`node+0x58` 的写方）、
Q2 每帧推进哪个钟与步长来源、Q3 段范围与非循环序列结束处置、Q4 枢轴与变换是否同菜单路径、
Q5 JASS 动画 native 的衔接与 Rarity 分流、Q6 uc_emu32 真字节验收向量与闭合口径（任务书＝
`.zcode/plans/parallel-development-prompts-20261204c.md`「UANIM-EV」节）。

零 `crates/` 行为码；与真字节不符处只列勘误候选（含产品 `appearance.rs` 一处，归写码窗改码）。

## 基线

- 开工 HEAD `6901c9f6`（已 fetch，本地＝origin/main）；任务书引用的 E-0265／E-0299／E-0302／E-0306／E-0318 在该基可见。
  收班 fetch 后 HEAD 仍为 `6901c9f6`＝提交基；共享文档增量按该基的 HEAD 字节重建（见「验证结果」）。
- 号位：索引末行＝E-0331、`docs/evidence/` 无 e0332 未跟踪件 ⇒ E-0332 成立；对局台账末节 R97 ⇒ 本轮 R98（HEAD 与盘面均空）。
- 目标二进制：`testdata\WarcraftIIIFrozenThrone\Game.dll`
  sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`；
  `Storm.dll` sha256 `f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb`（三探针逐跑断言）。
- 全程零 REA job（共享桥冷，未预热、未切目标）、零 War3.exe 启动／attach。
- 工作区他窗在途改动（`script_runtime/compiler*.rs` 四件、三份未跟踪派工档）一律不碰。

## 证据 ID 与依赖

- 新增：**E-0332**（`docs/evidence/e0332.md`：事实①–⑫＋问句答案 Q1–Q6＋落码契约 1–9＋验收向量＋闭合口径＋勘误候选 10 条＋未决 8 条）；
  探针 `evidence/parsers/probe_e0332_unitanim_{static,corpus,emu}.py` 与摘要 `evidence/summaries/e0332-unitanim-{static,corpus,emu}.txt`；
  对局台账 R98；`worldrender-parity-ledger.md` 文末一行互指；`docs/EVIDENCE.md` 新增 E-0332 行＋E-0265／E-0299／E-0302 行增补 token；
  `docs/TRACKS.md` TR-BATTLE 范围行／状态行／待取证句＋TR-RENDER 范围行；`e0265.md`／`e0299.md`／`e0302.md` 文末消费注记（原文不改）。
- 复用（不重取）：E-0265 事实②／U-B／U-C、E-0299 事实⑤、E-0282 G／I／N、E-0302 事实①②④⑪⑫⑳㉔㉕㉖、E-0306 事实⑲⑳㉑、
  E-0318 ④、E-0276（插值基表与施加带）、E-0235（MDX 文件体）、E-0264（CUnit vt 槽位）。
- 资源：Game.dll／Storm.dll 盘面文件（零桥 capstone 5.0.7 钉值＋`uc_emu32`／unicorn 2.1.4，E-0306b 双 DLL 台架，自检 10/10）；
  模型语料经 `probe_e0042_uidref.Mpq` 解档（四档覆盖序 War3Patch＞War3xLocal＞War3x＞war3，逐档 sha256＝在档基线）；
  真实模型四件——`war3.mpq` 内 `units\human\footman\footman.mdx`（sha256 `7ee255776a6e757bd89766354df763201cd0519c488585b7c30151d5e313fc13`）、
  HeroPaladin、Knight 与 `War3Patch.mpq` 内 HeroMountainKing（哈希见 e0332.md ⑪）。

## 取证方法与自纠

- 三探针均「语义钉值＋独立模型对拍」：静态 258 检（S0–S8：逐指令 pins、E8／E9 与 dword 全镜像扫描、引用全集与负结论两通道）；
  语料 29 检（生效 `Units\**\*.mdx` 742 件结构化解析恰耗尽、5131 条序列的 id 集／旗／时长／权重、全局轨清点）；
  执行台 100 检（A–I：词表与分词、媒体构造、JASS native 端到端、请求与请求环、选序 16 抽、序列初始化、时间推进 53 帧、
  全局钟、队尾推进、两切换回调决策表、101 轨 18689 次采样）。
- 被真字节纠正的读数（e0332.md「坑实录」①–⑧，如实入档）：装载复位会清队尾回调登记（台架首版反序）；单记录循环序列每圈回绕
  重选重起；native 路径不写单位标签表；E-0302 `World` 只开 8 条序列槽；MDX 键步长；时长须按 u32 回绕后正确舍入；
  位钉值自二进制生成；E-0306 队尾判据的队头／环尾读法。
- 一个阶段性结论撤回：引擎侧 vt+0x8c／+0x90 调用谱首版把 NetProvider 族 5 站误归单位，按对象归属（vtable 共用面）重做后作废，
  终版只列逐站核过对象归属的 38 站。
- 勘误候选 10 条只列不改（e0332.md「与在库证据的关系」）；其中消费侧一条＝产品 `world_runtime/unit_attrs/appearance.rs`
  的 `animation_rarity_flag`（第 107–114 行）与 E-0318 ④ 同向记反（真字节：rarity 1→旗 0x20 留最小权重，其余→0x10 留最大权重）。

## 未决项

e0332.md「未决」1–8：保持门的单位侧登记方；精灵旗标 0x4000000 写方与 animProps 装载来源；kind 8 事件面与两切换回调的
速度分量判据；运行期值（首帧 delta、显式时间槽写站时序、请求时 RNG 状态）；未执行向量（深队列判据、旗 bit12 支、按索引体排队路、
CAnim 旗 0x10 保存／恢复）；对局宿主矩阵段与带基；采样容差边缘 2 例；非单位归属站语义。另记两条账目面遗留：

1. E-0318／E-0306／E-0264 三档的勘误候选只在 E-0332 档与索引 E-0332 行可查，未往这三档追加互指注记（任务书文件面未列）——
   待归属窗裁决后补。
2. `docs/TRACKS.md` 的「前沿与下一入口」行与「台账末节索引」行停在各窗更早轮次，本窗按「只动自己那几句」未改——留对局线驱动窗顺手同步。

写码窗接口：按 e0332.md 落码契约 1–8 落码，先落契约 9 的两处修正（`animation_rarity_flag`；对局实体路径旧入口
`Skeleton::evaluate` 改走契约 7 的采样输入）。

## 实现范围

零 `crates/` 行为码、零既有测试改动。文件面：

- 新增 `evidence/parsers/probe_e0332_unitanim_static.py`／`_corpus.py`／`_emu.py`；
  新增 `evidence/summaries/e0332-unitanim-static.txt`／`-corpus.txt`／`-emu.txt`；新增 `docs/evidence/e0332.md`。
- `docs/EVIDENCE.md`（索引 329→330；E-0332 新行；E-0265／E-0299／E-0302 增补 token）与 `docs/TRACKS.md`（TR-BATTLE 三句、
  TR-RENDER 范围行一句）：HEAD 字节＋本窗增量，逐行保留既有行尾（两档 HEAD blob 各含 1 行 CRLF，原样保留）。
- `docs/evidence/e0265.md`／`e0299.md`／`e0302.md` 文末各追加消费注记；`.zcode/plans/battle-parity-ledger.md` 追加 R98；
  `.zcode/plans/worldrender-parity-ledger.md` 追加一行互指。
- 中间文件 `.local/uanim-ev-20261204/`（草稿反汇编脚本与输出、分片稿、blob 构造脚本）收尾清理。

## 验证结果

- `python -I evidence/parsers/probe_e0332_unitanim_static.py --write` ×2 →
  `WROTE evidence/summaries/e0332-unitanim-static.txt sha256=d385a3ac0deb6cc47a3111c698c1e04f5838576260456c6927da7a15134294e9`
  （两次同哈希；摘要 38411 B、断言 258/258）。
- `python -I evidence/parsers/probe_e0332_unitanim_corpus.py --write` ×2 →
  `WROTE evidence/summaries/e0332-unitanim-corpus.txt sha256=8bfeabee25b990a5aa1f18f4dd26205de0bc55742b75306f03b0bfd0a9f9ced7`
  （两次同哈希；摘要 28214 B、断言 29/29）。
- `python -I evidence/parsers/probe_e0332_unitanim_emu.py --write` ×2 →
  `WROTE evidence/summaries/e0332-unitanim-emu.txt sha256=040d72aeacdd54315bd904cae85cc7d78e70cd878420f0bf9084fd2af202bfe9`
  （两次同哈希；摘要 27298 B、断言 100/100）。
- 收尾三探针 `--check`（提交前，三件冻结后未再改）：`CHECK OK evidence/summaries/e0332-unitanim-static.txt`、
  `CHECK OK evidence/summaries/e0332-unitanim-corpus.txt`、`CHECK OK evidence/summaries/e0332-unitanim-emu.txt`，各 rc=0。
- `cargo test --workspace --test evidence_index_format`（HEAD `6901c9f6`＋本窗文档增量；主目录混合树含他窗
  `script_runtime/compiler*` 在途改动）：`test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s`，
  rc=0（改前基线预热跑同为 5 passed）。
- 共享档 blob：七件 blob＝`git show HEAD:path`＋本窗增量（EVIDENCE.md／TRACKS.md CR 计数 1→1，e0265／e0302 blob CR 0），
  盘面施加同一条 edit；`check` 七件与盘面 SAME（EVIDENCE.md／TRACKS.md／e0299.md／两台账逐字节相同，e0265.md／e0302.md
  为 CRLF 检出形、归一后相同）。
- 口径：零行为代码，全量 `./war3rs.ps1 test`／`build` 未跑，归收班/验收级。
