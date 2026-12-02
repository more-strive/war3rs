# G2-W 写码窗任务记录：E-0319 游戏缓存/同步存储/哈希表＋存档句柄序列化 122 native 消费刀（H1–H6，2026-12-02）

- **窗口身份**：G2-W（对局线纯消费写码窗；零 REA job、零 War3.exe 启动/attach、零新取证）
- **开工基线**：任务书基线 `≥38037ae0`（E-0319 在 `7d1ea216` 入库、E-0313 在 `38037ae0` 落码）。开工 `git fetch` 时 `HEAD==origin/main==38037ae0`；查库期间并开 C1-EV 窗提交认领 `b5c89f71`（`EVIDENCE.md` 认领 **battle R59**／E-0323），开工核对 HEAD 随之=`b5c89f71`（已推送），基线满足。
- **台账轮号**：**R61**（R59 由 C1-EV／E-0323 提交于 `60891d98`、R60 由 D1-EV／E-0324 提交于 `7d775136`，本窗按「先认领先提交保号」顺延）。
- **目标二进制（sha256sum 实测一致）**：
  - `testdata/WarcraftIIIFrozenThrone/War3.exe` `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`
  - `testdata/WarcraftIIIFrozenThrone/Game.dll` `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`
- **消费证据 ID**：**E-0319**（`docs/evidence/e0319.md` 契约 H1–H6；battle 台账 R54 交出）。查库引用不重证：E-0210（`SyncStored*` 发包链与子码 `0xa006b..0xa006f`）、E-0292（`[obj+0x20]≠0`＝销毁请求已登记 → 解析门 null；`destroy_requested` 口径）、E-0313（5 共享型所在的 `fx_env` 四池）、E-0080/E-0092（存档交界，本窗不展开）、E-0211（native 注册表与审计 `family()`）。
- **摘要与探针 SHA-256 依赖（全纯 LF；实测与证据档缩写一致）**：
  - `evidence/summaries/e0319-cache-hashtable-static.txt`（`2585141f5f16639bfd68eee610e4d593c838439c2d597f840fc104066047c6a0`，602 行）
  - `evidence/summaries/e0319-cache-hashtable-emu.txt`（`8610d14e11a2de9402fd0ad7536bf2235666697d07eb0fc8985c3c11b1b77ed9`，320 行，`PASS=90 FAIL=0`）
  - `evidence/parsers/probe_e0319_cache_hashtable_static.py`（`b3aa08978b605213d6521bdc4013630c0934688e920ef76adab1b4baa14ef6e2`）
  - `evidence/parsers/probe_e0319_cache_hashtable_emu.py`（`ea07e266b8464c6a61cdf446a17baa1e67c1e41c962e52b1177deb6a81da7379`）
- **他窗在途（零触碰）**：开工时 `.zcode/plans/campaign-scroll-ev-20261202.md`（S6 菜单线）；查库期间出现的 `docs/evidence/e0247.md`／`e0308.md`／`e0309.md`／`e0310.md` 四档增补与 `.zcode/plans/battle-rejects-k1-ev-20261202.md`（B10-EV）、`evidence/parsers/probe_e0322_campaign_scroll_emu.py`（S6）。

## 证据契约与验收输入／预期（先于行为码落笔）

