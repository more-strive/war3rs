# probe_e0114_semantics.py — E-0114 屏级逐事件号处理器语义首刀（MainMenu+OptionsMenu）
# 确定性探针：零桥+共享桥 raw 消费，产出 evidence/summaries/e0114-screen-event-semantics.txt
# 输入全部为仓库内文件；输出确定性（双跑同 sha256）。
# v1 2026-11-11 并行窗丙
import json, re, hashlib, sys, os

try:
    sys.stdout.reconfigure(encoding='utf-8', errors='replace')
except Exception:
    pass

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))  # repo root
EV = os.path.join(ROOT, 'evidence')
TARGET_SHA = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'

RAW_S3_MENU   = 'out-20261110134420-e64b-overrides-4ljg.json'    # MainMenu slot3 0x6f2d2410 + slot21
RAW_S3_OPT    = 'out-20261110134412-e64a-overrides-nrdw.json'   # Options  slot3 0x6f296850 + slot21
RAW_HANDLERS_M = 'out-20261111081257-e114a-menu-handlers-kgxj.json'
RAW_HANDLERS_O = 'out-20261111081341-e114b-opt-handlers-42cm.json'
RAW_TAIL      = 'out-20261111082053-e114c-tail-helpers-auyx.json'
RAW_E102B     = 'out-20261111062446-e102b-fire-fn-y48k.json'    # FUN_6f2d9110/6f2cbb40/6f2cc960
RAW_E102C     = 'out-20261111063238-e102c-keyfns-ccvn.json'     # FUN_6f30fa20
RAW_CNIK      = 'out-20261110011810-client-filter-map-20261110-cnik.json'  # FUN_6f09ca50
SUM_E0102     = 'e0102-screen-events.txt'
SUM_E0008C    = 'e0008c-screentable.txt'
SUM_E0063     = 'e0063-callsites.txt'

S3_MENU_VA = 0x6f2d2410
S3_OPT_VA  = 0x6f296850
S21_MENU_VA = 0x6f2d78a0
S21_OPT_VA  = 0x6f297900

NTOTAL = [0]
fails = []
def check(cond, msg):
    NTOTAL[0] += 1
    if not cond:
        fails.append(msg)
    return bool(cond)

def sha256(path):
    h = hashlib.sha256()
    with open(path, 'rb') as f:
        for b in iter(lambda: f.read(1 << 20), b''):
            h.update(b)
    return h.hexdigest()

def load_raw(name):
    return json.load(open(os.path.join(EV, 'raw', name), encoding='utf-8'))

def raw_bodies(name):
    """{addr_lower: pseudocode} — 兼容 procedure_pseudo_code 与 batch_decompile 两种结果形状"""
    d = load_raw(name)
    out = {}
    ok_subject = False
    for r in d.get('results', []):
        res = r.get('result') or {}
        content = res.get('content', [])
        check(not any(isinstance(c, dict) and c.get('type') == 'error' for c in content),
              '%s: content error entry' % name)
        txt = ''.join(c.get('text', '') for c in content if isinstance(c, dict))
        if not txt.strip():
            continue
        inner = json.loads(txt)
        subj = (inner.get('subject') or {}).get('digest', {}).get('sha256')
        if subj:
            check(subj == TARGET_SHA, '%s: subject sha256 mismatch' % name)
            ok_subject = True
        nr = inner.get('normalized_result')
        if isinstance(nr, str):
            addr = r['call']['args'].get('procedure', '').lower()
            if addr:
                out[addr] = nr
        elif isinstance(nr, dict) and 'items' in nr:
            for it in nr['items']:
                a = it.get('address', '').lower()
                pc = it.get('pseudocode') or ''
                if it.get('status') == 'ok' and pc.strip():
                    out[a] = pc
                else:
                    check(False, '%s: item %s status=%s' % (name, a, it.get('status')))
    check(ok_subject, '%s: no subject assertion found' % name)
    return out

# ---------- 1. 载入 slot3/slot21 体 ----------
b_s3_menu = raw_bodies(RAW_S3_MENU).get(hex(S3_MENU_VA))
b_s3_opt  = raw_bodies(RAW_S3_OPT).get(hex(S3_OPT_VA))
b_s21_menu = raw_bodies(RAW_S3_MENU).get(hex(S21_MENU_VA))
b_s21_opt  = raw_bodies(RAW_S3_OPT).get(hex(S21_OPT_VA))
check(bool(b_s3_menu), 'MainMenu slot3 body missing')
check(bool(b_s3_opt), 'Options slot3 body missing')
check(bool(b_s21_menu), 'MainMenu slot21 body missing')
check(bool(b_s21_opt), 'Options slot21 body missing')

def parse_cases(body):
    """→ {case:int: 段文本}；共享 label（case X: 后紧跟 case Y:）空段向前取下一段"""
    spans = []
    ms = list(re.finditer(r'case (0x[0-9a-fA-F]+|\d+):', body))
    for i, m in enumerate(ms):
        val = int(m.group(1), 0)
        end = ms[i + 1].start() if i + 1 < len(ms) else len(body)
        spans.append((val, body[m.end():end]))
    segs = {}
    for idx, (val, seg) in enumerate(spans):
        while not seg.strip() and idx + 1 < len(spans):
            idx += 1
            seg = spans[idx][1]
        segs.setdefault(val, seg)
    return segs

menu_cases = parse_cases(b_s3_menu)
opt_cases = parse_cases(b_s3_opt)

check(len(menu_cases) == 34, 'MainMenu case count=%d expect 34' % len(menu_cases))
check(sorted(menu_cases) == list(range(0x22)), 'MainMenu case set != [0..0x21]')
check(len(opt_cases) == 24, 'Options case count=%d expect 24' % len(opt_cases))
check(sorted(opt_cases) == [c for c in range(0x19) if c != 5], 'Options case set != 0..0x18\\{5}')

def first_fun(seg):
    m = re.search(r'FUN_([0-9a-fA-F]{8})', seg)
    return m.group(1).lower() if m else None

menu_handler = {c: first_fun(s) for c, s in menu_cases.items()}
opt_handler = {c: first_fun(s) for c, s in opt_cases.items()}

