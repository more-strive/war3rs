# 后续并行开发提示词（2026-12-01 第八批）

用途：用户复制到独立开发窗口。本文件是派工建议，不代表实际认领，不启动窗口或 REA job。启动时必须重新核查最新 HEAD、证据与认领，已完成部分不重做。路径均相对仓库根 `d:\code\GameCode\war3rs`。**快照：origin/main＝本机 main＝`839fe885`（2026-11-30 深夜，已推送同步），工作树净。代码面＝第 73 轮（`dd315676`，Logo 落屏）＋`11db1a23` 新增语料测试件（`tests/menu_corner_layers_e0306.rs`，纯测试）＋两笔纯文档；其后 `crates/` 零变化。最近全量门＝第 73 轮 312 块 3157 passed／0 failed／0 ignored、build EXIT=0（`gate-test-73a.log`；日志机别见前须知）。**

前件＝`parallel-development-prompts-20261130b.md`（第七批，未入库）：M5（菜单取证，`ff086602`＋复验窗 `a8cd68c2`）、B5（对局取证 R39，`c45b49c4`）、W8（世界渲染取证 w44⑦，`3a460529`）三窗已落地；候选池里的「Logo 落屏写码窗」也已被第 73 轮（M6，`dd315676`）消费；用户目测第 73 轮包报新缺陷「按钮背景色不连贯＋黑框」→ 第 74 节（M7 取证，`11db1a23`）登记 E-0306。三条线的下一刀全部回到写码/取证续窗，见本批。

## 派工前须知（本节不贴给窗口）

**四份派工档未入库**：`parallel-development-prompts-20261128.md`、`parallel-development-prompts-20261130.md`、`parallel-development-prompts-20261130b.md` 与本文件。按 `3b38219c` 先例，可由你直接提交或随首个收班窗一并入库。

**为什么是这三个窗**

- B6 是对局台账 R39 写明的「下一刀＝写码」：E-0250 增补六交出了「单位行走落码契约」C18..C23（含三场景真字节向量），纯消费。
- W9 是世界渲染台账 w44⑦ 写明的「下一窗入口＝写码」：E-0300 增补九把「仍缺」①–⑧全部闭合，四项销案＋阴影掩码数据面可落（呈现仍阻塞，本窗不落呈现）。
- M8 是菜单台账第 74 节写明的「下一入口＝取证续窗」：E-0306（你报的「按钮背景色不连贯＋黑框」的根因面＝角层面板缺失＋正交域错位）的未决①②（三层装载词表来源／请求体语义）闭了才能落「角层按屏选序列＋正交域 UI 0.8×0.6」写码窗；同轮还登记了与 E-0304 增补六的四处相抵待裁。
- 菜单线主阻塞不变：原版同相位、同宽高比机械对拍（须他机或你手动）。第 72 节复验窗已把对照口径勘正（参考取中央 4:3 裁剪；残差=1.03–1.04×），对拍口径材料在档。

**并行约束**

- B6 与 W9 同在主目录改 `crates/`：文件面零交集（B6＝`world_runtime/`＋`world_entry.rs`；W9＝`render/terrain_*`＋`bin/game_client/` 入口），cargo 构建目录锁串行属正常，对方半成品会让你的 check／test 报不属于自己的错——两窗正式数（全量 test 与 build）一律在隔离树上取（`git archive` 最新 main＋本窗文件叠加，放 `.local/` 下，testdata 用 Junction）。想省成本先开 B6，收班后再开 W9。
- M8 零 `crates/` 触碰（语料测试可加）、不构建，与 B6／W9 零文件交集，三窗可同时开。
- M8 若与 B6／W9 同开：共享文档只有 `docs/EVIDENCE.md`（不同行）与 `docs/TRACKS.md`（不同句）；台账各归各窗不互改。

**环境与跨机**

- REA 共享桥预计是冷的——本批零桥可行（B6/W9 纯消费不需桥；M8 走 capstone＋uc_emu32，先例 `probe_e0250h_walk_emu.py` 的替身做派）。不需要预热；桥若被预热，M8 可补投待桥项（Ghidra 伪码/xrefs）。
- 本机在盘的脚本底子：`.local/b1-motion-ev-20261126/`、`.local/battle-motion-*20261126/`、`.local/j-motion-wire-20261126/`（B6）、`.local/w44g/`、`.local/menu-submit-ev-20261130/`（M8/W9）。**跨机**：`.local/menu-r72-20261130/`（第 72 节复验窗与 E-0306 分类脚本 `cmp74.py`／`cmp74b.py`）不在本机——M8 若需分类图复用，先在本机重写同类脚本（做法在 E-0306 事实①有载）。全量门基线日志 `gate-test-73a.log` 的机别未核——各窗以自己的实跑为准，不拿日志哈希当基线。
- **E-0305 基线作废仍生效**：第 39–68 节贴图相关像素读数不可比，以第 69 轮后为准；w41 三图帧哈希按新钉值（`b249cb14…`／`17fd8e4e…`／`a18ee1b3…`）。

## 公共纪律（不贴，在记忆里）

