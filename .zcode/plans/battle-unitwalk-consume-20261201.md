# B6 窗任务记录：对局线·写码——E-0250 增补六落码契约 C18..C22 消费（单位行走每帧步进链＋位置读穿单一源；2026-12-01）

- 窗口：B6（派工 `parallel-development-prompts-20261201.md`「B6」）。纯消费写码，零 REA job、零 War3.exe 启动、零 attach。
- 目标：按 E-0250 增补六「落码契约」C18..C22 落单位行走每帧步进链（新子模块）、三场景真字节向量回归、位置读穿单一源、单位行走不挂再施加（注记改标）、放置链钳制后写回；对账式挂接＋入口审计行三数。C23（寻路层）阻塞登记不落。
- 证据 ID：E-0250（增补六：事实 AF..AM、勘正候选 24..28、落码契约 C18..C23；材料＝`evidence/summaries/e0250h-walk-asm.txt`〔asm 权威〕与 `e0250h-walk-emu.txt`〔验收向量〕）。查库命中引用（不重证）：E-0269（`jass_math::soft_sin/soft_cos`＝`FUN_6f054090/6f0535a0`）、E-0250 增补四 C3/C4（`motion_angle::soft_acos/angle_of`＝`FUN_6f052db0/6f1b6f70`）、增补五 C11/C12/C15（钳制／换算／缩放在库）、E-0261（`FUN_6f11bcb0` 伪码转储）、E-0284 G1（`clamp_bits`）。
- 资源/REA 依赖：零 job、零桥。依据＝入库产物逐体回读（§3）＋在库软浮点/三角原语。本窗未跑 REA、未启动/attach War3.exe。

## 1. 开工核对

- 公共纪律：`war3rs-window-common-prompt.md` 存在，已完整读并照做；二级索引 `INDEX-battle.md` 已读；任务书指定四条记忆（R39／R37／R36／聚焦验证口径）与 R38 记忆已读。
- `git fetch`：成功。HEAD＝`origin/main`＝`839fe885`（任务书基线）。任务书引用的提交 `c45b49c4`（R39）／`f69f5c65`（R39 任务记录补记）／`7e5f4acd`（R38）在当前 main 可见（`merge-base --is-ancestor` 均 yes）。
- 开工 `git status --porcelain`：仅四份派工文件未跟踪（`parallel-development-prompts-20261128/20261130/20261130b/20261201.md`，不碰）；`crates/` 下零改动。`window_stage.py sentinel --fix`＝clean。
- 目标二进制（`testdata/WarcraftIIIFrozenThrone/`，sha256sum 实测）：War3.exe `487622df…e0f2`、Game.dll `e04d1716…0c3a`，均吻合。
- 必读已读：AGENTS.md／docs/PROJECT.md／docs/COLLABORATION.md／docs/EVIDENCE.md（登记格式＋E-0250 行）／docs/TRACKS.md（TR-BATTLE 节：已落码 R38、待取证②、前沿①、台账末节索引对局行）；`e0250.md` 消费注记五（位置消费方核对表）／消费注记六／增补六全文；R38、R39 任务记录；对局台账 R38、R39。
- REA 共享桥：本窗纯消费不投 job，未触碰桥、未判活。
- 行尾实测（`git ls-files --eol`）：`docs/EVIDENCE.md`／`docs/TRACKS.md` 工作区 CRLF 检出形、index 纯 LF ⇒ 提交走「HEAD blob＋仅本窗增量、LF」直造；`docs/evidence/e0250.md`、对局台账、`world_entry.rs`、`world_runtime.rs`、`motion_*.rs` 工作区与 index 均纯 LF；`melee_parity_e2e_b8.rs` 盘面 CRLF。
- 工具链：`D:\c-migrated\rustup\toolchains\stable-x86_64-pc-windows-msvc\bin` 真身目录前置 PATH（绕开 rustup 代理自动更新，公共纪律 2026-11-30 条）。
- 台账末节＝R39 ⇒ 本窗轮号 R40（提交前重取，撞号让号）。

## 2. 任务书／契约与现状的出入（以 asm、盘面字节与源码为准；落码照 asm）

