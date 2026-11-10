# 原版证据登记与会话依赖

## 基准身份（2026-11-10 本地计算）

安装目录：`testdata/WarcraftIIIFrozenThrone/`。版本/语言和资源覆盖尚待本轮完整核验，不据目录名认定。

| 文件 | SHA-256 |
|---|---|
| War3.exe | 487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2 |
| Game.dll | e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a |

## 可用来源与状态

REA 共享入口：`D:/tools/rea-snapshots/rea-job.mjs`（本机活队列），说明见 `evidence/tools/README.md`。**原始输出、job 定义、解析脚本、摘要与血缘档统一入库 `evidence/`（git 版本管理），跨机跨窗使用同一份**；活队列里的新产出在登记时复制进仓库。

原始资源：上述安装目录的 MPQ 及散文件、地图等。UI 定义、字体、字符串、贴图、模型、音频和配置均须登记实际来源及覆盖关系。目前没有登记为本轮已闭合的 UI/操作证据。解析实现和测试须从原始格式及 REA 证据建立。

## 登记格式

每个新条目使用唯一 ID，记录日期、分析目标 SHA-256、REA job/原始输出路径及哈希、地址/调用链/字段、资源文件哈希与归档内路径、解析工具版本和结果路径、原始值/转换规则、结论适用范围、相互印证、未决项与依赖 ID。大输出一律入 `evidence/`（制度见 `evidence/README.md`），条目引用仓库相对路径；不要提交原版二进制和游戏资产。

状态只能为待取证、部分证据、契约闭合、实现待验、已验证。不能用推断补齐缺失信息。

## 证据登记

### E-0001 War3.exe 身份与静态加载面（部分证据，2026-11-10）

- 目标：`War3.exe` sha256 `487622df…2c7ee5e0f2`（动前复核一致）。
- REA：`evidence/raw/out-20261110015409-job-tii1.json`（sha256 `d4b85933499f3092…`；inspect_pe_imports + inspect_pe_resources，覆盖 complete）。
- 解析：`evidence/parsers/parse_war3_pe.py` v1 → `evidence/summaries/e0001-war3pe-summary.txt`。
- 事实：i386 32 位 PE；imphash `1f833804337eed04694e1525184a48b2`；导入 14 DLL / 497 函数（Storm.dll 51 序号、mss32.dll 110、MSVCR120 55、KERNEL32 111 含 LoadLibraryA/GetProcAddress/FreeLibrary/CreateProcessA）。**Game.dll 不在静态导入表**。版本资源（文件偏移 485512/1020B/sha256 `0f907d7e…`）：ProductName=Warcraft III，ProductVersion=**1.27.0.52240 (f7ba2a3)**，FileVersion="1, 27, 0, 52240"，语言 1033 en-US，OriginalFilename=Warcraft III.exe。
- 同目录互异二进制：Warcraft III.exe `a620fa5b…`、Frozen Throne.exe `56798cfd…`、World Editor.exe `42bb9c62…`、WorldEdit.exe `811130e6…`；第三方存在 dz_w3_plugin.dll `c790ab9c…`/version.dll/ijl15.dll，**version.dll 不在 War3.exe 静态导入面**。
- 适用范围：仅静态 PE 面，不含运行时行为。
- 未决：LoadLibraryA 调用点与 Game.dll 动态加载序（本机无 GNU objdump，War3.exe 反汇编未做）；dz_w3_plugin/version.dll 是否被运行时加载；其余四个 exe 的角色与版本资源。

### E-0002 主菜单子系统与页面类清单（部分证据，2026-11-10）

