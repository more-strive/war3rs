# 世界渲染线 w44 第㊳轮｜SPLAT-HEIGHT-EV 纯取证（2026-12-09）

## 目标

给后续「贴花宿主」写码窗交付两项可执行输入契约，零产品代码改动：

1. **角高合同**：`FUN_6f727a80(rec,7)` 的完整角高来源、数值次序与缺席语义（基面 + mask&1/&2/&4 三路），
   并把 `DAT_6fbede6c` 的三态（盘面未初始化 / 取址口径错位 / CRT 初始化后）一次裁定。
2. **世界帧定步门**：`CWorldFrameWar3::Update`（`FUN_6f368480`）里 `[wf+0x38c]` 门与两站 `FUN_6f770670`
   的每站门、dt 输入、站序、视域重装时机，以及门的置位/清零来源（含虚表归属）。

## 证据入口与依赖

- 在档入口：E-0300 增补十六 A–F 节、`evidence/parsers/probe_worldrender_splat_host_ev.py`、
  `evidence/summaries/e0300-splat-host-ev-static.txt`（67/67，`b1b8ca3e…1a86`）。
- 同源：E-0249 事实 D/E、E-0298 六期 T / 七期 V、E-0300 增补八 F 节 / 增补十一 / 增补十二。
- 本窗新增入库件：`evidence/parsers/probe_e0300_splat_height_ev.py`（38 项断言）＋
  `evidence/summaries/e0300-splat-height-ev.txt`（7,607 B，`a47a0bc7…2d48`，双跑同哈希）。
- 目标身份：`Game.dll` `e04d1716…0c3a`、`War3.exe` `487622df…e0f2`（开工即核）。
- 零 REA job（共享桥冷）、零 `War3.exe` 启动/attach、零运行期探针、零视觉判读、零 `crates/` 改动。

## 验收输入与预期

| 向量 | 输入 | 预期 |
|---|---|---|
| 高度常数三态 | `.data` 段几何 + `.CRT$XCU` thunk | 未初始化=0；错位取址=0x39873954（`.reloc` 字节）；thunk 后=0xc3800000 |
| mask&0 | 合成地形 h14=8192、byte10=0 | 0.0（基面） |
| mask&1 | byte10 低半字节 1/9/15 | +128/+1152/+1920（未初始化域）；+(-256) 偏移只在运行期域 |
| mask&2 | rec[0xc] bit1=0 | 不进角型链 |
| mask&4 | 容器 NULL / `[+0x1c]=0` / 计数 0 / 1 活跃层 / 层界外 | 0/0/0/+1.0/0 |
| 真档 | DotA 16641 角 | 逐角 `z == h14×0.25−2048` 零反例 |
| 真命 | DotA `tile[11314]` | 基面 81.25、mask1 977.25（运行期）、mask7 同值 |
| 帧门 | `0x6f3687f8` 起的站序 | 门读→视域重装→站1(5.0f)→门清→视域重装→站2(`[wf+0x238]`) |

## 实现范围

仅证据与文档：详情档 `docs/evidence/e0300.md` 增补十七、索引短引用、TRACKS 前沿行与
`worldrender-parity-ledger.md` 第㊳轮；解析件与摘要入 `evidence/`。不改 `crates/`。

## 未决项（交写码窗）

1. 非空层容器 `[ctx+0x790]` 的 `+4/+8`（0x78 步长层条目）**生产方静态未定**——`6f725ca0` 只证惰建与
   ctor 字段，条目由 `6f712c50/6f712cb0/6f71d390/6f73df20` 等 API 族写入；基线四图是否需要运行期读
   `[container+4]`/`[+0x1c]` 才能判空，本窗只证「空集形态恒 0」与「空容器门恒假」。
2. `6f725e80` 点位分类体的完整数据依赖（`+0x100/+0x104` 块表、`+0x21e0`）未转录；本窗用「分类=0 才继续」
   的门与合成地形实测覆盖，未做全图分类普查。
3. 置位站甲 `0x6f392270` 全镜像零引用（零 E8/E9、零 dword）⇒ out-of-line 副本未接线；不得当作第三来源。
4. `[wf+0x38c]` 的运行期触发相位（CReplayPanel 何种 UI 动作走到 vt 槽 3）只到分派体层，未到消息码层。
5. 真档角记录仍是 `FUN_6f733490` 打包模型（增补十六 D 表）产出的 28B 记录，不是原版装载器直出；
   位域与高度链已由执行台在 16641 角上对合，但「记录字节 = 装载器字节」这一层未执行验证。

## 验证

- `python -I evidence/parsers/probe_e0300_splat_height_ev.py testdata/WarcraftIIIFrozenThrone/Game.dll`
  → **38/38 PASS**；`--write` 与 `--check` 逐字节同，双跑 stdout sha256 同 `a47a0bc7…2d48`。
- `cargo test -p war3 --test evidence_index_format --test render_splat_w_e0300` 实跑：
  `evidence_index_format` **5 passed; 0 failed**（0.05s）、`render_splat_w_e0300` **21 passed; 0 failed**（0.00s），
  合计 **26/26**，EXIT=0。
- 全量未跑（多窗口令 2026-12-05）。

## 交付物

| 件 | 状态 |
|---|---|
| `evidence/parsers/probe_e0300_splat_height_ev.py` | 新增，38 项断言五部分（A 高度常数／B mask 三路／C 真档／D 帧门／E 原语面） |
| `evidence/summaries/e0300-splat-height-ev.txt` | 新增，7,607 B（`a47a0bc7…2d48`） |
| `docs/evidence/e0300.md` | 追加「增补十七（SPLAT-HEIGHT-EV）」A–G 全节（2966→3115 行） |
| `docs/EVIDENCE.md` | E-0300 索引行：开发列＋`w44㊳ SPLAT-HEIGHT-EV：增补十七纯取证（零码）`、增补列＋短指针；条数 335 不变 |
| `docs/TRACKS.md` | 第 54 行台账轮次 → 第㊳轮；第 142 行 TR-RENDER 前沿 → 下一刀＝bin 两组合点接线 |
| `.zcode/plans/worldrender-parity-ledger.md` | 追加「w44 第㊳轮」节（1412→1425 行） |

## 两处对增补十六的修正（本窗产物）

1. **`DAT_6fbede6c` 的 `+2.5791919e-4` 作废**：增补十六 §D 表首行按「文件偏移 = `raw+delta`」取值，
   该偏移实际落在 `.reloc` 原始数据（字节 `0x39873954`）；正确形态是 `.data` 未初始化区、装载清 0，
   运行期值由 `.CRT$XCU` thunk `FUN_6f017bb0` 写成 `−256.0`（`0xc3800000`）。
2. **「门清在门内」措辞修正**：`0x6f36884c` 位于 `je` 目标 `0x6f36883c` 之后，门关时同样执行；
   其前置条件是 `[wf+0x330] != 0`，与 `[wf+0x38c]` 无关。第一站的 `je` 一次跳过「视域重装＋站1」整段，
   第二站及其前的视域重装**无条件**。