1. **cos／sin 核地址对调（命名）**。契约 C18 边界句「cos `FUN_6f054090`、sin `FUN_6f0535a0`」、事实AH 括注与产物 B 段两节标题如此；asm `FUN_6f11c570` 0x6f11c5b2 调 `6f054090` 的结果经软乘进 **vel.y**（sin），0x6f11c5bc 调 `6f0535a0` 的结果经软乘进 **vel.x**（cos）；`6f0535a0` 体含 `inc ebx`（象限 +1 相移）＝cos。与库内 E-0269 `jass_math`（「Sin 核 0x6f054090／Cos 核 0x6f0535a0」）一致。⇒ 勘正候选 29。
2. **到点判定返回条件：方向与数值都不符**。契约第 3 步「返回 `|diff|≥0.1`」；asm `FUN_6f11b060` 末尾 `movss xmm0,[0x6fb593cc]; comiss xmm0,|diff|; jb →返 0`＝**`|diff| ≤ 阈` 才返 1**（到达位 0x10000）。执行台调用计数佐证：`11cfd0=103/104`——帧 103 首次入半径且朝向已对齐（|diff|≈0.0004）即判到达，若按「≥」该帧还会调 `11cfd0`（应为 104）。盘面只读核对（§3）：`[0x6fb593cc]`＝`3e4ccccd`＝**0.2**（.data 静态初始化，非 BSS；运行期写方未查），契约的 0.1 不符。⇒ 勘正候选 30。落码＝`|diff| ≤ 0.2`。
3. **`[P+0xc4]` 符号**。事实AH「`[P+0xc4]=[P+0x8c]−facing`」；asm 0x6f11c584 `push &rec.facing`〔x〕、`edx=&P.facing`〔y〕调 `FUN_6f11fe70`（＝fold(x−y)）⇒ `fold(rec.facing − P.facing)`。⇒ 勘正候选 31。
4. **「三角三原语位级模型未建」相对源码不成立**。acos 核 `FUN_6f052db0`＋角度门 `FUN_6f1b6f70` 自增补四 C3/C4 起在库（`motion_angle`，独立位级模型 2001 点逐位对拍）；sin／cos 核自 E-0269 起在库（`script_runtime::jass_math`）。本窗逐指令回读 R39 产物三体与库内转录一致（acos 两表／镜像支／尾支；sin·cos 定标、象限、表基 0x6f953fc4）。⇒ 契约 C18 边界句、C23 前置项与未决项 2 的表述需改述（勘正候选 32）；本窗验收仍按任务书红线＝**只主张记录速度位型逐位，三角依赖量按 C19 容差**，实测位型吻合度另记（§9），不作验收主张。
5. **契约未写的 asm 细节（补充，非勘正）**：①装速体 spd≤0 支写回 `P.facing` 前有归一化——`|facing|≥2π` 调 `FUN_6f053df0`（本体未转录）、`facing<0` 加 2π（`FUN_6f0529d0`）；②到点（判定体返 1）支先调 `FUN_6f11bcb0`＝`[P+0xd8] &= ~0x10000`（E-0261 伪码转储在库）；③到点后一帧清簇：帧 104 `116ee0/11c570/10bf30` 计数均不再增加、A/B 计数 0、`[C+0x74]=0xffffffff`——`FUN_6f1188a0` 早退经 `vt+0x10`（`FUN_6f116110`）清簇，零 provider 写；触发体（`FUN_6f118720`／`FUN_6f118360→FUN_6f119910`）本体未在产物。
6. **入口订单流不切换到行走链**（产品承载面，如实登记）。既有 e2e（`motion_wire_e0250` 首测／`melee_parity_e2e_b8::b8_motion_position_chain_real_map`）经正式 0x11 入口驱动并锁定「到达点＝目标 exact、108 帧」——这是弹道核承载单位输入的结局；引擎单位行走到点是「入半径即停、不吸附」（C19：到点帧 103、停在距目标 22.8 处）。任务书验收要求既有向量全保持、b8 逐位同值 ⇒ 本窗入口 0x11 点单流仍由弹道核承载，行走链以对账挂接＋读穿接口并行接入；`unit_position` 对「行走链接过单的单位」走读穿、其余保持旧答数。切换入口订单流＝整合窗决策（连同既有 e2e 期望值一并改）。
7. **跨轨勘正（E-0269 Sin/Cos 核）**：C19 对拍帧 1 速度向量不吻合（帧 0 全量逐位吻合排除产品步进链）⇒ 定位到 `jass_math::sin_cos_core` 两处转录错（插值参 `0x0101`→asm `low·0x01010101` 四份字节；偶象限斜率差方向反写→asm 下一项−基项）；旧「位级锚值」出自同源误读的 Python oracle（sin(1.0) 记 0.84963，引擎真值 0.84147）、「引擎精度≈1e-3」实为转录误差。修复＋锚点换引擎真值（`probe_e0269_trig_emu.py`→`e0269-trig-emu.txt`，26 点，自检 33/33，双跑同哈希 `627b0f45…2fb4`）后 C19 三场景**全量逐位**吻合。勘正候选 33 归 E-0269（其增补段勘正节）；`jass_enum_rng_e0269` 的锚值表随之更新（19/19）。
8. **读穿「在管」口径收窄（执行台对照实验后定）**：初版把读穿接到全部挂接单位，V-W8 首跑暴露「读穿位≠放置位」（(3599.4,2077.1)→(3599.3994,2077.0996)）。执行台对照（`probe_e0250h_place_emu.py`→`e0250h-place-emu.txt`，自检 29/29，双跑同哈希 `5930e3e5…cc2e`）：引擎设置位置 `FUN_6f03f020` 走 provider 基点初值（`FUN_6f10b490` 写 cell `[0x6fb66dec]`≈−1.28e5）上的截断式增量路径，读回落在 0.25 世界单位格（非格点坐标不恒等；格点恒等；对照通道纯 W2P `FUN_6f773630` 给精确值）。该量化未取证闭合 ⇒ 读穿只对接过行走订单的单位作答（在管），未在管单位回退放置事实逐位不变——任务书「未在管回退放置事实、逐位同值」的口径由此落实（登记为 e0250.md 消费注记七未接项 1）。

