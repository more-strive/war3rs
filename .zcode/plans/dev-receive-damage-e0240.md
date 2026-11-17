# dev-receive-damage-e0240 承伤数值管线消费刀（任务记录，2026-11-17）

## 目标

消费 E-0240 已闭合的 CUnit::ReceiveDamage 0x6f67dc40 承伤管线静态面 + E-0247/E-0248
死亡跨越门边界，把 damage.rs 入口背后的承伤计算落成**可执行、可审计的数值管线**
（不再新增状态枚举/Pending 壳）。不改 entity_store.rs/tick_consumers.rs/tick_exec.rs/
world_entry.rs/bin 入口（接线归 G）；不重写 damage.rs（入口契约无缺陷）。

## 证据 ID 与依赖（全部已登记，零新 REA job）

- **E-0240**（`docs/evidence/e0240.md` + `evidence/summaries/parallel-ev-damage-20261116_master.txt`）：
  - 承伤管线门序全文=班H raw（`…_h-slots.txt`：FUN_6f67dc40 全伪码——已死门
    [unit+0x5c]&0x100→logging 门 local_18（FUN_6f66ea60(1)+0x2000000 位）→dt 四魔数
    位型分类（0x2/0x4/0x800000/0x10000 精确相等）+FUN_6f02a380(0) 配置门→豁免链
    vt+0x11c/[+0x15c]/[+0x158]→近战反击钩（flags&4 门）→修正器链两轮（掩码对
    +0x1dc/+0x1e0；vt+0xf8 类别==1 即时臂/余位待二轮；二轮按位 1..8 首节点
    vt+0xfc 原地改包+改零即断）→格挡位 flags&4→flags&2 通知域→flags&0x10 零事件
    →FUN_6f6357c0 终算步（钩）→amount==0/旗 0x20 组合零事件→夹取（负值∧
    attacktype≠0→0；上限 DAT_6fbb81d8）→护甲支（logging==0∧dt==0x2→FUN_6f64fbf0）
    →FUN_6f64d7f0 DamageBonus（armor_idx+attack_class*8）→Ethereal 带
    [0x6fbec34c+attacktype*4]→归因域切换（+0x268 旗对+DAT_6fbb8248）→承伤通知
    FUN_6f67f340（0x80234 在册门+对象级 min(final,life) 封顶）→落血门→vt+0x128
    Heal(−final)→返 −实际。
  - 护甲双模式=班I raw（`…_i-lethal.txt`：FUN_6f64fbf0 全伪码——armor≥0→
    「DefenseArmor」getter+乘/加/除链；armor<0→trunc 取负、`!=−0x14 ∧ >0x13` 夹 0x14、
    DAT_6fbec2f8[idx*4] 表读；软浮点加 FUN_6f0529d0/减夹取 FUN_6f0528b0 全伪码；
    FUN_6f64d7f0 惰初始化全伪码——七类键名+基址 0x6fbec328/348/368/388/3a8/3c8/3e8
    +0x40..0x5c+EtherealDamageBonus 乱序槽映射+查表 `[0x6fbec368][armor_idx+class*8]`）。
  - 生命写终端=班J/L raw（`…_j-field.txt`/`…_l-difftail.txt`：FUN_6f10e2c0 全伪码——
    软加→夹取 [+0x80,+0x84]（NaN→min 带；==max 带不重复夹）→写 +0x78→
    FUN_6f10e820(总门 [prop+0x4f]&1)→FUN_6f10d800 [prop+0x64] 链 vt+0x20(36B 差报)；
    FUN_6f65e010（0x80234 在册门 FUN_6f0566d0+归因+发射）；FUN_6f64cc20（掩码对门+
    vt+0x170 逐监听）；FUN_6f02a4b0 两级 getter 全伪码——自定义表在场（+4/+8 非零）
    →FUN_6f022250 命中→读；否则默认表 FUN_6f18b070（缺省 DAT_6fbb81d4=0.0）；
    FUN_6f67b310 SetLife=max(v,0)→setter→FUN_6f6337a0（CEvent 0xd01e6）；
    FUN_6f652e30 Heal=读旧→软加→setter→CEvent→读新→软减=实际。
- **E-0247**（`docs/evidence/e0247.md` + `ev-p2-deathsource_master.txt`）：死亡跨越=
  监听者域（非写链内置）——首门 [unit+0x5c]&0x100=重复写零防线；落血后同位检查⇒
  0x100 位在写链内置位；判定站=FloatListener(key=0xd019f,dir=0,limit=**DAT_6fb593e0
  =0.1f**) 双变体+守卫再检体 FUN_6f470310（≥1 支阻死）→FUN_6f671540 置 0x100∪0x20；
  KillUnit 轻路径 FUN_6f652940；死亡处理器 FUN_6f656da0 全序（赏金/再 SetLife=运行期域）。
