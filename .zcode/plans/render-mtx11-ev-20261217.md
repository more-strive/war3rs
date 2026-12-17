# RENDER-MTX11-EV 任务记录（render 线取证窗·接棒判死窗 RENDER-MTX10-EV·纯取证零码）

> 本窗＝ZCode 派工体系窗（非 Codex）·模型 GLM-5.3-Flash·会话 sess_ec22cf4f·2026-12-17。
> 状态：**对账核转收班**（任务面已被调度另派的接棒窗 RENDER-MTX12-EV／MTX12b-EV 全额消费＝零新轮·零共享档触碰·零行为改动）。

## 目标

原任务面＝第 133 轮沿留③（＝第 135 轮沿留①）轨挂载族 24 体逐体体级转录（零桥 capstone）＋caller 站复核；余量件＝「0x6f7863a0 全形」。纯取证零码：零 crates、零 REA job（桥冷走零桥通道）、零 War3.exe 启动/attach、零运行期探针、零视觉判读。开工后本窗被判死并由调度另派接棒窗，任务面在接棒窗落库 ⇒ 本窗按任务书条款转对账核转。

## 开工对账（本地时间 UTC+8）

- **04:05 首段**：fetch 后 HEAD＝origin/main＝`e0977e75`＝任务书调度基点（零前移）。前身窗 sess_327e647a（RENDER-MTX10-EV）＝ListSessions 命中＋ReadSession(summary) 直核＝**status=unknown·updatedAt 2026-12-16T17:55:19Z（01:55 本地）·任务面零落库**＝死窗成立（updatedAt 停滞 2 小时＋git log 对任务面零提交）。其留盘件：`.local/render-mtx10-ev/`（recon1–3 侦察脚本与输出、gen_probe.py、半成探针模板 probe_template.py）＋未跟踪任务记录 `.zcode/plans/render-mtx10-ev-20261217.md`（「进行中」态 32 行）；`evidence/parsers/` 下无 MTX10 探针落位。台账末节现读第 135 轮（MTX9）⇒ 本窗当时拟取 R136（未动笔、未登记）。
- **基准哈希**：Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`／War3.exe `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`（python hashlib 实算双合）。
- **桥态自核**：`node D:/tools/rea-snapshots/rea-job.mjs --status`＝驱动未运行／Ghidra 桥冷／队列 40 ⇒ 零桥 capstone 通道零 REA job。
- **本窗卡批**：调度侧观测（MTX12 任务记录与 R136 承接行所载）本窗 status=needs_attention·executionId=runtime_command_115·updatedAt 2026-12-16T21:04:14Z（05:04 本地）＝卡在一条待批准执行上（哈希/桥态自核或查库扫描两条之一，本窗无法分辨）；**07:16 本地续跑**（本窗 `date` 实测）。卡批期间（约 2 小时 12 分）任务面零落库。
- **卡批期间落库（他窗）**：`082e4eb0`（06:09·RENDER-MTX12-EV·台账 R136·事实 73–76）＋订正笔 `a167ed52`（06:11）＋`16f8adc9`（06:34·RENDER-MTX12b-EV·台账 R137·事实 77–79）。
- **07:16 续跑后**：fetch 后 HEAD＝origin/main＝`bbc6a815`（AUDIO-CALIST-EV）；台账末节现读第 137 轮；MTX12 窗 sess_debfbb8b＝status=idle·updatedAt 2026-12-16T22:36:18Z（06:36 本地）＝已收班。MTX12 提交说明与 R136 承接行明记其接棒的判死窗即本窗（sess_ec22cf4f），并已向本窗排入核转通知。续跑后首件即查库扫描，扫描命中 `probe_render_mtx12_ev.py`／e0302.md 第 1011 行以降新行才发现前移——**复活窗的开工基点快照是陈旧地图**，git 写操作前已重 fetch＋现读台账末节。

## 对账核转结果（任务面 vs 现库）

| 任务面件 | 现库消费处 | 裁定 |
| --- | --- | --- |
| 主件：R133 沿留③ 24 体体级转录＋caller 站复核 | R136 事实 73（24 体＝21 标准薄壳＋三异形全转录）＋事实 74（24 站复核·两勘误候选） | 已消费·零重证 |
| 余量件：「0x6f7863a0 全形」 | R135 事实 71（21B/8 条全形·E8 恰 6 含 R133 五尾挂站） | 开工前即已消费·零重证（MTX12 同判） |
| 余量改取：R135 沿留②③（数组助手第三 caller 宿主／整数族构造体） | R136 事实 76（整数族 #1/#2 双副本＋洞内壳）＋R137 事实 77–79 | 已消费·零重证 |
| 取号 | R136／R137 已由 MTX12 窗落库 | 本窗**零新轮** |

**独立核验（本窗实跑，非重证）**：

1. `python -I evidence/parsers/probe_render_mtx12_ev.py --check` → 退出码 0·`PASS 595/595`·FAIL 行计数 0。
2. `python -I evidence/parsers/probe_render_mtx12b_ev.py --check` → 退出码 0·`PASS 343/343`·FAIL 行计数 0。
3. MTX10 留盘侦察件（`.local/render-mtx10-ev/recon{1,2,3}_out.txt`，01:40–01:47 本地生成＝早于 MTX12 开工的独立数据源）对 R136 事实 66/73/74/76 的机械交叉核 `.local/render-mtx11-ev/xcheck.py` → **30/30 PASS**：A 24 体 E8 各恰 1 站·E9/imm32 零·站址与事实 66 逐站一致（23 单挂＋对挂）／B 24 体 extent（21 标准壳 10 条/27B·对挂 25 条/63B 尾 0x6f785f1f·EVTS 50 条/128B 尾 0x6f786020·RIBB 异形 9 条/24B 尾 0x6f786338）与记录场一致／C 21 标准站前置门 `cmp [rec+场+4],0`（**勘误候选①独立数据源成立**）·LITE 对挂站 `jne→je` 或关系（**勘误候选②独立数据源成立**）·EVTS 站仅 +0x1c 门·RIBB 异形站门 `[rec+0x138]` 无强制模式压栈／D 21 壳目的场与构造体成员同事实 73 域表（对挂两调 0x6f780370·RIBB 异形→0x6f780af0·EVTS 三调 a060/9700/a090）／E 族封闭签名（三栈参壳模板恰 21·二栈参目的场模板恰 1＝0x6f786320·整数族型 A 头恰 2·型 B 头恰 1·#1/#2 归一化全同·字节差 4 处）。自检红一轮 5 笔全为本窗脚本期望缺陷（对挂行无「→」记法少计 1／EVTS 窗口内含 +0x1c 门／三 hex 位目的场后双空格漏配／站比对误取构造体列／排序后追加），逐笔修正后绿，**MTX10 侦察与 R136 事实零不一致**。
4. MTX10 半成探针模板复核（`.local/render-mtx10-ev/probe_template.py`）：含空转占位检查（`S27_force_mode_reg_edi_is_target` 空集 all、`S29_resolve_stride_table … or True`、`S30_binder_gate_polarity` 占位恒真）与两个无供给标记（`#@@CTOR_OUTSIDE@@`／`#@@EXTENTS@@`）＝**不合格件，不接手**；其钉值已由 MTX12 全部自字节重派生，本窗零使用。

