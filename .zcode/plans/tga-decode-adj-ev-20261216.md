# TGA-DECODE-ADJ-EV 任务记录（2026-12-16·asset 线消费裁决窗·worldrender 台账 R130）

## 目标

tr-asset 前沿「下一入口」首件＝E-0046 TGA「32/α8 剥离承载与 decode() 分歧勘误候选（消费窗裁决）」：
对 src/tga.rs decode() 现役实现与 E-0046 增补一–五（TGA-FULL-W 消费注记）对账，裁决
「32/伪8 剪继承载」分支真形并落地（落码或注记），tga_engine_e0046/tga_e0046 定向套件绿。
写码窗性质＝只消费已闭合证据，零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读。

## 对账（开工）

- fetch 后 HEAD=5130259e（origin/main=fc21599e＝BATTLE-CMDBAR-EV2 R423·battle 域·与本窗文件面零交集）。
- worldrender 台账真身（HEAD blob）末节＝第 129 轮（RENDER-MTX5-EV 续棒），沿留移交（第 130 轮起）
  全为 e0302 域运行期/按需件＝与本窗 e0046 面零交集＝取号 **R130** 零撞号。
- tr-asset 前沿行现读：TGA-FULL-W（71a55df2·2026-12-16）置顶，其后零窗口消费本面＝任务面未被消费。
  前沿行 L9 内两处孤立字节（\x8f/\x8e＝历史多字节分隔符损伤·HEAD blob 既有）＝本窗 1:1 锚替换保形。
- 工作树 M 件（worldrender 台账/tr-render/tr-audio/tr-battle 等）＝他窗 BLOBFILE 陈旧基形态＝零触碰；
  本窗三共享档增量全部从落位前一刻 HEAD blob 字节构造。

## 证据 ID 与资源/REA 依赖（查库先行·命中即引零重证）

- E-0046 主档（docs/evidence/e0046.md）：增补一（FUN_6f0549c0 装载体/FUN_6f0548c0 装载核/
  FUN_6f055540 α 归一体全形＋三站 census）、增补二（FUN_6f055a20 自证门 bpp−(desc&0xF)==0x18·
  分发器四站旗谱）、增补三（FUN_6f055090 头解析五站/FUN_6f054ed0 getter 四站）、增补四（报错码族
  全谱）、增补五（0x6f19 带语境全图）；消费注记 2026-11-16（decode() 转录面）与 2026-12-16
  TGA-FULL-W（引擎装载核落码＋勘误候选①登记）。
- **FUN_6f6f0260 反编译伪码**＝evidence/summaries/e0046-loader.txt（raw `out-20261110083414-
  job-9egq.json` 在档 2026-11-10；本窗现读复核：`FUN_6f054f60(0)` 旗 0 站、
  `if (local_40 == '\x18') FUN_6f0549c0(0)` 门、拷贝环 `dst[3]=src[3]`、`FUN_6f054ed0()` getter、
  `iVar5` 分发器成功门）。raw 内 `FUN_6f0549c0(0)` 字串 grep 命中（本窗复核）。
- TGA-FULL-W 任务记录 .zcode/plans/tga-full-w-20261216.md（uc 四段对拍读数·证据契约 C1–C18）。

## 裁决定谳（三件）

1. **FUN_6f6f0260 TGA 分支真形＝装载体 bpp==24 门**：反编译字节级 `if (local_40 == '\x18')
   FUN_6f0549c0(0)`——32bpp 不进装载体 ⇒ FUN_6f055540 剥离链链级不可达；装载臂旗 0
   （`FUN_6f054f60(0)`＝增补二四站旗谱第三旗 0 站 0x6f6f0364 反编译补强定谳）ebx=0 原样 4B/px；
   getter（bpp==0x20 直通，装载臂未动 bpp）→ 拷贝环 `dst[3]=src[3]` ＝ **32/α8 源 α 保留**。
2. **TGA-FULL-W 勘误候选①裁定**：对 decode() 面＝**不成立（裁撤）**——decode() 32bpp 保 α 承载
   ＝FUN_6f6f0260 真形（2026-11-16 转录面与引擎同链同形）。对 decode_engine 面＝**成立**——
   decode_engine_ctx 装载体无门调用使 32/α8 被 FUN_6f055540 剥 α 重承载 0xFF＝与 FUN_6f6f0260
   真链（bpp24 门）及 FUN_6f195b50 真链（增补一 census 恰 3 站不含＝无装载体站）均分歧。
3. **新分歧面（本窗登记并落码）＝32bpp 无自证门**：FUN_6f6f0260 链 32bpp 唯一放行形＝desc 低
   4 位==8（自证门 bpp−α==0x18；32/α0 与 α∈{1..7} → 0xf720007d → 分发器返 0 → 反编译
   `iVar5` 门无输出）；decode() 原实现不读 desc 低 4 位恒接受。

## 实现范围（落码）

