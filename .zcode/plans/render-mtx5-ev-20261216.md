# RENDER-MTX5-EV 任务记录（2026-12-16）

## 目标
worldrender 台账第 126 轮（RENDER-MTX4-EV）沿留现读顺延：①f0 降级 vt 0x6f964634 类型身份（TManaged 内部基 COL/CHD 判读·静态可闭第一未闭件）＋顺延④FUN_6f783f00 业务语境与 0x6f788210/0x6f788270 遍历体 caller 面。纯取证零码（e0302 域件），零 REA job（桥态未核·全程零桥 capstone＋PE 直读）。

## 证据 ID 与依赖
- 消费：E-0302（本窗增补·事实 53–55）；承继第 123 轮事实㊺–㊼、第 126 轮事实㊽–㊿＋事实 51–52。
- 查库命中即引：e0231 RTTI 普查 L2177（`.?AVCBaseManaged@@ vft=0x6f964634`＝①件身份锚）·L1558（`.?AV?$TManaged@M@@ vft=0x6f964644`）；e0313:451 记录九槽 vt 表；e0313d:117 vt 0x6f964644 槽表。
- 资源：testdata/WarcraftIIIFrozenThrone/Game.dll sha256 e04d1716…0c3a（探针 S0 断言）。
- REA：零 job（查库命中零空洞；零桥通道足够）。

## 实现范围
- 探针 evidence/parsers/probe_render_mtx5_ev.py（新件）：S0 sha 门＋S1 CBaseManaged 主件＋S2 族层级谱＋S3 降级站族＋S4 caller 面。
- 摘要 evidence/summaries/render-mtx5-ev.txt（纯 LF·双跑同哈希）。
- docs/evidence/e0302.md 增补节（事实 53–55）＋.zcode/plans/worldrender-parity-ledger.md R128 节＋docs/tracks/tr-render.md 前沿行（第 128 轮置顶·第 127 轮降前序）。
- crates/ 零触碰；EVIDENCE.md/TRACKS.md 索引 token 零触碰；他窗在途件零触碰。

## 未决项（沿留移交·第 129 轮起）
①f1/f2 cbfn 运行期实参值谱与 uber 侧 f1/f2/f3 虚调站面（运行期/谱·按需他机）②+0xc0/+0x108 SetIfChanged 运行期触发面＝他机③FUN_6f785be0 业务名与 0x6f774a1e/0x6f774bd1 宿主体名（0x6f77 宿主域·按需）④CDataMgr/CSprite/TAllocatedHandleObjectLeaf 容器支体级面（按需·容器域窗）⑤相机/附件带基址他读者通道（记录可达性旁路·按需）。

## 验证结果（实际输出）
- `python -I evidence/parsers/probe_render_mtx5_ev.py --write` ×2 → **PASS 79/79**·summary sha256 `16d48f782a41ec8cf117805a9dfe55b9c745982b50a3ec411d3cc72043910784`（双跑同哈希）
- `python -I evidence/parsers/probe_render_mtx5_ev.py --check` → **PASS 80/80**（含 summary_hash 检）同哈希
- 自检红两轮 5 笔全自身脚本缺陷（bca_chain pSub 错位取值→u32 垃圾值 SystemExit／f0 head 多字节串误当单指令×2／克隆工厂 extent 把 int3 垫数入 65 条〔R126 原文 64 条正确〕／0x6f181d34 期望 push edi 笔误实为 mov esi,ecx）逐笔真字节修正＝「自检红先核自己钉值」先例续证。
- 全量未跑（多窗口令）；纯取证零码无 cargo 面。

## 对账与行尾
- 开工 fetch：HEAD=b6ebc27d=origin/main（与调度基点同点）。台账真身（HEAD blob）末节现读第 126 轮节（内容含第 127 轮 RENDER-TAIL4-EV 第三刀·标题行未独立成节）沿留移交「第 128 轮起」＝取号 R128 零撞号。
- 前身 RENDER-MTX4-EV（sess_098cbb8b）ListSessions+ReadSession 核现态：idle·已收班（R126=35ae86bb 在库）无复活撞车；其留盘工作件 .local/render-mtx4-ev/ 按留盘件消化（本窗只复用 recon 配方）。
- 班中他窗先落 BATTLE-R419-EV R419/PREFS-ROWFRAME-EV R437 两笔（battle/menu 台账）与本窗四文件面零交集。
- 行尾：三共享档 HEAD blob 纯 LF·增量零 CR（BLOBFILE 自落位前一刻 HEAD blob 构造·显式 --base·提交前重 fetch）。
