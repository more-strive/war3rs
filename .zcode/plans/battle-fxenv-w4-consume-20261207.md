# FXENV-W4 纯消费写码窗任务记录（2026-12-07，对局线闪电每帧体消费刀，台账拟取 R126）

## 目标

消费 docs/evidence/e0313.md「增补（FXENV-EV3）」节落码契约 **E9b**（每帧体 FUN_6f87b3b0 全式＋壳 FUN_6f87b640 逆序遍历＋Duration 无逐帧消费维持）与 **E12**（专用 RNG 槽 0x6fbf16a0 开局 {0,0}＝播种站 FUN_6f019200），把 E9 生成核接进可调用的逐帧入口：壳逆序遍历 → 每帧体（fmod 相位推进／脏位门重生成＋UV·索引装配〔缓存命中跳装配不跳重生成〕／全局缓冲二次生成＋0.75·0.25 抖动），显式 dt 驱动，以执行台向量验算首次生成与后续帧。保留既有创建/移动/着色/销毁入口并核对已证置脏时机；帧宿主 IdleTick 取值、GPU 发射、贴花复用表弹压半边、光照读数接线归对应任务。零 REA job、零 War3.exe 启动/attach、零运行期探针。

## 证据 ID 与原始依赖

- 基档：e0313.md「增补（FXENV-EV3）」A 节（E9b 全式）＋B 节（E12 开局与播种站）＋F 节契约表 E9b/E12 行；「消费注记二」未决③⑤（本班闭）；「消费注记一/二」既有口径（U-5 安全口径、病态输入不猜分支）。
- 上游只引不重取：E-0253 增补二（RNG 核 FUN_6f199400／init FUN_6f1ae7e0＝产品 `TableRng`）、E-0322（init 钉值 {0x12345678, 0x7c746084}）、E-0328（闪电槽独立于 JASS 全局流）、E-0231 事实G（dt 源 [CGameUI+0x238]，只登记不接线）。
- 验收向量：`evidence/summaries/e0313c-fxenv-ev3-emu.txt`（S 4／F 5／U 16／M 2＝本窗相关 27 检；L/Q5/S2 非本窗面）；静态字节钉 `evidence/summaries/e0313c-fxenv-ev3-static.txt` §2/§3/§4 作文档锚。
- 开工核对：War3.exe sha256 `487622df…5e0f2`、Game.dll sha256 `e04d1716…d0c3a`（certutil 实跑，与 E-0313 档头一致）；EV3 双探针复跑（结果见验证节）。
- 前任记录：`.zcode/plans/battle-fxenv-ev3-20261206.md`（R121 取证）、`.zcode/plans/battle-fxenv-w-20261206.md`（R120 消费）已读。

## 证据契约（写码前定稿）

