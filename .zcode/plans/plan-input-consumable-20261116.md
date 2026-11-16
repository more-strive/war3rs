# 输入与命令域窗口：输入接入可消费命令队列（2026-11-16，写码窗，纯消费零新 REA job）

## 目标

在 028a8f40（netcmd::chain + game_input source/queue 总线）基础上，把已有窗口输入
（Win32 环/winit）、GameInput、Camera、NetCmd 接成**可消费**命令队列：

1. 输入事件带时间戳、来源、序号（总线级审计三元组）；
2. 按下/释放/重复/修饰键/焦点失活五类可区分（修饰键=探针活读语义，焦点失活=专线分类）；
3. 命令进入 `InputCommandBus`（既有面零改动，新增带戳入口）；
4. **GameTick 可读取但不执行无证单位行为**（只读消费面：镜头 FIFO 取走+出站快照+
   单位族 0x10..=0x1e 只登记不执行）；
5. 暂停门、命令信用、队列顺序、失败面全可审计；
6. 未知命令保持 Unsupported。

每刀至少一条可验证「输入→命令队列」路径（验收表逐条对应）。

## 基线核对

- 开工首动复算目标哈希：War3.exe / Game.dll 与 `docs/EVIDENCE.md` 基准一致
  （收刀回填实际值）。
- 开工基=HEAD `523ac715`；共享树他窗在途=`docs/evidence/e0212.md`（对象/实体窗
  登记债）——本窗不碰、不代提交。
- 冻结面甄别（查库结论）：`SourcedInput`/`InputCommandBus::feed`/`BusLedgerRow`
  既有变体被 `world_entry.rs`（禁改）与 world_entry_e0231/entry_cmdqueue_e0231 套件
  在用——扩展一律纯增量（新结构/新方法/新枚举变体；既有形状与语义零改动）。
  `InputEvent`/`CommandRecord`/`GameInputPump` 被 runtime_host 在用（同前刀口径）。

## 证据清单（先查库，全部命中在库，不投新 job）

| E-ID | 本刀取用 |
|---|---|
| E-0174 D7 | 引擎输入回调逐消息表（键盘四消息/WM_ACTIVATE 掩码清+入队 (0,0,0)/WM_ACTIVATEAPP 空闲门写〔无环记录〕/WM_CAPTURECHANGED 守卫/鼠标八键）；环记录五字段（+0/+4=ECX/EDX 载 hwnd/msg，+8/+0xC/+0x10=三栈参）——**无时间戳域在档** |
| E-0117 ②④ | 环 FIFO 16 槽；修饰键探针 FUN_6f14d8b0 两段体（which→VK {0x11,0x10,0x12}→GetKeyState&0xf000，`window::pump::modifier_vk/modifier_state` 单一源）=消费期活读，非事件流镜像 |
| E-0094 ④ | 激活链 press→release→click；激活门 flags 0x40/type 集；键面只收已证 |
| E-0101 ⑥ | 鼠标点击不走 hwnd 解析器——鼠标面无会话命令 |
| E-0210 表1+④+刀G | 70 码全表（单位操作族 0x10..=0x1e 行 0x10-0x1e 全为单位域）；发送门 raw 三条件；FUN_6f310c80 回合计量（槽 0→[env+0x1c68]+=1；消费字节→玩家域 +0x284） |
| E-0213 面②③④ | 切换钮 CMP [this+0x170],0 二选一；平移三门链；发送门 raw 形（U6 勘误候选归 camstate 窗，只消费） |
| E-0219 ①② | 记录链帧/批次文法（既有 flush 装配，本刀不重复实现） |
| E-0231 D | turn 环补给；命令缓冲信用=槽 0 玩家域 +0x284（env+0x284 别名定谳） |

## 证据契约（写码前定）

1. **时间戳**：原版环记录五字段无时间戳域在档（E-0174 D7/E-0117 ②字段清单）⇒
   输入时间戳=**宿主供给的模型面审计字段**（`ts_ms: i32`，沿 worldclock
   `advance(ts_ms)` 帧驱动时间戳口径），不冒充引擎读数，不用于门序判定。
2. **输入序号**：总线级单调输入序号（1 起，每带戳喂入 +1）；与泵
   `CommandRecord.seq`（既有，每 feed +1）分立计数，行内互链（`pump_seq`）。
   出站缓冲逐命令序号=审计面（前刀注记：原版发送侧无逐命令序号域在档）。
