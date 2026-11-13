# 开发轨道索引（TRACKS）

建档：2026-11-11。性质：**任务状态导航层**——回答「下一步开发什么、在哪条线、被什么挡住」。
不自成验收依据：证据事实以 `docs/EVIDENCE.md` 为准，行为完成度以 `docs/matrix.md` 为准，阶段与目标以 `docs/PROJECT.md` 为准；冲突以三者为准，本文件让位。

主线＝`docs/PROJECT.md` 的 P0-P4 阶段（只引用映射，不复制定义）；支线＝子系统取证/写码轨道。单线深度先例见 `docs/RENDER.md`（渲染线方向档）。

## 用法（窗口 agent 快速路径）

- 写码窗进：`grep -n "可写刀" docs/TRACKS.md` 取候选 → 回对应 `docs/evidence/eXXXX.md` 核状态、未决与认领块 → 开刀。
- 取证窗进：`grep -n "待取证" docs/TRACKS.md` 选子系统面 → 查库（`docs/evidence/` 全文 grep）→ 投 job。
- 初筛规则（机器可复核）：**可写刀** ≈ 索引状态含「闭合/已验证/首版交付」∧ 开发 ∈ {未开发, 部分, 落码待验}；**待取证** ≈ 状态「部分证据」的未决面。注意状态列只描述该条证据自身生命周期——**面级闭合以详情档/matrix 增补为准**（如 E-0143 状态「部分证据」但 S2 前置面已全闭合），故队列以本文件人工判定为准、初筛只做兜底。

## 维护纪律

- 取证窗登记新 E-ID：在对应轨道节「挂号」（范围/队列/认领三处同步）。
- 写码窗收刀：可写刀 → 已落码移行，与 `docs/EVIDENCE.md` 开发列同一动作联动更新。
- 认领行只是导航快照（多窗并行有时效）：**以各证据档认领块与 git log 为准**；轨道认领冲突沿用 E-ID 竞速惯例（先认领/先提交保号、后到让号）。
- 本文件不改证据事实、不承载勘误；轨道归属有出入改本文件，不动证据档。
- 历史条目（建档前）按索引标题归线，未列条目不代表不属于该线；随触及校正。

## 轨道总览

| 轨道 | 主线映射 | 现状一句话（2026-11-11 快照） |
|---|---|---|
| TR-SHELL 启动链（壳） | P1 | 静态面/装载链/门控全落码；壳行为面余运行期取证 |
| TR-STORM MPQ/Storm 资源 | P1 基建 | 查档/解密/装载序产品化；嵌套挂载运行期面沿留；**R1 定案（E-0218）+定位刀已落码 2c88cf7** |
| TR-FDF FrameDef/FDF 体系 | P1 | 解析五面全落码；控件契约与值→字段写面待写码 |
| TR-GLUE 屏幕族 | P1 | 两屏+单人+netsetup+bnet 静态面落码；case 第三刀就绪 |
| TR-WIN 窗口/消息/输入 | P1 | wndproc/泵/观察者/输入门禁全落码；通知槽面待取证 |
| TR-PREFS 偏好/设置 | P1 | 全链落码（读表/应用分发/S0 消费）；运行期缓存面未证 |
| TR-RENDER 渲染线 S* | P1-P2 | S0/S1 已验证；**S2 布局+帧树呈现首刀已落码（E-0216 d8cb673）**；D3D9 后端收口面就绪 |
| TR-FONT 字体线 | P1 | 装载序/消费链落码；**栅格刀已落码（E-0217 ac03c93，fontraster 门）** |
| TR-AUDIO 音频线 | P1-P2 | 查找/播放静态面落码；动态面归资产链联动 |
| TR-ASSET 资产装载链 | P1-P2 | 证据面五刀铺齐+**静态面首刀 E-0157 落码（assetreg.rs）**；余运行期面待取证 |
| TR-SAVE 存档线 | P2 | 读侧全链落码；写侧落盘面待写 |
| TR-NET 客户端联网表面 | P3 | netsetup+bnet 静态面落码；运行期面后置 |
| TR-HARNESS 动态验收 | 横切 | E-0107 首版交付；真机开窗/呈现消费方待接 |

---

## TR-SHELL 启动链（壳→引擎交接）｜P1

