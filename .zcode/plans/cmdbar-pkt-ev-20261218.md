# CMDBAR-PKT-EV 任务记录（2026-12-18·battle 台账 R519·纯取证零码窗）

## 目标
闭合 docs/evidence/e0333.md「增补 CMD-BAR-EV9」节沿留移交（R514 起）③④两件未闭面：
③R473 沿留① os_pkt+0x14/+0x18 直接填装站（内队出链/设备态域）——逐站宿主/extent/读写序/分支极性；
④R473 沿留③ 六臂 event_id 语义表（取值/来源/对应）。纯取证零码；探针 --write 双跑同哈希＋--check 复跑。

## 证据 ID 与资源/REA 依赖
- 主档 E-0333（e0333.md EV8/EV9 节）；既档 join＝e0313.md 增补 OS-PKT-UPSTREAM-R472（R473：ctor FUN_6f058560 os_pkt 映射/六臂 imm32/泵链五体）、e0264.md 增补十五（发射核 FUN_6f3dc4d0 449B 既档）、台账 R470/R513（消费四体/壳③/选择器 extent）。
- REA 桥冷未投 job（零桥 capstone PE 直读通道·沿 R472/R470/R513 先例）；基准 Game.dll sha256 e04d1716…0c3a 探针 S0 断言一致。
- 工作件（recon1-9/增量/blob/消息）留 .local/cmdbar-pkt-ev/ 不入仓。

## 开工对账与取号
- 调度基点 HEAD=749244f6（快照末节 R517）；班中 origin/main 前移 42f1de5e＝DOTA-CMDBAR-W 先落库 R518（消费注记二十四＋台账 R518 节＋前沿行 R518 置顶）＋SKIRT26/27（worldrender R184/185）＝按「先落库保号、后到让号」本刀实取 **R519**；探针件名沿调度快照号 r518 不改（probe_os_pkt_upstream_r472.py 落 R473 同例）。
- 避雷核对：DOTA-CMDBAR-W crates 三件（其窗已落库·零触碰）；RENDER-SKIRT26/27 盘面件零触碰；新窗 start-game-window-layout-fps 盘面 M 件（menuflow/render 十二件）零触碰零卷入。

## 实现范围（纯取证·两件面）
- **面③**：发射链五体负证（非栈基 +0x14/+0x18 写站=0；壳③仅 [ebp] 栈信封读 0x6f41bd83/86）＝真填装域 FUN_6f0598f0〔0x6f0598f0,0x6f059a46) 342B/107 两站（0x6f059a14 *arg1=钳制x/宽、0x6f059a37 *arg2=1−钳制y/高·y 翻转；两 ucomiss 门只护 warp 段、jnp 同汇合 0x6f0599e4＝比值存储无条件）＝os_pkt+0x14/+0x18＝客户区归一化坐标 [0,1]（ctor movss×0.8＝UI 缩放·e0313 既档 join 复钉）；分母源 FUN_6f153210＝GetClientRect 包装（IAT 名机械定谳＝勘正候选①翻 R473「GetCursorPos 包装」标签）；链路＝六生产者包语义（码 0xb press/0xe release/0xc/0x10 坐标/0xd mode 浮点/0xf 模式置位）＋drain 15 项跳表真序＋FUN_6f05ae90 真形精化 493B/182 SEH 观察者泵（call [node+8] ecx=包 edx=ctx）＋出链 case2 置/清 [mgr+0x1c4]＋勘正候选② FUN_6f05e700=9B/4 位读取器。
- **面④**：六臂四元组全表（c8/cc/ca/cb/c9/cd←码 0xb/0xf/0xc/0xd/0xe/0x10←生产者六体←OS type 9/−/10/12/11/13←带 A 缩放 ±1.0f）＝双注册带同配对双源（带 A FUN_6f057a90 own-body 211B/82＋带 B FUN_6f058060/FUN_6f056e00/−1）；消费侧 imm32 站全 enumeration（c8×14/cc×5/ca×6/cb×5/c9×12/cd×10 臂外）＝event_id＝UI 输入事件类型键·非按钮槽/命令 id（按钮位=os_pkt+4/+8·坐标=+0x14/+0x18）。
- 首录 own-body：FUN_6f059a50 18B/5（mode getter）、FUN_6f059ca0 98B/38（模式置位包装）、FUN_6f057a90 211B/82（注册体）；extent join：R470/R513 五体全符。
- 无新可写刀（两件面＝输入域语义表·下游消费 own-body 未档）；EV9 沿留①②按需不变。

## 未决项（沿留移交 R520 起）
消费 switch own-body（0x6f09b490/0x6f343dd0/0x6f3519c0/0x6f39fcd0/0x6f39fd20）；第二生产族四体 own-body（0x6f0b7f40 域）；FUN_6f058060 own-body（−1 参语义）；FUN_6f05b360 节点更新体；FUN_6f153510/FUN_6f153df0；OS type0..8/14 case 生产者包语义余面；0x6fbb88f4/88f8/88fc/8900 四设备态槽写方全谱；FUN_6f059bb0 236B/61 窗矩形维护体（R473 沿留④余量）。

## 验证结果（实际输出）
- `python -I evidence/parsers/probe_cmdbar_pkt_ev_r518.py` → **SUMMARY PASS=317 FAIL=0 TOTAL=317**（自检红两轮 43 笔全自身钉值缺陷：LE 大端格式串 36、jnp rel32 取偏 1→2、subss modrm C8→C1、pin 长度配比 3→2 与 4→5、movdqu 字节数 7→8、thunk0 缩放站址串位 0x6f059219→0x6f059269＝机器读数为准修正钉值零改动）。
- `--write` 双跑同哈希 sha256 **a2769b4d9120aa3c8572244d5c3e26adc2da19f21a43a55228a86fa378efdd72**；`--check` same=True。
- 同域回归：probe_os_pkt_upstream_r472.py／probe_e0333_cmdbar_consumers_r470.py／probe_cmdbar_applier_r474.py 三支 --check 全 same=True。
- 全量未跑（多窗口令）；纯取证零 crates（cargo 门不适用）。

## 账目
docs/evidence/e0333.md（增补 CMD-BAR-EV10 节·BLOBFILE 自 HEAD blob 尾追加）＋.zcode/plans/battle-parity-ledger.md（R519 节·BLOBFILE）＋docs/tracks/tr-battle.md（前沿行 R519 置顶·R518 降前序·BLOBFILE）＋evidence/parsers/probe_cmdbar_pkt_ev_r518.py＋evidence/summaries/cmdbar-pkt-ev-r518.txt＋本记录新件。EVIDENCE.md/TRACKS.md 索引 token 零触碰（故 evidence_index_format 不需另跑）。提交显式 --base·提交前重 fetch。
