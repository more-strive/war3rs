# SPLAT-STRIP-W3 世界渲染线纯消费写码窗任务记录（2026-12-10，台账 w44 第62轮）

## 目标

消费 E-0313 增补（SPLAT-STRIP-EV3，第61轮 `1e0350da` 刚落库）契约增量 E13h–E13l 可落码面（§H 表五行全量）；产品现状＝`render/lightning_strip.rs` 第 60 轮面（StripIdentityBasis/GATE_FILL_BLOCKS/StripEndpointPair 3D/matrix_point_xform）之上补差；E13k/E13l 载体＝`world_runtime/fx_env/lightning.rs` 注记面。零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读。

## 对账结论

- 开工基线：main `1e0350da`；`War3.exe` `487622dfee2d…5e0f2`／`Game.dll` `e04d1716603c…d0c3a` certutil 实跑一致（testdata/WarcraftIIIFrozenThrone）。
- 查库命中即引＝EV3 §A–§H 全文＋摘要 `evidence/summaries/e0313p-splatstrip-ev3-static.txt`（70/70，LF sha256 `a1ad9e20a67c9a18a50d024e8fee7f125c3d498c53b5923dca44432df5728e9a`，CR=0 实测）＋EV2 摘要（52/52 `40a0126a…54ace`）＋e0313n/m 在档谱；零重复取证。
- E13h–E13l 未被消费确认：全库 grep `SLOT_ROLES|E13h|E13i|E13j|E13k|E13l|NOISE_CONTAINER` 零 crates/ 命中（native_table/fx_env_natives 的 Get/SetLightningColor*＝E-0313 基面既有，非 EV3 面）。
- 台账号位：开工实读 `worldrender-parity-ledger.md` 末节＝第61轮（EV3），本窗顺延认领**第62轮**；班中无他窗落本台账。
- **字母配属对齐**：任务书五面编号（①E13h 六槽三角角色②E13i 清零站③E13j LightningColor④E13k sqrt⑤E13l 状态带 op）与档面 §H 契约表（E13h 六槽消费序/E13i sqrt 半宽基/E13j 状态带 op/E13k LightningColor/E13l 噪声容器）不一致——以**档面契约表为准**落码（E13h/E13i/E13j/E13k/E13l＝六槽消费序/sqrt 半宽基/状态带 op/LightningColor/噪声容器），任务书②③④⑤内容全部覆盖，仅字母映射不同。
- 消费现状核对＝lightning_strip.rs 无 EV3 锚、lightning.rs 无 E13k/E13l 锚 ⇒ 五契约全部未消费，本窗全量落。

## 证据契约（落码面 ↔ 摘要节）

| 契约 | 落码面 | 验收向量（摘要节） |
|---|---|---|
| E13h | `SLOT_ROLES` 六槽三角角色表＋SLOT3/4/5_ADDR＋三普查站表＋`SLOT_STATE_OPS` 十站命名表＋`FRONT_SEGMENT_STATIONS`＋slot3 拷贝链/`ST_SLOT3_M_PUSH`＋slot5 装配链锚八站＋`STRIP_BODY_CC_BOUNDARY`＝0x6f87b0fa（不接线） | §1 普查行/§1.2/§1.3/§3 站表 |
| E13i | `strip_quad_half_width`（f64 域精确 sqrt＋0.001f 守卫 jbe 含无序→退化支＋z=inv×0.0f 恒 0／退化支原始 dx,−dy z=0→×[rec+0x1c]）＋常量带七锚＋`STRIP_SQRT_STATION`＝0x6f87ad13（seq7） | §4.1 普查行/§4.2 转录/[pin] |
| E13j | `DEVICE_VT_OP_SPECTRUM` 11 槽＋双计数器锚（3540 无计数器钉）＋直呼保存体三件＋通道缓存/脏队列/弹回体/容器尾插四锚＋`FN_DRAW_SUBMIT_WRAPPER`/`FN_TRIPLE_OP_WRAPPER`＋`TAIL_OP_SEQUENCE` 十站（GL 面归设备带不接线） | §5.1/§5.2＋doc §E |
| E13k | `lightning.rs` color 字段注记升级＋生命周期十站常量（alpha byte/全色/双 getter/双 setter） | §6.1/§6.2＋doc §F |
| E13l | `lightning.rs` blend_buffer 注记升级＋容器/门/清零站/释放器/TD/混合环常量块（行为零改动） | §2.1–§2.5＋doc §B |

## 实现范围

- `crates/war3/src/render/lightning_strip.rs`：头契约四段式更新（EV3 消费＋锚列表＋④ 缺席面改写）；E13h/E13i/E13j 新节（表/函数/常量）；`ABSENT_FACES` 7→8 按 EV3 §G 余额改写（sqrt 精度/站间 mov/槽消费序/[rec+0x38] 域名/[0x6fbf16b0] 清零站五面销案移出）。
- `crates/war3/src/world_runtime/fx_env/lightning.rs`：头部 E13k/E13l 注记行；E13k/E13l 锚常量块（16 件）；`color`/`width` 字段注记升级；`blend_buffer` 注记升级；`advance_record` ③ 注记精确化；每帧体 ③ 头注勘正句。**行为面零改动**（无逻辑语句变更）。
- 套件 `crates/war3/tests/render_splat_strip_e0313.rs`：头注/imports/SUM_P/section helper；summary 测试增 SUM_P 钉＋体界 CC 钉；absent_faces 改写；新增五测（E13h/E13i/E13j/E13k/E13l 各一）。

## 手抄公式机械对拍

