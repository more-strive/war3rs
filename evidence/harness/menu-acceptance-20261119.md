# 菜单还原验收材料包（D6）——2026-11-19 菜单驱动窗 w26 编制

> 交付对象：用户。口径：「和 war3 一样」=证据闭合+机械对拍（headless 帧/
> oracle 哈希），非截图观感；禁视觉模型/OCR。**最终「菜单还原完成」宣告
> 必须等本包真机项回绿**。
>
> **w37 收口轮更新（2026-11-19）**：Options 控件对表+坐标命中双入口
> （E-0289②）/Campaign BackButton 两跳返回+Skirmish Play→装载屏入口
> （E-0286④——24 屏逐页矩阵 ⛔ 清零三枚：屏 1 入口/屏 5 Play/屏 7
> BackButton）；REPRO 新基线 `f305b5f9…6a16a78`。
>
> **w42 收口轮更新（2026-11-20）**：Logo 证据面三项推进——**透视 fov 单位
> 闭**（E-0297⑱：+0x114 三形穷尽普查=文件 CAMS fov 位级浮点〔弧度域〕，
> perspective_e0295 公式面〔w34〕+单位面双闭）/**装载记录 asm 复核**（E-0297⑰：
> 3 dword→条目 basis 末三槽逐字零算术）/**Logo 模型 PIVT≈零**（E-0297⑲ 双跑
> 同哈希——模型无自定位）⇒ Logo 落屏仅剩**条目平移值一项=运行期观察面**
> （⑤ 静态六轮穷尽〔w34 四轮+w42 三轮〕停追，观察配方在档）；全量门
> 279 套件 **2810/0**+REPRO 新基线 `16497788…01bb461`。
>
> **文档账目窗更新（2026-11-23）**：本包「四」的 D1..D5 口径为 w42 收口轮（2026-11-20）快照；其后 w45..w50 六轮改动呈现/渲染面（台账第 32-37 轮无 DoD 复核块），w51 第 38 轮为纯取证（view 基构造链体级，E-0295 增补注记五，消费刀未落），菜单像素面以用户 2026-11-22 目测「还是不对」为准。REPRO 新基线 `4c348ef51d07a984b8484c0af7ec8a17ad35d4b5e7e4d4ee0d4a91309f10f404`（source-commit `b8146ec7`；纯文档窗重打，二进制面较前基线 a30dcf66 的变化来自其后 10 笔提交入产物）。
>
> **第 39 轮复验基线更新（2026-11-23，菜单线复验基线窗·只验证零码；与上一条为平行两线——本机未推送，见台账合并注记）**：
> 全量门 284 套件 **2844/0**+build EXIT=0；预览包特性集补充门 7 套件
> **78/0**（默认门禁不含的 feature 门后面）。REPRO 在档口径双跑 match，
> **但第二跑=cargo 空比对**——同源强制重链接三次三哈希（差异仅 24 字节
> =PE 时间戳+PDB GUID，代码/数据逐节哈希相同），逐位可复现性**实质未验**。
> 像素差距三项读数与第 37 轮持平（上带我方 14–17 vs 参考 135–173）。
> 基线换 main `fb8c2d82`/REPRO `faaa6080…`。详见台账第 39 轮。
>
> **第 40 轮复验更新（2026-11-24，菜单像素面复验窗·只验证零码；aspect 轴序修正 a4b6b4b8 落 main 后首次复测）**：
> aspect 修正**已按契约生效**（修正前后首帧 69% 像素不同；亮度剖面拟合尺度纵向 1.370/横向 0.780≈契约隐含 1.3703/0.7708）
> 但**天空带仍未入画**（上带三格我方 15.8–16.0/6.7–6.8/19.4–19.6 vs 参考 135.3/173.4/140.9，中格恶化）⇒ D2 仍红、aspect 非主差距主因。
> REPRO 同型（紧连 match=空比对；强制重链接三链三哈希，仅 20/24 字节链接元数据；另=构建目录路径入包）。
> 预览包基线换 source `1a505323`/REPRO `fd649b09…`；本轮未重跑全量门（任务书未列）。详见台账第 40 轮。
>
> **第 42 轮更新（2026-11-24，菜单像素面同相位对拍与运行期相位观察窗；B1 诊断参数落码+运行期臂 1 次启动〔用户明确同意〕）**：
> 预览包基线换 `ad9e3443…71370e`（source `b3d5775f`；本机 RTX 3060/target2 构建；A3 校准参考侧五项读数+bright 238,508 精确复现在档值）。
> **A1 事故如实注记**：`war3rs.ps1` package-milestone 写死读 `targetelease`，而 `.cargo/config.toml` 已钉 `target-dir="target2"`
> （24630e50）⇒ 脚本把第 39 轮旧产物（`faaa6080`）当新包拷入 dist 并写了不实 source-commit、REPRO「match」=旧vs旧空比对；
> 本轮手工纠正 dist=`ad9e3443`，**war3rs.ps1 路径失配=报备待修**（非本窗码改范围）。候选⑤（对拍帧相机相位）**我方侧证伪**：
> `--time-offset` 诊断参数（工程面）把相机精确置 Stand Alternate（DUMP-CAM 实证）仍无天空（上带 luma 23/19/18 vs 参考 135/173/141）
> ⇒ D2 红的根因转我方穹顶渲染面（geoset[14] GPU 零贡献 vs CPU 光栅 100%）+参考图相位来源两问；运行期臂：CCamera **near=331（文件域）定谳**、
> 运行期注记二「near=100」=误读 +0x8c（轨 id1 ctor 缺省）、up≡ẑ 运行期证实、234s 相位时间线零切换（E-0297 运行期注记三；第二跑征询=用户裁决不跑）。
> 全量门 287 结果块 **2912 passed / 0 failed**（第一轮 EXIT=101=本窗 game_client 编辑事故，修复后二轮绿——台账第 42 轮坑实录）。详见台账第 42 轮。

> **第 44 轮更新（2026-11-25，菜单天空根因消费窗·台账第 44 轮；开发机 Intel Arc 130T/Vulkan，零 War3.exe）**：
> 天空缺失根因①**定谳+落码**：(a) **GEOA 可见度门**——角层两模型（TopLeft 79/TopRight 57 geoset）把全部屏幕面板装在一件模型里靠
> KGAO 可见度轨分屏，装载态（SEQS[0]=Death，E-0302）下应仅 TL 7 件/TR 11 件可见，旧路径 136 件全画=各屏面板叠压主菜单背景
> （`render/geoset_anim.rs` 落码，E-0235 刀8+E-0276②+E-0235㉗+E-0274③④ 消费链）；(b) **呈现面通道序勘误**——`--dump-frame`
> 落盘=呈现面原始字节，实证 surface=**Bgra8Unorm**：第 39..42 轮读数 R/B 对调成系统性误读（帧字节与 sha256 口径不变）；
> (c) **near=331（文件域）消费+投影 z 域适配**（E-0295 注记八；`CAMERA_NEAR_RUNTIME_100` 退役）。
> D2 复判（BGRA 真序）：t=0 上带 **74.79/27.11/56.74**（修复前 16.26/6.45/18.99——穹顶入画+隐藏面板退场，变化有证据链）；
> t=110000（诊断相位）103.95/86.71/57.18。**仍红**：c1/c2 未达参考（135–173），残差归已登记证据洞——趟色/基色/标量/帧字节
> 亮度链（E-0274 B-窗接口+E-0233② Background alpha 0.5 逆数）+菜单路径灯光值（E-0274⑥）+模型带混合档菜单绑定站
> （E-0290 增补：fmt 链定谳、观测面恒 2、精确站未及）。穹顶三件 GPU 零贡献之说作废（单画覆盖 81.7%@t=110000）。
> 基线：隔离树构建（HEAD bbb6c8e5+本窗 8 文件）`84a239a4…b1b86f`；全量门见台账第 44 轮。参考图相位来源问句消解
> （参考图与 Stand 相位自洽——E-0295 注记八㉓勘正）。

## 一、headless 对拍清单（本机已绿——逐面可复验）

基线：预览包 main `b3d5775f`（2026-11-24 第 42 轮窗，本机 target2 构建 `ad9e3443…71370e`；前基线
`1a505323`/`fd649b09`〔第 40 轮〕、`fb8c2d82`/`faaa6080`〔第 39 轮〕）；全量 `./war3rs.ps1 test` 第 42 轮实测
**287 结果块 2912 passed / 0 failed**；
补充门（预览包特性集 `render fontraster win32`——**非项目定义
门禁**，覆盖默认门禁 feature 门后的 7 套件，含本表行 13/15/17/20 引用测试）
`cargo test -p war3 --features "render fontraster win32" --test …`×7
**7 套件 78 passed / 0 failed**。

2026-11-23 文档账目窗复核：全量 `./war3rs.ps1 test` **未取得绿**（main `b8146ec7`，共 8 轮均 rc=101：构建期 LNK1104 随机拦截测试目标链接——累计 24 个不同目标、零套件出结果，逐目标单建均成功；与对局台账 R26 同源环境面，target/ 杀软加白仍待用户手动；日志留 `.local/doc-accounting-20261123/full-test-*.log`）。

| # | 对拍面 | 机械验面 | 状态 |
|---|---|---|---|
| 1 | menuflow 集成（15 屏+键鼠+设置持久化+退出链+背景模型） | menuflow 套件+preview_runtime | 绿 |
| 2 | **全屏导航 e2e 三链**（SP ViewReplay 全链 0x2c0→case0x16 布防→0x1a 到期 SetScreen(13)/MM case0x1c kind1 延迟 8→0x19→SetScreen(8)/MM case8 门序两态） | evtrt tests（第 4 轮刀） | 绿 |
| 3 | **24 屏处置矩阵**（单一源 UNSUPPORTED_DISPOSITIONS+机械验面 screen_disposition_matrix_d1：16 支持屏+19/20 接线+17/18 模态+16 外域+21/22/23 Slot55Verified） | screenmgr_closure | 绿 |
| 4 | 段表/PTYP→mode（E-0285e 跳转表：PTYP4→mode3→GL_TRIANGLES） | drawpass lib+drawpass_e0274 语料 5 测（菜单 8 模型真档锚） | 绿 |
| 5 | Options 偏好初值装载（E-0289 32 序点表+OK 11 对双向互证）+OK/Cancel 反转闭环 | opttabs tests+p0_pages | 绿 |
| 6 | CLoading 装载帧泵（预算三分支+双投机械形+槽55 算式） | loadingpump tests | 绿 |
| 7 | TeamSetup/PlayerSlot/QR 模态/滚动泵/CTitle 绘制序 | menu_de_consume_e0277 等套件 | 绿 |
| 8 | **重打包 REPRO** | `war3rs.ps1 package-milestone` 双跑 match `fd649b09…8832`（第 40 轮 2026-11-24，source `1a505323`；前基线 f305b5f9→16497788→5b31fbb3→faaa6080〔第 39 轮，他机〕→fd649b09 随窗推进——他窗 lib 提交入产物，非回归；合并前本机未推送线另有 `4c348ef5`〔source `b8146ec7`〕一打，随 2026-11-24 合并收编；基点 dab0939c 隔离树包=`f02a2a07…`；**第 42 轮**：`ad9e3443…71370e`〔source `b3d5775f`，target2 构建——并定谳 war3rs.ps1 读 `targetelease` 的拷贝失配事故：脚本 REPRO「match」=旧vs旧空比对，dist 手工纠正〕） | 在档口径 match／**实质未验**（第二跑=cargo 空比对；同源强制重链接三次三哈希，差异仅 20/24 字节链接元数据、且构建目录路径入包——台账第 39 轮未决①/第 40 轮补注） |
| 9 | 证据账目 | EVIDENCE 300 条两级制+evidence_index_format 5/5（2026-11-23：补登 E-0110/0115/0117 三行+开发列联动十行；第 39 轮机械核：升序无重，末条 E-0301） | 绿 |
| 10 | **模型几何真实提交路径**（w30 刀1：ModelMesh 段表=geoset_segments 单一源；菜单 8 模型索引词数=Σ文件索引无条带放大） | model_mesh_segments_e0285（真档锚 4 测+GL 族分解钉值） | 绿 |
| 11 | **四元数插值公式**（w30 刀3：slerp 阈值 0.9 两支+squad 球面 Hermite+lt 空桩分派——E-0235 ao 定谳消费） | anima lib 位级测（22.5° 中点/翻转/端点/退化自洽） | 绿 |
| 12 | **Options 偏好初值生产接线**（w30 刀4：屏3 槽55 构建尾 38 事件装载→ok_values 单一源） | game_client_menu::menu_options_prefs_init_at_build | 绿 |
| 13 | **Logo 装配链**（w30 刀5：MainMenuLogo_V1→war3skins→.mdx→quad 结构门；绘制=CSpriteUber 几何 E-0134 未决结构化沿留） | game_client_menu::menu_logo_sprite_assembly_chain | 绿（链）/沿留（绘制） |
| 14 | **材质透明 GPU 通道**（w30 刀6：filter 剥位→blend 六表+alpha test——逐档管线；菜单语料剥位域 {0,2,4} 锚） | model_mesh_segments_e0285::menu8_filter_mode_stripped_domain | 绿 |
| 15 | **悬停/按压三态色**（w30 刀7：E-0275⑤ 真值表出字侧——按压高亮白/悬停不触发〔语料无 0x200=原版一致〕） | font_atlas_e0224::press_highlight_corpus_selection+e2e 行 | 绿 |
| 16 | **背景相机键轨动画**（w30 刀8：KCTR/KTTR 逐帧采样+set_camera） | model_mesh_segments_e0285::menu_bg_camera_tracks_anchor | 绿 |
| 17 | **版本串帧**（w30 刀9：代码建帧 "1.27.0.52240" BOTTOMRIGHT+FRIZQT@0.015） | game_client_menu::menu_version_text_frame | 绿 |
| 18 | **角层 band 正交**（w30 刀10：FUN_6f0d30f0 转录+固定相机退役——域锚 x/y∈[0,1]+z∈(498)⊂[0,500]） | ortho_e0233_formula_pins+corner_model_coord_domain | 绿 |
| 19 | E-0293/E-0294 取证（agent）：正交投影公式+安装环八站+串源链 | 摘要 33/33+30/30 双跑同哈希 | 在档 |
| 20 | **CJK 字体接管**（w30 刀11·用户基准裁决：dfst 装载+帧名 miss→接管——菜单中文 dfst 字形出字） | game_client_menu::menu_cjk_font_takeover | 绿 |
| 21 | **Options 控件对表+坐标命中双入口**（w37 R1：槽55 13 屏扩表 14 行+case0xe 档位派生+复选点击翻转——E-0289② 三方机械锚） | slot55 options_table_shape+optsedit 4 测+menuflow options_direct_controls_click_hit_mapping | 绿（组合证）/真矩形沿留 |
| 22 | **Campaign BackButton 两跳返回**（w37 R3：case0 mode 域+arm 0x13→拆卸支 arm 0x15→直切 4——E-0286b×E-0191） | menuflow campaign_back_button_two_hop_return | 绿 |
| 23 | **Skirmish Play→装载屏真实入口**（w37 R3：启动体 FUN_6f2848d0→SetScreen(1)+CLoading 懒建+队列种子——E-0229/e0212j） | menuflow skirmish_play_enters_loading_screen | 绿 |
| 24 | **24 屏逐页矩阵 ⛔ 清零三枚**（屏 1 正常入口可达/屏 5 Play 装载入口/屏 7 BackButton 返回——w33 七未决中 ①②③④⑤⑥ 闭，⑦=P3 外域） | 上述 21..23 e2e+matrix 行改判 | 绿 |

## 二、差异报告（沿留深度语义注记——不阻塞验收面，逐项有档）

| # | 项 | 证据态 | 影响 |
|---|---|---|---|
| 1 | FUN_6f13ac00 趟设置站细体（blend apply 最终形状） | E-0291 未决①（链路已锚） | 装配消费不阻塞；深度语义 |
| 2 | HMATERIALDATA 七域↔趟记录 0x2c 四域对接序 | E-0290 未决② | 同上 |
| 3 | SP case0x15/0x16 投递源 | E-0286④ 收窄定谳：投递方=媒体完成带（FUN_6f186a90→vt+0x5c/0x60）=E-0297 未决⑤ 同域（w34 四轮停追） | 消费端 case0x16 显式承载在库 |
| 4 | DialogButton 逐钮绑定（装配期注入） | E-0272⑤改判归 E-0178/fdf 装配域 | 值域已闭 |
| 5 | 16 BattleNetChatroom 退场 | 体级负结论（外域驱动） | D1 待外部位合法态 |
| 6 | 角层/Logo 像素装配消费刀 | **单点待运行期**（E-0297⑤ 静态六轮穷尽停追〔w34×4+w42×3，两窗独立同型结论〕；w42 收口：透视公式+**fov 单位⑱闭**+条目布局+basis asm+PIVT 全就绪——**仅条目平移值一项**，观察配方在档见三节 5） | 装配执行面（解锁=运行期 CSpawn 带转储一项） |
| 7 | 网络消息→事件映射（U-NAV-3） | P3 网络域 | 菜单相位不触网 |
| 8 | Options 面板子树真矩形（直发九控件真坐标点击 e2e） | **FDF 三面板零锚零尺寸**（OptionsMenu.fdf L100/270/505 裸 Frame——原版面板几何=代码侧写入未证）+TEXT 帧自适应尺寸未建模（SoundOptionsTitle 断链）——E-0289 未决④ | 归 render 布局窗（frameui 求解器域）；命中组合证+通道双入口已闭 |
| 9 | Skirmish 地图选择态→装载请求名/预算文本源 | 选择状态建模未开 | 预算空集 basis=3.0 承载+队列单任务承载在案 |
| 10 | **Title 屏（screen=0）quads=0——原版有徽标+press-any-key 文字而我方零 UI** | w45 差异报告新行（2026-11-20 屏幕直拷+SUBMIT-AUDIT 双证：Title 帧 DrawList 空=装配面无帧树 TEXT/SPRITE 帧发射；MM 同法 165 quad 正常——Title 专属装配缺口） | 归 Title 装配取证面（徽标=MainMenuLogo 带域〔E-0297 未决⑤ 同源〕+press-any-key 文字帧未建模）；不阻塞 MM 呈现验收 |
| 11 | **预览包构建逐位不可复现（链接元数据级）** | 第 39 轮实测（2026-11-23）：同源（lib 缓存不动）强制重链接三次三哈希 `4e98eee2`/`50e3c3d1`/`faaa6080`；两产物 9,449,472 字节仅 **24 字节异**=COFF TimeDateStamp+调试目录 3 条目时间戳+CodeView RSDS GUID；`.text/.data/.pdata/.reloc` 逐节 sha256 相同；**第 40 轮同型复现**（基点 dab0939c 隔离树三链 `dd2c2d54`/`758709f5`/`f02a2a07`、当前 main 就地三链 `702a5d71`/`38b92e09`/`fd649b09`，仅 20/24 字节=时间戳 4×1–2 字节+RSDS GUID 16 字节，元数据清零后内容哈希各树内恒等）；**新事实=构建目录路径入包**：同源异目录（隔离树 vs 主目录，均 `1a505323`）差 1,237,856 字节，唯一不同嵌入串=`glutin_wgl_sys` 构建生成件 `target\release\build\glutin_wgl_sys-…\out\wgl_extra_bindings.rs` 绝对路径（`.rdata` 后段整体错位）⇒ 内容哈希仅同构建目录内可比 | 在档「双跑」第二跑恒为 cargo 空比对故未暴露；修法涉全工作区构建配置（rustflags/调试信息）——归用户裁决 |
| 12 | **首帧 dump 非确定（取帧口径）** | 第 39 轮实测：同 exe 5 跑 5 哈希，两两像素差 3.6–6.2%（其中一跑与其余各差 14.7–15.0%；`SUMMARY elapsed_ms` 5531–7351 各异），差异集中中带与上带、底带≈0%；成因未单独取证；第 40 轮（本机 Intel Arc 130T/Vulkan）：同包互差修正前 4.4–15.0%、修正后 0.0–15.9%、当前 main 5.3–13.3%，差异集中上/中带、底带小，出现两跑逐位相同（post2≡post5）⇒ 首帧取离散相位 | 像素面验收若要可复验读数，须先定确定性取帧口径——归用户裁决 |
| 13 | 屏 7 CampaignMenu 两贴图链读缺失 | 第 39 轮 dump 日志：`TEXTURE-LOADING-MISS` EscMenuEditBoxBackground.blp / EscMenuEditBoxBorder.blp（last_error=2→1×1 透明回落），`SCREEN-BUILT index=7 … payload-ok=3/5` | 成因未查（FDF 引用名/MPQ 链域）——归资产链取证/消费评估 |
| 14 | **菜单 3D 背景天空带缺失（D2 主项）——aspect 非主因** | 第 40 轮（2026-11-24）aspect 修正后复测：修正已按契约生效（修正前后首帧 69% 像素不同；剖面拟合纵向 1.370/横向 0.780≈契约隐含 1.3703/0.7708），上带 y0–200 三格 luma 我方 15.8–16.0/6.7–6.8/19.4–19.6 vs 参考 135.3/173.4/140.9（7.2–25.7×；中格 12.3×→25.7× 恶化）；按钮列底带由 +2.7 变 +37.7 过亮 | 第 44 轮（2026-11-25）根因①闭=GEOA 角层面板叠画+通道序勘误（上带 t=0 16.3/6.5/19.0→74.8/27.1/56.7）；残差=亮度链/灯光/混合档菜单绑定站三洞（E-0295 注记八+E-0290 增补；候选④②③ 已于第 41 轮闭） |

## 三、真机项清单（需他机或用户手动；本机运行通道按 AGENTS.md 2026-11-13 15:58 令=窗口模式+离屏+只读探针，K2 帧面仍归他机）

| # | 项 | 方法 | 前置 |
|---|---|---|---|
| 1 | **菜单页帧面录制对拍** | **完成（菜单相位可达集 9 屏全采：2/3/4/5/6/7/8/13/14——批 B/C+D4 批，探针联判 9/9；不可达集逐屏注记归对局/网络/模态域）**；**口径标定定谳：逐帧位级不可行（原版自身跨跑即异——skirmish r1/r2=2 vs 153 态），正式口径=探针状态序+坍缩视觉态特征+EVENTS 序**；experiments/k2-frames-20261119*.md | ✅ 本机 |
| 2 | menu_preview.exe 真机渲染差异 | **本机已过（2026-11-19：窗口路径 WARP 首帧位级确定 `9e4418…` 双跑全同+headless 结构序同构）**；**w45 呈现缺陷修复（2026-11-20）：WARP 呈现坏→硬适配器优先+sRGB→非 sRGB+多 pass 直绘→离屏合成单 blit 上屏+呈现后排空四因子（experiments/w45-window-present-20261120 定谳链）——首帧位级基线随新适配器/格式重跑双跑确定；本机 Vulkan/DWM 有阶段性整体灰屏态（3D 同灭=环境面非代码），判绿采样以好相位为准**；vs 原版帧位级=随帧面归他机 | 本机✓/他机（帧对拍） |
| 3 | 运行期观测⑤⑥⑦ | E-0201..04 已闭；05..07 留空阻塞他机路径 | 他机/用户 |
| 4 | Options 偏好落盘往返（真机改设置→重启→初值回读） | 用户手动配合 | 用户 |
| 5 | **Logo 条目平移值转储（E-0297⑤ 运行期观察——Logo 落屏最后一项）** | 菜单相位运行期 CSpawn 0x3c 带转储：逐条目读 basis 末三槽（+0x34/+0x38/+0x3c 平移三槽，15 dword 布局 E-0297①）+presence/flags；只读探针（2026-11-13 15:58 令口径）或内存快照，零注入零写 | 他机/用户（本机禁令现行；2026-11-13 令=窗口模式+离屏+只读探针） |

## 四、验收判定口径

- **代码面**：D1..D5 全绿（2026-11-19 第 9 轮首次达成；w37 收口轮再推进
  ⛔ 清零三枚；**w42 收口轮维持全绿**——全量 2810/0+REPRO 新基线
  `16497788…01bb461`，台账第 26-29 轮在案）。
- **2026-11-23 文档账目窗注记**：上条为 w42 收口轮快照；其后台账第 32-37 轮未重跑
  D1..D5 矩阵，第 38 轮（w51）为纯取证；REPRO 基线已刷新为 `4c348ef51d07a984b8484c0af7ec8a17ad35d4b5e7e4d4ee0d4a91309f10f404`；
  **目前没有任何功能面通过原版一致性验收**，菜单像素面以用户 2026-11-22 目测「还是不对」为准。
- **第 39 轮复验重判（2026-11-23，按当轮实际输出；本节以上为 w42/文档账目
  窗口径——该轮 main 无 aspect 修正，aspect 消费后复验归续窗）**：D1 绿（处置矩阵+页矩阵双测面 ok、15 屏 SCREEN-BUILT
  全建）；D2 **红**（像素一致面三项读数与第 37 轮持平未收敛：上带 y0–200
  我方 luma 14–17 vs 参考 135–173、中行首格 RGB (76,69,65) vs (153,153,176)、
  全帧均 RGB (50,43,41) vs (102.5,106.8,126.8)；窗口呈现链本身绿=MM
  quads=165）；D3 绿（机械面：back 两跳/Play 入口/Options 命中/near=100 锚
  本轮 ok）；D4 绿（测试面）／REPRO 分项**实质未验**（差异报告行 11）；
  D5 绿（回归面）。
- **第 40 轮复验重判（2026-11-24，aspect 修正后首次复测；D1/D3/D5 沿第 39 轮未重判）**：D2 **红**（窗口呈现链绿=MM
  quads=165；像素一致面：aspect 修正已按契约生效但天空带未入画——上带三格 7.2–25.7×、按钮底带由 +2.7 变
  +37.7 过亮、全帧均 RGB 我方低 1.6–2.4×）；D4 绿（测试面沿第 39 轮，本轮未重跑全量门）／REPRO 分项**实质
  未验**（差异报告行 11，新增构建目录路径入包）；D6 已按本轮基线更新。
- **2026-11-25 评估窗（工程面注记，非复验轮）**：`war3rs.ps1`／`war3rs.sh` 产物路径失配已修（经 `cargo metadata` 解析实际 target 目录）——差异报告行 11 所附「ps1 写死 target\release 致假 REPRO match」自此消除。本机 `dist/menu-preview` 旧包（mtime 11-24 22:45、清单 source `4e99b62f`，早于第 44/48 轮）已替换为新包 sha256 `255a5da641f04a6d2ea92e4766a7ea581fd11bbfbb7a9dc9de75ef5482686fb3`（9,461,760B，source `3483e520`＝第 48 轮代码面）；修后双跑第二跑 match 为 cargo 零重编的空比对，行 11 口径不变。D1–D6 本轮未复验。同机（RTX 3060）同口径读数（`gapgrid` 定义，磁盘字节按 BGRA 真序）：修复前包上带 15.6／6.3／18.3→新包两帧 71–77／23–25／57–60（第 44 轮开发机记 74.8／27.1／56.7，同区间）；中行首格 (87–89, 93–96, 100–107)、全帧均 (66, 70, 78–81)，参考 (153, 153, 176)／(103, 107, 127)；新包两帧互差 22% 像素（旧包五帧两两 3–5%）。**用户 2026-11-25 目测该包：「与 war3 还是有差距」**——菜单像素面仍未通过。
- **宣告「菜单还原完成」前置**=本包第一节全绿维持+第三节真机项 1/2 回绿
  （帧面位级对拍通过）。第三/四节真机项由用户裁决执行时序。
- **w42 剩余外域/待决清单**（如实登记不硬做）：Logo 条目平移值（⑤ 运行期
  观察面——三节 5，落定即消费刀可写）/LMJoin/LMLoad/GameChatroom 后继
  消息族（E-0271 未决①=P3 网络）/BattleNetMain 连接链（P3）/ScoreScreen
  对局退场（P3）/Options 面板真矩形（render 布局窗）。
- 复验命令（本机）：`./war3rs.ps1 test`（全量）+`./war3rs.ps1
  package-milestone`（REPRO 双跑）+`cargo test -p war3 --test
  screenmgr_closure_e0008 --test drawpass_e0274`（矩阵+语料锚）；补充门
  （预览包特性集，第 39 轮起）：`cargo test -p war3 --features "render
  fontraster win32" --test font_emit_e0224 --test font_atlas_e0224 --test
  font_kern_e0234 --test font_shadow_e0234 --test font_markup_e0111 --test
  game_client_menu --test window_pump_backend_e0104`。
