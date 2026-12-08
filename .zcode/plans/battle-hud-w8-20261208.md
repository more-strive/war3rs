# battle-hud-w8（2026-12-08，对局 HUD 线 HUD-W8＝R172 契约消费，纯消费写码窗）

## 目标

逐件全量消费 `docs/evidence/e0333.md`「增补（HUD-EV7，R172，提交 c5520b9f）」交付的落码契约 **G1–G5** 五件（以档内契约定义为准）：

- **G1 槽14 双进入形**：FUN_6f09b490/6f09bb60 单帧派发＋FUN_6f0b8470/6f0b7fd0 树走查全站＋thunk 带三形。
- **G2 'AUnP' 创建链五站**：CRT init／boot 注册／工厂三槽／create 体／记录 vt——InstanceGenerator 模板供给对位。
- **G3 建帧链＋栏体矩形缺省面**：fdf 双映射注册／查找器／实例化／工厂＋栏体矩形缺省面 (0,0)＋宽高承载。
- **G4 深体结构面**：七表惰初始化＋网格查询族＋四路派发＋结果 {1,2,3}。
- **G5 Draw 执行台面**：73 项实测全序＋四角模型＋脉冲 11 向量＋pass1/pass2 语义＋通道写站点表——产品 minimap Draw 建模接口。

## 证据 ID 与资源/REA 依赖

- 主证据＝E-0333 增补（HUD-EV7）（docs/evidence/e0333.md:732 起）：落码契约节＋②③④⑤⑥⑦⑧①逐件定谳＋K16/K17 勘误候选。
- 摘要（机械解析源，身份钉入套件）＝
  - `evidence/summaries/e0333h-hud-ev7-static.txt`（27,874 B，sha256 `b92597f23f07ad5abacec3d21d369a050371d7dfd0358d14312c14cdbeaf96c7`，202/202）；
  - `evidence/summaries/e0333h-hud-ev7-emu.txt`（4,141 B，sha256 `ebf464413d8369a866bf59aeeca12a313918ed1eec4fd85f19e82dff468f782a`，30/30）。
- 探针（73 项 OUT_SEQ 机械抽取源）＝`evidence/parsers/probe_e0333h_hud_ev7_emu.py`（OUT_SEQ 数组＝执行台导出，非手抄）＋`probe_e0333h_hud_ev7_static.py`。
- 查库命中即引（零重复取证）＝e0333 全档（EV1–EV6、消费注记一–八）＋e0333a/d/e/f/g 摘要＋e0239（AGILE 注册站）＋e0211 增补S（boot 注册形）＋e0278（BLIGHT-EV3 先例判据）＋e0094 事实⑥＋e0244（槽10 基座）＋e0335（深体交叉）＋e0313 增补（FHDRV-EV2，vt 0x6f98dcd0 交叉）＋E-0303/E-0300/E-0271/E-0314/E-0250＋E-0165（39 项注册表＝表1+表2 连续的旧统读，G3 精化两表）。
- 产品现承载（消费接口）＝`game_hud/minimap.rs`（H10–H15 核＋VIEW_SLICE/VIEW_CORNERS_OFF 锚）、`game_hud/minimap/{transform_ctx,dispatch,base_matrix,viewport_poly}.rs`（R140/W7 已落）、`game_hud/emission.rs`/`resources/*`、`hudframes.rs`（E-0165 注册表旧统读 REGISTRY_BASE=0x6fb69720×39）、`world_runtime/misc_ui_flow/tech_upgrade.rs`（F4 施加臂 APPLY_ARM_VA 等——只 import 不改文件）。
- 目标二进制核对＝War3.exe `487622df…`／Game.dll `e04d1716…`（testdata/WarcraftIIIFrozenThrone，开工已核）。

## 纪律

