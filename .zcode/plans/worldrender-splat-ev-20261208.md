# SPLAT-EV2 纯取证窗任务记录（世界渲染与模型资产线 `worldrender w44㉝`）

- **日期**：2026-12-08
- **窗口类型**：纯取证窗（零 REA job、零新 E-ID、零 `crates/` 触碰、零 War3.exe 启动/attach、零运行期探针、零视觉推断/OCR/截图）
- **开工基线与号位史**：
  - 开工 HEAD `14feb542cbff31436404d273eb4983760df12bfa`（即任务书所引 SPLAT-W4 提交，在当前 main 可见）；收班前 `git fetch` 见 main 前移 5 笔至 `5fe048a8`（均为对局/菜单线：UANIM-EV6 R190 / TIMER-EV4 R191 / MENU-EV9 R130 / Q8B-W4 R192 / HUD-EV9 R193），世界渲染台账仍停在 **w44 第㉜轮**、`docs/evidence/e0300.md` 未被他窗触碰，本窗认领 **w44 第㉝轮**（号位空闲无冲突）。
  - **任务书派生引用勘正（按公共纪律以实际文件为准）**：任务书括号内记「R167〔14feb542，SPLAT-W4，w44 第㊽轮〕」与「消费注记十一（SPLAT-W4）」——核对实为 `worldrender-parity-ledger.md` **w44 第㉜轮**、`docs/evidence/e0300.md` **消费注记十八（SPLAT-W4）**；消费注记十七①–⑤与正文完全吻合。本窗在 `e0300.md` 续写 **增补十五（SPLAT-EV2）** 避开已有 `增补（SPLAT-EV）` 节名。
- **目标二进制（sha256 实测核对）**：
  - `testdata/WarcraftIIIFrozenThrone/War3.exe`：`487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`
  - `testdata/WarcraftIIIFrozenThrone/Game.dll`：`e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`
- **REA 共享桥状态**：开工实测 `node D:/tools/rea-snapshots/rea-job.mjs --status` → 驱动未运行、Ghidra 桥冷（队列 7），已按纪律未触 `--warm`/`--stop`/队列，全程走查库＋零桥 capstone 5.0.7（`.local/pylib`，定界沿 `probe_e0250e_cells.py` `func_end_off`）＋ `uc_emu32`（unicorn 2.1.4）真字节执行台通道，零新 REA job。
- **权威证据与查库命中（命中即引，零重复取证）**：
  - `E-0300`：增补九 #7/#8（`FUN_6f0eb600` GL 上传/wrap/mip 参数与 `FUN_6f729fc0` FogOfWar 四表 LUT＋`ShadowImageColor=170,0,0,0` 语料钉）、增补十 A/B/E（设备态机位/差量门/类号表）、增补（SPLAT-EV）A–K、消费注记十四–十八；
  - `E-0268`：增补 A/B（17 臂分派与 21 站帧层序）；
  - `E-0264`：`e0264b-static.txt` 行 89 已定位 `FUN_6f7369f0` 唯一宿主 `FUN_6f7376b0`；
  - `E-0304`：增补四/五/六（设备槽 36 `FUN_6f0e5140` / `FUN_6f0eac20` 硬件 `GL_FOG`、NoFog 门 `FUN_6f0ea2d0`、`[TerrainZFog]` 语料值）；
  - `E-0323`：`e0323-camera-fog-static.txt`（`ResetTerrainFog`→`FUN_6f36c390`、`SetTerrainFogEx`→`FUN_6f36d9b0`）；
  - `E-0235` / `E-0274`：`FUN_6f0f17a0` / `FUN_6f0f1370` 基架。
- **并行避让**：主目录在途件（`crates/war3/src/render/terrain_cliff_fallback/index_body.rs`、`docs/evidence/e0231.md`、`e0278.md`、`e0313.md`、`e0334.md`、`e0336.md`、`e0319.md` 及 `battle-*`/`menu-*`/`blight-*` 探针摘要）全程零触碰零卷入。

## 1. 目标

