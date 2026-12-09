# 屏 22 CLoadingPlayerSlot 玩家槽带取证（E-0287D）

- 窗期：2026-12-09（记账窗：前一窗余额中断收尾；事实与探针产物沿用原窗，本窗只做自检勘误、登记与提交）
- 性质：纯取证窗（`crates/` 只读）
- 证据 ID：E-0287 增补（E-0287D）
- 上游：E-0287 事实③（屏 22 槽55 四子帧构建）／E-0165 B2·未决⑥（屏 1 绑定对表）／E-0177 显隐藏极性

## 1 目标

把屏 22 `CLoadingPlayerSlot` 从「槽55 四子帧」推进到「玩家槽带（构造／更新／释放）可落码合同」：

1. `FUN_6f2bda00` 四次 `FUN_6f09ef40` 的实参、查找顺序、字段（+0x174/+0x168/+0x16c/+0x170）、失败写回与返回、成功尾虚调 `+0xd0`、零注册；
2. `FUN_6f2eb0a0` 尾段的数组属主、构建/重建门、三趟填装、容量与高度；
3. `FUN_6f2ddcc0` 逐槽填装（行创建、字段、push_back、锚与行高）；
4. `FUN_6f2e7960` 每帧就绪广播与 `FUN_6f2e8b10` 高亮；
5. 接收帧真实 vtable 槽 52/53 极性裁决（与 E-0177 表述冲突处由字节裁决）；
6. `Loading.fdf` 双档语料（独立根、声明面、版本覆盖、与屏 1 绑定关系）；
7. 拆卸/释放链（`FUN_6f2ab620`/`FUN_6f2b1190`/`FUN_6f2ad1e0`/`FUN_6f2df750`）。

## 2 证据与资源依赖

| 项 | 用途 |
|---|---|
| `evidence/raw/out-20261118234802-e0287c-pseudo-singles-hrh4.json` | E-0287c：`FUN_6f2bda00` 伪码 |
| `evidence/raw/out-20261112014546-e0165-a-splash-loading-09pi.json` | E-0165a：`FUN_6f2eb0a0`/`FUN_6f2e7960`/析构/清空/reserve/行 ctor |
| `evidence/raw/out-20261209072208-e0287d-screen22-band-7x61.json` | 本班 REA job（8 调用） |
| Game.dll `e04d1716…0c3a` | 零桥字节读（PE+Capstone） |
| `war3.mpq` / `War3xLocal.mpq` 的 `UI\FrameDef\Glue\Loading.fdf` | 双档语料 |
| 既有 E-ID | E-0287/E-0165/E-0166/E-0163/E-0102/E-0177/E-0059/E-0215/E-0013/E-0124 |

## 3 验收输入与预期

- 四站对表（名串 VA→查名→字段→接收类），向量覆盖：全在场／各一缺失／零注册／尾部虚调。
- 构造/更新/释放时序表＋最小输入场景。
- 探针 `evidence/parsers/probe_e0287d_screen22_band.py` 双跑同哈希。
- 登记后 `cargo test -p war3 --test evidence_index_format --test slot55_loading_e0165`。

## 4 实现范围

仅：本任务记录、`evidence/parsers/probe_e0287d_screen22_band.py`、`evidence/jobs/job-e0287d-screen22-band.json`、`evidence/raw/out-20261209072208-e0287d-screen22-band-7x61.json`、`evidence/summaries/e0287d-screen22-band.txt`、`docs/evidence/e0287.md` 增补节、`docs/EVIDENCE.md` E-0287 行 token、`docs/TRACKS.md` 两处、`.zcode/plans/menu-parity-ledger.md` 第 148 轮节。`crates/` 零触碰。

## 5 本窗对探针的勘误（v1→v2，仅自检预期，事实零改）

原窗退出前摘要为 `PASS=114 FAIL=8`；逐项以实测字节复核后确认 8 处全为自检预期写错：

| # | 原断言 | 实测 | 处置 |
|---|---|---|---|
| ② | `movzx` 操作码 `0fb74330` | `0fb64330`（byte，非 word） | 改操作码 |
| ② | `push edi`/`mov ecx,ebx` 相对偏移 k−2/k−4 | 实际 k−1/k−3 | 修偏移 |
| ② | `push [ebp-4]` 相对偏移 k−9 | 实际 k−8 | 修偏移 |
| ③ | 伪码片段 `*(uint *)…+0xc` | `*(int *)…+0xc` | 改类型字面 |
| ⑥ | CHighlightFrame ctor 写站 0x12/0x18 | 0x14/0x1a（`c706 d4ad956f` / `c786 b4000000 bcae956f`） | 修偏移 |
| ⑦ | 子树 5 具名 | 6（root＋Highlight＋Backdrop＋三 TEXT） | 改计数语义 |
| ⑦ | Loading 13 具名 | root＋13 | 拆 root 断言 |

结论面（粗键=行玩家 id、构建成功=隐藏 ReadyHighlight、E-0177 极性、双档同构）均不受影响。

## 6 未决项（本窗新登记）

1. `FUN_6f2ddef0` 格式化行名体（旗=1 支）未逐体。
2. `+0x270==1` 语义与 `FUN_6f039860` 观察者数体级语义未钉。
3. 就绪流生产方（`+0x1d4`/`+0x1d8` 写站）与计时器 `FUN_6f7c02e0` 注册站未钉。
4. `FUN_6f2e8970` 名字解析链（`FUN_6f24a890(1)`/`6f2877b0`/`6f287680(0x104)`）未逐体。
5. `+0x25c` bit6（`&=~0x40`）语义与 `FUN_6f2e88c0`/`FUN_6f3266a0` 未逐体。
6. 载入进度值与真机会话时序（观察者行差异）＝运行期面沿留。

## 7 勘误候选（归属窗核定）

- E-0166⑤「槽55 调用恒 0」：屏 22 行初始化站 EDX＝行玩家 id（`mov edx,esi` 转发），非恒 0。
- E-0287③「`[+0x174]` vt+0xd0（显示）」：槽 52 为置隐藏位＝**隐藏** ReadyHighlight。

## 8 验证结果

- 探针：`PASS=122 FAIL=0 EXIT=0`，双跑同哈希 `7e68ff60f9daae504fe56d2a5a9cdc272f0caef3fae6f1840126cbc0ac3d0fef`（摘要 `evidence/summaries/e0287d-screen22-band.txt`）。
- `cargo test -p war3 --test evidence_index_format --test slot55_loading_e0165`：见提交信息实测读数。
- 全量未跑（多窗口令 2026-12-05）。
