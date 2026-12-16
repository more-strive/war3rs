# 世界场景渲染纵深驱动窗台账（worldrender-parity，窗 w24，2026-11-18 开窗）

执行协议=通用六节驱动协议（循环执行直到 DoD 全绿）。主树 D:\code\GameCode\war3rs，
本窗 worktree `../war3rs-w27`（detached d1987f4a 起步）+ testdata Junction + 独立
CARGO_TARGET_DIR。**窗口号迁址实录**：开窗误入 w24（音频与资产窗在途树，其
e0279.md 22:23 落盘后发现）——本窗全部工件迁出至 w27 零残留。开工复核：Game.dll `e04d1716…b09d0c3a`/War3.exe
`487622df…7ee5e0f2` 与 EVIDENCE 基准逐位同；REA 桥热（pid 31348，队列空）。

## 总目标

对局场景从「destructable 驱动+诊断地形」推进到「单位/装饰实例驱动+纹理地面+
相机全链」。缺口清单=w11 任务档八条+E-0268 R1'..R5'。

## DoD 与状态

| 项 | 内容 | 状态 |
|---|---|---|
| C1 | 单位/装饰 file 域取证（E-0249 面① 续班）→world_scene 单位实例驱动（U-ER-1 单位半区闭合） | **✅ 取证+消费双闭**：E-0281 三族表+场景双域驱动+TerrainZ；BootyBay drawable=2011/models=67 |
| C2 | tile BLP 消费站（E-0268 R1′=模型带走查器）→地面纹理化消费收口 | **首刀闭（第 4 轮）**：terrain_overlay 覆盖层 GPU 通道（装配+逐桶绘制+oracle 8/8）；后续刀=覆盖字节源+合帧接线 |
| C3 | 世界基生产方（R2′）+法线首写体消费 | **R2′ 语义闭（二期）**=基 B 逐节点世界变换（C7 位级对拍消费）；R3′ 六候选排除、真写方待定向猎杀 |
| C4 | E-0254 投影构造体未决①+FUN_6f666d50 域语义消费 | **✅ 后半闭**：ManagerTargetCache 落码（e07ebe69）；投影构造体沿留 |
| C5 | E-0265 U-B 序列选择取证→消费 | **选择面证据闭（四期）**：定位体+分派壳+前后向门谓词对（E-0276 互证）；沿留 U-B-3=态值→索引映射 |
| C6 | 死态 D/S（w11 R2）结构化承载 | 未启 |
| C7 | 验收：三图场景帧 GPU==CPU oracle 逐位对拍（合帧口径扩展） | **✅ 闭**：三图（BootyBay/IceCrown/Forestwalk）CPU+GPU oracle+跨图互异；Forestwalk dead=4=D 分支真图命中 |

领面起始：①C1 取证（单位/装饰 file 域一班）∥②C3/C4 已证面消费→③按取证产出滚动。

## 撞面声明

与菜单循环共占 render/ 域——本窗**禁触 render/{model3d,anima,submitband,frameui}.rs**
（菜单 E-0274 几何/材质与角层装配在途，w23 worktree 有未提交 drawpass 刀）。
render/mod.rs 共享文件按行级合并纪律最小增量。主域=terrain_gpu/world_scene/
entity_*/ground_pass/camview/viewport_station 等 station 族。

## 查库先行结论（开窗首动，2026-11-18）

- E-0229 已有：CUnitDB ctor FUN_6f6c0380 装载 `Units\UnitUI`（键 unitUIID），
  66 字段表 kind0=UnitUI 33 字段**首列="file"**（0x6f98091c）；FUN_6f64e810
  单位行构造器（slot1=UnitUI 缺=致命）；CDoodadDB 0x6f6bf8f0=`Doodads\Doodads`
  +doodID；CDoodads 管理器持双 DB（+0xf4 装饰/+0x8 造物）；CDoodads vtable
  0x6fa59c7c 全槽在库。~100 行字段 getter 族（FUN_6f6954xx/6f68axxx）未逐体。
- E-0249 R1：模型 file 域消费调用站未逐体（destructable 侧=vt+0x14(objId,2,…)
  原语已闭、调用方空洞；单位侧 FUN_6f65a140 工厂体内无直调——经虚槽/ctor 链）。
- E-0235：FUN_6f81ab30=装载分派体（.mdl→.mdx 改写首开/还原重开）；
  FUN_6f819a80=二进制装载头。⇒ C1 取证向量=xrefs 装载分派体→单位/装饰侧
  创建站+FUN_6f65a140 全尸。
- E-0264：FUN_6f630f20 造尸=FUN_6f65a140(…,0x502,1,0xffffffff)+vt+0x8c(4,0,0)。
- E-0265：FUN_6f661060=单位创建工厂（FUN_6f666940 分配+缺省 vtable LAB_6f671fb0）。

## 刀记

### 刀1（取证班 C1，2026-11-18）＝E-0281

- 目标：单位/装饰 file 域（E-0249 R1 单位+装饰侧）+死态 D/S 选择体（E-0249 R2）。
- 产出：17 job（族分派器/三族读出原语/运行期拼名站 FUN_6f753820/预载两层/反查体/
  属性原语=字段数组直索引）+零桥探针（UnitUI/Doodads/DestructableData 三 SLK+
  MPQ 在档形态对拍+MDX 头形态）→ e0281.md。
- 核心定谳：数字=numVar>1；S/D=lightweight 族·S=活/D=死·非装载期；装饰无后缀；
  单位=裸 file+.mdx（fileVerFlags bit31 _V%d 支=语料死码）。
- **w11 消费缺陷登记**：活态 lightweight=1 行应为 `<file><N>S.mdx`（LTlt 全部
  1411 实例）；w11 用裸数字形=装载期形。
- 坑：①w24 误入他窗在途树（开窗时 git worktree list 未显示 w24——文件系统已
  存在即 worktree add 报 already exists；教训=**建窗前 ls ../war3rs-w* 核对目录
  现存态，worktree list 不列未注册 clone**）；②三度让号（投递 e0278 前缀→
  w25 认领先落→e0279 改名途中音频窗在途登记→E-0280 已落又发现音频窗 abe26c36
  双号在先→复位终让 E-0281；教训=**取证班开工即投工作尾认领注记占号，勿待
  登记时**）；③指针表索引须程序化复核（人工读表
  曾把 e12『shadow』误标 e9，语料张力由此误判一波）；④**CAS 误顶事故**：落
  main 未做 merge-base 先验，把 main 从 abe26c36 顶回 d1987f4a 基（音频窗提交
  短暂被回退）——rebase 复位恢复；配方=**CAS 前必 `git merge-base --is-ancestor
  <基> refs/heads/main` 先验**。


### 刀2（C1 消费，2026-11-18）＝E-0281 消费刀

- 范围：entity_model_source 三表重写（destructable S/D 契约+doodad+unit）+
  world_scene 装饰/脚本单位双域驱动+TerrainZModel（E-0249 面② flat+level 支）+
  game_client 接线（三 accessor+UnitUI 降级门）。
- **w11 缺陷修正**：LTlt 活态呈现=LordaeronTree4S.mdx（2508B）非裸数字形。
- BootyBay e2e：drawable=2011（600 装饰全驱动）/models=67/67/loadfail=0/
  world_instances=2011。
- 验证：world_scene_e0249 5/5（锚更新+S 形 hash）+world_scene_e0281 4/4
  （rec0 z=292.625 位级锚+脚本单位全链）+game_client 14/14+全量 test 收刀记录。
- 坑：heredoc 吃反斜杠复发（python 补丁走 Write 通道配方二次验证）；
  测试④实体 id 与 doo 实体 id 撞号（push_instance 静默去重）——合成 id 用
  高位段。


### 刀3（取证班一期，2026-11-18）＝E-0282

- 目标：R1′ tile BLP 消费站+R2′ 世界基生产方+U-B 序列+R3′ 法线首写体。
- 一期产出：走查器拓扑（FUN_6f139620 递归节点走查+三附加列表+组掩码）+
  **R2′ 线索（FUN_6f13a0e0 非调色板支→FUN_6f0e39e0=基 B setter）**+
  **R1′ 写侧定谳（FUN_6f713e40=ctx+0xf4 句柄表×ctx+0xf0 计数）**+CMaterial
  创建体+R3′ 强候选 FUN_6f72ad30（含 FUN_6f7279d0 角点高度）。
- 沿留向量：R2′-1（FUN_6f13a510/6f13a140 基 B 源值）/R2′-2（xrefs
  DAT_6fbe3fb8）/R1′-1（材质→纹理绑定带）/R3′-1（FUN_6f72ad30 判读）/U-B。
- **共享桥事故实录**：w25 畸形 job（melee25d 把外层信封〔含 name/subject/
  calls 三键的整包〕误作 calls 数组值投递）14:35 起崩溃循环打死驱动 ~40
  分钟，全窗受害。恢复配方=①队列文件逐一 json 校验定位 BAD（calls 非
  list）；②挪 ../quarantine/ 隔离（不删他窗工件）；③--warm 冷启；④**job
  补 open_binary 前导**（重启后驱动丢会话——E-0249 模板本有此前导，e0280
  后省略因桥常热；教训=**job 文件恒带 open_binary 首调**，桥死窗空结果
  如实弃用重投）。


### 刀5（C7 消费，2026-11-18 第 2 轮）＝三图合帧 oracle

- 选图：BootyBay(L/LTlt)+IceCrown(N/WTst×4480 冬季)+Forestwalk(A/ATtr
  numVar=5)——三 tileset×三轻树族×两 numVar 域；探针三图拼名 miss=0。
- 验收：CPU 钉值（2011/67·5966/52·4354/33+全可绘制+loadfail=0+S/D 泛化）
  +GPU（世界矩阵=放置重建位级+双跑同哈希+差分）+跨图帧哈希互异。
- **Forestwalk dead_state=4=E-0281 D 分支首批真图命中**（ATtr<v>D.mdx）。
- 帧哈希锚：c542d2ac…/16370234…/82d9ccac…。


### 第 2 轮（2026-11-18 深夜续）＝E-0282 二期+C7 消费刀+三期（三刀落 main：45481452/ad14ab72/69225b10）

- **二期（R2′ 语义收口）**：FUN_6f13a510 精读（每模型节点恒装基 B via
  FUN_6f0e39e0）+DAT_6fbe3fb8=零初始化暂存（实例局部合成经
  FUN_6f19ebf0 写入）——**基 B=逐节点世界变换，「更上层全局生产方」
  假说证伪**；与场景驱动 world 矩阵同构。
- **C7 三图合帧 oracle**：BootyBay(L/LTlt)+IceCrown(N/WTst×4480 冬季)+
  Forestwalk(A/ATtr numVar=5)；CPU 钉值+GPU 位级+跨图互异（帧哈希
  c542d2ac…/16370234…/82d9ccac…）；**Forestwalk dead_state=4=E-0281
  D 后缀分支首批真图命中**；探针三图拼名 miss=0。
- **三期（U-B+R1′-1）**：0x6f77 带=世界对象动画施加族（FUN_6f77a940
  序列选择/推进+FUN_6f77cdd0 施加+FUN_6f789c60 采样核）；tile BLP
  句柄 find-or-insert（FUN_6f722f10）+cliff 装载带=主写方路径。
- **坑**：①main 两度被并行窗前移（rebase×2，EVIDENCE 行冲突一次=
  上游行保我行+E-0283 行取他窗已落码版）；②C7 期望修正——探针只算
  S 形漏 D 形（Forestwalk 33≠31 → 死态 4 实测补集）；③heredoc 反斜杠
  三复发（Write 通道纪律再证）。
- **下一向量**：U-B-2（FUN_6f789c60 全尸+per-kind 0x8c 表）/R1′-2
  （FUN_6f12a6a0 材质-纹理对接续）/R3′-2（cliff 带 FUN_6f747d80+叉积
  形扫描）/R2′-asm（FUN_6f0e39e0 实参源）。


### 第 3 轮（2026-11-18 深夜末）＝E-0282 四期（一刀落 main：37da47b2）

- **撞面规避实录**：菜单窗 E-0285 在途取证 0x6f13 渲染对象段/趟带
  （6f13b940/0x2c 趟容器）——本轮向量全数避开（0x6f78/0x6f77/0x6f12/
  0x6f74 带）。
- **U-B 采样核分层定谳**：FUN_6f789c60=分派壳（kind 表门+前/后向分派）；
  cc0/d70=镜像门谓词对（显式比较支+同段守卫+帧序三组比较——E-0276
  事实②「循环路前向扫描/非循环门」互证闭合）。
- **R1′ 收口**：FUN_6f12a6a0 param_9=材质件纹理入口；tile BLP 渲染期
  消费闭环=句柄 find-or-insert→cliff/水/过渡显式纹理带→FUN_6f705090→
  FUN_6f704950 绑定→绘制；+模型带覆盖层（FUN_6f7374a0 viewcell+0x64≠0
  支）。「cell 地面 pass=纯色」维持。
- **R3′ 再排除**：FUN_6f747d80=缓冲冲刷体（22 xrefs=地形带工具）。
- **C2 消费设计（多轮大面）**：原版地面外观=模型带覆盖层几何（纹理经
  材质系）+cliff/水/过渡显式纹理带——忠实消费=按 E-0252 装配面+E-0282
  闭环新建覆盖层 GPU 通道（非 cell pass 贴图）；现有 terrain_textured=
  E-0252 部分证据工程层维持（层→档声明面）。
- 沿留向量：U-B-3（态值→序列索引=per-kind 0x8c 表映射体）/R3′-3
  （法线计算形定向扫描）/R2′-asm/C2 消费分刀。



### 第 4 轮（2026-11-19）＝E-0282 五期（三残向量）+C2 首刀（两刀：a7ec4b2a+本刀）

- **五期（三残向量）**：六 job 桥热秒回零 isError（j..o；在库复用
  e124b/e0252m/e0212d15b 零重投）——**R2′-asm 闭**：FUN_6f13a510 asm
  全钉，基 B 12 浮点实参=该渲染项 q-item+8 槽登记的调色板条目
  （FUN_6f139060 取址）MOVDQU 整拷栈局部后 ECX 指针传入 FUN_6f0e39e0；
  恒等回退=FUN_6f0a3d80；蒙皮路走 FUN_6f0e3920 不经基 B（E-0276「首
  条目」措辞勘正候选）。**R3′-3 负结论**：装载后处理序全景
  （FUN_6f72ee70 十站序）+再排除 12 体+角点写原语 FUN_6f7313d0 26
  callers 全谱+角点 z 缓存填充器（FUN_6f7418d0/FUN_6f71f8a0=cliff 组
  最大高）；**FUN_6f718a70=地面网格生产体**（C2 装配面直接证据：四带
  输出+三角剖分+FUN_6f742f80 层选择）；法线首写方未现身=沿留三向量+
  零初始化假说（E-0252 R-G3「6f714650 尾段生成」措辞勘正候选=该体
  只读）。**U-B**：FUN_6f77a720 段插值核（ctx+0x18 插值类型 switch
  0..3 与 E-0276 基表同谱系）+FUN_6f77a940 24 callers 施加带+可见度
  量化体×2（残项⑤坐实）+逐实例世界矩阵拷贝体；U-B-3（node+0x58 写方
  +每序列时间推进方）沿留精化（xrefs FUN_6f789830 六站=采样族内消）。
- **C2 首刀（消费）**：`render/terrain_overlay.rs` 覆盖层 GPU 通道
  （非 cell pass）——桶分组装配（E-0252 ② 单源）+PTYP=2 24B wire
  （pack_geoset_vertex24 单源）+三角剖分（五期 M）+z+2.0 分离偏移+
  逐桶纹理绘制（桶序 0..19；纯色特桶色/α 表钉值）+中心纹素 oracle；
  GPU（WARP）==CPU 位级+双跑同哈希+全解绑差分；测试 8/8+全量
  **2726/0**+三图 oracle 互异保持（world_scene_threemaps 2/2）。
  （终态树复验〔落 main 后含 w25 续班测〕：**2735/0**。）
- 坑：①w27 树开工首动 bf348154 停旧链→checkout 74dffaca 推进（CAS
  误顶重放后树级一致例行）；②取证刀落 main 时 main 已前移（5c7ad8ed
  菜单窗 E-0289）→rebase 重试 CAS 一次过；③初稿 WGSL 杜撰内建
  `overlay_bucket()`+attr 构造器——桶号改随顶点 wire flat 路由；空
  计划=画布构造期拒绝（NoTextures 单源）→差分用空桶绑定承载。

（逐刀追加：目标/证据/实现/验证/坑）

## 未决项台账

（滚动登记）


### 互报注记（2026-11-19，动画求值真身驱动窗 w28 `../war3rs-w28` → w27）

- w28 原派任务=vt+0x10c 猎捕（62 callers 反推路线）；查库=E-0260 已证伪销案
  （62 callers 链终点=UI 矩形槽族，vt[0x10c] 体已取=rect getter）——路线不重走。
  本窗取证面转向 E-0276 残项①④⑤（T·R·S 三施加体 FUN_6f77e4f0/6f77eb40/
  6f77fe10+billboard 臂族+可见度施加 FUN_6f77bb80）+残项②相机终站
  （FUN_6f1991a0/6f19f360）。
- 与 w27 声明带（0x6f78/0x6f77/0x6f72/0x6f73）交叠声明：0x6f77/0x6f78 带内本窗
  仅投 E-0276 残项登记目标（e4f0/eb40/fe10/bb80/c7f0/b560/b620/e650/e830/ea10/
  e5a0/e020/f2d0/daa0/da20/eeb0/ec10/f9d0/e210/b130+0x6f19 带四体）；
  **U-B-3（态值→序列索引 per-kind 0x8c 表映射体）/R3′-3/R2′-asm/C2 消费分刀
  不触碰**——w27 沿留向量维持其归属。


### w35 第 1 轮（2026-11-19）＝取证轮：E-0298 覆盖层字节源与装载重建链

- **目标**：解锁 C2 消费刀①「真图覆盖字节源」（E-0282 C2 沿留=子格覆盖
  网格 w3e 写方=E-0249 R6 空洞）。
- **证据**：新登记 **E-0298**（e0298.md，10 job/raw 入档）；跨条目收口=
  E-0249 R6 假说证伪、E-0252 R-G3 生成体定谳（FUN_6f71f570 叉积+归一化）、
  E-0212 未决④半闭（wpm 位映射）、E-0282 C2 字节源解锁。
- **核心事实**：FUN_6f02f680=war3map.wpm 装载（MP3W 位映射表+小地图图像
  回退支）；FUN_6f71f570/FUN_6f73cd30=角点法线装载期全图刷新；FUN_6f76e960
  编排→FUN_6f715bd0 分块→FUN_6f717820 重建链；FUN_6f737a70 xrefs 穷尽=
  footprint/计数器两站——**ctx+0x17c 显示网格无装载填充站**；读写原语
  gate 语义（位选平面/单平面替换/OR 折叠+0x40 剔 plane0）。
- **REA 依赖**：共享热桥 driver 18104 桥热秒回（10 发零 isError；目标
  digest 全发复核）。
- **未决**：两网格桥接（FUN_6f7213c0/6f7216e0/6f746fd0）；FUN_6f7178d0
  桶选择读 gate 值 asm 复核；重建尾段五体；wpm 后置装载时序。
- **实现范围**：纯取证零行为码。
- **验证**：raw 10 份 sha256 入档；索引纪律由 evidence_index_format 回归
  （提交前随全量跑）。


### w35 第 2 轮（2026-11-19）＝消费刀①：E-0298 覆盖字节源落码

- **目标**：C2 收口第一面——真图覆盖字节生产端（wpm→E-0282 桶分组
  装配字节输入），消费 E-0298 事实⑥⑦+E-0249 面②（E-0298 取证轮产出）。
- **证据**：E-0298（消费注记二）；零新 job（写码轮纪律）。
- **实现**：mapload WpmGrid/parse_wpm_grid（@16 数据直读）+
  terrain_overlay 增补（wpm_byte_pathing_flags 位映射/PathingDwordGrid/
  fold_coverage_byte 两段式折叠/overlay_coverage_from_wpm/
  OverlaySubgrid+subgrid_corner_world·z+build_subgrid 装配核维度化）。
- **验证**：render_terrain_overlay_wpm_e0298 7/7——三图 wpm 直读锚
  （BootyBay 294928/768×384/IceCrown 589840/768×768/Forestwalk
  409616/640×640；16+w×h=文件长+wpm 维=(w−1)×4×(h−1)×4 双等式；
  bit5 三图全零=语料域事实；非空桶集={4,12,14,16}）+GPU WARP==CPU
  oracle 位级+双跑同哈希+跨图互异（帧哈希 8e1aa4c2…/fb3b4201…/
  00658e64…）；全量 ./war3rs.ps1 test 见收刀记录。
- **缺陷修正**：fold 首版单遍流式在特标后现于 plane0 时漏剔——两段式
  直译修（引擎读方=全平面收集特标后折叠）。
- **未决**：两网格桥接（E-0298 未决①）+桶选择 gate 实参（未决②）+
  引擎类实参=「原版路径显示外观」声明前置；z=flat+level 支沿留。


### w35 第 3 轮（2026-11-19）＝消费刀②：E-0298 合帧接线落码

- **目标**：C2 收口第二面——terrain_overlay 进 Frame3d 组合帧+对局入口
  game_client 覆盖层呈现（消费 E-0298 装配面+E-0282 桶序）。
- **证据**：E-0298（消费注记三）；零新 job。
- **实现**：frame3d TerrainLayer 四态（Overlay+相机门结构化拒+
  FrameOutcome 零扩字段）+terrain_overlay OverlayFace::from_map_file
  （CPU 装配单源）+game_client 两呈现位（windowed frame()/headless）
  覆盖层优先+SCENE-OVERLAY 结构化行+缺席显式降级诊断地形。
- **验证**：render_terrain_overlay_wpm_e0298 8/8（含 frame3d 门测）+
  game_client_entry 7/7+render_frame3d 8/8+全量 ./war3rs.ps1 test
  **2790/0** EXIT=0。
- **未决**：两网格桥接（E-0298 未决①）/gate 实参（未决②）/类实参/
  运行期戳记域=「原版路径显示外观」声明前置；z=flat+level 支沿留。


### w35 第 4 轮（2026-11-19）＝取证小批：E-0298 四期桥接终裁

- **目标**：E-0298 未决①（两网格桥接）+未决②（gate 实参）——「原版
  路径显示外观」声明域终裁。
- **证据**：E-0298 四期（job e0298a/b 两发 raw 入档）；零行为码。
- **定谳**：①FUN_6f7178d0 读 gate asm=**1（仅 plane0 折叠）**+第 4 参
  −1；FUN_6f725150 脏区版=ctx+0x824≠0 支。②桥接站候选穷尽判非实体
  ——两域分立（wpm plane3=路径查询域；显示=plane0 截记+WE 2D 命名层
  FUN_6f746fd0→ctx+0x22ec=FUN_6f770d70 中心/宽高矩形发射）。
  ③FUN_6f7213c0=桶组释放体/FUN_6f7216e0=cliff 子表释放。
- **消费边界更新**：消费刀①的 wpm 字节=装配面验证域（引擎 mesh 显示
  字节=plane0 折叠——语义分立在档，不冒充显示面等价）。
- **未决③④维持**（重建尾段五体+装载时序）。


### w35 第 5 轮（2026-11-19 续窗）＝取证小批：E-0298 五期尾段+E-0268 R5 收口

- **目标**：任务优先级 3 残余——R1/R2 已闭（E-0282），E-0268 R5 两体
  +E-0298 未决③尾段五体。
- **证据**：E-0298 五期（job e0298c/d 两发 raw 入档）+E-0268 收口注记。
- **定谳**：FUN_6f725fe0=角位 getter（世界 xy+FUN_6f727a80(rec,7)+2.5
  ——CELL_Z_OFFSET 内嵌=面④常量对消费侧闭合）；FUN_6f726080=层选
  采样分派器；FUN_6f71f370=脏区 z 界+包络半径（sqrt 边距²×2+dz²/4
  →0x94 块+0x48+ctx+0xd4/d8 折）；FUN_6f742280=ctx+0x240 子格旗位
  0x10 清除（±1 cell 边距）；FUN_6f729920/9e0=首末角世界界+边距矩形；
  FUN_6f76d960=界族分派（FUN_6f726b80=DAT_6fbede70 键配置覆盖版）。
- **未决③闭**；未决④（wpm 显示生效时序）维持。
- 零行为码；索引纪律随提交前回归。


### w35 第 6 轮（2026-11-19 续窗二）＝取证批：E-0298 六期 R3′-asm+R4′ 收口

- **目标**：R3′-asm（法线逐指令=轮 7 消费升级前置）+E-0268 R4′
  （PTYP2 快速支 SSE+比对域）。
- **证据**：E-0298 六期（job e0298e/f 两发 raw 入档）；零行为码。
- **定谳**：①FUN_6f71f570 全钉——dx/dy（X9/Y10 位域−98304）、
  dz_x/dz_y（h14−6144+cliff 旗记录 FUN_6f727a80(rec,7) 加成，带
  cliff 旗优先选）、N=cross((dx,0,dz_x),(0,dy,dz_y))、inv=1/sqrt
  （除法形）、out[0..2]=N.xyz·inv（三 POP[+12] 槽位追踪闭合）；
  ②FUN_6f727a80 约定：RET 0x8 零漂移、x87 ST(0) 返回、idx=rec[1]
  &0x3ffff→row/col 分解；常量 {6144.0@0x6fa59548, 98304.0@
  0x6fa59554} 字节钉值；③FUN_6f0f1100=投影脏检分派（ctx+0xfc
  16 dword 全等门）；④FUN_6f0ee210/310=MMX 字道重排（纯数据搬运，
  24B wire+normal+UV→0x40B 交织；310=批 2）；⑤FUN_6f0ee430=重排+
  调色板 3×4 变换（MULPS×3+ADDPS 链）。
- **收口**：E-0252 R-G3 全闭；E-0268 残留面 R1′..R5′ 全数收口。
- 边界支（邻记录空指针跳块）沿留。


### w35 第 7 轮（2026-11-19 续窗三）＝取证登记：E-0298 七期邻域+双形态张力

- **目标**：轮 7 原计划=真法线消费（R3′-asm 公式落码）——探邻域布局
  后发现形态张力，按纪律转登记不硬写。
- **证据**：E-0298 七期（job e0298g 一发 raw 入档）。
- **定谳**：FUN_6f727b70=3×3 列主序邻域取指器（越界空指针）；法线
  差分=中心差分（A=out[1]/B=out[7]/C=out[5]/D=out[3]/基=out[4]）。
- **未决⑤开题**：角点记录双形态——装载形态（h14|Y10|X9 原点常量）
  vs 网格消费形态（位置三元组位域，E-0282 M 位解包对合）；装载模型
  下 FUN_6f71f570 的 dx≡0 与法线语义矛盾⇒改写站/独立中间数组未定位。
  定向向量=FUN_6f7178d0 全尸+FUN_6f718a70 输入源+FUN_6f7313d0 未逐臂。
- **消费阻塞登记**：真法线供给与 FUN_6f725fe0 世界 xy 读法均前置⑤。


### w35 第 8 轮（2026-11-19 续窗四）＝取证定向：E-0298 八期未决⑤攻坚

- **目标**：未决⑤（角点记录双形态）定向——网格生产体全尸+0x22c000
  魔数全站扫描+重写带判读。
- **证据**：E-0298 八期（job e0298h/i/j 三发 raw 入档）。
- **定谳**：①FUN_6f718a70=层环网格生产体（ctx+0x30c/0x310 层表×
  动态增长输出；顶点 pos 三窗位提取输出序 {x@19-31, y@10-22,
  z@0-13} 钉定；[obj+0x18] 世界 xy=计算带）；**读装载器同数组**；
  ②z 场（bits0-13）编辑带就地重写两体（FUN_6f7232a0/6f738ab0：
  量化写回 bits0-13+idx 脏标）；③FUN_6f73f7a0 笔刷衰减按 x/y 提取域
  当逐角坐标=编辑期坐标消费证；④FUN_6f7329a0 勘正=纯除法助手。
- **未决⑤精化**：z 场闭合；x/y 场装载期写站仍未定位（剩四带宿主+
  FUN_6f738ab0 else 尾+备选假说=装载即退化/设备侧消费世界 xy 带）。
- 消费阻塞维持（真法线/世界 xy 读法前置⑤）。


### w35 第 9 轮（2026-11-19 续窗五）＝取证穷尽：E-0298 九期 x/y 写站负结论

- **目标**：未决⑤残向量（0x22c000 魔数集四带宿主）穷尽判读。
- **证据**：E-0298 九期（job e0298k 合并波 raw 两份入档）。
- **定谳**：FUN_6f72cbc0=四角三窗×谓词计数、FUN_6f72e140=单角三窗×
  分类——均消费方；**x/y 场写站在魔数集 35 站全谱内穷尽未现身**。
- **未决⑤终态**：备选假说升主（x/y 窗=编辑期状态表示；运行期真位=
  [obj+0x18] 计算带）；终判体=FUN_6f0eddc0 设备流绑定复核+两谓词体
  +FUN_6f714650 消费域；非魔数再猎杀向量=FUN_6f7313d0 未逐臂八站。
- 消费阻塞维持；本轮为未决⑤取证穷尽轮（负结论+主假说+终判向量）。


### w35 第 10 轮（2026-11-19 续窗六）＝取证终判线索：E-0298 十期设备槽定位

- **目标**：未决⑤终判体——设备流绑定域。
- **证据**：E-0298 十期（job e0298m 合并波 raw 三份入档）。
- **定谳**：FUN_6f0eea50=**CGxDevice3d vt 槽 9**（vtable @0x6f95d8c0
  PDB 锚 CGxDevice3d.cpp）=流绑定（13 参→DAT_6fbc5ea0..ed0）+锁缓冲+
  FUN_6f0eddc0 变换分派；纯虚分派零直呼；FUN_6f0e5c40=空体勘正。
- **未决⑤收官**：x/y 带终判=槽 9 立即批发射点 pos 实参源（设备窗面，
  E-0268 R-G2 立即发射带同域）。本窗未决⑤取证线闭合。

## w41 续窗（2026-11-20 开，接 w27/w35 链）

窗=`../war3rs-w41`（detached b195b373 起步）+testdata Junction+独立 target
（../w41-target）。开工复核：Game.dll e04d1716…/War3.exe 487622df… 逐位同；
REA 桥热（pid 18124，队列空）。**任务书残单勘正（查库先行）**：阶段一 C2
两面（覆盖字节源+合帧接线）已闭于 w35 第 2/3 轮（28b00380/a0750ecc）；
阶段二 R 残余中 R1′/R2′/R3′/R4′/R-G2/R-G3 已闭（E-0282/E-0298 六期/E-0268
面②）。**真实剩余**=R-G4/R-G5/U-B-3 真空洞+vc+0x64 组织域（E-0282 沿留，
W3 前置）+真法线消费+诊断编码退役。

### w41 第 1 轮（2026-11-20）＝取证批：E-0299 五发收口班

- **目标**：vc+0x64 组织域（W3 前置）+R-G4/R-G5/U-B-3（R 残余真空洞）。
- **证据**：E-0299（5 发 raw+探针双跑 7e440142ed3d9b6f 入档；零行为码）。
- **定谳**：①FUN_6f7374a0 全尸=先建后渲序（vc+0x64==0→FUN_6f7178d0
  生成→立即 FUN_6f139620 渲染）；②**vc+0x64=覆盖层 CModel 句柄**
  （FUN_6f7178d0 尾段 FUN_6f12a400=CModel 创建体〔HMODEL 池〕→写
  vc+0x64〔0x6f71817d〕→逐桶 FUN_6f12a6a0 注册；xrefs 四站与 E-0252
  事实⑦对合）；③R-G5 主闭（FUN_6f7275b0=slot 表源 ctx+0xf4 id 直拷/
  FUN_6f13d350=容器原语/FUN_6f71d3d0=UTerrainTexture* 释放体）；④R-G4
  Game.dll 侧穷尽（Ordinal_406 xrefs 恰两站=FUN_6f6fe6d0 域）；⑤U-B-3
  机制定谳（node+0x58 u8 态值→kind 表 8B+per-kind 0x8c 表→段界推进）；
  ⑥R-G1 全闭确认。
- **W3 判读承载**：对局地面外观=纯色覆盖层 CModel（20 桶；tile BLP 不进
  覆盖层）+cliff/水/过渡显式纹理带。terrain_textured 全 tile 纹理=验证面
  非原版外观——W3 消费刀边界据此收窄。
- **未决**：vc+0x64 清零站/Storm.dll 406 体（跨目标条件动作）/计数器业务名。

### w41 第 2 轮（2026-11-20）＝消费刀：装载尾部法线刷新环落码（R3′-asm 公式消费）

- **目标**：FUN_6f71f570 法线公式（E-0298 六期 T asm 全钉）+FUN_6f727b70
  邻域（七期 V）+FUN_6f73cd30 装载尾部全图刷新（事实③）落码——零新 job。
- **证据契约**：六期 T（dx=X(B)−X(A) X9 位域−98304/dz=h14−6144+cliff 门
  rec+0xc bit1 选记录加成 FUN_6f727a80(rec,7)/N=cross((dx,0,dz_x),
  (0,dy,dz_y))/inv=1÷sqrt 除法形/out=N·inv）+七期 V（3×3 列主序邻域+
  中心差分 A=out[1]/B=out[7]/C=out[5]/D=out[3]/基=out[4]）+九期 AB
  （装载形态 x/y 窗=原点常量主假说——法线真值域=编辑期，装载期如实
  退化）+E-0249（dword0=X9<<23|h14|Y10<<14 原点打包/FUN_6f7279d0
  param=7 全加成〔bit2 附加层沿留零〕/探针量化式 X9=x÷128+256）。
- **验收预期**：①原点量化 roundtrip 位级（BootyBay X9=158/Y10=206 探针锚）
  ②decode_z 位算术锚（h14×0.25−2048）③装载形态退化性断言（dx≡0 恒真）
  ④三图全图刷新 oracle（公式重算+双跑同哈希）⑤NaN/inf 面如实承载
  （flat 角 N=0→inv=inf→out=NaN 不静默修正）。
- **实现**：`render/terrain_normal.rs` 新模块（公式转录+邻域+刷新环+
  装载形态记录+高度式）+`tests/terrain_normal_e0298.rs` 6 测+mod 声明行。
- **验证**：terrain_normal_e0298 **6/6**——量化 roundtrip 位级+decode_z
  锚+装载形态 NaN 断言+编辑形态注入例（N=(−256,−256,65536) 手算对拍）
  +三图 oracle（hash `aa4e2c28a5680d29`；NaN/边界零 {18145/576,
  36481/768, 25281/640}=193×97/193×193/161×161；NaN+边界零==总角=
  内部角全 NaN 全量命中）。
- **勘正候选三（归 E-0298）**：七期 W「Y 窗 bits10-22」位号写法以掩码
  0x7fc000 实义（bits14-22=Y10 域）为准；装载形态推论改 dx≡dy≡0 ⇒
  全图 NaN 退化（「dy 随 h14 高 4 位变」作废）。真值域=编辑期；与
  rec+0x10 渲染消费的张力在档（x/y 带终判=设备窗面沿留）。
- **沿留**：'S' 悬崖三档（FUN_6f71cc30）/bit2 附加层（ctx+4 层表装载
  期域）/边界跳块缺省槽（六期 T）。

### w41 第 3 轮（2026-11-20）＝取证批：E-0300 cliff/水/过渡四带体+cliff 装载带

- **目标**：W3 纹理化进对局（tile BLP 真域）消费前置——E-0268 面②/
  E-0282 J 摘要级四带体全尸收口。
- **证据**：E-0300（2 发 raw 入档；零行为码；认领先占号）。
- **定谳**：①FUN_6f736c20=cliff 纹理面（+0x1c 链×0x18 步纹理组+12 顶点
  立即批发射+FUN_6f705090 conv 绘制+FUN_6f0e3500 模型带替代支）；
  ②FUN_6f737500=水面（0x4c 槽对象 +0x80 门/+0x84 纹理+vc 域 0x24 步
  链+链表条目+0x64=顶点流）；③FUN_6f7377b0=过渡单 cell（cell+0x40 门
  +FUN_6f73de40∨FUN_6f737470 双显示门）；④FUN_6f737960=**层环单层
  绘制**（零法线 quad {0,0,1.0}+层表 ctx+0x310+0x154+idx×0x17c 纹理槽
  =E-0298 八期 X 层表的渲染消费站）；⑤FUN_6f733230=cliff 装载带全尸
  （FUN_6f6c8d00 装载+FUN_6f713e40 登记=E-0252 R1′ 写侧闭环+ref 集
  0x150B 条目）；⑥FUN_6f7370a0=cliff 纹理+裙边成对编排（vc+0x58×
  +0x5c 0x24 步）；⑦vc 域图三窗合图（+0x58/5c cliff 数组/+0x64 CModel
  〔E-0299〕/链表+0x64 顶点流）。
- **未决**：FUN_6f0e3500 替代支/ctx+0x758/0x768 quad 流源/FUN_6f6c8d00
  装载核/层表+0x154 写方。
- **W3 消费解锁面**：四带=「12 顶点批发射+FUN_6f705090 conv 绘制」统一
  形（E-0268 asm 在库）——rust 侧承载面=顶点流+纹理 id+绑定序。

### w41 第 4 轮（2026-11-20）＝取证批：E-0300 增补·四带数据源生产方

- **证据**：E-0300 增补（job c/d 两发 raw 入档；零行为码）。
- **定谳**：A=FUN_6f7131c0 0x4c 槽分配器（cliff/水统一资源槽）；
  B=FUN_6f737620 水面编排+**事实②勘正（FUN_6f737500 param=vc：vc+0 id/
  +0x80 门/+0x84 纹理）**；C=FUN_6f737860 逐视域（vc+8×0xc 0x1c 步
  cliff 条目）+FUN_6f7377b0 param=0x1c 步条目（+0x18=id 共用 0x4c 槽）；
  D=FUN_6f737470 逐 cell 模型带门；E=FUN_6f727fa0 层对象（0x50 步）；
  F=FUN_6f731960=0x24 步条目分配器（**纯分配器非业务填充**——条目
  填充方沿留）；G=FUN_6f713700/72f640 raw 在档待判读。
- **vc 域图 v2**（+0 id/+8·c cliff 条目/+0x14/+30·34/+58·5c 对象数组/
  +0x64 CModel/+0x80·84 水面门纹理）。
- **未决**：0x1c/0x24 步条目业务填充方+FUN_6f713700 判读=下轮向量。

### w41 第 5 轮（2026-11-20）＝判读轮：E-0300 增补二（在档 raw 零新 job）

- **定谳**：H=FUN_6f713700=cliff 放置体+**0x24 条目业务填充方现身**
  （cliff 判定链+方位 4 字符 'R'→'L' 镜像+拼名 Doodads\Terrain+条目
  {+0/+4/+8/+0xc=方位偏移表 0x6fa58418/41c 0x18 步锚/+0x20=−1}）；
  I=FUN_6f72f640=字母路径汇 FUN_6f73d020。
- **W3 消费面收口度**：绘制侧全形+装载带+条目分配/填充（0x24）+
  统一资源槽（0x4c）全在档；**余两洞**=0x1c 步条目填充方+0x4c 槽
  cell 域（+0x24/+0x34）填充方——W3 消费刀最后前置。

### w41 第 6 轮（2026-11-23）＝取证窗：E-0300 增补三·Terrain geoset 两洞写方+W3 消费契约

- **目标**：W3 消费前最后两洞（0x1c 步条目/0x4c 槽 cell 域填充方）+未决四项
  按需同批；零行为码（取证窗，主目录直开）。
- **证据**：E-0300 增补三（8 job e0300e0/e/f/g/h/i/j/k，零 isError；摘要
  `evidence/summaries/e0300-geoset-cliff.txt` 双跑同哈希 a1b90c67…）。
- **查库先行**：全库 raw 伪码索引（`evidence/parsers/e0300-rawindex.py`）定
  真空洞；任务书候选 FUN_6f718a70/FUN_6f7160f0 经体核对排除（零调用槽
  分配器/访问器）。
- **定谳**：两洞同一写方 **FUN_6f72a230=Terrain geoset 构建体**（引擎调试串
  "Terrain geoset cache"）——0x1c 条目数组宿主=TerrainModel+4（**vc=块=
  AUTerrainModel**，0x94 步，每块 4×4 格），填充 FUN_6f72a590（+0 纹理对象/
  +4 tile 号/+0xc 游程长/+0x10 线性格序/+0x18 槽号）；0x4c 槽布局 asm 级
  全钉（+0xc 位置流/+0x1c 法线流/+0x2c UV 流/+0x3c 索引；填充=FUN_6f740ac0·
  72a590·718400·740cb0·741610）；触发=构造脏 0x8000+装载后 FUN_6f72ee30+
  逐帧 FUN_6f738950（可见惰性构建/不可见释放）；数据源=TerrainVertex+8 tile
  字节→逐格分层 FUN_6f71e7e0→CellInfo（ctx+0xf4 地面 tile 表纹理对象）。
- **W3 判读勘正**：原版对局地面=逐格 tile 纹理游程带（FUN_6f7376e0→
  FUN_6f737860→FUN_6f7377b0：底 tile+过渡层按角掩码，逐游程绑定 tile 纹理）；
  「对局地面=纯色覆盖层」仅覆盖 vc+0x64 CModel 一层，**「全 tile 纹理=非原版
  外观」判读作废**；E-0268 面②「地面 pass=纯色」仅指 FUN_6f737150。
- **四未决处置**：①②③销案（vt 槽 40/全局流写方 FUN_6f72f790·72f6e0/
  FUN_6f6c8d00=码转串），④改述（+0x154=fmt，写方沿留）。**勘误候选×10**
  在档（cell+0x44=索引缓冲、TerrainModel+0x80/84=索引、FUN_6f0e3500=vt 槽
  40 等）——消费以 E-0300 增补三 J/K 节为准。
- **验证**：evidence_index_format 5/5；提交清单恰为本窗文件。
- **未决**：脏位 4 置位方；TerrainModel+0x78 写方；层表装载写方；CliffModel
  文件体→节点生成方；FUN_6f727010/72d1d0 内部；FUN_6f71d880/715d20 判读；
  块级槽 UV 顶点序含义；运行期取值（ctx+0x960/0x150/能力位/fmt·conv 应用侧）。
- **坑**：`search_bytes` 模式须按机器码短形写（imm8 范围的 0x4c/0x1c 用
  `6B /r ib`/`83 /r ib`，非 `69 … imm32`，否则对实存序列零命中）；Ghidra
  伪码丢 ECX/EDX 寄存器实参（FUN_6f0e35b0 的顶点数/位置指针、FUN_6f704950
  的纹理对象）——绘制契约一律以 asm 为准。

### w41 第 7 轮（2026-11-23）＝W3 消费刀：Terrain geoset 地面游程带落码+合帧（入口判阻塞）

- **目标**：E-0300 增补三 L 节契约消费——地面 tile 纹理游程带（过渡带）
  数据面+GPU 绘制带+frame3d 合帧；cliff/水面/层环三带按闭合度处置。
- **证据**：E-0300 增补三（消费注记五；零新 job——写码窗纪律）；消费中
  在档 raw 直读复核六体（FUN_6f741980/733490/713e90/6f7712e0 调用形等）。
- **实现**：`render/terrain_geoset.rs`（数据层+CPU 光栅 oracle+
  `GEOSET_UNSUPPORTED` 注册表 15 项）+`render/terrain_geoset_gpu.rs`（批发
  射顶点流+逐发射纹理绑定+`FUN_6f705090` conv=0 直绘形；fmt→E-0234 档=
  `GeosetBlendPlan` 显式声明）+`frame3d.rs` `TerrainLayer::Geoset{ground,
  overlay}`（E-0268 面②四段序 ①→③ 同 pass 序；帧相机=结构化拒）；未闭合
  输入全部显式入参（角记录 +8/tile 表/特殊格谓词/uv_shift/混合档/采样器）。
- **验证**：`tests/render_terrain_geoset_e0300.rs` **6/6**+库内 16/16——
  合成隔离对拍+α 档确定性+错误面六面+三图声明输入（特殊格=∅、P=64、
  变体旗 A=全 false/B=载荷宽 512 两套）全帧 GPU==CPU oracle+双跑+A≠B+
  跨图互异+抽样 16 发射隔离+真图叠放；结构锚=三图层数直方图→CellInfo
  23777/53216/36892+水格 2496/2436/10（探针钉值）；帧哈希（声明输入 A）：
  BootyBay `621ad552…`/IceCrown `7b2bc8f7…`/Forestwalk `33b7bc06…`（叠放
  BootyBay `8e1aa4c2…`=E-0298 overlay-only 帧一致）。**声明输入下的传输
  等价，不宣称原版地面外观**。
- **入口裁决**：**判阻塞**——角记录 +8 高 nibble 分类体（FUN_6f72e390/
  6f72e210/6f72e290/6f7262b0 raw 均不在档）、FUN_6f727010 返回值（M⑸）、
  tile 表字母路径表序（三图 `tileset_flag=0`）+变体旗源（FUN_6f6fe930）、
  P 运行期源（FUN_6f0e4f00）、fmt=0/2 应用侧语义、cliff/水面/层环三带
  数据源（M⑵⑶⑷）——`game_client` 未接、**诊断编码不退役**（不写猜测
  回退；`TerrainLayer::Diagnostic` 回退链维持）。
- **连带修复**：`terrain_overlay.rs` 四角顶点序勘正（(TL,TR,BR,BL)→角
  偏移表 DAT_6fa583c4/d4 序 (TL,TR,BL,BR)，E-0298 八期 X——原序与
  {i,i+1,i+2, i+2,i+1,i+3} 三角剖分不配对、每子格左楔形漏画；一像素/
  子格验证面像素中心恰在对角线上不暴露，本刀合成叠放 k=8 暴露；E-0298
  套件 8/8 不变、E-0282 旧钉值随勘正 8/8）。
- **未决**：e0300.md 消费注记「W3 契约洞清单」（六体 raw+FUN_6f727010
  asm=下批取证向量）；勘误候选⑾（+8 高 nibble=cliff tile 表下标）/⑿
  （装载形态原点常量存疑）归归属窗复核。
- **坑**：多轮 LNK1104 全库级概率失败（预热收敛配方复用）；Python heredoc
  分隔符名不一致吞尾行。
## w41 停轮注记（2026-11-20；2026-11-23 第 6 轮更新）

本窗六刀落 main：498f7e92（R1 E-0299）/64bb5ae5（R2 法线刷新环+全量
2814/0）/745f4b7e（R3 E-0300 四带）/d8442f1d（R4 增补数据源）/
54cf6be2（R5 增补二 cliff 放置）+E-0235 索引行瘦身修复刀；第 6 轮取证刀
=E-0300 增补三（`git log -- docs/evidence/e0300.md`）。DoD：
W1 ✅（w35）｜W2 ✅（R 残余全清：E-0299 收口+装载形态法线=负结论级
定谳全 NaN）｜W3 **半闭（第 7 轮）**——地面游程带数据/GPU/合帧落码（`TerrainLayer::
Geoset`，声明输入验证面）；**入口判阻塞**（契约洞清单在档：+8 分类体/
FUN_6f727010/表序/变体旗源/P/混合语义）+cliff/水面/层环三带=取证前置
（诊断编码未退役）｜W4 ✅。

**续窗入口**：①W3 收口取证小批（六体 raw：FUN_6f72e390/6f72e210/6f72e290/
6f7262b0/6f6fe930/6f0e4f00+FUN_6f727010 asm；闭后接 game_client 入口+
诊断编码退役收口——装配面已在 `terrain_geoset.rs` 备好显式入参）→
②cliff/水面/层环三带数据源（M⑵⑶⑷）→③余未决按需小批（脏位 4 置位方、
TerrainModel+0x78 写方、层表装载写方）。
坑：ps1 必须 powershell -File 跑；CAS 竞速本轮四遇（w40/w42/w43 并发
活跃）rebase 全过零事故。

> 合并注记（2026-11-24）：第 6/7 轮（增补三+W3 消费刀）为本机两刀、当时
> 未推送——下方第 8 轮开工时不可见（其「前提缺口实录」如实）。第 8 轮
> 已闭上方续窗入口①所列六体清单（⑾⑿ 含翻案），入口阻塞解除；旧两洞
> 版「续窗入口」文本被本节（第 6/7 轮更新版）取代，不重复保留。

### w41 第 8 轮（2026-11-23）＝取证班：E-0300 增补四·W3 契约洞清单收口（10 发）

- **目标**：任务书六项清单（+8 高 nibble 分类四体/L·R·S 判定/字母路径表序/P 运行期源/fmt=0/2 应用侧/⑾⑿ 复核）+预算余量铺续窗入口②。
- **前提缺口实录**：任务书所引「增补三/M 未决项清单/⑾⑿ 编号/台账 R6·R7/地面游程带已落码」在本机 main（==origin/main，2026-11-23 20:46 fetch 无新）、stash、worktree、悬空提交、其他克隆与全部可达存储**均不存在**——本班按任务书给出的具体函数地址执行，六项编号为本班重建；缺口已呈收班报告归用户裁决。
- **基础设施**：共享 REA 桥自 11-20 21:12 起冷死（driver.pid 4328 已亡、spool 无 stop 残留/无积压）→按 tools README 恢复（--warm 冷开 520286ms，pid 30856，rea 6.8.0/Ghidra 12.1.4）→Game.dll e04d1716… 逐位同；10 发 210 调用零 isError 零空结果，subject digest 全发复核；双跑（job k）八关键体 asm 规范化摘要哈希 8/8 ALL-MATCH。
- **证据**：E-0300 增补四（job e/f/g/h/i/j/p/q/k/r 十份+摘要 evidence/summaries/e0300-w3-contract-bands.txt；零行为码零 crates/ 改动）。
- **定谳**：K=+8 高 nibble 分类四体+写方链 asm 全钉（**⑾ 闭**：ctx+0xf4 句柄表下标+哨兵 0xf 'NOTH'/0xe 越界+变体 byte9>>5；支撑体 6f72e020/6f72cf30/6f732fa0/6f7262b0/6f725350/6f725520/6f722f10/6f713e40 全取）；L=FUN_6f727010 返回 {−1,0,1,2}+FUN_6f726f10 'H'128/'R'64/'S' 三档 {32,96,64}+FUN_6f733040 16×0x18 方位表钉值（含 'R'→'L' 镜像串）；M=字母路径（Terrain.slk 0x41 步行首字节扫+同首字母 4CC 收集）+6f6fe930=纹理对解析器+**6f6c8d00 勘误（4CC→串助手非装载核）**；N=6f0e4f00 设备 +0xd4 getter（7B）；O=**fmt=混合档**（0x6fbedb08 六 dword 块→槽 38→device+0x38c..0x3a0→6f0eb230 尾段 glBlendFunc 双表 {ONE·ZERO/SRC_ALPHA·1−SRC_ALPHA/SRC_ALPHA·ONE}+glAlphaFunc；过渡带 fmt={首 0/后续 2}=真源；层表条目新字段 +0x158；**事实②勘误 vc+0x84=idx 非纹理**）；P=**⑿ 翻案：X9/Y9=逐角坐标量化 (origin+col×128)/128+256 非原点常量**（E-0249 事实D/E-0298 七期W·九期AB 勘误链、八期 Z 写站闭=装载体自身、FUN_6f729920 界缓存自洽；**w41 R2「装载形态全 NaN」前提作废——terrain_normal.rs 须按逐角坐标重写，归消费窗**）；Q=0x1c/0x4c 联合生产体 FUN_6f72a230/6f72a590（qsort CellInfo 分组→0x1c 条目清零分配→0x4c 槽 +0x34 顶点流/+0x44 索引填充——**停轮注记续窗入口①两洞主闭**，+0x24 法线沿留）。
- **W3 入口落码契约**（e0300.md 增补四末段）：六输入全闭（绘制形/三容器/双 nibble/逐角坐标/L·R·S/双装载路径），唯 0x4c 槽 +0x24 法线=结构化缺口不阻塞其余带——**W3 消费刀可开工**。
- **未决**：0x4c +0x24 法线填充方；层表 +0x154/+0x158 写方；b08 语义；DAT_6fb6a4f4 写方；6f712950 判读；E-0298 消费侧连锁勘误落地（归消费窗）。
- **坑**：①任务书前提与仓库实况不符（上游底稿缺失——多窗任务书派发链断档，需用户侧核对）；②共享桥三日无人用已冷（恢复配方=--warm 冷开~9min+首发 open_binary 验 digest）；③本班期间邻窗（菜单 TRACKS 瘦身班+战斗 r27）19 提交并发——TRACKS 旧 TR-RENDER 挂号行已被瘦身归档（docs/old/TRACKS-archive-20261123.md），本班挂行落新节；EVIDENCE.md 邻窗在途行与我的行同文件不同行，提交走 HEAD+仅我增量。

### w41 状态勘正（2026-11-24 文档窗·合并 cce3ec8c 后进度对拍）——W2 回开

- 上方停轮注记 DoD 行「W2 ✅（R 残余全清：E-0299 收口+装载形态法线=负结论级
  定谳全 NaN）」的**后半依据已被推翻**：本档第 8 轮 P（fb53a95d，随合并落位）
  asm 定谳 X9/Y9=**逐角世界坐标量化** `(origin+col×128)/128+256`、非原点常量
  ——E-0298 七期 W/九期 AB 主假说证伪，装载期法线非全 NaN。
- **不受影响面**：w41 R2 消费刀主体（`FUN_6f71f570` 法线公式转录+
  `FUN_6f727b70` 邻域+`FUN_6f73cd30` 全图刷新环）与 E-0299 收口——受影响的
  只是「装载形态」域的几何解读（原点常量读法下的 dx≡dy≡0⇒全图 NaN 退化
  推论）。
- **待办（归消费窗，TRACKS TR-RENDER 可写刀行已挂）**：
  `render/terrain_normal.rs` 装载形态模型按逐角坐标重写——模块文档
  「X9/Y10=原点常量」（terrain_normal.rs:16）与
  `tests/terrain_normal_e0298.rs` 的 NaN 退化钉值随勘正；重写落地前 W2 记
  **回开**（DoD 对照现值：W1 ✅｜W2 回开｜W3 半闭·入口已解锁｜W4 ✅）。
- TRACKS「台账末节索引」本轨行已同步（2026-11-24）。

## w42 续窗（2026-11-24 开，世界渲染消费窗·主目录）

窗=主目录（COLLABORATION 2026-11-20 改制；基点 dab0939c=origin/main）。撞面声明：
主域 render/terrain_*+game_client 对局入口；禁触 world_runtime/attack_*（战斗
R28 班并行）与菜单域（复验窗并行）。开工复核：Game.dll e04d1716…/War3.exe
487622df… 逐位同；纯消费零新 job。

### w42 第①轮（2026-11-24）＝消费刀：terrain_normal 装载形态逐角坐标重写（W2 复绿）

- **目标**：台账「w41 状态勘正」待办——E-0300 增补四 P 翻案消费；
  `render/terrain_normal.rs` 装载形态模型按逐角坐标重写；公式/邻域/刷新环
  主体不动。
- **证据直读（零新 job，在档 raw）**：①`FUN_6f733490` 循环体 asm（job j
  `out-20261123141651-e0300j-loadform-origin-jrca.json`；双跑 job k 同体汇编
  149 行逐字节一致，规范化 sha256 前 16=`146877a531de7443`）：
  `DIV [width]` 余数=col、商=row；X 轴=CVTDQ2PD（`SHR EDX,0x1f` 选修正表
  `[0x6f9517c0]={0,2^32}`=无符号 dword→double）→CVTPD2PS→`MULSS
  [0x6f95d80c]=128.0`→`ADDSS origin_x`→`ADDSS [0x6fa5954c]=32768.0`→
  `MULSS [0x6f952108]=0.0078125`→`CALL FUN_6f7712e0`→`SHL 0x17`；Y 轴同构
  （origin_y，商，`SHL 0xe`）；打包次序 `ESI=X9<<23|h14`→`AND 0xff803fff`→
  `OR Y10<<14`。四常量字节=job q read_bytes（00000043/00000047/0000003c，
  subject e04d1716 同）+修正表字节=E-0017/E-0231 在档读（00000000×7+
  0000f041）。②`FUN_6f7712e0` 全尸 asm（job j results[4]）：float→int64
  **向零截断**；NaN/±inf 走 0x6f77146b 门=`0x8000000000000000`（低 dword 0）；
  越界阈 [0x6fa5aad8]/[0x6fa5aad0] 字节未在档=沿留（|v|<2^63 域内不达）。
- **实现**（公式/邻域/刷新环主体逐字不动）：`quantize_corner_axis(offset,
  origin)`=逐指令转录（u32→f64→f32→×128+origin+32768→×1/128→trunc；非有限
  →i64::MIN）；`pack_origin` 改=原点角（col=row=0）经同式（旧式 `origin/128
  +256` 退役——截断形与旧式在非 128 网格原点上可区分，测试钉值
  (-100,100)→(255,256)）；`from_w3e(idx,width,tile,origin)` 增 width 实参
  （DIV 除数）改双 float 原点、内部 (row,col)=(idx/w, idx%w)、按 asm 次序
  `AND 0xff803fff` 打包；模块文档「装载形态=原点常量⇒全图 NaN」段整段翻案
  重写（相邻角恒差 1 ⇒ 内部角 dx≡dy≡256、N=(−256·dz_x,−256·dz_y,65536)、
  装载期法线即真值）。
- **验收**（`tests/terrain_normal_e0298.rs` 重写 **6/6**）：①量化转录锚
  （BootyBay 原点角 X9=158/Y10=206 探针锚+逐角 rec0 位域直读 bits23-31/
  14-22/0-13+相邻角恒差 1+decode==origin+128×col/row 位级+截断形
  (-100,100)→(255,256)+向零截断 ±0.5→0+无符号偏移 0x80000000→2^31+256+
  NaN/±inf→i64::MIN）；②decode_z 位算术锚（不变）；③公式锚改=装载形态
  手算 N=(−256,−256,65536)+合成退化输入（全同记录）NaN 不静默修正；
  ④flat 合成例改=内部角 (0,0,1) 位级 z=1.0 零 NaN；⑤三图 oracle=逐角
  坐标位级（decode==origin+128×col/row 全角）+内部角零 NaN+单位长+
  独立 flat5 计数（五记录 key 全同，严于公式 flat）+双跑同哈希。
  **新钉值**：NaN 角=0（翻案后装载期零 NaN，旧 {18145,36481,25281} 作废）、
  flat 角 {10319,15200,11018}、flat5={0,0,0}、边界零 {576,768,640}、总角
  {18721,37249,25921}、hash `49b49165b74dd20d`。⑥触及回归
  render_terrain_geoset_e0300 6/6 绿。
- **连锁账目**：E-0249 事实D「X9/Y10=原点整型标度」勘误；E-0298 索引行
  翻案 token 回写（七期 W/九期 AB 主假说证伪+消费注记四全 NaN 前提作废）
  =TRACKS 待核清单行 11 裁决（归本窗，行删）；E-0300 消费注记（本轮）；
  台账 W2 复绿（DoD 对照：W1 ✅｜W2 ✅｜W3 半闭·入口已解锁｜W4 ✅）。
- **坑**：①本机 Rust 工具链已迁 `D:\c-migrated`（CARGO_HOME/RUSTUP_HOME
  User 环境变量+PATH 指向）——裸跑 rustup 会从 C: 空壳拉下载（本轮误触发
  一次，仅留 downloads/*.partial 已清，D: 侧未动）；cargo 调用一律显式
  `CARGO_HOME='D:\c-migrated\.cargo' RUSTUP_HOME='D:\c-migrated\.rustup'
  PATH="/d/c-migrated/.cargo/bin:$PATH"`。②工作树含战斗 R28 班在途改动
  （battle 台账/EVIDENCE/TRACKS/e0257.md）——本窗 EVIDENCE/TRACKS 行与其
  零重叠，提交走 HEAD+仅本窗增量 blob。

### w42 第②轮（2026-11-24）＝消费刀：W3 入口接线（game_client 对局入口接地面游程带+诊断退役）

- **证据契约（写码窗只认 e0300.md「W3 入口落码契约」段+增补四 K/L/M/N/O；零新 job）**：
  - 六输入闭面承载：①四带绘制形（fmt=混合档：O 班表钉值 src={1,0x302,0x302,0x302}/
    dst={0,0x303,0x303,0x1} 与 E-0234 m 表 `BLEND_SRC/DST_E0234` **同表互证**——
    fmt0=glDisable(GL_BLEND)≡BlendModeE0234::Opaque、fmt2=(SRC_ALPHA,
    ONE_MINUS_SRC_ALPHA)≡::Alpha）；②三容器生产（0x1c+0x4c(+0x34/+0x44)=Q 班闭；
    +0x24 法线=未决①结构化缺口不阻塞）；③双 nibble（K 班闭：高=ctx+0xf4 句柄
    表下标+哨兵 0xe0/0xf0+变体=byte9>>5）；④逐角坐标（P 班闭+第①轮重写）；
    ⑤L/R/S（L 班闭）；⑥双装载路径（M 班闭）。
  - **注册表重映射**（GEOSET_UNSUPPORTED 15 项→按增补四未决 1..5+K 残余）：
    - 销案 2：LowCliffCornerKind（L 班 FUN_6f727010 asm 钉）、FmtApplication
      （O 班表钉值）。
    - 改述 5：CornerTileClassifier→CliffWaterNibbleRebuild（K 班判别/值公式
      asm 在档；**序依赖重建**〔水支读已重建邻角 rec+8 高 nibble〕+ref 行
      fourCC=FUN_6f6c8280 列映射未证——CliffTypes.slk 列序（零桥 PE 直读：12 列）
      +字段名表 6fa515c0（field5=groundTile/field6=upperTile）钉值在案）；TileTableLetterPath→
      改述（M 班展开序钉；表内容↔w3e nibble 对合未逐）；UvParamRuntime→改述
      （N 班 getter 体级闭=设备 +0xd4；运行期值未证）；CliffTypeHeight→改述
      （'S' 三档钉值 {32,96,64}=L 班；full_z 单记录形未接 3×3 邻域上下文）；
      NoGroundGateWriter→改述（装载态 bit3=0=FUN_6f73d9f0 构造清 0xd6 有据；
      运行期置位方沿留）。
    - 新增 4（增补四未决）：SlotNormalFill（0x4c 游程槽 +0x24 法线填充方）、
      LayerTableLoad（层表 +0x154/+0x158 写方）、BindBlockB08（b08 语义+
      DAT_6fb6a4f4 写方）、WaterGeom（FUN_6f712950 判读+6f720b00/6f729b80 细节）。
    - 保留 7+1：ConvPath/SortedListPath/InlineEntryBand/CliffBand/WaterBand/
      LayerRingBand/VisibilityOrder+TileVariantFlagSource（改述：6f6fe930=纹理
      对解析器判读在档、返回值数值语义未证）。
  - **诊断编码退役声明**：对局入口 terrain 选择=Geoset 主路径（成功→
    `Geoset{ground, overlay}` 四段序 ①→③）；构建失败=SCENE-GEOSET-FAILED/
    ABSENT 结构化行+**不回落 Diagnostic 管线**（`TerrainLayer::Diagnostic`
    枚举保留〔测试面〕、对局入口退役）。
- **验收输入/预期**：
  1. `render_terrain_geoset_source`（新套件）：三图 GeosetSource::from_w3e→
     build→oracle——position.z 升级 full_z（cliff 门 'H'/'R')+normal=第①轮
     法线刷新环 vs w41 声明输入（z=flat+level、normal=(0,0,1)）——**顶视
     oracle/GPU 帧 xy 不变 ⇒ w41 三图帧哈希钉值保持**（621ad552…/7b2bc8f7…/
     33b7bc06…——位级回归锚：decode==origin+128×col/row 已在第①轮测试位级
     断言）；特殊格=∅/P=64/变体旗 A=全 false 维持声明口径。
  2. game_client 入口（headless 末帧）：SCENE-GEOSET 行（blocks/emissions/
     cliff-water-cells 审计）+PRESENTED terrain=1；三图 smoke（BootyBay）。
  3. 全量 `war3rs.ps1 test` 绿。
- **验证（正式验收线）**：`./war3rs.ps1 test` **EXIT=0、2885/0、286 套件零 LNK1104**（CARGO_TARGET_DIR=target2 定向）。全量含本刀新套件 render_terrain_geoset_source 5/5+terrain_normal_e0298 重写 6/6+game_client_entry e2e 7/7+真档 BootyBay headless smoke EXIT=0（SCENE-GEOSET blocks=1152/slots=3929/emissions=2777 与 w41 结构锚一致；PRESENTED terrain=1）。
- **环境事件（target2 换目录根因，归用户域）**：旧 `target/` 产物中发现 **202 个"墓碑" exe**（360 安全卫士 10:17-10:18 批量隔离：getsize=0/句柄锁死/rm·mv·Get-Item 全 Permission denied；探测脚本在 .local/w42r1/ 无入仓件）——workspace 形态复用旧 metadata hash 文件名必撞 LNK1104，且失败集逐轮随机不收敛（每轮 5~8 个、前轮已过的后轮再败）。`-p` 单建形态因 feature unification 指纹不同链新文件名可绕，但与 workspace 轮产物不兼容（不递减）。**CARGO_TARGET_DIR=target2 换目录后一次全链通过**。在档口径「LNK1104 根因=360+Defender 双杀软零排除，治本加白仍待用户手动」——本轮实证其形态升级（隔离墓碑化），加白建议面=`target*/debug/deps/*.exe`。target2 留存（磁盘增量~40G），用户可裁定回收。

## W3 第二批取证窗（2026-11-24 开，主目录·纯取证零码）

窗=主目录（COLLABORATION 改制）。撞面声明：只取证登记不触 crates/；git 操作走
sentinel+window_stage，仅本窗文件（docs/evidence/e0300.md、docs/EVIDENCE.md E-0300 行、
docs/TRACKS.md TR-RENDER 行、evidence/jobs·raw·summaries 增件、本台账本节）。
开工复核：git fetch 齐平（origin/main==HEAD==24630e50；4b1fee5d/fb53a95d 均可见）；
Game.dll e04d1716…b09d0c3a 逐位同（13187048B）；共享桥热（pid 26348，未冷启未终止，
binary_session 绑定=同目标）。

### 目标与查库先行

`render/terrain_geoset.rs` GEOSET_UNSUPPORTED 17 项按价值序批量收口（任务书九项）。
查库先行：`e0300-rawindex.py` 全库索引（11014 结果/5644 地址）+逐句读在档体约 45 个；
**在档体零重投**，真空洞才投 job。任务书候选与库况差异：九项涉及的绘制/装载体大多
在档（增补三/四已铺），真空洞集中在 SLK 访问器族（6f6c8280 等七体）、Terrain.slk 行带
（6f6cffa0/6f6d1810/6f6cabe0/6f6dd650/6f6c9520/6f722980/6f722f80）、层表装载候选、
纹理对数值域、旗标/b08 站。

### 证据：E-0300 增补五（4 发 51 调用零 isError；双跑 7/8 ALL-MATCH）

| job | raw | sha256 前 16 |
|---|---|---|
| job-e0300s-band2-a | out-20261124124553-e0300s-band2-a-89ay.json | 6ace41032206135d |
| job-e0300t-band2-b | out-20261124125448-e0300t-band2-b-n54x.json | 94bfeb6cf2cc7c86 |
| job-e0300u-band2-c | out-20261124125757-e0300u-band2-c-kevc.json | 0a3b3c9699433db1 |
| job-e0300v-band2-d | out-20261124125948-e0300v-band2-d-ya06.json | 0c3021e32469e3db |

摘要=`evidence/summaries/e0300-band2-nines.txt`（自足含摘录）。登记格式纪律测试见收班验证。

### 九项状态（销案 4／改述 7／核 6）

1. CliffBand：**改述**——五体链钉（6f748c90 池 get-or-create/6f749a00 深拷贝〔RTTI
   AUCliffGeoset〕/6f742080 放置/6f73e130 变换/6f714650+6f714520+6f72c2f0 吸附 conform/
   6f7279d0 角高核）；**6f713700 模型名 %d 恒 0**（变体仅纹理换）；余=Storm MDL 文件体
   解析核 FUN_6f749130。
2. WaterBand：**改述**——斜坡链闭（6f712950/6f712360/6f715ff0/6f717820 全编排）；
   TerrainModel+0x78 写方仍未定位；**M⑵ 候选勘误排除**（6f7160f0 的 +0x78=u16 变体
   索引缓冲非水纹理指针）。
3. LayerRingBand/LayerTableLoad：**改述**——结构面全钉+**勘正：ctx+0x310=堆指针**
   （事实④/J7 渲染丢间接层）；head +0x108/条目 0x17c 步全字段（+0x10c/0x140/0x144/
   0x154/0x158/0x15c/0x160/0x164/0x178）；teardown=6f721930；层带门=6f721d60；层对象
   生产=6f718a70（6f71a0f0 层覆盖测试）；ShoreWave=层对象 +0x44/+0x48（6f721870/
   6f7425e0/6f715110）；**装载写方未定位**（四路负面结论在档；下一向量=ctx+0x964/
   968/96c 置位方反查+6f72ee70 上游）。
4. SlotNormalFill：**销案**——FUN_6f72a230 尾 `6f73ee20+6f740da0` 级联；游程槽
   +0x24 法线=块级槽法线（6f740ac0 产）按条目线格序拷贝（6f740cb0），无独立填充体。
5. TileTableLetterPath：**销案**——表内容=输入 4CC 列表序（6f73d020 append+重映射环
   +尾段 Terrain.slk 全行 col1 匹配 6f722980）；字母路径=同首字母行收集序（6f6d18d0）；
   **自动判选 6f722f80**（直方图 argmax→同字母行全等→ctx+0x1cc=0）。
6. TileVariantFlagSource：**改述**——比较式 asm 钉：**+0xc=(uint)(FUN_6f6fe930 出参
   EDX > 栈出参) 有符号**；**勘误：E-0268 b/增补三 J6「出参<param_1」读法作废**
   （param_1 槽被 EDX 出参就地覆写）；出参=装载对象 +0x18/+0x20，数值命名沿留
   〔推断：512×256 宽>高⇒旗=横向图集位〕；debug 色=6f6ecf00 平均色。
7. CliffWaterNibbleRebuild：**改述**——**列映射闭**：6f6c8280 asm 字段号=6−(col≠0)
   （col1→field6、col0→field5；col0 空/`_` 回落 col1、col1 空返 0）；**行+0x1c=
   upperTile、行+0x20=groundTile**；四串槽 +0x24=field0 组合路径（"%s_%d" 变体名）/
   +0x128=field0/+0x22c=field1/+0x330=field7/+0x434=field8；余=序依赖重建扫描落码面。
8. CliffTypeHeight：**销案**——3×3 上下文=6f727b70 收集+6f726e80 角字符+四角位
   {0,2,6,8} 计 L/H 三型→{32,96,64}（与 R8 钉值全合）；bit2 附加层=6f727660 式
   （6f72e140+6f725e50 位置分类==4 门；ctx+4/+8 数组 0x78 步 float 网格采样）——
   ctx+4/+8 装载写方沿留。
9. BindBlockB08：**改述**——**DAT_6fb6a4f4 写方闭**=6f6fe9e0（23B setter，清零时
   6f6ef750(0)）；六站 resolve=五读者+一写者（语义=注册表路径纹理装载开关）；b08
   xrefs={0x6f017a50,0x6f70497c/990(6f704970 写站)}；0x6f017a50=未分析 thunk
   （read_bytes：`MOV ECX,0x6fbedb08; JMP FUN_6f0c44a0`）；**6f0c44a0 反编译
   invalid_request=读者体沿留**。
10. WaterGeom：**销案**——FUN_6f712950/6f712360 判读+FUN_6f720b00（三槽类释放）/
    6f729b80（CellInfo 收集）细节钉。
11. 三运行期项确认：NoGroundGateWriter/UvParamRuntime/VisibilityOrder 静态侧无写方
    （不追，任务书口径）。

### 未决与下一写码窗入口

- 取证余项（下批向量）：①层表装载写方（收窄后两路）；②TerrainModel+0x78 写方
  （M⑵ 排除后真空洞）；③Storm MDL 文件体解析核 FUN_6f749130（cliff/水面带绘制
  前置=文件体域）；④FUN_6f0c44a0 体（b08 读者）；⑤FUN_6f6fe930 出参数值命名；
  ⑥ctx+4/+8 附加层数组装载写方。
- **写码窗入口（第二批消费契约，e0300.md 增补五末段）**：SlotNormalFill 落码
  （6f740da0 式级联）＋CliffWaterNibbleRebuild 半壁（双源 fourCC 选择）＋
  TileTableLetterPath 断言转录＋CliffTypeHeight 3×3 上下文+bit2 空集形＋
  TileVariantFlagSource 布尔面——**cliff/水面带绘制仍阻塞于 MDL 文件体解析域**。
- 坑：①查库提取器两改形（xrefs/resolve 的 normalized_result=列表/字典/字符串三形，
  batch_decompile 体走递归走读；procedure_assembly 的 normalized_result=纯字符串）；
  ②in-place 覆写参数槽是 Ghidra 伪码比较式误读高发形（6f713e90「出参<param_1」
  实为两出参互比——asm 定谳）；③F 首报 TLS 中断重试即过。

### 验证

evidence_index_format 5/5（`war3rs.ps1 test` 单套件实跑）；提交清单恰为本窗文件。

## w43 续窗（2026-11-25 开，世界渲染第二批消费窗·主目录）

窗=主目录。撞面声明：render/terrain_normal+terrain_geoset+terrain_geoset_source+
game_client Geoset 面+新测试；菜单域（第 45 轮取证窗并行，E-0303）零接触。
开工复核：29173344==origin/main、ef9de063 在史；Game.dll e04d1716…/War3.exe
487622df… 逐位同；纯消费零新 job、本机零启动零 attach。

### w43 第①轮（2026-11-25）＝消费刀：W3 第二批消费（E-0300 增补五契约 1/3/4/5；契约 2 停落）

- **目标**：任务书五条——SlotNormalFill 级联/CliffWaterNibbleRebuild 半壁/
  TileTableLetterPath/CliffTypeHeight/TileVariantFlagSource 布尔面；注册表 17→13。
- **查库复核（逐体回读 raw，摘要自足声明不采信）**：四份 band2 raw sha256 与
  登记表逐位同；契约 1/3/4/5 asm 相符落码；**契约 2 两洞停落**（红线）：
  ①契约文字「col=1→field6=upperTile、+0x1c=upperTile、groundTile 空回落
  upperTile」与 asm 反写——FUN_6f6c8280 asm `6−(col≠0)`⇒col=1→field5、
  FUN_6f7190b0 +0x1c=field5、名表 [5]=groundTile/[6]=upperTile（零桥）、
  FUN_6f73d020 尾段 CCliffDB 单例取 field5 匹配、CliffTypes 语料 upperTile
  列仅 COrd 有值、「groundTile∈表」行序 ref 集==三图 w3e ref_ids 同序全等
  （CLdi,CLgr/CNdi,CNsn/CAgr,CAdi）——四处互证；②行 +0x24 组合路径依赖
  FUN_6f17c1a0/6f6deb20 体不在档。登记任务记录未决，不动证据档原文
  （消费注记四登记勘误候选三条，归 E-0300 归属窗）。
- **证据直读增得（零新 job）**：FUN_6f7279d0 高度读出站对 FUN_6f726f10 第
  三参=**PUSH 0**（零桥字节 0x6f7279f1）——'H' 档高度加成 0；FUN_6f72d1d0
  扫描集=4 记录（角偏移表相减）非 4 cell×4 角；FUN_6f727010 尾段分派三格
  (ra≤1?1:−1)；T 表 0x6fa59590/5a0 16B={0,0,0,2,2,0,2,2}、乘数 0.25/0.75/0.5
  零桥复核；**w42① 前的 `byte9==b'H'/'R'` 字面角型读法作废**（三图 byte9==0x48
  命中 352/1756/1155 ≠链式 'H' 64/0/0——角字符=链计算非字面量）。
- **落码**：terrain_normal.rs 角型链五函数+S_TYPE_TABLE+full_z 网格化
  （bit2=空集形态）+corner_normal/loadtail 网格索引形；terrain_geoset.rs
  FUN_6f740da0 级联重构（条目槽零填→块尾级联，位级等价）+tile_variant_flag
  布尔面+注册表 17→13+evidence() 全改写；terrain_geoset_source.rs 契约 3
  双路径（字母路径+自动判选+对合断言=结构化拒）+layer_cap 入参+链式 z；
  game_client 入口接字母路径+变体旗（载荷宽>高，推断标注）+cap15；新测试
  render_terrain_geoset_band2 8 测。
- **验收**（预期值=探针 e0300-band2-consume-probe 机械生成，双跑
  ALL-MATCH sha a72414d5…）：定向 band2 8/8+terrain_normal_e0298 重钉 6/6
  （BootyBay flat 10313〔旧 10319〕、oracle hash 14a5b31f…〔旧 49b49165…
  作废〕）+geoset_source 5/5（**w41 三图帧哈希钉值保持**——链式 z 不入顶视
  xy；z 加成角数重钉 93/0/0）+geoset_e0300 6/6+gpu_e0212 4/4+
  evidence_index_format **5/5**；全量 `war3rs.ps1 test` **2937/0、289 套件、零 LNK1104、EXIT=0**（target2 双跑双绿）。
- **连锁账目**：e0300.md 消费注记四（勘误候选三条：契约 2 反写/字面角型
  作废/'H' PUSH 0）+EVIDENCE E-0300 行开发/增补列+TRACKS TR-RENDER 三行+
  本节；任务记录 worldrender-w43a-20261125.md。
- **坑**：①探针原型两处转录错误（16 记录集/分派三格）被 asm 复核纠正——
  「自足」摘要必须逐体回读；②并行测试临时文件竞态（原子序号后缀）；
  ③python -I GBK 坑复发；④共享 EVIDENCE/TRACKS 与菜单 45 轮取证窗在途
  撞面——提交走 HEAD+仅本窗增量 blob。

## w44 续窗（2026-11-26 开，世界渲染取证班·主目录·纯取证零码）

窗=主目录。撞面声明：只取证登记不触 crates/；git 操作走 sentinel+window_stage，
仅本窗文件（docs/evidence/e0300.md 增补六、docs/EVIDENCE.md E-0300 行、
docs/TRACKS.md TR-RENDER 三处+台账索引行、evidence/jobs·raw·summaries·parsers
增件、本台账本节）。开工复核：16abe04f==origin/main；Game.dll e04d1716…b09d0c3a
逐位同（13187048B）；共享桥冷死→--warm 恢复（pid 36964）。

### w44 第①轮（2026-11-26）＝取证班：契约 2 收口+增补五余向量批+MDL 域边界（E-0300 增补六，5 发）

- **目标**：任务书三目标——契约 2 两洞补证+三条勘误候选裁定；增补五「仍未闭
  的面」六向量+ctx+0x988；MDL 解析核族与 cliff/水面带契约。
- **方法**：查库先行（rawindex 11311 结果/5783 地址：四体+七助手+层表候选族
  全不在档）；零桥先行攒批（本机无 w64devkit objdump——那是另一台机器，新写
  capstone 版 `zero_disasm_cs.py` 入 evidence/parsers/）；共享桥 5 发 55 调用
  零 isError（job a/b/c/d/e），摘要双跑同哈希 1afbb7dc…，asm 双跑 5/5
  ALL-MATCH（含跨会话 6f6c8280 一例）。
- **定谳**：
  - **勘误三条终裁（消费注记四→本窗）**：①列映射反写成立——FUN_6f6c8280
    asm `6−(col≠0)`+名表 0x6fa515c0 零桥 12 项全钉（[5]=groundTile/[6]=
    upperTile）+FUN_6f7190b0 asm `PUSH 1→+0x1c/PUSH 0→+0x20`+语料 upperTile
    全 `'_'` 唯 COrd——**正读法：+0x1c=groundTile、+0x20=upperTile**；②byte9
    字面角型作废成立；③'H' PUSH 0 成立但**地址修正**（6a 00 实址=0x6f727a3a、
    调用站=0x6f727a42 全库唯一 E8；w43① 记 0x6f7279f1=字节转录误差）。
  - **契约 2 定稿**：行四串槽+双 fourCC+oldID 布局钉；组合路径=
    sprintf("%s\%s%s", Q(texDir), Q(texFile), ".blp")（变参骑栈 asm 钉；
    Q=Tempest 注册表覆盖查询；域绑定=推断标注；clone=SLK 列直拼）；CCliffDB
    ctor/注册表查登记三助手钉；CliffTypes 12 列序钉。
  - **六向量处置**：⑤宽高定谳（池记录 +0x1c=W/+0x20=H，旗=(W>H) 升定谳；
    w43①「+0x18/+0x20」微勘）；④b08 闭案（FUN_6f0c44a0=零置原语非读者，
    Ghidra not_in_procedure 根因）；⑥附加层语义闭案（FUN_6f73fa20 逐帧驱动+
    条目域图+FUN_6f7232a0 终施）；①半闭（**CTerrain ctor=FUN_6f70be00**：
    ctx+0x154=CPriorityQ<TerrainLayerPriority>+显示缺省 0x964=1/968=1/96c=0/
    970=0x7d91+**ctx+0x988=int((MaxHeight 注册表−DAT_6fbede6c)/128)**+
    ctx+0x964 setter=FUN_6f722210 置脏；**层表 ctx+0x310 装载写方仍未定位**
    （FUN_6f7281d0=CPriorityQ push 排除；入口疑虚分派））；②+0x78 沿留真空洞。
  - **③ MDL 域边界契约**：**勘误 FUN_6f749130=名→条目哈希查重非解析核**；
    装载链 asm 全钉（池单例 0x6fbedf5c→**MDLHANDLER**（"HMDLHANDLER"，
    vftable=0x6fa643fc 8 槽）→FUN_6f8193a0 装载+装配回调→FUN_6f748c90 vt+4
    工厂→FUN_6f749a00 深拷贝）；**vt0=FUN_6f819a50 含 MDLX 魔数=文件读取分派
    入口**；RTTI 域名=MDLDATA/CMdlScanner/mdl_scan；**FUN_6f749c10=CliffGeoset
    装配体**（MDLDATA 源容器→节点三流+组项+纹理槽全布局）。**真缺段=文件体
    读取器**（FUN_6f819a50+CMdlScanner/mdl_scan→MDLDATA），建议独立取证班。
- **未决**：层表装载写方（虚分派消除）；TerrainModel+0x78 写方；MDL 文件体
  读取器；附加层条目生产方；FUN_6f73f7a0 细读（低优先）。
- **坑**：①bash heredoc 中文长文截断复发（e0300.md 追加半途而废）——改
  Write 工具写临时档+cat 拼接收口；②本机无 w64devkit objdump（零桥脚本原依赖
  是另一台机器的）——capstone 5.0.7 替代成 `evidence/parsers/zero_disasm_cs.py`；
  ③`zero_disasm_cs.py` 首版回溯把文件偏移当 VA（修复=site+(i−off)）；④w43①
  的 PUSH 0 地址记载为字节转录误差（asm 复核纠偏）。
- **验证**：raw 5 份 sha256 入档；subject digest 全发=e04d1716…；摘要双跑
  同哈希；零写码零 crates/ 改动（evidence_index_format 收班跑）。

### w44 第②轮（2026-11-26）＝消费刀：契约 2 定稿落码（E-0300 增补六 O 节；纯消费零新 job）

- **目标**：增补六「契约 2 定稿版」（CliffWaterNibbleRebuild）全量落码+注册表
  销案+入口接线。用户令「直接开始写码」即本刀。
- **查库复核（逐体回读，零新 job）**：FUN_6f741980 全尸+四分类体+两索引源+
  查插/行获取/方位串全在档（e0249s/e0300e/e0300i）；关键读法 asm 复核。
- **消费中勘误候选两条（归 E-0300 归属窗裁定）**：
  1. **「序依赖」读法作废**：FUN_6f725350 asm 0x6f725437 读 `[rec+0xa]` 非
     `[rec+8]`——重建读域全装载态 ⇒ **序无关**（增补五 W/消费注记四两读法废）。
  2. **「每图恰 1 角 <ref 计数」不符**：实测 byte10>>4 分布 BootyBay
     {1:17978,15:743} 等；重建覆盖=4265/4360/25 角（消费注记三记载有误）。
- **落码**：新模块 `render/terrain_cliff_types.rs`（CliffTypes 12 列解析+行域
  {+0x1c=groundTile/+0x20=upperTile 回落}+组合路径 texDir\texFile.blp+
  ref_rows+`rebuild_corner_nibbles`=FUN_6f741980 全图单遍转录〔三支分类+
  水支双槽+NOTH/查插/0xe0 终段〕）；`corner_grid_from_w3e` 签名扩
  （refs+&mut tile_table；`refs=[]`=声明输入形）；game_client 入口接
  CliffTypes 装载+真 ref 行+SCENE-GEOSET 审计 `rebuild=refs{N},nonE{M}`；
  `TerrainTextureAssembly::from_ids`；GEOSET_UNSUPPORTED 13→**12**（销案
  CliffWaterNibbleRebuild）。
- **验收**（预期值=探针 `e0300-w45-rebuild-probe.py` 双跑 ALL-MATCH sha
  684d1f26…）：新套件 render_terrain_cliff_types **6/6**（语料列映射/ref 行/
  合成双槽/bit3/NOTH/查插/三图直方图钉值）+source **5/5**（w41 帧哈希保持=
  声明输入形回归口径）+band2 8/8+geoset_e0300 6/6+terrain_normal 6/6+
  gpu_e0212 4/4+entry **7/7**+lib **591/0**；BootyBay headless smoke EXIT=0
  （SCENE-GEOSET rebuild=refs2,nonE4265=探针钉值位级吻合；emissions
  2777→2723=水岸角并入游程分组的引擎真值形）。全量见任务记录。
- **坑**：①RUSTUP_HOME 正确值=`D:\c-migrated\rustup`（无点——记忆里
  `.rustup` 为半态副本，误用触发组件重装报错；CARGO_HOME=`D:\c-migrated\cargo`
  的 bin/cargo.exe 直呼可绕 shim）；②合成测试表 fixture 笔误（upper fourCC
  不在表→插入 idx2≠预期 1）——探针/Rust 双实现互证即刻暴露；③mod.rs 整文件
  EOL 翻转（python 编辑 LF vs HEAD CRLF）——盘面归一收口。

### w44 第③轮（2026-11-26）＝取证班：MDL/MDX 文件体读取器面闭合（E-0300 增补七，7 发）

- **目标**：增补六 Q 缺段（cliff/水面带绘制最后前置）。用户续令「继续下一刀」。
- **方法**：查库先行（MDL 族全不在档=真空洞）；零桥三跳 RTTI 反解（td→col→
  vtable[-1]，MDLHANDLER col 反解=已知 vftable 互证）定位类族+两处 MDLX 比较
  点；桥批 w44f..l 七发全取全尸（resolve_containing_procedure 裁定粘连区边界）。
- **定谳（增补七 R/S/T 节）**：勘误两条（MDLHANDLER vftable 真身 3 槽/6f81efb0=
  错误上报非解析核；Q 节「vt0=MDLX 分派」「大解析核」读法作废）；mdl_scan/
  CMdlScanner=文本词法扫描器类；**MDX 容器定稿**（MDLX+{tag,len,payload} 恰尾
  消费+装载仲裁名尾改 'x'+块表 22 块全钉）；**块记录结构**（VERS 4B/MODL 0x174B/
  TEXS 0x10c→+0x12f4/MTLS 0xa4→+0xdc8〔LAYS 0x48 层〕/GEOS 200B→+0x1bb4
  〔VRTX 0x1c 交织+定序表 8 子段+UVAS〕）；消费闭合互证（解析容器偏移↔
  FUN_6f749c10 读形五处同构）。**T 节=cliff/水面带最终契约：实现前置全闭**
  （容器读取器+块子集 VERS/MODL/TEXS/MTLS/GEOS+跳过兜底+三记录结构+装配+
  绘制形；文本路声明不实现——消费域=二进制 .mdx）。
- **未决**：层体字段（6f828c60）/装载收尾（6f81dd60）/anim-track 族/SNEM/
  定序表字节钉（增补七 1..5）。
- **环境**：360 加白交互（手动步骤已交用户；验证=链接重测待用户确认）。
- **坑**：无 cc 填充打包区让零桥 body() 越界（边界以 resolve 为准）；4CC 手工
  字节序解码两处翻车（以块处理器语义反证为准）。
- **验证**：raw 7 份+摘要双跑同哈希 f9c63bd5…；零写码零 crates/ 改动。

### w44 第④轮（2026-11-26）＝消费刀：cliff/水面带装载链＋装配落码＋E-0235 对账回写（带绘制阻塞登记；纯消费零新 job）

- **目标**：任务书五步——①装载链 ②装配 ③cliff 带 ④水面带 ⑤入口接线＋注册表销案；并先行
  对账「E-0300 增补五 R／六 Q／七 S 的文件体读取与装载编排条目」×E-0235×model.rs。
- **前提纠正（用户令，核实成立）**：MDX 文件体读取面早在 E-0235 取证并落码
  `crates/war3/src/model.rs`（`parse()`＝FUN_6f819a80；分派表/读原语/TEXS·MTLS·GEOS/
  层体/SNEM/收尾/仲裁/装配体/池表全在库）——w44③ 只查了 REA rawindex 而重取一轮。
  本窗不新写读取器，MDX 一律走 `model::parse`。
- **对账（第一步，零码）**：13 体＋增补七未决 1..5 逐条回读在档伪码/asm（表在 e0300.md
  消费注记六）。增补七未决 1/2/4/5 销案（1=E-0235 事实⑧、2 定性不成立、4=事实⑮＋刀12、
  5=本窗零桥钉）、3 大部已闭。两档读法冲突三处按 asm/字节权威裁定：
  ①GEOS 定序表（零桥 0x6fb77fc0，带引擎标签串）＝VRTX+0x00/NRMS+0x10/PTYP+0x40/PCNT+0x50/
  PVTX+0x60/GNDX+0x30/MTGC+0x70/MATS+0x80——增补七 S 节 VRTX/NRMS 记反；
  ②`FUN_6f749c10` 组环＝PTYP×PCNT×PVTX 绘制组（asm w44e）——E-0235 事实⑭③/㉓③「矩阵组展开
  （MTGC/MATS）」读法不符；纹理门＝`TEXS.path[0]≠0` 非「replaceable 分流」；
  ③`FUN_6f82bd00`＝`[count][n×{f32,vec3,vec3}]`→记录 +0xb8（E-0235 文件序正确，增补七
  「VRTX 交织」读法不符）。途中又钉一条：行 +0x128/+0x22c 串槽＝`FUN_6f6c8330/6f6df090`
  的 `"%s\%s"` 自拼接（增补六 O「列值」漏此步——语料路径 `Cliffs\Cliffs…` 对合）。
- **阻塞登记（③④ 整段留下一刀，不半落）**：`FUN_6f742080`／`FUN_6f73f610` 尾调同一变换体
  `FUN_6f73e130`，其旋转换阵 `FUN_6f1ad590`／逐顶点变换 `FUN_6f1ab630`／平移写入
  `FUN_6f1ade60`／`FUN_6f729040` 本体**不在库**（全库 raw/文档零命中）＋`FUN_6f726380`；
  连带仅伪码单发体的 asm、缺省纯色桶类别实参、`DAT_6fbede6c` 运行期值、`TerrainModel+0x78`
  写方——向量清单在 e0300.md 消费注记六「阻塞清单」。
- **落码**：`render/terrain_model_load.rs`（格枚举 FUN_6f715ff0→cliff 拼名 FUN_6f713700／
  斜坡拼名 FUN_6f725990→变体探测 FUN_6f726570→池 FUN_6f748610/6f749130→仲裁 FUN_6f81ab30
  〔`.mdl`→`.mdx`；文本路=结构化拒〕→`model::parse`；纹理路径 FUN_6f6fe6d0）；
  `render/terrain_cliff_model.rs`（FUN_6f749c10 装配：节点三流/绘制组/纹理槽＋替换
  FUN_6f748380＋跨语言规范串）；`model.rs` 三处对账直接补丁（零长节门／`MaterialLayer::
  uv_set_id` 访问器〔旧名 uv_slot/alpha_u32 错位〕／MTGC·MATS 文档归属）；
  `terrain_cliff_types.rs` 谓词开 crate 可见＋`water_index_source`；`terrain_geoset.rs`
  仅注册表文案（CliffBand/WaterBand 改述余项，不销案，12 项不变）；game_client 入口新增
  `SCENE-CLIFFMODEL` 审计行。
- **验收**（预期值=探针机械生成：`evidence/parsers/e0300-w44d-static-pins-probe.py`
  ＋`e0300-w44d-model-probe.py`〔任务书三图 BootyBay／LostTemple／DotA v6.83d，独立 Python
  MDX 解析〕，摘要双跑 ALL-MATCH）：新套件 `render_terrain_model_load` **5/5**——三图请求序
  哈希／计数（BootyBay cliff12·ramp2393／LostTemple 28·3154／DotA 39·2153）／三图并集
  **100 模型装配规范串哈希 Rust＝探针**（`774713ec…`）／形状（每模型 1 节点·1 绘制组 mode 3·
  1 纹理槽 replaceable 0xb）／组合纹理 sha256／入口审计行；库内单测 +10。
- **验证**：`cargo check --workspace --all-targets` EXIT=0；lib 642/0；回归 14 套件全绿
  （含 w41 三图帧哈希钉值保持、BootyBay smoke `SCENE-GEOSET rebuild=refs2,nonE4265` 保持）；
  **全量门（隔离树：HEAD 335db76f＋仅本窗文件叠加，testdata 为 Junction）`war3rs.ps1 test`
  294 套件 2985/0/0 EXIT=0、`build` EXIT=0**——主目录同刻因菜单窗在途改动（`render/geoset_anim.rs`
  等 8 错）编译即红，不代修不采信；日志与基准声明在任务记录。
- **勘正候选 11 条**归 E-0300／E-0235 归属窗（e0300.md 消费注记六）：E-0300 侧八（「文件体
  读取器=唯一阻塞」「MDL 族全不在档」与 E-0235 重叠、定序表记反、6f82bd00 读法、未决销案、
  SDNS 笔误、Q 节组项/槽字段、**增补六 O 行串槽自拼接**、J8 ×32→×128）；E-0235 侧三
  （矩阵组展开读法〔连带 anima.rs 注记〕、replaceable 分流门、MaterialLayer 字段命名错位
  〔连带 drawpass/model3d 的 uv_slot 消费面，归菜单窗复核〕）。
- **坑**：①探针/测试里方位表「匹配键」是表内原串（HRAA/AHRA…），镜像串只出现在文件名；
  ②`MapArchive::open` 要求整档（HM3W 头），地图夹具不可手工剥 0x200；③探针漏
  `sys.stdout.reconfigure` 即 GBK（记忆在档的坑复发）；④LNK1104 本窗再现且可收敛
  （lib 单测 8 轮、14 目标 4 轮），不预设归因；⑤自己早先对 `FUN_6f726570` 缓存槽式的
  「非单射」心算是错的（展开=3+3·l1+27·l2+9·l3+84·tile+l0，值域内单射）——以探针实测为准。

### w44 第⑤轮（2026-11-26→27）＝取证窗：变换步矩阵原语＋放置·变换·吸附·绘制全链（零桥、零 REA job）

- **目标**：任务书①–④——五矩阵原语全尸（布局／乘向／角轴／第三参／平移／法线）、连带 12 体
  asm、三个零散值、`TerrainModel+0x78` 写方，并把「cliff 带／水面带放置·变换·吸附·绘制落码契
  约」定稿；w44④ 登记的阻塞清单（e0300.md 消费注记六）全部向量收口。
- **前提**：共享桥冷（驱动未运行、队列 7），按纪律不预热、不开冷桥——**零 REA job**，全程零桥
  capstone 5.0.7（函数边界沿 `probe_e0250e_cells.py` 规则）；零 `crates/` 触碰、零 War3.exe 启
  动。查库先行：五原语与内层轴角体 `FUN_6f1ad5f0` 全库无体（真空洞），12 体仅伪码单发。
- **取证结果**（e0300.md 增补八 A–C 节；摘要
  `evidence/summaries/e0300-w44e-matrix-probe.txt`）：矩阵＝16 个 f32 行向量约定（平移在下标
  12／13／14；`FUN_6f1ab770` 使 B 先作用、A 后作用；`FUN_6f1ad590`＝`this:=R·this` ⇒ 先旋转后
  平移；逐顶点含平移；轴角阵第三参＝「轴已归一、跳过归一」）；放置形位型锚（角 `bfc90fdb`、
  `R=[b33bbd2e bf800000 0 0 | 3f800000 b33bbd2e 0 0 | 0 0 3f7fffff 0 | 0 0 0 3f800000]`、
  `z(L)=128·L−256`）；放置／变换／吸附（近角门 `a<4 ∧ c<4`、双线性、回写门 ε=2⁻²²）／绘制（逐
  纹理槽重发顶点流后画全部组）／重放置生命周期全链 asm 级钉死；`FUN_6f703b80` 调用站 EDX 不参
  与（体自置 `edx=3`）；`DAT_6fbede6c` 写方＝初始化 thunk `0x6f017bb0`（`128.0×(−2.0)`）；
  `TerrainModel+0x78`＝ShadowTexture 记录指针（写站三处，负结论两通道）。
- **定稿契约**：e0300.md 增补八 E 节（八步，各列输入／输出／常数位型／适用范围；「仍缺」八项单
  列）——下一刀=**写码**，写码窗只认该节。
- **勘正候选 8 条**（增补八 D 节，归归属窗裁定）：①「水面带」`FUN_6f737620／6f737500`＝块阴影
  贴图投影 pass；②`FUN_6f714520` ε 括注 2^-23 应为 2^-22；③纯色回退＝色类 2＋α 表下标 3；④
  `FUN_6f729040`＝恒等阵再置位（冗余）；⑤`FUN_6f705090` 第 2 栈参＝统计桶；⑥`DAT_6fbede6c` 写
  方闭合；⑦**称谓与 CliffTypes 列名相反**（H/L 码路读行 `+0x22c`＝`rampModelDir`／
  `CliffTrans`，字母码路读行 `+0x128`＝`cliffModelDir`／`Cliffs`；语料对合 32/32＋94）；⑧方位
  表第二串≠文件名镜像。
- **验证**（探针自检 15 项全过；主摘要与普查摘要双跑 `ALL-MATCH`）：跨通道——在档 Ghidra 汇编
  16 份对 capstone 逐指令零差异、在档体文本 59 份直调序列「序列同 57／集合同 2／异 0」；机械对
  拍——接线钉 327 条、整数下标 9 式 7292 组、位级模型 474 项、语料对合全符。聚焦口径：仅跑
  `cargo test --workspace --test evidence_index_format`（5/0/0，EXIT=0）；全量未跑（零行为代
  码）。
- **坑**：①手抄三处被机械通道纠正——矩阵乘下标（`A[k·4+i]·B[k·4+j]` 误）、`FUN_6f726570` 缓存槽
  式（`lea` 链 ×9 误记 ×2）、`FUN_6f712360` 四角序（层[1]／层[2] 对调）——手写公式一律过数值／
  符号执行对拍再入档；②bash heredoc 传含转义的 Python 会被吃层（旧坑复发）——含转义／中文的内容
  一律 Write／Edit；③`Write` 一次 300KB 解析失败——探针按模块拆写；④探针 `--write` 已加自检不过
  即拒写；⑤Ghidra 在档体文本有两种形态（C 伪码／大写汇编列表），检索须按首行分类。
- **未决**（增补八 F 节）：待桥项（新体 Ghidra 伪码／asm／xrefs 复采）；裙边体 `FUN_6f736d50`
  与阴影贴图子系统＝下一取证班；称谓勘正裁定；`FUN_6f732f20` 语义。

### w44 第⑥轮（2026-11-30）＝消费刀：放置·变换·吸附·发射序落码（E-0300 增补八 E 节；纯消费零新 job）

- **目标**：任务书「落码范围（只认 E 节 1–8）」——格记录解码→世界→格→条目生成（w44④ 拼名／变体探测
  先对账）→放置原语→变换→吸附→重放置前三段→绘制形；接 game_client 对局入口；注册表销案。开工基点
  HEAD=`d85ceec7`、提交基点 `af3246b7`（对局线 B4 推进 main，文件面与本刀不相交）；零 REA job、零 War3.exe 启动。
- **查库复核**：增补八 A／B 节全部函数体 asm 逐体回读。在库旧件对账两条**不复用**——`render/world_coords.rs`
  （E-0268 面④：floor 取整／返记录下标非格键／缺行界）与 `render/terrain_blend.rs`（`corner_normal_family`
  加法结合序≠asm、NaN 语义相反）；`terrain_geoset::cliff_node_uv` 复用（阴影投影节点 UV 来源）；「仍缺④」
  门与取值体＝w44② 在库落码件，复用。
- **对账（步 3）**：w44④ 拼名／变体探测／缓存槽／方位匹配／占位替换与增补八 asm 一致；**方位表字段语义
  两对对调**（放置偏移＝+8／+0xc，条目范围偏移＝+0x10／+0x14）→`terrain_model_load.rs` 对账直接补丁；
  类型纹理 `FUN_6f725bc0`（旗标 `(类型号&~0x2e)|0x11`＝`FUN_6f6fe6d0` 旗标指针值，E-0252 事实③）本窗落码。
- **落码**：`render/terrain_cliff_band.rs`（新；A 节矩阵原语＋E 节 1–7＋类型纹理＋带编排＋几何规范串）、
  `render/terrain_cliff_draw.rs`（新；E 节 8：设备调用边界上的发射序——cliff 纹理面 `FUN_6f736c20`
  未上传支＋阴影投影 `FUN_6f737500` 节点段，阴影纹理对象与块级 quad＝结构化占位）、`terrain_geoset.rs`
  注册表 12→15（销 `CliffBand`／`WaterBand`，新登 `CliffSkirt`／`ShadowProjection`／`CliffReplacePost`／
  `CliffDevicePath`／`CliffTypeTexture`）、`render/mod.rs` 两条声明（CRLF 保持）、game_client 入口
  `SCENE-CLIFFBAND` 审计行（`SCENE-CLIFFMODEL` 行尾改指向新行，数值钉值不变）。称谓按 E 节「H/L 码路／
  字母码路」，模块文档列旧称谓对照。带**不入呈现**。
- **验收**（预期值＝探针 `evidence/parsers/e0300-w44f-cliffband-probe.py` 机械生成，双跑 ALL-MATCH；自检
  对合已登记 w44d 请求序哈希与 w44e R／Mv／Mn 位型锚）：新套件 `render_terrain_cliff_band` **8/8**——
  三图四份规范串 sha256（变换后／吸附后几何、cliff 纹理面发射序、阴影投影节点段）、全部计数、首个
  H/L 码路条目 Rust＝探针；旗=0 重放置后几何逐位不变；Booty Bay 入口行整行＝探针钉值。四份哈希在
  Rust 首次编译通过时即位级吻合。
- **继承未决的消费侧落定**：边界角法线载荷（E-0298 六期 T 沿留）——近角吸附顶点取到它时三图命中
  190／247／957，吸附法线真实取值取决于该未决项（z 回写不受影响）；本层照 IEEE 算但不钉（逐顶点
  Pending 标记＋`BandIssue::BoundaryPayload`，规范串法线位打 `?`）。
- **勘正候选 8 条**（e0300.md 消费注记七；归各档归属窗）：矩形层号扫描无钳位（A 节文字与 w44e 手写模型
  的 `min(c,w)/min(r,h)` 不成立，I-Q 未覆盖该体）；E 节步 8「统计桶 −1」应为 cliff 桶 0／阴影桶 2＋
  转发参 −1；`FUN_6f714650` 对格键 −1 无防护；bit2 附加层加成体地址 `6f726660`；「仍缺⑦」可收窄为
  旗标位命名；`terrain_blend.rs` 结合序与 NaN 语义；`world_coords.rs` 取整／格键／f64 混算；方位表
  字段旧标注。
- **坑**：①长文件一次写到底两次出现尾部残片（模块后半、测试后半）——改分块写（Write 前半＋Edit 追加
  后半），以编译器为准核对；②同一批并行调用里「改文件」与「编译／读文件」并行会读到旧内容——有依赖
  的调用必须串行；③手算样例三连错（格键掩码 18 位、合成网格角点数与格数、矩形含行＝H）——自检红先核
  自己的钉值，实现无误时不动实现；④`near_corner_gate` 首版漏 NaN（`comiss+ja` 无序亦跳），语料无
  NaN 位置故三图读数不暴露，由单测拦下。
- **验证**：主目录聚焦口径全绿（新套件 8/8、同域 8 套件、库内 `terrain_` 55/0、`cargo check --workspace
  --all-targets` EXIT=0）；**全量门（隔离树：提交基点 HEAD `af3246b7`＋仅本窗 16 件叠加，testdata 为 Junction）`war3rs.ps1 test` EXIT=0、310 块 3147 passed／0 failed／0 ignored、零 LNK1104、零 SKIP_ENV**（基线 309 块 3133＋本窗新套件 8＋库内新单测 6；开工基点 d85ceec7 上同 16 件一读＝309 块 3129／0／0）；`war3rs.ps1 build` EXIT=0。日志与基准声明在任务记录 `.zcode/plans/worldrender-cliffband-draw-20261130.md`。

## 补记（2026-11-29，E-0305 落码连带：w41 三图帧哈希钉重钉；菜单窗代录，零 job 零 War3.exe）

- `render_terrain_geoset_source::three_maps_source_truth_chain_oracle` 的 `W41_FRAME_HASHES` 随 BLP JPEG 路四分量分量序修正（E-0305，E-0235 刀4 读法勘误）重钉：`621ad552…`／`7b2bc8f7…`／`33b7bc06…` → `b249cb14…`／`17fd8e4e…`／`a18ee1b3…`。单变量归因已验（仅换回旧映射件 ⇒ 旧钉值三图全数复现；GPU==CPU oracle 两口径都成立——变的是贴图载荷，不是光栅面）。本档此前「w41 三图帧哈希钉值保持」的记载对当时为真，旧钉值自此失效；详 `docs/evidence/e0300.md` 消费注记补记。

### w44 第⑦轮（2026-11-30）＝取证班：裙边体／阴影掩码贴图子系统／重放置后处理／设备层调用边界（E-0300 增补九；零桥零码零 job）

- **目标**：任务书 Q1–Q6——闭增补八 E 节「仍缺」八项，给 w44⑥ 登记的五个结构化 Unsupported（`CliffSkirt`／`ShadowProjection`／`CliffReplacePost`／`CliffDevicePath`／`CliffTypeTexture`）铺落码契约；验收向量＝合成块的真实字节执行读数。开工基点 HEAD=`e397284c`；共享桥冷（驱动未运行）——未预热、未投 job、未另开冷桥；零 `crates/` 触碰、零 War3.exe 启动、零 attach。
- **查库**：在库回读增补八／消费注记七、E-0268／E-0234／E-0106／E-0274／E-0252／E-0298／E-0249／E-0212／E-0112／E-0127（设置 id 表：`miplevel`＝0x09、`texquality`＝0x08、`unitshadows`＝0x0e）／E-0026·E-0055·E-0095（INI 读键族）；本窗新增面全部零桥 capstone 首采＋在档 raw 互证（体文本直调序列 110 份、procedure_assembly 21 份）。
- **方法**：读 asm 的每一式先写成手写模型（`e0300-w44g-models.py`，纯 Python／numpy f32），再在 unicorn 执行台（`e0300-w44g-emu.py`＋`-scenarios.py`）跑 Game.dll 真身取读数逐位比对（`-compare.py`／`-compare2.py`，32 节全符）；负结论两独立通道。对拍拦下并改正手读错误四处（`FUN_6f701d50` 字节打包方向、mip 起始层下首层尺寸不钳 1、`FUN_6f0e35b0` 置空规则、裙边体法线指针）。
- **事实**（详 `docs/evidence/e0300.md` 增补九 A–E）：①裙边体 `FUN_6f736d50` 的门 `[0x6fb6a5f0]` 盘面 0 且全镜像无写站⇒**原版 1.27 恒早退**（裙边＝空操作）；生成式逐指令判读（索引 `{i,i+N}`、GL_LINES、色类 0xc、外扩 32.0f、NaN 照 IEEE）。②`ShadowTexture`＝每块一张 16×16 掩码贴图：记录/创建、填充式 `texel=LUT[B+0x100·(边界旗∧网格 bit4)]`、色源＝`UI\MiscData.txt` `[FogOfWar]`（dword＝0xAARRGGBB、元组序 (A,R,G,B)）、四表 LUT、标脏规则（块级恒整幅；像素矩形→块集 ÷16 式）、投影 pass 编排与回退门（32768 例穷举）；块级 quad 源＝`FUN_6f740ac0`（位置/法线）＋`FUN_6f718400`（UV／索引／节点 UV，与位置角序一一对应——增补三 J6 勘正）；**无投影矩阵**（映射全在 UV：0.9375 缩放、0.0390625 偏移、块边长 512）。③重放置后处理：三体为尾跳 thunk、`FUN_6f741770` 本体与矩形实参闭；`FUN_6f73f580` 恒不上传（`ctx+0x150` 唯一置 1 途径＝控制台 `termesh`）；上传体 `FUN_6f73f430` 整式。④设备层到调用边界：格式 (0,2)＝`ctx+0x224/0x228`、`FUN_6f0e35b0` 置空规则、`FUN_6f705120`＝线框边展开（原版不可达：`ctx+0x970` 位 6/7/15 无可达写方、`ctx+0x95c≡−1`）、逐块灯色取点式、`miplevel` 偏好→`dev+0xd4`。⑤旗标 `0x11` 位命名与缺省桶 `0xAARRGGBB` 定谳。
- **销案**：增补八「仍缺」①–⑧全部闭合（销案表见增补九 G）：`CliffSkirt`／`CliffReplacePost`／`CliffDevicePath`／`CliffTypeTexture` 可落码（裙边与重放置上传段＝空操作＋审计）；`ShadowProjection` 落数据面（掩码贴图内容＋几何/UV＋调用序），**呈现仍阻塞**＝投影 pass／回退绘制的设备状态（混合、纹理环境、深度）未取证；沿留＝脏后重传路径、0xa0 槽对象注册方、43 体待桥复采、运行期面（他机配方，增补九 J）。
- **勘正候选**（增补九 K；归各档归属窗）：消费注记七候选 1 成立并细化、候选 3「越界读」不成立、候选 4 **不成立**（`0x6f727a69` 的目标＝`0x6f727660`）；增补三 J6 块级槽 UV 顶点序与位置角序一一对应（M 未决⑺可销）；E-0268 `FUN_6f705120`＝线框边展开；D-7 称谓说明。
- **验收向量**：探针 `evidence/parsers/e0300-w44g-cliffskirt-probe.py` v1（自检 24 项全过、双跑 ALL-MATCH，输出 sha256 `2c4f1ffff6b8b859…`；手写模型 × 真实字节执行 32 节全符；FogOfWar 20 行 LUT sha256；三图裙边向量 skirt_all＝执行通道 `0e8470a6…`／`2bf7de03…`／`933cbbf8…`）。
- **坑**：①unicorn 执行台的整函数替身对同址重复挂钩不生效——复用 rig 时须把可变状态挂到 rig 属性上（闭包抓旧值会读到上一场景的数据）；②合成对象布局错误会以「绑定块对象为 0」之类读数暴露——先核自己的合成件再怀疑真身；③`python -I` 下 heredoc 超 ~150 行尾残，长脚本用文件；④`Write` 工具路径打错会在仓外建目录（本窗 `D:\code\GameCodeCode\…`，已移回并删除）；⑤自检期望先跑后填——首跑 7 项不符全是台架（解析标记、thunk 字节形、对齐填充判据），逐项对照读数再定稿。
- **验证**：零行为代码，未跑全量；`evidence_index_format` 套件结果与日志见任务记录 `.zcode/plans/worldrender-w44g-cliffskirt-ev-20261130.md`。
- **下一窗入口**：写码窗（消费增补九 F 节：四项销案＋掩码贴图数据面，以 H 节向量为验收）或取证班（投影 pass 设备状态＝呈现阻塞首项；脏后重传路径；43 体待桥复采；运行期面走他机配方）。

### w44 第⑧轮（2026-12-01）＝消费刀：增补九 F 节落码（裙边空操作／掩码贴图数据面／重放置 bit0 支全序／设备层调用边界／类型纹理；注册表 15→11；纯消费零新 job）

- **目标**：任务书「落码范围（只认 F 节 1–5，逐字）」——CliffSkirt 空操作、ShadowProjection 掩码贴图数据面（**呈现不落**）、CliffReplacePost bit0 支全序（上传段空操作）、CliffDevicePath 调用边界抽象、CliffTypeTexture 旗标位命名＋缺省桶色；注册表按 G 销案表处置；接 game_client 对局入口审计行扩列。开工基点 HEAD=`839fe885`==`origin/main`；零 REA job、零 War3.exe 启动、零 attach。
- **查库复核**：增补九全文＋可执行模型件 `e0300-w44g-models.py`＋探针摘要 B2／B3／B4／D／I1／I2／I3 逐段回读；`FUN_6f740ac0`／`6f721a50`／`6f741770`／`6f73f750`／`6f73f580`／`6f72abd0`／`6f727210`／`6f742500`／`6f701d50`／`6f729fc0`／`6f73d850`／`6f73d8b0` asm 直读对合文字式。在库对账：`terrain_geoset::block_level_uv`（w41 R7）与 K4 真身对拍不符——只引用不重裁，另写 `block_slot_uv`；`terrain_cliff_band::dispatch_dirty_bit0` 保留为段级件（不清位），全序与清位落新模块；`terrain_cliff_draw::plan_text`＝w44f 规范形（与已登记探针冻结同形）。
- **规范形裁定**：w44f 四份规范串钉值保持——操作流里 `DrawGap::Unsupported` 退役换真实操作（裙边调用点／掩码贴图绑定／块级 quad 段），规范串的 `U skirt`／`U shadow-texture`／`U block-quad` 站点行保留原记号（`U`＝站点行字头，不再表示缺口）；完整无损失的调用序走 `DeviceCall` 流（虚槽级事件骨架对拍 `cliff_face` 模型 20 例与投影 pass 8 组）。
- **落码**（`crates/war3/src/render/`）：新 `terrain_fog_lut.rs`（色源 `FUN_6f701d50` 打包／四表三元组／两段渐变 LUT 32bpp·16bpp）、`terrain_fog_mask.rs`（`FUN_6f72abd0` 记录全量重建／标脏族／`FUN_6f727210` 填充式／`FUN_6f0eb600` 上传参数／行变换；创建站两处＋色深／边界旗设置体）、`terrain_cliff_shadow.rs`（`FUN_6f725030`／`6f740ac0`／`6f718400` 块级 quad 源、投影 pass 编排与回退门、脏位分派表、`dispatch_bit0` 全序）、`terrain_cliff_device.rs`（7 原语调用边界、格式 (0,2)／(0,3) 语义、置空规则、mode→GL 表、类型纹理旗标位命名、缺省桶 `0xAARRGGBB`、灯格取点）；改 `terrain_cliff_draw.rs`（占位换真实操作＋三件调用流构造）、`terrain_geoset.rs`（注册表 15→11：销 `CliffSkirt`／`CliffReplacePost`／`CliffDevicePath`／`CliffTypeTexture`，`ShadowProjection` 改述「数据面已落、呈现阻塞」）、`terrain_cliff_band.rs`（仅文档对账）、`render/mod.rs`（四条声明，CRLF 保持）、`bin/game_client/main.rs`（`SCENE-CLIFFBAND` 扩列 `skirt=gate0,calls<N> replace-upload=off wire=unreachable mask-tex=<块数>`）。新套件 `render_terrain_cliff_shadow` 16 测＋机械生成的向量文件。
- **验收**（预期值＝探针机械生成：外部生成器 import 已登记手写模型、按 `compare.py`／`compare2.py` 同种子复现 I2 的同一批输入；生成器自检＝模型 LUT 20 行 sha256 逐行等于摘要 I1）：FogOfWar LUT 20 行 sha256、INI 元组→dword；脏块 84 矩形、纹理脏矩形 16 步、迷雾填充 12 例、GL 上传参数 2048 例摘要＋7 例抽样、迷雾贴图创建 4 组、纯色 6 色、行变换 2 例；块级槽 UV·索引·节点 UV 40 块（格 640／特殊格 200）、块级 quad 15 轮；回退门 32768 例摘要、脏位分派 184 例摘要、投影 pass 8 组、cliff 纹理面事件骨架 20 例；三图门=0 调用 2405／3182／2192 次零事件与 bit0 支全序清位；w44f 四份规范串钉值、Booty Bay 入口审计行整行（扩列后）保持。**先红后绿**（首跑 EXIT=101 未解析模块）。
- **消费中纠错（向量拦下）**：`MASK_OFFSET`／`MASK_SCALE` 的 f32 位型手写错（应 `3d200000`／`3f700000`）——被 40 块 UV 向量拦下，改为按值定义；`shadow_pass_plan` 首版在 pass 门不过时仍报回退调用——被投影 pass 8 组拦下；库内单测三处手抄钉值错（W7 夹具的 `new_letter`／`EntryKind::Letter`、`MIN[3]`、`BUCKET_COLOR_TABLE[0xc]`）与生成器三处（cliff 面组元组序、脏矩形步后态切片、十六进制格式）——均先核钉值后改钉值，实现无误处不动实现。
- **仍阻塞**：投影 pass／回退绘制的设备状态（增补九 I2）＝呈现阻塞首项；脏后重传路径（I7）；0xa0 槽回退对象注册方（I5）；两宿主可达性与运行期实值（I8／I11）；特殊格谓词与块原点写方（声明输入）；掩码贴图记录数只在审计里重建一次、创建站宿主未接入产品装载序。
- **勘正候选**（e0300.md 消费注记八；归各档归属窗裁定）：增补九 D7「类 0xc→青」与色表 c=12＝`0x008080ff` 不符（青＝c=13；裙边生成式色类 0xc 实际色 `0xff8080ff`）；增补九 B3／I1「10 键」——`FUN_6f729fc0` 单次调用读 8 键。
- **坑**：①手写 f32 位型连错两个（`0.9375`／`0.0390625` 的位型）——常数一律按值定义、位型只放进断言并由模型向量核；②`git show HEAD:path > 副本` 再 `rustfmt --check` 对含 `mod x;` 的文件（`game_client/main.rs`）会因找不到子模块文件而静默零输出，误判「HEAD 干净」——判 HEAD 是否 fmt 干净须连子模块一起取，或只看 `git diff` 的 hunk 归属；③同套件两个语料测试并行时临时地图同名（`w44h_{pid}_map.map`）写/删竞速假红——临时名加原子序号；④heredoc 传含 `\r\n`、`\n` 转义的 python 一律被吃——脚本走 Write 落文件；⑤`Edit` 工具写过的文件若被脚本改过须重新 Read，否则拒绝写入。
- **验证**：`./war3rs.ps1 test`：**EXIT=0，317 块，3187 passed／0 failed／0 ignored**，零 LNK1104、零 SKIP_ENV（隔离树：基点 HEAD `839fe885`＋仅本窗文件叠加，testdata 为 Junction；日志 `11:09:06–11:15:43`，sha256 `94f925ff97cbfad0…`）；`./war3rs.ps1 build`：**EXIT=0**（Finished `release` profile [optimized + debuginfo] target(s) in 47.40s；sha256 `36cc279afc464ec1…`）。前一同树一读（F2 创建站补丁前）＝317 块 3186／0／0、build EXIT=0。
- **下一窗入口**：取证班——投影 pass 设备状态（I2，呈现阻塞首项：`FUN_6f737500` 首次调用前后的 GL 混合／纹理环境／深度读数，他机配方 J6）／脏后重传路径（I7）／待桥 43 体（I1）；写码窗——无（掩码贴图呈现须待 I2 闭合；块原点与特殊格谓词写方闭合后可把 `node_uv`／`block_slot_uv` 接到真值）。

### w44 第⑨轮（2026-12-01）＝取证班：设备态机位／差量门／脏重传／0xa0 注册方／块原点+特殊格谓词（E-0300 增补十；零桥零码零 job）

- **目标**：任务书 Q1–Q5——闭增补九 I 节「呈现阻塞首项」I2（投影 pass／回退绘制设备状态）＋连带 I7（脏后重传）、I5（0xa0 槽注册方）、Q4（块原点写方＋特殊格谓词写方，w44⑧ 两声明输入）。开工基点 HEAD=`697b5fcd`==`origin/main`；共享桥冷——零 REA job、未预热、未另开冷桥；零 `crates/` 触碰、零 War3.exe、零 attach。
- **方法**：六条式子全部 uc_emu32 真实字节对拍（`evidence/parsers/e0300-w10-stateformula.py`，双跑同哈希 md5 `718b0f997aef09cd8ecd1a122fbd225c`，PASS=9/FAIL=0）：极性、alpha 参考、脏并集、类号索引、差量门、块原点。对拍拦下本窗两处手误（脏并集「未置」伪特判、fmt 读 pre-push ESP）——改模型不改字节。
- **事实**（详 e0300.md 增补十 A–F）：①设备态机位 base∧¬record∧mask；差量门只对生效值相对 shadow 变化的位置发 GL（真·pass 前后 diff）；六位＝Lighting/Fog/DepthFunc/DepthMask/CullFace/DrawBuffer。②投影＝{Lighting on,Fog on,LEQUAL,DepthMask ON,CULL on,BACK,MODULATE,blend SRC_ALPHA/ONE_MINUS_SRC_ALPHA+GEQUAL(4/255)}；回退 class4＝同但 DepthMask OFF（state=0x8），class2/3/5 另 ALWAYS+Lighting off；glBlendEquation 未导入→恒 ADD。**I2 证据级解除**（全 GL 站点 site+条件+枚举名静态闭合；像素实值归他机 J6）。③FUN_6f0e3710＝材质槽索引器（slot1 A&D 复位白），非「辅助纹理级」。④I7：回调 0x6f743e80 在 slot0 上传内部懒触发；脏 0x94 贴图↔回退门 0xa0 槽表正交。⑤I5：注册方＝克隆追加 FUN_6f721e40（唯一调用 FUN_6f721fd0，链 self ctor 0x6f6bd394）。⑥Q4：块原点写方＝构造器 FUN_6f73d9f0（基格 `(rl+1)*(row*4)+col*4`，解码 X9/Y10−98304）；特殊格谓词 FUN_6f72d060（cell bit3 直判＋`FUN_6f72e020→6f732f20`／`6f72cf30` 或），被 FUN_6f718400 逐格 gate（仅非特殊格累 6 索引）。
- **销案**：I2／I7／I5 闭；Q4 块原点与特殊格谓词写方闭（node_uv/block_slot_uv 可接真值）。沿留＝块+0x40/+0x44 z 写方（构造器/5030/构建体均不写，node_uv 不消费）、I5 首模板槽创建+entity+0x2d0 赋值、运行期 J6、w44⑧ 勘正候选 1/2 只引用不重裁。
- **验收向量**：探针 `evidence/parsers/e0300-w10-stateformula.py`（极性 114688＋alpha 8＋脏并集 7＋类号 12＋差量门 4005＋块原点 4 点全符，双跑同哈希 `718b0f99…`）；摘要 `evidence/summaries/e0300-w10-statetable-probe.txt`。
- **验证**：零行为代码，未跑全量；`cargo test --workspace --test evidence_index_format` **5 passed／0 failed**。
- **下一窗入口**：写码班——按增补十 B 状态表落 ShadowProjection／回退绘制的 GL 站（呈现解锁）；取证班——块+0x40/+0x44 z 写方（未决①）／待桥 43 体（I1）／运行期 J6（他机配方：framebuffer 像素、sampled shadow texel、三谓词体内实值、0xa0 注册时序实值）。

### w44 第⑩轮（2026-12-01）＝消费刀：增补十 A–F 落码（GL 站／0xa0 回退站／脏懒重传／块原点真值；呈现阻塞证据级解除后写码侧）

- **目标**：任务书「按增补十 B 状态表落 ShadowProjection 与回退 GL 站（呈现阻塞已证据级解除），块+0x40/+0x44 z 写方作为独立取证未决项另窗补」。开工基点 HEAD=`05208cbf`；零 REA job、零 War3.exe、零 attach。
- **查库复核**：增补十 A–F 全文＋摘要 `evidence/summaries/e0300-w10-statetable-probe.txt`＋可执行式 `evidence/parsers/e0300-w10-stateformula.py`；`Game.dll` 表区原样 dump（混合表 14 dword／alpha 8／类号 12＋fmt 6）与本窗常量逐值对合。
- **落码**：新 `terrain_cliff_glstate.rs`（六位差量门＋施加器＋纹理/混合/材质＋`projection_station`/`fallback_station`/`fallback_class`）；新 `terrain_cliff_fallback.rs`（0xa0 注册表生命周期＋`fallback_calls`/`fallback_pass_calls`）；`terrain_cliff_device.rs` W9 字段勘正 `state`/`blend`＋`VertexStream::fallback`；`terrain_cliff_shadow.rs` 增 `decode_block_origin`/`block_origin_from_records`/`special_cell`；`terrain_fog_mask.rs` 增 `MaskUpload`/`MaskSet::upload`（懒重传＋`ctx+0x6c` 计数）；`terrain_cliff_draw.rs` 两处绑定点改名；`render/mod.rs` 两条声明；`game_client` 审计扩列 `gl=` 与块原点真值接线。
- **验收**：新生成器 `e0300-w11-vectors.py`（Game.dll sha256 `e04d1716…d0c3a`，PASS=9）产出 `tests/render_terrain_cliff_stategl/vectors.rs`；新套件 `render_terrain_cliff_stategl` 4/4（投影首施放 15/at-rest 9、类 4→2 差量调用序、回退流字段）；模块单测 7/3/3/5；`SCENE-CLIFFBAND` 整行重钉（含 `gl=proj(rec0,unit1,blend2,alpha4,eff3f)+fb(class4,rec8,fmt2,eff37)`）。
- **消费中纠错**：①生成器类号表按 (类,bit9) 主序输出→引擎索引序是 `classId+6*bit9`（bit9 主序），首跑 3 测红后修生成器；②回退门测试对象缺 `f&0x40` 析取被门序测试拦下；③`CLASS_STATE` 比对 `[u8;8]` vs `[u32;8]` 类型不符即改。
- **验证**：`./war3rs.ps1 test` 与 `./war3rs.ps1 build` 结果见任务记录 `.zcode/plans/worldrender-shadowstate-consume-20261201.md`。
- **下一窗入口**：取证班——块+0x40/+0x44 z 写方（增补十未决①）／待桥 43 体（I1）／运行期 J6（他机：framebuffer 像素、sampled texel、三谓词体内实值、0xa0 注册时序）；写码窗——无阻塞项（呈现链已到 GL 调用站，帧像素须 J6 后接）。

### w44 第⑪轮（2026-12-01）＝取证班：块 z 界／特殊格三谓词／设备态 shadow 上电初值与首模板槽／增补五老洞／BLEND 表界（E-0300 增补十一；零桥零码零 job）

- **目标**：W12 纯取证窗——收口增补十／W11 遗留全部静态可闭项（Q1 块 `+0x40/+0x44` z 写方；Q2 特殊格三谓词体逐式与四路对拍；Q3 设备态 shadow 上电初值与 `entity+0x2d0`/首模板槽链；Q4 零桥攻坚增补五老洞 `BindBlockB08` 与 `LayerRingBand`/`LayerTableLoad`；Q5 `BLEND_DST[6]/[7]` 表界）。开工基点 `HEAD=dfc5bccd`；零 `crates/` 行为码、零 REA job、零 War3.exe 启动/attach。
- **方法**：零桥 capstone 全扫描＋`uc_emu32.py` 真实字节执行台（主探针 `evidence/parsers/e0300-w12-zbounds-predicates.py`、参考模型 `e0300-w12-models.py`、Q3–Q5 与全址钉核模块 `e0300-w12-emu-parts.py`，摘要 `evidence/summaries/e0300-w12-zbounds-predicates.txt`，双跑同哈希 sha256 `56df3e65…6e5d`，**PASS=42 / FAIL=0**，163 处正文地址全钉）。真字节对拍当场拦下 `terrain_normal.rs::corner_is_high`（`FUN_6f72d1d0` 1-角/格漏查邻格其余三角）与增补六 `FUN_6f6c8d20` 字节序反写两处旧读法。
- **事实**（详 `docs/evidence/e0300.md` 增补十一 A–G）：
  - **Q1**：唯一写方=`FUN_6f71f370(block)`（调用方=`FUN_6f717820`、`FUN_6f741770`；0x94 块 ctor `FUN_6f70db60` 不写）；初值 `+inf/-inf`，闭区间遍历 5×5 角累加 `FUN_6f727a80(rec,7)` 与 `FUN_6f72e430(rec,0,0.0f)` 水面高，算包围球半径 `[+0x48]` 并更新 `[host+0xd4/+0xd8]`；消费者=`FUN_6f726430`(AABB)／`FUN_6f726500`(球)；6 组真字节向量逐位对拍 0 不符。
  - **Q2**：`FUN_6f72d060` 及其三支（`6f72e020`、`6f732f20`［`0x6fa58408` 表 `+0` 或 `+4` 16 串匹配］、`6f72cf30`［与 `terrain_geoset::cell_is_water` 同式，语义实为悬崖层差格非水格］）及全部子链（`6f726e80/6f72d1d0/6f727010/6f727b70/6f726e20/6f733040`）静态全闭；6 定点支＋625 随机格对拍 0 不符；发现 `terrain_normal::corner_is_high`（`FUN_6f72d1d0`）1-角/格旧实现在真字节反例 `(1,1)` 与 134/625 随机格上分歧。
  - **Q3**：真字节跑 `FUN_6f0e8630`→`6f0e3ee0`→`6f0e4520×2`→`6f0e44a0×2` 实测上电态 **`base=0x7f, record=[0]*6, shadow_base=0x7f, shadow_record=[0]*6, dirty_520=0, dm_574=1`**（与 W11 `DeviceState::fresh()` 的 `shadow_base=0` 不符；`FUN_6f0ea500` 重放 `(0x7f,0)` 进 GL 并置 `520=1`；`bit5` 差量门传 `0,0`）。`CUnit+0x2d0`=UberSplat 句柄（`FUN_6f65a0f0` 赋值），首槽经 `6f713ca0→6f7290b0(push 4)→FUN_6f713250` 建并写 `rec[+0x2c]`，克隆由 `CGhostImage::vt[24]` `FUN_6f6bd110` 调 `6f721fd0→6f721e40`；0xa0 六类总表闭（`class 0`=影、`class 4`=UberSplat）。
  - **Q4**：`BindBlockB08` 完全闭合（thunk `0x6f017a50` 在 `.CRT$XCU@0x6f95082c`，真目标=`FUN_6f0e44a0` 42B 清 24B，**勘误增补五/六一字笔误 `0x6f0c44a0`**，与 `DAT_6fb6a4f4` 零关联）；`LayerTableLoad` 完全闭合（`FUN_6f76e960→6f72f180→6f743bf0→6f72ee70→FUN_6f72b160→6f73bc40(ctx+0x308)→6f735030(写 ctx+0x310)→FUN_6f743420` 读 `TerrainArt\Water.slk` 49 列，其中 `+0x154=FUN_6f6c6130(alphaMode)`、`+0x158=(lighting!=0)?8:9`；`ctx+0x964/968/96c` 写方与 `FUN_6f714040→0x6f743b20→6f737960` 派发链闭）。
  - **Q5**：`BLEND_SRC`/`BLEND_DST`/`ALPHAREF` 均 6 项（`mode 0..=5`，与 D3D 双表一致）；`0x6fb66c60`=`FOG_MODE {GL_LINEAR 0x2601, GL_EXP 0x800, GL_EXP2 0x801}`、`0x6fb66630=0x20` 独立全局色深，mode 6/7 为越界读相邻数据。
- **销案／改述（供下个写码窗同步 `terrain_geoset.rs`）**：11→9——**销案 2**（`BindBlockB08`、`LayerTableLoad`），**改述 2**（`ShadowProjection` 文案停在增补九须同步；`LayerRingBand` 装载与态链闭、余水体网格几何按需转录）。勘正候选 5 条（W12-1..5）；w44⑧ 候选 1/2 只引用不重裁。
- **验证**：零行为码不跑全量；新探针 `--check` PASS=42/FAIL=0 双跑同哈希 `56df3e65…6e5d`；`cargo test --workspace --test evidence_index_format` **5 passed / 0 failed / 0 ignored**（实测见任务记录 `.zcode/plans/worldrender-zbounds-predicates-ev-20261201.md`）。
- **下一窗入口**：写码窗——消费增补十一 F 节（块 z 界/AABB/球、特殊格谓词全四路＋`corner_is_high` 4-角/格修复、`DeviceState::fresh()` 上电初值与 `bit5` 修正、`BLEND`/`ALPHAREF` 6 档收紧、水层表装载映射、`GEOSET_UNSUPPORTED` 11→9 与 `ShadowProjection` 文案同步）；取证／运行期——J6 他机像素与水体几何体按需转录、待桥 43 体。

### w44 第⑫轮（2026-12-01）＝消费刀：增补十一 F 节 1–5 落码（W13 窗；纯消费零 REA job）

- **目标**：消费 `docs/evidence/e0300.md` 增补十一「F 落码契约」1–5 与「G 勘正候选」W12-1..5——落块 z 界／AABB／包围球、特殊格四路真算＋`corner_is_high` 4-角/格修复、`DeviceState::fresh()` 上电初值与 `bit5` 差量门修正、`0xa0` 首建与六类归属、`Water.slk`→`WaterLevelInfo` 装载映射、`BLEND`/`ALPHAREF` 6 档表收紧，并同步 `GEOSET_UNSUPPORTED` 11→9 与 `ShadowProjection`/`LayerRingBand` 文案。开工基点 `HEAD=38e59e60`（B8-W 并行收口 `a40cd9fd`；全程不触碰 `world_runtime/` 等他窗面，定向与全量验证均在隔离树 `.local/w13-iso/` 执行）；零 REA job、零 War3.exe 启动／attach。
- **落码**：
  - 新 `render/terrain_block_bounds.rs`（Q1：`block_z_bounds` `FUN_6f71f370` 闭区间 5×5 角＋水面门 `FUN_6f72e430`＋包围球半径 `[+0x48]`＋全局 z 界 `[+0xd4/+0xd8]`、`block_aabb` `6f726430`、`block_sphere` `6f726500`）；
  - 新 `render/terrain_water_table.rs`（Q4b：`WaterSlkTable::parse` 读 `TerrainArt\Water.slk`、`WaterLevelInfo::from_row` `FUN_6f743420`、`water_alpha_to_blend` `6f6c6130`、`water_lighting_to_state`、`pack_fourcc_le`/`water_id_for_tileset` `6f6c8d20`/`6f743ec0` little-endian［W12-5］、`ShoreWaveFlags` `ctx+0x964/968/96c`、`has_water_corners` `6f72b160`）；
  - 改 `render/terrain_normal.rs`（`corner_is_high` `FUN_6f72d1d0` 按 W12-2 改为每邻格查全 4 角）；
  - 改 `render/terrain_cliff_shadow.rs`（`special_cell` `FUN_6f72d060` 消除三布尔占位直连角网格，复用 `6f72e020`/`6f72cf30`［按 W12-3 正名 4 角悬崖层差非水域］并增 `6f732f20`/`6f733040` `0x6fa58408` `+0/+4` 双 16 串表）；
  - 改 `render/terrain_cliff_glstate.rs`（`DeviceState::fresh()` 按 W12-4 修正为 `(0x7f,0,0x7f,0,depth_mask=true)`＋`initial_replay_calls()` `6f0ea500`＋`bit5` 差量门传 `0,0`＋`bit3` 去重；`BLEND_TABLE`/`BLEND_SRC_TABLE`/`BLEND_DST_TABLE`/`ALPHAREF_TABLE` 按 Q5 收紧为 6 项 `mode 0..=5`，与 `device/submitband.rs` E-0234 一致）；
  - 改 `render/terrain_cliff_fallback.rs`（增首建 `create_slot` `FUN_6f713250` `flags=0x3`、`clone_slot` `6f721e40` `flags|=9`⇒`0xb` 与 0xa0 六类归属常量及 W12-4 注记：`class 0`=影、`class 4`=UberSplat）；
  - 改 `render/terrain_geoset.rs`（注册表 11→9：销 `BindBlockB08`/`LayerTableLoad`，改述 `ShadowProjection`/`LayerRingBand`，`cell_is_water` 补注 W12-3）；`render/mod.rs` 增两条声明（CRLF 保持）。
- **验收与 W12-2 旧锚重钉**：新套件 `render_terrain_w13_e0300` **7/7**（先红后绿，预期值机械生成自 `e0300-w12-models.py` 并交叉核对 W12 摘要 `56df3e65…`：Q1 6 向量逐位、Q2 6 定点＋`(1,1)` 反例＋625 随机格、`fresh()` 五步 GL 差量＋`bit5`、`0xa0` 首建→克隆两态、`Water.slk` 映射向量与真档解析、6 档表界、9 项注册表）；`terrain_normal_e0298`（三图法线哈希 `0x14a5_b31f_d893_45ef`）、`render_terrain_geoset_source`（`z_diff=93`／`W41_FRAME_HASHES`）、`render_terrain_cliff_types` 均**保持不变**；受 W12-2 4-角/格勘正波及的 4 套测试（`band2`、`model_load`、`cliff_band`、`cliff_shadow`）全部经独立 Python 4-角/格补丁副本机械复算对拍重钉并明注依据 W12-2（BootyBay H/L/R 全对称=93、cliff 请求 12→20、56,801 行变换几何 sha256 `df2a217e…` Rust＝Python 逐位吻合）；`render_terrain_cliff_stategl` 同步 W12-4 与 Q5。
- **验证**：聚焦 13 套件 88/88＋库内 `render::terrain_` 80/80＋`cargo check --workspace --all-targets` EXIT=0；**正式全量门（隔离树 `.local/w13-iso/`，基 `a40cd9fd`＋本窗 16 档＋`EVIDENCE.md` 增量 blob）**：`./war3rs.ps1 test` **EXIT=0，322 块，3242 passed／0 failed／0 ignored／0 SKIP_ENV／0 LNK1104**（`evidence_index_format` 5/5；日志 `.local/w13/full_test.log`，sha256 `73aaf924…`）；`./war3rs.ps1 build` **EXIT=0**（release 1m 06s；日志 `.local/w13/full_build.log`，sha256 `57b9b17f…`）。任务记录 `.zcode/plans/worldrender-w13-zbounds-consume-20261201.md`。
- **下一窗入口**：世界渲染线静态可闭面已全面落码收口（`GEOSET_UNSUPPORTED` 剩 9 项：运行期／不追 3 项＋conv/清单/内联 3 项＋变体旗出参命名 1 项＋`ShadowProjection` J6 像素 1 项＋`LayerRingBand` 水体几何 1 项）；后续＝**J6 他机运行期像素对拍**、**水体每块网格几何体（`FUN_6f718a70` 等）按需取证转录**或**桥热后补待桥 43 体**。

### w44 第⑬轮（2026-12-01）＝取证班：水体几何生成／绘制提交全链／岸波开关与帧动画推进（E-0300 增补十二；W14 窗；零桥零码零 job）

- **目标**：W14 纯取证窗——承接 W12/W13（w44⑪⑫），用零桥 capstone＋`uc_emu32.py` 真字节执行台静态闭合 `LayerRingBand` 剩余核心未决面（Q1 水体绘制提交主链；Q2 每块水体网格几何与深度色 LUT 生成；Q3 岸波开关 `ctx+0x964/968/96c` 与帧动画步进、`FUN_6f73a830` 归属划界；Q4 注册表瘦身评估）。开工基点 `HEAD=998d0f81`；零 `crates/` 行为码、零 REA job、零 War3.exe 启动/attach；不碰 `e0235.md`。
- **方法**：零桥反汇编＋`uc_emu32.py` 真字节对拍（主探针 `evidence/parsers/e0300-w14-watergeom-probe.py`，摘要 `evidence/summaries/e0300-w14-watergeom-probe.txt`，双跑同哈希 sha256 `858038e7012aa89ea36b60c64a2cbe54bd26132899fc7f793819b2ed0503902f`，**PASS=12 / FAIL=0**）。
- **事实**（详 `docs/evidence/e0300.md` 增补十二 A–D）：
  - **Q1**：脏重建门 `FUN_6f721a50`（`0x8000` 首建 `6f717820→6f718a70`、`bit1` 脏水体 `6f718a70`、`bit6` 脏岸波 `6f718780`）；可见提交 `FUN_6f714040`（`ctx+0x970&0x10`→逆序水层遍历可见块投入 `0x6f743b20` 优先级 `-100`→末尾 `6f713c20` 提岸波）；单块单层绘制 `FUN_6f737960`（`6f727fa0` 取 0x50B 槽→`6f72f790` 逐帧位置 Z 偏移 `+0x164`/UV 滚动 `+0x15c/+0x160`/选帧纹理 `+0x144[+0x178]`→`6f72f6e0` 经 `6f63e110` 乘 `ctx+0x324` 与迷雾色［alpha 强置 `0xff`］→`6f73a830`→`6f0e38e0(0)/38d0(3)`→`6f0e35b0` 常量法线 `(0,0,1)` stride 0→`6f704950(tex,+0x158,+0x154)`→`6f705090(mode=3,idx,bucket=1)`→`6f0e3670`）。
  - **Q2**：`FUN_6f71a0f0`（4 角任一 `6f72e430` 有水）；`FUN_6f718a70` 生成 `4N` 顶点位置 `(x,y,water_z)`、UV `((col%cells)+dx)/cells`、深度 `water_z - full_z(7)` 查 `FUN_6f742f80` 256 项 LUT、索引 `[4q,4q+1,4q+2,4q+2,4q+1,4q+3]`；`FUN_6f72b270`+`6f71ef30` 从 `UI\MiscData.txt` `[Water]` 读 `MinDepth/MaxDepth/DeepLevel` 算分界 `mid` 两段线性插值填 `ctx+0x328`（`SMin→SMax`/`DMin→DMax`）；合成 4×4 块实跑 8 格 32 顶点 48 索引真字节对拍 0 不符（`geom_sha256=c483824d…`、`lut_sha256=cca9750b…`）。
  - **Q3**：`ctx+0x964/968/96c` 消费点=`FUN_6f721d60`（`964&&(968||96c)`，8 组合 0 不符）与 `FUN_6f718780`（`968` 控 `6f72cf30!=0` 悬崖岸波、`96c` 控 `==0` 缓坡岸波，4-bit 掩码 `[2,1,8,4]@0x6fa583e4` 查 16 项表 `0x6fa59450`）；帧动画 `FUN_6f715270`（Z 振荡、U/V 往复/环绕、纹理帧索引 `numTex/texRate/texOffset` 两组 5 步 0 不符）→`6f715110` 推岸波；**`FUN_6f73a830` 划界**＝地形/水体块级光源中心提交（`6f726500→6f0cc650(8,center)`），**非 RIBB 丝带域**。
  - **Q4**：`LayerRingBand` 水体几何/LUT/动画/提交全链已可落码销案（岸波精灵呈现可单列）；`ConvPath`/`InlineEntryBand`/`TileVariantFlagSource` 维持沿留。
- **验证**：零行为码不跑全量；新探针 `--check` PASS=12/FAIL=0 双跑同哈希 `858038e7…`；`cargo test --workspace --test evidence_index_format` 5/5 绿（见任务记录 `.zcode/plans/worldrender-w14-watergeom-ev-20261201.md`）。
- **下一窗入口**：写码窗——消费 E-0300 增补十二（水体每块网格几何/256 项深度色 LUT/帧动画步进/逐帧更新与绘制提交全链，销案 `LayerRingBand`，注册表 9→8）；运行期＝J6 他机像素；桥热后补待桥 43 体。

### w44 第⑭轮（2026-12-01）＝消费刀：增补十二 A–D 节落码（水体几何／LUT／动画／岸波门／绘制提交＋销案 `LayerRingBand`；W15 窗；纯消费零 REA job）

- **目标**：消费 `docs/evidence/e0300.md` 增补十二 A–D 节（W14 w44⑬ 交出的完整水体契约）——落水体每块网格几何生成（`FUN_6f71a0f0/6f718a70`）、`UI\MiscData.txt` `[Water]` 256 项两段线性深度色 LUT 与查表（`6f72b270/6f71ef30/6f742f80`）、帧动画步进（`6f715270`）、岸波开关与 16 项 4-bit 掩码表（`6f721d60/6f718780`、`0x6fa59450`）、脏门与单块单层绘制提交全链（`6f721a50`/`6f714040`→`6f743b20`→`6f737960`/`6f72f790`/`6f72f6e0`/`6f63e110`/`6f73a830`），并销案 `terrain_geoset.rs` `GEOSET_UNSUPPORTED::LayerRingBand`（9→8，岸波 MDX 精灵呈现留注边界）。开工基点 `HEAD=92644a79`（H2-W/菜单窗并行在途，零触碰他窗文件；全部编译与验证在隔离树 `.local/w15-iso/` 执行）；零 REA job、零 War3.exe 启动／attach。
- **落码**：
  - 新 `render/terrain_water_geom.rs`（291 行：门面＋地址/常量锚＋水格谓词 `FUN_6f71a0f0`＋每块网格构建 `FUN_6f718a70`）、子模块 `terrain_water_geom/lut_anim.rs`（450 行：`UI\MiscData.txt` `[Water]` 解析＋256 项两段 LUT `6f72b270/6f71ef30/6f742f80`＋帧动画步进 `6f715270`＋岸波门 `6f721d60` 与 `0x6fa59450` 16 项表＋块岸波规划 `6f718780`）与 `terrain_water_geom/submit.rs`（236 行：脏重建门 `6f721a50`＋可见提交队列 `6f714040` 优先级 `-100`＋逐帧更新 `6f72f790`＋两步 `6f63e110` 调制 `6f72f6e0`＋单块绘制提交全链 `6f737960`/`6f73a830` 设备调用流）；
  - 改 `render/terrain_water_table.rs`（增 `ShoreWaveFlags::any_active` 并更新模块边界注记）；
  - 改 `render/terrain_geoset.rs`（销案 `LayerRingBand` 9→8，注记留明岸波 MDX 精灵归精灵呈现面）；`render/mod.rs` 增 `pub mod terrain_water_geom;`（纯 CRLF 保持）；
  - 新验收套件 `tests/render_terrain_water_e0300.rs`＋机械生成向量 `tests/render_terrain_water_e0300/vectors.rs`（外部 `.local/w15/gen_vectors.py` 运行 Game.dll 真字节生成，零手抄；先红后绿）；同步 4 处旧注册表断言套件（`render_terrain_{w13_e0300,cliff_shadow,cliff_band,geoset_source}`，逐处明注依据 W14/W15）。
- **验证**：
  - 定向 9 套件全绿（`render_terrain_water_e0300` 7/7：`lut_sha256=cca9750b072c19fd`、`geom_sha256=c483824d8a4e5e04`、9 点查表、岸波 8 组合＋16 项表、动画 2 组×5 步逐位、`6f72f790`/`6f72f6e0`/`6f63e110`/`6f73a830 (8,1280,2304,100)` 与调用流、8 项注册表；`render_terrain_w13_e0300` 7/7、`cliff_stategl` 4/4、`cliff_shadow` 16/16、`cliff_band` 8/8、`geoset_e0300` 6/6、`geoset_source` 5/5、`gpu_e0212` 4/4、`evidence_index_format` 5/5）＋库内 `render::terrain_` 81/81＋`cargo check --workspace --all-targets` EXIT=0；
  - 隔离树全量门（基线 `92644a79`＋本窗全部文件＋`EVIDENCE.md` 增量）：`./war3rs.ps1 build` **EXIT=0**（release 28.66s）；`./war3rs.ps1 test` 在 `menu_panel_alpha_fix_e0307::warp_top_right_panel_parts_render_nonzero_at_stand` 命中上游既有回归（`part#13` 4331 vs 4446，系前序 `45c1a4df` TEXS wrap 修改波及，不触碰菜单域）；补跑 `cargo test --workspace --no-fail-fast` 走完全部 **325 块：3256 passed / 1 failed（仅该既有菜单项）/ 0 ignored / 0 SKIP_ENV / 0 LNK1104**（`6ce6e3d4` 基线另见既有 `melee_e0278::CachePlayerHeroData` 回归、`war3rs.ps1 build` EXIT=0 1m 08s）。任务记录 `.zcode/plans/worldrender-w15-watergeom-consume-20261201.md`。
- **下一窗入口**：世界渲染线 `GEOSET_UNSUPPORTED` 已收窄至 **8 项**（运行期/不追 3 项＋conv/清单/内联 3 项＋变体旗出参命名 1 项＋`ShadowProjection` J6 像素 1 项）；后续＝**J6 他机运行期像素对拍**、**岸波 MDX 精灵呈现面**（`6f12a3c0/6f12ef70/6f12f270/6f139190`）或**桥热后补待桥 43 体**。

### w44 第⑮轮（2026-12-02）＝纯取证：岸波 MDX 精灵呈现链＋`CGxuLight` 挂入站＋`RIBB` 真身（W16 窗；零 crates/、零 REA job、零 War3.exe）

- **目标**：接 W15 收尾入口「岸波 MDX 精灵呈现面」与 `docs/TRACKS.md` TR-ASSET 的 A2 残面，用零桥 Capstone＋`uc_emu32.py` 真字节对拍静态闭合三块相邻面：①岸波精灵呈现链（`6f718780/6f715110/6f713c20` 下游 `6f12a3c0/6f12ef70/6f12f270/6f139190`）；②`CGxuLight` 挂入站（`6f0cb500` 全尸＋`6f0cc650` 选灯）；③`RIBB` 发射/求值/绘制真身与 `6f73a830` 归属勘正。
- **结论（详档：`docs/evidence/e0300.md` 增补十三；`docs/evidence/e0235.md` 事实㊶–㊸）**：
  - Q1：岸波规划体按「槽→记录→0x14 条目」建链，条目＝`{sprite, x, y, z, h}`；模型名为日志用途、实例取默认模型 `0x6fb66e34`，序列回调 `6f12fa50` 装 `6f743c40`（重播 `"stand"`）；逐帧 `steps=trunc(dt*1000)`、网格采样 `6f7231a0`（1/128 定点、半值取偶、18 位值或 −1）、高度 `0.25*((v>>9)&0x3FFF)-2048+水位+0.1`、变换 `6f12f270`；提交体按条目调 `6f139190`，后者＝五类 pass（0 主/1 `0x68`/2 `0x4`/3 `0x164` RIBB/4 `0x24` 事件）＋子节点递归，全部经 `6f137af0` 按距离入渲染队列。
  - Q2：`6f0cb500`＝容器基构造（头 `{cap,grow}`、对象 `+0x14/+0x18/+0x1c`），`6f0cb5a0` 设派生表 `0x6f95d4ac` 并种 1 零槽；`6f0cc190`＝「追加 n 份同值」；`6f0cc650(8, center)`＝按格键（8191 取模）选灯、`r²A+rB+1` 衰减、堆取前 N、上传 **8 槽**不足补零；`6f73a830` 只做块级灯中心提交。
  - Q3：RIBB 对象 0x164、无虚表；配置 `19b0e0`（段时间步/du/dv/颜色/宽度缺省 10.0）、逐帧 `19c520`（寿命复位、`emit=len*dt+acc`、ceil 段数）、发射 `19ae90`（prev→cur 方向＋两宽标量写四角 `+0xbc/+0xc8/+0xd4`）、绘制 `19bc20`（0x14 顶点步长、strip、颜色 `+0x128`＋alpha `+0x12b`、索引 `+0x48`、段环 `+0x100` 步长 0x18、批 `6f0e35b0/3550/3710/34b0/3640/3670`），场景入口 `0x6f1396d0`。`0x6f73a830` 与 RIBB 无关，TR-ASSET 原挂点正式勘正。
- **产出**：探针 `evidence/parsers/e0300_w16_shore_ribb_probe.py`；摘要 `evidence/summaries/e0300-w16-shore-ribb-static.txt`（双跑同哈希 `785c1c1728066e337be48a1a2fe1dcb48464cce9e370df4c950c74311afb1d7b`，`PASS=123/FAIL=0`）；`EVIDENCE.md` 两行索引、`TRACKS.md` TR-RENDER/TR-ASSET 同步。
- **待桥复核（非阻塞）**：`6f77a360` 模型动画步进内部；`6f12e120` 两标量语义；`6f0e34b0/35b0` 设备包装实参；`6f83b730` 字段→0x164 映射。
- **下一窗入口**：①写码窗消费增补十三（岸波条目结构化＋渲染树五 pass 队列）；②TR-ASSET 转 `RIBB` 落码（发射/绘制体已足够抽象）；③`6f77a360`/设备包装待桥补证；桥冷（队列 24 不动）。

### w44 第⑯轮（2026-12-02）＝消费刀：W16 岸波 MDX 精灵呈现链＋`CGxuLight` 8 槽选灯容器＋`RIBB` 丝带发射/绘制核（W17-W 窗；纯消费零 REA job）

- **目标**：消费 W16（`E-0300` 增补十三 A–G ＋ `E-0235` 事实㊶–㊸，权威摘要 `e0300-w16-shore-ribb-static.txt` sha256 `785c1c17…`，`PASS=123 / FAIL=0`）。开工基点 `HEAD=38037ae0`（提交前同步至最新 `main`）；独占 `crates/war3/src/render/` 与 `tests/render_shore_light_ribb_w17.rs`；零 REA job、零 War3.exe 启动/attach。
- **落码**：
  - **Q1**（新增 `render/terrain_water_geom/shore_sprite.rs` 并接入 `terrain_water_geom.rs`）：`0x14` 岸波精灵条目与扩容清零容器（`6f718780`→`6f731b10`，默认模型 `0x6fb66e34`＋`"stand"` 重播回调 `6f743c40`）、逐帧毫秒步进与动画树早退门（`6f715110`/`6f12ef70`）、`FUN_6f7231a0` 1/128 定点半值取偶网格采样（对拍 W16 12 例真字节含 `1.9992→2`/`1.5→1`/越界 `-1`）、高度解码 `0.25*((v>>9)&0x3FFF)-2048+water_h+extra_h+0.1`、变换写入口 `6f12f270`（两未知标量原样透传不猜）、五类渲染树队列 `6f713c20`→`6f139190`→`6f137af0`（`0 主 / 1 0x68 / 2 0x4 / 3 0x164 RIBB / 4 0x24 事件`＋子节点递归按距离平方排序）。
  - **Q2**（升级 `render/scene_lights.rs`，保留既有 API 全兼容）：`CgxuLightArray`（`6f0cb500` 基构造、`6f0cb5a0` 派生种 1 零槽、`6f0cc190` `n==0` 短路与重复填 n 份对拍 W16 4 项）、`LightCellSelector`（`6f0cc650` 格键 `% 8191`、`r²A+rB+1` 衰减、堆取 `min(req, max_lights-1)` 并**强制补零至 8 槽**、脏标记＋最近格键短路与同帧格缓存）、`submit_block_center_lights`（`6f73a830` 块中心 8 灯提交，与 `RIBB` 解耦）。
  - **Q3**（新增 `render/ribbon.rs` 并接入 `render/mod.rs` 与渲染树第 3 类 pass）：`0x164` POD `RibbonEmitter` 配置 `19b0e0`（时间步 `1/n`、`du/dv` 与倒数、色 `+0x128`、缺省宽 `10.0`、脏位 `3`）、逐帧 `19c520`（寿命到期环复位、过期段弹出、`emit=len*dt+acc` 与 `ceil(emit-1)+1` 余量回写）、发射 `19ae90`（`prev→cur` 方向＋抽象 `RibbonBasis`×两宽标量产出四角）、绘制 `19bc20`（无段早退、步长 `0x14`、u16 索引环 `2n+2` strip、色 `+0x128`＋alpha `(+0x12b)<<24` 与设备调用边界序）及场景遍历 `0x6f1396d0`。
  - **注册表**：`terrain_geoset.rs` `GEOSET_UNSUPPORTED` 维持 8 项不变，同步注释说明岸波 MDX 精灵呈现面已落入 `shore_sprite`。
- **验证**：聚焦口径（全量未跑；主目录并发窗口在途改动导致 `lib` 暂不可编，故基于 `HEAD=83c58f6d` 构造干净隔离树仅叠入 W17 13 档验证并清理，详 `.zcode/plans/worldrender-w17-shore-light-ribb-consume-20261202.md`）——新套件 `render_shore_light_ribb_w17` 5/5＋同域 6 套（`scene_lights_e0235` 3/3、`render_terrain_water_e0300` 7/7、`render_terrain_w13_e0300` 7/7、`render_terrain_cliff_shadow` 16/16、`render_terrain_cliff_stategl` 4/4、`evidence_index_format` 5/5）合计 47/47 全绿＋lib 单测（`terrain_water_geom`/`scene_lights`/`ribbon`）10/10＋`cargo check --workspace --all-targets` EXIT=0＋单文件 `rustfmt --edition 2021 --check` EXIT=0。
- **下一窗入口**：J6 他机运行期像素对拍；或待桥复核项（`6f77a360`/`6f12e120`/`6f19ae90` 基向量/`6f83b730` RIBB 块字段映射＋增补九待桥 43 体）。

### w44 第⑰轮（2026-12-03）＝纯取证：`RIBB` 全链与 `CGxuLight+0x28` ＋ 岸波/设备四体 ＋ `GEOSET_UNSUPPORTED` 三静态空洞 ＋ 全局粒子密度偏好表（W18-EV 窗；零 `crates/`、零 REA job、零 `War3.exe`）

- **目标**：承接 W16/W17 沿留与 `E-0326` 未决①，以零桥 PE32 + Capstone + `evidence/parsers/uc_emu32.py` 真字节执行台一次性闭合四条相邻面，为 **W19-W** 纯消费写码窗交付完整契约（不新领 E-ID，仅增补 `e0235.md`、`e0300.md` 增补十四、`e0326.md` 增补一）。开工基点 `HEAD=fbb9a143`（`d0c5d9d1` 可见）。
- **四面结论（主探针 `evidence/parsers/e0300_w18_ribb_geoset_probe.py`，权威摘要 `evidence/summaries/e0300-w18-ribb-geoset-probe.txt`，双跑同 `sha256=4f780574d55ffd697edcd6ef5d77f24632ac74857c02d84b0f4c23a2d8e2f987`，`PASS=97 / FAIL=0`）**：
  - **Q1（`E-0235` 事实㊹–㊻）**：闭合 MDX `RIBB` 解析（`6f83b730`/`6f83a850`/`6f83b440`，`0x168` 静态 52 B 精确序＋6 轨，静态色 `(R,G,B)` vs `KRCO (B,G,R)`）→ 场景安装（`6f13edd0`/`6f13e9a0`）→ 逐帧求值（`6f77f9d0`/`6f77f810`）→ `CRibbonEmitter`（`0x164`）与 `CRibbonVertex`（`.?AUCRibbonVertex@@`）全链，并钉死 W16/W17 五项结构勘误：①`19b0e0` `arg0=(f32)emissionRate`、`arg1=lifespan>=0.25`、`+0x50=1/lifespan`、`+0x54=du`、`+0x58=dv`；②`+0xf8..+0x104` 是 `TSGrowableArray<CGxMat>`（材质层表，非段环），`19bc20` 按材质层循环调 `6f0e34b0` 绑材质；③`19ade0` 是格 UV 计算（非环复位）；④`RibbonBasis` 真身＝节点 3×4 列主世界矩阵 `[0x6fbee648]`（Col1=`+Y` 宽轴、Col2=`+Z` Hermite 切线、Col3=`Pos`，修正 `prev`/`cur` 槽位反标），经 `19ae90`（`dist = sqrt(dist_sq)`）+ `19b430` 三次 Hermite 插值；⑤`19c520` 正号重力 `delta_z = g*(2*age*dt+dt^2)` 与老化 UV；真字节额外捕到 `FUN_6f19c140` 原版 f32 精度怪癖（63 个 `>=131` 奇数 alpha 偏移，`alpha=255 → 0x00`）。同时闭 `CGxuLight+0x28`＝纯 `f32` 权重（`6f0cc0e0` 唯一调用方 `0x6f0cc87e`，`CPriorityQ` `type==0` 优先 + `f32 >=` `setae`），勘正 `scene_lights.rs:94` `computed: i32`。
  - **Q2（`E-0300` 增补十四 A–C）**：闭合 `FUN_6f77a360`→`6f77a1e0`→`6f77ba30`（循环 `6f77be00` 欧氏取模 / 非循环 `bit31` 钳位 / 回调返 0 早退跳过发射器 `dt_sec = raw_dt*0.001f` 广播）；闭合 `FUN_6f12f270`→`6f12e120`（`T(pos)·R(axis,angle)·S(scale)`，`|angle|<2^-22` 跳过旋转）→`6f12f0a0`（W17 两未知标量 `a4/a5` 真身＝`const C3Vector* cam_eye` 槽 7 与 `cam_target` 槽 8），并勘误 W16/W17 两处（`ShoreSpriteEntry+0x10 = angle_rad` 非高度；`0x6fb66e34 = CNullStatus` 非默认模型）；闭合 `FUN_6f0e34b0`（槽 38 `6f0e5840` 6-dword `CGxMat` 影子比对→`+0x520` 脏标）与 `FUN_6f0e35b0`（槽 26 `6f0f17a0` 13 参顶点流、5 组空指针步幅清零与缺省哨兵 `0x6fb66da4`/`0x6fb66db0`/`0x6fbc5fa8`），逐参对齐 RIBB/水体/地面三处调用边界。
  - **Q3（`E-0300` 增补十四 D）**：击穿 `GEOSET_UNSUPPORTED` 3 项静态空洞，**全部可于 W19-W 销案（8 → 5）**：①`ConvPath`（`6f705090`/`6f705120`：mode 3→6/3 线、mode 4→12/2 线、其余直通，`6f73de40` `bit6 & !bit15` 门，全 5 处调用方、`6f73cf60` 0 直接调用方）；②`InlineEntryBand`（瘟疫层 `TerrainModel+0x14` `tile_id=0xfe`、`TileSets` 纹理装载 `6f73f240→6f6cd4c0→6f73aff0`、`ctx+0x1d8=(W>H)`、`rec+0xc bit2`、`6f715510` 80 组真字节扩展映射、双路径 `ctx+0x970 & 0x400` 门）；③`TileVariantFlagSource`（`6f6fe930` 全 6 处调用方＋TGA/BLP 头闭环确认 `EDX=W, stack=H`、`tile+0xc=(W>H)`）。明确剩余 5 项运行期/像素/负写方边界。
  - **Q4（`E-0326` 增补一，闭未决①）**：钉死 `0x6f199e10`（`fld [0x6fb689ec]`，`.data` 初值 `1.0f`）唯一写链 `6f19a2c0 [0,1]` ← `6f76f700`（同步写天气 `[0x6fb6a73c]`＋脏标 `0x6fbedffc`）← `6f023310 pref_id=11 ("particles")`：**`0(Low)→0.25f`、`1(Med)→0.50f`、`2(High)→0.90f`（勘正旧注非 `1.0f`！）、`else→1.0f`**＋4 伴随开关（`+0x970 bit11/12/13`、`+0x964` 岸波）；全 `.text` 唯一 3 处读方＝`PREM`×1 + `PRE2`×2，**`RIBB` 零消费**。
- **下一窗入口**：**W19-W 纯消费写码窗**（消费 `E-0235` 事实㊹–㊻、`E-0300` 增补十四 A–E、`E-0326` 增补一：`ribbon.rs` 五处结构修复 + `scene_lights.rs` `f32` `CPriorityQ` 修复 + `shore_sprite.rs` 四体与两勘误落码 + `terrain_geoset.rs` 销案 3 项 `8→5` + `prefs/apply.rs` 粒子密度接入 `PRE2`/`PREM`/天气且不入 `RIBB`）；或 J6 他机运行期像素对拍。

### w44 第⑱轮（2026-12-03）＝消费刀：W18-EV `RIBB` 五勘误＋`CGxuLight` `f32` 堆＋岸波/设备四体＋`GEOSET` 销案 `8→5`＋粒子密度偏好（W19-W 窗；纯消费零 REA job）

- **目标**：消费 W18-EV（`64be3ff7`：`E-0235` 事实㊹–㊻、`E-0300` 增补十四 A–E、`E-0326` 增补一，权威摘要 `evidence/summaries/e0300-w18-ribb-geoset-probe.txt` LF sha256 `4f780574d55ffd697edcd6ef5d77f24632ac74857c02d84b0f4c23a2d8e2f987`，`PASS=97 / FAIL=0`）。开工基点 `HEAD=ed025d1b`；独占世界渲染/资产与粒子偏好文件面，零 REA job、零 War3.exe 启动/attach。
- **落码**：
  - **Q1（`render/ribbon.rs`＋`render/scene_lights.rs`）**：①`ribbon.rs` 按事实㊹–㊺修复五项结构勘误——`RibbonConfig::from_mdx_ribbon`（`0x168` 静态尾 `(R,G,B)` 打包 `0xAARRGGBB`＋`RibbonMaterialLayer`）、`configure`（`19b0e0` `emission_rate`/`lifespan>=0.25`/`cap`/`1/lifespan`/`du`/`dv`）、`build_draw_batch`（`19bc20` 按 `TSGrowableArray<CGxMat>` 层循环绑 `6f0e34b0` 与 `unshaded` 色槽）、`compute_ribbon_cell_uv`/`set_texture_slot`（`19ade0`/`19c500`）、淘汰 `RibbonBasis` 改接 `NodeMat3x4`（Col1=`+Y` 宽轴、Col2=`+Z` 切线、Col3=`Pos`，修正 `prev`/`cur` 槽位与冷启复制 `19c3a0`）＋`prepare_hermite`/`emit_hermite_edge`（`19ae90`/`19b430` 三次 Hermite）、`update`（`19c520` 正号重力 `delta_z=g*(2*age*dt+dt^2)` 与老化 UV）、`set_color_krco`/`set_color_krco_mdx_bgr`/`krco_preserve_alpha_exact`（`19c140` `(B,G,R)` 通道序＋63 个 `>=131` 奇数 alpha 偏移含 `255→0x00`），且**零 `density_scale` 消费**；②`scene_lights.rs` 将 `CgxuLight.computed: i32` 改为 `weight: f32`，新增 1-based `LightPriorityQueue`（`CPriorityQ` `type==0` 优先 + `f32 >=` `setae`），修复 `LightCellSelector::select` 选灯堆排序并修正旧单测 `14.0→14.75` 手算笔误。
  - **Q2（新增 `render/terrain_water_geom/anim_device.rs`，更新 `shore_sprite.rs` 与 `terrain_water_geom.rs` 再导出）**：落 `step_model_anim`（`6f77a360→6f77a1e0→6f77ba30` 循环欧氏取模 / 非循环 `bit31` 钳位 / 回调返 0 早退跳过发射器 `dt_sec` 广播）、`build_sprite_trs_matrix`（`6f12e120` `T·R·S` 与 `|angle|<2^-22` 跳过旋转）、`apply_sprite_xform_flags`（`6f12f0a0` `|scale-1|>=2^-20` 与 `cam_eye`/`cam_target` 正名）、修正两勘误（`ShoreSpriteEntry.angle_rad`、`0x6fb66e34=CNullStatus` 保留真实 `model_path`）及 `GxMatShadowState`（`6f0e34b0`/`6f0e5840`）与 `forward_gx_vertex_stream`（`6f0e35b0`/`6f0f17a0` 13 参空指针步幅清零/缺省哨兵/三调用边界）。
  - **Q3（新增 `render/terrain_blight_conv.rs` 接入 `render/mod.rs`，更新 `render/terrain_geoset.rs`）**：落 `ConvPath`（`6f73de40` `bit6 & !bit15` 门、`6f705090`/`6f705120` mode 3/4/直通）、`InlineEntryBand`（瘟疫层 `tile_id=0xfe`、`rec+0xc bit2`、`6f715510` 80 向量扩展、`ctx+0x970 & 0x400` 门）与 `TileVariantFlagSource`（`6f6fe930` `W>H`），将 `GEOSET_UNSUPPORTED` 正式收窄 **8 → 5**，同步 4 处旧注册表套件锚点。
  - **Q4（`prefs/apply.rs`＋`render/particle2.rs`＋`render/particles.rs`）**：公开 `particles_scale`（`0→0.25/1→0.50/2→0.90/_→1.00`）、新增 `ParticlesPrefSwitches`/`ParticlesPrefState`（`[0.0,1.0]` 范围校验、天气 `[0x6fb6a73c]` 与 4 伴随开关）；`Particle2Emitter`/`Particle2System` 接入 `density_scale`（未应用初值 `1.0f` 保持既有菜单像素零漂移）；`PremRing::update_with_density` 接入 `PREM` 缩放；`ribbon.rs` 显式零消费。
- **验证**：聚焦口径（全量未跑；基于当前 `HEAD` 构造纯净隔离树仅叠入 W19 文件验收并清理，详 `.zcode/plans/worldrender-w19-consume-20261203.md` §5）——新套件 `render_w19_ribb_geoset_prefs` 6/6＋同域 12 套＋lib 单测＋`cargo check --workspace --all-targets`＋单文件 `rustfmt --edition 2021 --check` 全绿。
- **下一窗入口**：世界渲染线 `GEOSET_UNSUPPORTED` 已收窄至 **5 项**（仅余运行期/像素/负写方边界）；后续＝**J6 他机运行期像素对拍**、**`E-0326` 未决②（角层与对局单位模型 `PRE2` 接入）** 或 **桥热后补待桥 43 体**。


- **互指（2026-12-05，对局线×世界渲染轨 UANIM-EV 纯取证窗，battle R98，E-0332）**：单位动画链（标签词表→请求环→选序→显式时间推进→一帧采样）契约闭合——对局单位模型的采样输入＝「当前序列号（动画对象 +0x58）＋该序列时间记录＋全局序列钟数组」，采样规则与本线菜单路径同一组体；叙事、勘误候选与未决只在 `docs/evidence/e0332.md` 与对局台账 R98，本线不重复。


### w44 第⑲轮（2026-12-05）＝纯取证：对局单位呈现深层（UPRES-EV 窗；E-0264 未决②④⑤⑥⑦⑧⑨⑩收窄＋E-0333 未决①②③指针；零 REA job／零 crates/／零 War3.exe）

- **取证面与交付**（详情档＝`docs/evidence/e0264.md`「增补：UPRES-EV 取证窗」节；探针 `evidence/parsers/probe_e0264b_static.py` 56/56＋`probe_e0264b_emu.py` 8/8 双跑同哈希，摘要 `evidence/summaries/e0264b-static.txt` sha256 `b0464bdc136ecf5725a40bf44791f03da7ca24cebc0ed14654df76474d33a92d`／`e0264b-emu.txt` `2043292d00a01a110a0248aa2b883ed40d10e540092ed48161b66c413f9bdb27`；零 REA job、零 War3.exe 启动/attach、零 `crates/` 行为码；全量未跑〔多窗口令，只跑 `evidence_index_format`〕）：
  - **②选圈半径公式（执行台 23 例逐位）**：`FUN_6f635d00`＝`FUN_6f02a2f0('SelectionCircle','ScaleFactor',0)`（注册表优先／Profile 文档双源）×`FUN_6f3260b0()`（外观定义 `'scaleFactor'@0x6f98a970` 表键、未命中 fld1）×2——`f32((GEAR·cfg.+0x54)×2)`。
  - **⑤态值帧域**：FUN_653150 实占 CUnit **vt+0x88**（t1「+0x8c」槽位勘误，+0x8c=FUN_67bb90 与 E-0265 对合）；真设体 FUN_67bb90＝`[unit+0x2e0]=态值`＋FUN_6f6a0ae0 通知；FUN_6f6a0b10 调用序全式（执行台逐站）。
  - **⑥翻案**：+0xb0/+0xd4 双体＝**属性提供者发布体**（死亡位→只退订；法力侧上限>0 门；FUN_6f045670 推送／FUN_6f03af40 族建句柄），非「清零」。
  - **⑦定谳**：unit+0x2d0＝**UberSplat 地面叠层句柄**（外观定义 `'uberSplat'@0x6f98a94c` 节点+0x48 门→FUN_666d50→FUN_76d8d0）。
  - **④定谳**：玩家→TeamColor 索引＝`[槽记录+0x264] mod [0x6fbe6184]`（FUN_324c90）＋FUN_31f0d0 观察关系四关系色域（62f0/f4/f8/fc）→FUN_339390 双纹理槽。
  - **⑧闭半**：CSelectionCircleTokenizer vt=0x6f98a548 单槽 dtor；SelectionCircle 串全镜像 45 站/31 宿主（E-0262 39 站口径差注记）；逐站语义沿留。
  - **⑨半闭**：分档链全式（NumSizes/Size%02d/Texture%s%02d/Dotted；Profile 管理器 [0x6fbed44c]）；盘上源文件身份沿留。
  - **⑩定谳**：影名变体＝外观定义 `'shadow'@0x6f98a958` 节点+0x4c（与 portraitModelPath/uberSplat/scaleFactor 同表族）。
  - **①未定位维持＋E-0333 线索改判**：FUN_6512b0/650fd0 链＝**仇恨/CallForHelp 叠加域**（CallForHelp/CreepCallForHelp 常量实参、键 0xd01b3 布防监视、0.6f=低血阈值缺省且 FLTB buff 可覆盖）；[0x6fb593f4] 全像 12 站零写方（两通道）；叠加回调家族（FUN_661060 124 站）血条谓词族 FUN_5f3680/FUN_5e61b0/FUN_5e3e10 与处理器表两态类——**屏上 quad 发射体仍未定位**（新候选=处理器表绘制臂＋CImage 域 FUN_73c7c0 色槽族）；healthbars 读站下游＝闪选圈＋发布链（非血条）；SetImageColor native 薄壳锚 0x6f1ef24d。
  - **③未定位维持＋新形状面**：走查缓存宿主 FUN_748610 无 GEOA 施加；候选=FUN_749a00/FUN_749c10 内层与材质层带。
- **下一窗入口**：血条 quad 发射体（处理器表两态类绘制臂）、GEOA 施加体（FUN_749a00 内层）、E-0254 未决①–⑥（次目标，本班未取）。零新 E-ID（全为既有面收窄）。

### w44 第⑳轮（2026-12-06）＝消费刀：E-0264 增补节已定谳②④⑤⑦⑧⑨⑩落码（UPRES-W 窗；纯消费零 REA job／零 War3.exe）

- **目标**：消费 w44⑲（`810ef8b8`：`docs/evidence/e0264.md`「增补：UPRES-EV 取证窗」节已定谳项；权威摘要 `evidence/summaries/e0264b-emu.txt` sha256 `2043292d00a01a110a0248aa2b883ed40d10e540092ed48161b66c413f9bdb27`〔§1/§2/§4/§5 入本刀〕与 `e0264b-static.txt` `b0464bdc136ecf5725a40bf44791f03da7ca24cebc0ed14654df76474d33a92d`〔§2/§5/§6/§10/§11〕，预期值全自两摘要机械解析；探针 `probe_e0264b_{static,emu}.py` 为转录依据、未改）。独占文件面＝`render/selection_circle.rs`＋新 `render/selection_circle/{anchors,radius,tiers,state_wrap}.rs`、`render/team_colors.rs`＋新 `render/team_colors/player_index.rs`、`render/unit_shadow.rs`＋新 `render/unit_shadow/ubersplat.rs`、新套件 `tests/battle_upres_e0264.rs`（＋`tests/upres_e0264/` 七件）、既有 `tests/selection_circle_e0264.rs` 向量改向；`render/world_scene*`／`frame3d.rs`／`entity_render.rs`／`game_hud/**` 等不碰清单零改动。外观定义字段值（scaleFactor／uberSplat／shadow）一律显式输入（查表本体＝E-0333 H21，不重复实现）；屏上接线未做。零 REA job、零 War3.exe 启动/attach。
- **落码**：
  - **(a) ②半径乘链**（`selection_circle/radius.rs`）：`selection_radius(gear, appearance_54)`＝`f32((gear·scale)×2)` 双精度单次舍入（`fld1`／`fld [node+0x54]`／`fmul`／`fadd st(0),st(0)`／`fstp m32`），查表未命中系数 1.0；锚＝`FUN_6f635d00`／`FUN_6f3260b0`／`FUN_6f327020`／`FUN_6f02a2f0`＋`'scaleFactor'@0x6f98a970`／`'ScaleFactor'@0x6f98dc78`。
  - **(e) ⑨分档链**（`selection_circle/tiers.rs`＋父 `shape_for` 改写）：max(scaleX,scaleY)（`x>y` 取 x 否则 y）→`'NumSizes'`→逐档 `'Size%02d'` 阈值 `> max` 即档、循环上界 `档数−1`、无循环时档＝`档数−1`→`'Texture%s%02d'`（`Dotted`／空串）；`ShapeProfile{num_sizes,sizes}` 显式输入；锚＝三读体 `FUN_6f701fb0/6f701dd0/6f7020d0`、ProfileInternal 三原语、管理器 `[0x6fbed44c]`、五串。
  - **(f) ⑧⑤锚与态值包装**（`selection_circle/anchors.rs`＋`selection_circle/state_wrap.rs`）：Tokenizer vt `0x6f98a548` 单槽 dtor `FUN_6f31e790`（COL／TD／RTTI 名／基析构／Storm 释放锚）；SelectionCircle 串普查 45 站／31 宿主＋五宿主站数；CUnit vt 呈现七槽表（`+0x88=FUN_6f653150`、`+0x8c=FUN_6f67bb90`，t1 槽位勘误入产品注记）；`state_wrap`（`FUN_6f6a0b10` 全调用序：a=0 全跳、b≠0 先 vt+0x98、链值 6 栈参、`vt+0x8c(4,0,0)`、`FUN_1870f0(容器,5)`）与 `slot88`（＋`FUN_6f67a100(unit,-1)`），替身 IO trait。
  - **(b) ④玩家→TeamColor 索引链**（`team_colors/player_index.rs`）：`team_color_index`（`FUN_6f324c90`：slot≥0x10→族计数−1；game 缺／槽记录缺／`[记录+0x264]==−1`→槽本身；`mod [0x6fbe6184]`）→`resolve_color_index`（`FUN_6f31f0d0`：回退门／互盟扫描 `i<0xc`／四关系色域 `[0x6fbe62f0/62f4/62f8/62fc]`）→`apply_team_textures`（`FUN_6f339390`：TeamColor→槽 1、TeamGlow→槽 2）；game 视图（本机槽 `u16[game+0x28]`、槽记录 `game+0x58+idx*4`、`FUN_6f1c4fe0` 命中对）与四域值、族计数全为显式输入。
  - **(d) ⑦UberSplat 叠层**（`unit_shadow/ubersplat.rs`）：`refresh`＝清旧 `FUN_6f677720`→`'uberSplat'@0x6f98a94c` 节点+0x48 门（`test edi,edi`）→目标点 `FUN_6f666d50(unit,&out,0)`→创建 `FUN_6f76d8d0(&out,值,1)`→`[unit+0x2d0]=柄`；配置缺→只清旧、+0x2d0 不动。
  - **(c) ⑩影名键注记**（`unit_shadow.rs`）：`'shadow'@0x6f98a958`→节点 `+0x4c` 两锚常量＋读体 `FUN_6f326210` 注记更正，行为零改动。
- **消费窗读数（自已钉函数体字节直读；全文＝`e0264.md` 消费注记三）**：**K1 勘误候选**＝分档比较方向——既有 `shape_for`（w25 R3）写成「max > 阈值首超即档＋降序表」，字节＝`comiss 阈值,max; ja`（阈值 > max 即档），本刀按字节改产品并重写既有套件向量（`selection_circle_e0264` c1–c3 与末段四例，逐处注明依据；执行台对拍登记取证窗）；D1 回退门另两道（game 缺／本机槽 ≥0x10）与 `FUN_6f32df50`＝对本机槽记录的调用（增补节句措辞勘误候选）；D2 扫描＝`i<0xc` 双向互盟取最小 i；D3 `vt+0x64` 第二读＝`[u+0x24]` 字节零扩展、链中三体不重置 ecx；D4 查表未命中返 0 与 `test edi,edi` 门；D5 增补节④末句两变体（`FUN_6f3266d0` 体首＝`call FUN_6f31f0d0`）与字节有出入——未落码；D6 `FUN_6f324c90`「槽本身」支直落 `div`（＝槽 mod 族计数）；D7 静态探针 CITES 表无消费者且地址偏 2。
- **验证**：聚焦口径（**全量未跑——多窗口令**；隔离树＝`git archive HEAD d5d8787a`＋本窗文件面＋`testdata` Junction、独立 target）——新套件 `battle_upres_e0264` 24/24（先红 `EXIT=101`：17＝产品缺失＋2＝底座缺陷；两摘要 sha256 身份钉；字节门 229 行／14 宿主体、`Game.dll` sha256 `e04d1716…` 在场非空过）＋同域 13 个二进制（`selection_circle_e0264` 2／`team_shadow_e0264` 8／`world_scene_e0249` 5／`world_scene_e0281` 4／`world_scene_threemaps_e0282` 2／`entity_render_e0235` 9／`entity_model_binding_e0229_e0235` 9／`model_palette_e0260` 5／`render_w19_ribb_geoset_prefs` 6／`render_shore_light_ribb_w17` 5／`render_terrain_w13_e0300` 7／`render_world_hud_combined` 4／`evidence_index_format` 5）全绿，合 14 个二进制 95/0；lib 单测（`render::selection_circle` 过滤）3/3；`cargo check --workspace --all-targets` 零错；单文件 `rustfmt --edition 2021 --check` 全过。任务记录＝`.zcode/plans/worldrender-upres-consume-20261205.md`。
- **沿留与洞（不造占位）**：⑥属性提供者发布体／①血条发射体／③GEOA 施加体不在本刀；`FUN_6f32df50` 体未读（本机槽记录缺→产品返 `None`）；两变体 `FUN_6f3266d0/6f3266e0` 入参语义（D5）；Profile 管理器初装与 `[SelectionCircle]` 盘上源文件；`FUN_6f703a70` 调用站实参来源；`FUN_6f677720` 清旧体；态值包装链八体真体语义；⑧ 45 站逐站语义；六全局写方（运行期值）。
- **下一窗入口**：⑥属性提供者发布体消费刀（增补节已定谳、本刀未消费）；本刀登记的取证项（K1 执行台对拍／D1 措辞／D5 两变体／D7 探针表／`FUN_6f32df50`／Profile 初装与源文件／`FUN_6f677720` 门）；屏上接线（接线点已登记在任务记录，文件面归在途窗）；①血条 quad 发射体与③GEOA 施加体维持待取证。零新 E-ID。

### w44 第㉑轮（2026-12-06）＝纯取证：选圈/队色/UberSplat/态值链接线输入补齐（UPRES-EV2 窗；E-0264 增补二＝消费注记三洞表 #1/#2/#4/#5/#8/#9 闭＋K1 执行台裁决；零 REA job／零 crates/／零 War3.exe）

- **取证面与交付**（详情＝`docs/evidence/e0264.md`「增补二」节；探针 `evidence/parsers/probe_e0264c_ev2_static.py` 198/198＋`probe_e0264c_ev2_emu.py` 四节全绿〔K1 20 例／消费链 14 例／清旧体 6 例／GEAR 4 例〕＋`probe_e0264c_selection_corpus.py` 19/19 双跑同哈希、`--check` 逐字节一致；摘要 `evidence/summaries/e0264c-ev2-static.txt` 前 16 `fc271bed6d2be614`／`e0264c-ev2-emu.txt` `d7d6b7ff55872afb`／`e0264c-selection-corpus.txt` `d5171063a6c66d2b`；零 REA job、零 War3.exe 启动/attach、零 crates/ 行为码；全量未跑〔多窗口令，只跑 `evidence_index_format`〕）：
  - **K1 定谳（emu §1，FUN_6f703a70 真字节 20 例）**：阈值>max 即档、循环上界=档数−1、档数≤1 不入循环、**档数 0→档 −1**（纹理键 %02d 按 C 有符号 int 打 "-1"）；产品 `tier_chain` 读向一致，UPRES-W 登记的执行台对拍欠账销案。
  - **真签名勘误**：`FUN_6f703a70(ecx=&{sx,sy}, edx=出参名缓冲, [ebp+8]=容量 0x104, [ebp+0xc]=Dotted)`——产品 `tiers.rs` 头注「edx=容量、[栈] a1」两槽位互换（登记待写码窗改注）。
  - **洞 #4 闭（调用站）**：E8 恰 4——UI 建站 `FUN_6f74da00`／刷新站 `FUN_6f75e340`＝`{vt+0xf0 标量对, Dotted=0}`（建站以 `[SelectionCircle] ColorFriend` 上色）；重建链 `FUN_6f76f5f0`／建圈体 `FUN_6f76d5f0`＝`{0.5·w, 0.5·h}`（`[0x6f950d88]=0.5f`），Dotted=建圈体栈参（`!bVar10`＝非本地玩家，兼附加态旗）。
  - **洞 #9 闭（GEAR 双源）**：`FUN_6f02a2f0`＝偏好双域先（`FUN_6f021fb0` 宿主 `[+4]/[+8]`→`FUN_6f022250`/`FUN_6f022010`〔E-0127 域——**任务书「E-0157 域」前提勘误**〕）→Profile 文档后（`FUN_6f18b1a0` 选择器＋`FUN_6f18b030`，第 5 参=值序号）→miss=出参预置 **0.0f**；emu §4 四例（双 miss→半径 0.0f／registry-hit 桩 2.0→4.0f／doc-hit 1.5→3.0f）；「偏好侧同名键」＝运行期读数配方（不执行）。
  - **语料钉值（corpus 19/19）**：`UI\MiscData.txt` 三档在档（War3Patch 9954B `d097d3cb…`＝E-0300 同值／War3x 9790B／war3.mpq 7060B；**War3xLocal 缺此文件**）→生效档 War3Patch；**[SelectionCircle] 三档逐键同值**：NumSizes=3／Size00=100／Size01=300（**Size02 键缺席、循环上界恒不读**）／Texture{,Dotted}00..02＝SelectionCircle{Small,Med,Large}{,Dotted}／ScaleFactor=72／ImageWalkableZOffset=15／ColorFriend=255,0,255,0／ColorNeutral=255,255,255,0／ColorEnemy=255,255,0,0／AllyOffset=0.2；**[TeamColorFilter]**：ColorIndexPlayer/Ally/Creep/Enemy=1/2/12/0。
  - **洞 #1/#2/#8 闭（队色链）**：`FUN_6f32df50`＝两格读原语（rec+0xf0→rec+0xe0）皆 0 才返 1；**D5 定谳**——`FUN_6f3266d0(idx,fallback)`=消费链→`[0x6fbe6188][i*4]` TeamColor 名表、`FUN_6f3266e0(slot)`=槽自身基础索引作 fallback 穿线尾跳（唯一入口链 `FUN_6f3b96e0`：`[ebx+0x60]` 门→`ecx=[ebx+0x64]`）；**六全局写站全录**（六址全 BSS；族计数唯一写站＝总装体 `0x6f335f0e`；四色域唯一写站＝总装体尾 `0x6f3360e3/fa/10f/12a`＝`FUN_6f02a380('TeamColorFilter', ColorIndex*)`；61a4/a8/ac＝`FUN_6f02a260('SelectionCircle' 节, ColorFriend/Neutral/Enemy)` 值序号 0..3 四读打包）；`[0x6fbe61ec]`=**0/1 旗**（E-0194「面板当前对象」勘误候选）；消费链 `FUN_6f31f0d0` 执行台 14 例（五道回退门／互盟扫描／四域哨兵／取余）——「无执行台向量」销案。
  - **洞 #5 闭（UberSplat）**：`FUN_6f677720` 清旧体＝柄≥0 门／`dx=1 shl u8[game+0x28]`（16 位移位，槽≥16→0）／`word[u+0x2c]` 位门／可见支 `FUN_6f76db60`·不可见支 `FUN_6f76f020`／**两支皆写 `[u+0x2d0]=-1`**（「+0x2d0 不动」勘误候选）；`FUN_6f65a0f0` 直呼恰 3 站（呈现重建带／模型态切换站／生命周期大站）；`FUN_6f76d8d0`=ecx/edx 互换 thunk→`FUN_6f764ac0`（cfg=外观节点+0x48 **记录指针**：容器单例 `[0x6fbee0fc]` 查建、+0x60 门、+0x24 高度源（旗≠0→0.0f）、+0x54 子柄 `FUN_6f050d00`、`FUN_6f76d790` ret 0x1c 七栈参）。
  - **洞 #6 闭＋D3 定谳（态值链余体）**：CUnit vt **+0x64=`FUN_6f6688d0`=unit+0x58 getter**（`push 0x6f765130`=getter 忽略留栈）；`FUN_187220→FUN_134be0→FUN_7784c0`＝内层 +0x54&0x10；**`FUN_35a2f0` 不保全 ecx**（返回 ecx=0x200/0、eax=位旗）；`FUN_6a7730/60/00`=三惰性单例 getter（`[0x6fbed140/144/148]`，plain ret 留栈）；`FUN_33def0` **六参全形**（{7700 表,7760 表,7730 表,位旗,[u+0x58],0x6f765130=MDLX 标签分派体} 恰 ret 0x18）；`FUN_1870f0`=事件表走查（28B 行／[行+0x24] 列表／值 5→`FUN_6f12f6a0`）。e0279 增补⑤ 死亡音链同族逐站对合。
  - **⑧ 45 站全分类（洞 #7 闭至分类级）**：逐站 callee 全落四类读带（`FUN_6f02a260` 色值四读／`FUN_6f02a2f0` GEAR／分档体自身三站／UI 圈上色 `FUN_6f701d50`）；零 native 注册形、零表填充形站点。
  - **勘误候选汇总**：t33 可见性门基/截断（基=CGameState、截断=16 位 shl）；增补节⑦／摘要 §4「配置缺 +0x2d0 不动」；产品 tiers.rs 头注签名槽位；E-0194「面板当前对象」→0/1 旗；增补节④末句 D5 读法；D7 真址 `0x6f3393ab`（新探针按真址钉，旧探针不改）。
- **下一窗入口**：写码窗消费（W1–W5 接线输入补齐——gear 语料值 72／ShapeProfile 语料实例 {3, [100,300]}／逐单位形状式／ColorIndexEnv 六全局语义／清旧体 −1 写语义）＋产品 `tiers.rs` 头注勘误与 `ubersplat.rs`「只清旧」读法复核；①血条 quad 发射体／③GEOA 施加体维持待取证。零新 E-ID（全为 E-0264 既有面收窄）。

### w44 第㉒轮（2026-12-06）＝纯取证：三档旧账收口（WRES-EV 窗；E-0254 未决①–⑥全收口＋两勘误／E-0298 未决④销案／E-0305 未决②③收口＋④取帧配方；零 REA job／零 crates／零 War3.exe）

- **取证面**（详情档＝e0254.md／e0298.md／e0305.md 各「增补（WRES-EV 取证窗，2026-12-06）」节；探针 `evidence/parsers/probe_wres_ev_20261206.py` sha256 `f0c0d6a3…a364`，摘要 `evidence/summaries/wres-ev-20261206.txt` sha256 `15309e33…74c0f` 双跑同哈希 **146/146**；节表驱动全 .text 0x94D000 六通道扫描——短扫 0x5DA300 曾漏 0x6f5DB300 以上整带已弃）：
  - **Q1a（E-0254 未决①）**：3D 透视构造体＝FUN_6f0d31d0（唯一 caller FUN_6f190210@0x6f190279；f=1/tan(fov·0.5/√(aspect²+1))、m11=1/m15=0/m14=−2fn/(f−n)）；3D 场景相机面 FUN_6f190210（fov/near/far=[this+0x114/0xcc/0xac]）基 A=FUN_6f0d2ad0 look-at；宿主链＝FUN_6f368480→FUN_6f346980([CGameUI+0x19c]→[+0x34])→FUN_6f190160→FUN_6f190210（E-0268 R2′ 收口）；2D 族＝glOrtho 6f0d30f0/取整正交 6f0d6990/恒等 6f0d0af0；设备单例 vt＝**0x6f95d960**（0x6f95d8c0 另表分立）；槽 19 wrapper callers 13 站全谱。
  - **Q1b（未决②）**：FUN_6f052xxx＝软浮点原语族（「槽访问族」前提勘正作废）；DAT_6fbb82c4/DAT_6fbede80＝BSS 尾无文件初值（.reloc 伪影中间读数已仲裁撤回，E-0138 同型二连）；六通道零绝对写站；「光标边缘检测→槽值直接写点」＝静态无。
  - **Q1c（未决③）**：+0x16c＝基 B＝MODELVIEW 右因子＝模型/实例局部变换域（槽 21 写方 17 站全谱〔含 0x6f87abb7/b0d9 两站，接手窗复扫补录〕；相机面只写 A；槽 20/21 体=12 dword 拷+0xbe0 脏旗）。
  - **Q1d（未决⑤）**：ctor 13 相位全序；E-254 事实A「4×4 恒等」读法勘正（基A/B=两个 3×4；纹理层 0/1=4×4 行主序恒等 stride 0x40）；「+0x1b8 缺写站怪癖」三通道仲裁=列表错位无怪癖；ctx+0x3f0＝块 2 级块 3 起点；纹理层 stride 与 PTYP 域张力在档。
  - **Q1e（未决⑥）**：FUN_6f1aac70/6f1aae00＝节点世界矩阵追旋原语；[0x6fbee648] 写站 4 站全谱。
  - **Q2（未决④）**：域 8='Listener'.'ListenerDistance'／域 9='Listener'.'ListenerAOA'；FUN_6f02a2f0＝(表,键,档) 单浮点（「(gear)／双值返回」勘正）；语料＝war3.mpq UI\SoundInfo\MiscData.txt `[Listener]` 三键（127B d731cba5…，唯一承载零覆盖）。
  - **Q3（E-0298 未决④销案）**：wpm 晚于首建无显示时序依赖（plane0/路径网格两域分立）；尾段 ctx+0x824←0x6f770be0（声音发射器指针兼重建模式旗）quirk＋尾段四体全读闭。
  - **Q4②（E-0305 未决②）**：tag→[7]=switch{2→0,3→2,4→1,5→3}（E-0112 装载侧缺口补钉）→上传 LUT——tag5→GL_RGB5＝alpha 上传面即弃（21 件不消费定谳）；JPEG 路零 tag 读取；调色板 tag3/4/5 位切与 α 分派逐值字节复核（tag5 case 无 α 读取）。
  - **Q4③（未决③）**：Q16 定点整数 IDCT vs float64——uint8 域逐位一致（max|Δ|=0；舍入前 mean 0.2/6.39%∈[0.5,1.0)）＝±1 LSB 为舍入域现象；未决①（ijl15）界不变；**未决④＝六步取帧配方只写不执行**。
- **验证**：零行为码不跑全量；探针双跑 EXIT=0、双跑同哈希；`evidence_index_format` 提交后跑（结果见任务记录 .zcode/plans/worldrender-wres-ev-20261206.md）。
- **下一窗入口**：相机域→3D 相机对象（[CGameUI+0x19c]+0x34）字段施加面取证（角度域槽→对象字段＝相机域→投影链最后一环）；E-0264 屏上接线消费（W1–W5 输入已由㉑轮补齐）；E-0305 未决④原版取帧（他机/用户手动，按配方）。零新 E-ID。

### w44 第㉓轮（2026-12-06）＝纯取证：0xa0 叠层对象「槽记录→屏上顶点流」生成链全闭（SPLAT-EV 窗；E-0300/E-0313/E-0264/E-0268/E-0279 五档文末「增补（SPLAT-EV）」节；零 REA job／零 crates／零 War3.exe）

- **取证面与交付**（探针 `evidence/parsers/probe_splat_ev_static.py` **84/84**＋`probe_splat_ev_emu.py` **17/17** 双跑同哈希；摘要 `evidence/summaries/splat-ev-static.txt` sha256 `4da56f5f08fc90baece3ec305039c07be26650ab564eb1035f4cf395e87197a4`／`splat-ev-emu.txt` `75a714f6bf2eabe020bbf691709d8868222a0b3be20fbeaed77feaa9e172407b`，--check 逐字节一致；uc_emu32 --selftest 10/10 开工先过；开工 HEAD=93328b11）：
  - **Q1 生成链全闭**（e0300 增补 A–D 节，emu V2–V8 位级）：FUN_6f713250 建站全契约（五栈参/容量 2 幂≥8/空槽 bit0 复用/flags=0xb）→索引体 FUN_6f7176c0（subdiv=2−trunc(size·−0.0078125)→+0x28/+0x2c；u16 索引 `2·((H−1)W+H)−2` 行模式首尾退化点；三数组 SetCount 零填）→顶点填充 FUN_6f740f10（**世界 128 网格吸附**／法线=角记录+0x10／z=FUN_6f727a80(rec,7)＋水上 max(水面+2.0)／角 bit3 特殊格+20.0／bit4 恒高=pos.z+constHeight／imageType z 表 @[0x6fb6a680]={1,3,0,5,0.8,0,64,−64,6.4,128}／u=(格线x−图左)/size_x、v=1−(格线y−图上)/size_y／槽界 +0x30..+0x44）→走查器 FUN_6f7414b0（唯一驱动=每帧 FUN_6f714d10@0x6f714d7b；位3 脏→填充清脏；AABB FUN_6f6efef0＋块可见 +0x4e bit0＋视锥 FUN_6f6eff30→位2 本帧可视）→色填 FUN_6f741330（bit10 门；基色 +0x48／bit7 雾 FUN_6f725d90×FUN_6f63e110／bit9∧bit10 水上 alpha×LUT）。
  - **勘误候选②组**（归 e0300 增补十 B，emu V6 位级）：FUN_6f0e35b0＝ECX=顶点数[obj+0x54]、EDX=位置[obj+0x58]（count 在前；增补十 B 标反）；色分支 [+0x84]==[+0x54]→逐顶点色 [+0x88] stride4、否则 FUN_6f7261d0 单色 stride0（原句读反）；edx 调用方链携带字节事实（FUN_6f737400 call 6f737310 前零 edx 写→影常量色雾乘 base=未定义链）。
  - **Q3**（e0268 增补）：分派器 17 臂跳表全表——**case9=FUN_6f737400(1,0)＝选圈类 1（case 号≠类号定谳）**、case2/3=影回退 submode 1/2（bit9 分流）、case0xe=门 ctx+0x970&0x4000→FUN_6f737400(4,0)＝UberSplat；帧层发射序 21 站（FUN_6f3681c0→FUN_6f363020 层表 22 臂）：UberSplat(19) 先于影投影/回退与选圈(7)、选圈在水上影(4) 后；单槽站 FUN_6f7373d0（6f740f10+6f737310）＋薄壳 FUN_6f76f190（层 21 尾，槽号=[CGameUI+0x300]）。
  - **Q4**（e0264 增补 A）：影尺寸源＝外观定义节点 'shadowOffset'(+0x80/84)→size、'shadowSize'(+0x88/8c)→origin、'ShadowOnWater'(+0x90) 第二影门；FUN_6f64c1e0 显示支两影（第二影 size/origin 对调→FUN_6f76f4e0(柄,1)=bit9|bit10 水上+色填门）；特例支 FUN_6f76d720→+0x25c=−2。
  - **Q6**（e0279 增补）：FUN_6f186f40(model, edx=纹理, 栈=材质 replaceableId 匹配键)——参数向定谳；材质表 {geoset+0x38: count+0xc/base+0x10, 步长 0x2c, ID@+0x14/+0x18, 纹理槽@+0x1c}；站点键 1/2/0x15/0x16/0x1f/运行期；FUN_6f339390 callers **7** 勘误（原记 6）。
  - **Q2/Q5/Q7**（e0313/e0264 增补）：八建站普查（类 3 标记站 FUN_6f76d4f0＝'Occlusion'/'MarkImage' 安装+type=3+'MarkColor' 上色）；选圈每帧站 FUN_6f637730（vt+0xe0 可走查询→GEAR('SelectionCircle','ImageWalkableZOffset')→FUN_6f76f520(柄,z)=constHeight+bit4）；Dotted=bit8(0x100)（绘制链无读者负观察）；+0x970 census 72 站、ctor 初值 0x7d91 含位 7（影投影门上电开）、死 XOR 八站 E8+全镜像 dword 双通道零引用。
- **沿留**：FUN_6f6eff30 六平面逐面式／FUN_6f714d10 全体逐句／纹理 wrap·clamp 装载侧（UV 越出采样语义）／运行期实值（他机配方：0xa0 槽注册时序、视域矩形 [宿主+0x838]）。
- **下一窗入口**：0xa0 叠层对象**屏上接线消费**（写码窗：`world_runtime/fx_env/image_splat` 池＋`render/selection_circle`／`unit_shadow` 纯核→`render/frame3d` 固定绘制序接线；记录→顶点流/状态/序三类契约均已闭，验收向量=双摘要机械解析）；相机域→3D 相机对象字段施加面取证（㉒轮遗留）。

### w44 第㉔轮（2026-12-06）＝纯消费写码：0xa0 叠层对象「记录→顶点流」生成链落码（SPLAT-W 窗；消费 e0300 增补（SPLAT-EV）A/B/C/F/G＋e0313 增补 A/B；文件面＝render/terrain_cliff_fallback**＋terrain_cliff_device.rs 一处＋tests 三件＋任务记录；零 REA job／零 War3.exe）

- **落码**（`render/terrain_cliff_fallback.rs`＋子模块目录 `render/terrain_cliff_fallback/{index_body,constant_color,vertex_fill}.rs`＋`render/terrain_cliff_device.rs` 一处）：(a) 增补十 B 两处转录勘误采纳（V6/V6b 位级）——发射序改格式(0,3)→顶点流→绑定→绘制→结束；`VertexStream::fallback` 色步长极性改 per_vertex（`[+0x84]==[+0x54]`⇒stride4 否则常量色 stride0）；字段布局 {+0x54 顶点数,+0x58 位置指针} 族改正；常量色核 `FUN_6f7261d0`＝非影支原色直返／影支 `FUN_6f63e110` 四通道 `floor(q/255)` magic（edx 链载字节事实显式入参不解释）。(b) 建站契约（A 节 V7）——`create_slot` 按五栈参重构：空槽 bit0 复用否则追加、flags 时序 2→装纹理（显式输入闭包承载 FUN_6f73ca20，败返 None 槽立复用）→|1→索引体→位置 setter|8 ⇒ **0xb**（旧 0x3 勘正）；槽记录扩渲染侧字段（e0313 增补 A 布局对齐）。(c) 索引体（B 节 V2a/V2b）——subdiv／三数组零填／u16 索引行模式行首尾退化点（36/16 位级全同）。(d) 顶点填充核（C 节 V3/V4/V5＋V8 z0 锚）——世界 128 网格吸附／z 链（采样→水上 max→特殊格+20→恒高支→z 表十项）→槽界写回→UV 式；角记录/水层＝显式输入（探针合成表同式；高度采样替身口径登记、FUN_6f727a80 真体沿留）。
- **勘误/定谳**：增补十 B 勘误候选①②采纳（原文不改）；**槽界命名勘误**＝+0x38 zmin（初 +inf）/+0x44 zmax（初 −inf），C 节两名与 V3 数据互换（+0x38=−93=min、+0x44=83=max，AABB min/max 角结构佐证）。被改旧行为六项（flags 0xb/发射序/色支极性/constant_color 字段退役/create_slot 签名/count 语义 +0x54）；既有套件改锚四处均注依据。
- **验证**：定向套件（新 `render_splat_w_e0300`＝摘要机械解析＋探针 oracle 逐式转录，同域回归 render_terrain_cliff_stategl／render_terrain_w13_e0300／render_terrain_cliff_shadow／battle_upres_e0264／selection_circle_e0264／team_shadow_e0264／battle_fx_env_e0313／render_terrain_water_e0300／render_w19_ribb_geoset_prefs＋evidence_index_format）隔离树实跑数字见任务记录；全量未跑（多窗口令 2026-12-05）。
- **沿留/下一窗入口**：SPLAT-W2＝走查器 `FUN_6f7414b0`（V8）＋逐顶点色 `FUN_6f741330`（V9/V10）＋分派器 17 臂与帧层 21 站序（e0268 增补）＋影尺寸源/选圈脉冲/Dotted/建站实参勘误（e0264 增补 A–D，落 selection_circle/**、unit_shadow/**）；屏上接线（顶点流发到屏上）待 SPLAT-W2 收班后另窗；TEAMCOLOR-W（e0279 增补）零文件交集并行。e0313.md 文末指针段随本轮入档。

### w44 第㉕轮（2026-12-06）＝纯消费写码：单位模型队色/队辉「灰阶回退→按键替换」推进（TEAMCOLOR-W 窗；消费 e0279 增补（SPLAT-EV）A/B/C＋e0264 增补（SPLAT-EV）头段互指句；验收向量=evidence/summaries/splat-ev-static.txt 第 59–65 行 S10 七检机械解析；文件面＝render/team_colors*＋layer_anim＋model3d/{rs,mesh.rs}＋entity_render＋frame3d 文档句＋新套件 tests/render_team_color_e0279.rs；零 REA job／零新 E-ID／零 War3.exe）

- **落码**（证据档位＝静态钉转录〔无执行台向量〕，注释与测试名标「静态钉级」）：(a) 键匹配替换纯核＝新 `render/team_colors/texture_slot.rs`——运行期材质表视图（逐 geoset 材质记录 {id0=+0x14,id1=+0x18,texture=+0x1c}、步长 0x2c 常量族）＋`slot_set`（直写形逐记录 id0==键命中即写＋加引用 1/旧纹理非零计释放 1；队列形先过 FUN_6f132ca0 geoset 级匹配门扫 +0x14/+0x18 入 `queued_gates`、写体仍只认 +0x14——id1 独命中入门集零写）＋两形枚举（bit4=0x10 门判读——**bit4 语义与队列冲刷时机未取证只落门与形名**）＋模型门 `apply_to_model`（外体 [model+0x20] 门）＋MDLX 适配（replaceable=匹配键、texture_id=TEXS 下标→句柄显式闭包、id1 缺省 0＝对应未取证）。(b) 双槽算子＋逐层有效纹理表＝`player_index.rs` 增 `replacement_operators`（键 1←TeamColor[索引]/键 2←TeamGlow[索引]）＋`effective_layer_textures`（无输入=全层维持）；站点表常量 CALL_SITE_HOSTS（S10 第 63 行 7 站 5 宿主）＋APPLY_SHELL_HOSTS（S10 第 65 行 7 宿主——**C 节勘误采纳：较旧读「callers 6」多 0x6f335140〔FUN_6f335e90 邻域〕**，team_colors.rs 头注与 player_index.rs 参向注记按 A/C 节勘正）；键 0x15/0x16/0x1f/运行期键只登记常量不实现。(c) 灰阶回退改按队色输入＝`texture_slot_for`/`registered_slot` 增 `team: Option<&TeamColorInput>`（replaceable==1/2 且有输入⇒队色槽；无输入⇒灰阶维持；其余 replaceable 值维持 None）＋`LayerAnimTable::build` 穿线（KMTF 通道同口径）＋`build`/`build_menu` 传 None＝行为零变化＋frame3d.rs 契约句与 model3d.rs 模块头句同步。(d) 逐实例绑定＝`TeamColorMeshInput`＋`ModelMesh::build_with_team`（两张队色路径先登记进 texture_paths——槽 0/1 队色、常规路径随后）＋`EntityRenderRegistry::bind_with_team`（旧 bind/bind_with_plan 内部传 None＝既有调用点零改动）；**先读后定谳**＝产品网格已逐实体（bind_inner 每绑定新建 ModelMesh）⇒ pipeline.rs 逐部件绑定与快照面零改动自动生效、批内混玩家＝逐实体各自带输入；引擎侧「模型跨单位共享/队列冲刷时机」未取证＝产品架构面注记，不写成引擎语义。
- **测试**：新套件 `tests/render_team_color_e0279.rs` 19 项（S10 七行逐行机械解析钉常量/站点表/键族＋slot_set 直写/队列门/模型门＋MDLX 适配闭环＋替换算子/逐层有效纹理表＋建网格队色槽/灰阶回退＋bind_with_team 快照与缺失面）；先红（隔离树 EXIT=101＝缺 API）后绿 19/0；既有套件零改锚（None 输入＝旧行为逐位保持）。
- **验证**：定向 39 个二进制（新 1＋任务书「至少含」15＋被改函数引用 grep 取全 23）隔离树实跑数字见任务记录 `.zcode/plans/worldrender-teamcolor-w-20261206.md`；cargo check -p war3 --all-targets；单文件 rustfmt --edition 2021；全量未跑（多窗口令 2026-12-05）。
- **有意口径三条**：零旧柄释放守卫未取证＝按「旧纹理非零才计释放」承载；队列形 id1 独命中＝入门集零写（写体单键匹配的机械一致读法）；对局构造层动画表＝空表（build 同口径）。
- **沿留**：菜单路径（build_menu）无队色输入入口；队色纹理 BLP 解码/GPU 上传链与屏上验证（归 frame3d WARP 面另窗）；顶点色通道（team_colors.rs 头注未决③）；选圈与影的队色（归 SPLAT-W2）。零新 E-ID。
### w44 第㉖轮（2026-12-07）＝纯消费写码：选圈基准资源分档＋SPLAT-EV 建站参数勘正接入（SELCFG-W 窗；消费 e0264 增补二 Q1/Q2 语料段＋增补三 D 建站实参勘正；文件面＝render/selection_circle{.rs,tiers.rs,config.rs}＋tests/selection_circle_e0264.rs；零 REA job／零 War3.exe）

- **落码**：(a) 生效档资源适配＝新 render/selection_circle/config.rs——SelectionCircleConfig::from_miscdata（profile::parse 复用＝E-0055/E-0058 文法层；编号键名匹配＝C sprintf("%02d") 查询形）＋from_effective_chain（E-0130 链读 winner=胜出档下标）；缺档/缺节/缺键＝引擎 miss 链全缺省（增补二 Q2 执行台 §4 doc-miss 半径 0.0f 同源），15 键逐键承载（NumSizes/Size%02d 稠密阈值＋在档对/Texture{Dotted}%02d 路径值/ScaleFactor/ImageWalkableZOffset/三关系色四值〔FUN_6f02a260；打包位序沿留〕/AllyOffset 仅承载）。(b) 增补三 D 建站实参勘正接入＝ShowInput scale→size（全 {w,h}——分档与 size 输出都用全对，旧「半尺寸源」读法废）＋新增 pos（edx=&pos 显式坐标）＋CircleEntry 增 geometry/pos（CircleGeometry：size 全对/origin={0.5w,0.5h}——字节钉 0x6f76d617/d61b 只进 origin、0x6f76d671/d685 原值=size；from_scalar＝UI 站 vt+0xf0 形）；shape_for 参数更名；show/hide/sync_selection 门序/幂等/diff 语义零改动。(c) tiers.rs 头注真签名勘误（增补二「待写码窗改注」闭账）——edx=出参名缓冲、[ebp+8]=容量 0x104、[ebp+0xc]=Dotted；行为零改动。
- **测试与验证**（定向口径，全量未跑〔多窗口令〕）：tests/selection_circle_e0264 2→6——①语料生效档/覆盖顺序（链读 winner=0、9954B sha 前 16 d097d3cbb4a03719、War3xLocal MISSING、15 键逐键＝摘要原文、Size02 缺席）；②语料分档走查六例（ShapeProfile=语料派生）；③正常选圈入口向量（跨档/等于阈值不取档/末档回退/轴对调/Dotted 键/全尺寸 size＋半尺寸 origin＋pos 穿线）；④执行台 §1 20 例真字节逐例（档表/坐标自探针源 §1 装配机械解析、期望自摘要逐行、计数行三方交叉核）。既有 battle_upres_e0264 24/24＋team_shadow_e0264 8/8＋lib render::selection_circle 过滤 4/4 全绿；cargo check -p war3 触及目标零错（crate --all-targets 现含并行闪电窗在途 battle_fx_env_e0313c 编译错＝其文件面）；单文件 rustfmt --edition 2021 --check 过（CRLF 工作树形态保持）。预期值全自三摘要机械解析＋LF sha256 钉（d5171063…/d7d6b7ff…）。
- **沿留/下一窗入口**：接线缺口＝可走旗（FUN_6f66ea60 出参）与每帧贴地站 FUN_6f637730（FUN_6f76f520/f540）不实现——ImageWalkableZOffset=15.0 由 config 承载待接；屏上发射（0xa0 叠层顶点流→frame3d 固定绘制序）＝SPLAT-W2/frame3d 域；GEAR 偏好双域现值＝运行期沿留（config 只承载 Profile 文档源）；UI 圈对象（FUN_6f74da00/6f75e340 宿主）无产品承载（几何形以构造子转录）；ubersplat.rs「只清旧」读法复核归 UberSplat 轨道；e0264 未决①血条发射体/③GEOA 施加体维持。任务记录＝.zcode/plans/worldrender-selcfg-w-20261207.md。零新 E-ID。

### w44 第㉗轮（2026-12-07）＝SPLAT-W2 纯消费写码：走查器＋逐顶点色＋帧带站序（消费 e0300 增补（SPLAT-EV）D/E 节＋e0268 增补 A/B；文件面＝render/terrain_cliff_fallback/{walk,vertex_color}.rs 新＋vertex_fill.rs 尾调＋render/frame_splat.rs 新＋render/frame3d.rs＋render/mod.rs＋bin 两组合点 splats: None＋tests/render_splat_w_e0300.rs 增 6 测＋tests/render_frame3d.rs 增 1 测＋FrameOutcome 两字面适配；零 REA job／零 War3.exe）

- **落码**：(a) D 节走查器 `walk::refresh`＝`FUN_6f7414b0` 六步全式（raw 体伪码逐句；bit1 失清位2 跳含脏槽／脏→填充清脏／AABB→块门 +0x4e bit0→视锥→位2 置清；AABB 标准交叠形＋V8 行为钉、块号 `/512` 截断钳＋V8 钉 idx10；视锥/块门/视域＝显式输入）＋单槽站强刷半边 `force_refresh`。(b) E 节逐顶点色 `vertex_color::fill_vertex_colors`（铺底→bit7 雾支 magic 全通道→bit9∧bit10 仅 A 通道；雾体/水链三体＝替身口径显式输入；填充尾段 bit10 尾调接入、bit10 无输入＝panic）。(c) e0268 A/B：`DISPATCH_FALLBACK_ARMS`（case2/3/9/10/11/16；case16 类 5 无帧层站如实不造位）＋`FRAME_STATION_ORDER` 21 站（S2 钉）＋`SplatFrame::emission` 七站序＋门（UberSplat 0x4000／类 3 `[esi+0x324]`／单槽 `[esi+0x300]`×`[esi+0x2fc]`）→`FrameOutcome::splat_stations`（`RenderFrame.splats` 带观察面；带不入呈现）。
- **登记**：产品入口缺口（叠层池建站调用点／可走旗调用点〔归帧宿主窗〕／高度来源／视域矩形／块可见生产方；bin `splats: None` 显式缺席）＋带插位（水带 14/第二模型带 11 进帧时按 B 节插点分拆）＋单槽站强刷/绘两半边产品映射；沿留＝J 节①–⑤/AABB 逐式/块号除式形态/e0264 各项/单槽站 H 节屏上调用点。
- **验证**：render_splat_w_e0300 **16/16**（原 10＋新增 anchors/walk_v8/transition/v9_v10/station_order/force_refresh 六测）＋render_frame3d **10/10**（原 9＋同帧站序 WARP 测）＋同域 16 套件全绿（world_hud_combined 4/4／stategl 4/4／w13 7/7／cliff_shadow 16/16／water 7/7／cliff_band 8/8／cliff_types 6/6／model_palette 5/5／e0332 12/12／threemaps 2/2／fxhost 6/6／game_frame 4/4／geoset 6/6／e0249 5/5／camview 3/3／wpm 8/8）＋`cargo check -p war3 --all-targets` EXIT=0＋`--features render` EXIT=0＋rustfmt 触及 20 文件；evidence_index_format 见任务记录。全量未跑（多窗口令 2026-12-05）。
### w44 第㉘轮（2026-12-07）＝SELPOOL-W 纯消费写码：选圈生命周期→叠层池建站提交（消费 e0264 面①/增补二 Q1/增补三 B·C·D×e0300 增补（SPLAT-EV）A×e0268 增补 A/B；文件面＝render/selection_circle/pool.rs 新＋selection_circle.rs 头/导出＋tests 三件增测；零 REA job／零 War3.exe）

- **落码**：(a) `SelectionCirclePool::submit`/`sync_selection`＝建圈站提交——生命周期建圈支 raw（job e 全文：三重门→FUN_6f76d5f0(0)〔Dotted=0〕→unit+0x48=槽号→ColorNeutral 首上色）×建圈体 raw（job f 全文：imageType=1 硬编码、size 全对/origin 半对、Dotted→c830 bit8）×`create_slot`（终态 0xb）；纹理键＝config.texture_path（键未命中＝不建槽、install 不被调）；关系色＝RelationColors 显式 dword（FUN_6f02a260 打包位序沿留）。(b) 呈色/Dotted 零脏位 op＝`recolor`/`set_dotted`（S8 位义；c7c0=[slot+0x48] 零脏位、c830 bit8 零脏位）。(c) 隐藏/释放分治＝隐藏 presenter 面＋池关联保留（门败支 raw 无 unit+0x48=−1 写站、槽旗不动）；释放＝FUN_6f736750 remove＋关联删＋槽立复用；重复选中＝关联在不重建（引擎 handle≠−1 门镜像）；建槽失败＝无关联、槽 inactive 立复用。(d) 站序下游＝池槽→显式地形+可见输入 `walk::refresh`→位2→`SplatFrame::emission` 站 7（选圈类 1；load_flag＝回退门第二析取项显式输入）→`FrameOutcome::splat_stations`；bin `splats: None` 维持（帧宿主缺口原样）。
- **未决新登 U-SP1..6**（任务记录 `.zcode/plans/worldrender-selpool-w-20261207.md`）：①FUN_6f76f910→FUN_6f73ddc0 槽侧位义＋显隐极性两读冲突（t3/t5「隐藏」标注 vs t5 caller census 含 ShowImage native 0x6f1f7e00〔e0313 Q4〕；JASS ShowImage(h,flag) 带 flag）＝1 job；②FUN_6f67a100 析构三柄调 FUN_6f76f5f0（重建链 Q1③）与 t6「释放三柄」寄存器穿线未调停（EDX 必须＝&{w,h} 有效指针而析构体无源）＝站级字节；③vt+0x188 门读体（重检支整支未落）；④FUN_6f637730 [esi+0x4c]==0 门命名；⑤c830 清臂调用方；⑥FUN_6f02a260 打包位序。
- **验证**：selection_circle_e0264 **6→8**（pool 生命周期/失败面零脏位两测）＋render_splat_w_e0300 **16→17**（selection_pool_slot_enters_station7）＋render_frame3d **10→11**（selection_pool_slot_in_frame_outcome WARP）＋同域 battle_upres_e0264 24／team_shadow_e0264 8／render_terrain_w13_e0300 7／render_terrain_cliff_stategl 4 全绿＋lib render::selection_circle 4/4；`cargo check -p war3 --features render --all-targets` EXIT=0；rustfmt 触及五文件（selection_circle.rs CRLF 工作树形保持）；evidence_index_format 隔离树 blob 叠置（EVIDENCE/TRACKS 共享文档陈旧基走 BLOBFILE）＝5/5 EXIT=0。全量未跑（多窗口令 2026-12-05）。
- **沿留/下一窗入口**：每帧贴地站 FUN_6f637730 接线（可走旗/逐帧位置活源＝帧宿主窗；ImageWalkableZOffset=15.0 config 待接）；show/hide 渲染半边（U-SP1 定谳后接）；影/标记/UI 圈建站调用点（6f76d6d0/6f76d4f0/6f74da00＝另刀）；GPU 栅格化另立任务。零新 E-ID。

### w44 第㉙轮（2026-12-07）＝SELVIS-EV 纯取证窗：选圈槽显隐/析构/刷新输入（U-SP1/U-SP2 裁决＋U-SP3/U-SP4 静态输入；消费 e0264 面①/增补二 Q1/增补三 B·C·D×e0300 增补（SPLAT-EV）A×e0313 Q4×e0328；零桥 capstone 5.0.7；零 REA job／零 War3.exe／零 crates）

- **U-SP1 定谳**：FUN_6f76f910＝**按旗显隐设体**（ECX=柄、EDX=旗 spill→FUN_6f73ddc0(ctx,柄,旗) ret 8：≠0→`or [slot+4],2` bit1 置／==0→`and ~2` bit1 清，零脏位）；ShowImage native 0x6f1f7e00＝`ecx=柄+cmp -1 守卫+edx=flag` 尾跳——极性与 bit1 同构（flag≠0 显示）。生命周期取消支＝xor edx（隐藏）；重检支＝`lea edx,[ebx+1]`＝**显示**（「再上色+隐藏」旧读＝Ghidra 折叠伪影，勘误候选⑤）。
- **U-SP2 定谳**：FUN_6f67a100＝**三圈重定标非释放**（+0x44/+0x48 用 vt+0x1c4 尺度、+0x278 用 `AllyOffset×ScaleFactor+尺度`——t4 加项精确化；各 FUN_6f76f5f0(ecx=柄,edx=&{w,h}) 重建；尾 FUN_6f650b10 通知面沿留）；重建链 **Dotted=bit8 现值**（FUN_6f72d160 读站——SPLAT-EV C 节「bit8 无读者」翻案候选）；**圈槽释放站＝基类析构 FUN_6f637140**（+0x44/+0x48≠-1→FUN_6f76eff0→FUN_6f736750 remove；FUN_6f76eff0 E8 17 站）；CUnit ctor FUN_6f643580＝基类带初始化（+0x44/-1、+0x48/-1、+0x4c/0、+0x50/0；vt 0x6fa4a118〔TD 名 CSharedVisionData 族〕→0x6fa4a704 换装）。
- **U-SP3 定谳**：vt+0x188＝FUN_6f66e9c0＝FUN_6f1c3330([0x6fbe4238],本机槽)→[记录+0x34]→FUN_6f272c50（add ecx,0x1e8 尾跳 FUN_6f272bc0＝'glab'+非隐藏+链表成员）；重检支＝在表零动作/未命中再上色＋显示；FF/2 0x188 间接调用恰 4 站。
- **U-SP4 定谳**：真 vt+0xe0＝FUN_6f666ce0（**t1 槽位错位勘误：0x6f650050 实占 +0xe4**）＝可走旗 `(unit+0x280>>1)&1`＋位置 unit+0x284..28c 12B 直拷（A==0/B==-1 早退）；unit+0x4c＝**脉冲恒高接管旗**（ctor 零；置 1＝FUN_6f67a2e0 脉冲臂 0x6f67a4df＋驱动 FUN_6f6740d0 0x6f674165；读＝FUN_6f637730/FUN_6f680050；清零站沿留）；驱动＝FUN_6f637360 唯一 E8 caller＋闪选旗 `[unit+0x280]&=~0x100` 清站；[reg+0x4c]＝disp8 编形（指令级普查写 334/单元带 49 站）。
- **勘误候选**（e0264.md 增补四 E 节汇总，归属窗裁定）：t1 槽位错位／t6 析构释放→重定标＋vt+0x1c4「停」→尺度／增补三 B FUN_6f66ea60 宿主错位（真查询=FUN_6f666ce0）／SPLAT-EV C 节 bit8 无读者翻案／消费注记六「再上色+隐藏」→显示／跨域 FUN_6f30e9a0 +0x610 极性张力（E-0213/E-0231 域，相机门≠0 取支字节 vs 生命周期 ==0 支）。
- **验收向量**（增补四 F 节，写码窗契约）：V1 隐藏→再显示（取消清 bit1 保柄、再选 membership==0 臂复位 bit1／在表零动作）；V2 释放→复用（基类析构两柄 remove＝产品 release 对齐）；V3 无效槽（native cmp -1 守卫；内部重检支无守卫＝建圈败后续 OOB 边界面产品不镜像）。
- **取证件**＝probe_e0264d_selvis_static.py（46/46 双跑同数）＋摘要 e0264d-selvis-static.txt（--check 逐字节一致；sha256 7a11f60a…）；raw 回读 job e/f 两件；零新 raw/job。
- **沿留**（增补四 G 节 R1–R8）：+0x4c 清零站归属／FUN_6f650b10 体级／+0xe4 调用方／他类宿主归属／+0x610 极性（跨域）／FUN_6f637540 调用方／基类槽体／基类实例业务身份；U-SP5/U-SP6 原样。下一窗入口＝写码窗按 V1–V3 接 pool 显隐位/关联保留语义＋注记更新（现产品 pool.rs 头注「位义未取证」待消费刀换引本档）。

### w44 第㉚轮（2026-12-08）＝SELREFRESH-W 纯消费写码窗（E-0264 增补三 B／增补四 D × E-0313 增补 B/S8；零新 REA job／零 War3.exe／零新 E-ID）

- **接手面**：屏 9 小地图线外本窗口开工；选圈已落建槽/显隐/释放/建站几何（SELPOOL-W），缺 `FUN_6f637730` 逐帧位置/恒高写站接线。
- **落码**：`render/selection_circle/pool.rs::refresh_frame(registry, config, unit, &FrameRefreshInput)`——双柄 `unit+0x44/+0x48` 均 −1 门（产品单关联槽只镜像 +0x48 生命周期柄，+0x44 本地柄登记缺口）；`vt+0xe0`＝FUN_6f666ce0（增补四 D 真体）出参→显式输入 `{walkable＝(unit+0x280>>1)&1, pos＝unit+0x284..0x28c, pulse_takeover_4c＝unit+0x4c≠0}`；`zOff＝walkable ? config.image_walkable_z_offset : 0.0`；逐柄 `[unit+0x4c]==0`→`FUN_6f76f520`（ECX=柄/EDX=可走旗/栈=zOff）→`FUN_6f73c7e0`（bit4 置/清、`[+8]`、`|8`）；无条件 `FUN_6f76f540`（柄/&pos）→`FUN_6f73c910`（vec3、`|8`）。接管支跳过恒高写、位置照写。
- **共享槽纯核**：`render/terrain_cliff_fallback.rs::FallbackRegistry::set_constant_height/set_position`（槽空返 false＝产品口径，引擎直址写不镜像 OOB）；四锚 `FN_CONST_HEIGHT_SETTER/SHELL、FN_POSITION_SHELL、FN_HANDLE_RESOLVE`＋pool 侧 `FN_PER_FRAME_REFRESH/FN_WALK_QUERY`。
- **形状分离**：恒高/zOff 只进 `slot.const_height`；class 1 的 3.0 顶点抬升仍由 `vertex_fill::fill` 的 `Z_TABLE[1]`；非恒高支填充读采样高、`pos.z` 不参与（V4b：0＋3.0）。
- **验收**：`selection_circle_e0264` 12/12（新三测＝可走/不可走位形、接管保恒高续移〔z=60+15+3〕、无效/悬空槽、逐帧位移＋走查器 bit3 消费/bit2 置＋非恒高 `0+3.0`）；`render_splat_w_e0300` 18/18、`render_frame3d` 11/11、lib `terrain_cliff_fallback` 4/4；`cargo check -p war3 --features render --lib` EXIT=0（21 warning 属他窗在途）。全量未跑（多窗口令）。
- **沿留**：+0x44 第二槽无产品活源（不造替身）／`unit+0x4c` 清零站＝增补四 G.R1 原样／帧宿主接线·GPU 提交·单位创建归他窗。下一刀入口＝0xa0 顶点流→GPU 栅格化。
### w44 第㉛轮（2026-12-08）＝SPLAT-W3 纯消费写码：class 1（选圈）叠层槽→**世界帧提交数据**（消费 e0300 增补十 A/B＋增补（SPLAT-EV）F/G/H＋消费注记十四–十六 × e0268 增补 A/B；文件面＝`render/splat_draw.rs` 新＋`render/frame_splat.rs`＋`render/frame3d.rs`＋`render/mod.rs`＋tests 三件；零 REA job／零 War3.exe）

- **接手面**：SPLAT-W2 只出七站槽号、SELREFRESH-W 只刷位置与恒高——`RenderFrame.splats` 有输入接口但顶点/索引从未被消费。本窗把**层 7／case 9／class 1** 接成实际提交数据。
- **落码**：(a) 新 `render/splat_draw.rs`——`SplatDraw::from_slot(layer, slot, &FallbackObject, SplatColorInputs)` 四道前置检（active→类号表→纹理 `+0x4c`→几何一致），失败落 `SplatSkipReason{Inactive/ClassStateUnmapped/TextureMissing/GeometryEmpty/GeometryInconsistent}` 的结构化 `SplatDrawSkip`（**不静默造空提交**）；承载 `positions`(+0x58)／`normals`(+0x68)／`uvs`(+0x78)／`vertex_colors`(+0x88)／`indices`(+0x98)／`+0x54`／`+0x94`／纹理键。(b) 顶点流与色带（F 节＋勘误②）：`VertexStream{12,12,4|0,8}`＋`VertexFormat::FALLBACK`；`SplatColorBand::PerVertex`（`[+0x84]==[+0x54]`）／`Constant(u32)`（`FUN_6f7261d0` 支），常量色两操作数（雾色／链 `edx`）＝`SplatColorInputs` 显式输入。(c) `SplatDeviceState::from_class`（增补十 A/B 六位生效 `base & ~record`；class 1＝Lighting OFF／Fog ON／LEQUAL／DepthMask OFF／Cull ON／BACK；`alpha_ref`＝`ALPHAREF_TABLE[1]`）——**采样与纹理单元模式不入**。(d) 首交付范围固化＝`SplatStation::layer()`（19/3/8/17/4/7/21）＋`LAYER_SELECTION_CLASS1=7`；`SplatFrame::submission()` 只出层 7 站（门＝既有 `iter_gate` 五门含 `f&4`），其余六站保持各自已登记契约。(e) `FrameOutcome` 增 `splat_draws`／`splat_skips`，`encode_impl` 在 `validate` 后现算；**无 GPU 栅格化 pass**。
- **未闭状态（登记原版地址，不造缺省）**：①采样 wrap/clamp＝装载侧 `FUN_6f73ca20` 之下未取证；②纹理单元模式 `FUN_6f0eb230`／`FUN_6f0e5220(record)` 未逐句；③逐顶点色 GL 类型与分量序 `FUN_6f0f1370` 未逐；④雾参数站（`FUN_6f725d90` 未消费，常量色核雾支不启用）；⑤wgpu 无固定 alpha test（`alpha_ref` 只作数据承载）。⇒ 本窗**不开 pass**，交付面＝提交数据。
- **验证**：render_splat_w_e0300 **19/19**（新增 `splat_w3_class1_submission`：跳过面／槽序／层号／顶点 9／索引 16／索引内容＝V2b 前缀／步长 `(12,12,0,8)`／色带／设备态全字段／128 吸附／z=`Z_TABLE[1]`／UV 按 C 节式／纹理 Med·MedDotted）＋render_frame3d **12/12**（新增正常入口测＋带/不带带 `read_frame` 逐位相同）＋render_terrain_cliff_stategl **4/4**＋lib `render::splat_draw` 3/3；同域 model_palette_e0260 5／selection_circle_e0264 12／battle_upres_e0264 24／team_shadow_e0264 7／render_terrain_w13_e0300 8 全绿；`cargo check -p war3 --features render --lib`／`--all-targets` EXIT=0；evidence_index_format 5/5。全量未跑（多窗口令 2026-12-05）。
- **沿留/下一窗入口**：其余六站提交数据化＝后续刀；GPU 栅格化 pass＝须先闭上述 1/2/3/5 四缺口；选圈生命周期／宿主建池／视域活值／帧宿主接线归各自窗口。零新 E-ID。任务记录＝`.zcode/plans/worldrender-splat-w3-20261208.md`。

### w44 第㉜轮（2026-12-08）＝SPLAT-W4 纯消费写码：其余六站（19/3/8/17/4/21）提交数据化全补齐（消费 e0300 增补十 A/B/E＋增补十一 C/E＋增补（SPLAT-EV）F/G/H/I＋消费注记十七沿留① × e0268 增补 A/B；文件面＝`render/frame_splat.rs`＋`render/splat_draw.rs`＋`render/frame3d.rs`＋`render/mod.rs`＋tests 两件；零 REA job／零 War3.exe）

- **接手面**：SPLAT-W3（w44 第㉛轮）只对层 7（选圈类 1）出提交数据，其余六站仅出槽清单。本窗把剩余六站同构接入 `SplatFrame::submission()`，使全帧叠层七站（19→3→8→17→4→7→21）统一进入 `FrameOutcome::splat_draws`／`splat_skips`。
- **落码**：(a) `frame_splat.rs`——补齐七枚 `LAYER_*` 常量与 `SplatStation::{ALL, dispatch_case, from_layer}`；`SplatFrame` 增 `shadow_fallback_gate: bool` 显式承载 `FUN_6f737620(0,1,1/2)` 的 CTerrain 门（`[ctx+0x970]&0x80 ∧ visible_gate ∧ [ctx+0x970]&0x100`，`0x100`=偏好 `unitshadows`）；`submission()` 复用 `emission()` 单源站序与门控（`submission_from` 供 `frame3d::encode_impl` 一次扫描同源产出三字段），层 19/3/8/17/4/7 经 `iter_gate` 五门、层 21 单槽站直取 `[idx]` 不过 `iter_gate`（空槽/越界落 `SplatSkipReason::Inactive` 不镜像 OOB）。(b) `splat_draw.rs`——`SplatDeviceState::from_class` 以 `blend=fmt` 对齐 `FUN_6f704950(tex,state,fmt)`；补全六类生效态契约（class 4 `state=0x8` Lighting ON／class 0·1 `state=0x9` LEQUAL+Lighting OFF／class 2·3·5 `state=0xd` ALWAYS+Lighting OFF／全类 DepthMask OFF；class 0 影常量色走 `FUN_6f7261d0` `chain_edx×fog`、水上 `bit9|bit10` 走 `PerVertex` stride 4）。(c) `frame3d.rs`/`mod.rs`——单次扫描同源产出＋再导出七层常量（`mod.rs` CRLF 保持）。`case 16`（class 5）无专属帧层如实不造第 8 站。
- **验证**：`render_splat_w_e0300` **21/21**（新 2 测：全七站提交＋S2/S5/V6/V6b/V10 摘要对拍＋`DeviceState::fresh()` 八步差量门链＋站 19 裸槽跳过；`shadow_fallback_gate=false` 双站裁切＋全门关＋站 21 五类异常跳过）＋`render_frame3d` **13/13**（新 1 测：WARP 正常 `render_frame` 入口全七站提交＋影门裁切＋带/不带带 `read_frame` 逐位相同）＋`render_terrain_cliff_stategl` **4/4**＋lib `render::splat_draw` **4/4**（新六类×bit9 单测）＋`terrain_cliff_fallback` **4/4**＋同域 10 套件（w13 7／cliff_shadow 16／cliff_band 8／cliff_types 6／water 7／geoset 6／selection_circle 12／model_palette 5／team_shadow 8／battle_upres 24）全绿；`cargo check -p war3 --all-targets`／`--features render --all-targets` EXIT=0；`rustfmt --check` 6 件 0 hunk。全量未跑（多窗口令 2026-12-05）。
- **沿留/下一窗入口**：GPU 栅格化 pass 仍未开（采样 wrap/clamp、纹理单元模式、逐顶点色 GL 形、雾参数与 alpha test 等价四缺口登记原样）；站 19 前置 tick `FUN_6f7376b0`（e0300 J 节④）与站 21 强刷半边 `walk::force_refresh` 维持调用方边界；选圈生命周期／宿主建池／视域活值／帧宿主接线归各自窗口。零新 E-ID。任务记录＝`.zcode/plans/worldrender-splat-w4-20261208.md`。

### w44 第㉝轮（2026-12-08）＝SPLAT-EV2 纯取证：SPLAT-W4 沿留三面清账定谳（站 19 前置色刷／站 21 强刷调用方边界／GPU 栅格化 pass 四缺口静态全闭＋`FUN_6f7261d0` 重大勘误；零 REA job／零 `crates/`／零 War3.exe）

- **接手面**：清账 SPLAT-W4（w44 第㉜轮，`14feb542`）消费注记十八三项沿留——①站 19 前置 tick `FUN_6f7376b0`；②站 21 强刷半边 `walk::force_refresh` 调用方边界；③GPU 栅格化 pass 四缺口（消费注记十七①–⑤）静态可闭性评估；开工 HEAD=`14feb542`（收班前 HEAD=`5fe048a8` 仅对局/菜单线，本台账仍停 w44㉜，号位 w44㉝ 空闲）；REA 桥冷未预热，全程查库＋零桥 capstone 5.0.7＋`uc_emu32` 真字节执行台。
- **核心定谳（详 `docs/evidence/e0300.md` 增补十五）**：
  - ① **站 19 `FUN_6f7376b0` 与 `CTerrainUberSplats`（静态 A1–A8＋E1–E3）**：帧推进与渲染色刷严格分治——每帧世界更新 `FUN_6f368480`（2 站 `dt=5.0/[+0x238]`）→ `FUN_6f770670`（步 1 走查器 `FUN_6f7414b0` → 步 6 `FUN_6f742860`）→ `FUN_6f7426d0` → `FUN_6f73ec80`（门 `dt>1/256.0f`、`ticks=ftol_u32(dt*256)` 单次加同帧级联 `0→1→2`、过期释槽入空闲栈）；渲染站 19 `FUN_6f7378d0` → `FUN_6f7376b0`（17 条，唯一 E8 `0x6f7378ea`）逆序调 `FUN_6f7369f0`（131 条，唯一 E8 `0x6f7376c7`）纯三态色刷写 `FUN_6f73c7c0`（零脏位、不推时间不销槽）；`FUN_6f7290b0` 关键契约：`pauseTime<2^-22 ⇒ paused(+0x48)=1` 无限驻留态 1 至 `Finish` `FUN_6f73eb00` 冻结色入 `mid` 后平滑衰变；装饰静态 UberSplat `FUN_6f74de40` 不入管理器。
  - ② **站 21 强刷 `walk::force_refresh` 调用方边界（静态 B1–B6＋E4）**：双通道全镜像普查——`FUN_6f740f10` 恰 2 站（`0x6f7373e7` 单槽、`0x6f7414e9` 走查器；0 DWORD，精化 C 节首句）；`FUN_6f7373d0`（18 条，无分支无门无越界不清 bit3）恰 1 站 `FUN_6f76f190@0x6f76f198`；`FUN_6f76f190` 恰 1 站层 21 处理器 `0x6f363289`（门 `[esi+0x300]!=-1 ∧ [esi+0x2fc]!=0`）。实名定谳：`[CWorldFrameWar3+0x300]`＝**技能范围（AOE）目标指示圈（class 5）**（`FUN_6f36d700` 恰 2 站进入/退出，与建筑幽灵 `+0x2f8` `FUN_6f36d870` 互斥；`[+0x2fc]` 由视口进出虚槽 `FUN_6f3679a0`/`6f367a90` 置清；`FUN_6f368d60` 按光标 `z+10.0f` 追位），同时解释 `case 16 (class 5)` 无专属帧层。
  - ③ **GPU 栅格化 pass 四缺口前置评估（静态 C1–C5＋E5–E10）→ 消费注记十七①–⑤静态全闭，GPU pass 写码前置全解锁**：①采样 `FUN_6f73ca20` 非 class 4 `flags&0x3f=0x01`（`LINEAR/LINEAR` 无 mip）、class 4 `0x02`（`LINEAR/LINEAR_MIPMAP_NEAREST` 全 mip）、六类双轴 `GL_CLAMP_TO_EDGE`（`0x6fbc5e94` 检 `GL_EXT_texture_edge_clamp`），高 26 位栈残值在缓存键 `FUN_6f1964a0` 与上传体均被忽略；②纹理单元 `0x6fbedb08` 上电清 0，`FUN_6f704970` 写 unit 0 mode=1，unit 1 零引用，`FUN_6f0e5220` 为绑纹脏检查门，`FUN_6f0eb230` 恒 `GL_MODULATE`；③逐顶点色 `FUN_6f0f1370` 格式 `(0,3)`→`FUN_6f0f12f0` 设 `glColorPointer(4, UNSIGNED_BYTE, 0)` + `GL_COLOR_MATERIAL(FRONT_AND_BACK, AMBIENT_AND_DIFFUSE)`（`0x6f0ea9f0` 唯一站）＋逐顶点 BGRA→RGBA 洗牌（stride=4 或 stride=0 常量铺满）；④雾三正交通道：硬件 `GL_FOG`（`CWorldFrameWar3+0x334` `CFog`←`[TerrainZFog]`/w3i/`SetTerrainFogEx`→`FUN_6f0eac20`）、逐顶点 FOW `FUN_6f725d90`（`FUN_6f725e80` 减 64→`FUN_6f7231a0`→表 2/3 16/32bpp，已消费于 `terrain_fog_lut.rs`）、**重大勘误候选**：`FUN_6f7261d0@0x6f7261da` 为 `lea edx,[esi+0x48]`（非未定义链载 `edx`，E9 毒 `0xDEADBEEF` 证伪）且 `[CTerrain+0x2fc]` 唯一写方读 `[FogOfWar] ShadowImageColor`（语料 `0xaa000000`）；⑤alpha test `GL_GEQUAL(4×0x3b808081=0x3c808081)`，wgpu 片元 discard 等价。
- **验证**：`probe_e0300_splat_ev_static.py` **34/34 PASS**（`e0300-splat-ev-static.txt` 5,740 B，双跑同 sha256 `f339d77d…57c7`）＋`probe_e0300_splat_ev_emu.py` **17/17 PASS**（`e0300-splat-ev-emu.txt` 3,897 B，双跑同 sha256 `dd0685a1…15b2`）＋`evidence_index_format` **5/5**；全量未跑（纯取证窗零 `crates/`；多窗口令 2026-12-05）。
- **沿留/下一窗入口**：交付落码契约 S-EV2-1（UberSplat 管理器＋站 19 色刷）、S-EV2-2（站 21 AOE 圈强刷边界）、S-EV2-3（叠层 GPU 栅格化 pass＋采纳 `FUN_6f7261d0` 勘误）；动态 FOW/像素对照归可选他机配方（e0300 增补十五 F 节）。零新 E-ID。任务记录＝`.zcode/plans/worldrender-splat-ev-20261208.md`。

### w44 第㉞轮（2026-12-08）＝SPLAT-W5 纯消费写码：E-0300 增补十五落码契约 S-EV2-1/2/3 全消费（UberSplat 管理器＋站 19 色刷／站 21 强刷守门／Frame3d 叠层 GPU 栅格化 pass＋D.1 勘误采纳＋D.3 核修＋FOW 逐顶点查色；零新 REA job／零新 E-ID／零 War3.exe）

- **接手面与代跑**：消费第㉝轮交付的落码契约 S-EV2-1/2/3（详 `docs/evidence/e0300.md` 消费注记十九）；开工 HEAD=`3f9e7d0a`，班中对局线 R196–R199（INPUT/BLIGHT/TIMER/UANIM，`3b8a6eef`）先落（零文件面交集），本窗干净实取 w44 第㉞轮；原窗 2026-12-08 夜间停止，收班由并行协调窗按任务记录 `.zcode/plans/worldrender-splat-w5-20261208.md` 代跑（验证＝重搭 `git -c core.autocrlf=false archive 3b8a6eef` 快照树叠加本窗 18 件＋`testdata` 联接、独立缓存 `.local/splatw5-20261208/target` 实跑）。
- **落码**：
  - (a) **S-EV2-1**：新 `render/ubersplat_mgr.rs`——`UberSplatRecord`（0x50B 字段偏移对齐）＋`CTerrainUberSplats`：`advance(dt)` 消费 `FUN_6f7426d0`/`6f73ec80`（`dt>1/256.0f` 门、`ticks=ftol_u32(dt*256)` 单次加同帧级联 `0→1→2`、`|birthTime|<2^-22 ⇒ state=1`、`|pauseTime|<2^-22 ⇒ paused(+0x48)=1` 无限驻留、过期 remove 压空闲栈；`cvttss2si` 复用 `crate::math::cvtt` 单源）；`apply_station19_colors()` 消费 `FUN_6f7376b0`/`6f7369f0`（逆序纯色刷写 `[slot+0x48]`、零脏位、不推时间、不销槽）；`finish`/`reset` 消费 `FUN_6f73eb00`/`6f738df0`（birth 中途冻结当前插值色入 `mid` 重算 `delta1`）。对拍 E1–E3。
  - (b) **S-EV2-2**：`terrain_cliff_fallback/walk.rs` 新增 `force_refresh_station21` 结构化守门（仅层 21 `SplatStation::SingleSlot`〔class 5，`single_slot_enabled ∧ single_slot.is_some()`〕执行 `fill`、不检查 bit1/2/3、不清 bit3 脏位；其余六站结构化拒绝）＋登记 `[CWorldFrameWar3+0x300/+0x2fc/+0x2f8]` 实名边界与 `FUN_6f740f10` 恰 2 站精化（D.2，`vertex_fill.rs` 同步）。对拍 E4。
  - (c) **S-EV2-3**：**D.1 勘误采纳**（退役 `constant_color` 虚假 `chain_edx` 参数与 `SplatColorInputs.chain_edx`/`fog_color` 误名，正名 `shadow_image_color`＝`[FogOfWar]` 语料 `0xaa000000`，影常量色恒为 `magic_div_argb(slot_color, shadow_image_color)`，对拍 E9）；**D.3 核修**（`terrain_fog_lut.rs:38` `FOG_SCALE_16BPP` 缺位 `0x3e19_99a`→`0x3e19_999a`〔0.15f，`0x6fa4d4d8`〕，同步 `:362` 注记与 `tests/render_terrain_cliff_shadow.rs:179` 锚）；**FOW 逐顶点查色**（`FUN_6f725d90→6f725e80→6f7231a0` 落 `terrain_fog_lut.rs`：64.0f 偏置、`shr 31` 负格折叠、位 9 开关、`0xc0` 边界位、表 2/3 32bpp 与 16bpp ARGB4444 nibble 展开、越界 `0xff`，对拍 E8，直连 `ColorInputs::fog_at`）；**GPU pass**：新 `render/splat_pass.rs` 接入 `Frame3d`（`SplatFrame::gpu: Option<SplatGpuInputs>` 显式承载 `view_proj`/纹理映射/可选 `SceneFog`/场景灯，缺纹理结构化 `Frame3dError::SplatTextureMissing` 不白垫）：36B/顶点流（BGRA→RGBA 洗牌，E7）、`TriangleStrip` u16＋`FrontFace::Ccw`+`Face::Back`、`ClampToEdge` 双档采样（class 4 全 mip `Linear/Linear/Nearest` `lod_max=32.0`，余单层 `lod_max=0.0`，E5）、片元 `GL_MODULATE`（class 4 经 `GL_COLOR_MATERIAL(A&D)` 受 `select_lights_e0304` 场景灯）→硬件雾（复用 `SceneFog` 仅混 RGB，`GlFogSync` 对拍 E10）→`alpha < f32::from_bits(0x3c80_8081) discard`（E6b）→混合 `(SrcAlpha, OneMinusSrcAlpha, Add)`、全类 `DepthMask OFF`（class 0/1/4 `LEQUAL`，2/3/5 `ALWAYS`）；`RenderFrame.splats: None` 输出逐位不变，WARP `render_frame` 带叠层真像素双跑逐位相同。
- **被改旧行为**：`FOG_SCALE_16BPP` 位型修正（缺位抄错勘正，源据 `e0300-w44g-cliffskirt-probe.txt` L1354/L9263/L9346）；`SplatColorInputs` 字段更名（D.1，旧证原文不动）；`FrameOutcome` 新增 `splat_gpu_draws` 计数（`model_palette_e0260` 补锚 +1 行）。
- **验证**（快照树＋独立缓存 `CARGO_TARGET_DIR=.local/splatw5-20261208/target`＋`CARGO_NET_OFFLINE=true`；全量未跑——多窗口令 2026-12-05）：`render_splat_gpu_e0300` **5/5**（WARP 真像素，运行期零 `SKIP_ENV` 打印非适配器空转绿）、`render_splat_w_e0300` **21/21**、`render_frame3d` **13/13**、`render_terrain_cliff_stategl` **4/4**、`render_terrain_w13_e0300` **7/7**、`render_terrain_cliff_shadow` **16/16**、`selection_circle_e0264` **12/12**、`render_team_color_e0279` **19/19**（合计 **97/97**）＋波及锚 `model_palette_e0260` **5/5**；`cargo check -p war3 --features render --all-targets` EXIT=0＋出包组合 `--features "render fontraster win32"` EXIT=0；本窗 17 个触及 Rust 文件 `rustfmt --edition 2021 --check` 全过（`terrain_cliff_fallback.rs` 收班就地格式化 19+/6- 纯排版零行为）；`evidence_index_format` 对本窗 `EVIDENCE.md` BLOBFILE 实跑 **5/5** EXIT=0。
- **沿留/下一窗入口**：增补十五 §F 三项可选他机运行期配方（只登记不执行）；叠层带与水带（层 14）/第二模型带（层 11）进帧站序分拆（e0268 增补 B）；帧宿主 `world_entry`/`IdleTick` 每帧接线、`TerrainGrid`/w3e 活源桥接、视域矩形生产方、bin 两组合点 `splats: None`（既有非本窗缺口）。零新 E-ID。任务记录＝`.zcode/plans/worldrender-splat-w5-20261208.md`（验证节收班回填）。

### w44 第㉟轮（2026-12-09）＝PRE2-HOST-EV 纯取证：E-0326 未决② 证据半边闭合——对局单位模型 PRE2 挂载链/实例隔离/密度偏好生效边界（零 REA job／零 `crates/`／零 War3.exe）

- **接手面**：E-0326 未决②（角层与对局单位模型 `PRE2` 接入）的证据半边——发射器状态属主、多实体共享同 MDX 的实例隔离、帧更新驱动、密度偏好三值分立与进对局交接边界；交叉消费 E-0235（事实㉑㉙㉜㉟）/E-0336 创建漏斗/E-0272 刀二/E-0127/E-0175 E1+未决⑥/E-0289 事实⑤/本档增补一⑥⑦与消费注记三/四。开工 HEAD=`b72b05d7`（班中他窗对局/菜单线不动共享档，提交前重核）。
- **核心定谳（详 `docs/evidence/e0326.md` 增补二）**：
  - ① **doc 装载/更新链严格线性**：`FUN_6f12a3c0`（缺省名 `0x6fb66e34` 回退）→`FUN_6f128270`（缓存 `0x6fbc6af0`，miss→`FUN_6f81a5f0` 解析）→`FUN_6f12a370`→`FUN_6f1261d0`（门 `FUN_6f13dba0`）→已有支 `FUN_6f128140`（池 `0x6fbc6ab4`+vt `0x6f96175c`）→`FUN_6f1260c0` 全量编排／首装支 `FUN_6f128220`（池 `0x6fbc6b44`+vt `0x6f9617d0`）→`FUN_6f1264e0`（无 e790 带）；全链唯一调用者逐级字节钉死，10 外部调用站＋2 门内自引用闭环全表在档。
  - ② **实例隔离直证**：管理器（doc+0x18）只读承载解析记录带（PRE2 计数 `+0x4c14`/记录 `+0x4c18` 步 0x210）；渲染对象（每消费方一具，每次取档新分配）自持发射器 holder `+0xe4{cap,+4 count,+8 array}`——`FUN_6f13e0f0`（经 `e790` `add edx,0xe4` 直跳）按记录逐条重建（池 `0x6fbe3f7c/0x6fbe3f80`+ctor `FUN_6f19f500`）、`FUN_6f132190`（init_130d90 序末站）自管理器 holder 克隆＋`FUN_6f19f5c0` 几何四 dword 直拷；无 PRE2 模型=释放+三清零显式空支；计数失配=`FUN_6f135340` 保指针重建。
  - ③ **帧更新驱动**：渲染对象帧更新体 `FUN_6f12e900/12eb70`→`[+0x98]` ctx→`FUN_6f77c260`（`[+0x54]&0x80` 选路）→db20 跳表 8 项全案——**case5=`0x6f77dc56`=PRE2 分支**（KP2 八轨采样+R_z(+π/2)+`FUN_6f19f390` 三行为锚）；绘制走查带读同 holder（`+0xe8/+0xec`）。
  - ④ **偏好三值分立与交接边界（E-0175 未决⑥ 闭）**：`FUN_6f28c880` OK 差异对 `+0x248↔0x0b` 字节序列（暂存=控件 `+0x1f0`／已应用=`FUN_6f023ed0(0xb)`／全局=`0x6fb689ec`，差异才 `FUN_6f023310`）；触发链=OK 收尾 case3（`0x6f2969ee`→`0x6f2982c0`→`FUN_6f28c880` 唯一调用者）；批量点 `FUN_6f026df0` 唯一调用者 `0x6f028438`∈`FUN_6f0280e0`＝引擎初始化注册回调（`FUN_6f027e20` 内 `FUN_6f057210` 注册站，零直接调用者）——进对局 `FUN_6f38e650` 7 项不含 0xb＝全局值延续零重施加；RIBB 零消费复钉。
  - ⑤ **语料锚**：`units/` MDX 743 档普查（胜出档零读错）、**294/743 含 PRE2**；字段锚 `Units\Creeps\Archnathid\Archnathid.mdx`（胜出=War3x.mpq，200,355 B，sha256 `b895ba73…28e904`）6 条 PRE2 记录 171B 尾全值（BlizParticle05standdust 族 speed=100/rate=20/width=length=200/fm=0/tex=3 等）——对局单位模型自带 PRE2 直证。
  - ⑥ **勘误候选两笔**（归属窗核定）：E-0235 aq 事实㉙「case5=ATCH／PRE2 落 default」→case5=PRE2（跳表索引→地址映射本身正确，kind 语义标注错）；E-0175 E1「FUN_6f028c880」→`FUN_6f28c880`（0x6f028c880 未映射）。
- **验证**：`evidence/parsers/probe_e0326w_pre2_host.py`（sha256 `d47941e790ce3c3df1e70b1981c7bcbcae33436413a9a9fd00d3dfdad8b43077`）**167/167 PASS**，摘要 `evidence/summaries/e0326w-pre2-host.txt`（入库形 sha256 `cc454337…1ece2`；双跑 stdout 同哈希 `fefb621b…d6154c`）；`evidence_index_format` 登记后实跑（见任务记录）。零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读。
- **沿留/下一窗入口**：**E-0326 未决② 证据半边闭合**，接口表（每实体输入/每模型共享资源及寿命/已应用偏好输入/失配边界七面）交写码窗——`WorldModelsGpu::build` 接 PRE2＋`game_client` 施加站。新沿留：④ db20 kind 字节（节点 `+0xb0`）写站；⑤ 渲染对象销毁/池回收站与 init 克隆 vs 更新重建两写站时序；⑥ dt 生产方（`[ctx0+0x9c]+idx*0x8c+0x88` 写站）与 `FUN_6f05df90` 注册带体级；⑦ PRE2 纹理源精确施加站。零新 E-ID（增补二落 E-0326）。任务记录＝`.zcode/plans/worldrender-pre2-host-ev-20261209.md`。

### w44 第㊲轮（2026-12-09）＝PRE2-HOST-W 纯消费写码：对局世界模型每实体 PRE2 宿主＋已应用偏好落码（消费 e0326 增补二事实⑧–⑪/写码窗接口表×增补一⑥⑦；文件面＝`render/particle2_host.rs` 新＋`render/particle2.rs`＋`render/model3d/particles.rs`＋`render/world_scene.rs`＋`render/frame3d.rs`＋`render/mod.rs`＋`prefs/apply.rs`＋`bin/game_client/{cli,windowed,headless}.rs`＋tests 新一件/机械补六件；零 REA job／零 War3.exe）

- **接手面**：增补二接口表七面（每实体输入／每模型共享资源及寿命／已应用偏好输入／失配边界）落 `WorldModelsGpu::build`/`refresh_draws` 正常路径；开工 HEAD=`7ce894a4`（核对 `War3.exe` `487622DF…E5E0F2`／`Game.dll` `E04D1716…09D0C3A`）。
- **落码（详 `docs/evidence/e0326.md` 消费注记五）**：
  - ① **共享只读模板**：`Pre2Template`（记录模板＋`texture_id→TEXS` 解码贴图）按场景模型物化一次（`SceneModel::particles2`）；贴图失败＝1×1 白垫＋`tex_failed` 软记录（不声明绘制闭环，沿留⑦）。
  - ② **每实体 holder**：`WorldParticleHosts` 键＝稳定 `EntityId`（`Vec` 登记序＋`HashMap` 索引）；清单可见性/重排只更新归属；换模走 `rebuild_preserving_prefix`（`min(旧,新)` 前缀状态搬运）；无 PRE2＝清空支（`audit.cleared`，零发射器零绘制）；实体离场＝移除。
  - ③ **帧内发射**：`Frame3d` world models pass 内模型几何之后同深度缓冲发射（`Particle2Gpu::draw` 解绑 pass 生命周期以支持多宿主同 pass）；`FrameOutcome::world_particle_batches` 为观察面；生产帧未接线 dt ⇒ 恒 0。
  - ④ **已应用偏好**：`prefs::apply::ParticlesAppliedInput`（`NeverApplied`→`1.0f`／`Applied(v)`→`particles_scale`）＋入口 `--particles-applied <n>` 显式输入，`PARTICLES-PREF input=applied|never-applied` 分立打印；新建宿主继承已应用档（值延续，不重放事件）。
  - ⑤ **相机两矩阵分立（本窗修）**：初版把 `view_proj` 合成矩阵填入粒子 proj 槽＝双重变换；改为 `particles_camera{view,proj}`（`look_at_d3d_z_up`／`ndc_z_unit_range∘perspective_e0295`，与 `Model3dRenderer` 构造面同源）＋新增 `upload_particles()`。
- **验证（多窗期定向套件，全量未跑）**：新套件 `world_pre2_host_e0326` **8/8 PASS**（真档 Archnathid 六条字段对拍摘要／双实体共享模板三重隔离／重排与可见性不串／3→1→3 前缀保留／无 PRE2 清空／四档位型与继承／Booty Bay 生产构建 30 具宿主＋生产帧零批／显式向量到达像素）；同域回归 `menu_particles_e0326` 11/11、`particles_e0235` 7/7、`world_scene_e0281` 13/13、`render_frame3d` 4/4、`evidence_index_format` 5/5；`cargo check --lib --bin game_client` 零 error。
- **本窗新事实（非猜测）**：真档 PRE2 记录普遍带 KPEV 可见性轨，无 `SeqTime` 上下文时按绝对时刻采样为 0（Booty Bay 目标记录 0/100/250/500/1000/2000/4000ms 全 0）⇒ **真档连续发射须序列钟（＝生产时间源，沿留⑥ 未闭）**；本窗不接线、不以占位时刻冒充发射。
- **沿留**：④ kind 字节写站；⑤ 销毁/池回收与两写站时序；⑥ dt 生产方＋初始化批量相位＋序列钟接线（本窗新证其必要性）；⑦ 纹理精确施加站。效率面（非证据面）：每宿主自持管线/着色器，Booty Bay 实测 30 具可承受，全量地图规模随 dt 接线刀评估。零新 E-ID（消费注记五落 E-0326）。任务记录＝`.zcode/plans/worldrender-pre2-host-w-20261209.md`。

### w44 第㊳轮（2026-12-09）＝SPLAT-HEIGHT-EV 纯取证：角高三态裁定／mask 三路真字节向量／层容器 `+0x790` 装配链／世界帧定步门逐站定谳（零 REA job／零 `crates/`／零 War3.exe）

- **接手面**：增补十六 §D「z 三加成」表与 §F③④、E-0249 R3「写方候选」四条——交付两项可执行输入契约给「贴花宿主」写码窗：①`FUN_6f727a80(rec,7)` 的完整角高来源与缺席语义（含 `DAT_6fbede6c` 三态一次裁定）；②`CWorldFrameWar3::Update` 的 `[wf+0x38c]` 定步门每站门/输入/站序/视域重装时机与置清零来源（含虚表归属）。开工即核 `Game.dll` `e04d1716…0c3a`／`War3.exe` `487622df…e0f2`；派工基点 `7ce894a4`。
- **核心定谳（详 `docs/evidence/e0300.md` 增补十七）**：
  - ① **`DAT_6fbede6c` 三态**：`.data`（`va=0x6fb59000`/`vsz=0xa163c`/`rawsz=0x5f000`）节内偏移 `0x94e6c ≥ rawsz` ⇒ **未初始化区，文件不承载，装载器清 0**；增补十六 §D 首行的 `2.5791919e-4` 是**取址口径错位**——`raw+delta=0xbec66c` 落在 `.reloc` 原始数据（4 字节 `0x39873954`），**作废**；`.CRT$XCU` thunk `FUN_6f017bb0`＝`movss 128.0`／`mulss −2.0`／`movss [cell]` ⇒ `0xc3800000`＝**`−256.0`**（执行台三态实测：thunk 前 `0.0`、后 `−256.0`）。全镜像 11 处 dword 引用＝**1 写（`0x6f017bc0`）＋10 读**（`0x6f70c7fe`subss／`0x6f71c893`movss／`0x6f71fbe2`／`0x6f725b62`／`0x6f725b6e`／`0x6f727a1d`／`0x6f7293cc`／`0x6f738bc0`／`0x6f73f728`／`0x6f742216` 皆 addss）；**E-0249 R3 四「写方候选」全勘为读站**。合同：常数项 `= (byte10&0xf)*128.0 + (−256.0)`，与 nibble 项**同属 `mask&1` 一路**（`mask&1==0` 整项不参与）；产品 `CONST_LAYER_ADDENDUM = -256.0` 正确不改。
  - ② **mask 三路执行台向量**：未初始化域 nibble `1/9/15 ⇒ mask1=+128/+1152/+1920`、`mask0` 恒 0；运行期域（cell=−256）`mask1=−256.0`／`mask0=mask2=mask4=0.0` ⇒ **常数项只在 bit0 路生效**；`mask4` 容器五态 `NULL/…+0x1c=0/计数 0/1 活跃层(值 1.0)/层界外 = 0/0/0/+1.0/0`；`mask7` 三路合成 `=−255.0`；`FUN_6f725d00` 层采样 `(0,0)=10/(2,2)=18/(1,2)=17`、越界 0。
  - ③ **层容器 `[terrain+0x790]` 三面闭合**：惰建 `FUN_6f725ca0`（8 站 `0x6f72f7d6/6f76da7a/6f76e92d/6f76f209/6f76fa9b/6f76fb49/6f76fb79/6f76fb9d`，`new(0x120)`＋ctor，源串 `0x6fa58b58`）→ ctor `FUN_6f70c9b0`（唯一调用 `0x6f725ccf`，`+0..+0x2c` 除 `[+0x18]=host` 外全清）→ 注册表 `[+0x20..0x2c]`（容量/计数/数据/步，条目 **8B＝{key,fn}**）＋注册 API `FUN_6f736200`（查重 `FUN_6f722aa0`），唯一注册面 `FUN_6f76da70` 四键 `0x63726174/0x72697070/0x6d767776/0x72616e64`（内存字节序 `tarc/ppir/vwvm/dnar`）配 `0x6f7707d0/0x6f770dd0/0x6f770920/0x6f770c20`；清理 `FUN_6f721020`＝`[+0x78c]` 与 `[+0x790]` 各 dtor（`FUN_6f744ea0`／`FUN_6f7100f0`）＋`0x6f1205ce` free＋清 0 ⇒ 容器随 `CTerrain` 生死不跨图。分类门 `FUN_6f72e140`（`格码≠4 ⇒ 返 1`，非 0 即 `FUN_6f727660` 立即返 0）／采样 `FUN_6f727660`（0x78 步层条目、`[+4]≠0` 才叠 `FUN_6f725d00`）。
  - ④ **帧门逐站定谳（修正增补十六 A 的「门内清」措辞）**：`0x6f3687f8 cmp [esi+0x38c],0` → `0x6f368814 je 0x6f36883c` **一次跳过「视域重装＋站1」整段**；站1 `0x6f368837` 的 `dt=0x40a00000=5.0f` 字面量（`0x6f36882a`）；汇合点 `0x6f36883c` 后 `0x6f368841 cmp [esi+0x330],0` → `0x6f36884c call 0x6f368e90`（体内 `0x6f369123` 落 `[+0x38c]=0`，另有内层分支未闭合）⇒ **门清站在门关时同样执行，其前置是 `[wf+0x330]` 而非 `[wf+0x38c]`**；站2 `0x6f368892` **无条件**，`dt=[wf+0x238]`（`0x6f368878`），前有 `0x6f368859` 视域重装（无条件）与 `0x6f368873 call 0x6f184f00`；`[wf+0x18c..0x194]` 的 12B 拷贝在门读之后、`je` 之前＝无条件。置位两源：乙 `FUN_6f3a7300@0x6f3a737e`（2 站 `0x6f3a06f4/0x6f3a73e7`，分派体 `FUN_6f3a0660` 在虚表 `0x6f993ba4` 第 3 槽，RTTI=`.?AVCReplayPanel@@`）；甲 `FUN_6f392270@0x6f39227c` **零 E8/E9、零 dword 引用 ⇒ 未接线，不得当第三来源**。同偏移普查 46 处，窗内仅 4 处（`0x6f35f35d(0)/0x6f369123(0)/0x6f39227c(1)/0x6f3a737e(1)`）。`[wf+0x23c]` 分治钉沿用。
  - ⑤ **真档真命（DotA v6.83d，129×129）**：16641 角逐角 `mask=0` 对 `h14*0.25−2048` **零反例**；`tile[11314]`(r87,c91,`sa=0x2145/h14=8517/b10=25 nib=9/rec[0xc]=0xf2`) ⇒ 字符 **`'S'`**、kind 2、S 子型 **`−1`**、`FUN_6f726f10` 加成 **0.0**（`rec[3]&2` 置位而加成为零的真档反例）；未初始化域 `81.25/1233.25/1233.25`、运行期域 `81.25/977.25/977.25`（mask0/1/7）。角型九向量（运行期域）：`R=+64`、`S0=+32`、`S1=+96`、`S−1=0`、`H`（第三参 0）`=0`、`A/B/L/!` `=0`；全图字符 `A15841 L274 R187 S40 B69 H215 !15`。
- **产品原语适用面（`render/terrain_normal.rs`，只读）**：可复用 `full_z_at`／`CONST_LAYER_ADDENDUM`（经 §A 裁定正确）／`cliff_corner_addendum`／`corner_s_type`；限制三条——`full_z_at` 把 bit0 恒置（对拍 `mask=0` 须走无加成分支，不能调后再减项）、bit2 只覆盖空集形态（非空容器可非 0）、层条目生产方静态未定（判空须运行期读 `[ctx+0x790]+4/+0x1c`）。
- **验证**：`evidence/parsers/probe_e0300_splat_height_ev.py`（五部分 38 项断言）**38/38 PASS**，摘要 `evidence/summaries/e0300-splat-height-ev.txt` 7,607 B，`--write` 与 `--check` 逐字节同、双跑 stdout 同 sha256 `a47a0bc745045f5ee8d00e1dd4848c69937ef1197867ee4dbde81c019e8f2d48`；`cargo test -p war3 --test evidence_index_format --test render_splat_w_e0300` 见任务记录；全量未跑（纯取证窗零 `crates/`；多窗口令 2026-12-05）。零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读。
- **沿留/下一窗入口**：**写码窗接 bin 两组合点 `splats: None`**——帧宿主 `dt_world`（5.0f 定步支）/`dt_idle`（`[wf+0x238]`）＋视域矩形＋`TerrainGrid`（`x_min/y_min`＝w3e 头两 f32）＋`TerrainCorner.height`＝`FUN_6f727a80(rec,7)`（bit0 常数取 `−256.0`、bit2 只按空集形态）。新沿留七项：①层条目生产方（`FUN_6f712c50/6f712cb0/6f71d390/6f73df20` 族）在基线四图上恒空；②`FUN_6f725e80` 分类体数据依赖未转录；③甲站零引用；④`H` 角第三参非 0 档未被调用；⑤`FUN_6f368e90` 内层分支未闭合；⑥四键 4CC 语义与其函数体职责未转录；⑦真档记录仍为打包模型非装载器直出字节。零新 E-ID（增补十七落 E-0300）。任务记录＝`.zcode/plans/worldrender-splat-height-ev-20261209.md`。

### w44 第㊴轮（2026-12-09）＝SPLAT-HEIGHT-EV2 纯取证：增补十七未决清单可静态项清账——②`FUN_6f725e80` 分类体数据依赖全转录／⑥四 4CC 键＝`CTerrainDeformation` 形变类型表／⑤`FUN_6f368e90` 门段闭合／⑦记录字节==装载器字节四图逐字节／③站甲零引用复核（零 REA job／零 `crates/`／零 War3.exe）

- **接手面**：增补十七 §F 未决清单可静态项②③⑤⑥⑦；查库命中即引用——⑥=E-0314 Q3（`CTerrainDeformation`＋形变类型表＋四高度函数）、⑦=E-0298/E-0249 装载器面、②=增补六 P（`FUN_6f725e80`＝逐点地面类型查询）＋增补十五 4b（迷雾链）；开工即核 `Game.dll` `e04d1716…0c3a`；派工基点 `50d1b728`。REA 桥冷零 job，全程零桥（capstone＋`uc_emu32`＋合成流真装载器台架）。
- **核心定谳（详 `docs/evidence/e0300.md` 增补十八）**：
  - ② **分类体数据依赖全转录**：`FUN_6f725e80`＝坐标减 64.0f→`FUN_6f7231a0` 角键（原点 `[+0xc8/+0xc4]`、1/128、+0.5、65536.0 魔数就近偶取整）→÷(W+1) 行列→边界＝`[+0x21e0]≠0 ∧ rec[0xc]&0xc0`→位 9 门 `FUN_6f742ac0`→`AL=[+0x9c4]` 格值；`FUN_6f725e50`＝`<0x40⇒4`、`>0xc0⇒1`；分类门 `FUN_6f72e140`＝界外⇒1、类≠4⇒1。**勘误候选：增补十七 §F②「+0x100/+0x104 块表」不在本链**（六体位移命中 0；块表属增补十六 §B5）。写方普查：`[+0x21e0]` 6 站（ctor 置 1/setter `FUN_6f73d8b0`）、`[+0x9c4]` 直接写仅 ctor 清 0（非零分配方沿留）、位 9 写方＝`FogMaskEnable`→`FUN_6f76f4a0`（or/and 0x200）9 站。执行台 4032 例决策表穷举＋四图分类普查对拍模型零不符。
  - ⑥ **四 4CC 键对账定谳**：`[terrain+0x790]`＝`CTerrainDeformation`（E-0314 Q3 先名；增补十七「层容器」正名归其档），四键 `tarc/ppir/vwvm/dnar`（内存字节序）＝FourCC 大端 `crat/ripp/mvwv/rand`（同一键两种写法）＝**形变类型表**（crater/ripple/wave/random）；四建体各嵌本类键→放置 helper→`FUN_6f73f7a0` 以 `[条目+0x30]` 间接调用（call eax）⇒ 四体职责＝单点位移高度。求和站 `FUN_6f727660` 多条目向量闭合 **E-0314 U-W2**（顺序 f32 累加：(2^24,1,1)=2^24、(1,1,2^24)=2^24+2；失活跳过；门关恒 0）；E-0314 在档 emu 探针 `--check` 复跑 190/190 ALL-MATCH（摘要 sha256 同档载）。
  - ⑤ **`FUN_6f368e90` 门段闭合（勘误候选对增补十七 §F⑤）**：`0x6f369044 cmp [esi+0x38c]` 与 `0x6f3690f3 je` 之间 24 条全为局部 mov 不改标志⇒「内层分支」不存在，`0x6f369123` 门开即**无条件**清 0；`[ebp-0x6c/-0x68]` 是门开支上下文字段（je 之后），`FUN_6f02f3f0`＝枚举器（4 栈参包装→`FUN_6f042110`，实参 ecx=`&[wf+0x1d4]`/edx=0x4fd0000/回调 `0x6f36f4c0`＝单位重同步），返回值无人读；`[wf+0x330]` 带内普查＝ctor 置 1＋`FUN_6f368480` 两读（另三 lea 宿主＝CGameUI::ShowInterface 同偏移异对象）⇒ `FUN_6f368e90` 每帧必调；中段起跑五景真字节实证（调用次数/清零/实参与枚举器返回值无关）。
  - ⑦ **记录字节==装载器字节（静态半边闭合）**：合成流上执行真 `FUN_6f733490`（149 条钉；替身仅分配器三转跳＋`FUN_6f7299e0`），四图主循环快照 vs 打包模型**逐字节全等**；**勘误候选两处**（旧式差异恰字节 8 与 12 各 n）——rec[8] 真式＝`0xE0|(flag&0xF)` 再钳制（模板 0xEF 低半字节 xor 自逆，非 `0xEF^`）；rec[0xc] 无 0xF0 基底（0xF0 是模板 dword 残迹，byte10 落位即覆盖）。尾站 `FUN_6f73cd30` 改写⊆{13,16..26}、byte13 写站宿主＝`FUN_6f72d1d0`（主循环阶段零改写）；DotA `tile[11314]` 装载器真记录读数与增补十七 §C3/C5 一致（rec[0xc]=0x02/mask1=977.25）。运行期半边（真机装载时序）仍归他机。
  - ③ **站甲 `0x6f392270` 零引用复核维持**：相对形（任意位 rel32，快扫=朴素双核一致）＋绝对形（dword==VA 与 RVA 形）两通道 0 命中；阳性对照四例全检出；孪生写对普查（ecx/esi 两编形）世界帧带内各恰 1（甲 0x6f39227c/乙 0x6f3a737e），带外命中＝他类同偏移。
- **验证**：`evidence/parsers/probe_e0300_splat_height_ev2.py`（五部分 52 项）**52/52 PASS**，摘要 `evidence/summaries/e0300-splat-height-ev2.txt` 19,129 B，`--write`/`--check` 逐字节同、双跑 stdout 同 sha256 `63f90680c96bc7e04bda45222667dd02cf555ad15b4aff3afd3e5ec85d218608`；台架 `e0300_shev2_rig.py`＋模型 `e0300_shev2_models.py` 入库；`cargo test -p war3 --test evidence_index_format` 见任务记录；全量未跑（纯取证窗零 `crates/`；多窗口令 2026-12-05）。零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读。
- **沿留/下一窗入口**：勘误候选五处待归属窗裁定（增补十六 §D rec[8]/rec[0xc] 两式；增补十七 §F② 块表、§F⑤ 内层分支、§B-3「层容器」正名）；写码窗消费点＝`TerrainCorner` 装载路径若直接产记录字节须按 rec[8]=`0xE0|(flag&0xF)`/rec[0xc] 无 0xF0 修（现产品 `mapload/w3e.rs` 语义层不受影响——它透出原始字段不做位拼装）；新沿留＝rec[8] 钳制上限 `[+0xf0]` 运行期写方（E-0314 U-1）、byte13 位语义（E-0298/E-0314）、`[+0x9c4]` 非零分配方、v<11 路径 `FUN_6f7438d0`、`FUN_6f368e00`。零新 E-ID（增补十八落 E-0300）。任务记录＝`.zcode/plans/worldrender-splat-height-ev2-20261209.md`。

### w44 第㊿轮（2026-12-09）＝E0300-ERRATA-W 勘误裁定：增补十八 §F7 五处勘误候选归属裁定并内联落标记——rec[8] 式部分成立／rec[0xc] 式成立／§F② 块表不在分类链成立／§F⑤ 内层分支不存在成立／§B-3「层容器」正名成立；候选自身举例勘误一处＋候选外附带四处同批标记（零 REA job／零 `crates/`／零 War3.exe）

- **接手面**：增补十八 §F7 与本台账第㊴轮「沿留」行所列五处勘误候选（EV2 窗只列不改，本窗为 E-0300 归属裁定窗）。开工即核 `Game.dll` `e04d1716…0c3a`／`War3.exe` `487622df…e0f2`；开工 HEAD `b2c393d7`（任务书示号 `4207e519` 后已落 AUDIO-EV2／HUD-EV10／MENU-E0287-EV2 三提交）；全库 `E0300-ERRATA` 零命中＝五处均未被落盘（「命中即停」未触发）。号位：开工实读台账末节＝㊴，任务书指定认领号㊿照取（先落保号，提交前重读末节核定）。
- **裁定纪律**：逐条对拍原始证据、成立才改。通道一＝在档探针 `--check` 只读复跑（EV2／HEIGHT-EV 逐字节同、HOST-EV 67/67、E-0314 190/190 ALL-MATCH）＋在档摘要行；通道二＝本窗自写只读脚本直读 `Game.dll` 字节（capstone 线性反汇编＋裸字节搜，置 `.local/e0300-errata/` 不入仓）。`evidence/raw/` 无本五处对应 raw（增补十六～十八皆零桥窗）。标记形＝原句处「勘误（E0300-ERRATA，w44㊿）」内联改述＋原读法括注保留。
- **裁定清单（逐条成立／不成立）**：
  1. **rec[8] 式——部分成立**。增补十六 §D 表 `+8` 行原句「低半字节＝`flag_byte & 0xf`（`>= [+0xf0]` 清 0）」本身无误、缺高半字节：真式＝高半字节恒 `0xE`、低半字节 `flag&0xF`，再钳制（模板 `FUN_6f72b110@0x6f72b13b`＋tile 体 `FUN_6f743820@0x6f743874..0x6f74387e` xor 自逆＋主循环 `0x6f73362c..0x6f733640`）。「`0xEF^(flag&0xF)`」旧式不在表字面，实存于增补十六探针 L591 与增补十七探针 L488/L500——候选对该两处成立。连带：增补十六 §F①「真档 `flag&0xf ∈ [7,15]`」＝旧式取反值域（真域四图 BootyBay/LostTemple/GnollWood/DotA＝`[0,5]/[0,8]/[0,5]/[0,7]`，均小于 tileset 数 6/9/6/9，钳制恒不触发）。
  2. **rec[0xc] 式——成立**。无 0xF0 基底：0xF0 是模板 `dword [rec+0xa]=0xF0` 的首字节，byte10 直写 `[rec+0xa]` 即覆盖；rec[0xc] 初值 0、仅五位或。连带：增补十六 §E 样本与增补十七 §C3 的 `rec3`／`rec[0xc]=0xf2` → 装载器真记录 `0x02`（DotA `tile[11314]`）。
  3. **§F②「+0x100/+0x104 块表」——成立**（`+0x21e0` 部分维持）。六体分类链位移命中 0（两通道），阳性对照 `FUN_6f721b70`／`FUN_6f721cd0` 两通道皆命中；全图分类普查已由增补十八 §A 补齐。
  4. **§F⑤「内层分支」——成立**。`cmp…je` 间 24 条全局部 mov，门开支至 `0x6f369123` 无条件跳转、枚举器返回值无人读 ⇒ 门开即无条件清 0；增补十七 §D 同句同标。
  5. **§B-3「层容器」正名——成立**。＝地形形变管理器（E-0314 Q3 先名；`CTerrainDeformation` 称呼沿 E-0314 增补一）；附注 RTTI 字面 `.?AUTerrainDeformation@@` 无 C 前缀、且是条目数组分配标签。连带：表下注与 §F⑥ 指针（四键＝形变类型表）。
  - **对候选自身**：增补十八 §D 候选 1 举例「DotA tile0：真 `0xE0`／旧 `0xEF`」数值不成立（`tile[0]` flag＝`0x03`，真 `0xE3`／旧 `0xEC`），公式不变——已就地标记。
  - **候选外附带（标签「附带勘误」）**：增补十七 §B-3 三处手写条数（`FUN_6f725ca0` 38→28、ctor `FUN_6f70c9b0` 28→18、`FUN_6f76da70` 8→24；两通道）；增补十六 §A 站甲「零 E8 调用者＝vt 派发」不成立（三形全镜像零引用）。
  - **计**：成立 4 条、部分成立 1 条（候选 1 对增补十六表字面的指认）、全盘不成立 0 条。
- **产品影响与消费口径**：零码面——产品 `render/terrain_geoset_source.rs::corner_tile_byte`＝`0xe0 | nib`＋钳制、`mapload/w3e.rs` 语义层无 0xF0 基底，均已是真式（本窗只读核对）；两支在档探针的旧式打包模型冻结不改（`--check` 须持续逐字节同），仅差 rec[8]／rec[0xc] 两字节。写码窗若直接产 28B 记录字节，以增补十八 §D 真式为准。
- **验证**：四支在档探针 `--check` 只读复跑全绿（EV2／HEIGHT-EV 逐字节同、HOST-EV 67/67 sha256 `b1b8ca3e…1a86`、E-0314 190/190 ALL-MATCH）；`evidence_index_format` 实跑读数见任务记录；全量未跑（纯文档窗零 `crates/`；多窗口令 2026-12-05）。零 REA job、零新探针文件入库、零 War3.exe 启动/attach、零运行期探针、零视觉判读。
- **沿留/下一窗入口**：增补十八 §F6 六项不变；增补十六 §D 表其余行与增补十七其余读数未逐项复核（不在本裁定范围）。任务记录＝`.zcode/plans/worldrender-e0300-errata-20261209.md`。
### w44 第51轮（2026-12-09）＝SPLAT-DEFER-EV 纯取证：增补十八 §F6 新沿留可静态项清账——①`FUN_6f7438d0` v<11 tile 装载路径五版本档 loader 向量／②`FUN_6f368e00`（`[wf+0x330]` 第二读者）全函数转录与语义／③`[+0xf0]` 钳制上限写方＋E-0314 U-1 装载链静态半边／④byte13 位图与缺口腔证（零 REA job／零 `crates/`／零 War3.exe）

- **接手面**：增补十八 §F6 六项沿留中可静态四件（`[+0x9c4]` 非零分配方与真机装载时序两项维持归他机）；查库命中即引用——①=E-0212 刀15（Ghidra 伪码在库，本窗指令级复核＋补向量）、③=E-0252 事实①（`FUN_6f73d020` 编排体摘要级）＋E-0314 U-1/U-2、④=E-0314 Q1（byte12 旗域）＋E-0300 行 2322（`FUN_6f72d1d0` 缓存读法）；②=零在档（体级首录）。开工即核 `Game.dll` `e04d1716…0c3a`／`War3.exe` `487622df…e0f2`；开工 HEAD `3750d922`。REA 桥冷零 job（驱动未运行，未预热），全程零桥（capstone＋`uc_emu32`＋增补十八 Loader 台架零改动复用）。
- **核心定谳（详 `docs/evidence/e0300.md` 增补十九）**：
  - ① **v<11 tile 读体**：143 条全函数；逐版本流步长定谳 v3=23/v4=27/v5..7=31/v8..9=21/v10=13（E-0212「旧版 stride UNPROVEN」闭合）；flag 字段版本形（v<10 u32 低字节／v≥10 u8）；v∈[4,10) rec[0xc]＝读 4B 取低 word（byte13 可非 0＝流值保留）、v10 直读 word；行号 f32 仅 v5..7；byte8 真式跨版本一致（xor 自逆）。执行台：合成 v3/v5/v8/v10 四档真装载器 28B 逐字段对独立模型零不符＋钳制全谱 nibble 0..15 过＋`[+0xf0]==n_ts`。
  - ② **`FUN_6f368e00`**：19 条＝`[wf+0x644]/[+0x648]` 单位引用数组遍历、逐项 `call [[elem]+0x104]`、edx 透传、无返回值、调用站恰 1（`0x6f3688ca`）。容器生命周期（ctor 清零/析构/插入站恰 4＝`FUN_6f2207a0`/装载期清空 `FUN_6f36cf50`）；槽 65 目标全镜像唯一（CUnit 主 vt `0x6fa4a704+0x104`＝`FUN_6f67fa20`，CHD 基类数组空）；`FUN_6f67fa20`＝可见性门→包围盒→色乘→`or [unit+0x2c]`→递归子模型。语义＝对局单位每帧事件刷新虚调用站（与 `FUN_6f368e90` 配对：⑩装载期重同步／⑮逐单位刷新，同门均每帧必调）。执行台四景（空/序/截断/可见性门）。
  - ③ **`[+0xf0]` 写方**：双通道普查互证（地形带 disp==0xF0 mov 21＝读 16＋写 5；全 .text 裸 disp32 1,444 处逐个解码同集）；写形 5 站＝ctor 清 0／表拆清 0／setter（三形零引用）／异对象两处（0x150B 单例、CWorldObjects ctor）；**非零写方＝经 `[+0xec]` 数组头位移 4 间接写**（普查盲区机理）；装载链两支＝自定义旗=1 流 id 数（含无效空条目）／旗=0 字母路径 `Terrain.slk` 行数（字母计数 18 谱钉值，'L'=6/'I'=9/'W'=6 与基线图头对合）；重建后角点重映射环两体。E-0314 U-1 对账：权重表唯一填充站＝ctor→`FUN_6f72f580`（18 条、value=id、weight=`FUN_6f701fb0` 查 `[TerrainCellRarity]`/`%02d`）；生效 `UI\WorldEditData.txt` 18 键值钉（Σ=570）；非 WorldEdit 模式档不装载 ⇒ weight 恒 0（运行期取值语义带界沿留）。U-2 补证＝`[0x6fbed448]` 为直接 cmp 读。
  - ④ **byte13 位图**：十写站五宿主——bit0=0x100 可建造＋bit1=0x200 判定缓存（`FUN_6f719fa0`：DB buildable＋邻格复核；装载旗≠0 只算不写）；bit2=0x400＋bit3=0x800 cliff 判定缓存值/有效位（`FUN_6f72d1d0`，与 E-0300 既档对合）；bit7=0x8000 笔刷去重（`FUN_6f714e20`）；**bit4/5/6 零写站**（缺口腔证：word `[reg+0xc]` 全集 26 站立即数形全落 byte12、寄存器形宿主非角记录带、非栈帧 `[reg+0xd]` 写站 0）。对账：E-0314 旗域全落 byte12 互补不冲突；E-0298 无高字节条目＝缺口由本面补齐；byte12 两版不同源（v11 五位或恒 0／v4..v10 流 word 直读）。
- **验证**：`evidence/parsers/probe_e0300_splat_defer_ev.py`＋`_cd.py`（四部分 120 项断言）**120/120 PASS**，摘要 `evidence/summaries/e0300-splat-defer-ev.txt` 14,277 B，`--write`/`--check` 逐字节同、双跑 stdout 同 sha256 `eae15f954e78bb3fdad416ed1f7a04b516e71af052e29e923883639c51661805`；在档台架零改动复用；`evidence_index_format` 隔离树实跑读数见任务记录；全量未跑（纯取证窗零 `crates/`；多窗口令 2026-12-05）。零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读。
- **沿留/下一窗入口**：`[+0x9c4]` 非零分配方与真机装载时序（归他机）；`FUN_6f72e430/6f72e320` 邻格复核两体、`FUN_6f74a860`（0x150B 单例 ctor）、E-0314 U-1 运行期取值语义（weight 恒 0）沿留；落码契约 SD-EV-1..3 交写码窗（v<11 步长转录／byte13 位图消费／钳制上界注释补注，均为前置面）。零新 E-ID（增补十九落 E-0300）。任务记录＝`.zcode/plans/worldrender-splat-defer-ev-20261209.md`。

### w44 第52轮（2026-12-09）＝PRE2-RES-EV 纯取证：E-0326 消费注记五沿留④⑤⑥⑦静态/执行台清账——④kind 字节写站与值映射全链／⑤生命周期两写站时序＋销毁池回收链／⑥dt 生产方三带写环＋EvtSched 事件槽体级语义／⑦纹理精确施加站＋任务书两站勘正（零 REA job／零 `crates/`／零 War3.exe）

- **接手面**：`docs/evidence/e0326.md` 消费注记五（PRE2-HOST-W）沿留四件静态清账。开工实读台账末节＝第51轮，本窗认领第52轮（先落保号；提交前重读末节核定）。开工 HEAD=`2ba847be`；班中 `063c7af4`（菜单线 CHAT-HIST2-W R157）先落，共享档零冲突。REA 桥冷零 job（驱动未运行、队列 8 件他窗探针，未预热不投），全程零桥。
- **核心定谳（详 `docs/evidence/e0326.md` 增补三）**：
  - ④ **kind 字节（节点 `+0xb0`）**：写站＝基类 ctor `FUN_6f781fb0` 寄存器形 `mov [esi+0xb0],al`@`0x6f781fc1`（上窗「零直写」普查＝假阴性机理）；值映射链＝标签分派器 `FUN_6f81b330`→九标签读体（doc 向量基全钉，PRE2 `+0x4c10` 步 0x210）→`FUN_6f774c20` 组 HANIM 源九计数结构→工厂 `FUN_6f7855c0` 八数组构造器（析构/ctor/步长三 push 全表）→七子类 ctor `push N`。**HELP=0/LITE=1/ATCH=2/BONE=3/PREM=4/PRE2=5/RIBB=6/EVTS=7**；勘误候选一＝增补二事实⑩「case2=LITE」（实为 case2=ATCH、case1=LITE）。
  - ⑤ **生命周期**：`+0x94` bit0x10＝复杂体旗（基构造器实参承载，复杂 ctor 恒传 0x10/简单首装传 0）；主对象 W1（`1261d0` 分类器 `1292e0` 选复杂池 A＋全量编排 `1260c0`〔含 e790→13e0f0，唯一站 `0x6f126113`〕/简单池 B＋轻装 `1264e0`）vs 派生克隆 W2（每取档 `12a3c0`→`12a5c0`→`130d90` init：首站动画对象克隆 `785b30`〔`CAnimComplex_` ctor `push 0x80`＝dt 写带门〕、末站 `132190` 克隆 PRE2 holder）；销毁＝vt[0] `1307b0`（发射器逐项 `199dd0`+`199af0` 回收入池空闲带、旗 `+0x194|=0x100`；RIBB/PREM 带逐项；基类 `130660`）→vt[1] 池释放 `04d1f0`；勘误候选二＝增补二事实⑧「已有/首装支」（实为复杂/简单模型分叉）。时序分工＝先 W1 后 W2、主对象重刷新不回写派生克隆。
  - ⑥ **dt 生产方**＝`FUN_6f77a1e0`（CAnim::Update）：每帧写满 PRE2 `[+0x9c]` 步 0x8c dt@+0x88／PREM `[+0x94]` 步 0x80 dt@+0x7c／RIBB `[+0xa4]` 步 0x74 dt@+0x70 三带全部槽（case5 读带同源）；公式＝`dt=(now−[+0x4c])×[0x6fb6a7a0]`（now=`[0x6fbdabe4]`）、旗 bit5→0、bit3 步门、写带门旗 0x80（`CAnimComplex_` ctor 独占）内 ×0.001f；仅复杂渲染对象更新（`12ee90` 门 `[ro+0x94]&0x10`）。**`FUN_6f05df90` 体级＝事件槽订阅**（b360：edx=事件号、f32=排序键非周期；执行器 ae90 逐订阅者调用；启动 `fca0` 一次性派槽 7→运行 `0x6f0280e0`〔偏好批量 `026df0`@`0x6f028438`〕；完成泵 `fb10` 槽3→态2→槽4 清理 `0x6f027700`；调度线程体 `6f05f710`）——勘误候选三＝E-0180 事实⑤＋E-0313 EV6 §B「1000.0f 周期回调」（实为事件订阅排序键）；批量点＝调度线程启动事件一次性（增补二事实⑪结论维持且字节化）。序列钟必要性复验维持（KP2 采样=序列带区间时间，`77d350` 尾段字节钉）。
  - ⑦ **纹理精确施加站**：真站＝`0x6f13e3c6` `FUN_6f197450`（名→纹理装载器）→`0x6f13e427` `FUN_6f19efc0`（发射器绑定：`[+0x18c]` 纹理引用＋24B 渲染态 `[+0x16c]`）；源＝`[doc+0x12f4]` TEXS 带（条目步 0x10c、名@+4 起、旗@+0x108 bit0/1→装载旗）；texture_id=`[record+0x204]`；**replaceable_id `[record+0x210]` 安装体零读**（42 项读集负结论）；任务书⑦两站勘正＝`19ef80`/`1a1310` 实为生命段颜色/时间 setter 非纹理站；勘误候选四＝E-0252 事实④分类器 1/3 互换（真式：无`.`→3/`.tga`→0/`.blp`→1/其他→3）；失败返 0 且安装体无空判（可达性归 `6f0e37e0` 缺档行为＝沿留带界）。
- **验证**：`evidence/parsers/probe_e0326x_pre2_res.py` **272/272 PASS**，摘要 `evidence/summaries/e0326x-pre2-res.txt`（13,774 B，sha256 `5b9d5176c413f5dfd42ebabe278840a818dc00430b47f0c621d4e11774a6ff97`，`--write`/`--check` 逐字节同、双跑 stdout 同哈希）；`evidence_index_format` 隔离树实跑读数见任务记录；全量未跑（纯取证窗零 `crates/`；多窗口令 2026-12-05）。零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读。
- **沿留/下一窗入口**：沿留四件全闭，写码契约 R-EV3-1..3 交写码窗（dt 生产转录／序列钟＝序列带区间时间／纹理施加语义）；沿留余额＝`6f0e37e0` 缺档行为、replaceable_id 绘制期消费、`1292e0` 四计数域命名、`77a720` 插值体、调度线程创建站、`19d6b0` 体；勘误候选四件待归属窗核定（增补二⑩⑧、E-0180⑤+E-0313§B、E-0252④）。零新 E-ID（增补三落 E-0326）。任务记录＝`.zcode/plans/worldrender-pre2-res-ev-20261209.md`。
### w44 第53轮（2026-12-10）＝HEALTHBAR-EV 纯取证：E-0264 增补五＝未决①世界血条发射体系定位（CSimpleStatusBar 简单帧克隆体系——类 vt `0x6f95cabc`/COL 0x6fa6fb14/PDB 串 "CSimpleStatusBar.cpp"；ctor 0x6f0bbfa0 域 {+0x124 脏/+0x128 min/+0x12c max=100.0f/+0x130 val=50.0f/+0x134 帧}＋SetMinMaxValue/GetRatio/attach；帧名指针表 `0x6f98e328` SimpleHpBarConsole 族六项＋布局浮点池；池增容 `FUN_6f3b1630`（0x138B/槽）；单位侧挂接 `FUN_6f3b37f0`（'PnUA' 门→scale×appearance['scaleFactor']×0x6f98da8c→活动总表 `[0x6fbe6dd8/ddc]` 尾插）；判定族＝`FUN_6f661060`(kind 0xb) 注册回调——工厂架构定谳（'u3w+' 注册表 `[0x6fbb82bc]`/tag 跳表 0x6f661bf0 32 项/E-0265「缺省 vtable」读法勘误候选）、谓词 `FUN_6f5f3680`/`6f5eb390` 全转录（0.6f 三帧防抖/race 'A'..'Z' 门/0x3f 阈值/安全比/显旗返 0）、安装体 `0x6f5e61b0`/`6f5e60b0`＝两处理器表槽9（行基址零引用＋构造站三枚行内偏移指针钉）、防抖 `0x6f5e3e10`（事件键 0xd01bf）→`FUN_6f662bc0`→键 **0xd0006** 隐藏广播；每帧写站四宿主带界沿留）＋未决③ GEOA 子链钉（GL 颜色端点全谱＝OPENGL32 50 项零 glColor4\* 直进口、glColorPointer/glMaterialfv 站集钉；模型走查结构钉 FUN_6f12f4c0→6f777a60/6f12f0a0→6f12e900/6f12eb70；FUN_6f747e00 族＝清理体负观察；E-0303 共洞对合＝静态色→色基替换站沿留、首站 CAnimGeoset 带 FUN_6f785080 族）（探针 `probe_e0264e_healthbar_ev.py` 69/69 双跑同哈希；零 REA job、零 `crates/`、零 War3.exe、零运行期探针）
### w44 第54轮（2026-12-10）＝HPBAR-W 纯消费写码窗：E-0264 增补五（HEALTHBAR-EV，第53轮）§D 契约 V1–V7 七件全量落码——CSimpleStatusBar 血条体系纯核入 `render/healthbar.rs`（V1 ctor 域表/SetMinMaxValue 双钳/GetRatio＋V2 attach 解绑绑序＋V3 谓词门序全序＋V4 七参注册形＋V5 防抖 0xd0006 广播＋V6 池增容/按名克隆＋V7 活动总表键形；零 REA job／零新 E-ID／零 War3.exe）

- **接手面**：增补五 §D 契约 V1–V7；向量源＝增补五 A–D 节＋摘要 `evidence/summaries/e0264e-healthbar-ev.txt`（sha256 LF 723d7518…d3f，69/69）＋探针 `evidence/parsers/probe_e0264e_healthbar_ev.py`（sha256 f04eecdd…d90d；表值/原始字节站/E8 谱/imm 普查机械解析）。开工实读台账末节＝第53轮，本窗认领第54轮（先落保号；提交前重读末节核定＝54 空位维持，55 由 PRE2DT-W 在途）。开窗 HEAD=`9271d7e9`；班中推进 `4bd69c59`（第52轮落库）→`bed7d82a`（菜单 PKG-W R160）零触本窗文件面。任务记录＝`.zcode/plans/worldrender-hpbar-w-20261210.md`。
- **落码面**（新子模块 `crates/war3/src/render/healthbar.rs`＋`render/mod.rs` 挂接；ubersplat_mgr/selection_circle 先例形＝引擎态数据结构＋纯核行为体，屏上发射不造帧）：**V1** `SimpleStatusBar` ctor 域表（+0x124 脏=0／+0x128 min=0／+0x12c max=0x42c80000=100.0f／+0x130 val=0x42480000=50.0f／+0x134 挂帧=None）＋`set_min_max_value` 双钳序（低于取 min／介于取 v／高于取 max→写值＋脏旗）＋`get_ratio`=(cur−min)/(max−min)（divss IEEE 形）；**V2** `attach` 五站序 journal＝UnbindOld(旧帧 vt+8(1))→Bind(FUN_6f0bf9a0)→SetBoundFlag([帧+0xe4]=1)→StoreField([+0x134])→MarkDirty——解绑在绑前；**V3** `predicate_6f5f3680` 门序全序＋站点 journal（门1≠0→[+0xc]=1 返1→门2==0 返1→0.6 低于 inc[+8]、==3 返0 不置显旗→race（byte[+0x33]−0x41≤0x19）→0x40000000→0.3 站（字面读法 life>0.3→显支，U-HP3）→安全比 vs [esi+4] jb 返1→显支 [+0x10]=1 返0）；**V4** `installer_register` 七参 push 形 (0x6f5f3680,0xb,&ctx,arg1,\*arg2,\*arg3,0x1f)→FUN_6f661060＋变体形（cb=0x6f5eb390/tag 0x1d）＋`OverlayRecord::initial`（J2 钉域：+0xc=0xffff／+0x38=0x118／+0x44=−1／+0x54=FLT_MAX／+0x58=0x80）；**V5** `HitFlashDebounce::step`（门 0x1000→变体≠0 清 0 否则 inc、≥3→FUN_6f0434f0＋广播 journal＝vt+0xec→FUN_6f673200(0xd0006)→FUN_6f662bf0）；**V6** `clone_by_name`（[+0x134]≠0 短路；Alloc(0xe8B,tag=PDB_STR_VA)→Construct→查名→InitFromDef→attach；查名败→LookupMiss→Release 返0）＋`StatusBarPool::grow_to` 四步（Alloc{0x138,0x6f993050}→ctor→SkinBaseName（缺省 SimpleHpBarConsoleSmall，CustomSkin 覆写＝显式输入）→CloneByName）＋帧名表 0x6f98e328 六项常量转录；**V7** `ActiveUnitTable::insert_unique`（0..count 线性查重键==unit、扫尽尾插计数+1）。
- **未决登记（本窗 U-HP1..5，登记不写猜测）**：U-HP1 race 门失败支目标未钉（门语义返1 承载）／U-HP2 0x40000000 分支向未钉（同）／U-HP3 0.3 站 comiss 操作数序与 ja 目标未钉（增补五字面读法承载＝勘误候选）／U-HP4 FUN_6f398ff0/FUN_6f0528b0 软浮点原语数值形未转录（life_ratio/safe_ratio 显式输入）／U-HP5 ≥0.6 防抖复位站无档（不复位承载）。沿留 §E①–⑨ 原样。
- **验证（定向；全量未跑〔多窗口令 2026-12-05〕）**：新套件 `worldrender_hpbar_w_e0264` **10 passed/0 failed**（T0 摘要身份钉〔sha256＋69/69〕／V1 ctor 域表+类锚字节门〔vt 29 dword＝探针 exp_vt 机械解析＋COL/TD/PDB/浮点池〕／V1 双钳+GetRatio 向量〔含 divss 0/0 QNaN〕／V2 五站序／V6 克隆三支+池四步〔E1 push 序字节门＋C2 表 dword＋C1 串＋E5 五宿主 E8 谱＋E6 零引用〕／V7 查重尾插〔E2 唯一 E8＋E3 imm 带＋E4 三全局普查表机械解析〕／V3 门序八站全序+六出口+race 边界〔F5 阈值池位型门〕／V4 七参形+两处理器表〔B1/B2 逐 dword＝探针解析＋B4 差异槽集＋B5 零引用＋B6..B9/G6 原始字节+rel32＋G7 零 E8＋J3 跳表＋J4 'u3w+'〕／V5 防抖广播〔I2 守卫字节＋唯一 E8＋I3 rel32/imm〕）＋同域回归 6 套件 **83/0**（battle_upres_e0264 24＋selection_circle_e0264 12＋team_shadow_e0264 8＋render_splat_w_e0300 21＋render_frame3d 13＋evidence_index_format 5）＋`cargo check -p war3 --lib` EXIT=0（--all-targets EXIT 101＝他窗在途 `particle2.rs` M 破 `menu_particles_e0326`〔E0599 depth_write/fog_allowed〕非本窗面零代修）＋触及件 rustfmt --check 绿（healthbar.rs／套件件 LF 形；render/mod.rs 增量四行对齐既有块风格——单文件 check 递归拉子模块含他窗面故跳）＋**变异自证**＝谓词 0.3 站极性翻转（>→<）→v3 红（9 passed/1 failed EXIT=101）→复原绿 10/10；`evidence_index_format` 隔离树（git archive HEAD=`bed7d82a`＋本窗四共享档 blob 叠加、独立 target）＝git archive HEAD=`bed7d82a` 复跑核（blob 终形与本节回填一致）5 passed/0 failed EXIT=0。
- **号位与账目**：台账末节第54轮本节＋`e0264.md` 认领块+消费注记八＋EVIDENCE.md E-0264 行开发/增补 token＋TRACKS.md 台账末节索引渲染行首段（第54轮前置、53 段保留）四共享档 BLOBFILE 自提交时 HEAD=`bed7d82a` 字节构造（EVIDENCE/TRACKS 纯 CRLF blob CR 守恒 394/261＋E-0264 行/渲染行锚 count==1 断言；台账/e0264 纯 LF blob 追加）＋任务记录。他窗在途件（particle2.rs、e0279/e0313、glue/menuflow 系、FHRES-EV/PRE2DT-W/AUDRES-EV/SP4ROWS-EV 各自文件面）零触碰零卷入；零 War3.exe 启动/attach、零运行期探针、零视觉判读/OCR。
### w44 第55轮（2026-12-10）＝PRE2DT-W 纯消费写码：E-0326 增补三契约 R-EV3-1..3 三件全量落码——R-EV3-1 dt 生产轨录（`AnimDtProducer` 机械转录＋宿主三步进面＋game_client 接线）／R-EV3-2 序列钟语义承载（`SeqTime` 透传＋载体注记升级）／R-EV3-3 纹理施加语义（24B 渲染态记录字单源＋replaceable 零参与）（零 REA job／零 War3.exe）

- **接手面**：增补三（PRE2-RES-EV，第52轮）写码契约 R-EV3-1..3；产品承载域＝消费注记五既有（`particle2.rs`／`particle2_host.rs`／`model3d/particles.rs`／game_client 施加站）。开工实读台账末节＝第54轮（HPBAR-W 在途认领，本窗按号位顺延认领第55轮）；开工 HEAD=`4bd69c59`，班中 HEAD 前移至 `10a20ba0`（HPBAR-W 第54轮等六笔先落）＝共享档 blob 自新 HEAD 字节构造；他窗在途件（`menuflow/window.rs`、audio 台账/e0279/parsers、menu-sp4kb）零触碰零卷入。
- **落码面（全部只消费增补三字节钉；机械对拍见勘误候选）**：R-EV3-1＝`render/particle2.rs` 新增 `AnimDtProducer`（`[anim+0x4c]` last／`[anim+0x54]` flags／`[anim+0x48]` seq_step 载体）＋`AnimDtSample`（dt_secs/raw_ms/seq_pos/band_written/squirt_consumed 审计面）＋`produce(now,scale)` 逐分支转录（bit5 自清零支→`(now−last)×scale`→last=now 两支同走→bit3 步门 dt=0＋序列位清零→序列位 `round_half_away([anim+0x48]×dt)` 单源复用 `clock.rs::round_half_away`→带门 bit7 内 ×0.001f `0x3a83126f` 才入带）；`particle2_host.rs` 每实体自持 producer（W2 克隆域：重建＝新对象重置、保留＝延续）＋`produce_dt_of` 审计面＋`step_all_from_clock`（渲染器域）／`step_all_from_clock_placed`（放置域）＋game_client windowed/headless 生产帧接线（step 先于 upload；now=帧入口时间戳显式输入）——PRE2 宿主恒复杂体（`FUN_6f7811a0 push 0x80`）＝带门恒在位。R-EV3-2＝`step_entity_placed_seq`（`SeqTime` 透传采样核）＋`step_external_particles2` 注记升级（采样时间=序列带区间时间链；序列激活面沿留 E-0332 域，真档连续发射需激活序列判断维持）。R-EV3-3＝`Particle2Desc::render_state_record()` 24B 渲染态记录字单源（filter 附加旗标→Unshaded `or 1`→Unfogged `or 2`）——`lit_mode`（bit0）／`receives_fog`（bit1）／`depth_write`（bit3）三消费站收敢单源（filter 级 `depth_write`/`fog_allowed` 视面保留＝E-0322 事实②面）＋replaceable_id 零参与向量钉。
- **机械对拍勘误候选五件（归属窗核定；本窗不改增补三正文）**：对 `FUN_6f77a1e0` 线性反汇编 110 条（`.local/pre2dt/a1e0_full.txt`，zero_disasm_func.py 复用）——①squirt 支自清 bit5（`0x6f77a1fa and eax,0xffffffdf`＋回写，一次性）；②`[anim+0x4c]=now` 两支同走（`0x6f77a227` 在汇合点后）；③序列位真式＝`round_half_away([anim+0x48]×dt)`（乘数是帧 dt 非 scale；±0.5 偏置截断）——增补三「×scale→double→int」读法待裁；④`FUN_6f77ba30` 返 0→提前 ret 三带不写（`0x6f77a2ac..b5`）＝序列步联动沿留注记（产品无激活输入不触发）；⑤序列步每帧无条件执行＋`FUN_6f77b8a0` bit7 门（与增补三一致，维持）。其余沿留维持：`[anim+0x4c]` ctor 初值未钉（产品取 0，钳制吸收）、`[anim+0x48]` 序列步写站、`[0x6fbee63c]` BSS or 面不承载。
- **验证（定向；全量未跑〔多窗口令 2026-12-05〕）**：新套件 `world_pre2_dt_e0326` **10/10**（向量源＝增补三字节钉＋机械对拍，IEEE 手推 python struct 独立验证；过程修正三件＝produce 复帧消费、发射器 dt∈[0,0.5] 钳制、`locate` 回绕段真式〔末键后回绕首键、span 负则＋序列长〕）；同域六套件 49/0（menu_particles_e0326 11／particles_e0235 7／render_frame3d 13／render_w19_ribb_geoset_prefs 6／world_pre2_host_e0326 8／world_scene_e0281 4）；`cargo check -p war3 --all-targets` EXIT=0；触及六件 rustfmt 单文件幂等（全 LF）；evidence_index_format 5/5。零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读。
- **号位与账目**：台账末节第55轮本节＋`e0326.md` 认领块＋EVIDENCE.md E-0326 行开发 token＋TRACKS.md 渲染行第55轮段（前置、54 段保留）四共享档 BLOBFILE 自提交时 HEAD=`10a20ba0` 字节构造（EVIDENCE/TRACKS 纯 CRLF 守恒＋锚 count==1 断言；e0326/台账纯 LF 尾追加）；任务记录＝`.zcode/plans/worldrender-pre2dt-w-20261210.md`；沿留＝序列激活面（`[anim+0x48]` 写站／`FUN_6f77ba30` 联动／`FUN_6f77b8a0` 全局钟推／返 0 早退）归 E-0332 域，`FUN_6f0e37e0` 缺档行为、replaceable_id 绘制期消费、`FUN_6f77a720` 插值体＝增补三余额。
### w44 第56轮（2026-12-10）＝W3ELEG-W 纯消费写码〔mapload 线〕：E-0300 增补十九 §F SD-EV-1 全量落码——`mapload/w3e/legacy.rs` 旧版 tile v3..v10 记录级解码入口（步长表 23/27/31/31/31/21/21/13＋28B 记录模板/终值面＋主循环 idx 打包/钳制两步〔上界=显式输入承载〕＋FUN_6f7438d0 读体＋FUN_6f7712e0 低双字转录；v≥0xb 拒绝＝v11 字节行为零改）（零 REA job／零 War3.exe）

- **接手面**：增补十九（SPLAT-DEFER-EV，第51轮）§F SD-EV-1；交叉锚 E-0212 刀15（头语义/读原语宽度表，raw d15c/d15d 复读）。开工实核 `Game.dll` sha256 `e04d1716…`／`War3.exe` `487622df…` 一致；开工台账末节＝第55轮（PRE2DT-W 已落库），本窗顺延认领第56轮。任务记录 `.zcode/plans/mapload-w3eleg-w-20261210.md`。
- **落码面**：`crates/war3/src/mapload/w3e/legacy.rs`（子模块新挂）＝`legacy_tile_stride`（§A 定谳表；v6/v9=分支构成，U-LG4）＋`W3eTileLegacy`（TEMPLATE=FUN_6f72b110 模板＋record_bytes；byte14/15=0 执行台观测 U-LG1 禁读）＋`pack_linear_index`（0x6f733573..82）＋`clamp_tile_nibble`（0x6f73362c..40，上界显式入参承载=增补十九 §C `[terrain+0xf0]` 语义）＋FUN_6f7438d0 读体（v<10 flag/b9 源 u32 低字节、v≥8 rec[0] 直写＋s16<<18、v<8 三浮点打包〔§A 常量钉＋单精度每步 U-LG3〕、byte10 (hi<<4)|(lo&0xF)、word12 三型、行号 v5..7）＋FUN_6f7712e0 低双字（非有限/超 ±2^63→0x80000000，U-LG2；与 cvtt 单源不合并=CONVENTIONS §4.1）＋`parse_w3e_terrain_legacy(buf, tileset_count)`（头单源复用；`W3eLegacyError`={Header/NotLegacyVersion/TileTruncated}）。`w3e.rs` 一行 mod＋`mapload.rs` 导出一行；既有调用方契约/`TileLayout`/`build_terrain_mesh`/`from_w3e` 门控零触碰。
- **验证（定向；全量未跑〔多窗口令 2026-12-05〕）**：新套件 `mapload_w3e_legacy_e0300` **11/11**（T0 摘要 sha256 钉 eae15f95…61805＋136/136＋B1/B2/B5/B6/B7/B8 行复读；B5 3/5/8/10＋补齐 4/6/7/9 全 28B 记录==独立 Rust 模型〔探针 make/model 逐句转录〕；B6 全谱 0xE0|(nib<6?nib:0)；B7 word12 位保真；B8 v11 拒绝＋parse_w3e_terrain 原样；连续记录线性 idx＋恰读完＋尺寸等式；逐字节截断→TileTruncated；头段截断→fmt 透传）；同域 `mapload_e0212` 11/11（六图 v11 走查）＋`render_terrain_e0212` 5/5；`cargo check -p war3 --lib` EXIT=0；触及四件 rustfmt --check 绿。主目录 lib 被并行 textarea 在途编辑破坏（非本窗面）→**验证走隔离树**（git archive HEAD＋本窗文件覆盖＋testdata Junction＋独立 target）。
- **收尾**：EVIDENCE E-0212/E-0300 行 token＋TRACKS 渲染行 token＋台账行第56轮 cell——本窗已按通道 B 备料「HEAD 字节＋仅本窗增量」两 blob；备料后 CHATWRAP-W（R163）先落 main，其 TRACKS/EVIDENCE 提交内容将本窗四处共享档 token **逐字卷入入库**（HEAD=`2f4380e6` 实核：EVIDENCE 两 token/TRACKS 两处与本窗书面增量逐字一致；其提交信息未记录本窗刀面＝非规范代提交，属半卷入——按 COLLABORATION 卷入事故处置＝共享 token 已在库且内容一致，核毕不 revert 不重提，本窗成品〔码/套件/e0300 注记二十/e0212 注记三/台账第56轮节/任务记录〕由本窗自行提交）。e0300.md 消费注记二十、e0212.md 消费注记三、台账第56轮节、任务记录＝本窗尾批直列。零新 E-ID、零 `glue/`/`render/`/他窗文件触碰。
### w44 第57轮（2026-12-10）＝SPLAT-W5b 纯消费写码窗：E-0300 增补十六 SPLAT-HOST-EV ×增补十七 SPLAT-HEIGHT-EV ×增补十八×勘误裁定消费——地形 splat 条带接入 bin 两组合点（旧 `splats: None`〔SPLAT-W2 登记〕销面）＋帧宿主两站＋视域矩形五体链＋TerrainGrid 装载桥（零 REA job／零 War3.exe）

- **接手面**：增补十六 §F④「两处 splats: None 的接线属写码窗」＋增补十七 §E 产品原语适用限制（full_z_at bit0 恒置／bit2 空集形态／门读数面）；勘误裁定五处全采纳。开工实核 `Game.dll` sha256 `e04d1716…`／`War3.exe` `487622df…` 一致；开工台账末节＝第56轮（W3ELEG-W 已落库），本窗顺延认领第57轮。任务记录 `.zcode/plans/worldrender-splat-host-w-20261210.md`。
- **落码面**：新 `render/splat_host.rs`＝`SplatHostChannels`（+0x238 addss 累加／+0x23c 分治钉／+0x328 乙置位／+0x330 ctor 置 1／+0x38c ctor 清 0，甲站不建模）＋`TerrainSplatStrip::update` 两站体（门读→视域→站1 dt=5.0f→汇合→门清面〔每帧必调＋门开无条件清〕→视域→站2 dt=[+0x238]→帧尾清零；逐站 journal 带地址钉）＋`viewport_bounds`（±inf 初值＋±256 外扩）＋`ViewportRegion`（[terrain+0x838] 读面）＋`BlockVisibility::run_pass`（AABB 清 bit0／视锥置 bit0 压表／逐块自增；+0x50 写站沿留显式维护）＋`DeformationContainer` 三面（惰建／ctor／清理＋四键注册查重）；`terrain_normal.rs`＝`DeformationGate`＋`z_at_mask` 三路逐式（bit0 −256.0 裁定③态、bit1 第三参 0 站、bit2 空集三态门；非空域契约违例 panic），`full_z_at` 改委托（行为零变）；`vertex_fill.rs`＝`TerrainGrid::from_corner_records` 装载桥（cols/rows=w−1/h−1＋x_min/y_min=w3e 头两 f32＋角高 FUN_6f727a80(rec,7)＋装载尾段法线环＋water_bits=rec[4]／special=rec[0xc] 真式）；`bin/terrain.rs`＝`build_splat_strip_face` 桥面（构建即校验＋SCENE-SPLATGRID 锚行）；bin 两组合点 headless/windowed＝条带每帧两站＋`splats: Some`（门源 0x7d91 单源＋gpu None 显式缺席）；`render/mod.rs` 挂模块。
- **验证（定向；全量未跑〔多窗口令 2026-12-05〕）**：新套件 `render_splat_e0300` **16/16**（三摘要 sha256/PASS 计数钉；B3 六 mask／B2 换算／B5 空集三态／B6 沿留钉／b56 违例 should_panic；两站站序两路径／位型／分治钉；视域外扩；块 pass；容器三面／四键／查重；四基线图 F1–F7 全锚〔真档 w3e 内存态提取〕＋DotA C1–C6 全真命〔tile[11314] rec[0xc]=0x02＋C6 九 [VEC] 机械重算〕＋桥行为／内部角法线环）；同域 `render_terrain_e0212` 5/5＋`mapload_e0212` 11/11＋`render_splat_w_e0300` 21/21＋`render_terrain_w13_e0300` 7/7＋`render_terrain_cliff_shadow` 16/16；`cargo check -p war3 --features render --lib` EXIT=0＋--all-targets（含 bins）零 error；触及 10 文件 rustfmt 幂等＋行尾守恒。
- **沿留**：帧尾清零「主支」谓词；FUN_6f721b70 体级（两支先后／+0x50 写站／+0x940 耦合）；FUN_6f6ee550 矩阵/拆面体与 18 位标志；形变容器条目生产方；[terrain+0xf0] 钳制上界写方（显式入参承载）；FUN_6f7426d0 双产品面（fx_env ImageSplatManager〔E-0313〕vs ubersplat_mgr〔E-0300〕）重复点欠账登记→对账窗；运行期 drive 臂条带接线（world_entry 不触 render＋[wf+0x238] 链侧消费单源问题）＋相机域视域重装生产方。
- **收尾**：EVIDENCE E-0300 行 token（index-row 基提交绑定）＋TRACKS 台账行 cell＋docs/tracks/tr-render.md 前沿行（拆两级后新载体）＋e0300.md 消费注记二十一＋台账本节＋任务记录。

### w44 第58轮（2026-12-10）＝SPLAT-STRIP-W 纯消费写码窗：E-0313 增补（FHRES-EV §B E13b）×增补（FHSTRIP-EV §B E13d）消费——条带提交侧从缺席（E13b/FHRES-W R216「产品不建模」）推进到提交骨架建模：管理器壳 FUN_6f87b100＋每记录提交体回调分派/脏位回置/恒等基装卸/25 站 trace（迷宫与绘制语义缺席登记；零 REA job／零 War3.exe）

- **接手面**：FHSTRIP-EV（R217，`0588e3bf`）§B「世界渲染窗消费边界只登记」＋FHRES-W（R216）E13b「条带提交侧不建模」移交；对账＝battle 台账 R216–R219 四轮未消费条带面＋世界渲染台账末节第57轮（SPLAT-W5b `0c7b8b20`）。开工实核 `Game.dll` sha256 `e04d1716…`／`War3.exe` `487622df…` 一致；全库零第 58 轮认领 ⇒ 顺延认领第 58 轮。任务记录 `.zcode/plans/render-splat-strip-w-20261210.md`。
- **落码面**：新 `render/lightning_strip.rs`＝地址/常量锚段＋`STRIP_BODY_STATIONS`（有序 25 站机械转录）＋`STRIP_BODY_CALLEES`（18 unique 谱＋一跳分类 xform/drawband/thunk）＋`GATE_READER_STATIONS`（门读站恰 7 独占）＋`IDENTITY_BASIS_OPS`（恒等装卸五站带钉源地址与实参形态）＋装配体/回调分派段结构站钉＋`submit_strips`（壳 `[mgr+4]` 计数逆序 dec／`[mgr+0x28]` 旗表 0 跳过／每记录骨架：回调分派→x,y 写回两 movq 面→`0x6f87aa42` 脏位回置→门读站观测量→25 站 trace journal）＋`StripSubmitReport`＋`ABSENT_FACES` 七项缺席登记；`lightning.rs`＝`LightningRecord` 回调槽位三字段（+0x80/+0x84/+0x88，ctor 零初始化语义）＋索引式 `install_strip_callback_indexed`（先 ctx 后 callback＝站序）/记录级 `install_strip_callback_pair` 两装配体机制；`render/mod.rs` 挂模块。**缺席登记面**（不建模不猜测）：门极性与分支迷宫 aa4a..ab96／状态带 callee op 语义＋顶点数学叶体 FUN_6f1aa530(158B)/FUN_6f1ab2d0(150B) 体未 dump／回调体变换业务（resolver 显式注入口径非引擎复刻；token 置位无产品变换体＝不写回不清脏）／z 写回站未转录／恒等矩阵 48B 值／GL 提交面汇合点（设备带 E-0254）／驱动宿主运行期接线（bin/game_client 零触碰）。
- **验证（定向；全量未跑〔多窗口令 2026-12-05〕）**：新套件 `render_splat_strip_e0313` **13/13**（两摘要 sha256/PASS 计数钉 71/71＋102/102；有序 25 站/18 unique/一跳分类逐行机械解析对拍；尾段三站字节钉；门读站独占；回调分派段八结构站钉；恒等五站带钉；装配体机制/ctor 零初始化；壳逆序/旗跳过行为向量；回调分派三支行为；trace journal 站序；缺席面声明）；同域 `battle_fx_env_e0313` 系 5 套件 41/41（8/8/6/12/7）＋`render_splat_e0300` 16/16＋`render_terrain_e0212` 5/5；`cargo check -p war3 --features render --lib` EXIT=0；触及件 rustfmt 幂等＋行尾守恒（mod.rs 纯 CRLF／lightning.rs·e0313b 纯 CRLF 恢复／新件纯 LF）；测试走 `.local/run_test_temp.sh`（TEMP 根 360 拦）。
- **沿留**：条带提交绘制段取证班＝顶点数学叶体 FUN_6f1aa530/6f1ab2d0 体级＋状态带 callee op 语义（0x6f0e3xxx 一跳下游 0x6f0e7xxx/6530）＋门极性与迷宫分支结构；回调体业务域（FUN_6f76f5a0 柄壳族安装体）；恒等矩阵 48B 值 dump；运行期接线（wf 走查体 vt 槽 12 op0x14 面归驱动窗）；GL 提交面汇合点（设备带）；resolver 产品消费方（谁安装回调/变换语义）。
- **收尾**：e0313.md 消费注记十七＋索引行迁移续迁四项＋EVIDENCE.md E-0313 行两 token（index-row 基提交绑定）＋TRACKS.md 台账末节行＋docs/tracks/tr-render.md 前沿行（第57轮转前序）＋台账本节＋任务记录。
### w44 第59轮（2026-12-10）＝SPLAT-STRIP-EV2 世界渲染线纯取证窗：E-0313 增补（SPLAT-STRIP-EV2）——SPLAT-STRIP-W（第58轮）七项缺席登记面六项定谳清账：①门极性与分支迷宫＝六槽惰性恒等填充门序／②顶点数学叶体 FUN_6f1aa530/6f1ab2d0 dump＋数学语义／③z 写回站恰两条〔勘正候选〕／④恒等基区值＝BSS 惰性填充字节级闭／⑤GL 汇合点对合／⑥resolver 柄壳族＋setter 域谱（零桥 capstone＋本窗唯一 REA job dump 双通道；零 War3.exe）

- **接手面**：SPLAT-STRIP-W 缺席登记面七项（任务记录 `.zcode/plans/render-splat-strip-w-20261210.md` 第 44 行），按可静态性排序六项定谳、两项（⑤ sqrt 精度／⑦站间 mov 角色）不在范围＝沿留维持。查库命中即引：e0313m §2.4/§2.6＋e0313n §2（体界/谱/门值站表）、e0295 事实⑭/㉑（0x6f95ac20={1,0,0,0}）、e0254 行 166（设备带）、e0265/e0235/e0302/e0304 事实⑪（叶体引用面公式）、e0300 增补十七（BSS 三态先例）。开工实核 `Game.dll` sha256 `e04d1716…`／`War3.exe` `487622df…` 一致；开工台账末节＝第58轮（SPLAT-STRIP-W 已落库），本窗顺延认领第59轮。任务记录 `.zcode/plans/render-splat-strip-ev2-20261210.md`。
- **定谳面（探针 52/52，双跑同哈希 `40a0126a…`）**：①[0x6f87aa49, ab97) 334B 全逐指令转录＝门旗 [0x6fbf16e8] **读站恰 1**（0x6f87aa49 a1 形）＋六回写站（a3 形；e0313m「七读站」读法勘正）＋六门位 bit0..bit5＝六槽已填位图（「bit0＝门位」勘正候选），极性＝位 1 已填跳过／位 0 从 .rdata [0x6f95ac20]={1,0,0,0} movups×3 填 48B＋or 置位，六槽 16b8/16ec/171c/174c/177c/17ac 各恒等 3×4（「分支迷宫」＝六槽惰性一次性填充器内联提交体）。③z 写回站恰两条 0x6f87aa33 [edi+8]/0x6f87aa3f [edi+0x14]（e0313m §2.4 漏登＝勘正候选；SPLAT-STRIP-W「z 不动」建模不完整），分派协议＝edx=&[esp+0x3c] start 出参 3 浮点＋栈=&[esp+0x30] end 出参 3 浮点＝resolver 契约变换全 6 浮点含 z。②FUN_6f1aa530 158B＝out[i]=Σ_j m[j·3+i]·v[j]+m[9+i] 矩阵×点含平移（EAX=out 返回；e0265 公式对合）、FUN_6f1ab2d0 150B＝M[9+i]+=Σ_j M[j·3+i]·v[j] 平移列累加＝T(v)·M 增量式（e0235/e0302 对合）——REA job asm/伪码＋零桥 capstone 三通道同读，callees 空表双证；job 原始输出登记 `evidence/raw/out-20261210123147-vtxleaf-pvpk.json`（sha256 `9a8f6130…180e1`，ev_3a23c002…等七 evidence_id）。④基区物理＝.data 未初始化尾 BSS 零页（文件映射尾 0x6fbb8000）、全镜像值站 18 站全条带体私有闭包（ARG_177C 站表 3 站本窗新录）、C7 05 写站区内零命中、值＝六槽恒等阵（E-0295「恒等行常量」字节级承重）；装卸 wrapper vt 谱＝0x50/0x54/0x5c 三槽（3950=vt+0x5c 双参新录）。⑥resolver FUN_6f76f5a0 24B＝纯转发柄壳（ecx=索引, edx=callback, 栈=ctx→装配索引式；caller 全谱 16 站十域）＋sister FUN_6f76f580 28B＋setter 域谱三件谱外新成员（b1d0 16B/b1e0 22B＝[rec+0x38] 记录级/索引级双 setter；b1b0＝[rec+0x18] AvgSegLen 域偏移补钉＋自带置脏）。⑤GL 汇合点＝条带体恒等装卸→设备带基 A/B 槽（vt+0x50/0x54）→ctx+0xbe0=1 脏旗→FUN_6f0ead80 重合成→FUN_6f0f0f30 GL_MODELVIEW＝E-0254 在档链对合，负结论带界维持不越证。
- **验证（纯取证零码）**：探针 `evidence/parsers/probe_e0313o_splatstrip_ev2_static.py`（sha256 `1f31dc40…ed38`）52/52 →摘要 `evidence/summaries/e0313o-splatstrip-ev2-static.txt`（16,662 B，双跑同哈希 `40a0126a…54ace`）；零 crates/ 触碰、零 emu 台、零 War3.exe 启动/attach、零运行期探针、零视觉判读；共享索引 EVIDENCE.md/TRACKS.md 不在文件域＝增补 token 归收班/归属窗。全量未跑（多窗口令 2026-12-05）。
- **收尾**：e0313.md 增补（SPLAT-STRIP-EV2）节（§A–§H：定谳六节＋未决七项＋契约增量 E13e/E13f/E13g）＋认领块续＋台账本节＋docs/tracks/tr-render.md 前沿行（第58轮转前序）＋任务记录。沿留＝sqrt 精度路径／站间 mov 逐站命名／状态带 op 语义／回调 esi 目标实现体／resolver 16 宿主业务域／[rec+0x38] 域名／[0x6fbf16b0] 清零站角色／恒等基槽消费序映射——下一刀＝写码窗消费 E13e/E13f/E13g＋运行期接线（wf 走查体 vt 槽 12 op0x14 面）。
### w44 第60轮（2026-12-10）＝SPLAT-STRIP-W2 纯消费写码窗：E-0313 增补（SPLAT-STRIP-EV2，第59轮）契约增量 E13e/E13f/E13g 三件全量消费——①六槽惰性恒等填充门序落码（StripIdentityBasis BSS 零页基区＋GATE_FILL_BLOCKS 六块机械转录＋门旗值站 1 读 6 回写勘正消费＋movups×3 恒等填 48B＋or 置位回写＝填一次永跳）②z 写回勘正（resolver 契约升两 3D 端点全 6 浮点含 z＋出参预置＝记录现值先入出参缓冲＋写回记录基五站 {0x0,0x8,0xc,0x14,0x48}）③数学原语落码（matrix_point_xform=FUN_6f1aa530／translate_column_accum=FUN_6f1ab2d0 体转录 j1 先序，调用点操作数未定谳不接线）＋E13g 注记升级（零 REA job／零 War3.exe）

- **接手面**：SPLAT-STRIP-EV2（R59，`e0b0e80a`）§H 契约增量表 E13e/E13f/E13g；对账＝增补节 §A–§G＋摘要 `evidence/summaries/e0313o-splatstrip-ev2-static.txt`（52/52，sha256 `40a0126a…54ace`）＋e0313n/m 在档谱；开工核 E13e/f/g 未被消费（lightning_strip.rs 无门序/z 写回/数学原语实现面）。开工实核 `Game.dll` sha256 `e04d1716…`／`War3.exe` `487622df…` certutil 一致；开工台账末节＝第59轮（SPLAT-STRIP-EV2 已落库），本窗顺延认领第60轮；提交前重读末节核定＝60 空位维持。开窗 HEAD=`e0b0e80a`，班中 `80fed62d`（MENU-ORDER-W R172）＋`d0e0548f`（号位更正刀）先落＝共享档 blob 自新 HEAD=`d0e0548f` 字节构造；他窗在途件（e0338.md/tr-glue.md/menu-parity-ledger.md M、loadchain-ev3/menu-lobby-textx 任务记录）零触碰零卷入。任务记录 `.zcode/plans/render-splat-strip-w2-20261210.md`。
- **落码面**：`render/lightning_strip.rs`＝新 `StripIdentityBasis`（门旗＋六槽各 12 f32，缺省全零＝BSS 零页形态〔E13g §D：文件映射尾 `0x6fbb8000`〕）＋`GATE_FILL_BLOCKS` 六块（slot/bit/slot_addr/test/or/writeback/movups×3 站＝EV2 §1.5 机械转录）＋GATE_READER_STATIONS 正名 `GATE_VALUE_STATIONS`（读站恰 1＋回写站 6 勘正）＋submit_strips 门序（每记录体读门旗→位 0 块填恒等＋or 置位回写＝填一次永跳；journal 增 `GateFill`）＋`StripEndpointPair` 升 6 浮点（出参预置＋记录基五站写回）＋`matrix_point_xform`／`translate_column_accum` 双体转录＋E13g 锚（IDENT_ROW_CONST/DEVICE_VT_SLOTS 0x50·0x54·0x58·0x5c/setter 域谱三锚/resolver·sister 柄壳/DATA_RAW_TAIL_VA/ST_MAZE_TAIL_BASE_A_LOAD）＋ABSENT_FACES 余额七项（EV2 §G）；`lightning.rs`＝start/end/avg_seg_len/dirty 注记升级（z 写回站/+0x18 补钉/+0x38 双 setter 谱不建模）。**手抄公式对拍实例**＝A3 顺序敏感向量逮出初版 m[3i+3] 下标笔误（正确通式 m[j·3+i]→j=1 项 m[3+i]）当场修正。
- **验证（定向；全量未跑〔多窗口令 2026-12-05〕）**：套件 `render_splat_strip_e0313` **13→16/16**（新增门序 §1.2 机械解析全字段＋值站分类勘正＋门序行为〔首体六填/次体零填/填一次永跳/部分预置/槽值恒等平铺〕＋z 契约〔出参预置断言/六浮点写回/跳过支缺席支含 z 零触碰〕＋E13f 向量〔A1/A2=82·98·114/A3 位型 41433333/415cccd/41766666＝asm 序 python 独立预推/B1/B2/B3〕＋E13g 锚＋缺席面销案断言）＋同域 `battle_fx_env` 系 5 套件 41/41（8/8/6/12/7）＋`render_splat_e0300` 16/16＋`render_terrain_texture_e0212` 5/5＋`evidence_index_format` 6/6（均 exit 0，`.local/run_test_temp.sh` 隔离执行通道）；`cargo check -p war3 --features render --lib` EXIT=0（30 既有 warning 零错）；触及件 rustfmt 幂等＋行尾守恒（lightning_strip.rs/套件纯 LF、lightning.rs 纯 CRLF 713 行守恒）。
- **沿留**：运行期接线（wf 走查体 vt 槽 12 op0x14 面归驱动窗）＋EV2 §G 余额（sqrt 精度/站间 mov 逐站命名/状态带 callee op/回调 esi 目标实现体＋resolver 16 宿主域/[rec+0x38] 域名/[0x6fbf16b0] 清零站/恒等基槽消费序映射〔174c/17ac 非迷宫域零读站〕）；重复点欠账登记＝FUN_6f1ab2d0 双域模型（`game_hud::minimap` E-0333 语义级状态块视图 vs 本窗 e0313o 体级逐指令位型）收敛评估归归属窗顺手消化。
- **收尾**：e0313.md 消费注记十八＋索引行续迁两项＋EVIDENCE.md E-0313 行两 token（index-row 基提交绑定 `d0e0548f`）＋TRACKS.md 台账末节渲染行 58→60（BLOBFILE 纯 CRLF CR 78/78）＋tr-render.md 前沿行（第59轮转前序、第60轮转前沿，字节段锚定替换）＋台账本节＋任务记录。零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读；全量未跑（多窗口令 2026-12-05）。
### w44 第61轮（2026-12-10）＝SPLAT-STRIP-EV3 世界渲染线纯取证窗：E-0313 增补（SPLAT-STRIP-EV3）——SPLAT-STRIP-EV2 §G 余额七项可静态项六项清账：①恒等基槽消费序＝六槽三角角色（174c/17ac 全镜像普查勘正）／②[0x6fbf16b0]＝噪声容器指针惰初始化析构登记（勘正）／③站间 mov 十站命名／④[rec+0x38]＝LightningColor ARGB 域名定谳／⑤sqrt 触点调用语境（双精度域＋0.001f 守卫＋半宽基）／⑥状态带 callee op 语义可静态面（零桥 capstone 单通道；零 REA job／零 War3.exe）

- **接手面**：SPLAT-STRIP-EV2 §G 余额七项（任务书六项范围＝①⑥③④⑤②；回调 esi 目标实现体＋resolver 16 宿主业务域两项不在范围＝沿留维持）。查库命中即引：EV2 §A–§H＋e0313m §2.4/§2.6＋e0313n §1/§2＋e0313c EV3 §1/§2/§4＋e0313 行 25/72/198＋E-0254 行 166＋E-0328 族＋E-0011。开工实核 `Game.dll` sha256 `e04d1716…`／`War3.exe` `487622df…` certutil 一致；开工台账末节＝第60轮（SPLAT-STRIP-W2 已落库 `5aa0391a`），本窗顺延认领第61轮。任务记录 `.zcode/plans/render-splat-strip-ev3-20261210.md`。
- **定谳面（探针 `evidence/parsers/probe_e0313p_splatstrip_ev3_static.py` sha256 `71c1fd6f…a58c5f`，70/70）**：①全镜像普查 174c 恰 6 站／17ac 恰 4 站／177c 恰 3 站＝EV2 §2.2 五地址普查漏两址勘正——六槽三角角色定谳＝恒等源 slot0（装载基 A/B）／保存槽 slot1·2·4（前段五站：基 B 保存 3ad0→73c0、基 A 保存 3a00→7340、矩阵槽带 0 保存 39f0→7260 idx0、恒等装载基 B 39e0=vt+0x54／基 A 3970=vt+0x50）／工作阵 slot3（←slot2 三行拷贝＝保存的基 A，FUN_6f1aa530 m 参）／slot5（←slot0 拷贝＋translate_column_accum(v=(start.x,−uv 相位,0))＝纹理平移阵→vt+0x5c 卸载）；恢复三站＝保存值回载；条带体界 CC 边界钉 0x6f87b0fa。②惰初始化块 [b558,b59b)＝门 [0x6fbf16b4] bit0＋or 置位＋清 16a8/16ac/16b0＋push FUN_6f94dd30＋call FUN_6f77121f（_onexit）＝CRT atexit 一次性析构登记（EV2「每帧体清」勘正）；FUN_6f94dd30 25B＝Storm 型化释放（FUN_6f1205ce(ptr,TD 0x6fb7df54,−2,0)）；容器 12B＝全局噪声向量（FUN_6f87a410 每记录重填）＋混合环 0.75/0.25（b5d0 读 16b0＝容器数据指针，e0313 行 198 精确化）。③站间 mov 十站命名表（b008＝恒等源站 op 语义补全；前段 mov imm32 站恰 5 互斥断言）。④[rec+0x38]＝LightningColor ARGB（查库 EV3 §1「SetColor 核/壳」＋行 25/72 packing A<<24|R<<16|G<<8|B；本窗寄存器基址站恰 10 全生命周期收口＝ctor 清 0/SLK 装填/双 getter/条带尾段通道 1·2 消费/双 setter/b830 清 0/c7ef movq 邻读；byte +0x3b＝A；RTTI 负结论＝闪电记录/管理器无类名 RTTI）。⑤sqrt 站 0x6f87ad13＝条带体唯一站（E8 全库 150 站＝CRT 通用 thunk，勘正「唯一导入触点」读法＝导入表项唯一≠调用站唯一）；语境＝dx²+dy²→cvtps2pd→CRT sqrt（f64 域精确）→cvtsd2ss→0.001f 守卫（[0x6f956678]）→inv×0.0f z 恒 0→×[rec+0x1c]×0.5f＝quad 半宽基。⑥前段三 wrapper 直呼形（push 实参→设备单例→直呼）＋直呼体三件（基 B 保存体 73c0／基 A 保存体 7340 首 46B／矩阵槽带保存体 7260＝0x40B/槽@ctx+0x1a4 新录）＋尾段 vt 槽谱 0x50..0x98＋双计数器（[0x6fbc543c]／[0x6fbc5440]；3540 无计数器站勘正）＋通道缓存核 6530（20B/通道@ctx+0x52c）→53e0 脏标记+延迟队列＋弹回体 6250＋容器尾插 63d0。
- **验证（纯取证零码）**：探针 70/70 →摘要 `evidence/summaries/e0313p-splatstrip-ev3-static.txt`（23,249 B，双跑同哈希 `a1ad9e20a67c9a18a50d024e8fee7f125c3d498c53b5923dca44432df5728e9a`）＋`evidence_index_format` 定向（隔离通道实际输出 `6 passed; 0 failed`，exit 0）＋行尾守恒（e0313.md/tr-render.md/探针/摘要/任务记录纯 LF 守恒、台账纯 CRLF append）＋sentinel clean；零 crates/ 触碰、零 emu 台、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读；全量未跑（多窗口令 2026-12-05）。
- **收尾**：e0313.md 增补（SPLAT-STRIP-EV3）节（§A–§H：定谳六节＋未决七项＋契约增量 E13h–E13l）＋认领块续＋台账本节＋docs/tracks/tr-render.md 前沿行（第60轮转前序＋尾句消费注记）＋任务记录。共享索引 EVIDENCE.md/TRACKS.md 不在文件域＝增补 token 归收班/归属窗（R59 先例）。沿留＝回调 esi 目标实现体／resolver 16 宿主域／设备带 vt 槽体（0x60..0x98 派发目标）／53e0 冲刷体／FUN_6f87a410 填充体／[rec+0x1c] 宽度域写方——下一刀＝写码窗消费 E13h–E13l 注记升级＋运行期接线（wf 走查体 vt 槽 12 op0x14 面归驱动窗）。
### w44 第62轮（2026-12-10）＝SPLAT-STRIP-W3 纯消费写码窗：E-0313 增补（SPLAT-STRIP-EV3，第61轮）契约增量 E13h–E13l 全量消费——六槽消费序三角角色/站间 mov 十站命名/sqrt 语境半宽基/状态带 vt op 谱（不接线）＋LightningColor 域名/噪声容器勘正注记（零 REA job／零 War3.exe）

- **接手面**：增补（SPLAT-STRIP-EV3）§H 契约表 E13h–E13l 五行；对账＝EV3 §A–§G＋摘要 `evidence/summaries/e0313p-splatstrip-ev3-static.txt`（70/70，sha256 `a1ad9e20…28e9a`）＋EV2/EV3 既有在档谱。开工实核 `Game.dll` sha256 `e04d1716…`／`War3.exe` `487622df…` certutil 一致；开工台账末节＝第61轮（SPLAT-STRIP-EV3 `1e0350da` 已落库），本窗顺延认领第62轮；全库 grep 零 E13h–E13l 消费锚＝未消费确认。任务书五面字母配属与档面契约表略异（任务书②清零站↔档面 E13l 等）＝按档面 §H 表字母序为准落码，任务记录注记。
- **落码面**：`render/lightning_strip.rs`＝`StripSlotRole`/`SLOT_ROLES` 六槽三角角色表＋SLOT3/4/5_ADDR＋三普查站表（174c 恰 6/177c 恰 3/17ac 恰 4）＋`SLOT_STATE_OPS` 十站命名表＋`FRONT_SEGMENT_STATIONS`（前段恰 5 互斥）＋slot3 拷贝链/`ST_SLOT3_M_PUSH`＋slot5 装配链锚八站＋`STRIP_BODY_CC_BOUNDARY`=0x6f87b0fa＋`strip_quad_half_width`（sqrt 语境转录；常量带七锚；jbe 含无序语义）＋`DEVICE_VT_OP_SPECTRUM` 11 槽＋双计数器锚＋直呼/尾跳体四锚＋`TAIL_OP_SEQUENCE` 十站＋ABSENT_FACES 7→8（EV3 §G 余额）；`fx_env/lightning.rs`＝E13k color 字段注记升级＋生命周期十站常量＋E13l blend_buffer 注记升级（惰初始化一次性支勘正/atexit 释放器/混合环 buf=数据指针）＋锚常量块，行为面零改动。
- **验证（定向；全量未跑〔多窗口令 2026-12-05〕）**：套件 `render_splat_strip_e0313` **16→21/21**（新五测＝E13h 普查行机械解析＋角色/十站表对合＋拷贝链/装配链站序；E13i 摘要钉＋jbe 无序语义 A1–A3 位型向量〔python f32 独立预推〕；E13j vt 谱 11 槽逐行＋双计数器＋3540 无计数器钉＋尾段 op 序 seq 对合；E13k §6.1 十站去重解析＋packing 位型复钉；E13l §2 机械钉＋容器普查 2/3/2＋doc §B 句）＋同域 battle_fx_env 系 5 套件 41/41（8/8/6/12/7）＋world_entry_fxhost 27/27＋frame_host_gate 13/13＋render_splat_e0300 16/16＋evidence_index_format 6/6（均隔离通道 exit 0）＋cargo check --features render --lib EXIT=0（30 告警 HEAD 既有）＋触及三件 rustfmt 幂等＋行尾守恒（lightning_strip.rs/套件纯 LF；lightning.rs 纯 CRLF 787 守恒〔rustfmt 翻 LF 已复原〕）。班中五红如实记录并机械修正＝目标身份行前缀/§3 站短 hex/§4.2 节标题同址撞线/vt+0x50..5c 派发行在 EV2 摘要/十站 op 语义串未逐字承载碎片，修正后全绿。
- **沿留**：回调 esi 目标实现体＋resolver 16 宿主业务域；设备带 vt 槽体内部（GL 面 E-0254）；FUN_6f0e53e0 待提交队列每帧冲刷体；FUN_6f87a410 噪声填充体逐指令；[rec+0x1c] 宽度域写方；slot5 顶点装配 0x6f87ada8 以远（体尾段 ae7b..af13 加/减两支）；除数门 afcc/afd9 逐比较真值表；叶体 4+1 调用点数值向量面；驱动宿主运行期接线（wf vt 槽 12 面）。勘正候选登记＝档面「150 站」vs 摘要机械「173 站」（sqrt thunk E8 普查）＋除数门「其余替换」语句级记法——均归归属窗。
- **收尾**：e0313.md 消费注记十九＋索引行迁移一项（开发列「注记十七」段照录迁出腾预算，开发列格 80/100 段 38/39）＋EVIDENCE.md E-0313 行开发列 token＋TRACKS.md 台账渲染行 60→62＋docs/tracks/tr-render.md 前沿行两处锚定替换（第61轮转前序＋尾句消费、第62轮转前沿）＋台账本节＋任务记录 `.zcode/plans/render-splat-strip-w3-20261210.md`。零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读；共享 EVIDENCE/TRACKS 单行手术＝CR 守恒（EVIDENCE 395/395、TRACKS 78/78）；他窗在途件（menuflow/ai 系/editbox/e0279e 音频线）零触碰零卷入。
### w44 第63轮（2026-12-10）＝SPLAT-STRIP-EV4 世界渲染线纯取证窗：E-0313 增补（SPLAT-STRIP-EV4）——SPLAT-STRIP-W3 沿留移交面五项清账：①宽度域 [rec+0x1c] 写方＝SLK 域链＋FUN_6f87b390 死站／②slot5 除数门 lahf/test ah,0x44/jp 逐比较真值表〔EV3 §A 记法勘正采纳〕／③设备 vt 三表 resolve＋槽 0x64/0x68/0x78/0x98 八件转录／④待提交队列冲刷体 FUN_6f0e54f0＋触发站全谱＋apply 站双后端通道语义／⑤噪声填充体 FUN_6f87a410 逐指令＋折线/RNG 抖动语义（零桥 capstone＋本窗唯一 REA job 16 体 batch_decompile；零 War3.exe）

- **接手面**：SPLAT-STRIP-W3（第62轮 `144e4bae`）沿留移交面＋EV3 §G 项 3/4/5/6＋W3 除数门真值表（五项；EV3 §G 余项 1/2/7——回调 esi 实现体/resolver 16 宿主域/叶体数值向量面——与驱动宿主运行期接线不在范围＝原样沿留）。查库命中即引（零重复取证）：EV2/EV3 全节＋e0313m §2.4/§2.6＋e0313n §1/§2＋e0313c（EV3 §1/§2/§4＋FHRES-EV §A Q1 噪声病态面已 emu）＋e0313 行 25/69/72/286＋E-0254 事实A/B＋E-0295＋E-0328 族＋FONT-W2（FUN_6f7712e0 截断在档）＋FHRES-EV Q3（BSS RNG 槽族）。开工实核 `Game.dll` sha256 `e04d1716…`／`War3.exe` `487622df…` certutil 实跑一致；开工台账末节＝第62轮（SPLAT-STRIP-W3 已落库），本窗顺延认领第63轮；桥热投递（驱动 pid=35260，队列 0）。任务记录 `.zcode/plans/render-splat-strip-ev4-20261210.md`。
- **定谳面（探针 108/108，双跑同哈希 `f2927562…b279`，77,613 B 纯 LF）＋本窗唯一 REA job（raw `out-20261210152649-e0313q-splatstrip-ev4-bodies-v332.json` sha256 `bc5c050d…ce2a`，16 体 batch_decompile 全 ok 零 isError，447ms 热桥）**：①宽度域＝SLK 域（记录域写站恰 1＝0x6f87a3ad `movss [rec+0x1c]`∈创建体 FUN_6f87a1f0；链＝LightningData.slk Width 列→CLightningInfo row+0x24→FUN_6f764610 压栈站 0x6f764693/698→壳 FUN_6f76d450 站 0x6f76d477/47c→创建体 [ebp+0x14]→a3ad；FUN_6f87b390 setter＝E8/E9/dword 三通道零引用死站；MoveLightning 零写站＝宽度创建期定死）②除数门＝den=(TexCoordScale==±0.0f)?1.0f:TexCoordScale（lahf/test ah,0x44/jp 机械真值表四 outcome：有序非零两支∪无序＝保原值、有序等值 ±0.0 一支＝替换；**EV3 §A「无序保原值/其余替换」对有序非零两支读反＝勘正采纳，W3 勘正候选②闭合**）③设备 vt＝类层级三表（基 CGxDevice 0x6f95d738←CGxDeviceD3d 0x6f95d87c←CGxDeviceOpenGL 0x6f95d960；池名标签分配点源文件名定谳＋单例选择器 esi=1→D3d/0→GL；基类纯虚槽族 vt+0x04/0x24/0x30/0x34/0x38＝MSVCR120!_purecall）＋四槽八件转录（0x64=0x6f0e7030 三表同体 [dev+0x228]=arg／0x68=0x6f0e5bc0 计数体 ret 0x34+0x6f0eea50 D3d 绘制提交+0x6f0f17a0 GL 绘制提交／0x78=0x6f0e5c50 空 ret·D3d 0x6f0eeea0 E9 尾跳别名·0x6f0f1b60 GL 扩展门／0x98=0x6f0e5840 UV 区镜像+变更侦测→[dev+0x520]）＋wrapper 派发字节钉（35b0 inc 计数器+call [ebx+0x68]/3670 dec 计数器+尾跳 jmp [eax+0x78]＝EV3 双计数器对合）④冲刷链＝FUN_6f0e54f0 [54f0,557e) 142B 全转录（逆序排空＋脏位门 [entry+0x10]∧12B 值≠committed＋call [vt+0x04]@0x6f0e5544＋committed 回写＋[dev+0x28]=0 排空复位；设备域字段表值队列/通道队列/缓存表/committed 表）＋触发站全谱 E8 恰 2（0x6f0eaa17∈FUN_6f0ea500 设备初始化尾／0x6f0ef8d1∈FUN_6f0ef590 D3d 帧体）＋E9 恰 2（0x6f0eaa50∈FUN_6f0eaa30 每帧绘制组装末站尾跳／0x6f0ef930 同 D3d 体体尾尾跳）＋apply 站 vt+0x04 双后端（GL FUN_6f0ea310：ch0 glPolygonOffset+0x8037 门/ch1 AMBIENT_AND_DIFFUSE/ch2 EMISSION/ch3 TEXTURE_2D，ARGB÷255；D3d FUN_6f0ef170：ch0 SLOPESCALEDEPTHBIAS/ch1+2 合并 SetMaterial 0x44B/ch3 0x8f/ch4 纹理级）⑤噪声体＝FUN_6f87a410 [a410,a6bd) 685B 全转录（折线点列重填：端点 A/B→len=sqrt f64 域→n=trunc→(double)(unsigned) 惯用法修正表 {0.0,2^32}→resize n+1→端点装填→内点 lerp i×inv＋FUN_6f199400 三轴抖动 (−1,1)×NoiseScale×len；RNG 实例 0x6fbf16a0＝闪电域 BSS RNG 状态体新锚；调用普查 sqrt/trunc 恰 1、RNG 恰 3、resize 恰 1）。
- **验证（纯取证零码）**：探针 `evidence/parsers/probe_e0313q_splatstrip_ev4_static.py`（sha256 `b004516a…3c01`）108/108 →摘要 `evidence/summaries/e0313q-splatstrip-ev4-static.txt`（77,613 B，双跑同哈希 `f2927562…b279`）；零 crates/ 触碰、零 emu 台、零 War3.exe 启动/attach、零运行期探针、零视觉判读；共享索引 EVIDENCE.md/TRACKS.md 不在文件域＝增补 token 归收班窗（R168/R174 先例）。全量未跑（多窗口令 2026-12-05）。
- **勘正候选登记（归归属窗）**＝E-0254 组合链第五件「FUN_6f0e54f0」实为 E9 尾跳＋冲刷触发面新录四站（归 E-0254 归属窗收口）；Ghidra 伪码 `[-(i>>31)]` 显示形 vs 字节 `shr 0x1f` 逻辑移正向索引＝修正表读法以字节为准（raw 伪码在档）。
- **沿留**＝基 vt 纯虚槽族业务命名（GL 面 E-0254 设备带域）/35b0(ret 0x2c)→5bc0(ret 0x34) 栈参通路逐字节/FUN_6f87b390 死站成因/dev+0x18 代际戳递增方与值队列 [dev+0x04] 消费方/EV3 §G 余项 1/2/7＋驱动宿主运行期接线（wf vt 槽 12 op0x14 面归驱动窗）。
- **收尾**：e0313.md 增补（SPLAT-STRIP-EV4）节（§A–§G：定谳五节＋未决六项＋契约增量 E13m–E13q）＋认领块续＋台账本节＋docs/tracks/tr-render.md 前沿行（第62轮转前序、第63轮转前沿）＋任务记录 `.zcode/plans/render-splat-strip-ev4-20261210.md`。零 War3.exe 启动/attach、零运行期探针、零视觉判读；共享 EVIDENCE/TRACKS 单行不触。

### w44 第64轮（2026-12-11）＝SPLAT-STRIP-W4 世界渲染线纯消费写码窗：E-0313 增补（SPLAT-STRIP-EV4，第63轮 2133378f）契约增量 E13m–E13q 全量消费（EV4 §G 表五行＋EV3 §G/W3 缺席登记面六项销案；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读）

- **接手面**：EV4 §G 契约表 E13m–E13q 五行（EV4 消费移交明示「下一写码窗按 §G 契约表接线」）＋EV4 §F 沿留余额收窄。查库命中即引（零重复取证）：EV2/EV3/EV4 全节＋e0313n §1/§2＋e0313m §2.4/§2.5/§2.6＋e0313 行 25/69/72/286＋E-0295＋E-0254 事实A/B＋E-0328 族＋FONT-W2（FUN_6f7712e0 截断在档）＋FHRES-EV §A/§C。开工实核 Game.dll sha256 `e04d1716…`／War3.exe `487622df…` certutil 实跑一致；开工台账末节＝第63轮（SPLAT-STRIP-EV4 已落库 2133378f），本窗顺延认领第64轮。任务记录 `.zcode/plans/render-splat-strip-w4-20261210.md`。
- **落码面**：①E13m 宽度域＝lightning.rs width 字段注记升级（SLK 域链五锚＋**创建期定死**＝MoveLightning 族零 +0x1c 写站＋JASS native 零入口＋死站 setter 不建模）＋八锚常量块＋产品行为对拍（row.width 装填/Move 零触碰）；②E13n＝`tex_divisor` 除数门真值表转录（lahf/test ah,0x44/jp 四 outcome：有序非零∪无序保原值、有序等值 ±0.0 替换 1.0f＝EV3 §A 压缩记法勘正采纳）＋`slot5_texture_phase_matrix` 装配段（恒等三行 movdqu＋相位÷除数＋v≡start 出参缓冲就地改写 x 保留/y←−相位/z←0/pad←0＋translate_column_accum）＋SLOT5_IDENT_COPY_ROWS＋lahf/test/jp 三站锚；③E13o＝`DEVICE_VT_SLOT_BODIES` 五行（apply 0x04＋四槽三表目标体＋八件转录摘要句）＋类层级三 vtable（0x6f95d738/0x6f95d87c/0x6f95d960）＋池名标签＋安装体三站＋PURECALL_SLOTS 五槽＝thunk 0x6f771134＋派发站四钉＋UV 区三偏移＋0x228 域；④E13p＝`FN_PENDING_FLUSH_BODY`＋冲刷/回写/清脏/排空四站＋入队侧六站 re-pin＋设备域字段偏移表＋`FLUSH_TRIGGER_STATIONS` 四站（E8×2/E9×2；row[1] 宿主＝§③ 真宿主 FUN_6f0eaa30 尾跳壳非 census 线性归属）＋`APPLY_CHANNEL_SEMANTICS` 五行双后端通道语义表（GL ch0-3/D3d ch0-4；条带通道 1/2＝A<<24/全色 ARGB 施加面对合）＋GL apply 域头四 pin＋D3d 助手两锚＝设备域登记面（产品不建模）；⑤E13q＝RNG 实例 0x6fbf16a0/步进体/修正表 {0.0,2^32}/2.0f/resize/trunc 六锚＋blend_buffer/geometry_core 注记升级，行为零改动。
- **机械对拍**（期望值不取自实现输出）：除数门五 outcome 位型（3F800000/BF800000/±0→3F800000 替换/7FC00000 NaN 透传）＋slot5 三向量（A1 恒等 {40E00000,BE800000,0}／A0 零基全零／A2 [1..12] {41800000,41BE0000,41FC0000}）＋NaN 传导（0×NaN=NaN＝三轴全 NaN＝引擎 mulss 同域真实形）＋抖动两支（0x81234567→3F397532／0x01234567→BF397532）＝python f32 独立预推。
- **班中修正实录（四红如实）**＝压栈序句在详情档不在摘要（补 §1.5 四压栈 pin＋改读档面）／NaN 断言初版「x 不受扰」错（0×NaN=NaN 引擎真实形→改三轴 is_nan）／E-0254 勘正候选句被加粗切断（摘要取「组合末站精化」句＋档面句改读档）／混合环·病态两句摘要换行断开（改读档面）——机械修正后绿；编译面＝宽档字面 0x6f0e_eeea0 笔误两处（产品/测试各一）当场修。
- **验证（定向；全量未跑〔多窗口令 2026-12-05〕）**：套件 `render_splat_strip_e0313` 21→26/26（新五测 width_domain_slk_chain_e13m/slot5_divisor_gate_truth_table_e13n/device_vt_slot_bodies_e13o/pending_flush_chain_e13p/noise_fill_body_e13q＋SUM_Q 108/108＋sha256 `f2927562…b279` 钉＋absent_faces 按 EV4 §F 余额改写）＋同域 battle_fx_env 系 5 套件 41/41（8/8/6/12/7）＋render_splat_e0300 16/16（均 .local/run_test_temp.sh 隔离通道实际输出 exit 0）＋cargo check -p war3 --features render --lib EXIT=0（1 告警＝erefs∈prmaps_patrol.rs＝GAME-TICK-W 在库件非本窗面）＋触及三件 rustfmt 幂等＋行尾守恒（lightning_strip.rs/套件纯 LF 1628/2756、lightning.rs 纯 CRLF 870 守恒〔rustfmt 翻 LF 已按行尾守卫配方复原〕）。
- **收尾**：e0313.md 消费注记二十（LF 追加 1584→1593）＋台账本节＋docs/tracks/tr-render.md 前沿行（第63轮转前序、第64轮转前沿）＋EVIDENCE.md E-0313 开发列单行手术（迁「注记十八」段照录腾预算）＋TRACKS.md 台账渲染行 62→64＋任务记录。号位＝开工实读台账末节第63轮顺延实取第64轮。沿留移交＝回调 esi 实现体/resolver 16 宿主/vt 其余七槽内部＋基类槽业务命名/35b0→5bc0 栈参逐字节/slot5 尾段 0x6f87ada8 以远＋叶体数值向量面/b390 死站成因/dev+0x18 代际戳递增方＋值队列消费方/驱动宿主运行期接线（wf vt 槽 12 op0x14 面归驱动窗）＝EV4 §F 原样。文件域＝lightning_strip.rs＋lightning.rs＋render_splat_strip_e0313.rs＋e0313.md＋EVIDENCE.md＋TRACKS.md＋tr-render.md＋台账＋任务记录九件；他窗在途件（menuflow cornerseq/maplist/editbox＝menu-lobby-textx 在途、cornerseq/maplist）零触碰零卷入；零 dist/.local 入仓；全量未跑（多窗口令 2026-12-05）。
### w44 第65轮（2026-12-11）＝SPLAT-STRIP-EV5 世界渲染线纯取证窗：E-0313 增补（SPLAT-STRIP-EV5）——SPLAT-STRIP-EV4 沿留移交面六项清账：①基 vt 纯虚槽族业务命名＝五槽 resolve 双后端对偶（slot9 窗口句柄 getter／slot12 渲染目标矩形 getter／slot13 客户区屏幕坐标 getter／slot14 设备面有效/恢复门）／②35b0(ret 0x2c)→5bc0(ret 0x34) 栈参通路逐字节（13 重推映射＋双后端 call-5bc0 头站）／③FUN_6f87b390 死站成因定谳＝未接线 API 残留（家族 wiring 图十件零接线）／④dev+0x18＝深度栈计数定谳〔EV4「代际戳」勘正候选〕＋递增方 63d0/递减方 6250＋值队列消费方＝弹回体 FUN_6f0e6250／⑤EV3 §G 余项 1/2/7＝回调 esi 目标实现体（0x6f6b7310×6/NULL×8/0x6f6246f0/0x6f624870＝对象挂接端点供给回调族）·resolver 16 宿主域表（WidgetDamageData 域锚）·叶体 4+1 数值向量面（push slot3 恰 4 站＝4 调 4 推）／⑥驱动宿主运行期接线面登记续载（零桥 capstone 单通道＋零 REA job；零 War3.exe）
- **接手面**：EV4 §F 未决六项＋W4（第64轮 `42dd879d`）缺席登记面余额。查库命中即引（零重复取证）：EV2 §B/§E＋EV3 §A/§D/§G＋EV4 全节＋e0313m §B＋e0313 行 25/69/72/286＋E-0106 ③§⑩§⑪（基表锚/OGL 45 槽/COL-TD/gamma 链 GetDC 域）＋E-0175（D3d 表 45 槽）＋E-0226（D3d 槽12/13/14 命名在档）＋E-0300（GL 槽14 视口面积门）＋E-0011。开工实核 Game.dll sha256 `e04d1716…`／War3.exe `487622df…` certutil 实跑一致；开工台账末节＝第64轮（SPLAT-STRIP-W4 已落库），本窗顺延认领第65轮。**零 REA job＝全部定谳面字节级可证（EV3 先例）**。任务书⑤括号与档面不符（sqrt/站间 mov/噪声域＝EV3 已闭）＝按 EV4 §F 项5 原文为准（任务记录注记）。任务记录 `.zcode/plans/render-splat-strip-ev5-20261211.md`。
- **定谳面（探针 121/121，双跑同哈希 `cd8649bc…57ddf`，46,479 B 纯 LF；探针 sha256 `0ed6656b…33195`）**：①五槽业务命名＝slot9 GL `mov eax,[ecx+0x578]`（+0x578=GetDC 实参域=USER32!GetDC 站 0x6f0e78b9 IAT 直读）/D3d `mov eax,[ecx+0x574]`（+0x574=MapWindowPoints 源窗口，E-0226 同址）；slot12 GL＝dev+0xbe4 视口矩形 movdqu 拷出参（D3d 对偶=+0x720 直拷）；slot13 GL＝+0xbf0/+0xbec 截断→USER32!MapWindowPoints（站 0x6f0e7486 IAT 直读，D3d 对偶 E-0226）；slot14 GL＝视口面积>1.0f comiss+seta 布尔（D3d 对偶=TestCooperativeLevel+最小化门+Reset 链）＝设备面有效/恢复门；RTTI 型名串三件（`.?AVCGxDevice@@` TD+8 锚＋D3d/`OpenGl` 小写 l）②35b0→5bc0＝调用点 11 栈参 {0xc,0×6,[esi+0x6c],8,0,0}＋寄存器 ecx=[esi+0x5c]/edx=[esi+0x60]→wrapper 零归一五对（cmove）→13 重推（入口 ecx→callee [ebp+8]/入口 edx→[ebp+0xc]/a1..a11→[ebp+0x10..0x34]）→基类体 5bc0 只消费首参 `add [dev+0x5c],eax` ret 0x34＝计数体（业务读方沿留）＋D3d 头站 0x6f0eeab0/GL 头站 0x6f0f17d1 先调基③b390 死站＝四通道零（E8/E9/0F8x 补通道/dword）＋家族 wiring 图＝[b130..b390] 活体三件（b1e0←sister 壳/b200←resolver 壳/b310←创建体）死体十件（b130/b180/b1b0/b1d0/b230/b250/b290/b2b0/b2d0/b390 E8 零＋dword 零）＝系统性残留面；非内联（无 caller 可内联）非替换（无同语义替身）＝**未接线 API 残留**（版本对比单基线不可测登记）④dev+0x18＝**深度栈计数**（深度栈容器 +0x14 {+14 cap,+18 count,+1c array}；递增方＝FUN_6f0e63d0 压栈体 [dev+0x18]++ 站 0x6f0e6415（压入值=[dev+0x8] 值队列计数＝标记）；递减方＝FUN_6f0e6250 弹回体站 0x6f0e63bb；wrapper 36d0/36c0 caller 全谱 9/8 站＝走查带 0x6f13axxx×5＋0x6f19bxxx×2＋0x6f2d7xxx＋条带 b052/b0cf 状态括号）；值队列消费方＝**FUN_6f0e6250 弹回体**（373B 全转录：值队列 [dev+0x0c] 逆序回放至标记→通道缓存值/深度回写＋脏位复置＋通道再入队→54f0 再施加＝状态弹回闭环；设备域容器布局补域表＋0x10/+0x30 granularity＋值队列条目 {+0 通道,+4 12B 值,+0x10 入队深度}）⑤回调 esi 目标实现体＝分派协议 re-pin（签名 (ecx=ctx,edx=&start 出参,栈=&end 出参)）＋16 站 edx 源表＝**{0x6f6b7310×6, NULL×8, 0x6f6246f0×1, 0x6f624870×1}**（mov edx,imm32 八站+xor edx,edx 八站字节钉）＋三体同构＝句柄对 [ctx+0x24∧0x28]/[0x30∧0x34]→FUN_6f044150→虚调用取点（vt+0x7c/vt+0xb8/+0xe4）→movq 12B 写回＝**对象挂接端点供给回调族**（NULL=直通）；resolver 16 宿主域表（安装宿主＋含宿主两级：0x6f4cb340/4d2880〔含 4d2740 292B〕/503c30/508e20〔含 508540 1597B〕/5d6ac0/ae0/5dc220+240〔含 5dc110〕/629a90+ab0+ad0〔含 628c40〕/62f510+530+550 三小壳/6b8460〔含 6b81c0 183B〕/6b9a50〔含 6b9940〕）；域锚＝0x6f6b81c0 内 3×push 0x6fbb1e7c＝`.?AUWidgetDamageData@@` 型名串⇒widget 伤害数据域，其余零串锚登记不越证；叶体 4+1＝push m=&slot3 恰 4 站（abdd/ac9b/af3f/af49）＝4 调 4 推 1:1＋四站出参/写回接线（ac67→[esp+0x3c..0x44] start 出参/acad→段向量差分/af44→双写 rec+0x60 域/af8f→折线点列回写）＋b041 站（M=slot5 afef/v=&[esp+0x3c]）⑥驱动宿主运行期接线＝登记续载（归驱动窗零工作）。
- **勘正候选（归 EV4 归属窗，登记两件）**＝①EV4 §4.1/§F4「dev+0x18 代际戳/代际门」→深度栈计数/同深度去重门（53e0 门 0x6f0e5458＝同深度不重复入队）；②EV4 §4.2 pin「0x6f0e54bf＝值队列条目+0x10 代际写入」→54bb/54bf 实为通道缓存表条目写；值队列条目深度写入＝0x6f0e54c8 `mov [ebx+0xc],eax`（EV4 §D 54c8 地址正确）。
- **验证（纯取证零码）**：探针 `evidence/parsers/probe_e0313r_splatstrip_ev5_static.py` 121/121 →摘要 `evidence/summaries/e0313r-splatstrip-ev5-static.txt`；零 REA job、零 emu 台、零 `crates/` 触碰、零 War3.exe 启动/attach、零运行期探针、零视觉判读；共享索引 EVIDENCE.md/TRACKS.md 不在文件域＝增补 token 归收班窗（R168/R174 先例）。全量未跑（多窗口令 2026-12-05）。
- **收尾**：e0313.md 增补（SPLAT-STRIP-EV5）节（§A–§H：定谳六节＋未决六项＋契约增量 E13r–E13w）＋台账本节＋docs/tracks/tr-render.md 前沿行（第64轮转前序、第65轮转前沿）＋任务记录 `.zcode/plans/render-splat-strip-ev5-20261211.md`。号位＝开工实读台账末节第63轮＋W4 第64轮班中落库（42dd879d）＝顺延实取第65轮（开工时预读第64轮 W4 在途、落库时序核于收尾）。沿留移交＝[dev+0x5c] 累计值业务读方／回调三体虚槽属主类与业务名（对象域）／resolver 其余宿主域归类／驱动宿主运行期接线（归驱动窗）／GL slot13 体 4dd 以远零碎＝EV5 §G 原样。文件域＝e0313.md＋台账＋tr-render.md＋任务记录＋probe/摘要两件；他窗在途件（menuflow 系 menu-lobby-textx、e0231ws12 取证窗 evidence/raw 五件+探针+摘要）零触碰零卷入；零 dist/.local 入仓；全量未跑（多窗口令 2026-12-05）。
### w44 第66轮（2026-12-11）＝SPLAT-STRIP-W5 世界渲染线纯消费写码窗：E-0313 增补（SPLAT-STRIP-EV5，第65轮 1712cd68）契约增量 E13r–E13w 全量消费（EV5 §H 表六行；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读）

- **接手面**：EV5 §H 契约表 E13r–E13w 六行＋EV5 §G 沿留余额收窄。查库命中即引（零重复取证）：EV5 §A–§H 全节＋摘要 `evidence/summaries/e0313r-splatstrip-ev5-static.txt`（121/121，sha256 `cd8649bc…57ddf` 本机复算一致）＋EV2/EV3/EV4 既有谱。开工实核 Game.dll sha256 `e04d1716…`／War3.exe `487622df…` certutil 一致；开工台账末节＝第65轮（SPLAT-STRIP-EV5 已落库 1712cd68），本窗顺延认领第66轮；全库 grep 零 E13r–E13w 消费锚＝未消费确认。任务记录 `.zcode/plans/render-splat-strip-w5-20261211.md`。
- **落码面**：①E13r＝`render/lightning_strip.rs` 新 `DEVICE_VT_SLOT_RESOLVE` 五槽业务命名表（slot1 apply／slot9 GetWindowHandle＝hWnd getter 双域偏移 `DEVICE_FIELD_HWND_GL/D3D` 0x578/0x574＋GetDC 链体三锚 0x6f0e78b0/b3/b9＋slot12 GetRenderTargetRect＋slot13 GetClientScreenOrigin＋`ST_MAPWINDOWPOINTS_CALL` 0x6f0e7486＋slot14 CheckDeviceSurface＋`ST_SURFACE_GATE_COMISS/SETA` 两锚）＋RTTI 型名串三件锚（0x6fb7e454/48c/4a8）；②E13s＝`ST_DRAW_CALL_SITE` 0x6f87b0b5＋wrapper inc/清栈尾两站＋`DRAW_SUBMIT_CALL_ARGS` 11 栈参表＋`DRAW_SUBMIT_ZERO_NORM_PAIRS` 零归一五对（cmove 语义转录 `draw_submit_arg_zero_norm`，设备带不接线）＋`DRAW_SUBMIT_CALLEE_MAP` 13 参映射＋基类体 `FN_DRAW_SUBMIT_BASE_BODY` 13B 三锚（add 01415c/ret c23400/[dev+0x5c] 累计＝读方沿留）＋双后端 call-5bc0 头站两钉（0x6f0eeab0/0x6f0f17d1）；③E13t＝`fx_env/lightning.rs` `FN_WIDTH_SETTER_DEAD` 注记定谳（未接线 API 残留四支：非内联/非替换/选择性接线/版本对比不越证）＋`WIDTH_SETTER_FAMILY_WIRING` 家族 wiring 13 行表＋死站体写站 `ST_WIDTH_WRITE_DEAD_BODY` 0x6f87b398＋`WIDTH_READ_STATIONS` 读站五站＝width 字段注记升级；④E13u＝dev+0x18 深度栈计数定谳采纳（常量改名 `DEVICE_FIELD_DEPTH_CAP/COUNT/ARRAY`＋`ST_ENQUEUE_DEPTH_DEDUP_GATE` 同深度去重门＋54bb/54bf 站归属勘正采纳＝`ST_ENQUEUE_CACHE_ENTRY_WRITE`、值队列条目深度写入新站 `ST_ENQUEUE_VALQUEUE_DEPTH_WRITE` 0x6f0e54c8＋读出站 0x6f0e54c5）＋压栈体/弹回体注记升级（弹回体＝值队列消费方：逆序回放至标记→通道缓存值/深度回写＋脏位复置＋通道再入队→54f0 再施加＝状态弹回复原闭环）＋站钉十三枚＋`DEPTH_PUSH_WRAPPER_CALLERS`/`DEPTH_POP_WRAPPER_CALLERS` 全谱 9/8 站＋容器布局补域（值队列/通道队列 granularity 0x10/0x30＋深度栈三域 0x14/0x18/0x1c）；⑤E13v＝`lightning.rs` 新 `STRIP_CALLBACK_TARGET_STATIONS` 16 站目标表（计数 6/8/1/1 对合）＋`FN_STRIP_CALLBACK_MAIN/B/C`＋`FN_CB_HANDLE_RESOLVE`＋helper A/B 六锚＋`RESOLVER_HOST_TABLE` 16 宿主域表＋`ADDR_WIDGET_DAMAGE_DATA_NAME` 0x6fbb1e7c/`RESOLVER_HOST_DAMAGE_DOMAIN` 0x6f6b81c0 域锚＋`lightning_strip.rs` 分派协议补钉两站（0x6f87a9ee/0x6f87aa16）＋strip_callback 字段注记升级（目标集四件＋挂接端点供给语义＋NULL 直通；产品 transform＝显式 resolver 注入口径非引擎复刻不变）；⑥E13w＝`LEAF_M_PUSH_STATIONS` 恰 4 站＋`LEAF_XFORM_CALL_STATIONS` 1:1＋`ST_LEAF_GENPT_LOAD` ac64＋`ST_LEAF_TRANSLATE_CALL/M_SLOT5` b041/afef（M=&slot5 对合）＋`LEAF_CALL_WIRING` 四站出参/写回接线表＝不接线登记面。
- **机械对拍**（期望值不取自实现输出）：callee 槽映射 python push 序×cdecl 独立预推（ecx_in→0x8/edx_in→0xc/a1→0x10/a11′→0x38；n=13/ret 0x34=52B=13 dword 自洽）＋零归一真值表 V1–V5＋slot14 GL 面积门四向量（全零假/恰 1.0 假〔seta＝严格 above〕/640×480 真/NaN 假〔comiss 无序〕）＝python 独立预推。
- **勘正采纳与候选登记**：①E13u 两件按 EV5 §D 定谳采纳（常量改名三件＋54c8 新站；候选归属仍归 EV4 归属窗＝EV5 §G6 消费面对账）；②**callee 槽映射端点勘正候选（归 EV5 归属窗）**＝摘要 §2.3 表与详情档 §B「a1..a11→[ebp+0x10..0x34]」端点写 0x34，机械推导双约束（13 push cdecl 末 push＝最低址＋ret 0x34=52B=13 dword）定 a11′=[ebp+0x38]（产品表按 0x38 落码＋注记，不改证据档字节；W44 修正表「读法以字节为准」先例）；③摘要 §2.2 节题「零归一四对」＝笔误（列值恰五对，详情档 §B「零归一五对」为准）。
- **班中实录（两红如实）**＝套件首跑 1 红＝本窗自洽断言算式笔误（0x34×4 vs 0x34 即 52；自检红先核自己钉值实例）机械修正后绿；导入块一处笔误（不存在符号）当场修。
- **验证（定向；全量未跑〔多窗口令 2026-12-05〕）**：套件 `render_splat_strip_e0313` **26→32/32**（新六测 device_vt_slot_resolve_e13r/draw_submit_stack_path_e13s/width_setter_dead_cause_e13t/depth_stack_pop_body_e13u/callback_target_set_resolver_hosts_e13v/leaf_vector_wiring_e13w；SUM_R 121/121＋sha256 `cd8649bc…57ddf`＋探针 0ed6656b…33195 钉＋absent_faces_declared 按 EV5 §G 余额改写）＋同域 battle_fx_env 系 5 套件 **41/41**（8/8/6/12/7 与 W4 基线持平）＋render_splat_e0300 **16/16**（均 .local/run_test_temp.sh 隔离通道实际输出 exit 0）＋cargo check -p war3 --features render --lib EXIT=0（1 告警＝erefs∈prmaps_patrol.rs＝GAME-TICK-W 在库件非本窗面）＋触及三件 rustfmt 幂等＋行尾守恒（lightning_strip.rs 纯 LF 1973、lightning.rs 纯 CRLF 1216 守恒、套件纯 LF 3645）。
- **收尾**：e0313.md 消费注记廿一＋索引行迁移一项（开发列「注记十九」段照录迁出腾预算；LF 追加 1659→1667）＋EVIDENCE.md E-0313 开发列单行手术（W5 token 入列；开发列格 81/100 段 40/50）＋TRACKS.md 台账指针行 64→66＋docs/tracks/tr-render.md 前沿行两处锚定替换（第65轮转前序＋尾句消费、第66轮转前沿；纯 LF 13 行守恒）＋台账本节＋任务记录。号位＝开工实读台账末节第65轮顺延实取第66轮。文件域九件＝lightning_strip.rs/lightning.rs/render_splat_strip_e0313.rs/e0313.md/EVIDENCE.md/TRACKS.md/tr-render.md/台账/任务记录；他窗在途件（menuflow cornerseq/maplist/editbox M＝menu-lobby-textx/focus4 系在途、e0231ws12 取证窗 evidence/raw 五件+probe+摘要、focus4b_tests 未跟踪件）零触碰零卷入；零 evidence/（raw/summaries/parsers）触碰、零 dist/.local 入仓面（无探索脚本）、零 menu_resolution_*、零两份 loadchain-accept 任务记录、零 menu-lobby-textx 任务记录、零 world_events/tick/ai 系、零 camstate/glue campaign/font/soundinfo、零 worktree；沿留移交＝EV5 §G 原样（[dev+0x5c] 业务读方/回调三体虚槽属主类/resolver 其余宿主域归类/驱动宿主运行期接线归驱动窗/GL slot13 体 4dd 以远）＋slot5 尾段 0x6f87ada8 以远（EV3 §G7）；全量未跑（多窗口令 2026-12-05）。
### w44 第67轮（2026-12-11）＝SPLAT-STRIP-EV6 世界渲染线纯取证窗：E-0313 增补（SPLAT-STRIP-EV6）——SPLAT-STRIP-EV5 §G 余额＋W5 缺席登记面六项清账：①[dev+0x5c] 累计值业务读方链定谳（写站双件 5bc6/5bff＋帧统计滚动体 5b40＋索引 getter 5b30＋公开 thunk 3510＋E8 三 caller 索引谱 {1,7,7}＝FPS 显示链＋索引 2 零业务读方负结论）／②回调三体虚槽属主类 RTTI 定谳（取点接口类 CUnit＋中间解析类 CAgentBaseAbs＋安装父类八族）／③resolver 16 宿主域归类＝八族×(安装槽 vt+0x9c＋NULL 槽 vt+0xa0) 全表定名／④GL slot13 体界勘正候选＋主窗创建体 [dev+0x578] HWND 写站新锚／⑤slot5 尾段 [ada8,af3f) 245B 转录／⑥宽度域读站五站逐站定性（零桥 capstone＋活档直读；零 REA job；零 War3.exe）
- **接手面**：EV5 §G 未决六项＋W5（第66轮 `50c6bca9`）缺席登记面余额＋EV3 第61轮沿留「slot5 尾段 0x6f87ada8 以远」＋W4 新录读站五站。查库命中即引（零重复取证）：E-0234＋E-0174（帧统计滚动体在档名）＋E-0106（基表 slot17/单例带/修正表）＋E-0139（设备单例）＋E-0056（重启路径真身）＋E-0018＋E-0240（**CUnit vtable 0x6fa4a704/COL 0x6fac2c58 在档互证**）＋E-0256＋E-0250（行37/45/312/715/840 五锚）＋E-0253＋WSIM-EV5（FUN_6f037350 双表解析器）＋E-0011＋E-0328 族。开工实核 Game.dll sha256 `e04d1716…`／War3.exe `487622df…` certutil 实跑一致；开工台账末节＝第66轮（SPLAT-STRIP-W5 已落库），本窗顺延认领第67轮。**零 REA job＝全部定谳面字节级可证（EV3/EV5 先例）**。任务记录 `.zcode/plans/render-splat-strip-ev6-20261211.md`。
- **定谳面（探针 229/229，双跑同哈希 `4cf92ee766350d8b…34f7`，11,973 B 纯 LF；探针 sha256 `fe012327…4e475`）**：①[dev+0x5c] 读方链＝写站双件（0x6f0e5bc6 基体 slot26＋**0x6f0e5bff∈FUN_6f0e5bf0 新站 slot31**（vt+0x7c 基表目标）：+0x5c+=a1→call 5b70→+0x60+=ret→+0x64++→ret 0x14，E8 caller 恰 2＝双后端绘制提交体内 0x6f0eed1c/0x6f0f192d）＋计数块族（helper FUN_6f0e5b70＝a2/tbl1[a1]−tbl2[a1]，表 {1,2,1,3}/{0,0,1,0}；slot27 存值器 [dev+0x74/0x78]；slot28 5ba0 增量累加）＋滚动体 FUN_6f0e5b40（8×[+0x54+i*4]→[+0x34+i*4]＋清零＋[+0x58]←[+0x38]；快照映射 +0x3c=绘制提交量=索引 2/+0x50=世纪秒；唯一 caller 0x6f0e66da∈帧调度体 FUN_6f0e65a0）＋调度体头段（inc [+0x58] 帧计数/时间查询 FUN_6f0e6da0 128 项环/[+0x54]=trunc(t+0.5f)/**[+0x70]=trunc(t×100+0.005f) 世纪秒钟**/走查 [+0x540/544] 列表几何量累加 [+0x68]→×1.3f [0x6f95d804]→trunc 回写）＋索引 getter FUN_6f0e5b30（`mov eax,[ecx+eax*4+0x34]`）＋公开 thunk FUN_6f0e3510＋**E8 全谱恰 3 caller 索引谱 {1,7,7}**（0x6f139001∈FUN_6f138ff0 索引 1 帧计数去重门＋15000 巡检门→FUN_6f0e2df0 重启链；0x6f3424b9/0x6f3b0c0d 索引 7 世纪秒÷100.0f＝**FPS 显示格式化链**，格式串 `" FPS: %-4.1f"`@[0x6f994008]、节流门 [0x6fbe6e4c] 10s/250ms）；**负结论＝索引 2 全 .text 零业务读方＝[dev+0x5c] 累计值生命周期单帧无静态消费者**。②回调属主类 RTTI＝三体全长（body1 565B/body2 378B/body3 343B）＋FUN_6f044150 27B（`[agent+0x54]` CUnit 取链站 0x6f044164）＋FUN_6f667a80 87B 单位有效性门（'lga+' 标签门 0x2b61676c＋unit slot7 'u3sw+' 型签对 0x2b773375＋[unit+0x5c]&0x100 旗门）＋**CUnit vftable 0x6fa4a704**（slot7 'u3sw+' getter 0x6f66adb0/slot40 取 id/slot46 位置提供者 0x6f668da0=lea [ecx+0x164] E-0250 行840 对合/slot57 速度/slot70 混合）＋**CAgentBaseAbs vftable 0x6f95288c**（'lga+'+'aga+' 双标签构造站 0x6f03a1cb，池标签串=RTTI 名）＋body1＝**ctx->vt+0x7c 多态端点派发＋双端点 CUnit 链**/body2＝FUN_6f66edb0 插值快路优先/body3＝无校验直走＝**单位挂接端点供给回调族**（两端点逐帧跟随两 CUnit 插值渲染位置）。③resolver 16 宿主＝安装协议 FUN_6f76f5a0(ecx=句柄,edx=回调/NULL,栈=父 this)＋**壳零 E8 caller＝壳本身是父类 vt 槽体**（.rdata 反扫八对相邻双槽 body@+0x9c/NULL@+0xa0，body 槽前驱共享 0x6f6b2b50）→**八族 RTTI 全定名：CEffectChainLightning/CMissileSpiritLink/CMissileDrain/CMissileForkedLightning/CMissileLightningAttack/CMissileManaBurn/CMissileManaFlare/CRopeBase**＝弹道/特效闪电族全表（EV5「域归类不越证」销案）。④slot13 体界定谳 [0x6f0e7440,0x6f0e74da) 154B 实体（EV5「[440,4dd) 157B」含 4B int3 填充＝勘正候选归 EV5 归属窗）＋0x6f0e74e0 主窗创建体新锚（call FUN_6f0e7d10 站 0x6f0e750d＋**[dev+0x578]=eax HWND 写站 0x6f0e7512**＝slot9 读域写方）。⑤slot5 尾段 [ada8,af3f) 245B＝首行消费段/第二顶点行（ade0）/±支双 12B 顶点写（ae61→movq [vc+edx−0xc]/aebe→movq [vc+edx]，×0.5f）＋折叠点游标拷贝＋循环门 jb 0x6f87ac94（0x6f87af2f）＋游标 +0x18（0x6f87aed2）＋出口装载（[edi+0x54]/[edi+0x60]/push 0x6fbf174c af3f/af49→af44/af8f 叶体）。⑥读站五站定性＝a312 **缺省宽度门**（[esi+0x1c] test→0 走 0x6f87a31c 自算支＝SLK 宽度缺省语义定谳）/ad58 首行半宽基（EV3 §D 对合）/ade0 第二行负向/ae61 +支/aebe −支＝quad 两行×±支四枚消费全谱。
- **勘正候选（归 EV5 归属窗）**＝slot13 体界记法「[0x6f0e7440,0x6f0e74dd) 157B」→实体 [0x6f0e7440,0x6f0e74da) 154B（§D；4dd 以远零碎＝销案）。
- **验证（纯取证零码）**：探针 `evidence/parsers/probe_e0313s_splatstrip_ev6_static.py`（229/229）→摘要 `evidence/summaries/e0313s-splatstrip-ev6-static.txt`（双跑同哈希）；零 REA job、零 emu 台、零 `crates/` 触碰、零 War3.exe 启动/attach、零运行期探针、零视觉判读；共享索引 EVIDENCE.md/TRACKS.md 不在文件域＝增补 token 归收班窗（R168/R174/EV5 先例）。全量未跑（多窗口令 2026-12-05）。
- **收尾**：e0313.md 增补（SPLAT-STRIP-EV6）节（§A–§H：定谳六节＋未决九项＋契约增量 E13x–E13ac；纯 LF 1667→1751 追加守恒）＋台账本节＋docs/tracks/tr-render.md 前沿行（第66轮转前序、第67轮转前沿）＋任务记录 `.zcode/plans/render-splat-strip-ev6-20261211.md`。号位＝开工实读台账末节第66轮顺延实取第67轮。沿留移交＝FUN_6f6b2b50 共享前驱体/FUN_6f76f5a0 安装体真身/CAgentBaseAbs+0x54 写方族/FUN_6f66edb0 后半段变换链/八族 vtable 其余槽/巡检节流器业务名（登记不越证）/设备带登记面（产品不建模）/驱动宿主运行期接线（EV5 §F 原样）。文件域＝e0313.md＋台账＋tr-render.md＋任务记录＋probe/摘要两件；他窗在途件（menuflow cornerseq/maplist/editbox M＋fdf/font/render atlas-text 系 M＝外部菜单窗在途、e0339 系新件＝对局窗在途）零触碰零卷入；零 dist/.local 入仓面（探索脚本 .local/render-splat-strip-ev6/ 不入仓）；全量未跑（多窗口令 2026-12-05）。
### w44 第68轮（2026-12-11）＝SPLAT-STRIP-W6 世界渲染线纯消费写码窗：E-0313 增补（SPLAT-STRIP-EV6，第67轮 `4cf92ee7`）契约增量 E13x–E13ac 全量消费（EV6 §H 表六行；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读）

- **接手面**：EV6 §H 契约表 E13x–E13ac 六行＋EV6 §G 未决/沿留余额＋W5（第66轮 `50c6bca9`）缺席登记面余额（[dev+0x5c] 业务读方／回调三体属主类／resolver 其余宿主域／slot5 尾段／slot13 体 4dd 以远）。查库命中即引（零重复取证）：EV6 §A–§H 全节＋摘要 `evidence/summaries/e0313s-splatstrip-ev6-static.txt`（229/229，sha256 `4cf92ee766350d8bff2b4d11b485c4704eb25c723e7bac7c929d9f54d99234f7` 本机复算一致；探针 `probe_e0313s_splatstrip_ev6_static.py` sha256 `fe012327…4e475` 复算一致）＋EV2–EV5 既有谱＋`e0313.md` 共享锚（E-0011／E-0017 族）。开工实核 Game.dll sha256 `e04d1716…0c3a`／War3.exe `487622df…5e0f2` certutil 实跑一致；开工 HEAD `28c58cf4`；开工台账末节＝第67轮（SPLAT-STRIP-EV6 已落库），本窗顺延认领第68轮；全库 grep 零 E13x–E13ac 消费锚＝未消费确认。任务记录 `.zcode/plans/render-splat-strip-w6-20261211.md`。
- **落码面（行为面零改动；设备带与尾段站面＝登记面产品不建模）**：①E13x＝`render/lightning_strip.rs` 读方链常量族 `ST_BASE_BODY_SECOND_ACC_ADD` 0x6f0e5bff＋`FN_DRAW_SUBMIT_SECOND_ACC` 0x6f0e5bf0（36B／slot31 vt+0x7c 基表目标）＋`FN_TICK_NORM_HELPER` 0x6f0e5b70＋双表 `TICK_DIVISOR_TABLE`{1,2,1,3}／`TICK_BASE_TABLE`{0,0,1,0}＋`FN_TICK_PAIR_STORE` 0x6f0e5bd0／`FN_TICK_DELTA_ACCUM` 0x6f0e5ba0＋`DEVICE_FIELD_TICK_PAIR_A/B`＋`FN_FRAME_STAT_ROLL` 0x6f0e5b40（唯一 caller 0x6f0e66da∈帧调度体 0x6f0e65a0）＋`FRAME_STAT_SNAPSHOT_WINDOW` 八槽（0x34..0x50 值/映射双栏）＋`FRAME_STAT_SNAPSHOT_INDEX_DRAW_SUBMIT`＝2＋帧调度体头段七站（`ST_FRAME_SCHED_FRAME_COUNT_INC`／`ST_FRAME_SCHED_TIME_TRUNC`／`ST_FRAME_SCHED_CENTISEC`／几何量三站＋回写）＋`FN_FRAME_TIME_QUERY`＋`ADDR_F32_1_3`／`ADDR_F32_0_005`＋`FN_FRAME_STAT_GETTER` 0x6f0e5b30＋thunk 0x6f0e3510＋`FRAME_STAT_GETTER_CALLERS` 三站索引谱 {1,7,7}（0x6f139001 索引 1 帧计数去重＋15000 巡检门／0x6f3424b9／0x6f3b0c0d 索引 7 世纪秒÷100.0f＝FPS 显示链）＋`ADDR_FPS_FORMAT_STRING` 0x6f994008／`ADDR_MEM_FORMAT_STRING`＋`ADDR_FPS_THROTTLE_GATE`＋`FPS_THROTTLE_LONG_MS/SHORT_MS`＋`PATROL_GATE_THRESHOLD` 15000＋`FN_DRAW_SUBMIT_BASE_BODY` 注记升级（计数体读方链定谳句＋索引 2 全 .text 零业务读方负结论）；②E13y＝`fx_env/lightning.rs` `STRIP_CALLBACK_BODY_BOUNDS` 三体（565／378／343B）＋`ST_CB_AGENT_TO_UNIT` 0x6f044164＋`FN_CB_UNIT_VALIDITY_GATE` 0x6f667a80（87B）＋`TAG_CLASS_AGENT_BASE`／`TAG_CLASS_AGENT_BASE_ALT`／`TAG_UNIT_TYPE_SIGNATURE`＋`FN_UNIT_TYPE_SIGNATURE_GETTER`／`ST_UNIT_FLAG_GATE`＋`RTTI_CUNIT_VFTABLE/COL/TD` 三锚＋`CUNIT_VT_SLOT_SPECTRUM` 七槽＋`FN_UNIT_POSITION_PROVIDER`／`UNIT_POSITION_MEMBER_OFF` 0x164＋`RTTI_CAGENTBASEABS_VFTABLE/COL`＋`ADDR_CA_AGENT_BASE_RTTI_NAME`＋三构造站＋`CA_FIELD_UNIT_PTR` 0x54＋`CB_CTX_ENDPOINT_DISPATCH_SLOT` 0x7c；`strip_callback` 字段注记升级（属主类三定名＋业务名＝单位挂接端点供给回调族）；③E13z＝`ResolverHostRow.family` 列（16 行逐行族名）＋`RESOLVER_HOST_FAMILIES` 八族（RTTI／双壳／双槽／COL）＋`PANEL_INSTALL_OFFSETS`{0x78,0xb4,0xa0}＋`FN_INSTALL_SLOT_SHARED_PRED` 0x6f6b2b50＋表注记升级（归类定谳＝EV5「不越证」销案）；④E13aa＝`lightning_strip.rs` `GL_SLOT13_BODY_BEGIN/END/LEN`（[0x6f0e7440,0x6f0e74da)＝154B）＋`ST_GL_SLOT13_RET4` 0x6f0e74d7＋`FN_MAIN_WINDOW_CREATE_BODY` 0x6f0e74e0＋`ST_MAIN_WINDOW_CREATE_CALL` 0x6f0e750d／`ST_MAIN_WINDOW_FLAG_SET` 0x6f0e7501／`ADDR_MAIN_WINDOW_FLAG` 0x6fbc546c＋`ST_DEVICE_HWND_WRITE` 0x6f0e7512（`mov [edi+0x578],eax`＝slot9 hWnd 域写方新锚）＋`DEVICE_VT_SLOT_RESOLVE` slot13 行 note 157B→154B；⑤E13ab＝`STRIP_TAIL_BEGIN/END` [0x6f87ada8,0x6f87af3f)＋`TAIL_STATION_ROLES` 十二站（站址/字节/角色，含 ade0…af3f 全转录）＋`ST_TAIL_LOOP_BACK_TARGET` 0x6f87ac94＋`TAIL_CURSOR_STRIDE` 0x18＋折叠点游标拷贝段两站＋`SQRT_CONTEXT_END`／`strip_quad_half_width` 注记同步（不再是缺席面）；⑥E13ac＝`WIDTH_READ_STATION_ROLES` 五行（station/bytes/role 逐站定性：缺省门／首行基／第二顶点行／+支／−支）＋`WIDTH_READ_STATIONS` 改由行表单源派生（地址数组不双写）＋缺省门三站 `ST_WIDTH_DEFAULT_GATE_TEST`／`JNE`／`BRANCH`＋`width` 字段注记补定性引用。
- **机械对拍**（期望值不取自实现输出）：回边 rel32 字节解码 `0f825ffdffff`（opcode `0f 82`＋rel32 `5ffdffff`）→rel −0x2a1（站 0x6f87af2f＋6＝0x6f87af35；减 rel＝0x6f87ac94＝回边目标）＋`89 87 78050000` modrm/disp32 解码（mod10/reg eax/rm edi，disp＝0x578＝`DEVICE_FIELD_HWND_GL`）＋`c7 05 6c54bc6f 01000000` 址/值双解码（0x6fbc546c＝脏旗址，值 1）＋`75 0c` rel8＝+12（jne taken 目标＝站＋2＋12；**缺省支＝fall-through** 0x6f87a31c）＋`83 44 24 10 18` imm 0x18＝24B＝2×12B 顶点（游标步长）＋`68 4c17bf6f` imm32＝&slot3（叶体 M 实参）＋LE dword 换字（`lga+`→0x2b61676c／`aga+`→0x2b616761；`u3sw+` 见勘正候选 4）＋f32→f64 常量精确展开（1.3f→1.2999999523162842／0.005f→0.004999999888241291）＋快照窗索引机械推导 ((0x3c−0x34)/4＝2＝`FRAME_STAT_SNAPSHOT_INDEX_DRAW_SUBMIT`)。
- **勘正候选登记（四件，归各档归属窗）**：①slot13 体界 EV5 记法「[0x6f0e7440,0x6f0e74dd) 157B」→实体 [0x6f0e7440,0x6f0e74da) 154B（归 EV5 归属窗；产品按端点落码＋注记，不改证据档字节）；②**本窗新登**＝EV6 §E 窗长记法「245B」与端点差 af3f−ada8＝0x197（407B）不符＝记法勘正候选（归 EV6／本档归属窗；摘要 §5 与详情档 §E 同源记法，探针常量注释同源；产品以端点为界、不改证据档字节，同 W44 修正表「读法以字节为准」先例）；③EV5 callee 槽映射端点候选（a11′=[ebp+0x38]）维持 W5 落码不动（归属窗未裁前不重复登记）；④**本窗新登（记法疑点，不越证）**＝§B 型签标签写 `'u3sw+'`（五字符），而 getter `FUN_6f667470` 立即数 0x2b773375 只四字节＝LE `75 33 77 2b`＝`'u3w+'`（第 3 字符 `w` 无 `s`）——产品常量按 dword 落值、测试按 `b"u3w+"` 断字节；记法归属 EV6／§B 归属窗。
- **班中实录**：①编译窗口互扰（如实记）——本窗在途期 `crates/war3/src/save/content.rs`（`ChunkStream` 未导入 E0433）与 `game_session/load.rs`（`saved_game`／`game_type_flags` 缺字段 E0063）被他窗改写导致 lib 不可编译，本窗零触碰该二文件、不绕道改他人文件、不建副本树，等待他窗收敛后复跑；②测试文件首跑 rustfmt 不幂等（21 处 diff 全在本窗新增段：`use` 排序、长断言换行、`le_u32` 断言折行），按 rustfmt 应用后 `--check` 幂等；③自检红先核自己钉值三处（噪声断言算式、`ADDR_TICK_BASE_TABLE` 算式钉、尾段站序把 aed2 排在 af04/af13 之后）——均改本窗钉值/站序，未动证据档。
- **验证（定向；全量未跑〔多窗口令 2026-12-05〕）**：套件 `render_splat_strip_e0313` **32→38/38**（38 passed／0 failed／0 ignored；新增 draw_submit_counter_read_chain_e13x／callback_owner_classes_e13y／resolver_host_families_e13z／gl_slot13_body_bounds_e13aa／strip_tail_stations_e13ab／width_read_station_roles_e13ac；summary_identity_and_pass_counts 增 SUM_S 229/229＋sha256 钉＋EV6 双行身份式；absent_faces_declared 按 EV6 §G 余额改写）＋同域 battle_fx_env 系 5 套件 **41/41**（8/8/6/12/7＝a/b/c/d/e）＋render_splat_e0300 **16/16**（均 `.local/run_test_temp.sh` 隔离通道实际输出）＋`cargo check -p war3 --features render --lib` **EXIT=0**（1 告警＝`erefs`∈prmaps_patrol.rs 非本窗面）＋触及四件 rustfmt 幂等＋行尾守恒（lightning_strip.rs 纯 LF 2295／lightning.rs 纯 CRLF 1530／套件纯 LF 4364／e0313.md 纯 LF 1759）。
- **首跑红核账（5 红，全改本窗钉值）**：编译期 2 错＝格式串 `{1,7,7}` 未转义／`b"u3sw+"` 五字节装 u32；运行期 3 红＝同上型签字节（`&b"u3sw+"[..4]` 臆断断言删）／`le_u32(&gate.bytes[2..])` 少跳一字节（rel32 取 `[4..]`）／`75 0c` taken 目标误当缺省支（改 fall-through 双断）。另：静态自检脚本在编译等待期先拦下 3 处（摘要双行身份式／快照窗 `+0x4c` token／`FUN_6f044150` 取到标题行）。
- **收尾**：e0313.md 消费注记廿二（消费范围六项／勘正候选三件／机械对拍清单／缺席登记面／验证／索引行迁移）＋EVIDENCE.md E-0313 行手术（开发列 W6 token 入列、增补列移出「FHRES-EV 残沿留四件」段腾预算并登 EV6 消费 token）＋TRACKS.md 台账指针行 66→68＋docs/tracks/tr-render.md 前沿行两处锚定替换（第67轮转前序含「本窗已消费」、第68轮转前沿＋下一刀）＋ABSENT_FACES 7→7 余额改写（销案移出五面／新登四面／沿留两面）＋台账本节＋任务记录。号位＝开工实读台账末节第67轮顺延实取第68轮。文件域九件＝lightning_strip.rs／lightning.rs／render_splat_strip_e0313.rs／e0313.md／EVIDENCE.md／TRACKS.md／tr-render.md／台账／任务记录；他窗在途件（menuflow 系／maplist／loadchain／save content／game_session 系 M）零触碰零卷入；零 `evidence/`（raw/summaries/parsers）触碰、零 dist/.local 入仓面、零 worktree；沿留移交＝EV6 §G 原样（FUN_6f6b2b50 共享前驱体／FUN_6f76f5a0 安装体真身／CAgentBaseAbs+0x54 CUnit 指针写方族／FUN_6f66edb0 快路后半段三体／八族 vtable 其余槽／巡检节流器业务名／设备带登记面／驱动宿主运行期接线）。

## w44 第69轮（2026-12-11）SPLAT-STRIP-EV7 世界渲染线纯取证窗（零 REA job・零 crates・零 War3.exe）

- **任务**：SPLAT-STRIP-EV6 §G 沿留七项一次铺满——①`0x6f6b2b50` 八族共享前驱体＋`FUN_6f76f5a0` 安装体全调用形；②`CAgentBaseAbs+0x54` 写方族；③`FUN_6f66edb0` 快路后半段变换链（区分静态已证/运行期未证）；④八族 vtable 其余相关槽；⑤GL slot13 体界 154B＋`0x6f0e74e0` 归属；⑥slot5 尾段长度记法；⑦`'u3sw+'` vs `'u3w+'` 型签记法。纯取证：零 crates 触碰、零 REA job、零 emu、零 War3.exe、零运行期探针、零视觉判读。
- **号位与基线**：开工实读本台账末节＝第 68 轮（SPLAT-STRIP-W6 `142d85b1` 已落库），顺延认领第 69 轮；动前 certutil 核 War3.exe `487622df…`／Game.dll `e04d1716…` 一致，哨兵 `--fix` clean。
- **定谳（七面全闭；详情见 `docs/evidence/e0313.md` 增补 SPLAT-STRIP-EV7 §A–§G）**：
  ① `FUN_6f6b2b50 [0x6f6b2b50,0x6f6b2bad)＝93B`＝八族 **vt+0x98 slot38 共享前驱体**：语义＝按记录 id 的索引色衰减/夹取更新（`call [vt+0x88]` 取 id→`cmp −1` 门→`FUN_6f76dee0` settle→`call [vt+0x94]` 取字节量→`sub`＋`cmovs` 负差夹零→`FUN_6f76f580` sister 壳回写）。**E8/E9 直接调用零站**（纯槽体形态）；**dword 引用恰 9 站全在 .rdata**（1 站 CRope@@ 基表 0x6f9b618c+0x98 ／ 8 站八族主表 +0x98）。`FUN_6f76f5a0 [..,0x6f76f5b8)＝24B`＝`push [ebp+8]`(父 this)／`push edx`(回调体/NULL)／`push ecx`(记录索引)→getter `FUN_6f766760`（TLS 单例 **0x6fbee150**，惰建 push `'new'` 0x6f952094＋0x30＋ctor `FUN_6f879fa0`）→`FUN_6f87b200`（**`[rec+0x88]=ctx`＋`[rec+0x84]=callback`**，ret 0xc）→`ret 4`。sister 壳 `FUN_6f76f580` 28B→`FUN_6f87b1e0`（`[rec+0x38]=color`，ret 8）；sister E8 恰 2 站 {0x6f1f5e76, 0x6f6b2ba2＝共享前驱体末站}。
  ② `CAgentBaseAbs+0x54`＝**引用计数对象指针**（非裸句柄）：setter `FUN_6f03aa50 [..,0x6f03aa68)＝24B`：`test a1`→非零 **`inc [eax+4]`（TRefCnt）**→`mov [ecx+0x54],eax`；零支直存 0。构造清零站 **0x6f039d91**（基构造 `FUN_6f039d40`）。CAgentBaseAbs vftable 0x6f95288c（COL 0x6fa6c50c）／基 CRlAgent 0x6f952834（COL 0x6fa6c2d0）。写入口＝**vt+0x30(slot12) 0x6f03a8b0 → `jmp 0x6f03a390`**（21B：`[this+0x10]`→`FUN_6f02f1e0`→`FUN_6f03aa50`）。**唯一读方＝槽8 `FUN_6f03a3b0`（150B）**：13 键 4CC 白名单→`mov ecx,[ecx+0x54]`→`call [eax+0x18]`(槽6 转发)＝E-0267 §4 在档面逐字复核。E8 写方全谱 **恰 4 站**。同偏移**异类** bit1 旗 setter（`FUN_6f046410`／`FUN_6f046430`）隔离登记＝泛型偏移不可跨类统一。
  ③ `FUN_6f66edb0 [..,0x6f66ee78)＝200B` 站序全录＝`FUN_6f66ed10`→`[0x6fbb81d4]×2＋[0x6fbb81d8]`→`call [ctx vt+0xb8]`(CUnit 槽46)→`call [provider vt+0x1c]`(slot7)→`FUN_6f8826f0`→`FUN_6f4df530`→`FUN_6f669be0`→**三次软加 `FUN_6f0529d0`（z/y/x）**→12B 出参。三体逐站：`FUN_6f66ed10`（160B，`[ctx+0x230..0x23c]` 四域，**`+0x234` 经 `xor 0x80000000`**）／`FUN_6f8826f0`（`cmp [ebp+0xc],0`→`0x6f773db0` 取负→`FUN_6f054150` 四元数→矩阵列装配）／`FUN_6f4df530`（八域逐对 `FUN_6f0527e0`＋两两软加＝旋转×平移复合）／`FUN_6f669be0`（186B，`FUN_6f03b720` 附着点默认体＋`[ctx vt+0xe4]` 速度 x87 `fstp`＋`test [ctx+0x20],0x1000` 三轴世界偏移 0x6fbec4c0/c4/c8）。**运行期未证四点显式声明**：两全局静态不可读（.data 虚拟 0xa163c > 原始 0x5f000）＋全 .text 零写指令＋槽46 成员地址运行期取值＋三体数值正确性。
  ④ 八族主表**实测 42 槽**（+0x00..+0xA4；**CMissileDrain 43 槽**，+0xa8＝真槽 0x6f5b6340）；共享槽 **24**／差异槽 **18** 全表登记（只登记地址、不推断业务名）。**表尾 dword 因族而异**（COL 头 `InstanceGenerator<T>`／三族 ASCII 字符串区 `CAbilityForkedLightning` 等／CRopeBase 字符区），**不统一按「辅表」读**。继承链本窗新读＝八族→`CRope@@`→`CAgentWar3@@`→`CAgent@@`→`CObserver@@`→`TRefCnt@@`。**E-0250「52 槽族口径」对本族不成立**（52 槽属 CMissileBounce 0x6f9ebe4c，E-0250 行469 已勘正）。
  ⑤ slot13 实体 `[0x6f0e7440,0x6f0e74da)` **154B** 复核无误（`cvttss2si [dev+0xbf0/0xbec]`→`MapWindowPoints(0,[dev+0x578],…)`@0x6f0e7486→`movdqu`→`ret 4`；74da..df int3×6）。**`0x6f0e74e0` 归属勘正**：唯一全段 dword 引用＝**0x6f95d96c＝GL vtable 0x6f95d960+0x0c＝slot3**（与 slot13 相隔 10 槽）；体 `[0x6f0e74e0,0x6f0e75f0)`＝**GL 设备 vt slot3 体**（基 slot3 `0x6f0e4f10` 复制→`call FUN_6f0e7d10` 主窗创建→**`mov [dev+0x578],eax` 站 0x6f0e7512**→GetDC 链→七字段初始化→`ret 0x14`；失败路 slot4 回滚）。D3d slot3 `0x6f0ebf70` 同构对偶（HWND 写站 0x6f0ebfc8）。EV6 §D「下一函数」记法只对了「是主窗创建体」，漏了槽归属层。
  ⑥ slot5 尾段 `[0x6f87ada8,0x6f87af3f)` **端点差 407B（0x197）**：capstone 线性反汇编 **90 条指令逐条累加 407B 恰等于端点差**，首条起于窗首、末条 `8b7760` 3B 恰止于 0x6f87af3f——**零 int3 填充零空洞零跨界**。**EV6 §E「245B」记法不成立**（ADA8+245＝0x6f87ae9d 与 AF3F−245＝0x6f87ae4a 均落指令中段，窗内无 245B 对齐子段）。三段结构＋游标 `add [esp+0x10],0x18`（0x6f87aed2）＋循环门 `jb 0x6f87ac94`（0x6f87af2f）＋出口装载逐段钉；0x6f87af3f 起 `push 0x6fbf174c` 属**下一段（叶体调用段）**不计入。
  ⑦ 全文件 `'u3w+'` **3 处**（0x6f667471／0x6f66adb1／0x6f67693d，均 `.text` imm32 片段）、`'u3sw+'` **零处**；`0x2b773375`→LE `75 33 77 2b`＝`b"u3w+"`（**4 字节**），双 getter 体 `b8 75 33 77 2b c3`＝`mov eax,0x2b773375; ret`。⇒ 型签是 **4CC**（第 3 字符 `w` 无 `s`），`'u3sw+'` 记法属**笔误（多插 s）**；与 `'lga+'`(0x2b61676c, 881 站)／`'aga+'`(0x2b616761, 19 站) 同族 4CC 记法一致；槽7 类名字义不推断。
- **记法勘正三件（EV6 归属窗）**：① EV6 §D「0x6f0e74e0 起＝下一函数主窗创建体」→ 应为 **GL vt slot3 体**（主窗创建只是体内一段）；② EV6 §E 窗长「245B」→ **端点 407B**；③ EV6 §B 型签「`'u3sw+'`」→ **4CC `'u3w+'`**。三件均只记勘正结论，不改 EV6 原节字节（同「读法以字节为准」先例）。
- **机械对拍**（期望值不取自实现输出）：主表体界双向扫描（`0x6f001000 ≤ dword < 0x6f94d000` 判 code 指针，逐表得 42/43 槽）＋共享/差异槽集分解＋表尾 dword 形态分类（COL：`[v-4]`→COL→`+0x0c`→TD→`+8` 名串；ASCII：四字节全 32..126）＋尾段逐指令字节累加对端点差＋`0f825ffdffff` rel32 解码（−0x2a1→0x6f87ac94）＋`0x2b773375` LE 换字节＋`'u3w+'`/`'u3sw+'` 全文件 `find` 计数＋`b8 75 33 77 2b c3` 双 getter 逐字节＋`.text` 全量 imm32 扫描（`0x2b773375` 恰 3 站）。
- **未决与沿留（seven→七项收窄后新登）**：① 八族 18 差异槽槽体内部逐体转录＝沿留；② `CAgentBaseAbs+0x54` 槽6 接收方类名（E-0267 记 CTriggerRegion）＝跨档归属不重证；③ `[0x6fbb81d4]`/`[0x6fbb81d8]` 运行期初值与写方＝运行期沿留；④ `FUN_6f66ed10` 内 `FUN_6f61be20`/`FUN_6f46f440` 朝向语义＋`+0x230..0x23c` 四域业务名＝沿留；⑤ 表尾异质数据完整解读＝沿留；⑥ 驱动宿主运行期接线（wf vt 槽 12 op0x14 面）＝EV5 §F 原样续载（归驱动窗）；⑦ 设备带登记面（产品不建模）＝EV6 §A 口径维持。
- **验证**：探针 `evidence/parsers/probe_e0313t_splatstrip_ev7_static.py` sha256 `e4a79bf0…46ade6`，**211/211 PASS**；摘要 `evidence/summaries/e0313t-splatstrip-ev7-static.txt` 24,918 B 纯 LF 358 行，**双跑同哈希 `14e13b11…0a55bb`**（`--write` 两次实跑一致）。纯取证窗零测试面零 crates 触碰；**全量未跑（多窗口令 2026-12-05）**。
- **收尾**：`docs/evidence/e0313.md` 增补（SPLAT-STRIP-EV7 §A–§I：七面定谳＋记法勘正＋未决七项＋契约增量 E13ad–E13aj，纯 LF 1759→1867 追加守恒）＋本台账节＋`docs/tracks/tr-render.md` 前沿行手术＋任务记录 `.zcode/plans/render-splat-strip-ev7-20261211.md`。零 `evidence/raw`、零 `evidence/jobs`（无 REA job）、零 EVIDENCE.md/TRACKS.md（索引 token 归收班窗，EV5/EV6 先例）；他窗在途件零触碰零卷入；零 dist/.local 入仓面、零 worktree。
### w44 第70轮（2026-12-11）＝SPLAT-STRIP-W7 世界渲染线纯消费写码窗：E-0313 增补（SPLAT-STRIP-EV7，第69轮 `0b40b0d5`）契约增量 E13ad–E13aj 全量消费（EV7 §I 表七行；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读）

- **号位与基线**：开工实读本台账末节＝第 69 轮（SPLAT-STRIP-EV7 `0b40b0d5` 已落库），顺延认领第 70 轮；动前 sha256sum 核 War3.exe `487622df…`／Game.dll `e04d1716…` 一致；基提交 `ab91ab3f`（本窗在途期间无并行落库）。任务记录 `.zcode/plans/render-splat-strip-w7-20261211.md`。
- **对账结论**：EV7 §I 契约增量 E13ad–E13aj 七行全零消费（查库 grep E13ad..E13aj 于 crates/＋docs/tracks/ 零命中）；W5（E13r–E13w）/W6（E13x–E13ac）已消费面不重做；EV7 §H 沿留七项＝缺席登记面承接。
- **落码面（行为面零改动；slot38/安装体/+0x54/变换链/八族表＝登记面产品不建模）**：①E13ad＝`fx_env/lightning.rs` `FN_INSTALL_SLOT_SHARED_PRED` 注记升级（slot38 语义定谳＝按记录 id 的索引色衰减/夹取更新体 93B，撤销基座推定销案）＋`SHARED_PRED_STATIONS` 十一站＋`FN_SHARED_PRED_SETTLE` 0x6f76dee0＋`SHARED_PRED_DWORD_REFS` 九站全 .rdata＋`VT_CROPE_BASE` 0x6f9b618c＋`FN_INSTALL_SLOT_BODY` 0x6f76f5a0 24B＋`ST_INSTALL_BODY_*` 七钉＋安装协议三参定谳 (ecx=记录索引, edx=回调体/NULL, 栈=父对象 this)（push 序逆序推导）＋`FN_TLS_SINGLETON_CONST`/`ADDR_TLS_MANAGER_SINGLETON`/`FN_MANAGER_LAZY_CTOR`＋`ST_ASM200_CTX_LOAD`＋`ST_COLOR_SETTER_INDEXED_WRITE`＋`SISTER_SHELL_E8_CALLERS`＋strip_callback_ctx 双域句；②E13ae＝`FN_CA_UNIT_PTR_SETTER` 24B＋`ST_CA_UNIT_PTR_*` 四支站＋`ST_CA_CTOR_ZERO_54`＋`FN_CA_BASE_CTOR`/`VT_CRLAGENT_BASE`＋slot12 写入口 `FN_CA_SLOT12_THUNK_JMP`/`FN_CA_SLOT12_THUNK_BODY`＋`ST_CA_SLOT12_*`＋唯一读方 `FN_CA_SLOT8_FORWARDER` 150B＋`ST_CA_F8_*`＋`CA_SLOT6_FORWARD_OFFSET`＋`CA_UNIT_PTR_E8_WRITERS` 四站谱＋同偏移异类隔离 `FN_FLAG54_OR2_*`/`ST_FLAG54_*`＋CA_FIELD_UNIT_PTR 定性句升级；③E13af＝`CB_FASTPATH_STATIONS` 十站＋`FN_CB_TIMEBASE_BODY` 160B＋`ST_CB_TQ_230/234/238/23C`＋`ST_CB_TQ_XOR_SIGN`＋`FN_CB_TIMEBASE_CALL_A/B`＋`ADDR_CB_FASTPATH_G1/G2`（静态 None）＋`FN_CB_XFORM1_BODY`/NEGATE/QUAT＋`ST_CB_XF1_*`＋`FN_CB_XFORM2_BODY`＋`ST_CB_BD_ROW1/2`＋`FN_CB_MATRIX_COL_ASSEMBLE`/`FN_CB_SOFTADD`＋`FN_CB_ATTACH_BODY`＋`ST_CB_AT_*`＋`ADDR_CB_WORLD_OFFSET_XYZ`＋`FN_CB_ATTACH_DEFAULT_BODY`＋`ST_CB_AP_*`＋`CB_FASTPATH_UNPROVEN_NOTES` 四点；④E13aj＝`TAG_UNIT_TYPE_SIGNATURE_BYTES`＋`TAG_CLASS_AGENT_BASE*_BYTES`＋`U3W4_IMM_STATIONS` 三站＋型签/getter/槽7 行三处注记勘正（'u3sw+' 五字符＝笔误→4CC 'u3w+'）；⑤E13ag＝`render/lightning_strip.rs` `FAMILY_VT_TABLE_ROWS` 八行＋`FAMILY_VT_SHARED_SLOTS` 24 槽＋`FAMILY_VT_VARYING_SLOT_OFFSETS` 18 槽＋`FAMILY_VT_SLOT38_SHARED_PRED`＋`CM_DRAIN_EXTRA_SLOT_TARGET`＋`FAMILY_VT_TAIL_FIRST_DWORD` 八行＋槽数勘正句（42 槽非 52）＋表尾异质句；⑥E13ah＝`GL_VT_SLOT3_TARGET`/`ADDR_GL_VT_SLOT3_ENTRY`/`ADDR_GL_SLOT13_ENTRY`/`GL_SLOT3_BODY_BEGIN/END`/`FN_BASE_VT_SLOT3_BODY`/`ST_GL_SLOT3_BASE_CALL`/`ST_GL_SLOT3_RET`/`ST_GL_SLOT3_FAILPATH_RET`/`FN_D3D_VT_SLOT3_BODY`/`ST_D3D_SLOT3_HWND_WRITE`＋FN_MAIN_WINDOW_CREATE_BODY 注记勘正（VT_SLOT3 归属句）；⑦E13ai＝`STRIP_TAIL_LEN_BYTES` 407/`STRIP_TAIL_INSN_COUNT` 90/`ST_TAIL_HALF_CONST_LOAD`/`ST_TAIL_PLUS_MOVQ/MOV`/`ST_TAIL_MINUS_MOVQ/MOV`/`ST_TAIL_LOOP_GATE`/`ST_TAIL_EXIT_LOAD_60`＋STRIP_TAIL_BEGIN 注记勘正（407B 端点定谳）＋ABSENT_FACES 7→7 余额改写（EV7 §H 承接）。
- **机械对拍**（期望值不取自实现输出）：E13ad 安装协议三参栈位＝push 序 [父this]→[edx]→[ecx] 逆序推导（callee [ebp+8]=ecx＝记录索引/[ebp+0xc]=edx/[ebp+0x10]=父 this＝ctx，与装配体 `mov esi,[ebp+0x10]` 对合）＋rel32 五条（settle→0x6f76dee0/sister→0x6f76f580/getter→0x6f766760/asm→0x6f87b200/循环门回边）＋E13ae `inc [eax+4]` modrm 解码（ff 40 04＝TRefCnt 域 disp8 0x04）＋slot12 E9 尾跳 rel32 −0x525→0x6f03a390＋thunk 两 call rel32＋E13af 快路 rel32 四条（xform/bind/attach/软加）＋xor imm32 0x80000000＋取负/四元数/列装配/默认体四 callee rel32＋E13ag 槽数推导＝(末槽偏移÷4)+1＋24+18=42 等式＋表尾 addr 推导＋ASCII 换字（0x69624143→"CAbi"/0x706f5243→"CRop"）＋E13ah 引用站偏移推导（0x0c→slot3/0x34→slot13/相隔 10）＋`c7 05` 址/值＋`89 87` modrm/disp32 解码＋E13ai 端点差 0x197=407＋245 反证（两落点≠±支四站）＋E13aj `to_le_bytes` 换字。
- **勘正候选登记（一件，归 EV7 归属窗）**：GL vt slot3 体长记法——摘要 §5.3 标题「377B」与端点差 0x75f0−0x74e0=0x110（272B）不符（端点两处一致）；产品按端点落码、测试断言端点差，不改证据档字节（同 slot13「157B→154B」先例）。
- **验证（定向；全量未跑〔多窗口令 2026-12-05〕）**：套件 `render_splat_strip_e0313` **38→45/45**（新增 install_protocol_slot38_e13ad／ca_unit_ptr_refcount_setter_e13ae／callback_transform_chain_e13af／family_vt_table_bounds_e13ag／gl_slot3_body_attribution_e13ah／strip_tail_length_correction_e13ai／unit_type_signature_4cc_e13aj；summary_identity_and_pass_counts 增 SUM_T 211/211＋sha256 `14e13b11…0a55bb` 钉；absent_faces_declared 按 EV7 §H 余额改写）＋同域 battle_fx_env 系 5 套件 **41/41**（8/8/6/12/7）＋render_splat_e0300 **16/16**（均 `.local/run_test_temp.sh` 隔离通道实际输出）＋`cargo check -p war3 --features render --lib` **EXIT=0**（1 告警＝`erefs`∈prmaps_patrol.rs 非本窗面）＋触及三件 rustfmt 幂等＋行尾守恒（lightning_strip.rs 纯 LF 2664／lightning.rs 纯 CRLF 1899〔rustfmt 行尾翻转即 python 原子复原〕／套件纯 LF 5430）。
- **首跑红核账（10 红＋1 rel32 偏移，全改本窗钉值）**：运行期红＝rel32 hex 切片偏移（`gate_hex[2..]`→`[4..]`，opcode `0f 82` 占 4 hex）＋摘要句跨行/星号断开 6 处（白名单句/UNPROVEN①/Drain 43 槽/52 槽勘正/记法勘正/4CC 定谳——拆 token 或分源）＋分源错位 2 处（getter 字节形/52 槽勘正句在详情档不在摘要）＋摘要短形 1 处（4CC 定谳句摘要「（'u3w+'）」）——全部改本窗钉值，未动证据档与产品常量。
- **收尾**：e0313.md 消费注记廿三（消费范围七项/勘正候选一件/机械对拍清单/缺席登记面/验证/索引行迁移）＋EVIDENCE.md E-0313 行手术（index-row 基提交绑定 `ab91ab3f`；开发列迁出「W5 廿一」段、增补列迁出「W 骨架消费」段腾预算并登 EV7/W7 token）＋docs/tracks/tr-render.md 前沿行两处锚定替换（第69轮转前序含「本窗已消费」、第70轮转前沿＋下一刀；13 行守恒）＋台账本节＋任务记录。文件域六件＝lightning_strip.rs／lightning.rs／render_splat_strip_e0313.rs／e0313.md／EVIDENCE.md＋tr-render.md／台账／任务记录；他窗在途件（menuflow 系/game_client/main.rs/load.rs/script_runtime 系 M）零触碰零卷入；零 `evidence/`（raw/summaries/parsers）触碰、零 dist/.local 入仓面、零 worktree。沿留移交＝EV7 §H 七项原样（18 差异槽槽体内部/表尾异质/slot6 接收方类名/运行期未证四点/朝向语义/驱动宿主接线/设备带登记面）。
### w44 第71轮（2026-12-11）＝SPLAT-STRIP-W8 世界渲染线纯消费写码窗·R218 先例降级＝对账核转零落码窗：E-0313 增补（SPLAT-STRIP-EV7，第69轮 `0b40b0d5`）可落码面对账定谳＝零——EV7 §I 契约增量 E13ad–E13aj 七行已由第 70 轮 W7（`e60efc39`）全量消费、§H 沿留七项全为取证窗/归属窗/驱动窗面（零 REA job、零新 E-ID、零 crates 触碰、零 War3.exe 启动/attach、零运行期探针、零视觉判读）

- **号位与基线**：开工实读本台账末节＝第 70 轮（SPLAT-STRIP-W7 `e60efc39` 已落库；任务书写于第 69 轮时点＝班中多窗落号密集错开，按任务书规则顺延），认领第 71 轮；开工 HEAD=`e60efc39`；动前 sha256sum 核 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a` 一致；哨兵 `--fix` clean；工作树他窗在途（game_client dota entry＋e0212 script compiler 系 M）零触碰零卷入。任务记录 `.zcode/plans/render-splat-strip-w8-20261211.md`。
- **对账定谳（查库先于落码）**：EV7 §I 七行消费复核＝消费注记廿三＋grep W7 落码 44 符号两载体全非零（audited=44 missing=0）；EV7 §H 七项逐项裁决＝§H1/§H5＝对象域取证窗、§H2＝E-0267 归属窗、§H3/§H4＝运行期面（静态零直接写指令已证，运行期归他机/用户配合）、§H6＝驱动窗（EV5 §F 续载）、§H7＝产品不建模维持——零写码窗入口 ⇒ 按 R218 先例（battle 台账 BATTLE-CONTRACT-W 2026-12-10）降级「对账定谳＋审计复核＋注释时效回写」零行为改动窗；前代沿留链核销＝EV5 §G→EV6 清账、EV6 §G→EV7 清账，无跨代遗漏。
- **审计复核**：`ABSENT_FACES` 7 条与 §H 对合＋套件身份锚在档（SUM_T＋sha256 `14e13b11…0a55bb`＋211/211＋absent_faces_declared）；勘正候选一件维持登记开放（GL vt slot3 体长「377B」vs 端点差 0x110＝evidence/summaries 字节面归证据档窗裁，产品侧按端点落码不变）。
- **验证（定向；全量未跑〔多窗口令 2026-12-05〕）**：`render_splat_strip_e0313` **45/45**＋battle_fx_env 系 5 套件 **41/41**（8/8/6/12/7）＋render_splat_e0300 **16/16**（均 `.local/run_test_temp.sh` 隔离通道实际输出 test result ok）＋`cargo check -p war3 --features render --lib` **EXIT=0**（1 告警＝erefs 非本窗面）——四组读数与注记廿三记录逐字对合＝消费后状态未被扰动；零 .rs 触碰 ⇒ rustfmt/行尾守恒零工作。
- **收尾**：`docs/evidence/e0313.md` 消费注记廿四（纯 LF 追加守恒 1876→1882）＋本台账节（纯 CRLF 追加 1613→1620）＋TRACKS.md 台账末节索引行世界渲染 68→71 顺手回填（W6 落行在 W7 后已陈旧；收刀窗维护纪律）＋任务记录。零 EVIDENCE.md（他窗 M＋零开发列变化＝零落码，索引 token 归收班窗）、零 tr-render.md（前沿行「下一刀＝EV7 §H 沿留」表述维持有效）、零 evidence/（raw/summaries/parsers）、零 world_events/tick/world_sim_sub/menuflow/camstate/font/dist/.local 触碰；evidence_index_format 未触发。下一刀＝EV7 §H 沿留兑现（对象域取证班＋运行期面＋跨档裁决＋驱动窗接线）。
### w44 第72轮（2026-12-11）＝SPLAT-STRIP-EV8 世界渲染线纯取证窗：E-0313 增补（SPLAT-STRIP-EV8）——EV7 §H1＋§H5 对象域清账（任务书①②③④＋⑥a/b/c 已由第 69 轮 EV7 清账按降级条款零重复取证；实体面＝八族 42 槽槽体逐体＋表尾完整解读；REA 共享桥 job a–j 十批＋零桥 capstone；零 crates、零 War3.exe、零 attach、零运行期探针、零视觉判读）

- **取证面与定谳**：①表界完整解读＝主表基址−0x10 紧邻 InstanceGenerator<F> 三槽表（COL 类名逐族断言）＋表尾真身＝〔可选 C 字符串字面量块〕→〔邻类 IG 三槽表〕→〔邻类主表〕的 .rdata 相邻排布（EV7 §H5「表尾异质/COL 头/ASCII 串/多一槽」由此得结构解释；跨档槽号换算注记＝e0231 WSIM 普查行以 IG 表基址记 vft、槽号 −4，八行机械核对）②CRope 基表 0x6f9b618c 41 槽＝八族 42 槽的继承/覆写基线；18 差异槽 129 体＝122 族覆写体（每体恰属一族）＋7 CRope 基值体（多族同址全为继承、零共用覆写组）＋Drain 新增 s42 ③42 槽语义总表闭合（E-0178 §H2 基类槽名对齐＋体内调用×库内角色）：s7 类型 ID 4CC 八族钉值/s10 数值 getter＋N/s13 取消体→族结束体 X（`记录索引≠−1→s40→FUN_6f76f000→复位−1`）/s14/15 挂接卸离镜像（基体订阅 0xd0000..0xd03ff 1024 码＋族内嵌子对象逐族布局）/s17 转储组成 IRRIIFFFII（RefMini FUN_6f043ff0 串 "[RefMini]"）/s18/19 存档序列化逐族字段集机械全等（版本 6000 门＋FloatMini 对象址↔值域归一）/s22 类名 getter/s30 CRope 基启动（0.0f<首参→注册周期事件 0xd01a3→s38＝EV7 共享前驱体＝周期更新）/s33 结算体 FUN_6f6b1660（伤害包 FUN_6f685690）/s34 记录索引字段偏移（六族 +0x78、Drain +0xb4、ManaFlare +0xa0——勘正 EV7 §A 统一偏移读法）/s35/s36/s37/s39/s40（edx 源表 16 站宿主归属闭合＝EV6 残项）/s41 族启动体（建闪电记录臂三形→FUN_6f76d4b0→装回调→注册 0xd01d2/0xd01d3）/s42 Drain 重订阅 0xd01c3 ④对象域＝IG 三槽创建/销毁/清空池＋八族 ctor 与分配器静态实例表＋CRope 构造体 283B 字段初值表（FloatMini×3 值域初值＝DAT_6fbb81d4／CAgentTimer 内嵌）⑤EV7 §H3 收窄＝DAT_6fbb81d4/81d8 装载初值 0（PE 零填充）＋全 .text 只读三通道（Ghidra xrefs 值读 2063/144·写 0＋字节级直接写/RMW 指令型 0＋寄存器回写 0；写判定按操作数位置法——capstone 5 对 fstp/movq 目的操作数误报只读本窗实测勘正）⑥记法裁定＝**GL vt slot3 体 273B**（真界 [0x6f0e74e0,0x6f0e75f1)／68 条／双 ret 0x14；EV7 摘要「377B」＝探针手写字面量无依据销案＋详情档端点差「272B」＝Ghidra 含端 range.end 误当开区间〔同 slot13 157B 先例〕；W7 产品常量 GL_SLOT3_BODY_END 勘正候选归写码窗）；slot13 154B／尾段 407B／'u3w+' 经独立复核维持。
- **探针与摘要**：`evidence/parsers/probe_e0313u_splatstrip_ev8_static.py` **255/255**（零桥体界×Ghidra procedure_info 双通道对拍 267 单段体全等＋E-0178 域 2 多段体登记；s18/s19 镜像逐族字段集全等断言；BCD 形逐基断言）→摘要 `evidence/summaries/e0313u-splatstrip-ev8-static.txt` 86,911 B 纯 LF 双跑同哈希 `61baba953a3bb5f7ce184c0eeecc6137553cc1c6b9ead97cc958f7a7280952e8`；REA 共享桥 job a–j 十批（a–e 184 目标体 batch_decompile＋procedure_info／f·g 深度 1 被调 51 体／h CRope 基槽与助手 31 体／i GL slot3 体界第三方／j 零浮点 xrefs；raw 十件 sha256 全钉 RAW_PINS）；job h 首投含两枚无依据地址已撤销重投（清单一31 体为准）。
- **登记面**：e0313.md 增补（SPLAT-STRIP-EV8）§A–§J＋契约增量 E13ak–E13ar 八行（产品侧唯一常量改动候选＝GL_SLOT3_BODY_END 272→273 归写码窗；其余登记面不建模）；台账本节；tr-render 前沿行＋TRACKS 台账索引行 71→72；任务记录 `.zcode/plans/render-splat-strip-ev8-20261211.md`；零 EVIDENCE.md（索引 token 归收班窗，EV7 先例）；零 crates/ 触碰；他窗在途件（glue/menuflow 系＝菜单窗、tests 两件）零触碰零卷入。
- **验证（定向；全量未跑〔多窗口令 2026-12-05〕）**：探针自检 255/255 双跑同哈希（--write/--check CHECK OK×2）；纯取证窗零 crates 故 cargo check 不适用；基准哈希动前 sha256sum 实跑一致 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`；哨兵 clean。下一刀＝W9 纯消费写码窗（E13ak–E13ar 登记面消费＋GL_SLOT3_BODY_END 勘正）＋运行期面沿留（§H3 残余／§H4 朝向语义／三体数值对拍＝他机/用户配合）＋驱动窗接线维持。
### w44 第73轮（2026-12-11）＝SPLAT-STRIP-W9 世界渲染线纯消费写码窗：E-0313 增补（SPLAT-STRIP-EV8，第72轮 `dfa2c1d8` 摘要 255/255）契约增量 E13ak–E13ar 全量消费（§J 表八行；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读）

- **任务与号位**：消费第 72 轮 EV8 §J 契约增量 E13ak–E13ar（承载＝`render/lightning_strip.rs`＋`fx_env/lightning/`〔已拆分子目录五件形维持，不回卷单文件〕）；开工实读本台账末节＝第 72 轮（其「下一刀＝W9」未消费）→顺延认领第 73 轮；e0313.md 消费注记现读至廿四＝E13ak–E13ar 未被消费，非核转窗全量落码；动前 certutil 核 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a` 一致；避雷清单核＝WSIM-EV8 并行取证窗域（e0231/e0250/wsimev8 系/battle 台账/tr-battle）＋菜单线勘误三件（glue/controls、e0325 系、menu 台账）零触碰零卷入。任务记录 `.zcode/plans/render-splat-strip-w9-20261211.md`。
- **落码面**：①E13ak＝`FAMILY_VT_TAIL_FIRST_DWORD` 注记升级（表尾真身句＝〔可选字符串块〕→〔邻类 IG 三槽表〕→〔邻类主表〕的 .rdata 相邻排布＋逐族串块/邻类主表槽数＋"C<族名>" 串＝slot22 返回字面量对合）＋`FAMILY_VT_TABLE_ROWS` 注记升级（表头 IG 表句＝主表基址−0x10 紧邻 InstanceGenerator<F> 三槽表＋WSIM 槽号 −4 换算句＝e0231 普查行 vft=IG 表基址↔本档主表 slot13/14/15）；②E13al＝同上注记升级（CRope 基表 0x6f9b618c 41 槽句＋覆写矩阵分解句＝129=122 族覆写体+7 CRope 基值体/族格 123/多族共用覆写组 0）＋`RESOLVER_HOST_TABLE` 注记升级（s39/s40 宿主归属句＝EV6「16 站 edx 源表」闭合＝八族×(s39 族回调体/s40 NULL)；产品 16 站与 §6.3 host 行+0x10 逐行对合）；③E13am＝新表 `FAMILY_S7_TYPE_ID` 九行（八族 s7 4CC＋CRope 基类 0x422d526f；登记面不接线）＋s34 记录索引偏移句（六族 +0x78/Drain +0xb4/ManaFlare +0xa0；基值恒 −1——勘正 EV7 §A 统一偏移读法）＋s36 周期常量句（DAT_6fb593bc=0.1f 六族/Drain DAT_6fbb81d4=0.0f/CRopeBase bit1 二选一）＋s35 期望值 0x414f636c/s37 步长 12:25/s10 N 谱句；④E13an＝`FAMILY_LIFECYCLE_NOTES` 五句（启动 s41→基启动 s30→注册 0xd01d2/0xd01d3→分派 s3〔0xd01d2→s33/0xd01d3→X+s23/其余→FUN_6f6b7830 内 0xd01a3→s38；Drain switch 界 0x2f 索引表 0x6f5d2828 跳转表 0x6f5d2814〕→取消 s13（注销计数＝注册数对偶）→结束 X（s40→FUN_6f76f000→复位 −1）＋s42 重订阅 0xd01c3）；⑤E13ao＝`FAMILY_MIRROR_NOTES` 四句（s14/15 内嵌子对象布局步长 0x14/s17 转储 IRRIIFFFII＋族插桩/s18/19 存档序列化镜像逐族字段集机械全等/版本门 DAT_6fbe4374={6000,−1,字段指针}）；⑥E13ap＝`FAMILY_OBJECT_DOMAIN_NOTES` 四句（IG 三槽语义〔创建/销毁/清空池；ManaBurn 表尾=ManaFlare 表头同址实 15 张〕/八族构造链 A·B 形＋ctor 地址表＋分配器静态实例八址/CRope 构造体 283B 字段初值/记录索引字段不在构造站＝写方 s41）；⑦E13aq＝`CB_FASTPATH_UNPROVEN_NOTES` ①②收窄（「静态初值不可读」→「装载初值＝0.0f（PE 零填充）」＋「零条直接写指令」→「只读三通道定谳（Ghidra xrefs 写 0 3653/442 站＋字节级写型 0＋寄存器回写 0；操作数位置法）」③④维持）＋`ADDR_CB_FASTPATH_G1/G2` 注记＋快路 g1 站 role 同步（anchors.rs）；⑧E13ar＝**本窗唯一产品常量勘正**＝`GL_SLOT3_BODY_END` 0x6f0e75f0→**0x6f0e75f1**＋新增 `GL_SLOT3_BODY_LEN`=273（EV8 §10.4 记法裁定＝EV7「377B」探针手写销案＋「端点差 272B」含端 range.end 误当开区间差 1〔同 slot13「157B」先例〕；W7 测试端点钉 0x110→0x111 同刀更新）；ABSENT_FACES 条6 改写＝EV7 §H1/H5 清账移入 resolved＋余额＝s10/s35/s36 业务名未证（EV8 §I.4）＋槽体/三体数值对拍运行期面（§I.5）。行为面零改动（登记面/注记面/一枚端点常量勘正）。
- **验证（定向；全量未跑〔多窗口令 2026-12-05〕）**：套件 `render_splat_strip_e0313` **45→55/55**（新增 EV8 节十测试＝ev8_summary_identity_and_pass_counts〔SUM_U sha256 `61baba95…0952e8`＋PASS 255/255＋「377B」三处裁定对象句〕／ev8_e13ak_family_table_bounds_and_tail_truth〔八族四钉逐行＋IG 表 base−0x10 机械推导＋表尾读址 base+slots×4 闭＋表尾真身/WSIM 换算句＋ManaBurn 尾 IG=ManaFlare 头 IG 同址〕／ev8_e13al_rope_base_and_matrix_decomposition〔基表行＋分解句 122+7/族格 123＋逐族继承/覆写计数和=槽数闭＋s35/s36 继承名单〕／ev8_e13am_s7_type_id_and_constants〔产品 9 行↔摘要逐行 body/imm 双钉＋s34/s36/s35/s37/s10 句〕／ev8_e13an_lifecycle_closure〔分派码/Drain 跳转表/基启动/注销计数/X 同构/s42＋产品五句〕／ev8_e13al_resolver_host_s39_s40_closure〔s39 八站 edx 源+0x10 推导＋s40 八站 NULL＋宿主表 16 行〕／ev8_e13ao_mirror_pairs_and_dump〔s14/15 三行＋布局句＋s17 行＋版本门＋产品四句〕／ev8_e13ap_object_domain〔IG 句＋A/B 形行＋分配器八址＋ctor 界/FloatMini/CAgentTimer 站＋记录索引写方句＋产品四句〕／ev8_e13aq_zero_float_constants_readonly〔.data 尺寸句＋两址 xrefs 行＋只读收口句＋用法三类＋产品收窄面〕／ev8_e13ar_gl_slot3_body_end_correction〔裁定行五句＋详情档勘正句＋产品 END/LEN/端点差/站锚∈体界〕；首跑 4 红＝s36 短名记法/表头IG 无空格/s42 单空格/写判定句在详情档——全改本窗钉值，零证据档改动）＋同域 battle_fx_env 系 5 套件 **41/41**（8/8/6/12/7）＋render_splat_e0300 **16/16**（均 `.local/run_test_temp.sh` 隔离通道实际输出 test result ok，0 failed）＋`cargo check -p war3 --lib` **EXIT=0**（1 告警＝erefs∈prmaps_patrol.rs 非本窗面）＋触及六件 rustfmt 幂等＋行尾守恒（六件纯 LF 维持）。
- **登记面**：e0313.md 消费注记廿五（纯追加零旧句改动）；台账本节；tr-render 前沿行（第73轮置顶＋第72轮「下一刀＝W9」销案注记）；任务记录 `.zcode/plans/render-splat-strip-w9-20261211.md`；零 EVIDENCE.md（索引 token 归收班窗，EV7/EV8 先例）；他窗在途件（wsimev8 系 raw/jobs＋glue/menuflow/e0325 系）零触碰零卷入。
- **下一刀**＝运行期面沿留（EV8 §I：§H2＝E-0267 归属窗／§H3 残余取址传参回写核／§H4 朝向语义与 +0x230..0x23c 四域业务名／§I.4 s10/s35/s36 业务名／§I.5 槽体与三体数值对拍＝他机/用户配合）＋驱动窗接线维持（§I.6＝wf vt 槽 12 op0x14 原样续载）；设备带登记面（产品不建模）口径维持。

### w44 第74轮（2026-12-12）＝SPLAT-STRIP-EV9 世界渲染线纯取证窗：E-0313 增补（SPLAT-STRIP-EV9）EV8 §I.4 三业务名清账——①s35 期望值 0x414f636c 定谳＝CAbilityChainLightning 类型 ID（'lcOA'；虚表体 0x6f4bbaf0→COL 0x6fa97f98→TD .?AVCAbilityChainLightning@@，槽偏 +0x1c slot7 与 s35 体虚调槽对合）／②s10 读方普查＝负结论定谳（47 站 [reg+0x28] 甄别全非 CRope 系＋八体零外部 E8＋返回值静态零消费；值域谱 {0,10,11,14,15}）／③s36＝0xd01a3 周期事件间隔供给体（DAT_6fb593bc 0.1f 写形六类普查 0 站＝编译期常量；s30 注册 this＝[+0x64] CAgentTimer 子对象；0xd01a3 全库恰 2 站注册/分派闭环）／④SLK 语料对照＝UnitBalance 60 列/UpgradeData 33 列/全库 63 SLK 三字段零对应列＋'lcOA'/'msAA' 单元格零命中（零 REA 深取证、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读）

- **任务与号位**：EV8 §I.4（s10/s35/s36 业务名未证）＋任务书③SLK 对照；开工实读本台账末节＝第 73 轮（W9 消费注记廿五「余额＝s10/s35/s36 业务名未证」未被清账）→顺延认领第 74 轮；动前 certutil 核 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a` 一致；避雷清单核＝WSIM-EV13 域（e0340/e0250/e0256/e0219/e0261/battle 台账/tr-battle）＋MENU-EV23 域（e0341/menu 台账/tr-glue）零触碰零卷入。任务记录 `.zcode/plans/e0313ev9-20261212.md`。
- **取证面（零桥 capstone＋PE 直读＋MPQ 语料＋REA 共享桥 job 一批）**：①imm 0x414f636c 全 .text 恰 3 站→0x6f4bbaf0 唯一 .rdata 引用 0x6f9c8d90→表基 0x6f9c8d74→COL→TD 名＝CAbilityChainLightning 定谳；s35 体 0x6f4bf040 字节级全录（ret 站 0x6f4bf075/指令 54B）；FUN_6f4b8930 E8 恰 11 站四组分类（B 真比较 1／A 期望值装载→slot7 前导 5〔宿主 0x6f4214d0 等五体 TRef 获取形在档〕／C 注册带 2〔FUN_6f0308c0＝DAT_6fbb82bc 管理器 (key,typeID) 双键查/建；'msAA'0x4141736d 与'whOA'0x414f6877 新 4CC 沿留锚〕／D 类型 ID 参与查找 3）；②s10 装配面（六族体各恰 1 slot10 引用＋CRope 基值 3 表＋CAgent 基体 12 表对合）＋七体 18B 形 `55 8b ec|ff 75 08|e8 基|83 c0 N|5d|c2 04 00`（N 谱 14/14/11/14/15/11/10；CAgent 基体 `33 c0 c2 04 00` 恒 0＝E-0178 槽10 对合）＋基体 E8 165 站（「基体+N」泛模式）＋读方负结论三通道（生命周期 53 体集合零 [reg+0x28] 站／47 站宿主甄别＝slot9 转发壳结构站 0x6f0384d8＋CStatBar/CHeroLevelBar/CUnitTip UI 条族＋CAgentTimer 子对象站／八体零外部 E8）＝s10 不落猜测名沿留运行期；③s30 尾段字节级（EV8 raw h 复读＋零桥对合：call [vt+0x90](&param_1)→comiss 对 0.0f→push 0xd01a3→lea ecx,[esi+0x64] call FUN_6f043700＝注册 this 为 CAgentTimer 子对象）＋DAT_6fb593bc 写形 0 站/读形 17 站＋0xd01a3 恰 2 站＝s36 业务名「0xd01a3 周期事件间隔供给体」定谳（Drain 0.0f 不注册走 s42 独立周期源；CRopeBase bit1＝启用旗）；④SLK（E-0340EV3 配方）＝关键词列零命中＋4CC 单元格零命中＝三字段编译期常量互证。
- **登记面**：e0313.md 增补（SPLAT-STRIP-EV9）节纯追加（§A–§F＋契约增量 E13as–E13av 四行）；台账本节；tr-render 前沿行（第 74 轮置顶＋第 73 轮「下一刀＝运行期面沿留」销案注记）；探针 `evidence/parsers/probe_e0313v_splatstrip_ev9_static.py`（sha256 `13fea924…72707`）37/37＋摘要 `evidence/summaries/e0313v-splatstrip-ev9-static.txt`（sha256 `60c8c09a…dd00b`）双跑同哈希；REA job `evidence/jobs/e0313v-splatstrip-ev9-a.json`＋raw `evidence/raw/out-20261212083439-…a9v4.json`（sha256 `f66a5d62…c03f`）；任务记录新件；零 EVIDENCE.md（索引 token 归收班窗）。
- **首跑红核账（探针 7 红，全改本窗钉值）**：G1.2 slice 长 8B 非 6B／G3.2 esi-edi 混用＋窗位／G3.3 窗位／G3.4 mov edx,eax 实为 8B D0 非 89 C2／G4.1 族体形漏 `push ebp; mov ebp,esp` 前导与 `pop ebp`／G4.5 基体实为 ret 4 非 ret／G7.2 s30 窗起点错位——实字节转储后改钉全绿 37/37（自检红先核自己钉值先例）。
- **沿留移交**：s10 N 量纲＝运行期面（§I.5 对拍观察）／s35 A 组 5 站比较消费面＝归属窗裁／'whOA' 0x414f6877 与 'msAA' 0x4141736d（131 站 CAbility 域基型 ID 面）＝能力域窗沿留锚／EV8「57B」记法差（实测 54B）＝EV8 归属窗记法候选／EV8 §I 余项（§H2/§H3/§H4/§I.5 他机对拍/§I.6 驱动窗）原样接转。

### w44 第75轮（2026-12-12）＝SPLAT-STRIP-W12 世界渲染线纯消费写码窗：E-0313 增补（SPLAT-STRIP-EV9）契约增量 E13as–E13av 消费——①s35 正名「关联对象型签校验谓词」（期望值＝CAbilityChainLightning 类型 ID 0x414f636c 'lcOA'；s37 步长分支语义句并入＝关联对象非 CAbilityChainLightning 型时步长 12 否则 25）／②s10 负结论对齐（业务名静态不可证＝不落猜测名沿留运行期 §I.5＋值域谱 {0,10,11,14,15}＋读方三通道全负句）／③s36 正名「0xd01a3 周期事件间隔供给体」（0.1f 写形 0 站编译期常量＋s30 注册 this＝[+0x64] CAgentTimer 子对象＋Drain 0.0f 不注册走 s42＋CRopeBase bit1 启用旗）／④E13av SLK 对照负结论登记面注记（三字段零对应列；E-0340EV3 Balance 'type' 列 join 配方借注仅指认零落码）（零 REA job、零新 E-ID、零 crates 行为改动、零 War3.exe 启动/attach、零运行期探针、零视觉判读）

- **任务与号位**：任务书 SPLAT-STRIP-W12（消费 470e9169 EV9 三业务名定谳面）；开工实读本台账末节＝第 74 轮（EV9 已登记、e0313.md 末节后无消费注记廿六＝EV9 未被消费非核转窗）→顺延认领第 75 轮；动前 sha256sum 核 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a` 一致；哨兵 clean（开工 HEAD 54b4ca05）；避雷清单核＝WSIM-EV14 域（e0340/e0250/e0256/e0219/e0261/battle 台账/tr-battle/bsev13 系新件）＋MENU-W13 域（menuflow 倒计时承载/e0341/menu 台账/tr-glue）＋game_hud/** M 件＋render walk·mod/tick_exec state M 件零触碰零卷入。任务记录 `.zcode/plans/splat-strip-w12-20261212.md`。
- **消费面（零 REA job；查库先行零重复取证）**：EV9 §A/§B/§C/§D/§F 现文为唯一权威面；落点勘正＝契约表写 `lightning.rs` 而 fx_env::lightning 零既有 s35/s10/s36 句（grep 实证）→实落点 lightning_strip 模块：模块头 ③ EV9 消费段（E13as/E13at/E13au/E13av 四组注记）＋④ UNPROVEN 余额句改写（旧「八族 42 槽业务名余额」句销案＝s35/s36 已定谳、s10 负结论、余额＝N 量纲运行期＋s35 A 组 5 站沿留）＋ABSENT_FACES 条 6 同步改写＋缺席登记面范围句扩 E13as–E13av；family_vt.rs E13am 块注记升级（s36 形状句后并 E13au 定谳句／s35 正名与期望值链句／s37 语义句／s10 负结论与值域谱句／E13av SLK 借注句）。
- **登记面**：e0313.md 消费注记廿六纯追加；台账本节；tr-render 前沿行（第 75 轮置顶＋第 74 轮降前序）；产品两件注记级对齐＋套件扩展 55→56；任务记录新件；零 EVIDENCE.md/TRACKS.md（索引 token 归收班窗）。
- **首跑红核账（1 红，全改本窗钉值）**：检查计数钉「PASS 37/37」对 EV9 摘要无「PASS n/n」总行记法（37 条逐条 [PASS]）＝改钉逐条计数 37＋零 [FAIL] 全绿（自检红先核自己钉值先例）。
- **沿留移交（EV9 §E 原样）**：s10 N 量纲＝运行期面（§I.5 对拍观察）／s35 A 组 5 站 esi/edi 语义弱证比较消费面＝归属窗裁／'whOA' 0x414f6877 与 'msAA' 0x4141736d＝能力域窗沿留锚／EV8 §I 余项（§H2/§H3/§H4/§I.5 他机对拍/§I.6 驱动窗）原样接转。
### w44 第76轮（2026-12-12）＝SPLAT-STRIP-EV10 世界渲染线纯取证窗：E-0313 增补（SPLAT-STRIP-EV10）——W12 第75轮沿留移交清账（①s35 A 组 5 站 esi/edi 语义弱证升格定谳＝FUN_6f02fbf0 型签门 edx 实参消费＋五宿主归属＝0x6f4c6e10 两表 slot271／②'whOA' 类身份定谳＝CAbilityHealingWave＋'msAA' E-0310 在库对合／③EV8 §I 余项抽核＝§H3 直压站被调方回写抽核 24 体零写通＋§H2＝E-0267 未决⑥现读维持／④s10 两步派发通道补查＝15 站候选零 CRope 域／⑤EV8「s35 57B/22条」记法裁定＝实测 20 条 54B；零桥 capstone＋在档 raw 消费＋REA 共享桥 job a/b 两批；零 crates、零 War3.exe 启动/attach、零运行期探针、零视觉判读）

- **任务与号位**：任务书 E-0313EV10（清 W12 c6a80dff 第 75 轮沿留移交＋EV8 §I 余项静态面）；开工实读 tr-render 前沿＝第 75 轮（与任务书快照一致，沿留节未被清账非核转窗）→顺延认领第 76 轮；动前 certutil 核 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a` 一致；哨兵 clean（开工 HEAD a914b86f）；避雷清单核＝WSIM-EV15 域（e0340/e0250/e0256/e0219/e0261/battle 台账/tr-battle）＋BIN-TEST-FIX-W 域（bin/game_client/main.rs）＋MENU-W14/P3-GLUE-W 域（menuflow/e0341/menu 台账/tr-glue/e0270/e0271）零触碰零卷入；R254＝WSIM-W11 对局线消费窗（battle 台账，已落库）＝任务书陈旧引用注记，⑤按「第 75 轮沿留节现读选批」口径执行。任务记录 `.zcode/plans/e0313ev10-20261212.md`。
- **取证面（零桥 capstone＋PE 直读＋在档 raw 消费＋REA 共享桥 job a/b 两批）**：①五站（0x6f421540/0x6f435acf/0x6f44b21f/0x6f459d4a/0x6f4c6e72）字节级同构窗＝`call FUN_6f4b8930→mov edx,[obj]; mov ecx,obj→mov esi/edi,eax→call [edx+0x1c]（slot7）→mov edx,esi/edi; mov ecx,eax→call FUN_6f02fbf0`＝esi/edi 消费站＝FUN_6f02fbf0 edx 实参（EV9「伪码未显式消费」＝Ghidra 寄存器实参原型未解析伪影；窗内 cmp/test 读站 0）＝TRef 型签门获取形（E-0231 FUN_6f0380b0/E-0278 DialogCreate/E-0292 同形底座对合）；归属＝COL 锚通道（vtable−4 指针→COL sig=0→TD+8 内联名；已知锚 0x6f9c8d74 slot7 复现校准）：0x6f4c6e10＝CAbilityChainLightning 虚表 slot271（0x6f9c91b0）＝CAbilityHealingWave 虚表 slot271（0x6fa33644）＝基类共享虚方法未覆写形；0x6f4214d0 唯一 caller＝FUN_6f454eb0；三助手 0x6f435a90/6f44b210/6f459cf0＝E8/E9/imm32/.rdata/.data/Ghidra callers 六通道零引用（运行期触达未决）；域＝CAbility 域（0x6f42–0x6f4c）。②'msAA' 0x4141736d＝E-0310 在库承载（CAbilitySimpleSpell 'AAsm' 同 dword 双读法注记；FUN_6f3f8300 6B 体 `b8 6d 73 41 41 c3`＋E8 callers 恰 131＝EV9 数字复现；自由 getter 0x6f3fd101；注册站 0x6f40dc0d）＝无空洞；'whOA' 0x414f6877＝类身份定谳 CAbilityHealingWave（getter 0x6f5c9260 虚表 slot7 COL 锚；自由 getter 0x6f5c60a0 E8 恰 8∈能力体域；注册站 0x6f5d606d∈0x6f5d6060＝唯一 caller 0x6f4692b0 初始化带）；imm 各恰 3 站。③§H3 抽核＝EV8 job j xrefs（3653/442）零桥 operand-hit 复现 3586/416（EV8 §9 精确对合）＋直压站 983→修正参槽（仅 push 计数）105 对/631 站（窗未解 352）＋抽核 24 被调方伪码（job a）＝目标参写通 0 体（23 零写＋FUN_6f6773f0 param_1 门保护早退体 `*param_1==DAT_6fbb81d4`→FUN_6f66e050+return＝尾段释放块对常量站不可达）；覆盖 462/631＝73%；签名对合锚 6f043700 param_1×37（E-0213）/6f6b1660 param_2×4（EV8 §C）/6f6773f0 param_1×9；§H2＝e0267.md 现读未决⑥仍未闭＝维持沿留归 E-0267 域窗。④s10 两步派发通道＝`mov r,[x+0x28]`→扫至首个 call/jmp/ret（目的寄存器重定义即死）→call r 候选恰 15 站＝CGxDeviceOpenGl slot0 体 6f0eb600×3（GL 表 0x6f95d960＝EV4 在档）/CGxDeviceD3d slot0 体 6f0f02b0×3（0x6f95d87c）/0x6f7c–0x7d 域七体（3 站 Ghidra not_in_procedure）/FUN_6f88a060×1（0x6f88 AI 域＝EV5 §G 记号）＝零站∈CRope 八族域（0x6f49–0x6f6c）＝s10 负结论补强四通道。⑤s35 体 0x6f4bf040 实测 20 条/54B [0x6f4bf040,0x6f4bf076) ret c3 单字节 @0x6f4bf075（EV9 实测一致）＝EV8「57B 22条」过扫粘连记法裁定销案（EV8 原句不动，勘误体例；产品侧零 s35 体长锚 grep 实证）。
- **探针与摘要**：`evidence/parsers/probe_e0313w_splatstrip_ev10_static.py` **31/31**→摘要 `evidence/summaries/e0313w-splatstrip-ev10-static.txt`（9,241 B 纯 LF，--write/--check 双跑同哈希 sha256=`4842a96094df29e847d33e1e34e6a4ac4e5c4d209804cf6a4a88ff049863713f`）；REA job a（procedure_assembly×5＋procedure_callers×7＋resolve×12＋batch_decompile 24 体）raw `out-20261212102819-…jnhc.json`（sha256 `96b9b5c3…cc38a`）＋job b（resolve×4＝G4 新增站容器）raw `out-20261212103546-…ch8p.json`（sha256 `11bbacbf…4cc96`）；job 定义两件入 `evidence/jobs/`。
- **首跑红核账（探针 4 红，全改本窗钉值）**：G2.4 比较对象把 len 写成 []／G3.6 ret 尾空格 endswith 漏空格／G4.1 窗界从「N 条上限」改原理化规则〔扫至首个控制流，候选 11→15＝补 job b〕／G6.1 ret_form 双空格——实字节复测后改钉全绿（自检红先核自己钉值先例）。
- **登记面**：e0313.md 增补（SPLAT-STRIP-EV10）节纯追加（§A–§F，2043→2085 行纯 LF 守恒）；台账本节；tr-render 前沿行（第 76 轮置顶＋第 75 轮降前序＋销案注记；纯 LF 13 行维持）；探针/摘要/job/raw 新件；任务记录新件；零 EVIDENCE.md/TRACKS.md（索引 token 归收班窗）；零 crates/ 触碰；他窗在途件零触碰零卷入。
- **沿留移交（第 77 轮起）**：§H3 长尾 callee＋352 窗未解直压站＝全量闭合归后续取证窗或运行期对拍／三助手静态零引用运行期触达面＝归能力域窗或运行期面／'msAA'/'whOA' 归能力域窗（'whOA' 已具名 CAbilityHealingWave）／0x6f7c–0x7d·0x81 域类身份细裁归相应域窗／EV8 §I 余项原样（§H2＝E-0267 未决⑥／§H4／§I.5 他机对拍／§I.6 驱动窗）／s10 N 量纲运行期面维持。
### w44 第77轮（2026-12-12）＝SPLAT-STRIP-W13 世界渲染线纯消费写码窗：E-0313 增补（SPLAT-STRIP-EV10）定谳面消费（第76轮 `e22b3bb4` 摘要 31/31）——任务书①②③④⑤全量：①E13aw s35 A 组 5 站消费面定谳＝TRef 型签门获取形（FUN_6f02fbf0 edx 实参＝期望值 'lcOA' 0x414f636c；ecx＝slot7 虚调实际值；窗内 cmp/test 读站 0；EV9「伪码未显式消费」＝Ghidra 寄存器实参原型伪影销案〔EV9 §E.2〕；E-0231/E-0278/E-0292 同形底座对合）＋五宿主归属＝0x6f4c6e10 两表 slot271（CAbilityChainLightning 0x6f9c91b0／CAbilityHealingWave 0x6fa33644）基类共享虚方法未覆写形＋0x6f4214d0 唯一 caller FUN_6f454eb0＋三助手静态六通道零引用死码候选不裁＝域归属 CAbility 域／②'whOA'＝CAbilityHealingWave 归能力域窗（render 侧 TRef 门对合注记·产品不建模）／③E13ax s35 体长记法裁定＝54B/20 条为准（EV8 过扫粘连记法＝跨体 +3B/+2 条；EV8 原句不动勘误体例）／④E13ay EV8 §H3 抽核定谳登记面＝直压站修正参槽 105 对/631 站＋抽核 24 体零写通覆盖 73%／⑤EV10 §F 沿留移交登记不取证；注记级对齐零行为改动；零 REA job・零 crates 行为改动・零 War3.exe 启动/attach・零运行期探针・零视觉判读

- **任务与号位**：任务书 SPLAT-STRIP-W13（消费 e22b3bb4 EV10 定谳面）；开工实读 tr-render 前沿＝第 76 轮（与任务书快照一致）＋e0313.md 末节后无消费注记廿七＝EV10 未被消费非核转窗→认领第 77 轮；动前 sha256sum 核 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a` 一致；哨兵 clean（开工 HEAD e22b3bb4）；避雷清单核＝WSIM-W14 域（world_sim_sub/**、motion 域、battle 台账、tr-battle、e0340/e0250 等 M 件）＋P3-GLUE-W 域（e0270/e0271、tr-glue）＋CAM-EV3 用户窗域（camera_fog/**、camera 系 evidence）＋render/tick_exec M 件他窗域零触碰零卷入。
- **消费面（零 REA job；查库先行零重复取证）**：EV10 §A/§B/§C/§D/§E/§F 现文为唯一权威面（e0313.md 增补节 2045–2085 行）；查库命中即引零重证＝E-0231 FUN_6f0380b0／E-0278 DialogCreate／E-0292 FUN_6f02fbf0（TRef 型签门底座三源）＋E-0310（'msAA' 0x4141736d 在库承载）＋E-0213（FUN_6f043700 首参＝周期块址签名对合锚）＋EV8 §9（xrefs 3653/442 operand-hit 对合源）＋W12 grep 产品侧零 s35 体长锚实证。产品落点＝`lightning_strip.rs`（③ EV10 消费段 E13aw/E13ax/E13ay＋④ 余额句改写＋缺席登记面范围句扩 E13aw–E13ay＋ABSENT_FACES 条 6 改写〔旧「esi/edi 语义弱证沿留」句销案→正名句＋三助手沿留＋§H3 抽核余量〕）＋`lightning_strip/family_vt.rs`（E13am 块注记升级三段 E13aw/E13ax/E13ay）。
- **登记面**：e0313.md 消费注记廿七纯追加；台账本节；tr-render 前沿行（第 77 轮置顶＋第 76 轮降前序＋消费注记）；产品两件注记级对齐＋套件扩展 56→57；任务记录新件；零 EVIDENCE.md/TRACKS.md（索引 token 归收班窗）。
- **沿留移交（第 78 轮起）**：EV10 §F 原样（§H3 长尾 callee＋352 窗未解直压站＝全量闭合归后续取证窗或运行期对拍／三助手运行期触达面＝归能力域窗或运行期面／'msAA'/'whOA' 归能力域窗〔'whOA' 已具名 CAbilityHealingWave〕／0x6f7c–0x7d·0x81 域类身份细裁归相应域窗／EV8 §I 余项原样〔§H2＝E-0267 未决⑥／§H4／§I.5 他机对拍／§I.6 驱动窗〕／s10 N 量纲运行期面维持）。
## 第 78 轮＝SPLAT-STRIP-EV11 世界渲染线纯取证窗（2026-12-12，E-0313 增补（SPLAT-STRIP-EV11）；摘要 20/20；raw sha256=8a91202005727d0077d066823361f3c7781f6d9c9ff57541e652446b736d0143；零桥 capstone＋在档 raw 消费＋REA job 一批）

- **任务与号位**：任务书 E-0313EV11（清 W13 第 77 轮沿留移交＝EV10 §F 原样六项）；开工实读 tr-render 前沿＝第 77 轮（与任务书快照一致）＋e0313.md 末节＝消费注记廿七后无 EV11 节＝沿留未被清账非核转窗→认领第 78 轮；动前 certutil 核 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a` 一致；哨兵 clean（开工 HEAD 4076afb9）；避雷清单核＝WSIM-EV17 域（e0340/e0250/battle 台账/tr-battle）＋P3-GLUE-W 域（e0270/e0271/tr-glue）＋MENU-W14 已收班域保形＋render/tick_exec M 件他窗域零触碰零卷入。
- **取证面（①–⑥ 三择一落档）**：①§H3 长尾 callee 精化选批＝**清账**（≥2 站 callee 37 体逐体写通核＝0；regex (?!=) 记法精化＝EV10 G5.4 比较读形误报勘正候选定谳、EV10 24 体结果不受影响；门族扩员 0x6f64bfb0/0x6f209f40 两枚门比较体；覆盖 462+142=604/631 站 95%；余量 27 个 1 站对沿留）／②352 窗未解直压站＝**全量分类闭合**（间呼 343＋jmp 前向 8＋jmp 回边 1；间呼 32 形全 call [reg(±disp)] 虚派发谱登记；尾跳 9 站 resolve 同体对合＝本体内分支/回边站非跨体消费）／③0x6f7c–0x7d·0x81 域类身份＝**清账**（五体 CEventTimerEvent 虚表 slot390/5276/5791/5799/5815 COL/TD join 定谳＋三松散站同字节副本 ff e0 尾跳形函数边界盲区登记；后续消费归事件域窗）／④三助手＝**维持登记**（rdata 零锚复测＋六通道零引用维持归能力域窗）／⑤s10 N 量纲＝**维持**（EV9 §B 值域谱句现读；运行期面归他机）／⑥EV8 §I 余项＝**维持核**（§H2＝E-0267 未决⑥现读／§H4／§I.5／§I.6 原样零触碰）。
- **账目**：e0313.md 增补（SPLAT-STRIP-EV11）节纯追加＋evidence/parsers/probe_e0313x_splatstrip_ev11_static.py＋evidence/summaries/e0313x-splatstrip-ev11-static.txt＋evidence/jobs/e0313x-splatstrip-ev11-a.json＋evidence/raw/out-20261212122906-e0313x-splatstrip-ev11-a-awc3.json＋tr-render 前沿行整行替换＋任务记录新件；EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰。
- **验证**：探针 20/20 PASS＋摘要 --write/--check 双跑同哈希 sha256=5034441c63499ce70baeebfe24008153b862ae12fd0a2a61cb21716f24193c0a；班中首跑 5 红全自身钉值/口径（回边站方向颠倒/长尾口径误用全集/singles 未排 JOB24/head 截 14B 应 15B/值域谱句钉错档）＝真值复测改钉全绿；全量未跑（多窗口令 2026-12-05；纯取证零 crates 故 cargo 不适用）。
- **沿留移交（第 79 轮起）**：§H3 长尾 27 个 1 站对（登记面余量）＋三助手运行期触达面归能力域窗＋'msAA'/'whOA' 归能力域窗〔'whOA' 已具名 CAbilityHealingWave〕＋EV8 §I 余项原样（§H2＝E-0267 未决⑥／§H4／§I.5 他机对拍／§I.6 驱动窗）＋s10 N 量纲运行期面＋CEventTimerEvent 域后续消费归事件域窗；下一写码窗＝EV11 登记面注记级对齐候选（lightning_strip.rs ABSENT_FACES/§H3 句同步）。
### w44 第79轮（2026-12-12）＝SPLAT-STRIP-W14 世界渲染线纯消费写码窗：E-0313 增补（SPLAT-STRIP-EV11）定谳面消费（第78轮 `e9a833ad` 摘要 20/20）——EV11 登记面注记级对齐零行为改动：〔§A〕§H3 长尾句同步＝≥2 站 callee 37 体逐体写通核 0（regex 三形带 (?!=)）＋G5.4 regex `\s*=` 吞 `==` 比较读形误报勘正候选定谳（EV10 24 体结果不受影响）＋门族扩员 0x6f64bfb0/0x6f209f40＝覆盖 604/631 站（95%）·余量 27 个 1 站对沿留／〔§B〕352 窗未解直压站全量分类闭合句＝间呼 343（32 形全 call [reg(±disp)] 虚派发谱）＋jmp 前向 8＋jmp 回边 1（尾跳 9 站 resolve 同体＝非跨体消费）／〔§C〕CEventTimerEvent 域归属注记＝五体 slot390/5276/5791/5799/5815（vtable 基 0x6fa5d8e0）＋三松散站函数边界盲区＝域后续消费归事件域窗·产品不建模；零 REA job・零新 E-ID・零 crates 行为改动・零 War3.exe 启动/attach・零运行期探针・零视觉判读

- **任务与号位**：任务书 SPLAT-STRIP-W14（消费 e9a833ad EV11 定谳面）；开工实读 tr-render 前沿＝第 78 轮（与任务书快照一致）＋e0313.md 末节＝EV11 节后无消费注记廿八＝未被消费非核转窗→认领第 79 轮；动前 certutil 核 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a` 一致；哨兵 clean（开工 HEAD cf88db85）；避雷清单核＝battle EV17 消费窗在途（objdb/unit_attrs 系/motion_cluster/e0250/e0340）＋CAM 窗在途（world_build.rs/cam-finish-brief）＋compiler 窗在途（script_runtime/compiler 系四件）＋audio 取证窗在途（audio-asset-ledger/tr-audio/e0221/audio-ev11 系新件）零触碰零卷入。
- **消费面（零 REA job；查库先行零重复取证）**：EV11 §A/§B/§C 现文为唯一权威面（e0313.md 增补节 2092–2140 行）；查库命中即引零重证＝E-0213（FUN_6f043700 首参＝周期块址＝长尾最高频 37 站 callee 对合锚）＋EV8 §C（FUN_6f6b1660 param_2＝缩放系数实参形互证）＋EV8 §9（operand-hit 3586/416 对合源）＋EV10 G5.2（105 对/631/352 配对源）＋E-0267（未决⑥现读）＋EV9 §B（s10 值域谱句）。产品落点＝`lightning_strip.rs`（③ EV11 消费段＋④ 余额句 EV11 §D 维持注＋缺席登记面范围句扩 EV11 §A–§G＋ABSENT_FACES 条 6 改写＝旧「长尾 callee＋352 窗未解站沿留」句销案→覆盖 95%＋27 个 1 站对沿留＋352 分类闭合＋CEventTimerEvent 域归属）＋`lightning_strip/family_vt.rs`（E13am 块注记升级 EV11 §A/§B/§C 三段）。
- **登记面**：e0313.md 消费注记廿八纯追加；台账本节；tr-render 前沿行（第 79 轮置顶＋第 78 轮降前序＋消费注记）；产品两件注记级对齐＋套件扩展 57→58；任务记录新件；零 EVIDENCE.md/TRACKS.md（索引 token 归收班窗）。
- **沿留移交（第 80 轮起）**：EV11 新余量＝§H3 长尾 27 个 1 站对（登记面余量·运行期对拍可一并覆盖）＋EV10 §F 余额维持（三助手 0x6f435a90/6f44b210/6f459cf0 运行期触达面归能力域窗／'msAA'/'whOA' 归能力域窗〔'whOA' 已具名 CAbilityHealingWave〕／EV8 §I 余项原样〔§H2＝E-0267 未决⑥／§H4／§I.5 他机对拍／§I.6 驱动窗〕／s10 N 量纲运行期面维持）＋CEventTimerEvent 域后续消费归事件域窗。
### w44 第80轮（2026-12-12）＝SPLAT-STRIP-EV12 世界渲染线纯取证窗：E-0313 增补（SPLAT-STRIP-EV12）——W14 第79轮沿留移交清账＝①§H3 长尾余量 27 个 1 站对逐体写通核＝0（EV10/EV11 口径 regex 三形带 (?!=)＋门比较读形特判；27 体伪码＝在档复用 7＋本窗 job batch_decompile 20＋resolve 20 站全自容器）＝覆盖推进 462+142+27＝631/631 站（100%）＝§H3 直压站面静态全闭／②广义站台实参交叉核＝逐站窗口实参表解码 27 站 dat_param＝配对槽全等（修正参槽公式站级验证）＋体内全参写形真写通 0＋值传播 5 体 6 处（param_1←reg=eax＝lea 装载调用方局部缓冲出参收常量值非常量写回）／③门族第三枚＝0x6f6053c0 `*param_3 == DAT_6fbb81d4` 分支门比较读形（真支 FUN_6f61bc20／假支 FUN_6f61bc30(0,0,1,1)→FUN_6f46f440；门族累计四枚）／④EV10 §F 余额维持核＝三助手零锚维持＋§H2＝E-0267 未决⑥现读＋s10 值域谱句现读＋'msAA'/'whOA' 能力域窗维持／⑤CEventTimerEvent 域归属登记＝后续消费归事件域窗；零桥 capstone＋PE 直读＋在档 raw 消费＋REA job 一批（open_binary＋batch_decompile 20 体＋resolve 20 站；raw `4b7dfbbc…ad35`）；探针 probe_e0313y 27/27＋摘要双跑同哈希 `07342350…ab7a`；零 crates、零 War3.exe 启动/attach、零运行期探针、零视觉判读

- **任务与号位**：任务书 SPLAT-STRIP-EV12（清 W14 bf256a2f 第 79 轮沿留移交＝EV11 §G 余额＋EV10 §F 余额维持）；开工实读 tr-render 前沿＝第 79 轮（与任务书快照一致）＋台账末节＝第 79 轮节＝沿留未被清账非核转窗→认领第 80 轮；动前 certutil 核 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a` 一致；哨兵 clean（开工 HEAD 1dfcad64）；REA 桥热队列 0（ev19/ev26 系在途件零插队零清队）；避雷清单核＝WSIM-EV19 域（e0340/e0250/battle 台账/tr-battle/ev19 系）＋MENU-EV26 域（e0341/e0325/tr-glue/menu 台账/ev26 系）＋compiler 窗域（script_runtime/compiler 系四件）＋INDEX 窗域（EVIDENCE.md/TRACKS.md）零触碰零卷入。
- **登记面**：e0313.md 增补（SPLAT-STRIP-EV12）节纯追加；台账本节；tr-render 前沿行（第 80 轮置顶＋第 79 轮降前序＋清账注记）；探针/摘要/job/raw 新件；任务记录新件；零 EVIDENCE.md/TRACKS.md（索引 token 归收班窗）；零 crates/ 触碰；他窗在途件零触碰零卷入。
- **沿留移交（第 81 轮起）**：§H3 直压站面＝静态全闭（631/631＝100%）＝EV10 §F.1 余量句销案（残余＝运行期对拍面 §I.5 归他机）＋值传播面登记（5 体 param_1 出参缓冲收常量值）＋转递面沿留（0x6f66a080 param_2→FUN_6f67f7e0 单层口径外归域窗按需）＋EV10 §F 余额维持原样（三助手运行期触达面归能力域窗／'msAA'/'whOA' 归能力域窗〔'whOA' 已具名 CAbilityHealingWave〕／EV8 §I 余项原样〔§H2＝E-0267 未决⑥／§H4／§I.5 他机对拍／§I.6 驱动窗〕／s10 N 量纲运行期面）＋CEventTimerEvent 域后续消费归事件域窗。
### w44 第81轮（2026-12-12）＝SPLAT-STRIP-W15 世界渲染线纯消费写码窗：E-0313 增补（SPLAT-STRIP-EV12）定谳面消费（第80轮 `65b4803b` 摘要 27/27，sha256 `07342350…ab7a`）——EV12 登记面注记级对齐零行为改动：〔§A〕§H3 直压站面静态全闭销案句同步＝长尾余量 27 个 1 站对逐体写通核 0（regex 三形带 (?!=)＋门比较读形特判；27 体伪码＝在档复用 7＋本窗 job batch_decompile 20＋resolve 20 站全自容器）＝覆盖推进 462+142+27＝631/631 站（100%）＝EV11「604/631 95%＋27 个 1 站对沿留」余量句销案＋广义站台实参交叉核＝DAT 指针参零写通·dat_param＝配对槽 27/27 全等（修正参槽公式站级验证）＝配对槽漂移封死／〔§B〕值传播面登记（5 体 param_1 出参缓冲收常量值＝0.0f 值拷贝·reg=eax＝lea 装载调用方局部缓冲后 push）＋转递面沿留（0x6f66a080 param_2→FUN_6f67f7e0 归域窗按需）＝登记面注记＋门族第三枚＝0x6f6053c0 `*param_3 == DAT_6fbb81d4` 分支门比较读形（门族累计四枚）／〔§C〕EV10 §F 余额维持句＝三助手/'msAA'/'whOA' 归能力域窗/EV8 §I 余项/s10 N 量纲＝EV12 §D 维持注＋CEventTimerEvent 域归属登记＝EV12 §E 现读维持（域后续消费归事件域窗）；零 REA job・零新 E-ID・零 crates 行为改动・零 War3.exe 启动/attach・零运行期探针・零视觉判读

- **任务与号位**：任务书 SPLAT-STRIP-W15（消费 65b4803b EV12 定谳面）；开工实读 tr-render 前沿＝第 80 轮（与任务书快照一致）＋台账末节＝第 80 轮节＝沿留未被清账非核转窗→认领第 81 轮（班中无撞号）；动前 certutil 核 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a` 一致；哨兵 clean（开工 HEAD 0ce7ec2f）；避雷清单核＝CAM 窗在途（windowed.rs/terrain_overlay/plan.rs M 件＋cam-finish-brief 新件）零触碰零卷入（AUDIO-W14/MENU-W15/WSIM-W18 等并行窗已收口落库，触及件与本窗七件零交集）。
- **消费面（零 REA job；查库先行零重复取证）**：EV12 §A/§B/§C 现文为唯一权威面（e0313.md 增补节 2147–2192 行）；查库命中即引零重证＝EV8 job j raw（站清单源）＋EV10 G5.2/EV11 G1 配对源＋EV11 G4.4 singles 口径＋EV11 G4.5 门族＋EV8 §C＋EV10 §B（'whOA'/'msAA'）＋E-0267（未决⑥现读）＋EV9 §B（s10 值域谱句）。产品落点＝`lightning_strip.rs`（③ EV12 消费段＋④ 余额句 EV12 §D 维持注＋缺席登记面范围句扩 EV12 §A–§F＋ABSENT_FACES 条 6 改写）＋`lightning_strip/family_vt.rs`（E13am 块注记升级 EV12 §A/§B/§C 三段）＋套件扩展 58→59。
- **登记面**：e0313.md 消费注记廿九纯追加；台账本节；tr-render 前沿行（第 81 轮置顶＋第 80 轮降前序＋消费落注括注）；产品两件注记级对齐＋套件扩展 58→59；任务记录新件；零 EVIDENCE.md/TRACKS.md（索引 token 归收班窗）。
- **沿留移交（第 82 轮起）**：EV12 §F 沿留原样接转＝EV10 §F 余额维持（三助手运行期触达面归能力域窗／'msAA'/'whOA' 归能力域窗〔'whOA' 已具名 CAbilityHealingWave〕／EV8 §I 余项原样〔§H2＝E-0267 未决⑥／§H4／§I.5 他机对拍／§I.6 驱动窗〕／s10 N 量纲运行期面维持）＋CEventTimerEvent 域后续消费归事件域窗＋§H3 运行期对拍面（§I.5 归他机）＋值传播面/转递面域窗按需消费（登记面已闭合）。

### w44 第82轮（2026-12-13）＝REPLKEY-FIX-W 键 32/34 修复消费对账窗：主面已由并行窗 battle 台账 R289（CAM-TREEFIX-W `96322bef`）落库消费＝按「任务书范围已被并行窗消费」先例（FOCUS7/R193/AUDIO-W5R）转对账核转零重复落码＝套件机械锚补齐（R289 未加测试锚）＋e0279 消费注记九＝零 REA job 零新 E-ID 零行为改动零 War3.exe 启动/attach 零运行期探针 零视觉判读

- **任务与号位**：任务书 REPLKEY-FIX-W（render 台账第 82 轮预取；开工实读 tr-render 前沿＝第 81 轮 SPLAT-STRIP-W15 一致零撞号）；铺证据面与设计期间班中实测同任务书同面窗（CAM-TREEFIX-W）先落库（battle 台账 R289＝其开工 R288 被 WSIM-EV23 占让号）＝两台账零撞号；本窗三件源码设计稿未触盘面（零行为改动纪律）＝班中首笔 Edit 被拒（文件被他窗改写）→git status 定位→读 cam-finish-brief 全文排除→grep 定位 cam-treefix-w 任务记录→其落库后完成对账。
- **消费对账面**：R288 修复契约主面已闭合＝R289 装载域等价承载（`tree_replaceable`＋`complete_replaceables`/`from_reader_with_replaceables`＋world_scene 穿线）＋GPU 读回俯视白 19.2%→0.0%＋地面白 4.1%→0.0%＝报障「俯视白块」修复闭环（HUD 面零贡献归因勘正随 R289）；本窗补 R289 套件锚欠账＝`render_team_color_e0279` 19→22（(e) 节三测试：合成 S7 六锚行锚＋'-' 无值行/真档 War3Patch.mpq DestructableData.slk 209563B sha256 `f84e8717…44e3b` 钉+六锚对合/war3.mpq AshenTree2S.mdx 2745B 前缀钉+TEXS 占位键面+修复前 from_reader 零槽零路径（R286 白垫根因回归锚）+修复后 from_reader_with_replaceables 槽命中+载荷非 1×1 白垫+tex_failed 零+AshenTree.blp 87864B G3 钉——期望值机械转录 probe S7 anchors/R287 G 组钉值）＋e0279.md 消费注记九（消费确认+套件锚+对账发现移交）。
- **对账发现移交（R290 候选；非裁决）**：①ITtw/ATtr 共享模型×异树皮缓存键分键候选（S7 锚同 file 异 texFile；R289 缓存键=裸模型路径）②E-0252 后缀序单源 `resolve_texture_path` 候选（R289 形=尾 .tga 原样/余拼 .blp 一次；引擎=剥扩展+{".tga",".blp"} 循环）③'_' 头门（FUN_6f6a2380 空或 '_' 头→双槽 0 钉 0x6f6a2733）④TEXS 原值改写沿留维持（R289 自声明）⑤队色承载面 R286 mesh 级设计×R289 沿留② per-instance 措辞形歧＝R290 队色窗落码前仲裁。
- **验证**（定向；全量未跑〔多窗口令 2026-12-05〕）＝cargo check -p war3 --lib --features render EXIT=0（8.20s）＋套件 22/22（19 既有零回归＋3 新增；班中 7 笔自检红全自身钉值/类型笔误逐笔修正＝自检红先核自己钉值先例）＋rustfmt 触及件幂等 CLEAN＋触及件 diff 210+/1-（1 删除=(d) 行扩 (e) 行）＝环境注记：world_scene_e0249 3 测试红＝临时盘根写拒绝（Os code 5，2026-12-10 起本机环境面记忆在档；与 R289/本窗零因果，2/5 通过，未代修他窗 helper）。
- **登记面**＝docs/evidence/e0279.md（消费注记九 HEAD blob 追加）＋台账本节（HEAD blob 追加）＋docs/tracks/tr-render.md（前沿行第 82 轮置顶·第 81 轮降前序）＋crates/war3/tests/render_team_color_e0279.rs（(e) 节＋档头 (e) 注＋use 增量）＋任务记录新件＝构造脚本/拼接块/测试日志留 .local/replkey-fix-w/ 不入仓＝零 EVIDENCE.md/TRACKS.md（索引 token 归收班窗）＝R289 三件源码（entity_model_source/game_frame/world_scene）零触碰。
- **沿留移交（第 83 轮起）**＝队色承载面（R290 仲裁后落码：R286 设计原文 mesh 级烘焙+声明下标 12 中性+逐实例 owner 沿留 vs R289 沿留②措辞）＋对账发现复核候选（分键/后缀序单源/'_' 门）＋R289 沿留原样（引擎 tileset→树纹理族映射＋Blight 变体切换＝E-0259/E-0278 域；HUD String 面按勘正后口径独立沿留；R279/R281 清单原样）＋前序第 81 轮沿留（EV10 §F 余额维持原样接转/EV8 §I 余项/§H3 运行期对拍面 §I.5 归他机/值传播面·转递面域窗按需——登记面已闭合）。
### w44 第83轮（2026-12-13）＝UI-BLEND-A-FIX-W UI BLEND 档 α 覆盖累加管线推广窗：E-0223 未决⑤a 延伸消费（第 115 轮 LMCREATE-W 沿留＝tr-render 待取证⑨收口）＝mode 2 带纹理 BLEND quad α 通道自混→覆盖累加＋受影响锚重制＝零 REA job 零新 E-ID 零 War3.exe 启动/attach 零运行期探针 零视觉判读

- **任务与号位**：任务书 UI-BLEND-A-FIX-W；开工实读 tr-render 前沿＝第 82 轮 REPLKEY-FIX-W（台账末节同）一致零撞号→认领第 83 轮（班中无撞号；班中 HEAD 前移两笔 ade23a69 MENU-W20 菜单台账 R224／f38046e8 WSIM-EV25 battle 台账 R296＝本窗三共享档零涉，blob 基点随移 f38046e8）；动前 certutil 核 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a` 一致；哨兵 clean（开工 HEAD ad3c6e8e）；避雷清单核＝WSIM-EV25 域（e0340/e0250/battle 台账/tr-battle/ev25 系）＋MENU-W20 域（e0341/menu 台账/tr-glue/menuflow lan 系）＋INDEX 窗域（EVIDENCE.md/TRACKS.md）＋CAM 窗域（terrain.rs/windowed.rs/terrain_geoset_gpu.rs/world_entry.rs/cam-finish-brief）＋compiler 窗域零触碰零卷入。
- **查库先行**：E-0223 注记六沿留原文＋注记五语义锚（α=128→α 通道自混 191）＋E-0234 六表族（`blend_pair_e0234`/`alpha_test_ref_e0234` 单源）＋E-0085② 枚举域＝全部在档引用零重证；受影响锚全谱排查＝`texture_modes` 12 测试文件逐一甄别（mode 2 真消费面恰 render_direct blend2/t6 对照臂两处＋frameui_texture_e0223 真档 α 边面单调安全；其余 `Vec::new()` mode 0/载体 0xff/ALPHAKEY 1 零涉）＋α 自混语义产品侧 grep 零他处依赖。
- **落码**：`frameui/backend.rs` blend2 α 分量 `(SrcAlpha, OneMinusSrcAlpha)`→`(One, OneMinusSrcAlpha)`（RGB 对/alpha test/mode 分派零改）＋文档注记五处同步（SHADER_FS_PLAIN_BLEND 档注/FramePipeline 结构注/pipeline_blend2 字段注/建管注/载体注「未决」句收口）＋`frameui.rs` DrawList::texture_modes/SOLID_FILL_BLEND_MODE 档注收口；套件锚重制两件＝`render_direct_e0216.rs`（blend2 语义锚 191→255＋空底判别臂 128 vs 修前 64）＋`menu_lmcreate_widgets_e0325.rs`（t6 对照臂改归一臂 255/153）。
- **验证**（定向；全量未跑〔多窗口令 2026-12-05〕）＝cargo check EXIT=0＋11 套件定向读数（清单见 e0223.md 注记七）＋rustfmt 触及四件幂等＋行尾守恒＝继承红三件非本刀因果（temp 根 code 5×4＋game_host_chain 编译红 R191 PlayRequest 欠账）。
- **登记面**：docs/evidence/e0223.md（消费注记七盘面 CRLF 追加/blob LF）＋台账本节（同形追加）＋docs/tracks/tr-render.md（前沿行第 83 轮置顶·第 82 轮降前序·待取证⑨句消费注记）＋产品两件＋套件两件＋任务记录新件＝零 EVIDENCE.md/TRACKS.md（索引 token 归收班窗）＝他窗在途件（cam-finish-brief/ev30-c-template/ev32·ev33 系未跟踪件）零触碰零卷入。
- **沿留移交（第 84 轮起）**＝E-0223 未决⑤a 本体维持（UI 批 flush 体 AlphaMode→GL 状态 setter 零体＝取证面）＋α 因子定性维持（注记六产品内建承载注记，非引擎取证值）＋第 82 轮沿留原样接转（队色承载面 R290 仲裁后落码＋对账发现复核候选〔分键/后缀序单源/'_' 门〕＋R289 沿留＋R279/R281 清单）＋第 81 轮沿留（EV10 §F 余额/EV8 §I 余项/§H3 运行期对拍 §I.5 归他机/值传播·转递面域窗按需——登记面已闭合）。

### w44 第84轮（2026-12-13）＝RENDER-EV-84a E-0223 未决⑤a 本体取证窗：UI 批 flush 体 AlphaMode→GL 状态施加面定谳＝「零体」读法推翻＝批轨全链静态闭合＝零 crates 零 War3.exe 启动/attach 零运行期探针 零视觉判读

- **任务与号位**：任务书 RENDER-EV-84a（消费第 83 轮 UI-BLEND-A-FIX-W 沿留首项＝未决⑤a 本体＋α 因子定性面）；开工实读台账末节＝第 83 轮（tr-render 前沿行同）一致零撞号→认领第 84 轮；动前 certutil 核 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a` 一致；哨兵 clean（开工 HEAD 1fdaebfb＝WSIM-W22 R298；班中零 HEAD 前移）；避雷清单核＝battle 面零触碰（e0340/e0250/tr-battle/battle 台账＝他窗域）＋MENU-EV32 域零触碰（e0341/tr-glue/menuflow）＋EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰＋crates/ 全域零触碰。
- **查库先行（命中即引零重证）**：E-0234 m/n（混合六档表对＋alpha ref 表＋槽38 FUN_6f0e5840＋predraw FUN_6f0eb230＋12-03 增补⑤ blend code=块+0x14）＋E-0303 事实⑤⑥⑦（注册 EDX=fmt→条目+0x18→ctx+0x3a0＋a6a0 实参装载 asm＋直呼站 12 站/4 函数）＋E-0252 ⑦（a6a0 参数定谳＋callers 恰四）＋E-0235 ⑧/E-0299 ⑦＋E-0290＋E-0085②＋E-0011（glBlendFunc 在/glBlendFuncSeparate 不在）＝空洞恰两件（批数组消费端＋+0x194 数组写方）→补录。
- **REA ev34-a..i 九 job 零 isError**（共享热桥 driver 36660；a=FUN_6f0a6850 体+asm+callers／b=FUN_6f12a400+6f134760+6f0a2300／c=FUN_6f0bc8d0+6f18f030+6f0c0110+6f0c0920+6f0bc8d0 callers／d=七站容器 resolve／e=+0x194 三写方+FUN_6f0b7c90+FUN_6f1375c0+FUN_6f12ee90+三写方 callers／f=槽12 asm+FUN_6f0c0260/0150/0430+三 caller resolve／g=FUN_6f0c0260/6f0b7c90 asm+FUN_6f0c1470+两 callers／h=FUN_6f0e44a0／i=FUN_6f0c0830 asm）＋**零桥探针 `probe_e0223ev34_flushchain.py`**（RTTI 正向解码+disp32 普查+E8 直呼普查，3/3 PASS，--write/--check 双跑同哈希 `9c3ce27d…a825d92`）。
- **定谳**＝①批数组宿主＝CSimpleTop（COL 0x6fa6f914→TD `.?AVCSimpleTop@@`，主 vtable 0x6f95c768）+0x2cc 起 50×**UCSimpleBatchedTexture** 0x1C 批槽（TD 串 @0x6fb7d7e8 唯一/零 COL/零 vtable＝非多态纯数据容器；{+0x4 总计数/+0xC cap/+0x10 count/+0x14 buffer/+0x18 unit}）＋**槽12 asm `MOV ECX,[EBP+8]`＝FUN_6f0c0830 ECX=批槽非纹理**（数组宿主读法勘正；rec+0x0C=[tex+0x90] AlphaMode 站 0x6f0c08df；唯一 E8 直呼站 0x6f0c0250）②**CSimpleTop 槽12=FUN_6f0b7c90 编排**（procedure_callers 空=vtable 派发）：逐脏槽 FUN_6f0c0150 复位→注册链（+0x194，10 链）vt+0x3c(slot,sub) 回调汇入→FUN_6f0c0430 qsort（比较器 FUN_6f0c1470=*a−*b 按纹理句柄聚批）→收集（+0x844 RENDERBATCHENTRY@0x6fb7d530）→逐槽 FUN_6f0c0260 ③**FUN_6f0c0260=UI 批 flush 体**（唯一 caller=6f0b7c90）：scratch 4×{x,y,rec.scale×(−500.0)}（[0x6f95ce5c]=−500.0f＝quad 深度=纹理尺度×−500）→FUN_6f0e35b0(13 参)→**fmt=(色指针==0∨AlphaMode>1)?AlphaMode:2**（asm 0x6f0c03a2..b5）→变更检测 {tex,fmt,tilebit}→栈 record {0xf/0xb(bit2=tilebit),1 MODULATE,0,tex,0,fmt}→**FUN_6f0e34b0 设备槽38 暂存→ctx+0x3a0=fmt**→predraw FUN_6f0eb230（E-0234 m）glBlendFunc/glAlphaFunc 施加 ④**未决⑤a 收口＝「零体」推翻**：施加体存在（FUN_6f0c0260+槽12 编排），批记录 AlphaMode（片元 +0x90 生产端=FUN_6f197880 不透明位/FDF 显式）直达 GL 混合状态；产品 mode 2 管线=引擎档 2 精确同值（0x302/0x303+ref 4/255）；旧读法成因=消费注记四只核 HGEOSET 容器路径（直发轨专属），批轨直连设备原语（事实⑥(A)「槽12 批记录→HGEOSET 批」措辞勘正）⑤**α 因子定谳**：glBlendFunc 非 separate（E-0011 导入面）＝引擎 α 自混 a²+d(1−a) 无下游消费＝注记六/七 定性维持、精化「引擎真值=自混形（静态闭合）/产品偏差=两段架构必要」⑥**直发轨旁证**＝CBackdropFrame +0x194 逐片 fmt 写方=FUN_6f0a6200/6f0a6320/6f0a6380（setup 布尔派生 {0,2}）→a6a0 P8（**E-0252「UI P8=0xd」勘正：0xd=P9 材质类，P8=逐片 fmt**）＋FUN_6f0a6850 单 quad 直发 fmt=[this+0x2a0]。
- **验证**（纯取证；全量未跑〔多窗口令 2026-12-05；零 crates 故 cargo 门不适用〕）＝探针 3/3 PASS＋双跑同哈希（A1 TD 串唯一/A3 零 COL/A4 零 vtable＝负发现反转钉死）＋B 通道 disp32 全普查（+0x178=517/+0x194=475；FUN_6f0a4900 下标读站与 +0x194 写站 0x6f0a6259/636b/63d9 对合）＋C 通道 E8 普查（FUN_6f0c0830 唯一站 0x6f0c0250/FUN_6f0c0a90 5 站/FUN_6f197840 21 站在库锚全对合）＝班中自检红两笔全自身笔误（探针 A3/A4 断言预设反转＋E8 普查首版 off 边界）＝修正后全绿。
- **登记面**：docs/evidence/e0223.md（增补节 2026-12-13 RENDER-EV-84a＝事实①–⑥＋raw 九件哈希表＋沿留 (a)–(g)；盘面 CRLF 追加/blob LF）＋台账本节（同形追加）＋docs/tracks/tr-render.md（前沿行第 84 轮置顶·第 83 轮降前序·⑤a 消费注记内插）＋evidence/{jobs/ev34-a..i 九件,raw/out-20261213*ev34-* 九件,parsers/probe_e0223ev34_flushchain.py,summaries/e0223ev34-flushchain.txt}＋任务记录新件＝零 EVIDENCE.md/TRACKS.md（索引 token 归收班窗）＝他窗在途件（battle 台账/tr-battle M 形/e0341 系/ev30-c/ev33 系/cam-finish-brief 未跟踪件）零触碰零卷入。
- **沿留移交（第 85 轮起）**＝(a) FUN_6f0a6850 caller 站 0x6f0a69b0 容器未解＋(b) CSimpleTop 注册链写方/UI 帧入链站＋(c) +0x178/+0x194 三 setter 上层 FDF 装配链（0x6f28-0x6f2a/0x6f3b 带）＝fmt 布尔旗 FDF 语义源＋(d) 批槽 +0x8 域与 FUN_6f0ceda0/6f0cf2d0 释放对象＋(e) FUN_6f197840 宿主两跳对象图（tex+0x8c 宿主）＝未决⑤ 后半＋(f) 槽38 record[0] flags 位域谱＋(g) 运行期面归他机（fmt={0,2} 实值/α 自混对拍/50 槽布局）＋第 83 轮沿留原样接转（队色承载面 R290 仲裁后落码＋对账发现复核候选〔分键/后缀序单源/'_' 门〕＋R289/R279/R281 清单）＋第 82/81 轮沿留现态维持。
### w44 第85轮（2026-12-13）＝RENDER-EV-85 E-0223 新沿留 (a)–(e) 五件续取证窗：(a)(c)(d) 全闭＋(b)(e) 大面收口精确沿留＝fmt 布尔旗 FDF 语义源定谳 BlendAll＝零 crates 零 War3.exe 启动/attach 零运行期探针 零视觉判读

- **任务与号位**：任务书 RENDER-EV-85（消费第 84 轮 RENDER-EV-84a 沿留 (a)–(e) 五件）；开工实读台账末节＝第 84 轮一致零撞号→认领第 85 轮；fetch 后 HEAD e975cd26（MENU-W21 消费窗落库，任务书引用 ad7d4e21/59214660 均在 main 可见）；动前 certutil 核 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a` 一致；哨兵 clean；行尾口径实测台账/e0223＝i/lf w/crlf、tr-render＝w/lf。
- **查库先行（命中即引零重证）**：E-0255（施加体 0x6f0932b0 九域＋`0x12d BlendAll→def+0x18c=1` 直写表＋6f0a6490 体级/callers＋def+0x17c 门）＋E-0303 ⑦⑧＋E-0085 增补⑤（HighlightAlphaMode 0..5 六名全表）＋E-0223 事实①（CSimpleTexture 主表/ctor FUN_6f0bfbd0）＋E-0333k §1（CSimpleTop ctor/dtor＋+0x874 层队列登记侧全谱＋SIMPLEFRAMENODE 池名邻域）＋e0018 装载体表＋E-0294/E-0209/E-0264。
- **REA ev35-a..o 十五 job 89 调用全零 isError**（共享热桥 driver 36660 队列零插队；a=容器/体级包／b=沿留体+施加体传参段 asm／c=池遍历 asm+复位 asm／d=54 容器 ranges／e=重建臂 call­ers／f=(a) 链上一跳／g=texctx asm+6f0a65e0／h=69 容器全 ranges／i=装载体/池分配/tex 写方候选／j=CSimpleTexture ctor asm／k=粒子域误报剔除／l=槽10/11 体／m=SIMPLEFRAMENODE 容器 resolve／n=容器六体／o=链原语体）＋**零桥探针 probe_e0223ev85_linkpool.py fails=0 双跑同哈希 `aa9a6ed7…6df7eb`**（D 通道 13 目标 E8/E9 全谱×69 区间归属＋REA_CALLERS 13 组 subset 全 PASS＋D1/D8/F2 钉＋E/F/H 甄别＋I0 ctor imm＋I1 CSimpleTop 57 槽/I2 CSimpleTexture 14 槽 dump）。
- **定谳**＝①(a) 全闭＝0x6f0a69b0 本身＝独立函数（body [0x6f0a69b0,…)）＝FUN_6f0a6850 唯一直呼 caller（asm 实站 0x6f0a69f0；84a「容器未解」勘正＝caller 函数入口被误读为 call 站）；体=背景重建臂 {+0x184 门→+0x16c 旧 HMODEL 句柄 FUN_6f04f1a0 释放→FUN_6f0a6a60 模式选择器 {1 宽高比 FUN_6f0a6a10/2 色 FUN_6f1974f0(+0x28c)/3 文件 +0x188 后缀匹配 FUN_6f197450}→FUN_6f0a6850 重发射→尾跳释放}；上层唯一 FUN_6f0a6d00（背景安装/刷新方法；callers REA+E8 双空＝vtable 派发沿留）；②(b) 精化＝+0x194 起 **10×0xC 描述符 {+0x0 首节点}**＋节点 {+4 next,+8 obj}（槽11 FUN_6f0b7e50 传播编排体/槽10 谓词体；I1 主表 57 槽 dump 槽12 钉 PASS＋I0 ctor imm 恰 2 站对合 E-0333k）；SIMPLEFRAMENODE 池引用 8 站→容器 resolve 六体＋分配原语 FUN_6f0b7600/6f0b7890＋**FUN_6f0b7770＝侵入式双向链 insert/remove 原语**（唯一直呼站 0x6f0b78ca∈6f0b7890）；入链上层双通道负结论（callers+E8 空＝函数指针派发）；**+0x874 层队列（FRAMEPRIORITY）＝另一链概念辨明**（E-0333k 登记侧在库）；③(c) 全闭＝三 setter callers 全谱（6f0a6200←{6f0a62a0,6f3b96e0}/6f0a6320←9 容器 11 站＝0x6f28-0x6f2a 带实证/6f0a6380←{6f0a6490} 唯一）＋伪码级 `[+0x194]=P5?2:0`＋`[+0x180]=2` 恒＋施加体传参 asm（6f0a62a0 P5=[def+0x18C]/6f0a6490 P9=[def+0x18C]）→**fmt 布尔旗 FDF 语义源＝`0x12d BlendAll`（E-0255 直写表直引）＝{false→0 DISABLE,true→2 BLEND} 两档化；84a 沿留「AlphaMode→布尔映射」假设精化＝独立 BlendAll 布尔属性，六档 HighlightAlphaMode 走显式 AlphaMode 属性批记录面并行**；三代表体级（6f287f20 色 0x2200ff00 fmt=1/6f290c90 色 0xffff0000 fmt=0/6f3b2950 动态色 fmt=0）＋6f3b96e0 P5=0 直发臂；④(d) 全闭＝**FUN_6f0c0150 asm 勘正 ECX=[slot+0x8] 的值（池块 obj）**；FUN_6f0ceda0＝池块回收原语（obj+0x8 子容器虚调回收块表 FUN_6f0cf9f0→使用链双向摘除→push 全局空闲链 [0x6fb66564]）；FUN_6f0cf2d0→FUN_6f0df3f0＝批槽 teardown（设备复位序+buffer 逐记录 FUN_6f0df070）释放链全谱封闭 {6f0cf2d0→6f0df3f0→6f0df070}；池 alloc/free 对＝{FUN_6f9441e0 三站, FUN_6f0ceda0 两站}；跨域共享＝CTextTagManager 析构（FUN_6f8766f0）同走该池；⑤(e)＝FUN_6f197840＝`[X+0xC]` 纯 getter＋18 容器全谱双通道对合＋I2 14 槽活档钉＋**tex+0x8C 唯一静态写站＝ctor FUN_6f0bfbd0 清零（0x6f0bfcf8 asm）**＋误报剔除两件（CSimpleFrame ctor 6f0b8c00 偏移共形/ParticleEmitter2 装配 6f13e0f0 粒子域）＋宿主 X 非零挂载点＝运行期装配链沿留精确化（未决⑤ 后半）。
- **验证**（纯取证；全量未跑〔多窗口令 2026-12-05；零 crates 故 cargo 门不适用〕）＝探针 fails=0（班中首跑 fails=7 全为探针自身缺陷〔ranges 表漏嵌/池头错放 E8 字典/TEX 指纹过泛/F2 钉值抄行〕按「自检红先核自己钉值」逐项修正后全绿）＋双跑同哈希＋REA 89 调用零 isError＋raw 十五件 sha256 落档。
- **登记面**：docs/evidence/e0223.md（增补节 2026-12-13 RENDER-EV-85＝事实①–⑤＋raw 十五件哈希表＋沿留 (a′)–(e′)；盘面 CRLF 追加 +18505B CR==LF==365 均匀）＋台账本节＋docs/tracks/tr-render.md（前沿行第 85 轮置顶·第 84 轮降前序·消费注记内插）＋evidence/{jobs/ev35-a..o 十五件,raw/out-2026121305*-ev35-* 十五件,parsers/probe_e0223ev85_linkpool.py,summaries/e0223ev85-linkpool.txt}＋.zcode/plans/e0223ev85-20261213.md（任务记录）＝解析工作件留 .local/e0223ev85/ 不入仓＝EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰＝他窗在途件（crates glue/menuflow 五件+e0341.md＝MENU 域；battle 台账/tr-battle＝battle 面；ev30-c/ev33 系/cam-finish-brief 未跟踪件）零触碰零卷入。
- **沿留移交（第 86 轮起）**＝(a′) FUN_6f0a6d00 的 vtable 槽位（CBackdropFrame 主表 0x6F95AC3C 62 槽 dump）＋(b′) +0x194 链精确入链站（SIMPLEFRAMENODE 上层函数指针派发面＋resolve None 两站 0x6f098805/0x6f098925 容器）＋槽11 [this+0x188] 清理链身份＋(c′) 0x6f2d/0x6f2e/0x6f37-0x6f3c 带 callers 逐体＋E-0294 沿留②维持＋(d′) 池块 obj 内部块表结构＋obj+0x8 子容器类身份＋FUN_6f9441e0 分配体＋0x6f0cd–0x6f0cf 池管理域全谱＋(e′) 未决⑤ 后半（X 装载站/X 类身份/[X+0xC] 生产端）＋未决② +0x74 域辨明＋(f)(g) 原样（第 84 轮沿留维持）＋第 83/82/81 轮沿留现态维持。
### w44 第86轮（2026-12-13）＝RENDER-EV-86 E-0223 新沿留 (a′)–(d′) 四件续取证窗：(a′)(c′) 全闭＋(b′)(d′) 大面收口精确沿留＝直发轨类归属勘正 CHighlightFrame＝池回调/stub 农场定谳＝零 crates 零 War3.exe 启动/attach 零运行期探针 零视觉判读

- **任务与号位**：任务书 RENDER-EV-86（消费第 85 轮 RENDER-EV-85 沿留移交 (a′)–(d′) 四件；任务书建议 ev37 前缀＝盘面无占用直取零让号）；开工实读台账末节＝第 85 轮（tr-render 前沿行同）一致零撞号→认领第 86 轮；fetch 后 HEAD 0b7fd55a（RENDER-EV-85 落库）＝任务书引用一致；动前 certutil 核 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a` 一致；哨兵 clean；行尾口径实测台账/e0223＝i/lf w/crlf、tr-render＝w/lf；避雷清单核＝battle 面（e0250/e0340 M＋ev26/ev30-c/ev32 系未跟踪件＝WSIM-EV26 域）零触碰、MENU-W22 域（e0341/tr-glue/menuflow）零触碰、EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰、crates/ 全域零触碰。
- **查库先行（命中即引零重证）**：E-0223 本档 84a/85 两增补节全谱＋e0052 工厂-类映射＋e0055 构造基族层级链＋e0225 工厂面 HIGHLIGHT[18]→ctor 0x6f0a66a0＋e0231 WSIM-sub vft 注记＋e0064 屏 vtable 覆写表（Loading/Skirmish/OptionsMenu 槽11）＋e0070 覆写表＋e0179 事实④＋e0333（CMinimap vt+0x2c 钉/CSimpleFrame 域 slot25/26/关停体）＋e0317/e0331（FUN_6f2d8330 LAN Tick）＋e0108（CSimpleFrame ctor vt 写形）＋e0264（attach 语境）＋e0250e（FUN_6f04d150 具名池域）＝零重证。
- **REA/取证面**：ev37-a..f 六 job 共 30 调用全零 isError（共享热桥 driver 36660，队列零插队；a=CBackdropFrame 62+9 槽 dump+xrefs/ b=resolve 两站重试+两站窗字节 96B×2+6f0bf9a0/6f0d0620 体+五组 callers/ c=装配核七容器体+三 xrefs/ d=FUN_6f9441e0 asm+伪码/ e=0x6f94428a resolve+槽45/94c0/ba040/9ca0 四体+槽45 callers/ f=槽1/6f0bfa70/6f0b9410 体+七 xrefs）＋零桥探针 evidence/parsers/probe_e0223ev86_tracks.py（J 函数指针数据面 .rdata/.data 全普查+COL→TD 表基回扫/K imm 普查指令形甄别/L disp 0x188+0x194 R+W 按函数分组/M stub-thunk 农场分段解码/N xref 表基全谱/O 归属勘正/P 冲洗 stub 字节断言/Q E8 双目标/S 池注册表 disp/T 农场全局对象表名，fails=0，--write/--check 双跑同哈希 `cee0b858c5f622f539c6da47a8d8c073dac9b8fa2a4f10298771bb47d32425b6`）＝班中自检红三笔全自身钉值缺陷（COL→TD 误用 +8→+12 勘正/55 8B EC 扫描跳过无序言 stub 农场改分段解码/L 首版漏 R 侧）修正后全绿。
- **登记面**：docs/evidence/e0223.md（增补节 2026-12-13 RENDER-EV-86＝事实①–④＋raw 六件哈希表＋沿留 (b″)(d″)；盘面 CRLF 追加 +16423B CR==LF==415 均匀）＋台账本节（同形追加）＋docs/tracks/tr-render.md（前沿行第 86 轮置顶·第 85 轮降前序·消费注记内插）＋evidence/{jobs/ev37-a-backdrop-vt.json…ev37-f-topslot1-xrefs.json 六件,raw/out-2026121306*-ev37-* 六件,parsers/probe_e0223ev86_tracks.py,summaries/e0223ev86-tracks.txt}＋.zcode/plans/e0223ev86-20261213.md（任务记录新件 LF）＝解析工作件留 .local/e0223ev86/ 不入仓＝EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰＝他窗在途件（e0250/e0340 M＋ev26/ev30-c/ev32/ev26-20261213 系未跟踪件）零触碰零卷入。
- **沿留移交（第 87 轮起）**＝(b″) +0x194/+0x188 插入站＝运行期面（E8/E9 caller+imm 函数指针+数据表三通道静态零直证；分配/链接原语 FUN_6f0b7600/6f0b7890/6f0b7770 的运行期到达通道）＋(d″) 池块 obj 构造站/类 RTTI＋obj+0x8 子容器类身份（vt[0] 回收体归属）＋(e′) 第 85 轮沿留原样（CSimpleTexture+0x8C 宿主 X 装载站/类身份/[X+0xC] 生产端＋未决② +0x74 宿主域辨明）＋(f) 槽38 record[0] 位域谱＋(g) 运行期面（他机）＝第 84 轮沿留维持＋第 83/82/81 轮沿留现态维持。
### w44 第87轮（2026-12-13）＝RENDER-EV-87 E-0223 新沿留续取证窗：(d″)(f) 全闭＋(b″)(e′) 大面收口精确沿留＝插链路径拓扑全闭＋池块 obj=CGxStringBatch/TAllocatorHashTable 定谳＝record[0] 支路勘正＝零 crates 零 War3.exe 启动/attach 零运行期探针 零视觉判读

- **任务与号位**：任务书 RENDER-EV-87（消费第 86 轮 RENDER-EV-86 沿留移交 (b″)(d″)(e′)(f)(g)；任务书建议 ev38 前缀已过时＝ev38 MENU-EV34/ev39 WSIM-EV27 已落库占号，本窗直取 ev40 零撞号）；开工实读台账末节＝第 86 轮（tr-render 前沿行同）一致零撞号→认领第 87 轮；fetch 后 HEAD 8669d3a6（WSIM-EV27 落库，任务书引用 4ea3c1f9 RENDER-EV-86 在 main 可见）；动前 certutil 核 Game.dll `e04d1716…0c3a` 一致；哨兵 clean；行尾口径实测 e0223/台账＝i/lf w/crlf、tr-render＝w/lf；避雷清单核＝CAM 窗未跟踪件（cam-finish-brief/ev30-c-template job+raw）零触碰、EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰、crates/ 全域零触碰。
- **查库先行（命中即引零重证）**：e0303:68/70/212（record[0] 消费端位域谱全体在库）＋e0234:192/196/300/312（深度位路/槽38 体/state word 0x7f）＋e0290:117/118（fmt 消费面+地形域 record 辨析）＋e0252:53/55（X 类身份=CTexTexture/HTEXTURE 在库定谳）＋e0225:78 未决③（+0x2c id 疑 6f0ba040）＋e0108:15＋e0052 行 121:0x124→0x6f0b8c00＋e0231（FUN_6f771ab4 观察者注册表同体）＋e0333k S1（FRAMEPRIORITY 登记体 6f0b8580）＋e0250e（FUN_6f04d150 具名池域）＋e0313:570（0x6f0ba161 启发式失配站）＋ev86 事实②（attach 三域门）＋ev34-g/ev34-i raw（FUN_6f0c0260/6f0b7c90/6f0c0830 全 asm 在库）＝零重证。
- **REA/取证面**：ev40-a..f 六 job 共 26 调用全零 isError（共享热桥 driver 36660，队列零插队；a=插链上层 callers 四组+6f0ba040/6f0b8c00 两体/ b=6f0ba730/6f0b94c0/6f0ba300 三体/ c=插链三体 83e0/85f0/9b90 伪码+6f0ba730/6f04d1f0 callers/ d=11 站 resolve+6f0bfb10 体/ e=七小体+attach 体 asm/ f=6f0ceb50 体+两组 callers）＋零桥探针 evidence/parsers/probe_e0223ev87_tracks.py（F 在库 raw record[0] 构建段六钉+支路断言/J′ 池域 vtable 成员普查 COL→TD/J″ 13 目标数据面/S′ 池头·注册表·单例 disp R+W 全档/W′ 批域 +0x8 写站区域普查/T′ 帧带 +0x74·+0x88·+0x8C W 站/K2 13 目标 imm 普查/C′ 间接流 41 站普查，fails=0，--write/--check 双跑同哈希 `bd47c0db7189574132e4cdc7f961906e00ffbb0fa049693ab58de671bffa576c`）＝班中自检红三笔全自身钉值缺陷（F 钉 0/0x0+大小写+T 断言过强+W 函数界打包区越界改区域普查）修正后全绿。
- **定谳面**：①(b″) 帧侧侵入链三臂全谱＝CSimpleFrame ctor 直呼 FUN_6f0b85f0（+0x178 链插入，去重 walk）+FUN_6f0ba040 SetTop；SetTop callers={ctor, FUN_6f0ba730 网格格位体}；守卫 FUN_6f0b94c0（+0x74!=1 门→清理→+0x184 插链→置 1）四通道全零＝运行期派发；三插链体节点分配直呼 FUN_6f04d150(1,"SIMPLEFRAMENODE") 具名池＝85 轮「分配原语两形 7600/7890」读法勘正；7600/7890/7770 四通道（E8E9/数据/imm/callers）全零定谳升级；SetTop vt+0x2C 槽11 虚调站 0x6f0ba161∈SetTop＝e0313:570 失配归属勘正+e0225 未决③「疑 6f0ba040」勘正候选成立（伪码全形零 +0x2c 字段写）。②(d″) 全闭＝批槽 obj 惰建站 FUN_6f0c07c0（[slot+8]==0→FUN_6f0ceb50；写站 0x6f0c07eb 唯一非零 +0x8 形）；FUN_6f0ceb50 全形＝DAT_6fb66568 伴针 pop（85 轮「pop 侧静态零」勘正）+Ordinal_401(0x30,"AUCGxStringBatch") 新建+[obj+8]=TAllocatorHashTable<BATCHEDRENDERFONTDESC,HASHKEY_NONE,96>::vftable＝obj=CGxStringBatch 池块（TD 0x6fb7de30）；obj+0x8 子容器=TSHashTable 族（J′ 九槽谱 0x6f95d4e0；vt[0] 回收体=slot0 0x6f0cfaa0 族）；池对象全局 [0x6fbba1ec]=0x6f95d4f4（+0x14 adjusted 位）写站 0x6f0030cf∈FUN_6f002fb0＝TSHashTable 族全局实例；callers={FUN_6f0c07c0 批域, 0x6f876550 CTextTag 域}＝跨域共享 join。③(e′) X=CTexTexture/[X+0xC] 生产端在库 join；tex+0x8C 非零装载站全谱静态零（五站全清零/位掩码形：CSimpleFrame ctor/6f0b9570/6f0b95d0 位掩码对+CSimpleFontString ctor/CSimpleTexture ctor）＝装载归运行期；+0x74 分域辨明＝CSimpleRegion 域 parent（FUN_6f0bf740=CSimpleRegion ctor 新钉+attach asm 0x6f0bf9c6 写 new parent/0x6f0bf9c9 旧值暂存 +0x78）/CSimpleFrame 域旗语义并存＝e0223 未决② 收口；alpha 写方=FUN_6f0b9db0 SetAlpha+子帧传播体（+0x88 字节站 0x6f0b9dbb+0xd8/0x120 两链 vt 槽9 传播）＝收口。④(f) 全闭＝ev34-g 在库 raw 支路直证（0x6f0c02af 初值 0xf/0x6f0c02de CMP+JZ＝tilebit==0 跳过/0x6f0c02e8 AND 0xfffffffb＝tilebit≠0 支平铺批 0xb/0x6f0c03dc OR 0x4＝emit 后回置非平铺批 0xf）＝84a「bit2=平铺位；tilebit==0 支 AND」支路归属勘正成立＋消费端谱在库 join（bit2=DepthFunc 选择：平铺批 0xb→ALWAYS/非平铺 0xf→LEQUAL）＋e0290 地形 record 辨析。
- **登记面**：docs/evidence/e0223.md（增补节 2026-12-13 RENDER-EV-87＝事实①–④＋raw 六件哈希表＋沿留移交；盘面 CRLF 追加 +19421B CR==LF==473 均匀）＋台账本节（同形追加）＋docs/tracks/tr-render.md（前沿行第 87 轮置顶·第 86 轮降前序·消费注记内插）＋evidence/{jobs/ev40-a-linkup.json…ev40-f-poolalloc.json 六件,raw/out-2026121307*-ev40-* 六件,parsers/probe_e0223ev87_tracks.py,summaries/e0223ev87-tracks.txt}＋.zcode/plans/e0223ev87-20261213.md（任务记录新件 LF）＝解析工作件留 .local/e0223ev87/ 不入仓＝EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰＝他窗在途件（cam-finish-brief/ev30-c-template 未跟踪件）零触碰零卷入。
- **沿留移交（第 88 轮起）**＝(b″) 残余运行期＝mgr+0x194 十描述符写站（静态零维持）＋守卫 FUN_6f0b94c0 到达通道（四通道零）＋三孤儿原语 FUN_6f0b7600/6f0b7890/6f0b7770 用途（四通道零＝死代码/运行期专用面）＝(g) 他机＋FUN_6f0c0210 容器语义按需＋(d″) 残余＝CGxStringBatch 块内 TSHashTable 逐块元素类/vt[0] 析构体 FUN_6f0cfaa0 体级按需＋(e′) 残余＝CSimpleTexture 是否经 FUN_6f0bf740 CSimpleRegion 基构派生链直证按需＋tex+0x8C 非零装载站=运行期（他机）＋e0225 未决③勘正候选兑现（+0x2c id 真实写站另寻）＋(g) 运行期面（他机）＝fmt 实值观测＋α 自混对拍＋CSimpleTop 50 槽分配布局实测＋record[0] 实值（0xb/0xf）观测＝第 84 轮沿留维持＋第 86/85/83/82/81 轮沿留现态维持。
### w44 第88轮（2026-12-13）＝RENDER-EV-88 E-0223 第 87 轮沿留四件续取证窗：①FUN_6f0c0210 容器语义＋(d″) 残余＋(e′) 派生链直证全闭＋④ e0225 未决③大面推进＝槽12 门形＋BATCHEDRENDERFONTDESC 元素类＋RTTI 基链 CLayoutFrame 根＋注册族 id 空间 [0..32] 直证＝零 crates 零 War3.exe 启动/attach 零运行期探针 零视觉判读

- **任务与号位**：任务书 RENDER-EV-88（消费第 87 轮 RENDER-EV-87 沿留移交：FUN_6f0c0210 容器语义／(d″) 逐块元素类+vt[0] 析构体／(e′) CSimpleTexture 派生链直证／e0225 未决③ +0x2c 真实写站另寻／(b″)(g) 运行期面只登记）；开工实读台账末节＝第 87 轮（tr-render 前沿行同）一致零撞号→认领第 88 轮；fetch 后 HEAD 84c29d89（WSIM-EV28 R307 落库）＞任务书快照＝render 面零涉零让号；班中 HEAD 三度前移＝e20d2514 EVIDENCE-INDEX-W20＋92ab9412 WSIM-W25 R309＋0ae43380 MENU-EV35 R231＝均零涉本窗触及件（MENU-EV35 提交注明 ev43-a..h 系并行取证域零卷入）；动前 certutil 核 Game.dll `e04d1716…0c3a`／War3.exe `487622df…e0f2` 一致；哨兵 clean；行尾口径实测 e0223/台账＝i/lf w/crlf、tr-render＝w/lf；job 前缀甄别＝ev42 已被 MENU-EV35 占用（evidence/jobs/ev42-a..c 在档）→直取空闲 ev43 零撞号；避雷清单核＝INDEX-W20/W21 在途（EVIDENCE.md/TRACKS.md M 件）零触碰、CAM 窗未跟踪件（cam-finish-brief/ev30-c-template）零触碰、crates/ 全域零触碰。
- **查库先行（命中即引零重证）**：E-0223 本档 84a/85/86/87 四增补节全谱＋ev35-j raw（FUN_6f0bfbd0 全 asm 在库＝ctor 通道直引）＋ev85 I2（CSimpleTexture 14 槽）＋e0223:32＋e0255:235＋e0225:78 未决③＋e0225 事实①②③④＋e0168:22/83/85/87（走查器 byte 锚/装配表唯一引用/工厂字面/33 项全量对合）＋e0188:9＋e0059＋e0108＋e0225:42＋ev86（冲洗回调）＋ev87 事实②＝零重证。
- **REA/取证面**：ev43-a..h 八 job 共 20 调用全零 isError（共享热桥 driver 36660，队列零插队；a=批域/BASE ctor 六体+四组 callers/ b=六 SIMPLE 工厂体/ c=走查器+定义期构建器+FRAME 链六体+walkers callers/ d=+0x2c 写站候选六体+双 resolve/ e=写站候选十体/ f=直设器体+四组 callers/ g=克隆链两体/ h=槽12 双体 procedure_assembly）＋零桥探针 evidence/parsers/probe_e0223ev88_tracks.py（A ctor 五钉/B RTTI 四链/C 三表几何/D 六工厂字面/E case 谱/F +0x2C 函数界普查+ctor 六钉/G tag 串/H 槽12 十钉/I vtable 面/J callers 八钉/K 走查器+walkers 全闭，fails=0 92 PASS，--write/--check 双跑同哈希 `e87252c458b089363697060a02c7711f252a6c816b4b23ed7399b9b9f12ef1be`）＝班中自检红四笔全自身缺陷（code[] 文件偏移/VA 相对混用 +0x400 错位＋K 钉少右括号）修正后全绿。
- **定谳面**：①FUN_6f0c0210＝CSimpleFontString vt(0x6f95ce00) 槽12（0x6f95ce30 数据面恰 1＋COL 0x6fa6ff14→TD .?AVCSimpleFontString@@）＝名串三重门 {+0x8C≠0,+0x9C≠0,首字节≠0}→CALL FUN_6f0c07c0(批槽←栈参,帧←PUSH ECX)＝ev87 ②双参形调用侧对合＋姊妹 CSimpleTexture vt 槽12 FUN_6f0c0240＝+0x8C 单门→CALL FUN_6f0c0830＝批惰建触发链调用侧身份闭合（REA callers=[]＝虚派发运行期到达）。②(d″) 全闭＝FUN_6f0cfaa0 体级＝FUN_6f0d56c0 成员析构+Ordinal_403(param_1,tag)＝逐块元素类 BATCHEDRENDERFONTDESC（tag 串 0x6fb7dda0=`.?AUBATCHEDRENDERFONTDESC@@` .rdata 直读＝TD 名复用为释放 tag）＋FUN_6f0cf9f0 walk/reset 双模式全形（块表 +0x18 计数×+0x1C 基址 0xC 步长；==0 逐条目 vt[0] 虚调／≠0 双向链 unlink+清零）＋FUN_6f0cdcd0 换装 TSHashTable<BATCHEDRENDERFONTDESC,HASHKEY_NONE>::vftable＋主表 RTTI TD 直证＋callers 恰 7（含 ev86 冲洗回调 join）。③(e′) 全闭＝ctor 通道（ev35-j：0x6f0bfc04 CALL 0x6f0bf740 三参透传→0x6f0bfc09 换装 0x6f95cdc4）＋RTTI 基链（COL→CHD→BaseClassArray→TD：CSimpleTexture={self,CSimpleRegion,CLayoutFrame}／CSimpleRegion={self,CLayoutFrame}／CSimpleFrame={self,CLayoutFrame}／CSimpleFontString={self,CSimpleRegion,CLayoutFrame}；PMD 全 (0,−1,0)）＝SIMPLE 族共同根 CLayoutFrame 定谳＋e0255「CSimpleRender vt」勘正素材（RTTI=CSimpleFontString，串=源文件名）归其域窗。④e0225 未决③大面推进＝六工厂字面 27..32（…fbf0(0x1b)…e0d0(0x20)）≠装配派发 33..38＋FUN_6f072430 per-type 拆卸派发 switch case 谱 {0..0x13,0x15..0x20}（0x21..0x26 无 case）＝注册族 id 空间 [0..32] 直证＝工厂字面直供候选排除＝两族分立（33..38=解析/装配递归 def 族）＋BASE ctor 写站 0x6f06f5fc `89 47 2c` 复钉＋恰 5 callers（0x6f068b30/0x6f06a550 两链 id=-1）＋SIMPLEFRAME ctor id 透传+[+0x48]|=0x8000000 站 0x6f06fce5＝e0225 事实③体级坐实＋走查器 FUN_6f095a50 全形+callers 恰 12 全落装配表行∪桥＋三表几何 [27..32] 空洞/[33..38] SIMPLE 段＋+0x2C 函数界普查 47 站零 imm 0x21..0x26＝真实写站=装配域传播链上游（FUN_6f071f70 克隆链→FUN_6f070980 复制→FUN_6f0951a0 直设器 [this+0x2c]=param_3 零直呼）＝精确沿留归 E-0225/E-0066 域窗。
- **登记面**：docs/evidence/e0223.md（增补节 2026-12-13 RENDER-EV-88＝事实①–④＋raw 八件哈希表＋沿留移交；盘面 CRLF 追加 CR==LF 均匀）＋台账本节（同形追加）＋docs/tracks/tr-render.md（前沿行第 88 轮置顶·第 87 轮降前序·88 段消费注记内插）＋evidence/{jobs/ev43-a-poolbase-bodies.json…ev43-h-slot12asm.json 八件,raw/out-2026121308*-ev43-* 八件,parsers/probe_e0223ev88_tracks.py,summaries/e0223ev88-tracks.txt}＋.zcode/plans/e0223ev88-20261213.md（任务记录新件 LF）＝解析工作件留 .local/e0223ev88/ 不入仓＝EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰＝他窗在途件（INDEX-W21 在途 M 件＋cam-finish-brief/ev30-c 系未跟踪件）零触碰零卷入。
- **沿留移交（第 89 轮起）**＝(b″) 残余运行期维持（mgr+0x194 十描述符写站静态零＋守卫 FUN_6f0b94c0 到达通道＋三孤儿原语用途）＋槽12 虚派发到达通道运行期观测＝(g) 他机＋①(d″) 新沿留＝FUN_6f0d56c0 成员析构体级＋FUN_6f0ce040/6f0ce350/6f0ce5a0 三槽体级＝按需＋②(e′) 新沿留＝CLayoutFrame 域（新根类：ctor/槽面/与 CFrame 关系）按需＋tex+0x8C 非零装载站=运行期（他机）维持＋③e0225 未决③ 残余＝33..38 真实写站=装配域传播链上游 id 源头＝归 E-0225/E-0066 域窗（FDF 解析期 keyword→id 映射）＋④e0255:235 类名张力勘正素材归 e0255 域窗＋(g) 运行期面（他机）＝fmt 实值观测＋α 自混对拍＋CSimpleTop 50 槽分配布局实测＋record[0] 实值（0xb/0xf）观测＝第 84 轮沿留维持＋第 87/86/85/83/82/81 轮沿留现态维持。

### w44 第89轮（2026-12-13）＝RENDER-EV-89-C E-0223 flush 链五轮定谳面（第 84–88 轮增补节）消费窗：render/frameui 系注记级对齐零行为＝backend.rs 未决⑤a「零体」旧注记批链收口改写＋α 因子定性精化＋承载差登记三件＝零 REA job 零新 E-ID 零行为改动 零 War3.exe 启动/attach 零运行期探针 零视觉判读

- **任务与号位**：任务书 RENDER-EV-89-C（消费 E-0223 五增补节定谳面＝RENDER-EV-84a `ad7d4e21`／EV-85 `0b7fd55a`／EV-86 `4ea3c1f9`／EV-87 `7765add1`／EV-88 `e0202be1`，docs/evidence/e0223.md 五个增补节；消费先例＝第 83 轮 UI-BLEND-A-FIX-W 注记级对齐模式）；开工实读台账末节＝第 88 轮（tr-render 前沿行同）一致零撞号→认领第 89 轮；fetch 后 HEAD `e0202be1`（RENDER-EV-88 落库）＝任务书引用一致；动前 certutil 核 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a` 一致；哨兵 clean（开工 HEAD `e0202be1`）；行尾口径实测 e0223/台账＝i/lf w/crlf、tr-render＝w/lf；班中 HEAD 一度前移＝`8d71f054` CAM-PATHTEX-W（battle 台账 R306/tr-battle）＝零涉本窗触及件零卷入；避雷清单核＝battle 面（e0340/e0250/battle 台账/tr-battle）零触碰、MENU-W24 消费窗在途域（e0341/菜单台账/tr-glue/menuflow 系）零触碰、EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰、CAM 窗域（game_client terrain.rs/windowed.rs/terrain_geoset_gpu.rs/world_entry.rs）与 compiler 窗域（script_runtime/compiler 系）零触碰、crates/ 触及面仅 frameui 系三件（render 其余子域与 soundinfo/** 域零触碰）、cam-finish-brief/ev30-c 系未跟踪件零触碰零卷入。
- **消费面（零 REA job；查库先行零重复取证）**：e0223.md 五增补节现文为唯一权威面；查库命中即引零重证＝E-0234 m/n（`blend_pair_e0234`/`alpha_test_ref_e0234` 单源）＋E-0085②（AlphaMode 枚举 0..5）＋E-0011（glBlendFunc 在/glBlendFuncSeparate 不在）＋E-0255（BlendAll 直写表）。消费摘要＝〔84a〕未决⑤a「零体」推翻＝施加体 `FUN_6f0c0260`（唯一 caller=`FUN_6f0b7c90`＝CSimpleTop 槽12 编排）→设备槽38→ctx+0x3a0→predraw `FUN_6f0eb230` 施加＋批记录 0x1C 布局＋fmt 推导 (色指针==0∨AlphaMode>1)?AlphaMode:2＋α 因子＝glBlendFunc 非 separate 自混形（事实⑤ 静态闭合）／〔85〕BlendAll 两档化／〔86〕CHighlightFrame 类归属勘正（地址面结论不变）／〔87〕record[0]=0xb/0xf 状态强制关掩码·bit2=DepthFunc 选择／〔88〕槽12=批域提交入口虚方法＋SIMPLE 族共同根 CLayoutFrame。
- **落注（注记级零行为）**：`frameui/backend.rs` FramePipeline 头注「残余登记…零体沿留」句退役＝批链收口改写（施加体/编排/批记录布局/产品 mode 2=引擎档 2 精确同值）＋承载差登记三件（槽内 qsort 重排聚批 vs painter 序连续段／批顶点 z=批记录尺度×(−500.0)＋record[0] 位域谱 vs 无深度缓冲／六档 HighlightAlphaMode 透传六表 vs 仅承载 0/2/255）＋`pipeline_blend2`/`pipeline_solid_fill` 建管注 α 定性精化（引擎真值=自混形静态闭合〔84a ⑤〕/产品覆盖累加=两段架构必要承载）＋`frameui.rs` DrawList::texture_modes 批链收口句（flush fmt 推导/mode 生产端三源面）＋`SOLID_FILL_BLEND_MODE` α 定性精化＋`tests/render_direct_e0216.rs` blend2 锚 doc 引擎真值句（断言零改）；机械锚按需扩判定＝**不需**（blend2 空底臂 128≠64 判别锚第 83 轮已在位）；域外只登记＝refresh() 载荷 α 判据对合面（menuflow 域）＋六档混合表行（1/3/4/5）承载缺席候选＋CHighlightFrame 勘正对 `listbox_highlight_e0334b.rs` 零波及。
- **验证**（定向；全量未跑〔多窗口令 2026-12-05〕）＝`cargo check -p war3 --lib --features render` EXIT=0（9.37s）＋`render_direct_e0216` 21/21＋`frameui_e0216` 6/6＋`frameui_texture_e0223` 9/9＋`frameui_slotquad_e0222` 2/2＋lib frameui 5/5＋rustfmt 触及三件 --check 幂等 CLEAN×3＋行尾守恒（backend.rs w/crlf 均匀 CR==LF 821→842；frameui.rs/render_direct_e0216.rs w/lf CR=0 保持）＝零行为改动零锚断言改动＝像素锚零变化（既有锚全绿）。
- **登记面**：docs/evidence/e0223.md（消费注记八盘面 CRLF 追加/blob LF BLOBFILE）＋台账本节（同形）＋docs/tracks/tr-render.md（前沿行第 89 轮置顶·第 88 轮降前序·行级守卫断言链 ⓪当前前沿/前序 88/前序 87/前序 86 各恰 1）＋触及三件注记级改动＋任务记录新件 `.zcode/plans/render-ev89c-20261213.md`（LF）＝补丁/切片工作件留 `.local/render-ev89c/` 不入仓＝零 EVIDENCE.md/TRACKS.md（索引 token 归收班窗）＝他窗在途件零触碰零卷入。
- **沿留移交（第 90 轮起）**：第 88 轮沿留清单原样接转＝(b″) 残余运行期维持（mgr+0x194 十描述符写站静态零＋守卫 FUN_6f0b94c0 到达通道＋三孤儿原语用途）＋槽12 虚派发到达通道运行期观测＝(g) 他机＋①(d″) FUN_6f0d56c0 成员析构体级＋FUN_6f0ce040/6f0ce350/6f0ce5a0 三槽体级＝按需＋②(e′) CLayoutFrame 域（ctor/槽面/与 CFrame 关系）按需＋tex+0x8C 非零装载站=运行期（他机）维持＋③e0225 未决③残余＝33..38 真实写站=装配域传播链上游 id 源头＝归 E-0225/E-0066 域窗＋④e0255:235 类名张力勘正素材归 e0255 域窗＋(g) 运行期面（他机）＝fmt 实值观测＋α 自混对拍＋CSimpleTop 50 槽分配布局实测＋record[0] 实值（0xb/0xf）观测＋**新登记＝产品承载差三件**（批化 qsort 重排聚批／深度位 record[0]／六档混合表行 1/3/4/5）归后续消费窗按需消费＝第 87/86/85/83/82/81 轮沿留现态维持。

### w44 第90轮（2026-12-13）＝RENDER-EV-90-C E-0223 产品承载差三件消费窗：六档 HighlightAlphaMode 落码档 1/3＋qsort/深度位注记级精化裁定＋机械锚两测试＝零 REA job 零新 E-ID 零 War3.exe 启动/attach 零运行期探针 零视觉判读

- **任务与号位**：任务书 RENDER-EV-90-C（消费 RENDER-EV-89-C〔205ead72〕沿留移交＝产品承载差三件〔批化 qsort 重排/深度位 record[0]/六档混合表行〕＋第 88 轮沿留清单静态可闭余项核对；消费先例＝第 83 轮注记级对齐模式）；开工实读台账末节＝第 89 轮一致零撞号→认领第 90 轮；fetch 后 HEAD `b531f2b0`（MENU-W24，比任务书快照新多笔均零涉触及件）；动前 certutil 核 War3.exe `487622df…5e0f2`/Game.dll `e04d1716…0c3a` 一致；行尾口径实测＝e0223/台账 i/lf w/crlf、tr-render w/lf、backend.rs w/crlf 均匀、frameui.rs/walk.rs/render_direct_e0216.rs w/lf；班中 HEAD/工作树增量＝他窗未跟踪件新增（battle-r311-corr/menu-ev36 任务记录＋ev29/ev44 系 job/raw＝取证域）零涉本窗触及件零卷入。
- **消费面（零 REA job；查库先行零重复取证）**：E-0234 定谳3 六表钉值＋alpha 六表 {255,192,4,4,4,4}＋E-0085⑤ 六名全表（E-0100 收口）＋84a 事实③ 批轨 texenv=record+0x04=1（MODULATE）＝产品 tex×color shader 同形＋84a 事实⑤ 引擎 α 无下游消费＝承载自由度＋产品单源 submitband.rs 四表族在库＋语料面（framedef_e0103 四名域断言＝MODULATE/MODULATE2X 零声明；ConsoleUI 九面 ALPHAKEY/UpperButtonBar Highlight ADD）＝命中即引零重证。
- **落码（③档 1/3）＋注记级裁定（①②维持精化＋③档 4/5 沿留）**：backend.rs＝shader 模板化（`SHADER_FS_ALPHA_TEST_TEMPLATE`＋sRGB 变体，`{THRESHOLD}` 字面=`alpha_test_ref_e0234` f32 最短回环 Display＝引擎公式零手抄；档 2 字面 0.015686275→0.015686276＝一 ulp 上侧 discard 结果逐值不变）＋`pipeline_alphakey`（档 1=blend2 同因子对＋ref 192/255 discard＋α 覆盖累加同式＝档 1 RGB 因子=档 2 ⇒ 等价证明同式）＋`pipeline_add`（档 3=(SRC_ALPHA, ONE)＋α (ZERO, ONE)=不贡献覆盖度；交错序等价推导 two-arm 入注；ref 4=shader 复用）＋`pipeline_for_mode` 档 1/3 分派＋头注承载差登记段精化；frameui.rs=`texture_face_alpha_mode` 六名补全＋DrawList doc 承载句；walk.rs=doc 六名。①qsort＝注记级（句柄堆址序不可复现＋槽分配=(b″) 运行期沿留＝重排=猜测；painter 序维持）；②深度位＝注记级（平铺批 ALWAYS=等价；LEQUAL 场景遮挡=投影 z 映射不在档＋架构不可达；z 不落码）；③档 4/5＝沿留（目的缓冲反馈乘架构不可达＋语料零声明＝不透明臂维持）。
- **验证**（定向；全量未跑〔多窗口令 2026-12-05〕）＝`cargo check -p war3 --lib --features render` EXIT=0（8.99s）＋`render_direct_e0216` 23/23（21 既有零回归＋两新锚 alphakey_mode_semantics/add_mode_semantics_e0223_e0234）＋`frameui_e0216` 6/6＋`frameui_texture_e0223` 9/9＋`frameui_slotquad_e0222` 2/2＋`hud_console_tex_e0209` 4/4＋`game_hud_e0209` 8/8＋`game_hud_render_e0209` 2/2＋lib frameui 5/5＋rustfmt 触及四件 --check 幂等 CLEAN（backend.rs rustfmt 翻 LF 即复原＝wstage 先例）＋行尾守恒（backend.rs w/crlf 均匀 842→977；其余三件 w/lf CR=0 保持）。班中红＝首跑编译 i32−u8 混算三笔＋锚期望值双乘 255 三笔（实际 g=70 正是引擎推导值）＝自检红先核自己钉值修正后全绿。
- **登记面**：docs/evidence/e0223.md（消费注记九盘面 CRLF 追加 +7 行/blob LF BLOBFILE）＋台账本节（同形）＋docs/tracks/tr-render.md（前沿行第 90 轮置顶·第 89 轮降前序·行级守卫断言链 ⓪当前前沿/前序 89/前序 88/前序 87 各恰 1·CR=0 保持 14 行）＋触及四件（backend.rs/frameui.rs/walk.rs/tests/render_direct_e0216.rs）＋任务记录新件 `.zcode/plans/render-ev90c-20261213.md`（LF·验证结果实际输出回填）＝补丁/日志/锚脚本留 `.local/render-ev90c/` 不入仓＝EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰＝他窗在途件零触碰零卷入。
- **沿留移交（第 91 轮起）**：①qsort 重排/②深度位注记级维持（(b″) 注册链入链站＋UI 投影矩阵 z 映射＝取证沿留归后续取证窗按需）；③档 4/5 架构沿留（场景读回架构变更面归后续按需）；新登记＝产品 backdrop 发射侧 mode 0 vs 直发轨 BlendAll {false→0,true→2}（RENDER-EV-85 事实③）承载缺席候选（域外只登记零裁定归后续消费窗）；第 88 轮沿留清单核对＝(d″) 三槽体级/(e′) CLayoutFrame 域按需需新取证零涉＋(b″) 残余运行期/(g) 他机维持＋第 87/86/85/83/82/81 轮沿留现态维持。

### w44 第91轮（2026-12-13）＝TEAMCOLOR-PI-W per-instance owner 队色逐实例接线窗：entity_render owner_team_input＋bind_with_owner＋套件 (f) 节三锚＝零 REA job 零新 E-ID 零 War3.exe 启动/attach 零运行期探针 零视觉判读

- **任务与号位**：任务书 TEAMCOLOR-PI-W（消费 CAM-TSMMAP-CLOSE〔battle R312，`924bd8d4`〕沿留移交①＝R293 TEAMFACE-W〔`a7b60bab`〕沿留①兑现面）；开工实读台账末节＝第 90 轮一致零撞号→认领第 91 轮；fetch 后 HEAD `227ff7b5`（MENU-W25 EV16 消费窗，比任务书快照 924bd8d4 新多笔＝menu/ws 域零涉触及件）；动前 certutil 核 War3.exe `487622df…5e0f2`/Game.dll `e04d1716…0c3a` 一致；行尾口径实测＝entity_render.rs/render_team_color_e0279.rs/台账 i/lf w/crlf、tr-render w/lf、e0279 i/-text（档内一处字面 CR＝E-0283 分词器分隔符集引文非行尾——追加走 LF 尾附）；班中 HEAD/工作树增量＝他窗未跟踪件（cam-finish-brief/ev30-c 系＝CAM/取证域）零涉零卷入。
- **消费面（零 REA job；查库先行零重复取证）**：R293/R312 沿留移交①（battle 台账现文）×E-0279 增补（SPLAT-EV）A/B（FUN_6f339390(model, idx, fallback) 7 宿主施加链＋FN_RESOLVE_COLOR_INDEX `0x6f31f0d0` 玩家槽→队色下标未转录＝声明入参）×消费注记四 (d)（bind_with_team 逐实例＝每实体独立建网格）×消费注记九对账发现⑤（形歧——R293 已落 mesh 级面，本窗落 per-instance 面两形各归其位收口）×在库单源 `corpus_paths`/`TeamColorMeshInput`/`ModelMesh::build_with_team`。
- **落码（entity_render 侧＝本窗文件域；world_scene 装配面 CAM 落码件零触碰只读核）**：①`owner_team_input(index)`＝corpus 32 谱同下标配对解析（TeamColor[i]/TeamGlow[i]——set_team_input 同口径声明形；越 16 谱＝None；有意不合并注记＝世界场景内联同形构造保留两处同一单源）②`bind_with_owner(...)`＝队色下标→owner_team_input→bind_with_team 逐实体建网格；越谱＝新 `BindError::TeamColorIndexOutOfRange{entity,index,count}` 结构化拒绝（不猜中性回退）＋reason 臂③旧入口 bind/bind_with_plan/bind_with_team 零改动。
- **验证（定向；全量未跑〔多窗口令 2026-12-05〕）**：`cargo check -p war3 --lib --features render` EXIT=0（8.65s）＋`render_team_color_e0279` 25/25（22 既有零回归＋(f) 节三新锚：谱配对字面锚/逐实例独立性锚/越谱结构化拒绝锚）＋rustfmt 触及两件 --check 幂等 CLEAN（test 件就地 fmt 翻 LF 后 CRLF 复原＝wstage 先例）＋行尾守恒（两 rust 件 uniform CRLF；e0279 LF 尾附引文 CR 零触碰）＝零 War3.exe 启动/attach、零运行期探针、零视觉判读。
- **登记面**：docs/evidence/e0279.md（消费注记十七 LF 尾附/blob BLOBFILE——档内注记号现读最大十六〔AUDIO-W15〕、本窗取十七零撞号）＋台账本节（同形）＋docs/tracks/tr-render.md（前沿行第 91 轮置顶·第 90 轮降前序）＋触及两件（entity_render.rs/render_team_color_e0279.rs）＋任务记录新件 `.zcode/plans/teamcolor-pi-w-20261213.md`（LF·验证结果实际输出回填）＝探针/日志留 `.local/teamcolor-pi-w/` 不入仓＝EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰＝他窗在途件零触碰零卷入。
- **沿留移交（第 92 轮起）**＝①world_scene 装配面接入 bind_with_owner（生产驱动 per-instance 消费＝CAM 域窗面）②owner 玩家槽→队色下标引擎解析面 FUN_6f31f0d0（玩家色/联盟面）体级转录＝取证窗按需③消费注记九对账发现①②③④（分键/后缀序单源/'_' 门/TEXS 原值改写）现态维持④第 90 轮沿留原样接转（qsort 重排/深度位注记级/(b″) 入链站/UI 投影 z 映射/档 4/5 架构/backdrop BlendAll 候选）＋第 88/87/86/85/83/82/81 轮沿留现态维持。

### w44 第92轮（2026-12-13）＝RENDER-EV-92 E-0223/队色沿留续取证窗：(d″) 四体体级收口＋「三槽」否定定谳＋队色沿留②对账勘误销案＝REA ev46 四 job＋零桥探针 98/98 零 crates 零 War3.exe 启动/attach 零运行期探针 零视觉判读

- **任务与号位**：任务书 RENDER-EV-92（消费 TEAMCOLOR-PI-W〔第 91 轮 `0a908302`〕沿留移交清单＋E-0223 第 90 轮沿留残余如涉）；开工实读台账末节＝第 91 轮（tr-render 前沿行同）一致零撞号→认领第 92 轮；fetch 后 HEAD `b3f16ae0`（MENU-EV37 R235，比任务书快照 0a908302 新两笔＝menu/索引域零涉触及件）；动前 certutil 核 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a` 一致；行尾口径实测＝e0223/台账 i/lf w/crlf、tr-render w/lf、e0279 i/-text（档内字面 CR 一处＝引文非行尾，LF 尾附）；班中 HEAD 零前移（本窗收班前复核）＝零撞号。
- **查库先行（零重复取证）**：队色沿留②查库命中＝FUN_6f31f0d0 体级已在库（e0264 增补节④执行台 §2 11 例＋D1 精化＋emu §2 14 例）且已落码（`render/team_colors/player_index.rs` resolve_color_index/team_color_index/apply_team_textures＝UPRES-W w44⑳ 2026-12-06 落码窗）＝第 91 轮「未转录」句陈旧（两函数混同：槽→下标=6f324c90、idx→关系色=6f31f0d0；6f32df50 洞#1/两变体 D5 亦已定谳）＝转对账勘误登记（e0279 增补㉗）零新取证；E-0223 (d″) 四体查库＝callers/池域身份在库（ev85/86/87/88）、体级未转录＝真面确认。
- **取证面（REA ev46-a..d 四 job 28 调用零 isError；零桥探针双通道）**：〔(d″)〕FUN_6f0d56c0 成员析构体级（0xD8＝+0x24 链 walk→FUN_6f0d75e0 新 callee＋FUN_6f0d06b0×2 新 callee＋三道 unlink sweep {+0x20/24,+0xc/10,+0x4/8}＋RET 零 free）＋callers 恰 5 逐体（6f0cfa80=slot5 wrapper→FUN_6f04d1f0 具名池释放／6f0cfaa0=slot0 回收体 TD-tag free／6f0ce2c0=flag&1 node deleting-dtor／6f0d02b0=同 wrapper 形／6f0d8400=尺寸查询 freer）＝FUN_6f0ce040/6f0ce350 拆机对体级（0x87/0xA0＝sub(+0x8) CF9F0(0)＋CDCD0＋头对 unlink；350=deleting 形 flag&1→Ordinal_403(this, 0x6f950b70 TD 形名, −1, 0)＝E17-⑤ 惯用法跨域 join）＝FUN_6f0ce5a0 块链域冲刷体级（0x1AF＝[0x6fb66568] 链头〔ev87 伴针 join〕逐块 vt[0] 虚调→重装基形 vftable→CF9F0(1)＋CDBB0(+0x14)→三道 sweep→Ordinal_403(P, CGxStringBatch TD, −2, 0)→JMP 回读）＋唯一 caller FUN_6f0cf420＝域拆机编排（五 drain 臂 TD tags＋尾段 [0x6fbba214] 条件站）＝新钉三件：①链头清零站恰 1＝0x6f9442c6∈FUN_6f9441e0（ev86 池冲洗回调 join）②构造期 [obj+8]=0x6f95d4f4 adjusted 形（写站 0x6f0cebba∈FUN_6f0ceb50 慢路；＝ev87 S′ 同值标签精化）vs 拆机期重装基形 0x6f95d4e0（站 0x6f0ce660）双形态③四体 dword 数据面引用恰 0＝「三槽」措辞否定定谳（040/350 零直呼零数据面＝到达通道归运行期沿留）。
- **验证**（定向；全量未跑〔多窗口令 2026-12-05〕）＝ev46 四 job 28 调用零 isError＋零桥探针 probe_e0223ev92_dprime.py fails=0（98 PASS；班中三跑收敛＝首跑 5 红全自身钉值〔census 期望误书容器集/ceb50 窗口与 capstone 渲染/尾段 compare 形/E17-⑤ TD 形名域读法回归〕＋二跑 1 红 VT_ALLOC 预设证伪→真发现 adjusted 形改钉＝「自检红先核自己钉值」先例延续）＋--write/--check 双跑同哈希 `b07825cbf21c2ea38093b8f07cb5ac92a0ecdff686ed779fc15e6838a7a49228`＝零 crates 零行为改动。
- **登记面**：docs/evidence/e0223.md（增补节 (d″) 四体收口盘面 CRLF 追加/blob LF BLOBFILE）＋docs/evidence/e0279.md（增补㉗队色对账勘误 LF 尾附/blob BLOBFILE）＋台账本节（同形）＋docs/tracks/tr-render.md（前沿行第 92 轮置顶·第 91 轮降前序·行级守卫 ⓪当前前沿/前序 91/90/89/88 各恰 1·CR=0 保持 14 行）＋evidence/{jobs/raw/parsers/summaries}（ev46-a..d 四 job＋raw 四件＋probe_e0223ev92_dprime.py＋e0223ev92-dprime.txt）＋任务记录新件 `.zcode/plans/render-ev92-20261213.md`（LF）＝构造/追加文本/手术脚本留 `.local/render-ev92/` 不入仓＝EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰＝他窗在途件（cam-finish-brief/ev30-c 系未跟踪件＝CAM/取证域；teamcolor-pi-w M 件＝PI-W 残触域）零触碰零卷入。
- **沿留移交（第 93 轮起）**＝①FUN_6f0d75e0/FUN_6f0d06b0（零库覆盖新 callee）体级按需②FUN_6f04d1f0 cookie 形参语义按需（家族面在库）③FUN_6f0cdbb0（+0x14 adjusted 子面）体级按需④FUN_6f0ce2c0/6f0d02b0 表归属（零直呼零数据面候选）按需⑤FUN_6f0ceb50 慢路（Ordinal_401 分配支）＋callers 按需⑥[0x6fb66568] 链构造期/拆机期成员语义按需⑦FUN_6f0cf420 caller＋六 callee＋FUN_6f9441e0 域序按需⑧虚调 ECX 双语境定性按需⑨UI 投影矩阵 z 映射（第 90 轮取证沿留）＋(e′) CLayoutFrame 域按需＋(b″)/(g) 运行期他机维持＋e0225 未决③残余/e0255:235 勘正素材归其域窗＋队色链现读余洞（e0264 末沿留：rec+0xe0/+0xf0 语义命名/61ec 写站两通知体/0x6f2ef09b/FUN_7784c0 位语义/运行期他机）＋消费写码窗面（bind_with_owner 生产接线＝CAM 域窗沿留①；player_index.rs 头注两件陈旧登记注记级更新）＝第 91/90/88/87/86/85/83/82/81 轮沿留现态维持。

### w44 第93轮（2026-12-13）＝RENDER-EV-93 E-0223 (d″) 池家族面续取证窗：第 92 轮沿留①②③⑤⑥⑦⑧ 收口＝②d1f0 cookie 问句收口＋CDataAllocator.cpp 具名池家族定谳＋①d75e0 全局哈希摘除/06b0 叶原语＋③cdbb0 asm 级＋⑤ceb50 慢路全形＋⑥[0x6fb66568] 复用链定谳＋⑦cf420 caller 链/六 callee/9441e0 域序＋⑧虚调 ECX 双语境定谳＝「穿线直传」勘正＋④表归属双通道负结论＝REA ev48-a..d 四 job 41 调用零 isError＋零桥探针 213/213 零 crates 零 War3.exe 启动/attach 零运行期探针 零视觉判读

- **任务与号位**：任务书 RENDER-EV-93（消费 RENDER-EV-92〔08b4d170〕沿留移交＝E-0223 第 88 轮沿留① (d″) 残面）；开工实读台账末节＝第 92 轮（tr-render 前沿行同）一致零撞号→认领第 93 轮；fetch 后 HEAD 08b4d170＝任务书引用一致；动前 certutil 核 Game.dll `e04d1716…0c3a`／War3.exe `487622df…5e0f2` 一致；哨兵 clean（开工 HEAD 08b4d170）；行尾口径实测＝e0223/台账 i/lf w/crlf、tr-render w/lf；班中 HEAD 前移两笔＝dc2d3de9 MENU-EV38 R237（其 ev47-a/b/c 三 job 在途＝本窗 job 前缀甄别让号 ev46→ev48 零撞号）＋175c11ed WSIM-EV30 R315＝均零涉本窗触及件；避雷清单核＝battle 面（e0340/e0250/tr-battle/battle 台账）零触碰、menu 面（e0341/菜单台账/tr-glue）零触碰、EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰、crates/ 全域零触碰（班中 CAM 消费窗 M 件 world_scene.rs/world_runtime 系零触碰零卷入）。
- **查库先行（命中即引零重证）**：E-0077（e77b/e77c raw 2026-11-10）池域十七体伪码在库 {cdbb0〔③〕/ce540/ce930/ce9b0/cebd0/cee10/cf420〔⑦〕/cfaa0/cfac0/cfba0/cffb0/d0040/d8400/da310〔⑦〕}＋e220b（d5b80〔⑦〕）＋ev35-i/ev37-d（9441e0 域序〔⑦〕）＋ev46-d（cf420/五容器）＋ev87 S′（0x6fb66564/68 disp 站谱）＝沿留「六 callee 全新面」句对 {da310/d5b80/9441e0} 陈旧勘正（在库有体）＝真洞七件 {d75e0/d06b0〔①〕/d1f0〔②〕/d5910/d57a0/ce750/7c17b0〔⑦〕}＋族缘新址五件。
- **取证面（REA ev48-a..d 四 job 41 调用零 isError；零桥探针 probe_e0223ev93_poolfam.py 213/213 双跑同哈希 `89a5a4cd…903`）**：〔②〕FUN_6f04d1f0 本体 21B asm 全形＝ECX=池对象 {+8 计数 DEC/+0x10 空闲链头} 栈参 1=块，RET 0xC 三槽形＝wrapper {块,0,0} 双零保留槽＝cookie 问句收口；池管理器全局 **0x6fbba1d0**（imm 恰 12 站含 cfa80/da310/slot6 cfac0/6f00 init×4/6f944 冲洗带×4）；sibling FUN_6f04d0f0＝池 drain（缺省 tag "CDataAllocator.cpp"@0x6f952d74/flavor 0x7f cmovne 双支）＝**CDataAllocator.cpp 具名池家族 {d150 分配/d1f0 释放/d0f0 drain} 定谳**（d0f0 全 .text 2375 站/d1f0 2493 站＝引擎面）；da310＝d72d0(STRINGVIEWMATRICES TD 新)+d0f0×2(BRFD/KERNNODE TD 新)三池销毁 bootstrap。〔①〕FUN_6f0d75e0＝**全局哈希摘除+回收链 push 原语**（[0x6fbbd37c] 表基/[0x6fbbd384] 掩码 stride 0xC {+0 linkbase,+8 头}；命中→FUN_6f0e0b70(ECX=0x6fbbd360 清理上下文)＋桶 detach＋push 回收链 {[0x6fb665a8] linkbase=0x18 初值/[0x6fb665ac] 头槽 .data 自锚}）；callers 恰 3 {6f0d56c0,6f0d5910,6f0deb70}＝REA+census 1:1；FUN_6f0d06b0＝锚 {+0 linkbase,+8 头} pop-until-empty 叶原语（零 callee）；callers 5 容器 6 站 {cdb50,cdfa0,d4910,d56c0×2,d57a0}。〔③〕FUN_6f0cdbb0 asm 级＝桶表条目 unlink-all＋`Ordinal_403(基, TSExplicitList<BATCHEDRENDERFONTDESC> TD 0x6fb7de70, −2, 0)` thunk 0x6f1205ce＝容器 free 直证＋偏移/补码双形 detach 家族形态学（cfac0 `+0x20=self/+0x24=~self` 补码自链 join）。〔⑤〕ceb50 慢路 asm 全形 0x7D＝Ordinal_401(0x30, TD 0x6fb7de30, −2, 8) **thunk 0x6f120628 新站**→[EDI]=0/+4=0→cd8e0(ECX=EDI+8)→[EDI+8]=0x6f95d4f4→返块/fail→0；callers={c07c0,0x6f876550} ev87 join。〔⑥〕FUN_6f0ceda0＝块回收 push（destructor-mode walk sub(+8)＋插 [0x6fb66564] 头返 1）＋0x6fb66564/0x6fb665ac .data **自锚初值**（dword census 命中自身＋r32 双证）＝**[0x6fb66568] 链＝同链双头锚复用链（非活块链）**定谳：push 走 64/pop=ceb50+5a0 flush 走 68〔5a0 `[EAX+8]` 寄存器基形＝S′ disp 普查盲区补面〕/9441e0 双头读+清零。〔⑦〕cf420 asm 全形 0xC9（五 drain 臂站序＋头全局 {6fb665a0=CGxString×2/6fb6655c=CGxFont/6fb66594=CGxString#2/6fb6657c=TEXTLINETEXTURE}＋**ce750 ECX=0x6fb66580**＋**7c17b0 this=[0x6fbba214]**）；**callers 恰 1=FUN_6f175df0**〔0x2A：两全局句柄 0x6fbe3b74/78 循环 release FUN_6f04f1a0→尾跳 cf420 站 0x6f175e15；caller 站 0x6f174d68∈FUN_6f174d50〕；六 callee 全体级 {da310 在库全形/d5910〔unhash+GxuFontUtil.cpp/0x601+PAUIGXUTEXTLINE 0x6fb7e03c 新+三 detach+"delete" 直用形 d86c0〕/d57a0〔SEH 7→2+eh_vector_destructor_iterator_(+0x1C8,0x20,8,d5d80) 新+五 detach+d06b0；callers 6 站 4 容器在库 join〕/d5b80 在库（八 vector 子对象 TD {C3Vector,CImVector,C2Vector,"G"} 新）/ce750〔d8740+PAUTEXTLINETEXTURE 0x6fb7de50 新+AUIGXUTEXTLINE 0x6fb7dde4 新；callers 恰 1=cf420〕/7c17b0〔vt 槽2+数组 7c10c0+7c1940×2〕}＋d5b80  callers 含 **0x6f0d875c∈FUN_6f0d8740**＝新边；9441e0 域序在库 join（cf9f0(0)→cdcd0→DAT_6fbba1e4/1e8 detach）。〔⑧〕**虚调 ECX 双语境定谳＝cfa80 0x6f0cfa83 `MOV ECX,[EBP+8]` 重载非直传**＝第 92 轮「ECX=ESI=P+8 穿线直传」句勘正（5a0 虚调段 0x6f0ce643/64d/64e/650 站序复验）；5a0 语境 6f0d56c0 this＝[bucket_entry+8]＝cfa80 同参双用〔d56c0 this＋d1f0 块参〕＝**元素块指针** d1f0 语义锚；bucket entry {+4,+8} 双域语义两读＝沿留。〔④〕6f0ce2c0/6f0d02b0 表归属＝**双通道负结论**（REA xrefs []＋零桥 dword census 恰 0）＝非任何在档 vtable/数据面槽体，到达归运行期沿留。
- **验证**（纯取证；全量未跑〔多窗口令 2026-12-05〕）＝ev48-a..d 四 job 41 调用零 isError（共享热桥 driver 36660 队列零插队；前缀甄别＝ev47 已被 MENU-EV38 认领现查让号 ev48 零撞号）＋零桥探针 213/213 --write/--check 双跑同哈希 `89a5a4cd503695ccb5f468a68123245adb439be2a645c2810b3564453ce41903`（班中三跑收敛 14 红全自身钉值〔cdbb0 站表串位/ceb50 体界差一/cfa80 调用站笔误/E 通道 call-rel32·push-imm8·尾跳·mov-flavor·基址+4 形态五笔〕＝「自检红先核自己钉值」先例延续）＝零 crates 零行为改动。
- **登记面**：docs/evidence/e0223.md（增补节 2026-12-13 RENDER-EV-93＝事实①–⑦＋raw 四件哈希表＋沿留移交；盘面 CRLF 追加/blob LF BLOBFILE）＋台账本节（同形）＋docs/tracks/tr-render.md（前沿行第 93 轮置顶·第 92 轮降前序·行级守卫 ⓪当前前沿/前序 92/91/90/89 各恰 1·CR=0 保持 14 行）＋evidence/{jobs/ev48-a..d 四件,raw/ 四件,parsers/probe_e0223ev93_poolfam.py,summaries/e0223ev93-poolfam.txt}＋.zcode/plans/render-ev93-20261213.md（任务记录新件 LF）＝解析工作件留 .local/render-ev93/ 不入仓＝EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰＝他窗在途件（CAM 消费窗 M 件 world_scene.rs/world_runtime 系＝render 落码域；wsim-w27/ev30 系未跟踪件＝battle 域）零触碰零卷入。
- **沿留移交（第 94 轮起）**＝①FUN_6f0deb70（d75e0 第三 caller，零库）＋d06b0 三 caller {6f0cdb50,6f0cdfa0,6f0d4910} 体级按需②FUN_6f0e0b70 形参通道（寄存器保存槽伪影读法＋0x6fbbd360 上下文语义）按需③FUN_6f174d50 体级+callers 按需④FUN_6f0d8740 体级+两 caller 容器 {6f0ce0d0,6f0ce3f0} 按需⑤d57a0 子体群 {d73a0,d51e0,d50c0,d5150,6f0e0e30}+d5d80（函数指针面）按需⑥bucket entry {+4,+8} 双域语义对拍 cfac0 插链侧定谳按需⑦0x6fb66558/5c/7c/80/94/a0 全局带逐头写方普查+0x6fbbd37c/384/360/0x6fbe3b74/78 写站按需⑧d5910 两 caller 容器 {6f0ce320,6f0ce570}+三未解站容器 {0x6f0ce2f6,0x6f0ce4a6,0x6f0ce80d} 按需⑨(b″)/(g) 运行期他机维持＋UI 投影 z 映射（第 90 轮沿留）＋(e′) CLayoutFrame 域按需＋e0225 未决③残余/e0255:235 归其域窗＋队色链现读余洞＋消费写码窗面维持＝第 92/91/90/88/87/86/85/83/82/81 轮沿留现态维持。

### w44 第94轮（2026-12-14）＝RENDER-EV-94 E-0223 (d″) 池域残面全收口取证窗：第 93 轮沿留①–⑧ 全量静态闭合＝①6f0deb70 CGxString 回收原语＋d06b0 三 61B TSExplicitList 析构体②6f0e0b70 零 ECX 读入＋0x6fbbd360=全局 TSHashTable<STRINGVIEWMATRICES> RTTI 定谳③6f174d50 29B 关机编排＋唯一 E8 caller 0x6f02773d∈FUN_6f027700 顶层闭链（e0279:674 假阴性勘正素材）④6f0d8740＋IGXUTEXTLINE 拆机对 {ce0d0,ce3f0}⑤d57a0 三 144B 内嵌哈希表析构体 RTTI＋e0e30 勘正素材＋d5d80 三 imm 站⑥TSExplicitList 桶条目 {+4,+8}=内嵌哨兵 TSLink 双域统一对拍⑦.data 七池锚带＋8 连 CRT/atexit＋CGxString 活跃/空闲双链辨明＋6fbe3b74/78 恰 5 站闭环⑧五模板析构/drain 容器＋九体静态零引用＝REA ev50-a..d 四 job 64 调用零 isError＋零桥探针 153/153 零 crates 零 War3.exe 启动/attach 零运行期探针 零视觉判读

- **任务与号位**：任务书 RENDER-EV-94（消费 RENDER-EV-93〔a29d0764〕沿留移交＝`e0223.md` 第 93 轮增补节「适用范围与沿留移交（第 94 轮起）」①–⑧现文；任务书正文所引第 92 轮旧沿留已由 EV93 全消费，按最新证据档现文执行）；开工实读台账末节与 `tr-render` 前沿行均＝第 93 轮一致零撞号→认领**第 94 轮**；开工 HEAD `598019ff`（含 `a29d0764`），班中前移一笔＝`4645540c`（MENU-W27 R238 菜单域，零涉本窗触及件）；动前 certutil 核 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a` 一致；哨兵 clean；job 前缀甄别＝`ev49` 已被 CAM-WATERWIRE-W（`747180ef`）占用→直取空闲前缀 **ev50** 零撞号；行尾口径实测＝e0223/台账 `i/lf w/crlf`、tr-render `i/lf w/lf`；避雷清单核＝battle/CAM 域（`tr-battle`/`battle-parity-ledger`/`teamcolor-pi-w`/`cam-finish-brief`/`ev30-c`）、menu 域（`e0341`/菜单台账/`tr-glue`）、`EVIDENCE.md`/`TRACKS.md` 索引 token、`crates/` 全域零触碰零卷入。
- **查库先行（命中即引零重证）**：`e77c[29]`（`6f0cfac0` 伪码在库，本窗补 asm 对拍 ⑥）＋`job-4rd2[2]`（`6f0d5d80` 伪码在库，零重证 join ⑤）＋`e0204-saveedge-callers.txt:182`（`0x6f02773d call -> 0x6f174d50`∈`FUN_6f027700` EvtSched 关机/超时清理 handler，直破 `e0279:674` 假阴性）＋`e0216:35`（`6f175340`）＋`e0279:674`（`6f178060`）＋`e96b`（`6f0cf660`）＋`e128a`/`e0217`/`e0236`（`6f0d94f0`/`6f0dd460`）＋`e0295aa`（`6f0df070`）＋`e0220`（`6f0cf310`/`6f175f00`）＋`e0224:15/26`（`6f0d73a0` 创建链/`6f175da0` 写 `6fbe3b74`）＝命中即引零重证。
- **取证面（REA `ev50-a..d` 四 job 64 调用零 `isError`；零桥探针 `probe_e0223ev94_poolclose.py` 153/153 双跑同哈希 `f8d26179…6a6`）**：〔①〕`FUN_6f0deb70` 152B＝CGxString 回收原语（detach→`6f0dec10`→push `0x6fb66590` 空闲链→**尾跳 `JMP 0x6f0d75e0`** 站 `0x6f0dec03` unhash；callers 恰 2 `{6f0cee40,6f0cf310}`）；`{6f0cdb50,6f0cdfa0,6f0d4910}`＝三 61B 同构 `TSExplicitList::~TSExplicitList()`（`d4910` 恰 2 处 SEH unwind jmp）。〔②〕`FUN_6f0e0b70` 121B `RET 4` asm 直证零 ECX 读入（仅拆节点双链 `{+4/+8,+0xC/+0x10}`）；`0x6fbbd360` 经 CRT `0x6f003220`→`6f0d4010`＋atexit `0x6f944510` 重装 vft `0x6f95d690` 经 COL→TD 定谳为全局 **`TSHashTable<STRINGVIEWMATRICES, HASHKEY_NONE>`**（`+0x1C=37c m_buckets`/`+0x24=384 m_mask`）；`FUN_6f0d9580` 286B 查/弹空闲链 `0x6fb665a8(off=0x18)`/慢路 `0x90B` `AUSTRINGVIEWMATRICES`＋`6f0dbd70` 插表，`FUN_6f0e0740` 323B 写视图/投影矩阵，`STRINGVIEWMATRICES` 0x90B 节点布局全闭。〔③〕`FUN_6f174d50` 29B 全 6 指令＝`[0x6fbe3a34]≠0→6f178060`→`6f175340`→`6f175c40`（1B `RET`）→尾跳 `6f175df0`；全 `.text` E8/E9 恰 1 站＝`0x6f02773d`∈`FUN_6f027700`（E-0204 机械定界，Ghidra 未划函数致 `procedure_callers=[]` 假阴性）→关机到达链闭合 `FUN_6f027700→6f174d50→6f175df0→6f0cf420`＋跨轨勘正素材归 `e0279` 域窗（`e0279:674`「非 E8 直调」实为假阴性）。〔④〕`FUN_6f0d8740` 58B＝`IGXUTEXTLINE` 子数组 `[+0xC]×[+0x10]` 逐项 `d5b80`＋`Ordinal_403(·,"delete",−1,0)`（callers 恰 4 1:1）；`{ce0d0(138B),ce3f0(163B)}`＝`IGXUTEXTLINE` dtor/deleting-dtor 对。〔⑤〕`d73a0` 36B＝`[+0xa0]→6f0e1b90`＋尾跳 `6f0d74a0`；`{d50c0,d5150,d51e0}`＝三 144B `CGxFont` 内嵌哈希表析构体（RTTI vft：`CHARCODEDESC` `6f95d654`／`GLYPHBITMAPDATA` `6f95d640`／`KERNNODE` `6f95d668`）；`e0e30` 67B＝`TSExplicitList` pop-until-empty（跨轨勘正素材归 `e0077` 域窗：`e0077-font-chain.txt:54` 布局常量猜测澄清）；`d5d80` imm32 恰 3 站 `{0x6f0d43b0∈6f0d4300 CGxFont ctor, 0x6f0d57d6∈d57a0, 0x6f8b6edd∈Unwind@6f8b6edd}`。〔⑥〕`cfac0`(218B)×`d0620`(67B)×`cdbb0`×`5a0` 四面对拍定谳：`TSExplicitList` 12B 桶条目 `{+0 link_offset, +4/+8 内嵌哨兵 TSLink}`，非空时 `+8` 即首元素块指针（`5a0` 虚调实参、`cfac0` 两写站 `mov [edi+4],esi`），`cdbb0` 拆空后对 `{+4,+8}` 执行内联 `TSLink::~TSLink()` 自拆清零＝双域语义彻底统一。〔⑦〕`.data` 池锚带 `0x6fb66554..0x6fb665b0` 七组 12B `TSExplicitList` 初值全钉＋8 连 CRT init (`6f0030a0..3220`)＋8 连 atexit (`6f944180..4510`)＋全部容器读写站（含 `dd700`/`decc0`/`dec40` 新体与 CGxString 活跃链 `6fb66598..a0` vs 空闲链 `6fb6658c..94` 双链辨明）＋`0x6fbe3b74/78` 全 `.text` 恰 5 站全闭。〔⑧〕三 43B deleting-dtor `{ce2f0(CGxFont),ce320(CGxString),ce4a0(TEXTLINETEXTURE)}`＋双 38B drain `{ce570(CGxString),ce800(TEXTLINETEXTURE)}` 全闭＋连同 `{ce0d0,ce3f0,cdb50,cdfa0}` 共九体双通道静态零引用登记。
- **验证**（纯取证；全量未跑〔多窗口令 2026-12-05〕）＝`ev50-a..d` 四 job 64 调用零 `isError`（`ev50-d` 首跑 `0x6f003220` 非函数入口报 1 笔已弃用未入库，改 `0x6f944510` 重跑干净入库）＋零桥探针 153/153 `--write`/`--check` 双跑同哈希 `f8d26179ad57924bed2e5551edac0d607401a6521c153f14fcbe5205a4a286a6`（首跑 3 红全自身钉值形态〔`d73a0`/`dd700` 尾跳 `jmp`、`.PAUTEXTLINETEXTURE@@` 指针 TD 无 `?A`〕修正后全绿）＝零 `crates/` 零行为改动。
- **登记面**：`docs/evidence/e0223.md`（增补节 2026-12-14 RENDER-EV-94＝事实①–⑧＋raw 四件哈希表＋沿留移交；盘面 CRLF 追加/blob LF BLOBFILE）＋台账本节（同形）＋`docs/tracks/tr-render.md`（前沿行第 94 轮置顶·第 93 轮降前序·守卫 13 行 CR=0）＋`evidence/{jobs/ev50-a..d 四件,raw/ 四件,parsers/probe_e0223ev94_poolclose.py,summaries/e0223ev94-poolclose.txt}`＋`.zcode/plans/render-ev94-20261214.md`（任务记录新件 LF）＝中间脚本留 `.local/render-ev94/` 不入仓＝`EVIDENCE.md`/`TRACKS.md` 索引 token 归收班窗零触碰＝他窗在途件零触碰零卷入。
- **沿留移交（第 95 轮起）**＝第 93 轮池域沿留①–⑧ 静态面全量收口；余＝①(b″)/(g) 运行期他机面维持②UI 投影矩阵 z 映射（第 90 轮沿留；含本窗新见 `6f0e0740→6f0d6990/6aa0` 字符串视图矩阵线索按需）③(e′) `CLayoutFrame` 域按需④跨轨勘正素材只登记归其域窗（`e0279:674` 归 `e0279` 域窗/`e0077-font-chain.txt:54` 归 `e0077` 域窗/`e0225` 未决③残余/`e0255:235` 归其域窗）⑤队色链现读余洞＋消费写码窗面维持（`player_index.rs` 头注两件陈旧登记；注：`bind_with_owner` 生产接线已由 `CAM-OWNERTEAM-W` `2d4d7122` 在 battle R317 消费落地）＝第 92/91/90/88/87/86/85/83/82/81 轮其余沿留现态维持。

### w44 第95轮（2026-12-14）＝RENDER-EV-95 队色静态余洞/UI 投影 z 映射/CLayoutFrame 域收口取证窗：增补㉗ 四静态余洞全闭（`0x6fbe61ec` `allyFilter` 三档与 `E-0194` 勘误终裁/`0x6f2ef09b` 回溯=`FUN_6f2ef090`/两通知体全形/`FUN_6f32df50` 极性勘误＋`+0xe0/+0xf0`=OBSERVER_ON_DEATH/OBSERVER/`[+0x54]&0x10`=`CAnimObjBlendStatus` 动画混合旗）＋第 90 轮 UI 投影 z 映射全链闭式定谳（三链汇总＋`[+0x80]` 深度/`[+0x7c]&2` 与 `record[0]` bit2 极性勘正）＋`(e′)` `CLayoutFrame` 域＋`e0140` 未决 4 收口＋`e0279:674` 勘正＝REA `ev51-a..f` 六 job 69 调用零 `isError`＋零桥探针 237/237 双跑同哈希 零 `crates/` 零 War3.exe 启动/attach 零运行期探针 零视觉判读

- **任务与号位**：任务书 RENDER-EV-94' 接替死窗（原拟消费第 91 轮沿留＋第 90 轮残余）；班中投 job 前 `git fetch` 实测并行窗 **`RENDER-EV-94`（`7f926637`）** 已落库占第 94 轮与 `ev50`（收口第 93 轮池域①–⑧）→ 按先落库保号/后到让号规则顺延取**第 95 轮＋`ev51`**，任务面与 `7f926637` 移交第 95 轮起沿留②③④⑤零重叠精确承接；提交前复核 HEAD `43b5b80b`（CAM-WATERROW-EV battle R321 零涉 render 域）；动前 certutil 核 Game.dll `e04d1716…0c3a`/War3.exe `487622df…5e0f2` 一致；行尾口径实测＝`e0279` `i/-text`（CR=1 引文保原 LF 尾附）、`e0223`/台账 `i/lf w/crlf`、`tr-render` `i/lf w/lf` 13 行 CR=0。
- **查库先行（命中即引零重证）**：复用在库 raw 16 份（`job-18x1`/`e126a-screenslots`/`e216c`/`e0223a`/`e0223c`/`e0193d`/`e235n`/`e0231w`/`e0234f`/`ev-scene-chain`/`e0268n`/`e0293b`/`e17u`/`ev34g`/`ev50d`/`e235al`）及既有条目 `E-0127:36`/`E-0140`/`E-0194`/`E-0233`/`E-0234`/`E-0254`/`E-0263`/`E-0264`/`E-0266`/`E-0269`/`E-0303`，仅对真零库空洞投 REA `ev51-a..f`。
- **取证面（REA `ev51-a..f` 六 job 69 调用零 `isError`；零桥探针 `probe_render_ev95.py` 237/237 PASS 双跑同哈希 `dffc4dcb…8a10`）**：
  - **〔面 A·落 `e0279.md` 增补㉘〕**①`[0x6fbe61ec]` 写站 `FUN_6f31f1d0` callers 恰 2 宿主 3 站 `{0x6f2ef09b∈FUN_6f2ef090, 0x6f34d4a2/bf∈FUN_6f34d480}`：`0x6f2ef09b` 回溯定谳=`FUN_6f2ef090`（58B 无 `push ebp` 序言 `56 57 8b f9`，翻 `DAT_6fbe61ec` 0↔1 并重绘结算行色→`E-0194`「面板当前对象/关闭面板」勘误终裁）；`FUN_6f34d480`=`allyFilter`(0x38) 三档施加体（0→小地图+单位皆原色 `MiniMapAllyButtonOff*` / 1→仅小地图盟友色 `Inactive*` / 2→皆关系色 `Active*`，经 `FUN_6f3b4fb0` 写 `[minimap+0x638]`＋`FUN_6f31f1d0`＋`FUN_6f355a20` 八官串）；notify1 `FUN_6f3350c0`（callers 恰 4 含 `SetPlayerAlliance` PASSIVE 臂与 `FUN_6f356f30` `"Switching replay view to %s"`）遍历 `'u3w+'` 单位（`6f335170→6f6a1200→6f339390`）＋`'hgw+'` 幽灵影像（`0x6f335140` 40B `6f324c90→6f339390`）＋`CGameUI` 四刷新站（含 `6f36a840→6f3393e0`）；notify2 `FUN_6f3c0880` 尾跳 `FUN_6f3c1420` 强制重建盟友资源多栏面板。②**`FUN_6f32df50` 极性勘误终裁＋`rec+0xe0/+0xf0` 定名**：PE 字节＋REA asm 双证 `0x6f32df60 JZ(74 16)`（`+0xf0==0` 返 0）＋`0x6f32df6f JNZ(75 07)`（`+0xe0!=0` 返 0）⇒ 真值为 `(+0xf0 != 0) && (+0xe0 == 0)`（勘正 `e0264:154`「皆返 0 才返 1」读反）；由 `FUN_6f1cbea0` 偏移式 `(state+4)<<4` 对合 `common.j` 定名 `+0xe0 = PLAYER_STATE_OBSERVER_ON_DEATH (10)`、`+0xf0 = PLAYER_STATE_OBSERVER (11)`⇒`FUN_6f32df50`＝纯初始观察者谓词。③`[CAnimData+0x54]&0x10`＝**动画姿态过渡混合使能旗**（`FUN_6f1330d0` 分配/以 `.?AUCAnimObjBlendStatus@@`@0x6fbb4b90 释放 `+0x6c`/`+0x70`，`FUN_6f774a60` 按 `param_1&8` 置位并存 `MODL BlendTime→+0xe4`，`FUN_6f77b560/c7f0` slerp、`FUN_6f186330/5d80` 存档对、`FUN_6f6a0b10→6f187220→6f35a2f0` 偏好 7 门控闭环）。④`e0279:674` 勘正收口：`FUN_6f174d50` `0x6f174d59` E8 直呼 `FUN_6f178060`。
  - **〔面 B·落 `e0223.md` 增补节 RENDER-EV-95〕**①UI 投影 z 映射三条正交链闭式全闭（`FUN_6f0d30f0`＋GL 双负相消 `6f0f1010`/`6f0f0f30`）：链 1 `6f175550` `(0,500)`→`z_depth=z/500`；链 2 `6f190000`（callers 恰 3 `{6f0a27a0, 6f0b7e50 CSimpleTop 槽11, 6f2d7cc0}`）`(-500,+500)`＋列 2×−1→`z_ndc=-z/500`、`z_depth=(1-z/500)/2`；链 3 `6f0d6990`/`6f0e0740` `(-1,+1)`→`z_depth=(z+1)/2`。`CSimpleTop` 槽11 覆盖链 1 为链 2，随后槽12 `6f0c0260` 发射 `z = rec+0x18 × (-500.0f)` ⇒ `z_ndc = +rec+0x18`、`z_depth = (rec+0x18+1)/2`。②**`rec+0x18`/`[+0x7c]&2`/`record[0]` bit2 四层极性勘正**：`rec+0x18`＝`[CSimpleRegion+0x80]` 归一化 NDC 深度（非 EV84a「尺度」；slot10 `FUN_6f0bf980`/slot11 `FUN_6f0bf890`）；`CStatBar`/`CHeroLevelBar` slot31 `FUN_6f3b06a0`（与 `CUnitTip` slot28 `FUN_6f3b0700`）写 `[+0x80]` 深度时同步置 `or [region+0x7c], 2`（非 EV84a「平铺位」）；按 `e0234:300` `eff=(1<<bit)&~block&0x7f`：常态 2D UI（`[+0x7c]&2==0`）→`record[0]=0xf`（强制关 bit2）→`eff_bit2=0`→`GL_ALWAYS`；3D 世界血条（`[+0x7c]&2≠0`）→`record[0]=0xb`（放行 bit2）→`eff_bit2=1`→`GL_LEQUAL`（勘正 EV87 L461 bit2 极性倒置）。③`(e′)` `CLayoutFrame` 域全闭：ctor `6f0bc420` callers 恰 3 `{6f0a0b80 CFrame@+0xb4, 6f0b8c00 CSimpleFrame@+0, 6f0bf740 CSimpleRegion@+0}`；10 张 vtable RTTI 直证 `CFrame`/`CSimpleTop` 多重继承次基 `CLayoutFrame@+0xb4(PMD=180)`，SIMPLE 族单继承 `@+0`；`CFrame_sub` 9 槽覆写对照闭 **`e0140` 未决 4**（slot8 `FUN_6f0a1b70`＝`([CFrame+0x0c]>>3)&1`）。
- **验证**（纯取证；全量未跑〔多窗口令 2026-12-05〕）＝REA `ev51-a..f` 六 job 69 调用全零 `isError`＋零桥探针 `probe_render_ev95.py` 237/237 PASS（首跑 6 红全探针自检钉值修正后一次全绿）`--write`/`--check` 双跑同哈希 `dffc4dcb524fcecca9de6b4194057d3f107f0017f7be23f9c60cb81f281e8a10`＋四共享档 HEAD blob 构造＋行尾守恒断言全绿＝零 `crates/` 零行为改动。
- **登记面**：`docs/evidence/e0279.md`（增补㉘ LF 尾附 CR=1 保原 BLOBFILE）＋`docs/evidence/e0223.md`（增补节 RENDER-EV-95 盘面 CRLF/blob LF BLOBFILE）＋台账本节（同形）＋`docs/tracks/tr-render.md`（前沿行第 95 轮置顶·第 94 轮降前序·13 行 CR=0 行级守卫 BLOBFILE）＋`evidence/{jobs/ev51-a..f 六件,raw/ 六件,parsers/probe_render_ev95.py,summaries/render-ev95.txt}`＋`.zcode/plans/render-ev95-20261214.md`（任务记录新件 LF）＝工作件留 `.local/render-ev95/` 不入仓＝`EVIDENCE.md`/`TRACKS.md` 索引 token 归收班窗零触碰＝他窗在途件零触碰零卷入。
- **沿留移交（第 96 轮起）**＝①(b″)/(g) 运行期他机面维持（mgr+0x194 十描述符写站/守卫 `6f0b94c0` 到达/三孤儿原语/槽12 虚派发到达/fmt 实值/α 自混对拍/50 槽分配实测/`record[0]` 实值/队色运行期读数）②`CStatBar::slot31`/`CUnitTip::slot28` 上游 3D→NDC 深度计算调用站（世界血条呈现接线前按需）③跨轨勘正素材归其域窗（`e0077-font-chain:54`/`e0225` 未决③残余/`e0255:235`）④消费写码窗面：`frameui/backend.rs` 头注同步 `record[0]` bit2 极性勘正与 `[+0x7c]&2`/`[+0x80]` 深度语义正名、`player_index.rs` 头注陈旧登记更新＋同步 `FUN_6f32df50` 极性勘误说明、产品 backdrop BlendAll 承载缺席候选、档 4/5 架构沿留（本窗零 `crates/` 零触碰）。

### w44 第96轮（2026-12-14）＝RENDER-EV-96-C E-0223 多轮定谳面（第 91–95 轮）消费窗：render/frameui 承载面注记级对齐零行为＋render_direct_e0216 机械锚一测试＝backend.rs 批记录 +0x14/+0x18 正名（勘正「平铺位/尺度」）＋池域收口段＋承载差② z 映射/极性全面改写＋frameui.rs E-0216 ④ z 收口＋walk.rs 槽12 澄清＋layout.rs (e′) 句＝零 REA job 零新 E-ID 零 War3.exe 启动/attach 零运行期探针 零视觉判读

- **任务与号位**：任务书 RENDER-EV-96-C（消费对象＝E-0223 五轮取证累积定谳面〔第 91–95 轮＝TEAMCOLOR-PI-W 0a908302／RENDER-EV-92 08b4d170／EV-93 a29d0764／EV-94 7f926637／EV-95 4e853268〕render/frameui 产品承载面注记级对齐，消费先例＝第 89/90 轮消费窗模式）；开工实读台账末节与 tr-render 前沿行均＝第 95 轮（RENDER-EV-95）一致零撞号→认领第 96 轮；开工 HEAD `812c5831`（WSIM-W28 battle R323）；班中 HEAD 前移一笔＝`b9771e25`（MENU-W28 菜单台账 R240，零涉 render 域零涉本窗触及件与共享档）；动前 Python hashlib 核 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a` 一致；哨兵 clean；行尾口径实测＝e0223/台账 i/lf w/crlf、tr-render i/lf w/lf（13 行 CR=0）、backend.rs w/crlf 均匀、frameui.rs/walk.rs/layout.rs/render_direct_e0216.rs w/lf；避雷清单核＝WSIM-EV32 在途未跟踪件（ev32b 系 job/raw/wsim-ev32 任务记录）与 teamcolor-pi-w/render_terrain_geoset_e0300 M 件＝他窗在途零触碰零卷入；EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰。
- **消费面（零 REA job；查库先行零重复取证）**：e0223.md 第 92/93/94/95 轮增补节现文为唯一权威面＋`evidence/summaries/render-ev95.txt`（sha256 `dffc4dcb…8a10`）。〔92〕(d″) 四体体级＋「三槽」否定＋vtable 双形态＋链头清零站；〔93〕d1f0 cookie 收口＋CDataAllocator.cpp 家族＋ceb50 慢路＋[0x6fb66568] 复用链＋cf420/175df0 链＋cfa80 重载勘正＋ce2c0/d02b0 负结论；〔94〕池域①–⑧ 全收口（.data 七池锚带/STRINGVIEWMATRICES 0x6fbbd360/关机链顶层闭合/TSExplicitList 哨兵统一/双链辨明）；〔95〕事实① UI 投影 z 映射三链闭式＋槽11 覆盖链 2＋槽12 z=rec+0x18×(−500)⇒z_ndc=+rec+0x18；事实② rec+0x18=[CSimpleRegion+0x80] NDC 深度／rec+0x14=[+0x7c]&2 使能旗 正名＋record[0] bit2 极性勘正（常态 2D 0xf→GL_ALWAYS／3D 血条 0xb→GL_LEQUAL）；事实③ (e′) CLayoutFrame 域＋e0140 未决 4 收口。
- **落注（注记级零行为；触及五件全 HEAD 干净态）**：`backend.rs` FramePipeline 头注＝批记录 +0x14/+0x18 正名（勘正 EV84a「平铺位/尺度」；产品 texture_flags=FUN_6f0c11e0 采样寻址平铺位 0xC 不同域）＋池域收口段（92/93/94＝引擎 C++ 内存管理细节与本层 Vec 正交）＋承载差② 全面改写（「z 映射（不在档）」句退役＝三链闭式收口；常态 2D UI GL_ALWAYS＝无深度缓冲严格等价定谳；3D 血条 LEQUAL 架构不可达维持；旧 0xb→ALWAYS/0xf→LEQUAL 极性倒置句勘正）＋承载差③ BlendAll backdrop 候选随注＋`SHADER_FS_PLAIN_BLEND` 陈旧标识符顺清＋`draw_runs_into_pass` doc mode 表补齐；`frameui.rs`＝E-0216 事实④ z 收口改写（「帧树 quad z 未证＝未决①」退役＝EV95 闭式定谳，未决① 档面回写归 E-0216 域窗只登记）＋LAYER_BACKDROP_Z/DrawQuad.z/DrawList/modulated_white_color doc 对齐；`walk.rs`＝walk_screen doc 槽12 澄清（CFrame 基体空体 vs CSimpleTop 槽11/12 编排）＋emit_backdrop z 注更新＋BlendAll 候选随注；`layout.rs` 头注＝(e′) CLayoutFrame 继承域收口句。
- **机械锚（render_direct_e0216 一测试新增）**：`normal_2d_ui_z_invariant_and_modulate_fallback_e0223_ev95`＝①三链闭式与 eff 公式极性算术钉＋②产品几何 z-不变性（DrawQuad.z 三态 assemble 逐位恒等）＋③WARP 像素（反序 z==None 逐位＋painter 序覆盖＋mode 4/5 沿留==mode 0 逐位）＝填补套件 17 处 z:None 零覆盖空缺；既有 23 锚断言零改全绿。班中红一笔＝新测试 for 行超宽 rustfmt --check 红（自检即改＝断行后 CLEAN）。
- **验证**（定向；全量未跑〔多窗口令 2026-12-05〕）＝`cargo check -p war3 --lib --features render` EXIT=0（8.33s）＋`render_direct_e0216` 24/24（23 既有零回归＋1 新锚；WARP 真跑零 SKIP_ENV）＋`frameui_e0216` 6/6＋`frameui_texture_e0223` 9/9＋`frameui_slotquad_e0222` 2/2＋lib frameui 5/5＋rustfmt 触及五件 --check 幂等 CLEAN＋行尾守恒（backend.rs w/crlf 均匀 977→1001 CR==LF；其余四件 w/lf CR=0 保持）＝零行为改动零既有锚断言改动。
- **登记面**：docs/evidence/e0223.md（消费注记十盘面 CRLF 追加/blob LF BLOBFILE）＋台账本节（同形）＋docs/tracks/tr-render.md（前沿行第 96 轮置顶·第 95 轮降前序·行级守卫断言链 ⓪当前前沿/第 96 轮/前序 95/94/93 各恰 1·CR=0 保持 13 行）＋触及五件（backend.rs/frameui.rs/walk.rs/layout.rs/render_direct_e0216.rs）＋任务记录新件 `.zcode/plans/render-ev96c-20261214.md`（LF·验证结果实际输出回填）＝补丁/账目构造脚本/日志留 `.local/render-ev96c/` 不入仓＝EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰＝他窗在途件零触碰零卷入。
- **沿留移交（第 97 轮起）**：EV95 移交④清单消费态＝backend.rs 头注同步〔第 96 轮落〕／player_index.rs 头注陈旧登记更新＋FUN_6f32df50 极性勘误说明〔render/team_colors 域外登记移交队色消费窗〕／产品 backdrop BlendAll 承载缺席候选〔登记维持〕／档 4/5 架构沿留〔维持〕＋EV95 沿留①（(b″)/(g) 运行期他机）②（CStatBar slot31/CUnitTip slot28 上游 3D→NDC 深度计算调用站，世界血条呈现接线前按需）③（跨轨勘正素材 e0077-font-chain:54/e0225 未决③残余/e0255:235 归其域窗）维持＋第 95/94/93/92/91/90/88/87/86/85/83/82/81 轮沿留现态维持。

### w44 第97轮（2026-12-14）＝RENDER-EV-97 E-0223 沿留② slot31/slot28 上游深度调用站取证窗：深度施加体族闭合（slot31 伪码全形＋FUN_6f3b0620 行环/FUN_6f3b0670 单区双助手＝零表零 E8 静态未达）＋slot28 基体=FUN_6f0bc080 lerp getter 三表共享＋CUnitTip 深度覆写与 tooltip 兄弟三实现分域＋上游分派四通道负结论（直呼/FF2 disp8+disp32/FF4/绝对形全普查＝39 站容器身份全表甄别零站指向三体）＋CLayer/CFrame 泛型 slot31 基体 FUN_6f09b8b0 传播语义 asm 全形（[+0x30]==0 子链传播/≠0 吸收停传）＋slot31/32 值 setter 兄弟族 6f09ce30/60/ea0＋E8 caller 全表（9/63/唯一）＋CGameWar3::slot3（FUN_6f1c1e40）十二槽广播枢纽＋0x80268 GameState 事件域 join（e0231/e0242 零重证）＋FDF 构造路径注入族＋杂带甄别销案＝REA ev55-a..h 八 job 71 调用零 isError＋零桥探针 220/220 双跑同哈希 4339384b…3331 零 crates 零 War3.exe 启动/attach 零运行期探针 零视觉判读

- **任务与号位**：任务书 RENDER-EV-97（消费对象＝RENDER-EV-96-C〔6693827c〕沿留移交清单＝EV95 沿留② `CStatBar::slot31`（`FUN_6f3b06a0`）/`CUnitTip::slot28`（`FUN_6f3b0700`）上游深度计算调用站面，以 render 台账第 96 轮节「沿留移交（第 97 轮起）」现文＋`e0223.md` 第 95 轮增补节沿留现文为准）；开工实读台账末节与 tr-render 前沿行均＝第 96 轮一致零撞号→认领**第 97 轮**；开工 HEAD `e28cd148`，班中 HEAD 前移一笔＝`86108b3d`（MENU-EV41 菜单域 R244，零涉本窗触及件与三共享档；其注记「ev55 render 窗在途让号 ev56」与本窗互证零撞号）；动前 Python hashlib 核 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a` 一致；job 前缀甄别＝`ev53` 他窗在途（shore-draw 系）、`ev54` MENU-EV40 已占→直取空闲前缀 **ev55** 零撞号；行尾口径实测＝`e0223`/台账 `i/lf w/crlf`、`tr-render` `i/lf w/lf`（13 行 CR=0）；避雷清单核＝WSIM-W30 消费窗域（`e0340`/`e0250`/battle 台账/`tr-battle`）、MENU-W29 域（`e0341`/菜单台账/`tr-glue`）、CAM 窗域（terrain 系 bins/world_entry）、compiler 窗域、`crates/` 全域、EVIDENCE.md/TRACKS.md 索引 token、他窗在途件（git status M 件 game_hud/frameui 系＝CAM 残触域、evidence/ 未跟踪 ev30-c/ev53 系＝他窗取证域）零触碰零卷入。
- **取证面（REA ev55-a..h 八 job 71 调用零 isError；零桥探针 `probe_e0223ev97_slotdepth.py` 220/220 双跑同哈希 `4339384b42bab2b9a2db399eb39ae0c1faff8dbf3dad7159b2357ae6abb93331`）**：〔①〕深度施加体族＝`FUN_6f3b06a0`（CStatBar/CHeroLevelBar slot31）伪码全形（[+0x144]/[+0x134] 两子区域 or[+0x7c],2+vt+0x28）＋**新闭双助手** `FUN_6f3b0620` 行环版（[+0x12c] 数组×[+0x134] 计数→元素[+0x134] 子区域 vt+0x28，站 0x6f3b0651）与 `FUN_6f3b0670` 单区版（[this+0x134] 直写）＝**两助手 vtable 成员零＋E8/E9 直呼零＝静态未达**。〔②〕slot28 基体＝`FUN_6f0bc080` **lerp 归一化 getter**（(cur−min)/(max−min)，asm 钉 subss×2+divss float10）＝CBuildTimeIndicator/CStatBar/CHeroLevelBar 三表共享；tooltip 三兄弟 slot28 三实现分域（CToolTipWar3=[+0x17c]=值+6f0bcb50／CUberToolTipWar3=空体／CUnitTip=深度覆写）＝**slot28 槽语义按类族局部化**；CSimpleRegion slot28=6f0c0190＝FUN_6f3a5480 [起+0x134]->slot28(2,1)/(1,0) 接收者定谳销案。〔③〕上游四通道负结论＝直呼 E8/E9 四体零／`call [reg+0x7c]` disp8 23 站+disp32 0／`call [reg+0x70]` disp8 16 站／`jmp [reg+disp]` 三站 {0x6f0e3548,0x6f8020cf,0x6f802b79}／绝对形 FF15/FF25 对三 vt 槽址零——**39 站容器经 ev55-a resolve 43 调用+vtable membership 反扫全表甄别＝零站指向三体接收者**（容器身份：CFrame 族 slot31 基体/setter、CGameWar3::slot3、事件注册带、CMaskDetect slot23、CInventoryBar slot27、CSimpleButton 族 slot20/21 七表、能力/特效带自呼、terrain/回放/文本带）。〔④〕CLayer/CFrame 泛型 slot31 基体＝`FUN_6f09b8b0`（0x2B asm 全形：`cmp [ecx+0x30],0` 短路＋[+0x1c] 子帧链逐子 `call [eax+0x7c]` 站 0x6f09b8cb）＝**[+0x30]==0 传播/≠0 吸收停传**（150+ CFrame 族表共享）；值 setter 兄弟族 `FUN_6f09ce30`（[+0x30]=FUN_6f04f200() 获取+派发）/`FUN_6f09ce60`（[+0x30]=FUN_6f099ac0(p)→FUN_6f17f870 stpl.h intern "%s-%d-%f" ≤1.0 钳制+派发）/`FUN_6f09cea0`（[+0x34]+守卫+**slot32** 派发）＝对偶值域；E8 callers 全表＝6f09ce30 九站（0x6f0aa9fc+FUN_6f0b02e0 七站簇 jumptable 折叠）/6f09ce60 **63 站**（HUD 带 0x6f3bf6bc∈FUN_6f3bf490 CMultiboardListBoxElement ctor、0x6f393e97∈FUN_6f393ce0 CChatDialog slot55、0x6f39ccf4+0x6f39ce33∈FUN_6f39ca70 CLeaderboardListBoxItem slot69、0x6f0ca27e∈FUN_6f0ca1d0 0.0153f 注入）/6f09b8b0 唯一 0x6f0a9d19；**CFrame 族 slot31 与条族 slot31 非同槽虚函数**＝CSimpleFrame 基表 0x6f95c8a4 短表（slot31 越界=0）＋基链 RTTI（CStatBar←CSimpleStatusBar←CSimpleFrame←CLayoutFrame／CHeroLevelBar←CStatBar／CUnitTip←CSimpleFrame←CLayoutFrame）。〔⑤〕**CGameWar3::slot3＝FUN_6f1c1e40 十二槽广播枢纽**＝主表 0x6f965d58（RTTI .?AVCGameWar3@@；slot2=6f1bf0a0/slot3=6f1c1e40；基链←CSynchronousData；次基 vt 0x6f965d88=**TAllocatorHashTable<IdReg,HASHKEY_STRIPACKED,32>**@off0 写站 0x6f1bab35 [this+0x7c]）；主表写站两处 0x6f1babbd∈FUN_6f1bab90（callers {0x6f026190=e0231 游戏对象安置域 join,0x6f234420}）与 0x6f1bd61f∈FUN_6f1bd5f0（caller {0x6f1bf0a0}=恰主表 slot2 类内重建）；slot3 体＝版本日志（War3Build 1.27.0.52224）→[+0x30] 委托 vt+0 派发→**十二槽广播 [this+0x58+i*4]→vt+0x7c(p1,p2)**（asm 站 0x6f1c1ec2 ff527c；读取器 FUN_6f1c3330）；**12 槽填装方静态未达**（C7imm/89r/SIB 索引三形普查零+两 ctor 无该带写）＝沿留。〔⑥〕事件域 join（e0231 增补五/e0242 在库零重证）＝0x80268 GameState 固定键；0x80268 imm32 十站/0x80267 三站全表钉；`FUN_6f25ed00`＝CIntegerEventReg/GameStateEventReg slot3 滤键派发自身 slot31＋`FUN_6f25c6f0`＝订阅构造体（FUN_6f039880(&p2,-1,0x80268,this,0) 原语）＝**事件→注册帧 slot31 桥**；深度 float 的 GameState 键名/写方＝事件域窗沿留。〔⑦〕FDF 构造路径注入族＝CStatusBar slot60（FUN_6f0aa8f0→FUN_6f09cea0 [+0x34]/slot32 域）/FUN_6f0ca1d0 0.0153f/CChatDialog slot55 FUN_6f02a2f0(0) 偏好 float/CMultiboard·CLeaderboard Ordinal_401 池。〔⑧〕杂带甄别销案＝CMaskDetect/CInventoryBar 自呼、button 族鼠标事件、0x6f1cb240 未解析 thunk（8b01ff507c）到达沿留。
- **登记面**：`docs/evidence/e0223.md`（增补节 2026-12-14 RENDER-EV-97＝事实①–⑧＋raw 八件哈希表＋沿留移交；盘面 CRLF 追加/blob LF BLOBFILE）＋台账本节（同形）＋`docs/tracks/tr-render.md`（前沿行第 97 轮置顶·第 96 轮降前序·行级守卫 ⓪当前前沿/第97轮/前序 96/95/94 各恰 1·CR=0 保持 13 行）＋`evidence/{jobs/ev55-a..h 八件,raw/ 八件,parsers/probe_e0223ev97_slotdepth.py,summaries/e0223ev97-slotdepth.txt}`＋`.zcode/plans/render-ev97-20261214.md`（任务记录新件 LF）＝侦察/构造脚本留 `.local/render-ev97/` 不入仓＝EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰＝他窗在途件零触碰零卷入。
- **沿留移交（第 98 轮起）**＝①CGameWar3 12 槽填装方与 12 对象身份（静态未达）②CUnitTip::slot28 专有派发站（tooltip 管理带 FUN_6f0bcb50 下游）③深度 float 的 GameState 变量键名/写方（归 e0231/e0242 事件域窗）④FUN_6f17f870 变体 float10/指针 ABI＋FUN_6f02a2f0 键 0 偏好键名⑤0x6f0a9d19 与 FUN_6f0b02e0 七站簇 jumptable 臂语义⑥FUN_6f3b0620/6f3b0670 双助手与 0x6f1cb240 thunk 运行期到达⑦(b″)/(g) 运行期他机面维持＋跨轨勘正素材归其域窗＋第 96 轮移交①③④（player_index.rs 队色域/backdrop BlendAll 候选/档 4-5 架构）维持＝第 96/95/94/93/92/91/90/88/87/86/85/83/82/81 轮沿留现态维持。

### w44 第98轮（2026-12-14）＝RENDER-EV-98-C E-0223 RENDER-EV-97 定谳面消费窗：EV97 定谳面对 render/frameui 承载注记陈旧引用普查→backend.rs 承载差②单点改写（slot28 语义分域精注＋「EV95 沿留②」句退役→上游到达面定谳改写＝架构不可达维持被 EV97 负结论加固）＋套件锚不扩裁定＝零 REA job 零新 E-ID 零 War3.exe 启动/attach 零运行期探针 零视觉判读

- **任务与号位**：任务书 RENDER-EV-98-C（消费对象＝RENDER-EV-97 沿留移交清单，以 e0223.md 最新增补节现文为准，任务书不转抄防漂移）；开工对账＝任务书所引 d9f76caa 不在库、EV97 实落 `f3df0da1`（render 台账 R97）＝哈希漂移按现库现文执行（EV93 先例）；开工时序＝本窗开工早于 EV97 落库（台账末节现读 R96）→按任务书「等待或先做其他沿留面」转等待态（第 96 轮沿留清单逐项核＝本域可落注残余零），后台监视命中 EV97 落库（12:35 HEAD 前移 f3df0da1）后转消费＝台账末节现读 R97 顺延取号 R98 零撞号；**e0223 消费注记号位＝原取十一被并行窗 HUD-CONSOLEFIX（battle R329，TexCoord 轴序勘正）在途先占→让号改十二（先占保号配方，MENU-W29 先例）**；班中 HEAD 前移两笔 `e1675688`（R329 HUD-CONSOLEFIX-W，触 e0223/e0209/e0303/tr-battle/battle 台账＝其窗注记十一落库源头，零涉本窗触及件与 render 两共享档）与 `1074ca3c`（R330 OVL-FACE-FIX-W，CAM 域，零涉）＝验证基线随迁 1074ca3c（本窗套件读数在 R329 落码态上取得＝共存基线互证）；开工哈希核 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a` 一致。
- **消费面**：e0223 增补 EV97 事实①–⑧ 定谳面；R97 节沿留移交清单①–⑦逐项核＝①②④⑤取证面、③事件域窗、⑥运行期他机、⑦维持——全为取证/域外/运行期面零消费欠账→消费面＝定谳面对既有注记陈旧引用普查：frameui 系四件（HEAD 态）grep `沿留②|3D→NDC|EV95 沿留|血条|slot31|slot28` 命中仅 `backend.rs` L82 一句陈旧（frameui.rs L20/L320「架构沿留」句无矛盾且 deferral 指向 backend 头注＝零触碰核过；walk.rs 零命中；layout.rs L7 基链句与 EV97 RTTI 一致零涉）。
- **落注（注记级零行为；触及一件）**：`frameui/backend.rs` FramePipeline 头注承载差②＝①slot28 槽语义按类族局部化精注（三表基体 `FUN_6f0bc080`＝lerp 归一化 getter `(cur−min)/(max−min)` float10＋`CSimpleRegion` slot28=`FUN_6f0c0190` 双参非深度域＝EV97 事实②）；②「且 3D 血条上游 3D→NDC 调用站在 EV95 沿留②」句退役→上游到达面 EV97 定谳改写（四通道普查 39 站容器身份全表零站指向三深度施加体＝静态到达仅剩 CFrame 族 slot31 基体传播站 `0x6f09b8cb` 与 CGameWar3::slot3 十二槽广播站 `0x6f1c1ec2`＋GameState 0x80268 事件域注册帧桥＝事实③⑤⑥＋FDF 构造路径注入族〔CStatusBar slot60／`FUN_6f0ca1d0` 0.0153f 常量／CChatDialog slot55 偏好 float〕＝事实⑦＋运行期到达沿留＝事实①）＝架构不可达维持（EV97 负结论加固）。
- **机械锚裁定**：按需扩＝不扩＝EV97 面分派拓扑/槽语义辨析无新产品算术闭式（z 三链闭式已由 EV95 锚 `normal_2d_ui_z_invariant_and_modulate_fallback_e0223_ev95` 覆盖；slot28 lerp/slot31 passthrough 引擎侧本层不消费）。
- **验证**（定向；全量未跑〔多窗口令 2026-12-05〕）＝`cargo check -p war3 --lib --features render` EXIT=0（13.11s）＋rustfmt backend.rs --check 幂等 CLEAN＋行尾守恒（backend.rs w/lf 纯 LF CR=0 保持 391→400 行）＝零行为改动零既有锚改动零新锚。
- **登记面**：docs/evidence/e0223.md（消费注记十二盘面 CRLF 追加/blob LF BLOBFILE）＋台账本节（同形）＋docs/tracks/tr-render.md（前沿行第 98 轮置顶·第 97 轮降前序·行级守卫 ⓪当前前沿/第98轮/前序 97/96/95/94 各恰 1·CR=0 保持 13 行）＋触及一件 backend.rs＋任务记录新件 `.zcode/plans/render-ev98c-20261214.md`（LF）＝工作件留 `.local/render-ev98c/` 不入仓＝EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰＝他窗在途件（frameui.rs/walk.rs 他窗 TexCoord 行为改动、game_hud/terrain_overlay 系 CAM 域等）零触碰零卷入。
- **沿留移交（第 99 轮起）**＝EV97 移交清单①–⑦现态维持（①CGameWar3 12 槽填装方与 12 对象身份②CUnitTip::slot28 专有派发站③深度 float GameState 键名/写方〔归 e0231/e0242 事件域窗〕④FUN_6f17f870 变体 ABI＋FUN_6f02a2f0 键 0 偏好键名⑤0x6f0a9d19/FUN_6f0b02e0 jumptable 臂语义⑥FUN_6f3b0620/6f3b0670 双助手与 0x6f1cb240 thunk 运行期到达⑦(b″)/(g) 运行期他机＋跨轨勘正素材归其域窗＋第 96 轮移交①③④维持）＝第 97/96/95/94/93/92/91/90/88/87/86/85/83/82/81 轮沿留现态维持。

### w44 第99轮（2026-12-14）＝RENDER-EV-99 E-0223 EV97 沿留取证面收口取证窗：R97 沿留①CGameWar3 容器＝16 元引用计数槽（「12 槽」措辞勘正）＋填装体 FUN_6f1ca1e0 双段全闭（4CC 键 'ylp+' → 对象 → 槽写 + 槽序号写 + team map 写 + 双通道子对象）＋12 对象身份＝InstanceGenerator<CPlayerWar3> 实例生成器模板＋DAT_6fbe4238 单例定谳／②CUnitTip::slot28 专有派发站＝FUN_6f374e60 全形＋三通道负结论（7 站 [r+0x70] 直呼全甄别 + SIB/绝对间接零站）＋0x6f3b0780 孤儿体定谳／④FUN_6f17f870 三参 thiscall ABI 定谳（ECX 名/EDX 旗/栈 float 字号，无 float10 指针变体）＋三组偏好键名（FontHeights／ChatHistory／SelectionCircle+ScaleFactor）＋「键 0」销案／⑤三表 slot31/slot32 覆写面全闭＋FUN_6f0b02e0＝八站直线体（「七站簇 jumptable」措辞勘正）＝REA ev99-a/b 两 job 26 调用零 isError＋零桥探针 72/72 双跑同哈希 零 crates 零 War3.exe 启动/attach 零运行期探针 零视觉判读

- **任务与号位**：任务书 RENDER-EV-99''（接替死窗·纯取证零码；前身 sess_b4c9e163 与接替 sess_8e18806e 双死窗确认）；开工实读台账末节＝第 98 轮（RENDER-EV-98-C）一致零撞号→认领**第 99 轮**；开工 HEAD `3f110ee0`（OVL-FP-SWITCH-W'' battle R334），fetch 后无新远端提交；动前 Python hashlib 核 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a` 一致；哨兵 clean；job 前缀甄别＝`ev56`（MENU-EV41）已占、`ev57`（OVL-FP 系）已落库、`ev58`/`ev59` 他窗在途→本窗取 **`ev99`**（与窗号一致且零占用）；行尾口径实测＝`e0223`/台账 `i/lf w/crlf`（blob 纯 LF：876/1838 行）、`tr-render` `i/lf w/lf`（14 行 CR=0）。
- **死窗残留审计**：`.local/render-ev99/` 六脚本（14:04–14:12：`scout.py`/`scout_item5.py`/`recon.py`/`check_lib.py`/`inspect_ev55.py`/`check_ev55d_and_vts.py`）目标地址簇＝`6f17f870/6f02a2f0/6f0a9d19/6f0b02e0/6f09ce30/6f09b8b0`＝**R98 沿留④⑤精确相符→消费其侦察方向零重取**；无 job/raw/summary 残留可继承。`evidence/` 未跟踪仅 `probe_cam_edge_ev_static.py`（CAM-EDGE-EV 域）＝零触碰存证。
- **查库先行（命中即引零重证）**：`e0096` L20/L21（`FUN_6f17f870` 缓存键字体创建链）＋`e0224` L26（键 `%s-%d-%f` 全环节）＋`e0236` L23/L31/L35（惰性注册表填充侧／SetFont／`FUN_6f099ac0` 旗标重映射＋callers 恰二）＋`e0334` L43/L329（dl 位重映射／偏好 0x4e→ChatFonts 四支）＋`e0223` EV95 事实②③／EV97 事实①–④（`FUN_6f09b8b0`／`FUN_6f3b06a0`/`FUN_6f3b0700`）＋`e0209` L371 沿留③（`DAT_6fbe4238` 对象身份＝本窗闭合）＋`e0340` L329（六空引用死码候选族∼`0x6f3b0780` 同形）。
- **取证面（REA ev99-a/b 两 job 26 调用零 isError；零桥探针 72/72）**：〔①〕**CGameWar3 容器＝16 元引用计数槽**（R97「12 槽」措辞勘正）：ctor `FUN_6f1bab90` 站 `0x6f1bac31` `push dtor 0x6f1bb990 / ctor 0x6f1be750 / 0x10 / 4`＋`lea [esi+0x58]`＋`call 0x6f771ab4`＋`[+0x54]=0x10`；元素 ctor＝`mov [ecx],0`、元素 dtor＝引用计数释放（`dec [ecx+4]`→`jmp [eax]`），与 `0x6f1bb9a0`/`0x6f1bb9b0` 同族三胞胎；**12 是有效玩家槽、16 是容量**——三广播体（slot0 `0x6f1c0629`／slot1 `0x6f1c1d90`／slot3 `0x6f1c1ecc`）循环界恒 `cmp esi,0xc`，销毁面 `FUN_6f1bd5f0` 按 `[+0x54]`(16) 全清，通用遍历器 `FUN_6f1c21f0` 界＝`(param3==0)?0xc:0x10` 按 caller 门二选一；读取器 `FUN_6f1c3330`＝`[ecx+eax*4+0x58] ret 4`（邻体 `FUN_6f1c3340`＝另一容器 `[[ecx+8]+eax*4]`，勿混）；**填装体 `FUN_6f1ca1e0` 双段**（CGameWar3.cpp 行 0x25b 分配 0x64／行 0x25e 分配 0x8c）：第一段 `FUN_6f248010`（4CC getter `mov eax,0x2b706c79;ret`＝`'ylp+'`）→`[0x6fbb82bc]` 四字建键→`FUN_6f17a710` HASHKEY_4CC 哈希→`[edx+0x30]` 掩码命中→逐元素 `[edx+4]==ebx && [edx+0x18]==eax` 核→`[edx+0x70]`→`FUN_6f038b20`/`FUN_6f1012b0` 取第 1 项→`[eax+0x54]`→写槽（引用计数 +1）→`vt+0x78`→`FUN_6f24d110(this,i)`→`[[esi]+0x34][+0x1ac]=i`；第二段逐槽 `FUN_6f24d110`→`[player+0x264]=i`（槽序号写站 `0x6f1ca4cf`）→`i<0xc` 时 `FUN_6f1bf6b0(this,0,i)`（team map 写体，体内 `[+0x278]` 槽号＋`FUN_6f1c9ae0`；E8 恰 1 站）→`FUN_6f23de10(player)`→`FUN_6f209b80(sub,0,i)`＋`(sub,1,i)` 双通道；callers＝`{0x6f1c60a0, 0x6f2813ee∈FUN_6f281330, 0x6f2830b9∈FUN_6f282fc0, 0x6f2c3266∈FUN_6f2c3160}`＝REA≡E8 1:1。**12 对象身份**＝`.data 0x6f9716e0→COL 0x6fa7818c→TD+8=` **`.?AV?$InstanceGenerator@VCPlayerWar3@@@@`**（实例生成器模板非裸工厂）；CRT init `0x6f007846 c7 05 e447be6f e416976f` 写 `[0x6fbe47e4]=0x6f9716e4`；getter `FUN_6f248680`＝`mov eax,0x6fbe47e4;ret`；generator ctor `FUN_6f237150` 分配 0x338；CPlayerWar3 主表 `0x6f9716f4` RTTI `.?AVCPlayerWar3@@`、slot31 `+0x7c=FUN_6f245270`（dump 格式 `"Player %2d %-18s\tRace %s\tStartLoc %2d\n"` @`0x6f972c60`＋空名兜底 `"<Unused>"` @`0x6f972c54`），两构造点 `0x6f2467b1`／`0x6f247bd8` 同形（generator 取→`FUN_6f04d150` 分配→ctor）。**`DAT_6fbe4238`＝CGameWar3 单例指针定谳**（`e0209` 沿留③收口）：`.text` 200+ 读站、写站恰 4 `{0x6f027ac8∈FUN_6f027960, 0x6f1c5c4f∈FUN_6f1c5bb0, 0x6f2321e7∈FUN_6f2321d0, 0x6f2344d8∈FUN_6f234420}`（末者同 CGameWar3 ctor E8 caller `0x6f2344b8` 所在体）。〔②〕**CUnitTip::slot28 专有派发站＝`FUN_6f374e60`**：单例 `DAT_6fbe6524` `.text` 恰 4 站（`0x6f373538` 清零＋存取器内三站 `0x6f3746e9/73a/785`）；存取器 `FUN_6f3746c0`＝alloc 0x150（tag `CPreselectUI.cpp` @`0x6f98e098` 行 0xdd）→`FUN_6f384ed0`（CUnitTip ctor，`push [esi+0x428]`）→写全局→`[+0x94]`/`[+0x84]` 变体门→`vt+0x64`/`vt+0x68`；callers＝`{0x6f374c00, 0x6f374e60, 0x6f377fd0}`＝REA≡E8 1:1；CUnitTip vt `0x6f9949a0`（RTTI `.?AVCUnitTip@@`）slot27 `+0x6c=FUN_6f3bc9f0`（`[+0x14c]` fnptr 门→`jmp 0x6f3adae0`）、slot28 `+0x70=FUN_6f3b0700`（`[+0x128]`→`FUN_6f0c3580` 五子区域批量＋`[+0x12c]/[+0x130]/[+0x134]` 三直属各 `or [+0x7c],2` 后 `call [eax+0x28]` 站 `0x6f3b0737/751/76c`，`ret 4`）；**三通道负结论**：①全 `.text` `mov reg,[reg+0x70]`→`call/jmp reg` 恰 7 站 `{0x6f0bc0f2(FUN_6f0bc0c0 自呼), 0x6f14b776(回调域 fnptr), 0x6f7c742a/0x6f7d4d0a(编解码 [[ecx+0x210]+0x70]), 0x6f88693b(数组分派 [0x6fa69048]), 0x6f0c08e9/08f0(字段读后 call [eax+0x2c])}`＝零站指向 CUnitTip；②全 `.text` `FF 54/64 disp8`＋`FF 90-97 disp32` 对 0x70/0x7c＝**零站**；③`procedure_callers(0x6f374e60)=[0x6f6376f0]` 唯一（`FUN_6f6376f0`：`cmp [ebp+8],0`→`[+0x50]` 缓存空则 `FUN_6f374560` 建→`call FUN_6f374e60(this,param2)`）；`FUN_6f374e60` 体内取单例＋`FUN_6f3746c0` 兜底＋`FUN_6f374c00`（`[0x6fbe6560]` 目标核＋`EAX&0x7fffffff` 索引＋`[0x6fbe40a8]` 双表 `-2` 门）判目标，并含 **`("SelectionCircle","ScaleFactor")`** 双键偏好读（站 `0x6f375038 ba78dc986f`／`0x6f37503d b92495986f`）→`FUN_6f02a2f0`→乘 `FUN_6f3260b0` 标量·常量 `[0x6f98da8c]`→`FUN_6f0bd960` 写尺寸→`vt+0x74`/`vt+0x78` 双派发→`[+0x90]=1`+`vt+0x68` 显示。**`0x6f3b0780` 孤儿体**：`8b8134010000 85c0 7404 83487c02 c3`＝`if([this+0x134]) [that+0x7c]|=2; ret`（无参 ret）＝`FUN_6f3b06a0` `[+0x134]` 单支提取版；Ghidra `not_in_procedure`、零 E8/E9、零 dword＝静态孤儿（`e0340` L329 死码候选族同形）。上游 Update 链：`CPreselectUI::Update＝FUN_6f377fd0`→`FUN_6f358cf0`（`FUN_6f34f3a0` 本机玩家→双 `0x7f800000` 出参初值→`FUN_6f34da20`→`FUN_6f037810` 门→`FUN_6f359220` 3D→2D→双出口）＋`FUN_6f3746c0`＋`vt+0x18/0x1c` 宽高＋区间 clamp＋`FUN_6f0bd830`/`FUN_6f0bd630`/`vt+0x68`。〔④〕**`FUN_6f17f870` 三参 thiscall ABI 定谳**：ECX＝名（`push esi` 进 `%s`）、EDX＝旗（`push ebx` 进 `%d`）、栈首参 `[ebp+8]`＝字号 float（`movss xmm0`→`FUN_6f78a260`÷`0.6f`→`movss xmm1,[0x6f950d8c]=1.0f`＋`comiss/ja` clamp→`cvtps2pd` 进 `%f`）、`ret 4`＝**无 float10 返回、无隐藏指针返回**，`FUN_6f099ac0` 的 EDX 亦旗标（`test dl,1→cmovne 1`／`test dl,2→or 2` 余位丢）非指针＝R97 沿留④前半收口；键 `"%s-%d-%f"`@`0x6f9645fc` 经 `FUN_6f1205d4(buf,0x114,fmt,名,旗,size)`→注册表 `0x6fbe3d44` 查 `FUN_6f17f2d0`→miss `FUN_6f120694` 哈希→`FUN_6f17eee0` 插（`[+8]=hash`/`[+0x1c]=FUN_6f120688` intern，`stpl.h`@`0x6f9518fc`）→`FUN_6f0cebd0(size,flags)` 建→失败 `FUN_6f17fe40` 摘返 0→成功 `FUN_6f04f1c0(node,"HTEXTFONT"@0x6f964608)`；`FUN_6f78a260 fld;fdiv [0x6f97b498=0.6f];ret 4`、邻体除 `[0x6f97b49c=0.8f]`（`0x3f19999a`/`0x3f4ccccd`）；`FUN_6f09ce60` SetFont＝释旧`[+0x30]`（`FUN_6f04f1a0`）→`FUN_6f099ac0`→写→`call [vt+0x7c]`，`ret 0xc`；`FUN_6f09ce30` SetZ＝释旧→`FUN_6f04f200` 取引用→写→`call [vt+0x7c]`，`ret 4`；**`FUN_6f02a2f0` 键名面**：ECX 节名/EDX 键名/栈缺省 float/`ret 4`，`mov ecx,0xd`→`FUN_6f04efb0(0xd)`（偏好槽 0xd）→`FUN_6f021fb0` 管理器→`[+4]/[+8]` 双非空门→`FUN_6f022250(节,键)` 存在判→命中 `FUN_6f022010`；miss→`FUN_6f18b1a0`/`FUN_6f18b030` 双路→全 miss 返栈缺省；**三组键已定名**＝`"FontHeights"`@`0x6f97b4b8`（`[0x6fb68fb8]` 指向，96 站字号链族）／`"ChatHistory"`@`0x6f98fa24`（CChatDialog slot55 `0x6f393e68`）／`("SelectionCircle"@0x6f989524,"ScaleFactor"@0x6f98dc78)`（`FUN_6f374e60` 选圈尺寸链）＝**「键 0」销案**（`FUN_6f02a2f0` 首参是 ECX 节名指针非键号；R97 所记「键 0」系调用点在栈上只显式传一参、第三参缺省 float 由 `fstp` 预置的读法）。〔⑤〕**三表 slot31/slot32 覆写面全闭**：`FUN_6f0a9d10` `.rdata` 恰 3 站逐站 COL→TD 解出 `{0x6f95b0cc→vft 0x6f95b050 slot31 .?AVCTextFrame@@}`／`{0x6f95ba58→vft 0x6f95b9dc slot31 .?AVCListBoxItem@@}`／`{0x6f97a038→vft 0x6f979fbc slot31 .?AVCTimerTextFrame@@}`，E8/E9＝零（纯虚派发），体＝`FUN_6f09b8b0(param)`＋`FUN_6f0bd630(this+0xb4,0)`；`FUN_6f0a9d30` 同三表 slot32（`+0x80`），体＝`FUN_6f09b8e0`＋`FUN_6f0bd630`；**`FUN_6f0b02e0` 定谳＝1 basic block/112B 八站直线体**（对 `[edi+0x254..0x270]` 八帧逐帧 `push esi; mov ecx,[edi+off]; call FUN_6f09ce30`，站 `0x6f0b02f1/02fd/0309/0315/0321/032d/0339/0345`，`ret 4`＝SetZ 值广播八内建文字帧），E8/E9 零＋dword 零＝静态孤儿；**R97「七站簇 jumptable 臂」措辞勘正**——`0x6f0aa9fc` 归 `FUN_6f0aa8f0`（Ghidra jumptable 折叠伪影），本体八站直线。〔⑤join〕事件域（归 `e0231`/`e0242`，零触碰）：`CIntegerEventReg` vt `0x6f973608` slot31＝`FUN_6f25bd30`＝`mov eax,0x6fb68dd8;ret`；`CIntegerGameStateEventReg` vt `0x6f973d84` slot31＝`FUN_6f25bd40`＝`[+0x40]`→`FUN_6f1c3200`→`FUN_6f2676f0`；`FUN_6f25ed00`＝`cmp [evt+8],0x80268` 滤键→`vt+0x7c`→`FUN_6f039860`→`vt+0x78(value)`；`FUN_6f25c6f0`＝订阅构造（`[+0x34]=param3+0x80101`＋`FUN_6f039880(&p2,-1,0x80268,this,0)`）。`COccupUI` slot28 广播容器 `DAT_6fbe6ddc`/计数 `DAT_6fbe6dd8` `.text` 恰 8 站全谱 `{0x6f391551/15ff/1639=析构带 FUN_6f391530→FUN_6f677e80→FUN_6f3ad9e0, 0x6f3991c6=注册 FUN_6f3990c0(FUN_6f3a85d0 扩容+arr[count++]=obj), 0x6f3a7f8f=注销 FUN_6f3a7d10(线性查+尾项前移), 0x6f3ac2a1=广播 FUN_6f3ac290(for i<count: obj->vt+0x70() 站 0x6f3ac2ac), 0x6f3b3903=按 [+0x124] 查, 0x6f947e31=静态析构}`＋RTTI `.PAVCOccupUI@@`@`0x6fb8df40`（与 CUnitTip slot28 无关）。进度条族 slot28 自呼 `FUN_6f0bc0c0`＝`[+0x124]!=0 && [+0x134]!=0` 门→`[[this]+0x70]` 调用（站 `0x6f0bc0f2/0x6f0bc0fc`，**唯一 [reg+0x70] 槽自呼站**）→`FUN_6f0c0ef0([+0x134], &{0,1.0f})`→`[+0x124]=0`，callers `{0x6f332270, 0x6f3a4540, 0x6f3a49c0}`＝REA 1:1。
- **验证**（纯取证；全量未跑〔多窗口令 2026-12-05〕）＝REA `ev99-a`/`ev99-b` 两 job 共 26 调用零 `isError`（热桥 driver 36660 队列零插队；`ev99-b` 首跑把 `0x6f3b0780` 送 batch_decompile 得 1 笔 `invalid_request`〔Ghidra 未划函数〕→ 弃用未入库，改 `resolve_containing_procedure`〔`found=false/not_in_procedure`〕＋`read_bytes` 直读 16B 重跑，入库件零 error）＋零桥探针 `probe_render_ev99.py` **72/72 PASS** `--write`/`--check` 双跑同哈希 `5a7bca05117686b2a3a0062c85439550afc07bf55dc100b6c6d0c05488e91c51`（首跑 2 红全探针自身钉值：A18 期望 2 站实为恰 1 站、C2 已解出 RTTI 三元组被再 `[0]` 取首字符）＝零 crates 零行为改动。
- **登记面**：`docs/evidence/e0223.md`（增补节 2026-12-14 RENDER-EV-99＝事实①–⑤＋raw 两件哈希表＋沿留移交；盘面 CRLF 追加/blob LF BLOBFILE）＋台账本节（同形）＋`docs/tracks/tr-render.md`（前沿行第 99 轮置顶·第 98 轮降前序·行级守卫 ⓪当前前沿/第99轮/前序 98/97/96 各恰 1·CR=0 保持 14 行）＋`evidence/{jobs/ev99-a-b 两件,raw/ 两件,parsers/probe_render_ev99.py,summaries/render-ev99.txt}`＋`.zcode/plans/render-ev99c-20261214.md`（任务记录新件 LF）＝侦察/构造脚本留 `.local/render-ev99c/` 不入仓＝`EVIDENCE.md`/`TRACKS.md` 索引 token 归收班窗零触碰＝他窗在途件（`cam-edge-ev2`/`hud-present-ev` 任务记录＋ev59 系 job/raw 四件＋`probe_e0333m_hud_present_ev.py`＋`logo.png`）零触碰零卷入。
- **沿留移交（第 100 轮起）**＝①`FUN_6f17a710` 4CC 哈希键源 `[0x6fbb82bc]`（`'ylp+'`）业务对象名归对象数据域窗②`FUN_6f038b20`/`FUN_6f1012b0` 取值链（`[edx+0x70]` 记录槽→第 1 项）体级按需③`FUN_6f1bf6b0` team map 写体（`[+0x278]` 槽号＋`FUN_6f1c9ae0`）体级按需④`FUN_6f374e60` 内 `FUN_6f3260b0` 对象尺度与常量 `[0x6f98da8c]` 语义按需⑤`FUN_6f358cf0` 3D→2D 双出口与 `FUN_6f359220` 体级按需（世界血条/选圈呈现接线前置）⑥`FUN_6f0bd960`/`FUN_6f0bd7c0`/`FUN_6f0bd830` 三锚 setter 族差异按需⑦事件域 join 归 `e0231`/`e0242` 域窗⑧`COccupUI` 容器八站全谱已闭但 `vt+0x70` 各元素实现体归其族窗⑨(b″)/(g) 运行期他机面维持＋跨轨勘正素材归其域窗＋第 96/97/98 轮移交其余项维持。；**销案注记（battle 台账 R354·OBJDATA-EV 对账核转窗，2026-12-14）**＝本行①②两项销案＝`0x2b706c79`＝库内 `'+ply'`（BE 读序惯形；`'ylp+'` 为 LE 字节序写法）＝Agile 类型注册表玩家类型 tag（父 `'+w3a'`、factory `0x6fbe47e4`＝`InstanceGenerator<CPlayerWar3>`；域归属＝E-0239／E-0278 Agile 类型注册表域，非对象数据域）；`[0x6fbb82bc]`＝UAGILE_DATA 指针槽（E-0250 事实Z 239＝读 237／写 2）、`FUN_6f038b20`＝＋agl 栈上下文构造体（E-0319 增补⑤）、`FUN_6f1012b0`＝借出原语（E-0278 L5）、`FUN_6f17a710`＝HASHKEY_4CC::Hash（E-0257 增补七）＝在库全有承载零重证；机械对拍与勘误候选七条（对 E-0223 RENDER-EV-99 事实①散文：K1「全局四字建查键」／K2「取第 1 项」／K3 读序／K4 域归属／K5「双通道」为子集／K6 callers 函数级 4·站级 5／K7 派生门补全＝原文不回改，归 e0223 归属域窗复核）登记于 `docs/evidence/e0340.md` 增补三十＋摘要 `evidence/summaries/objdata-ev-reconcile-20261214.txt`；本行其余沿留项现态维持
### w44 第100轮（2026-12-14）＝RENDER-W-100 E-0223 RENDER-EV-99 定谳面消费窗：EV99 事实①–⑤消费＝陈旧引用普查（render/frameui/font/healthbar/team_colors 五域 EV99 符号族 grep）→可落码面＝font 缓存键 ABI 模型修正（EV99 事实④：%d=EDX 旗标原样透传/%f=key_size_field=min(f32(÷0.6f),1.0)/创建实参=变换值+create_flag_map=flag&3）＋CreationStep 站序勘正（raw 线性序查在前）＋注记级对齐五件（backend.rs 承载差② EV99 段/face_load FUN_6f02a2f0 体面三处/screen_root_chain FUN_6f0b02e0 八站直线/healthbar SCALE_COEFF 值面 0.0005f+广播锚/player_index 容器口径）＝零 REA job 零新 E-ID 零 War3.exe 启动/attach 零运行期探针 零视觉判读；全量未跑〔多窗口令 2026-12-05〕

- **任务与号位**：任务书 RENDER-W-100（消费对象＝RENDER-EV-99〔`f39d683b`〕增补节事实①–⑤定谳面，消费先例＝RENDER-EV-98-C `6491fc93` 单点改写式＋RENDER-EV-96-C 注记级模式）；开工实读台账末节与 tr-render 前沿行均＝第 99 轮（RENDER-EV-99）一致零撞号→认领**第 100 轮**；开工 HEAD `29428689`（CAM-EDGE-EV2 battle R339），班中 HEAD 前移五笔＝effb4056（MENU-EV42 菜单 R246）＋468ad80e（HUD-PRESENT-W battle R340）＋7b976f2a（HUD-EMIT-W battle R342）＋7ef9a69f（CAM-EDGE-W battle R341）依次核账零涉本窗触及件与三共享档（其提交注记互认本窗 RENDER-W-100 在途＝零卷入）；动前 Python hashlib 核 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a` 一致；哨兵 clean；消费注记号位＝e0223 现读最大十二→本窗取**十三**零撞号；行尾口径实测＝e0223/台账 `i/lf w/crlf`（blob 纯 LF）、tr-render `i/lf w/lf`（13 行 CR=0）；班中 game_client bin 破编译两次＝他窗 windowed.rs/first_frame.rs 在途中间态（轮询自愈，不代修登记）。
- **查库先行（命中即引零重证）**：EV99 raw 两件（sha256 `47beda63…c3aa6`/`4b60ff9b…e359`）＋摘要 `5a7bca05…91c51`＋e0096 L20/L21＋e0224 L26/L133＋e0236 L23/L31/L32＋e0334 L322/L365＋e0264 增补五/增补②＝零 REA job。
- **落码（触及十件）**：〔模型修正〕`font.rs` 头注 `%d` 收口句＋EV99 ④ 锚常量 {CACHE_KEY_FORMAT_VA 0x6f9645fc／FN_KEY_SIZE_DIV_06 0x6f78a260／FN_KEY_SIZE_DIV_08 0x6f78a270／KEY_SIZE_DIVISOR 0.6（0x3f19999a）／KEY_SIZE_DIVISOR_ADDR 0x6f97b498／KEY_SIZE_CLAMP_ADDR 0x6f950d8c／KEY_SIZE_CLAMP_MAX 1.0／FONT_CACHE_REGISTRY_ADDR 0x6fbe3d44／HTEXTFONT_TAG_VA 0x6f964608}＋`key_size_field`/`create_flag_map`＋`cache_key(name,flag,size_fraction)`/`creation_chain(name,flag,size_fraction)`/CreationChain{scale=变换值/create_flags}＋CreationStep 站序勘正；`font/chain.rs` resolve(name,flag,size_fraction)＋FontCacheEntry{size=旗标原值/scale=变换值/create_flags}；〔注记级〕backend.rs（承载差② EV99 精化段）/face_load.rs（FUN_6f02a2f0 体面三处退役）/screen_root_chain.rs（FUN_6f0b02e0 八站直线注记）/healthbar.rs（SCALE_COEFF=0.0005f 常量＋FN_SLOT28_BROADCAST 0x6f3ac290＋SLOT28_BROADCAST_SITE 0x6f3ac2ac）/player_index.rs（容器口径互证）。
- **验证（定向）**＝cargo check -p war3 --lib --features render EXIT=0（7.35s）＋font_chain_e0236 20/20（15 既有零回归＋EV99 ④ 5 新＝锚常量对合/键式 ÷0.6 钳＋旗标透传含负值/创建旗标映射/创建链站序＋变换值/条目承载；期望值＝证据式独立推导非实现输出）＋font_e0105 5/5＋lib cache_key 1/1＋同域 frameui_e0216 6/6＋frameui_slotquad_e0222 2/2＋frameui_texture_e0223 9/9＋render_direct_e0216 24/24（EV95 z 锚零回归）＋render_team_color_e0279 25/25＋worldrender_hpbar_w_e0264 10/10＋menu_font_chain_e0334 8/8＋rustfmt 十件 --check CLEAN（两测试件首跑 FMT-DIFF＝导入序/断行归一后复跑）＋行尾守恒（六 CRLF 四 LF 各保原形）。
- **登记面**：docs/evidence/e0223.md（消费注记十三盘面 CRLF 追加/blob LF BLOBFILE）＋台账本节（同形）＋docs/tracks/tr-render.md（前沿行第 100 轮置顶·第 99 轮降前序·行级守卫 ⓪当前前沿/第100轮/前序 99/98/97 各恰 1·CR=0 保持 13 行）＋触及十件＋任务记录新件 `.zcode/plans/render-w100-20261214.md`（LF·验证结果实际输出回填）＝构造/机械对拍脚本留 `.local/render-w100/` 不入仓＝EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰＝他窗在途件（windowed.rs/first_frame.rs/session_hud.rs＝HUD 系窗、battle 台账、logo.png）零触碰零卷入。
- **沿留移交（第 101 轮起）**＝EV99 增补节沿留①–⑨现态维持（①'ylp+' 键源归对象数据域窗②③取值链/team map 体级按需④FUN_6f3260b0/常量语义按需⑤FUN_6f358cf0 3D→2D 体级按需（世界血条/选圈呈现接线前置）⑥三锚 setter 族差异按需⑦事件域归 e0231/e0242 域窗⑧COccupUI 元素体归其族窗⑨(b″)/(g) 运行期他机维持）＋本窗新增微项＝`FUN_6f78a270`（÷0.8f 邻体）消费面未定位仅锚／`SCALE_COEFF_VA` 语义命名沿留 §E⑦ 维持（值面 0.0005f 已互证）／`FUN_6f09ce30`「SetZ」名面差异裁决归字体线域窗／E-0096 未决②收口登记笔待字体线域窗回写其档＝第 99/98/96/95/94/93/92/91/90/88/87/86/85/83/82/81 轮沿留现态维持。；**销案注记（battle 台账 R354·OBJDATA-EV 对账核转窗，2026-12-14）**＝本行所照录「`'ylp+'` 键源归对象数据域窗／取值链体级按需」两项销案＝`'+ply'`＝Agile 类型注册表玩家类型 tag（详见第 99 轮节同号销案注记＋`docs/evidence/e0340.md` 增补三十）；本行其余沿留项现态维持

### w44 第101轮（2026-12-14）＝FONT-EV RENDER-W-100 移交欠账清偿窗（字体线域）：R100 沿留「归字体线域窗」四件全闭＝①E-0096 未决②键实参来源收口登记（e0096 增补注记）＋②E-0224 L26 键段旧读勘正笔（翻正注记原文不回改）＋③FUN_6f78a270（÷0.8f 邻体）消费面定谳＝CTextFrame 自适应高核 FUN_6f17fcd0 唯一站 0x6f17fcf8（REA ev64 三 job＋零桥普查双通道）＋④FUN_6f09ce30 名面裁决＝SetFontHandle（EV99「SetZ」命名事故翻正，e0236 裁定注记）

- **任务与号位**：任务书 FONT-EV（清偿对象＝RENDER-W-100 `f32caa4b` 第 100 轮沿留移交清单「归字体线域窗」四件）；开工 fetch 后 HEAD `a098532c`（HUD-TIP-EV battle R347，比任务书快照 f32caa4b 新三笔＝b0b2b7e8 R346＋a098532c R347 班中正常前移逐笔核账零涉本窗触及件）；render 台账末节现读＝第 100 轮（RENDER-W-100）一致零撞号→认领**第 101 轮**；动前核 War3.exe `487622df…5e0f2`/Game.dll `e04d1716…0c3a` 一致；行尾口径实测＝e0224/台账 `i/lf w/crlf`、e0236 `i/lf w/lf`、e0096 `i/-text`（1 真实 NUL 字节事故＝本窗修复登记）；他窗在途件（HUD-PRESENT-W2 域 M 件＋logo.png）零触碰；tr-render 前沿行未动＝任务书共享档清单不含（归登记窗）。
- **查库先行（命中即引零重证）**：e0223 消费注记十三 L914/943/948/949（`FUN_6f78a270` 仅锚＋「E-0096 未决②收口登记笔与 E-0224 勘正笔归字体线域窗回写其档／`FUN_6f09ce30` SetZ 名面裁决归字体线域窗」移交句）＋e0096 L20/L21/L54/L65（`FUN_6f17f870` 链/未决②原目/E-0128 收口）＋e0224 L26（键段旧读）＋e0236 事实②（+0x30 槽语义/vt+0x7c 通知）＋e0315 事实① L18/L19（CTextFrame GetWidth/GetHeight UI 域转换语义＝面③语义面在档）＋e0334 L43/L45（同八帧 `+0x30`＝柄旁证）＝面①②④零重证纯登记；面③语义面 e0315 在库命中、站址级空洞（0x6f17fce5/0x6f17fcf8 两站＋FUN_6f17fcd0 体）才投 ev64。
- **取证面（REA ev64-a/b/c 三 job 17 调用零 isError＝3 open_binary＋8 resolve_containing_procedure＋2 procedure_callers＋2 procedure_info＋1 batch_decompile；共享热桥 driver 41180 队列零插队；raw 三件 sha256 `2d676c27…41ea4`/`3425f1aa…64f8d`/`94504ba6…9b7a`；零桥探针 `evidence/parsers/probe_e0096_6f78a270_ev64.py` 27/27 `--write`/`--check` 双跑同哈希 `42f39e0d…667078`〔首跑 1 红全探针自身钉值＝FUN_6f0c0500 无帧设置序言 `568bf1` 非 `558bec`；班中自建普查脚本一次 `unpack_from(sec_tbl)` 误读节名八字节＝扫错区域假零，a260 已知站命中自证锚当场抓出修齐＝自检红先核自己钉值先例再证〕）＝〔面③定谳〕`FUN_6f78a260`/`FUN_6f78a270`＝相邻 16B 单 float 除数体（字节全形钉 `558becd94508d835{98,9c}b4976f5dc20400`；除数 [0x6f97b498]=0.6f/[0x6f97b49c]=0.8f）；`FUN_6f78a270` 消费面＝**FUN_6f17fcd0 唯一 E8 站 0x6f17fcf8**（零桥 .text 全谱 E8/E9 字节普查恰 1＋REA procedure_callers=[FUN_6f17fcd0] 双通道一致）；`FUN_6f78a260`＝双消费域两站 {0x6f17f89a∈FUN_6f17f870（键域 key_size_field）/0x6f17fce5∈FUN_6f17fcd0（CTextFrame 域）}；`FUN_6f17fcd0`＝147B [0x6f17fcd0,0x6f17fd62) thiscall `ret 0x10`（四栈参＋EDX 寄存参＝Ghidra 寄存器实参伪影再证，先例 e0236 事实③④），体形＝(p1÷0.6f 站 0x6f17fce5, p2÷0.8f 站 0x6f17fcf8)→`FUN_6f17e9c0(this=[ebp+0x14])`→`FUN_6f0cf130(this=[this+0x20],edx,÷0.6f,÷0.8f,[ebp+0x10])`→`FUN_6f78a2d0(0,st0)` 域回乘→返回（x87）；语义＝CTextFrame 自适应高计数核（e0315 事实① 在档互证）；直接 caller 恰 3 站＝{0x6f0a9829∈FUN_6f0a9770 257B＝GetHeight 覆写体〔e0315〕/0x6f0b47bf∈FUN_6f0b4770 133B/0x6f0c055d∈FUN_6f0c0500 121B〔ev64-c〕}；全镜像 dword 普查双零＝纯直调无表引用。
- **登记面**：docs/evidence/e0096.md（增补注记＝未决②键实参来源收口＋面③补录＋NUL 字节修复登记；blob 自 HEAD 构造含 NUL→文本 `\x00` 修复）＋docs/evidence/e0224.md（勘正注记 L26 旧读翻正）＋docs/evidence/e0236.md（裁定注记 SetZ→SetFontHandle）＋台账本节＋evidence/{jobs/ev64-a-6f78a270-consume.json, jobs/ev64-b-6f17fcd0-body.json, jobs/ev64-c-6f17fcd0-callers.json, raw×3, parsers/probe_e0096_6f78a270_ev64.py, summaries/e0096-6f78a270-ev64.txt}＋任务记录 `.zcode/plans/font-ev-20261214.md`＝EVIDENCE.md/TRACKS.md/tr-render 索引 token 归登记窗零触碰＝他窗在途件零触碰零卷入。
- **沿留移交（第 102 轮起）**＝R100 沿留清单「归字体线域窗」四件全闭销案；余项现态维持（'ylp+' 键源归对象数据域窗／取值链/team map 体级按需／FUN_6f3260b0 常量语义按需／FUN_6f358cf0 3D→2D 体级按需／SCALE_COEFF_VA 语义命名沿留维持／事件域归 e0231/e0242 域窗／COccupUI 元素体归其族窗／运行期他机维持）＋本窗新微项（低优按需）＝FUN_6f0b4770/FUN_6f0c0500 两容器体级（`FUN_6f17fcd0` 直接 caller 另两宿主 133B/121B 消费语境未逐体）＋`FUN_6f78a2d0` 选择子语义（`FUN_6f17fcd0` 尾乘站 0x6f17fd53 第一实参 0 的槽位选择＝e0313k「os→UI 缩放核」域，归 e0315 域窗）＝第 100/99/98/97/96/95/94/93/92/91/90/88/87/86/85/83/82/81 轮沿留现态维持。；**销案注记（battle 台账 R354·OBJDATA-EV 对账核转窗，2026-12-14）**＝本行所照录「`'ylp+'` 键源归对象数据域窗／取值链体级按需」两项销案＝`'+ply'`＝Agile 类型注册表玩家类型 tag（详见第 99 轮节同号销案注记＋`docs/evidence/e0340.md` 增补三十）；本行其余沿留项现态维持
- **R102 沿留④闭合追记**（2026-12-15 无限开发循环第二十轮·零桥两容器消费语境）＝`FUN_6f0b4770`＝CTextFrame 文本行数计算体（0x6f17fcd0 消费·行数上限钳 esi≤1/dec＋常量池 0x6f950d90）＋`FUN_6f0c0500`＝缓存自适应高计算体（[+0xa8] 缓存回写·无帧 thiscall 568bf1 形）＝0x6f17fcd0 双消费宿主闭合（行数侧＋缓存侧）；反汇编全文 .local/round1/ 留盘不入仓。
- **R102 沿留④⑤闭合追记**（2026-12-15 无限开发循环第二十六轮·零桥）＝`FUN_6f3260b0` 8 条微 getter（0x6f327020 取对象→null 兜底 fld1→[eax+0x54] 对象尺度槽·R99 沿留⑤闭合）＋常量 [0x6f98da8c]=0.0005f 复钉（位型 0x3a03126f＝SCALE_COEFF_VA 同址·选圈尺寸缩放系数链闭合）＝e0223 增补 EV56（BLOBFILE）＝反汇编 .local/round1/disasm_3260b0.txt 留盘。
- **R373 沿留⑤前段闭合追记**（2026-12-15 无限开发循环第二十七轮·零桥）＝`FUN_6f358cf0` 前段定谳（SEH＋双 +inf 出参初值 `[ebx]/[ebx+4]=0x7f800000`＋`[ebp+8]` 门＋`0x6f34f3a0` CGameUI getter＋`0x6f037350` 查表门＋`[eax+0xc]==0x2b61676c`（'lga+'·R335 tag 互证）＋`[edx+0x20]` 三门链）＝e0223 增补 EV57（BLOBFILE）＝尾段 0x6f359220 调用链体级续沿留（108 行全形 .local/round1/ 留盘）。
- **R374 沿留⑤尾段判读追记**（2026-12-15 无限开发循环第二十八轮·零桥）＝FUN_6f358cf0 尾段（106 条全形）＝0x6f34da20→0x6f037810 门→**FUN_6f359220 调用站钉**（ecx=栈缓冲·edx=this＝换算核·本体体级续沿留）→0x6f358f90 消费→vt+0xbc 虚调＋0x6f1b9690→0x6f343150→0x6f770280 选条查询支（eax 门）→**0.5f 常量 [0x6f950d88]（R368 EV44 同址 join）**×坐标差中心组合＝选圈屏幕定位中心＝e0223 增补 EV58（BLOBFILE）＝三锚 setter 族差异下一轮零桥＝全形 .local/round1/disasm_358cf0.txt 留盘。
- **R375 沿留三锚 setter 族差异闭合追记**（2026-12-15 无限开发循环第二十九轮·零桥）＝`FUN_6f0bd960` 槽 +0x58 setter／`FUN_6f0bd7c0` 槽 +0x5c setter（对偶·同尾跳 0x6f0bd630）＋`FUN_6f0bd830` 异形（this+8 基索引表元素清理 vt+0xc＋0x6f0bdd20＋0x6f0ca5b0＋双 float 0x6f0ca630 set·非槽写形）＝e0223 增补 EV59（BLOBFILE）＝邻接 0x6f0bd980/0x6f0bd7e0 clamp 钳形沿录。
### w44 第103轮（2026-12-15）＝RENDER-COCCUP-W COccupUI 元素体族窗＋FUN_6f78a2d0 选择子 e0315 域裁定窗：消费 e0223 EV99 事实⑤沿留⑧（vt+0x70 各元素实现体归其族窗）＋e0315 事实①路由面＝注册元素类型 COccupUI 基类唯一（RTTI 零子类＋ctor 唯一路径）＋slot28 实现体唯一 FUN_6f3abb40 661B/201 条全转录＋注册链唯一闭合（工厂→绑定开关体→两微桩＋五货运能力 slot15 共享体）＋广播唯一触发 CWorldFrameWar3::Update＋站 0x6f17fd53「第一实参 0」＝零指针双门 y-only 用法裁定

- **任务与号位**：任务书 RENDER-COCCUP-W（消费对象＝render 台账 R99/R100 沿留清单「COccupUI `vt+0x70` 各元素实现体归其族窗」〔`e0223.md:939` 沿留⑧／`e0223.md:948` 域界外只登记〕＋「`FUN_6f78a2d0` 选择子语义裁定归 e0315 域窗」〔e0315 事实①在档互证〕）；开工 fetch 后 HEAD `10fafd1a`（battle 台账 R380）；**落库前现读顺延**＝循环窗班中连落四笔 render 台账追记（6dcf8ede R102④⑤闭合／e9735266 R373 FUN_6f358cf0 前段／29c86c59 R374 尾段/FUN_6f359220 站钉／fc1c9a4a R375 三锚 setter 族差异＝EV56–EV59·其留言「RENDER-COCCUP-W 在途面零交叠核过」）——render 台账尚无第 103 轮节＝认领**第 103 轮**零撞号（R101/R102 均未置 tr-render 前沿行，前沿行现顶＝第 100 轮，本窗置顶并降第 100 轮入前序）；EV56–EV59 按查库先行补引（FUN_6f34f3a0＝CGameUI getter／FUN_6f037350＝查表门／三锚 setter 槽语义＝本窗 slot28 调用形语义闭环）；基准哈希 certutil 实跑一致（War3.exe `487622df…`／Game.dll `e04d1716…`）。
- **查库先行（命中即引零重证）**：`e0223.md:923` 事实⑤（COccupUI 八站全谱）/`e0223.md:939` 沿留⑧＋`e0223.md:945`④（广播锚 `FUN_6f3ac290` 站 0x6f3ac2ac）/`e0223.md:900–902`（CPreselectUI::Update 同模板链：FUN_6f358cf0 双出口/置矩形/重锚/显示）＋`e0264.md` 增补六/七（池/工厂/ctor/绑定体 FUN_6f3b37f0/解绑体 FUN_6f3ad9e0/三 caller）＋`e0313k` §3c（FUN_6f78a2d0 全体 49B＋14 callers）＋`e0096.md` 面③（FUN_6f17fcd0 体形＋FUN_6f78a270 消费面）＋`e0315.md` 事实①（GetHeight 折行链）＋`e0325.md:565`（FUN_6f78a2d0 出参回乘语境）。
- **取证面（零桥 PE 直读＋capstone；零 REA job〔桥冷·驱动未运行·队列 4 在途未动〕）**：〔①〕vtable/RTTI＝COL `0x6fa8745c`→TD `.?AVCOccupUI@@`@`0x6fb8e0e4`→CHD numBase=3 基链；classTD 全 .rdata dword 引用恰 2（COL 自身＋base[0] BCD）＝**零派生子类**；ctor `FUN_6f383240` E8 全 .text 恰 1（0x6f39911c∈工厂）。〔②〕slot28（vt+0x70）唯一实现体 `FUN_6f3abb40` [0x6f3abb40,0x6f3abdd5) 661B/201 条全转录：`[+0x124]` 绑定解析→'lga+' Agile 门〔EV57 同门互证〕→`FUN_6f037810` 三跳链→子管理器 `[esi+0x128]` `FUN_6f3b1d80` 装载＋vt+0x18/vt+0x1c→`FUN_6f0bd960`/`FUN_6f0bd7c0` 宽高〔EV59＝+0x58/+0x5c 槽 setter 对偶〕→六重门→`FUN_6f34f3a0(1)`〔EV57＝CGameUI getter〕/`[[eax+0x3bc]+0xb4]` vt+0x10→钳制（0.5f@0x6f950d88〔EV58 同址 join〕/0.0425f@0x6f994ea8/0.004f@0x6f994e78）→`FUN_6f0bd830(1,y,x,1)`〔EV59＝this+8 基索引表元素 (x,y) 双 float set＝索引 1 锚〕＋`FUN_6f0bd630(1)`（重锚·EV59 三体尾跳公共尾）→`[+0x90]=1`＋vt+0x68 显示／`[+0x90]=0`＋vt+0x64 隐藏／`FUN_6f3ad9e0` 两清理尾。〔③〕注册链唯一闭合＝工厂 `FUN_6f3990c0`（297B/101 条·Ordinal_401(0x130,"COccupUI.cpp"@0x6f993050,0xe9)→ctor(0)·池基 0x6fbe6de4/广播数组基 0x6fbe6dd4 {容量/计数/数组/粒度} 尾写 arr[count++]=esi）单 E8 caller `0x6f67c6c5`∈**`FUN_6f67c6a0`**（85B/28 条绑定开关体：`FUN_6f668890`（宿主 vt+0xec→FUN_6f1c3330@单例 0x6fbe4238）→`FUN_6f249300`（byte [r+0x30]==word [单例+0x28] sete 索引等值门）→`[esi+0x2c8]` 惰性缓存→`FUN_6f3b37f0(esi)` 绑定（E8 恰 1＝0x6f67c6d7 全链唯一绑定入口）；arg=0→`FUN_6f3ad9e0`（E8 恰 5 全枚举））；`FUN_6f67c6a0` 三 E8 caller＝隐桩 `0x6f5873c0`（push 0·E8 {0x6f570168,0x6f57deb2}·容器未定位）＋显桩 `0x6f588f70`（push 1·E8 {0x6f5823d5·载货环扫描 10 槽×0xc·容器未定位}）＋五货运能力 slot15（vt+0x3c）共享体 `FUN_6f5899f0`（零 E8＝纯 vtable 派发；五表 COL 解码 CAbilityCargoHold 0x6f9b5580/CAbilityBunker 0x6f9c74ac/CAbilityEntangleCargo 0x6f9f7ea0/CAbilityDevourCargo 0x6fa1bac4/CAbilityMeatCargo 0x6fa40e70；FUN_6f3f7410 查询→FUN_6f052f30→`[esi+0x74]`≠0→push 1）——**occupancy UI 触发源＝五载货/占用能力**。〔④〕广播 `FUN_6f3ac290`（18 条·体零 E8）单触发 caller `0x6f368a07`∈`FUN_6f368480` CWorldFrameWar3::Update（段环→`FUN_6f378420`→广播→`FUN_6f369370`）；slot28 内 `FUN_6f358cf0` 消费语境与 R373/R374 追记（双 +inf 出参初值/容器三门链/FUN_6f359220 站钉）互补不冲突。〔⑤〕`FUN_6f17fcd0`（147B/44 条）尾站 `0x6f17fd53` 上下文钉死（`xor ecx,ecx`@0x6f17fd44＋`lea edx,[ebp-4]`＋栈参 0 占位＋原始值）→**裁定＝「第一实参 0」＝ECX＝out_x 指针 NULL＝`FUN_6f78a2d0` 零指针双门选择性输出 ABI 的 y-only 用法**（x 门 test ecx,ecx/je 关闭→×0.8f 跳过；y 门激活→×0.6f 回 UI 域；轴系数由开门决定非实参选择；非数组槽位选择）＝e0315 增补注记回写。
- **验证**（纯取证；全量未跑〔多窗口令〕）＝探针 `evidence/parsers/probe_render_ev103_occup_fam.py` 104/104 PASS（首跑 13 红全为探针自检钉值长度/偏移手误修正后一次全绿）`--write`/`--check` 双跑同哈希 `f26e51d1c872a7abc288adc02490e73598dbc3bd1f788a1d1edf18b3c090aaf8`。
- **登记面**：`docs/evidence/e0264.md`（增补八）＋`docs/evidence/e0315.md`（增补注记·裁定回写）＋台账本节（BLOBFILE 自 HEAD blob）＋`docs/tracks/tr-render.md`（前沿行第 103 轮置顶·第 100 轮降前序·行级守卫 ⓪当前前沿/第103轮/前序 100/99/98 各恰 1·BLOBFILE）；`e0223.md` 零触碰（沿留⑧闭合登记于 e0264 增补八互引）；探针/摘要入 evidence/；反汇编全文 .local/render-ev103/ 留盘不入仓。
- **沿留移交（第 104 轮起）**＝①`FUN_6f668890`（212 caller）/`FUN_6f249300`（9 caller）/`FUN_6f038ae0`（3042 caller）通用族仅登记本链形态②slot28 六重门与子管理器 vt+0x18/vt+0x1c 业务语义（占用进度数值源·与增补七 occup_update_ops 对合）归后续消费/能力域窗③隐/显桩三 caller 容器体未定位（--site 对齐回溯未命中·订单带/卸货带大函数）④`FUN_6f57b3b0`/`FUN_6f46f440`/`FUN_6f635190`/`[[eax+0x3bc]+0xb4]` vt+0x10 形态未在库按需⑤R374 沿留 `FUN_6f359220` 本体体级现态维持（本窗 slot28＝其消费语境新增站）⑥R99–R102 沿留其余项现态维持（'ylp+' 已销案；取值链/team map/SCALE_COEFF 命名/事件域/运行期他机）。
- **R373 沿留⑤本体全形闭合追记**（2026-12-15 无限开发循环第二十九轮·零桥）＝`FUN_6f359220` 本体 114 条全形定谳（三 +inf 出参初值＋'lga+' 三门链同形＋0x6f1b9690 句柄提取＋三路径取值 A 句柄激活 0x6f66ea60/0x6f669ca0／B 全局域 0x6f6a0d30→0x6f185a10／C vt+0xe0 直取＋12B 出参回写＋句柄引用计数 dec/vt[0] 释放形·ret 无参 thiscall）＝与 FUN_6f358cf0 成对＝3D→2D 双体链定谳＝e0223 增补 EV60（BLOBFILE）＝R102 沿留⑤闭合＝全形 .local/round1/disasm_359220.txt 留盘。
- **R103 沿留③④续轮闭合追记**（2026-12-15 RENDER-COCCUP-W 同窗续轮·零桥）＝`FUN_6f57b3b0` 6B 常量 4CC 0x41636172（'Acar' BE 读）getter（裸 ret 栈参共享形＝slot28 预推 (1,1,0,1) 由 FUN_6f46f440 ret 0x14 回收·54 caller）＋`FUN_6f46f440` 4CC 分派单元字段 getter（ret 0x14·937 caller·直接槽臂 AInv→[+0x1f8]/AHer→[+0x1f0]＋缺省臂 0x6f46f4cf 索引链走查＝slot28 传 Acar 走缺省臂）＋`FUN_6f635190` 43B/14 条微谓词（[+0x2e]&0x8000＋FUN_6f30e9a0＋单例 [0x6fbe4238]→[+0x34] byte [+0x24]&1）＋三桩 caller 容器定位＝隐桩 caller 0x6f570168∈FUN_6f56feb0（订单带·2 E8 callers 0x6f56fc38∈FUN_6f56fba0/0x6f5704d2∈FUN_6f570480）／隐桩 caller 0x6f57deb2∈FUN_6f57dac0＝五货运能力 slot194（vt+0x308）共享体（五表含 MeatCargo 0x6fa4117c·零 E8）／显桩 caller 0x6f5823d5∈FUN_6f582330（载货环扫描体）；五入口 int3/前尾填充验证真入口＝e0264 增补八追记＋探针 probe_render_ev103b_trigger_ctx.py 33/33 双跑同哈希 cbdb3fbcf14f93907f65cf66a422b4f200b5a2faec9430a115f88d3f533fdbe9＝沿留移交＝FUN_6f56fba0/FUN_6f570480 归属类＋FUN_6f46f440 缺省臂/Acar 键业务字段归能力域窗＋FUN_6f30e9a0/[[eax+0x3bc]+0xb4]vt+0x10 按需＋原沿留①②维持。
- **R105 沿留三支取值源三原语全形闭合追记**（2026-12-15 无限开发循环第十五轮续·零桥）＝`0x6f669ca0` 28 条坐标偏移加法器（vt+0xe0 六参转发＋[esi+0x20]&0x1000 旗门＋BSS 增量三元组 0x6fb69e88/8c/90 新钉＝路径 A 取值源）＋`0x6f6a0d30` 6 条判空取值微 getter（[ecx+0x28] 门＝路径 B 门源）＋`0x6f185a10` 17 条 vt+0x3c 三 float 取值转发（路径 B 载体）＝`0x6f66ea60` 护甲/类型查询原语有显式路由（e0240/e0269 在库＝路径 A 上游让渡护甲域窗·WATCHER 路由让渡清单执行）＝e0223 增补 EV61（BLOBFILE）＝三原语 .local/round1/ 留盘。
- **R106 能力域路由面三件闭合追记**（2026-12-15 RENDER-OCCUP-W2 取证窗·零桥 PE 直读＋capstone·探针 probe_render_occup_w2_owner.py 11/11 双跑同哈希 be2ffdd9…ccbd96d）＝消费第 103 轮沿留①②③＝①**FUN_6f56fba0（261B ret 8）/FUN_6f570480（287B ret 4）归属类定谳＝零自有 vtable＝CAbility 载货能力实例域共享被调体**（this＝单位能力链 FUN_6f46f440('Acar') 检索实例＝FUN_6f4c8fa0 站 0x6f4c8fe5 `mov ecx,eax` 字节定谳；布局 +0x7c 载货计数/+0x84 十×0xc 载货槽/+0x224 十计数/+0x250 旗域＝载货环扫描体同构互证）＝fba0＝十槽计数递减找归零槽→订单带→清槽→FUN_6f0434f0(+0x278)→归零 FUN_6f573780／否则 FUN_6f3f78b0＋FUN_6f043700(键 0xd01c1)；f480＝按记录查槽→订单带→槽紧缩（九计数>被删槽值递减）＝直接被调方十类 COL/TD 全解码：fba0←五货运 vt+0x314 共享体 FUN_6f57e100（CargoHold 0x6f9b5580/Bunker 0x6f9c74ac/EntangleCargo 0x6f9f7ea0/DevourCargo 0x6fa1bac4/MeatCargo 0x6fa40e70·[+0x20]&0x200 门）＋FUN_6f56fd80（上游 BerserkerRage vt+0x3c0／CargoDrop vt+0x418／CargoDropInstant vt+0x3c0）；f480←五复活族 vt+0x438 共享体 FUN_6f4c8fa0（AnimateDead/CreepAnimateDead/ItemAnimateDead/Resurrection/ItemResurrection·[ebx+0x20]&0x400000 门）＋Cannibalize vt+0x3f0/vt+0x400（FUN_6f4af930）＋RaiseDead/CarrionScarabs/Vengeance/ItemRaiseDead vt+0x3f0/vt+0x400（FUN_6f5324e0）＝②FUN_6f56feb0 订单带体全形（734B ret 0xc：host=[ability+0x30] 兜底→**FUN_6f57b390＝'Adro'(0x4164726f) 6B getter**→FUN_6f46f440(host,'Adro')→[host+0x19c] 首订单条目 vt+0x348 对合→vt+0x3cc/0x3d0 查询臂→尾门 arg2==0∧[+0x74]==0→隐桩 0x6f5873c0＝COccupUI 解绑→FUN_6f64e750/6f3e4860/6f676600 尾三调）＝②slot28 'Acar' 缺省臂消费形逐句（0x6f3abb89 ebx 保存＋(1,1,0,1) 裸 ret 栈参共享→push eax tag→FUN_6f46f440(edi)＝旗序 [ebp+0xc]=1 别名回退/[ebp+0x10]=0 vt+0x1c 虚 id 比对/[ebp+0x14]=[ebp+0x18]=1 双门全开＝按虚 id 全量检索能力实例；缺省臂对拍 e0310 摘要一致；FUN_6f044150 引 e0250e:188·链域引 e0333:675）＝③FUN_6f30e9a0 30B/9 条全形（FUN_6f04efb0(0xd)→[+0x10]→[+8]→cmp [x+0x610],1 sete·增补六 C255 复核一致·极性 R5 维持）＋slot28 [[eax+0x3bc]+0xb4] vt+0x10 真形＝[CGameUI+0x3bc]＝CWorldFrameWar3（e0262:312 引）内嵌 MI 子对象 +0xb4（ctor FUN_6f35efb0 站 0x6f35f004 写副表 0x6f98ddb8＝主表 57 槽后 COL 0x6fa86c34（offset 域=0xb4 自证）＋9 槽副表）vt+0x10＝副表槽 4 thiscall(&out)＝**归属裁定＝COccupUI 触发链上游归 render 台账承载（本节），业务域注记＝CAbility 载货/亡者系 slot 共享体网络（对局线能力域·查库无对局台账承载笔）**＝e0264 增补九＝五体反汇编 .local/render-occup-w2/ 留盘＝沿留（R107 起）＝①CWorldFrameWar3 +0xb4 副基类名（COL CD 0x6fa86bec）＋9 槽副表逐槽②FUN_6f56feb0 中段三虚槽（0x348/0x3cc/0x3d0）语义③FUN_6f043700 键 0xd01c1 消费方④增补八沿留②维持＝下一棒按台账末节沿留自任接续
- **R107 沿留 +0xb4 副基类名闭合追记**（2026-12-15 无限开发循环第二十九轮续·零桥 vtable−4 直读）＝vt 0x6f95c610/0x6f95c724→COL 0x6fa6f89c/0x6fa6f900→同 TD 0x6fb7d510→TD+8 `.?AVCTextArea@@`＝CWorldFrameWar3 +0xb4＝内嵌 CTextArea 子对象定谳（e0325 L281 取矩形对合＝文本域）＝R107 沿留闭合＝e0325 增补 EV65'（BLOBFILE）＝探针 R382 四坑 recipe 留盘。
- **R108 沿留①②闭合追记**（2026-12-15 无限开发循环第三十轮续·零桥）＝双 COL 形态语义定谳（COL 0x6fa6f89c＝CTextArea 主表定位全零／COL 0x6fa6f900＝CWorldFrameWar3 +0xb4 子对象定位·成员 offset=0xb4 pmottooff＝R382 四坑先例互证）＋0x6f0bce10 取矩形体全形 13 条（[ecx+0x54] 有效门→movdqu [ecx+0x44] 四 float 整体拷·ret 1＝R99 面体级闭合）＝e0325 增补 EV68（BLOBFILE）＝探针留盘。
- **R386 续批二后段 slot16-31 判读追记**（2026-12-15 无限开发循环第五十六轮续·零桥十六体）＝slot16 门控双转发＋slot17 单例委托（第四单例 0x6fbb9d84）＋slot27 第五单例 0x6fbb9d98 比较门＋slot18/20/22/23/24 尾跳转发族＋slot19 门控 set 槽＋slot21 9 路跳表分发体（[eax+0x10]−0x204→jmp [eax*4+0x6f0b60e4]·0x6f0b6460 臂）＋slot25 双门数组槽＋slot26 双门链＋slot28/29/30 ret 空桩三件＋slot31 计数遍历槽＝e0325 增补 EV73'（BLOBFILE）＝十六体反汇编留盘。
- **R388 续沿留批末 slot32-39 判读追记**（2026-12-15 无限开发循环第六十轮续·零桥八体）＝slot32 常量门遍历槽（[ecx+0x34] comiss [0x6f950d84]＝R368 EV44 同址）＋slot33 第六单例 0x6fbb9d8c（单例组扩展至六 0x6fbb9d84/88/8c/90/94/98）＋slot34/35 0x40090066 事件发射槽双件（0x6f0566d0·0x40090068 CControlTrackEvent 邻＝e0325 域沿录）＋slot36/37 ret 空桩双件＋slot38 尾跳＋slot39 薄转发＝e0325 增补 EV59'（BLOBFILE）＝八体反汇编留盘。

### w44 第109轮（2026-12-15）＝OCCUP-ORDER-EV 载货订单带中段三虚槽与占用进度数值源取证窗：消费 R106 追记沿留②③＋e0264 增补八沿留②（E-0264 域）＝'Adro'＝CAbilityCargoDrop 定谳＋vt+0x348 订单 id getter／vt+0x3cc·vt+0x3d0 目标点 getter＋键 0xd01c1 消费链闭合到 slot197 tick 体＋slot28 六重门逐门定谳＋子管理器 COccupGrid＋占用进度数值源 [Acar+0x74]＋两条槽号勘误候选

- **任务与号位**：任务书 OCCUP-ORDER-EV（消费对象＝本台账 R106 追记沿留②③＋`docs/evidence/e0264.md` 增补八沿留②；R106 沿留①〔+0xb4 副基类名〕已由 R107/R108 追记闭〔CTextArea〕不重取）；开工 fetch 后 HEAD `a0d6616d`＝origin/main，班中他窗续落四笔（6c842224/d4d96d55/33eb2053/1e776f1c＝prefs/menu/audio/battle 四轨，与本窗三份共享档零交集）＝落库基点以提交一刻 HEAD 现读；**开工对账**＝近 36h `git log` 触及本面仅 38e4664c（R106）/4f7b148c/5453e7e6（R103），台账末节现读＝「w44 第103轮」＋追记行 R373/R103续轮/R105/R106/R107/R108/R386/R388＝R104–R108 号已被追记占用、②③④无人在库闭 ⇒ 本窗开新节认领**第 109 轮**；盘面 M 13 件他窗在途零触碰；基准哈希 `sha256sum` 实跑一致（War3.exe `487622df…`／Game.dll `e04d1716…`）；REA `--status`＝驱动未运行·Ghidra 桥冷＝全程零桥。
- **查库先行（命中即引零重证）**：E-0231（`FUN_6f037ca0` 订阅句柄获取底座全形／CAgentTimer vt 0x6f95254c RTTI 定位与节点 +4 due·+8 timeout·+0xc 时间源）＋E-0213 ③（fire 链 `FUN_6f035100`→`FUN_6f0370f0`→CAgentTimer slot3 造事件 {+8=key,+0x10=timer}）＋E-0259 事实④（IsUnitHidden native `0x6f1e86c0`／IsUnitVisible native `0x6f1e8e80`）＋E-0336（一）／E-0257（CUnit vt+0x13c＝`0x6f671fc0` 死亡位取值器）＋e0140:30／e0223:30（CLayoutFrame 槽 6/7＝`0x6f0bce40`/`0x6f0bcdf0` 宽/高尺度积）＋E-0309／E-0256／E-0278／E-0310／E-0336（键 0xd01c1 多域互证＝计时到期事件码）＋`e0264.md` 增补五 A2/A3 与增补七 D3/消费注记九（`FUN_6f3b1630`/`FUN_6f3b37f0`/`FUN_6f3b1d80` 站序与 occup_update_ops）＋R373/R374/R375（`FUN_6f358cf0`/`FUN_6f359220`/三锚 setter）。
- **取证面（零桥 PE 直读＋capstone 5.0.7；零 REA job〔驱动未运行·桥冷〕）**：〔A〕**'Adro'＝CAbilityCargoDrop**＝全像 'Adro' 常量 0x4164726f 恰 5 站全在 .text、ASCII 串零命中；有 .rdata 虚表引用者唯一＝`FUN_6f57e580`（`mov eax,0x4164726f; ret`·引用恰 1）＝vt 0x6fa1365c+0x1c 码 getter 槽→COL 0x6fab07bc→`.?AVCAbilityCargoDrop@@`（基链 CargoDrop→SimpleSpell→Spell→Button→CPower→Interfaced→CAbility·267 槽）；R106 所记 `FUN_6f57b390`＝同字节 E8 共享查键助手（22 callers·零虚表引用）。〔B〕**vt+0x348＝订单 id getter**（CAbilitySpell 引入·CAbility 基类 189 槽无此槽·基体 `0x6f418180`＝`mov eax,[ecx]; jmp [eax+0x308]` thunk→slot194；CargoDrop slot194＝`0x6f589260`＝`mov eax,0xd0050`＝'Adro' 订单 id；他族常量 0x6f418140=[0x6fa4a5d8]/150=0xd00c1/160=0xd0038/170=0xd00ea；判据＝订单带对合宿主当前订单对象 `[+0x24]`＋0xd00xx 订单 id 命名空间）＝**vt+0x3cc／vt+0x3d0＝目标点 out-float getter**（SimpleSpell `0x6f418230`/`0x6f418270`＝`*arg=[this+0xf8]`/`[this+0x100]`·ret 4；Spell 基类 `0x6f418250`/`0x6f418290`＝全局 0.0f；CAbility 族 493 类普查＝(3cc,3d0) 全像仅两对值 220 类 SimpleSpell 派生／52 类 Spell 非 SimpleSpell 派生）＝**订单带中段语义**＝`edx=1`⇔宿主 `[host+0x19c]` 句柄对可解析且订单对象 `[+0x24]`==`Adro->vt+0x348()`（宿主当前订单即 'Adro' 单 0xd0050）；落点对＝`arg2==0∧Adro≠0∧edx∧!(槽旗&4)` 时取 `Adro->vt+0x3cc()`/`0x3d0()`（**卸在 Adro 目标点**），否则 `host->vt+0xb8(&out)`（CUnit vt+0xb8＝`0x6f668da0` 返 `&unit+0x164`）＋`FUN_6f03b720` 位置对取 `out[0]/out[1]`（**卸在宿主自身位置**；x/y 角色按同位对合·写方未追）。〔C〕**键 0xd01c1 消费链**＝布防站 `FUN_6f56fba0`（归零槽→订单带→`FUN_6f0434f0(cargo+0x278)`→否则 `FUN_6f3f78b0(cargo,&delay,[cargo+0x50])`→`FUN_6f043700(cargo+0x28c,&delay,0xd01c1,cargo,0,0)`；`cargo+0x28c`＝CAgentTimer〔vt 0x6f95254c·ctor `FUN_6f48a960` 站 0x6f48aafb 写入〕）→`FUN_6f043700` 全形 217B/76 条 ret 0x14（350 E8 callers）＝**布防包装**（obj≠0 经订阅句柄底座 `FUN_6f037ca0`，obj＝0 复用节点 `[+8]`；再 `node->vt+8`）→`CAgentTimer::Start`＝slot2 `0x6f042fc0` 267B/99 条（撤旧 `FUN_6f0434f0`→arg2 槽改写为键〔站 0x6f043033〕→`FUN_6f043670` 127B/45 条取建管理器节点＝**+0x1c＝键**·+4＝due·+8＝timeout·+0xc＝时钟源·+0x10＝0x20000·+0x14＝seq·+0x18＝属主→`[timer+0xc]`＝节点·目标→`[timer+8]`）＝**键不被任何表按值取用＝node+0x1c 标签透传**→到期 slot3 `0x6f043ad0` 154B/51 条（`[0x6fb59828]=[evt+0x1c]` 抄键进静态 CAgentTimerEvent 0x6fb59820{vt 0x6f952acc·+8 id·+0x10 timer}→非周期先自撤→`target->vt+0xc(target,&静态事件)`；上游 fire 链引 E-0213 ③）→**货运接收端 `FUN_6f587460`** 127B/43 条（五货运类共享 slot3·.rdata 引用恰 5）链式减法分派＝`0xd01a0`→vt+0x30c（slot195 `FUN_6f57dac0` 死亡解绑）／`0xd004f`→`FUN_6f589550`／`0xd0144`→返 1／`−0xd01a2`→vt+0x310／再 `−0x1f`＝**0xd01c1→vt+0x314（slot197）**／余返 0；**货运 vt+0x32c＝`0x6f4c6500` 空 ret 4**＝货运族在 slot197 而非 SellItem/Harvest 的 0x32c 槽消费计时 id→slot197 tick 体 `FUN_6f57e100` 74B/29 条（`[+0x20]&0x200` 卸货旗→`FUN_6f56fba0(this,0,0)` 续卸＋重布防；否则 `FUN_6f567f40` 起卸→旗 0x800 护下 `FUN_6f581540`）；slot16 `FUN_6f5899f0` 80B/34 条（容量≠0∧`[+0x74]`≠0→`FUN_6f67c6a0(host,1)`）；CargoDrop 自有 slot3 `0x6f587430`（`0xd01c3`→`FUN_6f5e8700`，否则尾跳 `0x6f4082a0`）。〔D〕**slot28 `FUN_6f3abb40` 661B/201 条**＝子管理器 `[+0x128]`＝**COccupGrid**（vt 0x6f992f68·COL 0x6fa890b8·基链 COccupGrid→CSimpleFrame→CLayoutFrame·27 槽·ctor `FUN_6f3831a0` 155B/37 条）：**vt+0x18／vt+0x1c＝CLayoutFrame 槽 6/7**＝`0x6f0bce40`（`fld [ecx+0x60]; fmul [ecx+0x58]` 缩放×宽）／`0x6f0bcdf0`（缩放×高），slot28 站 0x6f3abbca..0x6f3abbf5 把网格屏上宽高经 `FUN_6f0bd960`/`FUN_6f0bd7c0` 抄给 COccupUI 自身＝**占用进度数值源＝'Acar' 实例 `[+0x74]`（已占空间）**：写站谱 ctor 0x6f48a9a8 清零／装载 `FUN_6f582330` 站 0x6f5824f8 `add …, FUN_6f46fbf0(cargo,1)`〔单位运输尺寸：'Bply' 能力 `[abi+0xe8]` 或单位数据 `FUN_6f652a40`〕／卸货 0x6f570063、0x6f57dc65、0x6f57dda2 `sub`；读站 slot28 0x6f3abbc2 与 slot16 0x6f589a20＝**与增补七 occup_update_ops 逐项对合**（`FUN_6f3b1d80` 105B/37 条·E8 callers 恰 3：`n>[+0x134]`→`FUN_6f3b1630(n)` 增容门 ✓／`n≠[+0x138]`→`FUN_6f38f5d0` 全格回 0x40808080＋记账 ✓〔增补七未记回色体〕／逐活格 `[0..n)` 置 0xFFFFF010 ✓）；增容体 `FUN_6f3b1630` 680B/210 条（CSimpleStatusBar 格 0x138B·皮肤基名 `SimpleHpBarConsoleSmall`·网格宽＝`max([+0x13c],0.03f)`·格宽＝`(W−(n−1)×0.002f)/n`·格高 0.005f·格上限 100.0f）；绑定体 `FUN_6f3b37f0` 350B/108 条（**码＝'Advc'〔CAbilityDevourCargo·`FUN_6f5c5e20`〕即拒绑**；`[grid+0x13c]`＝`SelectionCircle.ScaleFactor×scale×0.0005f`；容量＝`trunc(FUN_6f3f7410(Acar,[Acar+0x50]))`）＝**六重门逐门定谳**（任一败→`[+0x90]=0`＋vt+0x64 隐 0x6f3abda2；全过→锚定＋显 0x6f3abd8e）＝g1 `FUN_6f635190` 43B/14 条（47 callers）==0（`word[unit+0x2e]&0x8000 ∧ FUN_6f30e9a0() ∧ !(byte[game->[+0x34]+0x24]&1)` 为隐藏支）／g2 CUnit vt+0x13c `0x6f671fc0`==0（`[unit+0x5c]>>8&1` 死亡位）／g3 `byte[unit+0x20]&1`==0（IsUnitHidden）／g4 CUnit vt+0x100(0,4) `0x6f6515f0` 227B/85 条≠0（本地玩家可见性·雾支 `FUN_6f1c0170`/`FUN_6f1bfd10`/自有 `FUN_6f67c3f0`；姊妹槽 vt+0xfc(slot,0,4) `0x6f6516e0`＝native IsUnitVisible 路径）／g5 `FUN_6f3597c0` 40B/13 条≠0（CGameUI≠0∧`[+0x1ac]`≠0∧`[+0x1b0]`≠0）／g6 `FUN_6f358cf0` 3D→2D≠0（R373 引）＝**勘误候选两条（登记不翻原文·归 e0264 归属窗裁定）**＝①增补八 C「slot15（vt+0x3c）共享体 `FUN_6f5899f0`」→实为 **slot16（vt+0x40）**（slot15＝流装载体 `FUN_6f582020` 776B；源＝R103 探针写死元组槽址 0x6f9b55c0−表基 0x6f9b5580＝0x40 而标注 0x3c）②增补八续轮①／增补九 A「`FUN_6f57dac0`＝slot194（vt+0x308）」→实为 **slot195（vt+0x30c）**（slot194＝`0x6f4bea70` 返 0·DevourCargo/MeatCargo 覆写返 1；MeatCargo 槽址 0x6fa4117c−表基 0x6fa40e70＝0x30c）；两条均不改动增补八/九体级事实。
- **验证**（纯取证零码；全量未跑〔多窗口令〕）＝探针 `evidence/parsers/probe_occup_order_ev_cargo.py` **489/489 PASS**（424 站级钉＋65 结构断言；首跑 8 红全为探针自身钉值缺陷〔站址偏移 4 处／订单带条数口径含不含尾 int3／邻接式多加 4／族普查断言漏后段组〕，逐项对照反汇编修正后全绿，取证面零出入＝「自检红先核自己钉值」先例续证）`--write`/`--check` 双跑同哈希 `8d91f55ce837ee367dd54f764b281fe57114e3259f4a0dc82e6a1fa1b1a1fbc1`；摘要 `evidence/summaries/occup-order-ev-cargo.txt`（2643 行·全文转录＋结论段）；零 cargo 面。
- **登记面**：`docs/evidence/e0264.md`（增补十·BLOBFILE 自落位前一刻 HEAD blob 纯 LF 尾追加·显式 --base）＋台账本节（BLOBFILE 同口径·盘面 M 残留零触碰）＋`docs/tracks/tr-render.md`（前沿行第 109 轮置顶·第 106 轮降前序·BLOBFILE）＋任务记录 `.zcode/plans/occup-order-ev-20261215.md`（新件）＋探针/摘要入 evidence/；反汇编全文 `.local/occup-order-ev/` 留盘不入仓；`e0223.md`／EVIDENCE.md／TRACKS.md 索引 token 零触碰；他窗在途件（盘面 M 与未跟踪 prefs-lockbit 件）零触碰零代修零卷入。
- **归属裁定**：沿 R106——COccupUI 触发链上游归 render 台账承载；CAbility 货运族与 CAgentTimer 计时域属对局线能力/计时域（查库无对局台账承载笔，不迁）。
- **沿留移交（第 110 轮起）**＝①订单 id 0xd0050/0xd004f 的名字未解析（串池 0x6f9acac0 无文件内指针表）②`CAgentTimer::Start` 时基归一（池 `[+0x40]/[+0x44]`·`[+0x48]`·`FUN_6f0528b0`/`FUN_6f0529d0`）已转录未命名＋`FUN_6f032650` 入队体未读③g1 两旗业务名（`word[unit+0x2e]` bit 0x8000／`[game->[+0x34]+0x24]` bit0）归运行期域④`[cargo+0x50]` 数据字段号与 `[Adro+0xf8]/[+0x100]` 写方未追⑤宿主 `vt+0xb8`→`FUN_6f03b720` 位置惯用对仅读到位置拷贝⑥slot28 钳制尾段数学与 CTextArea 取矩形（R107/R108 在档）产品承载归消费窗＝下一棒按台账末节沿留自任接续。


### w44 第110轮（2026-12-15）＝CARGO-TIMER-EV 载货订单 id 名字解析与 CAgentTimer 时基取证窗：消费 R109 沿留①②（E-0264 域）＝订单名定谳 0xd0050='unloadall'／0xd004f='unload'（查库命中即闭）＋CAgentTimer::Start 时基归一定名（队列选择→模数上限钳→eps 下限钳→due＝钟＋时长）＋归一段真字节 14 向量＋两条沿留销账与勘误候选五条

- **任务与号位**：任务书 CARGO-TIMER-EV（消费对象＝本台账 R109 节沿留移交①②〔`docs/evidence/e0264.md` 增补十 D〕；③归运行期域不取、④⑤⑥留下一刀）；开工 fetch 后 HEAD `602d85f8`＝origin/main；落位前复核 HEAD `f2ffa34b`（班中他窗三笔落库：8f95344d〔屏 11 GameChatroom 排版修复〕／9feeb3b0〔SLOT-DISPATCH-EV R413〕／f2ffa34b〔PREFS-PAGEBIND-EV R414〕，与本窗三份共享档零交集——render 台账／`tr-render.md`／`e0264.md` 的 HEAD blob 字节数不变）；**取号注记**＝任务书写「末节第 110 轮已落库、本窗开第 111 轮」，而 HEAD 台账末节实读＝第 109 轮（OCCUP-ORDER-EV 602d85f8，其沿留写「第 110 轮起」）＝按「末节现读顺延」取 **R110**；`git log` 近 36h 按 CARGO-TIMER／0xd0050／6f032650／CAgentTimer 查仅命中 R109 自身（另两笔 7ef9a69f／c96884fd 为相机平移域 0x8026a 周期键）＝任务面未被消费；ListSessions 核无第二个 render 窗。
- **查库先行（命中即引零重证）**：沿留①＝E-0310 Q4（`FUN_6f46a570` 静态注册 348 对订单名↔id）＋E-0250 事实K（注册指令形）＋在库 Ghidra 伪码 `evidence/parsers/_dump/e0258-f/0x6f46a570.c`＋产品 `crates/war3/src/world_runtime/spell/order_table.rs`（已载 unload／unloadall）；沿留②＝E-0231（班十七 3 Agile ctor／WS6 两队列名串与写站／TIMER-EV3–EV4 `[堆+0x48]` 初值 300.0f 与 sift-up 全文、节点装配、宿主 A 299 分块／WS29 ⑧／WSIMSUB2-EV slot2 体与 Start 全文反汇编）＋E-0310 Q4（ScheduleImpl 读法、eps 钳、`0x6fb59398`「上限减量」）＋E-0254 §2 勘正／E-0240／E-0253／E-0269 补记十（`FUN_6f0528b0` 软减／`FUN_6f0529d0` 软加；两体全文在库 `e0310-e0309-e0308-e0247-closure`／`e0250h-walk-asm`）＋E-0330 G2（StartCore 分层分块）＋E-0002（RTTI 全类表）。
- **取证面（零桥 PE 直读＋capstone 5.0.7＋uc_emu32 段内真字节向量；零 REA job〔驱动未运行·桥冷〕）**：〔A〕**订单名**＝`0xd0050`＝"unloadall"、`0xd004f`＝"unload"——注册体 `FUN_6f46a570` [0x6f46a570,0x6f46bc95) 5925B/1396 条按在库同算法复核 348 对全等（去重 id 347；注册原语 `FUN_6f1c9820` E8 callers 349＝348＋0x6f1c8047）；定点站 `push "unload"@0x6f46a731`→`push 0xd004f@0x6f46a736`→`call@0x6f46a73d`／`push "unloadall"@0x6f46a742`→`push 0xd0050@0x6f46a747`→`call@0x6f46a74e`；'Adro'（CAbilityCargoDrop）slot194 `0x6f589260` 返 0xd0050＝其订单名 "unloadall"，货运共享 slot3 `FUN_6f587460` 的 0xd004f 臂＝"unload"；同串第二注册面 `FUN_6f6c5a20`（65B/21 条·E8 callers 恰 348·宿主 0x6f6d8a10 起巨体）形态登记语义未读＝沿留。〔B〕**Start 时基归一定名**＝`mgr`＝`[0x6fbb82bc]`＝AGILE_DATA 单例（创建体 `FUN_6f02fb10` 205B/58 条→构造体 `FUN_6f02cf00` 435B/109 条）；`Q`＝`clock_sel`≠0 ? `[mgr+0x44]`（"Agile/Timer Dispatch/Queue (l)"）: `[mgr+0x40]`（"Agile/Timer Dispatch/Queue"；建后 `or [Q+0x4c],0x1000`），两队列由 `FUN_6f031ce0`（270B/79 条）创建、`FUN_6f02c790`（204B/59 条）构造，类＝`NIpse::CSiDispatch<CAgentTimer,K>`（vt 0x6f952360）＋内嵌堆 `CPriorityQ`（vt 0x6f952358）；队列布局 +0x40 钟／+0x44 重基计数／**+0x48 时钟模数（初 `*[0x6fbb8268]`＝300.0f；CRT thunk 0x6f001bf0）**／+0x4c 旗／+0x50 序号／+0x24 节点池（0x24 字节·容量 0x80）；归一段 [0x6f042fec,0x6f043052)＝`dur≥[Q+0x48]` ⇒ `dur=soft_sub([Q+0x48],1e-3f)`（`FUN_6f0528b0`·`[0x6fb59398]`=0x3a83126f）→`dur=max(dur,1e-4f)`→`[Q+0x50]++`→`due=soft_add([Q+0x40],dur)`（`FUN_6f0529d0`）→`FUN_6f043670`（127B/45 条·E8 callers 6 站/5 函数）装配→`FUN_6f032650`（161B/69 条·E8 callers 恰 3）入堆；驱动＝`[mgr+0x40]`←GameTick handler `FUN_6f02efc0`（67B/22 条·门 `[mgr+0x38]==0`）／`[mgr+0x44]`←`FUN_6f02eef0`（202B/53 条·门 `[mgr+0x3c]==0`·299.0f 分块循环），两者经薄壳 `FUN_6f0325c0`（17B/7 条）共用步进体 `FUN_6f036e70`（159B/52 条＝模钟回绕：越过模数→now 置模数→`FUN_6f035100` 收割→`FUN_6f034f90` 重基→now 置溢出量→再收割）；Extended StartCore `FUN_6f0430d0`（389B/137 条）同款队列选择但零模数上限钳。〔C〕**真字节向量 14 组**（段 [0x6f042fec,0x6f043052)；合成 Q/栈帧；每向量指令预算 512、实测 72–204 条；独立 IEEE f32 模型对拍＝时长逐位相等、due 逐位相等或引擎低 1ulp〔软加截断〕）：300.0f→0x4395ffdf(299.9989929)／299.5 不变／0 与 −1→eps／1e9→同 300／模数 10.0f 配 10.0f→0x411ffbe7／模数下最大 f32 不变／eps 不变／5e-5→eps／1e-3f 不变／NaN 透传／+inf→同 300／now=0／0.1+0.2→0x3e999999（模型 0x3e99999a）。
- **验证**（纯取证零码；全量未跑〔多窗口令〕）＝探针 `evidence/parsers/probe_cargo_timer_ev.py` **788/788 PASS**（660 站级钉＋128 断言；首跑 13 红全为探针自身钉值缺陷〔注册头地址手给未对齐两轮／串地址对调／调用清单漏前四站／标签引用站数／c705 站取 imm 位／thunk 判式多读 1 字节／imm 引用站取 push 位／软浮体「零 call」误判／unicorn 导入次序／NaN 向量触达条件〕，对照真字节修正后全绿＝「自检红先核自己钉值」先例续证）`--write`/`--check` 双跑同哈希 `7b265274a0ad442ab5455c9ae09395c0a00e40078ca344cbcc4c13fcb8040549`；摘要 `evidence/summaries/cargo-timer-ev.txt`（782 行＝结论段＋站级钉值全文附录）；执行台仅段内直线＋两软浮体＋bsr 归一体（29B/13 条无循环），跑前 commit 余量 29.2GB。
- **登记面**：`docs/evidence/e0264.md`（增补十一·BLOBFILE 自落位前一刻 HEAD blob 纯 LF 尾追加·显式 --base）＋台账本节（BLOBFILE 同口径·盘面 M 残留零触碰）＋`docs/tracks/tr-render.md`（前沿行第 110 轮置顶·第 109 轮降前序·BLOBFILE）＋任务记录 `.zcode/plans/cargo-timer-ev-20261215.md`（新件）＋探针/摘要入 evidence/；反汇编工作件 `.local/cargo-timer-ev/` 留盘不入仓；`EVIDENCE.md`／`TRACKS.md` 索引 token 归收班窗零触碰；`crates/` 零触碰。
- **勘误候选（登记不翻原文，归各归属窗裁定）**＝增补十沿留①「不可定名」单通道假阴性；E-0253 `0x6fb59398` 十进制注记（实 1e-3f）；E-0330 G2「`+0x44` 族 2」（实为 Queue (l)·族1 步进体驱动）；E-0250 事实L「`[mgr+0x44]` 游戏域队」标签；E-0231「`[堆+0x48]`＝值源」语义＝时钟模数。
- **归属裁定**：沿 R106／R109——COccupUI 触发链上游归 render 台账承载；Agile/Timer Dispatch 域事实属对局线计时域（E-0231 承载笔在库），本窗只做 e0264 消费语境的定名对合，不迁。
- **沿留移交（第 111 轮起）**＝①同串第二注册面 `FUN_6f6c5a20` 宿主巨体业务名与记录布局②"(l)" 展开义（静态不可定·运行期他机）③`[Q+0x4c]` bit12 语义④`FUN_6f031ce0` 第二 caller 0x6f0361e8 语境⑤R109 沿留③（g1 两旗·运行期域）④（`[cargo+0x50]` 字段号与 `[Adro+0xf8]/[+0x100]` 写方）⑤（宿主 `vt+0xb8`→`FUN_6f03b720` 位置惯用对）⑥（slot28 钳制尾段与 CTextArea 取矩形产品承载）原样接转；⑥消费候选＝产品 `timer_start_e0231` 触发器通道未承载 Start 两级钳，适用性归消费窗按通道入口裁定。

### w44 第111轮（2026-12-16）＝RENDER-STUB3-EV 桩三 caller 容器对账核转＋余项清账窗：任务面四面在库已闭裁定（容器定位/业务名/装载语义/隐桩①站语境＝引用即闭零重证）＋余项零桥取证＝隐桩 caller② 0x6f57deb2∈FUN_6f57dac0 站语境体级＋显桩 caller 0x6f5823d5∈FUN_6f582330 站语境体级＋两桩体全形＋FUN_6f67c6a0 全形＋增补十勘误候选①②字节裁定（E-0264 域·e0264 增补十三）

- **任务与号位**：任务书 RENDER-STUB3-EV（消费对象＝任务书面「续轮闭合桩三 caller 容器」·引 e0264 增补十一节与本台账 R110 节沿留现读为准）；开工 fetch 后 HEAD `9b08e994`＝调度基点同点（TEAMSETUP-BIND-W menu R418）；开工第一步对账＝**任务书面「桩三 caller 容器体级闭合」实为 R103 前沿沿留旧面（前沿行 R103 段「FUN_6f67c6a0 三 E8 caller＝隐桩/显桩＋slot15 共享体」）·已被消费**：容器定位＝e0264 增补八 续轮追记④（R103 同窗续轮）已闭、容器业务名＝增补九 A/B（R106）＋增补十（R109）＋R103 已闭、桩装载语义＝增补八 C 已闭、隐桩 caller① 站语境＝增补九 B 已闭；台账末节现读＝第 110 轮（CARGO-TIMER-EV d3105c5f·其沿留移交〔第 111 轮起〕＝FUN_6f6c5a20 宿主巨体等 Agile 域件·归属裁定归对局线计时域＝本窗不取）＝按「末节现读顺延」取 **R111**；`git log` 48h 按 6f57dac0/6f582330/6f57deb2/6f5823d5/6f5873c0/6f588f70/6f56feb0 pickaxe 复核＝末笔命中 602d85f8（R109）＝任务面余项未被消费；班中他窗一笔先落（2b43e793＝CLICKCONFIRM-EV battle R399·六 callee 面与本窗零地址交集）；前棒 CARGO-TIMER-EV（sess_8e1b5491）ListSessions＝空（已收班卸出·d3105c5f 在库）零复活撞车。
- **查库先行（命中即引零重证）**：e0264 增补八 C（隐桩/显桩 push 形与 FUN_6f67c6a0 分派、FUN_6f038ae0 兜底 3042 caller、FUN_6f3ad9e0/FUN_6f3b37f0 解绑/绑定、FUN_6f3990c0 工厂惰建）、增补八 续轮追记①–④（容器定位全闭＋'Acar' 裸 ret 栈参共享形惯例）、增补九 A（FUN_6f56fba0/FUN_6f570480＝CAbility 载货实例域·+0x7c/+0x84 十槽/+0x224..+0x274 计数/+0x250 旗布局）、增补九 B（FUN_6f56feb0 订单带体全形与隐桩① 尾段门）、增补十 D（FUN_6f57dac0 死亡解绑·sub 站 0x6f57dc65/0x6f57dda2·vt+0x32c 空桩 0x6f4c6500·FUN_6f46fbf0 运输尺寸·勘误候选①②）、增补十一 A/B（0x6f589260 订单 id getter·CargoDrop COL）、E-0002（RTTI）。
- **取证面（零桥 PE 直读＋capstone；零 REA job〔驱动未运行·桥冷〕）**：〔A〕**两桩体全形**＝FUN_6f5873c0 隐桩解绑薄壳 26B/10 条（[this+0x30] host→FUN_6f038ae0 兜底→push 0+FUN_6f67c6a0→ret）／FUN_6f588f70 显桩绑定薄壳 26B/10 条（同形 push 1）＝桩装载语义第一层补全〔增补八 C 只记调用形〕；FUN_6f67c6a0 全形复钉 85B/28 条双 ret 4（arg=0 有实例才解绑／arg≠0 等值门→惰建→绑定）。〔B〕**FUN_6f57dac0 体级**＝598B/327 条 ret 4（thiscall(arg1)·arg1+0xc=卸载单位承载）：入口快照 sete([+0x74]==0)→cmp ebx,host 分派→分支A 全卸带（FUN_6f0434f0 撤双计时器 [this+0x278]/[+0x28c]→and [esi+0x20],0xfffffcff 清位 8/9→'Achd' getter FUN_6f53b570（新 4CC 0x41636864·裸 ret 形四 dummy 0,0,1,1）→FUN_6f46f440(host,'Achd')→十槽环逐载 FUN_6f570190(rec,自身位,·,0,0) 卸放＋vt+0x334/vt+0x180 十参/FUN_6f635580/FUN_6f46f180/vt+0x318 通知族→FUN_6f46fbf0(rec,1) sub [esi+0x74]〔0x6f57dc65 增补十 已记〕→槽柄清）／分支B 单载卸放（宿主位卸放·ebx vt+0x180 第三参 0→sub〔0x6f57dda2 增补十 已记〕→计数槽清+dec [+0x7c]+**十计数紧缩链 10 对**（+0x224..+0x248）→归零 FUN_6f573780→槽柄清→vt+0x338(ebx,2)）→**公共尾段转移门**（0x6f57dea4..0x6f57deb2·19 字节钉）＝「入带时非空∧卸后归零」→隐桩〔0x6f57deb2·e8 09 95 00 00〕。〔C〕**FUN_6f582330 体级**＝装载体 722B/255 条 ret 8（thiscall(arg1,arg2)）：早退面（arg1=0 返 0／FUN_6f583230≠0→FUN_6f57e480(this,1)==0 返 0/否则 FUN_6f5897c0 后返 0）→主路径＝入口快照 sete([+0x74]==0)→十槽扫第一个空/不可解析槽→vt+0x32c(arg1) 空桩钩→活旗 =~死亡位（[arg1+0x5c]>>8&1 取反）→'Bmil' getter FUN_6f61bd50（新 4CC 0x426d696c·同裸 ret 形）→FUN_6f46f440(arg1,'Bmil')→非零 FUN_6f471160→活∧[arg1+0x5c]&0x100→abort 返 0→槽柄对经 FUN_6f037350 TRef 门+'lga+' tag 对合自 [rec+0x14/0x18] 写入→arg2 分派三体→FUN_6f4718c0/FUN_6f635580/FUN_6f64e750→FUN_6f46fbf0(arg1,1) **add [esi+0x74]〔0x6f5824f8 增补十 已记〕**→单例走查 [0x6fbe4238]→FUN_6f1c3330→FUN_6f272c50/FUN_6f272610→arg1 vt+0x84→==1 臂 FUN_6f66e700/FUN_6f26ff80/FUN_6f2735e0/FUN_6f3599f0→vt+0x318/FUN_6f46f180(arg1,1,1,0,0)/FUN_6f6715a0/FUN_6f65d220/vt+0x330→[esi+0x20]&0x400 门（置位跳过 FUN_6f40a0a0）→**显支转移门**（0x6f5823c7..0x6f5823d5·19 字节钉）＝「入带时空∧装载后非零」→显桩〔0x6f5823d5·e8 96 6b 00 00〕→尾段 FUN_6f3e4860/FUN_6f676600→FUN_6f57e480(this,1) 零→[host+0x5c]&4→'Adro' 查询（FUN_6f57b390+FUN_6f46f440）→FUN_6f590fd0→返 1；槽复用观察＝[ebp-4] 装载段被改写单例/[ebp+8]/[ebp+0xc] 复用（无空槽路径不经过改写站＝两路 edi 均宿主）。〔D〕**两转移门对偶定谳＝占用 UI 恰在载货计数非零区间绑定**（显桩门 0→非零／隐桩门非零→0·入口快照同 sete 前置）＋隐桩 caller① 门字节复钉（0x6f570160..0x6f57016c 13 字节）与增补九 B 对合。〔E〕**勘误裁定**＝增补十 勘误候选①②字节复核成立（①FUN_6f5899f0=slot16：五表 +0x3c 全=FUN_6f582020/+0x40 全=FUN_6f5899f0；②FUN_6f57dac0=slot195：五表 +0x30c 全同/slot194 基体 0x6f4bea70 `33 c0 c3` 返 0/DevourCargo 0x6f5cc8e0·MeatCargo 0x6f620c70 `b8 01 00 00 00 c3` 返 1 覆写）＋CargoDrop 对照（不在五货运共享网络·五槽值全异）。
- **验证**（纯取证零码；全量未跑〔多窗口令〕）＝探针 `evidence/parsers/probe_render_stub3_ev.py` **156/156 PASS**（站级字节钉＋8 结构断言〔两桩体 10 条/extent/调用站 rel32 解析/vtable 五表五槽/三站原始字节〕；首跑 8 红全为探针自身钉值缺陷〔cmp 编码形 3bd8/rel32 高位笔误 ×2/lea 误作 add/xor 编码 33/prologue 钉长〕，逐笔对照真字节修正＝「自检红先核自己钉值」先例续证）`--write`/`--check` 双跑同哈希 `ed3abb1ad14bb52b85fbb511b25feb938e03f56277d7010cb4c9d9ae10ea7cbc`；摘要 `evidence/summaries/render-stub3-ev.txt`（50 行）；零 cargo 面。
- **登记面**：`docs/evidence/e0264.md`（增补十三·BLOBFILE 自落位前一刻 HEAD blob 纯 LF 尾追加·显式 --base）＋台账本节（BLOBFILE 同口径）＋`docs/tracks/tr-render.md`（前沿行第 111 轮置顶·第 110 轮降前序·BLOBFILE 同口径）＋任务记录 `.zcode/plans/render-stub3-ev-20261216.md`（新件 LF）＋探针/摘要入 evidence/；反汇编全文 `.local/render-stub3-ev/` 留盘不入仓；`EVIDENCE.md`／`TRACKS.md` 索引 token 归收班窗零触碰；`crates/` 零触碰；他窗在途件（盘面 M 与未跟踪件）零触碰零代修零卷入。
- **归属裁定**：沿 R106/R109/R110——COccupUI 触发链上游归 render 台账承载；CAbility 载货/亡者系 slot 共享体网络与 'Achd'/'Bmil' 键业务语义属对局线能力域（本窗只做桩调用语境与字节面，业务名不迁）；Agile/Timer Dispatch 域（R110 沿留①③④）属对局线计时域＝本窗不取原样接转。
- **勘误候选（登记不翻原文·归各归属窗裁定）**＝增补九 A「FUN_6f570480 九计数紧缩（+0x224..+0x248 其余八计数…）」与其自身区间跨 10 dword 张力（本窗 FUN_6f57dac0 分支B 字节实见 10 对紧缩链；FUN_6f570480 本体归其窗复核）。
- **沿留移交（第 112 轮起）**＝①FUN_6f570190（分支A 每载卸放体）全形与业务名②合作体业务名批（call 形态已在档·见 e0264 增补十三沿留②·归能力域窗）③'Achd'/'Bmil' 键业务名（能力数据域）④arg1 记录 +0xc 承载来源（运行期他机）⑤CargoDrop slot195 0x6f5637a0/slot15 0x6f581f60/slot16 0x6f40a4c0 业务面（'Adro' 域窗）⑥R110 沿留①③④（FUN_6f6c5a20 宿主巨体/[Q+0x4c] bit12/FUN_6f031ce0 第二 caller 语境）与 R109 沿留③⑤ 原样接转＝下一棒按台账末节沿留自任接续。

### w44 第112轮（2026-12-16）＝ANIMA-MATRIX-EV 带渲染路 FUN_6f77c280/FUN_6f77cdd0 链记录带身份与回调语义裁定窗：任务面 e0302 第 57 轮未决 1–3 在库已闭裁定（第 59 轮增补整体消费）转对账核转＋顺延取 e0302 未决 13 非采样残面＝c280 事件带迭代器／cdd0 事件施加体／c2f0 相机环对照三体级＋668e0 带渲染入口实参链＋第 62 轮事实㉚相机读法勘误候选（E-0302 域·e0302 增补）
- **任务与号位**：任务书 ANIMA-MATRIX-EV（消费对象＝tr-render 第 58 轮写码沿留「e0302.md 第 57 轮未决 1–3」）；开工 fetch 后 HEAD `5f1a331f`＝调度基点同点；前棒 RENDER-MATRIX-EV（sess_ff434e05·任务书判死）ListSessions=unknown＋ReadSession summary 无产出、git log 本面零落库＝零复活撞车零留盘件；开工第一步对账＝**任务面已被第 59 轮增补（menu-residual-ev-20261127）整体消费**（e0302.md「未决（第 59 轮现行；替换第 57 轮未决 1–4）」；看板臂＝事实⑭、「不继承」臂＝事实⑲、类型分派＝事实⑳）＝按「范围已被并行窗消费」先例转对账核转·余项顺延取第 62 轮未决 13 非采样残面（(a) 采样对拍支与未决 12 运行期真值/像素对拍按任务书排除条款不取、14 精灵路执行面不取、第 61 轮 9 归对局线）；台账末节 HEAD blob 现读＝第 111 轮（RENDER-STUB3-EV·其沿留① FUN_6f570190 本窗不取＝留下一棒）＝顺延取 **R112**（工作树台账 M 形＝BLOBFILE 陈旧基先例·动档以 HEAD blob 重建·显式 --base）；基准哈希 sha256sum 实跑双符（War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`）；行尾口径实测＝e0302/台账 `i/lf w/crlf`（blob 纯 LF）、tr-render `i/lf w/lf`（14 行 CR=0）。
- **查库先行（命中即引零重证）**：E-0279 增补⑥/EV3 执行台③（cdd0 事件分派链执行级全闭：安装 FUN_6f12f960→FUN_6f7782c0 bit7 门、调用 ECX=记录+0x58 交码/EDX=&位置/压参 [ctx+0xd0]、门序、分派器族 6f765130/0x6f76c6f0 'SND' 掩码）＋E-0282（cdd0＝世界对象动画施加体）＋E-0303 第 59 轮增补节（bfe0 ctx 布局）＋E-0313 沿留（668e0/6f766ad0 归型句）＋E-0300（770670 八步体 call 序）＋e0302 第 59/62 轮（事实⑭⑲⑳㉗–㉚、未决列表、落码契约 9–12）＝零 REA job〔桥冷＝零桥 capstone 通道〕。
- **取证面（零桥 PE 直读＋capstone；零 War3.exe 启动/attach 零运行期探针）**：〔A〕**c280 事件带迭代器**＝81B/32 条（bfe0 三栈参 ctx 构造〔ctx+0=动画对象/+4=数据段/+0x44=实例〕→迭代 [数据段+0x80]/[+0x84] 0xdc 步逐记录 cdd0→尾调 cf40＝`or [动画对象+0x54],4` 5B 尾置位体）；〔B〕**cdd0 事件施加体**＝356B/104 条（门序五道：回调 [内容体+0xcc] 非空 0x6f77cde4／bit3 清 0x6f77cdf1／[0x6fb6a7a4] 门控节点旗 bit31 0x6f77ce0b-37／目标节点非空 0x6f77ce6c／eb0+9c60 过 0x6f77ce7a/ba→骨矩阵 [内容体+0xb4]+[记录+0xac]×0x40→世界变换 6f1aaaf0·[0x6fbee648] 栈顶 0x6f77cee4→+骨平移 [+0x34/38/3c]→分派 `call [内容体+0xcc]`(ECX=记录+0x58 事件名, EDX=&位置, 压参 [+0xd0]) 站 0x6f77cf2b）＝体调用目标集恰 {6f789eb0,6f789c60,6f1aaaf0}+1 间接＝**零轨采样调用**（a940/d3d0/d350/d460 四采样体全不在）＝与 E-0279 EV3 执行级读数逐门逐站对合（补钉＝门3 节点旗支/骨矩阵 0x40 步/平移加站/cf40）；〔C〕**c2f0 相机环对照**＝102B/43 条（相机表 [[[ctx+0x48]+8]+i×4]×[[ctx+0x48]+4]＋相机带 [数据段+0x78]+i×0dc 指针解引＋状态槽 [动画对象+0xac]+i×0x38→c560 站 0x6f77c332）＝**相机带与事件带分立**；〔D〕**668e0 带渲染入口薄包装**＝46B/17 条 ret 4（(ECX=&eye, EDX=&target, 栈=尺度)→6f766840 CSpawn 懒建→6f7637e0 残留三实参＝0 路同形第三入口）←唯一调用站 0x6f7706ce∈FUN_6f770670（宿主自身 (ECX,EDX,dt) 直通）←E8 恰 2 站同容器 FUN_6f368480（eye←FUN_6f343150 站 0x6f368785、target←FUN_6f3431c0 站 0x6f368797 两局部向量）；〔E〕**E8 唯一性全谱**＝c280←{0x6f12eca9}/cdd0←{0x6f77c2b5}/c2f0←{0x6f77c230}/cf40←{0x6f77c2c5}/668e0←{0x6f7706ce}/770670←{0x6f368837,0x6f368892}。
- **裁定（登记不翻原文·归 e0302 归属窗）**＝第 62 轮事实㉚「cdd0＝逐相机体·CAMS 在用带渲染路」不成立（带渲染路派发模型事件、相机带归事实㉒ 精灵路链；与 E-0279 执行级互证）＋勘正候选④「事实㉒ 漏 cdd0 间接回调写站」撤回候选（[内容体+0xcc]＝事件分派回调非 CCamera 轨写站·事实㉒ 轨写站全集维持三站）＋「CCamera=[动画对象+0xd0]」勘误候选（+0xd0＝安装期参数·E-0279 EV3）＋未决 13 (a) 溶解（cdd0 零轨采样·无对拍对象）/(b)(c)(d) 闭＋E-0313 沿留「668e0 环境子系统推进体」归型句半边勘误候选（归 e0313 域）。
- **验证**（纯取证零码；全量未跑〔多窗口令〕）＝探针 `evidence/parsers/probe_anima_matrix_ev.py` **126/126 PASS**（站级字节钉＋结构断言〔三体 extent/调用目标集/零清带/尾置位体〕＋E8 全谱唯一性；首跑 2 红全自身钉值缺陷〔c280 this 钉按索引未按地址/bfe0 disp8 切片 h[4:6] 误 h[4:8]〕逐笔修正＝「自检红先核自己钉值」先例续证）`--write`/`--check` 双跑同哈希 `1faf4e3bb3a4df242474a1167122db283b062b67107a14d9caf427066a8582c3`；摘要 `evidence/summaries/anima-matrix-ev.txt`；零 cargo 面。
- **登记面**：`docs/evidence/e0302.md`（增补·事实㉜–㉟＋裁定与勘误候选＋未决增量·BLOBFILE 自 HEAD blob 纯 LF 尾追加·显式 --base）＋台账本节（BLOBFILE 同口径）＋`docs/tracks/tr-render.md`（前沿行第 112 轮置顶·第 111 轮降前序·BLOBFILE 同口径）＋探针/摘要两新件＋任务记录 `.zcode/plans/anima-matrix-ev-20261216.md`（新件 LF）＝工作件留 `.local/anima-matrix-ev/` 不入仓＝`EVIDENCE.md`／`TRACKS.md` 索引 token 归收班窗零触碰＝`crates/` 零触碰＝他窗在途件（盘面 M 与未跟踪件）零触碰零代修零卷入。
- **沿留移交（第 113 轮起）**＝①R111 沿留①（FUN_6f570190 分支A 每载卸放体全形与业务名）现态维持待领②FUN_6f76ef80/FUN_6f343150/FUN_6f3431c0 三体（FUN_6f368480 容器内 eye/target 生产与轮前站）语义按需③FUN_6f766ad0（668e0 邻体·E-0313 归型句另一半）归型归 e0313 域④e0302 未决 12/14＋第 61 轮 9–11 现态维持（12 运行期他机、9 归对局线）⑤R110 沿留与 R109 沿留其余项原样接转＝下一棒按台账末节沿留自任接续。

### w44 第113轮（2026-12-16）＝SPRITE-UNLOAD-EV 每载卸放发射体 FUN_6f570190 全形与业务名窗：消费 R112 沿留移交①（R111 沿留① 现态维持待领件·增补十三只转录 256B 头段）＝体全形逐站定谳＋'Amed'（0x416d6564）新 4CC getter＋被调面 11 体尾 ret 形与在档身份 join（E-0250 软浮点乘／E-0310 Q2·AEbl join）＋caller 全谱 E8 恰 15 站/11 容器（CargoDrop vt+0x418 体·DevourCargo slot196 在档 join）（E-0264 域·e0264 增补十四）
- **任务与号位**：任务书 SPRITE-UNLOAD-EV（消费对象＝worldrender 台账 R112 沿留移交①＝R111 沿留① 现态维持待领件·增补十三沿留①）；开工 fetch 后 HEAD `5582c23e`＝调度基点同点（AUDIO-TAIL-EV audio 台账轮 54）；台账末节 HEAD blob 现读＝第 112 轮（ANIMA-MATRIX-EV bf39126b）＝按「末节现读顺延」取 **R113**（工作树三共享档 M 形＝BLOBFILE 陈旧基先例·动档以 HEAD blob 重建·显式 --base）；基准哈希 sha256sum 实跑双符（War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`）；行尾口径实测＝台账/e0264 `i/lf w/crlf`（blob 纯 LF）、tr-render `i/lf w/lf`；R112 沿留③（FUN_6f766ad0 归型句·归 e0313 域）④（e0302 未决 12/14＋第 61 轮 9–11）不取原样接转、沿留②（FUN_6f76ef80/FUN_6f343150/FUN_6f3431c0 三体语义·按需）额度节约令移交沿留。
- **查库先行（命中即引零重证·python 字节级全库普查）**：e0264 增补七 续轮追记①②（裸 ret 栈参共享形在档句「四 dummy 由外层 FUN_6f46f440 ret 0x14 一并回收」＋FUN_6f46f440＝4CC 分派单元字段 getter 正名 937 E8 callers）／增补八 C（FUN_6f038ae0 host-fallback）／增补九 A（CAbility 载货实例域布局 +0x7c/+0x84/+0x224..+0x274/+0x30 host·FUN_6f56d4f0＝CargoDrop vt+0x418 体·FUN_6f56fd80 三 slot 共享下游）／增补九 B（FUN_6f56feb0 订单带体·FUN_6f053660 阈 [0x6fbea88c] 比较语境）／增补十 D（FUN_6f57b390 'Adro' getter·FUN_6f57dac0 slot195）／增补十三（256B 头段·'Achd'/'Bmil' 键族沿留）／增补五（安装体 [ebx+0x50] 三读→FUN_6f3f6920 同族语境）／E-0002（RTTI）／E-0250（FUN_6f0527e0 软浮点乘签名 ECX=dst,EDX=a,栈=b）／E-0310（FUN_6f3f6920＝AbilityDataLevel Area 取值体 Q2 89B·FUN_6f634b40＝'AEbl' CAbilityBlink 合法落点行）／E-0255（FUN_6f532140 resolve 家族）／E-0258（FUN_6f564c90 harvest vt+0x2fc）／R107 occup-order-ev（FUN_6f5c8b30＝CAbilityDevourCargo slot196 RTTI 表·FUN_6f5712c0/FUN_6f053660 call 形态）；零在档真新体七件＝FUN_6f3dc6a0/FUN_6f359ff0/FUN_6f49db10/FUN_6f4aee40/FUN_6f564a40/FUN_6f564b80/FUN_6f571400＋'Amed'（0x416d6564）。零 REA job〔桥冷＝零桥 capstone 通道〕。
- **取证面（零桥 PE 直读＋capstone；零 War3.exe 启动/attach 零运行期探针）**：〔A〕**FUN_6f570190 全形**＝[0x6f570190,0x6f570337) 423B/159 条·thiscall 5 栈参 ret 0x14（arg1=rec·arg2=&x·arg3=&y 分立单 dword·arg4=范围门跳过旗·arg5 死参全体零读）·尾垫 cc×9＋邻函数 FUN_6f570340 真入口＝站级链：host=[this+0x30]+FUN_6f038ae0 兜底→[host+0x5c]&0x100 门→'Adro'/'Amed' 双查询（四 dummy 共享形）→双能力门〔[ability+0x3c]>0 或 vt+0x268(ability,0)==0 拒〕→主路径三静默门〔[host+0x1ec]==0／arg1=0／[arg1+0x5c]&0x100〕→位源解引→FUN_6f359ff0()（arg1 槽复用）→FUN_6f634b40(&x,&y) 合法落点计算器→FUN_6f030840(ecx=1)→**FUN_6f3dc6a0 12 参发射**（ecx=单位·edx=[单位+0x30]·栈 {&x×3, 0, 计算器×2, 1, 1, sete 旗×2, -1×2}·ret 0x30 自清·真新体）→FUN_6f030840(ecx=0)→FUN_6f053660/FUN_6f3f6920(this,[this+0x50])／arg4 门→FUN_6f0527e0＝Area²→comiss ja→0x4c→写回 *arg2/*arg3→ret 0；〔B〕**返回语义**＝0 成功（含写回＝调整后落点回传）/0x4c 被拒/静默 0 与成功同码（caller 归一同作「已执行」·订单带体死载支 FUN_6f5712c0 预填位同构实证）＋**'Amed'（0x416d6564）新 4CC**（FUN_6f61ba60 6B getter `b8 64 65 6d 41 c3`·尾垫 cc×6）＋裸 ret 栈参共享形闭环补证（四 dummy+imm 恰＝FUN_6f46f440 五栈参被调自清）；〔C〕**caller 全谱**＝E8 恰 15 站/11 容器（cc 垫+558bec 序言验证·在档 join 五件：FUN_6f56d4f0＝CargoDrop vt+0x418 体／FUN_6f5c8b30＝DevourCargo slot196／FUN_6f532140 resolve 家族／FUN_6f564c90 harvest vt+0x2fc／FUN_6f56fd80 三 slot 共享下游·零在档五件：FUN_6f49db10/FUN_6f4aee40/FUN_6f564a40/FUN_6f564b80/FUN_6f571400）＋两在档 caller 站级装配与返回消费（分支A 站窗 0x6f57dbb4..0x6f57dbda 38 字节钉·neg/sbb/inc 归一 flag=1 iff 返 0→rec vt+0x180 第三参 0x6f57dc02；订单带体 rec 位 0x100 支 FUN_6f5712c0 预填位→静默 0→后续仍执行）＝范围域闭合读法（FUN_6f3f6920 Area 取值→FUN_6f0527e0 Area²→comiss ja 拒·arg4 门控）。
- **验证**（纯取证零码；全量未跑〔多窗口令〕）＝探针 `evidence/parsers/probe_sprite_unload_ev.py` **101/101 PASS**（站级字节钉＋extent/条数/调用站 rel32 解析/E8 全图普查恰 15/容器序言与 cc 垫/被调尾 ret 形 11 体/'Amed' getter 字节与尾垫；首跑 19 红全自身钉值缺陷〔读长×12/bare ret 期望形 None vs ''×6/分支A 站窗长/INS_D 误用〕逐笔真字节修正＝「自检红先核自己钉值」先例续证）`--write`/`--check` 双跑同哈希 `1f4d12769ff16398cf15e8ce1bb763deb08c2a251c20bfde166b1dd8906dee4a`；摘要 `evidence/summaries/sprite-unload-ev.txt`（62 行纯 LF）；零 cargo 面。
- **登记面**：`docs/evidence/e0264.md`（增补十四·BLOBFILE 自落位前一刻 HEAD blob 纯 LF 尾追加·显式 --base）＋台账本节（BLOBFILE 同口径）＋`docs/tracks/tr-render.md`（前沿行第 113 轮置顶·第 112 轮降前序·BLOBFILE 同口径）＋任务记录 `.zcode/plans/sprite-unload-ev-20261216.md`（新件 LF）＋探针/摘要入 evidence/；反汇编全文 `.local/sprite-unload-ev/` 留盘不入仓；`EVIDENCE.md`／`TRACKS.md` 索引 token 归收班窗零触碰；`crates/` 零触碰；他窗在途件（盘面 M 与未跟踪件）零触碰零代修零卷入。
- **归属裁定**：沿 R106/R109/R110/R111——COccupUI 触发链上游归 render 台账承载；CAbility 载货/亡者系 slot 共享体网络与 'Achd'/'Bmil'/'Amed' 键业务语义属对局线能力域（本窗只做发射语境与字节面，业务名不迁）；FUN_6f3dc6a0 12 参发射体与 0x4c 失败码语义归被调/运行期域沿留。
- **沿留移交（第 114 轮起）**＝①被调面余留体级（FUN_6f3dc6a0 真新体/FUN_6f359ff0 真新体/FUN_6f053660 距离量/FUN_6f030840 业务名与 [0x6fbb82bc] 上下文/FUN_6f5712c0 死载位源/FUN_6f634b40 就地改写）②caller 容器体级待领五件（FUN_6f49db10/FUN_6f4aee40/FUN_6f564a40/FUN_6f564b80/FUN_6f571400）＋在档容器按需③0x4c 失败码业务义④字段域（[host+0x1ec]/[ability+0x3c]/[ability+0x50] 读站 0x6f5702f2/[host+0x5c] bit8/[rec+0x5c] bit12/vt+0x268/rec vt+0x180 十参体）⑤'Amed' 键业务名（能力数据域·e0169 串址面）⑥R112 沿留②③④⑤原样接转＝下一棒按台账末节沿留自任接续。

### w44 第114轮（2026-12-16）＝RENDER-TAIL2-EV 精灵路宿主矩阵生产体执行闭合＋精灵四体族面窗：任务面＝e0302 未决 14〔R113 沿留⑥ 接转＝第 62 轮事实㉙「生产体（钉值级，未执行）」〕＝两全量体 uc_emu32 真字节执行闭合＋四体族 RTTI 定谳（CSpriteMini_/CSpriteUber_ × 全量/轻量）＋FUN_6f12f7e0 caller 全谱精化＋门 2^-22 执行级定谳（E-0302 域·e0302 增补·未决 14 闭）

- **任务与号位**：任务书 RENDER-TAIL2-EV（消费对象＝render 线沿留 e0302 未决 14·任务书快照「R113 顺延取号」）；开工 fetch 后 origin/main `7b7c7178`（开工时 HEAD `6b35c159`＝班中三窗先落 2cb4fc3e/a74f163a/7b7c7178＝**SPRITE-UNLOAD-EV R113 已落库**＝按「先落库保号、后到让号」本窗让号改取 **R114**〔台账末节现读 R113＝SPRITE-UNLOAD-EV·其沿留⑥ 明示接转 e0302 未决 12/14＝本窗面在链成立〕；班中再落 b5164e27＝BATTLE-TAIL2-EV battle 台账＝与本窗三共享档零交集）；前身窗 RENDER-TAIL-EV（sess_b7787344·任务书判死）ListSessions+ReadSession 核＝死在开工段零提交零留盘件＝本窗安全接棒；基准哈希 sha256sum 实跑双符（War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`）；行尾口径实测＝e0302/台账 `i/lf w/crlf`（blob 纯 LF）·tr-render `i/lf w/lf`（14 行 CR=0）·工作树共享档 M 形＝BLOBFILE 陈旧基先例（四条在途 M 档经 `git diff --ignore-cr-at-eol` 判归属后按检出形回写同步·ff 到 7b7c7178）＝动档以 HEAD blob 真身重建·显式 --base。
- **查库先行（命中即引零重证）**：e0302 第 62 轮事实㉗㉘㉙㉚（生产体钉值级「未执行」原句在档·辅助体执行读数在档·FUN_6f12f410 不可达在档·带渲染路 FUN_6f12f7e0 在档）＋第 112 轮增补（c280/cdd0＝事件带迭代/施加体·相机带与事件带分立·未决 13 闭）＋E-0279 EV3 执行级＋E-0313 沿留归型句＝零 REA job〔桥冷＝零桥 capstone＋uc_emu32/unicorn 执行台通道〕。
- **取证面（零桥 PE 直读＋capstone＋uc_emu32 真字节执行台；零 War3.exe 启动/attach 零运行期探针）**：〔A〕**调用全谱**＝FUN_6f12f3b0 E8 恰 3 站 {0x6f12f467∈FUN_6f12f410〔第 62 轮已判不可达〕, 0x6f182199, 0x6f18242b}＝事实㉙ 独立复证；FUN_6f12f7e0 E8 恰 5 站 {0x6f1822e8, 0x6f1825bd, 0x6f1826b0, 0x6f1827e6, 0x6f76385a∈FUN_6f7637e0}＝精灵家族四站新钉；FUN_6f137170 E8 恰 5 站（含两轻量体站 0x6f18265f/0x6f182795·0x6f76c877 宿主未逐）；FUN_6f1ab240 E8 10 站（两全量体站在册·余 8 站未逐）；〔B〕**四体族 RTTI**＝CSpriteMini_（vt 基 0x6f9646f4·COL 0x6fa743b0）slot3=FUN_6f1820c0/slot4=FUN_6f1825e0、CSpriteUber_（vt 基 0x6f9647bc·COL 0x6fa7445c＝事实㉙ 对合）slot3=FUN_6f182300/slot4=FUN_6f1826c0·每体恰 2 dword＝主虚表＋副虚表成对（全量@N·轻量@N+4 相邻形·Mini {0x6f964700,0x6f9648e0}/Uber {0x6f9647c8,0x6f964868}/轻 Mini {0x6f964704,0x6f9648e4}/轻 Uber {0x6f9647cc,0x6f96486c}）；〔C〕**生产段执行闭合**＝两全量体真字节跑（替身只落旁支＝62 轮同款清单·FUN_6f139ae0 push-0 对矩阵只读钉在档）→FUN_6f12f3b0 实收 (ECX=owner, EDX 12 浮点＝{9×3×3, 3×位置} 位级)→FUN_6f12f0a0 带基＝行×[精灵+0x94]/[精灵+0xe8] 平移不动（真 FUN_6f1ab240 跑出）＋栈参 (尺度,&eye,&target)·eye/target＝轨 #7/#8 链闭→FUN_6f12f7e0 实收裸生产矩阵·arg=0.0 反例门闭＝|栈arg|≥2^-22 执行级定谳（0x6f95a884=2^-22·0x6f950d84=0.0f 四体门同一·0x6f95668c=1000.0f·0x6f95a890=abs 掩码）＝体副作用 [精灵+0x28]|=0x200000·返回 eax=FUN_6f139ae0 结果（Mini [ebp-0x1c]/Uber [ebp-4] 回读）；〔D〕**辅助体全形**＝FUN_6f137170 27 条 ret 4（9 拷贝＋平移三清＝12 浮点布局定谳）／FUN_6f1ab240 34 条 ret 4（{f0-2}×s0/{f3-5}×s1/{f6-8}×s2·平移不动）；〔E〕**轻量两体**＝生产＋FUN_6f12f7e0 直达 ret 4·零 FUN_6f12f3b0/FUN_6f12f0a0/FUN_6f139ae0（负钉＋执行级零命中）·Uber 轻量体同有 [esi+0x94] 分支；〔F〕**Uber 全量尾支**＝[edi+0x74]≥0→FUN_6f12f4c0(ECX=owner, 栈=(&[edi+0x168], 掩码位→1/2/4)) 站 0x6f182580（替身零触＝沿留）＋布局注记＝Uber [+0x74] 门落在 Mini 面 3×3 区 [+0x64,+0x88) 内＝两类别 +0x64..+0x87 域互斥（探针种植碰撞实证·字段域沿留）。
- **验证**（纯取证零码；全量未跑〔多窗口令〕）＝探针 `evidence/parsers/probe_render_tail2_ev.py` **91/91 PASS**（S0 身份 1＋S1 静态 46＝E8 全谱 4/虚表 dword 与槽 6/RTTI 2/生产段与尾段站级钉 26/辅助体全形 4/门常数 4/轻量负钉 2/FUN_6f139ae0 只读 5〔约数〕＋S2 执行 36＝Mini 全量 9/门反例 2/Uber 全量 8/轻量两体 4〔含探针断言计数器〕；首跑 80/91 起四轮 19 红全自身钉值缺陷〔规整文本空格剥离族/copy33 序对索引错位/rowscale 条数手数 31≠34/操作数侧取反/+0xc0 种植 +10 偏移族/位移渲染 disp<10 十进制·disp=0 无段/种植字段碰撞 +0x64 面踩 [+0x74]〕逐笔真字节修正＝「自检红先核自己钉值」先例续证）`--write`/`--check` 双跑同哈希 `3134840a0c06b57deb4c1cbed79126f235f050623742de7f9cd70546d581f3ef`；摘要 `evidence/summaries/render-tail2-ev.txt`（65 行纯 LF）；零 cargo 面；内存护栏＝跑前 commit 余量 30.6GB（≥10GB 令）·单进程五次 Machine 顺序跑·无未知循环界链。
- **登记面**：`docs/evidence/e0302.md`（增补·事实㊱–㊳＋未决 114 增量·BLOBFILE 自落位前一刻 HEAD blob 纯 LF 尾追加·显式 --base）＋台账本节（BLOBFILE 同口径）＋`docs/tracks/tr-render.md`（前沿行第 114 轮置顶·第 113 轮降前序·BLOBFILE 同口径）＋任务记录 `.zcode/plans/render-tail2-ev-20261216.md`（新件 LF）＋探针/摘要入 evidence/；反汇编全文 `.local/render-tail2-ev/` 留盘不入仓；`EVIDENCE.md`／`TRACKS.md` 索引 token 归收班窗零触碰；`crates/` 零触碰；他窗在途件（盘面 M 与未跟踪件）零触碰零代修零卷入。
- **归属裁定**：沿 R106–R113——精灵绘制家族执行语境归 render 台账承载；CSpriteMini_/CSpriteUber_ 类与槽域业务语义属对象/资产域（本窗只做生产体与调用语境字节面）；FUN_6f12f4c0 事件/声效提交语义归音频/对局事件域窗（本窗替身零触）。
- **勘误候选（登记不翻原文·归 e0302 归属窗）**＝第 62 轮事实㉚ FUN_6f12f7e0 caller 清单「带渲染每条目」精化为全谱 5 站（带渲染 1＋精灵家族 4·精灵侧宿主矩阵＝裸生产矩阵非条目基·门 |栈arg|≥2^-22）。
- **沿留移交（第 115 轮起）**＝①FUN_6f12f4c0 事件/声效提交体语义（Uber 全量尾 [edi+0x74]≥0 支·替身零触）②FUN_6f137170 站 0x6f76c877 宿主体（0x6f76 域按需）③FUN_6f1ab240 E8 余 8 站逐站（按需）④副虚表类归属与主副表 slot 映射（0x6f9648dc/0x6f964864 邻域无 COL）⑤Mini 面 +0x64..+0x87 与 Uber [+0x74] 域互斥的字段域语义（对象域窗）⑥e0302 未决 12 维持（运行期他机）＋R113 沿留①–⑤（被调面余留体级/caller 容器五件/0x4c 失败码/字段域/'Amed' 键）与 R112 沿留②⑤ 原样接转＝下一棒按台账末节沿留自任接续。
### w44 第115轮（2026-12-16）＝RENDER-TAIL-EV 被调面余留六体＋发射核 FUN_6f3dc4d0 全形窗：消费 R113 增补十四沿留①（R112 沿留链现读顺延第一未闭件·调度续跑令接续班）＝转发壳/发射核/谓词/距离量/旗 setter/双表随机落点源/地形高度采样器六体全形＋FUN_6f570190 尾段精化三件＝信封真形勘误候选·0x4c 成因精化·范围门恒过与恒等回写（E-0264 域·e0264 增补十五）

- **任务与号位**：任务书 RENDER-TAIL-EV 续跑令（首班 4ba7de47 对账核转零触碰退班＝任务面 R112 沿留① 已被 SPRITE-UNLOAD-EV R113 全量消费·同简报窗 RENDER-TAIL2-EV 在做；续跑令到达后现读台账真身末节＝第 114 轮（RENDER-TAIL2-EV 64506dd1·R113 沿留⑥ 已闭）＋sess_43a87caf ListSessions/ReadSession 核＝idle 停轮＝按「R112 沿留链现读顺延第一未闭件」取 **R115**＝R113 增补十四沿留①；R113 沿留②–⑤与 R114 沿留①–⑥原样接转见沿留节）；开工段基准哈希双符核过（War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`）；落位前一刻 HEAD blob 真身重建三共享档（BLOBFILE·显式 --base）；班中他窗高频落库（77364d7a/3ca38b1d 等）逐笔 fetch 对账与本窗三档零交集；零 REA job〔桥冷＝零桥 capstone 通道〕。
- **查库先行（命中即引零重证）**：E-0254 L160（软浮点原语族正名）＋E-0310 L431（6f0528b0 参指针用法）＋E-0231 L186/189/212（DAT_6fbb82bc 全局管理器单例·DAT_6fbb81d4 tick 对·JASS 带域序）＋e0254 L73（mgr[0x1b..0x20] 装载上下文＝+0x6c..+0x80 join）＋E-0257 L114（FUN_6f675f70/FUN_6f76e560）＋e0264 L51（FUN_6f76e560 地形高查取·E-0259）＋E-0314 L20（GetTerrainCliffLevel 链）＝零在档真新体仅 FUN_6f3dc4d0（本窗首录）。
- **取证面（零桥 PE 直读＋capstone；零 War3.exe 启动/attach 零运行期探针）**：〔A〕**FUN_6f3dc6a0 转发壳**＝89B/35 条 ret 0x30＝arg2/arg3 双 8 字节拷贝→14 参转发 FUN_6f3dc4d0（自身零读 ecx/edx＝寄存器直穿）·E8 恰 2 callers {0x6f4acfcd 第二发射站新发现, 0x6f5702a8}；〔B〕**FUN_6f3dc4d0 发射核（真新体）**＝449B/159 条 ret 0x38＝this=ecx 单位·edx=[单位+0x30]→vt+0xec→六 dword 局部→信封（cb=0x6f41bf00 函数指针·arg13/14=-1 兜底 0/0x20 cmove）→**vt+0xdc 两阶段（返零＝拒）**→源==调点三分量全等安静返 0·不等 buf2 改写重发→接受支＝FUN_6f46f330(0x6f40e800 函数指针,0)＋FUN_6f6715a0＋unit vt+0x180 十参＋or/and [unit+0x20] bit23 环旗＋FUN_6f6338e0(-1,-1)＋FUN_6f662cc0(1)＋FUN_6f633980＝返 1；〔C〕**FUN_6f359ff0 谓词**＝28B＝FUN_6f34f3a0(1,0)→[+0x288]!=0·E8 恰 4；〔D〕**FUN_6f053660 距离量定谳**＝930B/328 条 ret 4＝早退全等→0·异或取幅/指数场/FUN_6f052b50 归一×2→移位开方族·E8 恰 34；〔E〕**FUN_6f030840 正名**＝12B `[mgr+0x88]=ecx` 旗 setter·E8 恰 4（0x6f4af8xx 同构第二簇）；〔F〕**FUN_6f5712c0 双表随机偏移落点源**＝308B/102 条 ret 8＝四轮 6f675f70(edx=0xb)×[0x6fbb8250]−[0x6fbea898]→FUN_6f030eb0(栈={2,0}) 区域门→败支乙表重掷→双出口 [ebx]=s2/[edi]=s4·四表址全 BSS 运行期槽·E8 唯一 caller 0x6f56ffdd∈FUN_6f56feb0；〔G〕**FUN_6f634b40 地形高度采样器正名**＝135B/48 条 bare ret＝[x]−mgr[+0x6c/0x70]→×(1/32f) 指数场−5 幻术（机械对拍 5 向量内嵌：1.0→0.03125 等·underflow 冲零）→FUN_6f052f30 朝零截断（|x|<1→0 快路补钉）→FUN_6f76e560(ix,iy,0) 地形高查取·**零间接存储＝不就地改写**·E8 恰 28＝勘误候选「合法落点计算器」正名；〔H〕**FUN_6f570190 尾段精化三件**＝信封真形 {&pt×3,0,高度×2,1,1,sete_al,-1,[esi+0x30],-1}（R113 漏 [esi+0x30] 站＝勘误候选）＋`cmove edi,0x4c`＝发射核返 0 双义 no-op/拒收（返 1 才走主路径＝0x4c 成因精化）＋范围门两对点恒等→6f053660 写 0→门恒过·写回＝恒等回写（「调整后落点回传」勘误候选·调整在核内 buf2 不上传）；〔I〕**FUN_6f675f70 伸位**＝103B·(ecx=&out,edx=槽号) 裸 ret·[0x6fbb81d4/1d8] tick 对·FUN_6f8806a0 JASS 带随机核·返 &out（无参读法精化）。
- **验证**（纯取证零码；全量未跑〔多窗口令〕）＝探针 `evidence/parsers/probe_render_tail_ev.py` **153/153 PASS**（站级字节钉＋extent/条数/尾垫/ret 形/E8 全谱恰数/零间接存储/零栈参/BSS 四址未映射断言＋×(1/32f) 机械对拍内嵌；三跑收敛 29 红全自身钉值缺陷〔读长切短族/ja 基址/复合表达式/期望串尾段/heredoc 反斜杠一笔〕逐笔真字节修正）`--write`/`--check` 双跑同哈希 `aa42be2ecb052dcc6e20f09d82a0b29b1b77d3358763dde7173d319b6ececfb9`；摘要 `evidence/summaries/render-tail-ev-20261216.txt`（6 行纯 LF）；零 cargo 面。
- **登记面**：`docs/evidence/e0264.md`（增补十五·BLOBFILE 自落位前一刻 HEAD blob 纯 LF 尾追加·显式 --base）＋台账本节（BLOBFILE 同口径）＋`docs/tracks/tr-render.md`（前沿行第 115 轮置顶·第 114 轮降前序·BLOBFILE 同口径）＋探针/摘要入 evidence/＋任务记录 `.zcode/plans/render-tail-ev-20261216.md`（追记）＝反汇编全文 `.local/render-tail-ev/` 留盘不入仓；`EVIDENCE.md`／`TRACKS.md` 索引 token 归收班窗零触碰；`crates/` 零触碰；他窗在途件（盘面 M 与未跟踪件）零触碰零代修零卷入。
- **归属裁定**：沿 R106–R114——发射核 vt+0xdc/vt+0x180 槽宿主语义与订单/移动业务面归对象域窗；CAbility 载货/亡者系业务语义与 'Amed' 键名归对局线能力数据域（本窗只做被调面形体与字节面）；0x4c 失败码业务义归运行期/对局域沿留。
- **勘误候选（登记不翻原文·归各归属窗裁定）**＝①R113 括记「sete 旗×2, -1×2」漏 [esi+0x30] 站（12 参计数不变·e0264 增补十四②）②R113「写回＝调整后落点回传」（真＝恒等回写·调整在核内 buf2）③R113「comiss ja→0x4c→写回」序（真＝ja→0x6f5701fd 0x4c 早退·写回独立站）④R113「FUN_6f634b40 合法落点计算器」正名「地形高度采样器」⑤R113「FUN_6f675f70()」无参读法精化 (ecx=&out,edx=槽号)。
- **沿留移交（第 116 轮起）**＝①R113 沿留②原样（caller 容器体级五件 FUN_6f49db10/FUN_6f4aee40/FUN_6f564a40/FUN_6f564b80/FUN_6f571400＋在档容器按需）＋本窗新增 0x6f4acfcd 发射站宿主容器与 0x6f4af8xx 同构第二簇体级（按需·疑同族 sibling）②0x4c 失败码业务义（字节机制本窗闭·业务义运行期/对局域）③R113 沿留④字段域原样（vt+0xdc/vt+0x180 槽宿主语义归对象域窗）④'Amed' 键业务名（能力数据域·e0169 串址面）⑤R114 沿留①–⑤原样接转（①FUN_6f12f4c0 归音频/对局事件域窗②0x6f76c877 宿主③FUN_6f1ab240 余 8 站④副虚表类归属⑤Mini/Uber 字段域互斥）＋R112 沿留②⑤原样＋FUN_6f04efb0/FUN_6f8806a0 体级按需＝下一棒按台账末节沿留自任接续。

### w44 第116轮（2026-12-16）＝RENDER-MATRIX-EV 对账核转＋增量窗：任务面 e0302 未决 12–14 静态面被 R112/R114 先后消费裁定（三窗独立探针互证全对合）＋五笔增量＝带归属第三证（相机带构造体 FUN_6f7850b0 写入字段全集与 cdd0 所读不相交＋工厂 FUN_6f7855c0 双带分开预分配）／FUN_6f76f9b0 只读相机驱动全形（未决 12 静态面收口补强）／回调安装 EDX 站级（0 站＋两参数化站＋FUN_6f0a3a10 参数化安装体 17 上游站表）／FUN_6f12f0a0 movdqu 写字段与 E8 恰 10 站／精灵字段写方普查（+0x88 setter＋SIMD 负结论）（E-0302 域·e0302 对账核转＋增量节·R115 让号实录）

- **任务与号位**：任务书 RENDER-MATRIX-EV（调度基点 HEAD=269194a9·消费对象＝tr-render 第 58 轮写码沿留「e0302.md 第 57 轮未决 1–3」顺延指令「已被消费则取未决 12–14」）；开工 fetch 后 HEAD=269194a9 同点＝查库先行定谳第 57 轮未决 1–3 已被第 59/61/62 轮消费（e0302 现读）＝顺延取未决 12–14 静态面并完成零桥取证全流程（探针 218/218 双跑同哈希）＝**收班前现读台账末节已至第 114 轮＝任务面被 R112（ANIMA-MATRIX-EV bf39126b·未决 13 全部）/R114（RENDER-TAIL2-EV 64506dd1·未决 14 执行闭合）先后消费**＝按「范围已被并行窗消费」先例转对账核转＝班中收班前现读又落 RENDER-TAIL-EV R115（被调面六体·R113 沿留①消费·e29f6e9d）与本窗增量零交集＝按「先落库保号、后到让号」本窗让号改取 **R116**（工作树三共享档 M 形陈旧基＝BLOBFILE 先例·动档以 HEAD blob 真身重建·显式 --base）；基准哈希 sha256sum 实跑双符（War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`）；行尾实测＝e0302/台账 `i/lf w/crlf`（blob 纯 LF）、tr-render `i/lf w/lf`。
- **竞速复盘（登记）**：R112 开工对账曾判本窗「任务书判死」（sess_ff434e05 ListSessions=unknown＋ReadSession 无产出＋git log 本面零落库）＝实况＝本窗慢速长跑在途未死、独立完成零桥全流程＝两窗同面并行、独立读数逐站对合全同（c280 32 条/cdd0 104 条/c2f0 43 条/137170 27 条同 extent 同站级；FUN_6f12f3b0 恰 3 站/FUN_6f12f7e0 恰 5 站/四体主副虚表 dword 四值逐点相同）＝「判死须三证齐」配方再证（updatedAt 停滞＋不可达＋产出未落库——unknown 快照≠死）＝本窗复核探针并存归档为 R112/R114 独立验证件（probe_battle_tail_ev.py 先例）。
- **增量（五笔·主面零重复落库）**＝①**带归属第三证**：相机带构造体 FUN_6f7850b0 全形（59 条 [0x6f7850b0,0x6f785163) ret 8·唯一 caller=0x6f775066∈FUN_6f775040）＝带容器 {[数据段+0x78] 基,+0x7c 计数++}·记录写入字段全集 {+4,+0x70..0x7b,+0x7c,+0x98,+0xb4..0xbf,+0xc0}（事实㉒ 字节复钉）**与 cdd0 所读 {+0xac,+0xc4..+0xd8} 不相交**＋工厂 FUN_6f7855c0 同对象双带分开预分配（vt 0x6fa5d038·附件带 FUN_6f7879b0 站 0x6f7857b3/相机带 FUN_6f787c20 站 0x6f78587e）＋实例拷贝体 FUN_6f784350 同构（站 0x6f7843a4/0x6f7843e1）②**FUN_6f76f9b0 全形 55 条**＝带渲染路只读相机（FUN_6f18ea90 读轨 8/7 站 0x6f76f9cc-ff→FUN_6f190160→FUN_6f7637e0 带渲染→FUN_6f199dd0/6f19a2f0·零 CCamera 写站·E8 恰 2 站 {0x6f2d8150,0x6f2d843b}∈FUN_6f2d8110）＝相机带运行期唯一采样写方 c560（事实㉒ 三站复钉 0x6f77c62d/c6b5/c6ed）的静态面收口补强（12 执行面仍归他机）③**回调安装 EDX 站级**：FUN_6f186d30 七站三站新钉＝FUN_6f4d0ebf∈FUN_6f4d0c60 EDX=0（xor edx,edx）/FUN_6f33df0c∈FUN_6f33def0 EDX=[ebp+0x1c]/FUN_6f0a3af3 EDX=[ebp+0x10]∈**FUN_6f0a3a10 参数化安装体**（[[ECX+0x178]] 解引用→FUN_6f186d30·E8 恰 17 上游站表在摘要 S6c）＝回调目标全集 {0x6f765130×4, 0x6f76c6f0, 0, 参数化}＝事件回调族·无相机专用安装站④**FUN_6f12f0a0 写字段与 caller 表**＝[模型+0x64..0x93]←EDX 十二浮点 movdqu 形（站 0x6f12f0f3＋尾段两站）·E8 恰 10 站 {0x6f0a4584,0x6f0a6db8,0x6f12f25a,0x6f12f2d8,0x6f1822ab,0x6f18253d,0x6f74e9f2,0x6f74ea54,0x6f752f7e,0x6f763850}＋带渲染环 FUN_6f7637e0（55 条）条目双站钉（FUN_6f12f0a0/FUN_6f12f7e0 两站 EDX=条目 0x6f763842/58·步长 0x3c 站 0x6f763877）⑤**精灵字段写方普查**＝+0x88 位置 setter FUN_6f184910（9 条 ret 4·E8 callers=0＝虚表通道）＋区域 [0x6f181000,0x6f188000) mov 形 +0xc0/c4/c8 写站 0·SIMD 形 disp∈{0x88,0x90,0xc0,0xc8,0x108,0x10c,0x110} 恰 1 站（setter 本体）⇒uber +0xc0/+0x108 直接写方未穷尽登记（非负结论·归对象域窗＝R114 沿留⑤ 写方面）＋cdd0 记录定位块 {+0xc4 起 0x18 字节·+0x14=+0xd8 哨兵/+4=+0xc8/+0xc=+0xd0}＝FUN_6f789eb0 ctx 对合（第 61 轮未决 10 记录侧旁证）。
- **验证**（纯取证零码；全量未跑〔多窗口令〕）＝探针 `evidence/parsers/probe_render_matrix_ev.py` **218/218 PASS**（S1 cdd0 体级/S2 c280＋cf40/S3 带归属三证/S4 相机链与 f9b0/S5 六维比对/S6 回调槽普查/S7 668e0/S8 精灵矩阵链＋SIMD 补扫；首跑 16 红全自身钉值缺陷〔disasm 尾界探测 +1→+3 穿体/f0a0 写站 movdqu 形误设 dword 形/edx_at 窗口错位/imm32_refs 漏 .rdata/extent 手拼五笔〕逐笔真字节修正＝「自检红先核自己钉值」先例续证＋Git Bash heredoc 反斜杠吞坑再证〔补丁改 Write 落文件〕）`--write`/`--check` 双跑同哈希 `45e8d7bf77335f65e44401cf0fc5b9cb5b3ae1cba7b3a1b6fc45d8b580e22d1f`（探针件 sha256 `8437d06e4c3ed29f2868a3e2378f4f300560028326bb708b39f19df464e7a7cb`）；摘要 `evidence/summaries/render-matrix-ev.txt`（135 行纯 LF）；零 cargo 面。
- **登记面**：`docs/evidence/e0302.md`（对账核转＋增量节·BLOBFILE 自 HEAD blob 纯 LF 尾追加·显式 --base）＋台账本节（BLOBFILE 同口径）＋`docs/tracks/tr-render.md`（前沿行第 116 轮置顶·第 115 轮降前序·BLOBFILE 同口径）＋探针/摘要两新件＋任务记录 `.zcode/plans/render-matrix-ev-20261216.md`（新件 LF）＝工作件留 `.local/render-matrix-ev/` 不入仓＝`EVIDENCE.md`／`TRACKS.md` 索引 token 归收班窗零触碰＝`crates/` 零触碰＝他窗在途件（盘面 M 与未跟踪件）零触碰零代修零卷入。
- **沿留移交（第 117 轮起）**＝R114 沿留①–⑥ 与 R115 沿留原样接转（FUN_6f12f4c0 语义/FUN_6f137170 站 0x6f76c877 宿主/FUN_6f1ab240 余 8 站/副虚表归属/字段域互斥/未决 12 运行期他机＋R113 沿留①–⑤）＋本窗新增：⑦FUN_6f0a3a10 17 上游站逐站回调实参值⑧uber +0xc0/+0x108 直接写方（寄存器间接/他带）⑨FUN_6f784350 双带实例拷贝体全形⑩c280 附件带记录布局全图 +0..+0xc3＝下一棒按台账末节沿留自任接续。
### w44 第117轮（2026-12-16）＝RENDER-TAIL-EV caller 容器五件＋同构第二簇全形窗（第 2 次续跑令接续班）：消费本台账 R113 增补十四沿留②（R115 增补十五沿留① 原样＝零在档五件）＝FUN_6f49db10/FUN_6f4aee40/FUN_6f564a40/FUN_6f564b80/FUN_6f571400 五体全形＋FUN_6f4acf10（6f3dc6a0 第二发射站）＋FUN_6f4af640（范围钳制点序执行体·真·调整后落点写回·新失败码 0x41）＋R113 caller 表勘误候选（0x6f4af3f7∈FUN_6f4af1b0·FUN_6f4aee40 零直呼）（E-0264 域·e0264 增补十六）

- **任务与号位**：任务书 RENDER-TAIL-EV 第 2 次续跑令（快照 5582c23e/R112 过时——现读 origin/main＝e29f6e9d＝本窗 R115 已落库·台账前沿第 115 轮·同简报窗 sess_43a87caf idle 停轮）＝按「顺延取下一未闭件」取 **R117**＝增补十五沿留①；落位前一刻 HEAD blob 真身重建三共享档（BLOBFILE·显式 --base）；基准哈希双符（War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a` 探针内置断言）；零 REA job〔桥冷＝零桥 capstone 通道〕。
- **查库先行（命中即引零重证）**：增补十四（15 站/11 容器谱）＋增补十五（六体＋发射核）＋e0250g-agile-asm.txt L8888（FUN_6f4af1b0 普查址）＋R107（FUN_6f5c8b30 slot196）＝真新 callee 八件（零在档·call 形态转录·体级沿留）＝FUN_6f4d21f0/6f417e80/6f3e0c30/6f3e0e30/6f5924c0/6f5705a0/6f57af40/6f587160。
- **取证面（零桥 PE 直读＋capstone；零 War3.exe 启动/attach 零运行期探针）**：〔A〕**FUN_6f49db10** 90B/41 条 bare ret＝emit(ecx=this,rec,&[esi+0x24],&[esi+0x28],[esi+0x1c],[esi+0x20])→零→FUN_6f4d21f0→sete 尾·非零返 1＋5B 自呼 thunk 0x6f49db60；〔B〕**FUN_6f4aee40** 169B/65 条＝**零直呼**（勘误候选）＝掩码门→FUN_6f044150→host 兜底→FUN_6f669be0→FUN_6f417e80 三出参→[+0xd8/e0/e8]→bit10→FUN_6f4d2500；〔C〕**FUN_6f564a40** 253B/110 条 ret 0xc＝逐货环卸放（FUN_6f3e0c30 门→能力查询→FUN_6f5924c0→缺 0xdd→FUN_6f5705a0 计数×FUN_6f57af40 逐项 emit(0,0)→0 成功/0x4c 全败→FUN_6f587160 拣选 emit(0,1)）；〔D〕**FUN_6f564b80** 266B/114 条 ret 4＝定靶变体（FUN_6f3e0e30 门→vt+0x308==arg 或 0xdd→host vt+0xb8+FUN_6f03b720→同构环→0/0xdd→FUN_6f587160 拣选）；〔E〕**FUN_6f571400** 219B/96 条 ret 0xc＝先发后序（直发零→1；非零→host vt+0xd4→FUN_6f634b40 高度→[host+0x1fc]==0x10 门 cmovl min→vt+0dc 钳值/原值双试→双零 0→重发 neg/sbb/neg＝**返回码不对称**首发 1/重发 0）；〔F〕**FUN_6f4acf10** 719B/257 条＝6f3dc6a0 第二发射站（信封 {&pt×3,0,esi×2,1,1,1,int(Area)}·返回消费反转 0→跳/非零→[0x6fbe4238] 单例走查）；〔G〕**FUN_6f4af640** 738B/246 条 ret 8＝**范围钳制点序执行体·真·调整后落点写回**（距离²门钳制族→FUN_6f359ff0 谓词→FUN_6f634b40 高度→谓词门控旗环置 1/清 0→七槽 BSS 记账块 {0x6fbe8048..60} a3 形→host vt+0dc→拒 **0x41**/受 ***arg1/*arg2 调整点写回**→0＝与 FUN_6f570190 恒等回写字节级对照）；〔H〕**勘误候选**＝R113「FUN_6f4aee40（0x6f4af3f7）」配对不成立（0x6f4af3f7∈FUN_6f4af1b0 未析·6f4aee40 零直呼）＋15 站全集复钉（末站 0x6f5c8bfe∈FUN_6f5c8b30 slot196·R113 括记 0x6f5702a8 归 6f3dc6a0 谱）。
- **验证**（纯取证零码；全量未跑〔多窗口令〕）＝探针 `evidence/parsers/probe_render_tail_ev.py` **233/233 PASS**（R115 节 153 断言＋R117 增节 80 断言〔⑩七体站级钉＋⑪勘误钉/站→容器回扫〕；增节多跑收敛 22 红全自身钉值缺陷逐笔真字节修正）`--write`/`--check` 双跑同哈希 `2178cff8a8d511c9550a0b833623add01cea58df219482a0824d57e28b682933`；摘要 `evidence/summaries/render-tail-ev-20261216.txt`（6 行纯 LF）；零 cargo 面。
- **登记面**：`docs/evidence/e0264.md`（增补十六·BLOBFILE 自落位前一刻 HEAD blob 纯 LF 尾追加·显式 --base）＋台账本节（BLOBFILE 同口径）＋`docs/tracks/tr-render.md`（前沿行第 116 轮置顶·第 115 轮降前序·BLOBFILE 同口径）＋探针/摘要更新＋任务记录追记二＝反汇编全文 `.local/render-tail-ev/` 留盘不入仓；`EVIDENCE.md`／`TRACKS.md` 索引 token 归收班窗零触碰；`crates/` 零触碰；他窗在途件零触碰零代修零卷入。
- **归属裁定**：沿 R106–R115——五容器为 FUN_6f570190 发射家族调用语境字节面（render 台账承载）；其业务语义（逐货卸放/定靶卸放/点序家族）归对局线能力域窗；失败码 0xdd/0x41/0x4c 业务义运行期沿留；FUN_6f4af640 七槽 BSS 块消费方运行期面。
- **沿留移交（第 117 轮起）**＝①零在档 callee 八件体级（6f4d21f0/6f417e80/6f3e0c30/6f3e0e30/6f5924c0/6f5705a0/6f57af40/6f587160）②FUN_6f4af1b0 体级（0x6f4af3f7 宿主·未析）③FUN_6f4acf10 深内业按需④FUN_6f4af640 七槽 BSS 块写方族/消费方（运行期）⑤失败码 0xdd/0x41/0x4c 业务义（运行期/对局域）⑥FUN_6f571400 返回码不对称语境⑦R113 沿留③⑤＋R114 沿留①–⑤＋R112 沿留②⑤原样接转＝下一棒按台账末节沿留自任接续。
### w44 第118轮（2026-12-16）＝RENDER-TAIL-EV 零在档 callee 八件全形＋真站宿主 FUN_6f4af3e0 订正笔窗（续棒令接续班）：消费 R117 增补十六沿留①＝FUN_6f4d21f0 订单槽插入体／FUN_6f417e80＝CAbility::SpecialEyeCandy(XYZ) 前导（业务名源码级定谳·四变体名串族首录）／FUN_6f3e0c30 三重门（新失败码 0x52）／FUN_6f3e0e30 能力双形态校验门（0xdd 源头定谳）／FUN_6f5924c0≅FUN_6f5705a0 结构孪生十槽计数器／FUN_6f57af40 第 i 槽址取器／FUN_6f587160 计数==1 优先拣选体＋R117③ 回扫误报订正笔（真站宿主＝FUN_6f4af3e0·回扫配方教训）（E-0264 域·e0264 增补十七）

- **任务与号位**：续棒令（快照 R117·HEAD 25a7f208）现读＝台账前沿第 117 轮（本窗 R117·0bdd8cd8）·R118 空闲＝按沿留①取 **R118**；班中他窗落 b730477e（非本域）；落位前一刻 HEAD blob 真身重建三共享档（BLOBFILE·显式 --base）；基准哈希双符（War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a` 探针内置断言）；零 REA job〔桥冷＝零桥 capstone 通道〕。
- **查库先行（命中即引零重证）**：增补十六（八件 call 形态）＋E-0258 L436/E-0335 L204（FUN_6f654a10＝目标掩码查询原语）＋E-0257 L340/485/525（FUN_6f3fac30 能力单例主路／FUN_6f322c30 名串 helper·GetMissileArt 0x6f995f2c 同型先例）＋e0250e-cells-scan（FUN_6f6ba710 普查址）＝新真零在档仅 FUN_6f4c5720/FUN_6f11f5e0/FUN_6f3df660/FUN_6f4a0540（体级沿留）。
- **取证面（零桥 PE 直读＋capstone；零 War3.exe 启动/attach 零运行期探针）**：〔A〕**FUN_6f4d21f0** 235B/85 条 ret 0xc＝订单槽插入体（FUN_6f654a10 掩码门→[rec+0x5c]&0x1000→byte [rec+0x33]∈'A'..'Z' 型门→空槽 FUN_6f4c5720/FUN_6f1bde60/vt+0xb8 位置/FUN_6f11f5e0/FUN_6f03f830→节点域→[槽+0x18]=1→返 1）；〔B〕**FUN_6f417e80** 71B/25 条＝**CAbility::SpecialEyeCandy(XYZ) 前导（业务名源码级定谳）**（[this+0x34]→FUN_6f3fac30→断言名串 0x6f995e48→[obj+0xf8/fc] 门→FUN_6f6ba710）＋**四变体名串族首录**＝{0x6f995e04='(Widget)'/0x6f995e28='(XYZF)'/0x6f995e48='(XYZ)'/0x6f995e68='(XY)'}；〔C〕**FUN_6f3e0c30** 120B/49 条 ret 0xc＝三重门（FUN_6f3e0e30(this,arg,0xa)→vt+0x410→FUN_6f651900→FUN_6f03e260(&[host+0x164],…,1)→全过 0·末支拒 **0x52**）；〔D〕**FUN_6f3e0e30** 334B/126 条 ret 8＝能力双形态校验门（vt+0x314 分派甲形 FUN_6f400490/vt+0x368/0x30c/0x3dc·乙形 vt+0x348/0x308/0x318/0x34c/0x31c+FUN_6f3df660→不符 **0xdd**＝源头定谳）；〔E〕**FUN_6f5924c0≅FUN_6f5705a0 结构孪生**（extent 50B/24 条同·尾垫 cc×14 同·序言 16B 全同）＝十槽有效载货计数器（[ecx+0x84] 步长 0xc·FUN_6f044150 解析计数·bare ret）；〔F〕**FUN_6f57af40** 63B/30 条 ret 4＝第 i 个有效载货槽址取器（caller 语境 rec 实为槽基址）；〔G〕**FUN_6f587160** 104B/47 条 bare ret＝拣选体计数==1 优先（[this+0x224] 计数带随槽走查·cmove 暂存首 rec·遇计数 1 立即返·走完返首 rec/0）；〔H〕**FUN_6f4af3e0＝真站宿主定谳（R117③ 订正笔）**＝[0x6f4af3e0,0x6f4af41a) 58B/28 条 bare ret（前置 int3×4·fastcall ecx=单位/edx=请求结构）＝FUN_6f570190(ecx=单位,rec=单位,&[req+0xc],&[req+0x10],[req+0x14],0)→0x4c→1·零→FUN_6f4a0540([req+0],单位)→1/零→[req+4]=单位→0（请求结构 {+4 结果单位,+0xc/+0x10 出参,+0x14 旗}）；〔I〕**回扫误报根因**＝FUN_6f4af1b0 extent [0x6f4af1b0,0x6f4af304)（340B/119 条 SEH 体·业务未析维持沿留）止于站前 243B·0x6f4af3dc..df=int3×4 属上函数尾垫＝回扫被无 cc 垫边界骗过＝配方教训「回扫命中必须前向走查确认包含性」（探针 q_4af3f7_backscan_trap 钉陷阱）。
- **验证**（纯取证零码；全量未跑〔多窗口令〕）＝探针 `evidence/parsers/probe_render_tail_ev.py` **306/306 PASS**（R117 节 233＋R118 增节 73〔⑫八件站级钉＋真站宿主＋⑬订正笔断言〕；增节多跑收敛 15 红全自身钉值缺陷〔读长切短/cmove 寄存器位/lea 位形/A3 直址形间接 call 过滤〕逐笔真字节修正＝「自检红先核自己钉值」先例续证）`--write`/`--check` 双跑同哈希 `ddf2c6f28e6096faef7568148f8d36f44f5b26813ba9170ceac4e4b4f074ef76`；摘要 6 行纯 LF；零 cargo 面。
- **登记面**：`docs/evidence/e0264.md`（增补十七·BLOBFILE 自落位前一刻 HEAD blob 纯 LF 尾追加·显式 --base）＋台账本节（BLOBFILE 同口径）＋`docs/tracks/tr-render.md`（前沿行第 118 轮置顶·第 117 轮降前序·BLOBFILE 同口径）＋探针/摘要更新＋任务记录追记三＝反汇编全文 `.local/render-tail-ev/` 留盘不入仓；`EVIDENCE.md`／`TRACKS.md` 索引 token 归收班窗零触碰；`crates/` 零触碰；他窗在途件零触碰零代修零卷入。
- **归属裁定**：沿 R106–R117——八件 callee 为发射家族调用语境字节面（render 台账承载）；订单槽/能力校验/SpecialEyeCandy 业务语义归对局线能力域窗；失败码 0x52/0xdd/0x41/0x4c 业务义运行期沿留；SpecialEyeCandy 四变体宿主定位归能力域窗按需。
- **勘误候选（登记不翻原文·归各归属窗裁定）**＝①R117③「0x6f4af3f7 经回扫∈FUN_6f4af1b0」不成立（真宿主＝FUN_6f4af3e0·本节②订正笔）②R117「缺能力 0xdd」括记精化＝FUN_6f3e0e30 校验拒 ③（连带）R117②归属裁定「FUN_6f4af640 七槽 BSS 块写方族」运行期面维持。
- **沿留移交（第 119 轮起）**＝①新真零在档四件体级（FUN_6f4c5720/FUN_6f11f5e0/FUN_6f3df660/FUN_6f4a0540）②FUN_6f4af1b0 体级（340B SEH 体·业务未析）③FUN_6f6ba710 体级（SpecialEyeCandy 核）④FUN_6f4af640 七槽 BSS 写方族（运行期）⑤失败码 0x52/0xdd/0x41/0x4c 业务义（运行期/对局域）⑥SpecialEyeCandy 四变体各自宿主函数定位（(Widget)/(XYZF)/(XY) 未定位·能力域窗按需）⑦R113 沿留③⑤＋R114 沿留①–⑤＋R112 沿留②⑤原样接转＝下一棒按台账末节沿留自任接续。

### w44 第119轮（2026-12-16）＝RENDER-MTX2-EV 动画对象拷贝体全形＋数据段两带分配器与附件记录布局全图＋17 上游站回调实参值＋uber +0xc0/+0x108 写方定谳窗：任务面＝R116 沿留⑦⑧⑨⑩（e0302 域件·第 116 轮增量未决①–④）＝FUN_6f784350 全形／双带拓扑定谳（R116 增量一宿主张冠李戴勘误候选）／附件记录布局全图／回调实参值分布／uber ctor 写方＋运行期五通道负结论（e0302 增补·事实㊵–㊹·R118 撞号让号实录）

- **任务与号位**：任务书 RENDER-MTX2-EV（调度基点 HEAD=25a7f208·消费对象＝worldrender 台账 R116 沿留移交「本窗新增：⑦FUN_6f0a3a10 17 上游站逐站回调实参值⑧uber +0xc0/+0x108 直接写方⑨FUN_6f784350 双带实例拷贝体全形⑩c280 附件带记录布局全图」·限 e0302 域件）；开工 fetch 后 HEAD `25a7f208`＝origin/main 同点＝台账末节现读第 117 轮＝四件未被消费＝顺延取号 R118；**班中 RENDER-TAIL-EV（sess_b7787344·前身收班窗）续棒落 R118（e0264 增补十七·6161131a·前沿行第 118 轮）＝与本窗 e0302 面零交集＝按「先落库保号、后到让号」本窗让号改取 R119**（blob 基点＝落位前一刻 HEAD `4f010248` 现读＝班中他窗另落 ee1906e5〔menu R426〕/b730477e〔battle R407〕/4f010248〔battle R408〕四笔全异台账）；基准哈希双符（Game.dll sha256 `e04d1716…0c3a` 探针内置断言）。
- **查库先行（命中即引零重证）**：FUN_6f0a3a10 主安装体在档（e0134 L22-23/e0169 L102/e0295 事实⑬/e0297 L236·L430·L451/e0321 L47/e0333 L294·L491）＋R116 S6c 站表/S6b 七站 EDX 表＋R112 事实㉜㉞（c280/c2f0 迭代）＋R114 事实㊱㊲（Draw 体）＋R116 增量五（定位块映射）＝零 REA job〔桥冷＝零桥 capstone 通道〕。
- **取证面（零桥 PE 直读＋capstone；零 War3.exe 启动/attach 零运行期探针）**：〔A〕**FUN_6f784350 动画对象拷贝体全形**＝192 条 ret 4（头段 FUN_6f784260 83 条·[+0x44] 数据段指针直接共享·九带段步长谱 {+0x78:0x38, +0x80:0x7c, +0x94:0x80, +0x9c:0x8c, +0xa4:0x74, +0xac:0x38, +0xb4:0x40, +0xbc:0x10, +0xc4:0x10}＋尾直接 dword {+0xcc,+0xd0,+0xe0,+0xe4}·E8 恰 2 {0x6f7841e9∈FUN_6f7841e0, 0x6f785b67∈FUN_6f785920}）；〔B〕**双带拓扑定谳**＝工厂 FUN_6f7855c0（267 条 ret 0xc·E8 恰 1）双产物 esi=数据段（[+0x78]=FUN_6f786e30 0xdc/[+0x80]=FUN_6f787300 0xdc）＋edi=动画对象（vt 0x6fa5d038 站 0x6f78579b·[+0x78]=FUN_6f787c20 0x38/[+0x80]=FUN_6f7879b0 0x7c/[+0xac]=FUN_6f786f20 0x38）＋[动画+0x44]=数据段指针写站 0x6f7858e7＝0xdc 分配器双体 n×0xdc+4 数组头计数（构造体 FUN_6f781a30/FUN_6f781010·槽=元素区跳头＝c280/c2f0 0xdc 迭代正面对合）＝**R116 增量一「工厂双带」宿主张冠李戴勘误候选**；〔C〕**附件记录布局全图**＝ctor FUN_6f781a30（13 条·基类 arg=7·vt 0x6fa5cfb8·+0xd8=-1 哨兵）＋基类 FUN_6f781fb0（21 条·E8 恰 8 子类族·+0xb0 子类型码/+0xac 附件槽索引/+0x58 byte 锚）＋次基类 FUN_6f782310（28 条·三段 {清×4,-1,1}）＋dtor 尾 FUN_6f783db0（55 条·六指针槽 {+0x4,+0x10,+0x20,+0x2c,+0x3c,+0x48}）＋附件 dtor FUN_6f783830（63 条·{+0xbc,+0xc4,+0xd0}）＝cdd0 定位块读法与 ctor 初值全对合＋相机记录 FUN_6f781010（34 条）/FUN_6f782d30（72 条）顺带；〔D〕**17 上游站逐站回调实参值**＝分布 0x6f765130×4＋参数化透传×1（0x6f0a3911）＋实际 0×12（与 S6b 七站直读表并立）；〔E〕**uber +0xc0/+0x108 写方**＝ctor FUN_6f180800（205 条·slot 表 9 站）＋+0xc0=slot1 子对象 [+0x1c,+0x28)（movq 清零站 0x6f18097e/0x6f1809a4）＝+0x108=slot4 子对象 FUN_6f180270（18 条）[+0x1c,+0x40) 3×3 单位矩阵初值＝唯一写方 ctor 字节级＋运行期五通道全库 0 命中（disp {0x108,0x10c,0x110}/SIMD 块覆盖 0x100/lea 0x108/Draw 四体/slot1 vt 族）＝R116 普查盲区修正（ctor 在 [0x6f181000,0x6f188000) 外）。
- **验证**（纯取证零码；全量未跑〔多窗口令〕）＝探针 `evidence/parsers/probe_render_mtx2_ev.py` **298/298 PASS**（S1 拷贝体全形站级钉＋S2 分配器/记录构造析构/工厂四带宿主＋S3 17 站逐站 push 序列钉＋S4 uber ctor 布局＋负结论五通道断言；四跑收敛 41 红全自身钉值缺陷〔extent 尾值誊抄 9＋站址誊抄 4＋push 操作串前缀剥离缺位＋sub 段地址换算公式错＋两站体级滑窗断改局部窗＋cb0 计数含 esi 站〕逐笔真字节修正＝「自检红先核自己钉值」先例续证）`--write`/`--check` 双跑同哈希 sha256 `89d843d4221eacdc8dd8fe9ff6cc35cc98dafc8e111655da08539826c7a24065`（摘要 `evidence/summaries/render-mtx2-ev.txt` 9319 字节纯 LF）。
- **登记面**：`docs/evidence/e0302.md`（增补·事实㊵–㊹＋勘误候选＋未决 119 增量·BLOBFILE 自落位前一刻 HEAD blob 纯 LF 尾追加·显式 --base）＋台账本节（BLOBFILE 同口径）＋`docs/tracks/tr-render.md`（前沿行第 119 轮置顶·第 118 轮降前序·BLOBFILE 同口径）＋探针/摘要两新件＋任务记录 `.zcode/plans/render-mtx2-ev-20261216.md` 新件＝反汇编全文 `.local/render-mtx2-ev/` 留盘不入仓；`EVIDENCE.md`／`TRACKS.md` 索引 token 归收班窗零触碰；`crates/` 零触碰；他窗在途件（盘面 M 与未跟踪件）零触碰零代修零卷入。
- **归属裁定**：沿 R106–R118——动画对象拷贝体与双带拓扑归 render 台账承载（e0302 域件）；附件记录/相机记录类域业务语义（子类型码 7 与 8 子类族业务名）归对象/资产域按需；FUN_6f0a3a10 上游 17 宿主业务名（BNet 头像/小地图/肖像装载族）维持各在档域；R118 沿留①–⑦（e0264 域）零触碰原样接转。
- **勘误候选（登记不翻原文·归 e0302 归属窗裁定）**＝R116 增量一「工厂…附件带 {+0x80}/相机带 {+0x78}（FUN_6f7879b0/FUN_6f787c20）」宿主张冠李戴（两分配器产物挂 [动画对象+0x80]/[+0x78]·c280/c2f0 两 0xdc 带在 [数据段+0x80]/[+0x78]·构造体 FUN_6f781a30/FUN_6f781010）＋「带归属第三证」论据弱化（cdd0 读附件带 vs FUN_6f7850b0 写相机带＝不同带自然不相交·分立裁定本身维持）＋R116 增补五「+0xc0/+0x108 直接写方未命中」盲区修正（普查区域排除 ctor 0x6f180xxx·写方全在 ctor）。
- **沿留移交（第 120 轮起）**＝①附件记录中间区 [+0x59,+0xa8) 写入体（消费侧填充面·按需）②+0x24/+0x40 未清域与相机记录 [+0x24..+0x6f) 同性质域写方（按需）③slot1 子对象 vt 0x6f96476c 全 16 槽函数族与 +0xc0 运行期间接写方（按需）④FUN_6f7841e0/FUN_6f785920 拷贝编排两体与 0x6f7884xx/0x6f7889xx dtor 侧对称四体（按需）⑤FUN_6f781dc0 与基类 7 子类 ctor 体级（按需）⑥R118 沿留①–⑦原样接转（e0264 域·零触碰）＝下一棒按台账末节沿留自任接续。
### w44 第120轮（2026-12-16）＝COCCUP-W 载货占用界面 COccupUI/COccupGrid 纯核消费落码窗：消费 E-0264 增补八〔第 103 轮〕/九〔第 106 轮〕/十〔第 109 轮〕＝COccupGrid 点亮/增容几何＋slot28 六门与钳制锚定＋载货实例两算法＋'Adro' 卸货落点规则（写码窗纯消费零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零取证探针；全量未跑〔多窗口令〕）

- **任务与号位**：任务书 COCCUP-W（调度基点 HEAD=50f3a94e·任务书取号「第 119 轮」）；开工 fetch 后 HEAD `7d05a9bb`＝origin/main 同点＝台账末节现读第 119 轮（RENDER-MTX2-EV·沿留移交「第 120 轮起」）＝按台账末节现读顺延取 **第 120 轮**；班中他窗落 b37f0910（DRAGSCROLL-W·对局台账 R410）＝与本窗四文件面零交集＝落位前一刻 HEAD blob 真身重建三共享档（BLOBFILE·显式 --base）。开工对账＝36h 零消费刀＝`git grep` 6f3abb40/6f56fba0/6f570480/6f46fbf0 在 crates/ 零命中（6f3b1d80 仅 statusbar/healthbar 注记与 battle_hud_e0333m/n 常量断言）＝任务面零被消费。基准哈希双符（War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a` 套件字节门实跑核符）。
- **查库先行（命中即引零重证）**：增补八/九/十全节＋四摘要（render-ev103-occup-fam `f26e51d1…`／render-ev103b-trigger-ctx `cbdb3fbc…`／render-occup-w2-owner `be2ffdd9…`／occup-order-ev-cargo `8d91f55c…` 双跑同哈希维持·2643 行全文转录＝主体向量源）＋R108 EV68（0x6f0bce10 取矩形 16B movdqu）＋e0223 EV57/EV58/EV59（FUN_6f358cf0 edx 8B 双 +inf 出参／0.5f@0x6f950d88 同址 join／三锚 setter 族）＋E-0310 Q4/order_table（0xd0050="unloadall" 跨库 join）＝零 REA job。
- **落码面（crates/war3/src/game_hud/coccup.rs 新件·game_hud.rs 一行 pub mod·statusbar.rs 既有常量只读引用零改动）**：〔①〕COccupGrid 承载＝set_lit_count 三步（n>[+0x134]→resize／n==[+0x138] 记账门早退零重置零点亮／FUN_6f38f5d0 全格回色 0x40808080→[+0x138]=n→0..n 逐活格 0xFFFFF010）＋resize 全形（增长臂数组取整 gran 向上 ceil→FUN_6f3a8660／逐格分配 0x138B→ctor→SimpleHpBarConsoleSmall→FUN_6f0bc130(·,2)／收缩臂 n..old vt+8(1) 销毁＋同构数组臂／公共尾 [+0x134]=n·n=0 跳几何／几何 W=max([+0x13c],0.03f)·cell_w=(W−(n−1)×0.002f)/n·FUN_6f0bd960(W)/FUN_6f0bd7c0(0.005f)·逐格 FUN_6f0bd8a0 旗 (i==0?0:2)·x (i==0?0.0f:0.002f)＋宽/高/上限 100.0f·FUN_6f0bd630(grid,0)）＋bind 面两式（'Advc' 拒绑门／[grid+0x13c]=ScaleFactor×scale×0.0005f）。〔②〕slot28 纯核＝尾 B（绑定引用零/解析零/'lga+' 门/活性门）→尾 A（'Acar' 零/6f037810 零）→装载（[ebx+0x74]·grid_present 只门调用）→抄宽（vt+0x18/vt+0x1c 读数 Option 承载·尾 A/B 未达）→六门显式入参谓词（g1/g2/g5 体转录·g3/g4/g6 入参不猜）→隐支（[+0x90]=0＋vt+0x64）→显支（wf 取矩形 None=零矩形·不查返回值＋钳制数学 comiss 逐站＋FUN_6f0bd830(1,arg2,arg3,1)＋FUN_6f0bd630(1)＋[+0x90]=1＋vt+0x68）；钳制数学＝a=max(rect[2]−s_h,rect[0])/u=min(rect[0]+s_h+0.0425f,a)/m=max(rect[3]−w/2,rect[1])/n=min(rect[1]+w/2,m)/f10=clamp(p1,[u,a])/px=clamp(p0,[n,m])·arg2=px·arg3=f10−0.004f（comiss 无序→jbe 方向传播·与 Rust max 语义异·NaN 向量锁定）。〔③〕CargoInstance 十槽模型（+0x84 十×0xc/+0x224 十计数/+0x250 十旗/+0x7c/+0x74/+0x278·+0x28c 计时域沿留只记旗）＋drop_one（[+0x7c]==0→[+0x20]&=~0x200 早退／十槽扫描递减·首归零槽断／无归零直退零订单带／归零→feb0→清槽→dec→撤防 +0x278→终局 FUN_6f573780／否则布防 0xd01c1）＋drop_for（pair 无效→解析 0 参与比对＝target==0 命中空槽怪癖／命中→orig→|4→feb0→orig>0 清槽紧缩（十计数 >orig 递减）／返回=feb0 值）＋cargo_size（'Bply' 支 arg1≠0∧实例≠0∧vt+0x370≠0→[+0xe8]／缺省支 FUN_6f652a40≠0?·:−1）＋三显示触发（slot16 容量≠0∧[+0x74]≠0／装载空前置∧现非零→显桩／tick 0x200 分派）。〔④〕订单带落点规则（order_match＝[host+0x19c] 解析∧条目[+0x24]==0xd0050∧Adro≠0／arg2 句柄对直通／Adro≠0∧edx∧!(旗&4)→Adro 点 ([+0xf8],[+0x100])／否则 host 位 ([+0x164],[+0x168] 经 vt+0xb8→FUN_6f03b720)·减站 sub [+0x74],size·隐桩门＝空前置∧现零）＋on_event 分派（0xd01a0→slot195/0xd004f→直调/0xd0144→返 1/0xd01a2→slot196/0xd01c1→slot197）。
- **消费期精化四件（登记不翻原文）**＝①增补九 D「零 xmm 12B 出参」→R108 EV68 体级＝16B 四 float movdqu 整体拷（slot28 rect 承载按 16B·返回值不查＝零矩形承载）②f480 先置槽旗 |4 再调订单带（0x6f5704c5→0x6f5704d2）＝feb0 落点段读旗 4 置位→f480 路径恒回退 host 位③feb0 隐桩门精确形＝空前置（0x6f56ff9d sete）∧现零（0x6f570160）——增补九 B「arg2==0∧[+0x74]==0」按 [ebp+0xc] 空旗复用精化④广播站 0x6f3ac2ac＝序列首站 mov eax,[ecx]·call 真站 0x6f3ac2ae（ff 50 70 真字节）。
- **验证**（定向；全量未跑〔多窗口令〕）＝新套件 `tests/hud_coccup_e0264.rs` **18/18 PASS**（T7 四摘要 sha256 钉＋PASS 行与勘误行复读／T0 五字节门套件〔RTTI COL/TD/CHD 链·slot28 prologue/pre·显隐写站 C7 86 disp32 形·'lga+' 站 81 78 0c·四 4CC getter 体·E8 谱恰数 {SetLitCount 3,Resize 3,fba0 2,f480 3,feb0 2,unbind 5,broadcast 1}·'Acar' 54 callers·937 callers·dword 引用恰 1·色双址·浮点位型·串尾段·CTextArea 门·wf ctor imm·状态等值尾站·订单表 join〕／T1–T6 行为向量〔SetLitCount 六向量·Resize 七向量·slot28 流十三向量·锚制数学六向量含 NaN comiss 语义·fba0 八向量·f480 五向量·落点六向量·减站三向量·尺寸四向量·触发与分派〕；首跑 18 测 5 红→五轮 9 笔全自身钉值缺陷〔C7 46→C7 86 disp32 形／ModRM 79→78／2b 7f→29 47／01 86→01 46／imm 50 d0 00→50 00 0d 00·0x000D0050／0.35 字面量→0.2f+0.15f 上圆整 0x3EB33334／wf imm d8→b8 手误／串全路径尾段／抄宽段捕获点〕逐笔真字节修正＝「自检红先核自己钉值」先例续证）＋同域回归 battle_hud_e0333m 16/16＋battle_upres_e0264 24/24＋game_hud_e0209 8/8＋worldrender_hpbar_w_e0264 10/10＝58/58＋`cargo check -p war3` 零警告＋rustfmt 单文件三件（game_hud.rs 整文件重排事故＝checkout 还原改手工一行挂载·diff +2 行守恒）。--all-targets 撞 HEAD 既有他窗面红（melee_stopmap_e0269 TriggerJournalOp 非穷尽·非本窗面）不代修。
- **登记面**＝`docs/evidence/e0264.md`（消费注记十·BLOBFILE 自落位前一刻 HEAD blob 纯 LF 尾追加·显式 --base）＋台账本节（同口径）＋`docs/tracks/tr-render.md`（前沿行第 120 轮置顶·第 119 轮降前序·同口径）＋crates 两件＋任务记录 `.zcode/plans/coccup-w-20261216.md`（新件 LF·证据契约 C1–C14/未决 U-1..U-8/验证实际输出）＝工作件留 `.local/coccup-w/` 不入仓＝`EVIDENCE.md`／`TRACKS.md` 索引 token 零触碰＝他窗在途件零触碰零代修零卷入。
- **归属裁定**＝沿 R103–R119——COccupUI/COccupGrid 域件归世界渲染台账承载；CAbility 载货/亡者系 slot 共享体网络业务语义与 'Amed'/'Adro' 键域归对局线能力域窗；CAgentTimer 计时域（FUN_6f043700/Start/到期投递）＝E-0231 域沿留照录；feb0 发射臂调用语境＝R113/R117/R118 已档面。
- **沿留移交（第 121 轮起）**＝①U-1 锚制数学轴名（rect[0..3]×FUN_6f0bd830 arg2/arg3 参序中性承载·增补八「(1,y,x,1)」记法未解码·归取证窗）②U-2 wf+0xb4 副表逐槽体与 CTextArea rect 写方（R108 沿留①维持）③U-3 g1 两旗业务名（运行期域）④U-4 [cargo+0x50] 字段号与 [Adro+0xf8]/[+0x100] 写方⑤U-5 FUN_6f38e220 缺省粒度体⑥U-6 FUN_6f03d790 位置填充体⑦U-8 drop_one 全槽递减语义运行期含义⑧产品侧接线（每帧广播 FUN_6f3ac290·池与工厂挂对局帧）归下一消费刀＝下一棒按台账末节沿留自任接续。
### w44 第121轮（2026-12-16）＝RENDER-MTX3-EV 对账核转＋e0302 勘误候选落定窗：任务面＝R116 沿留⑦⑧⑨⑩已被第 119 轮全额消费＝按「范围已被并行窗消费」先例转对账核转＋本档三件勘误候选以 e0302 归属窗身份落定（e0302 域件·纯文档零 REA job 零桥零探针新投 零 crates）

- **任务与号位**：任务书 RENDER-MTX3-EV（调度快照＝台账第 117 轮·任务面＝R116 沿留移交「⑦FUN_6f0a3a10 17 上游站逐站回调实参值⑧uber +0xc0/+0x108 直接写方⑨FUN_6f784350 双带实例拷贝体全形⑩c280 附件带记录布局全图」·限 e0302 域件·前身 RENDER-MTX2-EV「判死零落库」快照）；开工 fetch 后 HEAD `84722c83`（origin/main=`8ddfbf57`·差两笔＝用户手开窗 E-0323/E-0328 开局面在途未推·零触碰）＝台账末节现读第 120 轮（COCCUP-W·48c00bff）＝**任务面四件已被前身 RENDER-MTX2-EV（sess_0e236bd0·ListSessions+ReadSession 复核＝idle 已收班零复活撞车·R119 `bc224741` merge-base 祖先实证）全额消费闭账**（e0302 增补·事实㊵–㊹＝⑨事实㊵/⑩事实㊷/⑦事实㊸/⑧事实㊹）＝按「范围已被并行窗消费」先例转对账核转＝任务书「判死零落库」快照过时（死窗复活中途落库形态·台账/commit/记忆三证对合·其留盘件＝`.local/render-mtx2-ev/` 设计内留盘不入仓零消化需求）。班中 render 轨道他窗＝零（ListSessions 全 idle·避雷清单四窗 AUDIO-OECAL2-EV/BATTLE-ORDREAL-EV/MENU-SCROLLROW-W/MENUSLOT218-EV 全异台账异文件面；盘面现读 M 三件＝MENU-SCROLLROW-W 在途 `glue/listscroll.rs`+`menu_de_consume_e0277.rs`+任务记录 ?? 零触碰零卷入）。基准哈希双符（Game.dll sha256 `e04d1716…0c3a` 探针逐跑断言同值）。班中他窗两笔先落 22283b09（AUDIO-OECAL2-EV 对账核转收班·audio 台账·连带把用户手开窗选集两笔 2eba7bed/84722c83 推齐 origin）与 3930401b（MENU-SCROLLROW-W 菜单台账 R432·消化其盘面 M 两件）＝与本窗三共享档 `git diff 84722c83..3930401b` 零触碰＝三 blob 自落位前一刻 HEAD `3930401b` 重建；另盘面 BATTLE-ORDREAL-EV 探针/摘要两 ?? 件现盘＝他窗在途零触碰。
- **落定面（同域沿留未覆盖余项＝e0302 在档三件勘误候选·归属窗落定·原文不改·详情见 e0302.md「勘误候选落定注记」节）**＝裁定证据基座＝在档两探针本窗复跑双跑全绿同哈希零漂移：`probe_anima_matrix_ev.py --check` 两跑 `PASS 127/127`（--write 口径 126/126＋summary_hash 检 1＝与第 112 轮登记计数一致）摘要 sha256 `1faf4e3b…82c3` 与登记同值；`probe_render_mtx2_ev.py --check` 两跑 `PASS=298 FAIL=0` 摘要 sha256 `89d843d4…4065` 与登记同值。三件落定＝①**第 112 轮裁定节三件全落定**（第 62 轮事实㉚「cdd0＝逐相机体·CAMS 在用带渲染路」不成立裁定维持＝带渲染路 c280→cdd0 派发模型事件·相机带 [数据段+0x78] 归精灵路 c1d0→c2f0→c560（写站三站 0x6f77c62d/c6b5/c6ed）；勘正候选④「事实㉒ 漏 cdd0 间接回调写站」撤回维持＝[内容体+0xcc]＝事件分派回调非 CCamera 轨写站·事实㉒ 三站全集维持；第 62 轮「CCamera=[动画对象+0xd0]」读法候选成立＝[内容体+0xd0]＝事件回调安装期压参〔E-0279 EV3 bit7 门写 [内容体+0xcc]/[+0xd0]·cdd0 分派站 push 站 0x6f77cf1f〕非 CCamera）②**第 119 轮事实㊶候选成立＝第 116 轮增量一宿主张冠李戴勘误**＝正名映射：相机带（0xdc·元素 ctor FUN_6f781010/析构 FUN_6f782d30）＝分配器 FUN_6f786e30·容器 [数据段+0x78] 基/[+0x7c] 计数·call 站 0x6f7856ed；附件带＝事件带（0xdc·元素 ctor FUN_6f781a30/析构 FUN_6f783830·n×0xdc+4 数组头计数）＝分配器 FUN_6f787300·容器 [数据段+0x80] 基/[+0x84] 计数·call 站 0x6f785652；FUN_6f7879b0（0x7c）/FUN_6f787c20（0x38）实挂 [动画对象+0x80]/[+0x78]＝第 116 轮引站 0x6f7857b3/0x6f78587e 实为计数写站（真 call 站 0x6f7857a5/0x6f785879）＝「两带互斥分配面/两带分立」结论维持（第 112 轮消费者/带字段两证）·「带归属第三证」论据弱化成立（不同带自然不相交·不再作分立证据引用）＝下游引用带分配器/宿主以落定映射为准③**第 119 轮事实㊹登记成立＝第 116 轮增量五盲区修正**（普查区域 [0x6f181000,0x6f188000) 排除 ctor 页 0x6f180xxx）＝uber +0xc0/+0x108 写方字节级全在 ctor（+0xc0＝slot1 子对象 [+0x1c,+0x28) 清零 2 站 0x6f18097e/0x6f1809a4；+0x108＝slot4 子对象 [+0x1c,+0x40)＝FUN_6f180270 十二站 3×3 单位矩阵初值＝唯一写方；运行期五通道全库 0 命中；e0297 L451「+0x108=1」＝单位矩阵首元 1.0f 观察非运行期写）＝静态结论 +0x108 恒单位阵·「运行期间接通道」非负结论口径维持沿留。
- **验证**（纯文档窗·零 crates·cargo 门不适用；全量未跑〔多窗口令〕）＝在档探针复跑 `--check` 各两跑全绿同哈希（读数见落定面）＝零新 raw 零新 E-ID 零 REA job〔零桥零投·桥态未触〕。
- **登记面**＝`docs/evidence/e0302.md`（「勘误候选落定注记」节·BLOBFILE 自落位前一刻 HEAD blob 纯 LF 尾追加·显式 --base）＋台账本节（同口径）＋`docs/tracks/tr-render.md`（前沿行第 121 轮置顶·第 120 轮降前序·同口径）＋任务记录 `.zcode/plans/render-mtx3-ev-20261216.md` 新件 LF＝工作件留 `.local/render-mtx3-ev/` 不入仓＝`EVIDENCE.md`/`TRACKS.md` 索引 token 零触碰＝`crates/` 零触碰＝他窗在途件零触碰零代修零卷入。
- **归属裁定**＝沿 R106–R120——e0302 归属裁定权由本窗（render 台账 e0302 域在班取证窗）行使一次＝三件落定后本档无在途勘误候选；相机/附件带域业务语义（8 子类族业务名）维持归对象/资产域按需。
- **沿留移交（第 122 轮起）**＝零新增沿留＝第 119 轮沿留①–⑤原样接转（①附件记录中间区 [+0x59,+0xa8) 写入体②+0x24/+0x40 未清域与相机记录 [+0x24..+0x6f) 同性质域写方③slot1 子对象 vt 0x6f96476c 全 16 槽函数族与 +0xc0 运行期间接写方④FUN_6f7841e0/FUN_6f785920 拷贝编排两体与 0x6f7884xx/0x6f7889xx dtor 侧对称四体⑤FUN_6f781dc0 与基类 7 子类 ctor 体级·全标按需）＋第 120 轮沿留①–⑧原样接转（e0264 域·U-1 锚制数学轴名归取证窗·⑧产品侧接线归下一消费刀）＋e0302 未决 12 现态维持（运行期他机）＝下一棒按台账末节沿留自任接续。
### w44 第122轮（2026-12-16）＝RENDER-TAIL3-EV e0264 域 U-1 锚制数学轴名定谳窗：消费本档 R121 沿留移交「第 120 轮沿留①」＝FUN_6f0bd830 参序轴名字节级定谳＝arg2=offsetX（X/水平）·arg3=offsetY（Y/垂直）＋增补八「(1,y,x,1)」记法勘误成立（E-0264 域·e0264 增补十八）

- **任务与号位**：任务书 RENDER-TAIL3-EV（快照＝R117 沿留五件·过时）；开工 fetch 后 HEAD `4b6a8f4c`＝origin/main 同点＝台账末节现读第 121 轮（RENDER-MTX3-EV·65102f21）＝按沿留移交「第 122 轮起」顺延取 e0264 域第一未闭件＝第 120 轮 COCCUP-W 沿留①（U-1·消费注记十明文「轴名归取证窗」）＝取号 **R122**；班中两笔先落 7da17063（BATTLE-ORDREAL-EV 续棒 R416）与 5f205697（AUDIO-OECAL2-EV 轮 59·其盘面 M 两件＝BLOBFILE 提交后未回写检出形零触碰）＝与本窗三共享档 `git diff 4b6a8f4c..5f205697` 零交集＝落库基点重 fetch 复核 `5f205697`＝台账末节重读仍第 121 轮零撞号。任务书快照五件现态核：①八件 callee 已被前身本尊 RENDER-TAIL-EV R118（6161131a·增补十七）消费闭账／②FUN_6f4af1b0 R118 §I 已转录 extent（业务未析沿留维持＝R118 沿留②）／②失败码 0x4c＝R118 沿留⑤「运行期/对局域」静态不可定谳维持／④'Amed'＝R118 归属裁定归对局线能力域窗（本窗不自取）。基准哈希 Game.dll `e04d1716…0c3a`（探针 S0 断言）；零 REA job〔桥态未触＝零桥 capstone 通道〕。
- **查库先行（命中即引零重证）**：E-0140 事实①（CFramePointRelative {+0xc offsetX,+0x10 offsetY}·槽1=X 求值列=id%3/槽2=Y 求值行=id/3·X 用 {c1,c3}/Y 用 {c0,c2}）＋E-0222 ③（bd8a0(this,slot,relative,id,offsetX,offsetY,invalidate)·施加方节点 {+0 x,+4 y}·x/y 零变换）＋E-0143（瀑布 c1=c3−w/c0=c2−h·X 槽6/Y 槽7·四静态模板）＋E-0097 勘误②（锚点槽序 TL/T/TR/L/C/R/BL/B/BR＝id1=TOP）＋E-0061（ca670 分配器·ca5b0/bdd20 语义）＋E-0055（FUN_6f04d150）＋e0223 L977/L900/L902（bd830 异形旧读·FUN_6f374e60/FUN_6f377fd0 带语境）＋e0264 增补八/R120 落码面②（slot28 钳制数学·参序中性承载）。
- **取证面（零桥 PE 直读＋capstone；零 War3.exe 启动/attach 零运行期探针）**：〔A〕**FUN_6f0bd830** 37 条 ret 0x10＝旧槽元素清理链（vt+0xc 相对帧 getter→bdd20 注销→ca5b0 释放）→栈上双 float 槽 {v2=[ebp+0x10]→[esp+4]@0x6f0bd865／v1=[ebp+0xc]→[esp]@0x6f0bd870}→call FUN_6f0ca630@0x6f0bd875→返回值写回 [esi+slot*4+8]@0x6f0bd87e→invalidate≠0→FUN_6f0bd630(this,0)@0x6f0bd888；〔B〕**FUN_6f0ca630** 16 条 ret 8＝池 0x6fbba124＋FUN_6f04d150（E-0055 族）＋eh 0x6fb7cc78→新节点 {+0 vtable=0x6f95d45c（CFramePoint 基类）, +4=参1@0x6f0ca64f, +8=参2@0x6f0ca65f}＝不写 relative/id＝显式点形态；〔C〕**双 vtable 平行**＝CFramePoint 0x6f95d45c（COL 0x6fa70310）{ca550 析构下转 0x6f95d448, **ca6c0 `fld [ecx+4]`＝X 求值位**, **ca7c0 `fld [ecx+8]`＝Y 求值位**, ca610 `xor eax,eax; ret`＝相对帧 getter 恒 0} ↔ CFramePointRelative 0x6f95d470（COL 0x6fa7035c）四槽逐位平行（E-0140 互证）；〔D〕**slot28 站 0x6f3abd6d..81 20B**＝mov ecx,esi＋movss [esp+4],xmm3＋movss [esp],xmm0＋push 1＋E8@0x6f3abd7c＝FUN_6f0bd830(1, xmm0, xmm3, 1)；〔E〕**callers 谱**＝E8 恰 9 站 {0x6f2ca60a/0x6f2d3483/0x6f2dd9b4/0x6f2e4c84 屏幕构造带, 0x6f374f77∈FUN_6f374e60, 0x6f378332/0x6f378393∈FUN_6f377fd0 带, 0x6f3811ba, 0x6f3abd7c}＋dword 引用＝0（纯直呼负结论）；〔F〕**定谳＝U-1**＝三段槽位代数闭合（v1→栈参1→节点+4→槽1=X 位；v2→栈参2→节点+8→槽2=Y 位）＝**FUN_6f0bd830(this, slot, offsetX, offsetY, invalidate)**·slot28＝(1/TOP, offsetX=px, offsetY=f10−0.004f, invalidate=1)＝px∈[n,m]=X 维（rect[1]/rect[3]·宽 vt+0x18=槽6）／f10∈[u,a]=Y 维（rect[0]/rect[2]·高 vt+0x1c=槽7）＝E-0140/E-0143/E-0097 全链对合＝**增补八「FUN_6f0bd830(1,y,x,1)」记法 y/x 反置＝勘误成立**（登记不翻原文·真序 (1,x,y,1)）＝U-1「轴名归取证窗」闭账＝coccup.rs 参序中性承载零行为差异（轴名＝文档语义）＝**两通道分立语义补注**＝bd830 显式常量偏移点通道（无 relative/id）↔bd8a0 相对锚点通道（E-0222 ③）·同写九槽锚表。
- **验证**（纯取证零码；全量未跑〔多窗口令〕）＝探针 `evidence/parsers/probe_render_tail3_ev.py` **49/49 PASS**（S0 sha 门＋Q1 bd830 全形 17 钉＋Q2 ca630 全形 12 钉＋Q3 双 vtable 槽表 6 钉＋Q4 CFramePoint 四体 8 钉＋Q5 slot28 站 20B/rel32 2 钉＋Q6 callers 谱 2 钉＋Q7 指令字节级槽位代数 2 钉；首跑 6 红全自身钉值缺陷〔entry 序言两指令钉/cfrel COL 位次/slot28 站窗 20B 起点/modrm disp8 位算/D9 /0 FLD modrm=41 形〕逐笔真字节修正＝「自检红先核自己钉值」先例续证）`--write` 双跑＋`--check` 同哈希 `05e264885073e986d8f24a051c4fd7bf7aa5f42e94df71cd2d397945a98377cb`；摘要 `evidence/summaries/render-tail3-ev.txt` 纯 LF；零 cargo 面。
- **登记面**：`docs/evidence/e0264.md`（增补十八·BLOBFILE 自落位前一刻 HEAD `5f205697` blob 纯 LF 尾追加·显式 --base）＋台账本节（同口径）＋`docs/tracks/tr-render.md`（前沿行第 122 轮置顶·第 121 轮降前序·同口径）＋探针/摘要两新件＋任务记录 `.zcode/plans/render-tail3-ev-20261216.md` 新件 LF＝反汇编全文 `.local/render-tail3-ev/` 留盘不入仓；`EVIDENCE.md`／`TRACKS.md` 索引 token 零触碰；`crates/` 零触碰；他窗在途件零触碰零代修零卷入。
- **归属裁定**：沿 R106–R121——bd830/ca630/CFramePoint 族为布局锚面字节通道（render 台账承载·与 E-0140/E-0143/E-0222 布局域同域）；slot28 语境（增补八面）语义归 E-0264 域在档面；0x6f2x 屏幕构造带四站业务语境（CMainMenu/ScoreScreen 等）归其各自屏幕域按需。
- **沿留移交（第 123 轮起）**＝①bd830 其余 8 站 callers 语境体级（0x6f2x 屏幕构造带四站/0x6f3811ba）按需②ca630 池 0x6fbba124 归属域与 0x6f95d448（CFramePoint 析构下转再基类 vtable）类名按需③消费注记十沿留②–⑦原样接转（U-2 wf+0xb4 副表逐槽体与 CTextArea rect 写方／U-3 g1 两旗业务名〔运行期〕／U-4 [cargo+0x50] 字段号与 [Adro+0xf8]/[+0x100] 写方／U-5 FUN_6f38e220 缺省粒度体／U-6 FUN_6f03d790 位置填充体／U-8 drop_one 全槽递减语义运行期含义）④U-8 产品侧接线归下一消费刀＝下一棒按台账末节沿留自任接续。

### w44 第123轮（2026-12-16）＝RENDER-MTX3-EV 续棒刀：附件记录中间区写方双通道定谳＋记录族子类全图＋定位槽只读体（消费第 119 轮沿留①⑤＋②负结论·e0302 域件·纯零桥零码 零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 crates；全量未跑〔多窗口令〕）

- **任务与号位**：调度续棒令（现读顺延第一未闭件·e0302 域优先）＝fetch 后 HEAD `4b6a8f4c`＝origin/main 同点＝台账末节现读第 121 轮（本窗 R121·65102f21）沿留移交「第 122 轮起＝第 119 轮沿留①–⑤（全按需）＋第 120 轮沿留①–⑧」＝预取 R122 遇班中 RENDER-TAIL3-EV 先落第 122 轮（e0264 域 U-1·与本窗 e0302 面零交集·git diff 4b6a8f4c..f18c261a 三共享档零触碰）＝按「先落库保号、后到让号」让号改取 **R123**＝落位基点重 fetch 复核 `f18c261a`＝任务面＝第 119 轮沿留①（附件记录中间区 [+0x59,+0xa8) 写入体）顺带⑤（FUN_6f781dc0 与基类 7 子类 ctor 体级）＋②（+0x24/+0x40 未清域闭包负结论）＝避让核（RENDER-TAIL3-EV＝e0264 域勿取·AUDIO-OECAL2-EV/BATTLE-ORDREAL-EV/MENUSLOT218-EV 各异台账异文件面·班中台账无撞号）。基准哈希双符（Game.dll sha256 `e04d1716…0c3a` 探针逐跑断言）。
- **查库先行（命中即引零重证）**：第 112 轮事实㉜–㉟＋第 116 轮增量一/五＋第 119 轮事实㊵–㊹＋旧轮 +0x58 态字节普查（CAnim 族与记录族锚分立）＝零新 raw 零新 E-ID 零 REA job。
- **定谳面（e0302.md 增补·事实㊺–㊼）**＝①**附件记录族中间区 [+0x59,+0xa8) 静态写方＝零（双通道）**：通道一＝记录族闭包 16 体站级零中段写站（唯基类构造清锚字节 [+0x58]=0 站 0x6f782012）；通道二＝带区间 [0x6f76f000,0x6f790000) 真流扫描（边界走查函数枚举·真指令边界验证）闭包容器 17 区段内零真站＝真站全属他对象族（相机 ctor 十二站 +0x70..+0xa4·相机带构造体 FUN_6f7850b0 三站 0x6f7850cc/0x6f785108/0x6f785110 写相机记录 +0x7c/+0x70/+0x78·工厂/拷贝体计数站）＝相机族中段「有写」对照附件族「零写」（恒 malloc 初值）＝非负结论口径：记录带基址他读者通道静态未穷尽（沿留按需）；**勘误候选登记（不翻原文·归 e0302 归属窗）＝第 112 轮「ECX=记录+0x58 内联事件名」读法失去写方支撑**（cdd0 站 0x6f77cef6 mov ecx,[ebp-0x10]＋0x6f77cef9 add ecx,0x58＝ECX=记录+0x58 定谳·候选读法预留/未用参数区）＝方法学登记＝字节模式启发式假阳（c280 尾 jne 操作数字节 0x75·删器农场 push 序错位解码）＝真流验证为必要精筛。②**记录族子类全图（⑤闭）**＝基类 E8 恰 8 子类站全指基类本体·子类型码 {0=H 0x6f784cc0 纯 thunk,1=E,2=F,3=A,4=C,5=B,6=G,7=D=附件}·vt 表 {基 cfb0,D cfb8,A cfc0,E cfc8,F cfd0,C cfd8,B cfe0,G cfe8}（H 承基）·子类自有域全 ≥+0xc4（B 最长至 +0x1a4 周期 {清,清,-1,1}）＝八族中段全零写·FUN_6f781dc0＝33 条 bare ret 31 清站 [+0,+0x78]（word@+0x24 站 0x6f781e00）·dtor 删除器农场旁证＝相机删器 FUN_6f782550 {push 0x6f782d30, push 0xdc}/附件删器 FUN_6f782670 {push 0x6f783830, push 0xdc}＝0xdc 元素尺寸正名旁证·vt 槽位三表各单槽 thunk＝无虚写通道。③**FUN_6f789eb0＝定位槽只读体（②证据面·第 116 轮增量五定位块写方补正）**＝135 条 ret 8·this(this=edi=&rec+0xc4) 全程对记录只读 {+0x14 哨兵/+0x4 节点/+0xc 数组}·七站写全部经 esi=[ebp+8]＝cdd0 传入 ebx+0x28 骨槽（写序号时窗值非写记录）＝定位块消费侧写方＝无；callees {6f789830×2,6f789940,6f789960}＝**任务②答＝+0x24/+0x40 与相机记录 [+0x24..+0x6f) 闭包内写方零＝恒 malloc 初值**。
- **验证**（纯取证零码·cargo 门不适用；全量未跑〔多窗口令〕）＝探针 `evidence/parsers/probe_render_mtx3_ev.py` **107/107 PASS**（S1 八子类图谱/S2 闭包零写/S3 定位槽只读/S4 cdd0 分派钉/S5 FUN_6f781dc0/S6 真流扫描）`--write` 双跑＋`--check` 双跑同哈希 sha256 `6ba4f0d2aacc4fb74295e39e03bb8e6cd4e9d751d1db0ad155dd1cc9ef67f99c`（--write 口径 107/--check 口径 108 含 summary_hash 检·摘要 `evidence/summaries/render-mtx3-ev.txt` 纯 LF）；自检红两轮＝期望计数（0x58 锚排除后 19/8·S5 31 清站）与 stub H 端点/子类型站（entry 直推非 +1）＝「自检红先核自己钉值」先例续证。
- **登记面**＝`docs/evidence/e0302.md`（增补·事实㊺–㊼＋勘误候选·BLOBFILE 自落位前一刻 HEAD blob 纯 LF 尾追加·显式 --base）＋台账本节（同口径）＋`docs/tracks/tr-render.md`（前沿行第 122 轮置顶·第 121 轮降前序·同口径）＋探针/摘要两新件＋任务记录 `.zcode/plans/render-mtx3-ev-20261216.md` 追加 R122 节＝工作件留 `.local/render-mtx3-ev/`（recon 脚本/bodies_dump/blob 件/tmp）不入仓＝`EVIDENCE.md`/`TRACKS.md` 索引 token 零触碰＝`crates/` 零触碰＝他窗在途件零触碰零代修零卷入。
- **沿留移交（第 123 轮起）**＝第 119 轮沿留①②⑤闭合＝余③slot1 子对象 vt 0x6f96476c 全 16 槽函数族与 +0xc0 运行期间接写方（寄存器间接深链·按需）④FUN_6f7841e0/FUN_6f785920 拷贝编排两体与 0x6f7884xx/0x6f7889xx dtor 侧对称四体（按需）＋相机/附件带基址他读者通道（记录可达性旁路·按需）＋第 122 轮（RENDER-TAIL3-EV）沿留①–④原样接转（e0264 域 U-2..U-8·bd830 callers 语境·ca630 池归属·产品侧接线）＝下一棒按台账末节沿留自任接续。
- **任务与号位**：调度派工令（worldrender 台账末节现读顺延·e0264 域件·接棒 RENDER-TAIL3-EV）＝fetch 后 HEAD `d8db691d`（本地领先 origin/main `f18c261a` 一笔＝班中 RENDER-MTX3-EV R123 先落〔e0302 域·与本窗 e0264 面零交集〕）＝台账末节现读第 123 轮＝取号 **R124** 零撞号＝前身窗现态核（sess_7bafd265 idle·R122 03959544 已落库在 git log＝无复活撞车）＝任务面＝R123 沿留移交「第 122 轮（RENDER-TAIL3-EV）沿留①–④原样接转」之①（bd830 其余 callers 站语境体级）＋②（ca630 池 0x6fbba124 归属域与 0x6f95d448 类名）＝避让核（RENDER-MTX3-EV＝e0302 域勿取；盘面 M 三件〔audio-asset-ledger/e0264/tr-audio〕＝BLOBFILE 提交陈旧工作树基形态〔diff 全为「删除已落库内容」〕零触碰·读档一律走 HEAD blob）。基准哈希 Game.dll sha256 `e04d1716…0c3a`（探针 S0 断言）。
- **查库先行（命中即引零重证）**：增补十八（bd830/ca630/双 vtable/slot28 站/callers 9 站谱）＋E-0140 事实①＋E-0097 勘误②＋E-0055＋e0223 R97⑤/L900/L902＋R120 落码面②＝零新 raw 零新 E-ID 零 REA job（零桥 capstone 通道全程）。
- **定谳面（e0264.md 增补十九）**＝①**bd830 callers 五站语境体级（沿留①·9 站总谱余面全闭）**：站 0x6f2ca60a ∈ FUN_6f2ca570（83 条 ret 4）＝界面懒建臂 A（门 [arg1+0x10]==4＋[this+0x340] 容器 0x6f0be360 门→FUN_6f291650 查询→懒建 [this+0x2fc]（0x6f0909c0(ecx=全局类 0x6f979e58, edx=this)→FUN_6f2e1700(frame, 0x1a, this, 1)）→**bd830(frame+0xb4, slot=6, 0.1f, 0.1f, 1)**→bd630(+0xb4,1)→FUN_6f0573d0→FUN_6f2ec430）；站 0x6f2d3483 ∈ FUN_6f2d33f0（74 条）＝同构臂 B（容器 +0x33c/FUN_6f2c12c0·bd830 逐指令同参）；站 0x6f2dd9b4 ∈ FUN_6f2dd920（82 条）＝同构臂 C（容器 +0x338/FUN_6f291650·同参）；站 0x6f2e4c84 ∈ FUN_6f2e4bd0（69 条 ret 8）＝**九宫角选择臂**（esi=this+0xb4 内嵌子对象→vt+0x10 门→x 维 vt+0x18+arg1 后 `comiss 0.8f([0x6f97b49c])` seta bl＝0.8f>X+offset；y 维 vt+0x1c `fsubr arg2` 后 `comiss 0.0f([0x6f950d84])` seta al＝arg2−Y>0→四分支 {bl,al}→slot {1,1}→0(TL)/{1,0}→6(BL)/{0,1}→2(TR)/{0,0}→8(BR)＝**E-0140 九宫/E-0097 槽序三方对合**→FUN_6f0bcb50(esi,1) 条件失效薄体→bd830(esi, 角slot, arg1, arg2, 1)→bd630）；站 0x6f3811ba ∈ FUN_6f380f40（277 条 ret 4·SEH）＝**CInfoBar 构造体**（vt 0x6f99197c·RTTI '.?AVCInfoBar@@'·[+0x124]=1/+0x128=7/+0x12c=0 初值→bd8a0 相对锚通道（0.309375f, 0, arg1, 6, 6 信封）→bd960(0.188125f)/bd7c0(0.1140625f)→五子对象 0x6f090a60 全局类族 {0x6f98b66c/688/6a8/b774/b790}→Storm 0x6f120628 分配五站 {0x134/0x148/0x124/0xe8/0xc4}→**bd830([edi+0x14c], slot=8(BR), 0.6f, 0.0f, 1)**→[+0x150] 锚面链）。②**池归属域与类名（沿留②闭）**：0x6f95d448 RTTI＝'.?AVCFramePoint@@'·**勘误候选（不翻原文·归本档）＝增补十八「vtable=0x6f95d45c（CFramePoint 基类）」类名标注反置＝0x6f95d45c 实为 CFramePointAbsolute·0x6f95d448 才是 CFramePoint 再基类**（父子链两支并存·槽位平行读法不变）；池 0x6fbba124 落 .data 无文件 backing 区〔0x6fbb8000, 0x6fbfa63c)＝运行期 BSS 单例；静态初始化器 FUN_6f09d4d0＝四池族 {0x6fbb9e60←eh 0x6fb7cd40, 0x6fbb9e4c←eh 0x6fb7cd20, **0x6fbba124←eh 0x6fb7cc78（ca630 同源）**, 0x6fbba138←eh 0x6fb7cc9c} 全走 FUN_6f04d0f0(1,-2,eh)；薄桩 FUN_6f098940＝同池同参构造 {1,-2,0x6fb7cc78,ecx=池,call,ret}；尾跳桩 0x6f944030＝{mov ecx,池; jmp 0x6f04d0e0}·安装站 0x6f002f50＝{push 0x80; push 0xc; mov ecx,池; call 0x6f04d0a0; push 0x6f944030; call 0x6f77121f; pop ecx; ret}；imm32 引用普查＝.text 恰 6 站 {0x6f002f58, 0x6f09894a, 0x6f09d584, 0x6f0ca5e2(=ca5b0 释放), 0x6f0ca63d(=ca630 分配·在档), 0x6f944031}＝消费面全图；ca5b0 补形＝vt+0xc 门→析构支 {vt+0 析构→释放信封 **{0x28 元素尺寸, 0x6f95d480 删除器标识, esi, ecx=池, call 0x6f04d1f0}**}。
- **验证**（纯取证零码·cargo 门不适用；全量未跑〔多窗口令〕）＝探针 `evidence/parsers/probe_render_tail4_ev.py` **141/141 PASS**（S1 五站宿主/S2 同构三联/S3 九宫角臂/S4 CInfoBar 构造/S5 RTTI 四枚/S6 池归属域/S7 float 常量族/S8 callers 双码谱）`--write` 双跑＋`--check` 双跑同哈希 sha256 `93ef9747c9a9a4b1ab15c559de4a630e8bd82c68aaa262d879a8376e64b8a6ea`（摘要 `evidence/summaries/render-tail4-ev.txt` 纯 LF）；自检红一轮＝S3 站窗宽度两笔（14→12→11·窗头落分支尾）＝「自检红先核自己钉值」先例续证。
- **登记面**＝`docs/evidence/e0264.md`（增补十九·BLOBFILE 自落位前一刻 HEAD blob 纯 LF 尾追加·显式 --base）＋台账本节（同口径）＋`docs/tracks/tr-render.md`（前沿行第 124 轮置顶·第 123 轮降前序·同口径）＋探针/摘要两新件＋任务记录 `.zcode/plans/render-tail4-ev-20261216.md` 新件＝工作件留 `.local/render-tail4-ev/`（recon1–3 脚本/五站 dump/池域 dump/blob 件）不入仓＝`EVIDENCE.md`/`TRACKS.md` 索引 token 零触碰＝`crates/` 零触碰＝他窗在途件零触碰零代修零卷入。
- **沿留移交（第 125 轮起）**＝①R122 沿留③④原样接转（消费注记十沿留②–⑦＝U-2..U-8＋U-8 产品侧接线归消费刀）；②本窗新增＝CInfoBar 初始化两体（FUN_6f381530/FUN_6f381bf0）与 [edi+0x150] 锚面链被调（bd8a0 六参信封参序/bffc0/c1020·按需）；③站④内嵌子对象接口三方法体（vt+0x10/0x18/0x1c）与 FUN_6f0bcca0 前置体（按需）；④池域三邻函数（0x6f04d0a0/d0e0/d1f0）与 0x6f77121f 安装器、0x6f944030 桩族运行期语义（他机/按需）；⑤ca5b0 元素尺寸 0x28 与删除器标识 0x6f95d480 类归属（0x6f95d480＝CFramePointRelative vt 尾后 dword 形态·按需）；⑥三臂宿主大 this 类身份与 0x6f979e58 RTTI 名空洞（运行期/谱按需）；⑦e0302 域余件归 MTX3 系窗原样＝下一棒按台账末节沿留自任接续＝本刀落库即收班不自任接续。
- **任务与号位**：同窗自任接续第二刀（R124 落库后 ListSessions＋git log 核避让＝render 线全 idle 无窗在做 e0264 域·同域沿留 U-2/U-4/U-5/U-6 四件静态可闭）＝落位基点现读 HEAD `b116ff17`＝取号 **R125** 零撞号＝基准哈希双符（探针 T0 断言）＝查库先行核四件在档状态（U-6 命中 e0231/e0250 多面在档＝核转销案零新取证；U-2 命中 R107 沿留① COL 面＋e0223:763 CLayoutFrame 次基；U-4 命中增补九 A/B Adro vt 0x6fa1365c＋E-0310 Q2 getter 族）＝零新 raw 零新 E-ID 零 REA job（零桥 capstone 全程）。
- **定谳面（e0264.md 增补二十）**＝①**U-2 全闭**：CWorldFrameWar3 +0xb4 副基类名＝**CLayoutFrame 次基**（COL 0x6fa86c34→CHD 0x6fa86bec {n=6, pBCA 0x6fa86bfc}→BCD 链 {CWorldFrameWar3, CFrame, CLayer, CObserver, TRefCnt, **CLayoutFrame@where=180**}＝与 e0223:763 同构对合·**消费注记十「CTextArea」暂称勘误候选（正名 CLayoutFrame 次基·与增补十九站④内嵌子对象同类）**）＋副表 9 槽逐槽体全形（slot0 rect 全局带广播 {[0x6fb66358]/[0x6fb66360]=2.1250238f/[0x6fb66368..77]}＋slot1 查后转＋slot2 MI thunk（sub ecx,0xb4+jmp 0x6f361130）＋slot3 [ +0x54] 旗写两支（bit6 门→FUN_6f0a1600/置 1）＋slot4 rect getter（[+0x54] 门→movdqu [+0x44]）＋slot5 +0x60 变化传播臂（eps 2.3841858e-07）＋slot6/7 [+0x60]×[+0x58]/[+0x5c] 薄积＋slot8 主对象 bit3 位读）＋**rect [+0x44] 16B 写方＝FUN_6f0bd920（22 条·旗站 [+0x54]=1＋movdqu 写站 0x6f0bd93e＋[+0x64] 脏门→0x6f0bc8d0）＝slot4 getter 配对**（子对象邻域写站零负结论通道）。②**U-4 全闭**：vt+0x3cc/0x3d0 两薄 getter 全形（`*out=[ecx+0xf8]`/`[ecx+0x100]`）＋**[Adro+0xf8]/[+0x100] 写方＝基 ctor FUN_6f3cc960 两站（0x6f3cc9af/0x6f3cc9c4）初值 [0x6fbb81d4]（BSS 空句柄全局）＝双句柄对形态 {+0xf4,+0xf8}/{+0xfc,+0x100}（0x6f96fd80 头）＝「卸在 Adro 目标点坐标」读法存疑勘误候选（不翻原文）**＋**[cargo+0x50] 写方＝ctor 链层 2 FUN_6f3cac90 站 0x6f3cacfb 初值 0＝「能力数据主字段号」槽（ctor 缺省 0→运行期装载链写实际字段号〔静态闭包外·负结论双通道〕→FUN_6f3f6920/FUN_6f3f7410/FUN_6f3f78b0 按号取值族〔E-0310 在档〕）**＋ctor 链全图 FUN_6f555200→6f3cc960→6f3cca20→6f3cac90→6f3cd9a0。③**U-5 闭**＝FUN_6f38e220 全形 21 条＝2 幂上取整（n&(n−1) 迭代·<1→cmovb 1）＋≥0x40 支 [pool+0xc]=0x40 上限写＝与 FUN_6f6ebeb0 同构对合。④**U-6 销案**＝FUN_6f03d790 e0231/e0250 多面在档＝「未在档」沿留陈旧·查库核转零新取证。
- **验证**（纯取证零码·cargo 门不适用；全量未跑〔多窗口令〕）＝探针 `evidence/parsers/probe_render_tail4b_ev.py` **60/60 PASS**（T1 六链/T2 副表 9 槽/T3 旗写与 rect 写方/T4 粒度体/T5 vt 槽体/T6 ctor 链）`--write` 双跑＋`--check` 双跑同哈希 sha256 `5adc22469ea278867c34d8ed731673fa21ac8ccf2bd8c9ff7cda7e6acc421dff`（摘要 `evidence/summaries/render-tail4b-ev.txt` 纯 LF）；自检红一轮四笔（thunk imm32 形/bare ret 尾空格 strip）全自身钉值缺陷＝「自检红先核自己钉值」先例续证。
- **登记面**＝`docs/evidence/e0264.md`（增补二十·BLOBFILE 自落位前一刻 HEAD blob 纯 LF 尾追加·显式 --base b116ff17）＋台账本节（同口径）＋`docs/tracks/tr-render.md`（前沿行第 125 轮置顶·第 124 轮降前序·同口径）＋探针/摘要两新件＋任务记录 `.zcode/plans/render-tail4-ev-20261216.md` 追记 R125 节＝工作件留 `.local/render-tail4-ev/` 不入仓＝`EVIDENCE.md`/`TRACKS.md` 索引 token 零触碰＝`crates/` 零触碰＝他窗在途件零触碰零代修零卷入。
- **沿留移交（第 126 轮起）**＝①R122 沿留③余项原样接转（U-3/U-7/U-8 全运行期面）；②本刀新增微项全按需（FUN_6f0a1600 全形/FUN_6f0bd310 数学臂/FUN_6f0bc8d0 脏传播/FUN_6f0bd7e0 setter/FUN_6f0bc910 门体与 [0x6fbba120]/0x6fbb81d4 空句柄全局语义〔运行期〕/[cargo+0x50] 运行期装载链写方〔装载域窗/他机〕）；③增补二十 B「双句柄对」与增补十九「CFramePointAbsolute」两勘误候选归本档归属窗裁定；④e0302 域余件归 MTX3 系窗原样＝本刀落库即收班不自任接续（同域余面全为运行期/按需微项＝无下一件可独立闭合）。