清账 SPLAT-W4（`14feb542`，`e0300.md` 消费注记十八）三项沿留，交付无歧义落码契约给后续纯消费写码窗：
1. **任务①**：站 19 前置 tick `FUN_6f7376b0`（e0300 J 节④）全体、子体与调用边界逐句定谳；
2. **任务②**：站 21 强刷半边 `walk::force_refresh`（`FUN_6f740f10` / `FUN_6f7373d0` / `FUN_6f76f190` 与 `[CWorldFrameWar3 + 0x2fc/+0x300]`）调用方边界全镜像双通道普查定谳；
3. **任务③**：GPU 栅格化 pass 四缺口（消费注记十七①–⑤）逐缺口静态可闭性评估——能静态闭合的全闭，须运行期的列他机配方；连带排查并定谳所有阻塞/勘误。

## 2. 核心定谳与落码契约（详见 `docs/evidence/e0300.md` 增补十五）

### 2.1 任务①：站 19 前置 tick `FUN_6f7376b0` 与 `CTerrainUberSplats`（静态 A1–A8 + 执行台 E1–E3）
- **严格分治**：帧推进与渲染前置色刷为两条分离链路——
  - **每帧推进（世界更新）**：`FUN_6f368480`（2 站：`0x6f368837 dt=5.0f`、`0x6f368892 dt=[+0x238]`）→ `FUN_6f770670`（步 1 `0x6f77068d FUN_6f714d10`〔走查器 `FUN_6f7414b0`〕→ 步 6 `0x6f7706f5 FUN_6f742860(dt)`）→ `FUN_6f7426d0(mgr, dt)`（逆序遍历 `[mgr+8]/[mgr+0xc]`）→ `FUN_6f73ec80(item, dt)`（55 条）：门 `slot != -1 ∧ dt > 1/256.0f (0x3b800000)`，`ticks = ftol_u32(dt * 256.0)`，单次加 `ticks` 同帧级联穿透 `0→1→2`；`state==1 ∧ paused(+0x48)!=0` 冻结 `elapsed=birth`；`state==2 ∧ elapsed>=total(+0x8)` 调 `FUN_6f736750(slot)`、置 `slot=-1`、`elapsed=0` 返 0，由 `FUN_6f7426d0` 将索引压入空闲栈 `[mgr+0x14..+0x20]`。
  - **站 19 前置色刷（渲染层 19）**：`FUN_6f7378d0`（门 `[+0x970]&0x4000`）→ `FUN_6f7276d0`（惰性建 0x24B 管理器 `FUN_6f70cba0`）→ **`FUN_6f7376b0(mgr)`**（17 条，全镜像唯一 E8 调用站 `0x6f7378ea`，零 DWORD）逆序遍历 `[mgr+8]-1..0` 调 **`FUN_6f7369f0(item)`**（131 条，唯一 E8 `0x6f7376c7`，零 DWORD）：`FUN_6f72e0e0` 检 `[+0x2c]!=-1`；**只算色并调 `FUN_6f73c7c0(terrain, slot, &color)`（零脏位改 `[slot+0x48]`），不推进时间、不切状态、不销毁槽**——`state==0`: `t = f32(f64(u32 elapsed))/f32(f64(u32 birth))`, `c_k = trunc_u8(start_k + delta0_k * t)`；`state==1`: 直传 `mid(+0x34)`；`state==2`: `t = f32(f64(u32(elapsed-pause-birth)))/f32(f64(u32 decay))`, `c_k = trunc_u8(mid_k + delta1_k * t)`。随后 `FUN_6f737400(4, 0)` 绘制 class 4。
- **原版关键契约**：`FUN_6f7290b0`（建站 0x50B）：`eps = 2^-22 (0x34800000)`，`abs(birthTime)<eps ⇒ state=1`、**`abs(pauseTime)<eps ⇒ paused(+0x48)=1`（无限驻留态 1，直至 `Finish` `FUN_6f73eb00` 清 `paused` 并切 `state=2`）**；`FUN_6f73eb00` 在 birth 内触发时冻结当前插值色入 `mid` 并重算 `delta1`。装饰静态 UberSplat（`FUN_6f74de40`）直调 `FUN_6f713250(..., 4)`，不入管理器，不受 `FUN_6f7376b0` 作用。

