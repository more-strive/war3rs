# BATTLE-REALIZE-EV 任务记录（2026-12-16·battle 台账 R407·纯取证零码）

## 目标
battle 台账 R406 沿留移交（R407 起）②③清账：②选集 realize 域五 callee 体级全转录（FUN_6f64c5a0／FUN_6f358af0／FUN_6f274ae0／FUN_6f274c30＋R406 11 靶表第五件 FUN_6f635190 补齐「五」计数·FUN_6f271290 双链走查体的 callee 面）＋③FUN_6f72f200 业务名定谳。取证窗只铺选集 realize 域这一个子系统面，不写行为代码；勿取＝R406 沿留⑤ FUN_6f6a2380（e0279 域窗）；沿留①（FUN_6f674250×4 站＋0x6fbe4f10 写方）本窗未自任接续（余力不足）＝原样接转 R408。

## 证据 ID 与资源/REA 依赖
- 主档：docs/evidence/e0213.md（增补 BATTLE-REALIZE-EV R407 节·BLOBFILE 自 25a7f208 HEAD blob 纯 LF 尾追加·显式 --base）。
- 查库先行 join（零重证）：e0250 增补二十七/二十九（FUN_6f64c5a0 70B 在档＝复核钉 join）、E-0177/E-0213（FUN_6f34f3a0 CGameUI getter／FUN_6f30e9a0 在局门）、E-0046（FUN_6f6f0640 图像名解析→FUN_6f6f0260 TGA/BLP 装载器）、e0177/e0209（FUN_6f356e50 回正常 UI）、R401（FUN_6f326ba0「Sync remove dead」）、e0257 增补七（[0x6fbe4238]=CGameState／byte33 hero 字母）、e0229:528（FUN_6f713b20 阴影纹理装载业务锚）、e0264:41/51（贴印链/死亡处理器 join）、R139（FUN_6f67b5b0 SetUnitOwner）、e0176:10（CImVector@NTempest Storm stpl.h 家族）、R391（cookie DAT_6fb6a774 槽）。
- REA 依赖：零 job（桥未触碰＝零桥 capstone＋PE 直读通道）；零 War3.exe 启动/attach；零运行期探针；零视觉判读；零 unicorn/执行台。
- 基准哈希：sha256sum 实跑双符吻合（War3.exe 487622df…5e0f2／Game.dll e04d1716…0c3a）。

## 实现范围（定谳面）
- **定谳① FUN_6f358af0＝选集记录展示引用清理包装体**（12 条·[0x6f358af0,0x6f358b0a) 26B）：FUN_6f34f3a0(0,0)→FUN_6f34ed00(CGameUI,记录)；配套 FUN_6f34ed00 24 条＝在局门非零即返（仅非在局面执行）→[CGameUI+0x220] 帧→FUN_6f350bb0→[[帧+0xc]+0x194]==arg→FUN_6f356e50。E8 恰 5。
- **定谳② FUN_6f274ae0＝异步子组移除体**（114 条·[0x6f274ae0,0x6f274c28) 328B·fmt 双录坐实）：FUN_6f66e6a0 单位门→[this+0x204] 带标记 next 子组链→FUN_6f272910 首单位粗匹配→vt+8 slot2 精确匹配→FUN_6f326ba0 日志＋FUN_6f273290（ret 桩）→空组 FUN_6f271de0 摘除（TD CSubgroupListNode 0x6fb88790）＋dec [this+0x208]＋光标 [this+0x20c] 命中→FUN_6f2758f0 重置（断言行 0x6b2 新钉·[0x6fbe4f10] 同址再证）。E8 恰 3。
- **定谳③ FUN_6f274c30＝AGILE 记录命中释放体**（14 条·38B）：arg==[this+0x1e4]→FUN_6f2718f0（22 条＝vt slot101 通知＋dec [rec+4]→vt[0] 析构＋槽清零）。E8 恰 3。
- **定谳④ FUN_6f635190＝单位活门复合谓词（第五件）**（14 条·43B）：[unit+0x2e] bit15∧在局门∧[CGameState+0x34]+0x24 bit0；走查站 0x6f271463/0x6f271585 双钉。
- **join 件 FUN_6f64c5a0**＝e0250 在档复核钉全过（70B/26 条·0x6f64c5b8/0x6f64c5ce 双站）＝零新落库。
- **定谳⑤ FUN_6f72f200＝阴影图装载＋1 位 alpha 掩码生成体**（108 条·[0x6f72f200,0x6f72f33e) 318B）：FUN_6f6f0640 装载→{+0 宽,+4 高}→对齐扩容（FUN_6f031430/FUN_6f0355e0·容器 {+0x10 cap,+0x14 用量,+0x18 指针}·标签 0x6fb7a8b4='.E'）→逐像素掩码（行翻转·BGRA[+3] alpha 0x80 门 sbb→0xFF/0x00·BGRA[+2]>0 记 {+8,+0xc} 最右/最下非零）→TD CImVector@NTempest 释放；唯一 E8 caller 0x6f713bed∈FUN_6f713b20（e0229:528 join）＝业务名闭账。
- **S7 宿主语境**＝FUN_6f274c60（154 条）头段命名候选「死单位记录移除（带可选通知）」宿主；FUN_6f274330/FUN_6f66abd0/FUN_6f63d2c0/FUN_6f6a3bb0 语义未析沿留。

