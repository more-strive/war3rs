# 任务记录：BATTLE-CARRY18-EV（battle 台账 R555·纯取证零码·取证窗）

日期：2026-12-19。窗型：轮询调度派工取证窗（ZCode 派工体系窗；GLM 额度受限走 opencode deepseek 后备通道）。世系：CARRY 世系接续新窗（前棒 BATTLE-CARRY17-EV sess_a48cda1e 判死）。

## 目标

消费台账 R554（提交 29ec8f5c2）沿留移交两项：

1. 主面＝沿留⑤：R554 K2/K3/K5 二级 callee own-body SEQ 全录五件（FUN_6f477ee0／FUN_6f677d50／FUN_6f6776c0／FUN_6f62f7b0／CTOR 0x6f045f20）＋M1 FUN_6f46f440 caller containment 937 站（逐站宿主＋extent 区间包含核验＋查库 join，未钉才补钉）。
2. 余力＝沿留⑥：D 三累加器静态槽 0x6fbf1954/0x6fbf1958/0x6fbf195c 读写方普查＋FUN_6f667a20、FUN_6f1c5010 关系判定 ABI（参数、返回值、比较方向按机器读数落档）。

不取（按任务书）：沿留①订单业务名（订单名域窗）、⑦运行期判别（归他机）与 K4 留桩、⑧归 e0250 域窗的勘正候选。

## 证据 ID 与资源/REA 依赖

- 零 REA job（纯取证窗禁投）。全部读数＝零桥 capstone 对 `testdata/WarcraftIIIFrozenThrone/Game.dll` 真字节的 PE 直读（sha256 e04d1716…0c3a 动前实跑一致，探针 P0 断言）。
- 既有证据 join：E-0278 R554 注记（K2/K3/T2/CTOR/RangeListener 工厂站级 join）、R553 H1/A1/A2 宿主钉、R549（CARRY14）S-D/S-CB（D FUN_6f8a58c0 491B/140 sha 7df4168b…b035／CB FUN_6f8a5ab0 330B/116 sha 7c0fd2bf…5c35）、R554 S-M4/M5（CTXGET 0x6f667100 126B/49 sha 396e2dae…4c23）、e0250/e0256/e0257 dump/raw、e0318 行为级、e0332/e0336 回调 join、e0264/e0234 站级。
- 前棒留盘件勘正与消化：任务书称前棒「盘面无留盘件」，实测 `.local/battle-carry17-ev/` 有侦察工作件十一件（零探针零摘要零账目）。本窗全部收编重跑复验（自建 `.local/battle-carry18-ev/` 独立工作件：zb18/recon18/cont18/libidx18/build_probe18＋三个 JSON 中间产物），不直接引用其结论。

## 实现范围

- 五件＋REL1/REL2 own-body SEQ 全录（七体 235 条全元组机械对拍）＋G1/REL3 复钉转录；真界三证（cc 界/序言回扫/线性可达）零缝合假界。
- C1a FUN_6f40f760 75B/26 同批新钉（CAL1 换算链）；新钉串锚 'RootAngle'@0x6f995ae0（全库首钉）；静态常量机读 [0x6fb593d8]=0.3f、[0x6fb5943c]=π/180。
- M1 containment 937 站全过：AGREE 11＋WALK-ONLY 926·DIFFER/NONE 0·unique hosts 669；join 五档（doc 214/sum 147/dump·raw 226/zero 82·zero 宿主 extent/sha16 新钉）；旗标行 25 全列举（IND 18＋UNCONF+SEAM 7＝宿主 0x6f5ddda0/0x6f5e1b20·沿 R554 降级先例）。
- D 三累加器全镜像普查（写 3/2/3·读 1/2/0·取址 1/1/4·唯二宿主 D/CB·盲区扫描 91 场/26 值·三槽 imm≡dword·零 CRT thunk＝纯 BSS 累加器）。
- REL1 25B/8／REL2 33B/14 own-body 新钉＋ABI（REL1 返查表值＋1／[+0x1f0]==0 尾跳 CTXGET；REL2 arg2 vt+0xEC 取位码→REL3 0x6f1c4fe0 48B/17 位成员测试 `1<<位码&bits` 返 0/1）；七体 caller containment 153 站全过。

## 未决项（沿留移交·R556 起）

