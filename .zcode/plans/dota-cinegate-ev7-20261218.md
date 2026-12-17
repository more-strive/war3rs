# DOTA-CINEGATE-EV7 任务记录（2026-12-18·battle 台账 R478·续棒取证窗＝R477 沿留①两件闭合）

## 目标

续棒令（深夜拆小批）：R477 沿留①六 callee 自判挑两件＝**FUN_6f1837e0 desc 体＋FUN_6f182ce0 extent 补钉**。零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读。

## 查库（空洞判定）

- **e0238 L93 明确登记「已取证未消费：序列表记录定位全链（FUN_6f1837e0 desc 体）未逐体」＝主问空洞在案**＋e0238 序列表既档面（「序列表 7 dword 记录、+0x14=f32；失败门三重」）＝与 R477 own-body 转录（stride 7/f32 返回/失败门）完全对合＝**交叉互证**。
- FUN_6f182ce0＝e0270 定性勘误（**ID 集匹配扫描**）＋e0306 L185 调用形（`FUN_6f182ce0(media+0x18, req_count, req_ids, exact_flag, &out_vec)`·exact_flag=request_flag&4）＝定性既档 extent 未档＝小空洞。

## 取证范围（探针两段）

1. **E1 FUN_6f1837e0 own-body＝层描述符追加/扩容体（desc 体）** [0x6f1837e0,0x6f183882) 162B/63 条 ret·ecx=desc＝[esi] 层计数读（0xff 早退）→容量门→`inc eax; call FUN_6f184750`（扩容 callee 新钉）→[esi+1]/[esi+2] 双门→**stride 28B 记录搬移环**（lea ebx,[edi*8]; sub; shl 2＝×7×4·[ecx-0x1c]→[ecx] 7 dword 记录前移环）＝追加一条序列记录；caller＝E8 恰 3 {0x6f18555b/0x6f186628（R477 站复钉）/0x6f1868aa}＝三站全落 FUN_6f186590 域。
2. **E2 FUN_6f182ce0 extent 补钉＝id 聚合选择体** [0x6f182ce0,0x6f182eee) 526B/195 条 ret 0x10（五栈参清栈＝e0306 调用形对合）＝out_vec [esi+4]=0 计数清→[ecx+8] 门→**call FUN_6f1828e0**（ID 集匹配扫描·e0270 既档 callee）→匹配环（e0306「候选＝自身 id 集 ⊆ 请求 id 集」既档规则）。

## 定谳

①desc 体＝层描述符追加/扩容体（e0238「未逐体」登记闭合＋e0238 序列表既档面交叉互证）；②id 聚合选择体 extent/五栈参/FUN_6f1828e0 callee 三钉补录（e0270/e0306 既档定性不重证）＝**R477 沿留①两件就此闭合**。

## 验证结果（实际输出）

- 探针 `evidence/parsers/probe_e0328_cinegate_ev7.py`：**28 PASS / 0 FAIL**。
- `--write` 双跑同哈希 sha256 `d513c090bfe5b0fc594dafbb6aa3bf758476077050a0bc36defb31332777ee97`（摘要 770B 纯 LF）；`--check` PASS 28 FAIL 0。
- 自检红一轮全自身面（capstone `ret` 尾空格）。机器读数为准钉值零改动。
- 纯取证零 crates（cargo 门不适用）；全量不适用。

## 对账与取号

- fetch 后 HEAD=origin/main＝台账末节现读 **R477**＝本窗取 **R478** 零撞号。
- crates/ 零触碰；e0333.md 零触碰；他窗在途件零触碰；共享档增量走 HEAD blob 真身构造（BLOBFILE·显式 --base·提交前重 fetch）。

## 账目

docs/evidence/e0328.md（增补七节·盘面 w/lf 直追加）＋battle 台账 R478 节＋docs/tracks/tr-battle.md（前沿行 R478 置顶）＋evidence/parsers/probe_e0328_cinegate_ev7.py＋evidence/summaries/e0328-cinegate-ev7.txt＋本记录新件＝EVIDENCE.md/TRACKS.md 索引 token 零触碰＝工作件留 .local/dota-cinegate-ev7/ 不入仓。
