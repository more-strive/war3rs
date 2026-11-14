# 输入与命令域窗口：输入事件→镜头/命令队列可审计模型（2026-11-14，写码窗，纯消费零新 REA job）

## 目标

把既有 Win32 输入回调/预滤（`window::input_wndproc`/`window::pump`）、`game_input`、
`camstate`、`netcmd` 组织成一条可审计的「输入事件→镜头/命令队列」链，供后续
TickRuntime 消费（`WorldTickHost::command_chain_step`/`command_pump` 的供给侧）。
只做事件与命令**数据模型**：零单位行为、零世界推进。

## 基线核对

- 目标哈希（开工首动复算）：War3.exe `487622df…e0f2` / Game.dll `e04d1716…0c3a`，
  与 `docs/EVIDENCE.md` 基准身份一致。
- 开工基=`2f34c247`；共享树他窗在途=`crates/war3/src/lib.rs`（装配班注册
  tick_runtime/world_events/runtime_host）与 `.zcode/plans/plan-mpq-baseline-20261114.md`
  ——**本窗不碰、不代提交**。

## 证据清单（先查库，全部命中在库，不投新 job）

| E-ID | 本刀取用 |
|---|---|
| E-0174 D7 | 引擎输入回调 FUN_6f153710 逐消息表：键盘四消息入队字段 `lParam&0xffff`、WM_ACTIVATE→按键掩码清零+入队 (0,0,0)、WM_ACTIVATEAPP→空闲门 DAT_6fb673ec=wParam（**无环记录**）、WM_CAPTURECHANGED 守卫、鼠标八键掩码门、环形压入体 FUN_6f153650（满环覆盖最旧） |
| E-0117 ②④ | 环形队列 16 槽 FIFO（读游标/填充界）；修饰键探针 FUN_6f14d8b0（which→VK {0x11,0x10,0x12}→GetKeyState&0xf000）=**消费期活读**，非事件流镜像 |
| E-0094 ④ | 激活链 press→release→click、激活门 flags 0x40/type 集、键面只收已证 TAB/RETURN/SPACE/ESC |
| E-0101 ⑥ | 鼠标点击不走 hwnd 解析器——鼠标面无会话命令 |
| E-0213 面②③④ | 切换钮 `CMP [this+0x170],0` 二选一、平移三门链（在局→未暂停→使能）、发送门 FUN_6f30f1b0 raw 形 |
| E-0210 ②④+刀G | 发送原语 FUN_6f30f1b0（turn 门/0x400 上限/缓冲追加）、泵实时门、default=静默记录边界重同步、FUN_6f310c80 回合计量（槽 0→[env+0x1c68]+=1；返回值=消费字节数→玩家域 +0x284 累加；mode!=0→+0x2258=×7+消费>>3）、泵 param_2=槽位透传 {0, env+0x610} |
| E-0219 ①②+d16 | 记录链 [env+0xf40] 记录 {+8 数据,+0xc 长,+0x14 slot,+0x15 泵旗标}、slot>0x3f 归一 0x32、外层帧 `[子码][N u16][载荷]`、批次 `[发送者键][len u16][命令流]`、0x1e→mode 0 / 0x1f→mode 1 |
| E-0231 D | turn 环 `while 0x18<[env+0x2250]`：FUN_6f310f20 补 [env+0x284] 至 ≥0x19 → 扣 0x19/0x19；暂停门只阻预算累加，实际冻结=命令缓冲枯竭 |

## 证据契约（写码前定）

1. **按下/释放/重复**：环记录键盘族 msg∈{0x100,0x104}=按下类、{0x101,0x105}=释放类；
   重复=按下类且 `lParam&0xffff`（公开 SDK=重复计数）>1。**引擎对该计数字段的消费未证**
   （e0174 未决②同族）——分类=公开 SDK 契约面，显式标注。VK 不在环记录内（未决②）
   ⇒ 由宿主供给。激活语义沿 `GameInputPump` 既有模型（重复不构成新激活）。
2. **修饰键**：键码门 VK_SHIFT→0/CTRL→1/ALT→2、F4→0x303 探针路；修饰键态=探针活读
   （宿主读数承载），不建事件流镜像冒充原版。