- `crates/war3/src/tga.rs`：
  - decode()：32bpp 分支加 `(descriptor & 0xF) == 8` 门，违者新 `TgaError::FormatSelfCheckFailed
    { bits, alpha_depth }`（0xf720007d 同码同义；TgaError 外部消费全走 Debug format·无穷举匹配
    破坏面）。24bpp desc 低 4 位∈{1..7} 同门拒面＝沿留登记（同门零新证据，未落本刀）。
  - decode_engine_ctx()：装载体调用加 `bpp == 0x18` 门（FUN_6f6f0260 反编译门形）——32/α8 源 α
    保留；旗 3 形 24bpp 已由装载臂原地扩展（装载核尾段 bpp:=0x20），门下装载体仅色映射展开核
    bpp==24 残面与零尺寸退化面可达；FUN_6f055540 剥离支（uc V2a/V2c/V2d 体级在档）链级不可达
    ＝体级转录保留。
  - 连带真链形修正（门下连锁）：bpp=27/α=3 形链级 0xf7200082→0xf720007d（getter bpp≠0x20 复用；
    0xf7200082=体级码链级经门后不可达·family 钉值表保留）；色映射 α8 链级 α 承载 0xFF→分配承载
    0（展开核尾字节·uc V4c 观察形；Storm!401 归零语义沿留＝真值沿留，0xFF 形=混合链残面撤除）。
  - 模块头/入口 doc/装载体 doc 裁决注记三处。
- `crates/war3/tests/tga_e0046.rs`：32bpp 两态合成测 desc 0x00/0x20→0x08/0x28（α8 声明放行形）
  ＋α 源值非 0xFF 化（0x42/0x77）钉保留面；新测 synth_32bpp_requires_alpha8_declaration
  （desc∈{0x00,0x20,0x23,0x27} 四形拒）。
- `crates/war3/tests/tga_engine_e0046.rs`：alpha_depth_32bpp_a8_stripped_to_opaque→
  alpha_depth_32bpp_a8_chain_preserves_alpha（钉值 [50,60,70,80,10,20,30,40]＝源 α 0x40/0x80
  原样）；新测 engine_32bpp_a8_matches_decode_alpha_preserved（两链同图逐字节）；bpp27/α3 面
  0xf7200082→0xf720007d（真链形注记）；cmap 两测 α 钉 0xFF→0x00（裁决后真链形·沿留注记）；
  模块头裁决注记。

## 未决项/沿留移交（R131 起）

1. 24bpp desc 低 4 位∈{1..7} 自证门拒面（decode() 落码候选·同门零新证据·微刀形）。
2. FUN_6f02f680（Agile 地图装载体）/FUN_6f195900（渲染驱动后处理）两体装载体调用门形未转录
   （若无门调用则该两链＝32bpp 剥 α 的唯一候选域·按需零桥 capstone）。
3. 色映射 α8 展开核尾字节真值（Storm!401 归零语义·E-0092 Storm 侧沿留族）。
4. UI 纹理链 FUN_6f193d20 32bpp 承载形（e0223③ 沿留在先·域所有权渲染消费链·本裁决边界注记）。
5. TGA-FULL-W 未决①–⑧原样（FUN_6f055410 tell 门 Storm!265 切桥/FUN_6f0552e0 尺寸站写向精读/
   arg3≠0 死支他机/Storm!253-271 侧语义/0xf7200081 空洞/色映射展开核逐站精读/32bpp 5B/px
   下游消费面/war3.mpq 319 名直取·双后缀消费面·FUN_6f6f0260 与 FUN_6f05 域两带分立）。
6. tr-asset 前沿行 L9 两处孤立字节（\x8f/\x8e·历史多字节分隔符损伤）＝登记在案，本窗 1:1 保形
   未修复（归对账/档务窗裁定是否修复）。

## 验证结果（实际输出·定向口径·全量未跑〔多窗口令〕）

- `cargo test --workspace --test tga_e0046 --test tga_engine_e0046`：tga_e0046 **8 passed; 0
  failed**（7→8·+1 新测）；tga_engine_e0046 **17 passed; 0 failed**（16→17·+1 新测）。
- 同域回归（同命令批跑）：motion_pathclose_e0250 **19 passed; 0 failed**（PathTextures 真档族经
  新 α8 门零回归＝语料兼容性实证）；loading_screen_e0165_e0238_e0338 **5 passed; 0 failed**；
  hud_minimap_click_r351 **3 passed; 0 failed**（TGA-FULL-W 轮记 6/6，现读 3/3＝套件内容他窗
  有变·零失败面与本窗无关）；evidence_index_format **6 passed; 0 failed**。
- `cargo check -p war3 --lib` EXIT=0 零警告；`cargo check -p war3 --test tga_e0046 --test
  tga_engine_e0046` EXIT=0。
- rustfmt --edition 2021 --check 三触面（src/tga.rs·两测试件）EXIT=0。
- 自检红 1 笔＝本窗测试钉值笔误（synth_32bpp_top_to_bottom_is_identity 断言 bgra[7] 实为行 0
  第二像素 α=0x42，0x77 在行 1 bgra[11]）真值修正后全绿——「自检红先核自己钉值」先例续证。

