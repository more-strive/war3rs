# 地形贴花的世界帧宿主与绘制输入取证（SPLAT-HOST-EV，w44 第㊱轮）

- 窗期：2026-12-09
- 性质：纯取证窗（零产品码改动、`crates/` 只读）
- 上游：SPLAT-W5 纯消费写码窗（`.zcode/plans/worldrender-splat-w5-20261208.md`）未决③
- 证据 ID：E-0300 增补十六（SPLAT-HOST-EV）

## 1 目标

SPLAT-W5 已把「地形贴花」的消费面写进产品：

- `render/frame_splat.rs`：`SplatFrame`／`FRAME_STATION_ORDER`（21 站）／`emission()`；
- `render/terrain_cliff_fallback/walk.rs::refresh`：视域矩形＋块可见＋六面视锥的走查器；
- `render/ubersplat_mgr.rs::advance`：帧推进；
- `render/splat_pass.rs`：GPU 消费。

但产品缺**逐帧输入来源**：`bin/game_client/headless.rs` L267 与 `windowed.rs` L522 都写
`splats: None`，注释只登记「产品入口无叠层池＝显式缺席」。本窗补齐四件事的机械契约：

1. 帧宿主 `CWorldFrameWar3::Update` 里两处叠层推进调用的 dt 来源、门与先后；
2. 视域矩形 `[terrain+0x838]` 四值的生产链与块可见字节的写入条件；
3. 共享槽池（`CTerrain` 0xa0 槽表）的创建/释放/逐帧借用；
4. `w3e → 角记录 → 世界网格` 的映射，供 `vertex_fill::TerrainGrid` 的显式输入落地。

## 2 依赖（只读，不改）

| E-ID | 面 | 本窗用途 |
|---|---|---|
| E-0300 | 叠层三态色刷／走查器 `FUN_6f7414b0`／`FUN_6f740f10` 填充核 | 消费侧契约与位义表 |
| E-0313 | 增补 FXENV-EV5 §2 帧宿主 24 步全序 | 两站位置与先后 |
| E-0231 | 事实G：`FUN_6f3551a0` 三键注册／IdleTick `+0x238` | dt 通道来源 |
| E-0268 | 19/3/8/17/4/7/21 站相对位置 | 站序表 |
| E-0193／E-0262 | `CWorldFrameWar3` 命名锚（vt `0x6f98dcd0`、ctor `FUN_6f35efb0`） | 命名 |
| E-0212 刀15 | `FUN_6f733490`／`FUN_6f743820` w3e 读序 | 角记录位域 |

## 3 机械确证（本窗新增，全部 static 字节钉）

### 3.1 帧宿主两站与两条 dt

- `FUN_6f368480` 恰 2 处 `call FUN_6f770670`：`0x6f368837`（第一站）／`0x6f368892`（第二站）。
- 第一站：门 `cmp [esi+0x38c],0`（`0x6f3687f8`）＋定步 dt＝`mov dword [esp],0x40a00000`
  （`0x6f36882a`，5.0f）；实参 `lea ecx,[ebp-0x90]`／`lea edx,[ebp-0x9c]`。
- 第二站：无条件；dt＝`movss xmm0,[esi+0x238]`（`0x6f368878`）。
- `[wf+0x238]` 帧尾无条件清零 `mov [esi+0x238],0`（`0x6f368a51`）。
- `[wf+0x23c]` 帧头取出 `movss xmm1,[esi+0x23c]`（`0x6f3684af`）＋清零
  `mov [esi+0x23c],0`（`0x6f3684ce`）——**该通道不进叠层推进**，只进精灵时钟域。
- 两站前各有 `FUN_6f76ef80(&[ebp-0x70],8)`（`0x6f36881e`／`0x6f368859`）＝视域矩形重装。

### 3.2 `FUN_6f770670` 八步体

53 条指令，call 序：`6f771060`→`6f714d10`（步 1 地形更新/走查器）→`6f770fe0`→
`vt+0x20`→`6f766ad0`→`6f7668e0`→`6f766c80`→`6f771060`→`6f742860`（步 6 贴花推进）→
`6f766820`。dt 单参 `[ebp+8]` 在 `0x6f770673/697/6fa` 三次重读。

### 3.3 视域矩形链（五体）

`FUN_6f76ef80`(35 条) → `FUN_6f6ee550`(93 条，18 个 `comiss`+`seta` 写 `[ebx+0xb8..0xfc]`
共 18 个双字) → `FUN_6f6eed60`(60 条，初值 `±inf` @`0x6f951e30`/`0x6f98e014`，各轴 ±256
外扩 @`0x6fb6a520/524`) → `FUN_6f7417c0`(29 条，`mov ecx,0x40`＋`rep movsd` 到
`[ebx+0x838]`) → `FUN_6f721b70`(104 条，`[edi+0x100]` 计数 × `[edi+0x104]` 数组步长 0x94)。

