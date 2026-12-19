# 任务记录：MENU-MAPLIST8-EV（menu 台账 R512·纯取证零码·证据节名谱顺延 MENU-MAPLIST10-EV）

- **窗口**：menu/glue 线取证窗（ZCode 派工体系窗·GLM-5.3-Flash·调度基点 HEAD=189e7c6d7）。前系会话 sess_b82f214b（MENU-MAPLIST7-EV·R509/R510/R511 三棒）开工 ListSessions 核态＝idle 已收班（updatedAt 14:55Z 早于本窗派发），其留盘件零发现；同面零并行窗。班中收调度续跑令一次（本窗停轮·任务面未见落库）＝自中断处续做：先 fetch 重核 HEAD/台账末节/盘面归属/共享档 blob 基点，已完成步骤（查库/侦察/builder）不重做。
- **目标**：menu 台账 R511 节沿留移交①②（取号 R512）＝①**FUN_6f397660 329 条 SEQ 全展开**（R511 已定谳 CReplayPanel::slot9·大体拆段沿留）②**0x6f3bae40 业务名**（R511 体语义站·查库 join 既档判定）。③0x6fbb80c4 模式表运行期填充源／④0x4009xxxx ID 带＝运行期承原样不自取。
- **证据 ID／资源依赖**：E-0273（域·增补节 MENU-MAPLIST10-EV）；R511＝3b6317c17；既档 join 面＝E-0255（CResourceBar::slot9『帧建主体』）／e0209（CUpperButtonBar slot9『四子按钮装配』·SimpleReplayPanel FDF 子帧型·FUN_6f090b00 本地化字串）／e0246 批 ab S12＋批 ac S3·S5（0x6f3bae40·0x6f3be5c0 own-body 41/147 条）／E-0231（通知体·读取体）／E-0222（四层解析作用域）／E-0213（置态）／E-0111（置渲染文本）／E-0061（双标志域设置器）／E-0169（根 slot9 walk）／E-0124（版本化名解析族）／E-0264（设范围）／E-0279（12 槽表重填）／E-0338（双字段 setter）／E-0333（CReplayButton 表）／e0009·e0111 摘要（REPLAY_TOOLTIP_* 键）。Game.dll sha256 e04d1716…0c3a 动前实跑一致（探针 S0）。零 REA job（零桥 capstone＋PE 直读）·零 War3.exe·零 attach·零运行期探针·零视觉判读·零 unicorn/执行台·零 crates。
- **对账**：开工 fetch 后 HEAD==origin/main==189e7c6d7＝调度基点零前移＝台账末节现读 R511＝取 R512 零撞号（「第512轮」pickaxe 台账零命中）＝件名谱 maplist7/8/9 已被 R509/R510/R511 占＝本刀探针/摘要/证据节名顺延 **MAPLIST10**（ls-files 零占用·任务记录沿派工名）＝盘面他窗在途件零触碰零卷入＝续跑令后重核＝本地 HEAD 一度领先 origin（battle R577 e54f6090d 未推叠顶·零共享档交集）后 fetch 推平＝班中同轨新窗 MENU-CAMPLOAD-EV 取 R513（e0270/e0316 面·与本窗零交集·其台账节/前沿行若先落则本节前插）。
- **查库先行**：全库 python 单遍检索（阳性对照 CReplayPanel 51 命中）＝①「6f397660」51 命中仅本世系自档（e0273 R510/R511 行·maplist8/9 探针·e0124 callers 清单·e0333/e0294 宿主表）＋体内地址「6f397a4f」零命中＝**全 SEQ 零在档＝空洞成立**；②「6f3bae40」33 命中＝e0246 批 own-body 转录行＋e246ab/e246ac 摘要 S12/S3/S5（[0x6f3bae40,0x6f3baeb3) 41 条 sha e59d61e5…）＋e0231『FUN_6f3bae40 通知』＝**命中即闭→语义精化**；callee 族 join 见上。
- **实现范围（取证闭合·①②＋勘正两笔＋新钉四件）**：
  - **① FUN_6f397660＝CReplayPanel::slot9＝帧建主体**：[0x6f397660,0x6f397b5e) ret_cc2 329 条 1278B 全 SEQ 钉（体字节 sha256 da1252e608cb1f0417fe3b1c59aeb3432436752efffbfb755d936fdedf33db04）＝线性解码首尾相接·单 ret 8 @0x6f397b5b·14 跳转站靶全落指令边界·零外靶·两栈参体内零读＝八段拆分（段界取 call 站相界）＝SEG0 序言 17／SEG1 查帧门＋进度条范围 23／SEG2–5 四钮 51/50/50/50／SEG6 文本帧＋视野菜单＋勾选框 75／SEG7 尾声 13。四钮参数表＝{行 105/114/123/132·码 0xe0064..67·[esi+0x134+4k]·Replay{Pause,SpeedUp,SpeedDown,Restart}Icon+Disabled·REPLAY_TOOLTIP_*}。
  - **勘正①（R511 错接·历史节原文不回改）**：『CControl vt 0x6f95cbf4 slot9 基值 0x6f099210＝覆写关系·渲染覆写体』＝错接——RTTI 机读＝CReplayPanel→CSimpleFrame→CLayoutFrame（＋CObserver/TRefCnt@0x124 多继承）·vtable 0x6f993b34 27 槽对 CSimpleFrame 基表 0x6f95c8a4 仅覆写 slot2/slot9·CSimpleFrame::slot9 缺省 0x6f0b9650 `mov eax,1; ret 8`·CControl 表 68 槽基链无 CSimpleFrame。**勘正②**＝同形先例 join（CResourceBar::slot9／CUpperButtonBar slot9）→业务名＝帧建主体。
  - **EH 帧称谓精化**＝C++ EH（__CxxFrameHandler3·FuncInfo 0x6fafba64 magic 0x19930522·maxState 4·nTryBlocks 0·nIPMap 0·unwind 4 funclet→call 0x6f019a00 裸 ret 桩）非 __try/__except。
  - **新钉**＝布点体 FUN_6f39b7c0 34 条（0.032f×2·x=k×0.0346f·y=0.003f）／ctor FUN_6f383b90 47 条（内嵌 CObserver@[this+0x124] vt 0x6f993ba4·0x6f7c0480 注册 0xe006b·0.3f）／事件码族 0xe0064/65/66/67/6a/6b/6c／三查找包装体同模板实例（内层三体 60 条归一恒等·差异位 13/14）。
  - **② 0x6f3bae40＝回放速度倍率标签刷新体**：41 条既档零漂移 join（行级解析对拍）＝读速度分数→'%dX'／'%d/%dX'→置渲染文本 [this+0x154]＝census E8 恰 3＝精化 e0231/e0246『通知体』与『门 0x6f355620』（实例 getter）。
