# 菜单三精灵层资源装载与帧装配（2026-11-18，写码窗 w20）

## 目标

Background/TopLeft/TopRight 三层各自独立装载、帧绑定、安装参数与显隐状态落码，
为后续真实渲染提供实际模型与资源输入。**不宣称背景/菜单外观还原完成**——角层
像素绘制（绘制序/视口/帧 alpha→像素映射）未证，本窗只提供输入不发射。

- 基线：98f1d85e；worktree `D:/code/GameCode/war3rs-w20`（detached）；
  `CARGO_TARGET_DIR=D:/code/GameCode/war3rs-w20/target`。
- 基准身份实测：War3.exe `487622df…5e0f2`、Game.dll `e04d1716…7b09d0c3a` 一致。
- 纯消费零新 REA job。

## 证据依赖（先查库，全部已登记）

| 面 | E-ID / 地址 | 消费事实 |
|---|---|---|
| 三层构造体全文 | E-0004（体=e0004-gluemgr-funcs.txt）/E-0124① | FUN_6f2c2d10：每层幂等建（this+{0x190,0x194,0x198}==0 门→Ordinal_401(0x1b0,…,{0x2ac,0x2d8,0x2e5})→FUN_6f0a2c20(glue,0,0)→FUN_6f0bd750(+0xb4,1)→"%s_V%d"→FUN_6f324ad0→vt+0xe8(名柄,param_2,param_3)） |
| 安装参数分域 | E-0233②+E-0273 复核勘误（raw e235k 重读定谳） | Background=(名,0,FUN_6f765130)+flags 1\|2+alpha 0.5f+"Color" 偏好+DAT_6fbe548c 门两分支；角层=(名,-1,0)+FUN_6f186590(1,0)+flags 仅 2——**专属设置不复制到角层** |
| 槽58 实参语义 | E-0134②（收口注记） | param_2≠-1 走 FUN_6f185810 替换支、param_3≠0 注册魔数分派回调——角层双跳过=默认内容路径；内容身份仍=键面模型（E-0233①） |
| 资源身份 | E-0233① | 版本化键表（生效档 War3Patch war3skins 53cedda8…）；TopRight_V1=War3Patch 339976B 覆盖序胜出 |
| .mdl→.mdx 开档 | E-0235⑧（FUN_6f81ab30+探针 FUN_6f819e50） | .mdl 尾字符改写 'x'→.mdx 优先开档、失败还原原名重开；probe==1（.mdx）直开二进制；probe==2（其他）分支未证=结构化未闭承载 |
| 帧矩形/SetAllPoints | E-0235⑤+E-0140③/E-0222③ | bd750 子填父形=层帧 SetAllPoints 到 glue+0xb4 宿主布局域；默认双锚=槽 0/8、id 0/8、(0,0)、relative=宿主→求值=宿主矩形 |
| 布局求值器 | E-0140/E-0143/E-0222（fdf::layout 已落码） | SlotQuadEval 显式锚模板 C1={0,3,6}/C2={0,1,2}/C3={2,5,8}/C0={6,7,8}——槽 0/8 锚即满屏四分量 |
| 显隐极性 | E-0177+E-0233②尾段 | param_1==0→三层各 vt+0xd0 隐；非 0→vt+0xd4 显（尾段循环统一施加三层） |
| 生命周期写方 | E-0004 ctor 摘要（e0004-gluemgr-ctor.txt:30）+E-0063 callsites（0x2e27d9）+E-0190 | CGlueMgr ctor 尾 `FUN_6f2c2d10(DAT_6fbe55a8=='\0')`（-loadfile 空→显）；退场族 FUN_6f2e2790 `FUN_6f2c2d10(mode!=7)`（Credits mode7→隐）；E-0273③=SetScreen 不重建层（CGlueMgr 域存续） |
| 模型解析 | E-0235 刀1..12（crate::model） | MDLX 装载头+22 分节全臂（E-0235⑨ 全语料 3381 档验证） |

## 契约（原版输入→预期）

1. 每层独立实例：身份/版本化名/键值路径/实际开档路径/解析模型/帧矩形/安装
   参数/状态参数/flags/alpha·Color（仅 Background）/可见性——三层绝不合并。
2. 幂等构造：FUN_6f2c2d10 每层 `==0` 门镜像——已建层重复 ensure 零变更。
3. 显隐：尾段循环统一施加；两写方实参（ctor=-loadfile 空；退场族=mode!=7）
   作为 API 文档承载，menuflow 装配面按 boot 无 -loadfile→初始显。
4. 帧矩形：bd750 默认双锚经 fdf::layout::SlotQuadEval 求值=宿主矩形（800×600）。
5. 失败分支：键 miss（E-0147① 负条目）/双开档 miss/.mdx 解析失败（E-0235 装载
   头错误面）结构化承载；.mdl 文本面（probe==0 还原重开成功）=未闭_pending
   不实现解析（E-0235 未决11）；probe==2 分支未证=结构化未闭。

