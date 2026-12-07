# 后续并行开发提示词（2026-12-03 第十批·瘦身版）

用途：用户复制到独立开发窗口。本文件是派工建议，不代表实际认领，不启动窗口或 REA job。启动时必须重新核查最新 HEAD、证据与认领，已完成部分不重做。路径均相对仓库根 `d:\code\GameCode\war3rs`。

**快照**：origin/main＝本机 main＝`12a61a17`（fetch 核 0/0），工作树净（仅本派工档未入库）。本机 `12a61a17` 实测：lib 886/886；全量 `cargo test --workspace --no-fail-fast` 357 块 3793 过／3 败／0 忽略（`menu_panel_alpha_fix_e0307::warp_top_right_panel_parts_render_nonzero_at_stand` 1＋`world_entry_script_e0231::{booty_bay_corpus_lane_smoke, bin_script_lane_double_run}` 2）；`./war3rs.ps1 build` EXIT=0；`./war3rs.ps1 test`（fail-fast）照此预期 EXIT=101。桥级台账（`native_coverage_audit_e0211` `--nocapture`，设 `NATIVE_AUDIT_NAMES=1` 出各族名单）：1291 名＝ArmedOk 1199／ArmedReject 52／TableUnsupported 40（物品 33／地形 2／其他 5）。门日志在 `.local/progress-assessment-20261203/`（不入库）。

前件＝`parallel-development-prompts-20261201b.md`（第九批）＋审查记录 `review-fix-20261203.md`（其「未决」节是本批多条的出处）。**每窗先读 `.zcode/plans/dispatch-template.md`「窗口公共段」并照做**；下面每窗只写增量。

## 派工前须知（本节不贴给窗口）

- **开窗顺序**：①现在可同开＝GREEN-W（写码·测试面）＋ITEM2-EV、RNG-EV（取证，零构建）＋DOC-W（纯文档）。②GREEN-W 收班后＝WARP-BISECT（四棵隔离树冷编，吃 CPU，宜独占构建时段）；STOPMAP-W 与 GREEN-W 同在 `crates/war3/tests/`，与之错开。③AI-DRIVE-W 与 LAN-INGAME-W 都是独占写码窗、都要跑全量门，二选一先开，另一个等前者收班。
- **待用户裁决（不阻塞本批）**：㊀本机 War3.exe 运行口径——`AGENTS.md` 现行末条是 2026-11-13 15:58「恢复运行通道（窗口＋移出全部显示器＋只读探针）」，旧记忆记「11-13 深夜禁止」，两者相抵、先后未判；本批各窗一律零启动，但排「他机真机验收」之前请裁一句。㊁WARP 基线（part#13＝4446）：在档三份记录已把它归到上游 `45c1a4df`（E-0303 纹理寻址修正），但没有 A/B 实跑——等 WARP-BISECT 四树实跑后再裁是否重钉，此前任何窗不改该基线。㊂历次派工档是否入库（沿 `3b38219c` 先例一并提交）。
- **本批新增一条写码窗验证口径（建议，可否决）**：定向套件之外加跑 `cargo test --workspace --lib`——与全量门同一特性集（harness 统一），不另起 lib 构建，约半分钟量级；用来兜「集成套件绿、库内联测试红」——`4665b706` 那次三红就漏在这里。
- **跨机**：WARP 红在两台机器上落点不同——本机 part#13＝4331≠4446（#0/1/9/10/11/12 与钉值逐像素相同），他机（`22f6196b`）首个失败在 part#9＝2991≠2990。WARP-BISECT 的结论须注明机器，他机复核配方写进任务记录。
- **全量门只在主目录直跑才算数**；首链 LNK1104 风暴用 `cargo test --workspace --no-run` 循环预热（本机今天第 79 轮收敛；现成脚本 `.local/progress-assessment-20261203/warm_then_test.ps1`，纯 ASCII，可直接复用）。

### GREEN-W：跨域·写码（测试面修绿：world_entry 两红＋「未取证样板」改动态取样）