## 证据 ID／资源依赖

- E-0302（`docs/evidence/e0302.md`）：事实 64–66（R133 绑定器族与轨挂载全图）／事实 70–72（R135 BIND 下游与浮点族同形、「步长」勘误）／事实 73–76（R136 轨挂载族体级）／事实 77–79（R137 数组助手与键数组体带）。零新 E-ID、零新 raw、零 REA job。
- 语料只读盘面 `testdata/WarcraftIIIFrozenThrone/Game.dll`、`War3.exe` 字节（哈希见上）。

## 自任接续评估（任务书收尾条款·07:22 本地现读）

- R137 沿留移交五件中唯一不带「域窗／运行期他机／按需」标注的体级件＝②「0x6f775c90 出参体级＋0x6f776660 体级」。避让核（ListSessions＋盘面现读）＝**RENDER-MTX13-EV 窗 sess_bb0819b9 status=running**（updatedAt 2026-12-16T23:22:36Z＝07:22 本地·executionId=runtime_command_161），其未跟踪在途件 `evidence/parsers/probe_render_mtx13_ev.py`（07:20·55KB）与 `evidence/summaries/render-mtx13-ev.txt` 已引用 0x6f775c90／0x6f776660＝该件正被他窗在做 ⇒ **本窗不自任接续**，零触碰其件。
- 余件①③④⑤均属任务书避雷④「不自取」类。⇒ 本窗无可独立闭合且无他窗在做的下一件＝收班。

## 未决项（R137 沿留移交原样，本窗零认领）

