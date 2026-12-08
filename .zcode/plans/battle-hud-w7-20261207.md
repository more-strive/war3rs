# HUD-W7 纯消费写码窗（对局台账 R167 认领；2026-12-07 开工）

## 目标

逐件消费 `docs/evidence/e0333.md`「增补（HUD-EV6，R164，提交 4574cfc7）」交付的落码契约 **F1–F5**（五件全量）：

- **F1 变换 ctx**：FUN_6f1ad140/6f1ad1e0/6f1ac280/6f1ad3f0/6f1abac0 五体＋FUN_6f0d2370 头段四体序＝`viewport_poly` 的 FnMut 闭包可换真转录。验收＝e0333g 摘要 §2。
- **F2 派发链**：minimap vt 槽族表＋槽4 fire→FUN_6f0562e0＋按下体全站＋路由器六码表＝产品 minimap 事件链建模接口。验收＝摘要 §4。
- **F3 成本槽**：FUN_6f3aea90 四成本核（旗 +0x164..+0x170 全集）＋接收者 CCommandBar+0x58c/90/94/98＝tooltip 成本行模型；K13 伪锚勘正随消费窗翻面。验收＝摘要 §5。
- **F4 'AUnP'**：FUN_6f471b90 体级＝升级进度施加臂；AGILE 类型树 'AInP'→'AUnP'。验收＝摘要 §6。
- **F5 E-0209**：FUN_6f1cc390 12 槽种族重算＋FUN_6f354240 动态写＝玩家槽种族域模型；CGameWar3 slot5 apply 体＋0x6fbe5da4 查询宿主＝皮肤域模型补全。验收＝摘要 §7。

此前 EV5→R156（HUD-W6）已消费 K11/E4/E6 面——沿守不重做。

## 证据 ID 与资源/REA 依赖

- 主锚：`docs/evidence/e0333.md` 增补（HUD-EV6）节（工作树直读）＋`evidence/summaries/e0333g-hud-ev6-static.txt`（sha256 `04083f2ab88f2d58ec3a835fbd77c2073fe67cbeff6a1d68f403d3dff0e19504`，与登记一致）＋`evidence/parsers/probe_e0333g_hud_ev6_static.py`。
- 查库命中即引（零重复取证）：E-0333 全档（EV3 Q4/EV5 A–H/消费注记七）＋E-0303（FUN_6f0d0a80 expand 全式）＋E-0300 增补八/E-0268（FUN_6f1ab770 行主序乘式）＋E-0271＋E-0216＋E-0328（'AUnP' K-6）＋E-0239/E-0231（AGILE/FUN_6f0308c0）＋E-0308（FindAbility=FUN_6f46f440）＋E-0209＋E-0183＋E-0147/E-0134/E-0124＋E-0244＋E-0094＋E-0255。
- 产品现承载：`game_hud/minimap.rs`＋`minimap/viewport_poly.rs`（HUD-W3 转录级）＋`minimap/base_matrix.rs`（HUD-W2 C4–C5）＋`resources/tooltip_frame.rs`（V1–V6 三成本链）＋`world_runtime/misc_ui_flow/tech_upgrade.rs`（K-6 钳位）＋`assetreg.rs`（E-0147 安装器面）＋`bin/game_client/session_hud.rs`（R140/R142/R156 面）。
- **转录辅助（零桥、零 job）**：Game.dll（sha256 `e04d1716…` 开工核）capstone 直读，工具在 `.local/hud-w7/`（extract_bodies.py/parse_adj.py）——消费对象=已登记 E-ID 覆盖的五体/站体；条数与钉站逐函数对拍登记摘要（34/109/371/17/19/58/308/14/111/117/82/31/106/56/46/163/75/44/235/64/6 全一致）。近路七种子 16B .rdata 直读（地址=登记 NEAR_SEED_VA；xyz 与登记三元组全对拍一致，w=1.0 为新读）。

## 实现范围

