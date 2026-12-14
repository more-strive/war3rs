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
| TR-BATTLE 对局链 | P2 | 对局 HUD/命令/JASS/地图/镜头/录像/运动/输入/生产/AI 各域批量取证+落码持续推进；轮流水 2026-12-10 迁 docs/tracks/tr-battle.md（迁入时最新=R216 FHRES-W 消费注记十六，E-0313） | 前沿与下一入口见 docs/tracks/tr-battle.md（前沿行现读 R321＝CAM-WATERROW-EV〔tr-battle 顶部流水首行＝水行 id 选择源取证与 R318 沿留①销案〕；R320 WSIM-EV31'／R319 CAM-WATERANIM-W／R318 CAM-WATERWIRE-W／R317 CAM-OWNERTEAM-W／R316 WSIM-W27／R315 WSIM-EV30／R314 CAM-GSHADE-W 订正笔〔R306→R314〕／R313 WSIM-W26／R312 CAM-TSMMAP-CLOSE 随注，12-14） | 见轨道档 |

## 台账末节索引

驱动窗台账在 `.zcode/plans/`，逐轮追加；下表按各台账末节回填（2026-11-26 文档账目窗核对：菜单行按台账末节〔含账目窗代录的第 51 节〕重写、对局行按 R32 重排、世界渲染行按 w43① 更新）。未覆盖轨道：TR-SHELL/STORM/FDF/WIN/PREFS/SAVE/NET/HARNESS（前沿行按轨道档记录与索引开发列写）。2026-12-10 拆分：下表只留指针与末节一句话，被瘦身的巨格轮流水原文入 `docs/old/TRACKS-archive-20261210.md`（正身=`.zcode/plans/` 各台账文件；末节按台账真身回填）。

