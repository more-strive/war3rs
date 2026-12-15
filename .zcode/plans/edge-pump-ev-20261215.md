# EDGE-PUMP-EV 方向码事件输入面挂接链取证窗（battle 台账 R389）任务记录

- 日期：2026-12-15；模型 GLM-5.3-Flash；分支 main；开工 fetch 后 HEAD b461df07。
- 前棒：sess_ae2e3075（BATTLE-STALE-EV）开工 ReadSession 核态＝idle 已收班（R388 落库 a428e582 在 HEAD 链核验为祖先）＝接棒；同标题 sess_fe47640a 核实＝本窗自身，无同书并行窗。

## 目标

消费 battle 台账 R388 节沿留移交②「方向码事件输入面 GameInputPump 挂接」＋③「explore3-10 中站体级按需」；面①（msg[+8] 运行期写站·他机）与面④⑤⑥（TIP-UPKEEP 余沿留/R357 回放闸/R387 五项）照录。纯取证零码；零 REA job（桥冷＝零桥 capstone 通道）。

## 证据 ID 与资源依赖

- 在库消费（查库先行全命中，零重证）：
  - e0213（R339⑤ 相机挂接站 0x6f34b69d／R346① 方向码分派协议＋码表 @0x6f344328／R388 码表张力裁定销案）
  - e0340 增补二十九（C⑲ CDragScrollMode slot3 转发链＋C⑳ console 高亮 FUN_6f392200／FUN_6f056e00×4 detach 口径）
  - e0313 L437（attach 臂事件键经 [+0x3bc] 对象 vt+8 注册→FUN_6f36d530→FUN_6f0a2570）
  - e0193a 事实B（[CGameUI+0x3bc]＝CWorldFrameWar3；FUN_6f356ac0(+0x85,1)/FUN_6f357810(+0x95,1) 挂接）
  - crates/war3/src/game_input.rs GameInputPump 头注（E-0094/E-0101/E-0210/E-0213 四边界）
  - 死窗留盘件 .local/cam-edge-ev4/ explore4/5/8（FUN_6f36d530/FUN_6f0a2570/FUN_6f3acbd0 全形、FUN_6f34f760 取顶体、FUN_6f356ac0 余体、FUN_6f3a4400 头）＝只读对拍复用零改动
- 本窗新取证（零桥 capstone）：
  - evidence/parsers/probe_edge_pump_ev_dircode_input.py（新探针）
  - evidence/summaries/edge-pump-ev-dircode-input-20261215.txt（40/40 双跑同哈希 3eba555f116edcbdc0bb9b075f88aa90abc0afa21c80b4b7e01705d9cf7ba509）
  - 定谳面＝e0213 增补（EDGE-PUMP-EV R389）：FUN_6f357810 注册面全形（键域三连 CGameUI vt+8＋滚轮 wf vt+8＋续链＋console 尾·detach 对称臂）＋caller E8 恰 4 站＋勘正候选（e0313「[CGameUI+0x19c]」→[CWorldFrameWar3+0x19c]）＋FUN_6f02fbf0＝Agile is-a 原语＋FUN_6f356e50＝相机栈 pop＋重施顶（e0340 沿留⑤ pop 侧闭合）＋detach 原语对＋FUN_6f356ac0 头段补全。

## 未决项（沿留移交）

- FUN_6f056e20 注销核体级（FUN_6f056e00 薄门尾跳目标）；FUN_6f02fc20 类型树查询体级；CGameUI vt+8 注册方法体级；FUN_6f350ed0/FUN_6f355730 挂接宿主域身份（e0193a「+0x95,1」对象身份）——均零桥可续。
- 产品接线维持 R349 口径：GameInputPump 挂接＝运行期源闭合后归后续写码窗。
- 面① msg[+8]∈{1,2,4,5,6,8,9,10} 运行期最终写站＝他机（R341 ⑨(a) 原口径）；面④ TIP-UPKEEP 余沿留归 upkeep 域窗（R359 清单①②④）；面⑤ R357 沿留①回放闸产品接线；面⑥ R387 沿留五项——均原样照录维持（台账 R389 节）。
- 'lga+' 门同 is-a 原语候选（FUN_6f346ae0 case 4 域）归域窗沿留。

## 实现范围

纯取证零行为码。触及文件：evidence/parsers/probe_edge_pump_ev_dircode_input.py（新）＋evidence/summaries/edge-pump-ev-dircode-input-20261215.txt（新）＋docs/evidence/e0213.md（增补·BLOBFILE 自 HEAD blob 纯 LF 尾追加）＋.zcode/plans/battle-parity-ledger.md（R389 节·BLOBFILE 同口径）＋docs/tracks/tr-battle.md（前沿行插入·BLOBFILE 同口径）＋本任务记录。盘面 M 六件（他窗陈旧基）零触碰；EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰。

## 验证结果

- 探针：`python -I evidence/parsers/probe_edge_pump_ev_dircode_input.py --write` 退出码 0，40 PASS / 0 FAIL，摘要哈希 `3eba555f…ba509`；`--check` 复跑退出码 0，same=True（双跑同哈希）。
- 首跑两红均为探针自检钉值错（[+0x19c] 直访假设×/[+0x1bc] 访问形字节抄错）＝修钉后 40/40；FUN_6f357810 体 `[edi+0x3bc]` 装载形实测 6 站（attach 3＋detach 3）。
- 纯取证零 crates＝cargo 门不适用；全量未跑〔多窗口令 2026-12-05〕。
- blob 构造核验：三共享 blob 纯 LF（CR count=0）；tr-battle 前沿行插位于首个前沿行（R390）之前。

## 其他

- 首版探针 T1 曾含错误钉（体含 [+0x19c] 域访问形）＝FAIL 后按「自检红先核自己钉值」配方修钉，未改任何原版字节结论。
- e0313「[CGameUI+0x19c] 光照域宿主」读法勘正候选已登记不翻原文（增补②）；'lga+' 门域维持原文域界。
