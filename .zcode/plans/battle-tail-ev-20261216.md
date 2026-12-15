# BATTLE-TAIL-EV 任务记录（battle 台账 R406·2026-12-16）

## 目标（原派与实况）
原派任务＝消费 CALLEEBATCH-EV R402 沿留移交（R403 起）①②③④⑤纯取证窗。本窗（sess_3ad03c51）＝接棒窗 BATTLE-TAIL2-EV 开工对账所称「前身窗判死（死于查库期零提交）」之窗＝实际续跑收口；最终落库基 HEAD=77364d7a（班中历经 f65e1d46→af5f684b→aaad8c42→77364d7a 四轮他窗落库·每次 CAS 拒后重读现态）。

## 前窗关系与对账核转
- 任务面 R402 沿留①②③④已被 BATTLE-TAIL2-EV R403（b5164e27·populate 家族三体全转录＋0x6f713b20 站级全形＋核销五件）＋R404（4d06f707·[0x6fbed120]/[0x6fbed128] 核销）**同面消费**＝逐项对合一致：FUN_6f6a74c0 27 项挂点域两窗读法一致（id＝名串前 4 字符 BE 打包同形）；0x6f713b20 extent/call 靶 10 站两窗一致（它 249B ret 0xc·call 普查恰 10＝本窗 80 条·10 靶）；核销五件（FUN_6f17a710/FUN_6f6bc900/FUN_6f275d90/[0x6fb59478]=FLT_MAX/'orp^' 边界）全同面。
- 按「范围已被并行窗消费」先例转对账核转＝本窗 S1/S2/S3/S5 探针钉值零新落库（独立复核钉与 probe_battle_tail2_ev.py 并存归档·AUDIO-ALERT/ALERT2 两探针先例）。
- R404 沿留①「FUN_6f271290/FUN_6f275d90 体级」未被消费＝本窗独有增量落 R406。

## 证据 ID 与资源/REA 依赖
- 消费基面：E-0213（R398–R402 增补＋BATTLE-TAIL2-EV 增补三）。
- 查库命中即引：E-0269:56 job b（FUN_6f275d90 快照体）＋E-0211:1159/E-0250:189；E-0264:41/111/168/320；E-0229:528；E-0169（FUN_6f771125）；E-0211:183（'orp^' 边界）；E-0245:79（FUN_6f3599f0）；E-0250:1690（TD s___AUCUnitListNode＋Ordinal_403）；E-0340④/E-0257 增补七/E-0278（FUN_6f17a710 三档）；E-0279 ev29-a/c/d（[0x6fbed120/128]）；E-0332:43（FUN_6f6a6f50）。
- 零 REA job（桥冷＝零桥 capstone＋PE 直读）；基准哈希双符实跑（War3.exe 487622df…5e0f2／Game.dll e04d1716…0c3a）。

## 实现范围（定谳）
- **增量（R404 沿留① 半边）**＝FUN_6f271290 体级全转录（358 条·extent [0x6f271290,0x6f271700)·thiscall·SEH handler 0x6f8cd008）＝**CSelectionWar3 选集 realize 记录双链走查体**：头段（[0x6fbe4238]+0x28 word＝R401 S6 同站字节级·FUN_6f272380 取记录）→段一 [this+0x1f4] 单链死清（[0x6fbe40a8] 句柄双表 −2 已销门 stride 8·bit31 高路径 +0x2c 表·vt+0x100(slot64) 活门＋FUN_6f635190 门×2 站 0x6f271463/585→不活臂链摘除＋Ordinal_403(TD s___AUCUnitListNode 0x6fb88774,−2,0) 释放 thunk 0x6f1205ce＋FUN_6f274c30＋脏旗）→脏旗断言 FUN_6f358c30("CSelectionWar3.cpp"@0x6f974c2c,0x4ba·业务源串首录)→段二 [this+0x1e4] AGILE 记录匹配走查（'agl' 0x2b61676c 门站 0x6f271670·[esi+0x18]==[edi+0x10] cmove 匹配→FUN_6f2754b0 'lag+' 门宿主 join→FUN_6f3599f0 CGameUI 门 join）→尾段 FUN_6f674250×4 站 0x6f27169d/aa/be/cb＝11 call 靶全表。逐指令转录全文在 evidence/summaries/battle-tail-ev-20261216.txt（564 行）。
- **核销 join（沿留① 另半边）**＝FUN_6f275d90＝e0269:56 job b 快照体在档＝零重取＝R404 沿留① 全闭。
- **顺带 join**＝R405 沿留③ 半边＝0x6f713b20 [edi+0x14]↔&[ebp-0x108] 名址比较站 0x6f713baa 字节钉 8b47143bc1742f。
- **订正笔裁定与撤销（双独立裁定同构互证）**＝班中本窗发现 445b3924 陈旧基静默回滚事故（CT3 窗 445b3924 基点 0a885f83 陈旧＝把台账 CALLEEBATCH R401/R402 节＋BATTLE-TAIL2 R403/R404 节、e0213 三段、tr-battle 四行静默回滚删除）并独立裁定恢复方案（自 4d06f707 blob 恢复＋CT3 节按「先落库保号、后到让号」改号 R405）；准备提交时 CAS 拒＝CT3 窗订正笔 R405（77364d7a）已先落库且内容与本窗裁定**完全同构**（改号 R405＋恢复全部被删节/段/行）＝双独立裁定互证＝本窗订正笔部分撤销零重复执行（其订正笔恢复完整性现读核验过＝台账 R401–R404 四节/e0213 三段/tr-battle 四行全在）。
- crates/ 零触碰；EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰。

## 未决项（沿留移交 R407 起）
①FUN_6f674250×4 站宿主语义＋0x6fbe4f10 全局写方＝选集域按需②FUN_6f64c5a0/6f358af0/6f274ae0/6f274c30 五 callee 体级（选集 realize 域按需）③FUN_6f72f200 业务名④populate 三词表消费域＝AnimLookups/动画名解析域写码窗按需⑤FUN_6f6a2380 体级＝e0279 域窗按需⑥R398 沿留⑦照录原样接转⑦'orp^' 业务语义维持 e0211:183 边界沿留（扩面须运行期他机）。

## 验证结果（实际输出）
- 探针 evidence/parsers/probe_battle_tail_ev.py：`--write` 双跑 68 PASS / 0 FAIL，摘要 564 行纯 LF，双跑同哈希 `930caaa4ccda6e0745a2edcaa427ed104a1321a1f0ab85fa1d591cbf1bda327b`；`--check` 同哈希。
- 自检红一轮 22 笔全自身钉值缺陷（n/hex 配比×2／LUT 值序 vs LE 存储序×16／int3 计数×3／FLT_MAX 位型笔误 0x7f800000→真值 0x7f7fffff×1）逐笔真字节修正＝「自检红先核自己钉值」先例续证。
- 全量未跑（多窗口令）；纯取证零 crates＝cargo 门不适用。

## 账目
docs/evidence/e0213.md（增补 BATTLE-TAIL-EV R406·BLOBFILE 自 77364d7a HEAD blob 纯 LF 尾追加·显式 --base）＋.zcode/plans/battle-parity-ledger.md（R406 节尾追加·同口径）＋docs/tracks/tr-battle.md（前沿行 R406 插入·同口径）＋探针/摘要两新件＋本任务记录新件 LF。工作件留 .local/battle-tail-ev/ 不入仓。
