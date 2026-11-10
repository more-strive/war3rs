# war3rs 架构设计（v0.2 基线，里程碑状态回写至 2026-11-05）

> **2026-11-10 用户定案：完整客户端分阶段重写，编辑器后置，服务端后置。**
> 当前目标、顺序与验收见 [CLIENT_REWRITE.md](docs/CLIENT_REWRITE.md) 和
> [ADR-0020](docs/adr/0020-client-first-rewrite.md)。先以 REA 复核原版客户端的
> 资源/材质/渲染契约，解决贴图与实时性能，再补齐完整客户端流程。
> 下文服务器优先、DotA 唯一首验、战役/melee 非首期及 M0–M7 是历史架构基线；
> 范围与优先级冲突以 ADR-0020 为准。确定性、体量、资产边界、公共 API 与
> 客户端构建图隔离继续有效；本地宿主组合入口另立 ADR，禁止直接加 client→sim 依赖。

> 目标：用 Rust 重构 Warcraft III，**服务端权威（server-authoritative）**，
> 根治开图（maphack）等作弊；**首要验收 = War3 版 DotA（DotA1）完整可玩**；客户端表现层基于 **Bevy**。
> 核心动机：原版 P2P 锁步架构把全量战场数据下发到每个客户端，开图挂读本地内存即可，
> 平台级反作弊只能检测封号、做不到"不给数据"。本项目从架构上让隐藏信息**根本不离开服务器**。

---

## 0. 结论摘要

**北极星：可开黑、无开图的 DotA1。**"完全兼容"由此收敛为"跑通一张图"（建议 6.83d）——native 调用集可枚举、海量录像可做黄金测试、机制文档几十年积累；原版 melee 系统（建造/科技/采集/对战 AI）整体移出首期。其余目标围绕它排序。

1. **服务端权威 + 信息隐藏是本项目的第一性原则**：模拟只跑在服务器，客户端只收到"按战争迷雾规则该它看到的状态"。开图、资源挂、Tiehack/Drophack 在此架构下**结构性失效**，不依赖检测。
2. **客户端永远不做模拟**：客户端只渲染服务器快照 + 插值。哪怕为了"减少延迟"引入本地预测，也会把隐藏状态带回客户端、开图复活——**此路永不开**（自有单位的表观预测除外，见 §5.6）。
3. **兼容是分层目标**（L0–L5），每层独立有价值；JASS 生态（~900 native + bug-parity）是最大长尾。
4. **确定性规范降级为服务器内部纪律**（录像 = 命令流、断线重连 = 快照恢复、双实例校验），不再承担跨端一致性；但纪律本身保留并机器强制。

---

## 1. 目标与非目标

### 目标
- 服务端跑模拟（含地图 JASS 脚本），多客户端接入，LAN/自建服务器均可
- 载入原版客户端资产（用户自备安装），解析并渲染现有 .w3x/.w3m 地图
- 作弊模型：客户端被完全攻破（改包、读内存、改渲染）也**拿不到**未授权信息；服务器是唯一信任边界
- 录像（命令流 + 校验点）、观战（延迟流）、断线重连（快照）
- **首要验收：DotA（建议 6.83d）10 人 + 观察位完整一局可玩**——选人、对线、补刀/反补、装备合成、团战、胜负判定，命令到生效延迟 ≤150ms
- 其他自定义地图生态为可选延伸（引擎保持通用，但不为其加范围）

### 非目标（初期明确不做）
- 与原版客户端**联网互通**（w3gs 协议位级兼容，L5 之后）
- 战役系统、存档兼容
- 原版 melee 对战系统（建造树/科技/资源采集/种族 AI）——DotA 不依赖（经济与出兵全由地图脚本驱动），推后为可选
- 分发任何暴雪资产——只发布代码，资产从用户本机安装读取
- 重制版（1.32+）HD 资产（先做 SD 经典资产）
- 客户端反篡改/EAC 类方案——**不需要**：客户端无秘密可保护，这是本架构的工程红利

### 版本与地图基准（ADR 待定）
- 地图：**DotA 6.83d**（社区最稳定、录像语料最多的版本；若偏好 6.88w 等后续版切换成本低——数值全在地图自带 object data 里）
- 引擎版本：对齐录像语料的 **1.26/1.27**（6.83d 主流录像所在），native 集按需启用；引擎行为差异用 `game-version` 开关门控
- 平衡数值不硬编码：从用户安装 MPQ 的 SLK/txt + 地图自带修改表读取
- 地图保护（optimizer 删 WE 数据）不影响运行时：运行时只依赖 war3map.j 与运行时段

---

## 2. 原版 War3 架构速览与开图成因

社区逆向已确认的关键事实：

| 领域 | 事实 |
|---|---|
| 网络模型 | 全对等 P2P **确定性锁步**：只广播命令，**每端各自模拟全场** |
| 开图成因 | 每个客户端内存里有全部单位/资源/视野数据，外挂读内存改渲染即"开图"；架构性无解，补丁只能检测 |
| 回合/步长 | 命令按回合打包（~250ms 量级，受延迟档位影响）；固定步长模拟（正常速度约 20Hz，精确数值实现时实测） |
| 脚本 | `war3map.j`（JASS 源码）随地图分发，载入时编译；`common.j`/`Blizzard.j` 随游戏；1.31+ 可选 Lua |
| 同步/本地 native 之分 | JASS native 天然分"同步"（影响游戏状态）与"本地"（UI/音效/GetLocalPlayer 分支）两类——**社区文档中的 desync 规则就是现成的分类表**，直接映射到"服务器执行 / 转发客户端" |
| 对象系统 | 万物皆 handle，id 有分配回收语义，老图依赖 id 顺序 |
| 对象数据 | 游戏内 SLK 基础数据 + 地图内修改表（w3u/w3t/w3b/w3d/w3a/w3h/w3q）叠加 |
| 地形 | tile = 128 世界单位；寻路 cell = 32（4×4/tile）；`war3map.wpm` 路径图 + 动态阻挡 |
| 资源 | 经典客户端 MPQ（stormlib 格式）；重制版 CASC |
| 模型/纹理/UI | MDX 模型；BLP 纹理（JPEG/DXT/调色板）；UI 为 `.fdf` 帧定义 |
| 战斗 | 攻击/护甲类型减伤表、攻击点/收回、弹道、buff 叠加——全数据驱动 |

**关键洞察**：渲染不需要位级一致（可以更好看）；**信息分发**必须位级受控（这是本项目的命门）。

### 2.1 DotA 专项分析

**范围收敛红利（相对"全地图兼容"）**：
- **native 集可枚举**：跑 6.83d 记录实际调用集（预计 300–500 个），长尾从 ~900 降为一张图的确定性清单；覆盖率报告直接以 DotA 为基准
- **录像金矿**：海量 6.83d 对局录像（w3g）= 现成命令流语料；胜负/击杀/补刀统计可与录像元数据交叉验证
- **机制文档完备**：DotA mechanics 社区研究几十年（护甲/PRD/攻击档/弹道/魔免/伤害类型），parity 有据可查
- **melee 系统整体出范围**：DotA 无建造/科技/采集/训练；引擎首期只需"单位/战斗/技能/物品/弹道/迷雾/寻路"核心件
- 无需 Lua（6.83d 为 JASS）、暂无需 fdf 自定义 UI（DotA 用默认 UI + multiboard）

**DotA 手感所在的引擎件（必须 tick 级正确，玩家有肌肉记忆）**：
- **补刀体验**：攻击档 BAT/攻击点/攻击收回/弹道速度的 tick 级精度——last-hit/deny 全靠它
- **PRD 伪随机**：暴击/重击/闪避的伪随机分布（社区公式完备，DotA2 都沿用其数值）
- **寻路与挤兑**：兵线在塔后隘口的大批量单位挤压让位（卡兵/拉野依赖碰撞怪癖）——寻路 parity 在 DotA 里是玩法本身
- **真视/隐身**：哨岗守卫/显影之尘/真视宝石的可见性语义——迷雾过滤的核心用例，也是开图挂最想偷的信息
- **幻象/变身/魔免/伤害类型**（物理/魔法/纯粹/HP 移除）：脚本大量依赖引擎伤害 API 的确切语义
- **确定性 RNG**：神符刷新、野怪营地、暴击——全在服务器种子流上，录像可复现
- 信使/魔瓶充能/合成/冷却：脚本驱动，依赖基础 native 的正确语义

**服务器权威在 DotA 场景的额外红利**：
- 反开图价值最大化（gank 走位/神符/Roshan/隐身英雄全是高价值信息）
- **秒级断线重连**（快照恢复）——原版掉线挂机/丢装是平台时代最大痛点
- 观战/裁判位天然支持（延迟流），录像服务器自动落盘
- 算力极小：10 英雄 + 三路兵线 + 野怪 + 信使 ≈ 峰值百余单位，单核 20Hz 绰绰有余

---

## 3. 总体架构

```
┌──────────────────────────────────────────────────────────────┐
│ w3client（Bevy 应用，每玩家一份）                                │
│   渲染(wgpu)/插值/bevy_ui/fdf-UI(后期)/音频/输入                 │
│   自有单位表观预测(纯显示层)        ↓ PlayerCommand(经校验后入队)  │
└────────────────↑ 只收：按迷雾过滤后的增量快照 + 事件    ──────────┘
┌────────────────┴─────────────────────────────────────────────┐
│ w3proto  线格式：命令/快照/增量/事件/量化编码（客户端与服务器共享）  │
├──────────────────────────────────────────────────────────────┤
│ w3net    传输：TCP 长度前缀 / 槽位分配 / 有界下发（已实现 ✅）      │
├──────────────────────────────────────────────────────────────┤
│ w3server（无头，唯一信任边界）                                   │
│   ├─ 会话/回合调度/断线重连/观战延迟流                            │
│   ├─ ★可见性过滤：每玩家迷雾网格 → 兴趣管理 → 增量打包            │
│   ├─ 命令校验（防伪造：CanPlayerDo 检查后入模拟）                 │
│   ├─ 快照/恢复、录像记录（命令流 + 校验点）                       │
│   └─ w3sim（确定性模拟核心，单线程、固定步长）                     │
│       ├─ tick 循环/单位/寻路(32cell)/战斗/技能/buff/物品/英雄      │
│       ├─ timers/triggers/事件总线（顺序=原版语义）                │
│       ├─ handle 表（id 语义可插拔，调 parity）                    │
│       └─ 迷雾可见性网格（共享视野/隐身/真视——模拟状态的一部分）     │
│   w3jassvm（地图 JASS 宿主：同步 native 直接执行；                │
│             本地 native → 按 GetLocalPlayer 语义路由到对应客户端） │
├──────────────────────────────────────────────────────────────┤
│ w3objdata  对象数据合并（SLK + 修改表 → 运行时定义，三目录已落地：  │
│            unit/ability/item catalog——数值给服务器，模型/图标给客户端）│
├──────────────────────────────────────────────────────────────┤
│ w3map     整图装载：全部段 → 一个 Map + 装载清单/坐标助手（已实现 ✅）│
│ w3formats 地图格式族（w3x/w3e/doo/Units.doo/wpm/w3i/wts/…）+ SLK │
│ w3mpq     MPQ v1 读取（纯 Rust，ADR-0001，已实现 ✅）              │
│ w3assets  BLP/MDX/音频解码 → 通用数据（仅客户端需要）              │
└──────────────────────────────────────────────────────────────┘
   辅助：w3cli（无头工具/录像回放/native 覆盖率/泄漏测试）、fuzz、CI
```