3. **焦点失活**：已证效果仅三项——WM_ACTIVATE 清鼠标按键掩码+入队、WM_ACTIVATEAPP
   写空闲门、WM_CAPTURECHANGED（守卫==0）清掩码+入队。**键盘按下态清除写方未证**
   ⇒ 模型不清键盘镜像，显式登记「未证沿留」；WM_ACTIVATE 记录不承载方向（wParam 未入队）。
4. **暂停门**：平移=三门链（既有）；命令=泵实时门 {0x01,0x02,0x06} 惰门 [env+0x2a8]
   （`CommandPump::admit` 既有）+ 发送门 raw 形（`camstate::send_gate_proceeds`，方向
   勘误候选仍归 camstate 归属窗，本刀只消费 raw 形并注记）。
5. **队列顺序**：环=FIFO 16 深（满环丢最旧）；出站缓冲=追加序；记录链=链表序；
   批内=流序；补给环=`缓冲<25 则步进` 直至枯竭。
6. **命令缓冲信用**：单步信用=该记录的泵消费字节数（FUN_6f310c80 返回值→玩家域
   +0x284 累加；槽 0 记录域=env+0x284=时钟泵命令缓冲，E-0231 别名定谳）。**非槽 0
   记录不入本机缓冲**。FUN_6f310f20 单次调用装载/步进的记录数未证（e0219 u5）⇒
   模型以「一步一记录」承载并注记。
7. **未证不实现**：+0x225c 冲销式/+0x2e0 预算式（公式未在档）、单机环回接线
   （出站缓冲→记录链）、鼠标→命令面、单位命令族输入起源——一律结构化
   Unsupported/显式宿主调用，不写猜测。

## 实现范围（允许文件）

- `crates/war3/src/netcmd.rs`（+`pub mod chain`）、`crates/war3/src/netcmd/chain.rs`（新）：
  出站缓冲 `CommandOutbox`（发送门+0x400 上限+序号+来源+拒绝原因）、记录链
  `CommandRecordChain`（FIFO+泵接线+回合计量+信用+journal）。
- `crates/war3/src/game_input.rs`（+两子模块声明）、`game_input/source.rs`（新：输入来源
  域+环记录/winit 归一化）、`game_input/queue.rs`（新：`InputCommandBus` 总线+镜头暂存队列）。
- `crates/war3/tests/input_cmdqueue_e0174_e0210_e0219.rs`（新专项套件）。
- 证据详情消费注记：`docs/evidence/e0174.md`、`e0210.md`（档尾追加）。
- **不动**：`camstate.rs`（常量已齐，零改动）、`tick_runtime`/`runtime_host`/`world_*`/
  terrain/JASS、`lib.rs`、`docs/EVIDENCE.md`/`TRACKS.md`（共享索引不在允许清单）、
  `InputEvent`/`CommandRecord`/`GameInputPump` 既有公开形状（runtime_host 与
  game_host_chain 套件在用）。

## 验收输入/预期

| # | 输入 | 预期 |
|---|---|---|
| 1 | 环记录 0x100 重复计数 1 / 3、0x101、0x104/0x105 | Press / Repeat / Release；系统键同族 |
| 2 | VK 0x10/0x11/0x12/0x73 过键码门 | 0/1/2/0x303；探针 which→VK 对合 `pump::modifier_vk` |
| 3 | 真 wndproc 喂 WM_ACTIVATE（掩码非零） | 掩码清零+环记录归一为 FocusChange（方向未承载）；键盘镜像不动 |
| 4 | 环压 18 条 | 仅余最新 15 条且保序（满环丢最旧） |
| 5 | Enter 按下→释放经总线（发送门开） | 会话暂停旗翻转（既有）+出站缓冲得 1 条 0x01，seq/来源/路径在案 |
| 6 | 同上但 GAME_STATE≤2 / 槽不匹配 / 查询量 0 | 结构化拒绝三态，缓冲不增 |
| 7 | 出站累计越 0x400 | BudgetExceeded{已缓冲,上限,需求} |
| 8 | 未在表子码入队 | UnsupportedSubcode |
| 9 | 出站→帧记录→记录链→泵 | 批字节逐字节等于 `[键][len LE][流]`；fire 序=入队序 |
| 10 | 槽 0 记录两条（0x1e/0x1f） | 回合计数 +2；0x1f 折叠哈希=`fold_step`；信用=消费字节数 |
| 11 | 非槽 0 记录 | 回合计数不动、本机信用 0 |
| 12 | 流内缺席子码 | DefaultExit 透传+消费字节数含该子码字节 |
| 13 | 封锁许可位置位泵 Pause | Suppressed(RealtimeGate) 记录在 journal |
| 14 | 补给环（缓冲<25 步进） | 步数与枯竭点可复算；枯竭=None |
| 15 | 平移 tick 经总线 / 暂停态 | 入镜头暂存队列保序 / 冻结不入队 |
| 16 | winit 来源键 | 来源标记 Winit，语义同 Host/Win32（不另立行为） |
| 17 | 未知键/未知输入族/鼠标面 | 结构化拒绝且不入任何队列 |

