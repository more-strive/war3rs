# SPLAT-STRIP-W2 世界渲染线纯消费写码窗任务记录（2026-12-10）

## 目标

消费 E-0313 增补（SPLAT-STRIP-EV2，第 59 轮取证窗 `e0b0e80a`）刚落库契约增量 E13e/E13f/E13g 三件，范围三面：
①迷宫填充器门序落码（六槽惰性恒等填充门：门旗值站 1 读 6 回写勘正＋位 0 块 movups×3 填恒等 48B＋or 置位回写＝「填一次永跳」，替换骨架的门占位）；
②z 写回勘正落码（SPLAT-STRIP-W「x,y 写回＋z 不动」建模勘正＝resolver 契约升两 3D 端点全 6 浮点含 z＋出参预置＋写回记录基五站）；
③数学原语落码（FUN_6f1aa530 矩阵×点含平移／FUN_6f1ab2d0 平移列累加＝T(v)·M 增量式，体级逐指令序转录按需接入条带变换面）。
台账＝世界渲染 w44 第 60 轮（开工末节实读第 59 轮 SPLAT-STRIP-EV2 已落库，顺延认领；提交前重读末节核定＝60 空位维持）。

## 对账结论

- 基准身份动前核对：`testdata/WarcraftIIIFrozenThrone/War3.exe` sha256 `487622df…5e0f2`／`Game.dll` sha256 `e04d1716…0c3a` certutil 实跑一致。
- 查库命中即引（零重复取证、零 REA job）：`docs/evidence/e0313.md` 增补（SPLAT-STRIP-EV2）§A–§H（§A 门序 334B 全转录／§B z 写回两条＋分派协议／§C 叶体双体／§D 基区值＋BSS＋wrapper 谱＋setter 谱／§E resolver 柄壳族／§F GL 对合／§G 未决七项／§H 契约增量表）；摘要 `evidence/summaries/e0313o-splatstrip-ev2-static.txt`（52/52，LF sha256 `40a0126a…54ace`）＋`e0313n-fhstrip-ev-static.txt`（71/71，`8b13b2c8…79a4d`）＋`e0313m-fhres-ev-static.txt`（102/102，`ff48de48…`）；REA job 原始输出 `evidence/raw/out-20261210123147-vtxleaf-pvpk.json`（ev_3a23c002… 叶体 asm 通道）；交叉锚 E-0295 事实⑭/㉑、E-0254、E-0265/E-0235/E-0302、e0300 增补十七（BSS 先例）。
- E13e/f/g 消费状态核＝未消费（lightning_strip.rs 现骨架无门序/z 写回/数学原语实现面；GATE_READER_STATIONS 旧「七读站」读法在档待勘正消费）。
- 产品差距面＝消费清单：门读站观测量占位（无极性无填充）／resolver 只产 x,y 对（z 缺席建模）／叶体「体未 dump」缺席行／恒等基区值缺席行／E-0295 读体「恒等行常量」未落数据面。
- 台账认领：开工 HEAD=`e0b0e80a`；班中 `80fed62d`（MENU-ORDER-W R172）＋`d0e0548f`（号位更正刀）先落均不触本窗文件面；共享档 blob 自新 HEAD=`d0e0548f` 字节构造。

## 证据契约（§H 表三行 → 产品承载）

| 契约 | 产品承载 |
|---|---|
| E13e | `StripIdentityBasis`（门旗＋六槽各 12 f32，缺省全零＝BSS 零页同形）＋`GATE_FILL_BLOCKS` 六块静态结构（EV2 §1.5 机械转录）＋`GATE_VALUE_STATIONS`（值站 7＝读恰 1＋回写 6 勘正；旧 GATE_READER_STATIONS 正名）＋submit_strips 门序（每记录体读门旗→位 0 块填恒等＋or 置位回写；journal 增 `GateFill`）＋`StripEndpointPair` 升 6 浮点（出参预置＝记录现值先入出参缓冲〔装填站 0x6f87a9f2/a9fc/aa11/aa03 面〕＋写回记录基五站 {0x0,0x8,0xc,0x14,0x48}＝两 movq＋z 两 mov 0x6f87aa33/aa3f）＋OUT_BUF_OFFSETS/RECORD_WRITEBACK_OFFSETS/ST_WRITEBACK_START_Z/END_Z/ST_Z_BUFFER_LOAD_START/END/ST_MAZE_TAIL_BASE_A_LOAD 锚 |
| E13f | `matrix_point_xform(v,m)`＝FUN_6f1aa530（out[i]=Σ_j m[j·3+i]·v[j]+m[9+i]；累加序照抄体转录 j1 先＝((m[3+i]·v1+m[i]·v0)+m[6+i]·v2)+m[9+i]；返回值承载 EAX=out）＋`translate_column_accum(m,v)`＝FUN_6f1ab2d0（M[9+i]+=Σ…同形序；基九元零触碰）；条带体站谱对合 4+1（seq5/6/8/9＋seq10）；调用点操作数未定谳＝不接线 |
| E13g | IDENT_ROW_CONST（0x6f95ac20 字节钉 0000803f…＝{1,0,0,0}；填充平铺 [1,0,0,0]×3＝3×4 列主序恒等）＋DEVICE_VT_SLOTS（0x50/0x54/0x58/0x5c）＋setter 域谱三锚（FN_SETTER_ASL_18=0x6f87b1b0 [rec+0x18] 自带置脏／FN_SETTER_38_REC=0x6f87b1d0／FN_SETTER_38_INDEXED=0x6f87b1e0）＋FN_RESOLVER_SHELL/FN_SISTER_SHELL＋DATA_RAW_TAIL_VA（0x6fbb8000）＋lightning.rs start/end/avg_seg_len/dirty 注记升级（+0x18 AvgSegLen 域偏移补钉对合；+0x38 域名未定谳不建模） |