纯消费＝零 REA job、零 War3.exe 启动/attach、零运行期探针、零新 E-ID。多窗并发（本班上限 4 窗：TIMER-EV3/BLIGHT-EV4/FHDRV-EV3 待批取证窗＋HUD-EV7 收班尾段）——他窗在途文件（git status：menuflow/mpq/ai/glue-evtrt/unit_anim/terrain_cliff_fallback/script_runtime/台账）零触碰零卷入；共享 target 构建串行；LNK1104 按 --no-run 循环配方。聚焦验证口径：触及套件＋同域回归＋cargo check＋rustfmt；**全量未跑（多窗口令 2026-12-05）**。

## 文件面（本窗）

`crates/war3/src/game_hud/{frame_slot14,aunp_factory,frame_chain,panel_ctrl}.rs`（新）＋`crates/war3/src/game_hud/minimap/draw.rs`（新）＋`crates/war3/src/game_hud.rs`/`crates/war3/src/game_hud/minimap.rs`（mod 注册）＋`crates/war3/tests/battle_hud_e0333h.rs`（新套件）＋`docs/evidence/e0333.md` 消费注记九（直列追加）＋EVIDENCE E-0333 行开发 token＋TRACKS TR-BATTLE ⓪ R175 段＋对局台账 R175 节（共享文档 BLOBFILE 自 HEAD 字节构造）＋本任务记录。R172 沿留件（'AUnP' 运行期 create 派发生成器虚调面／Data.h 0x8fc 类完整身份／FUN_6f0faac0 消费面）＝取证域沿留不属本窗。

## 证据契约（逐件验收输入/预期；预期值一律机械解析自两摘要/探针，不手抄）

### G1 槽14 双进入形 → `game_hud/frame_slot14.rs`

- 证据锚（static 摘要 §5 站钉）：基体 FUN_6f09ba20＝5 条 slot4 转发 thunk（`jmp [vt+0x10]`）；.rdata 站恰 87、CFrame 基表 0x6f95a760；覆写类（CMinimap/CWorldFrameWar3）不在共享集；thunk 带三形＝纯转发／捕获覆盖（`mov eax,[0x6fbb9d84]; test; cmovne ecx,eax`→jmp [vt+0x10]）／焦点链体 FUN_6f09b7e0（28 条：[esi+0x2c] 门→FUN_6f09cd50→子链 [esi+0x1c] walk→call [vt+0x84]）；覆写形＝基体先行（FUN_6f3a2e10@0x6f3a2e3d / FUN_6f367c70 试转发）；单帧派发＝FUN_6f09b490（282 条事件码泵，唯一调用站 0x6f09b50d）→FUN_6f09bb60（38 条：掩码门 0x6f09bb67/6d→捕获帧 [0x6fbb9d8c] 槽7(1) 通知 0x6f09bb90→焦点链 [0x6fbb9d80] 0x6f09bb9e＋[0x6fbb9d90] 优先 cmovne 0x6f09bbac→push evt; call [vt+0x38]@0x6f09bbb6→恒返 1 0x6f09bbb9）；树走查＝FUN_6f0b8470（唯一调用站 0x6f0b856d）→FUN_6f0b7fd0（85 条：预处理 FUN_6f058560@0x6f0b8006→事件拷贝 [ebx+0x8d4] 0x6f0b801e→[ebx+0x168]=1 0x6f0b8048→[ebx+0x8ac] 子帧数组×[ebx+0x8b4] 计数环 call [child vt+0x38]@0x6f0b8073 返非零断（edi=命中帧）→[ebx+0x16c] 写 0x6f0b8091＋旧焦点 [vt+0x60]（slot24）通知 0x6f0b809d）；K14＝两形均经 call [reg+0x38] disp8。
- 验收输入/预期：①站钉逐条机械对拍摘要 §5；②行为向量（套件内独立书写）＝基体转发落点 [vt+0x10]、覆写形基体先行返非零即出、树走查按序逐子帧派发且首个返非零断环＋命中帧写 [+0x16c]、单帧派发恒返 1；③门/焦点选择极性＝显式输入域（38 条体未全解码＝沿留，产品只建模站序与选择面）。

### G2 'AUnP' 创建链五站 → `game_hud/aunp_factory.rs`

