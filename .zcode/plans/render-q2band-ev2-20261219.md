# RENDER-Q2BAND-EV2 任务记录（render 台账 R231·2026-12-19·死窗接替窗）

## 世系

前身窗 sess_8ff24d11（RENDER-Q2BAND-EV·render 台账 R231·同任务面）由调度判死（两轮两段式续跑令零活动零落库；会话现态 unknown/needs_attention，updatedAt 2026-12-19T10:59Z 停滞）。本窗＝调度派工接替窗（GLM-5.3-Flash），继承 R231 号（前身取号未落库；Q2PREC sess_0184c5ee 班中落库 R232 时明记「R231 预留 Q2BAND·②③另窗面零触碰」＝让位承约兑现）。

**死窗留盘件处置**：`.local/render-q2band-ev-r231/`（recon.py–recon5.py/recon_all.py/recon_out.json/recon_out231.json；无探针、无摘要、无账目落盘）。①源内嵌「勘正候选」类标签机械核＝零命中（仅「扩候选/解引用候选」侦察术语）；②读数四族（五体尺寸/extents、sta_body 0x6f9449b0 25B/9、abs/lazy_push 站址、td RTTI tags）与本窗独立复算（recon3 全量重 derive）逐项对合零漂移＝接棒互证笔；③其读数仅作开局地图，本窗全部 PIN 由 builder 自 recon3 输出机械注入，零采信零手抄；④其目录原样保留（不清理不动）。

## 目标

render 台账第 230 轮沿留②③两件静态面（E-0291 域）取证闭合：

- **②0x6f9449b0 非对齐域读站全形**（cc-run 域窗）；
- **③五登记体子对象带业务名**（0x6f137460/4c0/540/5c0/790 五体 own-body 全形＋带语义域）。

范围边界：①④＝RENDER-Q2PREC-EV 面（其 R232 已闭）；⑤case1 门值业务语义＝运行期他机承原样；q2 产品承载（R230 消费注记三）零码面不碰。

## 证据 ID 与依赖

- 主档：E-0291（本刀落取证注记五）；既档引用即闭：E-0301（事实①②四收集步/139190 callees）、E-0300（增补十三 E 节/消费注记十二 §3/增补二十二 item2·item4/增补八十四 R218 拆卸桩与 init 表形）、E-0303（L302 q1 带构/L303 0x6f1387e0 门体业务名）、E-0265（L19 场景管线全景/位置变换）、E-0053（事实⑧ Storm!#403 free 正本）、E-0147（0x6f133f00 回调带主成员）、E-0134（FUN_6f1851b0 安装器）、E-0223（stub/thunk 农场全景）、E-0224/e0300（0x6f0de110 容量增长）、E-0165（23B 数组删除小体同构）、E-0071（池构造器 0x6f04d0a0）、E-0002（RTTI 全类表）。
- 资源：testdata/WarcraftIIIFrozenThrone/Game.dll（sha256 e04d1716…0c3a 动前实跑一致，探针 S0 断言）。
- 零 REA job（零桥 capstone＋PE 直读）；零 War3.exe 启动/attach/运行期探针；零视觉判读；零 unicorn/执行台；零 crates 触碰。

## 实现范围（取证读数摘要）

- **面②**：0x6f9449b0＝静态指针槽释放体 25B/9 ret_cc7（Storm!#403 typed-free (ptr,tag,-2,0)·tag .?AUCTransparentObject@@＝q2 距离带记录基拆卸）；q1 孪生桩 0x6f944990（[bb0]+COpaqueLayer）；cc 界带盘点 11 体（6 拆卸桩＋5 池 dtor thunk，槽/tag 谱与 thunk 绑定全钉）；登记链三源（atexit 三桩 init idx 275/276/277 连续三槽＋池构造桩 4870/48c0 死码候选＋惰性注册对←0x6f133f00 双带惰性初始化/尺寸更新体＝e0147 既档引用即闭）；census R218 十桩对合形。R229「非对齐域读站」标签消解＝census 场址为 disp32 字段址（0x6f9449b1），insn 起点 0x6f9449b0（R229 标签正确）。
- **面③**：五体 own-body META（R229 尺寸逐位对合）；append 站序双参裁决（EDX kind 站＝R229 EDX_PINS 逐位复钉＋栈参附加键源站＝e0301「第二参 0」读法销案）；callee 全表（e0301 对合＋k0 慢路 0x6f137830/0x6f139f90 新钉）；caller 闭包（E8 各恰 1∈FUN_6f139190＝精灵渲染树提交体）；k0 繁路＝q1 带生产方站级（粒度缺省器/扩带/0x14 步写入）；带锚 abs 对合（bc0 四站＝R229/R230 逐位复钉）；业务名既档引用即闭＋带身份定谳（q2=CTransparentObject 标签距离带 0x18 步／q1=COpaqueLayer 标签层记录带 0x14 步）。

