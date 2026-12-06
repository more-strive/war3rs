# SPLAT-W 任务记录（2026-12-06·世界渲染线纯消费写码窗）

## 目标

消费 `docs/evidence/e0300.md`「增补（SPLAT-EV）」A（建站）／B（索引分配体）／C（顶点填充）／F（绘制流钉与勘误候选①②）／G（常量色）各节及验收向量 `evidence/summaries/splat-ev-{emu,static}.txt`（emu 17 检 V2a…V11；static 84 检 S1–S18）落码四件：回退绘制两处勘误改正、槽记录与建站契约、索引分配体、顶点填充核。走查器／逐顶点色／分派器 17 臂／帧层 21 站／影尺寸源等＝SPLAT-W2（登记不改）。

## 证据 ID 与依赖

- 查库复用（命中即引不重取）：E-0300 增补十（回退绘制／编排／类号表——被勘误的旧读法原文不改）／增补十一（0xa0 六类总表）／增补十二–十四（水体/岸波——本窗只读相邻）／**增补（SPLAT-EV）A–K**（本窗权威面）；E-0313 增补（SPLAT-EV）A/B（渲染侧字段布局与 setter 位映射）；E-0268 增补（分派器 17 臂——SPLAT-W2 面）；E-0264 增补 A–D（影尺寸源——SPLAT-W2 面）；E-0279 增补（队色纹理槽——TEAMCOLOR-W 面）。
- 本班新登：**零新 E-ID**（e0300.md 文末「消费注记十四（SPLAT-W）」；e0313.md 文末指针段）。
- 摘要 sha256（开工核对）：emu `75a714f6…407b`、static `4da56f5f…97a4`（SPLAT-EV 窗登记值，双跑同哈希在档）。

## 实现/取证范围

- **(a) 回退绘制两处勘误改正**（F/G 节；V6/V6b）：增补十 B 旧读法两处标反的采纳——①`FUN_6f0e35b0` 实参序 ECX=顶点数[obj+0x54]、EDX=位置指针[obj+0x58]（字段布局 {+0x54 数,+0x58 指} 族随之）；②色分支 `[obj+0x84]==[obj+0x54]`⇒逐顶点色 stride 4、否则 `FUN_6f7261d0` 单常量色 stride 0。发射序改 V6 位级序＝格式(0,3)→顶点流→绑定→绘制→结束。常量色核落 `constant_color` 子模块（`floor(q/255)`＝`q×0x80808081>>39`；edx=调用方链携带字节事实显式入参、不解释）。
- **(b) 槽记录与建站契约**（A 节；V7）：`FallbackRegistry::create_slot` 按 `FUN_6f713250(ecx=宿主; file,&size,&origin,&pos,imageType)` 重构——空槽 bit0==0 复用否则追加；flags 时序 2→装纹理（显式输入闭包承载 `FUN_6f73ca20`，败→bit0 未置返 None 槽立复用）→|1→索引体→位置 setter |8 ⇒ **0xb**（旧 flags=0x3 勘正）；`FallbackObject` 扩展渲染侧字段布局（e0313 增补 A 节 +0x30..+0x44 界框与 z 界、+0x50 起数组头）；位义表按 e0300 增补 D 节落 `SLOT_*` 常量。
- **(c) 索引/分配体**（B 节；V2a/V2b）：`index_body` 子模块——subdiv＝2−trunc(size×−0.0078125)（游戏侧 `image_splat::ImageRecord::calc_subdiv` 只读不改，同式复用 `cvttss2si_i32`）；三数组零填；u16 索引 n＝2((H−1)W+H)−2 行模式行首行尾各一退化点。
- **(d) 顶点填充核**（C 节；V3/V4/V5＋V8 z0 锚）：`vertex_fill` 子模块——世界 128 网格吸附、法线直拷、z 链（采样→水上 max→特殊格+20→恒高支跳前三支→imageType z 表十项）、槽界 +0x30..+0x44 写回、UV 式（网格吸附世界格线，u/v 可越 [0,1] 至多一格——越出采样语义不处理）。角记录与水层档位＝显式输入（探针 V3/V4/V5 合成表同式生成测试输入；高度采样替身口径＝角 +0，FUN_6f727a80 真体未消费）。
- **槽界命名勘误（本窗定谳，C 节原文不改）**：+0x38＝zmin（初 +inf）、+0x44＝zmax（初 −inf）——C 节「+0x38 zmax／+0x44 zmin」与 V3 数据互换（+0x38=−93＝顶点 z 最小、+0x44=83＝最大；AABB 读 +0x30..+0x3c 亦为 min/max 角结构）。

