# RENDER-MTX17-EV 任务记录（render worldrender 台账第 143 轮·纯取证零码）

- 窗口：render 线取证窗（ZCode 派工，GLM-5.3-Flash），调度基点＝开工 fetch 后 HEAD=d3748142（DOTA-PURCHASE-W 先落·DotA 域与本窗零交集）。
- 台账号位：台账末节现读第 142 轮（RENDER-MTX16-EV c5da420a）＝取号 **第 143 轮**零撞号；班中四笔他窗先落（0b0732df battle R452／4bece332 DOTA-TAVERN-W 六刀／be3cc0db menu R445／1bb01deb battle R453）与三共享档零交集（diff 逐档核）＝落位前复 fetch 基点 1bb01deb。
- 基准哈希：Game.dll e04d1716…0c3a ／ War3.exe 487622df…e0f2 双符（实测＋探针 S0 断言）。
- REA 桥：--status＝驱动未运行、Ghidra 桥冷＝按任务书走零桥 capstone＋PE 直读通道，零 REA job。
- 避让核：ListSessions＝AUDIO-TAIL76-EV／MENU-MEASURE-EV／MENU-R445-EV／BATTLE-SETTLEVAL-EV 各自域零交集，render 域无他窗；用户手开窗（酒馆显示修复/购买请求/cc-switch）与 Codex 短句风格提交零触碰。

## 目标
消费第 142 轮沿留③（e0302 域·按需件）＝FUN_6f778420 重建臂 SEH 宿主的 caller 与业务身份＋四 callee（0x6f778d30/0x6f779dd0/0x6f778e10/0x6f777570）体级 extents/助记级定谳；其次第 140/141 轮沿留⑤余项＝追加体农场前邻 reserve 族（tag 0x6f950b70「delete」一带）。不取：R142 沿留①（模型装载域窗）、②④（运行期他机窗）、帧带体（E-0282 域）。

## 证据 ID / 资源依赖
- 主档：docs/evidence/e0302.md（本刀增补·事实 90；上承事实 89＝R142）。
- 引用既档：0x6f779990 带重建体/克隆工厂/前置哨兵/SEQ 步（R142 事实 89）；0x6f771b16 destroy loop／0x6f7716ba memset／0x6f771125 cookie／0x6f771a66 拷贝（既档原语）；0x6f1261d0 池获取（R141）；0x6f120694（R141 沿留②点名·体级归模型装载域窗）；tag 0x6f950b70='delete'／0x6f9565dc='delete[]'（e0302 L788/822 既档＋本刀读证）；0x6fb7a8b4='.E'（R142）；追加体农场 [0x6f784e70,0x6f7850b0)（R137 事实 78）。
- 查库结论：四 callee 地址与 FUN_6f778420 caller 在 docs/evidence/ 全文＋evidence/summaries/ 零命中＝空洞成立＝本刀取证面（grep 实录在 .local/render-mtx17-ev/）。

## 定谳面摘要（详见 e0302.md 事实 90）
①caller 链五级全闭＝宿主装载体 [0x6f128270,0x6f128417) 124 条 SEH→两臂 {0x6f128331,0x6f128388}→描述子应用包装体 [0x6f12a370,0x6f12a3b3) 33 条→重定位应用分发体 [0x6f128190,0x6f12821d) 45 条尾跳 0x6f04f1c0（'HMODEL'）→{旗2→FUN_6f778420＝CVariations [ds+8] 带重建臂·旗4→孪生 0x6f7782e0＝[ds+0x10] 带＋0xff memset·旗0x20→0x6f1284e0}。②四 callee 体级闭（填充 36 条/提交 234 条 SEQ 行 stride 0x8c＋'delete[]'→'.E' 重配对/终结 59 条 arg0 vt 分发|arg≠0 回补双模/析构 68 条 vt 0x6fa5cf38 降写＋arg1 复调）。③caller 谱 E8 全闭＋0x6f777570 E9 两站＝GS eh-handler thunk 区字节级伪影剔除（机器 disasm 判非指令边界）＋八地址 imm32 全零。④沿留⑤「追加体农场前邻 reserve 族」名实对勘＝勘正候选成立：前邻带 [0x6f784680,0x6f784e70) 22 体＝vector/scalar deleting dtor 模板族（零 #401 分配站＝释放侧与农场追加体对偶；路径 tag 0x6fa5cf60『d:\buildserver\…』/类 tag CAnimObj/CAnimObjStatus 系/基类 vt 0x6f95d6dc）。

## 验证口径
多窗口令：纯取证零码＝cargo 门不适用，只跑探针自检与文档校验；全量未跑，如实注明。

## 验证结果（实际输出）
- 探针 evidence/parsers/probe_render_mtx17_ev.py：`PASS 220 / FAIL 0 / total 220`；--write 双跑同哈希 sha256 `b3023f3ca71b0f6b8175577f557a09175a7f2fee76fefff59fdf78088bea50fa`（摘要 1,019B 纯 LF）；--check 复跑 `PASS 220 / FAIL 0`＋`summary_hash_check: PASS`。
- 自检红一轮 7 笔＋摘要行笔误 1 笔＝全自身钉值转抄缺陷（ret 站址三笔/thunk scope 偏移/tsgrow tag 截断/微体 vt 槽 hex 错位），机器读数为准逐笔修正，钉值零改动。
- 在档静态探针复核：probe_render_mtx16_ev.py --check＝`PASS 137 / FAIL 0`（同哈希 3b75f3e3… 既档值维持＝零漂移）。
- 全量未跑（多窗口令；纯取证零 crates，cargo 门不适用）。

