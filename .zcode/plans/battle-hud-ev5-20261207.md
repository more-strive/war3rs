# 任务记录：battle-hud-ev5-20261207（对局 HUD 线 HUD-EV5 纯取证窗，对局台账 R149）

## 目标

一次铺满 docs/evidence/e0333.md 在册未决三面：①「增补（HUD-EV4，R129）」未决移交四件（FUN_6f46f570 逐字段转录／0x50065·66·67 叶体与 FUN_6f3afc70 重放链真体／FUN_6f7c0480·6f7c0420 体级／'PnUA' +0xa8 语义域）；②既有未决①②③⑤⑥⑦⑧（EV3 节清单）逐条复核定谳；③R140（HUD-W5）沿留三件（成本渲染 ctor 锚链补钉／FPS·mem 站正文 56·78 条／ResourceBar.fdf Texture 语句与 ToolTipBorder 九宫分解发射面）。交付落码契约给后续纯消费写码窗。红线执行：零 crates/ 触碰、零 War3.exe 启动/attach、零运行期探针、不写行为代码。

## 证据 ID 与依赖

- 主档：docs/evidence/e0333.md（正文＋增补 HUD-EV2/EV3/EV4＋消费注记一–六）；查库命中即引零重复取证。
- 交叉在档：E-0264（UPRES-EV 血条链改判指针）、E-0314（生命钳制式）、E-0223④（九宫双轨通用形）、E-0246（A/B 串表）、E-0250（软浮点域）。
- REA 桥：开工 `node D:/tools/rea-snapshots/rea-job.mjs --status` 判活＝**驱动未运行、桥冷、队列 2**——按纪律如实上报用户，本窗全程零 REA job（体级取证走零桥 capstone／uc_emu32，任务书指定配方）。
- 目标二进制：Game.dll sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（双探针逐跑断言）；War3.exe sha256 `487622df…`（开工核对一致，零启动）。

## 取证件

| 探针（evidence/parsers/） | sha256 | 断言 |
|---|---|---|
| `probe_e0333f_hud_ev5_static.py` | `e9c6131ec60a22dfedd71faf02684bc0e54b2cb4a3d14c36c0f90bb56f01cb63` | 267/267 |
| `probe_e0333f_hud_ev5_emu.py` | `c001fe145bf139d222b8c5eae800c34796584213d6925497a3336b7e5412e53a` | 76/76 |

摘要（evidence/summaries/，`--write` 双跑同 sha256、`--check` 逐字节一致）：

| 摘要 | sha256 | 字节 |
|---|---|---|
| `e0333f-hud-ev5-static.txt` | `aaecf7d7f5b4e4f952c9b7187a7da4e3b653a22a1e6feab3b7fdf515798a5500` | 24,028 |
| `e0333f-hud-ev5-emu.txt` | `f27590c26942f556b5d3bd5849b1d767b4060a9c2e16f09d0053c12f6a283ea3` | 5,505 |

## 定谳摘要（全文见 e0333.md「增补（HUD-EV5）」节）

