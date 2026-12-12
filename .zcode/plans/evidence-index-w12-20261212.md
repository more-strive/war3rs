# EVIDENCE-INDEX-W12 任务记录（2026-12-12，纯登记面窗）

## 目标

EVIDENCE 索引欠行补登（续 INDEX-W11 847896a3 基线）：以盘面 diff 为准逐线对照台账/详情档末节与 `docs/EVIDENCE.md` 索引现状，按两级登记格式与字数纪律补登欠行 token；`docs/TRACKS.md` 总览指针行按台账真身现读同步。零 REA job、零新 E-ID、零 crates/ 触碰、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。

## 开工对账

- 动前 sha256sum 实跑一致：War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`；哨兵 clean。
- 任务书快照 HEAD=0778694d；班中并行窗两笔落库均零卷入、其中一笔纳入补登（见下）：97c07340（CAM-FINISH 补登 R265：e0323.md 消费注记六号位订正，无新节）、61dcd7ed（WSIM-EV16 收班 R266：e0340 增补七＋e0250 增补十三，索引 token 显式移交收班窗＝按「以盘面 diff 为准」纳入本窗补丁二）。

## 欠行清单（盘面 diff 定谳；847896a3..现 HEAD 触及 docs/evidence/ 共 10 档）

任务书已知欠项中 **R257 WSIM-W12（3793a768）/R258 WSIM-EV14（ca64916b）五档 token、R259 CAM-TWEEN／R260 CAM-NOISE（d45257e0/e08c19ed）E-0323 token、menu 线 R210/R211（MENU-EV24/MENU-W14，d57f9c56）E-0341 token 均已在 INDEX-W11 基线内登记＝零欠**；实际欠行＝以下八笔＋EV16 一笔：

1. **WSIM-W14（R262 b17c9243）五档消费注记**：E-0219 消费注记三／E-0250 消费注记十四／E-0256 消费注记八／E-0261 消费注记六／E-0340 消费注记五（五档开发列均欠）。
2. **CAM-EV3（R263 1448161d）三档增补**：E-0323 增补（八面证据洞＋落码契约〔CAM-TICK-W 消费接口〕）／E-0193 增补（CinematicPanel 显示触发源普查）／E-0209 增补⑦（控制台皮肤运行期路径定谳）（三档增补列均欠）。
3. **CAM-FINISH（R264→R265 0778694d/97c07340）**：E-0323 开发列欠 消费注记六。
4. **SPLAT-STRIP-EV10（render 第76轮 e22b3bb4）**：E-0313 增补列欠 EV10 token。
5. **SPLAT-STRIP-W13（render 第77轮 5a83510d）**：E-0313 开发列欠 消费·注记廿七。
6. **AUDIO-EV10（轮28 87d12d4f）**：E-0279 增补列欠 增补㉒。
7. **AUDIO-W12（轮29 677594c0）**：E-0279 开发列欠 消费注记十三、增补列欠 勘误注记二。
8. **WSIM-EV16（R266 61dcd7ed，班中收班）**：E-0340 增补列欠 增补七、E-0250 增补列欠 增补十三。

## 补登内容（docs/EVIDENCE.md 10 行改写，20 token 新增＋5 处近顶格裸 token 压缩）

- E-0219/E-0256/E-0261/E-0340 开发列各追加 `WSIM-W14 消费注记三/八/六/五`（沿 W13 段裸形式）；E-0250 开发列 `WSIM-W11/W12/W13 消费（注记十一/十二/十三）` 压缩为 `WSIM-W11–W14 消费（注记十一–十四）`（90→79 字）。
- E-0323 开发列 `CAM-TWEEN…四/CAM-NOISE…五` 两段合并扩展为 `CAM-TWEEN/CAM-NOISE/CAM-FINISH 消费注记四–六（12-12）`（单段恰 45 字合规；整格维持 97≤100）；增补列追加 `CAM-EV3 增补八面证据洞＋落码契约（12-12）`（108→136≤160）。
- E-0193 增补列追加 `CAM-EV3增补·显示触发源（12-12）`（126→149）；E-0209 增补列追加裸 token `CAM-EV3增补⑦`（143→153）。
- E-0279 开发列 `AUDIO-W7-W11消费注记八-十二` 顺延为 `AUDIO-W7-W12消费注记八-十三`；增补列 `AUDIO-EV4/EV5/EV6/EV7/EV8 五段` 压缩为 `AUDIO-EV4–EV8增补⑯-⑳` 后追加 `AUDIO-EV10增补㉒`＋`AUDIO-W12勘误注记二`（136→119）。
- E-0313 开发列 W9/W12 去日期后追加 `SPLAT-STRIP-W13 消费·注记廿七`（83→93）；增补列 EV2/EV6/EV8 去日期、EV7 压缩「前驱体·安装体·42槽（12-11）」后追加 `SPLAT-STRIP-EV10（12-12）`（159→145；压缩句细节均在 e0313.md 增补节在档，符合「超标内容先入档再回填短指针」）。
- E-0340 增补列追加 `增补七 WSIM-EV16（12-12）`（123→144）；E-0250 增补列 `增补十/十一/十二` 三段压缩为 `增补十–十二 WSIM-EV13–15（12-12）` 后追加 `增补十三 WSIM-EV16（12-12）`（151→149）。
- 索引头计数（339 条）不变＝零新增行零删行；状态列零触碰。

## docs/TRACKS.md 同步（台账末节索引 3 行）

- 对局行 R261→**R265**（以台账真身现读为准：任务书拟 R264 已被 97c07340 改号 R265＝CAM-FINISH-W 号位订正＋账目节补登笔；R264 CAM-TICK／R263 CAM-EV3／R262 WSIM-W14 随注）。
- 世界渲染行 第75轮→**第77轮**（SPLAT-STRIP-W13 EV10 定谳面消费对齐窗；第76轮 EV10 取证随注）。
- 音频行 轮27→**轮29**（AUDIO-W12 增补㉒ 消费窗；轮28 AUDIO-EV10 随注）。
- 菜单行 R211 已现行＝零触碰；「装载 R204」＝LOADCHAIN-EV5（E-0338 增补 EV5）系菜单台账内 R204 装载链轮，菜单行现行 R211 已覆盖＝零改动。
- TR-BATTLE 总览行前沿 cell「前沿行现读仍 R258·重写欠账归对局线归属窗」经核仍为真（tr-battle「前沿与下一入口」行未重写，round 行已至 R266）＝零触碰。

## 证据 ID／依赖

零新证据、零 REA job；全部 token 引自已收班详情档现文：e0219（消费注记三）/e0250（消费注记十四、增补十三）/e0256（消费注记八）/e0261（消费注记六）/e0340（消费注记五、增补七）/e0323（CAM-EV3 增补节、消费注记六）/e0193（CAM-EV3 增补节）/e0209（增补⑦）/e0279（增补㉒①-③、消费注记十三、勘误注记二）/e0313（EV10 增补节、消费注记廿七）；台账真身＝battle R265/R266、worldrender 第77轮、audio 轮29、menu R211。

## 未决项／移交

- P3-GLUE-W（e0270/e0271/tr-glue）与 fdf/cframe＋game_hud＋frameui 控制台皮肤续刀窗仍为**在途未收班** M 件＝其证据档欠行归下一登记窗（任务书「未收班刀勿预登」纪律维持）。
- tr-battle「前沿与下一入口」行重写欠账（现读仍 R258）归对局线归属窗原样。
- 压缩省略的索引短语细节（E-0313 EV7「slot3归属·407B·4CC」、E-0279 EV2「SNDX」、各去日期 token 的日期）均在对应详情档在档，零事实丢失。

## 验证结果（定向；全量未跑〔多窗口令 2026-12-05〕）

- `cargo test -p war3 --test evidence_index_format` 实跑全绿：主树构建 EXIT=0（0.68s）→ 测试 exe 拷 `%LOCALAPPDATA%\Temp\evidence-index-w12-20261212\` 实跑 **6/6 passed, 0 failed**（补丁一后、补丁二后各实跑一轮，均 6/6）。
- 字数纪律终测（measure 脚本全行量测）：开发列整格 ≤98/100、增补列整格 ≤159/160、单段 ≤45/50，全部合规（回归测试锁死同值）。
- 行尾守恒双查：docs/EVIDENCE.md 398 CRLF／0 LF-only／0 bare CR；docs/TRACKS.md 77 CRLF／0/0（补丁前后各查一次，纯 CRLF 保形）。
- numstat：docs/EVIDENCE.md 10/10（10 行改写＝补丁一 10 行；补丁二复触及其中 E-0250/E-0340 两行）、docs/TRACKS.md 3/3。
- 纯文档窗无 crates 触碰＝cargo check 触及面不适用；rustfmt 不适用（零 .rs 触碰）。

## 账目

docs/EVIDENCE.md（10 行欠行补登）＋docs/TRACKS.md（台账末节索引 3 行）＋本任务记录（新件 LF）。补丁脚本（measure/eol/patch×3）留 `.local/evidence-index-w12/` 不入仓。共享文件纪律：blob 以 commit 落位前一刻 HEAD 重造（window_stage 守卫），提交前重核 HEAD 与他窗触及。
