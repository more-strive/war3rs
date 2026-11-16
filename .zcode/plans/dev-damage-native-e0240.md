# dev-damage-native-e0240：伤害 native 入口契约消费刀（2026-11-16）

## 目标

交付 UnitDamageTarget/UnitDamagePoint 两 native 的**可执行入口契约**：参数门、
解析失败短路序、flags 组合、damagetype 位掩码、WidgetDamageData 已证字段构造、
承伤调用形状与 Point 双域分派——全部按已登记证据落码；承伤数值管线/生命写入/
死亡处理/空间枚举/延迟激发**不在本刀**（窄宿主接口承接，归后续窗）。不再增加
Pending 战斗壳：本刀无 journal、无生命周期模型、无自动事件。

## 证据 ID 与依赖（先查库定谳：全部在库，零新 REA job）

- **E-0240**（直接消费；docs/evidence/e0240.md + 主摘要
  `evidence/summaries/parallel-ev-damage-20261116_master.txt` 自足 + 分班摘要
  _a-entries/_b-core/_d-defer + raw×12 全入库）：
  - 三入口体级+汇编（班A/B）：UnitDamageTarget 0x6f1fab70 / UnitDamagePoint
    0x6f1faa80；
  - WidgetDamageData 九域构造 FUN_6f685690（班B 体级）；
  - 即时域 FUN_6f6b19e0 / 延迟跳板 FUN_6f1df4d0→FUN_6f6b3250 / 延迟填充
    FUN_6f6b5b10 / 订阅 FUN_6f043700 键 0xd01c1 / 池标签 0x64646d67（班B/D）；
  - 语料 scripts\common.j 生效档（War3Patch.mpq，sha256 9cb04da1…）：
    两 native 参数名与**参数序原文**。
- **E-0211** 刀6/14 NATIVE_TABLE 行 546/547（签名注册面 `(Hunit;RRRRRBB
  Hattacktype;Hdamagetype;Hweapontype;)B` / `(Hunit;Hwidget;RBB…;)B`）+
  **增补T** Convert 恒等族（attacktype/damagetype/weapontype=整值恒等——
  枚举域即门值域，入口不解码枚举名）。
- 目标二进制核对：本机 Game.dll sha256
  `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`
  （开工实测一致；与 E-0240 登记目标同）。
- 明确**不作为证据**：entity_store 战斗子层、BattleTickDomain、
  world_runtime/combat_rules.rs（并行分立模型，无伤害机制证据地位）。

## 证据契约（写码前记录；oracle=raw 反编译/汇编，非实现表达式）

### 契约A：UnitDamageTarget 参数门与短路序（asm 0x6f1fab70 序钉死）

1. 单位解析 FUN_6f1d1550（句柄输入）失败 → 返 0，**widget 解析不被调**；
2. widget 解析 FUN_6f1d17d0 失败 → 返 0；
3. damagetype 无符域 [0,0x80000000]（CMP 0x80000000 JA，asm 0x6f1fab9c）；
4. attacktype 域 0..7（CMP 7 JA，asm 0x6f1faba4）；
5. weapontype 域 0..24（CMP 0x18 JA，asm 0x6f1fabb2）；
6. 任一门失败 → 返 0 且零承伤调用；全部通过 → 恒返 1（无中段拒绝；
   域结果零耦合——asm 0x6f1fabfd MOV EAX,1 紧随 vt 调用）。
7. 类型门三 CMP 之间无副作用——三门相互先后**入口级不可观测**，不造测试。

### 契约B：Target 分派形状

- flags=(attack?0x100:0)|(ranged?1:0)（CMOVNZ/OR，asm 0x6f1fabb7..ce）；
- dt 位掩码=1<<(damagetype&31)（MOV EAX,1; SHL EAX,CL，asm 0x6f1fabd1..d6；
  x86 32 位移位计数屏蔽=低 5 位）；
- WidgetDamageData（FUN_6f685690，9 dword）：+0x00 源对象/+0x04 weapontype/
  +0x0c flags/+0x10 amount（JASS real 指针形，构造器解引用）/+0x14 dt 位掩码/
  +0x18 0.0（DAT_6fbb81d4 八字节钉值 00000000）/+0x1c 0/+0x20 attacktype
  （构造器写 0、入口汇编后写覆写——两步合一，域序在档）；
  **+0x08 构造器与调用方均不写（栈未初始化域）——未闭合不承载，不猜零值**；
- 承伤调用=目标 vt+0x120 四实参：out 指针（入口预写 dword 0x100=位型
  0x00000100，**非 256.0f**）+结构指针+attack 旗 0+float 0.0。

### 契约C：UnitDamagePoint 参数序与双域分岔

- 参数序=common.j 原文：(whichUnit, delay, radius, x, y, amount, attack,
  ranged, attackType, damageType, weaponType)——**无 widget 解析**；
- 门序=单位解析→damagetype→attacktype→weapontype（asm 0x6f1faa8a..b8）；
- 分岔=delay：COMISS XMM0(0.0),[delay]+JC（asm 0x6f1faad4..e5）——
  delay≤0.0（含 -0.0/-∞：CF=0）→即时域 FUN_6f6b19e0；delay>0.0（CF=1）
  **或 NaN（unordered 置 ZF=PF=CF=1）**→延迟域 FUN_6f1df4d0；
- 即时域注入形状：ECX/EDX=(x,y) 点对+&{radius,amount} 对（count=1）+
  dt 位掩码/flags/attacktype+0xfdd1f00e+单位+-1+过滤器 null+0+1+0；
- 延迟域注入形状：ECX=delay/EDX=x+y_ptr/radius_ptr/amount_ptr+dt/flags/
  attacktype+0xfdd1f00e+单位+-1+0（域内=池标签 0x64646d67+FUN_6f6b5b10
  填充+FUN_6f043700(…,0xd01c1,…) 订阅入队——域体未证，宿主承接）；