## 未决项（沿留移交 R233 起·按需域窗）

①0x6f9448d0 前后带外延（0x6f9447xx/a01/a71 stub 农场全带界）；②'.G' tag 语义（2B 串非 RTTI TD 名形）；③4870/48c0 池活构造源（同池多 ctor 桩 0x6f004700/4928/4a28 在表性·R218 死码候选同构）；④三迭代 helper 体语义（e0301 未决① extent 级已闭·语义承原样）；⑤q1 带消费 walker 0x6f1380a0 细体（本刀仅 extent 钉）。

## 验证结果（实际输出）

- 探针 `evidence/parsers/probe_render_q2band_ev2.py`：**TOTAL 479 PASS 479 FAIL 0**；`--write` 双跑＋`--check` 复跑同哈希 sha256 `a7cfd157019b2fd1a366d23674587fddb43d2800c55c67b9f6440800d4ddce5f`（摘要 9223B 纯 LF）；探针 sha256 `3453ab4a36735aef03d9bf3b681ee31cdcf602fed44aba96c556c6216ad8b8de`（54661B）。PIN 表＝builder gen_probe.py 自 pins.json 机械注入零手抄。
- 生成期自检红四笔全自身面：builder FIVE 常量缺/JSON true 注入 Python 形/C2 三元组比较错/flush 复位站 insn 起点 ±1——机器读数为准改钉，零钉值改动。
- `cargo test --workspace --test evidence_index_format`＝**6 passed 0 failed**（EVIDENCE.md 行编辑随跑；提交后复跑待记）。

## 收班追续（同会话·落库后）

- **提交哈希＝`2658f8d9fa2aaa433ece805a9999e79dd927fdea`，已推 origin/main**（`cdde8ddb5..2658f8d9f main -> main`，退出码直判 attempt 1 OK；首推管道 `git push|tail` 假绿一发自食＝记忆 war3rs-git-proxy-tls-direct-push 坑在档复证·改退出码循环即过）。
- **提交消息文本三处陈旧勘误注记**（消息文件生成于 cdde8ddb5 落库前·账目字节面全对·消息文本不回改＝本注销案）：①消息言「班中基点前移两笔」＝实为**三笔**（＋cdde8ddb5＝MENU-MAPLIST2-EV menu 台账 R504·与本窗四共享档行级不相交·其落库后本窗 build_blobs 第二次运行已全量自新基重建）；②消息言「BLOBFILE 自 fb6ef6cb7」＝实际终版四 blob 全部自 **cdde8ddb5** HEAD blob 构建（build_blobs 每次运行重读现 HEAD）；③消息言「增补格 152/160」＝实测 **151/160**（build_blobs 终版印读 151·最长段 27/50）。
- 机械核符＝HEAD blob 七件逐件对拍（e0291 a101c3546dfa/ledger ae5b442f4474/tr-render 3beaf05aa77a/EVIDENCE 0f1ca1532e97/probe eff4e09a6a12/summary 575780040978/本记录 001f5ddc86fd 全等）＋EVIDENCE HEAD blob sha256 `26bcb8ffff62bd71…` 与 blob_evidence.md 恒等＋CR 守恒 397/LF 398＋E-0291 行终态 151/160·R228 token 已删·R231 token 在位。**查哈希坑一笔＝裸 `git hash-object` 过 clean filter＝混合行尾档假 mismatch（0f1ca1 vs 9cf6f4）——核哈希用 `git show HEAD:<path>|sha256sum` 或 `--no-filters`**。
- evidence_index_format 复跑＝提交前（他窗在途态）6/0＋提交后（本行受检态）**6/0**。
- 收班残留复核＝git status --porcelain 仅存 sdbhost20 两幻影 M（他窗 BLOBFILE 残留·零触碰）＋CINEGATE-EV35 两在飞件（他窗在途·零触碰）＝**本窗零残留**；工作件留 .local/render-q2band-ev2-r231/ 不入仓；前身窗留盘 .local/render-q2band-ev-r231/ 原样保留。