3. **修饰键**：E-0117 ④ 修饰键态=探针消费期活读 ⇒ (a) 每条带戳输入附
   `ModifierSnapshot`（ctrl/shift/alt，宿主供给 GetKeyState 读数，bool 化经
   `modifier_state` 单一源）；(b) 探针读数本身作为 `ModifierProbe` 类输入可喂入
   （只登记不入队）。**不建事件流镜像、不参激活门判定**（无证据修饰键门激活链）。
4. **焦点失活**：已证效果三项（E-0174 D7=FOCUS_LOSS_EFFECTS）；键盘按下态清除
   写方未证（U2）⇒ 带戳分类 `FocusLoss` 专线审计行记录
   `keyboard_mirror_cleared=false` + U2 注记；**泵键盘镜像不动**（可验证：
   press→focus loss→release 激活链仍完成）。
5. **GameTick 只读面**：`tick_read()` 只做数据面——镜头暂存队列 FIFO 取走
   （drain 语义，幂等=二读空）、出站缓冲只读快照（**不取走**——flush_frame
   环回装配归宿主=U3 口径）、单位操作族（0x10..=0x1e，E-0210 表1 行域）出站条目
   只登记 `unexecuted_unit_orders` 不执行（输入起源未证=前刀边界 3 沿留）。
   信用审计锚=`ChainMetering::credit_of`（chain 在 world_entry 持有，本面只提供
   只读取数，不并轨）。
6. **暂停门/顺序**：`tick_read` 记录 `session_paused`（平移冻结锚①/实时门语境，
   只读不改门）；`order_ok`=出站 seq 严格单调 ∧ 取走 pans seq 严格单调。
   失败面=既有结构化拒绝（OutboxReject/InputReject/SuppressReason）+ 带戳行
   disposition 单一源派生自 ledger 末行（不复制判定逻辑）。
7. **Unsupported**：未知输入族/键面/子码维持既有结构化拒绝
   （`Family::UnknownInput`/`KeyFaceUnrouted`/`UnsupportedSubcode`），tick 面
   计数透出，不升级不吞并。

## 实现范围（允许文件）

- `crates/war3/src/game_input/source.rs`：`ModifierSnapshot`（probe 构造，
  `modifier_state` 单一源）、`StampedInput`、`InputClass`（含
  `ModifierProbe{which,vk,down}`/`FocusLoss` 分类）。
- `crates/war3/src/game_input/queue.rs`：`StampedAuditRow`/`StampDisposition`、
  `InputCommandBus::feed_stamped`/`feed_normalized`（内部经既有 `feed` 单一链）、
  `stamp_journal()`；`TickCommandRead`/`UnsupportedRead` + `tick_read()` +
  `BusLedgerRow::TickRead` 新变体（既有变体零改动）。
- `crates/war3/src/netcmd/tables.rs`：`UNIT_ORDER_BAND`/`is_unit_order`
  （0x10..=0x1e，E-0210 表1）。
