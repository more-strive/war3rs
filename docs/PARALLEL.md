# 多窗口并行开发协调板

日期：2026-11-04 ｜ 配套：[ROADMAP.md](ROADMAP.md)（做什么）、ARCHITECTURE.md §7（里程碑）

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
| 隐藏块窗（本会话） | ⑥④ 隐藏块对象数据刀（刀号提交前核）：DotA 归档 1284 隐藏 MPQ 块探查（块表×哈希表差集 + 签名识别）→ 自定义 rawcode（e00E×169 等）的 w3u/w3t 等修改表真值接入装载链（`Map::load` 回退）——M5 整局单位数值前置（第二十一刀记档候选）。先探针后定案；加密无名块密钥不可推则如实记档不硬解 | 🔨 在途 | `w3mpq/src/`、`w3map/src/lib.rs`（装载缝）、`w3formats/src/`（预计零改）、`w3objdata/src/`（预计零改，仅探针验证）——不碰 interp/bridge/w3cli 面 | 2026-11-04 |
| 本窗口 | ⑥ VY2 恢复链 e2e（2.5 DoD 级验收；刀号提交前核）：真图 chat "+terrain/-terrain" 注入 → 泵 → 断言写侧台账非空（bridge 观测计数 accessor，combat_events 同款先例）——SetTerrainType 写面在真图恢复链上的首证 | 🔨 在途 | `w3bridge/src/lib.rs`（观测计数一行）、`w3cli/tests/dota_map.rs`（e2e 一件） | 2026-11-04 |

