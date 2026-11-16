# ev-p2-crossnotify 窗任务记录（E-0247/E-0248 消费前置——三未决收口，纯取证零码）

日期：2026-11-17（driver 时钟 2026-11-16 深夜）。窗口前缀 `ev-p2-crossnotify`。

## 目标

按队列任务令收口三个消费前置未决：①E-0248 未决①②（tvfg notify 承接体+类 vtable/tag 映射）；
②E-0247 沿留①=E-0248 未决⑥（生命≤0 跨越判定体=[生命属性+0x64] 节点类与 vt+0x20 通知体）；
③互证不重证（死亡处理器赏金=整数 GameState 写是否走 E-0248 已证格选址器 0x10 步长）。
产出=E-0247/E-0248 增补登记；写码窗（E-0247 死亡链三键族+E-0248 三层键消费刀）就绪。

## 证据 ID 与查库面（先查库后取证）

- 消费既有：E-0240（FUN_6f03afb0/FUN_6f10d800/CUnit vt 0x6fa4a704 TD→COL 链在库零重采）、E-0247（0xd019f
  十站搜索结果 h-judge raw 复用）、E-0248（监听器 vtable 带 64B 直读/格选址体 FUN_6f2676f0·6f2676d0/
  FUN_6f039900 体复用）、E-0242（工厂链语义对合）。
- 本窗增补：E-0247（未决①闭合=0xd019f 下界监听双变体+守卫再检 FUN_6f470310；未决⑤推进=监视族 ctor 实态；
  赏金互证=引擎内路径零 0x10 步长）、E-0248（未决①②③⑤⑥闭合=CFloatEventReg 全链+双 tag 注册+双桶裁决+
  槽域解析原语+内嵌臂节点定谳；两勘误=tvfg 搜索模式字节序笔误+监听器槽带 slot6/7）。
- 未新开 E-ID（三面均为两档子系统面的直接延伸，增补进原详情档+自足主摘要）。

## 资源/REA 依赖

- 目标：testdata/WarcraftIIIFrozenThrone/Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a
  （开工实算一致）。共享热桥 driver 24588（Ghidra 12.1.4+game127.snapshot，全程热探针零冷启动零切目标）。
- jobs×12+raw×12：evidence/jobs/ev-p2-crossnotify-{a-tvfg,b-band,c-notify,d-settle,e-adapter,f-subattach,
  g-bind,h-vtslots,i-cunitvt,j-cuslot8,k-gsslot8,l-gsrecv}.json ↔ evidence/raw/out-20261116233*-ev-p2-crossnotify-*.json
  （i-l 四班 --calls 一次性投递按窗命名归档，job JSON 补录在案）；SHA-256 前 16 见主摘要 §0。
- 主摘要（自足）：evidence/summaries/ev-p2-crossnotify_master.txt。
- 零桥提取：evidence/parsers/_dump/（dump_results.py 复用，含本窗与三窗既有 raw 交叉提取）。

## 实现范围

纯取证零行为代码。改动面=evidence/{jobs,raw,summaries}+docs/{EVIDENCE.md,TRACKS.md,evidence/e0247.md,
evidence/e0248.md}+本记录档。他窗在途改动（mousehit/frameui 等 8 文件）未触碰。

## 未决项（沿留，精确断点）

① 跨越→CEvent{键} 的域侧真 vt+0x20 承接体（CGameState 0x6f974908 表界<8 槽+0x20=邻数据=负观察；
  下一刀=FUN_6f6bb960 三个 .rdata xref 位锚回扫 vtable 基址〔-0x100..0 窗找 COL@[-4] 格点〕→读真 vt+0x20→反编译）。
② FUN_6f6747f0 池对象析构内的 CUnit slot3 投递内核（FUN_6f674730 归因印记体已在档；FUN_6f039440 体在班F raw）。
③ E-0248 未决④⑦⑧ 与 E-0247 未决②③④⑥ 承接不变；E-0247 未决⑤ 类名仍未证（实态已推进）。

## 验证结果

- 12 班全收零 isError；每份 raw subject.digest 与目标哈希同值断言（主摘要 §0 尾断言）。
- 索引纪律：EVIDENCE.md 两行增补列均 ≤50 字（①⑤闭合+赏金互证（crossnotify）；余见档=37 字 /
  收口E-0242②⑥；①②③⑤⑥闭合+两勘误（crossnotify）=41 字）；evidence_index_format 回归见收尾跑测。
- `./war3rs.ps1 test`：收尾实跑（见下）。

## 收尾

war3rs.ps1 test 实跑（索引纪律回归+全量）；提交=evidence/ 12 job+12 raw+主摘要、docs 四档、本记录。
