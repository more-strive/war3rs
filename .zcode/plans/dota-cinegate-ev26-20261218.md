# DOTA-CINEGATE-EV26 任务记录（2026-12-18·续棒第六刀）

## 目标
续棒令取 R506 沿留①②拼刀＝FUN_6f7e3710＋FUN_6f66a710 两小体。fetch 后台账末节现读 **R507**（他窗 EV20 续棒五已落库＝R505 沿留①拆段一 FUN_6f2bd430·增补二十九被占）＝取 **R508**·增补**三十**。两形查库＋extent-bracket 复核＝两体 extent 仍零既钉（真洞成立·R507 未触及）；件名核查 ev26 零冲突。

## 证据 ID 与依赖
- 闭合：R506 沿留①②（本窗 R506 刀移交）→R508。
- 既档 join：e0211（**「注册器 0x6f7e3710＝签名返回型解析壳」＋类型映射 B→8/C→3/H→7/I→4/R→5/S→6/V→0＋坏签名串＋FUN_6f7e2d20 四既档**·job-a 伪码源·本刀字节级坐实）、e0213（JASS native 注册原语＋FUN_6f1e9a50/FUN_6f6f5d00 注册带）、e0328（R504 站 0x6f1ebbf8·R506 FUN_6f3aeeb0·E-0169 cookie 0x6f771125）、e0336（FUN_6f64c650 swim 同步＋FUN_6f66a710 查体语义）、e0333（FUN_6f3b5ca0）。
- 零桥取证：capstone＋PE 直读（Game.dll sha256 e04d1716…0c3a 探针 S0 门）；零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。

## 实现范围（纯取证零码）
- **FUN_6f7e3710**＝[0x6f7e3710,0x6f7e3882) **370B**（首 ret 假界勘正＝侦察 151B 止于跳表 jmp→真界含 7 类型臂＋非法签名臂＋共享 cookie 尾·尾后 mov edi,edi 热补丁垫接跳表）＝**JASS native 签名解析注册器**（e0211 伪码字节级坐实）：FUN_6f7e2d20 节点原语→签名参数带扫（'V' 除外计数→[node+0x20]·'H..;' 跳过环·'\0' 早尽→非法臂 FUN_6f1205d4 格式化**串实读 "function '%s' has bad signature"**）→')' 后返回类型字符 -0x42 界 0x14→**21 字节映射表 0x6f7e38a4 实读→8 项跳表 0x6f7e3884 实读**→7 类型臂（各臂写 [node+0x38] 类型码）＋default（不写）＝**字符→类型码机器组合复验 B→8/C→3/H→7/I→4/R→5/S→6/V→0＝e0211 伪码映射逐字符机械坐实**。
- **FUN_6f66a710**＝[0x6f66a710,0x6f66a74d) **61B**（首 ret 假界勘正＝侦察 51B→真 61B·续体 mov eax,1）＝标签表线性扫查体（e0336 既档语义字节级坐实）：[ecx+0x2d8]=标签计数/[ecx+0x2e0]=标签 dword 数组线性比对→命中 1/未命中 0。
- caller 谱＝FUN_6f7e3710 **E8 恰 2582 站**三带（0x6f1e JASS 主注册带 0x14 步进注册序/FUN_6f6f5d00 VM 名注册带/0x6f89）·E9/imm32 恰 0（R504 站 0x6f1ebbf8＝imm32 形非 E8 站址）；FUN_6f66a710 E8 恰 5 宿主归容（FUN_6f3aeeb0/FUN_6f3b5ca0/FUN_6f4d0c60 新钉/0x6f4d1072 回扫未达沿留/FUN_6f64c650 域 e0336 既档）。
- 账目＝e0328.md 增补三十节＋台账 R508 节＋tr-battle.md 前沿行 R508 置顶＋探针/摘要两新件＋本任务记录；EVIDENCE.md/TRACKS.md 索引 token 零触碰；crates/ 零触碰；他窗在途件零触碰零卷入。

## 未决项（沿留移交 R509 起）
①FUN_6f7e2d20 own-body（节点原语·e0211 既档伪码）＝按需②FUN_6f7e3710 七类型臂的注册下游（臂写 [node+0x38] 类型码后由 FUN_6f7e2d20 消费）＝归 e0211 域窗按需③FUN_6f66a710 宿主 0x6f4d1072 回扫未达（8KB 窗）＝按需④FUN_6f4d0c60 own-body（新钉宿主）＝按需⑤R507 沿留余项承原样。

## 验证结果
探针 `evidence/parsers/probe_e0328_cinegate_ev26.py` **105 PASS / 0 FAIL**（S0＋E1 extent/假界勘正/解析段 SEQ 40/非法臂/跳表 8 项实读/字节映射 21B 实读/臂存储站 SEQ 10/**字符→类型码机器组合复验**＋E2 extent/假界勘正/SEQ 16/尾 cc＋E4 caller 三通道/宿主回扫＋J1 十断言七档既档 join）＝`--write` 双跑＋`--check` 复跑 EXIT=0＝摘要 sha256 `f616d6ef179f987816d934c5afb07246adaa40d48d84dc414b6bf6d5408c1a6d`（2349B 纯 LF）＝自检红六笔均自身面（臂存储站写在臂头而实站为臂头+1〔pop edi 先行〕六站＋组合复验同源错改「跳表靶后首条存储站」查法＝机器读数为准钉值修正）。纯取证零 crates（cargo 门不适用）；**全量未跑（多窗口令）**。
