# SELCFG-W 任务记录（2026-12-07；世界渲染台账 w44 第㉖轮＝纯消费写码：选圈基准资源分档＋SPLAT-EV 建站参数勘正接入）

- **窗口身份**：SELCFG-W 纯消费写码窗（世界渲染线——消费 E-0264 增补二〔UPRES-EV2，Q1/Q2＋K1 执行台〕与增补三〔SPLAT-EV，A/B/C/D〕，把已证分档输入/资源键/建站几何接入 `render/selection_circle` 现有创建/刷新路径）。零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉模型。
- **开工基线**：
  - `git log -1`：HEAD=`ecc71e74`；工作树在途=并行 S9ROWS 消费窗（glue/menuflow/frameui/tests 菜单件＋EVIDENCE/TRACKS/e0221.md）与 P0 窗遗留（0705812c raw 未登记卷等）——本窗文件面不与其相交；共享文档收班走 BLOBFILE。
  - 目标二进制实测 sha256：`testdata/WarcraftIIIFrozenThrone/War3.exe`＝`487622df…c7ee5e0f2`、`Game.dll`＝`e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（e0264.md 目标行吻合）。
  - `python -I scripts/window_stage.py sentinel --fix`：clean。
  - 查库先行：`docs/evidence/e0264.md` 全文（消费注记三 K1/D1–D7、增补二 Q1/Q2 语料段、增补三 A–D）＋三摘要 LF 归一 sha256 实测＝登记值（见下）＋`e0300.md` 增补（SPLAT-EV）节对读＋`docs/TRACKS.md` 台账末节索引＋世界渲染台账 ㉔/㉕轮「下一窗入口」；产品侧 `render/selection_circle{.rs,/tiers.rs,/radius.rs,/anchors.rs,/state_wrap.rs}`、`tests/selection_circle_e0264.rs`、`tests/upres_e0264/*`、`objdb::EffectChain`、`profile::parse`、`terrain_fog_lut`/`lut_anim`（MiscData 读法同域先例）。命中即引、零重复取证；证据空洞零（本刀全为已登记证据消费）。

## 目标

1. 正常选圈流程（`SelectionCircles::show`/`sync_selection`）使用基准资源 `UI\MiscData.txt` 生效档 `[SelectionCircle]` 的分档（NumSizes/Size%02d）与资源键（Texture{Dotted}%02d）、GEAR ScaleFactor。
2. 消费 SPLAT-EV 增补 D 建站实参勘正：完整尺寸参与分档与 size 输出、半尺寸供 origin、位置=显式坐标；落 `CircleEntry` 几何面。
3. 修产品 `tiers.rs` 头注真签名勘误（增补二登记「待写码窗改注」）。
4. 保持 show/hide/sync_selection 对既有调用方行为；证据未闭的接线（可走旗/贴地偏移/屏上发射）不造占位、登记缺口。

## 证据契约

### 证据 ID 与适用面

| 证据 | 面 | 本刀消费 |
|---|---|---|
| E-0264 面① t1..t10/t16..t22 | 生命周期 FUN_6f637360/管理器 FUN_6f67a2e0/建圈体 FUN_6f76d5f0/形状锚 FUN_6f703a70/隐藏 FUN_6f76f910 | 已落码（show/hide/sync 既有）；本刀只接几何与资源输入 |
| E-0264 增补节（UPRES-EV）②⑧⑨ | 半径乘链/串普查/分档链 | 已落码（radius/anchors/tiers）；零改动零重证 |
| E-0264 消费注记三 K1 | 分档方向勘误（阈值>max 即档） | 已落码（tier_chain 读向）；维持 |
| E-0264 增补二（UPRES-EV2）K1 执行台 | FUN_6f703a70 真字节 20 例（等值边界/档数 0→−1/Texture-1） | 验收向量源 |
| E-0264 增补二 真签名勘误 | `FUN_6f703a70(ecx=&{sx,sy}, edx=出参名缓冲, [ebp+8]=容量 0x104, [ebp+0xc]=Dotted)` | `tiers.rs` 头注改写（登记项「待写码窗改注」闭账） |
| E-0264 增补二 Q1 四直呼站 | 世界侧 FUN_6f76d5f0/FUN_6f76f5f0={全 {w,h} 分档·Dotted=栈参/0}；UI 侧 FUN_6f74da00/FUN_6f75e340={vt+0xf0 标量对, Dotted=0, +0x8c==-1 早退} | 建站几何转录（from_full_size/from_scalar）＋刷新早退门 |
| E-0264 增补二 Q2 | GEAR 双源（偏好双域先→Profile 文档后→miss 0.0f）＋语料 15 键钉值 | config 承载 Profile 文档源值；偏好侧现值=运行期沿留 |
| E-0264 增补三（SPLAT-EV）D | 建站实参勘正：edx=&pos vec3；{0.5w,0.5h}=origin；size=全 {w,h}；字节钉 0x6f76d617/d61b（mulss 0.5→origin）·0x6f76d671/d685（原值=size） | ShowInput 语义勘正＋CircleEntry 几何三字段 |
| E-0264 增补三 B/C | 每帧站 FUN_6f637730（可走旗→ImageWalkableZOffset→constHeight）；Dotted=bit8 渲染侧无读者负观察 | 缺口登记（可走旗输入不可得）；zOffset=15.0 由 config 承载 |
| E-0130/E-0044 | MPQ 生效覆盖序（War3Patch(8)→War3xLocal(3)→War3x(1)→war3(0)；首命中=生效档） | config 链读面 winner 断言 |
| E-0055/E-0058/E-0095 | Profile 文法（六态/逗号多值/atoi）与 ProfileInternal 原语锚 | `profile::parse` 复用（产品既有，零改动） |
| E-0333 H21 | 外观定义查表 FUN_6f327020 | 不实现（radius 显式输入既有口径） |

### 原始依赖（sha256=LF 归一，实测=登记值）

- `evidence/summaries/e0264c-ev2-static.txt`＝`fc271bed6d2be614261ebb2274046091fd0fe1a3370a7c516ad7670455d50bab`（§2 字节钉：0x6f703b0a/0x6f76d617/da1d 等全表）。
- `evidence/summaries/e0264c-ev2-emu.txt`＝`d7d6b7ff55872afbf5e4b2d55aafd9d73db8d26b088c918889f257dcc21d225d`（§1 20 例定向行）。
- `evidence/summaries/e0264c-selection-corpus.txt`＝`d5171063a6c66d2b4b84ab1fd1a8d379ef1b52d58b420962d8da198e0224bbd2`（19 断言：四档哈希/生效档/15 键/Size02 缺席/走查六例）。
- `docs/evidence/e0264.md`（消费注记三＋增补二＋增补三）。
- 基准语料四档（E-0130 在档哈希；`UI\MiscData.txt` 三档在档、War3xLocal MISSING）。

### 验收输入与预期（全部机械解析自三摘要，不手抄）

1. **执行台 20 例**（emu §1 逐行）：`(m,n,dotted)→(tier,纹理键)`——升序 [20,40,80]×m∈{10,25,30,40,50,100}、降序 [80,40,20]×m∈{10,50,79,80,100}（m=80：80>80 假→末档 2）、两档表、n=1→档 0、n=0→档 −1 且键 `Texture-1`（C %02d 有符号）、dotted 键变体、sy/sx-wins 轴向。产品 `tier_chain` 对拍＝预期一致。
2. **语料生效档**（corpus 19 断言）：链读 `UI\MiscData.txt` winner=0（War3Patch）；`[SelectionCircle]` 15 键逐键原文（NumSizes=3/Size00=100/Size01=300/Size02 缺席/Texture{,Dotted}00..02=ReplaceableTextures\Selection\SelectionCircle{Small,Med,Large}{,Dotted}/ScaleFactor=72/ImageWalkableZOffset=15/ColorFriend=255,0,255,0/ColorNeutral=255,255,255,0/ColorEnemy=255,255,0,0/AllyOffset=0.2）；分档走查 m=10→0/99→0/100→1/299→1/300→2/1000→2（产品以语料派生 ShapeProfile 对拍）。
3. **建站几何**（static §2 字节钉＋增补三 D）：`from_full_size([w,h])`→size=[w,h]、origin=[w·0.5,h·0.5]（0.5 乘法 f32 精确无舍入）；UI 标量 `from_scalar(s)`→size=[s,s]、origin=[0.5s,0.5s]、Dotted=0；分档输入=全 {w,h} 的 max（0.5 不进分档）。
4. **正常选圈入口**（`sync_selection`+语料 profile）：跨档阈值（m=99→档0 键 Texture00；m=100→档1；m=300→档2）、等于阈值（m=100：100>100 假→档1；m=300：300>300 假→末档）、末档回退（m=1000→档2）、Dotted 键（非本地→TextureDotted%02d）、完整尺寸 size 输出与半尺寸 origin 并存。

### 实现范围

- 新增 `render/selection_circle/config.rs`（最窄资源适配）：`SelectionCircleConfig::from_miscdata(bytes)`（`profile::parse` 复用）＋`from_effective_chain`（winner+config）＋`shape_profile()`/`texture_path(tier,dotted)`/`gear()`/`radius(appearance_54)`/色值四元组承载。
- `render/selection_circle.rs`：`ShowInput.scale`→`size`（语义勘正：全 {w,h}）＋新增 `pos`（显式坐标）；`CircleEntry` 增 `size`/`origin`/`pos`；`shape_for` 参数更名；模块头文档同步。
- `render/selection_circle/tiers.rs`：头注签名勘误（增补二）；行为零改动。
- `tests/selection_circle_e0264.rs`：既有 2 项适配构造点＋新增语料生效档/走查/几何/入口向量项。
- 两处既有 `ShowInput` 构造（selection_circle_e0264.rs、selection_circle.rs 内联测试）按新字段更新，断言面不变。

### 接线缺口（不造占位，登记未决）

- 可走旗（FUN_6f66ea60 出参 @[ebp-4]）与每帧贴地站 FUN_6f637730（FUN_6f76f520/FUN_6f76f540）不实现——输入不可得；`image_walkable_z_offset=15.0` 由 config 承载待接。
- 屏上发射（0xa0 叠层顶点流/绘制序 21 站）＝SPLAT-W2/frame3d 域（台账㉔轮入口）。
- GEAR 偏好双域现值＝运行期读数（配方在档归他机）；config 只承载 Profile 文档源。
- `vt+0xe0` 渲染位置读体不实现——`pos` 显式输入（调用链供给）。
- UI 圈对象（FUN_6f74da00/6f75e340 宿主）无产品承载——几何形以构造子转录，不接 UI 域。

## 验证结果（收班回填，聚焦口径；全量未跑——多窗口令）

- `cargo check -p war3 --lib` 与触及三测试件（`--test selection_circle_e0264 --test battle_upres_e0264 --test team_shadow_e0264`）零错（`Finished dev profile`）。crate 级 `--all-targets` 现含并行闪电窗在途 `battle_fx_env_e0313c` 2 处编译错（其 world_runtime/fx_env 文件面）＋在途 warning 数枚——非本窗文件面，未触碰；`world_runtime/ai/drive.rs` `EXIT_COMPLETED` unused-import warning＝他窗在途件，未触碰。
- `cargo test -p war3 --test selection_circle_e0264`：**6 passed / 0 failed**（0.25s）——既有 2 项（构造点适配，断言面不变）＋新增 4 项：`corpus_effective_miscdata_and_override_order`／`corpus_tier_walkthrough`／`selection_entry_corpus_vectors`／`emu_section1_true_byte_tier_vectors`。
- `cargo test -p war3 --test battle_upres_e0264`：**24 passed / 0 failed**（复跑，零改动）。
- `cargo test -p war3 --test team_shadow_e0264`：**8 passed / 0 failed**（复跑，零改动）。
- `cargo test -p war3 --lib render::selection_circle`：**4 passed / 0 failed**（既有 3＋新增 `build_site_geometry_full_size_and_half_origin`）。
- rustfmt：触及四文件 `rustfmt --edition 2021 --check` 全过（CRLF 工作树形态恢复保持；`git diff` 纯内容增量——selection_circle.rs 118+/tiers.rs 13+/tests 514+/config.rs 新件）。
- 证据面：三摘要 LF 归一 sha256 实测＝登记值（`fc271bed…`/`d7d6b7ff…`/`d5171063…`）；`UI\MiscData.txt` 链读 winner=0、9954B sha256 前 16 `d097d3cbb4a03719`＝corpus 摘要同值（测试内机械对拍）。零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉模型。

## 未决项（沿留移交）

- **接线缺口（地址＋所需输入）**：每帧贴地站 FUN_6f637730＝可走旗（FUN_6f66ea60 出参 @[ebp-4]，vt+0xe0 位置读面）＋`ImageWalkableZOffset`（config 已承载 15.0）→FUN_6f76f520(柄,zOff)/FUN_6f76f540(柄,&pos 12B)——屏上叠层池接入后可闭（SPLAT-W2/frame3d 域）。
- **屏上发射**：0xa0 叠层顶点流→frame3d 固定绘制序（Dotted=bit8 渲染侧无读者负观察在档）——SPLAT-W2 域。
- **GEAR 偏好双域现值**（'SelectionCircle' 偏好侧同名键有无）＝运行期读数，配方在档归他机；config 只承载 Profile 文档源。
- **UI 圈对象**（FUN_6f74da00/6f75e340 宿主、vt+0xf0 标量源语义）无产品承载——几何形已以 `CircleGeometry::from_scalar` 转录；宿主域接入归菜单/HUD 轨道。
- **`FUN_6f76f5f0` 重建链 origin/size 拆分的独立字节复核**（增补三 D 只钉 FUN_6f76d5f0 两 mulss 站；f5f0 按「同 0.5 只进 origin」原则同读）——登记候选，归取证窗裁定。
- **ubersplat.rs「只清旧」读法复核**（增补二 Q4「清旧体两支皆写 −1」勘误候选）＝UberSplat 轨道（非本窗文件面）。
- e0264 未决①血条 quad 发射体／③GEOA 施加体维持（非本窗）。
