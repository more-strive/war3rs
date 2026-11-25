# 世界渲染 w43①：W3 第二批消费刀（2026-11-25，纯消费零新 job）

任务书：台账 w43 第①轮。窗=主目录。开工核对：AGENTS/PROJECT/EVIDENCE/TRACKS/
COLLABORATION 已读；git fetch 后 29173344（HEAD==origin/main）与 ef9de063 均在
main 历史；War3.exe 487622df…/Game.dll e04d1716… 逐位同；工作树仅已知 .gitignore
未提交改动（不碰）。本机不启动 War3.exe、零 attach、零新 REA job。

## 证据契约（消费以 e0300.md 增补五「第二批消费契约」为准；逐条对 raw/asm 复核）

- **查库复核记录**（零新 job；`evidence/summaries/e0300-band2-nines.txt` 自足
  声明不采信，逐体回读 raw）：
  - s=band2-a/t/u/v 四份 raw sha256 与 e0300.md 增补五登记表逐位同。
  - 契约 1：FUN_6f740cb0 asm（v:3，2630B）逐指令读：门=块级槽≠−1∧条目+0x18≠−1；
    外环 i=count−1..0、内环 c=3..0，条目槽顶点 4i+c ← 块级槽顶点 4·linear[i]+c
    （位置+0x14/法线+0x24 各 12B）；FUN_6f740da0（v:5）=游程条目倒序级联+内联
    条目桩。数据面与现行 build 内联拷贝等价（角序同一）。
  - 契约 3：FUN_6f72f640 asm（e0300g [3]）=表=CTerrainDB(ctx+0x81c) 同首字母行
    收集（FUN_6f6d1860 线性扫+FUN_6f6d18d0 收集序）；FUN_6f722f80 asm（v:4）=
    直方图 argmax（首最大）→同字母收集→计数相等∧逐项全等→ctx+0x1cc=0；
    FUN_6f73d020 伪码（e0252 p 全尸 9026B）=表下标=输入列表序+重映射环（旧→新
    slot）+尾段逐行 FUN_6f6c8280(row,1) 匹配表项→FUN_6f722980 登记 ref 集。
  - 契约 4：FUN_6f72d1d0 asm（e0300f [3]）=4 记录 {(c−dx,r−dy)}（角偏移表相减）
    cliff 旗层 min/max→(min≠max∧本角层==max)，min 初值=ctx+0x988 层号上限，
    界=坐标<ctx+0xb4/0xb8（无符号 JNC，≤W−1——不含末列/行）；FUN_6f727010
    asm（e0300f [2]/e0300k [2] 双跑同）返回 {−1,0,1,2}，尾段分派表：
    all=1 时 ¬p1∧¬p3→2、单侧→(ra≤1?1:−1)、双侧→(ra≤1?2:−1)；all=0 时
    ¬p1∧¬p3→0、单侧/双侧同 all=1；FUN_6f726e80 asm（e0300q [5]）='A'/'B'/
    'H'/'L'/'R'/'S'/'!'；FUN_6f71cc30 asm（e0300f [4]/e0300k [5] 双跑同）=
    四角位 {0,2,6,8} L/H 三型+T 表（0x6fa59590/5a0 零桥 16B={0,0,0,2,2,0,2,2}）
    +位置 lastL/lastH 查表比对；FUN_6f726f10 asm（e0300f [5]）='H'∧gate→128/
    'R'→64/'S'→stype{0,1,2}→{32,96,64}（乘数 0x6f9517a0=0.25/0x6f9654a0=0.75/
    0x6f950d88=0.5 零桥字节复核）；**FUN_6f7279d0 内对 6f726f10 的调用=6a 00
    （PUSH 0——高度读出站 'H' 加成=0；零桥字节 0x6f7279f1 复核）**；FUN_6f727660
    bit2 附加层=位置分类==4 才加（FUN_6f725e80 体不在档——空集形态闭合：
    FUN_6f7279d0 门 ctx+0x790≠0∧[+0x1c]>0，空容器恒假）。
  - 契约 5：FUN_6f713e90 asm（t:10/v:2 双跑同 3001B）：out1=[EBP+8]（被
    FUN_6f6fe930 的 EDX 出参就地覆写）、out2=[EBP−4]，`CMP/SETG`→旗=(out1>out2)
    有符号；出参=装载对象 +0x18/+0x20（FUN_6f70a180/6f197890 无 asm——数值
    命名沿留，契约只落布尔面）。
- **契约 2 停下（红线）**：任务书契约 2（CliffWaterNibbleRebuild 半壁）登记
  未决，不落码。两处证据洞（详见台账 w43①未决节）：
  1. 契约文字「col=1→field6=upperTile、行+0x1c=upperTile、groundTile 空/`_`
     回落 upperTile」与 asm 相反：FUN_6f6c8280 asm（s:6，1504B）公式
     `字段号=6−(col≠0)` ⇒ col=1→field5、col=0→field6；FUN_6f7190b0（v:5）
     `+0x1c=FUN_6f6c8280(row,1)=field5`、`+0x20=FUN_6f6c8280(row,0)=field6`
     （空/`_` 回落 field6）；CCliffDB 字段名表 0x6fa515c0 零桥直读
     [5]=groundTile/[6]=upperTile（0 基，ctor FUN_6f6bf6f0 按名表序登记）；
     FUN_6f73d020 尾段 asm `MOV ECX,[FUN_6f7013f0 返回]`（=CCliffDB 单例，
     ctor=FUN_6f6bf6f0）后 `FUN_6f6c8280(key,1)` 取 field5=groundTile 匹配。
     语料佐证：CliffTypes.slk（War3x.mpq 胜出，7573B，36 行）upperTile 列仅
     COrd 一行有值、groundTile 全有值；按「groundTile∈表」行序算 ref 集
     =三图 w3e ref_ids 完全同序相等（CLdi,CLgr/CNdi,CNsn/CAgr,CAdi）——
     契约写法（upperTile∈表）对不上。
  2. 行 +0x24 组合路径=FUN_6f6c8430 asm（s:7）：FUN_6f6caa50(field0,0)+
     两次 FUN_6f17c1a0（CCliffDB 基目录域 0x144/0xd8 拼串）+`"%s\%s%s"`（
     0x6fa529e8 零桥）；FUN_6f17c1a0/FUN_6f6deb20 体均不在档——组合路径
     转录缺体。

