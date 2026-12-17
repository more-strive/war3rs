# RENDER-GEOS-EV 任务记录（render worldrender 台账 R156·2026-12-17）

## 目标

E-0288（docs/evidence/e0288.md）「边界沿留（未决，不落码）」节未决④⑤⑥取证班：
④ CGeosetData 生产对象身份（沿留所引 FUN_6f131320/6f13b940 callers 空＝缺构造
调用与身份依据）⑤ CGeosetData+0x90/+0x94 写站 ⑥ cf20（FUN_6f12cf20）四邻站
own-body；顺带核转 e0303 未决①⑥指针（有实锚则核转、无实锚登记悬空不取）。
纯取证零码；REA 桥状态开工自核（本窗全程未投 job＝零桥 capstone＋PE 直读通道）。

## 证据 ID 与资源/REA 依赖

- 消费既档（引用不重证）：E-0285②③（FUN_6f1216a0=CGeosetData ctor RTTI、
  FUN_6f131320 全尸 10941B、FUN_6f13b940 全尸 7082B）、E-0223⑤（FUN_6f126250
  体转录含 cf20 站）、E-0235⑧/E-0252⑦/E-0303 L152（FUN_6f12a6a0 callers 恰四
  站）、E-0303 L220/E-0304⑬（FUN_6f131320 唯一调用点 0x6f13442b∈FUN_6f134280）、
  E-0234（FUN_6f13beb0＝MDL 条带一次性提交+6f13b940 提交+6f1249d0 析构）、
  E-0231（TAllocatedHandleObject<CGeosetData> vft 0x6f9616dc）、E-0303 第 47
  轮运行期 fmt 观测面＋第 52 轮现行未决②实锚（FUN_6f13c1b0/FUN_6f13c270/
  0x6f1241ab/0x6f1258db）。
- 本刀新证据：零桥 capstone＋PE 直读（probe_e0250e_bodies.py 工具链＋自建
  探针 evidence/parsers/probe_render_geos_ev.py）；零 REA job。
- 基准哈希：Game.dll sha256 e04d1716…d0c3a（探针 S0 断言，开工实测同值）。

## 对账与号位

- 开工 fetch：HEAD=b35451a9（origin/main 当时=26d838d3；本地含姊妹窗
  RENDER-SKIRT-EV R155 已落库未推笔）。台账真身末节现读 R155＝取号 R156。
- 班中重 fetch：他窗三笔先落——f22b354e（DOTA-CINEGATE-W·battle 台账 R468，
  battle 域与 render 三共享档零交集）、d93f5625（姊妹窗收班注记，仅其任务记录
  单件）、2eb97cd0（MENU-MEASURE-EV 续棒七·menu 台账 R464，menu 域与 render
  三共享档零交集；三共享档 blob 哈希在 f22b354e/2eb97cd0 两 HEAD 全 SAME 实证
  ＝已构造 blob 内容有效换基重试）。构造 blob 基点=2eb97cd0（提交前一刻现顶），
  显式 --base。
- 任务面未被消费：E-0288 沿留④⑤⑥全库零在档（三邻站 own-body 仅站地址）＝
  空洞成立。

## 定谳（详见 e0288.md 增补节·事实④⑤⑥）

1. **④身份翻面**：FUN_6f1216a0（CGeosetData ctor）callers 恰 3 站＝0x6f1262bf
   ∈FUN_6f126250（既档）＋0x6f1313b9∈FUN_6f131320（新）＋0x6f13b9dd∈FUN_6f13b940
   （新）；FUN_6f131320 callers 恰 1＝0x6f13442b∈FUN_6f134280（e0303 既档真字节
   复核一致）；FUN_6f13b940 callers 恰 2＝0x6f13c0e8/0x6f13c101 均∈FUN_6f13beb0
   （早退支直调/正常支经 FUN_6f13b2b0 局部拷贝→6f1249d0 析构）；两生产路同构形
   （0x6fbc6a8c 池→CGeoset〔0x6f96170c vtable=.?AVCGeoset@@ RTTI 直证〕→
   0x6fbc6a78 池→ctor）。cf20 callers 恰 5 站真字节全复核命中（raw 表零假阴性）。
