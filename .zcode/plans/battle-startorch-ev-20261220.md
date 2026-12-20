# BATTLE-STARTORCH-EV 任务记录（battle 台账 R599·取证窗续棒·纯取证零码）

- **窗身份**：war3rs battle 线取证窗续棒（同会话：前任务面 PANELDEEP-EV＝R598 已落库 8d6d5c722＋核转笔 51af2b34c）。本刀＝R597 节沿留移交②兑现＝FUN_6f2856d0 806B 逐句＝启动编排宿主。调度基点现读 HEAD=172d50ef9。
- **目标**：0x6f2856d0 own-body 全 SEQ 机读层＋station operand 级表（E-0212⑨／e0338 §5 散文链之上机读化）。零新 REA job、零 War3.exe 启动/attach、零运行期探针、零 crates、零视觉判读。

## 证据 ID 与资源/REA 依赖（查库先行·只引不重取）

- 既档 join 面：**E-0212 ⑨（e0212:197「⑨全闭」＝段级散文链·含 'BNET' 魔数 0x424e4554＝E-0162 同值）**；**e0338 §5「FUN_6f2856d0 体级补全」**（段级·含（非 BNET∧5 同）＋'AUSLOT_GAMESETUP_WAR3_0003_Net' 标签）；e0229 §⑥/K-1（注册面板/键族普查/门链）；e0229 摘要 §C3/C4（cb 三体直呼＋三站 edx 值）；e0149:43/45（twinA/twinB 46B 同构孪生＋xrefs 站址）；e0147:72（2847f0 caller 面＝勘误候选①对象）；e0287 事实㊜/㊝/㊱（2821e0 getter/281ec0 装载完成/2833f0 尾跳 thunk→0x6f842600）；e0212:57（1cccc0＝8 文件 SHA-1·caller 表含 2856d0）；e0338:98-99（281460/282fc0 装载核域）；e0277:330（面2⑥⑦ 衔接未证注记）。
- 资源：`testdata/WarcraftIIIFrozenThrone/Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（开工与探针内置双核吻合）。
- 通道：零桥 capstone＋PE 直读（自建 recon/builder，工作件 `.local/battle-startorch-ev-r599/` 不入仓；paneldeep/slot5deep 既档件名谱零触碰零复用）。

## 实现范围（取证闭合面）

1. **全 SEQ 机读层**＝[0x6f2856d0,0x6f2859f6) 806B/218 ret+cc(10) sha 35bcc537…（R597 钉值恒等·prev cc）——E-0212⑨/e0338 §5 散文链之上首次全 SEQ PIN。
2. **station operand 级表**＝30ed20 恰 6 站 {81→**0x6f2847f0（handler 值本窗新钉＝就绪门开篇体·R597 退出通道体）**／79→0x6f2851a0／7a→twinA 0x6f285370／7a→0x6f285340／7a→twinB 0x6f285400／7e→{0x6f284f90｜0x6f2848d0}}；**双臂站数定谳：esi≠0 装 4 站（含 79＋twinA）／esi==0 装 3 站（无 79 无 twinA）**＝e0338 §5「尾 ed20 ×3~5」机读收口。
3. **签名机读**＝ret 0x14 五栈参＋入口 dl 字节参（[ebp-0x181]→尾站 0x6f2832f0 cl 转发）；arg2=edi＝尾面板 push 恒值；arg3=mode 分流位。
4. **模式阶梯**＝[this+0xb4]{0x200→mode=0/0x100→mode=1}→30e2d0→`cmp eax,0x424e4554`（站 0x6f285760）→BNET∧mode≠5 强制 4；**mode==5 单独门**（非 BNET∧5 落穿同走专用序支＝SHA-1 编排 1cccc0＋2833f0 验证器＋30f630）。
5. **主径三分**＝esi==0 臂（287160→282fc0 装载核内联→281460→2821f0→arg4 支 1c62b0+83fca0→27f070(setup+0x3ec)→2821e0→[setup+0x400]/[+0x3e4]→281ec0→1205ce tag 'AUSLOT_GAMESETUP_WAR3_0003_Net' 释放）／esi≠0∧edi==0 臂（30e9a0/30e300 双门→[ebp-0x98]|1→2833f0+30f630→2821e0 门→281460/286a90→arg4/arg5 支）／edi≠0 臂（[ebp-0x98]>>1&1→30f8e0）。
6. **失败尾**＝30f560→GAME_STATE(7,…)（284f90 零臂同形 join）；**E8 caller 普查＝恰 3 cb 站 {0x6f2846d0/0x6f284780/0x6f2847e0}**（e0229 §C3 join 机读复核）；**imm32 dword 全节区恰 0**（e0229「全段零取址」join）；callee census＝35 站/24 体（机读表）。

## 勘误候选（原文不回改·归属窗复核）

1. **e0147:72「FUN_6f2847f0←0x6f2857d7（FUN_6f2856d0 806B 体内）」列 E8 caller**——机读＝站 0x6f2857d7 为 `mov edx,0x6f2847f0` 的 imm32 operand（键 81 通道注册值形态·非 E8·体内零 2847f0 直调）＝R597 勘正机理第三变体（operand 引用≠caller）。
2. **E-0212:197 ⑨「BN∧param_3==5 走 SHA-1 编排」措辞收窄**——机读＝mode==5 单独门（0x6f285773 `cmp esi,5; jne 面板` 落穿）；e0338 §5「（非 BNET∧5 同）」既档正确，两档措辞差归 E-0212 归属窗核。

## 未决项（沿留移交 R600 起）

①283400/287160/281ec0/286a90/30f8e0/30f560 callee own-body（e0338/e0287 既档域窗按需）②mode5 支 0x6f30f630 own-body③esi==0 臂 setup 对象身份（2821f0 getter·+0x3ec/+0x3e4/+0x400 域）④cb 三体逐句（e0229 §C3 未定义区）⑤R593/R597/R598 沿留承原样。

## 验证结果（实际输出）

- 探针 `evidence/parsers/probe_e0335_startorch_ev.py`：**8/8 SELF-CHECK ALL PASS**；`--write` 双跑＋`--check` 复跑同哈希 sha256 `25f430bc485d3e55e1dc3505dae0578af49c99bd738dc12c50307f7a18c42618`；探针 sha256 `55c82b47bae6cf2f41d30b0c8bdfc6dd69ce364f343e034617f4dc856ad85884`（27274B）；摘要 `evidence/summaries/e0335-startorch-ev.txt` 纯 LF。
- 生成期自检红一笔＝builder 检查侧（census 键型 tuple/list 错位＝改 list 形即绿）；机器读数零改动。
- PIN=builder `.local/battle-startorch-ev-r599/{build_probe→probe_template}` 自 Game.dll 机械读数注入零手抄。
- **全量未跑（多窗口令 2026-12-05）**：纯取证零码刀无 cargo 面；触及 docs/EVIDENCE.md 加跑 evidence_index_format（受保护 swap 跑法＝备份→swap→跑→恢复→sha256 对拍 IDENTICAL——`cargo test --workspace --test evidence_index_format` **6 passed 0 failed** finished in 0.01s）。

## 对账与账目

- 开工 fetch HEAD==origin/main==172d50ef9（FLAPMODEL 续棒裁定 R530 顶·E-0271 行＝与本面零交集）；51af2b34c 后唯一新笔 172d50ef9 触及 {menu 台账/E-0271 行/e0271.md/tr-glue 无——实为 menu 台账＋EVIDENCE E-0271 行＋e0271.md＋两任务记录}与本面零行为交集。台账末节现读 R598＝取 R599（「## R599」全库零占用）；件名谱 startorch 零占用；sentinel clean；盘面他窗在途件（sdbhost20 两 M/audio-hitcc M/render-sdbhost20 M/q2sub 残留）零触碰零卷入；crates/ 零触碰。
- 账目＝docs/evidence/e0335.md（增补 STARTORCH-EV 节·BLOBFILE 自 HEAD blob 纯 LF 尾追加·显式 --base）＋.zcode/plans/battle-parity-ledger.md（R599 节·同款）＋docs/tracks/tr-battle.md（前沿 R599 置顶·动态锚第一条前沿行 1:1 前插·未触区字节恒等断言内置）＋docs/EVIDENCE.md（E-0335 行增补列·混合行尾档行级字节替换·CR 守恒·格长纪律断言·早段瘦身承载在档机械核）＋evidence/parsers/probe_e0335_startorch_ev.py＋evidence/summaries/e0335-startorch-ev.txt 两新件（PATH=blobfile 等号形）＋本任务记录（工作树形）。
