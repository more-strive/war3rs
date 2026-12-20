# 任务记录：RENDER-Q2TEARDOWN-W（render 台账 R297·对账核转窗）

- 日期：2026-12-21（GLM-5.3-Flash 派工窗）
- 会话：sess_00c7c10f-b23e-410d-bb61-3b0a8ee60abb
- 调度基点：HEAD=67f3fa6db（fetch 后 HEAD==origin/main 一致；首试代理 TLS eof 瞬态，直连重试通）
- 落库基点：提交前现读 HEAD（显式 --base）

## 目标（任务书原面）

消费 docs/tracks/tr-render.md 可写刀「q2 带农场静态拆卸链还原」（2026-12-19 R239
取证窗挂接·证据＝e0291 取证注记十一）：按 13/13 init 孪生表重建 q2 带农场 13 全局
静态对象的动态初始化/拆卸序＋SEH 拆卸体语义＋冲刷原语对 0x6f7947a0/0x6f7bc360。
另按任务书「开工第一步·对账」核查前身 q2sub 窗（疑死窗）现态与留盘件。

## 对账定谳（开工第一步）

**任务面已被第 242 轮 RENDER-Q2TEARDOWN-W（f7f97b9cb）全额消费落码收口**——
tr-render.md 可写刀行现文（本窗 python 字节级现读）已挂：
「〔已由第 242 轮 RENDER-Q2TEARDOWN-W 消费落码收口＝落码待验（2026-12-20·
`render/drawpass/q2_farm.rs` 新子模块＋`tests/drawpass_farm_e0291b.rs` 12/12＝
13 体全表＋布局恒等式＋init/拆卸序逐句对拍＋11 活体全局序〔E-0300 init 表查表〕＋
冲刷原语/ctor/回调模型——e0291.md 消费注记五·台账 R242）〕」。
按「范围已被并行窗消费」先例转对账核转窗，命中即引用即闭。

消费链逐项：

- **R242**（f7f97b9cb RENDER-Q2TEARDOWN-W）：q2_farm.rs 新子模块＋drawpass_farm_e0291b.rs
  12/12；13 体全表 Q2_FARM_SEH_BODIES＋布局恒等式＋farm_init_plan/farm_teardown_plan
  逐句对拍＋11 活体全局序＋冲刷原语/ctor/回调模型；e0291.md 消费注记五落档（本窗
  grep 命中节头「消费注记五（2026-12-20 RENDER-Q2TEARDOWN-W 消费窗·render 台账
  R242·纯消费零新 job）」）；可写刀行收口注落档。
- **R243**（af129cd4d RENDER-Q2TEARDOWN-EV）：R242 沿留未决 U2/U3/U5/U6 四件闭合；
  沿留移交①–⑨真身现读＝①④租约域窗·③锁域窗·⑤声域窗·⑥他机·⑦menu 域窗·
  ⑧归属窗·⑨承原样——全归他窗（红线④不自取）；其中①②③④⑧已被 R244
  （9c40e296a RENDER-Q2LEASE-EV）消费。
- **R255**（61073e85b RENDER-Q2FARM-W）：同一任务面已零行为核转收班在档＝本刀为
  同面二次重复派工的对账核转。
- **R256–R296**：台账逐节 q2 扫描十二处命中全为避让/引用语境＝本面零新沿留＝
  无新节沿留未覆盖的余项。

## q2sub 前身窗核查（任务书指定）

- ListSessions：sess_59bafa5b（RENDER-Q2SUBMIT-EV）status=unknown·updatedAt
  2026-12-19T18:19Z（两日陈旧·非在跑）；R244 台账节头既裁「死窗接替〔前身
  sess_59bafa5b RENDER-Q2SUBMIT-EV 判死零产出零撞车〕」＝判死在档。
- git log --all --grep=q2：q2sub 零落库（其面由 R244 接替落库）。
- 留盘件 .local_q2sub_ledger_tail.txt（仓根 ??·1023B）＝只读核＝「SECTION LINES: 12
  --- from 沿留移交 to end ---」＋R243 沿留段切片＝死窗的台账尾构造快照，
  非行为产出；其载沿留项与台账 R243 节真身一致且全归域窗/他机＝零可收编，
  维持零触碰。
- 盘面其余归属不明件（.zcode/plans/audio-bcdd2-ev-r131／audio-chdfield-ev-r130 两
  ?? 目录、evidence/parsers/probe_render_stormbody_ev.py＋evidence/summaries/
  render-stormbody-ev.txt 两 ?? 件、sdbhost20 系三 M 件）＝他窗在途或死窗残留，
  零触碰零卷入。

## 机械复核（本窗现读实跑）

1. 开工 fetch：HEAD==origin/main==67f3fa6db（调度基点一致）。
2. 落库件在档机械核：git ls-tree HEAD 命中 q2_farm.rs（blob 3b3be90045a86f04…）／
   drawpass_farm_e0291b.rs（blob 03d57f101fbcfbf4…）。
3. 定向套件实跑：`cargo test --workspace --test drawpass_farm_e0291b`＝
   **12 passed; 0 failed; 0 ignored; EXIT=0**（消费面现态机读复核闭合；日志
   .local/q2teardown-w-recon/test_farm.log）。
4. 「第297轮」台账/tr-render 零占用＝本刀取 R297（台账末节现读第296轮顺延；
   git log 13 处 R297 命中＝R296 等窗「沿留移交（R297 起）」沿留指针＝引用非占号）。
5. ListSessions 并行窗现读：仅 sess_1f10d4d6（render 线取证异面·updatedAt≈1 分
   ＝在开发）与本面零交集；其余 render 窗 idle 陈旧。
6. sentinel：clean（index == HEAD tree）。
7. Game.dll sha256 动前实跑＝
   e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a＝基准一致。

## 证据 ID 与依赖

- 消费引用（零新 REA job·零新取证）：E-0291 取证注记十一（R239）＝任务面证据源；
  消费注记五（R242）＝消费落档；R243 取证注记十四＝沿留未决闭合（引用级）。
- Game.dll 基准身份动前实跑一致（本窗零取证零执行台，仅哈希复核）。

## 实现范围

**零行为改动**。零 crates、零共享证据档（docs/EVIDENCE.md／docs/tracks/tr-render.md／
docs/evidence/e0291.md 零触碰——可写刀行「落码待验」收口注、E-0291 行 R242 token、
消费注记五均既档零增量）。账目＝本任务记录（工作树形）＋台账 R297 节
（BLOBFILE 自 HEAD blob（67f3fa6db）纯 LF 尾追加·显式 --base）。

## 未决项

零（本面对账闭）。消费窗沿留承 R243 ①–⑨原编号归域窗/他机（红线④不自取）；
'.G'/'.I' 运行期他机承原样。

## 验证结果（实际输出）

- 定向套件：cargo test --workspace --test drawpass_farm_e0291b＝
  `test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out` EXIT=0。
- **全量未跑（多窗口令）**。
- 本刀零行为零码，无触及码面，无 cargo check 项。