## 未决项（沿留移交 R408 起）
①FUN_6f674250×4 站宿主语义＋0x6fbe4f10 全局写方（R406 沿留① 原样接转）；②五宿主体级 {FUN_6f274c60/FUN_6f274330/FUN_6f66abd0/FUN_6f63d2c0/FUN_6f6a3bb0}；③FUN_6f34ed00 [CGameUI+0x220] 帧域＋FUN_6f350bb0＋[帧+0xc]+0x194 展示记录字段域；④FUN_6f672b30/[unit+0x1f8]→FUN_6f543830 尾调门业务语义；⑤FUN_6f6a2380＝e0279 域窗（勿自取）；⑥populate 三词表消费域＝写码窗按需；⑦R398 沿留⑦照录＋'orp^' 维持 e0211:183 边界沿留。

## 验证结果（实际输出）
- 探针 evidence/parsers/probe_battle_realize_ev.py：**218 PASS / 0 FAIL**（S1–S7 七节；E8 全段脚本普查四靶恰数 {5/3/3/1}＋序言回扫宿主谱＋字符串/TD 四钉＋realize 走查三站 join）。
- `--write` 双跑同哈希：`2c64a1caf36b0ef7f2dff0271afa2db8738baac30f6edfab30fcc5eab229a860`；`--check` same=True。
- 自检红两轮 13 笔全自身缺陷（n/hex 配比×6／extent 端点含尾垫 int3 误取×4／邻函数头定位偏移×2／jae 站址误取 cmp disp8 位）逐笔真字节修正＝「自检红先核自己钉值」先例续证。
- 纯取证零 crates＝cargo 门不适用；evidence_index_format 未跑＝EVIDENCE.md/TRACKS.md 索引 token 零触碰；**全量未跑（多窗口令）**。

## 账目
docs/evidence/e0213.md（增补节）＋.zcode/plans/battle-parity-ledger.md（R407 节）＋docs/tracks/tr-battle.md（前沿行 R407 插入）＋evidence/parsers/probe_battle_realize_ev.py＋evidence/summaries/battle-realize-ev-20261216.txt（均新件/增量纯 LF）＋本记录。工作件留 .local/battle-realize-ev/ 不入仓；crates/ 零触碰；他窗在途件（盘面 M 与未跟踪 recon*.py 等）零触碰零代修零卷入。

---

# 追记：R408 自任接续刀（2026-12-16·同窗＝R406 沿留① 清账）

