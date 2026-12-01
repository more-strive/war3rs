# B7 取证窗任务记录：对局线 E-0250 增补七——寻路层地图装载态＋A* 逐式＋航点切换帧向量＋放置链单位支（2026-12-01）

## 0. 身份与范围

- 窗口＝B7（纯取证，对局线 battle 线）。任务记录=本档。
- 权威面：`docs/evidence/e0250.md` 增补六（事实 AF/AG/AH/AI/AJ/AL/AM＋契约 C18..C23＋勘正 24..28＋未决七）＋消费注记七（勘正 29..33＋未接项 1..7）；产物 `evidence/summaries/e0250h-walk-asm.txt`、`e0250h-walk-emu.txt`；执行台先例 `evidence/parsers/probe_e0250h_walk_emu.py`／`probe_e0306b_layer_wordtable_emu.py`。
- 本窗目标（Q1..Q5）：
  - Q1 查询对象 B 路径上下文装载期填充（[C+0x9c] 预算／[C+0xb4]=[P+0x90]／航点数组基）＋移动类型调度表 0x6fbc5ff8 初始化写方＋wpm 真实标签装载对接——产出「装载态静态钉值＋可执行重建配方」（真图 Booty Bay）。装载态以「静态写站＋装载序钉值」闭；运行期值一概不读，不足写他机配方。
  - Q2 A* 四体（FUN_6f0f7170／6f0f6c20／6f0f7ec0／6f0f4390）优先级与估计公式逐行＋执行台得「航点切换帧」向量（穿障/绕障）；寻路层落码契约 C24 起（瞄点来源接口、重算周期 FUN_6f1135e0 触发）。
  - Q3 放置链单位支 FUN_6f03baf0→FUN_6f11b410 全链逐行＋足迹型数据 [rec+0xcc]（查库后走对象库真实文件读取）。
  - Q4 放置路径量化语境（谁置哨兵/0.25 格量化）；C20 读穿兼容性只报不改。
  - Q5（余量）多员簇（FUN_6f117d10/6f117f00/6f116640）、记录旗 0x200000 支（FUN_6f11c4e0）、FUN_6f053df0、清簇触发链、E-0261 勘正候选组织。
- 本窗红线（逐字）：装载态以「静态写站＋装载序钉值」闭；运行期值（[Agile+0x6c/0x70] 实值/BSS cell/调度表运行期内容）一概不读，不足写他机配方；步进/寻路式不入契约除非真字节对拍；R40 未接项与勘正候选只引用不重裁（E-0261 勘正候选 24/25 归该窗；E-0241 未决①只复核）。
- 撞面：M9/W10 零交集。产出＝e0250.md 增补七（寻路层契约 C24 起）＋对局台账（预计 R41）＋TRACKS TR-BATTLE 待取证②/前沿①。零 `crates/` 触碰、零 War3.exe 启动/attach、零 REA job。

## 1. 开工三核对

- `git fetch` 后 HEAD=`ebc6d457`=origin/main `ebc6d457`，同步。工作树在途改动全属他窗：`crates/war3/src/{glue/mod.rs,glue/spritelayers.rs,menuflow.rs,menuflow/assemble.rs,menuflow/runtime.rs,menuflow/window.rs,render/geoset_anim.rs,render/model3d.rs}`（M）＋ `.zcode/plans/*` 与 `crates/war3/src/glue/seqreq.rs`、`crates/war3/src/menuflow/cornerseq.rs`、`crates/war3/tests/{menu_corner_seq_e0306.rs,zz_tmp_dump_seqs.rs}`（??）——菜单线/世界渲染线在途，本窗零触碰。
- 目标 Game.dll sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（本地 `D:/Temp/w3-shot-20261123/Game.dll` 复核吻合）。
- 台账末节＝`.zcode/plans/battle-parity-ledger.md` R40（末节「下一刀＝取证班：路径层〔地图装载态…〕/放置链单位支/放置路径量化闭合」＝本窗）。证据档增补六＋消费注记七为末节，未被他人追加。行尾：`git show HEAD` 四档（e0250.md/EVIDENCE.md/TRACKS.md/ledger）均**纯 LF**；`core.autocrlf=true`，工作树检出为 CRLF（e0250.md/ledger 真身 LF、EVIDENCE.md/TRACKS.md 检出 CRLF）；提交经 autocrlf 归一为 LF，`git diff --stat` 只显本窗改动（无整档行尾翻写）＝verified。
- 工具链：capstone 5.0.7／unicorn 2.1.4 在 `.local/pylib`（uc_emu32 自动 sys.path 注入）；本窗零 cargo 行为码，仅末尾 evidence_index_format 测试。

