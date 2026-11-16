# war3mapUnits.doo 正式解析器刀面（2026-11-16，dev-units-doo-e0241 窗）

## 目标

消费 E-0241 五图闭合账本，为 war3mapUnits.doo 落正式解析器：ROC v7/sub9
与 TFT v8/sub11 逐记录变长步行（基记录定长前缀+附加段 FUN_6f757310 门序+
尾 u32 记录序号），无尾段精确 EOF。保留原始字段、类型 fourCC、浮点位型与
记录起止偏移；附加段字段语义未证（e0241 未决②）一律 raw 命名，不猜单位
属性。**本刀只做解析器：不实例化单位、不接入装载时序、不改语料。**

## 证据 ID 与查库结论（开工全库核对）

- **E-0241**（docs/evidence/e0241.md + summaries/parallel-ev-unitdoo-
  20261116-unitsledger.txt + parsers/parallel-ev-unitdoo-20261116_walk.py v2）：
  - §一 布局契约（本刀唯一布局权威）：基记录 type u32 4CC/variant u32/
    7×f32/flags u8（v>5）/行区 1B（v>6，**units 宿主=1B 与版本无关**——
    装饰档 v8 变长行区结构不适用 units）；附加段门序（FUN_6f757310，
    param_3=type 4CC 零消费——附加段结构与类型无关）：+0 u8→+4 u32→
    +8 u32→+0xc u32→（sub>10）+0x20 u32→**条目表 A 两层 {groups;
    groups×{n; n×8B{u32,u32}}}**（sub≠0）→（sub≥2）+0x34 u32→
    （sub≥3）+0x38 f32→（sub≥5）+0x10 u32→（sub≥10）+0x14/+0x18/
    +0x1c 3×u32→**条目表 B 单层 {n; n×8B}**=AUInvSlotInfo→**条目表 C
    单层 {n; n×12B}**=AUAbilityInfo→kind 开关 u32（sub>6∧sub≥8）：
    0→单 dword/1→双 dword/2→**条目表 D 单层 {n; n×8B}**=AUObjectChance/
    0xffffffff→无读→（sub≥9）+0x7c/+0x80 双 u32；尾 u32 记录序号（v>3）。
    **无尾段**（读体尾段门=宿主 vt+0x34()==1；units 宿主=kind2）。
  - §二 五图账本（验收 oracle，见下表）。
  - §三 边界定谳：顺序消费+计数域变长，type 零消费——不存在记录级门；
    0xffffffff 型记录=0（五图 units+六图 doo）。
- **raw 复核**（本窗直读，非转述）：FUN_6f757310 伪码全文
  （out-20261114135518-e0229x-doo-row-tail-8k0o.json）与 FUN_6f7567e0
  记录循环伪码全文（out-20261114045242-e0229o-merge-chain-7ia5.json）。
  记录循环关键锚：附加段门=宿主 vt+0x34()==2（`param_1=1` 才走
  FUN_6f757310）；尾段门==1（装饰支）；行区=vt+0x60 宿主回调（v>6）；
  尾 u32→rec+0x158（v>3）。三表 AU 名定名自记录循环 Ordinal_403 析构串
  （s___AUObjectChance___/s___AUAbilityInfo___/s___AUInvSlotInfo___）。
- **E-0229**：DooHeader 16B 头对位（tag/version/sub_format/count，首记录
  @16）+七浮点定名（事实E-2，同一读体 FUN_6f7567e0 共享——units 记录
  复用 DooPlacement 定名）。
- **E-0212**：地图容器/HM3W/内嵌 MPQ（MapArchive 读取链，既有原语）。
- **目标哈希**：Game.dll e04d1716…0c3a 开工 sha256sum 复核吻合。
- **探针复跑**（登记脚本，语料只读）：断言 20/20；本刀测试钉值全部取自
  本窗复跑输出（rec 级 off/len、row/flags/kinds 分布）。

## 现状（src 盘点）

- crates/war3/src/mapload.rs：DooHeader/parse_doo（16B 头）、DooPlacement
  （七浮点定名）、DooFile/parse_doo_file（war3map.doo 装饰档——**行区
  v8 变长，与 units 分形**）、MapArchive（HM3W+内嵌 MPQ 按名读取）。
- fmt.rs FmtCursor：引擎流游标（u8/u32/fourcc，EOF=软缺省 Option）——
  本刀复用，不新建二进制解析框架。
- 无 units.doo 解析面（E-0241 索引行=未开发；无他窗认领，认领已登记）。

## 证据契约（实现前定案）

- **版本门**：(version, sub_format) 仅 **(7,9) 与 (8,11)** 两闭合对放行；
  其余一律 `UnsupportedVersion{version, sub_format}` 显式拒绝（含 v7/sub11
  等引擎门序机械可推演但语料零闭合的组合——未闭合不猜）。
- **门序**：sub9/sub11 下 e8/ec（sub<4 预置门）、e34（sub≥2）、e38
  （sub≥3）、e10（sub≥5）、kind（sub≥8）、e7c/e80（sub≥9）恒开（引擎
  门值在档，代码按 sub 值分支处仅 +0x20（sub>10）与 3 dword（sub≥10）
  两处=9/11 结构差；其余门以版本门+文档注记承载）。
- **kind 开关**：0/1/2/0xffffffff 四臂（1=语料零样本，臂形=伪码直译
  d460×2；非四值=BadKind 拒绝，沿探针 ValueError 语义）。
