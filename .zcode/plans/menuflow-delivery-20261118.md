# 菜单流程交付窗（w7）任务记录：统一交付入口 + 完整菜单流程 + menu_preview exe

开工：2026-11-18。窗=worktree `../war3rs-w7`（detached f52984e3）+ testdata Junction + 独立 CARGO_TARGET_DIR。
基准哈希复核：War3.exe `487622df…e5e0f2` / Game.dll `e04d1716…09d0c3a` 与 docs/EVIDENCE.md 一致（开工实测）。
本窗=写码窗（纯消费零新 REA job）；证据空洞按「查库→登记未决」处理，不现场取证。

## 0. 审计结论（开工实测，不沿用旧声明）

能力分布（audit 2026-11-18）：

| 能力 | menu_preview.rs (2127行) | game_client/menu.rs+menu_mouse.rs (2472行) |
|---|---|---|
| 屏支持域 | SUPPORTED_SCREENS 15 屏 | FIRST_BATCH 4 屏 [0,2,3,4] |
| 鼠标 | **无**（window_event 只接键盘） | **完整**（E-0174 归一化→E-0244 命中→槽55→case→切屏） |
| 键盘 | 四导航键+修饰键 | 同源 |
| 弹窗 DialogWar3 | 装配+show/close 演示 | 装配+模态门+refresh 合成层（更完整） |
| 模型背景 | MainMenu3d_exp.mdx+骨架动画 | SPRITE-LAYERS-PENDING（沿留行） |
| SUBMIT-AUDIT | 有 | 无 |
| 音频后端 | null/recording 可选 | 仅 Null |
| 可见状态刷新 | 装配期一次性（无 refresh） | refresh() 单源重走+visual_epoch |
| 窗口定径 | PhysicalSize（E-0235 DPI 勘误①） | LogicalSize（勘误未吸收） |
| 预算默认 | 120 帧/10s 自动退出 | 120 帧/10s 自动退出 |
| dump-frame | 有 | 无 |

→ 结论：**两入口各自维护菜单行为且各有半边能力**。package-milestone 打包的 menu_preview.exe
「能显示但鼠标点不动、10 秒自动退出」＝任务书指出的首个交付问题，实测属实。

## 1. 统一交付入口（决策）

- 新 lib 模块 `war3::menuflow`（render 门内；fontraster 子门）：菜单流程唯一实现
  （装配+运行期+输入+呈现+音频+持久化）。
- `game_client --map 缺席` → `menuflow::run(MenuConfig)`（正式 game 入口的菜单相位）。
- `menu_preview` → 薄壳 bin：同一 `menuflow::run`，预览缺省=窗口不限预算（用户可一直操作到关窗）。
- package-milestone 产物名/入口不变（menu_preview.exe），特性改 `render fontraster win32`
  （win32=设置注册表持久化真后端）。
- 单一实现双薄入口=「避免两个入口各自维护一套菜单行为」。

## 2. 流程矩阵（证据契约；状态=开工前实测）

按任务书十节目录，逐流标注：证据 / 现状 / 本窗动作 / 阻塞。

### 2.1 启动
| 流 | 证据 | 现状→动作 |
|---|---|---|
| 安装定位+身份校验+覆盖链 | E-0218/E-0003/E-0044（loader::installroot 已验证） | 已接线（两 bin 同源）→保留；失败=fatal_code 行+码 3 |
| 片头/标题→主菜单 | E-0015/E-0008 boot 首屏=Title；E-0126⑩ Title 事件1→SetScreen(2)；E-0233 Title 三层=MainMenu3D | boot→Title 已接；Title 视觉=纯代码屏 NO-DRAW→**本窗：Background 层=MainMenu3D 模型面渲染（E-0233①内容+既有模型渲染面），TopLeft/TopRight 层沿留**；任一导航键→MM |
| 已有配置读取 | E-0005/32/36 偏好读链（HKCU→HKLM） | **本窗：装配期 prefs 装载**（--prefs-store 门） |
| 失败提示/退出 | E-0132 startupstrings 行 0..5；壳两文案 MessageBoxA | INSTALL-ROOT-ERROR 结构化行已有→保留 |

