# 任务记录：B9-W 纯消费写码窗（E-0250 增补八 C28..C32 落码）

- 开工基：HEAD `67b59a4b`（main）
- 轨道：TR-BATTLE（对局运动域路径收口）
- 纪律：纯消费写码窗——零 REA job、零 War3.exe 启动/attach、零行为码外的取证；
  只消费 `docs/evidence/e0250.md` 增补八 C28..C32 已登记证据与
  `evidence/summaries/e0250j-pathclose-{emu,asm}.txt` /
  `evidence/parsers/probe_e0250j_pathclose_emu.py`（169/169 PASS）。
- 目标二进制：Game.dll sha256 `e04d1716…0c3a`（沿用）。

## 契约与验收（与任务单一致）

### C28 放置链搜索核＋slot 四档（`motion_pathfind/place_search.rs`）
- `FUN_6f0f6940` 环形回退：退化矩形首格返回输入角；否则 `FUN_6f0f77d0/7980/7ce0/7b30`
  四边逆时针环扫（mode 0..3），`out_flag=0` 返回格心 `(cell+0.5)`、`out_flag=1`
  返回整格；预算耗尽返回失败（不改输出）。
- `slot_cat`＝`classify_radius_tier`（候选 0.5/1.0/1.5 四档：`<0.5→0`、`<1.0→1`、
  `<1.5→2`、`≥1.5→3`）。
- 非单位支 `FUN_6f03be10→FUN_6f0f67b0`：5 轮外扩（首半宽 8.0、外扩 4.0），
  每轮 0f67b0 采样；空格首轮命中返回格心、全阻 5 轮失败不改原坐标。
- `FUN_6f11b410` seed=-1 透传环扫（嵌套计数 0）。
- 验收：`e0250j-pathclose-emu.txt` Sec1 Q1a-1..3、Q1a-4 全 8 档、Q1b-1/2、Q1c。

### C29 足迹对象＋64 格架吸附（`motion_footprint.rs`）
- `FUN_6f200b00`：TGA→列主序 1 字节网格 `R&1→0xD2 | G!=0→0x04(+flag64) | B&1→0x08`，
  忽略 A；行数=`tga_h`、列数=`tga_w`、`half=(tga_h*16,tga_w*16)`、网格长 `tga_h*tga_w`。
- `FUN_6f211780` 格架吸附：4 位型×4 旋转×4 象限，按 parity 位选偏移与 `trunc/64*64`。
- 验收：Sec2 Q2a 8 份真档 `PathTextures\*.tga` sha16＋half 位型；Q2b 64 吸附点逐位。

### C30 多成员簇（`motion_cluster.rs`）
- 聚类 `FUN_6f117f00` 欧氏连通分量（阈 `0x28=40`／`flag&0x100→0x5a=90`）。
- 质心 `FUN_6f116640`：softfloat 累加成员位 × `soft_rcp(n)`。
- 群组限速 `FUN_6f1177b0`：`T=min(非 0x200000 成员 [P+0x88])`，`[P+0x88]=flush_div32(bits(speed))`；
  门 `FUN_6f1162a0`。
- **边界**：领队选取 `FUN_6f118e20`、编队方向 `FUN_6f11a030`、`FUN_6f117a40` 礼让判定
  体不在库（仅调用点）——领队位与礼让身份登记未决，不猜。
- 验收：Sec3 M2_close/M4_split_3+1/M4_all/M4_ctxB_degen 簇数/成员分布/质心≤1e-3/T 位；
  三欧氏场景帧 0 装速全=T；degen 装速向量依赖路径聚类支（`FUN_6f10ef30` 未建）登记未决，
  只断言簇/质心/T。

### C31 旗 0x200000 支／朝向归一化／两阶段清簇（`motion_cluster.rs`）
- 朝向归一化 `FUN_6f053df0`：文档模型 `frac(x·rcp(|y|))·|y|`（softfloat），单次夹回。
- 两阶段清簇：帧 N 到点→解绑 `[P+0x9c/+0xa0]=-1`、`rec.flag|=0x10000`、K.n 仍 1；
  帧 N+1 检测零成员→`FUN_6f116110` 清簇（K.n=0、mgr.3b8=0）；`K+0x80&0x1000` 门首帧即清。
