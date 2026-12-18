# 任务记录：RENDER-SDBHOST9-EV（render worldrender 线·第 211 轮·纯取证零码）

## 目标
消费 worldrender 台账 R210 节沿留移交②③④＝12 callee own-body 体级取证：
- ② B3 八件＝0x6f3ae8f0/0x6f14a300/0x6f14b180/0x6f6ef4e0/0x6f6ef3a0/0x6f14d570/0x6f14fbd0/0x6f14fb80（FUN_6f7078b0 CImVector 域宿主 callee 面）；
- ③ D1/D2＝0x6f6ef7e0/0x6f6ef750（R210④ 惰建壳对的 callee 供给核）；
- ④ B1＝0x6f6ef6b0/0x6f6ee3d0（R210① FUN_6f6e90d0 回退臂后段·e0321 待取证①）。
①B2 三组带出参域语义＝归 menu 域窗，不自取；承原样长列不自取。

## 证据 ID 与资源/REA 依赖
- 主档：docs/evidence/e0300.md（本窗增补七十七节）；语境档：e0176（OsGui 包装层读法五点对合）、e0128（CreateDIBitmap 0f150e30）、e0252（6f6ef6b0 设备查询链序）、e0321（待取证①清单）、e0229（6f6f19a0 .mmp 走查壳）、e0329（6f6f1720 BGRA 混合语义）、e0333（6f197400 贴图取得/0f0e38a0 画布提交）、e0264（0f701d50 签名）、E-0146（BM_SETIMAGE⑤）、E-0046（Storm 原语族）、R200 族（cookie 0x6fb6a774/0f771125）。
- 零 REA job：全程零桥 capstone＋PE 直读＋导入目录解析（Hint/Name）。Game.dll sha256 e04d1716…0c3a 动前实跑一致（MATCH）。
- 探针链：.local/render-sdbhost11-ev/{recon.py, recon_out.json, seq_*.txt×12, build_probe11.py, build_blobs11.py}（不入仓）→ evidence/parsers/probe_render_sdbhost11_ev.py ＋ evidence/summaries/render-sdbhost11-ev.txt（入仓）。

## 查库结论（开工步）
12 址两形＋own-body extent 形（「址,0x」「FUN_址 own」）全库检索＝12 件 extent/own-body 全零在档＝空洞成立；e0176 伪码级语义与 R210 §D 站级读法为仅有的在档面＝引用不重证、体级面取证。crates 零行为引用（mapinfo.rs/mmp.rs/minimap.rs 仅注释引用链序）。班中基点前移两笔 39f921a8e（battle R549）/3ca2cbb84（menu R488）＝与本窗三共享档＋两新件零交集（file list 直读核证）＝blob 自 3ca2cbb8 HEAD blob 重建·--base 换 3ca2cbb8。

## 实现范围（定谳面）
- ②B3 八件 SEQ 全转录 300 条＋业务名：3ae8f0＝CImVector SetSize＋逐 dword 拷贝（Storm!realloc tag 0x6fb7dfec→0f12062e）；14a300＝GetWindowRect 宽高包装（IAT 0x6f94e7f0 机器坐实）；14b180＝BM_GETSTATE(0xf2)==4 谓词；6ef4e0＝SelectedButtonOverlay 惰取＋边框混色薄壳（0f701d50 'WorldEditColors'+'SelectedButtonOverlay' 键取）；6ef3a0＝矩形边框环逐像素三通道 alpha 混合写臂（w=overlay[3]/255.0f·姊妹环两形并存）；14d570＝GetSysColor 三映射→COLORREF 拆 BGRA＋0xff；14fbd0＝STM_SETIMAGE(0x172) 装备原语＋GetWindowRect 出参＋末虚调 vt+0xc；14fb80＝BM_SETIMAGE(0xf7) 装备原语（IMAGE_BITMAP=0）。
- ③D1/D2＝桶表遍历摘挂核孪生对 143B/59×2（逐字节同构·唯一差＝兄弟内核 0f6ff190/0f6ff140·arg==0 支＝每桶虚调 [esi] slot0）。
- ④B1＝6f6ef6b0 93B/36 设备查询门＋贴图取得薄核（栈描述子 7 场）＋6f6ee3d0 168B/53 .mmp 图标叠加编排体（'.?AUMinimapPreviewIcon@@' tag 释放·Storm!403）＝单 caller 各 1＝0x6f6e9271/0x6f6e927d∈FUN_6f6e90d0〔R210① 回退臂两站闭环〕＝e0321 待取证①同笔回收。
- 勘正候选两笔（历史节原文不回改·增补七十七 §E 正引）：⑴ R210 §D①「14a300 调色板索引展开器」＝本名反转 GetWindowRect 宽高包装；⑵ R210 §D④「6ef4e0 ＋14b180 测试/双门」括注＝体内零双门零 14b180 站（14b180 真 caller＝宿主站 0x6f7079d8）。
- census 数据形假站两件（0x6f94c73a/0x6f94c66a＝{dword 1,rel32} 记录形双生镜像）机器形登记。

