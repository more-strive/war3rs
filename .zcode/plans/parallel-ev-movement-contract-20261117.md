# parallel-ev-movement-contract-20261117（单位移动子系统契约取证窗·任务记录）

## 目标

为真正的单位移动建立可执行契约，替代 `world_runtime/pathing.rs`/`movement.rs` 只能 Pending/Unsupported 的边界；本窗零写码（不改任何行为代码）。围绕一个单位、一个明确目标点形成闭包：选择族 0x16/0x17、订单 0x10/0x11、WPM/W3E 格映射、移动更新挂点、路径查询、速度来源、碰撞/取消/排队——按子系统整面查库+批量取证。

## 证据 ID

- **E-0250（新档，本窗产物）**：`docs/evidence/e0250.md`——订单下发链/单位位置·速度域/世界→格映射/可走性格面/选择族 ArrayPrep/0x11 wire 勘误/契约四件套/验收向量 V1..V8/沿留①..⑩。
- **E-0210 勘误候选回写**（归属段）：0x11 wire=22B（表3 勘误坐实）+未决④读侧收口（0x16/0x17 ArrayPrep）。
- 在库引用（零重证）：E-0210/E-0211/E-0212/E-0213/E-0229/E-0231/E-0241。

## REA 依赖

12 job 18 raw（`evidence/jobs/job-e0250-mov-*.json` + `evidence/raw/out-20261117*-mov-*.json`，哈希账本=摘要【〇】）；共享热桥 driver 24588，零 isError 零切目标；在库 raw 复用三份（e0210-e-readers/e0210d18-serializers/e0212g）。目标哈希开工 sha256sum 复核吻合 `e04d1716…0c3a`；探针每 raw subject.digest 断言同值。

## 产物

- 摘要：`evidence/summaries/e0250-mov-contract.txt`（双跑同哈希 `21d75e096415053d53114dcce4666ab07f8b632b2b1e8a4c45fd48b58daa3db8`，29561B）；生成器 `evidence/parsers/probe_e0250_mov.py`（python -I）。
- 体级 dump：`evidence/parsers/_dump/e0250-mov-*`（18 目录）+`e0250-sel`（复用 raw 提取）。
- 详情档：`docs/evidence/e0250.md`（含最小接口契约 C1..C4、更新序、验收向量 V1..V8、沿留①..⑩）。
- 登记：`docs/EVIDENCE.md` E-0250 行（245 条）；`docs/TRACKS.md` TR-BATTLE 范围行+挂号行；`docs/evidence/e0210.md` 勘误候选段。

## 未决项

沿留①..⑩ 详列 e0250.md（观察者中段管道①/全 A* ②/wpm 装载体③/wpm↔位面直证边④/发送体尾 dword⑤/步进公式⑥/逐帧分派边⑦/订单串名表⑧/队列计数逐槽⑨/运动组件字段全表⑩）。运行期值类（X0/Y0、钳制全局对、阈值 DAT_6fbc6a48、格表基）已逐项标注他机验证输入（验收向量 V 系），归他机 harness。

## 实现范围

零 src 改动（红线：本窗=取证+契约）。`world_order.rs` 0x11 编码 8B→22B 修正与 `netcmd.rs` payload_min_size 行=受影响面，归后续写码窗；world_events 两项 Unsupported→Pending 的三态表更新归消费窗执行。

## 验证结果

- 探针双跑同哈希（18 raw 组全覆盖断言+锚断言全过）。
- `cargo test -p war3 --test evidence_index_format` → 5/5 绿（索引行列字数纪律）。
- 零 cargo 触面（无行为码改动，无需 check/test 同域回归）。

## 让号经过（撞号裁决，2026-11-17）

本窗首批产物 10:16 落盘时以 E-0249 命名；收尾提交前核工作树发现并行窗 ev-scene-chain-20261117 的取证产物 09:41 已先以 E-0249 落盘（`evidence/jobs/ev-scene-chain-20261117_a-terrain-world.json`，探针 10:29 自称「E-0249 场景纵向链」）且两窗均未提交。按「撞号按先认领/先提交保号、后到让号」惯例（docs/evidence/_migration-20261111.md），**本窗让号 E-0249→E-0250**：详情档/jobs/_dump/摘要/探针/索引行/TRACKS/任务记录全量改名（raw 为 spool 原名不含号，不动）。让号后摘要重生成双跑同哈希 `5e8572f33c6960f07e51a8228058fa3f4412a2a40c3c8294e943a74966d539f4`；evidence_index_format 复跑见下。两窗面互补零冲突（scene-chain=w3e 读侧原点双浮点/高度采样；本窗=订单链/单位域/格查询/速度）。
