# CHATWRAP-EV 菜单线纯取证窗（2026-12-09 开工）

## 目标

清账 `docs/evidence/e0325.md` 消费注记四（CHAT-HIST2-W，R157）文尾证据洞六件（可静态/执行台范围）：

1. **洞①屏事件 9 订阅读方定位**：增补四沿留带界推进——带外 `+0x15` 其他写形（立即数／dword 覆写／间接寻址）、带外代码、虚表派发观察者实现；两已知 ctor `FUN_6f30c950@0x6f30c98d`／`FUN_6f30fbb0@0x6f30fbf1` 调用方回溯；观察者集合 `+0x664` 的注册方与 `vt+0x10` 实现体。
2. **洞②断行引擎本体与行串成串体**：`FUN_6f17fc20` 本体、`FUN_6f0ceea0`／`FUN_6f120634`／`FUN_6f0cef10` 组合、单行暂存上限 `0x200` 截断语义、勘误候选①「测宽 vs |c 末色探针」裁定、CJK 硬切路径（`DAT_6fbbd35c=1`，E-0224④ 非 CJK 路径对照）。
3. **洞③ ChatScrollBar 子帧施加与滑块定位绘制面**：`+0x19c` 绑定后施加链与滑块绘制站。
4. **洞④窗口尺寸变化重断行面**：按④沿留口径复核（三标 `+0x220/+0x224/+0x228` 写方全镜像普查，尺度 setter 只清 `+0x54` 不置三标的复核）。
5. **洞⑤ SetPosition 的 `vt+0x108`／`FUN_6f0ab060` 通知绘制面**。
6. **洞⑥屏 11 `slot55` 建帧序／FDF 文本解析入口／INHERITS 分发入口执行台**（CTextArea ctor 链与 apply[24] 路径上机）。

## 开工核