### 2.2 主菜单公共流程
| 按钮 | case | 证据 | 本窗动作 |
|---|---|---|---|
| SinglePlayer | 0→延迟4→切屏4 | E-0114③/E-0121② | 已通（键+鼠）→保留 |
| Options | 4→延迟3→切屏3 | 同上 | 已通→保留 |
| Exit | 0xc/0xd→退出链 FUN_6f057820→6f057830→6f1577e0 | E-0114②/E-0121①③；E-0121 未决②（6f057830 sink 桶→引擎退出终结未逐句） | **本窗：ExitRequested+进程退出码 0（窗口 el.exit；用户可见效果=退出，中间 sink 机械沿留注记）** |
| BattleNet | 1→BN init SUSPEND|=1 | E-0114②/E-0121；运行期网络=P3 | 结构化 Recorded（不接网络）|
| LocalAreaNetwork | 3→LAN 链 FUN_6f2b3110+激发后继事件 | E-0114② 未决③（链终态未追）；case0x1c kind==1→LMJoin 已实现但触发桥未证 | 结构化 Recorded（阻塞登记）|
| Credits | 5→CreditsFile_V%d | E-0114②（非 24 屏族；Credits 页深面未取证） | 结构化 Recorded（阻塞登记）|
| RealmSelect 对 | direct2/case2·0x13 | E-0114②；FUN_6f029ab0 门 E-0190 | 结构化 Recorded（阻塞登记）|
| 版本文字 | 代码建 CTextFrame this+0x24c「1.27.0.52240」 | E-0166④ | 沿留（代码建帧视觉面未接；FDF 域无此帧） |
| MM 音乐/背景 | audio_for(2)+MainMenu3D 模型 | E-0029/E-0129/E-0233 | 已有（模型+音频编排）→保留进 menuflow |
| ESC 槽21 | 分流（realm 态/对话框栈） | E-0121③ | 已有（输入 None 登记）→保留 |

### 2.3 设置（OptionsMenu 屏3）
| 流 | 证据 | 现状→动作 |
|---|---|---|
| 三 tab 切换 | E-0167①②（三段序+定时器 tag） | evtrt tab_seq 已落码→接线进 menuflow |
| 设备族复选/滑值/三态写 | E-0121④ 写集 {0x1a..0x1e,5,9,10} | evtrt write_and_apply_pref 已落码（内存态）→保留 |
| OK | 写集+音频+清 SUSPEND+延迟2→回 MM | E-0120②/E-0121② | 已通→**追加：写集落盘 HKCU 五子键（save_to_registry）** |
| Cancel | 重读回滚+回 MM | E-0121②（写⊆回滚断言过） | 已通→保留 |
| ESC=Cancel 同体 | E-0167⑥/E-0121③ | 已通→保留 |
| 重启后读取 | E-0005/32/36（表+hive+前缀） | **本窗：装配期 load_from_registry（HKCU→HKLM 回落）** |
| `--prefs-store` 工程门 | —（工程承载声明：防测试污染真注册表） | registry（缺省，原版行为）/memory（测试） |
| Confirm 倒计时弹窗 | E-0167⑤ dialog::confirm 落码 | 结构化承载（显示链 Unsupported 沿留） |

### 2.4 单人游戏（SP 屏4 + 五模式屏）
| 流 | 证据 | 现状→动作 |
|---|---|---|
| MM→SP | case0 | 已通 |
| SP 五模式钮 | E-0122② FUN_6f2e4580(id) 写 +0x2c0；case0x1a=离场旗标+SetScreen([+0x2c0])（E-0063 机械闭合：id=目标屏枚举 {7,0xe,0xd,5,6,2}） | **模式字段写已落码；case0x1a 触发源=NonFdf 未证（E-0122⑤）→不自动切屏=证据阻塞**（结构化 MODE-FIELD-WRITTEN 行保留；不猜触发） |
| SP Cancel 钮(case6→id2)/ESC | case6 同上阻塞；ESC 槽21 N=2 直切（E-0064③） | ESC 已通 |
| 档案族 Add/Delete/Select | E-0122④（上限判定/确认弹窗） | 结构化 Recorded（档案子屏面未落码） |
| Skirmish/Campaign/LoadSaved/ViewReplay 页面 | E-0123/E-0126 case 表+E-0243 槽55 表+route_case 已落码 | **本窗：15 屏全部装配（视觉+鼠标候选+case 路由）；自然进入被 SP case0x1a 阻塞→route_case/Cancel 返回路径在位**（Cancel 直切族 DirectSwitch→4 已落码） |

### 2.5 局域网/Battle.net
- LMJoin(8)/LMCreate(9)/GameChatroom(11) 视觉+case 表已落码（E-0125/E-0158）；BN Main(15) join 表（E-0118/E-0153）。
- 自然进入=MM case3/case1 链（未证/P3）；真实网络行为缺失→**结构化阻塞，不伪造房间/连接**（任务书口径）。

### 2.6 录像/存档/战役
- VR(13)/LS(14) 屏视觉+case 表（E-0126）+replay/save 读侧在库；自然进入阻塞同 2.4。
- 本窗：装配+候选+Cancel 返回；装载交接（OK=装载）阻塞登记。

