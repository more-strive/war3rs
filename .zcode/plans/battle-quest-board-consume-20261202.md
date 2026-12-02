# Q2-W 写码窗任务记录：对局线任务／排行榜／多面板域 E-0311 契约 Q1–Q6 消费（2026-12-02）

- **窗口身份**：Q2-W（纯消费写码窗；零 REA job、零 War3.exe 启动/attach）
- **开工基线**：`git fetch` 后 `HEAD == origin/main == 6932967a5f0d41ec5d53d17bf1d142b6a5098303`（工作树干净）；提交前对账至 `b684b6c8`（I2-W 先落库 R49，本窗台账让号顺延 **R50**，隔离树重基到该提交重放增量后重跑验证）
- **目标二进制**：`testdata/WarcraftIIIFrozenThrone/Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`、`War3.exe` sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`（开工实测与登记吻合）
- **消费证据 ID**：E-0311（`docs/evidence/e0311.md` 首批可落码契约 Q1–Q6；对局台账 R48「下一刀」＝本刀；证据档开工时无增补）。查库命中直接引用（不重取证）：E-0211（75 native 入口表 `native_table.rs`；增补V 未决①收口的 `FUN_6f1fba20` TRIGSTR 解析链本体——raw `evidence/raw/out-20261116104600-e0211v-followup-w5f6.json`）、E-0292（`CAgent::vt+0x5c`=`0x6f0385d0` 请求登记槽语义）、E-0209（`0x1a0387/88` 事件）、E-0251（AGILE 代理解析 null 门）。
- **资源/摘要依赖**：
  - `evidence/parsers/probe_e0311_quest_board_emu.py`（sha256 `f30b2aa5987cac68ebaa1288058079658bee0d8d3b7c4334bb926296e14f955d`）——**96 组 `chk` 向量的预期表达式全量所在**；摘要 txt 只有 27 行摘要行、不逐项列出 96 项
  - `evidence/summaries/e0311-quest-board-emu.txt`（sha256 `f0dee6248cf02a2523895aa1b082a2c56eab1a45415e5e1e7bbf80dff8de927f`）、`e0311-quest-board-static.txt`（sha256 `7098c44aff7b6527582619b39cadfb5872cecd5bf7de1ba945fd7933271cd9c9`；§2／§3／§7 类身份锚与 75 native 归档表）、`probe_e0311_quest_board_static.py`（sha256 `9e183c9ef74bdb72646948a8744ac1eeb415fd87a3522d1495cec5fb54f86ce5`）——四份均在测试内按 `e0311.md` 登记值钉 sha256

## 撞面与错峰（多窗实况）

- 开工约半小时后主目录出现他窗在途：**I2-W**（E-0309 消费窗，在途改 `hero_natives.rs`／`hero/attrs.rs` 并新增 `item*.rs`，lib 一度编译红）与 **T1 取证窗**（E-0314，零 `crates/` 行为码）。任务书前置条件「不可与 I2-W 同时开」的撞面面已触发（两窗同批开出，双方任务书互列对方为前置条件）。
- 本窗处置：立即把本窗在途文件全部挪出主目录（未跟踪的红测试目标会被 cargo 自动发现、拖红他窗的全量构建），**转入隔离树 `.local/q2w-iso/`**（`git archive` 基＋testdata Junction）开发与验证；主目录不碰任何共享文件；三个共享文件（`world_runtime.rs`／`script_runtime.rs`／`tick_exec.rs`）的增量以锚点施加器 `.local/q2w/apply_shared.py` 单点定义——`iso` 模式叠到隔离树验证、`blob` 模式以当前 HEAD blob 为基产 LF blob；I2-W 落库 `b684b6c8` 后重基隔离树并重放增量、重跑聚焦与全量门。台账轮号：I2-W 先落保 R49，本窗让号 R50。
- 环境事实：`git archive` 在 `core.autocrlf=true` 下把 LF 证据／源码转成 CRLF 检出形——测试对证据文件先 `CRLF→LF` 归一再钉 sha256（主目录 LF 形与隔离树 CRLF 形同哈希）。本机 cargo 1.100 的测试可执行文件落在 `target/debug/build/war3/<hash>/out/<套件>-<hash>.exe`（非 `target/debug/deps`）。

## 实现范围（只认 E-0311 Q1–Q6）

1. `crates/war3/src/world_runtime/quest_board/mod.rs`：模块档＋共享原语（`pack_argb` 低 8 位截断、`resolve_trigstr` E-0211 增补V 链、`c_atoi`）＋`HudBoardState`（契约 Q6：`active_leaderboard`(`CGameUI+0x3a8`)／`active_multiboard`(`+0x3ac`)／`multiboard_suppressed`(`+0x3b0`)／`minimized`／任务按钮三态与刷新计数／`CLBWar3_Display`·`SetMultiboard`·`0x1a0387/88` 调用记录）＋聚合根 `QuestBoardState`（每玩家绑定槽、本地玩家显示门、`wts`／`team_colors` 显式供给面）。
2. `quest_board/quest.rs`（契约 Q1）：`QuestStore`／`Quest`／`QuestItem`——`CreateQuest` 尾插且 `flags=0x16`、5 位标志独立读写、子项尾插、`DestroyQuest` 级联登记子项销毁请求并摘链而**不登记自身**（原版边界如实）。
3. `quest_board/leaderboard.rs`（契约 Q2/Q3）：`LeaderboardStore`／`Leaderboard`／`LeaderboardFrame`／`LeaderboardItemData`——尾插、`show_icon` 强制 `false`、板级缺省继承、队色实参、`get_player_index`／删项／清空、板级缺省＋全量覆写、6 比较器排序（Value／Player 有符号 32 位差、降序＝交换实参、Label＝`strncmp` 大小写敏感）。
4. `quest_board/multiboard.rs`（契约 Q4/Q5）：`MultiboardStore`／`Multiboard`／`MultiboardFrame`／行与格／`MultiboardItem`——单元格缺省六项、`get_item` 不校验越界、`release_item` 仅释句柄、`set_row_count`（扩容拷 6 项含 `default_value`；缩容＝严格对拍模式复现递增下标残留）、`set_col_count`（扩容拷 5 项 `value=""`；缩容释尾格）、`clear`、`get_element` 以链表实存行数为界。
5. `crates/war3/src/script_runtime/quest_board_natives.rs`＋`tick_exec.rs` 路由＋`script_runtime.rs`／`world_runtime.rs` 注册：75 native 全量接入 JASS 桥（统一 null 句柄门：void 静默、bool/int/handle/string 返 0、唯 `LeaderboardGetPlayerIndex` 返 −1；`UI_ONLY` 三名记录状态与计数）。
6. 验收测试 `crates/war3/tests/battle_quest_board_e0311.rs`＋子模块 `tests/quest_board_e0311/`；`tests/native_coverage_audit_e0211.rs` 增「任务/排行榜/多面板族 75/75 有臂」断言（依据 E-0311）。

## 未决项（证据空洞，不猜测填补；登记于 `docs/evidence/e0311.md` 消费注记一）

- **U-QB-1** 运行期串堆不达桥：`S` 实参为运行期串 id／native 返回串不在字面量串表→结构化拒（解锁＝桥访问 `VmSession::strings` 的 intern 通道，归 JASS 会话域窗）。
- **U-QB-2** 玩家队色读取体 `0x6f3266a0` 未入档→`set_player_team_color` 显式供给面，未供给槽结构化拒。
- **U-QB-3** `Storm.dll!#508` 调用点 `maxlen` 未入档→产品按全长比较。
- **U-QB-4** `LeaderboardAddItem`／`LeaderboardSetLabel`／`MultiboardSetItemsValue`／`MultiboardSetItemsIcon` 的 TRIGSTR 解析未注→按原串落存储。
- **U-QB-5** `SetRowCount` 缩容循环上界 `old_rows` 的读取源在残留态下未证→产品取入口时 `+0x1b0` 字段。
- **U-QB-6** `CLeaderboardWar3+0x3c` ctor 初值未入档→`Option<bool>`。
- **U-QB-7** 帧懒建是否继承 `[proxy+0x2c]` 最小化位未证。
- **U-QB-8** `MultiboardDisplay(0)` 是否经 `SetMultiboard(null)`、`DestroyMultiboard`(`0x6f20ff40`) 是否改写 `[proxy+0x28]` 未证。
- **U-QB-9** 标题显隐位双写者（`LeaderboardSetLabel` 与 `LeaderboardSetStyle`）合成规则未证→后写者胜。
- **U-QB-10** 负行列计数契约外→按证据循环式的有符号直读。
- **U-QB-11** 相等键置换沿引 U-Q5→产品取稳定序。
- **U-QB-12** HUD 线显式输入面（任务框开合读数、`[gui+0x1ac]` 阻塞门、`[gs+0x3c4]`／偏好槽 `0x3c` 初值与写方、`0x1a0389` 周期帧、FDF 帧像素布局与 `CLB_UpdateSize` 帧高公式）；沿引 U-Q1／U-Q2；wts 表装载体 `FUN_6f6d7e70` 未落码→`set_wts_entry` 供给面。
- 另：`PlayerSetLeaderboard(p, null)` 按统一 null 门处理为静默（不解绑）——系 E-0311 Q4 统一规则的直读，原版是否以 null 解绑未证（勘误候选）。

