# HUD-MINIMAP-CLICK-EV 点击体窄取证窗任务记录（2026-12-14，battle 台账 R352 预取；LF）

## 窗口性质与号位

- 性质：TR-BATTLE 纯取证窗（窄面单点；零 crates/、零 War3.exe 启动/attach、零运行期探针、零视觉判读）。
- 号位：预取 R352＝**号位让号改取 R353**（R352 被班中并行窗 HUD-TIP-W 6086b4a2 先落）。开工依据＝fetch 后 HEAD（落位前重读）；ev66- 前缀空闲（ev60/62/63/64/65 已占，ev65 系 objdata 域窗在途）。
- 承接：R351 沿留「点击体 (u,v)→世界→PanCameraTo 内部面」＝小地图点击真正生效的最后一段证据。

## 目标（单点窄面）

**点击体 `FUN_6f3a4aa0` 体级**（消费 ClickEvent u/v→世界→PanCameraTo 链）：
- 体级逐站（info/assembly/pseudo_code）＋callers/callees——确认 PanCameraTo（FUN_6f344420 族）消费站与 (u,v)→世界换算式（与 §Q2② M(+0x72c) 填写站的关系：一跳还是两跳）。
- 查库复用：ev60-a raw 已含按下臂 FUN_6f3a2e10/释放/拖拽三臂伪码（R343 落库）零重取；`camera.pan_to` 产品面在档（CAM-PANO）。
- 下游沿留登记（不扩面）：世界坐标→边界钳制域等。

## 产物

- REA job：`evidence/jobs/ev66-a-minimap-clickbody.json`；raw 同名。
- 零桥探针（如体级含可钉公式）→摘要；或纯 REA 登记形态（按体内容定）。
- 详情档：`e0333.md` 增补（窗名形避号）＋台账 R352 节＋tr-battle 前沿行。

## 验证口径

纯取证窗：零 crates＝cargo 门不适用；探针双跑同哈希（若落探针）；全量未跑。

## 验证结果（收刀回填）

- REA ev66-a/b/c 三 job 17 调用全正结论零 isError（ev66-b open_binary 一处路径转义 target_unavailable＝桥已开档状态五调用不受影响，如实登记）；纯 REA 登记形态零探针（体级伪码即证据面）；纯取证零 crates＝cargo 门不适用；全量未跑（多窗口令）。
- 提交（本节＋e0333 增补/台账 R352 节/前沿行三 BLOBFILE 自 HEAD blob 基）。
- 号位：R352 顺延实取（落位前重读零撞号）。

## 未决项（收刀回填）

- 点击体 [evt+0x10] 域语义三候选（button/修饰位/点击类型——按下臂回填面 A6 未写该槽＝上游构造域沿留）；
- 拖拽消费体 FUN_6f3a0250 体级（相机跳转支定谳＝CAM-EDGE 域窗）；
- FUN_6f24d990 命令构造体逐参（NET 域窗）；
- R351 沿留 NormBox 屏上值域/m72c 重建链/windowed 管线（供给收口后归接线窗）照录。
