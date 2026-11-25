# E-0303 运行期探针班——机械观察摘录（2026-11-25，菜单台账第 47 轮）

口径=AGENTS.md 2026-11-13 15:58 用户令：窗口模式+窗口移出全部显示器可视范围+只读原语（Toolhelp/OpenProcess(VM_READ|QUERY)/ReadProcessMemory，零注入零写零终止）；收进程=司机侧外部 taskkill。探针与启动器源码留外部工作区 `D:/tools/e0303-probe/`（launch_war3.py/probe_e0303.py，不入仓）；本文件=机械观察摘录。

## 启动记录

- `spawned pid=38220` → `LAUNCH-OK pid=38220 hwnd=0x8f06de swp=True rect=(0,-30000,1152,-29328) offscreen_stable=True`（20×5ms 巡视全程离屏，y=-30000 在档配方）。
- 基准身份副本 `testdata/WarcraftIIIFrozenThrone/War3.exe`（sha256 `487622df…`）+`-window`；Game.dll=基准 `e04d1716…`（同目录）。

## 探针对合

- `PROBE-OK pid=38220 game.dll base=0x7b900000 size=0xcd8000 reloc=True`——**运行基址重定位**，RVA 法（RVA=VA−0x6f000000）全程可用；三跑 reads ok=242667/193818/193k+ **fail=0**。

## 跑 1（75s，槽带解码未修正——fmt 误读真条目+0x1c 句柄域；bgra/帧字节域有效）

- q1_hits=429 samples=4845；uniq 域：gidx {0,1,2}，bgra {(255,255,255,255), (193,193,193,255)}，frame_byte 全 255。

## 跑 3（60s，entry_base=slot−4 修正；bad_head=0；entry 原文 head=2✓）

```
-- uniq (node,gidx,fmt,stripped,bgra,frame_byte) -> n   [16 键，节选]
   (0, 1, 0, (255,255,255,255), 255) … gidx0..17 白件 fmt∈{0,1}
   (4, 1, 0, (193,193,193,255), 255) n=12
-- fmt domain: {1: 829, 0: 2614}
-- stripped domain: {0: 2921, 16: 522}
-- bgra domain: {(255,255,255,255): 3393, (193,193,193,255): 50}
-- (stripped,fmt) pairs: {(0,1): 307, (0,0): 2614, (16,1): 522}
-- entry raw gidx=0: 02000000 00000000 01000000 00000000 5004f216 00000000 01000000 f004f616 00000000
     （head=2✓ +0x04=剥位值 +0x08=恒1✓ +0x10=纹理对象指针 +0x18=fmt +0x1c=句柄——E-0290① 九域对合）
-- ctx+0x38c/+0x3a0 pairs (top): [((31,2),34851), ((12,2),144), ((12,0),19), ((8,2),14), …]
```

## 跑 4（60s，node 键控——节点分解定谳）

```
-- uniq (node,gidx,fmt,stripped,bgra,frame_byte) -> n
   (384762816, {0→fmt1白, 1..5→fmt0白, 9→fmt1+stripped16白, 10,11,14→fmt0, 15→fmt1+16, 16,17→fmt0}) 各 n=288
   (384763368, 4, 1, 0, (193,193,193,255), 255) n=20     ← TL 色记录件（静态色 0.7569×255=193）
   (384763920, 0, 1, 0, (193,193,193,255), 255) n=32     ← TR 色记录件
-- nodes: {384762816: 3735, 384763920: 32, 384763368: 20}
-- fmt domain: {1: 907, 0: 2880}   stripped domain: {0: 3211, 16: 576}
-- (stripped,fmt) pairs: {(0,1): 331, (0,0): 2880, (16,1): 576}
```

## 设备快照（跑 3/4 各 60 快照，稳态逐一同值）

```
enab_cur=127 enab_shadow=127（0x7f 双方恒等=使能差分零触发）
misc_cur=31 misc_shadow=31（+0x38c/+0x508 record 块帧末残留）
fog_mode=0 fog_shadow_mode=0 fog_color=0x00000000 ambient=0x00000000（环境块黑）
fog_density_f=1184645120(=20000.0f) fog_start_f=1195593728(=604.0f) fog_end_f=0（残留参数，雾不生效——见 e0303 增补判读）
light_enable_mirror=[0×8]（8 灯镜像全 0=灯全禁）
light_src_head2=[01 00 00 00 cb c1 ab 43 …/01 00 00 00 68 61 99 c3 …]（前两灯源带残留）
```

## 收进程

- 司机侧外部 `taskkill //IM War3.exe //F` → `成功: 已终止进程 "War3.exe"，其 PID 为 38220`。

## 观察边界（如实）

- 相位=启动→片头→Title（物理键盘门未过，MM 相位未采样——E-0270/台账第 37 轮：Title 门只认物理键盘）。
- q1 带只含通过帧字节门的部件（隐藏件不入带=门语义运行期互证）；KGAO 隐藏件帧字节 0 运行值未直接观测（不入带）。
- `ctx+0x38c/+0x3a0` 影子对含 (31,2)/(12,2) 等帧末残留——写入带归属（UI/其他 6f704950 站）未逐一定性，不引用为菜单部件 fmt。
- fmt 规则（注册 EDX 的静态源）仍未锚——观测面只给 Title 相位 3 节点逐部件值，不硬编码进管线。
