# DOTA-CINEGATE-EV30 任务记录（2026-12-18·接替窗一刀）

## 目标
接替死窗（前身两窗 sess_681f5721＝R499–R512／sess_a72f9787＝R498–R510 深夜集体卸载）取 R512 沿留①＝FUN_6f4d0c60 own-body 逐句段二专刀（主刀）。fetch 后台账末节现读 R512；班中连环前移 R513（CMDBAR-APPLIER-EV·08:50）/R514（MINIMAP-FLIP-RECON·08:52）＝**改号 R513→R515**（先落库保号、后到让号）·增补**三十五**。件名核查 ev30 零冲突（cinegate 族至 ev29 全占）。

## 前身窗现态核（开工第一步·防撞车）
- sess_681f5721（EV20 世系·R499–R512 十四刀）＝**idle**，updatedAt 06:50:11+0800≈R512 落库（06:49:50）后 21 秒＝产出已落库收班·非复活撞车。
- sess_a72f9787（EV19 名·R498–R510）＝开工时 **needs_attention·runtime_command_277 待批卡挂起**（非卸出＝按追加⑦照常推进·不代批·不打断）；**08:39 前后卡被放行复活自续其世系次面**（R510 沿留③控件名表·盘面 ev20h 探针/摘要 08:55 落盘未提交·其自会改号落库）＝与本窗主刀零交集·零触碰零卷入。其 tr-battle R510 前沿行修复笔 d376b3c0 已于 08:40 自行落库＝留盘 tr-battle/tr-render M 面已消化为已落库态。

## 证据 ID 与依赖
- 闭合：R512 沿留①段二（0x6f4d0e94..0x6f4d10a2）＝R511 沿留①全件闭合。
- 既档 join：e0328 R511/R512（extent 1091B/371·CBuffCyclone·段一 186 行·失配注记）＋R508（FUN_6f66a710 61B）＋R509（沿留④⑤）＋e0231（CBuff 族 vft 基）＋e0002（RTTI 全类表）＋e0169/e0213（0x6fbb81d4 族）＋e0250（FUN_6f038ae0）＋e0336（FUN_6f66a710）＋e0250e-cells-scan（fn=0x6f4d0fa0 既有分函）。
- 零桥取证：capstone＋PE 直读（Game.dll sha256 e04d1716…0c3a 探针 S0 门·War3.exe 487622df…e0f2 双核一致）；零 REA job（桥冷：驱动未运行）、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。

## 实现范围（纯取证零码·段二主刀）
- **段二 185 行 SEQ 钉值表全转录**（0x6f4d0e94..0x6f4d10a2·机器生成零手抄＝生成器只产数据行＋探针模板 Write 直写＝R512 事故纪律执行）：L 余体 92 行（0x6f4d0e94..0x6f4d0f9f）＋无缝打包邻体 FUN_6f4d0fa0 93 行（0x6f4d0fa0..0x6f4d10a2）。
- **真界勘正**＝FUN_6f4d0c60 真尾 ret @0x6f4d0f9f＝[0x6f4d0c60,0x6f4d0fa0) 832B/278 条＝R511/R512 所钉 1091B/371＝越尾读数吞邻体（历史节原文不回改·本节勘正＝R510 FUN_6f2bd430 勘正同族坑）；边界机器证明＝分支站 34/内部目标 26 全在走查边界/L↔M 控制流边 0/唯一外向目标＝邻体尾跳 jmp 0x6f5157e0/各内部目标独立解码失配 0。
- **伪站勘正**＝R511 站窗起点 0x6f4d1055＝call [eax+0x64] 的 disp8 0x64 当 FS 前缀的伪站＝线性走查无失配（真界 0x6f4d1053/0x6f4d1056）。
- **邻体谱**＝E8 恰 1（0x6f62d2bd∈FUN_6f62d290 65B/26 条双出口＝CBuffImpale vft 0x6fa37f5c slot208·ucomiss/lahf/test ah,0x44/jnp 惯式）＋.rdata 恰 2（CBuffCycloneTwo vft 0x6f9d06e4 slot208＋CBuffTornadoSpin vft 0x6fa08d40 slot208）＝站 0x6f4d1072 真宿主＝FUN_6f4d0fa0＝尾跳目标 FUN_6f5157e0＝CBuff 基类 vft 0x6f997388 slot208 缺省（197 槽全 slot208）＝slot208 族共有虚槽全闭。
- **census 分账**＝段二 34 站（27 静态＋7 虚·种 23）＝L 16＋M 18＝并段一 29 站即 R511 既档 63/37/13；数据＝名字串 0x6f9d0eb4 CBuffCycloneTwo::ShowBonusArt（imm32 站 3·slot196 取用体族）＋0x6fb7b868 .data 16B＋0x6fbb81d4 bss。
- 账目＝e0328.md 增补三十五节＋台账 R515 节＋tr-battle.md 前沿行 R515 置顶＋探针/摘要两新件＋本任务记录；EVIDENCE.md/TRACKS.md 索引 token 零触碰；crates/ 零触碰；他窗在途件零触碰零卷入（含 sess_a72f9787 复活窗 ev20h 两件）。

## 未决项（沿留移交 R516 起）
①FUN_6f4d0c60 own-body 段二就此闭合＝R511 沿留①全件闭合②CBuff 族 slot208 虚槽三体（CycloneTwo/TornadoSpin 共用体 0x6f4d0fa0/Impale 宿主 0x6f62d290/基类缺省 0x6f5157e0）own-body 深面＝按需③slot196 ShowBonusArt 取用体族（0x6f4b8100/0x6f511d80）＝按需④R509/R510 沿留余项承原样。

## 验证结果
探针 `evidence/parsers/probe_e0328_cinegate_ev30.py` **313 PASS / 0 FAIL**（S0＋E1 真界勘正 13＋E2 边界机器证明 21＋E3 伪站勘正 15＋E4 段二 185 行 SEQ＋E5 census 10＋E6 邻体谱/宿主/vt/jnp 真值表 30＋E7 数据引用 15＋J1 八断言五档既档 join）＝`--write` 双跑＋`--check` 复跑 EXIT=0＝摘要 sha256 `d8530292b37b06b5388cfb74241fa46902b559ba50afc15319d3f638d93c54f0`（1962B 纯 LF）＝自检红五笔均自身面（生成器段切下标 92/0x13F 两笔／E7 want 表槽址字符串与元组维数两笔／jnp 操作码 0x7a→0x7b＝机器读数为准钉值修正）。纯取证零 crates（cargo 门不适用）；**全量未跑（多窗口令）**。