- **H1 名册与族分类**：122＝CACHE 45＋HANDLE 77（静态摘要 §1；`SaveBoolean` 签名 `(Hhashtable;IIB)V` 返 void，返 `B` 的写入口共 42 名＝`SaveStr`＋39 `Save*Handle`＋`StoreString`＋`StoreUnit`）。`HaveSavedHandle`／`RemoveSavedHandle` 归 CACHE 45（K-2）。验收：122 名全部入桥（空参探针有臂），名集与摘要 §1 逐名一致。
- **H2 Hashtable 双层 key 与句柄模型**：`InitHashtable` 每次新句柄（惰建桶）；null 句柄整链静默（`6f1cf9d0` `test esi,esi; je→xor eax,eax`）；`parentKey==0` 桶查找失败（`6f215230` 零键早退）⇒ 写静默、读缺省。验收：两表数据隔离；`SaveInteger(0,…)`／`Load*(0,…)`／`Save*Handle(0,…)`／`Load*Handle(0,…)` 全静默；`SaveInteger(ht,0,c,5)` 后 `LoadInteger(ht,0,c)==0`；`childKey` 取 0／负数／`i32` 极值均正常。
- **H3 标量四型分表**（C 节真字节定谳：同键四型终核 `[0x6f22c2b0, 0x6f22c7c0, 0x6f22cab0, 0x6f22cd80]` 互异）：四型独立值表，同 `(parent,child)` 互不覆盖；`Load` 缺省 `false/0/0.0/""`；`RemoveSaved*` 只删本型；`FlushChildHashtable(ht,parentKey)` 清该 parent 下全部子键（四标量＋句柄表）；`FlushParentHashtable(ht,childKey)` 清所有 parent 下该 childKey（`common.j` 声明注释口径）。
- **H4 句柄族统一存储与存活门**：77 名共用一张句柄值表（每表 `parent→child→(值,tag)`）；67 独立核心写 `tag=1`、读不校验 tag；`Save` 过存活门失败静默不写（B-3），`Load` 取存量后过同一门，失败返 null（F2 `neg/sbb/and`），存活返存量原值；句柄值与标量值互不干扰；跨类型互相覆盖且不判型。存活门＝**类型无关**的「句柄解析到存活对象」（36 份校验器同构、4CC 同值），对接 `TickExecCore` 既有句柄域。
- **H5 共享 5 型 tag 门**：`FogState=6/Ubersplat=5/Image=4/Lightning=3/TextTag=2`（A2 实测）；`Save` 绕过 CAgent 门直写（B-5：门返 0 仍写 1 次、类型门 0 次调用）；`Load` 读回后 `stored_tag==req_tag` 才返存量原值，失配返 null（F1：6/3→`0x0`，6/6→`0xc0ffee`）；与 67 型同表，5 型读侧可拒、67 型读侧不拒。
- **H6 GameCache**：`InitGameCache("")→null`、同名复用；`(missionKey,key)` 双串键（先 mission 后 key，D 节）；null 句柄整链静默（D-2：`StoreInteger(null,…)` 落地写核 0 次）；`Store*`／`GetStored*`／`HaveStored*`／`FlushStored{五型}`／`FlushStoredMission`／`FlushGameCache`；`StoreUnit` 额外过单位门 `0x6f1d1550`；`SyncStored*`（**三参 `(Hgamecache;SS)V`**）读本地 `(missionKey,key)` 存量入 E-0210 发包队列（命中＝`SyncStore*` 子码 `0xa006b..0xa006f`；未命中＝不污染本地表、走 `SyncClear*` 子码 `0xa0070..0xa0074`）；入口 call 表无 `0x6f1d1550` ⇒ 不重过单位门；`SaveGameCache`／`ReloadGameCachesFromDisk` 仅作 E-0080/E-0092 交界。不越界 `RestoreUnit`（K-4，归 E-0318）。
- **串域**（沿 `quest_board_natives` 既有口径）：`S` 实参取字面量串表文本，运行期串 id 不达桥＝结构化拒，null 串＝空串；返回串仅能回字面量同内容 id，否则结构化拒；空串缺省＝`(STRING,0)` null 串槽。

## 证据缺口与裁决（查库所见，均不在写码窗取证，登记交取证窗）