- **E-0248**（`docs/evidence/e0248.md`）：FUN_6f03afb0=通用 float 属性 setter（槽域解析
  →读旧→软浮点→夹取→写终端）；差报 36B 布局 float tag={0x5e70726f,0x6072656c,0x60726c64}
  ={tag×3,new,0,0,old,0,0,−1,−1}（E-0247 §4 同值）。
- **E-0211 增补N**（`evidence/summaries/e0211n-binops.txt` §2，注册消费口径）：软浮点
  加/减/乘 FUN_6f0529d0/28b0/27e0=IEEE-754 binary32 标准语义=宿主 f32；**real 除
  FUN_6f052af0=位同→恰 1.0f；否则 b×近似倒数(c)**（FUN_6f053ff0 表法位保留，表
  0x6f952fc0 1025×u32）——RECIP_TABLE+recip_approx 已在 `script_runtime/stream_vm.rs`
  逐指令转录（本刀同源复制入模块，测试跨套件钉值互证 1.0/3.0→0x3EAAAAAB）。
- **既有消费面**：`world_runtime/damage.rs`（入口契约/WidgetDamageData/ReceiveDamageCall，
  本刀消费不改动）；`entity_store::death_gate_e0247`+`DeathGateOutcome`（三态门直接
  复用=同证据单一源）；`script_runtime::trigger_events::death_gate`（同证据，互证测试）。

## 未闭合运行期域→显式供给清单（不拿磁盘零/常识常数顶替）

| 域 | 锚 | 供给形 |
|---|---|---|
| 夹取上限 | DAT_6fbb81d8（静态镜像 0；写方未证=E-0240 未决②） | `RuntimeGlobals::cap_6fbb81d8: f32` 显式字段 |
| 负护甲表 | DAT_6fbec2f8[0..21]（写方未证=未决②） | `Option<[f32;21]>`——None 时负护甲路径=结构化拒绝 |
| 友伤乘数 | DAT_6fbb8248（静态 0；运行期值） | `Option<f32>`——分支触发而 None=结构化拒绝 |
| 玩家 +0x268 旗对 | FUN_6f668890()+0x268 两读（语义/write 方未证） | 两 u32 显式（调用序 a/b 身份=开放点 R-RD-3） |
| FUN_6f66ea60(1)/FUN_6f02a380(0)/FUN_6f695270/2a0/2b0/300/FUN_6f66e630 | 查询体未逐（未决⑦族） | 命名 bool 字段逐锚供给 |
| vt+0x11c 查询 | 单位虚槽（模型无 vtable） | bool 显式 |
| GamePlay 常量表 | FUN_6f02a4b0 两级（结构已证/表内容=运行期数据） | `GamePlaySource` trait（自定义在场门+读+默认读；缺省 0.0=证据形） |
| 生命域 stat 块 | [+0x78] 值/[+0x80,+0x84] 带/[+0x4f] 差报总门 | `LifeStat` 显式字段 |

## 未闭合环节→结构化拒绝（不吞调用、不假定通过）

`DamageRefused::Unclosed(...)`：负护甲表未供给/NaN 护甲（原版 INT_MIN 野表索引=不可
转录 UB）/友伤乘数未供给而分支触发/Bonus 查表索引越界（armor_idx 无界运行期值，
原版越界=野读——idx<56 带内跨界按平坦表如实承载、出带拒绝）。

## 开放点（登记债，消费中发现不闭证）

- **R-RD-1**：记账原语 FUN_6f6971c0 的 ECX/EDX 操作数接线在登记伪码中 Ghidra 不透明
  （两连 FUN_6f0527e0 写 ctx+0x10/ctx+0x18）；乘入 ctx+0x10=唯一与「落血前重读
  ctx+0x10 携带乘积」自洽的读法（链序推导）；ctx+0x18 第二写目标本刀不承载。
- **R-RD-2**：FUN_6f64d7f0 的 attack_class=in_EDX 寄存器实参登记伪码不可见；
  attack_class=packet.attack_type（调用点前一条 `iVar5=local_14` 即 attacktype 装载+
  邻接 Ethereal 用 attacktype 索引——链序推导）。
- **R-RD-3**：归因域切换两旗（FUN_6f668890 两连调用）的 ECX 身份（源/单位归属）不可辨；
  结构四分支如实转录，a/b 命名=调用序。
