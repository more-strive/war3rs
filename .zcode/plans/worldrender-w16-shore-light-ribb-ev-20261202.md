# W16-EV 世界渲染／资产纯取证窗（2026-12-02）

- 轨道：TR-RENDER（世界渲染对局水岸精灵）＋ TR-ASSET（E-0235 A2 残面收口）。
- 开工基点：HEAD=`67b59a4bd4ac060b8b9975fc830082e87bcfe0ef`（已 fetch，main）。
- 工作区他窗在途：`evidence/parsers/probe_e0317_maplist_ui_emu.py`、`evidence/summaries/e0317-maplist-ui-emu.txt`（未跟踪，不碰）。
- 目标身份：War3.exe sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`；Game.dll sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（实测同值）。
- 公共纪律：已完整读 `war3rs-window-common-prompt.md` 并照做；已读 AGENTS.md/PROJECT/EVIDENCE/TRACKS/COLLABORATION 与 INDEX-worldrender.md；`window_stage.py sentinel --fix` 报 clean；桥 `--status`=未运行/冷（队列 24，零 job、零预热、不动队列）。
- 范围：零 `crates/` 行为码、零 REA job、零 War3.exe 启动/attach；不碰菜单线台账/证据档、battle 台账、harness。探针脚本入 `evidence/parsers/`，摘要入 `evidence/summaries/`，双跑逐字节同哈希，并经 `uc_emu32.py` 真字节对拍手推公式。

## 目标与查库结论

1. **Q1 岸波 MDX 精灵呈现链**（E-0300 增补十二接续）：`FUN_6f718780`/`6f715110`/`6f713c20` 在 e0300.md 增补十二已钉规划/推进/提交锚；`6f12a3c0` 建渲染对象在 E-0147/E-0297，`6f12ef70` 动画步进在 E-0304 提交证据，`6f12f270` spawn 根矩阵在 E-0276/E-0297，`6f139190` 递归模型树渲染在 E-0277/E-0297/E-0301。空洞＝岸波 slot `+0x44/+0x48` 精灵从构造到绘制的下游链与真实职责/参数布局。
2. **Q2 CGxuLight 挂入站与槽函数**（E-0235 A2 残面）：`FUN_6f0cb500` 容器构造、vftable `0x6f95d4ac` 六槽已在 e0235.md/e0304.md 在档；`FUN_6f0cc650` 选灯全尸在档；`FUN_6f73a830` 已由 E-0300 增补十二划界为块级灯中心（非 RIBB）。空洞＝`FUN_6f0cb500` 全尸、Insert 槽函数体、CGxuLight 创建/挂入/消费契约。
3. **Q3 RIBB 真身**：e0235.md 事实㉙㉝ 在档——`6f83b730`=RIBB 分节读体、`13ef60`=0x164 步 CRibbonEmitter 数组、`13f100`=生长、`19a750`=清零 ctor、`13e9a0`=构造/更新体；`6f73a830` 已勘正为地形块级光照提交。空洞＝真实丝带发射/求值/绘制体与虚表槽、参数布局。

## 证据 ID 与资源依赖

- 证据：E-0300（增补十二）、E-0235（A2/粒子灯/挂入站）、E-0304（模型光源链）、E-0277/E-0297/E-0301（精灵/渲染走查）、E-0147（SPN 取数面）。
- 资源：`testdata/WarcraftIIIFrozenThrone/Game.dll`（真字节）；零桥 capstone（`evidence/parsers/zero_disasm_cs.py`）＋`uc_emu32.py`。
- REA 依赖：无（桥冷，零 job）。需 Ghidra 伪码/xrefs 者登记「待桥复核项（非阻塞）」。

## 未决项（开工时）

- Q1：岸波 slot `+0x44/+0x48` 到精灵构造/提交的具体调用序、矩阵/时间参数与绘制体。
- Q2：`FUN_6f0cb500` 全尸与 CPriorityQ 六槽函数（尤其 Insert）体级参数；CGxuLight 创建/挂入/消费契约。
- Q3：RIBB 绘制体三路负观察后的真实体（模型走查带无 RIBB，需换域）。
- 所有 Ghidra 伪码/xrefs 缺失项＝待桥复核（非阻塞）。

## 实现范围

- 本窗只写 `evidence/parsers/` 探针、`evidence/summaries/` 摘要、`docs/evidence/e0300.md`/`e0235.md` 增补、`docs/EVIDENCE.md`、`docs/TRACKS.md`、`.zcode/plans/worldrender-parity-ledger.md` w44⑮ 与本任务记录；零 `crates/` 改动。

## 验证结果

- 待填：探针 `--check` 双跑同哈希、`cargo test --workspace --test evidence_index_format`（预期 5/5）、目标哈希复核、提交与 push、git status 收尾复核。
