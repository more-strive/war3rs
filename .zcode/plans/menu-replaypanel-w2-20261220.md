# 任务记录：MENU-REPLAYPANEL-W2 可写刀「CReplayPanel 帧建主体消费面」消费落码（2026-12-20·menu 台账 R516·接替死窗）

## 目标

消费 E-0273 增补·MENU-MAPLIST10-EV（R512：FUN_6f397660＝CReplayPanel::slot9 帧建主体
329 条八段语义）×增补·MENU-MAPLIST11-EV（R515：slot9 钩调用契约＋创建路径＋观察者九臂
＋分态贴图原语）＝落 `glue::gameui::replay_panel` 纯模型层（钩契约常量组／装配序计划／
分派路由／创建路径与帧工厂契约／tick/速度标签/分态贴图纯函数），不接运行期（调度令：
运行期接线沿留不取）。纯消费，零新 REA job，零 War3.exe 启动/attach，零运行期探针，
零视觉判读，零取证新件。接替死窗：前身窗 sess_8e6d2235（MENU-CAMPFADE-W 续棒改派本面）
2026-12-20 02:20 本机额度停跑、零提交，留盘三码件＋任务记录草稿由本窗消化复核。

## 开工对账

- fetch 首试 TLS eof 瞬态（已知形态）→ ls-remote 核 origin/main；开工基点
  af129cd4d；**班中基点前移一笔**＝1df6cc11c（BATTLE-CTRLGROUP-W2·battle 台账 R580·
  触 EVIDENCE E-0328 行／tr-battle／battle 台账＝与本窗行级不相交，四共享档 blob 自新
  HEAD 现读重建）。
- ListSessions 现读：前身窗 sess_8e6d2235 status unknown、updatedAt 2026-12-19T18:20Z
  ＝本机 02:20（与死窗时刻吻合·留盘件 mtime 02:16–02:20）＝防复活撞车核毕；本窗
  sess_a5341c23；并行 battle 窗 sess_9cbaf036（其主刀已落库收班）。
- 台账末节现读 R515 → 取 **R516**（前身窗草稿自认 R516 零落库·menu 台账 R516 零占用；
  battle 台账 R516 为对局命名空间旧节非撞号）。
- 任务面消费核：tr-glue 可写刀行末 token「CReplayPanel 帧建主体消费面就绪（12-20 R515）
  」在档未标落码；`git log --all` 无 replay_panel 消费提交；crates 内 CReplayPanel 行为域
  仅三处静态登记（hudframes FDF 帧名／frame_slot14 RTTI 名串／UI_FACTORY_TABLE 注册行）
  ＝空洞成立。
- 前身窗留盘现读：?? `crates/war3/src/glue/gameui/replay_panel.rs`（24.0KB）＋
  ?? `crates/war3/src/glue/gameui/replay_panel/tests.rs`（6.2KB）＋
  ?? `crates/war3/tests/menu_replay_panel_e0273.rs`（12.5KB）＋M `glue/gameui.rs`
  ＋草稿 `.zcode/plans/menu-replaypanel-w-20261220.md`。**不盲信不推倒**：逐项对证据
  复核，对的保留、错的改、缺的补（修正笔见下）。
- 盘面他窗在途件（e0328/sdbhost20/ev42 证据件＋battle 台账 M＋仓根杂散件）零触碰零卷入；
  battle 面与本窗零交集（E-0273 行≠E-0328 行）。

## 证据 ID 与依赖（查库先行·全部在库引用·零重复取证）

- **E-0273 增补·MENU-MAPLIST10-EV**（R512）：摘要 `evidence/summaries/menu-maplist10-ev.txt`
  sha256 `08f6f772…fac097`（488/488）＋探针 `probe_menu_maplist10_ev.py`
  sha256 `43b82110…71b2e`。slot9 帧建主体八段（SEG0–SEG7 守恒 329）／四钮参数表／布点
  常量／ctor／事件码族／0x6f3bae40 速度标签刷新体。
- **E-0273 增补·MENU-MAPLIST11-EV**（R515）：摘要 `menu-maplist11-ev.txt` sha256
  `50bb933b…230a3`（376/376）＋探针 `probe_menu_maplist11_ev.py` sha256 `e42c1df3…bcdd`。
  slot9 钩契约（帧工厂五步序·站 0x6f09084d）／创建路径／注册表条目／观察者九臂／分态贴图
  原语／族覆写全表／缺省桩。
