# 任务记录：M-TEXT-EV2 菜单文字面纯取证窗（2026-12-06，第二班·承接第 107–109 轮移交未决；台账 R111）

## 目标

承接 E-0334（M-TEXT-EV 第 107 轮）与其两窗消费（M-CARET-W 第 108 轮、M-TEXT-2 第 109 轮）移交的未决，把菜单文字面剩余证据洞补到可落码。任务书六问：

- **Q1（最优先）**：编辑框槽 66 选区滚动算术（E-0108 槽 66 行「未逐体」）与长文本折行/滚动——解锁统一出字通道。
- **Q2**：CScreenFrame 真 ctor 是否对屏帧自身设柄/字号（E-0334 未决③）。
- **Q3**：项内逐项内缩写方（未决②，负结论须两通道）＋展开菜单项高亮绘制站（M-TEXT-2 接线点）。
- **Q4**：字形度量生成侧（未决④）与 kerning 包装带真体（未决⑤）——解锁 GlyphTable 真字体三元组适配器。
- **Q5**：光标面余项（M-CARET-W 未决 4/6/7/8/9）。
- **Q6**：余项（未决①⑦⑧⑨⑥，取到哪算哪）。

## 开工核

- 开工 HEAD `d5d8787a`；收班 HEAD `62c27715`（其间 PKG-W 第 110 轮出包 `6682bd12`、对局 INPUT-W/ATTRPUB/UPRES 三刀落库）。开工与收班各 `git log -3`＋重读 AGENTS.md 令段（多窗口令 2026-12-05「不要全量跑」在案——本班全量未跑）。
- `Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a` 核符；语料两档 sha256 对 E-0130 基线核符（本班未读语料——六问均无需 FDF 新读数，事实③既有普查引用）。
- `python -I evidence/parsers/uc_emu32.py testdata/WarcraftIIIFrozenThrone/Game.dll --selftest`＝10/10 PASS。
- 台账末节：任务书注明「第 109 轮」已过时——收班重读＝**第 110 轮（PKG-W 出包窗已落库 `6682bd12`）**，本班顺延 **R111**（撞号核对生效）。

## 证据 ID（查库先行）

- 主档：E-0334（事实①–⑧／契约 C1–C9／未决①–⑨／勘误候选 1–6）；摘要 `evidence/summaries/e0334-menu-text-fonts-emu.txt`（sha256 `5f116e85…`）；探针 `probe_e0334_menu_text_fonts_emu.py`（基础设施母本：boot/build_editbox/measure_hook/setpoint_logger/init_default_fonts/Report 全复用）。
- 上游只引不重取：E-0108（事实③④⑤／摘要槽 66 行／增补Z）、E-0315（①④⑤／消费注记四）、E-0224（③⑤——本班互证节 +0x1b0←+0xa4 直拷落定）、E-0236⑤（+0x1c4＝FT 尺寸÷unitsPerEm——本班字级落定＝x_ppem÷unitsPerEm）、E-0275②、E-0331 Q11、E-0111③、E-0217/E-0234、E-0222、E-0096/E-0105、E-0130、E-0167、E-0022/E-0040、**E-0244 事实③④（槽 15 路由——M-CARET-W 未决7 查库命中闭）**。
- 三份消费窗任务记录＋前班过程档＋台账第 107–110 轮。

## 方法与边界

