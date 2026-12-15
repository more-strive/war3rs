# SLOT-DISPATCH-EV 任务记录（menu 台账 R410，2026-12-15）

窗别：war3rs 仓库 main 分支 menu 线（TR-GLUE 屏族）取证窗，ZCode 派工体系窗，模型 GLM-5.4。纯取证零码。

## 目标

消费 menu 台账 R408 沿留①②（E-0169 域）：

1. CPlayerSlot slot3 事件分发体 0x6f296ae0 的六路目标族——R408 已界内 call 面的四体（0x6f298e30／0x6f298f50／0x6f298560／0x6f296d40）站级全形＋各自跳表目标逐体；case4/5（0x6f298ec0／0x6f296060）只做在库 join 不重取。
2. slot21（基 0x6f297690）真尾定界（字节级 body 规则＋CC 填充，packed 区不越界）＋fn 0x6f297830／0x6f297b80 业务名按在库 join（无 RTTI 或串锚才登记不可定谳）。

R408 沿留③（0x6f0ab3b0 72 站）④（0x6f56b6f0／0x6f573b10）⑤（World 带，归对局线）本窗不取。

## 对账（现读为准）

- 开工 HEAD `a0d6616d`（＝调度基点）；git log 近 36 小时 167 提交按 SLOT-DISPATCH／slot3／0x6f298e30／0x6f297690 扫描，只命中 R408 源提交 4552ef35＝任务面未被消费。ListSessions「SLOT-DISPATCH」仅本窗；前棒 sess_8f895be0 不必联系。
- 班中 PREFS-SEMNAME-W 先落 R409（`6c842224`）＝本窗顺延取 **R410**；落库基点 `6c842224`（blob 自该提交 `git show` 构造，显式 `--base`）。
- **任务书前提勘正**：R408 记「查库先行 15 地址全库零命中」是假阴性。六路分发目标族的体级语义自 2026-11-18 起已在库：E-0273 事实⑥ D4、E-0277 D 级（＋raw e277b 十体）、E-0321 增补 Q1 与消费注记四。成因＝库内用 Ghidra 记法 `FUN_6f29xxxx`（无 `0x` 前缀），按 `0x6f29xxxx` 检索必漏。同理，任务书预判「fn 0x6f297b80 业务名无锚即登记不可定谳」不成立——e0070／e0118 摘要早有其 slot43 vtable 锚。
- 因此本窗定位为**对账核转＋站级字节钉**：语义引用既有 E-ID 即闭，不重证；只补真空洞（站级全形、真尾定界、R405/R408 extent 勘正）。

## 证据 ID

- **本窗登记**：E-0169 增补七（`docs/evidence/e0169.md`）。
- **引用（不重证）**：E-0273 事实⑥ D4（槽3 6 case 表＋内层映射）；E-0277 D 级（6 case handler 体语义；raw `evidence/raw/out-20261118130611-e277b-playerslot-handlers-ljx8.json`，sha256 `bd0e2139…a3efc`，E-0321 登记，本窗复核同哈希、10/10 成功）；E-0321 增补 Q1（`FUN_6f28d2e0` idx↔(status,is_comp,ai_diff) 六态编解码、`FUN_6f29cfe0` 显隐矩阵）＋消费注记四（观战门补钉、申请原语命名）＋slot55 十帧映射；E-0244／E-0325（槽43 试接语义）；E-0152（选中档 getter `FUN_6f291d50` 消费者全集）；`evidence/summaries/e0070-family-overrides.txt`、`e0118-bnet-family.txt`（slot43／slot21 vtable 锚）；E-0169 本档（`FUN_6f0be360` 域A 谓词、`FUN_6f0beed0` 焦点获取阻断门）。

## 资源与 REA 依赖

