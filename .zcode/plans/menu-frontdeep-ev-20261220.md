# 任务记录：MENU-FRONTDEEP-EV（对账销案笔·2026-12-20）

## 目标
调度令面＝menu 台账 R536 节沿留移交②兑现＝0x6f8a9960 own-body 体级逐句（e0271 增补节 FRONTGATE6-EV·3e8089f1b/7edbb14cf 双提交·沿留移交 R537 起清单②「两站窗前置 callee·零在档新登记」）。开工对账即命中既档证据链——任务面**不是空洞**，按任务书对账条款转对账销案笔：命中即引用即闭，机读对拍落销案凭据，零新证据、零行为码。

## 对账定谳（核心发现）
R536 沿留②的「零在档新登记」声称**系查库漏检**（勘正登记·历史节原文不回改）。0x6f8a9960 own-body 在 battle 线证据链已全转录四层：

1. **docs/evidence/e0278.md:1645** 定谳②「26 站谱 15 件空洞 own-body 全转录（R544 沿留②闭合）」**A15 项**＝FUN_6f8a9960 own-body [0x6f8a9960,0x6f8a99a2) 66B/31 条·sha e5c94b2d…20c58b·ret 0x14 @999f·cc14＝编队变化支三条件体（e0261 点名既档体级坐实）：flag1=[ebp+0x10]→call 0x6f6356a0(a1,a2)／flag2=[ebp+0x14]→call 0x6f635580／flag3=[ebp+0x18]→call 0x6f672a90（各 push edi/esi·ecx=ebx=arg1）·census E8 恰 11＝{451f/4556=4310 双站 join＋4719 站窗}＝**体级逐句全在档**
2. **evidence/summaries/battle-carry10-ev.txt** S-A15（R541 extent 零漂移复钉·checks=274 pass=274 fail=0）＋**evidence/parsers/probe_battle_carry10_ev.py:1107** PIN dict(start=0x6F8A9960,end=0x6F8A99A2,cnt=31,sha=e5c94b2d…20c58b,tail_cc=14,next=558bec)
3. **evidence/summaries/battle-carry8-ev.txt**:164/:240（0x6f8a4b00 前邻域施加链站 0x6f8a4719: call 0x6f8a9960·extent/语义行）
4. **e0261.md:58** 名级（编队变化支三连序列）＋**e0250g-agile-asm.txt:8888** 体内首调站 0x6f8a9978@0x6f8a9960

## 证据 ID 与依赖
- 引用即闭：e0278（A15/R544 沿留②闭合·e0278:1611/1613/1637/1645）、e0261:58、battle-carry8/carry10 摘要与探针 PIN、e0250g:8888、e0271:343/347（R536 面本档）。
- 资源依赖：testdata/WarcraftIIIFrozenThrone/Game.dll（sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a 动前实跑一致）。
- REA 依赖：零（零新 REA job·零桥 capstone＋PE 直读）。

## 机读对拍（销案凭据）
verify 脚本 `.local/frontdeep-ev-r537/verify_a15.py`（工作件不入仓）零桥 capstone＋PE 直读，**SELF-CHECK ALL PASS**：
- extent [0x6f8a9960,0x6f8a99a2) 66B·sha256 逐位 join（e5c94b2d3ded435f58994378ce3baacbcfecb012f2b69392cc4fbf2c8e20c58b）
- 31 条全 SEQ；ret 0x14 @0x6f8a999f；三旗门 cmp [ebp+0x10/0x14/0x18],0；体内三调 {0x6f6356a0@0x9978·0x6f635580@0x9987·0x6f672a90@0x9996}（站值与 e0250g 站谱 join）
- 尾垫约定定谳：extent 内 ret 前零垫（体末=ret 末字节 0x99a1）；extent 后 cc×14→0x6f8a99b0 次体序言 55 8b ec＝carry10 dict tail_cc/next 字段语义（A13 尾垫 1cc→0x9510=A14 start 同谱铁证）；摘要行「next cccccc」＝extent 末端 3B 预览——两读法一致非矛盾
- census E8 恰 11 站，与 carry10 CENSUS["A15"] 十进制原值 in-script hex() 机械换算逐位 join：{0x6f8a451f·0x6f8a4556∈0x6f8a4310 双站＋0x6f8a4719∈0x6f8a4580 站窗一＋0x6f8aa6ee∈0x6f8aa520 站窗二＝「两站窗前置 callee」直接坐实＋0x6f8a4a11∈A11 [48b0,4af8)·0x6f8a5d1f∈A8 [5c40,5d49)（既档 extent 归容）＋0x6f8a4f09/0x6f8a8e06/0x6f8ab91c/0x6f8ac6f1/0x6f8ace35 四站宿主归容沿留 battle AI 域窗}；E9 0；.text dword imm32 0
- **销案成立＝R536 节沿留移交②就此闭合（e0278:1645 A15 引用即闭·零漂移）**

## 未决项
- 配方注记：census 站值十进制→hex 手算换形六站错（R603 同谱坑本窗复证）＝改 in-script hex() 机械换算后全 join；既档 PIN 存十进制原值零漂移不受影响。
- census 余四站（4f09/8e06/b91c/c6f1/ce35）宿主归容沿留 battle AI 域窗（按需·非本窗面）。
- R536 沿留余项按原注记归属不动：①battle AI 域窗／③e0278:1645 既档引用即闭／④待桥／⑤⑥⑧承原样／⑦死窗 PANELDEEP 域留勿取。

## 实现范围
纯对账销案笔：台账 R537 节（.zcode/plans/menu-parity-ledger.md 纯 LF 尾追加·BLOBFILE·显式 --base）＋本任务记录。crates/ 零触碰；docs/tracks/tr-glue.md 前沿行零触碰（零新证据不添前沿行）；docs/EVIDENCE.md E-0271 行零触碰（格 160 恰顶留待瘦身窗；对账期间 TWINPAIR 在产窗持其 M 态零卷入）；零可写刀挂载（未闭合可独立实现的新面——面已既档）。

## 验证结果
- 机读对拍：`python -I .local/frontdeep-ev-r537/verify_a15.py` SELF-CHECK ALL PASS（exit 0）·输出存 .local/frontdeep-ev-r537/verify_out.txt。
- 取号核查：台账档行首锚「## R537」0 命中；tr-glue/e0271/git log 命中均为「R537 起」沿留指针与 battle 命名空间 R537（BATTLE-CARRY6-EV e5329cc34·异台账异命名空间）＝menu 台账 R537 零占用；件名谱 frontdeep/e0271p 零占用。
- 全量未跑〔多窗口令〕（纯对账笔零 cargo 面）。
- 提交：python -I scripts/window_stage.py commit -F msg --base <构造基> .zcode/plans/menu-parity-ledger.md=BLOBFILE .zcode/plans/menu-frontdeep-ev-20261220.md；实际结果见提交哈希（推送后回填简报）。
