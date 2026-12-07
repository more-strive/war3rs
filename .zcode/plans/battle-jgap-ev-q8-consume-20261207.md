# JGAP-EV Q8 版本表消费窗任务记录（2026-12-07，对局线 R134）

## 目标

消费 E-0319 增补（JGAP-EV）Q8 的 `VersionSupported` 表 `0x6fbb80e0` 初始化站部分：让已有可靠版本输入的会话可以供给正确的表——当前 JASS `VersionSupported` 已能读 `MapHostState::version_supported`，但表完全依赖显式注入。纯消费写码窗：零新 REA job、零 War3.exe 启动/attach、零运行期探针、零新 E-ID，全程静态与 headless。

## 开工核

- `python -I scripts/window_stage.py sentinel --fix`＝SENTINEL: clean；`git fetch` 未做（本窗沿用本地 HEAD=01be5493 开工，收班前重核基点）。
- 语料双哈希核对（testdata/WarcraftIIIFrozenThrone）：`War3.exe` `487622df…e5e0f2`、`Game.dll` `e04d1716…0d0c3a` 与任务书一致。
- 轮号：开工时 HEAD 末节＝R133（HUD-W4 收班登记批）；并行触发器窗（battle-jgap-q1-20261207.md 在途、未占号）与光照窗（daynight.rs/timers.rs 在途编辑）均未认领轮号，本窗认领 **R134**（先认领先提交保号）。

## 证据 ID 与依赖（查库先行，命中即引）

- **E-0319 增补（JGAP-EV）Q8**（`docs/evidence/e0319.md` 增补节）：初始化站 `FUN_6f029960`（唯一调用链 `0x6f029475∈FUN_6f029470←0x6f028034`）、写站 `0x6f029a37`、写门序＝记录命中 `FUN_6f1206dc`→`index<version` jae 跳写→版本串匹配 `FUN_6f0545c0` vs `[0x6fb592d8]` 三元→写值 `(version≥[esi*4+0x6fb592c8])` sbb/inc、阈值表 `[1,2]`；RoC 全跳写＝表保持 BSS、TFT 仅 slot0=1＝版本号<表项数槽位恒不可达。
- **E-0328 VER-S1**（`docs/evidence/e0328.md` §5.2）：`VersionSupported 0x6f1fb6e0 → 0x6f029ba0` 直读 `[ver*4+0x6fbb80e0]`（读体已在档，本窗不改）。
- 摘要钉值：`evidence/summaries/jgap-ev-static.txt` §Q8（行 1117–1213）＋`evidence/summaries/jgap-ev-emu.txt` E7（行 34–45）。
- **原始输入回读与哈希核**：两摘要与两探针（`probe_jgap_ev_static.py`／`probe_jgap_ev_emu.py`）blob（`git show HEAD:`，LF 正身）SHA-256＝`73eda1d1a9799fa5…e0439`（static 52,156 B）／`3a791cfea8dbc1d5…7b5e2`（emu 3,321 B）／`d158ec86…0ca13`／`8ad4b1ac…0207e`——与 e0319.md 增补节登记前缀逐一吻合（工作树副本为 autocrlf CRLF 检出形，+1220/+56 字节＝行数，非存储漂移；测试一律 `git show` blob 直读）。**注**：JGAP-EV 为零桥 capstone＋uc_emu32 取证窗，本证据无 REA raw（`content[].text` JSON/`normalized_result` 解析面不存在），原始输入＝两探针＋两摘要，均已入库且哈希闭合。

## 证据契约（写码前登记）

