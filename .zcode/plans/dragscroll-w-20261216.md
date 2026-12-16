# DRAGSCROLL-W 任务记录（对局台账顺延取号 R410，2026-12-16）

## 目标

消费 E-0340 增补二十六（C①–C⑩）／二十七（C⑪–C⑮）／二十八（C⑯–C⑱）：中键拖拽滚屏管理器
CDragScrollManager（[CGameUI+0x250]，ctor FUN_6f371660，0x8c 字节）全生命周期落码
`crates/war3/src/camstate/drag_scroll.rs`（camstate.rs 只加一行 mod）＋新套件
`tests/cam_drag_scroll_e0340.rs`。产品接线为选做（判定见「接线判定」节）。

## 开工对账

- fetch 后 HEAD=origin/main=7d05a9bb（调度基点同点）；盘面 clean。
- 对局台账末节现读 R409（ORDERERR-W）＝任务书预取 R409 已被占＝按「先落库保号、后到让号」顺延取 **R410**（落位前再重 fetch 复核）。
- git log --since=36.hours 共 186 笔，零触 `crates/war3/src/camstate/**`、`docs/evidence/e0340.md`、`tests/cam_drag_scroll_e0340.rs`；git grep 3739e0/37c520/37a1d0/374ae0 在 crates/ 仅命中既有注记域（game_input/handler_stack.rs、hudframes/cgameui.rs 名字条等），任务面零被消费。
- 基准哈希：War3.exe / Game.dll 开工核符（见「验证结果」）。

## 证据 ID 与资源依赖（查库先行，零新取证零 REA job）

- `docs/evidence/e0340.md` 增补二十六 C①–C⑩（R335）、二十七 C⑪–C⑮（R336）、二十八 C⑯–C⑱（R339）、二十九 C⑲–C㉓（R346）、三十（R354 对账参考）。
- 在库 raw：`evidence/raw/out-20261214085410-ev58-b-edge-bodies-v8ap.json`（FUN_6f37a1d0/6f373650/6f39fcd0/6f3a4fa0/6f3a5da0 体级＋FUN_6f3747f0 伪码 [40]）、`out-20261214085825-ev58-c-edge-c-face-hosts-ty1l.json`（FUN_6f3739e0 体级 [07][08]＋FUN_6f0b74c0 [25]＋vt 0x6f98bee0 64B read_bytes [36]）、`out-20261214090204-ev58-d-edge-tail-h2a3.json`（slot7/9/10 体 [05][06][07]＋FUN_6f36c900 [11]＋FUN_6f0b73b0 [12]）、`out-20261212101949-cam-ev3-b1-umh3.json`（FUN_6f37c520 体级＋callers [01][03][05]）、`out-20261113172227-e0193d-ctor-members-10kh.json`（ctor 引用面）。
- 摘要：`evidence/summaries/cam-edge-ev-20261214.txt`（31/31）、`cam-edge-ev2b-20261214.txt`（50/50）、`cam-edge-ev2-20261214.txt`（135/135）、`cam-ev3-static.txt`。
- join：`game_input/modes.rs::DRAG_SCROLL_ARMS`（INPUT-W3 R146 落，slot3 四臂表单源）；`game_input/handler_stack.rs`（DRAGSCROLL_MGR_FIELD=0x250、注入臂注记）；`camstate.rs::cam_mgr::FN_POSITION`=FUN_6f346440 同址；`game_hud/frame_slot14/layer.rs::GLOBAL_TOP_SLOT_VA`=0x6fbb_a0d0 同址；`edge_pan_drive.rs::gameui/wf` 域锚。

## 证据契约（每条标证据节与站址；写码前钉死）