# 逐 case 首调处理器表（与 slot3 体逐分支对合；None=体内无 FUN_ 调用=纯内联全局写）
MENU_EXPECT = {
    0x00: '6f2e4470', 0x01: '6f2c8120', 0x02: '6f2dac00', 0x03: '6f2d9110',
    0x04: '6f2e4470', 0x05: '6f2cdac0', 0x06: '6f2d8610', 0x07: '6f2da7a0',
    0x08: '6f2da7f0', 0x09: '6f2da7b0', 0x0a: '6f2da7d0', 0x0b: '6f2da7c0',
    0x0c: '6f057820', 0x0d: '6f2dae80', 0x0e: '6f2c6450', 0x0f: '6f2e5ae0',
    0x10: '6f2af360', 0x11: '6f2f1000', 0x12: '6f2dac00', 0x13: '6f2dabd0',
    0x14: '6f2cbb40', 0x15: '6f2d3c80', 0x16: '6f30fa20', 0x17: '6f2af170',
    0x18: '6f2f1560', 0x19: '6f2b46c0', 0x1a: '6f2b46c0', 0x1b: '6f2cc4d0',
    0x1c: '6f2cc960', 0x1d: '6f2dd8d0', 0x1e: '6f2cf190', 0x1f: '6f2cee20',
    0x20: '6f2cc8f0', 0x21: '6f2ce350',
}
OPT_EXPECT = {
    0x00: '6f296cf0', 0x01: '6f299420', 0x02: '6f298870', 0x03: '6f2982c0',
    0x04: '6f295c20', 0x06: '6f298240', 0x07: '6f298280', 0x08: '6f2986a0',
    0x09: '6f298700', 0x0a: '6f2986e0', 0x0b: '6f295bf0', 0x0c: '6f296d00',
    0x0d: '6f298630', 0x0e: '6f298fe0', 0x0f: '6f28c790', 0x10: None,
    0x11: '6f7c0e00', 0x12: '6f28c790', 0x13: '6f28c700', 0x14: None,
    0x15: '6f02a2f0', 0x16: '6f2e6520', 0x17: '6f2960d0', 0x18: '6f296100',
}
for c, h in MENU_EXPECT.items():
    check(menu_handler.get(c) == h, 'MainMenu case %#x handler=%s expect %s' % (c, menu_handler.get(c), h))
for c, h in OPT_EXPECT.items():
    check(opt_handler.get(c) == h, 'Options case %#x handler=%s expect %s' % (c, opt_handler.get(c), h))

# 共享 label 与落穿结构断言
check('case 0x12:' in b_s3_menu and 'case 2:' in b_s3_menu, 'MainMenu case2/0x12 labels')
seg_f = menu_cases[0x0f].rstrip()
check(seg_f.endswith('}') and '0x4ac' in seg_f and seg_f.count('return 1;') == 1,
      'MainMenu case 0xf fallthrough-to-0x1a shape')
check('case 0x14:' in b_s3_opt and 'case 0x10:' in b_s3_opt, 'Options case0x10/0x14 labels')
check('_DAT_6fb662e8 = _DAT_6fb662e8 | 1' in opt_cases[0x10], 'Options 0x10/0x14 SUSPEND write')
check('0x4b4' in menu_cases[0x0f], 'case 0xf stack-pop arg +0x4b4')

# ---------- 2. E-0102 事件表对合（三向） ----------
sum102 = open(os.path.join(EV, 'summaries', SUM_E0102), encoding='utf-8').read()
check(TARGET_SHA in sum102, 'e0102 summary lacks target sha')

def parse_b_section(txt, header):
    """→ (named{name:event}, direct[event,...])"""
    m = re.search(re.escape(header) + r'\n(.*?)(?=\n\s*\[\s*\d+\])', txt, re.S)
    assert m, header
    named, direct = {}, []
    for line in m.group(1).splitlines():
        lm = re.match(r'\s*(\w+)\s*=\s*(\d+)\s*$', line)
        dm = re.match(r'\s*<direct:([0-9a-f]+)>\s*=\s*(\S+?),', line)
        if lm:
            named[lm.group(1)] = int(lm.group(2))
        elif dm:
            direct.append(int(dm.group(2), 0))
    return named, direct

named_menu, direct_menu = parse_b_section(sum102, '[ 2] MainMenuFrame (s55=0x6f2be270)')
named_opt, direct_opt = parse_b_section(sum102, '[ 3] OptionsMenu (s55=0x6f2902c0)')
check(len(named_menu) == 8 and direct_menu == [2], 'MainMenu reg pairs %s/%s expect 8 named + direct[2]'
      % (len(named_menu), direct_menu))
check(len(named_opt) == 5 and direct_opt == [6, 8, 0xb], 'Options reg pairs %s/%s expect 5 named + direct[6,8,0xb]'
      % (len(named_opt), direct_opt))
check(set(named_menu.values()) | set(direct_menu) <= set(menu_cases), 'MainMenu regs not subset of cases')
check(set(named_opt.values()) | set(direct_opt) <= set(opt_cases), 'Options regs not subset of cases')

def parse_c_section(txt, tag):
    m = re.search(re.escape(tag) + r'\s+s3=0x[0-9a-f]+ cases=\[([^\]]*)\]', txt)
    assert m, tag
    return [int(x, 0) for x in m.group(1).split(',')]

c_menu = parse_c_section(sum102, '[ 2] MainMenuFrame')
c_opt = parse_c_section(sum102, '[ 3] OptionsMenu')
check(c_menu == sorted(menu_cases), 'MainMenu C-section case list mismatch')
check(c_opt == sorted(opt_cases), 'Options C-section case list mismatch')
check(re.search(r'\[ 2\] MainMenuFrame\s+s3=0x6f2d2410', sum102) is not None, 'e0102 s3 VA MainMenu')
check(re.search(r'\[ 3\] OptionsMenu\s+s3=0x6f296850', sum102) is not None, 'e0102 s3 VA Options')

# ---------- 3. 屏枚举锚（E-0008c）与 SetScreen 调用点归属（E-0063） ----------
sum0008c = open(os.path.join(EV, 'summaries', SUM_E0008C), encoding='utf-8').read()
check(TARGET_SHA in sum0008c, 'e0008c summary lacks target sha')
enum_map = {}
for m in re.finditer(r'^\s*(\d+)\s*\|\s*0x[0-9a-f]+\s*\|\s*(\w+)\s*\|', sum0008c, re.M):
    enum_map[int(m.group(1))] = m.group(2)
check(enum_map.get(1) == 'Loading' and enum_map.get(3) == 'OptionsMenu'
      and enum_map.get(4) == 'SinglePlayerMenu' and enum_map.get(8) == 'LocalMultiplayerJoin'
      and enum_map.get(2) == 'MainMenuFrame', 'E-0008c screen enum anchors')

