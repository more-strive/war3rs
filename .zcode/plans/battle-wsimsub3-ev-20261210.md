# 任务档：WSIM-EV3 世界模拟本体·容器类身份取证窗（对局台账 R221）

- 日期：2026-12-10 深夜续。开工基线 HEAD `a1e31157`（台账末节 R220＝本窗第二班 WSIM-EV2）；
  全库零 R221 认领、零 WSIM-EV3 占用。基准哈希开工复核（War3.exe `487622df…`／
  Game.dll `e04d1716…`）与 EVIDENCE 一致。
- 性质：纯取证窗第三班；零桥 capstone、零 REA job、零 crates/、零 War3.exe、零运行期探针。

## 目标（R220 沿留①②④⑤）

1. **容器类身份（主菜）**：`CAgentTimerEvent`@0x6f952acc（R220 §B 第三容器类——命名指向键控
   事件订阅 0xd0xxxx 族）槽表＋槽2 体→落族路由；其 vtable 立即数写站全表（C7 形）→
   构造宿主带→ability/buff/商店容器（+0x1c4/+0xcc/+0x84）类身份裁断。
2. **mgr+0x44 走查宿主**：四走查中继（0x6f0325c0/600/5e0/620）与步进族（0x6f036e70/6f036fb0/
   6f036f10/6f037050）callers 全表→容器源分类（[mgr+0x40] vs [mgr+0x44] vs Ipse 内嵌）——
   (l) 队列的走查宿主定谳。
3. **FUN_6f03e790 判读**（R220 沿留④）：体内是否含 FUN_6f0437e0/订阅面；&slot 实参的
   使用形态（读面/写面/转传面）——弹道域通用订阅面假设裁断素材。
4. **0x6f952360 真实槽边界**（R220 沿留⑤）：顺表扫描至非文本/下一 COL 定界——slot2 越表
   读数 0x69542f65 的真身（越表噪声确认或真实槽）。

## 产出（计划）

- `evidence/parsers/probe_e0231_wsimsub3_ev_static.py`＋`evidence/summaries/e0231-wsimsub3-ev-static.txt`
  （自检 a.. 全 PASS 才 --write；双跑同哈希）
- `docs/evidence/e0231.md` 增补（WSIM-EV3）节＋本档；EVIDENCE token＋tr-battle 前沿 R221＋台账 R221 节。

## 验证结果（实际输出；全量未跑——多窗口令）

- 探针自检 **a/c/e/f 全 PASS（0 fail）**；摘要 15,155 B 双跑同哈希 d6e0762d…e05999；探针 sha256 ce40cf14…8ddb3b3。
- 索引增补列整格 154 未超限（零迁移）；格式门 ALL PASS 336 rows。
- 零 crates/ 触碰＝零 cargo 动作；零 War3.exe；零运行期探针；零 REA job。


## 未决与沿留

1. CAgentTimerEvent（AgentRef.cpp，2 槽）精确角色（TimerEvent 记录对象侧）。
2. FUN_6f03e790 内 &mgr+0x40 读面精确用途（运动域请求执行体已定，读面细节低优）。
3. CAgentTimerEvent vtable 寄存器中转装填形（C7 零站）。
订阅面主体（七队列×订阅者×走查宿主）证据面完整＝写码窗消费入口（WS10 全景重排＋R219 勘误候选回写）。

