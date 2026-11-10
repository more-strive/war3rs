# ADR-0021：客户端重写首轮 REA 契约复核

日期：2026-11-10 ｜ 状态：设备状态复核完成；MDX 映射与最终画面对照未完成

配套：[ADR-0020](0020-client-first-rewrite.md)、[客户端路线](../CLIENT_REWRITE.md)。
通道：`D:/tools/rea-snapshots/rea-job.mjs`，常驻 REA 6.8.0 / Ghidra 12.1.4。
目标：`testdata/WarcraftIIIFrozenThrone/Game.dll`，13,187,048 B，
SHA-256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`。
本轮由本地 Get-FileHash 与 REA open_binary 独立确认一致。

## 1. 本轮实际执行

冷桥重新导入，Ghidra 日志报告自动分析成功，自动分析约 574 s；首个四调用
job 合计约 593 s。后续共享热会话 job 为 22–74 ms，未重复启动分析器。
原始证据以下列文件为准，保存在工具工作区，不提交二进制与完整伪代码：

| spool 结果文件 | 主要内容 |
|---|---|
| `out-20261110010538-client-rewrite-20261110-5c8a.json` | 目标身份、字符串、设备 flush/状态缓存反编译、FilterMode 字符串 xrefs |
| `out-20261110011229-client-contracts-20261110-csr5.json` | AddAlpha/WrapWidth/WrapHeight/MainMenu 源码路径引用 |
| `out-20261110011356-client-mapping-20261110-6hb7.json` | ReplaceableId/CLayer 源码路径引用、flush 调用方 |
| `out-20261110011652-client-layers-20261110-h1cl.json` | CLayer 分配器、alpha 表访问器、菜单回调、寻址表字节 |
| `out-20261110011717-client-layer-ctor-20261110-z8at.json` | CLayer 构造器及出向引用 |
| `out-20261110011750-client-texture-state-20261110-lb1p.json` | CLayer 绑定过程、设备采样表字节 |
| `out-20261110011810-client-filter-map-20261110-cnik.json` | CLayer 状态字节传播、层节点排序 |

注意 REA 输出需先解析 `content[].text` 的 JSON，再读 `normalized_result`；
不能将 isError/空引用/函数解析失败当作有效语义结论。

## 2. 设备状态缓存：复核通过（观察）

`FUN_6f0ef3a0`，入口 `0x6f0ef3a0`：

```c
slot = (slot + 7) & 0xff;
// this+0x748 起，stride 0xc：type / state / value
if (entry.state == -1 || entry.value != new_value) {
    device_vcall(type, state, new_value);
    entry = {type, state, new_value};
}
```

实际表查找同时匹配 type/state，最多探测 256 次。此结论只表明状态去重，
不能据此推出「所有资产永不重载」等更强结论。重写应保持稳定材质/资源身份。

## 3. 混合与 alpha test：设备层复核通过，MDX 映射仍未决

`FUN_6f0efe30`，入口 `0x6f0efe30`，明确在设备模式非零时分别设置：

```c
SetState(0, 0x1b, 1);                       // blend enable
SetState(0, 0x13, SRC[device_mode]);
SetState(0, 0x14, DST[device_mode]);
SetState(0, 0x0f, 1);                       // alpha test enable
SetState(0, 0x19, 7);                       // GREATEREQUAL
SetState(0, 0x18, FUN_6f0e5200(device_mode));
```

`FUN_6f0e5200` @ `0x6f0e5200` 已反编译，直接访问
`0x6fb66618 + mode*4`。设备模式为 0 时关闭 blend 与 alpha test。
本地 PE 读表与 ADR-0019 §7.5 三表字节一致。

这证明 alpha blend 和 alpha test 可同时开启，旧方案把两者都交给
`AlphaMode::Mask` 不能表达原版设备状态。**仍不能将 device_mode 等同 MDX
FilterMode**：本轮 FilterMode/AddAlpha 字符串的精确 xrefs 为空，
没有取得 MDX 二进制层到设备枚举的映射；不据此宣称 AddAlpha 被折叠。

## 4. 新确认：U/V 寻址模式分别由设备状态位控制

同一 `FUN_6f0efe30` 的纹理分支（观察，摘录）：

```c
flags = *(uint *)(texture_state + 0x20);
SetSampler(stage, 1, ADDRESS[(flags >> 2) & 1]); // U
SetSampler(stage, 2, ADDRESS[(flags >> 3) & 1]); // V
```

`read_bytes(0x6fb66d28, 8)` 返回 `0300000001000000`，即 `[3,1]`。
按 D3D9 枚举，3=CLAMP，1=WRAP。因此**设备纹理状态** bit2/bit3 分别
控制 U/V 的 clamp/wrap，0=Clamp、1=Wrap。该字段低两位还索引三列采样表：
`0x6fb66cf8/0x6fb66cfc/0x6fb66d00`，本轮取回字节但未闭合上游语义。

边界：**还没有证明 TEXS.flags 原始位到此字段的换算**，不能把上述 bit2/3
直接写回 MDX flags 定义。下一步追纹理创建/绑定时 `+0x20` 的写入源，
并用非 repeat 素材与 UV 越界场景交叉。现有像素供给结构丢失采样状态的
问题已由代码审计确认，改造需保留 sampler 描述。

## 5. 新入口：CLayer 与客户端菜单

| 入口 | 实际观察 | 下一跳与边界 |
|---|---|---|
| `CLayer.cpp` 字符串 `0x6f95a6d8` | xrefs `0x6f098ca2`、`0x6f099bd5`；前者所在 `FUN_6f098c70` 分配 0xb4 字节，再调 `FUN_6f097050` | 构造器写 `CLayer::vftable`，调用 `FUN_6f09d2b0` 绑定；这是层对象，不等于已找到 MDX 解析器 |
| `FUN_6f09d2b0` | 更换 `this+0x20` 引用计数对象，读取源 `+0xac` 字节经 `FUN_6f09ca50` 传播到层 `+0xac` | 此字节语义未定，不因名字而认作 FilterMode；虚调用 `vtable+0xa4` 待追 |
| `FUN_6f098390` | 层节点按源对象 `+0xa8` 排序 | 排序字段语义未定，不认作透明距离排序 |
| `CMainMenu.cpp` 路径 `0x6f985270` | 多个 xrefs，包括 `0x6f2ceefb`；所在 `FUN_6f2cee20` 读取事件 `+0x18/+0x1c`、处理 this+0x5dc 位图并调后续流程 | 菜单回调实际入口已定；各事件和单机/战役状态切换尚未映射 |

`MainMenuFrame` / `SinglePlayerMenu` / `CampaignMenu` 等串与 RTTI 均在目标内，
仅证明资源/类型存在，不证明功能链已完成。优先从菜单源码路径调用方继续。

## 6. 决策与未决

- 可以开始设计独立的纹理采样契约与可组合的材质状态描述，避免继续丢字段。
- 资源覆盖、ReplaceableId→玩家颜色、MDX→设备混合枚举、深度/排序/UV
  与动画完整语义仍需继续逆向和原版画面对照，C0 尚未退出。
- 本轮没有修改 Rust 渲染实现，没有新 FPS 测量，不能宣称画面或性能已修复。
- 原版没有 shader/LOD 的旧结论本轮未验证；未命中字符串不足以证明不存在。