- 零桥两通道：capstone 线性反汇编（zero_disasm_func.py／探针内 sweep／重同步全 .text 扫描）＋uc_emu32 真字节执行台。负结论按任务书两通道（字节级扫描＋执行台）留脚本；「查库先行」命中即引（E-0244 槽 15 路由未重取证）。
- 运行期读数只写配方不执行；不解释读数、不做视觉判读、不调参数；零 crates/ 行为码、零 War3.exe、零 REA job。
- 产品现状只读不改：menuflow/**、render/frameui/**、glue/widgets.rs、glue/lansession/**、font/**。

## 探针与摘要

- 探针 `evidence/parsers/probe_e0334b_menu_text_ev2_emu.py`；摘要 `evidence/summaries/e0334b-menu-text-ev2-emu.txt`（**133/133 PASS**，23,525B，sha256 `49021dcecf870251ca0edb01c52df16e3d06d6bad4766ebd056a4c83fb303d80`，--write 双跑同哈希、--check 逐字节一致）。
- 节结构：A 身份与本班锚／B Q1 槽 66 全式＋V1–V13／C Q2 屏根帧 ctor 负结论＋执行台终态／D Q3 项帧求值槽＋内缩负结论＋高亮站 8 断言／E Q4 度量链窗字节门＋E1–E4 执行台向量＋kern mode2 门／F Q5 槽 8 体＋dt 钳位负结论＋光标帧旗标块＋槽 15 路由引 E-0244／G Q6 FontFlags 名表全录＋2a2540 外层＋6f7712e0 域外＋初始文本来源／Z 替身清单。
- 关键替身（摘要 Z 节全录）：测宽 FUN_6f17fb90（ln×5px 模型）；槽 8 FUN_6f09cf10 记录替身（argc=1＝真体 ret 4）；vector 构造原语 FUN_6f771ab4（argc=5）；FT_Request_Size FUN_6f7c3d30（写 ppem 词）；合成 font/H/face/size 对象；DAT_6fbbd358 探针置值。

## 六问结论（细节全在 e0334.md「增补（M-TEXT-EV2）」节 A–F）

- **Q1**：槽 66 全式（SetText→测宽→五 SetPoint→GetRect 门→槽 8→滚动算术→滚动域钳入→上冒→free）；滚动态 +0x22c 迁移全录；左 15 字保留带／右越界半视口居中／第三分支 min 钳；滚动域钳入 [max(0,min_x),max_x]／scroll_y 恒 0；长文本＝单行水平滚动＋容器裁切（旗标 0x3008 不折行）。选区端 +0x214/+0x218＝实测前缀宽（粘贴体 FUN_6f0b0770 写）。V1–V13 位级全绿。
- **Q2**：CScreenFrame 真 ctor＝FUN_6f0c9bf0（63 条；vt 0x6f95d2e4／布局表 0x6f95d3cc 写站）；体域与三创建点零字体写；执行台 +0x30/+0x34＝0——**未决③闭，缺省档 0.012 前提成立**。
- **Q3**：内缩＝负结论双通道（布局子对象表 0x6f95baf4＝自适应宽高；+0x214 缺省 −0.015f＝CTextFrame ctor 站 0x6f0a90ec；活写方 FUN_6f0a9390 32 站〔TEXT apply[6] 内 0x6f093062＝FontJustificationOffset 通道〕；四独立 setter 全档零引用死体）——**未决②闭**。悬停高亮站＝项 slot66 FUN_6f0acd20→惰性 CHighlightFrame 子件（+0x1b0，FUN_6f0be850 kind0/FUN_6f0a66a0 ctor）→色选（+0x240/+0x244 经 apply[15] FUN_6f093ef0）→FUN_6f0a6e40 写子件 +0x28c→显隐；语料两色恒 0→可见高亮＝+0x1f8 文字色通道；域B 0x100＝set 入粘滞、FUN_6f0bf320 只清 cur。
- **Q4**：度量链 FUN_6f0e1200 真体（+0xa4 cap32／+0xa8 斜体−2／+0x1b0＝+0xa4 直拷站 0x6f0e133c／+0x1b4 占比半元取整／+0x1c4＝x_ppem÷unitsPerEm 站 0x6f0e136d）；字形条目生成站 FUN_6f0d9360（+0x28/+0x30 斜体+2/+0x34）；kern＝mode2 驱动级原始值＝字体单位（站 0x6f0d775a；FUN_6f7c1ac0 mode0＝(x+0x20)&~0x3F 整像素；cmovs 只取负）×sc——**未决④⑤闭，三元组适配器语义闭合**（FT slot 内部换算沿留）。
- **Q5**：dt 钳位门 +0x1a4 CEditBox 区间零写站（恒闭）＋执行台 0；+0x1a8 缺省 0.5f（站 0x6f0a2cdb）；+0x2c&3 勘误已在档（e0108 增补Z，本件字节门自含）；槽 15 路由＝**E-0244 事实③④查库命中**（三级目标链＋同钮捕获校验∧域B bit1；链序有 INPUT-W R110 勘误候选 80＞90＞8c 归属窗定谳）；槽 8 体＝FUN_6f09cf10→FUN_6f09cee0 换全局焦点帧 0x6fbb9d94（旧槽40/新槽39 尾跳）；光标帧旗标块＝0x3008。
- **Q6**：GamePort 初始文本＝FUN_6f295030 站 0x6f2952ad（配置槽 0x2f→"%u"→SetText）；PlayerName＝三通道负结论＝空（未决①半闭）；6f0b0350 四站（三站聊天带）；099ac0＝SetFont 自身＋FUN_6f34f480；FontFlags 名表全录（**0x200＝HIGHLIGHTONMOUSEOVER**／0x400 无名——未决⑧闭）；FUN_6f2a2540 外层（截断→字符界裁尾→拼 "..."＝0x6f974f6c——未决⑨闭）；FUN_6f7712e0 域外＝CRT FP 异常通道 0x6f77147d（未决⑥静态部分闭）。

## 未决项（本班移交）

1. CTextFrame::SetText（FUN_6f0aa130）直写 +0x254 旁路通道未逐站追踪（PlayerName 初始文本旁路假说）。
2. FT slot→像素换算体（FUN_6f0e2ac0 内部）——三元组语义已闭合，内部沿留。
3. apply[15] +0x244 支的定义侧色块偏移未录（+0x240 支＝def+0x1fc..+0x208 已录）。
4. apply[23]（FUN_6f0947a0）归属帧型未定名。
5. FUN_6f34f480（099ac0 双调方）语义——聊天面归属。
6. E-0244 三级目标链序勘误候选（INPUT-W R110：80＞90＞8c）取证——E-0244 归属窗面。

## 验证结果

- 探针 `--write` 双跑同哈希 sha256 `49021dcecf870251ca0edb01c52df16e3d06d6bad4766ebd056a4c83fb303d80`（133/133 PASS，23,525B），`--check` 逐字节一致。
- `cargo test -p war3 --test evidence_index_format`：**5/5 绿**——主目录直跑被本窗提交后他窗在途 lib 件堵编译（6 个 rustc 错非本班面，本班零 crates/）；按任务书预案改隔离树 `git archive HEAD`〔01736ba1，提交后基〕＋testdata junction＋独立 target 复跑＝**5 passed / 0 failed**（日志 `.local/mtext-ev2-20261206/eif.log` 为堵编译实况；隔离树跑毕 junction 已摘、树已清）。
- 全量 `./war3rs.ps1 test`／`build` 未跑（多窗口令 2026-12-05，AGENTS.md／CLAUDE.md；收班前 git log＋令段已重读）。
- 摘要洁检：零环境身份串（grep D:/、Administrator、E:/Migrated＝0 命中）。

## 坑实录（本班新增，可复用）

1. 容器布局子对象 vtable＝CScrollFrame 覆写 **0x6f95aabc**（站 0x6f0a3c4e），非 CFrame 基表 0x6f95a848——槽 4 同体 FUN_6f0bce10。
2. GetRect 出参 rect 字段序＝**top/left/bottom/right**（vw＝rect[3]−rect[1]＝right−left）——按 (x0,y0,x1,y1) 写=错域假象。
3. DAT_6fbbd358（Y 轴）是 **int32**（cvtdq2ps 读形）——wf32 写 float bits＝1.14e9 假红；须 w32 整数写（e0334 先例同）。
4. 合成 face desc 词 **0xFF06＝−250**；0xFA06＝−1530（我在占位时写错，产出 ratio 0.387 假红——引擎读数全程正确）。
5. capstone 线性反汇编遇无效字节**静默早停**＝假零写站（+0x1a8 实有 ctor 缺省站 0x6f0a2cdb）——全 .text 扫描必须逐字节重同步循环。
6. uc_emu32 `add_func_hook` 同址**首挂胜**（重挂静默无效）——V13 曾因另挂 setpoint 钩取空日志；dict 单址单钩。
7. 项 ctor 替身返 0＝AddItem 深处 FETCH_UNMAPPED——真 ctor 全链可跑（CEditBox 同环境已证），勿轻率替身。
8. movsx/movzx/3D 直址形等字节门一律以反汇编实读为准，不手拼（本班 6 处门初版错）。
9. 台账末节号位以**收班重读**为准（任务书「109」实为 110）。

## 账目

- e0334.md 文末「增补（M-TEXT-EV2）」节（A–F＋契约 C10–C12）✅
- e0108.md 增补Z2（槽 66 滚动逐体收窄）✅
- e0315.md 增补Y2（消费注记四沿留①闭）✅
- EVIDENCE.md E-0334 行增补列 token（HEAD blob 外科）✅
- TRACKS.md TR-GLUE/TR-FONT 前沿句＋台账末节索引菜单行（110→111）✅
- 菜单台账第 111 轮 ✅
- 本任务记录 ✅
- 探针 evidence/parsers/probe_e0334b_menu_text_ev2_emu.py＋摘要 evidence/summaries/e0334b-menu-text-ev2-emu.txt ✅
- 不占新 E-ID（全部为 E-0334 未决收窄/闭合；E-0337 未动用）
