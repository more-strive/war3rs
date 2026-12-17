# BATTLE-NOTIF-EV 任务记录（battle 台账 R461，2026-12-17）

## 目标

续棒令第七刀（R460 落库 e1691d14 后自任接续）：battle 台账末节 R460 沿留①＝**FUN_6f109e40 通知/注册终站体级全形**（MovementModifier tween 域通知/注册终站）。纯取证零码零 REA job（零桥 capstone PE 直读）。

## 对账与取号

- fetch 后 HEAD=origin/main=3ea36b3d（battle 台账末节仍 R460）＝**取号 R461 零撞号**。
- 查库先行：FUN_6f109e40 全库零在档＝空洞成立＝零桥 capstone 补证。

## 定谳要点（详 docs/evidence/e0213.md 增补六节）

**FUN_6f109e40 [0x6f109e40,0x6f109ec1) 129B·ret 8（sha fc5b7ee2…）＝通知/注册终站全形**（ecx=this·p1=通知类型槽址 [ebp+8]·p2=值槽址 [ebp+0xc]）：
1. 域旗置位＝`[this+0x1c]` 非零→`[域+0x10]|=0x10000`（R460 旗站同位对合）
2. **单例 `[0x6fbc5fb0]`→FUN_6f108da0(this)＝tween 通道查找/创建→esi**
3. `[esi+0x50]` 序号++
4. **时长钳形＝[0x6fb59394] 常量 vs *p1（comiss/cmova＝超常量取常量）**（数值位型 38 37 b7 d1·数值域＝运行期/按需维持）
5. 软减推进 FUN_6f0529d0(&p1 结果)（§⑥ 在档核·引用）
6. **FUN_6f10aa60(ecx=esi, this, &[ebp+0xc], 序号)＝注册调用→eax＝注册句柄→[this+0x1c]=eax 回写＋byte [this+0x4e]&1→[eax+0x10]|=1**＝tween 域通知/注册终站全形闭合（FUN_6f10aa60 注册内层体/FUN_6f108da0 通道查找体＝callee 面沿留）

## 未决项

FUN_6f10aa60 注册内层体与 FUN_6f108da0 通道查找体＝深链窗按需；[0x6fb59394]/[0x6fb59478]/[0x6fbc5fcc] 常量数值域＝运行期/按需；FUN_6f0d2370 体级＝R453/R455 沿留③原样；R346⑨b/c 运行期件原样。

## 实现范围

纯取证零码：crates/ 零触碰；EVIDENCE.md/TRACKS.md 索引 token 零触碰。新增件：evidence/parsers/probe_battle_notif_ev.py、evidence/summaries/battle-notif-ev.txt、.zcode/plans/battle-notif-ev-20261217.md（本件）。共享档增量（BLOBFILE 自 HEAD blob 3ea36b3d 纯 LF·显式 --base）：docs/evidence/e0213.md（增补六·+9 行）、.zcode/plans/battle-parity-ledger.md（R461 节·+8 行）、docs/tracks/tr-battle.md（R461 前沿行置顶·+1 行）。工作件留 .local/battle-settleval-ev/ 不入仓。

## 验证结果（实际输出）

- 探针：`python -I evidence/parsers/probe_battle_notif_ev.py` → **TOTAL 10 checks: 10 PASS / 0 FAIL**（首跑即绿）；`--write` 双跑＋`--check` 复跑同哈希 sha256 `a8fe48d627a2df1ece9dfb99d8b3a20d4577cd69f3e20ca2647461ab42fe4c26`。
- cargo 面不适用（纯取证零 crates）；全量未跑（多窗口令）。
- 行尾守恒：三共享档 BLOBFILE 纯 LF 增量（+9/+8/+1），UTF-8 合法＋尾字节完整，显式 --base，提交前重 fetch。
