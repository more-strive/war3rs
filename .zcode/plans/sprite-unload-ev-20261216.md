# SPRITE-UNLOAD-EV 任务记录（2026-12-16·render/worldrender 台账 w44 第 113 轮·纯取证零码）

## 目标

消费 worldrender 台账 R112 沿留移交①（＝R111 沿留① 现态维持待领件）：FUN_6f570190（FUN_6f57dac0
分支A 每载卸放体·e0264 增补十三只转录 256B 头段）全形（序言字节、extent、被调面、返回语义）与业务名。
纯取证零码；零 REA job（桥冷＝零桥 capstone＋PE 直读通道）；零 War3.exe 启动/attach、零运行期探针、
零视觉判读、零 unicorn/执行台；crates/ 零触碰。

## 对账与取号

- 开工 fetch 后 HEAD `5582c23e`＝调度基点同点（AUDIO-TAIL-EV audio 台账轮 54）；origin/main 同步。
- 台账末节 HEAD blob 现读＝第 112 轮（ANIMA-MATRIX-EV bf39126b）＝按「末节现读顺延」取 **R113** 零撞号。
- 任务书面「RENDER-TAIL-EV 续跑窗＝e0302 域」避让条款照办：本窗零触碰 e0302 域。
- 工作树三共享档（e0264.md/worldrender 台账）M 形＝BLOBFILE 陈旧基先例（diff 全为删除＝缺最后落库增量）；
  动档以落位前一刻 HEAD blob 重建基点，显式 --base。
- R112 沿留③（FUN_6f766ad0 归型句·归 e0313 域）④（e0302 未决 12/14＋第 61 轮 9–11）不取原样接转；
  沿留②（FUN_6f76ef80/FUN_6f343150/FUN_6f3431c0 三体语义·按需）按额度节约令（war3rs-quota-lean-loop）
  移交沿留，本刀只做第①件。