- **未决项（新增·零猜测）**：①slot9 钩调用契约（调用者/频度·两栈参语义·门空返 0 是否重试）＝静态间接派发不收敛②观察者子表 slot3=0x6f3a0660 事件分发 own-body③vt[27](0) 于 ReplayStatusBar 类槽语义·[0x6fbe4238]+0x34 子对象语义（运行期）④0x6f0bba40 91 条全 SEQ⑤R511 沿留③④承原样。
- **可写刀评估**：零新增——①未闭＝slot9 契约不闭合，不挂可写刀。
- **验证结果**：探针 evidence/parsers/probe_menu_maplist10_ev.py **488/488 SELF-CHECK ALL PASS**＝--write 双跑＋--check 复跑同哈希 sha256 08f6f7724bc7e9b5d5f6f6f79407b6fee8d731d94b591f8831c7563376fac097（摘要 evidence/summaries/menu-maplist10-ev.txt 36717B 纯 LF 538 行·探针 sha256 43b8211045a3fc9dbd6f47a7f08f685a3ec466d7d17c8ddec0dd1a1100a71b2e 104148B）＝钉值生成器 .local/menu-maplist8-ev-r512/build_probe10.py 机械产出零手抄（harness 段逐字复用 R511 探针·provenance token 生成期对 HEAD blob 核存在）＝**全量未跑（多窗口令）**（纯取证零码刀无 cargo 行为面）。
- **坑实录（生成期/侦察期自检红十八笔·全检查侧·机器读数为准改检查侧零钉值改动）**：
  1. builder 关系断言站下标手推 off-by-one（五笔）＝布点 this 取 i_mb-1（实为 member 存站·真 i_mb-3）／贴图实参 push eax 取 res+1（实为 res+2·res+1＝接收者装载）／memcpy cap·buf 取 mc-3/mc-2（实为 mc-4/mc-3·钮 4 变体前移至 mc-6/mc-5＝窗内搜索）／事件路由 lea edi 仅钮 0 一次（edi 跨钮复用）／SEG6 站次序 nth 手推——lesson「站址禁手推」再犯形。
  2. 布点体内联常量 0.03125 手估→机读 0.032f（0x3d03126f）。
  3. 查找体内层「指令级归一恒等」判据＝仅掩 10 位地址记法→次体位移 0x18/0x68 异＝改全 0x 记法掩码（归一恒等 60/60）＋原始差异位表另钉（13/14）。
  4. 包装体差异位口径三笔＝raw 对 normalized 比恒不等／期望 [6] 实为 [6,8]（je 绝对靶·基址位移伪差）／地址比对 vs 指令下标——lesson「孪生体字节 diff 伪差」同族。
  5. iat_name 16384B 宽窗误落首描述符（假归属 COMCTL32.dll）→按描述符自身 thunk 逐槽匹配（Storm.dll!#578/#401/#501）。
  6. 串表误收首字节零的数据常量（0x6f9517c0→''）→滤。
  7. 模板变量 `_e` 遮蔽 harness e_lfanew（struct.error）——lesson「循环变量遮蔽助手函数名」同族。
  8. 探针自检红三笔＝callee 集取站址非靶址／EH 状态站 int 对 hex 串同型坑／包装体差异位。
  9. 摘要格式 `%d` 误喂列表（--write 前预览抓出＝先内存 build_summary 再落盘）。
  10. provenance token 转录漏反引号（生成期 HEAD blob 核存在闸拦）；token IAT_NAMES 双命中计数。
  11. recon 两笔＝RTTI CHD 指针取 TD+16（实为 COL+16）／前邻体 cc 回扫撞指令内 0xCC 立即数（lesson 131 复发形→`55 8b ec` 候选＋线性包含＋界恒等）。