- **权威面**：e0319.md 增补（JGAP-EV）Q8 节＋jgap-ev-static.txt §Q8 伪码逐站＋jgap-ev-emu.txt E7 向量；VER-S1 只读面不改。
- **机械转录**：`FUN_6f029960` 循环（`0x6f0299d0..0x6f029a48`，esi=0..2、ebx 0x20 步×2 项、`cmp ebx,0x40` 界）逐门转录——门①`0x6f0299e0 test eax,eax; je 0x6f029a3e`（记录命中）→门②`0x6f0299e4 cmp esi,[ebp-0x60]; jae 跳写`（index<version，无符号）→门③`0x6f029a26 test edx,edx; je 跳写`（版本串匹配）→写值 `0x6f029a2d cmp`＋`0x6f029a34 sbb eax,eax`＋`0x6f029a36 inc eax`（无符号幂语）→`0x6f029a37 mov [esi*4+0x6fbb80e0],eax`；跳写槽保留原值。
- **验收输入/预期**（全部来自在档向量，零实现回推）：
  - E7 写值段直驱四向量（绕门算术面）：(v=0,esi=0)→0；(v=1,esi=0)→1；(v=1,esi=1)→0；(v=2,esi=1)→1。
  - E7 完整写门向量：v=1,esi=1 → `jae` 跳写、表保持毒化 `['0xdead','0xbeef']`。
  - 新会话零表起步：RoC（v=0，双门真×2）→`[0,0]`；满足已证初始化条件的 TFT（v=1，双门真×2）→`[1,0]`。
  - 读侧域外：查询 `-1`、`2` → `None`（结构化拒，既有口径）。
- **三个写入条件的区分承载**：记录命中与版本串匹配为 Storm 依赖段（记录名表 `[0x6fb592d0]`／匹配三元 `[0x6fb592d8]` 静态内容与 `FUN_6f1206dc`/`FUN_6f0545c0`/`FUN_6f313340` 深体＝JGAP-EV 沿留移交原域未入档）→ 建模为每槽门输入 `VersionSupportedSlotGates{record_hit, version_string_match}`（宿主显式注入）；`index<version` 与写值幂语为静态可及已证面→代码逐句转录。

## 实现范围

- `world_runtime/misc_ui_flow/flow_save.rs`：`VERSION_SUPPORTED_THRESHOLDS=[1,2]`＋`VersionSupportedSlotGates`＋`version_supported_write_value`（E7 算术面）＋`version_supported_slot_write`（三门序）＋`version_supported_table_init`（循环转录，跳写保留原槽值）；头注 VersionSupported 条目更新为 Q8 后口径。
- `script_runtime/tick_exec/records.rs`：`MapHostState` 增窄字段 `version_supported_gates: Option<[VersionSupportedSlotGates; 2]>`；`version_supported` 字段注记更新（显式注入表优先；写方已取证）。
- `script_runtime/misc_ui_flow_natives/flow_save.rs`：`VersionSupported` 臂＝显式表优先→无表时会话版本＋门输入齐备则按初始化写门从零表推导→任一缺失结构化拒（**原因分列**：会话运行版本缺失／两槽门输入缺失）；查询域外拒面不变。`mod.rs` 头注同步。
- **会话输入来源核对结论**（任务书第 2 条）：`MapHostState::version` 无产品写方（纯宿主显式注入，先例 Booty Bay TFT 注入 1），生效时点＝native 分发时现读（VersionCompatible 臂同面）——无现成运行模式/初始化条件来源可自动接线，故按任务书「经明确宿主输入接口交付初始化」：注入走既有 `map_host_mut()`（version＋新 gates 字段），推导演亦在该同一边界（native 臂现读现推导）；地图格式版本/文件后缀/`War3x.mpq` 存在性均未接入（不替代会话运行版本与初始化条件）。`VersionGet`/`VersionCompatible`/存读档路径零触碰；本窗只动 `VersionSupported`。
- 测试：`battle_misc_ui_flow_e0328.rs` 新增 `version_supported_init_station_vectors`（摘要 blob 双锚＋钉值行复读＋E7 四向量＋单门跳写×3＋零表 RoC/TFT＋毒化保持×2＋无符号机械边界＋读侧域外）；`battle_misc_ui_flow_e0328_bridge.rs` 旧拒因断言更新（「未初始化段」→「会话运行版本缺失」）＋新增 `version_supported_init_bridge`（未初始化拒/仅版本拒/仅门拒/RoC/TFT/门输入不过/显式表优先含会话输入缺失仍直读/域外 `-1`、`2`，两合法槽布尔回执经正常 native 入口）。

## 未决项（交取证窗/归属窗，非阻塞）

