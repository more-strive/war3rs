# MENU-CASE1SEQ-EV 任务记录（2026-12-20）

## 目标

menu 台账 R521 节沿留移交①兑现＝loadingpump case1 体（FUN_6f2d58b0，[0x6f2d58b0,0x6f2d59bf) 271B/81 条）全体逐支指令级 SEQ 转录（逐条真址＋跳转目标落位），钉死 0x6f2d59bf 界内满标度支位置与会话结束支，机械裁定 R521 问句（会话结束支是否改走零延迟 arm 再满标度）。裁定结果只落档不落码（写码面归独立写码窗，闭合后同笔挂 tr-glue 可写刀）。台账轮号 R522。

## 证据 ID 与资源/REA 依赖

- 消费既档：E-0271（e0271.md——事实③槽3 三分支/事实④语义级旧读法/增补·SEQ-EV（R520·双 arm 站钉值＋flat SEQ 双体在库 PIN）/消费注记四（R521））；E-0238③（满标度投递）；e0287 事实⑮（CaseTimer 五字段域）。
- 在库探针：evidence/parsers/probe_e0271c_menu_seq_ev.py（R520·PIN 含 case1_f2d58b0 flat SEQ 81 条＋armwait_f2ed9d0 30 条＋tcomplete/slot3 门序面）。
- 零新 REA job（查库先行：FUN_6f2d58b0/FUN_6f2ed9d0 全 SEQ 在库 PIN 引用即闭；逐条真址/跳转落位空洞成立本窗零桥 capstone 执行）。
- 目标二进制 Game.dll sha256 e04d1716…0c3a 动前实跑一致。

## 实现范围（纯取证零码·crates/ 零触碰）

1. **逐条真址升级**：recon1.py capstone 解码两体 81+30 条全 SEQ（va/size/bytes/text），与在库 PIN flat SEQ 对拍零 diff（R520 机器读数未变复验）；六个跳转目标（0x6f2d59b5/0x6f2d5919/0x6f2d59a5/0x6f2d5963/0x6f2d597e/0x6f2d59ae）与 armwait 三目标（0x6f2eda22）全部落位体内指令起点；E9 双体零。
2. **R521 问句机械裁定**：①「改走零延迟 arm」成立——会话结束路（装载中∧mode==0 稳定）＝0x6f2d593c je→0x6f2d5963 复核段→0x6f2d5973 je→0x6f2d597e 复核段→复核落空（0x6f2d5985 je/0x6f2d598e jne 均出）→零延迟 arm 站 0x6f2d5996（[esp]=eax=0）→ret 1；块 C [0x6f2d597e,0x6f2d59a4] 内无投递(2) 无完成体调用。②「再满标度」否定——arm 内 push 1（6a01）call 0x6f2e72b0＝满标度原语参数 1（音频链·ArmWaitOutcome 激活链既档 join）→0x6f09c6f0→vt 槽7(1)→comiss 0x6f2eda0a jae（delay=0）→不建 timer；参数 1≠满标度(2)。
3. **满标度支位置钉死**：块 D [0x6f2d59a5,0x6f2d59b5)：push 2@0x6f2d59a5→投递站 0x6f2d59a9→完成体前置 0x6f2d59ae→完成体站 0x6f2d59b0；四入口 {0x6f2d5933/0x6f2d596a/0x6f2d5985/0x6f2d598e}。
4. **事实④旧读法勘正候选三分**（e0271.md 增补·SEQ-EV2 落档·历史节原文不回改）：a. 会话结束路＝零延迟 arm（旧读法两半皆否）；b. remaining≤0 路（装载中·会话活）＝完成体直调（0x6f2d597c jae→0x6f2d59ae·跳过直投(2)·投递(2)由完成体条件门承载一次·tcomplete 门序既档 PIN join）；c. 非装载中路＝case1 直投(2)+完成体（完成体内门关·单投）；状态4 早退支＝0x6f2d58cf je→0x6f2d59b5 合流尾 ret 1。
5. **armwait 门失败尾机读注记**：三 jcc 全落 0x6f2eda22 pop esi 尾块无 mov eax＝返回值未置（机读照录）。
6. **挂刀**：tr-glue.md 可写刀「loadingpump pump_case1 三分失效路勘正落码（待落码）」——pump_case1 else 支三分重构＋pump_case2 双投注记同步勘正＋模块头注记同步；验收入口＝lib loadingpump 既有 8 测改写＋slot55_loading_band_e0287b 对拍＋摘要件期望值源。

