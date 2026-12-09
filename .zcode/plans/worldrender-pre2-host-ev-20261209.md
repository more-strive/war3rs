# 任务记录：worldrender PRE2-HOST-EV 对局单位 PRE2 挂载与已应用偏好取证（2026-12-09）

## 目标

补齐 E-0326 未决② 的证据面：对局（P2）模型路径的 PRE2 发射器挂载契约与粒子密度偏好生效契约，交付可独立写码窗消费的接口表与取证向量。本窗为纯取证窗，`crates/` 只读、零 REA job 预算（空洞先零桥 PE 静态补足）。

## 证据 ID（消费面）

- E-0326：C1–C5、未决②（本窗主目标）、增补一⑥⑦（密度四档/写链/RIBB 零消费）、消费注记三/四（apply_particles_pref 已落码头面；菜单背景时机接 window）。
- E-0235：事实②③④⑤（PRE2 171B 尾/节点走查/模拟步进/排序网格）、事实㉑（doc 十节 id 表带 PRE2×0x210→+0x4c18）、事实㉙（aq：PRE2 安装链 13e0f0←e790←1260c0；fa50 三 caller；ece0 角度臂）、事实㉜（1260c0=doc 逐帧更新编排体，caller=1261d0，e790 每帧执行）、事实㉟（139620 绘制走查器+19dff0+198c00）。
- E-0336：创建漏斗 FUN_6f630f20 四注册臂/门序；UANIM-EV5/EV6 创建站。
- E-0272 刀二：FUN_6f28c880 OK 11 对差异检测（+0x248↔0x0b）；增补·未决①销案（E-0289⑤ 装载只视觉刷新）。
- E-0127：pref 0x0b 分支四档真值+FUN_6f76f700 四连；装载/批量/对局三路径（FUN_6f023240/FUN_6f026df0/FUN_6f38e650——批量含 0xb、对局重应用不含 0xb）。
- E-0175：E1 50 站/20 宿主表（FUN_6f028c880 glue 批量 10 站含 0xb）；未决⑥（FUN_6f028c880 与 FUN_6f026df0 两批量点触发时机）——本窗攻击面。
- E-0289：事实⑤ FUN_6f295030 装载主体（0xb 只 FUN_6f0b41a0 视觉刷新）。
- E-0326 消费注记四：菜单侧 BackgroundParticlesPref 状态机（开局批量应用触发点未闭→产品维持 1.0f）。

## 已知空洞（本窗取证面）

1. FUN_6f1261d0 上游调用链（1261d0←12a370←128270←{12a3c0,12aa50}，来自 e0234h raw 的 backward 图尾）——库内零登记；需钉：每实体 doc 属主、多实体共享同 MDX 时的实例隔离、帧更新驱动站、重建挂载、释放站。
2. db20 走查器 PRE2 分支归属冲突：E-0326 事实③（0x6f77dc56=PRE2 分支，采样 KP2+0x19f390）vs E-0235 aq 事实㉙（db20 case4..7=SNEM/ATCH/PREM/EVTS，PRE2/CLID/RIBB 落 default）——需字节级裁决，错方登记勘误候选。
3. E-0175 未决⑥：FUN_6f028c880/FUN_6f026df0 两批量点触发时机——找 callers 静态闭合或登记未决。
4. 对局单位 MDX PRE2 语料锚：至少一份单位 MDX 的 PRE2 字段+生效归档（语料普查 PRE2 1195/3381 档在 E-0235，无逐档字段锚）。

## 资源与工具依赖

- 零桥：`evidence/parsers/probe_e0322_pre2_particles.py` PE+Capstone 模板复用；新探针 `evidence/parsers/probe_e0326w_pre2_host.py`。
- 语料：`probe_e0130_mpq_effective.py` 的 `Arch` 独立 MPQ 读体复用（覆盖序 War3Patch→War3xLocal→War3x→war3）。
- 临时日志：`.local/worldrender-pre2-host-ev-20261209/`。

## 验收输入与预期