## R233 续棒节（同会话·调度续棒令·R231 沿留移交五件域窗·名额取证）

- **任务面＝R231 收班沿留五件全闭合**（探针 `evidence/parsers/probe_render_q2band2_ev.py` **743/743**·摘要 `evidence/summaries/render-q2band2-ev.txt` --write 双跑＋--check 同哈希 sha256 `1225ab5a9d777b12f7371c59f3ac60bd7b4aa1016383b3e21d8f1f2888ca29d2`·5854B 纯 LF；探针 sha256 `d1833e3f8a516c80236864a76743b2e66996c62c3de77321e2d85499bf37b67f`·69800B；PIN=builder gen_probe2.py 自 pins4.json 机械注入零手抄；零 REA job〔零桥 capstone＋PE 直读〕零 War3.exe 零 crates；全量未跑〔多窗口令〕）：
  - **①带农场段全谱** [0x6f944690,0x6f944a8a) 43 体清单＋角色表全钉＝9×typed-free 拆卸桩（新四件：0x6f944700=[0x6fbc5488]+tag 0x6fb7b868（'.I' 形 2B 短标签）·0x6f9447c0=[0x6fbc6b3c]+0x6fb80048·0x6f9448b0=[0x6fbc6b70]+b868·0x6f944a80=[0x6fbda4f8]+b868＝新槽区 0x6fbda4xx）＋20×池 dtor thunk（绑定 {a50/a64/a78/a8c 各四副本＋aa0/b44/ab4/af0/6fbb81b0/6fb66e34 句柄}）＋0x6f944720=静态数组 eh 向量析构体 {dtor 0x6f1120c0·0x10×0x70·数组 0x6fbc5ff8→0x6f771b16 带参 free（e0278 既档）·dw 0x6f003381＝0x6f0033xx 新登记域}＋0x6f9447e0=168B/43 SEH 池对象拆卸体（vt 写 [0x6fbc6ac8]=0x6f961788→0x6f1289f0(1)·dw 0x6f00479b）；dw push 配对全钉（a80←0x6f13c407＝0x6f13cxxx 新登记域）；延续带 [0x6f944aa0,0x6f944dc1) 14 体＝全农场界归专门农场窗沿留。
  - **②'.G' tag 定谳**＝0x6fb7e030 2B 串＋双 NUL·非 RTTI TD 名形＝tag 表项 {名 8B 对齐＋共享指针 0x6fa5aa9c}·邻项 {.?AVC2Vector@NTempest@@·.PAUIGXUTEXTLINE@@·.?AUTEXTURECACHEROW@@·.?AV?$TSExplicitList<UGLYPH…@@}＝**全库共享分配标签串**（dw 恰 118 站·哨兵 {0x6f94493e∈b98 桩（R231 join）·0x6f133fe4∈惰性宿主域内}）＝Storm 调试分配器短标签（语义名沿留不推断）。
  - **③池活构造源定谳（R231 沿留③销案）**＝init 活注册块 idx 259-278＋307＝四池活 ctor 全在表 {0x6fbc6a50←0x6f004700@262（push {0x200,0x40}）·0x6fbc6a64←0x6f0046e0@263·0x6fbc6a78←0x6f0046c0@264（push {0x200,0x128}）·0x6fbc6a8c←0x6f0046a0@265（push {0x400,0x18}）＝ctor 0x6f04d0a0（E-0071）＋atexit 0x6f77121f}＋teardown 活注册 {8d0@273·8b0@274·990@275·9b0@276·970@277＝R231 idx 复钉}＋0x6f004790@268→SEH 体＋杂项活体 {4630@259·4650@260·4690@261·4720@266（池 0x6fbc6aa0）·49a0@278·4a40@307（新池）}＝**dtor thunk 四副本＝唯 cluster1 副本活（750/760/770/780）·余三副本链死（R218 未入表同构）**＝死副本 census 11 件全零 {4810/4830/4870/48c0/48e0/4920/4940/4960/49c0/49e0/4a20}。
  - **④三迭代 helper 体语义（e0301 未决①语义层闭合）**＝0x6f777cc0/6f777d00/6f777d80 各 56B/17 ret_cc8·余字节恒等·差异仅常量对＝**步索引元素三元组读取原语三实例**＝协议 this=[渲染对象+0x98]→M=[this+0x44]→count=[[M+子对象偏移]+步索引×stride+0xa8]→arg1+8 元素带读 count×0xc 12B（movq 8B＋dword）→arg2 out·ret 8＝常量对 {cc0={0x1a8·+0x68}｜d00={0x188·+0x60}｜d80={0x16c·+0x70}·**0x188＝doo 记录步长（E-0229 对合·e0265 既档 join）**}。
  - **⑤q1 walker 0x6f1380a0 细体＝q1 层记录带消费体**（361B/117 extent 复钉）＝预算 min(count,0x2710) 10000 截断（q2 同形 R225 对合）→快照 [0x6fbc6ba0]（新锚 ba0）→指针带 [0x6fbc6be8]（新锚 be8）→qsort（IAT 0x6f94e42c 同槽 R225 join·比较器 0x6f1378b0 28B/13）→逐记录环 {组切换检测 {[obj+0xc]/[obj+0x14]/[组+0x104] 门·[rec+8] 趟号}→旗标 [rec+4]&3 双路径 {==3→0x6f13a780 161B/50｜else→0x14 步 5 dword memcmp 分选→0x6f13a5e0 294B/88}→段间 flush 0x6f13a9b0（191B/58 extent 新钉）}→尾 0x6f0e3640（槽29）+0x6f0e3670＝**共享比较核 0x6f137d50 384B/179 双消费定谳**（caller 恰 2 {78bd∈q1 比较器·79b4∈q2 比较器 E-0274 既档}）＝ callee extents 新钉 {a510 205B/63·ac70 159B/75·a4a0 100B/41·a710 110B/40·a180 513B/163}。
