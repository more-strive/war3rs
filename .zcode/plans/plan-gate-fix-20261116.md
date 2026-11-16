# 门禁修复刀（2026-11-16 晚）：语料基线定性 + HUD 裸名域回归修复 + WARP 门禁漂移收口

任务令（用户）：「先修正语料基线和全量测试门禁，再完成 JASS 执行闭环、对象数据合入、单位/寻路/战斗/AI，最后才是 P3 全客户端一致性与 P4 打包验收。」本档=第一阶段（门禁）。

## 目标

`./war3rs.ps1 test` 在本机确定性全绿：清零全量跑红集（实测 4 红目标 9 挂）+ 关闭 WARP 适配器可用性随 PATH 漂移类。

## 起点（本窗全量实测，cargo test --workspace --no-fail-fast）

212 目标 ok / 4 红 / 2085 过 9 挂：

| 红目标 | 挂数 | 根因 |
|---|---|---|
| baseline_corpus_audit | 1 | 散文件实测 36 vs 登记 33（Maps 两图+LastReplay.w3g 回流） |
| game_host_chain_e0212_e0209 | 3 | 缺失纹理四名族（EscMenuBackground 等） |
| game_hud_e0209 | 3 | 同上 |
| game_hud_render_e0209 | 2 | 同上 |

注：e0236 时代（2026-11-16 早）的 runtime_assembly×1 已由后续提交勘正（jass-tick-execution 期望 Closed）；render_e0135×3 本会话 WARP 可枚举未红（漂移类见下）。

## 证据 ID（全部既有在库，零新 REA job）

- E-0183①（war3skins 键空间=裸名 267 键直等实证）；E-0223⑤（FUN_6f0c11e0 补名端锚：名缺 '.' 补 '.blp'）；E-0107:106（WARP 不可枚举根因=PATH 上 Windows Kits 10.0.19041.0 旧版 dxcompiler.dll→DxcCreateInstance E_NOINTERFACE→dx12 InstanceError；「环境级修复归属（PATH/InstanceDescriptor）留编排窗裁决」）；E-0130 U3（语料变更重登记循环纪律）；E-0209/E-0193⑧（HUD 裸名纹理族）。

## 刀面一：语料基线（36≠33）——**让路他窗，本窗只定性不落码**

- 查证：三件回流文件（Maps\2_20260811174946.w3x=adc1c95b…/Maps\DotA v6.83d.w3x=326d7ea8…/Replay\LastReplay.w3g=e13d5b0b…）与 2026-11-13 增补登记哈希**逐位同物**；Maps/Replay 目录创建于 2026-11-16 20:03-20:08（文件 mtime 保留源时间=整目录拷贝动作，非测试产物）；全库其余会话 idle。
- 在途冲突：`crates/war3/tests/baseline_corpus_audit.rs` 出现他窗未提交活笔（20:09:50，方案=计数范围显式排除 Maps/Replay 子树、LOOSE_FILES 维持 33，与头注「Maps/Replay 是独立地图/回放语料，不属于该散文件基线」口径一致）。按协作纪律本窗不碰不代提交；带其编辑实跑 baseline_corpus_audit 1/1 绿（修复方向有效）。
- 本窗无文件改动；处置归属=该在途刀（其 docs/登记收口由其完成）。

## 刀面二：HUD 在场核验裸名解析域回归修复（本窗落码）

