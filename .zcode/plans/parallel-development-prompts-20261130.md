# 后续并行开发提示词（2026-11-30 第六批）

用途：用户复制到独立开发窗口。本文件是派工建议，不代表实际认领，不启动窗口或 REA job。启动时必须重新核查最新 HEAD、证据与认领，已完成部分不重做。路径均相对仓库根 `d:\code\GameCode\war3rs`。**快照：origin/main＝本机 main＝`d85ceec7`（2026-11-29 23:08，已推送同步），工作树净。代码面＝第 69 轮（E-0305 消费刀含在 `d85ceec7`），全量门 308 块 3115 passed／0 failed／0 ignored、build EXIT=0（第 69 轮任务记录；基线日志在他机 `.local/pkg-analyze-20261128/gate-test-69b.log`，本机重跑取自己的数）。**

前件＝`parallel-development-prompts-20261128.md`（第五批）：M2＝菜单 R63–R65（`f508821f`…`b1376463`＋追刀⑤ `da7a5c5e`）已落地。其后菜单线又走四轮（R66 取证 `34676452`…`3ed25182`、R67 光照＋雾 `f94fc02f`、R68 RealmSelect `deaf582a`、R69 E-0305 `0917547c`＋`d85ceec7`），均在他机（RTX 3060）执行、已推送。第四批（`parallel-development-prompts-20261127.md`）的 B4、W7 两窗至今未开工——本批重发两段（按当前 HEAD 刷新基线与撞面，证据面未变），另新增菜单取证窗 M3。

## 派工前须知（本节不贴给窗口）

**两份派工档未入库**：`parallel-development-prompts-20261128.md`（第五批，内容已被第 63–65 轮消费）与本文件。按 `3b38219c`（第三、四批入库）先例，可由你直接提交或随首个收班窗一并入库。

**为什么是这三个窗**

- B4、W7 是对局台账 R37 与世界渲染台账 w44⑤ 写明的「下一刀＝写码」，证据已定稿（e0250.md 增补五 C11..C17／e0300.md 增补八 E 节），纯消费。第四批开出后一直没开，本批重发。
- M3 是菜单像素面当前残差的首选取证向量：第 67 轮落码后登记的残差候选②＝装载器 `FUN_6f2c2d10` 尾段 Color 偏好三通道施加链未闭（e0304.md 未决⑬）；连同设备态三项沿留（CULL 绕序／深度测试切换站／基态位 6）与选项页背景层显隐（第 67 节未决⑥），全部零桥可做，不依赖用户目测回执。
- 菜单线主阻塞仍是**用户尚未目测第 69 轮包 `42895e32…`**（水面闪烁修复＋全库贴图红蓝修正）。若你目测后报新缺陷，新缺陷优先于 M3 的既定目标——M3 任务段里写了中断处置。

**并行约束**

- B4 与 W7 同时在主目录改 `crates/`：cargo 构建目录锁让构建串行属正常，对方的半成品会让你的 check／test 报不属于自己的错。两窗正式数（全量 test 与 build）一律在隔离树上取（`git archive` 最新 main＋本窗文件叠加，放 `.local/` 下，testdata 用 Junction）。想省成本就先开 B4，收班后再开 W7。
- M3 零 `crates/` 触碰、不构建；与 B4／W7 零文件交集，三窗可同时开。
- 对局面文件自第四批（`2c9644ca`）以来零漂移（B4 任务段行号有效）；世界渲染仅 `terrain_cliff_model.rs` +4 行（第 63 轮连带二跟改 MaterialLayer 构造点，W7 任务段已注明）。

**环境**

- REA 共享桥预计是冷的——本批三窗全部零桥可行（B4／W7 纯消费不需桥；M3 走 capstone＋执行台）。不需要预热；想多一路 Ghidra 伪码再 `node D:/tools/rea-snapshots/rea-job.mjs --warm`（约 10 分钟）。
- B4 的脚本底子在本机在盘：`.local/b1-motion-ev-20261126/`、`.local/battle-motion-consume-20261126/`、`.local/battle-motion-ev2-20261126/`、`.local/j-motion-wire-20261126/`；W7 的 `.local/w44*/`。若拿到他机开窗，先确认本机已推送（已确认）再 fetch。
- **E-0305 基线作废**（对所有窗生效）：BLP JPEG 路四分量序修正（原序 (B,G,R,A)）后，第 39–68 节所有贴图相关像素读数、首帧哈希、对拍基线不再可比；w41 三图帧哈希已重钉为新值（e0300.md 消费注记补记）。任何以贴图载荷为载体的对拍以第 69 轮后为准。

## 公共纪律（不贴，在记忆里）

同第四批：公共段是项目记忆 `war3rs-window-common-prompt`，窗口任务段开头带一句引用。他机没有这条记忆，拿到他机开的窗口仍需贴全文。