- 证据锚（static 摘要 §4 站钉）：①CRT init＝FUN_6f010c00（.rdata 表站 0x6f95002c、零 E8）：pool ctor 0x6f04d0a0(0xb4,0x10)@ecx=0x6fbea8b8＋单例写 `[0x6fbea8b4]=0x6fa175e4`＋atexit 0x6f77121f；②boot 注册＝FUN_6f58c430（push 0x6fbea8b4→FUN_6f3f8090 父 'AInP' 常量体→mov edx,eax→mov ecx,'AUnP'→FUN_6f0308c0）经 FUN_6f1c9460（137 条纯 call 带、尾跳 0x6f2605c0）←FUN_6f1c1cb0/6f1ce5d0→FUN_6f4692b0→站 0x6f469571；③工厂＝vt 0x6fa175e4 RTTI `InstanceGenerator<CAbilityUpgradeInProgress>`；三槽 {create=0x6f575180, destroy=0x6f56c590, recycle=0x6f567770} 皆体调单例槽 getter FUN_6f57c8a0（`mov eax,0x6fbea8b4; ret`，调用方恰三槽）；④create＝slot0 thunk（push 0→getter→`lea ecx,[eax+4]`→FUN_6f578ad0 40 条）：池 0x6f04d150（tag −2、模板串 0x6fba1354=`.?AVCAbilityUpgradeInProgress@@`）→基 ctor FUN_6f3cb090（19 条：FUN_6f3cac90 超基＋vt 0x6f99c908＋FloatMini vt 0x6f96fd80@+0x6c/+0x74/0x7c）→记录 vt `mov [esi],0x6fa175f4`→[+0x98/+0x9c] 清零→FloatMini vt@+0xa0→[0x6fbb81d4] 0.0f→+0xa4→[+0xa8]=0→ret 4；⑤slot1=销毁（记录 vt slot1＋池回收 FUN_6f04d1f0 9 条）、slot2=回收体（push 1/−2/0x6fba1354→FUN_6f04d0f0 0x7f 填充形）；记录侧＝vt 0x6fa175f4 RTTI（96 槽）、slot7（[vt+0x1c]）=FUN_6f57e900 tag getter（对合 tech_upgrade::APPLY_ARM 的 call [edx+0x1c]）；记录 vt 写站恰 2＝create 体＋孪生置位体 FUN_6f556240（13 条零 E8＝第二创建形候选）。
- 验收输入/预期：①站钉逐条机械对拍摘要 §4；②create 记录初值面＝位型向量 {vt=0x6fa175f4, +0xa0=0x6f96fd80, +0xa4=[0x6fbb81d4] 像内 0.0f 位型, +0xa8=0}；③运行期 create 派发＝生成器虚调面＝R172 沿留（显式输入，不建模虚调）。

### G3 建帧链＋栏体矩形缺省面 → `game_hud/frame_chain.rs`

