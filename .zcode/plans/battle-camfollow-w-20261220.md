# 任务记录：BATTLE-CAMFOLLOW-W（battle 台账 R585〔班中让号：预取 R584 被 BATTLE-GRPWIRE-EV 先落库保号占用·按「先落库保号、后到让号」让号实取 R585〕·消费落码·相机跟随 pan 直连整合窗）

- 日期：2026-12-20；窗型：battle 线写码窗（ZCode 派工·GLM-5.3-Flash）；模型 GLM-5.3-Flash。
- 任务面：battle 台账 R583 节沿留移交③＝「相机跟随 pan 实际直连（camstate 域消费面·drag_scroll 式）＝整合窗」消费落码。前身＝BATTLE-CTRLGROUP-W2 三棒（R583 已落库 18c974e5a 收班·到限换窗兑现）；本窗无判死前身。

## 一、对账（开工现读）

- `git fetch` 后开工时点 HEAD==origin/main==9e8736323（AUDIO-HITCC-EV audio 轮 93；与调度基点一致＝零新落库需消化）。
- battle 台账末节现读＝R583；「R584」开工时点零命中＝预取 R584。**班中基点前移三笔**：5f0412bb9（RENDER-LEASETASK-W render R246·E-0291 行/tr-render/render 台账＝与本面零行为交集·E-0340 行行级不相交）→66aa09d63（**BATTLE-GRPWIRE-EV 先落库占 R584**＝同台账面让号形·e0328 增补五十五/E-0328 行/tr-battle R584 行＝与本面零行级相交）＝逐笔核零交集后**按「先落库保号、后到让号」让号实取 R585**（「R585」台账零占用；落库前现读终基重建 blob·显式 --base）。
- 上游闭合顺带登记：GRPWIRE-EV R584 定谳 R582 沿留②③＝wire「组号+4」勘正候选成立（实参组号原值·「+4」机读根＝S3 TRef 拷贝环行走指针 add edx,4）＝**R583 沿留②「wire 语义未证＝显式实参承载」口径就此闭合**（本刀该面零涉及·显式实参承载原样不动）。
- Game.dll sha256 动前实跑＝`e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（testdata/WarcraftIIIFrozenThrone/Game.dll·与在库探针锚 e04d1716…0c3a 一致）。
- 盘面 M/?? 归属核：`M crates/war3/src/render/drawpass.rs`、`M evidence/parsers/probe_render_sdbhost20_ev.py`、`M evidence/summaries/render-sdbhost20-ev.txt`、`?? .zcode/plans/render-leasetask-w-20261220.md`、`?? crates/war3/src/render/drawpass/q2_lease.rs`、`?? crates/war3/tests/drawpass_lease_e0291c.rs`＝RENDER-LEASETASK-W（render 写码窗）在途，零触碰零卷入；`M evidence/summaries/audio-hitcc-ev.txt`＝audio 窗在途稿零触碰；`?? .local_q2sub_ledger_tail.txt`＝归属不明残留零触碰。
- INDEX-battle.md 顶条＝CTRLGROUP-W2 世系三棒满退场（再派⑦⑧⑤面＝假阳性）——本面（沿留③）不在假阳性列，无冲突。

## 二、证据契约（写码前钉定）

### 证据锚（全部在库闭合，零新 REA job）

| 锚 | 内容 |
|---|---|
| `docs/evidence/e0340.md:564` | FUN_6f34dae0（146B/9blk）＝对象位置→相机跟随体：target 门 FUN_6f343250([CGameUI+0x254]) 零→param_1 {+0xc,+0x10} FUN_6f037350 句柄体→[h+0xc]=='lga+'（E-0319 join）∧[h+0x20]==0→vt+0x100(0,4)→FUN_6f666d50(·,&out,0) 位置读（E-0254 事实D join）→getter（FUN_6f34da20）→FUN_6f346440。同段 FUN_6f34daa0（64B/3blk）＝PanCameraTo 核心（同尾 getter→FUN_6f346440）。 |
| `docs/evidence/e0328.md` R583 消费注记 | camera_follow_gate＋camera_follow_on_hit 单源承载（五门产品化＋位置显式输入＋pan 回调＝camstate 域 camera.pan_to＝PanCameraTo 产品面·回调形避免模块依赖倒转）；边界节「相机跟随 pan 实际直连（camstate 消费面·drag_scroll 式）＝整合窗」＝本刀任务面。 |
| `crates/war3/src/camstate.rs` cam_mgr | FN_PAN_INSTANT=0x6f34_4420（PanCameraTo 瞬移·速度=dist/3000.0 方向归一 tween）＝PanCameraTo 产品面 camstate 带钉；FN_MGR_GETTER=0x6f34_da20／FN_POSITION=0x6f34_6440 同带（join 零复制）。 |
| `crates/war3/src/camstate/camera.rs` | GameCamera::pan_instant＝FUN_6f344420 转录（E-0213 P2 摄像机刀：常速线性·速度基 3000.0 u/s·duration=dist/3000·dist<0.001 即时落位 vec z=0）；PanOutcome{Motion{duration_ms_per_s,with_z},Settled}；PanMotion{velocity,target,elapsed,duration}。 |
| `crates/war3/src/camstate/drag_scroll.rs` | drag_scroll 式先例：camstate 域 join `game_input::modes` 单源零复制（slot3_dispatch）＋VA 带 join 注记。 |
| `crates/war3/src/game_input/queue.rs` | apply_pans_to_camera(&mut GameCamera) 先例：game_input↔camstate GameCamera 施加面（既有方向合法）。 |
| E-0254 事实D | FUN_6f666d50 位置读已体级（camstate/camera.rs ManagerTargetCache 消费）——单位位置显式输入不重证。 |
| `docs/evidence/e0213.md` | PanCameraTo FUN_6f344420 转录面（camstate camera.rs 头四段式·E-0213-camera ⑤⑧）。 |

### 设计（模型层直连）

1. 新子模 `crates/war3/src/camstate/cam_follow.rs`（camstate 域消费面·drag_scroll 同构）：
   - `follow_va` VA 带常量：FN_FOLLOW_BODY=0x6f34_dae0（e0340:564）、FN_PAN_CORE=0x6f34_daa0（e0340:564 PanCameraTo 核心）、FN_POS_READ=0x6f66_6d50（E-0254 事实D）、FN_TARGET_GETTER=0x6f34_3250、FN_HANDLE_RESOLVE=0x6f03_7350（均 e0340:564）＋FN_CAM_GETTER=0x6f34_da20／FN_CAM_COMMIT=0x6f34_6440／FN_PAN_INSTANT=0x6f34_4420（值同 cam_mgr 带·join 注记，测试 assert 跨带恒等）。
   - `CameraFollowApply { fired: bool, pan: Option<PanOutcome> }`：跟随施加记录。
   - `follow_pan_on_hit(hit, gate: &CameraFollowGateReadings, unit_pos: Option<(f32,f32)>, cam: &mut GameCamera) -> CameraFollowApply`：join `game_input::ctrlgroup::{camera_follow_on_hit, CameraFollowGateReadings}` 零复制（drag_scroll slot3_dispatch 同型）；pan 闭包绑定 `GameCamera::pan_instant(x, y, 0.0, false)`（PanCameraTo 产品面·单位位置 2D 显式输入·无 z 支）＝**pan 实际直连**（回调形在此闭合成产品面直连）。
2. 接线：`crates/war3/src/camstate.rs` 加 `mod cam_follow;`＋`pub use cam_follow::*;`＋子模块注记行更新。
3. 零触碰：`game_input/ctrlgroup.rs`（R583 单源原样——门链/消费面回调形保留，直连面由本模块消费它而成）、world_runtime、产品运行期接线（windowed.rs＝R583 沿留⑤「FUN_6f30df40 读数实际接线＝运行期整合」域·归其窗，本刀零触碰）。R583 沿留② wire 语义（归 BATTLE-GRPWIRE-EV）零触碰。

### 验收向量（写码前钉定·期望值自证据公式手算，非实现输出）

GameCamera 初值统一 `GameCamera::new([100.0, 200.0, 0.0], 0, 0, None)`。

1. **Motion 支**：五门全真＋hit=true＋pos=Some((3100.0, 200.0))（dx=3000.0, dy=0.0 → dist=3000.0 f32 精确；duration=3000/3000=1.0；velocity=[3000×(1/1.0), 0]=[3000.0, 0.0]——注意 pan_instant 的 velocity=dx·inv＝dx/duration）→ fired=true；pan=Some(Motion{duration_ms_per_s=1.0, with_z=false})；cam.pan_motion=Some(PanMotion{velocity=[3000.0,0.0], target=[3100.0,200.0], elapsed=0.0, duration=1.0})。
2. **Settled 支**：五门全真＋hit=true＋pos=Some((100.0, 200.0))（dist=0<0.001）→ pan=Some(Settled)；cam.position=[100.0,200.0,0.0]；pan_motion=None。
3. **五门逐门翻转**：camera_present/handle_resolved/is_live_agile/obj_active/vt100_nonzero 各置 false 一轮（余门真）→ fired=false；pan=None；cam.position/pan_motion 原样（零写入）。
4. **hit=false**：→ fired=false；pan=None；零写入。
5. **unit_pos=None**（主单位门败/位置缺席）→ fired=false；pan=None；零写入。
6. **单源身份 join**：同输入下 driver 结果 == 手工组合 `camera_follow_on_hit`＋手绑 pan_instant 闭包（两台独立 cam 终态逐字段相等）＝零复制行为恒等（driver 未重转录门链亦未重转录 pan）。
7. **VA 钉**：FN_FOLLOW_BODY==0x6f34_dae0；FN_PAN_CORE==0x6f34_daa0；FN_POS_READ==0x6f66_6d50；FN_TARGET_GETTER==0x6f34_3250；FN_HANDLE_RESOLVE==0x6f03_7350；跨带恒等 assert_eq!(follow_va::FN_CAM_GETTER, cam_mgr::FN_MGR_GETTER)、FN_CAM_COMMIT==cam_mgr::FN_POSITION、FN_PAN_INSTANT==cam_mgr::FN_PAN_INSTANT。

### 套件与回归口径（多窗口令）

- 新套件：`crates/war3/tests/cam_camfollow_e0340.rs`（域前缀 cam_* 先例·消费 e0340:564＋e0213 P2 转录面＋e0328 R583 消费注记；纯消费零新取证）。
- 模块内 tests：cam_follow.rs 内门链×直连行为小矩阵。
- 同域回归：cam_drag_scroll_e0340／cam_edge_pan_e0213／cam_edge_pan_drive_e0213／cam_mouse_pan_e0213／camstate_e0213／camera_state_e0213／battle_ctrlgroup_e0328。
- 触及面：`cargo check -p war3 --lib`；rustfmt 触及三件。全量未跑（多窗口令，如实注明）。

## 三、实现范围（落码后回填）

- **落码三件**：
  1. `crates/war3/src/camstate/cam_follow.rs`（新子模，341 行 rustfmt 后）＝`follow_va` VA 带 8 钉＋`CameraFollowApply{fired,pan}` 审计载荷＋`follow_pan_on_hit(hit, gate, unit_pos, cam: &mut GameCamera) -> CameraFollowApply`（join `game_input::ctrlgroup::{camera_follow_on_hit, CameraFollowGateReadings}` 单源零复制＝drag_scroll `slot3_dispatch` join 同型；pan 闭包绑定 `GameCamera::pan_instant(x, y, 0.0, false)`＝FUN_6f344420 PanCameraTo 产品面）＋模块内 tests 6 条（motion 精确向量/Settled 零距/五门翻转矩阵/hit·位置缺席负形/单源身份 join/VA 钉与跨带恒等）。
  2. `crates/war3/src/camstate.rs`＝`mod cam_follow;`＋`pub use cam_follow::*;`＋子模块注记行扩一句（diff 恰 5 ins 1 del·无行尾污染）。
  3. `crates/war3/tests/cam_camfollow_e0340.rs`（新套件）＝VA 钉 8 值＋cam_mgr 跨带 join 3 assert＋钉值 VA 全部 PE 节表映射在档（sha256 门）＋Motion/Settled 精确向量＋五门翻转矩阵＋hit/缺席负形＋32 门组合穷举单源恒等＋终态恒等 join，`--nocapture` 输出 `CAMFOLLOW` 行。
- **零触碰**：`game_input/ctrlgroup.rs`（R583 单源原样——门链/消费面回调形保留）；world_runtime；windowed.rs 产品接线（R583 沿留⑤域·归其窗）；R583 沿留② wire 语义（归 BATTLE-GRPWIRE-EV）；他窗在途件（drawpass/q2_lease/sdbhost20 系＋audio-hitcc-ev 摘要＋q2sub 残留）。
- **文档联动四档**（BLOBFILE 自落位前一刻 HEAD blob·显式 --base）：e0340.md 消费注记三十二（尾追加·CR 守恒·编号三十一→三十二续接）；battle 台账 R585 节（尾追加·R584 归 GRPWIRE-EV 在先）；tr-battle.md 前沿 R585 行（动态锚 GRPWIRE R584 行 1:1 前插·恰一行差·未触区字节恒等）；EVIDENCE.md E-0340 行开发列尾 token「；CAMFOLLOW-W 相机跟随 pan 直连落码（注记三十二）」（行级字节替换·恰一行差恰一格差·CRLF 终止保留·CR 总数 397 守恒·格 ≤100·新增段 ≤45）。

## 四、验证结果（实跑输出）

- `cargo check -p war3 --lib`：EXIT 0 零警告零错误（12.41s）。
- 模块内测试 `cargo test -p war3 --lib camstate::cam_follow`：**6 passed; 0 failed**（1289 filtered out）。
- 新套件＋同域回归八套一批（TMP/TEMP 指项目子目录）：**cam_camfollow_e0340 8/8**；同域七套 **82/0**＝battle_ctrlgroup_e0328 12＋cam_drag_scroll_e0340 12＋cam_edge_pan_drive_e0213 12＋cam_edge_pan_e0213 9＋cam_mouse_pan_e0213 6＋camera_state_e0213 15＋camstate_e0213 16；全部 0 failed。
- rustfmt（1.11·就地格式化＋--check）：三触及件 **CLEAN**。
- `evidence_index_format`（受保护 swap 跑法：备份→swap evidence.blob→`cargo test -p war3 --test evidence_index_format`→恢复→sha256 对拍 **IDENTICAL** c0bf9895…）：**6 passed; 0 failed**。
- 期中红两笔全自身：GameCamera.pan_motion 私有字段直访（编译错 E0616×4 处）＝改 `pan_motion()` 公开读面 getter 后全绿（检查侧修正·零钉值改动）＝「自检红先核自己钉值」先例续证。
- 既档观察一笔：battle_ctrlgroup_e0328.rs `unused import RecallScanArm` 警告＝HEAD 同文既档（git show HEAD 对照同在），非本窗引入，登记不代修。
- **全量未跑（多窗口令）**——只跑本刀定向套件＋同域回归＋触及面 cargo check。

## 五、未决项与沿留（R585 起·按需域窗）

1. 引擎跟随尾提交原语 FUN_6f346440 与产品承载 PanCameraTo 产品面 FUN_6f344420 两瞬移面差异＝尾原语体级转录归取证窗（本整合按 R583 契约承载·不猜替换）。
2. 运行期接线＝产品 host 侧 dbl_hit→`follow_pan_on_hit` 挂接（R583 沿留⑤「FUN_6f30df40 读数实际接线＝运行期整合」域·归其窗）。
3. FUN_6f666d50 位置读产品供给（实体域位置查询）＝显式输入沿 R583 契约（E-0254 事实D 体级在档）。
4. R583 沿留② wire「组号+4」/0x17 pair 构造语义＝**已由 BATTLE-GRPWIRE-EV R584 上游闭合**（+4 勘正候选成立＝实参组号原值；0x17 pair 构造环 FUN_6f69f5f0 body 未逐句余面归其沿留⑥）＝本刀显式实参承载原样不动、零改动。
5. **R583 沿留③就此闭合（落码待验）**；本刀落库即收班不自任接续〔落库即补位制〕。
