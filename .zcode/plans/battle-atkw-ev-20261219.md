# BATTLE-ATKW-EV 任务记录（2026-12-19）

- **窗口身份**：battle 台账同轮第二窗（纯取证零码·对账核转形），模型 GLM-5.3-Flash，调度基点 HEAD=ad5562c0d，取号 **R559**（任务书谱号；台账末节开工现读 R557，「第559轮」pickaxe 零命中）。
- **目标**：tr-battle.md 待取证① 攻击域残两件静态取证——「非阻塞写站 152 候选全表去噪」＋「`0xa9/0xaa` 命名标签」（R67 A1-EV 增补七残余非阻塞项）。

## 证据 ID 与依赖

- **E-0340**（docs/evidence/e0340.md，2026-12-12 契约闭合）：主节＝R247 BATTLE-NATIVE-EV 152 站全表噪声甄别＋0xa9/0xaa 命名面；增补二＝R250 E-0340EV2 位串域定名/morph 链/峰值链/0xa9/0xaa 消费链/D2 批注；增补三＝R252 E-0340EV3 morph callers 逐体/getter 族/五槽读方普查/虚槽定位；增补四~七＝R256/R258/R261/R264 收账链（增补六⑥七条收账）。探针双跑同哈希在档（probe_e0340.py 65/65、probe_e0340ev2.py 84/84、probe_e0340ev3_static.py 65/65、probe_e0340ev3_slk.py 9/9、probe_wsim_ev15_static.py 103/103、probe_wsim_ev16_static.py 253/253）。
- **E-0257 增补六/七**（R32/R67）：任务面两件的原始出处（沿留②＝152 噪声剔除、沿留③＝0xa9/0xaa 命名标签）。
- **E-0309**（报错码族 join 靶）、**E-0242**（0x80268 键域）、**E-0247**（峰值 label 勘误候选）、**E-0333**（格 join）：E-0340 链内已 join 的邻域档。
- **R400 CTARGET-TAIL-EV2**（2026-12-16，tr-battle 已取证行）：同面查库核销先例（自述「152 站去噪＋0xa9/0xaa 查库核销＝已闭（e0340.md L1 契约闭合·L23 152/152 全解）」）。
- 零新 REA job、零新 E-ID；Game.dll testdata/WarcraftIIIFrozenThrone/Game.dll sha256 动前实跑一致＝e04d1716…0c3a。

## 对账裁定（本窗核心产出）

任务面两件 **全数命中在库证据·零重证·引用即闭**：

1. **「152 候选全表去噪」已闭**：R247 站表盘点四 pattern 39/31/47/35＝152 唯一站址，resolve 复钉 135/135 双通道全等（85 宿主）＋5 孤儿三岛定谳；Capstone 152/152 全解（e0340.md L23）；FP8 编码巧合 5 站机械剔除；分类八类 152=2+13+1+10+51+65+5+5；增补六 12 站勘正 5 站翻 CPlayerWar3+0x248 峰值域。R250 位串域定名（CUnit+0x248＝分类位和 12 词位表 0x6fb69e98／+0x24c＝targType&0x1e）＋A3 FUN_6f653220=morph/Chaos 类型替换实现体定谳。R252 getter 族 68 体＋五槽 524 读站精化。R256~R264 绑定表/resolver/morph 位表/复合门消费域收账。
2. **「0xa9/0xaa 命名标签」已闭**：R247 ⑧ E-0309 报错码族 0x6f3dcee0 join（fact D 判读升格＝0xa9 item 前置拒／0xaa 物品栏拒）；R250 消费链静默闭合（归一体 FUN_6f4e69f0 白名单直通/0x73 兜底）；R252 虚槽定位（CAbilitySoulTrap vt slot251）；**文案映射三轮复查零线索＝闭账维持 UNPROVEN**（档注再开须运行期/harness 通道——静态取证窗不可达，非本窗可做）。
3. 落码消费已承接＝WSIM-W10 R251 起十一消费注记（W1' 位串域落 unit_attrs、W2' 峰值链落 economy、W3 判读标签注释级、W4~W7 随增补三~六）。EVIDENCE.md E-0340 行开发列「契约闭合｜部分…WSIM-W11–W30 消费」在档一致。
4. **陈旧行裁定**：tr-battle 待取证① 行仍列两件为待取证＝陈旧（R247 起已闭、R400 已核销）——本窗把该行 ① 子句翻面为闭态（引用 E-0340 链＋R400 先例），前沿行置顶 R559 对账行。待取证行其余子句（②运动线等）零触碰。

## 实现范围

- docs/tracks/tr-battle.md：两处行级编辑（前沿 R559 行 1:1 前插于第一条前沿行之前；待取证① 子句行内替换），其余字节恒等（构造脚本断言锁死：CR 守恒 0、行数 +1、插位/替换位唯一、尾部逐行恒等）。
- .zcode/plans/battle-parity-ledger.md：R559 节尾追加。
- .zcode/plans/battle-atkw-ev-20261219.md：本任务记录新件。
- EVIDENCE.md 零触碰（无新 E-ID、index 行零改动，evidence_index_format 无需跑）；crates/ 零触碰；他窗在途件（sdbhost20 两件幻影 M、CWIRE-EV 在途任务记录 ??）零触碰。

## 未决项

- 本刀任务面闭合，零新沿留。E-0340 档既有沿留余量原样沿守不动（五槽 502 站逐站类名批注、FUN_6f57dac0 余三 vtable 槽、morph 两大体 raw 待按需转录、blighted 词表位语义归 E-0259/E-0278、resolver FUN_6f6cbb20 逐句展开、D2 活实例命名＝运行期事实、0xa9/0xaa 文案映射 UNPROVEN 须运行期通道）——均属 E-0340 档沿留序，非「152 去噪＋0xa9/0xaa」两件范围。

## 验证结果

- 纯取证零码对账核转刀＝无 cargo 面；未跑全量（多窗口令）。
- Game.dll sha256 动前实跑一致（e04d1716…0c3a）；sentinel clean。
- blob 构造断言全过（两档 CR=0、tr-battle 未触区字节恒等、台账尾追加纯 LF）。
- 零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台。
- 提交：BLOBFILE PATH=blob 等号形＋显式 --base（构造基=ad5562c0d；提交前重 fetch 核构造基==提交基），push 后复核 origin/main。
