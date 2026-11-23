# TRACKS 归档（2026-11-23 瘦身搬入）

来源：`docs/TRACKS.md` 基线提交 fb8c2d82。2026-11-23 文档账目窗把各轨道节的已闭合挂号、已落码流水、历史班次记录，以及重写前的范围/可写刀/待取证/认领行与旧轨道总览表，**逐字节原样**搬入本档，使 `docs/TRACKS.md` 只留当前状态、可当队列用。

读法：
- 每节标题与原轨道标题相同；块首「（原行 a–b）」= 基线 fb8c2d82 的 `docs/TRACKS.md` 行号。
- 块内各行与原文逐字节一致（含原有的续行、空行与划线注记）；本档不改写、不勘误。证据事实以 `docs/EVIDENCE.md` 与 `docs/evidence/` 详情档为准，与本档冲突以后者为准。
- 本档为一次性归档，不再追加。此后挂号/落码细节写证据详情档与窗口台账（`.zcode/plans/`），`docs/TRACKS.md` 只更新范围/可写刀/待取证/认领/前沿各行。

## TR-SHELL 启动链（壳→引擎交接）｜P1

原 `docs/TRACKS.md` 行 42–56（基线 fb8c2d82）。以下各行逐字节原样搬入，只读存档；证据事实以 `docs/EVIDENCE.md` 与 `docs/evidence/` 详情档为准。

### 重写前范围／可写刀／待取证／认领行（原行 44–45）（原行 47–48）（原行 55）

