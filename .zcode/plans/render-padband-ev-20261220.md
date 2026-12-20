# RENDER-PADBAND-EV 取证窗任务记录（render 台账 R275·2026-12-20）

## 目标
R269 节沿留移交①「0x6f120628 垫带逐桩谱（另刀）」兑现＝0x6f120628 Storm!#401 分配垫带 318B/55 条的逐桩谱落档：逐桩 extent＋序言识别＋逐桩 IAT resolve＋桩间 cc 链边界钉＋Storm!#401 分配垫链路既档 join＋R217 同源既档 join。垫带形态学如实登记不猜单一函数（R269 先例承档）。纯取证零码。

## 证据 ID 与资源/REA 依赖
- E-0291 注记五十六（RENDER-2D00-EV·R269）：垫带形态级既档＝318B/55 walk＋头桩 ff25 [0x6f94e678]＋sha 9a5157c1…指纹＋pre_cc0/prev tail3 e6946f/post cc10/tail3 8bc1c3（登记不展开态·本窗展开）
- e0053 事实⑧四键：0x6f1205ce=#403／0x6f120628=#401／0x6f1205ec=#263／0x6f120688=#507 strdup（disp32＝IAT 槽绝对 VA 机读先例）
- E-0044：桩 callee 三件 0x6f1205ec=#263／0x6f120616=#270／0x6f1206ee=#474
- E-0300 R217（RENDER-SDBHOST11-EV）slot1：call 0x6f120628@0x6f6ef91b＋IAT 槽 0x6f94e678 raw 0x80000191=#401 同源既档
- e0046:67：memcpy 垫 0x6f771a66 先例形
- 零新 REA job（查库先行空洞成立：逐桩 extent/逐桩 IAT resolve/序号谱/census 全零在档）

## 未决项（沿留移交·R276 起）
①Storm 桩带全域窗＝全 .text Storm-IAT ff25 桩簇谱（113 槽全域簇归容·本区 67 桩簇仅其一·另刀）
②45 序号语义域窗（Storm.dll 序号导出表对读·另刀）
③post 邻体真身片段带域窗（0x6f120770 起同形片段带·登记不展开）
④垫带 45 序号桩 caller 宿主归容（E8 6631 站宿主域窗·按需）
⑤R269 清单②–⑤＋R272 清单①–⑤承原样

## 实现范围（取证面）
- 主面①＝垫带 extent R269 既档七重 live join：[0x6f120628,0x6f120766) 318B/55 条 sha 9a5157c1…逐位恒等＋pre_cc0＋post cc10＋tail3 8bc1c3
- 主面②＝55 条全 SEQ 机械解：52 条 ff25 [IAT 槽] 尾跳桩 6B 步距纯紧邻＋尾段真身 3 条（c60100/8bc1/c3 @0x6f120760）＝52×6+3+2+1=318B 逐字节闭合；垫带内真 cc 填充=0（唯一 0xCC@0x6f1206a8＝桩 0x6f1206a6 disp32 LSB＝槽 VA 0x6f94e6cc 低字节巧合）
- 主面③＝逐桩 IAT resolve：52 槽全落 Storm.dll IAT [0x6f94e590,0x6f94e754) 113 槽（PE 导入目录 DataDirectory[1] 手解·19 DLL 描述符）＝51 序号形＋1 名称形（桩 0x6f1206d6→hint36 '?SErrSetBlizzardErrorFunction@@YIXP6IXPADH000HH@Z@Z'）＝序号语义只登记既档有据项（#401 alloc/#403 free/#263/#270/#474/#507 strdup）余 45 不猜＝桩序≠槽序交错特例 0x6f1206e2→0x6f94e750
- 主面④＝census 三通道×52：E8 恰 6631（头桩 #401 恰 2615＝全游戏最热分配垫站）＋E9 恰 1（唯一＝名称桩←站 0x6f027d6a·bytes e967890f00 live join）＋dw 恰 0＝零引用桩=0
- 主面⑤＝Storm!#401 链路 join：R269 两站 0x6f162d6e/0x6f162e09＋R217 站 0x6f6ef91b 三站 bytes/target live join∈头桩 E8 站谱
- 主面⑥＝前链 15 桩 [0x6f1205ce,0x6f120628) 与垫带无缝 67 桩连续簇零 cc＝三带外锚（#403/#263/#270）＋垫带锚（#507/#474）全 join＝槽段 55 槽 dump＋未引用槽 3 个 {0x6f94e71c(#291)/0x6f94e720(#288)/0x6f94e724(#275)}＝桩带全域窗沿留