### 2.2 任务②：站 21 强刷半边 `walk::force_refresh` 调用方边界（静态 B1–B6 + 执行台 E4）
- **全镜像双通道普查（E8/E9 + 全镜像 DWORD）**：
  - `FUN_6f740f10` 恰 2 站（`0x6f7373e7` ∈ `FUN_6f7373d0`；`0x6f7414e9` ∈ `FUN_6f7414b0`），0 DWORD（勘误候选：e0300 C 节首句「唯一调用方＝走查器」精化为双站）；
  - `FUN_6f7373d0`（18 条，**无分支/无门/无越界/不清 bit3**，先 `FUN_6f740f10` 后 `FUN_6f737310`）恰 1 站（`0x6f76f198` ∈ `FUN_6f76f190`），0 DWORD；
  - `FUN_6f76f190` 恰 1 站（`0x6f3632a7` ∈ 层 21 处理器 `0x6f363289`），0 DWORD。
- **实名与触发全链**：`[CWorldFrameWar3 + 0x300]`＝**技能范围（AOE）目标指示圈（class 5）0xa0 槽柄**（`FUN_6f36d700` 经 `FUN_6f76d400(..., type=5)` + `FUN_6f76f4e0(slot, 1, 0)` 置 bit9 清 bit10 创建；全镜像恰 2 调用站：`0x6f38c5c5` 进入 AOE 指向、`0x6f390c9c` 退出释放；与建筑放置幽灵 `+0x2f8` `FUN_6f36d870` 互斥）；`[+0x2fc]`＝指针位于世界视口内门（ctor 清 0、`FUN_6f36d700` 矩形命中置 1、视口进出虚槽 `0x6f98dd58` `FUN_6f3679a0` 置 1 / `0x6f98dd5c` `FUN_6f367a90` 清 0）。`FUN_6f368d60`（4 站）按光标世界交点 `z+10.0f (0x6f97b4a0)` 写位置+置脏；`FUN_6f3681c0@0x6f368219` 帧首调 `FUN_6f76f550(slot, 1)` 置 `bit5=0x20`；层 21 `0x6f363289` 满足 `[+0x300]!=-1 ∧ [+0x2fc]!=0` 时调 `FUN_6f76f190` 强刷并绘。这也同时解释了 `case 16 (class 5)` 为何无专属帧层。
- **落码契约**：`walk::force_refresh` 仅在层 21 渲染 AOE 目标指示圈（`single_slot_enabled ∧ single_slot.is_some()`）时由帧宿主调用，其余六站严格只消费帧前 `walk::refresh`。