范围：E-0001（壳身份）/0033（PE 面）/0034（装载链）/0035（GameMain 入口）/0037（安装根）/0039（门控体+命令行）/0049（外层启动序）/0113（链路级整合测试）/0171（壳残项）/0180（GameMain 静态残项终刀：DACL/Storm 注册段五桩/EvtSched/*.pre/OsTime/语言门/Storm!474）。/0227（Shell 小件：12 处 GetModuleFileNameA 带+FUN_6f156cc0 载体）

- 可写刀：—（**E-0037 安装根写入链已落码 e4edfd8**〔loader.rs「安装根自注册」段：0x2150 双分支全链校验/桩序对合先于 LoadLibraryA@0x2383/串归属三锚/注册表双根归 Storm；未决①-④沿留；2026-11-12 并行窗H〕）。**P4 pack 面预研已交付 docs/P4_PACK_RESEARCH.md（线四 c3e9758，2026-11-12：安装根定位+身份校验+覆盖序读取入口设计；package 分支实现悬置按报告设计走）**
- 待取证（E-0180 已闭合挂号 2026-11-12 取证窗）：壳行为面**运行期项**沿留（第三方 version.dll 副本 vs System32 搜索序胜负、dz_w3_plugin 装载主体、GameMain 返回值退出码运行期）——静态侧 0x2bee0 DACL/Storm 注册段五桩/0x57210 EvtSched/*.pre/OsTime/0x29ab0 语言门/Storm!474 缺省面经 E-0180 闭合（E-0035/E-0039 未决①-⑥+e0037 未决③ 大部分收口，余四沿留见 e0180.md）。（第三方 version.dll 副本 vs System32 搜索序胜负、dz_w3_plugin 装载主体）。静态半边已闭合（**E-0171**：~~0x4469 WinMain 等价~~——=atexit 形适配器、92 调用方全在 init 区，WinMain 等价物=装载桩 0x2280 定案；~~version.dll 静态装载路径~~——=Storm.dll 静态导入 VERSION.dll 环、dz_w3_plugin 原版五模块零静态点；指纹 E-0049/0x46C214 E-0154 已证）。**E-0201/E-0202/E-0208 已闭合挂号（2026-11-12 线二动态取证窗，禁令前合法观测）**：version.dll 搜索序胜负（run1=app 目录代理件静态导入解析胜出+System32 原件并存双载/run2=仅 System32，KnownDLLs 无 version 项）、dz_w3_plugin.dll **裸启即被加载**（预期落空如实登记；War3Plugin 控制台窗属游戏进程；判别=随 app 目录 version.dll 移除而消失，IFEO/AppInit 排除→装载主体=第三方 version.dll 代理链非原版代码域）、0x29ab0 记录源=候选集四档案 MPQ（散文件支排除，档内文件进程外不可分辨）；运行期一次性观测级，详情 docs/evidence/e0201/e0202/e0208.md + evidence/experiments/ 11 件产物
- 已闭合挂号：**E-0227（2026-11-13 静态尾巴班·线G）**：12 处 GetModuleFileNameA=全 Storm.dll 域零桥 12 站归型（崩溃报告/符号栈 5+日志 1+SNet 补丁 2+gamedir 2+未定性 2，互斥名零命中；E-0218 第 13 项=IAT 槽勘正）+FUN_6f156cc0=GetFileTime 时间戳读取器（E-0180 未决③闭）——Shell 小件两面收口，见 e0227.md
- 已落码（消费）：**E-0227 消费刀（2026-11-13 P1 续三班线D 4495487）**——profile.rs 追加 687 行（LayoutDocument/parse_layout 60B 全布局+畸形三态静默丢弃+FUN_6f18bde0 逐句切分+load_gateway_pool 整池释放+encode_gateway_slot 516B+序列化三层〔行尾参数化零 IO〕+FUN_6f156cc0 GetFileTime 消费链模型）；tests/profile_e0227 8/8+profile_e0095 10/10 回归；**语料 sha 差异发现归归属窗**〔E-0025/E-0095 登记 e42d9824 vs 活档实测 912c3451；mpq_e0025 相对路径寻档包根 CWD 语料门 skip 过绿〕；未决①②⑤+FUN_6f2b6d90/Ordinal_569 分支/真 Win32 绑定沿留
- 已落码：E-0033/0034/0035/0039/0113（pe.rs / loader.rs / boot chain 12 链节串测）/0037（安装根写入链，e4edfd8）。
- 认领：P1 前端实装班线四 pack 预研已交付（c3e9758/651f706/81ba92a+收口 6822d70，2026-11-12，快照）。

## TR-STORM MPQ/Storm 资源与装载序｜P1 基建

范围：E-0003/0006/0007/0025/0038/0043/0044/0048/0058/0093/0098/0110/0130（覆盖序清单部分）/0132/0138/0172（装载 flags）/0181（嵌套挂载静态残项）/0182（MPQ 压缩三槽算法体定名+block flags 0x100/0x200 读侧分支）/0218（R1 尾段：相对路径回落定案）。

- 可写刀：空（快照——E-0038 已移已落码）。
- 待取证（**E-0181 已闭合挂号 2026-11-12 取证窗**：0x7de0=哈希原语定谳+勘正 E-0098、0x2b830 flags=HeapAlloc 域、[0x1505771c]=选项#4 值槽、回调带、0x22a90 归属、FILEREC 低区——静态六面收口；嵌套挂载**运行期行为**仍沿留）；~~0x01/0x40/0x80 三槽算法体与 0x100 整档 explode~~（**E-0182** 算法命名与读侧分支面闭合：0x40/0x80=Storm 自有 ADPCM 89 项变体步长表、0x01=静态双表 Huffman、0x100=整档 explode 0x1f400→0x1ae0、≥0x200=marker 经 0x15bf0——三槽仍零样本不落解码器，E-0043 口径不变）；~~med/low 0x26/0x27 返回来源~~（**E-0172** 定案：0x26=bnupdate 更新器启动全成退场换档/0x27=失败支——Prepatch.lst 处理器四返回两值化；E-0044 未决⑥ Storm#263 mode 唯一 setter 同刀收口）。**E-0203 已闭合挂号（2026-11-12 线二动态取证窗，禁令前合法观测）**：嵌套挂载运行期写方=裸启零文件面负证据（副本全量 SHA-256 动前动后恒等×3 跑+FileCache/Logs/Save 不产生+句柄面仅四档案 MPQ）；内部写方（0x7de0/[0x1505771c]/0x2b830）进程内存态进程外不可测=未决沿留（手段建议见 e0205-0207 阻塞报告）；详情 docs/evidence/e0203.md。**E-0218 已闭合挂号（2026-11-12 取证窗·主菜单预览包班）**：R1 尾段定案——GMFA 权威调用点 13 站（EXTERNAL:0x61 xrefs）+gamedir 三体（FUN_1501f2f0 相对解析懒重建/FUN_15022460 临界段版/FUN_150236c0=Storm!270 前段·空串清缓存）；**-datadir 缺省→空基路径→相对名回落=宿主 exe 目录+尾反斜杠（0x104/_fullpath）——定位序 L3 解锁（P4_PACK_RESEARCH R1/E-0037③/E-0039⑥/E-0044⑥ 同指收口）；勘误 E-0180 事实⑨「12 引用点」清单作废（立即数扫描假阳性）**；详情 docs/evidence/e0218.md。**E-0218 定位刀已落码 2c88cf7（2026-11-12 写码窗A）：loader/installroot.rs（exe 目录回落〔E-0218 定案形〕+注册表注入分支〔设计推断如实标注〕+七件流式 SHA-256 校验〔锚值对齐库内已钉值〕+四档开链 key 0/1/3/8 flags 2/2/2/6+错误面码 3/0x104 接口）+prefs/win32_registry.rs 真后端（HKCU→HKLM 回落，win32 门）；9 测绿含真语料全链；C1-C5 未决见 e0218.md 消费注记**。**E-0221 已闭合挂号（2026-11-13 P0 限跑班·线二）**：回调对安装面=**Storm!295=安装导出**（0x15023690 stdcall(fn,cookie) 双 store；勘正 E-0181 fact④「0x23697=消费站」读法；287=七参转发体另体沿留）+Game.dll 四站（JASS native **PreloadGenStart 装 fn=0x6f1f20d0/PreloadGenClear 清 (0,0)**=脚本驱动非 boot 固定序/FUN_6f200d30 装 FUN_6f209df0〔零引用死体候选〕/FUN_6f205050 装载期清）+handler=CPreloadManager::AddRequest（PreloadRequest 入队）——E-0093/E-0181「回调安装时序」静态半边收口；并入件=Ordinal_590=Storm!590（0x1503aad0 normalize→哈希核 0x1503ba80 0x9e3779b9，位精确转录沿留）+33 型走查哈希级折叠（后两件归 TR-FDF 面记账）
- 已落码：E-0038（storm.rs registry 静态契约：303/304 双跳转表+十 case 全局映射+flags 位表+四助手+八包装+Game.dll 调用面，并行窗SR 2026-11-12）/0043/0044/0048/0093（mpq::lookup 四层）/0138（loadsrc 三支）；E-0098 契约闭合、写侧面经 E-0110 消费。
- 认领：空（快照）。

## TR-FDF FrameDef/FDF 解析与应用体系｜P1

范围：E-0007/0010/0014/0016/0019/0023/0024/0027/0030/0041/0042/0050/0052/0053/0054/0062/0065/0066/0069/0070/0071/0073/0079/0083/0085/0086/0088/0091/0097/0100/0103/0108/0111（String/修饰文法）/0116（定义树）/0163（残面收口）/0168（文本链残项）/0173（GLUE 变体消费）。/0225（FDF 工厂机制面终刀）

- 可写刀：**E-0017 CFrame 基族契约（契约闭合∧未开发，写码刀就绪）**——构造/析构带 ret+CC 十体+层级链 TRefCnt→CObserver→CLayer→CFrame+INI 读侧两跳分派+第三装载入口 6f2f0860+CBattleNetGateways=0x28B 状态对象存 CMainMenu+0x4a0（E-0060 未决①闭合定名；F2+U 双刀互补，e0017.md）；残沿（+0x148/154 链表消费方/Storm provider 表/flags bit7/通知 fade/blob 计数位）为增补面不阻塞起步。——另随触及校正：E-0108 控件族已落码 4cc82f9；E-0062 语句派发已落码 29b3ef9；值→帧对象字段写面已落码 f076ba4 fdf::fields（并行窗T）；**E-0086④⑤ 解析器前端切换已落码 7b7ca3a fdf::frontend（DFA 前端层 65/66 档 token 流全等+E-0010 计数锚同值；类 0/1 过滤面仅证据闭合面——未决⑤原版机制未证沿留；未决④=E-0011 计名口径与过滤无涉勘正，2026-11-12 并行窗O）**。——**E-0070 槽55 助手族+覆写位（E-0163 收口后契约闭合∧未开发=新增可写刀，编排窗 2026-11-12 挂号回填；P1 前端实装班线一认领中，见 e0070.md 尾认领块）**。——**收刀移行（P1 前端实装班线一，2026-11-12）：E-0017 已落码 b612587（fdf::cframe 运行期对象族：FrameArena/SetParent 全序/SetAlpha 传播/定义树挂接/查子帧原语/CBattleNetGateways 状态对象）/E-0070 已落码 dd96b89（fdf::slot55 绑定机制：三屏 BindRow 静态表+bind 执行器+皮肤装载），写码队列暂空**
- 待取证：E-0017 残沿（F2 增补 2026-11-12 后收窄：CFrame +0x148/+0x154 与 CLayer+0x78 链表消费方、Storm provider 表、flags bit7、通知/fade 面、blob 计数位——见 e0017.md 未决清单；①③④已闭合/②勘误定案）；E-0163 沿留（FUN_6f0cc610 体/步进器内层三体/Ordinal_590 寄存器形/前置区八 dword/0x6f95cbf0 相邻对象——增补面）。——E-0070 残面已由 **E-0163**（取证窗D 2026-11-12：七未决全处置——①步进器体定案+勘误/③勘误/⑤⑥收口+定性精化二则/②④⑦引用闭合，2 job 14 调用+探针 47/47）收口，本行 E-0070 待取证项退役；**E-0070 面契约闭合∧未开发=新增可写刀候选**（覆写位+助手族+剩余位全谱，挂号回填归编排窗）。**E-0173 已闭合挂号（2026-11-12 窗丙）**：GLUE 变体注册消费路径定案（装载点 FUN_6f0280e0→注册器 FUN_6f066bb0→派生表 7 条 GetOrAdd；主表 miss→派生兜底→基型工厂建帧+位 0x2 装 Glue 工厂@IFD+0x100——E-0065⑦ 之解；E-0166 未决⑤ 顺带收口）；**E-0168 已闭合挂号（2026-11-12 窗戊）**：E-0111 残项四处收口（0x1dd UseString 唯一消费体+层级 scope 查找/|c alpha 汇编无重放/引擎位1=顶点终化延迟位/% 动词 caller 静态面+CTextFrame 创建包装 FUN_6f0a9560），沿留五项见 e0168.md。
- 已闭合挂号：**E-0225（2026-11-13 静态尾巴班·线E）**：FDF 工厂机制面七面收口——工厂被调（E8 全 .text 零直调+主表 dword 引用+FUN_6f078a00 槽读通道）/IFD→包装桥接（读方唯一 FUN_6f090750 四 caller+DAT_6fb66230 39 槽全景，真无默认包装=BASE/CONTROL/SIMPLEMESSAGEFRAME）/+0x48 掩码 33 型全表（FUN_6f06aef0=名查节点非初始化方）/兜底表=不存在（读侧恒短路）/数组2·3·4 消费方（valB=可重复旗标/valC=死列）/bit==32=位 0 别名；闭 E-0173 未决①后半/E-0052②/E-0059⑥/E-0066②/E-0085 栈副本；勘误候选六条归归属窗，未决六项见档
- 已落码（消费）：**E-0225 消费刀（2026-11-13 P1 续三班线C 6b1ee54）**——fdf::registry 追加段（33 型掩码全表 raw 字面合成+两表 39 槽+兜底读侧活字节短路序+AttrRowCopy 守卫+位 0 别名+桥接三通道）+frametype 槽读通道+tests/fdf_factory_e0225 11/11（全套 1006 绿白名单外零红）；消费新发现三则归归属窗（摘要掩码六行转写偏差〔BACKDROP 漏 MODEL 位 0x80000+SIMPLE 五行自相矛盾〕/MENU 装配活档槽 20/BUTTON 自槽位相容门=假=新沿留⑦）；沿留七项见 registry.rs 段注
- 已落码：E-0023/0030/0041/0065（framedef 三层）/0073（属性注册表）/0079/0088（apply）/0091（dfa）/0097（value）/0103（值读法表）/0116/0062（native 语句派发）/0108（controls 静态面）/0085+0100（值→帧字段写面 fdf::fields，f076ba4）。/0086④⑤（解析器前端切换 fdf::frontend，7b7ca3a）
- 认领：P1 前端实装班线一 E-0017+E-0070 已落码收班（b612587/dd96b89+收口注记 b654fab，2026-11-12，快照）。

## TR-GLUE 屏幕族（页面/事件/case）｜P1

范围：E-0002/0004/0004b/0008/0013/0015/0020/0059/0060/0063/0064/0084/0089/0090/0101/0102/0109/0114/0118/0120/0121/0122/0123/0125/0126/0136/0144/0145/0148/0153/0162/0164/0165/0166/0167/0170/0177/0178/0179（relaunch 写方终裁）/0190（BNet 门+loadfile 暂存定案）/0191（战役装载体逐段+任务型枚举）/0192（对局内选项三 Panel 45 case+状态机+回发全集）/0193（载入保存屏残项）/0194（结算屏 case0xe）/0195（队伍颜色残项）/0196（GOM 残项）/0197（通用对话框残项）/0198（Glue 控件残项）/0185（G1 增补件）/0186（GL 上传残项）/0187（词法过滤定案）/0188（文本链机械终刀）/0189（G2/相机残项）/0183（FDF 闭包残项）/0199（Bnet 结构半边）/0200（网络房间清单半边）。

- 可写刀：—（E-0101 起源链已落码，TR-GLUE 写码队列暂空）。**P1 前端实装班线一运行期四刀已落码（2026-11-12）：CGlueMgr/SetScreen 运行期 45a7abb（screenmgr.rs：工厂链/延迟切屏闭环/首批四屏）+控件运行体 bfcfb79（ctrlrt.rs：域A/域B 四原语/槽60/61/66/67）+事件链运行期 618a323（evtrt.rs：注册→fire→观察者→屏槽3 case 分发→切屏/偏好动作）+主菜单链整合 1a699c4（真档 headless 全链对拍 6/6 绿）**。
- 待取证：E-0002 主菜单子系统清单余面（relaunch +0x16c 写方经 **E-0162**〔51757a5，取证窗丙〕收窄至 BattleNetPatchDialog 帧+mode1·mode3 语义域；**E-0164**〔取证窗E〕再收窄——CDialog 基类 0x16cB 定界 ⇒ +0x16c=派生类首字段域，19 构造包装 callers 全表+分配在构建器层实证，BattleNetPatchDialog 逐体归属沿留）。已闭合挂号：**E-0162**——Title 事件 1 触发链定案（CTitle ctor 双键注册对+fire 带，勘误 e0126 槽号笔误）/SS case0xc=CEventTimer 布防回投（类定案）/E-0060 this[0x128] 经 E-0017 定名 CBattleNetGateways 交叉闭合补登；沿留五项经 **E-0164**（取证窗E）终刀：①安装点+15 键环闭合（CInputObserver 单例+十三连装+glue 输入面初始化宿主）、②EvtTimer 泵链三层完全闭合（主泵 FUN_6f0603b0 出锁直调）、④BN 更新层双体闭合（状态码分发器+升级落盘请求）、⑤CEventTimer vtable 全析构族闭合——③收窄见上；沿留四项（回调寄存器链垫片/就绪数组消费方/逐体归属/FUN_6f055c90 体）见 e0164.md。**本班新增已闭合挂号（2026-11-12 并行取证班）**：**E-0165**（存档飞屏 CGameSaveSplashDialog 全链〔RTTI/对局内 UI 工厂注册表 39 项/纯被动 OK-Cancel〕+CLoading 槽55 残段〔13 绑定对表+CLoadingPlayerSlot 数组带全链〕，沿留六项见档）；**E-0166**（槽55 字段级对表三屏 63 三元组「按钮名→字段→FDF 帧」+版本戳定案+三屏 FDF 生效档勘正 War3xLocal——E-0064 未决③⑦闭合，沿留六项见档）；**E-0167**（选项菜单三 tab 切换序全解+CEscMenu 五类 RTTI/case 表+ESC 0x200 三段接线+COptionsConfirmDialog 倒计时——matrix 选项菜单行两未决收口，沿留六项=三 Panel 46 case 体/MainPanel 状态名等）；**E-0170**（E-0162 五项净增量：建柄-到期回投全闭环/CEventTimer vtable 2 槽/BattleNetPatchDialog 双 vtable+确认 fire 面/键域全集——与 E-0164 互补，勘误四则）。余沿留：SS case0xe 触发源（E-0126 未决④）。**班五新增已闭合挂号（2026-11-12）**：E-0177（游戏结束菜单——GOM=对局内 CGameUI 模态控制器〔E-0084/89 定性勘误〕+对局结束链路 asm 定案〔Quit→SetScreen(0xc)=ScoreScreenFrame〕+GRD slot3 本类分发器/FDF 四绑定/帧显隐极性定案 vt+0xd4=显·0xd0=隐）；E-0178（通用对话框脚本域——CDialogWar3 装配函数族+两层包装接线〔FUN_6f04d0a0=通用哈希表构造器〕+CAgent 24 槽逐槽+网络命令分发序〔命令泵 FUN_6f3086a0→0x6f2fa030/110→观察者 fire〕+59 槽族同基类判等〔CDialog 基表 0x6f95b71c〕）；E-0179（relaunch +0x16c 写方终裁：ctor 0x6f2a6db0 定名+写站分族+mode1/2/3 静态零直写=运行期赋值——matrix 行29 静态面闭合；窗壬中断编排窗接手）。 +**E-0215 已收口挂号（2026-11-12 P0 跑完班）**：宿主 38 站落名至可证上限（CChatEditBar/CMultiBoard 域/游戏类型构造带/四屏簇体域/控件族带=虚表体合法带级）+ChatPanel 24 形状行闭合至四语义族+aga+/lga+=agile 类层级标记定谳（E-0197 勘误）
- 已落码：E-0089（对话框族）/0090（五面）/0136（events 全表）/0144+0148（cases 一二刀）/0145+0153（netsetup+bnet 静态面）/E-0123 同号刀（四屏 51 case，068a156）/E-0158（LMJoin+Chatroom 33 case，cases 第四刀）/**E-0126 同号刀（VR/LS/SS/Title 四屏 36 事件+Title 槽3 集 NoSwitch 收口，cases 第五刀，2026-11-12 并行窗K）**/**E-0101（glue::evtchain 起源链产品化：注册三步链+fire 守卫+槽7/槽66 模型+CControl 八槽活档直读，2026-11-12 并行窗L）**。/**线三消费刀（2026-11-12，基 1bfeeae，写码窗零新取证）：E-0192/E-0167 消费=cases 第十二面（对局内 ESC 三 Panel 45 case+MainPanel +0x168 状态机 FDF 实名域+OptionsPanel 四 tab 名域，7 测试）／E-0118① 消费=bnet ChatPanel 67 路深语义名表（43 具名/24 形状级，3 测试）／E-0109⑥+E-0200 消费=netglue 第十三面（GS/TGS case 槽逐语义+三全谱 RTTI 名表，3 测试）／E-0188⑤ 消费=builders 追加段（CTextFrame 42 站→38 宿主逐屏落名+零桥 42 站 E8 回验，4 测试）／E-0197④ 消费=dialog 第十四面（JASS 码域+签名串↔common.j 三向对合，5 测试）；EVIDENCE 开发列+五档尾注记联动**。**P1 continuation shift line-three screen-extension + audio-wiring knife landed 138a383 (2026-11-13): screenmgr support face 4→13 screens〔Skirmish/CustomCampaign/Campaign/LMCreate/LMJoin/GameChatroom/ViewReplay/LoadSaved/ScoreScreen, per-screen following the E-0123/E-0125/E-0126 case tables; screens without case tables still explicitly UnimplementedScreen〕+ exit semantics (leave-flag tiers / mode global write sites / Cancel direct switch / SS 0x11 sentinel; exit-route target = field-driven, runtime values not guessed) + GlueMgr::set_screen_with_audio transition wiring (E-0029×E-0129; timing assumptions noted in doc, audio.rs zero changes); tests/screenmgr_ext_e0008 9/9; remaining open = slot21 cancel family / dialog equipping-chain case-body semantics + E-0166 ⑥ errata candidate goes to owner window**。**视觉闭合班线D 主菜单预览整合刀 93b4f51（2026-11-13）：menu_preview 运行期三件接线——13 屏 SetScreen 图〔UnimplementedScreen/FRAMEDEF-MISSING 显式行】+键盘导航四键面〔E-0094 面 winit 喂入〕+音频过渡统一入口〔set_screen_with_audio，null/recording 后端〕；preview_runtime_e0008_e0094 5/5+headless/在窗双冒烟过；**消费面发现=screenmgr 工厂链屏根名登记缺位**〔build_screen 屏根帧名未入名字注册表→FDF 锚定屏根名解不出呈现空 quads；bin 侧 register_child_name 补承载，修复归 screenmgr 归属窗=新未决项〕；沿留=route_case DirectSwitch 音频序/文本发射接通〔线E-1 API 就绪〕/真设备音频归 TR-HARNESS**。**续三班线B 屏根名登记缺位修复刀（dce7d48，2026-11-13）：build_screen 屏根名库内建入（E-0166⑤ FUN_6f09fee0 建入端锚+FrameArena::register_child_name 既有原语；bin 补登记收编幂等无害）**——视觉班线D 发现项收口，FDF 锚定屏根名帧可解析出 quad〔真档链两形态对拍〕；DirectSwitch 音频序盘点=锚不闭合维持现状（E-0126⑥ FUN_6f76ecd0 与 leave_screen 建模源非同址未证等价）；screenmgr_ext_e0008 11/11+preview_runtime 5/5；沿留=FUN_6f76ecd0 逐体/VR case1 音频步/director 通道形态**
- **2026-11-13 E-0177 消费刀：`glue::gameover` 新模块**——CGameOverMenu 11 槽/ctor 注册对/字段面 + 三 case 去向（case0 未分胜负→离场·`+0x10==0`→模态回退·`+0x10!=0`→NoAction 如实登记）+ 离场链两分叉（0x40090081 注销→glue 复位→CScreenFrame 显→SetScreen(0xc) 或 SS 族 0x11 哨兵）+ 录像路六步（DirectSetScreen 实参未录/CGameUI 域四体不透明）+ GRD 四绑定/三接线/文案变体四档/高度公式/帧显隐极性；交叉消费 dialog/hudframes/gameui 不复制静态事实；tests/gameover_e0177 9/9+lib 9/9，全量 872 过/3 挂（render_e0135×3 环境白名单）；沿留=case2 投递方（E-0177 未决①）只建模接收侧。**E-0196 消费续刀（2026-11-13 同窗）**：五内层体锚+调用形（`inner`）、锚绑定同原语两站（GRD 槽55 `(4,+0xb4,0.108)` / 显示装配 `(8,+0x428,0.1625)`）、结果码 160B 单调转发壳（源与 `fdf::slot55` 同址跨模块断言）、查询核 1482B（壳/前置）、文案双参站内联 Ordinal_578（两键各绑 xref 站）——**E-0177 未决④⑤⑥ 收口，③ 收窄至源体返回域**；tests/gameover_e0177 10/10+lib 13/13。**E-0194 消费续刀（2026-11-13）**：SS case0xe 触发源五常量（`ScoreScreenTeamColorButton`@0x6f985afc→direct evt 0xe→+0x27c，与槽55 表跨表断言）+ 拆除族四内层体（66/188/297/964B，含 +0x20c 表/vt+0xf4/调用方 +0x184）+ 12/5/4 同值域（`SS_PLAYER_ROW_LIMIT=12`）——**E-0126 未决③④ 的消费侧闭合**（收口注记归 E-0126 归属窗）；glue_cases_e0144 23/23。
- 认领：P1 前端实装班线一运行期四刀已落码收班（45a7abb/bfcfb79/618a323/1a699c4+勘修 dc083d29，2026-11-12，快照）。

- **2026-11-13 深夜消费写码班（E-0206/E-0228 消费刀）：`glue::evtctx` 新模块**——AUEvtContext 注册表静态契约产品化（targets 锚族/桶选-走查-查询状态门-状态机-清链归还-调度泵模型五件/ARM_SITES 四行布防站表/菜单态观测锚）+ tests/evtctx_e0206.rs 8 集成活档锚（哈希门/名签串/boot 布防 rel32/thunk 转移窗/互斥门 asm/disp32 站锚/.data 零页双态/22 站带计数）+ lib 8 单测；验证=隔离 target（-j 2 LNK1104 防噪）evtctx 8/8+lib 98/98+全量 **1000 过/3 挂**（render_e0135×3 既有白名单；修复前基线 999/4 已收 lookup_notify 缺陷）。未决沿承六项（布防实参语义/真体/分发体/key2-3 站/1→2 写方/TLS13 武装触发）不猜。
## TR-WIN 窗口/消息/观察者/输入｜P1

范围：E-0068/0072/0074/0078/0087/0094/0099/0104/0133/0137/0141/0146/0169。

- 可写刀：—（E-0094 余面已落码〔glue::hostface 窗L + window::dispatch 窗J 双刀〕，TR-WIN 写码队列暂空）。
- 待取证：~~E-0074 通知槽 60/61~~（**E-0169 收口，2026-11-12 窗己**：未决②-⑤全闭合——域A/域B 逐位表（bit0-6 锚定/域B 八位+粘滞字）/四原语对（新锚域B 清除器 FUN_6f0bf320）/槽66=可见性传播·槽67=焦点位传播器/次表薄件=CSimpleTexture::SetTexture（+0x88=纹理参数）/+0x224·+0x228=槽72 行帧数组构建体；新未决五项见 e0169.md，含粘滞字写方/四新类别键 0x40090067/68·0x400e0064/65 注册面）；E-0104 未决①外框帧值/填充界写方（归 harness 联动）。
- 已落码：E-0078（窗口契约）/0099（wndproc）/0104（pump）/0133+0141（observer 布局级+未决收口）/0137（泵面残项）/0146（input 门禁面）/**E-0094 余面（glue::hostface 消息宿主面：槽3 基线转发/广播三族 31-33/上冒对 34-35/槽9 面/槽19 命中 walker/具名模板装载路径/槽14 覆写三例+CGlueMgr 活档直读，2026-11-12 并行窗L〔E-0101 同窗二连刀〕）**。/**E-0094 投递链残面（window::dispatch：广播守卫族 31-33 逐槽体〔+0x30/+0x34/+0x2c 三守卫+接管者 DAT_6fbb9d8c〕/上冒对 34-35/当前屏对 27-28-29/TAB 双链体级〔FUN_6f14bca0 列表步+d190 兄弟序+f1d0 转发全体、方向探针 sel 实参勘精三则〕/帧族槽 7-19-22-23 语义锚/槽14 覆写三例〔与 glue::hostface 双模块并存、共面互证〕，b6ea9cb，2026-11-12 并行窗J）**。/**E-0094 三承载互补段（glue::evtchain 追加 +230：xref 统计组四计数〔槽4 157/槽5 1272/槽14 数据 87+代码 3/CD50 四站〕/槽14-24 别名 thunk 字节形态〔10 标准形 9B+槽17 DAT_6fbb9d84 重定向 19B〕/层拆解链尾段锚〔全局释放四联+拆解事件键 0x40070064〕/未决⑤收口〔槽19 实参=事件结构非 LPMSG 定案〕/未决④收口〔第二泵外框 FUN_6f1532b0+填充界唯一写点 FUN_6f153651 无静态引用沿留〕+跨模块互证 7 测；与 hostface/dispatch 三承载并存、anchors_cross_module_identity 钉合，2026-11-12 并行窗W2，编排窗撞面裁决互补保留）**/**P1 continuation shift line-four keyboard-navigation/focus runtime knife landed 9206771 (2026-11-13): evtrt appended tab_key (focus gate → modifier-key routing VK 0x11/0x10/0x12→GetKeyState, E-0117 → dual-chain stepping read-only consumption dispatch::sibling_walk/list_focus_step → slot67 focus propagation, E-0169⑤)/return_key+space_key (activation gate flags 0x40 + type set → slot7 → press→release→click → fire → screen slot3)/escape_key (E-0167⑥ glue-screen segment: Options=Cancel same body + MainMenu slot21 four-way)/key_face + ctrlrt key_activate; host/OS readings all explicit inputs, no impersonation; tests/ctrlrt_kbdnav_e0094 14/14; remaining open ①-⑤ (PostMessageA 0x28 receiver side / list-step walking-frame focus-linkage host / Space keydown upstream / ESC dispatcher-gate host readings / slot21 branch input) in e0094.md tail**
- 认领：空（快照；E-0094 余面已落码）。

