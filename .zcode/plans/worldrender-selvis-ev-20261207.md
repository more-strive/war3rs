# SELVIS-EV 任务记录（2026-12-07）：E-0264 选圈槽显隐/析构/刷新输入取证

世界渲染台账 w44 第㉙轮。纯取证窗：零 REA job、零 War3.exe 启动/attach、零运行期探针、零 crates/ 触碰、零新 E-ID。

## 目标

裁决 SELPOOL-W 遗留 U-SP1（FUN_6f76f910→FUN_6f73ddc0 槽侧位义与显隐极性 vs ShowImage native）与 U-SP2（FUN_6f67a100 三柄「释放 vs 重建」冲突），补齐 U-SP3（vt+0x188 门读体）与 U-SP4（FUN_6f637730 [esi+0x4c] 门命名及可走旗/位置来源）的静态可定位输入；交付隐藏再显示/释放后复用/无效槽三验收向量，给后续写码窗明确的槽状态契约。

## 开工核对

- `testdata/WarcraftIIIFrozenThrone/War3.exe` sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`、
  `Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（certutil 实跑，与档基线一致）。
- 查库先行命中：e0264.md 面①（t1/t3–t8）＋增补节（UPRES-EV）⑤＋增补二 Q1/Q3＋增补三（SPLAT-EV）A/B/C/D＋消费注记三/五/六（U-SP1..6 清单）；e0300.md 增补（SPLAT-EV）A 节（0xa0 建站契约/槽字段表）；e0313.md Q4（ShowImage 0x6f1f7e00 表行）；e0328.md（FUN_6f272c50 本地选表 [sel+0x1e8]）；e0177.md（FUN_6f1c3330 槽数组）；E-0213/E-0231（FUN_6f30e9a0 极性注释）；e0264b/c、splat-ev 摘要与探针族（S8/S11/S12 位义钉）。raw 回读 job e（`out-20261117090503-e0264-e-slots-bodies-cofu.json`：FUN_6f637360/FUN_6f67a100/FUN_6f73ca20 全文）＋job f（`out-20261117090822-e0264-f-overlay-band-afgb.json`：FUN_6f76d5f0/FUN_6f6376f0/FUN_6f76f510/FUN_6f76f910/FUN_6f76f5f0 全文）——命中即引零重复取证。
- FUN_6f73ddc0 本体、0x6f1f7e00 本体、vt+0x188 槽字节、+0x4c 门普查＝byte 级空洞→**全走零桥通道**（capstone 5.0.7＋PE 直读，DELTA_TEXT=0x6F000C00；本班零 REA job）。发现脚本三轮在 `.local/selvis-ev-20261207/`（discover_selvis.py／discover2_selvis.py＋逐段命令行），正式探针入仓。

## 取证结果（详情＝e0264.md 增补四（SELVIS-EV）A–G 节；摘要 `evidence/summaries/e0264d-selvis-static.txt`）

- **U-SP1 定谳**：FUN_6f76f910＝按旗显隐设体（ECX=柄、EDX=旗，spill→FUN_6f73ddc0(ctx,柄,旗) ret 8）；FUN_6f73ddc0＝`cmp 旗,0`：≠0→`or [slot+4],2`（bit1 置）、==0→`and ~2`（bit1 清），零其他位零脏位。ShowImage native＝`ecx=柄+cmp -1 守卫+edx=flag` 尾跳 6f76f910——极性与 bit1 同构。生命周期取消支＝xor edx（隐藏）；重检支＝`lea edx,[ebx+1]`（**显示**——「再上色+隐藏」旧读＝Ghidra 折叠伪影）。
- **U-SP2 定谳**：FUN_6f67a100＝三圈重定标非释放（+0x44/+0x48 用 vt+0x1c4 尺度 {s,s}；+0x278 用 `AllyOffset×ScaleFactor+尺度`；各 `FUN_6f76f5f0(ecx=柄, edx=&{w,h})` 重建）；重建链 Dotted=bit8 现值（FUN_6f72d160 读站——SPLAT-EV C 节「bit8 无读者」翻案候选）；圈槽释放站＝**基类析构 FUN_6f637140**（+0x44/+0x48≠-1→FUN_6f76eff0→FUN_6f736750 remove）；CUnit ctor FUN_6f643580＝基类带初始化（+0x44/-1、+0x48/-1、+0x4c/0、+0x50/0，vt 0x6fa4a118→0x6fa4a704 换装）。
- **U-SP3 定谳**：vt+0x188＝FUN_6f66e9c0＝FUN_6f1c3330([0x6fbe4238], 本机槽)→[记录+0x34]→FUN_6f272c50(+0x1e8 尾跳 FUN_6f272bc0)＝'glab'+非隐藏+链表成员判定；重检支＝在表零动作/未命中再上色＋显示；FF/2 0x188 间接调用恰 4 站。
- **U-SP4 定谳**：真 vt+0xe0＝FUN_6f666ce0（t1 槽位错位勘误：0x6f650050 实占 +0xe4）——可走旗＝`(unit+0x280>>1)&1`、位置＝unit+0x284..28c 12B 直拷；unit+0x4c＝**脉冲恒高接管旗**（ctor 零、FUN_6f67a2e0 脉冲臂/FUN_6f6740d0 置 1、FUN_6f637730/FUN_6f680050 读门；清零站归属沿留）；驱动 FUN_6f6740d0＝FUN_6f637360 唯一 caller＋闪选旗 `[unit+0x280]&=~0x100` 清站。
- **勘误候选**（增补四 E 节汇总）：t1 槽位错位／t6 析构释放→重定标／增补三 B FUN_6f66ea60 宿主错位／SPLAT-EV C 节 bit8 无读者翻案／消费注记六「再上色+隐藏」→显示／跨域 FUN_6f30e9a0 +0x610 极性张力（归 E-0213/E-0231 归属窗）。
- **三验收向量**（增补四 F 节）：V1 隐藏→再显示（取消清 bit1 保柄；再选 membership==0 臂复位 bit1）；V2 释放→复用（基类析构 FUN_6f637140 两柄 remove；产品 release 对齐）；V3 无效槽（native cmp -1 守卫；内部重检支无守卫＝建圈败后续 OOB 边界面，产品不镜像）。