块可见字节 `[block+0x4e]`：AABB 命中 `and byte [esi+0x4e],0xfe`（清 bit0）＋`[+0x50]` 时限
检查（`[+0x940]−[+0x50] > 0xc8`）；视锥命中 `or byte [esi+0x4e],1` 并压入 `[edi+0x10c]`
结构（计数 `[+0x110]`、数据 `[+0x114]`）。单源：`FUN_6f7417c0` 唯一调用 `0x6f76efc2`，
`FUN_6f721b70` 唯一调用 `0x6f7417dd`。

### 3.4 共享槽池 0xa0

- ctor `FUN_6f70c2c0`：`0x6f70c30a` 起四连贯零 `[+0x2c4/+0x2c8/+0x2cc/+0x2d0]`；
  同 ctor 内 `lea ecx,[ebx+0x838]`＋`call FUN_6f70de50`（`0x6f70c4b8`）建视域区。
- 建站 `FUN_6f713250`（118 条）8 个调用站；释站 `FUN_6f736750`（21 条）8 个调用站
  （含 dtor `0x6f721570`）；逐帧借用＝`FUN_6f7414b0`（61 条）`[+0x2c8]`×`[+0x2cc]` 步长 0xa0。

### 3.5 w3e → 角记录 → 世界网格（本窗最重）

读链：`FUN_6f72ee70`（魔法 `W3E!`＋版本门 `1<ver && ver-3<9`）→ `FUN_6f733230`（letter→
`[+0x1d0]`、tileset flag→`[+0x1cc]`、逐 id 载 tileset）→ `FUN_6f733490`（`w,h` →
`[+0xb4]=w-1`、`[+0xb8]=h-1`；`ver>=0xb` 再读 2×f32；分配 `w*h` 角记录）→
`FUN_6f729920`（由首/末角记录反解原点四值）。

角记录 28B 位域（`FUN_6f743820` 拼装）：

| 偏移 | 内容 |
|---|---|
| `+0` bits 0..13 | `short_a & 0x3fff`（地面高 14 位） |
| `+0` bits 14..22 | `trunc((row*128 + centerY + 32768)/128)` |
| `+0` bits 23..31 | `trunc((col*128 + centerX + 32768)/128)` |
| `+4` | `(short_b << 18) | tile_index` |
| `+8` 低半字节 | `flag_byte & 0xf`（≥`[+0xf0]` 时清 0） |
| `+9` / `+0xa` | `byte9` / `byte10` |
| `+0xc` | `0xf0 | 0x02(flag&0x10) | 0x04(flag&0x20) | 0x10(flag&0x40) | 0x40(flag&0x80) | 0x80(short_b&0x4000)` |
| `+0x10..+0x18` | 法线（模板 `(0,0,1.0)`） |

世界解（`FUN_6f740ac0`，块网格 4×4 单元）：

```
x = f32(((rec[0] >>  9) & 0x7fc000) | 0x47800000) - 98304.0   == col*128 + centerX
y = f32(( rec[0]        & 0x7fc000) | 0x47800000) - 98304.0   == row*128 + centerY
z = f32(((rec[0] & 0x3fff) | 0x22c000) << 9) - 6144.0         == h14*0.25 - 2048
```

四顶点偏移表（整数表）：`0x6fa583c4 = [0,1,0,1]`（dx）、`0x6fa583d4 = [0,0,1,1]`（dy），
角记录索引 `(row+dy)*(w) + (col+dx)`，即产品 `TerrainGrid::corner` 的
`r*(cols+1)+c`（`cols = [+0xb4] = w-1`）——**产品公式与引擎一致，非差异**。

z 三加成（`FUN_6f727a80(rec, mask)`，`FUN_6f740ac0` 与 `FUN_6f740f10` 都传 `mask=7`）：

- `mask&1`：`+= (byte10 & 0xf) * 128.0 + 2.5791919e-4`（`0x6fb6a6a4`＝`Z_TABLE[9]`、`0x6fbede6c`）
- `mask&2`：`rec[3]&2` 时 `+= FUN_6f726f10(col,row,0)`
- `mask&4`：`[terrain+0x790]` 存在且 `[+0x1c]>0` 时 `+= FUN_6f727660(col,row)`

### 3.6 真档四图机械锚

