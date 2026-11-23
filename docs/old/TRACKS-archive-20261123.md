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