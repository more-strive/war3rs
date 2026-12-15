# 任务记录：EDGE-PUMP2-EV 注册域四微项续取证窗（battle 台账 R390·纯取证零码·零 REA job 桥冷零桥）

日期：2026-12-15　模型：GLM-5.3-Flash　分支：main

## 目标

消费 battle 台账 R389 节（2f6db495·EDGE-PUMP-EV）沿留移交四微项，零桥 capstone 通道续取证：
①FUN_6f056e20 注销核体级②FUN_6f02fc20 类型树查询体级③CGameUI vt+8 注册方法体级④FUN_6f350ed0·FUN_6f355730 挂接宿主域身份。

## 证据 ID 与查库先行

- E-0141（e0141 摘要·FUN_6f056e20 完整体级转录 0x6f056e20..0x6f056fa8）＝①销案材料
- E-0239 事实4（FUN_6f02fc20 父链递归定谳＋[节点+0x78]）＋E-0257＋E-0340 勘误候选＝②销案材料
- E-0094 收口注记/E-0101 事实②/E-0133 前置体/E-0338 vt[2] 定谳（槽2 全链：FUN_6f056af0 薄门→FUN_6f0565e0 懒建 142B→FUN_6f056b10 注册核 336B）＝③在库四档
- E-0340 L565（FUN_6f350ed0 69B/3blk 体级）＋E-0333 L725（FUN_6f1c58b0 slot5 apply→观察槽换装）＝④对合面
- E-0231（CGameUI vtable=0x6f98c3ec RTTI 定名＋CObserver 槽2 共享读法）＋E-0213（R389 增补 EDGE-PUMP-EV）＋e0193a 事实B＝join 面

## 资源/REA 依赖

- 零 REA job（桥冷＝零桥 capstone 通道）；零 War3.exe 启动/attach；零运行期探针；零视觉判读；零 unicorn/执行台。
- testdata/WarcraftIIIFrozenThrone/Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a（探针 T0 复验一致）。
- 前窗留盘工作件 .local/cam-edge-ev4/（explore1-10）零改动零入仓。

## 实现范围（纯取证零码）

- 探针 evidence/parsers/probe_edge_pump2_ev_registration_domain.py：T0 哈希自检／T1 CGameUI vt 直读＋slot2 注册方法全形／T1c 两 callee 复验／T2 注销核字节复验／T2b detach 臂四站实参序列／T3 类型树查询复验／T4 FUN_6f355730 全形＋caller 普查／T4b 两函数 caller 普查／T4c FUN_6f350ed0 体复验／T5 函数指针面普查。
- 摘要 evidence/summaries/edge-pump2-ev-registration-domain-20261215.txt（--write/--check 双跑同哈希 88c81e69…17db）。
- e0213.md 增补节（BLOBFILE 自 HEAD blob LF 尾追加）；台账 R390 节；tr-battle 前沿行 R390 插入。

## 定谳摘要

- ①销案＝E-0141 转录 join＋字节复验钉全中＋形参序 (host,桶键,观察者) 精化（detach 臂 push obj→push 键 机械定谳）；[ebp+0xc]==0＝按键摘链全部（e0101 join）；节点域 {+0 环,+4 键,+8 观察者}。
- ②销案＝E-0239 事实4 join＋四钉复验（自递归 0x6f02fcc6／[节点+0x78]／缓存 +0x14/+0x18）＋新 callee 五件（FUN_6f17a710×2/FUN_6f021bd0/FUN_6f0352a0/FUN_6f034320）。
- ③主定谳＝CGameUI 主表 0x6f98c3ec vt+8 slot2=FUN_6f056af0（直读机械证实·e0231 CObserver「同槽」读法在主表对合）；薄门 push 1→FUN_6f0565e0（懒建·池 0x6fbb8770）→尾跳 FUN_6f056b10 注册核；注册核栈参序 (桶键,键/载荷,观察者)＝attach 站 push obj→key→key 机械定谳＋用站 0x6f056bb6/0x6f056c1d/0x6f056c25；键域注册宿主语义＝CObserver 共享哈希注册槽三族同基座。
- ④主定谳＝同域孪生：FUN_6f350ed0＝带参换装（E8 恰 1 站 0x6f1c599c∈FUN_6f1c58b0＝CGameWar3 slot5 apply·e0333 join）；FUN_6f355730（0xFAB）＝无参 'mac+' 域借出换装（旧柄 'lga+' 字面门 0x6f355760→释放；借出链 FUN_6f343180×3→FUN_6f0219f0→FUN_6f038b20→FUN_6f1012b0→[eax+0x54]（e0239 事实5 同构）；tag 自证校验 vt+0x1c＋FUN_6f02fbf0；换装幂等门→refcount→FUN_6f343460 缺省复位→FUN_6f357810([edi+0x254],1) attach）；FUN_6f355730 静态孤儿两通道负结论（E8/E9 零＋全节 imm32 零）。

## 未决项（沿留移交 R391 起）

①FUN_6f056b10 注册核 336B 全形逐段语义（e0338 在库；本窗复验窗 0x160 头段）②FUN_6f355730 尾臂 FUN_6f771125 身份（只钉站 0x6f355821）③FUN_6f355730 静态孤儿运行期可达性（运行期他机）④产品接线维持 R349 口径（运行期源闭合后归写码窗）＋R388 沿留①④⑤⑥原样照录维持。

## 验证结果

- 探针 --write：38 PASS / 0 FAIL（rc=0），摘要 sha256 88c81e69acdb383130247abcda69d31cfb4f8ae8ff477877f0898c082e0517db。
- 探针 --check：same=True 同哈希（rc=0）。
- 自检红 13 笔全自身缺陷修正后全绿：capstone op_str 带空格匹配坑（'+ 0x254' 形）复发、call rel32 目标两度心算错（−0x8CDE/−0xFDEE 皆误，机械解 −0x9CDE 为准）、字节窗长度错（7B 窗非 5B）、栈参机械解公式错、+0x1b4/+0x3bc 不在体改登记事实。
- 纯取证零 crates＝cargo 门不适用；全量未跑（多窗口令）。
