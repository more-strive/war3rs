# WARP 定因只读窗（WARP-BISECT-W，2026-12-03）：`menu_panel_alpha_fix_e0307::warp_top_right_panel_parts_render_nonzero_at_stand` 像素钉值二分

- 轨道：菜单线（像素面）；性质：**只读定因**——零行为码、零测试基线改动、零 REA job、零 War3.exe 启动/attach。
- 开工：2026-12-03 晚（首轮隔离树构建 23:01 起）；`git fetch` 后 `HEAD = origin/main = 991deb55`；`War3.exe` sha256 `487622df…e0f2`、`Game.dll` sha256 `e04d1716…0c3a` 核吻合。
- 主目录落点：仅本任务记录＋菜单台账追加一节。其余全部在 `.local/warp-bisect-20261203/`（隔离树已清，日志/脚本/探针源保留，见 §9、§10）。
- 本机环境：Windows `10.0.26300`（26H2，UBR 9974）；GPU `Intel(R) Arc(TM) 130T GPU (16GB)`（驱动 `32.0.101.8991`）；rustc `1.100.0 (0ef1bc386 2026-11-09)`、cargo `1.100.0 (3acc79c0c 2026-11-05)`；四树 `Cargo.lock` 的 wgpu 均 `30.0.1`（`22f6196b`／`12a61a17`／HEAD 为 `30.0.2`，升级提交 `75bbe6cc` 12-02 11:17）。

## 结论（先读）

1. **首坏提交＝`45c1a4df`**（`45c1a4df65df254ecc15ed1ab24095baa8594dd3`，12-01 23:11:51，「修复左下角面板顶边黑线——E-0303 MDX TEXS.flags 四档 wrap 寻址闭合与消费」）。四棵隔离树实跑：`2a8120cd` 绿（3/3）＝`a9835c5f` 绿（3/3）→ `45c1a4df` 红（`part#13 4331≠4446`）＝`92644a79` 红。`45c1a4df` 的父提交就是 `a9835c5f`，两点邻接，无需续二分。在档三份记录（M13／W15／harness-json-strict）按内容与时间线做的归因**经 A/B 实跑成立**。
2. **性质＝证据驱动的基线漂移，不是行为回归。** 同一二进制（`45c1a4df`）内单变量 A/B：把 part#13 所用贴图的 `TEXS.flags` 强制成 `|3`（＝修前硬编码 Repeat）读数回到 4446，按文件旗标读 4331；差出的 115 像素全部落在 `y=518` 这一行（v≈0 顶边）。part#13 用 `TEXS[6] Textures\GlueScreen-Panel-GearRail.blp`，`flags=0x0`，按 E-0303 增补七应为双轴 `CLAMP_TO_EDGE`——修前渲染器一律 Repeat 是偏离证据的一侧。变化方向与契约一致；测试头注声明的意图「既有件仍保持非零」仍成立（4331>0），失败的只是「计数恰等于修前读数」这条更严的锁。
3. **跨机 part#9（本机 2990／他机 2991）＝非同因。** ①同二进制 A/B 里 part#9（`TEXS[2] flags=3`）在 Repeat／Clamp 三变体下逐字节相同；②**本机同一 exe 只把适配器从 WARP 换成硬件（Intel Arc）就读 2991**（part#10／#11 同步 +1＝1729／1792，part#13＝4332），两种适配器各自多次复跑读数恒定、全部 bbox 相同——计数钉随适配器差 ±1，与 TEXS wrap 修改无关；③在档证据：他机提交 `998d0f81`（早于 `45c1a4df`）的提交说明已记 part#9 2991。他机实际适配器未验，复核配方见 §6.4。
4. **交用户裁决两件事**（本窗不动测试）：①part#13 重钉值（本机 WARP＝4331，依据＝E-0303 增补七＋`45c1a4df`；他机读数待复核）；②逐像素计数钉的跨适配器口径——精确计数只对特定适配器成立，bbox 在两种适配器下一致（§7）。

## 1 开工核对与在档线索复核

| 线索 | 复核结果 |
|---|---|
| ①测试文件末次改动＝`2a8120cd` | 成立：`git log -- crates/war3/tests/menu_panel_alpha_fix_e0307.rs` 仅此一笔（12-01 18:43:05）。钉值位置 613–629 行属实。 |
| ②M12 绿门不含 `45c1a4df` | 成立：M12 记录「同域回归 14 套件 90/90」在重放前；重放到 `aeb4b845`（含 `45c1a4df`）后只复验了 5 套件＋`render_frame3d`，不含本套件。 |
| ③多窗读数恒 `part#13 4331≠4446` | 成立（M13／W15／harness-json-strict／GREEN-W 记录逐一 grep 核对）。 |
| ④归因 `45c1a4df` 无 A/B 实跑 | 成立——三份记录均无隔离树对照跑；本窗补上（§3、§5）。 |
| ⑤review-fix 嫌疑 `e4a2e1e7`／`3eafe539`（12-03） | 不采成立：首坏在 `45c1a4df`（12-01）。另：review-fix 记录「part#9：11-29 全量绿门后某刀打破」不成立——该测试 12-01 18:43 才诞生，且他机在档首跑（`998d0f81`）即红在 part#9（§6.2）。 |

