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
