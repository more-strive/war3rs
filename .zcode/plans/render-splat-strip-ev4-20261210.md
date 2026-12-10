# SPLAT-STRIP-EV4 任务记录（2026-12-10，世界渲染线纯取证窗，台账=世界渲染 w44 第63轮）

## 目标

SPLAT-STRIP-W3（第62轮 `144e4bae`）沿留移交面清账＝EV3 §G 项 3/4/5/6＋W3 除数门真值表，五项一次铺满：

1. 宽度域写方定谳＝[rec+0x1c]（条带 quad 半宽基乘数）写站定位与语义（SLK 域 vs 常量）。
2. slot5 体尾段装配定谳＝除数门 afcc/afd9＋相位 afe1/afea＋v 清零 aff4/affc＋取负 b00c＋存 b023 逐比较真值表。
3. vt 槽体内部＝DEVICE_VT_OP_SPECTRUM 11 槽中 0x64/0x68/0x78/0x98 四体逐指令转录。
4. 待提交队列冲刷体＝[dev+0x52c] 缓存/53e0 脏标记＋延迟队列的冲刷触发体定位。
5. 噪声填充体＝FUN_6f87a410 每记录重填体逐指令（12B 容器重填语义）。

不在范围（原样沿留）＝EV3 §G 余项 1/2/7（回调 esi 实现体/resolver 16 宿主域/叶体 4+1 数值向量面）＋驱动宿主运行期接线。

## 号位

开工台账末节＝第62轮（SPLAT-STRIP-W3 已落库）；全库 grep 零第 63 轮认领 ⇒ 顺延认领 **第63轮**。开窗 HEAD=`cc6680ca`（E-0325 增补八）。任务书示号 SPLAT-STRIP-EV4 未被占用。

## 基准身份