## TR-PREFS 偏好/设置｜P1

范围：E-0005/0009/0028/0032/0036/0127/0131/0161/0184（偏好残项终刀：vt+4 本体/桶分配器/拆除带/探测族/质量表/单例/恒0/getter）。/0227（Profile 面收尾）

- 可写刀：—（消费面已随 E-0131 S0 落码）。
- 待取证：—（**E-0184 已闭合挂号 2026-11-12 取证窗**：E-0161 未决①②④⑤+E-0127 未决①②③+E-0032 未决⑤ 全收口，沿留 vt0 双体/型1 直通见档；缓存桶布局与扩容+FUN_6f023cc0 已闭合 **E-0161**〔4fe5fcb+3ab3758，取证窗乙：TSHashTable<PrefString/PrefValue> 双缓存+惰性 4 桶+摊还扩容 mask×2+2 上限 0x2000、FUN_6f023cc0=注册表直读旁路+FUN_6f02c060 硬件探测播种体、hive/根前缀经 E-0038 交叉闭合〕；沿留六项见 e0161.md，运行期面后置）。**E-0204 已闭合挂号（2026-11-12 线二动态取证窗，禁令前合法观测）**：注册表实际 I/O 运行期观测——裸启 HKCU 偏好树零写入×2 跑（开放观察答案=负）；InstallPath/GamePath 壳自注册运行期证实=每次启动重写、落 HKLM（32 位进程 WOW64 重定向 WOW6432Node，值=各自 exe 目录/完整路径）；详情 docs/evidence/e0204.md
- 已闭合挂号：**E-0227 Profile 半（2026-11-13 静态尾巴班·线G）**：SECTION/KEYVALUE 全布局（键节点 +0x18 首值内联）/畸形行三态静默丢弃/AUGATEWAY 语料侧（bnserver war3.mpq 锚）/持久化写侧大半（内存 API 12 站+序列化链三层，落盘原语沿留）/网关迭代无硬编码上界+异常=整池释放——闭 E-0095 五未决，勘误候选 E-0095×3 归属窗，未决八项见档
- 已落码：E-0028（79 项静态表）/0036/0127（应用分发）/0131（S0 偏好→窗口参数）。**P1 线一⑤运行期接入已落码 618a323（evtrt 消费应用分发产品面：OK 写+逐 id 应用+清 SUSPEND/Cancel 条件重读回滚，2026-11-12；prefs.rs 零改动）**。
- 认领：P1 前端实装班线一⑤ E-0127 运行期接入已落码收班（618a323，2026-11-12，快照）。

