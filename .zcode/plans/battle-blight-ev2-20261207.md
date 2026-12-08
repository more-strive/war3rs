# 任务记录：BLIGHT-EV2 纯取证窗（对局线 E-0278 blight 域沿留八件定谳，2026-12-07）

## 目标

把 docs/evidence/e0278.md「消费注记二（2026-12-07 JGAP-Q6-W，R152，提交 92a6e3e5）」沿留八件取证定谳，
交付落码契约给后续纯消费写码窗：

1. ① tile 核 FUN_6f473180 体（7 刷写站实参推导/逐格判式＝SetBlightLoc 格效果精确化接口）；
2. ② 行填两 callee 体 FUN_6f2332d0/FUN_6f2334f0（雾格 per-cell 值语义）；
3. ③ 0x6f1ce680 原点缩放（blight 域坐标变换面）；
4. ④ blight 域七字段语义与序列化环枚举序（SAVEGAME_PENDING 增行的捕获源/枚举序定谳）；
5. ⑤ 0x6fbb81e0 值定谳＋事件 0x4fb0000 消费域（布防 callback 0x6f472880 的事件面）；
6. ⑥ U3 视觉过渡与建造联动（blight 视觉面）＋jgap §Q5 归属勘误候选裁决
   （「0x6f4724ca∈FUN_6f472160」失准＝实属 FUN_6f472320 SetBlightPoint 核——本窗裁决归档）。

## 证据 ID / 查库命中（零重复取证）

- docs/evidence/e0278.md：面⑦（2026-11-18 班）＋增补（JGAP-EV 2026-12-06）＋消费注记二（R152）。
- evidence/summaries/jgap-ev-static.txt §Q5（786..839 行）：FUN_6f473110 序列化写体全档、
  FUN_6f473180 调用关系、0x6f473a70 调用面七站。
- docs/evidence/e0327.md：C8.1（SetBlightRect 128 对齐/0x6f0304f0 寻路位）＋U3＋A10（0x6f1ce680
  槽≥12 返 0 门——IsMaskedToPlayer 链）。
- docs/evidence/e0328.md：U-M12（产品近似 floor(v/128) 非原版判式；S4 线索＝SetBlightPoint
  +64/fmod128→地形角点 0x6f724e60＋[game+0x34] 网格原点/缩放 0x6f1ce680）＋增补一 item5
  （CRT BSS 九槽定谳：0x6fbb81d0..1e0=−1/0/1/2/3——0x6fbb81e0=(float)3 的在库先验）。
- E-0269（e0269.md）：FUN_6f02f3c0＝空间半径查询核（CProximityMap 域，深体沿留在案）——
  blight 布防七推形的宿主域归属，不重取深体。
- E-0309（e0309.md:474）：**0x4fb0000＝可破坏物分类掩码**（EnumItemsInRect 物品掩码 0x4f70000
  「对比可破坏物 0x4fb0000」直书）——⑤「事件 0x4fb0000」实为空间枚举分类掩码的互证基。
- 产品面：crates/war3/src/world_runtime/player_trig_geom/blight_core.rs（R152 落码，头部沿留清单
  与本窗八件一一对应）＋geom_region.rs（align_blight_coord/STEP/HALF_STEP）。

## 资源 / REA 依赖

- 目标：testdata/WarcraftIIIFrozenThrone/Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a（开工实测吻合）；War3.exe 487622df…（吻合）。
- 取证通道：零桥 capstone 探针 evidence/parsers/probe_e0278_blight_ev2_static.py →
  evidence/summaries/blight-ev2-static.txt（双跑同哈希）；函数边界＝线性解码到「其后无函数内
  直接转移目标的 ret/无条件 jmp」或 INT3 填充（probe_e0250e_cells.func_range 规则）。
- 桥通道（仅 ⑥b 归属裁决权威面）：node D:/tools/rea-snapshots/rea-job.mjs resolve_containing_
  procedure {0x6f4724ca, 0x6f472765, 0x6f472320, 0x6f472530}（开工实测桥热 pid=18936 队列 0）；
  raw/job 入 evidence/raw、evidence/jobs。
- HEAD=e094d30d（R154）；台账号按先落保号/后到让号。

## 文件面（本窗）

