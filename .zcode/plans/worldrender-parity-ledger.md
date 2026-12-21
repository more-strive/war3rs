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

> 早期区段（第69..309轮 轮次节及区段内附节）已归档至 `worldrender-parity-ledger-archive.md`（2026-12-21 拆分；逐行字节原样搬迁）。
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

> 早期区段（第69..309轮 轮次节及区段内附节）已归档至 `worldrender-parity-ledger-archive.md`（2026-12-21 拆分；逐行字节原样搬迁）。
## w44 第310轮（2026-12-21）：RENDER-STORMTARG6-EV 取证窗续棒（render 台账 R310·R308 节沿留移交①兑现＋余力②＝六阶新靶 4 枚 own-body 逐句展开＋b8b0 宿主 caller 谱＝Storm!#581 双 join·零桥 capstone＋Storm.dll PE 直读·零新 REA job·全量未跑〔多窗口令〕）

- 对账与取号＝续棒令受理＝开工 fetch HEAD==origin/main==9254d227（本窗 R308 落库笔）＝班中基点前移零笔（提交时现读复核）＝**班中基点前移一笔 7fa833614（RENDER-FUNCDOM6-EV render 台账 R309＝注记一百一十三＝占号一百一十三＋占台账轮号 R309＝本窗让号改取 R310＋注记一百一十四〔㊱让号先例同谱〕）**＝render 台账末节现读 R309＝取 R310＝「## w44 第310轮」台账/tr-render 前沿行/证据档注记号头（一百一十四）/件名谱 stormtarg6/EVIDENCE token/git log 六处零占用现读核＝Game.dll sha256 e04d1716…0c3a＋Storm.dll sha256 f8f519cf…e63eb 动前实跑一致＝sentinel clean＝盘面他窗在途件零触碰零卷入＝crates 零触碰。

- 查库先行＝5 针全库检索＝35290/35410/ee0c/ef00 各仅 R308 登记级＝own-body 零在档＝空洞成立＝b8b0 命中甄别＝e0033 序号表既档＋R308 既钉＝caller 谱/ord join 面零在档＝本刀展开。

- 主面①＝4 靶 extent live==PIN 首钉＝35290 382B/200 cc_wall pre10＋35410 111B/51 ret_cc pre3＋ee0c 235B/55 cc_wall pre0（⊂ec16＝R304 targ29 体·内点形）＋ef00 252B/91 ret_cc pre9（**head8 518d4c24＝非标序言形起头〔R265 PRO_BACK 非标序言族同谱新形〕**）＝全 SEQ 397 条逐件恒等＝census 三通道（35290/35410 唯一站∈35480 既钉承·ee0c E8=6 跨域·ef00 E8=8＋E9=2 宽谱）＝NEWT6 双向交叉核 4 站 misses=0＝ord 零映射＝出站 call 表 18 站（targ3 3＋targ29 7＋ind IAT 3＝strchr/isdigit/memmove 导入表解名逐位合＋七阶新靶 1 {ef79 登记}）＝门站零命中＋克隆族恰 0＝域词 UNPROVEN 不猜。

- 余力②＝b8b0 宿主 caller 谱＝**Storm!#581 双 join（live 导出表＋e0033 既档 406 条）**＝extent 51B/23＝R308 B8DC_HOST 既钉零漂移承＝caller 谱 E8 0/E9 0＝Storm 域内静态零直呼＋dw 数据槽 1 {0x15046568}＝间接通道谱形（R265 同谱承）＋外部入口他机承＝差值门域词 UNPROVEN 承。

- join＝live 复验零漂移＝R308/R305/R304 PIN ast 提取＋e0033 既档承＝验证＝probe_render_stormtarg6_ev.py **496/496 SELF-CHECK ALL PASS**＝--write 双跑＋无参复跑同哈希 sha256 b050473c…（摘要 render-stormtarg6-ev.txt 3560B 纯 LF·探针 48f907dd… 64049B·PIN 全机械读数注入零手抄〔builder build_stormtarg6.py→facts16.json＋add_imports6.py〕·生成期检查侧红三笔全检查侧修正零机器读数改动）＝docs/EVIDENCE.md 触及加跑 evidence_index_format 隔离树实测 6 passed 0 failed。

- 账目＝docs/evidence/e0291.md（取证注记一百一十四·BLOBFILE 自 HEAD blob（7fa833614）纯 LF 尾追加·显式 --base·一百一十三节在基零触碰〔FUNCDOM6 笔承原样〕）＋本台账 R310 节（同款·R297–R309 节在基零触碰）＋docs/tracks/tr-render.md（前沿 R310 置顶·动态锚第一条前沿行〔R309 FUNCDOM6 行〕1:1 前插·行数 195→196·未触区逐行字节恒等断言内置）＋docs/EVIDENCE.md（E-0291 行增补列＝**迁档瘦身两笔「BITNAME（136）；」「NEGCLOSE（137）；」整段迁详情档**（承载＝注记一百零四〔AUDIO-BITNAME〕/一百零五〔AUDIO-NEGCLOSE〕节头在档机械核·迁档先例同谱〔FUNCDOM4 两段迁同谱〕）＋尾加段「；STORMTARG6（R310）」＝格 155→145≤160〔脚本实测回填〕·段全≤50·混合行尾档行级字节替换·该行 CRLF 终止保留·CR 总数守恒·恰一行差恰一格差断言）＋evidence/parsers/probe_render_stormtarg6_ev.py＋evidence/summaries/render-stormtarg6-ev.txt 两新件（PATH=blobfile 等号形）＋任务记录 .zcode/plans/render-stormtarg6-ev-20261221.md（工作树形）＝crates 其余零触碰＝工作件留 .local/stormtarg6-ev-r309/ 不入仓。

