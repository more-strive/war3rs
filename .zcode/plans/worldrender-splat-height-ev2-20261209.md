# 世界渲染线 w44 第㊴轮｜SPLAT-HEIGHT-EV2 纯取证（2026-12-09）

## 目标

清账 `docs/evidence/e0300.md` 增补十七（SPLAT-HEIGHT-EV，w44㊳）未决清单的可静态项，零产品代码改动：

1. ② `FUN_6f725e80` 分类体数据依赖转录（`+0x100/+0x104` 块表与 `+0x21e0` 读法，分类普查带界）。
2. ⑥ 四个 4CC 键 `tarc/ppir/vwvm/dnar`（内存字节序）对应四体 `0x6f7707d0/0x6f770dd0/0x6f770920/0x6f770c20` 的职责转录。
3. ⑤ `FUN_6f368e90` 内层分支闭合（`0x6f369123` 的 `[+0x38c]=0` 分支条件：局部 `[ebp-0x6c]/[ebp-0x68]` 与 `0x6f02f3f0` 返回值）。
4. ⑦ 「记录字节==装载器字节」静态可证面（能证则证，运行期部分维持他机登记）。
5. ③ 置位站甲 `0x6f392270` 零引用面复核（静态不可达负事实带界重验）。

## 证据 ID

- 宿档：E-0300（增补十八，SPLAT-HEIGHT-EV2，w44㊴）；零新 E-ID。
- 上游：E-0300 增补十六 §D/§F、增补十七 A–G（未决 ②③⑤⑥⑦）；对账：E-0314 Q3（`CTerrainDeformation`＋形变类型表＋四高度函数＋U-W2）、E-0298（装载器/法线域）、E-0249（tile 装载）、E-0328（CGameUI::ShowInterface 同偏移辨析）。

## 资源/REA 依赖

