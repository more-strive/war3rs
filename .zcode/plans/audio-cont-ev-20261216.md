# AUDIO-CONT-EV 任务记录（audio 台账轮 65·2026-12-16）

## 目标

消费轮 64（AUDIO-R1TAIL-EV，187cb2c3）沿留移交①＝FUN_6f1a0a40/FUN_6f1a0660 两表原语体级＋0x6fbe3fec 全局表柄运行期装载链（e0281 域·串/表域·按需件）。纯取证零码窗：零 REA job（零桥 capstone＋PE 直读全程）、零 crates、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。

## 身份与对账

- 调度基点 HEAD=760177ce；开工 fetch 后 origin/main=bb61b0de（班中 c20c75b9 menu／ce9703ca+760177ce battle／bb61b0de tga 先落，audio 域零交集）；台账真身（HEAD blob）末节现读轮 64，取号轮 65 零撞号。
- 前身 AUDIO-R1TAIL-EV sess_a45b09fe 现态核验：idle（22:08 本地落库轮 64 后停滞），ListSessions 零复活撞车；其轮 64 已收口（187cb2c3 在 origin/main），无留盘未跟踪件归属本窗。
- 任务面查库零被消费：FUN_6f1a0a40/FUN_6f1a0660/0x6fbe3fec 在 docs/evidence/、evidence/summaries/、crates/ 全零在档（仅轮 64 e0281 增补节内引用）。
- 基准哈希：Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a＝探针 S0 断言过。

## 证据 ID 与资源/REA 依赖

- 本刀＝E-0281 增补节（新节 E0281-TBLPRIM-EV），零新 E-ID、零新 raw、零 REA job。
- 查库命中即引：e0279 L823/L928（thunk 五槽机械走链＋GetOrCreate 族同机制）、e0122 L20（#509 cap 0x7fffffff 协议）、e0178 L35/L89＋e0143 L20（0x6f77121f＝CRT atexit 族＋CRT 桩形＋not-eax 哨兵）、e0281 E0281-R1TAIL-EV 节（轮 64 FUN_6f1a0e00 体）、SHOREBAND-EV 轮 45（.data 零填充尾区坑注记）。
- 工作件（不入仓）：.local/audio-cont-ev/（recon1–4 侦察脚本、ledger/traudio/e0281 blob 构造件）。

## 定谳（八件＋精化候选一件）

1. FUN_6f1a0a40＝查表原语全体级（[0x6f1a0a40,0x6f1a0ab3) 50 条·ret 4）：mask==-1 早退→Storm!#590 哈希→桶=哈希&[+0x24]→[槽+8] 头（≤0 空桶哨兵）→[node+8]==哈希门→#509 fold([node+0x1c],名,0x7fffffff)==0 命中返节点→next=[[槽+0]加数+node+4] 链走。
2. FUN_6f1a0660＝插入原语全体级（[0x6f1a0660,0x6f1a06fc) 64 条·ret 0xc {哈希,参2,参3}）：惰建门→FUN_6f1a0800 保底→vt+4 虚调条目建→[+4]加数+节点=MRU 框→摘链重链→[+8]=新头·返节点。
3. 运行期装载链全闭：.rdata 初始化表 0x6f94f10c→CRT 桩 0x6f0055a0 {ctor FUN_6f19fb80 30 条（装 vt 0x6f964d6c／[+4]=0x14 加数基／头框自指与 ~自指哨兵／零带／[+0x24]=-1）＋atexit(0x6f945d40) 经 0x6f77121f}→退出侧 dtor 0x6f945d40（43 条·SEH 0x6f8bcb84·vt 重装＋FUN_6f1a04c0(1)＋邻件 0x6fbe4000/0x6fbe3ff0 两析构＋[0x6fbe3ff4/ff8] 摘链清零）。
4. 惰建 FUN_6f1a0440（36 条）：[+0x24]=3（4 桶）→FUN_6f1a0cb0(&this+0x14, 4)→逐 12B 槽框 {+0=0xc 加数, +4=自指, +8=~自指}。
5. vt 0x6f964d6c 四槽 {FUN_6f1a0550, FUN_6f1a0580, FUN_6f19ffd0, FUN_6f1a0190}＋vt+0x10=0x6f964d7c＝"HSTRINGREF" 12B 标签原址（轮 64 edx 钉坐实＝vt 镜像内嵌）；条目 vt 0x6f964d5c 四 dword；vt+4＝FUN_6f1a0580 条目建体（78 条：#401(参3|8, tag 0x6fb82314, -2, 参2+0x20)→零带→条目 vt 装→桶框重链）；vt+0＝FUN_6f1a0550 条目析构（16 条：内层虚调＋#403 同 tag 释放）。
6. 分配 tag 0x6fb82314＝".?AUSTRINGREF@@"（RTTI 名）＝条目类型 STRINGREF 定谳；条目布局（读法·逐站可溯）0x20B 双侵入链 {+0 条目vt/+8 哈希/+0xc 桶框反链/+0x10 桶链 next/+0x14 表框反链/+0x18 MRU next/+0x1c 串柄}。
7. census 三谱：0x6fbe3fec 全镜像恰 6 站字面量；FUN_6f1a0a40 E8 恰 2 站；FUN_6f1a0660 E8 恰 3 站；FUN_6f1a0e00 E8 恰 2 站 {0x6f13c6f5, 0x6f186afa}；转发桩 0x6f1a0dd0（9 条 thiscall→查表转发器）E8/E9/指针三通道全零＝孤桩（死代码候选）。
8. 维护带：FUN_6f1a0800（53 条：mask 上限 0x1fff／[+0x10] 衰减 −3 取整 0／桶走查 +1／>0xd→FUN_6f1a0200(2*mask+2)）；extent 级＝FUN_6f1a0200（208 条扩容/rehash）、FUN_6f1a0cb0（97 条槽阵分配）、FUN_6f1a0eb0（29 条通用摘链体）。
- 精化候选一件（登记不翻原文·本域自裁）：轮 64 事实⑲「0x6fbe3fec＝运行期表柄」精化为「静态全局对象 this 本址·vt 由 ctor 运行期装」（盘面读零＝轮 45 零填充尾区坑族同型）。

