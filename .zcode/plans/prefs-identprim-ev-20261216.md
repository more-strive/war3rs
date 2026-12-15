# PREFS-IDENTPRIM-EV 任务记录（2026-12-16·续棒窗）

## 目标
prefs 线续棒纯取证窗（menu 台账 R422·E-0287 增补 Q）：清账 R419 沿留⑤→R420/O 沿留④→R421/P 沿留④余件接转＝`FUN_6f30e020`/`FUN_6f30c590` 标识原语细面（+0x290/+0x2dc 域语义未逐）。FUN_6f280690 11603B 逐支大面不取（续棒令明示另刀）。零 REA job（零桥 capstone＋PE 直读）；零 War3.exe 启动/attach、零运行期探针、零视觉判读。

## 开工对账
- 调度基点续读＝fetch 后 HEAD 68ec5ac5（班中先落 f65e1d46/1254a30d＝terrain/audio 线、68ec5ac5＝TERRAIN-WATER-TABLE2-W 续棒 audio 台账轮 51，与本窗三共享档零交集）。
- 前窗 PREFS-FONTFLAG-EV 本会话已收班（6594e78f 在库·本续棒即同会话自任接续）。
- 台账末节现读 R421 顺延取号 **R422** 零撞号（同批窗 ListSessions 全 idle/异轨：BATTLE-TAIL-EV battle 台账、AUDIO-ALERT2-EV/ANIMA-MATRIX-EV 已收班、轮询窗）。
- 基准哈希双符实跑核过（War3.exe 487622df…5e0f2／Game.dll e04d1716…0c3a）。

## 证据 ID 与查库命中（引用不重证）
- **e0149**：FUN_6f30e020 体级在库（glue-data 查询 dispatcher·FUN_6f04efb0→*(链+0x10)+8 门→c590 else 0xff 哨兵|高 24 位·raw out-20261111144426-job-xi9s.json）；双孪生 0x6f285370/0x6f285400 消费语境。
- **e0210 事实②与增补**：FUN_6f30c1f0 桶式在库（[env+0x1c]+(([env+0x24]&key&0xff)*0xc) 链匹·三消费体清单 {3078c0 注销/c590 泵 sender 查/310380 PlayerLeave}·记录+0x36 槽号字节）。
- **e0219**：c590 以 ECX=&玩家域+0x290 查发送者（[+0x290] 语境 join）。
- **e0287 事实⑬与增补 M 事实 M4**：FUN_6f2da460 就绪流去重语境、FUN_6f2917f0 本地玩家槽行定位器（e020(记录首字节,序号) vs db40(序号) 标识对拍→相等返 [CTeamSetup+0x170][i]）。
- **e0147 5 收口注记**：FUN_6f30e020=glue-data 查询 dispatcher 0xff 哨兵。
- 空洞实锤＝+0x2dc 域语义全库零定谳（grep 6f30db40 体面零命中）＋四体字节全形从未入 prefs 域档。