| 台账 | 文件 | 末节 | 覆盖轨道 | 一行现状 |
|---|---|---|---|---|
| 菜单还原对拍台账 | `menu-parity-ledger.md` | R238（2026-12-13）：MENU-W27 E-0341EV18 定谳面消费窗（消费 dc2d3de9＝EV18 事实E18-①–⑧注记级零行为＝794ad0 上游 7abce0 会话泵分派器＋7b28f0 57 case 臂族全枚举＋7a1640 Warden 上行记录发送体＋8472d0 会话收尾状态分派器＋885370 Warden 模块变换链＋885560 "%02x"×16B→".mod" 构造器与 slot1/2 消费体＋slot36=0x6f84fd80 四表全同＋0x6f7ab300 三通道静态零引用孤儿＝落注五面 {w3gs.rs OP_STATE_PAIR_51 EV18 join＋lan.rs EV17 行内三收口与 EV18 块＋countdown.rs 档头接 R238＋lan_net.rs 零触碰＋套件档头四处/T20 两断言消息精化/T21 新增七组 110 项机械锚＝消费探针 110/110 双跑同 digest}＋跨轨 join 提示 {2522a0,2521a0} 已由 E-0319/turnsync.rs 闭合＋域外既定登记维持；定向 menu_chatroom_countdown_e0341 21/21（T1–T20 零回归＋T21 新增）＋lib menuflow 148/148＋glue 222/222＋cargo check -p war3 --lib EXIT=0＋rustfmt 幂等＝全量未跑〔多窗口令〕；R237 MENU-EV38／R236 MENU-W26／R235 MENU-EV37／R234 MENU-W25 随注） | 菜单线 | 轮流水见台账正身；轨道前沿见 docs/tracks/tr-prefs.md |
| 对局玩法纵深驱动窗台账 | R321（2026-12-13→14）：CAM-WATERROW-EV 水行 id 选择源取证窗（单 job ev52-a 5 调用零 isError；R318 沿留①销案＝e0300 增补二十一＝FUN_6f7064d0 CWaterDB 单例惰初始化＋FUN_6f72c250 哈希桶行缓存原语＋FUN_6f727df0 callers 恰 4 全水体消费链自身〔无外部 id 写方站〕＋语料全行清单 Water.slk 13 行每 tileset 字母恰一行 ×Sha〔无深水行〕→产品 lookup_with_fallback(tileset,mode) 选行面与引擎同效销案；残余＝哈希键串 ECX 线程源头未逐体追；定向 render_terrain_water_e0300 11/11〔WATER-ROW 全行清单＋selected-C=CSha 锚〕＋rustfmt 幂等＝纯取证零行为面＝全量未跑〔多窗口令〕；R320 WSIM-EV31'／R319 CAM-WATERANIM-W／R318 CAM-WATERWIRE-W／R317 CAM-OWNERTEAM-W／R316 WSIM-W27／R315 WSIM-EV30 随注） | R320（2026-12-13）：WSIM-EV31' 对局线沿留续取证窗（接替前死窗 WSIM-EV31；REA ev31b-a..e 五 job 74 调用零 isError＋零桥探针 98/98 双跑同哈希 1af91212…a4f0；纯取证零 crates；WSIM-W27 R316 沿留四静态面全清账＝e0340 增补二十一＋e0250 增补二十七＝①勘正 EV30＝FUN_6f50b1d0 6B 为 'AHer' 4CC 常量返回器＋0x6f248b20 118B 回调体七道过滤门与 6f24a530/6f1bde60 写槽闭②FUN_6f24d5e0 新 caller 两站 {6f3a56d0,6f1e5b40=GetTournamentScore}＋FUN_6f24bee0 282B 引闭并勘正 e0266:69 伪码读法③勘正 EV30＝FUN_6f689700(race_id) 经三 24B wrapper＋FUN_6f668de0 种族表求已启用升级 maxlevel 总和④type5/9 九容器深形全闭＋订正单读实为 6＋新钉 FUN_6f218eb0 +0xC8 type9 谓词再分类 3 容器成对〔真单读仅 3 UI 容器〕＋FUN_6f248af0 三通道零引用负结论＋6f24d7b0/d8a0 新 caller 11 站全归 8 容器＝全量未跑〔多窗口令〕；R319 CAM-WATERANIM-W／R318 CAM-WATERWIRE-W／R317 CAM-OWNERTEAM-W／R316 WSIM-W27／R315 WSIM-EV30 随注） | 对局链 | 轮流水见台账正身；轨道前沿见 docs/tracks/tr-battle.md |
| 世界场景渲染纵深驱动窗台账 | w44 第94轮（2026-12-14）：RENDER-EV-94 E-0223 (d″) 池域残面全收口取证窗（REA ev50-a..d 四 job 64 调用零 isError＋零桥探针 153/153 双跑同哈希 f8d26179…6a6；纯取证零 crates；第 93 轮沿留①–⑧静态面全量闭合入 e0223 增补节＝①6f0deb70 152B CGxString 回收原语〔尾跳 JMP 6f0d75e0 unhash〕＋d06b0 三 61B TSExplicitList 析构体②6f0e0b70 121B 零 ECX 读入＋0x6fbbd360=全局 TSHashTable<STRINGVIEWMATRICES> RTTI 与 0x90B 节点闭③6f174d50 29B 关机编排＋唯一 E8 caller 0x6f02773d∈FUN_6f027700 顶层闭链〔e0279:674 假阴性勘正素材〕④6f0d8740＋IGXUTEXTLINE 拆机对 {ce0d0,ce3f0}⑤d57a0 三 144B 内嵌哈希表析构体 RTTI＋e0e30〔e0077 勘正素材〕＋d5d80 三 imm 站⑥TSExplicitList 12B 桶条目 {+4,+8}=内嵌哨兵 TSLink 四面对拍双域统一⑦.data 七池锚带＋8 连 CRT/atexit＋CGxString 活跃/空闲双链辨明＋6fbe3b74/78 恰 5 站闭环⑧五模板析构/drain 容器＋九体双通道静态零引用＝全量未跑〔多窗口令〕；第93轮 RENDER-EV-93／第92轮 RENDER-EV-92／第91轮 TEAMCOLOR-PI-W／第90轮 RENDER-EV-90-C 随注） | w44 第93轮（2026-12-13）：RENDER-EV-93 E-0223 (d″) 池家族面续取证窗（REA ev48-a..d 四 job 41 调用零 isError＋零桥探针 213/213 双跑同哈希 89a5a4cd…903；纯取证零 crates；第 92 轮沿留①②③⑤⑥⑦⑧收口入 e0223 增补节＝②FUN_6f04d1f0 21B 具名池 freelist push 原语〔RET 0xC 双零保留槽＝cookie 问句收口〕＋池管理器 0x6fbba1d0＋CDataAllocator.cpp 具名池家族定谳①FUN_6f0d75e0 全局哈希摘除+回收链 push＋FUN_6f0d06b0 叶原语③FUN_6f0cdbb0 asm 级桶表 unlink-all＋容器 free⑤ceb50 慢路全形＋callers join⑥[0x6fb66568]＝同链双头锚复用链定谳⑦cf420 唯一 caller 6f175df0＋六 callee 全体级＋9441e0 域序 join⑧虚调 ECX 双语境定谳＝cfa80 重载非直传〔第 92 轮「穿线直传」勘正〕④6f0ce2c0/d02b0 表归属双通道负结论＝全量未跑〔多窗口令〕；第92轮 RENDER-EV-92／第91轮 TEAMCOLOR-PI-W／第90轮 RENDER-EV-90-C 随注） | 世界渲染线 | 轮流水见台账正身；轨道前沿见 docs/tracks/tr-render.md |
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