- 沿留移交（R311 起·按需域窗）＝①七阶新靶 1 枚（ef79 own-body＝域窗另刀）＝②ee0c/ef00 跨域 caller 站宿主归容谱＝域窗（35290/35410 唯一站∈35480 既钉承）＝③六阶 4 靶域词＋b8b0 #581 外部入口通道＝域窗/他机承＝④R308③＋R307③＋R305②③＋R304③④⑤⑥承原样＝**R308 节沿留移交①「六阶新靶 4 枚」＋余力②「b8b0 宿主 caller 谱」就此闭面（落档不落码）**·本刀落库即收班不自任接续〔落库即补位制〕＝调度检索锚：本刀按提交哈希（本提交）或台账 R310 节「六阶新靶 4 枚就此闭面」句核落库＝提交后收班。
## w44 第311轮（2026-12-21）：RENDER-STORMTARG7-EV 取证窗续棒（render 台账 R311·R310 节沿留移交①兑现＋余力②＝七阶新靶 ef79 own-body 逐句展开＋ee0c/ef00 跨域站宿主归容谱 16 站·零桥 capstone＋Storm.dll PE 直读·零新 REA job·全量未跑〔多窗口令〕）

- 对账与取号＝续棒令受理＝开工 fetch HEAD==origin/main==afaf0ff8d（本窗 R310 笔＋SAVE 写码窗本机叠顶＝随带无害先例〔形态⑱〕）＝班中基点前移零笔（提交时现读复核）＝render 台账末节现读 R310＝取 R311＝「## w44 第311轮」台账/tr-render 前沿行/证据档注记号头（一百一十五）/件名谱 stormtarg7/EVIDENCE token/git log 六处零占用现读核＝Game.dll sha256 e04d1716…0c3a＋Storm.dll sha256 f8f519cf…e63eb 动前实跑一致＝sentinel clean＝盘面他窗在途件零触碰零卷入＝crates 零触碰。

- 查库先行＝ef79 仅 R310 登记级＝own-body 零在档＝空洞成立＝ee0c/ef00 站宿主归容谱零在档＝余力面空洞成立本刀展开。

- 主面①＝ef79 extent live==PIN 首钉＝131B/47 ret_cc pre0（sha 3fd7d9c9…·head8 85c0750f＝非标序言形起头〔85c0 test eax,eax 内点续流形·R265 同谱新形〕·[ef79,effc) 恰至 ef00 体尾＝内点尾延伸形）＝⊂ef00＝R310 targ6 体＝全 SEQ 47 条逐句恒等＝census E8=1 唯一站 0x1503ef66∈ef00＝ef00 自含调用图谱形＝NEWT7 双向交叉核 misses=0＝ord 零映射＝出站 6 站（targ3 3＋targ29 2＋栈槽 ind 1＝回调槽直呼无 IAT）＝门站零命中＝域词 UNPROVEN 不猜。

- 余力②＝ee0c/ef00 跨域 caller 站宿主归容谱＝16 站逐站三通道机读（membership/stream/edge 全 True）＝ee0c 6 站 6 宿主（09680 109B/42·eb20 662B/234·11a20 457B/137·23ca0 707B/198·2a130 89B/21·35480 955B/258 既钉承）＝ef00 10 站 9 宿主（08ed0 780B/203·148f0 141B/39·14980 147B/44·15f40 237B/63·16030 234B/62＝off 0x8 同构形族 5 宿主＋1c790 2511B/670 大件＋25ef0 483B/169＋35480 既钉承＋E9 双站同宿主 f260 79B/30）＝跨域 caller 宿主 extent 全首钉登记＝域窗沿留承＝域词不猜。

- join＝live 复验零漂移＝R310/R308/R305/R304 PIN ast 提取＋e0033 既档承＝验证＝probe_render_stormtarg7_ev.py **283/283 SELF-CHECK ALL PASS**＝--write 双跑＋无参复跑同哈希 sha256 271fb643…（摘要 render-stormtarg7-ev.txt 3880B 纯 LF·探针 24b7d12d… 41732B·PIN 全机械读数注入零手抄〔builder build_stormtarg7.py→facts17.json〕·生成期检查侧红六笔全检查侧/builder 侧修正零机器读数改动）＝docs/EVIDENCE.md 触及加跑 evidence_index_format 隔离树实测 6 passed 0 failed。

- 账目＝docs/evidence/e0291.md（取证注记一百一十五·BLOBFILE 自 HEAD blob（afaf0ff8d）纯 LF 尾追加·显式 --base·一百零九至一百一十四节在基零触碰）＋本台账 R311 节（同款·R297–R310 节在基零触碰）＋docs/tracks/tr-render.md（前沿 R311 置顶·动态锚第一条前沿行〔R310 STORMTARG6 行〕1:1 前插·行数 196→197·未触区逐行字节恒等断言内置）＋docs/EVIDENCE.md（E-0291 行增补列＝**合并瘦身一笔 STORMTARG 三段**「STORMTARG2（R304）；STORMTARG3（R305）；STORMTARG4（R307）」→「STORMTARG2＋STORMTARG3＋STORMTARG4（R304–307）」（承载＝注记一百零八/一百零九/一百一十一节头在档机械核·合并先例同谱＝4 token 合并段 53＞50 段断言拦获改 3 token）＋尾加段「；STORMTARG7（R311）」＝格 145→137≤160〔脚本实测回填〕·段全≤50·混合行尾档行级字节替换·该行 CRLF 终止保留·CR 总数守恒·恰一行差恰一格差断言）＋evidence/parsers/probe_render_stormtarg7_ev.py＋evidence/summaries/render-stormtarg7-ev.txt 两新件（PATH=blobfile 等号形）＋任务记录 .zcode/plans/render-stormtarg7-ev-20261221.md（工作树形）＝crates 其余零触碰＝工作件留 .local/stormtarg7-ev-r311/ 不入仓。

- 沿留移交（R312 起·按需域窗）＝①ee0c/ef00 归容谱新宿主 14 件 own-body＝域窗另刀（35480 既钉承）＝②off 0x8 同构形族域词＋ef00 系末端分派域词＝域词窗＝③六阶 4 靶域词＋#581 外部入口通道承原样＝域窗/他机＝④R310③＋R308③＋R307③＋R305②③＋R304③④⑤⑥承原样＝**R310 节沿留移交①「七阶新靶 ef79」＋余力②「ee0c/ef00 跨域站宿主归容谱」就此闭面（落档不落码）**·本刀落库即收班不自任接续〔落库即补位制〕＝调度检索锚：本刀按提交哈希（本提交）或台账 R311 节「七阶新靶 ef79 就此闭面」句核落库＝提交后收班。
## w44 第312轮（2026-12-21）：RENDER-FUNCDOM7-EV 取证窗续棒（render 台账 R312·R309 节沿留②兑现＝CRT teardown 链 init 侧配对体定谳（机读）＋teardown caller 站带归属定谳＋CRT 域词外延 slot 全普查·零桥 capstone＋Storm.dll PE 直读·零新 REA job·全量未跑〔多窗口令〕）

