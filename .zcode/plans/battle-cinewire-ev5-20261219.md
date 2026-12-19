# 任务记录：BATTLE-CINEWIRE-EV5（battle 台账·纯取证零码）

## 目标
消费 battle 台账 R570 节沿留移交①②③④（前棒 sess_67e71314＝BATTLE-CINEWIRE-EV4 续棒二已收班于 d7e6772ab＋9c2f8e3eb）：①28 站接收者类名深归属（列表项/局部对象通道）②FUN_6f2e7a00 入场包装深面（CModelCinematic 装载链·e0191 OpenCinematic 支语境）③0x6f39f920 微分派体 [ecx+0x730] 域语义与宿主归属 ④0x6f0bf4f0 尾跳靶与 0x6f0b4230 禁用态。零 REA job（零桥 capstone＋PE 直读）、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 crates 触碰。

## 证据 ID 与资源/REA 依赖
- 消费 join 面：e0004/e0124/e0125/e0177（入场包装链）、e0192 事实④（SaveGamePanel 16 case 表＋case0xd 行＋case0 host＋case0xc join）、e0191（OpenCinematic 支语境＋0x6f2c0920 取屏原语）、e0255 事实⑤（slot66 选面体 extent 191 条）、e0333（slot66 调用谱 E8 11/E9 2/dword 42 全 vt 槽）、e0101（CControl 活档槽值）、e0315②④（CPopupMenu 主表 0x6f95c358＋CloseMenu 0x6f0b3f80＋箭头帧 +0x1e8）、e0246（0x6f3b23a0 census 沿留点＝本刀消费）、e0152（多类共偏母本）、R569/R570（dispatch34 28 站谱＋3/28 vt 绑定宿主）、R571 alloc 原语 FUN_6f120628。
- 目标二进制：testdata/WarcraftIIIFrozenThrone/Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a（探针 S0 动前实跑一致）。

## 实现范围（全部机读新钉）
- 面①：dispatch34 复钉恰 28 站零漂移；逐站 definer/base 源回溯（backscan 入口解码 24 站＋cc 界续走 4 站联合解析）＝五通道谱 {THIS-DIRECT 14/THIS-ENTRY-REG 4/MEMBER-CHAIN 8/GLOBAL 1/ARRAY-INDEX 1}；列表项通道恰 1 站（0x6f74f72b [eax+esi*4]）＋FRAME 局部/栈通道零站＝R570 点名两通道清账；接收者类名机读闭合 3 站＝vt 绑定 join 三站 receiver=this＝接收者类=宿主类定谳（COsStaticText slot6/CNetGlueGameSetup slot3/Net::NetProviderLOOP slot25）。
- 面②：FUN_6f2e7a00 own-body 87 条 [0x6f2e7a00,0x6f2e7b17) ret 全 SEQ；全形装载链（取屏 0x6f2c0920→[edi+0x1a8] 惰性门→alloc(0x3ec,全路径串,0x16e,0)→0x6f120628→ctor 0x6f2a81b0→存站→0x6f0bd8a0 装配双站 ±0.1176f→屏 vt+0x18→尾调 0x6f2ee020）；'D:\…\Glue/CGlueMgr.cpp' 76B 全路径串实读（e0177 锚坐实）；callers E8 恰 2 {0x6f1c2a6d/0x6f2ec52a}＝e0124 双 host 线性包含机证。
- 面③：0x6f39f920 宿主归属＝E8 恰 1 {0x6f3a002b}＋dword refs 零＝非 vt 成员＝e0192 case0xd 臂站；模式 setter FUN_6f3b23a0 [0x6f3b23a0,0x6f3b276c) 241 条 SEQ（读站＋五 store 站＋五帧隐带）；callers E8 恰 7 站宿主谱（0x6f39f270＝case0 join）；清零写方 0x6f395481 379 条 ret 8（'EscMenuSaveLoadContainer'/'EscMenuOverwriteContainer' 名锚）；读站族 {0x6f3a1e09/0x6f3a5b23}；全域 +0x730 census 恰 21 站＝域内 10＋异类共偏 11（E-0152 再证）。
- 面④：0x6f0bf4f0＝CControl::slot66（e0255 191 条复钉＋e0333 E8 11/E9 2 join）；E9 两站 backscan 盲区假宿主 0x6f0b41a6＝真宿主 0x6f0b4230 分体；dword 42 全 slot66 槽＝42 类继承扇出全表（vt 0x6f95cbf4 COL .?AVCControl@@＋活档 8 槽值 e0101 join）；0x6f0b4230＝CPopupMenu::slot66 分体定谳（无缝边界字节＋22 条 SEQ＋CloseMenu/vt+0xd0 隐/vt+0xd4 显语义）＝**勘正 R570『0x6f0b41a0 68 条 own-body 尾跳』＝真体 46 条封体@0x6f0b422d·尾跳属分体两臂**（历史节原文不回改·本节登记）；vt 双绑定 {CPopupMenu（e0315④ join）＋CGluePopupMenuWar3＝新类名首钉}＋callers 双零＝纯 vt 虚成员。

