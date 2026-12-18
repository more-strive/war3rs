# STORM-HOSTSWEEP-EV 任务记录（2026-12-18）

storm 线取证窗（无台账·tr-storm 前沿行沿留⑥记刀）·ZCode 派工体系窗·GLM-5.3-Flash·调度基点 HEAD=8809fff7（班中前移至 b9db7b9b）。

## 目标

tr-storm 前沿行沿留⑥（STORM-590-EV3 沿留）「宿主表其余 299 站无缝复核〔按需〕」＝E-0221 未决 11 收口：Game.dll Ordinal_590 调用面 301 站宿主表的无缝打包批量复核（cc 回扫＋序言锚回溯双通道＋extent 区间包含＋解码可达验证；零桥教训档全条适用）。纯取证零码。

## 对账与身份

- 开工 fetch 后 HEAD=origin/main=8809fff7（与调度基点一致）；收班前重 fetch＝班中前移至 b9db7b9b（他域四笔：CMDBAR-GATE3-EV 1908c8ea／RENDER-TXTNORM-EV 17d6e192／MENU-BTNKEY-EV 7fed655a／AUDIO-OPENCHAIN-EV 80af2c4d／RENDER-TXTNORM2-EV eb5a818c／e0300 尾勘正 e1a6a141／MOUSE-SELECT-W b9db7b9b——与本窗圈定档零交集；blob 全部改从现顶 HEAD 真身构造＋显式 --base）。
- 他窗在途 M 件（menu/glue 线七件＋EVIDENCE.md/e0246/tr-glue 等）＝零触碰零卷入。
- 基准哈希：Game.dll e04d1716…0c3a（探针 S0 核符）。
- tr-storm 前沿行现读：无在做刀；沿留⑥按需项本刀兑现；沿留③④（Storm 侧语义切桥／运行期他机）不自取；e0302 域窗件不自取（extent 候选只随本刀裁决归档，e0302 原文零触碰）。

## 证据 ID 与依赖

- 查库先行命中（引用不重证）：E-0221 增补①–⑤节（EV3 ②三通道谱/D5 宿主表钉/D6 双笔/D7 站段分离＋EV 增补①–⑤＝SHWRAPPER 全形 0x6f1f8470/站 0x6f1f8485/CARRIER_ONLY 四站）＋事实④⑤＋E-0279 ㉑①㉒①㉔①（0x6f76a410/0x6f769790/0x6f7632e7 缺省支带/0x6f177160/0x6f179410/0x6f332c00）＋e0302 事实 93/R141/R150＋e0328 L410＋E-0134 §⑤＋E-0096＋E-0168＋e0325 R379③＋E-0058。
- 零 REA job（零桥 capstone PE 直读）；零 War3.exe 启动/attach；零运行期探针；零视觉判读；零 unicorn/执行台；零 crates。

## 实现范围（纯取证零码）

