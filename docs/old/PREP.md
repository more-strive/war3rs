# 预研备档（分析窗·ZCode，2026-11-04）

只读预研产物，**不占任何代码面**：w3render / w3jass 两把 §4.1 体量拆分刀的
实施方案 + 泄漏测试面巡检。认领拆分刀的窗口直接取用，取用后本文件对应小节
可删（全部落地后整文件删除）。

占用表背景（写备档时）：3.5 窗（w3objdata/w3sim/w3bridge/jassvm-interp）、
六号（w3objdata/units.rs ④）、本窗口⑥（file_size_limit.rs 审计）在途；
**任何拆分刀的豁免删行都要动 `w3cli/tests/file_size_limit.rs`，与其错峰**。

拆分纪律（ARCHITECTURE §4.1）：按职责拆、测试随模块走（`foo.rs + foo/tests.rs`，
w3jassvm `events.rs + events/tests.rs` 是现成先例——文件 + 同名目录）；后代模块
能访问父模块私有项，跨兄弟模块用 `pub(super)`；crate 根 re-export 路径保持不动。

---

## 一、w3render 拆分刀——✅ 已由第三十九刀消费（2026-11-04，分析窗）

方案照原样落地（app→组装+{sync,input,tex}、scene→模型+renderer、terrain→
烘焙+sampler），实际行数与预算一致；本节原文随刀删除。

## 二、w3jass 拆分刀——✅ 已由第四十三刀消费（2026-11-04，分析窗）

方案照原样落地（tycheck→壳+{types,expr,tests}、parser→壳+{decl,expr,tests}）；
本节原文随刀删除。

## 三、豁免表终态与顺序建议

GRANDFATHERED 现 7 条；两把拆分刀落地后 **7→2**，剩：

- `crates/w3proto/src/lib.rs`（1040）——空闲面，可作第三把拆分刀候选
- `crates/w3replay/src/lib.rs`（929）——曾属六号旧行（4.3 前置）面；该刀因
  **语料在他机**（见 PARALLEL ⚠ 2026-11-04：`D:/Game/Warcraft III-1.26` 属
  另一台电脑、/testdata gitignore 未同步）已让位，认领前与六号对齐

顺序建议：先 w3render 后 w3jass（前者同时为 M1 viewer 余量铺路——app/scene/
terrain 拆出干净边界后，viewer 扩展才不会顶在 900 行文件上加）；两刀都要等
`file_size_limit.rs` 离开 ⑥审计窗占用面（豁免删行是拆分的完成动作，gate 测试
对失效条目会报错——拆分与删行必须同一提交）。

---

## 四、泄漏测试面巡检（只读盘点，2026-11-04）

**未跑任何 workspace 测试**——3.5 窗在途改动会污染运行结果（铁律 5）；
运行验证留待占用表清空。清单与接线现状：

| 件 | 位置 | 覆盖 |
|---|---|---|
| 泄漏测试主面 | `w3server/tests/leak.rs`（7 测） | 全量下行几何 oracle 复核 / 增量显著小于全量 / 丢帧关键帧自愈 / **隐藏实体字节金丝雀**（防子串误报）/ **隐身英雄光天化日金丝雀**（v1.3）/ 残影不带最后所见之外字节 / 录像逐 tick 重放对拍 / 增量线上往返一致 |
| 可复用校验器 | `w3server/src/audit.rs` | 三断言（可见集合=实见下发 / 残影不刷新 / 无实见来源残影=凭空透露）+ `LeakKind`/`Leak` 定位信息 + 客户端视角回放器；测试、CI、`w3cli sim` 三方共用 |
| 运行时自检 | `w3cli/src/sim.rs` | 无头对局每 tick 几何 oracle 复核全部玩家下行——`w3cli sim` 跑即验 |
| 协议契约 | `w3proto/src/lib.rs`（ClientView.ghost） | 残影期间服务器不得刷新任何字段（刷新即泄漏）——注释层契约，leak.rs 金丝雀执法 |
| 拒绝码情报面 | `w3server/src/wire.rs` | 拒因文案过窄（不透露对方状态）——面窄属设计 |

现状：刀 35/36 提交口径全绿（ROADMAP 各刀验证记录）；3.5（英雄循环）落地后
**必须复跑** `cargo test -p w3server`——XP/击杀管线若触碰视图/事件面，
金丝雀是第一道闸。M5 DoD 的「泄漏测试绿」以此清单为准。

---

## 五、暴击 sim/bridge 半边实施方案（只读预研，2026-11-05，接 136 刀数据面）

**背景**：136 刀（e1b6470）已落数据面（`is_crit_family` 指纹门 + `crit(lv)`
访问器 + A0BF 语料锁）。本节预研消费半边的全部接入点——**等昼夜窗（134
候选）落库后按此秒接**（entity/hash/sim-backend/bridge-backend 被其占用）。

### 掷骰与乘伤的接入点（w3sim）

