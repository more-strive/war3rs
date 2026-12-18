# RENDER-SDBTAIL-EV 任务记录（render worldrender 台账 R197·2026-12-18·纯取证零码）

## 目标

R196 节沿留移交顺延第一未闭件＝①FUN_6f6c0970 own-body 体级（SoundDBEntry 0x104 条目记录搬移构造体·R196 已做 head 站级复验＝「head 同域集拷贝形 [+0]/[+4]+movdqu [+8]+0x19 环」，体级零在档）。本窗＝调度派工新窗，接续 SIFLD/D40TWINS 退休世系（非死窗接替·无在途稿）。

## 证据 ID 与资源依赖

- **E-0300**（cliff/水/过渡显式纹理四带体＋cliff 装载带全尸）：本刀落增补六十三节。
- **join 既档**：R196 增补六十二（FUN_6f6e3480 own-body＝本刀 callee·FUN_6f6dfc10 fresh 支环＝本刀唯一 caller 语境）／R194 增补六十（0x104 布局图·{+0xb8 来源}/{+0xcc..+0xf8 尾块}域名）／R196 D2b（0x6f6dfcc1 call 站）／e0279:371（Storm!405）。
- **源数据**：Game.dll 真字节（testdata\WarcraftIIIFrozenThrone\Game.dll·sha256 e04d1716…0c3a·探针 S0 断言）。零 REA job·零 War3.exe 启动/attach·零运行期探针·零视觉判读·零 unicorn/执行台。

## 查库先行

FUN_6f6c0970 两形（FUN_/0x）docs/＋evidence/summaries/＋evidence/parsers/ 全文检索：仅 R196 增补六十二站级在档，own-body 体级零在档＝空洞成立，零桥补证。

## 实现范围（定谳面）

1. **extent/真界**：[0x6f6c0970,0x6f6c0a76) 262B/58 条·ret 4 @0x6f6c0a73·尾垫 10 int3·邻体 0x6f6c0a80（三连清零形·R194⑤ 同域候选·不展开）；262B 体序列 .text 全节唯一（非 COMDAT 孪生）。
2. **协议**：thiscall (ecx=新条目 dst, 栈 [ebp+8]=旧条目 src)·ret 4。
3. **体级逐句**：head [0x00,0x3a) 逐域 58B→rep movsd 0x19×4B 环 [0x3a,0x9e) 100B→尾段散拷 [0x9e,0xbc) 29B（**+0xb7 一字节跳过＝唯一未搬移域**）→新条目容器 {+0xbc,+0xc0,+0xc4} 三 dword 清零→call FUN_6f6e3480(ecx=dst+0xbc, 新计数=src+0xc0, 源数组=src+0xc4)＝子数组**深拷贝**精确重建（非指针转移）→+0xc8 直拷→尾块 [0xcc,0x104) 逐域 56B。
4. **布局域覆盖机械核算**：disp 全集 19 值（+0xb7 零命中）＋byte 合计 259＝0x104−1；R194④ 域名对合（+0xb8 在搬移集；尾块真域 [0xcc,0x104) 精化·0xf8 落 [0xec,0xfc) 覆盖段）。
5. **caller 谱三通道闭合**：E8 直调恰 1 站 0x6f6dfcc1（dfc10 fresh 支·既档复验）＋E9 0＋五节 dword 场 0＝唯一 caller＝扩容体 fresh 支；dfc10 环语境 pins 零漂移。

## 验证结果

- 探针 `evidence/parsers/probe_render_sdbtail_ev.py` **9/9 PASS**＝--write 双跑＋--check 复跑同哈希 sha256 `01a8c545d83c7520e9c47b28dfb1c0baea45fdf19581806a21a100e76b1f3f28`（摘要 8562B 纯 LF）。
- SEQ 58 条 capstone 机器解码（零手抄）＋关键站钉值 24 笔断言；一次自检红修正（rep movsd mnemonic 带空格拆分·机器读数为准）。
- R196 同域摘要 `probe_render_sifld3_ev.py --check` SAME（f0994e70…·零污染）。
- 纯取证零码·cargo 门不适用（EVIDENCE.md/TRACKS.md 索引 token 零触碰）；**全量未跑〔多窗口令〕**。

## 未决项（沿留移交·第 198 轮起）

②R194 沿留①FUN_6f6d4f00＋惰建/rehash/vt+4 节点形（e0302 桶表域窗承原样）③R194 沿留④写方（写方域窗·本刀只登记搬移集含 +0xb8）④R194 沿留⑤姊妹体（按需·邻体 0x6f6c0a80 三连清零形候选在案）⑤R192 沿留①③–⑦⑥R193 节沿留②–④⑦R191/R190＋E-0229「FUN_6f6d5740 目标库解析体」承原样；新增按需＝+0xb7 未搬移字节语义（布局语义域窗）。

## 登记面（文件边界）

docs/evidence/e0300.md（增补六十三·BLOBFILE 自 HEAD blob 纯 CRLF 尾追加·CR 守恒 4399+17=4416·显式 --base）＋台账 .zcode/plans/worldrender-parity-ledger.md R197 节（blob 纯 LF）＋docs/tracks/tr-render.md（前沿行 197 置顶·196 降前序·动态锚 1:1 前插）＋evidence/parsers/probe_render_sdbtail_ev.py＋evidence/summaries/render-sdbtail-ev.txt 两新件＋本任务记录＝EVIDENCE.md/TRACKS.md 索引 token 零触碰＝crates/ 零触碰＝他窗在途件（menu-keyname 域 ?? 遗留件）零触碰零卷入＝工作件留 .local/render-sdbtail-ev/ 不入仓。
