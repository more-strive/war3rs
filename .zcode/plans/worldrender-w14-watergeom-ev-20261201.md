# W14 纯取证任务记录：水体几何生成／绘制提交全链／岸波帧动画（E-0300 增补十二／w44⑬）

- **日期**：2026-12-01
- **窗口**：W14（纯取证，世界渲染线）
- **开工基点**：`HEAD = origin/main = 998d0f819becbae79b2b8ec61ebbbd3c9c76b535`（工作树 clean）
- **目标二进制**：`testdata/WarcraftIIIFrozenThrone/Game.dll`（sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`）
- **红线**：零 `crates/` 行为码、零 REA job、零 War3.exe 启动/attach；不碰 `e0235.md`。

## 目标与四问

承接 W12/W13（w44⑪⑫，`GEOSET_UNSUPPORTED` 已收窄至 9 项，水层表 `Water.slk` 装载与 `+0x154/+0x158` 态式已落码），用零桥 capstone + `uc_emu32` 真字节执行台，静态闭合 `LayerRingBand` 剩余核心未决面：

- **Q1**：水体绘制主链逐体转录（`0x6f743b20` → `FUN_6f737960` 及可见提交体 `FUN_6f714040`：懒建/脏重建门、纹理绑定 `+0x140/+0x144` `numTex` 动画帧索引计算与 `FUN_6f704950(tex, +0x158, +0x154)` 参数、顶点格式与 `draw_indexed` 图元提交全序）。
- **Q2**：水体每块网格几何与顶点属性生成（核实 `FUN_6f718a70`/`6f71a0f0`/`6f72f790`/`6f72f6e0` 真实分工，逐指令转录顶点/索引/法线/UV/顶点色深浅水插值，在 `uc_emu32` 用合成块跑通真字节对拍向量）。
- **Q3**：岸波开关与帧动画推进（追查 `ctx+0x964/968/96c` 真实消费点与水体帧时间步进 `texRate`/`texOffset`；明确 `FUN_6f73a830` 归属水体/岸波域还是 RIBB 域）。
- **Q4**：注册表瘦身评估（`LayerRingBand` 可落码契约与销案/再收窄判定；复查增补五剩余 3 个静态小洞 `TileVariantFlagSource` `+0x18/+0x20` 命名、`ConvPath` `FUN_6f705120 ECX=3`、`InlineEntryBand` `FUN_6f73ee20` 是否有可顺手零桥闭合项）。

## 证据 ID 与资源/REA 依赖

- 既有证据：`docs/evidence/e0300.md`（增补十一 D/F/H 节、消费注记十）、`evidence/summaries/e0300-w12-zbounds-predicates.txt`。
- 通道：零桥 capstone（`evidence/parsers/zero_disasm_func.py`）+ `evidence/parsers/uc_emu32.py` 真字节执行台；不投 REA job。

## 实现范围

- 纯取证：零 `crates/` 改动；新探针入 `evidence/parsers/`、摘要入 `evidence/summaries/`（双跑同哈希、自检全绿）。
- 账目：`docs/evidence/e0300.md` 文末追加认领块与增补十二；`docs/EVIDENCE.md` 仅改 E-0300 行增补列；`.zcode/plans/worldrender-parity-ledger.md` 追加 w44 第⑬轮；`docs/TRACKS.md` 仅动 TR-RENDER 与台账末节索引世界渲染行。

## 实证结果与验证

- **产物**：
  - `evidence/parsers/e0300-w14-watergeom-probe.py`（零桥 + `uc_emu32` 真字节执行台）
  - `evidence/summaries/e0300-w14-watergeom-probe.txt`（`--write`/`--check` 双跑同哈希 `858038e7012aa89ea36b60c64a2cbe54bd26132899fc7f793819b2ed0503902f`，**PASS=12 / FAIL=0**）
- **四问结论**（详 `docs/evidence/e0300.md` 增补十二 A–D）：
  - **Q1**：脏重建门 `FUN_6f721a50`（`0x8000`/`bit1`/`bit6`）＋提交入口 `FUN_6f714040`（`0x6f743b20` 优先级 `-100`，尾调 `6f713c20`）＋绘制体 `FUN_6f737960`（`6f727fa0`/`6f72f790`/`6f72f6e0`/`6f73a830`/`6f0e38e0(0)`/`6f0e38d0(3)`/`6f0e35b0` 常量法线 `(0,0,1)`/`6f704950(tex,+0x158,+0x154)`/`6f705090(mode=3)`）全链闭合可落码。
  - **Q2**：`FUN_6f71a0f0`/`6f718a70`/`6f72b270`/`6f71ef30`/`6f742f80` 完整水体几何（`4N` 位置/UV/色 + `6N` u16 索引）与 256 项深浅水 LUT 闭合可落码；合成 4×4 块实跑 8 格 32 顶点 48 索引真字节对拍 0 不符（`geom_sha256=c483824d8a4e5e04`、`lut_sha256=cca9750b072c19fd`）。
  - **Q3**：`ctx+0x964/968/96c` 真实消费点=`FUN_6f721d60`（8 组合 0 不符）与 `FUN_6f718780`（悬崖/缓坡门 + 16 项岸波表 `0x6fa59450`）；帧动画推进=`FUN_6f715270`（Z 振荡、U/V 往复/环绕、`numTex/texRate/texOffset` 帧索引，两组 5 步 0 不符）→`6f715110`；`FUN_6f73a830` 明确划界为地形/水体块级光源中心提交（`6f726500→6f0cc650(8,center)`），**非 RIBB 域**。
  - **Q4**：`LayerRingBand` 水体主体几何与提交已可落码销案（注册表 9→8）；`ConvPath`/`InlineEntryBand`/`TileVariantFlagSource` 维持沿留。
- **未决项**：岸波精灵渲染体（`6f12a3c0/6f12ef70/6f12f270/6f139190`，MDX 精灵子系统）；附加形变层 `ctx+0x73c`；运行期 J6（他机）；待桥 43 体。
- **验证（聚焦口径，零行为码不跑全量）**：
  - `python -I -X utf8 evidence/parsers/e0300-w14-watergeom-probe.py --check`：PASS=12 / FAIL=0，sha256 `858038e7012aa89ea36b60c64a2cbe54bd26132899fc7f793819b2ed0503902f`。
  - `cargo test --workspace --test evidence_index_format`：**5 passed / 0 failed / 0 ignored**（EXIT=0）。
