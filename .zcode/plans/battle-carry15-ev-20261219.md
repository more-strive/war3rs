# BATTLE-CARRY15-EV 任务记录（2026-12-19·battle 台账 R553·纯取证零码）

## 世系注记（节头）

- 本窗＝BATTLE-CARRY15-EV（sess_e3744275-2704-4820-9b15-972bb63faf46·轮询调度派出·ZCode 派工体系窗·GLM-5.3-Flash）＝CARRY 世系新窗（非死窗接替·无在途稿消化义务）；前棒 BATTLE-CARRY14-EV（sess_db8ed9d7）R552 落库 e56a0f4e0 后收班退休。
- 开工 ListSessions 核前身世系窗 sess_7a8c9de5（BATTLE-CARRY13-EV）现态＝idle（updatedAt 2026-12-19T01:02Z＝本地 09:02 那次复活·零新落库）；同批并行窗 MENU-CALLHOST-EV（sess_96c1ac2f·menu R491）／RENDER-SDBHOST11-EV（sess_7aecbfe0·render R216）在跑＝避让零触碰。
- 件名口径＝探针/摘要件名沿 battle carry 探针谱下一号＝carry14（carry13b 之后；前棒 CARRY14 窗沿用前身稿 carry13b 名未占 carry14）；窗名 CARRY15＝台账 R553。

## 目标与身份

- 任务书面＝battle 台账 R552 节沿留移交主面（R553 起）：①0x6f5dd920 own-body（D5 转发目标）③FUN_6f47fb50 555B/172 SEH 帧 SEQ＋FUN_6f476cc0 699B/234 SEQ＋caller 两站宿主 containment 补核 ⑦FUN_6f8a58c0 491B/140 own-body（T6 宿主）；余力（查库后按需）④0x6f673b30／0x6f660a00 SEQ ②XH 五订单 id 业务名 ⑥[0x6fbb828c] 五站枚举查询回调体 ⑤D2/T1/T2 byref 读侧 ⑧D8/D1 旗语义 ⑨D7 槽语境；不取＝承原样链 R550②⑤⑥＋R549①⑤＋R545③。
- 本窗＝纯取证零码（零桥 capstone＋PE 直读·零新 REA job）。

## 开工对账与取号

- fetch 后首读 origin/main==HEAD==e56a0f4e0（调度基点同值）·班中前移 3 笔 3ac54bf14＋b931702b5＋97d53f408（对 battle 四档 git diff 零行）；台账末节现读 R552（正则 `^## (R\d+)` 末节断言）零占取 R553＝R553 撞号 pickaxe（git log --all -S R553）仅 R552 提交自述沿留行命中＝零撞号＝两新件名（probe_battle_carry14_ev.py／battle-carry14-ev.txt）git log --all 零历史。
- Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a（动前实跑一致·探针 P0 断言·生成器构建期断言）。
- 盘面他窗在途件＝evidence/parsers/probe_e246aa_callhost_ev.py＋evidence/summaries/e246aa-callhost.txt（menu 域未跟踪两件）零触碰。
- sentinel：SENTINEL: clean (index == HEAD tree)

## 查库先行与对账勘正 ChkM

