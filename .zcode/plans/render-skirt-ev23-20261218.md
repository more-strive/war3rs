# RENDER-SKIRT23-EV 任务记录（2026-12-18）

## 目标
调度派工（基点 HEAD=dc7120b3）：render worldrender 台账 R176 沿留②＝R176 增补四十二 caller 谱 14 站中的三「新宿主」own-body 逐句补钉（FUN_6f6ee1f0/FUN_6f702450/FUN_6f705df0），深夜拆小批取 1–2 件小体，余件沿留。纯取证零码、不投 REA job、先查库后取证。

## 开工对账（机械核符）
- fetch 后 HEAD=origin/main=dc7120b3（开工时）＝调度基点一致；任务书所引提交 312f8b98（R176）在 main 可见。
- 台账真身（HEAD blob）末节现读＝R176 节；「沿留移交（第 177 轮起）」行在档＝本窗任务面②。
- 前身窗核态（ListSessions）：RENDER-SKIRT21-EV（sess_b6780ca6）＝纯对账核转窗，其留盘未跟踪任务记录 `.zcode/plans/render-skirt-ev21-20261218.md` 未提交＝按避雷条款零触碰勿删勿推；R176 沿留②面零他窗占用。并行窗 RENDER-SKIRT22-EV（sess_4630041d）做 R176 沿留①（FUN_6f703240/FUN_6f748350）＝本刀对其函数面零触碰。
- 查库先行：三宿主地址全库扫描（docs/evidence、evidence/summaries、evidence/parsers、docs/tracks、.zcode/plans）＝只在 e0300.md 增补四十二/R176 摘要与探针/台账/tr-render（体级 extent＋站级 caller 引用）；WEUTimer 族体、描述符 0x6fbedb20–2c、'.?AUWEUTimer@@'（仅 E-0002 RTTI 全类表列名）、'WEUTiming.txt'、'File Location for'、Storm!264 全部零在档＝空洞成立。

## 证据 ID
- 登记：`docs/evidence/e0300.md` 增补四十三节（A FUN_6f705df0 own-body 全形／B FUN_6f702450 own-body 全形＋Storm 序号导入定谳／C WEUTimer 框架族 join／D 死码带定谳＋清理对存活／E 沿留与验证）。
- 引用（不重证）：E-0300 增补四十二（R176·路由体与 caller 谱）、增补二十五（R159·容器四域形）、E-0288 R157（死码九通道配方）、E-0002（RTTI 全类表 `.?AUWEUTimer@@`）、E-0169（cookie 校验 FUN_6f771125）、E-0213 R398（GetTickCount thunk）、E-0039/E-0046（Storm!267/253/401/403）、E-0134/E-0334（Storm!578）、E-0273/E-0277（Ordinal_275 档名查询）、E-0279/E-0333（Storm!405 重分配形、atexit 0x6f77121f）。
- 基准哈希（探针 S0 门）：Game.dll sha256 e04d1716…0c3a（探针每次运行断言）。

## 资源/REA 依赖
零 REA job、零零桥 capstone 探针以外通道、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台；只读盘面 `testdata/WarcraftIIIFrozenThrone/Game.dll`。REA 桥状态未探（任务书允许桥冷走零桥通道，本刀全程未用桥）。

## 定谳摘要
- FUN_6f705df0＝[0x6f705df0,0x6f705ed1) 225B/74 条＝WEUTimer 计时报表行发射体（'%s%s%6d ms (avg: %3d)' → 路由体，文件名 'WEUTiming.txt'）。
- FUN_6f702450＝[0x6f702450,0x6f702554) 260B/78 条＝文件定位（归档归属）报表体（Storm!267→264→275→253）。
- WEUTimer 框架族八体全形＋记录布局＋描述符引用谱 23 站全族内。
- 死码带定谳（十通道穷尽）：WEUTimer 生产/消费七体＋FUN_6f702450＋FUN_6f6ee1f0 合 9 体 1174B＝全静态引用零；清理对两体（FUN_6f7026f0／0x6f94c6e0）存活不入带。R176 沿留②三「新宿主」均属调试报表残留死码＝own-body 还原价值降级。

## 未决项
- FUN_6f6ee1f0 own-body 逐句（456B/134 条）＝死码带成员，按需维持（本刀只复验 extent 与路由站 4）。
- Storm!264 Storm 侧语义（按实参形判读＝取文件所在档候选）＝需切桥目标，Storm 域窗按需。
- 称谓候选：FUN_6f701b60 返回 0x17ab（=6059）判读为「计时槽总数」仅凭同族位置，未经运行期证实。
- 声明性盲区：运行期算术合成地址／16 位相对偏移表不属静态通道（死码定谳为静态面）。

