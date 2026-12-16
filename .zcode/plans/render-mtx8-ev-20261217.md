# RENDER-MTX8-EV 任务记录（2026-12-17 派工·同日落库）

## 目标

worldrender 台账末节（开工现读＝第 133 轮 RENDER-MTX7-EV）顺延＝e0302 域第 133 轮沿留：**①resolve 族八体 {0x6f785c70/0x6f785cb0/0x6f785cf0/0x6f785d30/0x6f785d70/0x6f785de0/0x6f785e20/0x6f785e60} 体级全转录＋各体 caller 站复核＋族内下游**（主件）；**②共享挂载 0x6f775b60 体级**（余量件）。纯取证零码，零 REA job（桥冷＝零桥 capstone 通道）。

## 对账

- fetch 后 HEAD=origin/main=`db66ccc9`（BATTLE-QCLS-EV·battle 域·与本窗文件面零交集）＝调度基点一致。
- 前身 RENDER-MTX7-EV（sess_b1318eaa）ListSessions 核已卸出（R133=6988ca4c 在库·其台账声明落库即收班不自任接续）无复活撞车；`git status --untracked-files=all` 零未跟踪件（其工作件全在 `.local/render-mtx7-ev/` 有意保留，复用其 recon/build_blobs 配方）。
- 任务书避雷面现读：盘面 M/D 件全属 battle/audio/prefs 域与 Codex E-0323/E-0333 在途面，本窗零触碰；本窗文件面（e0302.md／worldrender 台账／tr-render／新探针／新摘要／本记录）与彼零交集。
- 台账末节现读第 133 轮＝本窗取号 **第 134 轮**（e0302 域件）。
- 提交前重 fetch：HEAD=origin/main 已前移 `7c9fd34b`（AUDIO-STUB-EV 续棒·audio 域六件：audio 台账/audio 任务记录/e0281/tr-audio/探针/摘要·与本窗六件零交集·e0302/世界渲染台账/tr-render 三共享档字节未动）＝共享档 blob 自新 HEAD 真身重造、`--base` 实传 `7c9fd34b`。
- 基准哈希开工核：Game.dll `e04d1716…0c3a` MATCH、War3.exe `487622df…e0f2` MATCH；Storm.dll `f8f519cf…63eb`（E-0308 L306 在档同值）。REA 桥：驱动未运行／Ghidra 桥冷／队列 28（未预热、未动队列）。

## 证据 ID

- 消费：e0302 增补节 R131 事实 61/63（步长族/caller 谱）＋R133 事实 64–66（resolve 族域映射九站、共享挂载九站、+0x1c 门）；E-0331 L252/L307（Storm!#501 执行级定性与桩↔IAT 槽）；E-0308 L306（Storm.dll sha 与 #501 体址）；E-0246 L24；e0281 L312/L375（邻桩 #405 IAT）；e0303 L286/L293（数据段＝[CAnimData+0x44]）与 L446（FUN_6f785db0）。
- 查库空洞核：八体地址在 docs/evidence 仅 R133 映射行/沿留行；evidence/raw 仅容器归函元数据（E-0275c `search_bytes "89 ?? ac 00 00 00"` 命中八体 `[esi+0xac]` 写站／E-0303b2 站 0x6f785cf9／E-0299a 站 0x6f785d40）；crates/ 零命中。零新 E-ID 零新 raw。

## 资源/REA 依赖

- testdata\WarcraftIIIFrozenThrone\Game.dll sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（探针 S0 断言）。
- testdata\WarcraftIIIFrozenThrone\Storm.dll sha256 `f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb`（探针 S0 断言·仅读字节核 #501 出口形）。
- 零桥 capstone（`.local/render-mtx8-ev/` recon1–5 侦察／`gen_probe.py`＋`probe_template.py` 钉值生成器）；零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。

## 定谳摘要

