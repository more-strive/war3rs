# RENDER-SKIRT26-EV 任务记录（2026-12-18·render worldrender 台账第 184 轮·续棒令）

## 目标
R183 沿留③④（＝R181 沿留④⑤）两件 own-body：①CRegion vt slot0＝FUN_6f6ee6d0 own-body 全形；②应用体 FUN_6f6ffbf0 own-body 全形＋尾跳桩 FUN_6f6f2f60 三宿主归容与可达性。纯取证零码；零 REA job（零桥 capstone PE 直读）；零 War3.exe 启动/attach；零运行期探针；零视觉判读；零 crates。

## 对账（班中撞号让号）
调度令基点＝R182 落库后；开工 fetch HEAD=6a1d449f＝班中前移 749244f6＝SKIRT22 续棒二窗先落库 R183（增补四十九＝清单外新面·与本窗两件零重叠·其沿留③④＝本窗任务面原样）＝本窗接 R184／增补五十 零撞号。避让核＝SKIRT22 窗面（R178 沿①②对话框族）与本窗面不同·其盘面件（skirt22b/22c 探针与摘要）零触碰。

## 证据 ID 与依赖
- 基档＝e0300 增补四十七（CRegion 构造体/名字拷贝/setter/应用体站级·PDB 锚 CRegion.cpp）／增补四十九（虚表普查＝无活构造路·释放对 FUN_6f6ecc30 站级·方法坑①）＝本刀增补五十。
- join＝E-0313 C1/C2（FUN_6f7453f0/FUN_6f746f30 天气效果记录域·双参形对合）＋E-0300/E-0252（FUN_6f727fd0 站级）＋R181/R183 既钉。
- 基准哈希＝Game.dll sha256 e04d1716…（探针 S0 门）。

## 实现范围（定谳面摘要）
- FUN_6f6ee6d0 own-body＝代码段 240B/72 条＋双跳表 64B（A 9 项＋B 2 项＋byte 重映射 8B＝「8 臂」勘正）＝304B extent＋臂语义码 0..13。
- FUN_6f6eebd0＝131B 操作码执行体（E8 恰 3 全落 slot0＝唯一 caller 闭链死）。
- FUN_6f6ffbf0 own-body＝133B/46 条逐句＝键字节翻转→E-0313 记录查找/使能＝语义正名 CRegion＝天气效果区域对象。
- FUN_6f6f2f60 尾跳桩 23B＋三宿主（FUN_6f6ee000 102B 孤儿／FUN_6f6f2f80 179B／FUN_6f6fd930 27B）＋递归闭链两无序言小体（0x6f6fc96a 双体粘连 40B／0x6f6fda46 31B）＝FUN_6f6ff420 1396B 调用图死码＝裁定 CRegion 全家族静态面死码＝死码带并账三十三体 5790B。

## 未决项（沿留·第 185 轮起）
①FUN_6f6ff420 own-body（1396B·调用图死码·转录按需）②FUN_6f6eebd0 own-body（操作码→行为映射表）③FUN_6f6ea070 own-body④FUN_6f746910/6f727fd0 own-body⑤R182 沿留①②③按需⑥R181 余项承原样⑦R178 沿留①②＝SKIRT22 后续批⑧Storm!264＝Storm 域窗⑨FUN_6f0e3830 待桥⑩增补九 I 其余项。

## 验证结果（实际输出）
- python -I evidence/parsers/probe_render_skirt26_ev.py ⇒ TOTAL 8 PASS 8 FAIL 0（S0＋D1–D7）。
- --write 双跑＋--check 复跑同哈希 sha256 4f1cdea18f50068c91265792ee1021d18f50bf1e74d7e277e0b42093691e159f（摘要 8475B 纯 LF）。
- 自检红四笔自身面＝APPLY 断言行 0x2b/0x31 配错／COLD 尾 ret 站址手抄 991/064 实为 98f/062／cAP 的 E9 合法到达误入全零组／带账手账 2368 实为 2366＝机器表勘正四笔（机器读数为准）。
- 新方法坑＝.reloc 节 RVA 页巧合假阳性（FUN_6f6ee000 的 t−base 恰等 reloc 页 RVA＝通道扫描排除 .reloc 节）。
- 全量未跑（多窗口令）；纯取证零 crates＝cargo 门不适用。
- 登记面＝e0300 增补五十（CRLF 尾追加）＋台账 R184 节（LF）＋tr-render 前沿行（184 置顶·183 降前序）＋探针/摘要两新件＋本记录；EVIDENCE.md/TRACKS.md 索引 token 零触碰。
