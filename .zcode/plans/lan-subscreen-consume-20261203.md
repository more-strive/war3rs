# LAN-SUBSCREEN-W 纯消费写码窗任务记录（2026-12-03）

## 目标

消费 **E-0331** 契约 C1–C3：屏 8（LocalMultiplayerJoin）/屏 9（LocalMultiplayerCreate）/屏 11（GameChatroom）
三件子屏实例化装配（C1）＋ `CMapInfoPane` 布局落码（C2）＋高级选项七对布局（C3）。
纯消费窗：**零 REA job、零 War3.exe 启动/attach、零视觉判读**（像素面只走确定性分析）。

## 开工核（实际输出）

| 项 | 读数 |
| --- | --- |
| 基线 | 开工时 HEAD=dbf39e2f（≥ 7d04b9a3）；写码前 `git log -1`＝991deb55＝origin/main（他窗 GREEN-W 提交已入） |
| Game.dll sha256 | `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（testdata/WarcraftIIIFrozenThrone/Game.dll）✔ |
| 哨兵 | `python -I scripts/window_stage.py sentinel --fix` 开工已跑 |
| E-0331 探针摘要 | `evidence/summaries/e0331-lan-subscreens.txt` 21/21 PASS；HEAD blob sha256＝`9e68e1bfea45de3ec74884f1d04aa77189c3a17342a32c9d28533f4c29f21385` |
| 原版参考图/驱动 | `.local/lan-parity-20261203/` **不在本机**（R100–R102 在他机跑）——屏 8 原版读数只能引任务书/台账转录值，本机不重算原版侧 |

## 证据 ID（全部只读复引）

- **E-0331**（`docs/evidence/e0331.md`）事实①–⑥＋契约 C1–C3——本刀主证据。
- **E-0243**：八屏 slot55 字段表（屏 8 容器 +0x1c8/+0x1d0/+0x1e0；屏 9 +0x1e0/+0x1ec/+0x1f8；屏 11 +0x1f8/+0x20c/+0x21c）。
- **E-0059③**：`FUN_6f0909c0(name)` 子屏工厂链；**E-0140**：`FUN_6f0bd8a0` SetPoint 写方（同槽后写胜）。
- **E-0317⑤**：`CMapInfoPane` 14 帧字段（+0x3bc…+0x3f0）与 SetMapPath/Tick 200ms 去抖/Clear。
- **E-0321③**：AdvancedOptionsPane 七对（Pair0 LockTeams … Pair6 MapVisibility），缺省旗 0x648。
- **E-0325**：屏 8 绑 GameCreatorValue +0x1d8 / GameSpeedValue +0x1dc；屏 9 case 5、屏 11 slot55 0x6f2bcd60。
- **E-0297/E-0070**：`FUN_6f0bd960`＝**宽 setter**（+0x58←栈参 float）——与 E-0331 原文「行距」读法相抵，见未决①。
- 复引：E-0169⑦（九宫锚域）、E-0198、E-0329③④（MapInfoPaneState 产品化）。

## 资源依赖（原版文件解析，记录源与路径）

- 生效 FDF（`evidence/parsers/probe_e0166_bind55.read_effective` 同链转储到 `.local/lan-subscreen-20261203/fdf/`，仅阅读用不入仓）：
  - War3Patch.mpq：`MapInfoPane.fdf`、`AdvancedOptionsDisplay.fdf`、`MapListBox.fdf`、`ListBoxWar3.fdf`、`TeamSetup.fdf`、
    `LocalMultiplayerJoin.fdf`、`LocalMultiplayerCreate.fdf`
  - War3xLocal.mpq：`GameChatroom.fdf`、`AdvancedOptionsPane.fdf`
- 纹理：`icon-file-melee.blp`、`bnet-blizzard.blp`、`SinglePlayerSkirmish-MinimapCover3.blp`、列表框背板族（经既有 `load_cache_misses` 链读）。

## 未决项（写码前登记；不阻塞的按「不猜不造」处置）

| # | 未决 | 处置 |
| --- | --- | --- |
| ① | E-0331 事实④/契约 C2「行距 = +0x3ac(0.002)×4.0 = 0.008」与 E-0297/E-0070（`FUN_6f0bd960`＝宽 setter）相抵；「7（BOTTOMRIGHT）」标注与 E-0222 九宫域（7＝BOTTOMCENTER）相抵 | 小取证窗（零桥 capstone 逐句转录）出 **E-0331 增补节**勘正后再落 C2 数值；勘正前只写不依赖它的骨架 |
| ② | `AdvancedOptionsDisplay` 值文本填充写方（E-0331 未决②） | 值帧留空（不造 ON/OFF）；小取证窗 Q6 若闭合则按读数落码 |
| ③ | LAN 行文本装配（E-0331 未决③） | 不在本刀范围 |
| ④ | `+0x194` 运行期调整写方（E-0331 未决①）、`+0x184` 写方/缺省支 | 按 ctor 值（+0x194=0xffff、+0x184=1）承载；小取证窗 Q4 |
| ⑤ | `FUN_6f0bd750` 两布局参语义（子屏根矩形＝容器矩形待确认） | 按 E-0331 原文「装配到容器」承载；小取证窗 Q5 |
| ⑥ | 屏 11 slot55（0x6f2bcd60）三件子屏名与初始写 | 按 E-0325 绑定表承载；小取证窗 Q7 |
| ⑦ | 屏 8 选中房间→GameCreatorValue/GameSpeedValue/MapInfoPane 写方（E-0325 增补一 C8 未实现） | 小取证窗 Q8；闭合前只做「选中即刷新摘要」的既有产品化口径 |
| ⑧ | 归档内小地图真图（`MapArchiveEntry`）解码 | 本刀只落占位图（`Minimap-Unknown.blp`）与框/盖图；真图另立刀 |

## 证据契约（写码前定稿）

### C1 子屏实例化装配（事实①②）

- 每件子屏＝**独立 FrameDef 编译树＋独立帧池**（`FrameArena::new()`＋`build_from_defs`）。
  原版子屏是屏对象槽 55 持有的独立帧树（`FUN_6f0909c0(name)`→字段），根帧经
  `FUN_6f0bd750(子屏+0xb4, 容器帧+0xb4)` 锚到容器；独立帧池使 16 屏共享池的全局名字注册表
  （`find_child` 同名后登记胜）不被 `LockTeamsLabel`/`MaxPlayersIcon` 等同名帧污染——否则屏 5
  Skirmish（原生含 MapInfoPane/AdvancedOptionsPane 同名帧）的布局求值会被串线。**工程选型，非证据**。
- 子屏根矩形＝宿主树容器帧布局矩形（E-0140：以容器帧矩形为相对源）；子屏内 SetPoint 一律相对本树求解。
- 三屏三件（FrameDef → 容器 → 槽 55 字段）：

| 屏 | 件 | FrameDef | 容器 | 字段 |
| --- | --- | --- | --- | --- |
| 8 | 列表 | MapListBox 族 `ListBoxWar3` | GameListContainer | +0x1c8 |
| 8 | 地图信息 | MapInfoPane | MapInfoPaneContainer | +0x1d0 |
| 8 | 高级选项 | AdvancedOptionsDisplay | AdvancedOptionsContainer | +0x1e0 |
| 9 | 列表 | MapListBox | MapListContainer | +0x1e0 |
| 9 | 地图信息 | MapInfoPane | MapInfoPaneContainer | +0x1ec |
| 9 | 高级选项 | AdvancedOptionsPane | AdvancedOptionsPaneContainer | +0x1f8 |
| 11 | 队伍 | TeamSetup | TeamSetupContainer | +0x1f8 |
| 11 | 地图信息 | MapInfoPane | MapInfoPaneContainer | +0x20c |
| 11 | 高级选项 | AdvancedOptionsDisplay | AdvancedOptionsContainer | +0x21c |

- 宿主屏对子屏面板的显隐（屏 9 `MapInfoPanel`/`AdvancedOptionsPanel` 切换）传导到子屏：面板帧隐藏 ⇒ 子屏不合成。

### C2 CMapInfoPane 布局（事实③④⑤；数值以增补节逐句读数为准）

- ctor：`+0x194=0xffff`（四对＋图标全显）；屏 8 初始化尾 `and [pane+0x194], ~0x80`（隐藏 MapDesc 对）。
- MinimapImage：非录像支/录像支的锚与偏移逐句转录值（原读法「录像=锚 1 (0,0)」已被小取证窗中途回报勘正为两支均含 y=−0.0325，**以登记节为准**）。
- 四对标签·值门：`test byte [pane+0x194], {1,0x10,0x20,0x40,0x80}` → 置位=显示对＋布局写；清位=隐藏。
- 对放置 `FUN_6f2de920`：值空/值在/标签空三支的锚与常量（0.0115/0.0125/0.0375）逐句转录值。
- 数据源：屏 9＝`lm_create_list.map_info`（既有 `MapInfoPaneState`/`MapInfoDisplay`，E-0317⑤/E-0321③/E-0329③④）；
  屏 11＝`lan_chatroom.map_display`；屏 8＝选中房间摘要（未决⑦）。

### C3 高级选项七对布局（事实⑥）

- 七对 (标签, 值) 序＝屏 9 现有 `AdvancedOptionsState` 七对序（+0x168+4i / +0x184+4i）：LockTeams、TeamsTogether、
  AdvSharedControl、RandomRaces、RandomHero、Observers、MapVisibility。
- 屏 9 `AdvancedOptionsPane`（FDF 布局：5 GLUECHECKBOX＋2 POPUPMENU）；屏 8/11 `AdvancedOptionsDisplay`（七对文本，值＝未决②）。

## 验收输入/预期（先于写码落笔；结果见文末「验证结果」）

| # | 输入 | 预期 |
| --- | --- | --- |
| A1 | `git show HEAD:evidence/summaries/e0331-lan-subscreens.txt` 求 sha256 | `9e68e1bf…f21385` |
| A2 | 装配 8/9/11 三屏 | 每屏恰有三件子屏，(FrameDef, 容器, 字段)＝上表；三屏×三件子屏根矩形＝宿主容器布局矩形（逐分量相等） |
| A3 | 容器闭式值（UI×1000，800×600；由 FDF 手算并经数值脚本对拍——首稿右沿手误 754.3125 已按脚本勘正为 755.3125） | 屏 8 MapInfoPaneContainer px=[483.4375, 37.5, 755.3125, 260.625]；屏 9 MapInfoPaneContainer/AdvancedOptionsPaneContainer=[483.4375, 37.5, 755.3125, 360.625]；屏 11 TeamSetupContainer=[15, 31.875, 478.75, 421.875]、MapInfoPaneContainer=[540, 56.25, 774.375, 281.25]、AdvancedOptionsContainer=[540, 289.25, 774.375, 414.25] |
| A4 | 子屏帧名与宿主屏树帧名交集 | 空（宿主走查不重复发射） |
| A5 | 屏 9 面板切换 | `AdvancedOptionsPanel` 隐藏 ⇒ AdvancedOptionsPane 子屏零 quad；显示 ⇒ 有 quad |
| A6 | ctor/初始化读数 | `MapInfoPaneLayout` 初值：flags=0xffff；屏 8 清 0x80 ⇒ 0xff7f |
| A7 | C2 布局数值（MinimapImage 双支/四对门/对放置三支） | 增补节登记后补具体数值行（红→绿） |
| A8 | C3 七对序 | 七对名序＝`ADV_OPT_PAIRS`；子屏树含七对帧名 |
| A9 | 同域回归 | menu_lan_e0325 8/8、menu_maplist_ui_e0317、menu_skirmish_deep_e0321、menu_sp_pages_e0320、menu_sp_closure_e0329、menu_options_widgets_e0315、game_client_menu 全绿 |
| A10 | 编译/格式 | `cargo check --workspace --all-targets` 零错；rustfmt 触及文件 |
| A11 | 产物读数 | release menu_preview 离屏驱动本机确定性读数（屏 8 右栏四行标签位与小地图框、屏 9 地图信息随选中更新、列表框区亮度）；原版侧读数引任务书转录值（y≈214/229/245/267/282，P3≈20），**原版侧未在本机重算** |

## 实现范围（实际落码）

纯消费窗：零 REA job、零 War3.exe 启动/attach、零视觉判读、零新 E-ID。

| 面 | 文件 | 内容 |
| --- | --- | --- |
| 布局纯数据 | `crates/war3/src/glue/mapinfo/layout_e0331.rs`（新） | `MapInfoPaneLayout`（ctor 初值／屏级 slot55 写／脏标）；`layout_writes`（门 1→MinimapImage→四对 SetWidth＋对放置）；`top_row_writes`（增补 Q9 顶行三帧居中定位）；`for_screen`／`tick` |
| 高级选项显示纯数据 | `crates/war3/src/glue/lansession/advopt_display.rs`（新） | `CAdvancedOptionsDisplay::SetFlags (0x6f2e7510)`：7 值帧名／字段、10 键表、`set_flags_text_keys`（`0x648`→隐藏整板） |
| 屏 8 case 4 纯数据 | `crates/war3/src/glue/lansession/lmjoin_sel_e0331.rs`（新） | cstr 缓冲上限、`.w3m/.w3x` 后缀门（`FUN_6f702cd0`）、截断省略体 `fit_text_ellipsis`（`FUN_6f2a2540` 逐句） |
| 子屏实例化 | `crates/war3/src/menuflow/lan/subscreen.rs`（新） | `SUBSCREEN_SPECS` 9 行；`LanSubScreens`（每件独立帧池＋编译树，根矩形＝宿主容器布局矩形）；`draw_subscreen`／`composite_screen`（带批次挑选参数） |
| 刷新期同步 | `crates/war3/src/menuflow/lan/{mapinfo_pane,advopt_display,lmjoin_summary}.rs`（新） | 显示快照→值帧文本／图标／顶行／占位小地图；`SetFlags` 文本；屏 8 选中联动（清空体→创建者／速度／地图路径）＋`GameCreatorValue` 截断文本 |
| 接线 | `crates/war3/src/menuflow/{assemble,runtime,maplist,lan}.rs`；`crates/war3/src/glue/{mapinfo,lansession}.rs` | 三屏子屏装配＋串表键；帧泵；子屏合成；屏 8 创建者／速度值右对齐出字；`maplist.rs` 抽 `load_map_info_with`／`map_info_loader`、屏 9 宿主叠层图标行撤销 |
| 测试 | `crates/war3/tests/menu_lan_subscreen_e0331.rs`（新，T1–T19）＋crate 内 9 条（子屏 5／屏 8 联动 1／纯数据 3） | 见「验证结果」 |

### 产物读数暴露并修复的两处缺口

1. **帧泵防抖块漏屏 9/10（既有缺口；基线 HEAD 同样复现）**：`runtime.rs` `pump_case_timers` 里
   `CMapInfoPane::Tick`（E-0317⑤，200ms 防抖装载）的泵送只列屏 5/6/13/14——E-0325 C3/C4 把屏 9/10 接到
   列表态时未扩本块。屏 9 换选后 case 5（`0x6f2dbcc0`→`SetMapPath`）只置脏标，右栏停留在入场首项
   （状态层探针 `probe-sel.log` 证明 `select_row→on_selection_changed→tick` 链本身正确）。改为按
   `file_list_for_screen_mut` 的全部屏泵送。回归 `t_lmcreate_selection_updates_map_info_pane_after_debounce_tick`
   （红 `s9tick-red.log`：`left: "Map0" / right: "Map1"` → 绿）。
2. **列表框子屏合成序（本窗 C1 首版缺陷）**：子屏整批在宿主表之后并入，半透明背板压在列表行之上——
   屏 9 未选行文字 ~188 灰→~100 灰、选中高亮条 255→~124；合成帧内行 quad [32..35] 先于背板 quad [36..44]
   （探针 `overlap.log`；宿主静态帧在列表容器内零 quad）。改为列表框子屏（`is_list_box`）先于宿主表、
   其余子屏在其后（与屏 5 原生 `MapListBox`「静态帧→行叠层」同 painter 序）。回归
   `t_list_subscreen_backdrop_composited_below_host_rows`（红 `zorder-red.log` → 绿）。

## 验证结果

`crates/` 验证基线：批 a/b＝HEAD `dbbf6c89`＋本窗改动（彼时他窗无 src 在途）；批 c＝同基＋他窗在途
（RNG/AI/misc_ui_flow 线，均非本窗文件）；批 d（终态）＝HEAD `ec92a2b0`（他窗 08:12 提交后）＋本窗改动
＋他窗余留在途（`verify-d-status.txt`）。日志全在 `.local/lan-subscreen-20261203/`（`verify-<批>.txt` 为汇总）。

| 批 | 时点／内容 | 结果 |
| --- | --- | --- |
| a | 07:31，默认特性：套件／lan325／maplist317／skirmish321／sp320／sp329／opts315／gcm／lib menuflow／`check --workspace --all-targets` | 19/19、8/8、5/5、4/4、4/4、6/6、6/6、11/11、53/53、rc=0 |
| b | 07:34，fontraster：`check --lib`／`check --all-targets`／lib `menuflow::lan`／lib `glue::lansession`／套件／lan325；release `menu_preview` 重建 | rc=0、rc=0、14/14、7/7、19/19、8/8、rc=0 |
| c | 08:01，帧泵修后：a＋b 合批 | 全绿（lib menuflow 54/54、fr-lib-lan 15/15，余同上） |
| d | 08:12，合成序修后终态：a＋b 合批 | 套件 19/19、lan325 8/8、maplist317 5/5、skirmish321 4/4、sp320 4/4、sp329 6/6、opts315 6/6、gcm 11/11、**lib menuflow 55/55**、checkall rc=0；fr-check ×2 rc=0、fr-lib-lan **16/16**、fr-lib-glue 7/7、fr-suite 19/19、fr-lan325 8/8、rel-build rc=0 |

- **先红后绿留档**：`red.log`（套件首红，未解析导入 5 处，rc=101）、`supp-red.log`（增补节红）、
  `c3red.log`（T10 子屏命中域临时置红）、`s9tick-red.log`／`zorder-red.log`（两条新回归红）。
- **格式／行尾**：14 个触及 Rust 文件 `rustfmt --check` rc=0（LF 文件跑真实路径；带 `mod` 声明的文件
  临时副本解析不到子模块，不能当格式红）。`runtime.rs` 仓内 blob 即纯 CRLF（`git ls-files --eol`＝`i/crlf`），
  保持 CRLF；`lansession.rs` 盘面纯 CRLF、库内 LF（提交时由外科通道归一）；其余 LF。
- **告警归属**：两配置 `check --workspace --all-targets` 的告警均指向既有行或他窗文件
  （如 `runtime.rs` 的 `fps_text`／`hover`／`pressed`／`FontRuntime` 可见性 4 条均在既有段），本窗新改段零告警。
- **未跑全量** `./war3rs.ps1 test`（单刀聚焦口径；全量归收班／验收级）。

### A11 产物级确定性读数（自产 release `menu_preview`，离屏驱动，无视觉判读）

- 对拍双方（同机同驱动）：基线＝`git archive dbbf6c89` 隔离树独立 target 冷编（`base-target/release/menu_preview.exe`
  sha256 `d4de9562…104f3`）；本窗＝批 d 重建的 `target/release/menu_preview.exe`（08:17:49，
  sha256 `e24d4826…00c8`）。`dist/` 里的包是 5635c6cb 产物（早于 R100/R101），不能当基线。
- 驱动 `drive_sub.py`：窗口创建即移 y=−30000，矩形采样 10,720 次零在屏，自然到预算退出（exit 0）；
  键入走 `WM_KEYDOWN→WM_CHAR→WM_KEYUP`（见下「驱动坑」）。运行根 `runroot/`＝语料复制件＋
  `Maps/DotA v6.83d.w3x`（testdata 原件复制）＋`Maps/4LostTemple.w3m`，不动 `testdata/`。
- 读数 `readout_cmp.py`（区域均值＋墨迹行普查，ink＝任一通道 ≥96）→ `px/{base3,after6,after7}.cmp.txt`；
  `after6`／`after7` 两跑逐行相同（仅 3 处墨迹计数差 1 px；整帧 sha256 因背景粒子逐跑不同）。

| 读数 | 基线 dbbf6c89 | 本窗 | 原版（他机转录，ui600） |
| --- | --- | --- | --- |
| 屏 8 列表内景均值 RGB（[34,169,388,428]） | 41.1/42.2/50.0 | **26.4/26.9/31.9** | ≈20（R100 记修前 46） |
| 屏 8 右栏地图信息面板标签行（墨迹行） | 无 | **y217–227／232–243／≈249–259** | ≈214/229/245 |
| 屏 8 创建者／速度行 | y268–279／284–295 | 同基线 | ≈267/282 |
| 屏 8 小地图框饰件行／小地图矩形唯一色数 | 无／66 | **y66–67、y128–132／211** | — |
| 屏 9 换选（行 0→行 1）右栏名行墨迹异或 | 2 px（不随选中更新） | **598 px**（值行同步变：建议玩家数行 188→32） | — |
| 屏 9 列表选中条墨迹（y144–162） | 6868 | **6868**（合成序修前 3738） | — |
| 屏 9 未选行文字墨迹（y165–180） | 284 | **246**（合成序修前 37） | — |
| 屏 9 高级选项面板右栏墨迹行 | 空 | **标题 y44–57＋5 对 y69–86/101–118/133–150/165–182/197–214＋2 弹出框 y229–253/269–293** | — |

读数边界（如实）：

- 原版侧数字是他机任务书转录值，量定义不明（墨迹顶／帧顶），只作量级对照；**原版一致性未验收**。
- 面板标签行比转录值低 2–3 px、创建者／速度行低 1–2 px；列表内景比 ≈20 仍亮 6–8——两处登记未决⑮。
- 屏 8 本机无 LAN 主机、无可选房间 → 选中联动只有 crate 内测试覆盖；屏 11 需有效地图校验后经
  `PlayButton` 进入，未取帧。
- 地图名／描述显示为未展开的 `TRIGSTR_*` 键（既有未决：`.wts` 串表装载未落码，E-0212 A3-11／E-0311）。

驱动坑（本窗实跑）：

- 本项目 winit 0.30.13 只消费 `WM_KEYDOWN` 之后排队的 `WM_CHAR`，单发 `WM_CHAR` 被丢——点 Create 会弹
  `NETERROR_NOPLAYERNAMESPECIFIED`。
- 时间表须以「窗口出现」为起点（进程启动到出窗约 4–5 s）。
- 屏 9 列表从 `Maps\` 根枚举、目录排在文件前、偏好空时自动选首项；行高＝`ROW_HEIGHT_UI×1000`＝20 px。

## 未决项收口（收班时）

| # | 未决 | 收口 |
| --- | --- | --- |
| ① | 行距／锚域读法冲突 | 已由增补 Q1–Q3 勘正并落码 |
| ② | `AdvancedOptionsDisplay` 值填充 | 已闭（增补 Q6）并落码 |
| ③ | LAN 行文本装配 `FUN_6f2c5c80` | **保持开放**，不在本刀 |
| ④ | `+0x194` 运行期写方／`+0x184` 写方 | `+0x184` 经 Q4 定案落码；`+0x194` 位 1/0x20/0x40 运行期写方未觅，**保持开放**（按 ctor＋slot55 承载） |
| ⑤ | `FUN_6f0bd750` 语义 | 已闭（Q5）：子屏根矩形＝容器矩形 |
| ⑥ | 屏 11 slot55 | 已闭（Q7）并落码 |
| ⑦ | 屏 8 选中联动 | 已闭（Q8/Q10/Q11）并落码；旗标源另立⑩ |
| ⑧ | 归档内小地图真图 | **保持开放**（现占位图） |

消费中新登记（不占新 E-ID）：

| # | 未决 | 处置 |
| --- | --- | --- |
| ⑨ | `MapDescValue` 多行截断体 `FUN_6f2a23d0`（`+0x180` 的消费体）未逐句 | 按单行宽承载 |
| ⑩ | 屏 8 `AdvancedOptionsDisplay::SetFlags(stat+0x34)` 旗标源：产品 `glue/w3gs.rs` statString 编解码沿 E-0325 增补一读作「首 dword 低 2 位＝速度」，与增补 Q10 真字节（`[0] u8 speed` 与 `[1..4] u32 adv_flags` 分立）相抵 | 协议层勘正＋`DiscoveredLanGame.adv_flags`（白名单外）；此前屏 8 高级选项保持清空态 |
| ⑪ | `FUN_6f17fa90` 内环 `0x6f0db5c0`（宽累加边界）未展开；`FUN_6f2a2540` 退位环登记句「至多裁 3 码点」与指令序（3 轮、ASCII 每轮 2 码点）措辞差 | 按指令序落码，取「累加 ≤ max_w」口径 |
| ⑫ | 文本宽：`w_name`／创建者截断用求解器估测（ASCII 0.55×字高、宽字符 1.0×字高）；发射镜像的真实字形度量（`render/atlas.rs`，白名单外）未接 | 估测承载 |
| ⑬ | 存档局支（`stat+0xa0 & 0x200`）读存档取图路径未取证 | 不落 |
| ⑭ | 屏 11 入房客机端旗标未承载（`enter_joined` 不带 `adv_flags`） | 显示按默认旗（整板隐藏） |
| ⑮ | 产物读数残差：屏 8 列表内景 26.4/26.9/31.9 对原版 ≈20；面板行位低 2–3 px | 待他机原版侧同口径读数后定因 |

`docs/TRACKS.md` 未改（白名单外，且他窗在途）；LAN 轨道前沿行由下一入口承接。

## 收尾回填（2026-12-04）

- **落库与推送**：`36a9ad72e3dc`（基 `7dc9ab13`；18 文件＝14 码/测＋本记录＋3 份文档 blob——`docs/EVIDENCE.md`
  E-0331 行、`docs/evidence/e0331.md` 消费认领节、菜单台账 R104；4905 插入／104 删除）。回读：`git show HEAD:`
  三份文档与盘面逐字一致，本窗路径 `git status --porcelain` 全净，他窗在途 12 条未动。推送走全局配置的代理路径
  （`ls-remote` 探通后 `push origin 36a9ad72:refs/heads/main`，快进 `7dc9ab13..36a9ad72`，未改任何配置）；
  推后 `ls-remote`＝`36a9ad72e3dc0ebf…`，`origin/main...HEAD` 0/0。
- **收尾包**（`./war3rs.ps1 package-milestone` 双跑，08:26–08:27，HEAD `36a9ad72`；出包时 `crates/` 盘面＝HEAD，
  他窗仅余未跟踪测试件）：
  - 第一跑：`REPRO baseline-reset previous-commit=5635c6cb4fd3f0f32fa657ed7075816d5cc3f036
    current-commit=36a9ad72e3dc0ebf9261a108e1676555e5a1a278 (new source baseline)`＋
    `REPRO first-run sha256=959a99c3c5159442f16daf0d409885383b37576b2486c68450ea34147e35559d`（war3 重编 39.18 s）。
  - 第二跑：`REPRO previous=959a99c3c5159442f16daf0d409885383b37576b2486c68450ea34147e35559d
    current=959a99c3c5159442f16daf0d409885383b37576b2486c68450ea34147e35559d result=match`。
  - **实质口径（如实）**：第二跑 cargo 无事可做（0 Compiling、0.15 s），`match` 是同一文件的比对，不是重编复现。
    release 链接未开 `/Brepro`，PE `TimeDateStamp`＝链接时刻——同源码真重链必换哈希（实测：批 d 的
    `e24d4826…00c8` 与第一跑 `959a99c3…559d` 同源同机，`crates/` 内容零差异，仅因重链而异）。跨重链的
    字节级可复现仍未成立（既有验收口径项，非本窗新增）。
- **发布包复跑读数**（`dist/menu-preview/menu_preview.exe` sha256 `959a99c3…559d`，同驱动同场景 `px/pub1.*`）：
  exit 0、矩形采样 10,702 次零在屏；`readout_cmp.py` 对 `after7` 逐行同构，差异仅 5 处墨迹计数 ±1–2 px 与
  小地图矩形唯一色数 206→208（列表内景 26.4/27.0/31.9、面板行 y217–227／232–243／249–259、创建者／速度
  y268–279／284–295、名行墨迹异或 598、选中条 6868、未选行 246、高级选项行位全同）。即交目测的包＝做读数的码。
- **待用户目测**：`dist/menu-preview/`（清单 `source-commit=36a9ad72e3dc…`、`sha256=959a99c3…559d`）。
- **清理**：`.local/lan-subscreen-20261203/` 2.2 GB→160 MB——删可再生的 `runroot/`（953 MB，`mk_runroot.py`
  可重建：语料复制件＋`Maps/` 下两张测试图）与 `base-tree/`＋`base-target/`（1.1 GB，`build-base.sh` 自
  `git archive dbbf6c89` 重建；基线 exe sha256 `d4de9562…104f3` 留 `build-base.log`）；保留验证与红绿日志、
  `px/` 全部帧样本与读数（含修前 `after1`–`after5`）、驱动／读数／探针脚本、文档 blob。未动 `testdata/`。