## 定谳（详见 e0287.md 增补 Q）
1. **FUN_6f30e020 体全形 0x39=57B**（extent [0x6f30e020,0x6f30e059)）＝槽 0xd 管理器惰装→记录带基 *(链+0x10)+8→`imul ecx,edi,0x304; push ebx; add ecx,0x290; add ecx,esi`＝**records+idx×0x304+0x290 字节级实锤**→call FUN_6f30c590；缺省支 `or al,0xff`＝e0149「0xff 哨兵|高 24 位」字节实锤。签名＝ECX=标识字节/EDX=记录下标。
2. **FUN_6f30c590 体全形 0x1E=30B**＝push 栈参 key→call c1f0→命中 `mov al,[eax+0x36]`（节点+0x36 槽号·e0210 join）／miss `or al,0xff; ret 4`。
3. **FUN_6f30c1f0 体全形 0x3B=59B**＝掩码 [env+0x24]==-1 空哨兵门→桶项 12B（lea ecx,[eax+eax*2]）×[env+0x1c] 桶基→桶头 [env+0x8]→链走查 cmp [节点],key&0xff（next 池编码未展开＝沿留·会话域按需）；miss xor eax,eax ret 4。
4. **FUN_6f30db40 体全形 0x2A=42B＋+0x2dc 域定谳（本窗主新证）**＝`mov al,[带基+idx×0x304+0x2dc]`（SIB eax+edx·同源带基与 e020 互证）＝**第 idx 记录标识字节直读槽（1B/记录）**。域语义＝[记录+0x290]=标识→槽号哈希桶表（查询路）｜[记录+0x2dc]=标识字节直读槽（直读路）双通道闭合＝M4 标识对拍两侧全形在档（对合语义沿 M4 既档原文）。
5. **caller 全谱（E8 普查）**＝e020 恰 35 站（含 2da460/2917f0/双孪生区/NONE 门邻域在库语境）/db40 恰 21 站（29184b 对拍另一侧＋GS 域成对语境）/c590 恰 3/c1f0 恰 3＝**e0210 三消费体清单字节级互证全符**。
6. **写方静态面**＝[记录+0x2dc] 读站恰一真形（SIB 全图恰 2：db40 直读＋0x6f2d45e8 非记录带域；mod10 disp32 全图 61 候选 0x6f30 带全假 capstone 逐站定谳；会话带 disp8 [x+0x4c] 唯一站 0x6f30b828 假阳性销案＝宿主 0x6f30b603 销毁体管理器链 [链+0x44/48/4c] 三对象）＝**填充写方静态零命中＝沿留**（运行期他机/整带 memset·与 R420 [核+0x3f0] 同款处置）。顺带新钉 [记录+0x28c] 清零站线索 0x6f310438（join 素材归会话管理器域窗·沿留⑦原样不取）。

## 未决项（沿留移交 R423 起）
- R421 沿留 ①②③⑤⑥⑦ 原样：[核+0x3f0]/[+0x3f4] 填充写方／GS 带 +0x18 flag 与 +0x29 容量 byte 写方／GS 方法集逐体（按需）·e0109② 勘误候选⑥裁定归其窗·[GS+0x2c] 恒 0／R411 照录四件／R418 两件／[记录+0x28c] 旗细名（他域窗）。
- ④余件：FUN_6f280690 逐支〔E-0266 未决②〕（标识原语细面本窗闭合销案）。
- 新增候选：c1f0 链 next 池编码／FUN_6f312810 env 直消费体体级（站 0x6f30f7c8 `lea ecx,[esi+0x290]`·均会话域按需）／[记录+0x2dc] 填充写方（运行期）。

## 实现范围
纯取证零码：crates/ 零触碰。产出＝探针 evidence/parsers/probe_prefs_identprim_ev.py（新件）＋摘要 evidence/summaries/prefs-identprim-ev.txt（新件 50 行纯 LF）＋docs/evidence/e0287.md 增补 Q＋menu-parity-ledger.md R422 节＋tr-prefs.md 前沿行 R422 1:1 替换（三共享档均 BLOBFILE 自 68ec5ac5 HEAD blob 纯 LF 尾追加/替换·显式 --base）＋本任务记录（新件 LF）。工作件留 .local/prefs-fontflag-ev/ 不入仓；EVIDENCE.md/TRACKS.md 索引 token 零触碰（归收班窗）；他窗在途件零触碰零代修零卷入。

## 验证结果（实际输出）
- 探针：`python -I evidence/parsers/probe_prefs_identprim_ev.py` → **32 PASS / 0 FAIL**；`--write` → `written: evidence/summaries/prefs-identprim-ev.txt`；`--check` → `check same = True`（rc=0）；摘要 sha256 `c6270466cc04de65408882fdbfb370b3034055c18df1f9438f7fdf0aecd86854`（50 行纯 LF·CR=0）。
- 自检红三轮 8 笔全自身钉值/写址缺陷（体偏移误当绝对址三笔＋读长与期望串长度不配四笔＋一处 patch 源串不匹配静默未生效后核实真字节重修）逐笔修正＝「自检红先核自己钉值」先例续证。
- blob 构造核验：三 blob CR=0、尾 LF、基点=68ec5ac5 HEAD blob 字节（e0287 181197→189197B／台账 1383815→1388831B／tr-prefs 4501→4360B·L10 2847→2793B）。
- 纯取证零 crates（cargo 门不适用）；evidence_index_format 未跑（索引 token 零触碰）；**全量未跑（多窗口令）**。