- **对账**：续棒令（调度·R231 沿留五件·名额取证）；开工 fetch 后 HEAD==origin/main==fb83d2486＝班中前移三笔 {3a78ff626＋d7f3ad3bd（**前身窗复活核转两笔**＝CARRY17 先例兑现·其探针/摘要自移 .local 存档不入仓避谱内冗余·其增量读数两处互证 {0x6f944700 tag '.I' 2B 短标签族·k0 第二 xor edx,edx 站 0x6f137647（其任务记录在档·本刀不重钉）}·零共享档触碰）＋270371c80（CINEGATE-EV4 续棒二 R568·E-0328 行与本刀 E-0291 行行级不相交）}＝台账末节现读第232轮＝第233轮零命中＝取证注记六零命中＝R231 沿留五件零在档（空洞成立·前身核转笔明记「归 R233 域窗不自取」）＝Game.dll sha256 动前一致＝sentinel clean。
- **生成期自检红六笔全自身面**：builder 缺 SEQ 直 walk 补（无缝尾漏扫）/池键 str→int/INIT_REG 46e0 回填/META4 死副本补/TAG_RAW 切片（e030−e020=16B→hex[32:40]）/cc0 stride 4200→424——机器读数为准改钉·零钉值改动。
- **账目**：docs/evidence/e0291.md（取证注记六·BLOBFILE）＋台账 R233 节（BLOBFILE·落库序号位回填）＋docs/tracks/tr-render.md（前沿 R233 置顶·BLOBFILE）＋docs/EVIDENCE.md（E-0291 行增补列尾加「；带农场段全谱＋池活源定谳（12-19 R233）」＋瘦「；四体静态面承载（R227）」「；未决2 闭（R225）」两 token·承载=消费注记二 R227 节＋取证注记二头均在档机械核·增补格 150/160·CR 守恒 397·BLOBFILE）＋探针/摘要两新件（PATH=blobfile 等号形·件名 q2band2 谱空闲已核）＋本记录续笔节（工作树形）。
- **沿留移交（R234 起）**＝①全农场 [aa0,dc1)+ 延续带与 0x6f0033xx/0x6f13cxx 新登记域全谱（专门农场窗）②'.G'/'.I' 短标签语义名（运行期他机）③a64/a78 池活 ctor 32B/8 形 push 实参全读④双绘制路径 0x6f13a780/0x6f13a5e0 业务名⑤共享比较核 0x6f137d50 体语义。**R231 沿留移交五件就此闭合**·落库即收班不自任接续〔落库即补位制〕＝检索锚：提交哈希或台账 R233 节「R231 沿留移交五件就此闭合」句。

