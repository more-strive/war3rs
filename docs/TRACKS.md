# 开发轨道索引（TRACKS）

建档：2026-11-11。性质：**任务状态导航层**——回答「下一步开发什么、在哪条线、被什么挡住」。
不自成验收依据：证据事实以 `docs/EVIDENCE.md` 为准，行为完成度以 `docs/matrix.md` 为准，阶段与目标以 `docs/PROJECT.md` 为准；冲突以三者为准，本文件让位。

主线＝`docs/PROJECT.md` 的 P0-P4 阶段（只引用映射，不复制定义）；支线＝子系统取证/写码轨道。单线深度先例见 `docs/RENDER.md`（渲染线方向档）。

## 用法（窗口 agent 快速路径）
- 写码窗进：`grep -rn "可写刀" docs/tracks/` 取候选 → 回对应 `docs/evidence/eXXXX.md` 核状态、未决与认领块 → 开刀。
- 取证窗进：`grep -rn "待取证" docs/tracks/` 选子系统面 → 查库（`docs/evidence/` 全文 grep）→ 投 job。
- 初筛规则（机器可复核）：**可写刀** ≈ 索引状态含「闭合/已验证/首版交付」∧ 开发 ∈ {未开发, 部分, 落码待验}；**待取证** ≈ 状态「部分证据」的未决面。注意状态列只描述该条证据自身生命周期——**面级闭合以详情档/matrix 增补为准**（如 E-0143 状态「部分证据」但 S2 前置面已全闭合），故队列以轨道详情档人工判定为准、初筛只做兜底。
- 找前沿：`grep -rn "前沿与下一入口" docs/tracks/`——每轨一行写明在做的一到三件（E-ID+函数名）、被什么挡住、下一刀是写码还是取证；四本驱动窗台账的末节见本文「台账末节索引」。

## 维护纪律

- 取证窗登记新 E-ID：对应轨道详情档（`docs/tracks/tr-*.md`）三处同步——范围行加 ID；可写刀/待取证行落一行当前状态（E-ID+函数名+下一步）；认领行按需更新。挂号细节写证据详情档与窗口台账（`.zcode/plans/`），**索引与轨道档均不追加流水**（2026-12-10 拆分口径；历史流水在 `docs/old/TRACKS-archive-20261123.md` 与 `docs/old/TRACKS-archive-20261210.md`）。
- 轨道详情档（2026-12-10 拆分）：`docs/TRACKS.md` 只留总览指针/台账索引/待核清单/未归线暂存；轨道的 范围/可写刀/待取证/认领/前沿 行与轮流水在 `docs/tracks/tr-<轨名小写>.md` 维护，超一行的事实写轨道档或台账，不写本文件表行。
- 写码窗收刀：可写刀行移除该刀或改注「落码待验」，与 `docs/EVIDENCE.md` 开发列同一动作联动更新；落码细节写详情档消费注记与窗口台账。
- 认领行只是导航快照（多窗并行有时效）：**以各证据档认领块与 git log 为准**；轨道认领冲突沿用 E-ID 竞速惯例（先认领/先提交保号、后到让号）。
- 本文件不改证据事实、不承载勘误；轨道归属有出入改本文件，不动证据档。
- 历史条目（建档前）按索引标题归线，未列条目不代表不属于该线；随触及校正。
- 前沿行以四本驱动窗台账末节为准；台账未覆盖的轨道按本节最近一刀与索引开发列写。台账出新轮后，由收刀窗顺手同步对应轨道档「前沿与下一入口」行与本文「台账末节索引」行。
- 「待核清单」只登记本文件与证据档、索引、台账之间的矛盾原文，裁决归归属窗；裁决后删行并在提交信息留记录。


## 轨道总览