## 未决项（沿留移交 R574 起）
①FUN_6f2ee020 装载体 own-body（装载链下层域窗）②0x6f3b23a0 五 store 臂逐臂模式值与五帧业务名（SaveGamePanel 模式域窗）③0x6fbc5420 全局单例类名与构造点（GLOBAL 通道域窗）④CGluePopupMenuWar3 类域深面（glue 屏带域窗）⑤0x6f74f630 列表项元素类名（ARRAY-INDEX 通道域窗）。THIS 通道余 15 站宿主类静态未归属沿留维持。

## 验证结果（实际输出）
- 探针 evidence/parsers/probe_e0328_smfwrite_ev36.py：**140 PASS / 0 FAIL**；`--write` 双跑＋`--check` 复跑三跑同哈希 sha256 3b9d77181ed3f7fd240e8faa286acae2cbb1b52819b0d7bd441bff5c91ef90a5（摘要 6169B 纯 LF；探针 sha256 e0bfb33ea68826b7f11409689155ec2d48c53cdd627397f985cf42642a1a4a6a 54966B）。
- SEQ 块 builder 机械生成零手抄（recon1-4 侦察→gen_ev36.py 全量现读二进制产 ev36.json→build_probe36.py 占位注入；生成期自检红五笔全检查侧：recon1 f-string 格式错/caller 宿主回扫盲区假宿主 0x6f1c2090〔0x6f1c2a10 线性包含改判〕/E9 站盲区假宿主 0x6f0b41a6〔真宿主 0x6f0b4230〕/SETIDX stop1 停早退臂改 46+22 切分/json import 缺失——机器读数为准改模板零钉值改动）。
- 索引回归：未触及 EVIDENCE.md 行结构断言外的 cargo 面——纯取证零 crates，cargo 门不适用；**全量未跑（多窗口令）**。
- 对账：调度基点 0cdfad77e＝班中基点前移四笔 {f19502986 menu R508＋824ce6c7f render docs＋92de50c00 battle R572（CINEGATE-EV5 续棒·R571 沿留五件·与本面零交集·先落库保号＝本窗让号改取 R573/增补四十八）＋4f4a3e898 render}；「第573轮」pickaxe 全库零命中；四件面 virgin 复核成立；盘面他窗在途件（render sdbhost20 两 M＋q2band4 两 ??）零触碰零卷入；sentinel clean。

## 续笔：R575 续棒（本窗续做 R573 节沿留移交①-⑤·2026-12-19 晚）

- 目标：续做本窗 R573 节沿留移交①0x6f2ee020 装载体②0x6f3b23a0 五帧业务名③0x6fbc5420 单例类名④CGluePopupMenuWar3 深面⑤0x6f74f630 元素类名。
- 证据 ID：面①e0124 e124a（语义 join）/面②e0192＋e0246（R573 own-body provenance）/面③e0139＋e0056＋e0022＋e0106（设备单例域与链 join）/面④**e0108 事实①家族总表＋e0325 事实㉝（跨线 join＝勘正 R573『新类名首钉』注记·menu 线既档在先）**/面⑤e0298（声音发射器族域 join）。
- 实现范围（机读新钉）：①REG98 98 条 SEQ＋PrefetchList/Sounds 双串锚＋GetTickCount 站＋callers 恰 1；②12 建帧站全串实读＋五模式按钮帧槽 {+0x5a4=SaveOnly/+0x5a8=LoadOnly/+0x5ac=SaveAndLoad/+0x5b0=OverwriteOnly/+0x5b4=DeleteOnly}＋辅助帧 {SaveGameFileEditBox/OverwriteMessageText/DeleteMessageText/FileListFrame}＋五臂 edi 源＝0x6f0bd7c0（SetPoint wrapper）/0x6f09c760（按名查帧）＝语义精化『模式→帧绑定切换器』；③CGxDeviceOpenGl COL 定谳（真 ctor 0x6f0e8630 SEQ 42·[esi]=0x6f95d960）＋双工厂参带＋总装 74 条含单例安装写站 0x6f0e2fbd＋caps 宿主 0x6f0e2da0＋getter/gamma thunk SEQ 复钉＋refs 90；④68 槽对拍覆写集 {slot1/34/35}＋次表 9 槽覆写 {次[2]}＋vt 写站恰 2＋ctor A 0x6f2887c0 SEQ 15（基构造 0x6f0b37d0＝e0315④ join）＋dtor 前奏 B 0x6f2899f0 SEQ 16（'delete' 释放＋尾跳 0x6f0b3aa0）；⑤own-body 115 条复钉＋数组元素链七站＋caller 恰 1＝0x6f74f2d0（e0298 join）＋元素类名静态不收敛登记。
- 验证：探针 evidence/parsers/probe_e0328_smfwrite_ev37.py 138 PASS / 0 FAIL；--write 双跑＋--check 三跑同哈希 sha256 6d45c67f83452cfe12a7f83b274ed426bd834094a13474af96fc4727ae526046（摘要 5212B 纯 LF·探针 sha256 1ef61e3a92b8e70fca9898ce7e2e626ca56537c482c050e54a9c69929f5a9ba6 46629B）。生成期自检红三笔全检查侧（F5 计数站手抄 6B＝机读 3B 勘正/名串 mov ecx,imm 传形/vt 写站判据 st+size==k+4 修正）。
- 对账：让号 R574→R575（3d0924c6b CINEGATE 续棒三先落库·R572 沿留面·零交集）；「第575轮」pickaxe 零命中；五件面 virgin 复核成立；**全量未跑（多窗口令）**。
- 未决（R576 起沿留）：①FUN_6f0e80f0 D3D 后端 ctor ②0x6f09c760 查帧原语全形＋计数域 ③slot1/34/35 覆写体 own-body 三件 ④0x6f74f630 数组元素构造点 ⑤0x6f2899f0 dtor 前奏 B caller 链与 [esi+0x1f8] 域语义。

