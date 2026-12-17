# DOTA-CINEGATE-EV23 任务记录（2026-12-18·续棒第三刀）

## 目标
续棒令取 R501 沿留③＝slot14 对偶 FUN_6f6a1170 own-body。fetch 后台账末节现读 **R502**（他窗 EV20 续棒二已先落库＝闭 R500 沿留② FUN_6f186820 own-body 逐句——正是调度令我勿取的面；其移交行②明注「slot14 对偶 FUN_6f6a1170 own-body＝留后续」＝本面编号既预留）＝取 **R503** 闭 R502 沿留②。刀名谱顺延 EV23。两形查库（FUN_/0x）＝FUN_6f6a1170 仅本窗 R499 既档提名（e0328 增补二十一＋ev21 摘要）＝零消费空洞成立；件名空间核查 ev23 零冲突（R500 撞名教训守则）。

## 证据 ID 与依赖
- 闭合：R502 沿留②（EV20 续棒二刀）→本刀 R503；引用基 R499 定谳③（slot14=0x6f6a1170 对偶既钉）＋R501（slot21 对偶位谱）。
- 既档 join：e0213（slot14 模型装配/参数同步体家族形·set 族 0x6f04e0xx／FUN_6f0390d0＝CAgent slot14 基体·重销毁带／FUN_6f186330＝CSpriteUber 存档序列化/设侧＋FUN_6f185d80 反序列化/装侧对偶对／FUN_6f04e110 dword 写 set 族）、e0178（row14 0x6f0390d0 重销毁带＋row20 0x6f039300 注册/注销带）、e0279（存档序列化/反序列化对）、blight-ev2-static（0x6f039300 31 条 dump）。
- 零桥取证：capstone＋PE 直读（Game.dll sha256 e04d1716…0c3a 探针 S0 门）；零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。

## 实现范围（纯取证零码）
- extent 补钉＝[0x6f6a1170,0x6f6a11b8) 72B/30 条 ret 4＝55 8b ec 标准序言（无 SEH 无 cookie）＋尾后 8B 0xCC＝thiscall。
- own-body 语义链逐句＝CWar3Image vt slot14 专有覆写体＝e0213 slot14 家族形实例：FUN_6f0390d0 基体调用（ecx 原值传递）→vt+0x50 环体恰 1 次（esi=0xd0000 单次 0x400·静态靶 slot20=0x6f039300＝CAgent slot20 注册/注销带基体·与 slot15 vt+0x54 对偶偏移 −4）→FUN_6f186330（CSpriteUber 序列化/设侧·ecx=&[edi+0x28]/edx=ebx·与 slot15 FUN_6f185d80 反序列化侧对偶·同容器）→FUN_6f04e110 set 族 dword 写出 [edi+0x24] 值（尾 ret 4 自弹＝pop edi 实为寄存器恢复 ABI 机械闭合·与 slot15 FUN_6f04d490 读入成读/写对偶域）＝**slot14 保存方向 vs slot15 装载方向对偶体对**。
- caller 谱＝E8 恰 11 八带散布·宿主归容恰 11（全零在档新钉）·E9/imm32 恰 0。
- vt 落位谱＝全文件 dword 恰 1 处＝唯一 vt 表 0x6f970694 +0x38＝**CWar3Image 专有覆写**（vs slot21 基体广域共享 1077 表强对照·R501 复验随证）。
- 账目＝e0328.md 增补二十五节＋台账 R503 节＋tr-battle.md 前沿行 R503 置顶＋探针/摘要两新件＋本任务记录；EVIDENCE.md/TRACKS.md 索引 token 零触碰；crates/ 零触碰；他窗在途件零触碰零卷入。

## 未决项（沿留移交 R504 起）
①FUN_6f186820 五站宿主域 own-body＝R502 移交①调度另派②FUN_6f1816a0 own-body＝按需③FUN_6f12f630 own-body＝按需④13 caller 宿主 own-body 谱（FUN_6f6a1020 的 13 站＋本刀 11 站）＝另批按需⑤FUN_6f037be0 链遍历出参体 own-body＝按需⑥R501/R502 沿留余项承原样。

## 验证结果
探针 `evidence/parsers/probe_e0328_cinegate_ev23.py` **53 PASS / 0 FAIL**（S0＋E1 extent/序言/尾填充＋E2 逐句站表 24/环迭代算术/vt 静态靶/对偶位复验/FUN_6f04e110 ABI cross-check＋E3 caller 三通道/11 宿主＋E4 落位谱 6 断言含 slot21 1077 对照＋J1 八断言六档既档 join）＝`--write` 双跑＋`--check` 复跑 EXIT=0＝摘要 sha256 `dba9a6d42094bc58b0c218358980975edeccabf377353cf50389029bc9112a45`（2529B 纯 LF）＝自检红一笔自身面（既钉断言串写成了摘要文件形态「slot14=0x6f6a1170 对偶」而 e0328 增补二十一原文为「slot14 对偶＝0x6f6a1170」＝按原文勘正）。纯取证零 crates（cargo 门不适用）；**全量未跑（多窗口令）**。