- 基准哈希 sha256sum 实跑双符：War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`。

## 证据 ID 与资源/REA 依赖

- 消费（命中即引零重证）：E-0264 增补七 续轮追记①②（裸 ret 栈参共享形在档句＋FUN_6f46f440＝4CC
  分派单元字段 getter 正名 937 E8 callers）／增补八 C（FUN_6f038ae0 host-fallback）／增补九 A（载货
  实例域布局·FUN_6f56d4f0＝CargoDrop vt+0x418 体·FUN_6f56fd80 三 slot 共享下游）／增补九 B（订单带
  体·FUN_6f053660 阈 [0x6fbea88c] 语境）／增补十 D（'Adro' getter·FUN_6f57dac0 slot195）／增补十三
  （256B 头段·'Achd'/'Bmil' 键族沿留）／增补五（安装体 [ebx+0x50] 三读→FUN_6f3f6920 同族语境）；
  E-0002（RTTI）；E-0250（FUN_6f0527e0 软浮点乘签名 ECX=dst,EDX=a,栈=b）；E-0310（FUN_6f3f6920＝
  AbilityDataLevel Area 取值体 Q2 89B·FUN_6f634b40＝'AEbl' CAbilityBlink 合法落点行）；E-0255
  （FUN_6f532140 resolve 家族）；E-0258（FUN_6f564c90 harvest vt+0x2fc）；R107 occup-order-ev
  （FUN_6f5c8b30＝CAbilityDevourCargo slot196 RTTI 表·FUN_6f5712c0/FUN_6f053660 call 形态）。
- 本窗产出（登记 E-0264 增补十四·零新 E-ID）：FUN_6f570190 全形与业务名＋'Amed'（0x416d6564）新 4CC
  ＋FUN_6f3dc6a0 12 参发射站级形＋caller 全谱 15 站/11 容器＋两在档 caller 站级装配与返回消费。
- 零在档真新体七件（python 字节级全库普查）：FUN_6f3dc6a0／FUN_6f359ff0／FUN_6f49db10／FUN_6f4aee40／
  FUN_6f564a40／FUN_6f564b80／FUN_6f571400＋'Amed'。
- 查库工具坑记录：本机 Git Bash grep 循环多模式逐项 grep 出现漏报（FUN_6f5712c0 实在
  occup-order-ev-cargo.txt:596/751·render-occup-w2-owner.txt:40＝call 形态在档）——改 python 字节级
  全库普查复核后修正全部「零在档」表述；后续窗查库建议直接用 python（与 [[war3rs-gitbash-grep-cr-false-positive]]
  坑族同源）。

## 实现范围（纯取证）

- FUN_6f570190 全形：extent [0x6f570190,0x6f570337) 423B/159 条·thiscall 5 栈参 ret 0x14
  （arg1=rec·arg2=&x·arg3=&y 分立单 dword·arg4=范围门跳过旗·arg5=[ebp+0x18] 全体零读＝死参）·
  尾垫 cc×9＋邻函数 FUN_6f570340 真入口；站级链 17 站全钉（host 兜底→0x100 门→'Adro'/'Amed' 双
  查询→双能力门→主路径三静默门→位源解引→FUN_6f359ff0→FUN_6f634b40 落点计算器→FUN_6f030840(1)→
  FUN_6f3dc6a0 12 参发射→FUN_6f030840(0)→FUN_6f053660→FUN_6f3f6920 Area→arg4 门→FUN_6f0527e0
  Area²→comiss→写回→ret 0）。
- 返回语义：0＝成功（含 *arg2/*arg3 写回）；0x4c＝被拒；静默返 0 与成功同码。
- 'Amed'（0x416d6564）＝新 4CC：FUN_6f61ba60 6B 常量 getter `b8 64 65 6d 41 c3`。
- 被调面 11 体尾 ret 形＋在档身份 join（E-0250/E-0310/E-0255/E-0258/R107 五 join）。
- caller 全谱：全图 E8 恰 15 站（E9/imm32 双零）/11 容器（cc 垫＋558bec 序言验证）＋两在档 caller
  站级装配与返回消费（分支A neg/sbb/inc 归一 flag＝1 iff 返 0→rec vt+0x180 第三参；订单带体
  test/jne 非零跳过＋rec 位 0x100 支 FUN_6f5712c0 预填位＝死载同构）。
- 业务名裁定：FUN_6f570190＝每载卸放发射体（维持 R111「每载卸放体」名·范围精化＝非分支A 专属：
  订单带体/CargoDrop vt+0x418 体/DevourCargo slot196 同形消费·15 站全谱）。

## 验证结果（实际输出）

- 探针 `evidence/parsers/probe_sprite_unload_ev.py` **101/101 PASS**；`--write` 双跑＋`--check`
  复跑同哈希 `1f4d12769ff16398cf15e8ce1bb763deb08c2a251c20bfde166b1dd8906dee4a`；摘要
  `evidence/summaries/sprite-unload-ev.txt` 62 行纯 LF（python 字节级核验）。
- 首跑 19 红全自身钉值缺陷（读长×12／bare ret 期望形 None vs ''×6／分支A 站窗长 34→38／INS_D
  误用于他体地址），逐笔对照真字节修正＝「自检红先核自己钉值」先例续证。
- 组装器核验：e0264 blob 627→647 行、台账 1927→1936 行、tr-render 13 行 LF 守恒·前沿行锚替换
  （第 113 轮置顶·第 112/111 轮降前序断言全 True）。
- 纯取证零 crates（cargo 门不适用）；evidence_index_format 未跑＝EVIDENCE.md/TRACKS.md 索引 token
  零触碰；**全量未跑（多窗口令）**。

## 未决项（沿留移交·第 114 轮起）

① 被调面余留体级：FUN_6f3dc6a0（12 参发射·真新体）／FUN_6f359ff0（真新体）／FUN_6f053660（距离量
候选·体级空洞）／FUN_6f030840（业务名·[0x6fbb82bc] 上下文）／FUN_6f5712c0（死载位源·体级空洞）／
FUN_6f634b40 是否就地改写 *arg2/*arg3。
② caller 容器体级待领五件（FUN_6f49db10/FUN_6f4aee40/FUN_6f564a40/FUN_6f564b80/FUN_6f571400）＋
在档容器按需。
③ 0x4c 失败码业务义（运行期/对局域）。
④ 字段域：[host+0x1ec]／[ability+0x3c]／[ability+0x50]（R110 沿留④ 原样＋本窗读站 0x6f5702f2＋
AbilityDataLevel 域 join）／[host+0x5c] bit8(0x100)／[rec+0x5c] bit12(0x1000)／vt+0x268／rec
vt+0x180 十参体语义。
⑤ 'Amed' 键业务名（能力数据域·0x6fbe7exx 串址面归 e0169 沿留）。
⑥ R112 沿留②③④⑤原样接转。

## 账目（本窗文件）

- `docs/evidence/e0264.md`（增补十四·BLOBFILE 自 HEAD blob 纯 LF 尾追加·显式 --base）
- `.zcode/plans/worldrender-parity-ledger.md`（R113 节·BLOBFILE 同口径）
- `docs/tracks/tr-render.md`（前沿行第 113 轮置顶·第 112 轮降前序·BLOBFILE 同口径）
- `evidence/parsers/probe_sprite_unload_ev.py`（新件）＋`evidence/summaries/sprite-unload-ev.txt`（新件）
- 本任务记录（新件 LF）
- 工作件留 `.local/sprite-unload-ev/` 不入仓；`crates/` 零触碰；他窗在途件（盘面 M 与未跟踪件）
  零触碰零代修零卷入。
