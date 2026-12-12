# PAUSE-PLAY-FIX-W：game_session_pause_play_e0213_e0229 套件基线同步窗（编译红修复）2026-12-12

## 目标

PREFS-BAND-W（311f6c1b）移交欠账清算：218ceacb（R191）`PlayRequest` 增 `game_type_flags` 字段后本套件构造未同步＝E0063 编译红。基线同步性质窗：零产品行为改动、零新 REA job、零新 E-ID、`crates/war3/src/` 零触碰。

## 开工对账

- 基准哈希动前 certutil 实跑一致：War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`。
- `git log 218ceacb..HEAD` 对该测试件零提交＝欠账未被处置；origin＝218ceacb（PlayRequest 增字段），测试件最后落库 341ed563。
- 修复前实跑红读数（`cargo test -p war3 --test game_session_pause_play_e0213_e0229 --no-run`）：恰 10×E0063 missing field `game_type_flags`（行 189/240/245/250/255/286/302/320/338/367），与移交一致，无其他红。

## 证据 ID / 资源依赖（全部在库复读，零 REA job）

- E-0338 S3 双形表（`game_type_flags` 值域定谳；load.rs `PlayRequest.game_type_flags` doc 在档转录）：LAN 读档源直调形＝0x200 字面（`LM_LOAD_FLAGS_LITERAL`）／LAN 创房源＝1（`LAN_HOST_ENTRY_FORMS[0].flags`）／Skirmish 9 参形全值 UNPROVEN 产品传 0。
- E-0331 Q10b（字段名域 `[setup+0xa0]`）；E-0213/E-0229（套件本身两刀域）；E-0211 增补J3（脚本读序 `FUN_6f1f0910`＝顶名直查→`scripts\` 前缀回落）；E-0130（语料重打包基线既知）。

## 逐红清单与修复依据

**① 10×E0063（移交欠账本体）**：10 处构造补 `game_type_flags: 0`＝Skirmish 臂产品形（menuflow/runtime.rs Skirmish 臂同值 0，218ceacb 提交面）——bit9 清＝带门证据（E-0287 EV2 事实⑫）；存档局路由前置不命中＝与字段引入前行为等价，各负例（Replay 分流/Idle 分流/存在门/门位清位）原意零漂移；gate_bit 真值表四处与判定无涉取同值。头部 `//!` 基线同步注记＋逐点依据注释。

**② 班中新红一笔（编译修复后首次现形，非移交清单）**：`play_request_dota_missing_script_skip_door` 红于「DotA 默认政策应失败于缺 j，得 Started」——重打包 DotA v6.83d 语料顶名 `war3map.j` hash 零命中、`scripts\war3map.j` 3,169,637B 在档（load.rs run() 第 8 站 `scripts\` 前缀回落臂命中→链路正确 Started；产品行为正确＝非产品 bug 零移交）＝缺 j 负例前提被语料漂移破坏（旧基线语料缺 j，套件落库时走语料缺失 skip 门故从未现形）。修复＝套件既有 skip-with-reason 门扩**语料漂移门**：前提＝`MapArchive`（HM3W 容器形，load.rs:507 装载链同源；裸 `Archive::open` 不识 .w3x 0x200 地图头）与 run() 第 8 站同序双臂可读取探测（顶名→`scripts\` 回落；read 非 contains 口径——`MapArchive::contains` doc「条目存在≠可读取」）；任一臂可读→skip-with-reason 不充绿不误红；两臂皆空读（＝链路 `Failed(ReadScript, MissingFile)` 前提成立）时负例断言照常生效。

## mapload_e0212 8 红定性（任务④）

用户 Temp 通道实测 **11/11 EXIT=0**＝移交「8 红」不属产品问题亦不需改件：系直跑通道（target/ 内 exe）撞 360 写盘护栏的通道依赖红（本套件 `booty_path` 直写 `temp_dir()` 根同通道实测通过＝「同 exe 拷用户 Temp 即过」在档口径）。mapload_e0212 零触碰；WSIM-W8 R245 同报同定性。

## 验证结果

- 本套件 **8/8 EXIT=0**（rustfmt 后最终字节复跑；CRLF 恢复后复跑亦 8/8）。
- skip 门 --nocapture 实证：输出「skip-with-reason：语料 DotA v6.83d.w3x 现可读到脚本（顶名或 scripts\\ 回落臂在档，重打包后缺 j 负例前提失效）」，1/1 ok。
- 同域回归八套件全绿（run_test_temp.sh 用户 Temp 通道实际输出）：game_session_e0212 9/9、camstate_e0213 16/16、ingame_lifecycle_e0213_e0177 11/11、glue_cases_skirmish_e0229 16/16、loadchain_e0338 10/10、slot55_loading_e0165 11/11、slot55_loading_band_e0287b 23/23、menu_lmload_savedgame_e0338 6/6（全 EXIT=0）。
- `cargo check -p war3 --lib` EXIT=0 零警。
- rustfmt 触及件二跑收敛幂等（sha256 `951b3d43…` 双跑一致）。
- 行尾守恒：blob i/lf 不变；盘面经 Edit 工具 CRLF→LF 归一后按检出形恢复纯 CRLF（437 CRLF/bare 0＝触前 w/crlf 形还原）；diff +42/−2 全为内容级小块，无整文件行尾翻转。
- 全量未跑（多窗口令 2026-12-05）；evidence_index_format 未跑＝索引表未动。
- 测试执行通道＝本机 target 内禁执行测试 exe→`cargo test --no-run`→拷用户 Temp 执行（`.local/run_test_temp.sh`）。

## 未决项（移交）

1. DotA 缺 j 负例当前语料态下不可测（前提失效走 skip 门）——若语料恢复缺 j 形或另备缺 j 语料档，负例断言自动复效；不新造语料（归 E-0130 语料域）。
2. `game_type_flags` 非 0 双形（LAN 读档源直调 0x200／LAN 创房源 1）落测面归 E-0338 域窗（menu_lmload_savedgame_e0338/loadchain_e0338 已在档承载，本窗不重复）。
3. mapload_e0212 直跑通道 code 5 红面维持在档口径（2026-12-10 环境护栏）；如需彻底消面可按 game_session_e0212 子目录配方适配（temp 子目录直写），归其域窗（本窗零触碰）。

## 账目

- `crates/war3/tests/game_session_pause_play_e0213_e0229.rs`（+42/−2，唯一触及件）。
- `.zcode/plans/pause-play-fix-w-20261212.md`（本件，新件纯 LF）。
- 零 `crates/war3/src/` 触碰、零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn。
- EVIDENCE.md／TRACKS.md 不在本窗文件域（索引 token 归收班窗，R186/R189/R224/R242 先例）。
- 他窗在途件（render frameui/walk.rs+mod.rs、audio.rs、script_runtime/tick_exec/state.rs、tests/audio_sm_console_e0279.rs、tests/common/native_ledger.rs、WSIM-EV11 ws18 系 evidence、plan-sess_30216a08）零触碰零卷入。
