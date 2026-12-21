# RENDER-FUNCDOM8-EV 任务记录（render 台账 R314·2026-12-21·取证窗续棒）

## 目标
R311 节沿留②兑现＝off 0x8 同构形族域词（机读同构证书）＋ef00 系末端分派域词（尾韵布局位精确）。零桥 capstone＋Storm.dll PE 直读，零新 REA job，零码。

## 证据 ID / 依赖
- join 基：e0291 注记一百一十二〔R310 BODIES ef00/ORDER3/ORDER29〕/一百一十五〔R311 STATION_HOSTS/BODIES ef79〕探针 PIN ast 提取。
- 资源：testdata/WarcraftIIIFrozenThrone/Storm.dll（sha256 f8f519cf…e63eb 动前实跑一致）＋Game.dll e04d1716…0c3a 动前实跑一致。
- builder：.local/render-funcdom-ev-r299/{recon8.py,facts8.json,gen_probe8.py,build_blobs9.py,note118.txt,ledger314.txt,front314.txt}（不入仓）。

## 实现范围（落档不落码）
1. **off 0x8 同构形族证书**：5 宿主 {0x15008ed0 780B/203 ret0x14_cc·0x150148f0 141B/39 ret0x10_cc·0x15014980 147B/44 ret0xc_cc·0x15015f40 237B/63 ret0xc_cc·0x15016030 234B/62 ret8_cc} extent/sha256 live==PIN；字节模板骨架 {55 8b ec b8 <I1>·e8 <rel→ef00>·a1 <I2>} 逐位两两全等；模板参数仅三元 {I1 互异 5 值 {0x348c/0x3a84/0xb7e0/0x10518/0x49428}·rel32 五站同靶 ef00·I2 五宿主同槽 0x15049700＝共享全局槽机读}；+8 站 call ef00×5 live 复验；尾清理形五宿主互异；宿主 0 ff15 IAT 站 18 枚（族内唯一）；other E8 {8/4/4/6/6}。
2. **ef00 系末端分派布局**：出站 10 站 {fae0×2/fb25×2/effd×2/efec/ef79/ind[ebp+0x14]×2}；双成功尾韵 {+0x66 ef79→+0x6b fb25→ret 0x14}＋{+0xd3 efec→+0xd8 fb25→ret 0x10}；双 EH 态关闭标记 @+0x5f/+0xcc；双守卫 @+0x79/+0xec；双 effd 条件分派 @+0x87/+0xf6；ORDER3/ORDER29 逐靶 join；ef79 内点体 live==PIN（131B·[ef79,effc) 恰至 ef00 体尾）；ef8d∈ORDER29 @ef79+0x20＝与 ef00+0x8d 同物理字节（双线性游标共读机读）。

## 生成期检查侧红勘正（两笔全检查侧·零机器读数改动）
1. 体头回扫误移 back 勘正＝PIN start 即体头·CC 前扫仅作 pre_cc 元数据（head_off=o-back 错位形）。
2. head8 字段约定对拍＝8 字节 16 hex（R311 同款）非注记 4 字节显示形。

## 验证结果
- probe_render_funcdom8_ev.py **80/80 SELF-CHECK ALL PASS**；--write 双跑＋--check 复跑同哈希 sha256 1d59bb103e72b97f827c8997576dfa6b3b2196b95c08381ff3bf2c23bee2b4cf；摘要 render-funcdom8-ev.txt 1873B 纯 LF；探针 32367B sha ebde9649792eb6c0c4a99c86fd9a3d3c0d9b02d5f8d45c5e00b22aced8ebc5cd。
- evidence_index_format 隔离树（isotree7）实测 6 passed 0 failed（HEAD 态＝4f99a788c 与本刀 EVIDENCE blob 形态双跑）。
- **全量未跑（多窗口令）**。

## 未决项 / 沿留（R315 起·按需域窗）
1. 同构族 I1 常量语义 {0x348c/0x3a84/0xb7e0/0x10518/0x49428}（体量类常量假设不猜）＝域窗/他机承。
2. 共享槽 0x15049700 静态值＋全库写方普查＝域窗另刀。
3. 同构族/尾韵业务语义域词＝域窗承（同构证书/布局位精确已闭合）。
4. R313 STORMTARG8 沿留①②③④⑤承原样（大件 4 件 own-body/中体 4 件 SEQ/newt9 54 靶宽谱甄别/ord＋IAT 槽域词）＋R312 FUNCDOM7 沿留①②③承原样＋R305/R304 及更早沿留承原样。

## 对账与纪律
- 开工 fetch HEAD==origin/main==7f547d1db1ca（本窗 R312 落库笔）；班中基点前移一笔 4f99a788c（RENDER-STORMTARG8-EV render 台账 R313＝注记一百一十七＝姊妹窗先落＝本窗让号改取 **R314＋注记一百一十八**〔㊱连环让号·三度撞号链 R310→R311→R313 全让〕）；提交前重 fetch＝origin/main==4f99a788c 已推远＝blob 构造基==提交基；R314/注记一百一十八/funcdom8 六处零占用现读核。
- 零 War3.exe 启动/attach/运行期探针；零视觉判读；零 unicorn/执行台；零 crates；零新 REA job；盘面他窗在途件零触碰（sdbhost20 系 M／audio-* plans ??／push_err 系 ??）。
- 共享档四件 BLOBFILE 自 HEAD blob（4f99a788c）构造·显式 --base；EVIDENCE cell6＝尾加段「；FUNCDOM8（R314）」格 125→140≤160（余量 20＝姊妹窗已迁 FUNCDOM2–5 段免再治理）·CR 397 守恒·恰一行差；e0291 注记一百一十八尾追加（一百一十七节 STORMTARG8 笔承原样零触碰）；台账第314轮节（R297–R313 在基零触碰）；tr-render 前沿 R314 置顶（动态锚〔R313 STORMTARG8 行〕1:1 前插·200→201）。