## R234 续棒二节（同会话·调度续棒令·R233 沿留移交四件域窗·名额取证·续棒第 2 次到限）

- **任务面＝R233 沿留四件全闭合（②'.G'/'.I' 短标签语义名=运行期他机不派承原样）**（探针 `evidence/parsers/probe_render_q2band3_ev.py` **732/732**·摘要 `evidence/summaries/render-q2band3-ev.txt` --write 双跑＋--check 同哈希 sha256 `211968cca8d6250f22c8089934275e800eadc497cc02cb593627a959bb1b3487`·4234B 纯 LF；探针 sha256 `32dfdf8c5fb734c9dc35321f804f842d1d6eb76e06069480eb7197b037e60ed0`·78746B；PIN=builder gen_probe3.py 自 pins5.json 机械注入零手抄；零 REA job〔零桥 capstone＋PE 直读〕零 War3.exe 零 crates；全量未跑〔多窗口令〕）：
  - **①延续带 SEQ 级全谱＋农场东界定谳（含 R233 叙述两处勘正·历史节原文不回改）**：延续带 13 体 SEQ 级全钉 {dtor thunk 五件→**新池区 0x6fbda7xx-9xx** {0x6fbda978/a98c/a788/a7b8/a770}｜ad0＝CHANNELINFO 带拆卸桩（tag 0x6fb8048c·slot [0x6fbda538]·dw 0x6f004aa1）｜六件 81B/20 同构销毁体 {af0/b50/bb0/c30/c90/da0·唯一 callee 0x6f146130·dw 各 1}｜cf0＝168B/43 SEH 池拆卸体（calls {0x6f1428f0·0x6f1401a0·0x6f1460e0}·dw 0x6f004b9b）}。**勘正＝R233 叙述「延续带 [aa0,dc1) 14 体」两处精化＝实 13 体·东界远超 dc1**＝**农场东界定谳＝族形体（size∈{10,20,25,81,168}）1517 件铺至 .text 段尾 0x6f94de9a**＝整片 .text 末段 BSS 生命周期 stub 大农场（西接 e0223 M 通道段 0x6f944278 起）＝段尾后非族形伪解码弃（机器定谳断言内置）。
  - **新登记域三簇全在表**＝{reg33 簇 [0x6f0033xx] **idx 222-236 十六件**（含 0x6f003380@224→push 0x6f944700＝R233 700 拆卸桩注册源·其活；3330 死副本不在表）＋reg38 簇 [0x6f0038xx] idx 238-254 八件＋reg4b 簇 [0x6f004a60-4c00] idx 279-292/308 十三件（延续带六销毁体/五 thunk/新池注册全活）}＝reg13c 三件＝零 dw 零 init＝**非登记域普通函数**（a80 拆卸桩注册者=0x6f13c3e0 运行期惰性形·push 站 0x6f13c407）＝**死码候选链新钉＝0x6f003810（push 0x6f944720→atexit·E8/E9/dw 全零＋不在表）→0x6f944720 静态数组 eh 向量析构体＝静态死码候选**（R218 同构·数组 0x6fbc5ff8 构造不受影响）。
  - **③a64/a78 池活 ctor push 实参全读（R231③ 残余全闭）**＝{0x6f0046e0（a64·idx 263）＝push {0x200,0x3c}｜0x6f0046c0（a78·idx 264）＝push {0x200,0x128}}＝四池 ctor 实参谱 {a50 {0x200,0x40}/a64 {0x200,0x3c}/a78 {0x200,0x128}/a8c {0x400,0x18}}。
  - **④双绘制路径业务名＝查库引用即闭（零新取证·机读复钉＋既档 join）**＝{**0x6f13a780＝合批路径体**（e0274 L61/L67·e0276 L42·e0303 L327/L568 既档）｜**0x6f13a5e0＝逐趟立即式路径体**（e0265 L16 全解·e0274 L5·e0303 L748）}＝**链机读坐实＝a4a0 callee 序 {0x6f137bd0·0x6f13a710·0x6f13a830@0x6f13a4f6}（e0303 L313『两调用站 480/4f6∈a4a0』逐位对合）·a830 221B/75 extent 新钉→0x6f13aba0（+0x20 消费站既档）@0x6f13a8ce 对合**＝**勘正候选＝e0276 L42『FUN_6f13a780→FUN_6f13ac00/6f138f70』机读实为 {0x6f13ac70 批可合判/0x6f13a4a0 编排}（ac00↔ac70 形近·138f70∈a4a0 深层非 a780 直呼·历史节原文不回改）**。
  - **⑤共享比较核＝e0274 L60 语义既档引用即闭（179 条 SEQ 全钉机读复钉）**＝{kind3 组优先；flags bit1 组内渲染对象指针→登记序→5 dword memcmp；非 bit1 同构 memcmp·主键=槽条目+0x10 纹理对象指针（e0303 L690 既档）}＝双消费复钉＝q1 walker memcmp 站区间 0x6f13817e..93（e0303 L748 join）＝q1/q2 键序域窗＝e0274 事实④＋R230 有符号键序勘正既档引用即闭（零语义新增）。