## 验收输入与预期（探针=evidence/parsers/e0300-band2-consume-probe.py；
输出=evidence/summaries/e0300-band2-consume-probe.txt，双跑 ALL-MATCH，
sha=a72414d59a838faf7fc17bc1d812c9d4109fb6f22a30eea5b21f75f6ef1375b9）

- 三图（BootyBay/IceCrown/Forestwalk）：letter=L/N/A、flag=0、字母路径==
  ground_ids（同序全等）、auto_select legal=True、remap_ring_identity=True、
  refset(groundTile∈表)==ref_ids=True。
- 纹理尺寸与变体旗（宽>高推导，推断标注）：BootyBay 6×(512,256)→true×6；
  IceCrown true×5（Ndrd/Nsnr=256×256）；Forestwalk true×4。
- 角型链分布（layer_cap=15）：BootyBay chars{A:18438,B:4,H:64,L:122,R:93}、
  addenda{0.0:18628,64.0:93}、S 型 0 命中（stype 无样本）；IceCrown 全 A、
  addenda 全 0；Forestwalk chars{A:38,B:25866,L:17}、addenda 全 0。
  cap=图内最大层（8/4/2）与 cap=15 同分布。
- 'H' 高度加成=0（PUSH 0 站）；现行 `byte9==b'H'/b'R'` 字面读法作废
  （byte9==0x48 三图 352/1756/1155 命中≠链式 'H' 64——字面读法与引擎不符，
  连带勘正随码登记）。

## 实现范围（契约 1/3/4/5；契约 2 停下）

- terrain_normal.rs：角型链转录（corner_is_high/corner_kind/corner_char/
  corner_s_type/cliff_corner_addendum/S_TYPE_TABLE）+full_z 网格化
  （full_z_at/full_z_pass，bit2=空集形态）+corner_normal/loadtail 改造。
- terrain_geoset.rs：FUN_6f740da0 级联重构（条目槽先零填→块尾级联拷贝）+
  tile_variant_flag 布尔面+GEOSET_UNSUPPORTED 17→13（销 SlotNormalFill/
  TileTableLetterPath/CliffTypeHeight/WaterGeom）+evidence() 文案按增补五改写。
- terrain_geoset_source.rs：字母路径表+自动判选断言（flag==0 路；≠0=逐 id
  序）+链式 full_z（layer_cap 显式入参）。
- game_client：对局入口 Geoset 面接字母路径+变体旗（载荷宽>高推导）。
- 测试：新套件 render_terrain_geoset_band2（探针钉值转录）+terrain_normal_e0298
  重钉（链式 z）+既有套件适配。

## 验证结果

- 定向（target2）：render_terrain_geoset_band2 **8/8**（地址/表锚+比较式有符号+
  级联钉值与位级子集+三图钉值〔字母路径全等/自动判选/ref 集/角型链分布/
  cap 敏感性/旗计数〕+合成 'R'/'H'(gate=0)/full_z 锚+错误面）、
  terrain_normal_e0298 重钉 **6/6**（新钉值：BootyBay flat **10313**〔旧
  10319——'R'+64 使 6 角偏离 (0,0,1)〕、三图 oracle hash **14a5b31f…**
  〔旧 49b49165… 作废〕）、render_terrain_geoset_source **5/5**（**w41 三图
  帧哈希钉值保持**〔621ad552/7b2bc8f7/33b7bc06——链式 z 不入顶视 xy〕；z
  加成角数重钉 BootyBay 93/IceCrown·Forestwalk 0）、render_terrain_geoset_e0300
  **6/6**、render_terrain_gpu_e0212 **4/4**、evidence_index_format **5/5**。
- 全量 `./war3rs.ps1 test`（CARGO_TARGET_DIR=target2）：**2937/0、289 套件、零 LNK1104、EXIT=0**（CARGO_TARGET_DIR=target2 双跑双绿）。

## 卷入记录（2026-11-25 收刀时）

收刀期他窗两刀落 main：6f131d72（对局 R32 取证）+9868b812（菜单 E-0303
取证）。其中 9868b812 经工作树文件把本窗在途的 **docs/EVIDENCE.md E-0300 行
（开发/增补列）与 docs/TRACKS.md TR-RENDER 三行（可写刀/待取证/前沿）
一并入库**（共享文件 hunks 卷入——按 COLLABORATION 处置：成品已保全不回滚
不重提交，`git diff HEAD -- docs/EVIDENCE.md docs/TRACKS.md` 剩余差异=空
复核；本窗提交清单不含两文件）。菜单窗本轮在途续行（menu-parity-ledger
第二轮）不触。

## 未决项

- 契约 2 两洞（见上）——补证走「查库→投 job→登记」循环（6f17c1a0/6f6deb20
  两体+契约文字勘误归 E-0300 归属窗）。
- ctx+0x988 层号上限写方不在档（layer_cap 显式入参承载；三图域内不敏感）。
- FUN_6f6fe930 出参数值命名（+0x18/+0x20=宽/高假说）沿留。
