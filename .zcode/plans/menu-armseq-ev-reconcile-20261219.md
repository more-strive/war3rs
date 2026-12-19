# MENU-ARMSEQ-EV 对账收班记录（复活窗侧·零可做裁定·2026-12-19）

窗口：war3rs 仓库（D:\code\GameCode\war3rs，main）menu（glue 域）线取证窗，ZCode 派工体系窗，模型 GLM-5.3-Flash。任务书基点 HEAD=ef24b569a（R493 后）。**性质＝「范围已被并行窗消费」对账收班笔**（CARRY17 收班笔 7b37d0834 先例形）——本窗零仓库行为产出，唯一新增＝本记录。

## 1 世系与本窗形态

- 本窗会话即任务书所指 MENU-ARMSEQ-EV 世系第一窗（派工时台账末节 R493、e0246 末批 aa）。班中被环境卸出后，调度先后派 MENU-ARMSEQ2-EV（收编本窗留盘件续做）与 **MENU-ARMSEQ3-EV**（世系第三窗·两代死窗留盘件收编落库），后者已落库：
  - **R494（375dbe6e2 前刀 5bee52f933）＝e0246 增补·批 ab**：本窗任务面主全量——②A 段（FUN_6f351690 真体 215 条逐句＋SEH 面）＋①首批 24 臂宿主 496 条三方互证＋余力⑤直接 callee own-body 35 体 1178 条＋余力④id0 ret 站址补钉（ret 4@0x6f3518f6 idx 177）＋语义站钉 571 枚＋id28 P3／第二入口／体界三通道。留盘两件（probe_e246ab_armseq_ev.py 170035B／e246ab-armseq.txt PASS=744）收编续用，本窗原任务记录骨架被其新记录全量吸收＝删退。
  - **R495（375dbe6e2）＝e0246 增补·批 ac**：R494 沿留①主面＋⑤闭合＝臂宿主余批 6 体（id {1,2,6,13,15,25}）415 条三方互证＋X 面七体 859 条 SEQ 转录＋P3 两 callee（SetLeaderboard/SetMultiboard）213 条新钉＋15 主体界三通道。
- 本窗会话在班中复活续做（上下文接续），**不知道基点已前移**，按原任务面重建了生成器→探针流水线（.local/menu-armseq-ev/·探针 460/460 PASS 自洽），并将产出写到已落库同件名 `evidence/parsers/probe_e246ab_armseq_ev.py`——**覆盖了他窗已落库探针的工作树副本**。定谳后即 `git checkout --` 复原（diff 空＝零仓库损伤；本窗自产探针/生成器全留 .local 不入仓）。

## 2 逐项对账（任务书四面对照 R494/R495）

| 任务书面 | 落账处 | 裁定 |
|---|---|---|
| ②A 段 CGameState 查询族与 SEH 面（FUN_6f351690 真体 215 条） | 批 ab 事实①（逐句＋SEH thunk GS 双复核形＋FuncInfo 0x6faf5ec0 空 unwind 帧＋MSVCR120!__CxxFrameHandler3 join＋GS 副本偏移 ebp−0x218/ebp−0x10 帧算术） | 引用即闭 |
| ①主面·首批臂宿主 own-body 24 体 496 条 | 批 ab 事实③（三方互证 Game.dll↔批 w B_NN↔hosts.rs） | 引用即闭 |
| 余力⑤直接 callee own-body 族 | 批 ab 事实②（35 体 1178 条·32 体新钉＋3 体引用即闭） | 引用即闭 |
| 余力④id0 宿主 ret 站址钉 | 批 ab 事实①（ret 4@0x6f3518f6·R493 沿留④前半补钉） | 引用即闭 |
| ①余批 6 体 415 条（本窗探针沿留第二批） | 批 ac 事实① | 引用即闭 |
| 四臂分发实参（cmd_observer 沿留 1） | 批 ab 行为面新钉四族第一族（id3/id4/id5/id12 前五 push 逆推 param_1..5） | 引用即闭 |

**余下沿留全归域窗/他机/按需**（R495 沿留 R496 起①–⑦＋R494 沿留②③④⑥承原样）＝零可做余项，本窗不自取（落库即补位制·不自任接续）。

## 3 独立复算互证（本窗复活后再生成流水线读数 ↔ 批 ab/ac 在档钉·Game.dll sha256 e04d1716…0c3a 同源字节级）

本窗 .local 再生成探针（evidence/parsers 件名的覆盖副本已复原，读数以 .local/menu-armseq-ev/ 留存件为凭）460/460 PASS，其与在档批 ab/ac 共享面逐项全等（交接量级零勘正）：

