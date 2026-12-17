# BATTLE-TWNCH-EV 任务记录（battle 台账 R462，2026-12-17）

## 目标

续棒令第八刀（R461 落库 8535cbb4 后自任接续）：battle 台账末节 R461 沿留①＝**FUN_6f108da0 通道槽址选择器＋FUN_6f10aa60 tween 节点分配/链入两体全形**（tween 通道/节点静态面）。纯取证零码零 REA job（零桥 capstone PE 直读）。

## 对账与取号

- fetch 后 HEAD=origin/main=18414ab4（battle 台账末节仍 R461·姊妹写码窗 DOTA-DEATHFLAG-W 未落账）＝**取号 R462 零撞号**。
- 查库先行：两体全库零在档＝空洞成立；FUN_6f04d150/FUN_6f0327b0 在档（E-0231/E-0017 系）＝引用不重证。

## 定谳要点（详 docs/evidence/e0213.md 增补七节）

1. **FUN_6f108da0 [0x6f108da0,0x6f108db9) 25B·ret 4＝通道槽址选择器（精化 R461「查找/创建」记法）**＝[this+0x14]&0x80000000 符号位→eax=单例+0x14（正通道）/单例+0x68（负通道）＝通道槽址返回（单例 [0x6fbc5fb0] 由调用方 FUN_6f109e40 装载 ecx）。
2. **FUN_6f10aa60 [0x6f10aa60,0x6f10aadd) 128B·ret 0x14＝tween 节点分配/链入**＝自由节点链头 [edi+0x38]→空则 FUN_6f04d150(edi+0x24,−2,−2) 摘取/非空链头推进→[edi+0x3c] 计数++→节点九域初始化（[+0]=0/[+4]=p3 值（[ebp+0x14] 解引）/[+8]=DAT_6fbb81d4/[+0xc]=edi 通道回链/[+0x10]=0→0x20000/[+0x14]=p4/[+0x18]=p1/[+0x1c]=[p2] 解引）→FUN_6f0327b0(edi+4,节点) 链入→eax=节点。五参序＝p1→[+0x18]/p2 解引→[+0x1c]/p3 值→[+4]·指针→[+8]/p4→[+0x14]。

## 消费契约

tween 通道/节点静态面：FUN_6f108da0 选择器返回单例 +0x14/+0x68 槽址；FUN_6f10aa60 九域节点初始化（通道回链 [+0xc]＝通道槽基址）——深链消费先读本节。

## 未决项

FUN_6f04d150 摘取体/FUN_6f0327b0 链入体＝E-0017/E-0231 域窗按需；通道槽布局（单例 +0x14/+0x68 双通道全域）＝深链窗按需；FUN_6f0d2370 体级＝R453/R455 沿留③原样；R346⑨b/c 运行期件原样。

## 实现范围

纯取证零码：crates/ 零触碰；EVIDENCE.md/TRACKS.md 索引 token 零触碰。新增件：evidence/parsers/probe_battle_twnch_ev.py、evidence/summaries/battle-twnch-ev.txt、.zcode/plans/battle-twnch-ev-20261217.md（本件）。共享档增量（BLOBFILE 自 HEAD blob 18414ab4 纯 LF·显式 --base）：docs/evidence/e0213.md（增补七·+9 行）、.zcode/plans/battle-parity-ledger.md（R462 节·+8 行）、docs/tracks/tr-battle.md（R462 前沿行置顶·+1 行）。工作件留 .local/battle-settleval-ev/ 不入仓。

## 验证结果（实际输出）

- 探针：`python -I evidence/parsers/probe_battle_twnch_ev.py` → **TOTAL 12 checks: 12 PASS / 0 FAIL**；`--write` 双跑＋`--check` 复跑同哈希 sha256 `c05e31f29deb0e85e5ba291c043e66ccad05d13a82ec48270414d2029b39510d`。
- 自检红一轮 3 笔全自身检查式缺陷（extent 窗 ret 三字节跨窗两处〔四度/五度复发＝窗=体长+3 恒等式〕/linkin push esi 站址笔误 AAB2→AABA）逐笔修正，机器读数为准，钉值零改动。
- cargo 面不适用（纯取证零 crates）；全量未跑（多窗口令）。
- 行尾守恒：三共享档 BLOBFILE 纯 LF 增量（+9/+8/+1），UTF-8 合法＋尾字节完整，显式 --base，提交前重 fetch。
