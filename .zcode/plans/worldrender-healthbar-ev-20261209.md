# HEALTHBAR-EV 世界渲染线纯取证窗（世界渲染台账 w44 第53轮；2026-12-10 开窗）

## 目标

清账 `docs/evidence/e0264.md` 两项长期沿留（定位型取证）：

1. **未决① 世界血条渲染发射体**（分段着色/受击暂显/显示条件）——在档候选：
   - 两处理器表 0x6fa0ab38/0x6fa0b338（各 20 槽、槽9=安装体 FUN_6f05e61b0）＝「两态类」绘制臂定位；
   - CImage 域色槽族 FUN_6f73c7c0（[ctx+0x2cc+handle×160+0x48]，stride 0xa0）；
   - 谓词族锚＝血条谓词 FUN_6f05f3680（可见门→life_frac vs [0x6fb593f4]=0.6 三帧防抖→race 字母门→+0x5c&0x40000000 门→vs 0x6fb593d8=0.3→vt+0x12c/+0x130 安全比→state+0x10 显旗）、受击暂显防抖 FUN_6f05e3e10（+0x158 计数≥3 隐藏）；
   - healthbars 读站下游 FUN_6f36c240→FUN_6f364c30([CGameUI+0x3bc])+0x620 列表→FUN_6f37a400 逐元素已判非血条绘制（闪选圈域）；
   - HPBarConsole 9/ManaBarConsole 9 语料钉值在档（e0264 探针 G 组）。
2. **未决③ GEOA 顶点色施加体**——模型走查缓存宿主 FUN_6f748610 体级已复核无 GEOA 施加；候选＝FUN_6f749a00/FUN_6f749c10 构建带内层与材质层带（E-0235 刀8 域 [+0x18 alpha][+0x34 flags][+0x50..+0x58 color][+0x5c geosetId]）；入口指针（UANIM-EV2）＝绘制入口 FUN_6f182300 尾段→FUN_6f1ab240→FUN_6f12f0a0（带渲染体）→FUN_6f12f4c0（旗位选路）。
3. **顺路面**：未决④ 玩家→TeamColor 索引解析站上游（FUN_6f76f510→FUN_6f73c7c0 上色链）——已由 UPRES-EV2 Q3 全闭（e0264.md 增补二 Q3：FUN_6f324c90/6f31f0d0/6f339390 定谳），无余面，本窗零重复。

## 号位

- 开窗 HEAD＝063c7af4（git rev-parse 实读吻合任务书）。
- 世界渲染台账末节实读：第 52 轮＝PRE2-RES-EV（在途认领，其任务计划档 `.zcode/plans/worldrender-pre2-res-ev-20261209.md` 未跟踪在途）→ **本窗认领第 53 轮**。提交前重读台账末节再核定。

## 证据 ID 与依赖

- 承接：E-0264（本窗增补对象；未决①③）、E-0333 Q4/未决①（血条线索链与指针）、E-0235 刀8/未决16（GEOA 域记录与 CliffGeoset 带边界）、E-0300 增补（SPLAT-EV）（0xa0 叠层槽系统/绘制流/渲染 ctx+0x2cc 槽族）、e0264b/e0264c/e0264d/splat-ev 摘要（既有探针读数，命中即引）。
- 资源：testdata/WarcraftIIIFrozenThrone/Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a（开工 certutil/python 双通道实测吻合）；四档基线 MPQ（HPBar/ManaBar 语料清点用）。
- REA：桥冷（驱动未运行、队列 10 件含探针计数）——**不预热不投 job**，全程零桥 capstone/uc_emu32 通道（先例＝SPLAT-EV/SELVIS-EV/FHDRV-EV6/PLAT-EV1/MENU-E0165-EV）。

## 本窗文件面（只触以下）

- `docs/evidence/e0264.md`（增补节＝本窗取证面）
- `docs/evidence/e0333.md`（收口注记，开工实读 git status：当前无他窗在途改动，可触）
- `docs/evidence/e0235.md`（收口注记，同上实读：当前无他窗在途改动，可触；若未决③涉及面确需注记）
- `.zcode/plans/worldrender-parity-ledger.md`（第53轮节；BLOBFILE 自提交时 HEAD 构造——PRE2-RES-EV 在途共享）
- `docs/TRACKS.md`（台账末节索引渲染行首段前置；BLOBFILE）
- `docs/EVIDENCE.md`（E-0264 行增补/开发 token；涉 E-0333/E-0235 则同行 token；BLOBFILE）
- `evidence/parsers/probe_e0264e_healthbar_ev*.py`、`evidence/summaries/e0264e-*.txt`
- 本任务记录

