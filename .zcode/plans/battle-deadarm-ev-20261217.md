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

## 续棒刀 R445（BATTLE-DEADVT-EV，同窗调度续棒令接续）

**目标**＝R444 沿留② vt+0x13c 派生类覆写面清账（①写码窗解除面不取·③他机·④⑤按需均不自取）。

**查库对账**＝fetch 后 HEAD `c042df51`（RENDER-MTX14b-EV 先落·render 面零交集）；台账末节现读 R444→取号 R445；查库先行＝e0257「CWidget vt 0x6fa49f4c +0x13c=0x6f635550」姊妹类分叉在档＋e0213 CUnit slot79/表界 slot118 在档＝余量仅 CUnit 派生类覆写面。

**定谳**＝**CUnit 叶子类**：TD_CUnit（0x6fbadc1c，经 vt-4→COL 0x6fac2c58 解析）全镜像 dword 命中恰 2＝自身 COL.TD＋自身层级 BCD＝无任何类以 CUnit 为基（幻象/英雄/建筑＝数据驱动单类·口径 RTTI 面）；行为面佐证＝imm32==CUNIT_VT .text 恰 1 站 0x6f6435d3（ctor 单装配源）＋imm32==DEAD_LEAF 恰 1 站 0x6fa4a840（vt 槽本体·零代码直引）；全镜像长表 RTTI 普查（游程≥0x140B 防短表噪讯）＝749 长表 slot79==DEAD_LEAF 恰 CUnit 一类（run=118 槽·e0213 对合）、异值 748 类分族（CWidget 族 0x6f635550·e0257 对合／Ability·Buff 族 0x6f3f0cf0／UI 列表族 0x6f29c820）。**消费契约收口＝R444 落码面（flags_5c>>8&1）对全部单位对象有效·无覆写分叉·沿留②闭**。

**验证（实际输出）**＝`python -I evidence/parsers/probe_battle_deadvt_ev.py --write` → EXIT=0，`TOTAL 15 checks: 15 PASS / 0 FAIL`（首跑即绿·标定由 recon7–9 三轮迭代＝初扫 BCD PMD 负值门缺陷与短表噪讯两轮收紧）；`--write` 双跑字节一致；`--check` → `CHECK SAME sha256=dc22c5268e3d1d8fc81c779bc0fb8ba17977ceeb0e5f2e8eb77d1ac7c5107c4a`（1,863B 纯 LF）。纯取证零 crates；全量未跑〔多窗口令〕；零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 REA job。

**沿留移交（R446 起）**＝R444 沿留③（他机）④⑤（按需）原样＝无自任接续件＝本刀落库即收班。

## 末次续棒刀 R447（BATTLE-DEADTAILS-EV，调度末次续棒令接续）

**目标**＝R445 沿留顺延（第①件＝R444 沿留③他机件不自取）→取④⑤＝GetKillingUnit 链尾两深体（wrap `0x6f2651d0`＋SEH 解析 `0x6f1d0a10`）体级＝链尾面全闭。

**查库对账**＝fetch 后班中两笔先落（DOTA-SPECEFF6-W 占 **R446**＋DOTA-TAVERN-MENU-RETURN-W·零交集）→台账末节现读 R446→取号 **R447**；HEAD 后又前移至 `888807b4`（FONT-EV8·font 面零交集·三 blob 自该真身重建）；两址全库零体级在档（E-0263 §5 只到引用级）＝空洞补证；不触 e0310（归 SPECEFF6 窗）。

**定谳**＝①wrap `0x6f2651d0` 322B/103 条 ret 8 双出口＝null→0／tag 链→'agl+' 门→+0x20 门→查重桶（C+0x1c8 掩码=-1 短路·命中反查 disp32 -0xbffffc 形→已注册早退·语义候选登记观察）→注册主路＝**新句柄 H=C[+0x198]+0x100000**（空闲链臂 aca0→S1）／池复用臂→注册记录 N2=`0x6f269320` {0=id,+0x18=H,+0x1c=id}→**`0x6f039050`(ecx=P·栈 {0x80267,C})＝句柄注册事件键 0x80267 fire（在库首钉）**→返 eax=H·S1[0]++/S1+8=V；②SEH 解析 `0x6f1d0a10` 310B/112 条（静态转录·SEH 体惯例）＝S==0→0→`0x6f268380`+`0x6f1d4be0` 链→tag 重解析→引用计数节点（killer 对座 +0x2c/+0x30 落点·R444 对合）；③V-A–V-D 执行向量（uc·替身钩）：null→0／有效→H=0x100000＋fire 捕获＋两结构全字段／池臂→H=0x100007＋表槽终值 1。**消费语义收口＝GetKillingUnit 全链零在档体全闭；产品 harness 消费面=返 killer 句柄（R444 契约不变）**。

**验证（实际输出）**＝`python -I evidence/parsers/probe_battle_deadtails_ev.py --write` → EXIT=0，`TOTAL 33 checks: 33 PASS / 0 FAIL`；双跑字节一致；`--check` → `CHECK SAME sha256=8b8ddd1b22994cd02323b38f809aa912ddd9e2f308527230676d7ae8f35f7852`（2,829B 纯 LF）。自检红两轮 3 笔全自身检查式/合成式缺陷（Q2 卸装站址／V-B 查重桶空读→掩码=-1 配置／V-D 表基混 dedup disp 形＋wrap 两结构分工修正）逐笔修正＝钉值零改动。纯取证零 crates；全量未跑〔多窗口令〕；零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 REA job。

**沿留移交（R448 起）**＝R444 沿留③（他机）原样＋本刀新沿留＝新 callee 7 体（0x6f26aca0/0x6f0e6830/0x6f269320/0x6f039050/0x6f0380b0/0x6f268380/0x6f1d4be0）体级＝按需＝**无自任接续件＝本刀落库即收班（末次续棒）**。