## 未决项（沿留，不猜）

- U1 引擎对键盘环记录 `lParam&0xffff` 字段的消费语义（重复计数读法=公开 SDK 契约面）。
- U2 焦点失活对键盘按下态的原版处置（无清除写方在证）。
- U3 出站缓冲→记录链的单机环回接线（本刀=宿主显式调用装配）。
- U4 FUN_6f310c80 的 +0x225c 冲销式、+0x2e0 预算耗尽式、本机回合收尾带四体语义。
- U5 FUN_6f310f20 单次调用步进的记录数（e0219 u5/u7 同族）。
- U6 发送门 `+0x278>2` 方向勘误候选（归 camstate 归属窗，本刀消费 raw 形）。
- U7 镜头平移原版即时施加（无排队在证）——镜头暂存队列=消费暂存面，非原版断言。

## 验证结果（收刀回填）

- 目标哈希开工复算吻合（War3.exe `487622df…`/Game.dll `e04d1716…`）。
- 专项：`cargo test --test input_cmdqueue_e0174_e0210_e0219` **18/18**（验收表
  #1..#17 全覆盖+截断批次静默容忍+契约锚）。
- 定向回归：game_input_e0094_e0213 **23/23**、window_input_wndproc_e0174
  **15/15**、netcmd_e0210 **10/10**；`cargo check -p war3 --all-targets` 零错
  （余警=在档基线族，本刀文件零警）；rustfmt 触及五文件 clean。
- 全量（共享树 `cargo test --workspace --no-fail-fast`，真码落盘 101）：**167 套件
  ok / 4 红套件**，逐套归属甄别零可归本刀：
  - `baseline_corpus_audit_e0130`：在档语料漂移白名单（36→33，归 E-0130
    重登记循环，勿抢改）；
  - `evidence_index_format`「列内容_开发增补单段上限」：E-0229 开发列 56 字
    超 45——`docs/EVIDENCE.md` 无工作树改动=HEAD 在档红（该行最近写入=
    对象接入/实体实例化窗族 2026-11-14 更新，归属该窗登记债，不代修）；
  - `render_e0135`×3 与 `game_host_chain_e0212_e0209`×2：WARP
    `AdapterUnavailable` 环境红（本机 d3d10warp.dll 不在档路径；terrain 窗
    908d13c1 提交信息同口径对账=「WARP 配方转绿 render_e0135×3+
    game_host_chain×2」）。
- 基线漂移注记：开工基 `2f34c247` → 落库前 HEAD `4d212202`（他窗三笔：
  E-0211 K④/E-0229 doo/E-0212 terrain GPU）；HEAD 移动后四套件复跑仍全绿。
  他窗在途（不碰不代提交）：`docs/evidence/e0212.md`（terrain 窗回填）。

## 登记与落位

- 落码：`crates/war3/src/netcmd/chain.rs`（新）+`netcmd.rs` 注册行+头注；
  `crates/war3/src/game_input/{source,queue}.rs`（新）+`game_input.rs` 注册与
  re-export；`camstate.rs` 零改动（常量已齐）。
- 测试：`crates/war3/tests/input_cmdqueue_e0174_e0210_e0219.rs`（新）。
- 证据详情消费注记：`docs/evidence/e0174.md`、`docs/evidence/e0210.md` 档尾。
- 不动：tick_runtime/runtime_host/world_*/terrain/JASS、lib.rs、EVIDENCE/
  TRACKS 索引、InputEvent/CommandRecord/GameInputPump 公开形状。