| 图 | w×h | centerX/centerY | z 值域 | 块列×行 |
|---|---|---|---|---|
| `war3.mpq` (2)BootyBay.w3m | 193×97 | −12544 / −6400 | [−64.75, 269.5] | 48×24 |
| `War3x.mpq` (4)LostTemple.w3x | 161×161 | −9984 / −10496 | [−117.25, 579.75] | 40×40 |
| `War3x.mpq` (6)GnollWood.w3x | 161×161 | −9984 / −10496 | [0, 956] | 40×40 |
| `DotA v6.83d.w3x` | 129×129 | −8192 / −8192 | [−58, 81.25] | 32×32 |

四图全部满足：`tiles_off + 7*w*h == size`、角记录 `w*h` 且 `(col,row)` 双射、
`x==col*128+centerX`／`y==row*128+centerY` 零反例、`FUN_6f729920` 反解 `x_min/y_min`
恰等于头两 f32、跨度恰 `128*(w-1)`／`128*(h-1)`、`z=h14*0.25−2048` 与
`wz=w14*0.25−2048` 零反例。

## 4 验收输入（后续写码窗必须由产品侧生产的显式输入）

| 输入 | 生产方 | 何时消费 | 缺席条件 |
|---|---|---|---|
| `dt_world`（第一站 5.0f 定步） | `[wf+0x38c]≠0` 门内（setter `FUN_6f392270`／`FUN_6f3a7300`） | 每帧帧头后 | 门为 0（无该视觉域） |
| `dt_idle`（第二站 `[wf+0x238]`） | `FUN_6f361830`（IdleTick 载荷累计） | 每帧帧中 | 帧尾清零，恒有值（可为 0） |
| `SplatView{x0,y0,x1,y1}` | `FUN_6f76ef80`→`FUN_6f6ee550`→`FUN_6f6eed60`（六面 AABB 汇集） | 两站前各一次 | 无相机＝不调 |
| `block_visible` | `FUN_6f721b70` 写 `[block+0x4e]` bit0 | `FUN_6f7414b0` 逐槽判定 | 块不在 `[+0x104]` 表内 |
| `frustum`（6 平面＋6 点） | `FUN_6f6eff30` 输入来自 `[ebx+0x60]`/`[ebx+0xc0]` | 走查器每槽 | 无相机 |
| `grid.cols/rows` | `[+0xb4]=w-1` / `[+0xb8]=h-1` | 填充核 | 无地形 |
| `grid.x_min/y_min` | `FUN_6f729920` 由首角记录反解（＝w3e 头两 f32） | 填充核格数换算 | 无地形 |
| `TerrainCorner.height` | `FUN_6f727a80(rec,7)` 三加成后 | 填充核每顶点 | 无地形 |
| `water_bits` | `rec[1]`（`short_b<<18 | idx`） | `flags bit9` 且水层存在 | 无 `[+0x30c]` |
| `slot.class`（imageType） | 建站时定 | `Z_TABLE[class]` 尾加 | 恒有 |

## 5 实现范围（本窗只做证据，不改码）

- `docs/evidence/e0300.md`：新增「增补十六（SPLAT-HOST-EV）」§A–§F。
- `evidence/parsers/probe_worldrender_splat_host_ev.py`：六部分 67 项断言（本窗新建）。
- `evidence/summaries/e0300-splat-host-ev-static.txt`：67/67 PASS，双跑同哈希
  `b1b8ca3e96b0161c94697f6d2f68a063a7f5e8acc8cd742275401f8f2f281a86`。
- `docs/EVIDENCE.md` 索引行、`docs/TRACKS.md`、渲染台账 `w44㉟`。
- E-0313 与英雄配置窗的世界入口／脚本入口：**只读**，未改。

## 6 未决项

1. `[terrain+0xf0]`（`flag&0xf` 钳制上界）的写方未定位；真档实测 `flag&0xf ∈ [7,15]`，
   若上界为 0 则低半字节恒被清零——**语义待定**，不影响 splat 契约（`rec[2]` 不参与位置/高度）。
2. `byte10` 两个半字节的命名：低半字节参与 `z += (b10&0xf)*128.0`（引擎实测），
   与社区文档「低=变体、高=层高」相反；本窗按**指令为准**记录，命名沿留。
3. `FUN_6f726f10`（`mask&2` 支）与 `FUN_6f727660`（`mask&4` 支）的加成本体未转录，
   真档四图 `rec[3]&2` 命中样本存在（DotA tile[11314] `rec3=0xf2`），加成量未量化。
4. 两处 `splats: None` 的接线属写码窗，本窗只给契约；`[wf+0x38c]` 门的上游视觉域归属未定。
5. 他机核实项：本窗全部为盘面静态字节，未运行 War3.exe；双跑同哈希只证确定性，不证运行时序。