## 第六批（现行；三窗可同时开，B4/W7 同开时正式数走隔离树）

### B4：对局线·写码（消费 E-0250 增补五 C11..C17：地图域矩形＋适用范围收窄）

```text
你是 B4 窗：纯消费写码，对局线——消费 E-0250 增补五的落码契约 C11..C17：把地图域矩形接到真值，把运动步进核的适用范围改标为弹道/驱动体。零 REA job、零 War3.exe 启动。任务记录=.zcode/plans/battle-motion-mapdomain-<开工日期>.md。

开工前先完整读项目记忆 war3rs-window-common-prompt（窗口公共纪律：身份核对、开工流程、查库、REA 桥、构建环境、多窗构建、提交、验证与收尾）并照做；本机路径 C:\Users\Administrator\.zcode\cli\memories\projects\war3rs-c77917f49ec1234c\memory\war3rs-window-common-prompt.md。找不到这个文件就停下报告用户，不要凭印象补纪律。

## 背景
R35（ad0a5eae）落了运动域真值，R36（586723d9）把运动链在世界单位集装配期挂接（world_runtime/motion_wire.rs 的对账式挂接，三站入链）。两轮留了同一个占位：地图域下界 [Agile+0x6c/0x70] 取值来源未证，产品缺省 0，审计行明示「占位」——负坐标目标会被钳到 0（Booty Bay 玩家 0 的单位在负 x 区）。R37（5d761364，e0250.md 增补五）把来源取证闭合了，并给出一条重要的适用范围勘正：现行步进核是弹道/驱动体的运动步进；单位行走在路径带（CLrPath 族），不以该核充当还原口径。R37 之后对局零提交——本任务面与立案时相同（对局文件自 2c9644ca 起零漂移，行号有效）。

## 先读
docs/evidence/e0250.md 增补五全文（事实Z 地图域下界、事实AA 世界↔provider 换算、事实AB 挂接输入对照表、事实AD 适用范围、勘正候选 15–19、「落码契约」C11..C17、沿留）与消费注记五（整合窗）；evidence/summaries/e0250g-agile-judgement.txt（判读摘要，逐条指向 e0250g-agile-asm.txt 的产物行号；产物十二节＝验收向量，12.3 缩放支、12.4 换算往返）；任务记录 .zcode/plans/battle-motion-wire-20261126.md（R36）、battle-motion-ev2-20261126.md（R37）、battle-motion-consume-20261126.md（R35 的 §3–§6）；对局台账 R35–R37。
项目记忆：war3rs-t1-motion-ev2-r37-20261127（C11..C17 的窗主定调）、war3rs-j-motion-wire-r36-20261126、war3rs-b2-motion-consume-r35-20261126、war3rs-verification-scope-focused。
代码：crates/war3/src/world_entry.rs（1932 行；wire_motion_units 约 600 行、运动接口段约 1319–1365 行：set_motion_cells／set_motion_domain_face／unit_position）；world_runtime/motion_wire.rs（535 行，模块头「地图域下界…不填；产品缺省＝占位，审计行明示」）；motion_chain.rs（1338 行；MotionChainCells 约 101 行含 map_lo_x/y，clamp_axis(target, cells.map_lo_x) 约 215 行只钳下界，MotionChainRow::DueTargetUnclosed 约 256/850/855 行，reset_station 约 953 行）；motion_provider.rs（AccelOutcome::ScaleToCapUnclosed 约 50/109 行）；motion_exec.rs（1459 行，模块头「未闭边界」）；motion_dispatch.rs、motion_supply.rs、motion_angle.rs、motion_values.rs；softfloat.rs（soft_mul/add/sub/div 约 162–259 行；soft_rcp 若已在库就复用，不在就按 FUN_6f053ff0 查表转录）；测试 tests/ 下 motion_truth_e0250、motion_chain_e0250、motion_g_e0284、unit_cmdexec_e0250、motion_wire_e0250、melee_parity_e2e_b8。

## 落码范围（只认契约，值全出自增补五）
C11 地图域矩形：{x_min=128·(Xfirst−256), y_min=128·(Yfirst−256), x_max=128·(Xlast−256), y_max=128·(Ylast−256)}，角坐标取地形点表首/末记录 dword0（X=dword0>>23、Y=(dword0>>14)&0x1ff）；钳制 clamp(x, x_min, x_max−32)、clamp(y, y_min, y_max−32)。先查库：产品里地形点表已有读取面（E-0249／E-0268／E-0298；在库锚值 Booty Bay 宽 193 高 97、首角 X=158/Y=206），找到就复用；找不到才在地图装载侧新增最小读取并注明出处。MotionChainCells 现只持下界——上界是钳制的另一半，一并供给。入口：挂接时随同供给（对账式，不新增阶段）。
C12 世界↔provider 换算（位级）：W2P＝软减下界→位型 ≥0x03000000 时指数域减 5，否则冲零；P2W＝指数域非零则位型加 0x02800000→软加下界。
C13 挂接输入对照：位置（输入同源；钳制部分随 C11）、速度（数据同源；不施加运行期钳制）、订单掩码（保持工程承载，注记「引擎创建时为门关」）、死亡旗（bit8 初值 0＝引擎值）、地图域下界（随 C11 供给）。入口审计行由「占位」翻为「已供给 (−12544,−6400)」。
C14 适用范围收窄（文档与注记面，不新增行为码）：motion_exec 模块头、相关测试名、journal 行名与对局台账口径改标「弹道／驱动体运动步进」；单位行走（CLrPath 族）＝待取证。
C15 缩放支：scale_to_cap(v, cap)＝k=soft_mul(cap, soft_rcp(soft_sqrt(soft_add(soft_mul(vx,vx), soft_mul(vy,vy)))))，v'={soft_mul(vx,k), soft_mul(vy,k)}；soft_sqrt 按事实AE.1 逐式（尾数部、整数开方 FUN_6f054340 的 16 轮逐位、指数部奇偶校正 0x3504f3）。软开方与整数开方是新原语，落新子模块并单独对拍。ScaleToCapUnclosed 撤。
C16 'e~jp' 到期消费第二支：清 comp+0x20 槽（条目置抑制位 0x10000）＋以 [entry+0x1c] 为事件码做一次监听者通知（记录八字段按事实AE.2）。DueTargetUnclosed 登记行撤；监听者 vt+0x18 的后续仍标未闭。
C17 motion_chain::reset_station 的 +0xc0／+0xc4 注记改为 provider 字段（行为不改）。

## 验收（预登记；先写测试后写行为码）
C11：Booty Bay → (−12544,−6400)…(12032,5888)、钳制上界 (12000,5856)；e2e 起点 (−8256,1568) 不被钳制；负坐标目标不再被钳到 0。
C12（产物 12.4，十点往返逐位相等）——x：−8256→0x43060000(134.0)｜12000→0x443FC000(767.0)｜−12544→0｜−12543.5→0x3C800000｜12032→0x44400000(768.0)｜0→0x43C40000(392.0)；y：1568→0x43790000(249.0)｜5856→0x43BF8000(383.0)｜5888→0x43C00000(384.0)｜0→0x43480000(200.0)；边界：0x03000000→0x00800000；0x02FFFFFF／0x00800000／0／0x80000000→0；−4288.0→−134.0(0xC3060000)。
C15（产物 12.3）：(3,4,cap 2.5)→k=0x3EFFFF21、v'=(0x3FBFFF58, 0x3FFFFF21)；(52.2,0,5)→k=0x3DC42B06、v'x=0x409FFFE4；(1,1,1)→k=0x3F3504F5；锚 sqrt(2)=0x3FB504F3、sqrt(25)=0x40A0008C。
C16：通知记录八字段逐一相等。
既有向量全保持：V-M1..V-M8、R35 的 27 个新增向量、motion_wire_e0250 4/4、melee_parity_e2e_b8 4/4（含 b8_motion_position_chain_real_map）。审计行给出「世界里可移动单位数」与「运动链里单位数」两数相等，并给出地图域矩形四个值。位型值以 e0250g-agile-asm.txt 十二节为准，探针的位级模型（probe_e0250g_agile.py 自检 o–r）可复跑对拍，不手算。

## 红线
- 契约外的值一律不填。[Agile+0x7c]／+0x80 语义未判读、'umvs'→类型表项的列映射、+0x1dc/+0x1e0 句柄对的运行期赋值站、放置链邻位搜索与碰撞调整——都保持现状并在任务记录列为未接项。
- C14 是把口径改准，不是给单位行走立还原口径。
- 放置链的邻位搜索／碰撞调整会让引擎改写放置终值（事实AB）——本刀只落钳制部分，其余登记。
- world_entry.rs 是多窗高频共享文件：开工与每次提交前 git diff 看有无他窗在途 hunk，只提交自己的增量。world_entry.rs（1932 行）、motion_chain.rs（1338 行）、motion_exec.rs（1459 行）都已超 1000 行，新增逻辑落子模块。

## 文件面
crates/war3/src/world_entry.rs（只改挂接段与运动接口段）；world_runtime/ 下 motion_chain.rs、motion_provider.rs、motion_dispatch.rs、motion_exec.rs（只改注记）与新增子模块（名称按职责定，如 motion_mapdomain／motion_convert／motion_scale）；softfloat.rs 只加新原语；测试落新文件，既有六个运动相关测试只做必要最小改动（含 C14 改名）。不碰：world_runtime/attack_*.rs 与 e0257.md（攻击域）、render/、menuflow/、bin/game_client/、blp/（世界渲染写码窗 W7 与菜单线第 63–69 轮的产物面）、tick_exec 域里与运动无关的段。

## 验证
定向套件（新测试、motion_truth_e0250、motion_chain_e0250、motion_g_e0284、unit_cmdexec_e0250、motion_wire_e0250、melee_parity_e2e_b8、evidence_index_format）＋cargo check --workspace --all-targets＋单文件 rustfmt。正式数（全量 ./war3rs.ps1 test 与 build）在隔离树上取：世界渲染写码窗（W7）同时在主目录改 crates/，主目录的编译与测试会混入它的半成品——报错先看是不是它的文件，不代修。隔离树＝git archive 最新 main＋本窗文件叠加，放 .local/ 下，testdata 用 Junction，任务记录注明基准。基线：代码面 d85ceec7，308 块 3115 passed／0 failed／0 ignored、build EXIT=0（第 69 轮；基线日志在他机，本窗以自己的隔离树实跑为准）。

## 账目
docs/evidence/e0250.md 文末追加消费注记六（C11..C17 逐条落点、验收结果、未接项、勘正候选 15 的文档面落地）；docs/EVIDENCE.md 的 E-0250 行开发列；对局台账追加一节（轮号按收班时末节顺延，预计 R38）；docs/TRACKS.md 的 TR-BATTLE 已落码行、待取证②、前沿行①与「台账末节索引」对局行。菜单取证窗（M3）与本窗零文件交集；共享文档提交前重取 HEAD，只动自己那一句。
```