- **对账**：续棒令二（调度·R233 沿留四件·名额取证·**本会话续棒第 2 次到限＝后续归新窗**）；开工 fetch 后 HEAD==origin/main==3d600bc87 零前移＝台账末节现读第233轮＝第234轮零命中＝取证注记七零命中＝R233 沿留四件零在档（空洞成立）＝Game.dll sha256 动前一致＝sentinel clean。
- **生成期自检红五笔全自身面**：EAST_FAM_N 缺定义/DEAD3810 占位 true 形/模板占位残行/INIT_REG 键结构/ctor_args 源缺（pins4 无缝尾漏扫沿用 builder 直 walk）——机器读数为准改钉·零钉值改动。
- **账目**：docs/evidence/e0291.md（取证注记七·BLOBFILE）＋台账 R234 节（BLOBFILE·号位回填）＋docs/tracks/tr-render.md（前沿 R234 置顶·BLOBFILE）＋docs/EVIDENCE.md（E-0291 行增补列尾加「；农场东界定谳（12-19 R234）」＋瘦「12-03 ac00=纯纹理装载体（未决①闭） ；」token·承载=e0274.md 6f13ac00 在档机械核·增补格 144/160·CR 守恒 397·BLOBFILE）＋探针/摘要两新件（PATH=blobfile 等号形·件名 q2band3 谱空闲已核）＋本记录续笔节（工作树形）。
- **沿留移交（R235 起）**＝①农场 1517 族形体分域全谱（专门农场窗）②新池区 0x6fbda7xx-9xx 池族业务名③六销毁体 callee 0x6f146130 体语义④cf0/7e0 两 168B SEH 拆卸体 callee 业务名⑤'.G'/'.I' 短标签语义名（运行期承原样）。**R233 沿留移交四件就此闭合（②运行期承原样）**·落库即收班不自任接续〔落库即补位制·续棒二到限＝后续归新窗〕＝检索锚：提交哈希或台账 R234 节「R233 沿留移交四件就此闭合」句。
- 纯取证零码刀无 cargo 面；**全量未跑〔多窗口令〕**。
- 对账：调度基点 c63ac3269＝开工 fetch 后 HEAD==origin/main==c63ac3269＝班中前移三笔 {fb6ef6cb7 CINEWIRE-EV4 battle R565＋fc1e9f7f3 Q2PREC render R232＋cdde8ddb5 MENU-MAPLIST2-EV menu R504}＝均与本窗四共享档行级不相交（E-0291 行同格先后编辑＝自 fc1e9f7f3 后 blob 重建）＝第231轮台账零命中＝「取证注记五」零命中＝任务面未被消费＝sentinel clean＝盘面他窗在途件零触碰零卷入。
- 账目：docs/evidence/e0291.md（取证注记五·BLOBFILE）＋.zcode/plans/worldrender-parity-ledger.md（R231 节·BLOBFILE·落库序在 R232 后＝号位回填）＋docs/tracks/tr-render.md（前沿 R231 置顶 1:1 前插＋可写刀行尾 token·BLOBFILE）＋docs/EVIDENCE.md（E-0291 行增补列尾加 token＋「 ；case1/case3 沿留落码（R228）」瘦身迁详情档〔承载=消费注记二续在档〕·151/160·CR 守恒 397·BLOBFILE）＋探针/摘要两新件（PATH=blobfile 等号形）＋本记录（工作树形）。
- 收尾：git status --porcelain 复核无本窗残留（工作件留 .local/render-q2band-ev2-r231/ 不入仓）。
