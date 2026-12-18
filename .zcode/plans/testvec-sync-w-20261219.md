# TESTVEC-SYNC-W 任务记录（audio 台账轮 90·破编译修复窗＝集成测试陈旧向量同步落码）

日期：2026-12-19｜窗口类型：写码窗（破编译修复·集成测试向量同步）｜模型：GLM-5.3-Flash
调度基点：HEAD=d65e3bd4b（AUDIO-TESTINV-W 轮 89 落库点）

## 目标

消费 audio 台账轮 89 节沿留移交「新登记＝四测试目标两红向量陈旧破面（E0063×5 game_type_flags＋E0004×1 TriggerJournalOp 三变体·归破编译修复窗/各域窗）」——本窗即该修复窗：

1. `crates/war3/tests/game_host_chain_e0212_e0209.rs` 5×E0063＝`war3::game_session::PlayRequest` 缺 `game_type_flags` 字段（L230/505/534/559/589）——按证据补字段实参；
2. `crates/war3/tests/trigger_journal_e0211_e0231.rs` 1×E0004＝`TriggerJournalOp` 三新变体 `PurchaseRequested`/`SellUnitEmitted`/`SellUnitFireCore` 未覆盖——按证据补 match 臂；
3. 验收＝`cargo check -p war3 --test` 双目标 EXIT=0＋实跑 `cargo test` 记录红绿（红＝按证据修断言或登记未决，不硬凑绿）。

## 对账（开工）

- `git fetch` 后 origin/main==HEAD==d65e3bd4b＝调度基点同值·零前移；`sentinel --fix`＝clean（index == HEAD tree）。
- 台账末节（HEAD blob 纯 LF）现读轮 89＝零撞号取轮 90。
- 盘面唯一在途件＝`?? evidence/parsers/probe_render_sdbhost6_ev.py`（RENDER-SDBHOST6 族·他窗）＝零触碰零卷入。
- 任务面未被任何窗消费（git log 零新提交）＝空洞成立，正常开修。

## 证据 ID 与依赖（查库先行·零新 REA job）

| 面 | 证据/来源 | 用法 |
| --- | --- | --- |
| `game_type_flags` 字段定义 | 218ceacb6（R191 LMLOAD-SAVEDGAME-W）diff 直读：`PlayRequest.game_type_flags: u32`（`[setup+0xa0]` 域；LoadSession 装载同值·getter 注记 E-0338 G3-2 门 bit9＝`savedgame::SAVED_GAME_GATE_BIT` 单源） | 字段类型/域语义 |
| 值域 | 20d1a27d2（LOADCHAIN-W）：normalize_session_mode 0x200→0 等；菜单 (11,0) 臂 return_screen==10→0x200 字面＝读档源／else→1＝LAN 创房源／Skirmish 臂请求传 0（bit9 清＝带门证据）；e0338.md S3 双形表 | 值域注记原文（档头注记逐字复引先例套件） |
| 既有消费形（先例） | `crates/war3/tests/game_session_pause_play_e0213_e0229.rs`（12-12 PAUSE-PLAY-FIX-W 基线同步）：档头注记形＋逐点「Skirmish 臂形（E-0338 S3 值域：bit9 清＝带门证据；全值 UNPROVEN 不冒充）＋`game_type_flags: 0`」 | 本窗五点修复形 1:1 对齐 |
| 三变体定义 | d37481428（DOTA-PURCHASE-W）journal.rs diff 直读：`PurchaseRequested{seller:i32, buyer_slot:Option<i32>, unit_id:i32}`／`SellUnitEmitted{unit:i32, buyer:i32}`／`SellUnitFireCore{key:u32, source:i32, source_valid:bool}`（E-0256 增补十一·0x8030D 单键发射） | 变体名与字段面 |

## 实现范围（只触两测试文件）

1. **game_host_chain_e0212_e0209.rs（+16/−0）**：
   - 档头加基线同步注记段（对齐 pause_play 先例形：218ceacb 增字段＋E-0338 S3 双形表＋Skirmish 臂产品形传 0 理由——门位判定/分流/失败面与存档局路由无涉，各场景原意零漂移）；
   - 五构造点（原 L230/505/534/559/589）逐点补「Skirmish 臂形（E-0338 S3 值域：bit9 清＝带门证据；全值 UNPROVEN 不冒充）。`game_type_flags: 0`」（行注记＋字段两行×5＝10 行）。
2. **trigger_journal_e0211_e0231.rs（+5/−0）**：
   - `kind()` 尾补三臂 `PurchaseRequested`/`SellUnitEmitted`/`SellUnitFireCore`（名映射臂形＝既有形）＋消费注记两行（DOTA-PURCHASE-W d37481428·E-0256 增补十一·基线同步本窗）。

零逻辑代码改动、零断言值改动、零 crates 产品面触碰、零重构。