同第七批：公共段是项目记忆 `war3rs-window-common-prompt`，窗口任务段开头带一句引用。他机没有这条记忆，拿到他机开的窗口仍需贴全文。

## 第八批（现行；三窗可同时开，B6/W9 同开时正式数走隔离树）

### B6：对局线·写码（消费 E-0250 增补六 C18..C22：单位行走每帧步进＋位置读穿＋不挂再施加＋放置钳制写回）

```text
你是 B6 窗：纯消费写码，对局线运动域——消费 E-0250 增补六的落码契约 C18..C22：单位行走每帧步进链、三场景真字节向量回归、位置读穿单一源、单位行走不挂再施加、放置链钳制后写回。零 REA job、零 War3.exe 启动。任务记录=.zcode/plans/battle-unitwalk-consume-<开工日期>.md。

开工前先完整读项目记忆 war3rs-window-common-prompt（窗口公共纪律：身份核对、开工流程、查库、REA 桥、构建环境、多窗构建、提交、验证与收尾）并照做；本机路径 C:\Users\Administrator\.zcode\cli\memories\projects\war3rs-c77917f49ec1234c\memory\war3rs-window-common-prompt.md。找不到这个文件就停下报告用户，不要凭印象补纪律。

## 背景
R38（7e5f4acd）落了 C11..C17（地图域矩形真值、适用范围收窄等），登记三件沿留：路径带每帧步进体未转录、产品链首次中途到期后逐帧再施加（引擎节拍未证）、放置链邻位搜索与碰撞调整未取证且终值未写回。R39（c45b49c4，e0250.md 增补六）把这三件全部取证闭合：每帧步进体＝FUN_6f116ee0（经 FUN_6f1189a0←FUN_6f1188a0←帧更新 FUN_6f1071d0），到点判定与速度积分限速转向在 FUN_6f11c320（FUN_6f11b060／FUN_6f11cfd0），装速再锚定 FUN_6f11c570；单位行走全程不经发射分派（再施加两通道负结论）⇒ 对 R38「逐帧再施加」判定＝不相容；放置链第⑤步终值写回站钉死。R39 之后对局零提交。本窗只消费增补六「落码契约」C18..C22；C23（寻路层）是阻塞登记不落。

## 先读
docs/evidence/e0250.md 增补六全文：事实AF..AM（步进体逐句、路径层身份与台内退化态、下单链与 FUN_6f118440 的 this、再施加族四直调站分类、放置链逐句、问题④可落部分）、勘正候选 24..28、**「落码契约」C18..C23（写码窗入口段的骨架与验收口径逐字照办）**、「可落码分支／仍阻塞分支」表、未决项七条、适用范围段；evidence/summaries/e0250h-walk-emu.txt（C19 验收向量的产物，探针 probe_e0250h_walk_emu.py 可复跑）与 e0250h-walk-asm.txt；消费注记六（R38 的 C16 二阶效应、勘正候选 20..23、未接项 1–9——只引用不重裁）。
任务记录 .zcode/plans/battle-motion-mapdomain-20261130.md（R38）、battle-motion-pathev-20261130.md（R39）；对局台账 R38–R39。
项目记忆（与公共纪律同一目录）：war3rs-b5-motion-pathev-r39-20261130（C18..C23 的窗主定调与坑）、war3rs-t1-motion-ev2-r37-20261127、war3rs-j-motion-wire-r36-20261126、war3rs-verification-scope-focused。
代码（动手前先读；行数以当前文件为准）：crates/war3/src/world_runtime/ 下 motion_chain.rs（MotionChainCells／MotionChainRow）、motion_provider.rs、motion_dispatch.rs、motion_supply.rs、motion_angle.rs、motion_values.rs、motion_mapdomain.rs（R38 新增）、motion_wire.rs（挂接段）、motion_exec.rs（弹道核，模块头「适用范围」＝C14 口径，不碰行为）；world_entry.rs 的挂接段与运动接口段；softfloat.rs（soft_mul/add/sub/div/rcp/sqrt——C15 已落的原语，复用）；world_runtime/pathing.rs 与 movement.rs 的 PATHING_PENDING。测试：tests/motion_truth_e0250、motion_chain_e0250、motion_wire_e0250、melee_parity_e2e_b8、unit_cmdexec_e0250、motion_g_e0284。

## 落码范围（只认契约，值全出自增补六）
1. **C18 单位行走每帧步进**：新建子模块（名称按职责定，如 motion_walk.rs）——每运动单位持 provider 状态 {base, vel, anchor_t, anchor_f, facing, cap=[P+0x88], accel=[P+0xb4], radius=[P+0xb0], maxturn=[P+0xb8]=0.4, gate=[P+0xbc]=1.2} 与簇记录 {aim, spd, hdg, flags}，全部在 provider 域（世界÷32）。六步逐字照契约：syn/pos → spd/rec.hdg → 到点判定（d=aim−pos、dist、diff=fold(angle(d)−rec.hdg)、|diff|≥2e-7 折零；[P+0xda] bit0 或 dist≤radius ⇒ 到点支：spd=0、清路径、速度归零、记录旗 0x10000／0x20000、本帧不再积分）→ 取瞄点 aim'（路径层未还原前＝下单目标，C23 接口）→ 簇内 T=min(各成员 spd) → 装速与再锚定。原语口径：fold 只折一次且 ±π 不动；angle 值域 [0,2π)；速度累加基数是 |vel|。软浮点走在库原语（C12/C15）；angle 的 acos/cos/sin 三原语位级模型未建——逐位相等不保证（见验收）。
2. **C19 三场景回归**：直线（到点帧 103、停止位型 c5f2b667/44c3ffbc、每帧 +4.75）、原地转向（前 5 帧每帧 −0.4）、速度渐升（第 5 帧触上限 5.9375）——预期值以 evidence/summaries/e0250h-walk-emu.txt 为准不手抄；验收口径＝数值容差（位置 ≤0.10／速度 ≤0.0355／朝向 ≤0.006 rad，按 C19 所列分场景）＋速度位型逐帧逐位相等。
3. **C20 位置读穿单一源**：产品单位位置读取改走「由 provider 现位实时算」的读穿函数（世界位置＝(base+vel·(now−anchor_t))·32+[Agile+0x6c/0x70]），所有消费方经同一函数取位置，不存副本；UnitRecord.x/y 的读方改造按现状消费面逐处接（脚本侧／HUD／场景仍读放置事实的站点——消费注记五的核对表——凡运动链在管的单位改走读穿，不在管的保持，审计行如实报两数）。
4. **C21 不挂再施加**：单位行走的实现不得挂「再施加」；R38 的逐帧再施加承载改标只属弹道核（motion_exec.rs 注记一句，行为不动）；UnitWalkUnclosed 类注记指向增补六。
5. **C22 放置链可落码部分**：⑤终值写回＝放置后坐标才是单位位置的来源（期望位置经钳制后写回描述块）；域外放置的钳制结果可落。③格架吸附与②邻位搜索单位支＝阻塞不落（足迹图样数据未取得、FUN_6f11b410 未转录）——登记未接项。
6. 挂接：新行走链在 motion_wire.rs 的装配期挂接里对账接入（对账式，不新增阶段）；入口审计行报「世界里可移动单位数／运动链里单位数／行走链里单位数」三数。

## 验收（预登记；先写测试后写行为码）
- 新套件按 C19 三组向量逐帧对拍（直线 104 帧、转向 30 帧、渐升 6 帧；速度位型逐位）；到点帧 103、帧 104 簇清空。
- 既有向量全保持：V-M1..V-M8、R35 的 27 个新增向量、R38 的 C11/C12/C15/C16 向量、motion_wire_e0250 4/4、melee_parity_e2e_b8 4/4（含 b8_motion_position_chain_real_map——注意：该测读位置若走旧放置事实，按 C20 改造后仍须逐位同值，用「读穿函数对未在管单位回退放置事实」的口径保持）。
- 审计行三数相等（可移动／运动链／行走链）＋地图域矩形四值（R38 既有）。

## 红线
- 契约外的值一律不填：寻路层（A*、航点切换、预算）＝C23 阻塞不落，瞄点恒取下单目标并注明接口边界；多成员簇的散布/质心（FUN_6f117f00／FUN_6f116640）未逐句，T=min 之外不猜；放置链邻位/碰撞不落；[Agile+0x7c]／'umvs' 列映射／'e~jp' vt+0x18／数组头登记站保持未接。
- 不碰 motion_exec.rs 的弹道核行为（C14 适用范围不变——本窗只允许其注记改标）。
- 逐位相等只在速度位型上主张；三角依赖量按 C19 容差口径，不虚报逐位。
- world_entry.rs 与 motion_* 是多窗高频共享文件：开工与每次提交前 git diff 看有无他窗在途 hunk，只提交自己的增量。超 1000 行文件（world_entry.rs 1932 行、motion_chain.rs 1338 行）新增逻辑落子模块。

## 文件面
crates/war3/src/world_runtime/ 新增 motion_walk.rs（或按职责拆两件）；motion_chain.rs／motion_provider.rs／motion_wire.rs 只改挂接与接口段；motion_exec.rs 只改注记；world_entry.rs 只改挂接段与运动接口段；softfloat.rs 不动（原语已在库）；测试落新文件，既有运动相关套件只做必要最小改动。不碰：world_runtime/attack_*.rs 与 e0257.md、render/、menuflow/、bin/game_client/、blp/（世界渲染写码窗 W9 的文件面）、tick_exec 域与运动无关段。

## 验证
定向套件（新测试、motion_truth_e0250、motion_chain_e0250、motion_g_e0284、unit_cmdexec_e0250、motion_wire_e0250、melee_parity_e2e_b8、evidence_index_format）＋cargo check --workspace --all-targets＋单文件 rustfmt。正式数（全量 ./war3rs.ps1 test 与 build）在隔离树上取（W9 同开时主目录会混入它的半成品——报错先看是不是它的文件，不代修）。基线：代码面 839fe885（＝第 73 轮＋纯测试件），第 73 轮全量 312 块 3157 passed／0 failed／0 ignored、build EXIT=0；以自己隔离树实跑为准。

## 账目
docs/evidence/e0250.md 文末追加消费注记七（C18..C22 逐条落点、验收结果、未接项清单、C21 对 R38 二阶效应的改写落地）；docs/EVIDENCE.md 的 E-0250 行只改开发列；对局台账追加一节（轮号按收班时末节顺延，预计 R40）；docs/TRACKS.md 的 TR-BATTLE 已落码行、待取证②、前沿行①与「台账末节索引」对局行（入口候选清单按勘正候选 26 作废的一句一并改述）。共享文档提交前重取 HEAD，只动自己那一句。
```