## 未决项（沿留移交轮 66 起）

①STRINGREF 链接编码全字段规则表（加数框协议 12B 框 {加数,反链,next} 相对/绝对/~哨兵三形逐字段机械对拍；手推模型须对拍纪律）＝串/表域按需；②FUN_6f1a0200 扩容/rehash 体 208 条全体级；③FUN_6f1a0cb0 槽阵分配体 97 条全体级；④vt+8/vt+0xc 两体＋条目 vt 三体；⑤0x6fbe3ff0/0x6fbe4000 两邻件业务名（dtor 组联动）；⑥转发桩 0x6f1a0dd0 孤桩终局；⑦FUN_6f13c6f5 容器真界与业务名＝模型域按需；⑧轮 64 沿留②③④⑤⑥（勘误候选 e0297 L206 归属窗）与轮 63/61/60 接转原样。

## 实现范围

- evidence/parsers/probe_e0281_tblprim_ev.py（新件·零桥探针 14 节 178 断言）
- evidence/summaries/e0281-tblprim-ev.txt（新件 46 行纯 LF）
- docs/evidence/e0281.md（增补注记 2026-12-16 E0281-TBLPRIM-EV 节·BLOBFILE 自 HEAD blob 纯 LF 尾追加）
- .zcode/plans/audio-asset-ledger.md（轮 65 节·BLOBFILE 同口径）
- docs/tracks/tr-audio.md（前沿行 1:1 锚替换·11 行守恒）
- .zcode/plans/audio-cont-ev-20261216.md（本记录·新件 LF）
- EVIDENCE.md/TRACKS.md 索引 token 零触碰；crates/ 零触碰；他窗在途件零触碰。

## 验证结果（定向口径；全量未跑〔多窗口令〕）

- 探针 probe_e0281_tblprim_ev.py --write 双跑 178/178 全绿同哈希 sha256 7109c4fd5100cf1700a1996beee883b4b58125c8e2df89612f68eba65b0a5a83；--check 复跑 179/0（含 summary_hash 检）。
- 自检红一轮 1 笔＝自身钉值笔误（je 0x6f1a06e2 实站 0x6f1a06b7），按 recon 真字节修正后全绿＝「自检红先核自己钉值」先例续证。
- 行尾守恒：e0281.md/台账 HEAD blob 纯 LF 尾追加；tr-audio LF blob 11 行守恒 CR=0；探针/摘要/任务记录纯 LF（探针 LF 598 CR 0；摘要 LF 46 CR 0）。
- 纯取证零 crates：cargo 门不适用；evidence_index_format 未跑（索引表零触碰）。

## 轮 66 追记（AUDIO-GROW-EV·自任接续刀·2026-12-16）

### 目标

自任接续消费轮 65 沿留②③＝FUN_6f1a0200 扩容/rehash 体 208 条＋FUN_6f1a0cb0 槽阵分配体 97 条全体级（e0281 域·串/表域）。避让核：ListSessions audio 面唯一活跃窗＝本窗；git log 最新落库全在 battle/menu 零交集。纯取证零码，零 REA job／零 crates／零启动／零 attach／零运行期探针／零视觉／零 unicorn。

