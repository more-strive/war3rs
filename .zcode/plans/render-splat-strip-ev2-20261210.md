# SPLAT-STRIP-EV2 世界渲染线纯取证窗（2026-12-10，台账 w44 第 59 轮）

## 目标

SPLAT-STRIP-W（第 58 轮，`41e1bec4`）七项缺席登记面按可静态性排序清账（任务书六项定谳范围）：①门极性与分支迷宫定谳（0x6f87aa4a..ab96 段逐指令转录）／②顶点数学叶体 FUN_6f1aa530/6f1ab2d0 dump＋转录（查库确认无在库体后投 REA job）／③z 写回站定谳／④恒等矩阵 48B 值定谳（0x6fbf16b8..171c）／⑤GL 提交面汇合点静态面（E-0254 对合不越证）／⑥回调 resolver 变换业务可静态面。缺席⑤（sqrt 精度）与⑦（站间 mov 角色）不在范围＝沿留维持。

## 号位

世界渲染台账 w44 第 59 轮（开工实读台账末节＝第 58 轮 SPLAT-STRIP-W，未被落号，本窗顺延认领）。e0313 域标号 SPLAT-STRIP-EV2 未被占用。

## 证据 ID 与依赖（查库命中即引）

- E-0313：增补（FHRES-EV）§B／增补（FHSTRIP-EV）§B＋消费注记十七＋摘要 `evidence/summaries/e0313m-fhres-ev-static.txt`（§2.4 分派结构钉／§2.6 门值站表）与 `evidence/summaries/e0313n-fhstrip-ev-static.txt`（§2 体界/谱/一跳分类）。
- E-0295 事实⑭/㉑：0x6f95ac20={1,0,0,0} 恒等行常量＋四站恒等实参身份。
- E-0254 行 166：设备带 GL_MODELVIEW 链（槽 20/21 写站→ctx+0xbe0 脏旗→FUN_6f0ead80→FUN_6f0f0f30）。
- E-0265（FUN_6f1aa530 公式 out[i]=m[i]x+m[i+3]y+m[i+6]z+m[i+9]）／E-0235（FUN_6f1ab2d0 平移列）／E-0302（M←T(−P)·M）／E-0304 事实⑪（矩阵×点调用形）／E-0300 增补十七（BSS 三态裁定先例）。
- 语义空洞＝②体级：查库确认两体只有引用面公式、无体级转录（e0313n 仅体界+大小+callees=0）→ 投 REA job。

## REA job（本窗唯一；共享 spool 纪律）

`D:/tools/rea-snapshots/rea-job.mjs`，桥热队列空（`--status` pid=35260）；首项 open_binary(Game.dll)＋batch_decompile/procedure_assembly×2/procedure_info×2/procedure_callees×2 一次铺满。原始输出登记 `evidence/raw/out-20261210123147-vtxleaf-pvpk.json`（sha256 `9a8f6130cc9cc25050d03467a589b7d11e8d53dd5dfadd2de75ec54baaa180e1`）；evidence_id＝ev_3a23c002…（asm A）/ev_cad0beeb…（asm B）/ev_5c47e497…（info A）/ev_541b65dc…（info B）/ev_21908145…（callees A）/ev_94272fb4…（callees B）/ev_0bbb4fa3…（伪码双件）。

## 探针读数与哈希

