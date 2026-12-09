# 世界渲染线 w44 第㊿轮｜E0300-ERRATA-W 勘误裁定（2026-12-09）

## 目标

裁定并落盘 `docs/evidence/e0300.md` 增补十八 §F7 汇总的五处勘误候选（EV2 窗只列不改，本窗为 E-0300 归属裁定窗）：

1. 增补十六 §D 表 rec[8] 式。
2. 增补十六 §D 表 rec[0xc] 式。
3. 增补十七 §F②「+0x100/+0x104 块表」不在分类链。
4. 增补十七 §F⑤「内层分支」不存在。
5. 增补十七 §B-3「层容器」正名。

任务书列举①–⑤：①＝上列第 1、2 处合述；⑤「增补十八 §D 自身两处勘误候选」＝增补十八 §D 块对「增补十六 §D 表／
增补十七 §C `build_records`」的两处指认，与第 1、2 处同源——本窗按 §F7 与台账第㊴轮「沿留」行的五处口径裁定，
§D 块两处指认一并回填裁定结论，并核了 §D 候选自身的举例数值。

## 证据 ID

- 宿档：E-0300（增补十六 §A/§D/§E/§F、增补十七 §B-3/§C3/§D/§F、增补十八 §D/§F7）；零新 E-ID。
- 对账：E-0314 Q3（2026-12-02 先名「管理器 `CTerrain+0x790`」＋形变类型表四键）与 E-0314 增补一（`CTerrainDeformation` 称呼）。
- 在档件（只读复用）：摘要 `evidence/summaries/e0300-splat-height-ev2.txt`（52 项）、`e0300-splat-height-ev.txt`（38 项）、
  `e0300-splat-host-ev-static.txt`（67 项）、`e0314-terrain-widget-emu.txt`（190 项）；探针/台架
  `evidence/parsers/probe_e0300_splat_height_ev2.py`、`e0300_shev2_rig.py`、`e0300_shev2_models.py`、
  `probe_e0300_splat_height_ev.py`、`probe_worldrender_splat_host_ev.py`、`probe_e0314_terrain_widget_emu.py`。
  `evidence/raw/` 无本五处对应 raw（增补十六～十八皆零桥窗，原始读数即摘要）。

## 资源/REA 依赖