## 实现范围
零行为代码（纯取证窗）。新件：`evidence/parsers/probe_render_skirt23_ev.py`、`evidence/summaries/render-skirt23-ev.txt`。共享档增量（全部自落位前一刻 HEAD blob 构造·BLOBFILE·显式 --base）：`docs/evidence/e0300.md` 尾追加增补四十三节（纯 CRLF 形保持）、`.zcode/plans/worldrender-parity-ledger.md` 追加 R177 节（纯 LF）、`docs/tracks/tr-render.md` 前沿行 R177 置顶·R176 降前序。EVIDENCE.md/TRACKS.md 索引 token 零触碰；crates/ 零触碰；他窗在途件零触碰零代修零卷入。

## 验证结果（实际输出）
```
python -I evidence/parsers/probe_render_skirt23_ev.py --write   → rc=0
  TOTAL 18  PASS 18  FAIL 0
  summary written: evidence/summaries/render-skirt23-ev.txt (11577 bytes)
双跑 sha256：f9f3f89749ec1cd9b36d49f1e62fbf1474841a527b91c05aa16dd86868a16b2c（两次相同）
python -I evidence/parsers/probe_render_skirt23_ev.py --check   → rc=0
  CHECK: SAME f9f3f89749ec1cd9b36d49f1e62fbf1474841a527b91c05aa16dd86868a16b2c
摘要 11577B 纯 LF（CR=0）UTF-8 合法
```
纯取证零码：cargo 门不适用；全量未跑（多窗口令）。自检红三轮共四笔均为本窗自身面（清理对误入死码带被探针断言推翻→移出带；FUN_6f705df0 尾填充目测 16 实为 15 int3；邻体起点 0x6f705ee1→0x6f705ee0；FUN_6f705de0 体长 12B/5 条→11B/4 条），以机器读数为准修正后全绿。

## 调度检索锚
本窗任务面核销检索：按提交哈希（本提交）或台账 R177 节「R176 沿留②闭合」句核落库；本世系刀名谱＝R176 312f8b98（SKIRT20）→对账笔 06226987/8f7924a5/9a1b7f1f→本刀 R177。

## 续棒二（R179·RENDER-SKIRT23-EV 续棒二·提交哈希见本节末检索锚）

### 目标
调度续棒令（R177 a13bd899 落库确认后）：R177 沿留①＝FUN_6f6ee1f0 own-body 逐句（台账真身现读 R177 节沿留行·e0300 增补四十二/四十三为引用基）。面路由：本窗做 FUN_6f6ee1f0；不取 R176 沿留①（SKIRT22）、Storm!264、待桥件。

### 开工对账
- fetch 后 HEAD=origin/main=`d7c8a580`；班中前移 a13bd899→d7c8a580＝4 笔〔b38e29b4 DOTA-CINEGATE-EV25／3c688686 DOTA-CINEGATE-EV20 续棒五／1a3eb380 DOTA-CINEGATE-EV26／d7c8a580 RENDER-SKIRT22-EV〕＝同台账另窗落库 R178／增补四十四＝本刀顺延取 R179／增补四十五。台账真身末节现读 R178→取 R179；e0300.md 末节增补四十四→取增补四十五（构建脚本按 HEAD 现读自动取号）。
- 查库：FUN_6f6ee1f0 own-body 全库零在档（仅 R176 增补四十二 C1 与 R177 增补四十三 D1 的体级 extent＋路由站引用）；R178（SKIRT22）沿留③明列「FUN_6f6ee1f0 own-body＝按需」不做＝零重叠。FUN_6f6feb50／0x6f6ee2f0／FUN_6f6fd8d0／FUN_6f6fd950／'Undo List' 串零在档。
- 件名核查：`probe_render_skirt23b_ev.py`／`render-skirt23b-ev.txt` 全库零命中后落件。

### 证据 ID
- 登记：`docs/evidence/e0300.md` 增补四十五节（A 二体粘连勘正／B FUN_6f6ee1f0 own-body 全形／C 类型码→名跳表体 54 臂＋键读值头段／D 邻体 0x6f6ee2f0 全形／E 通道与死码带勘正／F 沿留与验证）。
- 引用（不重证）：E-0300 增补四十二（R176 路由体与 caller 谱）、增补四十三（R177 Storm 序号导入与死码带）、增补四十四（R178）；E-0281 定谳F（FUN_6f700320＝键名→WorldEditStrings 读值转串）；E-0039/E-0046（Storm!401）。
- 基准哈希（探针 S0 门）：Game.dll sha256 e04d1716…0c3a。

