# E1 窗任务记录：昼夜与天空／天气·闪电·特效／图像·漂浮文字·地面贴花三块视觉环境 native 面取证（E-0313）

- **日期**：2026-12-02
- **窗口角色**：E1 窗（纯取证，零 `crates/` 行为码、零 REA job、零 War3.exe 启动/attach）
- **开工基线**：`git fetch` 后 `HEAD == origin/main == 6932967a`（菜单 M13 消费刀，第 81 轮），开工时工作树干净；开工数分钟后工作树出现他窗在途（Q2-W＝E-0311 消费窗、I2-W＝E-0309 消费窗、T1 取证窗 E-0314），零交集不触碰。
- **目标二进制哈希核对**：
  - `testdata/WarcraftIIIFrozenThrone/Game.dll`：`e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（一致）
  - `testdata/WarcraftIIIFrozenThrone/War3.exe`：`487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`（一致）
- **新登证据 ID**：**E-0313**（任务书令预先错号；动手前全库 grep `E-0313|e0313` 在 `docs/`、`.zcode/plans/`、`evidence/summaries/`、`evidence/parsers/` 零命中，唯一假阳性＝`evidence/harness/captures/.../bundle.json` 里一串 sha256 子串）。
- **台账轮号**：`battle-parity-ledger.md` 开工时末节 R48；其间 R49=I2-W、R50=Q2-W、R51=T1 先落 main，本窗按让号惯例顺延落 **R52**（提交前 `git fetch` 对账 HEAD=`e3145463`）。
- **REA 桥**：`node D:/tools/rea-snapshots/rea-job.mjs --status` → 驱动未运行、桥冷、队列 22；本窗零 job 不受影响，全程零桥 capstone＋`uc_emu32`（`--selftest` 10/10）。
- **目标**：打通 `docs/matrix.md` §3.3 三块空白行——「昼夜/天空」（5 native）、「天气／闪电／特效 native 族」（18 native）、「图像（CreateImage 族）」（10 native）＋漂浮文字（TextTag 13）＋地面贴花（Ubersplat 7），交付对象生命周期、参数表/SLK 数据源、headless 数据面 vs 渲染提交边界、首批可落码契约 E1–E6 与真字节验收向量。

## 已有证据引用（查库先行，不重复取证；只引用不改他档原文）

- **E-0211**（`crates/war3/src/jass/native_table.rs`）：71 个目标 native 入口地址与签名（含 Save/Load*Handle 10 名与 `ConvertEffectType`/`GetAbilityEffect*`）。增补V：`SetDayNightModels 0x6f1f4940`→CGameUI 门→`FUN_6f366f10`（光照域 day/night 惰建＋回调对）；增补X：`GetFloatGameState 0x6f1e2500`＝`param==2` 特例；增补N：软浮点族（`FUN_6f0527e0` 乘、`FUN_6f0529d0` 加、`FUN_6f0528b0` 减、`FUN_6f052af0` 除＝近似倒数＋位同→1.0f 快路径、`FUN_6f053b90` int→real）。
- **E-0248**（`docs/evidence/e0248.md`）：CGameState（vt `0x6f974908`）格选择器 `FUN_6f2676d0(id)=this+8+id·0x10`（浮点）/`FUN_6f2676f0(id)=this+0x3c+id·0x10`（整数）；`GAME_STATE_TIME_OF_DAY=2`；`FloatListener::vftable=0x6F9528EC`；槽域解析原语 `FUN_6f037350`。
- **E-0247/E-0264**：`CEffectImage/CEffectImagePos/CEffectImageFogged` RTTI（差报 vt+0x20 空桩域）；E-0264 选圈＝`FUN_6f76d5f0(!dotted)`→`FUN_6f76f510` 上色／`FUN_6f76f520` 脉冲／`FUN_6f76f910` 隐藏（本窗图像 setter 的既有调用方）。
- **E-0257**：`FUN_6f6a0ad0`=`return this[+0x28]`（位置对象域 getter）、`FUN_6f185ca0`（附加点装载）。
- **E-0250**（红线邻档，只引用）：`GetLocationZ 0x6f1e3280`→`FUN_6f6320b0(x,y,1)`＝`FUN_6f76fab0` 基面高与 `FUN_6f76e630` 上覆物修正取大；管理器单例 `[0x6fbc5fb0]`（`FUN_6f0337f0` 建、`FUN_6f033890` 句柄表、时钟头 mgr+0x14、`FUN_6f032600` walker、`FUN_6f030850` 帧更新）；执行台先例 `probe_e0250h_walk_emu.py`（`run_thunks` 静态 cell 初始化）。
- **E-0235**：`744680=CWeatherEmitter ctor`（Ghidra 直标 vftable；RTTI 名 `.?AVCWeatherEmitter@@` 在 `e0002-rtti-all-classes.txt`）——天气子系统独立面沿留项⑤，本窗只做 native→管理器→记录层，发射器求值/绘制不取。
- **E-0300** 增补十一（**红线档 `e0300.md` 与 `worldrender-parity-ledger.md` 零触碰，只交叉引用**）：首模板槽创建链 `0x6f7290b0→0x6f713250`（`0xa0` 槽元素 ctor `FUN_6f70d8e0` 全库恰 2 调用方）→写槽号入 `ubersplat_rec[+0x2c]@0x6f7291dc`。
- **E-0134/E-0147**：`FUN_6f76f800`（UBR 装载三步 `FUN_6f771060/FUN_6f7276d0/FUN_6f73cfb0`）；`FUN_6f73cfb0` 容量门 `param_1 < *(uint*)(this+8)`。
- **E-0229**：SLK/Database 对象数据库域（产品侧 `slk.rs`）。

## 资源依赖（四档 MPQ 覆盖序 War3Patch(8) > War3xLocal(3) > War3x(1) > war3(0)）

| MPQ 内路径 | 生效档 | 大小 | sha256 前 16 |
|---|---|---|---|
| `Scripts\common.j` | War3Patch.mpq | 166690 B | `9cb04da1c75dd300` |
| `Units\MiscData.txt` | War3Patch.mpq | 2248 B | `430bbacfba248704` |
| `UI\MiscData.txt` | War3Patch.mpq | 9954 B | `d097d3cbb4a03719` |
| `UI\MiscUI.txt` | War3Patch.mpq | 6348 B | `d9ed958d99793d9c` |
| `UI\SoundInfo\MiscData.txt` | war3.mpq | 127 B | `d731cba5ce65733f` |
| `Units\MiscGame.txt` | War3Patch.mpq | 6145 B | `2228cf869991d6ec` |
| `Splats\LightningData.slk` | War3x.mpq | 3539 B | `5583399165cde950` |
| `TerrainArt\Weather.slk` | War3x.mpq | 13095 B | `9102c66f3693e415` |
| `Splats\UberSplatData.slk` | War3Patch.mpq | 17926 B | `eb54ec7249ee6885` |

## 零桥读数草稿（待探针机械钉定；探针为唯一入档口径）

- **Misc 装载表** `0x6fb592f8..0x6fb59308` 五档：`Units\MiscData.txt`／`UI\MiscData.txt`／`UI\MiscUI.txt`／`UI\SoundInfo\MiscData.txt`／`Units\MiscGame.txt`。**DayLength=480／Dawn=6／Dusk=18／DayHours=24 在 `Units\MiscData.txt` [Misc]（非任务书所写 MiscGame.txt；MiscGame.txt 无此四键）**。
- **Q1**：CGameState＝`[host+0x1c]`（`FUN_6f1c3200` 惰建，ctor `FUN_6f262a60`，sizeof `0x350`，分配器静态初始化 `0x6f008120`＝`FUN_6f04d0a0(0x6fbe4eac,0x350,1)`）；`TIME_OF_DAY`＝浮点格 2＝`world+0x28`；`+0x5c`＝昼夜速率 float 属性（vt `0x6f96fd60`）；`+0x6c`＝暂停位域（bit0＝SuspendTimeOfDay）；`+0x70`＝恒速推进器令牌；`+0x74`＝`DayHours` 上穿监听（键 `0x80262`）；`+0x78/+0x7c`＝Dawn/Dusk 监听（键 `0x80263`）；`+0x80`＝整数属性（vt `0x6f96fd88`，isDay）；`+0x2c8`＝TextTag 管理器（ctor `FUN_6f876550`，vt `0x6fa67a50`）。重挂钟 `FUN_6f26df90`：`rate=(scale×DayHours)÷DayLength`（软浮点乘＋近似倒数除），推进器`FUN_6f03af40(cell,&tok,&rate,0x6fbb81d4)`；回卷＝`vt+0x0c FUN_6f26b550` 跳表键 `0x80262`→`TIME_OF_DAY:=0.0`，键 `0x80263`→`FUN_6f266020`（`Dawn<=T<Dusk` 判昼并整型写＋事件 `0x80264/0x80265`）。光照域＝`[CGameUI+0x3bc]`：day 模型 `[light+0x338]`、night `[light+0x33c]`、天空 `[light+0x354]`＋RCString `[light+0x348]`。
- **Q2**：`DestroyEffect`→`FUN_6f1cf250`（句柄表 `FUN_6f268380`→代理对象＋`+agl` 域验活＋引用计数）→尾跳代理 `vt+0x9c`。闪电：管理器 `[FUN_6f770f50()+0x34]`（0x30 B，ctor `FUN_6f879fa0`），活动表/空闲表/旗表；记录 0x8c B（ctor `FUN_6f879ed0`）：`+0` 起点 vec3／`+0xc` 终点 vec3／`+0x18/+0x1c` 两浮点／`+0x38` 颜色 dword／`+0x3c/+0x40/+0x44` 三浮点／`+0x48` 脏位；句柄＝索引+1；`FUN_6f87a930` 销毁只清表项＋回收索引（记录不释放）。颜色：`SetLightningColor` 逐分量 `(int)(c×255.0f)` 经 `cvttss2si` 取低 8 位拼 `A<<24|R<<16|G<<8|B`（**无钳制**，常量 `0x6f956ab0=255.0f`）；getter＝分量÷255.0。
- **Q3**：天气管理器 `[world+0x78c]`（0x48 B，ctor `FUN_6f7445a0`，`+0x44` 初值 1）；`FUN_6f7453f0(mgr,&rect,effectId)` 记录 0x2c B；`FUN_6f746f30` enable／`FUN_6f746910` remove。
- **Q4**：图像记录 0xa0 B（数组头 `world+0x2c4`：容量/计数/数组/增长；首空闲槽按 `flags&1==0` 复用，容量按 2 的幂≥8 增长，**无固定上限**）；`-1`＝空句柄；贴花集合 `CTerrainUberSplats@[world+0xb0]`（0x24 B，ctor `FUN_6f70cba0`），槽分配 `FUN_6f713ca0`（空闲表 LIFO），记录 0x50 B（ctor `FUN_6f70cb70`），class 4＝`FUN_6f7290b0` 内建一条 imageType=4 的图像记录 `[rec+0x2c]`；TextTag 池硬上限 `[0x6fa67a48]=100`（记录 0x34 B，`FUN_6f8770e0` 门 `idx<100`），默认 lifespan=100.0／fadepoint=90.0／age=0／color=0xFFFFFFFF／flags=0xB（permanent|visible）。

## 计划研究问题

- **Q1** 昼夜时间推进与天空模型：转录 5 native，核对 TIME_OF_DAY 步进公式、暂停/恢复/改速率的重挂链、24 小时回卷与 Dawn/Dusk 判昼；`uc_emu32` 对拍速率、暂停位、回卷、昼夜分类。
- **Q2** 特效与闪电：`AddSpecialEffect*`/`DestroyEffect` 生命周期边界；`AddLightning/Ex`、`MoveLightning/Ex`、`DestroyLightning`、`Get/SetLightningColor`；`LightningData.slk` 字段；颜色截断打包真字节对拍。
- **Q3** 天气：`AddWeatherEffect/Enable/Remove`，`Weather.slk` 与 rect 绑定、显隐位。
- **Q4** 图像/漂浮文字/地面贴花：池上限、字段全表、`CreateUbersplat` 与 `CTerrainUberSplats` class 4 槽对接。

## 实现范围

- 纯取证：新建 `evidence/parsers/probe_e0313_fx_env_static.py`、`evidence/parsers/probe_e0313_fx_env_emu.py`（及摘要 `evidence/summaries/e0313-fx-env-static.txt`、`evidence/summaries/e0313-fx-env-emu.txt`）、新建 `docs/evidence/e0313.md`；增量更新 `docs/EVIDENCE.md`（索引行＋工作尾认领注记）、`docs/TRACKS.md`、`docs/matrix.md` §3.3 三行、`.zcode/plans/battle-parity-ledger.md`（文末追加 R52）。
- 零 `crates/` 行为代码触碰；`docs/evidence/e0300.md`、`worldrender-parity-ledger.md` 零触碰。

## 未决项（已全量入档 `docs/evidence/e0313.md`，不阻首批 E1–E6 headless 消费）

- **U-1**：`CWeatherEmitter` 粒子物理与渲染绘制（交叉 E-0235；本窗闭合到 512 格记录与 `[world+0x22ec]` 音区回调边界）。
- **U-2**：闪电段细分/噪声几何、贴花逐帧相位推进循环（birth→paused→decay）与 TextTag 逐帧老化/淡出销毁循环。
- **U-3**：MDX 死亡动画时长真源（`DestroyEffect` `vt+0x8c`）与模型骨骼/附加点解析真源（`FUN_6f185ca0`）。
- **U-4**：软浮点整数模型 NaN/Inf 特殊值分支（有限数域 12000 向量 0 不符；另登记 E-0211 增补N「+−×=IEEE」勘误候选）。
- **U-5**：`SetImageAboveWater` 读取第 3 栈槽残留与 9 个图像 native 缺少句柄上界检查的产品侧安全口径定案。
- **U-6**：光照域模型装载回调体（`0x6f36ea90/6f362650/6f36ea70`）与 DNC/天空切换绘制。
- **U-7**：TextTag 屏坐标投影与 UI 帧字高排版（`FUN_6f0cece0`）。

## 验证结果（聚焦口径：纯取证零行为码，全量未跑）

- 静态探针：`python -I evidence/parsers/probe_e0313_fx_env_static.py --write` 及复跑 → **16/16 PASS**，双跑同哈希 `910cbad652ec96638fe30e71048f154ead258493be080132dedc442b4a366835`（脚本 sha256 `d6f23e0b8d3b433d84f1a159df7d351225f6b8e9a86eeea038e99ff3532ae954`）。
- 真字节执行台探针：`python -I evidence/parsers/probe_e0313_fx_env_emu.py --write` 及复跑 → **90/90 PASS**，零 `SyntaxWarning`，双跑同哈希 `1483ba5a8c2e05aa883f151534a1256e58c7f417b6445ef817652ab574a5aa1b`（脚本 sha256 `340196c94f775e569ad43702def9096a66600ac6d6edf1537ee57008f6aaadb9`）。
- 索引格式回归：`cargo test --workspace --test evidence_index_format` → **5 passed; 0 failed; 0 ignored**（0.01s）。
- 约束核对：零 `crates/` 改动、零 REA job、零 War3.exe 启动/attach、`docs/evidence/e0300.md` 与 `worldrender-parity-ledger.md` 零触碰。

## 工作笔记（本窗持久稿；探针定稿后以摘要为准）

- **开发位置**：探针分片草稿在 `.local/e1-fx-env/emu_part1..4.py`（part1＝docstring/Rig/软浮点整数模型/Misc 桩；part2＝WorldRig＋section_a；part3＝install_clock_stubs＋section_a2；part4＝section_a3），拼装目标 `evidence/parsers/probe_e0313_fx_env_emu.py`；零桥小工具同目录 `xlib.py`（capstone＋函数表）、`fx.py`（call/imm/data xref）、`rd.py`、`dumpf.py`（注意：`dumpf` 用 `PeImage.dis`，调用目标曾与原始字节不符——** critical 读数一律用 `xlib.md.disasm` 原始字节**）。`t_sec.py a|a2|a3` 分节试跑。
- **已过（2026-12-02）**：section_a 2/2（A1 速率读写钳制＋差报＋重挂门；A2 暂停/恢复/令牌释放序/清零重挂）、section_a2 4/4（A3 重挂速率 12 向量逐位＝`fdiv(fmul(scale,DayHours),DayLength)`、门①②；A4 跳表 19 键）、section_a3 2/2（A5 昼夜判别 16 向量；A6 模型/天空 6 步）。
- **软浮点整数模型（part1）**：`soft_add_model/soft_sub_model/soft_mul_model/fdiv_model(含 recip_model)` 对引擎 FUN_6f0529d0/6f0528b0/6f0527e0/6f052af0 各 3000 随机向量**逐位全等**；引擎 vs IEEE：加法 1–2 ulp 占 8.2%、乘法 1 ulp 占 47.6%（截断无舍入位）、除法近似倒数 ≤5 ulp 占 99.9% → **E-0211 增补N「+−×=IEEE 软浮点」勘误候选**（待入档）。
- **已钉事实（真字节）**：默认时钟速率＝scale 1 × DayHours 24 ÷ DayLength 480 = `3d4ccccd`（0.0500000007 游戏小时/秒，即 20 秒=1 游戏小时）；`SuspendTimeOfDay(false)` 在 flags 已 0 时仍重挂（每次清到 0 都调 FUN_6f26df90）；`SetTimeOfDayScale` 仅 flags==0 时经 suspend(1)+resume(1) 重挂；跳表 `0x6f26b5f0`=`00 01 06 06 06 02 06 03 04 06 06 06 06 06 06 05`、目标表 `0x6f26b5d4`={571 wrap, 58d daynight, 59b b3f0, 5aa→call 0x6f26b600(de20), 5b8→call 0x6f26b620, 5c6→call 0x6f26b540, 5cb ret1}；昼夜：T<Dawn→(dir1,Dawn+0.01)→+0x78；Dawn≤T<Dusk→(dir0,Dawn−0.01)→+0x78＋(dir1,Dusk+0.01)→+0x7c；T≥Dusk→(dir0,Dusk−0.01)→+0x7c；isDay 变化→整型写＋vt+0x14(键 0x80264 昼/0x80265 夜)＋FUN_6f661060(0x6f266010,evt,4,6,0x1f)；SetDayNightModels：day/night 惰建复用（空 id 仍调串函数得 NULL，由光照域体判零跳过）；SetSkyModel：入口判零、每次先 release 再重建、RCString[light+0x348]:=串。
- **LightningData 列号结构**（FUN_6f766cb0 真字节跑通：`[0]`=表头、`[4]`=Name、`[8]`=comment、`[0xc]`=Dir、`[0x10]`=file、`[0x14]`=AvgSegLen、`[0x18]`=Width、`[0x1c]`=A、`[0x20]`=R、`[0x24]`=G、`[0x28]`=B、`[0x2c]`=NoiseScale、`[0x30]`=TexCoordScale、`[0x34]`=Duration；每个 lookup 结果存入下一槽）。CLightningInfo 行记录（vt 0x6fa5a6ec，ctor FUN_6f75f480 真字节）：**+0x20 AvgSegLen、+0x24 Width、+0x28 ARGB、+0x2c NoiseScale、+0x30 TexCoordScale、+0x34 Duration**、+0x38 RCString(file)、+0x44 RCString(dir)、+0x50 纹理、+0x54 旗。闪电记录（ctor FUN_6f879ed0，0x8c B）：+0x18 AvgSegLen、+0x1c Width（ctor 默认 −2.0/1.0）、+0x38 颜色、+0x3c NoiseScale、+0x40 TexCoordScale、+0x44 Duration、+0x48 脏位。（早期草稿把 +0x20/+0x34 读反，以本条为准。）
- **B 节已过（2026-12-02，分片 emu_part5..8）**：`b` 20/20（闪电：颜色截断打包无钳制／getter=byte÷255／Add·Move·Destroy 生命周期＋同句柄双销别名怪癖）；`b_slk` 5/5（列号结构＋单行读入器 FUN_6f762860→记录构造→行赋值 FUN_6f7614d0→取数 FUN_6f764610→AddLightningEx 端到端：装载路径 `Splats\LightningData`（无扩展名）、单例 [0x6fbee124] 0x38 B；纹理路径=Dir+"\"+file（**Dir 空串仍拼 "\"**）；int 单元读作 float 走 cvtdq2ps、float 单元读作 int 走 cvttss2si、颜色取四列低字节；file 缺失→不装纹理、旗仍 1；SLK 无此行→兜底全零行 +0x54=0→句柄 0）；`b_fx` 13/13（特效入口：AddSpecialEffect 取地面高 FUN_6f6320b0(-1,0,{x,y},1)→工厂 FUN_6f6ba350(&out,0,0,flag)→vt+0xa4(obj,&x,&y,&z,&0.0[0x6fbb81d4],路径,1,extra=0)→域门（对象域='lga+'∧[+0x20]==0）→FUN_6f2651d0(world,obj,0)；null 路径不设门；Loc=[位置+0x24]/[+0x28]；Target：附加点串 Storm #504 以空格切段入表、段数非零再追加部件附加名表（[部件+0x30]→FUN_6f323020，FUN_6f1a1ea0 真字节追加）、**空串→null**、段名数组指针＋总段数传 FUN_6f185ca0/FUN_6f6ba4a0(部件,路径,附加点 id,0,数组,段数)；effecttype 跳表 0x6f1e1584（type−1）：1→FUN_6f3265e0、2→6f323430、3→6f326340、4→6f322e60、5→6f324730、6→6f3244a0、0 与 ≥7→缺省 6f323c60（臂实参 ecx=能力码 edx=index，零栈参；FUN_6f1e1520=ecx 能力码、edx type）；AddSpellEffectTarget 名称变体的门比较 −1 而 FUN_6f1d9b60 永不返 −1 → 未知名以码 0 进取值臂）；`b_fx2` 3/3（DestroyEffect：dur=vt+0x8c(this,1,0,1)；**dur==0∧宿主死亡→立即销毁（FUN_6f0434f0(&this[0x2c]) 取消＋vt+0x5c）；dur≠0（含 NaN/负）∧宿主死亡→以 dur 起定时器旗 1；宿主存活→以 Misc「EffectDeathTime」起定时器旗 0**；FUN_6f043700(&this[0x2c],&dur,0xd01c4,this,0,旗)；宿主死亡＝对象域 'lga+'∧[+0x20]==0∧[+0x14] 位 31；Fogged 变体 FUN_6f6baa70：([+0x78]&[+0x7c])≠-1→FUN_6f044150→域门→宿主 vt+0x98 再尾跳；句柄门 h=0/＜0x100000/表项空/代理域门）。
- **C 节已过（2026-12-02，分片 emu_part9，`c` 18/18）**：世界单例 [0x6fbee158]（0x22f0 B，ctor FUN_6f70be00；+0xc4 地图界 16 B、+0x78c 天气管理器、+0x970 选项位、+0x22ec 音区回调函数指针字段）；rect 对象 +0x24/+0x28/+0x2c/+0x30 = x1/y1/x2/y2（句柄空→null 且不惰建）；管理器 0x48 B ctor FUN_6f7445a0(mgr,世界)：[mgr+0]=世界、[mgr+4..0x10]=地图界、[mgr+0x44]=总开关=(世界[+0x970]>>12)&1（FUN_6f745ac0）；FUN_6f745ed0 建 512 格网格（列=trunc((maxX−minX)/512)+1、行=同；单元 0x2c B：+0 x0/+4 y0/+8 x1/+0xc y1/+0x10 地面高/+0x14..0x20 列表头/+0x28 地形查询；索引=列×行数+行）；**句柄=最小未用非负整数（首条=0，即 JASS null）**；记录 0x2c B：+0 句柄、**+4=字节翻转后的 effectId**（JASS 0x526C6169 'RLai'→0x69616c52 内存序串）、+8..0x14 覆盖网格单元指针表头、+0x18..0x24 逐坐标钳制 rect（comiss：>上界取上界、≤下界取下界，不改 x1/x2 次序）、+0x28 使能旗（**新建=0 禁用**）；覆盖单元数=(x1c−x0c+1)×(y1c−y0c+1)，c=trunc((坐标−下界)÷512.0f)（SSE），先列后行，每格调 FUN_6f745280(单元,effectId)（单元内建/复用原型并增引用，返回值不存），退化 rect→0；Enable(h,flag)：旗同→直接返回；否则置旗＋逐单元 FUN_6f746ee0(单元,effectId,flag)＋FUN_6f746fd0(mgr,序号,(总开关&&旗)?1:0)（音名=FUN_6f7457c0(库,effectId) 非空且非「-」且 [世界+0x22ec] 非空→回调(音名,旗,中心y,中心x,高,宽)，中心=(a+b)×0.5f）；Remove(h)：逐单元 FUN_6f746850(单元,effectId)＋末条覆盖法移除；未知句柄 Enable/Remove→本地化警告「WESTRING_WARNING_BADWEATHEREFFECT: <句柄>」显示(FUN_6f7029f0(&串,0)) 后返回。Weather 文本库：单例 [0x6fbed484]（0x1cc B，ctor FUN_6f744520）＝通用 SLK 文本库 FUN_6f6c0670(库,"TerrainArt\Weather",键列"effectID")，注册 44 字段（name,texDir,texFile,alphaMode,height,angx,angy,emrate,lifespan,veloc,accel,var,texr,texc,head,tail,taillen,lati,long,midTime,redStart..alphaEnd,scale*,hUV*,tUV*,AmbientSound,useFog,version）；**native 数据面不读 Weather.slk**（effectId 原样入记录，SLK 只被原型/音名侧读）。
- **D 节＋S 节＋静态探针＋入档全闭（2026-12-02）**：`d_img` 6/6、`d_ubr` 9/9、`d_tt` 4/4（池内嵌于 `world+0x2c8`、硬上限 `[0x6fb78224]=100`、逆序 `99→0`、`Suspended` bit1 与 `Visibility` bit2 分离、双销被位 4 拦截安全）、`s` 4/4（4×3000 有限域随机向量 0 不符）全绿；汇总 emu 90/90、静态 16/16 双跑同哈希，`docs/evidence/e0313.md` 与四份共享文档已同步，`evidence_index_format` 5/5 绿。