```text
你是 GREEN-W 窗：纯消费写码，只动测试面——修复 12a61a17 上 world_entry_script_e0231 的两处过时断言（R80 Preload 族入桥后，main 不再停在 Preload），并把「拿某个当下未取证 native 当拒面样板」的硬编码改成从桥级台账动态取样。零 REA job、零 War3.exe 启动。任务记录=.zcode/plans/green-world-entry-<开工日期>.md。
先读 .zcode/plans/dispatch-template.md「窗口公共段」并照做；本节未列的纪律以该档与项目记忆为准。
开工先 git fetch，核对本任务书引用的提交号与 E-ID 在 origin/main 上可见，再取基线；收班按双机纪律推送，并核对本地与远端一致。

- 权威面：docs/evidence/e0328.md M5（Preload 族契约＝R80 入桥依据）及其消费注记；docs/evidence/e0269.md §4（main 启动序）；docs/evidence/e0245.md §2–§7（world 入口脚本链）；现行实现只读对照＝script_runtime/misc_ui_flow_natives 的 Preload 臂与 world_runtime/misc_ui_flow 预载域。被作废读法：NativeUnsupported { name: "Preload", anchor: 0x6f1f_2020 } 与针 "script main: stop Preload @ 0x6f1f2020"（crates/war3/tests/world_entry_script_e0231.rs 约 733–745 行、852 行）——R80 已证其过时，review-fix-20261203.md「未决」节同此。
- 要做：①按证据重锚 main 出口——新预期值必须由证据契约机械推出（出口码／派发数／容器内容逐项注明依据节号），不得把本次实跑读数抄成期望；该文件 746–800 行四族容器钉值是在「停在 Preload」之后量的，逐项判「证据仍支持→保留并补注依据」或「依赖旧停点→按证据重钉，或转 Pending 并登记」。证据与实测不闭合处一律登记未决（地址＋输入输出），不改实现、不投 job。②在 crates/war3/tests/common/ 加只读助手：用 war3::jass::NATIVE_TABLE 与 TickExecCore::try_call(名, 空参) 现场分出「当下 TableUnsupported」再取样（分类口径同 native_coverage_audit_e0211.rs），替换 jass_tick_exec_e0211_e0231.rs 两处硬编码 GetAttacker／ForceEnumAllies 样板（a927d961 换上的仍是硬编码——这两名一旦入桥即再红）；全仓 grep 同型硬编码逐处同改；一族清零后对应用例应 skip 并说明原因，不得假绿。
- 验收来源：上述证据节号；修后 cargo test --workspace --no-fail-fast 的红面只剩 menu_panel_alpha_fix_e0307 一处（WARP 基线，不在本窗面）。
- 文件面：crates/war3/tests/world_entry_script_e0231.rs、crates/war3/tests/jass_tick_exec_e0211_e0231.rs、crates/war3/tests/common/（新助手）、同型硬编码所在的测试文件。不碰 crates/war3/src/、menu_panel_alpha_fix_e0307.rs、证据详情档事实正文（只许在 e0328.md／e0269.md 文末追加消费注记）、台账既有节。
- 验证基线：定向套件（两文件＋每个改动到的测试文件）＋cargo test --workspace --lib＋cargo check --workspace --all-targets＋单文件 rustfmt；收班正式数＝主目录直跑 ./war3rs.ps1 test（预期仍 EXIT=101，首个红＝WARP）、cargo test --workspace --no-fail-fast、./war3rs.ps1 build，任务记录写实际输出。他窗在途改 crates/ 则隔离树并注明基准。
```

### WARP-BISECT：菜单线·定因（四棵隔离树 A/B，零主目录改动）

