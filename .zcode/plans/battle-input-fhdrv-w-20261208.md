> **2026-12-09 收编注记**：本窗任务未在本机执行完毕；其全部落码范围已由远程收割入库——C-EV2-2..C-EV2-5＝`INPUT-W5`（对局台账 R196，`ced392e1`/`ff98e8b8`，套件 `battle_input_fhdrv_e0313.rs`）；C-EV2-1 划界登记（选圈贴地每帧同步＝世界渲染/选圈窗域）同在案。本档为本地留底历史任务书，不再执行。
# 对局线 INPUT-FHDRV-W（E-0313 增补 INPUT-FHDRV-EV2 落码契约 C-EV2-1..C-EV2-5 消费窗）

- **日期**：2026-12-08
- **开工 HEAD**：`9813d88d42fdc4d5b0d7a43249c0ff4700f790d0`（对局台账末节 R195＝INPUT-FHDRV-EV2）
- **台账号位**：预认领 **R196**（提交前重读 HEAD 复核，按先落保号/后到让号规则）
- **二进制核对**：
  - `testdata/WarcraftIIIFrozenThrone/War3.exe` sha256 = `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`（一致）
  - `testdata/WarcraftIIIFrozenThrone/Game.dll` sha256 = `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（一致）
- **窗口性质**：纯消费写码窗（零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉/OCR 推断、零新 E-ID）

## 目标

消费 `docs/evidence/e0313.md`「增补（INPUT-FHDRV-EV2，R195，提交 `9813d88d`）」交付的全部 5 项落码契约 **C-EV2-1..C-EV2-5**：
1. **C-EV2-1（选圈贴地每帧同步边界）**：`CWorldFrameWar3::slot11`（`FUN_6f368480` → `FUN_6f368e90` 五路 4CC 分拣 `'+w3d'`/`'+w3u'`/`'item'`/`'+EIP'`/`'+wgh'`＋待刷数组遍历→三实体同步体→`slot104`），与 `slot10` 输入拾取隔离；`CUnit::slot104` 三圈槽 `[+0x44/+0x278/+0x48]`，`CSelectable/CItem/CDestructable::slot104` 双圈槽 `[+0x44/+0x48]`。
2. **C-EV2-2（`FUN_6f36ec40` 三分支拾取与三路实体分流）**：按 `SpriteHit(1) / TerrainHit(2) / NoHit(0)` 命名落码，携带 `[wf+0x1c4]` 静默清旧门与三路实体分流（`'+wgh'`→`0x1a0067`、`'+trk'`→`0x1a006a`→`CTrackable::OnTrack` (`FUN_6f210b30`)→入场门＋订阅门→`0x80208` `EVENT_GAME_TRACKABLE_TRACK`、其余→`0x1a0066`），先离场（`+0x34=0`）后入场（`+0x34=1`）。
3. **C-EV2-3（模式激活/退栈对称注册注销）**：`CSelectMode` (`slot9=0x6f372590` / `slot10=0x6f373400`)、`CTargetMode`（`slot9` 兼置 `[wf+0x1c4]=1`）、`CBuildMode` 激活/退栈对称注册注销 `0x1a0066`/`0x1a0067`；`CSelectMode::slot9` 激活尾部经 `FUN_6f36f210` 按缓存坐标重跑拾取；`FUN_6f36c240` 清旧 hover 并发离场 `0x1a0066`。
4. **C-EV2-4（`FUN_6f0996e0` 局部变换对象与 `slot46`/`slot48` 覆写面）**：局部变换对象按 `CMouseEvent`（初值 `ui_x=ui_y=0.5f` `0x3f000000`）建模；`slot48` 仅 `CScrollFrame` 覆写返回 `[+0x168/+0x16c]` 滚动偏移，余 156 类空桩；`slot46` 仅 `CLayer` 恒返 0，余 156 类等价 `CFrame::slot46` (`FUN_6f0a20f0`)。
5. **C-EV2-5（`0x6fb66308` 静态 `CMouseEvent` 镜像域与 OS→UI 缩放核）**：52 B 13 dword 静态 `CMouseEvent`（初值 `vtable=0x6f956574`, `event_id=-1`, `ui_x=ui_y=0.5f`）；仅 `ca` 移动臂（`FUN_6f09bc10`）整拷 `+0x04..+0x30` 12 dword（`c8/c9/cb/cc/cd` 不写），`FUN_6f09be30` 帧尾传 `&0x6fb66308` 驱动 `FUN_6f0996e0`；OS→UI 坐标缩放核 `FUN_6f78a2d0` 固定乘 `(0.8f, 0.6f)`。

## 证据 ID 与依赖

- **主证据**：`E-0313`（`docs/evidence/e0313.md`「增补（INPUT-FHDRV-EV2）」节，R195，`9813d88d`）
- **摘要与探针**：`evidence/summaries/e0313j-fhdrv-ev2-static.txt`（95/95 PASS，19,203 B，sha256 `c992dfde…0804`）、`evidence/parsers/probe_e0313j_fhdrv_ev2_static.py`
- **关联引用**：E-0313 全节（EV2/EV3/EV4）、E-0324（`CTrackable` `'+trk'` 与 `0x80208`）
- **REA 依赖**：无（纯消费写码窗，零 REA job）

## 未决项（沿留，不猜不冒充）

1. `CSelectMode`/`CTargetMode`/`CBuildMode` 六枚 `0x1a0066`/`0x1a0067` 消费体（`0x6f3775c0`/`0x6f375a60`/`0x6f3a5e40`/`0x6f3a1620`/`0x6f3c3210`/`0x6f3c2e80`）内部高亮/提示行为未逐句——本窗仅落注册/注销/派发槽路由与事件投递，消费体回调留显式接口。
2. `FUN_6f368e90` 另三路待刷数组（`[wf+0x5d4/+0x5e4/+0x5f4]`）与 `CUnit::slot104` 尾段 `FUN_6f336c30`→`FUN_6f76f4e0` 归世界渲染/选圈窗——本窗仅落五路 4CC 分拣与三实体 `slot104` 槽位契约。
3. `CMouseEvent` `+0x10/+0x1c/+0x20/+0x2c/+0x30` 五枚透传字段上游 Win32 WndProc 填充语义归窗口输入窗——本窗按原始 u32 透传字段保留。

## 实现范围

- `crates/war3/src/world_entry/input_fhdrv.rs`（新建子模块，承载 C-EV2-1..C-EV2-5）
- `crates/war3/src/world_entry.rs`（导出 `pub mod input_fhdrv;`）
- `crates/war3/tests/world_entry_fxhost_e0231_e0313.rs`（追加 C-EV2-1..C-EV2-5 契约与摘要钉值测试）
- `docs/evidence/e0313.md`（认领块＋消费注记直列追加）
- 共享三文档（`docs/EVIDENCE.md`、`docs/TRACKS.md`、`.zcode/plans/battle-parity-ledger.md`）BLOBFILE 提交

## 验证结果

- 待运行（聚焦口径：定向套件 `world_entry_fxhost_e0231_e0313`＋`evidence_index_format`＋`cargo check -p war3 --all-targets`＋`rustfmt --edition 2021` 触及件；全量未跑（多窗口令 2026-12-05））。