### 核心原则

1. **服务器是唯一模拟者**。客户端 = 输入采集 + 快照渲染。同一条模拟代码（w3sim）在服务器上跑，录像回放、双实例哈希校验复用同一 crate。
2. **信息最小下发**：发给某玩家的数据 = 该玩家可见性规则允许的数据。这是安全不变量，用"流量泄漏测试"在 CI 里固化（§6）。
3. **命令经过校验**：服务器解析玩家命令（移动/攻击/施法/编队…），按"该玩家是否控制该单位、当前是否可下此令"校验后入模拟。伪造/重放命令在边界被拒。
4. **确定性保留为服务器纪律**：模拟单线程、固定步长、浮点白名单（§5.5）——支撑录像、快照恢复、回归测试；不承担跨端一致。
5. **依赖方向单向向下**：w3sim 不依赖 Bevy 渲染/网络；客户端不链接 w3sim（物理隔离，防止"顺手"在客户端跑模拟）。

---

## 4. Workspace 布局

```
war3rs/
├─ Cargo.toml            # workspace，Bevy 版本全局锁定
├─ crates/
│  ├─ w3mpq/             # MPQ：纯 Rust v1 读取器（ADR-0001）
│  ├─ w3formats/         # 地图二进制格式族 + SLK + wts + 修改表结构
│  ├─ w3map/             # 整图装载：17 段聚合 → Map（装载清单 + 坐标助手）
│  ├─ w3assets/          # BLP/MDX/音频解码（仅客户端链接）
│  ├─ w3objdata/         # 对象数据系统：解析、合并
│  ├─ w3jass/            # JASS 编译前端（已实现 ✅ 词法/语法/AST/类型检查，零依赖；
│  │                     #   验收 = 官方 Scripts 语料零诊断 + 统计锁定，语义参考 pjass）
│  ├─ w3jassvm/          # JASS 虚拟机（已实现 ✅ AST 解释器——ADR-0008 转正：确定性 +
│  │                     #   燃料预算；native 注册表从 common.j 签名生成，零值桩→真实现渐进；
│  │                     #   字节码是触发式重启项（ADR-0008），接口不变）
│  ├─ w3bridge/          # VM↔模拟桥（✅ v0）：SimBackend 注入——CreateUnit[AtLoc]
│  │                     #   落 w3sim 世界、ScriptedGame 时间泵 + chat 注入（模式
│  │                     #   选择入口）+ 地形读三件套；VM 不依赖 w3sim
│  ├─ w3sim/             # ★ 模拟核心 + 迷雾可见性网格
│  ├─ w3proto/           # 线格式：命令/快照/事件/量化（两端共享，无 I/O）
│  ├─ w3server/          # 会话、调度、可见性过滤、命令校验、录像、重连
│  ├─ w3replay/          # 录像格式（W3RP v1）：命令流 + 哈希检查点，回放判定"是否精确复现"
│  │                     #   + 原版 w3g 读取（种子/时间线包络/逐 id 动作表——4.3 回归线前置）
│  ├─ w3net/             # 传输：长度前缀 TCP、槽位分配、有界下发（I/O 与模拟分离）
│  │                     #   服务端代码在 `server` 特性后：客户端用 default-features=false
│  │                     #   构建时，依赖树里根本没有 w3server/w3sim（反开图的构建期约束）
│  ├─ w3render/          # 渲染层 + 客户端输入（已实现 ✅）：ClientView → 画面
│  │                     #   camera/terrain/scene/raster/input 五层**不依赖 bevy**，
│  │                     #   可在无 GPU 的 CI 里断言像素与点选；app 在 window 特性后上屏
│  ├─ w3game/            # 客户端壳（已实现 ✅ v1）：网络桥 + 无头 bot + 窗口组装
│  │                     #   （UI、音频、表观预测的组合层后续在此生长；输入在 w3render）
│  ├─ w3fuzz/            # 解析器 no-panic 契约的库内 fuzz 手柄（第三十二刀 ✅，稳定工具链）
│  └─ w3cli/             # 无头工具（dump/回放/出帧/泄漏审计）
├─ testdata/             # 黄金语料
└─ docs/adr/             # 架构决策记录
```

**注意**：客户端 crate 集里**没有** w3sim/w3jassvm 依赖——不是约定而是构建图上的物理隔离。
`w3render` 亦然：它只吃 `w3proto::ClientView`，连"偷查一下真实世界"的代码路径都不存在，
CI 用 `cargo tree -p w3render` 把这条钉死。

**渲染层为什么拆成五层**：`camera`/`terrain`/`scene`/`raster`/`input` 都不碰 GPU，所以
"英雄在不在视野内、血条比例对不对、阵亡后还画不画、点重叠单位会选中谁、点地图边缘会不会
发出越界命令"这些是**单元测试**而不是人眼验收；`app` 消费的也是同一个 `Scene`，
窗口与 headless 出的图逐像素同源。

**输入层只翻译意图，不做权限**：`input` 把"点在哪"变成 `Order`，能不能执行由
`w3server::submit_seq` 判（所有权/序号/配额）与 `w3sim::apply` 判（存在/存活/越界）。
它唯一的本地拦截是"不把注定被拒的点击发出去"（点自己、观战没有英雄、点到地图外）——
那不是网络问题，不该绕一圈才告诉玩家。

**命令回执（`ServerMsg::Rejected`）**：上行命令是单向流，客户端无法从快照推断"这条是被拒了
还是还没生效"。缺了它，输入侧的所有失败在玩家眼里都长成同一个样子——点了没反应。
回执只带原因码（越权/序号过期/配额/越界/已阵亡/无此单位/不在对局），不回显单位 id；
它走 `try_send` 可丢路径，丢了只影响一行提示，不影响状态机。

### 4.1 文件体量规则

**软目标 ≤500 行，硬上限 800 行**（`wc -l` 口径，含注释与内嵌测试）。超限的修法是
**按职责拆模块**——一个命令域/一个关注点一个文件——不是按行数机械切割；测试随模块走
（`foo.rs` + `foo/tests.rs`，子测试再分 `foo/tests/bar.rs`；后代模块能访问父模块私有字段，
"故意篡改状态"类测试因此不用降级成全公开）。crate 根 `lib.rs`/`main.rs` 只做模块声明、
门面 re-export 与分发，不装实现。

存量超标豁免表（见 `w3cli/tests/file_size_limit.rs` 的 `GRANDFATHERED`）**已清零**（第四十四刀 w3replay 拆分后最后一条出册）——
**只减不增**：新文件一律不进表；表内文件拆分或瘦身后条目即删，留着失效条目测试同样报错。
机器执法点就是这条测试——「不增」靠表长钉（`GRANDFATHERED_CAP`，塞新条目即失败；
移除条目后随刀拧低，永不拧高），「只减」靠失效条目检查；CI 未启用期间它就是守门员。

**为什么盯行数**：M5 之前每个 crate 还会长（技能、物品、匹配、观战都要落文件）。
等 2000+ 行再拆，测试与私有状态的搬迁会吞掉整周；500 行内动手，每次拆分是半小时的事。
行数不是质量指标，但它是"模块边界是否还清晰"最便宜的代理指标。

---

## 5. 关键子系统设计

### 5.1 资产层（w3mpq / w3assets）——仅客户端

- **MPQ**：纯 Rust 读取器（ADR-0001，已实现）：表解密/哈希查找/扇区/zlib，暴露 `VirtualFileSystem` trait（`open(path) -> Vec<u8>`）；地图 w3x 也是 MPQ，同一 trait。StormLib 留作 V2+/CASC 的未来选项。
- **BLP**（已实现于 w3formats `blp`，真档测试守着）：JPEG 变体按 TFT 实测结构解码——
  共享表区（SOI/APP0/DQT/DHT，截至首个 SOF 标记，其后是清零的 SOF 占位）++ 每 mip
  自带的帧头与熵流，拼回完整 JPEG；调色板变体含逐像素 alpha。DXT 变体留待 w3assets
  届时直接作 wgpu BC 压缩纹理上传不解 CPU。
- **MDX**：chunk 树（v800–1100+）：骨骼/序列/附着点/粒子/飘带/事件对象。参考 mdx-m3-viewer（已证明完整渲染可行）。粒子视觉在客户端，但**触发时机**（事件对象帧、附着生命周期）以服务器事件流为准。
- **音频**：kira（3D 听者、多通道）。声音本身要过可见性规则——原版迷雾内战斗有可听音效，按原版语义决定哪些音频事件下发。
- **服务器资产面极小**：不需要 BLP/MDX，只要 w3formats + objdata 数值 + 路径图。无头二进制轻，部署容易。

### 5.2 地图格式与对象数据（w3formats / w3objdata）

- 地图段：`w3e`(地形) `doo`(装饰) `Units.doo`(摆单位) `wpm`(路径) `w3i`(信息) `w3r`(区域) `wts`(字符串) 修改表族 + `war3map.j`。GUI 触发段（wtg/wct）运行时不需要。
- 每格式强类型解析 + serde 黄金快照（真实地图语料 round-trip/dump 对比）。
- **对象数据合并**：游戏 SLK 基础 + 地图修改表（含 unknown/var 级字段）→ 运行时定义。数值与继承链按原版语义解析，结果分流：模拟数值 → 服务器；模型/图标/声音路径 → 客户端。
  消费面三目录已落地：`unit_catalog`（基础数值/分类位/攻击双档/碰撞尺寸）、
  `ability_catalog`（逐级 4 槽：冷却/耗魔/**Dur 与 HeroDur 双轨时长**/范围/施法距离/
  targs 目标词表 27 token 位集/buff 表——levels 门控取值器）、`item_catalog`
  （等级/class 7 值域/价格/充能/携带技能表 + ItemStrings.txt 名字层——本地化语言
  随安装如实透传）。字段 4CC → 元数据 → 底表列的解析链同构三目录（探针定案：
  ability 侧 aran=Rng/atar=targs，item 侧 29 个 i\*\*\* 全走正规链）。

### 5.3 JASS 工具链与虚拟机（w3jass / w3jassvm）——最大长尾，且新增"路由"维度

