# 任务档：LAN-START-W 局域网开始游戏世界交接补承消费刀（菜单台账 R185）

- 日期：2026-12-11。开工基线 HEAD `e65d479b`（SPLAT-STRIP-EV6）。性质＝用户报障交互窗
  纯消费写码刀（零新 E-ID、零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉
  判读；基准哈希动前 certutil 实跑一致 War3.exe `487622df…`／Game.dll `e04d1716…`）。
- 号位＝实读台账末节 R184（9358918f 已落库）顺延实取 R185。

## 目标与定因

用户报障：「菜单里面的创建游戏之后，不能直接进入游戏界面」「点击开始游戏之后没有进入
游戏界面」（局域网链：屏 8 创建 → 屏 9 LMCreate 创建游戏 → 屏 11 大厅 → 开始游戏）。

定因（查库先行，全在档字节级）：屏 11 StartGame 消费臂 `menuflow/runtime.rs` (11,0)
既有三步＝`switch_with_audio(1)`＋`loading_request_chain`（E-0338 G2 登记＋布防）＋
LOAD-REQUEST 行，**缺第四步世界交接 `play_handoff`**——菜单相位终止门
（`window.rs` 出口门／`menuflow.rs` feed_script_inputs 门）永不满足 → 世界相位不启动 →
用户停装载屏。全仓交接置位点原仅 Skirmish Play 臂一处（runtime.rs:1911，grep 生产侧
唯一）；沿留凭据＝载图验收窗任务档 `.zcode/plans/loadchain-accept-20261210.md`
「第二生产调用点 LAN StartGame 臂（(11,0)）记录不验收（非本地地图入口）」。

## 证据 ID 与依赖（零新取证，查库命中即引）

E-0323（C3/C4/C5 局域网四屏链；C5＝StartGame(0)→Loading）＋E-0338（G2 键站／G3 执行链
全景；验收注记二沿留句）＋E-0229（面2⑧ 启动体尾=世界启动面＝handoff 承载形）＋
E-0321（①旗标打包器 adv_flags 随行）＋E-0315/E-0317（(9,0) 地图门弹窗面引用）。

## 实现范围

- `crates/war3/src/menuflow/runtime.rs`（(11,0) 臂 LOAD-REQUEST 行后补）：门＝
  `chat.return_screen != 10`（新对局域创房源 LMCreate (9,0) `open_hosted`=8；LMLoad
  读档源=10 走读档局装载链 `FUN_6f2d8880` 族〔未建模，屏 1 切入臂注记〕不交接不终止
  ——工程承载声明登记不越证）∧`map_path` Some（防御支；(9,0) 空选已被
  `NETERROR_NOMAPSELECTED` 弹窗门拦）→ `play_handoff{PlayRequest{map_path,
  PLAY_REQUEST_GATE_BIT}, adv_flags}`＋`PLAY-REQUEST-REGISTERED source=
  lan-chatroom-start` 行。
- `crates/war3/src/menuflow/lan.rs`（e2e_t5 尾三断言）：真点击链 CreateButton→
  PlayButton→StartGameButton 后 handoff 在案／`gate_bit()`／路径=选中地图非存档。

## 验证结果（实际输出；全量未跑——多窗口令 2026-12-05）

- 隔离树 `D:/Temp/war3rs-iso-lanstart`＝git archive HEAD `e65d479b`＋仅本刀两件叠加＋
  独立 target＋testdata Junction（共享树 lib test 目标被他窗在途半成品
  `focus5_tests.rs` 未跟踪件编译红挡〔String 整数索引 E0277×4，非本刀域零代修〕）。
- lib `menuflow::` **126 passed; 0 failed**（lan 全模块＋焦点线既有面）；e2e_t5 **1/1**
  （含新三断言）；`e0338_entry_skirmish_play_loadchain_acceptance` **1/1**（Skirmish
  交接面回归；rustfmt 后复跑仍绿）。
- 集成四套：`loadchain_e0338` **10/10**、`menu_lan_e0325` **8/8**、
  `menu_lmcreate_widgets_e0325` **7/7**、`menu_skirmish_deep_e0321` **4/4**。
- 主树 `cargo check -p war3 --lib` EXIT=0（3 告警全既有/他窗域：prmaps_patrol erefs＝
  R228 既有件；tabnav `EDITBOX_TAB_NEXT`/`editbox_next_target` 两枚＝焦点窗在途重构
  余留）；rustfmt：runtime.rs blob `--check` 零 diff、lan.rs 主树格式化后 RECHECK=0。
- 班中实录（自检红先核方法与他窗在途；本刀码零红）：红1＝共享树 lib test 编译红＝他窗
  未跟踪 focus5_tests.rs；红2＝隔离树 5 字节钉红＝git archive autocrlf smudge 摘要
  LF→CRLF（11,981→12,125＝+144 恰行数；HEAD 摘要与钉值全等＝HEAD 零红）——
  `-c core.autocrlf=false` 重抽 evidence/ 即愈；红3＝隔离树 lmcreate t0 红＝测试内嵌
  `git show HEAD:` 需 .git——iso git 基线提交即愈；红4＝rustfmt 一处链式折行（本刀
  测试行）已格式化。

## 提交

runtime.rs 走 HEAD blob 手术（HEAD bytes 280,733＋仅本刀臂切片 CRLF 原样拼接＝blob
282,784 +2051B；断言：锚唯一／本刀标记恰 1／他窗在途特征串 focus_frame/
current_focus_frame/defocus_all 零混入／blob↔工作树臂区段逐字节一致；脚本
`.local/lanstart-w/make_runtime_blob.py`），`PATH=BLOBFILE` 通道提交；其余件普通路径
（lan.rs／e0323.md／e0338.md／tr-prefs.md／台账／本档）；提交前 sentinel --fix。

## 未决与沿留移交

1. LMLoad 读档源开始游戏＝读档局装载链 `FUN_6f2d8880` 族建模后接交接（屏 1 切入臂既有
   注记口径不变）。
2. 客机（joined `multiplayer=true my_pid!=1`）点开始行为门＝现行臂不区分 host/client
   （`host_start_game` 无条件 multi 支既有，交接同形随行）；客户端侧 gating 归 E-0325 域。
3. 装载屏逐帧预算泵与真实装载会话耦合（menuflow 档头既有沿留，本刀不动）。
4. 原版一致性验收＝用户完整包 game_client 实测（创建游戏→开始游戏→游戏界面；本机运行
   归用户）。菜单预览包不接世界相位＝设计定位：点开始游戏后登记交接即退出，不出现游戏
   界面——验收该链必须完整包。