- 对账与取号＝续棒令受理（本窗 R309 落库 7fa833614 后同窗续棒）＝开工 fetch HEAD==origin/main==7fa833614（本窗 R309 落库笔）＝**班中基点前移三笔 {6caacbec1（RENDER-STORMTARG6-EV render 台账 R310＝注记一百一十四＝占号一百一十四＋占台账轮号 R310＝姊妹窗号位先落＝本窗让号）→afaf0ff8d（SAVE-E0092FIX-W save 域＝异档异面零交集）→f8c1f5a67（RENDER-STORMTARG7-EV render 台账 R311＝注记一百一十五＝占号一百一十五＋占台账轮号 R311＝姊妹窗连环先落＝本窗再让号改取 R312＋注记一百一十六〔㊱连环让号先例同谱〕）}**＝render 台账末节现读 R312＝取 R312＝「## w44 第312轮」台账/tr-render 前沿行/证据档注记号头（一百一十六）/件名谱 funcdom7/EVIDENCE token/git log 六处零占用现读核＝Storm.dll sha256 f8f519cf…e63eb 动前实跑一致＝盘面他窗在途件零触碰零卷入＝crates 零触碰。

- 查库先行＝initterm/fd8e/fd94/f492/f4a7/GAP 带面零在档＝空洞成立＝CRT 族 slot 普查面＝R306 已档 9+1 枚承·本刀新增 _initterm/_initterm_e/_lock 三槽＝外延面闭合。

- 主面①＝**init 侧配对体定谳＝CRT 族导入 11 槽机读（261 导入全普查·导入描述符全走）＝{_initterm_e@0x15041214/_initterm@0x15041218/_onexit@0x15041244/__dllonexit@0x15041248/_unlock@0x15041250/_lock@0x15041254/_amsg_exit@0x15041224/_except_handler4_common@0x1504122c/__crtUnhandledException@0x1504123c/__crtTerminateProcess@0x15041238/__CppXcptFilter@0x15041228}＋KERNEL32!IsDebuggerPresent@0x150410b0**＝.text 全扫 ff15/ff25 上游直查仅得 2 站＝**jmp-thunk 带 0x1503fd8e 60B/12 insns cc_wall extent/sha256 live==PIN 首钉（至 0x1503fdca int3 墙·sha 359e37fb…）＝{fd8e=jmp[0x15041218]→_initterm·fd94=jmp[0x15041214]→_initterm_e·fd9a push/call/pop/ret 反入 trampoline·fda6..fdc4 六 jmp 桩}＝位处三族带外（OUTSIDE）**＝上游 E8 callers {0x1503f492→_initterm_e 桩·0x1503f4a7→_initterm 桩}双双∈GAP 带＝**启动序位序机读 f492 低址先现于 f4a7（语义 UNPROVEN·仅位序观察）**。

- 主面②＝teardown caller 站带归属定谳＝E8 全扫描＋归属机读＝FAM1 内 4 站 {_unlock←ecb8/__dllonexit←ec7e/__crtUnhandledException←ecec/__crtTerminateProcess←ed09}＋GAP 带 3 站 {type_info dtor←f237/_amsg_exit←f35a+f477}＝**GAP 带 [0x1503eef7,0x1503fad4) 3037B＝FAM1 common_end 起·FAM2 首 seg 止＝init/startup 未钉域（五站俱在）＝own-body 展开域窗沿留承**＝生成期检查侧红三笔全检查侧机械勘正零机器读数改动（fb52 桩名手抄错配→type_info dtor·host extent 异基 24B→pin_canon 60B 归一·ff25_slots 实为 ff25/ff15 混载 IAT 站表双形并录）。

- join＋验证＝live 复验零漂移＝R306 三带 container sha live==PIN＋R309 三带 container/common_end extent live==PIN＋E-0221/R305 ba80 骨架引用即闭零重证＝probe_render_funcdom7_ev.py **87/87 SELF-CHECK ALL PASS**＝--write 双跑＋--check 复跑同哈希 sha256 7f740e4c…（摘要 render-funcdom7-ev.txt 2552B 纯 LF·探针 da237846… 26377B·PIN 全机械读数注入零手抄〔builder recon7.py→recon7b/c/d/e→facts7.json→gen_probe7.py·join 常量自 R306/R309 探针 PIN ast 提取〕）＝docs/EVIDENCE.md 触及加跑 evidence_index_format 隔离树实测 6 passed 0 failed。

- 账目＝docs/evidence/e0291.md（取证注记一百一十六·BLOBFILE 自 HEAD blob（afaf0ff8d）纯 LF 尾追加·显式 --base·一百一十四节在基零触碰）＋本台账 R312 节（同款·R297–R310 节在基零触碰）＋docs/tracks/tr-render.md（前沿 R312 置顶·动态锚第一条前沿行〔R312 STORMTARG7 行〕1:1 前插·行数 198→199·未触区逐行字节恒等断言内置）＋docs/EVIDENCE.md（E-0291 行增补列＝**FUNCDOM6（R309）段迁档瘦身**（承载＝注记一百一十三节头在档机械核＋本提交消息留痕·迁档先例同谱）＋尾加段「；FUNCDOM7（R312）」＝格 154→154≤160·余量 6·恰一行差恰一格差断言）＋evidence/parsers/probe_render_funcdom7_ev.py＋evidence/summaries/render-funcdom7-ev.txt 两新件（PATH=blobfile 等号形）＋任务记录 .zcode/plans/render-funcdom7-ev-20261221.md（工作树形）＝crates 其余零触碰＝工作件留 .local/render-funcdom-ev-r299/ 不入仓。

