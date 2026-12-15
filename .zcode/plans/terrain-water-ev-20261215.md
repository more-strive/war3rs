# TERRAIN-WATER-EV 任务记录：terrain 水面记录域与纹理条目域对账补钉取证窗（audio 台账轮 44，2026-12-15）

## 目标

消费 audio 台账轮 43（TERRAIN308-EV）沿留移交①②（轮 44 起）：

- ① WaterLevelInfo 记录域逐式：FUN_6f743420／FUN_6f743ec0／FUN_6f727df0 体内业，记录偏移 +0x108 至 +0x178 各字段语义；FUN_6f72b270／FUN_6f72b370 体级。
- ② TerrainTexture 条目 +4／+8／+0xc 的语义（FUN_6f6fe930／FUN_6f703460／FUN_6f6fe6d0）与注册上游调用方逐站（FUN_6f73d020 三站、FUN_6f722f10 三站），ctor EH funclet 目录全成员表；E-0300 band2 ③ layertableload 收口注记。

纯取证零码：零行为代码、零 crates 触碰、零 REA job（桥冷＝零桥 capstone 通道）、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。

## 开工对账

- `git fetch` 后 origin/main＝207f04b8＝任务书调度基点同点；本地 HEAD 602d85f8 多一笔他窗未推（OCCUP-ORDER-EV）。落库前复核 HEAD f2ffa34b（班中他窗多笔落库，与本窗四份共享档零交集）。
- 近 36 小时 `git log` 按 TERRAIN-WATER／WaterLevel／6f72b270／6f743420 等关键词只命中前身窗 33eb2053 自身＝任务面未被他窗或 Codex 消费。
- 台账末节现读轮 43＝取号轮 44 零撞号；ListSessions 未另开（前身窗 sess_8b563a47 已收班卸出，任务书明示不必联系）。
- 桥 `node D:/tools/rea-snapshots/rea-job.mjs --status`＝驱动未运行·Ghidra 冷·队列 12（含状态探针文件）＝全程零桥，不预热不投 job。
- 基准哈希（certutil 安全形态）：War3.exe 487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2／Game.dll e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a 双符；Storm.dll f8f519cf…e63eb（探针 S0 三哈希门）。
- 内存护栏：commit 余量 28.8GB/67.5GB（本刀纯静态，未跑执行台）。

## 任务书与现态冲突（以证据档、台账末节和 git log 为准）

1. **范围大半在库**：E-0300 增补十一 D Q4b（2026-12-01）已闭 LayerTableLoad 全链（FUN_6f72b160→FUN_6f73bc40→FUN_6f735030→FUN_6f743ec0→FUN_6f727df0→FUN_6f719230→FUN_6f743420）并由消费注记十落码（`render/terrain_water_table.rs`）；增补十二（W14）已闭 FUN_6f72b270 深度色 LUT／帧动画并由消费注记十一落码；raw ev49-a/b/c/d·ev52-a 与 e0268-b 已有本面十体的 Ghidra 伪码。按「范围已被并行窗消费」先例转对账核转窗：命中即引用零重证，只补在库未覆盖的余项。R43「本体零在档」系只按 FUN_6f70ea80 单名检索的漏检。
2. **e0300.md 的 HEAD blob 是纯 CRLF**（`git ls-files --eol`＝i/crlf·3411/3411 行），任务书「证据详情档 blob 纯 LF」口径对该档不适用——收口注记按既有行尾 CRLF 追加。
3. 任务书把 FUN_6f72b270／FUN_6f72b370 读作「水面呈现与每格纹理数组体级」：实测 FUN_6f72b270 在库（深度色 LUT·ev49-a/W14）零重证；FUN_6f72b370＝每格地表（含水）均高数组 `CArray<unreal>`@terrain+0x77c 的构建体，非纹理数组。
4. 任务书沿留的「ctor EH funclet 目录」：目录 B 实为地形大析构体 FUN_6f70fc70 的 unwind 表（非 ctor），已作勘正候选登记。

## 证据 ID

