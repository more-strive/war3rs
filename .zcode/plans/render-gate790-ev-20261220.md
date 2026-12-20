# 任务记录：RENDER-GATE790-EV（render 台账 R259·纯取证零码·2026-12-20）

## 目标

render 台账 R258 节沿留移交①兑现＝惰建门 0x6f157790 own-body（Enter 形体级未档·锁域窗）体级取证：e0291 锁域窗 own-body Enter 形逐句＋IAT 名面机读＋caller census 全站逐位＋返回值消费形 join。取证窗零码、零新 REA job、零 War3.exe 启动/attach/运行期探针、零视觉判读、零 unicorn/执行台、零 crates。

## 证据 ID 与资源依赖

- 主档：docs/evidence/e0291.md 新增 **取证注记四十**（BLOBFILE 自 HEAD blob 纯 LF 尾追加）。
- 既档引用即闭（查库先行）：e0328 R577（extent [0x6f157790,0x6f1577db) 75B/30 SEQ 全钉·锁单元惰建+进入·站级）＋e0328 R579/R580 复钉＋e0328 增补五十三④/R581 增补五十四⑥（E8 恰 13 站五锁单元聚合·OsCall 带七站·OsTcp 站级）＋e0067（FUN_6f161340 W32\OsTcp.cpp 初始化链七件含 6f157790）＋R245 十七③/R248 二十一 B②（init 块惰建孪生）＋R249/R257/R258 PIN（x_1a0/s_77e0/m1_81f0/iat）＋R252（TryEnter 形惰建门 0x6f174d10 对照）。
- 目标二进制：testdata/WarcraftIIIFrozenThrone/Game.dll sha256 e04d1716…0c3a 动前实跑一致（recon/probe S0 断言）。
- 零桥通道：PE 直读＋capstone（evidence/parsers/probe_e0324_doodad_audio_static.py 的 load_pe/va2off/GAME_DLL_SHA256 复用）。

## 实现范围（取证面定谳）

- 惰建门 0x6f157790 own-body＝**双检自旋惰建门 Enter 形**：extent [0x6f157790,0x6f1577db) 75B/30 ret_cc5 rets[74] sha 37903561d8a88224…＝e0328 R577 75B/30 站级 extent join；ecx=esi=锁单元（零栈参·ret 零弹栈）·返回 eax=ebx=惰建旗（1=本调用惰建／0=已建走快路）。
- 锁单元布局机读：{[+0]=自旋旗（InterlockedExchange CAS 域）·[+4]=CS 指针槽（0=未建哨兵）·[+8..]=CRITICAL_SECTION 本体}；逐句 30 条＋jcc 恰 4 条全体内（快路门/自旋回边 0x19→0x12 体环/双检②逃逸/防御空检）。
- IAT 名面：0x6f94e1a0=InterlockedExchange·0x6f94e268=InitializeCriticalSection·0x6f94e280=EnterCriticalSection（全 KERNEL32.dll）。
- caller census：E8 恰 13 站逐位 join e0328 增补五十四⑥；站→单元 mov ecx,imm32 回扫聚合五单元 {0x6fbe0c4c·0x6fbe2074·0x6fbdac08·0x6fbe349c·0x6fbe34e8}＝{1,1,2,7,2}·站距 5 主形＋{6,12} 两站；E9/dw 双通道零（负结论双扫描）＝纯直调原语。
- 返回值消费形 join：惰建孪生 i_ed0/i_f20（test eax/je『仅建表者初始化全局 entry 表』）＋m1_81f0（enter→Leave 配对形）＋s_77e0 垫（零惰建纯 Enter 对照·census 321）＋x_1a0（A 单元 CS 槽 0x6fbe0c50）＝门/垫二形分立定谳。

## 账目（本窗文件）

- docs/evidence/e0291.md（取证注记四十·PATH=blobfile）
- .zcode/plans/worldrender-parity-ledger.md（R259 节·PATH=blobfile）
- docs/tracks/tr-render.md（前沿 R259 置顶 1:1 前插·PATH=blobfile）
- docs/EVIDENCE.md（E-0291 行增补列合并瘦身三笔＋尾 token「；惰建门逐句（R259）」＝格 160→151·行级字节替换·CR 守恒 397·PATH=blobfile）
- evidence/parsers/probe_render_gate790_ev.py＋evidence/summaries/render-gate790-ev.txt（新件·PATH=blobfile）
- 本任务记录（工作树形）
- 工作件留 .local/render-gate790-ev-r259/（recon1/gen_probe/blob_build/facts.json/blob×4/swap 日志）不入仓。

## 验证结果

- 探针 probe_render_gate790_ev.py：**91/91 SELF-CHECK ALL PASS**；--write 双跑＋--check 复跑同哈希 sha256 ce32ad16faa9e2463888d8c73b357be432069d08cf5d4df40909d0a8c983ec58（摘要 5623B 纯 LF；探针 25724B sha256 1c11b844becdd6bd1e1b820533dd1907e828d0ba5284ac11400ec3c03a069719）。PIN=builder（recon1→facts.json→gen_probe）机械读数注入零手抄；生成期两笔红全 builder 侧（gen_probe 占位符替换锚错位／jcc targets 整型比较），修 builder 零钉值改动，首跑 91/91 一次绿；R248/R249/R257 三 committed PIN ast 直读 join，零 PIN 值改动。
- evidence_index_format（EVIDENCE.md 触及·受保护 swap 跑法）：**6 passed 0 failed**（EXIT=0）；复原后 worktree vs HEAD blob sha256 对拍 IDENTICAL（f2636880…a6cf）。
- 全量未跑〔多窗口令〕；纯取证零码刀无 cargo 行为面。

## 对账与班中基点

- 开工 fetch HEAD==origin/main==d0250c19e（调度基点一致）；台账末节现读第258轮＝取 R259；「第259轮」台账零占用；「取证注记四十」e0291 零占用；件名谱 gate790 ls-files 零占用。
- **班中基点前移一笔** {98cbeaa15＝BATTLE-TAKERPROT2-W battle 台账 R602 写码窗·收编前身留盘 takerprot 系三件·触 docs/EVIDENCE.md E-0335 行与本面 E-0291 行行级不相交＝本面零行为交集＝共享档 blob 自新基现读重建·显式 --base＝其提交随带无害〔形态⑰⑱〕}。
- 避让核：TAKERPROT2 已落库（R602）／TAKERPROT 挂起（needs_attention·其任务记录 ?? 零触碰）／HOTKEYTRIG 在跑（battle 面·e0335 域·零交集）；盘面他窗在途件（sdbhost20 两 M·audio-hitcc M·render-sdbhost20 M·hotkeytrig 两新件 ??·q2sub 残留）零触碰零卷入。

## 未决项（沿留移交 R260 起）

①锁单元 [esi+0] 自旋旗域全域读方谱（五单元基 dword 读写站普查·域窗按需）；②OsCall 带七站宿主 own-body 逐句（battle e0328 R578/R581 域·render 线不取）；③cx_6b0 孤置运行期可达性（死代码候选·承运行期他机）；④h850 node 链自由链交织全模型（R258 沿留②承原样）；⑤0x6f174d40 域外转发语义（R249 沿留承原样）。