14 轨（TR-BATTLE 自 2026-11-12 建节起未入旧表，本轮补行）。各行展开＝`docs/tracks/tr-<轨名小写>.md` 轨道详情档（2026-12-10 拆分：范围/可写刀/待取证/认领/前沿行与轮流水在轨道档维护，本表只留一句话与指针；被瘦身巨格原文入 `docs/old/TRACKS-archive-20261210.md`）；台账见「台账末节索引」。

| 轨道 | 主线映射 | 现状一句话（2026-12-10 拆分瘦身） | 前沿 | 阻塞 |
|---|---|---|---|---|
| TR-SHELL 启动链（壳） | P1 | 静态面/装载链/门控/壳尾全落码（E-0232 落码待验）；写码队列空 | 余项=运行期面（E-0201/0202 插件归属、E-0232 沿留） | 运行期开窗须用户批准 |
| TR-STORM MPQ/Storm 资源 | P1 基建 | 查档/解密/装载序/压缩三槽（E-0237）/进度值链（E-0238）/590 哈希核（E-0328 注记）落码；PreloadGen 落盘链静态闭（E-0221 增补 12-07）；落盘字节契约消费落码待验（12-07 消费窗：PreloadGenEnd 全链+AddRequest 查重，battle_preloadgen_end_e0221） | 无明确排队——未决3 已闭并消费落码（E-0221 增补 12-07）；余＝落盘真机对拍/clear 悬挂等运行期面＋S14 勘误②已定谳（12-07 勘误窗：旧式漏除÷10^7作废） | 嵌套挂载内部写方进程外不可测 |
| TR-FDF FrameDef/FDF 体系 | P1 | 解析/注册表/施加/实例化/槽55 全落码；四条落码待验 | 无明确排队 | 仅优先级 |
| TR-GLUE 屏幕族 | P1 | 24 屏处置矩阵+导航/弹窗/回投链落码；boot 直达主菜单消费已落（第 50 轮）；单人菜单线 E-0329 收官五项 C1–C5 全落码（第 96 轮 M22） | 宽带消费与取证持续推进（屏 9 行域/屏 4 档案板/宽屏分轴快修 12-08 等）；前沿与轮流水见 docs/tracks/tr-glue.md | 联机屏（BN）P3 后置；LAN 已前置解锁；余项清单见轨道档 |
| TR-WIN 窗口/消息/输入 | P1 | wndproc/泵/观察者/输入门禁/鼠标命中全落码；写码队列空 | E-0169 五项 12-03 已闭（Q1 静态＋真字节） | 无外部阻塞 |
| TR-PREFS 偏好/设置 | P1 | 读表/应用分发/S0 消费/Options 初值装载（E-0289）/Options 全表单控件闭环（E-0315 M15）落码 | E-0315 C1–C5 已落码（第 83 轮 M15）；候选＝E-0161 六项（低优） | 无外部阻塞 |
| TR-RENDER 渲染线 S* | P1-P2 | S0/S1/S2、菜单模型几何/材质/动画/相机、世界场景单位实例驱动+覆盖层+法线环落码；W3 地面（游程带/GPU/合帧/法线重写/贴花/水体/岸波/SPLAT/队色/选圈池）w44 系列逐轮取证+落码 | w44 近轮 LAYS-W/W3ELEG-W（第56轮）等消费刀已落；前沿与轮流水见 docs/tracks/tr-render.md | view 矩阵运行期猎捕负结论（只剩静态通道）；首帧 dump 非确定（取帧口径待裁） |
| TR-FONT 字体线 | P1 | 装载序/栅格/装载期写方/逐控件选择链/状态色落码；E-0294 消费已落（7d7decaf，2026-11-25：色值表勘正/SS 站带装配环/产串省略号/三档锚） | 无在做刀；候选=E-0217 八未决或 E-0294 未决③ SS 建站方族；M-TEXT-3（R113）：C12 消费落码（度量链 E1–E4＋生成站转录＋RealGlyphTable 显式输入适配器；产品栅格通道缺原宽/kern 原值＝登记沿留）；MENU-EV9（R130 取证）：E-0334 增补＝字号链定谳（11 屏 StandardFrameTemplate 继承→屏根 +0x30=dfst@~0.015、EditTextHeight 语料 0、屏 11 槽 55=0.015、裸根=0.012）＋HUD 聊天框（CChatEditBox→FUN_6f2a1f40 偏好 [ChatFonts] 0.013）＋43 站/28 宿主普查（类II+III 11 站父链全=dfst）＋两记勘误候选（DAT_6fbb9ca8＝FUN_6f2b7040；Misc\FontTexture=dfst 覆写槽 0/1）＝写码窗承接入口 | 无外部阻塞 |
| TR-AUDIO 音频线 | P1-P2 | 查找/播放/变体选择/旗标位域/SoundInfo 五表落码；音频台账 DoD 全闭 | 无在做刀；E-0279 ①③④与点击音 34 站 12-03 已闭（Q2） | E-0151 运行期面只登记不领；真设备输出归 TR-HARNESS |
| TR-ASSET 资产装载链 | P1-P2 | 注册表/请求带/MDL 22 臂/粒子/区域灯落码；w40 停轮 DoD 全绿；w44 系列区域灯/丝带/岸波/选圈取证+消费刀持续推进（W16..W19、UPRES-EV、SPLAT-EV 等） | 无静态可写刀排队；E-0326 未决②渲染器层已消费、运行时挂载沿留；后续＝J6 他机运行期像素对拍 | 无外部阻塞 |
| TR-SAVE 存档线 | P2 | 读侧+写侧落盘+写会话级整合落码 | 无在做刀 | 无外部阻塞（P2 主链未到） |
| TR-NET 客户端联网表面 | P3 | netsetup/bnet 静态面落码；逐消息映射=P3 | 无在做刀 | 后置：用户令 2026-11-14 联网不用考虑；服务端最后考虑 |
| TR-HARNESS 动态验收 | 横切 | harness 首版+真机接线+节奏钳制+K2 断言接线落码，K2 关口闭合；菜单像素面：用户 2026-11-28 目测回执「现在很好了」，D1·D3–D5 沿第 39 轮绿 | 菜单像素面验收口径（用户裁决）；E-0206 运行期武装触发观测（静态问已闭，12-07 对账） | REPRO 实质不可复现/首帧 dump 非确定/补充门是否入闸=三项待用户裁决；K2 帧面重采归他机 |
| TR-BATTLE 对局链 | P2 | 对局 HUD/命令/JASS/地图/镜头/录像/运动/输入/生产/AI 各域批量取证+落码持续推进；轮流水 2026-12-10 迁 docs/tracks/tr-battle.md（迁入时最新=R216 FHRES-W 消费注记十六，E-0313） | 前沿与下一入口见 docs/tracks/tr-battle.md（前沿行现读 R307＝WSIM-EV28；R306 WSIM-W24／R305 CAM-OVLEMPTY-W／R304 CAM-PLACEMENT-W／R303 WSIM-EV27／R302 CAM-OVLGATE2-W 随注，12-13） | 见轨道档 |