## 文件面

- `crates/war3/src/render/terrain_cliff_fallback.rs`（模块头转录表/旗标常量/槽记录/create_slot/fallback_calls＋内嵌测试改锚）
- `crates/war3/src/render/terrain_cliff_fallback/{index_body,constant_color,vertex_fill}.rs`（新子模块；选型写档：**子模块目录制**）
- `crates/war3/src/render/terrain_cliff_device.rs`（仅 `VertexStream::fallback` 极性与文档一处——不在不碰清单，勘误①②落点）
- `crates/war3/tests/render_splat_w_e0300.rs`（新套件）；`tests/render_terrain_cliff_stategl.rs`／`tests/render_terrain_w13_e0300.rs`（既有套件按证据改锚，逐处注依据）
- 只读：`render/terrain_cliff_glstate.rs`（FallbackDraw 文档仍载旧读法——只读文件，勘误采纳以本档为准）、`world_runtime/fx_env/image_splat.rs`（游戏侧半边）。不碰：frame3d.rs、selection_circle/**、unit_shadow/**、team_colors/**、model3d/**、layer_anim.rs、world_runtime/**、script_runtime/**、bin/**、menuflow/**。

## 未决项（登记）

- 走查器 `FUN_6f7414b0`（D 节 V8 全式）与逐顶点色 `FUN_6f741330`（E 节 V9/V10）＝SPLAT-W2。
- 分派器 17 臂 case→(类,子模式) 与帧层 21 站发射序（e0268 增补 A/B）＝SPLAT-W2（frame3d.rs 本窗不动）。
- 影尺寸源／选圈脉冲与 ImageWalkableZOffset／Dotted 呈色／建站实参勘误（e0264 增补 A–D）＝SPLAT-W2。
- 队色纹理槽 `FUN_6f186f40` 参数向与材质表布局（e0279 增补 A–C）＝TEAMCOLOR-W。
- 沿留②–⑤（`FUN_6f714d10` 全体、纹理 wrap/clamp 装载侧＝UV 越出采样语义、类 4 建站深参、运行期实值）＝e0300 增补 J 节原样。
- 屏上接线（把生成出的顶点流真正发到屏上）待 SPLAT-W2 收班后另窗；H 节单槽站 `FUN_6f7373d0` 未接调用点。
- imageType≥10 z 表越界读邻数据域（e0313 增补 C）＝产品不取邻值，越界域沿留。

## 验证结果

- **定向 11 套件＝97 passed / 0 failed，EXIT=0**（隔离树＝git archive 4bd9b934＋本窗文件＋五账目 blob 置入、独立 CARGO_TARGET_DIR、testdata Junction 绝对路径；清新 target 全量重编译后单跑）：render_splat_w_e0300 **10/0**〔新套件；V2a/V2b 位级、V3 九顶点逐位 oracle＋槽界六值、V4 恒高 510.5、V5 水上九顶点 z、V8 z0 锚、V6 发射序/类号表镜像/stride 极性、V6b 0xff000080/0xff0000ff＋magic 微测四组、V7 建站字段/flags=0xb/复用/装载败、V11 克隆 ret/flags/tex/几何、S4/S5 位级与 token、SPLAT-W2 边界登记〕＋render_terrain_cliff_stategl 4/0＋render_terrain_w13_e0300 7/0〔改锚后〕＋render_terrain_cliff_shadow 16/0＋battle_upres_e0264 24/0＋selection_circle_e0264 2/0＋team_shadow_e0264 8/0＋battle_fx_env_e0313 8/0＋render_terrain_water_e0300 7/0＋render_w19_ribb_geoset_prefs 6/0＋evidence_index_format **5/0**〔五 blob 置入后隔离树实跑〕。
- `cargo check -p war3 --all-targets`（隔离树）＝CHECK-EXIT=0、0 error（check.log 1m13s Finished）。
- rustfmt 单文件全过（触及 8 个 .rs 逐一 --check 绿；stategl/w13 两文件 HEAD 非当前 rustfmt 形——整文件归一纯格式零语义，已在提交消息注明）。
- 过程事故如实：①首跑 6 处测试自身错（摘要解析器三处打印形不匹配〔`key=` 空格形／`(…)` 元组形／key 空串列表〕＋V7 尺寸位型自误读 96↔100＋V8 锚误用 heights 网格〔应为探针 v_walker 全 0 形〕）＋二跑 2 处（kv_hex 重写漏 `x` 例外致 `0xb`→0；V6 发射序断言未合并格式 A/B 对）——全部为测试侧错、产品码零改动，修正后复跑全绿；②多实例复跑曾互相竞写同一 test.log/target（taskkill 清场后清新 target 单跑定谳）；③一次 ad-hoc 复跑误 `cd` 隔离容器目录（cargo 上溯主仓）——读数作废＋污染隔离 target 工作区指纹（全依赖重编），主树零写入〔主树 lib 的 tooltip_frame.rs 编译错＝HUD-W3 窗在途件非本窗面〕。
- 全量未跑（多窗口令 2026-12-05）。

## 收班（提交后回填）

- 主提交 **42f6785e**（`feat(worldrender): SPLAT-W 纯消费写码落库…`，基 68fa0bbf〔提交前 HEAD 终核；班中 HEAD 五笔前移均纯文档零 crates/〕；本窗曾以 76415ab1 首提，**数十秒内守卫式 amend** 为 42f6785e——amend 原因＝提交消息里「定向 97 个套件 0/11」实参序笔误（应为「定向 11 个套件 97/0」，fill_msg 参序 bug；消息文字修正在案，内容零变、files changed 仍=14）。files changed=**14** 回读核对＝码/套件 7 件（fallback.rs 347±＋三新子模块＋device.rs 11±＋splat_w 新套件 859 行＋stategl/w13 改锚）＋任务记录＋五共享文档 blob（e0300 +15／e0313 +4／台账 +7／TRACKS 6±／EVIDENCE 2±），零卷入他窗在途件（HUD-W3 game_hud/**、INPUT-W2 game_input/**、BOOLEXPR-4 script_runtime/**、MENU-EV3 evidence 件全数未触碰）。
- 提交后盘面核：五共享文档 **disk raw == HEAD blob 全等（5/5）**——window_stage 自动对齐无 SKIP 残留；e0300（CRLF blob）盘面 CRLF 形、e0313/台账（LF blob）盘面 raw 形、TRACKS/EVIDENCE（混合形）raw 形；git status 我的文件面全部转净。
- evidence_index_format：隔离树（blob 置入）**5 passed / 0 failed**（本轮最终全量重编跑内；主目录直跑无效＝共享文档走 BLOBFILE，未跑）。
- 隔离树清理：testdata Junction 先摘、零重解析点核实后 rm；`.local/splat-w-20261206/` 中间件（blob/脚本/日志）随目录清理（数字全量入本记录）。
- 全量未跑（多窗口令 2026-12-05）；零 REA job；零 War3.exe 启动/attach；零新 E-ID。
