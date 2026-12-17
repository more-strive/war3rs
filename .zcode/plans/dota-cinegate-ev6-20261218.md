# DOTA-CINEGATE-EV6 任务记录（2026-12-18·battle 台账 R477·续棒取证窗＝R476 沿留①闭合）

## 目标

续棒令（深夜拆小批）：R476 沿留①FUN_6f186590 652B 大体 own-body 逐句（文本帧域处理体·一次探针全转录）。零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读。

## 查库（空洞判定）

- own-body extent/逐句未档＝空洞成立；调用面语境既档＝e0124「DAT_6fbe548c 门两分支 FUN_6f186590(2,0x200)/(0,0)＋FUN_6f184f00→虚槽+0xc 转发」（glue 精灵层挂接面）＋e0129「FUN_6f186a90+FUN_6f186590(1,0) 屏切换音频交接」＋e0151「FUN_6f2b4c60 安装器内 FUN_6f186590(1,0)」＝调用形 {1,0}/{2,0x200}/{0,0} 三形在档 join。

## 取证范围（探针六段）

1. **E1 extent/入口/零支**：[0x6f186590,0x6f18681c) 652B/226 条 ret 8·[ebx+0x30] 对象门（零→fldz/ret 8）·flags 清高位·层表 stride 7 dword（lea ×8; sub）双支·可见性反转 not+and 1·0x1000000 位支。
2. **E2 两 callee**：FUN_6f1837e0（计数体·[ebx+0x34] 参）＋FUN_6f182ce0（五参传参体·ecx=[ebx+0x30]+0x18·[edx]=flags&0xfc0/[edx+4] 两槽写）。
3. **E3 层回退环三处**：dec [ebx+0x34]／[ebx+0x35] 环回 div [ebx+0x3c]×2＋inc 形（0x10 位支）＋test al,3 中出口 ret 8。
4. **E4 面板域三门**：test dl,0x30→FUN_6f1a2300（edx&0x10）/test dl,8→容量门→FUN_6f183f40(1) 扩张臂/test edx,0x1000→FUN_6f1816a0→[eax]=esi 写回→FUN_6f184260 两站；f32 表载 [eax+ecx*4+0x14]→写回 [ebp+8]。
5. **E5 尾段**：[ebx+0x2c]=0xfffe word 清＋vt 两虚调（[eax+0x20] push −1／[eax+0x40]）＋[ebp-4] 比对门＋fld [ebp+8]; ret 8＝x87 f32 返回。
6. **E6 e0124 HEAD blob join**（调用形 (2,0x200)/(0,0)＋6f184f00 在档断言）。

## 定谳

**FUN_6f186590 own-body＝分层 alpha/透明度状态机处理体**（层表 stride 7/[ebx+0x34] 层计数回退环/可见性反转/f32 逐层计算返回——glue 精灵层 alpha 值逐层计算·e0124 既档语境 join）＝R476 沿留①闭合。

## 验证结果（实际输出）

- 探针 `evidence/parsers/probe_e0328_cinegate_ev6.py`：**47 PASS / 0 FAIL**。
- `--write` 双跑同哈希 sha256 `83e0b5343d5ba3191706af89ccfb90a0cf1c6553aefa0d8dc4598c22fd251003`（摘要纯 LF）；`--check` PASS 47 FAIL 0。
- 自检红一轮全自身面：capstone `fldz` 尾空格；6f184260 站址笔误（0x6f1867be→真值 0x6f18676e）。机器读数为准钉值零改动。
- 纯取证零 crates（cargo 门不适用）；全量不适用。

## 对账与取号

- fetch 后 HEAD=origin/main＝台账末节现读 **R476**＝本窗取 **R477** 零撞号。
- crates/ 零触碰；e0333.md 零触碰；他窗在途件零触碰；共享档增量走 HEAD blob 真身构造（BLOBFILE·显式 --base·提交前重 fetch）。

## 账目

docs/evidence/e0328.md（增补六节·盘面 w/lf 直追加）＋battle 台账 R477 节＋docs/tracks/tr-battle.md（前沿行 R477 置顶）＋evidence/parsers/probe_e0328_cinegate_ev6.py＋evidence/summaries/e0328-cinegate-ev6.txt＋本记录新件＝EVIDENCE.md/TRACKS.md 索引 token 零触碰＝工作件留 .local/dota-cinegate-ev6/ 不入仓。
