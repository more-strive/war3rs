# LMLOAD-SAVEDGAME-W 任务记录（2026-12-11）

写码窗：LAN 读档局（`.w3z`）→ 会话装载入口 → 世界相位。纯消费零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读。

## 目标

消费 E-0338 LMLOAD-EV（R188）读档局装载链证据，把 LAN 选中的 `.w3z` 存档从菜单交接（屏 11 StartGame 臂 `(11,0)`，R190 已放宽两源同交接）接入现有会话装载入口 `game_session::LoadSession`，按装载执行体 `FUN_6f282fc0` 存档局支（门 `[ecx+0xa0]&0x200`，G3-2＋S5）路由，推进到世界相位（WaitWorld → `WorldEntryChain::begin_world` → WorldInitialized）。

## 证据 ID 与依赖

- E-0338 G3-2＋增补 LMLOAD-EV S3/S5/S7（权威面 `docs/evidence/e0338.md`；摘要 `evidence/summaries/e0338ev4-lmload-ev.txt` 110/110 PASS sha256 `226a1d8e…`）。
- E-0329③ `FUN_6f2dbb90` CSaveGame 读面（`glue::sp_meta` 同源；save::read_savegame 单源）。
- E-0287 EV2 事实⑫ 带门 bit9（loadingpump::GAME_TYPE_FLAGS_SAVED_GAME 既有件）。
- E-0231 事实B 世界终门形（loadchain_e0338 V10 同法）。
- 基准哈希动前 certutil 实跑一致：War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`。

## 实现范围

1. **`game_session/savedgame.rs`（新模块）**：`SAVED_GAME_GATE_BIT`（单源=loadchain::LOAD_EXEC_SAVED_GAME_BIT 编译期对合）＋`SavedGameSetupInstall`（S5/S7 安装记录投影：在场门/存档名安装 lea+0x424/地图路径 getter 二次安装/32B 名拷贝）＋`SavedGameSessionFace`（GameSession 附属，携带 SavegameContent wire 面）＋`setup_install`/`embedded_map_path`。
2. **`game_session/load.rs`**：`PlayRequest.game_type_flags`（+0xa0 域；值域注记=读档源 0x200 字面〔S3〕/LAN 创房源 1〔LAN_HOST_ENTRY_FORMS[0]〕/Skirmish 0＝bit9 清带门证据）；`LoadSession.game_type_flags` 字段＋getter；`SessionError::SaveRead`、`LoadStage::ReadSave`、`Transition::SaveRead/SavedGameInstall`；run() 存档局路由前置面（存在门→CSaveGame 读面〔save::read_savegame_auto_len〕→S5 安装记录→链输入切换嵌入地图路径〔FUN_6f1c62b0 getter 域〕→既有地图链→GameSession.saved_game）。
3. **`save/content.rs`**：`stored_zlib_uncompressed_len` 迁入读侧单源＋`read_savegame_auto_len`（stored 形长度探测；真 deflate 档显式错误——E-0119 未决⑤）。`glue/sp_meta.rs` 改引单源（逻辑零变化）。
4. **`menuflow/runtime.rs`**：`loading_gate_pending` 字段（(11,0) 臂栅前登记、屏 1 切入钩 mem::take 消费进 enter_loading_screen——带门 bit9 接线）；`(11,0)` 臂 game_type_flags 同源一次计算（return_screen==10→`LM_LOAD_FLAGS_LITERAL`，else→`LAN_HOST_ENTRY_FORMS[0].flags`）并落交接载荷；Skirmish 臂请求落 `game_type_flags: 0`。
5. **`menuflow/lmload_e0338.rs`** 档头缺席面注记更新（世界相位承载已接线；UNPROVEN 面维持登记）。
6. `menuflow/assemble.rs`（字段初始化）、`runtime_host/session.rs`（PlayRequest 字面补字段）、`tests/loadchain_e0338.rs` V9 字面补字段（机械）。

## UNPROVEN 不造面（登记）

- `FUN_6f283320` 12 参形逐参语义：`+0x379/+0x37c/+0x404` 实参域与 `[+0x430]` 失配门值域（未决③沿留）——S5 安装记录不承载产品值；失配门不评。
- `FUN_6f2c5980`（LMLoad 存档装载准备）体未取＝洞登记——产品读面复用 CSaveGame 读原语域（E-0329③ 同域），不冒充其体内序。
- 存档内容→世界状态应用＝world_state 域沿留（GameSession 只携带 wire 面，不派生单位/触发器行为）。
- 真版 `.w3z`（内容域帧未开档 E-0119 未决⑤）读失败＝显式 `SessionError::SaveRead`，不静默。
- 嵌入地图路径按装载链存在门语义消费（安装根解析＝组合根承载域，沿留注记；`game_client/main.rs` 本窗零触碰——该文件有他窗在途未提交改动）。

## 验证结果（定向；全量未跑——多窗口令 2026-12-05）

- `cargo test -p war3 --test menu_lmload_savedgame_e0338`：**5/5 绿**（t1 摘要钉＋S5/S7 行机械引用；t2 自产存档往返＋安装记录投影；t3 存档局路由→Started→saved_game 面→WaitWorld→begin_world→WorldInitialized；t4 显式失败三面；t5 常规局零存档面＋三常量对合）。
- `cargo test -p war3 --test loadchain_e0338`：**10/10 绿**（同域回归；V9 字面补 game_type_flags:0 机械改动）。
- `cargo test -p war3 --lib savedgame`：**2/2 绿**（模块单测：门位单源三面对合／S5 在场支投影）。
- `cargo check -p war3 --lib`／`--bins`：EXIT=0 绿（唯一 warning=prmaps_patrol.rs `erefs` 既有面，非本刀）。
- **补跑（额度恢复后第二班）**：`cargo test -p war3 --lib menuflow::` **134/134 绿**（含 e2e_t8 增补三断言：读档源交接 `game_type_flags==SAVED_GAME_GATE_BIT`／装载屏带门拒建玩家带＋不注册就绪观察者＋`BandGateSavedGameSkipped{0x200}` 事件在案／`loading_gate_pending` 已被屏 1 切入钩消费）；`menu_lmload_savedgame_e0338` 5/5、`menu_lmload_e0338` 8/8、`loadchain_e0338` 10/10、`menu_lan_e0325` 5/5、`menu_lan_ingame_e0325` 5/5 全绿；`cargo check -p war3 --lib --bins` EXIT=0。
- **fmt 收口**：本刀三件（`game_session/savedgame.rs`、`save/content.rs`、`tests/menu_lmload_savedgame_e0338.rs`）被 fmt 窗注明不干净归本窗——已 `cargo fmt -p war3` 归一，`--check` 0 diff。
- **仍未跑**：全量（多窗口令 2026-12-05 口径）。
- 修正记录：套件初版两处 `session.game_type_flags()` 断言超域（GameSession 无该 getter——game_type_flags 在 LoadSession 层消费后不透出），删断言改由 saved_game 面在场性证明路由命中，复跑绿。
