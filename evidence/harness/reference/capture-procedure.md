# 像素参考样本采集作业单

对象：`evidence/harness/reference/` 首个冻结样本（`docs/ACCEPTANCE.md` §9-1）。
目的：替代已丢失的 `reference-user.png`，给 L4 像素面一个可复算、可跨机复现的锚点。
分工：**他机只负责截一张条件正确的图**；区域读数一律在本机统一计算，保证口径单一。

## 一、为什么必须严格照做

采集条件不一致，读数就没有可比性。菜单线已经吃过两次亏（第 40、42 轮：参考侧相位来源被质疑，整轮残差归因作废）。以下每项都影响读数，缺一项样本作废。

## 二、前置校验

1. 原版身份必须与基准一致（`docs/EVIDENCE.md` 基准行）：

```powershell
certutil -hashfile "D:\Games\Warcraft III\War3.exe" SHA256
certutil -hashfile "D:\Games\Warcraft III\Game.dll" SHA256
```

期望前 8 位：War3.exe `487622df`、Game.dll `e04d1716`。不一致就停，换机器或换安装。

2. 使用**隔离副本**：把安装目录整体复制到独立目录运行，不动安装源，避免存档/配置写回。副本内不得有第三方 DLL/插件。

3. 记录系统环境：Windows 版本、GPU 型号与驱动版本、桌面刷新率、DPI 缩放比例。

## 三、屏幕与窗口条件

| 项 | 要求 | 原因 |
|---|---|---|
| 宽高比 | **16:9**（推荐 1920×1080 或 2560×1440） | 原参考图 1999×1125＝16:9；4:3 下 UI 布局与画面构图不同，读数不可比 |
| 窗口模式 | 窗口化（`-window` 或游戏内勾选），**不要全屏** | 全屏切换会改变呈现路径与色彩管理 |
| 窗口尺寸 | 尽量接近屏幕可用区，记录客户区实际像素 | 读数按比例分区，但需知道真实尺寸 |
| DPI 缩放 | 100%（若必须 125%，记录并在截图时确认未发生位图拉伸） | 缩放会重采样，luma 失真 |
| 窗口位置 | 完全在屏幕内，不被其他窗口遮挡 | 截图取的是窗口像素 |

## 四、相位条件

1. **跳过片头**：沿用 K2 标定期配置（`seenintromovie=1`）。
2. 进入主菜单后**静置 15 秒**，让背景模型进入稳定循环，避免截到加载/过渡帧。
3. 鼠标移到窗口外或画面空白处——**不要悬停在按钮上**。悬停会触发高亮态，整块按钮区读数会变。
4. 不要切换到其他页面再回来，直接在主菜单稳态截。

## 五、截图

用系统级截图，**不要用聊天软件截图**（微信/QQ 会压缩、可能缩放）。

推荐 Alt+PrintScreen 抓活动窗口，粘贴到画图，另存 PNG。或 PowerShell 按窗口矩形抓：

```powershell
Add-Type -AssemblyName System.Drawing, System.Windows.Forms
$p = Get-Process War3 | Select-Object -First 1
Add-Type @"
using System;using System.Runtime.InteropServices;
public class W { [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr h, out RECT r);
[DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr h, ref POINT p);
[DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr hdc, uint f);
public struct RECT { public int L,T,R,B; } public struct POINT { public int X,Y; } }
"@
$h = $p.MainWindowHandle
$r = New-Object W+RECT; [void][W]::GetClientRect($h, [ref]$r)
$pt = New-Object W+POINT; [void][W]::ClientToScreen($h, [ref]$pt)
$w = $r.R - $r.L; $ht = $r.B - $r.T
$bmp = New-Object System.Drawing.Bitmap($w, $ht)
$g = [System.Drawing.Graphics]::FromImage($bmp)
$g.CopyFromScreen($pt.X, $pt.Y, 0, 0, (New-Object System.Drawing.Size($w, $ht)))
$bmp.Save("$env:USERPROFILE\Desktop\mainmenu-stand-alt-$(Get-Date -f yyyyMMdd).png", [System.Drawing.Imaging.ImageFormat]::Png)
$g.Dispose(); $bmp.Dispose()
```

**不要裁剪、不要缩放、不要调色、不要压缩。**

## 六、元数据（必须随图一起交回）

| 字段 | 示例 |
|---|---|
| 文件名 | `mainmenu-stand-alt-20261210.png` |
| 像素尺寸 | 1920×1080 |
| sha256 | 用 `certutil -hashfile 图.png SHA256` 取 |
| War3.exe / Game.dll sha256 | 前 8 位即可 |
| 屏 | 主菜单（screen=1 / 主菜单稳态） |
| 相机相位 | 默认（Stand Alternate，未做任何镜头操作） |
| 是否跳过片头 | 是（seenintromovie=1） |
| 环境 | Win11 22631 / GPU 型号 / 驱动版本 / 刷新率 / DPI% |
| 采集人、时间 | — |

## 七、交回后在本机做（不由他机执行）

1. 图存 `evidence/harness/reference/`，元数据填进该目录 README 登记表。
2. 按 4×3 宏格 + 中行首格 + 全帧均算 luma（BT.601：`Y = 0.299R + 0.587G + 0.114B`），替换 `ACCEPTANCE.md` §3 L4 表的「台账读数」列。
3. 若读数与台账旧值（135.3/173.4/140.9 等）偏差超过 ±10，说明丢失的那张图与真实原版有出入——以新样本为准，并把偏差记入任务记录（这会同时修正历史读数）。
4. 样本冻结：此后除基准身份变更不重采。

## 八、常见失败

| 现象 | 原因 | 处置 |
|---|---|---|
| 截图带黑边 | 截的是窗口矩形而非客户区 | 用上面的 GetClientRect 版本 |
| 图片被放大/模糊 | DPI 缩放非 100% 或用了聊天软件截图 | 改 100% DPI，用系统截图 |
| 按钮发亮 | 鼠标悬停在按钮上 | 移开鼠标重截 |
| 画面偏暗/偏色 | 开了 HDR 或夜灯模式 | 关闭后重截 |
| 尺寸与 16:9 不符 | 游戏内分辨率设成了 4:3 | 改分辨率重截 |