- **目标二进制**：`testdata/WarcraftIIIFrozenThrone/`，`War3.exe` `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`、`Game.dll` `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（开工实算）。
- **语料档**（本窗实算 sha256，`.local/warp-bisect-20261203/logs/corpus-mpq-sha256.txt`）：`War3Patch.mpq` `873825f5…b53f`（55,646,795 B）、`War3xLocal.mpq` `973f32a6…f86e`（100,480,115 B）、`War3x.mpq` `511889af…d5da`（356,761,476 B）、`war3.mpq` `0516a94a…799c`（451,831,950 B）。
- **模型**：`UI\Glues\SpriteLayers\Expansion\TopRightPanel-Expansion.mdx` 339,976 B（探针记 fnv1a64 `c4bc1fc3495c6eeb`；本窗未重算 sha256，E-0307 所记 `78c321fa…` 为引用值）。
- **证据依赖**（只引用，不新增）：`docs/evidence/e0303.md` 增补（2026-12-01，TEXS.flags 逐部件 wrap）第 1–3 条；`docs/evidence/e0307.md` 事实④⑤与消费注记；`evidence/summaries/e0307-panel-pixels.txt`。

## 2 方法：隔离树与命令

树基目录 `D:\code\GameCode\war3rs\.local\warp-bisect-20261203\`；每树 `git archive <commit> | tar -x -C t-<commit>`，`testdata` 用 PowerShell `New-Item -ItemType Junction` 指向主目录 `testdata`（只读使用），**每树独立 `target/`**（共用 target 的事故见 §8）。

| 树 | 提交 | 提交时间 | 文件数 |
|---|---|---|---|
| `t-2a8120cd` | `2a8120cd0d9dea11a557651de5f5698cb8f76b7d` | 12-01 18:43:05 | 7042 |
| `t-a9835c5f` | `a9835c5f950cb3b760b30352bc2a1ac4966087e8` | 12-01 23:11:09 | 7071 |
| `t-45c1a4df` | `45c1a4df65df254ecc15ed1ab24095baa8594dd3` | 12-01 23:11:51 | 7073 |
| `t-92644a79` | `92644a794a9f142e0c633234732f8d2780b54f9b` | 12-01 23:27:46 | 7075 |

每树命令（树目录内；环境 `CARGO_HOME='D:\c-migrated\cargo' RUSTUP_HOME='D:\c-migrated\rustup'`，PATH 前置工具链真身目录，`CARGO_TARGET_DIR=<树>/target`；脚本 `run-tree.sh`）：

```bash
cargo test --workspace --no-run --test menu_panel_alpha_fix_e0307 --offline      # LNK1104 循环预热；四树均第 1 轮收敛，Compiling 96 行，零 LNK1104
cargo test --workspace --test menu_panel_alpha_fix_e0307 --offline -- --nocapture --test-threads=1
cargo test --workspace --test menu_panel_alpha_fix_e0307 --offline warp_top_right_panel_parts_render_nonzero_at_stand -- --exact --nocapture
```

时间：四树冷编 23:05:45–23:10:33（两驱动并行 A=`2a8120cd`→`a9835c5f`、B=`45c1a4df`→`92644a79`）；单测 `--exact` 23:11:12–23:11:39。每树测试 exe 的 sha256 互不相同（见 §3 表尾），证明四树跑的确实是四个不同的二进制。

## 3 四树读数全表（part#0–13，非清屏像素数）

| part | `2a8120cd` | `a9835c5f` | `45c1a4df` | `92644a79` | bbox（px，四树相同；part#13 除外） |
|---|---|---|---|---|---|
| 空集 999 | 0 | 0 | 0 | 0 | — |
| #0 | 7200 | 7200 | 7200 | 7200 | `x[781,792] y[0,599]` |
| #1 | 7800 | 7800 | 7800 | 7800 | `x[787,799] y[0,599]` |
| #2 | 78975 | 78975 | 78975 | 78975 | `x[557,799] y[98,422]` |
| #3 | 6000 | 6000 | 6000 | 6000 | `x[542,561] y[108,407]` |
| #4 | 10383 | 10383 | 10383 | 10383 | `x[542,799] y[85,432]` |
| #5 | 7952 | 7952 | 7952 | 7952 | `x[564,728] y[0,103]` |
| #6 | 1993 | 1993 | 1993 | 1993 | `x[590,705] y[0,74]` |
| #7 | 0 | 0 | 0 | 0 | — |
| #8 | 546 | 546 | 546 | 546 | `x[552,614] y[396,427]` |
| #9 | 2990 | 2990 | 2990 | 2990 | `x[698,799] y[540,599]` |
| #10 | 1728 | 1728 | 1728 | 1728 | `x[714,784] y[553,597]` |
| #11 | 1791 | 1791 | 1791 | 1791 | `x[688,799] y[513,599]` |
| #12 | 3690 | 3690 | 3690 | 3690 | `x[673,799] y[504,599]` |
| #13 | **4446** | **4446** | **4331** | **4331** | 修前 `x[684,798] y[518,599]`；修后 `x[693,798] y[519,599]` |

| 树 | 整套件（3 测） | 单测 `--exact` 退出码 | 测试 exe sha256 |
|---|---|---|---|
| `2a8120cd` | ok，3 passed | 0 | `9d7785e87b3d9b67883e600fdad9615655a8e4b99a1e948e2f50f63612a837e4` |
| `a9835c5f` | ok，3 passed | 0 | `78d91b26588d6d39fb564b9d5acd7118f5d19a777ee4fe3e871abd12456afde2` |
| `45c1a4df` | FAILED，2 passed／1 failed | 101 | `dc4f5b5ec34ca67c3cbb756b7774773cb6da5b1d64ff29b6a80abaabb2a14a36` |
| `92644a79` | FAILED，2 passed／1 failed | 101 | `b9ede6edc80a55dfb0aad3db055ff8ceb59d4c3dafea32377823274ed4b4b343` |

- 失败信息（两红树相同）：`menu_panel_alpha_fix_e0307.rs:625:9`，`left: 4331`，`right: 4446`，「既有可见件 part#13 像素数应对齐 E-0307 事实⑤基线」。
- **跑间重复性**（直接调各树 exe，每树 12 次；`repeat_runs.py` → `logs/repeat-runs.txt`）：四树 48 次读数逐项相同，退出码恒 0／0／101／101。本机无跑间抖动。
- **HEAD 对照**：GREEN-W 窗 12-03 22:39 在主目录 HEAD（`991deb55`，wgpu 30.0.2）的全量门日志 `.local/green-world-entry-20261203/formal-nofailfast.log:4445-4459` 所记 part 全表与上表「修后」列逐数相同（`part#13 4331 x[693,798] y[519,599]`）——即 `45c1a4df` 起到 HEAD 本机读数未再变。

## 4 首坏提交

`45c1a4df^ = a9835c5f`（`git rev-parse --short 45c1a4df^` 核对）。`a9835c5f` 绿、`45c1a4df` 红，两点相邻 ⇒ 首坏提交唯一确定为 **`45c1a4df`**。任务书列的其余碰 `render/` 的提交（`d8274df2` W13 地形、`998d0f81` frameui 九宫、M12 `92644a79` 本身）都被这对邻接点排除：`a9835c5f` 已含 `d8274df2`，读数仍为 4446；`92644a79` 与 `45c1a4df` 读数相同。

## 5 性质判定

### 5.1 diff 阅读（`git show 45c1a4df -- crates/war3/src/render/layer_anim.rs crates/war3/src/render/model3d.rs`）

- `MeshPart` 增 `texture_wrap`（＝层 0 贴图 `TEXS.flags & 3`，无层/越界默认 3）；`LayerAnimTable` 增 `tex_wrap_of_id`／`texture_wrap_of_id`。
- 渲染器把单个 `sampler`（硬编码 `address_mode_u/v = Repeat`）换成四档 `samplers: [wgpu::Sampler; 4]`，下标＝`wrap & 3`：bit0 置位→U `Repeat`，否则 `ClampToEdge`；bit1 同理管 V 轴。静态绑组、翻页换绑（缓存键加 wrap）、多实例绑组三处都按件选采样器。
- 改动面里没有别的行为变化：翻页/多实例只多了一个采样器选择维度。同提交另增 `tests/menu_texs_wrap_e0303.rs`（TopLeftPanel `GEOS[6]` 对照）与 `render_frame3d.rs` 两处结构体字面量。

### 5.2 同二进制单变量 A/B（探针树 `t-probe`＝`git archive 45c1a4df`＋一个 scratch 测试，其余零改动）

探针 `zz_warp_bisect_probe.rs`（附录 A）复用原测试的装载与渲染代码，在解析后改写模型的 `TEXS.flags` 再建网格，三个变体：`asis`＝文件旗标；`rep`＝全表 `flags |= 3`（等价于修前「一律 Repeat」）；`clamp`＝全表 `flags &= !3`。