- 目标：`testdata\WarcraftIIIFrozenThrone\Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`；`War3.exe` sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`（仅核哈希，零启动）。
- REA 桥冷（`rea-job.mjs --status`＝驱动未运行）→ 全程零桥 capstone 通道，零 REA job。在库 raw e277b 只读引用。

## 实现范围

纯取证零码，crates/ 零触碰。新增：

- `evidence/parsers/probe_slot_dispatch_ev_bodies.py`（探针，20 检查）；
- `evidence/summaries/slot-dispatch-ev-bodies.txt`（摘要，36,554 B，含十体站级全量指令清单）。

定谳要点：

- **分发体 0x6f296ae0**：code 84B＋跳表 6 项＋CC 4B；序言补列 `mov ebp,esp@ae1`；六臂 9B `call／pop ebp／ret 4`；缺省臂尾跳 0x6f09b470；六 handler 各恰 1 个 E8 caller。
- **case0 0x6f298e30＝NameMenu 选择体**（code 134B）：槽态解码→显隐矩阵→全局 getter 在场门→选中项解码→name-status 申请。E-0277 的「矩形域」标签登记为勘正候选（三个局部量是 `FUN_6f28d2e0` 出参＝槽状态三元组，raw 伪码可核）。
- **case1 0x6f298560＝RaceMenu**（code 144B＋跳表 5 项）：idx→位码 {0→0x20,1→1,2→2,3→8,4→4}。
- **case2 0x6f298f50＝队伍/色选择**（code 142B）：`[obj+0x23c]==0` 零选支。
- **case3 0x6f296d40＝HandicapMenu**（code 151B＋跳表 6 项）：idx→档位 {0→100,1→90,2→80,3→70,4→60,5→50}。
- 三体同形中段＝setter→`0x6f2821e0`→`0x6f286b80`→S6 门 `0x6f30e890`→在线申请／本地支双路。case4/5 指令级同头 15 条，帧名串 `0x6f979d28="TeamColorMenu"`。
- **slot21 真尾＝0x6f297769**：尾后是对齐垫 3B＋内嵌键码跳表 7 项 [0x6f29776c,0x6f297788)＋CC 8B。R405/R408 的 extent 法在此失步，越界吞并了两个独立函数。
- **fn 0x6f297830＝CMapPreferenceBox slot21 覆写**；**fn 0x6f297b80＝列表框族 slot43 焦点试接基类体**（16 表安装，两侧有 CC，非 packed）；越界吞并的第一体 **fn 0x6f297790＝CMapList slot21 覆写**；slot21 覆写族 16 类闭合（12 沿承＋4 覆写）。
- **R405/R408 extent 勘正三处**（登记不翻原文）：slot21 [..0x6f2978a1)→[..0x6f297788)；0x6f298560 [..0x6f298622)→[..0x6f298604)；0x6f296d40 [..0x6f296e35)→[..0x6f296df0)；R408「界内 7／8 call」真值 6／6。
- **真尾规则**（供零桥窗复用）：带内嵌 switch 跳表的函数上，「ret 后随 CC／55 8B EC」extent 法必失步；改为遇 `jmp dword ptr [reg*l+disp32]` 记跳表基 T、指令地址达 T 即止，code_end＝末个 ret／无条件 jmp 之尾，表项数＝前置 cmp 上界＋1。

## 未决项

本窗无新增未决。沿留移交（R411 起）＝R408 沿留③④⑤照录维持＋SLOT-LOAD-EV4 R407 沿留①-④与 R409 无新增未决原样照录。

## 验证结果（实际输出）

```
python -I evidence/parsers/probe_slot_dispatch_ev_bodies.py --write   # 第一次
[write] evidence\summaries\slot-dispatch-ev-bodies.txt (36554 bytes)
sha256 5a4bae6cda8cf598c253080861a8371713db795a75c79f9e36751ad5eb631830
python -I evidence/parsers/probe_slot_dispatch_ev_bodies.py --check
[check] IDENTICAL
python -I evidence/parsers/probe_slot_dispatch_ev_bodies.py --write   # 第二次
[write] evidence\summaries\slot-dispatch-ev-bodies.txt (36554 bytes)
sha256 5a4bae6cda8cf598c253080861a8371713db795a75c79f9e36751ad5eb631830
python -I evidence/parsers/probe_slot_dispatch_ev_bodies.py --check
[check] IDENTICAL
```

- 自检：**总计 20 检查，FAIL=0**（exit 0）；摘要 36,554 B、CR 0、纯 LF。
- 首跑 17/20，三红全为自身钉值缺陷，逐项定位后修正：①`"esi, 0x%x" % v` 把 1/2/8/4 格式化成 `0x1`，而 capstone 对小立即数按十进制渲染（case3 的值都 ≥0x32 故侥幸未红）→改解析操作数比较；②case4/5「同头」按字节恒等钉，三个 call rel32 随址而异必红→改指令级 15 条比较；③`[ebp + 0x8]` 笔误→`[ebp + 8]`。转绿后又做一轮叙述复核，改四处（case0 出参顺序、slot21 键 0x201 支漏「查询值≥0」、CMapList 覆写键→臂描述与跳表不符→改探针机械解码、CMapPreferenceBox 门条件写粗）。
- 全量未跑〔多窗口令〕；纯取证零 crates，cargo 门不适用。

## 账目

- `docs/evidence/e0169.md` 增补七（BLOBFILE 自 HEAD blob 纯 LF 尾追加，显式 `--base`；盘面为陈旧基不触碰）
- `.zcode/plans/menu-parity-ledger.md` R410 节（BLOBFILE 同口径）
- `docs/tracks/tr-glue.md` 前沿行（BLOBFILE，插在首条「已取证」之前）
- `evidence/parsers/probe_slot_dispatch_ev_bodies.py`、`evidence/summaries/slot-dispatch-ev-bodies.txt`（新件）
- 本任务记录
- EVIDENCE.md／TRACKS.md 索引 token 归收班窗，零触碰；他窗在途件零触碰零代修零卷入；工作件留 `.local/slot-dispatch-ev/` 不入仓。