## 3. 查库（写码前；零 job）

- **逐体回读 R39 产物 `e0250h-walk-asm.txt`**：`FUN_6f036fb0`（时钟 walker）／`FUN_6f1188a0`（簇逐帧更新）／`FUN_6f1189a0`（单成员直步）／`FUN_6f116ee0`（步进体）／`FUN_6f11c320`（步进主体）／`FUN_6f11b060`（到点判定）／`FUN_6f11bd80`（转向差）／`FUN_6f11cfd0`（速度积分＋限速转向）／`FUN_6f117d10`＋`FUN_6f118cc0`（簇内 T=min 与装速）／`FUN_6f11c570`（装速）／`FUN_6f10bf30`／`FUN_6f10cb20`／`FUN_6f10ce30`／`FUN_6f10c3c0`／`FUN_6f10d790`／`FUN_6f03ebf0`／`FUN_6f03d790`（provider 族）／`FUN_6f1b6f70`／`FUN_6f052db0`／`FUN_6f054090`／`FUN_6f0535a0`／`FUN_6f11fe70`（角度族）／`FUN_6f119560`／`FUN_6f118ae0`／`FUN_6f118c40`／`FUN_6f115dd0`／`FUN_6f118d20`／`FUN_6f116110`／`FUN_6f119c00`／`FUN_6f119c30`（收尾族）／`FUN_6f03d3e0`（单位移动施加）／`FUN_6f118500`／`FUN_6f11a5a0`（簇创建与提交）／`FUN_6f11da90`／`FUN_6f11b1c0`（复位站与 CPoPosCl 复位）。
- **库内命中（复用，不另写）**：`softfloat::{soft_add,soft_sub,soft_mul,soft_sqrt,soft_div,int_to_f32}`；`motion_angle::{angle_of,soft_acos,TWO_PI,PI}`；`script_runtime::jass_math::{soft_sin,soft_cos}`；`motion_exec::{MotionProvider,ClockNode,MotionCells,clamp_bits}`（provider 族 `syn/resolve/affine_write/accel_increment`＝`FUN_6f10d790/6f03ebf0/6f10cb20/6f10ce30`，C5/C10 已验收；本窗只调用不改）；`motion_provider::set_cap_6c690`、`motion_scale::scale_to_cap`；`motion_convert::{world_to_provider,provider_to_world}`（C12）；`motion_mapdomain::{MapDomainRect,clamp_axis}`（C11）；`motion_values`（`CE30_FLUSH_EPS_BITS`＝`[0x6fb59468]` 2e-7）。
- **`FUN_6f11fe70`（角度差 fold）**：`camstate.rs` 仅注记引用、无转录 ⇒ 本窗按产物 58 条新转录（§4）。
- **盘面只读核对（零桥零 job；不作新证据登记）**：`python -I .local/b6-unitwalk-20261201/peek_cells.py testdata/WarcraftIIIFrozenThrone/Game.dll`（PE 节表解析→file 偏移→dword；Game.dll sha256 `e04d1716…0c3a`）：`[6fb5946c]`＝`34d6bf95`（4e-7，file+0xb57c6c）✓契约；`[6fb59468]`＝`3456bf95`（2e-7）✓库；**`[6fb593cc]`＝`3e4ccccd`（0.2，file+0xb57bcc）≠契约 0.1**；`[6fb593e8]`＝`3efae148`（0.49）✓；`[6fb59408/404/3e0/414]`＝0.8/0.75/0.4/1.2 ✓产物标题；π/2π/FLT_MAX ✓库。
- **仍无本体（登记未接）**：`FUN_6f113870`、`FUN_6f119910`、`FUN_6f1185b0`（清簇触发链）；`FUN_6f053df0`（|facing|≥2π 归一化）；`FUN_6f11d7b0`（K+0x80 bit9 支）；`FUN_6f11c4e0`（记录旗 0x200000 支）；多成员簇各体。
- 零 REA job、零空洞取证。

## 4. 证据契约与产品承载（写码前登记；值全出自增补六与入库 asm）