- **K-5（勘正候选）桶查找键归属**：§5 asm 直读——`6f22c470`／`6f22c6b0` 的 `6f215230` 桶查找 key 是各自 `[ebp+8]`，而 Save 核 `0x6f1d2d10` 最左压栈为 `[edi+0x24]`（slot id）⇒ 句柄值表的 `6f215230` 零键门作用于 **slot id** 而非 parentKey；`parentKey`／`childKey` 两层在 `6f22c570`（句柄）／`6f214770→6f22c710`（标量）体内。三体与标量 native 入口完整字节均不在库（查 `docs/evidence/`、`evidence/summaries/`、`game127.snapshot`、`e0234h` raw 零命中）。**裁决**：可观测行为按 H2 契约与任务书落码（`parentKey==0` ⇒ 不写／缺省），机制层次归属待补证；若 `6f214770`／`6f22c570` 无零键门则该边界需改。
- **未决⑥（返回值）**：返 `B` 的 42 名写入口成功路径返回值＝内层写核 `6f22c570`／`6f22cc90` 链返回值经薄壳透传，内层体未取证；失败路径 `eax=0` 为 asm 直证。本窗成功路径落 `true`、失败路径 `false`，**不宣称返回值已还原**。待补证输入输出：`SaveUnitHandle(ht≠null,p≠0,c,活句柄)`、`SaveStr(…)`、`StoreString/StoreUnit(…)` 的 `eax`。
- **K-6（勘正候选）`HaveSaved*` 漏纳**：`HaveSavedBoolean/Handle/Integer/Real/String` 5 名在 `native_table.rs`（`0x6f1e6f60..0x6f1e7060`），但审计 `family()` 只认 `HaveStored`／`RemoveSaved` 前缀 ⇒ 落 OTHER（审计族「对局流程/存读档」），E-0319 机械口径 122 未纳入、零入口取证；而契约 H3 与任务书 H3 均点名 `HaveSaved*`。**裁决**：按 H3 契约文字（每类型独立值表）与同族 `Load*`／`RemoveSaved*` 门形落码（5 名单列，不计入 45/77 两族锁）；入口体待补证。
- **未决⑦（共享 Load 存活门）**：共享 Load 核 `0x6f1f09c0` 仅前 17 条入 §5；F1 的 rig 未 hook 任何校验器而匹配向量返回存量原值 ⇒ 蕴含共享型 Load 不过 CAgent 存活门（仅 tag 门）。任务书 H5 段末句所列 `fx_env` 四域因此**不接**存活态。待补证：`0x6f1f09dc` 起后段 asm。
- **未决⑧（GameCache 五型分表）**：Hashtable 四标量分表为真字节定谳；GameCache 五型写核（`6f22c160/c680/c970/cc60/cf30`）与 `FlushStored*` 五核互异、与 Hashtable 写核族相邻同构，**按分表实现（类比推断，无专门真字节向量）**。
- **K-7（勘正：`GetStoredUnit` 不存在）**：任务书 H6 列 `GetStored…{Boolean,Integer,Real,String,Unit}`，但 1.27 `common.j`／`native_table.rs`／E-0319 摘要 §1 的 `GetStored*` **仅四名**（无 `GetStoredUnit`；单位读回＝`RestoreUnit`，E-0319 勘正 K-4 归 E-0318）。本窗落码时曾沿任务书措辞误加 `GetStoredUnit` 臂，经 dispatch 名集与摘要 §1 机械对拍（128 对 122）发现并删除——按证据不落该臂，任务书此处属口径偏差。
- **未决⑩（`SaveGameCache`／`ReloadGameCachesFromDisk`）**：写档体与格式映射未展开（E-0319 未决⑤）⇒ 入桥为具名结构化拒并留交界事件记录，不以成功返回冒充。
- **任务书与证据出入（以证据为准）**：任务书 H5 段末「对接 `fx_env` 图像·闪电·贴花·TextTag 存活态」与未决⑦冲突，按证据不接；C1-EV 任务记录称 `SaveFogModifierHandle` 起共享核 `0x6f1f3a90`，与 E-0319 摘要不符（该名走独立核 `0x6f1d25e0`，tag=None），仅本记录注明、不改他窗文件。