### 资源/REA 依赖
零 REA job、零桥（R178 记桥冷·本刀全程零桥 capstone PE 直读）、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台；只读盘面 Game.dll。

### 定谳摘要与勘正
- **勘正**：R176/R177 所钉「FUN_6f6ee1f0 [0x6f6ee1f0,0x6f6ee3b8) 456B/134 条」是两个函数并体。真身 [0x6f6ee1f0,0x6f6ee2ef) 255B/77 条（裸 ret）；0x6f6ee2f0 起是另一函数 [0x6f6ee2f0,0x6f6ee3b8) 200B/56 条（SEH 帧·ret 4）。并体的「134 条」含 1 条对齐填充 int3。连带：R177 增补四十三 D1「死码带九体 1174B」勘正为九体 973B＋邻体 200B 入带＝十体 1173B。原笔不改，以增补四十五为准。
- FUN_6f6ee1f0＝Undo 列表调试打印体；FUN_6f6feb50＝类型码 0..0x35→WESTRING_UNDO_* 名跳表体（54 臂）；邻体 0x6f6ee2f0＝0x150 字节对象堆复制体（分配标签 CRegion.cpp:0x478）。
- 两体通道全零＝死码定谳（静态面）维持；邻体独占 callee 三体＝二级死码候选（站级）。

### 未决项
- 邻体独占 callee 三体 own-body（FUN_6f6e92b0／FUN_6f6fd8d0／FUN_6f6fd950）与 FUN_6f6feb50 余二站宿主（0x6f6eeb8b／0x6f6eed1a）可达性＝按需。
- 类名候选 CRegion（仅凭分配点文件·未证）；undo 列表对象与条目对象的类名沿留。
- 声明性盲区同 R177（运行期算术合成地址／16 位相对偏移表不属静态通道）。

### 实现范围
零行为代码。新件：`evidence/parsers/probe_render_skirt23b_ev.py`、`evidence/summaries/render-skirt23b-ev.txt`。共享档增量（BLOBFILE 自落位前一刻 HEAD blob·显式 --base）：`docs/evidence/e0300.md` 增补四十五节、台账 R179 节、tr-render 前沿行；本任务记录追本节。EVIDENCE.md／TRACKS.md 索引与 crates 零触碰；他窗在途件零触碰。

### 验证结果（实际输出）
```
python -I evidence/parsers/probe_render_skirt23b_ev.py --write   → rc=0
  TOTAL 9  PASS 9  FAIL 0
双跑 sha256：2c21147267cdc76d3949be2beed2ffa508d2baea02fbfd8cf1161d130f269d8e（两次相同）
python -I evidence/parsers/probe_render_skirt23b_ev.py --check   → rc=0
  CHECK: SAME 2c21147267cdc76d3949be2beed2ffa508d2baea02fbfd8cf1161d130f269d8e
摘要 7372B 纯 LF（CR=0）
```
纯取证零码：cargo 门不适用；全量未跑（多窗口令）。自检红两笔均为本窗自身面（头段反汇编窗截在所需站前；caller 站址手敲多一位 E 被断言拦下），另修正一处我臆测的串名（键基实为 'WorldEditStrings'）；以机器读数为准后全绿。

### 调度检索锚
本节核销检索：按提交哈希（本提交）或台账 R179 节「R177 沿留①闭合」句核落库；本窗世系刀名谱＝R177 a13bd899（首刀）→本续棒二 R179。

## 续棒三（R180·RENDER-SKIRT23-EV 续棒三·提交哈希见本节末检索锚）

### 目标
调度续棒令（R179 8dc2342d 落库确认后）：R179 沿留②＝FUN_6f6feb50 余二站宿主可达性（0x6f6eeb8b／0x6f6eed1a）。面路由：本窗做沿留②；不取 R179 沿留①（SKIRT22 续棒在办）、SKIRT22 窗面、Storm!264、待桥件。

