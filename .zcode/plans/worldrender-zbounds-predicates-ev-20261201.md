# W12 世界渲染纯取证窗：块 z 界／特殊格三谓词／设备态 shadow 上电初值与首模板槽／增补五老洞／BLEND 表界（2026-12-01）

## 1. 目标与边界

- **窗口身份**：W12 纯取证窗，世界渲染线（承接 W10/W11 w44⑨⑩，E-0300 增补十及消费注记九）。
- **开工基点**：`HEAD = origin/main = dfc5bccd1894fe0f71abc8085d7816072dd5ae12`（开工工作树干净；期间 B8 推送 `81e2e6dd`，M10 在工作树改 `E-0307` 相关档——与本窗零交集；共享文档提交前自最新 HEAD 构造纯本窗增量 blob）。
- **基准二进制核对**：
  - `testdata/WarcraftIIIFrozenThrone/War3.exe` sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`（核符）
  - `testdata/WarcraftIIIFrozenThrone/Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（核符）
- **通道与红线**：零桥 capstone + `uc_emu32.py` 真字节执行台（`--selftest` 10/10 PASS）；**零 `crates/` 行为码、零 REA job、零 War3.exe 启动/attach、零视觉推断**；w44⑧ 既有勘正候选 1/2 只引用不重裁。

## 2. 证据 ID 与资源/REA 依赖

- **核心证据**：`E-0300`（增补十一；承接增补五／六／八／九／十与消费注记八／九）；交叉核对 `E-0106`、`E-0022`、`E-0234`、`E-0264`、`E-0268`、`E-0290`、`E-0298`、`E-0303`、`E-0304`。
- **只读对照源码**：`crates/war3/src/render/{terrain_geoset.rs,terrain_cliff_glstate.rs,terrain_cliff_shadow.rs,terrain_cliff_fallback.rs,terrain_normal.rs,terrain_cliff_types.rs}`（已记 `terrain_geoset.rs:176-183` `ShadowProjection` 文案停在增补九，须随下个写码窗同步，本窗不动 `crates/`）。
- **REA 依赖**：无（全程零桥零 REA job）。
- **工具依赖**：`evidence/parsers/uc_emu32.py`、`evidence/parsers/e0300-w44e-zero.py`、`evidence/parsers/zero_disasm_func.py`。

## 3. 取证结论（全部经 `uc_emu32` 真字节对拍）

- **Q1（块 `+0x40/+0x44` z 界与 `+0x48` 包围球半径）**：
  - **可落码**：唯一写方 `FUN_6f71f370(block)`（调用站恰 2 处：`FUN_6f717820@0x6f7178b3`、`FUN_6f741770@0x6f7417b3`；0x94 块 ctor `FUN_6f70db60` 不写）；初值 `+inf/-inf`，闭区间 5×5 角累加 `FUN_6f727a80(rec,7)` 与 `FUN_6f72e430(rec,0,0.0f)` 水面高，计算包围球半径 `[+0x48]` 并扩大 `[host+0xd4/+0xd8]`；消费者 `FUN_6f726430`(AABB)／`FUN_6f726500`(球)。6 组验收向量逐位对拍 0 不符。
  - **仍阻塞**：无（附加形变层 `host+0x790` 沿既有声明口径）。
- **Q2（特殊格三谓词体逐式闭合）**：
  - **可落码**：`FUN_6f72d060` 全部四路与三支（`6f72e020`、`6f732f20`［匹配 `0x6fa58408` 16×0x18B 表 `+0` 或 `+4`］、`6f72cf30`［与 `terrain_geoset::cell_is_water` 公式逐位相同，语义实为 4 角悬崖层差格非水格］）及完整子链（`6f726e80/6f72d1d0/6f727010/6f727b70/6f726e20/6f733040`）静态全闭；6 定点支＋625 随机格对拍 0 不符；**发现勘误候选 W12-2**：`terrain_normal.rs:258` `corner_is_high`（`FUN_6f72d1d0`）仅查每邻格左上 1 角，真字节查每邻格全部 4 角（定点反例 `(1,1)` 1 vs 0，625 格中 134 格分歧）。
  - **仍阻塞**：仅 `rec+0xc bit3` 运行期置位方（`NoGroundGateWriter` 沿留）。
- **Q3（设备态 shadow 上电初值 ＋ `entity+0x2d0`/首模板槽链）**：
  - **可落码**：① `FUN_6f0e8630`→`6f0e3ee0`→`6f0e4520×2`→`6f0e44a0×2` 真字节上电实测 **`base=0x7f, record=[0]*6, shadow_base=0x7f, shadow_record=[0]*6, dirty_520=0, depth_mask_574=1`**（裁定 W11 `DeviceState::fresh()` 的 `shadow_base=0` 与原版不符；`FUN_6f0ea500` 重放 `(0x7f,0)` 进 GL 并置 `520=1`；`bit5` 差量门传 `0,0`；五步 `FUN_6f0eaa60` 对拍 0 不符）。② `CUnit+0x2d0`=UberSplat 句柄（非 shadowIndex；`FUN_6f65a0f0` 赋句柄），首模板槽经 `6f713ca0→6f7290b0(push 4)→FUN_6f713250` 建并写 `rec[+0x2c]`，克隆经 `CGhostImage::vt[24]` `FUN_6f6bd110`→`6f721fd0`→`6f721e40`；0xa0 六类归属闭合（`class 0`=影、`class 4`=UberSplat）。
  - **仍阻塞**：运行期各实例创建与克隆时序实值（J6 他机）。