1. **EV4 未决①闭合**：FUN_6f46f570（438 条）逐字段转录——聚合体 0x5c 布局＝5 int 计数（+4/+8/+0x50/+0x54/+0x58，plain 加）＋15 float 统计（+0x10..+0x4c，FUN_6f0529d0 软加）＋三枚「2」（+0x00/+0x0c/+0x18，ctor 写、不入累加）；链走 [unit+0x1dc/0x1e0] 句柄对→FUN_6f044150，逐记录 FUN_6f37e570 构两本地聚合→vt+0x2d4(rec,&L1,&L2)→同偏移对称累入；下一对=[rec+0x24]/[rec+0x28] 双 −1 终止。emu 全 20 字段位型对拍（单记录恒等＋双记录 f32 逐步舍入 oracle）。
2. **EV4 未决②闭合**：FUN_6f3b5ca0（80 条 0x50065 叶）五门（含 **f==0 等值早退门 ucomiss+lahf+test ah,0x44+jnp——NaN/非零有序落穿**）＋arg==−1 动画列表臂 {cur,0x26,0xb?} vs FUN_6f186820(帧,0x100) 臂＋f>0 投 0x50067＋[+0x258]=1；FUN_6f3b5e50（39 条）旗门→取消→验证→**FUN_6f3aeeb0 栈参＝wrapper 指针值传（调用方预增引用转交所有权）**；FUN_6f3afc70（58 条）重放链九步全形。
3. **EV4 未决③闭合**：FUN_6f7c0480（27 条：单槽顶旧／f>[0x6f950d84]=0.0 门／字段写 {+8,+0xc,+0x10,+0x14,+0x18}）＋FUN_6f7c0420（13 条：注销＋−1 哨兵）＋FUN_6f7c0500（17 条重臂）＋**FUN_6f7c0560（21 条到期回调：码→全局事件 0x6fb6a964+8、f→+0x10、a4==0 自取消/≠0 重臂、载荷经 vt+0xc 派发）**＋FUN_6f7c0290（5 条 ctor vt=0x6fa5d8d4）；0x50065/66＝UI 事件系兴趣注册（FUN_6f339cf0 代理 0xc0100/0xc0101）、0x50067/68/69＝挂起块路——两路同入分派体。86/62 站普查对账吻合。
4. **EV4 未决④闭合至数据面边界**：'PnUA' 常量站恰 4（push 查询＋get 体 FUN_6f57b710＋孪生体 FUN_6f57e900〔.rdata 表站 0x6fa17610 非孤儿〕＋查询壳 FUN_6f58c430〔E8 站落 5 字节步距纯 call 带＝线性解码伪宿主〕）；记录侧标签零写站＝数据面构造；[r+0xa8] 写站 143＝多类共享偏移——运行期写方＝数据面沿留。
5. **EV3 未决⑥闭合**：[bar+0x144] 写方全集＝建帧体=0／帧族 dtor=0／**FUN_6f3b0c80(bar,flag) 动态写（唯一动态站，读 [+0x148]/[+0x14c] 确证接收者；flag==0 ⇒ FPS/mem 双帧写空串）**←FUN_6f3b5fd0 翻转壳（6 条，全镜像零 E8＋零 dword＝静态孤儿——运行期布防触发面沿留）；族域另 4 站＝肖像/信息面板域另类物件。
6. **EV3 未决③半闭合**：FUN_6f1abb40（58 条）逐式执行台＝4×4 列主序 out_r=Σ_c M_f[r+4c]·v_c、行内 ((t0+t1)+t2)+t3 逐积逐加 f32 舍入（受控例＋50 LCG 随机位型全等）；ctx 构建四体维持沿留。
7. **EV3 未决⑨闭合**：INFO/WOOD 带起点首档=0 语料对读＝格式串 "|N%d-%d食物…" 与引擎构造式（prev=−1 ⇒ 0）互证一致。
8. **EV3 未决⑧部分闭合**：成本槽 [+0x58c/90/98] push 使用恰 3 宿主（6f3ac2c0/6f3ac790/6f3b5010）；其余 8 宿主零使用；写方＝六处通用 ctor 域（含 CMinimap ctor）＝基类通用字段；运行期填充时机沿留。
9. **EV3 未决①②⑤⑦维持**（⑤=EV4 已闭确认；①新增负结论一通道 call [reg+0x38] 全镜像恰 4 站均不在 UI 域）。
10. **R140 三件闭合**：成本渲染[k] 锚=(slot3, rel=icon[k], id5, x=0x3b4ccccd=0.003125, y=0)（icon[0] (slot0,rel=渲染1,id6,0,y)/icon[k>0] (slot3,rel=成本[k−1],id5,0.00625,0) 全量）；FPS 站正文逐句（节流三段／通道 7 计数→+2^32 修正→÷100.0f／" FPS: %-4.1f" 带 0x40 容量）＋mem 站正文逐句（2.0f 浮点节流／FUN_6f819184 独占遍历／×2^-20／**写帧实参＝空串——格式化缓冲死值，引擎原版怪癖**）；ResourceBar.fdf Texture 语句全形（模板 0.01640625²＋Gold/Lumber/Supply 三实件 TOPLEFT 锚＋UpkeepIcon 注释形）＋ToolTipBorder bg 描述体实例面（+0x38 调用侧覆写 0.01／四角内缩 0x0019／alpha 0xff／双边名）接 E-0223④ 通用形。
11. **勘误 K11**：EV3 static 摘要「位型 0xbb83d70a=−0.004023437388241291（图标 0 号锚 y）」＝全镜像零站；真实＝0xbb83126f=−0.0040000001899898052（0x6f384af1 原始字节 c7 44 24 04 6f 12 83 bb）；EV3 档 L435 与消费注记五 L536 沿抄同值——产品 emission 图标 0 锚 y 若按 −0.0040234 落值＝消费窗修面。

## 实现范围

零 crates/ 触碰（纯取证窗）。新增：探针两件＋摘要两件（evidence/）；e0333.md 增补（HUD-EV5）节；EVIDENCE E-0333 行开发 token；TRACKS TR-BATTLE R148 段；台账 R148 节；本任务记录。

## 验证结果

- 双探针实跑 267/267＋76/76 全绿；两摘要 `--write` 双跑同 sha256、`--check` 逐字节一致。
- emu 台三处测试侧自纠（零产品码）：①`rig.reset()` 中途清 chain 表自伤（改清定向日志）；②oracle 输入未先舍入 f32（`m.wf` 写入即舍入——受控例恰 f32 精确值掩盖）；③叶体 `test ah,0x44+jnp` 语义初判反（f==0 等值才早退，NaN 落穿到投递门）——三处均以真字节行为为准改测试期望，非证据更正。
- evidence_index_format：隔离树读数见下节（追加前 HEAD=c2388135 末节=R147）。
- **全量未跑（多窗口令 2026-12-05）**；聚焦口径＝双探针（本窗新套件即探针本身）。

## 号位史

开工（HEAD=6ed340ac 末节 R145）准备认领 R146；班中 977436f3（INPUT-W3）保号 R146、c2388135（FXENV-EV5）保号 R147，班末 5bf55d41（BOOLEXPR-EV3）保号 R148，本窗让号实取 **R149**（提交前重读 HEAD=5bf55d41 末节=R148 核定）。

## 多窗在途观察（零触碰）

本班工作树在途件（本次收班时）：INPUT-W3 已收班（977436f3）；工作树现存 M＝save/content.rs、script_runtime/**、world_runtime/**（多窗写码面）、docs/EVIDENCE.md 工作树 M（他窗 token 增量）——本窗 EVIDENCE/TRACKS/台账三件一律 BLOBFILE 自 HEAD=c2388135 字节构造，提交后 git diff HEAD~1 HEAD 逐行核他窗段落存在性（blob 竞速盲区三例在档）。
