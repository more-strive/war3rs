# BLIGHT-EV6 对局线纯取证窗（2026-12-08，台账 R194；开工基线 HEAD=72e9fe03，落库基线 HEAD=5fe048a8）

## 目标

将 `docs/evidence/e0278.md`「消费注记七（BLIGHT-W5，R184，提交 `666dcaab`）」新登记的六项沿留（L1248-1252）逐条取证定谳，交付落码契约 **C-B30..C-B35** 给后续纯消费写码窗（纯取证：零 `crates/` 触碰、零 War3.exe 启动/attach、零运行期探针、零行为代码、零新 E-ID、零 REA job）。

| 编号 | 沿留项 | 定谳结果与交付契约 |
|---|---|---|
| G1 | `FUN_6f0f2e50` 事件表遍历深体（六路跳表各臂） | **已闭合（C-B30）**：60 条全体（59 指令＋尾 nop）＋六路跳表 `0x6f0f2ee8`（`case 0..5`）＋6 臂体（53/60/14/24/14/13 条）＋7 下层子体（list1/list2 双链对称挂摘＋`case 5` 写 `[sub+0x48]`）＋版本过滤孪生体 `FUN_6f0f3220`（shell `0x6f0f3300`←`0x6f0f3320`）；互馈 R191 TIMER-EV4 新登记沿留；emu E3 真字节闭合。 |
| G2 | `FUN_6f02f0e0` kind1 回收臂深体（头段哨兵在档） | **已闭合（C-B31）**：38 条全体（E8 唯一 `0x6f030836`）九步拆除链；静态对象 `0x6fb59734` RTTI=`.?AVCAgentDestroyEvent@@`（vt `0x6f952270`，`0x6fb5973c/744` 唯一写站属本体）；`CEffectBlight` 槽4=`0x6f0562e0`／槽13=`0x6f472bb0→0x6f0434f0` 撤钟，`+0x24` vt `0x6f95254c` RTTI=`.?AVCAgentTimer@@`（精化 EV2 L491 标注）；emu E2 三情景全闭合。 |
| G3 | T 原语常量 cell `0x6fbede8c` 值与软加核 `0x6f0529d0` 深体 | **查库双双已闭＋复钉（C-B32）**：`e0250.md` L660（`0x6fbede8c=Float(-98304)=0xC7C00000`，写站 thunk `0x6f017d60`／`_initterm` `0x6f95086c`）＋`e0231.md` TIMER-EV2 ⑧/TIMER-EV4 ⑥（`FUN_6f0529d0` 521/521 零分歧）；emu E1 直跑 `0x6f017d60`→`FUN_6f7203e0` 全域 `n=0..511` **512/512 点 0 ULP**。 |
| G4 | `FUN_6f1c3330` 归并 switch 体归属（e0165 L41） | **已裁决（C-B33）**：`switch(*(槽+0x25c)&0xffffffbf)` 实属调用方 `FUN_6f2bd430`（`CLoading::slot55`）`0x6f2bd89f..0x6f2bd8ec`（跳表 `0x6f2bd9d8`，五种族串 `"Human"`/`"Orc"`/`"NightElf"`/`"Undead"`/`"Default"`→`FUN_6f324ad0("LoadingMeleeBackground", race)`）——**撤回澄清 EV5 归并形误判**＋**登记 `e0165 L41`「全空块」实勘误候选**；`FUN_6f1c3330`（6 条）＋`CC CC`＋独立 `FUN_6f1c3340`（7 条，E8=5）复钉。 |
| G5 | 共用句柄层与 JASS/Ipse 分派层下游 callee | **已闭合定界（C-B34）**：共用句柄层 `0x6fbe40a8` 引 R191 TIMER-EV4 ④闭合；`FUN_6f102450` 16 目标（`0x6f0fb440..0x6f0fb7a0`）全为 22 条同构模板、**16/16 产出类 MSVC RTTI 全闭合**（`NIpse::CRlAgentDef`/`CRlAgent`/`CPoReal`/`CPoPos`/`CPoFlag`/`CPoLink` 全族）；`FUN_6f0f3470`（22 条 `ret 4`→`0x6f107f80([0x6fbc5fb0],2,&triple,[ebp+8])`）体级闭合。 |
| G6 | `'Ablr'`/`'Acrg'` 引擎侧语义名（加全 MPQ 扩扫） | **已闭合（C-B35）**：MSVC RTTI 铁证——`'Ablr'`=`.?AVCAbilityBlightRegen@@`（荒地回血能力，父 `'abil'`，工厂 `0x6fbe705c`，vt `0x6f99bc50`）、`'Acrg'`=`.?AVCAbilityCargo@@`（载具内货物标记能力，父 `'abil'`，工厂 `0x6fbea814`，vt `0x6fa13334`）、`'Babr'`=`.?AVCBuffAuraBlightRegen@@`（父 `'BAUR'`，工厂 `0x6fbe6f50`，vt `0x6f999d9c`）；`[unit+0x5c] bit4` 正名 **`IS_IN_CARGO`**（13 项宿主类虚槽 RTTI 全钉）；四 MPQ 全文本/表格 534 去重/521 解码（`.slk`/`.txt`/`.j`/`.ai` 100% 解码）确认 `'Babr'` 4 档命中（新增 `Units\AbilityData.slk` Y181 `'Aabr'` 雕像光环 `BuffID1='Babr'`），`'Ablr'`/`'Acrg'` 全语料 0 命中＝引擎内建子类定谳。 |

## 证据 ID 与资源/REA 依赖

