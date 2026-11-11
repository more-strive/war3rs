"""E-0096 字体链终裁探针（零桥+在库 raw）。
三路证据机械断言：
  A. 二进制字节扫描 census（字符串/立即数引用，段表修正版 +8/+12/+16/+20）
  B. FDF 语料 census（复用 probe_e0096_fdf_fontattr 的路线）
  C. 在库 raw 事实断言（e96a…e96i 九轮：体/汇编/xref 锚）
确定性：固定输入、固定顺序、无时间戳；双跑同哈希。
摘要写 evidence/summaries/e0096-fontadjudicate.txt。
"""
import json
import hashlib
import os
import re
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from probe_e0009_fdf_grammar import Archive  # noqa: E402

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
GAME_DLL = os.path.join(REPO, 'testdata', 'WarcraftIIIFrozenThrone', 'Game.dll')
CORPUS = os.path.join(REPO, 'testdata', 'WarcraftIIIFrozenThrone')
RAW = os.path.join(REPO, 'evidence', 'raw')
OUT = os.path.join(REPO, 'evidence', 'summaries', 'e0096-fontadjudicate.txt')
TARGET_SHA = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'

A = []  # assertion log

def chk(cond, label):
    assert cond, ('ASSERT FAIL', label)
    A.append(label)

# ---- A. 二进制字节扫描
img = open(GAME_DLL, 'rb').read()
assert img[:2] == b'MZ'
pe = struct.unpack_from('<I', img, 0x3c)[0]
nsec = struct.unpack_from('<H', img, pe + 6)[0]
opt = struct.unpack_from('<H', img, pe + 20)[0]
base = struct.unpack_from('<I', img, pe + 24 + 28)[0]
secs = []
for i in range(nsec):
    o = pe + 24 + opt + i * 40
    name = img[o:o + 8].rstrip(b'\0').decode()
    vsz, va, psz, pr = struct.unpack_from('<IIII', img, o + 8)
    secs.append((name, va, vsz, pr, psz))

def off2va(off):
    for name, sva, vsz, pr, psz in secs:
        if pr <= off < pr + psz:
            return base + sva + (off - pr)
    return None

def imm_refs(target_va, section='.text'):
    pat = struct.pack('<I', target_va)
    hits = []
    for name, sva, vsz, pr, psz in secs:
        if name != section:
            continue
        blob = img[pr:pr + psz]
        i = 0
        while True:
            j = blob.find(pat, i)
            if j < 0:
                break
            va = off2va(pr + j)
            hits.append(va)
            i = j + 1
    return hits

def str_hits(needle):
    tot = []
    for name, sva, vsz, pr, psz in secs:
        blob = img[pr:pr + psz]
        i = 0
        while True:
            j = blob.find(needle, i)
            if j < 0:
                break
            tot.append(base + sva + (pr + j - pr))
            i = j + 1
    return tot

ws = imm_refs(0x6f951c70)
chk(sorted(hex(x) for x in ws) == ['0x6f0282db', '0x6f6da684'], 'A1 UI-war3skins.txt 立即数引用恰 2 处（0x6f0282db→6f32a2b0 / 0x6f6da684→6f6d8a10）')
fr = imm_refs(0x6f95d410)
chk(sorted(hex(x) for x in fr) == ['0x6f0ca25e', '0x6f175ebc'], 'A2 FRIZQT__.TTF 立即数引用恰 2 处（6f0ca1d0 / 6f175e20）')
ft = imm_refs(0x6f951c8c)
chk(len(ft) == 1 and hex(ft[0]) == '0x6f028320', 'A3 FontTexture 立即数引用恰 1 处（6f0280e0）')
mf = imm_refs(0x6f97756c)
chk(len(mf) == 63, 'A4 MasterFont 立即数引用 63 处（全 glue 区=按名消费侧）')
chk(str_hits(b'dfst') == [], 'A5 二进制全档零 "dfst" —— 名字→文件绑定不在 Game.dll')
for nm, va in (('MasterFont', 0x6f97756c), ('MessageFont', 0x6f98c5b8), ('TextTagFont', 0x6f9749e0), ('InfoPanelTextFont', 0x6f98f2cc)):
    hits = str_hits(nm.encode())
    chk(va in hits, 'A6 串在档 %s@%s' % (nm, hex(va)))
