# SELPOOL-W 任务记录（2026-12-07）：E-0264／E-0300 单位选圈叠层建站

世界渲染台账 w44 第㉘轮。纯消费写码窗：零 REA job、零 War3.exe 启动/attach、零运行期探针、零新 E-ID。

## 目标

让已有选圈生命周期入口（`render/selection_circle.rs` 的 show／hide／sync_selection）向同一个叠层池
（`FallbackRegistry`）提交选圈类槽（class 1），并验证槽状态随选择变化更新；现有 Frame3d 站序输出
（`SplatFrame::emission`／`FrameOutcome::splat_stations`）作下游验证。交付范围到可消费的槽及站序；
GPU 栅格化另立任务。

## 开工核对

- `testdata/WarcraftIIIFrozenThrone/War3.exe` sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`、
  `Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（certutil 实跑，
  与 `docs/EVIDENCE.md` 基线两行一致）。
- 查库先行命中：E-0264 面①（t3/t5/t6/t7/t8）＋增补节（UPRES-EV）②⑤⑧⑨＋增补二 Q1/Q2/Q3＋增补三
  （SPLAT-EV）B/C/D＋消费注记三（SELCFG-W 前身勘误 K1/D1–D7）＋消费注记五（SELCFG-W）；
  E-0300 增补（SPLAT-EV）A–K＋消费注记十四/十五；E-0268 面①②④＋增补（SPLAT-EV）A/B＋消费注记
  （SPLAT-W2）；e0313 增补（SPLAT-EV）A/B/C/D＋Q4 native 表。raw 回读：job e
  （`out-20261117090503-e0264-e-slots-bodies-cofu.json`：FUN_6f637360/FUN_6f67a100/FUN_6f73ca20 全文）、
  job f（`out-20261117090822-e0264-f-overlay-band-afgb.json`：FUN_6f76d5f0/FUN_6f6376f0/FUN_6f76f510/
  FUN_6f76f910/FUN_6f76f5f0 全文）——命中即引零重复取证。
- 在途他窗面（不触碰）：`terrain_cliff_{glstate,shadow,fog_mask,normal}.rs`＋`fx_env/{daynight,mod}.rs`
  ＝昼夜光照窗；`battle-parity-ledger.md`/`e0231.md`/`e0313.md`＝对局线在途。共享文档
  （`EVIDENCE.md`/`TRACKS.md`）混他窗在途编辑→提交走 BLOBFILE 自 HEAD 字节构造仅本窗增量。

## 证据契约（本窗落码面；全部已登记证据，锚逐条列出处）

### (a) 建圈站提交（生命周期→0xa0 槽）＝`selection_circle::pool::SelectionCirclePool::submit`

- **FUN_6f637360 生命周期建圈支**（e0264 面① t3；raw job e 全文）：三重门
  `FUN_6f30e9a0()==0 ∧ param_1&[gameobj+0x29c]≠0 ∧ unit+0x48==−1`→尺寸＝vt+0x108 均匀三轴
  {s,s,s}→位置＝vt+0xe0 出参 12B→`FUN_6f76d5f0(0)`（**Dotted=0——生命周期恒 Plain**）→
  **unit+0x48＝返回值＝槽号**（raw `in_ECX[0x12] = iVar2`）→`FUN_6f02a260("ColorNeutral",0)`＋
  `FUN_6f76f510()` 首上色。产品映射：句柄域＝显式关联表 `unit_slots: BTreeMap<u32, usize>`
  （引擎 unit+0x44 本地方／unit+0x48 生命周期／unit+0x278 目标圈三柄分域注记；vt+0x108/vt+0xe0
  读体不在本刀＝ShowInput 显式输入，既有沿留）。
- **FUN_6f76d5f0 建圈体**（e0264 t7＋增补二 Q1④＋增补三 D＋e0313 增补 D；raw job f 全文）：
  `(ecx=&{w,h}, edx=&pos vec3, 栈 Dotted 旗)`；分档 `FUN_6f703a70`（名缓冲容量 0x104、Dotted 进键名
  `Texture{Dotted}%02d`）；**size＝全 {w,h}、origin＝{0.5w,0.5h}**（字节钉 0x6f76d617/d61b/d671/d685
  ——`CircleGeometry` 已承载）；`FUN_6f713250(file,&size,&origin,&pos,imageType=1)`——**imageType=1
  硬编码**（raw `uVar4 = 1`；e0313 增补 D「类 1 选圈 FUN_6f76d5f0…type=1」）＝
  `CLASS_SELECTION_CIRCLE`；Dotted≠0→`FUN_6f73c830(柄,1)`＝bit8（0x100）。
