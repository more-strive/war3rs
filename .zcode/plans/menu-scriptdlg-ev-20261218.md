# MENU-SCRIPTDLG-EV 任务记录（2026-12-18·menu 台账 R476·MENU-KEYNAME-EV 会话第 2 次续棒）

## 目标（续棒面路由）
R474 沿留②「ScriptDialog/TimerDialog 显示链深体四件＝e0278⑤ 原样」（续棒令指派·glue 域窗本轨面）：FUN_6f357250/FUN_6f34d020/FUN_6f3553e0/FUN_6f3b1c30 四件 own-body 逐体定谳。纯取证零码（零桥 capstone＋PE 直读·零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台）。

## 对账
- 前棒＝801657a7（R474·MENU-COCREG-EV ac090/ac0d0 callers 簇宿主归属）＝开工 HEAD 现读 fd342e37（MENU-DLGBTN-EV R475 已落）＝台账末节 R475 取号 **R476** 零撞号。
- **批号核**＝批 j 已被 MENU-DLGBTN-EV R475 落库、批 k＝本会话前棒 R474→本棒取**批 l** 零撞号。
- 查库先行＝e0278⑤ 未决原文＋e0313「体未逐」触点登记＋e0311/E-0177/E-0196/E-0166/e0264 既档 join＝四体 own-body 全库零在档＝空洞成立。
- 基线哈希 Game.dll e04d1716…0c3a 动前实跑一致（探针内置断言）。

## 证据 ID
E-0246（本刀增补批 l 落档）·e0278⑤（面①⑤ natives 调用链既档）·e0313（+0x39c 触点登记·体长粗估勘正候选）·e0311（SetMultiboard/SetLeaderboard 身份 join）·E-0177（FUN_6f0bcb50 重锚名）·E-0196 事实①（FUN_6f350a70 getter 前站收口）·E-0166（SetText 同族）·e0264（FUN_6f30e9a0 选圈门）·R474 批 k（ac090/ac0d0 注册站 join）。零新 REA job。

## 资源/REA 依赖
- Game.dll testdata 真字节。
- 复用 evidence/parsers/probe_e0250e_cells.py（Img 定界/func_end_off/锚点·先例 probe_e0250e_bodies.py）。
- .local/menu-keyname-ev/ 工件（run_l1/l2 日志）不入仓。

## 实现范围
- **FUN_6f3b1c30**（DialogSetMessage 文本写后端·0x5cB/30 条 SEQ 逐条）：串容器 [esi+0x174]←FUN_6f051310；文本帧 [esi+0x170]←FUN_6f0aa130 SetText（E-0166 同族）＋slot53 显/slot52 隐对；arg2≠0→FUN_6f3abe40 重排。
- **FUN_6f357250**（DialogDisplay UI 帧创建后端·0x10dB/63 条 SEQ 逐条）：CGameUI+0x3b4 单显示槽（旧帧 slot54 换出 TRefCnt）·FUN_6f30e9a0 门/FUN_6f350a70 前站/FUN_6f0bcb50 重锚·SetPoint(4 CENTER·父帧 +0x3bc·栈参 float)·ac0d0(0xf0101)/ac090(0xf0102) 注册站（R474 join）·+0x244 handler 回链·FUN_6f356ac0/FUN_6f3abe40 尾。
- **FUN_6f34d020**（TimerDialogDisplay 显·0x202B＝e0313 粗估 0x210B 勘正候选）：容器三联 {+0x398 容量,+0x39c 计数,+0x3a0 数组}·命中 no-op·建锚支（Multiboard/Leaderboard 框 e0311 join·float 常量族）·vt slot53 显·TRefCnt 追加·FUN_6f354ba0 重分配（新钉 0xcbB）。
- **FUN_6f3553e0**（TimerDialogDisplay 隐·0x237B＝e0313 粗估 0x260B 勘正候选·SEH）：命中→邻项重排锚（双支）·TRefCnt 数组移除 memmove 形·FUN_6f3560d0 收缩（新钉 0x93B）·vt slot52 隐·SetMultiboard/SetLeaderboard 刷新对（e0311 join）·FUN_6f0bd630 布局原语（新名沿留）。
- **上游单 caller 双向闭链**：四件各恰 1 E8（0x6f22be79/0x6f22b923/0x6f22bedc/0x6f22bee8）∈FUN_6f22be40 0x55B/FUN_6f22b910 0x1cB/FUN_6f22bea0 0x54B 三核＝e0278 面①⑤ 机器闭合。
- **新钉两体**：FUN_6f2147e0 对话框 UI 上下文惰取门（0x29B）/FUN_6f3abe40 尺寸重排体（0x1f7B·ARCHIVE-ZERO）。
- 落档：e0246.md 增补批 l＋台账 R476 节＋tr-glue 前沿 R476 置顶。crates/ 零触碰·索引 token 零触碰。

## 未决项
- FUN_6f051310 串赋值/FUN_6f354ba0 重分配/FUN_6f3560d0 收缩/FUN_6f356ac0/FUN_6f0bd630 五件体级（extent 已钉·按需域窗）。
- CGameUI +0x244 handler 帧/+0x3bc 默认父帧/+0x3b4 显示槽业务名（CGameUI 域窗·e0311 多面板域邻）。
- e0278⑤ 另半「限时文本 HUD 写对 FUN_6f34f3a0/6f357640 体级」原样（glue 域窗）。
- R474③④/R472①③⑤⑥/R471③④ 沿留原样。

## 验证结果
- probe_e246l_scriptdlg_ev.py **23/23 PASS**；双跑同哈希 **10e5e32fde65020a9eb8f88a298b067977f14a88f887025efeed6e7df6470290**（摘要 3825B 纯 LF·run1==run2 stdout 全等）。
- 自检红两笔全自身面修正（机器读数为准）：S3 体界钉值 0x22c→0x222 笔误；S4 站 0x6f3554f9 数组取项 op_str 手抄错。
- cargo 门不适用（索引 token 零触碰＝evidence_index_format 不适用）；全量未跑（多窗口令）。

## 共享档增量
docs/evidence/e0246.md（增补·批 l 节）＋.zcode/plans/menu-parity-ledger.md（R476 节）＋docs/tracks/tr-glue.md（前沿 R476 置顶前插）——BLOBFILE 自落位前一刻 HEAD blob 构造（纯 LF 逐档核对）·显式 --base·提交前重 fetch。
