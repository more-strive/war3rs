# BOOLEXPR-EV 任务记录（2026-12-04 开工，对局线·纯取证）

> 本文件随窗推进改写；「验证结果」只认命令实际输出。

## 目标

把 JASS boolexpr／condition 求值链的静态证据闭合，给「boolexpr 求值写码窗」一份可落码契约：
Q1 类型域与槽表、Q2 `FUN_6f278bb0` 逐句、Q3 各算子体、Q4 `+flt`（Filter）求值体与枚举上下文、
Q5 与 TriggerEvaluate／TriggerExecute／TriggerAddCondition 的衔接、Q6 uc_emu32 真字节验收向量。

零 `crates/` 行为码；不改 `trigger_host.rs`／`collections.rs`；与真字节不符处只列勘误候选。

## 基线

- 开工 HEAD `70213a2f`（已 fetch 快进）；中途他窗推进到 `094dd23c`（2026-12-04 21:13，E-0330 增补三）；
  收班 fetch 见 origin/main 再前进五笔（菜单线，含 `docs/EVIDENCE.md` 一行），本地 main 快进到
  **`4b7ef8a9`＝提交基**；共享文档增量按该基的 HEAD 字节重建（E-0211／E-0239 两行与对局台账末节
  R96 未被他窗改动，轮号 R97 成立）。
- 目标二进制：`testdata\WarcraftIIIFrozenThrone\Game.dll`
  sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`；
  `War3.exe` sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`（开工已核）。
- 工作区他窗在途改动（`script_runtime/compiler*.rs` 等）一律不碰。

## 证据 ID 与依赖

- 复用（不重取）：E-0211（增补M／P／S／w25、面3 RTTI、VM 槽）、E-0239（AGILE 类型注册表）、
  E-0269 §3–§5（评估链 asm／IntMini／GroupEnum·ForGroup）、E-0245 §5/§7（ForceEnumPlayers／Filter 原生层）、
  E-0253 §7、E-0318 ③（VM 槽栈压/弹真字节）。
- 本窗新增：E-0211 文末「增补Z」（事实面 Z1–Z9＋落码契约 C1–C8＋验收向量＋他机只读探针配方＋
  勘误候选＋沿留）；E-0239 文末一段（未决①–④闭合与勘误候选）；台账 R97；EVIDENCE 两行；TRACKS 本轨一句。
- 资源：仅 Game.dll 盘面文件（零桥 capstone＋uc_emu32）；零 REA job、零运行期、本机不启动不 attach。

## 取证方法与自纠

- 两探针均「语义钉值＋独立模型对拍」：静态探针 133 检（RTTI 链、槽表、逐句钉值、全 `.text` 两通道扫描、
  负结论）；执行台探针 20 检（真 boolexpr 对象＋真折算环／聚合器／fire／枚举回调／挂接链，对象内存按静态
  布局自建并逐字段注明来源）。
- 被真字节纠正的三处读数（已如实入档，e0211.md 增补Z 认领段）：①调码体 `FUN_6f1da9a0` 的 ECX＝
  `[0x6fbe4238]` 宿主本身（初读为槽栈对象 `[宿主+0x1c]`）；②CAgent 槽9 `FUN_6f0384d0` 恒返 0
  （初读为「返槽10 之值」致 kind 单元误取表项 6/7）；③IntMini 槽3 实参序＝（序号, ctx）（初读反）。
- 中途一个阶段性判断被推翻并撤回：P④ 曾按「IntMini 槽3 非写方」判为维持静态死路，真字节显示槽3
  即挂接写站后改写为正向链（静 §11＋真 E10）。

## 未决项

1. `+trg` 域对象 q 的装表站与表项 `[+0x78]` 实值——仅运行期可得；他机只读探针配方六条在 e0211.md
   增补Z「仅运行期可得」。E-0269 §4 消费桥（新触发器折算 kind∈{2,6}、fire 门 kind≠0）仍为分析推断。
2. q 的缓存粒度（按类型／按上下文）未逐——决定 kind 是否类型级共享（契约 C8 按类型级单点给）。
3. `FUN_6f1bfac0` 状态码语义（求值体只认 1）与 JASS 布尔返回值位型。
4. 全 `.text` `call dword ptr [reg+0x78]` 54 站中别类对象的 43 站未逐；2 站未确认入口。
5. `FUN_6f266f90` 内部；CTriggerWar3 槽8 `FUN_6f279450`→0x6f043dd0 上下文转调体；
   TriggerClearConditions／TriggerRemoveCondition 体；引擎内建触发器是否走同一挂接链。
6. 勘误候选 17 条（e0211.md 增补Z）待各归属窗裁决；本窗不代改 `e0269.md`（UANIM-EV 在途）等产品档。
7. 写码窗接口：按 C1–C8 落 `trigger_host.rs` 与 `collections.rs` 四处 filter 站
   （InRange／InRect／OfPlayer／ForceEnumPlayers），「条件在档＝结构化停」可解除；kind 输入面由逐触发器
   setter 改类型级单点。

## 实现范围

零 `crates/` 行为码、零既有测试改动。文件面：

- 新增 `evidence/parsers/probe_e0211_boolexpr_static.py`、`evidence/parsers/probe_e0211_boolexpr_emu.py`；
  新增 `evidence/summaries/e0211-boolexpr-static.txt`、`evidence/summaries/e0211-boolexpr-emu.txt`。
- `docs/evidence/e0211.md` 文末追加「增补Z」；`docs/evidence/e0239.md` 文末追加一段。
- `.zcode/plans/battle-parity-ledger.md` 追加 R97；`docs/EVIDENCE.md` 只改 E-0211、E-0239 两行；
  `docs/TRACKS.md` 只改 TR-BATTLE 行一句（HEAD 字节＋本窗增量，逐行保留既有行尾）。
- 中间文件 `.local/boolexpr-ev/`（草稿反汇编脚本与输出、blob 构造脚本）收尾清理。

## 验证结果

- `python -I evidence/parsers/probe_e0211_boolexpr_static.py --write` →
  `[WROTE] … e0211-boolexpr-static.txt (51266 B, PASS=133/FAIL=0, sha256=5279db70dbe4a196a9554e35330fa4a6bf5c536ded842810735e8d7f08efdd27)`，
  exit 0，stderr 空；`--check`×2 → `[CHECK PASS]` 同哈希，exit 0。
- `python -I evidence/parsers/probe_e0211_boolexpr_emu.py --write` →
  `[WROTE] … e0211-boolexpr-emu.txt (19938 B, PASS=20/FAIL=0, sha256=b211ba2dcb94d975b417c6af7b3a8b289a16415feaa17164600c8d826d35f66f)`；
  `--check`×2 → `[CHECK PASS]` 同哈希。
- `cargo test --workspace --test evidence_index_format`（HEAD `4b7ef8a9`，主目录混合树含他窗
  `script_runtime/compiler*` 在途改动）：`test result: ok. 5 passed; 0 failed; 0 ignored`（round 1 rc=0，
  46.48s；Compiling 行数 1＝快进后 war3 库重编，非整库冷编）。
- 口径：零行为代码，全量 `./war3rs.ps1 test`／`build` 未跑，归收班/验收级。