## 未决项 / 沿留移交（第 144 轮起）
①R142 沿留①②④原样（CAnimData ctor caller 两站宿主与 [ds+0xb8] 拷贝覆盖＝模型装载域窗；[ds+0xb8] 运行期真值谱＝运行期他机窗；四标签桩运行期可达性＝运行期他机窗）。②新按需＝旗 0x20 通道体 0x6f1284e0 与装载体内部 callee（0x6f129750/0x6f12b630/0x6f12b740/0x6f81a5f0/0x6f12d910）体级（0x6f81axxx 回调注册域邻接，归装载/回调域窗裁定）。③新按需＝shadow 族外围（0x6f778f90 槽分配体 caller 谱·类 tag 0x6fbb4c84 对象身份·0x6f778ea0/ec0 槽体全转录）。④新按需＝元素 dtor 带 [0x6f782xxx,0x6f783f00) 与前邻族逐体烘焙 dtor 配对全谱。⑤R141 沿留②原样（全局 A/B 双管理器四体＝模型装载域窗）。⑥帧带体（0x6f7898c0/0x6f789960 等）＝E-0282 域不自取原样。

## 实现范围
纯取证零码：docs/evidence/e0302.md 增补（事实 90）＋台账 R143 节＋tr-render.md 前沿行（R143 置顶·R142 降前序）＋探针/摘要两新件＋本任务记录。EVIDENCE.md/TRACKS.md 索引 token 零触碰；crates/ 零触碰；他窗在途件（battle 台账/tr-battle 盘面 M 伪影、audio-tail76/battle-settledeep/menu-measure 未跟踪件、camstate/key_scroll.rs 未跟踪件）零触碰零代修零卷入。工作件留 .local/render-mtx17-ev/（recon1–5/build_blobs）不入仓。

---

# 续棒节（R144·2026-12-17 调度续棒令）

- 基点：fetch 后 HEAD=origin/main=5b3a340b（班中 ca263ae1 MENU-MEASURE-EV menu R446／5b3a340b CAM-KEYSCROLL-W battle 接线先落·与我三共享档零交集 diff 逐档核）＝台账末节现读 R143＝取号 **R144** 零撞号；ListSessions render 域无他窗；桥冷零 REA job 沿用。
- 面路由修正（查库对勘）：R143 沿留②六件拆分＝0x6f129750/0x6f12b630＝e0326 按名缓存域按需（e0281-reg-ev 沿留既档）、0x6f81a5f0＝模型装载域薄形既档（e0281 L58/e0326 L212）＝三件核转引用零重证（域窗件不取体级）；空洞三件＝0x6f1284e0/0x6f12b740/0x6f12d910＝本刀取证面。
- 定谳（e0302.md 事实 91）：①旗 0x20 通道体 0x6f1284e0＝121 条 370B ret 8 SEH＝宿主 [+0x108] 数组族重建臂（shadow ctor 0x6f120e30→填充 0x6f1291a0→容量三域→提交 0x6f12d040〔全局对 0x6fbc6b34/[0x6fbc6b38]〕→枚举 0x6f12db20→vt 换写 0x6f9617e8→析构 0x6f128960/清理 0x6f122970；caller 恰 1＝分发体旗 0x20 站复钉）。②shadow 族尺寸同构四对＝{0x6f1291a0↔0x6f778f90 diff4·0x6f120e30↔0x6f777290 diff5·0x6f128960↔0x6f778e10 diff2·0x6f122970↔0x6f777420 diff8}＝条数全等＋差 2–8 字节＝同模板两编译实例实锤。③实例池键查 0x6f12b740＝61 条 156B ret 8 SEH（桶框/掩码/0x6f120682 0x7fffffff 长帽·条目 {+0 键,+4 next,+0x14 名串}＝e0326 L331 布局对合）＝与 0x6f12b630 同族两模板（实例池 vs 按名缓存）＋布尔化谓词 0x6f1284c0 8 条（neg/sbb/neg）。④双槽 TRef 回补释放体 0x6f12d910＝46 条 121B 裸 ret 4·caller 恰 4（含 FUN_6f12aa60 [0x6f12a930,0x6f12aa49) 91 条既档 extent 复钉·两组合包装 0x6f127680/0x6f1276e0）。
- 验证结果（实际输出）：probe_render_mtx18_ev.py `PASS 126 / FAIL 0 / total 126`·--write 双跑同哈希 `cfd5165789ab7e47305fb5a8f6d29cf4092be2e65f256866a6904a1f7891da75`（摘要 816B 纯 LF）·--check `summary_hash_check: PASS`；自检红一轮 6 笔（lea 站址一·ret 前置 3 字节站址五）全自身钉值转抄，机器读数修正，钉值零改动；MTX17 探针复核 `PASS 220 / FAIL 0` 零漂移（同哈希 b3023f3c 维持）；全量未跑（多窗口令·零 crates）。
- 沿留移交（R145 起）：①R143 沿留①③④⑤原样②旗 0x20 提交体 0x6f12d040/枚举体 0x6f12db20 与全局对 {0x6fbc6b34,0x6fbc6b38} 语义＝按需③vt 0x6f9617e8 四槽体＝按需④0x6f127680/0x6f1276e0 caller 归属＝按需⑤帧带体＝E-0282 域原样。
- 登记面：e0302.md（增补·事实 91）＋台账 R144 节＋tr-render.md 前沿行（R144 置顶·R143 降前序）＋probe_render_mtx18_ev.py/summaries/render-mtx18-ev.txt 两新件＋本节＝工作件 .local/render-mtx17-ev/（recon6–8/build_blobs2）不入仓。

---

# 续棒二节（R145·2026-12-17 调度续棒令二）