| part | 贴图（TEXS） | `flags`／`&3` | UV 域 | `asis` | `rep` | `clamp` |
|---|---|---|---|---|---|---|
| #0 | TEXS[0] `Textures\GlueScreen-Panel-Rail.blp` | 0／0 | `u[0.0005,0.9995] v[-5,1]` | 7200 | 7200 | 7200 |
| #1 | TEXS[1] Rail | 3／3 | 同 #0 | 7800 | 7800 | 7800 |
| #2–#6、#9–#12 | TEXS[2] `…GlueScreen-Panel-MetalPieces-Expansion.blp`（#3 为 TEXS[3] MetalBorder） | 3／3 | 图集内部（如 #9／#10 `u[0.005,0.49] v[0.505,0.995]`） | 同 §3 | 同 | 同 |
| #7 | TEXS[4] `…BNetChannel.blp` | 1／1 | — | 0 | 0 | 0 |
| #8 | TEXS[5] `…Panel-ExpansionDetail.blp` | 0／0 | `u[0.5,1] v[0.75,1]` | 546 | 546 | 546 |
| **#13** | **TEXS[6] `Textures\GlueScreen-Panel-GearRail.blp`** | **0／0** | **`u[0,1] v[0,1]`** | **4331** | **4446** | **4331** |

- 掩码级差分（`rep` 对 `asis`）：**只有 part#13 变**——`only_rep`（Repeat 非清屏、修后清屏）＝115 像素，`bbox=x[684,798] y[518,518]`（恰一行 115 列），`only_asis`＝0；其余 part 差集全 0。
- 字节级差分（任一 RGBA 字节不同，不看掩码）：part#13＝195 像素＝`y=518` 行 115 像素＋`x=798` 列 `y=520..599` 共 80 像素，最大通道差 90；**part#0＝5945 像素**（`x[781,792] y[0,499]`，最大通道差 37，计数不变——该件 `filter=1 blend=1`，两种采样器下掩码相同而颜色字节有差）；其余 part 字节级差 0。
- 旧侧对照（`t-probe-old`＝`git archive a9835c5f`＋同一探针）：三变体 14 个 spec **全部逐字节相同**（part#13 恒 4446）——修前渲染器完全不消费 TEXS 旗标。

### 5.3 方向与契约

- 贴图 `GearRail.blp` 128×64 四边 alpha（探针实读）：顶行（v=0）`min=0 max=3 mean=0.11`（128 个 texel 全 ≤3）；底行（v=1）`min=2 max=254 mean=232.91`；左列（u=0）全 ≤3；右列（u=1）`mean=238.27`。
- **观察**：part#13 是 UV 恰为 `[0,1]²` 的四边形（屏幕上 115×82 px）。修前 `y=518` 行非清屏——样例像素 `(684,518)` 修前 `[0,0,249,249]`、修后 `[0,0,255,255]`（＝清屏色）；差集只有这一行。
- **机制读法（本窗推断，未逐像素采贴图值）**：该行贴图坐标贴着 v≈0 边缘。Repeat 的双线性会掺入回绕过来的底行（alpha 均值 232.91）而成为非清屏；Clamp 只掺顶行（alpha 全 ≤3，低于档 2 的 `alpha_ref=4/255≈0.0157`，E-0307 事实④）而被丢弃，读数少 115。
- 与 E-0303 增补七第 1 条逐项对得上：`bit0 (WrapWidth)→U REPEAT`、`bit1 (WrapHeight)→V REPEAT`、缺位取 `GL_CLAMP_TO_EDGE`；`TEXS[6] flags=0x0` ⇒ 双轴 CLAMP。变的正是 CLAMP 该变的那条边，没变的 part（`flags=3`）一个字节都没动。这与 `45c1a4df` 自己修的 TopLeftPanel `GEOS[6]`（同一张 GearRail、同一机制「v≈0 顶边回绕采到底行不透明暗边」）是同一条证据的同一后果。
- 结论：**证据驱动的基线漂移**。不满足「首坏在别处」或「变化方向与契约不符」任一回归判据。

### 5.4 旧钉值的来历

`4446` 出自 `evidence/summaries/e0307-panel-pixels.txt`（12-01 17:08，临时探查 `zz_panel_offscreen.rs`）的 `orig spec=13 … nonclear=4446 bbox x[684,798] y[518,599]`——是**当时自家渲染器（一律 Repeat）的离屏读数**，不是从引擎二进制派生的数。E-0307 事实⑤与消费注记把它记为「既有可见件读数」，M10 据此写成了相等断言。证据面（「哪些件出像素」＝「初值非 0 的件」）不受影响；受影响的只是这一个计数。

## 6 跨机 part#9（本机 2990／他机 2991）

### 6.1 本机可证部分

| 项 | 读数 |
|---|---|
| 适配器（原测试口径 `force_fallback_adapter: true`） | `Microsoft Basic Render Driver`，vendor 5140，device 140，`device_type=Cpu`，backend `Dx12`，driver `10.0.26100.9818` |
| part#9 对采样器的敏感性 | 零：Repeat／Clamp 下掩码与字节均相同（UV 在图集内部，不触边） |
| 跑间重复性 | 四树各 12 次直调＋探针进程内 2 遍＋探针另跑 5 次：读数恒 2990 |
| **换硬件适配器**（同一探针 exe，`PROBE_ADAPTER=hw` → `Intel(R) Arc(TM) 130T GPU`，backend `Vulkan`，driver_info `101.8991`） | part#9＝**2991**，part#10＝**1729**，part#11＝**1792**，part#13＝**4332**（`rep` 变体 4447）；另跑 5 次全同；**全部 bbox 与 WARP 档相同** |

| part | WARP `asis`／`rep` | 硬件 `asis`／`rep` | bbox 相同 |
|---|---|---|---|
| #0、#1、#2–#6、#8、#12 | 7200／7200、7800、78975、6000、10383、7952、1993、546、3690（两档同值） | 同左 | 是 |
| #9 | 2990／2990 | **2991／2991** | 是 |
| #10 | 1728／1728 | **1729／1729** | 是 |
| #11 | 1791／1791 | **1792／1792** | 是 |
| #13 | 4331／4446 | **4332／4447** | 是 |

两个效应彼此独立且可加：TEXS wrap 的 −115 在两种适配器下都是 −115（4446→4331、4447→4332）；适配器带来的 +1 在 Repeat 与修后两变体下都是 +1。

### 6.2 在档证据（他机）

- **两笔嫌疑提交都是他机提交**（本机 reflog 实读；本机无任何指向它们的本地 `commit` 条目）：
  - `45c1a4df refs/remotes/origin/main@{2026-12-01 23:18:07 +0800}: fetch origin: fast-forward`
  - `998d0f81 refs/heads/main@{2026-12-01 21:58:54 +0800}: pull --ff-only: Fast-forward`
