# B4 窗任务记录：对局线·写码——E-0250 增补五落码契约 C11..C17 消费（地图域矩形＋适用范围收窄；2026-11-30）

- 窗口：B4（第六批派工 `parallel-development-prompts-20261130.md`「B4」）。纯消费写码，零 REA job、零 War3.exe 启动、零 attach。
- 目标：把地图域矩形（下界＋上界）接到真值并对账式供给运动链；把运动步进核的适用范围改标为「弹道／驱动体运动步进」；落 C12 换算位级、C15 缩放支、C16 `'e~jp'` 到期消费第二支、C17 复位站注记。
- 证据 ID：E-0250（增补五：事实 Z／AA／AB／AC／AD／AE、勘正候选 15..19、落码契约 C11..C17；消费注记四／五为既有消费面）。查库命中引用（不重证）：E-0249／E-0268／E-0298（地形点表 dword0 打包与 Booty Bay 锚值）、E-0212（w3e 引擎读法）、E-0284（G1 `clamp_bits` 位级式）、E-0253（U-B6 落世界站）、E-0264（停单面）。
- 资源/REA 依赖：零 job、零桥。依据＝入库产物 `evidence/summaries/e0250g-agile-asm.txt`（sha256 `d5402eb2…6a5f`，asm 权威）与判读摘要 `e0250g-agile-judgement.txt`（`4c11eef5…a3d8`）；R34 产物 `e0250e-bodies-asm.txt`（ce30 体）。探针 `probe_e0250g_agile.py` 只读复跑一次（盘面 capstone 直读，输出重定向到 `.local/`，不写 `evidence/`）：exit 0、自检全过、输出 sha256 与在库产物相同。本窗未读 Game.dll 以外的任何二进制、未跑 REA。

## 1. 开工核对