- `crates/war3/src/netcmd/chain.rs`：`ChainMetering::credit_of(slot)` 只读面。
- `crates/war3/tests/input_stamped_tickread_e0174_e0231.rs`（新专项）。
- `game_input.rs` re-export 增量行；**camstate.rs 零改动**（常量已齐）；
  **不动**：runtime_host/world_entry/frame_driver/tick_runtime、lib.rs、
  docs/EVIDENCE.md 与 docs/evidence/*（本刀无登记权限，消费注记全部落本台账）、
  既有 InputEvent/SourcedInput/feed/GameInputPump 公开形状。

## 验收输入/预期

| # | 输入 | 预期 |
|---|---|---|
| 1 | 三条带戳输入（win32 键/pan/回车）经 feed_stamped | stamp_journal seq 1,2,3 严格单调；ts/origin/修饰快照逐行在案；pump_seq 互链 |
| 2 | ModifierSnapshot::probe(0x8000,0,1) | ctrl=true/shift=false/alt=false（经 modifier_state 单一源，非独立判定） |
| 3 | feed_normalized 环记录 WM_ACTIVATE | class=FocusLoss、disposition=FocusEffects{cleared:false}+U2 注记；**镜像不动的可验证路径**：press→focus loss→release 仍完成暂停 submit |
| 4 | FocusApp/CaptureLost 归一 | 同 FocusLoss 类（三消息族一类） |
| 5 | ModifierProbe 读数喂入 | class=ModifierProbe{which,vk,down} 只登记，不入任何队列 |
| 6 | win32 环键 press→release（发送门开） | 出站条目 origin="win32-ring"；带戳行 disposition=CommandOutbound；**全链路径=本刀可验证路径①** |
| 7 | 两次 pan→tick_read→再 tick_read | 首读 pans FIFO（seq 升序）二读空；tick_index 1→2；outbound_pending 只读不取走（flush 仍可得） |
| 8 | 宿主直装 0x10（单位族，门开） | tick_read unexecuted_unit_orders=[(seq,0x10)]——只登记；无执行 API（结构面） |
| 9 | 暂停态 tick_read | session_paused=true 入审计；读取不被门阻（读≠执行） |
| 10 | 未知键/未知输入族/未知子码 | Family::UnknownInput/KeyFaceUnrouted/UnsupportedSubcode 维持；tick 面 unsupported 计数透出 |
| 11 | 槽 0 记录两条步进 / 槽 3 记录 | credit_of(0)=消费和；credit_of(3) 分槽；空槽=0（信用只读面） |
| 12 | ledger 末行 | TickRead{tick_index,pans_drained,outbound_pending} 新行不破坏既有 17 项验收（input_cmdqueue 复跑全绿） |

## 未决项（沿留，不猜）

- U1..U7 全沿留（前刀台账 plan-input-cmdqueue-20261114.md）；本刀新增注记：
  - 时间戳=模型面审计字段（原版环记录无时间戳域在档）——若后续取证发现引擎
    输入回调带时间读点，须回本面改注记。
  - tick_read 的镜头取走=U7 同族（消费暂存面，非原版断言）。

## 验证结果（收刀回填）

- 目标哈希开工复算吻合：War3.exe `487622df…e0f2` / Game.dll `e04d1716…0c3a`
  （与 EVIDENCE.md 基准逐字对合）。
- **验证环境=冻结 worktree 单变量**（HEAD `523ac715` + 仅本刀 5 src+1 test；
  隔离 `target-frozen`；testdata 经 Junction 只读挂载，拆树前 PowerShell 先删
  Junction——语料完好复核通过）。原因：共享树 he 窗在途（render/frame_driver/
  entity/game-client 四计划 + lib.rs/render/* 等改动）当轮把 lib 编译挡在
  frame3d/model3d（非本刀允许文件，不修不代提交）；冻结树=HEAD 干净基+本刀
  单变量，归属甄别零歧义。
- 专项：`input_stamped_tickread_e0174_e0231` **11/11**（验收表 #1..#12 全
  覆盖：带戳三元组单调+互链/修饰键探针单一源交叉/焦点失活专线+U2 镜像不动
  可验证路径/FocusApp·CaptureLost 同类/探针只登记/**Win32 环记录→归一→带戳
  →出站全链**（origin="win32-ring"）/tick FIFO 取走·幂等·出站快照不取走·
  flush 仍可装配/暂停门审计+顺序核对/单位族 0x10 只登记不执行/Unsupported
  三态维持+计数透出/信用 credit_of 分槽）。
- 定向回归（同冻结树）：input_cmdqueue_e0174_e0210_e0219 **18/18**、
  game_input_e0094_e0213 **23/23**、netcmd_e0210 **10/10**、
  window_input_wndproc_e0174 **15/15**、world_entry_e0231 **10/10**、
  entry_cmdqueue_e0231 **5/5**——`BusLedgerRow::TickRead` 新变体对既有
  非穷尽 match 零破坏。
- `cargo check -p war3 --all-targets`（冻结树）：零错；余警全为在档基线
  （render dead_code/window_cursor·glue_bnet 未用导入等），本刀六文件零警。
- rustfmt（edition 2021，触及文件）：六文件 clean。
- 全量：**未跑**——共享树 lib 当轮被他窗在途改动挡（frame3d E0596 等），
  全量不可运行；冻结树全量超出本刀验证口径（收班/验收级归收班窗）。沿留：
  他窗落库后收班窗补全量+归属甄别。
- 基线漂移：开工基 `523ac715`；落库时共享树他窗在途未落（本刀提交不含
  任何他窗文件——staged 清单硬校验）。
