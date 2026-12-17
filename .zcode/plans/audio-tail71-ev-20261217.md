# AUDIO-TAIL71-EV 任务记录（2026-12-17）

## 目标

audio 台账轮 72＝消费轮 71 沿留①「TSExplicitList 模板全家族普查（锚已铺）＝串/表域按需」：
把轮 70 事实㉘㉙㉚㉛ 铺好的锚（四实例化 tag＋vt 簇 0x6f964d5c..0x6f964e10＋静态簇
{T／T2／0x6fbe4054／0x6fbe407c}）做家族级收口——六 vt RTTI 定谳、静态表元素归属、
四胞胎孪生拓扑、全 .text 标签站普查、全库口径裁定、EH funclet twins、孤体子图。
纯取证零码·零桥 capstone＋PE 直读＋档 blob 直读；不做 0x6fbe4054/407c 逐站体级转录
（轮 71 沿留②维持按需 reserved）。

## 证据 ID 与资源依赖

- 承接面：E-0281（轮 70 E0281-NBR-EV 节事实㉘–㉛＝锚；轮 71 E0281-CALIST-EV 节事实㉜–㉟
  ＝T2 体级；本刀新增 E0281-FAMILY-EV 节事实㊱–㊷）。查库命中零重证：
  - 轮 70/71 已档＝T/T2 表类层四体、维护带孪生 21 对、节点类布局、加数双钉、EH 同构；
  - 轮 64（AUDIO-R1TAIL-EV）＝FUN_6f1a0e00＝HSTRINGREF 条目体（T 取用体·尾跳
    0x6f04f1c0 标签串形态）＝本刀 S8 引用其 caller 恰 2 零重证。
- 资源：testdata/WarcraftIIIFrozenThrone/Game.dll（sha256
  e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a＝探针 S0 断言过）。
- REA 依赖：零（桥状态未探，全程零桥 capstone＋PE 直读；零 REA job 零新 raw 零新 E-ID）。
- 对账基点：94b9e2a840e5ac2396d88aa73630e09ab2d472f1（落位前一刻 HEAD；台账真身末节
  现读＝轮 71 bbc6a815；开工基点 88bde00f 后先落 DOTA-BUY-W/DOTA-FIRSTATTACK-W/
  BATTLE-TAIL440-EV/RENDER-MTX13-EV/DOTA-CASTSHOP-W/BATTLE-TAIL442-EV 记录补交等，
  均与本窗零交集）。
- 前身窗：sess_57dfb1ed（AUDIO-R69-EV）开工 ListSessions 核其 idle
  （updatedAt 2026-12-16T23:13Z）＝已两刀收班卸出，零复活撞车；本窗 sess_bb81a820
  零在途残留（无 .local 目录/探针/摘要/任务记录，从侦察起步）。

## 实现范围（定谳七事实，详见 e0281.md E0281-FAMILY-EV 节）

- ㊱ 六 vt RTTI 定谳：四静态表对象类＝**TSHashTable<T,HASHKEY_STRI>**
  （0x6f964d6c/0x6f964d98/0x6f964dbc/0x6f964dd0；TSExplicitList tag 只作桶数组分配
  tag 承载＝双模板结构读法精化）；0x6f964d5c＝STRINGREF 条目类（3 槽）；
  0x6f964df8＝NTempest::CMemBlock（单槽，串 "cmemblock.cpp" 在 +4）。+0x10 内联名串
  三件（HSTRINGREF/SprAnimList.cpp/SprLinkTable.cpp）、4054 无名；安装站三站形六组。
- ㊲ 元素归属：**0x6fbe4054＝TSHashTable<CLinkList,…>（无名）；0x6fbe407c＝
  TSHashTable<CBoneList,…>（vt+0x10 串 "SprLinkTable.cpp"＝CBoneList 表承载·反直觉
  字节定谳）**——stub/八站字面量谱/工厂·释放推 tag 三证。
- ㊳ 四胞胎对称拓扑：容器清理×4＝53／数组重分配×4＝117／扩容×4＝208／clear×4＝13／
  atexit dtor×4＝43／释放×4＝16／摘链箱×4＝21（fe90·1c60·4260·42a0）／链净化
  helper 6b00·6b50＝29×2（E8 恰 14 站全表钉）；变体族＝T 工厂 78（余三 81）／
  T 插体 64 条 ret 0xc 形（余三 89 条 Insert(node,hash) 形）／查 50（T·T2）vs 42
  （CB·CL）／ensure 53 vs 59／惰建 36 vs 53。