- 目标身份（开工实核）：`Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`、
  `War3.exe` sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`（`testdata/WarcraftIIIFrozenThrone/`）。
- 开工 HEAD `50d1b728`（与派工基点一致）；REA 共享桥冷（驱动未运行、Ghidra 桥冷、队列 2 项＝桥冷探针计数），
  未预热、未投新 job；走零桥 capstone＋`uc_emu32` 通道＋合成流真装载器台架（`evidence/parsers/`）。
- 红线：零 `War3.exe` 启动/attach、零运行期（进程内存类）探针、零视觉判读/OCR、零 `crates/` 触碰。

## 查库结果（命中即引用，不重复取证）

- ⑥：`docs/evidence/e0314.md` Q3（对局线 T1 窗 2026-12-02）已把 `[terrain+0x790]` 定名 `CTerrainDeformation`、
  四键记 `crat/ripp/mvwv/rand`→四体、四高度函数真字节对拍 7894 点——本窗转为**对账＋补充**（键两种写法辨析、
  键→建体→间接调用链钉、求和站多条目向量闭合 U-W2、在档探针 `--check` 复跑 190/190）。
- ⑦：装载器本体 `FUN_6f733490` 在库 raw（e0212d15c 伪码/e0300j asm）与 E-0298/E-0249 判读——本窗合成流真字节
  执行台把「打包模型 vs 装载器字节」逐字节对拍闭合，并产出两处勘误候选（旧式 rec[8]/rec[0xc]）。
- ②：增补六 P 节（`FUN_6f725e80`=逐点地面类型查询、`ctx+0x9c4` 网格）＋增补十五 4b（迷雾链）——本窗补全五体链、
  勘误「+0x100/+0x104 块表」不在本链、写方普查与决策表穷举。
- ⑤：增补十七 §D/§F⑤、E-0313（`FUN_6f368e90` 五路 4CC 分拣宿主）、E-0264/E-0333（`[+0x1d8]` 读站）——本窗闭合门段。
- ③：增补十七 §D（甲零 E8/E9、零 dword）——本窗两独立通道＋阳性对照＋带内孪生写对复核，结论维持。

## 验收输入与预期（主向量）

| 向量 | 输入 | 预期（实测） |
|---|---|---|
| 决策表穷举 | 合成 6×6 w3e 经真装载器建地形；位9×旗×格值7档×rec[0xc]高2位4态×36角 | 4032 例真字节类/门对拍模型零不符 |
| 四图分类普查 | BootyBay/LostTemple/GnollWood/DotA 装载器真记录 | 六制门=1 角数真字节=模型；末行末列 289/321/321/257 |
| 求和站多条目 | `FUN_6f727660` 七向量 | (1,失活,2)=3.0；(2^24,1,1)=2^24；(1,1,2^24)=2^24+2；门关恒 0 |
| 门段五景 | `0x6f369044..0x6f36912d` 中段起跑 | 门 0→不调不清；门≠0→恰 1 调＋清 0（与返回值无关） |
| 装载器逐字节 | 四图合成流真 `FUN_6f733490` | 主循环快照==真式模型全等；旧式差异恰字节 8/12 各 n |
| 尾站刻画 | `FUN_6f73cd30` 前后快照 | 改写⊆{13,16..26}；byte13 站点宿主=`FUN_6f72d1d0`；refill=0 |
| 真档复核 | DotA tile[11314] 装载器真记录 | 字符 'S'/kind2/S−1/加成0/mask1=977.25（同增补十七 §C） |
| 站甲零引用 | 三形扫描＋对照 | 甲 0 命中；乙 rel32=2、虚表槽=1、`6f368e90`=1、`6f725e80`=2 |

## 实现范围

仅证据与文档：`docs/evidence/e0300.md`（认领块＋增补十八）、`docs/EVIDENCE.md` E-0300 行 token、
`docs/TRACKS.md` 台账末节索引渲染行、`worldrender-parity-ledger.md` 第㊴轮、本任务记录；
探针 `evidence/parsers/probe_e0300_splat_height_ev2.py`＋台架 `evidence/parsers/e0300_shev2_rig.py`＋
模型 `evidence/parsers/e0300_shev2_models.py`＋摘要 `evidence/summaries/e0300-splat-height-ev2.txt`。
不改 `crates/`。

## 未决项

1. 勘误候选五处待归属窗裁定：增补十六 §D 表 rec[8]（真式 `0xE0|(flag&0xF)` 非 `0xEF^`）/rec[0xc]（无 0xF0 基底）；
   增补十七 §F②「+0x100/+0x104 块表」不在分类链、§F⑤「内层分支」不存在、§B-3「层容器」正名＝`CTerrainDeformation`。
2. rec[8] 钳制上限 `[+0xf0]`（tileset 数）的运行期写方（沿 E-0314 U-1 装载链）。
3. byte13（rec[0xc] 高字节）法线域旗的位语义（归 E-0298/E-0314 rec+0xc 旗域）。
4. `[+0x9c4]` 迷雾网格非零分配方（运行期）与真机装载时序（他机登记）。
5. v<11 装载路径 `FUN_6f7438d0` 未投 loader 向量（四基线全 v11）；`FUN_6f368e00`（`0x6f3688bf` 第二读者）未转录。
6. 站甲 `0x6f392270` 若他机运行期观测到 `[wf+0x38c]` 置 1 而 `+0x328` 无对应写，须回补热补丁/间接跳转面（增补十七 §F③ 沿留）。

## 验证结果

- `python -I evidence/parsers/probe_e0300_splat_height_ev2.py testdata/WarcraftIIIFrozenThrone/Game.dll`
  → **52/52 PASS**（EXIT=0）；`--write` 与 `--check` 逐字节同；双跑 stdout sha256 同
  `63f90680c96bc7e04bda45222667dd02cf555ad15b4aff3afd3e5ec85d218608`；
  摘要 `evidence/summaries/e0300-splat-height-ev2.txt` 19,129 B。
- `probe_e0314_terrain_widget_emu.py --check` 复跑：190/190、DOUBLE-RUN ALL-MATCH、EXIT=0（摘要 sha256
  `68f2acc0…e9d093` 与档载一致）。
- `cargo test -p war3 --test evidence_index_format` 实跑：见下「登记后验证」。
- 全量未跑（纯取证窗零 `crates/`；多窗口令 2026-12-05）。

## 交付物

| 件 | 状态 |
|---|---|
| `evidence/parsers/probe_e0300_splat_height_ev2.py` | 新增，五部分 52 项断言（A 分类链／B 形变对账／C 门段／D 装载器／E 站甲） |
| `evidence/parsers/e0300_shev2_rig.py` | 新增台架（Scanner 三形引用扫描／位移普查／Emu／合成流真装载器 Loader／四图取数） |
| `evidence/parsers/e0300_shev2_models.py` | 新增纯 Python 参考模型（角键/迷雾 AL/类/门/28B 记录/门段/形变求和） |
| `evidence/summaries/e0300-splat-height-ev2.txt` | 新增，19,129 B（`63f90680…d218608`，双跑同哈希） |
| `docs/evidence/e0300.md` | 认领块＋「增补十八（SPLAT-HEIGHT-EV2）」A–G 全节 |
| `docs/EVIDENCE.md` | E-0300 索引行：开发列＋`w44㊴ SPLAT-HEIGHT-EV2：增补十八纯取证（零码）`、增补列＋短指针；条数 335 不变 |
| `docs/TRACKS.md` | 第 54 行台账末节索引渲染行 → 第㊴轮前插 |
| `.zcode/plans/worldrender-parity-ledger.md` | 追加「w44 第㊴轮」节 |
| `.zcode/plans/worldrender-splat-height-ev2-20261209.md` | 本记录（开工骨架＋收班回填） |

## 行尾与提交口径（本窗实测）

- 开工实测：`docs/EVIDENCE.md`／`docs/TRACKS.md`／`docs/evidence/e0300.md` 的 HEAD blob 为**纯 CRLF**
  （CR=LF=394/262/3115），与派工任务书所写「共享档 BLOBFILE 自提交时 HEAD 字节构造（纯 LF）」不符——按实读执行：
  三件均为「HEAD 字节＋本窗增量（CRLF）」直列路径提交（守卫⑤ H=CRLF∧C=CRLF 原样入库）；台账
  `worldrender-parity-ledger.md` 纯 LF、python 追加 LF 节。共享文档提交前一律从当刻 HEAD 重造（基点竞速防陈旧 blob）。
- 工作树他窗在途件（开工盘面）：`crates/war3/src/glue/mod.rs`、`docs/evidence/e0325.md`、
  `.zcode/plans/{battle-heromisc-w2,menu-chat-hist,menu-chat-layout-ev2}-20261209.md`、`crates/war3/src/glue/textarea.rs`
  ——非本窗面，零触碰。

## 登记后验证

- `cargo test -p war3 --test evidence_index_format` 实跑（主目录共享 target）：**5 passed; 0 failed; 0 ignored**
  （0.03s），EXIT=0（首轮即过；同班他窗构建风暴期间单发 LNK1104 一例，循环重试口径下未复现）。
- 增补十八正文地址对探针机械核对：正文段 0x6f… 地址 75 个，探针/台架/摘要 pins 缺失 **0**（零桥纪律 15）。
- 提交后核对：`git show --stat` 清单＝本节交付物九件；`git log -1` 父提交＝提交时刻 HEAD（重读核定）；
  push 后 `git ls-remote` 核远端头。
- 全量未跑（多窗口令 2026-12-05；本窗纯取证零 `crates/` 触碰，聚焦口径＝`evidence_index_format` 5/5＋探针
  52/52＋E-0314 复跑 190/190）。