- 增补既有 E-0134（`docs/evidence/e0134.md` 增补 AUDIO-EV21 节）；零新 E-ID、零新 raw。
- 在库 join（零重证）：E-0300 增补十一 D／十二／二十／二十一与消费注记十、十一（LayerTableLoad 全链、WaterLevelInfo 关键字段、深度色 LUT、帧动画、行对象与四色、49 列名）；raw `out-20261213140809-ev49-a-water-lutcolors-3mmy.json`（FUN_6f743420／6f70e1a0／6f72b160／6f72b270／6f71ef30 伪码）、`out-20261213140927-ev49-b-water-coldb-lew6.json`（FUN_6f719230／6f727df0／6f6c0810）、`out-20261213235929-ev52-a-waterrow-id-f6g4.json`、`out-20261117140113-e0268-b-groundpass-orch-zqag.json`（FUN_6f713e40／6f713e90）；E-0252（FUN_6f73d020 编排与 CTextureListUndoable 构造）、E-0282（FUN_6f722f10／FUN_6f741980）、E-0299、e0300 增补十七／十八／十九（FUN_6f6fe930 宽高出参／FUN_6f703460 缺省纯色桶／条目 16B 布局）、E-0211 增补R（FUN_6f053b90「浮点指数打包助手」与「real 助手族体未取」清单）、E-0245（DAT_6fbb81d4 读法·勘正候选）。
- 摘要：`evidence/summaries/e0134-terrain-water-audio-ev21.txt`（649 行）；探针：`evidence/parsers/probe_e0134_terrain_water_ev21.py`（1389 行；冻结值 91 键·配对链与表值自 Game.dll 机械合成后对拍）。

## 资源或 REA 依赖

- 零桥 capstone 5.0.7（`.local/pylib`）；复用 EV20 探针的对齐窗普查与锚点（`probe_e0134_terrain308_ev20.py`）。零 REA job。

## 实现范围（取证定谳＝e0134.md 增补 AUDIO-EV21 七件）

1. **CWaterDB 列域**：49 列名全表（补 minZ(11)／maxZ(14)／shoreICFile(26)／shoreICVar(27)）；vtable 槽 5..8 四取值体；21 个列取值体列序号机械提取；alphaMode 映射 {0→2,1→3,2→4,3→5,4→1,>4→0}；行装载体 FUN_6f719230「取值调用站→行偏移存储」配对 23 组。
2. **WaterLevelInfo 记录域全表**：FUN_6f743420（154 条）「行偏移→记录偏移」配对 13 组并合成列名——{+0 水行 4CC｜+4 texFile[0x104]｜+0x108 height×128｜+0x10c cells｜+0x110 maxX｜+0x114 maxY｜+0x118 maxZ｜+0x11c minX｜+0x120 minY｜+0x124 minZ｜+0x128 rateX｜+0x12c rateY｜+0x130 rateZ｜+0x134 revX｜+0x138 revY｜+0x13c..+0x148 内嵌 CArray<HTEXTURE>｜+0x14c texOffset｜+0x150 texRate｜+0x154 alphaMode｜+0x158＝(lighting≠0)?8:9｜运行期域 +0x15c..+0x178}，与 W14 在库读法逐项对合；子构造 FUN_6f70e1a0 零初始化集 21 域；FUN_6f72b160 参数站；调用站 FUN_6f743ec0 E8 3／FUN_6f727df0 E8 5（函数级 4）。
3. **每格地表（含水）均高数组（新面）**：FUN_6f72b370＝`CArray<unreal>`@terrain+0x77c 构建体，基[(w−1)·row+col]＝0.25×(缺省单元＋Σ四角(g≤w?w:g))，唯一调用方 FUN_6f72ad30 尾门游戏态才建；读者 FUN_6f727e60←转发桩 FUN_6f7707b0←FUN_6f234710／FUN_6f666f20；unreal 软浮点 FUN_6f0528b0＝减／FUN_6f0529d0＝加／FUN_6f0527e0＝乘。
4. **EH unwind 目录全成员表（新面）**：A [0x6f931fa0,0x6f9321a5) 38 项＝ctor FUN_6f70be00（37 成员＋基类项）；B [0x6f932360,0x6f93255d) 37 项＝地形大析构体 FUN_6f70fc70；成员构造序全表含 +0xdc／+0xec／+0x308／+0x77c 四容器。
5. **TerrainTexture 条目三域定名**：+4＝纹理对象句柄／+8＝色 dword（游戏态恒 0xff000000）／+0xc＝(W>H) 变体旗；读者普查（0xf4 地形带内 27 站）+0×13／+4×2／+8×1／+0xc×1；+8 唯一读者 FUN_6f7240e0 静态零引用。
6. **注册上游逐站**：FUN_6f73d020 三站＝FUN_6f72f640（字母路径）＋CTextureListUndoable 槽 1／槽 2（World Editor 撤销重放槽）；FUN_6f722f10 三站＝FUN_6f71b5e0（静态零引用）／FUN_6f71bf80／FUN_6f741980。
7. **跨域销面**：FUN_6f771125＝__security_check_cookie。
- 勘正候选七条（登记不翻原文）：见 e0134.md 增补 AUDIO-EV21。
- e0300.md 末尾追加 band2 ③ 收口注记（只加注记）。