- 证据锚（static 摘要 §6 站钉）：CGameUI ctor FUN_6f349fa0（1461 条；vt 0x6f98c3ec、[0x6fbe6350]=this 站 0x6f34a304、wf 0x668/minimap 0x818@[+0x3c0]）；工厂注册①＝站 0x6f34a2f5 `mov ecx,0x6fb69720`（0x14 条）→FUN_6f090bd0（映射 0x6fbb9d24）；注册②＝0x6f34a314 `mov ecx,0x6fb69810`（0x13 条）→FUN_6f090c90（映射 0x6fbb9d4c）；注册体内站 0x6f090c02/0x6f090cc2；条目布局＝{名@+0, 工厂fn@+4, 0@+8}×12B（相位锚定＝注册表基起步进读）；'ResourceBarFrame'→FUN_6f348db0 @0x6fb69828（表2[02]，名串 0x6f98b658）；邻条 'UpperButtonBarFrame'→FUN_6f348090 @0x6fb69820；双表形检 20/19；查找器 FUN_6f090e30/0x6f090e90（命中返 [node+0x18] 工厂、出参 [node+0x1c]=0；miss→缺省表 0x6fb66230 空表／0x6fb66248 21 型）；实例化 FUN_6f090750（64 条：查名→call eax→FUN_6f095a50/6f091430→[vt+0xdc]（slot55）初装、失败 [vt+0xd8](1)）；工厂 FUN_6f348db0（42 条：push 0x53/0x164→Storm!401 0x6f120628（file ui/CResourceBar.h:0x53）→FUN_6f383c30 ctor→ret）；栏体矩形＝根容器原点缺省面＋fdf 宽高（0.33828125×0.0218）；ResourceBar.fdf 全文 1584B sha16 `88a62703a9a8a023`；屏上锚＝负结论三通道（fdf 全文帧级无 Anchor、Anchor 恰 8 全在子模板；实例化链零锚调用；锚原语 347 站/146 宿主普查栏体零锚站）；CFrame 基 ctor FUN_6f0b8c00 几何域零初始化（[+0xa0..+0xb4]=0）。
- 验收输入/预期：①站钉/条目/形检机械对拍摘要 §6；②查找模型＝表序扫描（表1→表2）命中返工厂 fn、miss 走缺省表链（0x6fb66230 空表→0x6fb66248）；③缺省矩形＝(0,0)+（0.33828125, 0.0218）位型；④产品宿主矩形＝显式输入维持（R142 口径，消费接口不变）；⑤旧统读精化注记＝hudframes::REGISTRY（0x6fb69720×39）＝表1（20）+表2（19）连续承载。

### G4 深体结构面 → `game_hud/panel_ctrl.rs`

- 证据锚（static 摘要 §7 站钉）：真体 [0x6f3655d0,0x6f36683a)＝1191 条（ret 0x14）＋数据尾 212 条伪指令（whole 1403 sha16 `1448c7243e482bce`）；数据尾＝4 项跳表 0x6f366840 {0x6f366494,0x6f366440,0x6f3664e5,0x6f36656e}＋254B {0,1,3} 查表 0x6f366850..0x6f36694d（首六字节 00 03 01 03 01 03、0x03 缺省带）；读站 0x6f366435 `movzx eax,byte [eax+0x6f366850]`→0x6f366439 `jmp [eax*4+0x6f366840]`＝四路派发（臂 0/1/2 入口可解码＝call 0x6f359d40；臂 3＝mov ecx,0x6fbe64dc 表选择 0x6fbe64dc/64bc/649c）；头段＝[0x6fbe4238]→FUN_6f1c3330→选集容器 FUN_6f2725e0＋惰初始化位族（[0x6fbe644c] 位 1/2/4→TSHashTable 0x6fbe642c/6450/6470（ctor FUN_6f35e510 0x20×0x20、vt 0x6f98de38、init FUN_6f0caea0、atexit 0x6f947c00/c30/c70）；位 0x40/80/100/200→四表 0x6fbe649c/64bc/64dc/64fc（ctor FUN_6f35e570、vt 0x6f98de50、init FUN_6f364ef0、atexit 0x6f947c50/bd0/bb0/b90）＋三色 0x6fbe6490=0xffff0000/6494=0xff00ffff/6498=0xff000040）；几何段＝sqrt FUN_6f771f7a／地面平面 FUN_6f76d940/FUN_6f76fab0／钳 [0x6f98e00c]；网格查询族＝FUN_6f0cacd0（132 条）×6／FUN_6f0cac40（49 条）×5／FUN_6f0caea0×6／FUN_6f36a930×3／FUN_6f36a9a0×4／迭代器 FUN_6f362680（87 条）×6＋计数门 [0x6fbe6448]/[0x6fbe646c]/[0x6fbe648c]（cmp eax,1 重置族）＋vt tag getter call edx（slot7=[vt+0x1c] 对合）＋类型门 FUN_6f02fbf0＋5 间接站（0x6f366204/317/335/40d/5ba）＋结果装配（0x6f3667f7 xor/setne/inc→1/2、0x6f36680a cmp/cmovne 2→值域 {1,2,3}＋[esi+8] entry 写＋ret 0x14）；真体 E8 目标恰 34／间接站恰 5；唯一调用方 FUN_6f366950（站 0x6f366a3d，非自递归）；K16＝e0335 L175「展开式求和环」＝0x03 数据数组伪指令读法翻案（真体止 0x6f36683a）。
- 验收输入/预期：①站钉机械对拍摘要 §7；②惰初始化位族模型＝七表 {位→表基/ctor/vt/init} 全表；③四路派发模型＝查表值∈{0,1,3}→跳表 4 臂入口；④结果域 {1,2,3}＋[esi+8] entry 写；⑤逐式语义与 254B 查表业务名＝沿留（消费域窗）。

