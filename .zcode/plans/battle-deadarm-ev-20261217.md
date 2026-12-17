# BATTLE-DEADARM-EV 任务记录（2026-12-17，battle 台账 R444）

## 目标

DotA 样本两条写码链（`dota_firstattack`／`dota_lane_spawn_e0328`）死亡处理器臂撞同一 NativeUnsupported 拒点（事务回滚零兵），本窗补证缺口解除写码阻塞面。两拒点＝harness 结构化禁猜拒：

1. `crates/war3/src/script_runtime/tick_exec/native/units/call.rs` IsUnitType case1（UNIT_TYPE_DEAD）＝「vt+0x13c 虚调」结构化拒；
2. `crates/war3/src/script_runtime/tick_exec/native/event_context.rs` GetKillingUnit 匹配臂＝「killer 解析体未逐」结构化拒。

## 证据 ID 与查库对账

- **域归属**＝E-0318（单位状态与属性 native 族·U7 谓词域＋U8 事件取值域）增补，battle 台账 **R444**。
- **引用不重证（查库命中）**＝E-0269 增补段（IsUnitType 二十六臂谱·case1「vt+0x13c 虚调」臂级在档）／E-0269 补记七（GetKillingUnit 键门双桶 {0x80214,0x80235} 与「尾调体未逐」沿留原文）／E-0240（CUnit vt 基址 0x6fa4a704·evt+0x2c/0x30 击杀源对填充锚）／E-0247（死亡处理器 FUN_6f656da0 旗标步 +0x5c|=0x100|0x20·「[+0x5c]bit0x100 已死门」·三键发射契约）／E-0263 §5（wrap 0x6f2651d0 GetTriggerUnit 族包句柄底座）／E-0318 ⑤（tag 校验体 0x6f037350 门）。空洞核＝两拒点目标体（vt+0x13c 槽值与目标体／killer 解析尾调体）全库零体级转录＝补证非重证。
- **基准哈希**＝Game.dll sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（本地实算一致；探针 S0 断言）。
- **REA 依赖**＝零 REA job——桥自核＝驱动未运行/队列 44（冷），按任务书走零桥 capstone＋`evidence/parsers/uc_emu32.py` 真字节执行台通道。
- **对账**＝ListSessions：battle 台账取证线无他窗在跑（BATTLE-TAIL440-EV/BATTLE-SETTER-EV 全 idle 已收班；DOTA-SPECEFF6-W=spell/effect 消费域零交集）；fetch 后 HEAD `db05cc95`＝origin/main 同点；台账真身末节现读 R443→取号 R444 零撞号。

## 实现范围（纯取证零码）

- 新探针 `evidence/parsers/probe_battle_deadarm_ev.py`（静态钉 Q1–Q10＋uc 执行向量 V-A/V-B/V-C）＋摘要 `evidence/summaries/battle-deadarm-ev.txt`。
- 登记＝`docs/evidence/e0318.md` 增补 BATTLE-DEADARM-EV 节（事实①–⑤＋消费契约＋勘正候选）＋`.zcode/plans/battle-parity-ledger.md` R444 节＋`docs/tracks/tr-battle.md` 前沿行 R444 置顶（R443 降前序·1:1 锚替换）。
- **零 crates/ 行为改动**（拒点解除落码＝写码窗消费面，契约已交沿留①）。

## 定谳摘要

1. **IsUnitType case1 DEAD 臂全闭**＝跳表 0x6f1e8e14 case1→0x6f1e8cf2＝`jmp [eax+0x13c]` 虚调尾跳；CUnit vt+0x13c 槽=0x6f671fc0；叶体 10B/4 条=`mov eax,[ecx+0x5c]/shr eax,8/and eax,1/ret`＝**DEAD 谓词=[unit+0x5c]>>8&1（bit0x100）**——E-0247 写侧旗标步对合；默认臂 xor/ret=0。
2. **GetKillingUnit 0x6f1e2dc0 全链体级**＝86B/30 条：键泵 0x6f1e5d90（ctx 槽 6=事件 id）→双桶键门→槽 5=事件对象（0x6f1e5d70）→0x80235 臂尾调解析体 A 0x6f668640（[evt+0x30]&[evt+0x2c]==-1 门）／0x80214 臂尾调解析体 B 0x6f248390（+0x3c/+0x38＝player 线击杀源对座新钉）→共享解析 0x6f044150（tag 体 0x6f037350→[obj+0x20] 有效性门→返 [obj+0x54]）→尾段 wrap 0x6f2651d0；解析 0 亦走 wrap(0)（null 门在 wrap 体内）。
3. **勘正候选（登记不翻原文）**＝e0269 补记七「64B 全臂」真 86B（尾段 wrap 座旧界外）。
4. **写码窗消费契约**＝case1 落码=`rec.flags_5c>>8&1`；GetKillingUnit 匹配臂落码=击杀源句柄由死亡发射侧供给（emit_unit_death／E-0247 三键契约），无 killer／无效 killer=返 0 非拒，null unit=0。

## 未决项（沿留移交 R445 起）

1. **写码窗解除面优先**（本窗主交付）：两拒点可依消费契约解除——DotA firstattack/lane_spawn 死亡处理器臂阻塞面。
2. vt+0x13c 派生类覆写面（静态证 CUnit vt 槽值；幻象/英雄派生类是否覆写未逐）。
3. tag 体高位路径（0x80000000 位）运行期真值谱＝他机。
4. wrap 0x6f2651d0 深体（在档底座引用·本窗替身 IO 仅证 arg1 传导）＝按需件。
5. 0x6f1d0a10 SEH 句柄解析深体（引用未逐）＝按需件。

## 验证结果（实际输出）

- `python -I evidence/parsers/probe_battle_deadarm_ev.py` → **EXIT=0**，`TOTAL 55 checks: 55 PASS / 0 FAIL`。
- `--write` 双跑同哈希：`SUMMARY WRITTEN evidence\summaries\battle-deadarm-ev.txt 5858B`（两跑字节一致）。
- `--check` 复跑：`CHECK SAME sha256=e9c94164a2219e2de315705bdd2536163e94c48d4ddb7fab46584021e045be63`（EXIT=0）。
- 自检红一轮 4 笔全自身检查式缺陷（case1 块界 9→12B 截断／V-A 实参语义／V-C 三处 wrap 时机误设）逐笔修正＝钉值零改动。
- uc 内存护栏：跑前 FreeVirtualMemory=10,925,772KB（≈10.4GB＞10GB 线）；分段单实例小向量（体≤86B 全转录有界·单 Machine 复用·max_insns≤2048）。
- 纯取证零 crates——cargo 门不适用；全量未跑〔多窗口令〕。
- 零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 REA job。
