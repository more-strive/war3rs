# 菜单还原验收材料包（D6）——2026-11-19 菜单驱动窗 w26 编制

> 交付对象：用户。口径：「和 war3 一样」=证据闭合+机械对拍（headless 帧/
> oracle 哈希），非截图观感；禁视觉模型/OCR。**最终「菜单还原完成」宣告
> 必须等本包真机项回绿**。

## 一、headless 对拍清单（本机已绿——逐面可复验）

基线：main `861f5260`（U-NAV-4 刀）之后连续文档/取证刀；全量
`./war3rs.ps1 test` **2718 passed / 0 failed**（2026-11-19 第 7 轮实测；
第 8/9 轮纯取证+文档刀零 `src/` 触碰）。

| # | 对拍面 | 机械验面 | 状态 |
|---|---|---|---|
| 1 | menuflow 集成（15 屏+键鼠+设置持久化+退出链+背景模型） | menuflow 套件+preview_runtime | 绿 |
| 2 | **全屏导航 e2e 三链**（SP ViewReplay 全链 0x2c0→case0x16 布防→0x1a 到期 SetScreen(13)/MM case0x1c kind1 延迟 8→0x19→SetScreen(8)/MM case8 门序两态） | evtrt tests（第 4 轮刀） | 绿 |
| 3 | **24 屏处置矩阵**（单一源 UNSUPPORTED_DISPOSITIONS+机械验面 screen_disposition_matrix_d1：16 支持屏+19/20 接线+17/18 模态+16 外域+21/22/23 Slot55Verified） | screenmgr_closure | 绿 |
| 4 | 段表/PTYP→mode（E-0285e 跳转表：PTYP4→mode3→GL_TRIANGLES） | drawpass lib+drawpass_e0274 语料 5 测（菜单 8 模型真档锚） | 绿 |
| 5 | Options 偏好初值装载（E-0289 32 序点表+OK 11 对双向互证）+OK/Cancel 反转闭环 | opttabs tests+p0_pages | 绿 |
| 6 | CLoading 装载帧泵（预算三分支+双投机械形+槽55 算式） | loadingpump tests | 绿 |
| 7 | TeamSetup/PlayerSlot/QR 模态/滚动泵/CTitle 绘制序 | menu_de_consume_e0277 等套件 | 绿 |
| 8 | **重打包 REPRO** | `war3rs.ps1 package-milestone` 三跑 match `9dc191fc…l1b16f25`（menu_preview.exe release；基线推进注记=melee B8 他窗提交入 lib，非回归） | 绿 |
| 9 | 证据账目 | EVIDENCE 287 条两级制+evidence_index_format 5/5 | 绿 |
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

## 二、差异报告（沿留深度语义注记——不阻塞验收面，逐项有档）

| # | 项 | 证据态 | 影响 |
|---|---|---|---|
| 1 | FUN_6f13ac00 趟设置站细体（blend apply 最终形状） | E-0291 未决①（链路已锚） | 装配消费不阻塞；深度语义 |
| 2 | HMATERIALDATA 七域↔趟记录 0x2c 四域对接序 | E-0290 未决② | 同上 |
| 3 | SP case0x15/0x16 投递源 | E-0286 事实③负结论+回投带候选 | 消费端 case0x16 显式承载在库 |
| 4 | DialogButton 逐钮绑定（装配期注入） | E-0272⑤改判归 E-0178/fdf 装配域 | 值域已闭 |
| 5 | 16 BattleNetChatroom 退场 | 体级负结论（外域驱动） | D1 待外部位合法态 |
| 6 | 角层/Logo 像素装配消费刀 | 材料齐（E-0285/0288/0290/0291 四班）待写码窗 | 装配执行面（下一写码窗领面） |
| 7 | 网络消息→事件映射（U-NAV-3） | P3 网络域 | 菜单相位不触网 |

## 三、真机项清单（需他机或用户手动——本机 War3.exe 运行禁令现行）

| # | 项 | 方法 | 前置 |
|---|---|---|---|
| 1 | **菜单页帧面录制对拍** | **完成（菜单相位可达集 9 屏全采：2/3/4/5/6/7/8/13/14——批 B/C+D4 批，探针联判 9/9；不可达集逐屏注记归对局/网络/模态域）**；**口径标定定谳：逐帧位级不可行（原版自身跨跑即异——skirmish r1/r2=2 vs 153 态），正式口径=探针状态序+坍缩视觉态特征+EVENTS 序**；experiments/k2-frames-20261119*.md | ✅ 本机 |
| 2 | menu_preview.exe 真机渲染差异 | **本机已过（2026-11-19：窗口路径 WARP 首帧位级确定 `9e4418…` 双跑全同+headless 结构序同构）**；vs 原版帧位级=随帧面归他机 | 本机✓/他机（帧对拍） |
| 3 | 运行期观测⑤⑥⑦ | E-0201..04 已闭；05..07 留空阻塞他机路径 | 他机/用户 |
| 4 | Options 偏好落盘往返（真机改设置→重启→初值回读） | 用户手动配合 | 用户 |

## 四、验收判定口径

- **代码面**：D1..D5 全绿（2026-11-19 第 9 轮首次达成，台账在案）。
- **宣告「菜单还原完成」前置**=本包第一节全绿维持+第三节真机项 1/2 回绿
  （帧面位级对拍通过）。第三/四节真机项由用户裁决执行时序。
- 复验命令（本机）：`./war3rs.ps1 test`（全量）+`./war3rs.ps1
  package-milestone`（REPRO 双跑）+`cargo test -p war3 --test
  screenmgr_closure_e0008 --test drawpass_e0274`（矩阵+语料锚）。