- ㊴ 标签站普查：10 家族 tag 各恰 4 站＝40 站全表钉（轮 70 三带 27 站订正＝带界
  [0x6f1a0400,0x6f1a5a00) 外 13 站）；TSHashObject/TSHashTable 伴生 tag 五件零推站。
- ㊵ 全库口径：$TSExplicitList@ 数组 tag 全库 156 个＝模板全库实例化广布；**串/表域
  家族＝锚定四元素**；其余 152 实例化属其他子系统域（不逐体）＝普查口径闭合。
- ㊱ ㊶ EH funclet twins：dtor funclet 四组（T/T2/CB/CL 各 {→框析构／→thunk→容器
  清理}）＋CB/CL thunk 4000/4010 原始字节（E9→3ef0/3f70）＋entry-vt naked 初始化
  双桩 [fc40,fc60)/[fc60,fc93)（fc8c 装 vt 0x6f964d5c）＋框析构族 22 条×5
  （fca0/1a10 在档＋3e20/3e60/42e0 新钉）＋T-take funclet 箱 0e70。
- ㊷ 孤体子图：{0150·08f0·0950·2160·2d60·5cb0·5d40·45e0} E8/E9/dword 三通道全零
  ＋单站下游六体（0730/2b60/59d0/5a80/6060/60e0 各恰 1 直调）；CMemBlock 终局＝
  NTempest 全局内存基建（6fa0 E8 恰 65 站全库／6ff0 恰 2 站 0x6f88c5xx）＝非串/表
  静态表（vt 簇第 6 件＝rdata 邻接归位）。

## 未决项（沿留移交·轮 73 起）

1. 0x6fbe4054/407c 逐站体级（含 4054/407c 释放体孤段体界〔imm 三站宿主体未逐〕、
   [431d,43a0) naked 区逐体）＝串/表域按需（轮 71 沿留②维持）。
2. 6b00/6b50 语义正名＋4020/40b0 裸助体语义＝串/表域按需。
3. 静态 float 0x6fbe4018 读面＝按需；T2 两段舞步执行级对拍＝串/表域按需；
   dtor 其余 caller 宿主体级＝串/表域按需（R71 沿留③④⑤接转）。
4. 轮 69/70 沿留原样接转（FUN_6f13c6f5 容器真界＝模型域／父类布局层间关系＝串/表域
   ／FUN_6f133580 记录基节类归属＝枚举域／轮 61 勘误候选三件＝e0336·e0250 归属窗）。
5. 孤体子图运行期判别（死代码 vs 间接面）＝运行期他机。
6. TSExplicitList 其余 152 实例化＝各子系统域（非音频 串/表域，不领）。

## 验证结果（实际输出）

- 探针 evidence/parsers/probe_audio_tail71_ev.py：
  - 首跑 --write：`checks: 255 total, 4 red`——四红逐笔核真字节全为自身钉值缺陷：
    ①沿留①原文多写「轮 70 沿留①·」前缀（该前缀只在 e0281 侧，台账原文无）；
    ②T2 表清理体与摘链箱无分隔＝extent 钉误用（改 range 钉 [1bd0,1c60)＝47）；
    ③CL 表清理体含 ret 应闭于 [41d0,4260)（46→47）；④6fa0 caller 实数 65 非 66。
  - 修正后 --write：`WROTE evidence/summaries/audio-tail71-ev.txt (21 lines)
    sha256 245d98bbfc608b2f7495be9375f3da66fbb296d48f3bd6fb1ce1e47831854ee3`、
    `checks: 255 total, 0 red`；双跑同哈希。
  - --check 复跑：`summary_hash_match=True sha256 245d98bb…54ee3`、
    `checks: 256 total, 0 red`（256＝255＋summary_hash 检）。
- 全量未跑（多窗口令）；纯取证零 crates＝cargo 门不适用。
- 行尾守恒：e0281.md／台账 blob 纯 LF 尾追加；tr-audio.md LF 行数守恒 11 行 CR=0；
  探针/摘要/任务记录纯 LF。
- 共享档增量全部 BLOBFILE 自落位基点 94b9e2a8 HEAD blob 构造·显式 --base·提交前重 fetch。