- 记录名表 `[0x6fb592d0]` 两项与匹配三元 `[0x6fb592d8]` 三项的静态内容 dump、`FUN_6f1206dc`/`FUN_6f0545c0`/`FUN_6f313340` 深体——JGAP-EV 沿留移交原域，补齐后可评估「初始化条件」自动接线（现＝宿主门输入显式注入）。
- 写值幂语无符号机械边界向量（v=-1 → `[1,1]`）为 cmp/sbb 全程无符号的转录推论，已在测试注明「不宣称运行期 -1 哨兵行为」（版本源 `FUN_6f313340` 沿留）。
- 共享审计 `native_coverage_audit_e0211.rs` 头注（行 819）`VersionSupported` 拒因叙述「表落 `.data` 未初始化段」已被 Q8 取证超越（现拒因＝会话输入缺失，分类仍 ArmedReject、断言零变化实测 15/15）——**本窗未触碰审计文件**（归审计归属窗合入），具体断言与实测结果见「验证结果」节。
- 台账 `.zcode/plans/battle-parity-ledger.md` 工作树为陈旧基（缺 HEAD 已入库的 R133 段——BLOBFILE 提交不回写工作树先例）；本窗台账增量按「自 HEAD 字节构造 blob」提交，不动工作树陈旧部分。

## 验证结果（主目录定向实跑）

- `cargo test -p war3 --test battle_misc_ui_flow_e0328` **31/31**（新增 1 测）、`--test battle_misc_ui_flow_e0328_bridge` **14/14**（新增 1 测）、`--test native_coverage_audit_e0211` **15/15**（VersionSupported 保持 ArmedReject，断言零变化）；新测单列复跑各 1/1。
- `cargo check -p war3` EXIT=0、本窗触及文件零警告；rustfmt 七文件 `--check` clean（fmt 后三套件复跑仍全绿）。
- `evidence_index_format` **5/5**（收班补跑——本窗更新 E-0319 行增补列，按任务书「更新证据索引时加跑」执行）。
- **全量未跑（多窗口令 2026-12-05）**；本窗零 REA job、零 War3.exe 启动/attach、零运行期探针。
- 附注：开工时他窗（光照窗 daynight.rs、触发器窗 timers.rs）在途编辑曾致 lib 编译红（E0277/E0609），均不在本窗触及面；按协作纪律未改他人文件，其收敛后本窗 `cargo check`／三套件全绿（本窗结果均在其后实跑取得）。

## 收班

- 提交：**5f32dc45**（files changed=12 回读核对：五 src＋两测试＋任务记录＋e0319.md 消费注记 8 行＋EVIDENCE E-0319 行 1 换 1＋TRACKS TR-BATTLE 行 1 换 1＋台账 R134 节 8 行——零卷入他窗件）。首次 COMMIT 尝试 CAS-FAIL（菜单线 fdf 测试刀 `a78c8e14` 先落、与本窗 12 件零交叠），三 blob 在新基重建后重提成功。
- 共享文档三件全走 PATH=BLOBFILE 行级手术（基点守卫断言过）：EVIDENCE（工作树混触发器窗 E-0269／光照 EV4-W E-0313 两行在途增量——blob 自 HEAD 字节构造，提交后回读该两行保持 HEAD 原样）；TRACKS（工作树行已被触发器窗前置 R135 段——blob 只含本窗 R134 段 464 字，提交后回读轮序 R134→R133 零 R135）；台账（工作树陈旧基缺 R133 段——blob 自 HEAD 字节＋R134 节 8 行构造）。SKIP-WORKTREE-SYNC 三条「盘面已偏离基点」回执＝预期（他窗在途增量留在盘面归其窗提交，本窗 blob 不覆盖）。
- 触发器窗（JGAP-Q1-W）已认领 **R135**（其 TRACKS 工作树段实测在档）——其收刀提交 TRACKS 时须按协作纪律以新 HEAD 为基重放其 R135 前置段，防止回退本窗已入库 R134 行。
- 提交后动作：evidence_index_format 5/5（见验证结果）＋本收班节回填（二次 docs 提交）＋`.local/` 四件中间产物（三 blob＋构造脚本＋提交消息）清理。
- 消息 UTF-8 与台账轮号记录：台账号=R134（追加前重读 HEAD 末节=R133 核定，提交前 blob 基守卫再过）。
