# 任务记录：对局线 INPUT-FHDRV-EV2（R188 沿留五件清账纯取证窗）

- **日期**：2026-12-08
- **轨道**：对局线（`docs/TRACKS.md` TR-BATTLE；开工 HEAD=`243df282eeed7083877d9d394ae2c905494b75b2` 台账末节 R191=TIMER-EV4，初预认 R192；班中 Q8B-W4 R192 / HUD-EV9 R193 / BLIGHT-EV6 R194 先落至 `76130f5b`，按先落保号/后到让号顺延实取 **R195**；前序提交 `f2d0c8ea` INPUT-FHDRV-EV 在 main 可见）
- **性质**：纯取证窗（零 `crates/` 触碰、零行为代码、零 War3.exe 启动/attach、零运行期探针、零视觉判读/OCR）

## 目标

把 `docs/evidence/e0313.md`「增补（FHDRV-EV4，R188）」§G 沿留五件取证定谳，交付落码契约给后续纯消费写码窗：
1. ①接口表读取方（slot96/104 逐帧驱动体——选圈/世界渲染归属窗边界定谳）；
2. ②`FUN_6f372590` 读取方与 hover 事件序、ctor D（`FUN_6f210b30`）体级、泛用 ctor `0x6f35edb0` 唯一站宿主；
3. ③vt `0x6f956574` 类身份与 slot46/48 深；
4. ④`0x6fb66308` 镜像域全字段；
5. ⑤`FUN_6f36ec40` `result==1/2/else` 业务名（dump 转录级）。

## 证据 ID 与产出清单

- **主归属证据 ID**：`E-0313`（`docs/evidence/e0313.md` 增补（INPUT-FHDRV-EV2）节）
- **查库复用 ID**：`E-0313`（EV2/EV3/EV4＋消费注记八/九/十）、`E-0335`（INPUT-EV/EV2/EV3）、`E-0333`（HUD-EV7/EV8 与 spool `out-20261208015015-decomp-p3t0.json`）、`E-0324`（`CTrackable` 4CC `'+trk'` 与 `0x80208`）、`E-0262`/`E-0260` dump、`E-0264`、`E-0250`、`E-0309`、`E-0336`、`E-0244`、`E-0059`、`E-0295`、`E-0216`
- **本窗正式产出**：
  - `evidence/parsers/probe_e0313j_fhdrv_ev2_static.py`（sha256 `c7f6ffc0abe04cec2e878c415f7947d5df4f7e84154deb654c5d23fb9e0e0568`）
  - `evidence/summaries/e0313j-fhdrv-ev2-static.txt`（19,203 B，**95/95 PASS**，双跑同 sha256 `c992dfde4b417db87e1254ad4800ec96f59f1c5b870716c16e8ddd8dbc070804`，`--check` 逐字节一致）
  - `docs/evidence/e0313.md`（认领块更新＋增补（INPUT-FHDRV-EV2）节 A–I，含落码契约 C-EV2-1..C-EV2-5 与 5 项勘误候选/翻案）
  - 共享三文档（`docs/EVIDENCE.md`、`docs/TRACKS.md`、`.zcode/plans/battle-parity-ledger.md`）：BLOBFILE 自提交时 HEAD 字节构造
  - 本任务记录 `.zcode/plans/battle-input-fhdrv-ev2-20261208.md`
- **探索中间脚本**（不入仓，收尾前清理）：`.local/input-fhdrv-ev2-20261208/`

## 目标二进制与 REA 依赖

