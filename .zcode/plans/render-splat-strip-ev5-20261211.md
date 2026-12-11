# SPLAT-STRIP-EV5 世界渲染线纯取证窗任务记录（2026-12-11，世界渲染台账 w44 第 65 轮）

## 目标

SPLAT-STRIP-EV4（第 63 轮 2133378f）沿留移交面六项清账（EV4 §F 未决 1/2/3/4/5＋⑥登记面）：①基 vt 纯虚槽族业务命名（设备带域）／②35b0(ret 0x2c)→5bc0(ret 0x34) 栈参通路逐字节转录／③FUN_6f87b390（29B Width setter 死站）死站成因定谳／④dev+0x18 递增方与值队列 [dev+0x04] 消费方定位／⑤EV3 §G 余项 1/2/7 可静态项／⑥驱动宿主运行期接线面登记（wf vt 槽 12 op0x14 面归驱动窗只登记）。

## 号位与开工对账

- 台账认号：开工实读 `worldrender-parity-ledger.md` 末节＝第 63 轮 SPLAT-STRIP-EV4（任务书预期「第 64 轮 W4 在途」）；班中 W4 以 `42dd879d` 落库第 64 轮（SPLAT-STRIP-W4 消费刀，e0313.md 消费注记二十同轮落库）⇒ 本窗实取**第 65 轮**（收尾台账节自述该时序）。
- 基准身份：动前 certutil 实跑一致 War3.exe `487622df…`／Game.dll `e04d1716…`；哨兵 clean。
- 查库先行：EVIDENCE 索引＋e0313 全系（EV2 §B/§E/EV3 §A/§D/§G/EV4 全节/e0313m §B/行 25/69/72/286）＋E-0106（基表锚/OGL 45 槽/COL-TD/gamma 链）＋E-0175/E-0226（D3d 槽 12/13/14 命名在档）＋E-0300（GL 槽 14 视口面积门在档）＋E-0011——命中即引，零重复取证。
- **任务书示号对账（存证）**：任务书⑤括号「sqrt 精度域/站间 mov 语义剩余/噪声域余项」与档面不符（该三面已由 EV3 §D/§3/§B 闭合）——按 EV4 §F 项 5 原文「EV3 §G 余项 1/2/7（回调 esi 实现体/resolver 16 宿主域/叶体 4+1 数值向量面）」为准（W3 第 62 轮「按档面为准」先例）。

## 证据 ID 与产出物

- 证据 ID：**E-0313 增补（SPLAT-STRIP-EV5）**（续号增补，不占新 E-ID；EV2 §E/EV3 §G/EV4 §F 同号链）。
- 探针：`evidence/parsers/probe_e0313r_splatstrip_ev5_static.py`（sha256 `0ed6656b1a371937a16532e3be4e74ecc3ee7f202b96491903c601da26633195`，**121/121**）。
- 摘要：`evidence/summaries/e0313r-splatstrip-ev5-static.txt`（46,479 B，双跑同哈希 `cd8649bca9618e44f742884eff18df0e8f134735682bce224d528e7241057ddf`，纯 LF 734 行）。
- **零 REA job**：全部定谳面字节级可证（EV3 先例；查库确认后无体文本需求——伪码通道不增加可证事实）。零 emu、零 crates/、零 War3.exe 启动/attach、零运行期探针、零视觉判读。

## 定谳范围（摘要节对应）