- 基点：fetch 后 HEAD=origin/main=2d921653（AUDIO-TAIL77-EV audio 轮 77 先落·三共享档 blob 全等零交集 diff 核）＝台账末节现读 R144＝取号 **R145** 零撞号；render 域无他窗；桥冷零 REA job 沿用。
- 面：R144 沿留②③（四址查库零他源命中＝空洞成立）。
- 定谳（e0302.md 事实 92）：①旗 0x20 提交体 0x6f12d040＝33 条 71B ret 8＝stride 0x50 全局条目数组逐名解析（shadow 自带键查 0x6f12b6a0·条目 [+0x18] 句柄）→宿主 [+0x110] 0xff 域按句柄清槽＝选择/可见掩码构建。②全局对语义＝0x6fbc6b34＝stride 0x50 条目数组管理器（[+0 cap/+4 used/+8 基/+0xc grow 步]·imm32 恰 3 站 {池域/分发体/通道体}）·0x6fbc6b38＝计数镜像（imm32 恰 1 站）；管理器 resize 体 0x6f12d330＝50 条（grow 0x6f126680/重配 0x6f12be50/0x50 新域清 0·dispatch push 0＝重建前置清空）。③共享摘除助体 0x6f12db20＝29 条＝E8 恰 15 站带共享。④shadow 键查 0x6f12b6a0＝62 条 138B＝桶查族第三实例（112/138/156B 三模板）。⑤**shadow 族业务正名＝CModelNameHash**（tag 0x6fb7ffc8=.?AUCModelNameHash@@）＝vt 0x6f9617e8 四槽体级闭（slot0 元素 dtor 11/32B·slot1 插入扩容 76/197B ret 0xc·slot2 析构包装 18/43B·slot3 终结/重置 13/55B）＋vt 槽尺寸同构四对（diff {8,6,5,4}）＝同模板两实例 vt 槽级扩谱（四槽 rel32 全零＝纯 vt 分发面）。
- 验证结果（实际输出）：probe_render_mtx19_ev.py `PASS 87 / FAIL 0 / total 87`·--write 双跑同哈希 `049bc5d13ee772709f5c773ff58fab6aa0c43a39f18f18edd31e7600469fc096`（摘要 822B 纯 LF）·--check `summary_hash_check: PASS`；自检红一轮 6 笔（imm32 十进制形·ret 前置 3 字节×3·capstone −1 渲染形）全自身钉值转抄，机器读数修正，钉值零改动；MTX18 复核 `PASS 126 / FAIL 0`＋MTX17 复核 `PASS 220 / FAIL 0` 零漂移；全量未跑（多窗口令·零 crates）。
- 沿留移交（R146 起）：①R143 沿留①③④⑤原样②CModelNameHash 键哈希函数与桶框布局全图＝按需③stride 0x50 条目布局全图＝按需④0x6f13f1bf/0x6f12d53f 容器归属＝按需⑤R141 沿留②原样⑥帧带体＝E-0282 域原样。
- 登记面：e0302.md（增补·事实 92）＋台账 R145 节＋tr-render.md 前沿行（R145 置顶·R144 降前序）＋probe_render_mtx19_ev.py/summaries/render-mtx19-ev.txt 两新件＋本节＝工作件 .local/render-mtx17-ev/（recon8–9/build_blobs3）不入仓。

---

# 续棒三节（R146·2026-12-17 调度续棒令三）

- 基点：fetch 后 HEAD=origin/main=c0f0e588（班中 24d5d96e AUDIO-TAIL78 audio 轮 78／c0f0e588 BATTLE-THETA battle 先落·三共享档 blob 全等零交集 diff 核）＝台账末节现读 R145＝取号 **R146** 零撞号；render 域无他窗；桥冷零 REA job 沿用。
- 面：R145 沿留②③④（四址查库零他源命中＝空洞成立）。
- 定谳（e0302.md 事实 93）：①键哈希函数解名＝0x6f120694＝FF25 直槽 jmp [IAT 0x6f94e6c0]＝**Storm.dll!Ordinal_590**（导入表机器解析·单参条目指针→dword 键·音频线既档 Storm!590 名字 normalize join〔AUDIO-TAIL73/75〕＝MPQ 名规整）；0x6f120682＝jmp [0x6f94e6b4]＝**Storm.dll!Ordinal_509**（＝MSVCR120!_strnicmp 折叠既档＝大小写无关串比较）；邻桩 Ordinal_543；既档三桩 #403/#401/#405 复钉对拍零漂移。②shadow 键查 0x6f12b6a0 全形＝Ordinal_590 取键→桶址=(键&[+0x24])*12→[+0x1c] 桶表走链双门（[节点]==键等∧[节点+0x14]==条目指针直等快道→否则 Ordinal_509 串等 0x7fffffff 长帽）＝**桶框布局全图**（[+0x1c] 桶表/[+0x24] 掩码==-1 未初始化/桶框三 dword {+0 链头,+4 邻域,+8 计数}/节点 {+0 键,+4 next,+0x14 名串,+0x18 句柄}＝e0326 L331 join）＝**大小写无关模型名哈希业务链**（条目名 Storm!590 规整→键等+串等＝MPQ 模型名规整语义对合）。③沿留④闭＝0x6f13f1bf 容器＝[0x6f13f1b0,0x6f13f231) 129B 47 ins＝全局条目数组装载体（**模型装载域窗体级归属登记**·全量编排体 0x6f1260c0 既档 extent 零重证复钉 98/272B ret 8·链尾站 0x6f1261ab mov edx,0x6fbc6b34→call 0x6f13f1b0＝写方链）；0x6f12d53f 容器＝[0x6f12d4a0,0x6f12d595) 245B 97 ins（extent 站级）；stride 0x50 条目布局＝读面仅 Ordinal_590 首参（名字载体）·写方在装载带＝沿留维持。
- 验证结果（实际输出）：probe_render_mtx20_ev.py `PASS 44 / FAIL 0 / total 44`·--write 双跑同哈希 `0df0a0806ff233b8d7a53d60b8a4cc26a2b278cd5144654e0f89051be464585b`（摘要 650B 纯 LF）·--check `summary_hash_check: PASS`；首跑 NameError 一笔（模块级 IMAGE_BASE）机器修正零钉值红；MTX19 复核 `PASS 87 / FAIL 0`＋MTX18 `PASS 126 / FAIL 0`＋MTX17 `PASS 220 / FAIL 0` 零漂移；全量未跑（多窗口令·零 crates）。
- 沿留移交（R147 起）：①R143 沿留①③④⑤原样②stride 0x50 条目布局全图＝按需（写方 0x6f13f1b0 体级·模型装载域窗裁定后回填）③Ordinal_590 返回值语义全谱＝按需（音频线既档 join 深化）④0x6f12d4a0 尾体体级＝按需⑤R141 沿留②原样⑥帧带体＝E-0282 域原样。
- 登记面：e0302.md（增补·事实 93）＋台账 R146 节＋tr-render.md 前沿行（R146 置顶·R145 降前序）＋probe_render_mtx20_ev.py/summaries/render-mtx20-ev.txt 两新件＋本节＝工作件 .local/render-mtx17-ev/（recon9–10/build_blobs4）不入仓。

