# AUDIO-REG-FIX-W 音频登记面清尾窗任务记录（2026-12-12）

## 目标
AUDIO-W8（e12f8f19）移交两尾巴清账＋X [3,4] UNPROVEN 复核：①EV8 摘要 1B 空标记裁决与补写；②audio 台账轮 22 节行数笔误勘正；③ChannelVolume [3,4] 推演面 UNPROVEN 零桥复核；④定向验证。零新 REA job、零新 E-ID、零 crates 行为改动。

## 开工对账
- HEAD e12f8f19，哨兵 clean；哈希动前 certutil 安全形实跑一致 War3.exe 487622df…5e0f2／Game.dll e04d1716…0c3a。
- 实读 evidence/summaries/e0279h-audio-ev8.txt＝1B（单 LF）＋evidence/parsers/probe_e0279g_audio_ev7.py（EV7 摘要属主、无 build_summary）＋evidence/parsers/probe_e0279h_audio_ev8.py（EV8 摘要属主）＋.zcode/plans/audio-w8-20261212.md 移交节＋audio 台账末节（轮 23 消费记录）＝两尾巴未被处置＝保号清尾。
- 简报勘正一处：EV8 摘要属主＝probe_e0279h_audio_ev8.py（SUMM 指向 e0279h-audio-ev8.txt＋自带 build_summary L499/main L661），非简报所列 g 探针（只写 e0279g-audio-ev7.txt）；main 修复落 h 探针，g 探针零触碰。

## 证据依赖（全在档，零新 REA job）
- E-0279 增补⑳①-⑤（docs/evidence/e0279.md）、消费注记九（AUDIO-W8）、增补⑲②（ev7c 通道四普查）、增补⑱②（配对表名串址）、增补⑱③（处理体读参形）。
- raw：out-20261212005709-audio-ev7c-xslots-pyif.json（read_bytes 0x6f989c24 40B——③ 定谳值源）。
- 探针/摘要：probe_e0279h_audio_ev8.py＋e0279h-audio-ev8.txt。

## 实现范围与处置结果
### ① EV8 摘要件补写定稿
- 裁决＝补写（任务书①明示）。h 探针 main() 补 build_summary() 调用一行（旧缺＝AUDIO-W8 登记的 1B 空标记根因；探针纯 LF 690→691 守恒）。
- 复验：自检 384/384；--write/--check 双跑同哈希 7cc8b959f9a197dc172aad179f268d4779dff6d67849c1322ab3e4729563d03c；摘要 15202B 纯 LF 166 行（原 1B）。
- 登记：e0279.md 勘误注记一①（旧 sha 01ba4719…546b＝sha256("\n") 作废留痕，新 sha 接替；增补⑳ 头登记行原文不改）；套件 EV8_SUMMARY_SHA256 常量同步＋doc 对齐（零行为，纯 CRLF 611→612 守恒）。
### ② 台账轮 22 行数笔误勘正
- git show 147ee883 --numstat 实测：e0279.md +45/-0（540→585，与 AUDIO-EV7 提交信息一致）；台账 +10/-0（210→220）。轮 22 节「540→636」＝636 系笔误。
- 台账追加「轮 23 勘误补记」节（不改轮 22 节原文；纯 CRLF 246→255 守恒）。
### ③ X [3,4] UNPROVEN→定谳
- 零桥可证：ev7c raw read_bytes(0x6f989c24,40) 逐 dword＝0x6f989c24=8/0x6f989c28=3/0x6f989c2c=3/0x6f989c30=4/0x6f989c34=3/0x6f989c38=4（0x6f989c3c 'SMReload'、0x6f989c48 'ps' 名串址旁证＝增补⑱② 配对表对合）＝字节级实证。
- 登记：e0279.md 勘误注记一②；(strtoul 整参, atof 浮点参)＝(通道 int, 音量 float) join 完整；0x6f989c34=3 数据带残留沿留维持；sm_console.rs 行内 UNPROVEN 注记更新归下一消费窗（域外零触碰）。

## 未决项
- sm_console.rs 行内 UNPROVEN 注记（ChannelVolume 行）待下一消费窗按勘误注记一②更新（本窗允许域外）。
- EVIDENCE.md/TRACKS.md 索引 token 归收班窗；tr-audio.md 零触碰（任务书允许域外）。
- 摘要 sha 接替后，后续窗口引用 e0279h 摘要一律以 7cc8b959…3d03c 为准（01ba4719… 仅作勘误留痕）。

## 验证结果
- 探针自检 384/384 PASS（--check）；--write/--check 双跑同哈希 7cc8b959f9a197dc172aad179f268d4779dff6d67849c1322ab3e4729563d03c。
- 套件 audio_sm_console_e0279 8/8 0 failed（target/debug/build/war3/2fa9687754067cd5/out/ 新鲜件拷 /tmp/audio-reg-fix/ 执行，cwd=项目根）。
- 行尾守恒：探针纯 LF 691 行（690→691）；摘要纯 LF 166 行；测试件纯 CRLF 612 行（611→612）；e0279.md blob 737 行 LF＋孤立 CR 1（732→737）；台账纯 CRLF 255 行（246→255）。
- evidence_index_format 未跑＝索引表零触碰。全量未跑（多窗口令 2026-12-05）。
- 零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。
