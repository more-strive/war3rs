# 多窗口并行开发协调板

日期：2026-11-03 ｜ 配套：[ROADMAP.md](ROADMAP.md)（做什么）、ARCHITECTURE.md §7（里程碑）

同一工作区、同一 `main`，不用 worktree。多窗口（人/agent 会话）并行开发时，
**本文档是唯一的占用登记处**：新窗口进场先读 ROADMAP.md 定方向，再来这里
认领轨道、查占用、避开在途文件面。每完成一刀，回写占用表与 ROADMAP 状态列。

---

## 一、铁律（防互踩的六条）

1. **先认领后开工**：动代码前的第一个动作 = 在下方「占用表」加一行。
   占用即独占该刀的文件面；未认领就动别人的文件面 = 冲突全责。
2. **按文件提交**：只 `git add <明确文件>`；**禁止 `git add -A` / `git add .` /
   `git commit -a`**——会把别的窗口的半成品卷进自己的提交。
3. **一刀一提交，快进快出**：延续既有纪律；落刀即提交即释放占用。
   半成品须过夜时，占用表状态改「挂起」并注明进度。
4. **共享缝错峰**：下列文件是多轨道都要小改的缝，改前先 `git diff <文件>`
   确认无未提交改动，有则等对方提交后再动：
   - `w3jassvm/src/interp.rs`（每个域刀都加 mod/dispatch/field 三处）
   - `w3jassvm/src/interp/sim.rs`（`SimBackend` trait——跨层刀的合缝）
   - `w3objdata/src/lib.rs`、根 `Cargo.toml`、`docs/ROADMAP.md`
5. **测试按 crate 圈定**：占用表上还有别人的活刀时，只跑
   `cargo test -p <自己的 crate>`；全仓测试只在占用表清空（或只剩自己）时跑。
6. **冲突即停手**：发现文件内容突变、或编译错误不属于自己改动——停手，
   查占用表与对方窗口对齐；**不要覆盖**。

本文档自身是共享文件，但各窗口只增删自己在占用表里的那一行，冲突面极小。

## 二、轨道分类（按 crate 文件面分组，结构稳定）

| 轨道 | 内容 | 文件面 | 依赖/互斥 |
|---|---|---|---|
| ① jassvm 域刀线 | 2.4 英雄属性、2.5 写侧地形、2.6 玩家槽位、multiboard/leaderboard 记账刀、gamecache 域候选 | `w3jassvm/src/interp/`（每刀以新域文件为主，壳三行） | 各刀相互独立；壳缝见铁律 4 |
| ② w3sim 模拟线 | 3.2 战斗 v1、3.6 减免/PRD（排 3.2 后）、3.7 寻路挤压、3.8 迷雾 | `crates/w3sim/` | 与轨道①几乎零重叠；**与⑦共享命令/施法管线，互斥协调** |
| ③ 客户端壳线 | 3.9 w3game 组装（render+input+net 客户端） | `w3render/`、`w3net/`、新 crate、根 `Cargo.toml`(+1 行)、`w3cli/` | 完全独立，随时可开工 |
| ④ 对象数据线 | UnitWeapons 接线（classify 的 ATTACKS_*/MELEE/RANGED 定案等它）、AbilityData 消费面（喂 3.3/3.6）、Profile/Misc TXT 余量 | `w3objdata/`（新文件为主，lib.rs 缝） | 供数给②⑦；自身独立 |
| ⑤ 文档/决策线 | 2.2 残余：原版 PRNG 逆向 ADR（下一号 0007）、ARCHITECTURE §9 待决策 #3（AST vs 字节码，性能数据已可定）、ROADMAP 状态列 | `docs/adr/`、`docs/*.md` | 零代码冲突，随时可开工 |
| ⑥ 基建线 | fuzz（w3formats/w3mpq/w3proto 解析器）、§4.1 体量门禁、clippy、泄漏测试保绿 | 解析器 crate、`fuzz/` | 与 VM/模拟主线不相交 |
| ⑦ 跨层宽刀区 | 2.3 命令族（VM+桥+sim 三层）、3.3 技能管线、3.4 物品/背包、3.5 英雄循环（依赖 2.4）、2.6 若走 server 协同 | 跨 `w3jassvm`+`w3bridge`+`w3sim`（+`w3server`） | **独占多轨道文件面：认领时占用表须基本空旷，且与②错峰** |