（原行 44–45）
范围：E-0001（壳身份）/0033（PE 面）/0034（装载链）/0035（GameMain 入口）/0037（安装根）/0039（门控体+命令行）/0049（外层启动序）/0113（链路级整合测试）/0171（壳残项）/0180（GameMain 静态残项终刀：DACL/Storm 注册段五桩/EvtSched/*.pre/OsTime/语言门/Storm!474）。/0227（Shell 小件：12 处 GetModuleFileNameA 带+FUN_6f156cc0 载体）/0232（壳尾部+闸门记录源终刀：CRT 退出门控/blizzard.ax 降级支/初始化器表/BN 装载宿主死码/font
ont.* 记录源+Storm!279 体）
（原行 47–48）
- 可写刀：—（**E-0037 安装根写入链已落码 e4edfd8**〔loader.rs「安装根自注册」段：0x2150 双分支全链校验/桩序对合先于 LoadLibraryA@0x2383/串归属三锚/注册表双根归 Storm；未决①-④沿留；2026-11-12 并行窗H〕）。**P4 pack 面预研已交付 docs/P4_PACK_RESEARCH.md（线四 c3e9758，2026-11-12：安装根定位+身份校验+覆盖序读取入口设计；package 分支实现悬置按报告设计走）**
- 待取证（E-0180 已闭合挂号 2026-11-12 取证窗）：壳行为面**运行期项**沿留（第三方 version.dll 副本 vs System32 搜索序胜负、dz_w3_plugin 装载主体、GameMain 返回值退出码运行期）——静态侧 0x2bee0 DACL/Storm 注册段五桩/0x57210 EvtSched/*.pre/OsTime/0x29ab0 语言门/Storm!474 缺省面经 E-0180 闭合（E-0035/E-0039 未决①-⑥+e0037 未决③ 大部分收口，余四沿留见 e0180.md）。（第三方 version.dll 副本 vs System32 搜索序胜负、dz_w3_plugin 装载主体）。静态半边已闭合（**E-0171**：~~0x4469 WinMain 等价~~——=atexit 形适配器、92 调用方全在 init 区，WinMain 等价物=装载桩 0x2280 定案；~~version.dll 静态装载路径~~——=Storm.dll 静态导入 VERSION.dll 环、dz_w3_plugin 原版五模块零静态点；指纹 E-0049/0x46C214 E-0154 已证）。**E-0201/E-0202/E-0208 已闭合挂号（2026-11-12 线二动态取证窗，禁令前合法观测）**：version.dll 搜索序胜负（run1=app 目录代理件静态导入解析胜出+System32 原件并存双载/run2=仅 System32，KnownDLLs 无 version 项）、dz_w3_plugin.dll **裸启即被加载**（预期落空如实登记；War3Plugin 控制台窗属游戏进程；判别=随 app 目录 version.dll 移除而消失，IFEO/AppInit 排除→装载主体=第三方 version.dll 代理链非原版代码域）、0x29ab0 记录源=候选集四档案 MPQ（散文件支排除，档内文件进程外不可分辨）；运行期一次性观测级，详情 docs/evidence/e0201/e0202/e0208.md + evidence/experiments/ 11 件产物
（原行 55）
- 认领：P1 前端实装班线四 pack 预研已交付（c3e9758/651f706/81ba92a+收口 6822d70，2026-11-12，快照）。

### 已闭合挂号／已落码／班次记录（原行 49–54）

（原行 49–54）
- 已闭合挂号：**E-0227（2026-11-13 静态尾巴班·线G）**：12 处 GetModuleFileNameA=全 Storm.dll 域零桥 12 站归型（崩溃报告/符号栈 5+日志 1+SNet 补丁 2+gamedir 2+未定性 2，互斥名零命中；E-0218 第 13 项=IAT 槽勘正）+FUN_6f156cc0=GetFileTime 时间戳读取器（E-0180 未决③闭）——Shell 小件两面收口，见 e0227.md
- 已闭合挂号：**E-0232（2026-11-14 取证窗·用户直派「收口 P0 启动壳与 GameMain 剩余证据面」）**：面A 壳尾部（CRT 退出门控 0x46c218/0x46c210 定案——写站宿主 0x44a0 内联 PE 自检+启动体重入臂，本语料取值 (0,0) ⇒ GameMain 返 0→exit(0)；0x4769/0x31040/0x311f0=零引用死码；blizzard.ax 降级支四态全静默汇聚 Game.dll；表2 五非注册形=SSE 浮点初始化器；**0x4324 勘正=Storm!403 释放 thunk**〔E-0049 勘误〕）+面B 闸门记录源（**font
ont.gid/.exp/.clh/.ccd**——Storm!279 读+srand(0x150b) rand 流解码〔msvcr120 LCG 字节级钉定〕；语料 war3/War3x/War3Patch 三档在档 72B/件，E-0208「不可达」静态超越；版本/语言闸 count≥[1,2] 定案=E-0132 事实C④张力闭；52B 折叠链四体+解码器原语六体+叶层五体 raw 全铺归消费刀）+面C Storm!279 体（5 参/模式位派生 flags=E-0049①闭）+查库回写六项（E-0037①②③/E-0039①②④⑤⑥/E-0180②③ 销账）；落码 loader::shelltail+tests/loader_e0232 13 测+loadsrc VersionGate 语义注记对齐；三类登记与沿留见 e0232.md
- 已落码（消费）：**E-0232 面B 消费刀（2026-11-14，纯消费零新 job）**——`loadsrc::codec` 解码器转录（FUN_6f314ec0 家族：SHA1LE 变体〔LE W+SAR 移位〕+IDEA 四体+320 init 编排）+`FUN_6f315c60` 逆元**零桥字节钉定**〔桥 raw 叶层漏铺；mod 65537 逆，rand 体同款口径〕；语料九格值锚全过尾校验 oracle：gid=444NJRRBRXVXE9G6TFCFMW68ZK/exp=X9K79PWXRK7YDPGTP84K24VGCD（26 键符=事实⑨折叠链输入域对合）/clh=YuJun/ccd=sgubon；**ccd 密钥=同档首记录解码物**（war3=gid、War3x/Patch=exp 两族）+Patch 层=标准扇区偏移表读法勘正（mpq::read_file 直读）；loader_e0232 16/16；探针 probe_e0232_codec PASS=41 双跑同哈希；沿留=事实⑨折叠链位级转录（独立消费刀）+多块解码路径无语料样本。**折叠链消费刀（2026-11-15 傍晚，零新 job）**：`loadsrc::keyfold` 新模块——四体位级转录（数字位链 state 0x21/+0x7b5 双位散列恰双射覆盖 52 格+25 键符表 44 有效槽/大数 w0=最高字原地乘加/S 盒 30 行 XOR 反馈链/120 位置换 result[t]=orig[(11t)%120]）+驱动三路出参（product/public/private）+两表活档直读常量；gid/exp 端到端钉值+11 测+探针 37/37 双跑同哈希（python 独立实现交叉）；CheckRevision 消费方=TR-NET 死码岛不接线；沿留③「折叠链」销账
- 已落码（消费）：**E-0227 消费刀（2026-11-13 P1 续三班线D 4495487）**——profile.rs 追加 687 行（LayoutDocument/parse_layout 60B 全布局+畸形三态静默丢弃+FUN_6f18bde0 逐句切分+load_gateway_pool 整池释放+encode_gateway_slot 516B+序列化三层〔行尾参数化零 IO〕+FUN_6f156cc0 GetFileTime 消费链模型）；tests/profile_e0227 8/8+profile_e0095 10/10 回归；**语料 sha 差异发现归归属窗**〔E-0025/E-0095 登记 e42d9824 vs 活档实测 912c3451；mpq_e0025 相对路径寻档包根 CWD 语料门 skip 过绿〕；未决①②⑤+FUN_6f2b6d90/Ordinal_569 分支/真 Win32 绑定沿留
- 已落码：E-0033/0034/0035/0039/0113（pe.rs / loader.rs / boot chain 12 链节串测）/0037（安装根写入链，e4edfd8）。

## TR-STORM MPQ/Storm 资源与装载序｜P1 基建

原 `docs/TRACKS.md` 行 57–69（基线 fb8c2d82）。以下各行逐字节原样搬入，只读存档；证据事实以 `docs/EVIDENCE.md` 与 `docs/evidence/` 详情档为准。

### 重写前范围／可写刀／待取证／认领行（原行 59）（原行 61–62）（原行 68）

（原行 59）
范围：E-0003/0006/0007/0025/0038/0043/0044/0048/0058/0093/0098/0110/0130（覆盖序清单部分）/0132/0138/0172（装载 flags）/0181（嵌套挂载静态残项）/0182（MPQ 压缩三槽算法体定名+block flags 0x100/0x200 读侧分支）/0218（R1 尾段：相对路径回落定案）/0237（压缩三槽体级转录+Huffman/ADPCM 解码器落码+双法链执行序+2863 名音频全量验证）/0238（Loading 进度值生产链：就绪门/目标累加/补间显示/满标度投递）。
（原行 61–62）
- 可写刀：空（快照——E-0038 已移已落码）。
- 待取证（**E-0181 已闭合挂号 2026-11-12 取证窗**：0x7de0=哈希原语定谳+勘正 E-0098、0x2b830 flags=HeapAlloc 域、[0x1505771c]=选项#4 值槽、回调带、0x22a90 归属、FILEREC 低区——静态六面收口；嵌套挂载**运行期行为**仍沿留）；~~0x01/0x40/0x80 三槽算法体与 0x100 整档 explode~~（**E-0182** 算法命名与读侧分支面闭合：0x40/0x80=Storm 自有 ADPCM 89 项变体步长表、0x01=静态双表 Huffman、0x100=整档 explode 0x1f400→0x1ae0、≥0x200=marker 经 0x15bf0——三槽仍零样本不落解码器，E-0043 口径不变〔**E-0237 收官**：三槽体级转录并落码，见本节末条〕）；~~med/low 0x26/0x27 返回来源~~（**E-0172** 定案：0x26=bnupdate 更新器启动全成退场换档/0x27=失败支——Prepatch.lst 处理器四返回两值化；E-0044 未决⑥ Storm#263 mode 唯一 setter 同刀收口）。**E-0203 已闭合挂号（2026-11-12 线二动态取证窗，禁令前合法观测）**：嵌套挂载运行期写方=裸启零文件面负证据（副本全量 SHA-256 动前动后恒等×3 跑+FileCache/Logs/Save 不产生+句柄面仅四档案 MPQ）；内部写方（0x7de0/[0x1505771c]/0x2b830）进程内存态进程外不可测=未决沿留（手段建议见 e0205-0207 阻塞报告）；详情 docs/evidence/e0203.md。**E-0218 已闭合挂号（2026-11-12 取证窗·主菜单预览包班）**：R1 尾段定案——GMFA 权威调用点 13 站（EXTERNAL:0x61 xrefs）+gamedir 三体（FUN_1501f2f0 相对解析懒重建/FUN_15022460 临界段版/FUN_150236c0=Storm!270 前段·空串清缓存）；**-datadir 缺省→空基路径→相对名回落=宿主 exe 目录+尾反斜杠（0x104/_fullpath）——定位序 L3 解锁（P4_PACK_RESEARCH R1/E-0037③/E-0039⑥/E-0044⑥ 同指收口）；勘误 E-0180 事实⑨「12 引用点」清单作废（立即数扫描假阳性）**；详情 docs/evidence/e0218.md。**E-0218 定位刀已落码 2c88cf7（2026-11-12 写码窗A）：loader/installroot.rs（exe 目录回落〔E-0218 定案形〕+注册表注入分支〔设计推断如实标注〕+七件流式 SHA-256 校验〔锚值对齐库内已钉值〕+四档开链 key 0/1/3/8 flags 2/2/2/6+错误面码 3/0x104 接口）+prefs/win32_registry.rs 真后端（HKCU→HKLM 回落，win32 门）；9 测绿含真语料全链；C1-C5 未决见 e0218.md 消费注记**。**E-0221 已闭合挂号（2026-11-13 P0 限跑班·线二）**：回调对安装面=**Storm!295=安装导出**（0x15023690 stdcall(fn,cookie) 双 store；勘正 E-0181 fact④「0x23697=消费站」读法；287=七参转发体另体沿留）+Game.dll 四站（JASS native **PreloadGenStart 装 fn=0x6f1f20d0/PreloadGenClear 清 (0,0)**=脚本驱动非 boot 固定序/FUN_6f200d30 装 FUN_6f209df0〔零引用死体候选〕/FUN_6f205050 装载期清）+handler=CPreloadManager::AddRequest（PreloadRequest 入队）——E-0093/E-0181「回调安装时序」静态半边收口；并入件=Ordinal_590=Storm!590（0x1503aad0 normalize→哈希核 0x1503ba80 0x9e3779b9，位精确转录沿留）+33 型走查哈希级折叠（后两件归 TR-FDF 面记账）
（原行 68）
- 认领：空（快照）。

### 已闭合挂号／已落码／班次记录（原行 63–67）

（原行 63–67）
- 已落码：E-0038（storm.rs registry 静态契约：303/304 双跳转表+十 case 全局映射+flags 位表+四助手+八包装+Game.dll 调用面，并行窗SR 2026-11-12）/0043/0044/0048/0093（mpq::lookup 四层）/0138（loadsrc 三支）/**0237（mpq::huffman 自适应 Huffman+9 张权重表、mpq::adpcm 单/双通道解码、CHAIN_ORDER 多法链逆序分发——253MB 音频读面解锁，tests/mpq_e0237.rs）**；E-0098 契约闭合、写侧面经 E-0110 消费。**E-0218/E-0003 基线刀（2026-11-14）：`loader::baseline` 总装——定位序 C(-datadir 已证)→B(注入)→A(exe)+AllowLocalFiles 门(#423→FUN_6f021080→#263)+四档链 override_keys=[8,3,1,0]+`open_file_full` locale 显式化+0x22a90/288 查询形+`attach_nested_volume` 嵌套卷（fix-key 口径 2026-11-16 裁决销案：装载重定基环 0x15020d3b 发现，净算术基准/嵌套统一，链面 Err 钉死解除——e0098 增补段）；E-0218 索引行缺位补登；loader_baseline 5+mpq_chain_baseline 7 全绿**
- **2026-11-13 刀F3（对象数据班）**：Skirmish Play→启动体深语义静态时序落码——glue::cases 第十三面追加段（E-0229 面2 消费；Play 链十站表/旗标打包/通道键普查/CTestGameSetup switch/布防面板+mapload::loadchain 锚互证+game_session 接点对照；glue_cases_skirmish_e0229 16/16+glue_cases_e0144 回归 23/23，572de22）。
- **2026-11-16 P0 资源装载窗·盘点挂号（E-0182 增补：多法链标记普查）**：样本面勘正——2863 名 MULTI_METHOD_CHAIN（265MB 全 .wav=音频面）在库非零样本；位级定谳=100% 名同含 0x40/0x80+0x01 位（纯 ADPCM 零名，**Huffman 0x01=强制首解锁**）；69 名 0x10/0x20 残留位=0x15bf0 合法集张力面（裁决前不解码）。**下一取证刀就绪**（解锁 253MB 音频读面）：①0x10/0x20 位语义裁决 ②0x41 双法链执行序 ③Huffman 双表 dump+解码核 0x15015410 体级 ④ADPCM 89 项表 dump ⑤2863 名验证+E-0130 未决②回填；probe_e0182_chain_census 双跑同哈希。
- **2026-11-16 同窗收官刀（E-0237：三槽体级转录+落码，音频读面解锁）**：上条五项全部收口——①残留位定谳=**不是标记**，69/69 例命中「等长原样存储」支（首字节只是 PCM 数据），`0x34` 拒绝支不改；②链序=分发表**逆序**（`0x08→0x02→0x01→0x80→0x40`），`0x41`=Huffman→ADPCM 单通道、`0x81`=换双通道，语料实证 57531/5870 扇区；③Huffman=**9 张初始权重表 @0x150421b8**（非 E-0182 记的「双静态位打包表」——勘正：`0x15014ab0`/`0x1501e440` 是节点构造/析构回调）+Faller-Gallager-Knuth 自适应树（等权取末位是关键差量）；④ADPCM=89 项变体步长表+32 项增量表+控制字节二分体（bit7=0 采样 / bit7=1 特码 0x80/0x81/0x82/空转）；⑤全量 **2862/2863 名、66276/66277 扇区**逐字节通过，唯一失败=`GhoulWarcry1.wav` 末扇区归档自身缺陷（`40 00 04` 缺通道初值）。落码 `mpq::huffman`/`mpq::adpcm`/`CHAIN_ORDER` 分级分发，测试 `tests/mpq_e0237.rs`；E-0043「三槽零样本」口径勘正为首扇区口径。probe_e0237_chain_decode 双跑同哈希。**同刀续（落码回填）**：①Huffman 插枝 `0x14b60` 体照抄**当前表尾节点**的 `value`/`weight`（`0x14c2f` `mov eax,[ecx+8]; mov [edi+8],eax`）——尾节点**未必是 NYT**，多次调权后 EOF(`0x100`) 叶会落到尾部，此时承接叶标签就是 `0x100`；写死 `0x101` 会让该叶被当逃逸符（`RainOfFireLoop1.wav` 第 3 扇区解满 2102 B 后误报「NYT 缺原字节」），产品以 `insert_new_branch_copies_tail_value` 单测钉住；②新增全量内容聚合锚 **A7**（2862 名 PCM 按名单行序链式 CRC32），产品 `all_multi_method_audio_files_decode` 同序重算断言同值——长度精确之外补一道逐位等价。
- **2026-11-16 P0 尾项 D 刀（E-0238：Loading 进度值生产链静态闭合+落码）**：值链三层定谳——①就绪位门 `FUN_6f2b3590`（`CMP [0x6fbe5380],0`+`JZ` 收尾）→泵体 `FUN_6f2b4fd0`（零片/NaN 只挡累加、高水位同步 `[5378]=[537c]`、`target+=slice`）；②补间体 `FUN_6f2c1360`（差 `>0.01`→`+0.01`、否则 `+0.001`；先存显示值（不封顶）后 `满标度×min(显示,1.0)`）；③满标度源=`FUN_6f2e72b0` state0 支 `FUN_6f186590(1,4)`→`FSTP [0x6fbe56bc]`，投递体 `LAB_6f2aec90`（屏空→0，否则 `CALL 补间; FSTP [EDX]`）。时间片发放面：CALL 全集 **43 站**、站形 **36 站**、**23 站片值 0.0**（纯重绘）、值域 `0.01/0.02/0.05/0.1/0.2/0.25/0.28/0.3`。补间体 CALL 恰 2 站（回调体消费/帧推进体 `FUN_6f2b5054` `FSTP ST0` 丢弃）。落码 `loadsrc::progress` + `tests/loadprogress_e0238`（13 项字节锚）；勘正前窗两处归属错位（pump 体界、唯一消费站）。沿留：帧推进体静态到达面 0 引用、`+0x1f0` 预算消费方、`DAT_6fbe56bc` 业务语义。

## TR-FDF FrameDef/FDF 解析与应用体系｜P1

原 `docs/TRACKS.md` 行 70–81（基线 fb8c2d82）。以下各行逐字节原样搬入，只读存档；证据事实以 `docs/EVIDENCE.md` 与 `docs/evidence/` 详情档为准。

### 重写前范围／可写刀／待取证／认领行（原行 72）（原行 74–75）（原行 80）

（原行 72）
范围：E-0007/0010/0014/0016/0019/0023/0024/0027/0030/0041/0042/0050/0052/0053/0054/0062/0065/0066/0069/0070/0071/0073/0079/0083/0085/0086/0088/0091/0097/0100/0103/0108/0111（String/修饰文法）/0116（定义树）/0163（残面收口）/0168（文本链残项）/0173（GLUE 变体消费）。/0225（FDF 工厂机制面终刀）
（原行 74–75）
- 可写刀：**E-0017 CFrame 基族契约（契约闭合∧未开发，写码刀就绪）**——构造/析构带 ret+CC 十体+层级链 TRefCnt→CObserver→CLayer→CFrame+INI 读侧两跳分派+第三装载入口 6f2f0860+CBattleNetGateways=0x28B 状态对象存 CMainMenu+0x4a0（E-0060 未决①闭合定名；F2+U 双刀互补，e0017.md）；残沿（+0x148/154 链表消费方/Storm provider 表/flags bit7/通知 fade/blob 计数位）为增补面不阻塞起步。——另随触及校正：E-0108 控件族已落码 4cc82f9；E-0062 语句派发已落码 29b3ef9；值→帧对象字段写面已落码 f076ba4 fdf::fields（并行窗T）；**E-0086④⑤ 解析器前端切换已落码 7b7ca3a fdf::frontend（DFA 前端层 65/66 档 token 流全等+E-0010 计数锚同值；类 0/1 过滤面仅证据闭合面——未决⑤原版机制未证沿留；未决④=E-0011 计名口径与过滤无涉勘正，2026-11-12 并行窗O）**。——**E-0070 槽55 助手族+覆写位（E-0163 收口后契约闭合∧未开发=新增可写刀，编排窗 2026-11-12 挂号回填；P1 前端实装班线一认领中，见 e0070.md 尾认领块）**。——**收刀移行（P1 前端实装班线一，2026-11-12）：E-0017 已落码 b612587（fdf::cframe 运行期对象族：FrameArena/SetParent 全序/SetAlpha 传播/定义树挂接/查子帧原语/CBattleNetGateways 状态对象）/E-0070 已落码 dd96b89（fdf::slot55 绑定机制：三屏 BindRow 静态表+bind 执行器+皮肤装载），写码队列暂空**
- 待取证：E-0017 残沿（F2 增补 2026-11-12 后收窄：CFrame +0x148/+0x154 与 CLayer+0x78 链表消费方、Storm provider 表、flags bit7、通知/fade 面、blob 计数位——见 e0017.md 未决清单；①③④已闭合/②勘误定案）；E-0163 沿留（FUN_6f0cc610 体/步进器内层三体/Ordinal_590 寄存器形/前置区八 dword/0x6f95cbf0 相邻对象——增补面）。——E-0070 残面已由 **E-0163**（取证窗D 2026-11-12：七未决全处置——①步进器体定案+勘误/③勘误/⑤⑥收口+定性精化二则/②④⑦引用闭合，2 job 14 调用+探针 47/47）收口，本行 E-0070 待取证项退役；**E-0070 面契约闭合∧未开发=新增可写刀候选**（覆写位+助手族+剩余位全谱，挂号回填归编排窗）。**E-0173 已闭合挂号（2026-11-12 窗丙）**：GLUE 变体注册消费路径定案（装载点 FUN_6f0280e0→注册器 FUN_6f066bb0→派生表 7 条 GetOrAdd；主表 miss→派生兜底→基型工厂建帧+位 0x2 装 Glue 工厂@IFD+0x100——E-0065⑦ 之解；E-0166 未决⑤ 顺带收口）；**E-0168 已闭合挂号（2026-11-12 窗戊）**：E-0111 残项四处收口（0x1dd UseString 唯一消费体+层级 scope 查找/|c alpha 汇编无重放/引擎位1=顶点终化延迟位/% 动词 caller 静态面+CTextFrame 创建包装 FUN_6f0a9560），沿留五项见 e0168.md。
（原行 80）
- 认领：P1 前端实装班线一 E-0017+E-0070 已落码收班（b612587/dd96b89+收口注记 b654fab，2026-11-12，快照）。

### 已闭合挂号／已落码／班次记录（原行 76–79）

（原行 76–79）
- 已闭合挂号：**E-0225（2026-11-13 静态尾巴班·线E）**：FDF 工厂机制面七面收口——工厂被调（E8 全 .text 零直调+主表 dword 引用+FUN_6f078a00 槽读通道）/IFD→包装桥接（读方唯一 FUN_6f090750 四 caller+DAT_6fb66230 39 槽全景，真无默认包装=BASE/CONTROL/SIMPLEMESSAGEFRAME）/+0x48 掩码 33 型全表（FUN_6f06aef0=名查节点非初始化方）/兜底表=不存在（读侧恒短路）/数组2·3·4 消费方（valB=可重复旗标/valC=死列）/bit==32=位 0 别名；闭 E-0173 未决①后半/E-0052②/E-0059⑥/E-0066②/E-0085 栈副本；勘误候选六条归归属窗，未决六项见档
- 已落码（消费）：**E-0225 消费刀（2026-11-13 P1 续三班线C 6b1ee54）**——fdf::registry 追加段（33 型掩码全表 raw 字面合成+两表 39 槽+兜底读侧活字节短路序+AttrRowCopy 守卫+位 0 别名+桥接三通道）+frametype 槽读通道+tests/fdf_factory_e0225 11/11（全套 1006 绿白名单外零红）；消费新发现三则归归属窗（摘要掩码六行转写偏差〔BACKDROP 漏 MODEL 位 0x80000+SIMPLE 五行自相矛盾〕/MENU 装配活档槽 20/BUTTON 自槽位相容门=假=新沿留⑦）；沿留七项见 registry.rs 段注
- 已落码：E-0023/0030/0041/0065（framedef 三层）/0073（属性注册表）/0079/0088（apply）/0091（dfa）/0097（value）/0103（值读法表）/0116/0062（native 语句派发）/0108（controls 静态面）/0085+0100（值→帧字段写面 fdf::fields，f076ba4）。/0086④⑤（解析器前端切换 fdf::frontend，7b7ca3a）
- **2026-11-14 装载管线桥接刀（E-0019 消费，纯消费零新取证）**：`fdf::instantiate`（+attrs/scope 子模块）——装载顺序（boot 主表+7 派生/会话幂等重建/Frame 语句序）×工厂路由（E-0173 派发三轮+位域门+E-0225 包装三通道）×属性环字段写（E-0073 谱系门/E-0225⑥ 守卫/E-0085④ setter 写面，Width/Height 双归属=Ambiguous 只记）×Layer-Texture-Text-SetPoint 四运行期消费路径（E-0168①/E-0085②/E-0222③，装配期 assemble）；**连带修正**：apply.rs 对 UseTexture/UseString 免同名合并（E-0168① 逐条 push 语义，SetPoint 先例）；tests/fdf_instantiate_e0019 8/8（含 war3.mpq 66 档 MainMenuFrame 端到端：名字登记全量/语料零未知名零违例）；沿留=守卫/同名合并分层裁定归 apply 归属窗+六项见 e0019.md 消费注记。