第六十六刀 ① quest + sound 记账域已提交（七号窗口，5a71c63，2026-11-04）——
UI 记账族收官（multiboard 22 / leaderboard 25 / env 64 后最后两域）。探针
定案 78 native（1.26 生效版）：quest 27（双级句柄表、**板/条目独立生命
周期假设档**、IsQuest×5 真读回、默认仅 enabled、Flash/ForceUpdate 空转）
+ sound 37（Create×4 全形参记账 + Setter 族 + Start/Stop 播放位 + 真读回
IsPlaying/IsLoading 恒 false 假设档/**Duration=Set 覆盖值联动**）+ music
全局态 12 + GetAbilitySound×2 假设档空串（45 刀目录无声音标签记档）。
记账态直断锁契约（env 先例）+ Sound 读侧 allow(dead_code) 注明 3.9 客户端
契约。桩册测试样例换相机/迷雾修改器族（原 CreateQuest 样例被本刀变真）
+ 顺带修六十五刀 sim/tests 潜伏 type_complexity。152 lib + 26 corpus 全绿、
clippy 净；**提交按新规双核暂存区**（事故后首刀）。壳缝排队模式第二次
完整走通（env 刀落库即插）。文件面即刻释放。

第三十八刀 3.5 英雄循环 v1 已提交（ZCode 窗口，2026-11-04，三提交
5b83f20/0045cce/dd84e15 + 桥缝 9c64588）——双向死亡同步链（世界击杀
带位置回灌 VM 点火死亡事件；脚本四路死亡迁移统一 despawn 世界）+
击杀 XP melee 分摊（ulev 查表/出生信息表记归属与英雄性/圈半径 misc
可覆盖）+ misc.rs（war3mapMisc.txt 最小面：**DotA 实证 NeedHeroXP
200..32400 + HeroExpRange=0.0——DotA 关掉引擎邻近分摊，XP 分发归其
脚本系统**）+ 门槛表换装（set_hero_xp_thresholds，e2e 装载链已挂）+
等级/复活事件（78/41、83/46，events 通用 fire_unit_event_pair）+
三围成长（ustr 族进 FIELDS、HeroSeed 急建档、小数累加器）+ ReviveHero
（复用 on_unit_created 世界重生，零新 trait 面）。**3.3 自本刀起依赖
全解锁**（AbilityData 四十五刀 + 死亡事件面 + local_player 泵）；3.4
消费侧同。e2e 语义修正两处沿刀落账：预置 132（脚本清理 dummy 不再
虚增）、倒计时活跃断言改 units_spawned_total 口径（新观测，不随移除
清位）。⚠ 桥缝两件本刀带走：with_local_player 透传（e2e 已配槽 1）+
projectile_speed 真值（弹道时序变，旧录像检查点再失效）。多窗竞态
实录：本刀期间 w3replay/objdata/w3jass 三度被在途打穿——分仓测试 +
轮询等恢复的节奏成立；刀号已至五十一，认领先 git log 核对。

第五十四刀 ① jassvm 小刀已提交（ZCode 窗口，2026-11-04）——EnumItemsInRect
（EnumCtx 加 item 槽照 Firing 的 Default 化先例；过滤/动作两态上下文
GetFilterItem/GetEnumItem 同栈共槽——与 GetEnumUnit|GetFilterUnit 同规
假设档；候选 = 活的**地面**物品 holder None，在包不参与——引擎口径
假设档）+ IsUnitIllusion 记账出桩（桩首 ×3198，无幻象系统如实恒 false，
真值挂幻象位落地——w3sim invisible 同族）。文件面即刻释放；w3jassvm
interp 壳/sched 缝释放。
第五十五刀 GetKillingUnit + killer 上下文已提交（ZCode 窗口，2026-11-04）
——桩首之源实证：GetPlayerId 本体无恙，×2824 桩调用全是
`GetOwningPlayer(GetKillingUnit())` 的 null 链（真图 159 处）。Firing 加
killer 槽 + fire_unit_death/pair 四路带 killer（世界击杀经 handle_of 反查/
伤害链带 source/KillUnit 与状态写入自杀路径 None）+ GetKillingUnit
native（事件外 null）。文件面即刻释放。复报（4000 tick 同口径）：
调用加权 **98.7%→99.7%**（桩调用 8067→2013，GetPlayerId+IsUnitIllusion
两刀合计 ×6022 出册）；桩首换血 = **GetPlayerController ×481（2.6 信号）/
SetWaterBaseColor ×201（2.5 写侧地形）/ SetStartLocPrio ×90（2.6）**；
wall 8.4s→15.2s（DotA 击杀记账系统拿到真 killer 后真正开跑——燃料余量
3.998B 不变，非约束）。
六十一刀 2.6 v1 + startloc 域已提交（ZCode 窗口，2026-11-04，两提交
d8980e0 + 本提交）——① 槽位真值注入链：六十刀 i32 门面收敛为枚举宿主面
（SlotState/PlayerControl crate 根 re-export）+ 桥透传 + e2e/coverage 注入
DotA 12 人局布局（0..=11 Playing/User、12..=15 Empty/None——RTI 槽检查
走真值，WO 不再桩态兜底）；② startloc 域（~110 调用出册）：Define/
绑定/prio 表 + ConvertStartLocPrio memo（MAP_LOC_PRIO_LOW/HIGH/NOT）+
读回族，corpus 探针真常量。**2.6 VM 半边至此全量**；剩余 = w3server
会话推导（M5 组装期）。文件面即刻释放。
⚠ 提交 2 发生**共享 index 竞态**：多方在途已暂存的 13 文件被裸
commit 卷入（a28db20^..HEAD amend 正名；sim/server/replay/proto
测试全绿自洽）。**纪律修正入规**：共享树一律 pathspec 提交
（git commit <files> -m），禁裸 commit 消费共享暂存区。**且 amend 同禁**
（后续实证）：04794a1 的 amend 实际改写了别窗刚落的 docs 提交（其 diff =
PARALLEL+ROADMAP 回写，原消息被顶替）——amend 的是 HEAD，而共享树上
HEAD 随时可能是别人的新提交。消息错了就追加勘误提交，不动历史。

第五十六刀 players 域 controller 三件套已提交（ZCode 窗口，2026-11-04）
——桩首 GetPlayerController×481 出册：ConvertMapControl（memo 族六常量
0=USER..5=NONE，common.j:126/286-291）+ GetPlayerController（默认 USER，
memo 回常量本体——`== MAP_CONTROL_USER` 惯用法成立；旧桩态是 Int(0)==Null
恒假）+ SetPlayerController（写侧 :894）。**memo 机械补第五族 control_h/c
双表**（原四族逐表匹配的 `_ =>` 会把 MapControl 别名到 slot_h/color_c——
撞表 bug 测试当场抓获）。纯脚本驱动零宿主 API；2.6 真值（会话槽推导）
就位后只改默认值来源。文件面即刻释放。复报：调用加权 **99.7%→99.8%**
（桩 2013→1506）；桩首换血 = SetWaterBaseColor ×201（2.5 写侧地形）/
SetStartLocPrio ×90（2.6）/ DisplayTimedTextToPlayer ×81 + CreateSound
×79（UI/sound 记账族）。

第五十八刀 ⑥ M5 DoD 命令延迟测量面已提交（七号窗口，63f70ba，2026-11-04）——
`w3game::latency` 小件 + NetBridge `latency_report()` + run_headless 收尾
打印。口径 = **点击→首个可能生效帧到达**（发包记 ack+时刻，收帧
tick>ack 即结算——同号帧不误结算、乱序安全、观察位零样本）；报告
count/均值/p50/最大。localhost 只锁 sane 形状（<5s），≤150ms 绝对值归
真机验收。4 单测（结算边界/序/统计形/空账本）+ 真 TCP 集成（样本≥1、
p50≤max）。墙钟只进报告（§5.5）——不触碰任何模拟路径。DoD 四件套
状态：延迟测量面 ✅（本刀）/ 泄漏绿 ✅（37 刀巡检）/ 录像可回放 ✅
（55 刀 desync + replay）/ 10 人整局——等 3.3 落地后组局。
w3game 文件面即刻释放。

第五十五刀 ⑥ 4.4 desync 工具 v1 已提交（七号窗口，ab008cd，2026-11-04）——
`w3replay::desync` 域 + `w3cli desync <a> <b>`。与单录像回放互补：录像 vs
录像（两服/两版本/干预前后）。可比性预检（帧率/初始化/起始哈希/槽位）→
命令流逐条对拍（首个差异命令，含一侧缺命令形）→ 检查点对拍（End 终局
计入）→ 前缀一致截断形。**判读口径**：命令差异先行 = 查输入侧；命令一致
而哈希分叉 = 模拟非确定性/版本漂移铁证（查 §5.5）。一致 = 零退出可当门禁。
五路测试 + 真二进制烟测（sim 双跑 255 命令逐记录一致——确定性自证副产品）。
顺带修 44 刀 CAP=0 后 gate 测试 absurd_extreme 潜伏 lint（<= → ==）。
⚠ 期间两次被 3.3 在途 w3sim/w3bridge 半成品阻断编译——等其自洽后过门禁
（铁律 6 停手不覆盖）。w3replay/desync + w3cli 文件面即刻释放。

第五十三刀 ⑤ ARCHITECTURE 同步已提交（七号窗口，2026-11-04）——
41/45/51 三刀公共面的架构文档回写（四处）：crate 表 w3objdata 行（三目录
unit/ability/item catalog）与 w3replay 行（w3g 种子/时间线/动作表）、
§5.2 对象数据合并段（三目录消费面 + Dur/HeroDur 双轨 + targs 27 token +
ItemStrings 名字层 + 探针定案注记）、M2 行余量口径更新（Profile 33 刀/
Misc 38 刀已接、提示文本余量收敛）。零代码；ARCHITECTURE 文件面即刻释放。

⚠ **4.3 语料缺席（2026-11-04 六号发现；同日用户澄清定案）**：
`D:/Game/Warcraft III-1.26` 是**另一台电脑**的安装目录——刀 36 在彼机
执行，而 `/testdata` 整目录 gitignore，50+ 局录像与两入库局/stub 从未
随 git 抵达本机（非「消失」，是跨机从未同步）。本机 war3 =
`testdata/WarcraftIIIFrozenThrone`（1.27.0.52240；w3cli art/coverage
的 MPQ 链已接的同一目录），**内无任何 .w3g/Logs/replay**。
**4.3 上半「动作长度推断表」与「w3g fuzz 真语料种子」两刀仍被语料
缺席卡死**（无真局即无「推断」，凭社区表抄录违背实证纪律——刀 36 刚
实证文档三处错）。解锁二选一：(a) 他机回迁 `Logs/`+`replay/09Game/`
（含两入库局与 stub）拷入 `testdata/replays`；(b) 本机 1.27 安装已
就位——跑一局即产 LastReplay（落 `testdata/WarcraftIIIFrozenThrone/
replay/`，1.26/1.27 命令流同族，1.27 局入库时按局点名核对；
`real_corpus_smoke` 现不探此路径，4.3 刀主顺带加探针）。刀 36 的
`real_corpus_smoke` 现走「缺席即跳过」分支，入库局保护已失——语料回归
后需重下两局入 testdata/replays。六号因此改认 ④。

第五十一刀 ④ ItemData 名册已提交（七号窗口，c6c2a69，2026-11-04）——
`items.rs` 域 + `item_catalog`（w3t 覆盖/自定义继承/孤儿记账，与单位目录
同款）。**29 个 i\*\*\* 4CC 全走 Items 元数据正规链**（物品复用单位元数据，
反查定案）：ilev=Level/icla=class（**7 值域全表实证**：Permanent/Charged/
PowerUp/Artifact/Purchasable/Campaign/Miscellaneous）/igol/ilum/iuse
（"-" 记 None）/iabi=abilList（逗号 4CC 表，衔接四十五刀 AbilityData——
mnst 法力石带 AIm2,AIrn 实证）/旗标族 iusa..iprn。**名字源定案**：
ItemStrings.txt 段内 Name=（本地化字符串表，语言随安装如实透传——本机
1.27 中文给中文；ItemFunc.txt 实证只有 Art 图标键，非名字源）。语料锚：
rat9 爪+9（Permanent/无充能/掉落池）/gold（PowerUp/卖禁）/odef（档 6/
600 金）/amrc（Miscellaneous/AIrt 链）。余量记档：w3t unam 名字覆盖、
商店库存三件（isst/isto/istr）归 3.4 消费刀。⚠ 刀号与 4.2 窗（c8cfb6c）
秒级竞态，本提交即时改号 51（自 amend，无下游引用）。lib.rs 缝排队即插
即用（三十八刀 2/3 落库后空出）。w3objdata/items 文件面即刻释放。

第四十五刀 ④ AbilityData 消费面已提交（七号窗口，53b5e57，2026-11-04）——
`abilities.rs` 域 + `ability_catalog`（w3a 标准段/自定义继承，单位目录同款装配）。
**字段映射生效层探针定案**（748 元数据行/799 底表行）：aran=Rng 施法距离、
atar=targs 目标语表（**27 token 全表值域**：air/ground/enemy/ally/self/hero/
organic/structure/ward/vuln/invu/…，TARGET_* 位集——语义判定归 3.3）、
aite=item、arlv=reqLevel，加 acdn/amcs/adur/ahdu/aare/abuf/aher/alev。
逐级 4 槽 `[Option<f32>;4]`（"-" 缺席记 None 不伪装 0；ANca 被动无 Rng 全线
None）+ levels 门控取值器（SLK 常带 levels 外模板值——AHbz Cool4=6 实测
入槽、门控挡在取值器）。**Dur/HeroDur 双轨语料铁证**：AHtb 风暴之锤非英雄
眩晕 5s/英雄 3s——`buff_duration(lvl, is_hero)` 消费面。语料锚：AHbz 暴风雪
全档（Cool6/Cost75/Area200/Rng800/BuffID=BHbd,BHbz）/ACca levels=1 分级
缺席/Aclf 乌云词表。EfctID（aeff 效果链）v1 不接记档。**3.3 技能管线的
数据前置就此齐备**（ability 记账域 15 刀 + 施法五相位管道 16 刀 + 本刀），
桥/sim 消费腿归下一个占桥者；w3objdata/abilities 文件面即刻释放
（lib.rs 缝已提交，三十八刀 objdata 腿可进）。

第四十一刀 w3g 动作长度表已提交（七号窗口，d3d5b42，2026-11-04）——
`w3g::actions`：社区 action 文档 v1.01 §2.0 全表（≥1.14b 编号），**头标
矛盾按字段清单求和定案**（0x10 标 15 含 id、0x11..0x14 标字段和——技能
五形载荷 14/22/30/38/43，模块注释记档）；`parse_actions`（单块借视图）
+ `walk_actions`（`W3gActionTimeline` 自带解压流的区间索引、取用时现场
借用——无自引用安全零拷贝）；变长三类（cstr 存档/选择计数/触发聊天）+
未知 id `UnknownAction` 宁拒不硬解；整局「恰好耗尽」语料锁
`real_corpus_actions` **在场即验**（testdata/replays + **1.27 replay
目录探针**——上方 ⚠ 路径 b 的探针已埋，跑局即产即验）。**表为假设档**：
本机语料缺席，文档对错待语料机上 `cargo test -p w3replay` 逐局定案
（撞 UnknownAction/Malformed 即按局点名）。fuzz replay 靶扩
parse_timeline/walk_actions 全链 no-panic，合成种子补真形命令流
（定长 0x11/变长 0x16），真局在场即换靶（≤3 局）；MULT=20 深跑绿。
timeline 抽 `walk_stream` 供包络/动作两侧共用（既有测试不动，33 lib +
fuzz 7 靶全绿、clippy 净）。w3replay/w3fuzz 文件面即刻释放；驱动刀
（喂模拟器）待语料解锁。

第四十刀 ④ UnitData attack-2 + ucol 已提交（六号窗口，5bb2b9e，2026-11-04）
——`attacks_enabled` 位掩码（uaen→weapsOn，836 单位全量分布锁 {0:249/1:530/
2:1(echm)/3:56}）、`attack2: Attack2Profile`（UnitWeapons.\*2 列族，echm/ugar/
hgry/hpea 语料锚点）、`collision_size` 原始值（hfoo 31/hrif 32/hgry 8/hwtw 72
——量化归 sim）；ua1z/ua2z 同键别名实证（ugar 近战攻击一仍带 900 = 单位级
单值；echm 远程段缺键 None = 引擎默认，假设档记桥侧）。23 测试全绿、clippy 净。
**w3objdata 文件面即刻释放——三十八刀的 objdata 腿（misc.rs/ulev/三围）解锁**。
桥腿：attack2/ucol → `UnitDefinition`（同 projectile_speed 先例）归下一个占桥者
（三十八刀已认领桥缝两小件，可顺带 ucol）。


第四十三刀 w3jass 体量拆分已提交（分析窗，2026-11-04）——tycheck.rs(1061)→
壳(325)+{types,expr,tests}、parser.rs(837)→壳(161)+{decl,expr,tests}：Checker/
Parser 多 impl 块跨子模块，类型宇宙（types）与表达式推断（expr）、声明语句
（decl）与词法助手（壳）各一个关注点；内嵌测试随模块迁出，纯重构零语义、
lib.rs re-export（parse/check）路径零改动。豁免表 3→1（tycheck/parser 出表，
CAP 3→1）+ ARCHITECTURE 计数同步——**刀号与第四十二刀（w3proto，48b93c4）
撞车后顺延改 43**。验证：clippy -D warnings 净、test -p w3jass 21 绿、下游
-p w3jassvm 126 lib + 24 corpus 绿（语料回归零漂移）、fuzz jass 靶绿。
gate 在本刀提交树绿（工作树 w3replay 失效条目 = 其在途拆分刀，按其认领行
「先于本刀落库」由其删末条 + CAP→0）。PREP.md §二 随刀消费。
第六十刀 3.8 迷雾 v1·破隐交互 已提交（分析窗，2026-11-04）——
攻击出手/施法受令破隐（invisible 保持**效果态**，view.rs 判定零改动）、
CLOAK_FADE_TICKS=20 计时归零重隐（假设档 1s）、挥击中止不破隐（取消不
暴露——DotA 同构）；隐身位 + 重隐倒计时入世界哈希（旧检查点再失效）。
测试 +4：出手破隐+重隐 / 挥击中止不破 / 施法受令即破 / server fog 集成
（破隐窗口内 UnseenTarget 放行 → 重隐后同码拒——交互翻转的泄漏语义闭环）。
验证：w3sim 59、w3server 31+8 全绿、clippy 净、build w3cli 绿。
six_clients flake 复验（stash A/B）：无本刀改动 4 跑 2 挂——刀 52 记档的
既有竞态，与本刀无关。**余量**：哨岗/显影尘/宝石（3.4 道具面）、buff
临时隐身、fade 真值（随技能数据接线）。
第五十九刀 玩家侧 attack-move 已提交（分析窗，2026-11-04，刀 50 让路
记档的本轮兑现）——`w3sim::Order::AttackMove`：Move 全效果 + 索敌姿态在
apply 内**原子**落地（桥侧旧两步法保留；录像/命令流自此走单变体，回放与
实况同径——姿态不丢的 desync 纪律）；proto tag 4 往返锁；server wire 双向
转换 + ingest 所有权闸同形（无 UnseenTarget 面）；render `attack_move_command`
纯函数（姿态令不挑目标）+ 窗口 A 键布防/LMB 落点/右键·Esc 解除（NonSendMut
解构拆借同款手法）；w3replay playback/testkit 两处消费臂由编译强制齐补
（面空闲，最小臂）。测试 +4：sim 原子姿态/越界、proto 往返 tag4、server
异己拒+生效姿态、render 地面令/敌身上仍落点令/视口外 None。
验证：56/10/30+8/39/68 全绿、clippy 五 crate 净、build w3cli 绿
（w3net six_clients 仍为刀 52 记档的既有 flake，与本刀无关）。刀号预 57
被 2.6 窗（e9c2fb8）落走、58 为 latency 面，顺延 59。
第五十六刀 3.3 施法管线 v1 已提交（分析窗，2026-11-04）——w3sim
`world/cast.rs`（受令五闸/cast point 倒计时/完成 Cast→Effect→Finish→Endcast
同拍依序/死亡只发 Endcast/生根不攻击/法力+施法态+冷却+画像入哈希——旧检查点
再失效）；桥 `spell.rs`（AbilityCatalog 逐级画像量化注入 with_abilities、
宿主 cast_ability[技能册等级闸]、**step 第四拍相位回灌：法力同步先行→
五相位 fire_spell_event**）；jassvm sim.rs 桥域 API 四件（纯追加，
interp.rs 壳零改动）。合成 e2e：真注册 274/289/293 触发器，handler 内
GetSpellAbilityId/TargetUnit/X/扣费后法力全对。验证：w3sim 55 绿
（cast 7 件新）、jassvm 133+24 绿（**players 域 2 失败属另一窗口在途
中间态**——其 M 在 interp.rs/players*，非本刀面）、bridge 12+12 绿、
clippy 三 crate 净、build w3cli 绿。假设档：cast point 恒 0（acat 未接）、
Channel 受令时发、无 backswing。余量：ById 路由/PRD/buff 效果/词表/回蓝。
第五十二刀 4.1 断线重连 v1 已提交（分析窗，2026-11-04）——w3net 槽位按名
保留：Leave 不还池（座随对局烧死，DotA 同构——离线英雄留场、不容冒名顶替）；
Join 认座优先（names 台账 × sinks 在线判重 × 侧别对号），同名重连原座重挂走
既有 reset_outbox 恢复钩子（Welcome+关键帧+seq 清零，离线积压不继承）。
真 TCP 集成测试 3 件（同名认座+首帧关键帧 / 异名不顶替+原主可回 / 观察位
同座）。w3server 零改动。LAN 无鉴权假设档记源码；w3game 自动重连为余量。
⚠ 顺带 A/B 实证（stash 对照）：`six_clients_play_a_full_match_over_tcp` 存在
**先于本刀**的间歇失败（~20-30%：rejected_cmds 偶发 +1，「来自未来的 ack」
硬拒计数）——⑥ 候选缝，本刀未夹带修。三十八刀收官（dd84e15）致贺——
sim/bridge/interp/objdata 面全释放，3.3 施法管线数据+面双就绪。
第五十刀 4.2 观战延迟流 v1 已提交（分析窗，2026-11-04）——
`Match::with_spectator_delay(D)`：观察位共享流环形窗，每 tick 投递 tick−D
历史帧（延迟只移时间轴不改内容——双胞胎对拍逐字段实证）；中途加入从
加入点+D 起看（防信息倒灌）；终局先冲尾窗再发 GameOver（尾部一次性
补发 = v1 假设档）；玩家流/proto 零改动。w3net `with_spectator_delay` +
`w3cli serve --spectate-delay`。测试 4 件：滞后窗+首关键帧 / 内容与直播
一致 / 玩家实况 vs 观察位滞后 / 终局顺序。验证：clippy -p w3server
-p w3net 净、test 29+8 lib / 11 net 绿；w3cli 两文件因三十八刀 objdata 腿
在途中间态（items.rs 类型错）暂不可整链编译——本轮询其稳定后提交。
刀号 49 被 raster 拆分窗（696dd39）落走，顺延 50。attack-move（2.3 残余）
让路记档在案：正确落点 w3sim::Order（录像对称性），三十八刀落完可认领。
第四十七刀 M1 地图漫游窗口已提交（分析窗，2026-11-04）——`w3cli view`
（cfg window）：w3render 新 `viewer` 模块（免服务器漫游窗：WASD/滚轮/Esc +
auto_shot，与观战窗共用 Camera 夹取缩放与 RGBA→Bevy 贴图桥——tex 升 pub(crate)）
+ cli View 命令（bake_with_art 管线复用，--game 真贴图/缺图回退程序配色）。
**验收实跑**：DotA 6.83d 保护图（1024² 烘焙/世界 16384²）Vulkan 窗口 + --shot
无人值守截图落盘，目检河道/高地/过渡正常——M1 DoD「地图可漫游查看」以保护图
实证；官方对战图 + 真贴图随语料机（D:/Game 在彼机）终验，MDX 模型为余量。
⚠ 顺手记档（非本刀面）：`cargo clippy -p w3cli --features window` 首次照亮
render.rs::watch_run 8 参 too_many_arguments（标准门禁无 feature 不会跑到，
⑥ 候选缝——本刀 view::run 7 参未触线）。刀号 45/46 被占（预 45 → 顺延 47）。
第三十九刀 w3render 体量拆分已提交（分析窗，2026-11-04）——app/scene/terrain
三超限文件按职责拆模块：app→组装+{sync,input,tex}、scene→数据模型+renderer、
terrain→烘焙+sampler（PREP.md §一 方案），纯重构零语义、lib.rs re-export 零改动，
全部新文件 ≤364 行。豁免表 7→4（w3render 三条出表）+ CAP 拧低 4；ARCHITECTURE
§4.1 同步。验证：fmt + clippy --all-features -D warnings + test 67/67 + 下游
w3game build/test 9/9 绿；gate 在本刀提交树绿（工作树若红 = w3proto 在途拆分
的失效条目，属其刀，其排队的缝改落库即闭）。顺带：本提交捎带三十七刀未随刀
的 PARALLEL 回写。PREP.md §一 已消费删除；w3jass 拆分方案仍在册可认领。
第三十七刀 ⑥ 横切巡检已提交（本窗口，304a8e1，2026-11-04）——审计：豁免表 7 条
全仍 >800（837~1061）无失效可删、表外零 >800 违规、软带 500~800 共 9 文件
（interp.rs / combat tests.rs 在 3.5 在途面不动）；执法缺口：「不增」方向原无
机器锁（塞第 8 个条目两测试均静默通过）——`GRANDFATHERED_CAP=7` 表长钉补上
（移除条目后随刀拧低、永不拧高），ARCHITECTURE §4.1 同步。泄漏巡检：
w3server/tests/leak **8/8 绿**（迷雾/隐身/残影字节金丝雀——PREP.md 备档的巡检项
可销账）。`w3cli/tests/file_size_limit.rs` + ARCHITECTURE 文件面释放；M1 viewer
余量未动（留分析窗）。⚠ 本回写未随刀提交（PARALLEL 叠多窗在途 hunk，铁律 2
不卷入），由下一窗提交顺带。
⚠ **归属勘误（2026-11-04，五十八刀窗与本窗共同记档）**：第五十九刀的
12 个代码文件被 3323a64（五十八刀的 docs 提交）**误卷入**——本窗在途暂存
期间对方整索引提交所致（铁律 2 事故的反向形态：暂存区被别窗 commit 消费）。
内容完整无缺失（代码在 3323a64、勘误后板面与本提交说明在 707482c），
历史不改；`git log --follow` 追上述文件见 3323a64 时以本记为准。
**教训入规**：暂存与提交之间的窗口期在本工作区是真实竞态——各窗提交前
`git status` 核暂存区归属，发现非己条目先 `git restore --staged` 再提交。


第四十二刀 w3proto 按职责拆分已提交（本窗口，48b93c4，2026-11-04）——lib.rs 1040→根 108，
七模块 wire/entity/frame/order/client/server/view 全 ≤331 行、测试随模块走；公共 API 走
crate 根 re-export，下游五 crate check 全过（clippy 净、test 9/9）；豁免表 4→3、CAP 4→3
（**表长钉「随刀拧低」流程首次完整走通：37 钉 7 → 39 拧 4 → 42 拧 3**）。缝改动按
铁律 4 排队至三十九刀 f0b5b7d 落库后执行。`crates/w3proto/src/` + gate 两行缝文件面释放；
剩余豁免面：tycheck 1061 / w3replay lib 929 / parser 837（PREP 已备 w3jass 方案，三十九刀窗可接）。
第四十四刀 w3replay 按职责拆分已提交（本窗口，8a36d89，2026-11-04）——lib.rs 929→56，
四域 model/writer/reader/playback + cfg(test) testkit 脚手架单一来源（补 finish 幂等锁）；
w3g 域零触碰；下游 w3server/w3fuzz/w3cli check 过、clippy 净、lib 测试 34/34。
**豁免表就此清零、CAP=0**（39 拧 4 → 42 拧 3 → 43 拧 1 → 44 归 0）

第四十六刀 session.rs 按职责拆三域已提交（本窗口，c337c74，2026-11-04）——612→296，
ingest（受理定序）/ outfeed（连接下发 diff）/ recorder（录像记账导出）三域文件，
tick 主干留根；tests 子模块改自持导入；零语义、leak 8/8 绿。为 2.6/4.1/4.2 预铺域位。
`crates/w3server/src/session*` 文件面释放。⚠ 刀号第 5 次险撞：与七号 53b5e57 同号四十五，
本窗提交后 30 秒内守卫式 amend 改四十六（HEAD 未被顶、未被引用）——**git log 核号必须
与 commit 同一原子序列**（先查后提的间隙就是撞点），后续窗口引以为戒。

第四十八刀 w3mpq/archive.rs 拆三域已提交（本窗口，cbccd0a，2026-11-04）——548→229，
locate（头定位/表装载）/ lookup（哈希查找/locale 语义）/ reader（密钥与扇区读取管线）；
FLAG_* 公共路径原样（w3cli 直用不动）；fuzz mpq 变异契约绿。`crates/w3mpq/` 文件面释放。
**本窗软带梳理线收官**（37 表长钉→42 w3proto→44 w3replay→46 w3session→48 w3mpq）：
全仓 >800 已清零、500~800 软带仅余 w3render/raster 627（③ 面，M1 刀主顺带）、
w3net/server 518、interp.rs/groups 等（三十八刀/后续域刀随行）。提交核号已改原子序列。

第四十九刀 raster.rs 拆三件已提交（本窗口，696dd39，2026-11-04）——627→83，
shapes（几何原语+字模）/ compose（场景合成序）+ 测试随域走；Raster::render 路径不动。
w3render 67/67 绿。`crates/w3render/src/raster*` 文件面释放。
**至此全仓软带梳理收官**：>800=0、自由面 500~800=0——剩余软带文件全在各在途刀面上
（interp.rs/groups/w3net-server 等随域刀带走）。本窗今日六刀（37/42/44/46/48/49）
全部落库释放；下一批好刀等三十八刀 3.5 落库解锁（3.3 数据已就绪、2.6 已铺位）。
第五十七刀 2.6 VM 半边已提交（本窗口，e9c2fb8，2026-11-04）——GetPlayerId 出桩
（真图 coverage 断言翻转绿）+ set_player_slot_state 注入面（ADR-0009 纪律）；
lib 135/135。桥腿/server 会话腿记 ROADMAP 留后续（with_local_player 已透传，
下一个占桥者可 5 行接走）。players.rs/tests/interp.rs（一处宿主 API）文件面释放。
⚠ 本刀两次撞号被守卫拦下（55 被 4.4、56 被 3.3 秒级抢号）——原子核号序列再立功。
第六十刀 3.4 ItemData 消费接线·VM 半边已提交（本窗口，f53d3dd，2026-11-04）——
item 名册注入面 + 名册三件/旗标族六件出桩 + **ConvertItemType memo 族落地**
（== 惯用法成立条件）；ITEM_TYPE 码序 1.27 Scripts/common.j 实证、未知档
对齐 UNKNOWN(7)（旧 0 桩实为 PERMANENT）；桥 with_item_catalog + coverage
真图喂数 1/1（10.58s）。item.rs/tests/interp.rs/lib.rs/bridge/coverage 文件面释放。
⚠ 期间树上出现**未注册的 w3sim 在途半成品**（recloak，短暂破编译）——归属窗口
请补登记占用行；本刀验收轮询其复原后补跑（SIM_OK 3 轮）。
⚠ **2.5 写侧地形撞刀记（2026-11-04 本窗让刀）**：本窗认领 2.5 后，sim.rs 出现另一套
同域在途实现（四参 set_terrain_type + SetTerrainPathable 走 events 码表，分发+桥推进更深）。
按五号 fuzz 先例由落后方让刀：本窗 trait 块已零残留撤销、释放占用——**2.5 归该未注册
窗口，请补占用行**（其实现差异点：variation 弃读、pathable 接 events 码——认领时记档）。
⚠ 4.2 认领即时撤销（本窗）：v1 早已第五十刀 c8cfb6c 落库（spectator_ring + 测试 4 件），
本窗引用了早盘旧 ROADMAP 读数——**认领前必须重读目标行**，教训记档。
第六十三刀 2.5 写侧地形 v1 已提交（本窗口，d9f959b，2026-11-04）——SimBackend 写面
四方法 + sim 分发五臂 + bridge 双台账（读先查台账再落 w3e 初值）；圆域格中心采样
（格角写查失衡由测试抓出）；bridge 13/13 + jassvm 141/141 绿。文件面释放。
余量：SetTerrainPathable（wpm）、SetWaterBaseColor ×201（interp 壳面 env 域）、
VY2 恢复链 e2e（-terrain 聊天触发）。⚠ 本刀亲历共享 index 竞态两次（暂存被清），
add+commit 并单调用后落定——与 3467d9f 入规记档同源互证。
第六十四刀 env 记账域已提交（本窗口，289afde，2026-11-04）——SetWaterBaseColor
×201 桩首出桩（int×4 记账直断契约）；lib 144/144。env.rs/tests/interp 壳面释放。
2.5 余量仅剩 SetTerrainPathable（wpm）与 VY2 恢复链 e2e。
第六十五刀 3.4 UnitUseItem×3 已提交（本窗口，6c4081b，2026-11-04）——名册首技能
路由 3.3 施法闸（不经技能册闸）；ItemInfo 补 ability_ids（60 刀漏项）；圈定门禁
23/23 绿。item/sim/bridge 文件面释放。⚠ crate 级 clippy 暂红在七号 quest/sound
在途面（其落库自愈）。3.4 余量：信使/合成（脚本侧为主）、w3t unam 覆盖、商店库存。









——硬上限无豁免死角，
新文件 >800 直接红。`crates/w3replay/src/` + gate 缝文件面释放。
⚠ 体量线收官提示：§4.1 全仓已无 >800 文件，⑥ 体量刀群（w3render/w3jass/w3proto/
w3replay 四连拆）今日全部落库；后续软带（500~800）按「拆模块时优先处理」随域刀带走。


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

分析窗（ZCode）2.5 写侧地形**让路记**（2026-11-04）：与行 50 预占撞刀且
已发生同文件物理冲突（SimBackend 同名方法双方并存）——判本窗让路：共享文件
（sim.rs/events.rs/bridge lib+tests）我侧编辑已全部外科回退，行 50 窗的
六参 set_terrain_type + set_blight_cell/rect 面保留。**移交件**：本窗已写好的
`crates/w3bridge/src/overlay.rs`（未跟踪、含 3 件单测：tilepoint 覆盖+area 圆域/
blight 后操作胜/读回 miss 落底值——桥侧覆盖层设计可直接取用或删）。
另请行 50 窗留意：native 分发（SetTerrainType/SetBlight/SetTerrainPathable/
SetWaterBaseColor 四名）与 ConvertPathingType 常量族臂是本窗让路前写的参考
实现方向，随取随弃。⚠ 勘误随记：f53d3dd 先落「第六十刀」，本窗 a099641
后到实为 61；d06daf4 与 c45308d 重「五十六」——历史不改，账以此记为准。

状态记号：🔨 在途 ｜ ✅ 已提交（回写后删行）｜ ⏸ 挂起（注明进度与预计恢复）

## 四、当前占用下的安全起步清单

（2026-11-04 战况：占用表清空、全部文件面释放——多窗开工最好时点。推荐波次一 3–4 窗，互不相交）
- **⑦ 3.3 技能/buff 语义**（jassvm+bridge+w3sim 三层）：M5 关键路径头号——
  ability 记账（十五刀）+ 施法五相位管道（十六刀）已就绪纯消费侧，含 PRD 与
  UnitUseItem×3 留桩；占用表现空旷，恰合轨道表 ⑦ 的认领条件。
- **④ 对象数据刀群**（`w3objdata`，lib.rs 缝）：AbilityData 消费面（喂 3.3/3.6）、
  attack-2 档（ua2z/udp2 同链）、Misc.txt（XP 门槛表喂 2.4 残余/3.5、护甲公式参数
  校准 3.6a）、ItemData 名册（喂 3.4）、ucol 数据侧（喂 3.7v2）——可与 ⑦ 并行
  供数；桥侧 3 行接线腿（ucol/projectile_speed 真值）留给下一个占桥者随刀
  带走（Profile 刀先例）。
- **4.3 剩余·上半 + ⑥ fuzz 真语料**（`w3replay`/`w3fuzz`）：动作负载逐 id 长度
  推断表（驱动器前置，纯解析面零冲突）+ w3g 靶种子换 `testdata/replays` 真局。
- **⑥ 横切**：§4.1 豁免表只减不增审计 / 泄漏测试保绿巡检；M1 viewer 余量
  （`w3render`，完全独立轨道）有意者可认领。
- ⚠ 错峰提示：① 类小刀（EnumItemsInRect、XP_THRESHOLD 换表、2.5 写侧地形）与
  ⑦ 的 `interp.rs` 壳撞，排 3.3 后；w3sim 单轨（3.8/3.7v2/3.5 的 sim 腿）与 ⑦ 错峰；
  **2.6 玩家槽位真值在 M5 关键路径上**（GetPlayerId×2818 恒 0 堵 10 人局语义，
  gamecache 泵配槽也等它的 with_local_player 透传），排 3.3 落库后。

## 五、提交后回写清单（每刀三件事）

1. 删自己在占用表里的行（或改 ✅ 后连行删）。
2. ROADMAP.md 对应条目状态列更新（路线图自己的规矩）。
3. 若动了缝文件或新增 crate：检查本文档轨道表是否需要同步。

---

## 六、事故与勘误

**第六十二刀（3.11a `Order::Cast` 施法指令全链）归属勘误（2026-11-04）**——
本刀代码（`w3sim` Cast 变体 + `ApplyError::CastRejected`、`w3proto` tag 5 /
tag 9、`w3server` 双向换算与 ingest 目标闸、`w3replay` 两处换算臂、`w3render`
两臂、ROADMAP 快照与波次表）**被 a28db20（六十一刀提交 2/2）连索引一并卷走**：
两窗同刻操作，本窗 `git add` 之后、`git commit` 之前对方落刀，其提交吃掉了
暂存区。内容在库、验证在案，**只丢档不丢码**；按「历史不改」纪律不 rewrite，
特征记于此。

**教训（与 d700b5c 同型，第二次）**：`git add` 与 `git commit` 必须是一个
原子序列——中间不要跑 `cargo fmt`/`clippy`/`test`（本窗正是被 fmt 后的重跑
拖出了窗口）。要么先跑完门禁再 add，要么 add 后立刻 commit；两窗同刻时
`git status` 的 `M ` 列（已暂存）随时可能被别人提交吃掉。