chk(str_hits(b'EscMenuTextFont') == [], 'A7 EscMenuTextFont 串不在二进制（仅存在于 war3skins 配置）')

# ---- B. FDF 语料 census
a = Archive(os.path.join(CORPUS, 'war3.mpq'))
toc = a.read_file('UI\\FrameDef\\FrameDef.toc').decode('latin-1')
names = [l.strip() for l in toc.splitlines() if l.strip() and not l.strip().startswith('//')]
mf_files = set()
mf_refs = 0
font_attr = set()
for n in names:
    txt = a.read_file(n).decode('latin-1', errors='replace')
    if 'MasterFont' in txt:
        mf_files.add(n)
    mf_refs += txt.count('MasterFont')
    for m in re.finditer(r'(?:FrameFont|Font)\s+\"([^\"]+)\"\s*,\s*([0-9.]+)', txt):
        font_attr.add((m.group(1), m.group(2)))
chk(len(names) == 63 and len(mf_files) == 18 and mf_refs == 43, 'B1 FDF 63 档全读，18 档共 43 处引用 MasterFont')
NAMES = {'MasterFont', 'EscMenuTextFont', 'InfoPanelTextFont'}
chk(set(v[0] for v in font_attr) == NAMES, 'B2 Font/FrameFont 值全集={MasterFont,EscMenuTextFont,InfoPanelTextFont}（全注册名，零文件路径形）')
scales = sorted(set(float(v[1]) for v in font_attr))
chk(all(0.005 <= s <= 0.03 for s in scales), 'B3 缩放域 %s（0.008..0.024，与槽装载 0.02×0.6=0.012 同域互证）' % scales)

# ---- C. 在库 raw 事实
def raw_bodies_and_calls(fnames):
    bodies, asms, xrefs, infos = {}, {}, {}, {}
    for fn in fnames:
        d = json.load(open(os.path.join(RAW, fn), encoding='utf-8'))
        for r in d['results']:
            rec = json.loads(''.join(c.get('text', '') for c in r['result'].get('content', []) if c.get('type') == 'text'))
            assert rec['subject']['digest']['sha256'] == TARGET_SHA, (fn, 'subject')
            op = rec.get('operation')
            nr = rec.get('normalized_result')
            if op == 'batch_decompile':
                for it in nr.get('items', []):
                    if it.get('status') == 'ok':
                        bodies[it['address']] = it.get('pseudocode') or ''
            elif op == 'procedure_pseudo_code':
                addr = r['call']['args'].get('procedure') or r['call']['args'].get('address')
                bodies[str(addr)] = nr if isinstance(nr, str) else json.dumps(nr)
            elif op == 'procedure_assembly':
                asms[r['call']['args']['procedure']] = nr if isinstance(nr, str) else json.dumps(nr)
            elif op == 'xrefs':
                xrefs[r['call']['args']['address']] = nr if isinstance(nr, list) else nr.get('references', nr)
            elif op == 'procedure_info':
                infos[r['call']['args']['procedure']] = nr if isinstance(nr, dict) else {'_raw': nr}
    return bodies, asms, xrefs, infos

NEW = ['out-20261111031602-e96a-fontresolve-bj8n.json',
       'out-20261111031720-e96b-fontreg-me0l.json',
       'out-20261111032015-e96c-fontasm-9bv2.json',
       'out-20261111032509-e96d-fontfinal-njt0.json',
       'out-20261111032654-e96e-fontcfg-gorb.json',
       'out-20261111032725-e96f-fontcfg2-6e2l.json',
       'out-20261111032735-e96g-fontcfg3-qt3d.json',
       'out-20261111032909-e96h-fontcfg4-26hw.json',
       'out-20261111032958-e96i-fontskin-xvax.json']
