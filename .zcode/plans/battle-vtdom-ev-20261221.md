# BATTLE-VTDOM-EV 任务记录（2026-12-21）

- 窗口：battle 线取证窗·域词窗世系接替窗（前世系窗 sess_526b50a8 已离线，本窗接其世系位）·GLM-5.3-Flash·纯取证零码
- 目标：e0335 R639 节沿留移交②＝域词面＝VTNEG2 系两体（0x6f6dc9c0/0x6f6dca20）域词谱 {0xad7/0xad8 断言域·0x6f9518fc 串域·桶表域 [0x24]/[0x1c]} 承档定谳（域词不猜，零在档部分按 UNPROVEN 登记、不得造词）
- 对账：开工 fetch HEAD==origin/main==67f3fa6db（调度基点同点）；1cef737f3..开工点三笔（audio 轮 131/render R295/R296）零 battle 档触碰＝本面未被消费；台账末节现读 R639；R640 号位零占用（1cef737f3 销案笔明文「下一落节窗仍取 R640±按现读顺延」）；**班中基点前移三笔**（ec0e6ada6＝RENDER-Q2TEARDOWN-W render R297 对账核转＝仅落 render 台账节＋任务记录·本面四档零触碰机械核；7a0a5d1fc3＝AUDIO-NODEBND-EV audio 轮 132·audio 域零触碰；d47d6d060＝RENDER-STORMBODY-EV render R298·E-0291 行同档异行·E-0335 行零触碰机械核）＝与本面零行为交集＝blob 四笔自新 HEAD（d47d6d060）现读重建·显式 --base〔形态⑰⑱〕＝班中复验 R640/VTDOM/件名谱在其落库新 HEAD 仍零占用；盘面他窗在途件（sdbhost20 系 M／q2sub 残留／audio plans 残留）零触碰零卷入
- 证据 ID：E-0335（增补 VTDOM-EV）＋承档 join＝E-0213 增补三 BATTLE-TAIL2-EV R403（断言串/断言对①②·0xad7=stpl.h 行 2775·Storm 调试断言宏）/E-0147/E-0149/E-0156/E-0211/E-0246/E-0297（stpl.h:0xad7/0xad8 行锚族）/E-0211（+0x1c 桶数组（0xc/项）/+0x24 掩码−1 触发扩容）/E-0300（桶 stride 0xc/「stpl.h 0x6f9518fc 行 0xad7/0xad8」简写形）/E-0302（导入表机器解析四桩序号·L1192 键哈希函数解名：#590 normalize/#509 _strnicmp 折叠/#507/#403）/E-0053 事实⑧（0x6f1205ce=Storm!#403 free·0x6f120688=#507 strdup）/R639 VTNEG2-EV PIN＋R637 DOMTAIL3-EV PIN（join 基准 ast 提取零手抄）
- 资源/REA 依赖：零新 REA job（查库十族全命中＝骨架引用即闭零重证）；Game.dll 直读（sha256 e04d1716…0c3a 动前实跑一致）；零桥 capstone＋PE 直读；builder .local/vtdom-ev-r640/（recon.py→facts.json→gen_probe.py·build_docs.py·scan_lib.py·日志·blob×4）不入仓
- 实现范围：e0335 增补 VTDOM-EV（面①断言域定谳＝Storm\H\stpl.h 源行锚对 2775/2776·调试断言宏·四站 push 形与 R403 断言对逐字节同谱机读；面②串域定谳＝0x6f9518fc live 读 61B＋NUL＝'D:\BuildServer\3\work-git\warcraft3-repository\Storm\H\stpl.h' 与 R403 断言串机读形全等；面③桶表域定谳＝+0x24 掩码（−1 惰建门）/+0x1c 桶数组表基（stride 0xc）·R637 两体 live join；面④互引面＝四 Storm thunk FF25 IAT 槽 live 对拍＋两体名槽写回语义承档＝E-0246 intern swap 对同谱形；面⑤勘正候选＝R636/R639「R622 body③ 同谱形」指针全库零定位＝真身锚 E-0213 增补三 R403·转写偏差候选登记原文不回改）＋台账 R640 节＋tr-battle 前沿 R640 置顶（451→452）＋E-0335 行增补列尾 token「；VTDOM（R640）」（格 116→128·段 [3,43,14,40,12,11] 全≤50·CR 总数守恒 397）＋probe/summary 两新件＋本记录；crates 零触碰
- 验证结果：探针 evidence/parsers/probe_e0335_vtdom_ev.py --write 双跑同哈希 sha256 3f639b072e50b9d0be1557881ebff57ce01bdb783a297198ddca309c58dba7f8·42/42 SELF-CHECK ALL PASS·--check 复跑 43/43 PASS（含摘要哈希对拍）；探针 sha256 ae4011b0f476a27106542aae5fc27b90a8c8b4ad8ece1663a0341a4f50fe73ad 20869B·摘要 5555B 纯 LF；evidence_index_format 读数见下方补记行；全量未跑〔多窗口令·纯取证零码刀无 cargo 面〕
- 生成期检查侧红两笔（r''' 包裹漏写/核长含 arg1 字节）全 builder 侧修正零机器读数改动
- 未决项：①R636/R639「R622 body③ 同谱形」指针全库零定位＝转写偏差候选（真身锚 E-0213 增补三 R403·原文不回改·勘正归后续窗核转）②R637③ 余项（shl 0xa 步长/0x6fbb2c40 断言域/0x6fa53174 串域）＝域词窗沿留承原样③R636②「0x6f120688/0x6f120694 extent 钉」承原样④两体运行期入口通道他机承原样
- 落库：window_stage commit（BLOBFILE 四共享档·显式 --base＋两新件等号形＋本记录工作树形）＝push 后收班

## 补记：evidence_index_format 读数

- `cargo test --workspace --test evidence_index_format`（主目录·提交后 worktree 同步态·工具链真身 PATH 前置）：6 passed 0 failed（实际输出见班末简报）
