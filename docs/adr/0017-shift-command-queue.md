# ADR-0017：Shift 命令队列语义（S6-W4 前置定案）

日期：2026-11-07 ｜ 状态：**立项**（问题清单 + 候选方案已立；实施刀未排
——⑦ 式跨层宽刀须占用表基本空旷时独占）

## 问题

「DotA 可玩」操作支柱要求 Shift 命令队列一比一（SOLO S6 操作面：Shift+令
追加队列，现状 ❌ 零处理）。当前 w3sim 是**单槽意图模型**：每条
`Order::apply` 直接改写实体的 `goal`/`attack`/`auto_acquire` 三元组
（`world/orders.rs`），新令无条件覆盖旧令——没有队列概念。276 刀已记档
该缺口的次生影响：`IssueInstant*` 的「即时令不清当前令队列」语义无法
兑现（世界侧令队列未建，同径入令是最接近现状的诚实行为）。

本 ADR 定：**原版队列语义的问题清单与证据通道、协议形态候选、sim 影响
面草图**。实施分刀与排期归 PARALLEL 认领（W4 波次）。

## 原版语义问题清单（逐项标注证据态）

| # | 问题 | 常识口径（待证） | 证据通道 |
|---|---|---|---|
| 1 | 队列深度上限 | 每单位 32 条 | REA（Game.dll 常量/入队点） |
| 2 | 非 shift 令语义 | 清空队列并立即成为当前令 | 真机核对（必对——stop/smart 是否例外待验） |
| 3 | 令完成判定 | move=到达；attack=目标死；attackmove=到达（auto_acquire 姿态是否随队列下一条延续待验）；cast=五相位走完（Finish/Endcast）；hold=无完成 | 语料（0x16 巡逻/0x19 站定令在真局的出现形态）+ REA |
| 4 | 打断语义 | 死亡清队列；眩晕是否清**队列**（清当前令是既有 BPSE 事实）待证；幻象消散/清场 | REA（状态机打断点）+ 真机 |
| 5 | 可排队令族 | smart/move/attack/attackmove/巡逻/站定可排；用物品/拾取/购物（shift 右键店）待验；学技/Build 不排队 | 语料 + 真机 |
| 6 | Instant 令 | `IssueImmediate*` 即发即忘、**不清队列不占队列**（276 刀余量语义的真身） | REA |
| 7 | 队列满行为 | 丢弃新令（不挤最旧） | REA |
| 8 | 施法排队衔接 | cast point/backswing 完成后弹下一条；被打断只清后续 | REA + 真机 |
| 9 | patrol/hold 入队 | 巡逻是循环令（永不「完成」——排队其后的令是否饿死待验） | REA + 真机 |

## 证据通道（ADR-0015 三岔口）

- **REA 定点**（Game.dll 1.27.0.5224）：首问队列——① 队列深度常量与
  入队函数（shift 位消费点：AbilityFlags 0x01 的读取处）；② 打断路径
  （眩晕/死亡）是否触队列清空；③ Instant 令与普通令的分岔点。指标：
  状态机字段/常量地址 + 伪代码证据。
- **回放语料**（4.3 通道）：`w3g/orders.rs::OrderInfo.flags` 已解析
  0x10..0x14 载荷首 word——**位 0x01 = shift 排队**（action 文档 v1.01）。
  两真局 replays 归 manifest 后（物品槽勘察窗的移交件），可直接做
  「shift 令频率 × 令族 × 追尾形态」直方图，校验上表 #2/#5/#8。
- **真机核对**：SOLO S6 DoD 总纲的逐项清单顺带覆盖 #2/#4/#8 手感项。

## 协议形态候选

- **A（推荐）：每令头部加 `queued` 位**。`w3proto::Order` 的线格式是
  逐变体定长字段（`order.rs`），无统一头——做法：变体 tag 字节腾高位
  （现 tag ≤ 9，取 bit3=0x08 作 queued 位，旧值全部 <8 无碰撞）。
  **优点**：命令流/录像同编码（w3g flags→queued 位直映，replay 驱动器
  零换算层）；不新增变体（穷举匹配不扩散）。
- **B：`Order::Queued(Box<Order>)` 包一层**。优点：零线格式位操作；
  缺点：每个 match 点多一层解包、回放侧要拆包装才能复用既有换算臂，
  双层枚举在 server/render/replay 四消费面各留一次穿透代码。
- 量化坐标（i16）与所有权闸均不动；`Chat`/`LearnSkill` 不参与排队。

## sim 影响面草图

- `Entity` 增 `order_queue: VecDeque<QueuedIntent>`（意图元组：目标
  `(goal, attack, auto_acquire)` 或 cast 参数——复用现有三元组语义，
  不为队列新造状态机）；队列**不进世界哈希**则 desync 风险（回放/实况
  同径铁律）——须进哈希（FNV-1a 逐 tick，§5.5）。
- `World::apply` 增 `queued: bool`（或 Order 携带）：true=尾部入队，
  false=清队列+现行覆盖语义（现状不变）。