## 2. 查库先行（不投新 REA job）

- A* 四体（6f0f7170/6f0f6c20/6f0f7ec0/6f0f4390/6f0f4860/6f0f74b0/6f0f5460/6f0f5100）：增补六 事实AI 在档（体级转录于 `e0250h-walk-asm.txt`）；本窗复用，不重复取证。
- 放置链（6f03baf0/6f11b410/6f11b550/6f0f6940/6f03be10/6f0f67b0/6f0f76b0/6f211780）：增补六 事实AL 在档；6f11b410/6f11b550 本窗转录（此前「未转录」）。
- 调度表/上下文全局/CLrPath 复位/哨兵：6f944720/6f771b16/6f1120c0/6f113870/6f114c20/6f1127b0/6f10b490 逐体 grep `docs/evidence/`——地址级引用散见（事实AI/AH/AL、增补五勘正 15 装载序），**体级空白**；本窗 static 探针全文转录补洞。
- `FUN_6f053df0`、多员簇 6f117d10/6f117f00/6f116640、旗 0x200000 支 6f11c4e0：增补六未决 3/4/6 在档候选；本窗只复核不展开（沿留）。
- 结论：全部可由盘面只读＋在库转录闭合，零 REA job、零桥、零 War3.exe。

## 3. Q1 装载态（静态写站＋装载序钉值＋他机配方）

- **移动类型调度表 `0x6fbc5ff8`（16 项 ×0x70）**：静态初始化器 **`FUN_6f944720`**＝`push 0x6f1120c0; push 0x10; push 0x70; push 0x6fbc5ff8; call FUN_6f771b16; ret`——**经 CRT 初始化表**（地址 `0x6f003811`∈`0x6f003470` 段，find_dwords 命中、非 `call rel32`）调用；构建器 `FUN_6f771b16(base,0x70,0x10,ctor)`；构造器 **`FUN_6f1120c0`＝裸 `ret`**⇒ **盘面态每项全零**（旗字/并发/等待链皆 0）。运行期由数据装载填充（不读）。
- **搜索上下文全局 `0x6fbc5fe8/5fec/5ff0/5ff4`**：写方两处——**`FUN_6f114c20`**（设搜索上下文）与 **`FUN_6f113870`**（路径层收尾／周期重算尾站），算法同构：`[0x6fbc5fe8]`＝模式字（由 `[C+0xb4]` 浮点导航分类对盘面常量 0.5〔`0x6fb593f0`〕/0〔`0x6fbb81d8`〕/1.5〔`0x6fb59418`〕比较→{0,1,2,3}；`[C+0xb4]=0`⇒0）；`[0x6fbc5fec]`＝`FUN_6f115470(C)` 首回值（搜索器族对象）；`[0x6fbc5ff0]`＝该对象 `[+0x1c]`（子对象）；`[0x6fbc5ff4]`＝`FUN_6f114c20` 写实参 P（`113870` 写 0）。`FUN_6f113870` 后段清 stale `[C+0xa4]`（若其 `[+0x38]==-1`），取 `FUN_6f115460(C)=[mgr+0x250]` 的 `[+0x1c][+0x68]` 作坐标调 `FUN_6f1144c0(C,1,&pt)`。
- **CLrPath vt+0x0c 复位 `FUN_6f1127b0`（装载序钉值）**：`[C+0x9c]=0`（预算）／`[C+0xb4]=[0x6fbb81d4]=0`（通行掩码）／`[C+0x88]=0x200000`（旗）／`[C+0x74]=-1`（A 下标）／`[C+0x7c]=0`／`[C+0x84]=0x19002bc`／`[C+0x48]=0x80`／`[C+0x78]=-1`（B 下标）／`[C+0x80]=0`／`[C+0x68]=0x80`。懒建路径后（emu 实测）：`[C+0x84]`→`0x138802bc`（低 16 位 `0x2bc=700`＝预算）、`[C+0x86]=0x1388=5000`、`[C+0x88]`→`0x00600000`（簇建 OR 0x400000）。
- **provider CPoPos 基类复位 `FUN_6f10b490`（Q4 哨兵语境）**：`[P+0x78]=[P+0x7c]=[0x6fb66dec]=c7fa0040(−128000.5)`（哨兵格值）、`[P+0x80]=[P+0x84]=[0x6fbb81d4]=0`、`[P+0x90]=[P+0x8c]=[0x6fbb81d4]=0`、其余经 `FUN_6f10d6a0`/`FUN_6f10bcc0`。
- **他机配方（Booty Bay 真图装载态；本机禁令下运行期值不读）**：窗口模式装载真图后只读导出——(a) `[0x6fbc5ff8+i*0x70]` 16 项运行期内容（旗/并发/等待链）；(b) `0x6fbc5fe8` 模式字与 `5fec/5ff0` 搜索器子对象字段；(c) 某运动单位 C 的 `[C+0x9c]/[C+0xb4]/[C+0x88]/[C+0x84]`；(d) provider `[P+0x90]` 通行分类实值；(e) `FUN_6f107740(mgr)`→pf 的 `[pf+0x1c]` 格对象 cell 数组（地图尺寸、不可走编码样本）；(f) wpm 真实标签。均以「静态写站＋装载序钉值」交接，不在本机执行。