- **账目**：docs/evidence/e0273.md（增补·MENU-MAPLIST10-EV 节·BLOBFILE 自 HEAD blob 纯 LF 尾追加·显式 --base）＋.zcode/plans/menu-parity-ledger.md（R512 节·R513 节先落则前插）＋docs/tracks/tr-glue.md（前沿 R512 置顶·动态锚 R511 行 1:1 前插）＋docs/EVIDENCE.md（E-0273 行增补列尾加 token＋早段瘦身迁详情档·≤160·单段≤50·混合行尾行级字节替换·CR 守恒·游离断言）＋evidence/parsers/probe_menu_maplist10_ev.py＋evidence/summaries/menu-maplist10-ev.txt 两新件（PATH=blobfile 等号形）＋本任务记录（工作树形）。crates/ 零触碰；盘面他窗在途件（sdbhost20 两 M·render q2teardown 写码四件·campload 探针）零触碰零卷入；工作件留 .local/menu-maplist8-ev-r512/（zb.py/recon1–6/libsearch/build_probe10/template×3/patch×2/日志）不入仓。
- **沿留移交（R513 起·按需域窗）**：①slot9 钩调用契约②观察者 slot3=0x6f3a0660 事件分发 own-body③vt[27](0)／[0x6fbe4238]+0x34 语义（运行期）④0x6f0bba40 91 条全 SEQ（按钮域窗）⑤0x6fbb80c4／0x4009xxxx（承原样）。**R511 沿留①②就此闭合**·落库即收班不自任接续〔落库即补位制〕。

## 提交后复核节（2026-12-20 收班补录·纯文档）

- **提交**＝5d7588523ba59c2aec767f7ffcb0d139bb166f1f（window_stage commit·显式 --base f7f97b9cb〔班中 HEAD 两度前移：e54f6090d battle R577 推平→f7f97b9cb render R242 落库·均零共享档交集·blob 自落位前一刻 HEAD 重造〕·7 件 1336 insertions/1 deletion·git show --stat 核清单全符）＝增量核验＝e0273 前缀恒等＋9813B／台账前缀恒等＋9817B（尾节 R509–R512）／tr-glue 仅第 10 行插入 1 行（未触区恒等·顶行序 R512→R511→R510→R509）／EVIDENCE 仅 E-0273 行一字段替换（CR 397 守恒·增补格 132 字·段长 11/31/28/24/34）／探针·摘要 blob sha 与盘面一致＝push attempt 1（代理）rc=128 TLS eof 已知瞬态·attempt 2（直连）成功＝ls-remote 复核 origin/main==5d7588523ba5==本地 HEAD。
- **evidence_index_format 实跑读数**＝cargo test --workspace --test evidence_index_format EXIT=0·**6 passed 0 failed 0 ignored**（表结构连续无空行/开发增补整格上限/行序 id 升序且唯一/标题56状态枚举日期规范/开发增补单段上限/链接格式与详情档在档 全 ok·暖启动零 Compiling·日志 .local/menu-maplist8-ev-r512/eif_test.log·工具链真身目录前置 PATH 1.100.0）＝**全量未跑（多窗口令）**。
- **收尾复核**＝git status --porcelain 现读＝本窗件零残留；盘面余件全他窗在途（sdbhost20 两 M·campload 探针/摘要两 ??）零触碰零卷入。工作件留 .local/menu-maplist8-ev-r512/ 不入仓。