### W9：世界渲染线·写码（消费 E-0300 增补九 F 节：四项销案＋阴影掩码数据面；呈现仍阻塞不落）

```text
你是 W9 窗：纯消费写码，世界渲染线——消费 E-0300 增补九「F 落码契约」：CliffSkirt（空操作）、ShadowProjection（掩码贴图数据面）、CliffReplacePost（空操作段）、CliffDevicePath（调用边界抽象）、CliffTypeTexture（旗标位命名＋缺省桶色），把 w44⑥ 新登的五个结构化 Unsupported（DrawGap 占位）逐项换成真实操作或销案。零 REA job、零 War3.exe 启动。任务记录=.zcode/plans/worldrender-cliffskirt-consume-<开工日期>.md。

开工前先完整读项目记忆 war3rs-window-common-prompt（窗口公共纪律：身份核对、开工流程、查库、REA 桥、构建环境、多窗构建、提交、验证与收尾）并照做；本机路径 C:\Users\Administrator\.zcode\cli\memories\projects\war3rs-c77917f49ec1234c\memory\war3rs-window-common-prompt.md。找不到这个文件就停下报告用户，不要凭印象补纪律。

## 背景
w44⑥（e523ff04，W7）把 E-0300 增补八 E 节 1–8 落成 terrain_cliff_band／terrain_cliff_draw（放置·变换·吸附·重放置前三段＋设备调用边界上的发射序），带不入呈现；注册表 GEOSET_UNSUPPORTED 12→15，新登五项各对「仍缺」。w44⑦（3a460529，W8）取证班把「仍缺」①–⑧全部闭合（E-0300 增补九；G 节销案表）：CliffSkirt／CliffReplacePost／CliffDevicePath／CliffTypeTexture 可落码（裙边与重放置上传段＝空操作＋审计）；ShadowProjection 落数据面（掩码贴图内容＋几何/UV＋调用序），**呈现仍阻塞**＝投影 pass／回退绘制的设备状态（混合、纹理环境、深度）未取证。本窗只消费 F 节；带是否入呈现由取证班（候选池）闭后再定，本窗不落呈现、不宣称外观。

## 先读
docs/evidence/e0300.md 增补九全文：A 裙边体（门 [0x6fb6a5f0] 盘面 0 恒早退；A3 生成式备查）、B 阴影掩码贴图子系统（记录/创建、填充式 texel=LUT[B+0x100·(ctx+0x21e0≠0∧(A&0x10))]、四表 LUT 与 [FogOfWar] 色源、标脏规则、投影 pass 编排 B9、回退门 B10、块级 quad 源 FUN_6f740ac0＋FUN_6f718400）、C 重放置后处理（三体尾跳 thunk、FUN_6f741770 本体、FUN_6f73f580 恒不上传、FUN_6f73f430 备查）、D 设备层调用边界（格式 (0,2)/(0,3) 语义、mode 映射表 DAT_6fb66d8c、FUN_6f705120 线框不可达、逐块灯色 D9）、**F 落码契约（逐字照办）**、G 销案表、H 验收向量、I 未决（取证侧）、K 勘正候选；**方法注：转录增补九各式时以 evidence/parsers/e0300-w44g-models.py 的可执行式为准，不以文字式为准**。
evidence/summaries/e0300-w44g-cliffskirt-probe.txt（H 节对拍面 32 节；复跑 python -I -X utf8 evidence/parsers/e0300-w44g-cliffskirt-probe.py --check）；evidence/summaries/e0300-w44f-cliffband-probe.txt（w44⑥ 既有钉值）。
任务记录 .zcode/plans/worldrender-w44g-cliffskirt-ev-20261130.md（W8）、worldrender-cliffband-draw-20261130.md（W7，含「后续消费接口」）；世界渲染台账 w44⑥⑦。
项目记忆（与公共纪律同一目录）：war3rs-w44g-cliffskirt-ev-20261130、war3rs-w44d-cliffband-20261126、war3rs-zero-bridge-probe-lessons、war3rs-verification-scope-focused。
代码（动手前先读）：crates/war3/src/render/terrain_cliff_draw.rs（cliff_face_plan／shadow_projection_plan／DrawGap::registry 占位）、terrain_cliff_band.rs、terrain_geoset.rs（GEOSET_UNSUPPORTED 注册表现 15 项）、terrain_cliff_types.rs／terrain_model_load.rs／terrain_cliff_model.rs（只允许对账直接补丁）、bin/game_client/main.rs 对局入口 SCENE-CLIFFBAND 审计段。测试先例：tests/render_terrain_cliff_band.rs、render_terrain_geoset_e0300.rs、render_terrain_geoset_source.rs（w41 新钉值）、render_terrain_model_load.rs、render_terrain_cliff_types.rs、render_terrain_gpu_e0212.rs。

## 落码范围（只认 F 节 1–5，逐字）
1. **CliffSkirt**：空操作——对每个条目不得产生任何设备事件、不得分配；审计行记 `skirt=gate0`。A3 生成式与 H 三图向量只作备查不实现（除非日后证据显示门值可变）。**不得以「补画」名义在门=0 口径下发射裙边。**
2. **ShadowProjection（数据面）**：记录与创建（每块 {col,row,tex,ctx}，FUN_6f72abd0 全量重建语义、纹理 16×16、旗标 0x01|((色深&1)<<5)、回调 0x6f743e80；创建站只落两链有静态引用的两处宿主，另两宿主 I8 两通道零引用——登记不落）；像素填充式（A＝全局 ShadowPixel 字节网格、B＝脏窗字节、32bpp/16bpp 两形、ctx+0x298≠0 只报行字节）；四表 LUT 生成器（色源 [FogOfWar] 10 键 dword、渐变式 B4；验收＝摘要 I1 的 20 行 sha256）；标脏（块级恒整幅＋像素矩形→块集 B5 式＋ctx+0x21e0 变更全标）；投影 pass 编排数据（门 ctx+0x970&0x80∧可见、调用序 B9、块级 quad 位置/法线 FUN_6f740ac0 与 UV/索引 FUN_6f718400 逐式）；回退门 B10 式。**阻塞不落：投影 pass 与回退绘制的设备状态（混合/纹理环境/深度）——只落数据面＋审计行（I2），不接呈现。**
3. **CliffReplacePost**：bit0 支全序（FUN_6f741770→法线刷新→FUN_6f740ac0(块,1) 含级联→FUN_6f71f370→FUN_6f73f750→FUN_6f718400→FUN_6f7160f0→FUN_6f7178d0→清 bit0），FUN_6f73f580 段＝空操作并审计 `replace-upload=off`；FUN_6f73f430 备查不落。
4. **CliffDevicePath**：调用边界抽象——set_vertex_format／emit_vertex_stream／draw_indexed／bind_texture／bind_device_buffer／end_batch／select_light_cell；格式 (0,2)=ctx+0x224:=0、ctx+0x228:=2，(0,3)=带色交织；mode→GL 枚举表 DAT_6fb66d8c=[0,1,3,4,5,6,0]；指针为 0 ⇒ 步长清 0；conv≡0、线框路不落（审计 `wire=unreachable`）、已上传支不落；逐块灯色取点式 D9。
5. **CliffTypeTexture**：旗标 0x11 位命名（bit0–1 过滤档 1、bit2 S 重复、bit3 T 重复、bit4 单层、bit5 16bpp）；缺省纯色桶 0xAARRGGBB 通道序（字节 2=R、1=G、0=B、3=α 再换 0x6fa54518[t]）；纯色纹理 8×8、旗标 (色&~0x3e)|1。
注册表处置按 G 销案表：全闭合四项销案；ShadowProjection 改述「数据面已落、呈现阻塞（设备状态未取证）」；既有 12 项不动。
接进 game_client 对局入口：SCENE-CLIFFBAND 审计行扩列（skirt/replace-upload/wire 三审计值＋掩码贴图块数）。

## 验收（预登记；先写测试后写行为码；预期值全部探针机械生成，不手抄）
- 新套件对拍 H 节：LUT 20 行 sha256（Rust LUT 生成器）；门=0 调用 2405／3182／2192 次零事件；块级槽 UV·索引·节点 UV 40 块；脏块 84 矩形；回退门 32768 例抽查按探针口径；GL 上传参数按探针钉值。
- 既有钉值保持：w44f 四份规范串 sha256、BootyBay flat 10313、oracle hash 14a5b31f…、w44② rebuild=refs2／nonE 4265／4360／25 角、w41 三图帧哈希**新钉值** b249cb14…／17fd8e4e…／a18ee1b3…；BandIssue::BoundaryPayload 的 Pending 法线标记（190／247／957 顶点）保持不钉。
- Booty Bay headless smoke 的 SCENE-CLIFFBAND 审计行＝探针钉值整行。

## 红线
- 呈现不落：任何把掩码贴图/投影 pass 接进合成帧的改动都不做——设备状态（混合/纹理环境/深度）未取证。
- 裙边与重放置上传段是「引擎恒早退」的忠实转录，不是功能缺失；不得按 A3 备查式补画。
- 未证层不猜；转录一律以 e0300-w44g-models.py 可执行式为准；W8 勘正候选（K 节）只引用不重裁。
- render/mod.rs 曾被整文件翻过行尾，按它既有行尾写；超 1000 行文件（terrain_geoset.rs 1738 行）只改注册表与调用点。

## 文件面
新增 render/terrain_cliff_shadow.rs（掩码贴图/LUT，名称按职责定）；terrain_cliff_draw.rs 占位换真实操作；terrain_cliff_band.rs 只允许对账直接补丁；terrain_geoset.rs 只改注册表与调用点；bin/game_client/main.rs 只改对局入口装配与审计段；render/mod.rs 只加 mod 声明。不碰：render/anima.rs 与 anima/、model3d.rs、model_shading.rs、layer_anim.rs、drawpass.rs、geoset_anim.rs、menuflow/、blp/、model.rs（第 63–69 轮菜单线产物）、world_runtime/ 与 world_entry.rs（对局写码窗 B6 在途）。测试落新文件。

## 验证
定向套件（新测试、render_terrain_cliff_band、render_terrain_geoset_e0300、render_terrain_geoset_band2、render_terrain_model_load、render_terrain_cliff_types、render_terrain_gpu_e0212、render_terrain_geoset_source、evidence_index_format）＋cargo check --workspace --all-targets＋单文件 rustfmt。正式数（全量 ./war3rs.ps1 test 与 build）在隔离树上取（B6 同开时主目录混入它的半成品——报错先看是不是它的文件，不代修）。基线：代码面 839fe885，第 73 轮全量 312 块 3157 passed／0 failed／0 ignored、build EXIT=0；以自己隔离树实跑为准。

## 账目
docs/evidence/e0300.md 文末追加消费注记八（F 节 1–5 逐条落点、注册表销案清单、审计行、未接项＝设备状态/脏后重传/0xa0 槽/两宿主）；docs/EVIDENCE.md 的 E-0300 行只改开发列；世界渲染台账追加一轮（轮号按收班时末节顺延）；docs/TRACKS.md 的 TR-RENDER 待取证②、前沿行②与「台账末节索引」世界渲染行。共享文档提交前重取 HEAD，只动自己那一句。
```