## 实现范围

- `crates/war3/src/glue/spritelayers.rs`：`mdx_open_path`（E-0235⑧ 改写）、
  `SpriteLayerAsset`（装载结果枚举）、`load_layer_asset`（读闭包注入）、
  `layer_frame_eval`（bd750 双默认锚）、`SpriteLayerSet`+`SpriteLayerInstance`
  （三层幂等构造/显隐/生命周期注记）。
- `crates/war3/src/menuflow/runtime.rs`：**唯一必要接口**=MenuRuntime 增一字段
  `sprite_layers: crate::glue::spritelayers::SpriteLayerSet`（承载三层集合供
  后续渲染消费；不改事件调度/切屏逻辑）。
- `crates/war3/src/menuflow/assemble.rs`：Background 硬编码路径装载退役，改走
  三层独立装载（键解析→E-0235⑧ 开档→解析）；Background 渲染馈入（mesh/纹理/
  骨架）沿既有字段不动（窗口渲染零改动）；角层模型入集合，mesh/纹理准备=后续
  渲染窗消费（绘制序/视口未证，本窗不备 GPU 产物）。
- `crates/war3/tests/spritelayers_e0233.rs`：增补三层装载/幂等/独立/矩形/显隐/
  失败分支断言（真档锚：TopLeft-Expansion War3x 360016B、TopRight-Expansion
  War3Patch 339976B、MainMenu3d_exp 798240B=E-0233① 表）。

## 未决依赖（登记不猜）

- 角层像素绘制面（绘制序/视口/帧 alpha→像素映射/层间合成）未证——E-0233③
  只有 Background 槽11 守卫锚。
- DAT_6fbe548c 门语义与静态值未证——两分支实参都承载。
- "Color" 偏好读链供给源（E-0233 未决⑤）沿留。
- CModelCinematic 模式驱动面（E-0124③）沿留。
- **MainMenuLogo=后续任务**：资源身份在案（E-0233① 表：V0/V1/V1Beta→
  WarCraftIIILogo 族 .mdx），但宿主=CMainMenu 槽55（FUN_6f2be270，
  E-0166①/E-0190 勘正候选域）、逐钮装配契约未闭且该面与 E 窗屏生命周期面
  相邻——不纳入本窗，登记后续。
- 子链序（E-0233 未决②残余）不阻塞（槽11 守卫锚已有）。

## 验证（实际输出）

- `tests/spritelayers_e0233.rs` **14/14 绿**（既有 8 测+新增 6 测：mdx 改写/探针、
  装载全分支 stub、集合幂等+实例独立+显隐、帧矩形求值、真档 V1 三层、真档 V0 三层）。
- 全量 `./war3rs.ps1 test`：**256 套件 2570 测 0 红**（worktree 独立 target）。
- `./war3rs.ps1 build`：release 编译通过（5 条 warning 均既有基线非本刀文件）。
- menu_preview `--features "render fontraster"` 构建+headless 冒烟（--frames 3）：
  - `SPRITE-LAYERS version=1 built=3/3`；
  - Background：key=MainMenu3D_exp.mdl→asset=…MainMenu3D_exp.mdx
    `bytes=798240 geosets=18 verts=15979`（E-0233① 尺寸锚对合）；
  - TopLeft：TopLeftPanel-Expansion.mdx `bytes=360016 geosets=79 verts=1256`；
  - TopRight：TopRightPanel-Expansion.mdx `bytes=339976 geosets=57 verts=780`
    （War3Patch 覆盖序胜出实测复现）；
  - 三层 rect=[0.0, 0.0, 600.0, 800.0] visible=true；
  - `MODEL3D-BG ok geosets=18 … verts=15979 … tex=12 tex_fail=0`（Background
    渲染馈入无回归）。
- 真档 V0 测试锚：MainMenu3d.mdx 2142419B / TopLeftPanel.mdx 344228B /
  TopRightPanel.mdx 319376B（E-0233① 表）。

## 提交与登记

- 消费注记：e0233.md 消费注记二+e0235.md 消费注记·三层装载刀；TRACKS TR-GLUE
  挂号一行；EVIDENCE 索引行无事实变更不动。
- 本刀文件：`crates/war3/src/glue/spritelayers.rs`、
  `crates/war3/src/menuflow/runtime.rs`（单字段）、
  `crates/war3/src/menuflow/assemble.rs`、
  `crates/war3/tests/spritelayers_e0233.rs`、`docs/evidence/e0233.md`、
  `docs/evidence/e0235.md`、`docs/TRACKS.md`、本记录。