## 4. Q2 A* 逐式与航点切换帧向量（本窗核心）

- **估算式 `FUN_6f0f7170`（整数 octile）真字节对拍**：起节点 `h=node[+0x18]` 与 Python 模型逐位相等（Δ=(16,0)→h=240）。纯函数钉值：`h(16,0)=240`、`h(0,9)=135`、`h(7,7)=140`、`h(1,1)=20`。模型＝`max=15·max(|dx|,|dy|)、min=15·min`；`max>>2≥min`⇒`h=max`；否则固定点细化（镜像 asm `0x6f0f7171..0x6f0f71e7`）。正交边权 15(0xf)、对角 21(0x15)。
- **优先式＝f=g+h**：沿真实父链 g 步进∈{15 正交,21 对角}，起节点 g=0、parent=−1；场景 A 起 h=240、终 g=240/h=0（g+h 恒 240）。节点 36 字节 `{+0 cellx,+4 celly,+8 key,+0x14 g,+0x18 h,+0x1c parent}`；`[pf+0x68]=字[C+0x84]&0xffff`（预算=0x2bc）。
- **航点切换帧向量（真字节执行台；`e0250i-pathev-emu.txt`，21/21）**：
  - 场景 A 直行（无墙）：起点格(134,249)→终点(150,249)，链长 **17=max(|Δx|,|Δy|)+1**，全在 y=249 行，g=0,15,…,240。
  - 场景 B 绕障（col142 rows240..259 实心墙）：链长 **23（>17）**，绕到墙顶行 **239**（min y=239），零穿墙格；A* 扩展 f7ec0=492、单格测试 f5100=3936。
  - 场景 C 穿障（同墙留缺口 (142,245)）：链长 **17**，经缺口 **(142,245)**，零穿实心墙格。
  - 墙注入＝合成字段：格值高字节置 1（`0x01ffffff`）＋在单格测试 `FUN_6f0f5100` 入口把 `[pf+0xa4]` 强置 `0xff000000`——命中真字节 `(格值&掩码)&0xff000000≠0→阻` 判定，零改指令；空可走格 `0x00ffffff`、起点格 `0x00000000` 照常放行。