### 2.3 任务③：GPU 栅格化 pass 四缺口前置评估（静态 C1–C5 + 执行台 E5–E10）
**总评**：消费注记十七①–⑤ **全部在静态字节面闭合（GPU 栅格化 pass 前置全解锁）**，仅动态地图状态/驱动像素对照归可选他机运行期配方：
1. **缺口①（采样 wrap/clamp，`FUN_6f73ca20`）→ ✅ 静态全闭**：非 UberSplat（`class 0/1/2/3/5`）`flags & 0x3f = 0x01`（`LINEAR/LINEAR`，`WRAP_S/T = GL_CLAMP_TO_EDGE (0x812f)`〔`0x6fbc5e94` 检 `GL_EXT_texture_edge_clamp`；无扩展落 `GL_CLAMP 0x2900`〕，单层无 mip，32bpp）；UberSplat（`class 4`）`flags & 0x3f = 0x02`（`MAG=LINEAR, MIN=LINEAR_MIPMAP_NEAREST (0x2701)`，S/T 同钳，完整 mip 链）。`0x6f73cb1a` 未初始化高 26 位栈残值在缓存键 `FUN_6f1964a0` 与上传体 `FUN_6f0eb600` 两端均被严格忽略（E5b 真字节验证）。
2. **缺口②（纹理单元模式，`FUN_6f0eb230`/`FUN_6f0e5220`）→ ✅ 静态全闭**：绑定块 `0x6fbedb08` 经 `FUN_6f0e44a0` 上电清 0，`FUN_6f704970` 恒写 `+0x04=1`（unit 0 mode），unit 1 `+0x08/+0x10` 全镜像 0 引用恒 0；`FUN_6f0e5220` 正名为已绑纹理脏检查门；`FUN_6f0eb230` 恒对 unit 0 发 `glTexEnvi(GL_TEXTURE_ENV, GL_TEXTURE_ENV_MODE, GL_MODULATE=0x2100)`、关 unit 1（E6）。
3. **缺口③（逐顶点色 GL 类型与分量序，`FUN_6f0f1370`/`FUN_6f0f12f0`）→ ✅ 静态全闭**：回退路走 `CGxDeviceOpenGl` 槽 24..30（格式 `0,3` → 跳表 `0x6f0f1690[3]=0x6f0f163f` → `FUN_6f0f12f0` → 槽 28 `FUN_6f0f1750` `glDrawElements`）；`FUN_6f0f12f0` 开 `GL_COLOR_ARRAY` + `GL_COLOR_MATERIAL(0xb57)`（唯一 `glColorMaterial@0x6f0ea9f0` 固定 `GL_FRONT_AND_BACK, GL_AMBIENT_AND_DIFFUSE`），`glColorPointer(4, GL_UNSIGNED_BYTE=0x1401, 0, [dev+0xba4])`，逐顶点（stride=4 或 stride=0 常量铺满）将小端 `0xAARRGGBB` (`[B,G,R,A]`) 洗牌为内存 `[R,G,B,A]`（wgpu `VertexFormat::Unorm8x4`）（E7）。class 4（Lighting ON）顶点色经 `GL_COLOR_MATERIAL` 覆盖材质 A&D 受场景灯照后再 `GL_MODULATE` 纹；其余 5 类（Lighting OFF）直与纹 `GL_MODULATE`。
4. **缺口④（雾参数三条正交通道 + 重大勘误）→ ✅ 机制与配置源静态全闭**：
   - (4a) **硬件 `GL_FOG`**：`CWorldFrameWar3+0x334` `CFog` 由 `FUN_6f36c390` 初始化/复位自 `[TerrainZFog]`（语料 `Style=0(GL_LINEAR), Start=3000, End=5000, Density=0.5, Color=(255,0,0,0)`），唯一覆盖口 `FUN_6f36d9b0` 恰 2 站（w3i `FUN_6f366e10`、JASS `SetTerrainFogEx` `FUN_6f1f6bb0`），经 `FUN_6f0eac20` 差量同步（E10）且受 `Gfx NoFog` 门控；
   - (4b) **逐顶点战争迷雾查色 `FUN_6f725d90`**（bit7）：`FUN_6f725e80` 减偏置 `64.0f` 经 `FUN_6f7231a0` 查 `[+0x9c4]`（受 `[+0x970]&0x200` 位 9 与角 `&0xc0` 边界位控制）查表 2/3（`[+0x9dc]` 32bpp / `[+0x19dc]` 16bpp ARGB4444 展开；产品 `terrain_fog_lut.rs` 表 2/3 已在库，E8 真字节验证；顺记 `FUN_6f7231a0` 负格 `shr 31` 折叠怪癖）；
   - (4c) **重大勘误候选（对 E-0300 增补 SPLAT-EV G 节）**：`FUN_6f7261d0@0x6f7261da` 为 `lea edx, [esi + 0x48]`（**直接取槽色地址，并非调用方未定义链载 `edx`**！E9 传未映射毒 `edx=0xDEADBEEF` 零崩证伪）；`[CTerrain + 0x2fc]` 全地形带唯一写方 `FUN_6f70be00@0x6f70c8d1` 读 `[FogOfWar] ShadowImageColor`（基准语料 `170,0,0,0 = 0xaa000000`，非运行期动态雾色）。
5. **缺口⑤（alpha test 等价）→ ✅ 语义静态闭＋wgpu 承载定稿**：`FUN_6f0eb230` 下发 `GL_ALPHA_TEST` + `glAlphaFunc(GL_GEQUAL=0x206, 4 * f32(0x3b808081) = 0x3c808081)`；wgpu 片元着色器在 `GL_MODULATE` 后执行 `if (out_color.a < f32::from_bits(0x3c80_8081)) { discard; }`，混合恒 `SrcAlpha / OneMinusSrcAlpha / Add`（无 `glBlendEquation`/`glBlendFuncSeparate`）。

## 3. 实现范围（纯取证窗，零 `crates/` 改动）

- 探针脚本：
  - `evidence/parsers/probe_e0300_splat_ev_static.py`（sha256 `b66dab695d1526ba9ab526cd1140a63795f5a3333f380f0c8370a239c627bbf8`）
  - `evidence/parsers/probe_e0300_splat_ev_emu.py`（sha256 `e8256655d39827c207030839a5529239f650e6f34f9274aaeabf12364bd6ad82`）