- `testdata/WarcraftIIIFrozenThrone/War3.exe`：sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`（核对吻合）
- `testdata/WarcraftIIIFrozenThrone/Game.dll`：sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（开工与探针双核吻合）
- REA 桥状态：开工 `node D:/tools/rea-snapshots/rea-job.mjs --status` 报驱动未运行、Ghidra 桥冷（队列 9）。已报用户，未预热、未动队列，全程走零桥 Capstone＋在库伪码对拍通道。

## 实现范围（纯取证定谳摘要与落码契约）

- **① slot96/104 逐帧驱动体与归属边界（C-EV2-1）**：三表为 `CSelectable` (`0x6fa4a118`)/`CItem` (`0x6fa4a2ec`，勘正表尾邻接串 `"ItemShadowFile"`)/`CDestructable` (`0x6fa4ffbc`) 主 vtable，`CUnit` (`0x6fa4a704`) 覆写 `slot96=0x6f67a920`/`slot104=0x6f680050`。`slot104 (+0x1a0)` 全 `.text` 10 站分拣：3 站 `slot96` 自调、3 站每帧同步（`FUN_6f370920` Unit/`FUN_6f36f950` Destr/`FUN_6f370160` Item）全部汇入 `FUN_6f368e90`（五路 4CC 分拣 `'+w3d'`/`'+w3u'`/`'item'`/`'+EIP'`/`'+wgh'`），其全镜像唯一 E8 调用站=`0x6f36884c` ∈ **`CWorldFrameWar3::slot11` (`FUN_6f368480`)**，定谳归世界渲染/选圈窗而非 `slot10` 输入域；余 4 站为 D3D8 COM（3 站）与 `CAbility`（1 站）。`slot96 (+0x180)` 41 站＝39 站 10 参 `SetPosition`＋2 站异类。
- **② `FUN_6f372590`／hover 事件序／`FUN_6f210b30`／`0x6f35edb0`（C-EV2-3）**：`FUN_6f372590` = `CSelectMode::slot9`（激活回调，对称 `slot10=0x6f373400` 注销）；四事件 RTTI 闭合（`0x1a0065`=`CGhostSpriteClickEvent`、`0x1a0066`=`CSpriteTrackEvent`、`0x1a0067`=`CGhostSpriteTrackEvent`、`0x1a006a`=`CTrackableTrackEvent`）；三模式 `slot3` 跳表闭合；**勘正 `FUN_6f210b30` 非“事件 ctor D”**，实为 `CTrackable::OnTrack` 转发器（入场门→`0x80208` `EVENT_GAME_TRACKABLE_TRACK`→`slot4 fire`）；`0x6f35edb0` 唯一 E8 站=`0x6f367f6e` ∈ `CWorldFrameWar3::slot14`。
- **③ `vt 0x6f956574` 与 `slot46`/`slot48`（C-EV2-4）**：`0x6f956574` = `CMouseEvent`（2 槽，勘正 R188 `0x3f000000`=`0.5f` 非 `1.0f`）；`FUN_6f097310` 清零 48B、`FUN_6f097f10`=`CMouseEvent::operator=`；157 张 CFrame 族 vtable 中 `slot46` 恰 4 种（`0x6f0a20f0` 154 张＋`CLayer` 空桩＋2 尾跳基体），`slot48` 恰 2 种（空桩 156 张＋唯一实装 `CScrollFrame::slot48` `0x6f0a3d00` 读 `[+0x168/+0x16c]` 滚动偏移）。
- **④ `0x6fb66308` 镜像域全字段（C-EV2-5）**：52 B（13 dword）静态 `CMouseEvent`，CRT atexit `0x6f943b00`；唯一写方=`FUN_6f09bc10`（`ca` 移动臂整拷 `+0x04..+0x30`，`c8/c9/cb/cc/cd` 零写）；唯一传址=`FUN_6f09be30` `@0x6f09bf36`；经 `FUN_6f058560`＋`FUN_6f78a2d0` (`0.8f`/`0.6f`) 对拍全字段。
- **⑤ `FUN_6f36ec40` `result==1/2/else` 业务名（C-EV2-2，重磅翻案）**：`FUN_6f3655d0` 尾段字节钉定值域严格 `{0,1,2}`（无 `3`，附 E-0333 HUD-EV7 勘误候选）；`result==1`=`SpriteHit`（3D 世界实体命中）、`result==2`=`TerrainHit`（3D 地形命中）、`else/0`=`NoHit`（推翻 E-0335/R188「命令卡按钮/世界拖选」旧标签）；`[ebp+8]/[ebp+0xc]` 为编译器栈槽复用存 `FUN_6f1fdaa0(''+wgh'')`/`FUN_6f1d5020(''+trk'')` 动态类型转换（推翻 R188「u/v 零哨兵」），三路分流 `0x1a0067`/`0x1a006a→0x80208`/`0x1a0066`。

## 未决项（残沿）

1. `CSelectMode`/`CTargetMode`/`CBuildMode` 六枚 `0x1a0066`/`0x1a0067` 消费体内部逐句行为。
2. `FUN_6f368e90` 另三路待刷数组（`[wf+0x5d4/+0x5e4/+0x5f4]`）与 `CUnit::slot104` 尾段 `FUN_6f336c30`→`FUN_6f76f4e0` 语义（世界渲染/选圈窗）。
3. `CMouseEvent` `+0x10/+0x1c/+0x20/+0x2c/+0x30` 五枚透传字段上游 Win32 WndProc 填充语义（窗口输入窗）。

## 验证结果

- `python -I evidence/parsers/probe_e0313j_fhdrv_ev2_static.py --write`（双跑）：两次均 `95/95 PASS`，摘要 `evidence/summaries/e0313j-fhdrv-ev2-static.txt` 19,203 B，同 sha256 `c992dfde4b417db87e1254ad4800ec96f59f1c5b870716c16e8ddd8dbc070804`。
- `python -I evidence/parsers/probe_e0313j_fhdrv_ev2_static.py --check`：`MATCH`（逐字节一致，95/95）。
- `evidence_index_format` 回归验证：主目录 `cargo test --workspace --test evidence_index_format` 因他窗在途 `crates/war3/src/menuflow/runtime.rs` 暂未编译（不代修），沿 R189 先例以 `rustc --edition 2021 --test crates/war3/tests/evidence_index_format.rs` 单编对本窗构造的 `docs/EVIDENCE.md` BLOBFILE 实跑：**5 passed; 0 failed; 0 ignored（EXIT=0，0.13s）**，实跑后立即恢复工作树。
- 全量门未跑（纯取证窗零 `crates/` 触碰；多窗口令 2026-12-05）。
