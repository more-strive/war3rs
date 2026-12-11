# SP-STATION-W：tr-prefs 第二站单人/自定义游戏屏族纯消费写码窗（菜单台账 R195，2026-12-11）

## 1. 目标

任务书＝prefs/菜单线纯消费写码窗：消费 E-0287（TeamColorMenu/LoadingPlayerSlot/MinimapImage 三屏
slot55 对表＋屏 22 玩家槽带）与 E-0277（TeamSetup·PlayerSlot 屏族 handler 语义/装载序＋QuickReplay
入场链等），对账定剩余缺口面，仅对证据闭合项落码；交接不闭合处登记未决项，不写猜测回退。

## 2. 号位与基点

- 开工 HEAD `26e21a33`；班中前移 `351d8467`（MENU-EV18 R194 落库）→`f382c4e7`（AUDIO-W5R 落库）。
- 台账号位：开窗时盘面末节 R194 尚在 MENU-EV18 在途（HEAD 止于 R193），本窗按「现读为准顺延、与在途
  窗错开」预取 R195；R194 落库后 HEAD 末节＝R194，**实取 R195 无跳号**（任务书快照「R193 MENU-FOCUS7
  已收」已过时）。
- 基准哈希动前 sha256sum 实跑一致：War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`。
- 零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读。

## 3. 证据 ID 与资源 / REA 依赖

查库先行（全部在库，零重投）：

- `docs/evidence/e0287.md` 事实①–④（三屏 slot55 对表）＋事实⑤–⑲（屏 22 槽带，R149/R155/R156 已消费）。
- `docs/evidence/e0277.md` 事实①（QuickReplay 模态创建族）＋事实②（TeamSetup/PlayerSlot handler 与装载序）。
- `docs/evidence/e0321.md` 增补 Q3（`FUN_6f29eac0` TeamColorMenu 弹窗几何公式与翻向门）。
- `docs/evidence/e0169.md` 事实⑦（`CListBoxWar3` ctor 缺省 `+0x230=0.02f`／`+0x200..0x20c=0.013125f`）。
- `docs/evidence/e0338.md` G3-3（`FUN_6f2c3160`＝Skirmish Play 时地图元数据预载：TeamSetup 委托注册＋
  行创建＋`FUN_6f29d270` 逐槽填充发生点）。
- 在库 raw（零桥复读，非新取证；钉值口径＝LF 归一 sha256——`e0287c` 盘面为 autocrlf CRLF 检出形）：
  - `evidence/raw/out-20261118234802-e0287c-pseudo-singles-hrh4.json`
    LF 归一 sha256 `76c4cf99f11de220ee47fcd859f4e76b01ec171919d8b0da35283cb21a67d7c6`（44,938 B；
    盘面 CRLF 形 45,407 B／sha256 `613e5638…5014ec`）——`FUN_6f290fb0` 全体：
    `in_ECX[0x8c]=0x3c54fdf4`／`[0x8d]=0`／`[0x80..0x83]=0x3c03126f`×4／`[0x84]=1`／`[0x85]=1`。
  - `evidence/raw/out-20261116154217-ev-p1-mousehit-i-bases-uxi2.json`
    sha256 `c6761f161fe93553ac3e81d2c54ce96c0a1b8a0f56db0cf5ec258fd15d99d07b`（188,422 B）——
    `FUN_6f29eac0` 全体：`local_4c = [this+0x208] + [this+0x200] + [this+0x230]·n + [this+0x234]·n + 0.0025`。

## 4. 对账定谳（开工三步）

① **E-0287 事实⑤–⑲**：已由 R149（`fdf::slot55::loading_band`）／R155（`loading_band_fill` 等
C-E0287B-1..7）／R156（沿留③④）全量消费——不重复落码。

② **E-0287 事实①–④**：已由提交 `eee4c907`（2026-11-19，D1 全绿收口）消费——
`glue/screenmgr/screens.rs` 处置表 21/22/23=`Slot55Verified`＋`screenmgr_closure_e0008.rs` 钉 slot55 VA 与
注册面计数；**档内无消费注记**（本窗补记＝消费注记三）。其中**事实② 的浮点域未消费**：

- `CTeamColorMenu`（屏 21）槽55 写站：`+0x230=0x3c54fdf4`、`+0x234=0`、`+0x200/204/208/20c=0x3c03126f`×4。
- 位型机械解码：`0x3c54fdf4`＝f32 **0.013**（证据档标签「0.0128f」为笔误——0.0128 的位型是 `0x3c51b717`
  ⇒ **勘误候选**）；`0x3c03126f`＝f32 0.008。
- `FUN_6f29eac0` 高度式读的正是这些字段：`H = [+0x208]+[+0x200]+[+0x230]·n+[+0x234]·n+0.0025`
  ＝ `0.008+0.008+0.013·n+0.0025`。
- 产品现状（R132 `b58a82ab` 落码）`menuflow/lan/teamsetup_ui.rs`：条目高 `0.020`、内边距 `0.006`、
  行高 `.max(16.0)` 下限 ⇒ `H = 0.0145+0.020·n`。`0.020` 是**基类** `CListBoxWar3` ctor 缺省行高
  （E-0169⑦），非派生类覆写；`0.006` 无证据出处。12 项队色弹窗：产品 0.2545 UI（254px@600p）vs
  原版 0.1745 UI（174px）。
- 结论＝**证据闭合＋产品偏离** ⇒ 本刀唯一行为面。

③ **E-0277**：事实②（handler 语义/装载序）w26 落 `glue/teamsetup`，M-MISC-W2／M20／R132 续消费；
事实①（QuickReplay）w26 落 `glue/qrmodal`＋evtrt MM case8（显式门输入）；事实③–⑦ 注记级/模块级在库。
**未发现可落码的未消费闭合项**——降级为登记（沿留处置见 `docs/evidence/e0277.md` 消费注记二）。

**menuflow 现状（单人站→自定义游戏屏族）**：

- 屏 5 Skirmish：地图列表／地图信息／高级选项 7 对控件与面板切换在库（E-0316/E-0317/E-0321 C1）。
- Skirmish Play（case 0xb）：地图门→装载请求→`play_handoff`＝世界交接首个生产调用点，已在库
  （E-0229 消费注记二，2026-12-04）——**交接形无需补承**（R185 补的是屏 11 第二调用点）。
- TeamSetup 行：E-0338 G3-3 定谳其委托注册＋行创建＋逐槽填充发生在 **Play 时刻** `FUN_6f2c3160`；
  产品侧 `game_session/loadchain.rs::metadata_preload` 为结构模型。屏 5 浏览期无槽位面板**不据此断言为
  缺口**（浏览期是否另有行创建触发站＝`FUN_6f29a520` 全 caller 普查未做，沿留）。

## 5. 实现范围

1. `crates/war3/src/glue/teamsetup.rs`（根，E-0321 增补段旁）：`FN_TEAMCOLOR_MENU_SLOT55`、`CTeamColorMenu`
   槽55 浮点域写站表 `TEAMCOLOR_MENU_SLOT55_FLOAT_WRITES`（八行，raw 赋值序）＋四常量（条目高/间距/
   两内缩域，位型构造）＋纯核 `teamcolor_menu_height_ui(n)`（高度式 f32 左结合顺序求值）。
2. `crates/war3/src/menuflow/lan/teamsetup_ui.rs`＋`teamsetup_ui/popup.rs`：删工程常量
   `POPUP_ITEM_HEIGHT_UI=0.020`／`POPUP_PAD_UI=0.006`，弹窗纵向几何换接证据常量与纯核（去 `.max(16.0)`
   行高下限——该下限会把 13px 顶回 16px）；横向内缩改名为 `POPUP_PAD_X_UI=0.006` 维持工程值并标注
   UNPROVEN（`+0x204/+0x20c` 消费站未取证）。
3. 新套件 `crates/war3/tests/menu_teamcolor_geom_e0287.rs`（6 测）：raw 活档身份钉＋槽55 位型表机械提取＋
   高度式机械提取（逐字＋六锚＋项序）＋纯核向量（参照式由 raw 位型现场重算）＋产品弹窗几何（真语料
   点击链五组弹窗）＋三屏 slot55 对表全钉（事实①–④）。
4. 登记面：`docs/evidence/e0287.md` 消费注记三、`docs/evidence/e0277.md` 消费注记二（沿留处置）、
   `docs/tracks/tr-prefs.md` 前沿行、菜单台账 R195、本任务记录。

## 6. 未决项（证据不闭合，登记不落码）

1. **Skirmish 槽带初值来源**：`FUN_6f29d270`（WEPlayerData 0x6c 步长记录→9B 槽记录）体未取证；
   `FUN_6f2c3160` 仅段级（E-0338 G3-3）；`FUN_6f22fb40`（4962B 装载体）raw 在库未逐句；
   `FUN_6f282b40(0,1,0)` 体未开。⇒ 屏 5 槽位面板／Play 时刻元数据预载的产品承载**阻塞于取证**。
   （R132 的 `parse_map_lobby_meta` 初始槽位推导无体级证据支撑，属工程承载——不在本窗外推。）
2. **装载屏玩家槽带填充**：`fdf::slot55::loading_band_fill::fill_band` 在 `menuflow`／`glue` **零生产调用
   点**（全仓仅测试调用；E-0287 消费注记二未决⑤仍开放）——依赖未决 1 的槽带来源＋装载会话耦合。
3. **QuickReplay 入场链**：证据闭合到「Confirm 建链」；下游（MM case 0x0a `FUN_6f2da7d0` 所注册观察者与
   回放观看会话启动体）仅 case 表级未逐句，产品亦无菜单→回放观看的世界相位交接（ViewReplay OK 同缺）。
   menuflow 对 MM 0x07–0x0b 零臂。
4. **TeamColorMenu `+0x204/+0x20c` 消费站**（是否即列表条目左右内缩）未取证——横向内缩维持工程值。
5. **弹窗内条目矩形布局体**（列表控件内部逐条目排版）未逐句——条目纵向摆放沿用既有形状级承载，
   仅常量按证据换接；**高度式 x87 中间精度**未建模（f32 顺序求值＝末位级 UNPROVEN，像素面无差）。
6. **移交（他域文件，零触碰）**：`glue/screenmgr/screens.rs:171-173` 注释仍写「21/22/23 slot55 对表未证
   ＝待取证」，与同文件处置表 `Slot55Verified`（E-0287）自相矛盾＝陈旧注释，归 glue/screenmgr 归属窗。

## 7. 验证结果

（只认实际输出；定向口径；**全量未跑〔多窗口令 2026-12-05〕**。本机测试执行通道＝`cargo test --no-run`
编出→拷用户 Temp→项目根为 cwd 执行；日志在 `.local/sp-station-w/`，不入仓。）

- **新套件** `menu_teamcolor_geom_e0287`：`test result: ok. 6 passed; 0 failed; 0 ignored`，EXIT=0。
- **变异红证**（产品临时改回旧承载→套件红→字节级复原）：
  - M1 条目高改回 0.020 → `3 passed; 3 failed`（T2 位型／T3 高度式／T4 弹窗几何），复原 sha256 一致；
  - M2 弹窗内缩改回 0.006 → `5 passed; 1 failed`（T4「NameMenu 条目 0 纵向位置」），复原 sha256 一致；
  - 复原后复跑 6/6。
- **同域回归 17 套件全绿**：`menu_chatroom_teamsetup_e0321` 6/6、`menu_skirmish_deep_e0321` 4/4、
  `menu_lan_e0325` 8/8、`menu_lan_subscreen_e0331` 19/19、`menu_lmcreate_widgets_e0325` 7/7、
  `menu_lan_ingame_e0325` 5/5、`menu_lmload_e0338` 5/5、`menu_lmload_savedgame_e0338` 6/6、
  `loadchain_e0338` 10/10、`screenmgr_closure_e0008` 8/8、`menu_de_consume_e0277` 6/6、
  `slot55_loading_band_e0287b` 23/23、`slot55_loading_band_e0287d` 17/17、`slot55_loading_e0165` 11/11、
  `slot55_ext_e0243` 6/6、`glue_cases_skirmish_e0229` 16/16、`menu_maplist_ui_e0317` 5/5。
- **lib 单测**（`--features render,fontraster`）：`glue::teamsetup::` 10/10、`menuflow::lan::` 26/26、
  `menuflow::tests::` 41/41、`glue::evtrt::` 28/28。
- **cargo check**：`cargo check -p war3 --lib` EXIT=0（1 告警＝HEAD 基线 `prmaps_patrol.rs:257 erefs`，
  他窗域既有）；`cargo check -p war3 --features render,fontraster --lib --test menu_teamcolor_geom_e0287
  --test menu_chatroom_teamsetup_e0321` EXIT=0（同 1 告警）。
- **rustfmt／行尾**：触及 .rs 四件 `rustfmt --check` 幂等（mod 根 `glue/teamsetup.rs`、`teamsetup_ui.rs` 用
  `--config skip_children=true` 只格式化点名文件）；四件盘面与 blob 均纯 LF。

## 8. 班中实录（自检红先核自己钉值）

1. 十进制锚 n=13 笔误（0.185→应 0.1875）：python 镜像 raw 提取脚本（`.local/sp-station-w/selfcheck_raw.py`）
   先行抓出，未进编译。
2. 测试首编 E0716（`PeImage::parse(&std::fs::read(..))` 临时值）→ `let` 绑定。
3. 批跑脚本漏 `import io` 致 18 件「已编未跑」（NO-EXE 假象，非产品红）→ 补执行环节重跑全绿。

## 9. 文件域与避让

- 本窗文件：`crates/war3/src/glue/teamsetup.rs`、`crates/war3/src/menuflow/lan/teamsetup_ui.rs`、
  `crates/war3/src/menuflow/lan/teamsetup_ui/popup.rs`、`crates/war3/tests/menu_teamcolor_geom_e0287.rs`、
  `docs/evidence/e0287.md`、`docs/evidence/e0277.md`、`docs/tracks/tr-prefs.md`、
  `.zcode/plans/menu-parity-ledger.md`（R195 节）、本任务记录。
- 不在文件域：EVIDENCE.md／TRACKS.md／tr-glue.md（索引 token 与勘误候选 token 归收班窗）；`evidence/`。
- 他窗在途件零触碰零卷入：world_sim_sub 系／geom_region／battle_wsimsub（WSIM 窗）、audio/category 系
  （AUDIO 窗）、e0313u jobs/raw/parser（SPLAT-STRIP-EV8 窗）、glue/controls·ctrlrt·evtchain·hostface·tabnav
  系与相关 tests（焦点/控件窗在途）。避让域零触碰：runtime/mouse 系、tabnav。