## 台账末节索引

驱动窗台账在 `.zcode/plans/`，逐轮追加；下表按各台账末节回填（2026-11-26 文档账目窗核对：菜单行按台账末节〔含账目窗代录的第 51 节〕重写、对局行按 R32 重排、世界渲染行按 w43① 更新）。未覆盖轨道：TR-SHELL/STORM/FDF/WIN/PREFS/SAVE/NET/HARNESS（前沿行按轨道档记录与索引开发列写）。2026-12-10 拆分：下表只留指针与末节一句话，被瘦身的巨格轮流水原文入 `docs/old/TRACKS-archive-20261210.md`（正身=`.zcode/plans/` 各台账文件；末节按台账真身回填）。

| 台账 | 文件 | 末节 | 覆盖轨道 | 一行现状 |
|---|---|---|---|---|
| 菜单还原对拍台账 | `menu-parity-ledger.md` | R230（2026-12-13）：MENU-W23 E-0341EV14 定谳面消费窗（消费 5b88ade3＝E-0341 增补 EV14 事实E14-①–④＝EV13 新残沿（低优）全闭＝cb2 op 全表 37 体级覆盖完备 12 handler 收口〔op 0x14 写臂第四写路/0x3e STARTUPLOAD ack/0x3f STARTDOWNLOAD ack/0x40 DistFileProgress TD 名/0x43 收片 L144 精化/0x45 NOT OK 回退/0x47 OfficialPlayer 装载/0x50 直转壳实体化/0x51 持图旗门转发半闭〕＋862570/8507a0/8504b0 装配全形＋广播族 {0x18,0x27,0x28,0x2a} wire 语义＋0x80000 位域封闭＝落注 lan.rs EV14 段＋w3gs.rs 16 处 doc＋countdown.rs＋套件 T17 84 断言＝注记级零行为 零 REA job 零新 E-ID；验证＝check EXIT=0＋套件 menu_chatroom_countdown_e0341 17/17＋lib menuflow:: 148/148＋glue:: 222/222＋rustfmt 幂等＋行尾守恒；R229 MENU-EV34／R228 MENU-W22／R227 MENU-EV33 随注） | 菜单线 | 轮流水见台账正身；轨道前沿见 docs/tracks/tr-prefs.md |
| 对局玩法纵深驱动窗台账 | R307（2026-12-13）：WSIM-EV28 对局线精化面续取证窗（W24 R306 沿留选批五件全闭＝①FUN_6f1e3d90 native 名＝GetPlayerScore（e0327 引用闭）＋selector 头部全形＋勘正候选二件〔「表项 0x18 不可达」证伪＝sel 0x18 双门皆过正常命中 FUN_6f24d5b0／「6f1e3f50 直返 0 块」正名＝共享尾声块返 0 语义〕＝②sel→getter→业务名全表 25 出口闭＝CPlayerWar3+0x250/+0x254/+0x258 三域业务名定谳＝HEROES_KILLED/ITEMS_GAINED/MERCS_HIRED 计数＝③兄弟 getter 族语义闭＝+0x2d0 委托五件＝固定尾跳非虚表槽读→单位事件统计列表两计数列＋链读族十件＝0xcccccccd+shr3=÷10＝分数内部×10 十进位表示＋复合三件＝④容器域身份闭＝0x6f312415∈FUN_6f3123e0＝0x304 步长槽记录拆卸体〔ev41-a resolve 权威定谳；CC 回扫候选 FUN_6f3122c0 纠正为邻座姊妹体 map-name 装载体＝resolve 为准先例又一例〕＋FUN_6f1c3200 形闭＝⑤FUN_6f29d8c0 十状态 SetText 控件句柄链精化闭＝SetText 通道 6f090b00→Ordinal 组装→FUN_6f0aa130＝CTextFrame::SetText＋控件链六帧集 vt+0xd0 隐藏/+0xd4 显示＋[this+0x294] 状态缓存；e0250 面＝FUN_6f1ccf30 gs×owner 核体级闭＝谓词三兄弟＋[-0x20] 特殊单位候选源闭＝FUN_6f272370/380 双槽取器对偶＋FUN_6f651540 门返回面闭＋arg9 中段零读维持＝e0340 增补十八＋e0250 增补二十四；REA ev41-a 7 调用 6 正结论零 isError＋零桥探针 127/127 双跑同哈希；零 crates 纯取证；R306 WSIM-W24／R305 CAM-OVLEMPTY-W／R304 CAM-PLACEMENT-W／R303 WSIM-EV27 随注） | R306（2026-12-13）：WSIM-W24 EV27 定谳面消费窗（消费 8669d3a6＝e0340 增补十七＋e0250 增补二十三＝EV27 五件定谳面按承载域落注＝①FUN_6f29d8c0 34 槽对象身份＋逐槽业务名全表〔31 键串 BNET_TOURNAMENT_*＋3 格式碎片＝.data 内联 ASCII 串字面量非指针槽〕＋域精化勘正候选〔本臂＝BNET 锦标赛面板文本施加域；0x6f29＝Options 域裁定维持〕落 unit_attrs::mod 头注新㉒段＝⑳段「逐槽业务名 34 项按需沿留」收口②0x6f24 五 getter 站对象类归属全闭＝CPlayerWar3 域定谳〔E8 census 13 站×REA callers 三容器 {6f1e3d90 native selector/6f2c2790 五读装载体/6f30db70 本机 id dump 体}〕落 economy.rs 承载段升级③'turret' 串表闭合＝全文件唯一命中 "bone_turret" 内子串〔独立 turret 串不存在〕落 attack_chain.rs 0x6f48 段收账⑤FUN_6f373c00 分桶内层全形精化〔9 参形分域/arg5=预算 0xc 坐实维持/三计数 pass/分桶键=[unit+0x30] 类型 id/循环变体四支〕落 mod.rs㉒段＋motion_pathfind.rs EV27 对账句＝④FUN_6f7178d0 尾环 pre-loop guard＝render 域窗裁定域界外零触碰只登记＝注记级零行为；班中两度让号实取 R306〔CAM-PLACEMENT/CAM-OVLEMPTY 先落库占 R304/R305〕；验证＝隔离树 check EXIT=0＋lib 1128/1128＋同域五套件 86/0＋rustfmt 幂等＋行尾守恒；R305 CAM-OVLEMPTY-W／R304 CAM-PLACEMENT-W／R303 WSIM-EV27／R302 CAM-OVLGATE2-W 随注） | 对局链 | 轮流水见台账正身；轨道前沿见 docs/tracks/tr-battle.md |
| 世界场景渲染纵深驱动窗台账 | w44 第87轮（2026-12-13）：RENDER-EV-87 E-0223 新沿留续取证窗（消费第 86 轮沿留 (b″)(d″)(e′)(f)(g)＝(d″)(f) 全闭＋(b″)(e′) 大面收口精确沿留＝①(b″) 帧侧侵入链三臂全谱＝CSimpleFrame ctor 直呼 FUN_6f0b85f0（+0x178 链插入·去重 walk）＋SetTop callers {ctor, FUN_6f0ba730 网格格位体}＋守卫 FUN_6f0b94c0 四通道全零＝运行期派发；三插链体节点分配直呼 FUN_6f04d150(1,"SIMPLEFRAMENODE") 具名池＝85 轮「分配原语两形 7600/7890」读法勘正；SetTop vt+0x2C 槽11 虚调站 0x6f0ba161∈SetTop＝e0313:570 失配归属勘正＋e0225 未决③勘正候选成立②(d″) 全闭＝批槽 obj 惰建站 FUN_6f0c07c0→FUN_6f0ceb50 全形＝Ordinal_401(0x30,"AUCGxStringBatch") 新建＋[obj+8]=TAllocatorHashTable<BATCHEDRENDERFONTDESC,HASHKEY_NONE,96>::vftable＝obj=CGxStringBatch 池块＝跨域共享 join（CTextTag 域 0x6f876550）③(e′) X=CTexTexture 在库 join＋tex+0x8C 非零装载站全谱静态零＝装载归运行期＋+0x74 分域辨明＝CSimpleRegion 域 parent（FUN_6f0bf740 新钉）／CSimpleFrame 域旗语义并存＝e0223 未决②收口④(f) 全闭＝ev34-g 在库 raw 支路直证＝tilebit≠0 支 AND 0xfffffffb 平铺批 0xb／OR 0x4 回置非平铺 0xf＝84a 支路归属勘正成立＋消费端谱 join＝bit2=DepthFunc：平铺 0xb→ALWAYS/非平铺 0xf→LEQUAL；ev40-a..f 六 job 26 调用零 isError＋零桥探针双跑同哈希；零 crates 纯取证；第86轮 RENDER-EV-86／第85轮 RENDER-EV-85／第84轮 RENDER-EV-84a／第83轮 UI-BLEND-A-FIX-W 随注） | w44 第86轮（2026-12-13）：RENDER-EV-86 E-0223 新沿留 (a′)–(d′) 四件续取证窗（消费第 85 轮沿留 (a′)–(d′)＝(a′)(c′) 全闭＋(b′)(d′) 大面收口精确沿留＝直发轨类归属勘正 CHighlightFrame＋池回调/stub 农场定谳；ev37-a..f 六 job 30 调用零 isError＋零桥探针 probe_e0223ev86_tracks 双跑同哈希；零 crates 纯取证；沿留 (b″)(d″)(e′)(f)(g) 移交第 87 轮；第85轮 RENDER-EV-85／第84轮 RENDER-EV-84a／第83轮 UI-BLEND-A-FIX-W 随注） | 世界渲染线 | 轮流水见台账正身；轨道前沿见 docs/tracks/tr-render.md |
| 音频与资产装载驱动窗台账 | 轮 35（2026-12-12）：AUDIO-W15 缺省支面注记消费窗（消费 ce98604f＝AUDIO-EV13 增补㉔⑤ 消费候选兑现＝负缓存语义注记＋Water 标签递归作名面注记级对齐＝splatkeys.rs 五处注记〔write_default 负缓存承载段/头注④ 旧句收口/头注窗清单补 AUDIO-W15/splat_audio_label 递归作名未承载登记段/NodeNotReady 可观测出口随注〕；audio_splatkeys_e0279 28/28＋audio 同域 12 套件 108 测 0 红；零 REA job 零新 E-ID 零断言改动；轮 34 AUDIO-EV13／轮 33 AUDIO-W14 随注） | 轮 34（2026-12-12）：AUDIO-EV13 写方缺省支（SUCK/NULL 节点）同名交互取证窗（消费 f4d574ab＝AUDIO-W14 消费注记十五③ 沿留句收口＝与增补㉑ V6–V10 读侧同名族对偶的写侧面＝FUN_6f762ef0 缺省支站级全序转录〔intern 名＝被查名＝负缓存承载〕＋查询侧同名交互〔负缓存二问不再重解析＋Water 标签 ext1 作名查询#2〕＋语料普查〔SUCK 三列全零不可达＋Water="NULL"×2 FWR0/FWR1 可达〕＋模型向量族 D1–D6 G1/G2 门全绿；探针 75/75；零 REA job 零新 raw 零 E-ID 零 crates；轮 33 AUDIO-W14 随注） | TR-AUDIO（+E-0130 光标 skin 半条） | 轮流水见台账正身；轨道前沿见 docs/tracks/tr-audio.md；AUDIO-EV4（轮 15）＝沿留四项清账＋E-0129②收口＋列映射勘正 |
资产纵深窗记录（非逐轮台账）：`w38-asset-partlight-20261119.md`、`w40-asset-depth-driver-20261120.md`（TR-ASSET 前沿依据）。