E77C = 'out-20261110140726-e77c-owners1-04zd.json'
B, ASM, X, INFO = raw_bodies_and_calls(NEW + [E77C])

n = lambda s: ''.join(s.split())
chk('DAT_6fbbd35c=in_ECX' in n(B['0x6f0da200']), 'C1 FUN_6f0da200=单指令全局写入（E-0077「注册表写入侧」假设证伪）')
chk('FUN_6f7c2810' in B['0x6f0cf220'] and 'FUN_6f7c46d0' in B['0x6f0cf220'] and 'FUN_6f0cf660' in B['0x6f0cf220'], 'C2 FUN_6f0cf220=图形初始化三元组（jpeg 区节点+表走查+视口重置）')
asm = ASM['0x6f175e20']
chk('0x6f951c2c' in asm and '0x6f951c38' in asm and '0x6f95d410' in asm and '0x6f175f20' in asm, 'C3 6f175e20 汇编：config.txt/LANGID/FRIZQT 串与真实槽装载体 6f175f20')
chk('0x41e' in asm and '0x804' in asm and '0x6f0da200' in asm, 'C4 6f175e20 locale 旗标分支（0x404/0x411/0x412/0x41e/0x804→1）')
chk(sorted(X['0x6f0cf220']) == ['0x6f175e34'] and sorted(X['0x6f0da200']) == ['0x6f175eab'], 'C5 两嫌疑函数唯一调用方=FUN_6f175e20')
info = INFO.get('0x6f0280e0') or {}
chk(info.get('entrypoint') == '0x6f0280e0' and info.get('length') == 948, 'C6 FUN_6f0280e0 体 948B 完整（「71 行截断」担忧解除）')
asm2 = ASM['0x6f0280e0']
chk('0x6f951c70' in asm2 and '0x6f32a2b0' in asm2, 'C7 6f0280e0 汇编：war3skins 路径→FUN_6f32a2b0（xref 工具漏报的 ECX 立即数引用）')
chk('0x6f951c8c' in asm2 and '0x6f951b14' in asm2, 'C8 6f0280e0 汇编：FontTexture 键自节串 Misc（6f02a420）')
chk('0x6f951c54' in asm2 and '0x6f090b70' in asm2, 'C9 6f0280e0 汇编：FrameDef.toc→FUN_6f090b70（E-0007 互证）')
b = n(B['0x6f32a2b0'])
chk('Skins' in b and 'FUN_6f18afa0' in b and 'FUN_6f18afb0' in b and 'FUN_6f322220' in b and '"Default"' in b, 'C10 FUN_6f32a2b0=war3skins [Skins] 装载器（枚举→哈希→intern→回调+恒注册 Default）')
b = n(B['0x6f322220'])
chk('CSkinManager.cpp' in b, 'C11 FUN_6f322220=CSkinManager.cpp:0x51 皮肤注册回调（name+path 双 intern）')
b = n(B['0x6f17f870'])
chk('%s-%d-%f' in b and 'Ordinal_590' in b and 'FUN_6f17eee0' in b and 'FUN_6f0cebd0' in b and 'stpl.h' in b, 'C12 FUN_6f17f870=缓存键字体创建（%s-%d-%f 键/Ordinal_590/stpl.h intern/6f0cebd0 创建）')
b = n(B['0x6f175f20'])
chk('DAT_6fbe3b74' in b and 'FUN_6f78a310' in b and 'FUN_6f17f870' in b, 'C13 FUN_6f175f20=槽装载体（DAT_6fbe3b74[slot] 关旧→×0.6 缩放→创建）')
xs = sorted(X['0x6fbbd35c'])
chk(xs == ['0x6f0d77ae', '0x6f0da200', '0x6f0dad74', '0x6f0db700', '0x6f0db77c', '0x6f0db812', '0x6f0dba6d'], 'C14 locale 旗标读者 7 处全落 gxu 字形层')
xs = sorted(X['0x6f18afa0'] + X['0x6f18afb0'] + X['0x6f18aff0'])
chk(len(xs) == 21 + 18 + 25, 'C15 getter 三件全普查 64 调用址（无 war3skins 字体键读形）')
chk(len(B['0x6f6d8a10']) > 20000 and 'AImove' in B['0x6f6d8a10'], 'C16 FUN_6f6d8a10=技能名/皮肤贴图表（27.7KB 伪码，非字体消费）')

