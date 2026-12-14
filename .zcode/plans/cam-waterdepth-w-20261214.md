# CAM-WATERDEPTH-W 任务记录（2026-12-14，水体深度交互接线窗，battle 台账 **R322**〔开工实读前沿 R321＝CAM-WATERROW-EV 12b6a65f 顺延零撞号〕）

## 目标

R321 沿留②：pass1 深度附着＋水体管线深度态（增补十 A 节六位机位转录——水体 record_mask bit3＝test LEQUAL 生效＋DepthMask 写关；地面 record=0 全生效）。

## 证据 ID / 依赖（查库先行零新取证）

- E-0300 增补十 A 节（CGxDeviceOpenGl 设备态机位）：六位施加器 bit2=glDepthFunc（生效→LEQUAL/否则 ALWAYS）＋bit3=glDepthMask（缓存写）；极性 `effective=base&~record&bit`；record_mask 8/9 双态＝bit3 记录。
- ev52-b/c/d（本窗预检三 job 11 调用零 isError）：FUN_6f704950 6B 薄壳→6f197840（getter）+6f704970（暂存态机：fmt/EDX/ECX 记 DAT_6fbedb08..1c→6f0e34b0 冲刷=设备 vtable+0x98 虚调）＋6f705120（mode3/4 索引展开）——深度态本体即增补十已闭合面，ev52 链证毕不半追。

## 落码

1. `frame3d.rs`：pass1 深度附着（ensure_depth Depth24Plus，Clear 1.0/Store）＋`one_shot_depth_view` 共享助手。
2. 管线深度态：geoset＝LEQUAL+写开；water＝LEQUAL+**写关**（record bit3 转录）；overlay/textured/diagnostic＝**Always 直通+写关**（NDC 验证面编码无相机域——不同空间深度测试无意义，wgpu 30 pass 附着面要求全管线同格式＝Always 声明形；真实投影接线后 reopening 沿留）。
3. 模块内 oracle 直绘面（geoset/overlay/textured/diagnostic 四处）同步一次性深度附着（pass 附着面全管线同格式要求）。

## 验证（定向；全量未跑〔多窗口令〕）

- **零回归**：水套件 11/11＋owner_team 2/2＋camera 3/3＋e0282 7P＋wpm 6P＋geoset 5P＝与本窗触及前持平。
- **HEAD 全量对拍隔离**＝三处红（geoset composite 1F／e0282 parity 1F／wpm 2F）**在 HEAD 同字节同数红**＝本机既有红族（wgpu 30.0.2 漂移面；非本窗触及，勘正归其域窗）。
- **DotA 真档锚全持平**：SCENE-WATER blocks=120 quads=1133 tex=45of45＋ANIM tex_idx=3@frames=310＋WATER-PX water_px=40686/coverage=459514＋PRESENTED terrain=1 world_instances=4932。
- cargo check --lib/--bins EXIT=0；rustfmt --check CLEAN。
- 零 War3.exe 启动/attach、零运行期探针、零视觉判读。

## 班中实录

1. wgpu 30 深度态＝Option 形（depth_compare/depth_write_enabled）。
2. wgpu 30 规则＝有深度附着 pass 内全管线须同格式（None 管线不可入深度 pass）——NDC 面管线走 Always 声明形（两轮回退即检即改）。
3. 三处套件红经 HEAD 全量对拍隔离＝既有红族（零本窗回归）。
4. terrain_geoset_gpu.rs 混合行尾一笔即检即归一（LF 域统一）。

## 沿留移交（R323 起）

1. overlay/textured/diagnostic 真实投影接线（NDC→相机域）＝深度域 reopening 沿留。
2. 本机既有 GPU oracle 红族（geoset composite/e0282 parity/wpm×2——wgpu 30 漂移面）勘正归其域窗。
3. 岸波帧动画接线（独立窗）＋多水层。
4. R317 沿留①③原样（关系色域链他窗在途避让／doo 时序声明面）＋R279 清单余项。
