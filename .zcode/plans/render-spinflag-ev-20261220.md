# 任务记录：RENDER-SPINFLAG-EV（render 台账 R260·纯取证零码·2026-12-20·同会话续棒）

## 目标

续棒令＝本窗 R259 节沿留移交现读第一优先未闭件＝①「锁单元 [esi+0] 自旋旗域全域读方谱（五单元基 dword 读写站普查·域窗按需）」兑现，并扩全 [U+4] CS 槽全文件静态引用谱。取证窗零码、零新 REA job、零 War3.exe 启动/attach/运行期探针、零视觉判读、零 unicorn/执行台、零 crates。沿留②（OsCall 六宿主＝battle 域 render 线不取）③（cx_6b0 运行期他机）不自取。

## 证据 ID 与资源依赖

- 主档：docs/evidence/e0291.md 新增 **取证注记四十一**（BLOBFILE 自 HEAD blob 纯 LF 尾追加）。
- 既档引用即闭：R259 注记四十（门 30 条 SEQ·[esi] 寄存器相对族＝自旋旗唯一访问者承载；imm32 13 站 census＝PIN_G 互窗 join）＋R249 B①（x_1a0/x_1b0 Leave 尾块对）＋R253（cnt_1c0 计数弹出体）＋R257 PIN（m1_81f0 seq off 0x20）＋e0328 R578（OsCall 六宿主 LeaveCS 7 站）＋e0067（FUN_6f161340 OsTcp.cpp 初始化链）＋R248/R249/R253/R257 committed PIN ast join。
- 目标二进制：testdata/WarcraftIIIFrozenThrone/Game.dll sha256 e04d1716…0c3a 动前实跑一致（S0 断言）。
- 零桥通道：PE 直读＋raw dword 扫描＋字节模式分类（无错位解码）＋最近序言回扫。

## 实现范围（取证面定谳）

- **主面① [U+0] 自旋旗静态直引零＝门独占域机读闭合**：五单元 {0x6fbe0c4c/0x6fbe2074/0x6fbdac08/0x6fbe349c/0x6fbe34e8} 基址全文件双通道扫描＝恰 13 命中全部 imm32 形（mov ecx,imm32 call-prep＝门实参）·内存操作数直读/直写 0 站·非 .text 零；prep 站集逐位 join R259 census（距 {+5 主形/+6 b04/+12 cfa}）＝自旋旗唯一访问者＝门 [esi] 寄存器相对族＝无第二写方无外部读方。
- **主面② [U+4] CS 槽全谱＝恰 13 站 push [imm32] 形·全为 LeaveCS（IAT 0x6f94e284）实参**：A 0x6fbe0c50×1（x_1a0·P249 join）＋B 0x6fbe2078×1（x_1b0·P249 join）＋C 0x6fbdac0c×2（cnt_1c0〔P253〕＋m1_81f0 off 0x20〔P257〕）＋D 0x6fbe34a0×7（OsCall 六宿主·e0328 R578 7 站配对＝直连×5／间隔×2〔mov [0x6fb684d8/84e4] 后 call〕）＋**E 0x6fbe34ec×2 0x6f160470/0x6f16156d 全库新钉**（宿主 0x6f160390 新钉＋FUN_6f161340＝e0067 join）＝非 .text 零。

## 账目（本窗文件）

- docs/evidence/e0291.md（取证注记四十一·PATH=blobfile）
- .zcode/plans/worldrender-parity-ledger.md（R260 节·PATH=blobfile）
- docs/tracks/tr-render.md（前沿 R260 置顶 1:1 前插·PATH=blobfile）
- docs/EVIDENCE.md（E-0291 行增补列合并瘦身一笔＋尾 token「；自旋旗谱（R260）」＝格 151→158≤160·行级字节替换·CR 守恒 397·PATH=blobfile）
- evidence/parsers/probe_render_spinflag_ev.py＋evidence/summaries/render-spinflag-ev.txt（新件·PATH=blobfile）
- 本任务记录（工作树形）
- 工作件留 .local/render-spinflag-ev-r260/（recon2/recon3/gen_probe2/blob_build2/facts2.json/blob×4/swap 日志）不入仓。

## 验证结果

- 探针 probe_render_spinflag_ev.py：**96/96 SELF-CHECK ALL PASS**；--write 双跑＋--check 复跑同哈希 sha256 44d7189397eb4a20bf48a2230e30955d11fcfbeb323584e7d47c216fdece1a5a（摘要 3545B 纯 LF；探针 18605B sha256 7d7d6a51d9a000f13dc8ea93d7341aea9a358daf6e3b56fd51b793242565a838）。PIN=builder（recon3→facts2.json→gen_probe2）机械读数注入零手抄（尾随字节 gen 期机读）；首跑 96/96 一次绿；P248/P249/P253/P257/R259 五 committed PIN ast 直读 join，零 PIN 值改动。
- evidence_index_format（EVIDENCE.md 触及·受保护 swap）：**6 passed 0 failed**（EXIT=0）；复原 worktree vs HEAD blob sha256 对拍 IDENTICAL（a0a659a6…＝FRONTGATE3 落库后基线互证）。
- 全量未跑〔多窗口令〕；纯取证零码刀无 cargo 行为面。

## 对账与班中基点

- 续棒令受理＝开工 fetch HEAD==origin/main==5bc992c53（R259 落库 2d26a09b9 后）＝台账末节现读第259轮＝取 R260；「第260轮」台账零占用；「取证注记四十一」零占用；件名谱 spinflag ls-files 零占用。
- **班中基点较 R259 落库前移四笔** {6906fe644＝HOTKEYTRIG battle R603（E-0335 行·与本面 E-0291 行异行零冲突）；5bc992c53＝TAKERPROT2 续棒 battle R604；40b6bd2d5＝TAKERPROT2 零行为收班笔（单任务记录零共享档）；a741e3684＝MENU-FRONTGATE3-EV menu R533（E-0271 行·与本面 E-0291 行异行零冲突）}＝本面零行为交集＝共享档 blob 自落位前一刻 HEAD blob（a741e3684）现读重建·显式 --base。
- 避让核：HOTKEYTRIG/TAKERPROT2/FRONTGATE3 三窗＝battle/menu 域与本面零交集；盘面他窗在途件（sdbhost20 两 M·audio-hitcc M·render-sdbhost20 M·q2sub ??·takerprot-w 记录 ??）零触碰零卷入。

## 未决项（沿留移交 R261 起）

①0x6f160390 宿主 own-body 逐句（OsTcp 链宿主新钉·域窗按需）；②h850 node 链自由链交织全模型（R258 沿留②承原样·链结构域窗）；③cx_6b0 孤置运行期可达性（承运行期他机）；④0x6f174d40 域外转发语义（R249 沿留承原样）；⑤OsCall 带六宿主 own-body（battle e0328 域·render 线不取）。
