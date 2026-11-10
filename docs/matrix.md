# 页面/行为矩阵（P0 取证目录）

PROJECT.md P0 的交付物：全部页面与行为的取证矩阵。每行必须挂证据 ID
（`docs/EVIDENCE.md`）；状态只能为 待取证 / 部分证据 / 契约闭合 / 实现待验 /
已验证。本文件是「取证目录，不是可删减的完成定义」的落地清单——发现新
分支即加行，不允许删行宣称完成。

## 1. 启动链与全局系统

| 行为 | 原版锚点 | 证据 | 状态 | 未决 |
|---|---|---|---|---|
| 进程启动（壳） | War3.exe 1.27.0.52240 en-US；i386；导入 14 DLL/497；装载桩 RVA 0x2280（`ret 0x10`，唯一调用点 0x46d5），桩内序为「可选 `blizzard.ax`（指纹门控）→ LoadLibraryA("Game.dll") → GetProcAddress("GameMain") → `call eax` → FreeLibrary」，失败两文案走 MessageBoxA，返回值落 0x46C214 | E-0001/33/34 | 部分证据 | 20 字节指纹的生成算法；`0x4469` 外层函数是否为 WinMain 等价物；0x46C214 的消费方；dz_w3_plugin/version.dll 是否被运行时加载 |
| 壳→引擎交接 | **已闭合（静态面）**：War3.exe 14 个描述符无 Game.dll；桩内 `push "Game.dll"@0x237e → call [LoadLibraryA]@0x2383 → push "GameMain"@0x23a4 → call [GetProcAddress]@0x23aa → `call eax`@0x23ca → call [FreeLibrary]@0x23cf`，每串在 `.text` 只有一处引用；Game.dll 侧只有 1 个非空导出且名即 `GameMain`（RVA 0x297d0，E-0033） | E-0001/33/34 | 已验证 | 运行期行为（`GameMain` 返回值是否作退出码、初始化顺序）未证；本条不含 |
| 引擎入口（`GameMain`） | **结构已闭合**：`Game.dll` 唯一非空导出，RVA 0x297d0；`ret 4` 单参、42 条指令 155 字节、唯一出口前 `xor eax,eax` → 返回恒 0；13 处 call = 进程 DACL 加固(`0x2bee0`) + `GetTickCount`→`0x6fbdabe4` + 8 槽标签表注册(`0x154630`)/注销(`0x153e30`) + 0x104 栈缓冲（`Storm!503` 拼 `"Logs"`、`Storm!585`）+ `.ClassicErrorReporter` 安装(`0x27d40`) + 单实例门控(`0x27fb0`，出口 0/0/1) + 成功收尾(`0x57240`+`0x27660`)；体内 0 处 USER32 引用 → **非消息循环/WndProc** | E-0033/34/35 | 已验证 | `0x2bee0` 的 SID 与拒绝掩码口径；`Storm!585` 符号；`0x27fb0` 内 4 init + 3 检查的逐项分工；`0x28064` 之后主运行段语义；入参 handle 的真实来源（桩压了 4 个实参只用第 1 个） |
| 注册表 Allow Local Files | `Ordinal_423("Warcraft III","Allow Local Files")` @FUN_6f020e20 | E-0003 | 部分证据 | 本地目录覆盖规则 |
| 归档装载序 | FUN_6f020e20：War3.mpq/War3X.mpq/War3XLocal.mpq 表驱动 + War3Patch.mpq(pri 8, flags 6) + (teen) 分支 | E-0003 | 部分证据 | 序号语义已由 E-0006 补证（266/267/270/289/293/423/503/507）；med/low 质量档触发条件；"(teen)" 本档未命中（E-0006），分支不走 |
| MPQ 双表解密与文件抽取 | Storm.dll crypt 链 FUN_1501fae0/fa60/f500 + 查找 FUN_15020940 + block 扇区/压缩标记分发（0x02=zlib 1.1.3、0x08=PKWARE explode）+ 文件密钥/扇区加密（FUN_15022d20 序号 268：strrchr 基名 HashString(type3)、0x20000 调整、表 key−1/扇区 key+序号）+ `0x01000000` 单块单元（整文件一条 `{标记,载荷}`、无扇区表，语料 58 例）与 `0x04000000` 扇区 CRC（表体 4*(n+2)、偏移项仍是前 n+1 个）；FrameDef.toc 与 63 FDF 全量抽取已验 | E-0006/7/25/43 | 已验证 | 0x01/0x40/0x80 三槽算法体（表项与入口已定案、四档语料零样本，见 E-0043）；0x100 整档 explode 直解与一扇区多法链式（同为零样本）；多扇区 +4 表长离群 32 条；0x200 位语义名 |
| MPQ 压缩分发表 | 表体 `0x15042190..=0x150421b7` 共 5 对 `{mask,func}`：`0x40→0x14850`、`0x80→0x148d0`、`0x01→0x14980`、`0x02→0x147d0`、`0x08→0x14700`（入口全落 `.text`）；FUN_15015bf0 消费序为**逆序**（高地址先跑）、`marker&0x34` 非法即拒、方法数 = popcount(marker&0xcb)、多法走乒乓缓冲；`0x40`/`0x80` 是 13 条同形包装进同一被调 FUN_15015820（仅 `push 1`/`push 2` 之差），`0x01` 为 0x3a84 栈帧独立函数 | E-0043 | 已验证 | 三槽算法体未转录（`FUN_15015820` 解到 0x15873 遇未覆盖的 `0x66` 操作数尺寸前缀即停）；四档语料零样本 → 无真档验证途径 |
| BLP1 贴图解码（Rust） | `blp::{Header,jpeg_stream,decode_jpeg_mip,decode_palette_mip}`：JPEG 路 = 共享 JFIF 头+段拼合整体解码（FUN_6f7beed0 转录，jpeg-decoder=0.3.2 替代 ijl15，尺寸 max(1,头>>mip)）；调色板路 = FUN_6f7bf140 转录（调色板 256×4B@0x9C..0x49C；**@0x14 tag=目标像素格式**：2=BGRA8888/3=RGB555+α1/4=ARGB4444/5=RGB565；α=8 时索引区后接 α 数组）；双档全量普查 3,935+2,536 + type=1 档 1,368 全 mip 解码 100% 契约；**勘误 E-0045 三条**（表位置错位一格、主档实有 type=1 1,015+353、门控非恒 1——=0 者 262 例全为调色板路单 mip 阴影族） | E-0045/46/51/57 | 已验证（静态解码面） | tag=2 与 α∈{1,4} 双档零样本不实现（FUN_6f7bf850/查表 DAT_6fb6a9xx）；param_1 调用方真源（0x6f6f0260/0x6f7bf990）；(5,8) 17 例 α 平面在场不消费张力；全零调色板 25 例成因；4 分量第 4 通道语义；IDCT 逐位一致性（哈希锚=确定性锚）；mip 数上限 +0x4b8 运行时字段 |
| FrameDef 资源面 | FrameDef.toc 63 名单 + 3 模板档闭包（66 档全量；文法缺口 0、模板未闭合 0；帧型 23/属性 1179/INHERITS 164 全闭合）；装载链 FUN_6f0280e0→FUN_6f090b70→FUN_6f066590 定位；解析管线 FUN_6f06ada0→词法器 FUN_6f06d6d0（状态机表）→哈希分发 FUN_6f0655a0 + **关键字-token 全表 158 名 0x101-0x1e9**（.rdata 0x6f958634） | E-0007/10/14/16/19/23 | 部分证据 | 值语义（1179 属性逐名）与三层工厂逐对映射（注册链已闭 E-0019；断言簇伪代码入库）；INHERITS 应用算法；GLUE 变体注册**消费**路径（数据面已定位 E-0030：派生表 7 条） |
| 帧类型注册表（Rust） | 静态两张表：主表 0x6f956ee8 **33 型** `{名, 工厂}`（注册序 BASE→SIMPLEMESSAGEFRAME；**表实止 0x6f956fe8**——E-0066 勘误 E-0016「终哨 {NULL,0x189}」：0x6f956ff0 实为属性注册表首条、0x189=ID 属性 token 兼任默认工厂处理器、默认槽 0x6f073bc0）+ 派生表 0x6f9517e8 **7 条** `{派生名, 基名, 工厂, 0}`（GLUE×5 + SLASHCHATBOX←EDITBOX/TIMERTEXT←TEXT）；名串三处（通用 26 / GLUE 区 6 / 散点 1）；FDF 语料 23 型按 20+3 闭环；**四面静态面 `framedef`**（五面含 E-0079 名映射层）：FACTORIES[33] 工厂层（IFDFile.cpp 行号 0x155+3k、判别实参=槽 id）× WRAPPERS[25] 包装层（RTTI 命名层双射、8 型无包装、两层构造带不相交）× APPLY[33] 施加层（`0x6fb66028` 逐值锚+终哨 0x1bf、层级树 32 边单根 BASE、拷贝集 123 对/helper 计数、四尾派发边）× ATTR_ENTRIES[170] 属性派发层（`0x6f956ff0`×0x14B 全量五字段、bit↔型注册槽位同一性缺 3/26=两守卫尾派发槽、每型行 0x430 布局、`1<<(bit&31)` 别名过滤）× ATTR_TOKEN_NAMES[154] 名映射层（E-0069 名单、字典 0x6f958634 78×24B×3 槽 234 名、**列值=词法 token+1** 均匀位移——E-0079 勘误 E-0011/E-0057 两档 2 槽布局错读）——静态表×活档双向互证 14 档 | E-0016/19/30/52/53/54/65/66/69/73/79 | 已验证 | 派生表消费路径（是否即 GLUE 变体注册入口）；类型名大小写折叠；工厂被调语义；IFD→包装桥接调用链；+0x48 位掩码初始化规则；无包装 8 型运行时创建路径；属性面：兜底表填充方、数组2/3 消费方、bit==32 别名语义、170 处理器逐体（名映射已入产品 E-0079）；字典列值 +1 位移成因与阶梯侧锚族复核（TOPLEFT/TOPRIGHT） |
| FDF 结构解析器（Rust） | fdf::{lexer,parse}：行纪律值规则（1031 处实证）+ 引号感知词法（zh-CN 尾巴口径）；66 档全量 0 错 + E-0010 计数锚全中（281 顶层帧/861 条目/305-164-0 模板闭包） | E-0023/24 | 已验证 | 与原版全等价（处理器注册表/词法转移表）；值语义解释；~~INHERITS 施加逐类型函数体~~（施加链 E-0027 + 函数体 33 槽全解 E-0053 + 静态面产品化 `framedef` E-0065；结构校验已产品化 E-0041：305 名/41 链/零环零跨类） |
| FDF 资源引用闭包（Rust） | `uidref`：66 档 13 键共 559 条静态引用（路径 292 / 裸名 124 / 字体名 86 / Include 57）；119 个唯一路径对四档在档性 = 原名 88 + 仅 `.mdx` 候选 11 + 全缺 20（名单入测试）；首屏 `MainMenu.fdf` 28 条零缺失；探针 v3 与 AST 逐条互证 | E-0042 | 已验证 | `.mdl`↔`.mdx` 是否原版替换（装路径 REA）；裸贴图名 56 / 字体名 3 → 档映射表位置；20 个缺失是否原版自身悬空 |
| 版本门控 | FUN_6f029960：Ordinal_289 轮询 + FixedString/CDataSt 比对 | E-0003 | 部分证据 | 门控失败的用户可见行为 |
| 资料片 relaunch | FUN_6f2ce350：DAT_6fb592f0→"Warcraft III.exe"/"Frozen Throne.exe"；六档 MPQ 名 | E-0003 | 部分证据 | 触发条件与用户可见流程 |
| 设置系统（注册表持久化） | CPreferencesWar3（单例 FUN_6f023e00/DAT_6fbb8080，读取器 FUN_6f023ed0，域 0..0x4e 共 79 项，默认表+blob；子键 \Sound \Gameplay \String \Misc \Map；reswidth=800 等默认已证；**表 0x6f950dc8 79×16 `{名,子键,值类型,默认值}`，读/装载/写/应用四链 FUN_6f023ed0/e60、FUN_6f024bf0/25550、FUN_6f023240/3310；写侧哨兵 0x4f/0x50，全量保存入口 FUN_6f029280**） | E-0005/9/28/32/33 | 契约闭合 | 运行时缓存桶布局与扩容、FUN_6f023cc0 用途、应用分发逐 id 语义、字符串型应用恒 0 的权威解释未证；缓存状态机与注册表 IO 尚未实现（**序号族已由 E-0033 闭合：421/422/423/425/426 按调用形状分工为「枚举/读串/读 DWORD/写串/写 DWORD」，501/502/503/575 为纯计算形；全部仅序号导出，已固化为 `storm.rs` 带类型表**） |
| Battle.net 广告面 | CAdManager.cpp（0x6f2cf9b0：广告下载/展示/URL 流） | E-0004b | 待取证 | 全部（联网表面） |
| 3D 菜单背景 | CModelCinematic（CGlueMgr 入场包装挂载）；渲染覆写 0x6f2d8110 | E-0004/4b | 部分证据 | 模型与相机契约 |