- **C1 管理器域**：[CGameUI+0x250]=CDragScrollManager 0x8cB（增补二十八 C⑱：Ordinal_401(0x8c,"CGameUI.cpp",0x1db)→FUN_6f371660；ctor E8 唯一 caller 0x6f34af1b＝cam-edge-ev2 摘要 S12）。字段（增补二十六 C②）：+0xc 捕获视基块（FUN_6f0d2370 目标）、+0x6c..+0x74 捕获旋转向量（FUN_6f3431c0）、+0x78 捕获块基（FUN_6f3747f0 出参）、+0x84 拖拽进行旗、+0x88 推进标记。+0x3c..+0x6b 远块=FUN_6f3747f0 双线性第二块（增补二十六 C④ 站序）。
- **C2 启动体 FUN_6f3739e0**（217B，体界 [0x6f3739e0,0x6f373ab8)，ev58-c [07][08]）：[+0x84]!=0→FUN_6f373650 先停→DAT_6fbba0d0!=0→FUN_6f0b73b0(4)→FUN_6f34f3a0→FUN_6f0a2780→FUN_6f0d0af0→FUN_6f0e3a00→FUN_6f0e3910→FUN_6f0d2370(mgr+0xc)→FUN_6f34da20→FUN_6f3431c0→[+0x6c..+0x74]=旋转→**FUN_6f3747f0(mgr+0x78,[param+8])**→**[+0x84]=1**（写站 0x6f373aa2）→返 1。caller E8 恰 4={0x6f376d56,0x6f3a68c6,0x6f3a6a30,0x6f3a7078}（S8）。
- **C3 推进置标 FUN_6f37a1d0**（28B，ev58-b [03][04][05]）：[+0x84]==0→0；[+0x88]=1→返 1。唯一 caller 0x6f3681a1∈FUN_6f368160 slot16（S8）。
- **C4 进行旗谓词 FUN_6f374ae0**（7B=`8b 81 84 00 00 00 c3`，cam-edge-ev2 摘要 S5）：E8=[mgr+0x84]；callers 恰 5（S5/S9）。
- **C5 停用体 FUN_6f373650**（50B，ev58-b [06][07]）：[+0x84]==0→0；DAT!=0→FUN_6f0b74c0(4)；[+0x84]=0→返 1。caller E8 恰 6={0x6f3739f3,0x6f3908df,0x6f3a0f77,0x6f3a4fb6,0x6f3a5dc7,0x6f3a6a40}（S8）。
- **C6 每帧提交 FUN_6f37c520**（310B，体界 [0x6f37c520,0x6f37c655)，cam-ev3-b1 [01][05]）：[+0x84]==0→**返 0**；[+0x88]!=0→FUN_6f3747f0(&new,[+0x80])→FUN_6f341a70→FUN_6f346440→[+0x78..+0x80]=new（新世界点）→[+0x6c..+0x74]=投影后目标→**0x6f37c641 [ +0x88]=0**→返 1；**[+0x88]==0→返 1（零写入）**。唯一 caller 0x6f368597∈FUN_6f368480 slot11（cam-ev3-b1 [03]）。〔**任务书 ①e「标记为 0→0」与 raw 伪码不符——以 raw 为准，返 1；出入随消费注记登记。**〕
- **C7 反投影核 FUN_6f3747f0**（549B，ev58-b [40] 伪码）：读 DAT_6fbb9e04 鼠标 xy→FUN_6f34f3a0→FUN_6f36c900(mx,my,&u,&v)→近块角 {+0xc,+0x18,+0x24,+0x30}／远块角 {+0x3c,+0x48,+0x54,+0x60}（各 4×vec3；通道先 v 后 u 两段双线性；角序 (u,v)：c0=(0,0) c1=(0,1) c2=(1,1) c3=(1,0)，即 lerp(lerp(c0,c1,v), lerp(c3,c2,v), u)）→t=(z−Nz)/(Fz−Nz)→out=N+t·(F−N)，out.z=z。lerp 形=a+(b−a)·t（Ghidra 两文字序同型）。
- **C8 NDC 归一 FUN_6f36c900**（ev58-d [11]）：u=(mx−[h+0x130])/([h+0x138]−[h+0x130])；v=(my−[h+0x12c])/([h+0x134]−[h+0x12c])（300=0x12c）。〔**增补二十六 C④ 文面「(my−[wf+0x134])/…」分子与 raw 伪码不符＝勘误候选登记不回改（原文 v 分子应为 [wf+0x12c]）。**〕
- **C9 slot3 分派 FUN_6f39fcd0**（77B，ev58-b [08][09]）：[e+8]∈{0x1a0068→0x6f3a6a00, 0x1a0064→0x6f3a5da0, 0x1a0065→0x6f3a0f50, 0x400500c9→0x6f3a4fa0}，他码返 0。臂表单源 join=`game_input::modes::DRAG_SCROLL_ARMS`（INPUT-W3 落），本模块零复制。
- **C10 中键停用臂 FUN_6f3a4fa0**（62B，ev58-b [10][11]）：[e+0x14]==2→FUN_6f391fa0→FUN_6f373650→非零→FUN_6f398520→FUN_6f356e50→返 1；他键返 0。
- **C11 释放臂 FUN_6f3a5da0**（78B，ev58-b [12][13]）：FUN_6f34f3a0→[e+0x28]∈{1,4}→FUN_6f373650→FUN_6f34f760 peek→`[[cam]+0xc](e)` 转发→FUN_6f356e50→返 0。0x1a0068 臂 ==2 支→FUN_6f3739e0(&[e+0x1c])＝增补二十九 C⑲；0x1a0065 臂同形核＝增补十五①＋handler_stack.rs 注记。
- **C12 vt 0x6f98bee0 64B 字节档**（ev58-c [36] read_bytes）：11 槽全表 {0=6f031fb0,1=6f34cb60,2=6f056af0,3=6f39fcd0,4=6f0562e0,5=6f056300,6=6f350ba0,7=6f39c9e0,8=6f350100,9=6f38bb80,10=6f390890}＋slot12=0x6fa868ec（CSignalMode vt 基邻）＝增补二十六 C⑧。
- **C13 vt 槽体**：slot7 FUN_6f39c9e0 返 0 空桩；slot9 FUN_6f38bb80（[wf+0x1c0]=0→FUN_6f369810(1,0,0)→FUN_6f36d230(0,0,0)→[wf+0x1c0]=1→返 1）；slot10 FUN_6f390890（[wf+0x1c0]=0→FUN_6f3697c0→FUN_6f36c240→[wf+0x1c4]=1→FUN_6f391fa0→FUN_6f373650→FUN_6f27cb00）（ev58-d [05][06][07]）。
- **C14 UI 层对**：FUN_6f0b73b0/FUN_6f0b74c0（ev58-d [12]／ev58-c [25]）：param==4→[+0x870] 门→+0x884 stride 6×4 子层族递归→门位翻转（隐藏→0／恢复→1）；DAT_6fbba0d0=全局当前 top 槽（CSimpleTop ctor 写，`game_hud::frame_slot14::layer::GLOBAL_TOP_SLOT_VA` 同址 join）。
- **C15 相机域 join**：相机栈 peek FUN_6f34f760 字节钉（增补二十九 C⑲）；相机提交 FUN_6f346440=`camstate::cam_mgr::FN_POSITION` 同址（camstate.rs 在档；体在库 cam-ev3-b1 [01]）；z 平面源=启动参数 dword@[e+0x24] 位型 f32（触发站传 &[e+0x1c]，C2/C11）。

