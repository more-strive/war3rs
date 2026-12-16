# RENDER-MTX7-EV 任务记录（2026-12-16 派工·2026-12-17 落库）

## 目标

worldrender 台账末节（开工现读＝第 132 轮 TGA-DECODE-ADJ-EV2）顺延＝e0302 域末次第 131 轮 RENDER-MTX6-EV 沿留①：**绑定器族九体 {0x6f7753f0/0x6f7754a0/0x6f7755c0/0x6f775570/0x6f775310/0x6f775850/0x6f7756f0/0x6f775990/0x6f775500}＋绑定调用体 FUN_6f777080 体级转录**（十体·空洞·零桥可闭）。纯取证零码，零 REA job（零桥 capstone 通道）。

## 对账

- fetch 后 HEAD=origin/main=`c525d79f`（BATTLE-CONT-EV3 终棒·battle 域·与本窗文件面零交集）＝调度基点一致。
- 前身 RENDER-MTX6-EV（sess_3a65f7e6）ListSessions+ReadSession 核 idle 已收班（R131=2cffdb42 在库）无复活撞车；其留盘 `.local/render-mtx6-ev/` 侦察脚本为有意保留件，复用其 section/va2off 助手。
- 盘面 `docs/evidence/e0302.md`/`docs/tracks/tr-render.md` M＝前窗 R131 BLOBFILE 提交未回写工作树的陈旧伪影（vs HEAD 全删除行＋旧前沿行形态·无他窗唯一内容）＝已 `git checkout --` 还原 HEAD 现态。
- 台账末节现读第 132 轮＝本窗取号 **第 133 轮**（e0302 域件）。

## 证据 ID

- 消费：e0302 增补节（R131 事实 59–63·绑定器族 call 站与步长族既档·零漂移复钉）＋e0326 L325 九 dword HANIM 源结构业务名表＋e0302 L680（0x7863a0 既档面＝FUN_6f7850b0 内站写 KCVS·本刀五尾挂站为其新 caller 面）。零新 E-ID 零新 raw。

## 资源/REA 依赖

- testdata\WarcraftIIIFrozenThrone\Game.dll sha256 `e04d1716…0c3a`（MATCH·开工核）。
- 零桥 capstone（.local/render-mtx7-ev/recon1_dump.py→recon1_out.txt）；零 REA job。

## 未决项（沿留移交·第 134 轮起）

1. resolve 族八体 {0x6f785c70/0x6f785cb0/0x6f785cf0/0x6f785d30/0x6f785d70/0x6f785de0/0x6f785e20/0x6f785e60} 体级（空洞·零桥可闭）。
2. 共享挂载 0x6f775b60 体级（九体统一宿主）。
3. 轨挂载族 24 体体级（全图既档事实 66）。
4. 0x6f7863a0 全形（既档面 L680 相机带站·本刀五尾挂站新 caller 面）。
5. 0x6f786580/0x6f7860d0 两体（BIND 下游）。
6. [绑定目标+0x1c] 与 [doc+0x2200] 第十域业务名（偏移谱域窗）。
7. 0x6f775c90 出参体级＋0x6f776660 体级（R131 沿留②⑧原样·e0303 勘误候选前置）。
8. 运行期件（R131 沿留③④＝f1/f2 cbfn 谱／+0xc0/+0x108 触发＝他机顺延）。
9. 按需/域窗件（R131 沿留⑤⑥⑦原样）。

## 实现范围

- `docs/evidence/e0302.md` 增补节（事实 64–66·BLOBFILE 自落位前一刻 HEAD blob 尾追加纯 LF·显式 --base）。
- `.zcode/plans/worldrender-parity-ledger.md` 第 133 轮节（同口径）。
- `docs/tracks/tr-render.md` 前沿行第 133 轮置顶·第 131 轮降前序（1:1 锚替换·同口径）。
- `evidence/parsers/probe_render_mtx7_ev.py`＋`evidence/summaries/render-mtx7-ev.txt` 两新件。
- crates/ 零触碰；EVIDENCE.md/TRACKS.md 索引 token 零触碰；他窗在途件零触碰零代修零卷入。

## 验证结果

- 探针 `evidence/parsers/probe_render_mtx7_ev.py`：`--write` 双跑各 **PASS 200/200**，摘要 sha256 两跑同 `649296c7eac94b2dd2ae4db7bd1f0eeeac719dc95d415ef87ebc0809dee76f22`；`--check` 复跑 **PASS 201/201**（含 summary_hash 检）。
- 自检红一轮 3 笔全自身钉值缺陷（BONE 真身尾 0x6f77549f 误钉 0x6f7754a0＝ret 后即 1B cc；BIND 尾垫 4B cc 误读 8B＝hex 字符:字节 2:1 看错；S12 摘要措辞连带），逐笔真字节修正后绿＝「自检红先核自己钉值」先例续证。
- 纯取证零码（cargo 门不适用）；**全量未跑（多窗口令）**；evidence_index_format 未跑（索引 token 零触碰）。
- 三共享档 blob 守恒核：e0302（225574→235464 B·CR=0）／台账（690251→696617 B·CR=0）／tr-render（40630→43124 B·CR=0·L11/L12/L13 锚断言过）。