- F1 → `game_hud/minimap/transform_ctx.rs`（新）：det3 助手/引擎行列式（缺 ctx[2] 项照录）/伴随（16 元组机械表）×(1/det) 求逆/标量拷贝/expand/行主序乘/核 FUN_6f1abb40 全式/近路七种子(含 w=1)/远路八种子(含 w=±t1,±t2 修面)/真转录入口。`viewport_poly.rs` 注记更新（洞闭合）；旧 FnMut 面沿守不拆。
- F2 → `game_hud/minimap/dispatch.rs`（新）：vt 槽族表/槽4 fire→FUN_6f0562e0 接口/按下体全站/ClickEvent 构造块/路由器六码表/归一化站/世界换算（双段边插值全解码）/宿主门链。
- F3 → `game_hud/resources/command_bar.rs`（新）：四成本核（运行计数渲染槽＋旗 +0x164..+0x170 直写）/包装 FUN_6f3aec00/bar 分发 FUN_6f3b5010（双 getter 支、mode 门、成本实参序 +0x594/+0x58c/+0x590/+0x598）/K13 勘正锚（push 面=FUN_6f3ac790·14 行＋FUN_6f3b5010·14 行；FUN_6f3ac2c0 本体零槽行——产品无旧读法残留，新面直接勘正归属）。
- F4 → `world_runtime/misc_ui_flow/tech_upgrade.rs`：'AUnP' 施加臂体级（FindAbility→类型门→引用±→vt+0x2fc）＋AGILE 类型树常量（'AInP' 0x41496e50、查询壳 FUN_6f58c430 形、'AInP' 站恰 3、'AUnP' 非 .text 镜像=0）。
- F5 → `player_race.rs`（新，lib.rs 注册）：12 槽种族域重算体（清 0→观察格门→[+0x25c] 位机（bit0 置/bit6 保留形）→bit5 随机支 (rng>>30)+1∈{1..4}／查表支 5×8B 键值表（显式输入））＋FUN_6f354240 动态写面＋FUN_6f1cc520 种族→皮肤选择器（0..4 跳转表五臂＋缺省 Human）＋CGameWar3 slot5 apply 体（版本化读带全序/双事件 0x1788/0x178a/[+0x32c]=1/CGameUI 观察槽/[+0x28c]）＋皮肤域补全 → `assetreg.rs` §⑧（0x6fbe5da4 查询宿主全局/FUN_6f323b90 getter/E-0147「以新宿主+名」语义勘正翻面注记）。
- 套件 → `tests/battle_hud_e0333g.rs`（新）：EV6 摘要身份钉＋§2/§4/§5/§6/§7 机械解析钉＋F1 数值对拍（helper=det3/伴随棋盘/adj×P≈det·I/远路种子构造）＋F2/F3/F5 行为向量。

## 未决项（登记不猜）

- FUN_6f0d1e0 det 的 x87 尾（fmul/fsubr 80 位中间不落盘、fstp 单次舍入）与 f32 逐步模型的极端位型差——注记沿留（f32 逐步=产品既有口径）。
- FUN_6f0d2370 远路种子的 w=±t1/±t2 与 EV3 Q4 在档三元组读法（「前四 z=+t1」）不符——勘误候选随消费注记登记（K15 候选），归归属窗裁决。
- FUN_6f1ab770（multiply）内部=E-0300 在档 callee，不在 F1 五体；产品按在档行主序式承载（out[0..3] 逐站对拍已核）。
- 种族键值表 0x6f965bd8/bdc 五项内容、皮肤名指针 0x6f965e98..b8＝.data 运行期值＝显式输入（登记地址不取值）。
- FUN_6f3655d0（1403 条命令卡总控）、FUN_6f0562e0（中心分发核）、FUN_6f0e2df0/6f350a70/6f350ed0/6f3b3020、slot5 apply 读带原语族（FUN_6f04d4f0/420/490/460/6f1b8ba0/6f1b8840/6f1b8930/6f1b89b0/6f1b8c80/6f1b8d80/6f1b8b30/6f1b86c0/6f1c1040/6f2f20e0）＝依赖接口/显式输入沿留。
- R164 沿留（Draw 执行台化 837 条 emu 专项窗／FUN_6f0d3370 孤儿运行期进入面等）＝取证域沿留不属本窗。

## 验证结果