```text
你是 WARP 窗：只读定因，不改产品码与测试基线——裁决 menu_panel_alpha_fix_e0307::warp_top_right_panel_parts_render_nonzero_at_stand（WARP 像素钉值）何时、被哪笔提交打破，并判「行为回归」还是「合法基线漂移」。全部工作在 .local/ 下的 git archive 隔离树里做（testdata 用 Junction）；主目录零改动。零 REA job、零 War3.exe 启动。任务记录=.zcode/plans/warp-bisect-<开工日期>.md。
先读 .zcode/plans/dispatch-template.md「窗口公共段」并照做；本节未列的纪律以该档与项目记忆为准。

- 现象（本机，12a61a17 实跑）：part#0/1/9/10/11/12 与钉值逐像素相同（7200/7800/2990/1728/1791/3690），part#13＝4331≠4446；他机（RTX 3060，22f6196b）首个失败在 part#9＝2991≠2990。钉值注记＝「E-0307 事实⑤读数」，位置 crates/war3/tests/menu_panel_alpha_fix_e0307.rs 约 613–629 行。
- 在档线索（复核后再用）：①测试文件末次改动＝2a8120cd（12-01 18:43，M10 第 78 轮，当时门绿）；②M12 的绿门（323 块 3248/0/0）不含 45c1a4df——M13 记录「相对 M12 增 45c1a4df +1 块 +1 测」，所以 92644a79 整树没人证过绿；③以 92644a79 为基的两棵互不相干隔离树（M13、W15）与基点 6932967a、297a59fd 都是同一读数 part#13 4331≠4446；④M13／W15／harness-json-strict 三份记录都把它归到上游 45c1a4df（12-01 23:11「修复左下角面板顶边黑线——E-0303 MDX TEXS.flags 四档 wrap 寻址闭合与消费」，改 render/layer_anim.rs 与 model3d.rs；E-0303 增补七＋evidence/parsers/probe_e0303_texs_wrap.py＋tests/menu_texs_wrap_e0303.rs）——这是按提交内容与时间线做的归因，在档没有 A/B 实跑；(2a8120cd..92644a79] 内碰 render/ 的另有 d8274df2（W13）、998d0f81（E-0223 CornerSize）与 M12 本身；⑤review-fix-20261203.md 把嫌疑指向 e4a2e1e7／3eafe539（12-03），晚于已知红界，不采。
- 要做：①四棵隔离树各跑该测试一项——2a8120cd、a9835c5f（45c1a4df 的父）、45c1a4df、92644a79；每树把 part#0–13 的像素数全读出来入任务记录（不止失败项），记树路径、提交号、命令；②定首坏提交；③读其 diff 判性质：若＝45c1a4df——它是按 E-0303 增补七真字节证据把纹理寻址由 Repeat 改 CLAMP 的修正，则 part#13 的 −115 像素属证据驱动的基线漂移，本窗只给重钉建议表（新读数＋依据＝E-0303 增补七＋45c1a4df），不动测试，交用户裁决；若首坏在别处，或变化方向与该契约不符＝行为回归，列受影响面与修复建议，归所属轨道；④跨机：本机与他机 part#9 读数不同（2990 对 2991）——写他机复核配方（他机在 2a8120cd 与 a9835c5f 上各跑一次，看他机是否本就红在 part#9），判「同因」还是「另有跨机 WARP 非确定性」；能证则证，证不了只列配方。
- 红线：不以「只差 1 像素／115 像素」的量级推断性质；不做视觉判读（只读断言数字与 diff）；隔离树冷编的 LNK1104 用 --no-run 循环预热；全程不动主目录任何文件。
- 撞面：与其他窗零文件交集。产出＝任务记录（首坏提交＋性质判定＋全 part 读数表＋他机复核配方）＋菜单台账文末追加一节（轮号按末节顺延）。
```

### STOPMAP-W：对局线·盘点（只加测试与盘点表）

```text
你是 STOPMAP-W 窗：对局线「停点盘点」——沿 crates/war3/tests/melee_parity_e2e_b8.rs 的正式入口，把一局 melee 脚本从启动到停下出现的每个停点机械收成表：哪个 native／哪条命令／哪个 Pending／Unsupported／结构化拒先拦住。只加测试与盘点表，不碰 crates/war3/src、证据详情档事实正文、台账既有节。零 REA job、零 War3.exe 启动。任务记录=.zcode/plans/melee-stopmap-<开工日期>.md。
先读 .zcode/plans/dispatch-template.md「窗口公共段」并照做；本节未列的纪律以该档与项目记忆为准。

- 权威面：E-0269（melee 初始化武装链与审计口径）、E-0278（melee 116 名武装）、E-0330（AI 脚本域 130 名）、E-0328（六族 153 名）；桥级台账口径＝native_coverage_audit_e0211.rs（设 NATIVE_AUDIT_NAMES=1 --nocapture 出名单；12a61a17 实测 TableUnsupported 40 名）。已知预期停点（须实测确认，不得当结论写进表）：StartMeleeAI 之后 AI 线程零调用方——review-fix-20261203.md「未决」节、E-0330 Q2.3 驱动路径产品侧未接线。
- 要做：①帧窗从 200 帧延长到数分钟（25ms/帧），长跑用例用环境变量门控（沿 B8_FRAMES 先例），默认门不跑长跑；②每个 Pending／Unsupported／结构化拒都从 journal 收集成行：native 名、地址锚、拒因、首次出现的帧与玩家、调用栈可得则附；③汇总「停点表」按首次出现帧排序，每行归三类之一——已有证据可落码／证据空洞（需取证，列地址）／产品侧未接线（证据在库，缺消费窗）——这是后续派刀的输入；④只测不改：发现实现错误只登记（文件:行＋证据依据），不修。
- 验收来源：停点表每行可复跑（给复跑命令与环境变量）；行数与 journal 原始条目对得上——表由脚本机械生成，不手抄。
- 文件面：新测试文件（如 crates/war3/tests/melee_stopmap_e0269.rs）＋生成脚本（入 evidence/parsers/ 或 .local/，按同类先例定）；不碰 melee_parity_* 既有断言。
- 撞面：与 GREEN-W 同在 crates/war3/tests/，GREEN-W 收班后再开。验证＝新用例短窗自跑＋cargo check --workspace --all-targets；长跑结果（帧数、墙钟、停点）如实写入任务记录。
```

