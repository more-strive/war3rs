# P0 Storm/PreloadGen 离线取证窗 任务记录（2026-12-07）

- 性质：取证窗（E-0221 未决3 闭合＋必要 Storm 关联证据）；LAN 创建页＝独立并行窗口，两窗仅共享索引/轨道文档交集（其 crates/ 在途改动与文档行级空白改写零卷入）。
- **本机零 War3.exe 启动、零 attach、零运行期探针、零真机 harness；零行为代码（crates/ 零触碰）。**
- 基线哈希动前核对一致：War3.exe `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2` / Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（=EVIDENCE 基准身份表）；Storm.dll `f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb`（=E-0043/E-0181 档口径）。

## 一、查库先行（引用不重证）

命中并消费的既有证据：**E-0221**（回调安装面/PreloadGen 四桩/native 注册块/Storm!295/590——本窗主档）、**E-0328** §5.3（预载族名表/写支 0x6f2124e0 先行命名/头串钉值/U-M3/沿留尾行）、**e220b/e220c raw**（out-20261113024143/025035：四桩 read_bytes 192B+96B、FUN_6f2141c0/FUN_6f209960/FUN_6f209df0/FUN_6f205050 伪码——登记在 E-0220 刀）、E-0098（Storm!268 出口合流）、E-0048/E-0093（路径折叠/hash 表）、E-0010（Ordinal_542 开 FramedefErrors.log 先例）、E-0328 增补一（0x6f9517c0 修正表/1000.0f/conv 同址）、E-0134（Storm!509 大小写不敏感——本窗 508/509 双钉交叉复核成立）。空洞判定：写支 FUN_6f2124e0 体、Storm 写通道序号族体（541/542/543/545/548/587）、惰性开盘/拼接体、时钟差链、AddRequest 链接步＝零在库 → 成组补取。

## 二、取证方法与产物

1. **零桥机械解码**（主通道）：`evidence/parsers/probe_e0221_preloadgen_end.py`（sha256 `dd1f565014e9b313d39aa8e485e068abaaf6bdc8f5644eb63235c0b5c5bfa750`）→ `evidence/summaries/e0221-preloadgen-end.txt`（sha256 `fb0ed3eae7520e21ae051615bdaa7d4a6de30dff3e21b8e546812c590064f3db`；**断言 118/118，双跑同哈希**；S1–S17：哈希/四桩字节/End 路径/thunk 表 14 项/格式串/常量/Storm 序号 RVA 表 9 项/548 内核/542 记录/543·545·541·587/惰性开盘/拼接体/508·509/时钟差链+数值向量/调用面普查/写支结构站/AddRequest·clear）。
2. **共享 REA 桥第二通道**：桥原冷态（driver 未运行、队列 31 全为陈旧 status 探针、无他窗真实在途 job——投递安全）。两投均 Game.dll 同目标、未终止共享进程、未切目标：
   - job `evidence/jobs/job-e0221c-preloadgen-writer.json` → raw `evidence/raw/out-20261207022853-e0221c-preloadgen-writer-dlif.json`（sha256 `0705812c…848424`）：3 调用全 `target_unavailable`（驱动重启后无开档会话）＝**未取得证据，如实登记**；
   - job `evidence/jobs/job-e0221d-preloadgen-writer2.json`（open_binary＋batch_decompile＋callers×2）→ raw `evidence/raw/out-20261207023045-e0221d-preloadgen-writer2-atui.json`（sha256 `603ed7ee…9b13e`）：六体 6/6 ok（FUN_6f2124e0/FUN_6f216050/FUN_6f20bda0/FUN_6f20bec0/FUN_6f0516f0/FUN_6f050c90；batch_decompile 707s 含导入）＋写支 callers=["0x6f1f2110"]、End callers=[]——**与零桥普查逐项互证**；Ghidra 栈变量名相对原始 ebp 位移整体 +4（结构语义同一，已在增补节注记）。

## 三、核心结论（证据全文=e0221.md 增补节）

