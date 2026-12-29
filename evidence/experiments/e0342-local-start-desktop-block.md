# E-0342 L 本机独立桌面启动记录（2026-12-29）

- 会话为本机控制台 Session 1。启动前显示器可视矩形 `DISPLAY1=(0,0,1536,960)`、`DISPLAY2=(3072,0,4992,1080)`，坐标为左右端点。原版副本由 `.local/e0342d/inst_melee` 的本地文件复制，原版安装源保持隔离。未加载外部插件。
- `War3.exe` SHA-256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`，`Game.dll` SHA-256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`。窗口参数 `-window -opengl`。使用单独、未切换为输入桌面的 Win32 桌面启动。巡视在创建后将可枚举窗口移至 `y=-30000`。
- Tk 测试窗 PID 在输入桌面的窗口枚举为空。私有桌面 `War3Evidence_75471c16469f`，输入桌面 `Default`，矩形从 `(26,26,1178,673)` 移到 `(0,-30000,1152,-29353)`。32 位 `SysWOW64\winver.exe` 也隔离成功。私有桌面 `War3Evidence_4f9d9355a29b`，输入桌面 `Default`，矩形从 `(35,39,582,455)` 移到 `(0,-30000,547,-29530)`，输入桌面的窗口枚举为空。

| 尝试 | PID | 私有桌面 | 命令行参数 | 结果 |
|---|---:|---|---|---|
| 1 | 47232 | `War3Evidence_924302a8f8d6` | `-window -opengl -loadfile Maps\Corpus\(2)BootyBay.w3m` | 等待主窗口时进程已退出。启动器初版未读退出码。 |
| 2 | 19004 | `War3Evidence_72a8edc20b23` | `-window -opengl -loadfile Maps\Corpus\(2)BootyBay.w3m` | 等待主窗口时进程已退出。`GetExitCodeProcess=0xc0000142`。 |
| 3 | 57152 | `War3Evidence_9b3af1d03ba4` | `-window -opengl` | 去掉 `CREATE_NO_WINDOW` 后仍在主窗口前退出。`GetExitCodeProcess=0xc0000142`。 |

三个启动日志均只有 `launch` 行，输入桌面均为 `Default`。SHA-256 依序为 `e26b3ea2c23f2d68394dbb847a04777f3fd0b1c565edc0620252d3b12ec28552`、`2d507daa849e743faf65e23acdbd089b27bbfb94c08b41058542f737a0b19a1e`、`739856475f33c8860c994239eb5ce9284d84eb5bed7061eb71d21f9e372392eb`。日志留 `.local/local-match-start-20261229/`，启动器与探针源码留 `D:/tools/war3-runtime-ws/`。

`0xc0000142` 对应本机 Windows SDK `ntstatus.h` 的 `STATUS_DLL_INIT_FAILED`，出错模块未定位。未到探针 `OpenProcess`、会话采样或按键阶段，结束后无 War3 进程残留。实验只说明本轮启动通道结果，不能用于判定地图分支。