- **语言事实**：无结构体、编译期禁递归（ExecuteFunc 逃逸）、int→real 单向隐式、万物 handle、字符串值语义。vJASS 是预处理产物，地图内即普通 JASS。
- **编译前端**：词法→语法→类型检查（对齐 pjass）→ 自有栈式字节码（初期可解释 AST，接口先留）。
  **词法+语法已落地**（w3jass，零依赖）：pjass 优先级表（or < and < 比较 < 加减 < 乘除 < 一元）、
  `$FF`/`0x` 十六进制、四字符码、`4.` 实数、`null`、代码引用、`debug` 前缀、裸 `return`；
  官方语料（war3.mpq 的 common.j/Blizzard.j/common.ai/demo.ai）零诊断全过，
  统计锁定：common.j = 71 类型 / **791 native** / 279 全局（grep 独立复核，含 141 条
  双空格对齐声明的坑）；`w3cli jass` 是脚本的即时检查入口。
  **类型检查已落地**（`w3jass::check`，语义逐条取自 pjass 源码 misc.c/grammar.y）：
  6 原语 + `type X extends Y` 子树、int→real 单向隐转、handle 继承链上行、
  null 通吃（boolean 除外）、运算符类型推导、编译期禁递归（声明先于使用 ⇒ 唯一环是
  自调用）、缺 return 流分析（顺序 OR / 分支 AND / 空 else 算跌穿）。**一处与 pjass
  有意分歧**：返回表达式不做类型检查——war3 编译器从不查（return bug 时代的血统，
  1.24+ 改为运行时零化而非拒绝），铁证 = 随游戏发行的 Blizzard.j:5042（real→int）、
  :5231（widget→destructable 下转）pjass 都拒而游戏照装；检查器的使命是预测 **war3
  接受什么**，pjass 在它描述语言的范围内是参考、在它比游戏严格处不是。验收 =
  [common.j+Blizzard.j] 与 [common.j+common.ai] 两个编译单元（引擎装载顺序）零语义
  诊断；demo.ai 是另一年代的演示（调 1.26 prelude 没有的 native、SetProduce 少给
  参数），语法层照收、类型层如实报错——不进类型检查语料。`--game` 给出时 CLI
  自动拼前奏做整体检查。
- **AST 解释器已落地**（w3jassvm crate；AST 已按 ADR-0008 转正，字节码为触发式重启项、接口不变）：装载 →
  全局初始化 → 按名调入口。两条写进 crate 文档的纪律——**确定性**（handle
  顺序分配、无哈希迭代参与执行；同脚本同结果，锁步录像的前提）与**有界性**
  （燃料预算 5000 万，对抗脚本死循环只得 `OutOfFuel`，挂不死服务器——这是
  服务器跑不可信脚本的安全属性，不是性能选项）。运行时语义对齐 1.26：int
  32 位回绕、int 除零/数组越界（0..=8191）运行时错误、**错型返回零化**
  （return bug 修复语义，与类型检查层"返回不查"的决定配套：int→real 真转、
  其余错型给签名零值）、and/or 短路、`debug` 语句不执行。native 注册表从
  common.j/common.ai 声明签名自动生成（未实现者按返回类型零值桩），真实现
  渐进：纯转换（R2S 固定 3 位小数、S2I 的 atoi 前缀）、creator 型、Player
  稳定柄（0x10000001 起）。**验收 = 官方语料装载执行**：[common.j+Blizzard.j]
  580 全局 + `InitBlizzardGlobals` + `InitBlizzard` 零错误且双跑快照逐值相同；
  [common.j+common.ai] 636 全局零错误。`w3cli jass --game <目录> --run <函数>`
  即时执行（打印原生调用 top 榜）。
- **★ 同步/本地 native 路由**（服务端权威下的核心新设计）：
  - **同步类**（创建单位、伤害、移动指令、计时器、触发注册…）：服务器执行，产出状态；
  - **本地类**（UI/FrameAPI、本地音效、显示文本给单玩家、GetLocalPlayer 分支）：**转为客户端定向事件**下发。社区逆向的 desync 规则文档就是这张分类表，直接照抄语义；
  - 灰区（如 CreateSpecialEffect 本地变体）：按原版行为逐条定案并记入 ADR。
- **VM 要点**：handle 表 id 分配/回收做成可插拔策略（老图依赖 id 顺序）；触发器注册/触发/计时器到期顺序按原版固化；**地图脚本也在服务器跑，天然拿不到不该有的信息**——脚本作弊面同时消失。
- **AI**：对战 AI = JASS 方言（common.ai）+ 每 tick 指令预算，VM 多实例。
- **Lua 地图**（1.31+）：远期，mlua + 同一 native 注册表换绑定。

### 5.4 模拟核心（w3sim）+ 迷雾（服务器内）

- bevy_ecs（锁版本、单线程执行器、系统固定顺序）；实体分配顺序确定；禁遍历 HashMap。
  **M3 v0 用 plain Vec（id 升序，遍历顺序即规范）先行落地**，bevy_ecs 迁移在模拟语义稳定后（存储是实现细节，纪律不变）。
- **tick 流水**：`命令应用 → timers → triggers → AI 预算 → 单位指令 → 移动/寻路 → 弹道 → 战斗 → 光环/buff → 迷雾更新 → 清理 → 哈希(可选)`。顺序即规范。v0 子集已实现：`timers(冷却) → AI(小兵索敌，决策/执行两拍) → 移动(直线+可走检查) → 战斗(同 tick 伤害同时结算) → 出兵 → 清理 → 胜负`。
- **迷雾是模拟状态**：每玩家（含共享视野、隐身/真视、地图脚本改视野）维护可见性网格；原版语义里"迷雾内建筑留最后所见残影"也由服务器记录并作为过期快照下发——客户端连"那里曾有建筑"的记忆都以服务器为准。v1.2 已落地（w3server 视图层 per-team "最后所见"台账：实见刷新、雾中建筑冻结、单位隐藏即除、雾中阵亡的残影留到原址再照亮）。v1.3 隐身/真视已落地（敌方隐身单位只认真视圈 `Def.true_sight`，v0 载体 = 每队 3 号英雄"影袭者"永隐 + 古树 700 真视；攻击目标闸：隐身/雾外/残影/不存在同码拒 `UnseenTarget`——分码即给改包客户端递 id 探测器）。v1.2 时代"模拟核心与录像格式不动"在 v1.3 被打破：世界哈希纳入隐身位，旧录像检查点不再可比（命令流格式未动）。
- 寻路：32 cell 网格 A* + 碰撞半径 + 转向/挤压；飞行单位无视地面网格。怪癖用行为测试固化。
- 战斗：减伤表/攻击点/弹道/暴击闪避掷骰顺序/buff 叠加，规则代码化、数值来自 objdata。
- **对象数值接线 v1 已落地**（ADR-0006）：`GameData::unit_catalog` 经元数据读取
  13 项基础数值并叠加 w3u，`ScriptedGame::with_unit_data` 给 CreateUnit/AtLoc
  注入出生生命/魔法与世界单位定义。移动、显式攻击间隔/范围/基础伤害、下发
  max_hp 和视野消费对象值，定义全字段参与哈希；护甲、夜视、伤害上限先保留。
  命令族、VM↔世界持续状态同步、护甲减免、攻击点/弹道、英雄属性仍是后续语义。

### 5.5 确定性规范（服务器内部纪律，机器强制）

| 项 | 规定 | 强制方式 |
|---|---|---|
| 浮点 | f32/f64 `+ - * / sqrt neg abs`（IEEE 精确）允许 | 无（默认放行） |
| 超越函数 | 禁 std sin/cos/pow/exp/log 等 | **已机器强制**：`clippy.toml` 的 `disallowed-methods` + workspace `[lints.clippy] disallowed_methods = "deny"`，CI 跑 `clippy -D warnings` |
| 随机 | 唯一种子流**原版 1.26 parity 已落地**（`interp/rng.rs`，ADR-0007 定案 + 2.2b port：四字节计数器 + 256B 常数表 + 乘法移位，纯整数位运算；周期 8,974,009 继承；real 侧 IEEE 近似档，soft-float bit-exact 4.3 前按需）；禁 `rand` | 代码 + 测试（**真机金标准回归锁** seed 12345→189832/638801/925099 + 双实例逐位相同/种子复现，rng/tests.rs + corpus 探针） |
| 容器 | BTreeMap/IndexMap；禁遍历哈希表 | 约定（review 关注点） |
| 时间 | 世界按整数 tick 推进；VM 时钟/到期时间/周期/暂停/延迟伤害统一整数微秒，real 秒只在接口边界转换（就近舍入）；禁墙钟 | `sched/time.rs` + 两小时 20Hz 周期回归、桥接出兵精确第 20/40 泵；决策见 ADR-0005（`w3cli` 的墙钟只进报告） |
| 线程 | 模拟单线程；网络 I/O（tokio）与模拟线程分离，消息队列交接 | 代码结构（`w3net::sim_loop` 只收 channel） |
| 用途 | 录像=命令流；重连=快照恢复；回归=逐 tick 哈希；双实例互校可选 | 逐 tick 哈希已在测试里断言 |
| 客户端隔离 | 客户端构建不得链接 `w3sim`/`w3server` | **已机器强制**：CI 的 `client-isolation` 作业断言 `cargo tree --no-default-features` 里没有模拟核心 |

### 5.6 网络：客户端—服务器协议（w3proto / w3server / w3net）

- **传输**（已实现 v1，w3net）：TCP + 长度前缀帧（`[u32 LE 长度][负载]`，单帧上限 64 KiB）；
  WebSocket 只是换一层 framing，QUIC（quinn）留给延迟敏感阶段。线格式与传输**已解耦**：
  换传输不动 `w3proto`/`w3server`。
  - **槽位由服务器分配**：`ClientMsg` 里没有玩家字段，客户端无法自称是别人；
  - **模拟与 I/O 分离**：一个固定 20Hz 模拟任务 + 每连接读写任务，之间只有有界 channel；
  - **背压**：每连接下行队列有界（`try_send`），满了丢帧而不反压模拟线程；丢帧即失同步 →
    模拟端下一帧改发**全量关键帧**自愈（`Match::mark_needs_keyframe`）；
  - **命令定序在对局层强制**（`Match::submit_seq`）：命令先进队列，等到 tick 边界才按
    `(player, seq)` 升序应用——**提交顺序与到达顺序都不影响结果**，双实例不会分叉。
    `seq` 由服务器按连接自增，同玩家不递增（重复/重放/倒退）整批拒（`Reject::StaleSeq`），
    重连时随 `reset_outbox` 归零；`ack_tick` 来自"未来"直接拒。传输层只负责打 `seq`，
    换传输不必重实现定序。
- **上下行共用的状态机**：`w3proto::ClientView` 是"客户端的世界"——只由下行字节驱动
  （关键帧重建 + 增量合并，收到旧帧即丢），渲染、输入、UI 都读它；
  `Welcome` 携带 `hero`（自己掌控的英雄），否则客户端看到同队三个英雄却不知道自己是谁；
  客户端 lawful 决策只能读 `ClientView`——服务器没发的东西，客户端不可能知道。
- **客户端不链接模拟核心**：`w3net` 的服务端在 `server` 特性下，
  `w3net = { default-features = false }` 时依赖树里没有 `w3server`/`w3sim`。
  这是把"客户端进程里不存在权威世界"变成构建期约束，而不是文档约定。