- 沿留移交（R313 起·按需域窗）＝①GAP 带 3037B own-body 展开＝域窗另刀＝②init/teardown 全链业务语义域词＝域窗承（位序/归属机读已闭合）＝③fd8e 带六 jmp 桩对应 IAT 槽解名＝域窗随带面补＝④R311 沿留①②③④承原样（ee0c/ef00 归容谱新宿主 14 件/off 0x8 同构形族域词/六阶 4 靶域词＋#581 外部入口）＝⑤R305/R304 及更早沿留承原样＝**R309 节沿留②「CRT teardown 链 init 侧配对体／CRT 域词外延」就此闭面（机读级配对＋归属＋slot 外延定谳·落档不落码）**·本刀落库即收班不自任接续〔落库即补位制〕＝调度检索锚：本刀按提交哈希（本提交）或台账 R312 节「init 侧配对体就此闭面」句核落库＝提交后收班。
## w44 第313轮（2026-12-21）：RENDER-STORMTARG8-EV 取证窗续棒（render 台账 R313·R311 节沿留移交①兑现＝归容谱新宿主 13 件 own-body 分批铺面·零桥 capstone＋Storm.dll PE 直读·零新 REA job·全量未跑〔多窗口令〕·节序跳跃如实注记＝R312 号位姊妹窗 FUNCDOM7 已落库本窗按调度令取 R313）

- 对账与取号＝续棒令受理＝开工 fetch HEAD==origin/main==afaf0ff8d（本窗 R311 落库基）＝**班中基点前移两笔 {7f547d1db（RENDER-FUNCDOM7-EV render 台账 R312＝注记一百一十六＝占号一百一十六＝本窗让号改取一百一十七〔㊱让号先例同谱〕·其 E-0291 编辑迁 FUNCDOM（R300）段前已被本窗 R305 笔迁走＝如实甄别）}＝render 台账末节现读 R312＝取 R313＝「## w44 第313轮」台账/tr-render 前沿行/证据档注记号头（一百一十七）/件名谱 stormtarg8/EVIDENCE token/git log 六处零占用现读核＝Game.dll sha256 e04d1716…0c3a＋Storm.dll sha256 f8f519cf…e63eb 动前实跑一致＝sentinel clean＝盘面他窗在途件零触碰零卷入＝crates 零触碰。

- 查库先行＝13 针全库检索＝8 件零在档＋5 件有既档承档面甄别（08ed0＝e0227 GMFA 表第 3 行·14980＝e0043 MPQ 压缩表槽『未取证（入口已定）』＝本刀兑现面·2a130＝e0180 Storm!585 三站承·1c790＝e0221 logger 同址承·25ef0＝e0033/e0006 ord 名表）＝extent 全库零 pin＝own-body 空洞成立本刀展开。

- 主面①＝13 件 extent R311 既钉零漂移承（live==PIN 9 字段逐件）＋census/calls/gates 谱首钉＋**分批方案如实写明〔VTDOM7 先例同谱〕＝小体 5 件全 SEQ 逐句**（2a130 89B/21·f260 79B/30·09680 109B/42·148f0 141B/39·14980 147B/44＝178 条）**＋中体 4 件段级登记**（11a20 457B/137·15f40 237B/63·16030 234B/62·25ef0 483B/169·SEQ＝域窗沿留）**＋大件 4 件登记不展开**（08ed0 780B/203·eb20 662B/234·23ca0 707B/198·1c790 2511B/670）＝census 三通道（dw 3 件）＝NEWT8 双向交叉核＝R311 登记站 16 站既钉承＝ord 三笔双表 join（2a130=#585/1c790=#461/25ef0=#191 SFileSetFilePointer＝live＋e0033 VA＋#191 名表双档装饰名逐位合＝e0033 parse $ 锚漏收有名行勘正）＝其余 10 靶零映射＝出站 call 表 226 站（targ19 44＋targ6 12＋targ3 9＋six 18＋newt9 54 靶宽谱登记）＝ind IAT 30 站 27 槽解名谱（KERNEL32 19＋MSVCR120 6＋USER32 3）＝门站零命中＋克隆族恰 0＝域词 UNPROVEN 不猜。

- join＝live 复验零漂移＝R311 PIN ast 提取（STATION_HOSTS 13 宿主 pin）＋e0033/e0006/e0227/e0043/e0180/e0221 既档承＝验证＝probe_render_stormtarg8_ev.py **444/444 SELF-CHECK ALL PASS**＝--write 双跑＋无参复跑同哈希 sha256 76cee6be…（摘要 render-stormtarg8-ev.txt 13679B 纯 LF·探针 c51051aa… 91344B·PIN 全机械读数注入零手抄〔builder build_stormtarg8.py→facts18.json〕·生成期检查侧红四笔全检查侧/builder 侧修正零机器读数改动）＝docs/EVIDENCE.md 触及加跑 evidence_index_format 隔离树实测 6 passed 0 failed。

- 账目＝docs/evidence/e0291.md（取证注记一百一十七·BLOBFILE 自 HEAD blob（7f547d1db）纯 LF 尾追加·显式 --base·一百一十六节在基零触碰〔FUNCDOM7 笔承原样〕）＋本台账 R313 节（同款·R297–R312 节在基零触碰·节序跳跃如实注记）＋docs/tracks/tr-render.md（前沿 R313 置顶·动态锚第一条前沿行〔R312 FUNCDOM7 行〕1:1 前插·行数 197→198·未触区逐行字节恒等断言内置）＋docs/EVIDENCE.md（E-0291 行增补列＝**迁档瘦身一笔「FUNCDOM2＋FUNCDOM3＋FUNCDOM4＋FUNCDOM5（R301–306）；」整段迁详情档**（承载＝注记一百零三/一百零六/一百零七/一百一十节头＋台账第301/302/303/306 轮节头在档机械核·迁档先例同谱）＋尾加段「；STORMTARG8（R313）」＝格 154→128≤160〔脚本实测回填〕·段全≤50·混合行尾档行级字节替换·该行 CRLF 终止保留·CR 总数守恒·恰一行差恰一格差断言）＋evidence/parsers/probe_render_stormtarg8_ev.py＋evidence/summaries/render-stormtarg8-ev.txt 两新件（PATH=blobfile 等号形）＋任务记录 .zcode/plans/render-stormtarg8-ev-20261221.md（工作树形）＝crates 其余零触碰＝工作件留 .local/stormtarg8-ev-r313/ 不入仓。