xref_m = re.search(r'FUN_6f2e6520 \(SetScreen\) xrefs: 20 处\n\s*(0x[0-9a-f]+(?:\s+0x[0-9a-f]+)*)', sum0008c)
check(bool(xref_m), 'SetScreen xref line')
xrefs = set(xref_m.group(1).split()) if xref_m else set()
check('0x6f2d25ca' in xrefs and '0x6f29698b' in xrefs, 'slot3 SetScreen call VAs in xref set')

sum0063 = open(os.path.join(EV, 'summaries', SUM_E0063), encoding='utf-8').read()
check('## FUN_6f2d2410 @ 6f2d25ca（调用点）' in sum0063, 'e0063 host line MainMenu slot3')
check('## FUN_6f296850 @ 6f29698b（调用点）' in sum0063, 'e0063 host line Options slot3')
check(re.search(r'296983\s+xor\s+edx, edx\n\s*296985\s+mov\s+ecx, \[esi\+0x180\]\n\s*29698b\s+call\s+0x6f2e6520', sum0063),
      'Options case 0x16 asm: SetScreen([esi+0x180],0)')
check(re.search(r'29697c\s+or\s+\[0x6fb662e8\], 0x1', sum0063), 'Options case 0x16 asm: SUSPEND flag')

# ---------- 4. 处理器体在档性 + 关键语义锚 ----------
b_handlers = {}
for name in (RAW_HANDLERS_M, RAW_HANDLERS_O, RAW_TAIL, RAW_E102B, RAW_E102C, RAW_CNIK):
    b_handlers.update(raw_bodies(name))

need = set('0x' + h for h in MENU_EXPECT.values() if h) | set('0x' + h for h in OPT_EXPECT.values() if h)
need -= {'0x6f2c6450', '0x6f2e6520'}  # 体未投：0x6f2c6450（case 0xe 首调）、SetScreen 本体（以 E-0063/E-0008c 调用点锚）
for a in sorted(need):
    check(a in b_handlers and b_handlers[a].strip(), 'handler body missing: %s' % a)
# 体未投两件如实登记（不作为失败）
UNFETCHED = ['0x6f2c6450 (MainMenu case 0xe 首调)', '0x6f2e6520 (SetScreen 本体，锚=调用点)',
             '0x6f29cb60 (Options 子面板 tab 0/1/2)', '0x6f0e3180/0x6f0e3290/0x6f29bdd0/0x6f292240 (档案表操作)']

def body_has(addr, pat):
    return re.search(pat, b_handlers.get(addr, ''), re.S) is not None

# 4a. MainMenu 延迟切屏机制（+0x250 写入→case 0x19 消费）
check(body_has('0x6f2e4470', r'\+ 0x250\) = param_1'), 'FUN_6f2e4470 writes +0x250')
check('+ 0x250) != 1' in menu_cases[0x19] and 'FUN_6f2e6520' in menu_cases[0x19],
      'MainMenu case 0x19 SetScreen([+0x250]) gate !=1')
for va_, arg, scr in ((0x00, 4, 'SinglePlayerMenu'), (0x04, 3, 'OptionsMenu'),
                      (0x16, 1, 'Loading'), (0x1c, 8, 'LocalMultiplayerJoin')):
    if va_ == 0x1c:
        check(body_has('0x6f2cc960', r'FUN_6f2e4470\(8\)'), 'case 0x1c kind==1 → FUN_6f2e4470(8)')
    else:
        check(re.search(r'FUN_6f2e4470\(%d\)' % arg, menu_cases.get(va_, '')),
              'MainMenu case %#x FUN_6f2e4470(%d)' % (va_, arg))
    check(enum_map.get(arg) == scr, 'screen %d name' % arg)
check(body_has('0x6f2e4470', r'\+ 0x5d0\) == 0'), 'FUN_6f2e4470 entry guard +0x5d0')
check(body_has('0x6f2e4470', r'FUN_6f30fa20\(0\)[\s\S]*FUN_6f30fa20\(0\)[\s\S]*FUN_6f30fa20\(0\)[\s\S]*FUN_6f30fa20\(0\)'),
      'FUN_6f2e4470 unregisters 4 observer keys')
check('DAT_6fb69028 = 2' in menu_cases[0x16], 'case 0x16 global screen request DAT_6fb69028=2')

# 4b. Options 延迟切屏机制（OK 写 +0x180=2 → case 0x16 消费）
check(body_has('0x6f29b6b0', r'\+ 0x180\) = param_1'), 'FUN_6f29b6b0 writes +0x180')
check(body_has('0x6f29b6b0', r'_DAT_6fb662e8 = _DAT_6fb662e8 & 0xfffffffe'), 'FUN_6f29b6b0 clears SUSPEND')
check('FUN_6f29b6b0(2)' in b_handlers.get('0x6f2982c0', ''), 'Options OK flow FUN_6f29b6b0(2)')

# 4c. Options 偏好写/回滚闭环（case 6/7/8/9/0xb/0xc/0xe 写 ⊆ Cancel 读比较集）
write_ids = set()
for c in (0x06, 0x07, 0x08, 0x09, 0x0b, 0x0c, 0x0e):
    h = '0x' + opt_handler[c]
    write_ids |= {int(x, 0) for x in re.findall(r'FUN_6f023310\((0x[0-9a-fA-F]+|\d+),', b_handlers.get(h, ''))}
check(write_ids == {0x1a, 0x1b, 0x1c, 0x1d, 0x1e, 5, 9, 10},
      'Options pref write set=%s' % sorted(hex(i) for i in write_ids))
cancel_body = b_handlers.get('0x6f295c20', '')
revert_ids = {int(x, 0) for x in re.findall(r'FUN_6f023ed0\((0x[0-9a-fA-F]+|\d+),', cancel_body)}
revert_ids |= {int(x, 0) for x in re.findall(r'FUN_6f023240\((0x[0-9a-fA-F]+|\d+)\)', cancel_body)}
check(revert_ids == {0x1a, 0x1b, 0x1c, 0x1d, 0x1e, 5, 8, 9, 10, 0x15, 0, 1, 2, 3},
      'Cancel revert set=%s' % sorted(hex(i) for i in revert_ids))
check(write_ids <= revert_ids, 'Cancel revert set %s covers writes %s'
      % (sorted(hex(i) for i in revert_ids), sorted(hex(i) for i in write_ids)))
