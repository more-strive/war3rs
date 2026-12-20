# RENDER-LOCKDEEP-EV 任务记录（render 台账 R251·纯取证零码·2026-12-20）

## 目标
render 台账 R250 节沿留移交①②③兑现（租约锁面域窗续·Os 对象构造族）：
①0x6f157170 清零微原语 caller 域谱余件；②0x6f1574e0 own-body 全 SEQ；③0x6f1581f0/0x6f1586c0 双子 own-body 全 SEQ。
不取（承原样）：沿留④[0x6fbe3a28] 运行期指向（他机）、⑤互斥名参域走查（域窗按需）、⑥链头站谱余件/分派族低频宿主/NetProvider 域、⑦vt[0] 运行期（他机）。

## 证据 ID 与资源/REA 依赖
- 本档新增：docs/evidence/e0291.md 取证注记二十五（本窗产出全钉值承载）。
- 引用即闭（查库命中零重证）：e0291 取证注记二十三（R250 aux 形带界＋12 站机读表）；e0328:1125/1558（锁单元聚合门 0x6f157790·计数装填称谓·命名站② EvtShutdown·0x6f05e410 extent）；e0180:48（OsTime FUN_6f154680·DAT_6fbdabf4）；e0341:1558（SndLoader FUN_6f169b10·BnetConnect FUN_6f7afd40·TSStaticArray 装配 0x6f771ab4）；e0291:869（R241 四原语·m1/m2 形与三件全局）。
- 工具：零桥 capstone＋PE 直读（复用 probe_e0324_doodad_audio_static 的 load_pe/va2off＋GAME_DLL_SHA256）；零新 REA job（查库先行空洞成立）；零 War3.exe 启动/attach/运行期探针；零视觉判读；零 unicorn/执行台；crates/ 零触碰。
- 目标二进制：testdata/WarcraftIIIFrozenThrone/Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a（动前实跑一致）。

## 实现范围（取证产出）
1. **D① caller 域谱**：0x6f157170 E8 恰 12 站（逐位＝R250 PIN join）·E9=0·dw=0；12 站→11 宿主全归容零 unresolved；域定谳＝COs 内核对象族构造共同首站清零原语。新钉体：Event 通道 0x6f157050（36B/15）、Semaphore 通道 0x6f157120（36B/15）、微包装 0x6f05c5c0（12B/6）/0x6f1570e0（18B/7）、OsTime 0x6f154680（135B/45 全 SEQ）、SndLoader 0x6f169b10（196B/58 全 SEQ）；aux 形：EvtShutdown 0x6f05e110（768B/245·两站）、EvtSched 0x6f05e410（747B/238）、BnetConnect 0x6f7afd40（992B/319）、首进钩子 0x6f1580a0（252B/73）、'Engine %x' 真宿主 0x6f05f710（564B/168）。
2. **D② 句柄重装体全 SEQ**：0x6f1574e0 39B/15 ret_cc9＝DuplicateHandle(GetCurrentProcess(), *arg, GetCurrentProcess(), this, 0, FALSE, DUPLICATE_SAME_ACCESS)＝[arg+0] 句柄同权限复制进 this 首字段；IAT 新钉 {0x6f94e16c GetCurrentProcess·0x6f94e298 DuplicateHandle}。
3. **D③ 双子全 SEQ**：0x6f1581f0 45B/12 锁单元引用计数装填体（门 0x6f157790·计数 0x6fbdac28·首进钩子 0x6f1580a0·LeaveCS 0x6f94e284·三件全局 join）；0x6f1586c0 13B/3 二层清零体（前置 callee 0x6f1585a0 14B/3＝mov [ecx],1; mov [ecx+4],0 新钉·三层字段装订）。
4. **勘正候选（跨域登记·零代修）**：e0328『0x6f05e410＝调度器初始化（"Engine %x"）』串带归属——机读 'Engine %x'（VA 0x6f956618）dw 引用恰 1 站 0x6f05f757/0x6f05f758，真宿主 0x6f05f710（0x90 填充序言·带内穷举定位·两既档宿主 extent 外）；0x6f05e410 实际串带 {EvtSched.cpp/EvtSched#%d}。归 EvtSched 域窗裁定。

## 未决项（沿留移交 R252 起·按需域窗）
①0x6f1585a0/0x6f1580a0 两 callee own-body 深读（本窗带界 14B/3＋252B/73）；②'Engine %x' 真宿主 0x6f05f710 体逐支读法（勘正候选裁定归 EvtSched 域窗）；③0x6f1570e0/0x6f05c5c0 两微包装调用方归属；④–⑦承原样（[0x6fbe3a28] 运行期/互斥名参域/链头站谱余件/vt[0] 运行期）。

## 验证结果（实际输出）
- 探针 evidence/parsers/probe_render_lockdeep_ev.py **137/137 SELF-CHECK ALL PASS**；--write 双跑＋--check 复跑同哈希 sha256 **3b38e268116d627d5da765eb51535d767932b3ba75923421ad6b5b3776a0264e**（摘要 evidence/summaries/render-lockdeep-ev.txt 9563B 纯 LF·探针 34558B）。PIN=builder .local/lockdeep-ev-r251/{recon1-2·gen_probe·emit_probe·probe_template} 自 Game.dll 机械读数注入零手抄；生成期自检红三笔全检查侧（m_170 e8 字段语义配错检查侧删／call_sites off 已 int 再 int(...,16) 红／小立即数十进制形 imm 匹配），机器读数为准零 PIN 值改动。
- evidence_index_format（E-0291 行触及·受保护 swap 跑法＝备份→swap→跑→恢复→sha256 对拍 IDENTICAL）：**6 passed 0 failed**（EXIT=0）。
- census join 断言：12 站 sorted == R250 PIN m_170.e8 逐位（探针内自检）；四档 blob 构造断言全绿（CR 守恒 397／恰一行差／cell 147→159／前沿行未触区恒等）。
- 全量未跑〔多窗口令〕。

## 对账与世系
- 开工 fetch HEAD==origin/main==b0431438d（AUDIO-REGCHAIN-EV audio 轮 95）；班中重 fetch 零前移。
- 台账末节现读第250轮＝取 R251（「第251轮」零占用）；「取证注记二十五」全档最大二十四后顺延零命中；件名谱 lockdeep 零占用。
- 前身 sess_3eb7db17（RENDER-LEASEDEEP 世系三棒 R248/249/250 已落库）idle 非判死，ListSessions 现读核态无复活撞车。
- 盘面他窗在途件（e0335 M＝CAMDEEP 续棒／sdbhost20 两 M＝render 他窗／audio-hitcc M＝audio 他窗／q2sub ??＝死窗残留／menu-case1fix ??＝MENU-CASE1FIX-W 写码在跑）零触碰零卷入。
- e0291.md 同档异列（AUDIO 声域节与本窗租约锁面节）：共享档 BLOBFILE 显式 --base＝b0431438d，落库前重 fetch。

## 账目
docs/evidence/e0291.md（注记二十五·BLOBFILE 等号形）＋.zcode/plans/worldrender-parity-ledger.md（R251 节·同款）＋docs/tracks/tr-render.md（前沿 R251 置顶 1:1 前插·同款）＋docs/EVIDENCE.md（E-0291 行增补列尾 token「；锁面纵深四（R251）」·格 147→159·BLOBFILE 等号形）＋evidence/parsers/probe_render_lockdeep_ev.py＋evidence/summaries/render-lockdeep-ev.txt（两新件·PATH=blobfile 等号形）＋本任务记录（工作树形）。工作件留 .local/lockdeep-ev-r251/ 不入仓。crates/ 零触碰。
