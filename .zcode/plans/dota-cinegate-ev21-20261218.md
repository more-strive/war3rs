# DOTA-CINEGATE-EV21 任务记录（2026-12-18）

## 目标
本窗任务书（DOTA-CINEGATE-EV20 名·调度基点 af0e500e·battle 线取证窗）主刀面＝R492 沿留②③（FUN_6f180060 唯一站宿主体 0x6f181727 域／FUN_6f1837e0 三站宿主域）。开工对账机械核符：该面**已被 R495（81fcaeb8·e0328 增补十九）全量消费**——0x6f181727 站宿主＝FUN_6f181700（R495 extent 补钉 49B 全形·站复验在档）、三站宿主域＝FUN_6f185540 own-body＋FUN_6f186820 extent 补钉闭；R498（ef57d2ae·EV20 名占用者）又闭 R495 沿留②。按调度令「先查库对账已被他窗消费就顺延」＋2026-12-17 深夜令「按令内顺延条款挑真未消费同形件成刀非第 N 笔对账」：主刀改取**台账末节（R498）沿留移交④＝FUN_6f6a1020 own-body 逐句（102B 小体新钉宿主·R498 明注「按需小刀形」）**，刀名谱顺延 **EV21**（EV20 已被 R498 占用），取号 **R499**（台账真身末节现读 R498·零撞号）。

## 证据 ID 与依赖
- 消费/闭合：R498 沿留④（ef57d2ae·台账 R498 节）→本刀 R499。
- 既档 join（引用不重证）：e0328（R498 既钉站 0x6f6a106f∈FUN_6f6a1020／102B 零在档新钉宿主）、e0213（slot15 模型装载/参数回读装载体家族形＋CAgent slot15 基体 FUN_6f038c60 e0178:60＋CSpriteUber 反序列化/装侧＋FUN_6f6a7760/6f6a7700 注册表惰建访问器对＋e0213 R400 vt 0x6fa50c78 slot15=0x6f6bd4a0）、e0279（AnimKind/AnimSub/AnimAttach 叶单例取表器）、e0281（事实⑭五调用全不弹栈垫栈形）、e0210（FUN_6f04d490 wire 读 dword 族）、e0231 摘要（.?AVCWar3Image@@ vft=0x6f970694）。
- 零桥取证：capstone＋PE 直读（testdata/WarcraftIIIFrozenThrone/Game.dll·sha256 e04d1716…0c3a 探针 S0 门）；零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。

## 实现范围（纯取证零码）
- FUN_6f6a1020 extent 补钉＝[0x6f6a1020,0x6f6a1086) 102B/40 条 ret 4＝55 8b ec 标准序言（无 SEH 无 cookie）＋尾后 8B 0xCC＝thiscall（ecx 参对象＋[ebp+8]）。
- own-body 语义链逐句＝CWar3Image slot15 装载覆写体：FUN_6f038c60 基体调用（ecx 原值传递）→vt+0x54 环体恰执行 1 次（esi=0xd0000 单次 0x400 块读·静态分派靶 vt slot21=0x6f038da0·环迭代算术机械对拍勘正侦察期「4 次」手抄错）→FUN_6f35a2f0→FUN_6f6a7730/6f6a7760/6f6a7700 叶单例取表器三连 push 链（全不弹栈）→站 0x6f6a106f call FUN_6f185d80（R498 既钉站·CSpriteUber 装侧·垫栈 0x10 机器闭合 ret 0x10 对合）→FUN_6f04d490 读 dword 落 [edi+0x24]。
- vt 成员身份＝.rdata 0x6f9706d0＝vt 0x6f970694（e0231 既档 CWar3Image vft）slot15（偏移 0x3c）·slot14=0x6f6a1170 对偶·vt-4=0x6fa77098 COL 惯形（.rdata 落节·sig 0）；姊妹类槽机器复验（vt 0x6fa50c78 slot15=0x6f6bd4a0·slot14=0x6f6bda60）。
- caller 谱＝E8 恰 13 九带散布·E9/imm32 恰 0·宿主归容恰 13（全零在档新钉）。
- 账目＝e0328.md 增补二十一节＋battle 台账 R499 节＋tr-battle.md 前沿行 R499 置顶＋探针/摘要两新件＋本任务记录；EVIDENCE.md/TRACKS.md 索引 token 零触碰；crates/ 零触碰；他窗在途件（盘面 M 十件/未跟踪件 main·cmdbar-applier 系列·死窗留盘件）零触碰零代修零卷入。

## 未决项（沿留移交 R500 起）
①FUN_6f185d80 own-body 逐句 895B＝另批按需②FUN_6f186820 五站宿主域 own-body＝按需③FUN_6f186820 own-body 逐句 622B＝另批④vt slot21 静态分派靶 FUN_6f038da0 own-body（0x400 块读执行体·零在档）＝按需⑤slot14 对偶 FUN_6f6a1170 own-body（零在档）＝按需⑥13 caller 宿主 own-body 谱（全零在档）＝另批按需⑦R498 沿留⑤⑥⑦承原样（余站全景历刀自判不值维持/死码 unknown 维持/e0270 归域窗）。

## 验证结果
探针 `evidence/parsers/probe_e0328_cinegate_ev21.py` **68 PASS / 0 FAIL**（S0 sha 门＋E1 extent/序言/尾填充＋E2 逐句站表 30＋rel32 解码/环迭代算术/垫栈机器算术＋E3 caller 三通道/13 宿主归容＋E4 vt 身份/COL 11 断言＋E6 姊妹槽 2＋J1 六档十断言既档 join）＝`--write` 双跑＋`--check` 复跑 EXIT=0＝摘要 sha256 `81f1fa6630e0fade1a5f33d124c7d8d6e645bebb2a55021d3f9caac81839f42e`（2536B 纯 LF）＝自检红两笔均自身面（环迭代算术手抄错被机械对拍勘正为恰 1 次／COL 落节一次性脚本笔误被节表真值勘正为 .rdata＝机器读数为准钉值修正）。纯取证零 crates（cargo 门不适用）；**全量未跑（多窗口令）**。
