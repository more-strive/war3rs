# DOTA-CINEGATE-EV10 任务记录（2026-12-18·battle 台账 R481·续棒取证窗＝R480 沿留③＋R477 沿留①余四 callee 闭合）

## 目标

续棒令（深夜拆小批·自判挑 1–2 件）：③FUN_6f1828a0 caller 另一站 0x6f18434d 宿主域＋④R477 沿留①余四 callee（FUN_6f183f40/FUN_6f1816a0/FUN_6f1a2300/FUN_6f184260）extent 补钉。零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读。

## 查库（空洞判定）

- ③0x6f18434d 宿主：全库零在档（仅 R480 增补九 caller 清单提及）＝空洞成立。
- ④四 callee：FUN_6f1a2300＝e0306 事实⑳旗位语义既档（extent 未档）；FUN_6f184260＝e0270 事实⑤语义既档（extent 未档）；FUN_6f183f40/FUN_6f1816a0＝仅沿留清单＝全空洞＝extent 补钉成立。

## 取证范围（探针六段）

1. **E1 FUN_6f184330 own-body＝0x6f18434d 站宿主＝reserve/expand 包装体（pow2≤9 版）** [0x6f184330,0x6f184370) 64B/30 ret 8＝esi=[ebp+8]+[edi+4]（usage+delta）→[edi] 总容量门 jbe 早退→对齐旗 [ebp+0xc] 门→≤1 钳位门→call FUN_6f1828a0（0x6f18434d 站 R480 复钉）→div 取余→esi 向上取整到 pow2 倍数→call FUN_6f1840e0（扩容原语 B 新钉）；caller＝**E8/E9/imm32 三通道静态零引用＝死码候选（CONT 族形态·运行期间接调用面 unknown 不排除）**＝R480 沿留③闭合。
2. **E2 FUN_6f1842f0 own-body＝同胞包装体（0x40 域版）** [0x6f1842f0,0x6f184330) 64B/30 ret 8＝同形（≤0x40 钳位/call FUN_6f182860＋call FUN_6f184010 扩容原语 A）；三通道静态零引用＝死码候选＝双宿主对闭合。
3. **E3 FUN_6f182860 own-body＝pow2 族 CMP 0x40 版** [0x6f182860,0x6f182892) 50B/20 ret 4（下钳 1/上钳 0x40·EV3 增补④ FUN_6f361a00 对合＝pow2 工具族三实例闭合：0x6f182860=0x40 版/0x6f1828a0=9 版/0x6f361a00=0x40 菜单版）；caller E8 恰 6 {0x6f18204a/0x6f182f69/0x6f183149/0x6f18430d/0x6f18471e/0x6f1a24bc}。
4. **E4 扩容原语对 extent**＝FUN_6f184010 [0x6f184010,0x6f1840d4) 196B/76 ret 4（caller 恰 11）/FUN_6f1840e0 [0x6f1840e0,0x6f184253) 371B/130 ret 4（caller 恰 2 {0x6f184365·0x6f18478c 第三包装域}）。
5. **E5 四 callee extent 补钉**＝FUN_6f183f40 196B/76（realloc 体·edi*4 字节/call 0x6f120628/[esi+8] 数组 [esi] 容量域·caller 恰 10 含 6590 域站 0x6f1866ed＋FUN_6f1a2300 域站 0x6f1a23db）＋FUN_6f1816a0 47B/20（记录拷贝构造·[edx]→[esi] 平拷/自指守卫/call FUN_6f1844b0 子对象拷贝/返 this·caller 恰 2）＋FUN_6f1a2300 246B/93 ret 8（极值 weight 扫描体·1.0f 初值 [0x6f950d8c]/×7 stride +0x18 weight 域/comiss 选择环·caller 恰 1∈6590·e0306 既档引用不重证）＋FUN_6f184260 33B/15 裸 ret（序列栈计数递减·dec [esi]→0 清 [1]/[2]·非零存 **DL 余数**＝e0270「步进商」称谓勘正候选归 e0270 域窗不改原文·caller 恰 4 含 6590 域两站）。
6. **E6 R477 宿主域 join**＝FUN_6f186590 [0x6f186590,0x6f18681c) 652B/226 复验＝四 callee 站全落域闭合。

## 定谳

③0x6f18434d 宿主＝FUN_6f184330 reserve/expand 包装体 own-body 全形＋同胞 FUN_6f1842f0（0x40 域版）＝**双宿主对死码候选**（三通道静态零引用）＝R480 沿留③闭合；④四 callee extent 补钉＋R477 宿主域 join 闭合。

## 验证结果（实际输出）

- 探针 `evidence/parsers/probe_e0328_cinegate_ev10.py`：**81 PASS / 0 FAIL**（首跑含 contains 模板缺 str 分支 ValueError 自检红一轮全自身面·修后直通）。
- `--write` 双跑同哈希 sha256 `ec65d5f778bff09babf69f7f5b4115d53151902c8cf1debde0dbbb266a503edd`（摘要 1784B 纯 LF 9 行）；`--check` PASS 81 FAIL 0。
- 机器读数为准钉值零改动。纯取证零 crates（cargo 门不适用）；全量不适用。

## 对账与取号

- fetch 后 HEAD=317c2eca（班中他窗落库·台账末节现读 **R480**）＝本窗取 **R481** 零撞号。
- crates/ 零触碰；e0333/minimap 零触碰（MINIMAP-FLIP-EV 在办）；render/storm 面零触碰；他窗在途件零触碰；共享档增量走 HEAD blob 真身构造（BLOBFILE·显式 --base·提交前重 fetch）。

## 账目

docs/evidence/e0328.md（增补十节·盘面 w/lf 直追加）＋battle 台账 R481 节＋docs/tracks/tr-battle.md（前沿行 R481 置顶）＋evidence/parsers/probe_e0328_cinegate_ev10.py＋evidence/summaries/e0328-cinegate-ev10.txt＋本记录新件＝EVIDENCE.md/TRACKS.md 索引 token 零触碰＝工作件留 .local/dota-cinegate-ev10/ 不入仓。
