# S4 取证窗任务记录：单人四子页共享列表与战役选择全链（E-0320）

- **日期**：2026-12-02
- **目标**：补齐单人游戏主干剩余四子页（CustomCampaign 屏 6／Campaign 屏 7／ViewReplay 屏 13／LoadSaved 屏 14）的列表根目录、共享模式初始化、事件接线与 Campaign 难度控件证据，交 M19 写码窗纯消费。
- **证据 ID**：新登记 `E-0320`（`docs/evidence/e0320.md`）；查库引用 `E-0123⑤`、`E-0126⑤⑥`、`E-0243`（闭未决②③）、`E-0316`、`E-0317`。
- **资源 / REA 依赖**：
  - `War3.exe` sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`
  - `Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`
  - 零 REA job、零 War3.exe 启动／attach；`evidence/parsers/probe_e0320_sp_pages_emu.py`（sha256 `c4051cc6…68b30ef`）→ `evidence/summaries/e0320-sp-pages-emu.txt`（sha256 `1949944d…3bdede`）。
- **核心产出**：
  1. `FUN_6f2910d0` 四模式目录根表＋`FUN_6f2a2070` Save 三分支（Multiplayer/Profile/WorldEdit），闭合 E-0243 未决③；
  2. `FUN_6f29e5b0` 共享初始化＋`CMapList` ctor 禁写偏好（`+0x65c=0x4f`）；
  3. CustomCampaign(6)/LoadSaved(14)/ViewReplay(13) 三屏统一 `FileListFrame`＋`type6→case2`／`type8→case0`＋`count>1` 自动选下标 1；
  4. CampaignMenu(7) `CampaignListBox` 尺寸/锚点与 `DifficultySelect` 2 项（`NORMAL`/`HARD`）＋档案难度映射（`diff==2→1`，其余 `0`），闭合 E-0243 未决②。
- **未决项**：① 战役进度 `Campaigns.w3v` 与任务背景切换；② `.w3n/.w3z/.w3g` 元数据直读（当前走 `MapInfoPane` 回退）。
- **实现范围**：纯取证窗，零 `crates/` 行为码。
- **验证结果**：`probe_e0320_sp_pages_emu.py` **33/33 PASS**，双跑同哈希（`1949944df0381a4bbf08497081b906d0850c0937eb956ac7a6be10b9c03bdede`）；`evidence_index_format` 5/5 绿。
