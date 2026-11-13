# P0 限跑班·线二 静态清尾（取证窗）任务记录

- 基：f340511（detached worktree D:\code\GameCode\war3rs-wt-p0b，全程仅本窗作业）
- 约束遵守：本机零 War3.exe/零 attach/零运行期动作；共享桥 Game.dll（e04d1716…）全程未切目标未停进程（driver pid 18420 热会话复用）；Storm.dll 面=零桥本地直读（f8f519cf，E-0048/E-0181 同口径）。

## 目标面与结论

1. **斜体 0x80 写方单点（E-0215④/E-0111d 残项）→ E-0220 闭合**：+0x70 写站全集={FUN_6f0da630 param_10 整字写（唯一寄存器形@0x6f0da6ca）, FUN_6f0cea80 |=1, FUN_6f0d4400 构造清零}；imm-0x80 全映像零站；全部静态值源枚举（FUN_6f17e9c0 九位域无 0x80/FUN_6f0cf310 路径=1.0f=0x3f800000 低字节 0x00/0x6f87 带三体=0/FUN_6f0d8a10 回授）＝**静态无写方（写面机械闭合）**；斜体分支=引擎遗留形状静态不可达，运行期沿留。
2. **按名查档回调安装时序（E-0093/E-0181 沿留）→ E-0221 闭合（静态半边）**：**Storm!295=安装导出**（0x15023690 stdcall(fn,cookie) 双 store）+Game.dll 四站（JASS native **PreloadGenStart 装 fn=0x6f1f20d0 / PreloadGenClear 清 (0,0)**＝脚本驱动；FUN_6f200d30 装 FUN_6f209df0〔零引用死体候选〕；FUN_6f205050 装载期清）+handler=CPreloadManager::AddRequest（PreloadRequest 入队，CPreloadManager.cpp 断言串）。**勘正候选**：E-0181 fact④「0x23697=0x23670 带消费站」读法（实为 295 安装器 store；287=七参 SFile 转发体另体，沿留）。
3. **matrix 归类并入件（E-0221）**：Ordinal_590 哈希函数体=import thunk→**Storm!590**@0x1503aad0（normalize toupper+斜杠归一→哈希核 0x1503ba80 0x9e3779b9 Jenkins 族；位精确转录沿留；E-0149「调用目标」本体定位勘正）；类型名大小写折叠=FUN_6f07a930 走查仅比 hash dword（哈希级折叠）。

## matrix「未决」非划线项四类归类表（通读全表；仅登记，静态不可闭/未铺者不动）

**A. 静态可闭·本窗已铺（3）**：斜体 0x80 写面；回调安装时序静态半边；Ordinal_590 体+类型名折叠。
**B. 静态可闭·未铺（建议专属面窗，按子系统）**：
- Shell（行14 余）：12 处 GetModuleFileNameA 带逐句（中）；FUN_6f156cc0 载体（小）。
- FDF 工厂机制面（行23 余）：工厂被调语义/IFD→包装桥接（IFD+0x100 读取侧）/+0x48 位掩码初始化（FUN_6f06aef0）/无包装 7 型运行时创建路径/兜底表填充方/数组2·3 消费方/bit==32 别名（中-大整面）。
- 字形带（e0176 余）：②六主+四辅动态调用机制（abs32 表位扫描）④FUN_6f05a310 case0xe 截断段 ⑤FUN_6f2b4fd0 三 caller 宿主 ⑥五连成员逐体。
- Profile（行31 余）：SECTION/KEYVALUE 全布局/无'=·无']'处置/AUGATEWAY 516B 布局（语料侧）/PROFILE 持久化写侧/网关迭代上界。
- 渲染带（e0175 余）：②IDirect3DDevice9* 创建写方 ③FUN_6f0ec400+四 caller 逐体。
- 对局面（行69-75）：事件码业务名/发送带 41 体归型/泵上游 20KB/Sync 收侧/ParseError 重同步/记录+0x36/0x2a8 门名/w3e 头域/Skirmish→启动体连线/地图认证图标/编译器内环/触发器族逐槽/SLK 解析/块内命令流文法/ReplayData 分发/kind 0x40 写侧（中-大整面×多）。
- BLP（行20）param_1 真源：改判=装载链已在库（E-0046 FUN_6f6f0260/FUN_6f191ca0→FUN_6f7bfa50→FUN_6f7bf920），对象级真源=运行期。
**C. 运行期**：行13（GameMain 返回值退出码/初始化顺序）行15（mode 实取值/本地盘实放）行16（嵌套挂载运行期=E-0203 负证据已闭+进程内不可测沿留）行22（类 0/1 运行期装配消费）行25（RESTART_MISSION 表现/斜体运行期可达）行29（mode1/3 分支）行30（注册表实际 I/O=E-0204 观测）行32（win32 真窗口）行33（运行时时序）行34（cinematic 填充点）行35⑥（批量点时机）行37（模型装载）行38（GOM case2 投递方）行72（冻结对拍）行73（装载时序）行74（运行期时序）行75（运行期）。
**D. 消费窗语义**：行17（三槽零样本不落解码器/多扇区+4 离群 32 条）行19（_fullpath 词法折叠=产品侧注记）行20（(5,8) 张力/全零调色板成因/4 分量第 4 通道语义/IDCT 一致性=锚）行23（阶梯侧锚复核）行24（处理器注册表全等价）行25（% 非常规后继字面）行31（AUGATEWAY 516B 语料布局）行33（D3D 45 槽逐槽命名）行35④⑤（微扰动机/caps 字段名）行38（CGameUI ctor 关系）行69（simple 族 C++ 字段绑定/事件生产方）行71（域 id↔CAMERA_FIELD_* 业务名）。
**E. 他机**：行18（四档零样本真档验证）行21（DXT/BLP2 零样本 K4）行14①（0x29ab0 档内文件=E-0208 候选集后进程外不可分辨）。
**F. 已闭合·matrix 划线回填候选（他窗 E-ID，归编排窗回填不代动）**：行12（E-0201/E-0202）行17（E-0182 三槽算法体+0x100/0x200 分支）行19（E-0098 收口①-④/E-0172 mode 写方/E-0048 locale·platform setter 0x238c0/0x238d0 区在库）行23（派生表消费路径=E-0173）行24（类 0/1 未决⑤=E-0187）行26（③FUN_6f153710=E-0174 20 行全表）行31（缓存/恒 0 注记=E-0161/E-0184）行35①（this+0x9c 写站 221 全表=E-0185）行37（相机=E-0213 控制面+E-0189 模型域）行68（难度枚举/FUN_6f2ce650 逐段=E-0191；LMJoin/Chatroom=E-0125/0158 陈旧注记）。