| 契约 | 证据体（asm 权威） | 产品承载 | 未闭／未接 |
|---|---|---|---|
| C18 状态 | 事实AG（CPoPosCl／CLrPath／CPrCluster／记录布局） | `WalkProvider`（基点／速度／锚／朝向／cap/accel/radius/maxturn/gate＋装速体写读的 +0xc0/+0xc4/+0xd8/+0xda/节点旗；base·vel·anchor·cap 复用库内 `MotionProvider`）、`WalkRecord`{aim,spd,hdg,flags}；全在 provider 域 | — |
| C18 步 1 | `FUN_6f116ee0` 0x6f117030..0x6f117041（`FUN_6f10d790`→`FUN_6f03ebf0`） | `MotionProvider::syn/resolve`（单钟：帧项不触发） | — |
| C18 步 2 | `FUN_6f116ee0` 0x6f116f37..0x6f116fd8 | `rec.spd=(4e-7≤|vel|)?|vel|:0`（软开方软乘软加）；`rec.hdg=(rec.spd≠0)?angle_of(vel,rec.spd):P.facing` | — |
| C18 步 3 | `FUN_6f11b060`（93 条） | `arrive_check`：`d=aim−pos`、`dist`、`diff=fold(angle(d)−hdg)`、2e-7 冲零；`in_radius=[P+0xda]bit0 ∨ radius≥dist`；返 `阈(0.2)≥|diff|`。返 1→`spd=0`、`flags_d8&=~0x10000`、清路径；`in_radius`→`cfd0(gate=1)`、清路径 | `[P+0xda]` 写方；清簇触发链 |
| C18 步 4 | `FUN_6f11c320`（155 条）＋`FUN_6f11bd80`（55 条）＋`FUN_6f11cfd0`（61 条）＋`FUN_6f11fe70`（58 条） | `step_body`（瞄点＝下单目标＝C23 接口；`gate=(路径层返 0)`，未受阻恒 0）、`turn_diff`、`integrate_turn`、`fold_angle`；`rec.spd=min(rec.spd,cap)`（NaN 不钳） | 路径层（C23）：`FUN_6f112230`／`FUN_6f114590`／`FUN_6f115320/5330/52d0` 记账体 |
| C18 步 5 | `FUN_6f117d10`（92 条）＋`FUN_6f118cc0`（41 条）＋`FUN_6f11c570`（130 条） | `T=FLT_MAX` 逐记录 `T=min(T,rec.spd)`；`install_speed`：`[P+0xc0]=spd`、`[P+0xc4]=fold(hdg−P.facing)`、`v=spd·(cos,sin)`、`delta=v−vel`、再锚定（`bf30`）；spd≤0 支 `P.facing` 归一化 | `FUN_6f053df0`（\|hdg\|≥2π）；`K+0x80 bit11` 群组限速支；`FUN_6f1162a0/FUN_6f1177b0` 群组速度 |
| C18 步 6／C20 | `FUN_6f03d790`（56 条） | `UnitWalkRuntime::position_world`＝`provider_to_world(pos(now))`（C12 五指令＋软加下界） | — |
| C18 订单面 | `FUN_6f773630`（CMoveReq 设目标）／`FUN_6f03d3e0`（半径·cap·accel→复位站→尾站）／`FUN_6f03f3e0`／`FUN_6f118500`／`FUN_6f11a5a0`／`FUN_6f11da90` | `issue_move`：目标过地图域钳制→W2P；`cap=accel=flush÷32(min(speed,[Agile+0x80]))`；半径＝显式实参；复位站（速度清零＋再锚定＋c0/c4 清零＋`d8` 位）后建单成员簇 | `[Agile+0x80]` 运行期值、`a2` 实参族的半径推导＝显式输入不推导；群组/散布/质心 |
| C18 时钟 | `FUN_6f036fb0`（52 条） | `WalkClock::advance`：暂停位→不动；`sum=soft_add(now,dt)`；`now<重同步间隔`→`now=sum`、帧计数+1 | 重同步支（`FUN_6f035010` 时同步效果未建模） |
| C19 | `e0250h-walk-emu.txt` | `tests/motion_walk_e0250.rs` 机械解析产物逐帧对拍 | — |
| C20 | 事实AH 位置读链；消费注记五核对表 | 入口 `unit_position`：行走链接过单→读穿，否则旧答数；`TickExecCore` 增位置读穿源（trait，车道不依赖 world_runtime）——GetUnitX/Y/Loc、两处范围枚举、`world_state::script_units_face` 经 `TickExecCore::unit_position` 取位；审计行报读穿数与放置事实数 | HUD／场景经 `script_units_face` 随同（未改 `render/`、`bin/`） |
| C21 | 事实AK | 行走链零再施加（结构上不引用弹道核的施加/再施加族）；`motion_exec.rs` 等「单位行走＝未取证」类注记改指增补六 | — |
| C22 | 事实AL 第⑤步（0x6f635ebc/0x6f635ec2） | 对账站：钳制后坐标写回 `UnitRecord.x/y` | 邻位搜索单位支、足迹图样格架吸附、doo 同链 |

## 5. 验收输入／预期（预登记；位型期望机械解析自在库产物，不手抄）

新文件 `tests/motion_walk_e0250.rs`（读 `evidence/summaries/e0250h-walk-emu.txt`）：

