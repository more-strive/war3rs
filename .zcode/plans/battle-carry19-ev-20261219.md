# 任务记录：BATTLE-CARRY19-EV（battle 台账 R556·纯取证零码·取证窗续棒）

日期：2026-12-19。窗型：轮询调度续棒令（取证窗名额·BATTLE-CARRY18-EV 同会话续棒）。任务面＝R555 沿留②「D2 途 byref 受方读侧」主面＋③「原稿 D8 [obj+0x200] 槽域语义＋D1/D8 bit29 旗语义」。

## 目标与闭合

1. **沿留②（主面）**：D2 FUN_6f47b330（R552 三出参查询体既钉 362B/110 sha 8985830c…71b6 零漂移复钉·SEQ 逐元组对拍）ABI 机读精化＋唯受方读侧。机读定谳：双门（[esi+0x40c] 近零 1e-3f〔0x6fb59398〕／负值）早退 0→[esi+0x3ec/0x3f0] 句柄对→0x6f044150→0x6f1d5720 换算体（本刀 extent/sha 首钉 150B/60 sha 17f161c8…7836·e0213:668 join·E8 恰 24 对合 carry13b ChkL-2）→obj vt+0xb8→0x6f03b720→换算产物对 [esi+0x3f8]/[esi+0x400] 双槽 vt slot0(ptr,1) 挂接→三出参写站 *arg←[esi+0x3fc/0x404/0x40c]（0x6f47b448/453/45e）→ret 0xc。**唯受方＝C1 FUN_6f4782c0**（census E8 恰 1＝0x6f4782f5·R551 SEQ 既档 408B/152 sha 7aa96ef9…0860 零漂移·不重录）：受方读侧逐句（窗表 72 条全元组对拍）＝三栈槽装配 {&[ebp+0xc]/&[ebp+8]/&[ebp-4]}→test eax 返值门→非零支 {D3 0x6f47ae90(&[ebp-0xc])→soft_add 0x6f0529d0(&[ebp-8],&[ebp+0xc],栈顶)＝out_c＋D3 合成→[[esi]+0xb8] 部件→0x6f03e260(部件,&[ebp-8],&[ebp-4],&[ebp+8],1) 订单下发判定包装（CAL1 下路订单臂同原语 join）→je 0x6f4782dd}＝三出参消费形＝out_c 合成参 1／out_a 参 2／out_b 参 3＋常量 1。C1 双宿主 containment 过（0x6f476423∈K1 344B/126 sha 675526fc…0cd4／0x6f480bed∈FUN_6f480a00 624B/194 sha fb1d2f9c…448c＝e0340 L635 逐句既档·均零漂移复钉）；D2/D1/D8 caller 站宿主全归 11 站。
2. **沿留③**：D8 27B/8 sha 1474d3d6…f9e2 零漂移复钉＝旗29 ∧ [ecx+0x200]>0。**全镜像 disp32=0x200 dword 形普查**（字节场 1975→字段级核验真站 448·287 宿主·类 {W 120/R 246/RMW 18/CMP 62/UNRESOLVED 2}）→CUnit 域机械界定（宿主体含 [reg+0x5c] 旗字共现·55 宿主）→切片 71 站 {CMP 43/R 20/W 8}；**FUN_6f270630 链域形状坐实（[+0x200] 头/[+0x204]/[+0x208] inc×3/[+0x20c]·1135B/360 新钉）＝e0213 定谳② CSelectionWar3+0x200 子组链域同构异类 join＝CUnit+0x200 域＝子组链域头（档内零语义名→本刀域定谳）**＝D8 门＝旗29 ∧ 子组链非空。D1 74B/32 sha e87808e6…929d 零漂移复钉＝**bit29（0x20000000）全镜像 imm32 普查**（字节场 141→操作数字段级核验真站 101·类 {GATE 65/SET-OR 28/PUSH-ARG 5/SET-MOV 2/CLEAR 1}·数据侧 {rdata 631/data 73/_RDATA 4/rsrc 3/reloc 89}）＝槽位族 {CUnit+0x5c 43 站（GATE 40＋唯三直写站 0x6f653220/0x6f66c930/0x6f67b1c0）／+0x20 族 21 站（GATE 11＋SET-OR 10）／+0x1b0 3／+0x10 3∈0x6f661060 枚举查询核／寄存器合成族（H1 3 站等）／**e0257j 攻击允许掩码族 join（0x6f691240 组装＋0x6f68aa30 CLEAR＝全镜像唯一清位站瀑布门）**／push-arg 5／异槽散站}＝D1/D8 bit29＝攻击允许掩码族成员位（业务名沿留域窗）。

