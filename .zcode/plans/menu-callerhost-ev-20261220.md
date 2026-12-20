# MENU-CALLERHOST-EV 任务记录（2026-12-20·续棒二）

## 目标

R522 节沿留移交⑤兑现（调度续棒令·台账号 menu R524·R523 由在跑写码窗 MENU-CASE1FIX-W 占谱未落库）＝FUN_6f0572e0 另三站宿主域 {0x6f02749b∈0x6f02 引导带/0x6f028442/0x6f791f4c}（R520 沿留①余量面）。裁定结果只落档不落码。

## 证据 ID 与资源/REA 依赖

- 消费既档：e0302（0x6f0281f4 启动聚合初始化大函数 extent＋37 call 面·R154 RENDER-MTX17 续棒十一窗）；e0132 事实 D（0x6f027480 自动录像像路径身份）；e0204（0x6fbb80d4 boot init 标记全局）；e0341（0x6f7ad9d0 Warden/BattleNetChat 构造域 join·0x6f7b04a0 GameStore 构造域 E-0067 join）；e0291（0x6fbee658 回调桶锁管理器·0x6f152af0 lock 族带）；在库探针 probe_render_mtx28_ev.py（0x6f028442 站 census 复钉）。
- 零新 REA job（查库先行：0x6f028442 宿主引用即闭；0x6f02749b/0x6f791f4c 宿主空洞成立本窗零桥 capstone 执行）。
- 目标二进制 Game.dll sha256 e04d1716…0c3a 动前实跑一致。

## 实现范围（纯取证零码·crates/ 零触碰）

1. **三站宿主域全谱闭合**：0x6f028442→宿主 0x6f0281f4（e0302 既档引用即闭零重证）；0x6f02749b→宿主 0x6f027480（[0x6f027480,0x6f0274ad) 45B/11/2 E8/E9 零·裸 ret 单出口汇流尾·候选起点线性覆盖＋站前流零 int3＋最近 cc 墙归容）；0x6f791f4c→宿主 0x6f791f40（[0x6f791f40,0x6f791f8e) 78B/36/5 E8/E9 零·fastcall 双出口 ret 对）。FUN_6f0572e0 E8 caller 谱恰 6 站全部宿主归容完成＝R520 沿留①收口。
2. **宿主 A 0x6f027480 门结构**：0x6f152af0（edx=1·锁原语族）→[0x6fbb80d4]（e0204 boot init 标记）对账门→getter(0)（站 0x6f02749b）→尾调 0x6f30d780（新钉站）。
3. **宿主 B 0x6f791f40 链结构**：0x6f794a40（新钉）→getter(0)（站 0x6f791f4c）→0x6f7ad9d0（e0341 join）→0x6f7b04a0（e0341 E-0067 join）→结果 esi==1→0x6f7920e0(ecx=0x6fbee658)＋[ebx] 写站；vt[0](obj,1) 拆调站；两路返 esi。

## 未决项／沿留移交（R525 起·按需域窗）

- 新钉 callee 四站 own-body {0x6f30d780/0x6f794a40/0x6f7920e0/0x6f152af0}＋宿主 A/B caller 谱（宿主域窗按需）。
- R521②常量改名（域窗）·E-0271 未决①（P3 网络域）·运行期接线（他机）承原样。

## 验证结果

- 探针 evidence/parsers/probe_e0271e_callerhost_ev.py **30/30 SELF-CHECK ALL PASS**＝--write 双跑＋--check 复跑同哈希 sha256 094af680b920dd7ecaedac58c35d4278622445e7c25ef7443228d537665091a0（摘要 evidence/summaries/e0271e-callerhost-ev.txt 5638B 纯 LF）。
- PIN=builder .local/menu-callerhost-ev-r524/{recon1.py→facts.json→gen_probe.py＋probe_template.py} 机械注入零手抄；生成期自检红 6 笔全检查侧（recon disasm 元组扩位解包链/is_ins_start int3 判据缺/builder lines 注入/norm format 串/变量名/探针 dict items()——recon 重跑 extent 恒等·机器读数零改动）。
- evidence_index_format **6 passed 0 failed**（盘面 sha256 前后对拍 IDENTICAL 4ede3104…）。全量未跑〔多窗口令〕。

## 对账与账目

- 续棒令受理＝开工 fetch HEAD==origin/main==b0431438d（上轮 c3af9145f 后五笔全非 menu 域零交集）＝台账末节现读 R522 取 R524（R523=CASE1FIX-W 占谱未落库·调度令指定顺延·「## R524」零占用）＝件名谱 callerhost/e0271e 零占用＝sentinel clean。
- **班中并发覆写事件**：evidence_index_format 首跑后盘面哈希变（1242dd79→07876269）＝在跑写码窗 CASE1FIX-W 盘中并发写 EVIDENCE.md（旧态镜像窗口期）——复检 E-0271 行现态＝160 含 token（写入竞态中间态假象·终态正确）；随后发现 **E-0335 行盘面为旧态**（INPUTEV5 落库 35bb49869 后盘面未同步其行新态＝形态㉜ temp-index 提交后共享档盘面静默未同步）＝手工合并：E-0335 行取 HEAD blob 态（INPUTEV5 token 恢复）＋E-0271 行保留盘面态（我 R524 token）＝合并后盘面 vs HEAD blob 恰一行差＝再跑索引测试 6 passed＋哈希守卫 IDENTICAL。
- 班中基点前移两笔 {b0431438d（REGCHAIN audio 95）→35bb49869（INPUTEV5 R591）}＝与本面零行为交集（EVIDENCE 仅 E-0335/E-0340 行与本面 E-0271 行行级不相交）·落库前现读终基·显式 --base。
- 账目＝docs/evidence/e0271.md（增补·CALLERHOST-EV·纯 CRLF 尾追加·CR 235→241 守恒）＋docs/tracks/tr-glue.md（前沿 R524 置顶·动态锚 1:1 前插·未触区恒等断言）＋docs/EVIDENCE.md（E-0271 行尾 token「；CALLERHOST 三站宿主域（R524）」格 137→160 恰顶·恰一行差·下一窗触此行须先瘦身＋E-0335 行盘面同步恢复）＋evidence/parsers/probe_e0271e_callerhost_ev.py＋evidence/summaries/e0271e-callerhost-ev.txt 两新件（PATH=blobfile 等号形）＋本任务记录（工作树形）＝crates/ 零触碰＝工作件留 .local/menu-callerhost-ev-r524/ 不入仓。