### W7：世界渲染线·写码（消费 E-0300 增补八 E 节：cliff 带／阴影投影带落码）

```text
你是 W7 窗：纯消费写码，世界渲染线——落 cliff 带／阴影投影带的放置·变换·吸附·绘制。零 REA job、零 War3.exe 启动。任务记录=.zcode/plans/worldrender-cliffband-draw-<开工日期>.md。

开工前先完整读项目记忆 war3rs-window-common-prompt（窗口公共纪律：身份核对、开工流程、查库、REA 桥、构建环境、多窗构建、提交、验证与收尾）并照做；本机路径 C:\Users\Administrator\.zcode\cli\memories\projects\war3rs-c77917f49ec1234c\memory\war3rs-window-common-prompt.md。找不到这个文件就停下报告用户，不要凭印象补纪律。

## 背景
w44④（a518cb72）落了 cliff/水面带模型的装载链（拼名／变体探测／池→model::parse）与装配体（terrain_model_load／terrain_cliff_model）；放置、变换、吸附、绘制整段没落，当时阻塞在矩阵原语本体不在库。w44⑤（c19bdc26，e0300.md 增补八）用零桥把这一段取证闭合并定稿了落码契约（E 节八步）。本窗只消费 E 节。
立案后世界渲染面只有一处漂移：terrain_cliff_model.rs +4 行（第 63 轮菜单窗连带二跟改 MaterialLayer 字面量构造点）。另一条连带须知：第 69 轮 E-0305 修正了 BLP JPEG 路四分量序（原序 (B,G,R,A)），w41 三图帧哈希已重钉为新值 b249cb14…／17fd8e4e…／a18ee1b3…（e0300.md 消费注记补记；旧值 621ad552…／7b2bc8f7…／33b7bc06… 失效）——验收里「w41 帧哈希保持」一律按新钉值，第 39–68 节的旧贴图像素基线不可比。

## 先读
docs/evidence/e0300.md 增补八全文（A 矩阵原语、B 放置·变换·吸附·绘制全链、C/D、E 节落码契约与「仍缺」、F 未决、G 验证；称谓：H/L 码路＝cliff 条目，字母码路＝斜坡条目，见勘正候选 D-7）、消费注记六（w44④ 的对账表与阻塞清单）与消费注记补记（E-0305 重钉）；evidence/summaries/e0300-w44e-matrix-probe.txt（6086 行，位型锚在 I-N 节）与 e0300-w44e-sweep78.txt；任务记录 .zcode/plans/worldrender-w44e-matrix-ev-20261126.md（取证窗实录与坑）、worldrender-w44d-cliffband-20261126.md 的「后续消费接口」一节；世界渲染台账 w44①–⑤与补记。
项目记忆：war3rs-w44d-cliffband-20261126、war3rs-w44-evidence-20261126、war3rs-zero-bridge-probe-lessons、war3rs-verification-scope-focused。
代码：crates/war3/src/render/terrain_cliff_types.rs（537 行）、terrain_model_load.rs（967 行：cliff_model_name／ramp_model_name／load_terrain_models／变体探测）、terrain_cliff_model.rs（766 行：CliffModel／DrawGroup／CliffGeoset／assemble／纹理槽解析；第四批后 +4 行，行号按当前文件核对）、terrain_geoset.rs（1738 行：头注「未闭合面」、GEOSET_UNSUPPORTED 注册表约 225 行现 12 项、计数断言约 1506 行、build_terrain_geoset 约 911 行）、terrain_geoset_gpu.rs、terrain_geoset_source.rs；bin/game_client/main.rs（2778 行）对局入口 Geoset 主路径段（build_geoset_cpu 约 1064 行、build_geoset_gpu 约 1148 行、模型装载与装配约 1242–1270 行）。render/ 里既有的矩阵与顶点流设施先查再复用（model3d.rs 的投影/基矩阵、quad.rs、drawpass.rs）。
探针（验收向量的来源，只读复跑）：evidence/parsers/e0300-w44e-matrix-probe.py（--check；--mode sweep78 --check）、e0300-w44e-zero.py、e0300-w44e-f32model.py、e0300-w44e-symexec.py、e0300-w44e-probe-facts.py、e0300-w44e-probe-model.py。
测试先例：tests/render_terrain_geoset_e0300.rs、render_terrain_geoset_band2.rs、render_terrain_model_load.rs、render_terrain_cliff_types.rs、render_terrain_gpu_e0212.rs、render_terrain_geoset_source.rs。

## 落码范围（只认 E 节 1–8）
总则：全部单精度 f32，逐运算「双精度无穷精确结果舍入到 f32 一次」；sin/cos/sqrt 走双精度 libm 后转 f32；乘加次序、括号与 A／B 节各式逐字相同。
1 格记录解码（rec(i)=ctx[0xe4]+0x1c·i；x/y/z 位型式、层号、格键、法线载荷）。
2 世界→格 FUN_6f722900。
3 条目生成（门与拼名逐字照录；H/L 码路与字母码路两路）。w44④ 的拼名／变体探测已在库——先对账，一致就复用，不一致按 asm 落码并登记勘正候选。
4 放置原语（pos 与角；z=f32(最小层)×128.0+DAT_6fbede6c，DAT_6fbede6c=−256.0）。
5 变换（Mv=T(pos)·R(角,(0,0,1))，顶点含平移；法线旗≠0 时 Mn=R）。A 节矩阵约定：16 个 f32 行向量，平移在下标 12/13/14；FUN_6f1ab770 使 B 先作用；FUN_6f1ad590＝this:=R·this（先旋转后平移）。
6 吸附（世界→格→四角→近角门 a<4 ∧ c<4→双线性 z→法线混合归一→回写门 ε=2⁻²²）。
7 重放置生命周期（脏位 bit0 → 法线流刷新 → 选放置体（旗=0）→ 后处理四体）。后处理四体在「仍缺」③里——本步只落前三段，后处理登记阻塞。
8 绘制：cliff 纹理面＝逐节点逐纹理槽绑定后发射顶点流、画该节点全部组；阴影投影 pass＝块级 quad＋全部 CliffModel 节点（UV=node+0x64），统计桶 −1。格式 (0,2)、位置／法线步长 12、UV 步长 8、mode＝组 +0（阴影 pass 的 quad 为 3）。
接进 game_client 对局入口的 Geoset 主路径；GEOSET_UNSUPPORTED 里被本刀闭合的项销案，断言同步（现 12 项）。
「仍缺」八项（裙边体 FUN_6f736d50、阴影贴图子系统、重放置后处理四体、门与取值体八件、设备层原语内部、FUN_6f705120 与 ctx+0x95c、(类型号&~0x2e)|0x11、缺省纯色桶通道命名）是阻塞：涉及它们的分支登记为结构化 Unsupported 并写明缺的是哪个体，不猜、不投 job。吃不下就整段登记为下一刀，不半落。

## 验收（预登记；先写测试后写行为码）
预期值全部由探针机械生成（复跑 e0300-w44e-matrix-probe.py 取 I-N 节位型锚与语料对合读数；新探针入 evidence/parsers/，双跑同哈希），不手抄。语料＝三图（Booty Bay／Lost Temple／DotA v6.83d）真档的 CliffTypes 与 cliff/水面 .mdx。放置形位型锚（角 bfc90fdb、R 阵、z(L)=128·L−256）逐位相等。既有钉值除非被本刀证据直接推翻否则保持：w41 三图帧哈希（新钉值 b249cb14…／17fd8e4e…／a18ee1b3…）、BootyBay flat 10313、oracle hash 14a5b31f…、w44② rebuild=refs2／nonE 4265／4360／25 角、w44④ 三图 100 模型装配规范串哈希 774713ec…。GPU 套件与合帧 oracle 保持；Booty Bay headless smoke 的 SCENE-GEOSET 审计行对上探针钉值。

## 红线
- 文本 .mdl 不实现（消费域是二进制 .mdx，走 model::parse，不写第二套读取器）。
- 称谓：函数与模块命名按 E 节的「H/L 码路／字母码路」，不沿用与 CliffTypes 列名相反的旧称谓（勘正候选 D-7 归归属窗裁定，代码注记写明对应关系）。
- 未证层不猜；原版行为对不上以 asm 为准并登记勘正候选。

## 文件面
新增 render/terrain_cliff_band.rs（放置·变换·吸附）与绘制形／顶点流模块（名称按职责定）；terrain_geoset.rs 只改注册表与调用点；render/mod.rs 只加 mod 声明（该文件曾被整文件翻过行尾，按它既有行尾写）；bin/game_client/main.rs 只改对局入口装配段；terrain_cliff_types.rs／terrain_model_load.rs／terrain_cliff_model.rs 只允许对账出来的直接补丁且每处有出处。不碰：render/anima.rs 与 anima/、model3d.rs、model_shading.rs、layer_anim.rs、drawpass.rs、geoset_anim.rs、menuflow/（菜单线第 63–69 轮产物，含第 67 轮光照＋雾与第 65 轮深度态／带序）、model.rs 除直接补丁外不动（其 model/layer_tracks.rs 子模块归菜单线）、blp/、world_runtime/ 与 world_entry.rs（对局写码窗 B4 在途）。测试落新文件。

## 验证
定向套件（新测试、render_terrain_geoset_e0300、render_terrain_geoset_band2、render_terrain_model_load、render_terrain_cliff_types、render_terrain_gpu_e0212、render_terrain_geoset_source、evidence_index_format）＋cargo check --workspace --all-targets＋单文件 rustfmt。正式数（全量 ./war3rs.ps1 test 与 build）在隔离树上取：对局写码窗（B4）同时在主目录改 crates/，主目录的编译与测试会混入它的半成品——报错先看是不是它的文件，不代修。隔离树＝git archive 最新 main＋本窗文件叠加，放 .local/ 下，testdata 用 Junction，任务记录注明基准。基线：代码面 d85ceec7，308 块 3115 passed／0 failed／0 ignored、build EXIT=0（第 69 轮；基线日志在他机，本窗以自己的隔离树实跑为准）。

## 账目
docs/evidence/e0300.md 文末追加消费注记七（逐步落点、对账结果、销案清单、仍阻塞清单、勘正候选）；docs/EVIDENCE.md 的 E-0300 行开发列；世界渲染台账追加新一轮（轮号按收班时末节顺延）；docs/TRACKS.md 的 TR-RENDER 可写刀行里 w44⑤ 那一句、前沿行②与「台账末节索引」世界渲染行。共享文档提交前重取 HEAD，只动自己那一句。
```