E13i 半宽基向量＝python f32 每步舍入独立预推（期望不取自实现输出）：A1 dx=3,dy=4,w=2→half 位型 {3F99999A,BFCCCCCD,00000000}＋len 40A00000；A2 len==守卫位型 3A83126F（sqrt(f64) 回 f32 恒等→comiss 相等→jbe 退化）→half {3B03126F,80000000,00000000}（−0.0 xorps 符号保留）；A3 NaN dy→len NaN→comiss 无序（CF|ZF 全 1）→jbe 退化→half[0]=40C00000（原始 dx×w，非归一化 NaN）＋half[2]=0（退化支 z 存值）。jbe 的 CF|ZF 无序语义以 A3 位型钉死（Rust 侧 `len > 0.001` 对 NaN 为 false＝同退化支）。

E13h 除数门（afcc/afd9 la/test 0x44/jp）档面记法语句级（「无序(NaN)保原值/其余替换 1.0f」），逐 outcome 真值表未定谳＝**沿留不建模**（ABSENT_FACES 第 7 条；E13h 契约「不接线」）。

## 定向验证结果（隔离通道 `.local/run_test_temp.sh` 实际输出；全量未跑〔多窗口令 2026-12-05〕）

- `render_splat_strip_e0313`：**16→21/21**（`test result: ok. 21 passed; 0 failed`）。班中首跑 5 红如实记录并机械修正：①目标身份行前缀（摘要 §0 行无「目标 」二字）②§3 站表 call 站记短 hex（ab97 形）③§4.2 节标题含「0x6f87ad13 」同址撞线（改节切片）④vt+0x50/0x54/0x5c 派发行在 EV2 摘要非本窗摘要（改双源钉）⑤E13h 十站 op 语义串未逐字承载摘要 §3 碎片（idx0/「平移列累加（纹理平移阵）」两处——按摘要原句对齐产品串）。修正后复跑全绿。
- 同域回归：battle_fx_env_e0313 8/8＋b 8/8＋c 6/6＋d 12/12＋e 7/7＝41/41；world_entry_fxhost_e0231_e0313 27/27；world_entry_frame_host_gate_e0313 13/13；render_splat_e0300 16/16（全部 `test result: ok`）。
- `evidence_index_format` 6/6（EVIDENCE.md 本窗单行手术仍守门）。
- `cargo check -p war3 --features render --lib` EXIT=0（30 告警全数 HEAD 既有）。
- rustfmt：触及三件幂等（--check rc 0）；**行尾守恒**＝lightning_strip.rs/套件纯 LF（rustfmt 后仍 LF）、lightning.rs 纯 CRLF 787 行守恒（rustfmt 翻 LF 已按 war3rs-wstage-eol-guard 配方复原 CRLF 后复跑全绿）。

## 文档面

- `docs/evidence/e0313.md`：消费注记十九（LF 纯增量 +8 行；含索引行迁移照录载体）。
- `docs/EVIDENCE.md`：E-0313 行开发列单行手术（迁「注记十七」段照录腾预算＋加「SPLAT-STRIP-W3 E13h–E13l 消费·注记十九（12-10）」；格 80/100、段 38/39≤45；CR 395/395 守恒）。
- `docs/TRACKS.md`：台账渲染行 60→62 单行手术（CR 78/78 守恒）。
- `docs/tracks/tr-render.md`：前沿行两处锚定替换（第62轮 W3 转前沿、第61轮 EV3 转前序＋尾句〔已由第62轮 SPLAT-STRIP-W3 消费〕；纯 LF 守恒）。
- `.zcode/plans/worldrender-parity-ledger.md`：第62轮节 append（纯 CRLF 1530→1537 行）。

## 勘正候选登记（归属窗，不在本窗文件域）

1. EV3 §D「E8 全库普查 **150 站**」vs 摘要 §4.1 机械计数「**173 站**」（probe 运行期 `%d` 输出）——档面转录笔误候选；本窗套件以摘要机械值为准钉死。
2. EV3 §A 除数门记法「无序(NaN)保原值/**其余**替换 1.0f」——ucomiss/la/test 0x44/jp 单支的逐 outcome 归属未逐位定谳（大于 0 时保原值还是替换未在档面语句级区分）＝产品不建模。

## 缺席面（EV3 §G 沿留续载；ABSENT_FACES 八条）

回调 esi 目标实现体＋resolver 16 宿主业务域；设备带 vt 槽体内部（GL 面 E-0254）；FUN_6f0e53e0 待提交队列每帧冲刷体；FUN_6f87a410 噪声填充体逐指令；[rec+0x1c] 宽度域写方；slot5 顶点装配 0x6f87ada8 以远（体尾段 ae7b..af13 加/减两支）＋叶体 4+1 调用点数值向量面；除数门逐比较真值表；驱动宿主运行期接线＋GL 提交面汇合点。

## 文件域与隔离声明

本窗触及＝`crates/war3/src/render/lightning_strip.rs`＋`crates/war3/src/world_runtime/fx_env/lightning.rs`＋`crates/war3/tests/render_splat_strip_e0313.rs`＋`docs/evidence/e0313.md`＋`docs/EVIDENCE.md`（单行）＋`docs/TRACKS.md`（单行）＋`docs/tracks/tr-render.md`（前沿行）＋`.zcode/plans/worldrender-parity-ledger.md`（append）＋本任务记录。零触碰 menuflow 系（CHATFOCUS 刚收班、menu-lobby-textx 外部窗在途）、零 world_runtime/tick/ai 系（ai 系他窗在途 M 零触碰）、零 font 系、零 evidence/ 证据档、零 dist/.local 出包面（fmt 探针临时件已删）、零 menu_resolution_*、零两份 loadchain-accept 任务记录。零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 worktree。
