# DOTA-CINEGATE-EV29 任务记录（2026-12-18·续棒第九刀）

## 目标
续棒令取 R511 沿留①＝FUN_6f4d0c60 own-body 逐句全转录拆段专刀（深夜拆小批＝先取前段 1–2 段）。fetch 后台账末节现读 **R511**（本窗前刀）＝取 **R512**·增补**三十四**零撞号。件名核查 ev29 零冲突。段切＝**段一 186 行**（0x6f4d0c60..0x6f4d0e92·jne 0x6f4d0e9b 止）·段二余 185 行（0x6f4d0e94..0x6f4d10a2·含尾段 tag 0xb 语境 R511 既钉）沿留拆段二。

## 证据 ID 与依赖
- 闭合：R511 沿留①（本窗前刀 extent/类名/census 既档）→R512 段一。
- 既档 join：e0328 R511（extent [0x6f4d0c60,0x6f4d10a3) 1091B/371＋CBuffCyclone＋移交①行）＋R509（沿留④⑤）＋e0336（FUN_6f66a710 查体）。
- 零桥取证：capstone＋PE 直读（Game.dll sha256 e04d1716…0c3a 探针 S0 门）；零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。

## 实现范围（纯取证零码·段一）
- extent 复验＝[0x6f4d0c60,0x6f4d10a3) 1091B/371 裸 ret＝R511 既档同读数。
- **段一 186 行 SEQ 钉值表全转录**（0x6f4d0c60..0x6f4d0e92）＝序言/SEH（handler 0x6f8ff3e8＋cookie）＋[ebx+0x30] 惰性取（FUN_6f038ae0 e0250 族既档站 0x6f4d0c94）＋前段编排带（call 族/虚调带/分支网·**SEQ 期望表脚本机械生成零手抄**＝R505/R507 纪律）。
- **生成器事故实录（本窗流程教训）**：探针经 python -c 组合脚本生成时转义层三连损伤（b"\0"→真 NULL 字节／SEG1 列表闭合 ))→]／summary join \n 展开为真换行／b"\x55\x8b\xec"→非 ASCII 字面）＝按「长文本一律 Write 工具落文件」既有记忆本应直写＝已逐项字节级修复＋Edit 收尾＝后续大体拆段探针一律 Write 直写模板＋生成器只产数据行。
- caller/census 面承 R511 既档（63 站/37 静态种＋13 虚站/vt-only/CBuffCyclone slot208）零重证。
- 账目＝e0328.md 增补三十四节＋台账 R512 节＋tr-battle.md 前沿行 R512 置顶＋探针/摘要两新件＋本任务记录；EVIDENCE.md/TRACKS.md 索引 token 零触碰；crates/ 零触碰；他窗在途件零触碰零卷入。

## 未决项（沿留移交 R513 起）
①FUN_6f4d0c60 own-body 段二 185 行逐句（0x6f4d0e94..0x6f4d10a2·含尾段 tag 0xb 语境 R511 既钉）＝拆段二专刀②CBuffCyclone 类域下游＝按需③tail 新 callee extent 面归既档域窗＝按需④R509/R510/R511 沿留余项承原样。

## 验证结果
探针 `evidence/parsers/probe_e0328_cinegate_ev29.py` **204 PASS / 0 FAIL**（S0＋E1 extent/序言/SEH/insns/tail 复验 7＋E2 段一 186 行 SEQ＋E3 段界 2＋J1 五断言三档既档 join）＝`--write` 双跑＋`--check` 复跑 EXIT=0＝摘要 sha256 `e8c8c2436868ec312c207c6d6c84debf83061737b10910003760ae39ffab6eb9`（686B 纯 LF）＝自检红一笔自身面（J1 断言串与增补三十三粗体形态差按原文勘正）＋生成器事故三笔已修复如上。纯取证零 crates（cargo 门不适用）；**全量未跑（多窗口令）**。