### G5 Draw 执行台面 → `game_hud/minimap/draw.rs`

- 证据锚（emu 摘要 §1–§6＋e0333.md ①）：整函数钉 837 条 sha16 `2071ec7cf82fb960`；T 常量 [0x6fb69bac] 像内 1.0f；S1 全路径 eax=0、调用日志 73 项＝探针 OUT_SEQ（EV6 §3 钉序全含）；FUN_6f1ab2d0 调用恰 6＝pass1 全绘 3+2+1＋pass2 全跳；四角 12 浮位型（单位阵+平移(7,8)、±50）＝`[-50,50,0, -50,-50,0, 50,50,0, 50,-50,0]`；模型＝hdx=0.5·(m0·dx+m3·dy)、hdy=0.5·(m1·dx+m4·dy)（f32 逐步）→[+0x584]=(−hdx,+hdy,0)/[+0x590]=(−hdx,−hdy,0)/[+0x59c]=(+hdx,+hdy,0)/[+0x5a8]=(+hdx,−hdy,0)；z=−1 直通（v0..3 裁剪环 0x6f3a3382/v4..7 min max 环 0x6f3a3450）；alpha 脉冲 11 向量＝T=2.0 t∈{0,0.5,2,3,4,5,−1,nan}→α∈{128,159,255,64,1,194,64,0}＋T=1.0 t∈{0,0.5,1}→{128,191,255}＋复位站 0x6f3a3a5b（t=2.5≥2.0→[+0x404]=0）；通道写站点表＝通道1：底色 0x6f3a36dd（[+0xac] 低字节）→脉冲 0x6f3a37d1→尾段恢复 0x6f3a3fec；通道2：0xffffffff 0x6f3a36f0→组色 0x6f3a3821（[+0x23c+4g] 逐非空组）→视口贴图 0x6f3a3a99（[+0xac] 低字节|0xffffff）→尾段 0x6f3a3ffc；门矩阵＝三门（[+0xb0]&3≠0／[+0x624]==0／[+0x1cc]==0）各关→早退面＝调用恰 {FUN_6f0e44a0 门清＋FUN_6f0d0af0 恒等阵＋FUN_6f771125 尾段}（emu §4 S2/S3/S4）；pass1/pass2（K17 翻案读法）＝[+0x2e4] 外置计数数组（16 dword）、点表=[+0x2FC+0x10g] 步距 0x10；pass1 门 [0x6fbe6584]==0→全绘且旗 [ebp-0x108] 不置（pass2 全跳 0x6f3a3935 je）／门≠0→绘 z==0 点（ucomiss z,0＋lahf＋test ah,0x44＋jnp→绘边 0x6f3a389e；AH 位型：equal=0x42/test=0x40/PF=0→jnp 取）、z≠0 置旗跳过（0x6f3a3896→0x6f3a3900 点环回边非断环）；旗置→pass2 重走 16 组仅绘 z≠0 点（jnp→跳边 0x6f3a3a13）；七组 fixture＝闸0 z{0,.5,−.5} 总3／闸1 全 z≠0 计2 总2／闸1 z{0,.5,−.5} 总3／闸1 z{.5,0,.5} 总3／闸0 全0 总2（emu §5/§6）。
- 验收输入/预期：①OUT_SEQ 机械抽取（探针文件）→73 项＋EV6 §3 钉序（e0333g 摘要 §3 逐行解析）子序列断言；②脉冲 11 向量位型对拍（机械解析 emu 摘要 §3 行）；③四角模型对拍 emu §1/§2 12 浮位型（f32 位型精确）；④pass1/pass2 等价 fixture（闸/z 组合七组）对拍摘要 §5/§6 实测总数；⑤早退面 3 项调用序对拍；⑥通道写站点表站钉对拍。