### M8：菜单线·取证（E-0306 未决①②：三层装载词表来源＋序列请求体语义；四处相抵裁定回写）

```text
你是 M8 窗：纯取证，菜单像素面——闭 E-0306 的未决①②（三层装载的词表来源／序列请求体语义），把 E-0306 与 E-0304 增补六的四处相抵裁定回写，定稿「角层按屏选序列＋正交域 UI 0.8×0.6」写码窗契约。零 crates/ 行为码（语料测试可加）、零 War3.exe 启动/attach、零 REA job。任务记录=.zcode/plans/menu-layers-wordtable-ev-<开工日期>.md。

开工前先完整读项目记忆 war3rs-window-common-prompt（窗口公共纪律：身份核对、开工流程、查库、REA 桥、构建环境、多窗构建、提交、验证与收尾）并照做；本机路径 C:\Users\Administrator\.zcode\cli\memories\projects\war3rs-c77917f49ec1234c\memory\war3rs-window-common-prompt.md。找不到这个文件就停下报告用户，不要凭印象补纪律。

## 背景
用户目测第 73 轮包报「按钮的背景色不连贯，然后还有一些黑框也不对」并附原版截图；第 74 节（M7）取证定位＝角层面板缺失（面板 artwork 在 TopLeft/TopRightPanel-Expansion.mdx 的 `MainMenu Birth/Stand/Death` 序列才有，产品恒放 SEQS[0]=Death，该序列下面板件 G[02]–G[06]/G[08] 不可见）＋角层正交域错位（模型坐标域＝UI 0.8×0.6，产品 ortho(0,1,0,1) 缩小错位）。E-0306 给出胶合词表（mainmenu=6）、三层序列核、主菜单进场请求（核(4,2,旗0,{mainmenu,birth})→核(4,2,旗1,{mainmenu,stand})）与消费契约草案（未决①②闭前不落码）。E-0304 增补六 事实㊴「请求恒零匹配⇒恒 SEQS[0]」、契约 v5 第 3 条（角层域 [0,1]）与第 5 条（进主菜单＝角层 Death 尾帧保持）与 E-0306 相抵——按纪律，相抵裁定前两档都不作落码前提。本窗闭未决①②后，M9 写码窗才可开。

## 先读
- docs/evidence/e0306.md 全文（事实①–⑪、相抵四条、消费契约草案、未决①–⑤；探针 evidence/parsers/probe_e0306_layer_seq_ev.py、摘要 evidence/summaries/e0306-layer-seq-ev.txt 74/74）。
- docs/evidence/e0304.md 增补六（事实㊴㊳、契约 v5 第 2–5 条、未决 v7）——本窗要回写「相抵待裁」的两条。
- docs/evidence/e0233.md（消费注记四「角层正交」与增补节）；docs/evidence/e0302.md（CAnim 序列选择写体与时钟；落码契约「恒 SEQS[0]」的适用范围）；docs/evidence/e0216.md 事实④；docs/evidence/e0277.md 事实⑦；docs/evidence/e0223.md 事实②（精灵子件链）；docs/evidence/e0177.md（显隐极性）。
- 台账与任务记录：菜单台账第 70–74 节；.zcode/plans/menu-corner-layers-ev-20261130.md（M7 实录）、menu-submit-ev-20261130.md（M5 实录，帧路执行台做派）。
- unicorn 先例：evidence/parsers/probe_e0250h_walk_emu.py（R39 的真字节执行台——Storm 分配器与 isdigit 替身做派照抄）＋evidence/parsers/uc_emu32.py（先过 --selftest）。
- 项目记忆（与公共纪律同一目录）：war3rs-menu-m5-submit-ev-20261130、war3rs-menu-devstate-ev-20261130、war3rs-menu-m4-consume-devstate-20261130、war3rs-zero-bridge-probe-lessons、war3rs-unicorn-exec-channel、war3rs-hand-copied-formulas-need-mechanical-check。
- 我方代码（只读，判承载差用）：menuflow 的角层装配与正交（ortho_e0233 消费点）、render/model3d.rs 角层支、glue/spritelayers.rs。

## 要回答的问题（每问给出「可落码分支／仍阻塞分支」）
Q1 未决① 词表来源：沿装载器 FUN_6f2c2d10 的请求站（Background 0x6f2c2f3a／TopLeft 0x6f2c302b／TopRight 0x6f2c3105）走到媒体构造 FUN_6f1a16d0，裁定传给 FUN_6f186a90 的词表实参＝帧路现建表还是经事实⑥安装壳回退的胶合表。闭法：本机零桥 unicorn 真字节执行（替身做派照 probe_e0250h_walk_emu.py；从 CGlueMgr 构造→安装壳→装载器合成最小调用链，或按 FUN_6f1a16d0 的词表消费站反推单点）；台内不足（依赖装载期真实内存态）就写他机 unicorn 配方与运行期只读配方（读主菜单稳态两角层内容精灵序列字 [精灵+0x2c]／栈深 [精灵+0x34]），执行须用户另行批准。裁定后回写：事实⑧⑩⑪的请求是否命中胶合词表。
Q2 未决② 请求体语义：FUN_6f186590(精灵,&ids,(个数,旗))——多匹配时播哪个（先命中优先？最后命中？）、旗位 0／1 的语义（birth 旗 0／stand 旗 1 的对照＋FUN_6f2e9640 包装站的 id0=0 birth／id0=1 death）、接续登记 [glue+0x19c]/[glue+0x1a4]/[glue+0x1a0] 与回调 0x6f2aebe0 的触发条件、返回时长浮点的消费方。执行台至少覆盖：单命中、多命中、空表、旗 0/1 四例。产出「按屏选序列」消费契约定稿（在 E-0306 草案上改述：两层 Birth→Stand 接续、旗语义、区间内采样口径 E-0302 事实⑦）＋验收向量。
Q3 相抵回写（按 Q1/Q2 裁定）：E-0304 增补六 事实㊴「恒零匹配⇒恒 SEQS[0]」与契约 v5 第 5 条（Death 尾帧保持）的改述；契约 v5 第 3 条（角层域 [0,1]）按 UI 0.8×0.6 改述（z 向结论不受影响）；E-0233 消费注记四、E-0302 契约适用范围（限 Background）——他档原文不删，勘误候选表＋改述注记。
Q4 未决③④⑤（有余量再做）：FUN_6f33df20 宿主（启动注册站 0x6f028414 归属与被调时机）；0x6f2d7c70 虚表槽号与 RTTI 定名（E-0166 槽表对账）；33 站同构族的逐屏序列脚本表（为后续各屏铺路——至少把 Options／RealmSelection／MainCancelPanel 三屏的核站参数列全）。
Q5（有余量）第 72 节未决① 的产品侧半步：用自产包对本机（或按 readout 脚本口径）做逐部件消融定位天空带 +8…+17／物体带 −10…−6 到 geoset 级——只定位到件，Game.dll 侧材质/混合取证留下一窗。分类脚本 cmp74.py 在他机（.local/menu-r72-20261130/），本机重写同类脚本（做法在 E-0306 事实①）。

## 红线
- 相抵未裁前（Q1/Q2 出结论前）不以任何一方为前提往下推；裁了就两档都回写（E-0304 那两条由本窗写勘误候选/改述注记，原文不删）。
- 负结论须两个独立通道（字节级调用站扫描＋执行台）。读 asm 得出的式子一律 uc_emu32 真实字节对拍后入档。
- 运行期读数只写配方不执行；执行须用户另行批准并归他机（或用户当面批准的本机只读通道）。
- 不解释读数、不做视觉判读、不调参数、不重打预览包。零 crates/ 行为码（语料测试可加，落 tests/，加载函数只在 MPQ 缺席时 skip）。

## 方法
查库先行（docs/evidence/ 全文、evidence/summaries/ 与 evidence/ 下各 raw，不能只查 rawindex）。零桥 capstone（evidence/parsers/zero_disasm_cs.py／zero_disasm_func.py／zero_disasm_site.py；函数边界沿 probe_e0250e_cells.py 规则）＋uc_emu32 执行（帧路对象挂真实 vtable 的做派照 M5：合成帧＋单节点效果链）。脚本入 evidence/parsers/，摘要入 evidence/summaries/，双跑同哈希。桥若被用户预热，再补 Ghidra 伪码与 xrefs（待桥项）。

## 产出
docs/evidence/e0306.md 文末追加增补节（Q1/Q2 定谳、消费契约草案定稿＝M9 写码窗入口、未决③④⑤处置）；docs/evidence/e0304.md 文末追加勘误/改述注记（事实㊴、契约 v5 第 3/5 条）；docs/evidence/e0233.md 与 e0302.md 各一条勘误候选处置注记；docs/EVIDENCE.md 对应行只改增补列 token；菜单台账追加一节（轮号按收班时末节顺延，预计第 75 轮）；docs/TRACKS.md 只动 TR-RENDER 待取证①与前沿行①里对应句、TR-GLUE 选项页背景层一句（若涉）。交付写清「可落码分支／仍阻塞分支」与 M9 写码窗入口。

## 撞面
零 crates/ 行为码。并行窗 B6（对局写码）改 world_runtime/＋world_entry.rs；W9（世界渲染写码）改 render/terrain_*＋bin/game_client/——零交集。共享文档只有 docs/EVIDENCE.md、docs/TRACKS.md 与菜单台账：提交前重取 HEAD，只改自己那一句、只在台账文末追加；冲突就 fetch 后重放；台账轮号撞了按先落提交保号、后到让号。

## 验证
零行为代码不跑全量；改了索引行就跑 cargo test --workspace --test evidence_index_format 并须绿；新增语料测试单独跑绿。任务记录如实写聚焦口径。
```

