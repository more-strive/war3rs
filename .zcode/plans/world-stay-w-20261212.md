# WORLD-STAY-W 任务记录（2026-12-12，世界呈现面取证定位刀，battle 台账 **R269**〔开工实读前沿 R268＝CAM-CONSOLE e9df2f93 本班刀④ 顺延〕）

## 目标

用户面「进入对局看不到地图」：定位世界相位呈现黑屏的真实阻断面。性质＝取证定位刀（临时诊断探针、零行为改动入库），产出＝根因定位＋可复用诊断行。

## 证据 ID / 依赖（查库先行）

- E-0323 增补 CAM-EV3（R263 本班）①沿留㊀（场景相机同步方）、E-0254/E-0295（相机矩阵/唯一 3D 站）、E-0298（覆盖层 CPU 面 wpm 源）、E-0223⑤（名字完成端锚）。
- 依赖：`war3::mpq::Archive`+CryptTable（真档直读）、`probe_e0250e_bodies`（零桥转录 FUN_6f0bd8a0）、drive_map/drive_dota 配方（.local/world-blank-20261212/）。

## 定位链（决策树全录，取证读数）

1. **退链误读勘正**：`chain_phase=Exited`＝`finish_run` 预算尾主动 `ExitToMenu` 的正常路径——**世界相位驻留 150s 无问题**（run2 presented=5467 帧 38s→189s）；「立即退链」系装载屏遮蔽下的误读。
2. **世界装配面全绿**：SCENE-TERRAIN tileset=C 129×129=16641 瓦片、SCENE-GEOSET blocks=1024/slots=3943/emissions=2919、SCENE-OVERLAY subgrid=512×512 buckets=4、SCENE-ENTITIES 5198 placed/drawable 4932、CLIFFMODEL 110 全载、SCRIPT-CONFIG/MAIN ok code=1。
3. **GATE-CLOSED=no-open-gate**＝显式注入纪律（触发源未证不伪造），非故障。
4. **相机对域正确**：SCENE-TERRAIN-ORIGIN 本窗新诊断行实证——tail10 f32=(-8192,-8192)，地形世界矩形 **x/y∈[-8192..8192]（居中）**，相机 target=(0,0,0)＝图中央 ✓（Camera target 对域假设「角点」否定）。
5. **决定性二分（四探针）**：
   - SCENE-GEOSET-OFFSCREEN（face 数据，Rgba8Unorm 离屏）＝**4194304/4194304 全非黑** ✓
   - SCENE-GEOSET-BGRA-OFFSCREEN（Bgra 同 face 手工 pass）＝**4194304 全非黑** ✓
   - SCENE-GEOSET-LIVE-GPU（live ground GPU 手工 pass）＝**4194304 全非黑** ✓
   - ground+overlay 叠画（决定性）＝**256/4194304**——**overlay 叠画把整图盖黑＝根因定谳**
6. 勘正（连带）：R255/R256「修复后世界首帧非黑满屏」读数实为**装载屏帧**（nonblack=465175 逐位一致），地形帧从未在驱动中呈现过。

## 诊断行落码（入库）

- `world_build.rs`：SCENE-TERRAIN-ORIGIN 行（tail10 bits/f32/世界矩形；tail10 语义=w3e.rs 注册 UNPROVEN，本行数值化在案供相机对域）。验证：headless/map 直进双驱动实跑输出一致（上列读数）。

## 临时探针（不入库，.local/cam-ev3/ 留档）

- write_view_proj 二分（顶视正交保留＝仍黑→排除相机积分）、DEBUG-TERRAIN-ONLY 首帧裸地形（30 px 单色→地形零碎片）、RF-OFFSCREEN（30 px→rf 内容问题）、BGRA/LIVE 手工 pass（全非黑→面/GPU/vp 全好）、overlay 叠画（256 px→根因）。全部已回滚，windowed.rs/terrain.rs 回 HEAD 形。

## 根因清单（下一刀 face）

overlay 绘制覆盖全图不透明黑：候选=①canvas 装配数据面（payload→层画布填充读数）②桶纹理数组上电 ③blend 语义（应 alpha-key/混合 vs 现 opaque）④wpm 子网格→覆盖字节域映射（E-0298 收口面复核）。**叠加约束**：E-0333 (e) 沿留清单、E-0298 收口面为权威档。

## 验证（定向；全量未跑〔多窗口令〕）

- cargo check/build -p war3 --bin game_client --features "render win32" EXIT=0（ORIGIN 行零行为）。
- 离屏驱动三跑（run1 70s LAN 链/run2 150s/fine+micro 窗）＋map 直进三跑（bisect/BGRA/LIVE 探针）＋回滚验证跑——全部读数在案 `.local/cam-console-20261212/drive*/`。
- 零 War3.exe 启动/attach、零运行期探针（PrintWindow 截帧＝既有配方）、零视觉判读（数值统计）。

## 沿留移交（下一 face）

overlay 黑覆四候选逐项清账（canvas 装配/桶纹理/blend/wpm 映射）→ 修复后地形可见 → 再接相机全貌验证面（本窗已证 target 对域正确，拉远/平移即有意义）。