- **V-WK-01（C19 直线）**：合成输入＝产物头行（Agile 四字段、`[Agile+0x80]`=522、起点 (−8256,1568)、目标 (−7744,1568)、速度 190、dt 0.025、朝向 0、增量＝cap）；逐帧（帧 0..103）对拍：世界坐标位型、速度位型、基点位型、记录 spd/hdg/fl 位型，速度标量 **逐位相等**，世界位置 ≤0.0503、速度向量 ≤0.0355、朝向 ≤0.0060 rad（C19）；到点帧 103＝速度 0、记录旗 `00010000`、世界位型 `c5f2b667/44c3ffbc`；帧 104 簇清空（无簇、不再步进）；帧 104..109 位置冻结＝到点位型。
- **V-WK-02（C19 原地转向）**：初始朝向 π，30 帧；速度标量位型逐位；帧 0..4 速度 0、朝向每帧 −0.4；帧 5 速度 `(408c1ad2,40805683)`；容差 位置 ≤0.1000、速度 ≤0.0090、朝向 ≤0.0015。
- **V-WK-03（C19 速度渐升）**：增量 1.0，前 14 帧；记录速度位型序列 `3f800000,3ffffffb,403ffffb,407ffff2,409ffffb,40be0000`（前 6 帧逐位），第 5 帧触上限；容差 位置 ≤0.0123、速度 ≤0.0291、朝向 ≤0.0051、速度标量 ≤3e-6。
- **V-WK-04（角度族钉值）**：产物「角度原语」节四行（含 `3bacabda`、`00000000`、`3ba82c62`、`40c8e601`）——在库 `angle_of` 对 R39 引擎钉值逐位；`fold_angle`：fold(π)=π、fold(−π)=−π、fold(6)=−0.28319、fold(12)=5.71681（探针文档串黑盒值，容差 1e-5）。
- **V-WK-05（读穿＝C20）**：V-WK-01 全程 `position_world` 位型＝产物世界坐标位型（读穿函数对 C19 直线行的位型验收）。
- **V-WK-06（不挂再施加＝C21）**：行走链全程 journal／计数不含再施加族；结构断言＝`motion_walk*.rs` 源文本零引用弹道核施加族符号名（源文本锁）。
- **V-WK-07（到点判定边界）**：`in_radius ∧ |diff| ≤ 0.2`→返 1；`in_radius ∧ |diff| > 0.2`→返 0 且 in_radius=1（停止但继续转向）；未入半径→返 0；`[P+0xda] bit0`→恒 in_radius。
- **V-WK-08（入口挂接，`motion_wire_e0250.rs` 新增一测）**：真图 Booty Bay 审计行三数相等（世界里可移动／运动链里可移动／行走链里可移动）＋行走链单位数＝运动链单位数；经 `unit_walk_mut().issue_move` 下 C19 直线单（同单位、同目标）后 `unit_position` 走读穿、到点不吸附（距目标 < 0.8×32 且 > 0）、 thereafter 冻结；GetUnitX 与 `script_units_face` 与 `unit_position` 同值。
- 既有向量：V-M1..V-M8、R35 27 向量、R38 C11/C12/C15/C16 向量、`motion_wire_e0250` 4、`melee_parity_e2e_b8` 4 全保持；受 C22 直接推翻的期望值随契约改（§6）。

## 6. 既有测试的必要最小改动（预登记）

| 位置 | 原期望 | 改为（依据） |
|---|---|---|
| `motion_wire_e0250::out_of_domain_placement_is_clamped_at_attach` | 单位按「记录里的实参坐标」找到；断言「记录仍为实参 (−20000,500)/(0,9999)」 | 按钳制后坐标找到；断言「记录＝钳制后终值」且与 `unit_position` 同值（C22 ⑤终值写回） |
| `motion_wire.rs` 模块内审计行测试 | `MotionWireAudit` 字面量无行走链字段 | 补行走链三字段（结构随挂接面扩） |

## 7. 实现范围

**新文件**

- `crates/war3/src/world_runtime/motion_walk_step.rs`（rustfmt 后 ~640 行；C18 步进原语）：VA/常量锚（步进链各体＋盘面核对的两阈位型）、`fold_angle`（FUN_6f11fe70 全式）、`WalkProvider`（CPoPosCl 布局；`set_speed`＝FUN_6f03f3e0 式、`reset_station`＝FUN_6f11da90 的 provider 面）、`WalkRecord`/`WalkPath`/`StepOut`、`arrive_check`/`turn_diff`/`integrate_turn`/`install_speed`/`cluster_limit_install`/`step_body`/`step_record`。
- `crates/war3/src/world_runtime/motion_walk.rs`（rustfmt 后 ~500 行；C18 运行时＋C20 读穿源）：`WalkClock`（FUN_6f036fb0）、`WalkDomain`（C11 钳制＋`[Agile+0x80]` 供给）、`WalkCluster`、`UnitWalkRuntime`（attach/detach/`set_unit_speed`/`set_accel`/`set_radius`/`set_facing`/`reset_station`/`issue_move`/`advance`/`position_world`/审计读面）、`WalkPositionSource`（在管读穿）。
- `crates/war3/tests/motion_walk_e0250.rs`（rustfmt 后 ~740 行）：产物机械解析器＋8 测（V-WK-01..07＋步进原语 asm 锁）。
- `evidence/parsers/probe_e0269_trig_emu.py`＋`evidence/summaries/e0269-trig-emu.txt`；`evidence/parsers/probe_e0250h_place_emu.py`＋`evidence/summaries/e0250h-place-emu.txt`。
- 本任务记录。