## 未决项（登记，不属本窗）

- R172 沿留：'AUnP' 运行期 create 派发（生成器虚调面）／Data.h 0x8fc 类完整身份／FUN_6f0faac0 消费面。
- G1 门极性与焦点链全 38 条体未逐（站序产品面）；树走查 FUN_6f0b8470 上游触发语境（R172 沿留）。
- G4 逐式语义与 254B 查表业务名（沿留）；G5 Draw 尾段 FUN_6f771125 体（E-0255 沿留维持）。
- G6 居中机制面＝缺省装载体 0x6fb66248 21 型锚语义（沿留）。

## 实现范围

- `crates/war3/src/game_hud/frame_slot14.rs`（新，G1）：槽14 默认体 5 条 thunk 转录＋87 表共享锚＋thunk 带三形＋覆写形基体先行＋单帧派发计划（捕获通知/焦点链 cmovne 选择/恒返 1）＋树走查站序模型（返非零断/命中写/旧焦点 slot24 通知）。
- `crates/war3/src/game_hud/aunp_factory.rs`（新，G2）：'AUnP' 创建链五站全锚（CRT init/boot 注册带/工厂三槽/create 体记录初值面 CREATE_RECORD_FACE/slot1·slot2）＋记录侧（vt/slot7 tag getter/写站恰 2）＋创建/销毁链决策模型；跨域 import tech_upgrade 锚（零文件触碰）。
- `crates/war3/src/game_hud/frame_chain.rs`（新，G3）：双表注册（表1×20/表2×19/条目 12B 相位锚定）＋已钉条目两件＋find_factory（表序扫描、条目册显式输入）＋instantiate（slot55 初装/失败 [vt+0xd8]）＋工厂锚＋栏体矩形缺省面 (0,0)+(0.33828125, 0.0218)＋屏上锚负结论三通道承载＋旧统读（hudframes::REGISTRY 39 项）精化注记。
- `crates/war3/src/game_hud/panel_ctrl.rs`（新，G4）：深体真体边界（1191 条/数据尾 212/跳表四项/查表首六字节）＋七表惰初始化位族（lazy_init_plan/ensure_table）＋网格查询族/计数门/tag getter/类型门/5 间接站全锚＋四路派发（dispatch_arm/lookup_value）＋结果装配 {1,2,3}（站级，分支条件显式输入）。
- `crates/war3/src/game_hud/minimap/draw.rs`（新，G5）：三门 gates_open＋早退面三调用序＋四角片段差积式 corner_fragments（12 浮位型对拍＋与 H12 同值域互证）＋alpha 脉冲（H13 单源）＋复位 pulse_reset＋通道1/2 写站点表＋viewport_texture_color 式＋pass1/pass2 真语义 pass_filter（K17 读法）＋z_eq_zero 位型 outcome＋调用序锚。
- `crates/war3/src/game_hud.rs`（mod 注册 ×4）／`crates/war3/src/game_hud/minimap.rs`（mod draw）。
- `crates/war3/tests/battle_hud_e0333h.rs`（新套件 14 测）：身份钉（两摘要 sha256+PASS 数+整函数钉）＋G1–G5 逐站摘要钉＋探针 OUT_SEQ/EV6 §3 钉序/emu fixture 行机械抽取＋行为向量。
- 共享文档＝e0333.md 消费注记九（直列追加）＋EVIDENCE/TRACKS/台账 BLOBFILE。

## 坑实录（本窗自纠，如实记档）