- 单源 join：`glue/gameui.rs::UI_FACTORY_TABLE` 既有 `SimpleReplayPanel`→0x6f348eb0 行
  （E-0193 族登记·不复制值·套件断言对合）；`tests/common::sha256`；E-0264 设范围／
  E-0338 双字段 setter／E-0213 在局门·互斥勾选框／E-0124 版本化名／E-0223 CSimpleTexture
  ctor／E-0070 锚点对／E-0111 置渲染文本／E-0231 速度分数读取体／e0246 加减速直调包装
  （0xa0084/0xa0085）＝既有 const join 面。
- Game.dll sha256 `e04d1716…0c3a`＝套件 S2 实跑身份门（语料在档·零 skip）。

## 实现范围（前身窗稿消化复核后的最终面）

1. **纯模型层** `glue/gameui/replay_panel.rs`＋lib 内建测 `replay_panel/tests.rs`（9/9）：
   - slot9 帧初装钩契约常量组（HOOK_SLOT／HOOK_DEFAULT_STUB 0x6f0b9650／HOOK_CALL_SITE
     0x6f09084d／HookArg 两栈参／零返回语义）。
   - 帧工厂五步序＋创建路径步骤表（FRAME_FACTORY／FACTORY_FINDER 0x6f090e90／
     FACTORY_APPLY_DISPATCH／CREATION_GATE·creation_gate_open 纯门／LAZY_PROXY＋
     PROXY_NAME_LOOKUP＋PROXY_REGISTRY_TABLE／REGISTRY_ENTRY／FACTORY_WRAPPER→
     PANEL_CTOR／CCMD_BAR_SLOT_OFF／PANEL_GETTER）。
   - 装配序计划 SEG_PLAN 八段守恒 329＋build_plan（查不得空计划返 0 支·互斥勾选框
     ebx/!ebx 显式输入）＋BUTTON_SPECS 四钮全表＋button_pos＋build_outcome。
   - 观察者九臂 OBSERVER_ARMS＋dispatch_index（u32 wrapping 界检·0xe0068=Default）＋
     observer_route＋事件码族＋字段偏移族。
   - tick_hms／speed_label／state_texture_plan 纯函数＋族覆写全表（SUBSTANTIVE_OVERRIDES
     11 行＋TRIVIAL_OVERRIDES 3 行）。
   - **零执行面**：不建帧、不转发事件、不做装配步骤执行；运行期接线沿留不取。
2. **集成套件** `tests/menu_replay_panel_e0273.rs`（5/5）：S1 摘要/探针身份钉｜S2
   Game.dll 字节锚（两体 sha／注册表三元组／缺省桩八字节／ctor 站 rel32／跳表值域）｜
   S3/S4 模型↔摘要 needle 42 条｜S5 纯函数向量。
3. `glue/gameui.rs`：挂 `pub mod replay_panel;`＋doc 行（前身窗稿保留）。

## 修正笔（前身窗留盘稿逐项对证据复核产出·零钉值改动·全检查侧/装配侧）

1. S3 needle `CReplayPanel锛[0x6f397660…`＝`锛` mojibake（全角等号 GBK 伪影）→摘要原形
   「CReplayPanel＝[0x6f397660,0x6f397b5e) ret_cc2 n=329」。
2. S4「返 0＝帧->vt[2](1) 析构·xor eax·ret 4」→摘要原形「返 0→…」（摘要 ⑤ 行）。
3. S4「门空返 0＝零重试」→摘要原句「门空返 0＝帧工厂即刻析构返 NULL·惰建代理透传 NULL·
   CCommandBar 存 NULL·零重试」。
4. S4「[CCommandBar+0x15c]＝帧或 NULL」→半角＝摘要原形。
5. `tests.rs` `use super::replay_panel` E0432 自引用→`use crate::glue::gameui::replay_panel
   as rp`（前身窗未跑过 lib 测即死＝红潜伏）。
