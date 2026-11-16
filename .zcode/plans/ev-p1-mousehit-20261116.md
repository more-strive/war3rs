# ev-p1-mousehit：前端鼠标命中与控件激活静态取证（E-0244）

- 日期：2026-11-16。窗口：取证窗（纯取证零行为代码）。独占前缀 `ev-p1-mousehit`。
- 目标：从已证物理鼠标事件分发入口（wndproc FUN_6f153710→掩码门 FUN_6f152d00→环 FUN_6f153650，E-0174 D7）追到页面/控件候选解析、命中游走、按下/捕获/拖出/释放/取消、激活与 fire 的真实调用链；以普通菜单按钮为首条完整路径；区分原版输入事件与宿主适配。
- 证据 ID：**E-0244**（E-0243 已被 ev-p2-initbase 前置认领——`evidence/parsers/ev-p2-initbase_scripts.py` 头注记在案，先认领保号）。
- 查库结论（不重复取证）：
  - 已证物理层：E-0174 D7（wndproc 20 行消息表/鼠标八键掩码门/SetCapture+DAT_6fbdaa34/双模式移动/位置缓存 FUN_6f153df0→DAT_6fbdab80/84/88/环压入 FUN_6f153650 五字段）。
  - 已证环读侧：E-0176④（驱动 FUN_6f059b00→弹记录→**事件分派体 FUN_6f05a310 switch(edx) case 0..0xd→case 体 14 址仅有地址清单**）。
  - 已证帧族键分发器：FUN_6f09b490 体在 e162a raw（键族 0x40040064/65+0x400500c8..cd+0x40060064..68 十五键；离场旗标 DAT_6fb662e8 双门；0x40060064 主臂=当前对象查询→slot21/键码查找 FUN_6f099b30(param+0x10)→slot21；**helper 体全未开**）。
  - 已证 glue 输入面：E-0164①/E-0170⑤（CInputObserver 单例 DAT_6fbb88e8←十三连装 FUN_6f09c680←FUN_6f09a430；15 键环）。
  - 已证控件原语：E-0169③（域A bit2 按下位=FUN_6f0bec20 命中 set/bit4 悬停=FUN_6f0beac0·bebeb10/bit1 active；域B bit7 0x80 焦点获取阻断门；**FUN_6f0bedf0=抬起/点击链 clear(8)(4)→高亮+焦点→槽59→FUN_6f0be3a0**）；E-0108④（Button 槽3 收 键 0x40060064 param∈{0x20,0x201} CMouseEvent→点击音→状态写；CButtonFrame ctor 自注册 0x40060064）。
  - 负边界（任务书已知+复核）：E-0101⑥（FUN_6f149710=键盘/焦点专用，鼠标不走）；E-0094⑤收口（槽19 真体 FUN_6f0be530=事件结构处理非点测）。
  - 空洞（本刀投查）：①FUN_6f05a310 case 体语义（记录 kind→鼠标事件合成、坐标来源、fire 目标）；②FUN_6f09b490 helper 族（FUN_6f099b30/b70/e00/980、FUN_6f09bb60..bd80/bdb0、FUN_6f0576f0、FUN_6f0cf660、FUN_6f0996a0）；③FUN_6f0bec20/bedf0/bedb0/beac0/beb10/be3a0 的 callers=命中游走体；④激活槽7 的鼠标侧调用位；⑤CMouseEvent 布局与 fire 目标对象。
- REA 依赖：共享桥 D:/tools/rea-snapshots/rea-job.mjs（驱动 pid 24588 热、队列 0 已核）；目标 Game.dll sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（本机已复算）。零切目标零停车。
- 资源依赖：e162a raw 零桥复用（FUN_6f09b490 体）；e0169/e0108/e0176 摘要在库。
- 实现范围：纯取证——jobs/raw/parsers/summaries ev-p1-mousehit*（raw 保原名）、docs/evidence/e0244.md、EVIDENCE 索引行、TRACKS TR-GLUE/TR-WIN 挂号。不改 crates、不动语料、不触他窗在途（objdb.rs 修改=他窗 dev-objdb-record-replace 在途，不碰）。
- 不负责：通用弹窗构造、键盘导航、世界单位选取、P2 移动命令、VariableEvent 开发面文件。
- 验收：探针断言全过+双跑同哈希；raw subject 逐份=Game.dll 锚；双层解析（content[].text JSON+normalized_result）；空/isError 不算证据；索引变更过 evidence_index_format。

