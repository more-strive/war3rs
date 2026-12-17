# RENDER-GEOS2-EV 任务记录（render worldrender 台账 R157·2026-12-17 续棒）

## 目标

调度续棒令：R156 沿留③「FUN_6f121420/FUN_6f13b530 间接调用机制（若非死码）＝
e0303 未决7 同类」取证（零桥 capstone·查库先行），顺带② FUN_6f13b2b0 结构拷贝体
宿主类 RTTI（按需件自判）；①＝模型装载域窗、④＝e0303 域窗、⑤R155 沿留不自取。
纯取证零码；零 REA job。

## 证据 ID 与资源/REA 依赖

- 消费既档（引用不重证）：E-0288 增补（本窗 R156 事实④⑤⑥·四通道零既钉）、
  E-0303 未决7（callers-empty 九站＝a6a0 系已由真字节通道翻面 e0235⑧/L154
  勘正·本窗两件为独立同类面）、e0234（6f13beb0 提交/6f1249d0 析构既档）、
  e0231（G_ u16 标签 0x6fb7e030 既档）、E-0285③（6f13b940 assert 门/ESI 簇
  既档）、E-0324 静态工具链（load_pe/va2off）。
- 本刀新证据：零桥 capstone＋PE 直读（probe_e0250e_bodies.py 工具＋自建探针
  evidence/parsers/probe_render_geos2_ev.py）；零 REA job。
- 基准哈希：Game.dll sha256 e04d1716…d0c3a（探针 S0 断言同值）。

## 对账与号位

- 开工 fetch：HEAD=origin/main=5d34d6c2（本窗前刀 R156+收班节已推）＝台账真身
  （HEAD blob 2301 LF）末节现读 R156＝续棒取号 R157 零撞号。
- 台账盘面 M＝BLOBFILE 不回写工作树已知形态（真身走 HEAD blob 现读）。
- 任务面未被消费：e0288/e0303 邻接间接调用面全库零在档＝空洞成立。

## 定谳（详见 e0288.md R157 增补节）

1. **③死码定谳升级（九通道穷尽）**：R156 四通道（E8/E9/imm32/vt）＋本刀五
   通道＝_RDATA 0x920B 全解析无 CFG 条目（浮点常量表）＋LoadConfig 无
   GuardCFFunctionTable（仅 cookie 0x6fb6a774 既档对合＝CFG 关闭）＋导出表
   唯一 GameMain→0x6f0297d0＋全文件六节 literal dword 零＋TLS 目录缺位
   ⇒ FUN_6f121420/FUN_6f13b530＝全静态引用零＝**死码定谳（静态面）**＝
   沿留③闭合（非间接调用机制，是零引用死码；e0303 未决7 同类面收束）。
2. **②宿主判读闭合（判读级）**：FUN_6f13b2b0 callers 恰 2＝0x6f13bf10∈
   6f13beb0＋0x6f823888∈**FUN_6f823800**（源结构数组 resize 体：条目步
   **0xc8 精确**、收缩逐条目 6f1249d0 析构、cap==8 内联→#401(0x6fb7f9e0
   标签)、增长逐条目 6f13b2b0 拷贝→6f1249d0 原位析构＝copy-swap 搬移环）；
   FUN_6f1249d0＝配对析构体（+0xb8/+0x88/+0x78/+0x68(G_ u16 既档标签)/
   +0x58/+0x48(+0x40==1 门·PTYP 容器)/+0x38 域谱与拷贝构造 1:1 对合）＋
   子群 assign（6f13aee0 dst+0x30/6f13b460 dst+0x40＝+0x40..0x70 子群/
   6f13d3c0 dst+0xb0）⇒ **源结构类＝0xc8 大小 Tempest POD 聚合**（拷贝构造/
   析构/resize 三件套·无 vtable＝RTTI 结构性无锚负结论·类名不可判沿留）
   ＝6f13beb0 this＝6f13b940 转换源＝6f823800 容器条目三位一体＝MDL geoset
   解析源结构（doc 源 geoset POD 类）。
3. **新沿留锚**：0x6f124ad0 大析构体候选（域 +0x168/+0x14c/+0x128/+0x10c…
   与 CGeosetData 布局对合＝CGeosetData dtor 候选）＝域窗按需；
   FUN_6f823800 callers 恰 6 全 0x6f82 带（doc 源结构容器宿主域）＝装载域窗；
   FUN_6f13beb0 caller=0x6f13b68d 单站（e0234 既档复核一致）。

## 实现范围

纯取证零 crates。账目＝docs/evidence/e0288.md（R157 增补节·BLOBFILE 自落位
前一刻 HEAD blob 纯 LF 尾追加·显式 --base）＋.zcode/plans/worldrender-parity-
ledger.md（R157 节）＋docs/tracks/tr-render.md（前沿行第 157 轮置顶·R156 降
前序·第一条前沿行动态锚 1:1 前插·LF 行数+1）＋evidence/parsers/
probe_render_geos2_ev.py＋evidence/summaries/render-geos2-ev.txt 两新件＋本
记录新件。EVIDENCE.md/TRACKS.md 索引 token 零触碰＝crates/ 零触碰＝他窗在途
件零触碰零代修零卷入＝工作件留 .local/render-geos2-ev/ 不入仓。

## 验证结果（实际输出）

- 探针 `python -I evidence/parsers/probe_render_geos2_ev.py`：
  **SUMMARY 19/19 PASS 0 FAIL**（S0＋D1 九通道七检＋D2 宿主判读七检＋D3 新
  沿留三检）。
- `--write` 双跑同哈希 sha256 5f305ae08ae8ded67d7f432bb294d309a57c5cc71c837
  89777bb8949e887cf2b；`--check` 复跑 MATCH。
- 自检红两轮全自身面（ch7 nm 串址错位 5B＝修 0xB549FB／resize/subassign 两窗
  截断＝扩 0x90·0x18／GameMain VA 手读错位 0x297d00→真值 0x297d0＝机器读数
  为准修钉值）。
- 纯取证零码：cargo 门不适用；**全量未跑（多窗口令）**。

## 未决项（沿留移交·第 158 轮起）

1. doc 侧宿主类归属（R156 沿留①原样）＝模型装载域窗。
2. 0xc8 POD 类名（无 RTTI 锚·不可判＝开放沿留）；FUN_6f823800 六 callers 全
   0x6f82 带（doc 源结构容器宿主域）＝装载域窗。
3. 0x6f124ad0 大析构体候选体级（CGeosetData dtor 候选）＝域窗按需。
4. 6f1249d0 三模型带站（0x6f123b75/0x6f1245f8/0x6f125e96）宿主＝按需。
5. e0303 第 52 轮现行未决②四体细面＝其域窗；R155 沿留①–⑦原样。
## 收班（2026-12-17 续棒·23:1x）

- 提交 623f94c4（六件：e0288 R157 增补节/台账 R157/tr-render 前沿行/探针/摘要/
  本记录）已 push，HEAD=origin/main=623f94c4 核齐。班中 bf9c5e35（menu 域）先
  落一笔＝零交集换基重试一次成功。
- 三共享档盘面 M＝BLOBFILE 不回写工作树已知形态（HEAD blob 已含本窗增量），
  沿先例留面不代修；其余 M/?? 全他窗在途零触碰。
- 自任接续评估＝不接续：沿留①装载域窗/②装载域窗/③域窗按需/④按需/⑤其域窗/
  ⑥R155 原样＝无可独立闭合件；深夜时段（会话卸载模式）＋单窗额度令。本刀落库
  即收班。
