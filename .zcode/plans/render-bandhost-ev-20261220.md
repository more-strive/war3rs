# RENDER-BANDHOST-EV 任务记录（2026-12-20·render 台账 R281·纯取证零码）

## 目标
render 台账 R280 节沿留移交①兑现＝0x6f1678c0 E8 十六站全域谱中十四新站宿主归容域窗（R278 沿留③扩容；零桥 capstone＋PE 直读·零新 REA job·零 crates）；收口后余力并沿留②＝0x6f160bee 墙基对应宿主（E-0341 E21-① DNS 解析体 FUN_6f160bf0）own-body 零桥 extent 机械钉。

## 证据 ID / 资源依赖
- 证据锚（查库命中即引零重证）：e0291 取证注记六十八（R280 BAND7C·582bb5884·1678c0 extent sha e298824f…＋E8 16 站谱＋站窗/宿主候选墙基机读既钉）、注记六十六（R278 BAND7B·75fc879ab·110 函数 319B/117 sha 7509d601…）、注记六十五（R277 BAND7·f672c7c80）、e0341 事实 E21-①（0x6f160bf0 709B 34bb 非连续 2 段·E8 零 caller·原语族六件）＋E20-③（_beginthreadex 站表）；R280/R278 探针 PIN（probe_render_band7c_ev.py / probe_render_band7b_ev.py）ast 提取作 join 基准。
- 目标二进制：testdata/WarcraftIIIFrozenThrone/Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a（动前实跑一致）。
- 共享装载器：evidence/parsers/probe_e0324_doodad_audio_static.py（load_pe/va2off/GAME_DLL_SHA256）。

## 实现范围（落档不落码）
- 主面①＝十四新站宿主归容定谳：站窗＋宿主候选墙基与 R280 PIN 逐字段恒等（14 站零漂移）；真头＝cand_start+wall 机械推导；extent 新钉十五件（13 候选头 canonical live＋勘正两件 bae0/12e0）；每站 membership＋线性流双通道；call 靶 14/14 复验→0x6f1678c0。
- 勘正两件＝直引 census 真头改判（R273 HST2ST 同谱）：0x6f15bb40 宿主 ba50→0x6f15bae0（E8 6＋E9 5 直引·162B/53 cc_wall·站＝其 own call off 0x60 双向）；0x6f16130d 宿主 1250→0x6f1612e0（E8 1 直引·85B/36 ret_cc·站＝own call off 0x2d 双向）。直穿嵌套对两件（ba50⊃bae0·1250⊃12e0）；零直引边界核四件（0x6f15d0f0/0x6f1610e1/0x6f1612bd/0x6f16599d 全零＝归容不勘正）；同构族对 b6a0/c010 逐字节 diff 恰 2（E8 rel32 中间域）；16/16 全闭合（110 域 2 站既档 live 双向）。
- 余力②＝0x6f160bf0 own-body 零桥 extent：[0x6f160bf0,0x6f160ebd) 717B/188 ret4_cc sha 1ee6b0ef…；E-0341 E21-① join＋分段口径差机械面如实登记（分段界 9B 088da4240000000090 线性可解码；分段和 453B/既档 709B/线性 717B 三读法；原文不回改）；163ad0 两站双通道；E8 24 通道（E21-① 家族七靶全命中＋垫带两靶）；间接 15 站；seg2 独走 205B/53 同尾 join；188 条全 SEQ 落 PIN。
- 落档：e0291 取证注记七十＋台账 R281 节＋tr-render 前沿 R281 置顶＋EVIDENCE E-0291 行增补列（迁档指针段早段瘦身＋尾加 BANDHOST 段·格 154 净零·CR 守恒 397）＋probe_render_bandhost_ev.py＋render-bandhost-ev.txt 两新件。crates 零触碰。

## 未决项（沿留移交·R282 起）
1. 十五件宿主 own-body 逐句（extent 本刀已钉·登记不展开）＝域窗另刀。
2. 修正头消费面：bae0 E8 6 站宿主归容＋E9 5 站 0x6f8ba 域域词；12e0 caller 站 0x6f161a1e 宿主归容＝域窗另刀。
3. ba50/bae0 自循环尾形（尾 jmp 回 ba50）域词域窗。
4. 160bf0 分段口径差裁决（709B/453B/717B 三读法）留读法注记（E-0341 原文不回改）。
5. 宿主出站未登记靶 {0x6f15ebc0/0x6f15ea90/0x6f167a20/垫带 0x6f120634/0x6f12075a} own-body 域窗另刀。
6. R278/R277/R272 沿留余项承原样。

## 验证结果（实际输出）
- probe_render_bandhost_ev.py **143/143 SELF-CHECK ALL PASS**；--write 双跑＋--check 复跑同哈希 sha256 2e6165dae8cf2deb2c42432626a75b67599700b0201eeabd37d9c5a269df7d1f（摘要 7306B 纯 LF；探针 63337B sha256 fe61e73b0d73930bc4e6ad8a657c293ad716293fea4d24ef0ecbe85eab672f1d）。
- 生成期模板红两笔（HOST_ORDER builder 变量漏入模板；%%d 转义错）＋首跑检查侧红四笔（S5 误把修正头入零直引循环／110 对比字段超集／SEQ in_extent 宽松守卫）＝全 builder/模板侧，机器读数零改动。
- docs/EVIDENCE.md 触及加跑 evidence_index_format（隔离树读数见收班简报）。
- 全量未跑（多窗口令）。
- 工作件留 .local/render-bandhost-ev-r281/（recon/facts/gen_probe/facts.json/measure_cell/build_blobs/blob×6）不入仓。
