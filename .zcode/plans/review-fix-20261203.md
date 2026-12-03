# 审查修复窗：2026-12-03 全日 35+2 提交总审查后的红面修复（REVIEW-FIX-W）

- 日期：2026-12-03（晚）；轨道：跨域修复（battle/menu/glue 域测试与 R79 行为勘正）
- 性质：纯消费修复刀（零 REA job、零新 E-ID、零 War3.exe 启动/attach）
- 开工基线：`HEAD = 22f6196b`（R80 之后）；sentinel clean；工作树他窗在途未跟踪文件
  `crates/war3/tests/zz_lan_corner_probe.rs` 未触碰、不入本刀提交。

## 目标

修复本日总审查（全量 no-fail-fast 门禁 + 四路只读审查）定位的红面与 R79 行为错误，
使 `war3rs.ps1 test` 除 `menu_panel_alpha_fix_e0307`（1px 基线，非本刀引入、待裁决）
外全绿。

## 证据依赖

- E-0310 `docs/evidence/e0310.md` §9.3（节流门公式）与事实六表（群体订单返约）＋
  `evidence/parsers/probe_e0310_us1_us2_us4_emu.py` L673-712（V37 探针：0 基等级）。
- E-0330 `docs/evidence/e0330.md` Q4.1/Q4.2（CAPTAIN_FULL 位表与 Attack/Defense 分选）。
- E-0328 R80 审计锁定的 TableUnsupported 五名（GetAttacker/ForceEnumAllies 等）。
- E-0322④/E-0325 增补一（7271d848 滚轮 screen={cur} consumed=… 日志形）。

## 实现范围（独占文件面）

1. **三个自提交即红的 lib 内联测试**（4665b706 引入，实现对、测试错）：
   - `spell/effect.rs` V37：按探针镜像改 0 基（两记录、levels=2、查 level 1、越界查 2）；
   - `spell/order_variants.rs` PP5：桩 `pt: 5`→`pt: 0`（本意仅首单位拒）；
   - `spell/shield.rs`：**实现勘正**——回绕支路按 §9.3 公式落穿（终值 stored=now，
     原 early-return stored=now−T 与公式不符）；测试改真构造 now<stored 并锁终值
     与回绕后未满周期节流。
2. **入桥退役的旧拒面样板**（R79/R80 引发，行为正确、测试换样板）：
   - `jass_tick_exec_e0211_e0231.rs` 两处 CaptainAtGoal → GetAttacker /
     ForceEnumAllies（R80 审计锁定未取证体）；
   - `melee_e0278.rs` StartMeleeAI 移出拒面清单（E-0330 R79 入桥退役，沿文件先例注记）。
3. **滚轮日志期望过时**（7271d848 引发）：`game_client_menu_mouse.rs` 改
   `screen=2 … consumed=false` 新形。
4. **SHA 锚行尾伪差异**：`menu_lan_ingame_e0325.rs` t1、`menu_sp_closure_e0329.rs` t0
   改哈希 `git show HEAD:` 的 blob 字节（本机 autocrlf=true smudge 实证：blob==锚、
   工作树副本 CRLF 漂移；与「共享文档从 git show HEAD:path 出发」纪律对齐）。
5. **R79 行为错误勘正**（证据 Q4.1/Q4.2）：`ai_natives/tactical.rs` AddAssault/
   AddDefenders ①FULL 极性反转修复（缺员才清 FULL）②两入口分选 Attack/Defense
   队长；qty>0 招募结果未证→不触碰 FULL、按已请求返 1（接线后改判）；
   新增回归 `battle_ai_e0330::ai5_add_assault_full_polarity`。
6. **登记回填**：`docs/EVIDENCE.md` E-0330 行（状态→实现待验、开发→已落码 R79）；
   `docs/TRACKS.md` TR-STORM 总览行/可写刀/前沿行（590 哈希核已落，余项改
   PreloadGenEnd 待证）；`docs/evidence/e0330.md` 消费注记补（勘正两处）。

## 未决（移交，不在本刀面）

- `menu_panel_alpha_fix_e0307` part#9 2991 vs 2990：11-29 全量绿门禁后某刀打破，
  今日两把渲染刀（e4a2e1e7/3eafe539）有嫌疑未证——需 git archive 隔离树二分裁决，
  不改基线。
- StringHash/S2I 地址冲突（native_table 0x6f1f8470/0x6f1f33c0〔E-0211〕vs E-0328
  定谳 0x6f1f8450/0x6f1f3390）：需小 REA job 终裁后统一。
- e0198.md 事实④勘误回写、e0279 勘误(c) 数字对调、e0169.md:86 笔误、U-S17..21
  入详情档、lan_net 三常量无锚标注、pitch=0.0f 向量、`near` 软浮点口径、
  E-0325 C9–C12 等索引开发列滞后——归各归属窗。
- AI 驱动路径（0xd01bf/300k-op/Sleep 重启）未接线：entry.rs 注释已宣称 tick_exec
  驱动，实际零调用方——留后续消费窗接线或改注释。

## 验证结果

- **lib 全量**：`cargo test -p war3 --lib` → **840 passed / 0 failed**（三红内联
  测试修复生效，tactical.rs 勘正无新增失败）。
- **聚焦复验（本刀触及面逐套件）**：`jass_tick_exec_e0211_e0231` 18/0、
  `melee_e0278` 11/0、`game_client_menu_mouse` 9/0（真语料菜单跑）、
  `menu_lan_ingame_e0325` 5/0、`menu_sp_closure_e0329` 6/0、`battle_ai_e0330`
  56/0（含新增 `ai5_add_assault_full_polarity`）、`battle_misc_ui_flow_e0328`
  30/0＋`_bridge` 11/0、`native_coverage_audit_e0211` 14/0、
  `evidence_index_format` 5/0；rustfmt 触及文件 clean。
- **全量门禁**：`22f6196b` 基线 no-fail-fast 实跑 356 目标（.local/fulltest-
  r80-20261203.log：红=lib 3＋jass 2＋melee 1＋menu_mouse 1＋e0325 1＋e0329 1
  ＋e0328 锚 1＋e0307 1＋world_entry 2）之上本刀修复项逐套件复验全绿；收刀时
  的全量/ps1 复跑（.local/fulltest-reviewfix-20261203.log、ps1test-reviewfix-
  20261203.log）**编译期即被在途未跟踪探针 `zz_lan_text_probe.rs` 阻断**
  （E0425/E0277，LAN 窗在途、按协作纪律不改他人文件救编译）——本刀提交树
  不含该文件；LAN 窗收口后须重跑 `./war3rs.ps1 test`，预期红面仅余沿留两项：
  `world_entry_script_e0231`（R80 Preload 族武装后 Booty Bay 车道缺行，5acbe048
  时绿）与 `menu_panel_alpha_fix_e0307`（part#9 2991 vs 2990）。
