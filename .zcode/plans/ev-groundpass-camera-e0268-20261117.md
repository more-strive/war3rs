# E-0268 取证窗：撤除诊断地形/工程相机前置证据（tile 地面 pass+相机矩阵链）（2026-11-17）

## 认领（开工首动）

- **E-0268 认领**：登记时点全库（docs/EVIDENCE.md、docs/evidence/、evidence/summaries/、.zcode/plans/）grep
  零 E-0268 引用；上一号 E-0267 已落（903d3ef2）。本窗纯取证零写码（不改 render/、不改 game_client）。
- 窗口名：ev-groundpass-camera-e0268-20261117。基 HEAD b54e8c05。
- 目标身份：`testdata/WarcraftIIIFrozenThrone/Game.dll` sha256
  `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`
  （开工 sha256sum 复核吻合）。共享热桥 driver 24588（--status 热，队列空），零冷桥零切换。

## 目标（任务书四优先项）

1. 真实 tile 地面 pass：纹理/UV/材质/混合/设备绑定站（E-0252 R-G1/R-G2）。
2. 地形×实体×相机世界坐标关系（E-0249 R5 相机基写方=眼位生产）。
3. 相机字段生产方→视图/投影矩阵→设备装载序（E-0254 未决①③、缩放乘序）。
4. 已触及路径的裁剪/深度/法线/光照依赖（R-G3 法线尾段、FUN_6f0f0a90 clear 位、
   多边形偏移/深度态）。

## 查库引用（不重证）

E-0249（场景纵向链/角点高度/桶选择/GL 装载体/R4 R5）、E-0252（纹理装载链/桶/采样/
纯色桶定谳/FUN_6f12a6a0 参数定谳/FUN_6f0f1a40 PTYP3）、E-0254（矩阵链/三装载体/槽19=
FUN_6f0f1100/ctx+0x13c∘+0x16c）、E-0106（GL vtable 45 槽全表@0x6f95d960）、E-0265
（三设备表真基址+槽22=调色板 setter 排除）、E-0213（相机管理器/域施加/平移链）、
E-0022（GL 初始态含深度/雾/多边形偏移槽1）、E-0212 刀15（w3e 读体）、
E-0216（呈现环 clear→内容序）、E-0046/E-0112（上传/采样）。

## 已证不重取

采样契约（min LINEAR_MIPMAP_NEAREST/mag LINEAR/双轴 REPEAT）、显式矩阵 GPU 接口、
合帧 oracle（125e9176…/c66713e8…/7dab1923…/9829aca6…）、Terrain.slk→BLP→六 id 6/6
按名命中、FUN_6f0f1a40 PTYP==3 支、FUN_6f1aa2b0 矩阵积体、FUN_6f0f0f30 视矩阵形态。

## 投递计划（共享热桥，job 文件 evidence/jobs/job-e0268-*.json）

- a terrain-drawband：绘制槽 26..31 六体+前置 FUN_6f0e5ba0/0x6f0e5c40（R-G2）。
- b groundpass-orch：FUN_6f7160f0 四编排 caller+FUN_6f6eb7e0+callers（R-G1）。
- c normals：FUN_6f714650 全尸+FUN_6f715510（R-G3）。
- d matrix-slots：槽 18/20/21/24/25+FUN_6f1ab770+FUN_6f0f1010+FUN_6f0f0a90+每帧
  链 FUN_6f0eaa60/0x6f0eac20/0x6f0eb230+DAT_6fbe3fb8/DAT_6fbc5420 xrefs（未决①③乘序）。
- e camdomain：FUN_6f03afb0/FUN_6f045720 域施加落点（E-0249 R5 世界坐标面）。
- 零桥探针：call [reg+0x48/0x4c/0x50/0x54] 扫描（设备矩阵槽虚调 caller 定位）。
- 视结果二轮补洞 job（真地面发射体/投影构造体/基合成体逐体）。

## 验证口径

探针/摘要 python -I 双跑同哈希；war3rs.ps1 test/build 实际输出存档（本窗零码，预期
零新红）；不启动原版、不 attach、零视觉识别。

## 收尾实录（2026-11-17）

**投递实录**：一轮 a..e（5 job）→二轮 f..j（5）→三轮 k/l（2）→四轮 m（1）→五轮 n（1）
→补洞 o..s（5，原内联调用补录为 job 文件）——共 19 发，全 subject.digest=`e04d1716…`
零 isError 零空结果；共享热桥 driver 24588 全程零冷桥零切换。零桥探针二：
e0268-probe-vtslot-wrappers.py（stdout 双跑同哈希 `6b90446d…`，设备槽 18..32 包装定位
七命中）、e0268-probe-ptyp2-station.py（`4dec5d3b…`，cmp [reg+0x228] 全 .text 15 站，
imm=2 唯一站=0x6f0eddd8）。

