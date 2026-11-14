# 任务记录：E-0231 世界运行链沿留面取证班二（2026-11-14）

## 目标
TR-BATTLE / E-0231 世界运行链沿留面（当前最大未开证据面）三题：
① FUN_6f30ff00 下游「世界推进主链」callee 面——每 tick 实际执行序（命令缓冲消费→世界模拟→JASS tick 执行挂点），与 FUN_6f312740、tick_runtime.rs journal 的 Pending 项逐一对上；
② 命令缓冲信用/分母写方（装配班注记「未决⑨归取证」）——FUN_6f310f20 记录链推进的外域供给者、何时写、容量语义；
③ tick_runtime.rs Closed/Pending/Unsupported 三态表 Pending 项证据化，Unsupported 项维持不实现红线。

## 查库（先行，命中引用不重证）
- docs/evidence/e0231.md 全文（事实A-F+刀1-4 消费注记+装配班）+ evidence/summaries/e0231-worldrun.txt
- crates/war3/src/{tick_runtime,world_events,worldclock,netsession}.rs 段内锚注释（Pending 项清单定位）
- E-0219（e2219e/f/g/h+d16-a/b/c raw 全文复读——FUN_6f30ade0/6f310c80 全文、泵 asm）、E-0210（泵 68 分支/fire 尾/回合收尾带锚）、E-0229（事实L/M 通道注册机制）、E-0109（ada0 双接口形状）
- grep 锚：6f310f20/6f30ff00/40090092/世界更新/22b4/22b8/6f30b940/6f3023c0/6f2f2240/观察者

## REA 依赖（10 job 54 调用，共享桥 driver 26592 热零切换零 --stop；hudbd 邻窗并行共用 spool）
job-e0231l/m/n/o/p/q/r/s/t/u（job/raw/哈希与逐 job 内容=docs/evidence/e0231.md 增补节表）；
isError 1 处=合法负观察（0x6f34d430 无 Ghidra 过程→read_bytes 128B 手工解码补偿定谳 9B 桩）。
在库复用（零成本再消费）：e2219f（FUN_6f310c80 全文）、e0219d16-a（FUN_6f30ade0 全文+模式语义精化）、e0231i（FUN_6f30ff00 全量 asm——泵头序/看门狗/混合符号除法再核）。

## 定谳（详=e0231.md 事实G/H/I+evidence/summaries/e0231-tickdownstream.txt）
- 事实G：三事件键消费链全通——注册站 FUN_6f3551a0（ed20×3 handler 钉值 0x6f34d430/6f34d440/6f34d3d0→键 0x40090092/93/94）；GameTick=9B 桩→FUN_6f02efc0 门→**定时器管理器域四步**（DAT_6fbb82bc 单例 xrefs 233 站，四族同形步进体）；Idle/AsyncIdle=CGameUI 闲置累加器链。记录派发面补全（摘链站/释放站/CBattleNetEvent 51-case 分发器/ade0 两模式语义精化）。
- 事实H：信用闭环——写入站 FUN_6f310c80（泵消费字节数→+0x284；EMA→0x2258；本机回合收尾带四体=CTurnsSyncStore 冲刷）；供给三路（回放流 6f2f2530/NetGameLoadSource 6f2f2f30/活网消息带 15 体→ba60→b940）；bac0 callers 收口 E-0219 未决②。
- 事实I：未决⑨收口——分子/分母写方恰三站（CNetData ctor 1/1、setter clamp〔速度增减观察者〕、会话复位 1/1）+读取体；泵内只读；勘正二则（看门狗=分子>1；泵头序=走查先于走时门）。

## 未决项（移交编排窗）
1. **定时器/时间线管理器域=独立子系统面（新号候选）**——四族语义/列表节点/注册方未开（判定：构成独立面，本班到四步定性收口不下钻）。
2. 0x6f2fda50..0x6f2fe4d0 15 体归型；3. GameSpeed 字节命令消费方；4. FUN_6f175cf0/6f175d00+[CGameUI+0x258] 门；5. CGameUI 闲置累加器消费方/[env+0x614] 门/6f306fd0·6f30b8c0 间接安装站。
三态表更新建议已登记（idle-observers→Closed、world-simulation-body 收窄、jass-tick-execution 域已定位、save-flow-observer 维持、信用面 Closed；Unsupported 四项红线不动）——由消费窗落码执行。

## 实现范围
纯取证零写码。登记面=docs/evidence/e0231.md（事实G/H/I+新沿留+三态表建议）、evidence/summaries/e0231-tickdownstream.txt（新）、evidence/jobs/raw ×9+9、docs/EVIDENCE.md（E-0231 行增补列）、docs/TRACKS.md（TR-BATTLE 班条目）。

## 验证结果
- 每份 raw subject.digest=e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a 逐份复核（python 解析断言）。
- evidence_index_format 回归=（见 commit 前实际输出）。
- 零行为代码；主树他窗在途件（Cargo.toml/menu_preview.rs/atlas.rs/world_entities_doo_e0229.rs/e0229w2·w3）未触碰不代提交。
