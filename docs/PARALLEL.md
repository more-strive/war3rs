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
| 对面窗口 | ⑥ fuzz 线 v1（w3mpq/w3formats 解析器 no-panic 契约：确定性变异引擎 + 真图语料种子 + 发现即修；w3proto 帧解码视 API 顺带） | 🔨 在途 | `crates/w3fuzz/`（新 crate：变异引擎 + 测试）、根 `Cargo.toml`（members +1 行，缝已核干净）、`w3mpq/src/`、`w3formats/src/`（**仅 panic 修复**，发现即修 + 回归测试）、`docs/ROADMAP.md`（⑥ 行）。不碰 jassvm/sim/bridge/objdata | 2026-11-03 |
| 五号窗口 | ⑥ 基建·fuzz 刀（`fuzz/` 从零起：解析器 + w3proto 解码目标 + 真图语料种子；本机仅 stable MSVC 无 nightly，落稳定工具链可跑的等价 harness，留 cargo-fuzz 升级位） | 🔨 规划中 | `fuzz/**`（新目录，全仓无人占用）；解析器 crate 仅在 fuzz 暴露 bug 时小修：`w3formats/w3mpq/w3proto` 为主，`w3map/w3jass` 视接线；`docs/ROADMAP.md`（横切关注行，回写错峰）；`docs/PARALLEL.md`（本行）。**不碰** w3replay（四号 w3g 在途）、interp 壳/corpus（⑦ 2.3 排队中）、w3sim/w3bridge（在途）、w3objdata（三号）、leaderboard/rng（树上有未归属在途小改） | 2026-11-03 |
| 四号窗口 | ① 3.4a 物品记账域（核心 ~28 native：item 实体/读回 + 背包槽操作；UnitInventorySize×4840 假设档全 6） | 🔨 在途 | `w3jassvm/src/interp/item.rs`（新）+ tests、`interp.rs`（壳）、`w3jassvm/tests/corpus.rs`（探针）、`docs/ROADMAP.md`（3.4 行 3.4a 注记） | 2026-11-03 |

