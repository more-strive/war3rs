# plan-ev-damage-20261116：伤害 native→生命值变化静态取证（E-0240）

窗口前缀：parallel-ev-damage-20261116。取证窗（零行为代码）。
开工/收刀：2026-11-16。

## 目标

从 native 表入口切入，静态取证伤害 native 到生命值变化的调用链：
UnitDamageTarget 0x6f1fab70 / UnitDamagePoint 0x6f1faa80 / SetUnitState 0x6f1f7a80。

## E-ID

E-0240（docs/evidence/e0240.md；EVIDENCE 索引行+TRACKS TR-BATTLE 挂号已落）。
开工前核定：E-0239 被 parallel-ev-booltype 窗认领在先，E-0240 全仓 grep 零占用。

## 依赖

- 目标：Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a
  （本机两副本 E:/…/WarcraftIIIFrozenThrone/Game.dll 与 D:/Game/Warcraft III-1.27/Game.dll
  实算一致）。
- 共享桥：D:/tools/rea-snapshots/rea-job.mjs，driver 35796 热态；本窗 12 批全走共享会话，
  未冷启动、未停司机、未切目标。
- 语料：scripts\common.j 生效档=War3Patch.mpq（166690B sha256 9cb04da1…，
  探针 parallel-ev-damage-20261116_commonj.py 复用 probe_e0006_decrypt.Crypt）。

## 查库结论（开工前）

三入口注册面签名在库（e0211-natives.txt:434/546/547）；体级 `grep evidence/raw/` 零命中=空洞；
战斗机械本体零取证在册定谳（e0231.md:225 Unsupported 四项；combat_rules 刀 eb39e8a9 仅注册锚）。
既有证据直接引用未重取证：Convert 恒等族=E-0211 增补T；软浮点除法=E-0211 增补N；
键算术/注册族=E-0211 增补P；池摘取原语=E-0211 增补U。

## 纯取证范围（实际执行）

jobs×12（a-entries/b-core/c-apply/d-defer/e-vt/f-vtslot/g-vtdump/h-slots/i-lethal/
j-field/k-deathgate/l-difftail）+raw×12 全入库（sha256 全表见 e0240.md）+摘要 13 件
（分班 10+commonj+unitstate+master 主摘要自足）。班C 0x6f6af6b0 invalid_request
（非过程地址）如实记档。零运行期动作、零 attach、零视觉识别。

核心事实（全链详见 e0240.md 与主摘要）：
- 三入口参数门/拒绝条件/返回值（汇编钉 thiscall ECX 折叠实参传递）；
- UnitDamagePoint 参数名=common.j 原文（delay,radius,x,y,amount）——delay 分岔即时/延迟域；
- 解析器对 6f1d1550/6f1d17d0（句柄表+会话 tag 门）；WidgetDamageData 九域单一构造源；
- CWidget vtable=0x6fa49f4c/CUnit=0x6fa4a704（TD→COL→元槽猎捕）；承伤 vt+0x120/
  生命写 vt+0x124/治疗 vt+0x128；
- 承伤管线：修正器链→护甲双模式（DefenseArmor+七类 DamageBonus 表）→落血=治疗槽
  （HP 唯一变更咽喉）；生命字段=stat+0x78 夹取 [+0x80,+0x84]，软浮点加；
  KillUnit≡SetLife(0.0)（汇编钉）；写后 CEvent 0xd01e6+差报分发；
- **致死边界定谳：死亡处理在差报监听者域、不在生命写入链**；死亡事件键 0x80259
  （注册站 6f25c350）、承伤族 0x80234、延迟订阅 0xd01c1；
- 运行期初始化域（DAT_6fbb81d8/6fbec34c 带等静态恒 0）——产品面常量不得以静态读数伪造。

## 未决项（①-⑧ 全文见 e0240.md）

死亡处理监听者域体级；运行期初始化写方（Bonus 族惰初始化已证、其余未证）；weapontype
消费点；生命/法力域归属分流（6f03afb0 族 ECX 隐参）；枚举请求子系统 6f661060；
延迟域到期激发体；ReceiveDamage 邻接小体；unit+0xE4 防御值源。

## 实际验证结果

- 本窗 raw 解析：parallel-ev-damage-20261116_extract.py v2（content[].text/structuredContent
  双层解包）逐班提取 13 份摘要，全部 batch_decompile 项 status=ok（除如实记档的 1 项
  invalid_request）；汇编/字节读/search 结果全数核对入档。
- 调用关系/字段断言：主摘要①-⑦ 逐条有 raw 源（evidence_id 在 raw 内）；哈希：12 raw
  SHA-256 全表+common.j 语料 sha256 入档。
- 索引格式专项验证：`cargo test -p war3 --test evidence_index_format` **5/5 通过**
  （E-0240 行合规）。未跑全仓 test/build（任务书纪律），未跑他窗测试。
- 静态取证零运行期行为验证——「已验证」仅指登记格式与静态解析链，非运行期行为。

## 状态

- [x] 查库（零体级空洞定谳）
- [x] jobs×12 + raw×12 + 摘要 13 件入库
- [x] 两级登记（e0240.md + EVIDENCE 索引行 236 条 + TRACKS TR-BATTLE 挂号）
- [x] 索引格式专项验证 5/5
- [x] 收刀。不写实现；消费候选=combat_rules 归属窗/战斗子层合刃窗。
