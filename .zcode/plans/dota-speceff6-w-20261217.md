# DOTA-SPECEFF6-W 任务记录（2026-12-17，battle 台账 R446）

## 目标

U-S20 效果体第六批消费落码：消费 E-0310 增补六（BATTLE-TAIL440-EV R441 七体）与增补八
（BATTLE-TAIL443-EV R443 十一体）新登记的体级转录，逐类闭合效果面与槽族面。纯消费零
REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。

## 证据 ID 与查库

- **消费主锚**：`docs/evidence/e0310.md` 增补六（探针
  `probe_battle_tail440_ev.py` 135/135，摘要 `battle-tail440-ev.txt` 8,433B sha256
  `1c88359fca6060b8c994ecdc2dbe7cdf7ea78219d75517d3eb2c9b81aa8aac61`）与增补八（探针
  `probe_battle_tail443_ev.py` 121/121，摘要 `battle-tail443-ev.txt` 6,897B sha256
  `6b6c509000611d0142cb1a9f3f3a8a5b5e8191d53f2fc4661c59cead822a4381`）。
- **接续锚（只引不重证）**：消费注记三（R434 首批：`0x6f5c5210` 判定核/`0x6f5b9fc0`
  holy_bolt/aoe_scan/missile_hit）、消费注记四（R436 续批 terrain_sample）、增补三 Q3
  表（E-0309 取值族/E-0169 三核）、E-0240（`0x6f685690` 构造器·dt 位掩码）、E-0340
  （undead 位）。
- **extent 内逐指令文本**＝取证窗工作件 `.local/battle-tail440-ev/body_*.txt`（不入仓；
  套件钉值全部取自摘要＋探针源机械解析，body 文本仅作落码期逐句对拍）。
- **基准哈希**：`Game.dll` `e04d1716…0c3a`（探针源 S0 断言在场，本窗未直读二进制）。

## 第六批消费清单（对账出）

| 面 | 来源 | 落点 |
| --- | --- | --- |
| AUdc 死亡缠绕体 `0x6f5b74b0`（573B/165 条） | 增补六 Q4/T1 | `effect_body::death_coil_amount` |
| AUfn 霜冻新星体 `0x6f56da80`（208B/85 条） | 增补六 Q6/Q8 | `effect_body::frost_nova_count`＋勘正⑤常量 |
| AHtc/AOws 共用体 `0x6f56e410`（235B/71 条） | 增补六 Q5/Q8 | `effect_body::thunder_clap_stack_args` |
| AHtb/ANfb 发射体 `0x6f56e3f0`＋薄壳对＋弹道核关键站点形 | 增补六 Q1–Q3/Q7/Q9 | `effect_body` 发射面常量 |
| `vt+0x42c` 微体群七体＋Ablo 特例＋槽值表 16 类 | 增补八 Q0/Q4/Q5 | `flag_getters::FLAG_GETTERS`/槽值表/Ablo 门 |
| `vt+0x430` 挂 Buff 三体＋四体四形槽位矩阵 | 增补八 S 站 | `flag_getters::BUFF_APPLY_MATRIX` |

增补五（Renew 族/CL-HW 枚举形/ItemGiveGold/Exhume/FL-MB 生命周期槽）与增补七（12 体）
未纳入本批（体量大、域近 AI/波核），沿留原样。

## 实现范围

- 新子模块 `crates/war3/src/world_runtime/spell/effect/effect_body.rs`：
  - `death_coil_amount(kind, data_a, vt42c_value, ethereal, heal_bonus, divisor)`＝三支
    有符号量（`-1`＝`soft_div(data_a, divisor)` 无取负·除数 BSS `0x6fbb81dc` 运行期；
    `+1`＝双门（vt+0x42c 非零＋`[+0x158]>0` 虚无）过→`soft_mul` 乘 bonus 取负，不过→
    原值取负；其余 kind 原值）；`DEATH_COIL_DT_BITMASK=0x40000` 三支共用；动作序
    `DEATH_COIL_STEPS`（14 步真字节站序）。
  - `frost_nova_count(pred1_nonzero, pred2_zero)`＝谓词计数门（`je/jne→xor ecx,ecx`／
    `lea ecx,[eax+1]`）；`FROST_NOVA_VT42C_FLAG_ARG=0x40`（勘正⑤：微体不读栈参＝被
    忽略）、`FROST_NOVA_DT_BITMASK=0x200`（＝`vt+0x42c` 返值·构造器第 2 参）；
    `TARGET_APPLY_SLOT=0x120`（`lea ecx` 死代码被 `mov ecx,ebx` 覆盖形态注记）。
  - `thunder_clap_stack_args`＝大栈参 7 参形态 `(Area, −BSS3, BSS2, BSS1, BSS1, 1.0f, 1)`
    ＋`edx=0x12c` 寄存器参钉＋`THUNDER_CLAP_SCAN_COUNT=1`（计数恒 1，区别 AUfn 门）。
  - 发射面：`FN_MISSILE_LAUNCHER/SHELL_A/SHELL_B/CORE`＋`CORE_E8_SITES`（恰 3 站）＋
    弹道核关键站（SEH scope/cookie/vt+0x42c 站 `0x6f56eb0f`/`[+0x9c]` 晕眩源/尾六参
    发射站 `0x6f580c90`）；`LAUNCHER_CALLS_CORE`＝勘正候选四裁定单向形态。