①括号列表抽取须锚「实测 [」（基体行 `mov eax,[ecx]` 首个 `[` 干扰＝解析出 1 项）；②列表收口须取末个 `]`（内嵌 `[ecx]` 首个 `]` 提前截断＝5 条断 3）；③串列表按 `', '` 引号界切分（「mov ebp, esp」自带逗号＝裸逗号切 5 断 7）；④T=1.0 行「1.0（原像）t=0.0」无空格分隔＝前导浮点取段＋t=nan 直判；⑤pass fixture 行 z 集 `z={}`（非 `[]`）且「全 z≠0 计数N」「闸=0 z 全 0」两形无列表＝按行内 gate 构造等价组；⑥通道写站点表/K17 语义行不在两摘要＝注册源改 e0333.md 增补①节（ROOT 基点；初版 evidence/ 相对基点错层）＋复位站在 emu 摘要非 static；⑦EV6 §3 钉序 0x6f0cb480×1 实测精化（EV7「钉序全含」压缩读法对重复目标在 S1 fixture 不成立＝目标去重子序列承载，消费注记九登记）；⑧rustfmt 翻转 game_hud.rs CRLF＝按原行尾机械恢复后复跑绿（既有坑复发一次）；⑨E0277＝CreateRecordFace 含 f32 不能 derive Eq（当场修）。号位⑩＝班中两窗相继落保号（R173 BLIGHT-EV4/R174 FHDRV-EV3）本窗让号取 R175。

## 验证结果

- 新套件 `battle_hud_e0333h` **14 passed / 0 failed**（`cargo test -p war3 --test battle_hud_e0333h` EXIT=0；首跑 7 红自纠七则见坑实录；格式化后复跑同绿）。
- 同域回归 14 套件全绿 EXIT=0（实跑输出 `.local/hud-w8-regression2.log`）：battle_hud_e0333 28／e0333b 12／e0333b_pins 0／e0333c 16／e0333d 18／e0333e 15／e0333f 12／e0333g 21／battle_misc_ui_flow_e0328 32／frameui_e0216 6／game_hud_e0209 8／game_hud_session_e0255 6／hudframes_e0209 13／mousehit_e0244 4（合计 205 测 0 红）。
- lib 过滤：`game_hud::` 19/19、`minimap::` 1/1（EXIT=0）。
- `cargo check -p war3 --all-targets` EXIT=0、零 error、触及件零新警告（其余 warning＝他窗在途文件既有）。
- rustfmt 八触及件幂等；行尾＝新件 LF、`game_hud.rs` i/crlf w/crlf（翻转后已还原）、`minimap.rs` i/lf w/crlf 保持。
- LNK1104 一次＝`--no-run` 循环第 2 轮收敛（共享 target 并发）。
- **聚焦口径，全量未跑（多窗口令 2026-12-05）**；fontraster 门内套件未触及（零 font 域改动）。

## 号位史

开工（HEAD=c5520b9f 末节 R172）认领 **R173**；班中 R173（BLIGHT-EV4 7b97df4c）/R174（FHDRV-EV3 1776e9a7，其 blob 竞速盲区经 1776e9a7 修复重放收口）两窗相继先落保号，本窗认领未落任何提交＝让号干净，实取 **R175**（共享文档 blob 构造前重读 HEAD=1776e9a7 末节=174 核定）。

## 账目

docs/evidence/e0333.md 消费注记九（工作树直列追加，纯 LF 保持）＋EVIDENCE E-0333 行开发 token（BLOBFILE 自 HEAD=1776e9a7 字节构造、锚唯一预验、CR 恰 1 守恒）＋TRACKS TR-BATTLE 概要行 ⓪ R175 段（BLOBFILE 同法、行头插式 newest-first 沿守、锚「⓪ R174 FHDRV-EV3」唯一预验、CR 恰 1 守恒）＋对局台账 R175 节（BLOBFILE 自 HEAD 字节构造、台账纯 LF、尾追加、工作树他窗在途段零触碰）＋evidence_index_format 主目录实跑＋本任务记录（工作树直列）。提交＝`python -I scripts/window_stage.py commit`；提交后 `git diff HEAD~1 HEAD` 三共享文档逐行核他窗段落存在性（blob 竞速盲区五例在档——R174 窗本班即发一案）；验证绿后提交并 push。
