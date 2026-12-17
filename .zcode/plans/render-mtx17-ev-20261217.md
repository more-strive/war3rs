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
