# P0 启动链/Storm·MPQ/偏好系统边角 离线取证窗 任务记录（2026-12-07）

- 性质：取证窗（消费在库证据 + 两则零桥机械普查补证）；本窗负责启动与资源条目及相关 P0 缺口文档。
- 装载进度、片头、真机帧面对拍、联网 case2 = 对应轨道，本窗未触及。
- **本机零 War3.exe 启动、零 attach、零运行期探针、零真机 harness；共享 REA 桥冷（driver 未运行、队列计数含探针文件），未投 REA job、未冷启桥。**
- 基线哈希动前核对：War3.exe `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2` / Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（与 EVIDENCE 基准身份表一致）；Storm.dll `f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb`（E-0043/E-0181 等档口径一致）。四 MPQ sha256 见 e0237-blockflag-census.txt 逐档行。

## 一、三组核查结论（已闭 / 缺静态 / 需运行期）

### G1 启动交接与初始化（E-0180/E-0232 + 支档 E-0034/E-0035/E-0039/E-0049/E-0171/E-0228）

**静态已闭（可直接供写码窗消费）**——壳侧→引擎侧完整调用偏序与分支条件：

| 序 | 面 | 分支条件 | E-ID |
|---|---|---|---|
| 1 | PE 入口 0x45ab→CRT 启动序（state0→_initterm_e→_initterm→state2）；0x4469=atexit 形适配器非 WinMain；WinMain 等价=装载桩 0x2280 | 表1 契约返 0；本语料 0x46c218=0（NumberOfRvaAndSizes=16、COM 目录空） | E-0049/E-0171/E-0232①② |
| 2 | 壳安装根自注册 0x2150：GetModuleFileNameA→截目录→Storm!425×2 写 InstallPath/GamePath，**先于** LoadLibraryA("Game.dll") | 运行期实证落 HKLM\WOW6432Node（WOW64 重定向），每启重写 | E-0037/E-0204 |
| 3 | 装载桩 0x2280：可选 blizzard.ax（Storm!279 读→SHA-1 指纹门→DllRegisterServer；**四态降级全静默**）→LoadLibraryA→GetProcAddress("GameMain")→call eax→FreeLibrary；失败两文案 MessageBoxA；返回落 0x46c214 | 指纹不命中/装载失败=静默继续；Game.dll 装载失败=文案+退出 | E-0034/E-0049/E-0232③④ |
| 4 | CRT 退出门控：0x46c214/0x46c218/0x46c210 三全局，门控两标志本语料 (0,0) ⇒ **exit(0) 定案**（GameMain 恒 0 返回→退出码恒 0） | 0x46c218=COM 目录形标志、0x46c210=重入臂标志 | E-0232①（E-0154 复现） |
| 5 | GameMain 0x297d0 调用序：DACL(0x2bee0)→GetTickCount→tick 全局→标签表注册('game')→基路径→Storm!503("Logs")→Storm!585→0x27d40→门控 0x27fb0→成功收尾 0x57240+0x27660→标签注销 | 返回恒 0；入参=标签表注册值 | E-0035/E-0180①②③ |
| 6 | 门控 0x27fb0：单实例门（CreateEventA "Warcraft III Game Application"+ALREADY_EXISTS→OpenEventA "WARCRAFT_III_OK" SetEvent→返回 0）→注册命名段五桩（567/565/460/469/568）→OsTime（0x155010+0x155830(0x32)=50ms tick）→偏好全量装载（0x23e00+0x24bf0 selector 0x50）→**四道闸**→主运行段 12 call | 任一闸失败→0x27660 清理+0x277c0(码) 退出（3=归档/0x104=版本/5=语言）；第二实例=通知+退出 | E-0039/E-0180④⑤⑥⑦/E-0228 |
| 7 | 四道闸：①归档 0x20e20（Allow Local Files→-datadir→Storm!270→开档表+War3Patch+(teen) 分支→pref id6）；②版本 0x29470（font\font.* 记录源→期望表/阈值表 count≥→旗标 0x6fbb80e0[]；-classic/-loadfile .w3g 嗅探→DAT_6fb592f0）；③渲染 0x27e20（Gfx 三键+命令行五开关→0x278e0→0xe2f70→设备落 0x6fbb80d8）；④末闸 0x272a0（count==2∧f1==0x13→UI 语言∈{0x804,0x1004,0xc04}） | 记录源=font\font.gid/.exp/.clh/.ccd（srand(0x150b) rand 流解码，语料三档在档 72B/件；解码值锚 gid/exp/clh/ccd=CD-Key 串/YuJun/sgubon） | E-0039/E-0132/E-0180⑧⑨/E-0232⑦⑧⑨⑩⑪ |
| 8 | 主运行段 12 call：…→0x48da0 FileCache\*.pre 枚举（时间戳对账，过期删）→war3mapMap.blp/.tga intern→0x57390(2,0)→**0x57210 EvtSched 布防（0x6f027700/0x6f0280e0）**→0x57b70→0x2fbe0→0x2b490 置 OK 事件→0x28b50（读偏好 0x48/0x10..0x14+引擎初始化 0xe3210） | EvtSched=超时上下文机制（E-0206 残洞②收口）；boot 布防运行期观测=armed | E-0039/E-0180⑤⑥/E-0206/E-0228 |

