# 任务记录：parallel-ev-unitdoo-20261116（E-0241 war3mapUnits.doo 单位放置记录静态取证）

日期：2026-11-16。窗口性质：**纯取证零写码**（不写行为代码、不触地图/MPQ 语料、不跑游戏）。

## 目标

war3mapUnits 单位放置记录静态取证（E-0229 增补十三 未决14/15 承接独立刀）：
- FUN_6f7567e0 / kind2 分支 FUN_6f757310 / FUN_6f75e870 相关调用；
- host vt+0x34 返回 2 的类型定位；
- 单位文件名称构造、打开与加载链；
- ROC v7/sub9 与 TFT v8/sub11 版本分支和记录边界；
- 重点：GnollWood v8/sub11 rec003 附近 0xffffffff 空类型记录时的后续记录边界判定；
- 对照=LostTemple TFT v8/sub11 已闭合 113 条；不得把 doodads area 字段结构套用到 units。

## 证据 ID

E-0241（登记 `docs/evidence/e0241.md`+索引行+TRACKS 挂号；对 E-0229 提五则勘误候选〔增补十四〕归归属窗复核）。
开工核对：Game.dll sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a` 吻合；共享 spool 会话已在同目标（status 13:54 复核），复用热桥零冷启动零切换；E-0239/0240/0242 已被并行窗（booltype/damage/statesource）占用，让号顺延取 0241。

## 资源/REA 依赖

- 查库先行：e0229o/e0229x raw（FUN_6f7567e0/FUN_6f757310/FUN_6f75b530/FUN_6f75bb60/FUN_6f756c00 伪码）+e0229w2/w3/w6/w9/w10+e0212c/h raw（走查族/单例/vtable）+摘要 `e0229-doo-corpus-vtdoo.txt`+探针 v1——全部复用零重投。
- 新投：job `parallel-ev-unitdoo-20261116_{a..f}` ×6（61 调用零 isError；f=12 个 `--calls` 增量批 34 调用合并重投配方）→ raw ×17 入 `evidence/raw/`（保留 spool 原名）。
- 语料：war3.mpq/War3x.mpq 五图 war3mapUnits.doo 只读（读取链=E-0006/E-0007/E-0043/E-0212C 转录）。

## 实现范围（纯取证交付物）

- 逐记录布局契约（基记录 37B+附加段全门序；表 A 两层/B·C·D 单层；sub9↔sub11 差两处；无尾段；行区 1B 与版本无关）；
- 五图逐记录偏移账本+EOF 精确闭合（探针 `parallel-ev-unitdoo-20261116_walk.py` v2；摘要 `parallel-ev-unitdoo-20261116-unitsledger.txt` 自足）；
- 记录边界机制定谳（顺序消费+计数域变长；type 在读/写附加段体 param_3 零消费；写侧过滤 type!=0∧!(flags&0x400)）；
- 走查族全谱（读/写原语 usercall 构名机制 asm 钉定；七对孪生壳；扩展名池；".doo" 读器三表 RTTI 定名 CDoodads/CWorldObjects/CBlightPuffs）；
- kind2 宿主/「war3mapUnits」名构造静态缺席否定面（扫描方式在档佐证）；
- FUN_6f75e870 第二 xref 0x6f75b842 定性=写壳 FUN_6f75b830 体内。
- 不负责（任务书红线）：对象默认值/自定义覆盖合并、object_merge 实现、单位运行期创建——未触。

## 验证结果（实际输出）

- 探针 v2 `python -I` 双跑 stdout 同哈希 `68b079e497fe8a5594c4882ba323f4035a54ac64ac019da4c4cda5563e00c52b`，断言 **20/20**：五图 EOF=CLOSED（5947/15000/15183/12919/16096B 精确）+尾 id uniq=count+基长门+0xffffffff 计数=0；doo 侧 0xffffffff 复核一次性脚本六图零命中。
- REA 61 调用零 isError；目标哈希/共享会话双核对；`normalized_result` 全量解析（空结果不计证据）。
- 索引格式专项：`cargo test -p war3 --test evidence_index_format` → **5 passed; 0 failed**（E-0241 行入工作树后）。
- 按任务书不跑全仓 test/build、不跑他窗测试。

## 未决项

E-0241 未决①-④（kind2 宿主运行期通道/附加段字段语义消费体/行区 1B 引擎侧读体/写壳 FUN_6f75b830 调用通道）；E-0229 勘误五则待归属窗复核。
