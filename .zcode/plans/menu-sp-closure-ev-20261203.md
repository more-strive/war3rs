# S7-EV 纯取证窗：单人菜单收官五项尾项闭合（E-0329）

- **日期**：2026-12-03
- **轨道**：菜单/胶合线（纯取证窗，零 `crates/` 行为码、零 REA job、零 War3.exe 启动/attach）
- **基线**：`HEAD` = `origin/main` = `fbb9a143`
- **二进制核对**：
  - `testdata/WarcraftIIIFrozenThrone/War3.exe`：`487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`
  - `testdata/WarcraftIIIFrozenThrone/Game.dll`：`e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`
- **证据 ID**：`E-0329`（预领；查库 `docs/evidence/e0329.md` 零占用）
- **查库引用（不重证）**：E-0092 / E-0119（`.w3z` 存档头）、E-0123 / E-0126（屏 6/7/13/14 case 表）、E-0214 / E-0219（`.w3g` 录像头）、E-0229（`war3map.mmp` 线索）、E-0320（未决②）、E-0321（未决①②）、E-0322（未决①②③）

## 目标（Q1–Q5 → 契约 C1–C5，交下一写码窗 M22）

1. **Q1（闭 E-0322 未决①）**：`Campaigns.w3p` 玩家战役档案读写与编解码（`FUN_6f211aa0` / `FUN_6f21a330` 及 profile/archive 读写链；路径拼接、头/混淆/节键/64 位掩码序列化、缺失损坏回退；`uc_emu32` 往返真字节向量）。
2. **Q2（闭 E-0322 未决②）**：`CustomCampaign` 选 `.w3n` 点 OK 进入屏 7 自定义战役任务列表（`case 0x11 param=-3 → FUN_6f2eae90(&DAT_6fbe5388)`：`.w3f` 按钮/地图数组构造列表项、64 位进度归属键、3D 背景与雾覆盖、Cancel 返回屏 6 vs 屏 3 路由分叉）。
3. **Q3（闭 E-0320 未决② ＋ E-0322 未决③）**：`LoadSaved` (`.w3z`) 与 `ViewReplay` (`.w3g`) 选中行回调直读元数据填入 `MapInfoPane`（字段、控件槽、小地图来源、报错弹窗键）。
4. **Q4（闭 E-0321 未决①）**：`war3map.mmp` 图标坐标叠加到小地图纹理（`FUN_6f6ef6b0` / `FUN_6f6ee3d0`：二进制记录结构、iconType→贴图/着染、坐标映射与 alpha 混合、输出格式；`uc_emu32` 对真实地图 MPQ `war3map.mmp` 跑 ≥10 组真字节向量）。
5. **Q5（闭 E-0321 未决②）**：`CPlayerSlot` 5 组控件使能权限矩阵 `FUN_6f282960`（上下游参数来源＋`uc_emu32` 穷举单人/LAN 房主/LAN 客机 × 各槽位状态真值矩阵）。

## 依赖与产物

- 静态探针：`evidence/parsers/probe_e0329_menu_sp_closure_static.py` → `evidence/summaries/e0329-menu-sp-closure-static.txt`
- 真字节探针：`evidence/parsers/probe_e0329_menu_sp_closure_emu.py` → `evidence/summaries/e0329-menu-sp-closure-emu.txt`
- 证据详情：`docs/evidence/e0329.md`
- 同步文档：`docs/EVIDENCE.md`、`docs/TRACKS.md`、`.zcode/plans/menu-parity-ledger.md`

## 实现范围

- 纯取证窗：零 `crates/` 修改。

## 验证结果

- `PYTHONPATH=D:/code/GameCode/war3rs/.local/pylib python -I evidence/parsers/probe_e0329_menu_sp_closure_static.py`：**19/19 PASS**，双跑同 SHA-256 `dffd5ac926f739399946fd17272ceac5efcac15cb91aca32e80755e39f87a107`；
- `PYTHONPATH=D:/code/GameCode/war3rs/.local/pylib python -I evidence/parsers/probe_e0329_menu_sp_closure_emu.py`：**22/22 PASS**（含 Q4 12 组像素向量 100% 逐字节一致＋Q5 1,600 组权限矩阵 100% 逐位一致），双跑同 SHA-256 `24e4502dd8bff6bc87d86f88724fd3b08403862427a9e182497d16c15d5639df`；
- `cargo test --workspace --test evidence_index_format`：**5/5 PASS**。