## 验证结果

- **先红后绿**：隔离树先跑新套件＝编译红（52 错：`quest_board` 产品模块不存在）；落码后转绿。
- **聚焦口径（隔离树 `.local/q2w-iso/`，基 `b684b6c8`＋本窗文件）**：
  - `cargo test --workspace --test battle_quest_board_e0311`：**12 passed / 0 failed / 0 ignored**（探针 96 组向量全量机械对拍 Q1 34／Q2 32／Q3 30、摘要行字面值二次对拍、双跑确定性、证据钉值、75 native 正向全覆盖〔名集＝静态摘要 §7 的 75 行〕、null 门、已销毁句柄门、TRIGSTR 解析链、串域边界）
  - 同域回归 9 套件 **76 passed / 0 failed**：`battle_item_e0309` 15/15、`battle_hero_e0308` 7/7、`jass_tick_exec_e0211_e0231` 18/18、`melee_e0278` 11/11、`melee_parity_e2e_b8` 4/4、`melee_closure_audit_e0269` 1/1、`evidence_index_format` 5/5、`native_coverage_audit_e0211` 3/3（本族 `75｜75｜0`；全表 `ArmedOk=313 ArmedReject=36 TableUnsupported=942 NotInTable=0 Panic=0`，相对 I2-W 基线 238/36/1017 恰 +75 ArmedOk）
  - `cargo check --workspace --all-targets`：exit 0，本窗新增文件零告警；单文件 `rustfmt --edition 2021` 已对全部新增 Rust 文件执行
- **正式全量门（同隔离树；日志 `.local/q2w/full-{test,nff-test,build}.log`、`audit.log`）**：
  - `./war3rs.ps1 test`：**EXIT=101**（fail-fast：177 块 2160 passed／1 failed／0 ignored，停在基线既有红 `menu_panel_alpha_fix_e0307::warp_top_right_panel_parts_render_nonzero_at_stand`〔菜单线 WARP 像素基线，I2-W R49 同基同红，非本窗面〕）
  - 同树 `cargo test --workspace --no-fail-fast`：**329 块 3310 passed／1 failed／0 ignored**（EXIT=101；唯一失败＝上述基线既有红；对 I2-W 同基线 328 块 3297/1＝+1 块〔新套件〕、passed +13＝新套件 12＋审计新测试 1）
  - `./war3rs.ps1 build`：**EXIT=0**（lib 13 warnings，与基线同数）
- 提交内容与受测内容一致：三个共享文件的 HEAD 基 blob 与隔离树受测副本逐字节相同（行尾归一后）；证据索引行按最终 blob 复跑 `evidence_index_format` 5/5。