## 收刀记录（2026-11-16）

- 证据 ID 定谳：**E-0244**（E-0243 当日被 ev-p0-pagebind 落库、E-0245 被 ev-p2-initbase 落库——本窗 E-0244 居中插入，索引计数 240→241）。
- REA 实投：**11 job / 11 raw**（jobs a..k，`evidence/jobs/job-ev-p1-mousehit-*.json`；raw 保 spool 原名入库）+零桥复用 E-0162 e162a raw（FUN_6f09b490 体只读）。全数 subject=Game.dll e04d1716… 断言。
- 核心交付（详情 docs/evidence/e0244.md，摘要 evidence/summaries/ev-p1-mousehit.txt）：
  1. 环读→事件合成：FUN_6f05a310 case 0..0xd 全臂（E-0176④ 地址清单收口）——按下/抬起=DAT_6fbb88f8 钮掩码置/清、移动=FUN_6f0598f0 视口钳制坐标、滚轮、钩子、状态清零；
  2. 投递原语 FUN_6f05ae90=侵入链 splice+注册序回调 consume-stop（候选优先序机制）+FUN_6f05c230 节点型预处理（AUEvtKeyDown 8/9/flags 0xb/0xe）；
  3. 路由器身份定谳：**CLayerInputObserver**（vtable 0x6f95a6ac 11 槽、槽3=FUN_6f09b490、AUKEYINPUTKEYCODE 键码注册表槽7/8；单例 DAT_6fbb88e8+输入状态域 88f4/88f8/8900/8904-8910）；
  4. 分发器全臂+查找链（模态键表 DAT_6fbb9dc0→7c→焦点 98→88→94）+**鼠标族目标三级优先 DAT_6fbb9d80→8c→90**；
  5. 控件接收面定谳：**CControl 槽14/15/16=FUN_6f0bec20/0x6f0bedf0/0x6f0bedb0（E-0169「原语」=槽位）**——按下门（使能 +0x1d4 bit0/接受钮 +0x1e0/未按住 +0x1dc）、点击门（同钮捕获校验+域B 门）→槽59→FUN_6f0be3a0 fire 0x40090064；CEditBox 族五类覆写、CSimpleFrame 槽14→10 坐标自测+槽15 逐钮子链、CFrame 槽10=+0x108 命中区门→FUN_6f0bd460 矩形谓词（rect +0x44..+0x54、点源 DAT_6fbb9e04/08）；
  6. 激活定谳：DAT_6fbb9d90 写站全集=槽7 体+拆除体；鼠标侧=c8 臂接管者激活+FUN_6f2ed9d0 自激活型；
  7. 普通菜单按钮首条完整路径（点→候选→门控→捕获/释放→激活→fire）+验收输入/预期（§3）。
- 未决沿留：①逐子树游走体（hover→DAT_6fbb9d90/7c 的通用循环体未定位；候选=屏级槽16/34 覆写带或 sink 链处理器）；②拖出/取消逐句；③DAT_6fbb9d8c 鼠标侧设置点；④CLayerInputObserver 表后 15 槽表归属；⑤CMouseEvent::vftable 类名；⑥0x40060064 对局带逐站。**链不闭合处如实登记，未造替代实现。**
- 验证：probe_ev_p1_mousehit.py **94/94 PASS 双跑同哈希**（摘要 sha256 `330c55c99bed50cada1019db1f6f808136f245e4330dc9f0b1d3e9c78d674f34`）；evidence_index_format 回归（提交前跑）；零行为代码、零 crates 改动、零语料改动。
- 产物清单：evidence/jobs/job-ev-p1-mousehit-{a..k}-*.json ×11、evidence/raw/out-*ev-p1-mousehit-*.json ×11、evidence/parsers/probe_ev_p1_mousehit.py、evidence/summaries/ev-p1-mousehit.txt、docs/evidence/e0244.md、EVIDENCE 索引行（E-0244+计数 241）、TRACKS TR-WIN 挂号行、本记录。
