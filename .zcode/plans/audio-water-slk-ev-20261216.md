# 任务记录：AUDIO-WATER-SLK-EV（audio 台账轮 46·纯取证零码）

## 目标
消费 audio 台账轮 45（SHOREBAND-EV，81d5ae21）沿留③「Water.slk 语料互证（Var/File 列实际值域·MPQ 直读基建）」：以 testdata 语料 MPQ 直读 TerrainArt\Water.slk，与 docs/evidence/e0134.md 已取证读数（CWaterDB 49 列名全表、21 取值体列序、行装载体 FUN_6f719230 配对、WaterLevelInfo 域）逐列对拍互证；差异登记勘误候选，一致闭互证面。零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台、零 REA job（桥未投）、零码面（crates/ 零触碰）。

## 开工对账
- 调度基点 HEAD=85e1c3fd（任务书）；开工 fetch 后 HEAD=0a885f83（GSFIELDS-EV menu R419 班中先落，与本窗三共享档零交集）。
- 台账末节现读（HEAD blob）＝轮 45；工作树台账 M 形＝陈旧基（尾轮 41，BLOBFILE 不回写工作树先例在档）＝动档以 HEAD blob 重建基点。取号轮 46；同台账在途窗 AUDIO-ALERT-EV（e0279 域）开工时未落库＝零撞号，落库前现读复核。
- **查库先行命中＝沿留③ 核心面在库先行覆盖**：E-0300 增补二十二 C 面（CAM-SHOREEV R324，2026-12-13 对局线；probe_e0300ev22_shoreslk.py＋e0300ev22-shoreslk.txt）已闭命中档身份＋六岸波列全行真值＋LSha/CSha 锚行＋alphaMode 普查＋裸名可达性 NO-HIT。轮 44/45「语料互证」沿留登记属单名检索漏检跨线证据（同 R43「本体零在档」漏检形态）＝按「范围已被并行窗消费」先例转对账核转＋只补余项（表头全 join／shoreDir 值域／真拼径可达性／28–48 列值域／numTex 帧／Dee 行）。
- 引擎侧读数锚全在库零重证：E-0134 增补 AUDIO-EV21 S1/S2/S3（49 列名表 0x6fa510d8..0x6fa5119c＋21 取值体列序号＋FUN_6f719230 配对）、AUDIO-EV22 ①②③（col_Var=23+2i／col_File=22+2i／shoreDir=21＋Storm!Ordinal_578）、E-0300 增补十一 D（WaterLevelInfo 映射）。

## 证据 ID
- 引用（零重证）：E-0134（增补 AUDIO-EV21/EV22）、E-0300（增补十一 D、增补二十二 C 面）、E-0130（覆盖序 CHAIN 语义）、E-0003/E-0044（装载序/键序）、E-0213（FUN_6f120634 串拷贝原语）。
- 登记：E-0134 增补 AUDIO-EV23（本窗，e0134.md 尾追加·BLOBFILE）。

## 资源 / REA 依赖
- 语料：testdata\WarcraftIIIFrozenThrone\ 下 War3X.mpq（命中档）＋war3.mpq（覆盖序后位）＋War3Patch.mpq/War3XLocal.mpq（缺席）——只读，零安装源目录触碰。
- 零桥字节直读：Game.dll（sha256 e04d1716…0c3a 探针内断言）——fmt/扩展名/列名常量三处＋FUN_6f6c5880 capstone。
- MPQ 读取基建复用：evidence/parsers/probe_e0130_mpq_effective.py 的 Arch（read_file 返 (bytes, err) 元组）。