①业务名域窗件（偏移谱域窗）＋24 体各轨业务名 ②0x6f775c90 出参体级＋0x6f776660 体级（自 R131 沿留②⑧原样携带·**现由 RENDER-MTX13-EV 窗在做**） ③运行期件（他机顺延） ④按需/域窗件原样 ⑤按需件：`[头+8]` 全库写方普查、追加体农场前邻 reserve 族与帧带体（E-0282 域·不自取）。

## 实现范围（零行为改动）

- 本窗入仓件＝本任务记录一件。零 crates、零 evidence/ 新件、零共享档（e0302.md／世界渲染台账／tr-render.md／EVIDENCE.md／TRACKS.md）触碰。
- 留盘件处置：`.local/render-mtx10-ev/`（MTX10 侦察件与半成模板）零触碰留盘不入仓；`.zcode/plans/render-mtx10-ev-20261217.md`（MTX10 未跟踪任务记录）＝他窗留盘件零触碰不代修不删除，其任务面已由 R136 消费＝陈旧「进行中」件，归属待调度/用户处置；`.local/render-mtx11-ev/`（本窗切片脚本、交叉核脚本与两探针 `--check` 输出）留盘不入仓。
- 避雷清单核：DOTA-SPECEFF 窗（world_runtime/spell 域）、Codex 在途件（e0323／e0333／e0059／tr-prefs／tr-audio／tick_exec／camera_fog／e0333 探针清理件）、DOTA-TICK 留盘件、盘面其余归属不明改动＝全程零触碰零还原零代修。

## 验证结果（只记实际输出）

- 纯核转零码刀：无 cargo 面；**全量未跑（多窗口令）**。
- `probe_render_mtx12_ev.py --check`＝退出码 0·`PASS 595/595`；`probe_render_mtx12b_ev.py --check`＝退出码 0·`PASS 343/343`。
- `xcheck.py`＝`TOTAL PASS 30 FAIL 0`·退出码 0。
- evidence_index_format 未跑（EVIDENCE.md／TRACKS.md 索引 token 零触碰）。

## 调度续跑令对账（07:24 本地·令为卡批期间排入的陈旧快照）

- 续跑令原文前提＝「HEAD 已前移至 `3e286575`（04:18 本地）·台账末节现役第 134 轮（MTX9）·任务面未见落库」＝本窗 05:04 卡批时刻的快照。现读＝fetch 后 HEAD＝origin/main＝`53e46af3`；台账末节第 137 轮（MTX12b）；`docs/evidence/e0302.md` 增补节至 R137；第 138 轮尚未落库。
- 令点名的原任务书范围逐件对现库：**③轨挂载族 24 体体级**＝R136 事实 73–75（`082e4eb0`·21 标准薄壳＋三异形全转录＋24 caller 站复核）；**④0x6f7863a0 全形**＝R135 事实 71（21B/8 条全形·E8 恰 6）＝两件均已消费，本窗上文独立核验（两探针 `--check` 595/595·343/343＋交叉核 30/30）零不一致。
- 裁定＝按令内「不重做已完成步骤」＝**零重做·零新取证·零新轮·零共享档触碰**；无阻塞项（证据闭合，只是闭合人是接棒窗），本条追记后收班。

## 调度续跑令 2 对账（09:07 本地）

- 令 2 前提仍为卡批期间快照（「现顶 `c62daeb4`·台账 R134·续跑令 1 后仍未落库」）。现读＝fetch 后 HEAD＝origin/main＝`c8c5a4b9`＝本窗续跑令 1 对账笔即远端顶端；其后续跑令 1 已落库三笔（`0ee4c8e5`/`53e46af3`/`c8c5a4b9`）均已推；c8c5a4b9 之后零新提交；台账末节 R137（R138 未落库）＝「仍未落库」为调度侧快照滞后，非事实。
- 令内要求「至少把已完成侦察面写成任务记录与探针留盘」＝已满足：任务记录三笔在库；侦察面（`xcheck.py` 交叉核脚本、两探针 `--check` 输出、MTX10 留盘件只读引用）在 `.local/render-mtx11-ev/` 留盘并在任务记录指认。
- 避让核再确认＝R137 沿留②（0x6f775c90/0x6f776660）的 MTX13 窗在途探针 `probe_render_mtx13_ev.py` 仍 untracked·mtime 07:25 未再动＝其窗未见落库，本窗继续零触碰；原任务书范围③④消费态不变（R136 事实 73–75／R135 事实 71）。
- 裁定＝维持零重做·零新取证·零新轮·零共享档触碰，本条追记后收班。
