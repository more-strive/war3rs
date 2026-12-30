# 菜单到对局的同窗光标交接

## 认领

- 基线 `2d0c25392`。认领菜单窗客户区坐标缓存、game_client 同窗交接及输入侧定向回归。保持现有开局相位门、菜单点击链和世界命令路由。已核对证据档认领、轨道导航和近邻任务记录。
- 已查 `docs/CONVENTIONS.md` 和架构 O-2。复用 `MenuWindowPhase::take_window`、`WindowSource`、`WinitInputHost` 的坐标转换、`MatchMenu` 的位置缓存和 `MousePanState::on_cursor_moved`。`windowed.rs` 的 O-2 拆分仍归窗口呈现结构任务，本刀只触及复用窗口初始化。

## 证据与验收契约

- E-0001 语料 SHA-256 已核对。War3.exe `487622df…5e0f2`，Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`。
- E-0174 D7，`FUN_6f153710` 的 `WM_MOUSEMOVE` 绝对分支将位置转换为客户区像素，并由 `FUN_6f153df0` 写 `DAT_6fbdab80/84` 坐标和 `DAT_6fbdab88` 第三槽。已读取 `evidence/raw/out-20261111133254-e142c-key-strings-13hk.json` 和 `evidence/raw/out-20261112030824-e0174e-msg-gates-0iss.json` 中对应的 `content[].text.normalized_result`。本刀无新增资源供给或 REA 依赖。
- E-0012/E-0139 与 E-0338 G3-4 对应现有同窗及装载放行接线。E-0209 C4 对应上栏按下/释放分流，E-0335 Q4 对应世界点选。原版缓存清除时点与切相位时首击的运行期观察仍待核验。
- 输入在菜单或装载屏登记客户区坐标，再以同窗进入世界，且期间没有更新坐标。对局首击与上栏命中应读取交接前的坐标。位置从宿主事件直接取得，菜单布局钳制后的坐标仅供原菜单链。相机镜像沿用已有坐标写入。
- 离窗、失焦、挂起以及当前客户区外的坐标不供给交接。新窗口或无有效位置使用原缺省；实际新移动优先。交接只写位置，不合成移动或按键记录，也不搬运拖拽、捕获及按钮状态。以上生命周期属于宿主接线契约。

## 验证结果

- `cargo check -p war3 --bin game_client` 通过，有现存未用项警告。
- 定向集成测试 29/29。窗口输入 8/8（首击使用交接坐标，输入环无合成移动，新移动覆盖），WNDPROC 15/15，镜头 6/6。
- 定向单测 5/5。窗口来源 1/1，DotA 真档 HUD 上栏 1/1，菜单相位 2/2，Booty Bay Skirmish 装载入口 1/1。
- 全量未跑（多窗口令）。实窗切换及原版运行期未验证。日志位于 `.local/menu-world-cursor-20261230/`。