- **边界**：Q4b 礼让判定体未建——只按 oracle 记录的礼让位验证 T 安装语义（礼让=0、其余=T）。
- 验收：Sec4 Q4a 帧 102..105 状态列（K.n/rec.flag/P.cluster 绑定/mgr.3b8 在场）、Q4a2、
  Q4c 12 点朝向位、Q4b 安装语义。

### C32 调度表／间隔表／movetp·collision 映射（`motion_pathfind/ctx.rs`）
- 静态四档 `((5000,3,800),(2000,2,300),(400,2,900),(700,1,1100))` × 16 项。
- `FUN_6f1146f0` 倒计时：`cd!=0→cd--`，否则 `used=0,cd=period`。
- 间隔表 `[10,10,64,32]`（在库）。
- movetp→`[C+0x9c]`：`(blk&0xFFFFFF)|((blk&0xFF)<<24)`（9 行表）。
- collision→`[P+0x90]=flush_div32(bits(collision))`。
- 验收：Sec5 Q5a/Q5b/Q5c/Q5d/Q5e。

## 交付
- 新测试 `crates/war3/tests/motion_pathclose_e0250.rs`：机械解析 `e0250j-pathclose-emu.txt`
  Sec1..5 逐位/逐字段对拍，先红后绿。
- 更新 `motion_pathfind_e0250.rs` 中 C28/C29 placeholder 断言为实装正例。
- 定向验证：新套＋motion_pathfind/motion_walk/motion_wire/motion_mapdomain/evidence_index_format
  ＋`cargo check --workspace --all-targets`＋单文件 rustfmt。

## 结果（B9-W｜台账 R55，2026-12-02）

- **落码**：C28..C32 全落（详见 `docs/evidence/e0250.md` 消费注记九）：新增
  `motion_pathfind/place_search.rs`、`motion_footprint.rs`、`motion_cluster.rs`；改
  `motion_pathfind.rs`（`pub mod place_search`＋重导出）、`motion_pathfind/ctx.rs`（C32 表/映射）、
  `world_runtime.rs`（加 `pub mod motion_footprint/motion_cluster`）；测试
  `crates/war3/tests/motion_pathclose_e0250.rs` 19 项（先红后绿）。
- **验收**：19/19 通过（机械解析 `e0250j-pathclose-emu.txt`）；其中 Q4c 8 普通点逐位＋
  4 个精确 2π 整倍点按 `|Δ|≤3e-6` 同号界（`FUN_6f053df0` 多助手 softfloat 链无逐位模型，登记未决）。
- **定向回归**（隔离快照 `.local/verify`＝`git archive HEAD`＋仅叠加本窗文件；共享工作树 lib 因
  他窗 `glue/`/`menuflow/`/`render/` 在途编辑暂红，本窗模块零错）：`motion_pathclose_e0250` 19/0、
  `motion_pathfind_e0250` 9/0、`motion_walk_e0250` 8/0、`motion_wire_e0250` 6/0、
  `motion_mapdomain_e0250` 11/0、`evidence_index_format` 5/0；`cargo check --workspace --all-targets`
  EXIT=0；本窗文件 rustfmt 零 diff。
- **未决**：① Q4c 4 个精确 2π 整倍点位型；② 领队选取 `FUN_6f118e20`／编队方向 `FUN_6f11a030`／
  礼让判定 `FUN_6f117a40` 体不在库；③ 路径聚类支 `FUN_6f10ef30`（context B）与群组对象归并支
  `[K+0x7c]` 未建；④ 他机运行期路径真图距离场收窄核验。
- **正式全量门**：`./war3rs.ps1 test` 因他窗在途改动暂不可跑，以隔离快照定向回归＋`cargo check` 为证，如实登记。
