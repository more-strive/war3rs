# w40 资产纵深总驱动窗（MDL 残节→粒子/光照呈现→地图格式残项→音频残件）

开工：2026-11-20。worktree：`D:\code\GameCode\war3rs-w40`（detach @ b195b373，
建窗时已存在且干净，直接领用）；testdata=Junction（fsutil 0xa0000003 已核）；
CARGO_TARGET_DIR=窗内默认 `target/`（.cargo/config.toml jobs=8 在位）。

## 撞面边界（沿任务书）

写 render/model.rs、render/anima 评估域、新粒子/光照模块（particles.rs/
model_lights.rs）、mapload/war3map 格式解析、audio.rs、tests；render/model3d.rs
接线行与菜单窗互斥先落先得；terrain 世界域禁碰（世界窗）；glue 装载请求方链
归菜单窗，本窗只做格式/解析层。

## 第 0 步查库核对结论（任务书残单陈旧勘正，2026-11-20）

- **A1 MDL 残节=已完成面**：e0235.md 增补·aq..au 面修正——四节体在库
  （事实⑮）+刀12 落码+事实⑨ 全语料直方图 3381 档含出现率 TXAN 78/EVTS
  1014/SNDS 0/SNEM 0。DoD A1 达标（负结论在档），零重投。
- **A2 粒子/光照**：w38 四轮已落（R1 取证三链+R2 消费 particles.rs/
  model_lights.rs+R3 槽33/34/35 定谳+R4 喂送链全形）。残面=e0235 未决
  ①′（模型 LITE 带↔区域灯数组 DAT_6fbba154 对接点=填充方未证，查库仅
  e0235.md 自登两处=真空洞）+②PRE2 逐帧更新体+③RIBB 更新/绘制体+
  ④19c520 域细分（消费刀已 PremInputs 显式承载）+⑤CWeatherEmitter 族谱；
  消费侧=灯值→LightStateE0234 接线（submitband.rs 已有八灯环消费面）。
- **A3 地图格式 E-0212**：①③已闭（刀15）；残=②HM3W@0x18、④wpm@4、
  ⑤TRIGSTR 回落消费序（归 UI 文本线）、⑥doos 零样本、⑦war3map.j 名构造
  （归 E-0211 负事实）、⑧2876a0 EDX 源、⑨2848d0 派发表宿主、⑩w3f 解析核
  FUN_6f706cb0；刀15 沿留六项（v<0xb stride/v>10 双 u32/w3i 前导双 u32/
  param_1 运行值/行-列映射/d3e0·d420 直证）。
- **A4 音频残件**：w39 已收口两体（6f3262e0=事实③标签解析器两段尝试、
  6f322960=事实④flags 分词器）+504=strtok_s；沿留四项（播放侧标签表宿主/
  6f3329f0 极性/置位族装载方/0x6fb696b0 通道位集）皆不阻塞消费面=外部位
  如实登记口径。

## 轮次台账

### R1（取证批·阶段二粒子/光照残项，纯取证零码）

- 面选：e0235 未决①′（DAT_6fbba154 填充方）+②（PRE2 更新体，疑 1260c0
  材质带）+③（RIBB 13ef60/13f100 更新/绘制）。
- 依赖：Game.dll sha256 e04d1716…d0c3a；共享热桥 rea-job.mjs。
- 状态：在途。

### R2（消费刀·bb..bk 落码，2026-11-20）

- 刀面：scene_lights.rs 新模块（区域灯计算站数学面：CgxuLight 九 dword
  域表/tile 键/衰减式/8 槽施加序）+model_lights.rs 边界勘正+集成对合测试。
- 补证：bj（3410/33f0 thunk 形）+bk（cc650 asm 238 行）两 job——施加入参
  fastcall+系数来源 thunk 3430+Δ=参数−灯位定谳。
- 验证：scene_lights lib 6/6+集成 3/3；全量 war3rs.ps1 test=**冻结树
  （e95861c5+本刀四文件）PS_EXIT=0+280 套件 ok 段+零 failed**
  （/d/Temp/w40-frz-test-full.log；冻结树已拆）。
- **多窗撞树事故记录**：本窗开工领用 w40 后发现另一会话以「w40 R26」
  （E-0297 菜单取证班）在同一树并发作业——其 R26 已于 00:58 提交
  cb91e62b（零 crates，未卷入本窗文件）；另有 E-0284 motion 在途改动
  （anima.rs/world_entry/motion_* 未提交）=第三面在途。本窗全程只提交
  自有文件、不碰他窗在途；教训=开工领树须查 .zcode 活动时间戳与
  ledger 班次号，w40 已被多会话占用。
- 提交：见 git log（R2 刀）。

### R3（阶段三·E-0212 残项批 k/l+w3f 落码，2026-11-20）

- 刀面：未决⑧⑨⑩取证+w3f 解析器落码+A5 八槽复勘+⑥ 负结论正式化。
- **撞面事故（如实）**：开工检索只 grep e0212.md 单档，未走 docs/evidence/
  全目录——⑩② 已由 E-0229 增补面3（11-13 续窗）闭在案。k job 的
  6f706cb0=独立第二判读，与 E-0229 逐域对合一致（互证）；② 初稿「沿留」
  已勘正。教训=**单档 grep 不等于查库**，凡投 job 前必全目录 grep 函数名。
- 独有增量：⑧（282dd0=速度缺省 getter/2820c0=缺省 1 getter+cdecl 渲染
  假象勘正）+⑨（FUN_6f2848d0 宿主=FUN_6f2856d0）+A5 八槽直证（勘正 2
  「4 槽」误读作废）+⑥ doos 负结论正式化。
