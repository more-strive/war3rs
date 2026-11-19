# 菜单还原真机锁屏验证批（2026-11-19，菜单驱动窗 w26·用户锁屏授权窗口）

环境：本机锁屏（用户明示「锁屏的可以验证」）；instA 隔离副本
（D:\war3rt\instA，Game.dll e04d1716…与源对合）；启动
`-window -opengl`+run.py 巡逻移窗 y=-30000（锁屏下不可见双保险）；
只读探针（OpenProcess VM_READ/ReadProcessMemory）+PostMessage 键；
零注入零写零终止；收进程=外部 taskkill（司机侧）。批=2 跑（≤5 纪律），
批间核查本批零残留（pid 1496 war3-b525…=他窗在途副本未触）。

产物（本目录，sha256）：
- `menu-parity-lockscreen-20261119.jsonl`（14 事件首跑）
  `b89bdc46…a0eb99`
- `menu-parity-lockscreen-20261119-supplement.jsonl`（补测 3 事件）
  `145daca9…99c8`

## 实验一：War3.exe 菜单状态机探针对拍（7/7 链通过）

pid 17868 / Game.dll 基址 0x79f70000 / 读点=GlueMgr 单例
（+0xBE5384）+0x180 枚举、+0x184 屏对象、SP 对象+0x2c0 模式域
（E-0122②）、焦点全局 +0xBB9D98（E-0094⑥）。

| # | 链 | 真机读数 | 对照模型 | 判 |
|---|---|---|---|---|
| 1 | 冷启 | 直达 MainMenuFrame(2)（-window 路径 Title 瞬时/跳过） | menuflow 启动链 | ✓ |
| 2 | MM→SP | 焦点名=SinglePlayerButton（TAB×1）→ENTER→屏 4 | evtrt click_to_screen | ✓ |
| 3 | **SP 点击 ViewReplay** | **+0x2c0：点击前=0 → 点击后=0xd** | E-0270③「点击只写目标域」/E-0122② | ✓ |
| 4 | **0x1a 到期切屏** | 点击 ~1.0s 后→ViewReplayScreen(13) | E-0270③ SetScreen([+0x2c0]) | ✓ |
| 5 | VR 退场 | ESC→~9.7s→SP(4) | E-0126⑤ VR case1 直切 4（慢转换=模式机媒体时长实测） | ✓ |
| 6 | SP 退场 | ESC→1.3s→MainMenuFrame(2) | SP 槽21→FUN_6f2e4580(2)→0x1a→SetScreen(2) | ✓ |
| 7 | 扩展屏（意外收获） | MM 返回后焦点=CustomCampaignButton→ENTER→CustomCampaignMenu(6)→ESC→4 | cases 表 case4/E-0123 | ✓ |

首跑「SP ESC 未回 2」=等待不足假象（补测 1.3s 通过）——0x1a 到期延迟
随屏异（1~10s 量级）。运行期新观察（登记不判定）：MM 从子屏返回后焦点
停在 CustomCampaignButton（非首屏位置）——焦点复位语义=后续取证面。

**意义**：D6 真机项 1 的「菜单状态机探针对拍面」**通过**——含 D4 e2e
第一链（SP ViewReplay 全链 0x2c0→0x1a→SetScreen(13)）的真机坐实。
帧面（DDA 视觉位级）锁屏下不可行，K2 帧面仍归他机/解锁后。

## 实验二：menu_preview 渲染确定性（自产程序，窗口路径 WARP）

`target/release/menu_preview.exe --frames N --datadir <testdata 安装根>
--dump-frame`（adapter=Microsoft Basic Render Driver/Dx12——锁屏下
回退 WARP）：

- `--frames 1` 双跑：首帧 dump（800×600 RGBA, 1920000B）sha256
  **双方全同** `9e44184e…b084de`；`--frames 60` 第二跑亦=同值——
  **首帧渲染位级确定**。
- `--frames 60` 首跑 dump=`70973e81…`（差 89764B≈4.7%）=dump 时机
  采样抖动（工程诊断在 presented 计数后回读，时间基动画推进——已知形
  非渲染非确定）。
- headless 路径（--headless --frames 60）：结构化序全通（3→2 延迟切屏
  消费/ESC 路由/quads 92·153/epoch 9·10）——与真机状态机同构互证。

**意义**：D6 真机项 2 本机面**通过**（重建侧渲染确定+结构序同构）；
「vs 原版帧位级对拍」仍需 K2 帧面（他机）——两实验合并后 D6 状态=
探针面全绿+帧面待他机。