1. **EV3 基线复现双钉**：站谱 sha256 19ec8cbf…（301 站）＋历史宿主表 sha256 5af03810…（283 宿主·含 D6 双笔覆盖）逐字节复现零漂移；全 .text 分瓦普查（瓦界 101,025／瓦起 101,026／直接分支 254,750／唯一跳目标 171,823／call 目标 28,610／desync 瓦 148）。
2. **逐站顺序链走查引擎（本刀新钉）**：终结符（ret/直接 jmp）后续 P 依次过 call 目标→跨界分支源→同体分支源（＝早退块越块续体不切分·体延展〔零桥教训 136/158〕）→形态审（prolog/tpl 族切分；epilog-pop/jmp 越跳死字节）＋call 目标位流中切分＋跳表数据区重同步（ring0/系统指令伪流标记→向前重同步至 call/跳瞄准入口）；extent 区间包含 301/301；切分点 desync 邻近 0。
3. **EV3「无缝正名两笔」撤回勘正**（勘正连原宿主正名〔零桥教训 105〕）：站 0x6f12b6bf 真宿主 0x6f12b6a0（体内 jne@0x6f12b6ae 慢径标签＋call 0x6f12d061/jmp 0x6f12b734 双入口＝e0302 事实 93 既档名回正；未决 12 一并裁决＝无需 extent 拆分）；站 0x6f76335a 真宿主 0x6f762ef0（体内 je@0x6f762f3b/2f4c 缺省支带标签＝E-0279 ㉔①支带语义本名一致）。机理＝「终结符后续」误读无缝体首，缺分支源同体核查一步；EV3 线性可达与字节钉值本身无误。
4. **34 真无缝段站定谳**＝终表 301 站/287 宿主 sha256 ce1e2738…：prolog-55 无缝入口 20＋call 目标入口 15（0x6f6cbb20 call 源 61 最热）＋跳表后无缝入口 0x6f6cbfb0（跳表 6×dword 伪流遮蔽＝新坑族·data-resync）＋JASS 包装站 0x6f1f8485→0x6f1f8470（e0328 L410/EV⑤ 既档名回正）。
5. **跨档勘正两则**：E-0221 事实⑤「FUN_6f07a930 站2/站3」→0x6f07a990（cc 分离第二函数：ret@0x6f07a98d＋cc cc@0x6f07a98e＋55 8b ec 51@0x6f07a990 字节铁证；FUN_6f07a930 序言 56 57 33 f6 非 55 形仅含站1）；通道 B 对合 291/301（零命中 8 站＝非 55 序言带界；失配 2 站＝数据盲·引擎裁决）。
6. 19 处既档站-宿主 join 全对合（勘正后回正三处含上）。

## 未决项（E-0221 增补「未决」接 15/16/17）

15. 全 .text 体级重建（瓦界∪无缝切分∪数据区重同步全域 tiling）＝按需（本刀仅 301 站链；148 desync 瓦 census 未覆盖已登记）。
16. 通道 B 数据区盲修正＝按需（两站引擎兜底）。
17. 35 缝站宿主业务名逐个＝各消费者域档按需。
- 沿留原样：tr-storm ①–⑤＋⑦（War3.exe 24 站宿主业务面／0x6f0516f0 体级／gs 报告路径）不变；E-0221 未决 11/12 就此收口（12＝本刀裁决归档）。

## 验证结果（实际输出）

- 探针 evidence/parsers/probe_storm590_hostsweep.py：**SELF-CHECK ALL PASS（83 checks）**（首跑两轮自检红＝extent 走查越站后续行全 body 死循环式慢〔128KB 切片逐轮拷贝〕改站界停走即绿＋bytes 字面量非 ASCII 语法红一处；全部自身面，机器读数为准）。
- 摘要 evidence/summaries/storm590-hostsweep.txt：22,226 B 纯 LF；--write 双跑＋HSW_CHECK 三跑同哈希 sha256 `4c4fb5651adeb7dff76433a65c9e6ef259010b75bd72bc818cf4844671439d10`。
- 钉值来自探索实跑（.local/storm-hostsweep-ev/ explore1–8 五轮引擎迭代：explore1 普查／explore2 逐站候选／explore3 形态分类＋校准站翻案〔0x6f76a423＝jne 慢径标签实证〕／explore4 标签感知引擎／explore5 终版机读报告／explore6 call 源＋锚资格／explore7 数据区重同步 diff＝2 站改判／explore8 全局锚＋校准 19）。
- cargo 面：纯取证零 crates（cargo 门不适用）；evidence_index_format 不适用（EVIDENCE.md/TRACKS.md 索引 token 零触碰）。
- 全量未跑（多窗口令）。

## 账目

- evidence/parsers/probe_storm590_hostsweep.py＋evidence/summaries/storm590-hostsweep.txt（两新件）
- docs/evidence/e0221.md（增补⑥节·BLOBFILE 自落位前一刻 HEAD blob 纯 LF 尾追加·显式 --base）
- docs/tracks/tr-storm.md（前沿行 1:1 锚替换·blob 纯 LF·显式 --base）
- 本任务记录（新件）
- EVIDENCE.md／TRACKS.md／各台账／tr-render/tr-battle/tr-glue/tr-audio/e0300/e0279/e0246／crates＝零触碰
- 工作件留 .local/storm-hostsweep-ev/（blob 构造＋探索脚本）不入仓
