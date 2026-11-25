# 开发进度与成品距离分析（2026-11-17）

## 目标与范围

回答用户“分析开发进度，离成品还有多远”。按 docs/PROJECT.md 完整 war3.exe 客户端目标评估；不缩减为 DotA、渲染演示或网络客户端。不修改行为代码，不新增取证任务，不提交他窗内容。

阅读入口：AGENTS.md、PROJECT.md、EVIDENCE.md、TRACKS.md、matrix.md、README.md、COLLABORATION.md、evidence/README.md；交叉检查当前源码、测试及最新任务记录。阅读期间其他窗口完成 E-0267 提交，结束基准 HEAD 为 903d3ef21523c5e2d1e6a26dbedb0aa55ac0e66b；结束前共享树干净，本分析文件为本窗新增。

## 身份、证据与依赖

本轮 Get-FileHash 实测与登记一致：

- War3.exe：487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2。
- Game.dll：e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a。

先查库消费：E-0218（安装资源）、E-0236/0237（字体/资源）、E-0244/0246（鼠标/弹窗）、E-0250/0261/0262（移动/命令/选择）、E-0251/0253（脚本开局）、E-0252/0254/0260/0264/0265（呈现）、E-0255/0263/0266/0267（HUD/事件/胜负/区域），以及 E-0211/0214 和存档/录像消费记录。未投新 REA job，未运行原版或 attach，未使用视觉模型或 OCR。

抽查原始 REA：evidence/raw/out-20261117042459-ev-p2-melee71-b-resloc-9zhs.json，解析 results[].result.content[].text JSON 及 normalized_result；isError=false，subject SHA 与 Game.dll 基准相同，检查 GetPlayerState 等体级结果。原始资源检查由本轮默认测试中的真档解析、map/script/doo 断言承担；本窗不重新解析或登记新行为结论。

## 当前判断

项目处于 P1 部分实装与 P2 早期整合，尚未达到完整可玩；离成品还包含核心系统实现、跨系统整合、完整客户端一致性与 P4 交付，不能按最后打磨排期。

- 基建已有积累：MPQ、BLP、FDF、字体、窗口输入、覆盖序及各类结构与契约实现。
- 正式入口首批菜单为 Title/MainMenu/Options/SinglePlayer；支持域、静态页面表与全部页面可用是不同口径。menu.rs 注记音频后端仍为 NullBackend；fontraster 默认不开。
- E-0253 最新消费：Booty Bay 59、Plunder Isle 75 个脚本单位进入 TickExecCore 的实体仓账本；objdb 有效字段、world_runtime 消费与 melee 武装仍有沿留。main 完成码不代表完整初始化；Lost Temple 停 NewSoundEnvironment。
- UnitCommandRuntime::tick 仅返回 MovementPending，零位置变化；接单、可走性、编队验证不能当自主运动执行。
- 生产 E-0256、攻击 E-0257、采集 E-0258、迷雾 E-0259 开发列仍未开发；已有部分承伤/死亡通路不能当完整战斗。AI、技能物品与胜负整体生命周期需后续补齐。
- E-0252/0254 合帧面含诊断编码、显式矩阵、合成 HUD，入口仍用诊断地形；动画及单位选圈/血条/队色等未闭合。
- 存档已有自有模型写读恢复，但内容编排、完整实体与 JASS 堆并非原版闭合；真录像仍会在未证记录处结构化停止。
- 战役、全部模式、联网客户端表面、异常组合与完整一致性尚未验收。package 仍拒绝成品打包，仅菜单预览包可用。

EVIDENCE 当前 263 条；开发列严格为“未开发”64 条。这是登记与消费口径，条目大小、重叠与后续发现不同，不换算功能完成百分比或工时。

## 文档时效与未决项

README 的 Booty Bay main 旧停点已经落后于 E-0253 消费注记二；PROJECT 保留初始空骨架/零基线表述；matrix 的 P2 仍标占位，验收目录尚未完整追上代码。此轮仅记录时效差异，不改他窗文档。

没有完整可玩局基准、穷尽的剩余验收矩阵和稳定端到端吞吐，不能可靠承诺剩余周数/月数或完成百分比。静态证据闭合、模型执行、专项测试通过、正常入口完整可用及原版一致性必须分别评估。

建议下阶段四关：真实地图完整开局 → 普通 melee 完整对局（选中/移动/采集/生产/攻击/迷雾/胜负）→ 全客户端内容与原版一致性 → P4 可复现成品包。第一关优先解决触发器初始化、实体/玩家资源统一源与世界消费；移动执行同时补齐证据与接线。

## 验证结果

- `./war3rs.ps1 test` 最终实跑 exit=0，日志汇总 244 个 test result: ok、2353 passed、0 failed、0 ignored。日志 D:/Temp/war3rs-progress-review-20261117-test.log。汇总包含库、bin、集成和 doc 结果，不等于 244 个产品功能。
- `./war3rs.ps1 build` 实跑 exit=0，release 完成，1m15s。日志 D:/Temp/war3rs-progress-review-20261117-build.log。
- 默认 feature 不覆盖 fontraster/win32/harness 的完整可选范围；代码内 skip-with-reason 可能显示为 passed，零 ignored 不代表所有环境分支实际执行。没有新增原版运行期一致性验收声明。
- 首轮 test 经 PowerShell 重定向未保留日志与明确脚本退出值，故不引用首轮计数；第二轮通过外部 powershell 原生进程重定向取得完整日志和退出码，上述结果仅引第二轮。
- 仓外分析 canvas：C:/Users/Administrator/.cursor/projects/1790401949754/canvases/war3rs-delivery-gap-20261117.canvas.tsx。TSX 经 Prettier TypeScript parser 解析格式化，导出与 props 对照 SDK 声明；未取得宿主 Canvas TypeScript check 或运行期渲染验收，不宣称完整类型/显示验证。

## 实现范围

只新增本记录与仓外 canvas。无业务代码、证据索引、共享轨道或其他窗口内容修改，无提交。