- **勘正增补六 事实AI 的退化结论**：事实AI「A* 首次判预算即退→恒压终点」仅限**查询对象 B（`[mgr+0x250]`，裸构 1×1）**；真正承载搜索的是**路径器 pf=`[mgr+0x24c]`**，其 `[pf+0x1c]` 格对象为 **768×384**（`+0x3c=768/+0x40=384`、cell 基 `[+0x28]`、每格 4 字节、空 `0x00ffffff`），A* 在其上做真实多格搜索（f7ec0=32 扩展、迭代 17）。故「航点切换帧向量」本窗取得（增补六 未决1 闭合）。
- **重算周期 `FUN_6f1135e0`**：节流 `FUN_6f115060`（间隔表 `0x6f9612ec`、每槽上次 `[ecx+slot*4+0x7c]`）；移动类型项 `0x6fbc5ff8+(([C+0x88]>>16)&0xf)*0x70`。
- **落码契约 C24 起**（交写码窗）：C24 瞄点来源接口（路径层输出 A/B 航点）；C25 格编码（低 24 位覆盖链表头 `0xffffff`＝空、高字节标签 `0x01` 对象/`0x02` 搜索缓存）与单格通行判定式；C26 A* 估算式（整数 octile）与优先式（f=g+h）；C27 预算/掩码来源（`[C+0x84]` 低 16／`[C+0xb4]`）与重算节流。

## 5. Q3 放置链单位支与足迹数据

- **`FUN_6f11b410`（单位支核心，本窗转录）**：取 `mgr=0x6fbc5fb0`→`FUN_6f107740(mgr)`＝pf；环形计数 `[0x6fbc6740]`×0x2c＋`0x6fbc6850`＝延迟条目；建 0x2c 字节记录 `{[0]=ctxB,[+4]=[ctxB+0x1c][+0x68],[+8]=seed(a5),[+0xc]=a6,[+0x10]=模式>>1（float 阈值→{0,1,3}>>1）,[+0x14]=a4,[+0x18/+0x1c]=pt,[+0x20]=谓词 FUN_6f11b550,[+0x24/+0x28]=余参}`（a5==−1 时 `[+0x20]`＝实参）；尾调核 **`FUN_6f0f6940`**（环形回退足迹搜索，未转录）；`ret 0x28`。
- **谓词 `FUN_6f11b550`**：`FUN_6f10f060` 网格距离 vs 阈值 `[entry+0x8]`。
- **仍欠**：`FUN_6f0f6940` 本体（足迹搜索核）未转录；足迹数据 `[rec+0xcc]`（类型记录 `'pPathingFootprint'`＝`FUN_6f327020(type,名)→[rec+0xcc]`，名哈希查 `0x6fbe6130/0x6fbe6138`，未命中走注册表对象 `0x6fbe6114`，数据驱动）；对象库真实文件读取本窗未做（查库后须走 war3 MPQ 类型表）。
- 结论：单位支「请求记录＋谓词」已钉，**搜索核与足迹数据仍未闭合**（沿留增补六未决5）。

## 6. Q4 放置路径量化语境

- **哨兵写方＝`FUN_6f10b490`**（CPoPos 基类复位）写 `[P+0x78/0x7c]=[0x6fb66dec]=−128000.5`；非放置专属，是 CPoPos 复位通用哨兵（R40 已登记放置量化语境）。
- **0.25/格心量化**：候选点 `FUN_6f0f76b0`（每轴 `floor(p)+clamp(frac,margin0,margin1)`，两 margin 均 0.5⇒格心）；碰撞调整 `FUN_6f211780` 吸附到 64 单位格架（主字 bit0 决定 ±32/±16）。**C20 读穿兼容＝只报不改**（R40 放置路径量化与 C20 单一源读穿不冲突）。

## 7. Q5 余量项（沿留，不在本窗展开）

- 多员簇 `FUN_6f117d10/6f117f00/6f116640`：增补六 事实AJ 内层已见（簇建 `FUN_6f118500`→`FUN_6f117f00` 成员登记+散布、`FUN_6f116640` 质心），逐句欠（增补六未决3）。
- 旗 0x200000 支 `FUN_6f11c4e0`（增补六未决4）、`FUN_6f053df0`、清簇触发链本体：沿留。
- E-0261 勘正候选 24/25（A* 存在／`[C+0x74]`＝下标）：本窗 Q2 印证，**只引用不重裁**。

## 8. 产物与自检

