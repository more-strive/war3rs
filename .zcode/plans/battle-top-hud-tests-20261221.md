# 对局顶部 HUD 测试补强窗 2026-12-21

## 目标与边界

只补顶部 HUD 的测试与验收断言：JASS 原生任务→任务板→HUD 端到端、`UpperSkin` 解析/
回退边界、顶部按钮绘制与状态机、模态与资源条悬停集成。不新增产品行为（唯一例外见
「实现范围」只读访问器——最终未采用，见下）。多窗主树，不跑全量、不打包；无新 REA
job、零 War3.exe 启动/attach、零视觉判读。

**班中用户令插入（先于测试执行）**：「tr-battle.md 太大 可以先拆，有大的 md 都可以拆」
——已完成大 md 拆分两笔提交，详见文末「拆分记事」。

## 快照与基线

- 开工 fetch：HEAD＝origin/main＝`c929f27d7`，工作树干净（任务书快照「落后 15 提交」
  已被他窗推送消化）。班中基点前移两笔（本窗拆分 51c80aa15、a75bcf476）。
- 目标哈希已核：War3.exe `487622df…`、Game.dll `e04d1716…`（testdata 安装根）。
- 前件基线（任务书）：bin 24 passed；lib `game_hud::` 55 passed；`top_hud_dota_play`
  1 passed（槽 1/7）；`cargo check` 两特性门通过。

## 证据 ID 与资源依赖

- E-0311 Q1：`0x6f3a8050` 视图资格门（`ENABLED∧DISCOVERED` 先过滤后选首）、
  `CreateQuest@0x6f1de5f0`（EnableQuestBtn+flag_3c4+尾插）、`ForceQuestDialogUpdate@0x6f1e0e20`
  （关框只置 `quest_dialog_dirty`／开框重建清脏）、`FlashQuestDialogButton@0x6f1e08a0`
  （关框启动闪烁＋计数）、`DestroyQuest@0x6f1df710`、TRIGSTR 写时展开。
- E-0209 C4（docs/evidence/e0209.md §C1–C4）：CSimpleButton 状态机（按下门 `[+0x138]!=0`、
  Pushed 保持至释放/离开/失焦）、`STATE_SLICES` 四行 UV（步长 0.25、行高 0.171875）、
  Highlight `AlphaMode ADD`=3、`ButtonPushedTextOffset 0.001 -0.001`、三色文本
  Normal(1,1,1)/Disabled(0.4,0.4,0.4)/Highlight(1.0,0.83,0.07)、**四钮键对
  KEY_QUESTS/QUESTS、KEY_MENU/MENU、KEY_ALLIES/ALLIES、KEY_CHAT/CHAT（单人改写
  KEY_LOG/LOG）**。
- E-0246：`[FrameDef]` 空值回退安装档（`StringDomain::from_documents` 空值 `continue`
  承载）；E-0337 EV2 A：地图 `[FrameDef]`/`[CustomSkin]` 域。
- E-0333 S6.56/H1–H9/C1–C6、E-0255（资源条/悬停链/维护提示缺口）、E-0313 E1（时钟边界
  既有用例保持绿）、E-0193（指示器）。
- 资源依赖：DotA v6.83d.w3x 语料（corpus 门）；无新 REA job、无新证据登记。

## 查库与复用符号

- 先查后写命中（全部复用单源，不另起炉灶）：
  - `world_runtime/quest_board`：`QuestBoardState`（`hud.*` 三态字段/计数、`wts` 供给面、
    `create_quest/force_quest_dialog_update/flash_quest_dialog_button`、`resolve_wts`）、
    `quest::QuestStore`（`create_quest/set_flag/flag/set_title/set_description/destroy_quest/
    order/quest`、`FLAG_*`）。
  - `script_runtime::quest_board_natives::try_call_quest_board`（经 `TickExecCore::try_call`
    分发）；脚本桥测试先例＝`tests/quest_board_e0311/bridge.rs::core`（`TickExecCore::new`+
    `set_literal_strings`+`local_slot`）。
  - `game_hud`：`sync_quests`/`upper_enabled`/`upper_dialog::first_quest_for_view`、
    `upper_buttonbar`（`STATE_SLICES/HIGHLIGHT_ALPHA_MODE_ADD/PUSHED_TEXT_OFFSET/TEXT_COLOR_*/
    STATIC_TEXT_KEYS/chat_text_keys/BUTTONS`）、`upper_button_draw`（`append_upper_buttons/
    upper_button_text/button_quad/hovered_button/contains`）、`UpperButtonInput`。
  - `bin/game_client/session_hud`：`HudSessionLink::emit_xy`、`EmissionInputs`、
    `upkeep_tip_inputs_absent` 缺口（已有 `battle_hud_tip_chain_e0333o` t12 覆盖）；tip 链
    `hover::enter/leave`、`HoverOp::{Deliver,Tooltip,HideTooltip}`。
  - `match_menu`：`MatchMenu::on_event/upper_view/verify_upper_disabled_quests/
    verify_upper_controls`。