- 沿留移交（R314 起·按需域窗）＝①大件 4 件 own-body 逐句（08ed0/eb20/23ca0/1c790＝域窗另刀）＝②中体 4 件 SEQ 全录＝域窗＝③newt9 54 靶宽谱甄别归容＝域窗＝④ord 三笔名体域词＋IAT 27 槽域词＝域词窗/按需＝⑤R311②③＋R310③＋R308③＋R307③＋R305②③＋R304③④⑤⑥承原样＝**R311 节沿留移交①「归容谱新宿主 13 件分批铺面」就此闭面（小体全 SEQ＋中体段级＋大件登记·分批方案如实写明·落档不落码）**·本刀落库即收班不自任接续〔落库即补位制〕＝调度检索锚：本刀按提交哈希（本提交）或台账 R313 节「归容谱新宿主 13 件分批铺面就此闭面」句核落库＝提交后收班。
## w44 第314轮（2026-12-21）：RENDER-FUNCDOM8-EV 取证窗续棒（render 台账 R314·R311 节沿留②兑现＝off 0x8 同构形族域词（机读同构证书）＋ef00 系末端分派域词（尾韵布局位精确）·零桥 capstone＋Storm.dll PE 直读·零新 REA job·全量未跑〔多窗口令〕）

- 对账与取号＝续棒令受理（本窗 R312 落库 7f547d1db1ca 后同窗续棒）＝开工 fetch HEAD==origin/main==7f547d1db1ca（本窗 R312 落库笔）＝**班中基点前移一笔 4f99a788c（RENDER-STORMTARG8-EV render 台账 R313＝注记一百一十七＝占号一百一十七＋占台账轮号 R313＝姊妹窗号位先落＝本窗让号改取 R314＋注记一百一十八〔㊱连环让号先例同谱·三度撞号链 R310→R311→R313 全让〕）**＝render 台账末节现读 R313＝取 R314＝「## w44 第314轮」台账/tr-render 前沿行/证据档注记号头（一百一十八）/件名谱 funcdom8/EVIDENCE token/git log 六处零占用现读核＝Storm.dll sha256 f8f519cf…e63eb＋Game.dll sha256 e04d1716…0c3a 动前实跑一致＝盘面他窗在途件零触碰零卷入＝crates 零触碰。

- 查库先行＝同构形族/末端分派面仅 R311 登记级＝展开面零在档＝空洞成立本刀展开。

- 主面①＝**off 0x8 同构形族证书＝5 宿主 {08ed0 780B/203 ret0x14_cc·148f0 141B/39 ret0x10_cc·14980 147B/44 ret0xc_cc·15f40 237B/63 ret0xc_cc·16030 234B/62 ret8_cc} extent/sha256 live==PIN 复验零漂移＝字节模板骨架逐位两两全等 {55 8b ec b8 <I1>·e8 <rel32→ef00>·a1 <I2>}＝模板参数仅三元 {I1 互异 5 值 {0x348c/0x3a84/0xb7e0/0x10518/0x49428}·rel32 五站同靶 ef00·I2 五宿主同槽 0x15049700＝共享全局槽机读}＝+8 站 call ef00×5 live 复验＝尾清理形 {ret0x14/ret0x10/ret0xc/ret0xc/ret8} 互异机读＝宿主 0 ff15 IAT 站 18 枚（族内唯一）＋other E8 {8/4/4/6/6}＝同构证书机读闭合（业务语义 UNPROVEN 承）**。

- 主面②＝**ef00 系末端分派布局位精确＝出站 10 站 {fae0×2/fb25×2/effd×2/efec/ef79/ind[ebp+0x14]×2}＝双成功尾韵 {+0x66 ef79→+0x6b fb25→ret 0x14}＋{+0xd3 efec→+0xd8 fb25→ret 0x10}＝双 EH 态关闭标记 @+0x5f/+0xcc＝双守卫 @+0x79/+0xec＝双 effd 条件分派 @+0x87/+0xf6＝ORDER3/ORDER29 逐靶 join＝ef79 内点体 live==PIN {131B·head8 85c0750fff751856·恰至 ef00 体尾}＋ef8d∈ORDER29 @ef79+0x20（与 ef00+0x8d 同物理字节·双线性游标共读机读）＝末端分派定谳（语义 UNPROVEN 承）**。

- join＋验证＝live 复验零漂移＝ef00 252B/91 insns SEQ live==PIN＋R310/R311 BASE join＝probe_render_funcdom8_ev.py **80/80 SELF-CHECK ALL PASS**＝--write 双跑＋--check 复跑同哈希 sha256 1d59bb10…（摘要 render-funcdom8-ev.txt 1873B 纯 LF·探针 ebde9649… 32367B·PIN 全机械读数注入零手抄〔builder recon8.py→facts8.json→gen_probe8.py·join 常量自 R311/R310 探针 PIN ast 提取〕·生成期检查侧红两笔全检查侧修正零机器读数改动〔体头回扫误移 back 勘正＝PIN start 即体头·head8 字段约定对拍＝8 字节 16 hex〕）＝docs/EVIDENCE.md 触及加跑 evidence_index_format 隔离树实测 6 passed 0 failed〔双跑〕。

- 账目＝docs/evidence/e0291.md（取证注记一百一十八·BLOBFILE 自 HEAD blob（4f99a788c）纯 LF 尾追加·显式 --base·一百一十七节在基零触碰〔STORMTARG8 笔承原样〕）＋本台账 R314 节（同款·R297–R312 节在基零触碰）＋docs/tracks/tr-render.md（前沿 R314 置顶·动态锚第一条前沿行〔R314 STORMTARG8 行〕1:1 前插·行数 200→201·未触区逐行字节恒等断言内置）＋docs/EVIDENCE.md（E-0291 行增补列＝尾加段「；FUNCDOM8（R314）」＝格 125→140≤160·余量 20＝姊妹窗已迁 FUNCDOM2–5 段免再治理·恰一行差恰一格差断言）＋evidence/parsers/probe_render_funcdom8_ev.py＋evidence/summaries/render-funcdom8-ev.txt 两新件（PATH=blobfile 等号形）＋任务记录 .zcode/plans/render-funcdom8-ev-20261221.md（工作树形）＝crates 其余零触碰＝工作件留 .local/render-funcdom-ev-r299/ 不入仓。

