# CARGO-TIMER-EV 任务记录（2026-12-15，render 台账 w44 第 110 轮）

## 目标

消费 render 台账 R109（OCCUP-ORDER-EV，602d85f8）沿留移交第①②件（E-0264 域，`docs/evidence/e0264.md` 增补十 D）：

- ① 订单 id `0xd0050`／`0xd004f` 的名字解析——先查库看有无别的命名通道（RTTI、串锚、资源表、外部数据文件），有就定名，查不到就登记不可定谳并写明查过哪些通道，不猜。
- ② `CAgentTimer::Start`（slot2 `0x6f042fc0`）时基归一——池 `[+0x40]`／`[+0x44]`、`[+0x48]`、`FUN_6f0528b0`／`FUN_6f0529d0` 逐体站级全形并按在库 join 定名；`FUN_6f032650` 入队体读完。

第③件（g1 两旗业务名）归运行期域不取；④⑤⑥留下一刀。纯取证零码。

## 证据 ID

零新 E-ID；落 `E-0264` 增补十一（`docs/evidence/e0264.md`）。查库引用：E-0310 Q4、E-0250 事实K／事实L／事实Z、E-0231（班十七 3／WS6／TIMER-EV3–EV4／WS29 ⑧／WSIMSUB2-EV）、E-0254 §2 勘正、E-0240、E-0253、E-0269 补记十、E-0330 G2、E-0002。

## 资源／REA 依赖

- 目标 `testdata/WarcraftIIIFrozenThrone/Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`、`War3.exe` sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`（开工 `sha256sum` 实跑一致）。
- 零 REA job（桥冷；零桥 capstone 5.0.7 直读＋`evidence/parsers/uc_emu32.py` 段内真字节向量）。零 War3.exe 启动／attach／运行期探针；零视觉判读。
- 在库件复用：`evidence/parsers/_dump/e0258-f/0x6f46a570.c`（Ghidra 伪码）、`evidence/summaries/e0231-timerev3-static.txt`（sift-up 全文）等。

## 未决项（沿留移交，第 111 轮起）

1. 同串第二注册面 `FUN_6f6c5a20`（E8 callers 恰 348，宿主 0x6f6d8a10 起巨体）的业务名与记录布局（本窗只登记形态）。
2. 队列名后缀 "(l)" 的展开义（静态不可定；运行期他机）。
3. `[Q+0x4c]` bit12（仅 `[mgr+0x40]` 队列建后置位）语义。
4. `FUN_6f031ce0` 第二 caller `0x6f0361e8` 语境。
5. R109 沿留③④⑤⑥原样接转（③ g1 两旗业务名归运行期域；④ `[cargo+0x50]` 字段号与 `[Adro+0xf8]/[+0x100]` 写方；⑤ 宿主 `vt+0xb8`→`FUN_6f03b720` 位置惯用对；⑥ slot28 钳制尾段与 CTextArea 取矩形产品承载）。
6. 消费候选：产品 `crates/war3/src/tick_consumers/mod.rs` 的 `timer_start_e0231` 触发器通道沿旧 `now+timeout`，未承载 Start slot2 两级钳（模数上限＋eps 下限）——适用性归消费窗按通道入口裁定。
7. 勘误候选五条（登记不翻原文，归各归属窗裁定）：见 e0264 增补十一 A／B 两节。

## 实现范围

纯取证零码：`crates/` 零触碰。新增探针与摘要，追加 e0264 增补十一、render 台账 R110 节，改写 tr-render 前沿行。`EVIDENCE.md`／`TRACKS.md` 索引 token 归收班窗零触碰。

## 定谳摘要

- ① `0xd0050`＝"unloadall"、`0xd004f`＝"unload"——静态注册体 `FUN_6f46a570` 的 348 对（E-0310 Q4／E-0250 事实K 在库；产品 `order_table.rs` 已载）。R109「串池无文件内指针表＝名字未解析」是单通道假阴性。
- ② Start 归一＝`Q = clock_sel ? [mgr+0x44] : [mgr+0x40]`（mgr＝`[0x6fbb82bc]`＝AGILE_DATA 单例；两队列＝"Agile/Timer Dispatch/Queue"／"…/Queue (l)"，类 `NIpse::CSiDispatch<CAgentTimer,K>`，共用族1 步进体）；`dur ≥ [Q+0x48]`（时钟模数，初 `*[0x6fbb8268]`＝300.0f）⇒ `dur = 模数 − 1e-3f`（软减 `FUN_6f0528b0`）；再 `max(dur, 1e-4f)`；`due = [Q+0x40] + dur`（软加 `FUN_6f0529d0`）；`FUN_6f032650`＝族1 入堆 sift-up（E-0231 在库全文）。

## 验证结果（实际输出）

```
python -I evidence/parsers/probe_cargo_timer_ev.py            → PASS 788 FAIL 0
python -I evidence/parsers/probe_cargo_timer_ev.py --write    → PASS 788 FAIL 0  sha256 7b265274a0ad442ab5455c9ae09395c0a00e40078ca344cbcc4c13fcb8040549
python -I evidence/parsers/probe_cargo_timer_ev.py --write    → PASS 788 FAIL 0  sha256 7b265274a0ad442ab5455c9ae09395c0a00e40078ca344cbcc4c13fcb8040549
python -I evidence/parsers/probe_cargo_timer_ev.py --check    → CHECK SAME-HASH / PASS 788 FAIL 0
```

探针 sha256 `97d2ebbe142acd7a246f1e8bdc4f98c868c51334a24fd1da3730a8c1e273c097`；788＝660 站级钉＋128 断言（含 14 真字节向量×2）。首跑 13 红全为探针自身钉值缺陷，逐项对照真字节修正（「自检红先核自己钉值」）。全量未跑（多窗口令；纯取证零码刀，零 cargo 面）。

## 开工对账与取号

- fetch 后 HEAD `602d85f8`＝origin/main＝调度基点；落位前复核 HEAD `f2ffa34b`（班中他窗三笔：8f95344d／9feeb3b0／f2ffa34b，与本窗三份共享档零交集）。
- 近 36h `git log` 按 CARGO-TIMER／0xd0050／6f032650／CAgentTimer 查仅命中 R109 自身＝任务面未被消费；ListSessions 无第二个 render 窗。
- 任务书写「末节第 110 轮已落库、本窗开第 111 轮」，HEAD 台账末节实读＝第 109 轮（其沿留写「第 110 轮起」）→按「末节现读顺延」取 **R110**。
- 盘面 `worldrender-parity-ledger.md` 是陈旧基（缺 R103／R109 两节，非他窗在途）→按 BLOBFILE 自 HEAD 重造，不读盘面当基线。

## 账目

- `evidence/parsers/probe_cargo_timer_ev.py`、`evidence/summaries/cargo-timer-ev.txt`（新件，纯 LF）
- `docs/evidence/e0264.md`（增补十一·BLOBFILE 自 HEAD blob 尾追加）
- `.zcode/plans/worldrender-parity-ledger.md`（R110 节·BLOBFILE）
- `docs/tracks/tr-render.md`（前沿行第 110 轮置顶、第 109 轮降前序·BLOBFILE）
- `.zcode/plans/cargo-timer-ev-20261215.md`（本件）
- 工作件留 `.local/cargo-timer-ev/`，不入仓

## 收尾复核

见本班简报（git status --porcelain 复核、push 结果）。