## 续笔二：R576 续棒二（R575 节沿留移交①-⑤·本会话续棒到限刀·2026-12-19 深夜）

- 目标：续做 R575 节沿留移交①FUN_6f0e80f0 D3D 后端 ctor②0x6f09c760 查帧原语全形＋计数域③slot1/34/35 覆写体三件④0x6f74f630 数组元素构造点⑤0x6f2899f0 caller 链与 [esi+0x1f8] 域语义。
- 证据 ID：面①e0106（『他类设备变体嫌疑，未开』＝本刀开档）＋e0139 未决②（d3d9 连线未证＝本刀闭合）/面②e0325 事实㉖＋勘正2＋e0061＋e0055（快捷键注册链 join＝**勘正 R575『按名查帧原语』注记**）/面③面⑤e0328 增补五十自引/面④e0298（宿主类 join）。
- 实现范围（机读新钉）：①CGxDeviceD3d ctor own-body 71 条 SEQ＋COL '.?AVCGxDeviceD3d@@' 定谳＋工厂 tag 'CGxDeviceD3d\CGxDeviceD3d.cpp' 实读＋d3d9.dll/Direct3DCreate9 push 站 {0x6f0ec536/0x6f0ec553}＝e0139 未决②闭合＝设备单例双后端类名全闭；②0x6f09c760 own-body 40 条 SEQ＋站链九枚（门/desc4+0x14/查重/插入 0x6f09a670·e0061+e0325 join）＋容器 COL '.?AV?$TSHashTable@USHORTCUTREGNODE@@VHASHKEY_NONE@@@@' 坐实；③slot1 0x6f28abf0 18 条 SEQ＝scalar deleting dtor＋slot34 13 条（基 0x6f0beac0→+0x1f8 门→尾跳 0x6f29f460）＋slot35 6 条（基 0x6f0beb10→尾跳 0x6f292290）＋E9 caller 次表[2] 体域；⑤0x6f2899f0 caller 恰 1＝slot1 体闭环＋[esi+0x1f8]＝glue 屏带共偏域（41 站普查·float 13 枚·本类两站）；④0x6f74f2d0＝CDoodads vt slot87（COL '.?AVCDoodads@@' 定谳·e0298 join）＝元素链接收者类坐实＋vt imm 站恰 0＝构造点静态不收敛机证。
- 验证：探针 evidence/parsers/probe_e0328_smfwrite_ev38.py 62 PASS / 0 FAIL；--write 双跑＋--check 三跑同哈希 sha256 35332180508a72d2f29e8e7142341a42ce0cc843f214aedd38acda3143d7284f（摘要 3351B 纯 LF·探针 sha256 229383ad02e04e12f210ca83e4821ec327c459080b034efeb95d96a23cc53c6a 27225B）。生成期自检红五笔全检查侧（F1 vt 站址两度手推错位＝SEQ 真值勘正/F2 desc 存站手抄 6B＝disp8 3B 机读勘正/F5 census 截断漏 29 站＝真值 41 重钉等）。
- 对账：R576 零撞号（「第576轮」pickaxe 零命中）；落位期基点两度前移（menu R509/R510＋render R238/R239·零行交集）＝evidence blob 自新 HEAD 重建防陈旧基回滚；**全量未跑（多窗口令）**。
- 未决（R577 起沿留）：①CGxDevice 双后端 ctor 清零带字段语义②slot34/35 尾跳靶 own-body③快捷键注册链三 callee own-body④0x6f74f2d0 体 202 条全形⑤次表[2] 覆写体 0x6f28a325 own-body。
- 本会话续棒到限（第 2 次）：R573→R575→R576 三刀连落，后续面归新窗。