### ITEM2-EV：对局线·取证（物品族余 33 名 native 全链）

```text
你是 ITEM2-EV 窗：纯取证，对局线——物品族仍 TableUnsupported 的 33 名 native（桥级台账 12a61a17 实测）：UnitAddItem UnitAddItemToSlotById UnitRemoveItem UnitRemoveItemFromSlot UnitHasItem UnitItemInSlot UnitDropItemPoint UnitDropItemSlot UnitDropItemTarget UnitUseItem UnitUseItemPoint UnitUseItemTarget EnumItemsInRect GetEnumItem GetFilterItem GetItemLevel GetItemName GetItemPlayer GetItemType GetOrderTargetItem GetSoldItem IsItemIdPawnable IsItemIdPowerup IsItemIdSellable IsItemSellable RemoveItemFromStock SetItemDropID SetItemInvulnerable SetItemPawnable SetItemPlayer SetItemPosition SetItemUserData SetItemVisible。目标＝docs/evidence/e0309.md 增补五：「库存环＋掉落/使用命令派发＋物品读写族＋枚举」的可落码契约（I20 起）。任务记录=.zcode/plans/battle-item2-ev-<开工日期>.md。
先读 .zcode/plans/dispatch-template.md「窗口公共段」并照做；本节未列的纪律以该档与项目记忆为准。

- 查库先行（已有，引用不重取）：e0309.md Q2——Unit_CanAddItem 真字节 6/6、AInv_GetSize 4/4、Unit_HasInventory 5/5；Unit_AddItem@0x6f64be90／Unit_RemoveItem@0x6f6775b0／AInv_AddItem@0x6f524800／AInv_AddToSlot@0x6f524870／AInv_UsePowerup@0x6f54e550／UnitDropItemPoint@0x6f1fac20／UnitDropItemSlot@0x6f1fac80 仅「静态 asm」。Q3——UnitUseItem@0x6f1fb430／UnitUseItemPoint@0x6f1fb4a0／CItem_Activate@0x6f6387f0／CItem_Detach@0x6f63d220 静态 asm；冷却组键 FUN_6f639ed0 已由增补一闭合。残余未决 U-I15（计时器四原语 0x6f0437e0/0x6f0434f0/0x6f043900/0x6f043600 与 0x6f65f2d0/0x6f4063c0/0x6f3d3590）、U-I17、U-I19。执行台先例＝evidence/parsers/probe_e0309_item_emu.py、probe_e0311_e0309_closure_emu.py（uc_emu32 真字节，计时器以钩子截获实参）。
- 要答：Q1 库存环 6 名——把上面 Q2 的 8 个体从「静态 asm」升为真字节对拍（每体给向量：满包／首空槽／powerup 分流／移除后槽位 -1／6 格越界），加 UnitAddItemToSlotById、UnitRemoveItemFromSlot、UnitItemInSlot、UnitHasItem 的 native 外壳逐句；Q2 使用与掉落 6 名——UnitUseItemTarget 外壳、三个 Drop 的命令码派发（0xd0021／0xd0022+slot）与目标形（只到派发边界，执行体属 E-0210 命令域，查库引用不重取）；Q3 读写族 15 名（GetItem* 4、IsItem* 4、SetItem* 7）＋事件取值 2 名（GetOrderTargetItem、GetSoldItem）——逐名给字段偏移／旗位／门，nil 句柄行为逐名记；Q4 枚举 3 名——EnumItemsInRect 枚举器与 GetEnumItem／GetFilterItem 事件槽读写体；Q5 有余量：RemoveItemFromStock 与增补契约 I9 的对账、U-I15 计时器四原语。
- 红线（取证窗通用）：读 asm 得出的式子一律 uc_emu32 真字节对拍后入档；负结论须两个独立通道；运行期读数只写配方不执行；零 crates/ 行为码（语料测试可加，加载函数只在 MPQ 缺席时 skip）；脚本入 evidence/parsers/，摘要入 evidence/summaries/，双跑同哈希，探针 --write 自检不过即拒写。
- 产出与撞面：e0309.md 文末「增补五」（事实＋契约 I20 起＋未决）＋evidence/summaries/e0309-item2-*.txt＋对局台账文末追加（轮号顺延）＋docs/EVIDENCE.md 只改 E-0309 行增补列／开发列（cargo test --workspace --test evidence_index_format 须绿）＋docs/TRACKS.md 的 TR-BATTLE 待取证／前沿自己那几句。与其他窗零文件交集。
```

