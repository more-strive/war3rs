# 沟壑与台阶渲染取证分析（2026-12-18）

## 目标与范围

核对当前对局入口的悬崖、斜坡和普通地面在高差处的几何与提交状态。选用本地 DotA v6.83d 作为用户报障后的复核样本，Booty Bay 和 Lost Temple 作为几何回归对照。本轮改动仅为任务记录。

## 证据与资源依赖

- 盘面二进制 SHA-256 与 `docs/EVIDENCE.md` 一致。`War3.exe` 为 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`，`Game.dll` 为 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`。
- E-0300 增补八 E.8、增补九 A/B、增补十 B/E、增补十一 B、增补十一的 W13 消费注记、增补二十八至二十九，以及逐块光照归属见 E-0300 `FUN_6f73a830`。重读 `out-20261123023646-e0300h-cellchain-ro75.json` 和 `out-20261123025345-e0300j-drawpins-z3sw.json` 的 `content[].text` / `normalized_result`，两档哈希与 E-0300 登记一致。原始指令在 `0x6f736c8b` 绑纹理、`0x6f736ce0` 发射顶点流、`0x6f736d07` 绘制主体。独立的块掩码投影体 `0x6f737500` 在 `0x6f737585` 提交块级 quad、`0x6f7375ee` 提交节点。已有证据覆盖本轮对比，复跑静态探针，无新 REA job。
- 用 `evidence/parsers/e0300-w44d-model-probe.py` v1 的 MPQ 与 W3E 读取器复核实际输入。按 Patch → Local → X → 基础档查找，生效的 `TerrainArt\CliffTypes.slk` 来自 `War3x.mpq`，7573 B，SHA-256 `200d75101bb0eaea4853d9f34df27c65e00513eb42af5fb11908dfd74eefa999`。DotA 地图 SHA-256 `f7bbaad8b405a803b9355dbd55628c7cb5857e8f9f0af6bd278cd34c43c2140c`。其 `war3map.w3e` 为 116568 B，SHA-256 `bdbe648a3df4873e4ffb5677ebf651f4f97420fe83f8a79dd6868defe00ae3e7`，版本 11，tileset `C`、显式表标志 1、129×129 个角，引用顺序 `CCgr`、`CCdi`。生效资源哈希均与既档摘要一致。

## 实现对账

1. **普通地面盖住崖面的问题已改。** E-0300 `FUN_6f718400` 在 `0x6f71844b` 调 `FUN_6f72d060`，谓词为真即跳过普通地面索引。`game_client/terrain.rs::build_geoset_cpu` 已调用 `special_cell`。本轮 DotA 启动构建实际输出 `special2312`、`body-draws=2233`，110 个模型全部装载及装配成功，吸附越界计数 0。2312 统计的是格，2233 统计的是绘制提交，两者无法直接用于推导缺面数。旧 2192 条目来自 W13 之前的角点分类，四邻格逐格检查四角后已重钉为 2233。
2. **主体光照缺口已确认。** `FUN_6f7370a0` 在 `0x6f7370cc` 对每个可见块调用 `FUN_6f73a830`，后者取块球心调用 `FUN_6f0cc650(8, center)`，再由 `FUN_6f736c20` 提交带法线的主体顶点流。当前 `append_cliff_faces` 把主体追加到 `TerrainGeosetGpu`，`terrain_geoset_gpu.rs` 的顶点着色器仅读取位置和 UV，片元只采纹理与做 alpha test。法线已上传但不参与光照。该缺口能解释坡面和立面明暗偏平。当前还使用双面栅格化、固定 LOD 0，尚无同相机实测证明它们在用户报障位置的影响。
3. **块掩码投影只到审计。** `FUN_6f737500` 是独立投影提交。E-0300 增补十 B 记录了 OpenGL 混合和深度状态。当前 `build_cliff_band_audit` 计算投影计划，DotA 记录 `shadow=nodes2233,draws2233` 与 `shadow-presented=no`，提交入口只调用 `append_cliff_faces`。这两个计数来自 CPU 计划。缺少投影会影响阴影与迷雾覆盖的明暗。
4. **接缝和轮廓仍待逐点归因。** 三图测试覆盖顶点变换、吸附和提交计划的规范串，当前 DotA `geom-post=f0b7c222`、`geom=0df8a0ef`、`face-sha=a884d6fd`、`shadow-sha=7b4d7318`。边界仍报告 `pending957`，表示法线载荷占位的顶点计数。`FUN_6f736d50` 的门值 0，已有静态和执行证据支持常规路径不画裙边。若实际异常是轮廓裂缝或高低错台，须在发生位置固定镜头，逐格比对普通地面与悬崖的共边端点 XYZ、覆盖图元与深度，再区分几何差异与绘制状态差异。