- 测试夹具复用：`game_hud_session_e0255::real_session/bound_runtime` 形（LoadSession
  DotA＋HudRuntime::bind）；fontraster provider 装配先例＝`match_menu` 语料测试。

## 证据冲突核查（未发生产品修正）

- `upper_button_text` 禁用态文案键只用 `chat_text_keys(multi).0`，疑与 C4「Chat Disabled
  键=CHAT/LOG」冲突；核对 e0209.md C4 逐字＋`assemble_ops`（`disable_quests` 恰 1 站＝
  组装期唯一禁用）裁定：**可到达状态中仅 Quests 会禁用**（产品已按 `QUESTS` 键处理）；
  MENU/ALLIES/CHAT 禁用态引擎侧不可达（无 Enable/Disable 写方证据），`chat_text_keys().1`
  即 C4 Disabled 键的常量承载。零产品修正，测试按可到达面断言。

## 实现范围

- `crates/war3/src/game_hud/upper_skin.rs`：新增 `#[cfg(test)] mod tests`（B 组 5 测）。
- `crates/war3/src/game_hud/upper_button_draw.rs`：新增 `#[cfg(test)] mod tests`
  （C 组纯函数面 4 测）。
- `crates/war3/src/game_hud/tests.rs`：新增 A 组端到端测试＋C 组语料绘制断言＋
  `#[cfg(feature="fontraster")]` 文本层断言（1+1+1 测；附 DotA 语料门 helper）。
- `crates/war3/src/game_hud/upper_dialog.rs`：`QuestView::text()` 只读访问器
  （`#[cfg(test)]` 门内——任务书预授权形态，零产品构建影响）。
- `crates/war3/src/bin/game_client/match_menu.rs`（仅测试模块）：D 组模态清空/
  关闭恢复断言补进 `verify_upper_controls`（+7 行）。
- `crates/war3/tests/battle_hud_tip_chain_e0333o.rs`：新增 `t13`（emit_xy
  mouse:None/tip:None 清悬停不残留；+84 行）。
- **A 组落位**：`game_hud/tests.rs` 直读私有 `quest_view` 字段＋`TickExecCore::new`
  脚本桥（`quest_board_e0311::bridge::core` 先例），免启动器、免 launch_world。

## 验证结果

全量未跑（多窗口令）。定向套件实际输出（`WAR3_REQUIRE_DOTA_CORPUS=1`、
`TEMP=<repo>/.local/tmp-test`、工具链真身前置 PATH）：

- `cargo test --offline -p war3 --lib game_hud::`：**66 passed / 0 failed**
  （基线 55＋净增 11＝A 组端到端 1＋C 语料绘制 1＋upper_skin 5＋
  upper_button_draw 4；fontraster 门内另有文本层 1 测在该门跑出 67）。
- `cargo test --offline -p war3 --lib --features fontraster game_hud::`：
  **67 passed / 0 failed**（含 `upper_button_text_colors_offsets_and_disabled_key_selection`）。
- `cargo test --offline -p war3 --bin game_client`：**24 passed / 0 failed**
  （含 match_menu 语料测试的 D2 新断言）。
- `cargo test --offline -p war3 --bin game_client top_hud_dota_play -- --nocapture`：
  **1 passed**（槽 1/7，E-0313 E1 时钟边界既有用例保持绿）。
- `cargo test --offline -p war3 --test battle_hud_tip_chain_e0333o`：**13 passed**
  （12＋新增 t13）。
- 同域回归：`game_hud_session_e0255` **7/7**、`battle_hud_e0333f` **12/12**、
  `battle_quest_board_e0311` **12 passed / 1 failed**（唯一红＝
  `bridge::string_domain_boundaries`，任务书点名既存失败非本窗，未触碰）。
- `cargo check --offline -p war3 --bin game_client` 通过（9 既有警告）；
  `--features fontraster` 通过（1 既有警告）——警告数与任务书基线一致，零新增。
- 断言预期值溯源：`STATE_SLICES`/`HIGHLIGHT_ALPHA_MODE_ADD`/`PUSHED_TEXT_OFFSET`/
  `TEXT_COLOR_*`/`chat_text_keys` 全部引用 `upper_buttonbar` 已证常量单源；任务流
  断言引用 `QuestBoardState`/`QuestStore` 字段与计数；文本层键选择用合成串域
  （KEY_QUESTS="II" vs QUESTS="WWWW"）宽度差可观察——零手抄证据值。