## 2. 主菜单族（glue 子系统）

屏幕类清单来自 RTTI（E-0002，116 类全录 `evidence/summaries/e0002-rtti-all-classes.txt`）。
逐页的布局/命中/焦点/输入/音效全部待 FrameDef 资源解析——`UI\FrameDef\FrameDef.toc`
（63 个 FDF 名单，sha256 `e2152861…4519b16e`）已可经 `war3::mpq::Archive::read_file` 抽取
（E-0006 已验证），FDF 逐页解析为下一轮取证入口。

| 页面/屏幕 | 原版类（RTTI） | 证据 | 状态 | 未决 |
|---|---|---|---|---|
| 屏幕管理器 | CGlueMgr（CGlueMgr.cpp；单例 DAT_6fbe5384/FUN_6f2c0920，构造 FUN_6f2a78c0 初值 0x11，三层 GlueSpriteLayer*_V%d，入场包装挂 CModelCinematic；真 vtable 0x6f97c3f8 **57 槽** + RTTI COL→`CGlueMgr`；+0xb4 处表 0x6f97c4e0 **9 槽** + COL→`CAdManager`；**E-0059 57 槽全解**：槽9=递归渲染分发主槽（消费槽46 边界/槽47 内衬/槽11-13 渲染族/子链递归）、槽2 CObserver 事件注册、槽25/26 焦点对、槽52/53 可见位对、槽28/29 当前屏全局 DAT_6fbba11c、槽31-33 广播族、槽34/35 上冒对、槽54 卸载/槽55 FDF 初始化（工厂链消费对）、槽14-24 十一槽尾跳族→槽4；**工厂链闭合** FUN_6f0909c0 就绪门(FUN_6f06aef0 全局对象+0x48&2)→FUN_6f090750 工厂体(构建器 this+0x100=24 薄壳工厂→槽55 初始化→失败槽54(1) 卸载)） | E-0002/4/8/29/31/59 | 部分证据 | 事件分发器与消息循环宿主（谁调槽14-24/31-33，E-0061 面）；槽14-24 事件语义名；this+0x100 构建器装载路径（FUN_6f090e30/FUN_6f0516f0 体）；SetScreen 20 调用方逐处（E-0008c 表在案）；音频查找/播放运行时行为（静态表已产品化 E-0029：24 屏描述符 + 17 音频槽，屏→槽索引可用） |
| 主菜单 | CMainMenu（vtable 0x6f983c90；E-0064：槽3 事件分发器含 realm 回退链、槽55 装载 9 按钮 SinglePlayer/BattleNet/Options/Credits/Exit/LocalAreaNetwork/MainMenuLogo/RealmSelect 对+"Feb 11 2016" 时间戳串、槽21 取消多路分流、槽27 拆卸、槽30 入场；内嵌 CSaveReplayPanel 系） | E-0002/13/15/20/59/64 | 部分证据 | 槽3 逐事件号处理器语义（等 E-0061 事件号定名）；按钮→字段↔FDF AST 逐字段对表；时间戳串装载显示面 |
| 单人菜单 | CSinglePlayerMenu（vtable 0x6f983df4；E-0064：槽55 装载 9 按钮 Campaign/Skirmish/LoadSaved/ViewReplay/CustomCampaign/Select·Add·DeleteProfile/Cancel；槽21 取消→切屏 2；槽30 入场带战役进度判定 FUN_6f214220/6f20d830 分流） | E-0002/13/20/64 | 部分证据 | 逐事件号处理器语义；槽55 字段↔FDF 对表 |
| 战役菜单 | CCampaignMenu（vtable 0x6f982ca0；槽55 BackButton/MainMenuLogo+FUN_6f209810/6f214220 战役面；槽3 case1 战役装载；槽30 入场 id 源）；CCustomCampaignMenu（0x6f9840d4；OK/Cancel；内嵌 CBattleNetCustomJoinPanel；槽21→切屏 4） | E-0002/13/20/64 | 部分证据 | 逐事件号语义；战役档名消费链（E-0020 未决沿） |
| 选项菜单 | COptionsMenu（vtable 0x6f9792ac；E-0064：槽55 Gameplay/Video/Sound/OK/Cancel 五钮；槽11 渲染覆写含偏好读 FUN_6f023e00+设备判定 FUN_6f339d80 族+弹窗 FUN_6f090b00(0x200)；槽30 入场 id 0x15；槽21 0x200→FUN_6f295c20）；CEscMenu/ConfirmDialog 未单独取证 | E-0002/13/20/64 | 部分证据 | 逐事件号语义（Fun 子页切换 FUN_6f296cf0/6f299420/6f298870 三 tab 待展开）；CEscMenu 面 |
| 载入/保存屏 | CLoadSavedGameScreen（vtable 0x6f98423c；内嵌 CLoading；槽55 OK/Cancel；槽30 id 8）；CLoading（0x6f9836d0；槽55 6KB 大体预载链、持 CLoadingPlayerSlot 数组、槽14/20/21/27 装载态门 this+0x168==1 全家、+0xb4 次表 RTTI=CBattleNetConnectDialog）；CGameSaveSplashDialog 未单独取证 | E-0002/13/20/64 | 部分证据 | CLoading 槽55 6KB 细读；GGameSaveSplashDialog；逐事件号语义 |
| 录像屏 | CViewReplayScreen（0x6f983f58；OK/Cancel；槽30 id 9）；CQuickReplayDialog/Confirm（59 槽族 0x6f983a60/0x6f983b78；内嵌 CSaveReplayPanel+CScoreScreen+CMainMenu 表） | E-0002/13/20/64 | 部分证据 | 59 槽族覆写面未投；逐事件号语义 |
| 结算屏 | CScoreScreen（vtable 0x6f984aac；E-0064：槽55 11.9KB——ScoreScreenTab/4Column/5Column Button%d Ordinal_578 批名查找+FUN_6f09cca0/6f09cd10 焦点音频；内嵌 CModelCinematic；槽3 事件 0-4 行切换族/5-9 列族/0xb 0x3e19999a 定时；槽21 兼 0x200/0x201；切屏跳过音乐对 E-0008/E-0059） | E-0002/8/13/20/59/64 | 部分证据 | 槽55 逐字段；结算数据 12/5/4 业务归因（E-0060 未决④沿） |
| Battle.net 面 | CBattleNetMain（vtable 0x6f9809e4；E-0064 槽55 12.1KB：TOS/NewAccount/ChangePassword/ChangeEmail/Logon/Agree/Disagree/OK/Cancel——账号/条款面板实锚+FUN_6f2c07c0 网络态；CBattleNetChatroom（0x6f97d1a0；槽3 事件 0-8 含聊天面；+0xb4 次表 RTTI=CBattleNetConnectDialog∈CLoading 呼应）；其余 CBattleNet* 对话框族未逐个 | E-0002/13/20/64 | 部分证据 | 槽3 逐事件号（聊天/频道面）；其余对话框族；账号面板状态机 |
| 网上对战房间 | CNetGlueGameSetup；CNetGlueTeamGameSetup（+14 事件类） | E-0002 | 待取证 | 全部 |
| 队伍颜色菜单 | CTeamColorMenu（**95 槽族** vtable 0x6f97989c=CListBoxWar3 系（E-0055 构造链互证）；内嵌 CTeamSetup+CTeamColorItem；+0xb4 次表 RTTI=CTeamColorItem） | E-0002/13/20/55/64 | 部分证据 | 95 槽族覆写面未投桥；列表框项机制 |
| 游戏结束菜单 | CGameOverMenu；CGameResultDialog | E-0002 | 待取证 | 全部 |
| 通用对话框 | CDialog/CDialogWar3/CScriptDialog(War3)/CQuest/CChat/CLog/CSuspend/CUnresponsive/CAlliance | E-0002 | 待取证 | 全部 |
| glue 控件族 | CGlue{Button,CheckBox,EditBox,PopupMenu,TextButton,ToolTip}War3；CSimpleGlueFrame；CScreenFrame；GlueScreen-Checkbox-*.blp | E-0002 | 待取证 | 控件契约逐个取证 |

## 3. 对局内（P2 范围，占位）

对局 HUD/操作/镜头/音画的矩阵行在 P0 主菜单链收口后建立，届时按同一格式
从 REA 与资源解析立行。