check('FUN_6f023240' in cancel_body, 'Cancel reverts via FUN_6f023240')
check('FUN_6f295c20' in b_s21_opt and 'FUN_6f33b500' in b_s21_opt,
      'Options slot21 ESC == case4 handler (FUN_6f295c20) + click sound')

# 4d. Options 复选/滑值形状（位0x20 读=复选，FUN_6f7712e0=滑值）
for c, obj in ((0x06, '0x27c'), (0x08, '0x274')):
    h = '0x' + opt_handler[c]
    check(body_has(h, r'FUN_6f0be360\(0x20\)') and ('+ %s) + 0x10c' % obj in b_handlers.get(h, '')),
          'Options case %#x checkbox shape (%s)' % (c, obj))
for c in (0x07, 0x09, 0x0c):
    h = '0x' + opt_handler[c]
    check(body_has(h, r'FUN_6f7712e0\(\)'), 'Options case %#x slider read shape' % c)
check(body_has('0x6f2986e0', r'\+ 0x168\) == 0'), 'Options case 10 state-machine boot bit +0x168')
check(body_has('0x6f298fe0', r'\+ 0x1f0\)'), 'Options case 0xe reads +0x244 selection +0x1f0')
check(body_has('0x6f28c790', r'FUN_6f7c0480') and '0x11' in b_handlers.get('0x6f28c790', '')
      and '0x12' in b_handlers.get('0x6f28c790', ''), 'FUN_6f28c790 audio ids 0x11/0x12')

# 4e. MainMenu 退出/关闭面
check(body_has('0x6f057820', r'FUN_6f057830\(\)'), 'FUN_6f057820 → FUN_6f057830')
check('FUN_6f057820' in b_s21_menu and '+ 0x4b4' in b_s21_menu and '+ 0x4b8' in b_s21_menu,
      'MainMenu slot21 stack-tail dispatch (+0x4b4/+0x4b8)')
check('+ 0x5d8' in b_s21_menu and 'FUN_6f2ce350' in b_s21_menu, 'MainMenu slot21 realm relaunch path')
for fn in ('FUN_6f2dabd0', 'FUN_6f2cc8f0', 'FUN_6f057820'):
    check(fn in b_s21_menu, 'slot21 references %s' % fn)
check('FUN_6f33b500' in b_s21_menu, 'MainMenu slot21 click sound FUN_6f33b500')
check(body_has('0x6f2b3030', r'\+ 0x368\) = 0') and body_has('0x6f2b3030', r'\+ 0x364\) = 0'),
      'FUN_6f2b3030 clears overlay A slots')
check(body_has('0x6f2b2fd0', r'\+ 0x36c\) = 0') and body_has('0x6f2b2fd0', r'\+ 0x364\) = 0'),
      'FUN_6f2b2fd0 clears overlay B slots')
check(body_has('0x6f2b46c0', r'\+ 0x4c4\) = \*\(int \*\)\(in_ECX \+ 0x4c4\) \+ -1'),
      'FUN_6f2b46c0 decrements +0x4c4 dialog counter')
for w, inner in ((('6f2da7a0'), '6f2b2600'), (('6f2da7b0'), '6f2b3030'), (('6f2da7c0'), '6f2b2fd0'),
                 (('6f2da7d0'), '6f2b2fd0'), (('6f2dae80'), '6f057820')):
    check(body_has('0x' + w, r'FUN_%s\(\)' % inner), 'wrapper FUN_%s → FUN_%s' % (w, inner))
check(body_has('0x6f2da7d0', r'\+ 0x358\) = 1') and body_has('0x6f2da7d0', r'FUN_6f2edc20'),
      'case 10 wrapper sets +0x358=1 and registers')

# 4f. 字面量锚
check('BNET_CONNECT_INIT' in b_handlers.get('0x6f2c8120', ''), 'BNET_CONNECT_INIT literal')
check('BNET_CONNECT_DOWNLOAD' in b_handlers.get('0x6f2cc4d0', ''), 'BNET_CONNECT_DOWNLOAD literal')
check(r'Replay\\LastReplay.w3g' in b_handlers.get('0x6f2da7f0', ''), 'LastReplay.w3g literal')
check(r'Maps\\Test\\OrcVsOrc.w3m' in b_handlers.get('0x6f2d8610', ''), 'OrcVsOrc.w3m literal')
check('CreditsFile' in b_handlers.get('0x6f2cdac0', ''), 'CreditsFile literal')
check('Battle.net Gateways' in menu_cases[0x19] and 'Warcraft III' in menu_cases[0x19],
      'case 0x19 gateway MessageBox literals')
check('bnserver-WAR3.ini' in menu_cases[0x19], 'case 0x19 bnserver-WAR3.ini literal')
SRC = r'CMainMenu\.cpp'
check(re.search(SRC, b_handlers.get('0x6f2cee20', '')) and re.search(SRC, b_handlers.get('0x6f2b2600', '')),
      'CMainMenu.cpp source-path asserts in FUN_6f2cee20/6f2b2600')
check('0x2a4' in b_handlers.get('0x6f2b2600', ''), 'overlay A alloc size 0x2a4')
check('FUN_6f0ac090(8' in b_handlers.get('0x6f2b2600', '') and 'FUN_6f0ac0d0(9' in b_handlers.get('0x6f2b2600', ''),
      'overlay A registers events 8/9')
check(body_has('0x6f2dd8d0', r'0\.01'), 'case 0x1d progress *0.01')
check(body_has('0x6f2ce350', r'Warcraft III\.exe') and body_has('0x6f2ce350', r'Frozen Throne\.exe')
      and 'War3.mpq' in b_handlers.get('0x6f2ce350', ''), 'relaunch exe+mpq literals')
check(body_has('0x6f2cee20', r'\+ 0x5dc\)'), 'case 0x1f status mask +0x5dc')

# 4g. 观察者/可见性原语锚
check(body_has('0x6f09ca50', r'\+ 0xa4\)') and body_has('0x6f09ca50', r'\+ 0x2b\) ='),
      'FUN_6f09ca50 child-flag broadcast shape')
check(body_has('0x6f7c0e00', r'\+ 0x10c\)') and '+ 0xd0)' in b_handlers.get('0x6f7c0e00', '')
      and '+ 0xd4)' in b_handlers.get('0x6f7c0e00', ''), 'FUN_6f7c0e00 bit0/1 visibility propagate')
