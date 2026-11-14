# 对象数据库班：标准库→地图修改→有效定义查询（2026-11-14）

## 目标

把地图对象文件只读解析推进到「标准库→地图修改→有效定义查询」：标准对象库
资源来源/MPQ 覆盖序/装载选择器 → 对象键/字段键/字段类型/查找继承 → 原版表
与修改表施加顺序 → 字段覆盖合入规则 → 证据闭合后实现有效定义查询；
w3h/w3q 缺语料如实保留，不生成伪原版样本。

## 证据 ID

- **消费**：E-0229（主档+增补十二——本班新立）、E-0212（doo v7/v8 互证）、
  E-0130（MPQ 覆盖序/生效清单/MetaData 九档在档）、E-0044（链序）、
  E-0002（RTTI 名族）、E-0211 面3（扩展名表）。
- **新立**：E-0229 增补十二（本班 9 job 44 调用零 isError：
  job e0229o/p/q/r/s/t/u/v/w + raw ×9 + 解析 probe_e0229_objdb.py +
  摘要 e0229-objdb-merge-chain.txt 断言 86/86 双跑同哈希）。

## 资源/REA 依赖

- Game.dll sha256 `e04d1716…`（开工首动复核吻合；44 调用 subject 全钉）。
- 语料：testdata 安装根四档（War3Patch/War3xLocal/War3x/war3）+
  Human01 war3map.w3u（war3.mpq 按名提取，内存态不入库）。
- REA 共享桥（rea-job.mjs spool；会话开工时 open:false 无他窗占用）。

## 取证批结论（e0229.md 增补十二；勘误三则+事实 O-W/X）

1. **勘误三**：FUN_6f75b530/FUN_6f7567e0=war3map.doo 写/读体（版本
   `(param_2!=0)+7`×E-0212 doo v7/v8 互证），非「地图自定义对象合入」。
2. **选择器旗标钉定**：FUN_6f6c5900@0x6f6c5966/FUN_6f6c0670@0x6f6c073a 双站
   `XOR EDX,EDX; MOV ECX,ESI; CALL 0x6f17c020`——标准库装载恒 .slk 支；
   语料零 .db 变体互证。
3. **CCustomUnitData vtable 九槽**：vt+0x14=`return 0`（w3u 辅对门=关
   引擎侧闭，与语料钉值互证）；vt+0x1c/vt+0x20=空桩。
4. **66 字段表**：0x6fa50f98 66 项 char*；kind 五段=CUnitDB 装载带序
   （UnitUI33/UnitData7/UnitBalance19/UnitAbilities2/UnitWeapons5）。
5. **工厂 parse 后序列**=FUN_6f6d7e70（.wts 装载）→FUN_6f6c94b0/FUN_6f6c31f0
   （wts 施加=E-0212 未决⑤新证，沿留）。
6. **六库编排器** FUN_6f68b6d0（逐库 lazy getter→FUN_6f6958a0；item 尾
   FUN_6f6e5ca0）；**单位行构造器** FUN_6f64e810（缓存→五槽查行：UnitUI 缺=
   致命 not valid in game、余=告警+默认值块）。
7. **施加体** FUN_6f6e5ca0（在库门 FUN_6f6d5740+原版相位先于修改相位+未入库
   静默丢弃；仅 item 支直证）+FUN_6f6c5990（键控 last-wins 去重，产物仍在
   CCustom*Data 自身数组）。
8. **fourCC 映射链双侧闭合**：Game.dll 内 'uhpm'/'umvs' 全镜像零命中（负
   证据）↔ 九张 MetaData 档（UnitMetaData←FUN_6f6c0460 等；schema
   {ID,field,slk,index,…,type}；uhpm→HP/UnitBalance/int 语料实证；
   「CBuffMetaDB」正身=元数据装载器）。
9. **记录头语义语料定谳**：原版表={目标id,空}/修改表={基id,新id}（增补四
   「+4 level·variation」就 units/items 勘正）；.w3d↔Doodad/.w3b↔Destructable
   描述符↔工厂映射钉死。

## 实现范围

- `crates/war3/src/objdb.rs`（新模块，lib.rs 一行注册）：
  - EffectChain（E-0044 优先序 War3Patch>War3xLocal>War3x>war3；
    大小写折叠=MPQ 哈希语义）；
  - StdBand（SLK 索引化：列哈希表=HDBFIELD/行哈希表=HDBENTRY 承载；
    词法形态承载不伪造引擎 tag）；
  - MetaTable（fourCC→{field,slk,index,type}）；
  - UnitObjDb（六带+UnitMetaData）+ standard_field/effective_field
    （读侧组合：标准值→修改覆盖→最终值；last-wins；原版相位先于修改相位；
    继承=基的原版表 mods 先施加）；
  - 失败/缺失路径显式：UnknownObject（五带全缺清单）/UnknownField/
    ProfileBand（虚带）/BandNotLoaded/Code2Value/UnprovenAux。
- `crates/war3/tests/objdb_e0229.rs`：生效链优先序/带索引+MetaData 映射/
  **Human01 验收（hC01 uhpm：标准 420→修改 1000；hC01 ua1b：11→1）**/
  失败与沿留路径（未知对象/未知 fourCC/缺档=纯标准/相位序+继承/在库门/
  type2/辅对）。
- 零改动：objdata.rs（他窗仅 rustfmt 漂移不卷入）、game_session、load.rs、
  世界模块、脚本模块。
- 任务红线遵守：对象定义可查询≠单位已实例化或具备战斗行为（模块头注显式）。

## 未决项（沿留）

- 引擎侧逐单元格写方（MetaData→DB cell 写体+~100 行字段 getter 族）——
  有效定义查询按读侧组合实现，不宣称复刻引擎写路径。
- FUN_6f6e5ca0 施加面仅 item 支直证（callers 单站）；单位族按同一规则承载=
  序推断注记。FUN_6f6d5740 目标库解析体未开。
- w3a/w3d 辅对（等级/变体）施加语义；w3h/w3q 零语料终点维持；Profile 虚带
  （TRIGSTR→wts 消费序=FUN_6f6c94b0/FUN_6f6c31f0 体沿留）。
- 同记录内同字段多条目后覆盖先=序列化序推断（非体级直证）。

## 验证结果

- 冻结 worktree（HEAD ecb6499d + 本班三文件=单变量；他窗在途半成品隔离）：
  - `cargo test -p war3 --test objdb_e0229` **4/4 绿**（验收面）；
  - `cargo test -p war3 --no-fail-fast` 全量红集=既有白名单族
    （baseline_corpus_audit_e0130 散文件 33≠36 漂移红=E-0130 重登记循环
    在档归因；render_e0135×3 环境族）——零新红（结果详见会话记录）。
- 主树 cargo check -p war3 绿（本班文件）；主树全量被他窗在途挡
  （jass/stream.rs 半成品）→冻结树收口。
- evidence_index_format：EVIDENCE.md E-0229 行增补段「刀O-W 合入链+MetaData
  映射批（doo 勘误/施加体/旗标 .slk）」≤50 字纪律内（冻结树复验）。