- **FUN_6f713250 建站全契约**（e0300 增补（SPLAT-EV）A 节；V7 位级）＝
  `FallbackRegistry::create_slot`（消费注记十四已落码：flags 时序 2→装纹理→|1→索引体→位置
  setter|8 ⇒ **0xb**；败→bit0 未置返 None、槽立复用）。纹理安装＝`FUN_6f73ca20` 显式输入闭包
  （raw job e 全文：按名查建槽表 [宿主+0x2d4]、装载败不写 [slot+0x4c]）。
- **呈色站**（e0313 增补 B＋S8＋SetImageColor 注记）：`FUN_6f76f510`（薄壳，raw：`FUN_6f771060`＋
  `FUN_6f73c7c0`）→`FUN_6f73c7c0(宿主,柄,&色)`＝`[slot+0x48]=色` **零脏位**；产品＝直接写
  `slot.color`，flags 不动。色值＝`FUN_6f02a260` 打包色 dword 出参面（值序号 0..3 四读；**打包位序
  沿留不落位型**——`RelationColors` 显式输入三 dword，产品不猜打包）。
- **Dotted 附加态**（S8＋e0313 增补 B）：`FUN_6f73c830(柄,flag)` 置/清 bit8（0x100）**零脏位**；
  纹理变体在建站分档名内（Dotted 键）。bit8 绘制链无读者＝登记负观察（S8＋S17 流钉）。
- **纹理键路径**＝`SelectionCircleConfig::texture_path(tier, dotted)`（增补二 Q2 语料段 15 键；
  SELCFG-W 已落码）。键未命中（返 None）＝引擎 `FUN_6f18afb0` 返 0 不安装——产品口径：不建槽
  （`submit` 返 None、install 不被调用；引擎该支名缓冲内容与后续 ca20 行为未定谳＝U6 登记）。

### (b) 单位↔槽号关联（生命周期证据）

- 引擎：建圈写 unit+0x48（raw）；门败隐藏支**无 −1 写站**（raw：`if (in_ECX[0x12] != -1)
  { FUN_6f76f910(); }`——柄保留）；复位/释放写站未定谳（U1/U2）。产品：关联建于 submit 成功、
  hide 不动关联（引擎镜像）、release 删关联。

### (c) 建槽失败／重复选中／取消选择／隐藏与释放分治

- 建槽失败（纹理装载败＝install None；键未命中＝texture_path None）→无关联、槽 inactive 立复用
  （A 节③）。
- 重复选中：presenter show 幂等位（既有）；pool submit 幂等（关联在→不重建＝引擎 unit+0x48==−1
  门镜像）。
- 取消选择：presenter hide（既有）；槽侧渲染半边＝FUN_6f76f910→FUN_6f73ddc0 **位义未取证＝U1**
  ——槽与关联保留（引擎 raw 门败支无 −1 写站）。
- 释放＝`FallbackRegistry::remove`（`FUN_6f736750`：销毁纹理 FUN_6f04f1a0、清 bit0——增补十一
  F.3 已落码）＋关联删除；生命周期析构（FUN_6f67a100）的槽侧链＝U2 未定谳不接。

### (d) 站序下游验证

- e0268 增补 A：case9＝`FUN_6f737400(1,0)`＝类 1 选圈；增补 B：帧层站 7（选圈在水上影回退之后）。
  `SplatFrame::emission`／`FrameOutcome::splat_stations`（SPLAT-W2 已落码）作下游；走查器
  `walk::refresh`（六步全式）以显式地形（`TerrainGrid` 角记录表）＋视域＋块可见＋视锥谓词驱动
  （真体/活源沿留＝显式输入）。

### (e) 每帧刷新接线（缺口精确登记，不接）

- 可走旗（FUN_6f66ea60 出参 @[ebp-4]）与逐帧位置（vt+0xe0）无产品活源→每帧贴地站 FUN_6f637730
  （增补三 B：`FUN_6f76f520`＝c7e0 bit4 置清＋z→slot+8＋|8、`FUN_6f76f540`＝c910 位置＋|8）不接；
  `ImageWalkableZOffset`=15.0 由 config 承载待接（既有登记沿留）。走查器 `walk::refresh` 的调用方
  （每帧地形更新）归帧宿主窗（消费注记十五产品入口缺口原样）。