check(body_has('0x6f2d9110', r'FUN_6f30eda0') and body_has('0x6f2d9110', r'FUN_6f2b3110'),
      'case 3 LAN = register observer chain')
check(body_has('0x6f2cbb40', r'\+ 0x14\)') and 'FUN_6f30fa20' in b_handlers.get('0x6f2cbb40', ''),
      'case 0x14 unregister + kind gate')
check(body_has('0x6f30fa20', r'FUN_6f3130a0|FUN_6f056e00'), 'FUN_6f30fa20 unregister chain body')
check(body_has('0x6f3222b0', r'\+ 0x40\) = param_4') and body_has('0x6f3222b0', r'\+ 0x2c\) = param_2'),
      'FUN_6f3222b0 audio-descriptor fields (+0x28..+0x40)')
check('6f02a2f0' == opt_handler.get(0x15), 'Options case 0x15 first call FUN_6f02a2f0')

# ---------- 5. 产出摘要 ----------
def va(h):
    return '0x' + h if h else '(inline)'

def src_label(c, named, direct, direct_tool):
    if c in direct:
        return '直发:%s' % direct_tool
    for k, v in named.items():
        if v == c:
            return 'FDF注册:' + k
    return '非FDF通道'

MENU_ROWS = [
 (0x00,'SinglePlayerButton','延迟切屏：FUN_6f2e4470(4) → +0x250=4（SinglePlayerMenu），守卫 +0x5d0==0；注销 4 类观察者 FUN_6f30fa20(0)×4；case 0x19 消费 SetScreen(+0x250)','定'),
 (0x01,'BattleNetButton','FUN_6f2c8120：vt+0x148(+0x248) + FUN_6f2f0470("BNET_CONNECT_INIT") + "%s.WAR3.battle.net;%s" 串 + 注册链 FUN_6f30eda0/FUN_6f30e610 + SUSPEND|=1 + FUN_6f09c700 → BN 连接初始化（后续 case 0x1b/0x1f 状态机驱动）','定'),
 (0x02,'MainMenuLogo(直发)','FUN_6f2dac00：FUN_6f0be360(1) 可见门；+0x4a8==0 → FUN_6f2c1a00()→+0x4c0 + FUN_6f2ec560(1)，否则 FUN_6f2ec560(0)。FUN_6f2ec560：≠0→FUN_6f2af360(1)+FUN_6f2af220(0)；==0→fire 0x10→+0x220 + +0x4a8=0。与 case 0x12（RealmSelectOK）共体','机制定(+0x4a8 业务名未定)'),
 (0x03,'LocalAreaNetworkButton','FUN_6f2d9110：FUN_6f2b3110 + FUN_6f30eda0(this,0) + FUN_6f30e610 = 注册观察者组（LAN 面板事件通道；后续 case 0x1c kind==1 → 切屏 8）','定'),
 (0x04,'OptionsButton','延迟切屏：FUN_6f2e4470(3) → +0x250=3（OptionsMenu）','定'),
 (0x05,'CreditsButton','FUN_6f2cdac0："CreditsFile_V%d" 版本串 + FUN_6f2d8880(...,"Blizzard") 装载；失败→FUN_6f090b00(0x200) 弹窗 + FUN_6f29e8f0','定'),
 (0x06,'非FDF通道','FUN_6f2d8610：FUN_6f2d8880("Maps\\Test\\OrcVsOrc.w3m",1,0x8648,2,+0x35c,+0x35c,+0x210,0)；失败→弹窗 0x200。隐藏测试地图直载','定'),
 (0x07,'非FDF通道','FUN_6f2da7a0 → FUN_6f2b2600（体一调）：Ordinal_401(0x2a4, CMainMenu.cpp:0x390) 新建覆盖层对象→+0x364 + FUN_6f0bd750(+0xb4,1) 边框 + FUN_6f0909c0 子工厂→+0x368 + 事件注册 FUN_6f0ac090(8)/FUN_6f0ac0d0(9)。打开覆盖层 A','定(业务名未定)'),
 (0x08,'非FDF通道','FUN_6f2da7f0："Replay\\LastReplay.w3g" 装载 + AUPLAYERDATA_Net 校验(0x1b/0x17ab) + +0x358/0x35c/0x360 写入 + FUN_6f2b3030() 关覆盖层 A + FUN_6f2edc20 注册 → 观看最近回放','定'),
 (0x09,'非FDF通道','FUN_6f2da7b0 → FUN_6f2b3030（体一调）：卸 +0x368/+0x364 覆盖层对象（vt+0xd0 + vt+0xd8(1) 卸载槽）+ FUN_6f09c700 = 关闭覆盖层 A','定'),
 (0x0a,'非FDF通道','FUN_6f2da7d0：FUN_6f2b2fd0() 关闭覆盖层 B（卸 +0x36c/+0x364）+ this+0x358=1 + FUN_6f2edc20() 注册观察者','定'),
 (0x0b,'非FDF通道','FUN_6f2da7c0 → FUN_6f2b2fd0（体一调）= 关闭覆盖层 B','定'),
 (0x0c,'ExitButton','FUN_6f057820 → FUN_6f057830：全局 sink 桶（DAT_6fbb8888，0xC 步进）+0xc 匹配 → FUN_6f1577e0 + 节点+0x2c=1 + FUN_6f158440/158460 = 退出分发。slot21 对话框栈空(+0x4b4==0)同路互证','定'),
 (0x0d,'非FDF通道','FUN_6f2dae80：体仅 FUN_6f057820() 一调 = 同 case 0xc 退出','定'),
 (0x0e,'非FDF通道','FUN_6f2c6450 返回对象写 *p=1 + FUN_6f09ca50(0,0)（子链置 +0x2b 标志 + vt+0xa4 通知）+ vt+0xd4(+0x220) + 音频浮点 FUN_6f3222b0(+0x220,f,this,0x1a)','机制定(FUN_6f2c6450 体未投)'),
 (0x0f,'非FDF通道','FUN_6f2e5ae0(+0x4b4-1)（栈 resize=弹一）+ vt+0xd0(+0x220)；+0x4ac!=0 早退，否则落穿 case 0x1a','定'),
 (0x10,'非FDF通道','FUN_6f2af360(0)：+0x4a8=0 + FUN_6f7c0480(f,0xe)（0 支路）+ FUN_6f2e9660(2,0,0,0)；+0x4ac==0 时 FUN_6f2af220(1)（+0x4a4=1）','机制定(业务名未定)'),
 (0x11,'非FDF通道','FUN_6f2f1000：+0x248 对象 vt+0x148 查询；<0 → 弹窗 0x200；否则格式化(FUN_6f2c10a0+Ordinal_578) + FUN_6f29d730(串) + 弹窗 0x200','定(查询+弹窗)'),
 (0x12,'RealmSelectOKButton','与 case 2 共体 FUN_6f2dac00（见 case 2）','机制定'),
 (0x13,'RealmSelectCancelButton','FUN_6f2dabd0：+0x248 对象 vt+0x14c(+0x4c0,1) + FUN_6f2ec560(0)。slot21 栈尾==1 同路','定'),
 (0x14,'非FDF通道','FUN_6f2cbb40(event)：FUN_6f30fa20(event+0x10) 注销 + event+0x14(kind)==1 且 this+0xc==0x200 → FUN_6f283320(...,0x200,...) 档案面调用','部分(kind其余值未逐句)'),
 (0x15,'非FDF通道','FUN_6f2d3c80(event)：FUN_6f30fa20(0)+FUN_6f30fa20(1) 注销 + 按 event+0x14(kind) 分流：==1 → FUN_6f30eda0(this,event+0x10) 注册 + FUN_6f30f960；0/5/其他 → FUN_6f090b00(0x100) 弹窗 + FUN_6f29e8f0 + FUN_6f30d6f0（+0x4 非零时 FUN_6f7c0e00(3)）','定(kind分流)'),
 (0x16,'非FDF通道','FUN_6f30fa20(event+0x10) 注销 + DAT_6fb69028=2（全局切屏请求，FUN_6f2e2790 GlobalMemory 形态消费，E-0063）+ FUN_6f2e4470(1)（+0x250=1 Loading 待切；case 0x19 对 1 跳过 SetScreen）','定'),
 (0x17,'非FDF通道','FUN_6f2af170：FUN_6f2af220(0) + (+0x4a8!=0 → FUN_6f2af360(0)) + FUN_6f2e9660(2,0,this,0x19)（入场 id 0x19）','定'),
 (0x18,'非FDF通道','FUN_6f2f1560：FUN_6f023e00 偏好读 + FUN_6f023ed0(0x24) 门 + DAT_6fbe56c0 一次门 + FUN_6f339d80 声卡判定；bit0 缺 → 弹窗 0x100 + FUN_6f025a70(0x21,1)；bit1 缺 → 弹窗 0x100 = 硬件兼容提示','定'),
 (0x19,'非FDF通道','延迟切屏消费点：FUN_6f2b46c0（+0x4c4-- 关对话框 + SUSPEND|=1 + FUN_6f09c700）；+0x250==0xf → MessageBox("Warcraft III","Battle.net Gateways") + FUN_6f2c07c0 + FUN_6f2e64c0(+0x4a0→+0x3ac) + FUN_6f2b44a0("BattleNet\\bnserver-WAR3.ini")；+0x250!=1 → FUN_6f2e6520() SetScreen([edi+0x250])（E-0063 调用点 0x6f2d25ca）+ FUN_6f30ecd0','定'),
 (0x1a,'非FDF通道','FUN_6f2b46c0：+0x4c4>0 → -- + FUN_6f7c0e00(1) + SUSPEND|=1 + FUN_6f09c700 = 关闭一个对话框；case 0xf 落穿入此','定'),
 (0x1b,'非FDF通道','FUN_6f2cc4d0(event)：BN 连接状态机——按 event+0x18 分支：1 → FUN_6f2f0470("BNET_CONNECT_DOWNLOAD") + gateway 串解析(Ordinal_508/FUN_6f2e92f0) 存 FUN_6f2c07c0()+0x11c/+0x1c + MessageBox("Warcraft III","Battle.net Gateways") + +0x5dc=0xb 状态位 + FUN_6f2b4370(1/2/8) 门；0x10 → gateway 对话框 + FUN_6f2b2e00 + FUN_6f2f1190；0xb/0x11/0x13 等支路','定(状态机主干)'),
 (0x1c,'非FDF通道','FUN_6f2cc960(event)：注销(event+0x10) + kind==1 → FUN_6f2e4470(8)（+0x250=8，延迟切 LocalMultiplayerJoin）；否则 → 弹窗 0x200 + FUN_6f2b46c0 + FUN_6f29e8f0','定'),
 (0x1d,'非FDF通道','FUN_6f2dd8d0(event)：FUN_6f2e8840((float)(event+0x18)*0.01) = 下载进度 0..100 → 0..1','定'),
 (0x1e,'非FDF通道','FUN_6f2cf190(event)：event+0x1c==1 → FUN_6f2e5e00(2)；否则 FUN_6f2e5e00(3) + FUN_6f2e5df0(值) = 状态文本/阶段切换','定'),
 (0x1f,'非FDF通道','FUN_6f2cee20(event)：event+0x18 对 +0x5e0/0x5e4/0x5ec/0x5f0 → 清 +0x5dc 状态位；按 event+0x1c 分支 memcpy(event+0x128, len=event+0x12c) → BN 对象 +0x2fc/+0x304（CMainMenu.cpp:0x8b5-0x8c0 断言）= BN 数据块接收','定'),
 (0x20,'非FDF通道','FUN_6f2cc8f0：FUN_6f30fa20(0)×4 注销 + FUN_6f2c07c0 + FUN_6f2efac0 + FUN_6f30d6f0 + FUN_6f2b2e00 + FUN_6f2b46c0 = BN 覆盖层关闭序。slot21 栈尾≥2 同路','定'),
 (0x21,'非FDF通道','FUN_6f2ce350：+0x5f8 对象 +0x16c==1 → FUN_6f30d990+FUN_6f790430；==2 → 重启序（DAT_6fb592f0 选 "Warcraft III.exe"/"Frozen Throne.exe" + War3.mpq/War3Patch.mpq/_med/_low 六件 FUN_6f30d990/FUN_6f794870；返回 0x26 → FUN_6f057820 退出；5/0x27 → 弹窗 0x200）；==3 → +0x170 错误码 → 弹窗；尾 vt+0xd0/vt+0xd8(1)×2 对象 + FUN_6f2b46c0 = 重启/版本切换。slot21 realm 态(+0x5d8)同路','定'),
]
OPT_ROWS = [
 (0x00,'GameplayButton','vt+0x10c(1)（槽67 可见态，+0x29c 对象）+ FUN_6f29cb60(0) = 子面板 tab 0','定(callee 体未投)'),
 (0x01,'VideoButton','同上 + FUN_6f29cb60(1) = 子面板 tab 1','定(callee 体未投)'),
 (0x02,'SoundButton','同上 + FUN_6f29cb60(2) = 子面板 tab 2','定(callee 体未投)'),
 (0x03,'OKButton','FUN_6f2982c0：FUN_6f7c0c20(0) + FUN_6f28c880（控件选择(+0x224/23c/244/248/250/254/230 → +0x1f0) vs 偏好 0x4e/6/8/0xb/0xe/0xf/0x15/0x1f/0x20 逐项不同则写回）+ FUN_6f29b260（偏好大清单 0x27/0x28/0x29/0x2a/0x2b/0x3b/0x2d/0x3d/0x2f/0x4e/0x3f/0..6 + 档案行 0..4 五列）+ FUN_6f29b6b0(2)（清 SUSPEND + +0x180=2(MainMenu) + fire 0x13→+0x17c）= 应用全部并返回主菜单','定'),
 (0x04,'CancelButton','FUN_6f295c20：偏好 0x1a/0x1b/0x1c/0x1d/0x1e/5/8/9/10/0x15/0/1/2/3 逐项与控件态比较（FUN_6f0be360(0x20)/FUN_6f7712e0），不同 → FUN_6f023240(重读)；档案表 7-int 步进匹配 → FUN_6f0e3290 = 放弃更改回滚。slot21 ESC 同函数互证','定'),
 (0x06,'直发:6f0ac5f0','FUN_6f298240：FUN_6f0be360(0x20) 复选位 → FUN_6f023310(0x1a,v) 写偏好 + vt+0x10c(v)（+0x27c 对象）','定'),
 (0x07,'非FDF通道','FUN_6f298280：FUN_6f7712e0() → FUN_6f023310(0x1b,v) 写偏好','定'),
 (0x08,'直发:6f0ac5f0','FUN_6f2986a0：复选位 0x20 → 写偏好 0x1c + vt+0x10c(v)（+0x274 对象）','定'),
 (0x09,'非FDF通道','FUN_6f298700：FUN_6f7712e0() → 写偏好 0x1d','定'),
 (0x0a,'非FDF通道','FUN_6f2986e0：+0x168==0 → =1（状态机启动位；槽11 状态机同字段）','定'),
 (0x0b,'直发:6f0ac5f0','FUN_6f295bf0：复选位 0x20 → 写偏好 0x1e','定'),
 (0x0c,'非FDF通道','FUN_6f296d00：FUN_6f7712e0() → 写偏好 5','定'),
 (0x0d,'非FDF通道','FUN_6f298630：FUN_6f0e3180()!=-1 → 档案表(+0x264,+0x258→+0x1f0) 边界内 → FUN_6f0e3290()==0 → FUN_6f29bdd0(+0x1ec) else FUN_6f29e790 = 档案应用/错误提示','部分(档案操作体未投)'),
 (0x0e,'非FDF通道','FUN_6f298fe0：+0x244 对象 +0x1f0 三态(0/1/2) → 写偏好 9=1,10=0x10 / 9=0,10=0 / 9=0,10=0x20','定'),
 (0x0f,'非FDF通道','vt+0xd0(+0x1e8) + FUN_6f28c790(0)（FUN_6f2e9660(3,0) + FUN_6f7c0480(f,0x12)）= 关闭侧音频 0x12 + 入场','定'),
 (0x10,'非FDF通道','_DAT_6fb662e8 |= 1（SUSPEND 切屏挂起标志置位，E-0063 同址 0x6fb662e8）；case 0x14 共体','定'),
 (0x11,'非FDF通道','FUN_6f7c0e00(1)（控制集链逐节点 vt+0x10c 可见态）+ FUN_6f09ca50(0,0)（子链置标志）+ vt+0xd4(+0x1e4) + FUN_6f3222b0(+0x1e4,f,this,0x10)','机制定'),
 (0x12,'非FDF通道','FUN_6f28c790(1)：FUN_6f2e9660(2,0) + FUN_6f7c0480(f,0x11) + FUN_6f2e9660(3,1) = 开启侧音频 0x11 + 入场','定'),
 (0x13,'非FDF通道','vt+0xd0(+0x17c) + FUN_6f28c700（+0x16c!=3 → FUN_6f2e9660(3,0)；FUN_6f2e9660(2,0,this,0x16) 入场 id 0x16）','定'),
 (0x14,'非FDF通道','与 case 0x10 共体：SUSPEND|=1 return 1','定'),
 (0x15,'非FDF通道','FUN_6f02a2f0(0) 音频浮点 + FUN_6f3222b0(+0x17c,f,this,0x14)（事件 0x14；asm 0x296931-0x29694e 实锚）+ vt+0xd4(+0x17c)','定'),
 (0x16,'非FDF通道','SUSPEND|=1 + FUN_6f2e6520() SetScreen([esi+0x180])（asm 0x29697c-0x29698b 实锚；+0x180 由 OK 流 FUN_6f29b6b0(2) 写 2=MainMenu）','定'),
 (0x17,'非FDF通道','FUN_6f2960d0：FUN_6f292240 + +0x1ec = 档案表[+0x258→+0x1f0 选中索引] = 选中档案存 +0x1ec','定(FUN_6f292240 体未投)'),
 (0x18,'非FDF通道','FUN_6f296100：FUN_6f292240 + FUN_6f29bdd0(+0x1ec) + 边界内 FUN_6f0e3290 = 档案应用','定(FUN_6f29bdd0/292240 体未投)'),
]

