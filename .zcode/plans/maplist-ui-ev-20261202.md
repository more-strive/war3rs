# S3 取证窗任务记录：Skirmish MapListBox 行渲染·点击导航·MapInfoPane 全链（E-0317）

- **日期**：2026-12-02
- **目标**：补齐 M18 写码消费刀（Skirmish 列表行呈现＋点击选图/目录导航＋MapInfoPane 联动）所需全部静态与真字节证据，不写行为代码。
- **证据 ID**：新登记 `E-0317`（`docs/evidence/e0317.md`）；查库引用 `E-0169⑦`、`E-0277④`、`E-0123⑤`、`E-0243`、`E-0316`。
- **资源 / REA 依赖**：
  - `War3.exe` sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`
  - `Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`
  - 零 REA job、零 War3.exe 启动／attach；纯零桥 Capstone 反汇编＋Unicorn 真字节执行台（`evidence/parsers/probe_e0317_maplist_ui_emu.py` sha256 `39ddda96…95995b` → `evidence/summaries/e0317-maplist-ui-emu.txt` sha256 `28ad271a…7aaca9`）。
- **核心产出与勘正**：
  1. 勘正 E-0316①：真 `CSkirmish::slot55=0x6f2bfcd0`（虚表 `0x6f9843a4`）登记偏好基址 **`0x42`**（`0x42/0x43`），LMCreate=`0x44`，原 E-0316① 所引 `0x46` 实属 BN 自定义建房屏；同步闭合 E-0243 未决①（`FUN_6f2b4730` 七对帧归 `AdvancedOptionsPane` 子屏）。
  2. 闭合 E-0123 Skirmish case8（`FUN_6f2d9970`）体级语义：合法地图→`FUN_6f29be90`＋`CMapInfoPane::SetMapPath`＋tick/路径缓存；目录/无选→`Clear`＋隐藏 `TeamSetup`。
  3. 闭合 `FUN_6f29b820`（自动装载＋未命中回落首非目录项）、`CMapList::vt[3]`（双击 0..4=Play/5=下行/6=上行＋Backspace 上行）、`FUN_6f292190` 目录上行。
  4. 闭合 `CMapListBoxItem`（7 项行图标表、玩家数角标仅 `type∈{0,1}` 显示、选中底框 `0x990000ff`、四色规则、文本可用宽 `row_w - icon_w - 0.015f`）。
  5. 闭合 `CMapInfoPane`（14 帧绑定、200ms 防抖门 `0xc8`、`Clear`、`UNKNOWNMAP_*`×5、`MaxPlayersIcon`×3、`AuthIcon`×4、`[MapSizes]`/`[TileSets]` 查表）。
- **未决项**：① `MinimapImage` `FUN_6f294f60` 动态小地图预览生成体；② `FUN_6f76e060` 认证状态判定与 `FUN_6f702cd0` 完整 MPQ 校验体；③ `TeamSetup`/`CPlayerSlot` 槽位联动。
- **实现范围**：纯取证窗，零 `crates/` 行为码。
- **验证结果**：`probe_e0317_maplist_ui_emu.py` **38/38 PASS**，双跑逐字节同哈希（`28ad271a6a5cdfed9a53d8cf53af92c6fbfc7c9110a03559b92be76be77aaca9`）；`evidence_index_format` 5/5 绿（见下文验证）。