## 实现范围

1. 新增 `crates/war3/src/world_runtime/cache_hashtable/{mod,gamecache,hashtable,handle_store}.rs`
2. 新增 `crates/war3/src/script_runtime/cache_hashtable_natives.rs`（122 名＋`HaveSaved*` 5 名入桥）
3. 最小接线 `crates/war3/src/world_runtime.rs`、`crates/war3/src/script_runtime.rs`、`crates/war3/src/script_runtime/tick_exec.rs`（加 1 字段＋单行 `try_call_cache_hashtable`）
4. 新增验收套件 `crates/war3/tests/battle_cache_hashtable_e0319.rs`；同步 `crates/war3/tests/native_coverage_audit_e0211.rs`
5. 文档同步：`docs/evidence/e0319.md`（消费认领＋消费注记一）、`docs/EVIDENCE.md`、`docs/TRACKS.md`、`docs/matrix.md` §3.3、`.zcode/plans/battle-parity-ledger.md`（R60）

不触碰：`menuflow/`、`glue/`、`fdf/`、`prefs/`、`render/`、`harness/`、`menu-parity-ledger.md`、`worldrender-parity-ledger.md` 与他窗在途文件。

## 验证结果

聚焦验证口径（2026-12-02，工具链 `D:\c-migrated\rustup\toolchains\stable-x86_64-pc-windows-msvc\bin`；全量套件未跑）：

- `cargo test --workspace --test battle_cache_hashtable_e0319`：exit=0，**8/8 passed**（0 failed）
- `cargo test --workspace --test native_coverage_audit_e0211 -- --nocapture`：exit=0，**8/8 passed**（0 failed）
  - 实测台账：`NATIVE_TABLE` 1291 名＝`ArmedOk=529 ArmedReject=68 TableUnsupported=694 NotInTable=0 Panic=0`（有臂 **597/1291**）；`common.j` 1160 名＝`ArmedOk=529 ArmedReject=68 TableUnsupported=563`（有臂 **597/1160**）
  - 族级清零：`游戏缓存/同步存储/哈希表` **45/45**（43 Ok＋2 存档交界 Reject）、`存档句柄序列化（Save/Load*Handle）` **77/77**、`对局流程/存读档` **16/35**（含 `HaveSaved*` 5 名，原 11/35）
- `cargo test --workspace --test jass_tick_exec_e0211_e0231`：exit=0，**18/18 passed**
- `cargo test --workspace --test battle_fx_env_e0313`：exit=0，**8/8 passed**
- `cargo test --workspace --test battle_quest_board_e0311`：exit=0，**12/12 passed**
- `cargo test --workspace --test evidence_index_format`：exit=0，**5/5 passed**
- `cargo test -p war3 --lib cache_hashtable`：exit=0，**23/23 passed**（692 filtered out）
- `cargo check --workspace --all-targets`：exit=0（本窗新增模块零 warning）
- `rustfmt --edition 2021 --check`：本窗全部新增/独立源文件（`cache_hashtable/{mod,handle_store,hashtable,gamecache}.rs`、`cache_hashtable_natives.rs`、`tests/battle_cache_hashtable_e0319.rs`、`tests/cache_hashtable_e0319/handles.rs`、`tests/native_coverage_audit_e0211.rs`、`tick_exec.rs`）exit=0，零 diff；全部本窗文件纯 LF（CR=0）
- 消费期勘正实测补充：① `SyncStored*` 核实为三参 `(Hgamecache;SS)V`，读本地存量入 E-0210 Store/Clear 对，不覆写本地表；② `DestroyQuest` 在 `quest_board` 中置 `detached = true`，`CoreLiveness` 补 `!q.detached` 后防悬空闭合；③ `DestroyEffect` 按 E-0313 E3 区分 `TimedDeathAnim`（存活）与 `ImmediateDestroy`（不存活），验收套件两分支均已实测通过。

