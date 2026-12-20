# 任务记录：RENDER-DWSLOT-EV（render 台账 R279·纯取证零码）

## 目标

render 台账 R277 节沿留移交②兑现＝0x6f165600/0x6f165630 两 dw 通道槽 {0x6f963960/0x6f9639f0}
表域归容域窗：逐槽表基/表界/步进/槽位序号机械读出＋R273 双表既钉 join＋R266 0x34 步进三连槽组与
R268/R277 单槽表位 {0x6f963a0c/0x6f963918/0x6f9637c4/0x6f9639d4/0x6f963960/0x6f9639f0}
表头/RTTI/类名归属机械核（类名级归属只登记机读事实·语义不猜·运行期归属＝他机承原样）；
R272 清单①读数并入本节。台账号 R279（姊妹续棒窗避让）。

## 对账与让号记录

- 开工 fetch HEAD==origin/main==f672c7c80（调度基点一致，任务面未被消费）。
- 班中基点前移一笔 75fc879ab＝RENDER-BAND7B-EV 姊妹续棒窗（render 台账 R278）先落库保号：
  其取 e0291 注记六十六＋E-0291 行 BAND7B token＋tr-render 前沿 R278＋台账 R278 节。
- 本面按 ㊱ 让号先例改取 **取证注记六十七**（六十七零占用现读核）；台账号按避让先例维持 R279；
  其沿留④「dw 槽表域＝DWSLOT 承原样」与本面互认零重叠。
- 共享档 blob 全部自 75fc879ab HEAD blob 现读重建·显式 --base〔形态⑰⑱〕。

## 证据 ID / 资源 / REA 依赖

- E-0291 注记六十五（R277·f672c7c80）：600→dw 槽 0x6f963960／630→dw 槽 0x6f9639f0·全文件恰 1 处。
- E-0291 注记六十六（R278·75fc879ab）：八件 callee own-body 逐句＋④「dw 槽表域＝DWSLOT 承原样」。
- E-0291 注记五十九（R273）：vt 双表 0x6f963918（A）/0x6f963960（B）各 8 槽机读既钉。
- E-0291 注记六十一（R272）：十二件 census 全表（五通道九槽位）＋清单①表形域窗＝本面并入。
- E-0291 注记五十八系（R265）：函数A/B 两槽；注记五十九系（R266）：V7A0 槽 0x6f9637f0＋槽窗 16 槽。
- E-0291 注记五十三（R268）：0x6f165800 dw3 三槽步 0x48＋5 槽行＋stub 双表组。
- E-0231（e0231-wsimsub-ev-static.txt）：OsNet 族 vft 类名级 dump 17 项 join。
- E-0002（rtti-all-classes）：类名全表。
- Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a（动前实跑一致）。
- 零新 REA job（零桥 capstone＋PE 直读通道）。

## 实现范围（纯取证零码）

- evidence/parsers/probe_render_dwslot_ev.py（新探针·builder .local/render-dwslot-ev-r279/
  recon.py→facts.json→gen_probe.py 机械注入零手抄）。
- evidence/summaries/render-dwslot-ev.txt（摘要 8153B 纯 LF）。
- docs/evidence/e0291.md 取证注记六十七（BLOBFILE 尾追加）；.zcode/plans/worldrender-parity-ledger.md
  第279轮节；docs/tracks/tr-render.md 前沿 R279 置顶（R278 行之上 1:1 前插）；
  docs/EVIDENCE.md E-0291 行增补列尾 token「；DWSLOT（R279）」（格 133→146≤160·段全≤50）。
- 机械算法：窗口 [0x6f9636c0,0x6f963ab0) COL 链机读（[h-4]→COL{sig=0,offsets,cdOffset,
  pTypeDescriptor}→TD+8 ".?A" 名串）→22 表全 RTTI 闭合；表界＝次表头 COL 槽判停＋指针分类双通道；
  步进规则 stride==4*(slots+1) 全 21 对；九槽位＋清单①三槽逐个归容。
- 本面无独立可写刀挂载（纯表域归容机读事实登记·消费面归 ostcp 域窗承原样）。

## 未决项（沿留·R280 起）

- ①22 表 slot1..N 函数值逐个 own-body 归容（0x6f161d/0x6f15d/0x6f15f 带＝另刀按需）。
- ②类名级语义角色＋运行期虚调/注册通道＝他机承原样。
- ③九表 slot0 同值组写方（五件 3B stub＋600/630 类归属消费面·他机）。
- ④R277 清单①③④＋R278 清单①②③⑤⑥＋R272 清单②③⑤承原样。

## 验证结果（实际输出）

- 探针 evidence/parsers/probe_render_dwslot_ev.py：**265/265 SELF-CHECK ALL PASS**；
  --write 双跑＋--check 复跑同哈希 sha256 50447cc83839405546be04d314b87b10d4273c2f4bffb8b6698146f4875c3244
  （摘要 8153B 纯 LF；探针 sha256 485a1e555c218d2003a09fb58bc25236f4baa37f6c1c49f0c6e0ce89a588364f）。
- 四 blob 构建断言全过（build_blobs.py：e0291 纯 LF 尾追加/台账 R278/R277 零触碰/tr-render 前插
  未触区恒等/EVIDENCE CR=397 守恒·恰一行差·格 133→146·段全≤50）。
- evidence_index_format：**隔离树实测 6 passed 0 failed**（git archive HEAD 0c7a2b843 隔离树＋本窗
  blob overlay·独立 target）。builder 期两笔行尾缺陷（core [:-2] 连剥行尾终管→行截 6 列假行；eol 误拼
  \r\n 于 join 分隔符外→双换行空行）由隔离树抓真并修复——期间 worktree 端单次 6 passed 系姊妹窗
  覆盖 worktree 的假阳读数，已按 R277/R278 隔离树先例改口；两笔全 builder 侧，机器读数零改动。
- 提交 b2fbfef0fb80（parent 0c7a2b843）＝7 件；四锚复核全中（EVIDENCE DWSLOT token×1/台账
  第279轮节×1/tr-render 前沿×1/e0291 注记六十七×1）；push 0c7a2b843..b2fbfef0f 到 origin/main ✓。
- 全量未跑〔多窗口令〕。