## 验收输入与预期

- 输入＝上列在库 raw＋Game.dll PE 直读（sha256 哈希门）；纯函数数值向量=任务记录手算二元精确值（2 的幂系数，f32 无舍入）。
- 预期 T0–T12：
  - T0 身份门＋站字节钉（0x6f373aa2 十字节／0x6f37c539 七字节／0x6f37c641 mov [edi+0x88],0 编码）。
  - T1 体长/体界钉（217B/50B/28B/310B/7B/77B/62B/78B/549B 按各 raw procedure_info）。
  - T2 vt 64B 三方交叉（raw JSON bytes_hex ↔ PE 直读 ↔ 模块钉）＋11 槽分解。
  - T3 状态机向量 V1–V6（fresh/mark/stop/restart/commit/idle，含 C6 出入点：flag==0 返 1 零写入）。
  - T4 反投影纯函数数值向量（角点恒等／dyadic 中点／z 平面交点）。
  - T5 NDC 归一向量＋v 分子勘误候选注记。
  - T6 slot3 四臂 join 分派＋他码 0。
  - T7 中键停用臂模型（==2 门／停用→恢复链）。
  - T8 转发门 {1,4}／拖拽启动门 ==2。
  - T9 slot9/slot10/slot7 模型对拍 raw 伪码。
  - T10 启动体步序记录（停旧→隐层→捕获→旋转→反投影→置旗→返 1）。
  - T11 布局偏移钉（0xc/0x3c/0x6c/0x78/0x84/0x88；0xc+0x60+0xc+0xc+0x8=0x8c）。
  - T12 caller census 钉（start 4/stop 6/mark 1/commit 1/predicate 5）。

