# RENDER-SKIRT18-EV 任务记录（render worldrender 台账 R174·2026-12-18）

## 目标
R173 沿留②「大件族拆段另批」消费：主刀＝FUN_6f730a70（>0x800 大体）拆前段（只取前段/结构面·深夜拆小批）；次面＝FUN_6f740500 后段微环（R171 沿留·0x6f74074a 之后写回/行推进）。纯取证零码，零 REA job（桥冷走零桥 capstone PE 直读）。

## 证据 ID / 资源依赖
- 既有引用（不重证）：e0300.md 增补二十三 D（FUN_6f730a70 只钉尾段互补面）、增补二十五 B3/增补二十七 A2+E（读和段 0x6f730c4b..5d 既钉＋正名帧元素量统计体）、增补三十六（R170 FUN_6f740500 前段）、增补三十七（R171 后段核心）、增补三十九（R173 FUN_6f73fe30 写回段）；e0300-geoset-cliff 既档（FUN_6f7432c0 45B/FUN_6f7312e0 70B/0x6fa58f38）；e0268/e0298（FUN_6f725f80）；w44e-matrix-probe（FUN_6f743c30）；e0279/e0281（FUN_6f179f20 日志体）；e0020/e0099/e0217（FUN_6f771125 cookie check）；增补九 string 表（'termem'/'termemd'/'termemf'→FUN_6f70a640/660/690）与 w44g probe 写方普查（[0x6fbede64] 地形单例线索）。
- 新钉（本刀零桥 capstone＋PE 直读，探针 evidence/parsers/probe_render_skirt18_ev.py）：FUN_6f730a70 extent 2145B·549 条·唯一 ret 4 @0x6f7312ce·尾 15 cc→FUN_6f7312e0 序言；caller E8 恰 3＝三包装体 FUN_6f70a640/660/690（23B/35B/35B·门 [0x6fbede64]→push {0,1,2}→call→mov eax,1/ret·非标准无序言形·B/C 尾日志 0x6fa58f38/0x6fa58f68→FUN_6f179f20）；前段条目计量环（[esi+0xe0]×28B／stride 0x94 外环五路求和／0x7c 累计／stride 0x24 内环 FUN_6f748350／stride 0x50 子表 FUN_6f743f10／新钉 callee FUN_6f748350·FUN_6f7433f0·FUN_6f743f10）；FUN_6f740500 微环（五列采样环回边 cmp ebx,5→五列槽写回→输出行基址组 [vc+0x258/0x25c/0x270]→4×8 texel 插值写回环→四行外环→旗位 3 清 @0x6f740a4f and 0xf7→对象表推进 jb 0x6f740541→尾 cookie check）。
- 资源：testdata\WarcraftIIIFrozenThrone\Game.dll（sha256 e04d1716…0c3a·探针 S0 门核符）。

## 对账与号位
- 前身窗 sess_8fda730c（RENDER-SKIRT 世系 R155–R173）开工现读＝idle 且 R173 已落库（04cf9ddd＝dispatch 基点）＝收班态、非死窗未落库形态，零撞车。
- fetch 后 HEAD=origin/main=04cf9ddd（零前移）＝台账真身末节现读 R173＝取号 R174 零撞号。
- 班中基点前移 a508aca8＝DOTA-CINEGATE-EV14（battle 线 e0328·避雷清单①并行窗）＝与本窗面零交集；三共享档 blob 自新 HEAD 重构造。
- CAS-FAIL 一次实录：首次提交（--base a508aca8）被拒＝HEAD 再前移 4ad6332e＝DOTA-CINEGATE-EV15（仍 battle 线 e0328·台账末节现读仍 R173＝零撞号）＝按配方重 fetch＋新 HEAD 重构造 blob（三件增量逐字节同值＋6099/+4253/+2258＝battle 窗不触本窗三档实证）＋--base 4ad6332e 重试＝c580bb69 落库成功；提交消息内「显式 --base a508aca8」系首次尝试口径，实际终基＝4ad6332e（本条为准）。
- SKIP-WORKTREE-SYNC 两件实录：ledger/tr-render 工作树判「偏离基点」＝逐件核验（CR 剥除==旧基 4ad6332e blob 逐字节等）＝纯陈旧基伪影（无第三方改动）＝手工按检出形（CRLF 沾湿）回写归位；e0300 工作树自动归位（wt==HEAD blob 逐字节）。班中另窗新在途件（e0333.md M＋probe_frame_scroll2_ev.py/frame-scroll2-ev.txt 两新件＝FRAME-SCROLL2-EV 战线窗）零触碰。
- 盘面他窗在途件（audio/battle/menu/glue 台账与 e02xx/e0331 M 件、cmdbar-applier 三新件、未跟踪件 main）零触碰零代修零卷入。

## 实现范围
- FUN_6f730a70 前段静态面〔0x6f730a70,0x6f730c4b）＋extent 定谳＋caller 三包装体；FUN_6f740500 后段微环〔0x6f74074a,0x6f740a77）＝own-body 全形静态面齐（前段 R170＋后段核心 R171＋微环本刀）。
- 登记：e0300.md 增补四十节（CRLF 尾追加）＋台账 R174 节＋tr-render.md 前沿行 R174 置顶（R173 降前序）＋探针/摘要两新件＋本任务记录。
- crates/ 零触碰；EVIDENCE.md/TRACKS.md 索引 token 零触碰。