- 根因：0561f618 补名微刀（E-0046 消费）把 frameui 入表纹理名补 '.blp' 后，`game_hud.rs` 在场核验以完成名查 war3skins 裸名键域全 miss；该刀当轮验证未含 game_hud 族=跨域消费方回归逃逸。
- 修复（`src/game_hud.rs` 在场核验段）：两域各键形各查——原样查（显式带点直键口径不变）→ miss 后按补名逆形式查（`strip_suffix(".blp")` 且剥后无点）；重映射键=DrawList 完成名、值=皮肤路径不变（四对值逐位不变=解析正确性锚）。
- 测试键形随落地面更新：`tests/game_hud_e0209.rs` 两测（first_frame_structural / first_frame_skins_domain_gate）期望键 `EscMenuBackground`→`EscMenuBackground.blp` 等（值零变化）；game_host_chain/game_hud_render 只钉 len==4 零改动。
- 验证：三套件 15/15 绿。
- 沿留：E-0223⑤ 完成链与 E-0183① 裸名链在原版分型体（FUN_6f193690→装载）内部的索引方式未逐体——产品面两键形各查为复合选择，不宣称与原版等价（e0046.md 增补节注记）。

## 刀面四：objdb_e0229 临时容器竞态修复（本窗落码，门禁 run2 实证）

- 现象：官方门禁 run2 `objdb_e0229::effective_missing_and_failure_paths` 挂——`打开 Human01: UnexpectedEOF`（run1 同代码过=调度型竞态）。
- 根因：`human01_w3u()` 临时容器名 pid 后缀只隔离**跨进程**第二实例（2026-11-15 实案修的维度）；**同进程内 cargo test 多线程并发**共用 pid 名——3 个测试并发 write/open/delete 交错 → 半态文件 EOF。
- 修复：pid×原子序号（AtomicU32 fetch_add）每次调用唯一名；同族普查=`installroot_e0218 temp_root` tag 互异（missing/fake/missdll/wronghash）无碰撞面不修、`mpq_e0093` local/gate 两前缀各单测试用不修。
- 验证：objdb_e0229 4/4 绿（run2 红位形消除）；属测试基建面零行为证据需求。

## 刀面三：WARP 门禁漂移收口（本窗落码，e0107 环境级修复归属落地）

- 单一源：`src/render/mod.rs` `headless_instance()`——`wgpu::InstanceDescriptor.backend_options.dx12.shader_compiler = Dx12Compiler::Fxc`；替换全库 16 处 `Instance::new(new_without_display_handle())` 直构点（src：menu_preview/game_client×2/runtime_host/render::shell；tests：11 文件）。
- 锚相容：全部 WARP 帧哈希锚按 FXC 路径（PATH 剥 Kits 配方）钉值——render_e0135 8/8+render_terrain_gpu/render_direct/render_frame3d/font_pixels/render_game_frame/frameui/render_terrain_texture/p1_menu_chain/game_hud_render/game_host_chain 共 11 套件 70 测全绿零漂移。
- 免疫验证：PATH 前置注入 `C:\Program Files (x86)\Windows Kits\10\bin\10.0.19041.0\x64`（毒源 dll 在位）复跑 render_e0135 8/8 绿——修复前该条件=InstanceError→AdapterUnavailable×3 红。「WARP 可用性会话间漂移先跑再判」类关闭；「PATH 剥 Windows Kits」手工配方退役（历史口径保留）。
- cargo check -p war3 --all-targets 与 --features "render fontraster" --all-targets 零新警；rustfmt --edition 2021 --check 18 触及文件 clean。

## 验证结果

- 定向：game_hud_e0209 8/8+game_hud_render_e0209 2/2+game_host_chain 5/5；WARP 族 11 套件 70 测；baseline_corpus_audit（带他窗在途编辑）1/1。
- 全量官方门禁 `./war3rs.ps1 test`（powershell.exe 显式调用）：见提交信息（本档收口时以实跑输出为准，不预先宣称）。

## 未决项

1. 语料基线收口（docs 三联动+提交）归属他窗在途刀；若其停滞由归属窗续收。
2. 原版分型体内部两域索引方式（FUN_6f193690 装载带逐体）=取证候选，非阻塞。
3. 门禁后推进=任务令第二阶段：JASS 执行闭环（TRACKS TR-BATTLE 可写队列）。

## 文件清单（本窗）