- 落码：mapload/w3f.rs（版本门<2+头串族+0x1cc 地图带+0x220 力段+
  segments 显式门；构造向量锚——语料零 .w3n 真档沿留）+fmt.rs 两错误
  变体+注册。
- 验证：w3f 5/5+mapload lib 17/17+mapload_e0212 11/11+全量冻结树
  （结果见下补记）。
- 沿留：④ wpm@4（.wpm 槽=0x6f965e60 可反查）/⑤ 归 E-0111/⑦ 归 E-0211/
  param_1 运行值（tier=*(ctx+8) 机制已锚）。

## 终记（2026-11-20 停轮报验收，DoD 全绿）

- **A1 MDL 节域 100%（负结论在档）**：w38 面修正定谳（四节体在库+刀12
  落码+全语料直方图 TXAN 78/EVTS 1014/SNDS 0/SNEM 0）——本窗零重投。
- **A2 粒子/光照求值呈现接线+语料锚**：R1 八 job（bb..bi）三链定谳
  （CPriorityQ<CGxuLight*> 灯队列/1260c0 PRE2 编排体/e9a0 RIBB 构造体）
  +R2 消费（scene_lights 数学面全转录+submitband 八灯环对合；e95861c5/
  dc1d891c 落 main）。沿留显式：CGxuLight 挂入站/九 dword→ead80 值映射/
  RIBB 绘制体/PRE2 域对齐（④ PremInputs 承载）。
- **A3 E-0212 残项消化**：R3（98bd4849→重放落 main 907b309e）⑧⑨闭+
  ⑩二判互证（E-0229 已闭）+A5 八槽复勘+⑥ 负结论正式化+w3f.rs 首落码；
  沿留=④ wpm@4（0x6f965e60 槽反查路径在档）+⑤归 E-0111/⑦归 E-0211。
- **A4 音频残件**：w39 已收口（488b37f5+4f6e88c9）；沿留四项皆不阻塞
  消费面=外部位如实登记口径。
- **提交账**：R1=e95861c5（22 文件）+R2=dc1d891c（13 文件，经 64bb5ae5
  重放）+R3=907b309e（11 文件，经 3bc091d1→907b309e 重放）。
- **本窗两大事故（后人必读）**：
  1. **w40 多会话撞树**：本窗开工领用已存在的 w40 worktree，实则
     「w40 R26」菜单取证会话已在其上作业（.zcode 00:40 活动时间戳即
     信号，漏判）；此后 w43（motion）等会话亦并发写入。本窗全程单窗
     纪律圈内自救：提交严格圈定自有文件、EVIDENCE/TRACKS 走 HEAD+
     自有增量直造 blob、全量验证一律冻结树（e95861c5/3bc091d1 基）、
     mixed reset 后恢复缺失文件防污染他窗视野。**教训=领树前必查
     ledger 班次号与目录活动时间戳；worktree 名与窗号非一一对应时以
     活动证据为准。**
  2. **查库疏漏撞面（R3）**：开工检索只 grep 本档（e0212.md）未走
     docs/evidence/ 全目录——⑩② 已被 E-0229 面闭。2 job 重投（判读
     互证保留）。**教训=凡投 job 前必全目录 grep 函数名/地址。**
- **清理状态**：本窗冻结树（w40-frz×2）与重放树（w40-mv×2）均已拆；
  w40 worktree **保留不拆**——多会话共用中（w42/w43 等仍在途），拆除
  将损他窗作业；testdata Junction 保留。主树哨兵开工时 clean。

### R4（续轮·A2 沿留消化：九 dword 位型定谳+值投影，2026-11-20）

- 面选：用户令继续→A2 沿留三洞（挂入站/九 dword 映射/RIBB 绘制）。
- bm/bn 两 job：ead80 全尸=九 dword 位型全闭合（[1]/[7]/[8] 计算面与
  flush 面同域双用定谳）；139620 走查器+bc20 粒子绘制体+13a0e0 分发全尸
  （RIBB 三路负观察）；read_bytes 0x6fbba15c 全零（.bss）→CPriorityQ
  vftable 须走 0x6f002fb0 asm 立即数（挂入站沿留下轮）。
- 消费刀：scene_lights.rs 域表重构+to_light_state 值投影（R2 边界解除）。
- 验证：lib 7/7+集成 3/3+全量冻结树（0435d4cc 基）PS_EXIT=0+281 ok 段。
- 撞面记录：本轮开工前全目录 grep（R3 教训执行）——ead80 在 e0234
  沿留未深读=真空洞零撞面。

### R5（续轮·挂入站向量班 bo/bp，纯取证，2026-11-20）

- vftable=0x6f95d4ac 直证（FUN_6f002fb0 asm @0x6f003007）；xrefs 四站
  +六槽表在档（槽1=.rdata 指针=非标准 vtable 形）；FUN_6f198c00 勘正
  =发射器遍历门（aq..au 口径勘正）；FUN_6f19dff0=模型绘制前态准备；
  RIBB 绘制体三路负观察加深。落 main=a515c540。
- 挂入站体级沿留（下一向量=FUN_6f0cb500 全尸+槽函数逐体）；RIBB 绘制
  下一向量=世界渲染带（0x6f73a830 域）。

## 续轮总记（2026-11-20 R4+R5 收轮）

- 用户令「继续」后两轮：R4（b317409e→重放 70968098：九 dword 位型
  定谳+scene_lights 域表重构+to_light_state 值投影）+R5（a515c540：
  vftable 定位+勘正两则+负观察）。A2 残面收敛为：挂入站体级/RIBB
  绘制体/[10] 消费方/cc0e0 参数域——皆有显式下一向量在档。
