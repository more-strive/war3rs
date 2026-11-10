# 原版库存栏布局证据（2026-11-09）

目标：本机 Game.dll，SHA-256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`。REA/Ghidra 12.1.4 常驻会话查询；地址为该镜像 VA。

## 已直接观察

`CInventoryBar.cpp` 字符串 `0x6f992580` 的引用 `0x6f381cb9` 位于构造函数 `0x6f381bf0`。构造函数安装 CInventoryBar vtable，循环创建六个格子：

```c
set_dimension_58(0x3d000000); // float 0.03125
set_dimension_5c(0x3d000000); // float 0.03125
set_point(0, parent, 2,
    (slot & 1) * 0.04 + 0.01875,
    -0.0021875 - (slot >> 1) * 0.038125, 1);
```

因此两列三行及槽序是代码直接证据；不是图片估算。`0x6f0bd960` / `0x6f0bd7c0` 分别写对象 +0x58 / +0x5c 并触发布局更新。它们的宽高轴含义仍需后续坐标解算交叉核对。

父对象来自 CInfoBar 构造函数 `0x6f380f40`，调用 `0x6f381bf0(in_ECX)`，结果存入成员 0x52。CInfoBar 自身相对父对象的点约束为 `(6,parent,6,0x3e9e6666,0,1)`，尺寸字段为 `0x3e40a3d7` / `0x3de9999a`。

## 本轮落地与边界

客户端六格由一排改为两列三行，保留槽编号及交互组件。尚未将上述相对偏移直接用作屏幕绝对坐标：锚点枚举、尺寸轴、父框动态切换和宽屏换算还没形成完整证据链。当前固定像素尺寸、HUD 整体位置、命令卡与头像都不能宣称原版一致。

ConsoleUI 的九块底图已经读取 MPQ 内 FDF 的尺寸、UV 与边缘锚点；这只能证明 FDF 接入，不能证明最终屏幕像素一致。
## 后续布局接入

库存格改为与 ConsoleUI 同源的 0.8×0.6 画布换算：格尺寸两轴均为 0.03125，步距 0.04 / 0.038125；去掉会额外改变步距的像素 margin，禁用 flex 收缩。技能组与物品组改为左右并列，避免三行物品叠在技能下方超过底栏。该换算是当前客户端映射策略，宽屏时仍未获得原版引擎公式的证明；不据此宣称像素一致。

## Header FDF 接入

ResourceBar.fdf：框宽 0.33828125、高 0.0218；三额的 TOPRIGHT 横偏移为 -0.26484375 / -0.178125 / -0.09140625，纵偏移 -0.003125，字号 0.01。客户端已替换旧 36px 三块色板，预留第四区，图标与维护费数据尚未接入。根框暂贴顶部、距右侧 0.032；该根位置是待核对的客户端策略，不属于已证实引擎常量。

UpperButtonBar.fdf：四格顺序 Quests/Menu/Allies/Chat，格宽 0.085、高 0.022，首格左偏移 0.002。客户端已增加禁用态文字布局，未实现面板交互和原版按钮贴图，不冒充可用按钮。REA 已定位构造函数 CResourceBar=0x6f383c30、CUpperButtonBar=0x6f3852f0；构造函数未给出根框最终挂载坐标，仍需追初始化路径。

顶部贴图接入：MPQ UI\war3skins.txt 的 Human 默认节将 UpperMenuButtonTexture 映射到 UI\Widgets\Console\Human\human-console-buttonstates2.blp；使用 UpperMenuButtonDisabledBackground UV [0,0.6640625,0.5,0.671875]。资产由宿主解码传入 ConsoleSkin，渲染端裁剪挂载。未分发资产。