- 公共纪律：`war3rs-window-common-prompt.md` 存在，已完整读并照做；二级索引 `INDEX-battle.md` 已读；四条任务书指定记忆已读。
- `git fetch`：成功。HEAD＝`origin/main`＝`d85ceec7`（任务书基线）。任务书引用的提交 `ad0a5eae`（R35）／`586723d9`（R36）／`5d761364`（R37）／`2c9644ca` 在当前 main 可见。
- 开工 `git status --porcelain`：仅两份派工文件未跟踪（`parallel-development-prompts-20261128.md`／`…20261130.md`，不碰）。`window_stage.py sentinel --fix`＝clean（index==HEAD tree）。
- 目标二进制（`testdata/WarcraftIIIFrozenThrone/`` sha256sum 实测）：War3.exe `487622df…e0f2`、Game.dll `e04d1716…0c3a`，均吻合。
- 必读已读：AGENTS.md／docs/PROJECT.md／docs/EVIDENCE.md（全文）／docs/TRACKS.md／docs/COLLABORATION.md；e0250.md 全文（增补四／消费注记四／五／增补五逐行）；三份任务记录（R35 §3–§6、R36、R37）；对局台账 R34–R37；派工文件「派工前须知」与 B4／W7／M3 三段。
- REA 共享桥：本窗纯消费不投 job，未触碰桥、未判活（任务书明示不需要预热）。
- 行尾实测（`git ls-files --eol`）：world_entry.rs／world_runtime.rs／motion_*.rs／softfloat.rs／e0250.md／对局台账＝工作区与 index 均纯 LF；**docs/EVIDENCE.md 与 docs/TRACKS.md 工作区是 CRLF 检出形、index 为 LF**——提交内容按「HEAD blob＋仅本窗增量、LF」直造，不 hash-object 工作区文件。
- 多窗同目录：W7（世界渲染写码）文件面不含 `world_runtime/` 与 `world_entry.rs`；M3 零 `crates/` 触碰。`world_entry.rs` 每次提交前 `git diff` 核他窗在途 hunk。

## 2. 任务书与现状的出入（以证据档与 asm 为准；落码照 asm）

1. **地图域钳制的现行模型与 asm 不符**。`FUN_6f02f150`（产物 L1685，52 条）每轴＝`hi=soft_sub(max, 余量)`；`v=(min>v)?min:(v>hi?hi:v)`——真钳制 `v∈[min, max−余量]`。现行 `motion_chain::map_domain_clamp`（R35）读作「低于下界取下界，否则一律减余量」：伪码档 `_dump/e0250-d1/6f02f150.c` 里 `pfVar3` 是 `FUN_6f0528b0(&x_max,&余量)` 的**结果指针**（上界），R35 把它当成了余量本身。后果＝界内目标两轴各被减 32（R35「到达点＝订单点两轴各减余量」、R36 e2e 到达 `(0, sy−32)`）。C11 落码按 asm 改正，受影响的既有期望值见 §6。
2. **`soft_sqrt`／整数开方／`soft_rcp` 库里已有**（`softfloat.rs`：`soft_sqrt`＝FUN_6f054290、`isqrt32`＝FUN_6f054340、`soft_rcp`＝FUN_6f053ff0，2026-11-17 运动执行核刀已按库内转储 `e0250-c3/asm_6f054290.txt` 转录）。任务书「软开方与整数开方是新原语」不成立——按「以源码为准」复用，并用产物 12.2 锚值与探针位级模型单独对拍（§5 V-MD-08／§9）。
3. **W2P 六指令位形与 `motion_exec::clamp_bits` 同式**（E-0284 G1 直录：`~((v+0xfd000000 ^ v)>>31) & (v+0xfd800000)`）。C12 的 W2P＝`soft_sub(世界, 下界)` 后过 `clamp_bits`，不另写第二份。
4. **地形点表读取面在 `render/terrain_normal.rs`**（`quantize_corner_axis`／`CornerRecordLoad::from_w3e`，E-0249／E-0298），但 `render` 是特性门内模块，对局线（world_entry／world_runtime／game_session）现行零处引用它，world_entry 档头边界第 4 条明写「不触 render」。且会话只留 `TerrainInfo{version,tileset,宽,高}`——入口拿不到角坐标。处置：地图装载侧最小读取＝`TerrainInfo` 增留 w3e 头部原点（`tail10` 位型，v>10 才有）；首／末记录角坐标的打包式在对局线新子模块 `motion_mapdomain.rs` 按 asm（FUN_6f733490 循环内打包＋FUN_6f724e60 提取窗）承载，并加一条与 render 面逐位同值的锁测试（§5 V-MD-05）。两处同式的合并（下沉到无门模块）登记给归属窗。
5. **事实AA 的 W2P 冲零条件是摘要读法**。「位型 ≥0x03000000 则指数域减 5，否则冲零」在无符号读法下对 `[0x80000000,0x83000000)`（极小负值）不成立；asm 六指令在该段也冲零（产物 12.4 边界行 `0x80000000→0`）。落码逐指令直录。
6. **事实AE.2 的「记录八字段」是摘要**。`FUN_6f1204b0` 栈构记录跨 +0x00..+0x28 共 11 dword，写站 9 处（+0x18／+0x1c 未写）：`{comp+0xc, comp+0x10, code, provider, 0, 0, (未写, 未写), 0, −1, −1}`。落码按 asm 全部写站承载，八字段逐一断言。
7. **探针 12.3 模型约定与 asm 的加法**：模型把两平方之和取 IEEE f32 加（「和可精确表示处」）；asm `FUN_6f10c3c0` 调 `FUN_6f0529d0`（软加，截断）。产品按 asm 用 `soft_add`——产物 12.3 八行逐位吻合（八行的和均可精确表示，实跑确认）；宽采样对拍只取「和可精确表示」的样本（§9）。
8. **C16 的二阶效应（任务书未预见；既有向量「V-M1..V-M8 全保持」无法字面满足）**：第二支按 asm 清 `[comp+0x20]` 槽后，下一次预步的 `FUN_6f1203a0` 见空槽会再惰建 `'e~jp'`（due＝`last+1e-4`）；而 `FUN_6f11fba0` 在**同一调用**里以 `[queue+0x48]−夹取减数` 钳重臂 t（R34 产物 0x6f11fc88..0x6f11fcb1）——刚建的 `'e~jp'` 条目在队顶 ⇒ t 被钳到负、`FUN_6f11dfc0` 取下限 1e-4 ⇒ 下一帧 `'e~jp'`（第二支：摘槽）与定时条目（预步）先后到期，周而复始。⇒ 产品链在**首次中途到期之后转为逐帧再施加**；R35 的「p4 整秒再施加」靠的是 `+0x20` 槽永不摘（勘正候选 18 所撤的读法）。这是静态推导（各体皆 asm），前提仍是产品的再施加承载（引擎再施加来路＝弹道更新体，节拍未证），不是运行期实测。落码照 asm（C16 是契约）；受影响的两条模块向量按新节拍改期望（§6），如实登记、不当作「既有向量全保持」。实测范围：缺省 cell（引擎静态初值）位形下节拍不变——单员 512 单位 108 帧、两员同时在途 108 帧，journal 各 +108 行（仅泵行）、零中途到期；夹具 p4=1.0、三员长距离在途 200 帧——预步 240 次、journal +1160 行（约 2 行/帧/在途单位）。

## 3. 查库（写码前）

- e0250.md 增补五全文＋判读摘要全文＋产物下列体逐行回读：`FUN_6f02f150`（L1685 钳制）、`FUN_6f724e60`（L1011 地形表四界）、`FUN_6f7203e0`（L1065 角坐标→世界）、`FUN_6f76d960`（L976 界族分派）、`FUN_6f02f680` 头段（L829 矩形族五连写）、`UAGILE_DATA` 构造器（L327）、`FUN_6f773630`／`FUN_6f773860`（L1740／L1799 两向换算代表体）、`FUN_6f773bf0`（L8987）、`FUN_6f054380`／`FUN_6f054290`／`FUN_6f054340`／`FUN_6f053ff0`（12.1）、`FUN_6f10c3c0`（L5263）、`FUN_6f1203a0`／`6f11df40`／`6f11e410`／`6f037140`／`6f120440`／`6f11e040`／`6f1204b0`／`6f03a3b0`（L5323–L5645）、`FUN_6f11da90` 头段（L5929）、十二节验收向量（L10404–L10598）。R34 产物 `e0250e-bodies-asm.txt` 的 `FUN_6f10ce30`（L4579）。
- 源码面：`softfloat.rs`（soft_sqrt／isqrt32／soft_rcp 在库）、`motion_exec.rs`（clamp_bits 在库）、`render/terrain_normal.rs`（dword0 打包面，render 门内）、`mapload/w3e.rs`（`W3eTerrain.tail10`＝头部双 u32）、`game_session/load.rs`（`TerrainInfo` 只留宽高）、`world_prelude.rs`（尺寸快照无原点）。
- 零空洞、零 job。

## 4. 证据契约与产品承载（写码前登记；值全出自增补五与入库 asm）

| 契约 | 证据体（asm 权威） | 产品承载 | 未闭／未接（原样保留） |
|---|---|---|---|
| C11 矩形来源 | 事实Z：`FUN_6f724e60`（首／末记录 dword0→`X=>>23`、`Y=(>>14)&0x1ff`→`T(n)`）→`FUN_6f02f680` 头段（`+0x6c=T(Xfirst)`、`+0x70=T(Yfirst)`、`+0x74=T(Xlast)`、`+0x78=T(Ylast)`）；`T(n)`＝`FUN_6f7203e0` | 新子模块 `motion_mapdomain.rs`：`corner_to_world`（T(n) 逐位）、`MapDomainRect::from_corner_coords`、`corner_coords`（记录 dword0 角坐标）、`rect_of_terrain`；`MotionChainCells` 增 `map_hi_x/y: Option<f32>` | 读档写方 `FUN_6f02fcf0`（存档侧矩形随档保持）＝存档线面，本刀不接；`[Agile+0x7c/0x80]` 语义未判读＝不供给；零记录表引擎读越界＝产品返 None 不伪造 |
| C11 钳制 | 事实Z：`FUN_6f02f150`（52 条） | `motion_mapdomain::clamp_axis`（`hi=soft_sub(max,余量)`；COMISS 正向式）；`motion_chain::map_domain_clamp` 改为薄包装 | 上界未供给（`None`）＝不钳上界，审计行明示 |
| C11 入口供给 | 契约「挂接时随同供给（对账式，不新增阶段）」 | `motion_wire::supply_map_domain`（读会话地形→矩形→与链内现值不同才写）；调用站＝既有三处对账站 | — |
| C12 换算 | 事实AA：六指令／五指令位形（`FUN_6f773630` 0x6f773673..、`FUN_6f773860` 0x6f7738ac..） | 新子模块 `motion_convert.rs`：`world_to_provider`（软减下界→`clamp_bits`）、`provider_to_world`（`grow_exp5`→软加下界） | 链仍以世界单位直入（E-0284 G1 既定口径）：换算原语本刀只落向量，不改链的单位承载——登记未接 |
| C13 挂接输入对照 | 事实AB 对照表 | `motion_wire.rs` 模块头对照表按引擎读点改写；挂接位＝放置事实过地图域钳制 | 邻位搜索（`FUN_6f661d60`）／碰撞调整（`FUN_6f211780`）＝未取证不落；钳制终值未写回单位记录 `UnitRecord.x/y`（写回站归 tick_exec／位置单一源刀）；速度钳制对＝运行期值不施加；掩码＝工程承载（引擎创建时为门关） |
| C14 适用范围 | 事实AD／勘正候选 15 | `motion_exec.rs`／`motion_chain.rs` 模块头、`MotionChainRow` 档注、测试档头与用例注释改标「弹道／驱动体运动步进」；两处把步进核称作单位移动的测试函数名改标 | 单位行走（CLrPath 族每帧步进体）＝待取证，不以该核充当还原口径 |
| C15 缩放支 | 事实AE.1：`FUN_6f10c3c0`（46 条）＋`FUN_6f054380`＋`FUN_6f054290`／`6f054340`／`6f053ff0` | 新子模块 `motion_scale.rs`：`rcp_sqrt`、`scale_to_cap`（复用在库 `soft_sqrt`／`soft_rcp`）；`motion_provider::accel_increment` 超限支写缩放后速度，`AccelOutcome::ScaleToCapUnclosed`→`ScaledToCap` | — |
| C16 `'e~jp'` 到期第二支 | 事实AE.2：`FUN_6f120440`→`FUN_6f11e040`（ECX＝comp）→`FUN_6f1204b0`→`FUN_6f03a3b0` | `motion_dispatch::vt48_dispatch` 第二支改按 asm（摘 comp+0x20 槽＋以 `[entry+0x1c]` 为事件码通知）；`ListenerRecord` 按 asm 写站；撤 `ArgObjectUnclosed`；链侧 `DueTargetUnclosed` 行→`DueSchedDetachNotify` | 监听者 `vt+0x18` 目标体未转录：产品只记通知记录与计数，不做后续 |
| C17 复位站 this | 事实AE.3＋`FUN_6f11da90` 头段（`[ebx+0xc4]`／`[ebx+0xc0]`←零元，ebx＝provider） | `motion_chain::reset_station` 注记改 provider 字段；行为不改 | 产品现把该清零落在 `comp.snap_slots`（承载位形未改——改承载＝行为面，另立） |

## 5. 验收输入／预期（预登记；位型值以 `e0250g-agile-asm.txt` 十二节为准，不手算）

新文件 `tests/motion_mapdomain_e0250.rs`：

- **V-MD-01（C11 来源）**：`rect_of_terrain(193, 97, 原点位型 (−12544.0, −6400.0))`＝`{x_min −12544, y_min −6400, x_max 12032, y_max 5888}`；首记录角坐标 (158, 206)、末记录 (350, 302)；钳制上界 `soft_sub(12032,32)=12000`、`soft_sub(5888,32)=5856`。原点缺席／宽或高为 0 → `None`。
- **V-MD-02（C11 T(n)）**：`T(158)=0xc6440000`、`T(206)=0xc5c80000`、`T(350)=0x463c0000`、`T(302)=0x45b80000`、`T(0)=0xc7000000`、`T(511)=0x46ff0000`（产物六节机械推导行）；n=0..511 全域 `T(n)==128·(n−256)`。
- **V-MD-03（C11 钳制，`FUN_6f02f150`）**：矩形如上、余量 32：界内不变（`(500,700)`、`(−8256,1568)`、恰等于上界 `(12000,5856)`）；低于下界→下界；高于上界→上界（`(20000,7000)→(12000,5856)`、上界上方 0.5→上界）；余量 0 → 上界＝max；上界未供给 → 不钳上界；NaN 原样（COMISS 无序两支皆不入）。
- **V-MD-04（C11 真图会话）**：Booty Bay 经 `LoadSession` 装载 → `session.terrain()` → `rect_of_terrain` → 同一矩形（与 V-MD-01 的合成输入互为独立读数）。
- **V-MD-05（与 render 面同值锁，`render` 门内）**：一组 (col,row,原点) 合成输入下，本模块角坐标＝`CornerRecordLoad::from_w3e(..).rec0` 的 `>>23`／`(>>14)&0x1ff` 提取（Booty Bay 锚 158/206 与越 9 位混叠形各含）。
- **V-MD-06（C12，产物 12.4 全表机械对拍）**：解析产物 12.4——十点 `W2P` 位型与 `P2W(W2P(w))==w` 逐位相等；十一条边界行 `flush_div32`／`flush_mul32` 位型相等。
- **V-MD-07（C15，产物 12.3 八行机械对拍）**：`|v|²`、`k`、`v'x`、`v'y` 四位型逐行相等（含 `(3,4,2.5)→k=0x3effff21`、`(52.2,0,5)→k=0x3dc42b06`、`(1,1,1)→k=0x3f3504f5`）。
- **V-MD-08（软开方族，产物 12.2 锚）**：`sqrt(2)=0x3fb504f3`、`sqrt(25)=0x40a0008c`、`sqrt(9)=0x404000f2`、`sqrt(0.25)=0x3f000000`、`sqrt(1.2676506002282294e+30)=0x58800000`、`sqrt(7.888609052210118e-31)=0x26800000`、`sqrt(0)=sqrt(−4)=0`、`sqrt(1)=0x3f800000`、`sqrt(4)=0x40000000`、`sqrt(36100)=0x433e00f2`。
- **V-MD-09（C15 经 ce30）**：`accel_increment` 超限→`ScaledToCap` 且 `vel`＝`scale_to_cap` 的缩放值；`set_cap_6c690(4.0)` 对 (3,4) → 速度被缩放到上限（旧期望「速度不变」作废）。
- **V-MD-10（C16）**：`vt48_dispatch` 第二支：`comp.sched_entry` 摘链、条目置抑制位、记录 `{comp+0xc, comp+0x10, code=[entry+0x1c], provider 在, 0,0, (未写), 0, −1,−1}`；provider 监听者缺席→`notify=None`；`listener_notify_count` 恰 +1；provider 写序 journal 零新增（通知不写位）。
- **V-MD-11（C13 入口，落在 `motion_wire_e0250` 首测）**：审计次行含 `map_lo=(-12544,-6400) 已供给` 与 `map_hi=(12032,5888)`；`map_lo_placeholder==false`；起点 `(−8256,1568)` 不被钳制；目标 `(sx+512, sy)` 不再被钳到 0，到达点＝目标。

既有向量：V-M1..V-M8（`motion_chain_e0250` 3 测、`motion_exec` 模块内 12 测、`motion_chain` 模块内 8 测、`unit_cmdexec_e0250` 6 测、`motion_g_e0284` 10 测）断言语义保持——但「全保持」有一处做不到字面满足：V-M1 与双员共队两条的到达时刻受 C16 二阶效应（§2-8）改变，按新节拍改期望（§6）；R35 的 27 个新增向量中受 §2-1／C15／C16 直接推翻的期望值按契约改（§6）。

## 6. 既有测试的必要最小改动（预登记；除标「C16 二阶效应」「C14」者外，都是占位／未闭承载的期望值）

| 位置 | 原期望（出处） | 改为（依据） |
|---|---|---|
| `motion_truth_e0250::map_clamp_uses_static_margin` | 界内两轴各减 32；供给下界后仍减 32（R35 旧钳制模型） | 界内不变；上界供给后钳上界（C11 asm） |
| `motion_truth_e0250::chain_default_cells_straight_line_arrival` | 到达 `[968,68]`；`DueTargetUnclosed` 行；`sched_entry_of` 仍 Some | 到达＝订单点 `[1000,100]`；`DueSchedDetachNotify` 行；`sched_entry_of`＝None（C11／C16） |
| `motion_truth_e0250::chain_midflight_fire_creates_follow_up_entry` | `DueTargetUnclosed` 计 1；`sched_entry_of` 仍 Some | `DueSchedDetachNotify` 计 1；`sched_entry_of`＝None |
| `motion_truth_e0250::c4_ce30_full_formula` | `ScaleToCapUnclosed`＋「保留增量后速度」＋6c690「速度不变」 | `ScaledToCap`＋缩放后速度（C15） |
| `motion_truth_e0250::c6_vt48_dispatch_target` | `ArgObjectUnclosed`；`arg_comp` 可解对象支 | 第二支按 asm（C16）；`arg_comp` 形参撤 |
| `motion_chain.rs` 模块内 `map_domain_clamp_lower_bound_per_axis` | 余量>0 越界减形 | 真钳制（C11）；改名 `map_domain_clamp_two_sided` |
| `motion_chain.rs` 模块内 `straight_line_frame_positions_and_arrival`（V-M1） | 到达帧 t=5.00（p4 整秒检查，剩余 0 才吸附） | 到达帧＝剩余距离落入 reach（speed·√step_gate＝50）的首帧，t∈[4.5,5.0]；在途逐帧位置式、到达后冻结、事件计数等断言不动（C16 二阶效应，§2-8） |
| `motion_chain.rs` 模块内 `two_units_share_queue_without_cross_talk` | t=1.5 时员 2 在途（≈85） | t=1.0 时员 2 在途（≈60；员 2 的 reach＝25，t≈1.3s 到站）；「员 1 先到、员 2 仍在途、员 2 继续到站」三条断言语义不动（同上） |
| `motion_exec.rs` 模块内测试名 `apply_step_move_path_and_clamp` | — | 改名 `apply_step_projectile_path_and_clamp`（C14）；断言不动 |
| `motion_chain_e0250.rs` 测试名 `formal_entry_moves_unit_across_real_map`（V-M8） | — | 改名 `formal_entry_steps_unit_input_across_real_map`（C14）；断言不动 |
| `motion_wire_e0250::real_map_units_enter_chain_and_move_without_manual_attach` | 次行「占位」；到达 `(0, sy−32)`；`DueTargetUnclosed` | 次行「已供给」四值；到达 `(sx+512, sy)`；`DueSchedDetachNotify`（C11／C13／C16） |
| `motion_wire_e0250::units_created_or_removed_during_game_follow_the_world_set` | 期望线到 `(2000−32, 300−32)` | 期望线到 `(2000, 300)`（C11） |
| `motion_wire_e0250::object_db_supplied_after_units_backfills_speed` | 到达 `(0, sy−32)` | 到达 `(sx+512, sy)` |
| `melee_parity_e2e_b8::b8_motion_position_chain_real_map` | 到达 `(0, sy−32)`；`DueTargetUnclosed` | 到达 `(sx+512, sy)`；`DueSchedDetachNotify` |
| `motion_chain_e0250`／`unit_cmdexec_e0250` 的 `MotionChainCells` 字面量 | 无上界字段 | 补 `map_hi_x/y: None`（余量 0、下界 −1e9／−12544：钳制恒等，断言不动） |
| `motion_wire.rs` 模块内审计行测试 | 占位／已供给两形 | 已供给形补上界；占位形文字不变 |

## 7. 实现范围

**新文件**

- `crates/war3/src/world_runtime/motion_mapdomain.rs`（272 行；C11）：VA/常量锚、`corner_to_world`、`quantize_corner_axis`、`corner_coords`、`MapDomainRect`、`TerrainRectInput`、`rect_of_terrain`、`clamp_axis`；模块内 3 测。
- `crates/war3/src/world_runtime/motion_convert.rs`（111 行；C12）：`grow_exp5`、`world_to_provider_axis`、`provider_to_world_axis`、点形两函数；模块内 2 测。
- `crates/war3/src/world_runtime/motion_scale.rs`（75 行；C15）：`rcp_sqrt`、`scale_to_cap`、`ScaleOutcome`；模块内 1 测。
- `crates/war3/tests/motion_mapdomain_e0250.rs`（808 行）：11 测（§5 的 V-MD-01..10、12），位型期望机械解析自在库产物。
- 本任务记录。

**改动**

- `world_runtime.rs`：三条模块声明＋三段档注改标（C14）。
- `motion_chain.rs`（+193/−96）：模块头重写（适用范围／链路／cell 与地图域）；`MotionChainCells` 增 `map_hi_x/y` 与 `map_domain()`；`map_domain_clamp` 改薄包装；`MotionChainRow::DueTargetUnclosed`→`DueSchedDetachNotify`；`UnitCommandRuntime::{set_map_domain, map_domain, placement_clamp}`；`process_fired` 第二支；`detach`／`reset_station`／`ResetStation`／`FN_COMPONENT_RESET`／`FN_MAP_CLAMP` 注记；模块测试两条按新节拍改、钳制测改名。
- `motion_dispatch.rs`（+59/−36）：`vt48_dispatch` 第二支按 asm（撤 `arg_comp` 形参与 `ArgObjectUnclosed`）；`ListenerRecord` 按 asm 写站；常量 `FN_VT48_TARGET`／`FN_LISTENER_NOTIFY`／`FN_AGENT_EVENT_FILTER`；模块头。
- `motion_provider.rs`（+24/−11）：`AccelOutcome::ScaledToCap`（撤 `ScaleToCapUnclosed`）；`accel_increment` 超限支写 `scaled`；档注。
- `motion_exec.rs`（+50/−25，只改注记与一处测试名）：模块头（适用范围／增补五闭合面／未闭边界）；`clamp_bits`／`cap_88`／`sched_entry` 档注；模块测试名。
- `motion_wire.rs`（+76/−25）：模块头对照表；`supply_map_domain`；`reconcile` 增 `terrain` 入参＋挂接位过 `placement_clamp`；`MotionWireAudit.map_hi`；审计次行三形；模块测试两测。
- `world_entry.rs`（+61/−17；只动挂接段与运动接口段，12 个 hunk 全是本窗）：模块头接缝条；`wire_motion_units` 供给＋对账；`frame` 帧首供给＋对账＋桥字段；`ChainHostBridge.terrain`＋`script_game_tick` 对账传参；`terrain_rect_input` 自由函数；`set_motion_cells`／`unit_position`／`motion_wire_audit*` 档注。
- `game_session/load.rs`（+7；盘面 CRLF，提交走 LF blob＝HEAD＋7 行）：`TerrainInfo.origin`。
- 测试六个既有文件：见 §6。
- 账目：`docs/evidence/e0250.md` 认领块＋消费注记六（+71）；`docs/EVIDENCE.md` E-0250 行（开发列首段改标＋一段、增补列一段；blob）；`docs/TRACKS.md` 五行（总表 TR-BATTLE 行、台账末节索引对局行、已落码、待取证②、前沿①；blob＝HEAD＋本窗五行——他窗 W7 在途改了同文件 TR-RENDER 两行，不卷入）；对局台账 R38。

**未改**：`attack_*.rs`／e0257.md／`render/`／`menuflow/`／`bin/`／`blp/`／`tick_exec.rs`；`softfloat.rs` 零改动（任务书允许「只加新原语」，实际三原语早在库、无需新增）。

## 8. 未接项（沿留；账目同步在 e0250.md 消费注记六）

1. 放置链第②步邻位搜索（`FUN_6f661d60`）与第③步碰撞调整（`FUN_6f211780`）未取证，不落；第⑤步「终值写回描述块」未接——域外放置时运动链读钳制后位置、单位记录 `UnitRecord.x/y` 仍是 CreateUnit 实参。
2. 契约外保持现状：`[Agile+0x7c]／+0x80` 语义、`'umvs'`→类型表项的列映射、`+0x1dc/+0x1e0` 句柄对运行期赋值站、`'e~jp'` 监听者 `vt+0x18` 目标体、读档写方 `FUN_6f02fcf0`（存档线）。
3. C12 换算原语未接进链的实参装配（链仍以世界单位承载）。
4. C17 承载位形未改：复位站 `+0xc0/+0xc4` 清零仍落在 `comp.snap_slots`。
5. C16 二阶效应的承载面：首次中途到期后逐帧再施加、journal 约 2 行/帧/在途单位——需节流或环形化（产品面，另立）；引擎真实再施加节拍未证（下一取证面）。
6. 角坐标打包式两处承载（对局线与 render 面），同值由测试锁定；下沉合并归归属窗。
7. 入口对账站会按会话地形覆写宿主经 `set_motion_cells` 给的地图域四字段（对账式；其余 cell 不动）。
8. 审计两行两个 bin 仍未打印；位置单一源未贯通；doo 放置单位不入链（沿 R36）。
9. `mapload/w3e.rs` 档注「v>10 双 u32 引擎体未消费，语义 UNPROVEN」是旧注（E-0249 已定＝float 原点 x/y），不在文件面未改。
10. 运行期值一概未读（Agile 矩形当前值、provider 初始锚）——归他机。

## 9. 验证结果（只认 `./war3rs.ps1 test`／`build` 实际输出；日志在 `.local/b4-motion-mapdomain-20261130/`）

- **隔离树正式数**（`git archive d85ceec7`→`tree/`＋本窗文件叠加；`tree/testdata` 为指向主目录 `testdata` 的 Junction；独立 `target/`；基准＝`d85ceec7`＋本窗 20 个代码/测试/证据文件）：
  - `./war3rs.ps1 test`（`powershell.exe -NoProfile -ExecutionPolicy Bypass -File war3rs.ps1 test`）＝**EXIT=0，309 结果块全 ok，3133 passed／0 failed／0 ignored**（`iso_test.log`；Doc-tests war3 块 0/0/0 通过；零 LNK1104、零 panicked、零 `FAILED` 行；10:25:46–10:34:10，冷构建 113 个 Compiling）。基线 d85ceec7＝308 块 3115 passed／0／0 ⇒ 增 1 块 18 测＝本窗新增（`motion_mapdomain_e0250` 11＋`motion_wire_e0250` 1＋lib 模块内 6）。
  - `./war3rs.ps1 build`＝**EXIT=0**（`iso_build.log`：`Finished release … in 1m 45s`；10:34:10–10:35:56；0 error）。
  - 本窗套件读数：motion_mapdomain_e0250 11/0、motion_wire_e0250 5/0、melee_parity_e2e_b8 4/0、motion_truth_e0250 19/0、motion_chain_e0250 3/0、motion_g_e0284 10/0、unit_cmdexec_e0250 6/0、evidence_index_format 5/0、lib 663/0。
  - 门后只改了无测试读取的文档（e0250.md 验证节、TRACKS、对局台账、本记录）：全库 Rust 源无一处读取这些文件（grep 核对）。
- **主目录聚焦口径**（W7 同时在主目录改 `render/`、`bin/game_client/main.rs`、`tests/render_*`，其半成品不在本窗文件面；主目录当时可编译）：`cargo check --workspace --all-targets` exit 0（`check2.log`；首跑 `check1.log` 的 3 条错误全在本窗新测试文件的两处类型笔误，当场修）；定向套件（`t_targeted_1.log`）motion_truth_e0250 19/0、motion_chain_e0250 3/0、motion_g_e0284 10/0、unit_cmdexec_e0250 6/0、motion_wire_e0250 5/0、melee_parity_e2e_b8 4/0、evidence_index_format 5/0；新套件 11/0（`t_mapdomain_2.log`；首跑 `t_mapdomain_1.log` 三红＝测试侧错，见 §10）；lib `world_runtime::motion`＋`softfloat` 过滤 47/0（`t_lib_motion_2.log`；首跑 `t_lib_motion_1.log` 两条红＝C16 二阶效应）。
- **e2e 实测**（`t_e2e_nocapture.log`，真图 Booty Bay）：审计首行 `world_units=71 world_movable=61 chain_units=71 chain_movable=61 speed_source=umvs(836+0) speed_unresolved=0 … attached=71`，次行 `map_lo=(-12544,-6400) 已供给 map_hi=(12032,5888)（…E-0250 增补五 C11）`；`booty_wire arrived: frames=108 dist=512.0 speed=190 max_err=0.0005 arrival=[-7744.0, 1568.0]`（R36 同单位读数 1739 帧／8256.1／0.1074／`[0,1536]`）；`booty_motion arrived: frames=108 t=2.7000 max_err=0.0005 arrival=[-7744.0, 1568.0]`；`booty_late arrived: frames=108`；overlay `tick_frame=20 doomed_at_tick=[328.2478, 300.0]`；域外放置钳制 e2e：零单位时矩形已在链里，`clamp_spawn` 后 `world_units=3=chain_units`。
- **宽采样对拍**（`t_sweep.log`；不入库）：产品 `soft_sqrt`／`clamp_bits`／`grow_exp5`／`scale_to_cap` 对探针位级模型——sqrt 200,011／w2p 200,101／p2w 200,101／scale 200,000 **逐位相等**（向量 `sweep_vectors.txt` sha256 `4e04e4a7…e3fd`）。
- **journal 量测**（`t_journal.log`；临时测试，已删）：见 §2-8。
- **rustfmt**（`rustfmt --edition 2021 --check`，逐文件归因 HEAD／工作区）：本窗触及且引入差异的 6 个文件已格式化、复核零差异；`world_runtime.rs`（递归）零差异；`world_entry.rs`（3）、`motion_chain_e0250.rs`（13）、`unit_cmdexec_e0250.rs`（1）的差异全是 HEAD 既有、未动；`game_session/load.rs` 零差异（盘面 CRLF 保持）。
- 编译警告：本窗文件零新增（门日志里本窗文件只有 `motion_chain_e0250.rs:248` 的 `drop(st)` 一条 HEAD 既有）。
- 零 REA job、零 War3.exe 启动、零 attach；探针只读复跑一次（盘面 capstone 直读）。
- **工具链口径**：正式数以工具链真身（`…/toolchains/stable-x86_64-pc-windows-msvc/bin` 的 cargo／rustc 1.100.0，PATH 前置）取得——绕开 rustup 代理（§10 环境事件）；`war3rs.ps1` 经 `Get-Command cargo` 取到的是同一 cargo 1.100.0，与代理正常时执行的是同一个二进制。
- **边界**：以上证明的是「按增补五与入库 asm 转录的产品代码在既有与新增向量上自洽」，不是原版功能完成——未接项见 §8；地图域矩形运行期值、再施加真实节拍、单位行走步进体均未证。

## 10. 实录

- 新测试文件首跑三红，全是测试侧错（非产品缺陷）：`rcp_sqrt(4.0)` 期望误写成 1.0（应 rcp(2)＝0.5）；「cap=FLT_MAX 不可达」用例取速度 1e30（平方溢出 f32、软乘位型溢出后冲零）改 1e18；12.3 表头行解析的 `strip_prefix(..).unwrap()` 在闭包里急切求值；边界行误把 `grow_exp5` 当 W2P 断言。`c16` 用例还把「已被 walker 弹出的条目」当作仍在队来断言抑制位（实为池节点零效果），改为「槽内条目仍在队」的合成条目场景；两处断言文字与期望自相矛盾，当场改。
- C16 二阶效应由 lib 模块测试首跑暴露（V-M1 在 t=4.55 已在目标、双员共队的员 2 提前到站）。先回 asm（fba0 头尾、dfc0 下限、`[queue+0x48]` 钳位）确认是逐帧节拍的推导而非回归，再改两条期望并量测范围（§2-8）。
- **环境事件（10:09–10:36；已向用户当场报告）**：经 `D:\c-migrated\cargo\bin` 的 rustup 代理调 `rustfmt` 时，rustup 对 stable 通道触发**自动更新**（1.100.0→1.100.1，2026-11-27 发布；日志「syncing channel updates…recovering from a partially installed toolchain: removing previous version of component rustc/cargo/rust-std/rust-docs/rustfmt/clippy…downloading 6 components」），本机不带代理时组件下载挂死。本窗两次带超时的调用（一次被宿主挪后台、一次 `subprocess.run(timeout=60)`）打断了同步。**只读核实**：`D:\c-migrated\rustup` 下零文件被改（全部仍是 11-26 时间戳；`settings.toml`／`update-hashes`／`toolchains\stable-x86_64-pc-windows-msvc\{bin,lib\rustlib}` 完好），工具链真身直跑 `rustc`／`cargo`／`rustfmt`＝1.100.0、六组件清单齐全、`libstd` 在位——「removing previous version」只是下载阶段前的通知行，文件未被删。**处置**：①逐个核对命令行与父进程后终止本窗自己的挂死代理及其 bash 进程树（PID 37260／20356／53124 与父壳；其中一次过滤条件写宽，把自己的命令壳也杀了，未伤他窗——循环被杀后子壳会带着循环继续跑下一次迭代，须连壳一起清）；②本窗会话改以工具链真身目录前置 PATH 绕开代理（版本仍 1.100.0、构建指纹不变；隔离树正式数即此口径）；③**未改** `settings.toml`、未跑 `rustup update`、未设代理去下载——是否让工具链升到 1.100.1 或关闭代理自动更新，留用户裁决。**对其他窗口的影响**：经代理调 cargo/rustc/rustfmt 会重复「尝试同步→挂死」（或网络通时把工具链换成 1.100.1、全部 target 缓存重编）；绕法同②。
- rustfmt 归因：`rustfmt --check` 对带 `mod x;` 的文件递归子模块——`world_runtime.rs` 的 4 处差异＝本窗三个子模块；`motion_wire_e0250.rs` 带 `#[path]` 子模块，先确认 `compiler.rs` 零差异才动手。
- TRACKS 一次误编辑：把 R35「此前」行的括号开头删掉了，当场按 HEAD 原文恢复（`git diff` 对照 HEAD 只余本窗五行）。其后他窗（W7）在同一工作区文件改了 TR-RENDER 两行（139／142）——本窗提交走「HEAD＋本窗五行」blob，不卷入。
- 任务书「既有向量全保持（V-M1..V-M8）」与 C16 二阶效应冲突：未隐藏，按 §2-8 处置并在收尾报告里单列。
- 隔离树门（冷构建＋全量 test＋build）10m10s，恰在后台上限内跑完；`head.tar`（git archive 产物）与 `fmt_head/` 是可再生成中间件，收尾清理。
- 提交 blob 脚本的一次下标错：TRACKS blob 构造时，前面的替换把 1 行换成 2 行后，后续替换仍按 HEAD 的下标写入 `out_lines`，把「取证 R32」「认领」两行顶掉——靠「HEAD 独有行必须恰是本窗五行旧文」的净核对在提交前拦下，改为在当前 `out_lines` 上按前缀取下标后重建。教训：逐行替换的构造脚本必须带净差核对（HEAD 独有／blob 独有各是哪些行），不能只看「非相等块数」。