- **下行（重点）**：
  - **可见性过滤**：每玩家迷雾 → 该玩家只收到可见实体 + 原版允许的残影/音效/小地图事件。**这一步同时就是带宽治理**：迷雾天然砍掉大部分实体，兴趣管理免费获得。残影走同一套增量机制：冻结期间零字节，转换（成影/照亮）就是一条带残影位的 upsert；
  - **增量快照**：仅变化实体与事件（实体级 delta，字段级留给带宽真成瓶颈时）；静止 tick 一个字节不发；
    周期关键帧兜底，且**按玩家 id 错峰相位**（`(tick + player) % KEYFRAME_INTERVAL`）——
    否则六人每 5 s 同时收全量，形成周期性突发；
  - **事件流**：攻击/施法/音效/UI 事件（含本地 native 路由）与快照分通道。
- **上行**：玩家命令（选择/移动/攻击/施法/编队/编队热键…），小包高频；服务器校验后入 tick。
- **延迟工程**：服务器 20Hz tick + 客户端插值缓冲 ~100–150ms ≈ 原版 250ms 回合的手感，玩家耐受已被原版训练过；
  - **自有单位表观预测**（允许且仅允许）：自己的单位收到移动令先本地起步动画，服务器状态到达后柔合纠偏——纯显示层，不含任何隐藏状态推演；
  - **全场本地预测（禁）**：会让客户端推演出隐藏单位，架构性红线。
- **会话生命期**：建房/选图（地图由服务器持有并校验哈希，客户端只下发布线格式静态场景数据或本地读 MPQ）→ 种子同步 → 打局 → 断线重连（快照恢复 + 补命令）→ 观战（延迟流，服务器可发全量——观战无对抗性，按延迟窗口管理）→ 录像落盘。
- **录像（已实现，w3replay）**：存**命令流 + 哈希检查点**，不存画面也不存逐帧状态。
  - **格式**：`W3RP v1`，头部（tick 率、初始化方式、初始哈希、槽位）+ 记录流
    （`Checkpoint{tick, hash}` / `Order{tick, player, seq, 指令}` / `End{tick, winner, hash}`）
    + 页脚（计数 + FNV-1a 校验和，覆盖全文件）。同一 tick 内**命令必须排在检查点之前**。
  - **纪律**：写入流式（服务端跑几小时也不攒内存）；读取有 64 MiB 硬上限，绝不按文件头
    声明分配；解出后先验校验和再验结构——坏文件被拒，而不是重放出一局似是而非的对局。
  - **回放即断言**：在全新世界上按原 tick 重放命令，逐检查点比哈希，**第一个不符的 tick
    直接报出来**（`ReplayError::Diverged{tick, expected, actual}`）。这让任何 bug 都变成
    "一条可复现的录像 + 一个 tick 号"，也是后续平衡性调参与回归的唯一可信依据。
  - **初始化方式两族**（Setup tag）：内置形态（3v3/5v5）由 w3replay 自足造世界；
    **脚本局**（`ScriptedDota`，serve --map 真图局，九十九刀）的录像头如实标记，
    世界由**宿主组装链**重建（w3cli `replay --map --game`：装载 + config/main +
    英雄进场泵与实况同代码路径，命令经 `Match::submit_seq` 走同一道受理闸，
    tick 基准 = 组装锚而非 0）——w3replay 对该形态直接拒收并给出指引，
    不误造内置世界（真图局曾按 per_team 误标 5v5，起点哈希必炸）。
  - **半份录像不许落盘**：没有 `End` 记录（对局未结束）或记录被上限截断时拒绝导出——
    半份录像比没有录像更危险，它会被当成完整对局去复现。
  - **哈希覆盖面**：`World::hash` 必须包含**待执行意图**（`goal`/`attack`）。只比位置与
    血量的话，一条打错目标的命令在下一次挥击前哈希完全相同，校验会放过它。
- **部署形态**：`w3server` 单进程单局起手（自建/局域网一台机器）；一台多局 + 大厅匹配远期——**架构设计已定稿**：[docs/platform-architecture.md](docs/platform-architecture.md)（Python/FastAPI/MySQL/Redis 平台层 + Rust 对局层双系统拆分 v1.1，对标 09/11/浩方考据；数据面直连不穿网关、w3sim 零改动、P1–P5 分阶段）。容量数字（1000 CCU / 2C8G 单机）与模拟优化路线、执行引擎 AOT 出口见 [docs/capacity-and-performance.md](docs/capacity-and-performance.md)（估算基线，待浸泡实测钉死）。宿主模式（某玩家兼宿主进程）仍优于 P2P：数据过滤在进程边界，其余玩家开图失效。

### 5.7 表现层（w3game，Bevy）

- **快照驱动渲染**：渲染世界只由下行快照/事件驱动 + 插值；实体出现/消失动画处理"迷雾边界进出"。
- **单位美术表**：`Scene` 按（类别×阵营）持有解码后的 BLP 贴图并给出稳定索引，headless 光栅与
  Bevy 两条路径共用；有图最近邻贴图、阵营色退为底衬环，残影压暗不可点选，无图回退色块。
  渲染层不碰 MPQ——抽取在 w3cli，解好的 `Texture` 才进渲染层。
- 地形/悬崖/水/迷雾渲染同前；**迷雾渲染只呈现服务器可见性**，客户端不再自行计算视野（防"客户端算视野被读"）。
- UI：先 bevy_ui 复刻默认对战界面；`.fdf` + FrameAPI 兼容留 L4。
- 加载流水：菜单选图 → 服务器校验并解析地图 → 客户端并行加载资产（异步任务）→ 双方就绪 → 开局。

---

## 6. 测试与符合性工程（成败关键）

1. **★信息泄漏测试（本项目特有）**：跑一局双端录像 + 全流量抓包，断言"玩家 A 的下行流中不含其不可见实体的任何字节"。已落地四层（`w3server/tests/leak.rs`）：
   - **实体**：几何 oracle（与过滤实现独立）复核对账；
   - **事件负载**：事件里出现的每个 id 必须 ∈ 该玩家已知集合 ∪ tick 前可见集合 ∪ 脱敏哨兵（不可见一方一律以 `UNKNOWN_ENTITY=0` 下发，`Died.killer` 不可见则置 None）；
   - **增量**：客户端按帧合并出的状态必须与"此刻可见状态"逐 tick 相等；要求删除的实体必须是该玩家已知的。
   - **残影**（v1.2）：按残影下发的条目必须确在雾中（可见即漏刷新），且逐位冻结于最后一次实见——审计器只凭下行流自建基准对账，不读服务器内部状态。
   金丝雀用例：迷雾中敌军、开局雾窗隐藏实体完整记录（19 B）不得出现在下行字节里；雾中实况变化（如残影建筑掉血）的新记录同样一个字节都不许出现。
2. **黄金语料快照**：真实地图集逐格式 dump-JSON 对比。
3. **录像回归**：命令流回放逐 tick 哈希；**以 6.83d 录像库为主**（选人→对线→团战覆盖全部机制）；升级模拟逻辑跑全量录像库防行为漂移。
4. **原版对齐（parity）**：静态数值表比对 + 原版客户端跑"探针地图"打印关键数值/哈希，与我们同命令序列 diff；w3g 录像作语料。
5. **native 覆盖率报告**（已落地）：`w3cli coverage <map> --game <dir>`——
   e2e 同构链路跑真图 config+main（`--chat`/`--ticks` 深挖行为段），桩化
   native 按调用频次降序；6.83d 基线（-ap + 首波，2026-11-03）：调用
   加权 52.6%，260 名中桩 142；第二十一刀后（同日）52.8% / 桩 139 / 真名 122；
   第二十二刀（multiboard 记账域）后 **93.5%** / 桩名 126 / 真名 133。
6. **Fuzz**：全部解析器 + **w3proto 解码器**（网络输入同样不可信）——✅
   已落地（2026-11-03，第三十二刀 `crates/w3fuzz` + 补面刀）：库内确定性
   变异手柄（splitmix64 固定种子、变异位点半偏向前 1KiB 结构头、增长硬
   上限），`cargo test -p w3fuzz` 即一轮、失败带 seed/iter 逐位复现、
   `W3FUZZ_MULT` 放大深跑；面 = mpq 表行走 / **w3map 整图装载全管线** /
   proto 三解码器（Client/Server/Order）**+ ClientView 状态机** / 
   **w3jass parse+check（真图 war3map.j 种子）** / w3formats 全部 chunk
   （含 blp/slk/w3o 三补口）；基线与深跑（MULT=20）零 panic——解析器
   no-panic 契约先验成立。
7. **命令校验模糊测试**：恶意命令流打服务器，断言拒绝且不崩。**已落地**（2026-11-04，第一百一十三刀）：w3fuzz `tests/server.rs` 双路径——wire 链（变异 `ClientMsg::Commands` 编码 → decode → `order_from_wire` → `submit_seq` → `tick`，与实况同径）+ `SimOrder` 直构（NaN/Inf/极值坐标、u32::MAX id 等敌意批，打 wire 造不出的模拟 apply 面）；契约 = no-panic 逐迭代 + 活性（敌意批后 tick 仍推进）；MULT=10 深跑绿。顺带记档：`ClientMsg::Commands` encode 侧不设批上限而 decode 拒 >64 的对称缺口（⑥ 候选缝）。
8. **性能预算**：服务器 tick（12 玩家数百单位 + 全玩家迷雾更新 + 快照编码）< 25ms 单核；下行带宽目标 < ~64kbps/玩家（按可见单位数实测校准）。
9. **window 门控面门禁（2026-11-09 立）**：`w3render` 的 `window` feature
   （bevy 实时窗）**不在默认门禁视野**——`clippy`/`test --workspace` 按
   default features 编不到 `app/` 整面（特性刻意非默认：无 GPU 环境可跑
   纯逻辑测试，见 w3render Cargo.toml）。暗口当日三实证：c62345f
   `StandardMaterial::depth_write` E0560 **落库红**（字段在锁定版 bevy
   0.19.1 不存在，默认门禁编不到所以裸奔入库）、SwapItemSlots/DropItem
   令族双 E0004（proto 变体落库而 render 穷举臂漏补）、`hud/cd.rs` unused
   import lint 存量（同因多年不可见）——记档 88fd0ce/1a1ddd0。**守门员**：
   动 window 门控面（`w3render/src/app/` 等）或改被其穷举匹配的枚举
   （`Order` 等）的刀，提交前加跑 `cargo clippy -p w3render --features
   window --all-targets -- -D warnings`；w3game/w3cli 同名 feature 面余量
   同式（b09d616 model-loading 先例，暂按需跑不进默认链）。

---

## 7. 里程碑路线图（每层独立交付）

