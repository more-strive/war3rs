# 任务记录：B8 取证窗——对局线运动域路径收口五问（E-0250 增补八，2026-12-01）

## 1. 目标与边界

- **身份**：B8 窗（纯取证，对局线运动域），承接 B7（battle 台账 R41，E-0250 增补七）。
- **核心目标**：使用零桥 capstone + `uc_emu32` 真字节执行台 + `testdata/WarcraftIIIFrozenThrone` MPQ 对象库真档静态解析，将 E-0250 增补七未决项中「无需启动 War3.exe 即可静态闭合」的五项一次收口，把真图运行期依赖收窄到不可再静态缩的最小集，为下一写码窗提供完整运动路径契约（C28 起）。
- **五个问题**：
  - **Q1 放置链单位支搜索核闭合**（增补七未决 2/5）：逐指令转录 `FUN_6f0f6940`（环形回退足迹搜索核，含 5 轮外扩参数、步长与终止条件）与 `FUN_6f0f67b0`（slot 位型分类），在执行台上用合成格网跑通「首格可放 / 首格受阻外扩命中 / 全阻失败」三组真字节向量，补齐 C27 搜索核契约。
  - **Q2 足迹数据 `[rec+0xcc]` 对象库真档静态对接**（增补七未决 2）：查库后沿 `FUN_6f327020`（`'pPathingFootprint'`、登记表 `0x6fbe6114`）追足迹对象的字段结构，并直接读 `testdata/WarcraftIIIFrozenThrone` MPQ 内单位/建筑 SLK（`UnitData.slk`/`UnitUI.slk` 等 `pathTex` 键）与 `PathTextures\*.tga` 真档，确认磁盘 TGA 像素/颜色码到引擎足迹网格编码的静态映射（定位解析函数地址并真字节对拍）。
  - **Q3 多成员簇逐句与向量**（增补七未决 3）：转录 `FUN_6f117d10`、`FUN_6f117f00`（成员登记＋散布）、`FUN_6f116640`（质心计算），在执行台跑通 2–4 成员簇的散布/质心/群组限速 `T=min` 真字节向量，给出多成员簇落码契约（或明确尚缺的运行期输入）。
  - **Q4 记录旗 `0x200000` 支与清簇触发链**（增补七未决 4）：转录 `FUN_6f11c4e0`、`FUN_6f053df0`、清簇触发链本体（`FUN_6f118720`／`FUN_6f118360→FUN_6f119910`）及簇后处理（`FUN_6f115dd0`/`6f118c40`/`6f118ae0`），对照 R40 帧 104 清簇承载，裁定到点后清簇的精确条件与顺序。
  - **Q5 移动类型调度表与上下文静态写站穷举**（收窄增补七未决 1）：全 `.text` 字节扫描所有读写 `0x6fbc5ff8`（16×0x70 调度表）、`[C+0x9c]`、`[P+0x90]` 及间隔表 `0x6f9612ec` 的指令站点，分辨哪些由静态常量/SLK 装载填充、哪些确属运行期态——把未决 1 的他机配方精确收敛到真正不可静态闭的字段。
- **红线**：
  - 零 `crates/` 行为码（仅纯取证）；
  - 零 REA job、不碰共享桥；
  - 零 War3.exe 启动或 attach，不读运行期活进程内存；运行期仍缺项写入收窄后他机配方；
  - R40/R41 既定勘正候选（24..36）只引用不重裁；
  - 每条新公式须经 `uc_emu32` 真字节对拍且新探针双跑同哈希入 `evidence/parsers/` 与 `evidence/summaries/`。

## 2. 开工核对（2026-12-01）