**核心交付**（详 e0268.md 五面+CPU 验收向量八条）：
1. 设备槽 18..32 语义全表+零桥包装层（游戏带经 0x6f0e3xxx 包装调设备，不直呼 vtable）。
2. tile 地面 pass 全链：FUN_6f76f060（pass 分派）→FUN_6f736980 四段序→FUN_6f737110→
   FUN_6f737150（asm 钉参全录：ctx+0x224=0/ctx+0x228=3+cell 0x94B 五层 {count,idx}
   条带+FUN_6f704950 绑定+FUN_6f0e3520 绘制）+FUN_6f7160f0 cell 装配全尸（z=+2.5/
   法线×64 角列偏移/row&3 分向条带）。**cell 地面 pass 纹理=纯色桶（FUN_6f703410 复证）
   ——tile BLP 渲染期消费站沿留 R1′（收窄至模型带 geoset 走查器）**。
3. PTYP=2 顶点变换站=FUN_6f0eddc0（R-G2 闭；ctx+0x224==1=0x30 步矩阵调色板软变换，
   E-0265 消费侧闭合）。
4. 投影缩放乘序 asm 级销案：OUT=S·M（S=diag(0.2,0.2,0.2,1.0) 左乘）；视口站参数序
   (x1,x2,y1,y2,near,far) 归一化×ctx+0xbf0/0xbec；帧清 glClear(0x4100)；UI 正交
   FUN_6f0d30f0（near=0/far=500.0）；基 A/B 写方=设备槽 20/21（E-0254 未决③/E-0249 R5
   写方半闭）。
5. 世界坐标：FUN_6f722900 角点阵列=行(y)×(W+1)+列(x)——E-0212 刀15 行/列映射闭合；
   FUN_6f714650/520 法线刷新带消费链+ε=2^-23 回写；FUN_6f715510=18 值循环域装配体。

**勘误候选（归归属窗）**：E-0254 事实C 投影影子域 ctx+0x3f0→实为 ctx+0xfc..0x138
（FUN_6f0e7100 全尸直证）；E-0252 R-G2「PTYP=2 绘制站」落点改判=顶点变换站
FUN_6f0eddc0（非绘制站）。

**沿留（R1′..R5′）**：tile BLP 渲染期消费站（模型带/材质系统）；3D 世界基 A/B 生产方
（相机管理器域值→基矩阵合成体——包装 callers 全谱在档，全为 2D/UI/实例面，管理器带
零直呼）；角点法线首写体；FUN_6f0f1100 比对域复核+FUN_6f0ee210/310/430 SSE 体；
FUN_6f726080/FUN_6f725fe0 全尸。

**可写分支（消费窗就绪面）**：
- 设备槽语义表+包装层（新渲染设备抽象的槽对照表可直接消费）；
- 投影缩放乘序+门（ProjectionPending::ScaleMultiplyOrder 消费窗可落码）；
- 视口/深度域/清屏契约（呈现环 clear 面补全）；
- 地面 pass 几何契约（cell 寻址/五层条带/法线偏移/z 偏移对 +2.5/+2.0）——
  **但「原版 tile 贴图地面外观」声明前置=R1′ 闭合**（cell pass=纯色）；
- 行/列映射定谳（terrain_mesh TileLayout 工程绑定可按此收敛）；
- 索引转换展开公式（条带 6/四边形 12）。

**阻塞分支**：撤除工程相机的「域值→基矩阵→装载」全链——写方半闭（设备槽侧），生产方
（合成体）未逐=R2′；tile 贴图地面=R1′；两者为下一取证窗入口。

**登记**：docs/evidence/e0268.md+docs/EVIDENCE.md（索引 263→264 行，纪律回归 5/5 绿，
首投超 50 字一段已精简）+docs/TRACKS.md TR-RENDER 行；evidence/{jobs 19+raw 19+
parsers 3+summaries 1}。

**验证结果（实际输出）**：
- `./war3rs.ps1 test`（powershell -File）exit 0：246 组结果全 ok / 0 failed（2384
  passed 汇总）；日志 `D:/Temp/e0268-test.log`。
- `./war3rs.ps1 build` exit 0（release Finished 0.52s，缓存命中）；日志
  `D:/Temp/e0268-build.log`。
- `cargo test --test evidence_index_format` 5/5（登记后复跑）。
- 零码改动：git 工作树仅本窗证据产物与登记增量（.gitignore 改动为开工前在途，未触碰）。
- 未启动原版、未 attach、零视觉识别；本窗不改 render/、不改 game_client；不自动提交。
