# BATTLE-UIREAL-EV 任务记录（2026-12-17·对账核转收班窗）

## 目标

任务书面＝battle 台账 R433 沿留⑤（R429④ 三度照录接转）「UI realize 余臂三体 FUN_6f376020/6f375100/6f377960 体级全转录」为主＋沿留③「四直调容器语境＋站宿主语境面」为辅（R434 起）。本窗开工后独立完成零桥 recon 与探针，落库前对账发现任务面已被接棒窗消费＝**转对账核转窗**，零重复落库。

## 对账经过与处置

1. **开工对账**：fetch 后 origin/main=ec5ef1d2；前身 BATTLE-QCLS-EV2（sess_997d3eb9）idle 已收班无撞车；台账真身末节现读 R433＝取号 R434；REA 桥冷（驱动未运行）＝走零桥 capstone 通道。
2. **独立 recon（本窗完成）**：三臂体全形零桥转录（FUN_6f376020 [0x6f376020,0x6f37616d) 333B/113 条·ret 0x18·无 SEH／FUN_6f375100 [0x6f375100,0x6f375216) 278B/93 条·ret 0xc·SEH 0x6f8dc420／FUN_6f377960 [0x6f377960,0x6f377a4f) 239B/81 条·ret 0x10·无 SEH）；caller 谱＝三臂 E8 各恰 1 站全在分派体 FUN_6f3752c0（0x6f375358/0x6f375385/0x6f3753d8）、E9/imm32 全零＝核专属臂；分派体码域 [0x6f3752c0,0x6f3753f4) 308B 逐站平铺＋两级跳表/byte 表三值集；常量槽 join＝[0x6fa4a684]=0x000d00c6（OrderId unroot·全镜像恰 1 站 0x6f3779cc）/[0x6fa4a614]=0x000d0003（OrderId smart·全镜像 12 站 4 宿主）；错误路径三臂同构（FUN_6f668e40 ret 无清理＝FUN_6f34fc10 第三栈参遗留槽形）；容器语境＝RTTI vtable 0x6f98e0ec=.?AVCSelectMode@@（vt+0xc=FUN_6f3756a0）/0x6f98be80=.?AVCTargetMode@@（vt+0xc=FUN_6f3a09b0·slot3 事件跳表 13 路）＋FUN_6f376ef0 点坐标 smart 预检体＝FUN_6f376eb0/6f376e40 双薄壳路由。
3. **本窗探针**（留盘件，后被接棒窗收编）：evidence/parsers/probe_battle_uireal_ev.py 逐站全覆盖平铺口径 **575 PASS / 0 FAIL**＝`--write` 双跑＋`--check` 复跑同哈希 sha256 `407532e9cfb07709a8e8e237651b5d5ec188c614246957c94e34c6fbd16a7471`→evidence/summaries/battle-uireal-ev-r434.txt（49 行纯 LF）；自检红两笔全自身钉值缺陷（ret 站址漏位手抄×1／薄壳平铺上界含 int3 垫×1）逐笔真字节修正。
4. **落库前重 fetch 撞号裁定**：HEAD 前移至 0cff46d0；台账末节现读 R439；**R434 已被 DOTA-SPECEFF2-W 占用（写码窗·与本窗零内容交集）且 R435（c62daeb4，BATTLE-UIREAL2-EV）＝接棒窗在本窗判死窗口期完整消费了本任务面**（沿留⑤＋③同面；其对本窗留盘探针「机械面钉值零改动·自拟名四处按在档正名勘正」收编为 probe_battle_uireal2_ev.py＋battle-uireal2-ev-r435.txt＝732 PASS＝继承本窗 575＋接棒补钉 157；本窗原名两件被移出仓树留 .local）＝按「先落库保号、后到让号」与 [[war3rs-briefing-stale-scope-consumed-check]]「已消费」形态＝**本窗让号且零重复落库**：三共享档增量（e0213 增补节/台账 R434 节/tr-battle 前沿行）blob 构造作废不提交。
5. **抽核确认（对账核转窗职责）**：R435 落库定谳与本窗独立 recon 逐项对拍零冲突＝三臂体界/条数/SEH/ret 形、0x400 门、unroot 恒走直读形、{740,2b0}/{040,490} 宿主对、FUN_6f3ae810 发送体链尾、FUN_6f6687d0 引用对链→vt+0x244→FUN_6f3c33e0+FUN_6f356ac0、分派体 308B 平铺与三臂单站、unroot/smart 两常量槽、RTTI 两类名、错误路径第三栈参遗留槽形、计数包裹 FUN_6f359d40/6f358930 全形；R435 另有正名增量＝FUN_6f668e40=GetUnitRace（e0318:60 join·本窗按零档 callee 处理的题名面被其闭合）与两勘正候选登记（e0335:45/e0340:160·登记不翻原文）。

## 证据 ID 与依赖

- 消费：E-0213（R429–R433 各节·零重证）；E-0250 事实K 沿留⑬（smart=0xd0003）/E-0310 Q4（unroot=0xd00c6·order_table.rs）/e0335（FindButton/CSelectMode/CTargetMode vt）/e0333i+G4（选集容器/计数包裹/cookie）/e0313④（slot3 跳表）/e0325（FUN_6f0576f0 模态窗查询）/e0340（FUN_6f668e40/FUN_6f392c10）/R429⑥-b（0xa0010 链）/R433（{740,2b0}/{040,490} 宿主站）。
- REA 依赖：零 job（桥冷＝零桥 capstone 通道）；零 War3.exe 启动/attach；零运行期探针；零视觉判读；零 unicorn/执行台。

## 实现范围

纯取证零码；crates/ 零触碰。本窗产出＝独立 recon 工作件与探针（留盘 .local/battle-uireal-ev/ 与仓树探针/摘要两件·后者已被接棒窗收编改名）＋本任务记录（对账核转收班件·唯一提交件）。

## 未决项

- 本窗无新增未决；R435 沿留链（①七闭包②FUN_6f276040③六宿主逐句④FUN_6f37ced0⑤setter⑥FUN_6f635190⑦键 0x2c/0x2d⑧R422/R426–R428 接转⑨路由器余臂＋运行期他机件＋两勘正候选裁定）由 R437/R438/R439 节接续维护，以台账末节现读为准。

## 验证结果

- 本窗探针：575 PASS / 0 FAIL（rc=0）；--write 双跑＋--check 复跑同哈希 sha256 407532e9…7471（真跑输出，留档 .local/battle-uireal-ev/{run4,w1,w2,c1}.txt）。
- R435 抽核：HEAD 树 e0213 增补节关键钉值逐项与本窗 recon 对拍零冲突（见「抽核确认」）。
- 全量未跑（多窗口令）＝本窗纯取证零 crates，cargo 门不适用；evidence_index_format 未跑（EVIDENCE.md/TRACKS.md 索引 token 零触碰）。
- 提交件＝本任务记录单件；提交前 sentinel --fix；push 后 git status --porcelain 复核无本窗残留。