- 新子模块 `effect/flag_getters.rs`：微体群表（八行含 AHtc/AOws 同址共用·sha 两两同构
  对）＋Ablo 36B 特例（`ABLO_BIT20_MASK=0x100000` 门＋`ABLO_EVENT_CODE=0xd01c2` 事件
  订阅·`add ecx,0x124`）＋`VT42C_SLOT_TABLE`（15 行 16 类语义·AHbz＝继承基类槽）＋
  `VT430_SLOT_TABLE`（9 类）＋`VTABLE_SHORT_BOUNDS`（三类越界读 RTTI 串）＋
  `BUFF_APPLY_MATRIX`（四体四形：AHtc/AOws/AUfn/Ablo 系 ID 工厂·既有槽·新造工厂·
  新造路径·注册）。
- `effect.rs`：头注第六批批次行＋`pub mod` 两行＋勘正段（AUfn 0x40/0x200、AUdc
  DataA/BSS）＋代表表三行 note 勘正（AHtb/AUdc/AUfn）。
- `spell/mod.rs`：头注批次行与 U-S20 边界段精化。
- 新套件 `crates/war3/tests/battle_spell_effectbody_e0310_tail.rs`（S1–S8 八节：摘要
  LF 归一 sha256 钉核、探针源 BODIES 全位对拍、摘要行→产品常量 join、场景期望自转录
  逐句手推）。

## 验证结果（实际输出）

- `cargo test -p war3 --lib spell::effect`＝**26 passed / 0 failed**（内嵌测试；首轮
  2 红全自纠＝①soft_mul 截断式真值非 IEEE·向量改 bonus=2.0 指数合成臂精确 800②Ablo
  门测试向量 0x4000_0000 不含 bit20·改 0x4010_0000）。
- 新套件 `cargo test -p war3 --test battle_spell_effectbody_e0310_tail`＝
  **8 passed / 0 failed**（S1–S8；首轮 3 红全自纠＝①探针 sha 为共享常量 `GAME_DLL_SHA256`
  引用非字面量·改核引用在场②BODIES 条目跨行（sha/name 在续行）·改按条目分段合并解析
  ③`0x` 前缀 `x` 被当非 hex 截断·跳前缀重解析）。
- 同域回归：`battle_spell_effectbody_e0310_e0169` **10/0**、`battle_spell_effectbody_e0264`
  **7/0**、`battle_spell_closure_e0310` **10/0**（全 EXIT=0）。
- `cargo check -p war3`（lib＋bin 全触及面）EXIT=0 零警告；rustfmt 触及五件 `--check`
  ＝CLEAN（首轮 FLAG_GETTERS 单行拆行红，`-i` 格式化后复绿）。
- 全量未跑〔多窗口令〕。

## 未决项（沿留移交）

1. 弹道核 `0x6f56ea20` 523B 全转录（本窗只承载关键站点形）——沿留按需。
2. `0x6f580c90`/`0x6f5cbbc0`/`0x6f770120`/`0x6f66e870`/`0x6f67c450`/`0x6f5c6520`/
   `0x6f57b8f0` 等新登记面体级——取证窗沿留原样（增补六/八末节）。
3. BSS 四槽（`0x6fbb81dc/81d8/823c/81d4`）运行期真值与全链执行向量——运行期他机。
4. 增补五/七余量（Renew 族、CL-HW 枚举形、ItemGiveGold、Exhume、FL/MB 生命周期槽、
   AOsh/AUcs 波核、AOcl/跳链核、AEbl/AHwe/AOsf/Ablo/Aply 体）——下一批消费候选。