> **状态口径**：本表只记「每层的定义与验收标准」；阶段名后的状态标只在 DoD 证据入库后加，
> 并注明刀号与测试名（可复跑才算证据）。实时进度、在途刀位与占用的文件面见
> [docs/ROADMAP.md](docs/ROADMAP.md) 现状快照段与 [docs/PARALLEL.md](docs/PARALLEL.md) 占用表——
> **读现状以那两份为准，本表滞后不构成矛盾**。
>  **可玩口径（2026-11-07 用户定案）**：本表 M5 行与 L4 定义的历史措辞「DotA
>  可玩」一律按「DotA 引擎闭环」理解；「可玩」= UI、地形、操作三支柱对原版
>  一比一（[SOLO.md](../docs/SOLO.md) S6）——M5/S1–S5 达成不构成可玩。

| 阶段 | 内容 | 验收标准 |
|---|---|---|
| **M0** 骨架 ✅ | workspace/ADR、**纯 Rust w3mpq**（ADR-0001）、w3cli（info/list/extract/unpack） | ~~dump 本机 MPQ 内任意文件~~ **已验收：提取 DotA 6.83d 的 war3mapMisc.txt 等 13 个段** |
| **M1** 资产链 ✅（v1） | BLP/MDX/地形渲染（单机 viewer，Bevy）。**已落：BLP1 解码（图标/地形贴图两用）、地形烘焙链（w3e→RGBA，程序配色 + Terrain.slk/BLP 真贴图四角混合）、`w3cli view` 免服务器漫游窗（第四十七刀：WASD/滚轮/Esc + --shot 无人值守，DotA 保护图 Vulkan 实跑实证）**。余量：官方对战图真贴图复核（语料机）；**MDX 模型渲染已落**（3D 线 R0–R5：模型/骨骼动画/粒子/飘带/风摆/地形过渡混合/阴影贴花/距离雾，`map render3d` 出图） | 官方对战地图可漫游查看（**以 DotA 6.83d 保护图实证**；官方图随语料机终验） |
| **M2** 全格式 ✅ | 全部地图段解析+黄金快照、objdata 合并。**地图段解析已收官（10 格式：w3i/w3e/wpm/wts/doo/shd/w3o/mmp/w3r/imp，DotA 6.83d 真图验证）；整图装载 API 已就绪（w3map：`Map::load` 17 段聚合 + LoadReport 三态清单 + tile_of/pathing_cell_of/is_walkable/z_at 坐标助手）；objdata 合并已收官（w3objdata：SLK 解析器 + `GameData` 四档级联 war3→war3x→War3Patch→War3xLocal 后开覆盖 + 合并引擎，解析链 = w3o 字段 4CC → 元数据 SLK 行键 → 底表行 parent → 列 field[+等级]，repeat≥1 才加级数后缀、type 决定转型）**。实战发现：doo 为 7/11 混合布局；shd 与 wpm 同分辨率；w3a 修改表 39k 条字段（法术书机制）；**元数据列语义：行键=字段 4CC、field 列=底表列名、index 列只对 Profile 有意义**；**DotA 1364 个标准段技能修改里 1361 个是自定义 A0xx 平铺**（引擎对未知原版 id 建默认对象，孤儿是实态非 bug）；标准段 new id 恒为零；**w3b=可破坏物/w3d=装饰物/w3h=buff**（bhps∈DestructableMetaData 实证）；DoodadMetaData 的 slk 列写 "DoodadData"；**6.83d 归档无 Units.doo/w3u/w3t/w3r/imp**（保护图，全由脚本生成 → M4 是 DotA 实体数据唯一来源）；Profile 段已接（\*UnitFunc.txt 六文件，33 刀）、Misc 已接（38 刀）、消费面三目录已落地（unit 40 刀前/ability 45 刀/item 51 刀，见 §5.2）；余量（按需）：提示文本类字段（物品名已接 ItemStrings） | 完整静态场景 + 结构化 dump |
| **M3** ★C/S 骨架 ✅ | w3server tick 循环 + w3proto + 客户端渲染快照；自制单路 3v3 简化图；迷雾过滤；自有录像。**已就绪：w3proto 线格式（20Hz/i16 量化/防截断防巨包/全量+增量双形态）→ w3sim 确定性模拟（决策执行两拍、同 tick 伤害同时结算、id 序遍历即规范、FNV-1a 逐 tick 哈希）→ w3server 会话（所有权校验、id 为键的可见性台账、事件脱敏、录像=命令流）→ w3net 传输（长度前缀 TCP、槽位分配、有界下发、命令定序）→ 增量快照（静止 tick 不发包、丢帧后关键帧自愈，实测省 66% 带宽）。泄漏测试：几何 oracle + 事件负载 id 白名单 + 增量重建一致性 + 隐藏实体 17B 记录金丝雀 + 录像逐 tick 重放** → 录像落盘（w3replay：W3RP v1 命令流 + 哈希检查点，`w3cli replay` 重放并把分叉钉到具体 tick，服务端终局自动写盘）。客户端输入（`w3render::input`：纯几何点选 + 右键攻击/移动 + 空格停止，选中圆盘/落点涟漪/HUD 三处即时反馈）与命令回执（`ServerMsg::Rejected` 原因码下发，被拒不再表现为"点了没反应"）。**收官三件：迷雾残影（v1.2，建筑"最后所见"冻结 + 雾中实况字节金丝雀）；隐身/真视（v1.3，影袭者永隐 + 古树真视 + UnseenTarget 同码目标闸，哈希纳入隐身位）；单位美术（BLP1 解码（JPEG 变体 = 共享表区 + 每 mip 自带帧头）+ `--art` MPQ 级联抽图标 + raster/bevy 共用美术表，无图回退色块）** | 两客户端连一台服务器打完一局（**无头真客户端已通**：6 客户端真 TCP 打到 GameOver，同队视图逐帧一致、硬拒绝为零）；泄漏测试绿 |
| **M4** JASS ✅ | 编译器+VM+核心 native（以 6.83d 实际调用集为准）+ 同步/本地路由。**已收官**（首批三刀见下，第四刀起的接续刀记于行内）：①词法/语法/AST（零依赖，pjass 优先级与 1.26 方言，官方语料零诊断全过且统计锁定）；②类型检查（`w3jass::check`，pjass 语义 + war3 分歧点：返回表达式不查类型——Blizzard.j:5042/5231 铁证；[common.j+Blizzard.j]、[common.j+common.ai] 编译单元零语义诊断；demo.ai 过时如实报错）；③AST 解释器（w3jassvm：确定性 + 燃料预算，错型返回零化，native 注册表从签名生成 + 零值桩；官方语料装载执行零错误、双跑快照逐值相同）。`w3cli jass [--game 安装目录] [--run 函数]` 即时检查/执行。**已证实的坑（已破，抽取线收官）**：6.83d 保护图三层护甲——①条目挂 `scripts\war3map.j` 名下（引擎备用查找路径，只探根名的工具全灭；此前"全表扫描无 war3map.j"即此）；②内容密钥却用**裸名** `war3map.j` 推导（按条目名推密钥的解密器全灭）；③扇区位移 15（16MB"单扇区"）辅助干扰。破解路径：名字变体探测命中条目（块 #808，3,169,637 B 全图最大块）→ 单扇区偏移表明文恒为 `[8, stored]` 做密钥 oracle → 反证出裸名密钥。落地：`w3mpq::Archive::read` 内建"条目名密钥解密失败→裸名密钥重试"回退（Ladik's MPQ Editor 同款），`scripts\war3map.j` 进探测表，`w3cli jass <地图>` 自动试 scripts\ 前缀；合成往返（PathedBasenameKey 模式）+ 真图 e2e 双测试锁定。**真图全链路已通**：解析 4742 函数/2500 全局/63701 语句 → 配前奏零语义诊断 → VM 装载 → init_globals 3397 全局 → `config`/`main` 完整执行（main 耗 38.7 万燃料，Player×1163/Condition×1085/TriggerRegisterPlayerUnitEvent×946/CreateUnit×240）。方言补丁（真语料倒逼）：`.1` 省前导零实数（TriggerRegisterTimerEvent(t,.1,true) 实证）、`constant function`（修饰词仅文档性，引擎当普通函数）。**第四刀已落地：计时器/触发器语义**（w3jassvm——宿主推进制时间泵 `advance_clock`：每泵快照到期回调、泵内新布防下泵生效、周期重布防 `due+timeout` 无相位漂移、同刻按 (到期时刻, 布防序) 确定触发；common.j Timer API 全集真实现 + 触发器计时器事件子集 `TriggerRegisterTimerEvent`（内置计时器）/`TriggerRegisterTimerExpireEvent`（含 Blizzard.j:770 的 null handler 用法）+ Filter/Condition boolexpr 绑定；**TriggerEvaluate 只跑条件、TriggerExecute 只跑动作**——铁证 Blizzard.j:661 `ConditionalTriggerExecute` 两步分开调；假设档（直调不过 enabled 门、ResetTrigger 清计数、DestroyBoolExpr 空操作、单发过期后 elapsed 继续走）源码注明待探针地图定案。interp.rs 按 §4.1 拆为壳 + exec/sched/timers/triggers/groups/forces 六子模块，全 <500 行。**第五刀已落地：组/力容器域**（组：CreateGroup/GroupAddUnit 去重集合、FirstOfGroup、IsUnitInGroup、ForGroup；力：CreateForce/ForceAddPlayer/ForceRemovePlayer/IsPlayerInForce/ForForce/ForceEnumPlayers[Counted]——**全 16 槽枚举**（InitBlizzardGlobals 实证逐槽构造 bj_FORCE_PLAYER[0..15]，空/中立槽不豁免）、先清空再重建、null 过滤器全过、Filter 绑定的过滤回调内 GetEnumPlayer=当前候选；GetPlayerId 玩家身份对读侧；**ForGroup/ForForce 开始时锁定快照**——回调里移除的成员本轮仍被访问、新加的本轮不可见，否则"边枚举边移除"惯用法会漏访；组/力同构共表 SetTable（永不遍历 map，成员 Vec=加入序即枚举序）；语料探针锁死 InitBlizzardGlobals 真语义：bj_FORCE_PLAYER[3] 恰含 Player(3)、bj_FORCE_ALL_PLAYERS=16 槽。下一刀：unit 域已落地（见第六刀）。**第六刀已落地：单位身份域 + 语料版本保真**（units.rs 最小单位表：CreateUnit/Get+SetUnitX/Y/Facing/GetOwningPlayer/GetUnitTypeId/UserData、KillUnit≠RemoveUnit——死单位仍可枚举、移除才出表；**GroupEnumUnitsOfPlayer/InRange[Counted]** 重建式枚举（创建序确定、平方距离判据**不开方**——超越函数禁用兼得更精确，3-4-5 边界含等号）；IsUnitInForce=归属玩家在力内；单位域表随域走不进 sched）。**顺带钉死一个语料陷阱：游戏 MPQ 是四级链 war3→war3x→war3xlocal→War3Patch，后者覆盖前者——1.26 生效的 common.j 是补丁版 167KB（1.24+ hashtable/UserData native 只在那里），只读 war3.mpq 会拿 113KB 基础包旧 API 面自欺**；corpus 与 `w3cli jass --game` 前奏均改走链序命中（生效版全局数：common.j 426 + Blizzard.j 471 = 897、common.ai 单元 894，数量锚定防版本回退）。下一刀：几何域已落地（见第七刀）。**第七刀已落地：location/rect 几何域**（geometry.rs 坐标表：Location/Rect 升格带数据的真 creator（此前桩只分句柄），MoveLocation/SetRect/MoveRectToLoc/GetRectCenter（中点 = (min+max)/2，除以 2 是 2 的幂 f32 精确）/GetUnitLoc；**GroupEnumUnitsInRect[Counted]/InRangeOfLoc[Counted]** 四个空间枚举——判据按域给候选（units.in_rect 闭区间含四边，与 in_range 边界等号同规）、组重建共用 groups::enum_units；InitMapRects 的 bj_mapInitialPlayableArea 成真句柄（相机 native 仍是零值桩 → 边界 0 如实申报），corpus 探针锚定）。下一刀：**单位事件族已落地（见第八刀）**。**第八刀已落地：单位事件族**（events.rs 事件域。**关键真相：EVENT_UNIT_* 不是 native，是 common.j 全局初始化式 `= ConvertUnitEvent(53)`（patch_common.j:551）——只实现 6 个 Convert* 转换 native（每次调用新句柄 + 句柄→事件码记账），60 余个常量声明零特判全数成真句柄且与引擎同构**；事件码锚点 = Convert 实参（单位死亡 53/玩家单位死亡 20）；TriggerRegisterUnitEvent/TriggerRegisterPlayerUnitEvent 双注册表（注册序 = 触发序依据，码表只查不遍历）；**GetTriggerEventId 返回注册所用常量句柄**（非 Register 返回的 event 对象——脚本惯用法 `== EVENT_UNIT_DEATH` 由此成立）；Firing 扩展 unit/player/event 三上下文 → GetTriggerUnit/GetTriggerPlayer；**KillUnit 在击杀调用栈内同步分发死亡事件**（存活→死亡迁移才发一次；单位级注册先于玩家单位级、同级按注册序；玩家单位级 filter 分发时求值 false 则整体不跑、filter 内可见 GetTriggerUnit；单位级 GetTriggerPlayer 答 null；嵌套击杀递归再入燃料封顶；触发器销毁注册悬挂空转与 expire 绑定同规——以上假设档源码注明待探针定案）。corpus 探针用**真官方常量**走全链：注册 EVENT_UNIT_DEATH → KillUnit → 动作内 GetTriggerEventId 逐句柄相等。真图 main 的 TriggerRegisterPlayerUnitEvent×946 自此挂上真注册。interp 十模块全 <500 行；war3map.j 抽取研究线已收官（见上），后续接 **w3sim 接线**（world API 注册成 native，目标：真图 main + 时间泵出兵）。**第九刀已落地：region 容器 + enter/leave 穿越事件**（regions.rs——**格基模型官方亲证**（common.j:950 "cell-based regions"）：region = rect 并集 + 世界格 cell 并集，cell 边长 32 是假设档（wpm 路径格同粒度类推，官方未证边长）；rect 判据闭区间含四边与几何域同规；RegionAddRect/ClearRect/Cell[AtLoc]/IsPoint\|Unit\|LocationInRegion 查询面全实现；**TriggerRegisterEnter\|LeaveRegion 注册 + Firing 再扩 region 上下文（GetTriggeringRegion）**；**穿越分发挂在位置迁移 native 上**：SetUnitX/Y/SetUnitPosition[Loc]（后两个本刀升格真实现）改完逐 region（创建序）比对新旧归属、变更者按注册序触发 enter/leave，CreateUnit 落点在内=enter、RemoveUnit 出表前在内=leave、KillUnit 不动位置不触发、原地 nudge（Blizzard.j:4076 惯用法）不触发——filter 门与玩家单位事件同制（分发时求值、false 整体不跑、filter 内 GetTriggerUnit/GetTriggeringRegion 可见）；null/已移除 loc 作 PositionLoc 目标空转；RemoveRegion 只删容器注册悬挂空转（与 expire 绑定同规）。corpus 探针经 Blizzard.j:1772/1779 官方包装 TriggerRegisterEnter\|LeaveRectSimple（CreateRegion+RegionAddRect+RegisterEnterRegion 三连真代码）走全链。测试布局首次采用 §4.1 的 `foo.rs + foo/tests.rs`（regions 356+234），interp 全模块 ≤502 行。**第十刀已落地：w3sim 接线 v0**（w3bridge 新 crate + w3jassvm `SimBackend` 注入点：VM 持句柄语义、backend 持模拟——CreateUnit 先落世界再原样走 units 域全路径（分配/落表/region enter 零漂移），句柄↔世界 id 双向映射；backend 缺席链路直通，独立语料测试分毫不动。`ScriptedGame` 泵序：advance_clock(0.05) 先行 → backend.advance() 推世界。合成出兵 e2e（TimerStart 1s 周期 → CreateUnit×2 落世界，周期重布防验证）+ 真图 e2e（main 的 240 CreateUnit 全落世界、双跑确定性）全绿。真图泵暴露**下一个桩值边界**：后台地形扫描在 IsPointBlighted/GetTerrainType 零值桩下计数溢出 SL[8192]（脚本 32783 行）（勘误见第十六刀：溢出主因是 hashtable 零值桩丢扫描进度反复重扫，088f8ee 已解；地形真值同刀落地）。另观察到 f32 时钟累加漂移（0.05×40 ≈ 1 泵级，波次 20/41/61/81）——sched 域候选改进）。**第十一刀已落地：单位状态面**（states.rs 状态域 + units.rs 状态四槽。UNIT_STATE/limitop 常量族与第八刀 EVENT_* 同构：common.j 全局初始化式 `ConvertUnitState(0..3)`/`ConvertLimitOp(0..5)`（patch_common.j:411-414/670-675），两个转换 native 令 4 状态 + 6 判据常量零特判全真；Get/SetUnitState 四槽（LIFE/MAX_LIFE/MANA/MAX_MANA）真实现，初值 0 = 对象数据未接线的如实桩（Blizzard.j:3741/3746 对 max 槽自带 >0 守卫，官方包装零值安全）；**TriggerRegisterUnitStateEvent 阈值事件 = 死亡之外第二个可点火事件族**：SetUnitState 写入边沿分发（`!holds(old) && holds(new)` 进入判据才触发，六 limitop 全实现），分发序先阈值后死亡；**写非正生命给活单位 = 死亡迁移**（发死亡事件）；KillUnit 归零 life 令官方死亡判词 `GetUnitState(u,LIFE)<=0`（Blizzard.j:3308）自洽，死单位写生命空转（恒 0 不变式）。假设档：阈值只挂 SetUnitState 写路径（KillUnit 不分发阈值，伤害管线接入时定案）；状态事件无 Convert 常量族 → GetTriggerEventId 答 null（与 region 事件同规）。corpus 探针经 Blizzard.j:1796 官方包装 TriggerRegisterUnitLifeEvent + 真常量整链（入界两次各发一次、写零经玩家单位死亡通道发死亡）。测试 48 lib + 8 corpus；states 384 / units 474 行。**第十二刀已落地：伤害面**（damage.rs 伤害域。**UnitDamageTarget 单体伤害 = 引擎内第一个真伤害源**，四连分发序：扣血 → 受击事件 → 阈值边沿（与 SetUnitState 同通道）→ 死亡迁移（假设档记源码，受击 handler 读扣后 life——"GetUnitState<=0 判击杀"惯用法成立）；**语料铁证：common.j 无 EVENT_PLAYER_UNIT_DAMAGED 常量——受击只有单位级通道**（码 52，patch_common.j:550），DotA 伤害检测系统逐单位注册之因；目标参数是 widget 基型（common.j:1619 单位/可破坏物/物品共型，可破坏物表未接线 → 答 false）；类型三元组（attacktype/damagetype/weapontype，码表 209-263 共 58 常量）Convert*Type 产身份句柄**透传不减免**（护甲/抗性在对象数据侧，接线后按码减免；与事件/状态 Convert 族的码记账差异如实记——那两族要按码匹配注册）；attack/ranged 布尔透传；amount<=0/死亡/null → false 空转。Firing 再扩 damage/damage_source 上下文（GetEventDamage/GetEventDamageSource，common.j:1291/1292）。corpus 探针真常量全链（EVENT_UNIT_DAMAGED 注册 → 伤害 → 四上下文 + 打空经玩家单位死亡通道）。测试 51 lib + 9 corpus；events 按 §4.1 拆 foo.rs + foo/tests.rs（270+232）；sched 515 行软目标略超——Firing 上下文栈自然扩张，候选：EnumCtx/Firing 拆子模块。**第十三刀已落地：落点伤害 + 引擎侧延迟作业**（UnitDamagePoint 真实现（common.j:1618；**1.26 无 UnitDamageArea**，此前十二刀记录有误已正）：圈 (x,y,r) 候选 = units.in_range 判据（闭边界/平方距离/创建序）逐走第十二刀单体伤害链，圈外不动；**delay>0 = native 侧第一例定时作业**——DamageJob 与计时器共用 arm_seq 计数器、进统一 (due, seq, sub) 泵序（sched.advance 收集时与计时器作业合并排序，retain 保序 = 确定性），布防即返 true 到点前不落伤；**快照在落地时取**（打的是落地瞬间在圈内的单位——布防后对调进出圈的两单位命运相反，lib 测试 + corpus 探针双重锁死该假设档）；**圈内含来源单位**（引擎语义社区语焉不详，含之，独立测试锁）；radius<0/amount<=0/null/不在表 → false 空转与单体同规。sched 加 damage_jobs: Vec（585 行仍软超，候选拆分不变）；damage 482 行；测试 54 lib + 10 corpus）。**第十四刀已落地：hashtable 域（脚本数据主干）**（hashtable.rs——**选型是数据驱动的**：真图调用点普查 SaveInteger×1250/LoadInteger×744/SaveReal×834/LoadReal×641/GetHandleId×1515，合计 ~5100 处居全族之首，DotA 的附加数据/计时器/伤害记账全挂两级键值上；纯 VM 容器零 objdata 依赖）。**签名族以 1.26 生效版语料为准（patch_common.j:1836-1944，97 个 native），与社区流传标准 API 的三处出入**：①FlushParentHashtable 只收 table 一参=清整表、FlushChildHashtable(table, parentKey)=清该亲子、**无 FlushHashtable**；②HaveSavedHandle/RemoveSavedHandle 是全柄型单一形式（无逐型变体）；③命名不对称：存取叫 SaveStr/LoadStr，存在/移除叫 HaveSavedString/RemoveSavedString；返回值分层：标量 Save 返 nothing，**SaveStr 与全部 40 个 Save*Handle 返 boolean**（null 表答 false，假设档）。语义（假设档记源码）：**单槽单值型抹除**（同键异型后存覆盖）、异型/缺键读取答类型默认（int→real 不隐转，错型零化同哲学）、HaveSaved 只看槽不看型、存 null 值原样入槽、HashMap 存储**只按键读写永不遍历**（Flush 的 retain 是删除，顺序不可观测——确定性合规；Handle 补 derive Hash）。39+38 逐柄型 Save/Load 名字表常量化，漏名掉零值桩由 corpus 探针审计（真声明全链：双返回层/异型槽/Flush 两档/GetHandleId 喂键惯用法）。测试 58 lib + 11 corpus；hashtable 281 + tests 225 行）。**第十五刀已落地：ability 记账域（DotA buff 系统地基）**（abilities.rs——**选型续数据驱动**：真图调用点 GetUnitAbilityLevel×1241/UnitRemoveAbility×1487/UnitAddAbility×276/SetUnitAbilityLevel×256/MakePermanent×66/Inc×1 合计 ~3300 处——DotA 把 buff/debuff 整个实现为哑技能的加减与等级查询，记账形状先于技能语义（对象数据侧后续刀）。七 native 全带返回值（patch_common.j:1508-1511/1596-1598）；**记账数据随单位走**（units::Unit.abilities 添加序 Vec）：死单位保留（引擎同构）、RemoveUnit 出表自动清理；假设档：入表即 1 级（objdata 未接线如实桩）、重复加不动等级、删不在身返 false、Set<1 拒绝答 0、Dec 下限 1 不自动移除、MakeAbilityPermanent 只记账不消费（变形管线接线后定案）、活死都收无生理闸。测试 62 lib + 12 corpus（加减改查全链/重复与多技能/生死周期/防御面 + 真签名 buff 惯用法探针）；abilities 133 + tests 176 行；units 486 行；interp 503 行软目标略过（壳随域扩张，候选：分发序拆出）。**第十六刀已落地：施法五相位事件管道**（events 域扩容——**选型续数据驱动**：真图 ~1270 调用点 GetSpellAbilityId×612/GetSpellTargetUnit×419/X/Y×63/TargetLoc×80；**码表双通道**：单位级 289-293/玩家单位级 272-276（patch_common.j:658-662/644-648，同相位两通道码不同——与受击单通道不同的语料事实）。注册零改动（既有 Convert 码记账 + 双 Register 通道直接可用）；点火 = 公开入口 `Interp::fire_spell_event(unit, SpellPhase, SpellCtx)` 供 w3sim/桥施法管线调用（本刀先通管道，管线接线在 M5）；Firing 增 spell 槽并**整体 Default 化**——全部字面量站点改 `..Default::default()`，终结"每加上下文槽逐站补字段"的循环性痛；注册快照查询泛化（unit_event_regs/player_unit_event_regs 按码取，死亡/受击/施法共用）；GetSpell* 九 native（Ability 答 null=无句柄域如实记、TargetLoc 上下文内每调产新 location/外答 null——假设档记源码）。SpellCtx/SpellPhase 经 crate 根 re-export。测试 65 lib + 13 corpus（双通道齐发+相位不串道+filter 内可见 / 上下文外全零 / Loc 新建 / 真常量注册面探针）；events 394 + tests 420；sched 600 行仍软超）。**第十七刀已落地：chat 事件域（模式选择指令管道）**（chat.rs——**选型续数据驱动**：真图 TriggerRegisterPlayerChatEvent×394/GetEventPlayerChatString×56，DotA 全部玩家指令（-ap/-cm 模式选择、-test、-load 载入码）都挂这族上；泵 e2e 点名的"真·周期出兵需模式选择指令族"（w3cli/tests/dota_map.rs）即此缺口。**Matched 语义官方注释亲证**（patch_common.j:1261-1270）：ChatString="the actual string they typed in"、ChatStringMatched="the string that you registered for"——**Matched 恒等注册串**（非命中子串），exact/prefix 皆然。注册按玩家+模式串+精确开关，注册序 Vec=分发序；chat 事件无 Convert 常量族 → 事件内 GetTriggerEventId 答 null（与 region/状态事件同规）。假设档记源码：exact=全等、非 exact=前缀命中（参数名语义+社区共识——"-load" 注册命中 "-load 1234"，而 exact "-ap" 不吸 "-apem"，独立测试锁死该判别面）；大小写敏感；点火=公开入口 `Interp::fire_player_chat(player, msg)` 供桥/服务端聊天管线调（模式选择入口）；已销毁触发器注册悬挂空转（与 expire 绑定同规）。ChatCtx（msg/matched 双 Rc<str>）随 Firing 存储侧在 sched、门面在 chat 域。测试 69 lib + 14 corpus（exact/prefix 判别面 + "-apem" 不被 exact "-ap" 吸收 / 玩家隔离+注册序 / 上下文逐项 ChatString=实敲全串·Matched=注册串·TriggerPlayer=注册玩家 / 事件外读空串 + 真签名双注册探针）；chat 147 + tests 182 行）。**第十八刀已落地：玩家域（身份/经济/结盟/槽位）**（players.rs——**选型是全量普查驱动的**：真图剩余桩面按密度排，玩家域合计 ~1100 调用（SetPlayerAbilityAvailable×468/SetPlayerState×178/IsUnitEnemy×166/IsUnitAlly×143/GetPlayerState×122/SetPlayerAlliance×91/ConvertPlayerColor×74/IsPlayerAlly×63/SetPlayerTeam×58…）且全 VM 侧零 sim 依赖——出兵验收最后一环：DotA 开局即 `SetPlayerState(GOLD, 4375/人数)`（war3map.j:8438）。四个 Convert 族签名（patch_common.j:100/104/127/128）令玩家域常量（PLAYER_STATE_* 18 个/ALLIANCE_* 10 个/PLAYER_COLOR_* 12 个/SLOT_STATE 3 个）零特判全真。**Convert 族 memo（同码同柄）**——与 events 域 fresh+记账不同：本域 getter（GetPlayerColor/GetPlayerSlotState）要回常量句柄本体，`GetPlayerColor(p)==PLAYER_COLOR_BLUE` 惯用法才成立（独立测试锁死）。假设档记源码：ally 判据 = 自身 \|\| source→target 的 ALLIANCE_PASSIVE(0) 位（方向=视角玩家→对方，社区共识；真图主矩阵 war3map.j:8374-8405 对全 12 玩家铺满 PASSIVE 位，纯旗标模型对 DotA 成立）；默认值 team 0/color=槽号/name="Player N"/slot_state=PLAYING(1)/states 全 0（DotA 读 `OBSERVER!=0` 走非观察者分支，war3map.j:8323，零值恰合 12 人局）；SetPlayerAbilityAvailable 写侧记账（1.26 无 getter，M5 技能门消费）；状态码表 0..=16 与 25，越界读 0 写弃。测试 74 lib + 15 corpus（开局金币写读回路 / 有向结盟方向不对称+自身恒盟+非 PASSIVE 位按码独立 / IsUnitAlly 走归属 / memo 同柄+颜色默认槽号 / 越界与 null 防御 + 真常量 DotA 开局惯用法探针）；players 352 + tests 224 行，（**第十九刀已落地：chat 注入泵接线——模式选择/出兵闭环（M4 验收达成）**（w3bridge `ScriptedGame::chat(slot, msg)`——第十七刀 chat 域的宿主点火面：逐槽注入即桩免疫（只有注册者的触发器命中），真图 WO（聊天注册者）实证解析为 Player(1)（RTI 槽检查桩下恒 false 走兜底，探针：chat 扫 0..=11 唯命中槽 1）。配套 jassvm 三处最小补面：①字符串三件套 StringLength/SubString/StringCase（W62/W22 模式解析链的最小需求——归一化/逐段匹配/剥残渣；字节计（图脚本 ASCII）、SubString 端点 [start,end) 越界钳位、负 end=到串尾，社区实证语义）；②ExecuteFunc 按名调零参函数（PMI(名,旗标)→ExecuteFunc 分派各模式启动函数 WS2/AP 等，零桩下整族静默空转）；③CreateUnitAtLoc 同径并入创建链（sim 域分派 + units 域 arm，位置取自 location 句柄、null/坏柄→(0,0) 假设档——Blizzard.j 的 CreateNUnitsAtLoc 包装循环走此路，不并则出兵全空转）。e2e（w3cli/tests/dota_map.rs）锁全链：main 起 XY2 为 WO 注册前缀 "-" 触发 PF0 → 宿主逐槽注入 "-ap" → XX2 同步进 W82 归一化解析（短名 WB2 循环 x=-1 起步 0，“ap” 命中 [0,2)；残渣门 DC2！=“”/W02 全过）→ AP 旗标 33184 DisableTrigger(PF0) 关窗 → PMI→ExecuteFunc→WS2：即刻 CreateUnitAtLoc×10 英雄选择圈 + VU2 TimerStart(OL,151s) + IU2 0.25s 轮询 → 到期 r==0 GameStart（IU2 27846）：ZG 30s 周期 + 即时 TriggerExecute → SPO 经 CreateNUnitsAtLoc 出首波（三路两营：3 近战+1 远程 × 6 = +24 实测）→ 181s 第二波续增（实测 331→391，含野怪营地 R1O 随机重摆）。**第二波曾整步挂死**：war3map.j:23605 R1O「重摇直到与上次不同」在 GetRandomInt 零值桩（恒 0 = 全局数组首值）上死循环——2M 燃料预算探针实证钉到行号；RNG 域（对面会话同窗落地，splitmix64 确定性种子流）解之，两刀合流 e2e 绿（实测单位数 263→273→307→331→…）。测试：bridge 1（chat 注入槽位隔离/落世界）+ w3cli e2e 1（全链四段断言：选择圈/中期计时器/首波/第二波）新增））（**第二十刀已落地：确定性 RNG 域（脚本随机唯一种子流）**（rng.rs splitmix64：纯 u64 位运算——§5.5 禁超越函数天然合规、无 rand 依赖；GetRandomInt 闭区间（i64 计幅 + i32 回绕）/GetRandomReal（高 24 位均匀源，[lo,hi) 记假设档）/SetRandomSeed 三 native；**原版 PRNG 精确算法未逆向**（假设档记源码）——parity 需要时换算法只动 `Rng::next_u64`，语义面不动；默认种子固定 = 同脚本同结果（与 handle 计数器同纪律），对局级种子将来由宿主从录像头喂入（RNG 状态属初始化参数，不进逐 tick 世界哈希）。**R1O 惯用法回归锁**（lib 限燃料防回归挂死测试进程）+ corpus 真签名探针（区间/双跑逐位相同/种子复现/R1O 首调）。测试 79 lib + 16 corpus；rng 110 + tests 211 行））（**第十六刀已落地：地形读三件套接 w3e 真数据**：w3e 查询面 grid_at（floor，图外钳边界=假设档）/terrain_type_at/terrain_variance_at/blight_at + `SimBackend` 三方法（默认零值=与桩等价）+ sim 域分派 + w3bridge `with_terrain` 挂图。**纹理索引 0 基实证**：6.83d 观测分布 0..7 恰与脚本地形皮肤函数 VV2 的 8 个 4CC 分支一一对应（Cdrt/Cdrd/Cvin/Cgrs/Clvg/Zvin/Zbks/Ndrd，列表第 9 项 Arck 未用），渲染层 TileArt 同序互证。DotA `-terrain` 换肤系统全貌：快照 VP2 分段扫描非荒地点记 type/variance、恢复 VY2 经 VV2 映射换肤（1→寒冰 I 系、2/3→达拉然 Y 系、聊天命令触发）。**第十刀溢出归因勘误**：SL[8192] 主因 hashtable 零值桩——进度键 SaveReal/LoadReal 空转致每触发从头重扫、ML 无界；hashtable 域落地后零值地形也能走完泵，本刀补语义真值（否则快照/恢复记录全零垃圾）。写侧 SetTerrainType/SetBlight/SetTerrainPathable 仍桩（恢复链走它们，后续刀）。测试：w3e 4（查询面）+ bridge 3（真值/无图零值/无 backend 零值）新增，真图 e2e 泵断言收紧为全 1200 无错。）。（**第二十一刀已落地：分类域——过滤上下文 + IsUnitType 谓词**（classify.rs 域文件 + EnumCtx 过滤上下文（sched 栈 + groups/forces 门面）：GroupEnumUnits* 的 filter 回调内 GetFilterUnit=当前候选、ForGroup 内 GetEnumUnit 同槽、GetEnumPlayer/GetFilterPlayer 同构（假设档：引擎过滤/枚举两槽是否分立待探针地图）；**ConvertUnitType 落地令 common.j 27 个 UNIT_TYPE_* 常量零值桩全变真柄**（与 EVENT_*/UNIT_STATE_ 常量族同构——Convert 族是常量真值化的通用钥匙）；IsUnitType 谓词按 IsHero/Dead/Structure/Flying/Ground/分类位判定；**分类位三源生效层 SLK 实证**（w3objdata UnitData 扩容三字段 + is_hero）：isbldg=建筑、type 逗号表=分类位（bit=1<<UNIT_TYPE 码，objdata/jassvm 双侧同值、桥原样拷贝——构建图隔离不许依赖）、movetp=地面/飞行（hover/float 计飞行，假设档）、**sort2∈{uher,vher}=英雄**（88 个全中；defType=="hero" 漏 3 战役位故弃用）；DotA 图无 w3u → 自定义 rawcode（e00E ×169 等）走默认对象全 false，恰合兵线过滤惯用法「非英雄且非建筑」（1284 个隐藏 MPQ 块=未来资产刀候选）；覆盖率 52.6%→52.8%（桩 142→139、真名 119→122）；测试 90 lib + 17 corpus + objdata 真语料分类位锁 + bridge 目录接线锁））（**第二十二刀已落地：multiboard 记账域——UI 记分板桩墙出册**（multiboard.rs——桩册最大面整面落地：真图动态 ~23 万次调用（占桩调用八成），27 native 按 1.26 生效版 patch_common.j:2119-2160 逐字实现，纯 VM 记账零模拟耦合。**与社区资料两处出入钉死**：item 无 Create 系列——MultiboardGetItem(mb,row,col) 按位取、**0 基**（DotA 包装层 `r-1,c-1` 实证）、**ItemValue 是 string 非 integer**；Blizzard.j 包装 CreateMultiboardBJ **(cols,rows) 列在前**且建即 Display(true)（生效版实证）。板/格两级句柄表：同格 memo 同柄、ReleaseItem 重取产新柄、bulk 写已物化格、行列收缩裁界保界内、Clear 保计数拆格、Destroy 后引用空转（假设档记源码）；item 内容无读回 native——记账态测试直断（3.9 客户端壳的显示契约）。覆盖率 **52.8%→93.5%**（桩调用 22.9万→3.1万、真名 133、桩名 126）——首批基线「Multiboard 占桩调用八成」实锤。测试 98 lib + 18 corpus + dota_map e2e 12/12））**jassvm 下一刀候选**（第二十八刀后）：命令上下文族 2.3（Issue*×286 + GetIssuedOrderId×62，需 sim 命令管线协同——⑦ 在途）/ gamecache 域（31 native；ADR-0009 的 Sync 退化排队刀——四号在途）/ 物品域 3.4（UnitInventorySize ×4840，现头号桩）/ 玩家槽位 2.6（GetPlayerId ×4641 恒 0——w3server 协同；VM 视点槽已备）。已出册：multiboard 二十二 / leaderboard 二十五 / hero 二十六 / GetLocalPlayer 二十八（ADR-0009 规范视点槽：`set_local_player` 宿主注入、默认槽 0 未注入时桩行为保真；桥侧 `with_local_player` 透传随 2.3 顺带） | **6.83d 可载入并完成模式选择/出兵**；覆盖率报告以 6.83d 为基准 |
| **M5** ★DotA 引擎闭环 ✅（原措辞「DotA 可玩」，2026-11-07 正名，见上注） | 技能/buff/物品/幻象/伤害类型全语义、真视迷雾、寻路挤兑 parity。**已落**：真图 native 覆盖率 **99.95%**（调用加权）；施法管线全链（order 串路由 + `Order::Cast` + targets 队伍面闸 + 施法前摇真值 acas/Cast1..4）；buff 效果族与持续状态；物品/背包/商店库存（含补货拍）；真视与隐身（哨卫 Adt1 **图内 850** 真值、尘 AItb、宝石脚本链）；wpm 可走性网格进 sim Arena（兵线沿真实地形寻路） | **DoD 全过（2026-11-04，第九十三/九十九刀，均 `#[ignore]` 长跑）**：`serve_map_dod_four_piece_full_game`（166s）——**10+2 陪打 6.83d 整局 GameOver over TCP**、12 端 winner 一致、命令延迟 **p50 6.2ms**（阈值 ≤150ms）、同局 `.w3r` 落盘；泄漏测试 **8/8**（几何 oracle + 隐藏实体/隐身英雄两条字节金丝雀 + 残影不带新信息 + 增量重建一致）；**录像可回放**：`dod_replay_parity_full_game` 从录像重建整局，**519 检查点全过**、终局哈希/winner/tick 三对拍一致 |
| **M6** 运营面 ◐ | 断线重连（DotA 痛点）、观战延迟流、6.83d 录像库回归、desync 工具。**各线 v1 已落**：4.1 断线重连（52 刀；客户端退避重连/断线命令补发 98 刀；**鉴权令牌重连认座** 116 刀；观战延迟窗重连核验 111 刀）、4.2 观战延迟流（50 刀）、4.3 w3g 动作长度表真值化（104 刀，`0x6B` = 3×cstr+4B 的 gamecache 同步记录）+ 驱动器（110 刀）+ **批量回归 v1**（119 刀：双局 10min 窗 + 解析侧计数锁）、4.4 desync 对拍（55 刀）、§6.7 命令校验 fuzz（113 刀） | 掉线重连恢复对局 **✅**（同令牌认回原座、异令牌拒且原主无恙、65 命令批上限对称缝已补）；录像库批量回放不 desync **◐ v1**——两局真 1.26 语料可驱动、接受率/哈希逐局打印供跨刀人工比对，但「不 desync」**未锁成断言**（sim 每刀演进必变哈希，锁死即噪音）。⚠ 语料当前不在本机 `testdata/replays`，跑批量回归前需补齐 |
| **M7** 生态（可选） | 其他地图 native 补全、melee 系统、fdf UI、Lua、多局托管/大厅 | 按需 |