raws_used = [RAW_S3_MENU, RAW_S3_OPT, RAW_HANDLERS_M, RAW_HANDLERS_O, RAW_TAIL, RAW_E102B, RAW_E102C, RAW_CNIK]
out = []
out.append('E-0114 屏级逐事件号处理器语义首刀：MainMenuFrame + OptionsMenu 两屏 slot3 case 体')
out.append('探针: evidence/parsers/probe_e0114_semantics.py（确定性，双跑同哈希）')
out.append('目标: Game.dll sha256 ' + TARGET_SHA + '（8 份 raw subject 逐份断言）')
out.append('raw:')
for n in raws_used:
    out.append('  %s sha256 %s' % (n, sha256(os.path.join(EV, 'raw', n))))
out.append('消费摘要: e0102-screen-events.txt（事件表/槽55 注册对） e0008c-screentable.txt（屏枚举+SetScreen xref） e0063-callsites.txt（SetScreen 调用点宿主/asm）')
out.append('')
out.append('== A. MainMenuFrame slot3=0x6f2d2410（34 case 全展开；E-0102 C 节 case 集 0..0x21 对合）==')
out.append('   延迟切屏机制：FUN_6f2e4470(N) 写 +0x250=N（守卫 +0x5d0==0；注销 4 类观察者；音频浮点 fire 0x17→+0x21c/0x10→+0x220）')
out.append('   → case 0x19 消费：+0x250!=1 时 SetScreen([edi+0x250])（E-0063 调用点 0x6f2d25ca）。目标屏枚举=E-0008c 表。')
for c, name, sem, st in MENU_ROWS:
    out.append('  case 0x%02x (%3d) [%s] %s → %s' % (c, c, src_label(c, named_menu, direct_menu, '6f0bf020'), name, va(menu_handler[c])))
    out.append('      %s 【%s】' % (sem, st))