- `evidence/parsers/probe_e0250i_pathev.py`（静态转录＋find_dwords B 段：调度表/上下文全局/CLrPath/哨兵/放置链）exit 0、自检 **8/8**、输出 sha256 `426439f89092e8f08831d94d8fc4fb995ebe9b6bd3e0bc1f8aa6e3bdd3201eec` → `evidence/summaries/e0250i-pathev-asm.txt`。
- `evidence/parsers/probe_e0250i_pathev_emu.py`（unicorn 真字节 A* 三场景：直行/绕障/穿障）exit 0、自检 **21/21**、输出 sha256 `53032ff95797972149f2034f53874f1f240bdfeab6a51637d4529185e5680312`；**双跑同值**（文件 sha256 `98a34208d03d908a4c1114b2370fada83d08e9d93f012dc0b453d2daa458020d`）→ `evidence/summaries/e0250i-pathev-emu.txt`。
- 零 REA job、零 War3.exe 启动/attach、零 `crates/` 触碰。

## 9. 验证

- `python -I scripts/window_stage.py sentinel --fix` → `SENTINEL: clean (index == HEAD tree)`。
- 索引格式专项（本窗唯一受影响的回归门，纯文档守卫读 `docs/EVIDENCE.md`）：
  `cargo test --offline --workspace --test evidence_index_format` → `running 5 tests` /
  `test result: ok. 5 passed; 0 failed`，EXIT=0。E-0250 行增补 token 追加后 5 项全绿
  （表结构续行/ID 升序唯一/标题56·状态枚举·日期/开发增补单段上限/链接在档）。
- 行尾：`git diff --stat` 只显本窗改动（e0250.md +77、EVIDENCE.md ±1、TRACKS.md +9/-5、
  ledger +64），无整档行尾翻写；`core.autocrlf=true` 归一提交（HEAD 纯 LF）。
- 本窗零 `crates/` 触碰（无 `.rs` 改动），故全量 `./war3rs.ps1 test`（=`cargo test
  --workspace` 全谱）未重跑——本窗编辑不触及任何行为码，除上述文档守卫外无回归面。
- **环境注记（工具链，非代码）**：默认 `RUSTUP_HOME=D:\c-migrated\.rustup` 之
  `settings.toml` 为空＝半装态，rustup 每次触发「recovering… downloading 6 components」
  并因网络受限卡死；已改用与本仓库 Nov 30 上次成功构建同源之
  `D:\c-migrated\rustup`（`rustc 1.100.0` / `cargo 1.100.0`，settings.toml 完好）＋
  `CARGO_HOME=D:\c-migrated\.cargo`，瞬时解析无下载，测试绿。桥本窗未触及。

## 10. 收班

- 提交：`21110aed599e`（9 档：e0250.md +77／EVIDENCE.md ±1／TRACKS.md +9/-5／
  battle-parity-ledger.md R41 +64／本记录 +95／probe_e0250i_pathev.py +236／
  probe_e0250i_pathev_emu.py +287／e0250i-pathev-asm.txt +1716／
  e0250i-pathev-emu.txt +103；共 2584+/5-）。走 `window_stage.py commit`（temp-index，
  读回核对通过）；EVIDENCE.md/TRACKS.md 经 autocrlf EOL 归一。
- 推送：`1f50fbc8..21110aed  main -> main`（origin）。
- 基线：开工快照 ebc6d457，提交基实际为 1f50fbc8（M9/menu 两提交 3cb870fa/1f50fbc8
  在本窗期间入 HEAD，均不触本窗四档——e0250.md/EVIDENCE.md/TRACKS.md/battle ledger，零交叠）。
- 盘面同步：`sentinel --fix`＝clean（index==HEAD）；dry-run `files=9` 与实提交一致。
- 下一窗入口：运动线取证班（**运行期验证〔他机〕**——真图装载态 [C+0x9c]/[P+0x90] 填充／
  FUN_6f0f6940 搜索核体级转录／足迹数据 [rec+0xcc]／多成员簇 FUN_6f117d10 族／记录旗
  0x200000 支 FUN_6f11c4e0／清簇触发链）→ 若转运行期验证须他机或用户手动配合（本机
  War3.exe 禁令与只读探针令按 AGENTS.md 当前状态）；运行期回填后再开写码窗消费
  C24..C27（路径上下文装载态静态初值／A* 四体内核／航点切换帧三向量验收／放置链单位支接口）。