- 检索口径＝地址两形（0x＋裸 8 位／0f 简写形）＋FUN_ 全名，git grep 对 HEAD 树 docs/＋evidence/ 全树（含 evidence/parsers/_dump/ 与 evidence/raw）；阳性对照＝已知在档串 6f479a60 命中 e0278＋battle-carry13b 摘要。工作件＝.local/battle-carry15-ev/defsearch.py／callee_join.py／show_cb.py。
- **ChkM-1（查库盲区新族）**＝0x6f673b30 伪码既档：evidence/parsers/_dump/e0258-f/0x6f673b30.c（E-0258 job f『helpers』·INDEX.txt status=ok bytes=1317 sha16=9e8e9e389a5e7486）＋raw out-20261117070258-e0258-f-helpers-4zup.json＝Ghidra 全式伪码，与本窗机器 SEQ 读法逐句一致＝R552『callee 新钉／当前订单处置语义候选』读法勘正候选——该目录在常规查库根之外。
- **ChkM-2**＝FUN_6f8a5e90（T7 cb）＝e0250.md:1653『AI 布点回调体』164B/10blk 伪码既档＋ev24-20261213.txt:58 S2 PASS 钉＝引用即闭不重录（e0250 括注尾 0x6f8a5f33 与自记 164B 差 1 字节＝记法勘正候选）。
- **ChkM-3**＝订单分派器宿主 FUN_6f672d60＝CUnit vt+0xc 槽成员（e0256-rtti.txt:548／e0332-unitanim-static.txt:287／e0250g-agile-asm.txt）＝e0247.md:248『24 处理器映射』所在体既档·仅机器解码 join。
- **ChkM-4**＝callee join 表：既档含伪码 24 址族（0x6f038ae0／0x6f668890／0x6f039860／0x6f66e630／0x6f1b9690／0x6f4791b0／0x6f6749f0·0x6f674f80·0x6f6747f0·0x6f675070 e0258-f／0x6f6607d0／0x6f47b120·0x6f66eb20 e0257h／0x6f206680／0x6f661060／softfloat 四件／0x6f667a20／0x6f044150·0x6f037350／0x6f18cb00／0x6f0434f0）·仅提及族 14（0x6f46f440 等）·零在档新见 callee 五件 {0x6f41e160／0x6f47faf0／0x6f4799e0／0x6f676ef0／0x6f656a50}；主面九体严格定义形（返回类型＋FUN_地址(）全库零定义＝空洞成立。

## 证据 ID 与资源/REA 依赖

- 消费既档：E-0278（R545..R552 全谱·沿留移交源）＋E-0258（job f helpers dump：0x6f673b30／0x6f6747f0／0x6f6749f0／0x6f674f80／0x6f675070 伪码·e0258.md:267）＋E-0250（:1653 AI 布点回调体·:471/714 枚举查询核·:439 int→f32 构造器）＋E-0247（:248 处理器映射）＋E-0256（rtti 摘要:548 vt 槽）＋E-0332（unitanim 摘要:287）＋E-0340（L588／L635／:552）＋E-0264（:53 腐化布防·:120）＋E-0330（:110 1200.0f·:151 GetNextExpansion）＋E-0333（portrait-static:151 生命比例调用站宿主表）＋E-0231（:1907 soft_div ABI）＋E-0134（:175 动态初始化通道）＋E-0257（e0257-atk dump 6f47f380.txt:140/152）＋E-0213（camera/state 摘要地址表元素 0x6f5dd9f0）＋e0223ev86-tracks（FUN_6f475eb0 fp=0x194）。
- 资源＝testdata/WarcraftIIIFrozenThrone/Game.dll（sha256 e04d1716…0c3a）；零 REA job；零桥 capstone＋PE 直读。

## 实现范围（定谳摘要·零行为代码·详见 e0278 本日注记与摘要 battle-carry14-ev.txt）

- **A1** FUN_6f5dd920 [0x6f5dd920,0x6f5dd9f0) 208B/81 条（sha 111063353d8209da565d9bece27651a0fd89c1d61237fecec1a2fb740c7ed48e）＝真界勘正（线性 walk 328B/125 缝合假界）·thiscall 2 栈参许可门体＝R552 沿留①闭合；**A2** FUN_6f5dd9f0 [0x6f5dd9f0,0x6f5dda68) 120B/44 条新登记（sha cfe3f8e5fe6660396fd36fbe69a7e5632317e8dc2566fbbf84ba60806594ec78）。
- **B** FUN_6f47fb50 [0x6f47fb50,0x6f47fd7b) 555B/172 条（sha 304b188cef6e75a17c5fe9fd164d35c536be372aea53efa7d985cb73410db1e9＝R552 既钉零漂移）＝订单收尾通知体；**C** FUN_6f476cc0 [0x6f476cc0,0x6f476f7b) 699B/234 条（sha 2fb7fdc2f2c2964ee1a14a6eff8c726357165198e51209181d9b3421c9cc60a3＝R552 既钉零漂移）＝订单推进体＝R552 沿留③闭合。
- **D** FUN_6f8a58c0 [0x6f8a58c0,0x6f8a5aab) 491B/140 条（sha 7df4168b59b9b96fd87249331eef444983dac1c6526cd95f643508559bd7b035＝R552 T6 宿主零漂移）＝邻域枚举评估体＝R552 沿留⑦本体闭合；BSS 常量三件＝静态初始化函数表通道（[0x6fbf1928]＝1.5f／[0x6fbf192c]＝0.6f／[0x6fbf1944]＝0.4f）。
- **回调四件**＝CB FUN_6f8a5ab0 330B/116 条（sha 7c0fd2bfa84fae5787e90e0328714b6f2f8a88b2f1964ae6006d7c94e1155c35）／CB3 FUN_6f88eae0 37B/9 条（sha b726ea728b285fda869976e16de89582c35a7d4639879396bf3125e450db0a42）／CB5 FUN_6f89ac30 53B/21 条（sha a4a8170f93e7eb3d28b9ce043dd885bede2a194359d3d04cbae8007b5374df4e）新转录＋CB7 FUN_6f8a5e90 引用即闭（sha 1527c61eee234809458742b89963fc27a8c5889f6747c2c116f280c11b57b8ca 零漂移复核）＝R552 沿留⑥回调体面闭合。
- **E1** FUN_6f673b30 [0x6f673b30,0x6f673c24) 244B/76 条（sha 64ac7fbcb49c5e9524ceef9c32584e8fba8df9a83ac3866338950d1cdf8b6282＝R552 既钉零漂移）＝任务栈弹出体（串锚 0x6fa4ce4c『ERROR! Pop() of empty task stack!』）；**E2** FUN_6f660a00 [0x6f660a00,0x6f660a27) 39B/11 条（sha 5aa58c6fac1ec6367c5e6c6dd2753842540e3658e2435e5948c1e8e0bb7f561e）＝R552 沿留④闭合。
- **ID**＝五订单 id imm32 站 38 处（push 30＋cmp 8）宿主 containment 全过＋订单分派器 FUN_6f672d60 [0x6f672d60,0x6f672fe8) 648B/221 条（sha 6a323958ac8cbee4a17a684d370d6db5005ef498ba3bf2c0817d1e80821a0a9f）机器解码＝五 id 与 E1 十 id 集全落缺省臂＝R552 沿留②机器面推进（业务名沿留）。
- caller containment 93 站全过（含 XH caller 两站边界补核与 C 三 caller 站宿主闭合）。

## 未决项（沿留移交·R554 起·按需域窗）

1. 五订单 id 业务名（订单名域窗·E-0310 Q4 注册表 348 对外查无；机器面已闭）。
2. T1/T2 宿主语义（FUN_6f34d500／FUN_6f5e94a0）。
3. D2/T1/T2 byref 受方读侧推定未逐句（0x6f03ee40 e0263:85 既档／0x6f0527e0 soft_mul）。
4. 原稿 D8 [obj+0x200] 槽域语义＋D1/D8 bit29 旗语义；D7 owner+0x164 槽消费语境。
5. tag 臂语义（e0250:714 在档·消费时 join）。
6. 本窗新见 callee 五件 own-body {0x6f41e160／0x6f47faf0／0x6f4799e0／0x6f676ef0／0x6f656a50}＋仅提及族按需 {0x6f46f440／0x6f4f7b30／0x6f5a41e0／0x6f597800／0x6f667100}。
7. D 三累加器语义（[0x6fbf1954/1958/195c]＋FUN_6f667a20／FUN_6f1c5010 关系判定 ABI）。
8. 承原样＝R550②⑤⑥＋R549①⑤＋R545③。

## 验证结果（实际输出）

- probe_battle_carry14_ev.py：--check／--write／--write／--check 四跑均 `checks=777 fail=0`＋`SELF-CHECK ALL PASS`＋EXIT=0；摘要四跑同哈希 sha256 1fa18bac10ab4073e52abd0bae53bc5cb964bc3be35331f9e2b00668e11e0f27（evidence/summaries/battle-carry14-ev.txt 12088B 纯 LF）；探针 sha256 505cca045cf79b8a8440cb6321786323e97b43d0e30b46327aec8fb509d629c0（122296B 纯 LF·零反斜杠设计）。
- 首跑自检红 25 笔＝生成器臂 id 表发射型别错（字符串表 vs 整数表）一处·生成器侧修正；生成期校验红＝手写钉值长度算错 12 笔（含 B/C 两处 `push 槽址` byref 读法勘正：`push 0x6fbb823c`／`push 0x6fbe7a00` 系 push imm32 槽址实参）＋INIT 下标 1＋thunk 起始站 1（recon 打印的是 mov ecx 站·thunk 起始再前 5 字节）＋capstone 小立即数十进制印形 1（mov edx, 6／4 vs 0xa／0xf）·全期望值侧·零二进制事实改动。
- 宿主定位：recon 首轮 ccrun 通道对站 0x6f3f0db2 给出假宿主（站前 0xCC 实为 call rel32 数据字节·lesson 131 族）→ zb15.host_of2 升级（候选起点全列＋入口界确证）后全表确证，降级未确证 5 行人工核接受；walk 吞跳表过尾两宿主真尾勘正（FUN_6f5dda70／FUN_6f672d60）。
- 纯取证零码：crates/ 零触碰·零 REA job·零 War3.exe 启动/attach·零运行期探针·零视觉判读·零 unicorn/执行台·cargo 门不适用·**全量未跑（多窗口令）**。

## 方法论勘正（零桥取证配方·本窗实证）

1. 缝合假界新形：线性 walk 在 `ret 8` 无垫、次字节为非白名单序言（`56 8b f2` push esi/mov esi,edx）时吞并次函数——判据＝完整尾声寄存器平衡＋次入口自有 census＋两侧分支域互补；定界后以定窗解码（非 walk）钉 SEQ。
2. caller 宿主定位（zb15.host_of2）：候选起点全列（cc-run 后位＋55 8b ec 位·升序）→取最早『含站且站在指令边界』者→入口界确证（垫首＝任一更早候选 walk 终点＝真垫；或无缝尾终止形）；未确证降级行人工核。宿主 extent 以『定窗解码末条恰止于 end』断言钉死。
3. walk 遇 ret 后紧邻跳转表会吞表过尾（jmp [reg*4+表] 派发体／ret 4＋8bff 垫＋表）——真尾＝最后一条 ret 之后。
4. BSS 软浮点常量有两条初始化通道：R552 的 CRT thunk 三件形（mov edx,imm; mov ecx,&槽; jmp ctor）与本窗的静态初始化函数表（.rdata 槽→小函数 int→f32×2＋soft_div）。
5. 查库须含 evidence/parsers/_dump/ 与 evidence/raw 内嵌伪码（严格定义形 git grep -E）。