### M3：菜单线·取证（残差候选与设备态沿留：Color 偏好链／CULL 绕序／深度测试站／选项页背景层）

```text
你是 M3 窗：纯取证，菜单像素面——闭掉第 65/67 轮登记的设备态与装载器沿留未决，给下一把菜单写码刀铺契约。零 crates/ 触碰、零 War3.exe 启动/attach。任务记录=.zcode/plans/menu-devstate-ev-<开工日期>.md。

开工前先完整读项目记忆 war3rs-window-common-prompt（窗口公共纪律：身份核对、开工流程、查库、REA 桥、构建环境、多窗构建、提交、验证与收尾）并照做；本机路径 C:\Users\Administrator\.zcode\cli\memories\projects\war3rs-c77917f49ec1234c\memory\war3rs-window-common-prompt.md。找不到这个文件就停下报告用户，不要凭印象补纪律。

## 背景
- 第 65 轮（b1376463，设备态极性勘误＋带内序）与第 67 轮（f94fc02f，模型批光照＋雾）后，用户连续两轮正向回执（「现在很好了」2026-11-28／「现在的效果很好了」2026-11-29）；第 68 轮修 RealmSelect 杂散钮（deaf582a）、第 69 轮修 BLP JPEG 路四分量序（0917547c＋d85ceec7）。**用户尚未目测第 69 轮包 `42895e32…`**——若开工前或班中用户回执新缺陷，新缺陷优先；本窗可中断，已闭项先按账目收口提交，剩余沿留。
- 第 67 轮落码后的登记残差：全帧反超约 8%、亮面占比 1.20×、上带首格 1.23×（第 69 轮读数略有变化但残差登记未重做）。候选②＝装载器 FUN_6f2c2d10 尾段 Color 偏好三通道（态 kind6）施加链未闭（e0304.md 未决⑬；与本档事实㉗ 同一装载器，E-0303 残余面）。
- 产品承载差（e0303.md 勘误节）：菜单管线 CULL 保持关（引擎对非 TwoSided 件开剔除——正面绕序与 glFrontFace/glCullFace 调用站未取证＝未决②）；GL_DEPTH_TEST 使能切换站未决①；基态位 6（0x40）语义未决③。
- 选项页背景层显隐（第 67 节未决⑥）：窗口路径选项页首帧 91.8% 纯黑；产品背景层屏域＝MODEL_BG_SCREENS=[0,2] 是消费期承载，原版 FUN_6f2c2d10 尾段三层精灵显/隐由调用方实参决定（E-0233 事实②）未取证。

## 先读
证据档（只认这些段落；冲突处以轮次靠后的为准）：
- docs/evidence/e0303.md：「勘误·事实⑭设备态极性」全节（事实㊻–㊽、适用范围、未决①–⑤）、消费注记（2026-11-28 追刀⑦）与三条勘误注记（2026-11-29，引 E-0304）。
- docs/evidence/e0304.md：全文（事实㉓–㉘、契约 v4、未决 v5〔③⑩⑪⑫〕、消费注记的残差候选登记、未决⑬⑭）。
- docs/evidence/e0233.md：事实②（三层精灵显/隐由调用方实参）与 FUN_6f2c2d10 装载器面。
- docs/evidence/e0234.md：FogParamsE0234 正名后的字段域（Color 偏好三通道是否同域装载）。
- 摘要与探针先例：evidence/summaries/e0303-devstate-polarity.txt（90/90，设备态机四体逐指令核的做派照抄）与 evidence/summaries/e0304-model-light-chain.txt（236/236 及后续增补版）。
- 台账与任务记录：菜单台账第 65–69 节；.zcode/plans/menu-light-chain-20261129.md（第 66–69 轮全套：第 67 节机械核查与未决⑤⑥定位、第 68/69 轮续作）；.zcode/plans/menu-depth-polarity-20261128.md（第 65 轮设备态取证实录）。
- 项目记忆（与公共纪律同一目录）：war3rs-menu-m2-consume-anim-20261128（代码门与坑）、war3rs-menu-readout54-e0302-20261126（读数口径）、war3rs-zero-bridge-probe-lessons、war3rs-unicorn-exec-channel、war3rs-hand-copied-formulas-need-mechanical-check。
- 我方代码（只读，判承载差用）：crates/war3/src/render/model3d.rs 的 menu_effective_state／PartDepthState／MENU_BASE_STATE；menuflow 里 MODEL_BG_SCREENS 的消费点。

## 要回答的问题（按价值序）
Q1 Color 偏好三通道施加链（e0304.md 未决⑬）：FUN_6f2c2d10 尾段读 Color 偏好（哪一站：注册表键还是偏好域对象）后如何施加——三通道各自作用点（逐层色基？雾色？gamma？），作用域（背景层/角层/文本谁吃）。定谳成「Color 偏好消费契约」＋验收向量（引擎真实执行读数），并与第 67 轮残差方向做相容性判读（只报相容/不相容，不归因）。
Q2 CULL 正面绕序（e0303.md 未决②）：glFrontFace/glCullFace 调用站全集（含「全程不调＝驱动默认 CCW＋GL_CULL_FACE 使能态」的可能——负结论须双通道）；正面绕序定义来源（MDX 几何顶点序还是设备态设置）；菜单语料 18 几何集＋角层模型哪些件在 CULL 开后会被整面剔除。定谳成「CULL 承载契约」（产品 PartPipeline 补 CULL 位的落码面与开关门）。
Q3 GL_DEPTH_TEST 使能切换站（未决①）：初始重放置开的站、3D 模型路默认使能的依据、有无逐屏/逐趟的开关站；与第 65 轮「有效态＝基态∧¬旗」式的衔接。
Q4 基态位 6（0x40）语义（未决③）：基态 0x7f 含位 6 而差分体不消费——全 .text 扫位 6 读点；零读点则登记「保留位」负结论（双通道）。
Q5 选项页背景层显隐（第 67 节未决⑥）：FUN_6f2c2d10 调用方全集与各实参（哪个屏开/关哪几层精灵）；产出「屏×背景层显隐」证据表（至少覆盖主菜单屏 2、选项页屏 3、Title），对照产品 MODEL_BG_SCREENS=[0,2] 列承载差。
Q6（有余量再做）：槽带条目 +0x04 逐层写方（e0304.md 未决⑫＝E-0303 增补沿留）；距离带带内序（e0303.md 未决③④——若仍是纯运行期值，写读点配方不执行）。

## 红线
- 不猜绕序、不猜色值；负结论须两个独立通道同时成立才登记。
- 读 asm 得出的式子按 2026-11-27 立规用 evidence/parsers/uc_emu32.py 跑真实字节对拍后再入档。
- 运行期读数（E-0166 未决⑦ TFT 门槽52 极性、逐趟带排序指针表 DAT_6fbc6be8）只写配方不执行；执行须用户另行批准并归他机。
- 不解释读数、不做视觉判读、不调参数、不重打预览包。不改 crates/。
- fdf/layout.rs 等代码里过时注记只登记消费侧勘正候选，留给写码窗。

## 方法
查库先行（docs/evidence/ 全文、evidence/summaries/ 与 evidence/ 下各 raw，不能只查 rawindex）。零桥 capstone（evidence/parsers/zero_disasm_cs.py／zero_disasm_func.py；函数边界沿 probe_e0250e_cells.py 规则；零站结论用全 .text 字节扫描并留脚本；设备态机先例＝e0303-devstate-polarity 那套四体逐指令核）。脚本入 evidence/parsers/，摘要入 evidence/summaries/，双跑同哈希。桥若被用户预热，再补 Ghidra 伪码与 xrefs（待桥项）。

## 产出
docs/evidence/e0303.md 文末追加增补节（Q2/Q3/Q4 定谳）；docs/evidence/e0304.md 文末追加增补节（Q1 消费契约）；Q5 按域归属落 e0233.md 或 e0304.md；docs/EVIDENCE.md 对应行只改增补列 token；菜单台账追加一节（轮号按收班时末节顺延，预计第 70 轮）；docs/TRACKS.md 只动 TR-RENDER 待取证①与前沿行①的对应句、TR-GLUE 前沿行里选项页背景层一句（若 Q5 落 GLUE 域）。交付写清「可落码分支／仍阻塞分支」与下一向量。

## 撞面
零 crates/ 触碰。B4（对局写码）改 world_runtime/＋world_entry.rs＋softfloat.rs；W7（世界渲染写码）改 render/terrain_*＋bin/game_client/——零交集。共享文档只有 docs/EVIDENCE.md、docs/TRACKS.md 与菜单台账：提交前重取 HEAD，只改自己那一句、只在台账文末追加；冲突就 fetch 后重放；台账轮号撞了按先落提交保号、后到让号。

## 验证
零行为代码不跑全量；改了索引行就跑 cargo test --workspace --test evidence_index_format 并须绿（主目录因 B4/W7 在途编不过时，到隔离树上跑这一个套件）。任务记录如实写聚焦口径。
```