---

# 续棒四节（R147·2026-12-17 调度续棒令四）

- 基点：fetch 后 HEAD=origin/main=8215683f（班中 b5782779/4f9270e1 menu R450＋8215683f battle THETA2 先落·三共享档 blob 全等零交集 diff 核）＝台账末节现读 R146＝取号 **R147** 零撞号；render 域无他窗；桥冷零 REA job 沿用。
- 面：R146 沿留④（0x6f12d4a0 尾体体级）＋R143 沿留③余件（shadow 族外围）——五址查库零他源命中＝空洞成立。
- 定谳（e0302.md 事实 94）：①通用容器 resize 体 0x6f12d4a0＝97 条 245B ret 4＝thiscall 版＝0x6f12d330 全局版同形模板（扩容臂 grow 步 0x6f126700/对齐 div/0x6f12c070 扩容/新桶框 **0xdddddddd 调试哨兵＋自指空链＝debug-fill 照录**＋收缩臂 0x6f12db20 逐桶摘除＝双出口；caller 恰 2＝{0x6f127ce1∈[0x6f127c20,0x6f127e4a) 208/554B 池域支持带体·0x6f1286d8∈[0x6f1286c0,0x6f128715) 36/85B 紧凑体}）。②shadow 族外围收官＝0x6f778f90 caller 恰 3（填充臂 R143 既档复钉＋两包装＝**CAnimNameHash 记录构建包装 [0x6f779300,0x6f77932d) 22 条 45B ret 0xc 无垫连体＝Storm!590 取键→槽分配→记录 {+0 键,+0x14 名} 双写**）＋vt slot0/slot1 全转录（tag 0x6fbb4c84·rel32 全零＝纯 vt 分发面）。③**NameHash 模板两实例收官＝CAnimNameHash（0x6fbb4c84·R143 局部 shadow 族）×CModelNameHash（0x6fb7ffc8·R145 旗 0x20 族）**＝三轮同构证据链收官（尺寸同构四对＋vt 槽同构四对＋Storm!590/509 解名＋本刀 tag/记录构建包装）＝业务语义对＝动画名/模型名各自按名哈希表。
- 验证结果（实际输出）：probe_render_mtx21_ev.py `PASS 55 / FAIL 0 / total 55`·--write 双跑同哈希 `612e18480a545c4366e742b698e8ef0b538fa07a92bb186cb437bf01c67a8783`（摘要 590B 纯 LF）·--check `summary_hash_check: PASS`·首跑零红；MTX20 复核 `PASS 44 / FAIL 0`＋MTX19 `PASS 87 / FAIL 0`＋MTX18 `PASS 126 / FAIL 0`＋MTX17 `PASS 220 / FAIL 0` 零漂移；全量未跑（多窗口令·零 crates）。
- 沿留移交（R148 起）：①R143 沿留①③余件原样（模型装载域窗/运行期他机窗；③ shadow 族外围已闭·元素 dtor 带配对全谱＝按需）②stride 0x50 条目布局全图＝按需（写方在装载带）③Ordinal_590 返回值语义全谱＝按需（Storm 域）④0x6f127c20 554B 体与 0x6f1286c0 85B 体的业务身份＝按需⑤帧带体＝E-0282 域原样。
- 登记面：e0302.md（增补·事实 94）＋台账 R147 节＋tr-render.md 前沿行（R147 置顶·R146 降前序）＋probe_render_mtx21_ev.py/summaries/render-mtx21-ev.txt 两新件＋本节＝工作件 .local/render-mtx17-ev/（recon11/build_blobs5）不入仓。

---

# 续棒五节（R148·2026-12-17 调度续棒令五）