## 验证结果

- 两个只读静态探针 `probe_render_skirt6_ev.py --check`、`probe_render_skirt7_ev.py --check` 为 13/13、8/8，摘要哈希一致。
- `cargo test -p war3 --bin game_client` 目标在本轮组合命令中 15/15 通过，包含真实 DotA 构建路径。`render_terrain_w13_e0300` 7/7，覆盖特殊格固定向量和 625 个输入。
- 默认 `D:\Temp` 写临时地图失败。重跑时将临时目录切至仓库 `.local` 下的一次性目录并清理。`render_terrain_cliff_band` 7/8，三图几何与绘制计划哈希通过。Booty Bay 入口几何哈希一致，断言仍期待 `presented=no`，实际为 `body-draws=2413 shadow-presented=no`。
- `render_terrain_geoset_e0300` 7/8，三图声明输入均实跑，alpha test 用例通过。覆盖层合帧断言仍失败，符合上一轮既有记录（像素 `[147,188,48,255]` 对预期 `[0,0,0,64]`）。
- 全量未跑（多窗口令）。本轮未启动或附加 `War3.exe`，未做原版运行期输出对照，用户报告位置的像素差异仍待复验。
## 用户报障追记（2026-12-18 晚·TERRAIN-CLIFF-DECOR 诊断；零码零 job 零 War3.exe 零视觉判读实现推导）

用户两帧产品截图（帧1＝地面散格枝干纹＋红箭头两处；帧2＝原版对照帧）落实本档已登记缺口的**在图表现**。新取证定谳（零桥 capstone＋语料统计，工作件 .local/cmdbar3-icon-w/ 不入仓）：

1. **DotA 特殊格主体＝平地装饰格，非崖跨格。** 全图 16384 格跑产品 `special_cell`（与产品 `special2312` 吻合＝ramp 臂 79＋层差臂 2233）后按臂归因：层差真值格 2418 中 **2352 格四角 h14 全等（纯平地）**、仅 66 格有真实落差。`byte10` 低 nibble（证据档语义「层号」）在 DotA 取值 {8..14}——非 WC3 合法崖层域 {0..7}——按 16×16 区域块呈 9/10/11 区域片状分布，随区域边界变化＝**地图作者用平地「假崖层」画藤蔓/枝干地面装饰**（WC3 制图惯技法）。
2. **装载直存 byte 级复验。** `FUN_6f743820`（w3e 角→0x1c 记录）全尸 capstone：short_a&0x3fff→rec0、short_b<<18→rec+4、bit14→+0xc|0x80、flag_byte 低 nibble 位域并入 rec+8、bit4/5/6/7→+0xc|{2,4,0x10,0x40}、**byte9→+9、byte10→+0xa 逐字节直存**——「直存」声明 byte 级成立，引擎谓词所见＝产品所见，特殊格集合两版同源。
3. **装饰纹理源**＝九 tile 表（Terrain.slk 生效行）：Cdrt/Cdrd/Cvin/Cgrs/Clvg＝Felwood 四＋1、Zbks/Zvin＝Ruins、Ndrd＝Northrend、Arck＝Ashenvale；`Cvin`(Felwood_Vines) 80 角、`Zvin`(Ruins_GrassDark) 2439 角。枝干纹＝崖带模型侧面/眉贴图（Felwood 崖＝垂根泥崖）。
4. **机制链**：装饰格被 `FUN_6f72d060` 判特殊→块级索引与逐格 run（`FUN_6f729b80` @0x6f729c04 调谓词、jne 跳格——本窗 capstone 复验）双双跳过→由 cliff 带模型接手呈现。原版该处＝大面积连续受光枝干形；产品该处经本 band 呈现，受本档已登记缺口影响＝**碎裂/死暗**（帧1 箭头格＝碎裂；大面积暗块＝无光照主体面）。