- **完成拍弹下一条**的三处挂钩：① 移动到达（`world.rs` 站定清 goal
  处）；② 攻击目标死（combat 拍 attack=None 处）；③ 施法五相位
  Finish/Endcast（`world/cast.rs`）。弹出 = 以 queued 语义 apply 下一条。
- **打断拍清栈**：死亡（既有）；眩晕按 #4 定案补。
- 桥/VM：`IssueInstant*` 改走「即发不清队列」分岔（#6 定案后）；
  玩家 shift 上行（w3render app 面）归 W1 落库后的客户端刀。

## 分刀建议（认领时逐刀占用）

1. proto queued 位 + sim 队列地基（入队/弹栈/哈希）+ 单测；
2. 桥 Instant 语义校正 + VM 发令事件对队列令的镜像（141 面）；
3. replay 驱动器 flags→queued 映射 + 回放对拍锚；
4. 客户端 shift 修饰键上行（w3render app 面，W1 后错峰）。

每刀带 file_size_limit 验证（123 刀纪律）；刀 1/2 撞 ⑦ 跨层区
（jassvm/proto/sim），须占用表基本空旷时独占认领。

## 勘误（第二百八十九刀，2026-11-07，分刀 1 实施期定案）

实施勘察推翻原「决策」节的 A 方案，协议形态最终落 **tag 10 包裹变体 +
定长字节缓冲内令**（sim 侧扁平载荷）。演化三段如实记档：

1. **A 方案（tag 腾 bit）否决，两理由**：① 实现期复核发现 bit3=0x08
   对 tag 9（Chat=0b1001）**碰撞**（原文「旧值全部 <8」是错的）；②
   上行批通道是 `Vec<Order>`——位旗标没有随批载体，改通道签名要动
   w3net/w3server/w3render 三层。
2. **B 方案（`Queued { inner: Order }` 直嵌）类型不可行**：Order 派生
   Copy 且禁 Box（六 crate 按值传递面），递归内嵌 = E0072 无限大小
   （编译器实证）；bool 字段方案（五变体各加一字段）被 ~300 处构造点
   水花否决。
3. **终案**：proto `Queued { len, buf: [u8;18] }`（buf = 内令**线编码**，
   递归只发生在解码期；18 = 最大内令 Cast 的线长；Chat 在
   `Order::queued` 构造面显式拒——短聊天字节上装得进缓冲，语义闸
   不能靠长度）；sim `Queued(QueuedIntent)` 扁平五字段超集
   （from_order/into_order 单点互转）。队列直接存 `Vec<QueuedIntent>`
   ——ADR 草案的 QueuedIntent 意图枚举省掉，弹栈即 execute
   （orders.rs 单源）。

其余维持：队列进哈希、深度 32、满队丢新令、非可排族落穿、入队拍
镜像发令事件（弹栈不重发）、打断只失当前令——均按「候选语义」落
地并带假设档标注，REA/真机证据归分刀 3/后续。分刀 1 落地面：
w3proto/order.rs、w3sim/{entity,world,world/{orders,cast,hash,orderev}}、
w3server/{wire,session/ingest}、w3replay/{playback,testkit}（回放侧
复刻换算点）、w3render/input.rs（穷举臂）。

## 分刀 2 落库（第三百零五刀，2026-11-08——#6 候选语义假设档，REA 定案归后续）

- **`World::apply_instant`**（w3sim）：剥壳/常规闸与 `apply` 共用（`prepare`
  单源）——执行 + 发令事件（Issue 相位）但**队列原样**。仅 VM 脚本面可达
  （网络协议零触碰）；stop 不设即时面（Instant* 家族无 stop 臂——打断
  清队语义只归非即时 ImmediateOrder）。
- **发令事件三相化**（修 289 遗留语义疣）：`OrderEventPhase`
  {Issue=触发+current_order 同步 / QueuedIssue=仅触发（队令尚未执行，
  不翻 GetUnitCurrentOrder）/ PopExec=仅同步（弹栈执行开始才是真当前令，
  不点火——「弹栈不重发」维持）}。`advance_queue` 单源插 PopExec
  （弹栈三挂钩零改动）；`WorldOrderEvent.phase` 为 VM 内线形字段
  （w3proto 零触碰）。
- **SimBackend 四 instant 法**（move/attack/attack_move/cast）：默认
  委派非即时版=缺席链路语义保持；VM native dispatch 按 `Instant*`
  前缀分岔；WorldBackend override→apply_instant（cast 走 order_cast
  天然不触队列——override 只为语义显式）。
- 假设档清单：#6 即时令对队列的作用（本刀按「不清队」落地）；Cast 弹栈
  不同步 current_order（五相位事件面已有，事件线无 cast 形——记档）。

## 九问 REA 定点·第一轮（2026-11-08，零号 docs 探针——队列分刀2窗；1.26 Game.dll e04d1716…快照热开 + CLI 长超时配方）

