# w10 战斗执行链刀：攻击订单→时序→伤害→死亡→后续状态 接线（2026-11-18）

窗口：w10（本窗）。worktree `../war3rs-w10 --detach`（基 f52984e3）+ testdata Junction + 独立 CARGO_TARGET_DIR。
开工哈希复核：War3.exe `487622df…e0f2` / Game.dll `e04d1716…0c3a` 与 EVIDENCE 基准吻合。

## 目标

把已落码原语（attack_exec 掷算/闪避/miss、receive_damage 承伤管线、
trigger_events/death_gate、unit_decay 腐化）接入**正式持续运行链**：
攻击订单绑定目标 → 已证时序（五通道重调度）→ 命中站 Execute 转录 →
伤害掷算 → 承伤管线落血 → 死亡跨越（0.1f 早警+阻死门）→ 死亡处理器
七步（停单/剥离/赏金/SetLife0/尸体腐化/旗标/三键发射）→ 攻击重调度。
实体/脚本/呈现侧由 journal + 事件行供给一致状态。

## 证据契约（全部已登记，本刀纯消费零新 job）

- **E-0257**（e0257.md+摘要+`evidence/parsers/_dump/e0257-atk/`24 体）：
  事实A 七槽/目标解析（掩码对 0xffffffff=关；无目标∧!flag0x200→静默返）/
  执行体 FUN_6f476f80 switch（`this[0xdc+i*4]`：{1,4}→caseD_1 命中路径；
  2/3/5/6/7/8→沿留⑤；default→零动作）/上游 FUN_6f47ce80（`unit+0x22&1`=
  远程位→flags 0x100/0x180）；事实B 五通道（A..E：值域+0x9c/+0xb0/+0xb8/
  +0xc0/+0xc8、对象 vt+0x98/+0xac/+0xb4/+0xbc/+0xc4、setter FUN_6f50ccd0/
  cf20/d390/ceb0/d1c0）+来源拷贝表（rec[0xb..0xd]/[0x15..0x17]）+重算四站
  （FUN_6f509f90:+0xa8+=δ→A,D,C,B；FUN_6f50a010:stat 读+写→A,E+d240；
  FUN_6f50a080:+0x94+=δ→A+d040/d0d0；FUN_6f50cfa0:A,D,C,B,E+d040/d0d0）；
  事实C 掷算（FUN_6f47b230→FUN_6f678540：`base×(roll(dice,sides)+plus)`，
  base=DAT_6fbb81d8 运行期值、负值归零、RNG idx=2）+伤害包
  （FUN_6f685690(amount,**0x10**,ctx,flags,this[0xe8+i*4])——dt 位掩码=0x10
  字面量）；事实F miss 三源（FUN_6f6b7160：闪避总站→第二判定→ChanceToMiss
  随机门∧高低地 h1<h2）+MissText FUN_6f6b8c00+弹道生成 FUN_6f6ba7b0
  （fourCC 0x73707269/0x66697273、FUN_6f66ea60(1) 类型选择）+应用门
  FUN_6f6620e0（体未档=显式输入）+承伤 vt+0x120=FUN_6f67dc40。
- **E-0240**（e0240.md 消费注记二）：`receive_damage` 管线门序全转录
  （已死门→…→护甲双模式→DamageBonus→夹取→落血 vt+0x128→死亡跨越门）；
  WidgetDamageData 构造（`damage.rs`：+0x20 attacktype 构造器写 0——
  覆写站在 native 入口不在 Execute 路径）；DAT_6fbb81d8 运行期值显式供给。
- **E-0247**（e0247.md+增补+消费注记）：死亡跨越=FloatListener(0xd019f)
  下界 **0.1f**（DAT_6fb593e0）+阻死观察者门（FUN_6f470310）；死亡处理器
  **FUN_6f656da0 七步全序**（停单→剥离→赏金〔FUN_6f662900 赏金哈希表读+
  FUN_6f039860 当前读→FUN_6f039900 整数 stat 写〕→SetLife(0.0/上限)→尸体→
  旗标 [+0x5c]|=0x100∪|=0x20→0x80235 发射）；已死首门 +0x5c&0x100=重复写零
  防线；KillUnit 轻路径 FUN_6f652940（无七步——本刀不用）。
- **E-0263**（e0263.md 消费注记）：死亡三键发射引擎序=0x80214（owner 玩家
  桶）→0x80235（单位自桶）→0x80259（widget 面）；`tick_exec::emit_unit_death`
  在库=发射面单一源——本刀产出**发射契约**（键序+源对象），真分发归
  script 层既有面，不复制。
- **E-0264**（e0264.md）：尸体面 CreateCorpse kind 0x502+腐化键 0xd019d；
  `unit_decay::decay_trigger/decay_arm` 在库=腐化链单一源（本刀消费）。
- **E-0253/E-0269**：RNG 核 FUN_6f199400（抽签流=显式供给——attack_exec
  既有契约沿守）。
- **E-0250**：订单七槽对照（attack_exec::seven_slots 已钉）+订单 id 名表
  （attack@0x6f9acac0）；0xd0004/0xd0005 引擎特殊值。取消/替换全形状=沿留⑨。