- 基点：fetch 后 HEAD=origin/main=1d63d781（班中 94393a2b/354b212c/dd58e036/1d63d781＝audio 轮 79/battle MMMOD/menu R453 先落·三共享档 blob 全等零交集 diff 核）＝台账末节现读 R147＝取号 **R148** 零撞号；render 域无他窗；桥冷零 REA job 沿用。
- 面：R147 沿留④（0x6f12d4a0 已闭＝两 caller 容器业务身份）＋①余件（元素 dtor 带配对全谱）——五址查库零他源命中＝空洞成立。
- 定谳（e0302.md 事实 95）：①CONT1 0x6f127c20＝208 条 554B ret 4＝**CAnimNameHash rehash 体**（四段式＝本地迁移列表→旧表全节点 unlink→0x6f12d4a0 resize〔R147 尾体站 0x6f127ce1〕→新表回填＋新桶框重置→[+0x24]=n-1 新掩码→余节点回填；caller 恰 1＝0x6f12ac49∈[0x6f12abd0,0x6f12ac59) 137B 按名缓存带＝e0326 域候选站级登记）。②CONT2 0x6f1286c0＝36 条 85B 裸 ret＝**桶表重置/惰性初始化体**（掩码 3/4 桶·caller 恰 1＝旗 0x20 槽分配体 0x6f1291a0 体内站 0x6f1291ae＝首插惰性触发·R144 既档 extent 复钉）。③桶表管理三件套收官＝{resize 0x6f12d4a0·重置 0x6f1286c0·rehash 0x6f127c20}＋全局管理器版 0x6f12d330＝同形模板第三实例。④**元素 dtor 带配对全谱＝十三对 1:1 双射（零缺零余·机器配对扫描）**＋dtor 形态学（37B/100B 短形尾 jmp 0x6f783db0 转发公共主体＝带内尾部共享·58B 微形双 free·415–510B 全形多成员释放＋尾域清零 [esi+0xd0/0x124/0x108] 各异）。
- 验证结果（实际输出）：probe_render_mtx22_ev.py `PASS 64 / FAIL 0 / total 64`·--write 双跑同哈希 `f8ba46f65e226c3b26706ef45b9061f6628b99846c177de8b78f50d0a949a4e8`（摘要 523B 纯 LF）·--check `summary_hash_check: PASS`；自检红一轮 5 笔＝recon12 limit=256 截断假 extents（真实 507/478/510/478/415B 机器读数修正）钉值零改动；MTX21 复核 `PASS 55 / FAIL 0`＋MTX20 `44/44`＋MTX19 `87/87`＋MTX18 `126/126`＋MTX17 `220/220` 零漂移；全量未跑（多窗口令·零 crates）。
- 沿留移交（R149 起）：①R143 沿留①原样（模型装载域窗/运行期他机窗）②stride 0x50 条目布局全图＝按需（写方在装载带）③Ordinal_590 返回值语义全谱＝按需（Storm 域）④0x6f12abd0 137B 体（rehash caller·按名缓存带）体级＝e0326 域候选按需⑤R141 沿留②原样⑥帧带体＝E-0282 域原样。
- 登记面：e0302.md（增补·事实 95）＋台账 R148 节＋tr-render.md 前沿行（R148 置顶·R147 降前序）＋probe_render_mtx22_ev.py/summaries/render-mtx22-ev.txt 两新件＋本节＝工作件 .local/render-mtx17-ev/（recon12/build_blobs6）不入仓。

---

# 续棒六节（R149·2026-12-17 调度续棒令六）

- 基点：fetch 后 HEAD=origin/main=c2aad82d（menu 域一笔先落·三共享档 blob 全等零交集 diff 核）＝台账末节现读 R148＝取号 **R149** 零撞号；render 域无他窗；桥冷零 REA job 沿用。
- 面：R148 沿留④（0x6f12abd0 体级·归属勘正候选）——查库零他源命中＝空洞成立。
- 定谳（e0302.md 事实 96）：①**0x6f12abd0＝渐进式 rehash 触发器**＝53 条 137B ret 4＝(ecx=edx=容器·arg=桶下标)：掩码上限门 0x1fff（8192 桶上界·eax=0 拒扩）→预算扣减（[+0x10] >3 减 3 否则清 0）→空桶门→迁移环预算 inc >0xd（13）触发倍容 rehash（新桶数=掩码×2+2＝2^(k+1)-1 掩码形→[+0x10]=0→call 0x6f127c20 R148 rehash 体→eax=1）／否则渐进走链迁移（eax=0）；caller 恰 1＝0x6f1291be∈旗 0x20 槽分配体（插入路径渐进检查·R144 既档）＝**渐进式 rehash 哈希表业务链收官（Storm 风格 incremental rehash）**＝CModelNameHash×CAnimNameHash 同模板（插入 0x6f1291a0/0x6f778f90→渐进检查 0x6f12abd0→倍容/逐步迁移→查询桶查三实例）。②**域归属勘正候选成立＝0x6f12abd0 属 e0302 域**（NameHash 族模板共用 helper·调 CAnimNameHash rehash＋被 CModelNameHash 槽分配体调＝横跨两实例共用）＝R148「e0326 域候选」措辞勘正（e0326 域＝0x6f12b630 系按名缓存条目机制本体）。常量钉＝掩码上限 0x1fff·预算扣减 3·渐进触发阈 0xd·倍容公式新桶数=掩码×2+2。
- 验证结果（实际输出）：probe_render_mtx23_ev.py `PASS 30 / FAIL 0 / total 30`·--write 双跑同哈希 `990c0aee8927942783893da6720ee35c265d35ce6ff8690b9f35455264238a3a`（摘要 418B 纯 LF）·--check `summary_hash_check: PASS`·首跑零红；MTX22 复核 `PASS 64 / FAIL 0`＋MTX21 `55/55`＋MTX20 `44/44`＋MTX19 `87/87`＋MTX18 `126/126`＋MTX17 `220/220` 零漂移；全量未跑（多窗口令·零 crates）。
- 沿留移交（R150 起）：①R143 沿留①原样②stride 0x50 条目布局全图＝按需（写方在装载带）③Ordinal_590 返回值语义全谱＝按需（Storm 域）④CAnimNameHash 侧渐进触发器同构实例（0x6f77xxxx 区·0x6f778f90 槽分配体内调用站）＝按需⑤0x6f127c20 体第三 caller 面＝运行期他机窗⑥帧带体＝E-0282 域原样。
- 登记面：e0302.md（增补·事实 96）＋台账 R149 节＋tr-render.md 前沿行（R149 置顶·R148 降前序）＋probe_render_mtx23_ev.py/summaries/render-mtx23-ev.txt 两新件＋本节＝工作件 .local/render-mtx17-ev/（recon13/build_blobs7）不入仓。

---

# 续棒七节（R150·2026-12-17 调度续棒令七）