- docs/evidence/e0278.md（增补（BLIGHT-EV2）节；Q6 已收班＝面空闲）
- evidence/parsers/probe_e0278_blight_ev2_static.py（新）
- evidence/summaries/blight-ev2-static.txt（新）
- evidence/raw/…blight-ev2…json＋evidence/jobs/…json（桥 job，仅归属裁决）
- docs/EVIDENCE.md（E-0278 行增补 token，BLOBFILE 自 HEAD 字节构造）
- docs/TRACKS.md（TR-BATTLE 段，BLOBFILE 同法）
- .zcode/plans/battle-parity-ledger.md（R 号节，BLOBFILE 同法；工作区与 HEAD 均纯 LF）
- 本任务记录

## 未决项（开工登记）

- FUN_6f473180 体规模未知（0x6f473180..0x6f473a70 前≈0x8f0B，站级转录量较大）。
- blight 域 ctor／七字段写方、vt 0x6f9adca0 全槽表在库零覆盖＝探针 §F 新取。
- U3 视觉/建造联动：消费接口面级别取证（谁读 blight 格/谁刷地形贴图），不追进渲染深域。
- 0x6fbb81e0 在库先验=(float)3（e0328 增补一 item5）；本窗补引用站+初始化站一手字节。

## 实现范围

纯取证窗：零 crates/ 触碰、零 War3.exe 启动/attach、零运行期探针、不写行为代码；
不动他窗在途件（HUD-W6/Q8B-EV2/UANIM-EV5/JGAP-Q7-W/FXENV-U13-W 文件面清单见任务书）。

## 验证结果

- 零桥探针 evidence/parsers/probe_e0278_blight_ev2_static.py：**24/24 PASS**（裸跑检视 6 轮迭代：
  run1 初始化器十进制印形坑→hex 形修复；run2 push_context 回溯 0x800 不及→0x1000；K 字段
  正则寄存器集/空格两缺陷修复；B2 站 7 归属独立体 FUN_6f473a10 发现→断言改负观察；
  G vt 32→64 槽＋COL 解析→CEffectBlight RTTI 定谳；N 段工厂链/读侧两轮扩充）。
- 摘要 evidence/summaries/blight-ev2-static.txt：**213,613 B，sha256
  65051d91478609ff4af309d5b938308cc7498e3d69bee14cdfd359ffedfb34fb**，--write 落盘后
  --check 双跑同哈希逐字节一致（PASS=24 FAIL=0）。
- 桥 job evidence/jobs/job-e0278n-blight-ev2-contain.json：6 调用 42 ms 零 isError；
  raw evidence/raw/out-20261207143025-e0278n-blight-ev2-contain-tl8i.json（sha256
  096aa09b3661899fee37145f9d5495406933856684c0df1c7eeb1aed37a94ca7）；resolve×5 全
  found＝⑥b 权威通道与零桥字节面同判（0x6f4724ca→FUN_6f472320/0x6f472765→FUN_6f472530/
  0x6f473a5a→FUN_6f473a10＋两自反锚）。
- evidence_index_format 定向套件：收班时实跑（见下补记）。
- 纯取证窗无测试面：全量未跑（多窗口令 2026-12-05）；零 crates/ 触碰、零 War3.exe
  启动/attach、零运行期探针。

## 号位史

开工（HEAD=e094d30d 末节 R154）备认领 R155；班中 R155（Q8B-EV2 4b3aae5c）/R156（HUD-W6
2cc46520）/R157 三窗连落（UANIM-EV5 470295b5/FXENV-U13-W 3760c061/JGAP-Q7-W b1c497e9
三提交同号 R157＝台账竞速实录）——随后三班共享文档自修连落：UANIM-EV5 修复 f8a70517 占
R158（重放自基 3760c061 修 FXENV 段）、JGAP-Q7-W 修复 fd80977b 占 R159（重放自基 f8a70517
修己三件＋e0278.md 消费注记三号位勘正）。本窗两轮让号实取 **R160**（构造前重读 HEAD=
fd80977b 末节=159 核定；认领未落任何提交＝让号干净）。工作树 e0278.md 以 fd80977b blob
（含 Q7-W 勘正注记三）＋本窗 R160 节重建合成（CRLF 落盘，提交归一 LF）。

## 未决项（收班口径）

沿留＝FUN_6f231ea0 行窗表生成式逐项／0x6f41 两建造消费站（FUN_6f41cac0/0x6f41da8e）
深体／效果注册表派发站（FXENV E-0313 域）／FUN_6f473a10 死码候选裁决／esi≥3 支 ±384
世界重建逐项／格网 bit15 业务名（AND 0x8000 保留位）／FUN_6f472930 [+0x40] 清理路径
0x6fb59398 阈语义／InstanceGenerator create 槽族运行期派发。