## 实现范围

新模块 `crates/war3/src/world_runtime/attack_chain.rs` + 测试
`crates/war3/tests/attack_chain_e0257_e0247.rs`：

1. **常量锚**：攻击域 VA（Execute/上游/掷算/miss/弹道/应用门/承伤 vt）、
   五通道（值域/对象槽/setter/重算四站）、键族（0xd01c1/0xd0166/0xd019f/
   0xd019d）、门位（0x100/0x20/0x200）、CreateCorpse kind 0x502。
2. **武器槽输入** `WeaponSlotInputs`（来源拷贝表 rec 索引钉定：dice=rec[0xe]/
   sides=rec[0xf]/plus_a=rec[0x10]/weapon_type=rec[0x11]/weapon_sound=rec[0x12]；
   plus_b=+0xac 域来源未证=显式输入〔沿留②〕）。
3. **五通道计时域** `AttackTimers`（A..E 字母承载——通道↔dmgpt1/backSw1/
   cool1 命名对位未证=沿留①，不发明语义名）：arm/due/fire 检查；
   **重调度站转录**（哪站重臂哪些通道=已证；臂值=显式输入——换算体
   FUN_6f50afe0 族未档）。
4. **命中站转录** `execute_attack`（caseD_1 全式）：目标解析→
   （{1,4} 命中路径：miss 三源→MissText/弹道 journal→应用门→承伤管线→
   死亡跨越；2/3/5/6/7/8→结构化 Unsupported；default→零动作）→
   伤害包（flags 按远程位、dt=0x10、weapontype=this[0xe8+i*4]、
   attack_type=构造器 0）→掷算（base=cap 运行期值）。
5. **死亡处理器七步** `death_process`（FUN_6f656da0 全序模型转录）：
   停单（清攻击绑定+halt）→剥离（意图）→赏金（整数 stat 写行）→
   SetLife(0.0)〔life_set 夹取带〕→尸体+腐化（decay_trigger 消费+CreateCorpse
   锚）→旗标 0x100|0x20→三键发射契约（键序+源对象=垂死单位+击杀者对）。
6. **事件行** `AttackChainEvent`（Damaged/Miss/Death：源对象=攻击者〔GetKillingUnit/
   GetEventDamageSource 面〕、垂死单位〔GetTriggerUnit/GetDyingUnit 面〕、
   伤害量、键序）——供给实体/脚本/呈现一致状态。
7. **订单所有权边界**：攻击订单槽位=attack_exec::seven_slots 引用（不复制）；
   **不实现移动**（追击=调用方经移动接口推进——本链只透出
   `ChaseGap`（目标失效/超界=结构化）边界行；距离门站未证=不判定距离，
   见未决）；stop/replace 订单语义=沿留⑨→结构化 `OrderControlUnsupported`。

## 验收输入与预期（先于行为码；oracle=证据钉值，非实现回抄）

固定对象数据：攻击者（ranged 位/掩码开/武器槽 0：dice=2 sides=6
plus_a=1.0 plus_b=0.0 weapon_type=1/4 weapon_sound=0x0a）+ 目标
（life=30、armor=5、armor_class=0、cap=0x7fffffff〔运行期显式〕、
DA=0.06）。随机初态：draws=固定 u64 流（0x80000000 重复/混合序列）。
护甲 oracle：armor=5/DA=0.06→mult 位型 0x3f44ec52（e0240 消费注记二
python 独立钉值，非本刀复算回抄）。

- **T1 目标解析**：掩码对=0xffffffff→target None；None∧flag0x200 清→
  SilentReturn（零伤害行）；None∧flag0x200 置→继续至应用门（无 ReceiveDamage）。
- **T2 武器 switch**：type1/type4→命中路径；type2/3/5/6/7/8→
  `WeaponBranchUnsupported`（结构化+零伤害）；type0→`DefaultNoDamage`
  （已证 default 零动作）。
- **T3 miss**：闪避总站真→MissText 行+零承伤调用；ChanceToMiss 门开∧
  h_att<h_def→miss；等高→命中。
- **T4 命中数值**：draws 钉流→amount=Σ(draw×sides>>32)+plus_a+plus_b
  （负值归零臂）；flags=0x100（近战位）/0x180（远程位）；包字段全钉
  （dt=0x10/weapontype=0x0a/attack_type=0/source=攻击者）。
- **T5 dt 门与护甲边界（修正 2026-11-18）**：攻击包 dt=0x10（Execute 字面量）
  ≠管线护甲支门 dt==0x2（`DT_BIT_ARMOR`）⇒ 已登记管线中攻击包**不进
  DefenseArmor 公式支**（armor_multiplier=None 如实断言）；护甲对攻击的
  生效站疑=FUN_6f6620e0 应用门（体未档=未决⑤′，不改包）。DamageBonus
  attack_type=0（构造器写 0、覆写站在 native 入口不在 Execute 路径）
  →Spells 组查表（显式 1.0 直过）。armor=5/DA=0.06→0x3f44ec52 oracle
  归 dt=0x2 域（receive_damage_e0240 套件在库），本刀不重证。