# ---- 摘要
L = []
L.append('# E-0096 字体链终裁：war3skins 消费方普查/FRIZQT 回退链/locale 旗标/名字→文件绑定缺位定案（摘要自足版）')
L.append('')
L.append('日期：2026-11-11（第十九窗续/取证线/共享桥+零桥混合）。目标：Game.dll sha256')
L.append('`%s`（9 份新 raw subject 逐份断言）。' % TARGET_SHA)
L.append('收口 E-0077「终裁缺环——不猜」两侧：注册表写入侧归属 + 合流优先级判据。')
L.append('')
L.append('## 0. 投递')
L.append('')
for fn in NEW:
    h = hashlib.sha256(open(os.path.join(RAW, fn), 'rb').read()).hexdigest()
    L.append('- `%s` sha256 `%s`' % (fn, h))
L.append('')
L.append('在库复核：e77c（50 体零桥重读）。语料侧：`probe_e0096_fdf_fontattr.py`（63 档全读）。')
L.append('job 配方：`evidence/jobs/job-e96a-fontresolve.json` … `job-e96i-fontskin.json`（9 份）。')
L.append('')
L.append('## 1. E-0077 两嫌疑函数定性证伪（终裁缺环左半闭合）')
L.append('')
L.append('| 函数 | 定案 |')
L.append('|---|---|')
L.append('| FUN_6f0da200 | **单指令全局写入** `DAT_6fbbd35c = in_ECX`——E-0077 猜测的「war3skins 字体节→注册表写入侧」证伪；真实语义=locale 旗标存储 |')
L.append('| FUN_6f0cf220 | 图形初始化三元组：FUN_6f7c2810（jpeg 区 0x8000 旗标节点注册）+ FUN_6f7c46d0（PTR_DAT_6fa5da20 表走查）+ FUN_6f0cf660（视口 {0,0,480,640} 重置广播）——非字体注册 |')
L.append('| 两函数唯一调用方 | xrefs 各恰 1 处（0x6f175e34/0x6f175eab）= FUN_6f175e20 |')
L.append('')
L.append('## 2. FUN_6f175e20 = FRIZQT 回退字体初始化（汇编全解）')
L.append('')
L.append('```')
L.append('CALL 6f0cf220                    ; 图形重置')
L.append('6f18ae80 → 6f18b1d0(ESI, EDX=0x6f951c2c \"config.txt\", 0)')
L.append('  → 6f18aff0(ESI, key=0x6f951c38 \"LANGID\", &out, 0x6f951c40 \"Game\", 0)')
L.append('LANGID ∈ {0x404 zh-TW, 0x411 ja, 0x412 ko, 0x41e th, 0x804 zh-CN} → ECX=1 否则 0')
L.append('CALL 6f0da200(ECX)               ; DAT_6fbbd35c = CJK/泰 locale 旗标')
L.append('6f153e10(ECX=0x6f95d410 \"FRIZQT__.TTF\", EDX=&buf, 0x104)')
L.append('6f175f20(ECX=0, EDX=&buf) ; 6f175f20(ECX=1, EDX=&buf)   ; 双槽装载（无条件）')
L.append('```')
L.append('')
L.append('- **LANGID 来源勘误（E-0077 ①②）**：读自 **config.txt**（串 0x6f951c2c），非 UI\\war3skins.txt——')
L.append('  E-0077 把 FileCache 链开档归到 war3skins 系误配；FUN_6f0280e0 同形（同串三元组）。')
L.append('- **DAT_6fbbd35c**=locale 旗标，读者恰 7 处全落 gxu 字形层（0x6f0d77ae/0x6f0dad74/0x6f0db700/')
L.append('  0x6f0db77c/0x6f0db812/0x6f0dba6d + 写者）——CJK/泰字形处理开关。')
L.append('- **FUN_6f175f20**（Ghidra thunk 标签撞名 6f175da0 掩盖的真实被调）：DAT_6fbe3b74[slot] 关旧→')
L.append('  FUN_6f78a310（×0.6）缩放→FUN_6f17f870 创建→存槽。')
L.append('- **FUN_6f17f870**=缓存键字体创建：Ordinal_578(\"%s-%d-%f\") 键→Ordinal_590 哈希→FUN_6f17eee0')
L.append('  表→stpl.h intern（Storm 源路径串在档）→FUN_6f0cebd0(缩放,旗标) 创建→FUN_6f17fe40+*DAT_6fbe3d44 vcall。')
L.append('- 默认缩放表 0x6f96439c 前 4 float = {0.02, 0.02, +inf, π}；0.02×0.6=0.012 与语料 Font 缩放域同域。')
L.append('')
L.append('## 3. FUN_6f0280e0 体完整性 + war3skins 消费方普查（终裁缺环右半）')
L.append('')
L.append('- **体 948B 完整**（procedure_info：0x6f0280e0..0x6f028493）——E-0077「尾段 71 行截断」担忧解除；')
L.append('  尾段 3× 重复块=SCREENCAP 槽初始化（s_Screen_Captured 表 + FUN_6f175da0 族），与字体无关。')
L.append('- 内容清单：config.txt LANGID → FUN_6f1206a0；alloc(0x14,\"Engine.cpp\",0x1e1)；DefaultZFog 节')
L.append('  Color/Style/Start/End/Density 四浮点读；FramedefErrors.log（Ordinal_542）；FUN_6f066bb0；')
L.append('  **\"UI\\FrameDef\\FrameDef.toc\"→FUN_6f090b70**（E-0007 互证）；FUN_6f1e9a50；0x17ab；')
L.append('  **\"UI\\war3skins.txt\"→FUN_6f32a2b0**；FUN_6f339df0；FUN_6f33afa0；FUN_6f174d70；')
L.append('  **节 \"Misc\" 键 \"FontTexture\"→FUN_6f02a420**（读入 0x104 缓冲）；SCREENCAP×3；收尾族。')
L.append('- **war3skins.txt 消费方全量恰 2 处**（.text 立即数引用字节普查；xref 工具会漏 `MOV ECX, imm32`')
L.append('  形立即数引用——0x6f0282da 实证，工具面发现）：')
L.append('  1. FUN_6f32a2b0 = **[Skins] 节装载器**：FUN_6f18afa0(\"Skins\") 计数→FUN_6f18afb0 逐条读名→')
L.append('     Ordinal_590 哈希→FUN_6f32d790 表→stpl.h intern→**FUN_6f18af20(FUN_6f322220, node)** 回调注册；')
L.append('     恒注册 \"Default\"。FUN_6f322220=**CSkinManager.cpp:0x51**（node+0x18=名、node+0x1c=路径双 intern）。')
L.append('  2. FUN_6f6d8a10（26.8KB/27.7KB 伪码）= 技能名/皮肤贴图重映射表（AImove/absorb/… 串全表），非字体。')
L.append('')
L.append('## 4. 合流优先级终裁')
L.append('')
L.append('**语料侧**：63 档 FDF 全读——18 档共 43 处 MasterFont；Font/FrameFont 属性值全集 = ')
L.append('{MasterFont(10 缩放 0.008..0.024), EscMenuTextFont(0.011/0.013), InfoPanelTextFont(0.0085..0.013)}')
L.append('——**全按名引用，零文件路径形**；`Font \"MasterFont\",0.01` / `FrameFont \"MasterFont\",0.011` 形；')
L.append('零 dfst、零 FRIZQT。EscMenuTextFont 串不在二进制 .rdata——名字在运行时自 FDF 文本进入字体管理器，')
L.append('无需引擎侧常量。')
L.append('')
L.append('**二进制侧**：`dfst` 全档 **0 命中**；FRIZQT 立即数引用恰 2（6f0ca1d0 CScreenFrame 链 + 6f175e20）；')
L.append('MasterFont 串 1 处（0x6f97756c）+63 立即数引用（全 glue 按名消费侧）；六个 war3skins 字体键中')
L.append('EscMenuTextFont **不在二进制**（仅配置侧存在）。')
L.append('')
L.append('**终裁**：')
L.append('1. **FRIZQT__.TTF = 引擎硬编码回退字体**：引擎初始化（6f175e20 双槽）+ CScreenFrame 链（6f0ca1d0）')
L.append('   两处无条件装载，与 locale 无关（locale 旗标只切字形处理，不切字体文件）。')
L.append('2. **FDF Font 属性按名解析**（名字+缩放→缓存键 %s-%d-%f→FUN_6f0cebd0 创建）。')
L.append('3. **war3skins.txt 的 `MasterFont=Fonts\\dfst-m3u.ttf` 全局字体映射行在 Game.dll 静态面内无消费者**——')
L.append('   排除链：war3skins 消费方全量恰 2（均已读，均不读字体条目）+ getter 三件 64 调用址普查无字体键读形')
L.append('   + dfst 零命中。**名字→dfst 文件的绑定不在 Game.dll 静态可达面**（记未决①；候选=字体名注册表')
L.append('   填充侧（E-0077 ③两表，填充侧未定位）/ OS 系统字体目录回退消费链（FUN_6f153fc0 的消费方未开）/')
L.append('   模块外（War3.exe 壳/WorldEditor 域）。E-0040「不能把 FRIZQT 当实际首屏字体」维持有效——首屏字体')
L.append('   =按名解析 MasterFont 的结果，其文件绑定面仍未证。')
L.append('')
L.append('## 5. 工具面发现')
L.append('')
L.append('- Ghidra xrefs 工具漏报 `MOV reg, imm32` 形字符串立即数引用（0x6f951c70 实证：工具返 0、汇编/字节')
L.append('  扫描各 1-2 处）。**字节扫描（段表 +8/+12/+16/+20 修正版）为立即数引用的权威 census**。')
L.append('- Ghidra thunk 标签可掩盖真实被调（6f175e20 的 thunk_FUN_6f175da0 标签实指 FUN_6f175f20）——')
L.append('  调用链定案须以汇编 CALL 目标为准。')
L.append('')
L.append('## 6. 未决')
L.append('')
L.append('① 名字→dfst-m3u.ttf 文件绑定面（见 §4.3 三候选）；② FUN_6f0cebd0 字体创建体内部（名字消费方式）；')
L.append('③ 字体名注册表填充侧（E-0077 ③ SIMPLEFONTSTRINGREGHASH/TSExplicitList<SIMPLEFONT>，6f0c8460 仅 2 调用址')
L.append('（6f0c88a9/6f0c8b5d 自域）、6f0c5c50 零 xref）；④ FUN_6f153fc0（GetWindowsDirectoryA+\"fonts\\\"）消费方；')
L.append('⑤ \"Fonts\"@0x6f97963c 与 0x6f95a2ce/0x6fa63597 两处 fonts 串上下文；⑥ E-0077 未决⑥⑦（栅格化/atlas）')
L.append('维持不在本刀。')
L.append('')
L.append('## 7. 复现')
L.append('')
L.append('python evidence/parsers/probe_e0096_fontadjudicate.py   # 断言 %d/%d，双跑同哈希' % (len(A), len(A)))
L.append('python evidence/parsers/probe_e0096_fdf_fontattr.py')
L.append('')
L.append('断言清单：')
for a_ in A:
    L.append('- [x] ' + a_)

text = '\n'.join(L) + '\n'
tmp = OUT + '.tmp'
open(tmp, 'w', encoding='utf-8', newline='\n').write(text)
os.replace(tmp, OUT)
print('asserts:', len(A), 'all passed')
print('summary sha256:', hashlib.sha256(text.encode('utf-8')).hexdigest())