War3.exe `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`／Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`，certutil 实跑一致（testdata/WarcraftIIIFrozenThrone/）。

## 证据 ID 与查库命中（零重复取证）

E-0313 全节（EV2/EV3 增补＋消费注记十七/十八/十九）＋e0313m §2.4/§2.6＋e0313n §1/§2（条带体界/callee 谱/25 站）＋e0313c（EV3 §1/§2/§4＋FHRES-EV §A Q1 噪声病态面已 emu＝本窗零新 emu 依据）＋e0313 行 25（Q2 native 表零 Width 入口）·69（记录布局 +0x1c=Width）·72（LightningData.slk 13 列 Width／CLightningInfo+0x24 Width）·286（置脏站谱三枚 a365/a389/a3a0）＋E-0254 事实A/B（CGxDevice ctor FUN_6f0e3ee0/FUN_6f0ea500 初始化宿主/组合链——本窗产出其勘正候选）＋E-0295（恒等行常量）＋E-0328 族（Storm 型化释放）＋FONT-W2（FUN_6f7712e0 float 截断在档）＋FHRES-EV Q3（BSS RNG 槽族）。

## 取证产出与哈希

- **探针** `evidence/parsers/probe_e0313q_splatstrip_ev4_static.py`（sha256 `b004516a3bb3ffc9d3d803e11f2e77613a3fadb2ccc042245cf2b40782273c01`，659 行，纯 LF）→ **108/108 PASS**（首跑 84/93，九处机械修正如实记录：宽度扫描条件误捕读站〔explore7 同条件 startswith("dword ptr [") 只捕写站〕／setter 首行断言错位／wrapper 派发字节序格式错＋35b0 派发在 137B 深处／pin 54bf 偏移±4／E9 第四触发站新发现〔0x6f0ef930∈FUN_6f0ef590 同体尾跳〕／6f0ef199 域锚改字节扫描／噪声 sqrt 域锚改调用普查／修正表实为 f64 {0.0, 2^32}〔(double)(unsigned) 惯用法，非负值修正〕——修正后 96/99，再修 wrapper jmp 形与 {0.0,2^32} 断言后 108/108）。**二跑写摘要后并勘正一处未验证表述（「b006 系 start.x 装填域」臆断→就地为改写读法：v≡start 出参缓冲 [esp+0x3c]，EV2 §B 分派协议对合），重出 108/108**。
- **摘要** `evidence/summaries/e0313q-splatstrip-ev4-static.txt`（77,613 B，纯 LF，双跑同哈希 `f2927562dd2e73a2996ae5c02a4898f93ddf53a98c399bd2673b11f723ab8279`）。
- **本窗唯一 REA job**（桥热：驱动 pid=35260、队列 0，447ms）：job `evidence/jobs/job-e0313q-splatstrip-ev4-bodies.json`→raw `evidence/raw/out-20261210152649-e0313q-splatstrip-ev4-bodies-v332.json`（sha256 `bc5c050de6fd27e91f65eb34369d007101543b96c6d43956fa457c76ed0ace2a`）；open_binary Game.dll＋batch_decompile 16 体（0x6f0e7030/5bc0/5c50/5840/eea50/eeea0/f17a0/f1b60/ea310/ef170/54f0/87a410/76d450/87a1f0/764610/aa30）全 ok 零 isError，evidence_id `ev_33e41603…`。

## 定谳范围（五面）

### ①宽度域 [rec+0x1c]＝SLK 域（EV3 §G 项6 闭合）

- 写站唯一＝0x6f87a3ad `movss [eax+0x1c], xmm0`∈创建装填体 FUN_6f87a1f0 [a1f0,a40d)，源＝栈参 [ebp+0x14]；闪电带 movss 写 [reg+0x1c] 恰 2＝{a3ad, b398}（解码 1982 指令无早停）。
- SLK 链：LightningData.slk Width 列→CLightningInfo row+0x24→FUN_6f764610 压栈站 0x6f764693/698（row 查找 0x6f76a310(0x6fbee030)/兜底 0x6f762860/row+0x54 有效门）→壳 FUN_6f76d450 站 0x6f76d477/47c（caller 恰 1＝0x6f7646a8）→创建体 [ebp+0x14]→a3ad。MoveLightning 零写站＝宽度创建期定死。
- FUN_6f87b390 [b390,b3ad) 29B＝记录级 Width setter（无置脏，对合 b1b0 带置脏）＝E8/E9/dword 三通道零引用**死站**。

### ②slot5 除数门真值表（W3 缺席登记面闭合；EV3 §A 勘正采纳）

装配段 [afc6,b04f) 全转录；门＝`ucomiss TexCoordScale,0.0f`→`lahf`→`test ah,0x44`→`jp`（popcount(ah&0x44) 偶则跳）。机械真值表四 outcome：有序>支/有序<支/无序支＝**保原值**，有序=支 ±0.0＝**替换 1.0f**。定谳 den=(TexCoordScale==±0.0f)?1.0f:TexCoordScale（NaN==0 为假⇒保 NaN）；相位=[esi+0x7c]÷den。v≡start 出参缓冲 [esp+0x3c] 就地改写（x 保留/y←−相位 b023/z←0 aff4/缓冲第 4 dword 清零 affc）。**EV3 §A「无序(NaN)保原值/其余替换 1.0f」对有序非零两支读反＝勘正采纳（W3 勘正候选②销案）**。

### ③设备 vt 槽体＝三表 resolve＋四槽八件（EV3 §G 项3 本窗四槽闭合）

- 类层级：CGxDevice（基，ctor 0x6f0e3f09 写 **0x6f95d738**）←CGxDeviceD3d（外层 0x6f0e85b0 分配 0x1EF8 B 池标签 `CGxDeviceD3d\CGxDeviceD3d.cpp`；内层 0x6f0e80c0 双站写 **0x6f95d87c**）←CGxDeviceOpenGL（外层 0x6f0e8900 分配 0xBFC B 池标签 `CGxDeviceOpenGL\CGxDeviceOpenGl.cpp`；内层 0x6f0e8630 写 **0x6f95d960**）。单例安装体 0x6f0e2f50 选择器 esi=1→D3d/0→GL/其余复用 [0x6fbc5420]。基类纯虚槽族 vt+0x04/0x24/0x30/0x34/0x38＝_purecall（0x6f771134→jmp [0x6f94e484]＝MSVCR120!_purecall）。
- 四槽：0x64＝0x6f0e7030 三表同体（[dev+0x228]=arg，29B）；0x68＝基 0x6f0e5bc0（[dev+0x5c]+=arg，ret 0x34）/D3d 0x6f0eea50（461B 绘制提交）/GL 0x6f0f17a0（301B 绘制提交）；0x78＝基 0x6f0e5c50（ret 1B）/D3d 0x6f0eeea0（E9 尾跳回基体）/GL 0x6f0f1b60（29B 扩展门 DAT_6fbc5df8→[0x6fbc5e00] 分派表）；0x98＝0x6f0e5840 三表同体（749B UV 区镜像+变更侦测→[dev+0x520]）。
- wrapper 字节钉：34b0 call [eax+0x98]／38d0 call [eax+0x64]／35b0（inc [0x6fbc543c]@35b6＋cmove 六参归零＋call [ebx+0x68]@0x6f0e362e，ret 0x2c）／3670（dec [0x6fbc543c]@3676＋尾跳 jmp [eax+0x78]@0x6f0e367e）＝EV3 双计数器字节级对合。

### ④冲刷链（EV3 §G 项4 闭合）

- 冲刷体 FUN_6f0e54f0 [54f0,557e) 142B 全转录＝通道缓存同步逆序排空（脏位门 [entry+0x10]∧12B 值≠committed [dev+0x538]→`call [vt+0x04]`@0x6f0e5544→committed 回写+清脏→尾站 [dev+0x28]=0）。设备域字段表：值队列 {+4 cap,+8 count,+c array}（20B 条目）/+0x18 代际戳/+0x24..2c 通道队列/+0x52c 缓存表/+0x538 committed 表。入队侧 6530/53e0 layout re-pin（代际门 [ebx+0xc] vs [dev+0x18]）。
- 触发站全谱＝E8 恰 2（0x6f0eaa17∈FUN_6f0ea500 设备初始化尾／0x6f0ef8d1∈FUN_6f0ef590 D3d 帧体）＋E9 恰 2（0x6f0eaa50∈FUN_6f0eaa30 每帧绘制组装末站尾跳／0x6f0ef930∈FUN_6f0ef590 同体体尾尾跳）。
- apply 站 vt+0x04 双后端：GL FUN_6f0ea310（ch0 glPolygonOffset(f×−16,−1)+0x8037 门/ch1 AMBIENT_AND_DIFFUSE/ch2 EMISSION/ch3 TEXTURE_2D，ARGB÷255）；D3d FUN_6f0ef170（ch0 SLOPESCALEDEPTHBIAS trunc/ch1+2 合并 SetMaterial 0x44B＋清缓存双槽/ch3 0x8f/ch4 纹理级）。

### ⑤噪声填充体（EV3 §G 项5 闭合）

FUN_6f87a410 [a410,a6bd) 685B 全转录＝每记录折线点列重填：端点 A/B→len=sqrt（f64 域）→n=FUN_6f7712e0 截断→**n→(double)=无符号惯用法**（shr ecx,0x1f 逻辑移@0x6f87a4ad＋addsd [ecx*8+0x6f9517c0]@0x6f87a4b5/0x6f87a60e＝修正表 {0.0@+0, 2^32@+8}）→resize n+1（FUN_6f0d3620）→点0←A/点n←B→内点 lerp i×inv（f64 乘→f32）＋FUN_6f199400（**ecx=0x6fbf16a0＝闪电域 BSS RNG 状态体新锚**）三轴抖动（u&0x7fffff|0x3f800000∈[1,2)＋[0x6f95ad98]=2.0f 定 2−x|x−2 ⇒ (−1,1) 对称）×amp=NoiseScale×len。调用普查：sqrt/trunc 恰 1、RNG 恰 3、resize 恰 1。病态输入面＝FHRES-EV §A 已 emu（零新 emu）。

## 验证结果（定向；全量未跑〔多窗口令 2026-12-05〕）

纯取证零码：探针自检 108/108（--write 双跑逐字节同哈希 `f2927562…b279`）；零 crates/ 触碰、零 emu 台、零 War3.exe 启动/attach、零运行期探针、零视觉判读；触及件行尾守恒（e0313.md 纯 LF 1521→1573 行、台账纯 CRLF 1537→1545 行、tr-render.md 纯 LF 13 行守恒〔checkout 物化 CRLF 已按行尾守卫配方还原〕、探针/摘要/任务记录纯 LF）。

## 勘正候选登记（归归属窗，零字节改动）

1. E-0254 组合链第五件「FUN_6f0e54f0」实为 E9 尾跳（非 call）＋冲刷触发面新录四站。
2. Ghidra 伪码 `[-(i>>31)]` 显示形 vs 字节 `shr 0x1f` 逻辑移正向索引＝修正表读法以字节为准（raw 伪码在档）。

## 未决项（沿留移交）

1. 基 vt 纯虚槽族之外基类槽业务命名（GL 面 E-0254 设备带域）。
2. slot 0x68 wrapper 35b0(ret 0x2c)→5bc0(ret 0x34) 栈参通路逐字节。
3. FUN_6f87b390 Width setter 死站成因（未接线 API 残留 vs 表间接）。
4. dev+0x18 代际戳递增方与值队列 [dev+0x04] 消费方。
5. EV3 §G 余项 1/2/7＋驱动宿主运行期接线（wf vt 槽 12 op0x14 面归驱动窗）。

## 契约增量（下一写码窗入口，e0313.md 增补 §G 表）

E13m 宽度域 SLK 注记／E13n 除数门真值表落码／E13o vt 槽目标体表注记／E13p 冲刷链登记面注记／E13q 噪声填充方注记。

## 文件域与零触碰声明

本窗文件＝`docs/evidence/e0313.md`（认领块续＋增补节）＋`evidence/parsers/probe_e0313q_splatstrip_ev4_static.py`＋`evidence/summaries/e0313q-splatstrip-ev4-static.txt`＋`evidence/raw/out-20261210152649-e0313q-splatstrip-ev4-bodies-v332.json`＋`evidence/jobs/job-e0313q-splatstrip-ev4-bodies.json`＋`.zcode/plans/worldrender-parity-ledger.md`（本节）＋`docs/tracks/tr-render.md`（前沿行）＋本任务记录；探索脚本与 job 源件留 `.local/render-splat-strip-ev4/`（不入仓）。零 crates/、零 dist/、零 .local 入仓面、零 menu_resolution_*、零 e0325/e0323/e0279 系（他窗在途）、零 menuflow（menu-lobby-textx 外部窗）、零 camstate（CAM-W）、零 font（FONT-EV3）、零 PKG-W14 读数链、零两份 loadchain-accept 任务记录、零 EVIDENCE.md/TRACKS.md 共享索引（增补 token 归收班窗，R168/R174/R59 先例）。