out.append('  slot21=0x6f2d78a0（ESC）：param+0x10==0x200 门；+0x5d8 realm 态→FUN_6f2ce350 relaunch；')
out.append('    对话框栈 +0x4b4/+0x4b8 尾值：0→FUN_6f057820(退出) 1→FUN_6f2dabd0 ≥2→FUN_6f2cc8f0；FUN_6f33b500 点击音。')
out.append('')
out.append('== B. OptionsMenu slot3=0x6f296850（24 case 全展开；E-0102 C 节 case 集 0..0x18\\{5} 对合）==')
out.append('   延迟切屏机制：OK 流 FUN_6f29b6b0(2) 写 +0x180=2（MainMenu）并清 SUSPEND → case 0x16 置 SUSPEND|=1 后 SetScreen([esi+0x180])（asm 0x29697c..0x29698b）。')
for c, name, sem, st in OPT_ROWS:
    out.append('  case 0x%02x (%3d) [%s] %s → %s' % (c, c, src_label(c, named_opt, direct_opt, '6f0ac5f0'), name, va(opt_handler[c])))
    out.append('      %s 【%s】' % (sem, st))
out.append('  slot21=0x6f297900（ESC）：param+0x10==0x200 门 → FUN_6f33b500 点击音 + FUN_6f295c20()（==case 4 CancelButton 处理器）+ return 1。')
out.append('')
out.append('== C. 三向对合与闭环断言 ==')
out.append('  ① MainMenu FDF 注册对 9 个（含直发 6f0bf020 事件 2）⊆ case 集[0..0x21]；Options 注册对 8 个（含直发 6f0ac5f0 6/8/0xb）⊆ case 集；与 E-0102 B/C 节逐值相等。')
out.append('  ② 偏好闭环：case 6/7/8/9/0xb/0xc/0xe 写偏好集 {0x1a,0x1b,0x1c,0x1d,0x1e,5,9,10} ⊆ case 4 Cancel 回滚集 {0,1,2,3,5,8,9,10,0x15,0x1a,0x1b,0x1c,0x1d,0x1e}（FUN_6f023ed0 比较读 + FUN_6f023240 条件重读，9/10 挂在偏好 8 比较支）。')
out.append('  ③ 延迟切屏闭环：MainMenu +0x250 写(FUN_6f2e4470)/读(case 0x19 SetScreen)；Options +0x180 写(FUN_6f29b6b0)/读(case 0x16 SetScreen)；E-0063 调用点宿主行双锚（6f2d2410@6f2d25ca / 6f296850@6f29698b）。')
out.append('  ④ SetScreen 实参=屏枚举（ECX，E-0063 调用约定），目标：FUN_6f2e4470(4)=SinglePlayerMenu (3)=OptionsMenu (1)=Loading (8)=LocalMultiplayerJoin、FUN_6f29b6b0(2)=MainMenuFrame——全在 E-0008c 枚举。')
out.append('  ⑤ 字面量锚：BNET_CONNECT_INIT/BNET_CONNECT_DOWNLOAD/Replay\\LastReplay.w3g/Maps\\Test\\OrcVsOrc.w3m/CreditsFile/bnserver-WAR3.ini/Battle.net Gateways/CMainMenu.cpp(0x390/0x8b5-0x8c0)/War3*.mpq 六件/Warcraft III.exe/Frozen Throne.exe。')
out.append('  ⑥ slot21 互证：MainMenu 对话框栈空→退出(FUN_6f057820)；Options ESC→case 4 同函数 FUN_6f295c20。')
out.append('')
out.append('== D. 未决 ==')
for u in UNFETCHED:
    out.append('  - 体未投：' + u)