6. `replay_panel.rs` unused import `super::UI_FACTORY_TABLE` 撤（join 走 factory_by_name）。
7. 补 `FACTORY_FINDER`／`PROXY_NAME_LOOKUP`／`PROXY_REGISTRY_TABLE` 三常量（证据档命名·
   前身窗缺）＋StatusbarRange duration_ms 语义名读码推断标注＋Icon 族六类名 doc。
8. 复核通过保留面：四钮 12 字段／覆写 14 体（含平凡 3 体址＝e0273.md MAPLIST11 节机读）/
   九臂 callee／两体 sha／缺省桩字节全表机读对拍零漂移。

## 验证结果（聚焦口径·全量未跑〔多窗口令〕）

- 新套件 `cargo test --workspace --test menu_replay_panel_e0273`＝**5 passed 0 failed**
  （rustfmt 后复跑亦绿；日志 .local/replaypanel_w2/test_suite2.log）。
- lib `cargo test --workspace --lib replay_panel`＝**9 passed 0 failed**。
- 同域回归四套 **52/0**：gameui_cine_state_e0246v 13·gameui_vt3_dispatch_e0246w 11·
  menu_cscreens_e0273 5·glue_cases_e0144 23。
- `cargo check -p war3 --lib` EXIT 0 零警告（修正 unused import 后）。
- rustfmt 触及件 CLEAN（三叶件 --write 后 gameui.rs 整树 --check 零 diff）。
- `cargo test --workspace --test evidence_index_format`＝**6 passed 0 failed**（E-0273 行
  token 后·盘面含他窗在途 E-0328 行编辑共存）。
- 环境既有破编译登记＝`jass_trigger_e0211` E0046（NativeBridge 缺 intern_string/
  runtime_string_text·Codex 提交 12dc79721 trait 增项未跟上·非本面零代修·`--all-targets`
  才触·定向套件不受阻）。
- 环境：lib 内建测首跑 TEMP 根直写风险未触发（9/9 直绿）。

## 未决项（登记移交·R517 起按需域窗）

- 承 R515 沿留原编号不自取：①实质覆写 11 体逐体 SEQ（InfoPanel 族 9·Icon 族 6 类共享体
  dw6 身份）＝②观察者事件递送形（event 结构 [event+8] 码源上游·E-0102 域）＝③惰建代理
  产物类身份逐类建帧语义（E-0193 未决②）＝④宿主未解 8 站（非白名单序言形）带界＝
  ⑤R512 未决③⑤运行期余面（vt[27] 已静态闭合）。
- 本刀显式不建模：SEG0 EH/GS 序言（工程面）；装配步骤运行期执行；CCommandBar 惰建时机/
  tick 墙钟源（运行期接线）；ArmKind 臂名＝读码推断（机读 callee 站为准）；x87 扩展精度
  中间态（tick_hms f32 位型承载·向量用非边界值）。

## 账目

- docs/evidence/e0273.md（消费注记六·BLOBFILE 自 HEAD blob 纯 LF 尾追加·显式 --base）。
- .zcode/plans/menu-parity-ledger.md（R516 节·同款）。
- docs/tracks/tr-glue.md（可写刀行末 token 改「已落码」＋前沿 R516 置顶·动态锚首条前沿行
  1:1 前插·五段结构化恒等断言）。
- docs/EVIDENCE.md（E-0273 行开发列尾 token「；CReplayPanel 帧建主体模型层（R516）」＋
  增补列尾 token「；REPLAYPANEL 落码（12-20 R516）」·整格 70/158≤100/160·单段 23/19/26
  与 26≤45/50·混合行尾档行级字节替换·该行 CRLF 终止保留·CR 397 守恒·恰一行差）。
- crates 四件：glue/gameui.rs＋新三件 replay_panel.rs／replay_panel/tests.rs／
  tests/menu_replay_panel_e0273.rs。
- 任务记录 .zcode/plans/menu-replaypanel-w2-20261220.md（本件·前身窗草稿
  menu-replaypanel-w-20261220.md 内容核实后并入·草稿件删除）。
- 工作件留 .local/replaypanel_w2/（needle checker／ev 节抽取／fmt·check·test 日志／
  blob 构造件）不入仓。

## 调度检索锚

本刀按提交哈希（本提交）或台账 R516 节「可写刀「CReplayPanel 帧建主体消费面」就此闭合」
句核落库。落库即收班不自任接续〔落库即补位制〕。