- 基线提交：`HEAD = origin/main = dfc5bccd1894fe0f71abc8085d7816072dd5ae12`，工作树干净（零他窗在途改动）。
- 目标二进制哈希：
  - `testdata/WarcraftIIIFrozenThrone/Game.dll`：`e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（吻合 E-0001/E-0250）。
  - `testdata/WarcraftIIIFrozenThrone/Storm.dll`：`f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb`。
- 权威面核对：`docs/evidence/e0250.md` 末节为增补七（AN..AR、C24..C27、未决 1..6）；`.zcode/plans/battle-parity-ledger.md` 末节为 R41。

## 3. 证据 ID 与资源/REA 依赖

- 主挂号：`E-0250`（增补八，不占新号）。
- 引用既有证据：`E-0250`（增补四..七、消费注记六/七）、`E-0261`（`FUN_6f0f6940` 初始伪码读法、objdb 字段绑定总表 `FUN_6f693130` `pathTex` 项）、`E-0046`（TGA/PathTextures 语料锚）、`E-0229`（SLK/对象库查库入口）、`E-0257`（`FUN_6f327020` 注册表缓存核）、`E-0130`（MPQ 覆盖序）。
- 资源依赖：`testdata/WarcraftIIIFrozenThrone/{Game.dll,Storm.dll,war3.mpq,War3x.mpq,War3xLocal.mpq,War3Patch.mpq}`。
- REA 依赖：零新 REA job（纯零桥 capstone + `uc_emu32` 执行台 + MPQ 静态解析）。

## 4. 实现范围与文件面（纯取证，零 crates/ 行为码）

- 新增探针与摘要（待落位）：
  - `evidence/parsers/probe_e0250j_pathclose.py` → `evidence/summaries/e0250j-pathclose-asm.txt`（Q1..Q5 静态反汇编转录、全 `.text` 读写站穷举、MPQ SLK + PathTextures TGA 真档静态解析）
  - `evidence/parsers/probe_e0250j_pathclose_emu.py` → `evidence/summaries/e0250j-pathclose-emu.txt`（Q1..Q4 真字节执行台对拍：放置搜索核三向量、足迹 TGA 解析真字节对拍、2–4 成员簇散布/质心/限速、旗 0x200000 与清簇触发链、朝向归一化 `FUN_6f053df0`）
- 共享文档更新（仅增量，提交前基于 HEAD 造 blob）：
  - `docs/evidence/e0250.md`（认领块 + 文末追加增补八 + C28 起落码契约 + 验收向量 + 收窄后他机配方）
  - `docs/EVIDENCE.md`（只改 E-0250 行增补列）
  - `.zcode/plans/battle-parity-ledger.md`（文末追加 R42）
  - `docs/TRACKS.md`（只动 TR-BATTLE 已取证/待取证②/前沿① 与台账末节索引对局行）

## 5. 进展、结论与未决项（2026-12-01 收口）

- **全部五问（Q1..Q5）静态面闭合，均经 `uc_emu32` 真字节对拍＋独立 Python 参考模型验收**：
  - **Q1（事实 AS、C28）**：转录 `FUN_6f0f6940`（217 条）、`FUN_6f0f67b0`（124 条）、`FUN_6f03baf0`/`6f03be10` 及四向环扫体 `6f0f77d0/7980/7ce0/7b30`；确认 slot 四档阈值 `{<0.5→0, [0.5,1.0)→1, [1.0,1.5)→2, ≥1.5→3}`、四向逆时针轮换环扫（勘正候选 40）、`FUN_6f03be10` 5 轮外扩（`±8.0`, 步长 `4.0`, 每轮 20 次采样；伪随机依赖 CRT thunk `0x6f001d80` 写 `[0x6fbb81d0]=−1.0`）。执行台三向量（首格可放 / 3×3 受阻 4 向×2 输出外扩命中 / 9×9 全阻失败）＋slot 8 点＋5 轮外扩＋`FUN_6f11b410` 延迟条目环全与参考模型逐位一致。
  - **Q2（事实 AT、C29）**：追通 `FUN_6f324b90`←`FUN_6f335730`→`FUN_6f20dfa0`（`0x6fbe4610` 哈希表）→`CPathingFootprint` 构造器 **`FUN_6f200b00`**（`CPathingFootprint.cpp` vtable `0x6f970be8`）：经 E-0046 `FUN_6f6f0640` 读 BGRA 后按 `R&1→0xD2`、`G≠0→|=0x04`（置 `[+0x64]|=1`）、`B&1→|=0x08`（忽略 A）写入列主序格 `grid[x*tga_h+y]`（`[+8]=tga_h, [+0xc]=tga_w`, 半尺寸 `×16.0`）。MPQ 四档覆盖序 5 份 SLK 共 162 个 `pathTex`/`pathTexDeath` 中 **161/161** 份真档 `PathTextures\*.tga` 全部解出（编码恰好 5 值 `{0x00,0x08,0x0C,0xDA,0xDE}`）；执行台 8 份代表真档 TGA 跑 `FUN_6f200b00` 逐字节相等＋`FUN_6f211780` 格架吸附 64/64 逐位相等。
  - **Q3（事实 AU、C30）**：转录 `FUN_6f117f00`（递归连通分量聚类：纯欧氏阈 40/90；路径支 `FUN_6f10ef30` 依赖查询对象 B）、`FUN_6f11a5a0`→`FUN_6f116640`（先写质心入 `[K+0x54/+0x58]` 交 `FUN_6f11a030` 算群组方向，后被领队现位覆写）、`FUN_6f1162a0`/`6f1177b0`/`6f117d10`（群组限速 `T=min`＋领队 `0.95` 减速支）。执行台 4 场景（2 员 / 3+1 拆簇 / 4 员全簇 / 裸 ctxB 退化对照）全过。
  - **Q4（事实 AV、C31）**：全 `.text` 扫得 `0x200000` 记录旗写站仅两处（`FUN_6f117a40` 编队投影排序按优先级 `([P+0xd8]>>12)&0xf` 礼让、`FUN_6f11a2e0` 助手）；置位成员走 `FUN_6f11c4e0`（`gate=1` 强制 `spd=0` 仅原地转向＋清路径）；`FUN_6f053df0` 朝向归一化＝软浮点 `fmod(x,|y|)`（12 点真字节对拍）；清簇精确两阶段：帧 103 尾部 `8ae0→9c30→da90→d6f0(0)` 解绑 `P.cluster=(−1,−1)`，帧 104 首部 `8360→9910` 摘除成员至 `K.n=0` 触发 `FUN_6f116110` 清簇摘链（另 `K+0x80 bit 0x1000` 无领队门首帧即清簇）。
  - **Q5（事实 AW、C32；勘正候选 37..39）**：全 `.text` 3,422,585 指令扫闭调度表 `[0x6fbc5ff8,0x6fbc66f8)` 全 25 处引用——16 项由 CRT `0x6f003470` 调 `FUN_6f111e20` 静态写死 `{档0:(5000,3,800), 档1:(2000,2,300), 档2:(400,2,900), 档3:(700,1,1100)}`，`FUN_6f944720` 实为 `_atexit` 析构器（勘正 37），零运行期 SLK 写站；间隔表 `0x6f9612ec = [10,10,64,32]`；CRT 11 运动带常量全钉值；勘正 `[P+0x90]`/`[C+0xb4]`＝`flush_div32(max(collision,1.0))` 碰撞半径（勘正 38）、`[C+0x9c]`＝`movetp` 静态映射出的通行阻挡掩码 `(blk&0xffffff)|(blk<<24)`（勘正 39；9 档全对拍），搜索预算真在 `word [C+0x84]`。
- **未决项（收窄后最小集）**：
  1. 收窄后他机配方仅 **2 项**：①查询对象 B `[mgr+0x250]` 真图装载态距离场数据；②主路径器 `[mgr+0x24c]` WPM/足迹叠写样本与 `[Agile+0x80]`/`[0x6fb593cc]` 现值核验。
  2. 静态可另窗补齐项：建筑放置把 `CPathingFootprint` 刷入 `[pf+0x1c]` 的写站、`FUN_6f11a030`/`FUN_6f11a0e0` 编队偏移散布逐句、E-0241 doo 同链（宿主静态缺席维持阻塞）。
  3. 待桥项：本窗新转录各体 Ghidra 伪码与 xrefs（非阻塞）。

## 6. 验证结果（聚焦口径：纯取证零行为码，不跑全量）

- `python -I evidence/parsers/uc_emu32.py testdata/WarcraftIIIFrozenThrone/Game.dll --selftest`：exit 0，**10/10 PASS**。
- `python -I evidence/parsers/probe_e0250j_pathclose.py testdata/WarcraftIIIFrozenThrone evidence/summaries/e0250j-pathclose-asm.txt`：exit 0，**180/180 PASS**（4099 行），双跑文件 sha256 同为 `1b21c33eda7bfba81d75244fb8b0c13129a881faa83b64b133cb2d29a33020d5`（内容 sha256 `8acd66f18da83a2d0aa06bb9420253afebb25bb873bb0de765f8b6ff9a2778fa`）。
- `python -I evidence/parsers/probe_e0250j_pathclose_emu.py testdata/WarcraftIIIFrozenThrone evidence/summaries/e0250j-pathclose-emu.txt`：exit 0，**169/169 PASS**（87 行，零页嫌疑 0 命中），双跑文件 sha256 同为 `30ae6a05d5f9a0ba141b8fcd08179f945bed0398aec10d9a5d59b34ed82abc26`（内容 sha256 `be8537fddedf7465d29ad33157c82ffa97f973db1c2af7c0f291caa6f4c2e752`）。
- `cargo test --workspace --test evidence_index_format`：exit 0，**5 passed / 0 failed / 0 ignored**（0.03s，表结构/标题56状态枚举/行序/开发增补单段上限/链接在档全绿）。
- 零 `crates/` 行为码修改、零 REA job、零 War3.exe 启动/attach。