out.append('  ① FUN_6f29cb60（Options 子面板切换 0/1/2）体未投（本刀 job 配额 3 件用满）——case 0/1/2 的 tab 序号映射已由 slot3 分支实参锚定，子面板内部注册面（非FDF事件 7/9/0xc/0xd/0xe 的来源）未逐源。')
out.append('  ② MainMenu case 0x14 kind!=1 支路、case 0x1b 状态机 0xb/0x11/0x13 等支路仅主干登记；FUN_6f2c6450/FUN_6f2b3110/FUN_6f2af220 的 +0x4a4/+0x4a8 业务名（Logo/背景态）未定名。')
out.append('  ③ MainMenu 覆盖层 B（+0x36c）的创建点不在 slot3 面（slot55/其他事件路径），开放侧未归属。')
out.append('  ④ FUN_6f057830 全局 sink 桶（DAT_6fbb8888）到引擎退出链的终结语义未逐句。')
out.append('  ⑤ case 0x11 的 FUN_6f29d730、case 0x19 的 FUN_6f2e64c0/FUN_6f2b44a0 已按调用形状登记，弹窗族 FUN_6f090b00 参数 0x100/0x200 的窗型差异未逐句。')
out.append('')
out.append('== 断言 %d/%d PASS ==' % (NTOTAL[0] - len(fails), NTOTAL[0]))
open(os.path.join(EV, 'summaries', 'e0114-screen-event-semantics.txt'), 'w', encoding='utf-8', newline='\n').write('\n'.join(out) + '\n')
print('assertions: %d/%d pass' % (NTOTAL[0] - len(fails), NTOTAL[0]))
for f in fails:
    print('FAIL:', f)
sys.exit(1 if fails else 0)
