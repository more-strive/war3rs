# E-0230 G 跑系：第二黄金窗班（2026-11-14 21:05-21:20）

## 目标

用户再重启后的第二黄金窗：按 F 班策略第一班先测键盘导航（⑩⑪前置）。

## 执行依据

- 用户令 2026-11-14：「重启了」（第二黄金窗）。
- 班中用户令：「不用考虑联网的事了，现在都是通过 09，11，浩方对战平台玩的」——联网面撤销。

## 结果（两局+一挂机窗）

1. **⑧机制级收口（输入通道终局判别）**：
   - SendInput/mouse_event 合成输入=war3 全拒收（原子闭环：EnumWindows 真窗定位 0x709de+AttachThreadInput 前台修复+FG 前后双验 match=True 下 sendinput ESC 仍不退；对照组 postmessage ESC=退）。
   - postmessage WM_KEYDOWN：ESC（wndproc 消息路径）活；RETURN/DOWN（引擎轮询键）死；修正版 PM 鼠标（WM_MOUSEMOVE 前导+MK_LBUTTON）死；硬件鼠标（真前台）死。
   - ⇒ 本机引擎级 UI 自动化不可注入到达；后续运行期 UI 驱动=用户手动配合或 headless（-loadfile）。
   - E 跑系 sendinput RETURN 黄金实例与拒收定谳矛盾=不可复现孤例，如实记档。
2. **前台双坑（工具配方面）**：宿主 VSCode 常驻前台；PowerShell Get-Process().MainWindowHandle 给错句柄（4,592,248≠真窗 0x709de）。真窗定位=EnumWindows+class「Warcraft III」+PID 三联；前台修复=AttachThreadInput+SetForegroundWindow+BringWindowToTop。
3. **联网面撤销**：E-0207 深探+⑩⑪ LAN 建局路径清账；E-0206 残洞①「网络会话」武装候选边缘化（残余=真实对局 lobby 单机路径）。范围令已记助手记忆（不入仓档）。
4. **未决⑤数据点二**：菜单挂机 250s 环形带连续低频翻转（md5 0.1-0.5s 级变化、nz 60-72 波动带）——E-0228「菜单恒定」短窗读法长窗不成立强化；进程 250s 自退（用户手关候选）。
5. netstat 末点：本实例菜单态 6112 监听未开（逐实例变化+1；撤销后归档）。

## 未决项

- ⑦ 残项 F10/ESC 游戏内判定：SendInput 拒收后 sendinput 路径不可用；F10=WM_SYSKEYDOWN 候选可试 postmessage（未及，下一对局窗顺带）。
- 未决⑤菜单态环带节律：数据点二已收，节律模型（累积 vs 连续）未定谳。
- E-0206 残洞①残余候选=真实对局 lobby（单机自定义开局），依赖用户手动配合 UI 驱动。

## 实现范围

纯取证班零行为代码。登记面：e0230.md G 跑系增补+产物增补 4；EVIDENCE E-0230 行；TRACKS TR-HARNESS G 班条目。

## 验证

- 产物 4 件入 evidence/experiments/e0230-rt/（gw2 系 TSV gz×4）。
- 外部工作区新增四探针 gwin-mouse/gwin-pmmouse/gwin-fg/gwin-atomic-esc.ps1（不入仓）。
- evidence_index_format 守卫提交前复跑。