| # | 事实（EV3 A/B 节） | 产品落点 | 验收输入→预期 |
|---|---|---|---|
| 1 | 壳 FUN_6f87b640：esi=[mgr+4] 计数、逆序 dec 遍历 count−1→0；[mgr+0x28] 旗表 0 跳过（整帧不参与，含相位）；dt 值传参逐记录同值 | `LightningManager::advance(dt)`：`(0..records.len()).rev()`；跳 `!active`；`advance_order_log` 审计序 | M.order：三记录旗 [1,0,1] → 处理序 [2,0]；M.dt-value：dt=0.25 → 两记录相位均推 0.25 位型、跳过记录相位不动 |
| 2 | ① fmod 相位：ucomiss [esi+0x40],0 相等支清 [+0x7c]=0；≠0 与 NaN 走 fmod；f32 和（addss dt+phase）→cvtps2pd→CRT fmod（f64，st1=被除数/st0=除数）→fstp dword（double→f32 舍入）；保号可负无钳制 | `advance_record` 步①：`scale==0.0 → uv_phase=0`；否则 `(f64::from(dt+uv_phase) % f64::from(scale)) as f32` | F.v1 (2.0,0.3,0.5)→0x3f4ccccd；F.v1b (2.0,0.6,1.7)→0x3e9999a0；F.v2 scale=0→0；F.v3 scale=NaN→NaN；F.v4 (2.0,−0.5,0.2)→0xbe99999a |
| 3 | ② 脏位门 cmp [+0x48],0 je 直达③；重生成＝FUN_6f87a410(rec,&[esi+0x4c]) resize 精确配额；UV/索引装配全式：edi=[esi+0x50]=n→2n；inv=1/(2n−2)；缓存键 cmp 2n,[esi+0x68]（UV cap）相等→跳过装配直达清脏（重生成照跑）；三 resize（+0x58 12B 零填充不写值／+0x64 UV cap=2n／+0x70 u16）；主环 u=(float)edx×inv、pair[2k]=(u,0.0)、pair[2k+1]=(u,1.0)；字=身份序；尾段常量覆写 4 对 (0,0.5)×2、(1.0,0.5)×2；清脏 [+0x48]=0 | 步②：`dirty` 时 geometry_core→points；`2n != uv.len()`（引擎 cap 键；产品 len==cap 语义）才装配；然后 dirty=false | U.frame1 全链（见下）；U.cache-hit-uv：帧三 canary uv[3]=(7.0,8.0) 保留、点仍抖动、脏位清 |
| 4 | ③ 每帧无条件：[0x6fbf16b4] bit0 惰初始化门（清 {0,0,0}＋FUN_6f77121f 登记＝引擎静态析构机制）→FUN_6f87a410(rec,0x6fbf16a8) 二次生成（同 RNG 流）→混合环 i=1..n−1 点 0 锚定：rec[i]=rec[i]×0.75f+buf[i]×0.25f（各自 mulss 先行 addss 合成两步 f32） | `blend_buffer: Vec<[f32;3]>` 管理器全局（=0x6fbf16a8）；首用即分配（bit0 门产品无观察差）；blend 环 `1..n` | U.frame1-points/frame2-points/cache-hit-points 逐位；U.point0-anchored；U.buf-init 缓冲 cap=10（产品 len==10） |
| 5 | RNG 流序：脏帧＝gen1（重生成）→gen2（缓冲）各 3×(n−2) 步；净帧仅 gen3；缓存命中帧 genR→genB | `segment_rng` 在两代生成间共用 | U.frame1-rng {0xd050bd26,0x78b07c08}；U.frame2-rng {0x05e9f8ce,0x18641444}；帧三模型同构 |
| 6 | E12：开局 {0,0}＝播种站 FUN_6f019200（push 0; mov ecx,0x6fbf16a0; call FUN_6f1ae7e0）CRT 表 0x6f9509c8 注册；init(0)={0,0}=BSS 零态；勘误定谳＝EV2 T4 {0xee721ed6,0x34708874} 是 T3 单台 18 步残留 | `LightningManager` 默认 `segment_rng = Some(TableRng::from_state(0,0))`（推翻注记二「不设默认」口径，EV3 B 裁决为准） | S.pre-init/post-crt-init/init0-model；S.t3-contamination：{0x12345678,0x7c746084} 步进 18→{0xee721ed6,0x34708874} |
| 7 | 置脏站图：ctor 0x6f879f6f＋装填体三站＝Create 置脏；Move 端点写后两站 0x6f87a813/a836；记录 setter 三站（SetA/SetB/AvgSegLen）；**SetColor 不置脏**（FUN_6f87b1e0 仅写 [+0x38]） | 既有入口不动：add(_ex)/move(_ex) 已置脏、set_lightning_color 不触 dirty；SetA/SetB/AvgSegLen＝引擎内部方法无产品公开入口（不落，登记） | 套件钉：创建后 dirty=1、move_ex 后 dirty=1、净帧后 set_color 不改 dirty、destroy 后 advance 跳过 |
| 8 | Duration(+0x44) 无逐帧消费（读站恰 2 getter；写站创建体 0x6f87a3e9 与 CSplatEmitter 重置 0x6f87b965——非闪电路径；emu 37 向量全程零触点） | `duration` 字段保持元数据，advance 零触碰 | 套件钉：多帧 advance 后 duration 位型不变 |

## 验收输入/预期汇总（探针向量直引）

- U 向量参数：A=(10,20,30)、B=(110,120,30)、ASL=20、NS=0.5、TCS=2.0、dur=3.0、初态 RNG {0x12345678, 0x7c746084}、n=10、dt=0.1；预期点列＝probe `geo_points_model`+`blend_model` 逐句转录（RNG 步进用产品 `TableRng`，e0328 套件已锁核）；UV 对＝`uv_pairs_model(10)` 20 对逐位、索引字 0..19、verts_b 全零 20 项。
- 帧序：帧一（dirty=1）两代各 9 步→末态 {0xd050bd26, 0x78b07c08}；帧二（净）一代 9 步→{0x05e9f8ce, 0x18641444}；帧三（置脏＋UV canary）两代→UV 不重建、点仍抖动、脏清。
- F 向量五组按上表；M 向量逆序+旗跳+dt 位型。
- S 向量：默认开局 {0,0}；T3 残留复现 18 步向量。

