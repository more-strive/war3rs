# BATTLE-HOTKEYTRIG3-EV 任务记录（battle 台账 R606·2026-12-20·续棒第 2 次＝末棒）

## 目标

调度续棒令（末棒·本棒内落库）＝R605 节沿留移交现读第一优先未闭件＝**①FUN_6f3ab180 逐句**＋②**FUN_6f3a7960 own-body**＋③FUN_6f3aea90（对账后销案）＋④0x6f347665 归判。

## 身份与对账

- 开工 fetch＝HEAD==origin/main==**b18f8e562**（＝MENU-FRONTGATE3-EV glue 落库顶·与本面四共享档交叠面仅 EVIDENCE 行级不相交）＝台账末节现读 R605＝取 **R606**（「## R606」零占用）。
- 同轨避让：RENDER-OCC390-EV（render R261·E-0291）/MENU-FRONTGATE3（glue R534·已落库）/AUDIO-NOTIFCHAIN（audio 轮 105②·E-0291）——零交集。
- Game.dll sha256 e04d1716…0c3a 动前实跑一致。

## 查库（交叉地址 grep＝R603 教训落实）

- **③FUN_6f3aea90＝销案**：e0333 增补既档已闭（111 条四成本行装载核＋旗写站全集 +0x164/+0x168/+0x16c/+0x170＋callers {FUN_6f3ac790/FUN_6f3aec00/FUN_6f3b5010}＋F3 消费落码 game_hud/resources/command_bar.rs）＝引用即闭。
- FUN_6f3ab180/0x6f3a7960 在 e0333:590 仅有 +0x144 单站跨类注记（非本域全文）＝①②体级空洞成立。
- e0211:1298 FUN_6f3aea90＝HUD 域 9 站 join 一致。

## 实现范围（取证闭合面）

1. **FUN_6f3ab180 真界勘正＝缝合假界第三例**（R578 勘正 R577 同谱）：R605 提交 extent [0x6f3ab180,0x6f3abb3e) 2494B/695 sha 32d6687c…＝walk 于 14B thunk 尾 jmp+cc 截止（吞并对齐 nop 0x6f3abb0d-f＋数据岛 0x6f3abb10-27＋**vt 转发 thunk 0x6f3abb30 `mov ecx,[ecx+0x178]; mov eax,[ecx]; jmp [eax+0x12c]`（slot 0x12c/4=75）分立定谳**＋int3）＝**真界 [0x6f3ab180,0x6f3abb0d) 2445B/670 sha eb47e3ee967fbd205b51365755ec182c376c17bb244e10db3be0c92ed55f233c**（末条 ret@0x6f3abb0c·GS check 站 0x6f3abb04 先行）。
2. **FUN_6f3ab180 逐句**＝真界 670 条全 SEQ 机读 PIN＋段级 callee 序叙事（段 A 门＋能力域读＋清位调 FUN_6f3a7960 站 0x6f3ab2a1／段 B CGameUI＋tooltip 邻域 0x6f3b1c90/0x6f3b1d20＋0x6f38f370／段 C 键串 FUN_6f324ad0 站 0x6f3ab420／段 D 偏好 FUN_6f023e00+FUN_6f023ed0（E-0005 join）／段 E 帧创建＋Storm 序 0x6f1205d4/0x6f120634／段 F／段 G 热键写站 0x6f3ab81b／段 H 按钮 UI 装载族 0x6f3b45b0/45f0/aec60/aeca0（FUN_6f3ac790 caller 家族四件 join）／段 I／段 J 收尾 0x6f358b10+0x6f3b5810 冷却链+0x6f3925a0+0x6f356e50→GS→ret）＝**归判＝命令卡记录/按钮装配编排体（语义名承既档域词不发明）**。
3. **caller census＝E8 恰 0＋imm32/dword 全 .text 恰 0＝全镜像零静态引用**（进入通道 vt 槽/表驱动候选＝沿留声明·R594/R597 判零谱式）。
4. **②FUN_6f3a7960 own-body＝[0x6f3a7960,0x6f3a7c33) 723B/219 sha 981d3f59…33b9ff**（'lga+' 门站 0x6f3a798d→[ecx+0x20] 站 0x6f3a799f→[edi+0x5c]&0x100→旗写 [esi+0x144]=1（e0333:590 join）/[esi+0x90]=1→[vt+0x68]→FUN_6f6518d0/FUN_6f66dfe0→[esi+0x12c/0x130] 子链环→**热键清位站 0x6f3a7ba0 `mov [eax+0x5ac],0xffffffff`**）＝**caller E8 恰 1＝0x6f3ab2a1∈FUN_6f3ab180 独占（①②专属单元）**。
5. **③销案**＝FUN_6f3aea90 e0333 既档闭＝引用即闭（R605 窗查库漏交叉地址 grep 同 R603 教训·新节登记）。
6. **④0x6f347665 归判**＝561B/126·esi 场廓 {0x3c/0xe4/0x15c/0x5a4..0x5b8}＝布局/位置结构域＝R605 16 站跨类噪声定性维持。

## 未决项（沿留移交 R607 起）

①FUN_6f3ab180 进入通道（零静态引用·运行期他机）②FUN_6f3a7960 逐句深面（旗域语义/子链载荷·域窗）③段内 callee own-body 12 件（0x6f3f82c0/0x6f3f8140/0x6f3f9370/0x6f46f440/0x6f63cb00/0x6f63a8a0/0x6f63ab40/0x6f63ac50/0x6f37d800/0x6f052f30/0x6f326ba0/0x6f3270a0·域窗按需）④0x6f3abb30 thunk slot 0x12c/4=75 归属类⑤R605 沿留②⑤⑥⑦承原样（②＝R581① 并案维持）。

## 验证结果（实际输出）

- probe3 `python -I evidence/parsers/probe_e0335_hotkeytrig3_ev.py --write`：**48 passed, 0 failed**；复跑 --write／--check 同读数。摘要 evidence/summaries/e0335-hotkeytrig3-ev.txt 5322B 纯 LF sha256 8a4610c51fbd150a6b65bbd75be5c89b5ef9b24b21413470f9c88aa2ec684fb7；探针 sha256 66e9fdaecbf0db33…（61834B）。
- 生成期自检红五笔全检查侧（PIN 键名/census 定义缺项/嵌套列表形/thunk 字节形 0x178/花括号转义）＝零 PIN 值改动。
- evidence_index_format（受保护 swap·cargo exit 0）：**6 passed 0 failed**（恢复 sha256 对拍 IDENTICAL）。
- **全量未跑（多窗口令）**。

## 账目

docs/evidence/e0335.md（R605 ⑦ loader 勘正 token＋增补 HOTKEYTRIG-EV3 节）＋battle-parity-ledger.md（R605 勘正 token×2＋R606 节）＋tr-battle.md（R606 置顶）＋EVIDENCE.md（E-0335 行尾 token「；HOTKEYTRIG3（R606）」＝格 149≤160）＋probe_e0335_hotkeytrig3_ev.py＋e0335-hotkeytrig3-ev.txt（等号形）＋本记录（工作树形）。工作件留 .local/battle-hotkeytrig-ev-r602/ 不入仓。crates/ 零触碰。
