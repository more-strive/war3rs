# 对局资源栏独立显示（2026-12-15）

目标是让在窗资源栏逐项使用已有玩家数据。前次自产程序进局后 readout[absent]，整组读数不能说明每一项均缺失。

## 证据契约与验收

- 已核 War3.exe、Game.dll 的 SHA-256 与 EVIDENCE 一致。E-0333 H4、e0333-hudres-emu.txt §7 和 e0333-hudres-static.txt §3d/§7，FUN_6f3b0e00、FUN_6f3b1560、FUN_6f3b3960、FUN_6f3b4960 四个写方分别刷新，OBSERVER 取本机容器 +0xf0。执行台与静态摘要为已登记输入，无新增 REA job、运行期探针或原版程序启动。
- 门为零时黄金 12345 应显示 1234，木材 250 显示 25。缺人口上限时只省略依赖该项的帧，60/50 时食物为红色。观察者门未知或观察槽缺失不读本机替代。保留完整读数接口的缺值语义。
- 仅消费已有地图覆盖数据和脚本快照。E-0231 走时触发源仍未闭合，E-0245 状态缺失不据此推定初始值。项目台账存在他窗修改，在本文件记录。

## 增补契约

首轮对照均缺 11。E-0269 增补段 e0269b-arm2 原始汇编 0x6f1e8181 取 player+0xf0，尾跳 FUN_6f039860，与 E-0333 H4 同域。观察者显式输入与缺省 false 已在 E-0269 消费注记二登记。仅在脚本快照存在且 11 无直接读值时复用该查询。观察者不能误读本机资源，缺车道、未采样槽和其他状态不补值。原始快照仍按 SetPlayerState 实况报告。

## 同域回归发现的玩家名读写断点

E-0269 补记八 GetPlayerName（0x6f1e3d40）、E-0327 A5 SetPlayerName（0x6f1f6240）和 e0327-player-trig-geom-timer-static.txt 的 Q2.SetPlayerName.off24，沿用 gameclient-string-heap-20261211 读写对契约。原测试要求域内拒绝，已与读方实现不符。生产分发优先进入 E-0327 写方，只写名字文本，原有字符串 ID 写方不可达。验收为有效字符串写后同槽读回同类型同 ID，空串清除，域外不写。不扩大引擎姓名初始化链结论。

## 实现与验证

- stations::read_frames 逐站出字，人口文本和色共用计算。窗口中的提示与资源条共享本帧快照、地图 FoodCeiling 和 UpkeepUsage。ResourceProjection 保留缺失状态列表，station_value 单独处理脚本观察者来源。脚本改名成功时同步文本和串 ID，删除被先行分发遮蔽的重复写方。
- cargo check -p war3 --bin game_client 分别在 render 与 render fontraster win32 下通过。后一配置单线程定向测试 battle_hud_e0333 30、battle_hud_tip_chain_e0333o 12、battle_player_trig_geom_e0327 7、game_client_dota_entry_e0211 1、game_hud_session_e0255 6、hud_emission_wiring2_r342 4、jass_enum_rng_e0269 19，共 79 通过，0 失败，0 过滤。全量未跑（多窗口令）。
- 安装 Maps 树仅 DotA v6.83d.w3x，和 testdata 根的测试文件同 SHA-256 f7bbaad8…2140c。未更改地图、扫描规则或安装目录。自产 game_client 离屏窗口直进安装 Maps 路径，默认和 --open-gate 测试支各呈现 12/12 帧，退出码 0，live_violations=0。两组资源文字 text_quads 从 0 变为 1，不含 FPS。默认 game_ticks=0，显式开门本轮 81。日志 .local/entry-present-20261215/resources-{default,open,fix-default,fix-open}.log。
- 未决：本机槽 1 快照有木材和已用人口，缺 [0,1,4,6,11]。黄金、人口上限、人口上限封顶没有补值。维护文案和资源栏完整显示仍待验。脚本观察者输入的缺省 false 为已有产品承载，并未证明原版初始化路径。默认走时启动条件、完整交互仍待取证。不以显式开门替代真实启动。