**缺静态**：无新增（深层静态件 codec/keyfold 已由消费刀转录落码；FUN_6f30e610 深语义归 BN/对局域；0x13 构建侧命名源沿留——均他域）。
**需运行期**（他机/用户配合）：DACL 实际生效面、闸失败路实际退出码面、blizzard.ax 缺失/篡改实跑、EvtSched handler 实际分发时序、.pre 缓存命中决策数据面、version.dll 代理双载生命周期、GetModuleFileNameA 截断边角、完整初始化时序；观测级已闭面=E-0201（搜索序）/E-0202（dz_w3_plugin 装载主体）/E-0208（句柄面=四 MPQ）/E-0228（单实例互斥+boot 布防）。

### G2 Storm/MPQ（E-0181/E-0203/E-0043/E-0237 + 支档 E-0098/E-0182/E-0048/E-0093/E-0221/E-0218）

**嵌套挂载：已知写站（静态）vs 实际触发条件**——写站六面静态闭（E-0181：0x7de0=Storm 第二密码表哈希原语、0x2b830=HeapAlloc 旗标域直通、[0x1505771c]=Storm 选项#4 值槽（init 默认 1，268 挂载支 cmovne 派生 +0x14c）、0x22a90=mode 派生开档包装、FILEREC 低区=纯链路、回调对=Storm!295 安装）；实际触发=**E-0203 负证据面**（裸启三跑 fs 逐字节恒等、FileCache/Logs/Save 零动作、句柄面仅四 MPQ）⇒ 裸启不触发；写档本体触发场景（装载/影像等深层）=**需运行期**（进程外不可测面：0x7de0 调用/[0x1505771c] 实放/0x2b830 实参）。*.pre 静态链=门控体主运行段步（E-0039/E-0180⑥），生成触发不在裸启路径。
**路径折叠**：①MPQ 名匹配=0x20940 hash 探查环，MSVCR toupper **字节级大小写折叠、无斜杠折叠**（E-0048 负证据）；②本地盘支=_fullpath 规范化（E-0048/E-0093/E-0218；产品 std::path::absolute 替代差异=沿留）；③intern 域=Storm!590 normalize（toupper+斜杠归一 0x400 缓冲、0x3ff 截停）+哈希核 0x9e3779b9（E-0221④，已落码 E-0328）。**ANSI 非 ASCII 边界=本窗新量化**：四档 (listfile) 18,424 行 byte≥0x80 **零行**——边界未被语料命中，兼容性验证归属不变（需非本安装语料或构造样本）；大小写折叠面=全语料覆盖。回调安装时序静态半边=脚本驱动（PreloadGenStart 装 fn=0x6f1f20d0/PreloadGenClear 清；非 boot 固定序，E-0221②③）。
**压缩面**：分发表 5 对/逆序消费/乒乓（E-0043）；三槽体级转录+落码（E-0182 定名→E-0237 体级：Huffman Faller-Gallager 变体+ADPCM 自有变体+链序=表逆序）；**多法链样本全覆盖**（E-0130 2863 名清单→E-0182 普查六型链构成→E-0237 全量 2862/2863 名、66276/66277 扇区逐字节可读，唯一失败=归档自身缺陷扇区）；**0x100/0x200 分支语料覆盖=本窗新量化**：四档 18,432 在档 block 逐条 flags&0xff00 仅 {0x0000:7482, 0x0200:10950}——**0x100 全档零块**（机械定案）、0x0400..0x1f00 族位零块、58 单块单元全落 0x200 族；0x10/0x20=stored 扇区首字节非标记（E-0237④）。
**缺静态**：E-0221 未决3 PreloadGenEnd 落盘格式（FUN_6f154d2d 支）=TR-STORM 面待证（本窗不扩）；E-0043 未决⑤ 0x100 可验证样本来源（非本安装语料/构造实验）；E-0237 未决 1/2/3/5（quick-link 加速、ADPCM 特码 0x82/3..0xff 业务用途〔语料零出现〕、非终止 zlib 级、0x04 位）。
**需运行期**：嵌套挂载写方实放、.pre 生成场景、回调安装实际触发时序。

