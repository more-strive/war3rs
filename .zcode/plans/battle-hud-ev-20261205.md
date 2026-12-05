# HUD-EV 任务记录（2026-12-05）

- **窗口身份**：HUD-EV 纯取证窗（对局线 TR-BATTLE，对局 HUD 深层取证班；零 `crates/` 行为码、零 REA job、零 `War3.exe` 启动/attach；零桥 capstone＋`uc_emu32`）。任务书＝`.zcode/plans/parallel-development-prompts-20261205b.md`「第十一批」〈HUD-EV〉。
- **开工基线**：
  - 开工 `HEAD` = `d09058b6`（领先 origin/main `4b94aef2` 4 笔未推送，派工档快照一致）；工作树未跟踪件＝两份派工档＋UANIM-W 任务记录（他窗，未碰）。
  - `git log -3 --oneline` 开工已跑；AGENTS.md 用户令段已重读（「多窗口开发不要全量跑」2026-12-05 令在库 `07ec75a9`，本窗零 `crates/` 触碰、只跑 `evidence_index_format`）。
  - 目标二进制实测 sha256：`testdata/WarcraftIIIFrozenThrone/Game.dll` = `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（吻合）。
  - `python -I evidence/parsers/uc_emu32.py testdata/WarcraftIIIFrozenThrone/Game.dll --selftest`：`-- 自检 10/10 PASS`。
  - 本机替代句已照办：`war3rs-window-common-prompt` 记忆文件本机不存在，公共纪律以 AGENTS.md／docs/COLLABORATION.md／evidence/README.md／docs/EVIDENCE.md「登记格式」为准；本机记忆四份已读（parallel-window-coordination-gotchas／shared-doc-blob-eol-window-stage-trap／python-heredoc-edit-gotchas／reread-agents-orders-land-mid-session）。
  - 工场：`.local/hud-ev-20261205/`（探索辅助件、子代理转储、blob 构造脚本，不入库）。
- **收班基线**：提交父 `3d2a5939`（2026-12-05 19:51，BOOLEXPR-2 收班对账）。开工后他窗落库五笔（UANIM-W `ca20d90d`、补充令对账 `eb79d3ca`、BOOLEXPR-2 `daf5db8b`／`8fc54a9c`／`3d2a5939`、DOCS-W `9eb3d13c`），与本窗文件面零交集；收班前 `git log -4` 与 AGENTS.md 令段已重跑重读（无新令）。在途他窗件（未碰）：`.zcode/plans/battle-boolexpr2-consume-20261205.md` 已入库；`evidence/parsers/probe_e0334_menu_text_fonts_emu.py`＋`evidence/summaries/e0334-menu-text-fonts-emu.txt`（文本窗取 E-0334，未提交）；两份派工档。

## 目标

对用户进入对局后直接看到的 HUD 面铺一层零桥取证，四问各交「可落码分支／仍阻塞分支」＋落码契约＋验收向量：

- **Q1** 资源值从容器格到 HUD 文本帧的写方全集与格式化、累加动画（若有）、与四态背板的联动——含 E-0209 消费注记八沿留①（setter 体 `6f38d250`／`6f38d400`、`FUN_6f039860` 上界、`DAT_6fbe{6574,6578}` 累加域）。
- **Q2** 小地图绘制体（地形／单位点／视野遮罩／相机框）调用序、世界↔小地图像素换算、点击与拖拽换算。
- **Q3** 肖像的模型／图标取图链与选中变化刷新；单位信息帧取图与刷新。
- **Q4** 血条发射体（quad 尺寸／颜色分段／显隐门／缩放）——E-0264 未决①——及其与 E-0314 已落「生命值／法力／血条」族 native 的呈现侧衔接。

## 证据 ID 与增补位置

- **新登 E-0333**：详情档 `docs/evidence/e0333.md`（建档前核 `git show HEAD:docs/EVIDENCE.md` 索引末行＝E-0332、`docs/evidence/` 无同号未跟踪件）＋EVIDENCE 索引行（头条数 330→331）＋TRACKS TR-BATTLE 挂号一句＋对局台账 R102。
- **收窄追加到原条目详情档文末**（HEAD blob＋仅本窗增量）：`docs/evidence/e0209.md`（沿留①②⑤）、`docs/evidence/e0255.md`（四态「位→面帧映射未证」收口＋勘误候选五条）、`docs/evidence/e0264.md`（未决①收窄；E-0332 勘误候选句未动）。
- **勘误候选 K1–K5** 只登 E-0333 表与对应档追加段，他档原文不改，归归属窗裁决：K1 E-0196／E-0213「`FUN_6f1c3360` 单调转发」；K2 E-0209 沿留①⑤；K3 E-0255 四处（盖几何位型值／`FUN_6f3b4720` 第三实参／读数站门非「结果码」／cover +0x124 非文本帧）；K4 E-0259「小地图尺寸域」语义（dword 下标读法与 ctor 对拍一致，仅标签不对）；K5 本窗子代理四条负结论被主窗复核推翻。

## 已有查库引用（不重取）

E-0209（资源条帧族、setter 实参、沿留①–⑤）、E-0255（四态写方、vt+0xf0、资源→HUD 文本链读数站）、E-0264（血条偏好域、CUnit vt、+0x1d8 直读站清单）、E-0314（GetWidgetLife／SetWidgetLife 与钳制式）、E-0250（`DAT_6fbb81d4` 运行期单元）、E-0254、E-0229（四键哈希表）、E-0279（`FUN_6f339390`）、E-0297、E-0259（小地图 ctor 雾色域）、E-0328（`FUN_6f393280` 引用）、E-0127（偏好写站域）、E-0213（`FUN_6f1c3330` 槽记录访问器）、E-0240、E-0262。

## 资源 / REA 依赖

- REA job：0（共享桥未触、未切目标）。War3.exe：零启动、零 attach。`crates/`：零触碰。
- 二进制输入：`testdata/WarcraftIIIFrozenThrone/Game.dll`（sha256 见上）。
- 语料（按名提取，复用 `probe_e0130_mpq_effective.Arch`）：三 MPQ 的 `UI\MiscData.txt`、两图 `war3mapMisc.txt`、War3Patch `Scripts\Common.j`。

## 取证件（六探针→六摘要；`--write` 双跑同 sha256、`--check` 逐字节一致）

| 探针 | 断言 | 摘要 sha256 |
|---|---|---|
| `evidence/parsers/probe_e0333_hudres_emu.py` | 68/68 | `e0333-hudres-emu.txt` `a21d8f34…3a63f09` |
| `evidence/parsers/probe_e0333_hudres_static.py` | 78/78 | `e0333-hudres-static.txt` `164bae17…74a6ad` |
| `evidence/parsers/probe_e0333_minimap_emu.py` | 12/12 | `e0333-minimap-emu.txt` `9a4b265c…9a773c8` |
| `evidence/parsers/probe_e0333_minimap_static.py` | 21/21 | `e0333-minimap-static.txt` `1d4c4e7c…0fbb94` |
| `evidence/parsers/probe_e0333_portrait_emu.py` | 13/13 | `e0333-portrait-emu.txt` `e30b851e…9ead2` |
| `evidence/parsers/probe_e0333_portrait_static.py` | 34/34 | `e0333-portrait-static.txt` `edd3a544…eead0` |

小地图执行台探针在登记阶段由 10/10 增至 12/12（补 §10 ctor 渐变表、§11 两处容器长度写——E-0259 那条按红线先对拍再入档），摘要随之重写（原 `676b472e…` 作废）。

## 四问结论（详见 E-0333；此处只列分支）

- **Q1 可落码（H1–H9）**：格读取与 `/10`、食物上限、维护阈值表／档位／文案、四读数站格式与颜色、OBSERVER 门、发射→绑定→分发→刷新表、首 tick 布防、联盟槽 setter／钳制／复位、四态位→面板帧映射 `FUN_6f0bf4f0`、文本帧状态色。**无累加动画**（两通道负结论：四文本帧写方全集＝四读数站，tick 不逐帧驱动）。**阻塞**：tooltip 构建体、广播体另两宿主、行选择子上游、四把本地化键名（探针以替身标签占位）、E-0209 沿留③④。
- **Q2 可落码（H10–H15）**：矩阵乘／向量变换／点累加三叶、M(+0x750) 世界→像素＋钳制、M(+0x72c) (u,v)→世界、视口四角、alpha 脉冲、拖拽事件块、ctor 渐变表。**阻塞**：基矩阵构建与合成段、u／v 产生方、地形图／单位点／视野遮罩绘制管线、点击选取内部——调用序仅静态读数（线索级）。
- **Q3 可落码（H16–H21）**：肖像 SetUnit 门序／去抖／显隐极性、软浮点三原语（「安全除」非 IEEE，≤5 ulp）、生命比例、HP 文本色段、Detail 索引／切换、外观定义查表。**阻塞**：模型装载内部链、变体查询、相机通道回调、肖像文本刷新门与条几何、图标 Update 体、选择变化→脏标志调度链（后二者仅子代理静态测绘，未复核）。
- **Q4**：可落码仅生命比例对 0.6 阈值的比较式与肖像 HP／MP 条显隐门。**世界血条发射体仍未定位**（E-0264 未决①维持）；新线索＝healthbars 两读站下游与每帧单位回调 `FUN_6f6512b0` 链（字节钉＋静态读数，未对拍）。

## 过程要点（如实记档）

- 子代理四条负结论被主窗复核推翻并改写（E-0333 K5）：「CGameUI+0x1d8 全镜像零读者」（指针污点扫描命中 3 站）、「`FUN_6f6512b0` 静态不可达」（`push` 回调指针形引用）、「`FUN_6f382140` 与 E-0259 不符」（Ghidra dword 下标读法）、「PingMinimap 无 .text 引用」（原生注册序列引用 1 处）。
- 本窗自纠（执行台与字节面）见 E-0333「坑实录」；详情档初稿回读自纠四处（地址笔误、两处摘要外的数字、一处超出摘要的措辞）。
- 他窗观察（未处理，留账目窗）：`docs/TRACKS.md`「台账末节索引」对局行仍停在 R99，R100–R102 未回填。

## 未决项

E-0333「未决（移交清单）」八条：①世界血条发射体入口清单；②`[0x6fb593f4]` 运行期写方；③healthbars 二级间接 8 站；④小地图基矩阵／绘制管线／事件 u·v 产生方；⑤肖像装载链与调度链；⑥Q1 tooltip 构建体与本地化键名；⑦运行期取值配方（只写不执行）；⑧建模边界。

## 实现范围

零行为码。产出＝`docs/evidence/e0333.md`＋EVIDENCE 索引行＋`e0209`／`e0255`／`e0264` 文末追加＋TRACKS TR-BATTLE 一句＋对局台账 R102＋六探针（`evidence/parsers/`）＋六摘要（`evidence/summaries/`）＋本记录。

## 验证结果

- 六探针合计 **226/226**；六摘要 `--write` 双跑同 sha256、`--check` 一致（哈希见上表与 E-0333 取证件表）。
- 定向套件 `cargo test -p war3 --test evidence_index_format`（登记行落盘后实跑）：

  ```
  running 5 tests
  test 表结构_连续无空行且行数与索引头计数一致 ... ok
  test 列内容_标题56状态枚举日期规范 ... ok
  test 行序_id升序且唯一 ... ok
  test 列内容_开发增补单段上限 ... ok
  test 链接_格式与详情档在档 ... ok

  test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
  EXIT=0
  ```

- **全量未跑（多窗口令）**：`./war3rs.ps1 test`／`build`、`cargo test --workspace` 均未跑——本窗零 `crates/` 触碰。
- 零 REA job、零 War3.exe 启动／attach、零 `crates/` 行为码。
