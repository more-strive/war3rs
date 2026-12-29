# P2 原版本地开局对照采集作业单

在 `D:/code/GameCode/war3rs` 的原版 Warcraft III 1.27.0.52240 基线上，为 E-0342 K/L/M/N 和 E-0344 P5 采集菜单 Skirmish 的 Play 按钮与启动 `-loadfile` 的运行期样本。Lost Temple 与 DotA 的四路样本是本轮目标。Booty Bay 的两路实录可作为[对照](e0342m-booty-bay-local-window.md)。当前机器独立桌面复现了 Windows GUI 初始化失败，详情见 [启动实验](e0342-local-start-desktop-block.md)。

## 基线与运行约束

复制原版安装至独立目录运行。核对以下 SHA-256，采用 `-window -opengl` 与既有只读探针。一次只启动一个原版副本，每个用例单独冷启动，以司机侧方式结束进程。探针只用 `Toolhelp`、`OpenProcess(VM_READ|QUERY)`、`NtQueryInformationThread` 和 `ReadProcessMemory`。菜单导航使用窗口消息，对局内 Esc 由司机在获准可见的采集机上输入。进程内存注入、写入、挂起及断点均不在本作业范围。原版文件、探针和启动器留工作区，仓库只接收必要的采样与解析结果。

| 文件或来源 | SHA-256 |
|---|---|
| `War3.exe` | `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2` |
| `Game.dll` | `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a` |
| `war3.mpq:(2)BootyBay.w3m` | `6955c5d27403e8cf82c7b8d14d872395cab21fc8768583d5cac344dfc0cd1b0d` |
| `War3x.mpq:(4)LostTemple.w3m` | `fc476d972232a61c47f3055da86c2ef65456d7c6cb8e4ab6d81e1551cfc3e7ca` |
| `testdata/DotA v6.83d.w3x` | `f7bbaad8b405a803b9355dbd55628c7cb5857e8f9f0af6bd278cd34c43c2140c` |

在隔离副本内用 `Maps\Corpus\` 保留三份地图的原名。菜单从单人进入 Skirmish，在地图列表确认目录和目标条目，再以 `PlayGameButton` 发起。命令行使用相同副本下的相同地图，如 `-window -opengl -loadfile "Maps\Corpus\(2)BootyBay.w3m"`。旧 `(8)Battleground.w3m` 路径采到的是 Booty Bay 资产，本轮用原名记录。

## 要保留的样本

使用获准运行可见窗口的独立 Windows 采集机。将 `.local/local-match-start-20261229/capture-driver-maps.zip` 解压到采集机。重建脚本包时，将外部工作区 `D:/tools/war3-runtime-ws/` 中的 `local_start_capture_20261229_maps.py`、`local_start_hidden_desktop.py`、`frametree.py`、`maplist.py`、`focus.py`、`keydrive.py`、`probe.py` 和 `environment_probe.py` 放在同一目录。`environment_probe.py` 取自 `.local/e0342d/probe.py`。使用 64 位 Python 3.11 或更新版本。驱动逐次复核两个二进制和当前地图的哈希，按实际 `Game.dll` 基址重定位。可见采样走独立采集机。首次取自然装载的四条对照，逐条运行并检查各轮输出。

```powershell
$inst = 'D:\war3-capture\isolated'
$driver = '.\local_start_capture_20261229_maps.py'
$probe = '.\environment_probe.py'
python -B $driver menu temple --inst $inst --probe $probe --out .\menu-temple.jsonl --allow-visible --no-esc
python -B $driver loadfile temple --inst $inst --probe $probe --out .\loadfile-temple.jsonl --allow-visible --no-esc
python -B $driver menu dota --inst $inst --probe $probe --out .\menu-dota.jsonl --allow-visible --no-esc
python -B $driver loadfile dota --inst $inst --probe $probe --out .\loadfile-dota.jsonl --allow-visible --no-esc
```

重采 Booty Bay 时地图参数为 `booty`。每轮指定新的 `--out`。首条有效输入单独复跑，去掉 `--no-esc`。出现 `Press Esc once with Warcraft III focused` 后，司机在 10 秒内按键一次，随后回填是否实际按键。装载空格对照使用 `--space --no-esc` 并另取文件名。

1. 菜单在点 Play 前开始轮询，直进从 Game.dll 可读时开始。保留原版版本和哈希、地图实际路径和哈希、启动参数、进程开始和退出结果。
2. 同轮采集屏枚举、`env+0x278` 记录态、`env+0x610` 本地槽、`env+0x13c` 的 `0xb8` 字节描述符、`+0x1f4` 长度及 `+0x1f6` 的槽带，保存 `env+0x2dc` 网槽字节及 `env+0x290` 的 PID 查表结果。同步保留 NGS `0x6fbe4fe0` 指向对象的 `+0x18` 带、`+0x1c` 计数、`+0x20` 指针、9B 记录及 `+0x44` 中继表和 `+0x74` 反查表。CGameWar3 从 `0x6fbe4238` 取，保留其 `+0x2bc` 头及 `+0x2c0` 的 12 个 dword。玩家从内联 `+0x58+4×玩家号` 取，分别读 `+0x268/+0x270/+0x278`。屏 1 另采 CLoading 的 `+0x168`、`+0x1e4`（W3I 预设或自定义装载资产在场旗）、`+0x1f4` 和定时器字段。留存 GameStart 前后变化，依 E-0342 K2 比较解包和重建结果。
3. 从 `0x6fbf146c` 活动链定位 NetClient 会话。采 `+0xc` game id、`+0x5c` 描述符、`+0x130` 状态、`+0x11c` 参与者链和 `+0x148` 本机记录。保存参与者 `+0xb4` pid、`+0x44` 玩家号及 `+0x80` 完整值，具体比较 `0x10000` 发送位与 bit0 回执位。尝试在 EvtSched 槽 `0x18` 捕获 `0x10/0x19/0x1b/0x1c`，标出活动队首或池残项，保留活动头可验证的完整载荷。以单调时钟记每条样本及最大采样间隙。跨过采样间隙的位变化和完成调用来源记为未判。
4. 自然完成用例在装载阶段不发送按键。记录装载完成迹象、玩家初始投影和至少两次递增的 `env+0x1c70`。另轮验证输入时，以 `CGameUI+0x1b4` 进入 `CGameUI+0x228` 的非空对象为观测依据，并与操作者回执关联。若只有输入或提示记录，标输入未确认。DotA 若等待装载输入，另取受控空格样本并保留按键时间。
5. DotA `-loadfile` 若回落菜单，保存命令行路径、加载阶段、错误或静默回落及是否进入会话，结合 E-0228 判断当前样本实走分支。

每个用例交回 JSONL、日志 SHA-256、地图名、入口、运行环境、采样间隔、最后观察到的状态与未观察到的字段。只有达到相应判据的用例才登记走时或有效输入。主菜单参考帧按 [独立作业单](../harness/reference/capture-procedure.md) 采集。