## 实现范围（落点）

- `crates/war3/src/world_runtime/fx_env/lightning.rs`：`LightningRecord` 增 `points`（+0x4c）/`verts_b`（+0x58）/`uv`（+0x64）/`index_words`（+0x70）/`uv_phase`（+0x7c）五字段；`LightningManager` 增 `blend_buffer`（0x6fbf16a8 全局缓冲）与 `advance_order_log`（M.order 审计）、`segment_rng` 默认改 `Some(from_state(0,0))`（E12）、Default 手工实现；新增 `advance(dt)`（壳）与 `advance_record`（每帧体私有）；`generate_geometry` 文档按 E12 更新（默认已播种）。
- `crates/war3/src/world_runtime/fx_env/mod.rs`：`FxEnvState::advance_frame` 追加 `self.lightning.advance(dt)`（环境总推进 FUN_6f770670 内序：贴花链先、闪电尾段 0x6f770705 后＝本班已证相对序）；文档注释同步。
- `crates/war3/tests/battle_fx_env_e0313b.rs`：e9 测试 LightningRecord 字面量补五字段；「未播种返 None（开局状态未取证）」段按 E12 定谳改写为「默认开局 {0,0}」断言（R120 编码的证据洞已被 EV3 B 闭合——合法更新，消费注记三登记）。
- 新套件 `crates/war3/tests/battle_fx_env_e0313c.rs`（E9b/E12 验收，模型＝探针逐句转录）。
- 不动：`script_runtime/fx_env_natives.rs`、`script_runtime/jass_rng.rs`、`tick_exec.rs`（他窗在途）、天气/pool₂ 逐帧（另窗）、帧宿主接线（dt 源归帧宿主建模窗，advance_frame 仍无调用点）。

## 未决项（本窗登记）

1. **帧宿主接线未接**（沿注记二未决4）：`FxEnvState::advance_frame` 无调用点；dt 源 [CGameUI+0x238] IdleTick 累计（E-0231 事实G），归帧宿主建模窗。
2. **病态输入沿留**（注记二口径）：ASL≤0／非有限 len／截断后 n<2 引擎行为未取证——`advance_record` 对 None 不写猜测分支（相位已推、余段不动、脏位保持），登记为产品显式口径。
3. **跨记录共享缓冲的容量演化**（U 向量只单记录）：多记录共享 0x6fbf16a8 时 resize 精确配额的逐帧演化未取证；产品 Vec 语义按单记录向量等价承载，多记录面归下一取证窗（如需）。
4. **同族 RNG 槽语义归属**（EV3 B 沿留）：0x6fbe3f74/3f94/4044/610c/6dc4 五槽仅登记 init 站/种子，未逐归属。
5. **SetA/SetB/AvgSegLen 记录方法 setter**（置脏站图三站）：引擎内部方法、产品无公开调用面——未落码，归后续如需。
6. 消费注记二未决⑥ E11（光照读数接线）与 E13（贴花复用表弹压半边）非本窗面，各自归对应任务。

## 验证结果

