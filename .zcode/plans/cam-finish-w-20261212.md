# CAM-FINISH-W 任务记录（2026-12-12，相机链收尾阶段二写码窗，battle 台账 R264）

## 目标

CAM-FINISH 两阶段之二：消费 1448161d CAM-EV3 R263 阶段一定谳面（e0323.md 增补 CAM-EV3 现文＋落码契约五条），任务书八面（①up 源域②SetCameraRotateMode 全链③模式 2 朝向提供者+eye 噪声④FUN_6f341a70 真体⑤滚轮链⑥控制台皮肤⑦沿留登记⑧开工对账降级条款）。零新 REA job 零新 E-ID。

## 证据 ID / 资源 / REA 依赖（查库先行，零新 REA job）

- **E-0323 增补 CAM-EV3**（R263，`docs/evidence/e0323.md`）：②FUN_6f18f9d0 eye 公式（at−d·(cosA6·cosA0, sinA6·cosA0, sinA0)；域 +0xf0/f4·+0x168/16c；符号掩码 [0x6f95a590] 钉地址）、③SetCameraRotateMode 全链（0x6f96e764/注册站→FUN_6f1f4290→FUN_6f345c80；arg3=rate/arg4=duration）、④FUN_6f341f10 eye 噪声（gen3/gen4 走值 +0x37c/+0x414、z=min）、⑤FUN_6f341a70 四界钳制+九点采样、⑧滚轮链（三数沿留 ADR-0018）、落码契约五条。
- **E-0295 事实⑲**（`docs/evidence/e0295.md`）：up 一般式三角度轨三角组合（a5 仅入 up 式；菜单相机 a0=a5=a6=0⇒up=ẑ 精确）。
- **E-0209 增补⑦**（`docs/evidence/e0209.md`）：CONSOLE-W 契约（emission Texture 面/裸名链/基线再勘正）＝game_hud 域承载。
- **ADR-0018**：滚轮三数未闭合不落码硬门。
- 取证摘要 `evidence/summaries/cam-ev3-static.txt`（86/86，sha256 `32642f1e…97a1fc`，测试内容锚）。

## 开工对账与降级裁定（任务书⑧条）

- 台账末节实读 R263＝任务书快照一致，顺延实取 **R264**；双哈希一致、哨兵 clean（开工 HEAD `87d12d4f`）。
- **对账定谳**：任务③④⑤核心承载面＝并行 CAM-TICK 窗**在途在档未提交**（工作树 M `camera_fog/camera.rs` +191 行；含 `NoiseGenerator::ZERO` 未落地引用＝写码中态、零测试件）——按他窗在途件零触碰零卷入纪律不重复落码，沿 R218/R202 先例降级交付（对账定谳＋审计复核＋注记回写＋余量承载）；先例差异如实注记（对账对象=在途消费未提交，非已落库）。
- **在途面审计复核**（读点 vs CAM-EV3 钉值，零改动）：③set_rotate_mode（双偏移捕获/角清零/rate·dur 存档）＋step_rotate 软加＝③同形；④step_noise（gen 推进置使能门内）＋source_noise_offset（θ=gen3/mag=gen4/vertOnly/+0x31c 门）＋render 读面基线重导出＝④钉值；⑤CameraBoundary 四界＋tick_target_position 旋转合成→钳制＝⑤钉值。逐项对合零冲突。

## 实现范围（余量承载，零触碰在途件）

- 新件 `world_runtime/camera_fog/camera_record.rs`：FUN_6f18f9d0 eye 公式＋E-0295 事实⑲ up 一般式纯函数核（cos/sin=记录预存走值域显式输入；`from_state` 维持域值投影＋up=ẑ＝落码契约④照守零行为改动；符号掩码=显式未决；沿留㊀ 档注同标）。
- `camera_fog/mod.rs`：模块接线＋文档注记（5/0 纯追加）。
- 新测试 `tests/camera_record_eye_e0323.rs`：5 测（摘要内容锚/eye 轴向量/eye 非轴分量接线/up 轴向量/两式内部自洽正交核对）——期望值全手工推导非实现输出；简并零输入 ±0 符号=求值序依赖（班中 2 红全自身钉值＝改零分量数值等价断言＋非零分量位级＋沿留注记）。
- 任务②JASS native 承载＝已提交既有面 `script_runtime/camera_fog_natives.rs`（SetCameraRotateMode→set_rotate_mode(x,y,rate,dur) 按栈序＝③定谳）零改动零重证。
- 任务⑤滚轮＝产品战略视图 wheel 面不存在（menuflow wheel=菜单 UI 链；game_input host_wheel=输入管线）＝零造维持。
- 任务⑥控制台皮肤＝CONSOLE-W 契约承载域 game_hud/menuflow（本窗允许域外）＝移交归属域窗。

## 验证结果（定向；全量未跑〔多窗口令 2026-12-05〕）

- 隔离树配方（`git -c core.autocrlf=false archive` HEAD `87d12d4f`＋叠触及三件＋testdata Junction＋独立 target `CARGO_TARGET_DIR=.local/cam-finish-w-iso-target`——主树被 CAM-TICK 在途件占持不能全 lib 编译＝多窗期标准配方）：`cargo check -p war3 --lib` EXIT=0（1m48s）。
- 触及新套件 `camera_record_eye_e0323` **5/5**。
- 同域回归六套件零回归：`battle_camera_fog_e0323` 6/6、`camera_noise_e0323` 6/6、`camera_tween_step_e0323` 5/5、`camstate_e0213` 16/16、`camera_state_e0213` 15/15、`battle_camtw_e0323` 19/19（测试 exe 拷 `%LOCALAPPDATA%\Temp\cam-finish-w-iso-20261212\` 实跑）。
- rustfmt 触及三件 --check 幂等（测试件班中一处多行元组格式 rustfmt 当场修后复绿）。
- 行尾守恒：触及三件 i/lf w/lf 保持；新件纯 LF bare CR=0；e0323.md 8/0、台账 9/0、tr-battle 1/0 纯追加零删除。

## 未决项 / 沿留移交（R265 起）

- 本窗零新增取证沿留。CAM-EV3 沿留㊀–㊅＋CAM-EV/CAM-EV2 既有沿留原样移交对局线归属窗；CAM-TICK 在途窗收班后其沿留以其实记为准。
- camera_record.rs 档注三项显式未决：符号掩码 [0x6f95a590] 逐分量角色；记录每帧同步方（沿留㊀）；轨 id0/id6 关键帧绑定（E-0295 事实⑲ 沿留第 4 条原样）。
- 零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。


## 班中订注（2026-12-12 收班对账·号位订正）

- 本窗初取 R264；并行 CAM-TICK 窗同号先落库（c6439b99＝其台账 R264 节＋tr-battle R264 前沿行，HEAD blob 构造＋检出覆写本窗工作树未落库插入）＝按「先落库保号、后到让号」本窗账目节改号 **R265**（台账 R265 节＝补登笔）；本记录与提交 0778694d、e0323.md 消费注记六文内「R264」字样均指本窗账目（号位订正归 R265 节班中注记）。
- 双窗分刀互认（在档互证）：刀①③ tick 接线＋边界钳制＝CAM-TICK c6439b99；刀② up 源域公式承载（camera_record.rs 建模核）＝本窗 0778694d——CAM-TICK 文内「CAM-FINISH-W 并行窗承 camera_record 建模核零触碰」互认在档；两窗交付面零交集零重复落码。
