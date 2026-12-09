# HUD-EV10-W 对局线纯消费写码窗（对局台账 R211；HUD-W12 班序）

开窗 HEAD=b2c393d7（任务书示基 cb05b337，其上已落菜单线 b2c393d7——本窗文件面零冲突）。任务书示号 R211，开工实读 HEAD 台账末节=R210、R211 全库零认领 ⇒ 认领 **R211**。目标二进制双匹配：War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`（testdata\WarcraftIIIFrozenThrone 逐跑 sha256 核）。

## 目标

逐件消费 `docs/evidence/e0333.md` 增补（HUD-EV10，R210，提交 cb05b337）落码契约 **C-EV10-1..6 六件全量**，验收项 emu E1.1–E1.3/E2/E3/S2/S5/E6/S6/S7 随条落实：

- **C-EV10-1**（frame_slot14.rs 精化）：层槽六域布局＋入队无序降序稳定＋扩容 +8／缩容 −8＋粒度规则（gran==0 时向下取 2 的幂、≥0x40 封顶写回、块容量 roundup）。验收 emu E1.1–E1.3。
- **C-EV10-2**（frame_slot14.rs）：出队 FUN_6f0b8a80 全链＋布防/注销八站表＋调度 id↔事件键映射＋层 4 汇总旗。验收 emu E2/E3＋静态 S2。
- **C-EV10-3**（frame_slot14.rs）：八回调遍历消费体（合成事件键与类虚表、首非零断链、sete 返 !handled、树走查存档/捕获帧记帐、拖拽臂门、帧侧进出层与 slot25/26 成对；K21 15 字节 thunk 翻面）。验收 emu E4＋静态 S3。
- **C-EV10-4**（minimap/draw.rs 基矩阵修面）：真矩阵源 FUN_6f0e3a00/6f0e3910 读设备基 A/投影影子（站 0x6f3a32ba/32c5）；movaps/movups 六对＝恒等初值存储半；捕获-恢复站 0x6f3a34a5/34aa/34b0；逐点状态块 pass1/pass2 站表（K19/K20 随窗翻面，产品 ACCUM_SITES/基矩阵语义按定谳修）。验收静态 S5＋emu E6。
- **C-EV10-5**（宿主矩形登记面，落 frame_chain.rs＝「顶中」模型现居地）：屏上锚＝0x6f34ac85 锚 2(上右)↔CGameUI+0xb4 锚 2(上右) 偏移 (0,0) 立即布局（「顶中」证否——勘正产品既有「顶中」模型）；CFramePointRelative 九点表与三臂解析；父挂接 FUN_6f0bd750＝锚 0/8 偏移 (0,0) 填满；布局链 0x6fb6641c/0x6fb66420/0x6f0bd280。验收静态 S6。
- **C-EV10-6**（panel_ctrl.rs 零行为登记）：255B 无字符串复核维持机制名（静态 S7 验收）。

## 证据 ID 与依赖

- 主证：E-0333 增补（HUD-EV10）节（e0333.md L826–905）＋`evidence/summaries/e0333k-hud-ev10-static.txt`（221/221；LF sha256 `0d8f242ef9dc717dbfe5de21df1aeb838a43b4ac6674945221a721f92dff571a`）＋`evidence/summaries/e0333k-hud-ev10-emu.txt`（43/43；LF sha256 `3bc465178defc34b4af53cc79240bf308e1d9148d53d216de366e6ea24a0996a`）。
- 查库命中即引（零重复取证）：E-0254/E-0268/E-0295/E-0304（基 A 设备槽链）、E-0164/E-0170⑤（十三安装器键域）、E-0313 FHDRV-EV5④（0.8/0.6 互逆常数）、E-0264（锚原语 347 站）、EV7⑥/EV8⑤/EV9 沿留原文。
- 零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读。

## 文件面

- `crates/war3/src/game_hud/frame_slot14.rs`（C-EV10-1/2/3；含 K21 翻面与树走查捕获帧记帐精化）
- `crates/war3/src/game_hud/minimap/draw.rs`（C-EV10-4；K19 翻面）
- `crates/war3/src/game_hud/frame_chain.rs`（C-EV10-5——契约未指名文件，「顶中」模型现居地＝任务书明令「先读现状再按契约改」的勘正面）
- `crates/war3/src/game_hud/panel_ctrl.rs`（C-EV10-6）
- 新套件 `crates/war3/tests/battle_hud_e0333k.rs`
- 共享档：`docs/evidence/e0333.md`（消费注记十二）＋`docs/EVIDENCE.md`（E-0333 行开发列 token）＋`docs/TRACKS.md`（TR-BATTLE 链头 R211 段）＋`.zcode/plans/battle-parity-ledger.md`（R211 节）——后三件 BLOBFILE 自提交时 HEAD 字节构造（工作树 M＝陈旧基删除形零触碰）；e0333.md 工作树开工时零他窗增量＝直列追加、提交前复核。

## 他窗在途件（零触碰零卷入）

crates/war3/src/menuflow/**、glue/{maplist,teamsetup,evtrt}/**、menuflow/lan/**、docs/evidence/{e0278,e0325,e0300,e0279,e0280,e0336}.md、menu/audio/渲染台账、evidence/parsers/{e0325f*,probe_e0325f*}、.zcode/plans/menu-chat-layout-ev2-20261209.md。

## 未决项

- FUN_6f0ba100 体条数两读并存：EV9 e0333j 形 n=52／EV10 e0333k S3.42 形 n=34（sha16 异）＝边界判据差异，勘误候选归归属窗（本窗两读并存不互删）。
- [0x6fbba120] 缺省锚点值运行期初值（镜像 0.0＝.data 未初始化区）＝显式输入域沿留。
- 布防八调度 id（1/8/9/0xa/0xb/0xc/0xe/0x10）业务名、帧侧进出层 8 宿主（0x6f0bb2a0 等）业务语义、FUN_6f0b8980 摘子对象体级、cursor_info[8..10] 与内层四目标深体、FUN_6f3655d0 cls1 重试域深体＝EV10 移交清单维持。
- 层槽「提交」域更新规则的界内细化（gran 非 8 整除、缩容抖动窗）＝E1 摘要未钉边，模型按 E1.3 末态与对称缩容承载、未钉边显式注记。
- 鼠标拷贝 0x34B 全块逐字节＝E4.8 emu 在档（fixture 源事件非摘要载荷），产品面登记变换规则与头部布局、全块位型沿 emu 权威。

## 实现范围（定稿）

- C-EV10-1/2/3＝frame_slot14.rs：[`LAYER_SLOT_DOMAINS`] 六域＋`LayerSlotState`（enqueue 无序降序稳定/扩容带/粒度写回/remove_at 缩容对称）＋[`SimpleTopState`]/[`layer_dequeue`] 出队全链＋[`layer_activate`]/[`layer_deactivate`] 布防注销（含层 4 汇总旗）＋[`LAYER_ARM_STATIONS`]/[`LAYER_ARM_STATION_SITES`] 八站表＋[`SCHEDULER_INSTALLERS`] 十三安装器 id↔键＋[`scheduler_key_for_id`]＋[`LAYER_CALLBACKS`] 八回调规范＋[`synth_char_event`]/[`synth_key_event`]/[`mouse_copy_event`]（头域重建＝E4.8 逐域定谳，非平拷）＋[`layer_traverse`]/[`capture_arm_step`]/[`drag_release_step`]＋[`tree_walk`] 捕获帧记帐精化（E4.9–E4.11：同帧零通知/未命中清零/slot23）＋帧侧 [`frame_enter_layer`]/[`frame_leave_layer`]/[`FrameLayerBits`]＋slot25/26/关停体/K21 15 字节 thunk 翻面。
- C-EV10-4＝minimap/draw.rs：K19 翻面（模块注记＋[`basis_identity_init`] 注记＋[`BASIS_TRUE_SOURCE`]）＋[`BASIS_IDENTITY_PAIRS`] 六对存储半＋真源/链后/捕获-恢复/地面多边形站表＋设备链钉（单例/虚表槽 19·20·21/ctx 域/四核/四 thunk）＋K20 站表 20 站＋读写 thunk 站表＋逐点状态块 pass1/pass2 补站＋写/读 thunk 字节钉。产品 ACCUM_SITES/点管线零行为变化（S5.22 与既有站点全等）。
- C-EV10-5＝frame_chain.rs：锚点九点表（[`ANCHOR_NAMES`]/[`ANCHOR_INDEX_X`]/[`ANCHOR_INDEX_Y`]）＋三臂解析 [`anchor_point`]（翻转归一/越界 None＝缺省槽显式输入域；x87 80 位单舍入臂＝位型权威 emu E5.1 在档、产品 f32 逐站形沿留显式）＋CFramePointRelative 类族/ctor/四槽＋父挂接/布局链/以名建帧/CGameUI ctor 槽位与锚表计数＋[`RESOURCE_BAR_ANCHOR_SITE`] 顶右钉定站。「顶中」模型勘正＝模块注记/`resource_bar_default_rect` 注记/`DEFAULT_LOADER_NO_ANCHOR_NOTE` 文本三处翻面。
- C-EV10-6＝panel_ctrl.rs：[`EV10_STRING_FREE_NOTE`]＋两 dword 引用站＋下函数序言站＋宿主数据区引用数 29＋模块头「254B」陈旧 extent 改 255B。零行为。
- 新套件 tests/battle_hud_e0333k.rs（1045 行→rustfmt 后 1060 行；11 测）＋既有 e0333h 旧向量一处随证翻面（h6：旧断「父挂接/走查域＝沿留」→断「EV10 定谳闭合＝右上角钉定」）。

## 验证结果（实际输出；隔离树——主目录 lib 被他窗 menu 在途件破译，按多窗纪律不代修；全量未跑——多窗口令 2026-12-05）

- `cargo test --workspace --test battle_hud_e0333k`＝**11 passed; 0 failed** EXIT=0（`.local/hud-ev10-w-logs/test-e0333k-r3.txt`；r1 4 自纠＋r2 3 自纠实录见上）。
- 同域回归 **24 套件 295/0**（`.local/hud-ev10-w-logs/test-regressions-r2.txt` 23 套件 269/0＋`test-e0333h-r4.txt` e0333h 26/26 重跑＝h6 旧向量按证翻面后绿；首跑 r1 LNK1104 后 e0333h FAIL＝旧向量非链锁，`--no-run` 循环一轮收敛实录 `.local/hud-ev10-w-logs/no-run-loop-1.txt`）。
- `cargo check -p war3 --all-targets`＝EXIT=0、0 error（`.local/hud-ev10-w-logs/check-war3-all-targets.txt`；168 warnings 全为他窗在途面/既有基，触及面零新告警 grep 复核）。
- rustfmt：触及六件 `--edition 2021 --check` 全过（frame_slot14.rs CRLF 检出形被 rustfmt 翻 LF，按行尾守卫恢复 CRLF 后复验 OK）。
- evidence_index_format：见台账 R211 节（EVIDENCE.md 增量落档后隔离树实跑）。

## 未决项（维持/新增）
