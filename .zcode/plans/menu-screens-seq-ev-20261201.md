# M11 窗任务记录：菜单与胶合线纯取证收口（Q1–Q5）

- 窗口身份：M11 窗（2026-12-01），纯取证零行为码，菜单与胶合线（承接 M9 E-0306 屏 2 落码、M10 E-0307 面板族修复终包 `99ade40a`）。
- 纪律与红线：零 `crates/` 行为码、零 REA job（桥冷不启）、零 War3.exe 启动／attach、零视觉判读、不重打预览包；新脚本入 `evidence/parsers/`、摘要入 `evidence/summaries/`，双跑同哈希且自检全过；他档原文不删，勘误以裁定/勘正注记追加；共享文档从最新 HEAD 构造增量 blob，改了索引行后跑 `cargo test --workspace --test evidence_index_format` 须绿。
- 开工三核对（2026-12-01）：
  - `git fetch` 后 `HEAD == origin/main == 38e59e60118321c4fdc553c1075fb1d214ba9011`，工作树干净。
  - 目标二进制哈希实测吻合：
    - `Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`
    - `War3.exe` sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`
    - `Storm.dll` sha256 `f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb`
  - 台账末节确认：`menu-parity-ledger.md` 末节＝第 78 轮（M10，2026-12-01），`e0306.md` 末节＝M9 消费注记，`e0307.md` 末节＝M10 消费注记；无未同步增补。
  - `uc_emu32.py --selftest`：10/10 PASS。
- 工作期间主线推进：他窗提交 `a40cd9fd`/`b71600ed`/`021f72cd`（对局 E-0308）/`d8274df2`（世界渲染 W13）落 main，与本窗零撞面；共享文档（`docs/EVIDENCE.md`／`docs/TRACKS.md`）提交内容均从提交时刻的最新 HEAD 重建、只含本窗增量。

## 目标与问题面

1. **Q1（E-0306 候选基数规则、多命中选序体与队列 1→0 终态，闭 M9 未决①②③）**：逐指令转录 `FUN_6f182ce0`／`FUN_6f1828e0`，双真本体执行台打印完整候选列表；转录 `FUN_6f1a2f40`；真字节实测非循环队头播完、队列深 `1→0` 后的序列字终态。
2. **Q2（接续回调预挂与全非联机核心屏进/退场站归并）**：核实 `[glue+0x184]` 全部写站与 `FUN_6f29e8f0` 归属；把全 90 核站按宿主函数归并为「屏×触发事件×层号×(ids, flag, 接续回调)」完整状态机表，查清离开屏 2 的退场请求。
3. **Q3（屏 7 `CampaignMenu` 两贴图缺失成因，TR-GLUE 待取证⑥）**：核查 `EscMenuEditBoxBackground.blp`／`EscMenuEditBoxBorder.blp` 在四档 MPQ 覆盖序、FDF 与 `war3skins.txt` 中的成因。
4. **Q4（E-0307 未决③ 核定）**：复核 `menu_panel_geom_e0307.rs` 中 `G[09]/G[10]` tail 域（x 负）与 WARP 像素面矛盾的根因。
5. **Q5（Title 屏 0 专属装配静态定位）**：`CTitle` 槽 27／槽 11 渲染路径与徽标/`press any key` 文字帧来路。

## 证据 ID、资源与 REA 依赖

- 证据 ID：E-0306（增补二）、E-0307（未决③核定注记）。
- 资源：`testdata/WarcraftIIIFrozenThrone/{Game.dll,Storm.dll,War3.exe,War3Patch.mpq,War3xLocal.mpq,War3x.mpq,war3.mpq}`；语料 `UI\Glues\SpriteLayers\Expansion\{TopLeft,TopRight}Panel-Expansion.mdx`、`UI\Glues\MainMenu\MainMenu3d\MainMenu3d.mdx`、`UI\FrameDef\Glue\CampaignMenu.fdf`、`UI\war3skins.txt`、`UI\Widgets\EscMenu\Human\editbox-{background,border}.blp`。
- REA 依赖：零 REA job（桥冷未动）。方法＝零桥 capstone 5.0.7 逐指令 pins＋`uc_emu32.py` Game.dll/Storm.dll 双真本体 unicorn 执行台（沿 `probe_e0306b_layer_wordtable_emu.py` 先例）＋`probe_e0042_uidref.Mpq` 四档 MPQ 直读。

## 进行中发现与结论

### Q1 定谳（闭 M9 未决①②③；勘定 E-0306 事实⑭ 相抵）

- **候选匹配规则（事实⑲）**：`FUN_6f1828e0` 对每条序列按请求词置优先位图 `mask |= 1 << (n-1-j)`（请求首词权重最高）并计未命中非修饰词数 `extra`；`FUN_6f182ce0` 取 **`(mask, -extra)` 字典序最大**者，再过「主词 `req[0]` 必中门」「`flag&4` 精确门」「`FUN_6f1818b0` 同非高位词表过滤」。**纯子集读法与「请求⊆自身＋最小基数」读法均被证伪**：语料 `{2,4}` 单命中 `[1]`（Stand Alternate，证伪事实⑭「双命中」）；真实站 `0x6f2af3e1` 请求 `[24,2,4]` 回退命中 `[8]`（RealmSelection Stand）。10 条合成辨别向量与独立参考模型 10/10 一致。
- **选序体（事实⑳）**：`CAnimData` 构造 `FUN_6f7852b0@0x6f785330–367` 原地把 `rarity` 换算为 `weight = 1.0f / (float)pow(2.0, rarity)`（`rarity=0 → 1.0f`）；`FUN_6f1a2f40` 用全局 RNG `0x6fbe4044`（CRT `0x6f005600` 种子 `0x53705269 "SpRi"` → `[0x53705269, 0x387c2070]`）抽 `r∈[0,sum)`，首遇 `weight > r` 命中。48 次抽取与独立位精确模型 48/48 一致；`MainMenu3d.mdx` 请求 `{2}` 返回双候选 `[0,1]`。
- **队列终态（事实㉑）**：`FUN_6f183970` 非循环 `depth<=1` 播完时**不弹空队列**，改置队头 `0x1000000` 滞留标、`sw` 保持、槽 8 零调用、钳尾保持；下一次 `flag&3` 入队见标自动弹旧切新。循环对照：`flag=1` 被弹、`flag&2` 放行。请求返回值恒取首候选时长。

### Q2 定谳（勘误 E-0306 事实⑯⑱；闭未决⑤ 非联机面）

- **`[glue+0x184]` 写方勘误（事实㉒）**：`FUN_6f29e8f0@0x6f29e962/971` 写的是 **`[0x6fbe535c]`（`DialogWar3` 弹窗单例）**，非 `CGlueMgr`（M8 探针 `(modrm & 0xC7) == 0x80` 只匹配了 `[eax+0x184]` 一形，既误认又漏扫）。全胶合域 42 站→33 宿主＋4 处直引中，写 `CGlueMgr+0x184`（当前活动屏对象）仅三体：`ctor`（`FUN_6f2a78c0`）／`SetScreen`（`FUN_6f2e6520`）／清屏（`FUN_6f2ee6b0`）。接续门语义＝「当前屏对象与屏号均未切走」。
- **层号勘正**：`FUN_6f2e9660` 层 `0=Background / 1=TopLeft / 2=TopRight / 4=TopLeft+TopRight`（事实⑱ 错位 1 位）；`FUN_6f2e9790` 层 4＝全三层 `0..2`。
- **全非联机 8 屏状态机（事实㉓）**：归并全部 90 核站（55 宿主）＋2 `FUN_6f2e9640` 站＋6 `FUN_6f2e9790` 站；8 屏 RTTI＋slot3/21/30 逐槽核验；33 条唯一请求在两角层上真字节单命中且两层同号同长；**离开屏 2 实锤**：`FUN_6f2af170` 对层 2 TopRight 发 `{6,1}`（MainMenu Death，`cont=this, tag=0x19`），已端到端真字节对拍（E7）。

### Q3 定谳（事实㉔，闭 TR-GLUE 待取证⑥）

- 归因＝**产品侧未消费 `DecorateFileNames` 皮肤键解析**（非原版缺失/拼写错）。`CampaignMenu.fdf`（`war3.mpq`）L353–365 声明 `DecorateFileNames,`＋两皮肤键；`CGlueMgr::ctor`（`0x6f2a78f9/7951`）经唯一写站 `FUN_6f090bc0` 装 `[0x6fbb9ca8] = FUN_6f2b7040`；生效档 `War3Patch.mpq UI\war3skins.txt [Default]` L617–618 映至 `war3.mpq` 的 `editbox-background.blp`（12,102 B）与 `editbox-border.blp`（6,650 B）；字面 `.blp` 四档均缺席。

### Q4 核定（闭 E-0307 未决③）

- `G[05]/G[06]/G[09]/G[10]` `MTGC` 全为 1（全单骨组，否决多骨平均假说）；四个齿轮根骨 `t=3667` 旋转 ±135°，真字节 `FUN_6f1aac70` 对拍误差 `1.37e-08`；三式消融证实唯一根因＝旧 `Skeleton::evaluate` 缺 `T(P)·R·T(−P)` 枢轴补偿（full==seq5，排除键范围差），补上即全部落回 WARP 离屏像素区。

### Q5 定位（事实㉕，闭 TR-GLUE 待取证① 并勘正历史描述）

- `CTitle`（屏 0，工厂 `0x6f2a4630`→`0x6f2a8ca0`）全 60 槽仅覆写 `[1,3,27]`（槽 27＝观察者注销、槽 11 继承 `CFrame::slot11`、槽 12/30 空 `ret`）；唯一子帧＝居中 `0.5×0.5` 的 `CTextFrame`（硬编码 `'Warcraft III'`），**无徽标、无 `press any key`**；`'LOADING_PRESS_A_KEY'` 唯一引用属 `CLoading`（槽 55→`FUN_6f2e72b0`）；20 处 `SetScreen` 站无常参 `0`。

### 方法教训（本窗实录）

- **探针自检首跑 58/61 → 修正 5 处手抄 pins → 74/74**：三处是自检形式（函数入口判等用了立即数字节地址而非指令起点、宿主计数把 `None` 算进去、`FUN_6f1aac70` 是 12 浮点 3×4 行主序栈参体而非 ECX/EDX 4×4）；两处是手抄指令地址差一条指令——改为让脚本从 Game.dll 线性解码打印区间后照抄，不再手估偏移。
- **文档地址机械自检有效**：提交前把 `e0306.md` 增补二／`e0307.md` 注记／台账第 79 节里全部 `0x6f…` 地址对探针源码＋摘要核对，抓出 11 个只在会话反汇编里核过、未进 pins 的地址，补钉后终稿 `56/56` 全覆盖。
- **旧扫描式的假阴性/假阳性**：M8 的 `(modrm & 0xC7) == 0x80` 只覆盖 disp32 的 `[eax+r]` 形；对同偏移异对象的字段（`DialogWar3+0x184` vs `CGlueMgr+0x184`）必须按「取单例 getter 的调用宿主」归类而不是按偏移字节扫。

## 未决项（分类）

- **可落码分支（零证据洞，全部有真字节向量）**：`seqreq` 完整匹配核（有序位图＋`exact`＋同词表过滤）、`2^(-rarity)` 权重与 RNG 选序体（消除 `SeqMatch::Ambiguous`）、`0x1000000` 滞留标与入队衔接、全非联机 8 屏角层进/退场/子面板编排＋接续门、屏 7 `DecorateFileNames` 皮肤键解析。
- **仍阻塞/后置分支**：联机 Battle.net/LAN 屏（P3 后置，核站已在 M8 摘要铺底）；`CEventTimer` 与现行 `evtrt` 同步泵的对接（值源已可由本契约的真实媒体秒时长供给，对接设计归写码窗）。
- **沿留登记（未改）**：`crates/war3/tests/menu_panel_geom_e0307.rs` 仍用旧 `Skeleton::evaluate`（仅语料锁读数偏差，非行为缺陷；按红线未动，迁移建议见 `e0307.md` 核定注记）。

## 实现范围

- 零 `crates/` 行为码。
- 新增：`evidence/parsers/probe_e0306c_screens_seq_emu.py`（sha256 `1c1daa1ef89e0c977bdaeea7f8348a0c57ee430ef4b935b86cb427efc9a94f9b`）、`evidence/parsers/probe_e0306c_sections.py`（sha256 `4920e9b4cd696a30d5bfe7a4939c243a25bbc2e4e85791b4399fcd55cafad0c0`）、`evidence/summaries/e0306c-screens-seq-emu.txt`（sha256 `24f6a790c965f9f5854740c27f4b4fa343d76629a2a8c8dd5a8f904472f29d69`，125 行）。
- 文档回写：`docs/evidence/e0306.md`（增补二：事实⑲–㉕＋勘误汇总＋定稿消费契约）、`docs/evidence/e0307.md`（未决③核定注记）、`docs/EVIDENCE.md`（E-0306/E-0307 增补列）、`docs/TRACKS.md`（TR-GLUE 总览/待取证/前沿、TR-RENDER 待取证⑧/前沿①、台账末节索引菜单行）、`.zcode/plans/menu-parity-ledger.md`（第 79 轮）、本记录。

## 验证结果

- 探针：`python -I evidence/parsers/probe_e0306c_screens_seq_emu.py --selftest` **EXIT=0，断言 74/74**；`--write evidence/summaries/e0306c-screens-seq-emu.txt` 双跑 sha256 同为 `24f6a790…f29d69`（**REPRO match**）。
- `cargo test --workspace --test evidence_index_format`：**EXIT=0，5 passed / 0 failed**（日志 `.local/menu-m11-20261201/ev_fmt.log`）。
- 零行为代码不跑全量：本窗零 `crates/` 触碰，**聚焦口径，全量未跑**。
- 文档地址自检：`e0306.md` 增补二 56 个地址／`e0307.md` 注记／台账第 79 节 6 个地址，全部在探针源码或摘要中有 pins（`missing=[]`）。
- 一次性草稿脚本留在 `.local/menu-m11-20261201/`（不入库）。

## 提交与推送

- 主提交 `b91fabac`（9 文件：`docs/evidence/e0306.md`、`docs/evidence/e0307.md`、`docs/EVIDENCE.md`、`docs/TRACKS.md`、`.zcode/plans/menu-parity-ledger.md`、本任务记录、两探针、一摘要）；经 `python -I scripts/window_stage.py commit`（临时 index＋CAS）入库，`sentinel --fix` 报 clean；`e0306.md`／菜单台账为 CRLF 检出形，由行尾守卫按入库形归一为 LF（HEAD blob 全 LF，回读 `git ls-files --eol` 一致）。
- 提交内容核对：各共享文档 diff 只含本窗增量——`docs/EVIDENCE.md` 仅 E-0306/E-0307 两行、`docs/TRACKS.md` 仅 6 行（TR-GLUE 总览/待取证/前沿、TR-RENDER 待取证⑧/前沿①、菜单台账行）、三个证据/台账档零删除纯追加；提交前 `docs/EVIDENCE.md` 工作树曾含他窗在途改动（E-0300 行回退 `w44⑫` 残留），本窗从 `HEAD` 重建该文件后入库，该回退未被卷入（提交后 `git show HEAD:docs/EVIDENCE.md | grep -c w44⑫`＝1）。
- 入库摘要哈希回读：`git show HEAD:evidence/summaries/e0306c-screens-seq-emu.txt | sha256sum`＝`24f6a790…f29d69`（与双跑值逐位同）。
- 推送：`git push origin main` → `d8274df2..b91fabac  main -> main`；推送后 `HEAD == origin/main == b91fabacdc302d061f319a5ef428201f98524275`，`git status --porcelain` 为空。

## 下一入口

- 写码窗「全非联机屏角层序列编排＋`seqreq` 完整匹配/选序/滞留标＋屏 7 `DecorateFileNames` 皮肤键解析」——权威契约＝`docs/evidence/e0306.md` 增补二「全非联机屏角层序列编排消费契约（定稿）」，全部向量就绪、零证据阻塞。
- 用户目测第 78 轮终包（`99ade40a…`）回执仍待。
