# battle-blight-ev4-20261208 任务记录（对局线纯取证窗 BLIGHT-EV4）

## 目标

把 docs/evidence/e0278.md「消费注记五（BLIGHT-W3，R167，提交 d9025477）」新登记沿留八件＋任务书已知面 GENERATOR_VT 0x6f9adc98 退役读法注记域逐条取证定谳，交付落码契约给后续纯消费写码窗。红线：零 crates/ 触碰、零 War3.exe 启动/attach、零运行期探针、不写行为代码。

## 身份与基线

- War3.exe sha256 487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2 ✓；Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a ✓（testdata\WarcraftIIIFrozenThrone\，certutil 实测）。
- 开工 git fetch 后 HEAD=c5520b9f（任务书落笔基 bfe7f429/R170 已过时——班中 R171 FHDRV-EV2、R172 HUD-EV7 相继落库）；台账末节重读=R172，本窗初认 R173。
- 工作树在途（他窗零触碰）：TIMER-EV3 面（glue/evtrt/timers.rs、world_runtime/ai/*、unit_anim/*、menuflow/* 等）＋台账 M。

## 证据 ID 与库引（查库先行，命中即引零重复取证）

- 本窗登记：E-0278 增补（BLIGHT-EV4）节（docs/evidence/e0278.md 工作树直列追加）＋落码契约 C-B15..C-B23。
- 库引零重证：e0259（字段表 +0x3c 本地玩家白掩码／§189 FUN_6f233df0 初始掩码／§224 上传 mask=u16(+0x3c)|0x8000／§235 对账传播）、e0298 §326/§582（FUN_6f724e60 四界 getter＝4×FUN_6f7203e0／装载序站 0x6f76ebcc）、e0250（T(n)=128·(n−256)／bit8 死亡／bit16 创建旗／Agile 域 0x5c=0x10 两站）、e0211 Z1（+w3a 父=+aga 根注册 0x6f021c8f／bExp/hdlr 子 tag）＋增补Z（FUN_6f02f040 全式）、e0239 事实5/6＋未决①②闭合（解析器覆写 0x6f02f040／借出事件链）、e0231/e0253（0x6fbc5fb0=CIpse 0x978B 写站链）、e0308（FUN_6f46f440 FindAbility 快表）、E-0017/E-0115（FUN_6f04d1f0 池归还）、e0257（FUN_6f68abb0 bit4 读者／FUN_6f66ea60）、e0328（GetWorldBounds 同源）、EV2/EV3 在档锚（EV2 M 节 vt dump／EV3 ③④⑧）。

## 取证件（零桥 capstone；零 REA job）

- 探针 evidence/parsers/probe_e0278_blight_ev4_static.py：23/23 PASS。
- 摘要 evidence/summaries/blight-ev4-static.txt：77,858 B，sha256 f2a206c4176c7cf5db537824a6710ca045379d16577f6b9be14f74f85dbff400；三跑同哈希（debug＋--write＋--check SAME）。
- 配方沿 EV3 探针＋probe_e0250e_bodies.py 函数边界规则；复用 probe_e0324_doodad_audio_static 的 load_pe/r32/va2off。

### 首跑 4 FAIL 自纠实录（当轮修，如实登记）

1. B 节普查首版只扫 disp32 形（5C 00 00 00）——实测站形为 disp8（F6 46 5C 10，mod=01），普查 0 命中；补 disp8 形后 40 站/36 体。
2. C 节注册桩无 55 8B EC 序言（push imm 起步）——find_entry 归并/落空；改站窗直解码（st−5=0x68 push imm32／st+5 起线性解码 mov ecx,own＋call 0x6f0308c0）后 54/56 完整。
3. E 节 −1 臂检查写 0xffffffff——实测 mov eax,0xffff（u16 −1）；检查式改 0xffff。
4. H 节 q vt slot17 断言写 FUN_6f0f3470——实测 vt+0x44=0x6f0f3350（包装体），体尾 call 0x6f0f3470（站 0x6f0f337a）；库引读法精化为「虚槽宿主＝包装体＋委托核」，非勘误。
5. 过程坑（非 FAIL）：清位站 0x6f46e590 被 find_entry(back=0x1200) 归并到前体 FUN_6f46e440（体止 0x6f46e55d ret 8）——真宿主=pack 区入口 FUN_6f46e570（push esi 起无标准序言、前 4B int3）；探针加 true_host 前扫 CC 界修正（EV3 ③ 同款坑再现）。

## 定谳结论摘要（全文见 e0278.md 增补（BLIGHT-EV4）节）

- GEN-VT：生成器 vt 0x6f9adc98 实为 3 槽 {create/slot1 destroy/slot2 池管理}，两侧 COL 场封界；EV3 摘要「slot3..19」实为 CEffectBlight vt 区（30 槽，五锚身份对合）＝勘误候选。
- L1：[unit+0x5c] bit4＝'Acrg' 携带旗（置位体 FUN_6f4718c0／清位体 FUN_6f46e570＝键→FindAbility→摘除→and ~bit4 配对）；键三常量 'Babr'/'Ablr'/'Acrg' 引擎内建（镜像零 ASCII）；SLK 语义名沿留。
- L2：[+0x3c]＝本地玩家白掩码（0xfff/1<<slot/0xffff 三臂；e0259 库引＋FUN_6f233df0 复钉）。
- L3：'+w3a'＝JASS/native 对象全域父 tag（54 子 tag 全谱枚举；父=+aga 库引）。
- L4：键三件常量 getter／FUN_6f66ea60 三掩码式复钉（E8 144）／ceb0-d180 bit0x40 薄对共享尾 0x6f67fc20／FUN_6f3c5870 'Ablr' 建体（唯一调用者 0x6f41da3c）／FUN_6f46dd80 挂通知 260 条 bit0x40 门／FUN_6f471160 摘除核 204 条 bit8 门／同步宿主 0x6f64c990＋FUN_6f66ef30 kind 选择器。
- L5：借出函数 [mgr+0x10]＝FUN_6f02f040（e0211 增补Z 逐站复钉）；q vt 0x6f95288c 19 槽，槽17=0x6f0f3350 包装体→0x6f0f3470 发事件核；EV3「静态不可达」注记翻面闭合。
- L6：四界 provenance 库引闭合（FUN_6f724e60 4×FUN_6f7203e0 复钉）。
- L7：FUN_6f473080 四通道全零死码定谳（体 19 条复钉；callee 池归还在库）；FUN_6f473a10 沿守。
- L8：bit15＝玩家 15 位与渲染上传位共用（写 u16 位移可达／清 AND 0x8000 保留怪癖／噪点 0x7fff 避让／上传 |0x8000 强制）。

## 未决项（沿留，显式不猜）

- 'Babr'/'Ablr'/'Acrg' 三键的 SLK/数据面语义名（对象数据面；testdata 无展开语料、Game.dll 镜像零字符串）。
- 'Acrg' 置位记录类型语义（工厂 0x6f46bca0 深体、[vt+0x84] 初始化体逐参）。
- bit15 在 FUN_6f770710 渲染消费深体；0x6f67fc20 共享通知走查体；FUN_6f66ea60 全参数语义谱（三掩码式已复钉，144 调用站逐站归归属窗）；FUN_6f03a170 q 池与 0x6f04d0f0 池原语族；E9 0x6f66e554 尾跳宿主。
- 四界值运行期值（地图数据＝宿主显式输入域沿守）。

## 实现范围

- 纯取证：evidence/parsers/probe_e0278_blight_ev4_static.py（新）＋evidence/summaries/blight-ev4-static.txt（新）＋docs/evidence/e0278.md（增补节工作树直列）＋共享三文档增量＋本任务记录。零 crates/、零 bin、零行为代码。

## 验证结果

- 探针自检 23/23 PASS（三跑同哈希，--check SAME）；摘要 77,858 B。
- evidence_index_format 套件：提交前实跑（见下）。
- 全量未跑（多窗口令 2026-12-05；本窗纯取证零 crates/ 触碰无验证门）。