## REA/取证台账

- 桥 job 6 投/31 调用/isError 0：e220a（17：15 resolve+2 xrefs；resolve found=false×2=0x6f1f2100/0x6f1f2157 not_in_procedure=有效负结果，字节面零桥补齐）、e220b（6：batch 6 体+read_bytes null×2=0x6f1f20c0/0x6f1f2140 读失败（零桥字节补齐）+callers×3）、e220c（2）、e220d（2）、qc2u（1，--calls 直投）、e221b（3；Ordinal_590/506 反编译失败「Could not recover jumptable」=如实登记，零桥字节解码替代闭合）。
- 零桥探针 2：probe_e0220_italic_writer.py（e0220-italic-writer.txt，sha bf16eba1…，双跑同哈希）、probe_e0221_storm_cb_install.py（e0221-storm-cb-install.txt，sha 880eb3ef…，双跑同哈希）。
- raw 6 件自 spool 复制（原名保持）：out-20261113023738-e220a-italic-writer-wwqf（fa2704749eaa）/out-20261113024143-e220b-italic-writer-r2-17wa（2b09061fe226）/out-20261113025035-e220c-italic-writer-r3-9cmo（fcab503ca325）/out-20261113025238-e220d-cf310-asm-166r（104f30a21ed4）/out-20261113025533-job-qc2u（5ccded23a705）/out-20261113030304-e221b-matrix-prims-uyr0（e72a36486799）。

## 勘正候选清单（归归属窗复核）

1. E-0181 fact④ 读法（0x23697=295 安装器 store 非 0x23670 带消费站；安装入口=Storm!295 两参）。
2. E-0188④「0x80 设置点=FontFlags 值写面」→写面=静态无写方（E-0220 机械翻案；font.rs ENGINE_ITALIC_BIT 常量注记归消费窗复核）。
3. E-0168②「FUN_6f0cf310 已核 caller 全 0」→实有 1 caller（0x6f1752f7∈FUN_6f175250←E-0216 合成编排体 FUN_6f175550）；flags 组成=1.0f 无 0x80。
4. E-0149「Ordinal_590 调用目标 0x6f120694」→=import thunk（Storm!590），哈希本体在 Storm.dll 0x1503aad0（约定无冲突，本体定位补全；E-0219 同形注记 Storm!506 thunk 0x6f1206e2=jmp[0x6f94e750]）。
5. matrix 陈旧划线回填候选=F 节清单（编排窗回填，本窗不代动）。

## 未决沿留

- E-0220 未决 3 项（斜体运行期写源=静态配方空集后仅余运行期观测；0x6f0e0710 他对象 |=0x2000 归属；cf310 param_8=1.0f 构建侧意图）。
- E-0221 未决 4 项（FUN_6f200d30/FUN_6f205050 运行期可连性；Storm!287 业务身份；哈希核位精确转录+PreloadGenEnd 落盘格式；CPreloadManager 方法族）。

## 验证

- 摘要双跑同哈希两件（bf16eba1…/880eb3ef…）；探针内 subject sha 断言（Game.dll/Storm.dll 逐份钉死基准哈希）；导出表/IAT/调用站计数断言 PASS（295→0x15023690、287→0x15023670、IAT idx33、call 站=4）。
- 本窗纯取证：零 src/ 改动；验证=登记文件齐全+行尾 CRLF 保持（EVIDENCE.md/matrix.md/TRACKS.md 逐字节 \r\n 校验）。