5. `kind=0` 支（death_coil_amount 默认臂）无独立向量——按真字节「不变换」承载，未证。
6. `0x6f770120` 的 `ecx` 上游链（位置核 `0x6f03b720` 返回值透传形态）——沿留注记。

## 多窗协作注记

- 台账取号：开工现读 R443，计划取 R444；轮内 BATTLE-DEADARM-EV 先落库 R444（+
  RENDER-MTX14b-EV R140），按「先落库保号」配方**让号改 R446**。
- 他窗在途破编译：bin `world_build.rs`（E0599 MENU_PLAY→`as_deref` on `!`）与 lib
  `game_hud/esc_menu`（E0583 声明先行文件未落）——均非本窗触及面，零触碰；后台轮询
  双恢复后实跑套件。
- 盘面 `docs/evidence/e0310.md`＝旧基点（104,629B，不含增补六/八 sha 登记；HEAD blob
  137,961B 含）——BLOBFILE 增量从 HEAD blob 真身构造，显式 `--base`，提交前重 fetch。

## 第七批续棒（同窗自任接续，battle 台账 R448）

**接续令**＝第六批落库（038c2cad）后调度续棒：U-S20 未消费类续批 3–6 类。开工现读台账
末节 R447（BATTLE-DEADTAILS-EV 同窗续棒 2 已落）＝**取号三让改 R448**。

**消费清单**（增补七 BATTLE-TAIL442-EV R442 12 体中的八体；直线波核 1060B＋跳链核
659B＋AOsh/AUcs 两壳 20B/80B 显式沿留＝下一批候选）：

| 类 | 体 | extent | 模型 |
| --- | --- | --- | --- |
| AOcl | 连锁闪电 `0x6f4ac2e0` | 158B/57 条 | `chain_lightning_plan`（bit19/bit20 双门＋跳链核双站单走） |
| AEbl | 闪烁 `0x6f4abe80` | 139B/52 条 | 采样 join＋十参瞬移＋bit23 置/清＋双刷新 |
| AHwe | 水元素召唤 `0x6f56f460` | 271B/99 条 | 等值惯式动画＋挂接核差一位对拍 |
| AOsf | 火元素召唤 `0x6f4efa60` | 319B/115 条 | 同上＋'BOsf' 勘正②消费＋vt+0x3e4 参差一位 |
| Ablo | 嗜血 `0x6f4ac020` | 184B/72 条 | IsHero 两路＋七参施加站 |
| （核） | 施加原语 `0x6f49c530` | 120B/51 条 | `ablo_apply_path`（既有缺第 2 栈参/新造全传·勘正③消费） |
| Aply | 政变 `0x6f612f50` | 213B/84 条 | bit30 幻象门两臂 |
| （核） | 'BOsf' `0x6f4f7de0` | 6B/2 条 | fourCC 位型（勘正②消费） |

**实现**＝新子模块 `effect/class_effects.rs`（八体常量钉＋四模型函数＋tests 7 节）＋
`effect.rs`/`spell/mod.rs` 第七批批次行；新套件 `battle_spell_effectbody_e0310_tail2.rs`
（S1–S8：tail442 摘要 sha256 钉核＋BODIES 12 体全位对拍〔产品八体＋四体沿留〕＋摘要行
→常量 join＋场景手推）。

**验证结果（实际输出）**：

- `cargo test -p war3 --test battle_spell_effectbody_e0310_tail2`＝**8 passed / 0 failed**
  （自检红多轮全自身缺陷自纠＝import 三缺一/占位名两枚/BODIES 跨行分段沿用第六批配方）。
- `cargo test -p war3 --lib spell::effect`＝**33 passed / 0 failed**（第七批内嵌 7 测新增；
  首轮 cfg(test) 段跨模块 import 缺失红一轮自纠）。
- 同域回归：tail（第六批）**8/0**、e0310_e0169 **10/0**、e0264 **7/0**、closure_e0310
  **10/0**（全 EXIT=0）。
- `cargo check -p war3` EXIT=0（六警告全在他窗在途件 drawpass/opttabs/focus4_tests＝
  DOTA-TAVERN-MENU-RETURN-W 收口注记在案·非本窗引入）；rustfmt 四件 CLEAN。

**沿留（R449 起）**＝①直线波核 `0x6f4efba0`＋AOsh/AUcs 两壳＝第八批候选②跳链核
`0x6f4c4d00` 全转录③增补五余量④新登记面体级⑤执行向量他机。
