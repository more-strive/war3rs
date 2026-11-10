# ADR-0018：滚轮缩放 = 透视相机距离场（w3render 现行为 ≠ 原版，差距三层）

日期：2026-11-09 ｜ 状态：主体定案（ADR-0015 通道 Q6，1.27 Game.dll 实证）；
OnWheel 步长/限值常量一项残留，续探路线已写明

## 问题

用户指出：原版 WC3 滚轮是「3D 俯视↔平视」的透视相机运动，不是 w3render
现行「整个区域等比放大」的正交缩放。w3render 现行滚轮链
（`w3render/src/app/input.rs` → `Camera::zoom_at`）只乘 `scale`
（每格 ×1.15，clamp [0.04, 4.0]，屏幕中心锚点），W7 斜视档下倾角恒
yaw90/pitch52 不参与——与原版观感确实不同。本 ADR 走 ADR-0015 定点
逆向通道把原版滚轮→相机的真实机制钉到证据上，为 R4 相机升级立据。

## 目标与版本

`testdata/WarcraftIIIFrozenThrone/Game.dll`（13,187,048 B，
1.27.0.52240，sha256 `e04d1716…`）。**与 ADR-0015 首案分析目标同一
摘要**——首案文本标注「1.26 Game.dll」系命名笔误（该副本与本文件
逐字节一致，版本字段 1.27a）；相机属纯表现层非精度敏感语义，无
1.26 差分义务。分析器 Ghidra 12.1.4（REA 6.8.0），证据 JSON 在
`D:\tools\rea-demo\ev_*.json`（探针件，仓库外）。

## 定案

### 1. 用户判断成立：原版滚轮 = 透视相机距离场运动

引擎相机是**字段制透视相机**（distance/AoA/FOV/rotation/zOffset…各自
独立存储、可插值），滚轮消息最终驱动 distance（及可能的 AoA 联动，
见残留）字段变化——透视投影自带近大远小，拉近时视线趋平、拉远趋俯，
观感即「俯视↔平视」。与 w3render 的 2D 正交 `scale` 缩放是两种模型。

### 2. 消息链：WM_MOUSEWHEEL → 格数 → 焦点视图虚调用（FUN_6f1512c0）

鼠标消息分发函数 `FUN_6f1512c0`（比较点 `0x6f151528`，cmp eax,0x20a）：

```c
else if (param_2 < 0x20b) {
  if (param_2 == 0x20a) {                    // WM_MOUSEWHEEL
    view = FUN_6f149750();                   // GetFocus → FUN_6f149710
    if (view) {
      (**(code**)(*(int*)view + 0x44))(      // vftable 槽 +0x44 = OnWheel
        (int)(short)((uint)param_3 >> 0x10) / 0x78 );  // 高字有符号 delta ÷120=格数
      return 0;
    }
  }
```

- 滚轮 delta 取 wParam 高 16 位有符号值，**÷120（WHEEL_DELTA）归一化为
  整格数**——一格一次事件，无平滑累计（平滑在相机 tween 侧）。
- `FUN_6f149750` → `FUN_6f149710`：遍历视图容器（`[ecx+0x18]` 计数 /
  `[ecx+0x1c]` 数组），对每个元素调 vftable+0x4c（焦点判定，
  `GetFocus()` 比对），命中者即战略视图/菜单视图。OnWheel 体
  （vftable+0x44 目标）为**残留**，见下。

### 3. JASS 相机 native 三件套（注册链实锤）

名字串（0x6f96e6f8 `SetCameraField` / 0x6f96ea74 `GetCameraField` /
0x6f96e708 `AdjustCameraField`）以 `push <签名串>; mov edx <名字>;
mov ecx <实现>` 序列注册（两套 JASS 环境各一份，第二副本
`SetCameraField` 实现=0x6F70A0C0）：

| native | 实现（主环境） | 核心 |
|---|---|---|
| SetCameraField | **0x6F1F4170** | → `FUN_6f345760(field, value, duration, 1)` |
| GetCameraField | **0x6F1E19F0** | → `FUN_6f343000(field)` |
| AdjustCameraField | **0x6F1DA6C0** | → `FUN_6f340fe0(field, value, duration, 1)`（现值+增量） |

### 4. 字段分发（FUN_6f345760 / FUN_6f343000 / FUN_6f340fe0）

