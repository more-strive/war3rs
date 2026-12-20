# 任务记录：RENDER-LEASEDEEP2-EV（render 台账 R249·纯取证零码·R248 沿留①②兑现）

- **日期窗**：2026-12-20（ZCode 派工体系窗·GLM-5.3-Flash·render 线取证窗·同会话续棒〔本会话前身 RENDER-LEASEDEEP-EV R248 已落库 fff9c0fe6 收班〕）
- **目标**：R248 节沿留移交①（垫转发真域 0x6f1581a0/0x6f1581b0 与 0x6f157f90/0x6f157740 own-body）＋②（宿主 0x6f1587e0 与 0x6f157440/0x6f157460/0x6f1574a0 own-body）取证闭合；沿留③–⑦不自取。

## 证据 ID 与资源依赖

- 主档：docs/evidence/e0291.md（本笔落「取证注记二十二」·R248 aux 形升级 own-body／销案）
- 既档 join：R245 链头 0x6fbe2094 站谱/entry 布局（注记十七）·R248 垫对/宿主域谱/0x6f157f36 init 站（注记二十一）·**e0226『thunk_FUN_6f157440 终止』COsThread 'EvtShutdown' 语境**（caller 侧·本窗 own-body 语境 join）
- 目标二进制：Game.dll sha256 e04d1716…0c3a（动前实跑一致）
- 零新 REA job（查库先行：8 地址仅命中 e0291 R248 aux 形＋e0226 caller 侧＝own-body 空洞成立）

## 实现范围（取证闭合清单）

- **①垫转发真域判读收口**：0x6f1581a0/0x6f1581b0＝**A/B 单元临界区退出共享尾块**（13B/3 孪生＝push [0x6fbe0c50]/[0x6fbe2078]→LeaveCriticalSection [0x6f94e284]）＝非独立业务函数＝编译器共享退出路径块·E9 尾跳汇入谱 A/B 完全对称（{490/5c9/5e2/68a}｜{4d0/659/672/69a}）＋E8 直调九宿主域全闭
- **销案一件＝0x6f157740 体内伪入口**（prev16 无 cc＋host_of2→0x6f157700＋head `0c68982f966fe8a5` 垃圾解码铁证＝站落 h700 体内 push 指令中段）＝R248 aux「75B/30」形撤销·勘正候选入档（lesson 131/216 家族）
- **②宿主域七体 own-body 全 SEQ**：链头插入体对 460/4a0（53B/14 孪生＝[0x6fbe0c6c]/[0x6fbe2094] 头插＝R245 链头写方逐位 join）＋装配体对 000/020（20B/8 孪生＝A/B 节点装配全链 {alloc→init→链头插→Leave}）＋位旗置位体对 f70/f90（19B/5 孪生＝or [eax*4+表基+0x10],0x80000000）＋锁获取编排体 7e0（109B/41·虚表槽形零直调＝A 单元 Enter 编排层）＋句柄关闭体 440（24B/10＝CloseHandle＝e0226 语境 join）

## 未决项（沿留移交 R250）

①0x6f158910 尾域 0x6f174d40 own-body（本窗带界）②句柄关闭 caller 宿主域 {210/510/8470} own-body ③分配原语 0x6f157040/100 own-body ④链头站谱宿主面余件（R245 承原样）⑤分派族低频宿主（R248 沿留⑤承原样）⑥NetProvider 宿主域（e0341 域窗承原样）⑦vt[0] 运行期（运行期他机承原样）

## 验证结果（实跑读数）

- 新探针 evidence/parsers/probe_render_leasedeep2_ev.py：**116/116 SELF-CHECK ALL PASS**＝--write 双跑＋--check 复跑同哈希 sha256 f6eedd00810733e72f248abec88a06fafdcea5a02f0e1efb7729471c8b6ad044（摘要 evidence/summaries/render-leasedeep2-ev.txt 7364B 纯 LF·探针 28474B）
- 在库探针开工验收：probe_render_leasedeep_ev.py --check SAME a9c4ee88（660/660）
- 生成期自检红 12 笔全检查侧（census int/str 类型十笔·站址手推一笔 t440_call_close 0x6f15746a→0x6f15744a＝gen_probe 机读为准·lit bool/int 分支序一笔）＝机器读数为准改检查侧零 PIN 值改动
- evidence_index_format：受保护 swap＝**6 passed 0 failed**·恢复对拍 IDENTICAL
- 全量未跑〔多窗口令〕

## 对账与账目

- 开工 fetch HEAD==origin/main==fff9c0fe6（零前移）＝台账末节现读第248轮＝取 R249（「第249轮」零占用·「取证注记二十二」零命中·件名谱 leasedeep2 零占用）
- 盘面他窗在途（EVIDENCE.md M＋e0271 系＝MENU-CASE1SEQ-EV 只动 E-0271 行＝E-0291 行级异列零重叠·audio regchain ??＝AUDIO-REGCHAIN-EV 同档异列·sdbhost20 两 M·q2sub ??）零触碰零卷入
- 账目＝e0291.md（注记二十二·BLOBFILE 纯 LF 尾追加·显式 --base）＋台账 R249 节（同款）＋tr-render（前沿 R249 置顶·1:1 前插·未触区恒等断言）＋EVIDENCE.md（E-0291 行增补列瘦身两笔迁详情档＋尾 token「；锁面纵深二（R249）」·格 156≤160·段最长 28≤50·CR 397 守恒·恰一行差）＋两新件（PATH=blobfile 等号形）＋本任务记录（工作树形）
- 工作件留 .local/leasedeep2-ev-r249/ 不入仓
- 红线自查：零 War3.exe 启动/attach/运行期探针·零视觉判读·零 unicorn/执行台（护栏 FreeVirtualMemory≈41.3GB PASS）·零新 REA job·sentinel --fix·window_stage commit