## 目标
任务书条款「本刀落库后，同域沿留若还有可独立闭合的下一件且无他窗在做，可自任接续再做一刀」兑现：R407 沿留①（＝R406 沿留① 原样接转）＝FUN_6f674250×4 站宿主语义＋0x6fbe4f10 全局写方。避让核＝ListSessions（battle 线全 idle 已收班）＋git fetch 后 origin 顶=本窗 b730477e＝零他窗在做。

## 证据 ID 与资源/REA 依赖
同 R407 证据链续用＋本刀 join：E-0231（DAT_6fbb81d4 tick 对池）、R400 沿留①（FUN_6f668890 管理对象在档名）、R403（FUN_6f17a710 句柄解析）、TIMER-EV3（test ah,0x44 相等惯式 join）、R406（FUN_6f275d90 快照站/[0x6fbe40a8] 双表基/尾段四站）、R407（FUN_6f672b30/FUN_6f274ae0/FUN_6f2758f0 断言门）。零 REA job；零 War3.exe 启动/attach；零视觉判读。

## 实现范围（定谳面）
- **定谳① FUN_6f674250 全形＝单位选集比较值装配体（候选名登记）**（54 条·[0x6f674250,0x6f6742f1) 161B·ret 4·thiscall=unit）：四段装配序（BSS tick 池基值两态→FUN_6f672b30 门值→hero 字母支（FUN_6f66aa60 差值＋FUN_6f66dfe0 门值）→[unit+0x30] 句柄解析支（FUN_6f674300/FUN_6f17a710 join）→0x6f05 带合并三原语→arg 出参）。
- **定谳② FUN_6f271290 尾段四站宿主语义＝构建可比值选优**：edi/ebx 各两出参→ebx 出参首 dword movss vs edi 出参首 dword ucomiss 相等惯式→平局 [ebx+0x30] jge 决胜→[0x6fbe40a8] 续环；出参首 dword＝选集比较浮点键。
- **定谳③ 0x6fbe4f10 写方恰 2 站全在 FUN_6f274330**（+1@0x6f2743ca／+0@0x6f274513）＝FUN_6f274330＝批量移除驱动体（快照→旗=1→FUN_6f274ae0 批量环→旗=0）＝0x6fbe4f10＝批量选集更新进行旗（读恰 8 站全 cmp 形·写读全封闭选集域 0x6f27 带·disp32 全落点恰 10 处）。
- **S11 FUN_6f674250 caller 全谱恰 35 站 11 宿主**（序言回扫逐站归属全钉）。

## 未决项（沿留移交 R409 起）
①FUN_6f274330 全形；②0x6f05 带三原语 {FUN_6f053b90/FUN_6f0527e0/FUN_6f0529d0} 体级；③FUN_6f668890 管理对象与差值域语义；④FUN_6f674300 全形＋[0x6fbec494] 写方；⑤FUN_6f674250 11 宿主体级；⑥BSS 五全局运行期值＝他机件；⑦R407 沿留②–④⑥⑦ 原样接转。

## 验证结果（实际输出）
- 探针 evidence/parsers/probe_battle_realize_ev.py 增节 S8–S11 累计 **348 PASS / 0 FAIL**（R407 218＋R408 130）。
- `--write` 双跑同哈希：`ecf2edddd1fa122cdfa5cb032f97799d93f8653ab3985f787e5072ffafd2e05a`；`--check` same=True。
- R408 自检红一轮 4 笔全自身缺陷（jne n/hex 配比／cmp 方向误标 39 形／disp32 落点表址取指令首非 disp32 首）逐笔真字节修正。
- 纯取证零 crates＝cargo 门不适用；evidence_index_format 未跑＝EVIDENCE.md/TRACKS.md 索引 token 零触碰；**全量未跑（多窗口令）**。

## 账目（R408）
docs/evidence/e0213.md（增补 R408 节·BLOBFILE 自 b730477e HEAD blob 尾追加·显式 --base）＋battle-parity-ledger.md（R408 节·同口径）＋docs/tracks/tr-battle.md（前沿行 R408 插入·同口径）＋探针/摘要更新＋本记录追记。
