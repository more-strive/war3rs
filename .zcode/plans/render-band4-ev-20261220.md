# RENDER-BAND4-EV 任务记录（render 台账 R268·2026-12-20）

## 目标

R266 节沿留移交③兑现＝次体候选带四件 own-body 体级逐句：0x6f165800（R266 仅 head8 识别级在档）＋0x6f165b70／0x6f165bb0／0x6f165c40（R263 TWINPAIR pack_band extent 级在档＋R266 槽窗引用级）。纯取证零码。

## 证据 ID 与资源/REA 依赖

- 主档：E-0291（docs/evidence/e0291.md）＝本窗增补「取证注记五十三」。
- join 基准（引用即闭零重证）：R266 注记五十二 V7A0-EV（45527e388＝0x6f1657a0 own-body 81B/31 条＋post cc15＋next head8 识别级＋槽窗 16 槽）＋R263 注记四十七 TWINPAIR-EV（5c4ffdbb9＝pack_band 17 体 extent 钉）＋R265 注记五十 V717-EV（WS2_32 序号槽谱先例）。
- 零新 REA job：全程零桥 capstone＋PE 直读（evidence/parsers/probe_e0324_doodad_audio_static 装载原语＋probe_render_v7a0_ev.py/probe_render_twinpair_ev.py 在档探针 ast 提取 join 常量）。
- 目标二进制：Game.dll sha256 e04d1716…0c3a 动前实跑一致（探针每次运行内断言）。
- 辅助机读：本机 SysWOW64 ws2_32.dll 静态导出表序号名解析（辅助定性·R265 先例）＝#19 send／#111 WSAGetLastError；#1/#3/#6/#17 与 R265 既钉逐点恒等 join。

## 实现范围（落档不落码）

- 主面①＝0x6f165800 own-body 全 SEQ：[0x6f165800,0x6f1658ae) 174B/77 条 ret8_cc sha 9cfc2ef9…d0470＝thiscall 双参＝临界区保护 send 面（EnterCS([esi+0x44])→[esi+4]==-1 哨兵快速退→[esi+0x70] 非负计数门→WS2_32!#19 send 4 栈参→WSAEWOULDBLOCK 0x2733 完成路径／vt [eax+0x24] 错误路径→部分发送前进→call 0x6f162d00→尾门→vt [edx+0x3c] 完成通知臂→LeaveCS→ret 8）＝机械解·虚槽语义不猜。
- 主面②＝IAT 五槽（Enter/LeaveCS＋send＋WSAGetLastError）＋委托靶 0x6f162d00 extent PIN（361B/127 条 ret8_cc·登记不展开）。
- 主面③＝stub 三件 own-body：b70/bb0 各 3B/1 条 ret4（同 sha e598d0c3…）＋c40 5B/2 条 {xor eax,eax；ret 4}（sha 5fed5afb…）＝R263 pack_band 逐件 live join＋边界 cc 链逐位复验。
- 主面④＝census 四件：800＝E8 恰 2 站（宿主候选启发式非定谳）＋dw 3 槽 .rdata（步进恒 0x48·5 槽行三表全等）；stub 三件＝E8/E9 全零＋dw 各 2 槽（新表组 0x6f9637b4/b8/bc＋R266 槽窗既钉 0x6f9637f4/f8/fc）＝双表间接通道＝运行期未证（他机沿留）。

## 未决项（沿留移交 R269 起）

①.rdata 函数指针表形域窗（三表 5 槽行×3＋stub 双表组并入 R265/R266 ①清单·另刀）②0x6f162d00 own-body 逐句（extent 本窗已钉）③次体候选 0x6f1658b0（head8 已钉·登记不展开）④E8 两站宿主域窗（0x6f15ab55/0x6f15afec·候选启发式）⑤R266 清单①②④＋R265 清单③④⑤承原样。

## 验证结果（实际输出）

- 探针 evidence/parsers/probe_render_band4_ev.py：`171/171 SELF-CHECK ALL PASS`；`--write` 双跑＋`--check` 复跑同哈希 sha256 c0e990c2a51b34bcd5dadbf8348e026b680c97aad03e296caf989a0f7a768a77；摘要 evidence/summaries/render-band4-ev.txt 4215B 纯 LF；探针 sha256 915b4e0908fa7bd85b50d6d066534a10297121d24511f5436b88403b88b2f9cf（33870B）。
- builder 侧生成期红八笔（站窗三引号闭合/ff15 槽址小端序/dw 站址节映射/callee insns 形参/prev tail3 读位/after 行偏移基点/decode 字节条数义/stride 槽址槽值）全检查侧修正＝机器读数零改动。
- evidence_index_format（cargo test --workspace --test evidence_index_format）：EVIDENCE.md blob 回灌工作树后实跑＝**6 passed 0 failed exit 0**；跑前跑后 EVIDENCE.md sha256 对拍 IDENTICAL（ef0b7787…c8be1）。
- 全量未跑（多窗口令）——本刀纯取证零 crates 触及，验证口径＝定向探针自检＋索引回归。

## 对账与基点

调度基点 HEAD==origin/main==45527e388；班中前移两笔 {19eae0e08（BATTLE-KNIFEPACK-EV R611）→c12a7ecb4（BATTLE-IDXWRAP-EV R610）}＝全 battle 域与本面异档异行零交集＝共享档 blob 自 c12a7ecb4 现读重建·显式 --base〔形态⑰⑱〕。R267＝调度预分配姊妹窗 RENDER-O540-EV 在产（0x6f160540 own-body·另注记节）＝零触碰。件名甄别＝精确件名零占用（band4 子串旧族 q2band4＝R23x q2 带窗件名，不同件）。盘面他窗在途件零触碰零卷入；crates 零触碰。

## 本窗文件面

docs/evidence/e0291.md（注记五十三·BLOBFILE）＋.zcode/plans/worldrender-parity-ledger.md（第268轮节·BLOBFILE）＋docs/tracks/tr-render.md（前沿 R268 置顶·动态锚 1:1 前插）＋docs/EVIDENCE.md（E-0291 行增补列尾 token「；BAND4（R268）」·格 131→143〔脚本实测〕·CR 守恒 397·恰一行差）＋evidence/parsers/probe_render_band4_ev.py＋evidence/summaries/render-band4-ev.txt（两新件·PATH=blobfile 等号形）＋本任务记录（工作树形）。工作件留 .local/render-band4-ev-r268/ 不入仓。