## 候选池（不同时铺开，按需取用）

- **原版同相位、同宽高比机械对拍**（常驻最高价值，须他机或用户手动）：菜单像素面 D2 验收的关键路径；第 67 节登记的残差（全帧反超 8% 等）与 gs11 没入水面的「是否原版同相位应有」都等它裁定。M3 的 Q1 结论出来后，对拍前可先把 Color 偏好消费刀落了。
- **对局线下一取证面**：路径带 CLrPath 族每帧步进体（单位行走；入口候选 FUN_6f118500／6f1163a0／6f1164b0／6f1186c0／6f118740），B4 收班后派。
- **世界渲染下一取证班**：裙边体 FUN_6f736d50 与阴影贴图子系统（e0300.md 增补八 F 节 2），W7 收班后派。
- **E-0305 未决①–④取证面**：①ijl15.dll 内部四分量映射（另一二进制，需单独取证面）②tag5∧alpha 深度 8 的 21 件 alpha 消费 ③±1 LSB IDCT ④修复后残余单帧亮度台阶（需原版观测＝用户）。TR-ASSET 域。
- **Logo 落屏写码窗**：契约已交（e0297.md 增补注记六 12 条）；前置仍在＝内容模型文件身份（MainMenuLogo_V%d 版本化名解析）与基档贴图 `Textures\WarcraftIII-logo-alpha.blp` MPQ 解压失败（增补注记六未决 1、2）——先由资产窗定档。
- **主菜单元素清单对账窗**、**菜单同宽高比读数窗**：同第四批候选池（preview-inventory.log 里 TEXT-EMIT skipped=10 的逐个定性；aspect 三处写死）。
- **S**（melee 停点图盘点）、**B3**（对局攻击域沿留取证）、**A**（AI 脚本域首班，前置 S）：任务段见 `parallel-development-prompts-20261126b.md`。

## 总验收

- 写码窗（B4、W7）交付实际 API、证据向量、行为边界与真实 test/build 输出；正式数出自隔离树并注明基准；既有向量没有被改绿，被证据推翻的旧锚逐处注明依据。
- 取证窗（M3）交付「可落码分支＋仍阻塞分支」，每条结论带地址或实值出处；查库记录里要有 docs/evidence/ 全文一路；手写式子有执行台对拍记录。
- 总控核对：Pending 没被抹掉、测试输入不靠人工越过入口门、共享文档没有回退他窗的行、台账没有重号。
- 本文件未授权提交他窗内容或跨窗代提交；用户复制并下达的任务提示词才构成对应窗口的任务。