- 沿留移交（R315 起·按需域窗）＝①同构族 I1 常量语义＝域窗/他机承＝②共享槽 0x15049700 静态值＋写方普查＝域窗另刀＝③同构族/尾韵业务语义域词＝域窗承＝④R314 沿留①②③④⑤承原样（STORMTARG8 已落库＝大件 4 件 own-body/中体 4 件 SEQ/newt9 54 靶宽谱甄别/ord＋IAT 槽域词）＝⑤R312 沿留①②③承原样（FUNCDOM7 GAP 带面）＝⑥R305/R304 及更早沿留承原样＝**R311 节沿留②「off 0x8 同构形族域词＋ef00 系末端分派域词」就此闭面（机读同构证书＋尾韵布局位精确定谳·落档不落码）**·本刀落库即收班不自任接续〔落库即补位制〕＝调度检索锚：本刀按提交哈希（本提交）或台账 R314 节「同构证书就此闭面」句核落库＝提交后收班。
## w44 第315轮（2026-12-21）：RENDER-STORMTARG9-EV 取证窗续棒（render 台账 R315·R313 节沿留移交①兑现＋余力②＝大件 4 件 own-body 逐句展开＋中体 4 件 SEQ 全录＝8 件 SEQ 全录 1736 条〔同谱 VTDOM8 面①②打包形〕·零桥 capstone＋Storm.dll PE 直读·零新 REA job·全量未跑〔多窗口令〕）

- 对账与取号＝续棒令受理＝开工 fetch HEAD==origin/main==4f99a788（本窗 R313 落库笔）＝班中基点前移零笔（提交时现读复核）＝**班中基点前移一笔 3aea969a（RENDER-FUNCDOM8-EV render 台账 R314＝注记一百一十八＝占号一百一十八＋占台账轮号 R314＝本窗让号改取 R315＋注记一百一十九〔㊱让号先例同谱〕）**＝render 台账末节现读 R314＝取 R315＝「## w44 第315轮」台账/tr-render 前沿行/证据档注记号头（一百一十九）/件名谱 stormtarg9/EVIDENCE token/git log 六处零占用现读核＝Game.dll sha256 e04d1716…0c3a＋Storm.dll sha256 f8f519cf…e63eb 动前实跑一致＝sentinel clean＝盘面他窗在途件（FUNCDOM8 在途件＝域词面零 own-body SEQ 零交集甄别）零触碰零卷入＝crates 零触碰。

- 查库先行＝8 针全库检索＝ee0c/eb20/11a20 零在档＝空洞成立＝08ed0/15f40/16030/1c790/25ef0 有 role 级承档（e0227 GMFA/e0043 MPQ 压缩表『未取证』槽/e0180/e0221 logger/e0033+e0006 名表/FUNCDOM8 在途件域词面零 SEQ）＝零 extent pin＝own-body SEQ 零在档＝空洞成立本刀展开。

- 主面①＋余力②＝8 件 SEQ 全录 1736 条逐句清单＝**大件 4 件**（08ed0 780B/203·eb20 662B/234·23ca0 707B/198·1c790 2511B/670＝1305 条）＋**中体 4 件**（11a20 457B/137·15f40 237B/63·16030 234B/62·25ef0 483B/169＝431 条）＝逐件 live==PIN 四字段全行恒等＝extent/census/calls/gates 谱＝R313 既钉零漂移承 8 件（live 复核）＝ord 承（1c790=#461/25ef0=#191 SFileSetFilePointer＝双表 join 既钉·live 复核）＝其余 6 靶零映射＝既档承档四笔 live 复核＝出站 call 表承（targ19 40＋targ6 8＋targ3 9＋six 17＋newt9 49 靶承）＝门站承＋克隆族恰 0＝域词 UNPROVEN 不猜。

- join＝live 复验零漂移＝R313 PIN ast 提取（BODIES/CEN/CALLS/MNEM/ORD_JOIN/DOC_JOIN/IAT）＋e0227/e0043/e0180/e0221/e0033/e0006 既档承＝验证＝probe_render_stormtarg9_ev.py **1898/1898 SELF-CHECK ALL PASS**＝--write 双跑＋无参复跑同哈希 sha256 2a7a40fd…（摘要 render-stormtarg9-ev.txt 11666B 纯 LF·探针 a5b81633… 182326B·PIN 全机械读数注入零手抄〔builder build_stormtarg9.py→facts19.json〕·生成期检查侧红六笔全检查侧/builder 侧修正零机器读数改动）＝docs/EVIDENCE.md 触及加跑 evidence_index_format 隔离树实测 6 passed 0 failed。

- 账目＝docs/evidence/e0291.md（取证注记一百一十九·BLOBFILE 自 HEAD blob（3aea969a）纯 LF 尾追加·显式 --base·一百一十八节在基零触碰〔FUNCDOM8 笔承原样〕）＋本台账 R315 节（同款·R297–R314 节在基零触碰）＋docs/tracks/tr-render.md（前沿 R315 置顶·动态锚第一条前沿行〔R314 FUNCDOM8 行〕1:1 前插·行数 199→200·未触区逐行字节恒等断言内置）＋docs/EVIDENCE.md（E-0291 行增补列＝尾加段「；STORMTARG9（R315）」＝格 140→157≤160〔脚本实测回填·承 FUNCDOM8 笔尾加后格态〕·段全≤50·混合行尾档行级字节替换·该行 CRLF 终止保留·CR 总数守恒·恰一行差恰一格差断言）＋evidence/parsers/probe_render_stormtarg9_ev.py＋evidence/summaries/render-stormtarg9-ev.txt 两新件（PATH=blobfile 等号形）＋任务记录 .zcode/plans/render-stormtarg9-ev-20261221.md（工作树形）＝crates 其余零触碰＝工作件留 .local/stormtarg9-ev-r314/ 不入仓。