1. **勘正一则（E-0221 事实②③）**：「FUN_6f154d2d 支」=转写滑位——0x6f154d2d..2f=int3 padding；真实目标 0x6f154d30=KERNEL32!GetTickCount import thunk；该站在 PreloadGenStart（时刻戳→mgr+0xC），不在 End 路径。未决3 指针改道至 FUN_6f2124e0（E-0328 先行命名，本窗体级闭合）。
2. **未决3 闭合（落盘格式全链）**：End(0x6f1f2110)→FUN_6f0516f0 取串→空名两道门→FUN_6f2141c0→写支 FUN_6f2124e0（全库唯一站 0x6f1f212f）→Storm 写通道：587 门→542 建记录（路径 0x104/+0x10c=-1/+0x110=flags/+0x120=1）→543(h,0)→548 缓冲格式写（vsprintf、**每写自动 CRLF**（0x150433ac=0d0a00）、≥0xC000 自动 flush、**首写惰性开盘**=0x150297b0 拼接→CreateFileA **GENERIC_WRITE/CREATE_ALWAYS 截断**（flags&4 才 OPEN_ALWAYS+seek 尾）、失败=黑洞态）→545 flush→**541 关档（h≠0 门）**。
3. **盘上行格式（验收向量）**：头串 `function PreloadFiles takes nothing returns nothing\n`＋条目 `\tcall Preload( "%s" )`（**唯一转义 \→\\**；**序=AddRequest FIFO**（尾插五站；查重=intern 指针等值→Storm!508 strncmp **大小写敏感**；命中整条跳过））＋`\tcall PreloadEnd( %.01f )`（**N=u32(d×10^7)/1000.0**；conv=(t+0xB6109100)×10^7/_allmul，差÷10^7/_aulldiv，偏置模 2^64 精确相消；向量 0/100/500/1500/5000ms→0.0/1000000.0/705032.7/2115098.1/2755359.7）＋`\nendfunction\n\n`；通道 CRLF 组行。空表仍写骨架；空名/587=0 不建档；End 无 Start=确定性形状值。
4. **根目录拼接（E-0328 U-M3 静态半边闭）**：0x150297b0——盘符 `x:` 或含任一 `\` 透传（CWD 相对）；否则 override 全局 [0x15055218] 或缺省 GetModuleFileNameA(0) 截尾 exe 目录＋`\`。
5. **沿留收窄/新增**：clear 无 [mgr+4] 复位（尾指针悬挂形状；复用可连性=运行期）；写支文件名缓冲无界拷贝形状（>260B）；PreloadEnd 数值 JASS 语义=运行期对拍；clear 额外两站 0x6f20ff7b/0x6f2265f5（宿主边界近似 0x6f20ff70/0x6f226580）；record+0x120/0x11c 消费方、[0x15055218] 写方。E-0328 沿留「PreloadGenEnd 尾行」随闭。

## 四、登记面（本窗改动清单）

- 详情档：`docs/evidence/e0221.md`（增补节：勘正+未决3 闭合+证据产物+沿留表）、`docs/evidence/e0328.md`（增补三：U-M3 静态半边+尾行钉值，引用 E-0221）。
- 索引：`docs/EVIDENCE.md` E-0221/E-0328 两行增补列（token，BLOBFILE）。
- 轨道：`docs/TRACKS.md` TR-STORM 行（前沿列改写，BLOBFILE）。
- 缺口清单：`docs/P0_EVIDENCE_GAPS.md` 追记节（G2 待证句取代注记）。
- evidence/：parsers 1＋summaries 1＋jobs 2＋raw 2（零桥主产物＋桥双投）。
- matrix.md：零改动（回调项已在行 20 划线闭合；PreloadGen 落盘非 matrix 未决项）。
- E-ID 消费：零新 E-ID（沿 E-0221 增补制）；零行为代码。

## 五、验证结果

- 探针确定性：双跑同哈希（`fb0ed3ea…64f3db`）；断言 118/118 全绿（11 处初版 FAIL 均为探针自身读长/切片/字面量笔误与 imm 站址约定差，实字节逐一实测后修正——修正过程不涉事实改判）。
- 第二通道：桥级 batch_decompile 6/6＋callers×2 与零桥普查逐项一致（写支唯一站/End 零 rel32 caller/conv 除数 10000000/查重体/取串体/clear free 形状）。
- `evidence_index_format` 定向套件：见收尾执行记录（触索引必跑；多窗口令，全量未跑）。

## 六、收尾自述

**原版启动 0 次、attach 0 次、运行期探针 0 次**；共享 REA 桥：冷启一次（本窗经 rea-job.mjs 正常拉起，driver pid 记 D:/tools/rea-snapshots/driver.log），投递 2 次、均 Game.dll 同目标、结果 2/2 落盘入库；未终止任何共享进程。并行 S9ROWS 消费窗（crates/ 八文件＋两文档行级空白改写＋其任务记录）零卷入；共享文档走 BLOBFILE。中间产物 `.local/e0221b-preloadgen-20261207/`（解码暂存）保留备查，可再生。