## 验证结果
- 探针 evidence/parsers/probe_render_padband_ev.py **671/671 SELF-CHECK ALL PASS**＝--write 双跑＋--check 复跑同哈希 sha256 566e72dfb8ad82d5ad5673e65d2d2f1054f81b7718e7dfe8142dd0b90c2cef34（摘要 evidence/summaries/render-padband-ev.txt 1300B 纯 LF·探针 sha256 da030c99410ff5819cfa5a83aa562db4015cfdd58c6f04d0a94a0d9f1d6952db 42060B）
- PIN=builder .local/padband-ev-r274/（recon×4→facts.json→gen_probe 自 Game.dll 机械读数注入零手抄）
- 生成期检查侧红六笔（stub slot op_str 解析/stub 元组解包/dd 切片 unpack 格式/json null 字面量/S5 断言写反/S9 槽数 55 误 30）全 builder/检查侧＝机器读数零改动
- Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a 动前实跑一致（探针 G0 机读断言）
- docs/EVIDENCE.md 触及加跑 cargo test --test evidence_index_format：**6 passed 0 failed**（跑前跑后 EVIDENCE.md sha256 对拍 IDENTICAL f86ecb1998164e7a）
- 全量未跑〔多窗口令〕；纯取证零码＝无 cargo 行为面

## 对账与基点
- 调度令受理＝开工 fetch HEAD==origin/main==044e3325b（调度签发基点一致）
- 班中基点前移一笔 ea6dde866（RENDER-BAND12-EV render R272·姊妹取证窗先落库＝e0291 注记六十一＋台账 R272 节＋tr-render R272 行＋E-0291 行 BAND12 token＝与本面同档异节/异行零触碰）
- 注记号六十一被姊妹窗先落库保号＝本窗按任务书既定域改取六十二；台账 R274 被其 R272 节沿留移交指针「R274 起」预占＝按 R613/R617 避让先例本刀改取 R275（「## w44 第275轮」台账/tr-render 前沿行/证据档注记号/git log 四处零占用）
- 共享档 blob 自落位前一刻 HEAD blob（ea6dde866）现读重建·显式 --base〔形态⑰⑱〕
- 盘面他窗在途件（sdbhost20 系 M·audio-hitcc M·q2sub 残留·OVR340 系·NOTIF9 系）零触碰零卷入；crates 零触碰

## 账目
docs/evidence/e0291.md（取证注记六十二·BLOBFILE 尾追加）＋.zcode/plans/worldrender-parity-ledger.md（第275轮节·同款）＋docs/tracks/tr-render.md（前沿 R275 置顶·动态锚第一条前沿行〔R272 行〕1:1 前插）＋docs/EVIDENCE.md（E-0291 行增补列合并瘦身「2D00（R269）；3350（R270）；2F80（R271）；HST2ST（R273）」→「2D00＋3350＋2F80＋HST2ST（R269–273）」＋尾 token「；PADBAND（R275）」＝格 157→157≤160 净零·CR 397 守恒·恰一行差恰一格差断言）＋evidence/parsers/probe_render_padband_ev.py＋evidence/summaries/render-padband-ev.txt 两新件（PATH=blobfile 等号形）＋本任务记录（工作树形）＝工作件留 .local/padband-ev-r274/ 不入仓

## 挂刀
本面为 Storm 导入垫带形态学（非单一函数＝IAT 尾跳垫带＋尾部真身收尾），无独立可实现的行为模型面＝不挂可写刀（R269 先例同谱）。