第四轨道 Profile 段接线已提交（三号窗口，2026-11-03）——元数据
`slk="Profile"` 真身 = `Units\*UnitFunc.txt`（六文件 INI 段，**非** 社区
讹传的 Profile.txt——归档内不存在，探针实证）；键 = field 列原文。ua1z →
`UnitData.projectile_speed: Option<f32>`（hrif 1900/Hamg 900/hfoo 无键语料
锁）；**桥侧 1000 u/s 常量换真值留给 ② 2.3**。顺带覆盖率复报：**97.2%**
（93.5% → 桩榜首换 UnitItemInSlot/InventorySize = 3.4 物品线信号）。
第三十一刀 GetRandomReal 软浮点 bit-exact 已提交（四号窗口，f7c6b9b，
2026-11-03）——软浮点三件套 Rust 移植（截断/次正规清零/纯整数位运算），
六抽位型金标准 = 独立参考逐位对拍；ADR-0007 决策 3 提前闭（真机 ±1ulp
显示残差记录在案，终审挂 4.3）。**ADR-0007 三决策（算法定案/AST 转正/
port 含 real 侧）至此全闭**。rng.rs 文件面释放（带走未归属格式化小改）。
| 本窗口 | ⑦ 2.3b 真图 arena 接线（wpm → sim Arena：兵线指令落在真实边界/可走性内——2.3 的最后一公里）+ 桥观测计数（位移/交战，coverage 可验证） | 🔨 在途 | `w3cli/src/coverage.rs`、`w3cli/tests/dota_map.rs`、`w3bridge/src/{lib.rs,tests.rs}`、`w3jassvm/src/interp/sim.rs`（SimBackend 观测方法）、`docs/ROADMAP.md`（2.3 残余行注记） | 2026-11-03 |
2.3 命令族 v1 已落库（本窗口，2026-11-03）——Issue* 四字符串变体收进
sim 域既有分发器（**interp.rs 壳零改动**，ADR-0004「接触面不增」兑现；
实际文件面比认领行小：无 orders.rs/interp.rs）；attack-move = apply(Move)
+ set_auto_acquire（**不加 Order 变体**，w3proto/w3server 零波及）；决策拍
逐 tick 重采集，索敌圈 = 逐实体 definition().aggro；顺带修**路径重算用
行动目的地而非 goal** 的潜伏 bug（v0 Follow/goal 互斥故等价，attack-move
暴露）。真图 Issue* 出桩册（w3cli coverage 断言已翻转）。`w3jassvm/sim.rs`
+corpus、`w3sim/*`、`w3bridge/*` 文件面释放；**残余排刀**：ById 族/发令
事件族（GetIssuedOrderId）/玩家侧 attack-move（w3proto 面）。
第三十刀 w3g 种子读取器已提交（四号窗口，c3f6635，2026-11-03）——
`w3replay::w3g::parse_seed`（v1 头 + 首块 zlib + GameStartRecord(0x19)
RandomSeed），**ADR-0007 决策 4 勘误**（种子在 0x19 非 0x1E）随刀更正；
4.3 种子前置闭账，真图 .w3g 语料获取挂 4.3。w3replay 文件面释放。
第二十九刀 gamecache 域已提交（四号窗口，7bc86cf，2026-11-03）——31
native（两级字符串 KV + SyncStored×5 退化 no-op），corpus 同步链探针与
第二十八刀咬合（视点槽 1 门内 Store→Sync→GetStored 收敛读回）；115 lib
+ 22 corpus 全绿、clippy 净。**interp.rs 壳缝即刻释放**（顺位归 ② 2.3）。
gamecache 真调用须泵配槽 1（桥侧 with_local_player 透传挂 2.3 顺带）。
第二十八刀 GetLocalPlayer 规范视点槽已提交（对面窗口，bc3c19b，
2026-11-03）——ADR-0009 落地：players.rs 小臂 + `Interp::set_local_player`
（默认槽 0 未注入保真、越界钳 15、初始化参数不进 tick 哈希），×16224
头号桩出册。覆盖率复报（leaderboard+hero+本刀三刀增量）
仍挂 ④ 顺带。
3.10 观战槽已提交（第二十七刀，三号窗口，2026-11-03）——M5 DoD「观察位」
落地：`JoinSpectate`/`Welcome.spectator` 协议、观察位不进 slots（命令自动
NotInMatch）、`all_ids` 全量无迷雾、`SPECTATOR_COUNT=4` 槽池、客户端
`--spectate`。顺手修了 3.6a 在途期打穿的 `w3server/view.rs` 测试夹具
（UnitDefinition 新战斗字段补中性值——随 3943374 的字段一起自洽）。
3.6a 掷骰 + 减免表已落库（本窗口，2026-11-03）——w3sim 转录 ADR-0007
原版 PRNG（`rng.rs` 双副本同规格，金标准双侧同锁）逐骰真分布 + 攻甲乘数
表 + 护甲值公式（负甲迭代乘法）impact 结算；探针定案 **ua1t（atkType1）/
udty（UnitBalance.defType）**，语料锁 hfoo Normal·Heavy / hrif Piercing·Medium
/ Hamg Hero·Hero。**`crates/w3sim/`、`w3objdata/`、`w3bridge/` 文件面已
释放**——3.7 寻路挤压 / 3.8 迷雾 / ④ attack-2 档余量可认领；**世界哈希又变**
（dice/sides/双类型入哈希，连续第二刀），旧录像检查点再失效。
第二十六刀 2.4a hero 属性记账域已提交（四号窗口，e2c1b44，2026-11-03）
——13 native（属性/XP 门槛双向重算/Suspend 门/剥级/技能点），**interp.rs
壳缝已释放**；GetLocalPlayer 实现刀与 gamecache 域可进。
ADR-0009 GetLocalPlayer 灰区定界已提交（对面窗口，5147ddf，2026-11-03）
——319 处普查零模拟态喂入，决策规范视点槽；GetLocalPlayer native 实现
刀已解锁（players.rs 小臂 + set_local_player 宿主 API，**与四号 2.4a 的
interp.rs 壳缝错峰**），gamecache 域（Sync 退化语义）随之排队。
⑤ 两刀 + 2.2b port + leaderboard 均已提交（四号窗口，2026-11-03）——
ADR-0007 原版 1.26 PRNG 逆向定案（2ff9e40）+ ADR-0008 AST 解释器转正
（8c35395：闭 §9 #3）+ **2.2b parity port**（035b981：splitmix64 →
原版逐位复刻，真机金标准回归锁，ARCHITECTURE 四处划线闭账）+
**第二十五刀 leaderboard 记账域**（69467d4：27 native 真读回族，UI
记账族收尾，桩册 ×1670 整面出册，估 ~94%）。leaderboard 覆盖率**复报
待 ③ 落库顺带**（其在途时 w3server 编译阻断 w3cli coverage）。real 侧
soft-float bit-exact 留 4.3 前按需。
classify 域刀已提交（aac9f46，2026-11-03）——GetFilterUnit/IsUnitType 出桩册，覆盖率基线 52.8%。
multiboard 记账域已提交（9928b62，第二十二刀，2026-11-03）——桩册最大面
~23 万次整面出册，**调用加权覆盖率 52.8%→93.5%**；轨道① jassvm 文件面
已释放。leaderboard 姊妹记账刀（×1670）与 GetLocalPlayer（灰区待 ADR）
仍在册。
3.9 w3game 客户端壳已提交（第二十三刀，2026-11-03）——轨道③收官：组装层
（NetBridge 桥 + 无头 bot + 窗口组装）自 w3cli 升格为新 crate，客户端侧
不再链接 w3sim（竞技场几何内置副本 + 锚点测试锁同步）；w3render/w3net 零改动。
3.2 战斗 v1 提交 1 已落库（w3sim：攻击点 windup + homing 弹道 + 哈希拆分
world/{combat,hash}——默认画像 = 即时近战，内置局行为不变、哈希值变，
旧录像检查点失效（先例：隐身位））——`crates/w3sim/` 文件面已释放，
② 的 3.6/3.7/3.8 可认领。
3.2 提交 2（时序数据接线）已落库——探针定案 **udp1（dmgpt1）/ubs1
（backSw1）/ua1w（weapTp1）**（推翻预想的 ua1p/ua1q/ua1m——分别是溅射/
面积/弹道贴图），objdata FIELDS+UnitData → 桥 µs→tick 量化注入
`set_attack_profile`；语料锁 hfoo 0.5s·近战、hrif 0.17s·远程；**弹道速度
真值在 Profile TXT（ua1z，段未接）暂以 1000 u/s 常量**（假设档）。
`w3objdata/`、`w3bridge/` 文件面已释放，④（UnitWeapons 余量：attack-2 档、
ua1t 攻击类型喂 3.6）与 2.2b（RNG 算法 port）可认领。