## 未决项（沿留移交·第 175 轮起）
- ①FUN_6f730a70 中体段〔0x6f730c5d,0x6f7312d1）＝[esi+0x20]/[esi+0x30] 系数混合＋尾段 0x6fa58dxx 日志串族（mov edx 站族 8+ 站）＝沿留另批。
- ②FUN_6f730a70 caller 三包装体 own-body 深挖＝按需（体级已钉）。
- ③FUN_6f0e3830 own-body＝增补九 I1 待桥 43 体在列维持（桥热另窗）。
- ④增补九 I 清单其余项原样。

## 验证结果（只认实际输出）
- 探针 `python -I evidence/parsers/probe_render_skirt18_ev.py`：**TOTAL 6 PASS 6 FAIL 0**（S0＋D1 extent＋D2 前段＋D3 caller＋D4 微环＋D5 既钉复验）；首跑零红，钉值零修正。
- --write 双跑＋--check 复跑同哈希：sha256 `95593d418ddd3af390fc981779563ef2bb13614a1d0c7c6a9a499cc124fd3cc8`（摘要 3658B 纯 LF）。
- 纯取证零码＝cargo 门不适用；**全量未跑（多窗口令）**。

---

# 续棒节：RENDER-SKIRT19-EV（台账 R175·2026-12-18 深夜续棒令）

## 目标
调度续棒令接续：R174 沿留①＝FUN_6f730a70 中体段〔0x6f730c5d,0x6f7312d1）＝[esi+0x20]/[esi+0x30] 系数混合＋尾段日志串族。前段已闭·中体自然续接·一批可完则完。

## 证据 ID / 资源依赖
- 既有引用：增补二十七 E（读和段衔接）、R174 增补四十（前段/extent/caller 既钉）、w44e-matrix-probe raw（中体段指令转写＝既档 raw join 互证·0x6f730e4f CPU 门/0x6f730f2a+0x6f73104c pmulld 站/0x6fa595b0 u32=3）、geoset-cliff（FUN_6f7436d0 165B resolve·0x6fbee5b8）、e0134 域（FUN_6f7436d0 邻接）。
- 新钉：系数混合（[esi+0x20]×80＋([esi+0x30]×3+[esi+0x10])×8→[ebp-0x54]）；SIMD 环 A（stride 0x20·pslld ×4 加权）；[esi+0x7b8]×4；SIMD 环 B（stride 0xa0·CPU 门 [0x6fbee5b8]≥2·pmulld [0x6fa595b0]）；块尾 FUN_6f748310（新钉 callee·站级）；返回值定谳 eax=esi＝总计量；报表段＝mode 门＋FUN_6f702560（新钉 callee·站级）头尾四站＋FUN_6f7436d0 18 指标站格式串↔栈局部全表（0x6fa58c70..dfc·'TerrainMemory.txt' 0x6fa588a8）＝**正名精化＝TerrainMemory.txt 地形内存用量报表体**＋前段五路求和↔报表行名对合（R174 面语义闭合）。
- 资源：同上 Game.dll（S0 门核符）。

## 号位与对账
- fetch 后 HEAD=origin/main=46dd9c95（零前移）＝台账真身末节现读 R174＝取号 R175 零撞号；查库中体段分析面零在档＝空洞成立。

## 实现范围
- FUN_6f730a70 中体段全形（A 节三大块＋B 节报表段）＝own-body 全形静态面齐（前段 R174＋读和段增补二十七 E＋中体本刀）。
- 登记：e0300.md 增补四十一节＋台账 R175 节＋tr-render.md 前沿行 R175 置顶（R174 降前序）＋探针/摘要两新件＋本记录追节。crates/ 零触碰。

## 未决项（沿留移交·第 176 轮起）
- ①FUN_6f748310/FUN_6f702560 own-body＝新钉 callee 按需（站级已钉·报表 I/O 通道）②三包装体 own-body 深挖＝按需 ③FUN_6f0e3830＝增补九 I1 待桥维持 ④增补九 I 其余项原样。

## 验证结果（只认实际输出）
- 探针 `python -I evidence/parsers/probe_render_skirt19_ev.py`：**TOTAL 8 PASS 8 FAIL 0**（S0＋D1..D6＋D7 既钉复验）。
- --write 双跑＋--check 复跑同哈希：sha256 `ab9c508d1147e6ee4ca96729f8e04963a1e1c0d36e22c1817dfffc91e8ebb7df`（摘要 4013B 纯 LF）。
- 自检红一轮两笔全自身面（D2 站 0x6f730d01 钉值张冠李戴＝真身 movd xmm3,[edi+eax-0xec]；D6 push esi 站址推算错＝改逐站显式含终站双 esi）＝机器读数为准钉值修正。
- 纯取证零码＝cargo 门不适用；**全量未跑（多窗口令）**。