## 接线判定（选做 ③）

- 相机驱动宿主在（`bin/game_client/game_camera.rs` camera_step_dt 链）、game_input 路由在（edge_pan_drive 分派）。
- **不接线，登记沿留**：①产品无 slot14 信号流/GameInputPump 挂接（R349 沿留在档＝方向码事件输入面接线归后续窗）＝「拖拽启动触发站」静态闭（R346 C⑲）但产品事件源缺位；②视基捕获块源 FUN_6f0d2370 未逐体＝光标下世界坐标输入无法构造。任一条件不满足→只登记接线沿留（任务书 ③ 条款）。

## 未决项（登记不猜）

- U1 FUN_6f0d2370／FUN_6f3431c0／FUN_6f341a70 未逐体（视基捕获／旋转读出／边界投影+九点地形高）＝显式闭包承载，体级归取证窗。
- U2 FUN_6f0a2780／FUN_6f0d0af0／FUN_6f0e3a00／FUN_6f0e3910（恒等 4×4 init／基 A／投影影子读）未逐体＝prepare_projection 形状闭包。
- U3 FUN_6f0b73b0／FUN_6f0b74c0 的 this 链（ECX 源）未钉＝形状承载。
- U4 event dword@[+0x24] 作 z 平面的业务语义（slot14 result==2 构造臂填装源）未逐＝位型 f32 承载不猜。
- U5 产品接线沿留（见上节）。
- U6 vt 64B slot12 之后尾段只作字节档不建模。
- U7 ctor FUN_6f371660 细节不做（e0193d 在库引用）。
- U8 mgr 初值面（ctor 是否清零域）未逐＝BSS 零态承载登记。
- 勘误候选两件（登记不回改原文）：①C④ v 分子（raw=−[+0x12c]）；②任务书 C6 flag==0 返值（raw=1 非 0）。

## 实现范围

- 新件 `crates/war3/src/camstate/drag_scroll.rs`；`camstate.rs` 加 `mod drag_scroll; pub use drag_scroll::*;`。
- 新套件 `tests/cam_drag_scroll_e0340.rs`。
- 零触碰：game_input/**（UNITACK-W 文件面）、EVIDENCE.md/TRACKS.md 索引 token、他窗在途件。

## 验证结果（定向；全量未跑〔多窗口令〕）

- 基准哈希双符（sha256sum 实跑）：Game.dll `e04d1716…0c3a` match、War3.exe `487622df…5e0f2` match。
- cargo check -p war3（--lib）零警告（10.17s）；`--all-targets` 撞他窗在途破编译（`tests/jass_stream_e0211` E0609，非本窗文件面）＝按多窗令不代修，本窗触及目标单独核。
- 新套件 `cam_drag_scroll_e0340`：**12 passed / 0 failed**（首跑 9/12 三红全自身缺陷逐笔修正：①t05 中点向量手算把远块 y 中点算成 2〔远角 y=8 半程=4，插值后 2.5——模块转录正确〕；②V5 把插值参数 t 误作 u=0.75〔t 由 z 平面决定=0.25，新世界点 y=2.5——模块转录正确〕；③raw 配对扫描针形未适配 content 的 JSON 双转义存储〔`\"entrypoint\":\"<va>\"`／`\"total_bytes\":<n>` 紧凑形〕＋窗口 800→2400）。
- 同域回归四套件：cam_edge_pan_e0213 **9/9**、cam_edge_pan_drive_e0213 **12/12**、camstate_e0213 **16/16**、camera_state_e0213 **15/15**（合计 52/52）。
- rustfmt --edition 2021 三触及件：--check 红→rustfmt 应用（字节常量排布）→--check CLEAN→套件复跑 12/12 保持。
- 测试首跑环境红未遇（TMP/TEMP 已预重定向 .local/dragscroll-w/tmp，护栏在位未触发）。
- 手算勘正记录：中点向量正确值 (2.5, 2.5, 15)＝近块双线性 (2,2,10)＋远块双线性 (4,4,30) 按 t=0.25 插值；提交向量 new_world=(7.5,2.5,15)、raw_target=(35,60,20)。