### 定谳（事实⑨–⑮，详见 e0281.md E0281-GROW-EV 节）

⑨ FUN_6f1a0200＝扩容/rehash 体全体级（208 条·ret 4）＝四相位：P1 局部链收集（栈头框 {0xc,自指,~自指}＋走全部旧槽摘节点重链）；P2 新槽阵 FUN_6f1a0cb0(&+0x14, 新桶数)，败→[+0x24]=−1 重置＝惰建再入回退，逐新槽 {0xc,自指,~自指}，新掩码=桶数−1；P3 重散列（[node+8]&新掩码 弹出重列）；P4 净化尾。⑩ FUN_6f1a0cb0＝槽阵分配/收缩体全体级（97 条）＝收缩臂（jae 保计数／严格缩逐槽摘链）＋扩容臂（粒度→0030→af0→新槽 {0xdddddddd,自指,~自指}→计数写）。⑪ FUN_6f1a0af0＝数组重分配体站级（117 条）＝#405(0x10,-2, tag 0x6fb8232c, 12·容量, 旧数组) thunk 0x6f12062e→败→#401＋逐框搬移＋#403（e0279 L162 字节坐实）。⑫ FUN_6f1a0030＝粒度取幂（21 条，0x15 上限钉）。⑬ FUN_6f1a0c30＝reserve 包装（32 条·ret 8·孤体 E8/E9 零）。⑭ RTTI tag 双钉＝节点 tag 0x6fb82314=.?AUSTRINGREF@@＋数组 tag 0x6fb8232c=.?AV?$TSExplicitList@USTRINGREF@@…＝TSExplicitList<STRINGREF> 桶容器模板定名。⑮ census 四谱＝0200 E8 恰 1∈ensure／cb0 恰 2／af0 恰 2／0030 恰 2·E9 全零＝维护带封闭自洽。

### 验证结果（定向口径；全量未跑〔多窗口令〕）

- 探针 probe_e0281_grow_ev.py --write 双跑 97/97 全绿同哈希 sha256 7051d97e7429ec7eb15afcd2819215409a4319275c440079009939805c23bfd6；--check 98/0（含 summary_hash）。自检红一轮 2 笔全自身钉值笔误（call af0 实站 0x6f1a0ced／0x6f1a0bcf 实为 mov [edx],eax），按 recon 真字节修正后全绿。
- 摘要 evidence/summaries/e0281-grow-ev.txt 29 行纯 LF；探针纯 LF。
- 行尾守恒：e0281.md/台账 HEAD blob 纯 LF 尾追加；tr-audio LF blob 11 行守恒。

### 沿留移交（轮 67 起）

①STRINGREF 链接编码全字段规则表（轮 65 沿留①原样）＝串/表域按需；②vt+8/vt+0xc 两体＋条目 vt 三体；③0x6fbe3ff0/0x6fbe4000 两邻件业务名；④转发桩 0x6f1a0dd0 孤桩＋FUN_6f1a0c30 孤体终局；⑤FUN_6f13c6f5 容器真界＝模型域按需；⑥TSExplicitList 模板全家族普查＝按需；⑦轮 64 沿留②③④⑤⑥与轮 63/61/60 接转原样。

## 轮 67 追记（AUDIO-LINK-EV·调度续棒令自任接续·2026-12-16）

### 目标

消费轮 66 沿留①＝STRINGREF 名表链接编码全字段规则表机械对拍（手推模型须对拍纪律收口）。通道＝uc_emu32 真字节执行台（真 FUN_6f19fb80 ctor＋真 FUN_6f1a0660×2 插入含惰建全真链＋真 FUN_6f1a0a40 四查询；Storm 替身 #590=E-0221 转录公式级承载＋#509 折叠＋#401/#405/#403 合成堆）。分段单实例（SEG A 变更段/SEG B 查询段·独立进程独立输出）；内存护栏 WMI FreeVirtualMemory≈43GB＞10GB 过。

### 定谳（事实⑯，详见 e0281.md E0281-LINK-EV 节）

