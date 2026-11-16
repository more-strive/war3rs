# VariableEvent 源侧消费刀计划（dev-variable-events-e0242，2026-11-16）

## 目标

把 E-0242 已闭合的 VariableEvent（变量事件）串数组写监视接入 `StreamVm` 真实写入路径（opcode 0x12），
实现订阅匹配、六键比较、二段事件产生，并在最小边界复用既有触发器分发实现（`trigger_events::dispatch`）。

## 目标身份与查库

- Game.dll sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（本机实测复核一致）。
- 查库：`docs/evidence/e0242.md` + 主摘要 `evidence/summaries/parallel-ev-statesource-20261116_master.txt` +
  raw 复核（b-write-emit：回调B `FUN_6f269860` asm 全文/名查 `FUN_6f26b810` asm；a-subscribe batch：
  notify `FUN_6f25f8b0` 伪码；d-compare：转发壳 `FUN_6f25A100`；e-cmpcore：比较核 `FUN_6f1e0540` 伪码；
  zeroscan：解释器 0x28a0 前置/后置站 asm 窗）。E-0211 增补O（0x12 a/b 倒置勘误+惰性存储）与
  E-0239 勘误（boolexpr 类型域——与本刀写监视面无交集）已复核。零新 REA job。

## 证据契约（E-0242，体级锚）

1. **注册**（`TriggerRegisterVariableEvent` 0x6f1fa350，native 190 `(Htrigger;SHlimitop;R)Hevent;`）：
   ①型门 FUN_6f1d1410（句柄→CTriggerWar3）→填充 FUN_6f25d0f0：[obj+0x34]=limitop+0x80101、
   [obj+0x38]=FloatMini(limit)→FUN_6f26c4c0(串文,0x80268,this) 名注册（名节点单例、同串多次注册订阅并列桶内）。
   native 体无枚举门（对象参数族）——limitop 越域不拒注册（比较核 switch 无 default→恒 0）。
2. **写侧**（解释器 FUN_6f7f1a20 case 0x12，a=索引槽/b=值槽——增补O 勘误）：
   值变化（旧值≠新值）∧元素型==0xc（串）时——**前置（存前）回调B(ECX=旧串值, EDX=1)**→
   存储（FUN_6f7f1470 惰性生长+FUN_6f7ec6c0 写入）→**后置（存后）回调B(ECX=新串值, EDX=0)**。
   case 0x11（标量写）只调回调A（句柄计数域）——**标量写不激发 VariableEvent（负观察）**。
   前置站 0x6F7F1E9C/后置站 0x6F7F1F03（zeroscan asm 窗）；回调经 [Instance+0x28a0]（安装体 FUN_6f7e38e0）。
3. **回调B** FUN_6f269860（asm 定谳）：域=*cookie→名查 FUN_6f26b810（**按串值内容** Ordinal_590 哈希+
   Ordinal_509 比名）→命中→[域+0x254]=值(1=旧串替换出/0=新串写入)/[域+0x24c]=0x80268→evt=域+0x244
   →名节点事件源槽4→槽5→FUN_6f056340(0x80268) 桶分发→名节点桶内各订阅对象槽3 notify；miss=零通知。
4. **notify/比较/二段**（FUN_6f25f8b0 伪码定谳）：键门 [evt+8]==0x80268→槽30 比较（转发壳 FUN_6f25A100→
   比较核 FUN_6f1e0540([obj+0x34])：0x80101 值<limit（≤∧≠）/0x80102 值≤limit/0x80103 |值−limit|<
   ε₂ₑ₋₇/0x80104 limit≤值/0x80105 limit<值（≤∧≠）/0x80106 |值−limit|≥ε₀.₀₀₁；ε₂ₑ₋₇=DAT_6fb59468
   =0x3456BF95=2.0000000233721948e-07、ε₀.₀₀₁=DAT_6fb59398=0x3A83126F=0.0010000000474974513——
   双 f32 位型钉值）→真→栈构 CEvent{键 0x80202}→槽4→槽5→FUN_6f056340(0x80202) 二段分发→
   订阅对象自身桶 0x80202 内 trigger→CTriggerWar3 槽3 分发站 FUN_6f27b0b0→FUN_6f27c020 fire。
   值 1/0 以浮点 0.0/1.0 入比较（§9 验收口径：0<0.5 真 fire/1<0.5 假不 fire）。
5. **分发**：复用 `trigger_events::dispatch(host, trigger, 0x80202, source_valid=true, EvalInput::Real)`
   （tick_exec 族1 fire 同口径）+ `TriggerHost::push_actions_for_fire`/`pop_pending_action_entry` 动作环。

## 实现范围（文件白名单内）

- 新增 `crates/war3/src/script_runtime/variable_events.rs`：`compare`（六键核）+`VariableEventRegistry`
  （注册：型门+limitop+0x80101 键+FloatMini limit+名节点单例订阅并列）+`notify_string_write`
  （内容名查→逐订阅比较→二段 0x80202→`trigger_events::dispatch`）。
