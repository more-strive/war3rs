# LMLOAD-SAVEDGAME-ACCEPT 任务记录（E-0338 存档读取交接验收窗，2026-12-11）

## 目标

验收 E-0338 LMLOAD-SAVEDGAME-W（R191，`218ceacb`＋补跑收口 `142d85b1`）存档读取交接链是否经
正式入口完成六事实：①屏 10 LMLoad case0 `.w3z` 读取请求进入会话装载入口；②存档局路径保留
0x200 flags 并进入已证实的会话注册和装载泵；③`(return_screen=10)` kind=0 读档局交接与 kind=1
退房回屏路径不混淆；④CSaveGame 内容读取、嵌入地图链、WaitWorld、WorldInitialized 状态推进
单一来源；⑤缺地图域文件/坏 ChunkStream/空存档/名称不匹配输入按既有证据进入受控错误面；
⑥UNPROVEN 面（12 参形逐参语义/`FUN_6f2c5980` 体/状态应用）不写成已完成事实。

## 基线与身份

- 开工 HEAD=`142d85b1`（工作树 clean；任务书基线 `d1365b72` 实为父提交，实读 HEAD 为准）。
- 基准哈希动前 certutil 实跑一致：War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`。

## 证据 ID

- E-0338：G3-2（存档局门 `[ecx+0xa0]&0x200`）＋增补 LMLOAD-EV S3（读档源 0x200 字面直调形）/
  S4（return_screen=10 来源）/S5（存档局支全支）/S7（存档名安装体）/S6（StartGame 臂不分叉）
  ＋消费注记（LMLOAD-W R190／LMLOAD-SAVEDGAME-W R191）。
- E-0329③（CSaveGame 读面 `FUN_6f2dbb90`／sp_meta 同源）。
- E-0287 EV2 事实⑫（带门 bit9 不建带不注册观察者）。
- E-0325 C4/C5（LAN 四屏交互／退房哨兵 0x11）。
- E-0231 事实B（世界终门形；loadchain_e0338 V10 同法）。
- 钉值摘要 `evidence/summaries/e0338ev4-lmload-ev.txt`（110/110 PASS，sha256 `226a1d8e…5658c`）。

## 改动范围（仅测试与账目，零产品码）

1. `crates/war3/src/menuflow/lan.rs`（在途文件）：新增 lib e2e_t9（正式菜单入口整链：屏 10 OK→
   屏 11 StartGame→交接载荷→组合根 `root.join` 解析〔game_client main.rs 同序〕→`LoadSession`
   存档局路由→WaitWorld→`WorldEntryChain::begin_world`=WorldInitialized；含泵 load_request/
   observer 布防断言）＋e2e_t10（kind0/kind1 不混淆：Cancel 零交接零 pending＋哨兵 0x11＋重入
   交接）；rustfmt 同步 e2e_t8 尾 2170 既有漂移区（与 HEAD blob 逐字节一致后重排，零语义）。
2. `crates/war3/tests/menu_lmload_savedgame_e0338.rs`（在途文件）：T4 增 (d) 空存档（0 B）/
   (e) 空嵌入名两失败向量＋新增 T6（sp_meta 列表面×会话路由读面单源对合）。
3. 账目：`docs/evidence/e0338.md` 验收注记三（LF 追加）／`docs/tracks/tr-glue.md` ⓪ 验收 clause
   （CRLF 1:1 替换）／台账 R192 节（LF 追加）／本记录（新件 LF）。

## 输入向量（关键验收向量）

- 整链正例：TEMP 子目录合成台（BootyBay 真语料提取为嵌入地图＋自产 `.w3z` map_name=嵌入地图
  绝对路径）＋真实点击链（2→8 输名→10 注入 scan 双条目自动选 1→OK→11→StartGame）。
- 交接/泵断言：`game_type_flags==0x200`、`gate_bit()`、路径尾 `.w3z`、`load_request.flags==
  PLAY_REQUEST_GATE_BIT`、`game_start_observer_armed`、三 LoadingEvent 在案。
- kind 不混淆：Cancel 臂后 `play_handoff=None`＋`loading_gate_pending==0`＋`loading=None`＋
  `return_screen==0x11`；重入后 StartGame 交接 0x200。
- 失败面：缺席存档→Locate/MapNotFound；非存档字节→ReadSave/SaveRead；嵌入地图缺席→Locate
  指嵌入路径；0 B 空档→ReadSave/SaveRead；空嵌入名→ReadSave/SaveRead「嵌入地图路径」。
- 单源对合：同一字节流 `sp_meta::extract_w3z_metadata` 与 `read_savegame_auto_len` 产物逐值一致
  （map_path/slots/版本字）。

## 验证结果（定向；全量未跑——多窗口令 2026-12-05）

- `cargo test -p war3 --test menu_lmload_savedgame_e0338`：**6/6 绿** EXIT=0（T1–T5 既有＋T6 新
  ＋T4 两新向量；0.02s）。
- `cargo test -p war3 --test loadchain_e0338`：**10/10 绿** EXIT=0。
- `cargo test -p war3 --lib menuflow::lan::tests::e2e_t`：**10/10 绿** EXIT=0（t1–t10，新增
  t9 3.3s/t10 3.2s）。
- `cargo test -p war3 --lib menuflow::`：**136/136 绿** EXIT=0（134→136；59.8s）。
- `cargo test -p war3 --lib savedgame`：**3/3 绿**（模块 2/2＋e2e_t9 名称命中）。
- `cargo test -p war3 --test menu_lmload_e0338`：**5/5 绿** EXIT=0；`menu_lan_e0325`：**8/8 绿**
  EXIT=0。
- `cargo check -p war3 --lib`：EXIT=0（1 告警=prmaps_patrol.rs erefs 既有件，非本刀）。
- `cargo check -p war3 --lib --tests`：编译红两件＝**既有断裂**（与本窗零文件交集，登记不代修）：
  ①`game_session_e0212` E0004＝`218ceacb` 给 `game_session::Transition` 新增 `SaveRead/
  SavedGameInstall` 两变体未更新该测试穷尽 match（调用点=其 `transition_label`/match 表；预期=
  补两臂；实际=编译红；归属=LMLOAD-SAVEDGAME-W 功能线窗修配）；②`melee_stopmap_e0269` E0004＝
  TriggerJournalOp 三新臂未入其 match（对局线域，台账 R183 段已记 HEAD 即红）。
- fmt：触及两件 rustfmt 幂等（`cargo fmt -p war3 -- --check` 余唯一残留=他窗未跟踪件
  `tests/tmp_dota_boot_probe_20261211.rs`，禁碰）；行尾守恒（lan.rs 纯 LF 2857→3154、套件纯 LF
  515→620，HEAD blob 同基 LF）。

## 未决项与登记（沿留移交）

1. 既有断裂两件（上节④）＝归属窗修配，本窗零触碰。
2. `capture_savegame` 写 `container_name` 入 `content.map.map_name`（world_state.rs:568）而装载
   路由/`sp_meta` 同字段读作嵌入地图路径（E-0329③）——同一 wire 字段双语义张力，归属
   save/world_state 窗裁决（本窗零触碰，`restore_savegame` MapMismatch 为模型层门既有覆盖）。
3. 嵌入地图相对路径（真档形）按进程 CWD 存在门消费＝组合根承载域沿留不变（前窗注记口径；
   game_client/main.rs 非本窗文件域）。
4. 屏 10 选中行回调走 `_` 支（`set_map_path` 无 `.w3z` 元数据直读）＝E-0325④ 槽 55 绑定
   MapInfoPane 的 selection 回调身份未取证，登记不造。
5. S5 `[+0x430]` 失配门值域 UNPROVEN（未决③）——产品不评不造；名称不匹配模型层受控面=
   `world_state::restore_savegame` MapMismatch（save_restore_p2 既有）。
6. 12 参形逐参语义／`FUN_6f2c5980` 体／存档内容→世界状态应用＝UNPROVEN 沿留原样（未决③⑧）。