- 主证：`docs/evidence/e0278.md`（增补 BLIGHT-EV6 节；复用 EV2..EV5 与消费注记四..七）。
- 跨档库引（零重复取证）：`e0250.md` L660／`e0250g-agile-asm.txt` L1441；`e0231.md` TIMER-EV2 ⑧＋TIMER-EV4 ①④⑥；`e0165.md` L41／`e0165-raw-bridge.txt` L215·L290／`e0226.md` L29；`e0211.md` 增补Z/Z-2；`e0239.md`。
- 本窗探针与摘要（全部双跑 `--check` 逐字节一致）：
  - `evidence/parsers/probe_e0278_blight_ev6_static.py`（sha256 `71e92618f6a93c00bbc2f91826f186e99a1c7e7221250133c0339d28d9717d02`）→ `evidence/summaries/blight-ev6-static.txt`（25,405 B，sha256 `b8bac9f32a024856b669128513ef72daeb106c6cde65012b7c1c62b3d8536b6a`，**25/25 PASS**）
  - `evidence/parsers/probe_e0278_blight_ev6_slk.py`（sha256 `5b1bbe92bab2cfc52d238c8f2993dd8adcb0880ba3aa26b004f1faca3d9ec0d0`）→ `evidence/summaries/blight-ev6-slk.txt`（3,741 B，sha256 `4622a2691ee6938d241e680ee83b3a28bbb9cabf41a89ae8307c9ef20027f2fb`，**7/7 PASS**）
  - `evidence/parsers/probe_e0278_blight_ev6_emu.py`（sha256 `de995ec8c4604e212acabd8205be4d07cb5899ac7add661b9bb6edbc464b6aa0`）→ `evidence/summaries/blight-ev6-emu.txt`（1,954 B，sha256 `82b281fb50346b91c31635c5755fef7ca977c4e636f394125f9dc33f3dca04fc`，**7/7 PASS**）
- 目标二进制与 MPQ 核对：
  - `War3.exe`：`487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2` ✓
  - `Game.dll`：`e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a` ✓
  - E-0130 四 MPQ 覆盖序（`War3Patch`/`War3xLocal`/`War3x`/`war3`，摘要逐档记录 sha256）。
- REA 桥状态：开工查 `rea-job.mjs --status` 报驱动未运行、Ghidra 桥冷（队列 6 项），已先报用户；本窗全程零 REA job。

## 实现范围（本窗文件面，零 `crates/` 触碰）

- `evidence/parsers/probe_e0278_blight_ev6_{static,slk,emu}.py`
- `evidence/summaries/blight-ev6-{static,slk,emu}.txt`
- `docs/evidence/e0278.md`（增补 BLIGHT-EV6 节，纯 LF）
- `docs/EVIDENCE.md`（E-0278 行增补 token，BLOBFILE 自 HEAD 构造）
- `docs/TRACKS.md`（TR-BATTLE ⓪ R194 段，BLOBFILE 自 HEAD 构造）
- `.zcode/plans/battle-parity-ledger.md`（R194 节，BLOBFILE 自 HEAD 构造）
- 本任务记录 `.zcode/plans/battle-blight-ev6-20261208.md`

## 未决项（纯登记，非 blight 消费阻塞）

- `FUN_6f107f80` CIpse 事件队列入队核、`FUN_6f10ad60`/`FUN_6f10ace0`/`FUN_6f10ade0` 延迟链表事件分发体、`FUN_6f0f3510` 增量尾处理体、Ipse 16 代理类内部成员方法（均属 Ipse/底层事件总线归属窗）。
- 四 MPQ 跳过之 13 件 `EXPLODE_DELEGATED`（`bnserver-WAR3.ini`＋12 件 BattleNet/Campaign/MultiBoard `.fdf`）仅作带界声明（全部 63 `.slk`/160 `.txt`/5 `.j`/219 `.ai` 均已 100% 解码）。
- 三项跨档勘误/精化候选（旧证原文不动）：`e0165 L41` `case{1,2,4,8}` 实非全空块（设 `edx` 种族串）；BLIGHT-EV2 L491 `0x6f95254c` 精化为 `.?AVCAgentTimer@@`；BLIGHT-EV5「e0165 L41 归并形精化勘误候选」撤回澄清。

## 号位史

- 开工 `HEAD=72e9fe03`（对局台账末节 R191 = TIMER-EV4）暂认 R192；班中 Q8B-W4（`34c3b9dd`）先落保号 R192、HUD-EV9（`5fe048a8`）先落保号 R193，本窗构造 BLOBFILE 前重读 HEAD 两轮让号实取 **R194**；他窗在途件零触碰零卷入。

## 验证结果

- `probe_e0278_blight_ev6_static.py --write` & `--check`：**25/25 PASS**，双跑 SAME（25,405 B，sha256 `b8bac9f3…36b6a`）。
- `probe_e0278_blight_ev6_slk.py --write` & `--check`：**7/7 PASS**，双跑 SAME（3,741 B，sha256 `4622a269…2fb`）。
- `probe_e0278_blight_ev6_emu.py --write` & `--check`：**7/7 PASS**，双跑 SAME（1,954 B，sha256 `82b281fb…4fc`）。
- `cargo test --workspace --test evidence_index_format`（BLOBFILE 覆写 `docs/EVIDENCE.md` 实跑后原样还原）：**5 passed / 0 failed / 0 ignored，EXIT=0（0.01s）**。
- **全量未跑（多窗口令 2026-12-05；纯取证窗零 `crates/` 触碰）**。