- F690 真体 [0x6f351690,0x6f351974) 215 条·sha256 a87be4df48ddffc5…71b3e7·唯一 ret 4@0x6f3518f6·尾垫 12cc ＝ 批 ab ①恒等。
- SEH：thunk [0x6f8da1fb,0x6f8da223) 10 条·cookie 双 call {0x6f8da20a/0x6f8da214}·FuncInfo 头 8 dword（magic 19930522/maxState=1/nTry=0/nIP=0/unwind[0]=-1）·IAT 0x6f94e480＝MSVCR120!__CxxFrameHandler3·GS 副本推入 [ebp−0x218]＝[edx−0x20c]、存入 [ebp−0x10]＝[edx−4] ＝ 批 ab ①恒等。
- 斜杠分派 0x6f354700 [0x6f354700,0x6f3549a2) 0x2A2/202·ret×7 站·真尾后 2B mov edi,edi 热补丁垫·命令名表 0x6f98b480 8 项全值·跳表 0x6f3549a4 8 靶·表后 12cc→0x6f3549d0 ＝ 批 ab ②恒等。
- 首批 24 体 SEQ/sha/尾垫三恒等（↔批 w B_NN↔hosts.rs ARMS）＋911 分割（496+415） ＝ 批 ab ③＋批 ac ①恒等。
- 四臂实参 param_1..5 逆推四组 ＝ 批 ab 行为面恒等。

本窗再生成独有的**附加读数**（同源字节可重导·不新增账目面·供按需域窗沿用，录此备考古）：
- id7 min 块 10 条位级 oracle＝256 值全执行对拍等于 min(b,2)（`xor cl/cl; mov al,[evt+0x18]; cmp; sbb; and; cmp; movzx; cmovb` 链）。
- 模式键七体 {21,22,23,24,27,31,32} 公共头归一恒等两族：五体 17 条（jcc 靶→@gate·merge=体起+0x2f）＋双体门前置头 13 条（[+0x1ac] 门在前·merge=体起+0x35）。
- 孪生对 0x6f34e6c0/0x6f34e720（30 条归一恒等）rawdiff 恰 7 站＝3 槽偏移站＋4 jcc 靶站（站址位移伪差类）。
- id16/id18 [+0x248] 站序五枚 {读 0x6f353283/清 0x6f353292/读 0x6f3532c3/清 0x6f3532d2/写柄 0x6f3532f0}。

## 4 未决项／移交

- 无本窗未决。R495 沿留（R496 起）①六臂语义名族（11 待钉靶 own-body 按需）②间接 call 槽语义③A25 六面板位形域④P3 二级 call 靶 own-body⑤X 七体逐句语义转录⑥特支/域臂四体语义站钉⑦运行期归他机——全按需域窗，本窗不自取。

## 5 资源/证据依赖

- Game.dll sha256 e04d1716…0c3a（零桥 capstone＋PE 直读·动前与复活后各实跑一致）。
- 证据：E-0246（批 v/w/x/y/z/aa/ab/ac）＋E-0231/E-0213/E-0328/E-0263/E-0278/E-0313/E-0333/E-0335/E-0340 等 join（见批 ab/ac 节）。
- 零 REA job；零 War3.exe 启动/attach；零运行期探针；零视觉判读；零 unicorn/执行台；零 crates。

## 6 验证结果（如实）

- 复活后再生成探针自检 **460/460 PASS**（.local/menu-armseq-ev/ probe 重发射版·`--write` 被摘要守卫正确拒写＝在档摘要属他窗成品；本窗零 evidence/ 落盘）。四跑自检红（帧算术符号/孪生 jcc 归一/S10 字段笔误等）全生成器侧自抄错，机读期望值零改动。
- 全量未跑（多窗口令）；纯对账收班无 cargo 面。
- 工作树复核：`git status --porcelain` 本窗零残留（他窗在途件 render-sdbhost20 M 两件＋render-sdbhost22 ?? 两件零触碰零卷入）。

## 7 处置

- 本记录＝唯一落库件；不加台账节、不占轮号、不触 e0246/tr-glue/EVIDENCE.md（ee2f87d52／1dae4c206／0e1988bcc／7b37d0834 先例）。
- 世系：MENU-ARMSEQ-EV（本窗·死窗复活）→ MENU-ARMSEQ2-EV → MENU-ARMSEQ3-EV（R494 批 ab＋R495 批 ac 落库收口）。检索锚：本提交哈希或本记录「零可做裁定」节。