## 他窗在途件（零触碰零卷入）

git status 开窗实读在途：`glue/{evtrt/timers,maplist,teamsetup}.rs`、`menuflow/lan/{lmjoin_summary,teamsetup_ui}.rs`、`world_entry*`/`image_splat.rs`/`battle_fx_env_e0313b|e.rs`/`world_entry_fxhost_e0231_e0313.rs`/`frame_host_gate.rs`/`world_entry_frame_host_gate_e0313.rs`、`docs/evidence/{e0278,e0279,e0313,e0326,e0336}.md`、battle 台账、audio 台账、worldrender 台账（PRE2-RES-EV 在途写其 R52 节）、`audio-ev4-20261209.md`/`battle-fhdecal-w-20261209.md`/`battle-fhhost-w-20261209.md`/`worldrender-pre2-res-ev-20261209.md` 任务记录。尤其 e0326 归 PRE2-RES-EV、e0325 归 CHATWRAP-EV（如出现）、e0336 归对局动画窗——零触碰。

## 未决项

- （开工时）血条绘制臂/GEOA 施加体定位状态见上；取证结果落「实现范围」节。
- `[0x6fb593f4]`（0.6f）运行期写方＝在档零写方双通道（e0264 增补①）维持，本窗不重跑。

## 验证（收班回填）

- 探针：`evidence/parsers/probe_e0264e_healthbar_ev.py`（sha256 `f04eecdd2878517e8007e4d5b05535badab2e993cc7faf2638dcf1d2b537d90d`）**69/69 PASS**（首跑 65/69，修 4 处断言形：构造站 push 0xc8＝imm32 形 68 c8 00 00 00、capstone 渲染 0xffffffff 非 −1、jmp rel32 基址＝下一指令、有符号 rel32 解包；修后全绿）；摘要 `evidence/summaries/e0264e-healthbar-ev.txt`（sha256 `723d7518f8691d704599ccff8acc0a064195294f1fdae9216330f9f5b8d77d3f`，4255B）`--write`/`--check` 逐字节一致＋独立二次 `--write` 逐字节比对＝双跑同哈希。
- evidence_index_format：待跑（登记后）。
- 全量未跑（多窗口令 2026-12-05）。

## 过程注记（坑与裁决）

- **任务书锚形转录勘误**：任务书把增补（UPRES-EV）短形 FUN_5f3680/FUN_5e61b0/FUN_5e3e10 展开为 0x6f05f3680/0x6f05e61b0/0x6f05e3e10——真 VA＝0x6f5f3680/0x6f5e61b0/0x6f5e3e10（0x6f5x 带）。两处理器表槽9 表值=0x6f5e61b0 与「安装体」同一性为机械证；e0264.md 增补五已登记（原增补①短形读数本身正确）。
- **e0264.md 追加事故与修复**：长中文增补走 Git Bash heredoc 被截断（33/90 行，UTF-8 字节无损；[[war3rs-long-write-chunking]] 同族坑第三形态：heredoc 追加也截）；修复＝从 `git show HEAD:` 整档重建＋Write 工具刮削区文本拼接（python 字节级写出，LF 守恒）；终态 diff＝51 插入 0 删除。
- **登记通道**：e0264.md/e0333.md（本窗独占文件面，开工实读无他窗在途）直改工作树＋diff 复核；EVIDENCE.md/TRACKS.md/worldrender 台账（共享，PRE2-RES-EV 在途写台账 R52 节）＝BLOBFILE 自提交时 HEAD 字节构造（CR 守恒＋锚断言）。

## 红线

零 War3.exe 启动/attach、零运行期探针（进程内存类）、零视觉判读/OCR、零 crates/ 触碰、零新 E-ID（增补落 E-0264，涉面注记落既档）、零 REA job（桥冷不预热）。