- **T6 致死+七步**：life 30−足量→死亡跨越 Died→七步 journal 全序
  〔HaltOrders,StripBuffs,Bounty,SetLifeZero,Corpse(decay 行),DeathFlag,
  EmitUnitDeath〕+三键发射序〔0x80214,0x80235,0x80259〕+击杀者=攻击者
  +赏金门=unit+0x19&0x800（E-0264 面⑤ callee 级）→stat 写行；资源支
  =+0x19&0x200→意图行；life 归零=FUN_6f03afb0 直写行（E-0264 面⑤——
  非 vt+0x124）；订单队列移除行（FUN_6f24bec0=+0x2b0/+0x2b4）；
  flags_0x5c|=0x120 + 腐化就绪位 0x200（写方=死亡处理器侧=E-0247 域）
  +decay_trigger 全行 + 0x17&=~0xc000 清位行。
- **T7 死亡后再命中**：Died 后目标 0x100 位置→再攻击→管线 DeadGate 拒
  （重复写零防线）→零落血。
- **T8 重调度**：attack_happened(δ)→+0xa8+=δ+A,D,C,B 四通道重臂
  （E 不动）；stat 站→A,E 重臂；fire 顺序按 due。
- **T9 连击+RNG 流**：两连击 draws 推进→两次 amount 不同；第二击致死→
  死亡行一次。
- **T10 攻击者死亡边界**：攻击者先死（halt）→其攻击站不再执行。
- **T11 暂停恢复**：clock 不进→零 fire；恢复→按 due 触发（机械面）。
- **T12 确定性**：同输入+同 draws→journal+状态逐字节相等（replay）。
- **T13 边界拒面**：stop/replace 订单→`OrderControlUnsupported`；
  追击不判定距离（ChaseGap 行=纯信息面）。

## 红线（勿越）

不猜五通道语义名/列名对位（沿留①）；不实现武器 2/3/5/6/7/8 分支
（沿留⑤）；不实现弹道飞行积分（沿留④）；不实现距离门/追击算法
（未取证——调用移动接口归宿主）；不实现修正器 apply/承伤通知真分发
（receive_damage journal 意图面沿守）；不伪造运行期常量（cap/DA/
DecayTime/ChanceToMiss/赏金表全显式输入）；未支持的武器分支/订单控制
不静默忽略。

## 未决项（登记取证清单，交独立取证窗）

1. 五通道↔dmgpt1/backSw1/cool1/mincool1 逐通道对位（E-0257 沿留①，
   rec 索引↔列名直接赋值边；换算体 FUN_6f50afe0/6f50b030/6f50b0b0/
   6f50b3c0/6f50b2a0 体级）。
2. 计时器 fire→Execute 的挂接链（哪通道到期→命中站进入；能力调度器
   上游体）+通道 A 附加 FUN_6f478b10(差值,−1) 语义。
3. 攻击距离门/追击触发站（FUN_6f47ce80 上游能力域；射程字段与比较体）。
4. 武器类型 2/3/5/6/7/8 分支语义（E-0257 沿留⑤；case 体在
   `_dump/e0257-atk/6f476f80.txt` 已 dump 未判读——分类=独立取证刀）。
5. 应用门 FUN_6f6620e0 体（caseD_1 承伤前置；返回值≠0 支语义；**是否改包
   （dt/attacktype/护甲乘数）**——攻击包 dt=0x10 不进已登记管线护甲支
   （门=dt==0x2），攻击护甲生效站最大嫌疑=此体）。
6. 停止/替换订单对攻击域的取消全形状（E-0250 沿留⑨）。
7. 赏金哈希表 FUN_6f662900 读值域（DAT_6fbec48c 桶内容=运行期面——
   本刀显式输入）+经验发放站（FUN_6f656da0 面内未见=负观察沿留）。
8. 遭袭事件（EVENT_PLAYER_UNIT_ATTACKED 族）发射站锚（E-0263 在档
   FUN_6f65dbb0 攻击双线锚——世界侧上游体未证；本刀零遭袭事件）。

## 验证结果

- 本刀套件 `attack_chain_e0257_e0247` **14/14 绿**（T1..T13+死亡直调/腐化增补）。
- 同域回归 8 套件全绿：receive_damage_e0240 19 / damage_native_e0240 12 /
  battle_state_e0211_e0231 11 / death_source_e0263 5 / trigger_events_e0211 11 /
  combat_rules_e0211_e0231 6 / selection_circle_e0264 2 / attack_chain 14。
- 全量 `./war3rs.ps1 test`：**exit=0，253 套件全 ok、0 FAILED**（落盘
  /d/Temp/w10-test-full.log）；`./war3rs.ps1 build`：**exit=0**（1m54s；
  4 条 warning=他窗在档既有命名风格〔unit_decay/production〕，非本刀面，
  本刀零新增 warning）。
- 工程坑实录：`cargo fmt -p war3 -- <files>` 仍整 crate 级波及他窗文件
  （formation_band/order_validation 被重排）——已 `git checkout --` 还原，
  本刀只留四文件；rustfmt 单文件直调（`rustfmt --edition 2021`）才可靠。
