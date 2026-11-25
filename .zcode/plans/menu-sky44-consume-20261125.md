# 菜单台账第 44 轮任务记录（2026-11-25 天空根因消费窗）

主体记录=`.zcode/plans/menu-parity-ledger.md` 第 44 轮（本文件只留快速索引）。

- 目标：根因定谳+落码+near=331 消费勘误；零 War3.exe。
- 证据 ID：消费=E-0295（注记六七八）/E-0297（注记三·四）/E-0235（刀8+㉗+GEOA 消费注记）/E-0276②/E-0274③④/E-0302/E-0285e；补录=E-0290 增补（3 job：fmt→混合档链）。
- 资源/REA 依赖：共享热桥 driver pid 26348（Game.dll e04d1716…零切桥）；隔离树=git archive bbb6c8e5+本窗 9 文件（testdata Junction）。
- 实现范围：render/geoset_anim.rs（新）；model3d.rs（门控+near+z 域+钩子转正+诊断行）；model.rs（相机字段改名）；window.rs（WINDOW/DUMP-FRAME 诊断）；render/mod.rs；测试×3（新 geoset_anim_e0235 5 测+render_e0295 勘正+e0285/mdlx 同步）。
- 验证结果：隔离树定向 9 套件全绿+全量 **288 套件 2919/0 EXIT=0**；evidence_index_format 5/5；GPU 验收 t=110000×5 上带 103.95/86.71/57.18（真序 BGRA）=部分达标（残差三洞在档）；提交 `ef81d3f8`（22 文件）。
- 未决项：亮度链（趟色基色/标量/帧字节+Background alpha 0.5 逆数）=下一取证主刀；菜单带混合档精确绑定站（E-0290 增补沿留）；GEOA 半透明/KGAC（语料外）；D 部分达标口径+亮度链开窗=用户裁决。
- 产物：`.local/menu-sky43-20261124/`（帧/日志/脚本/iso/iso2）；卷入实录：EVIDENCE 四 token 被字体窗 7d7decaf 卷入（内容无损）、TRACKS 混 R31 行走 BLOBFILE。