**改动**

- `world_runtime.rs`：两条模块声明＋`motion_exec` 声明档注改标（C21）。
- `motion_chain.rs`／`motion_exec.rs`／`motion_dispatch.rs`／`motion_provider.rs`：模块头「适用范围／再施加归属」改标（C21——增补六已取证落码于 `motion_walk*`、再施加只属弹道核）；行为零改动。
- `motion_wire.rs`（+约 170/−约 40）：模块头对照表与边界 5；`WireDelta`/`WireTotals` 增 `writebacks`；`supply_walk_map_domain`；`reconcile` 增 `walk` 入参（活性集值拷贝→第⑤步写回→并行挂入行走链→速度回填→移除同摘）；`MotionWireAudit` 增行走链两数＋读穿两数；审计首行扩；模块内测试两测随审计结构扩。
- `world_entry.rs`（+约 120/−约 25，只动挂接段与运动接口段）：模块头「单位行走链接缝」；`unit_walk`/`unit_walk_source` 字段；`install_script_lane` 装配读穿源；`wire_motion_units`/`frame`/`script_game_tick` 三对账站传 `walk`；`ChainHostBridge` 增 `unit_walk`＋`motion_due_batch` 钩随同 `advance`；`unit_position` 在管读穿＋`unit_walk_mut()/unit_walk_ref()` 访问器；审计档注。
- `script_runtime/tick_exec.rs`（CRLF 盘面保持；+约 80）：`UnitPositionSource` trait＋`TickExecCore::unit_position_source` 字段与 `set_unit_position_source`/`unit_position`/`write_back_unit_position`（C22 第⑤步）；GetUnitX/GetUnitY/GetUnitLoc、GroupEnumUnitsInRange/OfLoc 五读站点改走读穿（回退放置事实）；档注。
- `world_state.rs`（+约 8）：`script_units_face` x/y 改走 `unit_position`（读穿，回退放置事实）；档注。
- `script_runtime/jass_math.rs`（+约 20/−约 8）：`sin_cos_core` 两处勘正（插值参 `0x01010101`、偶象限斜率差方向）＋模块头勘正注。
- `tests/motion_wire_e0250.rs`（+约 180/−约 30）：V-W8 新测（行走链挂接/读穿/到点 e2e）；V-W5 随 C22 改期望（「记录仍为实参」→「记录＝钳制终值」＋读穿同值断言）；`unit_handle` 辅助。
- `tests/jass_enum_rng_e0269.rs`（CRLF 盘面保持；锚值表 5 点→26 点引擎真值＋档注）。

**账目**

- `docs/evidence/e0250.md`：文末认领块＋消费注记七（材料/落码面表/验收向量/勘正候选 29..33/未接项七条/验证/边界；+66 行纯增量）。
- `docs/evidence/e0269.md`：文末「增补段勘正」节（Sin/Cos 两处转录错＋锚值重取；+31 行纯增量）。
- `docs/EVIDENCE.md`：E-0250 行开发列＋增补列 token、E-0269 行增补列 token（HEAD blob＋增量，LF；净差核对两行）。
- `docs/TRACKS.md`：总表行 44／台账末节索引行 53／已落码新行 213（R38 行改「此前」）／待取证②行 217 两段／前沿①行 219 三段（HEAD blob＋增量，LF；净差核对五行）。
- `.zcode/plans/battle-parity-ledger.md`：文末 R40 节。

**未改**：`motion_exec.rs` 弹道核行为（C14 口径不变，只改注记）；`softfloat.rs`/`motion_angle.rs`/`motion_convert.rs`/`motion_mapdomain.rs`/`motion_scale.rs`/`motion_provider.rs`（行为零改，后者仅注记）；`render/`、`menuflow/`、`bin/`、`blp/`、`attack_*.rs`。

## 8. 未接项（沿留；账目同步在 e0250.md 消费注记七）

