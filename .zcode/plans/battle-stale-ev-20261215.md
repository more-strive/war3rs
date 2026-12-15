# BATTLE-STALE-EV 旧死窗面清账取证窗（2026-12-15）

## 目标

核销或执行三个 2026-12-14 深夜死窗遗留面（均未落库）：①CAM-EDGE-EV4（R351·sess_aa32b9cb·码表张力裁定取证）②TIP-UPKEEP-EV（R353·sess_ff78177f·upkeep 盖 tip 构建输入取证）③LEDGER-FIX（R352·sess_b7762fce·battle 台账 R352 节重复修复）。逐面「查库核现态→已被后续轮消化则登记销案→未消化按原面执行」。纯取证零码；零 REA job（桥冷）、零 War3.exe 启动/attach/运行期探针、零视觉判读。

## 开工核账

- 开工 fetch 后 HEAD `716b1e28`；班中 HEAD 前移两笔 `78e3014b`（loop 窗第五十轮＋第四十四轮续追记＝CTextArea 八槽域：ledger 追记两行＋e0333 EV70＋tr-battle 前沿两行）＋`ce80c06a`（LIST-ANCHOR-W3 菜单线域：menu 台账/e0169/e0320/probe）＝`git diff --stat` 逐笔核账均零涉本窗触及件；本窗三共享档 blob 自末笔落库后现 HEAD 重造（含其行零回退，守卫断言「R385 续八槽逐槽语义闭合追记 ∈ ledger base」）；首提交曾遭 window_stage CAS-FAIL（基 78e3014b 陈旧）＝按配方重造重试。
- 三前身窗 ReadSession 均 trusted-scope 拒（`Target is outside the trusted scope`）＝按死窗留盘件配方走盘面消化（台账消化节＋留盘件在库对账），不以会话探活为准。
- REA 桥：`--status`＝驱动未运行、队列 8（含探针文件计数）＝桥冷；纪律不单开冷桥，本窗查库先行全命中在库零空洞（面①裁定走零桥 capstone 通道）。

## 证据 ID 与资源/REA 依赖（全查库引用，零新 E-ID）

- 面③：对局台账 R356/R357 节（LEDGER-FIX 补登笔＋订正笔）＝R352 重复份 B 已删（cddce946·两份全等 sha=521995e4）＋R256×2/R260×2 改判非缺陷；本窗核 HEAD blob `## R352` 标题恰 1（行 5168）＝销案零活。
- 面②：对局台账 R358/R359 节＝ev68-a job+raw 已入库（`evidence/jobs/ev68-a-upkeep-tax-readers.json`＋`evidence/raw/out-20261214152832-*.json`）＋`e0333` 消费注记二十二/二十三在库核读＝销案；余沿留归 upkeep 域窗照录。
- 面①：对局台账 R362/R363/R364 节＝ev67-a 留盘件已消化闭环 FUN_6f3a4400 链（e0262 消费注记十/十一/十二）；但 R349 tr-battle 沿留「码表 idx10=0x8b 两面并录归取证窗」本体无裁定笔＝本窗按原面执行零桥裁定：
  - `evidence/parsers/probe_cam_edge_ev4_dircode.py`（新·零桥 capstone 只读 Game.dll sha256 `e04d1716…d0c3a`）**24/24 PASS 双跑同哈希 `9c91559f7e86d6a8…58582e42a`**→`evidence/summaries/cam-edge-ev4-dircode-20261215.txt`（--write/--check SAME）。
  - 裁定＝码表 @0x6f344328 11B＝产品 `CODE_TABLE_11B` 全等（idx10=0x8b）；唯一读者站 0x6f343e46 `movzx eax,byte ptr [edi+0x6f344328]`；门序列 `dec edi→cmp edi,9→ja 0x6f343f66`＝索引域 [0,9]；idx10 单元 0x6f344332 全镜像零直读（与死窗留盘 `.local/cam-edge-ev4/explore2.out` A/B 普查对拍一致）＝**0x8b 逸出表值静态不可达＝Escape 变体不产出于分派＝两面张力销案＝R349 控制流优先坐实＝产品 edge_pan_drive.rs 并录形态零改动**。
- 死窗留盘件对账＝ev67/ev68 job+raw 均已在库（R362/R358 入库）；`.local/cam-edge-ev4/` explore1-10 脚本/输出不入仓留盘（explore1.out 未存盘；explore3-10 事件链中站终站已由 R362-R364 闭环）。

## 勘误候选（登记不翻原文）

1. R346①「code 11(0x0b)→0x8b 逸出」读法精化＝code 11 在 `cmp edi,9` 门即拒（edi=10>9），0x8b 系死表值非活分支。
2. e0213 R346 增补「跳表 @0x6f344320（8 项…）」＝跳表实为 2×dword（值域 {0,1}）；「8 项」系语义层八滚动码串入槽数的笔误候选。
3. R362「ev67 十调用全 null＝空取证」表述＝`ev67a-parse.out` 对拍十调用零 isError、procedure_info/read_bytes/resolve/xrefs 实返回（实质零桥补证闭合不受影响）。

## 未决项（沿留移交 R389 起，照录维持）

①方向码 `msg[+8]∈{1,2,4,5,6,8,9,10}` 运行期最终写站（R341 ⑨(a)·他机）②方向码事件输入面 GameInputPump 挂接（R349 沿留）③explore3-10 中站体级按需（FUN_6f357810 下游三体等）④TIP-UPKEEP 余沿留归 upkeep 域窗（R359 清单①②④）⑤R357 沿留①回放闸产品接线⑥R387 沿留五项原样。

## 实现范围

纯取证零码：`evidence/parsers/probe_cam_edge_ev4_dircode.py`＋`evidence/summaries/cam-edge-ev4-dircode-20261215.txt`（新件）＋`docs/evidence/e0213.md`（增补·BLOBFILE 自落位前 HEAD blob 尾追加·纯 LF）＋`.zcode/plans/battle-parity-ledger.md`（R388 节·BLOBFILE 同口径）＋`docs/tracks/tr-battle.md`（前沿行插入·BLOBFILE 同口径）＋本任务记录。产品零改动（edge_pan_drive.rs 并录形态经裁定维持）；EVIDENCE.md/TRACKS.md 索引 token 零触碰（归收班窗）；他窗在途 M 六件零触碰零代修零卷入；menu 台账零触碰。

## 验证结果（实际输出）

- 探针首跑 `--write`：`== PASS 24 / FAIL 0 ==`，`sha256=9c91559f7e86d6a87eca74df97b01a34cf0e8852b24a3f305f5042658582e42a`，`[write] evidence\summaries\cam-edge-ev4-dircode-20261215.txt bytes=3266`。
- 二跑 `--check`：`== PASS 24 / FAIL 0 ==`，`[check] … SAME prev=9c91559f7e86 now=9c91559f7e86`（双跑同哈希）。
- 面①裁定为纯取证零 crates＝cargo 门不适用；**全量未跑（多窗口令）**。
- blob 守卫：三 blob CR=0；ledger 5305→5314 行（+9 纯追加·含 loop 窗两追记行）；e0213 239→250 行（+11 纯追加）；tr-battle 188→189 行（+1 顶插）。