## 未决项（本窗新登；不造占位）

1. **U-SP1（隐藏站渲染半边）**：`FUN_6f76f910`→`FUN_6f73ddc0` 的槽侧位义未取证（bit1 清？
   bit3 置？）——t3/t5 标「隐藏」，但 t5 caller census 含 `0x6f1f7e00`（e0313 Q4＝ShowImage
   native）与生命周期门败支同宿主，显隐极性两读冲突；Ghidra 显示层两体均无 flag 栈参（JASS
   ShowImage(h,flag) 带 flag）。所需输入＝FUN_6f76f910 生命周期两支＋ShowImage native 调用站的
   栈参/寄存器站级字节＋FUN_6f73ddc0 体级伪码（1 job）。产品：隐藏＝presenter 面，槽不动。
2. **U-SP2（析构释放三柄的槽侧链）**：`FUN_6f67a100` raw＝vt+0x1c4 停＋`FUN_6f02a2f0(0)`×2＋
   三柄（unit+0x44/0x48/0x278）≠−1 各调 `FUN_6f76f5f0`（重建链：c9d0 尺寸 setter＋c8d0 原点
   setter＋703a70 分档 Dotted=0＋ca20 重装——Q1③ 字节钉）——「释放三柄」（t6 摘要）与重建链
   读法在寄存器穿线层未调停（FUN_6f76f5f0 的 EDX 必须＝&{w,h} 有效指针，析构体无 {w,h} 源）。
   所需输入＝FUN_6f67a100 三调用站＋FUN_6f76f5f0 头部 ECX/EDX 站级字节。产品：release 接
   `FUN_6f736750` remove（已证站），析构链不接。
3. **U-SP3（vt+0x188 门）**：生命周期重检支第二门 `vt+0x188()`（raw 调用站）读体未取证——
   「选择门过 ∧ vt+0x188==0→ColorNeutral 再上色＋FUN_6f76f910」整支不落。所需输入＝vt+0x188
   槽目标体。
4. **U-SP4（FUN_6f637730 恒高写门）**：`[esi+0x4c]==0` 门（增补三 B）的 unit+0x4c 字段语义未
   命名——每帧站接线时需（与 U3 可走旗同批）。
5. **U-SP5（c830 清臂调用方）**：`FUN_6f73c830` 置/清两臂位义已证（S8），清臂的引擎调用方未逐
   ——产品 `set_dotted(false)` op 按位义落，更新时机沿留。
6. **U-SP6（关系色打包位序）**：`FUN_6f02a260` 四读打包色 dword 的位序未逐证（增补二 Q3/
   config 头注沿留）——`RelationColors` 显式输入三 dword，产品不猜打包；打包站取证后接
   config 四值。
7. 既有沿留（原样）：GEAR 偏好双域现值、vt+0x108/vt+0xe0 读体、FUN_6f336c50 脉冲差值源、
   45 站逐站语义、目标指示环 8 槽族、纹理 wrap/clamp 装载侧。

## 实现范围

- 新增 `crates/war3/src/render/selection_circle/pool.rs`：`SelectionCirclePool`
  （unit→槽号关联表）＋`RelationColors`＋`submit`／`sync_selection`／`recolor`／`set_dotted`／
  `release`＋锚常量（FUN_6f76f510/FUN_6f73c7c0/FUN_6f73c830）。
- `render/selection_circle.rs`：模块头子模块清单＋未闭边界注记增 pool 行（行为零改动）；
  `render/mod.rs` 导出（如需 pub use）。
- 测试：`tests/selection_circle_e0264.rs` 增 pool 生命周期两测；`tests/render_splat_w_e0300.rs`
  增站序进入一测；`tests/render_frame3d.rs` 增 pool 槽→FrameOutcome 站序一测。
- bin 组合点 `splats: None` 维持（产品入口缺口＝消费注记十五原样；本窗不接 frame 宿主）。

## 验证结果

主目录实跑（多窗口令下定向口径；rustfmt 后复跑同数）：