- UNCONF+SEAM 7 站两宿主（0x6f5ddda0 346B/134／0x6f5e1b20 567B/202）own-body＋入口链确证（按需域窗）；IND 18 站宿主 own-body（按需）；zero 82 宿主 own-body（按需）；CAL3 65/REL1 49 站 caller 宿主族语义名（按需）；D/CB 两体业务名＋CB 累加上下文对象类名（归其域窗）。
- 承原样：R550②⑤⑥＋R549①⑤＋R545③＋R554①②③④⑧（订单业务名、D2 途 byref 受方、D8 槽域语义、tag 臂语义、T1n 运行期判别归他机、K4 留桩、ChkP-7 落码采纳、e0250 记法勘正候选）。

## 验证结果（实际输出）

- 探针 `evidence/parsers/probe_battle_carry18_ev.py`（sha256 ff1df6d5608fb9247bb3454aa87e1cbf6b5f6f0c025767fcf58abff684f0bd32·303620B 纯 LF·生成器 build_probe18.py 自 recon_out18/cont18/libidx18 JSON 机械产出零手抄）：
  - `--write` 双跑＋`--check` 双跑均 **checks=3864 fail=0 SELF-CHECK ALL PASS EXIT=0**；
  - 四跑摘要同哈希 **sha256 4fe4f4d9cedc18a25b6fa5c16b87d1b72e2c2a22b6c134014374d85751f17d03**（`evidence/summaries/battle-carry18-ev.txt` 15299B 纯 LF）。
- 首跑自检红 18 笔＋sha 短形切片 2 笔，全部期望值侧（rets 过滤缺 `if m=='ret'`／槽站 va·istart 未 repr 成整型字面量／SH 负切片），修生成器后四跑全绿；产品与证据读数零改动。
- 台账撞号：R555 pickaxe 全库零命中；件名 carry18 全库零占用。基点班中前移三笔（5bee52f93/f5776c901/0e1988bcc·对 battle 四档零交集），blob 自 0e1988bcc HEAD blob 重建＋CR 守恒＋未触区字节恒等断言内置。
- **全量未跑〔多窗口令〕**；纯取证零码刀无 cargo 面（零 crates 触碰）。
- 零 War3.exe 启动/attach/运行期探针；零视觉判读/OCR/图像生成；零 REA job；零 unicorn/执行台。

## 账目

docs/evidence/e0278.md（注记节尾追加）＋docs/evidence/e0340.md（增补指针节尾追加）＋台账 R555 节＋docs/tracks/tr-battle.md（前沿 R555 置顶·R554 降次位）＋probe/摘要两新件＋本记录。工作件留 `.local/battle-carry18-ev/` 不入仓。crates/ 零触碰；EVIDENCE.md 零触碰；他窗在途件零触碰零卷入。

## 双派通报（2026-12-19 落库 a672e110f 后补记·sess_7edfa96e 前置停工零写入）

同面双派＝sess_7edfa96e（ZCode 派工窗·与本窗字面相同任务书·同调度基点 2d6ef4608）ListSessions 检出本窗在开发后，按 EDGE-PAN-W 前置停工先例＋额度节约令自检到重叠即停：零仓库写入（无 probe/summary/台账/任务记录落笔）、不取号、不占件名，本面归本窗（已落库 a672e110f＝台账 R555）。其三项交接注记对本核实：

1. **zb18.py 撞碰（方向勘正·事实不改本节正引）**＝本窗 14:20 首版先落（12016B·头注「沿 zb17 收编·walk/census/host_of2 规则不变」）；盘面现件＝其版（11999B·头注「capstone PE 直读：供 recon18*/build_probe18 导入」·mtime 14:22）＝**其副本后落覆盖本窗首版**（与其消息所述覆盖方向相反）＝**同源等价零读数影响**（两版均＝zb17.py 逐字节同规则纯头注换名·R554 扩表白名单纪律实现）＝recon18（14:21 import）／cont18（14:22 import）／build_probe18（14:37 自盘面现读内嵌进探针）三处所用 helper 块＝zb17 谱·在库探针 3864/3864 四跑实证＝落库证据零波及。
2. 其另两项注记与本窗实跑一致：CARRY17 留盘件清单同（本窗收编独立重跑复验在先）；M1 站表 sha256 43b0ecb9…0b38 同法复钉一致（探针 `CENSUS.M1.digest` 检查）。
3. 其在 `.local/battle-carry18-ev/` 写入仅 zb18.py 一件（目录其余件全为本窗产出）＝「零残留」成立（zb18 归属勘正如上）。

本通报笔只动本任务记录文件·不加台账节不占轮号（1dae4c206／0e1988bcc 先例）。