- 他机提交 `998d0f81`（12-01 21:57，**早于** `45c1a4df`；树＝`8739a9ae`＋frameui 改动，不含 TEXS wrap）的提交说明：「合并至 origin/main（8739a9ae）后全仓 … 322 套件 3242 passed、1 failed（仅既有跨机 1 像素 WARP 差异 menu_panel_alpha_fix_e0307::part#9 2991 vs 2990）」。这是提交说明里最早提到 2991 的一笔（`git log --grep=2991`）。
- 其后 `45c1a4df`、`fbb9a143`（12-02 23:49；本机 reflog 为 `fetch origin: fast-forward`，同为他机提交）、`a927d961`（REVIEW-FIX，基线 `22f6196b`，wgpu 30.0.2；本机 main 由 `22f6196b` 经 `pull: Fast-forward` 直接到 `12a61a17`，未在它落脚）的说明同样记 part#9 2991。即他机在 wgpu 30.0.1 与 30.0.2 下读数都是 2991。
- 他机的 part#13 读数**在档没有**：原测试在 part#9 断言处即停，读不到 #10–13。

### 6.3 判定与边界

- **判定：非同因。** part#9 的 1 像素与 `45c1a4df` 无关（§6.1 对采样器零敏感＋§6.2 他机先红）。它也不是「WARP 跑间非确定性」——本机各档重复跑全同；它是**适配器相关的读数差**：本机 WARP 2990、本机硬件 2991，他机读数落在本机硬件档那一类。
- **未证（证不了，只列配方）**：他机那次跑用的到底是什么适配器（WARP 的哪个版本、还是硬件设备被当作 fallback 返回）；他机在 `2a8120cd`／`a9835c5f` 上的机械复跑；他机的 part#10–13 读数。

### 6.4 他机复核配方（在他机执行；全程隔离树，零 War3.exe）

0. 记环境：`Get-CimInstance Win32_VideoController | Select Name,DriverVersion`；`[Environment]::OSVersion.Version` 与 `(Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion').UBR`；`rustc --version`；`git show <提交>:Cargo.lock` 里 wgpu 版本。
1. `git fetch origin`，确认 `2a8120cd`、`a9835c5f`、`45c1a4df` 可见。
2. 两棵树：`git archive 2a8120cd | tar -x -C .local/warp-bisect/t-2a8120cd`、`git archive a9835c5f | tar -x -C .local/warp-bisect/t-a9835c5f`；各建 `testdata` Junction（PowerShell `New-Item -ItemType Junction`，Git Bash 的 `mklink` 参数会被路径转换吃掉）。**每树独立 `target/`，不要共用 `CARGO_TARGET_DIR`**（§8）。
3. 各树跑原测试：`cargo test --workspace --test menu_panel_alpha_fix_e0307 --offline -- --nocapture --test-threads=1`，读 `WARP-PART spec=9`。
4. 不短路全读数（原测试在 part#9 处即停）：把附录 A 的探针源存为树内 `crates/war3/tests/zz_warp_bisect_probe.rs`（2a8120cd 起即可编，本窗已在 `a9835c5f` 与 `45c1a4df` 两点实编实跑），`cargo test --workspace --test zz_warp_bisect_probe --offline -- --nocapture --test-threads=1`，读 `PROBE-ADAPTER`（适配器实名）与 `PROBE-VAR variant=asis spec=N`（全部 part）。再对同一 exe 加环境变量 `PROBE_ADAPTER=hw` 跑一次，得硬件适配器档。

| 他机观察 | 判定 |
|---|---|
| `2a8120cd` 与 `a9835c5f` 均红在 part#9＝2991 | part#9 偏差先于 `45c1a4df`，与 part#13 不同因——机械确认本窗结论；review-fix「11-29 绿后某刀打破」作废。 |
| 两点均为 2990 绿 | 2991 由 `(2a8120cd..a9835c5f]` 或更晚的提交在他机引发，与在档 `998d0f81` 说明相抵——需续查（本机该区间读数恒 2990）。 |
| `PROBE-ADAPTER` 是 `Microsoft Basic Render Driver` 且 driver 串 ≠ `10.0.26100.9818` | 他机 2991 来自不同版本的 WARP（跨机 WARP 版本差）。 |
| `PROBE-ADAPTER` 是硬件设备 | 他机的 fallback 适配器不是 WARP。 |
| `PROBE-ADAPTER` 同为 `…26100.9818` 而读数仍 2991 | 本窗的适配器解释不完整，需另查。 |

## 7 重钉建议表（交用户裁决；本窗不动测试）

新读数取本机三点一致值（`45c1a4df`／`92644a79` 隔离树＋HEAD `991deb55` GREEN-W 日志），WARP＝`Microsoft Basic Render Driver 10.0.26100.9818`，wgpu 30.0.1（HEAD 30.0.2 同值）。

| part | 旧钉 | 本机 WARP 新读数 | 本机硬件适配器读数 | bbox（两适配器相同） | 受 `45c1a4df` 影响 | 依据／备注 |
|---|---|---|---|---|---|---|
| #0 | 7200 | 7200 | 7200 | `x[781,792] y[0,599]` | 计数不变（字节级 5945 px 变） | 不需重钉 |
| #1 | 7800 | 7800 | 7800 | `x[787,799] y[0,599]` | 否 | 不需重钉 |
| #9 | 2990 | 2990 | **2991** | `x[698,799] y[540,599]` | 否 | **他机首红点**；随适配器 ±1 |
| #10 | 1728 | 1728 | **1729** | `x[714,784] y[553,597]` | 否 | 随适配器 ±1（他机未读到） |
| #11 | 1791 | 1791 | **1792** | `x[688,799] y[513,599]` | 否 | 随适配器 ±1（他机未读到） |
| #12 | 3690 | 3690 | 3690 | `x[673,799] y[504,599]` | 否 | 不需重钉 |
| **#13** | **4446** | **4331** | 4332 | `x[693,798] y[519,599]`（旧 `x[684,798] y[518,599]`） | **是，−115＝`y=518` 行** | **重钉对象**：`TEXS[6] flags=0`→双轴 CLAMP（E-0303 增补七第 1 条＋`45c1a4df`） |

- 重钉 #13 时同步三处文字（归菜单线所属窗）：测试文件头注与 613 行注释的「对账 E-0307 事实⑤读数」；`docs/evidence/e0307.md` 消费注记里的「逐像素不变（…／4446）」——建议加勘误注记指向新读数，**不改写**事实⑤与 `e0307-panel-pixels.txt` 的修前记录（那是修前渲染器的如实读数）。
- **待裁决的口径问题**：#9／#10／#11／#13 的精确计数只对特定适配器成立（本机 WARP 与硬件差 1，他机又不同），而 bbox 在本机两种适配器下全同。可选方向（本窗不选）：(a) 维持精确计数，钉值注明「本机 WARP `10.0.26100.9818`」口径，他机按已知变体处理；(b) 计数改容差（±1 或 ±2）＋bbox 精确相等；(c) 其它。等 §6.4 他机读数回来再定更稳。

## 8 过程事故：共用 target 串树（首轮作废）

首轮（23:01–23:02）四棵树共用一个 `CARGO_TARGET_DIR` 以复用依赖缓存，结果四树跑的是**同一个 exe**（日志 `Running` 行哈希同为 `1dc2ed16a4e6daae`，后三树 `Compiling=0`）：cargo 不把工作区路径算进路径依赖的指纹，新树的源文件 mtime 早于上一树的构建产物，被判「已最新」。那一轮「四树全绿 4446」是假象，已整目录移入 `logs-invalid-shared-target/` 作废。修法＝每树独立 `target/`（§2），判据＝各树 exe sha256 互不相同且 `Compiling` 行数 >0。共用 target 在**同一棵树**的多条命令之间没问题（§3 的 `--exact` 单测就是复用本树产物，exe sha256 与整套件跑一致）。

