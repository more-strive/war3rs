# PREFS-GSBAND-EV 任务记录（2026-12-16·续棒第二刀）

## 目标
prefs 线续棒纯取证窗（menu 台账 R423·E-0287 增补 R）：清账 R420/O 沿留②→R421/P→R422/Q 沿留② 接转件＝「GS 带 +0x18 flag 域名与 +0x29 容量 byte 写方（槽记录集结构域）」。FUN_6f280690 逐支大面不取。零 REA job（零桥 capstone＋PE 直读）；零 War3.exe 启动/attach、零运行期探针、零视觉判读。

## 开工对账
- 调度注记基点 6594e78f＝快照滞后（本会话 R421/R422 两刀已在库）＝令文「台账末节现读为准」覆盖。
- fetch 后 HEAD b64a10b6→班中再落 5582c23e＝AUDIO-TAIL-EV（audio 台账·零交集）＝台账末节现读 R422 顺延取号 **R423** 零撞号。
- 候选顺延判定：沿留①[核+0x3f0] 填充写方＝静态判死（R420 外部模块/运行期）→③按需/④明令不取/⑤⑥⑦照录他域/⑧会话域按需＝取件②。
- 基准哈希双符实跑核过；同批窗全异轨零撞车。

## 证据 ID 与查库命中（引用不重证）
- R403 事实㉝（GS+0x28/0x29 写站族判读·word 站·REBUILD 站 0x6f282bab）／R420 定谳②⑤（核带 +0x3ec 结构·校验体 FUN_6f2834c0·GS 镜像带 GS+0x18·三实例同形推断·FUN_6f282d40/282df0/287280 锚·Ordinal_402 注册键 0x6fb8278c）／R403 三分单例（[0x6fbe4fe0]=CNetGlueGameSetup）／e0287 谓词表（FUN_6f2821e0/2821f0 两 getter 分立）／R402 FUN_6f282d40 槽色真源链。

