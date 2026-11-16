# 任务记录：game_client 菜单相位刀（P1 启动链/主菜单纵向窗）

日期：2026-11-16。窗口职责：War3.exe→Game.dll→GameMain→CGlueMgr；Title→Loading→
MainMenu；MainMenu→SinglePlayer→Options；页面切换/返回/取消/失败/弹窗/音频槽；
FDF/字体/背景层/纹理已证据部分；将已验证的 menu_preview 能力接入正式 game_client。

## 目标（本刀）

消除「game_client 真实进入 MainMenu」的硬阻塞：正式入口 `--map` 缺席时走**菜单
相位**（原版启动链同序 boot→Title→MainMenu→SinglePlayer/Options），把 menu_preview
已验证装配能力（同源工程胶水）接入 game_client。

## 证据 ID（全部在库，纯消费零新 REA job）

E-0015/E-0008（boot 默认首屏=Title；SetScreen 状态机+24 屏枚举）/E-0126⑩（Title
事件1→SetScreen(2)）/E-0114（MM 34 case）/E-0120+E-0121（Options 24 case+延迟切
屏闭环）/E-0122（SP 27 case；case0x1a 消费触发未证=登记不切换）/E-0064③（SP 槽
21 N=2 直切）/E-0167⑥（Options ESC=Cancel 同体）/E-0094/E-0117/E-0169/E-0101/
E-0108（kbdnav 运行期）/E-0029×E-0129（音频过渡编排）/E-0218+E-0003+E-0044
（installroot+四档链）/E-0010（TOC+三模板）/E-0083/E-0069（BackdropBackground）/
E-0045/51/57（BLP）/E-0005（800×600）/E-0140/E-0143/E-0216（布局+槽9 走查）/
E-0150/E-0217/E-0105/E-0224（字体+出字，fontraster 门）。

## 实现范围

- `crates/war3/src/bin/game_client.rs` → `bin/game_client/main.rs`（目录 bin；
  菜单相位分派：`--map` 缺席=`menu::run_menu`；USAGE/参数契约更新；args 单测
  契约随新语义更新）。
- `bin/game_client/menu.rs`（新）：语料装载（installroot 开链/PE/DFA/ValueFaces/
  Screens/FDF/font）+MenuRuntime（FIRST_BATCH [0,2,3,4] 装配+键面 feed+延迟写
  pump+音频过渡）+无头/在窗两跑面（在窗=GpuUiRenderer 直绘+纹理 epoch 屏切边界，
  menu_preview 同源）。
- `tests/game_client_menu.rs`（新，4 测，真档语料门）。

## 验证结果

冻结树（HEAD 4623ac9d 单变量——主树他窗 game_frame/mapload 在途破编译）：
- `cargo check --bin game_client`：default 与 +fontraster 双档零警零错。
- `cargo test --bin game_client`：9/9（args 契约按菜单相位语义更新）。
- `cargo test --test game_client_menu`：4/4（真档六转换锚：boot→0、title-case1
  →2、case0 延迟 4→SP、SP 直切回 2、case4 延迟 3→Options、ESC Cancel 回 2；
  终态=2；boot-only 停驻 0；世界旗标=ARG-IGNORED-MENU 结构化忽略；UNROUTED-KEY/
  MODE-FIELD-WRITTEN 结构化行）。
- 回归：game_client_entry 7/7（map 相位零回归）+glue 域 7 套件 50/50
  （screenmgr_ext 11/screenmgr_closure 7/screenmgr_bnet 4/preview_runtime 7/
  p1_page_flow_state 9/pages_vertical 5/client_input_winit 7）。

## 未决项（显式沿留，结构化行承载）

- 背景层：三层精灵帧（E-0233）+MainMenu3D 动画模型（E-0235 刀10）未接——
  `SPRITE-LAYERS-PENDING` 行；下一刀。
- `SUBMIT-AUDIT` 每呈现帧提交带审计行（menu_preview 已接线）——下一刀。
- `--audio-backend recording` 录制后端——下一刀（本刀 NullBackend=Rejected/
  NoVariant 结构化如实）。
- 扩屏（5/6/7/8/9/11..15）装配随各自页面刀进菜单相位；10/16..23=C 类不入队。
- 菜单相位窗口化真机开窗验证归 TR-HARNESS/他机（E-0131 口径）。

## 多窗实录

- 主树他窗在途（render 窗 game_frame 接线同文件 main.rs、P2 窗 mapload 破编译、
  P2 取证窗 EVIDENCE/TRACKS/e021x 注册中）：本刀验证全程冻结树单变量；提交走
  window_stage（main.rs=HEAD+仅本刀 blob，-旧路径删除承载 rename；TRACKS=HEAD
  blob 直造剥他窗在途行）。