- 成功恒返 1。

### 宿主接缝（架构要求）

`DamageHost` 窄 trait 四面：单位解析/widget 解析/承伤调用/即时范围处理/延迟
排程——依赖显式传入（`&mut dyn DamageHost`），trait 无默认实现（无默认成功
面）；两域 void 返回镜像原版 void 域；承伤槽已证输出（out 终值+实际应用值）
以回执结构透出，入口零消费。未知 HP/护甲表/运行期初值不以静态零值代替；
不自动把 HP≤0 转成死亡事件。

## 验收输入/预期（记录型宿主；预期全部源自 raw 钉值）

| # | 面 | 输入 | 预期（oracle 出处） |
|---|---|---|---|
| 1 | Target 门边界 | attacktype∈{0,7,8}；damagetype∈{0,0x80000000,0x80000001,0xFFFFFFFF}；weapontype∈{0,0x18,0x19} | 域内返 true+恰一次承伤；域外返 false+零承伤（CMP/JA 钉值） |
| 2 | Target 短路序 | unit 解析失败（widget 有效）；widget 失败；双有效 | unit 失败→log=[ResolveUnit]；widget 失败→log=[ResolveUnit,ResolveWidget]；成功→log=[ResolveUnit,ResolveWidget,Receive]（asm 解析先行序） |
| 3 | 解析先于类型门 | unit 失败+attacktype=8 | log=[ResolveUnit]（解析在 CMP 前）→false |
| 4 | flags 四组合 | (attack,ranged)∈{(F,F),(F,T),(T,F),(T,T)} | packet.flags∈{0,1,0x100,0x101}（CMOVNZ/OR） |
| 5 | dt&31 移位 | dt∈{0,1,5,31,32,33,0x80000000} | 位掩码∈{1,2,0x20,0x80000000,1,2,1}（SHL EAX,CL+x86 计数屏蔽） |
| 6 | packet 字段 | amount=-75.5（负值过门）/attack_type=3/weapon_type=2/dt=4 | 九域逐字段=契约B（+0x18=0.0/+0x1c=0/attack_flag=false/extra=0.0/out_init_bits=0x100） |
| 7 | 回执零耦合 | 宿主回执任意值 | 返 true 不变（asm MOV EAX,1） |
| 8 | Point 门+无 widget | 同#1 矩阵 | 同#1；log 恒无 ResolveWidget（common.j 无 widget 参） |
| 9 | delay 分支 | {0.0,-0.0,-1.0,-∞}→即时；{0.5,1.0,+∞,NaN}→延迟 | 恰一次对应域调用（COMISS+JC；NaN unordered→CF=1→延迟） |
| 10 | Point 请求形状 | delay=1,radius=2,x=3,y=4,amount=5 | 逐字段映射不串扰（参数序原文）+flags/dt/attacktype/source 同契约 |
| 11 | 锚钉值 | damage_va 表 | 0x6f1fab70/0x6f1faa80/0xfdd1f00e/0x64646d67/0xd01c1/0x120/0x100 与 raw 对合 |

## 实现范围

- 新增 `crates/war3/src/world_runtime/damage.rs`：damage_va 锚表 +
  UnitRef/WidgetRef + WidgetDamageData + ReceiveDamageCall/Outcome +
  ImmediateAreaRequest/DeferredAreaRequest + DamageHost trait +
  unit_damage_target/unit_damage_point 两入口；
- `crates/war3/src/world_runtime.rs` 仅加 `pub mod damage;` 声明；
- 新增 `crates/war3/tests/damage_native_e0240.rs`（记录型宿主+11 面）；
- `docs/evidence/e0240.md` 追加消费注记；
- 不改 combat_rules/entity_store/tick_consumers/tick_exec/vm_exec/
  trigger_host/movement/pathing/客户端入口；不注册 JASS 主桥。

## 未决项（明确后续范围，本刀不实现）

- 承伤数值管线（CUnit::ReceiveDamage 内部：免疫门/修正器链/护甲双模式/
  DamageBonus 表）与生命写入（治疗槽 vt+0x128 咽喉、stat+0x78 夹取）；
- 死亡处理（差报监听者域=E-0240 未决①）；空间枚举子系统（未决⑤）；
  延迟域激发体（未决⑥）；运行期初始化写方（未决②）；weapontype 消费点
  （未决③）；护甲值源 unit+0xE4（未决⑧）；
- JASS 主桥注册（tick_exec 面）与正式桥接、SetUnitState/SetWidgetLife/
  GetUnitState/GetWidgetLife/KillUnit 体消费（在档未消费）；
- EVIDENCE.md 索引行开发列同步——本刀白名单未含该文件，归收班/归属窗。

## 验证结果（收刀回填）

- `cargo check -p war3 --lib`：通过（5.76s，零警告输出）。
- `cargo test -p war3 --test damage_native_e0240`：**12/12 通过**
  （target_gate_boundaries/target_resolver_short_circuit/
  target_resolvers_run_before_type_gates/target_flags_four_combos/
  target_dt_bitmask_shift/target_packet_fields/target_receipt_zero_coupling/
  point_gates_and_no_widget_resolution/point_delay_branch_conditions/
  point_request_shapes/point_flags_and_dt_bitmask/anchors_pinned_to_evidence）。
- rustfmt（本刀两码文件 `--edition 2021 --check`）：clean（fmt 后复跑测试仍
  12/12）。
- 备注：`cargo fmt -- --check <文件>` 实为整 crate 级检查，曾输出他窗文件
  `glue/pageface.rs` 的既有 diff——未触碰；本刀按惯例对单文件直跑 rustfmt。
