# 任务记录：parallel-ev-booltype-20261116（boolexpr 类型注册与生成器静态取证窗）

## 目标

静态取证 boolexpr 类型注册与生成器子系统（FUN_6f0308c0 注册站/FUN_6f0219f0 会话解析/FUN_6f038b20 类型门/生成器虚表 slot 7 创建体/bExp·bAnd·bOr·bNot·flt·tcnd 类型标签链/eval vt+0x78 静态映射/相关对象 +0x48/+0x64 构造默认值与写入来源），交付「类型→注册节点→生成器→实例布局→eval 入口」证据链。纯取证零行为代码。

## 认领

- **E-0239（新）**：boolexpr 类型注册与生成器静态面。开工前核定 E-0236/0237/0238 已被他窗占用（2026-11-16 落库）、E-0239 全仓 grep 零占用（docs/+.zcode/plans/）。
- Game.dll SHA-256 核对：`e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（本机实测吻合）。
- 共享桥：`D:/tools/rea-snapshots/rea-job.mjs`，driver pid 35796 活、无 stop 文件、spool 队列空（最后活动 13:31 他窗 e0211w）。复用不冷启不停车。

## 查库结论（先查库，已有证据直接引用）

在库（不重投）：
- 类型 tag 全谱+创建链+boot 注册形+kind 驻留负观察+RTTI 关：E-0211 增补S（evidence/summaries/e0211s-booltype.txt + 10 raw）。
- FUN_6f0308c0 注册站体级：out-20261116034355-e0211s-typedesc-931t.json（节点 {+4=哈希键,+0x18=ECX tag,+0x78=EDX,+0x7c=1}，miss 走 FUN_6f0341e0）。
- CAgentGenerator::vftable 装载槽 6fbb82d8/6fbb830c + Agile mgr ctor FUN_6f02fb10 体：E-0231 班十八（out-20261115091855-e0231ab-sched-ctors-3ya2.json）。
- trigger 族六 vtable 全槽 + InstanceGenerator<CTriggerWar3/Condition/Execution/CFilterFunc> COL：e0211i-discovery（CTriggerWar3 vt 0x6f975340 槽3=分发站 0x6f27b0b0；槽1=0x6f278480）。
- FUN_6f278480（CTriggerWar3 vt 槽1）=析构包装非 ctor（out-20261113140505-e0211i-c）。
- AND/OR 折叠+组合跳表：E-0211 增补P M①（任务书明示不重复采集）。
- 6f278820 挂接体零 +0x48/+0x64 写（增补S §4 负观察）。

空洞（本窗新投）：
1. FUN_6f0219f0 体级（EAX 隐传 tag→查表→返类型对象路径）——全库零体。
2. FUN_6f038b20 体级（类型门）——全库零体（仅调用站提及）。
3. FUN_6f038ad0 体级（6f02fb10 内对 &DAT_6fbb82d8 的前置调用，其 ECX/EDX 流出影响后续 6f0308c0 注册）——零体。
4. CAgentGenerator vtable 本体 VA（6f02fb10 汇编 mov imm32）与槽7 目标创建体——零覆盖。
5. 创建体揭示的实例构造（分配/vtable 装/ctor）→ boolexpr 实例 vtable 静态可达性 → vt+0x78 eval 入口。
6. P④：CTriggerWar3 ctor（+0x48/+0x64 双 CAgentPtr 单元默认值写方；挂接通路已排除）。

## 依赖

- REA 共享热桥（Ghidra 12.1.4，game127.snapshot 血缘）。
- 消费既有证据：E-0211 增补S/M/P、E-0231 班十八/十九/二十（Agile/Ipse 域）、E-0215（6f038b3a 在 proc 0x6f038b20 内的锚）、e0211i（vtable 族）。

## 纯取证范围（不负责）

trigger 事件源、action 执行、wait/sleep 调度、e0211w config/main 调用链；AND/OR 折叠与组合跳表不重复采集。不写行为代码、不启动游戏、不 attach、不用视觉识别/经验推断。

## 文件白名单（仅本窗新增）

- evidence/jobs/job-e0239-a-boolgen.json（+班2 视结果追加 job-e0239-b-*.json）
- evidence/raw/out-*-e0239-*.json（原文件名保留）
- evidence/summaries/e0239-boolgen.txt
- evidence/parsers/ev_booltype_20261116_extract.py（已建：raw 定点提取器）
- docs/evidence/e0239.md（新详情档）
- docs/EVIDENCE.md（索引一行）、docs/TRACKS.md（挂号一行）——短时串行编辑，登记前重读最新
- .zcode/plans/plan-ev-booltype-20261116.md（本档）

## 验证

- 本窗解析与结论对应关系：每个结论钉 raw 路径+evidence_id+VA；空结果/isError 不算证据。
- raw SHA-256 逐份登记。
- 索引格式专项：`cargo test -p war3 --test evidence_index_format`（修改 EVIDENCE.md 后必跑）。
- 不跑全仓 test/build，不跑其他窗口测试。

## 实际验证结果（收口回填，2026-11-16）

- **REA**：7 job（a-boolgen/b-vtread/c-genchain/d-slot7/e-igen/f-domobj/g-adfdomain）全 ok 零 isError；共享热桥 driver 35796 全程复用（未冷启未停车未抢切目标）；7 raw 全部入仓+SHA-256 逐份钉定（见摘要 §0）；每份 raw subject 断言=e04d1716…。
- **零桥**：三脚本（extract/vtread/colscan）+staging 脚本对同一 Game.dll 直读；And 链 E8 目标 7 站字节级自证与 Ghidra 汇编逐条一致（换位污染防线）；COL 扫结果与 e0211i S1 交叉对合（vt-1 槽定位+边界判定）；read_bytes 三处空返回（BSS 0x6fbb82d8/0x6fbb830c+未定义区 0x6f952338）以零桥直读替代或如实记空。
- **登记**：E-0239 两级登记完成——详情档 `docs/evidence/e0239.md`+自足摘要 `evidence/summaries/e0239-boolgen.txt`+EVIDENCE 索引行（235 条）+TR-BATTLE 挂号（范围行+挂号行）；e0211.md 勘误段（增补S 后）+e0231.md 班十八勘误注记+E-0211/E-0231 索引行增补 token 同步。
- **索引格式专项**：`cargo test -p war3 --test evidence_index_format` 提交前后各一轮 5/5 绿（中途一次红=本窗增补列 token 在括号内加「；」不断段致 61 字超限，即改 token 结构收口——根因在案）。
- **提交**：92c8acc9（24 件全本窗归属；E-0211 索引行与 TRACKS/e0211.md 混邻窗在途段，走「HEAD+本窗改动」hash-object 直写 index 外科 blob+裸 commit，staged diff 逐行核邻窗段零卷入；工作树残留=邻窗在途段留其窗提交）。
- **不宣称**：沿留①-⑥（0x6fbc5fb0 JASS 期写站/域对象借出体与 kind 写入/P④ ctor/P② P③ 运行期域/InstanceGenerator 其余三枚/CJassFunc 槽7 命名候选）静态未闭合，未做完整性宣称；零行为代码（未触 crates/构建配置/原版语料）。