- 事实 67：R133「resolve 族」正名＝**域槽追加分配模板八实例**（非查找解析）——`n=[this+cnt]`→计数先增→`slot=[this+base]+n*stride`→空基返 0（计数不回退）→`slot+0xac=n`→`Storm!#501(&slot+0x58,record,0x50)`→返 slot；域表 {count/base/stride}＝ATCH 5c/58/e4·BONE+SEG5460 4c/48/c8·PRE2 6c/68/1a8·PREM 64/60/188·EVTS 84/80/dc·HELP 44/40/c4·LITE 54/50/188·RIBB 74/70/16c；this＝绑定目标≡e0303「数据段」。
- 事实 68：公共下游唯一＝thunk `0x6f120634`＝Storm!Ordinal_501（IAT 0x6f94e680=0x800001f5；Storm.dll 真体 0x1503a6c0 六出口全 ret 0xc）；模板头/尾签名全 .text 各恰 8＝族封闭；caller 谱 E8 九站零漂移、E9/imm32 零；农场区体界与 cc 垫全图；邻接 e0303 域体 FUN_6f785db0 仅钉不展开。
- 事实 69：共享挂载 0x6f775b60 全形（ID 登记→旗映射→+0x1c 门三轨挂载→返 1）；0x6f786040＝ID 登记体（范围门＋重复门＋两条原版报错串）；0x6f775d10＝旗映射体；0x6f786380/340/360＝三轨包装体（→6f780970/6f780770/6f780870，各 244B/96 条仅形钉）。

## 未决项（沿留移交·第 135 轮起）

1. 轨挂载族 24 体体级（全图既档 R133 事实 66）。
2. 0x6f7863a0 全形（既档面 L680）。
3. 0x6f786580/0x6f7860d0 两体（BIND 下游）。
4. 三轨施加目标 0x6f780970/0x6f780770/0x6f780870 体级（各 244B/96 条同构·本刀仅形钉）。
5. 业务名域窗件（偏移谱域窗）：[绑定目标+0x1c] 门／[绑定目标+0x28] ID 表与 [绑定目标+0x2c] 对象数／+0x78|+0x7c 未入族对／record+0x50 reporter 索引与 arg3+8 表／reporter vt+0xc 报错槽／[doc+0x2200] 第十域。
6. 0x6f775c90 出参体级＋0x6f776660 体级（R131 沿留②⑧原样·e0303 勘误候选前置）。
7. 运行期件（R131 沿留③④＝他机顺延）。
8. 按需/域窗件（R131 沿留⑤⑥⑦原样）。

## 实现范围

- `docs/evidence/e0302.md` 增补节（事实 67–69·BLOBFILE 自落位前一刻 HEAD blob 尾追加纯 LF·显式 --base）。
- `.zcode/plans/worldrender-parity-ledger.md` 第 134 轮节（同口径）。
- `docs/tracks/tr-render.md` 前沿行第 134 轮置顶·第 133 轮降前序（1:1 锚替换·同口径）。
- `evidence/parsers/probe_render_mtx8_ev.py`＋`evidence/summaries/render-mtx8-ev.txt` 两新件。
- crates/ 零触碰；EVIDENCE.md/TRACKS.md 索引 token 零触碰；他窗在途件零触碰零代修零卷入。

## 验证结果

- 探针 `evidence/parsers/probe_render_mtx8_ev.py`：`--write` 双跑各 **PASS 256/256**，摘要 sha256 两跑同 `0756280cb758f2af11b395e406b71616f3f5886c94ce8a940246d9f4b4ac4d7c`；`--check` 复跑 **PASS 257/257**（含 summary_hash 检）。
- 自检红一轮 5 笔全自身钉值缺陷（钉值串首尾换行／裸 `ret` 文本比对尾空格／成功 ret 站址 0x6f775bf3 误钉实为 0x6f775bf2／包装体下标 3,8 误取实为 4,7／Storm!#501 出口数 4 误读实为 6＝截窗），逐笔真字节修正后绿＝「自检红先核自己钉值」先例续证；钉值由 `gen_probe.py` 自字节派生不手抄。
- 纯取证零码（cargo 门不适用）；**全量未跑（多窗口令）**；evidence_index_format 未跑（索引 token 零触碰）。
- 三共享档 blob 守恒核（基 `7c9fd34b`）：e0302（235464→246668 B·CR=0）／世界渲染台账（696617→703932 B·CR=0）／tr-render（43124→45852 B·CR=0·L11/L12/L13 锚断言过·前沿行唯一）。
- **勘正（R135 追记）**：上文「前身 sess_b1318eaa ListSessions 核已卸出」系误判——ListSessions 按标题子串查「RENDER-MTX」未命中其会话标题（worldrender e0302 域件台账顺延取证窗），实为 status=idle·updatedAt 2026-12-16T16:13:24Z＝已收班未复活；无复活撞车的结论不变。

---

# 自任接续刀 R135（RENDER-MTX9-EV·2026-12-17 同窗）

## 目标