### RNG-EV：对局线·取证（E-0328 U-M18 终裁：GetRandomInt／GetRandomReal／SetRandomSeed 的真实发生器）

```text
你是 RNG-EV 窗：纯取证，对局线——终裁 docs/evidence/e0328.md 未决 U-M18（阻塞级）：GetRandomInt／GetRandomReal／SetRandomSeed 背后真实的随机发生器。现状相抵：产品 script_runtime::jass_rng::JassRng 自述为 FUN_6f199400 位级转录（E-0253 §7 伪码＋E-0269 §6 表 dump：DAT_6f964e48 1088B＝272 dword、回绕常量 +0xb8/+0xc8/+0xd4/+0xd8）；而 render::particle2::StormRng 自述为「61 词 Storm PRNG（0x6f1ae7e0 初始化＋0x6f199400 步进）」——两者都认 0x6f199400，式子不同。U-M18 记两份独立真字节全部匹配 StormRng、不匹配 JassRng：seed 0 step0＝0x16be8aa9（JassRng 0x3eea5665）、12345→0xa04d0406（0x2565e979）、0x7fffffff→0x7736e4c0（0x1c2e07e3）；E-0322 Q6 seed 0x12345678 idx 0x7c746084 → [0x28eac7b8, 0xccbc2deb, 0x2889ad69, 0x0e718081]。任务记录=.zcode/plans/battle-rng-ev-<开工日期>.md。
先读 .zcode/plans/dispatch-template.md「窗口公共段」并照做；本节未列的纪律以该档与项目记忆为准。

- 查库先行：e0328.md U-M18、U-M10（45 流补料 0x6f675fe0＝SetRandomSeed 通道未转录）；e0253.md §7（FUN_6f199400 伪码）；e0269.md §6（表 dump、GetRandomInt／GetRandomReal 包装 asm＝主摘要 §12、未决⑤ 种子来源）；e0309.md U-I18（[0x6fbc5fb0] 与 TLS 槽 0x23 两处 RNG 取用的关系）；e0326.md／e0306.md 的 StormRng 出处。名表地址：GetRandomInt 0x6f1e43e0、GetRandomReal 0x6f1e4420、SetRandomSeed 0x6f1f64b0。产品只读对照＝crates/war3/src/script_runtime/jass_rng.rs、crates/war3/src/render/particle2.rs（StormRng）及其调用点（script_runtime/tick_exec.rs、script_runtime/misc_ui_flow_natives/math_str.rs、world_runtime/misc_ui_flow/math_str.rs）。
- 要答：Q1 入口——三个 native 各自调到哪个核、用哪个状态指针（全局／TLS／对象内）、是否「每个 VM 实例一份」；给逐级调用链。Q2 核定谳——0x6f199400 逐句（步长、回绕常量、旋转量、表长与表地址）＋uc_emu32 真字节跑 seed 0／1／12345／0x7fffffff／0x12345678 各 ≥16 步的 u32 向量。待证疑点（我的推断，须两通道证实或推翻）：JassRng 把字节偏移读成了元素下标——其索引域 [0,188)/[0,212)/[0,236)/[0,244) 与真字节模数 188/212/236/244 字节同数，而后者＝47/53/59/61 元；请以字节扫表定表尾。并判 E-0253 §7／E-0269 §6 的伪码读法错在哪一步，列勘误候选（不改正文）。Q3 初始化——GetRandom 系实际使用的初始化体逐句＋SetRandomSeed@0x6f1f64b0→0x6f675fe0 写到哪。Q4 包装——GetRandomInt(a,b)／GetRandomReal(a,b) 的范围映射与取整式，给端点向量，供写码窗机械对拍。
- 红线（取证窗通用）：同模板；不修改产品码（换核归后续写码窗）；不替 E-0253／E-0269 改述原文，只列勘误候选。
- 产出与撞面：经查库定归属后，在 e0328.md 文末追加「增补（U-M18 终裁）」或落 e0269.md／e0253.md 增补节（二选一，任务记录说明理由）＋evidence/summaries/ 新摘要＋对局台账追加＋docs/EVIDENCE.md 对应行（跑 evidence_index_format 须绿）。「换核写码窗」列候选池。与其他窗零文件交集。
```

### AI-DRIVE-W：对局线·写码（AI 线程驱动路径接线；与 LAN-INGAME-W 二选一先开）