## 未决项（沿留移交·第 212 轮起按需域窗）
① 新登记三件 own-body＝0f6ff190/0f6ff140（D1/D2 兄弟内核）＋0x6f70a380（B1a 描述子回调函数指针）；② B1a 描述子第 4 场 [-4] 读前未写站源语义未决（机器事实已如实登记）；③ B1b SEH scope 0x6f9316f8 handler 形判读；④ R210 沿留①B2（menu 域窗·承原样）；⑤ 死码候选七件运行期判别归他机（承原样）＋各历史承原样列。

## 验证结果（纯取证零码·cargo 门不适用·全量未跑〔多窗口令〕）
- 探针 evidence/parsers/probe_render_sdbhost11_ev.py **65/65 PASS**＝首跑自检红零（builder pin 机械规则·未用 pin 警告零）＝--write 双跑均 65/65 EXIT=0（摘要 evidence/summaries/render-sdbhost11-ev.txt 39378B 纯 LF·CR=0）＝--check 复跑 **CHECK: SAME** 同哈希 sha256 ba992acfefb7d0d571715f28bbf519c70b935504c0eb3cadb728027e0c6719a0。
- builder 自 recon_out.json 机械产出零手抄；12 体 extent 走查带 R545 真界三判据＝全 ret+cc 干净界零勘正。
- 三共享档 blob＝自 3ca2cbb8 HEAD blob 构造（e0300 纯 CRLF CR 守恒断言内置／台账·tr-render 纯 LF）＋显式 --base；sentinel clean。
- 零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 crates 触碰。


---

# 续笔：RENDER-SDBHOST9-EV 同会话续棒（第 212 轮＝末棒 2/2 满）

## 目标
消费本窗 R211 沿留①③＝三件新登记 own-body（0f6ff190/0f6ff140 兄弟内核＋0x6f70a380 描述子回调）＋B1b SEH 槽体 0x6f9316f8 handler 形判读；余力② B1a [-4] 登记收口。④B2/死码候选/承原样不自取。取号 R212（台账末节现读 R211 零占）。

## 对账
开工基点 HEAD=a6d8bb207（本会话 R211 落库点）＝fetch 后 origin 前移一笔 802aad909（MENU-RUNAWAY2-EV 末棒·menu R489·e0246/tr-glue 域）＝与本窗三共享档＋两新件零交集（file list 直读）＝blob 自 802aad909 HEAD blob 重建·--base 换基。查库四址两形＋own-body extent 形全零在档（唯一命中＝本会话 R211 自身沿留行·阳性对照 6f0e37c0 三命中＝检索有效）＝空洞成立。Game.dll sha256 动前 MATCH。盘面 battle 域三件 M＋probe_battle_carry12b 两件 ??＝他窗在途零触碰。