链接编码规则表执行级实证：框=12B {加数,正向,反向}·空框={A,&+4,~&+4}（负号=空判据）；加数=框在宿主内偏移常量（槽 0xc/表 0x14→节点桶框=节点+0xc·MRU 框=节点+0x14）；桶内走链域=节点+0x10（头=[槽+8] 绝对节点·新插头插·下一跳到更旧·终=~&槽+4）；桶框反向域=节点+0xc；MRU=框级双链（T+08=最新框址·T+0c=首插节点）；衰减 [T+10] 占桶 ensure +1；查询双门执行级对拍过。与手推模型偏差三笔（对拍抓出）：相对=常量偏移（链接域恒绝对址/~哨兵）；旧节点桶框+0 二插后=新框址；MRU 尾锚=首插节点（非最新）。

### 验证结果（定向口径；全量未跑〔多窗口令〕）

- bench_e0281_link_ev.py SEG A 22/22＋SEG B 5/5（--write 双跑＋--check 同哈希 6cce6952493a6cc12cf69299457b2f587e0e84d74be715664b3dd65bce7db98c／c321360ca4d45a7e23571b01e678e26360e5ac27533a33c04f252136cabddb21）。
- 发现段 5 笔红全自身钉值（占用槽框形/桶框反向域二插更新/MRU 尾锚），按实跑观察修正＝「首跑发现→钉值→双跑确定性」对拍配方首例。
- 摘要 e0281-link-ev-A.txt 13 行＋-B.txt 3 行纯 LF。

### 沿留移交（轮 68 起）

①vt+8/vt+0xc 两体＋条目 vt 三体＝串/表域按需；②0x6fbe3ff0/0x6fbe4000 两邻件业务名；③转发桩/c30 孤体终局；④FUN_6f13c6f5 容器真界＝模型域按需；⑤TSExplicitList 模板全家族普查＝按需；⑥轮 64 沿留②③④⑤⑥与轮 63/61/60 接转原样。

## 轮 68 追记（AUDIO-STUB-EV·调度续棒令自任接续·2026-12-17）

### 目标

消费轮 67 沿留③①＝转发桩 0x6f1a0dd0 终局销案＋tbl vt+8/vt+0xc 两体与条目 vt 三体体级。零桥 capstone＋PE 直读；零 REA job／零 crates／零启动／零 attach／零运行期探针／零视觉／零 unicorn。

### 定谳（事实⑰–㉔，详见 e0281.md E0281-STUB-EV 节）

⑰ 转发桩终局销案＝E8/E9 复核零＋全镜像 dword 字面量复核零＋PE 重定位目录 rva=0/size=0（无 reloc 表＝绝对指针通道与字面量通道结构性重合·无独立第四通道）→终局＝孤桩（死代码·终局），运行期间接面保守注记归他机。⑱ tbl vt+8 FUN_6f19ffd0（18 条·ret 4）＝条件释放体。⑲ tbl vt+0xc FUN_6f1a0190（13 条）＝clear 复位体。⑳ entry vt+0 FUN_6f1a0000（18 条）＝条目 deleting dtor（父 vt 0x6f95d6dc 切换）。㉑ entry vt+4 FUN_6f0e2170（6 条）＝deleting 转发器。㉒ entry vt+8 FUN_6f1a01e0（2 条）＝GetName 串 getter。㉓ 两 cleanup helper＝FUN_6f19fe00（47 条表清理·尾后无 int3 邻体直连）＋FUN_6f19fe90（13 条摘链箱）＋FUN_6f19fd70（49 条父清理·caller E8 恰 1＋E9 恰 1 尾跳别名）。㉔ tag/vt 双钉＝"delete" tag 0x6f950b70＋父 vt {6f0e1970, 6f0e2170, 6f0e1cf0, COL 6fa70734}（0x6f0e 模板带·无内嵌 tag）。census＝五体 E8/E9 全零＝vt 槽纯虚分派预期正证据。

### 验证结果（定向口径；全量未跑〔多窗口令〕）

- probe_e0281_vt69_ev.py --write 双跑 69/69 首跑绿（自检红零）同哈希 sha256 d4465484a0ad4fe95427579fc0c06de9f41e7a843f33ce20ba8394890d5f59cd；--check 70/0（含 summary_hash）。
- 摘要 evidence/summaries/e0281-vt69-ev.txt 25 行纯 LF。
- 行尾守恒：e0281.md/台账 HEAD blob 纯 LF 尾追加；tr-audio LF blob 11 行守恒。

### 沿留移交（轮 69 起）

①0x6fbe3ff0/0x6fbe4000 两邻件业务名＝串/表域按需；②FUN_6f13c6f5 容器真界＝模型域按需；③TSExplicitList 模板全家族普查＝按需；④父类布局/本表布局层间关系（父清理体 +0x14 释放支空转注记展开）＝串/表域按需；⑤轮 64 沿留②③④⑤⑥与轮 63/61/60 接转原样。