## 账目

- docs/evidence/e0046.md（消费注记·BLOBFILE 自落位前一刻 HEAD blob 混合行尾守恒·尾追加纯 LF·
  显式 --base）
- .zcode/plans/worldrender-parity-ledger.md（R130 节·BLOBFILE 自 HEAD blob 纯 LF 尾追加·显式
  --base；工作树 M 形态=RENDER-MTX5 陈旧基零触碰）
- docs/tracks/tr-asset.md（前沿行 1:1 锚替换·BLOBFILE 自 HEAD blob 纯 LF·孤立字节保形·显式
  --base）
- crates/war3/src/tga.rs＋crates/war3/tests/tga_e0046.rs＋crates/war3/tests/tga_engine_e0046.rs
  （LF）
- 本任务记录（新件 LF）
- 工作件 .local/tga_adj/（blob 构造件/扫描脚本残件）不入仓
- EVIDENCE.md/TRACKS.md 索引 token 零触碰；他窗在途件零触碰零代修零卷入

---

# R132 追节（2026-12-16·TGA-DECODE-ADJ-EV2 同窗自任接续微刀·调度续棒令）

## 目标

worldrender 台账 R130 沿留现读顺延第一未闭件＝沿留①「24bpp desc 低 4 位∈{1..7} 自证门拒面」
消费落码（同门零新证据·微刀形）。纯消费零 REA job 零新取证。

## 对账

fetch 后 origin/main=3a44610b（班中 MENU-TAILSWEEP-EV R440·BATTLE-CONT-EV R429 先落＝
menu/battle 域与本窗文件面零交集）；台账真身末节现读 R130 沿留①未被消费＝初取 R131＝提交前重 fetch 现读 RENDER-MTX6-EV（e0302 域）先落库保号 R131＝按「先落库保号、后到让号」改取 R132（零内容交集纯撞号·其节明注 TGA R130 沿留为 e0046/asset 份额零触碰）；
沿留②–⑥均非静态可闭件（按需零桥/Storm!401 沿留族/e0223③ 域窗/切桥·他机不取/档务窗）。

## 落码

- decode()（crates/war3/src/tga.rs）：R130 的 32bpp 专属门推广为 FUN_6f055a20 全形——
  `bpp−α==0x18` 唯一放行判据＋24bpp 低 4 位==8 矛盾归一形承载（引擎 0x8720012e 报告＋清声明
  后按 α0 装载·decode() 无报告通道按清声明后同形承载＝接受且 α=0xFF 输出一致）＋24bpp 低 4 位
  ∈{1..7} 拒（bpp−α∈{17..23}→0xf720007d 同码）。24bpp α8 形行为面正名（静默接受→矛盾归一形
  承载·输出零变化）。模块头/decode() doc 两处注记随改。
- tests/tga_e0046.rs：新测 synth_24bpp_self_check_faces（低 4 位∈{1,3,5,7} 四拒形＋α8 归一形
  接受 α=0xFF）；套件头注记随改。
- tests/tga_engine_e0046.rs：alpha_depth_self_check_faces 内嵌 +1 钉形（24bpp/α3→
  FormatSelfCheckFailed·引擎面同门）。

## 验证结果（实际输出·定向口径·全量未跑〔多窗口令〕）

- 定向套件＋同域回归（cargo test --workspace 六套件）：tga_e0046 **9 passed; 0 failed**（8→9）
  ＋tga_engine_e0046 **17 passed; 0 failed**＋motion_pathclose_e0250 **19/0**＋
  loading_screen **5/0**＋hud_minimap **3/0**＋evidence_index_format **6/0**。
- cargo check -p war3 --lib 零警告；rustfmt 三触面 --check 绿；零自检红。

## 沿留移交（R133 起）

R130 沿留②–⑥原样接转（②FUN_6f02f680/FUN_6f195900 装载体门形按需零桥／③色映射 α8 尾字节
Storm!401 归零语义／④FUN_6f193d20 32bpp 承载形·e0223③／⑤TGA-FULL-W 未决①–⑧·前两项
Storm!265 切桥/arg3≠0 死支他机不取／⑥tr-asset 孤立字节裁定档务窗）＝decode() 自证门面就此
全形闭＝本刀落库即收班不自任接续。

## 账目（R132 增量）

- docs/evidence/e0046.md（消费注记·追·BLOBFILE 尾追加纯 LF·显式 --base）
- .zcode/plans/worldrender-parity-ledger.md（R131 节·同口径）
- docs/tracks/tr-asset.md（前沿行 R131 置顶·R130 降前序·1:1 锚替换·孤立字节保形）
- crates/war3/src/tga.rs＋tests/tga_e0046.rs＋tests/tga_engine_e0046.rs
- 本任务记录追 R131 节
- 工作件 .local/tga_adj/（blob 构造件）不入仓