- 目标：`Game.dll` sha256 `e04d1716…7b09d0c3a`（热桥探针前复核一致）。
- REA：`evidence/raw/out-20261110020555-p0-strings-m33s.json`（`0d2a7f80…`）、`out-20261110020759-p0-glue-8l20.json`（`d6dc5b18…`）、`out-20261110020848-p0-decompile-0v8q.json`（`7d70de64…`）；job 定义在 `evidence/jobs/job-p0-{strings,glue,decompile}.json`。
- 解析：`evidence/parsers/parse_rea_strings.py` v1 → `evidence/summaries/e0002-{strings-summary,rtti-all-classes,glue-strings,mainmenu-funcs}.txt`。
- 事实：RTTI 全量 5374 类型；Glue/Menu/Screen/Dialog 命中 **116 类**（屏幕：CMainMenu/CSinglePlayerMenu/CCampaignMenu/CCustomCampaignMenu/COptionsMenu/CEscMenu(+3 Panel)/CGameOverMenu/CTeamColorMenu/CLoadSavedGameScreen/CViewReplayScreen/CScoreScreen；Battle.net 对话框族 7+；CNetGlue{GameSetup,TeamGameSetup}+事件族；CGlueMgr 与 CGlue*War3 控件族；对话框族 CDialog/CScriptDialog(War3)/CQuest/CChat/CLog/CSuspend/CUnresponsive/CQuickReplay/CGameSaveSplash/CAlliance/COptionsConfirm/CGameResult；CMainMenu::CANCEL_EVENT 枚举）。PDB 路径证实 glue 子系统（`…warcraft3-repository\war3\source\glue\{CMainMenu,CGlueMgr,CScoreScreen}.cpp`，BuildServer 构建）。CMainMenu.cpp 断言锚点 0x6f985270 被 ≥10 处引用（0x6f2a801b/0x6f2b24b0/0x6f2ceefb/0x6f2f1258…），已反编译 FUN_6f2a3060/FUN_6f2b2480/FUN_6f2cee20/FUN_6f2f1190。UI 资源名证据：GlueScreenLoop/GlueScreenBnetLoop/GlueScreenClick、`UI\Widgets\Glues\GlueScreen-Checkbox-*.blp`、`UI\Glues\ScoreScreen\*`。
- 适用范围：类清单与源文件级归属；无方法级语义标注。
- 未决：CGlueMgr 屏幕状态机调用链与屏幕枚举值；每页 FrameDef/FDF 布局、命中、焦点（依赖资源解析取证）；FUN_6f2ce350 的 relaunch 分支触发条件。

### E-0003 资源归档装载序（部分证据，2026-11-10）

- 目标：同 E-0002（Game.dll）+ 安装目录文件系统。
- REA/解析：同 E-0002 前两个 out + `evidence/summaries/e0003-mpq-loader-pseudo.txt`。
- 事实：归档名四元组字符串表 0x6f950ae8 起（War3.mpq/War3X.mpq/War3XLocal.mpq/War3Patch.mpq；两张引用表 0x6fb59000/0x6fb592d0）。**FUN_6f020e20=引导装载器**：`Ordinal_423("Warcraft III","Allow Local Files")` 注册表开关→成立则 `Ordinal_270(本地目录)`；表循环 `Ordinal_266(名, i, 2, &DAT_6fbb7fe0+i)`（i=0..1）与第二循环 `Ordinal_266(表2[i], i+2, 2,…)`；随后 `Ordinal_266("War3Patch.mpq", 8, 6, &DAT_6fbb7ff0)`；"(teen)" 偏好（Ordinal_267）成立则 Ordinal_253+逆序 `Ordinal_293(0,h,i+0x11,6,…)`。FUN_6f029960：另一表 `Ordinal_289(0,名,2,…)` 轮询+FixedString/CDataSt 版本比对（写 0x6fbb80e0）→版本门控。FUN_6f2ce350：DAT_6fb592f0∈{0,1}→"Warcraft III.exe"/"Frozen Throne.exe" relaunch 面；War3{,Patch}{,_med,_low}.mpq 六名传入 FUN_6f794870，返回 5/0x26/0x27 错误分支（FUN_6f090b00(0x200)）。安装目录实存 war3.mpq/War3x.mpq/War3xLocal.mpq/War3Patch.mpq（无 med/low 档）。
- 推断边界：**只登记调用序与实参，不断言优先级数值的覆盖语义**（Storm 序号函数语义未证）。
- 未决：Storm.dll 序号→语义映射（266/267/270/289/293/423/503…）需 Storm.dll 专项取证；"(teen)" 分支语义；DAT_6fbb7fe0 数组含义；本地目录覆盖规则。