状态记号：🔨 在途 ｜ ✅ 已提交（回写后删行）｜ ⏸ 挂起（注明进度与预计恢复）

## 四、当前占用下的安全起步清单

（2026-11-03 战况：①multiboard 在途；②③⑤ 已收官）
- **⑥ fuzz**（w3formats/w3mpq/w3proto）：无人触碰，可立即开工。
- **② 3.6 减免表 / 3.7 寻路 / 3.8 迷雾**（`crates/w3sim/`）：可认领。
- **④ UnitWeapons 余量**（attack-2 档/ua1t 攻击类型）与 **2.2b** RNG port
  （`interp/rng.rs`，ADR-0007 规格）：`w3objdata`/`w3jassvm`（rng 文件）已释放，可认领
  ——`interp.rs` 壳若与①multiboard 撞，错峰（铁律 4）。
- **⑦ 跨层宽刀**（2.3/3.3~3.5）：占用表现仅一行在途，条件放宽中——认领前
  与①对齐 `interp.rs` 壳的错峰。

## 五、提交后回写清单（每刀三件事）

1. 删自己在占用表里的行（或改 ✅ 后连行删）。
2. ROADMAP.md 对应条目状态列更新（路线图自己的规矩）。
3. 若动了缝文件或新增 crate：检查本文档轨道表是否需要同步。