- **R-RD-4**：护甲正支 mul→add→div 链的 +1.0 常量操作数寄存器不可见；
  1/(1+armor×DA)=链形唯一自洽读法。
- **R-RD-5**：护甲记账包裹支（`M≤cap→FUN_6f0528b0(…)`/否则记 0.0）操作数不可见；
  本刀按记 M 直乘承载，包裹支原文引用在模块档注。
- FUN_6f10ea90 写前钩体未逐=零数值效应假定外的开放点（journal 记意图）。
- weapontype 消费点（E-0240 未决③）/近战反击 FUN_6f677900/FUN_6f3585d0/FUN_6f650fd0
  （未决⑦族）=journal 意图面不实现。

## 明确不覆盖（交付 G 注记）

自动攻击启动/弹道、空间枚举（E-0240 未决⑤）、延迟伤害激发（未决⑥）、承伤事件
0x80234/死亡事件 0x80235/0x80259 的触发器真实分发（=trigger_events 域）、死亡处理器
FUN_6f656da0 七步业务（赏金/尸体/旗标=运行期域）、对象级监听 vt+0x170 真实派发、
SetUnitState/GetUnitState/SetWidgetLife/GetWidgetLife/KillUnit native 消费（体在档未消费）。

## 实现范围

- `world_runtime/receive_damage.rs` 新模块（world_runtime.rs 最小注册）。
- 自有 `tests/receive_damage_e0240.rs`（oracle=仓外 python 独立按登记转录预计算钉值
  +既有套件跨值互证，非实现表达式回抄）。

## 验证结果（2026-11-17 收刀实跑）

- `cargo test -p war3 --test receive_damage_e0240` **19/19**（护甲双模式钉值/负表五路径+
  NaN/−∞ 拒绝/免疫三源+四魔数分类/修正器两轮序+改零断+掩码跳/格挡/吸收/零量门/
  夹取+终值 max 形/治疗形×护甲/0x2000 簿记/差报 36B wire+journal 序/伤害 Bonus 两级
  优先+惰缓存+越带拒/Ethereal 乱序槽/友伤四分支+缺乘数拒/死亡边界三态+重复死亡防/
  NaN 量异常输入/e2e 入口适配组合）。
- 同域回归全绿：`damage_native_e0240` 12/`battle_state_e0211_e0231` 11/
  `trigger_events_e0211` 10/`combat_rules_e0211_e0231` 6/`world_entry_e0231` 5/
  `trigger_journal_e0211_e0231` 10/**lib 307**。
- `cargo check -p war3 --lib` 零警；`rustfmt --edition 2021` 两文件 clean。
- 互证：div(1,3)=0x3EAAAAAB 跨套件钉值（jass_compiler_e0211 同值）；
  `death_gate_e0247`（entity_store）×`trigger_events::death_gate` 11 值×2 resist
  全谱对拍（独立双落码）。

## 刀中勘误发现（登记债，归 jass 归属窗）

**FUN_6f053ff0 转录高位项死码缺陷**：`script_runtime/stream_vm.rs:216` 与
`vm_exec.rs:393` 同名 `recip_approx` 把高位项写成
`((a.wrapping_sub(b)) as u32).wrapping_mul(c) >> 16 >> 16`——u32 环绕积再右移
32=**恒 0**。登记 raw（`out-20261114120649-job-curx.json`，FUN_6f053ff0 汇编）
`MUL ECX`=32×32→64 全积+`SUB EDI,EDX`=取高 32 位项（E-0211 增补N §2 文本
「×frac 高 32 位」正确）。既有钉值 div(1,3)=0x3EAAAAAB 恰落 **c=0 输入**
（mant(3.0) 低 13 位为零→c=0→两形同值）未暴露；c≠0 输入两形分叉（如
armor=5 护甲乘数：0x3f44ec52 正确形 vs 死码形 0.7693464）。本模块按 raw 修正
转录+python 独立复算钉值；**stream_vm/vm_exec 的 real 除在 c≠0 输入上与引擎
分叉——修复归 jass 归属窗**（本窗不改其文件）。

## 形定谳补记（消费期新钉）

终值比较=**max 形**：`final = (重读 ctx+0x10 ≤ min(原量, cap)) ? min(原量, cap)
: 重读`（班H 伪码逐字）。cap=0 显式供给读法唯一自洽：正量=伤害乘积直过不封顶、
负量=治疗增幅封顶原量；且 Bonus/Ethereal 账门 `值 != cap` 化为自然零跳过门
（bonus=0.0 不记账）。cap 运行期值=未决②显式供给不变。