- 基点：fetch 后 HEAD=origin/main=3ea36b3d（＝本窗 R149 提交·零前移）＝台账末节现读 R149＝取号 **R150** 零撞号；render 域无他窗；桥冷零 REA job 沿用。
- 面：R149 沿留④（CAnimNameHash 侧渐进触发器同构实例·0x6f77xxxx 区）——七址查库零他源命中＝空洞成立。
- 定谳（e0302.md 事实 97）：①**CAnimNameHash 侧桶表五件套同构闭环**＝渐进触发器 0x6f7791a0（53/137B·byte-diff 2/137 vs 0x6f12abd0）·rehash 0x6f778b00（208/554B）·resize 0x6f779c60（97/245B）·惰性初始化 0x6f778d90（36/85B）·unlink 0x6f77a0c0（29/67B·R143 既档复用）＝caller 全谱各恰 1/E9 零/imm32 零＝站级同构镜像对合（触发器←0x6f778fae·rehash←0x6f779219·resize←0x6f778bc1+0x6f778da8·惰性←0x6f778f9e＝R147–R149 四站逐一同构）。②第三处渐进触发器 0x6f7768d0＝53/137B·**三实例互 byte-diff 各 2/137**＝同模板三编译实例·caller 恰 1＝0x6f7765be∈第四实例槽分配体＝活站非死码（R142 标签桩带邻域澄清）。③第四实例 rehash 0x6f775d60＝208/554B·diff 4/554·caller 恰 1。④**第四实例槽分配体 0x6f7765a0＝R141 沿留②名单成员业务身份勘正候选**＝64 条 156B ret 0xc 逐指令同形（门→惰性 0x6f776350→触发 0x6f7768d0→vt+4 插入）·caller 恰 3＝{0x6f775fae,0x6f77696f,0x6f7769dc} 活体＝**勘正候选（非独立模型装载域体＝NameHash 模板第四实例槽分配体·归属窗裁定）**；第三惰性初始化 0x6f776350＝36/85B·diff 4/85·内含 resize 0x6f776f60/摘除 0x6f7770e0 第三对偶；其余名单成员（0x6f776b10/0x6f774e20/0x6f120694）原样。
- 验证结果（实际输出）：probe_render_mtx24_ev.py `PASS 61 / FAIL 0 / total 61`·--write 双跑同哈希 `a3ca4c8cf65568d49eddb15f1cf0ff97bce90e3dd69d744c0566dd0daeb68132`（摘要 635B 纯 LF）·--check `summary_hash_check: PASS`·首跑零红；MTX23 复核 `PASS 30 / FAIL 0`＋MTX22 `64/64`＋MTX21 `55/55`＋MTX20 `44/44`＋MTX19 `87/87`＋MTX18 `126/126`＋MTX17 `220/220` 零漂移；全量未跑（多窗口令·零 crates）。
- 沿留移交（R151 起）：①R143 沿留①原样②stride 0x50 条目布局全图＝按需（写方在装载带）③Ordinal_590 返回值语义全谱＝按需（Storm 域）④实例③槽分配体 0x6f7765a0 三 caller 站容器（0x6f775fae/0x6f77696f/0x6f7769dc）体级＝按需（第四实例使用方）⑤R141 沿留②勘正候选裁定＝归属窗（0x6f7765a0＝第四实例槽分配体·其余成员体级原样）⑥帧带体＝E-0282 域原样。
- 登记面：e0302.md（增补·事实 97）＋台账 R150 节＋tr-render.md 前沿行（R150 置顶·R149 降前序）＋probe_render_mtx24_ev.py/summaries/render-mtx24-ev.txt 两新件＋本节＝工作件 .local/render-mtx17-ev/（recon13–14/build_blobs8）不入仓。

---

# 续棒八节（R151·2026-12-17 调度续棒令八）

- 基点：fetch 后 HEAD=origin/main=18414ab4（班中 ee082603/762b46b0/18414ab4＝audio TAIL81-zero/menu R458 先落·三共享档 blob 全等零交集 diff 核）＝台账末节现读 R150＝取号 **R151** 零撞号；render 域无他窗；桥冷零 REA job 沿用。
- 面：R150 沿留④（实例③槽分配体 0x6f7765a0 三 caller 站容器体级）。**查库对勘关键修正＝0x6f775f90＝R141 事实 88 既档「句柄登记体 FUN_6f775f90」命中**（全形＋全局 B＋call 0x6f7765a0＋stpl.h 0xad7/0xad8 全在档）＝零重证引用＋caller 链闭环登记面；0x6f776960/0x6f7769c0＝零他源＝本刀新档。
- 定谳（e0302.md 事实 98）：①**句柄登记体 caller 链闭环＝0x6f775f90→第四实例槽分配体 0x6f7765a0→NameHash 族链（R147–R150）接通**（caller 恰 1＝0x6f774d91∈render 顶层注册体 R141 既档 extent 零漂移复钉·早退站 0x6f774d89 ret 4 对合；全站对合＝Storm!590/全局 B/记录 {键,+0x14 名串 stpl.h 0xad7/0xad8}/TRef 0x6f04f200）。②CONT-b 0x6f776960（32/83B ret 0x10 四栈参版·normalize caller 侧）＋CONT-c 0x6f7769c0（38/94B ret 0xc·normalize 内联 0x6f120694 站）＝**两死码候选本刀新档**（E8/E9/imm32/abs 四通道全零·与活体同构＝模板死码变体带扩谱）。③**全局 B 0x6fbee5d8 业务身份勘正候选补强＝stpl.h 名哈希容器单例（第四实例）**＝imm32 text 站谱恰 6＝{0x6f018261 早期带·0x6f774db3∈注册体·0x6f775c52∈前置哨兵体·0x6f775fa7∈句柄登记体·0x6f94d284/0x6f94d28f thunk 区两站}＝**R141 沿留②「全局 A/B 双管理器身份」B 半边闭合**（A 0x6fbee5d4 半边仍沿留）。④0x6f120688＝FF25 直槽 jmp [IAT 0x6f94e6b8]＝**Storm.dll!Ordinal_507**（导入表机器解析·分配形·509/590 同带既档 join）。
- 验证结果（实际输出）：probe_render_mtx25_ev.py `PASS 43 / FAIL 0 / total 43`·--write 双跑同哈希 `8b80ac8ba0bc3ae1ea65879384d54914c4db9925ee4a9616d372e783c5da8c6b`（摘要 654B 纯 LF）·--check `summary_hash_check: PASS`；自检红一轮 1 笔＝占位清理误钉（0x6f774d89＝R141 既档早退 ret 4 站·机器读数修正）钉值零改动；MTX24 复核 `PASS 61 / FAIL 0`＋MTX23 `30/30`＋MTX22 `64/64`＋MTX21 `55/55`＋MTX20 `44/44`＋MTX19 `87/87`＋MTX18 `126/126`＋MTX17 `220/220` 零漂移；全量未跑（多窗口令·零 crates）。
- 沿留移交（R152 起）：①R143 沿留①原样②stride 0x50 条目布局全图＝按需（写方在装载带）③Ordinal_590 返回值语义全谱＝按需（Storm 域）④**全局 A 0x6fbee5d4 半边身份＝按需**（B 半边本刀闭）⑤两死码候选间接 vt 引用判别＝运行期他机窗⑥R141 沿留②勘正候选裁定＝归属窗⑦帧带体＝E-0282 域原样。
- 登记面：e0302.md（增补·事实 98）＋台账 R151 节＋tr-render.md 前沿行（R151 置顶·R150 降前序）＋probe_render_mtx25_ev.py/summaries/render-mtx25-ev.txt 两新件＋本节＝工作件 .local/render-mtx17-ev/（recon14/build_blobs9）不入仓。

