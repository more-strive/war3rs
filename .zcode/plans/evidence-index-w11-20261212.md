# EVIDENCE-INDEX-W11 欠行补登窗（2026-12-12）

## 目标

续 INDEX-W10 a914b86f 基线的 EVIDENCE.md 索引欠行补登＋TRACKS.md 台账指针同步；纯登记面（零 REA job、零新 E-ID、零 crates 触碰、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台）。

## 开工对账

- 动前 sha256sum 实跑一致：War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`；哨兵 clean；开工 HEAD 13ded9f5（WSIM-EV15 已收班落库）。
- 任务书「已知欠」清单（battle R256 WSIM-EV13／R257 WSIM-W12／R258 WSIM-EV14／R259 CAM-TWEEN／R260 CAM-NOISE、menu R210 MENU-EV24／R209 MENU-W13 核查项）经盘面逐行实读：R256/R257/R258/R259/R210/R209 六项 token 已全部由 W10（a914b86f）登记在行（E-0250 增补十/十一、E-0256 增补十/十一＋注记五/六/七、E-0261 清账注记三/对账注记＋注记二/四/五、E-0340 增补四/五＋注记二/三/四、E-0219 增补四/五＋注记一/二、E-0323 消费注记四、E-0341 EV4）＝任务书快照陈旧，按「以盘面 diff 实际为准」重收敛。

## 欠行清单（盘面 diff 实收五格）

W10 自报 sweep 点＝37b8758f（「其后再落库窗 token 归下一登记窗」），加 W10 两笔漏登：

| commit | 刀 | 缺 token |
|---|---|---|
| 470e9169（12-12 16:44） | E-0313EV9 取证窗（render 台账第74轮） | E-0313 增补列缺 SPLAT-STRIP-EV9（W10 已同步 TRACKS L55＝见到过该轮＝sweep 漏登） |
| c6a80dff（12-12 17:09） | SPLAT-STRIP-W12 消费窗（第75轮） | E-0313 开发列缺 消费·注记廿六 |
| e08c19ed | CAM-NOISE R260 | E-0323 开发列缺 消费注记五（W10 sweep 点后落库） |
| f9728625 | MENU-W14 R211 | E-0341 开发列缺 消费注记四 |
| 13ded9f5 | WSIM-EV15 R261 | E-0340 增补列缺 增补六；E-0250 增补列缺 增补十二 |

不登记：4dfb753a BIN-TEST-FIX-W（纯测试面零 evidence 档）；班中新现身在途窗证据件（`evidence/jobs/e0313w-splatstrip-ev10-a.json`、`evidence/jobs/job-cam-ev3-b1.json`＋两 raw，工作树未跟踪）＝零档面改动未收班，按令勿预登，token 归其收班窗/下一登记窗。

## 补登内容（7 ops＝5 行）

1. E-0313：开发＋`SPLAT-STRIP-W12 消费·注记廿六（12-12）`；增补＋`SPLAT-STRIP-EV9（12-12）`（EV2 同形裸 token 先例「SPLAT-STRIP-EV2（12-10）」）
2. E-0323：开发＋`CAM-NOISE 消费注记五（12-12）`＝95→超限（112），按登记格式规则迁最早段「LAN-START-W 消费注记二（12-11）」原文入 e0323.md 文件尾新节「索引行迁移（2026-12-12 EVIDENCE-INDEX-W11 迁段）」（+5 行 368B 纯 LF 追加，枚举起首段恒留），格内＋`余见档`
3. E-0340：增补＋`增补六 WSIM-EV15（12-12）`
4. E-0341：开发＋`MENU-W14 消费注记四`
5. E-0250：增补＋`增补十二 WSIM-EV15（12-12）`

补后格读数全在限：E-0313 83/159·E-0323 97/108·E-0340 82/123·E-0341 69/36·E-0250 90/151。

## 裁定注记（两笔）

- e0340.md 增补六拟议行提「开发列追加『WSIM-EV15 消费（12-12）』」＝**不采纳**：WSIM-EV15 系纯取证窗（零 crates 零消费边；e0340.md 无 EV15 消费注记节），开发列只能引自详情档已显式记录的落码与消费边（登记格式纪律「不得推断」）；只落增补列 token。拟议「增补六 R261」取 **「增补六 WSIM-EV15」** 形＝与邻 token（增补四 WSIM-EV13／增补五 WSIM-EV14）命名一致；R261 台账号在 battle 台账与 tr-battle「已取证」行可溯。
- tr-battle.md 前沿行现读仍 R258（WSIM-EV15 只追加「已取证」行未重写前沿行）＝TRACKS L45 括注照实现读同步并记重写欠账归对局线归属窗；tr-battle.md 本窗零触碰（不在允许触碰面）。

## TRACKS.md 同步（3 行）

- L53 菜单台账末节 R210→**R211**（MENU-W14 摘句；R210 MENU-EV24 随注）
- L54 对局台账末节 R260→**R261**（WSIM-EV15 摘句；R260 WSIM-W13·CAM-NOISE＋R259 CAM-TWEEN 随注）
- L45 TR-BATTLE 总览括注：前沿行现读仍 R258＝照实；＋R261「已取证」行注记＋前沿行重写欠账归属
- L55 render 第75轮／L56 音频轮 27／「装载 R204」无独立行＝台账真身现读一致＝零动作

## 验证（定向；全量未跑〔多窗口令 2026-12-05；纯登记窗零 crates 故 cargo check 不适用〕）

- `cargo test -p war3 --test evidence_index_format --no-run` EXIT=0（1.72s；工具链 D:/c-migrated 口径）；exe 拷 `%LOCALAPPDATA%\Temp\evidx-w11-20261212\` 执行 cwd=项目根＝**6 passed 0 failed**
- 行尾守恒：EVIDENCE.md 398 CRLF／loneCR 0／loneLF 0（i/crlf w/crlf 守卫⑤直通）；TRACKS.md 77 CRLF／lone 0；e0323.md 纯 LF 316→321（i/lf w/lf 保持）
- numstat＝EVIDENCE 5/5·TRACKS 3/3·e0323 5/0＝零异常删除
- token 可追溯断言（补丁脚本内置，apply 前全过）：e0313 SPLAT-STRIP-EV9/消费注记廿六、e0323 消费注记五、e0340 增补六、e0250 增补十二、e0341 消费注记四 全部在档命中

## 账目

- docs/EVIDENCE.md（5 行 7 ops 整行内嵌替换；行数/表结构/索引头 339 计数不变）
- docs/TRACKS.md（3 行）
- docs/evidence/e0323.md（迁移承接节纯追加 368B）
- .zcode/plans/evidence-index-w11-20261212.md（本记录，LF）
- 补丁脚本留 .local/evidx-w11/ 不入仓（W6..W10 同配方）

## 沿留移交

- E-0313 增补列 159/160 新贴顶（下一 token 触发迁段）；E-0323 开发列 97/100
- tr-battle.md 前沿行重写欠账（R258→R261）＝对局线归属窗
- 在途窗 token：E-0313EV10／CAM-EV3 系（job 件已现身共享目录，零档面）＝归其收班窗或下一登记窗
- 他窗在途件（cam-finish-brief 未跟踪件＋evidence 在途 job/raw）零触碰零卷入