**兼容分层定义**：L0 资产可解析 → L1 地图可渲染 → L2 脚本可运行 → L3 简化图 C/S 可玩 → **L4 DotA 6.83d 整局引擎闭环（北极星；历史措辞「可玩」，口径见 §7 上注）** → L5 位级对等（原版录像一致/互通，方向性目标）。其余地图生态在 L4 之后按需扩展。
**现实预期**：L4 是团队级多年工程（参考 WarsmashModdingCore 单人多年仍在 L3–L4）；每层独立有价值（viewer / 服务器战斗模拟器 / 自有生态对战平台）。

---

## 8. 风险与 Prior Art

### 风险表

| 风险 | 等级 | 缓解 |
|---|---|---|
| JASS native + bug-parity + **同步/本地路由灰区** | 高→中（收敛到 6.83d 实际调用集，可枚举） | 覆盖率以 6.83d 为基准、desync 规则文档作分类表、灰区逐条 ADR |
| 模拟 parity（事件顺序/舍入/寻路怪癖） | 高 | 探针地图 + w3g diff + 分树哈希 |
| 工程规模 | 高（DotA 收敛后显著下降） | 北极星只锚一张图、里程碑独立交付、工具化 |
| 带宽/延迟（C/S 固有成本） | 中 | 迷雾=兴趣管理、增量量化、插值；原版 250ms 回合定下用户预期 |
| 服务器运维成本（算力/托管/DDoS） | 中 | 单进程轻量无头、单局一进程隔离、宿主模式兜底 |
| 流量侧信道（从"该收到的"推断更多） | 中 | 下发面严格对齐原版信息暴露语义；残余风险与原版持平即达标 |
| Bevy 版本漂移 | 低 | 锁版本、破坏面限于 w3game |

