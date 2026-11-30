# 菜单写码窗 M6（2026-11-30）：Logo 落屏消费刀——任务记录

日期：2026-11-30。窗口：菜单写码窗（接第 72 轮复验窗；台账第 73 节）。纯消费：只认已登记证据，零 REA job、零 War3.exe 启动／attach、零视觉判读；像素只做确定性数值统计。
写码纪律：本记录「证据契约」「验收」两节先于任何 `crates/` 改动落笔；先红后绿。

## 目标

主菜单 Logo（FDF `Frame "SPRITE" "WarCraftIIILogo"`）在产品里自早期版本起不绘制（`LOGO-EMIT-SKIP reason=band-basis-writer-pending`，理由已被第 60 轮勘误作废）。按 E-0297 增补注记六「Logo 落屏落码契约」12 条消费：CSpriteFrame 无 Width/Height ⇒ 尺寸＝内容包围盒；原点＝本帧布局矩形左下角；模型点落 UI 域 (p.x+c1, p.y+c0)；全屏视口、不裁剪。

## 开工核对

- HEAD：`a8cd68c2`（本地领先 origin/main 1 笔＝第 72 轮登记）；工作树干净。语料 `testdata/WarcraftIIIFrozenThrone`；Game.dll 不涉（零 job——本刀全部证据在库）。
- 查库：E-0297 增补注记六（事实㉓–㉙、契约、验收向量）＝本刀唯一契约源；E-0233①／E-0166①（`MainMenuLogo_V%d` 注册侧资产身份——产品 `assemble_logo_sprite` 已消费）；E-0302（序列域，不涉落位）；E-0303（混合档：`filter_mode` 旗式）。
- 现行代码面：`menuflow/runtime.rs::walk_and_load` Logo 支（矩形取自 `layout_px_rects`，零尺寸帧不入表 ⇒ 跳过）；`menuflow/assemble.rs::assemble_logo_sprite`（资产身份、结构门、`LogoSprite{texture_path,sequences}`）；`render/frameui.rs::LayoutSolver`（`SlotQuadEval` 供槽表＋宽高因子）。

## 文件域事实（产品解析器 `model::parse` 直读语料；第 73 轮取）

- `War3x.mpq!UI\Glues\MainMenu\WarCraftIIILogo_exp\WarCraftIIILogo_exp.mdx`（1820 B，sha256 `578245c64bc103b4fc2f9cf1b2ae6104935584a91a88d7f03874c63cf9537800`）与 `war3.mpq!UI\Glues\MainMenu\WarCraftIIILogo\WarCraftIIILogo.mdx`（1820 B，`97f40078…60ecde9`）几何逐位相同：MODL 界 min=(−0.11209, −0.0582, 0) max=(0.11146, 0.0533, 0)；W=0.2235499918460846、H=0.1115000024437904（＝契约 2）。单 geoset 4 顶点，UV 上左(0,0)／下左(0,1)／上右(1,0)／下右(1,1)（v=0 在模型上沿）；索引 [0,1,2,3,2,1]。
- 序列：Birth [0,500] 不循环／Birth Alternate [1333,3167] 不循环／Stand [5000,60000] 循环／Death [65000,65500] 不循环。
- 材质单层：`filter_mode=2`（混合）、`shading_flags=0x41`、纹理 `ReplaceableTextures\WorldEditUI\WarcraftIIIFTLogo.blp`；层 alpha 轨键 `0:0.0 500:1.0 1333:0.0 2667:0.0 3167:1.0 65000:1.0 65500:0.0` ⇒ Birth 段 0→1 淡入、Stand 段恒 1、Death 段 1→0。
- ⇒ 稳态（参考截图所处）Logo 全可见、标准 alpha 混合；静态 Stand 发射（alpha=1）与稳态一致。入场淡入（Birth 0–500 ms）属序列时间面，沿留。

## 证据契约（写码前落笔）

**A. 内容定尺寸**（E-0297 事实㉕；契约 2–4）：SPRITE 帧宽/高因子×scale 为 0／NaN（含未声明＝构造值 0）时，宽/高取内容包围盒（MODL max−min）×内容 scale(1.0)。其余帧、其余情形（因子非零）不变。
**B. 矩形**（契约 3–4）：单锚 SetPoint TOPLEFT 父帧 TOPLEFT 0.13,0.04 ⇒ 锚 (0.13, 0.64)；矩形 {c0=0.5285, c1=0.13, c2=0.6, c3=0.35355}（上沿与屏求交钳到 0.6）。同机制样本（契约 10）：TOPRIGHT 0.08,0.04 ⇒ {0.5285, 0.65645, 0.6, 0.8}。
**C. 落屏**（事实㉖；契约 5–9）：原点＝本帧布局矩形左下角 (c1, c0)；模型点 p → 像素 x=(c1+p.x)·s、距顶 y=H_px−(c0+p.y)·s（s＝UI 尺度，800×600 时 1000 px/UI 单位）；全屏视口、不裁剪、不剔除。800×600 四顶点像素 (17.91, 18.20ᵗ) (17.91, 129.70ᵗ) (241.46, 18.20ᵗ) (241.46, 129.70ᵗ)；quad dst＝[17.91, 18.20, 241.46, 129.70]，uv=[0,0,1,1]。
**D. 不发射**（契约 12 末句）：内容未安装（`LogoSprite` 缺席）不发射。
**E. 序列／混合**：静态 Stand（alpha=1、alpha 混合）＝产品既有 UI quad 承载； Birth 淡入不建模（沿留登记）。
**F. 不覆盖**（契约 11）：战役屏 Logo 发射（产品仅主菜单屏 2 装配 Logo）、Title 屏徽标、`-loadfile` 隐藏、非 4:3。

