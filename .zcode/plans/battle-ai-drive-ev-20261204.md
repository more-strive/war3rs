# AIDRIVE-EV：AI 线程驱动路径证据空洞 G1–G11＋G10 闭合取证（纯取证窗）

- 日期：2026-12-04；轨道：对局线（TR-BATTLE，对局台账 **R86**）
- 性质：纯取证（零 `crates/` 行为码、零 REA job、零新 E-ID、零 War3.exe 启动/attach；增补落 `docs/evidence/e0330.md` 增补二）
- 基线：开工前 `git fetch origin`；提交前 HEAD＝`4316521e`（R81 ITEM2-EV / R83 RNG-EV / R84 REMAIN7-EV / R85 RNG-SWAP-W / R104 LAN-SUBSCREEN-W 均已落库）。目标二进制哈希核对一致：
  - `testdata/WarcraftIIIFrozenThrone/War3.exe` sha256=`487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`
  - `testdata/WarcraftIIIFrozenThrone/Game.dll` sha256=`e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（ImageBase `0x6f000000`，`.text` `0x6f001000..0x6f94e000`，9,752,576 B）
- 共享 REA 桥状态：`node D:/tools/rea-snapshots/rea-job.mjs --status` 报驱动未运行、Ghidra 桥冷、队列 27——按纪律不阻塞、不触碰，全程走零桥 Capstone x86-32 反汇编＋全镜像扫描＋Unicorn `uc_emu32` 真字节执行台（`--selftest` 10/10 PASS）；Ghidra raw 伪码与 xrefs 记为待桥项。
- 控制器附注：本窗由定时任务自动开启，用户不在线。无阻塞性用户裁决需求，以下 2 项非阻塞建议决策记入本记录与收班报告：
  1. 对 R79/R82 已落产品码的勘误候选 E1–E8（详见 `docs/evidence/e0330.md` 增补二·2）以及 `e0330.md` Q2.3「临时线程→临时子 JASS VM」措辞修正，待后续「驱动路径续接写码窗」一并消费并裁决 `AiThread::on_vm_return`／`ThreadRunStep`／`current_ai_slot` 槽 0 兜底的去留；
  2. G12（生产路径 `world_entry` 按 E-0130 生效序装配 `{common.j, common.ai, script}` 供给面）是否随续接写码窗合开或由入口面属主单开。

## 目标

逐项取证闭合 AI-DRIVE-W（对局台账 R82，提交 `cd3edf96`，任务记录 `.zcode/plans/battle-ai-drive-20261203.md`）登记的证据空洞 G1–G11（余量覆盖 G10），交付静态与真字节双探针及双跑同哈希摘要，并在 `docs/evidence/e0330.md` 追加「增补二（驱动路径空洞 G1–G11＋G10 与续接契约）」，为下一「驱动路径续接写码窗」提供可落码契约与验收向量。

## 证据 ID 与资源/REA 依赖

- 主挂接证据：`E-0330`（`docs/evidence/e0330.md` Q1–Q5＋增补一＋AI2-W/AI-DRIVE-W 消费注记），执行台先例 `evidence/parsers/probe_e0330_ai_natives_emu.py` 与 `probe_e0330_ai_deep_emu.py`。
- 查库先行命中的既有证据：`E-0211` 增补J（`evidence/summaries/e0211j-execchain.txt`＋在库 raw `out-20261114051033-e0211j-c-thunk-f3e8.json`、`out-20261114051519-e0211j-e-interp-y693.json`、`out-20261114050401-e0211j-a-execchain-lccn.json`）、`E-0231`（定时器族 1 最小堆 `[[0x6fbb82bc]+0x40]`、`evidence/summaries/e0231-timerdomain.txt`）、`E-0327` Q3（`0x6f7e3b90` 写 TLS 槽 5 栈顶帧三字段）、`E-0250e`（`e0250e-cells-scan.txt`）。
- 本窗交付产物与 SHA-256：
  - `evidence/parsers/probe_e0330_drive_static.py`：`6e988735877d701c91d96e795d60a21ef5431c02cce9f1bc2fbc8d54d0f7bb5f`
  - `evidence/parsers/probe_e0330_drive_emu.py`：`6ba431f779e8c86f2dfb63b3b2644cfde03c2b128350077772c5fd45b2a43166`
  - `evidence/summaries/e0330-drive-static.txt`（8,863 B，39/39 PASS）：`352ddef0dde925c6db9614c6f0504f0ba7811fae118b060aa3f72820e1260597`
  - `evidence/summaries/e0330-drive-emu.txt`（9,004 B，79/79 PASS）：`2d06d0c015456dc3160db2a9e480f945ed2ff800a455a32acd1ed883ed3a5593`

## 实现范围（文件面）

纯取证窗，**零 `crates/` 改动**（不触碰 AI-DRIVE-W 已落的产品码与测试）：
- `docs/evidence/e0330.md`：文末追加认领块与「增补二（驱动路径空洞 G1–G11＋G10 与续接契约）」（纯 CRLF）
- `evidence/parsers/probe_e0330_drive_static.py`（新，纯 LF）
- `evidence/parsers/probe_e0330_drive_emu.py`（新，纯 LF）
- `evidence/summaries/e0330-drive-static.txt`（新，纯 LF）
- `evidence/summaries/e0330-drive-emu.txt`（新，纯 LF）
- `docs/EVIDENCE.md`：仅更新 E-0330 行增补列（纯 CRLF）
- `docs/TRACKS.md`：仅更新 TR-BATTLE 对应句（纯 LF）
- `.zcode/plans/battle-parity-ledger.md`：文末追加 R86 节（纯 LF）
- `.zcode/plans/battle-ai-drive-ev-20261204.md`：本任务记录

## 取证闭合摘要（G1–G11＋G10）

- **G1 (`CAiThread::Run@0x6f890960..0x6f890a70`)**：保存/切换/复原 `[0x6fbf1854]` 与 `[+0x29c]`；`eax==2`→`ScheduleTimer(&1.0f@0x6fbb81d8)`、`eax==3`→`ScheduleTimer(&local([+0x28]))`、其余码（`1/4/5/7`）不重排；两通道负证永不销毁线程、永不清 `[+0x254+slot*0xc]`（`S1.1–S1.7`、`D01–D10`）。
- **G2 (`ScheduleTimer@0x6f892360`→`CAgentTimer`→族 1→`OnTimer@0x6f8924a0`)**：挂 `[CAiThread+0x44]`（虚表 `0x6f952aa0`，`vt+8=0x6f0430d0`/`vt+0xc=0x6f043b70`）至 **E-0231 定时器族 1（`[[0x6fbb82bc]+0x40]`）**，事件 `0xd01bf`、one-shot；取消前节点（`|=0x10000`）；下界 **`0x38d1b717 (0.0001f)`**；`120.0f` 分块并按软浮点 `fmod@0x6f053df0` 求余（实测 `250.5f mod 120.0f = 0x4128000c ≈ 10.5000114f`）；到期直调 `target->vt+0xc = CAiThread::OnTimer`（先判世界活跃门 `[0x6fbe4238] && [+0x3e0]!=0` 与 `0xd01bf`，再判暂停门 `[+0x1d8]!=0`→`1.0s`，否则 `Run`；`S2.1–S2.5`、`T01–T07`）。
- **G3 (`0x6f8a1ac0→0x6f8953d0`)**：仅清空/派发 `[CAiPlayer+0x2dc]` 延迟单位指令队列，零触碰 `CAiThread/OnTimer/Run/+0x254`；`CAiPlayer+0x6c` 定时器（`0.001f`）与线程定时器完全解耦（`S3.1–S3.3`、`Q01–Q03`）。
- **G4／G11 (`[0x6fbf1854]` 写站＋Q2.3 勘误核实)**：全 `.text` 123 处＝仅 6 写站（`0x6f88c180` 内联 ctor、`0x6f88c4c0` 仅 2 处 SEH 展开、`Run` 2 站、`EvalHeroSkill` 2 站）＋117 读＋0 取址；全非 `.text` 0 指针。**G11 终裁**：Q2.3「`Run` 保存/切换 `[0x6fbf1854]`」在真实机器字节下**为真**（在档 Ghidra 伪码系死存储优化省略）；另发现 Q2.3 写 `EvalHeroSkill` 建/销「临时线程」不精确，实为临时子 JASS VM（`S4.1–S4.3`、`D01–D10`/`S04`/`H03`）。
- **G5 (`StartThread@0x6f89dc10`＋`Init@0x6f891030`)**：满 6 槽 `ret 4` 零副作用；空槽派生 `0x28a8B` 子 `JassInstance`（`0x6f7eccb0`）并由 `Init` **同步直调 `Run`**（`.text` 唯二 `Run` 调用站＝`0x6f8910a8` 与 `0x6f8924f9`），支持栈式嵌套重入（`S5.1–S5.4`、`S01–S04`）。
- **G6 (`FUN_6f7e2fa0→FUN_6f7f2b40`)**：五参＝`p1=args`、`p2=out_ret`、`p3=op_limit`、`p4=未用`、`p5=force_fresh`；永不跑 `<init>`；`[inst+0x20]!=0 && p5==0` 续跑（预算取 `p3`）；`ret∈{2,3,4}` 保 `pc`/双帧，其余复原旧 `pc` 并弹双帧（`S6.1–S6.3`、`F01–F05`）。
- **G7 (`Sleep`＋解释器 `0x15`＋`FUN_6f7f1970`)**：先 `0x6f7e3b90(&0.0f,0)` 写 TLS5 栈顶 `inst(+0x34=1,+0x38=0,+0x40=0.0f)`，后 `FloatStat::Set@0x6f2298f0` 写 `[thread+0x28]=dur`；解释器入口清 `+0x34/+0x38/+0x3c`、取指先推 `pc+=8`、`0x15` 后 `+0x34→3`/`+0x3c→4`、预算耗尽→`2` 均保下一条 `pc`；`FUN_6f7f1970` 硬编码 `300,000` 续跑（`S7.1–S7.5`、`P01–P06`）。
- **G8 (`FUN_6f7e2f60→FUN_6f7f2940`)**：`p3!=0 && [inst+0x20]!=0` 优先走 `FUN_6f7f1970`（跳 `<init>`、硬编码 300,000）；否则 `p2=run_init` 控制跑全部 `[+0x2880]` `<init>`（各 300,000），名查不中返 `5` 且零 `<init>`（`S8.1–S8.2`、`R01–R05`）。
- **G9 (`EvalHeroSkill@0x6f89db40→0x6f892030`)**：唯一上游 `0x6f88e230@0x6f88e297`；`threads[0]` 或 `[+0x40]` 空返 `0`；严格序＝切 `[0x6fbf1854]=threads[0]`→`SetCurrentHero(hero)`→派生临时 VM→`FUN_6f7e2fa0(&ret,300000)`→销临时 VM→`SetCurrentHero(0)`→复原→返 `ret`（`S9.1–S9.3`、`H01–H04`）。
- **G10（余量，124 名空上下文 `[0x6fbf1854]==0`）**：15 无关／20 空守卫 void no-op／7 空守卫返 **`0`**（含 `TownWithMine==0`，非 `-1`）／82 无守卫崩（抽 8 名零页未映射全陷阱），**零一例回退玩家槽 0**（`S10.1`、`N01–N35`）。

## 未决项（沿留与待桥项）

1. **G12（产品入口装配）**：生产路径在 `world_entry` 按 E-0130 生效序为 `AiThreadDrive` 装配 `{common.j, common.ai, script}` 供给面（归入口面属主）。
2. **待桥项（REA 共享桥冷，不阻塞写码窗）**：`0x6f890960 / 0x6f892360 / 0x6f0430d0 / 0x6f043b70 / 0x6f8953d0 / 0x6f89dc10 / 0x6f891030 / 0x6f7f2b40 / 0x6f7f2940 / 0x6f7f1970 / 0x6f8a1400 / 0x6f892030` 的 Ghidra 符号/xrefs raw 归档。
3. **运行期验证**：零执行（只读观测配方已记入 `docs/evidence/e0330.md` 增补二·4）。
4. **对 R79/R82 勘误候选 E1–E8**：详见 `docs/evidence/e0330.md` 增补二·2，交下一续接写码窗消费与裁决。

## 验证结果

**聚焦口径**（纯取证窗，零 `crates/` 行为代码改动，按用户令与任务书不跑全量门）：
- `python -I evidence/parsers/uc_emu32.py --selftest`：**10/10 PASS**。
- `python -I evidence/parsers/probe_e0330_drive_static.py --write && --check`：**39/39 PASS**，双跑同哈希 `352ddef0dde925c6db9614c6f0504f0ba7811fae118b060aa3f72820e1260597`（8,863 B）。
- `python -I evidence/parsers/probe_e0330_drive_emu.py --write && --check`：**79/79 PASS**，双跑同哈希 `2d06d0c015456dc3160db2a9e480f945ed2ff800a455a32acd1ed883ed3a5593`（9,004 B）；全部 35 名空上下文实测入口 VA 与 `0x6f892dc0` 注册表交叉核对 0 错位；自检失败时 `--write` 拒写机制已实测触发验证。
- `cargo test --workspace --test evidence_index_format`（前置 `D:\c-migrated\rustup\toolchains\stable-x86_64-pc-windows-msvc\bin`）：**5 passed; 0 failed; 0 ignored**（0.01s）。
- 临时文件清理：`.local/aidrive-ev/` 已删除；全交付件行尾核查无混行（`e0330.md`/`EVIDENCE.md` 纯 CRLF，其余纯 LF）。
- 运行期/真机验证：未执行（零 War3.exe 启动/attach）。
- **落库与推送核对**：主提交 `17513329`（9 文件，UTF-8 `git cat-file` 核对完整，已推送 `origin/main`）。同分钟先落库的 `5f4d18d8`（STOPMAP-W R87）在 `battle-parity-ledger.md` 的 R87 节已由 `17513329` 保留（R86→R87 升序并存），在 `docs/TRACKS.md` 的 R87 前缀与派刀输入行已由 `324f4ae1` 在当前 HEAD 上与 R86 合并恢复；九文件零漏改、零越界。