选刀原则（延续 ROADMAP）：真图调用密度优先、语义 > 数字；跨层宽刀宁可串行
也不与其他轨并行——历史上第十九刀这类五件套就是单人单线落的。

## 三、占用表（活表——各窗口只维护自己那行）

| 窗口 | 轨道/刀 | 状态 | 占用文件面 | 起 |
|---|---|---|---|---|
| 本窗口 | ② 3.2 战斗 v1——**提交 2：时序数据接线**（ua1p/ua1q/ua1m 探针 → objdata → 桥 → `set_attack_profile`；提交 1 w3sim 机制已随本刀落库） | 🔨 在途 | `w3objdata/src/{lib.rs,units.rs}`、`w3objdata/tests/unit_data.rs`、`w3bridge/src/{lib.rs,tests.rs}`、`docs/ROADMAP.md`（3.2 状态列行） | 2026-11-03 |
| 三号窗口 | ③ 3.9 w3game 客户端壳（组装层升格出 w3cli，客户端解 w3sim 依赖） | 🔨 在途 | 新 crate `crates/w3game/`、`w3cli/{Cargo.toml,src/{cli,main,render}.rs}`、删 `w3cli/src/client.rs`、根 `Cargo.toml`(+1 行)、`ARCHITECTURE.md`(去「规划」标记)、`docs/ROADMAP.md`+本文件（提交回写）。w3render/w3net 零改动 | 2026-11-03 |
| 四号窗口 | ⑤ ADR-0007 原版 PRNG 逆向（闭 2.2 残余；顺落则续 ADR-0008 AST vs 字节码闭 §9 #3） | 🔨 在途 | `docs/adr/0007-*.md`（新文件）、`docs/ROADMAP.md`（仅 2.2 状态列行） | 2026-11-03 |
| 对面窗口 | ① multiboard 记账刀（第二十二刀：桩册最大面 ~23.1 万次，纯 VM 记账） | 🔨 在途 | `w3jassvm/src/interp/multiboard.rs`（新）+ tests、`interp.rs`（壳三行）、`w3jassvm/tests/corpus.rs` | 2026-11-03 |

classify 域刀已提交（aac9f46，2026-11-03）——GetFilterUnit/IsUnitType 出桩册，覆盖率基线 52.8%。
3.2 战斗 v1 提交 1 已落库（w3sim：攻击点 windup + homing 弹道 + 哈希拆分
world/{combat,hash}——默认画像 = 即时近战，内置局行为不变、哈希值变，
旧录像检查点失效（先例：隐身位））——`crates/w3sim/` 文件面已释放，
② 的 3.6/3.7/3.8 可认领。

状态记号：🔨 在途 ｜ ✅ 已提交（回写后删行）｜ ⏸ 挂起（注明进度与预计恢复）

## 四、当前占用下的安全起步清单

（2026-11-03 战况：①multiboard / ③w3game / ⑤ADR / ②提交2 在途）
- **⑥ fuzz**（w3formats/w3mpq/w3proto）：无人触碰，可立即开工。
- **② 3.6 减免表 / 3.7 寻路 / 3.8 迷雾**（`crates/w3sim/`）：提交 1 已释放，可认领。
- **④ UnitWeapons 接线**：`w3objdata` 被本窗口提交 2 占用——排队等落库。
- **⑦ 跨层宽刀**（2.3/3.3~3.5）：占用表四行在途，暂不满足"基本空旷"条件。

## 五、提交后回写清单（每刀三件事）

1. 删自己在占用表里的行（或改 ✅ 后连行删）。
2. ROADMAP.md 对应条目状态列更新（路线图自己的规矩）。
3. 若动了缝文件或新增 crate：检查本文档轨道表是否需要同步。
