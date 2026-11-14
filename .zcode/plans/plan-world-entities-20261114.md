# 世界实体刀台账（2026-11-14，E-0229 增补十二 消费）

## 目标

消费 objdb.rs 有效字段查询，建立证据闭合的世界实体模型：完成「有效对象定义→
可审计实体实例」窄链。不宣称单位可操作（交付边界红线）。

## 证据 ID

- E-0229 增补十二（合入链/在库门/last-wins/原版相位先于修改相位/事实X-1
  记录头语义/UnitMetaData 映射 W-1）——全部在库，纯消费零新 REA job。
- E-0229 勘误三（doo 读/写体 FUN_6f7567e0/FUN_6f75b530）——raw
  `evidence/raw/out-20261114045242-e0229o-merge-chain-7ia5.json` 复读
  （全伪码两体），用于 doo 放置面阻塞定界与头对位勘误候选。

## 资源/REA 依赖

- testdata 安装根生效链四档（EffectChain）；Human01 war3map.w3u
  （war3.mpq 按名提取，内存态不入库）。
- 一次性语料探针（doo 三图头+Unset 扫描）开发期运行后删除，不入库。

## 实现范围

- `crates/war3/src/world_entities.rs`（新）：EntityId/TemplateId/MapRecordRef
  消费面/TemplateField（Effective/Unresolved）/EntityTemplate/EntityInstance/
  InstantiateError（NoMapSource/UnknownObject）/UNIT_PINNED_FIELDS 六字段
  语料锚样例集。
- `crates/war3/src/entity_store.rs`（新）：EntityStore——instantiate 两段门
  （来源门 map_record→定义门 library_gate）→模板解析/共享（对象×字段签名
  去重）→实例登记；查询面 entity/entities/len/is_empty/by_object/template/
  template_count/field（快照语义，GameTick 前置稳定接口）。
- `crates/war3/src/objdb.rs`（增补 +59 行）：MapRecordRef + map_record +
  library_gate（effective_field 同源解析序/门序的独立暴露）。
- `crates/war3/tests/world_entities_e0229.rs`（新）：6 测（标准值三形态/
  修改+继承/合成继承链+模板共享/错误三段门+未决四态/查询稳定面/钉值字段集）。
- 未入 lib.rs（tests #[path] 双编译；晋升=前缀改写+注册，归 GameTick 集成窗）。

## 未决项

1. **doo 放置面**：读体记录推进被 vt+0x60 行读体（未逐体）阻塞——记录尾段
   长度未证⇒不可步行；实体模型不消费 doo 字节，放置来源（位置/朝向/属主）
   沿留（取证面=doo 行读体逐体）。
2. **doo 头对位勘误候选（归 mapload 归属窗）**：引擎读序 v>4 @8=子格式版、
   @12=条目数、首记录@16（三图语料×37B 下界核查）与 mapload
   `DooHeader{count@8, unk12@12}` 对位不符；本刀不触 mapload.rs。
3. 模块晋升（lib.rs 注册）与 GameTick 消费接线归集成窗（他窗 runtime_host/
   tick_runtime/world_events 在途——共享树在案，本刀零接触）。
4. objdb 既有沿留面不变（Profile 虚带 wts 链/type2/辅对/ItemData 施加直证等，
   见 e0229 增补十二沿留清单）。

## 验证结果（实际输出）

- `cargo test -p war3 --test world_entities_e0229` → 6 passed; 0 failed。
- 回归：objdb_e0229 4/4 + game_session_objdata_e0229 5/5 + slk_e0229 8/8
  + evidence_index_format 5/5。
- `cargo check -p war3 --all-targets`：本刀三文件零告警（余警=他文件基线族
  六处：devchain/glue_bnet/mapload/netcmd/p1_menu_chain/window_cursor）。
- rustfmt：world_entities/entity_store/tests clean；objdb.rs :540 段=HEAD
  既有未格式化行（本刀 diff 零触及该 hunk，外科式保留）。
- 全量未重跑（e0130 散文件漂移白名单红在档，修复归 E-0130 重登记循环）。

## 登记联动

e0229.md 消费注记五 / EVIDENCE.md E-0229 行开发列 / TRACKS.md 刀行 / 本档。
