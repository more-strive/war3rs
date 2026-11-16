# 任务记录：VariableEvent / GameStateEvent 静态取证（parallel-ev-statesource-20261116）

日期：2026-11-16。窗口性质：纯取证窗，零行为代码，不碰 crates/构建配置/原版语料。

## 目标

任务书两链交付：两类事件各自「注册→订阅→写入→条件判断→发射→分发入口」证据链 + 可供写码的验收输入/预期。
切入点：FUN_6f269860（VM 写监视）、FUN_6f25c6f0（GameStateEvent 订阅）、FUN_6f1f9650（TriggerRegisterGameStateEvent）、
domain+0x254/+0x24c 与 0x80268 既有证据。

## E-ID

**E-0242**（新登记；E-0239=parallel-ev-booltype 窗、E-0240=parallel-ev-damage 窗已占；E-0241 视为 parallel-ev-unitdoo 窗
在途认领〔jobs 文件已带 e0241 token〕按撞号惯例让号）。

## 依赖（查库先行，命中即引用）

- E-0211 增补P（M② 注册族五步/AUEventRegNode/分发站 FUN_6f27b0b0/fire FUN_6f27c020；job-q raw 复用取两 native 体）
- E-0211 增补Q/续二（VM 双回调勘正、0x80268 配对）、增补T（Convert 恒等族块——ConvertI/FGameState 恒等字节复验）、
  增补R（FUN_6f0516f0 体）、J3/e0211j-e（解释器全伪码）
- E-0231 v..ad/af..ai/摘要 §6-§8（回调A/B 体、安装体、观察者路由 CObserver 槽位、0x80268 十站、timerdomain 沿留⑥⑦）
- E-0083/E-0084（CVariableEventReg vt 0x6f9734e8 带定位、CVariableEventReg 系类面）
- E-0094①/E-0101③/E-0102⑤（FUN_6f056340 桶分发机制在库三档——通知路由互证）
- e0231w/z/a raw（名查体/安装体/回调体在库复用，零重取证）

## 取证产物

- jobs×5 + raw×5（SHA-256 全清单见主摘要 §0）：订阅带+发射族+读回（a）、写侧 ABI+安装站（b）、域对象身份（c）、
  比较器+gamestate==2 填充（d）、比较核+界限监听工厂（e）。
- 零桥×2（parsers/parallel-ev-statesource-20261116_scan.py / _vtread.py，双跑同哈希）：0x28a0/0x2898 全 .text 读点分类+
  解释器调用站 asm 窗、0x80268 imm32 十站复核、E8/E9 调用站（名查体恰三直调/安装体三站/回调B 零直调）、
  三订阅类 vtable abs32 回扫+RTTI、GetEventGameState/ConvertI/F/未定义区字节窗、ε 常量直读。
- 摘要：summaries/parallel-ev-statesource-20261116_master.txt（自足）+ _zeroscan.txt + _vtread.txt。
- 详情档：docs/evidence/e0242.md；EVIDENCE 索引行 E-0242（236→237 条同步）；TRACKS TR-BATTLE 范围行+已闭合挂号；
  e0231.md/e0211.md 尾部各一条收口注记（沿留⑥⑦/增补Q 沿留承接）。

## 纯取证范围与边界

只静态取证：共享热桥 driver 35796 复用、零冷启动、零 --stop、零切目标、不启动游戏、不 attach、无视觉推断。
边界（只引用不扩张）：TimerEvent=0x80204 同构引用 E-0231；boolexpr 求值/trigger action 执行/动作环=引用 E-0211 增补P。

## 结论（闭合度）

- **VariableEvent：链闭合**——注册（native 0x6f1fa350→tag"tvev"→CVariableEventReg 族→FUN_6f25d0f0 填充
  {+0x34=limitop+0x80101/+0x38 FloatMini}→FUN_6f26c4c0 名注册→双桶 0x80268/0x80202）；写侧（解释器 case 0x12 串数组写
  前置 EDX=1/后置 EDX=0；case 0x11 标量写只回调A=体级负观察）；发射（FUN_6f269860 asm ABI：域+0x254=值/+0x24c=0x80268/
  evt=域+0x244 CGameVarChangedEvent→事件源槽4→槽5→FUN_6f056340(0x80268) 桶分发）；比较（槽30→FUN_6f1e0540 六键
  </≤/==ε2e-7/≥/>/≠ε0.001）；分发（notify FUN_6f25f8b0→再分发 0x80202→CTriggerWar3 槽3 分发站→fire）。
  语义：按串值内容匹配（注册名=varName 串文本 vs 被写串值），触发值域 {0=写入,1=替换出}，仅串数组写激发。
- **GameStateEvent：主链闭合、写侧激发体沿留**——值域门 {0,1}=整数线 IntegerListener("Integer.cpp:0x2b")/
  {2}=浮点线 FloatListener("FloatProp.cpp:0x69")（0x80103 键=按注册期当前值定向上/下界监听）/>2 拒注册；
  写侧 natives Set/Get{Integer,Float}GameState 锚定（体未逐）；GetEventGameState 零桥 96B 手工解码（键==3 门→[obj+0x40]）。
- 域对象=CGameState（ctor FUN_6f262a60；域=*([[game+8]+0x1c])；M②⑤ Hevent 宿主=+0x1a4 表对合）。

## 未决项（e0242.md 七项）

①tag↔vtable 映射（生成器注册表数据位）②GameState notify 再分发键张力（消费窗开工前须闭）③容器→listener 跨越通知体
与引擎写站 ④FUN_6f269d40 业务身份+0x6f262d6c 未定义区归属 ⑤注销 caller 与订阅析构链 ⑥FUN_6f25ed00 vt+0x7c 越表读法
⑦gamestate 常量名（common.j 语料位）。

## 实际验证结果

- 目标哈希：Game.dll sha256 e04d1716…7b09d0c3a 开工核对一致（每份 raw subject 断言同值）。
- REA：5 job 全收；isError 记档 1 处（procedure_assembly 0x6f1e22b0 invalid_input=Ghidra 无过程→零桥 96B 手工解码补偿，
  符合「空结果不算证据」纪律——该体结论以零桥字节窗为据）。callers 静态空 4 处（纯虚分派/间接）如实记负观察。
- 零桥：两脚本各双跑 diff 为空（哈希 8b84802c…/2880a0f8… 入档）。
- 解析纪律：全部结论直读 content[].text JSON 与 normalized_result；伪码截断处以 raw 内全量文本复核（CGameState ctor/
  FUN_6f269d40/FUN_6f26ce70）。
- 索引格式专项：`cargo test -p war3 --test evidence_index_format`（登记后跑，输出见下补）。
- 本窗零触碰：crates/、.cargo/config.toml、他窗在途文件（tick_exec/vm_exec/object_merge/zz_scratch/e0239·e0240·unitdoo
  产物）；共享文件四处编辑均为追加/单行替换（EVIDENCE 头数+行、TRACKS 两处、e0231/e0211 尾注记）。