---

# 续棒九节（R152·2026-12-17 调度续棒令九）

- 基点：fetch 后 HEAD=origin/main=e65428c6（零前移）＝台账末节现读 R151＝取号 **R152** 零撞号；render 域无他窗；桥冷零 REA job 沿用。
- 面：R151 沿留④（全局 A 0x6fbee5d4 半边身份·R141 沿留②）——0x6fbee5d4＝R141 既档站级引用在档·身份半边未解＝空洞面。
- 定谳（e0302.md 事实 99）：①**全局 A 0x6fbee5d4＝render 顶层注册/装载族的管理器指针槽**＝imm32 text 站谱恰 5（全在 R141 既档顶层族内·与全局 B 六站广域消费谱对比＝A 族内专用/B 广域）＝注册臂 0x6f774d55/装载臂 0x6f774d73 解引用消费＋teardown 0x6f774dbc 检验→0x6f81a810 注销＋0x6f774ddc 清槽＋**A 初始化体 0x6f774e30＝3 条 11B 微体**（call 0x6f81a750 创建→mov [A],eax·caller 恰 1＝0x6f12a7c0∈按名缓存带＝A 生命周期由按名缓存带启动路径管理·与 R148 rehash caller 同带）。②**结构对＝A 指针槽（三态管理·族内专用）／B 容器本体（直接 this·0x6f7763d0 清理体 59/143B·caller 恰 5·广域消费）**。③**R141 沿留②名单第二成员勘正候选＝0x6f774e20＝4B getter 微体**（mov eax,[ecx+4]·caller 恰 1＝0x6f775c63∈前置哨兵体既档 extent 内＝getter 业务身份解出＝前置哨兵体容器字段读取器·与 0x6f7765a0 R150 勘正同款模式＝名单成员实为小体/微体）。④注册族 teardown 序（teardown 体 [0x6f774da1,0x6f774e18) 119B 39 条＝B 清理 0x6f7763d0→A 注销 0x6f81a810→A 清槽＋0x6fbee600/tag 0x6fa5cf28/行 0x3dd/0x6f04d0f0＝B 先 A 后）。
- 验证结果（实际输出）：probe_render_mtx26_ev.py `PASS 26 / FAIL 0 / total 26`·--write 双跑同哈希 `7d7ceb53be2bb7575d9ee62f0986df27b84dc951cb7dca4b9aac814c055c1400`（摘要 511B 纯 LF）·--check `summary_hash_check: PASS`·首跑零红；MTX25 复核 `PASS 43 / FAIL 0`＋MTX24 `61/61`＋MTX23 `30/30`＋MTX22 `64/64`＋MTX21 `55/55`＋MTX20 `44/44`＋MTX19 `87/87`＋MTX18 `126/126`＋MTX17 `220/220` 零漂移；全量未跑（多窗口令·零 crates）。
- 沿留移交（R153 起）：①R143 沿留①原样②stride 0x50 条目布局全图＝按需（写方在装载带）③Ordinal_590 返回值语义全谱＝按需（Storm 域）④全局 A/B 双管理器身份已双闭（A 指针槽/B 容器·R151+R152）＝R141 名单余下 0x6f776b10/0x6f120694 体级＝装载域窗原样⑤0x6f774e30 A-init caller 0x6f12a7c0 容器体级＝按名缓存带候选按需⑥两死码候选间接 vt 判别＝运行期他机窗⑦帧带体＝E-0282 域原样。
- 登记面：e0302.md（增补·事实 99）＋台账 R152 节＋tr-render.md 前沿行（R152 置顶·R151 降前序）＋probe_render_mtx26_ev.py/summaries/render-mtx26-ev.txt 两新件＋本节＝工作件 .local/render-mtx17-ev/（recon15/build_blobs10）不入仓。

---

# 续棒十节（R153·2026-12-17 调度续棒令十）