## 未决项／沿留移交（R523 起·按需域窗）

- timer 静态面四体 own-body 值域承原样（R521②·域窗）。
- CKeyEvent→CEventTimerEvent 常量改名勘正（域窗）。
- E-0271 未决①逐消息映射＝P3 网络域（承原样）。
- 运行期接线（arm_wait 到期真机时序＝运行期他机承原样）。
- FUN_6f0572e0 另三站宿主域 {0x6f02749b/0x6f028442/0x6f791f4c}（R520 沿留①承原样·余量面本窗班内未取）。
- pump_case1 三分失效路勘正落码（可写刀已挂·写码窗）。

## 验证结果

- 探针 evidence/parsers/probe_e0271d_case1seq_ev.py **48/48 SELF-CHECK ALL PASS**＝--write 双跑＋--check 复跑同哈希 sha256 e4791115d403e26215623ee5966dc08946787a23136f085ddec3351a3c139180（摘要 evidence/summaries/e0271d-case1seq-ev.txt 12921B 纯 LF）。
- PIN/STATIONS=builder .local/menu-case1seq-ev-r522/{recon1.py→facts.json→gen_probe.py＋probe_template.py} 自 Game.dll 机械读数注入零手抄；R520 join 断言全中 {ecx=esi 站 0x6f2d594d/0x6f2d5991·mode 站三 0x6f2d5935/0x6f2d596c/0x6f2d5987·早退支 0x6f2d59b5}。
- 生成期自检红 8 笔全检查侧（builder norm format 串/case1 三出口断言条数/armwait push 1 双实例未取 fs 紧邻/探针 ST 字符串未归一 int/S7a 块C callee 集未排 mode 站/S7c +1 应 +2/S8 hex 串比 int 列表/mode_sites 重复转换）＝机器读数零改动。
- 触及 docs/EVIDENCE.md 加跑 evidence_index_format **6 passed 0 failed**（盘面 sha256 前后对拍 IDENTICAL 13f1979f…）。
- 全量未跑〔多窗口令〕。

## 对账与账目

- 开工 fetch HEAD==origin/main==08832dfa1（调度基点同点·首 fetch 撞 TLS eof 重试后取读）＝台账末节现读 R521 取 R522（「## R522」零占用）＝件名谱 case1seq/e0271d 零占用＝sentinel clean＝盘面他窗在途件零触碰零卷入。
- 班中基点前移三笔 {RENDER-LEASEDEEP-EV R248/BATTLE-CAMDEEP-EV R588/07d27e458 链}＝与本面（e0271.md SEQ-EV2/tr-glue 前沿+可写刀/E-0271 行/menu 台账）零行为交集·落库前现读终基 fff9c0fe6·四共享档盘面 vs 终基 blob 差异恰为本窗改动（git diff 核验）·显式 --base。
- 账目＝docs/evidence/e0271.md（增补·SEQ-EV2·纯 CRLF 档二进制尾追加·CR 226→235 守恒断言）＋docs/tracks/tr-glue.md（前沿 R522 置顶·动态锚 1:1 前插·未触区字节恒等断言内置＋可写刀行尾挂刀）＋docs/EVIDENCE.md（E-0271 行增补列早段瘦身「MENU-EV3：未决③④闭（门三体＋FUN_6f30e610 十站 tag 表）」→「MENU-EV3 未决③④闭」＝承载=MENU-EV3 增补节头在档机械核＋尾 token「；CASE1SEQ-EV 逐支 SEQ＋问句裁定（R522）」格 134→137≤160·段全≤50·行级字节替换·CR 总数守恒 397·恰一行差）＋evidence/parsers/probe_e0271d_case1seq_ev.py＋evidence/summaries/e0271d-case1seq-ev.txt 两新件（PATH=blobfile 等号形）＋本任务记录（工作树形）＝crates/ 零触碰＝工作件留 .local/menu-case1seq-ev-r522/（recon1·facts.json·gen_probe·probe_template·build_docs2）不入仓。
