# 任务记录：MENU-FLAPWALK-EV（menu 台账 R526·纯取证零码·2026-12-20）

## 目标

menu 台账 R523 节沿留移交①兑现：复核段 flap 微路取证——case1（FUN_6f2d58b0）块 D 余三入口
{0x6f2d596a/0x6f2d5985/0x6f2d598e} 的三路逐站指令级 SEQ＋翻转源写方普查（谁在 mid-body 翻转
mode/[+0x1e4]：跨体写方 grep＋宿主归容），为 loadingpump 既有显式输入边界提供「逐站读数显式输入面」
取证基础（落档不落码；可建模面挂 tr-glue 可写刀交独立写码窗）。

## 证据 ID 与依赖

- 消费既档（引用即闭零重证）：
  - E-0271 增补·SEQ-EV2（R522）：case1 全体逐支 SEQ／块 D 四入口／复核段落空零延迟 arm——本窗零漂移复验基面。
  - E-0287 事实⑫：+0x1e4 全写站恰三处（ctor 0x6f2a7b7d／槽55 0x2bd63b/0x2bd664）——本窗字节级 join。
  - E-0319 §U-Q8B-2：[CNetSession+0x2288] tag 全谱（写站三：ctor 0x6f301444/teardown 0x6f30d70a/动态 0x6f30e7ca）——本窗字节级 join＋宿主 extent inside 复验。
  - E-0213 增补#2：FUN_6f30e910 49B/15 全录（TLS 链→POOL/NONE 双门）——本窗零漂移 join。
  - E-0211（TLS 索引器 FUN_6f04efb0／0x6fbb8628）、e0325 R394（vcall 站 0x6f0907c3 call [eax+0xdc]）、
    e0325 fill_band E8 恰 1 站（0x6f2bd92b）、E-0206/R374（TLS face）、R524/R525（getter 0x6f0572e0）。
- 零新 REA job（空洞以零桥 capstone 通道闭合）。
- 目标二进制：Game.dll sha256 e04d1716…0c3a（动前实跑一致）。

## 实现范围（取证面清单）

1. **复核段读格机读**：[esi+0x1e4] 读站恰三 {0x6f2d5919/0x6f2d5963/0x6f2d597e}＋mode 查询站恰三
   {0x6f2d5935/0x6f2d596c/0x6f2d5987}＝六元格站序（read1,q1,read2,q2,read3,q3）→落空零延迟 arm。
2. **三路翻转窗（路径感知）**：②0x6f2d596a je＝窗 {read1→read2}·到达路 callee 恰一 q1（arm 站 0x6f2d5954
   在末 jcc 0x6f2d594a 之后＝出口路）·load 1→0；③0x6f2d5985 je＝窗 {read2→read3}·到达路 callee 恰一 q2·
   load 1→0；④0x6f2d598e jne＝窗 {q2→q3}·到达路 callee 零·mode 0→1。三路全指向块 D push 2。
   可达格＝复核段一入口 {0x6f2d593c je/0x6f2d594a jbe}·复核段二入口 {0x6f2d5973 je / q2≠0∧rem>0 fall}·
   arm 出口 {0x6f2d5954/0x6f2d5996}。
3. **+0x1e4 写方普查（字节级全 .text census）**：成员形站点恰 411（写 141/读 270）；带内写站 14＝
   CLoading 恰三既档字节 join（翻转源定谳＝槽55 对站同体一次执行成对写）；带内余 12 站 10 宿主全他类
   （6 虚表 RTTI 名＋4 非虚表宿主 caller 域 CBattleNetMain/CBattleNetTeamPanel/CScoreScreen/0x6f2e11b0）。
   **勘误候选登记**：e0287「其余 11 站」机读 12 站（字节级通道比在档带扫描多 1 站，归归属窗复核）。
4. **槽55 宿主归容**：宿主＝CLoading vt slot55 方法 0x6f2bd430（1448B/344 条/61 call·COL .?AVCLoading@@
   57 槽机读·全 57 槽方法扫描＝+0x1e4 写站恰 slot55 对站＝唯一写旗虚方法）；直调 E8/E9 双零＋全文件 dword
   引用恰一站＝vt 槽自身 0x6f9837ac＝纯虚表分派；体链 0x6f0516f0→0x6f1bb730→0x6f76e060@0x6f2bd636→清零→
   门式→条件赋值→fill_band 0x6f2eb0a0@0x6f2bd92b。mid-body 翻转仅发生于槽55 重执行（帧重建窗；运行期承原样）。
5. **mode 链**：FUN_6f30e910 49B/15 既档零漂移；翻转源 (a) tag 三站既档字节 join＋(b) TLS[0xd] 会话换绑
   通道（[+0x10]→[+8] 指针域；setter 普查归域窗沿留）；getter 0x6f0572e0＝7B thunk xor ecx,ecx;jmp 0x6f04efb0
   （本窗补体形）。