R134 落库后按调度令核避让（ListSessions render 面唯本窗在跑；fetch 后 origin/main `8b6daab2`＝BATTLE-QCLS-EV2·零交集）自任接续：**R134 沿留② 0x6f7863a0 全形＋③ BIND 下游 0x6f786580/0x6f7860d0 两体**，④ 三轨目标查库 join 销案。纯取证零码，零 REA job（桥冷＝零桥 capstone 通道）。取号 **第 135 轮**。

## 证据 ID

- 消费：e0302 L680（相机带构造体 FUN_6f7850b0 站 0x6f785155）、L122/L472（浮点族构造体 #1 0x6f780270 语义与八成员同形模板）、L28/L370（R119 节点记录类名与 ctor 初值）、R131 事实 61/62、R133 事实 64–66、R134 事实 67–69；e0303 L288/L371（0x6f780270 调用形）；e0281 L312/L375（Storm 桩 #401/#403/#405）。
- 查库空洞核：0x6f786580/0x6f7860d0 仅 R133 薄跳板行；0x6f786890/0x6f7863c0/0x6f786aa0 库内全零；三目标 evidence/raw 零文件。零新 E-ID 零新 raw。

## 资源/REA 依赖

- Game.dll sha256 `e04d1716…0c3a`（探针 S0 断言）；零桥 capstone（`.local/render-mtx9-ev/` gen_probe.py＋probe_template.py 钉值生成器）。

## 定谳摘要（e0302 事实 70–72）

- 事实 70：0x6f786580＝ID 查表体；0x6f7860d0＝父子挂接体（根表 this+0xa8／子表 &父+0xb4·CAnimObj 指针数组 tag `.PAUCAnimObj@@`）；R133「无参取柄」读法勘正；数组助手三体 0x6f7863c0/0x6f786aa0/0x6f786890 全形。
- 事实 71：0x6f7863a0＝标量轨记录构造薄壳（第 4 壳）→0x6f780270(轨,目的记录,类型)；浮点族八成员机械同形（仅差 6 源步操作数）；构造体类型开关与 `[数据段+0x1c]==0` 不建门。
- 事实 72：勘误登记＝绑定器尾参「步长」实为插值类型强制模式 {1,4}（十一站字节链）；join 销案＝+0x78/+0x7c 对＝相机带容器；join 候选＝resolve 族八域↔CAnimObj 族类名；勘误候选两条（R119「+0xa8 姿态下标」／L122「==1→封顶 2」）登记不翻原文。

## 未决项（沿留移交·第 136 轮起）

1. 轨挂载族 24 体体级。2. 数组助手第三 caller 宿主（0x6f786cc1／0x6f786cd9 所在体）。3. 0x6f780a70 体级与浮点族逐体钉值按需。4. 业务名域窗件（[绑定目标+0x1c] 门／+0x28 ID 表／+0x2c 对象数／record+0x50 索引与 arg3+8 表／强制模式位旗 arg2 bit2／八域类名核验）。5. 0x6f775c90 出参体级＋0x6f776660 体级。6. 运行期件他机顺延。7. 按需/域窗件原样。

## 实现范围

- `docs/evidence/e0302.md` 增补节（事实 70–72·BLOBFILE HEAD blob 纯 LF 尾追加·显式 --base）；`.zcode/plans/worldrender-parity-ledger.md` 第 135 轮节；`docs/tracks/tr-render.md` 前沿行第 135 轮置顶·第 134 轮降前序；`evidence/parsers/probe_render_mtx9_ev.py`＋`evidence/summaries/render-mtx9-ev.txt` 两新件；本记录追记。crates/ 零触碰；EVIDENCE.md/TRACKS.md 零触碰；他窗在途件零触碰。

## 验证结果

- 探针 `evidence/parsers/probe_render_mtx9_ev.py`：`--write` 双跑各 **PASS 164/164**，摘要 sha256 两跑同 `c7a19971151993d955998f3c001a9a6118eb169abfd88581b22c4d0d4c23db27`；`--check` 复跑 **PASS 165/165**。
- 自检红一轮 4 笔全自身钉值缺陷（步长站地址假设／同形差集期望／普查站序误排／邻接包装目标 0x6f780670 误读 0x6f780470），逐笔真字节修正后绿。
- 纯取证零码（cargo 门不适用）；**全量未跑（多窗口令）**；evidence_index_format 未跑（索引 token 零触碰）。