## 9 文件与日志清单（`.local/warp-bisect-20261203/`，gitignore 内）

| 路径 | 内容 | sha256 |
|---|---|---|
| `logs/2a8120cd.full.log` | 整套件 `--nocapture --test-threads=1` | `8fa9e750…b924` |
| `logs/2a8120cd.single.log` | 单测 `--exact` | `65ab320f…327f` |
| `logs/a9835c5f.full.log` | 同上 | `109e3470…7720` |
| `logs/a9835c5f.single.log` | 同上（输出与 `2a8120cd.single.log` 逐字节同，故哈希同） | `65ab320f…327f` |
| `logs/45c1a4df.full.log` | 同上 | `13b33b06…290e` |
| `logs/45c1a4df.single.log` | 同上 | `a2a8d8f2…2c59` |
| `logs/92644a79.full.log` | 同上 | `52165031…194b` |
| `logs/92644a79.single.log` | 同上 | `3d07dcde…753c` |
| `logs/<提交>.{full,single}.norun.log`、`.progress`、`.done`、`logs/driver-{A,B}.progress` | 构建日志、exe 路径与 sha256、退出码 | — |
| `logs/repeat-runs.txt` | 四树各 12 次直调读数 | `f0c43810…b8f3` |
| `logs/probe.log` | 探针 @`45c1a4df`，WARP | `3aadbdbf…b604` |
| `logs/probe-hw.log`、`probe-hw-run1..5.log` | 探针 @`45c1a4df`，硬件适配器 | `54e61344…31a3`（前者） |
| `logs/probe-warp-run1..5.log` | 探针 @`45c1a4df`，WARP 复跑 | — |
| `logs/probe-old.log` | 探针 @`a9835c5f`，WARP | `29f74d1b…cdf6` |
| `logs/corpus-mpq-sha256.txt`、`logs/tree-commits.txt`、`logs/cleanup-retry.txt` | 语料哈希、树↔提交、清理重试 | — |
| `logs-invalid-shared-target/` | 首轮作废日志（§8） | — |
| `zz_warp_bisect_probe.rs` | 探针源（＝附录 A） | `3d2852eb324034968e6650ccafb578a24baa9c4f93aa4a0f064269285141c4c1` |
| `run-tree.sh`、`run-all.sh`、`run-probe.sh`、`run-probe-old.sh`、`repeat_runs.py`、`show_probe.py`、`mkjunction.ps1`、`cleanup_retry.py` | 复跑脚本 | — |

复跑单树：`git archive <提交> | tar -x -C .local/warp-bisect-20261203/t-<提交>` → 建 Junction → `bash run-tree.sh <提交> full -- --nocapture --test-threads=1`（冷编实测约 2.5 分钟／树）。

## 10 清理与主目录状态

- **隔离树**：六个 `testdata` Junction 已先全部删除（`[IO.Directory]::Delete`；删后 `.local/warp-bisect-20261203/` 下重解析点计数 0，主目录 `testdata/WarcraftIIIFrozenThrone` 22 项完好、`Game.dll` sha256 复核 `e04d1716…0c3a`）。`t-2a8120cd`／`t-45c1a4df`／`t-probe-old` 三树已整树删除（各约 1.5 GB）。
- **残留**：`t-a9835c5f`（14 个）／`t-92644a79`（13 个）／`t-probe`（1 个）共 **28 个 `.exe` 删不掉**（构建脚本 exe 27 个＋测试／探针 exe 2 个；本任务已无进程在跑）。这是本机已知现象（新建 exe 被暂锁，LNK1104 同族，成因未定、不预设归因），`rmdir /S /Q` 15 轮×20 秒重试零变化（`logs/cleanup-retry.txt`）。残留目录内零重解析点，锁解后 `cmd /c rmdir /S /Q <目录>` 即可，或重启后再删。
- **保留**：`logs/`、`logs-invalid-shared-target/`、脚本与探针源（§9）。
- **主目录**：本窗只落两个文件——本任务记录（新建）与菜单台账文末追加的一节（经 `window_stage.py commit`，台账 blob 自 `git show HEAD:` 出发只加本窗增量）。`crates/`、`docs/`、测试基线零改动；工作树里其余改动均为他窗在途，未触碰。

## 11 未决项

1. part#13 重钉值与计数钉口径——交用户裁决（§7）；落码归菜单线所属窗。
2. 他机机械复核（§6.4）：他机适配器实名、`2a8120cd`／`a9835c5f` 上 part#9 读数、part#10–13 读数。
3. `review-fix-20261203.md` 里「part#9：11-29 全量绿门后某刀打破」一句与本窗结论相抵（该测试 12-01 18:43 才诞生；他机在档首跑即红）——建议该窗改述，本窗不动他窗记录。
4. 其它菜单模型里 `TEXS.flags≠3` 的贴图在 `45c1a4df` 后同样改了寻址（属该修复的本意），其像素读数若另有钉值需各自复核——不在本窗面。

## 附录 A　探针源码 `zz_warp_bisect_probe.rs`（只放隔离树，不入仓；他机配方用）