## 待核清单

只登记矛盾原文与对照口径，不改证据事实；裁决后删行。行号=归档档 `docs/old/TRACKS-archive-20261123.md` 内标注的原行号。2026-12-10 DEVCOL-WB 文档账目窗已消行 5、9（用户令审计：索引开发列「未开发」47 条逐条核＝27 条代码已引用其事实而开发列未回写，本窗回写「部分」并在 27 个详情档追加消费注记〔引用边登记，非新实现声明〕；E-0182/E-0265＝行 5 (a)(c)、E-0071＝行 9〔核对结果：消费方为 dialog 装配族，非 E-0091〕；依据与读数见任务记录 `.zcode/plans/evid-devcol-writeback-20261210.md`）。2026-12-09 AUDIO-EV2 窗已消行 10（音频台账行 34 勘正 e0278.md→e0280.md，轮 13 节存证；归属=音频窗）。2026-11-24 合并已消三行+w42① 已消行 11（E-0300 增补四 P 翻案裁决回写，归本窗）：原行 4（E-0110/0115/0117 索引补登随 67ca4d2a 落位）、原行 5(d)（E-0301 开发列已改「已落码」）、原行 12（w41 R8 台账节随合并入档）。2026-11-26 文档账目窗已消两行半（git log/证据档可证裁决）：原 #6（E-0297——索引开发列已改写「待消费（入带通道=下一向量；转换站已证见增补列）」、增补列明记「11-22 运行期⑨带分组证伪+⑤销案」，矛盾已被索引层吸收）、原 #8（E-0294——索引开发列已回写「已落码（11-25 四事实全消费）」随 7d7decaf、TR-FONT 节注明「串档面是否已消费待核」项随刀闭）、原 #5(b)（E-0245——索引开发列已回写「已落码（tick_exec 四族容器二十四臂，2026-11-17）」）。2026-12-12 EVIDENCE-INDEX-W4 已消现行行 8（tr-battle 前沿行矛盾：对局窗 f22ffcbd WSIM-EV11 已按台账 R246 重写前沿行；该行所记「总览行轮流水末轮＝R216」为拆分迁入存档段〔新轮不写此处〕非活矛盾）。