## 定谳（详见 e0287.md 增补 R）
1. **[GS+0x29]＝带+0x11 容量 byte（cap）语义坐实**：同位偏移对合（核 +0x3fd/GS +0x29/NGS +0x29/栈装载集 +0x11）＋核侧校验体 FUN_6f2834c0 `movzx eax,byte [esi+0x11]→cmp eax,edx→ja` count≤cap 字节级实锤（R420 join 复钉·9·行 倒走复钉）。
2. **写站链**：FUN_6f281ec0 装载完成体（`lea ebx,[edi+0x18]` 带基→FUN_6f286bd0 整带拷贝→[带+0xc]/[带+0x10]/**[带+0x11]** 三散字段写站·站 0x6f281f48＝栈装载记录+0x11 同位拷贝）＝R403「word 站 0x6f281f42/48」byte 级精化勘误候选（真编码带基+0x10/+0x11 byte 形·域值不变）；REBUILD 站 0x6f282bab。
3. **REBUILD 宿主翻案候选（主新证）**：caller 0x6f281441 站 ECX=FUN_6f2821e0()＝`mov eax,[0x6fbe4fe0]; ret`＝**CNetGlueGameSetup getter**（本窗新钉·数据核 getter=FUN_6f2821f0=[0x6fbe5358] 分立复钉）⇒REBUILD 站段＝**NGS+0x18 带（第四实例）**＝R403「GS+0x28/0x29」判读翻案候选＋R420 三实例升四实例候选（登记不翻原文·归 R403/R420 域档裁定）。caller 恰 3（0x6f281441 ECX=NGS／0x6f28186f arg1=ecx 布尔／0x6f2c32be arg1=0）＝NGS 容量值域 0/布尔非 GS 面。
4. **双带重建/拷贝体全形**：FUN_6f230010（`lea esi,[eax+eax*8]`=new_count×9／Ordinal_402 双 thunk 0x6f12062e/28／`mov [edi],eax` count 写／cmovb min(new,old) grow 保留拷贝）＋FUN_6f286bd0（同构重分配＋movq xmm0 8B＋mov al 第 9B＝9B/记录整带拷贝字节级实锤·R420 字段表载体）。
5. **[GS+0x18] flag 域名静态未逐＝沿留**：band disp8+0x18 写站 5 候选逐站 capstone 真指令边界销案全零（中段/int3 区/真指令另体 FUN_6f29a080 4B 带重建姊妹体）；REBUILD 清零站随宿主翻案归 NGS 带；读站 22 站逐站 GS 基判定未逐（带基持有体定位法沿留）。
6. **假阳性销案面**：band disp8+0x29 byte 全图零（真编码=带基+0x11 形·写站恰 2）；[带+0x11] byte 读写 4 候选逐站销案（0x6f281b45 test 中段／0x6f281b48 je 中段／0x6f283384 pop esi／0x6f284a27 lea edx 中段）＝GS 侧 cap 读方静态零命中＝消费静态未逐沿留。

## 未决项（沿留移交 R424 起）
- ①[核+0x3f0]/[+0x3f4] 填充写方（外部模块/运行期）②**[GS+0x18] flag 域名（读写方静态零命中·band 读站 22 站逐站 GS 基判定未逐）**③GS 方法集逐体（按需）·e0109② 勘误候选⑥裁定归其窗·[GS+0x2c] 恒 0④FUN_6f280690 逐支（大面另刀·+0x29 容量 byte 写站链本窗销案）⑤R411 照录四件⑥R418 两件⑦[记录+0x28c] 旗细名（他域窗）⑧R422 新候选原样⑨R423 新增＝REBUILD 宿主翻案裁定（归 R403/R420 域档）／FUN_6f281ec0 宿主链静态闭（caller 0x6f1c2472∈w3i 域·0x6f285934∈GS 槽事件域各上一层）／GS 侧 [GS+0x29] cap 读方消费（运行期/间接形）／FUN_6f29a080 4B 带重建姊妹体归属。

## 实现范围
纯取证零码：crates/ 零触碰。产出＝探针 evidence/parsers/probe_prefs_gsbandbox_ev.py（新件）＋摘要 evidence/summaries/prefs-gsbandbox-ev.txt（新件 57 行纯 LF）＋docs/evidence/e0287.md 增补 R＋menu-parity-ledger.md R423 节＋tr-prefs.md 前沿行 R423 1:1 替换（三共享档 BLOBFILE 自 5582c23e HEAD blob 纯 LF·显式 --base）＋本任务记录（新件 LF）。工作件留 .local/prefs-fontflag-ev/ 不入仓；EVIDENCE.md/TRACKS.md 索引 token 零触碰；他窗在途件零触碰零代修零卷入。

## 验证结果（实际输出）
- 探针：`python -I evidence/parsers/probe_prefs_gsbandbox_ev.py` → **39 PASS / 0 FAIL**；`--write` → `written: evidence/summaries/prefs-gsbandbox-ev.txt`；`--check` → `check same = True`（rc=0）；摘要 sha256 `262f01d5c861c3da2a5f241d9e026c48a90d3495b6ad146f071c3f12e27fd219`（57 行纯 LF·CR=0）。
- 自检红三轮 14 笔全自身钉值缺陷（capstone 助记符手拼 hex 与真字节出入族六笔 ModRM 手拼错＋读长不配四笔＋读 6 含下条首字节一笔＋walk 期望串笔误一笔＋一处三元占位怪形清理）逐笔真字节提取脚本修正＝「自检红先核自己钉值」＋「手抄公式须机械对拍」两先例续证（钉值一律脚本真字节提取禁手拼）。
- blob 构造核验：三 blob CR=0、尾 LF、基点=5582c23e HEAD blob 字节（e0287 189197→199050B／台账 1388831→1395233B／tr-prefs 4501→4972B·L10 2793→3405B）。
- 纯取证零 crates（cargo 门不适用）；evidence_index_format 未跑（索引 token 零触碰）；**全量未跑（多窗口令）**。
