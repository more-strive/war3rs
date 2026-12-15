# 任务记录：TERRAIN-WATER-TABLE2-W（2026-12-16，audio 台账轮 48·消费落码窗）

## 目标
消费 audio 台账轮 46（AUDIO-WATER-SLK-EV，269194a9）沿留移交「消费接口」件＝按名解析与列位映射＋真拼径形＋缺省值语义＝`crates/war3/src/render/terrain_water_table.rs` 注记级对齐落码（零行为重写）；接手死窗 TERRAIN-WATER-TABLE-W（sess_76f1e814）留盘在途件收尾。

## 对账与撞号
- 开工 fetch HEAD=bf39126b（调度基点 5f1a331f 后班中 ANIMA-MATRIX-EV render R112／CALLEEBATCH-EV battle R401/R402 先落，与本窗文件面零交集）；台账末节（bf39126b HEAD blob）现读轮 46＝取号轮 47。
- 班中同台账 AUDIO-ALERT2-EV 先落 cb7dd144 占轮 47（其开工注记「TERRAIN-WATER-TABLE2-W 轮 47 名义在途＝落库前现读零撞号」＝本窗未落库窗口期被顶）＝按「先落库保号、后到让号」改号顺延取轮 48；三共享档 blob 重造自 cb7dd144 HEAD blob·显式 --base cb7dd144（e0134.md cb7dd144 未触碰＝bf39126b 基字节恒等核过）。

## 证据 ID 与依赖
- 消费：E-0134 增补 AUDIO-EV23（269194a9·定谳①表头 join／②真拼径真形／③可达性翻案／④帧语料／⑤值域全表＋勘误候选一）＋E-0300 增补二十二 §5（47 列旧 RoC 版被盖／「岸波资产名不在四档可达名集」收窄）＋E-0300 增补十一 D（FUN_6f743420 映射已落码面）。
- 机械钉源：`evidence/parsers/probe_e0134_waterslk_ev.py`（79/79 PASS·POS_MAP chk 49/49）＋`evidence/summaries/e0134-waterslk-audio-ev23.txt`（118 行）。
- 零 REA job 零新 raw 零新 E-ID（纯消费）；零 War3.exe 启动/attach、零运行期探针、零视觉判读。

## 死窗接手判定（死窗复活中途落库配方）
- 前身窗 sess_76f1e814：04:32 轮判死（未落库停滞）；开工 ReadSession 无会话产出（卸出态）＝零复活撞车。
- 盘面在途两件逐块复核：①`terrain_water_table.rs` 注记消费块——模块头节／五常量函数注／结构体字段注／texture_name0／lookup_with_fallback 逐块对照 AUDIO-EV23 增补文与 E-0300 增补二十二 §5 全过（含 OC/IC 全名 `ShorelineOutsideCorner0.mdx`／`ShorelineInsideCorner0.mdx` 与字节 1478/1159B、§5 两处引用、「`from_row` 不读」与 parse 同构读法两代码事实核验）；②`render_terrain_w13_e0300.rs` q4 结构体字面量六字段补齐——归因核验（747180ef 引入 s/d 四色／598019ff 引入 rev 旗，git show 实证；测试文件仅一处字面量）＝合格接手。
- 接手增量：五处「语料 X 位未在档」保守措辞按探针 POS_MAP（chk 49/49 PASS）补全为确切 X 位（min/max/rate/rev/S/D 八字段）＝消除对证据可用性的失实陈述。

## 实现范围
- `crates/war3/src/render/terrain_water_table.rs`：blob 509→582 行·纯注记零行为（模块头消费节＋五常量/函数注记勘正＋WaterSlkRow 全字段「引擎列名表序 [N]↔语料 X 位」双对照＋两函数语料面注记）。
- `crates/war3/tests/render_terrain_w13_e0300.rs`：blob 671→681 行·q4 结构体字面量补六字段（存量红补齐·归因与「from_row 不读」已核）。
- 登记：e0134.md 消费注记 TERRAIN-WATER-TABLE2-W 节／audio 台账轮 48 节／tr-audio 前沿行 1:1（均 BLOBFILE 自 cb7dd144 HEAD blob 纯 LF·显式 --base cb7dd144）＋本任务记录。
- EVIDENCE.md/TRACKS.md 索引 token 零触碰；他窗在途件（盘面 M 与未跟踪件）零触碰零卷入；crates 其余文件零触碰。