## 收班

- 提交基＝`d85ceec7`（提交前重取，`origin/main` 同）；sentinel＝clean。提交走 `window_stage.py commit`（先 `--dry-run` 核 23 件，再实提）：三份盘面 CRLF 的文件走「HEAD＋仅本窗增量、LF」blob（`game_session/load.rs`＋7 行纯插入；`EVIDENCE.md` 只动 E-0250 一行——盘面另有他窗在途的第 331 行〔E-0300 行〕不入；`TRACKS.md` 只动本窗五行——盘面另有 W7 在途的 TR-RENDER 两行不入）；其余 20 件按工作树路径入库（`melee_parity_e2e_b8.rs` 盘面 CRLF、入库形归一 LF）。
- 提交＝**`7e5f4acd`**（23 件，+2363／−356；`git show --stat` 回读清单与本窗文件面逐一相符，零他窗文件）；**已推送** `origin/main`（`d85ceec7..7e5f4acd`，推送后 fetch 核对远端＝本地）。本段随「任务记录补记」一笔提交。
- 提交后 `git status --porcelain`：本窗 20 件零残留；`load.rs` 净；`EVIDENCE.md`／`TRACKS.md` 的余差＝他窗在途行；其余改动／未跟踪件全是 W7（`render/`、`bin/game_client/main.rs`、`tests/render_*`、`e0300.md`、cliff band 新件）与两份派工档——均不碰。
- 收尾清理：隔离树先删 Junction（`[IO.Directory]::Delete`，主目录 `testdata` 完好核对在案）再 `rmdir /S /Q`（删前核树内零重解析点）；`head.tar`、`fmt_head/`、`blobs/plain/`、`sweep_vectors.txt`、探针复跑输出稿已删（均可由在档脚本＋种子再生；哈希在 §9 与 `probe_rerun1.exit`）。保留：`.local/b4-motion-mapdomain-20261130/` 下各门与定向日志、三个提交 blob、脚本（`sweep_gen.py`／`fmt_attr.py`／`make_blobs.py`／`build_commit_blobs.py`／`gate_summary.py`）、提交消息。
- 下一窗入口：对局运动线下一刀＝**取证班**（路径带 CLrPath 族每帧步进体＝单位行走；再施加节拍〔`FUN_6f6b6700` 来路＝弹道更新体路由〕；放置链邻位搜索 `FUN_6f661d60`／碰撞调整 `FUN_6f211780`）；产品承载面待办＝逐帧再施加下 journal 的节流。工具链口径变化（rustup 代理自动更新）待用户裁决，见 §10 环境事件。