```text
你是 AI-DRIVE-W 窗：纯消费写码，对局线——把 E-0330 Q2.3 的 AI 线程驱动路径接进产品。现状：StartMeleeAI／StartCampaignAI 建独立 VM 启 main 之后，线程零调用方（review-fix-20261203.md「未决」节）；script_runtime/ai_natives/entry.rs 的注释宣称由 tick_exec 驱动，与事实不符。零 REA job、零 War3.exe 启动。任务记录=.zcode/plans/battle-ai-drive-<开工日期>.md。
先读 .zcode/plans/dispatch-template.md「窗口公共段」并照做；本节未列的纪律以该档与项目记忆为准。
开工先 git fetch，核对本任务书引用的提交号与 E-ID 在 origin/main 上可见，再取基线；收班按双机纪律推送，并核对本地与远端一致。

- 权威面：docs/evidence/e0330.md Q2.3 全节——全局当前线程 [0x6fbf1854]；CAiThread::Run@0x6f890960 以 op_limit=300,000(0x493e0) 执行；VM 返 2→排 1.0s(0x6fbb81d8) 定时器 0xd01bf；返 3（Sleep 挂起）→按睡眠时长排 0xd01bf；其他返回码→线程结束不重排；CAiThread::OnTimer@0x6f8924a0：[CAiPlayer+0x1d8] != 0（负值亦阻断）则重排 1.0s 不执行，否则 Run；CAiThread::EvalHeroSkill@0x6f892030 临时线程同限额。Q2.2 字段表（+0x254..0x29b threads[6]、+0x29c cur_thread_idx、+0x1d8 pause_count）。验收向量＝evidence/summaries/e0330-ai-natives-emu.txt（A01–A12、B01–B16、C16–C19、D27–D28）——先核哪几节覆盖 Run／OnTimer 的返回码路径，没有覆盖的路径不得凭伪码落行为码。产品只读对照＝world_runtime/ai/{mod,player,tactical}.rs（ThreadRunStep、on_vm_return、on_timer、start 已在）、script_runtime/tick_exec.rs（core.ai／try_call_ai）、script_runtime/ai_natives/entry.rs。
- 开工第一步＝证据闭合核查（逐条写进任务记录）：①定时器 0xd01bf 的排程原语在产品侧有无已证承载——全库 0xd01bf 只在 e0330.md 出现，E-0309 的 0xd01c1 计时器只以钩子替身边界承载、未逐体；若「谁在每帧推进、何时到期」没有证据，只接可直跑部分（StartThread→Run 限额→返回码→状态落位），Sleep／超限的重启留显式 Pending 接口并登记空洞（地址＋输入输出），不投 job；②op 限额的计数口径（哪条 VM 指令算一次）在现有执行器里是否已有证据化实现；③当前线程上下文 [0x6fbf1854] 在产品侧对应什么——现有 current_ai_slot(core) 的来源与证据是否一致。
- 范围与红线：先写测试后写行为码；契约外的值一律不填；改正 entry.rs 与 ai 域里「tick_exec 驱动」的不实注释（以实际接线为准）；战术层深体（CAiCaptain 逐帧、0x6f8a9eb0 等 U-AI 项）不在本窗面，遇需要处登记不动。
- 验收来源：e0330-ai-natives-emu.txt 驱动相关节＋新增定向用例（启 main→限额→重排；Sleep 时长→重排；pause_count 正／负→阻断、归零→放行；满 6 槽丢弃；其他返回码→线程结束）。
- 文件面：world_runtime/ai/（驱动落子模块）、script_runtime/tick_exec.rs（只加驱动调用点；拆分不在本窗）、script_runtime/ai_natives/entry.rs（注释与 Sleep 臂）、新测试文件。不碰 menuflow/、render/、glue/w3gs.rs、world_runtime/misc_ui_flow/、证据详情档事实正文（只许 e0330.md 文末追加消费注记）。
- 撞面与验证：GREEN-W 收班后开；与 LAN-INGAME-W 互斥。定向套件（battle_ai_e0330＋新用例＋world_runtime::ai 相关 lib 用例）＋cargo test --workspace --lib＋cargo check --workspace --all-targets＋单文件 rustfmt；收班正式数主目录直跑 ./war3rs.ps1 test、cargo test --workspace --no-fail-fast、./war3rs.ps1 build，写实际输出（WARP 红未裁决前照实留）。
```

### LAN-INGAME-W：联机面·写码（对局内总装：LanIngameEvent→命令泵→对局世界；与 AI-DRIVE-W 二选一先开）