### 2.7 加载与对局交接
- Loading(1) 屏=E-0165/E-0238（进度值生产方静态闭合、帧推进体到达面沿留）；装载链=mapload/世界入口（game_client --map 相位）。
- 菜单→装载触发=MM case0x16（触发源未证）+Skirmish Play（阻塞同 2.4）→**结构化阻塞登记**。

### 2.8 对局返回菜单
- 归 --map 相位（frame_driver/世界链）；本窗不触及（菜单相位交付）。

### 2.9 通用异常与模态
- DialogWar3 显示/关闭/模态门已落码（E-0246）；getstr 双表装载（E-0246 LMJ c0 站点键取串）。
- 弹窗 0x200 文案族/默认焦点/快捷键=显示链 Unsupported 沿留（E-0246 未决①）。

## 3. 实现清单（本窗刀面）

1. `crates/war3/src/menuflow.rs`+`src/menuflow/{runtime,mouse,assemble,window}.rs`：
   game_client/menu.rs 主体迁移+menu_preview 能力并入（15 屏/模型背景/精灵层行/SUBMIT-AUDIT/
   recording 后端/dump-frame/PhysicalSize）；单元测随迁。
2. `bin/game_client/main.rs`：菜单相位→menuflow::run（Args 透传；--prefs-store 新参）。
3. `bin/menu_preview.rs`：薄壳（预览参数→MenuConfig；缺省不限预算）。
4. prefs 持久化：装配 load+OK save（win32 真后端门+memory 测试门）；结构化行 PREF-LOADED/PREF-SAVED。
5. MM Exit→进程退出（码 0）+Title 背景模型渲染。
6. `war3rs.ps1` package-milestone 特性→`render fontraster win32`；自述 scope 行更新。
7. 测试：既有 game_client_menu*/menu_mouse/entry 子进程测保留绿；新增 menuflow 持久化往返+退出链+
   15 屏装配断言；menu_preview headless 冒烟。

## 4. 验证口径

- `cargo check` 随改随查；触及套件+同域回归+`./war3rs.ps1 test`（全量）+`build`。
- package-milestone 双跑同哈希；产物 exe 绝对路径+源码基线+特性在最终报告。
- 打包后实跑核对：menu_preview.exe --headless 冒烟+窗口路径人工参数（--datadir 语料）。

## 5. 沿留登记（证据阻塞清单，随最终报告更新）

- SP case0x1a 触发源（E-0122⑤）→五模式屏自然进入阻塞。
- MM case3 LAN 链终态（E-0114 未决③）→LMJoin 自然进入阻塞。
- MM case1 BN 运行期（P3）→BN 屏自然进入阻塞。
- Credits 页深面（非 24 屏族）未取证。
- RealmSelect 子面（direct2/OK/Cancel）域内分流未落码。
- Options 控件初值↔偏好读入的控件态映射（E-0127 应用分发已落码；控件态 init 面=ok_values 注入路径沿留）。
- Title TopLeft/TopRight 层内容、版本文字代码建帧、Credits/BN/LAN 进入链。
- 对局返回/加载交接（归 --map 相位窗）。

## 6. 实施记录（2026-11-18 本窗，随改随记）

- `crates/war3/src/menuflow.rs`+`menuflow/{runtime,mouse,assemble,window}.rs` 落库
  （lib.rs render 门注册）：15 屏+refresh+鼠标链+弹窗模态+背景模型（Title/MM
  两屏——E-0233①+matrix 行 0 同源）+SUBMIT-AUDIT+recording 后端+dump-frame+
  物理像素窗（E-0235①）。
- `bin/game_client/main.rs`：菜单相位→`menuflow::run`（`run_menu_phase`）；
  `--prefs-store registry|memory` 新参；menu.rs/menu_mouse.rs 删除（能力并入
  menuflow）；`ignored_arg_scan` 测试随迁。
- `bin/menu_preview.rs`：薄壳化（预览缺省=不限预算；--headless 内置演示序；
  双跑字节复现=elapsed_ms=0 契约保持）。
- **Options 鼠标准入收口**：`glue::events::named_pairs_for`（槽55 表优先，
  无表屏回落 E-0102 Named 注册对——同一注册机制 FUN_6f2922d0(名,号)），
  `apply_page_mouse_click`+menuflow mouse 两处消费单一源。
- **evtrt options_ok 边沿补齐**：+DelayedWrite{screen:3,value:2} 账（此前只写
  mgr 字段不记账=OK 后不切屏的接缝；E-0121②）。
