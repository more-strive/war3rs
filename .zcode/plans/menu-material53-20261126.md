# 菜单第 53 轮：E-0303 材质定稿消费（2026-11-26）

- 目标：只在菜单 Background/TopLeft/TopRight 模型绘制消费 E-0303 第 52 轮契约 4/7/8，不改对局模型、Title/Logo 装配、计时或序列。基点 `5a9a4e14`；原版 War3.exe `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`、Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a` 实测同登记。
- 依赖：E-0303⑪–⑮、E-0234 m/n、E-0274③④；`evidence/summaries/e0303-model-matfmt.txt` 哈希 `dd3999cdb46ab8b3f3340f0293cd7ee56303a5ef70db6a6b4e7b102f4997b48d`。E-0234 原始输出 `evidence/raw/out-20261115045829-e0234m-predraw-l3zz.json` 以 normalized JSON 核对设备消费站；资源沿用 E-0130 覆盖序、E-0303 `_exp` 模型 LAYS/GEOS/GEOA 原值；本窗零新 REA、零原版进程启动/attach。
- 契约/验收：输入 filter 0..6 和域外值期望档 `[0,1,2,3,3,4,0]` 和域外 0；档 3 以 SRC_ALPHA/ONE、ref 4 作 alpha 测试（档 1 ref 192）。静态 LAYS α 量化至独立帧字节因子，叠乘 KGAO 可见度字节，纹理 alpha 合成后再测试/混合；基色 RGB 保留、基 alpha 恒 1。渲染态旗按⑭写方，GPU 开关包含 LEQUAL/ALWAYS、深度写和背面剔除（OpenGL 1.3 §3.5.1 的 CCW/BACK 初值，非另设菜单绕序）。相同 fmt 但深度/剔除状态不同不得共用管线。菜单语料不消费灯光和雾；不改对局原承载。
- 验收输入：真档 `_exp` 的 gs0/gs9/gs15 进档 1、gs6/7/8/12/13 进档 3且层 alpha 非 255；带 KGAO 的五件在 Alternate 仍隐藏；用合成像素分别验证加色与 alpha 门、同档异深度旗、启用背面剔除。官方门 `./war3rs.ps1 test`。原版同相位同宽高比对拍另约，不作为本窗已完成项。
- 未决：KGAO 可见度记录带种群/覆写范围，UV 双域、q1 带缺席、Logo 与下角亮度残差按 E-0303 沿留；不改现有绘制顺序、不实现多层趟、LAYS 动态轨及未证排序；不从本实现倒推原版像素一致。
- 验证结果：`./war3rs.ps1 test` 首跑出口正常、全套完成；定向真档材质 3/3、离屏 `render_frame3d` 9/9（WARP 实跑），`cargo check -p war3 --features "win32 fontraster" --bins` 通过，重建预览 headless 装配/双跑 2/2。复跑 `./war3rs.ps1 test` 进程退出 0：293 套件，2970 通过、0 失败、0 忽略（`.local/menu-material53/full-test.log`）。
- 编译门补项：带 `win32 fontraster` 检查发现第 50 轮 `menu_preview` 的 `MenuConfig` 字面量漏填 `boot_screen`（E0063）；补 `None`，行为仍完全由第 50 轮 menuflow 缺省值 2 决定，不重启旧覆盖。
