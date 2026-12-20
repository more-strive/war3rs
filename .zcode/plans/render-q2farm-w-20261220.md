# 任务记录：RENDER-Q2FARM-W（render 台账 R255·对账核转窗）

- 日期：2026-12-20（GLM-5.3-Flash 派工窗）
- 会话：sess_4af68b6c-d57c-40dc-b3bc-2dbacf990c31
- 调度基点：HEAD=c531a614c（fetch 后 HEAD==origin/main 一致）
- 落库基点：提交前现读 HEAD（显式 --base）

## 目标（任务书原面）

消费 docs/tracks/tr-render.md 可写刀「q2 带农场静态拆卸链还原」（2026-12-19 R239
取证窗挂接·证据＝e0291 取证注记十一）：按 13/13 init 孪生表重建 q2 带农场 13 全局
静态对象的动态初始化/拆卸序＋SEH 拆卸体语义＋冲刷原语对 0x6f7947a0/0x6f7bc360。

## 对账定谳（开工第一步）

**任务面已被第 242 轮 RENDER-Q2TEARDOWN-W（f7f97b9cb）全额消费落码收口**——
tr-render 可写刀行现文已挂「已由第 242 轮 RENDER-Q2TEARDOWN-W 消费落码收口＝落码待验」
注记。按「范围已被并行窗消费」先例转对账核转窗，命中即引用即闭。

消费链逐项：

- **R242**（f7f97b9cb RENDER-Q2TEARDOWN-W）：`render/drawpass/q2_farm.rs` 新子模块＋
  `tests/drawpass_farm_e0291b.rs` 12/12＋同域六套件 72/0＋cargo check EXIT 0；
  13 体全表 Q2_FARM_SEH_BODIES＋布局恒等式 13/13＋farm_init_plan/farm_teardown_plan
  逐句对拍＋11 活体全局序＋冲刷原语/ctor/回调模型；e0291.md 消费注记五落档；
  可写刀行收口注落档。
- **R243**（af129cd4d RENDER-Q2TEARDOWN-EV）：R242 沿留未决 U2/U3/U5/U6 四件闭合
  （取证注记十四在档）；沿留移交①–⑨全归域窗/承原样（红线④：归某域窗的件不自取）。
- **R244–R254**（Q2LEASE-EV/EV2·LEASETASK-W·LEASEDEEP 系·LOCKDEEP 系·LOCKTAIL）：
  租约/锁域窗，与本面零交集（逐节 grep q2_farm/带农场/drawpass_farm 均零命中，
  仅 R246 租约消费窗触及 q2_lease 续面＝另一可写刀）。

## 机械复核（本窗现读实跑）

1. 开工 fetch：HEAD==origin/main==c531a614c（调度基点一致）。
2. 落库件在档机械核：git ls-files 命中 q2_farm.rs／drawpass_farm_e0291b.rs（R242）
   ＋q2_lease.rs／drawpass_lease_e0291c.rs（R246）。
3. 定向套件实跑：`cargo test -p war3 --test drawpass_farm_e0291b`＝
   **12 passed; 0 failed**（消费面现态机读复核闭合；TMP 指项目子目录）。
4. 「Q2FARM」台账/tr-render/origin git log 全库零占用＝无并行窗已做本面核转；
   「第255轮」台账零占用＝本刀取 R255。
5. ListSessions 并行窗现读：MENU-FLAPMODEL-W／MENU-FLAPWALK-EV／AUDIO-POOLDEEP-EV／
   BATTLE-SLOT5DEEP 续棒＋WATCHER——台账与文件面零交集。

## 证据 ID 与依赖

- 消费引用（零新 REA job·零新取证）：E-0291 取证注记十一（R239）＝任务面证据源；
  消费注记五（R242）＝消费落档；取证注记十四（R243）＝沿留未决闭合。
- E-0300 增补八十四 init 表（R242 已消费引用）；E-0231 §6-6／E-0341（eh 迭代器身份）。
- Game.dll 基准身份：sha256 前 8=e04d1716（尾段 0c3a）——本窗零取证零执行台，
  身份沿用 R242/R243/R246 各窗动前实跑一致记录（消费引用不重采）。

## 实现范围

**零行为改动**。零 crates、零共享证据档（docs/EVIDENCE.md／docs/tracks/tr-render.md／
docs/evidence/e0291.md）触碰——E-0291 开发列「农场拆卸链（12-20 R242）」与可写刀行
「落码待验」收口注既档，零增量。账目＝本台账 R255 节＋本任务记录。

## 未决项

- 零（本面对账闭）。消费窗沿留承 R243 ①–⑨原编号归各域窗；
  '.G'/'.I' 运行期可达性承原样归他机。
- 可写刀状态「落码待验」＝五层闸口原版一致性验收，非开发窗任务，按验收流程走。

## 验证结果

- 定向套件：`cargo test -p war3 --test drawpass_farm_e0291b`＝**12 passed 0 failed**
  （实际输出，消费面现态复核）。
- 全量未跑（多窗口令）。零新代码＝无 cargo check 触及面。
- 收尾 git status --porcelain 复核：本窗新增仅任务记录与台账增量，
  盘面他窗在途件（render sdbhost20 两 M／audio-hitcc M／q2sub tail ??）零触碰零卷入。

## 红线自查

零 War3.exe 启动/attach/运行期探针；零视觉判读/OCR/图像生成；写码窗零新 REA job；
零 unicorn/执行台；主目录 Git 操作走 sentinel --fix＋window_stage.py commit
（台账 BLOBFILE 等号形·显式 --base；禁 git add -A/裸 commit）；不强推。