- 摘要双跑同哈希；至少涵盖：同模型双实例隔离、无 PRE2 模型、重建、已应用与从未应用、OK 与取消可证输入及期望值。
- 单位 MDX PRE2 字段锚 ≥1（路径+归档+sha256+171B 尾逐字段）。
- 密度链：暂存（控件+0x248）/已应用（偏好缓存）/全局生效（0x6fb689ec）三分，初始 1.0f、确认差异、进对局交接边界（FUN_6f38e650 不含 0xb）。
- 登记后跑 `cargo test -p war3 --test evidence_index_format`。

## 实现范围

仅：本任务记录、`evidence/parsers/probe_e0326w_pre2_host.py`、`evidence/summaries/e0326w-pre2-host.txt`、`docs/evidence/e0326.md` 增补、`docs/EVIDENCE.md` E-0326 行、`docs/TRACKS.md` 台账索引行、渲染台账新节、可能的勘误候选注记（e0235.md 尾注记按归属窗惯例本窗只登记候选不改其正文）。`crates/` 零触碰。

## 未决项

- 收尾登记（本窗新沿留，详 e0326.md 增补二「未决更新」）：④ db20 kind 字节（节点 `+0xb0`）写站与值映射（全 .text 零直写＝块拷贝嫌疑；下一向量=节点带构造/memcpy 站）；⑤ 渲染对象销毁/池回收站与 init 克隆（132190）vs 更新重建（13e0f0）两写站时序分工；⑥ dt 生产方（`[ctx0+0x9c]+idx*0x8c+0x88` 写站）与初始化回调注册带 `FUN_6f05df90` 体级语义（批量点精确触发时机）；⑦ PRE2 纹理源精确施加站（安装体尾 `FUN_6f1a1310`/`FUN_6f19ef80` 两站与 TEXS/replaceable 绑定）。
- 勘误候选两笔（归属窗核定）：E-0235 aq 事实㉙「case5=ATCH／PRE2/CLID/RIBB 落 default」→case5=PRE2；E-0175 E1「FUN_6f028c880」→`FUN_6f28c880`（0x6f028c880 未映射）。

## 实现范围（收尾核对）

实际触碰：本任务记录、`evidence/parsers/probe_e0326w_pre2_host.py`（新）、`evidence/summaries/e0326w-pre2-host.txt`（新）、`docs/evidence/e0326.md`（增补二 +76 行）、`docs/EVIDENCE.md`（E-0326 行两 token）、`docs/TRACKS.md`（台账索引世界渲染行两处）、`.zcode/plans/worldrender-parity-ledger.md`（w44 第㉟轮节 +12 行）。`crates/` 零触碰。他窗在途件（battle-parity-ledger.md M／lmjoin_summary.rs／teamsetup_ui.rs／editbox.rs／text.rs／e0287d* 未跟踪件）零触碰零卷入。

## 验证结果

- 探针 `evidence/parsers/probe_e0326w_pre2_host.py`（sha256 `d47941e790ce3c3df1e70b1981c7bcbcae33436413a9a9fd00d3dfdad8b43077`）：**PASS=167 / FAIL=0，EXIT=0**；双跑逐位同哈希 `fefb621b977e4660974815029f0f707601e87555f7701ad6dbd1dd21ded6154c`（探针 stdout CRLF 形；摘要入库 LF 形 sha256 `cc454337a518764710f5089c1c44168b699d5340fb80fe8691f0ec6b9961ece2`＝eol 归一后差量）。
- `cargo test -p war3 --test evidence_index_format`：**5 passed; 0 failed**（表结构/行序/列上限〔标题56·开发45·增补50〕/链接四组断言全绿，改后 EVIDENCE 实跑）。
- 全量未跑（多窗口令 2026-12-05）。
- 共享档提交形：四件全部从 HEAD 字节构造本窗增量 blob（EVIDENCE/TRACKS CRLF 守恒 394/394·262/262、e0326.md LF、台账 LF 零 CR；blob 与盘面归一字节互验全 True），经 `window_stage.py commit` `路径=blob文件` 通道入库。
