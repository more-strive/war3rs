# RENDER-Q2BAND-EV3 任务记录（render 台账 R236·纯取证零码窗）

- 日期：2026-12-19；窗型：ZCode 派工取证窗（GLM-5.3-Flash）；世系＝R234（38903ff8a）新窗·调度派工；班中让号＝初取 R235 被 RENDER-BANDLIFE-W（0cdfad77e·消费窗）先落库保号改取 R236。

## 目标

消费 render 台账 R234 节「沿留移交（R235 起·按需域窗）」①–④（⑤'.G'/'.I' 短标签语义名＝运行期他机不自取）：
①农场 1517 族形体的分域全谱；②新池区 0x6fbda7xx-9xx 池族业务名；③六销毁体 callee 0x6f146130 体语义；④cf0/7e0 两 168B SEH 拆卸体 callee（0x6f1428f0/0x6f1401a0/0x6f1460e0/0x6f1289f0）业务名。

## 证据 ID 与资源依赖

- 证据基＝docs/evidence/e0291.md 取证注记七（R234 节）及其既档 join；查库 join＝e0300（render-sdbhost21：R0 156 父体 TD 行表＋R5 S 核 156 址表·sha e298824f41988179…）、e0231（TSHashTable vt 谱：0x6f961e2c=SOUNDIDHASH vft·0x6f961788=MDLDATAHash vft）、e0165（预载链 FUN_6f12a660 调 6f1289f0(0)）、e0341/e0328（0x6f157040 既档址）、e0300 R9（sdbhost18 F6f141210 SEQ·CS 0x6fbda770 消费者）、e0223（农场全景＋池 dtor 0x6f04d0e0 flush thunk 族）、E-0071（池 ctor 0x6f04d0a0）、E-0164/E-0055（Enter/LeaveCS 族）。
- 目标二进制＝testdata/WarcraftIIIFrozenThrone/Game.dll sha256 e04d1716…0c3a（探针 S0 动前实跑一致）。
- 零新 REA job（零桥 capstone＋PE 直读通道）；零 War3.exe 启动/attach；零运行期探针；零视觉判读。

## 实现范围（四件全闭合）

1. **①农场分域全谱**：[0x6f944278,0x6f94de9a) 线性解析 1654 体＝族形体 1587 {10B 尾跳 1427｜20B 36｜25B 44｜81B 27｜168B 53}＝西段 70（R231/R233/R234 三带既档 14+43+13 逐位复现）＋东段 1517（R234 机读数逐位复现）；角色表（尾跳靶谱/槽区谱/tag 谱/81B callee 谱/168B TD 名全谱/20B 两形）＋注册域三分（init 直注 1307｜惰性 33 宿主 8｜死桩 247）＋19 件宿主未解析清单。
2. **②新池区域定谳**：0x6fbda4xx-9xx＝音频声效域 BSS 静态带；勘正＝R234「五 thunk→新池区」精化＝三 CS（0x6fbda770/788/7b8·0x6f157040=InitializeCriticalSection/0x6f1571e0=DeleteCriticalSection 转发体·IAT 名直证）＋二真池（0x6fbda978{0x20,0x274}/0x6fbda98c{0x80,0x1c}）＋SOUNDIDHASH 静态对象带（构造体 0x6f13f850 vt 0x6f961e2c·注册桩 4b90 覆写 0x6f961e40·cf0 恢复＝双 vt 写对）。
3. **③0x6f146130＝S 核第 157 实例**：67B/29 ret_cc13·sha 与 e0300 R5 156 件逐字节恒等·不在 156 表（负结论机读）；caller 恰 34 站（七农场体＋声域 27）；0x6f146040 同核既档址 caller 17 站复钉。
4. **④四 callee＝TSHashTable 清理体族**：0x6f1428f0 全清体 143B/59（flag 形）｜0x6f1401a0 桶块清体 124B/53｜0x6f1289f0 MDLDATAHash 全清体 143B/59（→S 核 0x6f12dbb0）｜0x6f1460e0 S 核实例；父体 55B/13 重置体两件全 SEQ（vt slot3 成员·e0300 R0「156 父体」本形）；7e0/cf0「SEH 池对象拆卸体」标签精化＝TSHashTable 静态对象拆卸体（R233 称谓历史节不回改）。

## 未决项（沿留移交 R237 起）

①农场 1587 逐体 SEQ（清单级已闭·逐体未展开）；②CS/池消费者宿主逐函数业务名（声域函数群）；③19 件大注册函数体内站宿主解析（0x6f004621/4861/4911/4991/4a11 等带）；④间隙体 67 件归属（31 个 1B 裸 ret 带等）；⑤'.G'/'.I' 短标签语义名（运行期他机承原样）。

## 验证结果

