# 任务记录：INPUT-FHDRV-EV（对局线纯取证窗，battle R188）——INPUT-W4（R186）沿留六件清账

- **日期**：2026-12-08；**基线**：开工 HEAD=bc312b36（对局台账末节 R187＝UANIM-W6），认领 **R188**；双二进制开工核：War3.exe `487622DF…5E0F2`／Game.dll `E04D1716…0C3A` 与档头一致。
- **目标**：把 `docs/evidence/e0313.md` 消费注记十（INPUT-W4，R186）沿留六件取证定谳，交付落码契约给后续纯消费写码窗：①FUN_6f36ec40 深体；②缓存坐标第二臂 FUN_6f36f210；③FUN_6f0a22b0 其余门位；④CGameUI 注入链；⑤帧树递归分发 0x6f0996e0；⑥选圈贴地与 world_entry 帧走查（E-0264/E-0231 交叉，只取证不越界消费）。
- **证据 ID 与查库命中（先查库后取证；零重复取证）**：
  - ①FUN_6f36ec40：e0262/e0260 dump 在库（`evidence/parsers/_dump/e0260/0x6f36ec40.c` 7,660B＋callers＝{FUN_6f3683f0, FUN_6f36f210}）；本班补站级字节（e0313 增补 FHDRV-EV4 §A）。
  - ②FUN_6f36f210：e0260 dump 327B 在库＋EV2 §A 头窗；本班 60B 全录＋9e0c 死载定谳＋真身 caller FUN_6f372590（§B）。
  - ③FUN_6f0a22b0：e0244 job k raw（`out-20261116154603-ev-p1-mousehit-k-framewalk-1605.json` results[0] 伪码全文）＋e0059 槽10 行＋e0297 S5；本班 67B 全录字节钉（§C）。
  - ④⑤：**真空洞**（无 raw/dump 含 FUN_6f0996e0 体；e0170 ⑤/e0313g 站 0x6f09bf3b/e0313h 双 slot10 站表＝片段）→本班 FUN_6f0996e0 410B 全录＋FUN_6f09be30 头/尾窗＋注入链闭合（§D）。
  - ⑥：贴地机制本体 e0264 增补三 B/四 D 已档（零重复）；归口空洞＝FUN_6f637730/6f637630 驱动方→本班三张类分派表（CSelectable/ItemShadowFile/CDestructable）slot96/104 定谳（§E）；world_entry 帧走查驱动＝§D FUN_6f09be30（R185 上游锚补全）。
  - 其余复用：e0059/e0297/e0304/e0170/e0335/e0335c/EV2/EV3 全节（见 e0313.md 增补节头注）。
- **资源/REA 依赖**：零 REA job（开工判活＝驱动未运行、Ghidra 桥冷；沿 EV2/EV3 先例全程零桥 capstone，未预热、未动队列中他窗遗留 1 任务）。目标 Game.dll 零桥 PeImage＋capstone 线性反汇编（`probe_e0308_hero_static.PeImage` 复用）。
- **探针与摘要（双跑同哈希）**：`evidence/parsers/probe_e0313i_fhdrv_ev4_static.py`（sha256 `096181f53ee90b9b2e86c17ab9cc0d82026360081f76665390b992f679692b54`）→ `evidence/summaries/e0313i-fhdrv-ev4-static.txt`（**54/54**，35,001 B，双跑 sha256 `82f2de75219c1bcac1a0fb2dddec921ad58b2b3ababee8ef1db8fa0403271829`，--write 双跑逐字节一致）。命名注记：任务书示「e0313e-fhdrv-ev-*」前缀位已被 fxenv-ev5 占用（e0313d–f＝fxenv ev4–ev6），按系列顺延取 **e0313i**（g/h＝fhdrv ev2/ev3），避让他窗目标不变。
- **实现范围（纯取证，零行为码）**：六节字节面（见 e0313.md 增补（FHDRV-EV4）§A–§H）＋勘误候选三条（EV2 §B bit4 写方 heur 误归属＝独立小包装 0x6f0998e0/0x6f099900；EV2 §A 第二臂 9e0c 死载＋caller heur 误归属＝真身 FUN_6f372590；e0335 Q3 镜像基址 0x6fb66308 补全）。文件面＝`docs/evidence/e0313.md`（本班增补节）、`evidence/parsers/probe_e0313i_fhdrv_ev4_static.py`、`evidence/summaries/e0313i-fhdrv-ev4-static.txt`、`docs/EVIDENCE.md`／`docs/TRACKS.md`／`.zcode/plans/battle-parity-ledger.md`（三共享档 BLOBFILE 自 HEAD 字节构造）、本任务记录。
- **未决项（沿留，e0313.md 增补 §G）**：①接口表读取方（slot96/104 逐帧驱动体，选圈/世界渲染归属窗）；②FUN_6f372590 读取方、ctor D 体级、泛用 ctor 唯一站宿主；③局部变换对象 vt 0x6f956574 类身份；④0x6fb66308 镜像域全字段；⑤FUN_6f36ec40 result 分支业务语义（dump 转录级）。
- **验证结果**：探针自检 **54/54 PASS**（`python -I` 裸跑 EXIT=0；--write 双跑同哈希 `82f2de75…1829`）；首轮至八轮迭代记录＝体界 unpack 修正（body_of 返回序）、`[wf+0x1c4]` 写站 esi 形、fire 站 `call [eax+0x10]`、TRefCnt dec 全 rm 变体、子链读站 `[edi+0x18]`/`[esi+0xc]` 形、COL 域修正（.rdata 邻域实为函数表＋表尾名串而非 COL vt）。evidence_index_format 套件提交前另跑（见下）。全量未跑（纯取证窗，零 crates/ 触碰；多窗口令 2026-12-05）。
- **红线遵守**：零 crates/ 触碰、零 War3.exe 启动/attach、零运行期探针、零阻塞型可执行（探针自退出）；不写行为代码；多窗并发他窗在途件（menuflow/render/EVIDENCE 工作树 M 态等）零触碰零卷入。