- 开工：git log 核号（开工 HEAD=ecc71e74；班中共享文档有 menu/PreloadGen 两消费窗在途编辑，blob 按归属另建）；War3.exe/Game.dll sha256 certutil 实跑＝E-0313 档头一致；`python -I scripts/window_stage.py sentinel --fix`＝SENTINEL: clean；EV3 双探针复跑 emu **37/37**＋static **76/76** EXIT=0（PASS 37 行与在档摘要同序全等、正文块逐行全等；裸跑 `print(out)` 追加尾空行＝机械流差异，非内容漂移）。
- 消费期定谳两则：①`e0313c-fxenv-ev3-emu.txt` U.frame1-rng 行注释「两代各 3×(n−2)=9 步」与 n=10 矛盾——按 RNG 步进模型机械对拍定谳＝注释笔误，钉值 {0xd050bd26,0x78b07c08}/{0x05e9f8ce,0x18641444} 与每代 24 步×2/3 代全链一致（勘误候选登记归取证窗，不改证据原文）；②首轮 e0313c 5/6 红＝测试自身把累计审计轨迹 `advance_order_log` 断成 `is_empty`（销毁前三帧已入账；产品码无涉）修为「长度不再增长」后 6/6。
- 定向套件（隔离树 git archive HEAD=ecc71e74＋本窗文件叠加、独立 CARGO_TARGET_DIR、testdata Junction；实际输出）：
  - **battle_fx_env_e0313c（新套件 6/6）**：`running 6 tests … test result: ok. 6 passed; 0 failed`（E12 开局 {0,0}＋init(0) 模型＋T3 残留 18 步复现／F 五向量钉 0x3f4ccccd·0x3e9999a0·清 0·NaN·0xbe99999a／U 三帧全链逐位：10 点 blend＋UV 20 对＋索引字 0..19＋verts_b 全零＋RNG 钉值两帧＋缓存命中 canary 保留＋点 0 锚定／M 逆序 [slot2,slot0]＋旗跳＋dt 0.25 位型／置脏站图 Create·Move 置脏·SetColor 不置脏／Duration 多帧位型不变／advance_frame 入口联动）。首跑红（上①）修复后复跑同 6/6。
  - **battle_fx_env_e0313b 8/8**（E12 段改写后旧锚全保持：T3 段点 8＋8 点逐位＋RNG 末态 {0xee721ed6, 0x34708874} 等）。
  - 同域回归：`battle_fx_env_e0313` **8/8**、`jass_rng_core_e0253` **15/15**、`native_coverage_audit_e0211` **15/15**（TEST_EXIT=0；零 native 表变动，armed 两表读数与 BOOLEXPR-3 终态同值）。
  - `cargo check -p war3 --all-targets` **EXIT=0**（check2.log 36.04s；warning 均为既有面，本窗四文件零新增）。
  - `rustfmt --edition 2021` 四文件过（lightning.rs／mod.rs／battle_fx_env_e0313b.rs／battle_fx_env_e0313c.rs）。
  - `evidence_index_format`：隔离树（HEAD＋本窗 EVIDENCE/TRACKS 两 blob 叠置）**5 passed / 0 failed EXIT=0**（blob 三替换模式在 HEAD 字节各恰命中 1 次预验后叠置）。
- **全量未跑（多窗口令 2026-12-05）**。零 REA job、零 War3.exe 启动/attach、零运行期探针、零新 E-ID。

## 收班

- **提交**：fecc6ca7f3f7（files changed=9 回读核对＝4 码/套件件〔lightning.rs＋196/−23、mod.rs＋17、battle_fx_env_e0313b.rs＋19、新套件 battle_fx_env_e0313c.rs 478 行〕＋任务记录＋台账 R126 节＋e0313.md 消费注记三＋EVIDENCE/TRACKS 两 blob 行，+783/−25 零卷入他窗件）。共享三文档走 BLOBFILE（EVIDENCE.md/TRACKS.md 基收班 HEAD ce621775、台账基 HEAD 纯 LF blob 仅含本窗追加段；SKIP-WORKTREE-SYNC 三条＝盘面含他窗在途编辑不回写，他窗行留盘面零损失）。行尾守卫实案＝台账盘面混合行尾被守卫拒一次（HEAD 纯 LF 而盘面 autocrlf 检出形＋本窗 LF 追加＝混合），按守卫指引自 `git show HEAD:` 字节重建 blob 后过。
- **验证终数**：battle_fx_env_e0313c **6/6**；battle_fx_env_e0313b **8/8**；battle_fx_env_e0313 **8/8**；jass_rng_core_e0253 **15/15**；native_coverage_audit_e0211 **15/15**；`cargo check -p war3 --all-targets` **EXIT=0**；rustfmt 四文件过；`evidence_index_format` 隔离树（blob 自收班 HEAD ce621775 重建叠置，班中 HEAD 前移三窗后重放）**5/5 EXIT=0**。**全量未跑（多窗口令 2026-12-05）**。
- **号位**：**R126**（追加前重读台账末节＝R125 核定；班中落库三窗 c9b28e9c〔菜单〕／ddbd516b〔E-0221 消费〕／ce621775〔SELCFG-W〕均未占对局台账轮次）。
- **收尾清理**：隔离树 testdata Junction 先摘→tree＋独立 target 删除；`.local/fxenv-w4/` 留小档（build_blobs.py／commit-msg.txt／blob-EVIDENCE.md／blob-TRACKS.md／blob-LEDGER.md／双探针复跑日志与各套件日志）作账目复现记录。零 REA job、零 War3.exe 启动/attach、零运行期探针、零新 E-ID（EVIDENCE 末号仍 E-0336）。