- 确定性摘要：
  - `evidence/summaries/e0300-splat-ev-static.txt`（5,740 B，sha256 `f339d77df50981a787e7f39ac8ddd350f450c4779d0487ec8e289170af2857c7`）
  - `evidence/summaries/e0300-splat-ev-emu.txt`（3,897 B，sha256 `dd0685a19bb664193ffb808b65fb0aac9edcd3fb7cfb8e91c5843e81723e15b2`）
- 账目文档：
  - `docs/evidence/e0300.md`（认领块 + 增补十五 `SPLAT-EV2`，纯 CRLF 追加）
  - `docs/EVIDENCE.md`（E-0300 行增补 token，BLOBFILE 自 HEAD 构造）
  - `docs/TRACKS.md`（台账末节索引世界渲染行 + TR-RENDER 前沿行，BLOBFILE 自 HEAD 构造）
  - `.zcode/plans/worldrender-parity-ledger.md`（w44 第㉝轮，BLOBFILE 自 HEAD 构造）
  - `.zcode/plans/worldrender-splat-ev-20261208.md`（本任务记录）

## 4. 未决项与他机运行期配方

1. **静态留白（不阻 GPU pass 落地）**：
   - `FUN_6f7369f0` 通道溢出行为：在正常 `[0,255]` 输入下插值恒落 `[0,255]`，异常超界时 `cvttss2si` 取低 8 位无饱和（已真字节钉定，不猜）；
   - `terrain_fog_lut.rs:38` 顺带目击一处既有字面量 `0x3e19_99a`（缺 1 位十六进制，原版 `0x3e19_999a`）——纯取证窗零 `crates/` 改动，登记交消费窗自核；
   - `splat_draw.rs` / `constant_color.rs` 现行 `SplatColorInputs { fog_color, chain_edx }` 接口可在后续纯消费窗按本窗 E9 勘误重构为 `shadow_image_color: u32`（去伪 `chain_edx`、正名 `ShadowImageColor`）。
2. **可选他机运行期验证配方（本机禁开 War3.exe，仅他机执行、全程只读零注入）**：
   - R1（GPU 栅格化像素对拍）：他机窗口模式载入基准图（BootyBay），含选圈（class 1）、单位影（class 0）、建筑/法术 UberSplat（class 4，检验 Lighting ON + mipmap + `FUN_6f7376b0` 三态渐变）与施法 AOE 指向圈（class 5，站 21 强刷），对照产品 GPU pass 离屏帧像素哈希与区域均值；
   - R2（动态 FOW `[host+0x9c4]` 与 `[host+0x970]&0x200` 实时状态）：只读探针采集对局活帧中战争迷雾字节分布，核对 `bit7` 叠层槽逐顶点色实值；
   - R3（无 `GL_EXT_texture_edge_clamp` 老驱动回退 `GL_CLAMP 0x2900`）：现代桌面 GPU 恒支持 `CLAMP_TO_EDGE`，无需作为首版阻塞。

## 5. 验证结果

- 零桥静态探针：`probe_e0300_splat_ev_static.py` **34 passed / 0 failed**，`--write` 与 `--check` 逐字节一致，双跑 stdout sha256 同 `f339d77df50981a787e7f39ac8ddd350f450c4779d0487ec8e289170af2857c7`；
- 零桥执行台探针：`probe_e0300_splat_ev_emu.py` **17 passed / 0 failed**，`--write` 与 `--check` 逐字节一致，双跑 stdout sha256 同 `dd0685a19bb664193ffb808b65fb0aac9edcd3fb7cfb8e91c5843e81723e15b2`；
- 索引格式门：`crates/war3/tests/evidence_index_format.rs` **5 passed / 0 failed / 0 ignored**（`RUSTC_EVFMT_EXIT=0`，0.07s；实录：主目录跑 `cargo test --workspace --test evidence_index_format` 时遇菜单在途窗 `menuflow/lan.rs` 暂时破编译〔`E0425`/`E0061`〕，按协作纪律不代修他窗代码，改以 `rustc --edition 2021 --test crates/war3/tests/evidence_index_format.rs` 直接编译运行纯 `std` 源码对抗 `EVIDENCE.md.blob` 实测全部 5 项守卫，日志留存 `.local/splat-ev2-20261208/evfmt_rustc.log`）；
- 全量未跑（纯取证窗零 `crates/` 改动；多窗口令 2026-12-05）。