- **MM Exit（case0xc/0xd）**：EXIT-REQUESTED 行+exit_requested 位→窗口
  el.exit()/headless 停喂+退出码 0（E-0114②；E-0121 未决② sink 机械沿留注记）。
- **偏好持久化**：装配 load（Selector::All，PREF-LOADED 行）+OK 写集落盘边沿
  （PrefWritten→逐 id save，PREF-SAVED 行）；后端=win32 Win32Registry（HKCU→
  HKLM 读序）/MemoryRegistryStore（--prefs-store memory）。
- package-milestone：ps1+sh 特性→`render fontraster win32`，manifest features 行同步。

### 验证（本窗实测）

- menuflow lib 单元测 18/18（render+fontraster；语料门集成面：鼠标六面+
  弹窗模态+Exit 键鼠+Options OK 落盘+重启装载回读+15 屏装配+背景模型）。
- 子进程面：game_client_menu 5/5（含新增 menu_exit_chain_via_keyboard_quits）/
  game_client_menu_mouse 4/4/game_client_entry 7/7/preview_runtime 7/7/
  preview_pack 2/2（双跑字节复现）。
- 回归：glue_cases_e0144 23/23+esc 19/19+input_route 10/10+p1_menu_chain 6/6+
  screenmgr_ext 11/11+screenmgr_closure 7/7+ctrlrt_kbdnav 14/14。
- 全量 ./war3rs.ps1 test/build：见收尾记录（§7）。

### 实施中发现并处置的消费面缺陷（登记）

1. options_ok 无 DelayedWrite 账（接缝，本窗补齐如上）。
2. Options 屏鼠标准入死锁于 bind_table_for(3)=None（E-0166 未对表）——
   named_pairs_for 回落面收口；**候选域注记升级**：无表屏候选=E-0102 注册对
   ∧布局矩形（与槽55 表屏同一准入形状）。
3. control_center 测试辅助 find_child 命中模板帧非屏实例帧（EscMenuTemplates
   同名声明）——改按名直查布局矩形。

## 7. 收尾记录（2026-11-18）

- 全量验证：`./war3rs.ps1 test`（workspace 默认特性）全绿 exit 0；`build`
  release 全绿 exit 0（1m58s）；特性组合 check：render / render+fontraster /
  render+win32 / render+fontraster+win32 零错零警（menuflow 面）。
- 打包：`package-milestone` 双跑 REPRO result=match——
  exe=`dist/menu-preview/menu_preview.exe` sha256=38b58762…（提交后重打包
  以真 commit 落 manifest，哈希以最终版为准）。
- 打包 exe 实跑核对：①--headless 演示序：boot→Title→MM→SP→MM→Options→
  Cancel 回 MM 全链 SCREEN-SWITCHED+PREF-LOADED+EXITED 行，码 0；②有界窗口
  （--frames 6）：WINDOW ok 800×600+WARP 适配器+SUBMIT-AUDIT 每帧+MODEL3D-BG
  ok（18 geosets/15979 verts/12 tex/0 fail），码 0；③--dump-frame Title 帧
  480000 像素采样非黑占比 0.7997（背景模型出像素的机械验证，非观感）。
- rustfmt 附带重排他窗文件（game_input.rs 等 8 件）已按纪律 `git checkout --`
  回退，不入本刀提交。

### 最终交付边界（详见 §5 沿留清单）

用户实际可走通：打开 exe→Title（3D 背景）→任意导航键→主菜单（3D 背景+
音频编排）→鼠标点击 SinglePlayer/Options（Tab/Enter/Space/Esc 同链）→
Options 三 tab/OK（偏好写集落注册表+回主菜单）/Cancel（回滚+回主菜单）→
主菜单 Exit（键/鼠）→进程退出码 0。SP 屏五模式钮/Cancel 钮=case 记账+模式
字段写（切屏受 E-0122⑤ 阻塞）；扩屏 13 屏视觉+候选+路由在位（自然进入阻塞）。

## 8. 用户实测勘误刀（2026-11-18 续）

- **实跑崩溃**：交付 exe 窗口最小化→winit 0×0→surface clamp 1×1 重配，背景
  模型深度附着仍 800×600=wgpu 校验「attachments have differing sizes」panic
  （exit 101，wgpu_core.rs:2678）——自动化面覆盖不到最小化事件的窗口路径缺陷。
- 修复（7576593d 落 main）：Model3dState 增 extent 跟踪+Resized 显式
  model3d.take()+frame() 前置 0 尺寸跳帧。
- 验证：ShowWindow SW_MINIMIZE→4s→SW_RESTORE 实测全程存活+恢复后帧续流
  零 panic；menuflow 18/18 回归；重打包 f028c787…（REPRO match，
  source-commit=7576593d）。