## 验收输入／预期（写码前落笔）

| 编号 | 输入 | 预期 |
|---|---|---|
| T1 | 因子回退纯函数：scale 1000；声明 × 内容 = (None, W)／(Some 0, W)／(Some 0.5, W)／(None, None) | Some(W)／Some(W)／Some(0.5)／None |
| T2 | `SlotQuadEval`：MainMenu Logo 槽 0（TOPLEFT→父 TOPLEFT 0.13,0.04）、父 {0,0,0.6,0.8}、因子 W/H、scale 1000 | c=[528.5, 130, 640, 353.55]（÷1000＝{0.5285, 0.13, 0.64, 0.35355}；上沿未钳） |
| T3 | 同上，Campaign 样本：槽 2（TOPRIGHT→父 TOPRIGHT 0.08,0.04） | c=[528.5, 656.45, 640, 800]（左＝0.88−W；右＝0.88… 与屏求交后 {0.5285, 0.65645, 0.6, 0.8}） |
| T4 | 语料：`WarCraftIIILogo_exp.mdx` MODL 界 | W=0.22355 (±1e-5)、H=0.1115 (±1e-5)；四顶点＝界四角；UV 四角 |
| T5 | 无头客户端装配屏 2：结构化行 | `LOGO-EMIT screen=2 … dst=[18,18,241,130]`；无 `LOGO-EMIT-SKIP reason=band-basis-writer-pending` |
| T6 | 窗口路径（稳态帧 t=3 s，离屏）：Logo 带像素 | 落屏框 x∈[18,242] 距顶 y∈[18,130] 内出现纹理非透明像素（alpha>0 覆盖与 E-0297 事实㉘ alpha>8 覆盖落屏框相容：x∈[28.83,227.49]、距顶 y∈[19.51,128.83]） |

先红：T5 在落码前为 SKIP 行；T1–T4 落码前不可编译（API 缺席）。

## 实现范围

`crates/war3/src/fdf/layout.rs`（`factor_or_content`＋四注记同步）、`crates/war3/src/render/frameui.rs`（`LayoutSolver::size_fallback`、`layout_px_rect_with_content`）、`crates/war3/src/render/mod.rs`（再导出）、`crates/war3/src/menuflow/runtime.rs`（`LogoSprite.bounds`、Logo 发射支）、`crates/war3/src/menuflow/assemble.rs`（填 bounds）；测试 `crates/war3/tests/menu_logo_e0297.rs`（新）、`crates/war3/tests/game_client_menu.rs`（新增 T5、旧锚改写）。

## 验证结果（实际输出；日志在 `.local/menu-r72-20261130/`）

- 先红后绿：T5 落码前 `LOGO-EMIT 结构化行缺席`（红）→ 落码后绿；T1–T4 落码前不可编译（API 缺席）→ 落码后 4/4。
- 聚焦回归（`test-focused-logo.log`）：36 套件 221 passed／0 failed。`cargo check --workspace --all-targets`：EXIT=0。rustfmt：触及文件逐叶 `--check` 通过；`render/mod.rs` 两处差异在 HEAD 上已存在（新版 rustfmt 排序），`terrain_normal.rs` 为他人文件。
- 全量 `./war3rs.ps1 test`：**EXIT=0，312 块 3157 passed／0 failed／0 ignored**（`gate-test-73a.log`）。其后只改了 `fdf/layout.rs` 四处注释（经 `cargo check` 与 `layout_e0143`／`menu_logo_e0297` 复跑）。
- 验收对账：T1–T5 如验；T6 如验（变化像素全在 Logo 带内；带外 0）；契约 B 的「上沿钳到 0.6」在产品里发生在语义层（提交面求交不入求解器），T2 断言求交前 0.64 与求交后 0.6 两值。
- 出包：run1 EXIT=1（预期）→ run2 EXIT=0 `REPRO result=match`；`dist/menu-preview/menu_preview.exe` sha256 `90861deac75f5a1a6160a4c2039dee06908b8a46d6b49d06961282db9bcfffec`。

## 未决（现行）

Birth 淡入未建模；战役屏 Logo／Title 徽标未接；`-loadfile` 隐藏未建模；参考 16:9 UI 拉伸规则未取证；消费侧勘正候选第 3–5 条沿留。

## 收班

- 提交：`dd315676`（码＋测试＋登记 13 件；`docs/evidence/e0297.md` 为混合行尾 blob，按 HEAD 字节直构造追加）；连同第 72 轮登记 `a8cd68c2`，本地领先 origin/main 2 笔，**未推送**（用户未令）。
- 终包：提交后 `package-milestone` run1 EXIT=1（重链元数据，预期）→ run2 EXIT=0 `match`；`dist/menu-preview/menu_preview.exe` sha256 `4490060d843b59bea5d71db3f73196f37cf658c6aad5fa349609f6d88c614195`，manifest `source-commit=dd315676aa0ce5a231fc8520f5a5e4805f93a34b`；终包稳态帧（`final1`）与验收帧 `logo1` 逐位同哈希 `29301e02…`。
- 产物留存（`.local/menu-r72-20261130/`）：`drive72.py`／`cmp72.py`／`cmp73.py`、门禁与出包日志、`sweep.log`、代表帧（`frame-t0.s2`／`frame-t3000.s2`〔改前稳态基线〕／`frame-logo1.s2`）；其余扫描帧已删（可再生）。
- 下一窗入口：用户目测终包（主菜单左上角 Logo、水面残余台阶是否可见）；取证窗候选＝天空带／物体带差的逐部件归因、参考 16:9 UI 拉伸规则。
