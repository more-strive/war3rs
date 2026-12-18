# RENDER-SKIRT22-EV 任务记录（2026-12-18 对账＋取证·R178）

## 目标
调度任务书（基点 HEAD=dc7120b3）：render worldrender 台账 R176 沿留移交①＝FUN_6f703240（fopen 包装体）/FUN_6f748350（0x24 子计量）own-body 两小体拼刀（纯取证零码·零 REA job·REA 桥冷走零桥 capstone 通道）。台账末节为任务面权威；查库先行、命中引用不重证。

## 开工对账
- fetch 后 HEAD=origin/main=dc7120b3＝令基点；台账真身（HEAD blob）末节现读 R176；两体 own-body 分析面全库零在档（e0300.md 仅增补四十二站级引用 2＋6 处；evidence/summaries 仅 w44e-matrix-probe 一行站级 dump；parsers 仅 R176/R174 探针站引用；crates 零）＝空洞。
- 会话避让：ListSessions 核无 render 线他窗在做本面；battle 线 DOTA-CINEGATE-EV19/EV20 两窗（sess_a72f9787/sess_681f5721）＝e0328/battle 台账/tr-battle 域零触碰。
- 前身核态：RENDER-SKIRT21-EV（sess_b6780ca6）ReadSession(summary)＝**needs_attention·executionId runtime_command_245**（卡待批执行·非卸出）；其交付为单文件对账记录 `.zcode/plans/render-skirt-ev21-20261218.md`（未跟踪·零共享档·不取轮号）＝与本刀零撞车＝按配方不 InterruptSession、不代批、留盘件零触碰；**该待批卡需用户处置**（落库后已向其发核转通知）。
- 基准哈希（certutil 安全形态）：War3.exe `487622df…e0f2`／Game.dll `e04d1716…0c3a` 双核符。REA 桥自核：`--status`＝驱动未运行·Ghidra 冷·队列 51（status 探针计数·非在途）＝按任务书零桥。环境自检：R176 探针 `--check`＝SAME `19ed2602…19cf`。
- **班中让号**：侦察与探针收口期间 origin/main 前移至 a13bd899＝**RENDER-SKIRT23-EV 落库 R177**（消费 R176 沿留②＝FUN_6f705df0/FUN_6f702450 own-body·e0300 增补四十三）；其沿留行明记「R176 沿留①两体＝调度同批另窗面 RENDER-SKIRT22-EV·本刀零触碰·以其落库为准」＝零交集＝按「先落库保号、后到让号」本刀 **R177→R178**、增补号 **四十三→四十四**；互证两笔＝Storm!578/403 桩序数（增补四十三 B③ 导入描述符表走查 vs 本刀槽 dword 直读同值）＋memset 桩 0x6f7716ba（增补四十三既钉 join FUN_6f73a460 站）。最终基点 origin/main=3c688686（battle 线 R506/R507 两笔·零涉本窗档）。

## 证据 ID（引用既档不重证）
- E-0300（docs/evidence/e0300.md）：本刀新增**增补四十四**；引用＝主体 L134 F（FUN_6f731960 0x24 步条目分配器·哨兵 ~ptr）／L1614-1622（CliffModel 条目 0x24 字节＋CliffGeoset 节点布局）／L337（FUN_6f748380 组纹理替换体）／增补四十 B2②（FUN_6f730a70 块内环站）／增补四十一 B③（报表行表）／增补四十二 A①B②C（R176 路由体与站级引用）／增补四十三 B③D②D3（Storm 序号·二进制级通道·死码带）。
- fopen IAT [0x6f94e43c]＝e0122b 摘要既档名；Storm!501/506/279/280/578/403 桩＝e0026/e0032/e0294/e0212/e0058/e0010 既档序号；FUN_6f7002c0 WESTRING 展开体＝E-0321/e0264；FUN_6f700320 键名转串体＝e0281；FUN_6f14d670 三态 hwnd 取值器／FUN_6f14d980 MessageBoxA 包装体＝E-0138/E-0146/E-0228；FUN_6f771125＝__security_check_cookie（e0020/e0099）；FUN_6f705af0＝e0212 L50 callee join。

## 资源/REA 依赖
零 REA job（桥冷·任务书禁投）；零桥 capstone 5.0.7 PE 直读 Game.dll（复用 `probe_e0324_doodad_audio_static.load_pe/va2off`）；零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台（指令级小解释器为纯 python·步数上限护栏）。