- `stream_vm.rs`：`NativeBridge` 新增默认方法 `on_string_array_write(text, replaced_out)`（默认空=
  既有桥零改兼容）；0x12 臂加监视门（类型门=声明型==STRING ∧ 值变化门=旧≠新）+前置(1)/后置(0)回调转发；
  存储路径原样。0x11 臂不加监视（负观察）。
- `script_runtime.rs`：仅加 `pub mod variable_events;`。
- 测试 `tests/variable_events_e0242.rs`：真实 opcode（编译→装载→StreamVm）驱动前后通知；分发边界集成。

## 验收输入与预期

| 输入 | 预期 |
| --- | --- |
| 注册 `(trig,"W",LESS_THAN=0,0.5)`；`set arr[0]="W"`（旧空） | 后置监视（值0）→0<0.5 真→dispatch Fired→动作入环→VM 真执行；**无前置**（旧值 0=null 名查面未取证，跳过=沿留） |
| 接 `set arr[0]="X"`（旧="W"） | 前置监视（值1，text="W"）先于后置（值0，text="X"）；1<0.5 假→零二段；"X" 无订阅→零二段 |
| 同值再写 `set arr[0]="W"`（旧="W"） | 值变化门挡→零监视调用 |
| `set iarr[0]=7`（整数数组） | 类型门挡→零监视调用 |
| 标量 `set s="W"`（0x11） | 负观察：零监视调用 |
| 局部串数组 `set larr[1]="W"` | 同臂监视（局部/全局双查同门）→后置命中 |
| 六键比较（含 ε 边界） | 0x80103：|Δ|<ε₂ₑ₋₇ 逐位边界（次小浮点=真/位同 ε=假）；0x80106：|Δ|≥ε₀.₀₀₁（位同=真/半阈=假）；余四键真值表 |
| 注册型门（非触发器句柄） | `TriggerNotResolved` |
| 同名二次注册 | 名节点单例、订阅并列（subscriptions_for("W")==2） |

## 边界与未接线部分（本刀不做）

- GameStateEvent 再分发键张力（E-0242 未决②）与 listener 跨越通知——不实现其自动激发。
- 注销 thunk FUN_6f26e8b0 caller/析构链（未决⑤）、boolexpr 子树求值（P②）——不补。
- tick_exec/vm_exec/trigger_host/trigger_events/世界帧/客户端入口零修改；TickExecCore 经默认方法继承空监视
  （其接线归后续窗口）。Hevent 句柄铸造面（FUN_6f2651d0/CGameState+0x1a4）不在本刀。
- 旧值 0（元素缺席=引擎 null）的前置名查行为未取证→产品跳过前置通知（沿留注记）。
- 载体域 CGameState+0x244/+0x24c/+0x254 以参数直供承载（域持久面无第二消费方——会话重建
  FUN_6f26ce70 清名表已在档），不另造域对象/通用观察者框架。

## 未决项

- U-VE-1：引擎回调B 对 ECX=0（null 旧串，数组首写前置站）的名查行为未逐——产品跳过该前置通知。
- U-VE-2：值→浮点转换站点（槽30 调用链 asm）未逐——按 §9 验收口径以 0.0/1.0 入比较。
- U-VE-3：注册侧 varName 为运行期串堆 id 时桥无法解析（本刀测试桥只解析字面量域）——真实接线归消费窗口。
- U-VE-4：intern 跨域同内容异 id（字面量 symref id vs 串堆 id）在值变化门上可能产生引擎不存在的伪变化
  ——沿增补R intern 不变量注记，未实证。

## 验证（实际输出回填，2026-11-16）

- `cargo check -p war3 --lib`：Finished，零错零警（lib 面）。
- `cargo test -p war3 --test variable_events_e0242`：**4 passed; 0 failed**
  （主链 fire+动作环真执行/三负观察+局部数组/六键+双 ε 位级边界/注册门+单例+miss）。
- `cargo test -p war3 --lib script_runtime::stream_vm`：0 filtered（该路径无 lib 单测，
  套件绿——stream_vm 行为面在集成套件）。
- 同域回归（触及文件 stream_vm 的 0x12 改动面，非全仓）：`jass_stream_e0211` **19/19**、
  `jass_vm_exec_e0211` **7/7**。
- `rustfmt --edition 2021` 四触及文件 clean。
- 验收表逐行落测：首写仅后置值 0（watch_log 断言）+fire+动作真执行（fired_count=1）；
  替换轮前置值 1（text="W"）先于后置值 0（text="X"）且零新二段；同值/整数数组/标量零监视；
  局部数组同臂命中；0x80103 位级边界（ε 次小浮点真/位同假）、0x80106 位同阈值真/半阈假；
  型门拒+名节点单例订阅并列+越域 limitop 恒 0+miss 名零通知。
