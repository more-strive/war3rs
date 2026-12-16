# BATTLE-QCLS-EV 任务记录（battle 台账 R432·2026-12-17·GLM-5.3-Flash 接棒纯取证零码窗）

## 目标
battle 台账 R431（BATTLE-CONT-EV3 终棒）沿留移交（R432 起）顺延第一未闭件＝①cls 三体 FUN_6f2760d0/6f276170/6f276210 体级全转录（e0333i 已档归组·体级未转录·查询类域）。做到①三体定谳为止；不取③四直调容器语境（UI/事件域窗）、④UI 域 realize 余臂（UI 域窗）、CMDBAR 系在途面。

## 对账与取号
- 前身 BATTLE-CONT-EV3（sess_d3ffa893）终棒收班：ListSessions（query=BATTLE-CONT-EV）零命中＝已卸出，无复活撞车；其留盘 .local/battle-cont-ev/ 为 blob/inc 工作件（assemble/inc3/head 文本），无取证 raw 需消化。
- fetch 后 origin/main＝385213c6（班中 AUDIO-LINK-EV audio 台账 R67、MENU-TAILSWEEP-EV menu 收口两笔先落，均与本窗 battle 面零交集）；台账真身（HEAD blob）末节现读 R431＝取号 R432 零撞号。
- 工作树台账为陈旧基（末节停 R417＝BLOBFILE 提交不回写已知形），全部共享档增量自 HEAD blob 构造，工作树现稿零触碰。

## 证据 ID 与资源/REA 依赖
- 消费/引用（零重证）：E-0213 增补 BATTLE-CONT-EV2 R430 定谳②④（BEEB0/BEE80/BEE50 零支→cls 三体路由）、E-0213 增补 BATTLE-CONT-EV3 R431 S1/S4（AGG 七体钉值＋三体闭包共享站 0x6f27612a/0x6f2761cd/0x6f27626a）、e0333 G4 254B 表臂级（cls0 点查臂头 0x6f366494/cls2 两段臂头 0x6f3664e5）、e0250 增补二十二①（FUN_6f37cf00 非零支→FUN_6f276740）。
- 基准：Game.dll sha256 e04d1716…0c3a（探针 S0 断言实跑）；本机 capstone 5.0.7。
- REA 桥开工自核＝冷（驱动未运行·队列 27）＝按任务书零 REA job，走零桥 capstone 通道；无新 raw。

## 实现范围（定谳）
1. cls 三体体级全转录：FUN_6f2760d0（cls0 点查·149B/53 条·ret 0x14·SEH 0x6f8cd578）＝[this+0x1f4] 直读形＋闭包 FUN_6f680620（5 参）站 0x6f27612a；FUN_6f276170（cls2 第二形·152B/54 条·ret 0x18·SEH 0x6f8cd5a8）＝直读形＋FUN_6f6806d0（6 参）站 0x6f2761cd；FUN_6f276210（cls2 第一段·149B/53 条·ret 0x14·SEH 0x6f8cd5d8）＝直读形＋FUN_6f680780（5 参）站 0x6f27626a；三体全为 AGG 族同构直读形聚合体（edi=0xdd→FUN_6f359d40→直读→逐员空门→受理 0 即出→cmovl 取最小→FUN_6f358930）。
2. 五闭包×二源槽形＝十体全家族闭合：每闭包恰一直读形（1f4）一 guard 形（20c）两宿主，实参数逐对一致（620:{0d0,530}/6d0:{170,5e0}/780:{210,690}/900:{350,7e0}/9d0:{3f0,880}）。
3. 三体 caller 全谱：6f2760d0 恰 4 站（总控 cls0 臂 0x6f3664d0/UI 域 FUN_6f376ef0 0x6f376fbb/⑩ FUN_6f3a4af0 0x6f3a4cb8/BEE50 零支 0x6f3bee71）；6f276170 恰 2 站（总控 cls2 第二段 0x6f366551/BEE80 零支 0x6f3beea4）；6f276210 恰 2 站（总控 cls2 第一段 0x6f3664fd/BEEB0 零支 0x6f3beed1）；零 E9/零 imm32。
4. SEH 帧带 11 帧 0x30 步距（0x6f8cd578..7b8）：cls 三体新钉＋cls1 FUN_6f2762b0 观察钉（608）＋AGG 七体复钉；两 0x60 空洞帧＝FUN_6f276490（SEH 0x6f8cd698·全库零档新观察）/FUN_6f276740（SEH 0x6f8cd758·e0250 增补二十二① 在档），两体仅 SEH 观察钉。

## 未决项（沿留移交 R433 起）
①五闭包体级（逐员核·按需）＋FUN_6f2763f0 vt/间接引用通道（R431② 原样）②三邻接体体级＝FUN_6f2762b0（cls1·e0333 臂级已档）/FUN_6f276490（零档新观察）/FUN_6f276740（薄壳支目标在档）③四直调容器语境＋本刀新站宿主 FUN_6f376ef0/FUN_6f3a4af0 语境面（UI/事件域窗）④UI 域 realize 余臂三体（R429④ 原样）⑤三 setter 与 FUN_6f377a50 下游（R429② 原样）⑥FUN_6f635190 参数面（R429③ 原样）⑦键 0x2c/0x2d 偏好业务名（E-0009 表域窗）⑧R422/R426–R428 沿留接转。

## 验证结果（实际输出）
- 探针 evidence/parsers/probe_battle_qcls_ev_r432.py：`--write` 双跑＋`--check` 复跑均 **140 PASS / 0 FAIL**；摘要同哈希 sha256＝10a0cc76c6e919a69d4fc89707a10d079c6a9ff12075b0a3eb741ac723cbe927；摘要 evidence/summaries/battle-qcls-ev-r432.txt。
- 自检红一轮 8 笔全自身钉值缺陷（链尾 test esi,esi 站漏钉×3／xor 站与 [ebp-4]=-1 两站错并×3／SEH 帧距 0x60 空洞未侦察×2），逐笔按实跑真字节修正后复跑全绿。
- 纯取证零码：crates/ 零触碰，cargo 门不适用；全量未跑（多窗口令）。

## 收尾
- 账目：docs/evidence/e0213.md（增补 BATTLE-QCLS-EV R432 节）＋.zcode/plans/battle-parity-ledger.md（R432 节）＋docs/tracks/tr-battle.md（前沿行 R432 置顶·R431 降前序·1:1 锚替换）＋探针/摘要两新件＋本任务记录。三共享档走 BLOBFILE（落位前一刻 HEAD blob 构造·显式 --base·提交前重 fetch）。
- 工作件留 .local/battle-qcls-ev/（recon1/2、inc、blob、assemble）不入仓；EVIDENCE.md/TRACKS.md 索引 token 零触碰；他窗在途件（git status 现读 M/D 件）零触碰零代修零卷入。