| 套件 | 结果 |
|---|---|
| `selection_circle_e0264` | **8/8**（6 既有＋`pool_submit_lifecycle_select_reselect_deselect`＋`pool_submit_fail_and_zero_dirty_updates`） |
| `render_splat_w_e0300` | **17/17**（16 既有＋`selection_pool_slot_enters_station7`） |
| `render_frame3d` | **11/11**（10 既有＋`selection_pool_slot_in_frame_outcome` WARP；LNK1104 风暴按 --no-run 循环预热收敛） |
| `battle_upres_e0264` | 24/24（同域回归） |
| `team_shadow_e0264` | 8/8 |
| `render_terrain_w13_e0300` | 7/7 |
| `render_terrain_cliff_stategl` | 4/4 |
| lib `render::selection_circle` 过滤 | 4/4 |
| `cargo check -p war3 --features render --all-targets` | EXIT=0（Finished；警告 22 条＝既有基线） |
| rustfmt | 触及五文件 `--check` 全过（selection_circle.rs CRLF 工作树形保持；其余 LF） |

**全量未跑（多窗口令 2026-12-05）。**

过程事实：①首跑 `pool_submit_lifecycle_select_reselect_deselect` 1 红＝测试侧期望错（释放后重建的呈色断言写了「当前请求」——池提交的是 presenter 在册 entry 的落位色〔再选中时请求的 Enemy〕；生命周期建圈支＝建时上色，raw t3；期望改 Enemy 后绿，语义注记入断言消息）；②`selection_pool_slot_enters_station7` 两红均测试侧预设错（走查器清脏后旗＝0x7 非 0xf——期望改 `(CREATE_FLAGS & !SLOT_MARKED) | SLOT_VISIBLE`；`iter_gate` 回退门第三析取项 `(f&0x40)∨load∨(f&0x20)` 未满足——池出槽不带 0x20/0x40〔两旗运行期写方沿留〕，`load_flag=true` 作帧级显式输入选择）；③heredoc 追加测试时 Git Bash 折叠 `\\` →`\` 致 Rust 转义错——python 逐处修复；④工具链显式导出 D:\c-migrated（无点目录）。

## 收班

- 提交纪律：共享文档 `EVIDENCE.md`/`TRACKS.md` 工作树为陈旧基（工作树缺 HEAD 已入库的 ㉗ token；他窗在途编辑）→走 BLOBFILE 自 HEAD 字节构造仅本窗增量（E-0264/E-0300 两行 token；TRACKS TR-RENDER 行㉘ token＋台账末节索引 ㉘ 前置）；`e0264.md`/`e0300.md`/台账工作树＝HEAD 干净基纯追加（CRLF 形保持）走工作树路径；`evidence_index_format` 隔离树（git archive HEAD＋本窗 blob 叠置）5/5 EXIT=0。
- 在途他窗零卷入：`terrain_cliff_{glstate,shadow,fog_mask,normal}.rs`＋`fx_env/{daynight,mod}.rs`＝昼夜光照窗；`battle-parity-ledger.md`/`e0231.md`/`e0313.md`＝对局线——本窗零触碰。
- 留档：任务记录本文件；提交后 `git show --stat` 回读核对 files changed 清单。

## 收班回填（提交后动作，R125 先例 d0cfb0a7 同法）

- **提交号**＝`f9f458ae3cfa`（基点 b57b53db 零他窗交错；BLOBFILE 自 b57b53db 字节构造——E11-W 对局线 ca3c2526/b57b53db 两笔落库后按新 HEAD 重构造，每锚唯一预验）。
- **files changed=11 回读核对**＝9 直列（pool.rs 新／selection_circle.rs／三测试件／e0264.md／e0300.md／台账／任务记录）＋2 BLOBFILE（EVIDENCE.md／TRACKS.md）；**committed==blob 两份逐字节全等核过**；零卷入他窗件（battle-parity-ledger／terrain_cliff_{glstate,shadow,fog_mask,normal}.rs／e0231.md／e0313.md／probe_e0333e_* 均他窗在途，零触碰）。
- **SKIP-WORKTREE-SYNC 两条**（EVIDENCE.md／TRACKS.md 盘面陈旧基不回写工作树——他窗在途伪影保持）＋**EOL-NORMALIZE 三条**（selection_circle.rs／e0264.md／台账盘面 autocrlf 检出形按入库形归一，CRLF 工作树形提交走 LF blob＝HEAD 行尾形）。
- 复现记录：`.local/selpool-w-20261207/` 留 evidence_md.blob／tracks_md.blob／commit-msg.txt。