### 开工对账
- fetch 后 HEAD=origin/main=`2e3ff9b4`；班中前移 8dc2342d→2e3ff9b4＝3 笔〔66e0d8d5 DOTA-CINEGATE-EV27／4a11dd29 DOTA-CINEGATE-EV20 续棒六／2e3ff9b4 DOTA-CINEGATE-EV28〕均非 render 台账面＝台账末节仍为本窗 R179／增补四十五＝本刀接取 R180／增补四十六。台账真身末节现读 R179→取 R180；e0300.md 末节增补四十五→取增补四十六（构建脚本按 HEAD 现读自动取号）。
- 查库：两站址只见于 R179 增补四十五 C1 与本窗任务记录（站址级「余二站宿主可达性不在本刀裁定」）；两宿主与四小体 own-body、'WESTRING_MENU_REDO/UNDO' 串、CUndoable/CUndoableGroup 虚表全库零在档。
- 件名核查：`probe_render_skirt23c_ev.py`／`render-skirt23c-ev.txt` 全库零命中后落件。

### 证据 ID
- 登记：`docs/evidence/e0300.md` 增补四十六节（A 菜单项文本体一对／B 谓词与执行体／C RTTI 定名／D 可达性与死码带扩展／E 沿留与验证）。
- 引用（不重证）：E-0300 增补四十三（死码带与二进制级通道）、增补四十五（FUN_6f6feb50 54 臂码表、undo 列表对象域、Storm 序号）；E-0281 定谳F（FUN_6f700320、Ordinal_503）；E-0300 增补视域矩形体（FUN_6f6eed60 起点＝边界锚）。
- 基准哈希（探针 S0 门）：Game.dll sha256 e04d1716…0c3a。

### 资源/REA 依赖
零 REA job、零桥 capstone PE 直读、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台；只读盘面 Game.dll。

### 定谳摘要
- FUN_6f6eeb30＝Redo 菜单项文本体、FUN_6f6eecc0＝Undo 菜单项文本体（同形一对，各 51 条）：标签来自 WorldEditStrings，可撤销/重做时追加下一动作的类型名。
- 谓词 CanRedo/CanUndo 与执行体 Redo/Undo 四小体全形，印证对象域 {+4 条目数,+8 游标,+0x14 条目数组}。
- RTTI：条目基类 CUndoable（GetType 缺省返 −1，对应 WESTRING_UNKNOWN 回退）、派生类 CUndoableGroup。
- 可达性：两文本体、两执行体逐通道全零；两谓词与 FUN_6f6feb50 的调用站全落死码体＝死码带扩为十七体 2862B。
- 界：CUndoable 虚表在带外有 11 处写入站，该族对象在带外被构造；本定谳只限带内各体，不据此判整个 Undo 框架死码。

### 未决项
- CUndoable 族带外构造站 11 处的宿主可达性；CUndoable 虚表 slot3/slot5 与 CUndoableGroup slot3/slot5 own-body。
- CUndoableGroup GetType 覆写（0x6f6ee490）的子条目选取规则未读。
- undo 列表对象自身的类名沿留（非虚调用、无 RTTI 锚）。

### 实现范围
零行为代码。新件：`evidence/parsers/probe_render_skirt23c_ev.py`、`evidence/summaries/render-skirt23c-ev.txt`。共享档增量（BLOBFILE 自落位前一刻 HEAD blob·显式 --base）：`docs/evidence/e0300.md` 增补四十六节、台账 R180 节、tr-render 前沿行；本任务记录追本节。EVIDENCE.md／TRACKS.md 索引与 crates 零触碰；他窗在途件零触碰。

### 验证结果（实际输出）
```
python -I evidence/parsers/probe_render_skirt23c_ev.py --write   → rc=0
  TOTAL 8  PASS 8  FAIL 0
双跑 sha256：91767457714c0531cb0d6f3fb09b92fb6a8969d376bd1db1d96d9f87a3076b5f（两次相同）
python -I evidence/parsers/probe_render_skirt23c_ev.py --check   → rc=0
  CHECK: SAME 91767457714c0531cb0d6f3fb09b92fb6a8969d376bd1db1d96d9f87a3076b5f
摘要 5826B 纯 LF（CR=0）
```
纯取证零码：cargo 门不适用；全量未跑（多窗口令）。自检红一笔为本窗自身面（邻体首字节锚手写 56，实为 c6，被断言拦下）；另按机器读数收紧两处措辞（CanRedo 条件是 0≤；谓词条数我目测 11，实为 13/12）。

### 调度检索锚
本节核销检索：按提交哈希（本提交）或台账 R180 节「R179 沿留②闭合」句核落库；本窗世系刀名谱＝R177 a13bd899→R179 8dc2342d→本续棒三 R180。