```text
你是 LAN-INGAME-W 窗：纯消费写码，联机面——对局内总装：把 menuflow::lan_net 的对局内事件通道接进产品。现状：LanIngameEvent::{MapDownloadComplete, InGameReady, TurnReceived, TurnMerged, Kicked, LeaveReason, LagTimeout} 只在 lan_net.rs 内产生，take_ingame_events 全仓只有测试调用，零生产消费方。菜单台账第 99 轮「下一入口」原文＝「总装窗消费 LanIngameEvent 接 netcmd 命令泵与对局世界（屏 11 Start→world_runtime）；0x10/0x11／0x40／0x50/0x51 未决面待取证」。零 REA job、零 War3.exe 启动（自产 game_client headless 可跑；双实例回环 e2e 沿 menu_lan_ingame_e0325 先例）。任务记录=.zcode/plans/lan-ingame-assemble-<开工日期>.md。
先读 .zcode/plans/dispatch-template.md「窗口公共段」并照做；本节未列的纪律以该档与项目记忆为准。
开工先 git fetch，核对本任务书引用的提交号与 E-ID 在 origin/main 上可见，再取基线；收班按双机纪律推送，并核对本地与远端一致。

- 权威面：docs/evidence/e0325.md 增补二（事实⑦–⑩、契约 C9–C12、未决①–⑦）；任务记录 .zcode/plans/lan-ingame-consume-e0325-20261203.md 的「勘正」「未决项」「实现范围」三节；命令泵权威＝E-0210 事实②（68 行泵分支）＋E-0178 H3＋E-0219 定谳②（消费先例＝crates/war3/tests/netcmd_pump_e0210_e0178.rs，其 use 行即泵实现入口）；屏 11 Start 交接＝C12（Host Router 角色、Client 状态机 5→6→7、0x0C/0x48 载荷按泵批次 [sender u8][len u16][cmd_stream] 解包）。未决①（ACK 归并体）、④（0x10/0x11 lag 投票载荷）、⑦（出站 0x26 tick 装填站）一律不猜——接口参数化处保留显式 Pending。
- 要做：①消费站——屏 11 Start 后把 take_ingame_events 接到对局会话（谁持有、何时轮询，按 C12 状态机与 menuflow/runtime.rs 现有 lan_net 装配先例）；②TurnReceived／TurnMerged→命令泵：解包出的 TurnActionRecord 走泵现有的实时门与分发流（fire／抑制／退整包／观察者语义复用，不另造分发）；③InGameReady→进对局世界（沿单人 Start 的 world_runtime 入口先例；多人标志位按证据）；④Kicked／LeaveReason／LagTimeout→退出对局（回哪一屏无证据则登记，不猜）；⑤e2e：把 menu_lan_ingame_e0325 的双实例回环从「锁步帧互收」延到「命令进泵→世界可见结果」。
- 红线：先写测试后写行为码；未决面不结构化；不改 lan_net.rs 既有线协议编解码与 LanNetEvent。
- 文件面：menuflow/runtime.rs、menuflow/assemble.rs（装配点）、命令泵所在模块、对局入口装配处、lan_net.rs 仅限消费所需的只读访问器；测试落 menu_lan_ingame_e0325.rs 扩展或新文件。不碰 render/、world_runtime/ 子系统实现（缺接口则登记给对局线）、script_runtime/、cornerseq.rs、atlas.rs（R100 刚动）、glue/w3gs.rs 协议编解码。
- 撞面与验证：GREEN-W 收班后开；与 AI-DRIVE-W 互斥。定向套件（menu_lan_ingame_e0325、netcmd_* 三套、menuflow lib 用例、game_client_menu）＋cargo test --workspace --lib＋cargo check --workspace --all-targets＋单文件 rustfmt；收班正式数主目录直跑 ./war3rs.ps1 test、cargo test --workspace --no-fail-fast、./war3rs.ps1 build，写实际输出。
```

### DOC-W：文档账目窗（状态陈述对齐实测；零 crates/ 改动）