- **出手时刻**（combat.rs 掷骰现场，:170 附近）：`raw = def.damage + Σdie`
  之后——`def.crit` 在该作用域已解构在手（:137 元组）。暴击掷骰与伤害
  掷骰同点同消费序（攻击者 id 序——3.6a 纪律），`raw ×= multiplier` 后
  进 melee pending / `Projectile.damage`，**一处改动双路径生效**。
- **假设档**：引擎在 impact 还是出手掷暴击未实证（弹道在飞中目标死亡的
  边缘差异不可观测）——取出手掷，与骰子同拍。
- **乘数在减免前**（引擎口径假设档）：crit 的 raw 先乘再进 `reduce`
  （类型乘数×护甲公式）。

### PRD 常数表（社区口径，war3 PRD 分析广引值）

名义概率取**最近 5% 档**（A0BF 的 0.2/0.25/0.3/0.35 全在档上；非 5%
整倍数的取档方式记假设档挂真机终审）：

| 5%  | 10% | 15% | 20% | 25% | 30% | 35% | 40% | 45% | 50% |
|-----|-----|-----|-----|-----|-----|-----|-----|-----|-----|
| .00380 | .01475 | .03221 | .05570 | .08475 | .11895 | .15801 | .20155 | .24892 | .30210 |
| 55% | 60% | 65% | 70% | 75% | 80% | 85% | 90% | 95% | 100% |
| .36040 | .42265 | .48113 | .57143 | .66667 | .75000 | .87500 | .90000 | .95000 | 1.0 |

- 第 k 次尝试（自上次触发起计）的瞬时概率 = `min(1, C × k)`；触发归零，
  未触发 k+1。
- 掷法：`world.rng.die(1_000_000) <= (C × k × 1_000_000)`（整数比较，
  §5.5 合规；`die` 语义 = GetRandomInt(1,sides)）。
- **计数器**：`Entity.crit_streak: u16`（出手未触发 +1、触发清零、上限
  1000 防御）；**不入世界哈希**——它是掷骰流的确定函数，与 RNG 流状态
  同纪律（3.6a「RNG 不进哈希」先例），记档于此。

### 状态与线形（跨层）

- `w3sim::entity::Def` +`crit: Option<CritProfile>`（`CritProfile{chance,
  multiplier}` Copy）——Def 字面量机械补 `None`（~18 处，123/124 刀脚本
  插入先例）；`UnitDefinition::hash` 补 chance/multiplier bits + known 标记
  （**旧录像检查点再失效**，隐身位先例）。
- `w3jassvm::interp::sim::wire.rs` +`CritProfileWire{ability, level, chance,
  multiplier}`；`SimBackend::set_crit_profiles` 默认空转（ADR-0004 先例）。

### 装配（w3bridge，true_sight 同款但查表）

- `spell.rs with_abilities`：buff 画像循环后收集 `a.is_crit_family()` 的
  `crit(lv)` → `set_crit_profiles`。
- `backend.rs`：`crit_profiles: BTreeMap<i32, CritProfileWire>` +
  `crit_of(typeid)`（扫 `unit_abilities[typeid]` 首个命中）——装配点即
  现有 `def.base.true_sight = self.true_sight_of(typeid)` 两处
  （spawn :119 + 成长换装 :664）。**多暴击源 v1 取首个命中**（多源叠加
  规则未实证，记假设档）；脚本中途 UnitAddAbility 的暴击不加（native
  出生面 v1，学习型被动记余量）。

### 测试口径

- sim：`prd_proc(k, chance)` 纯函数单测（C×k 递增/封顶 1/触发归零）+
  战斗 e2e（0 甲 Normal×Unarmored 基线：伤害集合 ⊆ {base, base×mult}、
  N 次攻击内必出现 ×mult——固定种子确定性）、双跑同哈希。
- bridge e2e：合成目录（指纹门过 + chance 0.25/mult 2.0）+ abilList 挂载
  → 攻击 → 两种伤害值都在场。**指纹门 x<1 排除 100% 概率**——确定性
  靠固定种子，不造必暴击路径。
- 语料：A0BF 四值已在 136 刀入锁，消费侧不重复锁。

## 六、windwalk DataA 证伪记档（2026-11-05 探针，111 刀余量裁决）

**假设**（111 刀余量行）：windwalk 的 DataA = 移速加成乘数（如 1.5）。
**证伪**：图内 22 条 windwalk 族 DataA 分布 = 0.001/0.25/0.3/0.4/0.5/
0.6/0.75/1.0/300——全在 (0,1] 或特殊值；若是移速乘数则 0.001 = 钉死
（不合理），DotA 疾风步语义是**加速**而非减速。**更合理解释**：DataA
是**背刺伤害加成**（A2N1/A2R1 = 300 像伤害值；0.001 = 无背刺占位）。
裁决：111 刀余量「移速」半边**砍掉**，改记「DataA 疑为背刺伤害（300 值
锚）——背刺管线（隐身单位出手附加伤害）另刀评估」；移速加成真值源
待查（windwalk 或无数据面，引擎可能从别处取）。探针产物已删。