## 定谳面（e0300.md 增补四十四）
- A **FUN_6f703240** [0x6f703240,0x6f70326a) 42B/18 条＝fopen 包装体：fastcall (ecx=文件名, edx=模式)→IAT 'fopen'→NULL 支 call FUN_6f702890('%s: %s','WESTRING_ERROR_CANTOPEN',文件名)→仍返 0（非致命对话框·调用方判空支活码）；caller E8 恰 5＝'wb'×4（.wts 导出 FUN_6f6e2eb0／MPQ 落盘 FUN_6f702c50〔own-body〕／对象落盘 FUN_6f705af0〔own-body〕／位数组落盘 FUN_6f73a460）＋R176 路由体 'a'。
- B 错误对话框链：FUN_6f702890（69B/24·ret 4）报告体→FUN_6f7028e0（180B/58·ret 4）对话框体（→FUN_6f70a4c0 桩→FUN_6f14d980 MessageBoxA）＋FUN_6f701610（144B/46·ret 0xc）双参 WESTRING 展开格式化体；报告体 caller 7 站七宿主（四错误键三格式串站表）。
- C **FUN_6f748350** [0x6f748350,0x6f74837f) 47B/22 条＝CliffModel 条目内存计量体（0x24＋Σ FUN_6f749960(节点链表)·负值哨兵）；caller E8 恰 2＝报表 Cliff 行（FUN_6f730a70 块内环 [ebp-8]）＋Cliff cache 行（FUN_6f748310）＝两行共同叶供给。
- D **FUN_6f749960** [0x6f749960,0x6f7499b2) 82B/35 条＝CliffGeoset 实例内存计量体（12×([+0x30]+0xc+[+0x40]+[+0x50])＋8×[+0x60]＋Σ纹理槽 FUN_6f7499d0＋Σ绘制组 FUN_6f7499c0）＋两叶。
- E 报表行 join 机械核＋源文件路径串线索（CTerrainCliff.cpp／CTerrainCliffDoodads.cpp）。
- F 静态引用普查（R157/R177 十通道配方止于二层）：六体全静态引用零＝死码定谳（静态面）；存活候选链 FUN_6f705af0←FUN_6f7032a0（E8 恰 7）。

## 未决项（沿留移交·第 179 轮起）
①对话框族宿主 FUN_6f6d7600/6f6da700/6f6f5c40 own-body＋文本规范体 FUN_6f704c00（跳表体）own-body＝按需；②存活候选链三层起（FUN_6f7032a0 七宿主可达性）＝按需；③FUN_6f6ee1f0 own-body＝R177 死码带成员·按需；④Storm!264 Storm 侧语义＝Storm 域窗按需；⑤FUN_6f0e3830＝增补九 I1 待桥维持（未取）；⑥增补九 I 清单其余项原样；⑦[0x6fbedf60/64/68] 全局链对象属未初始化数据段（盘面零字节）＝维持 R176 读法不另裁定。

## 实现范围
纯取证零行为码：新件 `evidence/parsers/probe_render_skirt22_ev.py`（探针）＋`evidence/summaries/render-skirt22-ev.txt`（摘要）；共享档增量三件（BLOBFILE 自落位前一刻 HEAD blob 真身构造·显式 --base）＝`docs/evidence/e0300.md` 增补四十四（纯 CRLF 尾追加）＋`.zcode/plans/worldrender-parity-ledger.md` R178 节（纯 LF）＋`docs/tracks/tr-render.md` 前沿行 R178 置顶（纯 LF·第一条前沿行动态锚前插）；本任务记录新件。EVIDENCE.md/TRACKS.md 索引 token 零触碰；crates/ 零触碰；他窗在途件（盘面 M 十一件与未跟踪件 main/cmdbar-applier 系列/cinegate-ev25/ev26 系列/死窗留盘 render-skirt-ev21）零触碰零代修零卷入。

## 验证结果（实际输出）
- `python -I evidence/parsers/probe_render_skirt22_ev.py` → **TOTAL 18  PASS 18  FAIL 0**（S0＋D1 fun6f703240／D2a fun6f702890／D2b dialog_chain／D2d report_sites7／D3 fopen_callers5／D4 fun6f748350／D5 fun6f749960／D6 row_join／D7 static_census／X1 meter_formula／X2 entry_formula／X3 fopen_wrapper／X4 report／X5 dialog／X6 fmt2／X7 host_savefile／X8 host_extract）。
- `--write` 双跑＋`--check`：`CHECK: SAME 3784b42d38241e6dd6e7eda77bd1fe4cfd102d98aebae8d6edeb443ba3088590`（摘要 15450B·CR 0）；探针 65604B·CR 0。
- 自检红多轮均自身面（小解释器操作数切片下标／入口栈形／负位移空白归一／lea 操作数无 dword ptr 前缀／报告站形两站偏移 site−0xb／行 join 线性解码自中途起失步／三处 esp 与 X6 调用序期望）＋侦察期手读勘正两笔（'.wts' 3 字节头＝UTF-8 BOM 非 'W3E'／SoundInfo 路径表 7 项）＝机器读数为准钉值修正。
- 定向套件：无 cargo 面（零码·零 crates；无测试引用本刀新件）；**全量未跑（多窗口令）**。
- blob 构造断言：三档均为 BASE 真身纯前缀追加（e0300 580156→594656B 纯 CRLF／台账 891034→896373B 纯 LF 2449→2456 行／tr-render 125482→127929B 纯 LF 前沿行 +1）。

