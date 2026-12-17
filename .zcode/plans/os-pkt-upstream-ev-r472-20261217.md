# OS-PKT-UPSTREAM-EV-R472 任务记录（battle 台账 R473；2026-12-17）

## 目标

续棒令（R470 落库 9ec0ce4f 后）＝R469 沿留①「os_pkt 上游定义＝何量被 ×0.8（INPUT-FHDRV-EV2
§H.3 在册沿留）」取证；①未全闭不取②。纯取证零码：桥冷零桥 capstone 真字节直读。

## 对账与取号

- 续棒令快照末节 R470；初 fetch 台账末节现读 **R471**（CINEGATE-EV 先落 e7aa59a1）＝初取 **R472**；班中重 fetch 姊妹窗
  CINEGATE-EV2 先落库抢号（0326ad0e＝R472·R471 沿留①③闭合面）＝按「先落库保号、后到让号」
  **改取 R473**（撞号让号·全量改号回放）。
- 基准哈希核符：Game.dll sha256 e04d1716…0c3a（探针 S0 断言）。
- 桥自核：本轮未再探活（沿用 R470 判读＝驱动未运行·桥冷＝零桥通道）。

## 查库先行

- 沿留原文定位＝e0313.md INPUT-FHDRV-EV2 增补 §H.3（L1046「os_pkt 坐标的上游定义（何量被
  ×0.8）＝Win32 WndProc 填充域＝沿留不变」）＋§H 残沿 L989（五枚透传字段上游归窗口输入窗）。
- 在档既有关键件：CMouseEvent ctor 族字段映射表（e0313 §D 13 字段表）／FUN_6f78a2d0 全体（14
  callers E-0313）／环压栈体 FUN_6f153650（E-0174）／弹出侧 FUN_6f1535c0（e0333 EV54·本次勘正
  候选对象）。

## 定谳（详 docs/evidence/e0313.md 增补 OS-PKT-UPSTREAM-R472 节）

1. **×0.8 量域钉死**＝ctor 主体 FUN_6f058560 own-body 首录（[0x6f058560,0x6f058610) 176B/53 条）：
   os_pkt 字段映射全表（7 dword 透传）＋**+0x14/+0x18＝movss f32 载入**→FUN_6f78a2d0（out_x=
   &this+0x24/out_y=&this+0x28）＝「何量被 ×0.8」＝包内两个 f32 字段。
2. **六臂族全形**＝FUN_6f058d30/0x6f058da0/0x6f058e10/0x6f058e80/0x6f058ef0/0x6f058f60（os_pkt
   →ctor 建局所件→event_id 覆写 0x400500c8/**cc**/ca/cb/**c9**/cd（机器读数真序非递增）→handler
   vt slot4 投递）＝WndProc→UI 事件翻译臂。
3. **泵链五体首录**＝压栈 FUN_6f153650（5 字段）／**真弹出体 FUN_6f1535a0**（5 dword 出参·勘正
   候选①＝在档「弹出侧 FUN_6f1535c0·四 dword 出参」记名与字段数双错·0x6f1535c0＝体内站＋全镜像
   零引用孤儿负证；FUN_6f0587a0 同负证）／环空谓词 FUN_6f153620（5 条）／**os 事件读取体
   FUN_6f1532b0**（401B/122 条·双源五 dword 记录：0x6fbdaa1c 字对槽→type=4／环弹／空则消息泵）／
   drain 环 FUN_6f059b00（64 条）→15 码跳表 FUN_6f05a310（全表 15 项钉）→type4 薄包装
   FUN_6f05a270（mov edx,0x1c→FUN_6f05ae90 内队）。
4. **f32 产生域＋沿留收窄**＝全 .text cvtsi2si 零站（负证）＝环队 int 像素→包 f32 无就地转换站；
   cvtdq2ps 站群＝f32 产生域（FUN_6f0598f0 光标钳制管线·窗矩形 .data 槽 0x6fbb8904..10＋margin
   1.0f；0x6f059bb0/0x6f05a0e0 宿主沿留）。**os_pkt+0x14/+0x18 直接填装站未定位＝沿留收窄**
   （候选域＝内队出链分派体／设备态拷贝域）——量域与上游链已闭，填装站归下一刀。
5. 关联面＝FUN_6f153550（SetCursorPos 包装）／FUN_6f153210（GetCursorPos 包装·POINT 槽
   0x6fbdaa20）／0x6fbdaa1c 字对槽 4 站普查。

## 验证

- 探针 `evidence/parsers/probe_os_pkt_upstream_r472.py` **82 PASS / 0 FAIL**；`--write` 双跑同哈希
  sha256 `c35a8e495e4c74ec172f30ee175a86b0badc48af35ee454767c4093a3767a32a`；`--check` 复跑
  same=True。
- 自检红三轮 21 笔全自身钉值缺陷（ctor ret 站址/edi modrm/LE imm/透传字节数/movss 字节数/臂 id
  偏移 +0x43→+0x46 与真序非递增/泵侧 ret 站址与条数（44→42·145→122·3 条→5 条）/jmp modrm
  14→24/movss modrm 1d→35/import disp32 偏移/GetCursorPos 形）＝机器读数为准逐笔修正钉值零改动。
- 纯取证零 crates（cargo 门不适用）；零 REA job（桥冷零桥通道）；零 War3.exe 启动/attach；零
  运行期探针；零视觉判读；零 unicorn/执行台。全量未跑（多窗口令）。

## 账目

docs/evidence/e0313.md（增补 OS-PKT-UPSTREAM-R472 节〔号位以内容为准·台账轮位 R473〕·BLOBFILE 自 HEAD blob 尾追加）＋battle 台账
R473 节＋docs/tracks/tr-battle.md（前沿行 R473 置顶·R472 降前序）＋探针/摘要两新件＋本任务记录
新件。EVIDENCE.md/TRACKS.md 索引 token 零触碰；crates/ 零触碰；他窗在途件零触碰。

## 沿留移交（R474 起）

①os_pkt+0x14/+0x18 直接填装站＝内队（FUN_6f05ae90/FUN_6f05c230/FUN_6f05e700）出链分派体或设备态
拷贝域（下一刀）②R469 沿留② CMinimap 祖先链翻转位（+0xc bit3）状态与走查翻译域（未动）③六臂
event_id 语义表（c8/cc/ca/cb/c9/cd 业务名＝窗口输入窗）④FUN_6f059bb0/0x6f05a0e0 两 cvtdq2ps
宿主体（按需）⑤R471/R470 及更早沿留原样＝本刀落库即收班不自任接续。
