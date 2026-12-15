# 任务记录：BATTLE-TAIL2-EV（battle 台账 R403·2026-12-16）

## 目标
消费 battle 台账 R402（CALLEEBATCH-EV）沿留移交（R403 起）第①件＝populate 体语义：FUN_6f6a74c0/FUN_6f6a6f50 两体全形与业务名＋0x6f713b20 深层体＋FUN_6f6bc900 构造体＋FUN_6f17a710 句柄解析体；容量允许时顺带第②件 'orp^' 域业务语义＋[0x6fb59478] 值域。纯取证零码、零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。任务书笔误「FUN_6f617a710」＝台账真身 FUN_6f17a710 现读为准。

## 证据 ID 与依赖
- 主档：E-0213（docs/evidence/e0213.md 增补三·本窗新段）；沿 R401/R402（CALLEEBATCH-EV）链语境。
- 命中即引（零重取）：e0332 §②（FUN_6f6a6f50 64 项全表）、e0278（FUN_6f17a710 P 复钉 31 条＋Ipse 十六支 G 表）、e0264:41/168/581、e0229:528、e0249:76、e0268:112、e0250:328、e0279:158、R398（FUN_6f6bc900 全形）、R391（FUN_6f771125）、E-0017:36、E-0053/E-0094、E0281-REG-EV（cookie 槽 DAT_6fb6a774）。
- 前身窗 BATTLE-TAIL-EV（sess_3ad03c51·判死）查库结论作输入，逐项 grep 独立复证后采信；其留盘 ctarget-tail-ev3 三件已由 R401 消化，零新消化。

## 资源/REA 依赖
- 零桥通道：Game.dll（sha256 e04d1716…0c3a）真字节直读＋PE 分区表＋rel32 脚本算靶；REA 桥 --status＝驱动未运行（Ghidra 冷），零 job 投递。
- 基准哈希双符：War3.exe 487622df…5e0f2／Game.dll e04d1716…0c3a。

## 实现范围（定谳面）
1. populate 家族三体全转录收口：三槽 ×三填充体 ×三取用器；注册形四 token 任意序；FUN_6f6a6f50 64 项与 e0332 §② 全表三元组全等零差；FUN_6f6a74c0 27 项挂接点/变体词表全转录（id=词去 bone_ 前缀前 4 字符 BE 打包）；FUN_6f6a73e0 10 项 bone_ 骨骼变体表（顺带族闭合）。
2. 0x6f713b20 深层体站级全形（249B ret 0xc）：Storm 串两跳（Storm.dll!Ordinal_501/503）拼 'ReplaceableTextures\Shadows\'+名→[ebx+0x29c] 容器 FUN_6f732d80 查→miss 臂 Ordinal_590 thunk＋FUN_6f72c070 缓存插＋stpl.h 断言宏对＋FUN_6f72f200 记录装载→尾贴印 FUN_6f713920（唯一 caller join）＋cookie check FUN_6f771125；call 普查恰 10 站靶集全符＝R402 效果施加链终端闭。
3. FUN_6f17a710 join：种子/LUT 四钉字节复核＋FUN_6f6a67a0 hash 站 0x6f6a67ac 算靶；「句柄解析」读法精化候选＝HASHKEY_4CC 哈希核（登记不翻原文）。
4. FUN_6f6bc900 join（R398 全形引用＋head 复钉）；②顺带：[0x6fb59478]=0x7f7fffff FLT_MAX 常量槽＋'orp^' 域＝Ipse 十六支 kind 前缀族 join。

## 未决项（沿留移交 R404 起）
①FUN_6f271290/FUN_6f275d90 体级（R402 沿留③·任务书明令本刀不取）②[0x6fbed120]/[0x6fbed128] 表归属域与运行期写方（前窗查库候选 e0279 ev29 未复核·接棒自证）③R398 沿留⑦照录④0x6f713b20 中段值语义余件（[edi+0x14]↔buf 址比较站/FUN_6f72f200 业务名）⑤populate 三词表消费域＝AnimLookups/动画名解析域写码窗按需。

## 验证结果（实际输出）
- 探针 evidence/parsers/probe_battle_tail2_ev.py：**PASS=79 FAIL=0**；`--write` 双跑同哈希 `918167b56577d722082b22624051978977ac4e2ab574bd5bcf5b3016f72dc14f`；`--check` summary sha256 = `918167b5…dc14f`（same）；摘要 evidence/summaries/battle-tail2-ev-20261216.txt。
- 自检红一轮 1 笔（自身钉值站址 off-by-2：0x6f713b45→真身 0x6f713b43），逐笔真字节修正后全绿。
- 纯取证零 crates＝cargo 门不适用；全量未跑〔多窗口令〕；evidence_index_format 未跑＝EVIDENCE.md/TRACKS.md 索引 token 零触碰。

## 账目
docs/evidence/e0213.md（增补三·BLOBFILE 自 HEAD blob 纯 LF 尾追加·显式 --base）＋.zcode/plans/battle-parity-ledger.md（R403 节·BLOBFILE 同口径）＋docs/tracks/tr-battle.md（前沿行 R403 插入·BLOBFILE 同口径）＋evidence/parsers/probe_battle_tail2_ev.py＋evidence/summaries/battle-tail2-ev-20261216.txt（两新件）＋本任务记录（新件 LF）。工作件留 .local/battle-tail2-ev/ 不入仓；他窗在途件（盘面 M 与未跟踪件）零触碰零代修零卷入。

## 追记：R404 自任接续核转刀（2026-12-16 同窗）
- 目标＝R403 沿留②（[0x6fbed120]/[0x6fbed128] 表归属域与运行期写方）查库核销＝纯引用核转（零新取证零探针零字节断言）。
- 核销内容＝e0279 ev29 增补（L966/979/980/1006）在档全闭：replaceable 注册域完整模块带（34 站全读形＋33 掩码读形·零直写站·双通道互证）＋写侧经管理对象 0x6fbed104 基址间接（CRT 初始化器 FUN_6f94c130·vtable 0x6fa50184·ctor FUN_6f6a4a50(1)·GetOrAdd 核 FUN_6f6a4ce0·callers {FUN_6f6a2380,6f6a57b0}）＋插入体候选 FUN_6f6a2380（哈希服务插入 L1006）＝前窗死窗查库候选独立复核成立。
- 账目＝台账 R404 节＋tr-battle 前沿行 R404（BLOBFILE 自落位前一刻 HEAD blob 纯 LF·显式 --base）＋本追记＝零探针/摘要（纯引用核转·探针面不适用）。
- 验证＝零新字节断言＝无探针面；班中他窗连落 c308ba59/4ba7de47（audio 线·零交集）＝blob 基点取落位前一刻 HEAD 现读；全量未跑〔多窗口令〕。
- 沿留移交（R405 起）＝①FUN_6f271290/6f275d90 体级②R398 沿留⑦照录③0x6f713b20 中段值语义余件④populate 三词表消费域＝写码窗按需⑤FUN_6f6a2380 体级＝e0279 域窗按需。

