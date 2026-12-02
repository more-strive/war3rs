# S6 纯取证窗任务记录：E-0322 Campaign 战役表/解锁位/难度回写、CustomCampaign `.w3f` 信息面板与 `CListBoxWar3` 滚轮滚动全链（2026-12-02）

- **窗口性质**：菜单线纯取证窗 S6（零 `crates/` 行为改动、零 REA job、零 War3.exe 启动/attach；零桥 Capstone 反汇编＋Unicorn `uc_emu32.py` 真字节执行对拍）。
- **开工基点**：`HEAD = c8f00aa430f6dbfc851c99b243a2006327fef095`（M20 / E-0321 闭合，台账第 92 轮，`docs/EVIDENCE.md` 索引 319 条）。
- **目标二进制校验**：
  - `testdata/WarcraftIIIFrozenThrone/War3.exe` sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`（吻合）
  - `testdata/WarcraftIIIFrozenThrone/Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（吻合）
- **编号与查库核验**：
  - 全库 grep `E-0322` 零占用；拟登记号 `E-0322`。
  - 既有证据复用（不重证）：`E-0123`（Campaign/CustomCampaign case 表、`TutorialCleared`）、`E-0124`/`E-0147`/`E-0159`/`E-0160`（`CCampaignListBoxData`、`FUN_6f2b0110`/`FUN_6f2b0070` 索引与反查、`FUN_6f2c09e0` 概览）、`E-0191`（`FUN_6f2ce650` 逐段语义与未决深层）、`E-0243`（Campaign/CustomCampaign 槽 55）、`E-0277`（`CListBoxWar3` 滚动泵链静态面）、`E-0316`/`E-0317`/`E-0320`（共享列表、滚动对位、单人四子页）。
- **并存他窗在途（不碰不卷入）**：`crates/war3/src/script_runtime.rs`、`tick_exec.rs`、`world_runtime.rs`、`fx_env*`、`tests/battle_fx_env_e0313.rs`、`.zcode/plans/battle-fx-env-consume-20261202.md`。

## 目标（四面一次铺满）

1. **Q1／Campaign 屏（屏 7）战役表装载、解锁位掩码与列表/任务填充**：`+0x408` 战役配置装载源（`Campaigns.w3v` / `UI\CampaignInfo.txt`）、`FUN_6f2b0110`/`FUN_6f2b0070`/`FUN_6f2affd0`/`FUN_6f2aff30`/`FUN_6f2aff10`、存档解锁位与 `TutorialCleared` 读写函数族（`FUN_6f214620`/`6f214740`/`6f2151f0`/`6f215210`/`6f214a00`/`6f214600`/`6f22ba00`/`6f22b540`/`6f22bcf0`）、`CampaignListBox` 与任务列表填充（`FUN_6f2eac70`、`0x6f2ead4e..0x6f2eae39`、`0x6f2eb55e..0x6f2eb950`）。
2. **Q2／Campaign 难度读写回写与 3D 背景选择**：`FUN_6f2c09e0`（`DAT_6fbe5388` 自定义战役路径门 vs `DifficultySelect +0x3f0→+0x1f0`）、`FUN_6f214880`/`FUN_6f215510`/`FUN_6f22b480`/`FUN_6f214890` 读写 `"Difficulty"` 链、Campaign 3D 背景路径解析（`FUN_6f2ce650` Background 段与 `UI\CampaignInfo.txt` 实档校验）。
3. **Q3／CustomCampaign 屏（屏 6）`.w3n`/`.w3f` 信息面板全链**：case 2（`0x6f2db540..0x6f2dbb10`）装载 `.w3f`（`FUN_6f76dd60` 及内层 `.w3f` 二进制格式解析器）、`CampaignInfoPane` 全部字段（标题/作者/简介/难度/任务数/认证图标 `Icon-Map-Blizzard.blp` vs `Icon-Map-Authenticated.blp`）。
4. **Q4／`CListBoxWar3` 滚轮与滚动条值域方向**：`CListBoxWar3::vt[3]`（`0x6f296640` 跳表 `0x6f2966b0`）、滚轮 handler `0x6f297b00`（`+0x238` 使能门、`+0x1f4`/`+0x1f8` 步长与方向、`FUN_6f0ab3b0` 钳制）、首可见行 `FUN_6f291b10`、对齐 `FUN_6f29b710` 与复位 `FUN_6f29b7a0`。

## 产物与验证结果（已完成）

- 探针：`evidence/parsers/probe_e0322_campaign_scroll_emu.py`（sha256 `c9a901bbf4da7c02d2cf6965ad3138b1bebd3e0d0056a80da31b0e43e58be8e9`）
- 摘要：`evidence/summaries/e0322-campaign-scroll-emu.txt`（sha256 `37a94e545aa70916486bea4970b404e5978ff69d39669f1ededa8da4447ae378`，**37/37 PASS**，连续双跑同哈希）
- 证据详情与索引：`docs/evidence/e0322.md`（事实①–④、首批契约 C1–C4、未决①–③）、`docs/EVIDENCE.md`（319→320，E-0322 新行）、`docs/TRACKS.md`、`.zcode/plans/menu-parity-ledger.md` 第 93 轮。
- 回归验证：`cargo test --workspace --test evidence_index_format` **EXIT=0，5 passed / 0 failed / 0 ignored**（索引行数 320、字数/枚举/升序/链接全绿）。

## 未决项（转入 `docs/evidence/e0322.md`）

- ① 玩家本地磁盘 `Save\Profile%d\Campaigns.w3p` 加密/序列化格式与真机 profile 切换 I/O；
- ② `CustomCampaign` 选中 `.w3n` 点击 OK 后进入屏 7 的自定义战役任务列表模式（`case 0x11 param=-3 → FUN_6f2eae90(&DAT_6fbe5388)`）；
- ③ `LoadSaved` `.w3z` / `ViewReplay` `.w3g` 元数据直读填入 `MapInfoPane`。
