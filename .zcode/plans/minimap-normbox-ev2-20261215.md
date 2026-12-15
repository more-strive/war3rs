# MINIMAP-NORMBOX-EV2 小地图 NormBox 屏上值域取证接替窗任务记录（2026-12-15；LF）

## 窗口性质与号位

- 性质：TR-BATTLE 纯取证接替窗（纯文档对账＋查库消费零码；零 REA job＝查库先行全命中；零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台；零 crates＝cargo 门不适用）。
- 号位：任务书预取 R364 被班中无限开发循环第九轮先落库占用（battle 台账 HEAD 真尾 R364）＝按「先落库保号、后到让号」顺延实取 **R365**；落库前重读 HEAD 台账 blob 真尾零撞号。
- 开工对账：fetch 后 HEAD e8dcc053（菜单线 R373）；前身窗 sess_080dd307-fd37-43c5-84ed-179769fc1bf5（MINIMAP-NORMBOX-EV）ReadSession 核实＝idle 死窗（末更 2026-12-14T15:26Z，转录止于查库中段空消息，无任务记录无落库无盘面件）＝零撞车，本窗接替。前身查库线索四条逐条复核：①「产品 NormBox＝CFrame [+0x12c..+0x138] 归一化站除数域」→**改判**（见勘正候选②）；②「R337 未决⑦ evt+0x24/28 填写站」→在库已闭（E-0313 L1043＋E-0244 raw job b）；③「HUD-EV6 u,v 归一化站归属疑误挂」→坐实误挂（勘正候选①）；④「轴归属张力 e0313 vs 产品」→消解（帧序 [y0,x0,y1,x1] 双证）。

## 目标（R351 沿留＝NormBox 屏上值域窄取证）

①NormBox 结构与写站（谁写/何时写/屏幕像素→归一化换算式）②ctor/布局写站窄面③与 minimap_pan_target（R351 click_route.rs）对接契约。

## 证据 ID 与查库命中（零重证全清单）

- **E-0193 raw `out-20261113162841-e0193a-cgameui-frames-oc3e.json`**（本窗主消费）＝CGameUI ctor `FUN_6f349fa0` 全体汇编（0x6f349fa0..0x6f34b787）：CMinimap 创建站窗 0x6f34a9ea..0x6f34aaa0 全录（分配 0x818B 名@0x6f98c4f8→ctor `FUN_6f382140`(EDI)→`[EDI+0x3c0]`=实例→**两锚 `FUN_6f0bd8a0` 声明**）＋wf 锚窗 0x6f34a737..0x6f34a762＋容器 [EDI+0x41c] 创建 0x6f34a941..0x6f34a968（FRAME[1] 工厂 `FUN_6f0a1760`＋`FUN_6f0bd750` 默认锚 rel=CGameUI 布局）。e0193 L50 既有登记（+0xf0 CMinimap 0x818B／+0x107 容器）对合。
- **E-0140/E-0143**＝布局求值族全链（CFramePointRelative 九宫原语 vtable 0x6f95d470／CLayoutFrame 九槽 0x6f95cb54 矩形 +0x44..+0x50 帧序 [y0,x0,y1,x1]／求解瀑布 `FUN_6f0bc910`／装配体 `FUN_6f0bd750`）＝已落码 `fdf::layout`；**分轴定标 scale_x=W/0.8、scale_y=H/0.6**（产品转录 L730 对 E-0297/E-0313）。
- **E-0222③**＝`FUN_6f0bd8a0(this,slot,relative,id,offsetX,offsetY,invalidate)` 六参序定谳（RET 0x18；`layout+8+slot×4`=新锚；y 零变换；invalidate→`FUN_6f0bd630(0)` 失效环）＋E-0331 三支复核。
- **E-0313**＝光标/UI 常数/走查域：`FUN_6f78a2d0` 全体 49B＋14 callers 枚举（L1043；ctor 族站 0x6f0585f6/0x6f0587f1 源=[os_pkt+0x14]/[+0x18]）＋0.8/0.6＝.rdata 互逆常数定谳（L1046）＋「UI 事件坐标与布局矩形同域比较」（L1044）＋hit-test 走查 `FUN_6f0996e0` 410B 站级（§D：翻转位=1 自测块 slot48→slot10①→slot46→平移钳 0 公式；子链 cmove 选原事件/变换事件）＋slot46 `FUN_6f0a20f0` 374B 三支语义（L1051）＋CMouseEvent 52B 13 字段全表（+0x14/18=os_pkt、+0x24/28=ui_x/ui_y init 0.5f）。
- **E-0244**＝`FUN_6f0a19d0` 归一化站公式钉（u=(x−[+0x130])/([+0x138]−[+0x130])、v=(y−[+0x12c])/([+0x134]−[+0x12c])）＋callers 恰 2（`FUN_6f0a35b0` Button 槽10 基座／`FUN_6f366950`）＋FUN_6f0bd460 矩形谓词（布局对象 [+0x44..+0x50]）；raw job k＝`FUN_6f0a22b0`（CFrame 槽10 自测壳）伪码全文。
- **E-0244 raw job b**＝`FUN_6f09bc10`（ca 臂）体级＝纯镜像拷贝 +0x04..+0x30＋目标虚分派（事件上游已带 +0x24/28 坐实）。
- **E-0174 raw**＝消息泵 `FUN_6f153710`（WM_MOUSEMOVE GetCursorPos→ScreenToClient→`FUN_6f153650`）＋`FUN_6f153650` 体＝16 槽环队 0x6fbdaa38 步 0x14 原样压栈（客户端像素无换算）＋弹出侧 0x6f1535c0（e0117-event-tail 摘要 L479-490）。
- **e0333 在库**＝§7 (u,v)→世界式（u=[evt+0x24] 直入 M(+0x72c)）＋L659 归一化站节＋L961 事件 u/v 槽按臂回填＋L656/L722 按下体决策链＋A3 体级重建链＋A4 视口指示体（指示绘制面非点击箱）＋R353 增补（点击体＝AllyPing 命令支；相机跳转＝拖拽体域）。
- **e0340 增补二十九**＝`FUN_6f366950` 屏界三态分类器（沿留⑧算术逐句维持）；**产品 spool raw `out-20261208015015-decomp-p3t0.json`**（e0333 认领 L766 在库引用）＝`FUN_6f366950` 伪码全文（门链 wf+0x108/矩形两轴非退化/param_2<0.577→FUN_6f0a19d0→FUN_6f3655d0）＝本窗抽取消费。
- 产品对合＝`game_hud/minimap/click_route.rs`＋`dispatch.rs` NormBox{ x0,x1,y0,y1 }／norm_u/norm_v（0x6f0a1a0e..0x6f0a1a4c 转录钉）。