- 探针 `evidence/parsers/probe_e0313o_splatstrip_ev2_static.py`（sha256 `1f31dc40585a037f0bd1881c39e787bc045e94d42718f691a715f2158ad0ed38`）**52/52 全 PASS**。
- 摘要 `evidence/summaries/e0313o-splatstrip-ev2-static.txt`（16,662 B）**双跑同哈希 `40a0126a86abfb61291136930ed396154d1751ec7648253543d784d4fff54ace`**。
- 基准哈希动前核对：War3.exe `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`／Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a` certutil 实跑一致。

## 定谳范围与结果（六项）

1. **①门极性与分支迷宫**＝六槽惰性恒等填充门序：门旗 [0x6fbf16e8] 读站恰 1（0x6f87aa49）＋六回写站（e0313m「七读站」读法勘正）；bit0..bit5＝六槽已填位图（「bit0＝门位」勘正候选）；极性＝位 1 已填跳过／位 0 从 .rdata [0x6f95ac20]={1,0,0,0} movups×3 填 48B＋or 置位回写；六槽 16b8/16ec/171c/174c/177c/17ac 各恒等 3×4；段内零 and 清位站＝填一次永跳。
2. **②顶点数学叶体**：FUN_6f1aa530(ECX=out,EDX=v,[esp+4]=m)＝out[i]=Σ_j m[j·3+i]·v[j]+m[9+i]，EAX=out 返回，RET 4（e0265 公式逐项对合）；FUN_6f1ab2d0(ECX=M,[esp+4]=v)＝M[9+i]+=Σ_j M[j·3+i]·v[j]＝平移列累加＝T(v)·M 增量式（e0235/e0302 对合）；体界 158B/150B＝在档谱对合；callees 空表 REA＋零桥双证。
3. **③z 写回站**＝恰两条 0x6f87aa33 [edi+8]／0x6f87aa3f [edi+0x14]，源＝出参缓冲 z 槽（装填站 0x6f87a9fc/aa03 对偶）——**e0313m §2.4 漏登＝勘正候选；SPLAT-STRIP-W「z 不动」建模系依据两 movq 钉不完整转录**；分派协议＝resolver 契约变换两 3D 端点全 6 浮点含 z。
4. **④恒等基区值**＝六槽各恒等 3×4 行主 12 f32；物理形态＝.data 未初始化尾 BSS 零页（文件映射尾 0x6fbb8000）；全镜像值站 18 站全条带体私有闭包（ARG_177C 站表 3 站新录）；C7 05 区内写站零命中；写方＝迷宫填充器自身——E-0295「恒等行常量」字节级承重，缺席面闭合。
5. **⑤GL 汇合点**＝条带体恒等装卸→设备带基 A/B 槽（vt+0x50/0x54 派发）→ctx+0xbe0=1 脏旗→FUN_6f0ead80 重合成→FUN_6f0f0f30 GL_MODELVIEW（E-0254 行 166 对合）；负结论带界维持不越证。
6. **⑥resolver 柄壳族**：FUN_6f76f5a0 24B 纯转发柄壳（ecx=索引, edx=callback, 栈=ctx→FUN_6f87b200；caller 全谱 16 站十域）；sister FUN_6f76f580 28B；setter 域谱三件谱外新成员＝FUN_6f87b1d0（[rec+0x38] 记录级 setter）/FUN_6f87b1e0（[rec+0x38] 索引级 setter）/b1b0 域偏移补钉（[rec+0x18] AvgSegLen＋置脏）。越证面（回调 esi 目标实现体）沿留不猜。

## 未决项

见 e0313.md 增补（SPLAT-STRIP-EV2）§G 七项：sqrt 精度路径／站间 mov 逐站命名／状态带 op 语义／回调 esi 目标实现体／resolver 16 宿主业务域／[rec+0x38] 域名／[0x6fbf16b0] 清零站角色＋恒等基槽消费序映射。

## 实现范围

零 crates/ 触碰（纯取证窗）；零 emu 台；零新 E-ID（增补挂 E-0313）；共享索引 EVIDENCE.md/TRACKS.md 不在文件域＝增补 token 归收班/归属窗。

## 验证结果

- 探针 52/52（自检全绿）→摘要 --write 双跑同哈希（见上）。
- evidence_index_format：EVIDENCE.md 本窗零改动（跑回归确认绿）。
- 行尾守恒：e0313.md 纯 LF（1440 行）／台账纯 CRLF（append 节 CRLF）／tr-render 纯 LF（前沿行替换）／探针与摘要 LF。
- 全量未跑（多窗口令 2026-12-05）。

## 文件域

`docs/evidence/e0313.md`（增补节＋认领块续）／`evidence/parsers/probe_e0313o_splatstrip_ev2_static.py`／`evidence/summaries/e0313o-splatstrip-ev2-static.txt`／`evidence/raw/out-20261210123147-vtxleaf-pvpk.json`／`.zcode/plans/worldrender-parity-ledger.md`（第 59 轮节）／`docs/tracks/tr-render.md`（前沿行）／本任务记录；`.local/splat-strip-ev2/`（job 文件与提取脚本，不提交）。他窗在途件（world_sim_sub 系／tick_exec 系／e0325/e0231 系等）零触碰零卷入。