1. 放置路径量化（`FUN_6f03f020` 哨兵量级截断——探针在档）：哨兵 cell 写方语境、真实创建路径是否同走该体；产品读穿因此在管判据收窄（§2-8）。
2. 清簇触发链本体（`FUN_6f118720`/`FUN_6f118360`/`FUN_6f119910`）、簇后处理（`FUN_6f115dd0` 计数、`FUN_6f118c40`/`FUN_6f118ae0`）——「到点后一帧清簇」按执行台观测承载。
3. `FUN_6f053df0`（|facing|≥2π 归一化）未转录——产品置 `facing_mod_unclosed` 不改值；`FUN_6f11d7b0`（K+0x80 bit9 支）、`FUN_6f11c4e0`（记录旗 0x200000 支）不建模。
4. C23 寻路层：瞄点恒＝下单目标；多成员簇（散布/质心/群组限速支）未逐句。
5. 订单路径半径推导（`FUN_6f03d3e0` 的 `max(0.49,·)` 依赖 a2 实参族与 `[P+0x90]`）——半径保持 provider 现值；`[Agile+0x80]`＝显式供给。
6. 入口 0x11 点单流切换＝整合窗决策（未接项 4 与 `motion_wire.rs` 边界 5）；行走链驱动站（AsyncIdle `motion_due_batch` 钩）与引擎帧更新（`FUN_6f1071d0`）的门控等价性未证。
7. `[0x6fb593cc]` 运行期写方、`[Agile+0x80]`/provider 初始锚运行期值——归他机。
8. HUD/呈现经 `script_units_face` 随动；`bin/` 未打印审计行（沿消费注记五未接项 9）。

## 9. 验证结果

- **定向套件**（隔离树 `839fe885`＋本窗文件，独立 `target/`；EXIT=0，14 件全绿）：motion_walk_e0250 **8/0**（新）、motion_wire_e0250 **6/0**（含 V-W8 新测与 V-W5 改）、melee_parity_e2e_b8 **4/0**（`b8_motion_position_chain_real_map` 逐位同值——入口流未切换）、motion_truth_e0250 19/0、motion_chain_e0250 3/0、motion_g_e0284 10/0、unit_cmdexec_e0250 6/0、motion_mapdomain_e0250 11/0、evidence_index_format 5/0、jass_enum_rng_e0269 **19/0**（Sin/Cos 锚点换引擎真值 26 点）、melee_armed_e0269 3/0、melee_closure_audit_e0269 1/0、world_read_units_e0253 5/0、melee_world_units_e0253 3/0。
- **C19 对拍读数**（`--nocapture`）：`straight：20 行 记录速度位型逐位 20/20；位型吻合 世界20 速度20 基点20 朝向14/14（活跃记录行）；最大偏差 位置0.00000 速度0.00000`；`facing：11 行 …世界11 速度11 基点11 朝向11；全零`；`ramp：14 行 …全零`。直线到点帧 103、停止位型 `c5f2b667/44c3ffbc`、帧 104 簇清空。
- **V-W8 e2e**：`booty_walk 开跑站 audit: world_units=71 world_movable=61 chain_units=71 chain_movable=61 walk_units=71 walk_movable=61 … writebacks=0 read_through=0 placement_facts=71`；接单后 `read_through=1 placement_facts=70`；`booty_walk arrived: frame=104 frames_run=104`（产品帧 104＝执行台帧 103）；到点 gap>0（不吸附）；到点后一帧簇清空、冻结。
- **`cargo check --workspace --all-targets`**（隔离树）＝**exit 0**；91 条警告全部归属既有文件（attack_chain 档注/menuflow/render/若干既有测试；B4 已登记的同族），本窗文件零警告。
- **正式数（隔离树 `./war3rs.ps1 test` 与 `./war3rs.ps1 build`；基线＝任务书所载 839fe885 的 312 块 3157/0/0）**：`test`＝**exit 0，314 结果块全 ok，3169 passed／0 failed／0 ignored**（`gate_test.log`；较基线 +2 块 +12 测＝本窗新增 `motion_walk_e0250` 1 块 8 测＋`motion_wire_e0250` 增 1 测〔V-W8〕，另 1 块 3 测＝`11db1a23`（E-0306 菜单取证）在基线提交里、73 轮基线读数未含的既有新增——非本窗）；`build`＝**exit 0**（release 1m38s）。
- 探针：`probe_e0269_trig_emu.py` 自检 33/33、双跑同哈希（输出 sha256 `627b0f45…2fb4`）；`probe_e0250h_place_emu.py` 自检 29/29、双跑同哈希（输出 sha256 `5930e3e5…cc2e`）。盘面只读 cell 核对（`peek_cells.py`）一次。
- rustfmt：本窗 LF 文件逐一格式化（`world_runtime.rs` 递归 `--check` 零差异）；`tick_exec.rs`（盘面 CRLF）格式化后恢复 CRLF（全文 CRLF 均匀核对）；`jass_enum_rng_e0269.rs` rustfmt 未改写（保持 CRLF）。
- 零 REA job、零 War3.exe 启动、零 attach；执行台探针只读盘面字节。
- **边界**：以上证明「按增补六与入库 asm 转录的产品代码在 C19 三场景与既有向量上自洽」——寻路层/多成员簇/放置链单位支/入口流切换未接（§8）；驱动站门控等价性未证。