**移交排队（cliff 带域窗按序取，静态可闭项在前）**＝①主体光照接线（消费 FUN_6f7370a0→FUN_6f73a830→`FUN_6f0cc650(8, 块球心)`→FUN_6f736c20 带法线链；产品 `terrain_geoset_gpu` 着色器现仅位置+UV）②放置/朝向连续性逐点对拍（`FUN_6f715ff0`→`FUN_6f713700` 拼名→`FUN_6f742080`/`FUN_6f73e130` 链在真图装饰簇上 emu 对拍——须守内存护栏：分段单实例＋独立输出＋跑前查 commit 余量）③块掩码投影接线（`FUN_6f737500`，现仅审计）④pending957 边界归因。本追记＝纯诊断登记，零行为码。

## 角字符链真图对拍追记（同夜续·零桥 emu）

用户裁决「开始修改」后先行刀②（放置/朝向连续性）第一层＝角字符链真图对拍：全图 16641 角，产品 `corner_char`（is_high/kind/char 链，cliff_flag=flags12 bit1、layer=byte10 低 nibble）vs 引擎 `FUN_6f726e80` 真字节（W12 执行台真 records 装入：装载式 `FUN_6f743820` 同构写 0x1c 记录、ctx+0xb4/0xb8=128/128、+0x988=15）——**零分歧**（首跑假分歧＝探针脚本 W/H 双读同址偏移 8 字节读错位记录，修正后归零；探针工作件 .local/cmdbar3-icon-w/probe_char_emu.py 不入仓）。由此拼名链输入（4 角字符镜像串）全图精确＝放置模型名/方位 idx/偏移表全部按构造忠实＝**碎片化差异不在放置输入，收敛至呈现侧**：①主体光照（帧灯供给未接＝`scene_lights::submit_block_center_lights` 无有效输入；灯表内容 DAT_6fbba154 在局态无证据，禁猜不填）②J8 水面带（`FUN_6f737500`＝水面带非阴影掩码——分析档③「shadow」命名宿主待重认；产品 shadow 计划 2233 条的真实语义待对）③裁剪交互（1463e795 剔除与模型绕向的模型级影响面）＝三面均无未接数据/证据外的可安全落码项，登记即收。
## 地面光照全局缺灯追记（同夜三段·用户指认「地图演示都不对」）

用户对照帧升级指认＝整张地图观感不对（原版明亮草地 vs 产品暗调花斑）。本窗出真图俯视渲染证实：产品地面（DotA 真档 geoset 离屏 Rgba8Unorm 顶视 1024×1024）整体暗调＝**地面 geoset 同样未接灯**——机制面：引擎地面绘制带 `FUN_6f737860` 亦先调 `FUN_6f73a830`（tile 灯＝`FUN_6f0cc650` 站，callers=模型批带+世界带双站 E-0235 事实㊷）再逐条目绘制＝**地面与崖带同为逐块采灯固定管线照明**，产品全线无灯＝原纹理直出。灯值取证尝试：运行中的原版（PID 9056）＝**09 平台补丁版 Game.dll**（进程内 FUN_6f0cc650 字节与 testdata 干净 1.26 不同＝地址不通用，本窗只读探针 rpm 复验）＝灯表真值须从**干净 1.26 副本开局**按 11-13 15:58 令只读探针读取（候选基址 0x6fbba150/54 实测为浮点表非灯数组＝E-0235 事实㊷「灯数组 DAT_6fbba154」符号归属存疑，真基址以干净副本进程内反汇编 FUN_6f0cc650 引用定谳）。光照刀的完整路径＝①干净 1.26 开局（窗口模式按令）②只读探针灯表＋选灯上限/格偏移③真值落 `scene_lights` 供给＋`submit_block_center_lights` 帧输入④地面与崖带着色器接法线光照。工作件 .local/cmdbar3-icon-w/（真图俯视 BMP/字符对拍/灯表探针三组）不入仓。本段＝诊断登记零行为码。