- **行区**：1B raw 透出（units 宿主读体未证=e0241 未决③；不借用装饰档
  生命值%语义）。
- **字段命名**：type_id/variant/placement（E-0229 E-2 共享读体定名）/
  flags（值域 {2,3}，位语义未证）/row_raw/record_id（尾 u32 记录序号，
  五图 uniq=count）；附加段 e0/e4/e8/ec/e20/e34/e38/e10/kd3/e7c 沿探针
  账本名（可 grep 对账），表 B/C/D 用引擎 AU 名注释、条目内容 raw。
- **EOF**：尾记录末==文件长（units 无尾段）；多字节=TrailingBytes 拒绝。
- **计数域**：顺序消费不预分配；n×item 先 u64 乘法对余量校验，超界=
  CountBeyondBuffer（不 panic 不回绕；「异常计数/长度溢出」验收面）。
- **错误面**：TruncatedHeader/BadMagic/UnsupportedVersion/TruncatedRecord
  {index,need,have}/CountBeyondBuffer{index,count,item_bytes,have}/
  BadKind{index,kind}/TrailingBytes{records_end,len}（结构化，零猜测回退）。

## 验收输入与预期（tests/units_doo_e0241.rs）

1. **五图账本对照**（MapArchive→read war3mapUnits.doo→parse）：

   | 图 | ver/sub | count | size | ga组/ga条/tb/tc/kd | kinds 分布 |
   |---|---|---|---|---|---|
   | BootyBay | 7/9 | 61 | 5947 | 12/12/0/14/0 | −1:44, 0:17 |
   | Battleground | 7/9 | 152 | 15000 | 48/48/0/20/0 | −1:68, 0:84 |
   | Human01 | 7/9 | 161 | 15183 | 4/3/0/10/0 | −1:72, 0:89 |
   | LostTemple | 8/11 | 113 | 12919 | 36/36/0/0/0 | −1:18, 0:95 |
   | GnollWood | 8/11 | 144 | 16096 | 46/46/0/0/2 | −1:118, 0:25, 2:1 |

   （Human01 ga组4>ga条3=含 n=0 空组——两层表空组语义钉值。）
   - EOF：records 连续（rec[0].offset==16；rec[i].end==rec[i+1].offset；
     末记录 end==size）；尾 id uniq==count；0xffffffff 型记录==0；
     sx==sy==sz==1.0 全记录；flags 分布 {2:61}/{2:152}/{2:157,3:4}/
     {2:113}/{2:144}；min 记录长==91（sub9 三图）/107（sub11 两图）。
   - 逐记录钉值：BootyBay rec0='sloc' off=16 len=91 var=0 flags=2
     row=0 floats=[−8384,1792,543.375,4.7124,1,1,1] tail=1；Battleground
     rec0 e8=ec=0xffffffff e38=−1.0 e10=1（文件字节面）；GnollWood
     rec088 off=9748 len=131 双组表 A；rec091 off=10113 len=119 组对
     (0x62657272,100)。
2. **GnollWood rec089 非平凡 kind=2**：off=9879 len=127 type_id='bDNR'、
   kind==2、表 D=[(u32("nfoh"),50),(u32("nmoo"),50)]、ga/tb/tc 空。
3. **拒绝面**：截断（<16B 头/首记录中段/附加段表计数处）；异常计数
   （头 count=0xffffffff→TruncatedRecord；表 A groups/B n 填 0xffffffff→
   CountBeyondBuffer）；长度溢出（表 C n=0x40000000×12B）；TrailingBytes
   （追加 1B）；未闭合版本（v6/sub9、v8/sub10、v9/sub9、(7,11) 对、
   bad magic）均显式拒绝。
4. **边界红线**：解析器完成≠单位初始化完成（本刀零实例化零装载接线，
   模块头文档钉死）。

## 实现范围与依赖

- 新增 `crates/war3/src/mapload/units_doo.rs`（解析器，~300 行）+模块
  声明/导出（mapload.rs 仅此）；新增 `crates/war3/tests/units_doo_e0241.rs`。
- 复用：mapload::{DooHeader, parse_doo, DooPlacement}、fmt::FmtCursor、
  MapArchive/mpq（测试读取链=既有 world_entities_doo_e0241 同款）。
- 禁改：game_session/object_merge/objdb/world_entities/script_runtime/
  世界帧/客户端入口（白名单外全不碰）。
- 依赖证据：E-0241（布局+账本）、E-0229（头对位+七浮点定名）、E-0212
  （容器读取链）；零新 REA job、零运行期动作。

## 未决项（本刀不处理，沿留）

- e0241 未决②：附加段字段逐域引擎消费体（e4/e8/ec/e34/e38/e10/kd3/
  +0x7c 域与表业务义）——raw 透出不释义。
- e0241 未决③：units 行区 1B 引擎侧读体（宿主 vt+0x60）——row_raw。
- kind1 载荷语料零样本（臂形=伪码直译，测试以合成输入覆盖臂路径）。
- kind2 宿主运行期通道（E-0241 §6）——解析器与宿主装载无关。

## 验证命令（任务令限定）

- `cargo check -p war3 --lib`
- `cargo test -p war3 --test units_doo_e0241`
- 本刀文件 rustfmt（--edition 2021）
- 不跑全仓 test/build；他窗破编译时记录归属不代改。

## 任务记录（收刀时回填）

- 实现范围/结果与实际命令输出：见文末回填段。