### E-0004 CGlueMgr 屏幕管理器结构（部分证据，2026-11-10）

- 目标：同 E-0002（Game.dll `e04d1716…`）。
- REA：`evidence/raw/out-20261110023206-p0-gluemgr-hsfm.json`（`a6da35d6…`）、`out-20261110023313-p0-gluemgr2-z6lr.json`（`baf44d32…`）、`out-20261110023420-p0-gluemgr3-5fl4.json`（`4fcea290…`）、`out-20261110023542-p0-gluemgr4-txbb.json`（`bba6fe53…`）；job 在 `evidence/jobs/job-p0-gluemgr{,2,3,4}.json`。
- 解析：摘要 `evidence/summaries/e0004-{gluemgr-funcs,gluemgr-ctor,gluemgr-methods,gluemgr-vtable}.txt`。
- 事实：**FUN_6f2c0920=CGlueMgr 单例访问器**（懒初始化全局 `DAT_6fbe5384`；副全局 `DAT_6fbe559c`）；FUN_6f2a78c0=**构造函数**（Ghidra 已标注 `CGlueMgr::vftable`；初值 `this[0x60]=0x11`、`this[0x68]=0x11`；构造尾调用 FUN_6f1454a0（音频 3D 听位更新）/FUN_6f33d2e0（hash 注册）/FUN_6f2dea40（状态复位）/FUN_6f2a1f40（0x4e 屏装配）/FUN_6f2e50d0 五子系统面）；FUN_6f2c2d10=**glue sprite 层初始化**（三层命名 `"GlueSpriteLayer{Background,TopLeft,TopRight}_V%d"`，V%d=DAT_6fb592f0 ROC/TFT 标志，存 this+0x190/0x194/0x198，断言行 0x2ac/0x2d8/0x2e5）；FUN_6f2b2d60=关停（断言 0x241）；FUN_6f2e7a00=屏幕/模型入场包装（懒建 `this[0x1a8]`，实为 **CModelCinematic**——FUN_6f2a81b0 构造函数，`CModelCinematic::vftable` 已标注；边距常量 0x3df33333/0xbdf33333≈±0.1176）。屏幕切换字符串面（SetScreen/PushScreen 等模式）**零命中**——状态机为数值枚举驱动。主 vtable 六槽=0x6fa70298/0x6fa6eaa0/0x6fa6e7d4/0x6fa6b024/0x6fa6afb8/0x6fa6eae4。
- 适用范围：结构面；屏幕枚举值与切换调用链未闭合。
- 未决：vtable 六槽反编译失败（Ghidra 疑无函数定义，需 procedure_address 预解析后重试）；`this[0x60]=0x11` 语义（17 个屏幕？）；五构造尾函数与 116 屏幕类的对应关系；屏幕枚举→类的映射表位置。

### E-0004b CGlueMgr 真 vtable 与覆写面（部分证据，2026-11-10 第二轮）

- REA：`evidence/raw/out-20261110024036-p0-vtable5-4dph.json`（构造函数汇编）、`out-20261110024135-p0-vtable6-uqa3.json`（真表槽位）、`out-20261110024248-p0-vtable7-tcqn.json`（覆写反编译）、`out-20261110024421-p0-screenenum-59y9.json`；job 在 `evidence/jobs/job-p0-vtable{5,6,7}.json`、`job-p0-screenenum.json`。摘要 `evidence/summaries/e0004-{gluemgr-ctor-asm,gluemgr-vtable-real,gluemgr-overrides,screenenum}.txt`。
- 事实：**真主 vtable=0x6f97c3f8**（构造汇编 `MOV [ESI],0x6f97c3f8` 实证；40+ 代码槽，多数为基类方法）、**副 vtable=0x6f97c4e0**（this+0xb4；基类调用 FUN_6f0c9bf0）；首轮误读的 0x6fa6xxxx 系 .rdata 非代码（resolve_containing_procedure 证 not_in_procedure）。glue 段覆写：vt1=标量析构（0x6f2adf70）、**vt11=渲染覆写 0x6f2d8110**（走 DAT_6fbe559c 的 3D 背景渲染分支后转发基类）、vt12=thunk。副表邻接暴露 **CAdManager.cpp**（0x6f2cf9b0：Battle.net 广告下载/展示/URL 流，断言 0x22a，Ordinal_507 URL 处理）——原版客户端联网表面证据。构造尾 FUN_6f2a1f40 实为偏好装配（见 E-0005）。"GlueScreenLoop" 字符串 xref 全落 0x6f97b9xx 数据区（屏幕/帧描述符表嫌疑）。
- 未决：0x6f97b9xx 描述符表结构与屏幕枚举映射；主表 40 槽逐槽语义。