6. **完成体门序站钉**：FUN_6f2cdba0 59B/17＝拆布防 0x6f2cdba9→装载门 0x6f2cdbae→mode 门 0x6f2cdbb7→
   投递(2) 0x6f2cdbc4→通知 0x6f2cdbcf＝flap 改道后完成体按翻转后现值关门（单投闭合；R523 三分 flap 侧机器闭合）。
7. **可写刀挂刀**：tr-glue「loadingpump pump_case1 复核段 flap 微路显式输入建模」（六元格走查＋翻转改道规则＋
   翻转窗 callee 集＝显式输入边界；消费窗零 REA job）。

## 账目（文件清单）

- docs/evidence/e0271.md（增补·FLAPWALK-EV·纯 CRLF 尾追加·CR 252→263 守恒断言）
- docs/tracks/tr-glue.md（前沿 R526 置顶·动态锚第一条前沿行 1:1 前插·未触区字节恒等断言内置＋可写刀行尾挂刀）
- docs/EVIDENCE.md（E-0271 行 supp 格三段瘦身〔交界（EV5）/CASE1SEQ（R522）/CALLERHOST2（R525）＝承载节头在档
  机械核〕＋尾 token「；FLAPWALK flap 格＋写方谱（R526）」＝格 158→157≤160·段全≤50·CR 守恒·恰一行差）
- evidence/parsers/probe_e0271g_flapwalk_ev.py＋evidence/summaries/e0271g-flapwalk-ev.txt（两新件·PATH=blobfile）
- .zcode/plans/menu-parity-ledger.md（R526 节·BLOBFILE 尾追加）
- 工作件留 .local/flapwalk-ev-r526/（recon1/2/3·facts.json·gen_probe·append_e0271·build_blobs·blobs/·dbg/peek）不入仓
- crates/ 零触碰；本记录为工作树形。

## 验证结果

- 探针 evidence/parsers/probe_e0271g_flapwalk_ev.py **52/52 SELF-CHECK ALL PASS**（S0 身份／S1 读格与分支表／
  S2 三翻转窗＋入口极性／S3 可达格／S4 census 411＋带 14＋三站字节／S5 槽55 宿主六面含 E9 与 dword 通道／
  S6 带内他类 RTTI 归容／S7 mode 链全 SEQ＋thunk＋tag 三站／S8 完成体门序／S9 vtable 归容）。
- --write 双跑＋--check 复跑同哈希：sha256 ca543d963874191b046330fdd5e546c37de46b6fad60e3d0b051fc85c448a97e
  （摘要 2911B 纯 LF）。
- PIN=builder .local/flapwalk-ev-r526/{recon1→facts.json→recon2/recon3→gen_probe} 机械注入零手抄；
  生成期自检红 7 笔全检查侧（json true→True／探针 body 中段 ret 截断改 cells bmax 规则／S5 token 站址靶址混用／
  S5 gate_seq 窗界补双窗并集／flapA 窗地址序改路径感知／模板 \xe9 转义早解释／secs 五元组解包）——机器读数零改动。
- evidence_index_format：受保护 swap 跑法（备份→swap→跑→恢复→sha256 对拍）——读数见下「班中记录」。
- 全量未跑〔多窗口令〕。

## 班中记录

- 开工 fetch HEAD==origin/main==a4d19ba7e；sentinel clean；盘面他窗在途件（e0335 M/sdbhost20 两 M/audio-hitcc M/
  e0335-slot5deep ??/q2sub ??）零触碰零卷入。
- **班中基点前移一笔** {39ee216c7＝RENDER-LOCKTAIL-EV render R254：EVIDENCE.md E-0291 行/tr-render/render 台账/
  e0291.md＝与本面零行为交集·E-0271 行零触碰·menu 台账仍末节 R525 零撞号}＝四共享档 blob 换新基重建
  （EVIDENCE blob 已验 E-0291 行＝新 HEAD 态保留）＋evidence_index_format 新基复跑。
- 「## R526」台账零占用；件名谱 flapwalk/e0271g 零占用；余量面 R524⑤ 经 R525 节现读裁定已被消费（FUN_6f0572e0
  下游域全收口）＝跳过。

## 未决项／沿留移交（R527 起·按需域窗）

1. TLS[0xd] 会话换绑 setter 普查（域窗；E-0206/R374 TLS face 承原样）。
2. 槽55 重执行触发谱（帧重建/屏重建调用链；域窗按需）。
3. 带内他类 4 非虚表宿主 deeper this-provenance＋勘误候选 11→12 归属窗裁定（域窗按需）。
4. 运行期触发时序（他机承原样）。
5. E-0271 未决① P3 网络域（承原样）。