- 沿留移交（R316 起·按需域窗）＝①newt9 49 靶宽谱甄别归容＝域窗＝②8 件域词（1c790 #461 文件 API 核/08ed0 GMFA 栈回溯回调/25ef0 #191 SFileSetFilePointer 名体）＝域词窗/按需＝③b8b0 #581 外部入口通道承原样＝他机＝④R313③＋R311②③＋R310③＋R308③＋R307③＋R305②③＋R304③④⑤⑥承原样＝**R313 节沿留移交①「大件 4 件 own-body 逐句」＋沿留②「中体 4 件 SEQ 全录」就此闭面（SEQ 全录 1736 条·落档不落码）**·本刀落库即收班不自任接续〔落库即补位制〕＝调度检索锚：本刀按提交哈希（本提交）或台账 R315 节「8 件 SEQ 全录就此闭面」句核落库＝提交后收班。
## w44 第316轮（2026-12-21）：RENDER-STORMTARG10-EV 取证窗续棒（render 台账 R316·R315 节沿留移交①兑现＝newt9 48 靶宽谱甄别归容铺面＋79 站归容全解零新宿主定谳·零桥 capstone＋Storm.dll PE 直读·零新 REA job·全量未跑〔多窗口令〕）

- 对账与取号＝续棒令受理＝开工 fetch HEAD==origin/main==022051060（本窗 R315 落库笔）＝班中基点前移零笔（提交时现读复核）＝render 台账末节现读 R315＝取 R316＝「## w44 第316轮」台账/tr-render 前沿行/证据档注记号头（一百二十）/件名谱 stormtarg10/EVIDENCE token/git log 六处零占用现读核＝Game.dll sha256 e04d1716…0c3a＋Storm.dll sha256 f8f519cf…e63eb 动前实跑一致＝sentinel clean＝盘面他窗在途件零触碰零卷入＝crates 零触碰。

- 查库先行＝代表针抽查＝高频 6 靶零在档＝空洞成立＝0x1503a610＝e0033/e0037 ord 既档·0x1501bd40＝e0227 GMFA 系承档＝role 级承零 extent pin＝甄别归容谱零在档＝空洞成立本刀展开。

- 主面①＝**48 靶〔沿留写「49 靶」＝R315 PIN 实测 48＝数字勘正候选如实登记〕extent/census/calls/gates/ord 首钉登记面**（甄别归容优先于逐句·SEQ＝域窗沿留·分批 25 小体/17 中体/6 大体＝**1 靶 form=too_long walk-cap 伪界候选如实登记**〔12000 cap 数据驱动跳转域＝域窗沿留〕）＝census 三通道逐件 live==PIN＝出站 call 表归属谱逐层承（t10t 10＝靶内聚互调＋t9t 1＋t8t 3＋t3t 6＋targ19 26＋host 1＋six 12＋newt 44 靶）＝**甄别归容＝79 站 caller 三通道逐站机读＝79/79 全解零 unresolved＝membership/stream/edge 全 True＝归容零新宿主定谳**（79 站宿主全落已钉体＝R315 8 件宿主/48 靶自身互调/R313 既钉体＝甄别闭合跨域外溢零）＝ord 谱 10/48（#462/#271/#546/#518/#570/#508/#509/#507 无名＋#161/?Enter@SCritSect@@QAEXXZ＋#169/?Leave@SCritSect@@QAEXXZ＝SCritSect 名 join 新增＝e0033 双档逐位合）＝其余 38 靶零映射＝门站零命中＋克隆族恰 0＝域词 UNPROVEN 不猜。

- join＝live 复验零漂移＝R315 PIN ast 提取（CALLSTAT.newt9/ORDER9/ORDER8…ORDER19/HOSTS19/SIXSPAN）＋e0033 既档承＝验证＝probe_render_stormtarg10_ev.py **1751/1751 SELF-CHECK ALL PASS**＝--write 双跑＋无参复跑同哈希 sha256 cd7c312c…（摘要 render-stormtarg10-ev.txt 2723B 纯 LF·探针 5dec12f0… 182563B·PIN 全机械读数注入零手抄〔builder build_stormtarg10.py→facts20.json〕·生成期检查侧红五笔全检查侧/builder 侧修正零机器读数改动）＝docs/EVIDENCE.md 触及加跑 evidence_index_format 隔离树实测 6 passed 0 failed。

- 账目＝docs/evidence/e0291.md（取证注记一百二十·BLOBFILE 自 HEAD blob（022051060）纯 LF 尾追加·显式 --base·一百一十九节在基零触碰〔本窗 R315 笔承原样〕）＋本台账 R316 节（同款·R297–R315 节在基零触碰）＋docs/tracks/tr-render.md（前沿 R316 置顶·动态锚第一条前沿行〔R315 STORMTARG9 行〕1:1 前插·行数 200→201·未触区逐行字节恒等断言内置）＋docs/EVIDENCE.md（E-0291 行增补列＝**迁档瘦身一笔「STORMTARG2＋STORMTARG3＋STORMTARG4（R304–307）；」整段迁详情档**（承载＝注记一百零八/一百零九/一百一十一节头＋台账第304/305/307 轮节头在档机械核·迁档先例同谱）＋尾加段「；STORMTARG10（R316）」＝格 157→132≤160〔脚本实测回填〕·段全≤50·混合行尾档行级字节替换·该行 CRLF 终止保留·CR 总数守恒·恰一行差恰一格差断言）＋evidence/parsers/probe_render_stormtarg10_ev.py＋evidence/summaries/render-stormtarg10-ev.txt 两新件（PATH=blobfile 等号形）＋任务记录 .zcode/plans/render-stormtarg10-ev-20261221.md（工作树形）＝crates 其余零触碰＝工作件留 .local/stormtarg10-ev-r316/ 不入仓。