## 调度检索锚
主刀按提交哈希或台账 R178 节「R176 沿留①（＝R177 沿留②）就此闭合」句核落库；本窗世系＝任务书 RENDER-SKIRT22-EV（基点 dc7120b3）→让号 R178（R177 归 RENDER-SKIRT23-EV a13bd899）→本提交。

## 续棒二节（2026-12-18·R183）

### 目标
调度续棒令（R178 落库确认后续棒）：R179 沿留①邻体独占 callee 三体 own-body。班中该面被 SKIRT24-EV 接替窗消化落库（ff069351＝R181／增补四十七·`--check` 同哈希核符后仅簿记改写＝引用即闭零重做）；本窗收口期新增侦察面（虚表写入站普查＋拆卸体形）不在任何沿留清单＝自任接续独立小刀，号位三度被夺后终取 **R183／增补四十九**。

### 证据 ID
E-0300 本刀新增**增补四十九**；引用＝增补四十七（CRegion 构造体/名字拷贝体/setter/应用体/尾跳桩既钉）／增补四十三 B③・C2（Storm!501/401 序号）／E-0300/E-0252/E-0268（取色体与释放链既档站级）。

### 资源/REA 依赖
零 REA job（零桥 capstone PE 直读）；零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台（指令级小解释器＝纯 python）。

### 定谳面（e0300.md 增补四十九）
- A **虚表写入站普查**＝0x6fa57f18 全六节指针恰 2 全落 .text（构造体 mov 站 0x6f6e92d9＋拆卸体 mov 站 0x6f6eaa19·均死码）＋数据节零指针＋vt−4＝COL 唯一指回＝CRegion 对象静态面无活构造路（站级观察·带外构造对照＝R180 节 CUndoable 族 11 站形）。
- B **FUN_6f6ea9f0** [0x6f6ea9f0,0x6f6eaa4d) 93B/29 条＝CRegion 拆卸体（析构体形）：[this]=类虚表防重入→FUN_6f6ecc30（释放对）→FUN_6f6ecc00（容器清零）→FUN_6f6ea070([this+0x98])＝七通道全零＝死码定谳（静态面）；不设 eax＝无返回值契约（执行对拍实证）。
- C **FUN_6f6ecc00** [0x6f6ecc00,0x6f6ecc24) 36B/9 条＝[+0x98] 容器清零体＝唯一引用∈拆卸体＝二级死码。
- D **FUN_6f6ecc30** 站级＝释放对体＝caller E8 恰 2（拆卸体死码＋应用体存活）＝非独占不入带。
- 方法坑三笔＝cc 回扫假宿主再现（FUN_6f6ffbf0 前零 int3）／imm 场≠指令起点／无契约返回值不设断言。

### 未决项（沿留移交·第 184 轮起）
①FUN_6f6ea070 own-body（容器拆卸原语）②FUN_6f746910／FUN_6f727fd0 own-body（站级）③CRegion vt slot0 0x6f6ee6d0 own-body（跳表 8 臂）④应用体 FUN_6f6ffbf0 own-body＋尾跳桩三宿主可达性⑤R181 节沿留（CUndoable 族带外构造站 11 处／vtA slot3/slot5）承原样⑥R178 沿留①②＝本窗后续批⑦Storm!264 Storm 域窗⑧FUN_6f0e3830 待桥维持⑨增补九 I 其余项原样。

### 验证结果（实际输出）
- `python -I evidence/parsers/probe_render_skirt22c_ev.py` → **TOTAL 7  PASS 7  FAIL 0**（S0＋D1–D4＋X1/X2）；`--write` 双跑＋`--check`：`CHECK: SAME c4a09713582a01c04d2b57dc0c816339c973873779a3da29209932d9e0249d25`（摘要 4693B 纯 LF）。
- 自检红多轮均自身面（处理器短桩字节手工转抄被机器读数勘正／census 零通道断言漏豁免唯一合法 E8／cc 回扫假宿主再现／imm 场≠指令起点／无契约返回值断言被执行对拍推翻）。
- 定向套件：无 cargo 面；**全量未跑（多窗口令）**。

### 调度检索锚
本节核落库＝提交哈希或台账 R183 节「R181 沿留清单外新面（本刀）就此闭合」句；本窗世系＝R178 d7c8a580→R183（本节·完成稿 R181 面已由 SKIRT24-EV 消化 ff069351）。