改动：src/game_hud.rs、src/render/mod.rs、src/bin/menu_preview.rs、src/bin/game_client/main.rs、src/runtime_host.rs、src/render/shell.rs、tests/game_hud_e0209.rs、tests/objdb_e0229.rs + 11 测试文件（Instance 替换）；docs/evidence/e0046.md、docs/evidence/e0107.md、docs/TRACKS.md（两行）；本档。
不碰：tests/baseline_corpus_audit.rs（他窗在途）。

## 第二阶段：JASS 执行闭环·刀一（E-0211 增补W，2026-11-16 晚；取证+消费同刀）

- 静态闭包盘点（真档 war3map.j 21075B 直读+blizzard.j/common.j 提取对拍）：config 全链 native 清单=V 已落 6 名+新增 10 名（InitCustomPlayerSlots/InitAllyPriorities/BJ 包装链展开）。
- 取证：jobs×3+raw×4（首投冷态 target_unavailable×10 如实记档；warm 恢复后 70ms）+摘要 e0211w-cfgpath-callees.txt。核心事实：FUN_6f1d03d0 玩家句柄解析器（tag 门失败静默 no-op）/玩家槽写域表/GetGameTypeSelected 字节直读（host+0x30+0x34 清 bit3）/SetStartLocPrio 记录+0xbc 条目存储/ConvertPlayerColor=恒等族块内既有。
- 落码：tick_exec 十 native 臂+PlayerSlotRecord+players_state/game_type_selected+prio 域+player_slot_of。
- e2e 推进：**Booty Bay config 至完成**（码 1）；main 停点不变 CreateMIDISound@0x6f1de400（音频面=下一刀）。
- 验证：jass_tick_exec 13/13+world_entry_script 8/8（bin 双跑 needle 更新）+JASS 族 9 套件 116+域回归 60+lib 288+index_format 5 全绿；全量门禁见提交信息。
- 并行窗协作：他窗同任务书在途三刀（linker rust-lld/vm_exec JASS 独立执行域/object_merge 对象数据合入）与本刀零文件重叠；本窗 zz_scratch 曾以坏态堵共享构建被他窗 .hold（53 条惯例）——认账修复后即删。
- 沿留：W-①..④（+0x34 写方/聚合位掩码源/容器机械/句柄表体）；音频面（CreateMIDISound/CreateSoundFromLabel/StartSound/StopSound）+unit 面（CreateUnit 族）+trigger 注册族（TriggerRegisterGameStateEvent 等）=main 深化后续刀。

## 第二阶段收官（JASS 执行闭环班 W/X/Y 三刀，2026-11-16 深夜）

| 刀 | 提交 | 面 | Booty Bay e2e 推进 |
|---|---|---|---|
| W | 5182aabe | config 路径十名（玩家域/prio 域/game_type 字节直读） | config **至完成**（码 1） |
| X | 9fa8c519 | 音频五臂+相机界五臂（声音域/==2 特例/折叠域布局钉定） | main 停点 CreateMIDISound→CreateUnit |
| Y | 8cd1d2cc | 单位面六臂+UnitEvent 域勘正（M② 表扫域过窄双带补全） | main 停点 TriggerRegisterUnitEvent→**SetPlayerAlliance@0x6f1f6030** |

- 门禁：run3（门禁修复刀）exit=0；run5（W+X）exit=0 220 套件；run6（Y）见提交收口。
- 并行窗：同任务书分轨（彼=vm_exec/object_merge/movement/combat/E-0239；我=JASS 闭环三刀）；两次同行 EVIDENCE 混编外科 blob 处置；其 92c8acc9 曾把本窗工作树 X 段一并入库（如实记档，无损失）。
- 下一刀就绪面：InitBlizzard 带（SetPlayerAlliance@0x6f1f6030 首停点；后续=Rect/force 族/DNC 触发注册/GetPlayerSlotState 等闭包 60 名清单在 e0211w 摘要消费面段）。