### E-0005 偏好系统 CPreferencesWar3（部分证据，2026-11-10）

- REA：`evidence/raw/out-20261110024513-p0-prefs-ahsp.json`、`out-20261110024730-p0-prefs2-k5dz.json`；job `job-p0-prefs{,2}.json`；摘要 `evidence/summaries/e0005-prefs-blob.txt`。
- 事实：**FUN_6f023e00=CPreferencesWar3 单例懒初始化**（实例全局 DAT_6fbb8080，构造 FUN_6f022950，断言 `CPreferencesWar3.cpp:0xe1`——新类源文件）。**FUN_6f023ed0(id,&out)=偏好读取器**：域 **0..0x4e（79 项）**；先查 hash 缓存（this+0x44/0x4c），未命中 `atol(表[param_1] 字符串)` 取默认后 FUN_6f025a70 回存；**176 处调用点**=设置消费图。CGlueMgr 构造尾 FUN_6f2a1f40 读 0x4e 号偏好装配首屏相关系统。blob（0x6f9512c0 起）实证注册表子键族 `\Sound \Gameplay \String \Misc \Map` 与默认对：**reswidth=800、resheight=600、colordepth=16、refreshrate=75、gamma=30**，另有 modeldetail/animquality/texquality/miplevel/adapter 名（值待定位）。.rdata 区 VA−0x6f000000=文件偏移换算经字符串直读验证有效。
- 第二轮收口（`out-20261110025903-p0-close2-77i1.json`）：**表布局定案**——基址 0x6f950dd0，每项 16 字节 `{int 0, char* 默认值串, char* (值串+4), int 0}`；代码索引即第 2 字段、`atol` 之（"800"→800 已验）。blob 为 name\0…value\0 八对齐交错串。已证默认对：reswidth=800、resheight=600、colordepth=16、**adapter=0**、refreshrate=75、gamma=30，modeldetail 起待续。另证 0x6f97b980 起 = **GlueScreen 引用表**（稠密 {0x6f950d90/0x6f97c114, 0x6f97c120=“GlueScreenLoop”} 对，帧/循环注册表）。
- 未决：79 项全清单逐项提取（需按 A 指针逐项读值，本地文件偏移与 VA 有 delta 不可直读）；`char*(值串+4)` 字段语义；0x6f950d90/0x6f97c114 两常量内容；设置写入路径（注册表写侧）未取证。

## 开发窗口记录模板

```text
任务/范围：
目标二进制及哈希复核：
REA 证据 ID / 原始结果 / 地址：
解析证据 ID / 源资源 / 字段：
原版契约及验证输入/预期：
未决项与阻塞：
实现与验证结果：
```

当前待办（2026-11-10 首轮后）：E-0001/2/3/4 已立首轮证据（均部分证据），矩阵见 `docs/matrix.md`。深挖顺序：CGlueMgr vtable 六槽（procedure_address 预解析后重试）与屏幕枚举映射 → Storm.dll 序号语义（E-0003 阻塞项，Game.dll 收口后一次性切桥）→ War3.exe→Game.dll 动态加载链（需反汇编能力）→ MPQ 内 UI\FrameDef\FrameDef.toc 资源解析。先取证，后实现。