## 实现范围

- `crates/war3/src/render/lightning_strip.rs`（442 行差量）：头契约重写（EV2 四段式）＋E13e/E13f/E13g 全承载＋ABSENT_FACES 余额七项（EV2 §G；六定谳面销案）。
- `crates/war3/src/world_runtime/fx_env/lightning.rs`（17 行差量）：四字段注记升级，零行为改动。
- `crates/war3/tests/render_splat_strip_e0313.rs`（581 行差量）：13→16 测试（摘要身份＋e0313o 钉／门序 §1.2 机械解析全字段＋值站分类勘正＋门序行为〔首体六填/次体零填/填一次永跳/部分预置 0x21/槽值恒等平铺〕／z 契约〔出参预置断言/六浮点写回/跳过支缺席支含 z 零触碰〕／E13f 向量 A1/A2/A3/B1/B2/B3／E13g 锚／缺席面销案断言）。
- 手抄公式机械对拍实例：A3 顺序敏感向量（位型 `41433333/415cccd/41766666`＝asm 序 python f32 每步舍入独立预推，期望值不取自实现输出）逮出初版 `m[3*i+3]` 下标笔误（i=2 越界 index 12；正确通式 m[j·3+i]→j=1 项 m[3+i]、j=2 项 m[6+i]）当场修正——w44 手抄对拍教训同型复用。
- 零 bin/game_client 接线（驱动宿主 wf 走查体 vt 槽 12 op0x14 面归驱动窗）；零 crates 其他文件触碰；重复点欠账登记＝FUN_6f1ab2d0 双域模型（minimap E-0333 语义级 vs 本窗体级）收敛评估归归属窗。

## 定向验证（实际输出与退出码；全量未跑〔多窗口令 2026-12-05〕）

- `render_splat_strip_e0313`：**16 passed; 0 failed**（`.local/run_test_temp.sh` 隔离执行通道；过程红如实记录＝首跑 11/5〔读站恰 1 断言找错行/分派协议句在详情档/「体未 dump」销案清单过宽/填充计数断言方向逆序/m[3i+3] 越界〕＋二跑 15/1〔五站完备句在详情档〕＋三跑 15/1〔BSS 原句在详情档〕→修后 16/16）。
- 同域回归：`battle_fx_env_e0313` 8/8＋`_b` 8/8＋`_c` 6/6＋`_d` 12/12＋`_e` 7/7（系计 41/41）＋`render_splat_e0300` 16/16＋`render_terrain_texture_e0212` 5/5——均 `test result: ok` exit 0。
- `evidence_index_format`：6 passed; 0 failed（增补 token 改写前后各实跑一轮）。
- `cargo check -p war3 --features render --lib`：EXIT=0（Finished dev profile；30 个既有 warning 零 error）；测试目标 `cargo check -p war3 --test render_splat_strip_e0313 --features render` 零 error。
- rustfmt：触及两件（lightning_strip.rs／套件）--check 幂等绿；行尾守恒＝lightning_strip.rs/套件纯 LF（937/1212 行）、lightning.rs 纯 CRLF（713 行）守恒、e0313.md 纯 LF（1448 行）、tr-render.md 纯 LF、台账纯 CRLF（1524 行）、TRACKS/EVIDENCE blob 纯 CRLF。

## 缺席登记面（不建模不猜测；EV2 §G 余额七项续号）

①缺席⑤ sqrt 精度路径（IAT 触点在档）＝沿留；②站间 mov 级状态装载角色（ab93/ab9d/abca/b008 imm32 站地址归类在档、op 逐站命名沿留）＋恒等基槽消费序映射（174c/17ac 非迷宫域零读站＝§G7）；③状态带 callee op 语义（一跳分类在档；叶体已转录但 4+1 调用点操作数未定谳＝不接线）；④回调 esi 目标实现体（resolver 变换业务真身体未 dump）＋resolver 16 宿主业务域＝resolver 显式注入口径非引擎复刻；⑤[rec+0x38] 域业务名（双 setter 谱在档）＋[0x6fbf16b0] 清零站宿主角色；⑥GL 提交面汇合点（归设备带 E-0254，对合链在档不越证）；⑦驱动宿主运行期接线（bin/game_client 零触碰沿留）。

## 账目

e0313.md 消费注记十八＋索引行续迁两项（开发列迁「落码待验（E1–E6…）」「FHRES-W E9c–E10b…」两段原文照录）；EVIDENCE.md E-0313 行两 token（index-row 基提交绑定 `d0e0548f`；开发列格 73/100〔段 34/38≤45〕、增补列格 148/160〔段≤50〕）；TRACKS.md 台账末节渲染行 58→60（BLOBFILE 自 HEAD 构造，纯 CRLF CR 78/78）；tr-render.md 前沿行字节段锚定替换（第 60 轮转前沿、第 59 轮转前序）；台账第 60 轮节（纯 CRLF append）；本任务记录。工作树他窗在途件（e0338.md/tr-glue.md/menu-parity-ledger.md M、loadchain-accept×2/loadchain-ev3/menu-lobby-textx untracked）零触碰零卷入。零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读/OCR、零 worktree。
