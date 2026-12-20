# 任务记录：RENDER-LEASEDEEP3-EV（render 台账 R250·纯取证零码·R249 沿留①②③兑现·末次续棒）

- **日期窗**：2026-12-20（ZCode 派工体系窗·GLM-5.3-Flash·render 线取证窗·同会话末次续棒 2/2 到限交棒〔前身 RENDER-LEASEDEEP2-EV R249 已落库 274a625d1 收班〕）
- **目标**：R249 节沿留移交①（0x6f158910 尾域 0x6f174d40 own-body）＋②（句柄关闭 caller 宿主域 {0x6f157210/0x6f157510/0x6f158470} own-body）＋③（分配原语 0x6f157040/0x6f157100 own-body）；沿留④–⑦不自取。

## 证据 ID 与资源依赖

- 主档：docs/evidence/e0291.md（本笔落「取证注记二十三」·R249 aux 形升级 own-body）
- 既档 join：R249 句柄关闭体 0x6f157440/壳对 0x6f157680/90/thunk 0x6f158910（注记二十二）·**e0328『cs_init 0x6f157040(CS@0x6fbb8800)』＋动态初始化桩 A 0x6f002490/B 0x6f0025a0**（caller 侧既档称谓·本窗 own-body 逐位 join）·**e0341『FUN_6f771ab4(…,FUN_6f157100,FUN_6f1571f0)』参传形**＋e0328 EvtSched 域 extent（0x6f05e4a1 dw 站）
- 目标二进制：Game.dll sha256 e04d1716…0c3a（动前实跑一致）
- 零新 REA job（查库先行：4 址仅命中 e0291 自身叙述＋2 址命中 e0341/e0328 caller 侧＝own-body 空洞成立）

## 实现范围（取证闭合清单）

- **①域指针分发小体**：0x6f174d40＝8B/3（push ecx; call [0x6fbe3a28]; ret＝.data 函数指针域间接分发·非 IAT）＝唯一 caller 0x6f158910（R249 既档 thunk）逐位 join＝非转发＝分发面收口
- **②句柄链纵深**：0x6f157210 28B/12（关旧句柄＋重装 0x6f1574e0 aux·零直调函数指针形）＋0x6f157510 32B/13（**CreateMutexA 通道**＝关旧→建新）＋0x6f158470 34B/13（**OpenMutexA 通道·0x1f0001=MUTEX_ALL_ACCESS**）＝**单实例互斥域双通道**＝包装层对 0x6f157080/0x6f1570b0（call 清零微原语→call 下游）＝两级链 {包装→通道→关闭}＋微原语 0x6f157170 9B/3
- **③分配原语对**：0x6f157040 14B/7（**InitializeCriticalSection 原语**·caller E8=67＝CRT init 桩带＋容器 ctor 带·e0328 桩 A/B 逐位 join·dw 恰 1 站＝EvtSched 域 join·15 none 站带界沿留）＋0x6f157100 19B/8（**TSStaticArray ctor 回调**·双子 callee {0x6f1581f0/0x6f1586c0} 各恰 1 站闭链带界·dw=33＝e0341 参传形逐位 join）

## 未决项（沿留移交 R251）

①0x6f157170 caller 域谱余件 ②0x6f1574e0 own-body 全 SEQ（本窗 aux）③0x6f1581f0/0x6f1586c0 双子 own-body（本窗带界）④[0x6fbe3a28] 域指针运行期指向（运行期他机承原样）⑤互斥名参域字符串走查（域窗按需）⑥链头站谱余件/分派族低频宿主/NetProvider 宿主域（承原样）⑦vt[0] 运行期（运行期他机承原样）

## 验证结果（实跑读数）

- 新探针 evidence/parsers/probe_render_leasedeep3_ev.py：**92/92 SELF-CHECK ALL PASS**＝--write 双跑＋--check 复跑同哈希 sha256 34f71e0a46267bcb2ca9fbad47c0f1bed4dc9d9cbf09eface5fb5b5db911b35c（摘要 render-leasedeep3-ev.txt 6506B 纯 LF·探针 21413B）
- 在库探针开工验收：probe_render_leasedeep2_ev.py --check SAME f6eedd00（116/116）
- 生成期自检红 7 笔全检查侧（站址域前缀笔误五笔 h470 系 157→158＋w0b0/h210 两笔＝gen_probe 机读为准改检查侧）＝零 PIN 值改动
- evidence_index_format：受保护 swap＝**6 passed 0 failed**·恢复对拍 IDENTICAL
- 全量未跑〔多窗口令〕

## 对账与账目

- 开工 fetch HEAD==origin/main==274a625d1＝**班中基点前移两笔 {c3af9145f（MENU-CASE1SEQ-EV menu R522·零交集）→c1cc36b83（BATTLE-INPUTEV4 battle R589·零交集）}**＝落库前现读终基重建 blob·显式 --base
- 取 R250（「第250轮」零占用·「取证注记二十三」零命中·件名谱 leasedeep3 零占用）
- 盘面他窗在途（e0335.md M＋cam_follow.rs M＝CAMDEEP 续棒/FOLLOWHIT-W2·sdbhost20 两 M·q2sub ??）零触碰零卷入
- 账目＝e0291.md（注记二十三·BLOBFILE 纯 LF 尾追加·显式 --base）＋台账 R250 节（同款）＋tr-render（前沿 R250 置顶·1:1 前插·未触区恒等断言）＋EVIDENCE.md（E-0291 行增补列 token 合并瘦身「锁面纵深（12-20 R248）；锁面纵深二（R249）」→「锁面纵深一二（R248/249）」承载=注记二十一/二十二两节在档＋尾 token「；锁面纵深三（R250）」·格 156≤160·段最长 15≤50·CR 397 守恒·恰一行差）＋两新件（PATH=blobfile 等号形）＋本任务记录（工作树形）
- 工作件留 .local/leasedeep3-ev-r250/ 不入仓
- 红线自查：零 War3.exe 启动/attach/运行期探针·零视觉判读·零 unicorn/执行台（护栏 FreeVirtualMemory≈41.9GB PASS）·零新 REA job·零 crates·sentinel --fix·window_stage commit