- 探针 evidence/parsers/probe_render_q2band4_ev.py＝**414 PASS / 0 FAIL**（首次跑 412/413＝死桩集 19 件未解析宿主误计入死桩＝分账修正后全绿）。
- 摘要 evidence/summaries/render-q2band4-ev.txt＝--write 双跑同哈希＋--check CHECK SAME sha256 5e32812136669a08f7935c4244e9f21a4c82540d0724a54710081950ec1a553a（5626B 纯 LF）；探针 sha256 c7079613ef3cc6988049d027d7686d7973e4d2d02b4eae8e30ada6324188a019（141632B 纯 LF）。
- PIN 表＝builder gen_probe4.py 自 pins6.json（recon6 机器产出）机械注入零手抄＋既档机械转录（e0300 S 核 156 表＋R0 两行正则提取）。
- 生成期自检红四笔全自身面（bash heredoc GBK 解码坑弃用改 Write 落盘脚本／COL 结构 20B 读取／init 活跃性判定方向改 pusher extent 包含／死桩集 19 件未解析分账）——机器读数为准改钉零钉值改动。
- 落档后 `cargo test --workspace --test evidence_index_format`＝**6 passed; 0 failed; EXIT=0**（工作树 blob 回写后实跑）。
- 全量未跑（多窗口令）。


## 续笔节（R237·同窗续棒·调度续棒令）

- 任务面＝R236 节沿留移交①②③④（⑤'.G'/'.I' 运行期不取·q1 walker SEQ 展开面归 BANDLIFE-W 续棒零触碰）；R235 节沿留③（4870/48c0）已被 R236 消费＝跳过（注记八①死桩 247 含 4810/4830/4870）。
- 实现范围：①逐体形级全谱＝mask 归一 14 形组＋池柄全谱 1175 柄＋168 两形编码变体定谳（43 条指令序列逐位同构·A1/A3 vs 8B/89·SEH imm32 对）；②CS/池消费宿主全表（5 靶 44 宿主零 fail·查库 join e0129/e0279/e0216/e0231）；③19 站宿主解析＝16 死桩＋3 站共宿 0x6f6f19f0＝e0281「按名找序号助写」体级闭合（caller∈FUN_6f6f20b0 停播助写）；④间隙体 67 全归判；⑤注册域修正三分 {1307/14/266}＝勘正 R236（单 cc 边界＋无缝链式回扫机理）。
- 验证结果：探针 evidence/parsers/probe_render_q2band5_ev.py＝**308 PASS / 0 FAIL**（首跑 304/308＝builder mask break 残留致形组 69≠14＝删 break 后全绿·机器读数为准零钉值改动）；摘要 render-q2band5-ev.txt --write 双跑＋--check 同哈希 sha256 b16daf19e017029a0785c12fe9fdac4aca1fe12b1f84ebde6dbf0fc3bcf93ed1（5286B 纯 LF）；探针 sha256 210523c4276e76fa126ba8c2b19659f8b8d36c28a65bda32957db6018a1d3999（102564B）。落档后 `cargo test --workspace --test evidence_index_format`＝**6 passed; 0 failed; EXIT=0**（工作树 blob 回写后实跑）。全量未跑〔多窗口令〕。
- 对账：开工 fetch＝HEAD==origin/main==f19502986（menu R508）；台账末节现读第236轮＝取 R237；班中基点前移 4f4a3e898（BANDLIFE-W 续棒对账笔·不占轮号·E-0291 行 cell6 未动）。


## 续笔节（R238·同窗续棒二·调度续棒令·到限）

- 任务面＝R237 节沿留移交①②③④（⑤运行期不取）。
- 实现范围：①20B 逐组族谱＝勘正 R237「十二形」＝八形 36 体（rep SEQ×8＋36 行 variants 全表）；②SEH 群 13 体逐体全表（掩 0x6f 域后 7 形组＝结构同族操作数宽谱非纯常量对）；③消费宿主 14 件 own-body 全表（池小桩 callee={0x6f04d0f0/0x6f04d150/0x6f04d1f0}＝E-0071 池域既档址族＋声域十件域归判·两件 hit_cc 尾形沿留）；④三体 0x6f94c430/450/470＝25B typed-free 桩 slot/tag 全钉（ObjectChance/'.H'）＋0x6f6f19f0 push 语境＝动画域懒注册拆卸链闭环；⑤SEH 群回调 0x6f78d7e0/0x6f7a74d0 own-body（61B/ret_cc3·callee {0x6f7947a0/0x6f7bc360} 新钉）。
- 验证结果：探针 evidence/parsers/probe_render_q2band6_ev.py＝**287 PASS / 0 FAIL**（首跑 284/287＝E1 分布断言笔误＋E2 SEH 掩组期望 2→7 机读修正＝改钉后全绿）；摘要 render-q2band6-ev.txt --write 双跑＋--check 同哈希 sha256 4cef5cf53af38c7e55fdb3055c33b672ee1da30863d2ff6873e689a617f768fd（3104B 纯 LF）；探针 sha256 f149969fb4bd6f384cbe3d9462f727dbeb67335c5075605f6b388e942fda256d（64841B）。落档后 cargo test --workspace --test evidence_index_format＝**6 passed; 0 failed; EXIT=0**（工作树 blob 回写后实跑）。全量未跑〔多窗口令〕。
- 对账：开工 fetch＝HEAD==origin/main==a6e57da4b（battle R573）；台账末节现读第237轮＝取 R238；落档时基点前移 3d0924c6b（他窗·四档 blob 自新 HEAD 构造·断言全过）。