## TR-RENDER 渲染线 S*｜P1-P2（方向档：docs/RENDER.md）

范围：E-0011/0012/0018/0022/0045/0046/0051/0056/0057/0106/0112/0124/0131/0134/0135/0139/0140/0142/0143/0174/0175（G1·gamma 静态残项）/0216（呈现环整面）。/0222（layout supplementary evidence: six-evaluator family + SetPoint writer）/0226（渲染带收尾②③）

- 可写刀：—（**E-0216 帧树呈现刀已落码 d8cb673**〔2026-11-12 写码窗B：render/frameui.rs 槽9 序 DrawList+fdf::layout QuadEval 求值+FramePipeline 多 quad WARP 离屏像素锚（真档 BLP 逐纹素对拍双跑同值）+shell ContentHook 接线；消费新发现=主菜单六 Backdrop 垂直重叠指向 E-0143 新锚五体符号面/E-0140 未决⑤ y 符号空洞、中行/中列单锚帧不可解待新锚取证——补证刀候选；CSimpleTexture 最终 quad 参数（颜色调制/UV 子矩形/边框九宫）=未决消费刀〕，渲染写码队列余=补证/消费刀）。——**P1 前端实装班线二设备层三刀已落码（2026-11-12）：CGxDevice trait+双后端形状 5a0b656（render::device：基/OGL/D3D 三表 45 槽编入+锚七槽 trait 面）+GL 初始态重放 5e9254a（initial_state.rs：E-0022 序转录+§⑨脏队列 flush 接入）+gamma 链 ec70d35（gamma.rs：§⑩ 模型→SetDeviceGammaRamp/SetGammaRamp 双后端落点+重应用四点）**
- 待取证：真机呈现面归 TR-HARNESS；**ADR-0002 修订决策（GL 前提→CGxDevice 主面）归用户**（E-0142 增补明示）；**E-0174/E-0175 已闭合挂号（2026-11-12 窗丁/窗戊）**：G1 七项静态残项收口（帧管线两内层/CreateWindowExA 四窗归属〔含 BlockingWindow+视频首配向导新证〕/D3D vtable 0x6f95d87c 三表对照/0x8350·0xc240 定名/模式缓存零持久化/Gfx* 三键零写入方/FUN_6f153710 逐消息表）+gamma 五项（50 站点归类/pow 指数=gamma+rand 微扰/双布局同偏移/51f0/0x594 位）——余=D3D 45 槽逐槽语义命名（归消费窗）+运行时时序；G1 收尾条目 E-0022/0056/0106：**E-0106 已随 devchain 追加段落码**（§⑨脏队列/§⑩gamma 链/§⑪CGxDevice 基表+OGL 45 槽全量，2026-11-12 并行窗N 续刀）；E-0022/0056 残余随切片消化。
- 已闭合挂号：**E-0226 渲染带半（2026-11-13 静态尾巴班·线F）**：IDirect3DDevice9* 创建写站全集=FUN_6f0ec400 唯一（CreateDevice ppDev=&this+0x584 出参直写+三清零对偶）+四 caller 逐体（ecb40 协同级 Reset/ecc50 渲染目标矩形 getter/ecce0 客户区 getter/eda00 viewport setter）——E-0175 未决②③收口；D3D 45 槽逐槽语义命名仍归消费窗，见 e0226.md
- 已落码：E-0051/0057（BLP 双路解码）/0131（S0）/0135（S1 含 WARP 逐位验证）/**E-0139+E-0142（设备链/D3D 后端收口面产品化 devchain——总装/重启/释放×后端选择器×最近邻匹配×GDI/D3D9 双源枚举×GL 四 needle×模式缓存×清屏色，2026-11-12 并行窗N）**。/**E-0140+E-0143（S2 布局求值族产品化 fdf::layout——九宫求值原语+CLayoutFrame 九槽契约+四分量求值器〔重入环检测/锚点显式值优先/对侧±宽高推导/SetAllPoints 优先级〕+失效环静态语义+E-0116 树端到端，四锚点模板内容物未决②顺手收口，2026-11-12 并行窗A 00a9874）/**E-0106（G1 收尾产品化 devchain 追加段 §⑨⑩⑪——渲染状态脏队列 LIFO flush/五态 apply、gamma 换算链收尾〔公式/双表分工/重应用四点〕、CGxDevice 基表三锚+OGL 派生表 45 槽全量活档互证，2026-11-12 并行窗N 续刀）**/**E-0216（S2 帧树呈现首刀 d8cb673——主菜单预览包关键路径：槽9 序 DrawList+FramePipeline+壳内容钩子，2026-11-12 写码窗B）**/**E-0222（layout supplementary-evidence knife 3c9fd1c, 2026-11-13 P1 continuation shift line one): six-evaluator family exact arithmetic per-body (four sides + middle column 6f0bc9c0 bit4 / middle row 6f0bca40 bit5 = two suspect-template consumers settled) + synthesizer bda10/bd980 three branches + combination face assembly verdict (−w/−h = XORPS 0x6f95a590 sign mask) + SetPoint writer full chain (slot=from, anchor id=to, y zero flip) + 5 direct-call sites = five composite frame classes slot1 overrides (RTTI, adjustment 0xb4); fdf::layout SlotQuadEval canonical engine (QuadEval retained for compatibility, migration goes to presentation consumer window); E-0216 main-menu six Backdrop overlap cause closed = consumer-side from/to slot semantics missing, not a sign flip (unlocking condition for the "middle row/middle column single-anchor frame unsolvable" consumer note holds); evidence 7 jobs + 6 raw + summaries/e0222-solver-precise.txt; tests/layout_e0143 19/19**/**视觉闭合班（2026-11-13）：线C SlotQuadEval 迁移刀 fd4dc62（frameui 切 E-0222 六求值器引擎，E-0216「中行/中列锚不可解帧」解锁生效〔真档 RealmSelectCancelBackdrop from=5/to=3 出 quad〕，frameui_slotquad_e0222 2/2，像素锚零差异；QuadEval 存留 layout_e0143 对照）/线E-2 纹理面刀 ff4fe1c（E-0223②③④⑤ 消费：DrawQuad 调制链+边框九宫双模式发射〔EdgeFile 8 等分条带/分文件象限〕+Tile 平铺倍数+双采样器 CLAMP_TO_EDGE/REPEAT 分流，frameui_texture_e0223 6/6，像素锚零变化；沿留=帧动画推进/frame_alpha 传播链/片元矩阵⑥/像素锚 LINEAR 重制）/**E-0223 取证 c8f359c**（线A：14 槽逐体+调制链+BackgroundSize=边框片元宽高定谳〔非 UV 子矩形〕+九宫双轨+CLAMP_TO_EDGE 活路径；4 job 76 调用+探针 77/77）**
- 认领：P1 前端实装班线二三刀已落码收班（5a0b656/5e9254a/ec70d35+收口注记 7509925，2026-11-12；render/shell.rs 真机接线面已归 P0 班 76b45fb，快照）。

## TR-FONT 字体线｜P1

范围：E-0040/0077/0096/0105/0128/0150/0176（OsGui·IME 残项）/0217（栅格消费尾段）。/0226（字形带收尾②④⑤⑥）

- 可写刀：—（**E-0217 栅格刀已落码 ac03c93**〔2026-11-12 写码窗C：font/raster.rs GlyphCache〔键=(size<<16)|char 命中返 advance 不重栅格〕+FreetypeLibrary/FontFace+layout_line〔对齐三态 this+0x68 证据形/贪心断行〕，fontraster 门（freetype =0.7.2→sys 0.20.1 源码编译 FT 2.13.2，依赖预铺 88bd90cc）；真档 FRIZQT__.TTF 位图 SHA 锚三枚双跑同值；八未决见 e0217.md 消费注记〕）。——随触及校正快照滞后：**E-0150 栅格化器本体已落码 4beef4a**〔font 追加段+fontraster_e0150 六测，FreeType 2 身份锚三方互证，2026-11-11 并行窗F〕。
- 待取证：—（**E-0176 已闭合挂号，2026-11-12 窗己**：OsGui 带 6 函数归属=WorldEdit/TextureUtilities 图标装备族+EditBox IME 槽24/68 逐 WM 表+0x6f153 挂接链四链——E-0128 未决②③④收口；atlas/face 装载体已由 E-0150 收口者以 e0150.md 为准）。 斜体 0x80 写方单点=**E-0220 已闭合挂号（2026-11-13 P0 限跑班·线二）**：+0x70 写站全集（imm 0x80 全映像零站/寄存器形唯一站=FUN_6f0da630 param_10）×全部静态值源枚举（cf310 路径=1.0f/0x6f87 带=0/回授/17e9c0 九位域无 0x80）＝静态无写方（写面机械闭合，E-0188④「值写面」读法勘正；运行期/数据驱动沿留）
- 已闭合挂号：**E-0226 字形带半（2026-11-13 静态尾巴班·线F）**：六主+四辅 abs32 全镜像扫描=静态零载体（封闭孤儿岛死码候选）/FUN_6f05a310 全域 0..0xe 无截断/FUN_6f2b4fd0 宿主=CLoading vftable 槽55+装载进度回调体/五连成员=启动关机两相序体（EvtSched.cpp@0x311/0x32e）——E-0176 未决②④⑤⑥收口，未决七项见档
- 已落码：E-0105（装载序）/0128（字形消费链静态面）/**E-0150（栅格化器本体静态面：FreeType 2 定案+face 装载链+字形缓存容器族产品化，4beef4a）**。/**E-0188⑥+E-0111③④ 消费（线三消费刀 2026-11-12）：font FontFlags 追加段——八名表（0x6f959c98 dump 原序）+两级位重映射链（含 IGNORECOLORCODES→colorDisable/IGNORENEWLINES→newlineDisable 合成位）+斜体 0x80 引擎位写面归属（=fdf::fields 消费域）；零桥表体活档复验 3 测试；斜体 0x80 源侧名/非 glue 链运行期可达=沿留**/**E-0111 consumption · text markup parsing → emission face (56cff7b, 2026-11-13 P1 continuation shift line two): font.rs MarkupParser five-return-code per-code-point state machine (color-set coloring non-char-consuming / reset / line break / || escape literal + base color restart not across lines + malformed |c fallback, ungated) + markup_disables/markup_nowrap two-level bit chain (E-0188⑥ synthetic bits) + unpack_markup_color (alpha constant 1.0) + raster.rs GlyphCache::layout_markup (fontraster gate) + frameui.rs text_markup_quads + GlyphProvider::glyph_quad default method (default None, texture modulation = E-0216 open item ① is not misrepresented); tests/font_markup_e0111 default 12 / fontraster 13 (FRIZQT real-archive crosscheck); remaining open = line height/advance FUN_6f0d0310 body (line_advance explicit input; supplementary-evidence job proposal goes to orchestration arbitration) / quad UV texture assembly = E-0217 open item ① / breakpoint preference FUN_6f0d8e40**/**视觉闭合班（2026-11-13）：线E-1 文本字形发射刀 c8b6b7d（E-0224 全消费：markup_walk 断点原版形〔词首站回退+NOWRAP 0x40 门禁+硬切含首超字符】+顶点色链|rC alpha 恒基色+raster line_metrics〔行高 max/行距 0/首行基线 −行高〕+glyph_uv_e0224 四域对写+glyph_advance+6 索引模板+GlyphEmitSlot+text_markup_quads_e0224 行进缺省接线〔真图集接线归后续刀，glyph_emit_slot 默认 None〕；font_emit_e0224 18/18+font_markup_e0111 13/13；沿留=kerning 对差值〔pair_advance 承载〕/索引模板常量值/CJK 路径）/**E-0224 取证 ea11aae**（线B：发射体 UV/颜色装配+TEXT 帧→字体双对象域+行高行进闭合+断点=无断点表定案；3 job+探针 90/90；勘误候选三项归原档窗）**/**续三班线A 真图集 AtlasProvider+预览出字刀（0984e29，2026-11-13）：font/raster.rs GlyphAtlas shelf 打包器〔命中不重打包/工程胶水声明〕+render/atlas.rs 新模块 AtlasGlyphProvider（glyph_emit_slot 真身=E-0224① UV 四域对写+页索引+轴承几何；fontraster 门；frameui 零改动）+menu_preview TEXT 帧出字接线（E-0224② 参数面→SlotQuadEval 镜像走查→text_markup_quads_e0224→FramePipeline；档头空洞 TODO 解除）；tests/font_atlas_e0224 默认 1/fontraster 7；冒烟 glyph-quads=12 atlas-pages=1；**按钮标签布局机未证=frames_skipped 计数承载**；工程沿留四件=按钮标签布局机/字号装载期写方/JustV 锚/+0x40 右承载**
- 认领：空（快照；取证与落码双刀均已收）。