| # | 位置 | 原文/现状 | 对照口径 | 归属 |
|---|---|---|---|---|
| 1 | 归档 TR-AUDIO 行 243 | 行首「2026-11-18 **E-0285** 已闭合挂号（同窗轮 5…）」，行尾「详 e0283.md」；内容=音频旗标→位值全表+da10 asm 裁决 | 索引 E-0283=「音频旗标位域表+播放核 asm 裁决」；E-0285=「渲染对象段/趟写方+filter→blend 断点」（挂号行在归档 TR-RENDER 行 194；其取证批 job/摘要前缀沿用 e0283-*，如 `evidence/summaries/e0283-render-writers.txt`） | E-0283 归属窗（疑 E-0285 为误写） |
| 2 | 归档 TR-RENDER 行 190/191、189、187 | E-0286（U-NAV 导航残余）、E-0287（21/22/23 slot55 对表）、E-0289（Options 偏好→控件初值装载域）的取证/消费行记在 TR-RENDER 节 | 域属 TR-GLUE/TR-FDF/TR-PREFS | 取证窗/菜单窗裁决是否迁轨（范围行已按域互链） |
| 3 | 归档 TR-BATTLE 行 453–455 | E-0276（菜单模型动画求值/骨骼调色板/相机）挂号与消费行记在 TR-BATTLE 节 | 域属菜单模型（TR-RENDER/TR-ASSET） | 同上 |
| 7 | 菜单台账第 37 轮续 | 「E-0234④ 勘误候选：DAT_6fbee648 静态读=数学常数区（栈基址或经指针间接）」 | 索引 E-0234 状态「已验证」、增补列无对应 token；`docs/evidence/e0234.md` 无 11-22 增补 | E-0234 归属窗 |

---

## 未归线暂存

历史条目随触及补挂；以下为建档时未定归属者（不改证据事实，仅登记待归类）：

- E-0021/0055/0058（CLayer/AUGATEWAY、构造基族+PROFILE/FileCache、Storm 序号族收尾）——倾向 TR-GLUE 数据面/TR-STORM 交界。
- ~~E-0130 光标 skin 消费面半条——倾向 TR-ASSET~~（**2026-11-18 w24 已消费落码**：SkinSet 解析面+mdx 资产名链〔cursor_skin_e0130 2/2〕归 TR-ASSET；运行期装载/切换=未决⑤⑥ 沿留；覆盖序清单半条已挂 TR-STORM）。