- 开窗 `HEAD = 063c7af4df7e25cc1b64b3e67fe7ddce83d0e10a`（origin/main 同）；`War3.exe` sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`、`Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a` 核符（testdata\WarcraftIIIFrozenThrone\）。
- 菜单台账末节实读＝**第 157 轮**（CHAT-HIST2-W），本窗认领 **R158**（先落保号；提交前重读末节核定 R158 未被认领）。
- 零 REA job（查库＋零桥 capstone＋uc_emu32 执行台即闭合，无空洞需投 job；桥冷不预热）、零 `War3.exe` 启动/attach、零运行期探针（进程内存类）、零视觉判读/OCR、零 `crates/` 触碰、零新 E-ID（增补落 E-0325）。
- 全量未跑（多窗口令 2026-12-05）；`evidence_index_format` 登记后实跑。
- 工作树他窗在途件（`glue/{evtrt/timers,maplist,teamsetup}.rs`、`menuflow/lan/{lmjoin_summary,teamsetup_ui}.rs`、`world_entry` 系、`docs/evidence/{e0278,e0279,e0313,e0326,e0336}.md`、battle/worldrender/audio 台账、PRE2-RES-EV/AUDRES-EV4/FHDECAL-W/FHHOST-W 各自文件面）零触碰零卷入。
- `docs/evidence/e0325.md` 开工实读：不在他窗 M 清单（CHAT-HIST2-W 已收班）→ 可整档增补；提交时仍按共享档 BLOBFILE 自提交时 HEAD 字节构造。

## 查库复引（命中即引用，不重证）

- **断行引擎域**：E-0334 事实⑦全族（`FUN_6f0d8780` 五返码解析器／`FUN_6f0cf4f0` 格式化／`FUN_6f0db5c0` 适配环／`FUN_6f0db920` 测宽环／`FUN_6f17fa90`·`FUN_6f17fb90` 包装体／CJK 分支读数）；E-0224 事实④（断点偏好 `FUN_6f0d8e40` 词首站回退＋站后空白吞除＋硬断优先；`FUN_6f0d6e10` 编排）；E-0331 Q11（`FUN_6f2a2540` 外层＝串空→`FUN_6f2a2300`→`FUN_6f17fa90` 旗标 0x800→截断＋"..."）；E-0315①（`FUN_6f17fcd0` 折行计数包装）；E-0168②/E-0188③（`FUN_6f0cef10`＝`|c` 末色探针、E8 恰 1 caller=`0x6f0b66cd`∈`FUN_6f0b6520`）；e0287 增补四（Storm!#501＝stdcall 3 栈参拷贝＝`FUN_6f120634`）。
- **滚动条域**：E-0315③（`CSlider` 属性/Thumb 公式 `vt[69] 0x6f0ab140`＋slot66 `0x6f0ab550`／`FUN_6f0ab440` 鼠标反算／`FUN_6f0ab060` 发 `0x40100064` 全局事件 `0x6fb66388`、绑定 `FUN_6f0ab340`）；E-0333（虚表槽表：CSlider `vt+0x108`＝`FUN_6f0ab550` 等）；E-0325 增补三事实③（CTextArea 内嵌 `CScrollFrame +0x20c` 事件 `0x40100064`→`FUN_6f0bf290(0,this,1)`）；E-0315 apply[13] SCROLLBAR `0x6f093ca0`（派生复用 apply[11]）。
- **FDF 机制域**：E-0069（属性名→token 全表）；E-0054/E-0053/E-0065（INHERITS 33 槽施加树、INHERITS apply 表 `0x6fb66028` 终哨 `0x1bf`、`FUN_6f07aae0` 施加入口）；E-0027/E-0050（WITHCHILDREN）；E-0016/E-0052（帧型注册表 `0x6f956ee8`/工厂）；E-0225（apply 表 `0x6f95a4a0`＋走查器 `FUN_6f095a50`）。
- **事件线域**：E-0219（`FUN_6f30fbb0` 记录 ctor `{+8 数据,+0xc 长,+0x10 分配量,+0x14 slot,+0x15 泵旗标}`）；E-0231/E-0287/E-0319（`FUN_6f30c230` 查名）；E-0325 增补四事实④（接收链上游与带界）。
- **textarea 域**：E-0325 增补三/四全档（ctor 终态/apply[24]/行构建/行解析/滚到底/绑定趟）。

## 文件面

- `docs/evidence/e0325.md`（增补五＋认领块）；`docs/EVIDENCE.md` E-0325 行 token；`docs/TRACKS.md` 菜单行；`.zcode/plans/menu-parity-ledger.md` R158 节；本任务记录；`evidence/parsers/probe_e0325g_chatwrap_ev.py`（主探针）＋执行台件（如需）＋ `evidence/summaries/e0325g-chatwrap-ev.txt`。

## 未决项

（开工登记，随取证推进收窄）

- 洞①若带外全镜像普查＋调用方回溯仍不闭合生产方，则按真实函数范围带界沿留。
- 洞⑥执行台替身边界逐项点名（沿增补四替身纪律）。

## 实现范围

纯取证：零桥 capstone 逐句钉＋全镜像字节扫描＋uc_emu32 执行台真字节。零行为码。

## 验证结果

- 探针：`python -I evidence/parsers/probe_e0325g_chatwrap_ev.py <Game.dll> --mpq <War3Patch.mpq> --mpq2 <War3xLocal.mpq>` → **PASS=97 FAIL=0 SKIP=0**；摘要 `evidence/summaries/e0325g-chatwrap-ev.txt`（20,345 B）sha256 `bd94f5b6d39199801389d7cd9f47ff3f26bcf30c176ba23370104c416ef0d783`；`--write`／`--check` 双跑逐字节同（CHECK OK）。无 MPQ 实参档 79 PASS/1 SKIP（语料节 SKIP）。
- `evidence_index_format`：登记后实跑（读数见下）。
- 全量未跑（多窗口令 2026-12-05）；本窗零 `crates/` 触及面，无定向 Rust 套件。

## 执行回填（2026-12-10 收班）

- **机夜休眠断会话恢复**：开窗基 `063c7af4`；恢复时 `HEAD = 4bd69c59`（origin/main 同；班中他窗四笔先落＝PRE2-RES-EV/HEALTHBAR-EV/FHDECAL-W/FHHOST-W，均不触本窗文件面）。共享档增量按新 HEAD 重放核验：e0325.md 工作树 diff＝本窗增补五 65 行纯增量；EVIDENCE.md＝E-0325 行 1 处 token 纯增量。
- **号位**：台账末节实读＝R157 在库；盘面另有他窗 SP4ROWS-EV 在途 **R159** 段（其头注明记「R158=在途 CHATWRAP-EV 认领本窗顺延取 159」＝本窗保号成立）；本窗 R158 节插入 R157 与 R159 之间（台账 LF 守恒，盘面他窗 R159 段零触碰零卷入，提交走 BLOBFILE＝HEAD＋仅本窗增量）。
- **TRACKS**：台账末节索引表菜单行整格替换 66–157→66–158（CRLF 守恒 CR=261；工作树 diff＝1 行换 1 行纯本窗增量）。
- **evidence_index_format**：`cargo test -p war3 --test evidence_index_format`＝**5 passed; 0 failed** EXIT=0（登记后实跑；crates 零在途改动）。
- **提交**：window_stage commit（e0325.md/EVIDENCE.md/TRACKS.md 工作树 diff 均核为纯本窗增量后直列；台账 PATH=BLOBFILE）；push 后核对远端。