## TR-AUDIO 音频线｜P1-P2

范围：E-0029/0129（+资产链播放核 E-0151 关联面）。

- 可写刀：—（静态面已落码，动态面待资产链/播放核联动）。
- 待取证：播放核运行期行为（E-0151 沿留：+0x10e 队列生产者、负缓存活插入路径消费端）。
- 已落码：E-0029/0129（查找/播放静态消费面+音量状态机）。**P1 线三②注入接口已落码 c7e2891（audio.rs 追加：AudioBackend trait+null 后端+查找→资产域→播放编排状态机；真档链路对拍 10/10；真设备输出归 TR-HARNESS 后置，2026-11-12）**。。**E-0008 consumption · SetScreen transition audio wiring landed (138a383, 2026-11-13 line three: GlueMgr::set_screen_with_audio = leave-screen stop three-form order → set_screen → enter-screen orchestration Screens::audio_for descriptor slot lookup; audio.rs zero changes; in-transition per-sentence order of the state machine body unevidenced = timing assumptions noted in doc)**
- 认领：P1 前端实装班线三② 已落码收班（c7e2891，2026-11-12，快照）。

## TR-ASSET 资产装载链（精灵/名注册表/播放）｜P1-P2

范围：E-0134/0147/0149/0151/0152/0156/0159/0160（+E-0124 G2 首屏契约互链，G2 门槛判定=满足）。