- 目标身份（开工实核一致）：`Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`、
  `War3.exe` sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`（`testdata/WarcraftIIIFrozenThrone/`）。
- 开工 HEAD `b2c393d7`：任务书示号 `4207e519` 之后已落 AUDIO-EV2 `6454df43`／HUD-EV10 `cb05b337`／MENU-E0287-EV2
  `b2c393d7` 三提交；`git fetch` 后 `origin/main` 同步，任务书引用提交在 main 可见。
- REA：零 job、未探桥（裁定只用盘面字节与在档件）。
- 红线：零 `War3.exe` 启动/attach、零运行期探针、零视觉判读、零 `crates/` 触碰、零新探针文件入库。
  本窗自写的只读核对脚本置 `.local/e0300-errata/`（不入仓）。

## 查库结果（命中即引用，不重复取证）

- 全库 grep `E0300-ERRATA`＝0 命中；增补十六～十八无既有勘误标记 ⇒ 五处均未被落盘（「命中即停」未触发）。
- rec[8]/rec[0xc]：三处实读对不上——①增补十六 §D 表 `+8` 行字面写的是「低半字节＝`flag_byte & 0xf`（`>= [+0xf0]` 清 0）」，
  并无 `0xEF^(flag&0xF)`；②`0xEF^` 与 `0xF0` 基底实存于增补十六探针 `probe_worldrender_splat_host_ev.py` L591/L592 的
  `records()`；③增补十七探针 `probe_e0300_splat_height_ev.py` L488（文档串）/L500/L501 的 `build_records` 同式。
  HOST-EV 摘要无一行断言 rec[8]/rec[0xc]（Part F 只核几何），两表式从未被机械核过。
- 「层容器」：E-0314 Q3 早于增补十七七天登记同一对象与四键；增补十七当时未引。
- 产品面（只读）：`render/terrain_geoset_source.rs::corner_tile_byte`＝`0xe0 | nib`＋`[+0xf0]` 钳制、`mapload/w3e.rs`
  语义层无 0xF0 基底——产品已是真式，旧式只在文档表式与两支探针的打包模型里。

## 对拍与裁定（两通道互独立）

通道一＝在档探针 `--check` 只读复跑＋在档摘要行；通道二＝本窗自写只读脚本直读 `Game.dll`
（capstone 5.0.9 线性反汇编＋裸字节搜，`.local/e0300-errata/{disasm,disp,scan,rtti,refs,counts,label,tilecheck}_tmp.py`）。

| # | 候选 | 原句位置 | 裁定 | 通道一 | 通道二（本窗直读） |
|---|---|---|---|---|---|
| 1 | rec[8] 式 | 增补十六 §D `+8` 行；旧式实在两支探针代码 | **部分成立**：表字面低半字节式成立、缺高半字节；`0xEF^` 旧式在探针代码（候选对该两处成立） | 摘要 D2（指令钉）／D4（四图逐字节：真式全等、旧式差字节 8 与 12 各 n） | 模板 `FUN_6f72b110`（17 条）`0x6f72b13b mov word [ecx+8],0xef`；tile 体 `FUN_6f743820`（59 条）`0x6f743874..0x6f74387e`＝`mov al,[esi+8]`/`mov cl,flag`/`xor al,cl`/`and al,0xf`/`xor [esi+8],al`；主循环 `0x6f73362c..0x6f733640` 钳制 |
| 2 | rec[0xc] 式 | 增补十六 §D `+0xc` 行（连带 §E 样本、增补十七 §C3 的 `0xf2`） | **成立**：无 0xF0 基底 | 摘要 D2／D4／D8（DotA `tile[11314]` 真记录 `rec[0xc]=0x02`） | 模板 `0x6f72b141 mov dword [ecx+0xa],0xf0`（落 `rec[0xa]`）；`0x6f743859..0x6f743865` `short_b&0x4000→or word [esi+0xc],0x80`；`0x6f743881..0x6f7438a3` flag 位 4/5/6/7→`0x02/0x04/0x10/0x40`；`0x6f7438a8..0x6f7438b9` byte9/byte10 经 `FUN_6f04d3b0` 直写 `[rec+9]`/`[rec+0xa]` |
| 3 | §F② | 增补十七 §F② | **成立**（`+0x21e0` 部分维持，本链恰 1 读 `0x6f725ef6`） | 摘要 A6（六体命中 0） | 六体（84/4/66/16/54/45 条）capstone 位移普查＋disp32 裸字节搜皆 0；阳性对照 `FUN_6f721b70`（`0x6f721b8d/0x6f721b93`）／`FUN_6f721cd0`（`0x6f721ce3/0x6f721cf4`）两通道皆命中 |
| 4 | §F⑤ | 增补十七 §F⑤（＋§D 同句） | **成立**：门开即无条件清 0 | 摘要 C1／C5（中段起跑五景） | `0x6f369044 cmp [esi+0x38c],0`→24 条局部 mov（`0x6f36904b..0x6f3690ec`）→`0x6f3690f3 je 0x6f36912d`；门开支 `0x6f3690f5..0x6f36911e` 无条件跳转；`0x6f369123 mov [esi+0x38c],0` |
| 5 | §B-3 | 增补十七 §B-3（＋表下注、§F⑥） | **成立（正名）**：＝地形形变管理器 | 摘要 B1／B5／B6；E-0314 摘要 190/190 | `FUN_6f725ca0@0x6f725cb5..0x6f725cc3`＝`push 0/0x120/0x6fa58b58/0x30`；标签串 `0x6fa58b58`＝`…/CTerrain.cpp`；`FUN_6f76da70`（24 条）四键→四函数；RTTI TD `0x6fbb3c24`＝`.?AUTerrainDeformation@@` |

**对候选自身的勘误**：增补十八 §D 候选 1 举例「DotA tile0：真 `0xE0`／旧 `0xEF`」数值不成立——`tile[0]` 的 flag＝`0x03`，
真式 `0xE3`／旧式 `0xEC`（两式公式不变；在档模型 `e0300_shev2_models.model_record` 两模式重算）。

**附注（正名的精确口径）**：RTTI TD 字面＝`.?AUTerrainDeformation@@`——无 C 前缀；TD 自身全镜像零 dword 引用（不挂任何虚表），
其名串被 5 处 `.text` 引用，全是**条目数组**的分配/释放标签（`0x6f73476d/0x6f73478a`＝`FUN_6f734700` 增长、`0x6f73480c`／
`0x6f70e7e0`＝带标签释放、`0x6f7306f0`＝返名串 thunk）。管理器本体（0x120 B）以 `CTerrain.cpp` 行 `0x30` 为标签分配。
`CTerrainDeformation` 称呼沿 E-0314 增补一与增补十八 §B，不是 RTTI 字面。

## 候选外附带发现（同批标记，标签「附带勘误」）

1. 增补十七 §B-3 三处手写条数与实测不符：`FUN_6f725ca0` 记 38 条实 **28** 条／0x52 B；ctor `FUN_6f70c9b0` 记 28 条实 **18** 条／
   0x5B B；`FUN_6f76da70` 记 8 条实 **24** 条。两通道＝本窗线性反汇编＋在档台架 `Scanner.text()`；HEIGHT-EV 摘要未断言条数
   （24 条另见增补十八 §B1 摘要行）。
2. 增补十六 §A 站甲「零 E8 调用者＝vt 派发」不成立：`FUN_6f392270` 三形全镜像零引用（E8/E9、任意字节位 rel32、绝对 dword、
   RVA 形；本窗独立复扫同零，阳性对照站乙 2／`FUN_6f368e90` 1）。增补十七 §D 与增补十八 §E 已勘正，增补十六 §A 原句未随改。

连带读数（候选 1 的派生）：增补十六 §F①「真档 `flag&0xf ∈ [7,15]`」是旧式低半字节取反后的值域；真式下四图实域
BootyBay/LostTemple/GnollWood/DotA＝`[0,5]/[0,8]/[0,5]/[0,7]`，均小于 tileset 数 6/9/6/9，钳制恒不触发。

## 实现范围

纯文档：`docs/evidence/e0300.md`（增补十六 5 处／增补十七 11 处／增补十八 3 处行内标记＋§F7 后裁定行＋文末「勘误裁定」节）、
`docs/EVIDENCE.md`（E-0300 行增补列一个 token）、`docs/TRACKS.md`（台账末节索引渲染行首段 ㊴→㊿）、
`.zcode/plans/worldrender-parity-ledger.md`（追加第㊿轮节）、本任务记录。零 `crates/`、零新探针文件、零摘要改动
（两支在档探针的旧式打包模型代码冻结不改——`--check` 须持续逐字节同）。

## 未决项

1. 增补十六 §D 表其余行与增补十七其余手写读数未逐项复核（不在本裁定范围；本窗顺带核到的条数类偏差已标）。
2. 增补十八 §F6 六项沿留不变：rec[8] 钳制上限写方／byte13 位语义／`[+0x9c4]` 非零分配方／v<11 路径 `FUN_6f7438d0`／
   `FUN_6f368e00`。

## 验证结果

- **在档探针 `--check` 只读复跑**（主目录；日志 `.local/e0300-errata/*_check.txt`）：
  - `probe_e0300_splat_height_ev2.py <Game.dll> --check evidence/summaries/e0300-splat-height-ev2.txt` → `CHECK OK (逐字节同)`，EXIT=0；
  - `probe_e0300_splat_height_ev.py … --check …/e0300-splat-height-ev.txt` → `CHECK OK (逐字节同)`，EXIT=0；
  - `probe_worldrender_splat_host_ev.py … --check …/e0300-splat-host-ev-static.txt` → `CHECK OK … bytes=11290 PASS=67 FAIL=0`，EXIT=0；
  - `probe_e0314_terrain_widget_emu.py --check` → `PASS=190/190 FAIL=0`、`DOUBLE-RUN: ALL-MATCH`，EXIT=0。
- **`cargo test --workspace --test evidence_index_format`**：隔离树实跑（`git archive HEAD b2c393d7` 取
  `Cargo.toml`/`Cargo.lock`/`rust-toolchain.toml`/`.cargo`/`crates`/`docs`＋本窗 `EVIDENCE.md`/`TRACKS.md`/`e0300.md` 三件
  叠加、独立 target、`CARGO_NET_OFFLINE=true`；当时主目录共享 target 有他窗在构建、主树带他窗在途 crate 改动）
  → **5 passed; 0 failed; 0 ignored**（0.01s），EXIT=0，冷编 2m10s。隔离树 `EVIDENCE.md` sha256 `97cbcbbb…7171`
  ＝提交 blob＝主目录盘面。隔离树用完已删（删前扫重解析点＝0）。
- **增量校对**：`e0300.md` 逐行比对 HEAD blob 与提交 blob＝16 hunk、删除片段 0（原读法全部保留），CR=LF=3205
  （HEAD 3182）；`EVIDENCE.md`／`TRACKS.md` 行数与 CR 数不变（各 1 行行内改）；台账纯 LF +17 行。
- **全量未跑**（多窗口令 2026-12-05）；纯文档窗零码面，`cargo check` 不适用（零 `crates/` 触碰）。

## 收班

- **行尾与提交口径**：开工实测 `docs/EVIDENCE.md`／`docs/TRACKS.md`／`docs/evidence/e0300.md` 的 HEAD blob 为**纯 CRLF**
  （CR=LF=394/261/3182），与任务书「共享档 BLOBFILE 自提交时 HEAD 字节构造（纯 LF）」不符——按实读执行：四件共享档均
  「提交时 HEAD 字节＋本窗增量」构造 blob（施加器 `.local/e0300-errata/apply_errata.py`：锚 count==1、CR/LF 守恒断言），
  以 `PATH=BLOBFILE` 经 `scripts/window_stage.py commit` 入库；台账与本记录纯 LF。
- **号位**：提交前重读台账末节＝㊴，㊵–㊾ 在 HEAD 未见落号，㊿ 空位照任务书认领。
- **他窗在途件（盘面，零触碰）**：`crates/war3/src/glue/{evtrt/timers,maplist,teamsetup}.rs`、
  `menuflow/lan/{lmjoin_summary,teamsetup_ui}.rs`、`docs/evidence/{e0278,e0333,e0336}.md`、
  `.zcode/plans/{battle-parity-ledger,audio-ev3,battle-hud-ev10-w,menu-chat-layout-ev2}-*.md`、
  `evidence/parsers/e0325f_*`／`probe_e0325f_*`、`evidence/summaries/e0325f-*`。
- **提交后核对**：`git show --stat` 清单应＝五件；父提交＝提交时刻 HEAD；push 后核远端头。本记录随同一提交入库，
  不回填提交哈希（避免二次提交）；读数见本窗收班报告。