## 验证结果（实际输出·聚焦口径全量未跑〔多窗口令〕）
- `rustfmt --edition 2021 --check` 两触及件＝双 OK（RUSTFMT_SRC_OK／RUSTFMT_TEST_OK）。
- `cargo test --workspace --test render_terrain_w13_e0300` → EXIT=0，**7 passed; 0 failed**（q4 含真 slk 装载；Compiling war3 1 crate·21.88s）。
- `cargo test --workspace --test render_terrain_water_e0300` → EXIT=0，**11 passed; 0 failed**。
- `cargo test --workspace --test render_shore_light_ribb_w17` → EXIT=0，**5 passed; 0 failed**。
- `cargo check -p war3 --lib` → EXIT=0；`cargo check -p war3 --test render_terrain_water_e0300 --test render_shore_light_ribb_w17` → EXIT=0。
- `cargo check -p war3 --all-targets` → EXIT=101＝`menu_lan_ingame_e0325.rs:280` start_host 实参面破编译＝他窗在途域不代修照录。
- 行尾：terrain_water_table.rs blob/盘面均纯 LF；render_terrain_w13_e0300.rs blob 纯 LF／盘面 CRLF（autocrlf 检出形）；三共享档 blob 纯 LF。

## 未决项／沿留移交（轮 49 起）
- ①真拼径形岸波精灵装载消费面＝`terrain_water_geom/shore_sprite.rs` 注记级对齐（承载模块在库 680 行·E-0300 增补十三 A–G 形·R45/R46 证据已闭＝后续窗按需）。
- ②EV22② fmt 截写勘误候选归其档裁定（轮 46 沿留① 原样）。
- ③Storm!Ordinal_578 内业 0x1503a3f0 令牌拆分语义＝Storm 域按需（原样）；④[0x6fbb81d4] 业务名与指针通道运行期再写＝跨域他机（原样）；⑤CTextureListUndoable 重放槽虚分派面＋FUN_6f72a230/6f7240e0 业务名＝World Editor 域按需（原样）；⑥采样体深内业／警报标签站／AGILE_TYPE_DATA 域值供给／FUN_6f769730 宿主域／+0x3c 列映射（E-0293 未决3）／Storm!590 内部四 caller（E-0221 未决9）／引擎执行级 TR-HARNESS／GetOrAdd MRU 低优／静音带接线归 game_client／E-0151 只登记不领＝原样接转。

## 续刀（轮 49·同窗自任接续，2026-12-16）
- 避让：ListSessions 全 idle/卸出态无在做刀；git log 本面零落库＝取号轮 49。
- 消费落位：`crates/war3/src/render/terrain_water_geom/shore_sprite.rs` blob 680→704 行·纯注记零行为＝模块头「岸波模型名上游拼径链」消费节（装载环行 +0x184/+0x190＝AUDIO-EV22③；`col_Var(i)=23+2i`＝EV22①；`col_File(i)=22+2i`＋col 21 shoreDir＋j==-1 随机臂 FUN_6f704ee0＋尾 Storm!Ordinal_578＝EV22②；真拼径 {shoreDir}\{File}\{File}{j}.mdl·fmt 0x6fa5308c 截写勘误候选＝EV23②；四组 .mdx 全命中/.mdl 零命中/Var=1 边界＝EV23③）＋`ShoreSpriteCreation.model_path` 字段注＝上游链产物；查库核验＝链两体在 crates 零承载（本节为首个消费落点）＝e0134.md 消费注记 TERRAIN-WATER-TABLE2-W② 节。
- 验证（实际输出）：rustfmt --check CLEAN；cargo check -p war3 --lib EXIT=0；render_shore_light_ribb_w17 **5/5**；render_terrain_water_e0300 **11/11**；shore_sprite.rs blob/盘面纯 LF。
- 登记：e0134.md 消费注记②节／台账轮 49 节／tr-audio 前沿行 1:1（均 BLOBFILE 自 bcdf7388 HEAD blob 纯 LF·显式 --base bcdf7388）＋本记录追记。
- 沿留移交（轮 50 起）：①R45 消费接口①「行 +0x184/+0x190 串列组布局与列号公式→terrain_water_table.rs 注记级对齐」＝仍开放（本刀零触碰 terrain_water_table.rs）②R45 消费接口②三方向旗 lut_anim.rs 注记引用（行为级已承载＝环绕臂不写旗）＝注记级对齐按需③Storm!578 内业＝Storm 域④FUN_6f6f1c80 域侧＝e0281 窗⑤轮 48 沿留②–④与其余原样接转。