## 定谳面（e0300.md 增补七十八）
- ① FUN_6f6ff190/FUN_6f6ff140 [各自 67B/29]＝节点摘挂核·单槽游标形＝**字节恒等双副本**（body_sha e298824f…d29fa 恒等＝D1/D2 之差＝副本地址差非码差）＝census 各 E8 14 全真站＝D1/D2 体内站 join。
- ① FUN_6f70a380 28B/11＝条件回调分派薄壳（ecx==1 门→call 0f6ee6b0→*出参=eax·ret 0x14）＝imm 注册形零直调（dw 恰 1＝场 0x6f6ef6ca）＝非死码。
- ③ FUN_6f9316f8 27B/7＝**__ehhandler handler funclet 形定谳**（cookie xor 校验→mov eax,0x6fb461ec〔FuncInfo magic 0x19930522〕→尾跳 0x6f771234 __CxxFrameHandler3〔R208⑤ join〕）＝B1b 第二 push 槽＝handler 函数指针非 scope 表。
- **勘正候选③（对本会话 R211 自身 §C 的反转·历史节不回改）**＝census「数据形假站」四站（0x6f94c66a/67e/73a/74e）反转真指令站＝hexdump c745fc01000000+e8＝mov [ebp-4],1 后真 call·三序言锚线性解码收敛＝D1/D2 census 各 5 全真站；宿主＝编排体孪生 A/B（A [0x6f94c630,0x6f94c6d8) 168B/43 0x6fbeda80 带 {D2→ea310→S2}／B [0x6f94c700,0x6f94c7a8) 168B/43 0x6fbedb30 带 {D1→ea390→S1}·arg=1 摘挂支顺序调用形）＝extent/sha/站表机器钉·全 SEQ 沿留。
- **勘正候选④**＝R211 §G③「SEH scope 槽」判读闭合＝handler 形坐实＋FuncInfo 实址补钉。
- 余力②＝B1a [-4] 残值读形带界闭合＝caller 站语境窗 [0x6f6e9241,0x6f6e9282) 23 条活字节复钉＝caller 零栈备料坐实（回退臂三站 {f0640→ef6b0→ee3d0} 零漂移〔R210① join〕）。

## 验证结果（纯取证零码·cargo 门不适用·全量未跑〔多窗口令〕）
- 探针 evidence/parsers/probe_render_sdbhost12_ev.py **29/29 PASS**＝首跑自检红零（builder 自身面修正两笔〔hashlib 导入/unused 警告位置前移〕均非期望值缺陷）＝--write 双跑均 29/29 EXIT=0＝--check 复跑 **CHECK: SAME** 同哈希 sha256 ae3cc8702549251ae0e14a4b1938a067ff704fa366385fe5a88e25bb13d8aa72（摘要 evidence/summaries/render-sdbhost12-ev.txt 12869B 纯 LF·CR=0）。
- 零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 crates 触碰。

## 未决项（沿留移交·第 213 轮起按需域窗）
① 新登记＝0f6ee6b0（S3 回调 callee）＋0f6ea310/0f6ea390（编排体中段 callee）＋编排体 A/B 全 SEQ 43×2（extent/sha/站表已钉）；② B2（menu 域窗·承原样）；③ 死码候选七件（归他机）＋承原样长列。


---

# 对账注记（第二道 B-1 续跑令消化·零行为）

本令所指 R212 面已于本会话落库推远＝提交 490f2db86（RENDER-SDBHOST9-EV 续棒＝render 台账 R212＝R211 沿留①③闭合·含①三件 own-body 0f6ff190/0f6ff140 字节恒等双副本＋0x6f70a380 条件回调薄壳＋③ 0x6f9316f8 __ehhandler handler 形判读＝勘正候选③④＋余力② B1a [-4] 残值读形带界闭合·探针 29/29 PASS 双跑同哈希 ae3cc870…8aa72）。机械核符三件：①`git log --all -- probe_render_sdbhost12_ev.py` 命中 490f2db86；②盘面 probe/summary 与 origin/main blob 逐字节一致＋探针 --check SAME；③origin/main 台账真身末节现读＝R212（本窗节·含沿留移交行与检索锚句）。调度快照「停滞未见落库」＝刷新撞落库/push 前的陈旧快照（本窗 .local/render-sdbhost12-ev/ ?? 件＝按纪律不入仓的工作转储·非未落库稿）。**停发判据＝origin/main 台账末节轮号 ≥ R212 即本世系（RENDER-SDBHOST9-EV·谱 a6d8bb207→490f2db86）已终·勿再派本面**；下一棒（第 213 轮起）按 R212 节沿留移交行查库后派新窗。本注记笔仅任务记录一件·零共享档触碰。
