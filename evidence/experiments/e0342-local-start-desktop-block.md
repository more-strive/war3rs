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

## 启动阶段定位与 DLL 对照（2026-12-29）

Windows 11 Build 26300。沿用已复核哈希的同一隔离副本，`-window -opengl`，输入桌面 `Default`，独立桌面 `War3Evidence_9848474f2c51`。两侧窗口枚举都为空，原版 PID `23852` 再次返回 `0xc0000142`。

- 官方系统 ETW provider `Microsoft-Windows-Kernel-Process`，关键字掩码 `0x50`（进程 `0x10` 与映像 `0x40`），level 4。按 PID 从 `Get-WinEvent -Path ... -Oldest` 读事件 1/2/5/6，计数为 `1/1/35/35`。事件载荷 `CreateTime` 到 `ExitTime` 约 19.63ms，结束事件 `ExitCode=3221225794`。映像事件含 `SysWOW64\user32.dll`、游戏副本的 `Storm.dll`、`Mss32.dll`、`msvcr120.dll`；35 条映像加载事件没有 `Game.dll`。E-0001/E-0034 的启动壳通过显式 `LoadLibraryA` 装入 Game.dll，本次未观察到该站的装载结果。映像记录反映映射，不能直接判某个 DLL 的初始化回调结果。
- 独立自制 32 位控制程序以同一个安装副本为工作目录。逐进程调用 `LoadLibraryW`，按成功返回 0，否则返回 `GetLastError()`，不调用 DLL 导出。`user32.dll`、`gdi32.dll`、`Storm.dll`、`Mss32.dll` 在 `Default` 均为 0，在同配方独立桌面均为 1114（`ERROR_DLL_INIT_FAILED`）。副本 `msvcr120.dll` 在独立桌面为 0。用 Visual C++ 19.29 与 Windows SDK 10.0.19041.0 x86 编译，源码与生成件留实验目录。
- 只静态链接 USER32 的 32 位 GUI 控制程序也复现 `Default=0`、独立桌面 `0xc0000142`。该程序不加载 Warcraft 文件，入口只有 `GetDesktopWindow` 和成功返回。这将可复现条件收窄到当前启动方式下的 Windows GUI 初始化；仍未定位 War3 那次退出的具体初始化函数。进程创建 flags `0`、`0x08000000`、`0x8` 的动态 USER32 对照都返回 1114。
- ETW 无需向 War3 打开探针句柄。会话已停止，末尾核验无 War3 进程残留。仓库摘录 [e0342-local-start-image-loads.tsv](e0342-local-start-image-loads.tsv) 保留目标 PID 的事件头时间戳与必要字段，映像路径缩为文件名及系统目录类别，SHA-256 `a7f2774a62391a54e6b6874c69b273cd531a9246fcce12d17ffdcef0de87f0b9`。原始 ETL 会带同一时段无关系统进程事件，留 `.local/local-match-start-20261229/startup-images.etl`（SHA-256 `a873bcf3bfbfe6a27a7061cc9380e087efb9cc013876e33d512aa865eb3cccc8`）。同目录 `startup-images-war3.json` 为按 PID 过滤的事件摘录，SHA-256 `fb23ac499c32204d661369a803fd62dc3a67f1471937843c732ec4e0c563c4f6`。对照输出 `desktop-dll-control-paired.log` / `desktop-dll-control-static.log` 的 SHA-256 为 `ed99b81ef7bbd97182ee6281e8aa917b3db695099f1b6ddddd707072941d7d87c` / `f777b14c965dfa23d06c3530cbf84e5296726e267603ac9ae2c6e3c3a4774f70`。

## 窗口创建参数对照

用自制 x86 GUI 程序复现 E-0012/E-0018 的 OpenGL 窗口化主窗参数。程序用 `CreateWindowExA(0x40000, …, 0x06cf0000, CW_USEDEFAULT×4)` 创建隐藏窗，再调用 `ShowWindow(SW_SHOWNORMAL)`。父进程在创建前传入 `STARTF_USEPOSITION` 与 `(0,-30000)`，子进程分别记录创建和显示后的矩形及 `MonitorFromRect(MONITOR_DEFAULTTONULL)`。第一次检查发现相交就销毁窗口。只运行了自制程序。

| 子进程启动参数 | 退出码 | 子进程读数 |
|---|---|---|
| 默认桌面，启动位置 `(0,-30000)` | 0 | 创建与显示后均为 `(0,-30000,1360,-28900)`，显示前后监视器查询均为空。 |
| 显式 `WinSta0\<私有桌面>` 或仅私有桌面名 | `0xc0000142` | 无程序入口输出。 |
| 显式私有桌面并允许继承该桌面句柄，或先切换父线程桌面 | `0xc0000142` | 无程序入口输出。 |
| 空 `lpDesktop`，尝试继承句柄或切换父线程桌面 | 0 | 子进程报告桌面为 `Default`。 |
| 显式非交互窗口站及其 `Default` 桌面 | `0xc0000142` | 无程序入口输出。 |

显式私有桌面对照在 PE GUI 子系统版本 5.01、6.00、10.00 均返回相同退出码。主窗对照支持用启动参数在首次显示前指定位置；原版另有 E-0034 的无父窗口错误框和 E-0012 的显式坐标辅助窗，这个对照未证明它们会离屏。本机没有注册的 Hyper-V 来宾，Windows Sandbox 功能处于禁用状态，当前 PowerShell 无远程会话。可见窗口采样仍按他机作业单执行。

对照源码、命令和日志留于 `.local/local-match-start-20261229/window-control/`。主对照 `result.log` SHA-256 `bff6c1548266ebe23f0147c98c83fc1440496286905dc9a45587c455f1e4cfc5`，`control.c` 为 `eb8c3206080ae59677efe8b12acc17ac8a988e3c4e6d7fad93dc85e6a269ecc3`。
