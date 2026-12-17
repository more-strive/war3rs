# RENDER-MTX15-EV 任务记录（worldrender 台账 w44 第 141 轮·2026-12-17）

## 目标

消费 worldrender 台账第 140 轮（RENDER-MTX14b-EV）沿留移交第①件「sink 顶层再上游」的可取
部分：render 侧 FUN_6f776310 caller 链上溯（经尾跳 thunk 0x6f776880）＋menu 侧 FUN_6f1297a0
caller 与 esi 对象身份。纯取证零码；零 REA job（零桥 capstone＋PE 直读＋档 blob 直读）。
[record+0x50] 写方子项归 e0326/e0303 域窗不取；沿留②③按需/备选件与④运行期件不取。

## 证据 ID 与依赖

- 消费：E-0302 事实 86–87（R140 既档 sink 链九站与顶层双入口）；E-0235 事实㉜（FUN_6f1260c0
  逐帧更新编排体·bc 批）；E-0326 严格线性链（6f12a3c0→…→6f1261d0→池 A/B→编排体）与勘误
  候选二；E-0300 增补（FUN_6f81a820→FUN_6f8193a0＝回调注册·Ordinal_401）；E-0235 事实⑰
  （0x6f81a750/6f81a820/6f81a4c0＝MDL 装载链同族）；E-0281 L57–60（FUN_6f81a4c0 callers 表
  含站 0x6f774d7b〔即本刀注册体内装载臂站〕）；e0236 FONT-EV 裁定注记（0x6f04f200＝TRef 引用
  获取语境）；AUDIO-TAIL73-EV 事实㊹（tag 串 stpl.h@0x6f9518fc·行 0xad7/0xad8 同族）。
- 新登记：e0302.md 增补·事实 88（本刀）。
- 基准哈希核对：War3.exe 487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2、
  Game.dll e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a（S0 探针门复验）。

## 对账

fetch 后 HEAD b4f6cb3f（较调度基点 6c823b5b 前移两笔＝AUDIO-TAIL73-EV 5ae53802〔audio〕＋
FONT-EV8b〔font/menu〕·本窗 render/e0302 面零交集）。台账真身末节现读第 140 轮＝取号第 141
轮零撞号。ListSessions 避让核：battle 双窗（DOTA-KILLSETTLE-W／DOTA-SPECEFF6-W）、font、
audio 各窗与本窗面零交集；前身 MTX14-EV 窗 idle 已收班。工作树 e0302.md/三台账/tr-*.md M 面
＝他窗在途或 BLOBFILE 伪影，共享档增量全部自 `git show HEAD:<路径>` 出发构造。

## 定谳（详见 docs/evidence/e0302.md 事实 88）

1. render 顶层注册体 FUN_6f774d40 [0x6f774d40,0x6f774da1) 97B/38 条 ret 4 双出口＝调度体
   ret 4 后零垫直连；前置 0x6f775c50 非零早退；注册臂站 0x6f774d5b `mov edx,0x6f776880`＝
   thunk 函数指针→0x6f81a820 回调注册原语（ecx=全局 [0x6fbee5d4]·栈 {&out,0}）；装载臂
   0x6f81a4c0（E-0281 caller 站 0x6f774d7b 即此站）；out 消费 0x6f775f90 句柄登记体
   （tag stpl.h·行 0xad7/0xad8）。
2. FUN_6f774d40 rel32＋imm32（text/rdata/data）五通道全零＝静态零引用体；thunk 唯一 imm32
   站在其体内⇒render sink 顶层入口链静态死码候选带（运行期可达性归运行期他机窗）。
3. menu 侧全闭：FUN_6f1297a0 E8 caller 恰 2 {0x6f1260ea∈FUN_6f1260c0·0x6f126506∈
   FUN_6f1264e0 首装变体·新发现站}；esi 对象身份＝池分配渲染对象（FUN_6f1261d0 分类器→
   6f128140 池 A/vt 0x6f96175c 或 6f128220 池 B/vt 0x6f9617d0→edx 直通·&out=&[渲染对象
   +0x98] 宿主正名＝渲染对象非 doc）。
4. menu wrap FUN_6f129700 76B/32 条 ret 8 全形＋调度体 0x6f774c20/旗检 0x6f777d40 callers
   恰 2＝双 wrap 共享调度体/旗检/释放三件拓扑正身（0x6f129711/0x6f129724 站 R140 探针 S5
   已钉·本刀闭全谱与双出口语义）。

## 实现范围

- 新件：evidence/parsers/probe_render_mtx15_ev.py（零桥探针）、
  evidence/summaries/render-mtx15-ev.txt（摘要·2,610B 纯 LF）、本任务记录。
- 共享档增量（BLOBFILE 自 HEAD blob 纯 LF）：docs/evidence/e0302.md（增补事实 88）、
  .zcode/plans/worldrender-parity-ledger.md（第 141 轮节）、docs/tracks/tr-render.md
  （前沿行第 141 轮置顶·第 140 轮降前序·1:1 锚替换）。
- 零 crates 触碰（cargo 门不适用）。EVIDENCE.md/TRACKS.md 索引 token 零触碰。
- 工作件留 .local/render-mtx15-ev/（recon1–7、build_blobs、probe_part2）不入仓。

## 验证结果（实际输出）

- `python -I evidence/parsers/probe_render_mtx15_ev.py` → **PASS 107/107**（首跑 101/107，
  自检红 7 笔全自身检查式缺陷：imm32 字节位=指令址+1／capstone ret 操作数无 0x 前缀×2／
  前置体尾 jmp 后邻 6B 小体 linear 越界改 cc 垫字节断言／裸 ret op_str 尾空格／mwrap ret 8
  同前缀坑×2，另 heredoc 反斜杠吞噬 bytes 字面量 1 笔经 Edit 直改；钉值零改动）。
- `--write` 双跑 → 摘要 sha256 两次同为
  `0b4569e09eb41d62f6913b5456183bbbf1957df6c7e92bc229b4908e11e9fbf4`；
  `--check` 复跑 → **PASS 108/108**（含 summary_hash 检）。
- 全量未跑（多窗口令）；纯取证零 crates（cargo 门不适用）。

## 未决项（沿留移交·第 142 轮起）

① FUN_6f774d40 运行期可达性（0x6f81a820/6f8193a0 回调机制触发·或真死码）＝运行期他机窗；
② 全局 A/B [0x6fbee5d4]/[0x6fbee5d8] 双管理器身份＋0x6f776b10/0x6f774e20/0x6f7765a0/
0x6f120694 四体体级＝模型装载域（E-0235/E-0281 域窗）按需；③ 前置体尾跳终点 0x6f785b30
体级＝按需；④ [record+0x50] 写方＝e0326/e0303 域窗原样；⑤ R140 沿留②③按需件原样
（0x6f777d40/0x6f04f1a0/标签访问桩体级·0x6f779990 双分配语义面·[头+8] 全库写方普查·
追加体农场前邻 reserve 族·帧带体 E-0282 域）；⑥ 沿留④运行期件原样（他机）。