- 基点：fetch 后 HEAD=origin/main=2a2af67c（零前移）＝台账末节现读 R152＝取号 **R153** 零撞号；render 域无他窗；桥冷零 REA job 沿用。
- 面：R152 沿留⑤（0x6f774e30 A-init caller 0x6f12a7c0 容器体级·按名缓存带候选）——查库 0x6f12a7c0 count=2（仅本窗 R152 登记）＝空洞成立。
- 定谳（e0302.md 事实 100）：①**0x6f12a7c0＝init 序列桩（5 条 25B 无序言尾跳体）**＝[0x6f12a7c0,0x6f12a7d9)：call 0x6f774e30（R152 A 初始化体·首指令站）→call 0x6f81a4b0（注册族第二原语·0x6f81a4c0 邻体）→call 0x6f197860→call 0x6f12f490→jmp 0x6f1397c0（尾跳接续·无独立返回）＝启动聚合初始化站（按名缓存带内）；caller 恰 1＝0x6f0282d5（0x6f02xxxx 早期带·启动域＝容器体级按需留沿留·该带非体边界扫描形＝cld 指令区）＝**业务链＝启动域→init 序列桩→A 创建（0x6f774e30）→注册族管理器就绪**＝R152 全局 A 身份的创建时序落位（启动时序·非运行期惰性）。②两种生命周期模式并存＝表内惰性/重置模式（0x6f778d90/0x6f776350/0x6f1286c0 三对偶）与显式启动时序（0x6f12a7c0 init 序列桩→A 创建）互补＝R152 全局 A 身份（指针槽·三态管理）创建侧时序落位。③0x6f0282d5 caller 容器＝站级登记（启动域体级按需）。
- 验证结果（实际输出）：probe_render_mtx27_ev.py `PASS 11 / FAIL 0 / total 11`·--write 双跑同哈希 `e2bd150e46400b52b2fe6ff2ef116d3f989a97a886a37193e8ddb77b67c5f25a`（摘要 354B 纯 LF）·--check `summary_hash_check: PASS`·首跑零红；MTX26 复核 `PASS 26 / FAIL 0`＋MTX25 `43/43`＋MTX24 `61/61`＋MTX23 `30/30`＋MTX22 `64/64`＋MTX21 `55/55`＋MTX20 `44/44`＋MTX19 `87/87`＋MTX18 `126/126`＋MTX17 `220/220` 零漂移；全量未跑（多窗口令·零 crates）。
- 沿留移交（R154 起）：①R143 沿留①原样②stride 0x50 条目布局全图＝按需（写方在装载带）③Ordinal_590 返回值语义全谱＝按需（Storm 域）④全局 A/B 双闭＝名单余下 0x6f776b10/0x6f120694 体级＝装载域窗原样⑤0x6f0282d5 caller 容器体级＝启动域按需（0x6f02xxxx 带非体边界扫描形）⑥init 序列桩第二 caller＝运行期他机窗⑦两死码候选间接 vt 判别＝运行期他机窗⑧帧带体＝E-0282 域原样。
- 登记面：e0302.md（增补·事实 100）＋台账 R153 节＋tr-render.md 前沿行（R153 置顶·R152 降前序）＋probe_render_mtx27_ev.py/summaries/render-mtx27-ev.txt 两新件＋本节＝工作件 .local/render-mtx17-ev/（recon16/build_blobs11）不入仓。

---

# 续棒十一节（R154·2026-12-17 调度续棒令十一）

- 基点：fetch 后 HEAD=origin/main=4a6baa62（零前移）＝台账末节现读 R153＝取号 **R154** 零撞号；render 域无他窗；桥冷零 REA job 沿用。
- 面：R153 沿留⑤（0x6f0282d5 caller 容器体级·启动域按需·带非体边界扫描形）——查库 0x6f0282d5 count=2（仅本窗 R153 登记）＝空洞成立。
- 定谳（e0302.md 事实 101）：①**0x6f0281f4＝启动聚合初始化大函数＝151 条 672B ret**（尾 cookie 0x6f771125 站 0x6f02848b＋ret 0x6f028493）＝**全库子系统 init 调度**（37 call 站跨全库带·含本窗站 0x6f0282d5→0x6f12a7c0＝R153 既档）＝**启动入口型**（E8/E9/imm32 三通道全零＝CRT/外部跳入·无库内直呼）＝**业务链收官＝启动域 0x6f0281f4→init 序列桩 0x6f12a7c0（站 0x6f0282d5）→A 创建（0x6f774e30）→注册族管理器就绪＝R152 全局 A 创建时序＝启动聚合函数的子系统 init 环之一**。②**0x6f02xxxx 带体级定位配方**＝短 backward cc-scan 假起点（0x6f028273 `cld` 体内指令假象 1B 假体）——真起点 0x6f0281f4 需 64KB extended backward scan＋cover check＝启动域体级定位配方入档（后续该带体级取证照此）。
- 验证结果（实际输出）：probe_render_mtx28_ev.py `PASS 47 / FAIL 0 / total 47`·--write 双跑同哈希 `04b450e2d22a25985dd61ca5837c04bdb5df2b7eb5cd3faa1bd395c726d176a0`（摘要 386B 纯 LF）·--check `summary_hash_check: PASS`·首跑零红；MTX27 复核 `PASS 11 / FAIL 0`＋MTX26 `26/26`＋MTX25 `43/43`＋MTX24 `61/61`＋MTX23 `30/30`＋MTX22 `64/64`＋MTX21 `55/55`＋MTX20 `44/44`＋MTX19 `87/87`＋MTX18 `126/126`＋MTX17 `220/220` 零漂移；全量未跑（多窗口令·零 crates）。
- 沿留移交（R155 起）：①R143 沿留①原样（模型装载域窗/运行期他机窗）②stride 0x50 条目布局全图＝按需（写方在装载带）③Ordinal_590 返回值语义全谱＝按需（Storm 域）④0x6f0281f4 内 37 call 站的子系统归属与业务名＝按需（启动域使用方谱·归属随各被调域）⑤init 序列桩第二 caller＝运行期他机窗⑥两死码候选间接 vt 判别＝运行期他机窗⑦帧带体＝E-0282 域原样。
- 登记面：e0302.md（增补·事实 101）＋台账 R154 节＋tr-render.md 前沿行（R154 置顶·R153 降前序）＋probe_render_mtx28_ev.py/summaries/render-mtx28-ev.txt 两新件＋本节＝工作件 .local/render-mtx17-ev/（recon17/build_blobs12）不入仓。