- **新套件 `battle_hud_e0333g` 21/21**（EV6 摘要 LF sha256 身份钉＋§2/§4/§5/§6/§7 机械解析钉＋F1 整数精确对拍（det3/伴随棋盘/adj×M=det·I/恒等链端到端/远路种子构造）＋F2 路由六码表逐码对拍摘要抽取＋按下体决策链/事件块/双段边插值向量＋F3 旗打包/包装/bar 路由/K13 钉＋F4 施加臂/K-6 沿守＋F5 种族位机/随机支位域/选择器臂/版本门/皮肤域锚）。首跑 14 过 7 红＝测试侧自纠六则如实（swap 同列不变号、bilinear z 分量算错、kernel 期望用行主序读法〔引擎=EV5 H③ 列主序 r+4c〕、host_gate 向量 y=2.0 超阈、两处解析钉文案、路由码 0x1a0064 分组误写 0x0001_a064〔产品 ROUTES 表同误同修〕）——修正后 21/21。
- **同域回归 22 套件全绿 EXIT=0**：battle_hud_e0333 28／e0333b 12／e0333b_pins 0／e0333c 16／e0333d 18／e0333e 15／e0333f 12／game_hud_session_e0255 6／battle_misc_ui_flow_e0328 32／assetreg_e0157 6／assetreg_e0159 11／assetreg_e0160 8／assetflow_e0157 9／game_hud_e0209 8／mousehit_e0244 4／frameui_e0216 6／frameui_slotquad_e0222 2／frameui_texture_e0223 9／game_hud_render_e0209 2／game_hud_world_e0209 3／render_frame3d 11／hudframes_e0209 13。
- **lib 单测 `game_hud::`＋`minimap::` 过滤 19/19**。
- `cargo check -p war3 --all-targets` EXIT=0（触及件零新警告；首跑两则当轮修＝det_engine 闭包 mut、player_race 常量名 non_upper_case 豁免）。lib 全量警告 155 处均为既有他域件（menuflow/mpq/ai/unit_anim 等他窗在途域），零归属本窗。
- rustfmt 十一触及件全过幂等（新件纯 LF；既有件 minimap.rs/viewport_poly.rs/resources.rs CRLF 保持、assetreg.rs/lib.rs/tech_upgrade.rs LF 保持；git diff 复核仅本窗增量）。
- **聚焦口径，全量未跑（多窗口令 2026-12-05）**。LNK1104 三次＝`--no-run` 循环一轮收敛（他窗共享 target 并发，逐轮名单浮动）。
- 主目录他窗在途件（menuflow/mpq/ai/unit_anim/glue-evtrt/e0333.md EV7 段/台账陈旧基等）零触碰零卷入。

## 号位史

开工 HEAD=87d87cb1（台账末节 R166，BLIGHT-EV3）初认 R167；班中 R167（BLIGHT-W3 d9025477）/R168（Q8B-EV3 e277281a）/R169（TIMER-W3 3668cb06）三窗相继先落保号、HEAD 前移 3668cb06，本窗让号实取 **R170**（blob 构造前重读 HEAD=3668cb06 末节=169 核定；认领未落任何提交＝让号干净）。

## 提交与共享文档对账（提交后终态）

- 主提交 **bfe7f4290447**（16 文件；基 HEAD=3668cb06，push 3668cb06..bfe7f429 fast-forward）；evidence_index_format 提交后实跑 **5/5 EXIT=0**（EVIDENCE E-0333 行 token 段 49 字≤50 机械锁）。
- 四共享文档提交后逐行核（git diff HEAD~1 HEAD）：e0333.md +13/−0 行（消费注记八纯增、他窗段零删除、CR 0→0）；EVIDENCE.md −1/+1 行（E-0333 行 token 内插、CR 1→1 守恒）；TRACKS.md −1/+1 行（TR-BATTLE ⓪ R170 头插 newest-first、⓪ R169/R168/R167 段全在、CR 1→1）；台账 +15/−0 行（R170 节追加、R167/R168/R169 节全在、CR 0→0）。
- 工作树共享件零触碰（SKIP-WORKTREE-SYNC 四条如实：e0333.md EV7 在途段、台账陈旧基等他窗状态原样保留）。