## 取证件

- 探针＝`evidence/parsers/probe_e0264d_selvis_static.py` sha256 `9449b72b34623b4e6de5809a70856001d510b3990f3051d0c549c8f70bb3ec59`（46/46 全 PASS，双跑同 PASS 计数）。
- 摘要＝`evidence/summaries/e0264d-selvis-static.txt` sha256 `7a11f60a5642fa505b60ae3fea600f0595a4d37a82d73f91b1df01914195d501`（--write 后 --check 逐字节一致 OK）。
- 零新 raw／零新 job（全部 byte 级事实零桥自取＋既有 raw 回读）。

## 过程披露

- 探针三轮自纠：`ret ` 尾随空格致 startswith 判定、a100 载入站计数 2→3、FUN_6f76f5f0 头索引 5/6→8/9、[reg+0x4c] **disp8 编形**（disp32 直写字节扫描恒 0——普查改序言锚定指令级 334/49 站实数）、and 站 modrm=A7（/4 组）、mov imm disp8 形 c7474c…（7 字节）、jne＝0F85（非 0F84）、p620 窗口 16→32 字节。
- FUN_6f30e9a0 极性张力：相机门字节≠0 取支成立 vs 生命周期/驱动 ==0 支——跨域登记不裁决（归属窗 E-0213/E-0231）。

## 登记面

`docs/evidence/e0264.md` 文末「增补四（SELVIS-EV）」（工作树直列纯增量 50 行；HEAD 干净基）＋`docs/EVIDENCE.md` E-0264 行增补 token（BLOBFILE 自提交时 HEAD 实测——中途他窗 TIMER-ELAPSED-W 三笔推进 b1d8d5de→9f8372b0→a75e017a→66890236，逐次重核基点重构造；构造处 roundtrip EXACT 断言：blob==head 前缀＋token＋head 后缀逐字节全等，EVIDENCE +85B／TRACKS +534B）＋`docs/TRACKS.md` TR-RENDER 行㉙ 段＋台账末节索引 ㉙ 前置（BLOBFILE）＋台账 ㉙ 节（工作树直列）＋本任务记录。在途他窗零触碰（terrain_cliff_*／tick_exec 族／portrait.rs／e0231.md／e0313.md／battle-parity-ledger.md 等均他窗在途）。

## 验证

- 探针双跑：PASS=46 FAIL=0 两轮同数；--check OK。
- evidence_index_format：隔离树（基点随他窗推进重搭两次 66890236→b13c2ca1；终跑＝b13c2ca1 archive＋本窗四 blob 叠置〔6274cc09 未触四路径＝blob 仍精确〕、独立 CARGO_TARGET_DIR、testdata Junction）**5/5 EXIT=0**（行序/表结构/开发增补上限/标题状态日期/链接五测全过）。
- 直列转 BLOBFILE 记录：e0264.md/台账首版工作树直列被 EOL 守卫拒（worktree=CRLF 检出形＋本窗 LF 追加＝混合行尾）→四份全改 PATH=BLOBFILE（HEAD 纯 LF＋纯 LF 增量节，roundtrip EXACT：EVIDENCE +85B/TRACKS +534B/e0264 +13431B/台账 +3685B）。
- 本窗零码——无 cargo 门；**全量未跑（多窗口令 2026-12-05）**。

## 收班回填（提交后动作）

- **提交号**＝`ae4f52cff77d`（files changed=7 回读核对＝4 BLOBFILE＋3 直列新档/直列；committed==blob 四份逐字节全等核过；SKIP-WORKTREE-SYNC 两条＝CRLF 检出形盘面不回写）。
- **卷入事故与修复**＝`ae4f52cf` 的 EVIDENCE/TRACKS 两 BLOB 基点取 `b13c2ca1`，而提交父 `6274cc09` 之前隔着 `2c384c6b`（TRIGCLEAR-W）对 EVIDENCE（E-0245 行双 token）与 TRACKS（TR-BATTLE R132 段）的落库——首提交把该两处回退（show --stat 回读抓到 4+/4- 与 6+/6- 异常行数）。修复＝`f03f9ccce88a`（files changed=2）：自 `6274cc09` 版重放本窗两增量，终核＝本窗增量在档且他窗内容保留六判据全 PASS。**教训**：BLOBFILE 基点核对不能只查「提交父未触本路径」，必须查「blob 构造基点与提交父之间全链未触本路径」（本次 2c384c6b 恰在中间）；后续窗构造 blob 一律以 `git rev-parse HEAD` 实时取基并在 commit 前重跑构造脚本。
- 复现记录＝`.local/selvis-ev-20261207/`（四 blob＋两修复 blob＋build_blobs.py＋commit-msg/commit-msg-fix＋发现脚本＋八件反编译体摘录）。
- 提交后 `git status` 四路径回写态：e0264.md/台账 worktree 为 CRLF 混合形（SKIP-WORKTREE-SYNC 不回写），autocrlf 归一后与 HEAD 一致＝后续窗检出即得。