**rustfmt 处置（如实记录）**：仓库无 rustfmt.toml，既有代码为紧凑风格
（`else {return}`/单行块），默认 rustfmt 全量展开与 house style 冲突——首轮
rustfmt 曾把未触文件 session_hud.rs（#[path] 跟随）与四份共享产品文件整文件重排
（+198/−107 churn），已全部回退、session_hud.rs checkout 复原（零触碰），四份
产品文件仅重放本窗纯加法增量；`game_hud/tests.rs` 与 tip_chain 套件两处纯新增
文件接受 rustfmt 产物。最终 `git diff --numstat`＝六文件纯加法（+719/−0），
python 子序断言逐文件核验「原序列⊂新序列、零删改」通过。
两笔既有语料测试在编辑器/工具链热缓存下亚秒完成（LoadSession 轻载路径，
gate 探针实证真跑非跳过）。

## 收班后补强（用户问询「提示词里面的内容开发了嘛」触发自查）

对照任务书字面项自查，三处部分覆盖/替代口径补齐（六文件纯加法 +42 行追加
提交）：
1. **A2 install_board_strings 真实路径**：原走任务书括号允许的「测试注册 WTS
   条目」替代；补 world_build.rs 同序两站（`load_upper_skin` →
   `install_board_strings`）＋DotA `war3map.wts` **真实首条目** TRIGSTR 写面
   对拍（键值机械取自装载表，不手抄），补后 DestroyQuest 清场不扰后段。
2. **C 组 LogDialog/ChatDialog 帧名分支**：`verify_upper_controls` 尾部断言
   `upper_dialog_name(Chat)` 单机=`LogDialog`、`set_upper_multiplayer(true)` 后
   =`ChatDialog`（复位单机）——与 `chat_text_keys` 键对断言合成 C 组该项全
   覆盖。
3. **C 组失焦清按态**：循环内按下后注入 `WindowEvent::Focused(false)` ⇒
   `upper_view` pressed/cursor 双清，随后恢复按下进入既有拖离段（既有流零
   改动）。

补强后定向重跑：lib `game_hud::` **66/0**、bin **24/0**、`top_hud_dota_play`
**1/0**（临时目录/语料门同前口径）。两文件仍纯加法（tests.rs +27、
match_menu.rs +15，子序断言通过）。

## 未决项

- `upper_button_text` 禁用态文案键对 MENU/ALLIES/CHAT（C4 Disabled 键 MENU/
  ALLIES/CHAT、单人 LOG）未落产品符号——可到达状态仅 Quests 会禁用
  （`disable_quests` 恰 1 装配站、无其它 Enable/Disable 写方证据），本窗按
  可到达面断言；若后续取证发现其它禁用写方，按 C4 键对补 keys 选择并在
  `upper_buttonbar` 挂 Disabled 键表（证据洞登记，不猜测）。
- A 组端到端未覆盖 launch_world→windowed 主循环全链（任务书 D 组同口径——
  不重构 `windowed.rs`；模态拦截走 `MatchMenu::on_event` 既有用例补断言）。
- `battle_quest_board_e0311::bridge::string_domain_boundaries` 旧失败归其域窗。

## 拆分记事（班中用户令插入任务）

用户令「tr-battle.md 太大 可以先拆，有大的 md 都可以拆」——先于本窗测试执行，
两笔提交（拆分基点 c929f27d7，脚本 `.local/tophud-tests-20261221/split_md.py`、
复核器 `verify_split_order.py`；一律 HEAD blob 出发、逐行字节原样搬迁、multiset＋
子序守恒断言全过、blob/工作树统一 LF）：

- `51c80aa15`：轨道档 `docs/tracks/tr-{battle,render,glue}.md` 瘦身
  （897KB→41KB／436KB→41KB／235KB→71KB），轮流水主体迁 `tr-*-flow.md`，
  主档留导航行＋最新 10 条，指针行在档。
- `a75bcf476`：台账四本瘦身（battle 3.19MB→96KB／menu 2.04MB→53KB／
  worldrender 1.7MB→330 行〔活页节=总目标/DoD/撞面声明/未决项台账〕／
  audio 654KB→113 行〔留轮次记录头/DoD 判停〕），早期区段迁
  `*-ledger-archive.md`，末节现读不变、新轮仍文末追加。
- 检索口径变化：更早轮次 grep `-archive.md`/`-flow.md`（同目录 grep -rn 仍命中）；
  新轮号恒大于归档上界，取号/末节现读口径不变。