## 候选池（不同时铺开，按需取用）

- **M9：菜单写码窗（M8 收班后开）**——消费 E-0306 定稿契约（角层按屏选序列＋正交域 UI 0.8×0.6＋区间内采样）＋E-0304 增补六契约 v5 第 2 条（雾作用域）与第 4 条（角层旗值表）＋消费侧勘正候选落地（产品过时注记：glue/spritelayers.rs 的 alpha 注记、menuflow/window.rs 与 render/model3d.rs 的合成站 z 域注记）。文件面预计 menuflow/＋render/model3d.rs（角层支），与 B6/W9 零交集。任务书待 M8 收班后按实际契约写。
- **对局线下一取证班（B6 收班后）**：路径层地图装载态（C23：航点切换帧、A\* 优先式与估值式、预算与调度表运行期初始化）、三角三原语（FUN_6f052db0／6f054090／6f0535a0）位级模型（逐位相等的前提）、多成员簇（FUN_6f117d10／6f117f00／6f116640）、放置链单位支 FUN_6f11b410 与足迹图样数据；勘正候选 24/25 归 E-0261 窗复核。
- **世界渲染下一取证班（W9 收班后）**：投影 pass／回退绘制的设备状态（呈现阻塞首项——混合、纹理环境、深度、FUN_6f0e3710 辅助纹理级）、脏后重传路径（I7）、0xa0 槽对象注册方（I8）、43 体待桥复采、运行期实值（增补九 J 他机配方）。
- **天空带/物体带逐部件归因窗**（第 72 节未决①，与 M8 的 Q5 同面不同深度）：产品侧消融定位 geoset → Game.dll 侧取证该件材质/混合/着色。分类脚本在他机。
- **Options 面板真矩形取证**、**Title 装配面取证**（排在 M8 之后——与第 74 节同地址邻域）、**菜单宿主分辨率落地＋同分辨率读数**（写码中等体量）：沿用第七批候选池口径。
- **原版同相位、同宽高比机械对拍**（常驻最高价值，须他机或用户手动）：第 72 节已把对照口径勘正（参考中央 4:3 裁剪＋稳态帧），配方材料在档。
- **小件**：E-0305 未决①–④（ijl15 面／tag5∧alpha 21 件／±1 LSB／残余台阶需原版观测）、E-0166 未决⑦（运行期）、E-0235 A2 残面（RIBB 绘制体）、E-0221 Storm!590 哈希核、TR-AUDIO 点击音标签源、TR-WIN E-0169 五项、TR-FONT E-0217/E-0294 未决、对局攻击域 E-0257 增补六沿留①..⑥（与 B6 不同时开——同改对局台账）。

## 总验收

- 写码窗（B6、W9）交付实际 API、证据向量、行为边界与真实 test/build 输出；正式数出自隔离树并注明基准；既有向量没有被改绿，被证据推翻的旧锚逐处注明依据；W9 的呈现面零改动。
- 取证窗（M8）交付「可落码分支＋仍阻塞分支」，每条结论带地址或实值出处；相抵裁定两档都回写；手写式子有执行台对拍记录；新探针与摘要双跑同哈希。
- 总控核对：Pending 没被抹掉、共享文档没有回退他窗的行、三本台账没有重号；`evidence_index_format` 套件绿。
- 本文件未授权提交他窗内容或跨窗代提交；用户复制并下达的任务提示词才构成对应窗口的任务。