switch 字段 id（float 型 switch，0..13）：**0=TARGET_DISTANCE、
1=FARZ、2=FOV、4=ROTATION、5=ANGLE_OF_ATTACK、7=LOCAL_YAW、
8=LOCAL_ROLL、9=ZOFFSET、11/13 扩展位**（3/6 不经此路）。角度字段
一律 `×π/180` 转弧度后走角度设置族（FUN_6f045720→FUN_6f0458a0），
线性字段走 FUN_6f03afb0；两族最终汇入同一属性漏斗。`duration≈0`
（<0.001）直设；`>0` 转 `FUN_6f341600(field, duration, rate)` 建
tween 作业（FUN_6f03af40 造 → FUN_6f2644d0 提交）——滚轮的平滑观感
来自这套作业系统。

### 5. 属性存储：句柄对象 + min/max 双向钳制

写侧 FUN_6f03afb0 / 读侧 FUN_6f03adf0 都对 `FUN_6f037350()`（通用
句柄表解析，ECX=句柄 EDX=类型校验，全局表 `DAT_6fbe40a8`）解析出的
属性对象做同构钳制：**`[obj+0x80]`=下限、`[obj+0x84]`=上限**——
低于下限取下限、高于上限（且≠上限）取上限、区间内放行。读侧同样
钳制 ⇒ 引擎保证 GetCameraField 永不越界。距离的滚轮限值就存在这对
偏移上（数值来源见残留）。

### 6. 引擎默认相机（双源一致，语料自洽锚）

全局重置 `FUN_6f343460` 与 CGameUI 成员重置 `FUN_6f344b70`
（thiscall）硬编码同一组默认：

| 字段 | 值 | 证据常量 |
|---|---|---|
| AoA | **304°** | `5.305801 rad`（=304°×π/180） |
| distance | **1650** | `1650.0` |
| FOV | **70°** | `1.2217306 rad` |
| rotation | **90°** | `1.5707964 rad` |
| farZ | **5000** | `5000.0` |
| zOffset | 100 | `100.0` |

与 World Editor 相机默认完全一致——初始画面（未滚动）以此为准，
滚轮在 distance 轴上下限内运动。

### 7. 排除项：滚轮缩放无用户设置项

注册表选项表（`0x6f951038`，{名字, 类型, ?，默认串} 结构）中
`mousescroll`=50 是**边缘滚动速度**（鼠标推屏），`mousescrolldisable`、
`keyscroll` 同表——滚轮缩放不在任何设置面，纯硬编码。UI 属性表
（0x12A~0x13B：`Camera`/`CameraAoA`=310/… 为 UI 框架 FDF 属性 id，
与战略图相机无关，勿混）。ZOOMEDINONLY 音效门证明引擎内有「拉近
状态」判定（读相机距离做阈值），从旁印证距离场是滚轮直接驱动量。

## 残留（唯一未钉死项）

**OnWheel 体**（焦点视图 vftable+0x44 目标函数）内的三个数：
①每格 distance 步长；②距离上下限常量（或其推导式）；③AoA 是否
随 distance 联动及联动式。静态续探路线（成本高）：从 FUN_6f149710
的视图注册链定位战略视图类 vftable 取槽 17。**推荐动态探针（更快）**：
真机跑图 + 观测——滚轮逐格滚动时经 JASS `GetCameraField`（或调试器）
采样 TARGET_DISTANCE / ANGLE_OF_ATTACK 序列，直接量出映射曲线与限值
（表现层数值，1.26/1.27 同判）。落实现刀前补此证据。

## 对 w3render 的含义（方向，不落刀）

差距三层，R4 相机升级按层拆刀：

1. **投影模型**：正交 → 透视（fov 70°、farZ 5000 同参）。这是「观感
   1:1」的根，Bevy 侧即 Camera3d Projection::Perspective 替换正交斜视。
2. **滚轮语义**：`zoom_at`（scale×1.15）→ distance 字段逐格步进 +
   tween 平滑 + min/max 钳制；pan/跟随语义保留。
3. **Impostor 体系耦合**（大刀边界）：单位 impostor 画布按
   yaw90/pitch52 光栅、装饰物为世界烘焙静态网格（ADR-0016 实施期
   决策）——透视+可变距离下固定视角 impostor 失效，需 16 朝向桶
   或实时 3D 渲染，属独立后续刀，勿与本刀捆绑。

排期建议：残留证据（动态探针）→ 投影+滚轮刀（1+2 可一刀）→
impostor 随动刀（3）。「可玩口径」下 3 是 R4 观感 1:1 的必要件。