## 未决项（沿留移交，轮 45 起）

1. 岸波精灵串列组（FUN_6f6e4e20／6f6e4d10 两体内业）＝地形域按需。
2. [0x6fbb81d4] 静态缺省单元值语义＋WaterLevelInfo +0x168／+0x16c／+0x170 运行期状态位语义＝地形域按需。
3. CTextureListUndoable 重放槽的虚分派调用面与 FUN_6f72a230／FUN_6f7240e0 两体业务名＝World Editor 域按需。
4. 采样体深内业（单位域按需）；FUN_6f36da30 警报标签站定位（E-0279⑫ 域按需）。
5. AGILE_TYPE_DATA 域值供给（运行期他机）＋地形域调用方（接线归 game_client）。
6. 原样接转：FUN_6f769730 宿主域/+0x3c 列映射（E-0293 未决3）／Storm!590 内部四 caller（E-0221 未决9）／引擎执行级 TR-HARNESS／GetOrAdd MRU 低优／静音带接线归 game_client／E-0151 只登记不领。

## 验证结果（实际输出；全量未跑〔多窗口令 2026-12-05〕；纯取证零 crates 无 cargo 门）

```
python -I evidence/parsers/probe_e0134_terrain_water_ev21.py --write   → checks=437 pass=437 red=0  summary-sha256=9f02bcba145bc7944c2f48723e1367db29d42b70a5807fbb0ddd1f2db5aaf939  exit=0
python -I evidence/parsers/probe_e0134_terrain_water_ev21.py --write   → checks=437 pass=437 red=0  summary-sha256=9f02bcba145bc7944c2f48723e1367db29d42b70a5807fbb0ddd1f2db5aaf939  exit=0
python -I evidence/parsers/probe_e0134_terrain_water_ev21.py --check   → checks=437 pass=437 red=0  summary-sha256=9f02bcba145bc7944c2f48723e1367db29d42b70a5807fbb0ddd1f2db5aaf939  exit=0
sha256sum evidence/summaries/e0134-terrain-water-audio-ev21.txt        → 9f02bcba145bc7944c2f48723e1367db29d42b70a5807fbb0ddd1f2db5aaf939
```

- 开发期（生成模式）自检红 25 笔＋脚本异常 4 笔全为自身缺陷（钉窗口末指令截断、体尾字节把 CC 填充误写成 F3、转发桩与虚槽体指令地址抄错位、冻结块字面量形），逐笔对原始反汇编修正后正式三跑零红。三具体摘要与 EV20 既有钉值逐字同（FUN_6f713e90 97 条 05463474…／FUN_6f713fa0 55 条 7975cf0c…／FUN_6f70e1a0 23 条 bc59a656…）＝跨探针互证。
- 行尾守恒：探针（LF 1389／CR 0）与摘要（LF 649／CR 0）纯 LF；共享档 blob 自落位前 HEAD 出发只加本窗增量（e0134.md 纯 LF 尾追加；e0300.md 纯 CRLF 尾追加；audio 台账纯 LF 尾追加；tr-audio.md 11 行守恒两行锚增量）。提交后 `git show --stat` 核增量方向见收尾简报。
- evidence_index_format 套件未跑＝EVIDENCE.md／TRACKS.md 索引表零触碰。

## 账目清单

- `docs/evidence/e0134.md`（增补 AUDIO-EV21 节；BLOBFILE 自 HEAD blob 纯 LF 尾追加，显式 --base）
- `docs/evidence/e0300.md`（末尾收口注记；BLOBFILE·纯 CRLF 尾追加·只加注记）
- `.zcode/plans/audio-asset-ledger.md`（轮 44 节；BLOBFILE 同口径）
- `docs/tracks/tr-audio.md`（待取证／前沿两行锚增量；BLOBFILE 同口径，11 行守恒）
- `evidence/parsers/probe_e0134_terrain_water_ev21.py`、`evidence/summaries/e0134-terrain-water-audio-ev21.txt`（新件）
- `.zcode/plans/terrain-water-ev-20261215.md`（本任务记录，新件）
- EVIDENCE.md／TRACKS.md 零触碰（索引 token 归收班窗）；crates/ 零触碰；他窗在途件零触碰零卷入。
- 探索工作件（探索器、查库脚本、探针草稿两段、补丁与拼接脚本、生成输出）留 `.local/terrain-water-ev/`，不入仓。
