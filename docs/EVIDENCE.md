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
- 未决：dz_w3_plugin/version.dll 是否被运行时加载；其余四个 exe 的角色与版本资源。
- **闭合（E-0034 本地解码）**：原未决项「LoadLibraryA 调用点与 Game.dll 动态加载序」已定案——装载桩 RVA `0x2280..0x23ea`（`ret 0x10`）内 `push "Game.dll"@0x237e → call [LoadLibraryA]@0x2383 → push "GameMain"@0x23a4 → call [GetProcAddress]@0x23aa → call eax@0x23ca → call [FreeLibrary]@0x23cf`，唯一调用点 `0x46d5`，返回值落 `0x46C214`；`blizzard.ax` 为**指纹门控的可选前置**（20 字节常量 + 16 字节比较，不等即跳过）。本机仍无 GNU objdump，但自写长度精确解码器已覆盖该函数 107 条指令且无对齐异常。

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
- **勘误（E-0031 定案，RTTI 实测）**：① 主表 `0x6f97c3f8` 实为 **57 槽**（本条「40+」系摘要截断到 vt[39]）；② `0x6f97c4e0` 的类归属是 **CAdManager**（其 COL → `.?AVCAdManager@@`），不是「CGlueMgr 副 vtable」；「16 槽」亦为扫描越界（vt[9] 即 COL）；③ 本条「副 vtable=this+0xb4」与构造汇编一致，但 **不能反推 COL.offset**——COL 里 CGlueMgr 写 0xb4、CAdManager 写 0，与存储偏移正好对调，故该字段不可作布局判据。

### E-0005 偏好系统 CPreferencesWar3（部分证据，2026-11-10）

- REA：`evidence/raw/out-20261110024513-p0-prefs-ahsp.json`、`out-20261110024730-p0-prefs2-k5dz.json`；job `job-p0-prefs{,2}.json`；摘要 `evidence/summaries/e0005-prefs-blob.txt`。
- 事实：**FUN_6f023e00=CPreferencesWar3 单例懒初始化**（实例全局 DAT_6fbb8080，构造 FUN_6f022950，断言 `CPreferencesWar3.cpp:0xe1`——新类源文件）。**FUN_6f023ed0(id,&out)=偏好读取器**：域 **0..0x4e（79 项）**；先查 hash 缓存（this+0x44/0x4c），未命中 `atol(表[param_1] 字符串)` 取默认后 FUN_6f025a70 回存；**176 处调用点**=设置消费图。CGlueMgr 构造尾 FUN_6f2a1f40 读 0x4e 号偏好装配首屏相关系统。blob（0x6f9512c0 起）实证注册表子键族 `\Sound \Gameplay \String \Misc \Map` 与默认对：**reswidth=800、resheight=600、colordepth=16、refreshrate=75、gamma=30**，另有 modeldetail/animquality/texquality/miplevel/adapter 名（值待定位）。.rdata 区 VA−0x6f000000=文件偏移换算经字符串直读验证有效。
- 第二轮收口（`out-20261110025903-p0-close2-77i1.json`）：**表布局定案**——基址 0x6f950dd0，每项 16 字节 `{int 0, char* 默认值串, char* (值串+4), int 0}`；代码索引即第 2 字段、`atol` 之（"800"→800 已验）。blob 为 name\0…value\0 八对齐交错串。已证默认对：reswidth=800、resheight=600、colordepth=16、**adapter=0**、refreshrate=75、gamma=30，modeldetail 起待续。另证 0x6f97b980 起 = **GlueScreen 引用表**（稠密 {0x6f950d90/0x6f97c114, 0x6f97c120=“GlueScreenLoop”} 对，帧/循环注册表）。
- 未决：79 项全清单逐项提取（需按 A 指针逐项读值，本地文件偏移与 VA 有 delta 不可直读）；`char*(值串+4)` 字段语义；0x6f950d90/0x6f97c114 两常量内容；设置写入路径（注册表写侧）未取证。

### E-0006 Storm.dll 序号语义与 MPQ 双表解密（部分证据，2026-11-10）

- 目标：`Storm.dll` sha256 `f8f519cf…7d408e63eb`（334,312B；动前复核一致）+ war3.mpq 基准档（同 E-0003 切片）。
- REA：17 个 out 入 `evidence/raw/`（jobs 在 `evidence/jobs/job-e6-*.json`；关键档：`out-20261110031302-e6-exports-7ayu.json` sha256 `be5eaab0…` 导出序号表+导入面、`out-20261110031551-e6-ordinals-3ili.json` `c18fca84…` 9 序号反编译、`out-20261110032050-e6-crypt3-ldxk.json` `79437d5a…` crypt 原语**汇编**、`out-20261110032736-e6-rawread-urno.json` `2dbe5524…` 扇区读取/解压分发、`out-20261110033229-e6-zlib-9496.json` `2a3e78b4…` zlib 1.1.3 实证）。桥血缘档 `evidence/snapshots/storm127.snapshot`（6b1aa212…，371,387B，55 证据记录）。
- 解析：`evidence/parsers/parse_storm_exports.py` v1 → `evidence/summaries/e0006-storm-ordinals.txt`；`evidence/parsers/probe_e0006_decrypt.py` v1（本地解密验证探针）；总摘要 `evidence/summaries/e0006-mpq-war3-tables.txt`（六节）。
- 事实：**双表解密例程全链闭合**——crypt 表 FUN_1501fae0(0x100001)（0x500 u32/5×256）；HashString FUN_1501fa60（seed 0x7fed7fed/0xeeeeeeee，toupper，表行 type*0x100+ch）；Decrypt FUN_1501f500（ch=0xeeeeeeee，`d^=ch+key`，`ch=ch*33+3+d`，**key=(key>>11)|((~key<<21)+0x11111111)** 汇编钉死 NOT 在 SHL 前）；装载 FUN_15020af0（键 "(hash table)"/"(block table)" type3，读 hash_size<<4/block_count<<4 解密）；查找 FUN_15020940（n0&mask 线性探测，entry{+0,+4,+8 locale,+0xc block_idx}）。block 条目 +0 偏移/+4 盘上长/+8 实长/+0xc flags（0x100=explode、0x200=标记分发、0x10000 扇区密钥、0x1ff00 补丁族）；标记分发 FUN_15015bf0 表 0x150421b0：0x02=**zlib 1.1.3 inflate**、0x08=PKWARE explode（FUN_15001ae0）。**序号语义**：253=关归档、266=开归档(name,priority,flags,&h)、267=按名开文件(作用域全局计算)、270=设 base path、289=按名开文件(h,name,scope)、293=按优先级重开归档(补丁链)、423=注册表读值(REG_SZ→strtoul/REG_DWORD)、503=strncat、507=分配器 strdup。**双表解密验证**（探针转录即证）：hash 非空 10684/16384、block 偏移越界 0/10709、block#0={0x20,0x7e9654,0xe33b,0x30200}。**UI\FrameDef\FrameDef.toc 定位**：slot 0x1fac→block#7156{offset 0x1209ea4c, 盘上 524B, 实长 2355B, flags 0x80000200}，扇区表 [8,0x20c]，标记 0x02，zlib 头 0x4889 合法。"(teen)" 在本档**未命中**（E-0003 分支语义反向锚定）。
- 适用范围：静态算法与档格式事实；不含运行时行为（装载顺序仍见 E-0003）。
- 实现：`crates/war3/src/mpq/{mod,crypt,inflate}.rs`——`CryptTable`（初始化/HashString/Decrypt 转录）、双表解析（`parse_hash_table`/`parse_block_table`）、`Archive::{open,find,read_file}`（FUN_15020940/FUN_1501fbe0 转录，仅实现已取证路径：非压缩直读 + 0x200 族标记 0x02=zlib；未取证槽显式报错）。测试 `crates/war3/tests/mpq_e0006.rs` + `mpq::crypt` 单测（密钥 0xc3af3770/0xec83b3a3）。
- 验证：`./war3rs.ps1 test` 全绿（7 项）——真档双表解密锚（10684 槽/0 越界/首条目值）、FrameDef.toc 定位（slot 0x1fac/block#7156）、抽取 2355B sha256 `e2152861…4519b16e` 与探针一致、"(teen)" 未命中；`./war3rs.ps1 build` release 绿。
- 未决：0x01/0x80/0x40 压缩槽；explode 静态树转录（raw 已存）；toupper 非 ASCII 域；多扇区+0x10000 加密路径产品实现（32 个 +4 表长离群条目原因）；"(attributes)" 消费方。
- **勘误（E-0033 本地 PE 复核）**：本条摘要头「导出总数 460」与「examined 814」是两个口径——814 是 `NumberOfFunctions`（函数表长度，含 rva=0 空槽），**460 才是非空导出数**；序号区间应为 **101..914**（Base=101）。另：序号 421/423/503/507 等**全部落在「仅序号」导出上**（54 个具名导出无一覆盖），故「序号→名字」不存在静态答案，语义只能由调用点形状或内部结构推。

### E-0007 MPQ 文件密钥/扇区加密与 FrameDef FDF 语料面（部分证据，2026-11-10 第二窗）

- 目标：同 E-0006（Storm.dll `f8f519cf…` + war3.mpq `0516a94a…`）。动前复核一致（快照重开时 open_binary 校验）。
- REA：`evidence/raw/out-20261110035132-e7-filekey-tpi1.json`（`b4a2e01a…` 快照重开+HashString 调用方）、`out-20261110035246-e7-filekey2-djj1.json`（`8616b08c…` FUN_15022d20=序号 268 反编译）、`out-20261110035343-e7-filekey3-v129.json`（`4b573b62…` FUN_1503a610 strrchr 汇编）、`out-20261110035616-e7-seckey-46zb.json`（`03137bf7…` FUN_1501fbe0 扇区解密汇编）、`out-20261110040145-e7-close-vpdv.json`（`1f241cf8…` 收口）；job `evidence/jobs/job-e7-*.json`。快照刷新 `storm127.snapshot`（`ee88d643…`，415,283B，61 证据记录）。
- 解析：`evidence/parsers/probe_e0007_fdf.py` v1 → `evidence/summaries/e0007-fdf-corpus.txt`。
- 事实：**文件密钥规则**——`base=名中最后一个':'后再最后一个'\'后`（FUN_1503a610 strrchr 语义，汇编 CMOVZ 钉死）；`key=HashString(base,3)`；flags&0x20000 时 `key=((offset−archive_pos)+key)^real_size`（FUN_15022d20/序号 268）；文件记录 +0x11c 存 key；扇区数 `n=ceil(real/sector)`（SFile.cpp:0x122e）。**扇区加密**（flags&0x10000）：表区 `decrypt(表, key−1)`、逐扇区 `decrypt(数据, key+扇区号)`（初值 pos/sector）、长 `&~3`，先解密后标记分发（FUN_1501fbe0 汇编 0x1501fc8a/0x1501fe93/0x1501fe0f）。**FDF 语料**：63/63 全量抽取（flags 全 0x80030200，总实长 437,595B，逐文件 sha256 在摘要）；三 Strings 文件 UTF-8 BOM+StringList 中文本地化；Glue 族文本 FDF（IncludeFile/Frame/属性语法摘录在案）；StandardTemplates.fdf 被 IncludeFile 引用而不在 .toc 名单。
- 适用范围：war3.mpq 基准档语料 + Storm.dll 静态算法；FDF 语法仅为首批观察，完整文法待 Game.dll 解析器取证。
- 实现：`mpq::Archive::read_file` 补 0x10000（表 key−1/扇区 key+序号）与 0x20000 密钥调整路径 + `base_name`（strrchr 语义）；测试 `crates/war3/tests/mpq_e0007.rs`（63 文件全量总长 437,595 + 三型抽样锚）。
- 验证：`./war3rs.ps1 test` 全绿（9 项）；`build` release 绿。
- 未决：FDF 完整文法与 Game.dll 解析器（FrameDef 读取函数未定位）；StandardTemplates.fdf 等被包含模板的装载路径；0x20000 位语义名（StormLib 惯例 fix-key，本仓按行为记录）；多扇区 +4 表长离群 32 条（非 FDF 面）。

### E-0008 CGlueMgr 屏幕切换状态机与 24 屏枚举映射（部分证据，2026-11-10 第二窗 REA 桥线）

- 目标：`Game.dll` sha256 `e04d1716…7b09d0c3a`（动桥前本地复核一致；桥血缘 `game127.snapshot`）。
- REA：`evidence/raw/out-20261110040159-e8-screenenum-sigh.json`（sha256 `e93a0b75…`）、`out-20261110041435-e8b-consumer-b5yu.json`（`0e6e725d…`）、`out-20261110041626-e8c-screentable-rd3q.json`（`b2709ce7…`）；job `evidence/jobs/job-e8-{screenenum,b-consumer→e8b, screentable→e8c}`（文件名 `job-e8-screenenum.json`/`job-e8b-consumer.json`/`job-e8c-screentable.json`）。
- 解析：`evidence/parsers/parse_e8_screenenum.py`、`parse_e8b_consumer.py` v1；`probe_e8d_screentitles.py` v1（标题串按 PE 段表本地换算解码，锚点自检 GlueMusic@0x6f97c114/TeamSetup@0x6f97ba50 通过，不占桥）→ `evidence/summaries/e0008-screenenum.txt`、`e0008b-consumer.txt`、`e0008c-screentable.txt`。
- 事实：**FUN_6f2e6520 = CGlueMgr 屏幕切换核心**（体 0x6f2e6520-0x6f2e6755，566B；取单例 FUN_6f2c0920；`this[0x60]`=当前主屏枚举、`this[0x61]`=当前屏幕对象；切屏中态/构造初值/失败态均置 **0x11=无屏哨兵**——闭合 E-0004 未决"0x11 语义"，非"17 个屏幕"）；旧屏经其 vtable+0xd8(1) 卸载；FrameDef 缺失走 `Ordinal_578("Error, framedef for \"%s\" not found!")`；特殊分支：**枚举 7=CampaignMenu** 且 ROC（DAT_6fb592f0=0）时额外调 FUN_6f214220/6f209810/6f215210；**枚举 0xc=ScoreScreenFrame** 跳过 FUN_6f3392c0/FUN_6f2c2720。**屏幕描述符表 0x6fb69040**：24 项 × 12B `{标题串VA, 构建函数VA, 音频索引int}`；主屏枚举 0..0x10（17 个，音频槽 0..0x10）：0=Title、1=Loading、2=MainMenuFrame、3=OptionsMenu、4=SinglePlayerMenu、5=Skirmish、6=CustomCampaignMenu、7=CampaignMenu、8=LocalMultiplayerJoin、9=LocalMultiplayerCreate、10=LocalMultiplayerLoad、11=GameChatroom、12=ScoreScreenFrame、13=ViewReplayScreen、14=LoadSavedGameScreen、15=BattleNetMainFrame、16=BattleNetChatroom；17..23（音频=-1）对话框/子屏：17=QuickReplayDialog、18=QuickReplayConfirmDialog、19=TeamSetup、20=PlayerSlot、21=TeamColorMenu、22=LoadingPlayerSlot、23=MinimapImage（与 E-0002 RTTI 类清单互证；推进 E-0002 未决"屏幕枚举值"）。**音频槽表 0x6f97b980**：17 对 `{音乐名char*, 背景循环帧名char*}`，经描述符+8 索引，名字按 `"%s_V%d"` 拼 DAT_6fb592f0（ROC/TFT）版本化后经 FUN_6f324ad0 查找；A∈{""（0x6f950d90 空串常量）, "GlueMusic", "ChatMusic"@0x6f97c148}、B∈{"", "GlueScreenLoop"@0x6f97c120, "GlueScreenBnetLoop"@0x6f97c154}；音乐非空走 FUN_6f33b540，循环帧非空走 FUN_6f2afb60；0x6f950d90 头 8 字节全零（空串）后随 π/128.0/0.9/0.5/0.25 常量池。**主 vtable 0x6f97c3f8 全 42 槽值**（`e0008-screenenum.txt`）：槽0=0x6f031fb0 标量删除析构 shim（`(**(this_vt+4))(1)`）；槽1/11/12 与 E-0004b 已证锚点逐槽一致。内联 FDF 帧名池 0x6f97ba08+（BattleNetIconSelectBox/BattleNetShieldGame/BattleNetFriendsListBox/CHAT_ACTION_WHISPER 等）。**SetScreen 调用方 xref 20 处**（0x6f029715…0x6f391f85，全表入 `e0008c-screentable.txt`）。
- 适用范围：静态结构、表数据与切换调用序；构建函数族未反编译。
- 未决：24 个构建函数（0x6f2a2xxx-0x6f2a4xxx 族）逐屏语义与 116 类对应；FUN_6f0909c0 工厂实参（Ghidra 寄存器传参显示归零）；20 调用方触发场景逐处取证；主 vtable 其余槽位语义；0x6f97c168 起截断字符串区；0x6f950d90 浮点组消费方。

### E-0009 CPreferencesWar3 偏好表 79 项全清单（部分证据，2026-11-10 第二窗本地解析线，无 REA）

（勘误，E-0032：表基址实为 `0x6f950dc8`、字段序 `{char* 名称; int 子键索引; int 值类型; char* 默认值}`，名称为**直索引数组**而非链式推导；子键直方图应为 23/15/26/2/7/6、末项 `chatsupport` 属 `\Misc`。本条「Video #0–21 + 末项被 `"\Video"` 常量占用」系按 `0x6f950dd0` 取基址错位一项所致，名称与默认值串本身无误。保留原文以备追溯。）

- 目标：`Game.dll` sha256 `e04d1716…7b09d0c3a`（动前复核一致）。纯本地解析，无 REA job；依 E-0005 表布局定案 + PE 段表换算。
- 解析：`evidence/parsers/probe_e0009_prefs.py` v1（python -I）→ `evidence/summaries/e0009-prefs-table.txt`。
- 事实：**79/79 项全清单**（闭合 E-0005 未决"79 项全清单"），名称全部可读无重复；E-0005 六锚（reswidth=800…gamma=30）全部复现一致。**对 E-0005 布局记载三点字节级修正**：① 字段4(+12)并非常数 0，而是 **0..5 注册表子键索引**——RVA 0x950dac 起指针数组 `{\Video @0x9512b8, \Sound, \Gameplay, \String, \Misc, \Map, NULL}`，f3 直方图 0:22/1:15/2:26/3:2/4:7/5:6 与分组内容吻合（结构吻合，未代码级证实）；② 字段3(+8)并非"值串+4"，而是**指向下一项名称串**（仅值串恰 3 字符时 p2==p1+4 巧合；#6 modeldetail p2−p1=0x2c 为反例）；③ blob 为 **4 字节对齐**非"八对齐"。f0(+0)=1 共 12 项且 p1 全指向 0x6f950d90 空串常量（疑字符串型偏好标记，未证）；值串高度去重（79 项仅 15 个不同值串+空串）；blob [0x9512c0,0x95170c) 共 99 串=5 子键+79 名+15 值。**.rdata 区 RVA→文件偏移必须逐段换算**（delta 0xc00），全档 VA−base 直读在本区不成立（修正 E-0005 首轮"直读有效"记载的适用范围）。
- 互证：0x6f950d90=空串常量与 E-0008 音频表 A 项一致；0x950dac 子键指针数组即 E-0008 read_bytes(0x6f950d90) 所见指针串。
- 适用范围：静态表数据；blob↔表对应关系为"顺序假设+锚点验证"（p2 链 78/78 精确落串起点且严格单调），未代码级证实。
- 未决：f0 语义；p2/子键索引消费方代码；名称串消费方与注册表写侧；#78 尾 8 字节内嵌 "\Video\0\0" 成因。

### E-0010 FDF 文法语料闭包与 Game.dll FrameDef 解析器定位（部分证据，2026-11-10 第三窗）

- 目标：war3.mpq `0516a94a…`（语料）+ Game.dll `e04d1716…7b09d0c3a`（动前快照线同 E-0008）。
- 注意：本窗 job/raw 文件名沿用提交时的 e9- 标签（取号在先、登记在后）；**E-0008/9 已被并行窗口占用**，本条登记为 E-0010。
- 解析：`evidence/parsers/probe_e0009_fdf_grammar.py` v1（两遍递归下降；抽取与 E-0007 三锚断言等价；注释剥离引号感知——值含 `http：//www.battle.net`）→ `evidence/summaries/e0009-fdf-grammar.txt`。词法归纳两处过程修正已固化进探针：属性值列表逗号分隔（SetPoint 五值）、Layer 命名层容器。
- REA：`evidence/raw/out-20261110041720-e9-parser-0ydm.json`（`cdc557ec…` 关键字串 16 中）、`out-20261110041737-e9-parser2-bc3k.json`（`c092d151…` xref）、`out-20261110041756-e9-parser3-6svx.json`（`bbbb876d…` 函数定位）、`out-20261110041825-e9-loader-kaa2.json`（`8f5edc23…` 启动序）、`out-20261110041854-e9-init-szq1.json`（`4172cb3d…` 装载垫片）、`out-20261110041911-e9-ref-9ozn.json`（`eceb77da…` thiscall 实证汇编）、`out-20261110041931-e9-init2-9yjs.json`（`18cd79be…` 管理器核心）；job `evidence/jobs/job-e9-*.json`。桥会话沿他窗 e8 冷启动后的热 Game.dll，未动 open_binary。
- 事实（语料闭包，66 档全量）：**文法缺口 0**、**模板未闭合 0**。顶层语句 5 形态：`Frame STR STR [INHERITS [WITHCHILDREN] STR] block` 128、`IncludeFile STR` 57、`String STR [inherits] block` 17、`Texture STR [inherits] block` 7、`StringList block` 3；块内：属性（逗号分隔值列表）/旗标/嵌套 Frame/Texture/String/Layer 容器。帧型 23 种（TEXT 616/BACKDROP 233/FRAME 183/GLUETEXTBUTTON 156/…）；属性 1179 名（分上下文）；StringList 条目 7619。**3 个 .toc 名单外模板档**（IncludeFile 图指认，MPQ 内实存）：StandardTemplates.fdf 42,232B `cbc8b8ea8e6b` 83 定义、EscMenuTemplates.fdf 16,134B `89467e8c1905` 23、BattleNetTemplates.fdf 23,095B `28f3f5977584` 47；INHERITS 引用 164 名 ↔ 定义 305 名全闭合（模板档自身无链式 Include）。
- 事实（Game.dll 定位）：关键字串 `"UI\FrameDef\FrameDef.toc"`@0x6f951c54、`"FramedefErrors.log"`@0x6f951c10、`"IncludeFile"`@0x6f958e2c、`"INHERITS"`@0x6f959570、`"WITHCHILDREN"`@0x6f95957c、`"StringList"`@0x6f958e10（三者无直接 xref，疑表驱动消费）；`FrameDef.cpp` 断言簇 27 处 0x6f08e69f-0x6f090de9 = 解析器模块（含 FUN_6f08e670/FUN_6f090d60）；**装载链**：引擎启动 FUN_6f0280e0（Engine.cpp:0x1e1 断言；Ordinal_542 开 FramedefErrors.log）→ `MOV ECX,.toc 路径; CALL FUN_6f090b70`（thiscall，Ghidra 丢失寄存器实参）→ 管理器核心 **FUN_6f066590**：string/frame 重名检查（"Warning, string %s already encountered!"/"Error, frame %s already encountered!"）、`TAllocatorHashTable<STRINGHASHNODE,HASHKEY_STR,256>`、Ordinal_590 串池 intern、Ordinal_403/507 Storm 内存（PDB `warcraft3-repository\Storm\H\stpl.h`）。RTTI：CFrameDefStatus/CNullFrameDefStatus/WEUStringListEntry。`"Error, framedef for \"%s\" not found!"`@0x6f984d20 与 E-0008 FUN_6f2e6520 消费互证。
- 互证：E-0008 屏幕描述符表 24 屏名与语料 63 文件基名对应（ScoreScreenFrame↔ScoreScreen.fdf、ViewReplayScreen、LoadSavedGameScreen、GameChatroom、TeamSetup、PlayerSlot 等）；E-0007 语法摘录与本条归纳一致。
- 适用范围：语料文法为归纳事实（全量 0 缺口自洽）；Game.dll 侧仅到模块定位与方法级入口，逐构造（Frame/String/Texture/INHERITS/Layer/SetPoint…）与解析器行为对照未做。
- 未决：FrameDef.cpp 模块逐函数反编译与方法级文法对照（FUN_6f066980 疑 .toc 行分发）；帧型→Game.dll 类工厂映射（对接 E-0008 未决"构建函数族"）；属性 1179 名的逐名语义；IncludeFile/INHERITS/StringList 串无 xref 的消费机制（表驱动）；FramedefErrors.log 写侧内容格式。

### E-0011 Game.dll 渲染导入面锚定 OpenGL（部分证据，2026-11-10 渲染路径窗，G1 第一步）

- 目标：`Game.dll` sha256 `e04d1716…7b09d0c3`（动前 sha256sum 复核一致）。方向档 `docs/RENDER.md`。**命名注记**：本条 raw/job 文件名前缀 `e10` 为提交时先起名（时值第三窗 E-0010 尚未登记，编号撞车让面顺延为 E-0011）；文件名按互查性纪律不改。
- REA：`evidence/raw/out-20261110042630-e10-gamedll-pe-36fu.json`（sha256 `8ce5056785a10604…9221aa39`；inspect_pe_imports + inspect_pe_resources，覆盖 complete，纯静态工具未触 Ghidra 会话）；job `evidence/jobs/job-e10-gamedll-pe.json`。
- 解析：`evidence/parsers/parse_gamedll_pe.py` v1 → `evidence/summaries/e0010-gamedll-pe.txt`（文件名同前缀注记）。
- 事实：19 DLL/706 导入，imphash `9233a57ce5d4a3f127ee924ccfa77c64`。**渲染 API=OpenGL**——OPENGL32.dll 静态导入 50 函数：wgl 上下文族（CreateContext/MakeCurrent/DeleteContext/SwapLayerBuffers/GetProcAddress）；固定管线状态族（glLight*/glMaterial*/glColorMaterial、glFog*、glTexEnv/glTexGen、**glAlphaFunc**、glBlendFunc、glDepthFunc/DepthMask/DepthRange、glScissor/glViewport、glPolygonOffset）；顶点数组路径（gl{Vertex,TexCoord,Normal,Color}Pointer+glDrawElements，**无 glBegin/glEnd**）；glReadPixels/glReadBuffer/glFinish。**d3d8/ddraw/dxgi 零静态导入**（「war3=D3D8」预设证伪）。G1 设备链导入面锚：GDI32 ChoosePixelFormat/DescribePixelFormat/**SetPixelFormat** + Get/SetDeviceGammaRamp（对 E-0005 gamma=30）；USER32 **ChangeDisplaySettingsA/ExA + EnumDisplaySettingsA/EnumDisplayDevicesA**（对 E-0005 reswidth/resheight/colordepth/refreshrate/adapter）+ RegisterClassA/ExA + CreateWindowExA + GetMessageA/PeekMessageA/DispatchMessageA 消息循环。**ijl15.dll 3 导入**（Intel JPEG 库，BLP JPEG 解码路径嫌疑，关联 G3）。版本资源（file_off 12284576/1000B/sha256 `8d6caebf…`）：1.27.0.52240 (f7ba2a3)，与 War3.exe 同 build。
- 适用范围：仅静态导入面与版本资源；运行时调用行为未证。
- 未决：动态加载 D3D/GL 扩展路径未排除（KERNEL32 LoadLibraryA/W+GetProcAddress+FreeLibrary 均在面，需字符串扫+调用点取证）；wglCreateContext/ChoosePixelFormat/CreateWindowExA/ChangeDisplaySettingsA 调用点定位与反编译（G1 下一刀 E-0012）；ijl15 三导入语义与 BLP 解码关系；glGetString/wglGetProcAddress 的 GL 版本/扩展查询面；ws2_32/wininet 面（后置）。

### E-0012 G1 设备链调用点与核心函数结构（部分证据，2026-11-10 渲染路径窗）

- 目标：同 E-0011（`e04d1716…7b09d0c3`，动前复核一致）。依赖 E-0011 导入面。
- REA：三 job 串行——`evidence/raw/out-20261110043701-e12-symaddr-3hjl.json`（sha256 `6621080a…fcaef3`；open_binary(game127.snapshot 重开复用) + 7×search_procedures literal）、`out-20261110043749-e12-callers-16fk.json`（`59b6155e…3306ea1`；17×procedure_callers）、`out-20261110043833-e12-decompile-lmev.json`（`1f15c942…9ba9f8f3`；6×procedure_pseudo_code）；jobs `evidence/jobs/job-e12-{symaddr,callers,decompile}.json`。
- 解析：`evidence/parsers/parse_e0012_symaddr.py` v1 → `evidence/summaries/e0012-{symaddr,callers}.txt`；伪码全文 `evidence/summaries/e0012-devicechain-pseudo.txt`。
- 事实：**渲染/窗口子系统集中 0x6f0e74e0–0x6f0f0cc0 模块带**。符号地址锚 22 个（EXTERNAL:0x20d wglCreateContext、0x21f wglMakeCurrent、0x2a5 ChoosePixelFormat、0x2b3 SetPixelFormat、0x262 CreateWindowExA、0x27d/0x270 ChangeDisplaySettingsA/ExA、0x2a7/0x2b5 Get/SetDeviceGammaRamp、0x2e/0x1c LoadLibraryA/W、IJL15 Ordinal_2/3/4 三 thunk@0x6f0012c0）。**核心函数（伪码在案）**：
  - **FUN_6f0ebe20=GL 上下文创建**（thiscall）：GetDC→GetDeviceCaps(hdc,0xc)→深度位 clamp[max(0x10, min(x,0x18))]→FUN_6f0ebeb0→wglCreateContext→ReleaseDC。
  - **FUN_6f0ebeb0=像素格式**：PFD{nSize 0x28, ver 1, dwFlags 0x25, iPixelType 0(RGBA), cDepthBits=入参, 其余 0}→ChoosePixelFormat→DescribePixelFormat→SetPixelFormat。
  - **FUN_6f0f0cc0=帧呈现**（thiscall，断言源 `CGxDeviceOpenGL\CGxOglScene.cpp` 行 0x79/0x7a/0x7b/0x9e）：FUN_6f0e65a0(场景绘制调度)→this+0x504 位 0x20 ? wglSwapLayerBuffers(this+0x57c,1) : glFinish()；param≠0 再 glFinish；另分支=截图路径（glReadBuffer(0x405)+glReadPixels(RGBA/UNSIGNED_BYTE)+逐像素 alpha 置 0xff+三 memcpy 行翻转）。Storm Ordinal_401/403=分配/释放。
  - **FUN_6f0e9db0=BlizPlay 启动窗+gamma 初始化**：ShowCursor(0)→FUN_6f0e8d40→CoInitialize→RegisterClassA("BlizPlay", wndproc FUN_6f0ea020)→CreateWindowExA(8,"BlizPlay","Blizzard Player",0x82000000,0,0,DAT_6fbc56b4,DAT_6fbc56b8)→ShowWindow(1)；**gamma**：GetDeviceGammaRamp(hdc,&DAT_6fbc56c8 存原始)→256 项 pow((i±DAT_6f9517c0 表)/255)×65535 三通道→SetDeviceGammaRamp。
  - **FUN_6f0e7d10=主窗口创建**：RegisterClassExA("Warcraft III", style 0x20, wndproc FUN_6f0e7e50, hIcon=LoadImageA(WAR3_ICO 表[param<2]), hCursor=**"BlizzardCursor.cur"** 失败回退 0x7f00)；分支 EDX=0：CreateWindowExA(0x40000,…,0x6cf0000, CW_USEDEFAULT×4)（窗口化）；EDX≠0：CreateWindowExA(0x40100,…,0x87000000,0,0,*(EDX+8),*(EDX+0xc))（全屏，宽高来自参数结构）。
  - **FUN_6f0e7980=显示模式切换**（thiscall，this+0x578=hwnd）：入参 5×DWORD 结构（devIdx,modeIdx,w,h,+2）vs 全局缓存 DAT_6fbc5454..5464 逐项比较；不同→EnumDisplayDevicesA(NULL,devIdx)+EnumDisplaySettingsA(devName,modeIdx)+**ChangeDisplaySettingsExA(devName,dm,NULL,4(CDS_FULLSCREEN),NULL)**+SetWindowPos(hwnd,0,0,0,w,h,0x2108)+ShowWindow(hwnd,3)；入参 NULL 且已切换→ChangeDisplaySettingsExA(0,0,0,0,0)+ShowWindow(hwnd,6)。
  - 其余调用方：wglMakeCurrent@0x6f0e78b0/0x6f0ebe90；wglGetProcAddress@0x6f0ebb40；ChangeDisplaySettingsA@0x6f0e8d40；EnumDisplay 面@0x6f0e7b70；CreateWindowExA 另四处 0x6f0ec800/0x6f14a880/0x6f14d380/0x6f1510d0（非主链待定位）；LoadLibraryA 9 调用方（动态 D3D 排查面）。
- 适用范围：静态结构面（参数/标志原值如数登记，语义标注随未决项闭合）；调用链上游与运行时行为未证。
- 未决：GetDeviceCaps(hdc,0xc) 语义与 cDepthBits clamp 汇编核对；FUN_6f0e8d40/FUN_6f0e65a0（绘制调度）/FUN_6f0e7e50（主窗 wndproc=输入入口）/FUN_6f0ea020（BlizPlay wndproc）/FUN_6f0ebb40（GL 扩展面）；主窗/BlizPlay 上游调用链与 DAT_6fbc56b4/56b8 来源（E-0005 偏好嫌疑）；gamma 表 DAT_6f9517c0 与 gamma=30 偏好映射；LoadLibraryA 9 调用方排查（动态 D3D 排除）；CreateWindowExA 另四处归属；窗口样式位逐项语义按 SDK 常量闭合。

### E-0013 24 屏构建器薄壳：类归属/对象大小/构造包装全表（部分证据，2026-11-10 第二窗 REA 桥线）

（命名注记：本条 raw/job/summary 文件名前缀 `e11` 为投递时先起名——时值 E-0011 尚未被渲染窗占用、E-0012 已被其书面计划（E-0011 条目"G1 下一刀"）；条目顺延为 E-0013。文件名按 spool 互查纪律不改。）

- 目标：同 E-0008（Game.dll `e04d1716…7b09d0c3a`；桥血缘 game127.snapshot）。
- REA：`evidence/raw/out-20261110042642-e11a-builders-3emx.json`（sha256 `f3b308f2…`）、`out-20261110042724-e11b-builders-np97.json`（`ff3629b9…`）；job `evidence/jobs/job-e11a-builders.json`、`job-e11b-builders.json`。
- 解析：`evidence/parsers/probe_e11c_builders.py` v1 → `evidence/summaries/e0011-builders.txt`（24/24 行全提取，锚自检 Title=CTitle/0x168/FUN_6f2a8ca0 通过）。
- 事实：**24 个屏幕构建器全是薄壳工厂**（体 122-125B）：`Ordinal_401(字节数, "…\glue\CXxx.h", 行号)` 分配（Storm/公共分配器序号 401，`new(size,__FILE__,__LINE__)` 形态）→ 成功即调构造包装。**`.h` 锚=分配点源文件归属（编译单元），非严格类名**（见例外行）。**屏幕工厂链**：SetScreen→FUN_6f0909c0（查全局对象 `+0x48 & 2` 就绪位，未就绪返回 0→走 framedef not found 错误路径）→FUN_6f090750(参数含描述符表构建器指针)。全表（枚举|FrameDef 名|类/源锚|大小|构造包装）：0 Title=CTitle 0x168 FUN_6f2a8ca0；1 Loading=CLoading 0x1f8 FUN_6f2a7ac0；2 MainMenuFrame=CMainMenu 0x704 FUN_6f2a7e20；3 OptionsMenu=COptionsMenu 0x2ac FUN_6f288df0；4 SinglePlayerMenu=CSinglePlayerMenu 0x2d4 FUN_6f2a8a50；5 Skirmish=CSkirmish 0x444 FUN_6f2a8bd0；6 CustomCampaignMenu=CCustomCampaignMenu 0x374 FUN_6f2a7660；7 CampaignMenu=CCampaignMenu 0x410 FUN_6f2a74f0；8 LocalMultiplayerJoin=CLocalMultiplayerJoin 0x1f8 FUN_6f2a7ca0；9 LocalMultiplayerCreate=CLocalMultiplayerCreate 0x214 FUN_6f2a7be0；10 LocalMultiplayerLoad=CLocalMultiplayerLoad 0x1d4 FUN_6f2a7d40；11 GameChatroom=CGameChatroom 0x220 FUN_6f2a77d0（构造带额外实参）；12 ScoreScreenFrame=CScoreScreen 0x290 FUN_6f2a8440；13 ViewReplayScreen=CViewReplayScreen 0x304 FUN_6f2a8dc0；14 LoadSavedGameScreen=CLoadSavedGameScreen 0x318 FUN_6f2a7a30；15 BattleNetMainFrame=CBattleNetMain 0x2a8 FUN_6f2a6cc0；16 BattleNetChatroom=CBattleNetChatroom 0x1e8 FUN_6f2a60f0；17/18 QuickReplay{,Confirm}Dialog=**CMainMenu 锚** 0x184/0x188（对话框对象由 CMainMenu.cpp 创建，非 0x704 主菜单本体）；19 TeamSetup=CTeamSetup 0x194 FUN_6f2890a0；20 PlayerSlot=CPlayerSlot 0x1cc FUN_6f288f00；21 TeamColorMenu=**CPlayerSlot 锚** 0x240（同型例外）；22 LoadingPlayerSlot=**CLoading 锚** 0x17c；23 MinimapImage=CMinimapImage 0x1b0 **inline 构造**（FUN_6f0a2c20 后直写 `CMinimapImage::vftable`，Ghidra 已知类）。PDB 源路径族扩展：CTitle.h/CLoading.h/CMainMenu.h/CGameChatroom.h/CPlayerSlot.h/CTeamSetup.h/CMinimapImage.h 等（补 E-0002 的 glue 子系统文件清单）。
- 适用范围：静态构建器结构与对象大小；构造函数内部未反编译。
- 未决：24 个构造包装逐个反编译（屏幕对象初始化面）；FUN_6f090750 工厂体与就绪位 `+0x48&2` 语义；Ordinal_401 分配器语义；17/18/21/22 的实际类名（RTTI 交叉）；音频索引 -1 的 7 屏是否走不同创建路径。

### E-0014 FrameDef 词法器机制与关键字-token 全表（部分证据，2026-11-10 第三窗续）

- 目标：Game.dll `e04d1716…7b09d0c3a`（沿他窗 e8 冷启动后的热桥，未动 open_binary；动前快照线同 E-0008）。**命名注记**：本条 raw/job 文件名前缀 `e11` 为投递时先起名（时值 E-0011 未被占用）；登记时 E-0011/13 已被并行窗口占用，顺延为 E-0014。文件名按 spool 互查纪律不改。
- REA：9 个 out（jobs `evidence/jobs/job-e11-*.json`）：`out-20261110042702-e11-tocdisp-idiq.json`（`34f37119…` FUN_6f066980）、`…042716-e11-parsecore-p9cu.json`（`3d736b48…` FUN_6f06ada0）、`…042734-e11-lineproc-ouci.json`（`323d98bb…` 词法器+分发器）、`…042803/042833/042924/043001/043024/043045-e11-kwtable*.json`（指针定位/表区/字符串区 6 档）。
- 解析：表提取内联于 raw 解读；汇总 `evidence/summaries/e0011-framedef-keywords.txt`（文件名同前缀注记；79 条 ×2 名 = **158 个关键字 token 0x101-0x1e9**）。
- 事实：**解析管线**——FUN_6f06ada0 逐行循环：Ordinal_279 检档（失败走 Ordinal_463/462 格式化 "%s: %s"）→ FUN_6f06d490 初始化读取器（0x400 缓冲）→ `FUN_6f06d6d0` = **表驱动状态机词法器**（转移表 0x6fb5fe20/0x6fb64450/0x6fb62880/0x6fb5d3c0，状态域 0xa97，token 0x6f2 为界，"Token buffer overflow" 检查，跨行续读+行计数）→ `FUN_6f0655a0` = **哈希表关键字→处理器分发**（运行时表 DAT_6fbb8a98，处理器在表项+0x18；空处理器或未命中返回 0 终止）。**关键字-token 表**（.rdata 0x6f958634 起，24B 条目 {char* 名1, token, char* 名2}，名2=token+1，token 每条 +3）：语句级 StringList/Texture/IncludeFile/INHERITS/WITHCHILDREN；锚点枚举 BOTTOMLEFT..RIGHT=0x1bb-0x1c2；JUSTIFY*、ADDBEGINNING/NAMED/BOTTOMUP/TOPDOWN、Backdrop*/Control*/Edit*/Fog*/Font*/Light*/ListBox*/Menu*/Popup*/ScrollBar*/Slider*/TextArea*/Highlight* 属性族、SetPoint/SetAllPoints、运算符与字面量类（共享词法基设）。**E-0010 "IncludeFile/INHERITS 无 xref" 闭合**：关键字经 .rdata 指针表消费，无代码直接引用。
- 互证：表内属性名与 E-0010 语料属性面吻合（SetPoint 实参锚点名逐一对应）；语料 JUSTIFYRIGHT/Width/Height 不在表 → 词表外枚举与属性按普通标识符经处理器比较（观察，未代码级证实）。
- 适用范围：词法层机制与词表；处理器逐 token 语义未做。
- 未决：FrameDef.cpp 断言簇（0x6f08e670-0x6f090d60）逐函数反编译=处理器语义；词法器转移表内容提取；Layer/嵌套元素构造路径；帧型串（23 型）→类工厂映射（接 E-0013 构建器表）。

### E-0015 启动三屏构造函数：CTitle/CLoading/CMainMenu（部分证据，2026-11-10 第二窗 REA 桥线续）

（命名注记：本条 raw/job/summary 文件名前缀 `e14` 为投递时先起名（时值 E-0014 未被占用）；登记时 E-0014 已被第三窗占用，顺延为 E-0015。文件名按 spool 互查纪律不改。）

- 目标：同 E-0008（Game.dll `e04d1716…7b09d0c3a`；game127.snapshot 热桥）。
- REA：`evidence/raw/out-20261110043614-e14a-ctors-p4k2.json`（sha256 `62cc22d8…`）；job `evidence/jobs/job-e14a-ctors.json`。
- 解析：`evidence/parsers/parse_e14b_ctors.py` v1 → `evidence/summaries/e0014-ctors.txt`（三构造伪代码全文）。
- 事实：**通用构造模式（三屏一致）**——`FUN_6f0a0b80(this,0,0)`=glue 屏基类构造；**双 vtable 布局** `*this=CXxx::vftable` 且 `this[0x2d]`(=+0xb4)=同 vftable（与 E-0004b 副表 this+0xb4 精确吻合，Ghidra 已知 CTitle/CLoading/CMainMenu 类）。**CTitle（FUN_6f2a8ca0）**：`FUN_6f0bd750(this+0x2d,1)`；虚调用槽2（*this+8）传魔法常对 `0x40060064`/`0x400500c8`（位模式≈float 2.09/2.08，语义未证）；`FUN_6f0bd8a0(4,this+0x2d,4,0,0,1)`、`FUN_6f0bd960/7c0(0x3f000000)`(=float 0.5)；**`FUN_6f0aa130("Warcraft III")`=窗口标题注册**。**CLoading（FUN_6f2a7ac0）**：`this[0x5a]=3`；`FUN_6f7c0290`；0x6f-0x7c 区字段清零。**CMainMenu（FUN_6f2a7e20，0x704B）**：`FUN_6f318130`×2 与 `FUN_6f7c0690`（cookie 序 1/2/4，疑日志/追踪面）；`FUN_6f0998e0`；**内嵌子对象 `Ordinal_401(0x28,"…Glue/CMainMenu.cpp",0x15d)`→`FUN_6f2a67c0` 存 this[0x128]**；**联网表面直接证据**——`FUN_6f2f08a0("Warcraft III","Battle.net Gateways")` 注册表查询→失败则 `FUN_6f2f0810("BattleNet\bnserver-WAR3.ini",0)`，随后 `FUN_6f2f0810("realms.ini",1)`（realm 服务器列表装载，PROJECT.md"联网入口须取证"首锚）；0x83-0x180 区大面积字段清零。
- 互证：PDB 源路径 `War3\Source\Glue/CMainMenu.cpp` 与 E-0002/E-0013 glue 归属一致；窗口标题 "Warcraft III" 与 E-0001 War3.exe 版本资源 ProductName 一致。
- 适用范围：静态构造序与初始化面；被调函数语义未展开。
- 未决：FUN_6f0a0b80 基类构造体；魔法常对 0x40060064/0x400500c8 语义；FUN_6f2f0810 INI 装载器体与 bnserver-WAR3.ini/realms.ini 解析字段；this[0x128] 子对象（0x28B，FUN_6f2a67c0）语义；FUN_6f318130 日志面；CLoading this[0x5a]=3 语义。

### E-0016 帧类型→工厂注册表全表（32 型）与断言簇 93 函数入库（部分证据，2026-11-10 第三窗续二）

- 目标：Game.dll `e04d1716…7b09d0c3a`（热桥纯查询）。**命名注记**：raw/job/目录前缀 `e15`（投递时先起名）；登记时 E-0015 已被并行窗口占用，顺延为 E-0016（E-0012 为渲染窗书面预留，避开）。
- REA：`out-20261110043548-e15-handlers-rx9s.json`（**decompile_all** 0x6f08e670-0x6f090e00，93 函数伪代码全文入库 `evidence/summaries/e0015-framedef-handlers/`，provider Ghidra 12.1.4、profile digest 36728bee…）、`e15-frametypes-dq6w.json`（类型串定位）、`e15-typetable{,2,3}-*.json` + `e15-tail-92nv.json`（注册表区/串池读取）；jobs `job-e15-*.json`。
- 解析：`evidence/summaries/e0015-frametype-registry.txt`（32 条全表）。
- 事实：**帧类型→工厂注册表**（.rdata 0x6f956ee8-0x6f956fe8，32 条 8B {char* 类型串, 工厂}；终哨 {0,0x189}@0x6f956ff0、默认 {0x6f073bc0,0}@0x6f956ff8）：BASE/FRAME/CONTROL/BUTTON/SPRITE/MESSAGE/TEXT/BACKDROP/TEXTBUTTON/CHECKBOX/EDITBOX/SLIDER/SCROLL/SCROLLBAR/RADIOGROUP/LISTBOXITEM/LISTBOX/STATUSBAR/HIGHLIGHT/MODEL/DIALOG/MENU/POPUPMENU/CHATDISPLAY/TEXTAREA/LISTBUTTON/SIMPLETOP/SIMPLEFRAME/SIMPLEGRID/SIMPLEBUTTON/SIMPLECHECKBOX/SIMPLESTATUSBAR/SIMPLEMESSAGEFRAME → 工厂 0x6f076820-0x6f077830。类型串三池：通用池 0x6f957d38 起、GLUE 控件池 0x6f951848（含 TEXT@0x6f9518f4）、散点 SCROLL@0x6f956ba8。**断言簇 93 函数=工厂包装形态**（`Ordinal_401(size,"FrameDef.cpp",行)` 分配→构造，例 FUN_6f08e670→FUN_6f0aaac0）。**两层工厂体系**：屏幕级（E-0008/E-0013 描述符+构建器）与帧级（本表）；GLUE 前缀 7 变体（GLUETEXTBUTTON 等，0x6f951848 池）不在本表。
- 互证：语料 23 帧型（E-0010）全部命中本表，本表 32 型为注册面全集；FUN_6f090bd0（断言簇尾）= 按名批量建帧/Ordinal_590 intern（与 E-0014 分发面衔接）。
- 适用范围：注册表数据与簇形态；表工厂↔断言簇逐对关系未反编译。
- **计数勘误（E-0030 定案）**：本条正文的「32 条/32 型」应为 **33 条**（本节逐行清单即 33 行，槽地址 `0x6f956ee8`→`0x6f956fe8` 亦 33 槽）；另「GLUE 前缀 7 变体」计数 7 正确但命名不准——7 条里只有 5 条带 GLUE 前缀（`SLASHCHATBOX`←EDITBOX、`TIMERTEXT`←TEXT 无前缀），7 条位于派生表 `0x6f9517e8`，详见 E-0030。
- 未决：32 工厂与 93 包装逐对映射与构造体语义；GLUE 变体注册路径；默认工厂 0x6f073bc0 语义；处理器（FrameDef.cpp 语义函数）与 E-0014 词表 token 的对接——Rust FDF 解析器契约的最后一层。

```text
任务/范围：
目标二进制及哈希复核：
REA 证据 ID / 原始结果 / 地址：
解析证据 ID / 源资源 / 字段：
原版契约及验证输入/预期：
未决项与阻塞：
实现与验证结果：
```

### E-0017 CFrame 基类构造 + INI 装载链 + CBattleNetGateways（部分证据，2026-11-10 第二窗 REA 桥线续二）

（命名注记：本条 raw/job/summary 文件名前缀 `e16` 为投递时先起名；登记时 E-0016 已被第三窗占用，顺延为 E-0017。渲染窗待办曾预告 E-0017 为其下一刀，按"先落条目得号"惯例本条占用，渲染下刀请顺延。）

- 目标：同 E-0008（Game.dll `e04d1716…7b09d0c3a`；game127.snapshot 热桥）。
- REA：`evidence/raw/out-20261110043938-e16a-base-ini-h2ff.json`（sha256 `f4297861…`）；job `evidence/jobs/job-e16a-base-ini.json`。
- 解析：`evidence/parsers/parse_e16b_base_ini.py` v1 → `evidence/summaries/e0016-base-ini.txt`。
- 事实：**FUN_6f0a0b80 = CFrame 构造（24 屏共同基类，E-0015 未决闭合）**——先调 `FUN_6f097050`（更深基类）再设 `CFrame::vftable` 双表（+0 与 +0xb4）；0x47-0x59 字段清零；**0x52/0x55 处两个侵入式双向链表头**（`*p=p; next=~(uint)p` 自指+掩码哨兵形态）=FrameDef 帧树子节点容器嫌疑；`this[8]` 非零时经 `FUN_6f0a26b0(*(this[8]+0x114))` 挂接父帧侧。**FUN_6f2f0810 = INI 装载薄包装**：`FUN_6f18ae80()` 取文件系统全局→`FUN_6f18b1d0(param_2&0xff)` 打开（**param_2=装载源标志**：bnserver-WAR3.ini 用 0、realms.ini 用 1）→`FUN_6f2f0560` 真解析→`FUN_6f04f1a0` 清理；INI 路径实参经寄存器传递（Ghidra 显示丢失，语义从 E-0015 调用点闭合）。**FUN_6f2f08a0 = CBattleNetGateways 注册表装载器**（分配锚 `…Glue/CBattleNetGateways.cpp:0xb8`，类清单新增确认）：**`Ordinal_421(键, 值名, 0x80, …, &size)`=注册表值枚举/读取族新序号**（E-0006 序号表扩展；与已证 423 相邻）；值数据经 **CDataStore**（`engine\source\base\CDataStore.h:0x10a`，引擎 base 层非 glue）+ `INTSTR<unsigned_long>`/`INTSTR02<unsigned_int>` 模板族解析；含 `值 ≥ 0x3e9`(1001) 门控比较（版本语义未证）。
- 互证：CFrame 为 E-0015 三构造首调用（覆写序 CFrame→CTitle/CLoading/CMainMenu vtable）；CBattleNetGateways.cpp 属 glue 子系统（E-0002 归属面）。
- 适用范围：静态构造序与调用链；链表操作/解析器内部未展开。
- 未决：FUN_6f097050 更深基类体（CFrame 之上还有几层）；0x52/0x55 链表消费方（帧树装配处，接 E-0016 帧型工厂注册表）；Ordinal_421 逐参数语义（枚举 vs 查询）；CDataStore 解析格式与 0x3e9 门控语义；FUN_6f2f0560 INI 解析器体与 bnserver/realms 字段清单。

### E-0018 G1 设备链语义面：wndproc/总装/GL 扩展/模式表/gamma 公式（部分证据，2026-11-10 渲染路径窗）

- 目标：同 E-0011（`e04d1716…7b09d0c3`，动前复核一致）。依赖 E-0012 结构面。
- REA：`out-20261110044403-e17-semantics-t3wk.json`（sha256 `6b6be9d8…08fb2194`；4 反编译+gamma 表读+3 callers）、`out-20261110044512-e17-semantics2-osru.json`（`8d72c6c3…69b49de2`；模式表读+3 反编译+gamma 汇编+1 callers）、`out-20261110044554-job-0qb2.json`（`6aa0ea2a…01c2517`；三常量读，配方 `job-e17-consts.json`）；jobs `job-e17-{semantics,semantics2,consts}.json`（文件名前缀 e17 系提交时先起名，编号撞车让面登记为 E-0018）。
- 解析：`evidence/summaries/e0017-semantics.txt`、`e0017-mode-table.txt`（含模式表 24 行、gamma 汇编）。
- 事实：
  - **FUN_6f0e7e50=主窗 wndproc**：GetWindowLongA(GWL_USERDATA) 取 this；WM_CREATE 存 this；WM_DESTROY→FUN_6f0e7910()+FUN_6f0e7980(0)+ShowWindow(0)；WM_SIZE→client 宽高入 this[0x2f9..0x2fc]；**WM_SETFOCUS→(非初始化且非最小化)FUN_6f0e7980(this+0x94 模式结构)+FUN_6f0e78b0()（重绑 GL）+this[0]虚表+0x1c 渲染回调（FUN_6f0e5000(1) 时间源）**；WM_KILLFOCUS→FUN_6f0e7910()+FUN_6f0e7980(0)（失焦让出全屏）；WM_PAINT 空对；WM_SYSCOMMAND SC_SCREENSAVE(0xf140)/SC_MONITORPOWER(0xf170) 吞掉；**其余消息→DAT_6fbc5450 全局回调（输入转发钩子）→DefWindowProcA**。
  - **FUN_6f0e74e0=设备总装**：FUN_6f0e4f10(前置)→DAT_6fbc546c=1→FUN_6f0e7d10(主窗)→this[0x15e]=hwnd→全屏(param_2≠0)则 FUN_6f0e7980(this+0x94)、窗口且非 param_4 则 ShowWindow(1)→FUN_6f0e78b0(GL init)→**GetDeviceGammaRamp 存原始 ramp 至 this+0x604**→**this[0x2b]=min(DAT_6fbc5e04,2)（纹理单元数=GL_MAX_TEXTURE_UNITS clamp 2）**→this[0x2c..0x30]={1,1,0x200,0,1}→**DAT_6fbc5450=param_1（输入回调=总装入参）**→SetFocus；失败→虚表+0x10。
  - **FUN_6f0e78b0=GL 设备初始化**：GetDC(this+0x578)→this+0x57c=HDC→FUN_6f0ebe20()→this+0x580=HGLRC→wglMakeCurrent→FUN_6f0ebb40(扩展探测)→FUN_6f0ea500(**GL 初始状态，未取证**)→1。
  - **FUN_6f0ebb40=GL 扩展面（面积极小实锤）**：glGetString(GL_VERSION)→sscanf `%d.%d`→DAT_6fbc5df4=(maj<<16|min)；**glLockArraysEXT/glUnlockArraysEXT**；**Multitexture ARB 全 32 函数（glMultiTexCoord{1..4}{d,dv,f,fv,i,iv,s,sv}ARB）+glActiveTextureARB+glClientActiveTextureARB**；glGetIntegerv(0x84e2=GL_MAX_TEXTURE_UNITS)→DAT_6fbc5e04。FUN_6f0ebda0=glGetString(GL_EXTENSIONS 0x1f03) 子串检测（Ordinal_509）。
  - **FUN_6f0e8d40=显示模式初始化（BlizPlay 前置）**：EnumDisplaySettingsA(NULL,ENUM_CURRENT_SETTINGS)取桌面基线→DAT_6fbc56b4/56b8/56bc（**BlizPlay 窗宽高来源闭合=桌面当前分辨率**）；候选**模式表 DAT_6fb66aa0 24 行×{w,h,bpp,freq} 实读**（800×600 与 640×480 × bpp{32,24,16} × freq{75,70,60,0 默认}）；EDX=偏好覆盖结构（bit0..3=逐字段覆盖位，[1]freq [2]bpp [3]w [4]h，对 E-0005 偏好域）；逐行 ChangeDisplaySettingsA(dm,6=CDS_TEST) 试探（最多 24 行）→成功行 ChangeDisplaySettingsA(dm,4=CDS_FULLSCREEN) 实切→DAT_6fbc56b4/8/c/0 写实际值；in_CL=0 分支=恢复默认桌面（重试循环+Sleep(50)）。FUN_6f0e9db0 以 (EDX=该结构,CL=1) 调入。
  - **gamma 公式汇编钉死**：`ramp[i]=(u16)(pow((i+tbl[i>>31])/255.0, 0.45454543828964233)×65535.0)`；tbl=0x6f9517c0 double[2]={0.0,0.0}（i=0..255 恒零修正）；指数≈1/2.2（原始位 `3fdd1745c0000000`）；**位巧合警示**：0x6f9517c0+0xc 处 u32 视角 0x41f00000 恰为 30.0f 位模式，实为 double[2]=2^32 高半——此路径与 E-0005 gamma=30 无关（偏好 gamma 运行时消费方未证，FUN_6f0e7910 嫌疑）。
  - **上游链**：FUN_6f0e7d10(主窗)←FUN_6f0e74e0(总装)；FUN_6f0e9db0(BlizPlay)←FUN_6f0e94f0←FUN_6f0e3210；FUN_6f0ebe20(GL ctx)←FUN_6f0e78b0。**FUN_6f0e65a0=帧调度**：帧计数 this[0x16]++、FUN_6f7712e0 时间源、viewport 表逆序统计 this[0x1a]、this+0xac 虚调用≤4 次（场景 pass）、FUN_6f0e5cf0/FUN_6f0e5b40 收尾（内部帧管线未开）。
- 适用范围：静态语义面（反编译+汇编+数据实读）；运行时行为与消息时序未证。
- 未决：FUN_6f0ea500（GL 初始状态=固定管线缺省面）；FUN_6f0e7910（gamma 恢复/应用与偏好 gamma=30 消费）；FUN_6f0e3210（引擎初始化上游）；FUN_6f0e74e0 调用方（输入回调 param_1 提供方=War3.exe 侧嫌疑）；wndproc this 布局逐字段（0x2f9 尺寸/0x160 态标志等）；0.45454543828964233 常量来源核对（≈1/2.2）；FUN_6f0ea020（BlizPlay wndproc）；消息循环拥有者（GetMessage/PeekMessage 调用点未定位）。

### E-0019 FDF 帧创建管线闭合：注册初始化/走查/断言簇分类（部分证据，2026-11-10 第三窗续三）

- 目标：Game.dll `e04d1716…7b09d0c3a`（热桥纯查询 + 本地分析，不新增桥目标）。**命名注记**：raw/job 前缀 `e17`（投递时先起名）；登记时 E-0017 已被占用、E-0018 为渲染窗待办书面预订，顺延为 E-0019。
- REA：`out-20261110044234-e17-consumers-nux3.json`（注册表头/默认槽/处理器哈希表 xref）、`out-20261110044251-e17-reginit-zbmf.json`（FUN_6f07a930 反编译+走查/默认消费者定位）；jobs `job-e17-*.json`。本地分析基于 E-0016 已入库的 93 函数伪代码（`evidence/summaries/e0015-framedef-handlers/`）。
- 解析：`evidence/summaries/e0018-fdf-pipeline.txt`（管线总图 + 23 分配包装全表）。
- 事实：**FUN_6f07a930 = 帧型注册初始化器**——遍历 0x6f956ee8 表 33 槽（32 型+默认）`Ordinal_590(类型名)` intern → 类型哈希表 **DAT_6fbb9094**（掩码 DAT_6fbb909c）查重，未命中 `FUN_6f07f6a0()` 注册 {hash→工厂}；FUN_6f066980 装载编排第一步即调它。**FUN_6f078c70**=注册表走查器、**FUN_6f07ac70**=默认工厂消费方（0x6f956ff8 槽）。**断言簇 93 函数分类**：23 个分配包装（FrameDef.cpp 行 48-133 全表：size 0x124-0x8fc→构造族 0x6f0a2xxx-0x6f0bbxxx；行 117 的 0x8fc=2300B 离群大对象）+ 70 个非分配（29 无调用叶子、20 调 0x6f091/92 帧方法族、含 E-0013 屏幕工厂链 FUN_6f0909c0——屏幕与帧工厂同编译单元）。**FDF 解析契约总图**（E-0007/10/14/16/19 合成）：.fdf→词法器（158 关键字 token）→关键字哈希分发→Frame 语句 intern 类型名→DAT_6fbb9094 查工厂→帧对象→属性处理器写入；INHERITS 模板 305 名闭包。
- 互证：DAT_6fbb8a98（处理器表）唯一引用即分发器 FUN_6f0655a0（读 +0x18），写侧运行时构造未定位（未决）；E-0017 CFrame 基类为构造族 0x6f0a-0x6f0b 的公共底座（其未决「链表消费方」即本条帧树装配处）。
- 适用范围：管线结构与注册链；逐 token 处理器语义仍未做。
- 未决：处理器注册函数族（token→处理器挂接）；32 工厂↔23 包装↔构造族三层逐对映射；INHERITS 应用算法（含 WITHCHILDREN 差异）；GLUE 变体注册路径；默认工厂语义；0x8fc 离群对象身份。

### E-0020 24 屏构造包装全表：类归属定案与构造基类分族（部分证据，2026-11-10 第四窗）

（命名注记：raw/job/parsers/summaries 文件名前缀 `e16` 为投递时先起名；登记时 E-0016/E-0017/E-0019 已被并行窗口占用（E-0019 为 FDF 管线）、E-0018 为渲染窗顺延预告号（避免连让），本条顺延为 E-0020。文件名按 spool 互查纪律不改。）

- 目标：同 E-0008（Game.dll `e04d1716…7b09d0c3a`；动前 sha256sum 复核一致；game127.snapshot 热桥，未动 open_binary）。
- REA：`evidence/raw/out-20261110043827-e16-ctors-6wyu.json`（sha256 `933b0ed7…d60daa2b5`；24 × procedure_pseudo_code 全部 ok，每记录 subject 摘要钉 Game.dll 摘要）；job `evidence/jobs/job-e16-ctors.json`（地址全表取自 E-0013 摘要，结果行序即枚举序）。
- 解析：`evidence/parsers/parse_e0016_ctors.py` v1 → `evidence/summaries/e0016-ctors.txt`（头部判读表 + 24 段伪代码全文）。
- 事实：**24/24 构造包装反编译成功，每包装直写本类双 vtable**（`*this` 与 `this[0x2d]`/+0xb4 同类双槽，与 E-0004b/E-0015 布局一致；Ghidra 已知类全覆盖，无未解析槽；屏幕基类 FUN_6f0a0b80=E-0017 定名 CFrame）。**闭合 E-0013 未决「17/18/21/22 实际类名」**：17=CQuickReplayDialog、18=CQuickReplayConfirmDialog、21=CTeamColorMenu、22=CLoadingPlayerSlot——各有独立 vftable；E-0013 的 .h 锚仅为分配点编译单元，类名以本表为准。**#23 层级精确化**：包装列 FUN_6f0a2c20 实为 **CSpriteFrame 基类构造**（三实参透传 FUN_6f0a0b80——工厂实参直达 CFrame 层；主/副槽同写 CSpriteFrame::vftable；+0x67=0x3f800000(1.0f)/+0x6a=0x3f000000(0.5f)/+0x6b=1 初值，+0x5a..0x5f 清零），CMinimapImage::vftable 派生覆写在构建器 FUN_6f2a4400 内联段（E-0013 观察成立，层级注记修正）。**构造基类分三族**：屏幕族（枚举 0-16、19、20、22）`FUN_6f0a0b80(this,0,0)`（CFrame）；对话框族（17/18）`FUN_6f0abdc0(this,0,0)`+0x5b..0x60 清零（体未取证）；第三族（21 TeamColorMenu）FUN_6f288a90（体未取证）。**公共尾组** {FUN_6f0998e0, FUN_6f318130, FUN_6f7c0290, FUN_6f7c0690}（E-0015 疑日志/追踪面）分布于枚举 2-16 十五屏：10 屏全四件，8/10/13/14 缺 FUN_6f7c0290，16 缺 FUN_6f0998e0/FUN_6f7c0690；19/20/22 无尾组（仅基类+vtable）；0/1 启动屏走独立面（E-0015 已详）。**屏特异面**：CampaignMenu（FUN_6f2a74f0）`Ordinal_578(buf,0x104,"%s_V%d","CampaignFile",DAT_6fb592f0)`=版本化战役档名格式化（0x104=MAX_PATH；DAT_6fb592f0=ROC/TFT 标志）+FUN_6f324ad0 音频查找（对 E-0008 描述符音频索引）+FUN_6f18ae80/6f18b1d0（E-0017 已证=文件系统全局/打开）+FUN_6f771125；ScoreScreen（FUN_6f2a8440）11 调用面（FUN_6f060920/6f0b50e0/6f2df630/6f2df7e0/6f2e02c0/6f2e0440/6f2e54e0）；Ordinal_401 内嵌子对象两处（MainMenu this[0x128]=FUN_6f2a67c0 0x28B；LocalMultiplayerLoad FUN_6f1bb0f0）；CustomCampaignMenu 附 FUN_6f2a57f0。
- 互证：枚举 0/1/2 与 E-0015 三屏独立反编译复现一致（Title "Warcraft III" 窗口标题注册、MainMenu bnserver-WAR3.ini/realms.ini 面、调用集全同）；E-0013 全表地址/对象大小逐行对齐；FUN_6f324ad0 与 E-0008 音频表一致；CampaignMenu 的 FUN_6f18ae80/6f18b1d0 与 E-0017 INI 链两端互证。
- 适用范围：静态构造序、类归属与调用面清单；被调函数语义未展开。
- 未决：FUN_6f0abdc0 对话框基类与 FUN_6f288a90 第三族构造体；尾组四函数语义；ScoreScreen 11 面逐个；CampaignMenu 战役档名消费方；CMainMenu this[0x128] 子对象语义（接 E-0015 未决）；#19-#23 音频索引 -1 五屏创建路径差异（对 E-0013 未决）。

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

### E-0021 CLayer 基类 + AUGATEWAY 解析器定案 + realms/bnserver 档内实况（部分证据，2026-11-10 第二窗 REA 桥线续三）

（命名注记：本条 raw/job/summary 文件名前缀 `e19` 为投递时按下一可用号 E-0019 起名；登记时 E-0019/20 已被并行窗占用，顺延为 E-0021。）

- 目标：同 E-0008（Game.dll `e04d1716…7b09d0c3a`；game127.snapshot 热桥）+ war3.mpq `0516a94a…4799c`（本地探针前 sha256 复核）。
- REA：`evidence/raw/out-20261110044355-e19a-base-ini2-o6hk.json`（sha256 `713483d0…`）、`out-20261110044449-e19b-inikeys-6aya.json`（`8078f428…`）；job `evidence/jobs/job-e19a-base-ini2.json`、`job-e19b-inikeys.json`。
- 解析：`evidence/parsers/parse_e19d_summary.py` v1 → `evidence/summaries/e0019-pseudo.txt`；`evidence/parsers/probe_e19c_realms.py` v1（复用 E-0006/7 解密链按名抽取）→ `evidence/summaries/e0019-realms.txt`。
- 事实：**FUN_6f097050 = CLayer 构造**（E-0017 未决闭合）——先调 `FUN_6f055c90`（更深一层）再设 `CLayer::vftable`；**继承链定案 FUN_6f055c90 基 → CLayer → CFrame → 屏幕类**；+0x18/+0x78 又两个侵入式链表头、+0x44/+0x68 自指树指针、构造实参存 +0x24/+0xa8、父对象 `+0xb0&3` 标志位组装 +0xb0 标志域、尾调 `FUN_6f09d2b0(父,1,1)` 挂接。**FUN_6f2f0560 = AUGATEWAY 列表解析器**——`1000 < VER` 版本门控（E-0017 的 0x3e9=1001 同源锚定）；`Ordinal_578("%d", 序号)` 从 1 递增迭代数字节名；每节读 ZONE(int)+ENU(str) 组 516B(0x81 u32) 缓冲→`FUN_6f2c63f0()` 分配对象整块复制；param_2 双分支（0=bnserver：写版本头+`FUN_6f2b6d90` 选择索引；1=realms：写 +0x18 起）。**常量五连定案**：`0x6f952fb0`="%d"、`0x6f9808c8`=**"VER"**、`0x6f9808e0`=**"ENU"**、`0x6f9808f4`=**"ZONE"**、`0x6fb89c64`=**`.?AUGATEWAY@@`（MSVC RTTI：struct AUGATEWAY，516B 网关结构类型名）**。**档内实况**（本地探针）：`BattleNet\bnserver-WAR3.ini` **存在于 war3.mpq**（hash 表命中）但压缩标记 **0x08=PKWARE explode**（E-0006 未决 explode 槽首个档内实例）；`realms.ini` **war3.mpq 无条目**（hash 直查未命中，非 listfile 缺失）——结合装载源标志推断 bnserver(0)=MPQ 域、realms(1)=外部文件系统域（推断，FUN_6f18b1d0 未逐参取证）。
- 互证：VER/ZONE/ENU/数字节名与 FUN_6f2f0560 消费点逐一对应；AUGATEWAY 与 516B 复制块吻合；CLayer 链表头与 E-0017 CFrame 0x52/0x55 同构。
- 适用范围：静态结构、解析调用序与档内存在性；explode 数据未解码。
- 未决：FUN_6f055c90 更深基类（CLayer 之上一层）；FUN_6f18b1d0 装载源逐参语义；AUGATEWAY 516B 内部字段布局（ENU 串落位）；explode 静态树转录（bnserver-WAR3.ini 内容解码的前置）；FUN_6f2b6d90 选择索引语义；realms.ini 外部域路径。

### E-0022 G1 渲染线收尾：GL 初始状态重放/设备释放/引擎初始化入口（部分证据，2026-11-10 渲染路径窗）

- 目标：同 E-0011（`e04d1716…7b09d0c3`，动前复核一致）。依赖 E-0012/E-0018。
- REA：`evidence/raw/out-20261110044901-e22-close-1tke.json`（sha256 `c05aa179…0b57c68`；3 反编译+1 callers）；job `evidence/jobs/job-e22-close.json`。
- 解析：`evidence/summaries/e0022-close-pseudo.txt`（伪码全文）。
- 事实：
  - **FUN_6f0ea500=GL 初始状态重放（从 this 持久结构→GL，固定管线缺省面全景）**：glLightModelfv(0xb53=GL_LIGHT_MODEL_AMBIENT, {this[0x500..0x503] 各字节×0.003921569(1/255), w=0x437f0000=255.0f})；**8 盏灯循环**（GL_LIGHT0+i，源数据 this+0x3ac 起步长 0x24）：GL_POSITION(0x1203)（方向型负向量归一化/点型 w=1.0）、GL_SPOT_DIRECTION(0x1202)、按 this 开关 glEnable/glDisable、GL_DIFFUSE(0x1200)/GL_SPECULAR(0x1201)（字节×强度×1/255）、GL_CONSTANT_ATTENUATION(0x1208)=this+0x4e8/GL_LINEAR_ATTENUATION(0x1209)=this+0x4ec、每灯 this+0x4c8 起置 1；雾：glFogi(0xb65=GL_FOG_MODE, 表[DAT_6fb66c60+this[0x4f0]×4])、glFogf(0xb63 DENSITY=this+0x4f4 / 0xb64 START=this+0x4f8 / 0xb62 END=this+0x4fc)、glFogfv(0xb66=GL_FOG_COLOR, this+0x500 同源 RGBA)；深度/呈现态（FUN_6f0ea2a0(n) 取态）：0xb50 使能、glDepthFunc(0x207=GL_LESS 或态修正)、glDepthMask(this+0x574)、0xb44=GL_CULL_FACE 使能、glDrawBuffer(0x404/态+0x405)；**缺省开列**：glEnable(0xb71)、glEnableClientState(0x8074=GL_VERTEX_ARRAY)、glTexGeni(0x2000 GL_S/0x2001 GL_T, 0x2500=GL_TEXTURE_GEN_MODE, 0x2402=GL_SPHERE_MAP)、glEnable(0xb57)、glColorMaterial(0x408, 0x1602=GL_AMBIENT_AND_DIFFUSE)、glEnable(0xc11)、glEnable(0x8037)；this+0x520=1；收尾 FUN_6f0e5270/FUN_6f0e54f0/FUN_6f0f0a90（纹理/矩阵初始化嫌疑）。**结论：this 结构即原版渲染状态的持久存储=状态模型层镜像原型**；字段偏移清单在案（0x3ac 灯源/0x4c8 灯使能/0x4e8-4ec 衰减/0x4f0-0x4fc 雾/0x500-0x503 环境 RGBA/0x504 呈现标志/0x520/0x574 DepthMask）。GL 常量语义高置信项已标（GL 1.1 公开规范值），生僻原值（0xb50/0xb60/0xb57/0xb71/0xc11/0x8037/0x404/0x405）留实现期对照 GL 头核对。
  - **FUN_6f0e7910=设备释放/恢复**：GL ctx≠0→FUN_6f0eb580()+FUN_6f0ebe10()+FUN_6f0ebe90()（释放三连）→this+0x580=0；HDC≠0→**SetDeviceGammaRamp(hdc, this+0x584)恢复原始 ramp**（偏移与 E-0018 总装 GetDeviceGammaRamp 存储精确对合 0x161×4=0x584）→ReleaseDC→this+0x57c=0。**偏好 gamma=30 消费方仍未证**（SetDeviceGammaRamp 其余调用方 FUN_6f0e7750/FUN_6f0e9720 嫌疑）。
  - **FUN_6f0e3210=引擎初始化总入口（BlizPlay 链顶层）**：Ordinal_289(0)（Storm 文件域打开，E-0006 语义）失败即 0；成功→FUN_6f0e3160()→FUN_6f0e3360(p1,p2,p3)→FUN_6f0e94f0(p1,p2,p3)（BlizPlay+设备链）→FUN_6f0e3050()→FUN_6f155290()→1。
  - **FUN_6f0e74e0 callers=空**：设备总装无静态调用方——经虚表/函数指针间接调用，需 xrefs 数据引用定位槽位（未决）。
- 第二轮收口（`out-20261110045040-job-8qct.json` sha256 `730720e0…ccbfc94`，内联 --calls；摘要 `evidence/summaries/e0022-tail-pseudo.txt`）：**xrefs 0x6f0e74e0→单一数据引用 0x6f95d96c**（.rdata 虚表槽位=总装被间接调用点）；**FUN_6f0e7750=运行时 gamma 设置（E-0005 偏好 gamma 消费方确认）**：this+0x9c 门控、|this+0xd8−param_1|<2.3841858e-7(FLT_EPSILON) 且非强制则跳过、FUN_6f0e50a0(param_1) 存值、ramp[i]=(u16)(pow(i/255.0, exp)×65535.0)（exp 参数被反编译器吞，与 BlizPlay 公式同构）、SetDeviceGammaRamp(this+0x57c)；FUN_6f0e9720=BlizPlay 退出恢复（SetDeviceGammaRamp(&DAT_6fbc56c8) 桌面原始 ramp）；FUN_6f0e5270=视口/裁剪栈初始化（5 层，this+0x52c 0x14 步长结构+this+0x538 0xc 步长取反结构）；FUN_6f0e54f0=视口脏检查重放（this[0x14b] 目标 vs this[0x14e] 当前，差异→虚表+4）。**G1 静态面全部闭合**。
- 适用范围：静态语义面；运行时时序与间接调用目标未证。
- 未决（第二轮后收窄）：0x6f95d96c 虚表整表结构与归属类；FUN_6f0e7750 的 param_1 换算源（偏好 gamma=30→参数映射，FUN_6f0e50a0/调用方）；FUN_6f0e50a0 体；GL 生僻常量对照（0xb50/0xb60/0xb57/0xb71/0xc11/0x8037/0x404/0x405）；FUN_6f0e3160/3050/155290（初始化链其余环节）；消息循环拥有者（GetMessage/PeekMessage 调用点）；视口栈 5 层语义与 0x14/0xc 结构布局。

### E-0023 FDF 结构解析器实现（Rust）与语料词法新证（实现待验→已验证，2026-11-10 第三窗续四）

- 目标：E-0010 66 档语料 + E-0014/16/19 结构契约。纯本地实现与语料验证，无新 REA。
- **语料词法新证**（本轮扫描）：①**行纪律**——一语句占一行；1031 处「逗号后标识符」全部在同一语句行内（SetPoint 锚点值为典型），行号即语句边界判据；②zh-CN 本地化尾巴——3 行 WEB_WARNING*（GlobalStrings 725-727）值含**未转义内嵌引号**，其后的中文尾巴在 E-0010 归纳中被按标识符吸收（全角 ？等非 ASCII 标点被忽略），861 计数含此口径；③注释可含中文（GlobalStrings:82）。原版词法器对非 ASCII 字节的行为未取证（转移表未提取）。
- 实现：`crates/war3/src/fdf/{mod,lexer}.rs`——词法（引号感知注释/BOM/转义对保留/非 ASCII 字母入标识符/非 ASCII 标点跳过）+ AST（Stmt/FrameDecl/ElementDecl/Entry/Layer/StringList）+ 递归下降（值列表以**行号终止**；顶层/嵌套 Frame/Texture/String/Layer/属性旗标）。属性值一律字面保留（语义未取证不解释，E-0019 未决）。
- 验证：`crates/war3/tests/fdf_e0010.rs`——66 档全量解析 0 错 + E-0010 计数锚全中：IncludeFile 57、StringList 3 档/条目 861、顶层 Texture 7/String 17/Frame 281（=128+模板档 153）、帧型 23 型逐型 ≥ 语料直方图（TEXT 616…SIMPLECHECKBOX 1）、模板闭包 定义 305/引用 164/未闭合 0；DialogWar3 实文抽样锚。`./war3rs.ps1 test` 全绿（17 项）、`build` release 绿。
- 适用范围：结构层解析（语料等价）；与 Game.dll 原解析器的全等价待处理器注册表/词法转移表取证。
- 未决：值语义（1179 属性逐名）；处理器注册表（语句边界在原版由处理器存在性决定，本实现以行纪律等价之）；INHERITS 应用算法；GLUE 变体注册路径。
### E-0024 INHERITS 语料约束三则（AST 精确测定，已验证，2026-11-10 第三窗续五）

- 目标：E-0010/0023 语料 AST（66 档），纯本地测定，无新 REA。
- 事实（`crates/war3/tests/fdf_inherits_e0024.rs` 全量断言，零违例）：
  ①**同类继承**——宿主声明形态与目标模板声明形态一致（Frame←Frame 模板、String←String、Texture←Texture），1278 处引用全量零跨类；
  ②**WITHCHILDREN 仅 Frame 宿主**（388/1278）；
  ③宿主分布 Frame 1211 / String 55 / Texture 12；引用总次数 1278（E-0010 的 164 为去重名数）；模板定义面 305 名（前向引用合法——跨文件先用后定义，两遍解析测定）。
- 适用范围：语料约束（war3.mpq zh-CN 1.27 基准）；原版施加算法（属性拷贝集/子帧克隆语义/WITHCHILDREN 差异）仍未取证。
- 过程注记：本轮曾投 REA job 取 Game.dll INHERITS 施加器（job-e24-inherits.json），撞并行窗口 Storm.dll 会话（桥冷被其占用），产出错靶作废未入库；Game.dll 侧证据待桥空后重投。
- 未决：INHERITS 施加算法 REA（FUN_6f07f6a0 注册 API/FUN_6f06aef0·6f06b030 模板查找）；WC 的子帧克隆语义；跨类继承在原版是否被拒绝（语料零例不能证禁止）。


### E-0025 PKWARE explode 解码器转录 + bnserver-WAR3.ini 解码定案（部分证据，2026-11-10 第二窗 REA 桥线续四，Storm 桥）

（命名注记：本条 raw/job/summary 文件名前缀 `e22` 为投递时按下一可用号 E-0022 起名；登记时 E-0022/23/24 已被并行窗占用，顺延为 E-0025。）

- 目标：`Storm.dll` sha256 `f8f519cf…7d408e63eb`（动前 sha256sum 复核一致；storm127.snapshot 热桥）+ war3.mpq `0516a94a…4799c`。
- REA：`evidence/raw/out-20261110045010-e22a-explode3-eive.json`（sha256 `b986ff9d…`：d60 槽位表 512B+FUN_15001c60/15001d60/15001f10 伪码）、`out-20261110045148-e22b-bitreader-vz8i.json`（`65bc7741…`：FUN_15001f90 位读取器）；前置依 E-0006 `out-…e6-explode{,2}`（入口 FUN_15001ae0/建表 FUN_15002020/15002060/表数据 6 段）；job `evidence/jobs/job-e22{a,b}-*.json`。
- 解析：`evidence/parsers/probe_e22c_explode.py` v1（解码器全转录 + bnserver 抽取）→ `evidence/summaries/e0022-explode.txt`。
- 事实：**explode 全链转录并真档验证**——位读取器 FUN_15001f90（**LSB-first**：buf 右移消费、补字节 `(b<<8)|buf`、单读 ≤8bit）；建表 FUN_15002020（**i 倒序** canonical：`fast[slot]=i; slot+=1<<len` 填满 0x100）；字面三层表 FUN_15002060（len<9→L1；slot&0xff==0→长码表 LL(len-8)；slot&0x3f==0→L3(len-6,7bit 窗)否则 L2(len-4,8bit 窗)）；**消费侧关键时序=窗取值（读前 bitbuf）→getbits 消费**（判别位 buf&1、模式 0 字面 buf&0xff、距离低位 mask&buf、L3/L2 读后窗 0x7f/0xff 含残余位）；读符号 FUN_15001d60（1bit 判别：0=字面(模式 0=8bit 裸/模式 1=三层)；1=匹配：dist_fast 窗查→读 c40 位→c10[ds]≠0 窗取 extra 读 c10 位→**sym=c20[ds]+extra+0x100**，c20=基础长度 u16 表(0..262)，EOF 码=ds15+extra255→sym0x305）；距离 FUN_15001f10（main_fast 窗查→读 b90 位；len==2 走 2bit 短距否则 `ms<<pow|mask&buf` 读 pow 位，+1）；主循环 FUN_15001c60（字典环 0x30/输出窗 0x1030、out_pos>0x1fff 时 write 0x1000+环回拷、EOF>0x304 终 flush）。**bnserver-WAR3.ini 解码 PASS**（200B 载荷→357B 逐字节等长，sha256 `e42d9824…`）：内容 `[Server List Version] VER=1001`；`[Server Gateways] 1=uswest.battle.net/2=useast/3=asia/4=europe`；四服务器节 ZONE=8/6/-9/-1 + ENU=Lordaeron (U.S. West)/Azeroth (U.S. East)/Kalimdor (Asia)/Northrend (Europe)——**E-0021 的 VER/ZONE/ENU/数字键名/struct AUGATEWAY 全部实体印证**（1000<VER 门控即 VER=1001；"%d" 键名即网关序号）。
- 互证：解码长度 357B 与 block 表实长一致；键集 {VER,ZONE,ENU,1..4} 与 FUN_6f2f0560 消费面逐一对应；c20 基础表(0,1,2,…,262)与 PKWARE 长度域上界 514(262+255+2) 自洽。
- 适用范围：静态算法转录与单档解码验证。
- 实现：`crates/war3/src/mpq/explode.rs`（表常量自 raw 程序化生成 + 解码器转录，与探针双实现对照）；`mod.rs` read_file 标记分发加 0x08 分支（0x01/0x40/0x80 仍显式报错）；测试 `crates/war3/tests/mpq_e0025.rs`（bnserver 357B + 明文 sha256 `e42d9824…` + VER/ZONE/ENU 内容锚）+ `mpq::explode` 单测 2 项（canonical 建表/头校验）。
- 验证：`./war3rs.ps1 test` 全绿（19 项，含 bnserver_explode_roundtrip）；`build` release 绿。
- 未决：FUN_15002060 的 slot 溢出防呆语义（slot>>8 ≥0x100 时 LL 死循环边界，真档未触发）；explode 载荷 >0x800 多缓冲 read 回调路径（探针与产品均为整块输入）；bnserver 装载域推断（FUN_6f18b1d0 逐参）仍开放。

### E-0026 装载源双分支定案 + ProfileInternal::PROFILE 系统（部分证据，2026-11-10 第二窗 REA 桥线续五）

- 目标：同 E-0008（Game.dll `e04d1716…7b09d0c3a`；game127.snapshot 热桥）。
- REA：`evidence/raw/out-20261110061047-e26a-loadsrc-4biz.json`（sha256 `ea9bf485…`）、`out-20261110061121-e26b-src2-qexh.json`（`f30059d5…`）；job `evidence/jobs/job-e26a-loadsrc.json`、`job-e26b-src2.json`。
- 解析：`evidence/parsers/parse_e26c_loadsrc.py` v1 → `evidence/summaries/e0026-loadsrc.txt`（五函数伪码全文）。
- 事实：**FUN_6f18ae80 = ProfileInternal::PROFILE 构造**（E-0017 "文件系统全局" 定案）——`Ordinal_401(0x3c,"HPROFILE",…)` 60B 单例；`*p=ProfileInternal::PROFILE::vftable`；`p[2]=TAllocatorHashTable<ProfileInternal::SECTION,HASHKEY_CONSTSTRI,128>::vftable`（**节哈希表：SECTION 按常量串键、128 桶**，侵入式链表头同 E-0017/21 形态）——INI/Profile 系统根对象，命名空间 **ProfileInternal** 新归属。**FUN_6f18b1d0=纯尾调 FUN_6f1899f0=装载域选择**（E-0021 未决闭合）：路径经 `Ordinal_501`（**=strncpy 族新序号**）拷入 260B 栈缓冲 + `_ismbcspace` 倒扫裁尾空白，随后 **param_1 双分支**——**0（bnserver）→ `FUN_6f048c10(&h,1)` 内部句柄族打开 / `FUN_6f049800()` 关闭**；**非 0（realms）→ `Ordinal_281(0,名,&h2,&h,1,1,0)` / `Ordinal_280(h2)`——新序号对 281 开/280 关，经 Storm.dll 文件系统**（与 E-0003 "Allow Local Files" 本地目录覆盖机制同面；realms.ini 走 Storm 打开而 war3.mpq 内无此文件=本地目录命中面，推断待 281 反编译钉死）。两分支共同经 `FUN_6f1897f0(h)` 灌入 PROFILE。**FUN_6f18afb0=字符串键读取薄包装**：`FUN_6f1897b0(节,序)` 查值 → `Ordinal_501` 拷贝；FUN_6f1897b0 为**链表步进查找**（+0x1c 链走 param_2 步取 +0x18 值，非哈希直查）。
- 互证：bnserver 载荷在 war3.mpq（E-0021/25 hash 命中）而装载走内部句柄族=MPQ 域自洽；realms.ini 档内无（E-0021）+ 走 Storm 281 打开=外部域推断闭环；AUGATEWAY 消费面（E-0021 VER/ZONE/ENU）与 PROFILE 节哈希结构吻合。
- 适用范围：静态结构与调用序；281/280 序号语义与 FUN_6f048c10 打开域未逐参反编译。
- 未决：Ordinal_281/280 逐参数语义（Storm 侧，装载域最终钉死）；FUN_6f048c10/FUN_6f049800 句柄族；FUN_6f1897f0 解析主体（文件内容→节/键哈希表填充）；FUN_6f1891f0（键查找底座）；PROFILE 持久化写侧。

### E-0027 INHERITS 施加链定案：类型位硬拒 + 每类型虚分发表（部分证据，2026-11-10 第三窗续六）

- 目标：Game.dll `e04d1716…`（open_binary+game127.snapshot 恢复，动前哈希校验）。**命名注记**：raw/job 前缀 `e26`；登记时 E-0025/26 已被并行窗口占用，顺延为 E-0027。
- REA：6 个 out（`evidence/raw/out-2026111006{0023,1048,1110,1130,1148,1207}-e26-inherits{,2..6}-*.json`；jobs `job-e26-*.json`，含上轮撞 Storm 会话作废后重投的 `job-e24-inherits.json` 前身）。
- 解析：`evidence/summaries/e0026-inherits-apply.txt`。
- 事实：**FUN_6f07aae0 = INHERITS 施加入口**——FUN_6f06aef0 按名查帧（失败走父链 +0x44 兄弟×+0xc 子兜底，再失败报 "cannot find frame %s for %s to inherit from"）；**类型相容硬检查**：`(目标+0x48 位掩码) & (1<<((目标+0x2c 类型位)&0x1f))`，不命中报 **"conflicting types"** ——E-0024 约束①（同类继承零违例）获代码级证实为硬拒绝。**施加体 = 每类型虚分发表**：FUN_6f072f00 仅 `PTR_FUN_6fb66028[帧类型id]()`，表 33 槽全读（0x6f06e990/0x6f06ea10/0x6f0801xx…0x6f08e5c0，槽 33=0x1bf 终哨）——每帧类型各有继承施加实现。**处理器表实体** = `TSHashTable<HANDLERHASH,HASHKEY_NONE>`（vftable@0x6fbb8a7c，FUN_6f943310=析构）；插入不经对象直址（注册点未枚举）。**FUN_6f07f6a0**=帧型名注册 API（intern→DAT_6fbb9094 哈希，0x24B 节点 {hash, +0x1c 工厂, +0x20 名}，与 E-0019 读法闭环）；FUN_6f06aef0/6f06b030=帧/串查找（+0x1c 表/+0x24 掩码/strcmp 复核）；FUN_6f096ac0=串模板取值（+0x1c）。
- 互证：类型位掩码机制与 E-0016 注册序（0..31）对应；E-0024 ②③（WC 仅 Frame）待 33 施加函数体证实。
- 适用范围：施加链结构与判据；每类型属性拷贝集未展开。
- 未决：33 个每类型施加函数体（含 WITHCHILDREN 子帧克隆语义=388 处引用的算法）；+0x48 位掩码初始化规则（可继承集合构造）；处理器表插入点枚举；FUN_6f07b180 节点分配。

### E-0028 CPreferencesWar3 静态偏好表产品化 + PE 段表换算基建（实现待验→已验证，2026-11-10 第五窗本地实现线，无 REA）

（命名注记：新建测试初名 `prefs_e0027.rs`（按投递时尾号起名）；登记时 E-0027 已被第三窗 INHERITS 线占用，顺延为 E-0028，测试随之更名 `prefs_e0028.rs`。无 spool 产物，不涉 raw/job 交叉文件名纪律。）

（勘误，E-0032：本条的 `p2 名称链` 结论被代码级推翻——名称由 `0x6f950dc8 + 16*id` **直索引**取得，链只是按 `0x6f950dd0` 取基址（偏 +8）的补偿；由此子键索引整体错位一项（Video 23 项、末项属 `\Misc`）。`prefs.rs` 与 `tests/prefs_e0028.rs` 已按 E-0032 订正。）

- 目标：`Game.dll` sha256 `e04d1716…7b09d0c3a`（测试内置长度 + 哈希断言，每次运行自动复核）。纯本地实现与真档回归：无 REA job，不占共享桥。
- 证据依赖：E-0005（读取器 FUN_6f023ed0：域 `0..0x4e`=79 项、未命中以 `atol(默认值串)` 取值后回存、176 调用点）、E-0009（表 79×16 布局与三处字段修正、子键指针数组、blob 形状、名称链"顺序假设+锚点验证"）、E-0001/E-0010（PE 面：i386、image base 0x6f000000、6 段）。
- 实现：
  - `crates/war3/src/pe.rs`——PE32 头/段表解析 + `rva_to_offset`（逐段换算；未初始化尾部返回 `None`，不做零填充）、`read`/`read_u32`/`read_i32`/`cstr`/`va_to_rva`。PE32+、非 i386、越界均显式报错。此基建替代各线"每窗一份一次性 python 探针读 `.rdata` 表"的做法，后续描述符表/音频表/关键字表可直接复用。
  - `crates/war3/src/prefs.rs`——`PreferencesTable::parse(&PeImage)`：读 79×16 表项 `{i32 f0, u32 p1, u32 p2, i32 f3}`；4 字节对齐串池扫描（终止判据同 E-0009：空串或非可打印 ASCII）；子键指针数组（6 项，元素 1..5 须落在串池串起点）；**p2 名称链落地校验**（每环须精确落在串池串起点、严格递增、名称非空且唯一）。对外 `SubKey`（6 族）、`PrefEntry{name, default_value, field0, field3, subkey}`、`atol`（C 语义 = E-0005 数值读取路径）、`default_of`、`shape`（串池起止 RVA/串数/8 对齐数）。
- 验证：`cargo test --workspace` 全绿 **27 项**（新增 `tests/prefs_e0028.rs` 6 项）；`cargo build --workspace --release` 绿。
  - 身份：长度 13,187,048 + sha256 与基准身份表一致。
  - PE：image base 0x6f000000；`.rdata` VA 0x94e000 / raw 0x94d400 / delta 0xc00；表 RVA→文件偏移 0x9501d0、blob→0x9506c0。
  - 表：79 项名称逐项等于 E-0009 §正文顺序；六锚（reswidth=800/resheight=600/colordepth=16/adapter=0/refreshrate=75/gamma=30）+ 逐项抽样（maxfps=200、provider=2、gamespeed=3、netgameport=6112、ammrace=32、schedrace=32、userbnet=""）；f0=1 恰 12 项且默认值全为空串；f3 直方图 `0:22/1:15/2:26/3:2/4:7/5:6` + 末项 `28517:1`；子键分组边界逐项命中（Video #0–21、Sound #22–36、Gameplay #37–62、String #63–64、Map #65–70、Misc #71–77、末项无归属）。
  - blob：区间 `[0x9512c0, 0x95170c)` = 0x44c 字节、99 串、其中 52 串 8 对齐、非空去重默认值 15 个、全 4 对齐。
- 互证（本刀主要判据）：Rust 实现与 `probe_e0009_prefs.py` v1 为**两份独立实现**，在 79 名称 / 99 串 / 0x44c / 52 八对齐 / f3 直方图 / 六锚 / 去重数 七项上完全一致——E-0009 的单探针结论获产品代码侧独立复现。
- 适用范围：静态表读取（名称、默认值串、子键索引、字段原值）。**不构成名称↔id 映射的代码级证实**：E-0009 未决 2（p2/f3 消费方代码）仍开放；两份实现同规则只排除转录错误，不排除同源假设错误。
- 未决：名称链代码级证实（p2 消费方 = 注册表读路径）；**字符串型偏好读取路径**——f0=1 共 12 项，`default_of` 对空串走 atol 得 0，是否原版行为未知，调用方须按 `field0` 自行判别（本实现不作隐式区分）；写侧路径；f0 语义；末项槽位被 `"\Video"` 常量占用的成因（沿 E-0009）。
- 工具注记（**2026-11-10 已修**，第七窗零桥线，见 E-0041 提交说明）：`./war3rs.ps1 test` 曾在 PowerShell 5.1 下冷编译即中止——脚本 `$ErrorActionPreference='Stop'` 把 cargo 的 stderr（"Compiling …"）当终止错误，本轮只能以 `cargo test --workspace` 替代取输出。修法：原生调用期间置 `'Continue'` 并先解析 `cargo` 路径（缺失则退出 127），成败一律由 `$LASTEXITCODE` 判定——不吞错、不改退出码。修后实测：`test` 全量跑到 `ok` 且 `EXIT=0`；`package` 仍拒绝出包且 `PACKAGE_EXIT=1`。

### E-0029 CGlueMgr 屏幕描述符表 + GlueScreen 音频槽表产品化（实现待验→已验证，2026-11-10 第五窗本地实现线，无 REA）

- 目标：`Game.dll` sha256 `e04d1716…7b09d0c3a`（测试内置哈希断言）。纯本地实现与真档回归：无 REA job，不占共享桥。
- 证据依赖：E-0008（描述符表 `0x6fb69040` = 24 项 ×12B `{标题串VA, 构建函数VA, 音频索引}`；音频槽表 `0x6f97b980` = 17 对 `{音乐名, 背景循环帧名}` 经描述符 +8 索引；`"%s_V%d"` 版本化）、E-0020（24 屏构造包装族地址范围）、E-0028（`pe` 段表换算基建）。
- 实现：`crates/war3/src/glue.rs`——`Screens::parse(&PeImage)` 读 24 项描述符（标题串经 VA→RVA 取 cstr）与 17 对音频槽；对外 `descriptor` / `descriptor_by_title` / `audio_for` / `main_screen_count` / `audio_slots`；`AudioSlot{music, loop_frame}` **区分 NULL 指针与空串常量**（槽 0 音乐为 NULL，`0x6f950d90` 为空串）；`versioned_name(base, version)` 实现 `"%s_V%d"`，`version` 原样透传 `DAT_6fb592f0`，不替调用方解释 ROC/TFT。
- 验证：`cargo test --workspace` 全绿 **32 项**（新增 `tests/glue_e0029.rs` 5 项）；`cargo build --workspace --release` 绿。
  - 24 行逐行命中：标题 / 构建函数 VA / 音频索引三项全等 E-0008c 表（含 17..23 音频 -1）。
  - 构建函数全部落在 0x6f2a2000–0x6f2a5000 构建器族（对 E-0008 未决"24 个构建函数族"做静态范围约束）。
  - 17 槽逐槽命中：A∈{NULL, "", GlueMusic, ChatMusic}、B∈{"", GlueScreenLoop, GlueScreenBnetLoop}；屏 2→GlueMusic+GlueScreenLoop、屏 16→ChatMusic+GlueScreenBnetLoop 解析闭环。
  - 音频 -1 的屏与越界枚举，`audio_for` 均 `None` 且不 panic。
- 互证：python 侧（`parse_e8_screenenum.py` / `probe_e8d_screentitles.py`）与 Rust 侧两份独立路径同值；**17 对音频槽恰好止于 `0x6f97ba08`（内联 FDF 帧名池起点）**，即 17×8=136B 恰填满 `[0x6f97b980, 0x6f97ba08)`——该边界由 Rust 侧结构解析独立复现，反向印证 17 对与基址 0x6f97b980 的切分正确。
- 适用范围：静态表读取 + 屏→音频槽的静态索引。不含运行时行为。
- 未决：`SetScreen`（FUN_6f2e6520）状态机与切换副作用；24 个构建函数被调语义与类映射；音乐/循环帧查找与播放（FUN_6f324ad0/6f33b540/6f2afb60）；槽 0 音乐 NULL 与空串常量在消费侧的语义差异；17..23 五屏构建路径差异（E-0013/E-0020 音频 -1 族）。

### E-0030 帧类型→工厂注册表产品化 + 派生类型表发现（实现待验→已验证，2026-11-10 第五窗本地实现线，无 REA）

- 目标：`Game.dll` sha256 `e04d1716…7b09d0c3a`（测试内置哈希断言）。纯本地实现与真档回归：无 REA job，不占共享桥。
- 证据依赖：E-0016（主表 `0x6f956ee8` 逐行、终哨/默认槽、类型串三池）、E-0019（`FUN_6f07a930` 走表注册、`FUN_6f07ac70` 消费默认槽）、E-0009（语料 23 帧型分布）、E-0028（`pe` 段表换算基建）。
- **计数勘误（本条定案）**：E-0016 正文「32 条/32 型」应为 **33 条**——其自身逐行清单即 33 行，地址自 `0x6f956ee8` 步进 8 至 `0x6f956fe8` 亦为 33 槽；Rust 走表至 NULL 终哨得 33，独立 python 转储同值。属笔误，注册面全集是 33 型。
- 实现：`crates/war3/src/frametype.rs`——`FrameTypes::parse(&PeImage)`：主表走到 NULL 名称终哨（33 项 `{名, 工厂}`，表序即注册序），终哨第二字段与默认槽首字段分别保留（`terminator_value` / `default_factory_va`）；另读**派生表** `0x6f9517e8` 共 7 条 16B `{派生名, 基名, 工厂, 末字段}`，以「首字段不再是可读类型名串」为边界（表尾 `0x6f951858` 起为浮点 π，其值小于 image base，天然判为表尾），并对 7 条强制**基名必落主表**的解析期自校。对外 `types` / `derived` / `derived_count` / `get` / `resolve` / `terminator_value` / `default_factory_va`；`Resolved::{Direct, Derived}`。
- 新事实（本条首证）：
  - **派生表数据面**（对应 E-0016 未决「GLUE 变体注册路径」）：GLUEBUTTON←BUTTON、GLUETEXTBUTTON←TEXTBUTTON、GLUECHECKBOX←CHECKBOX、GLUEPOPUPMENU←POPUPMENU、GLUEEDITBOX←EDITBOX、SLASHCHATBOX←EDITBOX、TIMERTEXT←TEXT；工厂 `0x6f025e00-0x6f026110`，与主表工厂区 `0x6f076820-0x6f077830` **完全异区**。
  - 故 E-0016「GLUE 前缀 7 变体」**计数 7 正确、命名不准**：仅 5 条为 `GLUE`+基名，另 2 条（SLASHCHATBOX / TIMERTEXT）无 GLUE 前缀。
  - **串池结构自证**：33 项名串分布 = 通用池 26（`0x6f957d38`-`0x6f957e48`）+ GLUE 区 6（`0x6f951868`-`0x6f9518f4`）+ 散点 1（SCROLL@`0x6f956ba8`）；GLUE 区那 6 串恰为派生表基名去重集 {BUTTON, CHECKBOX, EDITBOX, POPUPMENU, TEXT, TEXTBUTTON}——**两表共用同一批串**。5 条 GLUE 记录的名串与基名串在池里成对紧邻（`align4(名地址+名长+1)` 相接），SLASHCHATBOX 直指上方已有 EDITBOX（`0x6f9518d0`）。
- 验证：`cargo test --workspace` 全绿 **39 项**（新增 `tests/frametype_e0030.rs` 7 项）；`cargo build --workspace --release` 绿。
  - 33 行逐行命中（名称 / 工厂 / 注册序 / 槽地址）。
  - 表尾原始布局：`0x6f956ff0={NULL,0x189}`、`0x6f956ff8={0x6f073bc0,0}`、`0x6f957000={0,0}`；`33×8` 使末项与终哨首尾相接。
  - 7 条派生逐行命中（名 / 基名 / 工厂 / 末字段恒 0 / 槽地址 / 名串地址 / 基名串地址）。
  - **语料 23 型全解析：20 主表 + 3 派生**（GLUETEXTBUTTON / GLUECHECKBOX / GLUEBUTTON）——语料取自 war3.mpq（E-0007）、注册表取自 Game.dll，两次独立抽取在此闭环；此前这 3 个 GLUE 名在主表内查不到，现由派生表补齐，是「静态表读法正确」最硬的第三方约束。
- 互证：Rust 与 python 只读转储（本条现场，未入库）两份独立路径同值；派生表基名字段与主表名集合的关系由 Rust 解析期强制校验——若字段顺序读错，7 条必然全部落空报错，不会静默通过。
- 适用范围：静态表读取 + 名称→工厂解析。不含运行时行为。
- 未决：派生表**消费路径**（是否即 GLUE 变体注册入口、`FUN_6f07a930` 是否走它）未取证；终哨第二字段 `0x189`(393) 语义；派生记录末字段语义（本档恒 0）；类型名大小写折叠（`Ordinal_590` intern 侧，语料全大写故未触发）；工厂被调语义与构造体；默认槽兜底触发条件（`FUN_6f07ac70`）；表后 `0x6f957008` 起另有一结构（`0x117-0x189` 量级整数与代码指针成对、间以 `{0,0}`，形态未明）。

### E-0031 MSVC RTTI/vtable 读取基建 + CGlueMgr/CAdManager 表归属定案（实现待验→已验证，2026-11-10 第五窗本地实现线，无 REA）

- 目标：`Game.dll` sha256 `e04d1716…7b09d0c3a`（测试内置哈希断言）。纯本地实现与真档回归：无 REA job，不占共享桥。
- 证据依赖：E-0002（RTTI 类名全表，Ghidra 侧独立抽取）、E-0004b（真 vtable 基址 `0x6f97c3f8`、构造汇编 `MOV [ESI],0x6f97c3f8` / `MOV [ESI+0xb4],0x6f97c4e0`、vt1/vt11/vt12 覆写锚）、本条现场只读转储。
- 实现：`crates/war3/src/rtti.rs`——`read_vtable(&PeImage, base_va)` 从基址逐槽读，遇非 `.text` 地址即表尾；表尾解析为 RTTI 定位器则填 `locator`，否则保留原值（本档 `0x6f97c508` 即此形态）。`read_locator` 读 `{signature, offset, cdOffset, td*, chd*}` 并取 TypeDescriptor `+8` 名；`demangle_class_name` 只认 `. ?AV/. ?AU + 纯标识符 + @@`，模板/嵌套/限定名返回 `None`（不做近似）；`is_code` 按 VA→RVA 换算后判 `.text`。
- 新事实：
  - `0x6f97c3f8` = **57 个代码槽** + 表尾 `0x6fa8018c` → COL `{sig 0, offset 0xb4, cd 0, td 0x6fb89eec `.?AVCGlueMgr@@`, chd 0x6fa80140（7 基类）}`。E-0004b 的 vt1=0x6f2adf70（标量析构）/vt11=0x6f2d8110（渲染覆写）/vt12=0x6f2d7e50 三锚在 57 槽体系下位置不变。
  - `0x6f97c4e0` = **9 个代码槽** + 表尾 `0x6fa801a0` → COL `{sig 0, offset 0, cd 0, td 0x6fb89f04 `.?AVCAdManager@@`, chd 0x6fa801b4（3 基类）}`。
  - `0x6f97c508` = 6 个代码指针，表尾 `0x6f97c520` 直接是 `d:\buildserver\…\source\glue\CDialogWar3.h` 串 → **无 RTTI 定位器**，故不能断定它是 vtable（也可能是静态回调表）。E-0004b 所说「邻接暴露 CAdManager.cpp 断言 0x6f2cf9b0」实为本表第 3 槽。
  - CAdManager 的 3 个基类 BCD `{0x6fa801d4, 0x6fa6b024, 0x6fa6afb8}` 中后两个同时出现在 CGlueMgr 的 7 基类表内 → CAdManager 属 CGlueMgr 基类层次。
- **勘误 E-0004b**：① `0x6f97c4e0` 的类归属为 **CAdManager**，不是「CGlueMgr 副 vtable」；② 主表槽数为 **57**（E-0004b 记「40+」，系扫描截断，其摘要只列到 vt[39]）；③ 摘要里「副表 16 槽」同样是扫描越界——vt[9] 即 COL，其后 vt[10..15] 已属下一张表。
- **`COL.offset` 不是对象布局判据（本条最重要的勘定）**：RTTI 侧 CGlueMgr 的 COL 写 `offset=0xb4`、CAdManager 写 `0`；构造函数侧 `[this+0]=0x6f97c3f8`（CGlueMgr 表）、`[this+0xb4]=0x6f97c4e0`（CAdManager 表）——两侧正好对调。CGlueMgr 层次含 7 基类（多继承/疑虚基），该字段只在某个最派生布局下成立。**布局一律以构造/使用点汇编为准**。测试把这条矛盾机器化（断言两侧取值相反），改任一侧都会红。
- 验证：`cargo test --workspace` 全绿 **45 项**（新增 `tests/rtti_e0031.rs` 6 项）；`cargo build --workspace --release` 绿。
  - 三张表槽数/表尾/COL 字段逐项命中；`0x6f97c508` 表尾串前缀 `d:\buildserver\`、后缀 `.h` 校验通过。
  - 类名互证：`CGlueMgr`/`CAdManager` 均在 E-0002 RTTI 全表内（Ghidra 抽取 vs 本实现 PE 解析，两条独立路径）。
  - 反修饰保守性：6 个模板/嵌套/非法样本全部 `None`，不产生伪类名。
- 适用范围：RTTI 与 vtable 静态结构读取。不含虚调用语义。
- 未决：`0x6f97c508` 六指针表身份（无 RTTI）；57 槽逐槽语义（仅 vt1/vt11/vt12 有覆写语义）；`COL.offset` 真实语义（虚基类 `vtordisp` 调整未取证）；`cdOffset` 与本档恒 0 的成因；CHD/BCD 逐字段（签名/属性/属性位）；`col_offset` 与 ctor 对调是否同源于虚继承。

### E-0032 偏好读写契约：表基址定案 + 值类型/选择器/注册表路径（契约闭合，2026-11-10）

- 目标：`Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（每轮投递前由 REA subject 复核一致）。
- REA：`evidence/raw/out-20261110064524-e32-prefs-tablex-4lbm.json`（sha256 `3c24042e…4625`；表基址/子键数组/空串常量 xref，2 条 pseudo_code 因参数名错返 isError——如实留档）、`out-20261110064554-e32-prefs-sites-n9vh.json`（`8182f97c…5b06`；9 处引用点 batch_decompile + 读侧 callees）、`out-20261110064724-e32-prefs-rw-7sdr.json`（`972c9ff4…dc76`；字符串读/两套缓存写/比较应用/写侧 xref）、`out-20261110064813-e32-prefs-callers-q5pm.json`（`847779b5…26c4`；写侧与装载侧入口反编译）；job 在 `evidence/jobs/job-e32-prefs-{tablex,sites,rw,callers}.json`；解析 `evidence/parsers/parse_e0032_prefs.py` v1 → `evidence/summaries/e0032-prefs-{sites,rw,callers}.txt`。
- **表基址定案：`0x6f950dc8`，79×16 `{+0 char* 名称; +4 int 子键索引; +8 int 值类型; +12 char* 默认值}`**。四字段各有独立解引用互证：名称 `(&PTR_s_reswidth_6f950dc8)[id*4]`、子键 `*(int*)(&DAT_6f950dcc + id*0x10)`（三处读写函数一致）、值类型 `((int)&DAT_6f950dd0 + 步进0x10)`（构造器统计 0/1 计数）、默认值 `(&PTR_DAT_6f950dd4)[id*4]`（读侧 atol 与字符串读共用）。四个式子相对同一基址分别是 +0/+4/+8/+12。
- **名称↔id 由「顺序假设+链式」升级为直索引**：第 i 项名称指针恒等于基址+16i 处的指针（79 项逐项比对通过），不存在独立的名称数组或链式推导；读侧注册表调用的第二个实参就是该指针。旧实现按 `0x6f950dd0` 取基址、用「前项第 3 字段」补偿才凑对名称，属偏移巧合。
- **勘误（E-0009/E-0028 订正）**：① 子键直方图实为 **23/15/26/2/7/6**（Video #0–#22、Sound #23–#37、Gameplay #38–#63、String #64–#65、Map #66–#71、Misc #72–#78），旧记 22/15/26/2/7/6 是基址错位一项所致；② 末项 `chatsupport` 子键索引 = **4（`\Misc`）**，不存在「末项槽位被 `\Video` 常量占用」（旧读到的 28517 是表尾内联字面 `"\Video"` 的首 4 字节）；③ 表尾 `0x6f9512b8` 是内联串 `"\Video"`（子键指针数组[0] 指向它），不是第 80 个表项结构体。
- **值类型（第 3 字段）= 0 整型 67 项 / 1 字符串型 12 项**，代码级三处二选一：构造器按两类项数分别分配两套缓存（数值桶 `this+0x44`/mask `this+0x4c`；字符串桶 `this+0x1c`/mask `this+0x24`）；读写分派；应用分派。
- 读侧数值 `FUN_6f023ed0(id,&out)`：`0x4e < id` → 0；缓存命中取节点 `+0x18`；未命中 `atol(默认值串)` → `FUN_6f025a70` 回存 → 返回该值（callees：`EXTERNAL:0x163`=atol、`0x6f025a70`）。
- 读侧字符串 `FUN_6f023e60(id,dst,size)`：`0x4e < id` → 0；缓存命中取节点 `+0x18` 起；未命中取**默认值串**（不查注册表）→ `FUN_6f025930` 回存；随后 `Ordinal_501(dst,src,size)` 整串拷贝，返回 1。**字符串型的注册表装载只发生在 `FUN_6f024bf0`**。
- 缓存写 `FUN_6f025a70(id,val)` / `FUN_6f025930(id,str)`：id 越界 → 0；字符串写对 `NULL` 源返回 0；节点由 `FUN_6f024890`/`FUN_6f0247f0` 分配，`+0` 存 id、`+0x18` 存值或串副本（拷贝上限 `0x1000`）。
- 注册表装载 `FUN_6f024bf0(id)`：`0x4f` 立即返回、`0x50` 循环 0..0x4e；键 = `Ordinal_501(buf,"Warcraft III",0x104)` + `Ordinal_503(buf, 子键名, 0x104)`；类型 0 → `Ordinal_423(key,值名,0,&int)` 成功则 `FUN_6f025a70` 回存；类型 1 → `Ordinal_422(key,值名,0,buf,0x1000)` 成功则 `FUN_6f025930` 回存。
- **注册表写侧 `FUN_6f025550(id)`**：同上键构造与哨兵；类型 0 → 先读缓存 `FUN_6f023ed0`，成功后 `Ordinal_426(key,值名,0,val)`；类型 1 → 先读缓存 `FUN_6f023e60`，成功后 `Ordinal_425(key,值名,0,str)`。写侧入口仅 3 处引用：`FUN_6f025550` 自递归（0x50 分支）、`FUN_6f029280`（`FUN_6f023e00()` + `FUN_6f025550(0x50)` + `FUN_6f023c60()`＝全量保存）、`FUN_6f29b260`（把当前运行态逐个 `FUN_6f025a70(id,值)` 灌入缓存后全量保存）。
- 比较/应用 `FUN_6f023240(id)`：类型 0 → `FUN_6f023ed0` + `FUN_6f023310(id,val)`；类型 1 → `FUN_6f023e60` + `FUN_6f023300`（**恒 `return 0`，无应用动作**）。应用分发 `FUN_6f023310` 仅对 id∈{5,6,8,9,0xa,0xb,0xc,0xe,0xf,0x15,0x16,0x18–0x1a,0x1b,0x1c,0x1d,0x1e–0x20,0x27,0x28,0x29,0x2a,0x2b,0x30,0x38,0x39,0x3f} 有分支，其余返回 0（无消费方）；`0x30` 恒 1。批量装载入口 `FUN_6f026df0`（逐个 `FUN_6f023240`）；另有 `FUN_6f38e650` 先读缓存再与实时值比对、仅差异项重载。
- 适用范围：Game.dll 静态表与上述函数的静态语义；不含调用时机、界面归属与运行时缓存状态机。
- 未决：① 序号族 `501/503`（串拷贝/拼接）与 `422/423/425/426`（读串/读整/写串/写整）的导出归属与实现未取证——本档只按调用形状记录参数与用途，不命名 API；② 缓存桶节点布局（桶项 0xc 字节、节点 `+0x18` 起值域）与扩容算法只到形状级；③ `FUN_6f023cc0`（构造键后读值即丢弃）用途不明；④ `FUN_6f38e650`/`FUN_6f29b260` 的触发时机（哪个界面或退出路径）；⑤ 字符串型应用恒 0 是「未实现」还是「本就无动作」，须 UI 面证据；⑥ `0x4f` 之外越界形参（>0x50）在写侧未见上界校验，行为留开。
- 实现：`crates/war3/src/prefs.rs` 按本档重写（基址 `0x950dc8`、四字段直索引、`ValueKind`、`Selector`、`SubKey::registry_key`、`PrefEntry::{registry_value_name,registry_key,default_int,default_text}`、`by_id`），并同步订正 `tests/prefs_e0028.rs`（子键直方图/分组边界/末项归属）；新增 `tests/prefs_e0032.rs` 6 项（直索引名称、值类型分布、选择器哨兵、注册表路径、默认值双路、目标身份）。
- 验证：`cargo test --workspace` **51 项全绿**（较 E-0031 的 45 项新增 6）；`cargo build --workspace --release` 绿。
### E-0033 PE 导入/导出面 + 序号归属定案 + Storm 注册表包装定位（已验证，2026-11-10 第五窗本地实现线，无 REA）

- 目标：`Game.dll` sha256 `e04d1716…7b09d0c3a`（13,187,048B）+ `Storm.dll` sha256 `f8f519cf…7d408e63eb`（334,312B，与 E-0006 同档）。本条**零桥**：全部由本地 PE 解析得出，不占共享桥，也不切换目标。
- 解析：`evidence/parsers/parse_e0033_imports.py` v1（自带 PE 头/段表/导入/导出解析与 `FF 15/FF 25` 槽扫描）→ `evidence/summaries/e0033-gamedll-imports.txt`（19 描述符/序号集合/导出）、`e0033-storm-ordinals.txt`（460 非空导出全表 + Reg* 归属）。两份摘要由脚本确定性重生成，无时间戳。
- **Game.dll 导入面**：19 个描述符、706 个符号 = 名称 565 + 序号 141；**序号导入只出现在 3 个 DLL**——Storm.dll 112、WS2_32.dll 26、ijl15.dll 3，其余 16 个全按名导入。逐 DLL 构成（名称数）：COMCTL32 13、WINMM 1、KERNEL32 129、COMDLG32 2、ADVAPI32 7、Storm 1、WININET 1、MSVCR120 94、MSVCP120 7、SHLWAPI 2、mss32 110、OPENGL32 50、IMM32 9、USER32 104、GDI32 25、SHELL32 7、ole32 3。
- **Game.dll 导出面：只有 `GameMain`**（Base=1、函数表 1、具名 1），入口 RVA `0x297d0` = VA `0x6f0297d0`，落在 `.text` 内。这是「War3.exe→Game.dll 加载链」的本地接口锚（此前只有「需切桥」的判断），但**导出名≠调用点**，启动器侧 `GetProcAddress` 取证仍未做。
- **Storm.dll 导出面**：image_base `0x15000000`、导出目录 RVA `0x45dc0`、**Base=101 / NumberOfFunctions=814 / NumberOfNames=54**，非空入口 **460**（E-0006 记「导出总数 460」实即此数；814 是函数表长度，两者不是同一口径，本条订正口径）、序号区间 101..914。具名 54 项全是 MSVC 修饰名（`?Open@SFile@@…`、`??0CDebugSCritSect@@…` 等），115 号段起为纯序号导出。
- **序号归属定案（闭合 E-0032 未决项）**：Game.dll 的 112 个 Storm 序号导入**全部**命中 Storm 导出表非空项，无一悬空。E-0032 涉及的四族入口：421=`0x15036480`、422=`0x150364d0`、423=`0x15036570`、424=`0x15036640`、425=`0x150366a0`、426=`0x15036700`；501=`0x1503a6c0`、502=`0x1503a9e0`、503=`0x1503ac60`；575=`0x1503b620`。**全部「仅序号」导出**（54 个具名里没有任何一个落在这些序号上），因此**不存在「序号→名字」的静态答案**，语义只能从调用点形状或内部结构推。
- **Storm 就是注册表包装层**：Storm.dll 自导入 ADVAPI32 的 11 个名字（10 个 `Reg*` + `GetUserNameA`）；`.text` 内 21 处 `call [slot]`（无尾跳形态）指向这 10 个 `Reg*` 槽，按导出区间归属后**只有 3 个导出直连**——**304**（`RegCloseKey/RegCreateKeyExA/RegDeleteKeyA/RegDeleteValueA/RegFlushKey/RegQueryValueExA/RegSetValueExA`）、**429**（`RegCloseKey/RegEnumKeyExA/RegOpenKeyExA`）、**430**（`RegCloseKey/RegOpenKeyExA/RegQueryInfoKeyA`）。304 是唯一带写侧（`RegSetValueExA`）与建键（`RegCreateKeyExA`）的总入口。
- **421–426 已按调用点形状分工（读取侧 / 写入侧成对）**：偏好四链的伪码实参形状（`e0032-prefs-sites.txt`）给出——`Ordinal_423(键,值名,0,&local_1110[4])` 只收 4 字节出参 = **读 DWORD**；`Ordinal_422(键,值名,0,local_110c[4096],0x1000)` = **读串**（cap 0x1000）；`Ordinal_426(键,值名,0,val)` = **写 DWORD**；`Ordinal_425(键,值名,0,str)` = **写串**；`Ordinal_421(键,子键,0x80,索引,名buf,尺寸buf[,&size])` 七参带索引与双向尺寸 = **值枚举**（E-0016/E-0017）。写侧两枚（425/426）与读侧两枚（422/423）严格按值类型 0/1 二选一，与 E-0032 的值类型字段完全一致。**424 无调用点证据，留空不猜**。结构侧六个函数体的 call 目标都落在导出 304 的区间 `0x359c0..0x36170` 与导出 465 区间内，即「304 之上的高层包装」，但内部走线未逐参证。
- **501/502/503/575 是纯计算形**：函数体内既无 IAT 槽引用也无字符串常量引用。501 在 E-0032 三处调用为 `(dst,"Warcraft III",0x104)` / `(dst,子键,0x104)` / `(dst,src,0x1000)`，与 503（E-0006 已证 `strncat`）、507（`strdup` 带分配器）同属 CRT 字符串族；501 的具体语义仍**候选**为有界串拷贝（无逐参证）。
- **落地为带类型序号表**：`crates/war3/src/storm.rs`——`StormRole`（`RegEnumerate`/`RegReadInt`/`RegReadString{cap}`/`RegWriteInt`/`RegWriteString`/`StrCopyN`/`StrConcat`/`StrDup`/`StrFormat`/`Unknown`）+ `PREFERENCES_ORDINALS`（10 项，逐项 `rva` 与 `evidence` 依据）+ `verify_against(&PeImage)`（换档即查表与导出表是否仍一致）。所有 `role` 都是**形状推断**，`Unknown` 明确留白。
- **注册表键常数（本地字符串面）**：Storm.dll 内 `Software\Battle.net\`（RVA 0x43e64）、`Software\Blizzard Entertainment\`（0x43e7c），均被 304/429/430 引用；`%s\%s` 拼装形式只出现在 429（子键枚举族）。Game.dll **另有直连 advapi32 的路径**（7 项：5 个 `Reg*` + `GetUserNameA` + `FreeSid`），因此「注册表只经 Storm」不成立。
- 验证：`cargo test --workspace` 全绿 **58 项**（新增 `tests/imports_e0033.rs` 7 项：身份双锚、19 描述符逐项构成、`GameMain` 单导出、Storm 导出形状 101/814/54/460、112 序号全解析且 10 个目标 RVA 逐项命中、`Reg*` 归属集合 {304,429,430} + 21 处命中无尾跳；序号表 10 项 RVA 与二进制一致、424 留 `Unknown`、表内序号均为 Game.dll 真实导入）；`cargo build --workspace --release` 绿。
- 适用范围：PE 静态结构（导入/导出/数据目录）与**字节模式**槽引用归属。不含转发导出语义、延迟导入、绑定后的 IAT 改写；421–426 的内部走线只是区间归属，不是逐参证。
- 未决：421–426 与 `SReg*` **具体名字**的逐一对齐（形状已分工，名字不可静态得到——54 个具名导出无一覆盖；需 Storm 侧反编译）；424 的用途；465/506/509 等被高频调用的非导出 helper 语义；304 内部 0x359c0..0x36170 之间的非导出函数划分；`Software\Blizzard Entertainment\` 之后的子键拼装方（Game.dll 侧构造点未逐参证）；War3.exe 侧对 `GameMain` 的 `GetProcAddress` 取证（需切桥目标或读 War3.exe 导入面）。

### E-0034 War3.exe → Game.dll 动态装载链（已验证，2026-11-10 第五窗本地实现线，零桥）

- 目标：`War3.exe` sha256 `487622df…2c7ee5e0f2`（514,536B，与 E-0001 同档）。本条**零桥**：全部由本地 PE 解析 + 自写长度精确解码器得出，不占共享桥、未切换目标。
- 解析：`evidence/parsers/parse_e0034_war3load.py` v1（自带 i386 最小子集解码器：遇未覆盖字节即报错，不猜）→ `evidence/summaries/e0034-war3-loadgame.txt`（159 行，确定性重生成、无时间戳）。摘要含：关键 IAT 槽、目标字符串完整串/其余出现、`.text` 引用点、逐指令反汇编（107 条）、**由解码流推导**的「字符串 push → 槽调用」成对事实、栈上 20 字节常量、全部条件跳转、自校验与调用方。
- **装载桩定案**：RVA `0x2280..0x23ea`，序 `55 8b ec 81 ec 94 00 00 00`，尾 `c2 10 00`（`ret 0x10` = 4 个栈参）。**唯一直接调用点 RVA `0x46d5`**（`E8 rel32` 目标 == 0x2280，全 `.text` 只此一处），位于以 `0x4469` 为序的函数体内；调用前压的四个实参含映像基址 `0x400000`，调用后紧接 `mov [0x46C214], eax`——**`GameMain` 的返回值存进全局 `0x46C214`**，桩以该值作返回值。
- **装载序（字符串与槽逐项对齐，都是唯一引用点）**：
  1. `push "blizzard.ax"(RVA 0x5c9f4) → call [KERNEL32!LoadLibraryA] @0x2359`；取到即 `push "DllRegisterServer"(0x5ca0c) → call [GetProcAddress] @0x236b → call eax @0x2375`，随后 `call [FreeLibrary] @0x2378`。取不到则 `je 0x237e` 跳过。
  2. `push "Game.dll"(0x5ca20) → call [LoadLibraryA] @0x2383`。
  3. `push "GameMain"(0x5ca4c) → call [GetProcAddress] @0x23aa`（句柄为 LoadLibraryA 返回值）。
  4. `call eax @0x23ca`——**这就是引擎入口的调用点**；返回后 `mov ebx,eax` 再 `call [FreeLibrary] @0x23cf`。
- **两条失败分支**（都是 `MessageBoxA(NULL, 文案, "Error", 0x10)`）：`call [LoadLibraryA]` 结果为 NULL → `push 0x10; push "Error"(0x5ca2c); push "Couldn't open Game.dll."(0x5ca34); push eax; call [USER32!MessageBoxA] @0x239c`，然后 `jmp` 到尾声（返回 `ebx`=0）；`GetProcAddress` 结果为 NULL → 同形但文案为 `"Game.dll is corrupt."(0x5ca58)`，`call [MessageBoxA] @0x23c1`。
- **可选模块被指纹门控**：桩先在栈上写 20 字节常量 `ad 90 4e 77 4c 0d 78 5c f2 f3 3b d7 c9 d3 25 e8 6a fc ee de`（写入点 0x22af/0x22bd/0x22ca/0x22d1/0x22d8），再由 `mov esi,0x10` + 四轮 dword 比较（`0x2343..0x2352`）与运行时算得的 16 字节比对；**不等即 `jne 0x237e` 直接去装载 Game.dll**，相等才走 `blizzard.ax` 分支。也就是说：`blizzard.ax` 是**条件可选**步骤，不是必经环节。指纹的生成侧（`FUN` 0x27b0/0x2610/0x26d0 三条调用链）本条未逐参证。
- **交接两侧对得上（把 E-0001 的未决项闭合）**：War3.exe 的 14 个导入描述符里**没有 Game.dll**（所以只能动态装载，非静态导入）；KERNEL32 按名导入 `LoadLibraryA`/`GetProcAddress`/`FreeLibrary` 三者齐备；而 Game.dll（E-0033）**只有 1 个非空导出**，名字正是 `GameMain`、RVA `0x297d0`。桩要的符号与引擎提供的符号一对一，无歧义。
- **落地实现**：`crates/war3/src/loader.rs`——`observe(&PeImage)` 从映像里**读**出装载链（`module_name_rva`/`entry_symbol_rva`/`load_call_rva`/`getproc_call_rva`/`invoke_rva`/`free_call_rva`/`error_sites`），链路为「字符串 → `push imm32` → 窗口内 `FF 15 <预期槽>`」，任一环不唯一或落到非预期符号即返回 `LoadError`，不降级；另有 `direct_callers(target)` 与 `stub_ret_imm(stub_end)` 两个字节级锚点校验。
- 验证：`cargo test --workspace` 全绿 **62 项**（新增 `tests/loader_e0034.rs` 4 项：身份锚、装载链逐字段等于证据值（含两处错误文案与 `"Error"` 标题、可选模块与入口符号串、调用顺序单调）、桩字节锚（序/`ret 0x10`/唯一调用点/`mov [0x46C214],eax`/首参 0x400000）、交接闭合（War3.exe 无 Game.dll 描述符 + KERNEL32 三符号具名 + Game.dll 唯一导出名与 RVA））。`cargo build --workspace --release` 绿。
- 适用范围：**静态结构**。不含运行期行为——`blizzard.ax` 指纹的计算算法、`GameMain` 的返回值语义（是否被当作退出码）、`0x4469` 函数在 CRT 启动序中的位置（其完整反汇编超出本条，未做）。
- 未决：20 字节指纹的生成算法与它的来源（0x27b0/0x2610/0x26d0 三条链）；`0x4469` 与外层启动序的关系（是否为 `WinMain` 等价物）；`blizzard.ax` 缺失时的完整降级路径是否还有别的分支；`0x46C214` 这个全局在后续被谁消费。

### E-0035 Game.dll `GameMain` 入口语义：薄包装 + 进程 DACL 加固 + 单实例门控（已验证，2026-11-10 第五窗本地实现线，零桥）

- 目标：`Game.dll` sha256 `e04d1716…7b09d0c3a`（13,187,048B，与 E-0033/34 同档）。本条**零桥**：本地 PE 解析 + 自写长度精确解码器，未投桥、未切目标。
- 解析：`evidence/parsers/parse_e0035_gamemain.py` v1（自带 i386 子集解码器：`66/f2/f3` 前缀、SIB 寻址展开、未覆盖字节即报错）→ `evidence/summaries/e0035-gamemain.txt`（436 行，确定性重生成、无时间戳）。摘要含段表、`GameMain` 逐指令、调用序分类、被调方反汇编（带 IAT 槽/串注解）、每处 `ret` 的 eax 推导、自校验与结论段。
- **签名与边界**：`ret 4` → **1 个栈参数**；序 `55 8b ec 81 ec 08 01 00 00`；**42 条指令恰好覆盖 `0x297d0..0x2986b`（155 字节）**，其后即 `CC` 填充（覆盖精确、无对齐缺口）。
- **返回值恒 0**：全函数只有一处出口 `0x29868 ret 4`，其前 `0x2985c xor eax,eax`；两条分支（`je 0x29859` 与否）都汇到该出口。→ 订正 E-0034 的关联推断：War3.exe 桩把该返回值存进 `0x46C214`，**不能当作进程退出码**。
- **不是消息循环/窗口过程**（负证据，可判定）：体内 13 处 `call` 没有任何一处引用 USER32 的 IAT 槽——而 Game.dll 有 **104 个 USER32 导入符号**（E-0033），故不是「USER32 槽为空」的空真；也无 `RegisterClass`/`GetMessage`/`DispatchMessage`。
- **调用序（13 处，逐项已归属）**：`0x2bee0` → `KERNEL32!GetTickCount`(`0x154d30`) → `0x154940` → `0x154630` → `0x153f60` → `Storm!503`(`0x12063a`) → `Storm!585`(`0x1206c4`) → `0x27d40` → `0x27fb0` → `0x57240` → `0x27660` → `0x153e30` → `0x771125`。三处是导入桩（GetTickCount / Storm 503 / Storm 585），其余 10 处为内部函数。
- **分工（各自反汇编已入摘要）**：
  - `0x2bee0`（栈帧 0x220）= **进程 DACL 加固**：`GetCurrentProcess` → `LoadLibraryA("advapi32.dll")` → 经 `0x2beb0`（`GetProcAddress` 包装：出参槽/hModule/名字）逐名解析 `AllocateAndInitializeSid`、`InitializeAcl`、`AddAccessDeniedAce`、`SetSecurityInfo` → 建 SID/ACL/拒绝 ACE → `SetSecurityInfo(hProc, 6, 0x80000004, NULL, NULL, pAcl, NULL)`（`6`=`SE_KERNEL_OBJECT`，`0x80000004`=`DACL|PROTECTED_DACL`）→ `FreeLibrary`。
  - **启动时刻**：`GetTickCount()` 的返回值经 `0x154940`（`mov [0x6fbdabe4], ecx; ret`）落地到 `g_start_tick`。
  - **标签表**：`0x6fbdab98` 为 **8 槽 × 8 字节 `{tag:u32, handle:u32}`**；注册 `0x154630` 线性扫 `0..7`（`cmp eax,8`），空槽或同 tag 即写并返回 1，`tag==0`/`handle==0` 返回 0；注销 `0x153e30` 命中即双清零。GameMain 以 4CC `0x67616d65`（= `"game"`）把**入参 handle** 注册，成功收尾时注销。
  - **`"Logs"` 串**：`0x153f60`（`ctor(this, cap)`）在栈上建 0x104 缓冲 → `Storm!503`（E-0006 已证 `strncat`）拼接 → `Storm!585`（符号未知，留白）。
  - **错误报告器**：`0x27d40` 以 `"Warcraft III"`/`"Windows"`/`".ClassicErrorReporter"` 与 `ecx=0x108` 调 `0x19ee0`，再尾跳到 Storm 桩 `0x1206d6`。
  - **单实例门控**：`0x27fb0` 先按 `"Warcraft III Game Application"` 查已有实例；已存在则清理并返回 **0**；否则占名并以 `"Warcraft III (build 52240)"` + `0xcc10`(=52240) + 两个回调指针 `0x6f029090`/`0x6f0291f0` 配 Storm（567/565/460/469/568）→ 四道 init/检查，任一失败走 `0x27660` 清理并返回 **0**；正常跑完返回 **1**。三处出口 `0x27fcc→0`、`0x28063→0`、`0x280d3→1` —— 正好解释 GameMain 的 `test eax,eax; je`：**只有正常跑完才做收尾**（`0x57240` + `0x27660` + 注销 tag），另两条路径已在内部清理。
- **`.data` 无文件后备尾部（口径订正）**：Game.dll `.data` 的 `raw_size` `0x5f000` < `virtual_size` `0xa163c`，即 **RVA ≥ 0xbb8000 无文件后备**；`g_start_tick`(`0x6fbdabe4`) 与标签表(`0x6fbdab98`) 都在尾部，故加载时零填充、静态初值为 0。此前 `evidence/parsers/parse_e0033_imports.py` 的 `Pe.off()` 对该尾部**无条件按段基址硬算**，会读到 `.reloc` 的字节并当成真数据（实测读出等差填充，相邻差恒 `0x1400140`）；已改为与 Rust `Section::offset_of` 一致——无后备即抛错，不跨段取值、不零填充。
- **落地实现**：`crates/war3/src/gamemain.rs`——`observe(&PeImage)` 做**长度精确线性走查**（未覆盖字节形态即 `UnknownOpcode{rva, opcode}`，不跳字节不猜长度），返回 `param_bytes`/`encoded_len`/`instructions`/`calls`（含 `via_thunk` 与 `dll!符号`，序号导入记作 `!#N`）/`returns_zero`/`ends_at_padding`；另有 `has_file_backing(image, rva)` 暴露「有无文件后备」这一判据。
- 验证：`cargo test --workspace` 全绿（本条新增 `tests/gamemain_e0035.rs` **7 项**：身份锚、签名与边界、调用序逐项、USER32 零引用、两个全局零初始化、标签表寻址形状、门控成功出口 `mov eax,1; ret`）。**总数不写**：本条提交时工作树内另有他窗在途的 E-0036 用例。
- 适用范围：`GameMain` 自身的静态结构与**一层**被调方；不含运行期行为，也不含 `0x27fb0` 内部各 init 的具体语义。
- 未决：`0x2bee0` 的 SID 构成与拒绝掩码 `0xf01ffffe` 的口径；`Storm!585` 的符号；`0x27d40` 里 `ecx=0x108` 与 `0x19ee0` 的参数语义；`0x27fb0` 内四条 init 与三条检查的逐项分工；`0x28064` 之后的主运行段（`war3mapMap.blp/.tga` 注册与 `0x57210` 回调）语义；GameMain 入参 handle 的真实来源（War3.exe 桩压了四个实参，只用了第 1 个）。

### E-0036 偏好运行时：79 项表编入 + 缓存/选择器/注册表注入（已验证，2026-11-10 第五窗本地实现线，零桥）

- 目标：`Game.dll` sha256 `e04d1716…7b09d0c3a`（13,187,048B）。本条**零桥**：运行时语义来自 E-0032 已闭合契约，测试对真档逐项复核。
- **编入表**：`crates/war3/src/prefs.rs` 的 `ENTRY_DATA: [StaticEntry; 79]` 以 `{name, subkey, kind, default}` 固化 `0x6f950dc8` 表；成品运行时不读 Game.dll（PROJECT.md「成品资产策略」）。`static_entry(id)` 按域 `0..=0x4e` 直取。
- **运行时缓存（接口级）**：`RuntimePreferences` 数值/字符串两套 `HashMap`。读整型 `read_int` 越界返回 0；未命中 `atol(默认值)` 回存。读字符串 `read_text` 越界返回 `None`；未命中取默认值串（**不查注册表**）回存。缓存写 `write_int`/`write_text` 只校验 id 域与 `NULL` 源、不看值类型（E-0032 `FUN_6f025a70`/`FUN_6f025930`）。桶布局/扩容不冒充等价（E-0032 未决②）。
- **选择器**：`Selector::None/All/One/OutOfRange` 对应 `0x4f/0x50/0..=0x4e/>0x50`；`>0x50` 在装载/保存入口显式返回 `RuntimeError::UnsupportedSelector`，不按无操作静默（E-0032 未决⑥）。
- **注册表注入**：`RegistryStore` 四方法按 E-0032 调用形状（`423` 读 DWORD / `422` 读串 / `426` 写 DWORD / `425` 写串），键 = `"Warcraft III" + 子键名`、值名 = 表项名称。`load_from_registry` 按 `selector` 逐项、按值类型读，成功才回存；`save_to_registry` 先读缓存（未命中即物化默认值）再写，与 `FUN_6f024bf0`/`FUN_6f025550` 一致。hive 与 `Software\Blizzard Entertainment\` 前缀仍未取证，故后端由调用方注入，本模块不猜。
- **验证**：`cargo test --workspace` 全绿 **72 项**（新增 `tests/prefs_runtime_e0036.rs` 10 项：身份锚、编入表逐项等于真档、直方图 23/15/26/2/7/6 与 67/12 及组边界、注册表键、默认值物化与域外、双缓存独立、选择器哨兵与 `>0x50` 错误、装载按类型且未命中不物化、保存先物化、全量保存 79 项 67/12）；`cargo build --workspace --release` 绿。
- 适用范围：偏好静态数据与接口级读写行为。**不含** Windows 注册表真实后端（hive/根前缀未证）、真实注册表集成、缓存桶布局与扩容、应用分发逐 id 语义、序号族 API 命名。
- 未决：hive 与 `Software\Blizzard Entertainment\` 前缀（需 Storm 304 或 Game.dll 构造点证据）；`FUN_6f023cc0`/`FUN_6f38e650`/`FUN_6f29b260` 触发时机；字符串型应用恒 0 的 UI 语义。
- 实现：`crates/war3/src/prefs.rs`（`StaticEntry`/`ENTRY_DATA`/`static_entry`/`RegistryStore`/`RuntimeError`/`RuntimePreferences`）、`crates/war3/tests/prefs_runtime_e0036.rs`。E-0035 已被另一窗（gamemain）占用，本条改用 E-0036。

### E-0045 BLP 贴图格式与解码路径（部分证据，2026-11-10 渲染路径窗，G3 前置）

- 目标：`Game.dll` `e04d1716…7b09d0c3`（动前复核）+ `ijl15.dll` sha256 `334aa12f…c78404e43a` + war3.mpq `0516a94a…74799c` + War3x.mpq `511889af…8bbd5da` + War3xLocal.mpq `973f32a6…9494f86e`（动前复核）。
- REA：`evidence/raw/out-20261110060121-e23-blp-9bch.json`（`ac27a141…37bd28f1`；ijl15 inspect_native_exports + 三 thunk xrefs + search_bytes BLP2 魔数 0 命中）、`out-20261110061100-job-1cn9.json`（resolve_containing→0x6f7beed0）、`out-20261110061114-job-b0hc.json`（JPEG 路径反编译+callers）、`out-20261110061147-job-ws0m.json`（mip 分发反编译+callers）、`out-20261110080752-job-ib2l.json`（`8bb611df…2ce5f`；调色板路径反编译，快照重开后取得）、`out-20261110082519-job-2mc8.json`（`b7653b04…326be6e77f6`；alpha LUT 实读）；jobs `evidence/jobs/job-e23-{blp,palette}.json`（前缀 e23 系投递时按下一可用号起名；登记时 E-0023 已被占，让面顺延 E-0045）。
- 解析：`evidence/parsers/probe_e0023_blp.py` v1（固定名抽样+listfile 模式）、`probe_e0023_blp_census.py` v1（全档普查+逐值样本）→ `evidence/summaries/e0023-blp-{jpeg,palette,dispatch}-pseudo.txt`、`e0023-blp-headers{,-war3x}.txt`、`e0023-blp-census{,-war3x,-war3xlocal}.txt`。
- 事实：
  - **ijl15 序号语义（导出表全量 6 个）**：Ordinal_2=ijlInit、3=ijlFree、4=ijlRead；Game.dll 仅导入只读三件套（无 ijlWrite）。三 thunk（0x6f0012c0/c6/cc）调用点全落 0x6f7bf0xx 同带。
  - **FUN_6f7beed0=BLP JPEG 解码**（断言源 `blp.cpp` 行 0x2d1/0x2da/0x2df/0x3a6/0x3bf）：mip 尺寸 `w=max(1,this[0x14]>>mip)`、`h=max(1,this[0x18]>>mip)`；param_1==2 分支行宽×4；**共享 JFIF 头机制**——this+0xa4（头长）+this+0xa8（头指针）与 mip 尾段 memcpy 拼合后 Ordinal_2(ijlInit)→Ordinal_4(ijlRead, 解码类型 3)→Ordinal_3(ijlFree)。
  - **FUN_6f7bf920=mip 分发**：this+0x24=mip 偏移表[16]、+0x64=长度表[16]、+0x4a4=mip 数据基址、+0x4b8=mip 上限、+0x20=启用门控；`this+0xc != 1 → JPEG 路径`；`== 1 → FUN_6f7bf140 调色板路径`。callers：0x6f6f0260、0x6f7bf990。
  - **FUN_6f7bf140=调色板解码**：调色板 256×BGRA @ this+0xa4；**alpha 深度 this+0x10∈{1,4,8}**——1 位 LUT DAT_6fb6a94c={0,255}、4 位 LUT DAT_6fb6a93c={0,17,…,255}=i×17、8 位直拷（LUT 实读在案）；type==2 输出 32bpp；type∈{3,4,5} 输出 16bpp（RGB555 系，case 3 建 256 项 u16 表逐像素索引）；`type2+this+0x10==8` 委托 FUN_6f7bf850（DXT 嫌疑，未反编译）。
  - **真档普查（probe v1 全档）**：war3.mpq **3935/3935 全 BLP1**、War3x.mpq **2536/2536 全 BLP1**、War3xLocal.mpq 0 个；读失败 0。头布局实测：`@8`∈{0,8}（两档分布 2356/1579 与 1596/940）、`@0x0C/@0x10`=宽/高、`@0x14`∈{2,3,4,5}（逐值样本在案）、`@0x18`=1 恒定、`@0x1C`=0x49C 恒定、mip 偏移表@0x20[16]/长度表@0x60[16]、**`@0xA0` 起=共享 JFIF 头**（首 16B `ffd8ffe0 0010 4a464946` 全档一致）。
  - **互证**：文件侧 `@0xA0` 共享 JFIF 头 + `@0x1C`=0x49C ↔ 对象侧 this+0xa8/+0xa4 拼合机制精确吻合；`@8`∈{0,8}≠1 ↔ 主档全走 JPEG 路径（==1 调色板分支服务于地图内 BLP2/调色板贴图，主档无实例）；mip0 偏移+长度=mip1 偏移自洽多样本。
- 适用范围：静态解码路径与主档贴图语料面；BLP 头→对象的装载函数未取证。
- 未决：FUN_6f7bf850（DXT 嫌疑）；BLP 头装载函数定位与文件→对象字段映射；`@14` 值域与 type 参数映射；case 4/5 16bpp 打包位布局；texture 上传链（glTexImage2D 调用方与内部格式选择）；地图内 BLP2 样本取证。

### E-0046 BLP 头装载/对象映射/TGA 分支/GL 纹理上传链（部分证据，2026-11-10 渲染路径窗，G3 前置续）

- 目标：同 E-0045（`e04d1716…7b09d0c3`，动前复核）。
- REA：`evidence/raw/out-20261110083248-job-g2d4.json`（`5c347bb8…1b34a`；0x6f7bf850 反编译+分发上游 callers+glTexImage2D/glTexSubImage2D callers）、`out-20261110083324-job-wkhe.json`（`12f9b5dc…c1ce264`；上传/装载入口/wrapper 反编译+info）、`out-20261110083414-job-9egq.json`（`6e24818e…8bde21`；TGA/BLP 双格式装载器反编译+过滤/wrap/内部格式 LUT 实读+扩展名表实读）、`out-20261110083515-job-acxo.json`（`a69280ca…5d96cf`；头装载函数反编译）；均内联 --calls。
- 解析：`evidence/summaries/e0046-{upload,upload2,loader,blp-header-load}.txt`。
- 事实：
  - **FUN_6f7bfa50=BLP 头装载**：FUN_6f7bee00 复位→this+0x5c4=档句柄→名字 strncpy(this+0x4c0,0x104)→FUN_6f048c10(this+0x4a8) 开档读整文件至 this+0x4a4 指向缓冲→**对象+0x8 起复制 0x127×u32=0x498+4B（整个 BLP1 头嵌入对象）**→魔数唯一接受 `0x31504c42`("BLP1")→mip 数：file@0x18≠0 则 FUN_6f7bea60() 计算否则 1。
  - **对象↔文件映射定案**（对象+0x8=file+0x0）：+0xc=file+4（调色板/JPEG 开关，主档恒 0→JPEG 路）；+0x10=file+8（alpha 深度 {0,8} 主档实测）；+0x14/18=宽/高；+0x1c=file+0x14（census {2,3,4,5}）；+0x20=file+0x18（mip 门控标志）；+0x24=file+0x1C（0x49C 常量）；**+0xa4=file+0x9C（运行时共享 JFIF 头长，样本 0x270）**；+0xa8=file+0xA0（JFIF SOI 起）。**修正 E-0045 一处归属**：`@0x1C`=0x49C 语义未证（此前误标为共享头长；代码实证运行时头长读 `@0x9C`）。**修正 E-0045 FUN_6f7bf850 定性**：非 DXT——调色板+独立 8 位 alpha 平面变体（索引区后跟 alpha 数组，查表后单字节回填）。
  - **FUN_6f6f0260=TGA/BLP 双格式装载器**：扩展名表实读 @0x6fa53854=`.tga`/`.blp`；TGA 分支手工解析（local_40==0x18=24bpp 特判、local_3f>>5 行序翻转、逐像素 BGR→BGRA）；BLP 分支 FUN_6f191ca0(开档)→FUN_6f7bfa50→FUN_6f7bf920(2,0,…) 解 mip0→BGR→BGRA 整图复制→**断言锚全路径 `D:\BuildServer\3\work-git\warcraft3-repository\War3\Source\WorldEdit/TextureUtilities.cpp` 行 0x2b3**。上游：FUN_6f6f0640=名字解析（Ordinal_501/506 拼 `.tga`/`.blp` 后缀逐一尝试→FUN_6f6f0260）。
  - **FUN_6f0eb600=GL 纹理上传（glTexImage2D/glTexSubImage2D 全档唯一调用方）**：断言源 `CGxDeviceOpenGL\CGxOglTexture.cpp` 行 0x151/0x153。纹理对象（int[]）：[0]=已传标志、[1..4]=脏矩形、[3+0xc]=GL 名（glGenTextures）、[5]/[6]=宽/高、[7]=内部格式索引、**[8]=标志字节：&3=过滤档、&4/&8=wrap S/T 特殊、&0x10=单层（禁 mip 链）、&0x20=16bpp 对齐**、[9]=格式选择器、[10]=每 mip 取数虚回调。过滤/wrap：min LUT @6f95fa20={0x2600,0x2601,0x2701,0x2703}、mag LUT @6f95fa30={0x2600,0x2601,0x2601,0x2601}；**wrap 扩展感知**（DAT_6fbc5e94，E-0018 扩展面产物）：不支持则 (flags&4|0xa400)>>2 /(flags&8|0x14800)>>3、支持则 CLAMP_TO_EDGE 0x812f/REPEAT 0x2901。mip 链=log2(max(w,h))，层数受 device+0xd4 钳制，flags&0x10 时单层。上传循环：虚回调取行→FUN_6f0eb9b0 变换→glPixelStorei(0xcf2, 行宽/4 或 /2)→**glTexImage2D(GL_TEXTURE_2D,lvl,内部格式 LUT @6f95fa40={0x8058,0x8056,0x8057,0x8050}[[7]],w,h,0,0x1908(GL_BGRA),0x1401(GL_UNSIGNED_BYTE),stage)**——**BGRA 上传格式实锤**；已传纹理走脏矩形 glTexSubImage2D。暂存缓冲 device+0xbf4/+0xbf8 按需扩容（w×h×4）。this+0x55c=上传中标志；尾调 FUN_6f0e5580。
  - **FUN_6f1957a0=BLP mip0 尺寸/解码包装**：w/h 自 this+0x14/18、flags=(this+0x10==0)、FUN_6f196d20 建缓冲、FUN_6f7bf990(2,&len,buf) 解码取长。
- 适用范围：静态链路面（装载→解码→上传全链贯通）；运行时行为未证。
- 未决：DXT 解码路径仍未定位（BLP2/地图贴图面，此链只证 BLP1）；`@0x14` {2,3,4,5} 与 `@0x1C` 0x49C 语义；FUN_6f0eb9b0 行变换体；FUN_6f0eb600 调用方（纹理管理/绑定时机）；内部格式常量 0x8050/56/57/58 对照 GL 头命名；16bpp case4/5 打包位布局；FUN_6f7bea60（mip 数计算）。

### E-0048 Storm!0x1f850 内部路径匹配算法逐支解 + 288/289 查询序号 + MPQ hash 探查环全解（已验证，2026-11-10 第九窗/零桥本地线）

- 编号让面：拟号 E-0047 时渲染窗已在待办行预告 E-0047（FUN_6f0eb9b0 行变换刀），按让面惯例顺延 E-0048。收口 E-0044 未决③（0x1f850 内部查找/路径拼接：前缀 +0x154、+0x258 状态），兼收未决②的查表侧（0x1f850 出参语义已定；268 侧落位仍属 268 收口刀）。
- 目标：`Storm.dll` sha256 `f8f519cf…7d408e63eb`（334,312 B，image_base 0x15000000，动前复核一致）。零桥本地线（渲染窗在打 Game.dll 热桥，不切换目标）。
- 解析：`evidence/parsers/probe_e0048_storm_path_match.py` v1 → `evidence/summaries/e0048-storm-path-match.txt`（sha256 `603ed077…33472d2884a1c96`，581 行，**断言 93/93**，双跑确定性一致）。复用 E-0033 `Pe`/E-0034 `decode_one`/E-0038 助手（只读 import，解码器缺口（66 前缀/FF 组/99）以先断言字节后呈现固定解码补齐）。**解码器坑入档：`83 /r ib` 立即数符号扩展——摘要中 `cmp …,0xff` 一律按 `cmp …,0xFFFFFFFF` 读**（free/deleted 标记、INVALID 句柄、miss 种子全踩此语义）。
- 事实：
  - **0x1f850 = 查档/查文件核心**（内部函数，无序号导出）：usercall（ECX=起始档案节点（0=自链头 `[0x150494bc]`；非零则沿链跳过到该节点起查——「自指定档案起查」）、EDX=待查名；栈参 +8=flags、+0xc=&archive 出、+0x10=&blockentry 出、+0x14=&path 出(0x104)），`ret 0x10`，三出口返回 **0/1/2**（0=未命中、1=MPQ 命中、2=本地盘命中），函数体 0x1f850..0x1fa57 共 164 CFG 块。
  - **链遍历**：节点 `+0x258` 有符号 >0 → 整节点跳过（0x1f8c8 `0f 8f`=jg）；推进 `[esi+4]`、有符号 jle 终止；volume 间接：ebx=node->`+0x150`（非零时），+0x114 门/hash 查找/argB 出参均用 ebx。
  - **+0x154 前缀拼接**：node->+0x154 首字节非 0（**内联串头**，`lea eax,[esi+0x154]`）→ #501(#3a6c0) 三连拼 local(上限 0x104)：前缀 + `"\\"`(0x437a4) + 名，#501 返回已拷长度（0x1f918/0x1f930 `add edi,eax` 推进）；否则直接用 EDX 原名。
  - **ret2=本地盘命中**：门序 flags&3 且（ebx 空或 `[ebx+0x114]==0`）→ **0x1f030**(ecx=路径, edx=flags, 栈=出参 0x104, ret 0x4)：flags&2 → 0x1f2f0(mode=1) gamedir+basename；flags&1 → 首字节 `'\\'`/`strstr(":\\")`/`strstr("\\\\")` 命中则原样拷，否则 0x1f2f0(mode=0) gamedir+相对名；GetFileAttributesA 归一化 `shr4/not/and1` ≡ **存在且非目录**。0x1f2f0：GetModuleHandleA(NULL)→GetModuleFileNameA 懒建 exe 目录缓存 `[0x1504c330]`（strrchr #570 截名+追 `"\\"`），wsprintfA("%s%s"@0x437a8) 拼接后 **_fullpath(出参,·,0x104)** 规范化绝对路径。命中 → *argD=规范化路径 → return 2。
  - **ret1=MPQ 命中**：**0x20940**(ecx=volume, edx=路径, 栈 +8=locale word `[0x1504c2f0]`、+0xc=platform byte `[0x1504c2f2]`，ret 8)：三路 **0x1fa60 HashString**（种子 0x7FED7FED/0xEEEEEEEE、MSVCR120!toupper 逐字符折叠、crypt 表 `[0x1504c458][(type<<8)|upper]`、type0=索引源/type1 对 entry+0/type2 对 entry+4；**负证据：循环体无 `'/'`↔`'\\'` 折叠，匹配折叠仅大小写**）；表 hdr=[arch+0x138]、容量=[hdr+0x18]（2 的幂）、入口数组=[arch+0x140] 步进 16B；探查环：free=FFFFFFFF/删除=FFFFFFFE；**严格命中**（双 hash+locale word+platform byte 全等）立即返回索引；**宽限链**（entry locale==0 或 ==locale 且 platform==0 或 ==platform）记 edi=候选、后者覆盖前者；环满/遇空槽返回 edi（0xFFFFFFFF=miss）。命中 → blockidx=entries[idx]+0xC ×0x2C(44B block 表项)+[ebx+0x13c]；blockflags bit31 跳检；flags bit2 置位且 blockflags&0x1FF00 → SetLastError(0x3ee) return 0；过 → *argB=ebx、*argC=block 表项 → return 1。
  - **ret0**：链空/环尽 → SetLastError(2)；blockflags 拒收 → SetLastError(0x3ee)；出参保持入口前置零（*argB=*argC=0）。
  - **导出锚**：**#288=0x22250**（存在性查询 ret 0x4：flags 由 `[0x1504c44c]` bit0/1 派生 + 链头空且 mode==0 强置 bit0；ECX=0、出参三 NULL）、**#289=0x222e0**（变体 ret 0xc：a1=起始档案、a3=flags 透传、出参三 NULL）；辅助 #501=#3a6c0 串拷（返回长度）、#503=#3ac60 串并、**#570=#3a610 strrchr**、#465=#1d770 SetLastError、#401/#507。
  - **268 调用点 0x22db6**：ECX=268.a1、EDX=268.a2(名)、flags=268.a3 透传、出参 &[-0x110]/&[-0x10c]/&[-0x108]；**5 push 但 callee `ret 0x10` 只清 16B——第 5 槽(ebx)残迹由 ebp 帧吸收**；分支：eax==0 → 0x23032 退出（LeaveCS + 回调 `[0x1504c2f4](名,[0x1504c2f8])` + ret ebx）；eax==2 → CreateFileA(规范化路径, GENERIC_READ, FILE_SHARE_READ, NULL, OPEN_EXISTING, 0x8000000, NULL)，INVALID → SetLastError(2) ret 0；eax==1 → 0x22e73：flags&4 → CreateFileA(archive->obj+8) 重开父档案文件 + SetFilePointer(block+0 数据偏移) **流式嵌套**；!flags&4 → strrchr(':')/'\\' 取 basename → hash(basename,type=3)（嵌套挂载段入口字节，后续体属 268 收口刀）。
  - **全局面**：locale/platform 缺省 `[0x1504c2f0]`/`[0x1504c2f2]`（getter 0x22642 `movzx+ret`；setter 0x238c0 区 `66 a3` / 0x238d0 区 `a2`）；回调对 `[0x1504c2f4]`/`[0x1504c2f8]`（setter 0x23695 区双 store ret 8）。
  - **互证**：E-0006 已锚 0x1fa60/0x20940 骨架与 locale/platform 全局——本条补全探查环匹配链（严格/宽限两级）与 0x1f850 全景，无冲突；E-0044 的链头/哨兵/插入序字节与本条遍历体一致。
- 适用范围：Storm 静态匹配算法与出参契约、288/289 序号语义；**不含** 268 三分支后续体（0x22df0..0x22e73、0x22efe 起嵌套挂载段）、+0x150/+0x154/+0x114/+0x258 各写方业务语义、运行期覆盖行为。
- 未决：① `+0x150` 立即数(1/2)与指针写并存（0x20163/0x2301c `c7` imm、0x23147 `89 b7`）tagged 语义未证；② `+0x154` 指针式写（0x2015d `89 be`）与 add 三处（0x20221/0x202fc/0x203a6）同 0x1f850 内联串读法矛盾，双对象布局疑未证；③ `+0x114` 清零点 0x20645 与三处 store（0x22a1f/0x22c6e/0x22fa1）的归属未逐点证；④ `+0x258` 清零三点（0x22a57/0x22c62/0x2314b）与 add(2n-1) @0x22207 语义未证；⑤ 回调对调用约定与全部消费方未普查。

当前待办（2026-11-10 E-0031 后）：**E-0035 已闭合 `GameMain` 入口结构**（单参 `ret 4`／42 条指令 155 字节／返回恒 0／非消息循环／13 处调用序与8 槽标签表分工见条目）；E-0001/2/3/4/5/8/9/10/13/14/15/17/19/21/25/26 部分证据、E-0016 帧型注册表已闭（**计数勘误为 33 型，见 E-0030**）、E-0011 渲染导入面已锚（OpenGL/G1）；E-0006/7 已实现并真档验证（crypt/双表/文件密钥/扇区加密；FrameDef.toc + 63 FDF 全量抽取）。E-0008 已闭合屏幕枚举→24 屏 FrameDef 名映射与 SetScreen 状态机；E-0013 已闭合 24 屏构建器→类归属/对象大小/构造包装全表（工厂链 SetScreen→FUN_6f0909c0→FUN_6f090750）；E-0014 已闭合 FrameDef 词法器与关键字-token 全表；E-0015 已闭合启动三屏构造（CMainMenu 构造含 bnserver-WAR3.ini/realms.ini 装载锚）；E-0017 已闭合 CFrame 基类构造与 INI/CBattleNetGateways 装载链（Ordinal_421 注册表新序号）；E-0019 已闭合 FDF 帧创建管线（注册初始化/走查/断言簇分类）；E-0020 已闭合 24 屏构造包装类归属定案；E-0021 已闭合 CLayer 基类（E-0017 未决 FUN_6f097050）+AUGATEWAY 解析器（VER/ZONE/ENU/struct AUGATEWAY）+bnserver 在档 explode/realms 档内无；E-0025 已转录 explode 全链解码器并解出 bnserver（VER=1001/四服务器 ZONE+ENU 实体印证 AUGATEWAY，Rust mpq 0x08 槽已实现验证）；E-0026 已定案装载域双分支（bnserver=内部句柄/realms=Storm 281）与 ProfileInternal::PROFILE 根对象（17/18/21/22 修正、#23 层级精确化）与构造基类三分族。两桥快照均在库（game127/storm127）。E-0033 已闭合 PE 导入/导出面与序号归属（Storm 112/WS2_32 26/ijl15 3；Storm 导出 Base=101·814·54 具名·460 非空；`GameMain` 单导出=启动链接口锚；Storm 直连 `Reg*` 只有 304/429/430）。深挖顺序：FDF 处理器语义（FrameDef.cpp 断言簇逐函数，接 E-0019 管线；32 工厂↔23 包装逐对映射）→ 构造基族取证（FUN_6f0abdc0 对话框基类/FUN_6f288a90 第三族/尾组四函数/E-0026 未决 Ordinal_281/280 逐参与 FUN_6f1897f0 解析主体）→ CMainMenu this[0x128] 子对象与 ScoreScreen 11 面 → SetScreen 20 调用方触发场景 → War3.exe→Game.dll 动态加载链（**E-0034 已闭合**：桩 RVA 0x2280、唯一调用点 0x46d5、`LoadLibraryA("Game.dll")`@0x2383 → `GetProcAddress("GameMain")`@0x23aa → `call eax`@0x23ca → `FreeLibrary`@0x23cf、失败走 MessageBoxA 两条文案、返回值落 0x46C214；`GameMain` 导出锚见 E-0033）。并行（渲染路径窗）：GL/wgl 设备链调用点取证（E-0012 起，门槛 G1，方向档 docs/RENDER.md；E-0011 导入面+E-0012 结构面已锚（主窗/BlizPlay/像素格式/GL 上下文/显示切换/present 六函数伪码在案）；渲染 E-0018 已闭合语义面（wndproc/总装/GL 扩展面极小=LockArrays+Multitexture/模式表 24 行/gamma 公式）；渲染 E-0022 已闭合收尾刀（GL 初始状态重放全景=this 结构即状态模型层镜像原型/设备释放恢复原始 ramp/引擎初始化入口 FUN_6f0e3210/总装为虚表间接调用）；G1 静态面主体闭合，E-0022 第二轮已清尾巴（虚表槽 0x6f95d96c/偏好 gamma 消费方 FUN_6f0e7750 确认/视口栈初始化与脏检查），**G1 静态面全部闭合**；渲染窗 E-0046 已闭合 BLP 全链（头装载 FUN_6f7bfa50=整头嵌入对象+0x8、BLP1 唯一魔数；TGA/BLP 双格式装载器+扩展名表；GL 纹理上传单入口 FUN_6f0eb600=CGxOglTexture.cpp+BGRA 上传+过滤/wrap/内部格式三 LUT 实读；并修正 E-0045 两处：@0x1C=0x49C 语义未证（运行时头长=@0x9C=0x270）、FUN_6f7bf850=调色板+独立 alpha 平面非 DXT）；渲染下一刀 E-0047 小尾巴：FUN_6f0eb9b0 行变换+上传调用方+FUN_6f7bea60，随后渲染线静态取证面收官、待 G2 闭合转 S0/S1 契约起草（docs/RENDER.md）。；**E-0028 已把偏好静态表产品化**（`pe` 段表换算基建 + `prefs` 79 项读取，真档回归与 E-0009 探针双实现互证，纯本地不占桥；名称↔id 代码级证实仍开）；**E-0029 已产品化屏幕描述符表与音频槽表**（24 屏标题/构建函数/音频索引 + 17 对音乐/循环帧，真档回归复用 `pe` 基建）；**E-0030 已产品化帧类型注册表**（33 型主表 + 7 条派生类型表，FDF 语料 23 型按 20+3 闭环，同时订正 E-0016 的 32→33 计数；派生表消费路径仍开）；**E-0031 已落 RTTI/vtable 读取基建**（`rtti` 模块：槽扫描 + COL 类名反修饰，定案 CGlueMgr 57 槽 / CAdManager 9 槽，并机器化「COL.offset ≠ 对象布局」这条坑）；**E-0032 已闭合偏好读写契约**（表基址 0x6f950dc8 + 四字段直索引 + 值类型/选择器/注册表路径，同时勘误 E-0009/E-0028 的子键直方图 23/15/26/2/7/6 与末项归属 `\Misc`；缓存桶布局、序号族归属、应用分发逐 id 语义仍开）；**E-0039 已闭合 `GameMain` 门控体 `0x27fb0`**（73 条/292 字节、34 处 call、三出口 0/0/1、单实例具名事件、偏好 selector 0x50、四道闸归档→版本→渲染→区域语言、主运行段 12 步）**并新闭 Storm 472/474/476/479 命令行选项族**（九项开关表：`-datadir`→`Storm!270` 设 base path、`-loadfile`(.w3g)→`0x6fb592f0` 版本标志）；他窗 E-0036/37 已闭合偏好运行时与启动壳自注册安装根；E-0038（MPQ 266/293 覆盖优先级）仍在他窗认领中。第六窗下一步：`0x57210`/`0x5df90` 回调表五参签名、`0x48da0` 枚举的 `*.pre` 消费者、`0x29ab0` 的 DataStore 来源、`0x155010`/`0x6fbdac04` 计时全局。先取证，后实现。

**认领（2026-11-10 14:47，第五窗/本地实现线）：E-0032 偏好读写路径语义**——闭合 E-0005/E-0009/E-0028 三项未决（名称↔id 代码级证实、f0=1 字符串型读取路径、注册表写侧路径）。刀面：`crates/war3/src/prefs.rs` + `crates/war3/tests/prefs_e0032.rs` + 本条登记；不触 `src/fdf`、`src/mpq`、`src/rtti`（他窗刀面）。桥前缀 `e32`，目标保持 Game.dll/game127.snapshot 不切。验收输入/预期：① 表基址 0x6f950dd0 的 data xref 集合定案（读/写/构造侧函数清单，多一个少一个均须核归属）；② 读侧 `FUN_6f023ed0` 伪码显示注册表值名取自表项 p2 链（非独立名数组），且 f0 分支决定字符串/数值取值路径；③ 写侧函数定位并给出与读侧共用同表的证据；④ 未闭合项如实留开，不得以推断补齐。

**认领（2026-11-10，第五窗/取证线）：E-0037 安装根来源（Game.dll）+ E-0038 MPQ 266/293 覆盖优先级与 Storm 304 hive/根（Storm.dll）**——job 已备：`evidence/jobs/job-e37-installroot.json`、`job-e38-mpq-priority.json`；共享桥当前冷（驱动未运行、队列 3 项他窗任务），按 AGENTS 不冷启、不提交，待桥热且目标空闲后按 job 投递。验收输入/预期：① `FUN_6f021080`/`FUN_6f0475b0` 伪码与 callees 给出安装根来源（注册表值名/API/回退序）；② Storm 266/293 伪码给出 mode=2/6 的覆盖方向与返回码语义；③ Storm 304 内部走线与 `Software\Blizzard Entertainment\`/`Software\Battle.net\` xref 给出 hive 与根前缀。刀面仅 `evidence/jobs/job-e37-*`、`job-e38-*` 与后续证据登记，不触他窗源码。**进展（本窗零桥）**：③ 已由 E-0038 本地闭合（hive/根/各 flags 位与 Game.dll 调用点普查）；① 的 Game.dll 侧读数面已由 E-0037 附件锚定；② 与 `job-e37-installroot.json` 仍待桥。

**认领（2026-11-10 16:00，第七窗/零桥本地实现线）：E-0042 UI 资源引用闭包**（原拟 E-0041，因他窗 `fdf_registry_e0041` 已在途占用，本条让号取 E-0042）——把 66 档 FDF 语料里的静态引用（贴图/模型/字体名/IncludeFile）抽成清单，并对**路径类**引用逐项做四档在档性判定；**名字类**引用原样留开（解析表不在 FDF 内）。刀面：`crates/war3/src/uidref.rs` + `crates/war3/tests/uidref_e0042.rs` + `evidence/parsers/probe_e0042_uidref.py` + `evidence/summaries/e0042-uidref.txt` + 本条登记 + `docs/matrix.md` 一行；不触 `src/prefs`、`src/boot`、`src/mpq`、`src/fdf` 源码（只读 `fdf` 的 AST），不投共享桥（零桥）。验收输入/预期：① 66 档逐档抽取 13 个实测引用键 + `IncludeFile`，键集合之外的键不收；② 路径类对 `war3.mpq`/`War3x.mpq`/`War3xLocal.mpq`/`War3Patch.mpq` 按覆盖序探档，**缺失项给全名单**而非只给计数；③ `.mdl` 引用与档内同名 `.mdx` 并存只作现象记录，**不在代码里假设原版做扩展名替换**（未决①）；④ 名字类引用不得当路径探档，`Unclassified` 计数须为 0 或如实登记。

**认领（2026-11-10 18:10，第七窗/零桥本地线）：E-0043 MPQ 压缩槽 0x01/0x40/0x80 取证与单块单元补齐**——E-0006 把三个槽记为「未取证」并让产品显式报错；本刀先**把分发表本身读出来**（不再依赖伪码转述），再用真语料判定这三槽到底有没有样本，最后只产品化**有真样本可验证**的部分。刀面：`crates/war3/src/mpq/mod.rs`（单块单元 + 扇区 CRC 表布局 + 标记报错文案）+ `crates/war3/tests/mpq_e0043.rs` + `evidence/parsers/probe_e0043_markers.py` + `evidence/summaries/e0043-mpq-compression.txt` + 本条登记 + `docs/matrix.md` 一行；不触 `src/fdf`、`src/prefs`、`src/boot`、`src/uidref`（他窗/本窗已提交刀面），不投共享桥（零桥）。验收输入/预期：① 分发表逐字节读出 5 对 `{mask,func}` 且 mask 集合恰为 `{0x01,0x02,0x08,0x40,0x80}`，函数入口全部落在 `.text`；② 分发语义按 `FUN_15015bf0` 伪码定案（`marker & 0x34` 非法即拒、方法数 popcount、表**逆序**消费、乒乓缓冲）；③ 四档语料逐块读首扇区标记，给出 `0x02`/`0x08`/stored/空档的**确切计数**，并对 `0x01`/`0x40`/`0x80` 与链式多法给出**零样本判定**；④ 无样本的三个槽**不实现解码器**（无真档验证即违反仓库纪律），产品保持显式报错但报错文案须携带已定案的入口 RVA 与零样本事实；⑤ 顺带查出的 `0x01000000` 单块单元（58 例）与 `0x04000000` SECTOR_CRC（2 例）必须有真档回归。

**认领（2026-11-10 16:32，第八窗/零桥本地线）：E-0049 War3.exe 外层启动序（原拟 E-0046，登记时已被渲染窗 BLP 全链条目占用，让面顺延；探针/摘要文件名按互查性纪律保留 e0046 前缀）：入口 0x45ab→0x4469 宿主关系 + blizzard.ax 指纹生成链 + 0x46C214 消费方**——闭合 E-0034 未决「`0x4469` 与外层启动序的关系（是否为 `WinMain` 等价物）」「20 字节指纹的生成算法与来源（0x27b0/0x2610/0x26d0 三链）」「`0x46C214` 这个全局在后续被谁消费」三项。刀面：`evidence/parsers/probe_e0046_boot_outer.py` + `evidence/summaries/e0046-war3-boot-outer.txt` + 本条登记；**纯取证刀，不触 `src/`**，不触 E-0043 在途刀面（`src/mpq/mod.rs`/`tests/mpq_e0043.rs`/`docs/matrix.md`），不投共享桥。复用 E-0033 `Pe` 与 E-0034 解码器（只读 import；解码器扩展全部收在本探针内，不改共用文件）。验收输入/预期：① PE 入口 RVA `0x45ab` 反汇编给出 CRT 启动序与到 `0x4469` 的调用关系（直接 E8 或间接），以调用链字节证据判定是否 `WinMain` 等价物，不猜；② `0x4469` 函数体长度精确全解，确认其与 `0x2150`（InstallPath/GamePath 写入，E-0037）和 `0x2280`（装载桩，E-0034）两个已证调用点的宿主关系；③ 指纹链 `0x27b0`/`0x2610`/`0x26d0` 逐函数反汇编，给出运行时 16 字节指纹的生成算法（常量表/轮次/位运算），并核对与桩内 20 字节常量的字节关系；④ 全 `.text` 扫描 `0x46C214` 的绝对地址引用（A1/A3/FF 35/89 05/C7 05/68 形态含位移），逐引用点解码到函数边界；⑤ 摘要确定性重生成、两次运行 sha256 一致；未证处如实留开，不得以推断补齐。

**认领（2026-11-10 20:32，第十窗/零桥写码线）：E-0051 BLP1 JPEG 路径解码器（G3 前置件）**——消费 E-0045/E-0046 已登记证据落 Rust 实现：BLP1 头逐字段解析 + mip 拼合（共享 JFIF 头 file@0xA0 × 长度 file@0x9C + 段 file@offsets[mip]×lengths[mip]，FUN_6f7beed0 转录）+ JPEG 解码。刀面：`crates/war3/src/blp/mod.rs` + `crates/war3/src/lib.rs`（一行声明）+ `crates/war3/Cargo.toml`（jpeg-decoder 固定版本依赖）+ `crates/war3/tests/blp_e0051.rs` + 本条登记 + `docs/matrix.md` 一行；不触 `src/mpq`、`src/fdf`、`src/prefs`、`src/boot`、`src/uidref`（已提交刀面），不投共享桥（零桥）。验收输入/预期：① 主档全量 .blp 头部不变量普查（war3.mpq 3935 + War3x.mpq 2536）：magic 全 BLP1、type∈{0,1}、@0x14∈{2,3,4,5}、门控@0x18∈{0,1}（=0 者共 262 例且全为 type=1 单 mip 阴影族）、offsets[0]=0x49C（=FUN_6f7bfa50 头复制长 0x127 u32）、偏移链和恰等于文件长、JFIF SOI@0xA0（type=0 档）——按代码侧读表位置（offsets@0x1C/lengths@0x5C，FUN_6f7bf920 实参）**勘误 E-0045 探针 @0x20/@0x60 表位置标注错位一格**，并**勘误 E-0045「主档无 type=1 实例」与「@0x18 恒 1」两条普查断言**（首跑实测：type=1 war3 1015/War3x 353 例；门控=0 war3 222/War3x 40 例，⊂ type=1 非等价）；② 固定样本逐 mip 解码：尺寸=max(1, 头尺寸>>mip)（FUN_6f7beed0）、输出 4 B/px；③ type==1 调色板路显式报错并携带实测样本事实（上述实测计数；FUN_6f7bf140 静态证据在案，可验证实现留下一刀），本刀不实现；④ 未证处如实留开：@0x14 与 @0x1C 0x49C 语义（沿 E-0046 未决）、IJL core 字段名、4 分量 JPEG 第 4 通道语义（ijl15 侧未证）、ijl15 与所选解码器的 IDCT 逐位一致性（像素哈希只作确定性回归锚，不宣称与原版逐位一致）。

### E-0037 启动壳自注册安装根 InstallPath/GamePath（部分闭合，2026-11-10 第五窗/取证线，零桥）

- 目标：`War3.exe` sha256 `487622df…2c7ee5e0f2`（514,536B）image_base `0x400000`，EntryPoint RVA `0x45ab`。本条**零桥**，本地 PE + 长度精确线性解码。
- 产物：`evidence/parsers/probe_e0037_installroot.py` → `evidence/summaries/e0037-war3-installroot.txt`（确定性重生成）。解码器复用 E-0034，增量补 `0x80` 组 1 imm8 与 `0xB0..=0xB7 mov r8,imm8`；重跑 E-0034 输出字节不变（`git diff` 空）。
- **函数 `0x2150` 两分支**（完整反汇编在摘要）：
  1. `0x30c0` 包装 `push edx; push ecx; push 0; call [GetModuleFileNameA]; ret` → 取 `GetModuleFileNameA(NULL, [ebp-0xc34], 0x618)`（ANSI 完整模块路径）。
  2. `strcpy_s([ebp-0x61c], 0x618, [ebp-0xc34])`；首字节为 0 → `xor eax,eax` 返回，不写。
  3. 非空 → `Storm!#570`（`ecx=[ebp-0x61c]`，`dl=0x5c`）找最后反斜杠；返回空 → `je 0x2198` 返回 0；非空 → `mov byte [eax+1],0`（保留尾反斜杠、截断文件名为目录）。
  4. 连续两次 `Storm!#425`，压栈序均为 **数据指针、`0x4`、值名、键 `"Warcraft III"`**：`InstallPath` ← 截断后的目录（`[ebp-0x61c]`）；`GamePath` ← 完整模块路径（`[ebp-0xc34]`）。两分支均以 MSVC `__security_check_cookie` 形态收尾。
- **写入先于 Game.dll 装载**：`0x2150` 唯一调用点 `0x22a2`，位于 E-0034 已闭合的启动桩 `0x2280` 内；同函数 `LoadLibraryA("Game.dll")` 在 `0x2383` 之后（E-0034 摘要逐条可核）。故启动壳在加载引擎前自注册安装根。
- **字符串归属**：`InstallPath`/`GamePath` 仅在 `War3.exe` 各 1 处（`0x45c9d8`/`0x45c9cc`），`Game.dll` 与 `Storm.dll` 均 0 处；`"Warcraft III"`（`0x45c9e4`）在 `War3.exe` 1 处、`Game.dll` 19 处、`Storm.dll` 0 处；Storm 独有注册表根 `Software\Blizzard Entertainment\` 与 `Software\Battle.net\` 各 1 处。与 E-0032/E-0033 的「Storm 425 = 写串、根在 Storm」一致，并提供 425 调用形状的第三方交叉印证。
- **Game.dll 读数面零桥旁证**（附件 `probe_e0037_gamedll_read.py` → `e0037-gamedll-readpath.txt`）：`0x475b0` 为 6 指令桩，以 ecx→arg1、`0x6fbb8328`→arg2、`0x104`→arg3 调 `Storm!#474` 后返回该全局；Storm#474 前段先写 `[ebp+0xc]=0`，证 **arg2 为 dest**、arg3 参与边界判断。arg1 为命令行选项号（E-0039 已定 `0x475b0=Storm!474` 取值包装；本探针只证实参位置）。`0x21080` 把 ecx 存入 `0x6fbb7ff8`，再调 `0x497d0` 与 `Storm!#263(0|3)`。`0x475b0` 调用点 4 处（含 `0x20e5a`，E-0003 的 MPQ 装载函数内），`0x21080` 3 处。`0x6fbb8328` 无文件后备（加载时零填充），`0x6fbb7ff8` 有初值。**不据此断言注册表读取或安装根来源**。
- 适用范围：安装根的**写入方与值构造**（启动壳，静态）。**不含** Game.dll 的读取路径、Storm 570 的 API 身份、425 第三实参 `0x4` 的语义。
- 未决：① Storm `#570` 仅序号导出，API 名未证（只证 `ecx=buf`/`dl=char`/返回指针）；② 425 第三实参 `0x4` 的类型/长度/标志未逐参证实；③ Game.dll 运行时读取 InstallPath 的路径：`job-e37-installroot.json` 已投热桥（raw `out-20261110082416-e37-installroot-a73w.json`），伪码+字节确认 `0x475b0(4)=-datadir`（Storm#474 取值包装）与 `0x21080(bool)` 实参链（详见 E-0044「REA 互证」）；**缺省时 `Storm!474(4)` 如何回落到安装根仍未证**，与 E-0039 未决⑥同指；④ 未覆盖 `GetModuleFileNameA` 失败/截断与路径规范化。

### E-0038 Storm 注册表配置面 303/304 + 四个助手 + 八个包装 + Game.dll 调用点普查（部分闭合，2026-11-10 第五窗/取证线，零桥）

- 目标：`Storm.dll` sha256 `f8f519cf…7d408e63eb`（334,312B，image_base `0x15000000`）；`Game.dll` sha256 `e04d1716…7b09d0c3a`（13,187,048B，image_base `0x6f000000`）。本条**零桥**：本地 PE + 复用 E-0034 长度精确解码器（本窗增补 SIB 渲染、`setcc/cmovcc/movzx/movsx` 与多出口 `decode_linear`；重跑 E-0034 摘要 `git diff` 为空）。
- 产物：`evidence/parsers/probe_e0038_storm_registry.py` → `evidence/summaries/e0038-storm-registry.txt`（确定性重生成，**284 项机器断言全过**，exit 0）。
- **导出对 303/304**：303=读（`0x35860`，入口检查 arg2/arg3 非空、arg1∈1..10、10 项跳转表 VA `0x15035998`）；304=写（`0x359c0`，入口 `test esi,esi` → arg2 非空、arg1∈1..10、跳转表 VA `0x15035b48`）。304 的 case→全局：`1→0x15057708`、`2→0x1505770c`（二次幂检查）、`3→0x15057704`、`4→0x15057710`、`5→0x15057714`、`6→0x15057724/28`（要求 type 8，存两 dword）、`7→0x15057718`、`8→失败`、`9→0x1505771c`、`10→0x15057720`（9/10 为 `[esi]!=0` 布尔化）。303 读取同组全局，写入 arg2 缓冲并回填 arg3 大小；case 6/8 要求大小 ≥8，case 8 先调 `0x20a20` 再取两 dword。
- **四个内部助手**（完整指令面在摘要，按 flags 位走线）：`0x35b70` 删值（ecx=键, edx=值名, stack=flags）、`0x35cd0` 删键（ecx=键, edx=flags）、`0x35e20` 读（ecx=键, edx=值名；stack=flags, lpType, lpData, cbData, lpcbData；默认错误 `0x3f3`；HKCU 失败后按 bit0 回落 HKLM）、`0x35fd0` 写（stack=flags, type, data, size；`RegCreateKeyExA` samDesired `0x20006`；bit3 后置 `RegFlushKey`；成功返回 `[esi+1]=1`）。
- **flags 位语义（指令级）**：bit0 `0x1`=跳过 HKLM 回落；bit1 `0x2`=根前缀 `Software\Battle.net\`（否则 `Software\Blizzard Entertainment\`，两串在 `0x15043e64`/`0x15043e7c`）；bit2 `0x4`=HKLM `0x80000002` 优先于 HKCU `0x80000001`；bit3 `0x8`=`RegFlushKey`（仅写助手测）；bit4 `0x10`=键为完整路径（跳过前缀拼接）；bit7 `0x80`=仅包装 424 把类型从 REG_BINARY(3) 改 REG_MULTI_SZ(7)。
- **八个包装（ret 立即数/实参/助手）**：421=`0x18`/6/读、422=`0x14`/5/读、423=`0x10`/4/读（REG_SZ 走 `strtoul`，REG_DWORD 原样）、424=`0x14`/5/写（type=`((flags&0x80)|0x60)>>5`，NULL 数据用空串 `0x15041612`）、425=`0x10`/4/写串（`strlen+1`，type 1）、426=`0x10`/4/写 DWORD（type 4, size 4）、428=`0xc`/3/删值、584=`0x8`/2/删键（空键拒绝）。flags 在 421–426/428 为第 3 实参、在 584 为第 2 实参。
- **Game.dll 调用点普查（FF25 thunk + E8 + 块内 XOR/MOV 常量跟踪）**：八个 thunk 全部定位（如 #423 `0x12061c`、#421 `0x819100`、#584 `0x8191ba`），调用点计数 421/422/423/424/425/426/428/584 = 3/13/13/2/12/4/1/1。常量 flags 集合 `{0,2,0x80,0x82}`，**无任何常量带 bit3(flush) 或 bit4(全路径)**；全部 #423（含 Prefs）常量 flags=0 → HKCU `Software\Blizzard Entertainment\`、写失败才读 HKLM。Battle.net 面：#422/#425 `Download|LastUpgradeFile` flags 2、#424 `Patch|Patches` flags `0x82`（REG_MULTI_SZ 写）、#584 `Patch` flags 2；补丁数据 `SrcData*`/`DstData*` 走 #425 flags 2。两处 flags 由 `edx` 传入（`0x6ffed0`、`0x70011d`），本探针如实标未定，不按 0 计。
- **负证据**：`InstallPath`/`GamePath` 在 `Game.dll`/`Storm.dll` 各 0 处、`War3.exe` 各 1 处；`Game.dll` 与 `War3.exe` 均**不按序号导入** Storm 303/304（引擎侧不按名读安装根，写入方见 E-0037）；`Game.dll` 导入全部八个包装，`War3.exe` 导入 421/425。
- 验证：唯一验证为 `python evidence/parsers/probe_e0038_storm_registry.py` exit 0、284/284 断言通过；本刀仅解析器/摘要/登记（另含共用解码器增补），无产品源码变更，未运行 test/build，不宣称工程验证通过。
- 适用范围：Storm 注册表配置面的**静态字节结构**、包装实参序、flags 位语义，以及 Game.dll 的**调用点与常量实参**。不含任何运行期注册表结果、键/值业务含义、缓存交互。
- 未决：① **MPQ 266/293 覆盖优先级**（本条认领的另一半）**已由 E-0044 收口**（字节面 266/268/293 + 档案链插入序 + Game.dll 开档参数；Storm 侧 REA job 仍待目标切换）；② `0x20a20`（303 case 8 所用）与 `0x3ab50`（strlen）语义仅按调用形状记录；③ 两处 `edx` flags 的真实取值需按路径追踪；④ bit7 `REG_MULTI_SZ` 的消费方（`Patches` 值格式）未解。注：E-0039 行内「E-0038 仍在他窗认领中」为其登记时点状态，本条已由第五窗取证线登记，MPQ 半仍开。

### E-0039 `GameMain` 门控体 `0x27fb0` 全解 + Storm 命令行选项族（已验证，2026-11-10 第六窗本地实现线，零桥）

- 目标：`Game.dll` sha256 `e04d1716…7b09d0c3a`（13,187,048B）、`Storm.dll` sha256 `f8f519cf…7d408e63eb`（334,312B）。本条**零桥**：本地 PE + 自写长度精确解码器（在 E-0035 之上补 `0x80`/`0x3D`/`0xA0..A3`/`0x0f 0x95`/`0x64`(fs:) 等形态），未投桥、未切目标。**编号注记**：E-0036/37 已被他窗占用、E-0038 已被他窗认领（MPQ 266/293 覆盖优先级），本条取 E-0039。
- 解析：`evidence/parsers/parse_e0039_boot.py` v1 → `evidence/summaries/e0039-boot.txt`（1,341 行，确定性重生成、无时间戳）。
- **边界补齐（闭合 E-0035 未决「`0x28064` 之后的主运行段」与「`0x27fb0` 内四条 init/三条检查的分工」）**：`0x27fb0..0x280d4` **73 条指令恰好 292 字节**，其后即 `CC` 填充，**无缺口**；体内 **34 处**直接 `call`、**3 处** `ret`（全为无立即数 `ret`，故门控体无栈参数）。三条出口：`0x27fcc→eax=0`、`0x28063→eax=0`、`0x280d3→eax=1`——与 E-0035 的 `test eax,eax; je`（只有正常跑完才收尾）逐条对上。
- **单实例门 = 具名事件，不是互斥体**：`0x155890(name)` = `CreateEventA(NULL, TRUE, FALSE, name)` + `GetLastError()==ERROR_ALREADY_EXISTS`；为真（已在运行）→ `0x2b490` + `0x277c0(0)` + 返回 0；为假 → `0x155880(name)` 真正占用。事件名 `"Warcraft III Game Application"`（`0x6f951d50`）。**第二实例的动作用来通知外部**：`0x2b490` = `OpenEventA("WARCRAFT_III_OK")` → `SetEvent` → `CloseHandle`（唯一失败静默），该事件在**启动成功时（`0x280c4`）也置一次**——外部启动器据此判定「游戏起来了」。
- **注册命名段（`0x27fcd..0x28012`）**：Storm `567` / `565("Warcraft III (build 52240)")` / `460(0xcc10=52240)` / `469(0x6f029090)` / `568(0x6f0291f0)` 五个导入桩把应用名、构建号与两个回调交给 Storm；随后 `0x155010`（计时源初始化：`W32\Time.cpp` 断言 + `Storm!401` 分配 0x20 对象 + 读 `CpuTicksPerSecond`）与 `0x155830(0x32)` → 写全局 `0x6fbdac04`（`.data` 无后备尾部，初值 0）。
- **偏好全量装载（E-0032/E-0036 契约的真档调用点）**：`0x23e00` 建 0x50 字节单例（`Storm!401` 分配 + `0x22950` 构造，全局 `0x6fbb8080`），`0x24bf0(store, 0x50)` 按 **selector=0x50（All）** 全量装载。`0x24bf0` 三分支逐指令可核：`0x4f` 直接返回 0、`0x50` 递归 `0..0x4e`、其余按 `"Warcraft III"+子键+值名` 组装后**按值类型**走 `Storm!422`（串，cap 0x1000）/`Storm!423`（DWORD），成功才 `0x25930`/`0x25a70` 回存——与 E-0032 定的 `FUN_6f024bf0` 一致。
- **四道闸（顺序固定，任一失败 → `0x27660` 清理 + `0x277c0` 致命退出 + 返回 0）**：
  1. **归档闸 `0x20e20`**：`Storm!423("Warcraft III","Allow Local Files")` → `0x21080(bool)`；允许则取 **`0x475b0(4)` = `-datadir` 值** 交 `Storm!270`（E-0006 已证 = 设 base path）；再按开档表 `0x6fb59000`/`0x6fb59008`（各 2 项，priority 2，槽缓冲 `0x6fbb7fe0`/`0x6fbb7fe8`）+ `"War3Patch.mpq"`（index 8，priority 6）逐项 `Storm!266`；首项失败即 `0x277c0(3)`；`Storm!267("(teen)")` 探测命中则 `Storm!253` 关闭并对 index `0x12`/`0x13` 走 `Storm!293` 重开（TFT/ROC 双档优先级）；末了读偏好 id 6（默认 2）交 `0x21140` → 返回 1。
  2. **版本闸 `0x29470`**：`0x29930` 探版本（读 `0x6fb592f4`，`0xff` 则对 i∈{0,1} 试 `0x29ba0(i)`，命中即存）→ `0xff` 走 `0x277c0(0xff+5=0x104)`；否则 `0x475a0(3)`（`-classic`）与 `0x475b0(5)`（`-loadfile`）联合判断：路径以 `.w3g` 结尾（`Storm!572` 取扩展名 + `Storm!509` 比较）→ `0x2f2830(路径, &hdr, 0,0,0,0)` 经出参取首 4 字节，与魔数 **`0x57415233`（"3RAW"）** 比较决定 `0x6fb592f0`（不等 → 0 = ROC），末了把版本号写入该全局。**这闭合 E-0008 的 `DAT_6fb592f0` 来源**：它由命令行回放文件嗅探得到，不是编译期常量。
  3. **渲染闸 `0x27e20`**：注册表 `Gfx Fullscreen`/`Gfx SwTNL`/`Gfx OpenGL`（`Storm!423`）打底，命令行 `-fullscreen`(7)/`-window`(8)/`-swtnl`(2)/`-opengl`(1)/`-d3d`(0) 覆盖（`0x475a0`），再 `0x1455f0`/`0x2c060` → `0x278e0(后端, fullscreen, &out)`（返回 1 才继续）→ `0xe2f70(后端, 0x6f153710, out, swtnl, 0, 版本)`，结果落 `0x6fbb80d8` 并做非空校验（**推断**为渲染设备对象：该函数在 E-0011 的 `0x6f0e2xxx` 设备族内，逐参未证），随后读偏好 `0x0d`/`0x06`。
  4. **末闸 `0x272a0`**：`0x29ab0`（DataStore 读取 + 两字段比较，`==2` 且 `==0x13`）为真时要求 `0x156330` = **`GetSystemDefaultUILanguage()`**（动态解析，失败回退 `GetSystemDefaultLangID`）∈ `{0x0804, 0x1004, 0x0c04}`（简中/新加坡/繁中），否则 `0x277c0(5)`。失败路径的退出码实参逐点核实：`0x27fc5` 为 `xor ecx,ecx`→0、`0x28057` 为 `lea ecx,[eax+5]`（eax=0）→5。
- **主运行段 `0x28064..0x280d3`（12 处 call，收尾 `mov eax,1; ret`）**：`0x4f0d0`（→`0x4efe0` + `jmp 0x48b90`）→ `0x52b40`（空 `ret` 占位）→ `0x48b20(1)`（写全局 `0x6fbb8430`，同值即短路）→ `0x48da0`（`GetSystemTime`→`SystemTimeToFileTime`、`0x4b850` 构造 `"FileCache\\%s"` 前缀路径、补 `\`、再 `0x156990` 枚举 `*.pre`）→ `0x49720("war3mapMap.blp")`、`0x49720("war3mapMap.tga")`（`Storm!590` intern + `0x6fbb8474` 表 + `Storm!507` strdup 落 `[ebx+0x14]`，断言行 `0xad7`/`0xad8` 于 `Storm\H\stpl.h`）→ `0x57390(2,0)`（`0x56a60`/`0x58a50`/`0x5b2a0`/`0x59af0` 四连 + 尾跳 `0x5e410`）→ `0x57210(1, 0x6f027700, 0x6f0280e0, 1, 3)`（尾跳 `0x5df90`）→ `0x57b70(0x6f029530, 0)`（尾跳 `0x59ba0`，写全局对 `0x6fbb88ec`/`0x6fbb88f0`）→ `0x2fbe0`（`0x1a6f20` + `jmp 0xf1e90`）→ `0x2b490`（置 OK 事件）→ `0x28b50`（读偏好 `0x48`/`0x10..0x14`、拼 `"TutorialIn"`、调 **`0xe3210`** = E-0022 的引擎初始化入口 + `0xe3360`/`0x14dc60`/`0x14de20`/`0x25a70`）→ 返回 1。
- **交叉锚**：`0x6f0280e0` 即 E-0010 定位的 FrameDef 装载链入口（Engine.cpp:0x1e1）——它属于**启动注册的回调**，不是无条件执行；`0x6f027700` 是另一回调（体内 16 连 init，含 `0x214220`/`0x210310`）；`0x6f029530` 是第三处（`jmp 0x3594a0`）。三处均为 `.text` 函数指针，故「回调表」不是数据表而是函数指针三元组。
- **Storm 命令行选项族（本条新闭合并名词号 4 个）**：`0x475d0` = `Storm!476(9, 0x6f952b30)` + `Storm!479(0,0)`。`Storm!479` 体内 `GetCommandLineA()` → 解析器；`Storm!476` 体内按 `{flags, index, name*, pad}`（16B）遍历、`flags=0x20000` 即带值；`Storm!472(index)` 返回 int、`Storm!474(index, buf, cap)` 返回串——`0x475a0`/`0x475b0` 正是这两个的一行包装（后者用内置缓冲 `0x6fbb8328`，cap 0x104）。**九项依次为** `d3d`/`opengl`/`swtnl`/`classic`/`datadir`/`loadfile`/`gametype`/`fullscreen`/`window`，其中 `datadir`/`loadfile`/`gametype` 带值。由此 `0x475a0(3)` 读的是 `-classic` 开关、`0x475b0(5)` 读的是 `-loadfile` 的值——上面四道闸里的 3/4/5/6/7/8 全部落实为**命令行开关号**，不再是裸数字。
- **落地实现**：`crates/war3/src/boot.rs`——`observe(&PeImage)` 长度精确走查门控体，返回 `encoded_len`/`instructions`/`calls`（含 `via_thunk` 与 `dll!符号`）/`phases`（门控·注册命名·初始化/四闸·失败收尾·主运行段，按 RVA 分区）/`exits`（含 eax 常量）/`instance_event`/`ok_event`/`app_title`/`app_build`/`pref_selector`/`map_resources`/`registered_code`/`options`（9 项含 `takes_value`）；形状与**位置契约**不符即报错（`Shape`/`CallOrder`/`Missing`），不静默降级。`gamemain` 只需把 `text_span`/`insn_len`/`thunk_symbol` 开放为 `pub(crate)` 供复用。
- 验证：`cargo test --workspace` 全绿 **88 项**（本条新增 `tests/boot_e0039.rs` **9 项**：语料身份、边界与三出口 eax、调用序逐项 + 五个 Storm 桩、单实例具名事件与门控三连、应用标题/构建号、偏好 All 装载、四道闸顺序与失败路径阶段、主运行段 12 处 call + 两资源名 + 三函数指针、9 项命令行开关与带值项）。
- 适用范围：门控体的静态结构与**一层**被调方；命令行选项族的**语义与表内容**。不含运行期行为（事件/注册表/设备创建的实际结果），也不含 `Storm!476` 解析器内部文法（只证 `GetCommandLineA` + 表驱动）。
- 未决：① Storm `460`/`469`/`565`/`567`/`568` 的内部语义（只知是注册名/构建号/回调）；② `0x155010` 与 `0x155830(0x32)`→`0x6fbdac04` 的用途；③ `0x29ab0` 读的 DataStore 是哪个文件/键（`==0x13` 字段语义）；④ `0x57210` 五参的真实签名（`jmp 0x5df90`）；⑤ `0x48da0` 枚举的 `*.pre` 是什么档、被谁消费；⑥ **`-datadir` 缺省时 Storm 如何回落到安装根**——E-0037 已证启动壳写 `InstallPath`/`GamePath`（Storm!425），本条只证 Game.dll 把 `-datadir` 交给 `Storm!270`；两者之间的接线（`Storm!474(4)` 的默认值来源）仍未证，是 E-0037 未决③的另一半。

### E-0040 字体 G3 前置：本地静态锚点清单（部分证据，2026-11-10）

- 目标：字体加载、配置名解析、字形生成与渲染链的取证入口；本窗只做调研，不写行为代码、不触他窗 BLP/FDF 刀面。
- 身份复核：War3.exe SHA-256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`；Game.dll SHA-256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`，与基准一致。
- 原始输入：本地 Game.dll PE 字节；依赖 E-0033 `Pe` 文件后备边界换算。解析器 `evidence/parsers/probe_e0040_fonts.py` v1 → `evidence/summaries/e0040-font-anchors.txt`；74 条含 font/ttf/otf/freetype 的可打印 ASCII 串，36 个串地址在 `.text` 有绝对地址字节候选。串扫描可能包含相邻可打印前缀，未将前缀剥除并冒充真正串起点。
- 静态事实：`FRIZQT__.TTF` @ `0x6f95d410`（候选字节位置 `0x6f0ca25e`、`0x6f175ebc`）；`fonts\\` @ `0x6f962d94`、`Fonts` @ `0x6f962d9c`；`MasterFont` @ `0x6f97756c`；`FontTexture` @ `0x6f951c8c`；`IGxuFontGlyph.cpp` @ `0x6f95d714`。仅证实这些串存在，不判定默认字体、字体搜索序或 API 实现。
- REA 依赖：`evidence/jobs/job-e40-font-xrefs.json` 是只读 xrefs 配方，不含 open_binary，不自动切换共享目标；须确认热桥当前为上述 Game.dll 后才投递。当前 `rea-job.mjs --status` 实际返回驱动未运行、桥冷、队列 7 项，遵守不冷启、不投队列、不终止共享进程。
- 验收输入/预期：同哈希二进制重复运行解析器，摘要与 job 确定性一致；后续 REA 必须读取 content[].text JSON/normalized_result，确认字符串引用所属函数，再针对加载/字号/字形/纹理链反编译；资源侧须提取真实字体映射配置、档内路径、字体文件哈希与覆盖关系，才能闭合契约。
- 未决：上述候选不是解码指令或已证 xref；字体配置来源与回退序、首屏实际字体、字号/缩放/度量/字距、编码、字形栅格化、atlas/混合状态均待证。未读取字体资产，不宣称 G3 完成。
- 验证：本地解析器运行成功，重复生成摘要 SHA-256 一致；本刀仅证据脚本/摘要/job/登记，无产品源码变更，未运行 test/build，不宣称工程验证通过。

#### E-0040 资源侧补充（2026-11-10，部分证据）

- 目标：核对字体静态串与原版配置的真实对应，补充 G3 资源依赖；实现范围仅 `probe_e0040_font_resources.py` 与摘要，不改产品源码。
- 解析器：`evidence/parsers/probe_e0040_font_resources.py` v1，复用 E-0009 Archive 的 hash 查询/解密，在调用前检查压缩扇区标记，仅接受未压缩或 0x02 zlib；0x08、single-unit 和非法区间显式留未决。当前不接 E-0025 explode 转录，不能据此宣称原版/产品不支持 0x08。
- 原始输入：安装目录四个 MPQ；逐档完整 SHA-256、档内路径、解出长度与完整 SHA-256、原始配置行号及 Latin-1 一对一字节映射均在 `evidence/summaries/e0040-font-resources.txt`。枚举顺序只是独立扫描顺序，**不代表运行时覆盖顺序或有效资源选择**；同名 locale 的选择仍沿用 E-0009 查询，不宣称完整 locale 枚举。
- 已读事实：war3.mpq 的 `UI\war3skins.txt`（30997B，sha256 `f5d6a21259d178023172c0c3f1055cac4c01a39e26d2408b0317658c717e83e4`）第225–230行，与 War3Patch.mpq 同路径（43953B，sha256 `53cedda87d59c6d27ad2d30680d37faa410d37e9917c00b21d473cce9eed70c7`）第315–320行，均将 MasterFont/MessageFont/ChatFont/EscMenuTextFont/InfoPanelTextFont/TextTagFont 指向 `Fonts\dfst-m3u.ttf`。这证实配置原值，**尚不能认定首屏最终字体**。
- 未决：War3xLocal.mpq 同路径配置、war3.mpq 的 `Fonts\dfst-m3u.ttf` 与 `Fonts\FRIZQT__.TTF` 均命中 0x08，本探针未解码，未取得字体内容哈希。需复用已取证 explode 解码链补解析，再闭合覆盖顺序与配置消费函数；不能把 Game.dll 的 FRIZQT__.TTF 字符串当实际首屏字体。
- REA 状态复核：驱动未运行、桥冷、队列8项；未冷启、未投递、未切目标。Game.dll SHA-256 再次复核与 E-0040 一致。
- 验证：探针两次运行成功，摘要 SHA-256 均为 `90f289a86094ce08a5007f2b5380b0c149f2b5d17bafb5b940e7dc5d9e5e05c8`；无字体资产落盘或入库。未运行产品 test/build，不宣称 G3 闭合。

#### E-0040 explode 接入与异常登记（2026-11-10，部分证据；覆盖上一轮未解码状态）

- 目标与范围：字体资源探针 v2 接入 E-0025 `Explode` 转录，逐扇区解密、按 0x02/0x08 分发并严格核对每扇区输出长度；不改共享解码器，不改产品行为代码。验收预期为可重复提取、长度符合 MPQ 表，且异常不得标绿。
- 依赖：Storm.dll SHA-256 `f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb`、Game.dll 同基准，动前复核一致。原始表来自 `out-20261110033000-e6-explode2-h7nt.json`（SHA-256 `ddfb96d2d88486bb8f525da5e4432ae3e0fc88bd8f8a3957bcedd767099507ff`）与 `out-20261110045010-e22a-explode3-eive.json`（`b986ff9d8dff053aabe99189fc3216e54915b79b010abfeb95756fe855cfc8c8`）；读取 content[].text JSON 的 normalized_result.bytes_hex，拒绝外层 isError。
- **异常阻塞**：War3xLocal.mpq 的 `UI\war3skins.txt` 解码输出43817B，长度校验通过，但原始输出呈 `NUL+asterFont`、`NUL+essageFont`、`Esc+NUL+enuTextFont`；未判定是资产原值还是转录/表/位流错误。长度正确不足以证明内容正确。摘要明确保存 NUL 与数量，所有经过 explode 的内容哈希均标 CANDIDATE ONLY。
- 候选输出（非已验证资源身份）：war3.mpq `Fonts\FRIZQT__.TTF` 62316B、sha256 `0ca43e9c2b136abcdbdcd662c6ca97d86df81562aafd02f960c4da7197ac24a6`；`Fonts\dfst-m3u.ttf` 6221576B、sha256 `0bf602680db2a1334fbd128b77c4151efddf5c748c22e95a89c637a7ff40de0a`；二者前四字节均00010000。未以字体签名或长度倒推解码正确，不据此实现字体。
- 验证：v2 两次运行成功且摘要 SHA-256 一致；这只证明确定性与长度检查通过。无产品 test/build、无字体资产落盘。未决：以已入库 Storm 反编译复核字面解码与表构建分支，再与已有 Rust 解码路径/原版读取作独立交叉验证；首屏字体、覆盖顺序与消费函数仍未闭合。

#### E-0040 位缓冲初始化勘误与修复契约（2026-11-10）

- 原始证据：`evidence/raw/out-20261110032926-e6-explode-8pex.json` SHA-256 `87da2a5c1d655713ec63894766a9800a222fb6e56740346b0eb30274b5ed961c`，result[0] 的 content[].text JSON / normalized_result：FUN_15001ae0 明写 `*(uint *)(param_3+0x14)=(uint)*(byte *)(param_3+0x2236)`，其后 `+0x18=0`、输入索引=3。Storm.dll 动前 SHA-256 与基准一致。
- 缺陷：E-0025 Python 与 Rust 转录把初始 buf 写成0，遗漏载荷 byte2；两实现共享同一错误，不能彼此充当独立正确性证明。本窗认领 `crates/war3/src/mpq/explode.rs` 的初始化一行修复与针对性回归，不碰他窗 uidref/BLP/lib.rs。
- 验收输入/预期：五字节载荷 `[0,4,0xa5,0,0]` 构造后必须 buf=0xa5、avail=0、pos=3；将 byte2 改成0则 buf=0。由原始入口赋值直接确定，不依赖文本观感。现有全套测试仍须通过；若旧真档锚冲突，先核原始证据，不为了绿灯更新期望。
- 本窗资源探针已用局部子类按该证据初始化 buf；本地化两份文本 NUL 数归零。旧字体候选哈希作废，新候选为 FRIZQT `8f798feb09a0e9dc97daf0a54b52a9a1a7b4cf7103fcb2aa1566ab36ac4dc41c` / dfst `da03874db48b05256fe961f56783f388bd37617eaf1791981fcfb3bbcd73aafb`；完整内容正确性仍待独立读取验证。

- E-0040 修复验证补记：产品 `explode.rs` 已按原版入口修复 buf 初始化；新增首个字面字节回归（payload `[0,4,0x82,0,0]` 应返回 `A`，依据入口赋值与读符号原始伪码）。`cargo check -p war3` 通过。`./war3rs.ps1 test` 实际执行：新增回归通过，但共享树他窗 `uidref::tests::nested_and_layer_bodies_are_walked` 因 FDF ParseError 失败（14通过/1失败），因此不宣称全套通过、不修改他窗文件。首轮回归类型误写 Option，已改为 read_sym 实际返回类型 Result 并重跑。后续需待他窗修复后复验完整测试。

> 上条所述 `uidref::tests::nested_and_layer_bodies_are_walked` 的 ParseError 已由第七窗修复（测试构造串缺 `Frame "KIND" "NAME"` 的 kind 实参，属测试用例自身的语料形态错误，非解析器缺陷）；修复后该用例与全量套件见 E-0042 验证行。

### E-0042 UI 资源引用闭包：66 档 FDF 静态引用与四档在档性（已验证，2026-11-10 第七窗/零桥本地实现线）

- 目标：`war3.mpq` sha256 `0516a94a…2c74799c`（451,831,950B）内 `UI\FrameDef\FrameDef.toc` 63 名单 + 3 模板档 = 66 档 FDF；覆盖序 `war3.mpq`→`War3x.mpq`→`War3xLocal.mpq`→`War3Patch.mpq`（E-0003）。本条**零桥**：未投共享队列、未切分析目标。
- 解析：`evidence/parsers/probe_e0042_uidref.py` v3（引号感知剥 `/* */` 与 `//`）→ `evidence/summaries/e0042-uidref.txt`（确定性重生成、无时间戳）。第二实现是 Rust `fdf` AST 抽取（`crates/war3/src/uidref.rs`）；两侧在**逐条清单**上互证（同源 559 行全等），不是只对计数。
- 键集合（语料实测 13 键，不外扩）：IncludeFile 57、BackgroundArt 15、BackdropBackground 200、BackdropEdgeFile 117、Backdrop{Top,Bottom,Left,Right,Corner}File 各 4、HighlightAlphaFile 36、File 28、FrameFont 77、Font 9 —— 合计 **559** 条，覆盖 63/66 档（另 3 档无任何被抽键）。
- 形态分布：**路径 292**（贴图 277 + 模型 15）、**裸名 124**（唯一贴图名 56 个：`ConsoleTexture01`/`EscMenuBackground`/`EscMenuBorder` 等）、**字体名 86**（仅 3 个符号 `MasterFont`/`InfoPanelTextFont`/`EscMenuTextFont`）、**Include 57**（仅 3 个目标档 = 3 个模板 FDF）。`Unclassified` = 0。
- **在档性（119 个唯一路径）**：原名命中 **88**；仅 `.mdx` 候选命中 **11**（11/11 是 `.mdl` 引用，全在 `war3.mpq`）；四档全缺 **20**。缺失名单逐条入测试常量：`UI\Widgets\{Heavy,Light}Border{BackGround,Top,Bottom,Left,Right,Corners}.blp`、`UI\Widgets\Button{BackGround,Top,Bottom,Left,Right,Corners}.blp`、`UI\Widgets\Glues\GlueScreen-Button-BorderShort.blp`、`UI\Widgets\Glues\GlueScreen-PlayerButton-BorderRight.blp`。这 20 项是**路径类真缺**：MPQ 名哈希大小写不敏感，四档逐一哈希查找均未命中，`.tga` 变体亦不存在。
- **双实现互证抓到两处探针缺陷（方法沉淀）**：v1 只跳 `//`，把 `/* … */` 内整段被注掉的按钮定义算进清单（585）；v2 补块注释却未处理「`//` 行注释里出现 `/*`」，误开块注释吞掉后续真代码（554）；v3 两类注释同趟状态机后 **559**，与 AST 侧逐条相等。**585/554 两个中间数不是语料事实，不得引用**；这也说明「两实现互证」必须比到清单级，只比计数会漏。
- 首屏锚（G2 资源侧最小输入集）：`UI\FrameDef\Glue\MainMenu.fdf` 28 条（BackdropBackground 7 / BackdropEdgeFile 7 / BackgroundArt 2 / FrameFont 11 / IncludeFile 1），路径类**零缺失**（2 个模型走 `.mdx` 候选）。
- 落地实现：`crates/war3/src/uidref.rs` —— `RefKey`（13 键 + `from_name`/`as_str`）、`RefKind`（`Include`/`ModelPath`/`TexturePath`/`TextureName`/`FontName`/`Unclassified`）、`Ref{source,key,value,kind}`、`is_path`、`collect`（走 Frame/Element/Layer 全层 + `IncludeFile`；`StringList` 不入引用）、`model_extension_variant`（只生成候选名）、`presence(&[Archive], &CryptTable, path)`（只查哈希表、不解压）。`lib.rs` 增 `pub mod uidref;` 一行。
- 验证：**冻结 worktree**（`git worktree add --detach`，基 `617cafc` + 本刀 3 文件，独立 `target`）跑 `./war3rs.ps1 test` → **19 个测试二进制 / 99 项全绿，EXIT=0**（本刀新增 10 项：`tests/uidref_e0042.rs` 6 项 + 模块单测 4 项；基座 89）。主工作树当时被他窗 `fdf_registry_e0041` 半刀阻塞（其用例断言失败），故按 `docs/COLLABORATION.md`「提交态验证存疑 → 冻结 worktree」取数；`testdata` 以目录联接挂入、用毕仅删联接（语料本体复验完好）。`./war3rs.ps1 build` 未单独跑（本条为只读解析，改动仅新增模块；release 构建由后续提交统一覆盖）。
- 适用范围：**静态引用抽取与在档性判定**。不含引用语义（值→对象/坐标/绘制序/层级）、不含名字类解析表、不含运行时装载路径与覆盖优先级。
- 未决：① `.mdl` 与档内同名 `.mdx` 并存是否等于原版装载时的扩展名替换（须模型装载路径 REA）；本条只记现象，`model_extension_variant` 不冒充规则；② 56 个裸贴图名与 3 个字体名 → 实际档的映射表位置未证（字体侧接 E-0040 线）；③ 20 个缺失路径是否原版数据自身悬空（MPQ listfile 不全，无法反证「档内另有未列名文件」，但逐名哈希查找已覆盖该名本身）；④ `File` 键在 1.27 语料 28/28 全为裸名，是否存在带路径形态须看后续档/补丁。

### E-0041 fdf::registry 模板注册表实现（已验证，2026-11-10 第七窗后/零桥本地实现线）

- 目标：E-0023 AST + E-0024 语料约束 + E-0027 代码级判据的**产品化**。纯本地，无新 REA。
- 实现：`crates/war3/src/fdf/registry.rs`——两遍构建（前向引用合法，E-0024）+ 四项结构校验：重名拒绝 / INHERITS 目标解析 / **跨类拒绝**（关键字级 Frame/Texture/String 同类——E-0027 "conflicting types" 硬拒的结构等价）/ 环检测（沿链步数上限=定义数）。`chain_depth` 暴露继承链深。属性拷贝/子帧克隆语义不解释（E-0027 未决 33 施加函数体）。
- 语料锚（`crates/war3/tests/fdf_registry_e0041.rs`，66 档全量）：定义 305 名零重名；顶层带模板 41（深度 1×40 + 2×1，最深链 ResourceTextTemplate）；整库校验通过（零跨类/零未解析/零环）；WITHCHILDREN 仅 Frame 宿主（注册表层复核）。
- 过程注记：初版 `chain_depth` 将「链走完」误用 `?` 传播为 None——`?` 只该用于「查无此名」，链终须显式 `return Some(d)`（教科书级 `?` 语义坑，测试锚当场抓出）。
- 验证：`./war3rs.ps1 test` 全绿（本窗 3 单测 + 语料锚 1；全库 60+ 项），release build 绿。
- 适用范围：结构层校验（语料等价）；不构成施加算法实现。
- 未决：33 个每类型施加函数体（属性拷贝集/WITHCHILDREN 子帧克隆——WC 语义的产品化待此）；+0x48 位掩码初始化规则；处理器表插入点枚举。

### E-0044 MPQ 开档面 266/268/293 + 档案表插入序 + Game.dll 开档参数普查（已验证，2026-11-10 第五窗/取证线，零桥）

- 目标：`Storm.dll` sha256 `f8f519cf…7d408e63eb`（334,312B，image_base `0x15000000`）；`Game.dll` sha256 `e04d1716…7b09d0c3a`（13,187,048B，image_base `0x6f000000`）。本条为 E-0038 未决①（MPQ 266/293 覆盖优先级）的收口：主体为零桥（本地 PE + 长度精确线性解码，未切分析目标），REA 侧复用**已热**共享桥补 Game.dll 伪码互证（见「REA 互证」条，未冷启、未切目标）。
- 产物：`evidence/parsers/probe_e0044_mpq_priority.py` → `evidence/summaries/e0044-mpq-priority.txt`（确定性重生成、无时间戳，sha256 `b264484f…3e3dcfac`，连续两次运行同哈希）；**231/231 项机器断言全过，exit 0**。共用解码器本窗补 `0x69/0x6B`(imul)、`0xA8/0xA9`(test al/eax)、`0xF3 0F 6F/7F`(movdqu)、`0xF7 /4../7`(mul/imul/div/idiv)；重跑 E-0034 摘要 `git diff` 为空。
- **Storm!266 开档（`0x22820`，4 参 / 全部 `ret 0x10`）**：入口清 `*out` 并经 `movsx/neg/sbb/and` 验 name 非空，失败 `SetLastError(0x57)` 返回 0；`EnterCriticalSection(0x1504c2fc)`；`CreateFileA(name, 0x80000000, 1, NULL, 3, 0, 0)`；`0x25c` 档案对象，路径拷贝上限 `0x104`；`+0x10c`=文件句柄、`+0x118`=arg2（插入序键）、`+0x110`/`+0x114` 由 flags 位与查找结果派生；flags bit0=1 且查找结果 0 → 错误 `0xf` 返回；末尾调 `0x20af0` 并入链，返回值即 `0x20af0` 结果（成功 1 / 头解析失败 0）。
- **Storm!268 查/建档（`0x22d20`，4 参 / `ret 0x10`）**：返回码 **0 失败 / 2 文件或对象已就绪 / 1 新建嵌套档案**；先 `0x1f850` 查表并 `cmp eax,0x2`；失败分支经 `0x20600` 池分配；嵌套分支置 `+0x110=0xffffffff`、`+0x118`=查表结果、`+0x144=1`、`+0x14c=0`，并 `inc [parent+0x148]`。
- **Storm!293 重开（`0x22ae0`，5 参 / 全部 `ret 0x14`）**：mode 由全局 `0x1504c44c` 的 bit0/bit1 与档案链头 `[0x150494bc]` 派生；调 268 → `cmp [esi+0x110],0xff` → `0x21610` 关闭 → 重算 mode → `0x1f030` → `0x22820` 重开（`266(name=edi, arg2=[ebp+0x10], arg3=[ebp+0x14], out=[ebp+0x18])`）；嵌套路径测 `[+0xc]&0x1ff00`，冲突错误码 `0x3ee`，`0x25c` 对象、`+0x118=[ebp+0x10]`、`+0x14c=parent`，`0x20af0` 入链后返回 1；失败返回 0。
- **档案链插入序（`0x20af0`）**：自链头 `[0x150494bc]` 起，沿 `[edi+4]` 找首个 `[node+0x118] <= 新键`（`cmp`+`jle` 停），在哨兵 `0x150494b8`/该节点之后做双向链拼接（`[node]`/`[node+4]`），故**链表按键值降序，等键新节点排在旧节点之前**；`0x1f850` 查档同样自链头沿 `[node+4]` 依次尝试 → 键值降序即查找优先序。另有负证据：`0x20af0` 读头 `0x1000` 字节并校验 `MPQ\x1a`，失败走 `0x1e480` + 错误 `0x8510006c`。
- **Game.dll 归档闸 `0x20e20` 开档参数普查**：第一表 `0x6fb59000`=`[War3.mpq, War3X.mpq]` → `#266(name, idx 0/1, flags 2, &slot)`；第二表 `0x6fb59008`=`[NULL, War3XLocal.mpq]` → 循环 idx=2/3（`lea eax,[esi+2]`）；**两循环都先 `test ecx,ecx; je` 跳过 NULL 槽**（`0x20e77/0x20e79`、`0x20ea7/0x20ea9`），故 idx=2 根本不调 `#266`，实际只开 idx3=War3XLocal.mpq（flags 2）。`War3Patch.mpq` idx=8、flags=6；`#266` 调用点共 3 处（两循环各 1 + Patch 1），**仅第一表 idx=0 失败致命**（`0x277c0(3)`；`test esi,esi` + `jcc32 0x20f51`），其余静默。`#267("(teen)",&out)` 命中 → `#253(out)` 关闭 → 对 `t.mpq/tx.mpq` 以 idx 0x12/0x13、flags 6 走 `#293`（5 参：0, name, idx, 6, &slot），`#293` 调用点 1 处。
- **覆盖方向（由上述字节事实直接得出，不外推）**：`(teen)` 命中时 `tx.mpq(0x13) → t.mpq(0x12) → War3Patch.mpq(8) → War3XLocal(3) → War3X(1) → War3(0)`；未命中时 `War3Patch.mpq(8)` 先于三个已开基础档。注：idx2 为 NULL 槽、被循环跳过，不在链上。
- **勘误（对 E-0039 归档闸行的修正）**：E-0039 记「`0x6fb59000`/`0x6fb59008`（各 2 项）」易被读成两表各开 2 档；实测第二表 idx2 槽为 **NULL**、循环直接跳过（不调用 `#266`，也不触发空名 `0x57` 路径），故本闸实际只开 **War3/War3X/War3XLocal** 三档基础档。`War3_low.mpq`/`War3X_low`/`War3_med`/`War3X_med` 指针确实存在于 `0x6fb59010..`，但 `0x20e20` 不读这些槽，不得据表内容外推为已开档。
- **REA 互证（`job-e37-installroot.json`，热桥 9 调用 304 ms）**：`evidence/raw/out-20261110082416-e37-installroot-a73w.json`（sha256 `191403f2…3ecefdde14`）的 `procedure_pseudo_code 0x6f020e20` 与上述字节普查逐项吻合（两循环 NULL 跳过、`#266` 参数、`#267/#253/#293` 顺序、末了偏好 id 6 → `0x23e00/0x23ed0/0x21140`）。**口径警告**：伪码对序号导入 thunk 省略实参（`Ordinal_474()` 显示无参、`FUN_6f021080()` 不显 ECX），不可据此判「无参」；实参一律以字节为准（本探针已把闸前段与两桩纳入断言）：① `#423` 前段为 `test eax,eax; cmp [ebp-4],ebx; setne bl; mov ecx,ebx; call 0x21080`，即「#423 成功且值非 0」的布尔经 ECX 进入 `0x21080`；该桩=`DAT_6fbb7ff8=ECX; 0x497d0(); Storm#263(-(DAT!=0)&3)`（callee `0x6f1205ec`=#263）。② `cmp [ebp-4],0` 命中才 `mov ecx,4; call 0x475b0`（-datadir 槽 4），返回串首字节非 0 才 `#270`（callee `0x6f120616`=#270）；该桩=压 `0x104/&DAT_6fbb8328/ECX` 调 `Storm#474` 后返回 `&DAT_6fbb8328`（callee `0x6f1206ee`=#474）。故 **E-0039 的「`0x475b0(4)`」与「#423→`0x21080`(bool)」均成立**；本条初版曾据伪码判其不成立，属误读，已按字节纠正。③ callers：`0x21080` ← `0x6f020e20`/`0x6f1fbb70`；`0x475b0` ← `0x6f020e20`/`0x6f027dd0`/`0x6f029470`（静态 E8 扫描 4 处：`0x20e5a`/`0x27dd9`/`0x27dfc`/`0x294a8`）。④ `search_strings("InstallPath|War3Path|Program Files|Warcraft III")` 在 Game.dll 命中仅 `Warcraft III*` 族 19 条，**无 InstallPath/War3Path/Program Files**（与 E-0038 负证据一致）。
- 验证：`python evidence/parsers/probe_e0044_mpq_priority.py` exit 0、231/231 断言通过，摘要两次重生成 sha256 一致；REA 互证走共享热桥（`--status` 热、队列空），job 返回 9 调用 304 ms，raw 已入 `evidence/raw/`。本刀仅解析器/摘要/登记（另含共用解码器增补），无产品源码变更，未运行 test/build，不宣称工程验证通过。
- 适用范围：Storm 开档/重开 API 的**静态字节结构**、档案链插入与查找顺序、Game.dll 归档闸的**静态开档实参**。不含 `0x1f850` 内部路径匹配算法，不含 flags 位的语义命名，不含运行期实际读取覆盖结果。
- 未决：① flags bit1/2/4 的语义命名未证，仅记录取值与分支；② `+0x118` 在 293/268 嵌套路径上的二次含义（266 中为插入序键，268 嵌套置查表结果）未统一，须单点取证；③ `0x1f850` 内部查找/路径拼接（前缀、`+0x154`、`+0x258` 状态）未逐支解；④ MPQ 内容读取时的**实际覆盖结果**未运行期验证，本条只证链序与开档参数；⑤ Storm 侧 REA（`job-e38-mpq-priority.json`）需把共享桥从 Game.dll 切到 Storm.dll（冷导入约 9–10 分钟且会打断他窗 Game.dll 目标），该 job **未提交**，待共享会话允许时再取；⑥ Storm#263/#474 的序号语义未命名（仅见 Game.dll 侧 thunk 与实参形状）。

### E-0043 MPQ 压缩槽 0x01/0x40/0x80 取证 + 单块单元/扇区 CRC 补齐（已验证，2026-11-10 第七窗/零桥本地线）

- 目标：`Storm.dll` sha256 `f8f519cf…7d408e63eb`（334,312B，image_base `0x15000000`，`.text` RVA `0x1000..0x40c00`）；语料四档 `war3.mpq`/`War3x.mpq`/`War3xLocal.mpq`/`War3Patch.mpq`（magic 均在档首）。本条**零桥**：本地 PE + 复用 E-0034/E-0037/E-0038 长度精确解码器，未投共享队列、未切分析目标。
- 产物：`evidence/parsers/probe_e0043_markers.py` → `evidence/summaries/e0043-mpq-compression.txt`（177 行，sha256 `db124ea9…db47bd7e22`，连续两次运行同哈希）。
- **分发表逐字节定案**（此前只有 E-0006 的伪码转述 `0x150421b0 起 {mask,func} 对`）：表体实为 **5 对、地址 `0x15042190..=0x150421b7`**，`{mask, func}` 按 8 字节升序排列：

  | mask_slot | mask | func_slot | func | 语义 |
  |---|---|---|---|---|
  | 0x15042190 | 0x40 | 0x15042194 | 0x15014850 | 未取证（入口已定） |
  | 0x15042198 | 0x80 | 0x1504219c | 0x150148d0 | 未取证（入口已定） |
  | 0x150421a0 | 0x01 | 0x150421a4 | 0x15014980 | 未取证（入口已定） |
  | 0x150421a8 | 0x02 | 0x150421ac | 0x150147d0 | zlib 1.1.3（E-0006 已转录） |
  | 0x150421b0 | 0x08 | 0x150421b4 | 0x15014700 | PKWARE explode（E-0025 已转录） |

  五个 func 全落 `.text`（`0x1000..0x40c00`）；mask 集合恰为 `{0x01,0x02,0x08,0x40,0x80}`。**命名纪律**：`0x01`/`0x40`/`0x80` 只有「表项存在 + 入口地址」是事实，算法语义未取证，本条不按行业常识命名。
- **消费语义（FUN_15015bf0 伪码 + 上述表地址互证）**：初值 `param_3 = &func@0x150421b4`，`param_3 -= 2`（`uint*` → −8B）推进、循环条件 `0x15042193 < param_3` → **按地址从高到低逆序消费**；`(marker & 0x34) != 0` 直接 `return 0`（`0x04/0x10/0x20` 三位非法）；方法数 = 置位数（`0x08`→`0x02`→`0x01`→`0x80`→`0x40` 顺序计入）；单法且缓冲区不重叠时原地走，多法时先 `FUN_15015e50` 取工作区、按逆序逐级应用并在 `param_1`/工作区之间乒乓，收尾 `memcpy` 回目标并写回长度；`SComp.cpp:0x647` 为工作区释放侧断言。
- **函数体形状（零桥反汇编，未解完不猜）**：`0x40` 与 `0x80` 是 **13 条同形包装**——`push 1` / `push 2`、`push [ebp+0xc]`、`push [ebp+8]`、`edx=[esi]`、`call 0x15820`、`[esi]=eax`、`ret 0xc`，即同一个被调 `FUN_15015820`（**仅通道数实参 1/2 之差**，E-0006 的「0x80/0x40 未取证」由此收窄为「同一函数的 1/2 通道变体」）；`0x01` 是**独立**函数（44 条、`mov eax,0x3a84` 建 14,916B 栈帧、`call 0x3ef00` 栈探测、`[ebp-0x3a7c]=0x20` 32 项计数、不调 `0x15820`）。`FUN_15015820` 从 `0x15820` 起线性解出 **29 条**后在 `0x15873` 遇 `0x66`（操作数尺寸前缀，当前解码器未覆盖）**停下**，前段可读事实为：`[ebp-0x1c]/[ebp-0x18]=0x2c`、`edx=src+2`、`movsx eax, word [edx]` 按 `[ebp+0x10]` 次数把 16-bit 值读进 `[ebp-0x24+ecx*4]`、`cmp edi,2` 分支——**每通道 16-bit 初值 + 通道数实参**的形态，但完整算法体未闭合，不据此实现。
- **真档标记直方图（四档 10050 个压缩单元逐块读首扇区/单元首字节）**：

  | 档 | 扇区 zlib 0x02 | 扇区 explode 0x08 | 单块单元 zlib | 原样存储 | 空档 |
  |---|---|---|---|---|---|
  | war3.mpq（10709 块） | 6368 | 30 | 34 | 4252 | 0 |
  | War3x.mpq（5867 块） | 2612 | 3 | 24 | 3203 | 1 |
  | War3xLocal.mpq（1135 块） | 3 | 753 | 0 | 379 | 0 |
  | War3Patch.mpq（770 块） | 709 | 0 | 0 | 61 | 0 |
  | **合计** | **9692** | **786** | **58** | **7895** | **1** |

  语料出现过的标记集合 = **`{0x02, 0x08}`**；非法位 `marker & 0x34` 0 例；**一扇区多法（多位置位）0 例**；`0x01`/`0x40`/`0x80` 合计 **0 例**。容器清点：安装内真 MPQ 恰 4 个；`Movies/` 下 9 个 `*.mpq` 实为 **RIFF/AVI 裸流**（首 4 字节 `RIFF`，无 MPQ magic）；`Maps/` 0 文件——故不存在被漏扫的第 5 个容器。
- **产品化（只做有真样本可验的）**：`crates/war3/src/mpq/mod.rs` 新增 `0x01000000` 单块单元路径（偏移处一条 `{标记,载荷}`、无扇区表；`disk_size`=压缩后长、`real_size`=解开后长）、`0x04000000` 扇区 CRC 注记（表体 `4*(n+2)`，偏移项仍是前 n+1 个，故按表取值不变）、`real_size==0` 空档直返空、flag 常量族与 `MARKER_ENTRY_RVA`/`marker_entry_rva`；标记分发抽为 `decompress_marked`，报错文案携带已定案的入口 RVA 与零样本事实（不再写「槽未取证」）。**剔除的真实缺口**：58 个单块单元文件（`(PC)*.html`、`war3x.txt` 等）此前按扇区族读，把标记字节当首个偏移项，必然越界报错——**这 58 个文件此前一律打不开**。
- **三个槽不实现（明确结论，非遗漏）**：`0x01`/`0x40`/`0x80` 无真档样本 → 无真档验证途径 → 按仓库「不猜测」纪律不落解码器；`0x100` 整档 explode 直解、一扇区多法链式同为 0 样本，一律显式报错。
- 验证：冻结 worktree（基 `58a7b44` + 本刀 2 文件）`cargo test --workspace` **108 项全绿 / EXIT=0**（基座 103，本刀新增 5：`mpq_e0043` 直方图逐档断言、目标槽零样本、单块单元内容锚（2918B 与 954B + `<!DOCTYPE HTML PUBLIC` 头）、`(listfile)` 529,368B/10,682 行 + `(attributes)` 299,860B（版本 100/flags 7）、分发表五槽 RVA）；`cargo build --workspace --release` 绿。主工作树 `--workspace` 未跑（他窗 WIP 在途），本刀不自称覆盖。
- 适用范围：分发表结构、分发合法性与顺序、四档语料的标记分布、单块单元与扇区 CRC 的读法。**不含**三槽算法体、`0x100` 直解语义、链式逐级缓冲的实现等价性。
- 未决：① 三槽算法体（`FUN_15015820` 需先补解码器 `0x66` 前缀；`FUN_15014980` 的 0x3a84 栈帧内 32 项表语义未解）；② `0x01`/`0x40`/`0x80` 的算法命名（现仅有入口地址，命名须函数体证据）；③ 一扇区多法的乒乓缓冲与工作区 `FUN_15015e50`/`SComp.cpp:0x647` 释放语义（语料零样本，无法验证）；④ 单块单元 + `0x20000` 密钥调整的组合无语料样本（本条按同一条密钥规则实现，未验证）；⑤ `0x100` 整档直解的可验证样本来源（需非本安装语料，或原版归档构造实验）。

### E-0049 War3.exe 外层启动序：CRT 启动体定界 + blizzard.ax 指纹=SHA-1 真档命中 + 0x46C214 消费链（部分证据，2026-11-10 第八窗/零桥本地线）

（命名注记：本条探针/摘要文件名前缀 `e0046` 为投递时先起名；登记时 E-0046 已被渲染窗 BLP 全链条目占用，顺延为 E-0049。文件名按 spool 互查纪律不改。）

- 目标：`War3.exe` sha256 `487622df…2c7ee5e0f2`（514,536B，动前复核一致）。本条**零桥**：本地 PE + E-0035/E-0034 解码器并集（只读 import），扩展形态全收在本探针（`fs:`/`lock`/`rep` 串/shld/shrd/cmpxchg/xchg/acc-imm8/ALU r/m,r 族/`0x11`），共用解码器文件零改动、重跑 E-0034 输出不受影响（本刀未触其输入）。
- 解析：`evidence/parsers/probe_e0046_boot_outer.py` v1 → `evidence/summaries/e0046-war3-boot-outer.txt`（确定性重生成、无时间戳，双跑 sha256 `1044d4c7…b87f93` 一致；宿主定界与引用宿主验证全程 stderr 留痕，失败原因不吞）。
- 事实①（入口序与宿主定案，闭合 E-0034 未决「0x4469 是否 WinMain 等价物」）：EntryPoint RVA `0x45ab` = `call 0x4d74`（**`__security_init_cookie` 形态**：0xbb40e64e 基准 + GetSystemTimeAsFileTime/GetCurrentThreadId/GetCurrentProcessId/QueryPerformanceCounter 混合，写 `0x4690b8`/`0x4690bc`）→ `e9 +0` 落 `0x45b5` = **CRT 启动体**（`push 0x14`(20B alloca)+`push 0x462098` → `call 0x4b30` = SEH/alloca 前导助手；`call [0x45c304]`=`__crtGetShowWindowMode`；`mov eax,fs:[0x18]` TEB；`lock cmpxchg [0x476e3c]` 堆初始化自旋）。**`0x4469` = 21 字节小包装**（`neg/sbb/neg/dec`=布尔取反，call 0x43c0，`ret@0x447d`）——**E-0034「调用点 0x46d5 位于以 0x4469 为序的函数体内」勘误**：0x4469 函数体止于 0x447d，前向覆盖 0x46d5=False；**宿主实为入口启动体 `0x45ab`**（显式候选覆盖验证通过：0x45ab 线性流直达 0x46d5 与 0x46da；向后再无任何 `55 8b ec` 宿主能覆盖，50 候选全部先 ret）。启动体止于 `0x472c ret`；`0x472d` 起为 **jmp 进入的退出路径**（ret 后边界候选验证通过，0x472d..0x4768）。0x4469 非 WinMain——它是启动体内的一个普通小助手；WinMain 语义（若有）在 Game.dll 侧，不在壳内。
- 事实②（blizzard.ax 指纹=SHA-1 文件校验，闭合 E-0034 未决「20 字节指纹生成算法与来源」）：**`0x27b0`=SHA1_Init**（五常量 0x67452301/0xefcdab89/0x98badcfe/0x10325476/0xc3d2e1f0 逐一入档；28B 上下文=8B 位计数+20B 状态）；**`0x2610`=Update(ctx,ptr,len)**（shld/shr 位级补齐）；**`0x26d0`=Final(ctx,out)**（/GS 保护，体内 0x274d/0x275a 两处尾调 Update 复用）；**K 常量 0x5a827999/0x6ed9eba1/0x8f1bbcdc/0xca62c1d6 各 6 命中**=展开版变换（0x28ee..0x2dee）+紧凑版（0x2e90..0x2f44），无常量表（立即数内联）。**桩内流水线**（0x22a7..0x2318）：`push ebx,ebx; lea eax,[ebp-0x94]→push; lea eax,[ebp-0x90]→push; push "blizzard.ax" → call 0x4336` = **thunk `jmp [Storm.dll!#279]`**——Storm!279("blizzard.ax",&ptr,&len,0,0) 把文件读为内存块 → SHA1_Init(`[ebp-0x8c]`) → Update(ptr,len) → Final(out=`[ebp-0x2c]`) → **比较循环 0x2343..0x2352：`[ecx]=[ebp-0x18]`(常量) vs `[edx]=[ebp-0x2c]`(摘要)，esi=0x10 递减 4×4=16 字节**。桩内 20 字节常量提取（5 处 `c7 45` 写入，写入序=内存升序）**逐字节等于 E-0034 登记值**，且**==sha1(blizzard.ax) 全 20 字节**（真档：606,208B，文件 sha256 `a5274155…841ece5`，sha1 `ad904e77…6afceede`），比较循环只覆盖前 16 字节（h0..h3），第 5 字 h4 在档不比较。**门控语义定案：blizzard.ax 的 SHA-1 完整性校验，前 16 字节命中才走 LoadLibrary("blizzard.ax")+DllRegisterServer**（E-0034 的可选前置分支从「指纹」落实为「文件摘要校验」）。安装目录**实存 blizzard.ax**，本机该门控为活分支。
- 事实③（0x46C214 消费链，闭合 E-0034 未决「0x46C214 被谁消费」）：全 .text 引用 3 处，全部分类归属——`0x46da mov [0x46c214],eax`（宿主=入口体；紧跟 `cmp [0x46c218],0`→为零则 `push eax; call [0x45c290]`=`MSVCR120!exit`）；`0x4733 mov [0x46c214],eax`（宿主=退出路径 0x472d：`mov esp,[ebp-0x18]` 恢复帧→`mov eax,[ebp-0x24]`(保存的主返回值)→存 0x46c214→`cmp [0x46c218]`→`push eax; call [0x45c294]`=`_exit`→`cmp [0x46c210]`→`call [0x45c298]`=`_cexit`→`mov eax,[0x46c214]`→`call 0x4b75`(SEH 展开)→`ret@0x4768`）；`0x4757 mov eax,[0x46c214]`（同宿主）。**0x46C214=CRT 启动体主返回值槽**：存储 2 处、消费 2 处（exit/_exit 实参与启动体返回值）。对 E-0035「返回值不能当退出码」的精度补正：字节面上该值**确实作为 exit/_exit 实参传递**（`[0x46c218]==0` 分支），GameMain 恒返 0 → exit(0)；`[0x46c218]`/`[0x46c210]` 两标志的写侧与语义未逐源取证（留未决）。
- 事实④（启动体其余已证面）：0x4b30=SEH/alloca 前导（push 0x404b89+push fs:[0]+按 `[esp+0x10]` alloca+/GS cookie 0x4690b8，0x4b68 `mov fs:[0],eax` 装帧，0x4b75 配对卸载）；0x4324=断言报错面（`"War3EXE.cpp"` 行 0xa9）；0x2200=前置桩（0x229d 调用）；0x4769 起 `mov eax,0x5a4d; cmp [0x400000],ax` =MZ 头自检函数（未展开）。
- 互证：0x2150 唯一调用点 0x22a2 在桩内（E-0037 记载复现）；`"blizzard.ax"`@0x45c9f4 串与 E-0034 登记一致；K/Init 常量为公开 SHA-1 数学值（仅作比对期望，结论出自本档字节）。
- 适用范围：静态结构、算法形状与调用序 + blizzard.ax 真档摘要命中。不含 Storm!279 内部实现、运行期实际执行路径、退出路径两标志的写侧。
- 实现：本刀纯取证，无产品源码变更，未运行 test/build（无产品变更不涉工程验证）。
- 未决：① Storm!279 语义与 blizzard.ax 的 Storm 侧读取路径（Storm 侧反编译；与 E-0014「Game.dll FDF 装载用 Ordinal_279 检档」的同序号消费须互证——两处消费形状差异大，疑非同一语义，留 Storm 侧定夺）；② `[0x46c218]`/`[0x46c210]` 两标志的写侧与语义（exit 跳过条件）；③ h4 不比较是否有第二比较点（未再扫到他处引用常量块尾 4 字节）；④ 0x4769 MZ 自检函数用途；⑤ blizzard.ax 缺失/被篡改时的运行时实际路径（本机摘要命中，不走失败分支，未运行期验证失败文案）。

### E-0050 FDF 处理器子系统静态表本地提取：7 张词法器/DFA 表 + INHERITS 施加分发表 33 槽（部分证据，2026-11-10 第九窗/本地线 + 4 份共享桥投递）

- 目标：`Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（13,187,048B，image_base `0x6f000000`），探针内置断言复核一致。**表提取面零桥**（本地 PE + 直读 `.data` 文件后备区，不占桥）；同一窗另投 4 份 REA job（见下「REA 投递」段），复用共享热桥、未冷启、未切分析目标。
- 产物：`evidence/parsers/probe_e0050_fdf_tables.py`（sha256 `696b0f2d…4c14e850`）→ `evidence/summaries/e0050-fdf-tables.txt`（9,476 行 / 175,014B，sha256 `b6b41fa1…be0c1407`，**断言 34/34**，连续两次运行同哈希、无时间戳）。job 配方 4 份已入库并**全部投毕**：`job-e50a-handlerreg.json`/`job-e50b-inherits-apply.json`/`job-e50c-factories.json`/`job-e50d-unresolved-resolve.json`。
- **编码纪律坑（入档）**：初版摘要由 Windows 控制台码页落盘为 **GBK + CRLF**，与仓内其余摘要（UTF-8 + LF）不一致——`grep` 直接判为 binary 跳过，sha256 也无法按「重跑即复现」复算。探针现强制 `sys.stdout.reconfigure(encoding="utf-8", newline="\n")`，重定向结果即入库文件；本条 sha 为 UTF-8/LF 口径（旧 GBK 版 sha `cfd54a90…7decca81`，内容除新增自足段与断言行格式外一致）。
- **表族物理面（窗口边界取自 E-0014/E-0019 在库伪码的访问域与相邻表基址差值，非猜测）**：

  | 表 | RVA / 项数 | 非零 | 值域观察 | 区段 sha256（前 8） |
  |---|---|---|---|---|
  | A `DAT_6fb59910` token 描述池 | `0xb59910` / 1980 u32 | 1976 | max `0x10b` | `469b27fa…` |
  | B `DAT_6fb5b7f0` 接受区间对 | `0xb5b7f0` / 1780 | 1777 | max `0x7b7` | `cf3184fc…` |
  | C `DAT_6fb5d3c0` DFA next | `0xb5d3c0` / 2712 | 2711 | max `0x6f2` | `34061c08…` |
  | D `DAT_6fb5fe20` DFA check | `0xb5fe20` / 2712 | 2617 | `[0]=0xffffffff` | `f026a926…` |
  | E `DAT_6fb62880` DFA default 链 | `0xb62880` / 1780 | 1778 | max `0x6f2` | `7135941e…` |
  | F `DAT_6fb64450` DFA 行基址 | `0xb64450` / 1779 | 1778 | max `0xa97`（`[4]=0x897` 首个 ≥`0x800`） | `886b1e95…` |
  | G `DAT_6fb6601c` 接受位掩码 | `0xb6601c` / 8B | — | `01 02 04 08 10 20 40 80`（u32 `0x80402010`/`0x8040201`） | `5ac9831b…` |

  区段 sha 全值见摘要各节「sha256(区段)」行。
- **H. INHERITS 施加分发表**（`PTR_FUN_6fb66028`，RVA `0xb66028`）：**33 槽全解 + 终哨 `@0x6fb660ac = 0x1bf`**；槽 0=`0x6f06e990`、槽 1=`0x6f06ea10`、末槽 32=`0x6f08e5c0`。与 E-0027 登记原文「表 33 槽全读…槽 33=`0x1bf` 终哨」逐值一致，槽序与 E-0015/E-0030 的 33 型注册序同序（本条只验槽位与地址，不解释槽语义）。
- **结构交叉自校（探针断言全过）**：`next[]`/`check[]` 各 2712 项 = 装包界 `0xa97`(2711)+1 哨兵；`check[]` 槽值全部落状态域 `[0, len(rowbase))`；`rowbase[]` 全部 ≤ `0xa97`（空行以 `0xa97` 编码 → 守卫永不命中，实测 **236/1779** 行为空行）；`default[]` 槽值为状态 id 或失败态 `0x6f2`；失败态 `0x6f2`(1778) < rowbase 项数 1779（失败态行可安全寻址）。
- **运行时无后备复核**：`0xbb8a7c`/`0xbb8a98`/`0xbb8aa0`/`0xbb8c04`/`0xbb8c08`/`0xbb9094` 六 RVA 在档内**均无文件后备**（`rva_to_off` 返回 None），与 E-0035 口径一致：处理器哈希表/关键字位图运行时构造、不在档内。
- **REA 投递（本窗 4 份，共享桥热 pid 16212、队列 0、目标未切）**：

  | job | raw（`evidence/raw/`） | 体量 | sha256 | 结果 |
  |---|---|---|---|---|
  | `job-e50a-handlerreg` | `out-20261110095916-e50a-handlerreg-w888.json` | 52K | `f35ba8ce…fe26e27b` | 5 址 xrefs 全返：`0x6fbb8a7c` **5 处**（含 `0x6f0027e0`）、`0x6fbb8a98`→`0x6f0655b8`、`0x6fbb8aa0`→`0x6f0655a3`、`0x6fbb8c04`→`0x6f06d8ad`、`0x6fbb8c08`→`0x6f06d74a`（后四址引用点均落在 `0x6f0655xx`/`0x6f06d7xx` 分发器与词法驱动区，与 E-0014/E-0019 已登函数域相容） |
  | `job-e50b-inherits-apply` | `out-20261110095921-e50b-inherits-apply-41j5.json` | 2.9M | `da6d0c86…f1a8fc74` | 33 址批量反编译：**10 得伪码 / 23 procedure 未解析**（`total 33, succeeded 10, failed 23`） |
  | `job-e50c-factories` | `out-20261110095928-e50c-factories-e57j.json` | 76K | `da113a4c…156c1651` | **34/34 得伪码** |
  | `job-e50d-unresolved-resolve` | `out-20261110100119-e50d-unresolved-resolve-9zk1.json` | 468K | `e7302c59…5a484fd8` | 23 址逐个 `resolve_containing_procedure` + 16B `read_bytes`：**23/23 `found:false, reason:"not_in_procedure"`**，字节全在档 |

  **判定（重要，勿误读）**：e50b 的 23 项失败**不是桥故障、也不是地址非法**——是 Ghidra 库里这些 `.text` 地址**没有函数定义**（间接调用目标未被自动分析覆盖），因此拿不到伪码；字节在档不等于已定义过程，**不得据槽地址推断"它们是函数起点"**。补齐路径：先用字节级解码定界（E-0049 解码器并集）或建函数后再取伪码，属下一窗刀面。e50b 的 10 项成功项地址已写入摘要未决 1。
- 互证：段表 6 段（`.text`/`.rdata`/`.data`/`_RDATA`/`.rsrc`/`.reloc`）逐项与 E-0028/E-0035 登记口径相等；表窗口终点 `0xb66028` 落在 `.data` 文件后备段 `[0xb59000, 0xbb8000)` 内；分发表地址与 E-0026 分发体 `FUN_6f072f00` 一致；三条表访问语义来自在库 raw `out-20261110042734-e11-lineproc-ouci.json`（未新投会话）。
- 适用范围：静态表物理布局、项数与值域；施加分发表槽位与终哨；零后备判定。**不含**任何函数体语义、表项字段含义、DFA 状态机推进规则。
- 实现：本刀纯取证，`src/` 零改动，未跑 test/build（无产品变更不涉工程验证）。
- 未决：① 33 个每类型施加函数体（E-0027 未决）：`job-e50b` 已投，**10/33 得伪码**（地址见摘要未决 1），**23/33 未定义过程**（e50d 定界，`not_in_procedure`），属性拷贝集/WITHCHILDREN 子帧克隆语义仍开；② 34 个工厂函数（`0x6f073bc0`、`0x6f0768a0..0x6f077830`）：`job-e50c` 已投、**34/34 得伪码**，函数体语义解析与 E-0019「32 工厂↔23 包装逐对映射」仍开；③ 处理器 TS 哈希表插入点：`job-e50a` 已投（xrefs `0x6fbb8a7c/98/a0/c04/c08`），注册点判定未做，E-0027「插入不经对象直址、注册点未枚举」仍开；④ 逐表字段语义：A/B/E/F 只有物理布局与值域约束，表角色由 E-0014/E-0019 伪码访问语义推得，字段级含义未坐实；⑤ DFA（C/D/E/F）状态机推进规则未解（仅长度/值域/空行编码约束）；⑥ 装包界 `0xa97`=2711 与失败态 `0x6f2`=1778 取自伪码常量，为何取该上界、失败态为何单列未证；⑦ 上述六个运行时构造 RVA 的构造时机与写入方未取证。
- 提交刀面：探针 + 摘要 + 4 份 job + 4 份 raw + 本条登记，共 **10 新增文件 + 本文**；不触 `src/`、不触他窗 `docs/matrix.md`。4 份 job 已按共享桥纪律投毕（桥热、队列 0、目标保持 Game.dll，未切 Storm、未冷启）。


### E-0054 INHERITS 施加链委派边四则 + 共享尾块 + Ghidra 助记符交叉（部分证据，2026-11-10 第十一窗/零桥本地线 + 共享桥 1 job）

（命名注记：本面主刀归第十窗在途文件族——probe_e0051_inherits_apply.py / e0051-apply-disasm.txt / e0052 前缀工厂映射，其 20:32:43 先上共享桥 job-e51a-calib；本窗 20:35 进场，按「以在途代码量定归属」让主面，仅登记其摘要层级边节未覆盖的增量。编号规划：E-0051=BLP 解码器（第十窗 20:32 认领）、E-0052/E-0053 预留给第十窗工厂映射与 INHERITS 主面登记，本条取 E-0054。本窗 job 前缀 e51a 与对方 e51a-calib 撞前缀，全名不同（-decode-xcheck 后缀），spool 互查不受影响。）

- 目标：`Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（探针每次运行内置断言复核）。
- 产物：`evidence/parsers/probe_e0054_inherits_delegates.py` → `evidence/summaries/e0054-inherits-delegates.txt`（1,213 行，sha256 `3599b785…f454d945`，双跑同哈希、无时间戳）。
- **增量事实一（四条委派边，对方 e0051-inherits-apply.txt「三、施加链层级边」只收 call 边，以下 jne/jmp 形态均漏）**：
  1. **BUTTON（0x6f080e30）=守卫委派包装**：`test edx,edx; je 出口; cmp ecx,edx; jne 0x6f080100`——src 非空且 dst≠src 时**委派 CONTROL 施加器全链**，零自有拷贝（13B 体）；
  2. **RADIOGROUP（0x6f0879c0）同形守卫委派→CONTROL**（0x6f080100）；
  3. **SIMPLETOP（0x6f08d610）同形守卫委派→FRAME**（0x6f06ea10）——SIMPLE 族挂进主族的横边；
  4. **LISTBOX（0x6f089210）=自有拷贝后尾跳委派**：先 call SPRITE 族拷贝集（标量对 +0x1b8/+0x1bc/+0x1c0/+0x1c4、串成员×1），后 `jmp 0x6f080100` 进 CONTROL。
- **增量事实二（共享尾块 0x6f08dcd0..0x6f08ddba）**：SIMPLECHECKBOX（0x6f08df20，call SIMPLEBUTTON 后 jmp 入）与 SIMPLESTATUSBAR（0x6f08e090，call SIMPLEFRAME 后 jmp 入）共用；SIMPLEBUTTON（0x6f08dc20）自身另 call 之×3——该块归属（SIMPLEBUTTON 体内尾段 or 独立子程序）未定。
- 随附全 33 槽摘要表：own 段区间 / 标量拷贝对下界（`mov reg,[esi+X]→mov [edi+Y],reg` 机械提取；0x6f1205ce/0x6f120688 疑 CRT 块拷贝族搬运的范围不在内）/ 串成员数（call 0x6f0512e0 形状）/ 助手聚合（0x6f0512e0 串成员拷贝原语←15 槽、0x6f0516f0 串取值带空串回退 0x6f950d90←多槽）。
- REA：job `evidence/jobs/job-e51a-decode-xcheck.json` → raw `evidence/raw/out-20261110123527-e51a-decode-xcheck-h1qr.json`（sha256 `17a88c6f…65a2e1610`；open_binary+game127.snapshot 热桥复用 + 3 址 inspect_native_instruction，191ms）。
- 互证：e50d raw 23 前缀逐字节断言全过；e50b 10 伪码形态对照（TEXT 伪码偏移面 ⊇ 本表标量对——差集即块拷贝族搬运面）；**三地址 Ghidra 12.1.4 助记符与本地解码器逐条一致**（0x6f0812f0=PUSH ESI、0x6f08d610=TEST EDX,EDX、0x6f08df4d=JMP 0x6f08dcd0）。
- 适用范围：静态结构、调用与委派形状、拷贝对下界。不含：属性逐名语义、块拷贝范围语义化、0x6f0512e0/0x6f0516f0/0x6f1205ce/0x6f120628 函数体、共享块归属、WITHCHILDREN 语法位对接（E-0027/E-0050 面）、运行时行为。
- 提交刀面：探针+摘要+job+raw 共 4 新增文件 + 本条登记；不触 `src/`、不触 `docs/matrix.md`（INHERITS 行由主面登记刀更新）、不触第十窗任何在途文件。

### E-0055 构造基族 + PROFILE/FileCache 子系统面 32 函数定案（部分证据，2026-11-10 第十二窗/共享桥线，登记时顺延自 e52 投递名）

（命名注记：本窗三份 job/摘要在投递时以 e52 起名，登记时发现 e0051/e0052/e0054 文件面已被三窗在途占用（BLP 写码窗已在认领段落 E-0051、工厂映射窗占 e0052 前缀、零桥反汇编窗落 E-0054），按「先落条目得号」不抢活跃面、顺延取 E-0055；job 与摘要已随号改名，raw 三份按 spool 互查纪律保留 e52 前缀不改名。）

- 目标：`Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（共享热桥 driver.pid 4256，目标保持 Game.dll 未切换、未冷启；每份 raw subject 内置同哈希断言）。
- REA：3 份 job（`evidence/jobs/job-e55a-basefam.json`/`job-e55b-basefam2.json`/`job-e55c-basefam3.json`）→ raw `out-20261110123028-e52a-basefam-xlru.json`（153K，`26882a59…`）/`out-20261110123418-e52b-basefam2-z48m.json`（53K，`31276b04…`）/`out-20261110123642-e52c-basefam3-md11.json`（22K，`9e3bccb0…`）——批量反编译 10+19+3 = **32/32 全得伪码**。另含本地零桥直读 2 处（DAT_6f964a00、DAT_6f95d420）。
- 解析：`evidence/summaries/e0055-basefam.txt`（自足版，含全部结论依赖的伪码摘录与浮点/表值换算）。
- **构造基族层级链定案（E-0020 三分族未决闭合）**：`CFrame(FUN_6f0a0b80)` 下四支——`CDialog(FUN_6f0abdc0)`（对话框族 17/18）直挂 CFrame；`CModelFrame(FUN_6f0a3de0)`→`CBackdropFrame(FUN_6f0a4700)`（=CDialog +0x168 的 0x1dc=476B 子对象，**对话背景是模型帧**）；`CSpriteFrame(FUN_6f0a2c20)`→`CControl(FUN_6f0bddc0)`→`CListBoxWar3(FUN_6f288a90)`（第三族=屏 21 CTeamColorMenu 的基类，**列表框型菜单**）。全部经 vftable 符号+双槽写入+基构调用三重钉死；CDialog 分配签名 `Ordinal_401(0x1dc,"CDialog.cpp",0x10,0)`。
- **尾组四函数翻案（E-0015「疑日志/追踪面」不成立）**：FUN_6f0998e0=标志位+键盘焦点安装（callee FUN_6f09c170 分配 `KEYBOARDFOCUSCONTEXT` 0x40B 挂全局环 PTR_LOOP_6fb66340）；FUN_6f318130=**CFadeTimer 构造**（父类 FUN_6f055c90=**CObserver**）；FUN_6f7c0290=**CEventTimer 构造**；FUN_6f7c0690=侵入式链表节点 {next,prev~} 初始化（E-0017 同族编码）。屏 2-16 十五屏尾组=焦点上下文+淡入/事件计时器。
- **PROFILE 解析主体 FUN_6f1897f0 定案（E-0026 未决闭合）**：四段——①Profile.cpp 池缓冲节点（{+0 next,+4 prev~,+0xc 容量,+0x10 长度,+0x14 数据}，`Ordinal_401(max(4,cap)+0x14,"Profile.cpp",0x7b,0)`）+memcpy+NUL 终止；②TLinkedList 摘链/头插 this+0x34；③**UTF-8 BOM（EF BB BF）跳过**；④六态状态机：态0 行首→`Ordinal_508(p,"//",2)==0` 注释行（**"//" 注释集由本地直读 .rdata 0x963e00=`2f 2f 00 00` 定案**）/`[` 节/键起点；态2 `]` 终止节名；态4 `=` 终止键名记值起点；态5 行尾发 `FUN_6f18bde0(键,值)`。**节名指针走 EDX 寄存器传参**（Ghidra 丢局部，由 FUN_6f189b20 的 in_EDX 消费反推闭合）。
- **值语法与双层哈希（本刀最重结构定案）**：FUN_6f18bde0 逗号切分+双引号感知（引号段可含逗号且剥引号）→ 逐 token `FUN_6f189b20(EDX=节,键,替换标志,值)`：节表查/建（FUN_6f18b590，128 桶 TAllocatorHashTable）→ 节内键表查/建（FUN_6f18b500）→ KEYVALUE 链表尾插（池分配具名节点 `s___AUKEYVALUE_ProfileInternal___`，{+0x18 值串,+0x1c next}）——**一键多值**。同形哈希查找模板全仓现 6 实例（+FUN_6f04c1d0/6f04c0d0 FileCache 侧）：mask=this+0x24、桶=this+0x1c+8+(hash&mask)*0xc、Ordinal_590 哈希、Ordinal_509(p[5],名,0x7fffffff) 复核、+4 补码链。
- **装载域句柄族定名 FileCache（E-0026「内部句柄族」闭合）**：FUN_6f048c10(&len,mode)——临界区对 FUN_6f1577e0/158440（Enter/LeaveCriticalSection）+哈希查缓存项；借用路（mode≠0 且 DAT_6fbb84e8）FUN_6f04bd10 建节点 `*(node+0x18)=1`；拷贝路 `Ordinal_401(项长+1,"FileCache.cpp",0x284,0)`+memcpy（缓存条目 {+0x18 数据,+0x1c 长度}）；错误路径走 Ordinal_279（E-0014 已知检档）。FUN_6f049800 关闭：缓存拷贝走 Ordinal_403 释放，否则 **Ordinal_280=Storm 文件句柄关闭（与 281 成对，Game.dll 调用形状侧钉死；逐参归 Storm 侧刀）**。FUN_6f1891f0=先节后键两跳薄包装。
- 池分配器 FUN_6f04d150（CDataAllocator.cpp）：`Ordinal_401(count*size+4,名,行,0)`+空闲链+可选 memset——KEYVALUE/LAYERNODE/KEYBOARDFOCUSCONTEXT 三种具名节点同源。FUN_6f0ca0f0=CScreenFrame 声音槽获取（0x174B 引用计数对象存 this+0x170+slot*4，槽参 DAT_6f95d420[slot]；本地直读该表={0x251c,0x2422,0x2ee,0x1f4,0,0} 非指针，0x2422=第三族 ctor 第三实参、0x2ee=CDialog 选槽比较字，同族数值互联而语义未证）。FUN_6f0c9a30=CLayer::LAYERNODE 追加（this+0x16c 链表查重+头插）。
- 新序号形状（调用侧；本体在 Storm 未取证）：**508** `(s,"//",2)` strncmp 族注释前缀、**509** `(a,b,0x7fffffff)` 相等复核、**571** 单字符空白/行判定（isspace vs newline-only 二读未决）。浮点初值：CListBoxWar3 0.02f(+0x230)/0.0125f×4(+0x200..)、CFadeTimer 0.01f(+0x30)、CBackdropFrame 0.025f(+0x1b8)。
- 互证：E-0020 三分族调用链逐环命中（e0016-ctors 三调用点在档）；E-0026 装载域五未决闭四（余 281 逐参）；E-0015 尾组翻案但分布面不受影响；E-0021/E-0025 bnserver `//` 注释/逗号多值/引号包裹语法面相容；Ordinal_401 家族新补 4 处编译单元/行号。
- 适用范围：静态结构与调用序。不含运行时行为（消息循环/焦点流转/声音播放/淡入推进）。
- 未决：① Ordinal_571 二读（isspace→值截断于首空白 vs newline-only→值=整行）——**实现侧不得二选一**，等 Storm 侧 571/508/509/280/281 定案（storm127.snapshot 在库）；② CControl 三尾件（FUN_6f0be2d0/6f0be300/6f0a1290）与 CDialog 面四件（FUN_6f0bcca0/6f0ca670/6f0bd520/6f0bd630）体未取证；③ KEYBOARDFOCUSCONTEXT 内部五函数与 PTR_LOOP_6fb66340 消费面；④ DAT_6f95d420 数值语义与 this+0xa8 写入方；⑤ PROFILE 持久化写侧（沿 E-0026，无地址锚）；⑥ CBackdropFrame 模型装载与 CModelCinematic 面的消费关系。
- 提交刀面：3 job + 3 raw + 1 摘要 + 本条登记；不触 `src/`、不触 `docs/matrix.md`、不触他窗在途（blp/lib.rs/Cargo/probe_e005*/e0051/e0052/e0054 文件面）。

### E-0052 帧工厂两层体系定案：注册表工厂(IFDFile.cpp) × 分配包装(FrameDef.cpp) × 构造族 RTTI 三层映射（部分证据，2026-11-10 第十一窗/零桥本地线）

（命名注记：本条文件面 `probe_e0052_factory_mapping.py`/`e0052-factory-mapping.txt` 于 20:31 起在树，E-0055 窗登记时已见并顺延让号（其注记「登记时 e0052 已被工厂映射窗文件面占用」）；登记时 E-0051/E-0054/E-0055 已由他窗落库，按「先落条目得号、以提交序为准」本条取 E-0052。）

- 任务/范围：收口 E-0050 未决②（34 工厂函数体语义 + E-0019「32 工厂↔23 包装逐对映射」）与 E-0019 未决（三层逐对映射、默认工厂语义、行 117 离群 0x8fc 对象身份）。
- 目标二进制及哈希复核：`Game.dll` sha256 `e04d1716…7b09d0c3a`（探针内置断言，93/93 全过；段表 6 段与 E-0028/E-0035/E-0050 口径互证）。**零桥**：不投共享队列、不占 REA 会话；IFD 构造带（0x6f06f-0x6f08e，E-0051 刀面）让路不解码，本地解码仅限 0x6f0a2-0x6f0bb 构造族入口前 0x100B。
- 输入（全部在库）：`evidence/raw/out-20261110095928-e50c-factories-e57j.json`（E-0050 投递，34/34 工厂伪码）+ `evidence/summaries/e0015-frametype-registry.txt`（33 型注册序）+ `evidence/summaries/e0015-framedef-handlers/`（E-0016 断言簇 93 体）+ `evidence/summaries/e0002-rtti-all-classes.txt`（RTTI 普查互证）。
- 产物：`evidence/parsers/probe_e0052_factory_mapping.py` → `evidence/summaries/e0052-factory-mapping.txt`（259 行，sha256 `65b76e6c…cb361b`，断言 93/93，连续两次运行同哈希、无时间戳，UTF-8/LF）。
- 事实①（两层工厂体系，e50c 伪码逐函数核过）：33 型注册表工厂各自 `Ordinal_401(size,"IFDFile.cpp",line)` 分配 **IFD（帧定义）对象**（尺寸 0x50-0x220，行号集合=={0x155..0x1b5 步进 3} 恰 33 值一型一行；注册序与源码行序 3 处相邻倒挂 SPRITE/MESSAGE/TEXT、LISTBOX/STATUSBAR）后调 IFD 构造；**断言簇分配包装创建运行时帧对象**（FrameDef.cpp 行 48-133，尺寸 0x124-0x8fc，构造族 0x6f0a2-0x6f0bb）——两层构造带不相交，33 工厂无一调用断言簇地址。
- 事实②（**E-0019 勘误 23→25**）：93 体语料重推导分配包装得 **25 个**——E-0019 表 23 行逐行被覆盖，另有两行同形真包装漏登：行 72（0x1f4→FUN_6f0b12e0）与行 99（0x16c→FUN_6f0abdc0，包装 0x6f08ef00，伪码逐行复核同形）。行号步进缺口 54/60/90 非分配体。
- 事实③（**类型 id 线索贯穿三表**，断言核过）：33 工厂传给 IFD 构造的字面实参逐一等于注册槽位 id（0..32）——注册表主表（E-0015）、IFD 构造实参、INHERITS 施加分发表（E-0026/E-0050 槽序=注册序）共用同一 id 空间。
- 事实④（默认工厂 0x6f073bc0 伪码转录）：调 FUN_6f07f950 + FUN_6f07f860(0x2c) 后比较 in_ECX==0x189（**E-0015 未决「终哨 0x189 语义」首证消费点**），命中写 [param_2+0x28]，恒返 0xff；Ghidra 丢寄存器实参，完整语义留未决。
- 事实⑤（构造族 → vtable → RTTI 正向链，本地字节验证非语义解释）：25 个构造入口前 0x100B dword 候选按 dword(vt-4)→COL(sig==0)→TypeDescriptor(+8 `.?A*`) 链验证，**25 主 vtable 类名与注册表 25 型命名层一一对应**（剥 C 前缀+Frame 后缀容忍；类侧零剩余、型侧恰余 8 型 BASE/CONTROL/EDITBOX/FRAME/HIGHLIGHT/SIMPLEMESSAGEFRAME/TEXT/TEXTBUTTON）：行48=CButtonFrame↔BUTTON、行51=CBackdropFrame、行57=CCheckBox、行63=CSlider、行66=CScrollFrame、行69=CScrollBar、行72=CRadioGroup、行75=CListBoxItem、行78=CListBox、行81=CStatusBar、行84=CSpriteFrame、行87=CMessageFrame、行93=CModelFrame、行99=CDialog、行102=CMenu、行105=CPopupMenu、行108=CChatDisplay、行111=CTextArea、行114=CListButton、**行117=CSimpleTop（0x8fc 离群对象身份就此闭合）**、行121=CSimpleFrame、行124=CSimpleGrid、行127=CSimpleButton、行130=CSimpleCheckbox、行133=CSimpleStatusBar；全部命中 E-0002 RTTI 普查。次级 vtable 命中=内嵌事件成员（CheckBoxChangeEvent/TRefCnt、ListBoxItemDoubleClick/SelectedEvent、MenuSelectionChangedEvent、ListButtonValueChangedEvent）。
- 互证：同址构造的类归属与 E-0055 Ghidra vftable 符号独立同判（FUN_6f0abdc0=CDialog、FUN_6f0a3de0=CModelFrame、FUN_6f0a4700=CBackdropFrame、FUN_6f0a2c20=CSpriteFrame）——本刀 RTTI 字节链与 E-0055 符号面两法互证；行号集合与 E-0016 注册表分布相容。
- 适用范围：两层创建架构、25 包装全表、类型 id 线索、RTTI 类名归属、默认工厂字节面。**不含**：IFD 构造函数体语义（0x6f06f/0x6f08 带）、IFD→运行时包装的桥接调用链（命名层双射不等于调用链闭合）、无包装 8 型的运行时创建路径、构造体内部层级（E-0055 面）。
- 实现：纯取证刀，`src/` 零改动，未跑 test/build（无产品变更不涉工程验证）；探针断言 93/93 + 双跑同哈希为验证结果。
- 未决：① IFD 构造函数体语义与其 vtable/虚方法（疑「按定义实例化运行时帧」的桥）——多数地址落 E-0051 刀面带内，让路；② 33 型↔25 包装的桥接调用链（IFD 虚方法→包装）未取证，不得据此宣称运行时创建路径闭合；③ 无包装 8 型的运行时对象创建路径（CTextFrame/CEditBox/CTextButtonFrame/CFrame/CSimpleMessageFrameLine 在档 RTTI 但非 25 包装目标）；④ 默认工厂 FUN_6f07f950/FUN_6f07f860 两助手体与 0x189 完整语义；⑤ FrameDef.cpp 行 54/60/90 缺口语句；⑥ 每构造多 vtable 命中的存储偏移未提取（首命中=主基为登记假设）；⑦ SSE 前缀（f3/66/f2+0f）在 E-0049 解码器并集外（0x6f0a3c20@+0x14 movss 实录），构造族全解需补解码器。
- 提交刀面：探针 + 摘要 + 本条登记，共 2 新增文件 + 本文；不触 `src/`、不触 `docs/matrix.md`、不触他窗在途（blp/lib.rs/Cargo/probe_e0051*/e0051*/e0055 已落库文件面）。

### E-0051 BLP1 JPEG 路径解码器（已验证，2026-11-10 第十窗/零桥写码线）

- 任务/范围：消费 E-0045（格式/路径/主档普查）+ E-0046（头装载 FUN_6f7bfa50/对象↔文件映射）落 Rust 实现：BLP1 头逐字段解析 + JPEG 路 mip 拼合解码（FUN_6f7beed0 转录），G3 渲染前置件。语料：war3.mpq（3,935 .blp）/ War3x.mpq（2,536 .blp），经 `war3::mpq::Archive::read_file`（E-0043 已验管线）抽取，头普查双档全量。
- **勘误 E-0045 三条（本刀首跑实测，双档全量）**：① 表位置——探针标注偏移表 @0x20/长度表 @0x60 **错位一格**，代码真值 offsets@0x1C/lengths@0x5C（FUN_6f7bf920 实参读对象 +0x24/+0x64，对象=文件+8）；三独立证明：头复制长 0x127 u32=0x49C==offsets[0] 双档全档恒值、偏移链和（off[k]+len[k]==off[k+1]、末段收文件长）按真值位置双档 100% 闭合而按错位值不闭合、Vines1 头实录 @0x1C=0x49C/@0x5C=0x1C83 直接可读。② 「主档全走 JPEG 路（type==1 零样本）」**错**——实测 type=1 war3.mpq **1,015** 例 / War3x.mpq **353** 例（Selection 圆环族、Shadows 建筑阴影族等），调色板路样本在案，可验证实现解除阻塞。③ 「@0x18 恒 1」**错**——实测 war3 {1:3713, 0:222} / War3x {1:2496, 0:40}；gate=0 全部为 type=1 单 mip 阴影族（BuildingShadow*：len[0]=w×h×2 索引+alpha 平面，0x49C+len==文件长），门控 0 ⊂ type=1 **非等价**（type=1 且 gate=1 另有 793/313 例）。
- 事实（JPEG 路，type=0 双档 5,103 例）：拼合流 = 共享 JFIF 头（file@0xA0 × len@0x9C）+ 段（offsets[mip] × lengths[mip]）整体按 JPEG 解；共享头尾 2B=FFC0，段续 SOF 长度与该 mip 自身尺寸；流尾 EOI `ffd9`；mip 尺寸=max(1, 头尺寸>>mip)（FUN_6f7beed0）；SOI@0xA0 于 type=0 档 100% 成立；alpha@0x08/tag@0x14 分布与 E-0045 探针普查逐项相等（探针口径含 type=1：war3 alpha {0:2356,8:1579}/tag {3:304,4:1270,5:2361}，War3x alpha {0:1596,8:940}/tag {2:392,3:74,4:842,5:1228}）。
- 实现：`crates/war3/src/blp/mod.rs`——`Header::parse`（0x00 魔数/0x04 类型/0x08 alpha 深度/0x0C·0x10 尺寸/0x14 tag/0x18 门控/0x1C[16] 偏移表/0x5C[16] 长度表/0x9C 共享头长）+ `jpeg_stream`（拼合，先边界后解码）+ `decode_jpeg_mip` + `Pixels::{Bgra,FourChannel}` + `BlpError` 七型（文案携带函数锚与实测计数）；`Cargo.toml` 固定 `jpeg-decoder = "=0.3.2"`（像素哈希锚随解码器实现变）。RGB24→BGRA+0xFF（E-0046 GL_BGRA 上传面对齐）；4 分量以 CMYK32 形态原样返回、不冒充 BGRA（第 4 通道语义未证）；分发闸 `(gate!=0 || mip==0) && mip<16`（FUN_6f7bf920）。
- 验证：`crates/war3/tests/blp_e0051.rs` 6 测试（双档全量普查 ×2、4 样本全 mip 链解码、拼合流形状、调色板报错事实、布局常量）+ lib 单测 3（Vines1 头 160B 实录逐字段、调色板/门控/魔数拒绝、mip 尺寸地板）；`./war3rs.ps1 test` 全套 **110 通过 0 失败**。mip0 sha256 确定性锚（首末 4B，**非逐位一致声明**）：Vines1 `50067ee0..56b2bbce`、TjShockwave2 `4844de31..eea59c01`、DemonRune1backup `55c5dae7..31d38d65`、BE_Armor `2072ff6d..77d63c11`；4 样本全 mip 尺寸契约 100% 成立、观察值全为 4 分量形态。
- 适用范围：type=0 静态解码面。不含：调色板路运行行为、GL 上传、mip 数上限消费（+0x4b8 运行时字段，实现暂以 16 槽表长为界）。
- 未决：① @0x14 tag{2,3,4,5} 与 @0x1C 0x49C 值语义（沿 E-0046）；② 4 分量第 4 通道语义（alpha vs K，ijl15 侧变换未证）；③ ijl15↔jpeg-decoder IDCT 逐位一致性（哈希锚仅为确定性回归锚）；④ FUN_6f7bea60 mip 数计算与 +0x4b8；⑤ 调色板路 FUN_6f7bf140 + alpha 平面变体 FUN_6f7bf850 可验证实现（type=1 样本 1,368 例在案，含 262 例门控 0 单 mip 阴影族）。
- 提交刀面：`crates/war3/src/blp/mod.rs` + `crates/war3/src/lib.rs`（一行声明）+ `crates/war3/Cargo.toml`/`Cargo.lock` + `crates/war3/tests/blp_e0051.rs` + 本条登记 + `docs/matrix.md` 一行；不触 `src/mpq`、`src/fdf`、`src/prefs`、`src/boot`、`src/uidref`，不投共享桥（零桥），不触他窗在途（probe_e0051_inherits*/e0051-apply-disasm/e0052 前缀文件族归 INHERITS/工厂映射窗）。

**认领（2026-11-10 20:52，第十一窗续/零桥本地线 + 共享桥 1 job）：E-0056 G1 渲染初始化链收尾——E-0022 二轮后未决六项**——① FUN_6f0e50a0 体（gamma 存值）；② FUN_6f0e7750 的 param_1 换算源（偏好 gamma=30→参数映射：E8 调用方扫描+实参装载解码）；③ FUN_6f0e3160/FUN_6f0e3050/FUN_6f155290 初始化链三环节体；④ 消息循环拥有者（GetMessageA/PeekMessageA IAT 槽引用扫描+宿主定界）；⑤ 0x6f95d96c 虚表整表结构与归属类（RTTI COL）；⑥ GL 生僻常量（0xb50/0xb60/0xb57/0xb71/0xc11/0x8037/0x404/0x405）对照公开 gl.h 值表。刀面：`evidence/parsers/probe_e0056_render_tail.py` + `evidence/summaries/e0056-render-tail.txt` + 共享桥 1 job（伪码交叉）+ 本条登记；纯取证，不触 `src/`，不触第十窗在途文件（e0052 工厂映射/BLP/e0051 前缀 INHERITS 族），桥上仅秒级轻 job 不切目标。验收：解码器复用 E-0049 并集+本刀必要扩展（扩展全部收在本探针）；每体定界至 ret+CC 或显式未解码原因；IAT 槽按 Pe.imports 解析非硬编码；虚表归属以 RTTI COL 字节证据定名；GL 常量仅对照公开头文件值、命中即标高置信、未命中留开；摘要确定性双跑同哈希。

### E-0053 INHERITS 施加函数体 33 槽全解：23 址本地定界 + 层级树 32 边 + 逐型拷贝集 + helper 语义词汇表（部分证据，2026-11-10 第十三窗/本地线 + 共享桥 2 job）

（命名注记：本条探针/摘要/job/raw 文件名前缀 `e0051` 为投递时起名（时值 E-0050 刚落、E-0051 未被占用）；登记时 E-0051 已被 BLP 写码窗落库、E-0052 工厂映射/E-0054 委派边/E-0055 构造基族亦已落库，按 E-0054 注记「E-0053 预留给 INHERITS 主面登记」本条取 E-0053。文件名按 spool 互查纪律不改。）

- 目标：`Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（探针内置断言复核；表提取面零桥，本地 PE + 解码器族谱并集）。
- 桥探针定案（闭合 E-0050「补齐路径」判定）：`analyze_function` 对 not_in_procedure 址同样报 `No procedure exists at the requested address`——**共享 Ghidra 桥无法建函数**，23 址唯一通路=字节级定界（E-0050 所判路径）。
- REA（2 job，热桥、未切目标）：`evidence/jobs/job-e51a-calib.json` → `evidence/raw/out-20261110123243-e51a-calib-5u1g.json`（sha256 `10f70f5330793a79876e8084c09a9b7cdb31336f9eee9ef7a541e17c8125c9a1`；10 已知施加体 + 10 helper 的 procedure_info body ranges——校准基准）；`job-e51b-helpers.json` → `out-20261110124808-e51b-helpers-t3va.json`（`ed07837aa78520e6…`；21 helper 伪码 21/21 得）。
- 解析：`evidence/parsers/probe_e0051_inherits_apply.py` v1 → `evidence/summaries/e0051-inherits-apply.txt`（471 行，sha256 `f1d52cca…5a58e5f10`）+ `e0051-apply-disasm.txt`（33 槽全反汇编 1,421 行，`6962c373…2855862fa`）；双跑同哈希、UTF-8/LF、无时间戳。
- 事实①（定界校准制）：本地定界算法（E-0034 含 E-0044 增补 → E-0035 → E-0049 解码器并集 + ret/CC·90/55-8b-ec 尾 + 冷块分段 + 守卫尾派发不穿透）在 10 已知槽上 **10/10 精确复现 Ghidra ranges**（含 SIMPLEFRAME 两段体）；冷块分段判据＝jmp + nop/CC 填充且**恢复点 16B 对齐**（0x6f06edfa 间隔 6B→0x6f06ee00 切 vs 0x6f06ed02 间隔 3B→0x6f06ed05 不切，两案钉死）。
- 事实②（23 未定义槽全定界）：无一 Undecodable/超限；SIMPLEMESSAGEFRAME 两段体（CC 间隔 0x6f08e645..0x6f08e64f）；上界锚=下一槽址或断言簇头 0x6f08e670。
- 事实③（层级树 32 边）：28 call 边 + 4 尾派发边（BUTTON/RADIOGROUP→CONTROL、SIMPLETOP→FRAME 均 `test edx,edx; je; cmp ecx,edx; jne` 守卫委派 13B 体；LISTBOX 自有拷贝后 `jmp`）——**与 E-0054 四委派边独立互证一致**；33 槽−32 边=BASE 单根，全体成一棵树（FRAME→SPRITE→CONTROL 深链、TEXT→LISTBOXITEM、MODEL→BACKDROP、SLIDER→SCROLLBAR、SIMPLE 系经 SIMPLEFRAME→BASE 独立子树、SIMPLECHECKBOX→SIMPLEBUTTON→SIMPLEFRAME）。
- 事实④（逐型拷贝集）：提取器（ECX=T/EDX=S 寄存器传播 + lea/add 指针推进 + movdqu 16B 块展宽 + call 破坏寄存器清理）在 10 已知槽与 e50b 伪码互证 **9 全中 + BUTTON 尾派发注记**（伪码含被派发 CONTROL 体内联，缺项属预期）；全 33 槽拷贝集在摘要逐槽列明（例 FRAME 0x50/0x54/0x58/0x80-0x94/0x9c，TEXT 0x190-0x1f4 15 对，SPRITE 0x110-0x118）。**口径澄清 E-0054「LISTBOX 先 call SPRITE 族拷贝集」**：本窗全反汇编显示 0x1b8..0x1c4 四对+串成员×1 为 LISTBOX 体内联拷贝，无 SPRITE call（偏移列表两窗一致）。
- 事实⑤（三种拷贝机制）：a) 无条件 dword 拷贝；b) **引用计数指针采纳**——守卫 `FUN_6f0516f0`（thiscall on S+X：读 +0x8 引用对象的 +0x1c 名字，无引用返 0）名字非空才 `FUN_6f0512e0`（this=T+X, param=S+X：源对象 +4 引用计数++、目标旧对象经其虚表+8 释放、目标+8←源+8）＝COM 式 AddRef/Release/赋值（CONTROL 7 对槽 0x11c/0x128/0x134… 反汇编逐对实证）；c) **点设置对** `FUN_6f0758c0`（this=T+X，实参=模板 +0xbc/+0xc0）与 `FUN_6f075a20`（+0xcc/+0xd0）。
- 事实⑥（BASE=子帧克隆链，WITHCHILDREN 机制面）：外守卫 `*(T+0x34)!=0`（WITHCHILDREN 旗标嫌疑，调用方 FUN_6f07aae0 消费未逐参证）→ 遍历模板 +0x44 兄弟链 → 每子：`FUN_6f0516f0` 守卫名 → `FUN_6f0739d0` 按名查帧定义（ECX+0x1c 哈希表、掩码 +0x24、0xc 步长桶、+4 链、Ordinal_508=strcmp 复核 +5 名）→ `FUN_6f07a990` 帧型工厂派发（走 0x6f956ee8 注册表 33 槽 `i<0x21` intern 比对 + **DAT_6fbb89b0/89b8 运行时派生表兜底=GLUE 变体注册路径实证**（E-0030 未决闭合）+ 错误串 "(%s//%d) Error, unrecognized frametype \"%s\"!"）→ 新帧 +0x38=1 → `FUN_6f071cf0` 挂树。与 E-0024 ②（WITHCHILDREN 仅 Frame 宿主）相容：克隆链随 FRAME 谱系施加链被调。
- 事实⑦（源锚新证）：`Handlers\FrameHandlers.cpp` 行 1330（FRAME 施加内 Ordinal_401(0x30,...,0x532)）与 2086/2106（SIMPLEFRAME）——施加/构造带（0x6f06f000-0x6f08e656）源文件归属定案；与 E-0052 IFDFile.cpp（工厂层）分属两层源文件。
- 事实⑧（**FF 25 导入桩双形态，工程级坑**）：本档 731/785 个 `FF 25` 桩的 disp32 字段**直接是 IAT 槽绝对 VA**（非相对位移）；4 锚 Ghidra 互证（0x6f1205ce=Storm!#403 free、0x6f120628=#401 alloc、0x6f1205ec=#263〔E-0044 已证〕、0x6f120688=#507 strdup）。**勘误 E-0054「0x6f1205ce/0x6f120688 疑 CRT 块拷贝族搬运」**——实为 Storm 释放/复制导入桩，语义按 free/strdup 读。解析规则：两种解释（va+6+rel / disp32 即绝对址）都试，落 IAT 者为准。
- 事实⑨（处理器 TS 哈希表 xref 判定，接 E-0050 未决③）：0x6f0655b8（FUN_6f0655a0 分发器内）`mov eax,[0x6fbb8a98]` 后 0xc 步长桶走查＝**读侧**；0x6f06d8ad（词法驱动区）`imul esi,eax,0xdf; add esi,0x6fbb8c04`＝**0xdf(223)B 步长记录数组的填充循环选址＝写侧候选**；0x6f0655a3/0x6f06d74a 本地反汇编对齐失败（中指令址）留未决。
- 事实⑩（工厂表交叉）：本窗 Phase 5 从 e50c 独立提取的 34 工厂 size/IFDFile.cpp 行/构造目标与 **E-0052 已登记表逐行一致**（含 BUTTON/CONTROL 共享构造 FUN_6f07fe00 以类型 id 判别实参区分——本窗 BUTTON 正则缺项由此闭合）；登记归 E-0052，不重复。
- 互证：e50d 23 址字节前缀、e50b 10 伪码赋值对、E-0054 委派边与三址 Ghidra 助记符交叉、E-0052 工厂三层映射、E-0031 RTTI（RCString/RCStaticString vftable 已知类）、E-0044 thunk 锚 0x6f1205ec=#263。
- 适用范围：静态体结构、层级、拷贝集、helper 语义与注册派发路径；不含逐属性名语义（1179 名处理器面）、运行时行为、T+0x34 语义的调用方逐参证。
- 实现：本刀纯取证，`src/` 零改动，未跑 test/build（无产品变更不涉工程验证）；探针断言（校准 10/10、互证全中）+ 双跑同哈希为验证结果。
- 未决：① T+0x34 旗标语义（FUN_6f07aae0 施加入口的 WITHCHILDREN 位消费链）；② FUN_6f072430/071cf0 体（克隆链被调语义仅到形状）；③ 0xdf 步长记录数组结构与填充内容（处理器注册表写入侧）；④ 0x6f0655a3/0x6f06d74a 读/写判定；⑤ SIMPLEFRAME 冷块 6 个独有被调（0x6f064590/0x6f075470/0x6f0627a0/0x6f0643e0/0x6f075160/0x6f0623c0）逐体语义（RCString 初始化族已定性）；⑥ 逐属性名→处理器映射（Rust FDF 解析器值语义的最后一层，E-0019/E-0050 未决）。
- 提交刀面：探针 + 摘要×2 + job×2 + raw×2 + 本条登记共 7 新增文件 + 本文；不触 `src/`、不触 `docs/matrix.md`、不触他窗在途（BLP 重构暂存面 blp//Cargo/lib.rs 与 e0056 探针族）。

**认领（2026-11-10 21:05，第十窗续/零桥写码线）：E-0057 BLP1 调色板路径解码器（E-0051 未决⑤收口）**——消费 E-0045/E-0046 已登记 FUN_6f7bf140/FUN_6f7bf850 伪码与 E-0051 实测样本事实（type=1 war3 1,015/War3x 353 例在案）落 Rust 实现。**@0x14 tag 语义就此闭合（FUN_6f7bf140 param_1 switch 转录）**：2=BGRA8888（α=8 委派 FUN_6f7bf850，索引区后跟 α 数组 data[px+i]）、3=RGB555+α1（α=8 取 bit7→bit15）、4=ARGB4444（α=8 取高 4 位→bit12-15）、5=RGB565（无 α 消费）；调色板 256×4B @0x9C..0x49C（对象+0xa4，恰收于 offsets[0]=0x49C——@0x9C 槽双语义闭合）。刀面：`crates/war3/src/blp/mod.rs`（decode_palette_mip + Pixels::U16 + BlpError 扩展 + PaletteType 文案改指新入口）+ `crates/war3/tests/blp_e0057.rs` + 本条登记 + `docs/matrix.md` 行更新；不触 `src/mpq`、`src/fdf`、`src/prefs`、`src/boot`、`src/uidref`，不投共享桥（零桥），不触他窗在途（e0056 前缀渲染窗、probe_e0051_inherits 族）。验收输入/预期：① 双档全量 type=1 逐 mip 解码（1,015+353，每档全部非零 mip 槽）：尺寸契约 max(1,头>>mip)、2 B/px、段长=mip_w×mip_h×(α=8?2:1)——**1368/1368 实测口径**，(5,8) 17 例（war3 11/War3x 6：WorldEditUI Boundary/ObjectEditor + UI Console 族）数据含 α 平面但 case-5 伪码不消费，张力如实登记不猜；② tag×α 实测分布恰为 {(3,8):214/44, (4,8):531/265, (5,0):259/38, (5,8):11/6}；tag=2 双档零样本→显式报错不实现（FUN_6f7bf850 委派分支语料不可达）；α∈{1,4} 双档零样本→显式报错（DAT_6fb6a93c/94c/6fb6a950 表值未提取、无验证途径）；③ 全零调色板 25 例（Shadow/ShadowFlyer/LocationBrush*，war3；War3x 0 例）仅计数与名单登记，运行时填充与否不猜；④ 样本锚：BuildingShadowLarge（(3,8) gate=0 单 mip 13×13）/SelectionCircleLarge（(4,8) 128×128 8 mip）/ShadowAltarOfDepths（War3x (3,8)）/BoundaryPlace（(5,8) α 平面在场不消费）mip0 sha256 确定性锚；⑤ 未证处留开：param_1 调用方来源（0x6f6f0260/0x6f7bf990 体未取证；值域与 @0x14 吻合、逐文件布局行为与 @0x14 相关——实现以 @0x14 为输入并登记此假设）、调色板第 4 字节在已证路径中死数据、(5,8) α 平面消费张力、全零调色板 25 例成因。

### E-0058 Storm 序号族 571/508/509/281/280 本地零桥解码——E-0055 未决①②终裁（部分证据，2026-11-10 第十二窗续/零桥本地线）

（命名注记：本刀起于 e0056 前缀，收口时 e0056 已被渲染尾刀文件面占用、E-0057 已被 BLP 调色板刀认领，按让面惯例顺延 E-0058；probe/摘要已随号改名。）

- 目标双档：`Storm.dll` sha256 `f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb`（334,312B，image_base 0x15000000，与 E-0033 登记一致）+ `Game.dll` `e04d1716…7b09d0c3a`（调用面提取）。**纯零桥**：不投共享队列、不切桥目标；复用 E-0033 序号表 / E-0038 cfg / E-0034+E-0046+E-0038 解码器并集 / E-0048 配方，0x38-0x3B mod=11 扩展收在本探针内。
- 解析：`evidence/parsers/probe_e0058_storm_ordinals.py` → `evidence/summaries/e0058-storm-ordinals.txt`（**断言 36/36**，双跑同 sha256 `e8f69f11…`，UTF-8+LF 无时间戳）。九序号全解码：571/508/509/281/280/503/575/501/506（+Game.dll FUN_6f1897f0 线性反汇编 + thunk 桩映射 + 5 处 #571 调用点上下文）。
- **E-0055 未决①②终裁（本刀主交付）**：
  - **571 = strchr**（usercall：ECX=串，EDX=字符；命中返回当前指针非 0，未命中/空串返 0；NULL 断言 tag 0x57）——**既非 isspace 亦非 newline 谓词，E-0055 的「二读」模型作废**。
  - FUN_6f1897f0 五处 #571 调用点同一形态：`mov edx,[edi]`（当前字符）+ `mov ecx,0x6f9649fc`（常量集合）→ `strchr(SET, *p)`。**SET 本地直读 0x9649fc = `0d 0a 00`（"
"，紧邻 "//"@0x964a00）——分隔集仅 CR/LF，空白/制表不是分隔符**（字节断言进探针）。
  - 由此 PROFILE 文法终裁：态0 只跳 CR/LF（E-0055 原文「行首/空白」的空白项**勘误**）；注释 `//` 与节尾 `]` 至行尾；**值 = '=' 后至行尾整段（可含空格）**；键 = 起始字符至 '=' 整段。状态分发为跳转表 `jmp [esi*4+0x6f1899d8]`（esi 态 0..5）。
- 其余序号定案（字节面）：**508 = strncmp stdcall 包装**（3 参 ret 0xc，双非空断言，IAT 0x150412c4→strncmp）；**509 = _strnicmp 同形包装**（IAT 0x150412c0）——**哈希命中复核大小写不敏感**，E-0026/E-0055 的「strcmp 复核」语义升级为折叠比较；**281 = 七参前向器**（push 0 前缀 + 原 7 参 → 内部 0x150226b0，ret 0x1c）；**280 = 单参关**（NULL 断言后 (h, 0x15043788, 0x1404, 0) → 内部 0x1502be40，恒返 1）；503 = 带界拷贝（count≠0x7fffffff 时 dst+count-1 预写 NUL，0x7efefeff 加速）；501 = 同族带界拷贝（无预写分支；E-0026「501=strncpy 族」互证）；**506 = strlen**（单参，0x7efefeff）；**575 = atoi**（可选 '-'，×10 lea 累加）——E-0005 偏好 atol 线序号侧闭环。
- 方法沉淀（入档）：①Game.dll 对 Storm 序号导入走 **thunk 桩**（`ff 25 <IAT>`，571 桩=0x6f8190f4，全 .text 单引用）——直接扫 `call [IAT]` 恒零命中，须先建桩映射；②cfg 走查过不了六态 switch 间接跳转表，FUN_6f1897f0 须**线性解码**；③descriptor 5 字段×20B（6 字段解法错位一位即读 ASCII 为 RVA）；④heredoc 反斜杠坑再现（bytes 字面量以 chr/bytes([..]) 拼）。
- 互证：序号锚 9/9 与 E-0033 全表复核同值；508/509 的双非空断言形态与 571/280/503/501/506/575 同族（tag 0x57、断言处理器 0x1501d770=序号 465）；E-0048 的 570@0x3a610 相邻锚成立（571 体止于 0x3a607 ret）；Game.dll IAT 槽位（571→0x6f94e65c 等 7 枚）与 E-0033 导入面口径相容。
- 适用范围：静态字节面语义与调用形态。不含运行期行为；281/280 的内部体（0x150226b0/0x1502be40）未解。
- 未决：① 281 内部体 0x150226b0（七参+0 的真身）与 280 内部体 0x1502be40、0x15043788 串内容；② bnserver/realms 语料回放对拍（带空白修饰行的键值边界按本刀口径，语料侧待验证）；③ 解析主体内 #506 调用点（189a21）的用途上下文；④ 0x6f1899d8 跳转表六槽布局（与伪码态序的对应）；⑤ FUN_6f189b20 的节内键插入内部（沿 E-0055 未决③）。
- 提交刀面：1 探针 + 1 摘要 + 本条登记；不触 `src/`、不触 `docs/matrix.md`、不触他窗在途（blp mod.rs 修改/E-0057 认领段/e0056 渲染尾文件面）。

### E-0057 BLP1 调色板路径解码器（已验证，2026-11-10 第十窗续/零桥写码线）

- 任务/范围：消费 E-0045/E-0046 的 FUN_6f7bf140/FUN_6f7bf850 伪码与 E-0051 样本事实，落 Rust 实现（E-0051 未决⑤收口）。语料：war3.mpq（type=1 共 1,015 .blp）/ War3x.mpq（353），双档全量逐 mip 解码回归。
- 事实①（**@0x14 tag 语义闭合**，FUN_6f7bf140 param_1 switch 转录）：2=BGRA8888（调色板直拷+α 面覆写；α=8 委派 FUN_6f7bf850：out.a=data[px+i]）、3=RGB555（R5<<10|G5<<5|B5；α=8 时 bit15=α.bit7）、4=ARGB4444（R4<<8|G4<<4|B4；α=8 时 A4=α>>4，α=0 恒 0）、5=RGB565（R5<<11|G6<<5|B5，无 α 消费）。调色板 256×4B（B,G,R,A 序）@0x9C..0x49C——**@0x9C 槽双语义闭合**（type=0 共享头长 / type=1 调色板首项，两路同收于 offsets[0]=0x49C）。调色板第 4 字节（A）在已证路径全不被读（case 2 显式 0xFF 覆写、FUN_6f7bf850 α 数组覆写、case 3/4/5 只取前 3 字节）——死数据观察登记。
- 事实②（双档全量实测）：type=1 tag×α 分布恰为 {(3,8): war3 214/War3x 44、(4,8): 531/265、(5,0): 259/38、(5,8): 11/6}。**tag=2 双档零样本**（case 2 与 FUN_6f7bf850 委派分支语料不可达）；**α 深度 1/4 双档零样本**（实测 α∈{0,8}）。段长公式 `mip_w×mip_h×(α=8?2:1)` 于 1,368/1,368 档全非零 mip 命中；(5,8) 17 例（war3 11/War3x 6：WorldEditUI Boundary*/ObjectEditor-Custom* 族 + UI\Console\day-indicator-texture4 + CommandButton\human-multipleselection-heroglow）α 平面在场而 case-5 伪码不消费——**张力如实登记不猜**（若运行期 param_1≠@0x14 则该 17 例语义未定；调用方 0x6f6f0260/0x6f7bf990 体未取证）。
- 事实③（语义观察，像素级确定性统计非目测）：BuildingShadowLarge（(3,8) 13×13）α1 置位 65/169；SelectionCircleLarge（(4,8) 128×128）α4 出现全部 16 级值（梯度完好）；全零调色板 25 例全在 war3（Shadows\Shadow、ShadowFlyer、WorldEditUI\LocationBrush00-07 族等；War3x 0 例）——成因（运行时填充与否）不猜，仅登记。
- 实现：`decode_palette_mip`（FUN_6f7bf140 转录：先建 256 项查表同构 asStack_208，再逐像素取索引并施加 α 位段；tag 3/4/5 三格式）+ `Pixels::U16(U16Format, Vec<u8>)` 新形态（LE u16 流，2 B/px，格式随 tag）+ `BlpError` 扩展五型（NotPalette/PaletteTag2ZeroSample/PaletteAlphaZeroSample/PaletteTag/SegmentTooShort，文案携带函数锚与零样本计数）+ PaletteType（JPEG 路拒收 type=1）文案改指 `decode_palette_mip`。零样本分支不实现：tag=2（双档 0/1015、0/353，无真档验证途径）、α∈{1,4}（查表 DAT_6fb6a93c/94c/6fb6a950 表值未提取且无验证途径）。
- 验证：`tests/blp_e0057.rs` 3 测试（双档全量 sweep ×2——1,368 档全部非零 mip 解码、尺寸契约 max(1,头>>mip)、格式随 tag、段长公式、tag×α 分布、全零调色板计数；五样本语义测试——四种实测组合各一 + War3x 阴影）+ lib 单测 2 新增（公式四联/拒绝五联）+ E-0051 测试同步（channel_kind 补 U16 臂、PaletteType 新文案断言）；`./war3rs.ps1 test` 全套 **122 通过 0 失败**。mip0 sha256 确定性锚（首末 4B）：BuildingShadowLarge `a605eb89..9d3b8a8c`、SelectionCircleLarge `e63dfee1..a9a55e7c`、Actions-AI `d6d1d3ac..fdbeb846`、BoundaryPlace `d0dfae7a..24d11b2d`、ShadowAltarOfDepths `e1401fe6..ab94e5c7`。
- 适用范围：type=1 静态解码面（tag 3/4/5 × α∈{0,8}）。不含：tag=2 与 α 1/4（零样本）、GL 上传、运行期 param_1 真源。
- 未决：① param_1 调用方来源（0x6f6f0260/0x6f7bf990 体未取证；值域与逐文件布局行为均与 @0x14 吻合——实现以 @0x14 为输入，此假设已登记）；② (5,8) 17 例 α 平面消费张力；③ 全零调色板 25 例成因；④ 调色板第 4 字节语义；⑤ JPEG 路 param_1（ijl15 输出类型）与 @0x14 的对应（沿 E-0051 未决）；⑥ mip 数上限 +0x4b8 运行时字段（沿 E-0051）。
- 提交刀面：`crates/war3/src/blp/mod.rs` + `crates/war3/tests/blp_e0057.rs` + `crates/war3/tests/blp_e0051.rs`（两处同步）+ 本条登记 + `docs/matrix.md` 行更新；不触 `src/mpq`、`src/fdf`、`src/prefs`、`src/boot`、`src/uidref`、`src/lib.rs`（无新模块声明）、`Cargo.toml`/`Cargo.lock`（无新依赖），不投共享桥（零桥），不触他窗在途（e0056 前缀渲染窗、probe_e0051_inherits 族）。
- 边界注记（如实登记）：E-0051 提交（5422584）以整档暂存 EVIDENCE.md 时，将第十一窗续 20:52 落树的 E-0056 认领块（1 行）一并带入 HEAD——共享文件整档暂存的已知边界；内容为该窗自身认领文本、无损事实，其条目落库时自然归位，不改写历史。


**认领（2026-11-10 21:08，第十三窗/共享桥线）：E-0059 CGlueMgr 运行时调度面——主 vtable 57 槽逐槽语义 + 屏幕工厂链**——① `0x6f97c3f8` 57 槽函数体批量反编译（E-0008 已录 42 槽值、E-0031 定案 57 槽但仅 vt1/vt11/vt12 三槽有语义；本刀零桥本地补齐 vt42..vt56 十五槽值并逐值锚定后整表投桥）；② 屏幕工厂链四体：FUN_6f0909c0（就绪门 `+0x48&2`，E-0013 未决）、FUN_6f090750（工厂体）、FUN_6f3392c0/FUN_6f2c2720（E-0008 枚举 0xc=ScoreScreenFrame 跳过对）；③ 闭合 E-0031 未决「57 槽逐槽语义」、E-0008 未决「FUN_6f0909c0 工厂实参/主 vtable 其余槽位语义」、E-0013 未决「FUN_6f090750 工厂体与就绪位语义」。刀面：`evidence/parsers/probe_e0059_vtable_slots.py` + `evidence/summaries/e0059-vtable-slots.txt`（零桥槽位提取+锚自检）+ `job-e59a-slots.json`/`job-e59b-slots.json` + raw×2 + `e0059-gluemgr-vtable.txt`（逐槽语义摘要）+ 本条登记 + `docs/matrix.md` 屏幕管理器行；纯取证不触 `src/`。不触他窗在途（E-0057 已落库 blp 面、E-0056 渲染尾 e0056 前缀族）；桥不切目标（当前 Game.dll/game127 热桥）。验收输入/预期：① 探针断言槽位数=57、表尾 0x6fa8018c→COL→`.?AVCGlueMgr@@`、前 42 槽与 E-0008 摘要逐值一致、无槽址落入 0x6f06f000-0x6f08e000（已收口 INHERITS 带）；② job 全槽得伪码或显式失败原因入册（空结果/isError 不构成证据）；③ 摘要自足：每槽一句语义定性 + 关键伪码摘录 + 已知锚（vt1 标量析构/vt11 渲染覆写/vt12 thunk/vt54=+0xd8 卸载槽）交叉；④ 未证槽如实留开，摘要双跑同哈希。

### E-0056 G1 渲染初始化链收尾：gamma 存值器/初始化三环节/消息泵/CGxDeviceOpenGl 虚表/GL 常量勘误（部分证据，2026-11-10 第十一窗续/零桥本地线 + 共享桥 1 job）

- 目标：`Game.dll` sha256 `e04d1716…7b09d0c3a`（探针内置断言复核）。
- 产物：`evidence/parsers/probe_e0056_render_tail.py` → `evidence/summaries/e0056-render-tail.txt`（274 行，sha256 `4579dbae…cedb0e3`，双跑同哈希）；job `evidence/jobs/job-e56a-render-xcheck.json` → raw `evidence/raw/out-20261110130237-e56a-render-xcheck-xikh.json`（sha256 `44ef2c31…90a73332`，161ms 热桥）。
- **本刀解码器扩展（全收本探针）**：SSE 前缀族 f3/f2/66+0F（movss/movsd/movaps/cvt/标量算术 20 形态，长度=3+modrm）——收口 E-0052 未决⑦并集缺口在本面的卡点；进程内 monkey-patch 不改共用文件。
- 事实①（闭合 E-0022 未决「FUN_6f0e50a0 体」）：`movss xmm0,[ebp+8]; movss [ecx+0xd8],xmm0; ret 0x8`——**this+0xd8=gamma 浮点缓存字段**（与 FUN_6f0e7750 的 `|this+0xd8−param_1|<FLT_EPSILON` 门控对合）；栈单 float 参。桥侧 xrefs 三引用：0x6f0e77ba（7750 体内存值点，E-0022 伪码互证）+ **0x6f0ec12c（第二调用点，落 E-0012 未决 GL 扩展面 FUN_6f0ebb40 邻域）** + **0x6f95d754（第二虚表槽，主表 0x6f95d960 之外的多表面事实）**。
- 事实②（E-0022 未决「param_1 换算源」收窄）：E8 直调 **0 处**——0x6f0e7750 仅以虚表槽 7 被引用（桥 xrefs 单引用 0x6f95d97c=槽 7 互证）；换算源在虚调方（call [reg+0x1c] 形态），静态定位噪声大留未决。
- 事实③（E-0022 未决「初始化链三环节」）：FUN_6f0e3160（18B）=`xor ecx,ecx; call 0x6f0e2e90; 单例 DAT_6fbc5420 虚调 vt+0x10`；**FUN_6f0e3050 真身=0x6f0e2e90**（E-0022 的 0x6f0e3050 为 Ghidra 块标签）：/GS cookie 帧 0x6f0e2e90..0x6f0e30f9（110 指令）、DAT_6fbc5444 状态字（0→经 FUN_6f0e3180 返回值≠0xff 判定写 1/2）、ecx==0 分支 **ClipCursor(0)**（USER32）；**FUN_6f155290=FPU 控制字设置**：`_clearfp(); _control87(0x9001f, 0xfffff)`（MSVCR120 IAT）。
- 事实④（闭合 E-0022 未决「消息循环拥有者」）：**FUN_6f148960（28 指令）=引擎消息泵**：`PeekMessageA(msg,0,0,0,PM_NOREMOVE)` 探询→命中则 `GetMessageA(msg,0,0,0)` 取出→thiscall 转发 **FUN_6f14e350（引擎内分发器，非 USER32 Dispatch）**；另 DispatchMessageA@0x6f1533e3=**第二泵**（前邻同参 TranslateMessageA@0x6f94e854——经典泵形态；宿主定界候选尽，疑载入/过场期，与 0x6f148960 相距 0xA883）。
- 事实⑤（闭合 E-0022 未决「0x6f95d96c 虚表整表与归属」）：表头 **0x6f95d960、45 槽、RTTI 归属 `.?AVCGxDeviceOpenGl@@`**（COL@0x6fa708f8 sig=0/offset=0/cdOffset=0 + TD 名串字节证据）；槽 3=0x6f0e74e0 设备总装（E-0022 单一数据引用互证）、槽 7=0x6f0e7750 gamma 设置。**勘误候选：本档 COL 的 TD/CHD 字段为 VA 形态（image_base+RVA），与 E-0004「存 RVA」记载相反——以本档字节为准，E-0004 案例建议复核**。
- 事实⑥（闭合 E-0022 未决「GL 生僻常量」，公开 gl.h 值表比对）：0xb50=GL_LIGHTING、0xb60=GL_FOG、0xb57=GL_COLOR_MATERIAL、0xb71=GL_DEPTH_TEST、0xc11=GL_SCISSOR_TEST、0x8037=GL_POLYGON_OFFSET_FILL、0x404=GL_FRONT、0x405=GL_BACK（8/8 命中）。**勘误 E-0022 雾参数标签三位轮换**：E-0022 标「0xb63 DENSITY/0xb64 START/0xb62 END」，gl.h 为 0xb62=GL_FOG_DENSITY、0xb63=GL_FOG_START、0xb64=GL_FOG_END——E-0022 的 this+0x4f4/+0x4f8/+0x4fc↔参数对应关系须按此重读。
- 互证：桥 job e56a（procedure_info 名/入口一致；xrefs 两址与①②对合）；E-0022 在库伪码与 0x6f0e77ba 调用点对合；PeekMessageA/GetMessageA/TranslateMessageA/DispatchMessageA IAT 槽名按 Pe.imports 解析非硬编码。
- 适用范围：静态结构与调用形状。不含：0x6f0ec12c 宿主体、0x6f95d754 第二虚表整表、FUN_6f14e350 分发器体、第二泵宿主、gamma 偏好值→param_1 数值映射、FUN_6f0e3180 体、运行时。
- 提交刀面：探针+摘要+job+raw 4 新增文件 + 认领块（已先被邻刀整文件卷入 HEAD，见 E-0051/E-0053 提交）+ 本条登记；不触 `src/`、不触 `docs/matrix.md`、不触第十窗在途（BLP 双文件暂存面/E-0057 登记在途）。

### E-0060 CMainMenu this[0x128] 子对象 + ScoreScreen 11 调用面定案（部分证据，2026-11-10 第十二窗续二/共享桥线）

（命名注记：投递时以 e59 起名，收口登记时 E-0059 已被第十三窗认领（CGlueMgr 调度面，21:08 认领段在案），按让面惯例顺延 E-0060；job/摘要随号改名，raw 按 spool 互查纪律保留 e59 前缀。）

- 目标：`Game.dll` sha256 `e04d1716…7b09d0c3a`（共享热桥，目标未切未冷启；raw subject 内置同哈希断言）。job `evidence/jobs/job-e60a-gluefaces.json` → raw `evidence/raw/out-20261110131106-e59a-gluefaces-yop8.json`（42K，sha256 `5d5723319d5a2d7ad9062b50ed73edb037df0761c9e9f943e883a6f094c4a818`）批量反编译 9 址 **9/9 全得伪码**。解析：`evidence/summaries/e0060-gluefaces.txt`（自足版）。查库记录在摘要 §0：9 址此前仅以调用点出现，零函数体覆盖；bnserver/realms 链（FUN_6f2f0810/6f2f08a0/6f2f0560）已由 E-0017/E-0021 闭合不重做。
- **CMainMenu this[0x128] 子对象 = 40B 全零 POD（E-0015 未决闭合）**：FUN_6f2a67c0 体仅 `in_ECX[0..9]=0`（10×u32，无 vtable 无调用）。构造面定案；字段语义（消费方）未证，不命名。
- **LocalMultiplayerLoad 内嵌子对象 = CSaveGame 构造（E-0020 第二处 401 嵌入件闭合）**：FUN_6f1bb0f0——`FUN_6f2f1980(0xffff,1)` 基构 → **CSaveGame::vftable** → 字节清零 +0x348/+0x368/+0x39c/+0x3d2 → **三个 RCString 子对象**（+0x40c/+0x418/+0x424，cookie 3/6/9，各 `RCString::vftable` + `FUN_6f051310(0)` 初始化）。**新类：CSaveGame（读档屏携存档对象）+ RCString（引用计数串族嫌疑）**。
- **ScoreScreen 11 调用面定案 = 模板数组扩容族（E-0020 未决「ScoreScreen 11 面逐个」闭合，11/11 全闭）**：7 新面 = 4 个一维指针/值数组扩容（RTTI tag 直引：int `.?I`=FUN_6f060920、**CTextFrame***=FUN_6f0b50e0、**CBackdropFrame***=FUN_6f2df630、**CModelFrame***=FUN_6f2df7e0）+ 2 个 `_TSFixedArray<CBackdropFrame*>/_TSFixedArray<CTextFrame*>` 二维变体（FUN_6f2e02c0/6f2e0440，0xC/项先释旧内层再 realloc 复制）+ 1 个泛型槽扩容（FUN_6f2e54e0，108B/槽，FUN_6f2dfd80 重分配+FUN_6f2a9390 逐槽构造+n==0 走 FUN_6f2a9a30 全清）。构造语境（e0016 在档）：`FUN_6f060920(5)`、三组 0xc 槽扩容、初值 [0x61]=1/[0x65]=1/[0x6d]=4/[0x72]=5/[0x78]=4——**12=玩家槽/5=队伍数嫌疑归因（未证）**。
- **扩容模板形状（四体同形定案）**：`{+0 cap,+1 used,+2 ptr}`；`Ordinal_405(旧,新尺寸,tag,-2,0x10)` realloc 形 → 失败 0 则 `Ordinal_401` 兜底 + copy + `Ordinal_403` 释放。**新序号 Ordinal_405 = realloc 形（401 alloc/403 free 家族第三员，Game.dll 调用形状侧）**。
- 互证：CTextFrame/CBackdropFrame/CModelFrame 三 tag 与 E-0055 层级链咬合；`_TSFixedArray` 与 E-0026 Blizzard 模板命名族同源；CMainMenu 构造 8 面现全闭（本刀 1 件 + E-0017/21/55 其余 7 件）；ScoreScreen 11 面 = 本刀 7 件 + E-0055 尾组 4 件。
- 适用范围：静态结构与类存在性。不含运行时填充/绘制与槽语义。
- 未决：① this[0x128] 40B POD 字段语义（消费方 xrefs 未枚举）；② CSaveGame 三 RCString 成员语义、FUN_6f051310 体、FUN_6f2f1980(0xffff,1) 基构体、RCString 类全貌；③ FUN_6f2dfd80/6f2a9390/6f2a9a30 三元组体与 108B 槽布局；④ 12/5/4 业务归因（须填充侧+`UI\Glues\ScoreScreen\*` 资源对拍）；⑤ Ordinal_405 本体（Storm 侧）与第四/五参；⑥ CTextFrame 布局（FDF TEXT 型运行时对象嫌疑，接 E-0016 33 型注册表）。
- 提交刀面：1 job + 1 raw + 1 摘要 + 本条登记；不触 `src/`、不触 `docs/matrix.md`、不触他窗在途（e0056 渲染尾/e0057 认领与 lexer_dfa/e0059 vtable-slots/blp 修改）。

### E-0062 FDF 语句派发层定案：处理器 TS 哈希表全链 + 6 语句处理器 + DFA 接受位矩阵勘误（部分证据，2026-11-10 第十三窗续/本地线 + 共享桥 2 job）

（命名注记：本条探针/摘要文件名 `probe_e0061_stmt_dispatch.py`/`e0061-stmt-dispatch.txt` 为起名时所取；登记时 E-0061 已被两窗认领块在途占用（21:17 构造残余刀、21:20 消息分发刀），按让面惯例本条顺延取 E-0062。job/raw 文件名按 spool 互查纪律不改。）

- 目标：`Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（探针内置断言复核）。闭合 E-0014 未决「处理器注册函数族」、E-0019 未决「DAT_6fbb8a98 插入不经对象直址、注册点未枚举」、E-0050 未决③、E-0053 未决③④。
- 桥探针定案：`resolve_containing_procedure` 四址全定义（0x6f06d74a/0x6f06d8ad→FUN_6f06d6d0 词法器、0x6f0655a3→FUN_6f0655a0 分发器）；唯 0x6f0027e0 not_in_procedure（本地定界）。
- REA（2 job + 4 单呼）：`job-e57a-stmt-handlers.json` → `evidence/raw/out-20261110131113-e57a-stmt-handlers-6i1o.json`（sha256 `6b6310ef01b5fd2e…`；4 薄包装 callee 伪码 4/4 得）；单呼 raw：`out-20261110130319-job-ds1u.json`（`4c97cc8a…` 三址宿主判定）、`out-20261110130450-job-fzy8.json`（`c0d07357…` 0x6f0027e0 not_in_procedure）、`out-20261110130529-job-1s7t.json`（`f887944b…` FUN_6f061c30 构造器伪码）、`out-20261110131420-job-fvjo.json`（`1bf4142d…` 两个直体 SEH 处理器伪码）。
- 解析：`evidence/parsers/probe_e0061_stmt_dispatch.py` v1 → `evidence/summaries/e0061-stmt-dispatch.txt`（97 行，sha256 `83fb0e84…917c1e836`，双跑同哈希）。
- 事实①（表全链）：**CRT 初始化桩 0x6f0027e0**（5 指令）＝`mov ecx,0x6fbb8a7c; call FUN_6f061c30（空表构造 12 桶）; atexit(FUN_6f943310 析构)`——表对象=0x6fbb8a7c；**唯一插入点＝FUN_6f067d10 注册循环**：静态表 `0x6f956690` ×6 条 8B `{token,处理器}` 逐条 GetOrAdd（FUN_6f069350）→ `node+0=key`、`node+0x18=处理器`（E-0014「处理器在表项+0x18」代码级闭合）；循环尾段 `push 0x21; ecx=0x6fbb8984; call FUN_6f06c250`＝帧型注册表对象预备 33 槽。EVIDENCE 注册面全量=**6 条**——「关键字→处理器大表」叙事修正为「语句级 6 槽派发」。
- 事实②（6 语句处理器，按函数体定语义）：0x117=**Frame**（薄包装 0x6f060e30→FUN_6f07c2b0：Ordinal_590 intern 类型名→**FUN_6f07a990 帧型工厂派发**（E-0053 注册表+派生表兜底）→FUN_6f07ac70 默认工厂）；0x118=**String**（直体 0x6f060bd0：expect '{' 读块至 '}'，错误串 `"Error, string \"%s\" has no value!"`，FUN_6f06b030 查串模板）；0x119=StringList（→FUN_6f07c990）；0x11a=Texture（→FUN_6f07b770）；0x11b=**IncludeFile**（直体 0x6f060e80：FUN_6f06af70 查重→**递归 FUN_6f06ada0 解析被含档**+STRINGHASHNODE 256 桶）；0x120=String 变体/模板路径（→FUN_6f07b2c0：名+'/'+拼接→FUN_6f07dca0 查找）。静态表尾邻接 0x6f031fb0（E-0008 CGlueMgr vtable 槽 0 值）锚定表界。
- 事实③（分发机制）：解析主循环调用点 0x6f06ae75..0x6f06ae90 实证 `mov ecx,eax`——**派发键=词法器 FUN_6f06d6d0 原始返回 token**；未命中/空处理器返 0＝解析终止（E-0014 已知机制获调用点级闭合）；reader 上下文初始化常量 0x6f9567d8（首 4 指针 0x6f06d440/0x6f06d400/0x6f06d470/0x6f06d3e0）。
- 事实④（**勘误 E-0053 事实⑨**）：0x6f06d8ad 的 `imul esi,eax,0xdf; add esi,0x6fbb8c04` 对应词法器伪码第 115 行接受检查 `(&DAT_6fb6601c)[t&7] & (&DAT_6fbb8c04)[(t>>3)+state*0xdf]`——**0x6fbb8c04=DFA 接受位矩阵（每态一行 0xdf=223B=1778 token 位图，配表 G 掩码）且为读侧**；E-0053「写侧候选」记载作废，矩阵构造侧归 DFA 表面（lexer_dfa 在途窗）。0x6f06d74a ⇒ 0x6fbb8c08=初始态选择表（[前字符==换行+续行标志] 索引）——读侧。
- 事实⑤（对象身份闭合）：`0x6fbb8984+0x2c==0x6fbb89b0（桶数组）、+0x34==0x6fbb89b8（掩码）`——E-0053 FUN_6f07a990 兜底表两全局即帧型注册表对象成员。
- 互证：E-0014 lineproc raw（分发器/词法器/解析循环三伪码复读零成本）、E-0027（vftable/析构/串查找）、E-0053（FUN_6f07a990/派生表）、E-0008（vtable 槽 0 锚）、E-0050 表 G。
- 适用范围：派发/注册层静态结构与 6 处理器入口语义；不含 DFA 表内部（C/D/E/F 及接受矩阵构造）、语句块内属性处理（处理器族内部）、运行时行为。
- 未决：①语句关键字名↔token 精确对应（`Frame`/`String`/`Layer` 名不在 79 行关键字表、0x11b/0x120 与表内名指派有张力——定案依赖 DFA 接受表提取，归 lexer_dfa 窗）；②FUN_6f069350（GetOrAdd）/FUN_6f06c250（预备）体；③6 处理器块内属性逐名处理（Rust FDF 值语义最终层，待处理器族内部展开）；④reader 常量 0x6f9567d8 结构。
- 提交刀面：探针 + 摘要 + job×1 + raw×5 + 本条登记共 7 新增文件 + 本文；不触 `src/`、不触 `docs/matrix.md`、不触他窗在途（E-0061 双认领面、e0059 vtable、e0057 lexer_dfa、blp 面）。

### E-0061 构造基族/PROFILE/FileCache 残余收口：17+2 函数定案（部分证据，2026-11-10 第十二窗续三/共享桥+零桥本地线；认领 21:17 在案）

- 目标：`Game.dll` sha256 `e04d1716…7b09d0c3a`（共享热桥，目标未切）+ `Storm.dll` `f8f519cf…7d408e63eb`（零桥）。本刀收口本窗 E-0055 未决②③、E-0060 未决②③、E-0058 未决①。
- REA：`evidence/jobs/job-e61a-residuals.json` → raw `out-20261110131741-e61a-residuals-2k8x.json`（sha256 `048629000bff6dee16f4bb039e7787…`）批量 17 址 **17/17 全得伪码**；Storm 侧探针 `evidence/parsers/probe_e0061_storm_fileapi.py` → `e0061-storm-fileapi.txt`（断言 4/4，双跑同 sha）。摘要：`evidence/summaries/e0061-residuals.txt`（自足版，17 函数逐件定案+伪码摘录在 raw）。
- **CControl 尾三件（E-0055 未决②）**：FUN_6f0be2d0/6f0be300 = **双标志域设置器对**（+0x1d4/+0x1cc 各汇入掩码位域，值变化虚调 vtable+0xf0/+0xf4 通知槽）+ FUN_6f0a1290 = 静默合并器（this+0x124|=+0x128|n）。
- **CDialog 面（同上）**：FUN_6f0bcca0=子件数组激活（虚调+0xc→FUN_6f0bdd20→6f0ca5b0→清槽）；**FUN_6f0ca670 = CFramePointRelative 锚点分配器**（池节点 {vt,ecx,edx,a,b}，FUN_6f0bd750 双锚点消费）；**FUN_6f0bd520 = CLayoutFrame::FRAMENODE 按 id 聚合注册**（命中并 flags/未命中头插 this+0x3c）；FUN_6f0bd630=条件插入**第二全局环 PTR_LOOP_6fb6641c**（与焦点环 0x6fb66340 并列）。
- **键盘焦点全模型（E-0055 未决③）**：FUN_6f098890 清 **TABFOCUSNODE** 链（新类型 tag）；FUN_6f09a670(id,hash)=**哈希桶+id 数组双索引插入**；FUN_6f09a5a0(mode)=双态遍历（激活/收回）；**FUN_6f09c8c0 = Tab 序号重排**（链上 [node+0xc]=1,2,3…递增）；**FUN_6f09cca0 = 焦点移交**（旧焦点虚调+0xb0 失焦、候选虚调+0xac 试接、全局单焦点槽 DAT_6fbb9d98）。与 FUN_6f0998e0「+0xb0|=0x10+装上下文」构成闭环。
- **CSaveGame/RCString（E-0060 未决②）**：**FUN_6f2f1980 = NetGameStore 构造**（CSaveGame 直接基类；+0xe8 挂 `TInstanceRecycler<NetGameStore::ChunkHeader>`；新类 NetGameStore/TInstanceRecycler——存档=网络块存储共用层）；**FUN_6f051310 = RCString::assign**（intern+引用计数+旧值虚调释放；静态空串/计数器 0x6fb5984c/0x6fb59850）——**RCString=引用计数 intern 字符串定案**。
- **ScoreScreen 泛型槽（E-0060 未决③④）**：**108B 槽类型名定案 struct PlayerScoreData**（tag `s___AUPlayerScoreData___`）；FUN_6f2a9390 槽构造给出布局：12×u32 计数簇 + RCString@+0x30 + 四个 int 数组{cap,used,ptr}（容量 4/5/6/6）@+0x40..+0x64；FUN_6f2dfd80/6f2a9a30=重分配/全清。**12 槽=12 玩家行坐实**（E-0060 未决④闭合）。
- **Storm 281/280 内部体（E-0058 未决①，零桥）**：**0x150226b0 = 整档读出便捷函数**——0x15022d20（=序号 268 开档，E-0006 在档）→ 临界区 0x1504c2fc 内取尺寸（句柄+0x110≠0xff 走 GetFileSize，否则 MPQ 块表 `[+0x118]+8`）→ `0x1502b830`（=序号 401）分配 `("SFile.cpp",0xfe8)` → 0x15023260 读整档 → 0x15021610 关 → 出参 {buffer,size}，ret 0x20（8 参=前向器 0+7）。**E-0026「281 逐参」终裁**。0x1502be40 = 堆释放（thiscall 堆 free→块头回退：头 buf-8/标志 buf-5/尺寸类 +4w<<16；分配器守卫全局 0x15056f7c）；**0x15043788 串="SFile.cpp"（0x1404=行 5124 分配 tag 语义坐实）**。
- 互证：六种具名池节点（TABFOCUSNODE/KEYBOARDFOCUSCONTEXT/FRAMENODE/CFramePointRelative/LAYERNODE/KEYVALUE）统一走 FUN_6f04d150（E-0055 CDataAllocator）；Ordinal_405/401/403 使用面 +3 与 E-0060 模板一致；281 链上 268/401/0x15023260 与 E-0006/E-0044 开档族互证。
- 适用范围：静态结构与类语义。不含运行时流转（焦点切换时序/存档读写）。
- 未决：① vtable+0xf0/+0xf4 通知槽目标集（jumptable 不可恢复，须跳表数据直读）；② FUN_6f09af90/6f2a9250/6f0e5c60/6f050a40 体；③ NetGameStore ChunkHeader/读写面与存档块格式；④ RCString intern 表（FUN_6f051620/6f0510b0）；⑤ PlayerScoreData 四数组（4/5/6/6）语义；⑥ 第二环 0x6fb6641c 消费方；⑦ 0x15023260（读档主体）逐参与 MPQ 解压链衔接。
- 提交刀面：1 job + 1 raw + 2 摘要 + 1 探针 + 本条登记（认领段升级）；不触 `src/`、不触 `docs/matrix.md`、不触 SetScreen 面（让 E-0059 窗）、不触他窗在途。

### E-0059 CGlueMgr 主 vtable 57 槽逐槽语义 + 屏幕工厂链（部分证据，2026-11-10 第十三窗/共享桥线）

- 任务/范围：`0x6f97c3f8` 全 57 槽函数体语义 + 屏幕工厂链四体（FUN_6f0909c0/FUN_6f090750/FUN_6f3392c0/FUN_6f2c2720）。闭合 E-0031 未决「57 槽逐槽语义」、E-0008 未决「FUN_6f0909c0 工厂实参/主 vtable 其余槽位语义」、E-0013 未决「FUN_6f090750 工厂体与就绪位语义」。
- 目标：`Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（61 份伪码 + 2 份汇编 subject 逐份钉同哈希；共享桥 driver 4256，目标保持 Game.dll 未切换）。
- REA：`job-e59a-slots.json`→raw `out-20261110131144-e59a-slots-ge93.json`（sha256 `8a7e4f4c…cc4d749b`，槽 0-29 共 30 体）、`job-e59b-slots.json`→`out-20261110131153-e59b-slots-7wd4.json`（`62fdbf45…4beda755`，槽 30-56 + 工厂链共 31 体）——**61/61 全得伪码零失败**；`--calls` 内联 2 体汇编→`out-20261110131452-job-7j59.json`（可重投配方补录 `job-e59c-jumptables.json`）。
- 解析：`evidence/parsers/probe_e0059_vtable_slots.py` v1（零桥槽位提取，双跑同 sha256 `1e62af45…72239c7`）→ `e0059-vtable-slots.txt`；语义判读 → `e0059-gluemgr-vtable.txt`（sha256 `f8bcf618…43b46aef`，57 槽逐条 + 工厂链 + 新定全局/字段节，自足版）。
- 事实①（接口定位）：57 槽中 54 槽为 CFrame/CScreenFrame/CObserver 家族基类实现（0x6f09 x41 / 0x6f0a x7 / 0x6f0c x3 / 0x6f05 x2），glue 带自覆写仅 vt1/vt11/vt12（E-0004b 三锚逐槽复现）——本表即 CFrame 家族共享虚接口基线；**字段偏移为实现类 this 事实，非 CGlueMgr 布局**（7 基类 this 调整沿 E-0031 未决）。
- 事实②（逐槽族，详摘要素）：**槽9=递归渲染/事件分发主槽** FUN_6f099210（调本对象槽46 边界+槽47 内衬→矩形裁剪→FUN_6f0e3980 设备带→槽11/12/13 渲染族→子链逐子调其槽9；glue 渲染覆写 vt11 的消费侧在此）；槽2=CObserver 事件注册（ObserverEventReg 池节点；**E-0015 CTitle「虚调用槽2」=事件注册实锤**）；槽46/47=边界/内衬矩形（写 +0xb0 位2/位3）；槽25/26=键盘焦点安装/释放对（FUN_6f09c170/FUN_6f09bf80，E-0055 互证）；槽52/53=可见位置/清对（+0xb0 位0，与槽25/26 交叉联动，极性未证）；槽28/29=当前屏全局 DAT_6fbba11c 写/清；槽31/32/33=子链递归广播三族；槽34/35=向 this+0x38 父对象上冒对；槽54=**卸载槽** FUN_6f0a1870（"CFrame.cpp" 串锚+0x26e 行分配释放）；槽55=FDF 初始化槽基线（return 1）；**槽14-24=11 个同形纯尾跳族**（`MOV EAX,[ECX]; JMP [EAX+0x10]` 汇编定案=虚拟重派发到本对象槽4；vt17 另有 DAT_6fbb9d84 重定向 this——Ghidra「jumptable 不可恢复」系尾跳非表）；槽36-45 空体×8、槽43 return 1、槽48/49/50 return 0、槽51 全局点读取、槽56 命中/坐标换算。
- 事实③（**工厂链闭合**）：FUN_6f0909c0（就绪门）= FUN_6f06aef0(in_ECX) 取全局对象 → `(obj+0x48 & 2)` 就绪位 → 过门调 FUN_6f090750，不过门返 0 走 framedef not found 错误路；FUN_6f090750（工厂体）= 取 `this+0x100` 构建器指针（空则 FUN_6f0516f0+FUN_6f090e30 惰性解析）→ `(*构建器)(param_2)`【=E-0013 的 24 薄壳工厂】→ FUN_6f095a50 挂接 → FUN_6f091430 → 新屏 **槽55(+0xdc) FDF 初始化**，返 0 则 **槽54(+0xd8)(1) 卸载** 返空——与 E-0008 切屏旧屏卸载 +0xd8(1) 同槽，接口三角自洽。FUN_6f3392c0/FUN_6f2c2720=ScoreScreen 跳过对（音频会话挂接 DAT_6fbe5d88 / 按描述符音频槽启乐 FUN_6f324ad0 同 E-0008 锚）。
- 事实④（新锚全局/字段，字节面）：DAT_6fbba11c 当前屏、DAT_6fbb9d98 焦点持有者、DAT_6fbb9d8c 广播③接管者、DAT_6fbb9d84 槽17 重定向对象（模态嫌疑）；帧字段图（+0xc 旗标/+0x1c 子链头/+0x20·+0x38 委托与父/+0x74·80 焦点上文/+0xb0 五旗标位/+0xb4 委托/+0x108 命中区/+0x160 槽54 释放对象/+0x168..0x17c 声音组）见摘要。
- 互证：E-0004b vt1/vt11/vt12、E-0031 表尾 COL 五字段、E-0008 前 42 槽逐值+0xd8、E-0013 薄壳工厂=(*this+0x100) 直调、E-0015 槽2、E-0055 KEYBOARDFOCUSCONTEXT/声音槽 0x170 族；E-0061（21:17 认领）KEYBOARDFOCUSCONTEXT 五件含 FUN_6f09cca0（本刀槽33 体被调）——衔接面在案。
- 适用范围：静态语义与结构面；不含运行时事件分发（谁调槽14-24/31-33）与消息循环宿主（E-0061 消息分发链面）。
- 未决（8 项详摘要）：①槽14-24 事件语义名（需输入分发消费侧）；②事件分发器/消息循环宿主；③槽6/7/8 被调 FUN_6f09c9f0/cfd0/cee0 三体；④字段逐类归属与 vtordisp；⑤FUN_6f06aef0 全局对象来源与就绪位写入方；⑥this+0x100 构建器槽与 E-0008 描述符表 24 构建器装载路径；⑦槽55 屏幕 vtable 同位逐屏对表；⑧DAT_6fbb9d84/98/8c 身份与 FUN_6f766840/6f76b420。
- 提交刀面：2 job + 补录 1 job 配方 + raw×3 + 探针 1 + 摘要×2 + 本条登记 + `docs/matrix.md` 屏幕管理器行；不触 `src/`、不触他窗在途（两 E-0061 认领段原样保留工作树不代提交）。

### E-0057 FrameDef 词法器 DFA 推进规则重建 + 66 档全语料验证（部分证据→契约闭合，2026-11-10 第十一窗续二/零桥本地线）

（命名注记：本条文件面 `probe_e0057_lexer_dfa.py`/`e0057-lexer-dfa.txt` 于 21:0x 起在树，E-0062 窗登记时已注明「DFA 接受表提取归 lexer_dfa 窗」并让面；登记时号位已至 E-0062，本条按文件面取 E-0057。**撞号提示**：树内另有他窗在途条目同名 E-0057（BLP1 调色板路径），按「先落条目得号、以提交序为准」本条先提交占位，对方按惯例顺延并记命名注记即可，不要求其改文件名。）

- 任务/范围：收口 E-0050 未决⑤（DFA C/D/E/F 四表推进规则）；顺带闭合 E-0062 未决①（语句关键字↔token）、勘误 E-0011（字典表口径）与 E-0014（锚点 token 段）。
- 目标二进制及哈希复核：`Game.dll` sha256 `e04d1716…7b09d0c3a` + `war3.mpq` sha256 前 8 `0516a94a`（探针双断言）。**零桥**：表/字典本地直读，语料经 E-0009 `Archive`（E-0006/E-0007 解密链）。
- 输入（全部在库）：E-0050 表物理面（A/B/C/D/E/F/G 七表）、`out-20261110042734-e11-lineproc-ouci.json`（E-0014 词法器伪码，232-case 阶梯逐字解析源）、`.rdata` 0x6f958634 字典表 78 条、66 档 FDF 语料。
- 产物：`evidence/parsers/probe_e0057_lexer_dfa.py` → `evidence/summaries/e0057-lexer-dfa.txt`（65 行，sha256 `d6c10c32…060decd8`，断言 176/176，连续两次运行同哈希、无时间戳）。
- 事实①（转移规则，伪码 70-76 行锚）：`idx=F[s]+ch`（F=rowbase）；合法 iff `idx<0xa97 && D[idx]==s`（D=check）；新态 `C[idx]`；非法走 `E[s]` default 失败链至 0x6f2——**双数组 trie + default 链（Aho-Corasick 形）**。接受（91-92 行锚）：`B[s]<B[s+1]`（**相邻窗**，非 2s 偶窗），描述符 `A[B[s]]` 低 9 位=类 id。阶梯：232 case，0x1d..0x37 返字符自身，0x38..0x10a→0x117..0x1e9 线性**除 7 个交换点**（0x8b↔0x8c、0xdf↔0xe0、0xf9/0xfa/0xfb 组）。
- 事实②（**E-0011 勘误**）：24B×78 字典条目 `{名1,T,名2}` 是 **token→显示名字典**：T=名2 的 token、名1=T−1（77 条 DFA+阶梯+字典三角全一致 + 1 条标签行 'Literal Long/Float'）——E-0011 表头「名1=token」口径颠倒，名→id 全体移一位（`<<=`=0x103 非 0x104、StringList=0x118、Texture=0x119）；E-0014「锚点 BOTTOMLEFT..RIGHT=0x1bb-0x1c2」勘误为 **0x1ba..0x1c1**。字典每条覆盖 {T−1,T}、步进 +3 → **每三槽一无名空档**（0x117 Frame、0x11a String、0x180 Height 等 41 名/语料 4518 处）——「在字典」不得作关键字判据。E-0011 记 158 名 vs 实测 156（含 2 标签），差 2 待核其口径。
- 事实③（**语句级 6 槽 token 定案**，闭 E-0062 未决① + 勘误其处理器名标签）：0x117=Frame、0x118=**StringList**、0x119=**Texture**、0x11a=**String**、0x11b=IncludeFile；Layer=0x18c 不在派发 6 槽；0x120 语料零出现、字典无名（源序位于 UseActiveContext 与 BackdropBackground 之间的无名关键字；E-0062 处理器语义=名+'/'模板查找）。
- 事实④（**回退位图死代码定案**）：max(A)=0x10b<0x200 → 全描述符 desc>>9==0 → 伪码 93-95 行 iVar3 恒 −1、0x6fbb8c04 位图走查（E-0062 事实④读侧）**对本档表集永不执行**；token 终点=回扫最近接受态（本刀重构路径即唯一执行路径）。
- 事实⑤（特殊类逐类定案，语料计数）：类0=空白/换行串 31079（default strtol→0x100 路径）、类1=`//` 行注释 624、类2=**UTF-8 BOM**（EF BB BF，3 档文件头）、类3=`/*` 块注释 20（case 3 调 FUN_6f06d610 参数串 `*/`，跳段未复刻、注释内按普通 token 计噪声）、类5=带符号十进制 114、类6=十六进制 0、类7=0/八进制形 122、类8=浮点 4963。
- 事实⑥（语料验证）：66 档全量词法 token 总数 73972；字典覆盖关键字 **7232 处零失配**（文本==字典名 100%）；154 关键字名（78×2−2 标签）DFA→token→字典名 100% 回环；死点 30 处全在 GlobalStrings.fdf 且 100% 紧随**串值内嵌引号**终止的类4串（如 `…被开启|N|N"连接到…`——内嵌引号使 DFA 提前收串，后续 zh-CN 字节根态不可达 → 原版虚表+8 未知字符回调路径，伪码 105-106 行，本刀按跳 1 字节重构）。
- 互证：表非零计数/D[0]/F[4]/G 八字节逐项==E-0050；E-0062 事实④的 0x6fbb8c08 起点表读侧定位（本刀证起点恒 0 成立）；E-0009 Archive 三锚等价（探针链）。
- 适用范围：静态 DFA 规则、字典口径、语句 token 名、位图死代码结论、语料级 token 行为。**不含**：起点表第二槽差异面、FUN_6f06d610 跳段体、Ordinal_574/575 数值换算、未知字符回调语义、解析器层对类0 空白 token 的过滤面。
- 实现：纯取证刀，`src/` 零改动，未跑 test/build（无产品变更不涉工程验证）；探针断言 176/176+双跑同哈希为验证结果。
- 未决：① 起点表 0x6fbb8c08 第二槽（`[前字符==换行+续行标志]` 索引）真值与差异面（本刀起点恒 0 由 154 关键字+66 档全消费反证）；② 若他档表集出现 desc≥0x200 描述符，位图走查与「构造侧」才需重开（本档死代码）；③ 0x120 无名关键字定名；④ E-0011「158 名」计名口径；⑤ 类0 空白 token 在解析器层的过滤面（疑按 token 0x100 数值类丢弃，未证）。
- 提交刀面：探针 + 摘要 + 本条登记，共 2 新增文件 + 本文；不触 `src/`、不触 `docs/matrix.md`、不触他窗在途（e0061 双认领面/e0059 已落库面/blp 面/e0062 产品化认领）。

**认领（2026-11-10 21:34，第十二窗续四/共享桥线）：E-0063 SetScreen 20 调用方触发场景**——EVIDENCE 深挖顺序第 4 项（E-0008 未决收口；E-0059 已落库，CGlueMgr 面不再在途）：xrefs 定位 FUN_6f2e6520 全部调用方 → 批量反编译 → 逐调用方给出触发场景（用户动作/游戏状态→屏枚举实参）。刀面：jobs/raw/summaries e0063-* + 本条；不触 `src/`、不触 matrix.md（E-0059 窗刚改过屏幕管理器行）、不触他窗在途（e0061_msg_dispatch/e0057_lexer_dfa/framedef 写码窗）。

**认领（2026-11-10 21:20，第十一窗续二/零桥本地线 + 共享桥 1 job）：E-0061 引擎消息分发链——FUN_6f14e350 分发器体 + 第二泵宿主定界 + BlizPlay wndproc 收口**——① FUN_6f14e350（E-0056 新开未决：泵 0x6f148960 的 thiscall 分发目标，引擎内路由）；② DispatchMessageA@0x6f1533e3 第二泵宿主（E-0056 候选尽未决：扩大回扫窗口至 0x600 + SSE 解码器重攻）；③ FUN_6f0ea020 BlizPlay wndproc 体（E-0018 遗留未决，E-0012 未决列表同名项）。刀面：`evidence/parsers/probe_e0061_msg_dispatch.py` + `evidence/summaries/e0061-msg-dispatch.txt` + 共享桥 1 轻量交叉 job + 本条登记；纯取证不触 `src/`，不触第十三窗（e0059 vtable 面）、第十二窗（E-0060 gluefaces 面）、第十窗（BLP 收尾面）。验收：三目标各定界至 ret+CC 或显式失败原因；分发器被调面逐 call 归类；wndproc 按消息号 switch 全表化（消息号按 WinUser 公开值对照，命中标高置信）；摘要确定性双跑同哈希。

### E-0061 引擎消息分发链：UI 键路由分发器/第二经典泵/BlizPlay wndproc（部分证据，2026-11-10 第十一窗续二/零桥本地线 + 共享桥 1 job）

- 目标：`Game.dll` sha256 `e04d1716…7b09d0c3a`（探针内置断言复核）。
- 产物：`evidence/parsers/probe_e0061_msg_dispatch.py` → `evidence/summaries/e0061-msg-dispatch.txt`（400 行，sha256 `3282db63…2a9bf4`，双跑同哈希）；job `evidence/jobs/job-e61a-msg-xcheck.json` → raw `evidence/raw/out-20261110133030-e61a-msg-xcheck-9u2f.json`（sha256 `26a97605…e183bc1d`）。
- **本刀解码器扩展（原并集优先、失败才兜底，不偷已解形态）**：裸 0F 双字节 SSE/MMX 形态（0x10/11/28/29/2A/2C/2D/5A/5B/58-5F/D6/EF/12/13/16/17，命名「0F_op2」诚实标签、长度=2+modrm）——第二泵宿主卡点 0F 5B（cvtdq2ps 家族）由此收口；**宿主边界扫描补 C2（ret imm16）与 CC 填充两类哨兵**（E-0046 原版只扫 C3——0x6f153343 的 C2 即其漏点实证）。
- 事实①（闭合 E-0056 未决「FUN_6f14e350 体」）：**UI 键盘路由分发器**（115 指令，thiscall this+MSG*）：MSG 布局 [esi+4]=message/[esi+8]=wParam/[esi]=hwnd；三分支——ESC(0x1b)+WM_KEYDOWN：hwnd→窗口对象（**FUN_6f149710=hwnd 解析器**）type==4 时 GetWindowLongA(GWL_ID,-0x10)&4 测试→FUN_6f14b7c0；WM_CHAR(0x102)：type==4→**FUN_6f14af70(对象,字符)**、type==0xa→FUN_6f14afa0，返回 0 时 **FUN_6f14d370=MessageBeep(0)**（无效输入哔声）；VK_RETURN(0xd)+WM_KEYDOWN：[edx+4] 位 0x40 门控 + **跳表 0x6f14e4a4**（索引字节表 0x6f14e4ac，[edx+0x10]+0xfa∈[0,0xe] 15 路）；另有 TAB(0x9)+WM_KEYDOWN 焦点链（FUN_6f14d8b0 三态查询/6f14bca0/6f14d190）；**默认尾=IsDialogMessageA(hwnd, msg)**。
- 事实②（闭合 E-0056 未决「第二泵宿主」）：**泵循环体 0x6f15336e..0x6f15347e（91 指令）=经典泵**：Peek(PM_NOREMOVE 探询)→**退出对检查 [0x6fbdab7c]≠[0x6fbdab78]**（每步后复查）→GetMessageA（0=WM_QUIT 出口）→**FUN_6f14db00(msg) 引擎预滤**→TranslateMessage→DispatchMessageA→循环回 0x6f15336e。0x6f15336e 为跳入式循环头（ebp 帧属外框；0x6f153344..0x6f15336d 为上一函数干净收尾 `ret 0xc`）；外框入口未定界（0x6f152f00-0x6f153300 区线性解码为 0xC 间隔 ret 级联，疑数据/跳表区）。
- 事实③（闭合 E-0018 未决「FUN_6f0ea020 BlizPlay wndproc」）：/GS 帧 wndproc（99 指令，ret 0x10）：消息≤0x100 走**跳表 0x6f0ea24c**（索引字节表 0x6f0ea260，msg-1≤0x1b 共 28 路）；**WM_KEYDOWN 且 wParam∈{VK_RETURN(0xd), VK_ESCAPE(0x1b), VK_SPACE(0x20)}→FUN_6f0e9c90+FUN_6f0e9720（E-0022 已证=BlizPlay 退出 gamma 恢复）+DestroyWindow**——「按键跳过启动片头」输入面定案；WM_LBUTTONUP(0x202)/WM_RBUTTONUP(0x205) 同销毁路；WM_SYSCOMMAND(0x112)/WM_TIMER(0x113) 走 [0x6fbc547c] 门控分支；默认 DefWindowProcA。
- 互证：桥 job e61a 两址伪码（72/94 行）锚点全中——分发器含 0x1b/0x100/0x102/IsDialogMessage/GetWindowLong、wndproc 含 0x1b/0x100/DestroyWindow；槽名全按 Pe.imports 解析（MessageBeep/IsDialogMessageA/TranslateMessage/DispatchMessageA/GetWindowLongA/DestroyWindow）；E-0022 FUN_6f0e9720 与③调用点对合。
- 适用范围：静态结构与调用形状。不含：FUN_6f149710/6f14af70/6f14afa0/6f14b7c0/6f14d190/6f14d8b0/6f14db00 函数体、跳表 0x6f14e4a4 与 0x6f0ea24c 逐路语义、外框入口、[0x6fbdab7c/78] 退出对写侧、运行时。
- 未决：适用范围排除项 + 两外窗间 E-0057 双号占用（BLP 调色板 vs FrameDef 词法 DFA）按惯例由后到刀勘误，本刀不触。
- 提交刀面：探针+摘要+job+raw 4 新增文件 + 认领块 + 本条登记；不触 `src/`、不触 `docs/matrix.md`、不触他窗在途（lib.rs/EVIDENCE.md 他窗工作树改动零卷入）。

### E-0063 SetScreen 20 调用方触发场景定案（部分证据，2026-11-10 第十二窗续四/共享桥+零桥；认领 21:34 在案）

- 目标：`Game.dll` sha256 `e04d1716…7b09d0c3a`。收口 E-0008 未决「20 调用方触发场景逐处取证」（深挖顺序第 4 项）。job×2 + 零桥探针：raw `out-20261110132934-e63a-xrefs-exzx.json`（`66b38b71…`，xrefs **恰 20 处**与 E-0008 计数精确一致）+ `out-20261110133007-e63b-callers-0ehz.json`（`619eee64…`，20 宿主函数 **20/20** 伪码）；调用点汇编面 `evidence/parsers/probe_e0063_setscreen_callers.py` → `e0063-callsites.txt`（断言 22/22）。摘要 `e0063-setscreen.txt`（自足版）。
- **调用约定定案**：`SetScreen(ECX=屏枚举, EDX=辅助参)`——**ECX 是枚举非 this**（Ghidra 两参全丢；单例由体内 FUN_6f2c0920 自取）。规范装载 `xor edx,edx`+`lea ecx,[edx+K]`。**方法学再证：Ghidra 寄存器参丢失必须汇编面复核**（首轮 imm 提取误取 handler 返回值，10 处假 0x1）。
- **六常量触发场景**：启动序 FUN_6f029710→**2 MainMenu**；存档流 FUN_6f1c2a90 与终局 FUN_6f391f50→**0xc ScoreScreen**；载入流 FUN_6f2848d0/6f284f90→**1 Loading**；FUN_6f2d30c0→**2 返回主菜单**。
- **十四变量点=数据驱动切换定案**：ECX 取自事件处理器对象字段（`[esi+0x174]`×4、`[esi+0x168]`×2、+0x178/0x17c/0x180/0x1b4/0x270/0x2c0、`[edi+0x250]`）；宿主集中在 0x6f2d0db0-0x6f2d30e0 的 **switch(param_1+8) 事件分派器簇**（13 处）+4 处散点。命中分支后共享习语：`or [0x6fb662e8],1`（**切屏挂起全局标志**）→ `SetScreen(字段枚举,0)`——**屏间跳转表数据驱动而非硬编码**。
- 互证：xrefs 20==E-0008；常量目标屏全落 E-0008/E-0020 枚举表且语义自洽；0x6fb662e8 接 E-0008 切屏中态；簇内 FUN_6f09cca0(1,0,0)=E-0061 焦点移交消费实证；与 E-0059 槽 14-24 事件族相邻互补。
- 适用范围：静态调用面与触发场景。未决：①14 变量点逐屏枚举值（须处理器构造侧，字段偏移已录）；②EDX 辅助参语义；③FUN_6f0aedf0 INI 探询键名；④0x6fb662e8 其余位与消费方；⑤FUN_6f296850/6f2e2790/6f2e4170 类归属（接 E-0059 未决①）。
- 提交刀面：2 job + 2 raw + 1 探针 + 2 摘要 + 本条登记（认领段升级）；不触 `src/`、不触 matrix.md、不触他窗在途（e0064 认领/e0061_msg_dispatch/e0057_lexer_dfa/framedef 写码窗）。

**认领（2026-11-10 21:24，第十窗续二/零桥写码线；21:44 让号重登：原拟 E-0062，提交窗 e433806（FDF 语句派发层）已占用该号，E-0063/E-0064 亦被他窗认领在案，顺延取 E-0065，刀面内容不变）：E-0065 帧定义体系三层静态面产品化——注册表工厂层 × 分配包装层 × INHERITS 施加层级树/拷贝集**——消费已登记证据落 Rust 静态表：E-0052（33 注册工厂 IFDFile.cpp + 25 分配包装 FrameDef.cpp + RTTI 命名层双射 + 类型 id 线索 + 两层构造带不相交）、E-0053（施加 33 槽定界 + 层级树 32 边单根 BASE + 逐型拷贝集 + 三种拷贝机制 helper 语义 + 四尾派发边与 E-0054 互证）、E-0027/E-0050H（施加分发表 `PTR_FUN_6fb66028` 33 槽+终哨 0x1bf）、E-0016/E-0030（注册表在库可活档互证）。刀面：`crates/war3/src/framedef.rs`（新模块：APPLY[33]/FACTORIES[33]/WRAPPERS[25] 常量表 + 层级树查询）+ `crates/war3/tests/framedef_e0065.rs`（新）+ `crates/war3/src/lib.rs`（一行声明）+ 本条登记 + `docs/matrix.md` 帧类型注册表/FDF 行更新（INHERITS 主面登记按 E-0054 注记归位）；不触 `src/fdf`、`src/frametype.rs`、`src/blp`、`src/mpq`、`src/prefs`、`src/glue`，不投共享桥（零桥），不触他窗在途（e0059 vtable/e0060 gluefaces 暂存面/E-0061 双认领两窗/e0057 lexer_dfa）。验收输入/预期：① FACTORIES[33] 与活档 `FrameTypes::parse` 逐槽互证（名/工厂址/序全等），默认工厂 0x6f073bc0 锚；② APPLY[33].fn_va 与活档 `0x6fb66028` 分发表 33 u32 逐值相等、槽 33=0x1bf 终哨；③ 层级树 33 节点 32 边单根 BASE 无环全达，四尾派发边（BUTTON/RADIOGROUP→CONTROL jne、SIMPLETOP→FRAME jne、LISTBOX→CONTROL jmp）恰为 E-0054 四委派边；④ 类型 id 线索：33 工厂判别实参==槽位 id（0..0x20），IFDFile.cpp 行号集合=={0x155..0x1b5 步进 3} 恰 33 值；⑤ 25 包装↔25 型 RTTI 命名层双射（剥 C 前缀+Frame 后缀），无包装 8 型恰为 {BASE,CONTROL,EDITBOX,FRAME,HIGHLIGHT,SIMPLEMESSAGEFRAME,TEXT,TEXTBUTTON}；两层构造带 [0x6f06f000,0x6f08e670)/[0x6f0a2c20,0x6f0bc000) 不相交且工厂/包装构造目标零交集；⑥ 拷贝集逐槽转录（FRAME 12 对/TEXT 14 对/EDITBOX 11 对等 123 对总数）+ 引用计数采纳/守卫读名/点设置对/未归类 helper 逐槽计数如实登记（CONTROL 7/7、SPRITE 2/1、SIMPLEFRAME 0/2/2/14），计数不作语义解释；⑦ 未证处留开：IFD→包装桥接调用链（命名层双射≠创建路径闭合）、+0x48 位掩码初始化规则（类型相容判据不可据此宣称祖先闭包）、无包装 8 型运行时创建路径、默认工厂 FUN_6f07f950/FUN_6f07f860 助手体与 0x189 完整语义、未归类 helper（0x6f075990/共享尾块 0x6f08dcd0 族等）逐体语义。

### E-0065 帧定义体系三层静态面产品化：注册表工厂 × 分配包装 × INHERITS 施加树/拷贝集（已验证，2026-11-10 第十窗续二/零桥写码线；原拟 E-0062，e433806 已占用，让号顺延）

- 目标：消费 E-0052/E-0053/E-0054/E-0027/E-0050H/E-0016/E-0030 已登记证据，落 Rust 静态常量表 + 活档互证测试；`Game.dll` sha256 `e04d1716…7b09d0c3a`（测试内置断言，语料缺失/摘要不符即红）。
- 产物：`crates/war3/src/framedef.rs`（新模块：`FACTORIES[33]`/`WRAPPERS[25]`/`APPLY[33]` 常量表 + `EdgeShape`/`ApplySlot::is_pure_delegate` + `factory`/`wrapper_for`/`apply_slot`/`ancestor_chain` 查询；常量 `APPLY_TABLE_VA=0x6fb66028`、终哨 `0x1bf`、`DEFAULT_FACTORY_VA=0x6f073bc0`、两层构造带 `[0x6f06f000,0x6f08e670)`/`[0x6f0a2c20,0x6f0bc000)`）+ `crates/war3/tests/framedef_e0065.rs`（7 档）+ `crates/war3/src/lib.rs`（模块声明一行）+ `docs/matrix.md` 两行更新 + 本条登记。
- **活档互证①（工厂层）**：`FACTORIES[33]` 与 `FrameTypes::parse`（E-0030 读取面）逐槽名/工厂址/序全等（33/33），默认工厂 `0x6f073bc0` 锚——静态转录与活库注册表双向闭合，槽序错位即红。
- **活档互证②（施加层）**：`APPLY[i].fn_va` 与活档 `0x6fb66028+i*4` 逐 u32 相等（33/33），槽 33 终哨 `0x1bf`（E-0050H）——`FUN_6f072f00` 分发表锚定。
- **③层级树**：33 节点 32 边单根 BASE、无环全达（每型基链终止于 BASE）；TEXTBUTTON 深 5 链 `[TEXTBUTTON,BUTTON,CONTROL,SPRITE,FRAME,BASE]`、SIMPLECHECKBOX 经 SIMPLEBUTTON→SIMPLEFRAME→BASE 恰与 E-0053 树一致；尾派发边恰四条=BUTTON→CONTROL(jne)/RADIOGROUP→CONTROL(jne)/SIMPLETOP→FRAME(jne)/LISTBOX→CONTROL(jmp)，与 E-0054 四委派边独立互证；BUTTON/RADIOGROUP/SIMPLETOP 纯委派（`is_pure_delegate`），LISTBOX 尾跳前有自有拷贝（E-0053 对 E-0054 的勘误口径如实入表）非纯委派。
- **④类型 id 线索**：33 工厂判别实参==槽位 id 全等；IFDFile.cpp 行号集合恰 `{0x155+3k}` 33 值；注册序↔行序倒挂恰三对 `(SPRITE,MESSAGE),(MESSAGE,TEXT),(LISTBOX,STATUSBAR)`（E-0052 事实①如实转录，不作公式断言）。
- **⑤包装层双射**：25 包装型∪8 无包装型==33 注册型不重不漏；RTTI 命名层双射按 E-0052 事实⑥两分支容忍（剥 C 全等或再剥 Frame 后缀——`CSimpleFrame→SIMPLEFRAME` 全等分支、`CSpriteFrame→SPRITE` 剥后缀分支）；两层构造带不相交、构造目标零交集（CONTROL/BUTTON 共享 IFD 构造 `0x6f07fe00` 属工厂层带内合法同址，与包装层无交集）；行号域 48..133 唯一升序、登记缺口 {54,60,90} 不在列（96 缺席与 117→121 段差 E-0052 未列缺口清单，如实不作断言）；尺寸界 min `0x124`/max `0x8fc`=CSimpleTop（E-0019 未决闭合锚）。
- **⑥拷贝集转录**：无条件拷贝对总数 123；零拷贝 8 槽恰 {BASE,BUTTON,SCROLLBAR,RADIOGROUP,MODEL,DIALOG,SIMPLETOP,SIMPLESTATUSBAR}（注册序）；代表槽逐偏移锚 FRAME 12 对（0x50..0xd4 全列）/SPRITE {0x110,0x114,0x118}/LISTBOX {0x1b8..0x1c4}/TEXT 14 对计数；逐槽偏移升序无重复自检；helper 计数形态如实登记不作语义解释（CONTROL 守卫/采纳 7/7、SPRITE 2/1、HIGHLIGHT 2/1、SIMPLEFRAME 采纳/点设置/其他 2/2/14、FRAME 采纳/点设置 3/2）；采纳调用总数 44 分布于 19 槽（E-0053 事实⑤「守卫/采纳不必 1:1」口径保持）。
- **⑦API 冒烟**：`factory("GLUEBUTTON")=None`（派生名走 E-0030 派生表非工厂层）、`wrapper_for("TEXT")=None`（无包装 8 型）、BASE/`SIMPLEMESSAGEFRAME` 施加址锚 `0x6f06e990`/`0x6f08e5c0`。
- 验证：`cargo test -p war3 --test framedef_e0065` 7/7；全套 `./war3rs.ps1 test` **129 通过 0 失败**（前基线 122 + 本刀 7）；clippy framedef 零告警（boot.rs 既有十六进制分组告警非本刀面）。
- 未决留开：IFD→包装桥接调用链（命名层双射≠创建路径闭合）、`+0x48` 位掩码初始化规则（类型相容判据，不得据此宣称祖先闭包语义）、无包装 8 型运行时创建路径、默认工厂两助手体（FUN_6f07f950/FUN_6f07f860）与终哨 0x189 完整语义、未归类 helper（0x6f075990、共享尾块 0x6f08dcd0 族等）逐体语义。
- 提交刀面：framedef.rs + framedef_e0065.rs + lib.rs + matrix.md 两行 + 认领块/本条登记；零桥不投；不触他窗在途（e0061_msg_dispatch 探针/摘要、e0063/e0064 认领、E-0057 双号面——后者按 E-0061 引擎消息分发链条目「后到刀勘误」惯例留待后刀）。

### E-0066 FDF 属性派发机制定案：每型 0x430 行 + 170 条静态注册表 + 属性环全解（部分证据，2026-11-10 第十三窗续二/本地线 + 共享桥 2 单呼）

（命名注记：登记时 E-0064 已被 24 屏 vtable 面认领（21:36）、E-0065 已落库（framedef 产品化），本刀顺延取 E-0066。）

- 目标：`Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（探针内置断言复核）。闭合 E-0062 未决③（属性逐名处理机制层）；**勘误闭合 E-0016「终哨 {0,0x189}@0x6f956ff0」与 E-0019/E-0030「0x189 语义」**。
- REA（2 单呼）：`evidence/raw/out-20261110133032-job-29a6.json`（sha256 前 16 `8ca3f67f…`；FUN_6f0785b0 属性环伪码 + xrefs 0x6fbb898c 四址）、`out-20261110133336-job-66nr.json`（xrefs 0x6fbb906c/9074 仅读侧）。
- 解析：`evidence/parsers/probe_e0066_attr_dispatch.py` v1 → `evidence/summaries/e0066-attr-dispatch.txt`（369 行，sha256 `9685bc3d…838c16f4`，双跑同哈希；含 170 条全量表 + 建表循环反汇编断言锚×7）。
- 事实①（属性环）：Frame 语句处理器（FUN_6f07c2b0，e57a raw）尾段 expect '{' 后 `while(token && FUN_6f0785b0(...))` 逐属性——**FUN_6f0785b0**：token==0x7d('}') 退出；查**每型哈希**（行=`DAT_6fbb898c+frame类型id(+0x2c)×0x430`，桶@行+0x424/掩码@行+0x42c，0xc 步长链）→ 未命中查**全局兜底表 DAT_6fbb906c/9074** → 节点+0x18 处理器(param_2,frame,param_5)；双未命中报 `"(%s//%d) Error, token \"%s\" invalid for given frame type!"` 返 0 终止块。
- 事实②（每型行布局 0x430B）：+0 已建标志/+4 计数(≤64)/+0x8 token[64]/+0x108 valC[64]/+0x208 valB[64]/+0x308 零[64]/+0x408 哈希头/桶@+0x424/掩码@+0x42c；Frame 语句处理器栈副本 +4..+0x408 恰 0x101 dword=count+数组1..4。
- 事实③（**建表器 FUN_6f07ac70**，E-0019「默认槽消费方」身份修正=每型行惰性初始化器）：行+0==0 则读**静态表 0x6f956ff0 ×170 条 ×0x14B** `{bit,token,fnA,valB,valC}`，以帧 +0x48 相容掩码 `test 1<<(bit&31)` 过滤（E-0027 位掩码第二消费点），命中 GetOrAdd（fnA→node+0x18）+ append 四并行数组；建毕行+0=1。
- 事实④（**静态表实体**）：170 条全量入摘要（fnA 全为 .text 或 0；bit≤31×164、bit==32×6 经 shl 别名位 0）；**表首条 {bit=0, token=0x189, fnA=0x6f073bc0=默认工厂}——E-0016 类型注册表实止于 0x6f956fe8（33 槽），0x6f956ff0 是属性注册表首条而非终哨**；fnA 去重 0x6f0837d0×7 为主频。bit=1 段含 token 0x119(StringList)/0x11a(Texture)/0x120 等语句级 token 注册为 Frame 块内属性——**嵌套语句机制实证**。
- 互证：E-0062（Frame 语句处理器/分发器）、E-0053（帧型注册表对象 0x6fbb8984——DAT_6fbb898c=其+0x8 成员）、E-0027（+0x48 掩码）、E-0016/E-0030（注册表界址勘误）、E-0057 lexer DFA（token 指派——其与本表/关键字表的对应张力移交该线收口）。
- 适用范围：派发机制、行布局、静态表实体；不含 token↔属性名终局映射、处理器逐体语义（0x6f073b60-0x6f08e5c0 族）、数组2/3 消费方、全局兜底表填充方。
- 未决：① DAT_6fbb906c/9074 填充方（仅读侧 xref，疑同族对象间接）；② 数组2/3（valB∈{0,1} 旗标嫌疑/valC 多零）消费方；③ bit==32 六条（SIMPLE 族 fnA）别名注册语义；④ token↔名终局（158 关键字名 vs 170 条 token——依赖 E-0057 线标识符 token 机制）；⑤ FUN_6f078700 前置检查与 FUN_6f07b040 GetOrAdd 体。
- 提交刀面：探针 + 摘要 + raw×2 + 本条登记共 3 新增文件 + 本文；不触 `src/`、不触 `docs/matrix.md`、不触他窗在途（E-0064 vtable 面/E-0065 已落库 framedef/blp 收尾）。

### E-0064 24 屏 vtable 主表 RTTI 定案 + 逐屏覆写面语义（部分证据，2026-11-10 第十三窗续/零桥本地线 + 共享桥批量）

- 任务/范围：E-0059 未决⑦收口——24 屏 vtable 同位对表、逐屏覆写面清点与语义、内嵌成员组成。闭合 E-0020「24 构造包装双写形态」的表值面（同类双槽=主表+次表两地址，勘精 E-0015「同 vftable」符号层表述）。
- 目标：`Game.dll` sha256 `e04d1716…7b09d0c3a`（探针双断言 + 102 份伪码 subject 逐份钉哈希；共享桥 driver 4256 目标未切）。
- 解析：`evidence/parsers/probe_e0064_screen_vtables.py` v3（零桥：ctor/构建器体内 `C7 /0` 位移感知直扫取全部表候选 → 各自表尾 RTTI 类名链（E-0031 同构）→ 主表=类名匹配者、多继承同名对取 disp 0 写入；双跑同 sha256 `4013a7c3…f183eab5`）→ `e0064-screen-vtables.txt`；`job-e64a/e64b-overrides.json` → raw `out-20261110134412-e64a-overrides-nrdw.json`（`1db9e746…870b5aa36`）/`out-20261110134420-e64b-overrides-4ljg.json`（`ff4e5855…940f2be1`）**102/102 全得伪码**（E-0059 已登 61 体/E-0060 已登面排重后投 102）→ `e0064-screen-overrides.txt`（语义自足版）。
- 事实①（主表定案+接口族）：24 屏主表全 RTTI 定名（基址表入摘要）；族分布 **57 槽×20（CFrame 直系）+ 59 槽×3（QuickReplay 对话框对 + MinimapImage）+ 95 槽×1（TeamColorMenu=CListBoxWar3 系）**；次表 @+0xb4 九槽族=多基次表。**勘精 E-0059**：屏幕族直派 CFrame（FUN_6f0a0b80），族基线槽 27/28/29 为 CFrame 层默认——CGlueMgr 的 CScreenFrame 层实现（0x6f0ca3xx 声音句柄释放/当前屏全局写清）是管理器专有，非屏幕机制。
- 事实②（内嵌成员组成，RTTI 定名）：CLoadingPlayerSlot 数组∈CLoading、CLoading∈CLoadSavedGameScreen、CLocalMultiplayerLoad∈CLocalMultiplayerJoin、CLocalMultiplayerCreate∈CLoadingPlayerSlot、CSaveReplayPanel+CScoreScreen∈CQuickReplayDialog、CSlashChatBox+CGlueToolTipWar3∈CPlayerSlot、CTimerTextFrame∈CTeamSetup、CTeamSetup+CTeamColorItem∈CTeamColorMenu、CModelCinematic∈CScoreScreen（E-0004 呼应）、CBattleNetCustomJoinPanel∈CCustomCampaignMenu。
- 事实③（槽角色消费侧定案）：**槽3=事件分发器**（switch 事件号 0..0xd → 逐屏处理器表；MainMenu 含 realm 回退链；无覆写时基线转发 this+0x20 对象——E-0059 vt3 语义接通）；**槽21=取消/返回**（param+0x10==0x200 → FUN_6f33b500 点击音 + 逐屏 FUN_6f2e4xx0(N) 切屏族，N 表入摘要；Loading 特例 0x201；MainMenu 多路 realm/relaunch 分流）；**槽30=入场 thunk**（`FUN_6f2e9660(2,0,this,id)` 逐屏 id 表：Options 0x15/CustomCampaign·LoadSaved·LMLoad 8/LMCreate·ViewReplay 9/LMJoin 0xc/Skirmish 2/GameChatroom 0xf）；**槽55=FDF 装载槽**（E-0059 工厂链消费面实锤：FUN_6f09c700 头 + 按钮名查找→this+0x1xx..0x3xx 逐屏字段 + FUN_6f0909c0(0,0,0) 子屏递归 + FUN_6f0bd750(+0xb4,1) + 事件注册对；失败返 0→槽54 卸载）；槽1 三形态析构（薄壳/带清理——Loading 释放玩家槽数组、TeamSetup 释放 TEAM_HEADER+槽数组/BN 族计时器注销）；槽11 渲染前覆写（Skirmish GetTickCount 300ms 节流、Loading 预载门、Options 状态机+FUN_6f023e00 偏好读）；槽27 拆除尾（Title 注销构造期两魔法常对事件=E-0015 未决消费侧闭合）。
- 事实④（FrameDef 名→字段映射锚，P1 页实现直供）：MainMenu 9 按钮（SinglePlayer/BattleNet/Options/Credits/Exit/LocalAreaNetwork/MainMenuLogo/RealmSelectOK/Cancel + **"14:40:13"/"Feb 11 2016" 构建时间戳串**）、Options 5、SinglePlayer 9、Skirmish 4、LMJoin 4、LMCreate 4、ScoreScreen Tab/4Column/5Column Button%d 族、**BattleNetMain TOS/NewAccount/ChangePassword/ChangeEmail/Logon/Agree/Disagree 族（联网账号表面实锚）**；Title 无槽55 覆写=纯代码屏（无 FDF 装载）。
- 互证：E-0059 槽位语义/工厂链（槽54/55 三角）、E-0020 构造三族+双写形态、E-0013 ctor 地址表、E-0008 描述符音频槽（FUN_6f33b500/6f324ad0 同族）、E-0004 CModelCinematic、E-0015 魔法常对/TITLE 面、E-0029 点击音。
- 适用范围：静态语义面（槽角色+逐屏覆写+按钮锚+成员组成）。不含：事件号语义名（E-0061 面接力）、FUN_6f2e9660 资源族本体、59/95 槽族覆写体、槽55 逐字段↔FDF AST 全量对表。
- 未决（7 项详摘要）：槽3 事件号定名；入场资源族 id→资源映射；槽55 字段全量对表；59/95 槽族覆写；CLoading 槽55 6KB 大体细读；按钮查找族 FUN_6f2922d0/6f2c3xxx 本体；MainMenu 时间戳串装载面。
- 提交刀面：探针 1 + 摘要×2 + job×2 + raw×2 + 本条登记 + `docs/matrix.md` §2 九行；不触 `src/`、不触他窗在途。

### E-0067 NetGameStore 存储层定案：CDataStoreChunked 全 API 面 + OsTcp 拉起实证（部分证据，2026-11-10 第十二窗续五/共享桥线；认领 21:52 在案）

- 目标：`Game.dll` sha256 `e04d1716…7b09d0c3a`。收口 E-0061 未决③。job×2：raw `out-20261110134413-e67a-netstore-pz95.json`（`187abd3c…`，构造三件 3/3）+ `out-20261110134636-e67b-slots-06lm.json`（`078e822f…`，两虚表全槽+thunk 22 址 21/21，0x6facca50 未定义过程）；虚表基址本地零桥直读（构造头 `mov [edi],imm`）。摘要 `e0067-netstore.txt`（自足版）。
- **类链四层闭合**：`CDataRecycler(FUN_6f78a330(8,8))` 子件（min/max 参数池 {vt,[1]=max(p2,1),[2]=min(p1,p2)}）→ **CDataStoreChunked(FUN_6f78ac60,"CDataStoreChunked.cpp")**（+0x18 挂 `TExtraInstanceRecycler<Chunk>` 表 0x6fa5d130；双分配 Ordinal_401 1×/2× chunk 容量（行 0x1d2/0x1d5）；+0x50/0x54 块链头）→ NetGameStore（E-0061）→ CSaveGame（E-0061）。
- **网络共用终证**：构造尾件 FUN_6f878cb0 = 纯 thunk → **FUN_6f161340 = W32\OsTcp.cpp 网络栈初始化**（`Ordinal_401(0x634,"W32\OsTcp.cpp",0x778,0)` + 七件链 + DAT_6fbe3520 全局）——**NetGameStore 构造即拉起 TCP 传输栈**。
- **虚表布局**：两表相邻叠放——回收器表 0x6fa5d130（6 槽）紧接主表 0x6fa5d148（15 槽，止于 "CDAt" 串界）。
- **分块存储模型**：字段 {+0x38 块容量, +0x40 块缓冲, +0x44 位置, +0x48 块序, +0x4c 当前块, +0x50/54 块链, +0x10 总长}；槽2 0x6f78b7a0 = **分块 Seek**（越块→FUN_6f78b430 算块序→相邻块 memcpy 双窗/FUN_6f78be70 装载/远块 memset）；槽3 0x6f78b8c0（3089B）= **双块滑动窗口读写核**（FUN_6f78b260 访存 + 增窗门）；回收器槽2 0x6f78a3c0 = allocate(tag)。
- 互证："CDataStoreChunked.cpp" 与 E-0017 CDataStore 同族；回收器 (8,8)/(0x10,0x10) 双实例互证；OsTcp 与 ws2_32 导入面（E-0003/4）相容；表叠放形态循 E-0031「布局以构造写入点为准」。
- 未决：① FUN_6f78be70/6f78b430/6f78b260 三件块访存内部；② 0x6facca50 未定义过程（可循 E-0054 字节定界）；③ ChunkHeader 字段与**存档写侧入口**；④ OsTcp 七件链（网络线后置）；⑤ 主表槽 4-14 逐件语义名（体在 raw 已归类）。
- 提交刀面：2 job + 2 raw + 1 摘要 + 本条登记（认领段升级）；不触 `src/`、不触 matrix.md、不触他窗在途。

### E-0069 FrameDef 关键字串全集枚举 + 带名属性→处理器→型位全表（部分证据，2026-11-10 第十三窗续三/零桥本地线）

（命名注记：登记时 E-0067（NetGameStore）/E-0068（消息分发被调簇）已被认领在途，本刀取 E-0069。）

- 目标：`Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（探针内置断言复核）。**零桥**：消费已落库 E-0057（DFA 表/step/ladder，其探针无主守卫故以「前缀 exec」切割复用至语料段前）+ E-0066（静态注册表 170 条）。闭合 E-0066 未决④。
- 解析：`evidence/parsers/probe_e0069_named_attr_map.py` v1 → `evidence/summaries/e0069-named-attr-map.txt`（14,373B，sha256 `f7165d4a…`，双跑同哈希）。
- 事实①（**关键字串全集**）：DFA trie DFS 枚举（起点 0、可打印 ASCII、双数组直转转移）——接受串 1,973；阶梯 token 235 个；**关键字 token↔串完美双射**（多名 token=无，除数值/标识符类）；数值/标识符类 0x100/0x101 各 10 串、**0x1ea=1,693 串=全部关键字前缀**（标识符机制：最长匹配取全关键字，非关键字词落单 token 0x1ea——E-0057 类 0x10b"语料最大类"实证其串集构成）。
- 事实②（字典交叉）：枚举∩字典 154/154、字典名全落枚举名集、仅字典有=无——E-0057 字典口径三角再证。
- 事实③（**带名属性注册全表**，E-0066 未决④收口）：170/170 条全部得名（无名=零）：SetPoint=0x1b8、Width=0x1e0/Height=0x180（同处理器 0x6f074010）、SetAllPoints/TabFocus 族=0x6f073ee0、**0x120=Backdrop**（E-0057 记"名未定案"、E-0062 误标"String 变体"——双勘误）、**0x189=ID**（E-0016"终哨"名的真身，默认工厂兼任其处理器）、SIMPLEFRAME(bit 27) 有独立属性族（0x6f074cxx 处理器带与 FRAME 族平行）、CONTROL 族 ControlArt/Style/Backdrop 五连（0x145-0x14a）、嵌套语句 Frame/Texture/String/Backdrop/Layer 作块内属性注册实证。
- 事实④（**bit==型注册序定案**）：31 个 bit 值恰=型注册序 0..32（缺 3=BUTTON、26=SIMPLETOP——E-0053 两守卫尾派发槽无自有属性，三方交叉自洽）；bit==32 六条=SIMPLEMESSAGEFRAME 型位超 32 位宽经 shl 别名位 0（沿 E-0066 未决③）。
- 事实⑤（语料抽查 walk 复核）：SetPoint/Width/Height/SetAllPoints/JUSTIFYRIGHT(0x17a)/BackdropBackground(0x121)/INHERITS(0x18a)/WITHCHILDREN(0x18b)/Anchor(0x11e) 逐词命中。
- 互证：E-0057（表/阶梯/字典/语句 token 定案）、E-0066（静态表/行布局）、E-0053（层级树+尾派发槽）、E-0062（处理器地址族）、E-0016/E-0030（0x189 勘误链）。
- 适用范围：静态串集/名映射/注册表联表事实；不含 170 处理器逐体语义（值语义最终层，fnA 族 0x6f073b30-0x6f08e5c0 留后刀）、运行时行为。
- 未决：① 170 处理器 fnA 逐体（消费侧可按名先行映射）；② valB∈{0,1}（疑块内语句位）与 valC 语义；③ bit==32 别名注册语义；④ 数值类 10 串集与类 0/1/2 的 base 差异（沿 E-0057 未决）。
- 提交刀面：探针 + 摘要 + 本条登记共 2 新增文件 + 本文；不触 `src/`、不触 `docs/matrix.md`、不投共享桥、不触他窗在途（E-0067/E-0068 认领面）。

**认领（2026-11-10 21:58，第十一窗续三/零桥本地线 + 共享桥 1 job）：E-0068 消息分发被调簇逐体——E-0061 未决收口**——① FUN_6f149710（hwnd→窗口对象解析器，33 指令）；② FUN_6f14af70/6f14afa0（WM_CHAR 双类型处理器）；③ FUN_6f14b7c0（ESC 处理器）；④ FUN_6f14d190（TAB 焦点链，134 指令）+ FUN_6f14d8b0（三态查询）；⑤ FUN_6f14db00（第二泵引擎预滤）；⑥ 跳表 0x6f14e4a4（VK_RETURN 15 路）逐路目标与头形状；⑦ 跳表 0x6f0ea24c（BlizPlay msg≤0x100 28 路）逐路。刀面：`evidence/parsers/probe_e0068_dispatch_callees.py` + `evidence/summaries/e0068-dispatch-callees.txt` + 共享桥 1 轻量交叉 job + 本条登记；纯取证不触 `src/`，不触第十二窗（E-0067 NetGameStore 面）及其余在途。验收：每体定界至 ret+CC 或显式失败；跳表逐路给目标地址+头 4 指令+消息号对照；被调的虚调用形状（vt+off）标注不猜归属；摘要确定性双跑同哈希。

### E-0068 消息分发被调簇逐体：hwnd 解析/字符插入/修饰键探针/预滤注册表 + 双跳表展开（部分证据，2026-11-10 第十一窗续三/零桥本地线 + 共享桥 1 job）

- 目标：`Game.dll` sha256 `e04d1716…7b09d0c3a`（探针内置断言复核）。
- 产物：`evidence/parsers/probe_e0068_dispatch_callees.py` → `evidence/summaries/e0068-dispatch-callees.txt`（439 行，sha256 `27700346…ba52c5d23`，双跑同哈希）；job `evidence/jobs/job-e68a-callee-xcheck.json` → raw `evidence/raw/out-20261110135145-e68a-callee-xcheck-cm0w.json`（sha256 `cfe8ec03…`）。
- 事实①（E-0061 未决 FUN_6f149710）：**hwnd 解析器=注册窗口数组线性扫**：`this+0x18`=窗口数、`this+0x1c`=对象数组，逐对象虚探 **vt+0x4c(hwnd)**，命中即返（未命中返 0）——窗口对象 vtable 的 hwnd 匹配虚方法槽位=+0x4c。
- 事实②（WM_CHAR 双处理器）：type-4 **FUN_6f14af70**：`this+0x34==0（禁用）→静默返 1`；否则 `FUN_6f152070(this+0x38 缓冲对象, 字符)`；type-0xa **FUN_6f14afa0**：先过 **FUN_6f149a20(this)** 使能门（0→静默返 1）+ `this+0x84==0` 门，缓冲对象在 **+0x88**；**FUN_6f152070=字符插入器**（edx=缓冲对象、ecx=字符码，E-0061 伪码互证返回 0→MessageBeep）。
- 事实③（ESC 处理器 FUN_6f14b7c0）：对 `this+0x24` 子对象虚调 **vt+0x8(obj, [obj+0xc], 0, 0)**，返回 0 时继续第二段（再取 +0x24 派发）——取消事件经子对象虚链上报（与 E-0002 CMainMenu CANCEL_EVENT 面相容，未直接互证）。
- 事实④（E-0061 三态查询收口）：**FUN_6f14d8b0=修饰键探针**：sel 0/1/2→VK_CONTROL(0x11)/VK_SHIFT(0x10)/VK_MENU(0x12)，`GetKeyState(vk)&0xf000` setne——TAB 焦点链（E-0061 见 ecx=0/2/idx+1 三调用形态）的 Ctrl/Alt/Shift 判定原语。
- 事实⑤（第二泵预滤 FUN_6f14db00，106 指令）：门 `[0x6fbda9c8]!=0`（0=直返）；遍历 `[0x6fb66fa4]` 计数与 `[0x6fbda9e4]` 指针——**运行时消息处理器注册表**（构造时机/写入方未取证）。
- 事实⑥（跳表 0x6f14e4a4 展开）：VK_RETURN 15 型仅**两去处**——`0x6f14e427（4 型：idx 0/4/10/14=类型 −0xfa/−0xf6/−0xf0/−0xec，吞掉直接返回）` vs `0x6f14e432（11 型：续走 TAB/焦点查询链 FUN_6f14b050）`。
- 事实⑦（跳表 0x6f0ea24c 展开）：BlizPlay wndproc msg≤0x100 共 28 路=**四专路 + DefWindowProc 兜底 23/28**：WM_CREATE→0x6f0ea0d9、WM_DESTROY→0x6f0ea118、WM_ACTIVATE/WM_ACTIVATEAPP→0x6f0ea063（[0x6fbc547c] 门控路）、WM_PAINT→0x6f0ea090（BeginPaint 族 lea+双 push+call 形状）、其余全默认。
- 互证：桥 job e68a 两址伪码（0x6f14d8b0 含 GetKeyState/0x11、0x6f149710 含 0x4c/数组扫锚点）；E-0061 分发器清单调用点逐一对合；IAT 槽名 Pe.imports 解析。
- 适用范围：静态结构与调用形状。不含：FUN_6f152070（字符插入器）/FUN_6f149a20（使能门）/FUN_6f14b050 函数体、vt+0x4c 实现族、[0x6fbda9c8]/[0x6fb66fa4]/[0x6fbda9e4] 注册表构造与写入方、this+0x24/0x34/0x38/0x84/0x88 字段所属类、运行时。
- 提交刀面：探针+摘要+job+raw 4 新增文件 + 认领块 + 本条登记；不触 `src/`、不触 `docs/matrix.md`、不触他窗在途（E-0067 NetGameStore 面等）。

### E-0071 词法器运行时起点表/位图零写入定案 + trie 关键字全集独立复核（部分证据，2026-11-10 第十一窗续三/零桥本地线）

（命名注记：本刀原拟 E-0068 并已建 e0068_lexer_inventory 文件面，登记时发现 E-0068（消息分发被调簇，7ab98fd）与 E-0069（关键字串全集枚举）已被两窗先后落库——本刀 trie 枚举面与 E-0069 同法重叠，且其已定名 0x120=Backdrop；本刀**重定域为主面=运行时零写入定案**、trie 部分降为独立复核互证+增补，文件面改号 e0071_lexer_runtime，取 E-0071（E-0070 family_overrides 面在途在案）。）

- 任务/范围：E-0057 未决①②字节级闭合（起点表/位图零写入方）、E-0050 未决⑦ 部分收口；与 E-0069 的 trie 枚举独立互证 + 增补 6 个字典外双字符算符。
- 目标二进制及哈希复核：`Game.dll` sha256 `e04d1716…7b09d0c3a`（探针断言）。**零桥**：`.text` 绝对引用穷尽扫描 + CRT 初始化桩族字节解码 + 构造器偏移面核验 + trie BFS（全 DFA 语义含 default 链）。
- 产物：`evidence/parsers/probe_e0071_lexer_runtime.py` → `evidence/summaries/e0071-lexer-runtime.txt`（276 行，sha256 `cf56daf7…ba89c699`，断言 253/253，连续两次运行同哈希）。
- 事实①（**起点表/位图零写入定案**，主面）：`.data` 文件后备止于 RVA 0xbb8000 → 0xbb8c04/0xbb8c08 在加载器零填充区；全 `.text` 绝对引用扫描两址各恰 1 处=词法器读点（0x6f06d74d 起点表 / 0x6f06d8af 位图，E-0062 事实④定位的读侧），**无任何写入方**；CRT 桩夹缝分析：0x6f002880 桩（`movss xmm0,[0x6f950d8c]; divss xmm0,[0x6fb59908]; movss [0x6fbb8c00],xmm0`）仅写 [0x6fbb8c00] 4B float；0x6f0028a0 桩构造 0x6fbb8c14 起对象（构造器 0x6f04d0a0：min(4,arg1)/min(1,arg2) 双参夹紧，写偏移全 [ecx]+0..0x10 非负、无回写）——**0xbb8c04..0xbb8c13 十六字节夹缝零写入 → 起点表两槽恒 0（词法器起始态恒根态 0，E-0057 的 66 档行为反证升级为字节定案）、接受位图恒零（与 E-0057 max(A)=0x10b<0x200 死代码结论双重互证：走查先被跳过、即便执行位图也无标记位）**。
- 事实②（CRT 桩族清点，同 E-0062 的 0x6f0027e0 形态，E-0050 未决⑦ 部分收口）：0x6fbb81b0(0x20,0x400)、0x6fbb8ad0(0x1c,0x100)、0x6fbb8be8(0x20,0x100)、0x6fbb8c14(0x10,0xdac)、0x6fbb9050、0x6fbb9078 等运行时对象的构造桩在 0x6f002860-0x6f0028f0 带；逐体构造器语义未展开（未决）。
- 事实③（trie 全集独立复核，与 E-0069 互证）：231 token×1 串（211 词法关键字 + 20 双字符算符）；可达态 1778=全部非失败态；字典 154 名全部同 token 命中；**增补：字典外算符 6 名 `==`/`!=`/`++`/`-=`/`&=`/`%=`（字典仅载 20 算符之 14）**——字典外合计 77=71 词法空档（E-0057 语料实测 41 为可见子集）+6 算符空档；单字符算符 24 个；0x120=Backdrop 独立同判（E-0069 已定名，互证）。
- 互证：表非零计数==E-0050；A max==E-0057；语句 token==E-0057 事实③；0x6fbb8a7c 构造链==E-0062；trie 双射与字典三角==E-0069 事实①②。
- 适用范围：起点表/位图零写入结论、CRT 桩夹缝布局、trie 复核数字。**不含**：运行时区其余对象构造器逐体、空档关键字消费面、float 桩语义。
- 实现：纯取证刀，`src/` 零改动，未跑 test/build（无产品变更不涉工程验证）；探针断言 253/253+双跑同哈希为验证结果。
- 未决：① 0x6fbb8ad0/0x6fbb8be8/0x6fbb8c14/0x6fbb9050/0x6fbb9078 族构造器逐体（E-0050 未决⑦ 余量，沿本刀同法可闭）；② 空档关键字语料零出现者消费面；③ 0x6fbb8c00 float 桩常量（0x6f950d8c/0x6fb59908）与消费方。
- 提交刀面：探针 + 摘要 + 本条登记，共 2 新增文件 + 本文；不触 `src/`、不触 `docs/matrix.md`、不触他窗在途（e0064 收尾/e0067 后续/e0070 family_overrides/blp 面）。

**认领（2026-11-10 22:12，第十一窗续四/零桥本地线 + 共享桥 1 job）：E-0072 输入链收尾——FUN_6f152070 字符插入器体 + FUN_6f14d190 TAB 焦点链全解 + 双门函数**——① FUN_6f152070（E-0068 定性「字符插入器」的函数体：edx=缓冲对象/ecx=字符码，缓冲对象的插入语义/满判/光标行为）；② FUN_6f14d190（134 指令 TAB 焦点链全解：E-0068 修饰键探针三调用的消费逻辑+焦点遍历序）；③ FUN_6f14b050（10 指令焦点查询门）；④ FUN_6f149a20（type-0xa 使能门）。刀面：`evidence/parsers/probe_e0072_input_tail.py` + `evidence/summaries/e0072-input-tail.txt` + 共享桥 1 轻量交叉 job + 本条登记；纯取证不触 `src/`，不触他窗在途（E-0069/0070/0071 FDF 词法线、framedef/lib.rs）。验收：每体定界至 ret+CC 或显式失败；虚调用形状标注槽位不猜归属；摘要确定性双跑同哈希。

### E-0072 输入链收尾：字符类别验证器（勘误 E-0068）+ TAB 焦点遍历 + 双门（部分证据，2026-11-10 第十一窗续四/零桥本地线 + 共享桥 1 job）

- 目标：`Game.dll` sha256 `e04d1716…7b09d0c3a`（探针内置断言复核）。
- 产物：`evidence/parsers/probe_e0072_input_tail.py` → `evidence/summaries/e0072-input-tail.txt`（215 行，sha256 `445fb1eb…b2b628a`，双跑同哈希）；job `evidence/jobs/job-e72a-input-xcheck.json` → raw `evidence/raw/out-20261110135659-e72a-input-xcheck-qy9c.json`。
- **勘误 E-0068**：FUN_6f152070 **不是字符插入器、this+0x38/+0x88 不是缓冲对象**——实测体（41 指令）：**字符类别验证器** `validator(允许类掩码 dl, 字符 ch)`：ch<0x20 直返 1（控制字符静默放行）；掩码位 bit1=字母(a-z/A-Z)、bit2=数字(0-9)、bit4=+(0x2b)/-(0x2d)、bit8=.(0x2e)、bit0x10=空格、bit0x20=_(0x5f)、bit0x40=≥0x7f——命中允许类返 1（放行），否则返 0（E-0061 分发器对 0 触发 MessageBeep）；**type-4 的 +0x38 与 type-0xa 的 +0x88=允许类掩码字段**。真正的字符写入面在本刀仍未见（疑在验证通过后的虚调用/E-0061 未尽路径，留未决）。
- 事实②（TAB 焦点链 FUN_6f14d190 全解，134 指令）：门 `[this+0x60]!=0`；FUN_6f149750 取当前对象（+0x30=tab 序缓存，未取到置 -1）；随后**遍历窗口注册表 this+0x18 计数**（与 E-0068 hwnd 解析器同源表）逐对象比较取序——焦点遍历序=注册表线性序。
- 事实③（FUN_6f14b050 焦点查询门）：`return (this+0x4) == FUN_6f14d670(2)`——「当前活跃对象」判定（d670=当前态取值器，sel=2）。
- 事实④（FUN_6f149a20 type-0xa 使能门）：`SendMessageA(this+0x14 hwnd, 0x110f, 0, 0)`——**自定义消息 0x110f**（>WM_USER 0x400，应用自定义；hwnd 字段=+0x14），LRESULT 即使能态。
- 互证：桥 job e72a 两址伪码——验证器含 0x61/0x41/0x30/0x2e/0x5f 类别边界锚点全中；E-0061 分发器 MessageBeep 路径与验证器返 0 语义对合。
- 适用范围：静态结构。不含：字符实际写入面、FUN_6f14d670/FUN_6f149750 体、0x110f 消息的接收方 wndproc 路由、掩码字段写侧（FDF 属性对接疑，未证）、运行时。
- 提交刀面：探针+摘要+job+raw 4 新增文件 + 认领块 + 本条登记；不触 `src/`、不触 `docs/matrix.md`、不触他窗在途（e0071 词法运行时暂存件已 restore --staged 归还工作树）。

### E-0070 非 57 槽族覆写语义 + 槽55 公共助手族——FDF→运行时帧树机制闭环（部分证据，2026-11-10 第十三窗续二/零桥本地线 + 共享桥批量）

- 任务/范围：E-0064 未决④⑥收口——QuickReplay 对/MinimapImage（59 槽）+ TeamColorMenu（95 槽）覆写与扩展位语义；槽55 公共助手族（子帧创建原语/名字哈希登记/按钮接线族/装配族/事件注册对）。
- 目标：`Game.dll` sha256 `e04d1716…7b09d0c3a`（探针双断言 + 95 份伪码 subject 逐份钉哈希；桥 driver 4256 目标未切）。
- 解析：`probe_e0070_family_overrides.py` v1（零桥：四表前 57 位对 20 屏族基线逐位比，MSVC 派生槽尾增假设显式登记；双跑同 sha256 `496dee62…dc86cc7`）→ `e0070-family-overrides.txt`；`job-e70a-family.json`→raw `out-20261110135411-e70a-family-elv6.json`（`8d835638…e5f716c4`，78 体）+`job-e70b-helpers.json`→`out-20261110135412-e70b-helpers-7x1o.json`（`fbbd5c24…3b94a4cb`，17 体）**95/95 全得**（E-0059/64 已登排重）→ `e0070-override-semantics.txt`。
- 事实①（**槽55 助手族=机制闭环**）：FUN_6f09ef40=`FUN_6f09f000(0,&local)`→取结果+0x18——**FDF 子帧顺序消费迭代器**；FUN_6f09c700=名字哈希桶表（DAT_6fbb9dc0/9dc8）查/建后 `node[6]=this`——**FDF 节点→屏幕持有者登记**；逐屏按钮族 FUN_6f2922d0+6f2c3590..3940 同形三步「创建→FUN_6f7c0920 音频挂接→FUN_6f0bf020(事件号) 接线」（调用侧帧名字符串可见体内不消费，两假设登记）；**事件注册对 FUN_6f29aa70/9a980=经 E-0059 槽2 注册事件号 6/8**；FUN_6f0bd750=锚点对装配（FUN_6f0ca670 CFramePointRelative×2→this+8/+0x28，E-0061 残窗互证）/6f0bd8a0=槽位化装配/6f0bd960=单字段。
- 事实②（QuickReplay 对 59 槽）：覆写仅 4 共享位（槽1 薄析构、槽3=FUN_6f0ac020 事件号 **0x40120064/65** 二分支——与 Title 魔法常对 0x40060064/0x400500c8 同 0x40XX00YY 编码观象、槽27 含 0x2ee=E-0055 CDialog 选槽字、槽55 各自七子帧连建）；扩展 57/58=空体对。
- 事实③（MinimapImage 59 槽=CSpriteFrame 层）：覆写 10 位全 0x6f0a3 带——**this+0x174 计数/this+0x178 HSPRITEBASE 数组**（析构串锚 s__PAUHSPRITEBASE___ 定名）遍历族（重绘/释放/裁剪/批量显隐）；槽10=小地图坐标→世界换算（FUN_6f0a19d0+6f0cb000）；槽11 渲染前 alpha 钳制 [0,this+0x1a8]；槽55=return 1 无 FDF；扩展 58=minimap 绘制回调面（PTR_FUN_6fb662ec）。
- 事实④（TeamColorMenu 95 槽=CListBoxWar3 全接口）：CListBoxWar3Node 池链（+0x1e8/+4）/CListBoxDataWar3（0x48B+Ordinal_501 串拷贝）——**新 PDB 锚 ×2（CListBoxWar3.cpp:0x11c/CPlayerSlot.cpp:0x397）**；接口分组定性：选择面（82 惰性行号/83 SelectRow/93 DeleteRow/92 SetItemText）、命中面（84 点判行/69·70 按 id 反查）、布局面（71·72 行宽高差分+行距 float 族 0x3c03126f/0x3c54fdf4）、数据面（85-90 插入/SetData/HSPRITEBASE 安装）、事件面（3 键盘门/14·15 按下释放/19 滚轮±行距/34·35 步进 0x40090066/38=0x4009006a/66=0x10·0x40·0x20 三态键盘导航）；槽63=**"Hilighted" 高亮贴图名表（DAT_6f95cbc4）遍历锚**；槽65=CControl.cpp:0x31d 0x2a4B 节点+0x2616 资源号。
- 互证：E-0059 槽2/10/11/52/53 语义消费侧再证、E-0061 残窗 CFramePointRelative/FUN_6f0bcca0、E-0055 0x2ee 选槽字与 CListBoxWar3 构造链、E-0029 音频挂接、E-0064 槽55 消费面全对上（FUN_6f09ef40 在 PlayerSlot 槽55 十连调、QuickReplay 七连调）。
- 适用范围：静态语义面。不含：FUN_6f09f000 步进器体、事件号 6/8 与 0x40XX00YY 逐字段语义（E-0068 接力）、FUN_6f7c0920/6f0bf020 体、CListBoxWar3 剩余位、sprite 带 FUN_6f18xxxx 族。
- 未决（7 项详摘要末节）。提交刀面：探针 1 + 摘要×2 + job×2 + raw×2 + 本条登记；不触 `src/`、不触 matrix.md（E-0064 已更新行足够承载）、不触他窗在途（e0068/e0069 面）。

### E-0074 CControl 通知槽 60/61 定案：尾跳虚表分派 + 焦点位联动（部分证据，2026-11-10 第十二窗续六/零桥本地+轻桥）

（命名注记：投递时以 e71 起名并于 22:12 挂认领段；登记时发现认领段被邻窗尾部重写吞没、E-0071 已被其词法刀完整条目占用、E-0072/E-0073 亦被两窗认领——顺延取 E-0074。job/摘要随号改名，raw 按 spool 互查纪律保留 e71 前缀。）

- 目标：`Game.dll` sha256 `e04d1716…7b09d0c3a`。收口 E-0061 未决①。零桥（两设置器全体反汇编 + 四虚表槽 60/61 直读，E-0058/E-0067 配方）+ 轻桥 1 job（raw `out-20261110135508-e71a-slots6061-ux30.json`，sha256 `b0e0607c…`，6/6 伪码）。摘要 `e0074-notify-slots.txt`（自足版）。
- **「跳表」谜底**：Ghidra 在 0x6f0be2f4/0x6f0be324 误标 jumptable——实为 `jmp [eax+0xf0/0xf4]`（eax=[ecx]=vtable）= **尾跳虚表槽 60/61，实参=变化位掩码 new^old**（「寄存器/间接流须汇编面复核」教训同族第三案，继 E-0058/E-0063）。
- **目标集（四虚表）**：CControl 主 0x6f95cbf4 {60:FUN_6f0befd0, 61:FUN_6f0bf010}；CControl 次 0x6f95cd08 {60:0x6f0c0190, 61:越界读（次表短于 61 槽，非代码，表尾现象记档）}；CListBoxWar3 主 0x6f976390 {60:**0x6f298bb0 覆写**, 61:共享基实现}；次 0x6f976510 {60:0x6f0befa0, 61:0x6f09bb50}。
- **通知链模型**：槽60 基实现（FUN_6f0befd0(delta)）：`delta&1 且全局焦点槽 DAT_6fbb9d98==this → FUN_6f0be360(1) 失败则 FUN_6f09cca0(0,0,0) 失焦移交` → FUN_6f0be4f0 → 链式 **vtable[66](+0x108)**；CListBoxWar3 覆写先走基实现，再对 **this+0x224 计数/+0x228 数组**逐子项 `vtable[67](+0x10c)` 联动（列表框条目焦点联动）；槽61 基实现纯转发槽66。**域A bit0=焦点位三线钉死**（delta 掩码消费/全局焦点比较/子项联动遍历）。
- 互证：DAT_6fbb9d98/FUN_6f09cca0 = E-0061 键盘焦点移交链的**位驱动触发源头**；双槽布局循 E-0004b/E-0055；次表短于主表循 E-0031；CListBoxWar3 只覆写槽 60=覆写面最小化。
- 未决：① 槽 66/67 基实现与语义名（重绘/脏标嫌疑）；② 域A bit1..31 逐位语义；③ 域B 位域差异；④ 次表薄件 FUN_6f0bf2f0/6f0c0090 内部；⑤ +0x88 与子项数组构造侧。
- 提交刀面：1 job + 1 raw + 1 摘要 + 本条登记；不触 `src/`、不触 matrix.md、不触他窗在途。

**认领（2026-11-10 22:03，第十窗续三/零桥写码线；22:16 让号重登：原拟 E-0069，提交窗 a4b37cf（关键字串全集枚举+带名属性全表）已占用该号，E-0070/E-0071/E-0072 亦被他窗认领在案，顺延取 E-0073，刀面内容不变并吸收其 事实③④ 为互证锚）：E-0073 FDF 属性派发静态注册表产品化——170 条表 × 每型行布局 × 活档互证 + E-0016/E-0019/E-0030 终哨界址勘误消费**——消费已登记证据落 Rust 静态表：E-0066（属性环 FUN_6f0785b0 每型哈希+全局兜底、建表器 FUN_6f07ac70 惰性初始化、静态表 0x6f956ff0×170 条×0x14B 全量 {bit,token,fnA,valB,valC}、每型行 0x430B 布局、`test mask,1<<(bit&31)` 过滤语义）、E-0069（带名映射 170/170 得名、0x189=ID、bit↔型注册序同一性——缺 3=BUTTON/26=SIMPLETOP 两守卫尾派发槽）、E-0062（Frame 语句处理器=属性环宿主）、E-0016/E-0019/E-0030 勘误（0x6f956ff0=属性注册表首条 {0,0x189,默认工厂} 非类型注册表终哨；类型注册表实止 0x6f956fe8）。刀面：`crates/war3/src/framedef.rs`（追加属性派发面：`ATTR_TABLE_VA`/`ATTR_ENTRIES[170]`/每型行布局常量/`attr_entries_for_mask` 掩码过滤查询）+ `crates/war3/tests/framedef_e0073.rs`（新）+ `docs/matrix.md` 帧类型注册表行终哨勘误 + 本条登记；lib.rs 文档行一词更新。不触 `src/fdf`、`src/frametype.rs`、`src/blp`、`src/glue`，不投共享桥（零桥），不触他窗在途（E-0070 family_overrides、E-0071 lexer_runtime、E-0072 输入链）。验收输入/预期：① ATTR_ENTRIES 与活档 0x6f956ff0 起 170×5 u32 逐值互证（bit@+0/token@+4/fnA@+8/valB@+0xc/valC@+0x10，步进 0x14，转录错位即红）；② 首条锚 {bit=0, token=0x189, fnA==framedef::DEFAULT_FACTORY_VA}——默认工厂兼任 0x189(ID) 属性处理器（E-0066/E-0069 勘误消费）；③ 域断言全活档复核：fnA 170/170 落 .text 非零、bit≤31×164 与 bit==32×6、valB∈{0,1}（=1 计数 19）、valC 恒 0、token∈[0x101,0x1e9]、(bit,token) 对 170 全唯一、去重 token=154（与 E-0069 事实②「枚举∩字典 154/154」合）、**bit 域={0..=32}\{3,26} 且 FACTORIES[3]=BUTTON/FACTORIES[26]=SIMPLETOP**（E-0069 事实④ 跨表互证）；④ fnA 直方图：E-0066 摘要 top20 逐对相等 + 完整 ≥2 普查 35 名单（摘要漏列 15 个×2 活档复核登记）、去重 106；⑤ 每型行布局常量自洽（0x430 算术、cap 0x40、链步 0xc、node +0/+0x18）；⑥ `attr_entries_for_mask` 镜像建表器别名语义（位 0 命中含 bit==32 六条、缺位 3/26 恒空）；⑦ 未决留开：全局兜底表 DAT_6fbb906c/9074 填充方、数组2/3 消费方与语义（valB 疑块内语句位沿 E-0069 未决②）、bit==32 别名注册语义（沿 E-0066 未决③）、FUN_6f078700/FUN_6f07b040 体、Frame 语句处理器栈副本（0x101 dword）消费方、170 处理器逐体语义与名映射产品化（E-0069 名单在案未入产品）。

### E-0073 FDF 属性派发静态注册表产品化：170 条表 × 每型行布局 × 活档互证（已验证，2026-11-10 第十窗续三/零桥写码线；原拟 E-0069，a4b37cf 已占用，让号顺延）

- 目标：消费 E-0066（属性环/建表器/静态表全量/行布局）、E-0069（带名映射+bit↔槽位同一性）、E-0062（属性环宿主）、E-0016/E-0019/E-0030 勘误链，落 Rust 静态常量表 + 活档互证；`Game.dll` sha256 `e04d1716…7b09d0c3a`（测试内置断言）。
- 产物：`crates/war3/src/framedef.rs` 追加属性派发面（`ATTR_TABLE_VA=0x6f956ff0`、`ATTR_ENTRIES[170]` 全量五字段、条目/每型行/哈希链三组布局常量、`attr_entries_for_mask` 掩码过滤查询）+ `crates/war3/tests/framedef_e0073.rs`（6 档）+ `crates/war3/src/lib.rs` 文档行（三层→四面）+ `docs/matrix.md` 帧类型注册表行（终哨勘误+属性面）+ 本条登记。
- **①活档互证**：ATTR_ENTRIES 与 `0x6f956ff0` 起 170×5 u32 逐值全等（bit@+0/token@+4/fnA@+8/valB@+0xc/valC@+0x10，步进 0x14）——转录错位即红。
- **②首条锚**：`{bit=0, token=0x189(ID), fnA=framedef::DEFAULT_FACTORY_VA}`——E-0016「终哨」名的真身与默认工厂兼任处理器（E-0066/E-0069 勘误消费；跨模块常量锚）。
- **③域断言（活档复核）**：fnA 170/170 落 .text 非零；bit≤31×164、bit==32×6；valB∈{0,1}（=1 计 **19**）；valC 恒 0；token∈[0x101,0x1e9]（min 0x117/max 0x1e9）；(bit,token) 对 170 全唯一；**去重 token=154**（E-0066 未决④曾记 164 与其自表不符——档内直读勘误，且与 E-0069 事实②「枚举∩字典 154/154」独立相合）；**bit 域={0..=32}\{3,26} 且 FACTORIES[3]=BUTTON/FACTORIES[26]=SIMPLETOP**（E-0069 事实④跨表互证入库：两守卫尾派发槽无自有属性）。
- **④fnA 直方图**：E-0066 摘要 top20 逐对相等（0x6f0837d0×7 主频…）；摘要名单未称完备——完整「频次≥2」普查 **35 个**（摘要漏列 15 个×2：0x6f073b30/0x6f074540/0x6f074c20/0x6f074c80/0x6f080b50/0x6f081c90/0x6f081e90/0x6f0847f0/0x6f084f50/0x6f0851e0/0x6f085a30/0x6f085e80/0x6f0880f0/0x6f08cca0/0x6f08cd30），去重总数 **106**——本刀活档复核登记。
- **⑤行布局常量自洽**：四数组 64 槽步进 0x100（+0x8/+0x108/+0x208/+0x308）、哈希头 0x408+0x1c、桶@0x424、掩码@0x42c、总 0x430；cap 0x40；链步 0xc；node token@+0/处理器@+0x18；条目 0x14=0x10+4。
- **⑥过滤查询**：`attr_entries_for_mask` 镜像建表器 `1<<(bit&31)` 别名语义——位 0 命中 9 条（bit==0 三条+bit==32 六条别名）、位 1=22、位 27=14、缺位 3/26 恒空、全掩码=170、注册序保持；位 16 恰 5 条含 {0x197(ID 族锚), 0x6f089870, valB=1}。
- 验证：`cargo test -p war3 --test framedef_e0073` 6/6；全套 `./war3rs.ps1` **135 通过 0 失败**（前基线 129 + 本刀 6）。
- 未决留开：全局兜底表 DAT_6fbb906c/9074 填充方、数组2/3 消费方与语义（valB 疑块内语句位沿 E-0069 未决②）、bit==32 别名注册语义（沿 E-0066 未决③）、FUN_6f078700 前置检查与 FUN_6f07b040 GetOrAdd 体、Frame 语句处理器栈副本（0x101 dword）消费方、170 处理器逐体语义与名映射产品化（E-0069 名单在案未入产品）。
- 提交刀面：framedef.rs + framedef_e0073.rs + lib.rs 一行 + matrix.md 一行 + 认领块/本条登记；零桥不投；不触他窗在途（E-0070 family_overrides、E-0071 lexer_runtime、E-0072 输入链）。

### E-0076 CSaveGame 虚表全槽与读写会话对——写侧入口定位（部分证据，2026-11-10 第十二窗续七/零桥本地+轻桥）

- 目标：`Game.dll` sha256 `e04d1716…7b09d0c3a`。收口 E-0067 未决③（写侧入口定位）。零桥（构造头 vtable 扫描=**主虚表 0x6f965c60** + 30 槽直读；另三处 0x6f952f7c=RCString::vftable 与 E-0061 三成员互证）+ 轻桥 1 job（raw `out-20261110140115-e76a-savegame-slots-vbak.json`，`19feae82…`，特有槽 18 址 **18/18** 伪码）。摘要 `e0076-savegame-slots.txt`（自足版）。
- **虚表结构**：槽 0-3 与 **CDataStoreChunked 主表槽 0-3 逐址相同**（E-0067 四层继承链零覆写实证）；槽 16/20/25 = 0x6fa75xxx **非代码条目**（等距 0x48，疑 COL/二级表穿插，记档未证）；余 23 槽 CSaveGame 特有。
- **读写会话对（写侧入口定案）**：槽11 FUN_6f2f1db0 / 槽12 FUN_6f2f33c0 = **读/写两会话开启对**——lazy `memset(会话头,0,0x38)` + 回调对 {FUN_6f2f3590, LAB_6f2f35b0} + **`FUN_6f886ec0("1.1.4",0x38)` 版本头**；槽13 = thunk→FUN_6f2f2a80（执行）；槽14 = 三对字段回拷（+0x21c/220/218←+0x210/214/20c，写会话回退嫌疑）。**ChunkHeader 细节下沉 0x6f886xxx 会话层（未证）**。
- 槽15 FUN_6f22fb40（4962B）= **联机 GameSetup 槽位/哈希注册族**（`s___AUGameHashTable{Real,Integer}Reg___`、`s___AUSLOT_GAMESETUP_WAR3_000{1,2,3}_Net___`、`Ordinal_578("Played %s
")`）——CSaveGame 虚表承载联机对局设置序列化，与 E-0067「网络共用」一致。
- 未决：① 0x6f886xxx 会话层五件（ChunkHeader/磁盘格式最终落点）；② 槽 16/20/25 条目语义；③ 槽 4/5、17-29 逐件语义名；④ 回调对语义；⑤ 槽 14 字段对业务含义。
- 提交刀面：1 job + 1 raw + 1 摘要 + 本条登记；不触 `src/`、不触 matrix.md、不触他窗在途。

### E-0075 运行时构造区对象普查：CRT 桩全景 + 构造族 + RTTI 定名 + E-0050 六 RVA 归类（部分证据，2026-11-10 第十一窗续四/零桥本地线）

（命名注记：E-0071 未决①③延续刀；登记时号位至 E-0074，本条取 E-0075，无撞号。）

- 任务/范围：E-0050 未决⑦ 收口（六 RVA 归类）；E-0071 未决③闭合（float 桩）；运行时对象 CRT 桩全景。
- 目标二进制及哈希复核：`Game.dll` sha256 `e04d1716…7b09d0c3a`（探针断言）。**零桥**：B9 锚定桩扫描 + 桩体字节解析 + RTTI 正向链（E-0052 方法）+ 全 `.text` 绝对引用扫描。
- 产物：`evidence/parsers/probe_e0075_runtime_objects.py` → `evidence/summaries/e0075-runtime-objects.txt`（76 行，sha256 `6ac76aeb…e96d696`，断言 12/12，双跑同哈希）。
- 事实①（**CRT 桩全景 18 桩**，带 0x6f002700..0x6f002b00）：形状 `push 实参…; mov ecx,对象; call 构造器; push 析构handler; call 0x6f77121f(atexit)`；全表见摘要（对象/实参/构造器/RTTI 四列）。
- 事实②（**RTTI 定名**，桩内 vtable 存储直读链）：**0x6fbb89bc=`TSHashTable_P<FRAMETYPENAME,HASHKEY_STR_P>`**（帧型名哈希，E-0019 DAT_6fbb9094 同族；桩同时清零 +0x28/+0x2c/+0x30 三成员）、**0x6fbb9050=`TAllocatorHashTable<FRAMETOKENHANDLERDESC,HASHKEY_NONE,0x1AA>`**（token 处理器哈希——E-0062 6 槽派发、E-0066/E-0069 170 条属性注册的宿主对象族）、**0x6fbb9cd4/0x6fbb9cac=`TAllocatorHashTable<STRINGHASHNODE,HASHKEY_STR,0x1AA>`**（双串池哈希，E-0011 串 intern 同族）。0x1AA=426=桶数模板参。
- 事实③（构造器分族）：FUN_6f04d0a0 桶夹紧族（E-0071 已解体）×8 桩（0x6fbb8ad0/81b0/8c14/8be8 族）；FUN_6f061xxx 哈希族 10 员（E-0062 的 FUN_6f061c30=0x6fbb8a7c 同族）；特殊 FUN_6f077a90（0x6fbb9050+9078 双对象桩）、FUN_6f08f770（0x6fbb9d4c）。
- 事实④（**0x6fbb8be8 四桩同形重复构造**）：0x6f0028e0/0x2990/0x2a10/0x2af0 四桩字节同形（push 0x100,0x20；ecx=0x6fbb8be8；call 0x6f04d0a0）——疑模板/内联静态跨 TU 初始化重复（链接器并地址保留各 TU 桩），语义未证。
- 事实⑤（E-0050 六 RVA 归类收口）：8a7c=对象基（E-0062 构造/插入链）；8a98/8aa0=对象成员（+0x1c/+0x24 读侧分发器）；8c04/8c08=零填夹缝（E-0071）；9094=零填全局（帧型哈希表头，节点由 FUN_6f07f6a0 注册链写——E-0019）。**六址全在 `.data` 文件后备（止 RVA 0xbb8000）后的零填充区，运行时区初值恒零**，状态仅经桩构造器与注册链写入。
- 事实⑥（E-0071 未决③闭合）：float 桩 `[0x6fbb8c00] = 1.0f / 6.2831855f(2π) = 1/(2π)`；全 `.text` 绝对引用恰 1 处=写点自身 → **绝对寻址无读方**（值=弧度换算常量；计算寻址读方未扫，存疑登记）。
- 互证：0x6f0027e0/8a7c 构造链==E-0062；FUN_6f04d0a0 体==E-0071；STRINGHASHNODE/FRAMETYPENAME/FRAMETOKENHANDLERDESC 类型名==E-0002 RTTI 普查与 E-0011/E-0014 语义链。
- 适用范围：桩/构造器/RTTI 静态结构、六 RVA 归类、float 死值。**不含**：哈希族逐体成员布局、8a98/8aa0 插入器、其余对象消费面、运行时行为。
- 实现：纯取证刀，`src/` 零改动，未跑 test/build（无产品变更不涉工程验证）；断言 12/12+双跑同哈希。
- 未决：① FUN_6f061xxx 族逐体成员布局与 8a98/8aa0 插入器（E-0014 残余）；② 0x6fbb8994/8a1c/8a44/89f4/8aa4/9cfc/9d24/9d4c 等其余对象消费面（多属 glue/网络域）；③ FUN_6f077a90/6f08f770 体；④ 8be8 四桩重复构造语义。
- 提交刀面：探针 + 摘要 + 本条登记，共 2 新增文件 + 本文；不触 `src/`、不触 `docs/matrix.md`、不触他窗在途。

**认领（2026-11-10 22:30，第十三窗写码线/零桥；22:33 让号重登：原拟 E-0071，登记时 E-0071 已被词法器线注册成条目、E-0072/E-0073（FDF 属性表产品化，framedef 窗续）/E-0074 均在案，顺延取 E-0075）：E-0075 fdf::apply——INHERITS 施加 AST 级产品化（E-0041 未决①收口）**——消费已登记证据：E-0053（33 施加体：守卫=模板非空且≠目标、层级 base-first 施加序、WC 子克隆链 T+0x34 门控+按名查 def+工厂派发建新帧）、E-0024（WC 仅 Frame 宿主 388/1278、同类零跨类、链深 1×40+2×1）、E-0027（施加入口 FUN_6f07aae0 在宿主块属性**之前**施加→同名属性宿主胜；按名查模板 FUN_6f06aef0 全局注册表+父链兜底→嵌套 INHERITS 查顶层）、E-0023（AST）、E-0041（registry 结构层）。实现：`crates/war3/src/fdf/apply.rs`（新模块：Applier/Resolved/合并规则——模板链自根折叠、Property 同名就地覆盖/异名追加、子元素 WC 克隆追加、嵌套元素/帧 INHERITS 递归解析）+ `crates/war3/tests/fdf_apply_e0053.rs`（合成语义单测 + 66 档语料锚：305 名全可解析、1278/388 引用计数复现、确定性双跑）+ `lib.rs` 无需改（fdf mod 内声明）+ 本条登记。不触 `src/framedef.rs`（在途）、`src/fdf/registry.rs`、`src/frametype.rs`、他窗任何文件；零桥不投 REA。验收：`cargo check -p war3` + 本文件测试 + `./war3rs.ps1 test` 实际输出（他窗在途致红时冻结 worktree 取数并记档）。

### E-0074 CControl 通知槽 60/61 定案：尾跳虚表分派 + 焦点位联动（部分证据，2026-11-10 第十二窗续六/零桥本地+轻桥）

（命名注记：投递时以 e71 起名并于 22:12 挂认领段；登记时发现认领段被邻窗尾部重写吞没、E-0071 已被其词法刀完整条目占用、E-0072/E-0073 亦被两窗认领——顺延取 E-0074。job/摘要随号改名，raw 按 spool 互查纪律保留 e71 前缀。）

- 目标：`Game.dll` sha256 `e04d1716…7b09d0c3a`。收口 E-0061 未决①。零桥（两设置器全体反汇编 + 四虚表槽 60/61 直读，E-0058/E-0067 配方）+ 轻桥 1 job（raw `out-20261110135508-e71a-slots6061-ux30.json`，sha256 `b0e0607c…`，6/6 伪码）。摘要 `e0074-notify-slots.txt`（自足版）。
- **「跳表」谜底**：Ghidra 在 0x6f0be2f4/0x6f0be324 误标 jumptable——实为 `jmp [eax+0xf0/0xf4]`（eax=[ecx]=vtable）= **尾跳虚表槽 60/61，实参=变化位掩码 new^old**（「寄存器/间接流须汇编面复核」教训同族第三案，继 E-0058/E-0063）。
- **目标集（四虚表）**：CControl 主 0x6f95cbf4 {60:FUN_6f0befd0, 61:FUN_6f0bf010}；CControl 次 0x6f95cd08 {60:0x6f0c0190, 61:越界读（次表短于 61 槽，非代码，表尾现象记档）}；CListBoxWar3 主 0x6f976390 {60:**0x6f298bb0 覆写**, 61:共享基实现}；次 0x6f976510 {60:0x6f0befa0, 61:0x6f09bb50}。
- **通知链模型**：槽60 基实现（FUN_6f0befd0(delta)）：`delta&1 且全局焦点槽 DAT_6fbb9d98==this → FUN_6f0be360(1) 失败则 FUN_6f09cca0(0,0,0) 失焦移交` → FUN_6f0be4f0 → 链式 **vtable[66](+0x108)**；CListBoxWar3 覆写先走基实现，再对 **this+0x224 计数/+0x228 数组**逐子项 `vtable[67](+0x10c)` 联动（列表框条目焦点联动）；槽61 基实现纯转发槽66。**域A bit0=焦点位三线钉死**（delta 掩码消费/全局焦点比较/子项联动遍历）。
- 互证：DAT_6fbb9d98/FUN_6f09cca0 = E-0061 键盘焦点移交链的**位驱动触发源头**；双槽布局循 E-0004b/E-0055；次表短于主表循 E-0031；CListBoxWar3 只覆写槽 60=覆写面最小化。
- 未决：① 槽 66/67 基实现与语义名（重绘/脏标嫌疑）；② 域A bit1..31 逐位语义；③ 域B 位域差异；④ 次表薄件 FUN_6f0bf2f0/6f0c0090 内部；⑤ +0x88 与子项数组构造侧。
- 提交刀面：1 job + 1 raw + 1 摘要 + 本条登记；不触 `src/`、不触 matrix.md、不触他窗在途。

### E-0072 输入链收尾：字符类别验证器（勘误 E-0068）+ TAB 焦点遍历 + 双门（部分证据，2026-11-10 第十一窗续四/零桥本地线 + 共享桥 1 job）

- 目标：`Game.dll` sha256 `e04d1716…7b09d0c3a`（探针内置断言复核）。
- 产物：`evidence/parsers/probe_e0072_input_tail.py` → `evidence/summaries/e0072-input-tail.txt`（215 行，sha256 `445fb1eb…b2b628a`，双跑同哈希）；job `evidence/jobs/job-e72a-input-xcheck.json` → raw `evidence/raw/out-20261110135659-e72a-input-xcheck-qy9c.json`。
- **勘误 E-0068**：FUN_6f152070 **不是字符插入器、this+0x38/+0x88 不是缓冲对象**——实测体（41 指令）：**字符类别验证器** `validator(允许类掩码 dl, 字符 ch)`：ch<0x20 直返 1（控制字符静默放行）；掩码位 bit1=字母(a-z/A-Z)、bit2=数字(0-9)、bit4=+(0x2b)/-(0x2d)、bit8=.(0x2e)、bit0x10=空格、bit0x20=_(0x5f)、bit0x40=≥0x7f——命中允许类返 1（放行），否则返 0（E-0061 分发器对 0 触发 MessageBeep）；**type-4 的 +0x38 与 type-0xa 的 +0x88=允许类掩码字段**。真正的字符写入面在本刀仍未见（疑在验证通过后的虚调用/E-0061 未尽路径，留未决）。
- 事实②（TAB 焦点链 FUN_6f14d190 全解，134 指令）：门 `[this+0x60]!=0`；FUN_6f149750 取当前对象（+0x30=tab 序缓存，未取到置 -1）；随后**遍历窗口注册表 this+0x18 计数**（与 E-0068 hwnd 解析器同源表）逐对象比较取序——焦点遍历序=注册表线性序。
- 事实③（FUN_6f14b050 焦点查询门）：`return (this+0x4) == FUN_6f14d670(2)`——「当前活跃对象」判定（d670=当前态取值器，sel=2）。
- 事实④（FUN_6f149a20 type-0xa 使能门）：`SendMessageA(this+0x14 hwnd, 0x110f, 0, 0)`——**自定义消息 0x110f**（>WM_USER 0x400，应用自定义；hwnd 字段=+0x14），LRESULT 即使能态。
- 互证：桥 job e72a 两址伪码——验证器含 0x61/0x41/0x30/0x2e/0x5f 类别边界锚点全中；E-0061 分发器 MessageBeep 路径与验证器返 0 语义对合。
- 适用范围：静态结构。不含：字符实际写入面、FUN_6f14d670/FUN_6f149750 体、0x110f 消息的接收方 wndproc 路由、掩码字段写侧（FDF 属性对接疑，未证）、运行时。
- 提交刀面：探针+摘要+job+raw 4 新增文件 + 认领块 + 本条登记；不触 `src/`、不触 `docs/matrix.md`、不触他窗在途（e0071 词法运行时暂存件已 restore --staged 归还工作树）。

### E-0073 FDF 属性派发静态注册表产品化：170 条表 × 每型行布局 × 活档互证（已验证，2026-11-10 第十窗续三/零桥写码线；原拟 E-0069，a4b37cf 已占用，让号顺延）

- 目标：消费 E-0066（属性环/建表器/静态表全量/行布局）、E-0069（带名映射+bit↔槽位同一性）、E-0062（属性环宿主）、E-0016/E-0019/E-0030 勘误链，落 Rust 静态常量表 + 活档互证；`Game.dll` sha256 `e04d1716…7b09d0c3a`（测试内置断言）。
- 产物：`crates/war3/src/framedef.rs` 追加属性派发面（`ATTR_TABLE_VA=0x6f956ff0`、`ATTR_ENTRIES[170]` 全量五字段、条目/每型行/哈希链三组布局常量、`attr_entries_for_mask` 掩码过滤查询）+ `crates/war3/tests/framedef_e0073.rs`（6 档）+ `crates/war3/src/lib.rs` 文档行（三层→四面）+ `docs/matrix.md` 帧类型注册表行（终哨勘误+属性面）+ 本条登记。
- **①活档互证**：ATTR_ENTRIES 与 `0x6f956ff0` 起 170×5 u32 逐值全等（bit@+0/token@+4/fnA@+8/valB@+0xc/valC@+0x10，步进 0x14）——转录错位即红。
- **②首条锚**：`{bit=0, token=0x189(ID), fnA=framedef::DEFAULT_FACTORY_VA}`——E-0016「终哨」名的真身与默认工厂兼任处理器（E-0066/E-0069 勘误消费；跨模块常量锚）。
- **③域断言（活档复核）**：fnA 170/170 落 .text 非零；bit≤31×164、bit==32×6；valB∈{0,1}（=1 计 **19**）；valC 恒 0；token∈[0x101,0x1e9]（min 0x117/max 0x1e9）；(bit,token) 对 170 全唯一；**去重 token=154**（E-0066 未决④曾记 164 与其自表不符——档内直读勘误，且与 E-0069 事实②「枚举∩字典 154/154」独立相合）；**bit 域={0..=32}\{3,26} 且 FACTORIES[3]=BUTTON/FACTORIES[26]=SIMPLETOP**（E-0069 事实④跨表互证入库：两守卫尾派发槽无自有属性）。
- **④fnA 直方图**：E-0066 摘要 top20 逐对相等（0x6f0837d0×7 主频…）；摘要名单未称完备——完整「频次≥2」普查 **35 个**（摘要漏列 15 个×2：0x6f073b30/0x6f074540/0x6f074c20/0x6f074c80/0x6f080b50/0x6f081c90/0x6f081e90/0x6f0847f0/0x6f084f50/0x6f0851e0/0x6f085a30/0x6f085e80/0x6f0880f0/0x6f08cca0/0x6f08cd30），去重总数 **106**——本刀活档复核登记。
- **⑤行布局常量自洽**：四数组 64 槽步进 0x100（+0x8/+0x108/+0x208/+0x308）、哈希头 0x408+0x1c、桶@0x424、掩码@0x42c、总 0x430；cap 0x40；链步 0xc；node token@+0/处理器@+0x18；条目 0x14=0x10+4。
- **⑥过滤查询**：`attr_entries_for_mask` 镜像建表器 `1<<(bit&31)` 别名语义——位 0 命中 9 条（bit==0 三条+bit==32 六条别名）、位 1=22、位 27=14、缺位 3/26 恒空、全掩码=170、注册序保持；位 16 恰 5 条含 {0x197(ID 族锚), 0x6f089870, valB=1}。
- 验证：`cargo test -p war3 --test framedef_e0073` 6/6；全套 `./war3rs.ps1` **135 通过 0 失败**（前基线 129 + 本刀 6）。
- 未决留开：全局兜底表 DAT_6fbb906c/9074 填充方、数组2/3 消费方与语义（valB 疑块内语句位沿 E-0069 未决②）、bit==32 别名注册语义（沿 E-0066 未决③）、FUN_6f078700 前置检查与 FUN_6f07b040 GetOrAdd 体、Frame 语句处理器栈副本（0x101 dword）消费方、170 处理器逐体语义与名映射产品化（E-0069 名单在案未入产品）。
- 提交刀面：framedef.rs + framedef_e0073.rs + lib.rs 一行 + matrix.md 一行 + 认领块/本条登记；零桥不投；不触他窗在途（E-0070 family_overrides、E-0071 lexer_runtime、E-0072 输入链）。

### E-0076 CSaveGame 虚表全槽与读写会话对——写侧入口定位（部分证据，2026-11-10 第十二窗续七/零桥本地+轻桥）

- 目标：`Game.dll` sha256 `e04d1716…7b09d0c3a`。收口 E-0067 未决③（写侧入口定位）。零桥（构造头 vtable 扫描=**主虚表 0x6f965c60** + 30 槽直读；另三处 0x6f952f7c=RCString::vftable 与 E-0061 三成员互证）+ 轻桥 1 job（raw `out-20261110140115-e76a-savegame-slots-vbak.json`，`19feae82…`，特有槽 18 址 **18/18** 伪码）。摘要 `e0076-savegame-slots.txt`（自足版）。
- **虚表结构**：槽 0-3 与 **CDataStoreChunked 主表槽 0-3 逐址相同**（E-0067 四层继承链零覆写实证）；槽 16/20/25 = 0x6fa75xxx **非代码条目**（等距 0x48，疑 COL/二级表穿插，记档未证）；余 23 槽 CSaveGame 特有。
- **读写会话对（写侧入口定案）**：槽11 FUN_6f2f1db0 / 槽12 FUN_6f2f33c0 = **读/写两会话开启对**——lazy `memset(会话头,0,0x38)` + 回调对 {FUN_6f2f3590, LAB_6f2f35b0} + **`FUN_6f886ec0("1.1.4",0x38)` 版本头**；槽13 = thunk→FUN_6f2f2a80（执行）；槽14 = 三对字段回拷（+0x21c/220/218←+0x210/214/20c，写会话回退嫌疑）。**ChunkHeader 细节下沉 0x6f886xxx 会话层（未证）**。
- 槽15 FUN_6f22fb40（4962B）= **联机 GameSetup 槽位/哈希注册族**（`s___AUGameHashTable{Real,Integer}Reg___`、`s___AUSLOT_GAMESETUP_WAR3_000{1,2,3}_Net___`、`Ordinal_578("Played %s
")`）——CSaveGame 虚表承载联机对局设置序列化，与 E-0067「网络共用」一致。
- 未决：① 0x6f886xxx 会话层五件（ChunkHeader/磁盘格式最终落点）；② 槽 16/20/25 条目语义；③ 槽 4/5、17-29 逐件语义名；④ 回调对语义；⑤ 槽 14 字段对业务含义。
- 提交刀面：1 job + 1 raw + 1 摘要 + 本条登记；不触 `src/`、不触 matrix.md、不触他窗在途。

**认领（2026-11-10 22:38，第十四窗/共享桥线）：E-0077 字体装载链——E-0040 三轮静态锚的消费侧收口（渲染 ADR G3 卡点）**——① 投 E-0040 备好未投的 `job-e40-font-xrefs.json`（37 串址 xref：FRIZQT__.TTF/fonts\/Fonts/MasterFont/FontTexture/IGxuFontGlyph.cpp 等）；② 本地零桥补扫 war3skins 配置消费侧串与字体名表；③ xref 命中点归属函数批量反编译——目标闭合：字体搜索/装载序、硬编码 FRIZQT__ 串 vs war3skins.txt→dfst-m3u.ttf 的优先级与回退、IGxuFontGlyph 函数族入口。刀面：`probe_e0077_font_consumers.py` + `e0077-font-*.txt` + jobs/raw/summaries e77*/e40-xrefs + 本条登记 + matrix 字体相关行；不触 `src/`、不触他窗在途（framedef/apply/E-0074/E-0076 面）。验收：① xref 37/37 得结果或显式空；② 每装载链函数定界伪码或失败原因；③ 摘要双跑同哈希；④ FRIZQT__/dfst-m3u 张力按字节证据裁决或如实登记为未决。

**认领（2026-11-10 22:34，第十一窗转写码线/零桥）：E-0078 窗口创建契约层产品化——本窗取证线（E-0056/0061/0068/0072）+ E-0012/E-0018 消费落地**（编号避让 E-0069~0077 七窗竞速段）——注册类契约（"Warcraft III" RegisterClassExA：style 0x20/图标 WAR3_ICO 表/光标 "BlizzardCursor.cur" 失败回退 0x7f00；"BlizPlay" RegisterClassA）、创建双分支（窗口化 ex 0x40000/style 0x6cf0000/CW_USEDEFAULT×4 vs 全屏 ex 0x40100/style 0x87000000/尺寸取参数结构 +8/+0xc）、BlizPlay 窗（ex 8/"Blizzard Player"/style 0x82000000/尺寸 DAT_6fbc56b4/56b8）、样式位按公开 SDK 值分解（同 E-0056 GL 常量口径）。刀面：`crates/war3/src/window/`（contract+backend trait+记录后端+win32 feature 门）+ `crates/war3/tests/window_e0078.rs` + Cargo.toml 可选依赖（windows-sys，feature="win32" 默认关）+ 本条登记；**写码窗纪律：零 REA 投递**，证据空洞（窗口标题串等）登记未决不猜。验收：记录后端断言调用序列/参数与证据锚逐项相等；样式分解对照公开 SDK 值表；`./war3rs.ps1 test` 默认档全绿（win32 门内编译检查另跑 --features）。

### E-0075 运行时构造区对象普查：CRT 桩全景 + 构造族 + RTTI 定名 + E-0050 六 RVA 归类（部分证据，2026-11-10 第十一窗续四/零桥本地线）

（命名注记：E-0071 未决①③延续刀；登记时号位至 E-0074，本条取 E-0075，无撞号。）

- 任务/范围：E-0050 未决⑦ 收口（六 RVA 归类）；E-0071 未决③闭合（float 桩）；运行时对象 CRT 桩全景。
- 目标二进制及哈希复核：`Game.dll` sha256 `e04d1716…7b09d0c3a`（探针断言）。**零桥**：B9 锚定桩扫描 + 桩体字节解析 + RTTI 正向链（E-0052 方法）+ 全 `.text` 绝对引用扫描。
- 产物：`evidence/parsers/probe_e0075_runtime_objects.py` → `evidence/summaries/e0075-runtime-objects.txt`（76 行，sha256 `6ac76aeb…e96d696`，断言 12/12，双跑同哈希）。
- 事实①（**CRT 桩全景 18 桩**，带 0x6f002700..0x6f002b00）：形状 `push 实参…; mov ecx,对象; call 构造器; push 析构handler; call 0x6f77121f(atexit)`；全表见摘要（对象/实参/构造器/RTTI 四列）。
- 事实②（**RTTI 定名**，桩内 vtable 存储直读链）：**0x6fbb89bc=`TSHashTable_P<FRAMETYPENAME,HASHKEY_STR_P>`**（帧型名哈希，E-0019 DAT_6fbb9094 同族；桩同时清零 +0x28/+0x2c/+0x30 三成员）、**0x6fbb9050=`TAllocatorHashTable<FRAMETOKENHANDLERDESC,HASHKEY_NONE,0x1AA>`**（token 处理器哈希——E-0062 6 槽派发、E-0066/E-0069 170 条属性注册的宿主对象族）、**0x6fbb9cd4/0x6fbb9cac=`TAllocatorHashTable<STRINGHASHNODE,HASHKEY_STR,0x1AA>`**（双串池哈希，E-0011 串 intern 同族）。0x1AA=426=桶数模板参。
- 事实③（构造器分族）：FUN_6f04d0a0 桶夹紧族（E-0071 已解体）×8 桩（0x6fbb8ad0/81b0/8c14/8be8 族）；FUN_6f061xxx 哈希族 10 员（E-0062 的 FUN_6f061c30=0x6fbb8a7c 同族）；特殊 FUN_6f077a90（0x6fbb9050+9078 双对象桩）、FUN_6f08f770（0x6fbb9d4c）。
- 事实④（**0x6fbb8be8 四桩同形重复构造**）：0x6f0028e0/0x2990/0x2a10/0x2af0 四桩字节同形（push 0x100,0x20；ecx=0x6fbb8be8；call 0x6f04d0a0）——疑模板/内联静态跨 TU 初始化重复（链接器并地址保留各 TU 桩），语义未证。
- 事实⑤（E-0050 六 RVA 归类收口）：8a7c=对象基（E-0062 构造/插入链）；8a98/8aa0=对象成员（+0x1c/+0x24 读侧分发器）；8c04/8c08=零填夹缝（E-0071）；9094=零填全局（帧型哈希表头，节点由 FUN_6f07f6a0 注册链写——E-0019）。**六址全在 `.data` 文件后备（止 RVA 0xbb8000）后的零填充区，运行时区初值恒零**，状态仅经桩构造器与注册链写入。
- 事实⑥（E-0071 未决③闭合）：float 桩 `[0x6fbb8c00] = 1.0f / 6.2831855f(2π) = 1/(2π)`；全 `.text` 绝对引用恰 1 处=写点自身 → **绝对寻址无读方**（值=弧度换算常量；计算寻址读方未扫，存疑登记）。
- 互证：0x6f0027e0/8a7c 构造链==E-0062；FUN_6f04d0a0 体==E-0071；STRINGHASHNODE/FRAMETYPENAME/FRAMETOKENHANDLERDESC 类型名==E-0002 RTTI 普查与 E-0011/E-0014 语义链。
- 适用范围：桩/构造器/RTTI 静态结构、六 RVA 归类、float 死值。**不含**：哈希族逐体成员布局、8a98/8aa0 插入器、其余对象消费面、运行时行为。
- 实现：纯取证刀，`src/` 零改动，未跑 test/build（无产品变更不涉工程验证）；断言 12/12+双跑同哈希。
- 未决：① FUN_6f061xxx 族逐体成员布局与 8a98/8aa0 插入器（E-0014 残余）；② 0x6fbb8994/8a1c/8a44/89f4/8aa4/9cfc/9d24/9d4c 等其余对象消费面（多属 glue/网络域）；③ FUN_6f077a90/6f08f770 体；④ 8be8 四桩重复构造语义。
- 提交刀面：探针 + 摘要 + 本条登记，共 2 新增文件 + 本文；不触 `src/`、不触 `docs/matrix.md`、不触他窗在途。

**认领（2026-11-10 22:07，第十窗写码线续/framedef 面）：E-0079 FDF 属性名映射产品化——E-0073 未决「名映射产品化」收口**——消费已登记证据：E-0069（154 名名单：DFA trie 枚举 ∩ E-0057 字典 154/154 回环、170 行全得名无名者零、语料高频抽查锚）、E-0057（.rdata 字典 0x6f958634 78×24B {名1@+0, T@+4, 名2@+8}，存值 T=名2 的 token、名1=T−1——E-0011 口径勘误；78 条含 1 条标签行）、E-0011（表布局 24B/条、token 每条 +3）。实现：`crates/war3/src/framedef.rs`（追加 ATTR_TOKEN_NAMES[154] 按 token 序 + attr_token_name 二分查询）+ `crates/war3/tests/framedef_e0079.rs`（字典活档直读互证 154/154 + 双射/句法域断言 + E-0069 抽查锚 + E-0057 六槽示例订正锚消费 + INHERITS/WITHCHILDREN token 裁决锚）+ docs/matrix.md 行 21 未决收口 + lib.rs 文档行；不触他窗任何文件（第十三窗 fdf::apply 认领明言不触 framedef.rs）；零桥不投 REA。验收：`./war3rs.ps1 test` 实际输出全绿。
### E-0080 0x6f886xxx 会话层定案：压缩位流存档格式（部分证据，2026-11-10 第十二窗续八/共享桥线）

（命名注记：E-0077/78/79 已被三窗认领在案，直接取 E-0080。）

- 目标：`Game.dll` sha256 `e04d1716…7b09d0c3a`。收口 E-0076 未决①。job `evidence/jobs/job-e80a-session.json` → raw `out-20261110141015-e80a-session-aklk.json` 5 址 **5/5 伪码**。摘要 `e0080-session.txt`（自足版）。
- **会话层=zlib 形态压缩流**：FUN_6f8867e0 = 步进状态机（流态 `0x2a→0x71→0x29a`、错误串 "stream_error"/"buffer_error"、**三槽派发表 PTR_FUN_6fa69048[流态×3]**）；FUN_6f886ec0/6f887640 = 薄壳初始化（"1.1.4" 版本参注入）；FUN_6f886fb0 = 复位收尾对。
- **块写入器 FUN_6f2f2a80 + 位流格式定案**：回收器取会话缓冲 → **8B 块头 {u16 类型, u16 序号, u32 0, u16 校验×2（源=(FUN_6f2f1fc0()>>16)^值）}** → `FUN_6f878ec0(位址,进位,长,…)` 写头与载荷——**输出为位寻址流（this+0x210 位址 +0x214 进位=64 位位游标）**。E-0076 槽 14 的三对字段回拷=**位游标回退**（未决⑤反哺闭合）。
- 互证：回收器分配走 E-0067 CDataRecycler 池（vtable[3]）；0x6f878xxx 会话层区一致；"1.1.4" 为会话版本参非磁盘魔数（E-0076 口径修正）。
- 未决：① FUN_6f878ec0（位写本体）/6f886cb0/6f887530 内部；② FUN_6f2f1fc0 双校验源；③ 落盘调用链（→WriteFile/Storm）；④ zlib 逐态对应与压缩参数；⑤ 0x29a 终态收尾布局。
- 提交刀面：1 job + 1 raw + 1 摘要 + 本条登记；不触 `src/`、不触 matrix.md、不触他窗在途。

### E-0075 fdf::apply——INHERITS 施加 AST 级产品化（已验证，2026-11-10 第十三窗写码线/零桥）

- 任务/范围：消费已登记证据实现 INHERITS 施加语义（E-0041 未决①收口）：`crates/war3/src/fdf/apply.rs` 新模块 + `crates/war3/tests/fdf_apply_e0053.rs` 语料锚 + `crates/war3/src/fdf/mod.rs` 一行声明。零桥不投 REA。
- 证据依赖与语义对应：E-0053（施加序 base-first=模板链自根折叠；**模板属性恒施加**——dword/引用采纳/点设置三类均无条件拷模板态；**子元素仅 WITHCHILDREN 克隆**——事实⑥ T+0x34 门控子克隆链，克隆的是模板施加后状态）、E-0027+E-0062（FUN_6f07aae0 施加先于宿主块属性→**同名属性宿主胜**；FUN_6f06aef0 全局名查→**嵌套 INHERITS 查顶层注册表**）、E-0024（同类/前向引用/305 名——registry 先决；WC 仅 Frame 宿主）、E-0023（AST/一行一语句）、E-0041（registry 结构层复用）。
- 实现：`Applier::new(&docs)`（内部 `Registry::build` 全量校验）+ `resolve(name)`：①模板链递归折叠（深度限界防御，环由 registry 先拒）；②属性同名就地覆盖/异名首见序追加；③WC 边克隆模板**已解析**子元素、非 WC 边仅属性；④嵌套 Frame/Texture/String 带 INHERITS 者递归施加后消解子句（`inherits=None`）；⑤命名 Layer 容器同名合并。`Resolved::{property,child_count}` 查询面。守卫（模板非空且≠目标）由 registry 环检测+未解析错误面承载。
- 验证：`./war3rs.ps1 test` **EXIT=0，26 测试二进制全绿**；`./war3rs.ps1 build` release 绿；clippy 0 error（65 既有警告全在他窗文件 boot/mpq/blp，本刀零告警）；rustfmt 逐叶子（apply.rs/测试文件，不喂 mod 声明文件）。新增 6 测试：单测 4（同名覆盖/WC 克隆与非 WC 对照/链折叠 root←mid←host/嵌套元素 INHERITS 全局解析）+ 语料 2：**E-0024 锚全中**（INHERITS 引用 1278、WC 388 复算相等、305 名全施加成功、带模板 41、双跑确定性逐名相等、WC 宿主克隆子元素>0）+ E-0041 深链锚（ResourceTextTemplate 链深 2 施加非空）。
- 过程注记（实测坑）：合成测试语料首版把多属性写在一行——按 E-0023 一行一语句纪律实为**单属性多值**（`Width 200, Font "f"` 解析为 Width 三值），修正为一属性一行；此形态差恰证词法行终止语义在位。
- 适用范围：AST 级施加语义（声明合并层）。不含：属性值语义（E-0066/E-0069 注册表面，值解释归处理器逐体后刀）、运行时帧状态/C++ 对象布局、WC 克隆的运行时工厂建帧路径（E-0053 事实⑥仅机制面）。
- 未决：①属性值类型化（170 处理器逐体语义面）；②Layer 同名合并的原版语义（运行时层容器拷贝面未取证——现实现为保守合并，语料零同名层冲突实测）；③嵌套帧 WC（语料嵌套 INHERITS 全部无 WC——E-0024 宿主分布侧面，实现按语法支持）。
- 提交刀面：`fdf/apply.rs` + `fdf/mod.rs`（一行 `pub mod apply;`）+ `tests/fdf_apply_e0053.rs` + 认领块 + 本条登记；不触 `src/framedef.rs`（在途）、`fdf/registry.rs`、`fdf/lexer.rs`、他窗任何文件。

### E-0080 0x6f886xxx 会话层定案：压缩位流存档格式（部分证据，2026-11-10 第十二窗续八/共享桥线）

（命名注记：E-0077/78/79 已被三窗认领在案，直接取 E-0080。）

- 目标：`Game.dll` sha256 `e04d1716…7b09d0c3a`。收口 E-0076 未决①。job `evidence/jobs/job-e80a-session.json` → raw `out-20261110141015-e80a-session-aklk.json` 5 址 **5/5 伪码**。摘要 `e0080-session.txt`（自足版）。
- **会话层=zlib 形态压缩流**：FUN_6f8867e0 = 步进状态机（流态 `0x2a→0x71→0x29a`、错误串 "stream_error"/"buffer_error"、**三槽派发表 PTR_FUN_6fa69048[流态×3]**）；FUN_6f886ec0/6f887640 = 薄壳初始化（"1.1.4" 版本参注入）；FUN_6f886fb0 = 复位收尾对。
- **块写入器 FUN_6f2f2a80 + 位流格式定案**：回收器取会话缓冲 → **8B 块头 {u16 类型, u16 序号, u32 0, u16 校验×2（源=(FUN_6f2f1fc0()>>16)^值）}** → `FUN_6f878ec0(位址,进位,长,…)` 写头与载荷——**输出为位寻址流（this+0x210 位址 +0x214 进位=64 位位游标）**。E-0076 槽 14 的三对字段回拷=**位游标回退**（未决⑤反哺闭合）。
- 互证：回收器分配走 E-0067 CDataRecycler 池（vtable[3]）；0x6f878xxx 会话层区一致；"1.1.4" 为会话版本参非磁盘魔数（E-0076 口径修正）。
- 未决：① FUN_6f878ec0（位写本体）/6f886cb0/6f887530 内部；② FUN_6f2f1fc0 双校验源；③ 落盘调用链（→WriteFile/Storm）；④ zlib 逐态对应与压缩参数；⑤ 0x29a 终态收尾布局。
- 提交刀面：1 job + 1 raw + 1 摘要 + 本条登记；不触 `src/`、不触 matrix.md、不触他窗在途。

### E-0081 会话层终局：Game.dll 静态链接 zlib 1.1.4（部分证据，2026-11-10 第十二窗续九/共享桥线）

- 目标：`Game.dll` sha256 `e04d1716…7b09d0c3a`。收口 E-0080 未决①④。job `evidence/jobs/job-e81a-bitwrite.json` → raw `out-20261110141510-e81a-bitwrite-5qqp.json` 6 址 **6/6 伪码**。摘要 `e0081-zlib.txt`（自足版）。
- **终局定案**：FUN_6f886cb0 = **deflateInit2_ 全签名**（level=EDX 默认 6=Z_DEFAULT_COMPRESSION、method 8=Z_DEFLATED、windowBits 9..15〔E-0076 传 15〕、memLevel 1..9〔传 8〕、strategy<3〔传 0〕、version、0x38）；FUN_6f887530 = **inflateInit2_**；版本门 `*ver != *PTR_s_1_1_4_6fb78278`——**ZLIB_VERSION="1.1.4" 实锚**；FUN_6f886530 从 **0x6fa69040 状态表**（0xc 间隔 4×u16，zlib inflate_mode 表）重置。错误码族 {-6/-2/-5}=Z_VERSION/STREAM/BUF_ERROR 数值一致；0x38=zlib 1.1.x i386 z_stream 尺寸。
- **E-0080 三态/派发表/双错误串全部归位 zlib 内部机制**；存档=deflate 压缩流+8B 块头+位寻址写出。**实现侧重大简化：codec 可用 zlib 1.1.4 公开源码转写对拍，无需逐函数 REA**。
- 互证：0x6fb78278 版本串与 E-0076/E-0080 三案归一；0x6fa69xxx=zlib 静态数据区（E-0080 派发表同区）。
- 未决：① FUN_6f879dd0 位写本体；② FUN_6f887830 校验源与块头四字段业务名；③ 落盘链（→WriteFile/Storm）；④ windowBits=15 是否恒定；⑤ zlib↔0x6fa69040 表逐项对拍（转写校验点）。
- 提交刀面：1 job + 1 raw + 1 摘要 + 本条登记；不触 `src/`、不触 matrix.md、不触他窗在途。

### E-0077 字体装载链消费侧——war3skins/FRIZQT/gxu 三层结构（部分证据，2026-11-10 第十四窗/共享桥线）

- 任务/范围：E-0040 三轮静态锚的消费侧收口（渲染 ADR G3 卡点）。xref 40 串址 → 154 引用点归属 100 函数 → 反编译 99+6 体（105/105 全得）。
- 目标：`Game.dll` sha256 `e04d1716…7b09d0c3a`（全部 subject 逐份钉哈希；桥 driver 4256 目标未切）。
- REA：`job-e77a-font-xrefs.json`→raw `out-20261110140522-e77a-font-xrefs-9yqd.json`（38 xref，E-0040 备好 36+新增 2；2 址零命中后修正）→`job-e77b-resolve.json`→`out-20261110140616-e77b-resolve-hhip.json`（154 归属，100 唯一/3 未解）→`job-e77c/e77d`→`out-…-e77c-owners1-04zd.json`+`…-e77d-owners2-mxtf.json`（99 伪码）→`job-e77e-corrected.json`→`out-…-e77e-corrected-57wh.json`（修正串起点 2 xref）+内联 6+6（配方补录 `job-e77f-resolve-gxu/pseudo-gxu.json`，raw `…-job-hn9d/…-job-4rd2`）。
- 事实①（**串勘误与新锚**）：E-0040『war3skins』裸词是 **"UI\war3skins.txt"**（@0x6f951c70）串中段——零 xref 成因勘误；『IGxuFont#2』实为 **PDB 路径 "d:\buildserver\...\engine\source\gxu\IGxuFont.h"**（@0x6f95d5f0）——**字体子系统归属 engine/gxu 源树**（非 War3\Source）；邻串新锚 Engine.cpp/Default/SCREENCAP_*。
- 事实②（三层结构）：**配置层** FUN_6f0280e0=Engine.cpp 引擎初始化装载器——FileCache 链 FUN_6f18ae80/6f18b1d0（E-0026 互证）开 `UI\war3skins.txt` + INI 读 "LANGID"（FUN_6f18aff0）+ FontTexture 注册；**war3skins.txt 为多节 INI**（第二消费点 FUN_6f6d8a10 26.8KB 含技能名全表）。**路径层** FUN_6f153e10=sprintf 薄包装 + **FUN_6f153fc0=GetWindowsDirectoryA+"fonts\" 追加——Windows 系统字体目录回退路径实证**。**gxu 类层**：析构三形 FUN_6f0d5ab0/5d80/7400（IGxuFont.h:0x76/0x101）、8 槽字形表批量释放 FUN_6f0d74a0（+0x1d0 stride 8+缓存环）、字形渲染入口 FUN_6f0d9360→**FUN_6f0e2b10（IGxuFontGlyph.cpp:0x6c 字形位图创建，atlas 字段 [this+0x54]{+0x4c 宽/+0x50 高/+0x54 深/+0x58 数据}）**。
- 事实③（注册表层）：**SIMPLEFONTSTRINGREGHASH** 具名池节点（FUN_6f0c5c50 释放面）+ **TSExplicitList\<SIMPLEFONT\>** 槽数组（FUN_6f0c8460，Ordinal_405 realloc 0xC 步长）——MasterFont 等 90 处 glue 按名取字体背后的两张表。
- 事实④（硬编码 FRIZQT 双消费点）：FUN_6f0ca1d0（CScreenFrame 带：FUN_6f0a7ef0(500) 引用计数对象→this+0x168 + FUN_6f0bd750(this+0xb4,1)（E-0070 装配族）+ FUN_6f153e10(0x104)）与 FUN_6f175e20（LANGID 读+FUN_6f0cf220/6f0da200+双格式化）——串经寄存器实参进体（调用形状在案）。
- 张力现状：war3skins→dfst-m3u 配置消费、FRIZQT 硬编码消费、按名注册表三路全部实锤；**终裁缺环=war3skins 字体节→注册表写入侧（FUN_6f0280e0 尾段 71 行截断+FUN_6f0cf220/6f0da200 体）与合流优先级判据**——不猜。
- 适用范围：静态结构与消费侧调用面。不含：字形栅格化算法内部、atlas 布局、字号/字距常量族（未决⑥⑦）。
- 未决（7 项详 e0077-font-chain.txt）。提交刀面：jobs 7 + raw 7 + 摘要 1 + 本条登记；不触 `src/`、不触 matrix.md、不触他窗在途。

### E-0082 存档线收尾：crc32 校验源 + 位写调度层 + 写编排唯一入口（部分证据，2026-11-10 第十二窗续十/共享桥线）

- 目标：`Game.dll` sha256 `e04d1716…7b09d0c3a`。收口 E-0081 未决①②③至基元边界。job `evidence/jobs/job-e82a-flush.json` → raw `out-20261110141906-e82a-flush-hc34.json`（2/2 伪码 + xrefs）。摘要 `e0082-flush.txt`（自足版）。
- **FUN_6f887830 = zlib crc32**（表 0x6fa69168 同 zlib 静态区、8 字节展开+尾逐字节、`~crc` 首尾）——块头双 u16 校验公式 (crc>>16)^crc 闭合（E-0080）。
- **FUN_6f879dd0 = 位写调度层**：临界区对（E-0055 在档）+ **DAT_6fbf169c 文件上下文链**（node+0xc==this 键）→ FUN_6f878cc0（7 参位写基元，最后一层未开）→ 后处理/清理对。
- **写编排唯一性定案**：xrefs FUN_6f2f2a80 恰 1 处=槽 13 thunk 体内——**整条存档写链唯一入口=CSaveGame 虚表槽 13**（槽13→FUN_6f2f2a80 块头/载荷→FUN_6f878ec0→FUN_6f879dd0→FUN_6f878cc0）。
- 未决：① FUN_6f878cc0 位写基元；② 上下文节点构造侧与文件句柄字段；③ FUN_6f879700/6f164310；④ 块头类型/序号取值域。
- 提交刀面：1 job + 1 raw + 1 摘要 + 本条登记；不触 `src/`、不触 matrix.md、不触他窗在途。

### E-0083 170 属性处理器 fnA 逐体分类——FDF 值语义最终层第一刀（部分证据，2026-11-10 第十一窗续五/共享桥 2 job + 零桥分析）

（命名注记：E-0069 未决① 收口。**撞号**：原拟 E-0082，登记时存档窗 `1328357` 已落库 E-0082，按提交序让号取 E-0083。**勘误注**：E-0075 现存双条目——本窗 `2e60c7a`（运行时构造区普查，先提交）与他窗 `7f3df6f`（INHERITS 施加 AST 级产品化，后提交未让号）；按「以提交序为准」两面并存，后续引用请以提交哈希区分。）

- 任务/范围：E-0069 未决①——170 条属性注册表的 106 个唯一处理器 fnA 逐体伪码全量与形状分类；E-0069 未决②观察矩阵。
- 目标二进制及哈希复核：`Game.dll` sha256 `e04d1716…7b09d0c3a`（open_binary 回执+E: 真路径，沿 E-0055 口径）。
- REA：`job-e82a-attr22.json` → `out-20261110141941-e82a-attr22-3p4y.json`（sha256 前 16 `215337c2f2516f0d`，22/22）；`job-e82b-attr83.json` → `out-20261110142152-e82b-attr83-pxg4.json`（84/84）。共享热桥（pid 4256，队列 0，未冷启未切换）。**过程勘误**：初判「84 址在库已覆盖」系子串假阳性（hex dump 误中）——真实空洞 84，e82b 补投；job/raw 文件名保留 e82 投递名（spool 互查纪律）。
- 解析：`evidence/parsers/probe_e0083_attr_handlers.py` → `evidence/summaries/e0083-attr-handlers.txt`（317 行，sha256 `b15c685f…dc23ebb`，断言 10/10，双跑同哈希）。
- 事实①（覆盖）：170 条 ↔ 106 唯一处理器（平均 1.6 条/处理器）；伪码 e82a 22 + e82b 84 = **106 全量**。
- 事实②（**处理器公共骨架**）：`FUN_6f07f8b0`（值读取，41/106 处理器含调、共 100 次）→ 中间存储/被调 → `FUN_6f07f860`（收尾，95/106、128 次）；被调集中度 top：8b0、860、FUN_6f07f9c0/39、FUN_6f07fcf0/23、FUN_6f07fbc0/15、**FUN_6f07f950/13（=E-0052 默认工厂助手在此复用）**、Ordinal_501/10。
- 事实③（形状分布）：multi 73、set+call 29、token-switch-set 3、thin 1。**共享处理器按 token-switch(ecx) 分派**（例 0x6f073ee0 五条目：DecorateFileNames→[param_2+0x54]=1、SetAllPoints→+0x80、TabFocusPush→+0xb4、TabFocusDefault→+0xa0、TabFocusCurrent→+0xa4，各置 1）；**存储目标恒为 param_2（帧对象）**，旗标类恒置 1。
- 事实④（互证）：E-0069 表三 170×5 字段与 E-0073 产品化 `framedef.rs` ATTR 表逐条相等（断言）；共享处理器 top 与 E-0069 同判。
- 事实⑤（valB 观察矩阵，E-0069 未决②只登记相关性）：valB=0 → multi×101/set+call×38/token-switch×11/thin×1；valB=1（19 条：Frame/Texture/String/Backdrop/SetPoint/FrameStyle/LayerStyle 等）→ multi×15/set+call×1/token-switch×3——valB=1 条目显著偏向块内嵌套语句形态，与「块内语句位」假设相容但不证。
- 适用范围：106 处理器伪码全量在库（两 raw）、形状/骨架/共享分派结构、valB 相关性。**不含**：被调 setter/读取族逐体语义（值语义第二刀）、字段偏移→成员名对齐、valB/valC 定案。
- 实现：纯取证刀，`src/` 零改动，未跑 test/build（无产品变更不涉工程验证）；断言 10/10+双跑同哈希。
- 未决：① 值读取/收尾族 FUN_6f07f8b0/860/9c0/cf0/fbc0 逐体（值语义第二刀，此后 170 条即可全语义化）；② store 偏移↔帧对象成员对齐（E-0053 拷贝集/RTTI 布局）；③ valB/valC 定案。
- 提交刀面：2 job + 2 raw + 探针 + 摘要 + 本条登记，共 5 新增文件 + 本文；不触 `src/`、不触 `docs/matrix.md`、不触他窗在途。

### E-0078 窗口创建契约层产品化（已验证，2026-11-10 第十一窗转写码线/零桥）

- 目标：消费 E-0012（`FUN_6f0e7d10` 主窗创建全档、`FUN_6f0e9db0` BlizPlay 注册/创建段）+ E-0018/E-0061（wndproc 锚）+ 本窗取证线常量口径；纯写码刀，零 REA 投递。认领块（22:34）已随邻刀整文件入库，见 HEAD 认领段。
- 实现：`crates/war3/src/window/`——`contract`（常量/双分支 `Mode`/`icon_slot` 钳位语义/公开 SDK 样式位分解）、`backend`（`WindowApi` 后端抽象 + `create_main_window`/`create_blizplay_window` 两条 E-0012 转录序列）、`recording`（记录后端，可注入失败位）、`win32`（feature="win32" 门内 windows-sys 0.59 真后端，默认档空占位）；`crates/war3/tests/window_e0078.rs` 8 项。ICON_TABLE 两槽（`WAR3.ICO`/`WAR3X.ICO`）由真档指针表 `0x6fb66a98` 直读定名。
- 契约钉死项：主窗类 `"Warcraft III"`（style 0x20=CS_OWNDC、wndproc 锚 0x6f0e7e50、`LoadImageA` 型 1/0×0/0x40、光标 `"BlizzardCursor.cur"` 失败回退 `LoadCursorA(inst,0x7f00)` 且**回退支仍带模块实例**）；双分支（窗口化 ex 0x40000/style 0x6cf0000/CW_USEDEFAULT×4 vs 全屏 ex 0x40100/style 0x87000000/尺寸取结构 +8/+0xc）；标题两支均 `"Warcraft III"`（E-0012 伪码实参，闭合「标题未知」预期）；BlizPlay（类 style 0/hIcon 0/hbrBackground 0/`LoadCursorA(NULL,0x7f00)`/仅一次注册守卫 DAT_6fbc5dd4 语义=注册成功才置位/创建 ex 8/"Blizzard Player"/style 0x82000000/ShowWindow(1)；gamma 链属 E-0018 设备面不在本层）。
- **样式位分解口径**：0x87000000 = WS_POPUP|WS_CLIPSIBLINGS|WS_CLIPCHILDREN + **位 0x0100_0000 不在公开 WinUser WS_ 表**——按「未命中留空不命名」纪律留空（首版测试曾误标 WS_VISIBLE=0x1000_0000，已按位值复核修正）；0x6cf0000 七位全中（=CLIPSIBLINGS|CLIPCHILDREN|WS_OVERLAPPEDWINDOW 位并）。
- `icon_slot` 语义勘误（实现期自查）：原式 `-(uint)(p<2)&p` 是**对比较结果取负做掩码**（p<2→全 1 掩码取 p；否则 0），非对 p 取反——0xFFFFFFFF 应得槽 0；首版 `wrapping_neg(p)&p` 实现错，已修并加测试锚。
- 验证：`./war3rs.ps1 test` **29 套件全绿 / EXIT=0**（window_e0078 8 项：注册序列/光标回退不中止/注册失败短路/图标钳位四例/BlizPlay 守卫+二次不重注册+失败守卫不置位/常量身份锚 19 项/样式分解含未命名位断言）；`cargo check -p war3 --features win32` 绿（windows-sys 0.59 真 FFI 后端编译过，四 feature：Foundation/Graphics_Gdi/System_LibraryLoader/UI_WindowsAndMessaging）。
- 适用范围：窗口创建静态契约与调用序列（记录后端口径）；win32 后端为形状转录未经运行期窗口验证。
- 未决：① wndproc 运行时实现（E-0018 主窗消息面/E-0061 BlizPlay 已有证据，另刀）；② `0x0100_0000` 样式位语义（非公开 WS_ 位，留开）；③ 0x6fbc56b4/56b8（BlizPlay 宽高全局）写侧与 E-0005 偏好对接；④ win32 后端运行期验证（需进程窗口环境）。
- 提交刀面：window/ 五文件 + 测试 + Cargo.toml/Cargo.lock/lib.rs 自有增量 + 本条登记；不触 `docs/matrix.md`、不触他窗在途（framedef.rs/EVIDENCE 他窗段）。

### E-0079 FDF 属性名映射产品化——154 名表 × 字典活档互证 + 字典布局勘误（2026-11-10 23:12 第十窗写码线续/零桥）

- **消费**：E-0069（154 名名单 + 语料抽查锚）、E-0057（字典表 + 六槽/锚族订正）、E-0011（表布局）、E-0066/E-0073（ATTR_ENTRIES 属性静态面）、E-0016/E-0019/E-0030/E-0062（0x189 锚链/语句派发名未定案）。
- **产品**：`framedef.rs` 第五面——`ATTR_TOKEN_NAMES[154]`（e0069 摘要第三节机械提取非手录，token 升序）+ `attr_token_name` 二分查询 + 字典常量 `ATTR_DICT_VA/STRIDE/COUNT/SLOTS`。`tests/framedef_e0079.rs` 5 档：① 字典活档互证（234 槽列值 0x101..0x1ea 严格连续 +1、154 名逐对在**列值 t+1** 全等、对照组列值 t 处匹配恰 0——位移系全表结构非巧合）② 覆盖双射（170 行全有名、154 名两两互异）③ 语料抽查锚 6（SetPoint/Width/Height/SetAllPoints/BackdropBackground/Backdrop）④ 名句法域 `^[A-Za-z][A-Za-z0-9]*$` ⑤ 位移裁决锚。
- **字典布局定案（勘误 E-0011 + E-0057 布局口径）**：0x6f958634 实为 78 条 × 24B、每条**三**个 `{名指针@+j*8, 列值@+j*8+4}` 对（j=0..2）共 234 槽，列值域 0x101..0x1ea 严格连续 +1，**列值 = 词法 token + 1（全表均匀位移）**。E-0011「{名1,token,名2}/名2=token+1/token 每条+3」与 E-0057「存值 T=名2 的 token、名1=T−1」皆 2 槽错读（每条漏第三槽、156 名计实 234 名）；E-0057「名1=T−1」恰抵消 +1 位移，**故两档的 token 结论不受影响、布局描述失效**。
- **四项消费侧裁决**：① 词法 **0x120=Backdrop**（字典列值 0x121 × 属性表行 23 双源）——勘误 E-0057「0x120 字典无名」，E-0062 处理器「名+'/'模板查找、名未定案」定案名=Backdrop；② 锚族 **TOPRIGHT=词法 0x1be、TOPLEFT=0x1bf**（E-0057 勘误两项记反，其余七项 BOTTOM..RIGHT=0x1b9..0x1c1 维持；阶梯侧复核留词法线）；③ E-0057 旁注 `INHERITS=0x16a/WITHCHILDREN=0x16b` 系 0x18a/0x18b 誊写误（0x16b=Font 行 165；E-0069 walk 类 0xab/0xac 合）；④ E-0057「字典名 156/154」计数系错读口径（234 名含运算符/标签，关键字名 154 维持）。
- **验证**：冻结探针 worktree（HEAD e3e6517 + 本刀两文件；共享树 lib 被在途 E-0078 `window/contract.rs` bool.wrapping_neg 编译错打红，取数记档）：`--test framedef_e0079` **5/5**、回归 e0073 6/6 + e0065 7/7、全 workspace **154 通过 0 失败**（HEAD 基线 149 + 本刀 5）；clippy 本刀文件零告警（全仓 chunks_exact/hex 分组等既有漂移不越窗修）。
- **未决留开**：字典列值 +1 位移成因（表内索引制 vs 词法域差一）未证；TOPRIGHT/TOPLEFT 阶梯侧复核；valB/valC 语义（沿 E-0066/E-0069 未决）；170 处理器逐体语义。
- **提交刀面**：`crates/war3/src/framedef.rs`、`crates/war3/tests/framedef_e0079.rs`、`docs/matrix.md`（行 21）、`crates/war3/src/lib.rs`（文档行）、`docs/EVIDENCE.md`（本条）。

**认领（2026-11-10 22:22，第十五窗/取证线，零桥起手+共享桥批量）：E-0083 glue 通用对话框族静态面——matrix 行 50/51 收口第一刀（脚本对话框/任务/联盟/挂起指示器）**——消费已登记证据：E-0002（RTTI 全量清单——CScriptDialogWar3/CDialogButton/CTimerDialogWar3/CQuest/CQuestItem/CQuestManager/CQuestNode/CAlliances/CSuspendDialog/CUnresponsiveDialog/CGameOverMenu/CGameResultDialog/CSuspendIndicator/CUnresponsiveIndicator/CSuspendPlayerSlot + 事件族 CDialogEvent/CScriptDialogClickEvent + 注册族 CDialogButtonEventReg/CDialogEventReg/CAllianceEventReg + 网络命令族 CNetCommandDialogClick/CNetCommandDialogButtonClick + InstanceGenerator/TInstanceAllocator 包装）、E-0052（RTTI 正向链方法+两层构造体系）、E-0055（CDialog 帧类构造基族直挂 CFrame）、E-0061（CDialog 面四件定案）、E-0012（0x6f97c508 六指针表+CDialogWar3.h 串——无 RTTI 定位器未定案锚）、E-0070（0x2ee CDialog 选槽字）。刀面：①零桥 `probe_e0083_dialog_family.py` → `e0083-dialog-family.txt`（RTTI TypeDescriptor→COL→vtable 正向链全定位 + 构造族两层判定）；②类名勘误面（matrix 行 51「CDialogWar3」RTTI 无此类仅 PDB 串、「CChat/CLog」真名待查、「CSuspend/CUnresponsive」实为 CSuspendDialog/CUnresponsiveDialog+Indicator 族）；③共享桥批量 job e83a（构造函数+vtable 槽位+网络命令消费面反编译）；④matrix.md 行 50/51/52 对话框行更新。不触 `src/`、不触 framedef.rs/window 在途、不触 e77 文件、不触 0x6f88xxx 存档域（E-0080~82 十二窗线）。验收：①族内每类 vtable 定位或显式失败原因；②勘误裁决按字节证据；③摘要双跑同哈希；④桥 job 全 calls 得结果或显式 isError。

### E-0084 glue 通用对话框族静态面：RTTI 反向链全定位 + 两分组继承结构 + E-0012 勘误（部分证据，2026-11-10 第十五窗/零桥+共享桥线）

（命名注记：本窗 22:22 认领取 E-0083；落库前发现第十一窗补录刀 7f2578f 同号 E-0083（170 属性处理器 fnA）已先提交在案，按不 rewrite 纪律本条顺延 **E-0084**。探针/摘要/job/raw 文件名前缀 e0083-*/e83* 按 spool 互查纪律不改名。）

- 任务/范围：matrix 行 50/51 收口第一刀（本条即上认领块的执行结果）。
- 目标二进制及哈希复核：`Game.dll` sha256 `e04d1716…7b09d0c3a`（probe 断言 + e83a/e83b 全部 subject 逐份钉哈希）。
- REA：jobs `evidence/jobs/job-e83a-resolve.json`（73 calls resolve_containing_procedure）→ raw `evidence/raw/out-20261110142901-e83a-resolve-wtae.json`；`job-e83b-bodies.json`（batch_decompile 50 址）→ raw `out-20261110143015-e83b-bodies-n1gl.json`（**50/50 ok**）。
- 解析：`evidence/parsers/probe_e0083_dialog_family.py` v1 → `evidence/summaries/e0083-dialog-family.txt`（202 行，sha256 `d0ea1ce5…6081d4d3a`，断言 34/34，双跑同哈希）。
- 事实①（**两大分组与继承结构，全部 RTTI 字节链+伪码符号双证**）：**脚本域组**（JASS 可触发对象，CAgent 基类族）——CAgent vt 0x6f950bd0（24 槽，700+ 构造引用点=巨型基类）；CScriptDialogWar3 vt 0x6f970eb8（32 槽，构造 0x6f201230，另 0x6f205730/0x6f208e80 两变体）/CDialogButton vt 0x6f970e2c（30 槽，内嵌 RCString@+0x24）/CTimerDialogWar3 vt 0x6f971200（31 槽）/CQuest vt 0x6f9703c0（30 槽，内嵌 RCString×3 @+0x34/+0x40/+0x4c——标题/说明/图标名三串位）/CQuestItem/CQuestManager/CAlliances（内嵌 Integer@+0x24）；事件数据族 CDialogButtonClickEventData/CDialogClickEventData（24 槽，CAgent 系）；注册族 CDialogButtonEventReg/CDialogEventReg/CAllianceEventReg（30-32 槽，CVariableEventReg vt 0x6f9734e8 31 槽系，CAllianceEventReg 内嵌 FloatMini@+0x38）；网络命令族 CNetCommandDialogClick/CNetCommandDialogButtonClick（2 槽纯虚壳，消费点 0x6f2fa030/0x6f2fa110 调 0x6f31 网络带）。**对局内组**（帧类直挂，E-0055 锚互证）——CSuspendDialog vt 0x6f994314（59 槽+@0xb4 次 9 槽，构造 0x6f384360 基类=CDialog FUN_6f0abdc0）/CUnresponsiveDialog 0x6f994a90（同型 59+9，0x6f3852a0）/CGameResultDialog 0x6f990c08（59+9，0x6f380910）/CChatDialog 0x6f98f864（57+9，基类=CFrame FUN_6f0a0b80）/CLogDialog 0x6f98fa34（59+9）/CSuspendPlayerSlot 0x6f994204（57+9）/CChatEditBar 0x6f98fcbc（62+9，主构造 0x6f37f380 调 CBackdropFrame 构造 FUN_6f0a4700——聊天条带模型背景）/CChatEditBox 0x6f98fb7c（69+9）；Indicator 小族 CGameOverMenu 0x6f98fb4c（11 槽，构造 0x6f380880 调 FUN_6f0909c0=E-0059 工厂链就绪门——**glue 屏幕族成员**）/CChatMode/CSuspendIndicator/CUnresponsiveIndicator（各 11 槽）。
- 事实②（**E-0012 勘误翻案**）：0x6f97c508 六指针表 vt-4=0x6fa801a0 为**有效 COL→.?AVCAdManager@@**（sig=0 off=0）——该表是 CAdManager 第二表，与 CDialogWar3 无关；表尾 0x6f97c520 的 CDialogWar3.h 串只是 .rdata 串区邻接巧合。CDialogWar3 类 RTTI 无此类（仅 PDB 串 0x6f978170），真实构造/装配入口=**0x6f28fcf0**（2.1KB，PDB 断言串 .text 唯一引用点 0x6f28fe78 归属；调 E-0070 装配族 FUN_6f09ef40 逐子帧创建/FUN_6f0bd750 双锚点/FUN_6f0c9a30 CLayer 追加）。
- 事实③（**matrix 行 51 类名勘误**）：「CChat」→真名 CChatDialog+CChatEditBar+CChatEditBox+CChatMode 四类；「CLog」→CLogDialog；「CSuspend」→CSuspendDialog/CSuspendIndicator/CSuspendPlayerSlot 三类；「CUnresponsive」→CUnresponsiveDialog/CUnresponsiveIndicator 两类；「CScriptDialog(War3)」→CScriptDialogWar3+CDialogButton+CTimerDialogWar3（含 CDialogEvent/CScriptDialogClickEvent 事件族）。
- 事实④（**InstanceGenerator 两层包装对**，E-0052 体系同款）：10 对 InstanceGenerator（全 3 槽 vt）×TInstanceAllocator（无 COL 非多态）；InstanceGenerator 工厂 7 函数（0x6f1fdca0..0x6f1fdf80）全调 FUN_6f04d0a0（E-0071 桶夹紧哈希插入族）——**脚本对象类型注册进哈希表**；CRT 桩带静态注册 10 处（0x6f006xxx/0x6f007xxx，Ghidra 无函数定义与 E-0075 同款）。
- 互证：FUN_6f0abdc0/6f0a0b80/6f0a4700/6f0a0f00 构造基族==E-0055 定案；@0xb4 次表 9 槽模式==E-0064 24 屏族同款；FUN_6f0909c0==E-0059 工厂链就绪门；FUN_6f09ef40/6f0bd750/6f0c9a30==E-0070 装配族；59 槽族与 CQuickReplayDialog/CMinimapImage（E-0064）同型。
- 适用范围：静态结构面（RTTI/vtable/构造/继承/分组）。**不含**：逐槽语义、运行时行为、FDF 帧装配细节、网络命令分发序。
- 未决：① 50 函数逐槽语义面（下一刀按需投）；② CSuspendDialog 59 槽族与 CQuickReplayDialog 59 槽的基类判等（同型待判——或同基类或平行演化）；③ CNetCommandDialogClick 消费链 0x6f2fa030/110 的分发序（0x6f31 网络带）；④ CAgent 24 槽基类全貌（JASS 对象模型大面，独立刀）；⑤ 0x6f24fd56/0x6f24fda6 两 vtable 写入点 Ghidra 无定义带；⑥ CRT 桩带 10 处注册体。
- 提交刀面：2 jobs + 2 raw + 1 探针 + 1 摘要 + 本条登记 + matrix 行 50/51 更新；不触 `src/`、不触他窗在途（framedef.rs/window/e77 文件/E-0080~82 存档域）。