- **Q4（增补五老洞攻坚）**：
  - **可落码**：① `BindBlockB08` 完全闭合（可销案）——thunk `0x6f017a50`（`.CRT$XCU@0x6f95082c`）真目标=`FUN_6f0e44a0`（42B 清 24B），**勘误增补五/六一字笔误 `0x6f0c44a0`**（全镜像零引用），与 `DAT_6fb6a4f4` 零关联；② `LayerTableLoad` 完全闭合（可销案）——`FUN_6f76e960→6f72f180→6f743bf0→6f72ee70→FUN_6f72b160→6f73bc40(ctx+0x308)→6f735030(写 ctx+0x310)→FUN_6f743420` 读 `TerrainArt\Water.slk`（49 列），`+0x154=FUN_6f6c6130(alphaMode)`、`+0x158=(lighting!=0)?8:9`；`ctx+0x964/968/96c` 写方与 `FUN_6f714040→0x6f743b20→6f737960` 派发链闭；**勘误候选 W12-5**：`FUN_6f6c8d20` 4CC→dword 为 little-endian。
  - **仍阻塞**：`LayerRingBand` 水体每块网格几何与动画填充体（`FUN_6f718a70/6f71a0f0/6f72f790/6f72f6e0/6f73a830`）按需转录。
- **Q5（`BLEND_DST[6]=0x2601`／`[7]=0x800` 表界）**：
  - **可落码**：GL `BLEND_SRC/BLEND_DST/ALPHAREF` 与 D3D 双表均为 **6 项**（`mode 0..=5`）；`0x6fb66c60`=`FOG_MODE {GL_LINEAR 0x2601, GL_EXP 0x800, GL_EXP2 0x801}`、`0x6fb66630=0x20` 独立全局色深，mode 6/7 属越界读相邻数据，无混合语义。
  - **仍阻塞**：无。

## 4. 未决项（移交下窗）

1. 运行期 J6（他机配方，零执行）：投影/回退 framebuffer 像素、sampled shadow texel、`0xa0` 槽实际注册时序。
2. 水体每块网格几何与动画填充体（`FUN_6f718a70/6f71a0f0/6f72f790/6f72f6e0/6f73a830`）按需转录。
3. 增补九待桥 43 体 Ghidra 复采（桥热后另窗补）。
4. 下个写码窗须同步 `terrain_geoset.rs`：`GEOSET_UNSUPPORTED` 11→9（销 `BindBlockB08`/`LayerTableLoad`；改述 `ShadowProjection`［L176–183 仍停在增补九］与 `LayerRingBand`），并落增补十一 F 节 1–4 契约与勘正。

## 5. 产物与共享文档范围

- 新增：`evidence/parsers/e0300-w12-zbounds-predicates.py`（`1034ba6b…6ff1`）、`evidence/parsers/e0300-w12-models.py`（`634e933d…4e57`）、`evidence/parsers/e0300-w12-emu-parts.py`（`2f84aec1…d8c8`）、`evidence/summaries/e0300-w12-zbounds-predicates.txt`（`56df3e65…6e5d`）、`.zcode/plans/worldrender-zbounds-predicates-ev-20261201.md`
- 变更：`docs/evidence/e0300.md`（追加认领＋增补十一，保持纯 CRLF）、`docs/EVIDENCE.md`（仅改 E-0300 行增补列，HEAD 增量 blob，纯 LF）、`.zcode/plans/worldrender-parity-ledger.md`（追加 w44 第⑪轮，纯 LF）、`docs/TRACKS.md`（仅改台账末节索引世界渲染行＋TR-RENDER 待取证②/前沿②，HEAD 增量 blob，纯 LF）
- 零 `crates/` 改动。

## 6. 验证结果（聚焦口径，零行为码不跑全量）

- `uc_emu32.py --selftest`：10/10 PASS。
- `python -I -X utf8 evidence/parsers/e0300-w12-zbounds-predicates.py --write` / `--check` 与双跑 stdout 逐字节全同：**PASS=42 / FAIL=0**，sha256 `56df3e65c7254debdbb83ecf5f69fcd5efd3b1e34c160af7b6ec9f7e1c4e6e5d`；增补十一 163 处 `0x6f……` 地址零遗漏全钉。
- `cargo test --workspace --test evidence_index_format`：**5 passed / 0 failed / 0 ignored**（退出码 0，0.01s）。
- 零行为代码改动，未跑全量 `./war3rs.ps1 test`／`build`（按取证窗聚焦验证口径）。