1. **§1 ①五槽业务命名**（EV4 §F1 闭合）：slot9＝窗口句柄 getter（GL +0x578＝GetDC 实参域（USER32!GetDC 站 0x6f0e78b9 IAT 直读）／D3d +0x574＝MapWindowPoints 源窗口）；slot12＝渲染目标矩形 getter（GL dev+0xbe4 movdqu 拷出参／D3d +0x720＝E-0226 对偶）；slot13＝客户区屏幕坐标 getter（GL 截断→USER32!MapWindowPoints 站 0x6f0e7486／D3d E-0226）；slot14＝设备面有效/恢复门（GL 视口面积>1.0f comiss+seta／D3d TestCooperativeLevel+最小化门+Reset 链）；RTTI 型名三件（`.?AVCGxDevice@@` TD+8 锚／`.?AVCGxDeviceOpenGl@@` 小写 l）。
2. **§2 ②栈参通路逐字节**（EV4 §F2 闭合）：调用点 11 栈参 {0xc,0×6,[esi+0x6c],8,0,0}＋ecx=[esi+0x5c]/edx=[esi+0x60]→wrapper 零归一五对→13 重推映射（入口 ecx→callee [ebp+0x8]／入口 edx→[ebp+0xc]／a1..a11→[ebp+0x10..0x34]）→基体 5bc0 只消费首参 `add [dev+0x5c],eax` ret 0x34＝计数体（业务读方沿留）＋双后端 call-5bc0 头站（D3d 0x6f0eeab0／GL 0x6f0f17d1）。
3. **§3 ③死站成因**（EV4 §F3 闭合）：四通道零引用（E8/E9＋0F8x 补通道＋dword 六段）＋家族 wiring 图＝[b130..b390] 活体三件（b1e0←sister 壳/b200←resolver 壳/b310←创建体 0x6f87a3f4）、死体十件 E8 零＋dword 零＝**未接线 API 残留**（非内联：无 caller；非替换：无同语义替身；版本对比单基线不可测＝登记）。
4. **§4 ④深度栈定谳**（EV4 §F4 闭合＋勘正候选两件）：dev+0x18＝**深度栈计数**（深度栈容器 +0x14 {+14 cap,+18 count,+1c array}）；递增方＝FUN_6f0e63d0 压栈体（[dev+0x18]++ 站 0x6f0e6415，压入值＝[dev+0x8] 值队列计数＝标记）；递减方＝FUN_6f0e6250 弹回体（站 0x6f0e63bb）；wrapper 36d0/36c0 caller 全谱 9/8 站＝状态括号面；值队列消费方＝**FUN_6f0e6250 弹回体**（373B 全转录：逆序回放至标记→通道缓存值/深度回写＋脏位复置＋通道再入队→54f0 再施加）；设备域容器布局补域表（+0x10/+0x30 granularity）。勘正候选：①EV4「代际戳/代际门」→深度栈计数/同深度去重门；②EV4 §4.2「54bf 值队列条目写」→实为通道缓存表条目写，值队列条目深度写入＝0x6f0e54c8（EV4 §D 54c8 地址正确）。
5. **§5/§6/§7 ⑤余项 1/2/7**（EV4 §F5 闭合）：回调 esi 目标实现体＝16 站 edx 源表 {0x6f6b7310×6/NULL×8/0x6f6246f0/0x6f624870}＝**对象挂接端点供给回调族**（签名 (ecx=ctx,edx=&start 出参,栈=&end 出参)；句柄对 [ctx+0x24∧0x28]/[0x30∧0x34]→FUN_6f044150→虚调用取点 vt+0x7c/vt+0xb8→movq 写回端点出参；NULL＝直通）；resolver 16 宿主域表（安装宿主＋含宿主两级；域锚＝0x6f6b81c0 内 3×push 0x6fbb1e7c＝`.?AUWidgetDamageData@@` 型名串⇒widget 伤害数据域，其余零串锚登记不越证）；叶体 4+1 数值向量面＝push m=&slot3 恰 4 站（abdd/ac9b/af3f/af49）＝4 调 4 推 1:1＋四站出参/写回接线＋b041 站参（M=slot5/v=&[esp+0x3c]）。
6. **§8 ⑥驱动宿主运行期接线面**＝登记续载（归驱动窗零工作）。

## 班中实录

- 探针首跑三红均机械修正：GETDC pin 元组形态笔误／§6 宿主映射改 EV2 安装宿主＋含宿主两级显式表（探索脚本 func_start CC-55 上溯在 0x62f510 三小壳处失配）／TD 名读法（TD+8 偏移）＋GL 型名大小写（`OpenGl` 小写 l，池名标签同形对合）＋DEPTH_WRITE_ST 站字节（89430c＝[ebx+0xc] 即条目+0x10 写入，ebx=条目+4 视角——该修正是勘正候选②的发现来源）。
- 班中并行窗落库三次：W4（42dd879d 第64轮，e0313.md 消费注记二十）／CAMPAIGN-W（1ceceea8 R229）／MENU-EV15（31966084 R180）——e0313.md Edit 因并发修改失败一次，改按新基（1593 行）档尾 LF 追加；台账/tr-render 在新基上操作，他窗在途件零触碰零卷入。
- 工具坑按在档配方规避：heredoc 长文截断＝改 Write 落盘脚本执行；python 中文 stdout＝sys.stdout.reconfigure(utf-8)。

## 验证

- 纯取证窗：探针 121/121（--write 全绿后落盘）；双跑同哈希 ✓；摘要纯 LF 734 行 ✓；e0313.md LF 追加守恒（1593→1659 纯 LF）✓；台账 CRLF 追加守恒（1554→1560 纯 CRLF，0 loneLF）✓；tr-render.md 纯 LF 13 行守恒 ✓。
- 零 crates/ 触碰＝无测试面；evidence_index_format 不需跑（EVIDENCE.md 索引表未动——不在本窗文件域，增补 token 归收班窗，R168/R174 先例）。
- 全量未跑（多窗口令 2026-12-05）。

## 未决项（EV5 §G 原样移交）

1. [dev+0x5c] 累计值业务读方；2. 回调三体虚槽属主类与业务名（对象域）；3. resolver 其余宿主域归类（零串锚宿主）；4. 驱动宿主运行期接线（wf vt 槽 12 op0x14，归驱动窗）；5. GL slot13 体 4dd 以远零碎；6. 勘正候选两件归 EV4 归属窗裁（消费面＝W4 已落码 lightning_strip.rs 注记里的「代际门/54bf」两处，由归属窗/勘误窗消化）。

## 文件域

e0313.md（档尾 LF 追加增补节）＋worldrender-parity-ledger.md（第 65 轮节 CRLF 追加）＋docs/tracks/tr-render.md（前沿行两处锚定替换）＋本任务记录＋evidence/parsers/probe_e0313r_splatstrip_ev5_static.py＋evidence/summaries/e0313r-splatstrip-ev5-static.txt。零 crates/、零 dist/.local 入仓（探索脚本 .local/e0313r-ev5/ 不入仓）、零 EVIDENCE.md/TRACKS.md（索引 token 归收班窗）、零他窗在途件（menuflow 系 menu-lobby-textx、e0231ws12 取证窗 evidence/raw 五件＋探针＋摘要、camstate/campaign 系）零触碰零卷入。
