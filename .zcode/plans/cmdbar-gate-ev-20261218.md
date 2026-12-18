# CMDBAR-GATE-EV 任务记录（2026-12-18·battle 台账 R520·纯取证零码窗·R519 续棒）

## 目标
续棒令＝闭合 R518 沿留移交②③（CMDBAR-CORE-W 发射核产品接线窗输入空洞）：
②getter 对 FUN_6f4b9c90/FUN_6f4b9d00 own-body；③入闸 FUN_6f3e0b60/FUN_6f3e0e30 体级。纯取证零码。

## 证据 ID 与资源/REA 依赖
- 主档 E-0333（EV8 沿留③/R470 getter 对与入闸站记名；消费注记二十四〔R518〕）。
- 既档 join＝e0264.md 增补十七②(d)（FUN_6f3e0e30 own-body 334B/126 既有在档＝**查库命中·R518 沿留②「零在档」勘正候选＝单名检索假阴性**）；e0264 增补十五（发射核/壳③既档）；E-0169（cookie）；e0333e/e0297（FUN_6f1205d4 格式键族既档）。
- REA 桥冷未投 job（零桥 capstone PE 直读）；Game.dll sha256 e04d1716…0c3a 探针 S0 断言一致。工作件留 .local/cmdbar-pkt-ev/。

## 开工对账与取号
- 快照基点 19ac56af（R519 本窗上刀）；fetch 后本地 HEAD=388b8488（他窗 start-game 本地未推任务记录笔·零共享档交集）＝台账真身末节现读 R519＝取 **R520** 零撞号。
- CMDBAR-CORE-W（sess_e5ae8ea1）在办未落库＝其 crates 件（cmdbar_emit_core.rs/game_hud.rs/套件 battle_hud_cmdbar_emit_core_r519）与未来消费注记零触碰零代修；start-game 窗 M 件零触碰。

## 实现范围（纯取证·两件面）
- **②getter 对**：FUN_6f4b9c90〔0x6f4b9c90,0x6f4b9cff)／FUN_6f4b9d00〔0x6f4b9d00,0x6f4b9d6f) 各 111B/44 条双出口＝'%s%d' 格式键查取孪生对（键名解引 'DataA'@0x6fa4db78/'DataB'@0x6fa4db80＝键形 'DataA%d'/'DataB%d'·FUN_6f1205d4 建键→FUN_6f690b90 查→FUN_6f04f160 解析/未中返 0）；结构孪生机械证明（解码语义恒等除键槽一站＋jcc 位移恒等＋原始 diff ⊆ 槽 imm32∪六 call rel32）；caller 各恰 2（R470 站 join＋0x6f4acfxx 域）；家族块 'DataA'×3+'DataB'×1；FUN_6f4b9d70 21B/8 三小体顺带首录。
- **③入闸对**：FUN_6f3e0b60〔0x6f3e0b60,0x6f3e0c2a) 202B/77 条 own-body 首录＝能力形态门（vt+0x314 主查询→甲形快路 vt+0x368==arg1→vt+0x3dc(0,0)；乙形 vt+0x348＋四对槽 mask&0xe；全不中→尾段 FUN_6f3e0e30(arg1,1)）＝非零=拒（R518「入闸直退返原值」底座）；caller 恰 15 站（FUN_6f3df660 双门互环＋R470 站 0x6f4a12bc join＋6f528xxx 族六站）；FUN_6f3e0e30＝既档 byte join 全符零重证（对账核转兑现）。
- 无新可写刀（getter/入闸＝在办 CMDBAR-CORE-W 窗的输入契约·其窗已认领消费）。

## 未决项（沿留移交 R521 起）
FUN_6f3f6780/FUN_6f690b90/FUN_6f04f160/FUN_6f3f6920 own-body；家族块前两 'DataA' twin；FUN_6f4b9d70 消费通道；入闸 caller 域分布细化（0x6f528xxx 六站/0x6f4e62bc/0x6f5ac889 族/0x6f608xxx）；FUN_6f3df660 own-body；能力对象 vt 槽语义表（+0x314/368/3dc/348/308..32c）。

## 验证结果（实际输出）
- `python -I evidence/parsers/probe_e0333_cmdbar_gate_r520.py` → **SUMMARY PASS=96 FAIL=0 TOTAL=96**（自检红三轮 17 笔全自身钉值缺陷：pin 长度配比 8→7·1→2／站址串位 0x6f3e0b78→0x6f3e0b7a／全局指针手抄 0x6f9f3538→0x6fa4db78·db80／条数 6→8／孪生 diff 判据三修〔解码语义恒等＋jcc 位移恒等＝站址位移伪差第二形态·capstone jcc IMM＝绝对目标〕/'DataA' 5 字节整无 \0＝机器读数为准修正钉值零改动）。
- `--write` 双跑同哈希 sha256 **40af54202c1ef65628e19b67a15974f36cfc0f5a5c429c7e0f0a7355baa8e09d**；`--check` same=True。
- 同域回归：probe_e0333_cmdbar_consumers_r470.py／probe_cmdbar_applier_r474.py／probe_cmdbar_pkt_ev_r518.py 三支 --check 全 same=True。
- 全量未跑（多窗口令）；纯取证零 crates（cargo 门不适用）。

## 账目
docs/evidence/e0333.md（增补 CMD-BAR-EV11 节·BLOBFILE 尾追加）＋.zcode/plans/battle-parity-ledger.md（R520 节）＋docs/tracks/tr-battle.md（前沿行 R520 置顶·R519 降前序）＋evidence/parsers/probe_e0333_cmdbar_gate_r520.py＋evidence/summaries/cmdbar-gate-r520.txt＋本记录。EVIDENCE.md/TRACKS.md 索引 token 零触碰。提交显式 --base（388b8488）·提交前重 fetch。