## 10. 实录

- 新套件首跑 6 红，全为测试侧：产物解析三处（全角分号切词、「每帧速度增量 1）」token、`合成输入：` 前缀）；`fold_angle` 边界期望用 IEEE 手算差 1 ulp（改容差）；`step_primitives_follow_asm` 手推期望「cap=accel 位形不缩放」被软开方相对误差推翻（改增量 1.0 避开边界位形——`v=cap·cos0 略小于 cap` 时软开方把 |v| 高估到超 cap 触发 ce30 缩放，那是引擎行为但不适合当期望）。
- **C19 帧 1 速度向量不吻合**（记录速度/朝向/基点/世界坐标全吻合）⇒ 帧 0 全量逐位吻合排除产品步进链 ⇒ 定位 `sin_cos_core`（§2-7）。隔离树对照实验（两处修正后 8/8 全绿、三场景全量逐位）坐实后落主目录；E-0269 锚点重取（执行台 26 点）。又一次印证 [[war3rs-hand-copied-formulas-need-mechanical-check]]——E-0269 当时的「独立 oracle」与本实现同源，互相印证却一起偏离引擎。
- **V-W8 读穿首跑红**（读穿位≠放置位）⇒ 执行台对照实验查清放置路径量化（§2-8），读穿口径收窄为「在管」；未在管回退放置事实逐位不变。
- V-W8 第二跑红在 C19_X 索引错位（产品第 i 帧＝执行台帧 i−1——第一步只装速、位置读数仍在起点）；修正后 6/6。
- **主目录被 W9 在途改动破编译**（其 render 子模块引用未声明）⇒ 全部构建验证改隔离树（`git archive 839fe885`＋本窗文件叠加、testdata Junction、独立缓存；Junction 用 PowerShell 建、收尾 `[IO.Directory]::Delete` 删）。W9 于本窗收尾前落 main（`8873370c`，render 面＋EVIDENCE/TRACKS 各数行）——与本报数基准（839fe885）无交叠，共享文档 blob 已按新 HEAD 重建并净差核对。
- 工具链：cargo/rustfmt 全程真身目录前置 PATH（`env.sh` source；rustc/cargo 1.100.0），绕开 rustup 代理；零挂死。
- 行尾：`tick_exec.rs` rustfmt 后恢复 CRLF（全文均匀核对）；EVIDENCE/TRACKS 工作区 CRLF 检出形保持、提交走 LF blob。
- rustfmt 还原一处：`world_entry.rs` 的 3 处 HEAD 既有未格式化行（`unit_order_band`/`script_symbols`/`set_motion_cells`——R36/B4 均记「未动」）被本窗 rustfmt 顺带修复，已还原为 HEAD 原形（diff 保持纯本窗；提交形与门跑形仅此 3 行断行差，语义等价）。其余触过文件经 HEAD 版 `--check` 核实本就干净。

## 收班

- **提交**：主体 `26a8183e28bf`（`window_stage.py commit` 临时 index；25 文件
  ＝13 个 `crates/` 件〔两新子模块＋一新增测试＋十改〕＋四证据件〔两探针两产物〕
  ＋e0250.md/e0269.md＋TRACKS/EVIDENCE〔HEAD blob＋增量、LF；净差核对五行/两行〕
  ＋台账 R40＋本任务记录）。`git show --stat` 回读＝+3398/−121、清单逐一相符、
  零他窗文件；TRACKS/EVIDENCE 的 SKIP-WORKTREE-SYNC＝盘面 CRLF 检出形不覆盖（余
  差＝既有 EOL 差，与开工同态）。**已推送** `8873370c..26a8183e`，fetch 核对远端
  ＝本地 HEAD。收班节即本补记（随下一笔提交）。
- **基线移动注记**：开工基 839fe885；收班前 W9 落 main（`8873370c`，render 面＋
  EVIDENCE/TRACKS 各数行）——与本窗文件面零交叠；共享文档 blob 按 8873370c 重建。
  门跑形与提交形在 `world_entry.rs` 的 3 处 HEAD 既有未格式化行上仅断行差（AST
  等价，见 §10）。
- **清理**：隔离树（`.local/b6-unitwalk-20261201/tree`，testdata Junction 先
  `[IO.Directory]::Delete` 再 `rmdir /S /Q`；删前核零重解析点）；`head.tar`、
  `fmt_head/`、探针运行稿（place-run*/e0269-trig-emu-run*）删除——均可由在档
  脚本再生。保留：各门与定向日志（gate_test/gate_build/check_iso/t_targeted_*/
t_walk_iso_*/t_vwk8）、构造脚本（iso_sync/iso_junction/make_blobs/peek_cells/
  grep_lib/eol_count/note7_tail/r40_tail/commit_msg）。
- **项目记忆**：新增 `war3rs-b6-unitwalk-r40-20261201.md`（指针行进
  INDEX-battle.md「运动与寻路」最前）。