- 可写刀：—（静态面首刀 E-0157 已落 assetreg.rs；后续刀=运行期行为面，待取证）。
- 待取证：生产者链已闭合（E-0159）；沿留三件已由 **E-0160**〔取证窗T 续刀〕收口：容器=CCampaignListBox 侵入式双链+选择模型〔**+0x1F4=选中项指针，E-0159「队列窥视」定性勘误**〕、mode4 尾段=Mission%d 节循环+扩展名分流、CampaignList 读侧=MPQ 版本化名 CampaignFile_V%d/写侧=存档 Campaigns.w3p 双文件定案；沿留见 e0160.md 未决，运行期面待取证。
- 已落码：E-0134 部分（精灵最小渲染单元经 E-0135 消费）；**E-0157**（E-0147/0149/0151/0152/0156 静态面产品化——`glue` 旁新模块 `assetreg`：注册表面/插入负缓存三层/双池/cinematic 请求链/CStatus 族+字节锚测试 6/6）。/**E-0159**（请求带生产者链产品化 assetreg §⑥——三站消费者/+0x10e 五位点全集/FUN_6f28b160 全字节锚/三源体/case2·case8 读方/GetOrAdd 五核+未决①队列容器 RTTI 链收口〔CListBoxWar3Node/CCampaignListBox/CCampaignListBoxData〕，2026-11-12 并行窗B 改派 bd77cd2）；**E-0160（容器与源档收尾产品化 assetreg §⑦，21c9769 并行窗U 零桥写码刀）**；**P1 线三①运行期对象模型+消费接线已落码 552445f（assetreg §⑧ RegistryHost/负缓存/双池+assetflow 内容源→%s_V%d→war3skins→DecodedSurface；真档回放 9/9，2026-11-12）**
- 认领：窗 Q 资产链连投四刀（E-0147/0149/0151/0152 提交序在案）；窗 M 写码刀 E-0157（2026-11-11 23:07 e0147.md 尾认领）；窗B 改派 E-0159 已落码（bd77cd2，2026-11-12）。**P1 前端实装班线三① 资产链接入已落码收班（552445f，2026-11-12，快照；e0159 运行期实验面归 P0 班）**。现状以 git log 为准。

## TR-SAVE 存档线｜P2

范围：E-0067/0076/0080/0081/0082/0092/0119。

- 可写刀：—（**写侧落盘面已落码 6327223**〔E-0092 写码消费：常量段（C 窗让面保留段收编，让面/仲裁全轨迹见 e0092.md 尾）+编排模型层六件 SessionSeqCounter/WorkerQueue/写分发门序/BlockWriteRelay/失败路径/控制分发；+0x54 宽度张力沿留；未决①-⑥沿留；2026-11-12 并行窗G〕；运行期行为面后置）。
- 待取证：—（AsyncFile 链已定案；运行期行为面后置）。
- 已落码：E-0119（读侧会话+块流+zlib 展开+写读回环）/E-0092（写侧常量+编排模型层，6327223）。**P1 线三③写会话级整合已落码 5886770e（save.rs 追加：WriteSession 编排串接+E-0119 读侧回环逐块对拍+65537 序号回绕跨越验证，2026-11-12）**。
- 认领：P1 前端实装班线三③ 写侧收尾已落码收班（5886770e，2026-11-12，快照）。

## TR-NET 客户端联网表面｜P3

范围：E-0109/0118/0153。

- 可写刀：—（静态面已落码；按 PROJECT 边界客户端完整验收后才动服务端）。
- 待取证：运行期面（通道原语/SLOT 全字段级闭合沿留，见 e0109.md 增补）。
- 已落码：E-0145（netsetup 静态契约）/0153（bnet 静态面）。
- 认领：同 TR-GLUE bnet 注记。

## TR-HARNESS 动态验收 harness｜横切

范围：E-0107（+各线真机面归口：E-0131/0135 真机开窗呈现、E-0104 未决①）。

- 可写刀：—（真机面消费接线已由 2026-11-12 P0 收口班线一子窗交付：S0/S1 真机开窗实跑（Intel Arc/Vulkan，适配器归因实证=E-0131 未决②闭合）+RenderRunner/harness-render 消费方+diff 执行器——见 e0107.md 收口注记与 K2 材料包）。
- 待取证：E-0104 未决①的进程外测量**通道已于 2026-11-12 16:52 按用户令关闭**（AGENTS.md 6f8e224：本机禁启 War3.exe/禁按 PID attach 读内存）；既有一次性观测（禁令前 16:37–16:48 采集，保留入库）=evidence/harness/probes/extmem-e0104-20261112.log（VM_READ 可达〔E-0180 DACL 勘误候选〕+PEB32 walk→Game.dll 运行基址实测+环形记录带 320B/退出对直读）；沿留=环形带解读（需他机/用户配合）。
- 已落码：E-0107 首版交付（场景时间线+recorder+diff 三维指标+真机捕获首跑）/**2026-11-12 真机接线刀：RenderRunner（harness-render feature，零依赖门不变）+shell RunBudget/run_with_mode_budget+render_adapter_probe/shell_window_run/harness_render_runner/harness_differ 四 examples+消费者测试 harness_consumer_e0107 5 测（真捕获消费+对拍执行）**。
- 认领：空（快照；2026-11-12 线一子窗真机接线刀已交付收口，K2 材料包=evidence/harness/k2-20261112.md 交编排窗转用户裁决）。**K2 已裁决（2026-11-12 用户当面）：进入口径标定期**——受控重采（同刷新率+采样节奏钳制）后定帧/PCM 断言；**他机通道暂缺=标定期执行面阻塞**，本机可做部分（协议规格+他机执行包+断言形状草案）已交 evidence/harness/k2-calibration-plan.md；运行期⑤⑥⑦（E-0205/06/07）维持环境阻塞登记。**2026-11-12 深夜续（本机解禁后标定期执行面）**：K2 受控重采矩阵 10 跑全绿+定标数据档 k2-calibration-20261112.md（帧/PCM 哈希受控级不可立定谳/事件精确序列+计数窗口可立/ESC 菜单态 6-6 存活/r3 离群=候选值分歧首证）——**K2 终裁输入齐，归用户**；E-0205 观测级闭合（e0205.md）。 **2026-11-13 P0 限跑班·线一节奏钳制刀（冻结 worktree f340511）认领→交付**：k2-calibration-plan §3.3 授权可先落码项三行落码（帧节奏双案可选模式缺省到达/帧到达+PCM 段边界绝对时标/environment 环境清单，schema 加法扩展既有捕获回读不变；recorder 26 测+war3 harness 129 测+全仓见提交信息）——任务记录 .zcode/plans/plan-p0a-rhythm.md，e0107.md 消费注记；双案对比择一归标定期执行面（他机/本机通道就绪即用）。

---

- **2026-11-13 晚运行期班（E-0228）**：本机运行通道恢复并闭合（用户令：窗口+离屏+多 agent；探针随班恢复）——单实例互斥定谳（双开不可行→多 agent=单实例流水线）；启动配方在档（e0228.md 事实③，-opengl+离屏+最小化/还原激活）；E-0104 环形带 menu 态本机复现（配方验证标志）；E-0206 残洞②静态收口+残洞①菜单态武装观测（key1/2/3）。**装载屏/对局相位观测阻塞于语料**（melee 图或真录像——他机执行包顺带项或用户提供）；K2 帧重采仍归他机（DDA 须窗口可视，与本令不可见纪律互斥）。
- **2026-11-13 深夜二班+禁令（e0206.md 深夜二班增补节）**：禁令前尾刀两项定谳——①**装载相位时序门**（快速激活=窗口类出现即刻 min→restore；此前 9 连失败全=未激活窗口期内装载已跑完，11-12「一发一不发」=激活竞争收窄）；②**-loadfile=WorldEdit test 相位**（DAT_6fbe5250 模式标记+ring tag 0x07 记录+退出对递增+原生图（war3.mpq 档内提取 Battleground）装载链推进至 **CGameUI 构造相位**〔vt 0x6f98c3ec xrefs∈FUN_6f349fa0 E-0162 锚〕）；③装载/CGameUI 相位 **TLS 槽 0/13 恒零**（武装候选收窄至真实对局 lobby→start 或网络会话）。**深夜用户令「war3.exe禁止打开」**：授权收回，终局观测（对局内激活试验/E-0104 满速环绕）归他机执行包（配方已备）。

## TR-BATTLE 对局链（对局 HUD/命令/JASS/地图/镜头/录像）｜P2

建档：2026-11-12 P2 对局链取证班（编排窗认领块 0fbbfaa，E-0209..0214；E-0201..0208 已被 P0 收口班线二预分配占用让号）。取证目录=matrix 第 3 节（对局内）。

范围：E-0209（对局 HUD 帧族 39 类）/E-0210（单位选择与操作命令域）/E-0211（JASS 脚本域）/E-0212（地图装载与 war3map 格式）/E-0213（镜头与游戏状态）/E-0214（录像 .w3g 链，受限）；邻接在库：E-0165/0167/0177/0178/0192/0197/0200。

- 可写刀：—（本班纯取证；P2 写码窗后置）。
- 待取证：—（六面全部挂号收刀；沿留项见各档未决节）。
- 已闭合挂号：**E-0209 已收（2026-11-12 P2 班·面1）**：对局 HUD 帧族 39 类静态面——RTTI 全链（槽数 57+9/59+9/73+9/27~32 四族分层）+对象大小+包装 callers=[] 全员+槽3 四组共享面（新锚 0x6f0bd920 simple 族 19 类=布局矩形事件施加，E-0140 矩形域互证）+12 本类分发器 case 形状全录+20 类 slot55 名锚 133×FDF 互证 133/133+FrameDef 语料 86 档四档生效源（War3xLocal 非 zlib 26 档经 E-0130 explode 配方全解）+39 名↔档映射 39/39；沿留八项见 e0209.md。
- 已闭合挂号：**E-0210 已收（2026-11-12 P2 班·面2）**：单位操作命令域静态链——CNetCommand 70 具体命令码全表（码=对象+8 dword=0xa0000|子码；勘误 E-0178「0xa69」=0x000a0069 转录丢零）+命令泵 FUN_6f3086a0 68 分发分支全表（case→shim→RTTI 类→栈 ctor→读域→fire 尾→dtor；缺席子码退整包；param_2==0 门集）+wire 载荷逐命令布局+读原语定案（FUN_6f04d4f0=read dword）+发送侧 FUN_6f30f1b0 67 体六带+对话框发送链一级入口 0x6f222600+上游链进一层 0x6f30ade0；沿留六项见 e0210.md。
- 已闭合挂号：**E-0213 已收（2026-11-12 P2 班·面5）**：镜头与游戏状态三面——Camera native 注册双带（FUN_6f1e9a50=引擎 fn/FUN_6f6f5d00=VM 名）+CGameUI+0x254 镜头管理器方法族（pan/bounds/field/quickpos/默认镜头表 FUN_6f341350）+平移事件键 0x8026a 驱动（注册对 FUN_6f26de60/分发器 6f26b550/tick 门 6f26b620→FUN_6f27d450 0.5s tween；门 [gs+0x20]==0=暂停冻结静态锚）+暂停命令对 CNetCommandPause/Unpause（码 0xa0001/0xa0002，Ghidra 直名；发送核 FUN_6f27df60/6f3496b0→发送门 FUN_6f30f1b0 67 caller+终局拒发+1024B 预算）+状态域（TLS 玩家表 stride 0x304：+0x278 结果枚举/+0x22bc 暂停旗标/+0x2288 魔数/WAR3-PX3W 型）；沿留七项见 e0213.md。
- 已闭合挂号：**E-0212 已收（2026-11-12 P2 班·面4）**：地图装载与 war3map 格式——装载序静态链（-loadfile 支+启动族双源汇→FUN_6f2848d0 启动体〔289 缺档失败锚〕→装载核 FUN_6f1c60a0〔rotate<<3 哈希+SHA-1 双校验+wts 串表+common.j/blizzard.j〕）+嵌套 MPQ 开档 FUN_6f6f1060（268/291+.w3n 分流）+走查引擎 FUN_6f702d60 按名开档序+扩展名表 8 槽+格式头字节面（w3e v11 恒/w3i v18·v25/doo v7·v8/对象族/wpm MP3W）+doos 双侧零；沿留十项见 e0212.md（运行期装载时序=环境阻塞）。
- 已闭合挂号：**E-0211 已收（2026-11-12 P2 班·面3）**：JASS 脚本域——native 注册表全表 2446 站（统一形态 call 0x6f7e3710；TLS 槽 5 分发表节点 {+4 hash,+0x18 intern 名,+0x1c fn,+0x24 返回型码}；主 JASS 1161 各自实现体/AI 1285 全空桩 0x6f70a0c0）+Jass2 编译器面（war3map.j=文本源码现场编译定案，scanner/Compile/Jass/Nodes 直名+44 错误串带）+VM 执行器带 0x6f26-0x6f27（动作环虚槽 7/条件聚合/15 参槽/GetHandleId=恒等）+触发器族 CTriggerWar3 30 槽 RTTI+对象数据消费侧（扩展名表 6 项×war3map 拼名装载体+Database.cpp .slk/.db 选择器）；沿留九项见 e0211.md。
- 已闭合挂号：**E-0214 已收（2026-11-12 P2 班·面6，受限面）**：录像 .w3g 链——容器格式双侧闭合（头 0x44B 字段表：前缀串/kind 0x44/sub 1/块数/魔数 0x57415233 ROC·0x57335850 TFT/版本 0x1b/构建 0x17ab/头 CRC32+块目录 {u16 csize,u16 usize,u32 双 crc16}）+读取链（-loadfile 三入口→FUN_6f2f2830→FUN_6f2600→FUN_6f2240，NetGameLoadFile 类）+记录链（泵上游 FUN_6f3098d0 命令 0x1b→TempReplay.w3g 自动开录→块追加→头落盘→LastReplay.w3g 落位）+Replay 族 CNetCommand 六类 ctor 码域 0xA0000|subtype+零桥解析器（构造样本自洽验证）；真档对拍/运行期=环境阻塞清单（K4 他机），未决八项见 e0214.md。
- 已落码：**E-0212 数据面刀1（2026-11-12 P2 写码窗）**：mapload.rs（HM3W 容器×嵌套 MPQ `Archive::open_at`×格式头族〔w3e/w3i 版本门≤25/doo/wpm/对象族〕×24 名表×8 校验集×装载序契约锚）+七测 7/7（六图语料对拍：容器/嵌套参数/在档矩阵〔可读取口径勘正：六图 wts 全可读〕/59 逐文件 sha/头矩阵/rdata 锚/名表自洽）；消费期实测勘正六条已入 e0212.md 增补段；运行期装载编排沿留。**E-0214 容器读侧刀2（同窗）**：replay.rs（头字段/校验窗 sub=1/块目录 fold16 双 crc16/zlib 流段展开/错误码面）+mpq::inflate::zlib_decompress_segment 增补+六测（含 LastReplay.w3g 真档全链——阻塞#1 部分解除，流段形态 Z_SYNC_FLUSH 定案入档）。**E-0213 静态契约刀3（同窗）**：camstate.rs（18 名 native 表〔字节勘正尾四行错位〕+域序/默认镜头档/平移门链/暂停命令对/玩家表状态域判别族）+五测 5/5（注册块全 .text 自证+锚+真值表）。**E-0210 命令域刀4（同窗）**：netcmd.rs（70 命令码全表+泵 68 分支+wire 载荷族+实时门+发送契约）+五测 5/5（64 码立即数全锚+表自洽 68=70−SyncString×2）。**E-0209 HUD 帧族刀5（同窗）**：hudframes.rs（39 类总表+注册表锚+槽3 四组+39 名↔FDF 生效档）+五测 5/5（注册表机械对读+ctor vt 全锚）。**E-0211 JASS 注册体系刀6（同窗）**：jass.rs（双块契约〔勘正站数 1167/1291——原行 1166/1290 为笔误，刀14 勘正〕+返回型码+TLS 锚+VM 带契约）+四测 4/4（全 .text 注册站机械扫描对合）。**刀7 完整性双校验器（同窗）**：mapload 增补 rotate3_file_acc/sha1/map_checksums（A4 算法转录）+六图双校验锚（present 数×事实D 矩阵交叉吻合），mapload 套件 9/9。**刀8 wire 载荷编解码（同窗）**：netcmd 增补 WireValue/decode/encode（载荷序 round-trip，ArrayPrep 沿留），套件 6/6。**刀9 泵侧命令流解析（同窗）**：netcmd 增补 parse_command_stream（len 门+子码推进+default 退出，ArrayPrep/实时门沿留），套件 7/7。**刀10 w3g 写侧构造器（同窗）**：replay 增补 W3gBuilder（存储态块+头落盘序+旗标位，压缩块沿留），套件 7/7。**刀11 slot55 锚名表（同窗）**：hudframes 增补 slot55_anchors（20 类 133 枚+FDF 语料抽查），套件 7/7。**刀12 槽3 分发器表（同窗）**：hudframes 增补 slot3_dispatch（8 体 case 表+稀疏 evt imm 锚，ScriptDialog 下界 0xf0103/Multiboard dec 派生字节勘正），套件 9/9。**E-0219 补录+刀13（同窗消费空洞循环）**：写码窗发现块文法空洞→八轮 26 调用补录（e0219.md：分层架构/外层格式闭合）→回写码 replay 记录外层解析器。**E-0211 全表消费刀14（2026-11-13 写码窗）**：jass 增补 NATIVE_TABLE（1291 唯一名=双注册 1167+仅 AI 124，摘要 E1+E2+勘正转录；外部脚本扫描 2458 站↔摘要 2446 行逐行 site/fn/sig 对合零失配）+`native()` 查询+`ret_code()`+NativeEntry，jass 套件 6/6（正反向逐名/逐值/逐 sig 对合）；消费发现二则见 e0211.md 消费注记（勘正六名 sig 尾分号变体=v3 漏计机制实证+刀6 SAMPLE_NATIVES 一处 sig 笔误已勘）；刀6 遗留「全表消费归后续刀」本刀收口。**E-0212 格式深解析刀15（2026-11-13 P2 写码班·窗A）**：mapload 增补 W3E 引擎读体定谳〔未决① 收口：FUN_6f743bf0 读写分流/6f72ee70 读翼/6f73a160 写翼 ver11 双翼互证；版本门 [3,11]；v≥6 tileset 带字母+装载旗；引擎存 w-1/h-1；v11 tile=7B 逐位钉定；六图尺寸等式 tiles_off+7×w×h==size 闭合；勘正刀1 时代 @8/@12 机械读=未对齐读假象〕+W3I 分段字段流〔未决③ 半收口：@4/@8=v>15 前导双 u32 定位定谳语义沿留；v∈{18,19} 跳过两域；EOF=软缺省 DotA v25 力段截断实证〕，套件 11/11；job 超账如实入账（认领 ≤3 实投 5：1 环境失败重投+2 消费期补录）。**E-0219 载荷内层刀16（窗B）**：replay 外层文法定谳 [子码 u8][N u16 LE][载荷 N 字节]〔勘正刀13 标签 time_increment_ms→payload_len；真档 11B 周期=5B+6B 两记录文件级周期〕+泵批次链 [发送者键 byte][命令流长 u16][命令流]+ade0 校验链逐字转录（rotl3+0x7a2d 混合）+replay_e0214 真档 skip 门收语料债（f340511 归属），套件 11 ok=9 实过+2 skipped。**E-0209 内层体刀17（窗C）**：hudframes ArmShape 13 档+ArmHandler 19 行全表〔纯静态形状级；ext_this 发现=FUN_6f356e50 读/写域超 ScriptDialog/QuestDialog 属主大小，真实属主未证=新沿留〕，套件 13/13。**E-0210 发送带刀18（窗D）**：netcmd SEND_PATHS 67 体全归型〔未决③ 闭合：直证 62+候选收缩 4（显式标注）+动态子码域 1；六带=同构模板族非 vt 槽目标；0x6f35a 带 wrapper E9 尾调；写原语面补全闭合刀8 无档 word/dword 变体/float/C 串〕，套件 10/10。**E-0213 编排模型刀19（窗E，窗停摆编排窗接刀）**：camstate HostModel 12 站全表（暂停四+会话带二+恢复四+中枢+切换钮；直调全集↔体内 E8 目标集逐站机械互证）+pause_flags 域常量+toggle_branch/pause_flag_flip+发送门 raw 形〔方向勘误候选归刀3：raw=三条件全真进追加，与面二「拒发」标注反向〕，套件 12/12。本班补录 job 13 发（12 产证+1 环境失败重投）、证据产物 37 件入证、subject 哈希全钉 e04d1716…。**E-0211 JASS 最小运行闭环刀（2026-11-13 写码窗〔用户直接派刀〕，纯消费零新 job）**：`script_runtime` 新模块——war3map.j 读取（`from_map` 按名开档/`from_map_script_bytes` 字节级〔game_session 侧接点〕；Absent=Ordinal_279 返 0 同形；非 UTF-8 显式不 lossy〔五图 j 零桥实测全 UTF-8/CRLF〕）+最小机械扫描（native 声明提取+UnregisteredNative=44 串带语义面+表内引用 token 级计数）+sig 机械解析（**证据发现：参数文法第四形态=基本型+handle 连写无分号 `SHlocation;`〔AddSpecialEffectLoc 全表自洽扫描产出〕；全扫描规则 `;`跳过/H+小写串/B·C·I·R·S 单字母，1291 sig 零失败+返回类双口径对合**）+查询三态+调用分派（参数对合先于白名单；**唯一体级实现=GetHandleId 恒等**〔面2 定案〕，其余主带=Unsupported{fn 在档体未转录}/仅 AI=Unsupported{空桩}/未注册=UnknownNative，全显式无回退）+会话单次 `invoke_once` 可记录；jass.rs 增 `natives()` 迭代器；tests/jass_runtime_e0211 **12/12**（含 BootyBay 21075B/556 行/0 声明/引用基线+DotA Absent 负例+模拟会话 tick_once）；回归 jass_e0211 6/6+lib 160/160+rustfmt clean；**静态注册（刀6/14）与运行期执行（本刀最小面）完成度已显式分层**——编译器内环/执行器带/触发器/AI 分发沿留未决②④⑤⑥，非完整 VM。
- 认领：空（快照）。

- **2026-11-13 深夜消费写码班·刀2（mapload 装载序编排面）**：`loadchain_flow` 追加段——E-0212 事实A 全链 headless 转录（分流三支/旗标宏/装载核折叠/双门失败闭合/run_flow 执行序/容器尾缀路由/装载核五步序）+12 测全绿（lib 110 含 evtctx 8+mapload 12）；勘正素材两则归 E-0190（.w3g 尾缀定谳=零桥直读/DAT_6f98530c 非尾缀串）；未实现运行期宿主面（禁跑纪律）。e0228.md 尾刀增补节同班（未决⑤闭合/③半闭/key2-3 沿留/boot.rs+devchain.rs 消费对合=无需重落）。
## 未归线暂存

历史条目随触及补挂；以下为建档时未定归属者（不改证据事实，仅登记待归类）：

- E-0021/0055/0058（CLayer/AUGATEWAY、构造基族+PROFILE/FileCache、Storm 序号族收尾）——倾向 TR-GLUE 数据面/TR-STORM 交界。
- E-0130 光标 skin 消费面半条——倾向 TR-ASSET（覆盖序清单半条已挂 TR-STORM）。