## 验证结果（实际输出）

1. `cargo check -p war3 --test game_host_chain_e0212_e0209 --test trigger_journal_e0211_e0231`＝**EXIT=0**（两红破面清零；warning 2 笔＝既有测试代码 unused `t`（L178）/`outer`（L337）＝零星族·编译红挡住时不可见·按沿守纪律不清）。
2. `cargo test -p war3 --test trigger_journal_e0211_e0231`＝**5/5 绿**（journal_full_chain_and_same_due_order/nested_trigger_execute_reentrancy/gate_pause_and_registration_reject_edges/replay_tape_determinism/trigger_sources_pinned）——E0004 修复面完整闭合。
3. `cargo test -p war3 --test game_host_chain_e0212_e0209`＝**3/4**：`chain_load_pause_present_exit_resume_booty_bay`/`repeat_entry_releases_old_session_and_rebuilds_textures`/`failure_and_unsupported_branches_stay_structured` 绿；`hud_present_dual_path_bit_identity_dota` 红（见未决项）。
4. `rustfmt --edition 2021 --check` 双触及件＝**EXIT=0 幂等**。
5. 运行通道：TEMP/TEMP 指项目子目录 `.local/testvec-sync-w/tmp`（code 5 防护·项目记忆配方）；PATH 前置工具链真身目录。
6. **全量未跑（多窗口令）**——只跑本刀触及目标＋同域 HUD 家族三套件（调查用，见下）。

## 未决项（登记移交·不硬修）

**hud_present_dual_path_bit_identity_dota 陈旧基线红（归 HUD 域窗）**：

- 红点：L634 `assert_eq!(stats.quads, 18, "DotA HUD 首帧语料钉值（E-0223 2026-12-01 CornerSize 勘误：CinematicPanel 18）")`——实得 **12**。
- 定谳＝钉值陈旧两代：998d0f819（E-0223 CornerSize 勘误）钉 18→54b4ca05b（12-12 WORLD-BLANK-W）CinematicPanel ctor 期隐藏勘正＝首帧基线翻 0 并同步六套件（game_hud_e0209/render/world/session/battle_hud_e0333f/hud_cinepanel_ctorhide）——**本套件当时已被 218ceacb（12-11）编译破面挡＝不在同步名单＝跨域消费逃逸**；54b4ca05b 后 HUD 域约 28 笔产品演化（e9df2f937 CAM-CONSOLE 控制台贴图面/750727121 资源栏/53528a030 空选遮盖/252e43467 上栏/8d80e5185 选中态等）。
- 构成吻合旁证：姊妹套件 `game_hud_world_e0209`（**现跑 3/3 绿**）钉「ctor 四帧基线 **12**＋空选背包遮盖 1（E-0333 空选产品规则）＝13」（其面含 world-apply）；宿主链面无 world-apply＝实得 12 恰同基分解。
- 不代修理由：①单改 quads 18→12 后 `proof.quads==18` 必红、`skins_resolved.len()==4`/`textures.len()==4` 现值未证（CAM-CONSOLE 加控制台贴图后 textures 计数大概率≠4）＝全构成重钉属 HUD 域重验证工作；②HUD 家族 HEAD 另带独立红＝`game_hud_render_e0209` `hud_first_frame_offscreen_render` L203「重复首帧应复用纹理在场核验缓存」**103≠71**（d06f1a104 12-18「HUD 纹理在场缓存」产品面·同为陈旧钉族·实跑取证）＝域窗在途演化中，本窗代钉有遮蔽真回归风险。
- 同域现役绿读数（调查取数）：game_hud_e0209 8/8 绿＋game_hud_world_e0209 3/3 绿＋game_hud_session_e0255 未跑到（fail-fast 截停于 render）＝域窗接手时自行补读。
- 移交面（轮 91 起·归 HUD 域窗）：hud_present 全构成重钉（quads/skins/textures/proof.quads/coverage 注记＋姊妹套件分解 join）＋game_hud_render_e0209 L203 缓存计数重钉。

## 账目

- `crates/war3/tests/game_host_chain_e0212_e0209.rs`（+16/−0）
- `crates/war3/tests/trigger_journal_e0211_e0231.rs`（+5/−0）
- `docs/tracks/tr-audio.md`（前沿行轮 90 1:1 锚替换·LF blob 行数守恒 13 行）
- `.zcode/plans/audio-asset-ledger.md`（轮 90 节尾追加·blob 纯 LF·显式 --base）
- 本任务记录（新件）
- 他窗在途件零触碰零卷入；工作件（tmp 目录/日志）留 `.local/testvec-sync-w/` 不入仓。

## 红线自查

零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 OCR/图像、零新 REA job/零新 raw/零新 E-ID、零 unicorn/执行台；只动两测试文件与其直接向量＋两共享档＋任务记录。