### Prior Art

- **StormLib**（ZeZula）— MPQ 事实标准，FFI
- **mdx-m3-viewer**（TS）— 地形/MDX 完整渲染参考
- **pjass** — JASS 类型检查语义参考；JASS desync（同步/本地 native）文档
- **w3x2lni**（actboy168）/ **wc3lib** — 地图格式处理参考
- **WarsmashModdingCore**（Retera，Java）— 同类复刻的可行性/难度标尺
- **ghost++ 系** — LAN/w3gs 协议（L5 互通阶段才用）
- **Hive Workshop wiki / wc3modding.info / JASS Manual** — 格式与机制文档主源

---

## 9. 待决策事项（ADR 待写）

1. 地图与引擎版本（DotA 6.83d + 1.26/1.27 语料对齐；若偏好 6.88w 再评估）
2. ~~MPQ：StormLib FFI vs 纯 Rust~~ —— **已决（ADR-0001）：纯 Rust**；实测 DotA 6.83d（MPQ v1、zlib、无 listfile 保护图）解析与提取全通过
3. ~~JASS 执行：AST 解释 vs 字节码 —— M4 按性能数据定~~ —— **已决（ADR-0008，2026-11-03）：AST 解释器转正**（真图 e2e 73× 实时余量、燃料非约束）；字节码降为触发式重启项（M5 剖析归因 VM 且廉价优化失效才重启）
4. ~~传输：WebSocket(TCP) 起步 → QUIC vs renet2~~ —— **已决（M3）：TCP + 长度前缀帧**，
   `w3net` 与线格式解耦，QUIC 阶段只换传输 crate
5. 部署形态：专用服务器 / 宿主模式优先级；多局托管与大厅 —— M6 前定
6. 地图静态数据下发：客户端本地读 MPQ vs 服务器下发场景流 —— M2 定
7. 观战延迟窗口与信息策略 —— M6 定