```rust
//! WARP-BISECT 2026-12-03 scratch probe — lives ONLY in an isolated tree
//! (drop-in: compiles both before and after 45c1a4df — reads only APIs present since M10 / 2a8120cd).
//! (`.local/warp-bisect-20261203/t-probe` = `git archive 45c1a4df` + this file). Never committed.
//! Numeric readouts only (counts / bounding boxes / channel statistics); no visual judgement.
//!
//! Q1 adapter: what `force_fallback_adapter` yields here (name/vendor/type/backend/driver) + wgpu version.
//! Q2 model: TEXS table (path/flags), and for parts #0–13: texture id/path, `flags & 3`, UV range.
//! Q3 A/B (same binary, same tree; the ONLY variable is `TEXS.flags & 3` => wrap sampler):
//!    `asis`  = file flags (post-45c1a4df behavior),
//!    `rep`   = `flags |= 3` on every TEXS (== pre-45c1a4df hardcoded Repeat),
//!    `clamp` = `flags &= !3` on every TEXS.
//!    Per part: nonclear count/bbox; pixel-set symmetric differences `rep` vs `asis`.
//! Q4 texture border alpha statistics (four border lines) for the textures used by #9–13.
//! Q5 in-process repeatability: render `asis` twice, compare masks.

use std::collections::HashSet;
use std::path::Path;

use war3::assetflow::decode_blp_bytes;
use war3::mpq::{crypt::CryptTable, Archive};
use war3::render::anima::{resolve_vertex_nodes, Skeleton};
use war3::render::model3d::{Model3dRenderer, ModelMesh, SceneCamera, TexturePayload};
use war3::render::{ndc_z_unit_range, ortho_e0233, rgba8_payload, wgpu};

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const RIGHT: &str = "UI\\Glues\\SpriteLayers\\Expansion\\TopRightPanel-Expansion.mdx";
const MPQ_ORDER: [&str; 4] = ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"];
const SEQ_STAND: usize = 5;
const SPECS: [usize; 15] = [999, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13];
const VARIANTS: [&str; 3] = ["asis", "rep", "clamp"];
const CLEAR: [u8; 4] = [0, 0, 255, 255];

fn warp_device() -> Option<(wgpu::Device, wgpu::Queue)> {
    let instance = war3::render::headless_instance();
    println!("PROBE-ENV backend=dx12 shader=Fxc (per war3::render::headless_instance); wgpu version = read it from this tree's Cargo.lock");
    // PROBE_ADAPTER=hw -> hardware adapter (HighPerformance, no fallback); default -> the test's own choice (fallback/WARP).
    let hw = std::env::var("PROBE_ADAPTER").as_deref() == Ok("hw");
    println!("PROBE-ADAPTER-KIND requested={}", if hw { "hw" } else { "fallback(warp)" });
    match war3::render::pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: if hw {
            wgpu::PowerPreference::HighPerformance
        } else {
            wgpu::PowerPreference::None
        },
        force_fallback_adapter: !hw,
        compatible_surface: None,
        apply_limit_buckets: false,
    })) {
        Ok(adapter) => {
            let info = adapter.get_info();
            println!(
                "PROBE-ADAPTER name={:?} vendor={:?} device={:?} device_type={:?} backend={:?} driver={:?} driver_info={:?}",
                info.name, info.vendor, info.device, info.device_type, info.backend, info.driver, info.driver_info
            );
            let all = war3::render::pollster::block_on(instance.enumerate_adapters(wgpu::Backends::all()));
            for (i, a) in all.iter().enumerate() {
                let x = a.get_info();
                println!(
                    "PROBE-ENUM[{i}] name={:?} device_type={:?} backend={:?} driver={:?}",
                    x.name, x.device_type, x.backend, x.driver
                );
            }
            let (device, queue) = war3::render::pollster::block_on(
                adapter.request_device(&wgpu::DeviceDescriptor::default()),
            )
            .expect("request_device");
            Some((device, queue))
        }
        Err(e) => {
            eprintln!("SKIP_ENV: WARP adapter unavailable ({e:?})");
            None
        }
    }
}

fn make_target(device: &wgpu::Device, width: u32, height: u32) -> (wgpu::Texture, wgpu::Texture) {
    let extent = wgpu::Extent3d {
        width,
        height,
        depth_or_array_layers: 1,
    };
    let color = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("probe-color"),
        size: extent,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let depth = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("probe-depth"),
        size: extent,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth24Plus,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    (color, depth)
}

fn render_rgba(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    renderer: &Model3dRenderer,
    color: &wgpu::Texture,
    depth: &wgpu::Texture,
    width: u32,
    height: u32,
) -> Vec<u8> {
    let view = color.create_view(&wgpu::TextureViewDescriptor::default());
    let dview = depth.create_view(&wgpu::TextureViewDescriptor::default());
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("probe-enc"),
    });
    {
        let _pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("probe-clear"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: 0.0,
                        g: 0.0,
                        b: 1.0,
                        a: 1.0,
                    }),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
    }
    renderer.render(&mut encoder, &view, &dview);
    let padded = (width * 4).next_multiple_of(256);
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("probe-readback"),
        size: u64::from(padded * height),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: color,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &readback,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded),
                rows_per_image: None,
            },
        },
        wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
    );
    queue.submit(Some(encoder.finish()));
    let slice = readback.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    device
        .poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: None,
        })
        .expect("poll");
    let mapped = slice.get_mapped_range().expect("map");
    let mut out = Vec::with_capacity((width * height * 4) as usize);
    for y in 0..height as usize {
        let row = &mapped[y * padded as usize..y * padded as usize + (width * 4) as usize];
        out.extend_from_slice(row);
    }
    drop(mapped);
    readback.unmap();
    out
}

fn open_corpus_archives() -> Option<Vec<Archive>> {
    let dir = Path::new(INSTALL);
    if !dir.join("War3Patch.mpq").exists() {
        println!("SKIP probe: corpus absent ({INSTALL})");
        return None;
    }
    let mut arcs = Vec::new();
    for name in MPQ_ORDER {
        let p = dir.join(name);
        if p.exists() {
            arcs.push(Archive::open(&p).unwrap_or_else(|e| panic!("open {name}: {e:?}")));
        }
    }
    Some(arcs)
}

fn read_mpq_chain(arcs: &mut [Archive], crypt: &CryptTable, inner: &str) -> Vec<u8> {
    for arc in arcs.iter_mut() {
        if let Ok(raw) = arc.read_file(crypt, inner.as_bytes()) {
            return raw;
        }
    }
    panic!("corpus chain missing: {inner}");
}

struct EnvGuard {
    key: &'static str,
    prev: Option<String>,
}

impl EnvGuard {
    fn set(key: &'static str, val: &str) -> Self {
        let prev = std::env::var(key).ok();
        std::env::set_var(key, val);
        Self { key, prev }
    }
}

impl Drop for EnvGuard {
    fn drop(&mut self) {
        match &self.prev {
            Some(v) => std::env::set_var(self.key, v),
            None => std::env::remove_var(self.key),
        }
    }
}

fn bbox(mask: &[bool], w: u32) -> (usize, i64, i64, i64, i64) {
    let mut n = 0usize;
    let (mut x0, mut x1, mut y0, mut y1) = (i64::MAX, i64::MIN, i64::MAX, i64::MIN);
    for (i, &on) in mask.iter().enumerate() {
        if on {
            n += 1;
            let (x, y) = ((i as u32 % w) as i64, (i as u32 / w) as i64);
            x0 = x0.min(x);
            x1 = x1.max(x);
            y0 = y0.min(y);
            y1 = y1.max(y);
        }
    }
    (n, x0, x1, y0, y1)
}

fn fmt_bbox(b: (usize, i64, i64, i64, i64)) -> String {
    if b.0 == 0 {
        format!("n=0 bbox=none")
    } else {
        format!("n={} bbox=x[{},{}] y[{},{}]", b.0, b.1, b.2, b.3, b.4)
    }
}

fn border_stats(tex: &TexturePayload) -> String {
    let (w, h) = (tex.width as usize, tex.height as usize);
    let a = |x: usize, y: usize| tex.rgba[(y * w + x) * 4 + 3] as u32;
    let stat = |name: &str, pts: &[(usize, usize)]| -> String {
        let mut mn = 255u32;
        let mut mx = 0u32;
        let mut sum = 0u64;
        let mut zero = 0usize;
        let mut le4 = 0usize;
        let mut full = 0usize;
        for &(x, y) in pts {
            let v = a(x, y);
            mn = mn.min(v);
            mx = mx.max(v);
            sum += u64::from(v);
            if v == 0 {
                zero += 1;
            }
            if v <= 4 {
                le4 += 1;
            }
            if v == 255 {
                full += 1;
            }
        }
        format!(
            "{name}: len={} alpha min={mn} max={mx} mean={:.2} zero={zero} le4={le4} full255={full}"
            ,
            pts.len(),
            sum as f64 / pts.len() as f64
        )
    };
    let top: Vec<_> = (0..w).map(|x| (x, 0)).collect();
    let bot: Vec<_> = (0..w).map(|x| (x, h - 1)).collect();
    let left: Vec<_> = (0..h).map(|y| (0, y)).collect();
    let right: Vec<_> = (0..h).map(|y| (w - 1, y)).collect();
    format!(
        "{} | {} | {} | {}",
        stat("top(v=0)", &top),
        stat("bottom(v=1)", &bot),
        stat("left(u=0)", &left),
        stat("right(u=1)", &right)
    )
}

#[test]
fn warp_bisect_probe() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let Some(mut arcs) = open_corpus_archives() else {
        return;
    };
    let crypt = CryptTable::new();
    let raw = read_mpq_chain(&mut arcs, &crypt, RIGHT);
    println!(
        "PROBE-MDX path={RIGHT} bytes={} fnv1a64={:016x}",
        raw.len(),
        raw.iter().fold(0xcbf29ce484222325u64, |h, &b| (h ^ u64::from(b)).wrapping_mul(0x100000001b3))
    );
    let model = war3::model::parse(&raw).expect("parse TopRightPanel-Expansion.mdx");

    // Q2: TEXS table.
    println!("PROBE-TEXS count={}", model.textures.len());
    for (i, t) in model.textures.iter().enumerate() {
        println!(
            "PROBE-TEXS[{i:02}] replaceable={} flags=0x{:x} flags&3={} path={}",
            t.replaceable, t.flags, t.flags & 3, t.path
        );
    }

    let mesh0 = ModelMesh::build_menu(&model);
    println!("PROBE-MESH parts={} texture_paths={}", mesh0.parts.len(), mesh0.texture_paths.len());
    for (si, p) in mesh0.texture_paths.iter().enumerate() {
        println!("PROBE-SLOT[{si}] {p}");
    }
    for part in 0..14usize {
        let gs = &model.geosets[mesh0.part_geoset[part] as usize];
        let layer = model
            .materials
            .get(gs.material_index() as usize)
            .and_then(|m| m.layers.first());
        let tex_id = layer.map(|l| l.texture_id);
        let (umin, umax, vmin, vmax) = {
            let (lo, hi) = mesh0.part_vertex_range[part];
            let mut u0 = f32::MAX;
            let mut u1 = f32::MIN;
            let mut v0 = f32::MAX;
            let mut v1 = f32::MIN;
            for v in &mesh0.vertices[lo..hi] {
                u0 = u0.min(v[3]);
                u1 = u1.max(v[3]);
                v0 = v0.min(v[4]);
                v1 = v1.max(v[4]);
            }
            (u0, u1, v0, v1)
        };
        let tex_flags = tex_id
            .and_then(|id| model.textures.get(id as usize))
            .map(|t| (t.flags, t.flags & 3));
        println!(
            "PROBE-PART #{part:02} geoset={} mat={} tex_id={:?} tex(flags,flags&3)={:?} slot={:?} filter={} blend={} uvset={:?} verts={} idx={} uv=u[{umin:.6},{umax:.6}] v[{vmin:.6},{vmax:.6}]",
            mesh0.part_geoset[part],
            gs.material_index(),
            tex_id,
            tex_flags,
            mesh0.parts[part].texture_slot,
            mesh0.parts[part].filter_mode,
            mesh0.parts[part].menu_material.blend_mode,
            layer.map(|l| l.uv_set_id()).map(|v| v.to_string()),
            mesh0.part_vertex_range[part].1 - mesh0.part_vertex_range[part].0,
            mesh0.parts[part].index_range.1 - mesh0.parts[part].index_range.0,
        );
    }

    let (w, h) = (800u32, 600u32);
    let (color, depth) = make_target(&device, w, h);

    // masks[variant][spec]
    let mut masks: Vec<Vec<Vec<bool>>> = Vec::new();
    let mut rgba_samples: Vec<Vec<Vec<u8>>> = Vec::new();
    for (vi, vname) in VARIANTS.iter().enumerate() {
        let mut m = model.clone();
        for t in m.textures.iter_mut() {
            match vi {
                1 => t.flags |= 3,
                2 => t.flags &= !3,
                _ => {}
            }
        }
        let mesh = ModelMesh::build_menu(&m);
        let textures: Vec<TexturePayload> = mesh
            .texture_paths
            .iter()
            .map(|p| {
                let blp = read_mpq_chain(&mut arcs, &crypt, p);
                let surface =
                    decode_blp_bytes(&blp, 0).unwrap_or_else(|e| panic!("BLP {p}: {e:?}"));
                let rgba = rgba8_payload(&surface.pixels, 0)
                    .unwrap_or_else(|e| panic!("rgba8_payload {p}: {e:?}"));
                TexturePayload {
                    width: surface.width,
                    height: surface.height,
                    rgba,
                }
            })
            .collect();
        // Q4 on the first variant only (textures do not depend on flags).
        if vi == 0 {
            for (si, t) in textures.iter().enumerate() {
                println!(
                    "PROBE-TEX slot={si} {}x{} | {}",
                    t.width, t.height, border_stats(t)
                );
            }
        }
        let sk = Skeleton::build(&m);
        let vn = resolve_vertex_nodes(&m, &sk).expect("resolve vertex nodes");
        let cam = SceneCamera {
            eye: [0.0, 0.0, 499.0],
            at: [0.0, 0.0, 0.0],
            fov: 0.54,
            near: 1.0,
            far: 500.0,
        };
        let mut r = Model3dRenderer::with_menu_skeleton(
            &device,
            &queue,
            wgpu::TextureFormat::Rgba8Unorm,
            &mesh,
            &cam,
            &textures,
            Some(sk),
            vn,
        );
        let ortho = ndc_z_unit_range(&ortho_e0233(0.0, 0.8, 0.0, 0.6, 500.0, -500.0));
        r.set_view_proj(&ortho, 1.0, 2.0);
        r.set_active_sequence(SEQ_STAND);
        r.render_animated_in_sequence(1000, &[]);
        let mut vm = Vec::new();
        let mut vr = Vec::new();
        for spec in SPECS {
            let _g = EnvGuard::set("WAR3_EXP_PART_TR", &spec.to_string());
            let rgba = render_rgba(&device, &queue, &r, &color, &depth, w, h);
            let mask: Vec<bool> = rgba.chunks_exact(4).map(|px| px != CLEAR).collect();
            println!(
                "PROBE-VAR variant={vname} spec={spec} {}",
                fmt_bbox(bbox(&mask, w))
            );
            vm.push(mask);
            vr.push(rgba);
        }
        masks.push(vm);
        rgba_samples.push(vr);
        if vi == 0 {
            // Q5: render `asis` a second time; compare masks.
            let mut same = true;
            for (si, spec) in SPECS.iter().enumerate() {
                let _g = EnvGuard::set("WAR3_EXP_PART_TR", &spec.to_string());
                let rgba = render_rgba(&device, &queue, &r, &color, &depth, w, h);
                let mask: Vec<bool> = rgba.chunks_exact(4).map(|px| px != CLEAR).collect();
                let bytes_same = rgba == rgba_samples[0][si];
                if mask != masks[0][si] || !bytes_same {
                    same = false;
                }
                println!(
                    "PROBE-REPEAT asis pass2 spec={spec} mask_same={} bytes_same={}",
                    mask == masks[0][si],
                    bytes_same
                );
            }
            println!("PROBE-REPEAT asis all-identical={same}");
        }
    }

    // Q3: symmetric differences rep (index 1) vs asis (index 0).
    for (si, spec) in SPECS.iter().enumerate() {
        let rep = &masks[1][si];
        let asis = &masks[0][si];
        let mut only_rep = vec![false; rep.len()];
        let mut only_asis = vec![false; asis.len()];
        let mut both = 0usize;
        for i in 0..rep.len() {
            match (rep[i], asis[i]) {
                (true, true) => both += 1,
                (true, false) => only_rep[i] = true,
                (false, true) => only_asis[i] = true,
                _ => {}
            }
        }
        let mut rows: HashSet<i64> = HashSet::new();
        let mut cols: HashSet<i64> = HashSet::new();
        for (i, &on) in only_rep.iter().enumerate() {
            if on {
                rows.insert((i as u32 / w) as i64);
                cols.insert((i as u32 % w) as i64);
            }
        }
        let mut rows2: HashSet<i64> = HashSet::new();
        let mut cols2: HashSet<i64> = HashSet::new();
        for (i, &on) in only_asis.iter().enumerate() {
            if on {
                rows2.insert((i as u32 / w) as i64);
                cols2.insert((i as u32 % w) as i64);
            }
        }
        println!(
            "PROBE-DIFF spec={spec} both={both} | only_rep(REPEAT nonclear, asis clear) {} distinct_rows={} distinct_cols={} | only_asis(asis nonclear, rep clear) {} distinct_rows={} distinct_cols={}",
            fmt_bbox(bbox(&only_rep, w)),
            rows.len(),
            cols.len(),
            fmt_bbox(bbox(&only_asis, w)),
            rows2.len(),
            cols2.len()
        );
        let mut shown = 0;
        for (i, &on) in only_rep.iter().enumerate() {
            if on && shown < 6 {
                let (x, y) = ((i as u32 % w) as i64, (i as u32 / w) as i64);
                println!(
                    "  PROBE-DIFF-PIX only_rep ({x},{y}) rep={:?} asis={:?}",
                    &rgba_samples[1][si][i * 4..i * 4 + 4],
                    &rgba_samples[0][si][i * 4..i * 4 + 4]
                );
                shown += 1;
            }
        }
        let mut shown = 0;
        for (i, &on) in only_asis.iter().enumerate() {
            if on && shown < 6 {
                let (x, y) = ((i as u32 % w) as i64, (i as u32 / w) as i64);
                println!(
                    "  PROBE-DIFF-PIX only_asis ({x},{y}) rep={:?} asis={:?}",
                    &rgba_samples[1][si][i * 4..i * 4 + 4],
                    &rgba_samples[0][si][i * 4..i * 4 + 4]
                );
                shown += 1;
            }
        }
        // Byte-level diffs (any RGBA byte differs), independent of the nonclear mask.
        let byte_diff = |a: &Vec<u8>, b: &Vec<u8>| -> (usize, i64, i64, i64, i64, usize, usize, u32) {
            let mut n = 0usize;
            let (mut x0, mut x1, mut y0, mut y1) = (i64::MAX, i64::MIN, i64::MAX, i64::MIN);
            let (mut rows, mut cols): (HashSet<i64>, HashSet<i64>) = (HashSet::new(), HashSet::new());
            let mut maxd = 0u32;
            for i in 0..(a.len() / 4) {
                let pa = &a[i * 4..i * 4 + 4];
                let pb = &b[i * 4..i * 4 + 4];
                if pa != pb {
                    n += 1;
                    let (x, y) = ((i as u32 % w) as i64, (i as u32 / w) as i64);
                    x0 = x0.min(x);
                    x1 = x1.max(x);
                    y0 = y0.min(y);
                    y1 = y1.max(y);
                    rows.insert(y);
                    cols.insert(x);
                    for k in 0..4 {
                        maxd = maxd.max(pa[k].abs_diff(pb[k]) as u32);
                    }
                }
            }
            (n, x0, x1, y0, y1, rows.len(), cols.len(), maxd)
        };
        let (n1, x0, x1, y0, y1, r1, c1, d1) = byte_diff(&rgba_samples[1][si], &rgba_samples[0][si]);
        println!(
            "PROBE-BYTEDIFF spec={spec} rep-vs-asis differing_pixels={n1} bbox=x[{x0},{x1}] y[{y0},{y1}] distinct_rows={r1} distinct_cols={c1} max_channel_delta={d1}"
        );
        let (n2, x0, x1, y0, y1, r2, c2, d2) = byte_diff(&rgba_samples[2][si], &rgba_samples[0][si]);
        println!(
            "PROBE-BYTEDIFF spec={spec} clamp-vs-asis differing_pixels={n2} bbox=x[{x0},{x1}] y[{y0},{y1}] distinct_rows={r2} distinct_cols={c2} max_channel_delta={d2}"
        );
        let rows_sorted: Vec<i64> = {
            let mut v: Vec<i64> = Vec::new();
            for i in 0..(rgba_samples[1][si].len() / 4) {
                if rgba_samples[1][si][i * 4..i * 4 + 4] != rgba_samples[0][si][i * 4..i * 4 + 4] {
                    let y = (i as u32 / w) as i64;
                    if !v.contains(&y) {
                        v.push(y);
                    }
                }
            }
            v.sort();
            v
        };
        for &y in rows_sorted.iter().take(12) {
            let mut cnt = 0usize;
            let mut xmin = i64::MAX;
            let mut xmax = i64::MIN;
            for i in 0..(rgba_samples[1][si].len() / 4) {
                if rgba_samples[1][si][i * 4..i * 4 + 4] != rgba_samples[0][si][i * 4..i * 4 + 4]
                    && (i as u32 / w) as i64 == y
                {
                    cnt += 1;
                    let x = (i as u32 % w) as i64;
                    xmin = xmin.min(x);
                    xmax = xmax.max(x);
                }
            }
            println!("  PROBE-BYTEDIFF-ROW spec={spec} y={y} differing_pixels={cnt} x[{xmin},{xmax}]");
        }
        // rep vs clamp for reference.
        let clamp = &masks[2][si];
        let mut diff_rc = 0usize;
        for i in 0..clamp.len() {
            if clamp[i] != rep[i] {
                diff_rc += 1;
            }
        }
        let mut diff_ac = 0usize;
        for i in 0..clamp.len() {
            if clamp[i] != asis[i] {
                diff_ac += 1;
            }
        }
        println!(
            "PROBE-DIFF2 spec={spec} rep-vs-clamp differing_pixels={diff_rc} asis-vs-clamp differing_pixels={diff_ac}"
        );
    }
}
```