**方法**：Python PE 直扫（串/指针表全离线）→ Ghidra CLI 逐函数反编译（`rea decompile
--snapshot`，单函数 ~5-8 min；MCP 30s 面全程超时不可用——再证 memory 既有口径）。

### 引擎发令链地图（全链地址实证）

| 层 | 地址 | 角色 |
|---|---|---|
| native 表 | .rdata `0x6f96ae00-0x6f96b200` | 名串+签名串对；注册块 20B/条：`push sig; mov edx,name; mov ecx,handler; call reg`（.text `0x6f1eb880-0x6f1eba78` 连排） |
| Issue 族 handler ×19 | `0x6f1e8fb0-0x6f1e96c0` | 串形=ById 形 0x20 字节薄壳（转 id 尾调）；全表见探针记录 |
| 公共发令器 | `FUN_6f1e90d0` | orderId 校验（返回 0/0xdc 才放行）→ 构造订单对象 → `FUN_6f662bf0` |
| 分派引擎 | `FUN_6f662bf0` | 单位状态闸 → **队列深度字段 `unit+0x198`** >0 走入队臂 `FUN_6f675d60`，空走执行臂 `FUN_6f674540`；两臂终归 `FUN_6f65d4b0`（提交） |
| 入队/执行 | `6f675d60` / `6f674540` | **共享发令计数器 `unit+0x1b4`，上限 `0x1f5`=501**（`< 501` 才受理，末尾 +1）——是发令限频**不是队深** |
| 提交 | `FUN_6f65d4b0` | **订单对象多态**（vtbl+0x1c 对 3 个类型 id 判别→分 kind 处理器）；提交后 `param_2!=0` 走 `FUN_6f6607d0`（弹下一条触发点候选） |

### 单位结构偏移（本探针新钉）

`+0x5c` 位 0x100=受令闸（置位全拒）；`+0x198`=**队列深度计数**（分派依据）；
`+0x1b4`=发令计数（上限 501）；`+0x174/178、+0x19c/1a0、+0x1a8/1ac`=成对 dword
比较组（时间戳/掩码语义待考）。

### 对照九问的现状

- **#6 Instant 分岔**：Immediate 与 Instant 包装的 662bf0 旗标实参在伪代码层同形
  （1,1——有 thiscall 别名噪声，实参真值需 assembly 级复核）；分岔在**订单对象
  构造器两类**（`FUN_6f673200` 空 vs `FUN_6f67e540` 带目标坐标）+ 多态 kind 分派。
  **305 假设档未被证实亦未被反驳**——维持假设档，升级为「引擎结构已地图化」。
- **#1 队深 32**：**未找到**。已排除 501 计数器（限频非队深）；32 常量候选在
  `FUN_6f6607d0`（弹下一条）或队列容器 push 内——下一轮探针首问。
- **#7 满队行为**：同 #1 未达。
- **#4 打断**：`+0x5c & 0x100` 闸位语义（死亡/眩晕置位方）未溯——候选下一问。

### 残余（下一轮探针队列）

① `FUN_6f6607d0`（弹下一条+队数组 32 上限候选）；② 662bf0 param_2 实参的
assembly 级复核（wrapper 反汇编）；③ 订单对象两类构造器的 kind id 差异表；
④ `+0x5c` 闸位的置位方（打断面）。配方已验证可复制（本轮 5 次 CLI 反编译
零失败，~6 min/次）。

### 九问 REA 定点·第二轮（2026-11-08 续——队列分刀2窗；残余①③④追击）

- **残余①收口（负结果）**：`FUN_6f6607d0` = **CEvent 泵**（挂起事件循环发射，
  非弹栈）——弹栈机制另有其处，已在收尾函数找到（下条）。
- **弹栈机制找到（`+0x198`=排队计数语义坐实）**：`FUN_6f66b060`（订单收尾
  共享函数——头半与提交点 65d4b0 同构的 3-kind 分派）尾部：
  `unit+0x5c 闸清 ∧ unit+0x198 > 0 ∧ param_2==0 → FUN_6f674540(order,1,1)`
  ——**令完成提交后队非空即执行下一条**，经典 pop-next。+0x198 的
  「排队令计数」语义由此获得行为侧佐证。
- **#1 队深 32：两轮未达**——分派/入队/执行/提交/收尾五层均无 32 常量
  （501 计数器已排除）。新假设：**队列容器为链表（无固定 32 上限）**，
  32 或在输入层（w3g 动作/客户端 shift 面板）而非引擎单位态。`+0x198`
  的写点已定位 9 个宿主函数（Python disp32 扫描：`66b060/66b600/66c930/
  66f310/6717c0/678d60/682460` 族），增量写点在其一（6f66c930 为巨型订单
  准备状态机，读面成本高未入）——归下一轮。
- **残余更新**：param_2 assembly 复核未做（`rea decompile` 面只出伪码——
  汇编级需另令核，记配方缺口）；kind id 差异表未入（低优先）。