2. **⑤写站谱**：模型带 +0x90/+0x94 disp32 写站恰 11，CGeosetData 宿主＝ctor
   零清两站（0x6f1216f8/0x6f121702）唯二，余 9 全跨类噪声（CModel ctor/CWorld
   Objects ctor/bit2 位旗/FUN_6f130cd0/FUN_6f13b2b0，RTTI 一一正名）；lea
   reg,[X+0x90] 引用送达全 .text 恰 1（0x6f85fe57，非容器助手）；对照组 +0x8c
   有送达站 0x6f13ba0f→FUN_6f12d710＝送达机制存在而 +0x90 无站；消费侧全只读
   ⇒ 渲染侧 LAYS 趟容器带静态非零写站全库缺位＝装载侧共享直用设计、渲染侧
   构造链不填充带。
3. **⑥邻站 own-body**：FUN_6f121420 44B 带拷薄壳/FUN_6f12c730 resize 体
   （#401/#403/#405＋0x2c 条目环）＋FUN_6f12cbb0 ensure_capacity 助手/
   FUN_6f13b530 28B 同址门薄壳/0x6f126250 站引用 e0223⑤；1420/b530 零 E8＋
   E9/imm32/vt 四通道零＝死码候选。
4. **e0303 指针核转（零取证）**：沿留②→第 52 轮现行未决②实锚；沿留③→
   第 47 轮观测面闭＋静态源仍未锚。

## 实现范围

纯取证零 crates。账目＝docs/evidence/e0288.md（增补节·BLOBFILE 自 f22b354e
HEAD blob 纯 LF 尾追加）＋.zcode/plans/worldrender-parity-ledger.md（R156 节·
同通道）＋docs/tracks/tr-render.md（前沿行第 156 轮置顶·R155 降前序·第一条
前沿行动态锚 1:1 前插·LF 行数+1）＋evidence/parsers/probe_render_geos_ev.py
＋evidence/summaries/render-geos-ev.txt 两新件＋本记录新件。EVIDENCE.md/
TRACKS.md 索引 token 零触碰。他窗在途件（盘面 M 面：crates/war3/src/game_hud/
minimap.rs＝DOTA-NORMBOX-W 并行窗等）零触碰零代修零卷入。

## 验证结果（实际输出）

- 探针 `python -I evidence/parsers/probe_render_geos_ev.py`：
  **SUMMARY 38/38 PASS 0 FAIL**（S0 sha 门＋D1 邻站/助手/农场 12 检＋D2 E8
  全谱五检＋beb0 两支四检＋D3 写站谱六检＋D4 生产路同构两检＋D5 RTTI 五锚
  两检＋D6 核转三检＋D8 vt 零一检）。
- `--write` 双跑同哈希 sha256 8185d333ee8e62970a63cc08ee682143f470eab9b47e
  f938b0de73c25bf40f3c；`--check` 复跑 MATCH。
- 自检红两轮全自身面：fieldscan 文本解析把读站误计＝改 capstone detail 写态
  操作数；ins_map 起点切在指令中间＝移真实指令边界；0x10 窗截断尾指令＝扩
  0x14。机器读数为准，钉值零改动。
- 纯取证零码：cargo 门不适用；**全量未跑（多窗口令）**。

## 未决项（沿留移交·第 157 轮起）

1. doc 侧宿主类归属（构建体 [esi+8]→[eax]→+0xc 链对象·+0x90 带装载侧填充方
   ＝0x6f1313fb 读站上游）＝模型装载域窗。
2. FUN_6f13b2b0 结构拷贝体宿主类 RTTI＝按需。
3. FUN_6f121420/FUN_6f13b530 间接调用机制（若非死码）＝e0303 未决7 同类。
4. e0303 第 52 轮现行未决②四体细面＝其域窗。
5. R155 沿留①–⑦原样。
## 收班（2026-12-17 22:56）

- 提交 57d14113（六件：e0288 增补节/台账 R156/tr-render 前沿行/探针/摘要/本记录）
  已 push，HEAD=origin/main=57d14113 核齐。
- 三共享档盘面 M＝BLOBFILE 提交不回写工作树的已知形态（HEAD blob 已含本窗增量，
  盘面停留旧检出形），沿先例留盘面不代修不 restore；其余 M/??（audio/battle/menu
  台账、e0213/e0224/e0294/e0331、tr-audio/tr-battle/tr-glue、minimap.rs、normbox
  三新件）＝他窗在途，零触碰。
- 自任接续评估＝不接续：tr-render 可写刀行无新未消费写码件；沿留①＝装载域窗/
  ②按需/③e0303 未决7 同类/④其域窗/⑤R155 原样＝无可独立闭合件；深夜 22:56
  （会话卸载模式时段）＋单窗额度令。本刀落库即收班。