## 证据 ID 与资源/REA 依赖

- 零 REA job。全部读数＝零桥 capstone 对 Game.dll（sha256 e04d1716…0c3a·探针 P0 断言）PE 直读。
- 既档 join：E-0278 R552 S-D1..D9／R551 S-C1／R550 K1／carry12b K3＝e0340 L635／e0213:668 换算体＋定谳② CSelectionWar3+0x200 子组链域／e0257j·k 攻击允许掩码族／e0278:1666 E3 soft_add／e0313 0x6f03b720／e0250:471 0x6f661060。
- 查库：地址两形全树检索＋阳性对照；R556 未占；件名 carry19 空闲；BATTLE-CINEGATEPOL-W（同台账互列避让·crates/game_hud 域）零触碰。

## 未决项（沿留移交 R557 起）

①CUnit+0x200 子组链域业务名＋FUN_6f270630/0x6f66f310 挂链语义名（选段子组域窗）②bit29 各槽族业务名（旗字域窗）③disp200 UNRESOLVED 2 站＋D2 换算产物挂接调用语义名（按需）④D2 三出参源域 unit+0x3fc/0x404/0x40c 业务名（unit 布局域窗）⑤R555 沿留⑤⑥逐项＋R554 沿留①④＋R553 沿留①⑥⑧承原样。

## 验证结果（实际输出）

- 探针 `evidence/parsers/probe_battle_carry19_ev.py`（sha256 22ed8360dfddf3400d0e6b9e43fe32a2716e3883005669cc5457438525891549·130983B 纯 LF·生成器 build_probe19.py 自 recon_out19/post19/libidx19 JSON 机械产出零手抄）：`--write`×2＋`--check`×2 均 **checks=128 fail=0 SELF-CHECK ALL PASS EXIT=0**，摘要四跑同哈希 **sha256 7ccea5c97fbda959fb603791a3ed3f97d28153ac1b0cad64f24d02d1d7d7035b**（8438B 纯 LF）。
- 首跑自检红 9 笔全检查侧（lea/callee 派生检查误用 after 窗／census 行 int-str 口径／SLICE 钉值发射序）＋生成器占位残留 2 笔，修生成器即绿；读数零改动。
- 开工对账：R556 pickaxe 零命中；班中基点前移六笔（ee2f87d52／375dbe6e2／7b37d0834 CARRY17 收班笔＝其停轮前侦察对本窗 R555 摘要 5/5 字节级互证零勘正／4fe1ff8b5／b18d01548／bd050eb4）均与 battle 四档零交集；sentinel clean。
- **全量未跑〔多窗口令〕**；纯取证零码刀无 cargo 面（零 crates 触碰）。零 War3.exe 启动/attach/运行期探针；零视觉判读；零 REA job；零 unicorn/执行台。

## 账目

docs/evidence/e0278.md（注记节尾追加）＋docs/evidence/e0340.md（增补指针节尾追加）＋台账 R556 节＋docs/tracks/tr-battle.md（前沿 R556 置顶·R555 降次位）＋probe/摘要两新件＋本记录。工作件留 `.local/battle-carry19-ev/` 不入仓。crates/ 零触碰；EVIDENCE.md 零触碰；他窗在途件（CINEGATEPOL-W crates 四件／SDBHOST20 两件幻影 M／ARMSEQ6 两件）零触碰零卷入。
