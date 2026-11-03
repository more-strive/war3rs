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

4.3 本体 v1 已提交（第三十六刀，对面窗口，a7d5533，2026-11-03）——
`w3replay::w3g::parse_timeline`：全块解压（Z_SYNC_FLUSH 逐块读满 dsize）+
ReplayData 走读（TimeSlot 命令块包络/聊天/离场/校验/0x1A..=0x1C 尾记录/
零垫尾）。**真语料寻获并入库**：本机 Logs/09Game/LastReplay 共 50+ 局
1.26 录像全量冒烟走通（块节拍 100ms 自洽），两局入库 testdata/replays、
一存根入库 replays-stub 锁拒收路径。格式文档三处野外坑实证修正：0x22
长度字段 u8 恒 4（非 u16）、0x20 Chat {u8 玩家, u16 长}（文档顺序相反、
载荷前缀 4~5B）、0x17 定长 14B。w3replay 文件面即刻释放。
⚠ 注意两点：① `cargo test -p w3replay` 因真语料冒烟 ~2-3 分钟（本机
在场时），全工作区测试耗时上升属预期；② 五号可把 w3g fuzz 靶种子换成
testdata/replays 真局（原合成种子仍保留）。剩余面：动作负载逐 id 长度
推断表（驱动刀前置）+ 驱动器/回归跑（需 bridge/w3cli）。
另：刀号已三次撞车（三十二 ×2：b4a5bd9/02b90e5；三十四 ×2：d84409f/
61109e8）——提交前请 `git log --oneline -5` 核对最新号再编号，历史不改。

3.7 寻路挤压 v1 已提交（第三十五刀，三号窗口，2026-11-03）——碰撞层三件套
（档位量化 16≡31 锁 / 分离相位 / 占用检查+滑移避让）；Def.collision 入哈希
（旧检查点三连失效）；内建近战射程 40→100（碰撞和 64 下 v0 值被证伪）。
桥侧 definition() 的 collision: 0.0 为声明过的编译缝（ucol 真值链待后续）。
v2 余量：方形档位+(16,16) 偏移、盟友让位、转身速率。
第三十四刀 as_num 批量修已提交（四号窗口，61109e8，2026-11-03）——
hero/leaderboard/multiboard/players 四处整参提取改 Value::Int 直取 +
四条大整数回归锁（第三十二刀 item 域抓到的 bug 类清零；players 的
fourcc 能力码为实害点）。123 lib + 24 corpus 全绿。四文件面释放。

第三十四刀 w3fuzz 扩面已提交（五号窗口，d84409f，2026-11-03）——接
b4a5bd9 留言缝：契约对象扩为五 crate（+w3jass/w3map/w3replay）；jass
parse+check 双层种子（真图 war3map.j 整本）、map 整图装载全管线（变异
归档→解压→各格式 parse 的组合链）、proto→ClientView 视图、formats 补
blp/slk×2/w3o×3、w3g parse_seed（合成种子自证可解析）。全套 MULT=20 +
jass/map ×50 深跑零 panic。**本刀起手原认领 fuzz 独立骨架，因第三十二刀
同轨落地而转向移植独有面**——骨架弃置零残留；crates/w3fuzz 文件面即刻
释放（cargo-fuzz 升级位与真 w3g 语料锁分别留给后续刀与 4.3 刀）。
第三十二刀 item 记账域已提交（四号窗口，02b90e5，2026-11-03）——40
native（实体读回 + 背包槽 + 掉落三态），UnitInventorySize×4840 出桩
（恒 6 假设档）；**测试抓到 as_num() 经 f32 吞大整数低位的提取 bug**
（item 域已修，leaderboard/hero/multiboard 潜伏面记档待批量修——
树上 gamecache/leaderboard 的未归属在途改动疑似已在做，认领前对齐）。
留桩：Use×3/Enum/ItemData 名册。interp 壳与 corpus 缝释放。

第三十二刀 fuzz 线 v1 已提交（对面窗口，b4a5bd9，2026-11-03）——
**⑥ fuzz 线已被本刀占用并收官**，五号窗口认领的同名刀请转向：解析器 +
w3proto 解码目标 + 真图语料种子 + stable 工具链等价 harness 已尽数落在
`crates/w3fuzz/`（`cargo test -p w3fuzz` 即跑，`W3FUZZ_MULT` 深跑放大，
失败带 seed/iter 逐位复现；×20 深跑 5.7 万变异零 panic）。**可接的缝**：
① w3fuzz 扩面（w3map/w3jass/w3replay 解析目标 + 语料缺失环境的合成
种子）；② cargo-fuzz/nightly 升级位（覆盖引导，基建成本另议）；
③ ⑥ 其余项（§4.1 体量门禁豁免表只减不增审计 / 泄漏测试保绿巡检）。
另：本刀期间并行提交卷走了我对 ROADMAP 横切行的先行编辑（已在
b4a5bd9 修正编号引用）——**各窗提交 ROADMAP 前请 git diff 核 hunk 归属**
（铁律 2 的 ROADMAP 特别版）。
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
2.3b 真图 arena 已落库（本窗口，2026-11-03）——`Map::walkable_grid()`
中性出口 + `Arena::from_cells_with_origin`（原点参数补齐——旧入口硬编码
(0,0) 是真图兵线站桩的根因）+ 桥观测计数（位移>4格/交战事件，SimBackend
默认 0 缺席兼容）。真图 `-ap` 230s：61 单位开拔、810 交战、覆盖率 98.8%；
dota e2e 12/12 含兵线开拔+接触断言。`w3sim/arena.rs`、`w3map/`、
`w3bridge/`、`w3jassvm/sim.rs`、`w3cli`（coverage/e2e）文件面释放。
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