### G3 偏好系统（E-0161/E-0204/E-0289/E-0184 + 支档 E-0032/E-0036/E-0038/E-0120/E-0127）

**静态已闭**：79 项表 0x6f950dc8 + 读/装载/写/应用四链（E-0032/E-0036）；缓存 TSHashTable 双实例布局+扩容+vt 槽体+拆除带（E-0161/E-0184）；FUN_6f023cc0=注册表直读旁路（唯一 caller=首配播种体 FUN_6f02c060，触发链 GameMain 门控→0x27e20；0x10de 显卡特判+质量表内容，E-0161/E-0184）；hive/键路径=HKCU 主+读失败 HKLM 回落、前缀 `Software\Blizzard Entertainment\Warcraft III\`+子键（E-0038/E-0161③）；字符串型应用=return 0 空桩（E-0184⑥）；应用分发逐 id（E-0127；Options 编辑即运行期应用 case6/7/8/9/0xb/0xc/0xe=E-0289 增补二）；初值装载主体 FUN_6f295030 逐 id（E-0289⑤，消费已落 apply_options_prefs_init）；**选项确认边**=OK(FUN_6f2982c0)→FUN_6f29b260 灌缓存→FUN_6f025550(0x50) 写全集、不拆除单例；Cancel(FUN_6f295c20)=重读回滚（写集⊆回滚集）；ESC=Cancel 同体（E-0120②/E-0121）；FUN_6f38e650 触发=OptionsPanel tab case4（E-0192 交叉闭合）。
**本窗新增闭=退出持久化静态边**（零桥普查，见下节）：**关机序列 FUN_6f027660（GameMain 成功尾 0x2984a+门控失败路 0x2805c）零保存调用——成功退出不持久化偏好**；全量保存 FUN_6f029280 唯一调用站=0x6f02779f ∈ boot 布防 EvtSched handler FUN_6f027700 尾部（无分支守卫；分发条件=运行期沿留）。
**需运行期**：注册表实际 I/O 的 OK 路落盘往返（真机须用户手动配合，验收档真机项 4）、退出路径是否经 FUN_6f027700 分发（E-0228 armed 未分发×E-0204 零写入=观测窗内未发生）、E-0161 未决①②③⑤⑥（vt0 双体/桶分配器内部/摊还语义/硬件探测族逐项——低优沿留）。

## 二、本窗新增取证（零桥机械普查两则）

### 探针 A：save-edge callers（E-0204 增补）

- `evidence/parsers/probe_e0204_saveedge_callers.py` sha256 `6eabbb51dfba67d62e510ae3f0b7bf89f1ec9daceb58198a12219e860f192e3e` → `evidence/summaries/e0204-saveedge-callers.txt` sha256 `f4fed46e7a11c30813af20a55b16251cef439ba058494e6375cf8098599eb9ff`（断言 8/8，双跑同哈希）。subject=Game.dll e04d1716…（探针内置断言）。
- 方法=.text（rva 0x1000 size 0x94ce9a）全量 E8/E9 rel32 单趟+imm32 绝对引用；宿主归类只用库内已登记函数范围，区间外如实报 VA。
- 关键测得：0x6f029280 调用站恰 1（0x6f2779f call）；0x6f29b260 调用站恰 1（0x6f2982d9 ∈ OK 体）；0x6f025550 站={0x25593 自递归, 0x29289, 0x29b620}；0x6f027660 站={0x2805c, 0x2984a}；0x6f023c60 站={0x27665 call, 0x2928e jmp}；imm32 全零（无函数指针化保存入口）。FUN_6f027700 宿主定界=CC 带 0x27700..0x277ab，尾块字节+jcc 站位原样在摘要；尾块读法=汇合点 0x2778b 后四连调用无条件（0x6f04f010/0x6f04f080/0x6f09ef10/0x6f029280）→return 1。
- **写码窗可用输入与预期**：产品化偏好持久化时可立契约「保存触发={显式确认路径, 超时上下文分发路径}；退出收尾不保存」；OK 链写序=灌缓存→selector 0x50 递归写；保存+拆除单例的站点序=0x6f029280 内 ensure→写→jmp 拆除。
- 未决/依赖：FUN_6f027700 分发条件（建议探针=FUN_6f0578d0 查询体 callers+键 1 查询站，运行期或后续取证窗）；0x6fbb80d4 语义（写站普查未做，低优）；库外区域宿主归类（消费窗按需）。

### 探针 B：block-flag + listfile 普查（E-0237 增补二 + E-0048 增补）

- `evidence/parsers/probe_e0237_blockflag_census.py` sha256 `7246977c3c08ca137d89f3967a9fa4f93df795515d40ae77b6209c262ef6d350` → `evidence/summaries/e0237-blockflag-census.txt` sha256 `e344b54e1ea30a7814d7fd38aedd6b8e3002eb666d33b7697b243661fdd21a06`（断言 7/7，双跑同哈希）。读机械复用 probe_e0130_mpq_effective.Arch（零新解码）；四档 sha256 逐档在摘要。
- 关键测得：block 在档 18,432 条（war3 10,684/War3x 5,843/War3xLocal 1,135/War3Patch 770）；flags&0xff00 仅 {0x0000:7,482, 0x0200:10,950}；0x100 零块；单块单元 58 全落 0x200；listfile 四档 18,424 行零非 ASCII。
- **写码窗可用输入与预期**：mpq 读侧可维持「0x100 分支显式报错」不改（全档零块=本语料无验证途径）；0x200/标记分发分支为已验证主路径（E-0237 落码）；按名查档非 ASCII 边界无需在产品侧特判（语料零命中，兼容面归属不变）。
- 未决/依赖：非 ASCII 名验证样本（非本安装语料或构造）；0x100 构造实验样本。

## 三、登记面（本窗改动清单）

- 详情档增补：e0204.md（未决② 静态半边闭合）、e0237.md（增补二）、e0048.md（ANSI 普查增补）。
- EVIDENCE.md 索引：E-0048/E-0204/E-0237 增补列 token（≤50 字）。
- matrix.md：行 18（MPQ 双表解密）/行 20（按名查档）/行 31（设置系统）未决列追加。
- P0_EVIDENCE_GAPS.md：2026-12-07 追记节（与装载进度对账窗同日条目并列，互不覆盖）。
- evidence/：parsers 两探针 + summaries 两摘要（新增，无 raw——零桥零 job）。
- E-ID 消费：本窗零新 E-ID、零行为代码（crates/ 零改动）、零 REA job、零 War3.exe 启动/attach。

## 四、验证结果

- `evidence_index_format` 定向套件：见收尾执行记录（多窗口令，全量未跑）。
- 探针确定性：两探针各自双跑同 sha256（A=f4fed46e…b9ff；B=e344b54e…21a06）。
- 未跑全量（多窗口令 2026-12-05）。

## 五、收尾自述

原版零启动、零 attach、零运行期探针、零真机 harness；共享 REA 桥冷未投 job 未冷启；共享会话未触碰；本机不启动 War3.exe 口径遵守（AGENTS.md 现行末条）。