```text
你是 DOC-W 窗：纯文档，零 crates/ 改动——把「状态陈述」类冷文档与索引对齐到 12a61a17 实测。只改有读数支撑的句子，逐句附来源（提交号／门输出／台账节号）；没有读数的不改。任务记录=.zcode/plans/doc-status-<开工日期>.md。
先读 .zcode/plans/dispatch-template.md「窗口公共段」并照做；本节未列的纪律以该档与项目记忆为准。

- 逐句清单（行号以开工时为准）：
  1. docs/ARCHITECTURE.md:144「234 名有臂」→桥级台账实测 1160 名＝ArmedOk 1068／ArmedReject 52／TableUnsupported 40；:145「AI 未开工」→E-0330 AI1–AI8 130 名已落码、驱动路径未接线（review-fix-20261203.md「未决」节）；:104「审计类测试只打印台账、不锁支持数」→已有族级锁数（见 native_coverage_audit_e0211.rs 文件头「例外」段）。
  2. README.md:39「harness 不在默认验证范围内」→不实：war3-recorder 以 features=["harness"] 依赖 war3，--workspace 门在 harness 统一下编译并跑 46 条 harness:: 库用例（lib 886 对 cargo test -p war3 --lib 840）；README.md:12 对局段同步到现行读数。
  3. docs/TRACKS.md:44 TR-BATTLE 总览行仍是 R43 快照→按对局台账 R44–R80 末节摘要改一句（只动这一行与 TR-BATTLE 自己的前沿句）。
  4. docs/matrix.md:305 AI 行仍写「待消费窗 AI2-W」→改为 R79／R80 实况（守 docs/EVIDENCE.md「登记格式」字数纪律）。
  5. docs/EVIDENCE.md 开发列词表＝未开发／部分／落码待验／已验证／首版交付（「登记格式」节）；现行有「已落码」72 行、「已验证·首版交付」67 行、「待消费」3 行属词表外——逐行核详情档消费注记后对齐，判不准的列入任务记录不动；这一项放本窗最后一批做（同批取证窗也在改 EVIDENCE.md 各自的行）。
  6. docs/P0_EVIDENCE_GAPS.md：补两条现状句——「12 月运行期／他机观察为零」「本机 War3.exe 口径待用户裁决（AGENTS.md 15:58 条与旧记忆相抵）」；只陈述，不替用户裁决。
- 红线：不改任何行为结论、不改证据详情档事实正文（只动索引行 token）；EVIDENCE.md／TRACKS.md 是共享文档，提交前重取 HEAD，只提交自己增量。
- 验证：cargo test --workspace --test evidence_index_format（改完必须绿）＋cargo check --workspace --all-targets（证明零码）。
- 撞面：与其他窗零文件交集，但取证窗也要改各自索引行——分小批提交，每批前重取 HEAD。
```

## 候选池（不同时铺开，按需取用）

- **RNG-EV 收班后**：换核写码窗（JassRng→真核；U-M18 已锁分歧位型的偏差钉测试随核转正；牵连全库回归，须独占写码）。
- **ITEM2-EV 收班后**：物品族消费窗（契约 I20 起，目标该族 TableUnsupported 清零并加族级锁）。
- **AI3-EV**：U-AI 深体（0x6f88f2f0 选址评分核、0x6f890110 扩张权重、0x6f897cc0 节点字段、0x6f89f5f0、0x6f8a7de0 sqrt 分支、0x6f8a9eb0 ping 体、0x6f8ac550 自杀回调体、CAiCaptain 逐帧战术机、0x6f89ad00 case4）——AI-DRIVE-W 接线后才有验收台，排在其后。
- **REMAIN7-EV（小批）**：其余 TableUnsupported 7 名——事件读取三名 GetAttacker／GetRescuer／GetConstructedStructure（E-0328 U-M11）、枚举包装 ForceEnumAllies／ForceEnumEnemies（U-M9，地址 0x6f210c20/cb0 已在档）、SetWaterBaseColor／SetWaterDeforms。收完即全表 TableUnsupported 归零、可加全表锁。
- **HASH-ADDR-EV（小 REA job）**：StringHash／S2I 地址冲突——native_table 记 0x6f1f8470／0x6f1f33c0（E-0211），E-0328 定谳 0x6f1f8450／0x6f1f3390；终裁后统一。
- **LAN 屏 8 子屏实例化刀**（菜单台账第 100 轮未决③）：先补 0x6f2b3f50／0x6f2de920 真字节取证登记，再消费。
- **tick_exec.rs 拆分**：独占写码、单独一批（该文件是多窗共同触碰点）。
- 小件：PRE2 粒子接入（E-0326 未决②）；运动他机两项；J6 像素对拍；a927d961 列出的各归属窗文档勘误（e0198 事实④、e0279 勘误(c)、e0169:86、U-S17..21 入详情档、lan_net 三常量无锚、E-0325 C9–C12 索引开发列滞后）；对局运行期验证（他机，须用户安排，且先裁本机口径）。

## 总验收

同模板「账目」骨架，另加：GREEN-W 交「全量门红面只剩 WARP」的实际输出；WARP-BISECT 交首坏提交、性质判定与机器注明，基线改不改由用户裁决；取证窗（ITEM2-EV／RNG-EV）交「可落码分支＋仍阻塞分支」＋执行台对拍记录＋双跑同哈希；写码窗（AI-DRIVE-W／LAN-INGAME-W）交实际 API／证据向量／行为边界＋真实 test／build 输出；STOPMAP-W 交可复跑的停点表。总控核对 Pending 没被抹、共享文档没有回退他窗的行、台账无重号、`evidence_index_format` 绿。本文件未授权提交他窗内容或跨窗代提交；用户复制并下达的任务提示词才构成对应窗口的任务。
