# battle-hud-ev8-20261208（HUD-EV8 纯取证窗；对局线 HUD·小地图，轨道路由 INDEX-battle）

## 目标

E-0333「消费注记九（HUD-W8，R175，提交 4b9897d1）」沿留五件取证定谳，交付落码契约给后续纯消费写码窗：

1. ①G1 门极性与捕获链全序（FUN_6f09bb60 38 条体全解码）；
2. ②FUN_6f0b8470 上游触发语境（树走查上游调用方与语境）；
3. ③G4 逐式语义与 254B 查表业务名（FUN_6f3655d0 深体逐式＋查表 index 源）；
4. ④G5 尾段 FUN_6f771125 体与逐点坐标→累积变换产品管线（基矩阵显式输入定谳）；
5. ⑤缺省装载体 0x6fb66248 21 型锚语义（居中机制面）。

## 号位

开工（HEAD=4b9897d1 末节 R175）初认 R176；班中 R176（BLIGHT-W4）/R177（TIMER-EV3 14e5c483）相继先落库，blob 构造前重读 HEAD=14e5c483 末节=177 核定，让号实取 **R178**。

## 证据 ID / 资源依赖

- 消费面：docs/evidence/e0333.md 增补（HUD-EV7，R172）＋消费注记九（HUD-W8，R175）＋EV6/EV5 交叉。
- 摘要：evidence/summaries/e0333h-hud-ev7-static.txt（sha256 b92597f2…）、e0333h-hud-ev7-emu.txt（sha256 ebf46441…）。
- 在库 raw／交叉：e0335（槽域）、e0244（槽10 基座）、e0313 增补（FHDRV-EV2/3）、e0255（FUN_6f771125 沿留源）、e0333a（308 钉）。
- 探针配方先例：evidence/parsers/probe_e0333h_hud_ev7_static.py（函数边界判定沿 probe_e0250e_bodies.py 规则）。
- REA 桥（开工判活＝热、队列 0）：FUN_6f3655d0 伪码辅助（job 小而准随 open_binary）。

## 文件面（本窗）

- docs/evidence/e0333.md（增补（HUD-EV8）节；HUD-W8/R172 已收班＝面空闲）
- evidence/parsers/probe_e0333i_hud_ev8_*.py、evidence/summaries/e0333i-hud-ev8-*.txt
- 共享三文档（EVIDENCE.md/TRACKS.md/对局台账）BLOBFILE 自 HEAD 字节构造
- .zcode/plans/battle-hud-ev8-20261208.md（本记录）

## 他窗在途（零触碰）

TIMER-EV3 取证窗（e0231.md＋e0231-timerev3-*）、BLIGHT-W4 写码窗（blight_core.rs/player_trig_geom blight 面/battle_blight_core_e0278/e0278.md）、FHDRV-EV3 写码窗（e0313.md）、Q8B-EV4 取证窗（e0319.md＋e0319q8d-ev4-*）。

## 红线

零 crates/ 触碰、零 War3.exe 启动/attach、零运行期探针；不运行阻塞型可执行程序；不写行为代码。

## 时限

本班调度 11:00 停止（用户令）——不完则按已完成面收尾提交，缺项列沿留清单。

## 验证结果

- 零桥探针 `evidence/parsers/probe_e0333i_hud_ev8_static.py` 实跑 **115/115 PASS**（两轮自纠实录＝movdqu 装载方向五则/thunk 尾跳站 0x6f0ba0fc/结果装配站 0x6f366812/FUN_6f359d40 call 站 0x6f359d44/entry0 jmp 站 0x6f08edd4/重复钉删一则）；摘要 `evidence/summaries/e0333i-hud-ev8-static.txt`（18,745 B）--write 双跑同 sha256 `7cfe1049591ba1051019c51fb1e0f476d13386e5c114bbec74f5f223809c3769`＋--check MATCH。
- REA 伪码 job `e0333i-hud-ev8-decomp` 11/11 成功（batch_decompile 11 体；spool out-20261208015015-decomp-p3t0.json）＝在档函数复读非新取证面；零 REA 取证 job。
- evidence_index_format 主目录实跑＝提交后全绿（读数见提交块）；**全量未跑（多窗口令 2026-12-05；纯取证窗零 crates/ 触碰无测试面）**。
- 五件沿留全数定谳（无缺项）；沿留移交清单见 e0333.md 增补（HUD-EV8）节末条。

## 收班

- 提交＝window_stage commit（e0333.md 直列＋三共享文档 BLOBFILE 自 HEAD=14e5c483 字节构造：EVIDENCE +45 B/TRACKS +497 B/台账 +4,393 B；锚唯一预验＋CR 守恒：EVIDENCE/TRACKS 恰 1、台账 0）＋提交后 git diff HEAD~1 HEAD 三文档他窗段落存在性核对＋push。
- 时限注记＝11:00 停止令：五件取证于时限内全数闭合，账目提交紧随收尾。