## 定谳面（登记入 e0333 增补〔MINIMAP-NORMBOX-EV2〕）

1. **NormBox 结构**＝CFrame 内嵌布局锚点系（非 [+0x12c] 矩形缓存）：布局对象 CLayoutFrame（CFrame+0xb4）锚槽 layout+8+slot×4＋矩形 +0x44..+0x50 帧序 [y0,x0,y1,x1]；解算惰性（+0x54 有效门→slot46 `FUN_6f0a20f0`→求解瀑布 `FUN_6f0bc910` 分轴定标）。
2. **CMinimap 锚点声明（ctor 期一次性写站，E-0193 raw 抽取）**＝own6 BOTTOMLEFT←容器[+0x41c] to6 偏移 (+0.009375f `0x3c19999a`, +0.006875f `0x3be147ae`) inv=1；own2 TOPRIGHT←同容器 to6 偏移 (+0.14875f `0x3e1851ec`, +0.145f `0x3e147ae1`) inv=1；容器=FRAME[1] 工厂 0x168B fill CGameUI；wf own6←CGameUI6+(0.0,+0.13f `0x3e051eb8`)＝底部 13% 控制台带。
3. **换算式链闭**＝客户端像素（pump）→环队原样→[消费站沿留]→os_pkt(+0x14/18)→×(0.8f,0.6f)（`FUN_6f058560` ctor 族站）→UI 事件坐标 [evt+0x24/28]→走查（翻转位条件平移钳 0）→按下体直入 M(+0x72c)。
4. **勘正候选（不翻原文）**：①R164「u,v 归一化站＝小地图 u,v 产生方」呈现误挂（该站除数域=slot11 渲染走查矩形缓存 +0x12c..+0x138＝CFrame 基字段，在库唯二 caller＝wf 世界拾取臂＋Button 槽10 基座；小地图点击路径无 [0,1] 归一化站）；②前身窗「产品 NormBox=CFrame [+0x12c..+0x138]」同源改判（产品 NormBox 语义=小地图框矩形＝布局锚点系解＝显式输入层等价重构）。
5. **对接契约**＝norm_box 与 (x_px,y_px) 同域（引擎同域=UI 事件坐标域）；M(+0x72c) 定义域=小地图局部 UI 域（走查平移后域，翻转位链未逐=沿留窄边：祖先无 bit3 翻译时=屏幕 UI 域）；产品 [0,1] 归一化预乘 ⇒ 供给方 m72c 须与 norm_box 域自洽（单位域矩阵=局部域矩阵×diag(rect_w,rect_h) 组合）；静态参考值（容器 fill CGameUI＋分轴定标前提）＝x0=0.009375·W/0.8、x1=0.14875·W/0.8、y0=0.006875·H/0.6、y1=0.145·H/0.6（4:3 800×600 基准≈9.375/148.75/6.875/145.0 px，箱 139.375×138.125 近方）＝推演值标注，运行期真值待宿主矩形供给（R351 显式输入设计沿守）。

## 未决项（沿留移交 R366 起）

①环队消费站（0x6fbdaa38 族弹出→事件构建间 ÷W/÷H 归一化域＝E-0313 L1046 在册沿留 INPUT-FHDRV-EV2 §H.3 维持，os_pkt 上游定义未逐）；②CMinimap 祖先链翻转位（[+0xc] bit3）状态与走查翻译域定谳；③CGameUI 自身矩形写站（全屏基准）；④`FUN_6f0bd750` 双锚点默认语义逐句（e0140 摘要级）；⑤0.577 门（≈tan30°）语义归世界拾取域窗（e0340 沿留⑧）；⑥容器 [EDI+0x41c] 业务名（FRAME[1] 泛容器）与 R353 沿留照录。

## 实现范围

零 crates/。账目＝e0333.md 增补〔MINIMAP-NORMBOX-EV2〕（BLOBFILE 自 HEAD blob 纯 LF）＋battle 台账 R365 节（BLOBFILE 自 HEAD blob）＋tr-battle.md 前沿行 R365 整行替换（BLOBFILE 自 HEAD blob）＋本任务记录（LF）；构造脚本留 .local/minimap-normbox-ev2/ 不入仓；EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰；盘面 M 七件＋logo.png 他窗在途零触碰零卷入。

## 验证结果

- 纯取证零 crates＝cargo 门不适用；零 REA job（查库先行全命中）；零新探针（纯在库消费对账窗＝R364/R369 先例形；新浮点读数 0.009375/0.006875/0.14875/0.145/0.13 系在库 hex `0x3c19999a` 等的 python struct 机械换算，hex 为证据本体）。
- **全量未跑（多窗口令 2026-12-05）**。