## 定谳（详见 e0134.md 增补 AUDIO-EV23）
1. 表头 join：Water.slk 51 列＝引擎 49 名全在＋表外恰两列 {waterID@X1, InBeta@X51}；49 名位置全错位＝纯位置读法机械排除＝按名解析（机制新钉：FUN_6f6c5880＝0x6c 步长 {hash=FUN_6f6ce7d0／value／name[0x64]=FUN_6f120634 拷贝} 按名注册体＋ctor 49 名环复钉＝EV21 S1 名表用途定谳）。
2. 岸波拼径真形勘误候选：fmt@0x6fa5308c 实为 `%s\%s\%s%1d%s`（EV22② 引文 `%s\%s\%s` 截写；j 与 '.mdl' 为格式消费位非死参）＝真拼径 {shoreDir}\{File}\{File}{j}.mdl，j∈[0,Var)。
3. 真拼径可达性：四组 .mdx 全命中（war3.mpq×3＋War3X.mpq×1）；.mdl 形零命中＝语料存 .mdx（shoreslk [D] NO-HIT 翻案：根因＝裸名+无变体号+无扩展名）；Shoreline1.mdx（j=1）零命中＝Var=1 边界互证。
4. shoreDir 值域 {Doodads\LordaeronSummer\Water×17, Doodads\Outland\Water×1}；numTex 45 帧 Water00..44.blp 全命中＋TeamColor00.blp 命中＋Water00.tga 零命中＝帧扩展名 .blp 语料面。
5. 值域全表（18 行全 *Sha·零 Dee 行＝"%cDee" 支恒落空回退语料面）：revX=revY=1 全行＝往复模式恒开（EV22⑤ 方向旗写臂对全行有效）；alphaMode 全 0→映射档 2；height {−0.6×2,−0.7×14,−0.75×1,−1.5×1}；texRate {12×7,15×11}；cells 全 2；rateX=rateY=8·rateZ=1；impassable/shoreInFog=OSha 唯一；version1={ZSha,ISha,OSha,KSha,JSha}；InBeta {0×4,1×14}；S/D 通道与 mm 四色多面体全钉；LSha/OSha 两全行 51 值逐格钉。

## 未决项（沿留移交，轮 47 起）
1. EV22② fmt 截写勘误候选归其档裁定（本窗零触碰 EV22 原文）。
2. R45 沿留①②④⑤⑥⑧ 原样接转（Storm!Ordinal_578 内业／[0x6fbb81d4] 运行期再写〔他机〕／CTextureListUndoable＋两体业务名〔World Editor 域〕／采样体深内业／警报标签站／AGILE_TYPE_DATA／E-0293 未决3／E-0221 未决9／TR-HARNESS／GetOrAdd MRU／静音带接线归 game_client／E-0151 只登记不领）。

## 实现范围
纯取证零码：探针 evidence/parsers/probe_e0134_waterslk_ev.py（新件）＋摘要 evidence/summaries/e0134-waterslk-audio-ev23.txt（新件）＋docs/evidence/e0134.md 增补 AUDIO-EV23（BLOBFILE 自 HEAD blob 纯 LF 尾追加·显式 --base）＋.zcode/plans/audio-asset-ledger.md 轮 46 节（BLOBFILE 同口径）＋docs/tracks/tr-audio.md 前沿行 1:1 锚替换（BLOBFILE·LF 行数守恒）＋本任务记录（新件 LF）。EVIDENCE.md/TRACKS.md 零触碰（索引 token 归收班窗）；evidence_index_format 未跑＝索引表零触碰；crates/ 零触碰；他窗在途件（盘面 M 与未跟踪件）零触碰零卷入。

## 验证结果
- 探针 `probe_e0134_waterslk_ev.py`：**79/79 PASS / 0 FAIL**；`--write` 双跑＋`--check` 复跑同 sha256 `c205dd23924ab859ef91205d08ed6ec39d7dc515151eab742c6a17b82ff0fd3f`；摘要 118 行（LF=118/CR=0）。
- 自检红 5 笔全自身钉值缺陷（revX/revY 与 rateX/rateY/rateZ 常量非零列误归零值组），「自检红先核自己钉值」先例续证；另摘要字面 %% 双写 3 处同批修正后三跑零红。
- 行尾守恒：三共享档新 blob 纯 LF（e0134 177→186 行／台账 440→447 行／tr-audio 11 行守恒）；探针（LF=598/CR=0）、摘要、任务记录纯 LF 新件。
- 全量未跑（多窗口令 2026-12-05；纯取证零 crates 无 cargo 门）。
