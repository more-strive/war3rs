# CAM-TILEWH2-W 任务记录（2026-12-13，白垫根因取证窗——树类 doodad replaceable 32/34 键面，battle 台账 **R286**〔预取 R284＝班中 WSIM-EV22/WSIM-W20 连环落库占号＋R283 本窗前刀 CAM-TILEWH-W 被订正为 R285＝按先落库保号实取 R286；现读前沿 R284〔WSIM-EV22〕本班顺延〕）

## 目标

R283「splat 条带≈15% 白块主源」归因的复核与真根因取证：白块（俯视 19.2%）的模型面根因定位＋引擎键语义取证（REA ev29 三件）。

## 证据 ID / 依赖

- R283 读数（俯视 19.2%/地形专用 0%）＋E-0300 增补十五 SPLAT-EV2 契约（splat pass 面）＋E-0235 刀3/E-0279 增补（SPLAT-EV）B 节（texture_slot_for 键面：1/2/0x15/0x16/0x1f 覆盖、其余 None）＋model3d 白垫回退（1×1 白贴图「灰部件/无贴图回退」）。
- **本窗新 REA**：`evidence/jobs/ev29-{a-replkeys,b-replreg,c-replins}.json` → `evidence/raw/out-20261212182857-ev29-a-replkeys-9pl8.json`／`out-20261212183028-ev29-b-replreg-jvxi.json`／`out-20261212183118-ev29-c-replins-elsm.json`（三件零 isError）。

## 诊断链与定谳（临时探针已全部回滚；触及件与 HEAD 逐字节同＝零行为改动）

1. **R283 splat 归因勘正（A/B 同视角重测）**：正常帧 splats=None vs Some 同视角逐字节同（地面 4.1%/4.1%、俯视 19.2%/19.2%）——**splats 零渲染贡献**（`splat_frame(..., None)`＝gpu=None→GPU pass 恒跳）；R283 归因系混视角变量误判（4.1%=地面、19.2%=俯视），作废。
2. **帧面分离修正**：白＝正常帧特有的 world_models pass（pass2；地形专用帧 world_models=None 白 0%）＝**世界实体模型白垫**（视角相关：地面 4.1%/俯视 19.2%＝可见模型量随视域）。
3. **白垫模型面定位**（DEBUG-TEXSLOTS 109 渲染器全谱）：109 型中 **19 型部件纹理槽全 None**（18 型材质在＋1 型零部件），且 `tex_failed=[]`、`payload=0`＝纹理装载循环从未跑（`mesh.texture_paths` 空）。
4. **根因定谳**（DEBUG-TEXRAW）：19 型白垫全部＝**树类 doodad**（AshenTree0–4S／NorthrendTree0–9S／AshenCanopyTree0–2／BlightDoodad），TEXS 项＝**replaceable=32（NorthrendTree8S=34）、path 空、flags=0**——`texture_slot_for`（E-0279 (c)）只覆盖键 0/1/2，键 32/34→None→1×1 白垫。白块形状＝树冠 ✓。
5. **键 32/34 语义＝取证空洞**（e0279 键面只覆盖 1/2/0x15/0x16/0x1f）→ REA 三件定谳引擎面：
   - **FUN_6f6a22c0**＝注册表键查询体：hash `FUN_6f17a710()`→表 `DAT_6fbed120/128`，记录键@+5 匹配 ECX→值 **@+0x17**；
   - 同族 **FUN_6f6a2260**/@+0x18、**FUN_6f6a6940**/@+0x19＝第二/第三槽读体；
   - **FUN_6f6a6d90**＝施加链：param 门选 `FUN_6f6a6940`/`FUN_6f6a2260`＋`FUN_6f6a22c0` 均非零→`FUN_6f186f40(iVar2)`→`[model+0x20]` 门→`FUN_6f134530(edx,1)`（键匹配写纹理=键面已证站）；
   - **FUN_6f31f0d0**＝玩家色/联盟面（ECX 0xf 封顶、0xc 盟查环 `FUN_6f1c4fe0`、DAT_6fbe62f4/f8/fc 槽）＝键 1/2 族解析面（键面 (a) 旧证 join）；
   - **registry 模块带**＝`DAT_6fbed120` xrefs 34 站全落 0x6f6a2xxx–0x6f6a6xxx＝replaceable 注册域完整模块带。
   - **沿留（下一取证窗 face）**：注册站（写侧）与键 32/34 的纹理文件源（引擎把哪个文件注册进键 32/34＝树皮纹理来源面）＝带铺 34 站＋注册插入体定位。
6. **队色承载面设计（登记沿留，未入库＝零行为改动纪律）**：`ModelFace::from_reader_with_team`（mesh 走 `ModelMesh::build_with_team`）＋world_scene `ensure_model` 供 `TeamColorMeshInput`（`team_colors::corpus_paths()` 16 色谱、下标=声明入参 12=中性推断标注；逐实例 owner=运行期槽面沿留）——探针验证装载链通（TeamColor12.blp 等 corpus 路径 MPQ 读成功、repl 1/2 模型槽烘焙成功、repl 0 模型槽位不变）；因本图零 repl-1/2 模型＝零行为差，按纪律回滚为设计沿留（修复窗与键 32/34 面一起落）。
7. **HUD 白字 4.1%**（地面视角基线）＝控制台白字面（String 面旧沿留同域）。

## 验证（定向；全量未跑〔多窗口令〕）

- 回滚后干净树：cargo build EXIT=0＋`cargo test -p war3 --lib` 1128/1128＋触及件与 HEAD 逐字节同（零净差零行为改动）。
- 零 War3.exe 启动/attach、零运行期探针、零视觉判读（像素统计＋GPU 读回；PNG/bin 落 .local 不入仓）。

## 班中实录

- A/B 首测混视角变量（nosplat 地面 4.1% vs pano 俯视 19.2%）→ 同视角重测勘正 splat 归因（对照实验同基线教训再证）。
- REA 系列 **ev28 撞号勘正**：ev28-a/b/c＝他窗（16:43 先落库）→ 本窗三件改号 **ev29-a/b/c**（先落库保号先例）。
- 收班 blob FRONT_ROW 字面 `\\n` 吞行事故（R283 二度）——本窗 blob 构建内置行级守卫（blob=HEAD+恰一行、去本行逐行==HEAD）前置防再犯。

## 沿留移交（R287 起）

1. **键 32/34 取证收口**（下一取证窗首选）：registry 写侧（注册插入体＋键 32/34 纹理文件源）——带铺 0x6f6a2–0x6f6a6 34 站；源面定谳后＝修复窗（texture_slot_for 键面扩＋树皮纹理装载）。
2. 队色承载面设计（from_reader_with_team＋声明下标）＝与键面修复同窗落码。
3. HUD 白字面（String 面旧沿留同域）。
4. R279/R281 清单原样（overlay 真纹理档/九点权重带运行期值/Tick 提交臂写回位/采样器域外/PrintWindow 伪影面）。
