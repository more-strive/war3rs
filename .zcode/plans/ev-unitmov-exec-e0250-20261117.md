# E-0250 增补二：单位运动执行链 tailchain 取证（2026-11-17）

目标：解除 `UnitCommandRuntime::tick` 只返回 Pending 的关键阻塞——纯取证窗（零写码、零原版启动、零 attach、零视觉识别）。五面：泵观察者身份/注册边/消费入口；0xd019c 到期调度·重臂·管理器步进；运动中段·尾乘减法·软浮点精确原语；位置双域同步·写位·通知序；stop/hold·取消·替换·零速·到达分叉。

证据：E-0250（主班+增补班 dump 全复用）、E-0261、E-0262 未决①、E-0231 事实G/walker 族、E-0101/E-0102/E-0178 fire 链机制、closeout-three-windows-20261117（撤除未证合成清单）。Game.dll sha256 `e04d1716…0c3a` 开工复核吻合；开工基 b54e8c05。共享热桥 driver 24588（4 job 串行零 isError 零切目标零 --stop）。

REA 依赖：`evidence/jobs/job-e0250-d{1,2,3,4}-*.json` + raw ×4（哈希见 e0250.md 增补三账本）；汇总探针 `evidence/parsers/probe_e0250d2_summary.py`（72 调用 subject 断言全过，双跑同哈希 `9bfb7005…`）；摘要 `evidence/summaries/e0250-tailchain.txt`；dump `evidence/parsers/_dump/e0250-d1/`。

## 交付要点（全档见 e0250.md 增补三）

1. 软浮点 ABI：mul/sub/rcp/sqrt/int→f32 全 asm 转录；截断式无 IEEE 舍入；rcp 表 0x6f952fc0 8KB。
2. 步进全式勘正三则：OUT_A=comp+0x38（{D6a4c·p5·speed·inv, dz·inv−D6a4c·p5·speed}）≠OUT_B（速度向量）；inv=rcp(OUT_C)；夹取帽经 DAT_6fbb81d8 减法。禁复活的合成（方向×速度×夹取/OUT_A=OUT_B/宿主 sqrt/零速吸附猜测）维持禁令——现已有真式可依。
3. 重臂=FUN_6f11dfc0（due=[queue+0x40]+max(t,1e-4)）；节点类 NIpse::CSiRequest<CPrBehavior,J>；FUN_6f106520=快照。walker ABI 钉死（this=EDX、暂停门、carry 容差 2.13e-6）。
4. 0xd019c 链全闭：FUN_6f6b2480（计数/进度 eps/自带回调对）→FUN_6f6b6700→FUN_6f773bf0（this=对象+0x78；地图域钳制+五 clamp；handle 双臂）→fba0/FUN_6f11fde0→FUN_6f039010(0x40190065,0xd019c,id)。三键共用发射体，与 E-0261 下单带 callers 对合。
5. 位置双域（R-UC-4 解锁）：现行位=帧对齐外插（{锚x,帧u32}+{锚x,锚帧,速率}）；对解=基点+方向参数化；写=仿射 [0x78]+=[0x80]·syn+dx；速度装位/清零写；FLT_MAX 钉值。
6. 观察者身份：fire 宿主=逐发送者玩家记录（env+slot·0x304），观察者对=记录+4/+0x10；CNetObserver 族 RTTI=孤儿（双窗零命中负观察）；注册站沿留⑱。
7. stop/hold/取消/替换：stop 真执行边仍未闭（行为带逐句沿留）；FUN_6f673200=池化事件构造全读；零速=门 1 零臂（零元 cell 值）；到达=双门（|v|<9.77e-4 吸附 + [obj+0xb4] 计数归零→vt+0xa8）。

## 输入→公式/判据→输出→调用序（消费窗速查）

- 步进：`{dx,dy,dz}, speed, p5, D6a48, D6a4c, 零元` → 门序（speed≤零元→零臂；speed²·D6a48>dx²+dy²→零臂）→ `OUT_B=Δ·rcp(dist/speed)`、`OUT_A` 两输出式、`OUT_C=dist/speed`。
- 夹取：`t=min(min(OUT_C, [queue+0x48]−D81d8), *p4)` → 施加序（预步清零写→读对解→delta 三槽→步进→夹取→|v|/角度→吸附臂）→ 重臂+速度写+旗。
- 写位：`(prov, {dx,dy})` → `syn=外插读` → `[0x78]+=[0x80]·syn+dx；[0x7c]+=[0x84]·syn+dy` → 派发对+vt 槽21（flag≠0）。
- 时基：queue.last(+0x40)/next-due(+0x48)/serial(+0x50)；BSS 零元/步长 cell 运行期值=显式供给。

未决项：新沿留⑰延迟对象类名（表窗无 COL）、⑱观察者注册站、⑲锚/帧更新写方、⑳6f10ce30/6f11f460/6f11f480/6f10c690 域语义+行为解算内层+停走执行边；沿留⑫（计数写方）维持；R-UC-1/2/3、R-UM-1/4/5、R-PG-1 沿留。

实现范围：纯取证零码——仅 `docs/evidence/e0250.md`（增补三）、`docs/EVIDENCE.md`（E-0250 行增补段+1 token ≤50 字）、`docs/TRACKS.md`（收班行）、`evidence/{jobs,raw,parsers,summaries}` d1..d4+两探针+dump、本记录。不触 crates/、不触他窗在途文件。

验证结果（2026-11-17 实测）：
- `./war3rs.ps1 test` exit 0：246 套件 ok、**2384 passed / 0 failed**（含 evidence_index_format 索引纪律回归）；日志 `D:/Temp/war3rs-e0250d-test-20261117.log`。
- `./war3rs.ps1 build` exit 0：workspace release Finished；日志 `D:/Temp/war3rs-e0250d-build-20261117.log`。
- 汇总探针双跑同哈希 `9bfb7005d3815d127d06375af2888c8384d5e6987d4ed7c9f00d01e1db256061`；72 调用 subject 断言全过零 isError。
- 纯取证零码：未触 crates/、未启动原版、零 attach、零视觉识别；不自动提交。
