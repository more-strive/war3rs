# BATTLE-MMMOD-EV 任务记录（battle 台账 R458，2026-12-17）

## 目标

续棒令第四刀（R457 落库 5cc09c6c 后自任接续）：battle 台账末节 R457 沿留①②同域一并闭合＝**FUN_6f0464f0 施加核＋FUN_6f0467d0 时长装载两体全形**（MovementModifier 域深链）。纯取证零码零 REA job（零桥 capstone PE 直读）。

## 对账与取号

- fetch 后 HEAD=e7df781f（本地未推笔＝MENU-MEASURE-EV 续棒四 menu 域·零交集；origin/main=8215683f）＝battle 台账末节仍 R457＝**取号 R458 零撞号**。
- 查库先行：两体与 0x6f10c8c0 全库零在档＝空洞成立；FUN_6f1012b0 借出链在档对合（e0213 §④ 'mac+' 借出同构＋R453 引用）＝引用不重证。

## 定谳要点（详 docs/evidence/e0213.md 增补三节）

1. **FUN_6f0464f0 施加核全形**＝[0x6f0464f0,0x6f0465bc) 204B·ret 8（sha 750a3c5c…）：cookie 守卫＋尾校验 FUN_6f771125；p2 经 FUN_6f037350({+0xc,+0x10}) 解析→'agl+' 门 cmove→esi=AGILE 对象；**栈上 10 dword 请求块＝'^mod'(0x5e6d6f64)＋'mvp`'(0x6070766d) 双 tag 首钉**＋六 dword DAT 填充＋[-8]=[-0xc]=−1＋**方向位＝[esi+0x14]&0x80000000==0∧p3==2→[-0xc]=−2**（R457「符号位×2」闭合）；FUN_6f1012b0(请求块,1,1) 借出→实例 [+0x14]/[+0x18]→新对象 [+8]/[+0xc]（覆写 R346⑥ 初值 −1/−1）→vt+0x1c(新对象,AGILE 对象,实例) 施加终站。'^mod'/'mvp`' 双 tag＝全库首钉。
2. **FUN_6f0467d0 时长装载全形**＝[0x6f0467d0,0x6f0467ee) 30B·ret 4（sha 9c80b9f7…）：p1 子格解析→FUN_6f10c8c0(对象,时长,0,0) 时长写核（callee 沿留）。**[0x6fb59730] 缺省值语义闭**＝时长参数终进 0x6f10c8c0 对象域写；缺省数值＝BSS 运行期静态零读（不猜）。

## 未决项

FUN_6f10c8c0 写核体级＝深链窗按需；'^mod'/'mvp`' AGILE 类型语义名＝AGILE 类型窗按需；FUN_6f1012b0 请求块布局＝深链窗按需；FUN_6f0d2370 体级＝R453/R455 沿留③原样；R346⑨b/c 运行期件原样。

## 实现范围

纯取证零码：crates/ 零触碰；EVIDENCE.md/TRACKS.md 索引 token 零触碰。新增件：evidence/parsers/probe_battle_mmmod_ev.py、evidence/summaries/battle-mmmod-ev.txt、.zcode/plans/battle-mmmod-ev-20261217.md（本件）。共享档增量（BLOBFILE 自 HEAD blob e7df781f 纯 LF·显式 --base）：docs/evidence/e0213.md（增补三·+9 行）、.zcode/plans/battle-parity-ledger.md（R458 节·+8 行）、docs/tracks/tr-battle.md（R458 前沿行置顶·+1 行）。工作件留 .local/battle-settleval-ev/ 不入仓。

## 验证结果（实际输出）

- 探针：`python -I evidence/parsers/probe_battle_mmmod_ev.py` → **TOTAL 15 checks: 15 PASS / 0 FAIL**；`--write` 双跑＋`--check` 复跑同哈希 sha256 `d42376a0e1c3e1d2288059ff30111a561234f0bea5682d5e91e38c788998bad9`。
- 自检红两轮 3 笔全自身检查式缺陷（mov imm32 立即数偏移＝c7 45 d0 头后三字节/tag LE 字节序笔误/extent 窗 ret 跨窗复发）逐笔修正，机器读数为准，钉值零改动。
- cargo 面不适用（纯取证零 crates）；全量未跑（多窗口令）。
- 行尾守恒：三共享档 BLOBFILE 纯 LF 增量（+9/+8/+1），UTF-8 合法＋尾字节完整，显式 --base，提交前重 fetch。
