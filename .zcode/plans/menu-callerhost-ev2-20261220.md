# MENU-CALLERHOST-EV2 任务记录（2026-12-20·续棒二·末棒）

## 目标

R524 节沿留移交⑤兑现（调度续棒令·本会话末棒 2/2 到限交棒·台账号 menu R525）＝新钉 callee 四站 own-body {0x6f30d780/0x6f794a40/0x6f7920e0/0x6f152af0}＋宿主 A/B caller 谱。裁定只落档不落码。

## 证据 ID 与资源/REA 依赖

- 消费既档：e0291 §③（0x6f152af0＝6B lock xchg 原语·原子原语三形族）；e0132 事实 D（FUN_6f029090＝Storm 错误日志回调身份）；e0271b（单 ret 空体族 FUN_6f8455b0）；e0271 SEQ-EV（FUN_6f8401f0 注册体同构形）；e0341（工厂返 6 同值域）。
- 零新 REA job（查库先行：0x6f152af0 引用即闭＋0x6f0291c4 宿主既档身份站新钉＋三体/宿主 C 空洞成立本窗执行）。
- Game.dll sha256 e04d1716…0c3a 动前实跑一致。

## 实现范围（纯取证零码·crates/ 零触碰）

1. **四 callee own-body 闭合**：0x6f152af0＝e0291 既档引用即闭（机读复钉 8bc2/f08701/c3 逐位 join）；0x6f794a40＝1B 裸 ret 空体（prev cc 墙·单 ret 族 join·caller 恰 1∈宿主 B）；0x6f30d780＝25B/7 getter(0xd) 挂起检查门（唯一引用=宿主 A je rel32 直跳·尾调 0x6f30b530 新站沿留）；0x6f7920e0＝273B/96 管理器注册核（FUN_6f8401f0 同构形 join·caller 恰 1∈宿主 B）。
2. **宿主 A/B caller 谱（E8/E9/jcc/dword 四通道 .text 全扫）＝各恰 1 E8 站单调用方闭环**：hostA→0x6f0291c4∈FUN_6f029090（e0132 既档·78 条覆盖归容·站新钉）；hostB→0x6f84774e∈宿主 C 0x6f847720（92B/33 新钉＝BNET provider 连接包装：[esi+0x698] 缓存门/返 6 支/call hostB/0x6f7a88c0 新站沿留/缓存写＋出参写）。
3. 归容方法注记：recon2b 的 cc-run 计算缺陷致首轮 NONE（recon2c 修正＝最近 cc 墙定位＋墙后逐起点线性覆盖验证）＝e0132 锚 0x6f029090 78 条覆盖成立。

## 未决项／沿留移交（R526 起·按需域窗）

- 新 callee 两站 own-body {0x6f30b530/0x6f7a88c0}＋宿主 C caller 谱（域窗按需）。
- R521②常量改名（域窗）·E-0271 未决①（P3 网络域）·运行期接线（他机）承原样。

## 验证结果

- 探针 evidence/parsers/probe_e0271f_callerhost2_ev.py **35/35 SELF-CHECK ALL PASS**＝--write 双跑＋--check 复跑同哈希 sha256 3ba37444b625e4cbbe290267c4e3268583b068b276dfe122b03fb82753074186（摘要 evidence/summaries/e0271f-callerhost2-ev.txt 4281B 纯 LF）。
- PIN=builder .local/menu-callerhost-ev-r524/{recon2.py→facts2.json＋recon2b/c·gen_probe2.py＋probe2_template.py} 机械注入零手抄；生成期自检红 2 笔全检查侧（heredoc 三引号截断/hostC rets 缺 builder 机械补——机器读数零改动）。
- evidence_index_format **6 passed 0 failed**（盘面 sha256 前后对拍 IDENTICAL 99067567…）。全量未跑〔多窗口令〕。

## 对账与账目

- 续棒令受理＝开工 fetch HEAD==origin/main==fa98aae62（48d26d66d 后两笔 CASE1FIX-W R523＋LOCKDEEP R251 与本面零交集）＝台账末节现读 R523 取 R525（「## R525」零占用·R523 已落库无需让号）＝件名谱 callerhost2/e0271f 零占用＝sentinel clean。
- **EVIDENCE E-0271 行本窗自有 token 五段瘦身**（CASE1SEQ-EV 逐支 SEQ＋问句裁定→CASE1SEQ 逐支＋裁定/CALLERHOST 三站宿主域→CALLERHOST 三站/LOADCHAIN-EV5 交界注记→交界/刀二域界定谳→刀二域界/MENU-EV3 未决③④闭→③④闭＝承载=SEQ-EV2/CALLERHOST-EV/交界注记/刀二/MENU-EV3 各节头在档机械核）＋尾 token「；CALLERHOST2 下游收口（R525）」＝格 153→**158≤160**（脚本实测回填·首轮组合 171 超顶后 token 改短形）·恰一行差·CR 397 守恒。
- 账目＝docs/evidence/e0271.md（增补·CALLERHOST-EV2·纯 CRLF 尾追加·CR 守恒）＋docs/tracks/tr-glue.md（前沿 R525 置顶·动态锚 1:1 前插·未触区恒等断言）＋docs/EVIDENCE.md（如上）＋evidence/parsers/probe_e0271f_callerhost2_ev.py＋evidence/summaries/e0271f-callerhost2-ev.txt 两新件（PATH=blobfile 等号形）＋本任务记录（工作树形）＝crates/ 零触碰＝工作件留 .local/menu-callerhost-ev-r524/ 不入仓。
- **本会话到限交棒**（续棒 2/2）＝落库即收班，不再自任接续。
