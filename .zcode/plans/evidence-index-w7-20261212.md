# EVIDENCE-INDEX-W7 任务记录（2026-12-12，纯登记面收班窗）

## 目标

欠行补登（续 EVIDENCE-INDEX-W6 4782072f 基线）：diff 欠行清单→按登记格式两级格式与字数纪律补登
docs/EVIDENCE.md 索引 token→docs/TRACKS.md 总览指针行同步→回归锁 evidence_index_format 实跑全绿。
零 REA job、零新 E-ID、零 crates/ 触碰、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。

## 基线核验与开工对账

- 哈希动前 sha256sum 实跑一致：War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`。
- 哨兵 clean（开工 HEAD `cf820db7`＝WSIM-W10 已收班，计入欠行范围）。
- diff 基线 `4782072f..HEAD` 收敛为三窗五档（`git diff --numstat` 实跑）：
  - `e18adccc` DOTA-START-W（菜单台账 R202）：e0271.md +20／e0338.md +26；
  - `ba38585d` AUDIO-EV9（音频台账轮 26）：e0279.md +25；
  - `cf820db7` WSIM-W10（对局台账 R251）：e0340.md +11／e0247.md +6。
- **任务书「已知欠 R249 WSIM-W9〔E-0231 消费注记八〕」陈旧项校正**：e0231.md 不在 diff 内＝W6 已按盘面
  登记（E-0231 开发列现文「WSIM-W/W2–W9＋GAME-TICK-W 消费落码」，实读核对），零重复登记。
- TRACKS 指针以台账真身现读为准：battle-parity-ledger 末节 R251、audio-asset-ledger 末节轮 26、
  menu-parity-ledger 末节 R202（逐节头实读）；轨道档前沿行（tr-battle L61／tr-audio／tr-glue）已由各窗
  自记＝本窗零触碰。
- 在途未收班刀（AUDIO-W11／MENU-EV22 等；盘面 render walk·mod／tick_exec state.rs M 件＋
  plan-sess／evidence/raw ev22a·b 未跟踪件）token 勿预登＝本窗零触碰零卷入。

## 欠行清单与补登（一次写对）

docs/EVIDENCE.md 五行整行替换（11 处补丁；「近顶」＝裸 token 压缩后再加段，压缩内容标签均在详情档可溯）：

| 行 | E-ID | 列 | 改动 | 格读数 |
|---|---|---|---|---|
| 278 | E-0247 | 增补 | ＋`WSIM-W10勘误注记二（12-12）`（cf820db7 R251）；压缩两段＝`增补三K-1终裁（勘0.1f）`→`增补三K-1终裁`（勘0.1f 在 e0247.md 增补三 K-1）、`WSIM-W7 勘误注记一＝36B→满写窗 0x2C（12-12）`→`WSIM-W7勘误注记一（12-12）`（36B→0x2C 在勘误注记一） | 增补 155→155/160 |
| 302 | E-0271 | 开发 | ＋`DOTA-START-W 消费注记三`（e18adccc R202） | 开发 59→78/100 |
| 310 | E-0279 | 增补 | ＋`AUDIO-EV9增补㉑`（ba38585d 轮26）；压缩三段＝⑱SM控制台族／⑲SM原语X槽／⑳X值语义→裸 token（均在 e0279.md 增补节头在档） | 增补 154→151/160 |
| 368 | E-0338 | 开发＋增补 | 开发＋`DOTA-START-W 消费注记`（R202）；增补＋`DOTA-START-W勘误候选`（G2 0x6f2bd9a3「真发送」vs 注册读法，归本档归属窗裁定） | 开发 73→91/100；增补 70→87/160 |
| 370 | E-0340 | 开发 | `未开发（…）`→`部分（WSIM-W10 消费注记一 登记面级；0xa9/0xaa 命名面待消费；详见档）`（cf820db7 R251；纯消费注记/登记面级＝DEVCOL-WB 引用边登记同口径） | 开发 25→44/100 |

E-0231／E-0340 增补列等其余格零触碰（无新档面增补）。EVIDENCE.md 行数 397、索引头计数 338 不动。

docs/TRACKS.md 四行整行替换：

| 行 | 改动 |
|---|---|
| 45 | TR-BATTLE 总览行括注 `前沿行已按台账 R250 重写＝E-0340EV2`→`R251 重写＝WSIM-W10` |
| 53 | 菜单台账末节 R201→R202（DOTA-START-W 一句话＝台账真身 R202 节回填；R201 MENU-EV21 随注） |
| 54 | 对局台账末节 R250→R251（WSIM-W10 一句话＝真身 R251 节回填；R250 E-0340EV2 随注） |
| 56 | 音频台账末节 轮25→轮26（AUDIO-EV9 一句话＝真身轮 26 节回填；轮 25 AUDIO-W10 随注） |

## 验证结果（定向；全量未跑〔多窗口令 2026-12-05；纯登记窗零 crates 触碰故 cargo check 不适用〕）

- 补丁脚本 `.local/evidence-index-w7-20261212/patch_index_w7.py`（断言式：旧子串全档唯一命中＋整行 CRLF
  保形＋evidence_index_format.rs 同款规则预检〔列数/单段/整格/ID 序/条数/状态枚举〕）。
- 班中自检红 3 笔全自身脚本笔误，修正后 DRY-RUN PASS：
  1. 预检分段闭括号集漏半角 `)`（Rust 锁含 `)`）→E-0314 `(R84)` 深度泄漏假红「增补单段 53」——
     实为合规（Rust 锁下 40 字），脚本偏差非索引违规；
  2. 同行多补丁 `break` 截断→E-0247/E-0279 只落压缩未落加段（precheck 读数 148 佐证）；
  3. 触及行核 hit 键未剥 `| ` 锚前缀。
- `--apply` 落盘＝`git diff --numstat`＝EVIDENCE.md 5/5＋TRACKS.md 4/4（纯整行替换零增删行）。
- HEAD/WT 逐行字节比对：差异行恰 EVIDENCE.md [278,302,310,368,370]／TRACKS.md [45,53,54,56]。
- 行尾守恒双查（脚本断言＋独立 python 复核）：EVIDENCE.md 397 CRLF/bare_LF=0/lone_CR=0、
  TRACKS.md 77 CRLF/bare_LF=0/lone_CR=0（CRLF 固有 trailing-whitespace 旗走守卫⑤直通保形）。
- 回归锁实跑＝`cargo test -p war3 --test evidence_index_format --no-run` EXIT=0（增量 4.00s；
  工具链显式导出 D:/c-migrated 口径），exe 拷 `%TEMP%\evidence-index-w7\` 执行 cwd=项目根＝
  **6/6 全绿 0 failed（0.09s）**。
- 补后五格读数（脚本 precheck 输出）：E-0247 开发26/增补155·E-0271 78/78·E-0279 89/151·
  E-0338 91/87·E-0340 44/45——全在限。

## 账目

- `docs/EVIDENCE.md`（五行整行替换）＋`docs/TRACKS.md`（四行整行替换）＋
  任务记录 `.zcode/plans/evidence-index-w7-20261212.md`（新件 LF）。
- 补丁/测量脚本留 `.local/evidence-index-w7-20261212/`（不入仓，W5/W6 同配方）。
- 提交＝`scripts/window_stage.py commit`，按任务圈定三件；他窗在途件零卷入。

## 未决/沿留

- 零新增未决。
- 近顶预警（下一轮增补归属窗先按瘦身纪律迁段或裸 token 压缩）：E-0231 增补列 159/160（W6 预警维持，
  本窗未触碰）、E-0247 增补列 155/160、E-0279 增补列 151/160、E-0338 开发列 91/100。
- sweep 收敛于 HEAD=`cf820db7`；其后再落库窗 token 归下一登记窗。