- 沿留移交（R317 起·按需域窗）＝①48 靶 own-body 逐句＝域窗另刀（登记面承·量大分批如实）＝②too_long 1 靶 walk-cap 伪界真界＝域窗＝③ord 10 靶名体域词（SCritSect Enter/Leave 系）＝域词窗＝④newt 44 靶下一层宽谱＝域窗＝⑤R315②③＋R313③＋R311②③＋R310③＋R308③＋R307③＋R305②③＋R304③④⑤⑥承原样＝**R315 节沿留移交①「newt9 宽谱甄别归容」就此闭面（48 靶登记面＋79 站归容全解零新宿主定谳·落档不落码）**·本刀落库即收班不自任接续〔落库即补位制〕＝调度检索锚：本刀按提交哈希（本提交）或台账 R316 节「newt9 宽谱甄别归容就此闭面」句核落库＝提交后收班。
## w44 第317轮（2026-12-21）：RENDER-FUNCDOM9-EV 取证窗续棒（render 台账 R317·R314 节沿留②兑现＝共享槽 0x15049700 静态值＋写方普查（机读）＋余力＝R315② 3 件名体解名·零桥 capstone＋Storm.dll PE 直读·零新 REA job·全量未跑〔多窗口令〕）

- 对账与取号＝续棒令受理（本窗 R314 落库 3aea969ab45d 后同窗续棒）＝开工 fetch HEAD==origin/main==022051060（STORMTARG9 R315 笔·已推远）＝**班中基点前移一笔 dc66074c4（RENDER-STORMTARG10-EV render 台账 R316＝注记一百二十＝占号一百二十＋占台账轮号 R316＝姊妹窗号位先落＝本窗让号改取 R317＋注记一百二十一〔㊱连环让号先例同谱·四度撞号链 R310→R311→R313→R316 全让〕）**＝render 台账末节现读 R316＝取 R317＝「## w44 第317轮」台账/tr-render 前沿行/证据档注记号头（一百二十一）/件名谱 funcdom9/EVIDENCE token/git log 六处零占用现读核＝Storm.dll sha256 f8f519cf…e63eb＋Game.dll sha256 e04d1716…0c3a 动前实跑一致＝盘面他窗在途件零触碰零卷入＝crates 零触碰。

- 查库先行＝槽静态/写方面零在档（R314 只登记「共享全局槽」一行）＝普查面空洞成立＝3 件名体面＝e0033/e0227 role 承档既档＝本刀 live 逐位合兑现。

- 主面①＝**槽静态定谳＝.data 0x15049700 值 0xBB40E64E＋对偶槽 0x15049704＝0x44BF19B1＝逐位取反关系机读＝MSVC /GS __security_cookie 对偶槽（工具链惯例级域词·语义承域窗）**＋.rdata 指针槽 1 处 0x15045614。

- 主面②＝**.text 全谱 155 站＝{151 a1 mov eax,[0x15049700]＝MEM_LOAD＋4 IMM32_USE}＝零 MEM_STORE＝.text 零直写站定谳（运行期间接写域 UNPROVEN 承）**＝站宿主归容 150 件（unresolved 0）＝**138 件 extent/sha256 登记级首钉＋既钉 13 钉对拍 {12 钉全合（含 R308 0x15035480）＋0x1502a130 零 cookie 站＝机器负事实}**＝家族五站 join all-present＝生成期检查侧红四笔全检查侧修正零机器读数改动（CC 墙落点前跳过墙/txoff-txva 索引/导出 Base@eo+0x10/heredoc 反斜杠吞字节级修）。

- 余力＝**3 件名体＝ord191 ?SetFilePointer@SFile@@SGKPAV1@JPAJK@Z→0x15025ef0（名体双 join 闭合）＝ord461→0x1501c790（无名序号·e0033 既档承双逐位合）＝08ed0＝e0227 GMFA role 承档＋R314 同构族宿主 0＋cookie a1 站＝同体三档面互证**＝导出目录机读 {Base=101·814 函数·54 具名·SFile 族 18 枚}。

- join＋验证＝live 复验零漂移＝probe_render_funcdom9_ev.py **187/187 SELF-CHECK ALL PASS**＝--write 双跑＋--check 复跑同哈希 sha256 f3266e29…（摘要 render-funcdom9-ev.txt 1842B 纯 LF·探针 2e84f289… 89783B·PIN 全机械读数注入零手抄〔builder recon9.py→facts9.json→gen_probe9.py·join 常量自 R313/R314 探针 PIN ast 提取〕）＝docs/EVIDENCE.md 触及加跑 evidence_index_format 隔离树实测 6 passed 0 failed〔双跑〕。

- 账目＝docs/evidence/e0291.md（取证注记一百二十一一·BLOBFILE 自 HEAD blob（dc66074c4）纯 LF 尾追加·显式 --base·一百二十节在基零触碰〔STORMTARG10 笔承原样〕）＋本台账 R317 节（同款·R297–R316 节在基零触碰〔含 STORMTARG10 节承原样〕）＋docs/tracks/tr-render.md（前沿 R317 置顶·动态锚第一条前沿行〔R316 STORMTARG10 行〕1:1 前插·行数 203→204·未触区逐行字节恒等断言内置）＋docs/EVIDENCE.md（E-0291 行增补列＝尾加段「；FUNCDOM9（R317）」＝格 132→147≤160·余量 13＝STORMTARG10 姊妹窗已迁两段免再治理·恰一行差恰一格差断言）＋evidence/parsers/probe_render_funcdom9_ev.py＋evidence/summaries/render-funcdom9-ev.txt 两新件（PATH=blobfile 等号形）＋任务记录 .zcode/plans/render-funcdom9-ev-20261221.md（工作树形）＝crates 其余零触碰＝工作件留 .local/render-funcdom-ev-r299/ 不入仓。

- 沿留移交（R318 起·按需域窗）＝①cookie 语义域词＝域窗承＝②家族宿主 own-body 逐句＝域窗另刀＝③运行期间接写域＝域窗/他机承＝④R316 沿留①②③④⑤承原样（STORMTARG10 已落库＝48 靶 own-body/too_long 伪界/ord 10 靶名体/newt 44 靶宽谱）＝⑤R315②其余 5 件域词＋R315①③④承原样＝⑥R314①③＋R313③④＋R312①②③及更早承原样＝**R314 节沿留②「共享槽 0x15049700 静态值＋写方普查」就此闭面（静态值＋补码对偶＋155 站全谱＋零直写定谳＋150 宿主归容·落档不落码）**·本刀落库即收班不自任接续〔落库即补位制〕＝调度检索锚：本刀按提交哈希（本提交）或台账 R317 节「零直写站定谳就此闭面」句核落库＝提交后收班。
