# CMDBAR-APPLIER-EV-R474 任务记录（battle 台账 R513；2026-12-18）

## 目标

续棒令（R473 落库 69fc8c13 后）＝①R469 沿留②「CMinimap 祖先链翻转位（+0xc bit3）状态与走查翻译
域」对账核转＋②R470 沿留①「FUN_6f41bd50/6f545390 施加/预备核 own-body」（e0333 域按需可顺带）。
纯取证零码：桥冷零桥 capstone。

## 对账与取号

- 续棒令快照末节 R473；初 fetch HEAD=origin/main=69fc8c13（R473 顶）＝初取 **R474**；班中姊妹窗 CINEGATE 连环班
  R474..R512 先落库（含 R482 MINIMAP-FLIP-EV＝R469 沿留②余面终形闭合）＝按「先落库保号、
  后到让号」**改取 R513**（撞号让号·全量改号回放）〔号位追踪三段＝R474→R500（R499 误读）→R513（R512 现读）〕。
- 基准哈希核符：Game.dll sha256 e04d1716…0c3a（探针 S0 断言）。

## 查库先行定谳

- **R469 沿留②已由 R381/EV56② 静态面初闭＋R482 MINIMAP-FLIP-EV 余面终形闭合＝引用即闭零重证**（EV56②「祖先链翻转位
  （+0xc bit3）定谳＝链上全零」）：三成员出生面（CMinimap ctor +0xc 写站序 0→0x40 无 bit3／容器
  +0xc=0x12／CGameUI +0xc=0x1）＋全 .text 普查双形（imm 形恰 1 站 0x6f0a3c90）＋bit3 唯一直写站宿主＝CScrollFrame 专用 ctor FUN_6f0a3c20（ctor 尾双写对 [+0x10]/[+0xc] 各
  or 8·0x6f0a3c8c/0x6f0a3c90）→裁定 minimap→容器[+0x41c]→CGameUI 链 bit3 全零→走查翻转支
  不触发→**M(+0x72c) 直收屏幕 UI 域事件坐标**；R482＝写方归一全编码形普查＋置位方三通道矩阵＋
  走查 bit3 门全支复钉＝语义终形。本窗只做 byte 复核 join（0x6f0a3c90/0x6f0a3c20 两站钉值），
  不重证。
- R470 沿留①两体查库＝零 own-body 在档＝空洞成立；发射核 FUN_6f3dc4d0/转发壳① FUN_6f3dc6a0
  已在档（e0264 增补十五①②）＝族谱 join 既档引用。

## 定谳（详 docs/evidence/e0333.md 增补 CMD-BAR-EV9 节）

1. **FUN_6f41bd50＝[0x6f41bd50,0x6f41bd9c) 76B/29 条·ret 0x38＝第三转发壳**：esi=[ebp+8]（栈首参
   对象）→拷其首 8 字节 {vt,+4} 到栈对 [ebp-8/-4]→12 dword 原参重推（[ebp+0xc..0x3c]）→
   **FUN_6f3dc4d0 转发**（ecx/edx 调用方直穿＝发射核 this/单位信封）＝e0264 增补十五族谱第三壳
   （壳①=FUN_6f3dc6a0 双 8B 拷贝 89B／核=FUN_6f3dc4d0 449B 既档）。**E8 恰 9 站全落能力域**
   {0x6f3e7e92/0x6f3ed710/0x6f3ed7e1/0x6f3ed8cd/0x6f40c79e/0x6f4a13c3〔R470 在档〕/0x6f528db0
   〔R470 在档〕/0x6f54c50a/0x6f61313d}。
2. **FUN_6f545390＝[0x6f545390,0x6f5453b6) 38B/15 条·bare ret（栈中立）＝槽选择器**：
   [esi+0x30] 惰取 FUN_6f038ae0→cmp [eax+0x30],[esi+0x18c]→等＝返 [esi+0x190]／不等＝返
   [esi+0x18c]；调用侧 13 push 信封穿体透传（R470 6f528cb0 push→选→mov edx,eax→施加形）。
   **E8 恰 2 站** {0x6f528da7〔R470 在档〕/0x6f54b58e 新站}。
3. **R470 定谳精化**＝「6f545390 预备站 13 push」读法精化：13 push 信封系调用方（6f528cb0）预
   推、选择器栈中立不触碰、施加壳（6f41bd50）消费同一信封＝**信封单推双消费链**；「按钮内容写边」
   下游＝发射核 FUN_6f3dc4d0（e0264 增补十五② 既档 449B 全形）＝链面全闭。

## 验证

- 探针 `evidence/parsers/probe_cmdbar_applier_r474.py` **31 PASS / 0 FAIL**（S0 sha 门＋S1 壳③
  11 断＋S2 选择器 10 断＋S3 族谱 join 5 断＋S4 R469② 核转复核 3 断）。
- `--write` 双跑同哈希 sha256 `f5d3a9401a2020d16cbc5c3acb75c186b38d8e88cabd1e2b66f93288898e6964`；
  `--check` 复跑 same=True。
- 自检红一轮 5 笔全自身钉值缺陷（pin 长度三处/入口字节形/cmp modrm 88→48）＝机器读数为准逐笔
  修正钉值零改动。
- 纯取证零 crates（cargo 门不适用）；零 REA job（桥冷零桥通道）；零 War3.exe 启动/attach；零
  运行期探针；零视觉判读；零 unicorn/执行台。全量未跑（多窗口令）。

## 账目

docs/evidence/e0333.md（增补 CMD-BAR-EV9 节·BLOBFILE 自 HEAD blob 尾追加）＋battle 台账 R513 节＋
docs/tracks/tr-battle.md（前沿行 R513 置顶·R512 降前序·首插锚＝第一条前沿行动态锚）＋探针/摘要
两新件＋本任务记录新件。EVIDENCE.md/TRACKS.md 索引 token 零触碰；crates/ 零触碰；他窗在途件零触碰。

## 沿留移交（R514 起）

①壳③九站逐站宿主语境（施加点业务名·能力域窗按需）②选择器第二站 0x6f54b58e 宿主体（按需）③
R473 沿留① os_pkt+0x14/+0x18 填装站（内队出链/设备态域·下一刀）④R473 沿留③ 六臂 event_id
语义表⑤R512 及更早沿留原样＝R470 沿留①就此闭合·本刀落库即收班不自任接续。

## 续跑令对账节（2026-12-18 追记）

- 调度续跑令收到＝「本窗停滞且任务面未见落库提交」注记＝**快照陈旧形态**（令引快照末节 R473＝冻结于本窗 R513 落库前；briefing-stale 先例形态）。
- fetch 现读核验＝HEAD=origin/main=271ce7e7（台账末节 R514＝MINIMAP-FLIP-RECON 复活对账笔·零新取证）；**R513 节在档确认**＝本窗任务面已落库且已推（69fc8c13→…→9abb3375 链上）。
- 任务面现态＝①R469 沿留②：四重闭合链全清（EV56②@R381 静态面→R482 MINIMAP-FLIP-EV 余面终形→R513 本窗核转 byte-join→R514 FLIP 线复活对账哈希勘正）②R470 沿留①：R513 两体首录闭合③R473 沿留自任①③④＝移交在档（①填装站＝下一刀面·③六臂 id 语义表＝窗口输入窗域·④按需）＝**调度令范围内零可做余项**。
- 处置＝零行为对账收班（续跑令「零可做就零行为对账收班」条款）；本节为唯一增量（单文件任务记录追记·纯文档）。
