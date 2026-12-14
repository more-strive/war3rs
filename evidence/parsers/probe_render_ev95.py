#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
probe_render_ev95.py — RENDER-EV-95（render 台账第 95 轮）零桥＋REA 双通道探针。

消费对象：
- 面A：e0279.md 增补㉗ 队色链现读静态余洞四件（TEAMCOLOR-PI-W 第 91 轮沿留 → 第 94 轮 7f926637 接转⑤）
       ＋ e0279:674 跨轨勘正素材（7f926637 移交④）
- 面B1：e0223.md 第 90 轮直接未动静态沿留「UI 投影矩阵 z 映射」（含 7f926637 FUN_6f0e0740 线索）
       ＋ [CSimpleRegion+0x80] 语义与 [CSimpleRegion+0x7c]&2 / record[0] bit2 极性勘正
- 面B2：e0223.md 第 88/90/93/94 轮接转沿留 (e′) CLayoutFrame 域（ctor / 槽面 / 与 CFrame 关系）
       ＋ e0140.md 未决 4（vt+0x20 Y 基线门非基线实现）

运行：python -I evidence/parsers/probe_render_ev95.py [--write|--check]
摘要：evidence/summaries/render-ev95.txt（确定性双跑同哈希）。
"""
import hashlib
import json
import os
import struct
import sys

sys.stdout.reconfigure(encoding='utf-8')

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
RAW = os.path.join(ROOT, 'evidence', 'raw')
SUMMARY = os.path.join(ROOT, 'evidence', 'summaries', 'render-ev95.txt')
DLL = os.path.join(ROOT, 'testdata', 'WarcraftIIIFrozenThrone', 'Game.dll')
DLL_SHA = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'

NEW_RAWS = [
    'out-20261213235006-ev51-a-teamcolor-notify-mqpo.json',
    'out-20261213235007-ev51-b-teamcolor-resolves-z73t.json',
    'out-20261213235008-ev51-c-uiproj-layout-nh06.json',
    'out-20261213235308-ev51-d-follow-65q2.json',
    'out-20261213235659-ev51-e-closers-1zzd.json',
    'out-20261213235804-ev51-f-final-ozah.json',
]

RAWS = {
    'ev51a': NEW_RAWS[0],
    'ev51b': NEW_RAWS[1],
    'ev51c': NEW_RAWS[2],
    'ev51d': NEW_RAWS[3],
    'ev51e': NEW_RAWS[4],
    'ev51f': NEW_RAWS[5],
    'job18x1': 'out-20261112061722-job-18x1.json',
    'tev1': 'out-20261111094917-e126a-screenslots-tev1.json',
    'e216c': 'out-20261112130216-e216c-rendercore-7b09.json',
    'e0223a': 'out-20261113044727-e0223a-simpletexture-y7ca.json',
    'e0223c': 'out-20261113050722-e0223c-quad-emit-grkz.json',
    'e0193d': 'out-20261113172227-e0193d-ctor-members-10kh.json',
    'e235n': 'out-20261115095735-e235n-scale-ctors-f7z5.json',
    'e0231w': 'out-20261115074435-e0231w-tail-bodies-buns.json',
    'e0234f': 'out-20261115004931-e0234f-draw-primitives-4h4u.json',
    'glmat': 'out-20261117021308-ev-scene-chain-20261117_g-slot-glmatrix.json',
    'e0268n': 'out-20261117142308-e0268-n-present-ring-x85r.json',
    'e0293b': 'out-20261119041726-e0293b-record-render-wwci.json',
    'e17u': 'out-20261111235943-e17u-cframe-band-myv1.json',
    'ev34g': 'out-20261213043530-ev34-g-flushasm-u101.json',
    'ev50d': 'out-20261213233711-ev50-d-render-follow-z8jz.json',
    'e235al': 'out-20261119001228-e235al-pose-trio-vbec.json',
}

_raw_cache = {}


def load_raw(key):
    if key not in _raw_cache:
        with open(os.path.join(RAW, RAWS[key]), 'r', encoding='utf-8') as f:
            _raw_cache[key] = json.load(f)
    return _raw_cache[key]


def get_decompile(key, addr):
    addr_l = addr.lower()
    want_hdr = 'fun_' + addr_l[2:] + '('
    d = load_raw(key)
    found_item = []
    found_str = []

    def walk(o):
        if isinstance(o, str):
            if o.lstrip().startswith('{'):
                try:
                    walk(json.loads(o))
                    return
                except Exception:
                    pass
            # Own-body signature must appear in the function header before the first '{'
            brace = o.find('{')
            hdr = o[:brace if brace != -1 else 200].lower()
            if want_hdr in hdr:
                found_str.append(o)
        elif isinstance(o, dict):
            if str(o.get('address', '')).lower() == addr_l and isinstance(o.get('pseudocode'), str):
                found_item.append(o['pseudocode'])
                return
            for v in o.values():
                walk(v)
        elif isinstance(o, list):
            for v in o:
                walk(v)

    walk(d)
    if found_item:
        return found_item[0]
    return found_str[0] if found_str else None


def get_call_result(key, tool, arg_key, addr):
    addr_l = addr.lower()
    for r in load_raw(key).get('results', []):
        call = r.get('call') or {}
        if call.get('tool') != tool:
            continue
        if str((call.get('args') or {}).get(arg_key, '')).lower() != addr_l:
            continue
        txt = (r.get('result') or {}).get('content', [{}])[0].get('text', '')
        obj = json.loads(txt)
        return obj.get('normalized_result')
    return None


def get_callers(key, addr):
    return get_call_result(key, 'procedure_callers', 'procedure', addr)


def get_resolve(key, addr):
    return get_call_result(key, 'resolve_containing_procedure', 'address', addr)


def get_asm(key, addr):
    return get_call_result(key, 'procedure_assembly', 'procedure', addr)


def get_info(key, addr):
    return get_call_result(key, 'procedure_info', 'procedure', addr)


_DLL_BYTES = None
_SECS = None
_T = None


def dll():
    global _DLL_BYTES, _SECS, _T
    if _DLL_BYTES is None:
        with open(DLL, 'rb') as f:
            _DLL_BYTES = f.read()
        data = _DLL_BYTES
        pe_off = struct.unpack_from('<I', data, 0x3c)[0]
        num_sec = struct.unpack_from('<H', data, pe_off + 6)[0]
        opt_sz = struct.unpack_from('<H', data, pe_off + 20)[0]
        img_base = struct.unpack_from('<I', data, pe_off + 24 + 28)[0]
        sec_off = pe_off + 24 + opt_sz
        _SECS = []
        for i in range(num_sec):
            o = sec_off + i * 40
            name = data[o:o + 8].rstrip(b'\x00').decode('ascii', 'replace')
            vsz, va, rsz, ro = struct.unpack_from('<IIII', data, o + 8)
            _SECS.append((name, img_base + va, vsz, ro, rsz))
        tsec = [s for s in _SECS if s[0] == '.text'][0]
        _T = (tsec[1], data[tsec[3]:tsec[3] + tsec[4]])
    return _DLL_BYTES, _SECS, _T


def va2fo(va):
    _, secs, _ = dll()
    for name, sva, vsz, ro, rsz in secs:
        if sva <= va < sva + rsz:
            return ro + (va - sva)
    return None


def r32(va):
    fo = va2fo(va)
    if fo is None:
        return None
    return struct.unpack_from('<I', dll()[0], fo)[0]


def rstr(va, maxlen=160):
    fo = va2fo(va)
    if fo is None:
        return None
    end = dll()[0].find(b'\x00', fo, fo + maxlen)
    if end == -1:
        end = fo + maxlen
    return dll()[0][fo:end].decode('ascii', 'replace')


def e8_e9_callers(target):
    _, _, (t_va, t_bytes) = dll()
    hits = []
    for i in range(len(t_bytes) - 5):
        op = t_bytes[i]
        if op in (0xe8, 0xe9):
            rel = struct.unpack_from('<i', t_bytes, i + 1)[0]
            if (t_va + i + 5 + rel) & 0xffffffff == target:
                hits.append((t_va + i, 'call' if op == 0xe8 else 'jmp'))
    return hits


def jcc_callers(target):
    _, _, (t_va, t_bytes) = dll()
    hits = []
    for i in range(len(t_bytes) - 6):
        if t_bytes[i] == 0x0f and 0x80 <= t_bytes[i + 1] <= 0x8f:
            rel = struct.unpack_from('<i', t_bytes, i + 2)[0]
            if (t_va + i + 6 + rel) & 0xffffffff == target:
                hits.append((t_va + i, 'jcc'))
    return hits


def data_dword_refs(target):
    data, secs, _ = dll()
    pat = struct.pack('<I', target)
    refs = []
    for name, sva, vsz, ro, rsz in secs:
        if name not in ('.rdata', '.data'):
            continue
        sec = data[ro:ro + rsz]
        pos = 0
        while True:
            k = sec.find(pat, pos)
            if k == -1:
                break
            refs.append((name, sva + k))
            pos = k + 1
    return refs


def read_rtti(vt_va):
    col = r32(vt_va - 4)
    sig, off, cdoff, td, chd = [r32(col + i * 4) for i in range(5)]
    td_name = rstr(td + 8)
    nb = r32(chd + 8)
    bca = r32(chd + 12)
    bases = []
    data = dll()[0]
    for i in range(nb):
        bd = r32(bca + i * 4)
        btd = r32(bd)
        pmd = struct.unpack_from('<iii', data, va2fo(bd + 8))
        bases.append((rstr(btd + 8), pmd))
    return sig, off, td_name, nb, bases


FAILS = []
PASS = []


def check(name, cond, detail=''):
    if cond:
        PASS.append(name)
    else:
        FAILS.append(f'{name}: {detail}')
        print(f'  FAIL {name}: {detail}')


def main():
    data, secs, (t_va, t_bytes) = dll()
    check('g0_dll_sha256', hashlib.sha256(data).hexdigest() == DLL_SHA, 'digest mismatch')

    # Verify all 6 new ev51 raws: zero isError and subject sha256 == Game.dll
    raw_hashes = []
    total_calls = 0
    for fn in NEW_RAWS:
        p = os.path.join(RAW, fn)
        raw_bytes = open(p, 'rb').read()
        h = hashlib.sha256(raw_bytes).hexdigest()
        raw_hashes.append((fn, h))
        d = json.loads(raw_bytes.decode('utf-8'))
        for idx, r in enumerate(d['results']):
            total_calls += 1
            res = r.get('result', {})
            check(f'g1_raw_{fn[:8]}_{idx}_ok', not res.get('isError', False), f'isError at {fn}[{idx}]')
            obj = json.loads(res['content'][0]['text'])
            subj = (obj.get('subject') or {}).get('digest', {}).get('sha256') or (obj.get('result') or {}).get('sha256')
            check(f'g1_raw_{fn[:8]}_{idx}_sha', subj == DLL_SHA, f'bad sha {subj}')
    check('g2_ev51_total_calls', total_calls == 69, f'got {total_calls}')

    # =========================================================================
    # A. 面A·[0x6fbe61ec] 语义链 + 0x6f2ef09b 宿主回溯 + 两通知体
    # =========================================================================
    b_31f1d0 = get_decompile('job18x1', '0x6f31f1d0')
    check('a1_31f1d0_body', b_31f1d0 and 'DAT_6fbe61ec' in b_31f1d0 and 'FUN_6f3350c0' in b_31f1d0 and 'FUN_6f3c0880' in b_31f1d0, '')

    ea_31f1d0 = sorted(h[0] for h in e8_e9_callers(0x6f31f1d0))
    check('a2_31f1d0_e8', ea_31f1d0 == [0x6f2ef09b, 0x6f34d4a2, 0x6f34d4bf], [hex(x) for x in ea_31f1d0])
    check('a2b_31f1d0_rea', get_callers('ev51a', '0x6f31f1d0') == ['0x6f2ef090', '0x6f34d480'], str(get_callers('ev51a', '0x6f31f1d0')))

    # 0x6f2ef09b -> FUN_6f2ef090 (58B, no push ebp prologue: starts 56 57 8b f9)
    res_9b = get_resolve('ev51a', '0x6f2ef09b')
    proc_9b = (res_9b or {}).get('procedure') or {}
    check('a3_2ef09b_resolve', res_9b and res_9b.get('found') and proc_9b.get('address') == '0x6f2ef090' and (proc_9b.get('body') or {}).get('total_bytes') == 58, str(proc_9b))
    check('a3b_2ef090_no_ebp_prologue', data[va2fo(0x6f2ef090):va2fo(0x6f2ef090) + 4] == b'\x56\x57\x8b\xf9', data[va2fo(0x6f2ef090):va2fo(0x6f2ef090) + 4].hex())
    # 0x6f2ef094 call 6f33e1b0 -> 0x6f2ef099 mov ecx,eax -> 0x6f2ef09b call 6f31f1d0 (0<->1 flip!)
    check('a3c_2ef090_flip_bytes', data[va2fo(0x6f2ef099):va2fo(0x6f2ef09b)] == b'\x8b\xc8', data[va2fo(0x6f2ef099):va2fo(0x6f2ef09b)].hex())
    check('a3d_2ef090_tailjmp', data[va2fo(0x6f2ef0c5):va2fo(0x6f2ef0ca)] == b'\xe9' + struct.pack('<i', 0x6f2e9e70 - 0x6f2ef0ca), data[va2fo(0x6f2ef0c5):va2fo(0x6f2ef0ca)].hex())

    # FUN_6f34d480 = allyFilter (0x38) 3-mode applier
    b_34d480 = get_decompile('ev51a', '0x6f34d480')
    check('a4_34d480_body', b_34d480 and 'FUN_6f3b4fb0' in b_34d480 and 'FUN_6f31f1d0' in b_34d480 and 'FUN_6f355a20' in b_34d480, '')
    check('a4b_34d480_ecx_3c0', data[va2fo(0x6f34d489):va2fo(0x6f34d489) + 6] == b'\x8b\x8e\xc0\x03\x00\x00', data[va2fo(0x6f34d489):va2fo(0x6f34d489) + 6].hex())
    check('a4c_34d480_arms_61ec', data[va2fo(0x6f34d4a0):va2fo(0x6f34d4a2)] == b'\x33\xc9' and data[va2fo(0x6f34d4ba):va2fo(0x6f34d4bf)] == b'\xb9\x01\x00\x00\x00', '')
    check('a4d_34d480_caller', get_callers('ev51a', '0x6f34d480') == ['0x6f023310'] and [h[0] for h in e8_e9_callers(0x6f34d480)] == [0x6f0237ea], str(get_callers('ev51a', '0x6f34d480')))

    # FUN_6f3b4fb0 minimap primary color flag setter + FUN_6f355a20 button updater (8 official strings)
    b_3b4fb0 = get_decompile('ev51a', '0x6f3b4fb0')
    check('a5_3b4fb0_body', b_3b4fb0 and '0x638' in b_3b4fb0 and '0x620' in b_3b4fb0 and '0x61c' in b_3b4fb0, '')
    check('a5b_3b4fb0_callers', get_callers('ev51a', '0x6f3b4fb0') == ['0x6f34d480', '0x6f382140'] and sorted(h[0] for h in e8_e9_callers(0x6f3b4fb0)) == [0x6f34d49b, 0x6f34d4b5, 0x6f38309b], '')
    b_355a20 = get_decompile('ev51a', '0x6f355a20')
    check('a6_355a20_body', b_355a20 and '0x38' in b_355a20 and 'FUN_6f324ad0' in b_355a20 and 'FUN_6f0bba40' in b_355a20, '')
    btn_strs = [rstr(v) for v in (0x6f98c73c, 0x6f98c758, 0x6f98c774, 0x6f985f60, 0x6f985f80, 0x6f985fa0, 0x6f985fc0, 0x6f985fe4)]
    check('a6b_btn_strings', btn_strs == [
        'MiniMapAllyButtonOffEnabled', 'MiniMapAllyButtonOffPushed', 'MiniMapAllyButtonOffDisabled',
        'MiniMapAllyButtonActiveEnabled', 'MiniMapAllyButtonActivePushed', 'MiniMapAllyButtonActiveDisabled',
        'MiniMapAllyButtonInactiveEnabled', 'MiniMapAllyButtonInactivePushed',
    ], str(btn_strs))

    # FUN_6f3350c0 notify1: 'u3w+' + 'hgw+' callbacks + CGameUI 4 refresh targets
    b_3350c0 = get_decompile('ev51a', '0x6f3350c0')
    check('a7_3350c0_body', b_3350c0 and all(s in b_3350c0 for s in ('FUN_6f667470', 'FUN_6f6bd090', 'FUN_6f02f230', 'FUN_6f34f3a0', 'FUN_6f355080', 'FUN_6f3abb30', 'FUN_6f3be5c0', 'FUN_6f36a840')), '')
    check('a7b_tags_u3w_hgw', '0x2b773375' in (get_decompile('ev51a', '0x6f667470') or '') and '0x2b776768' in (get_decompile('ev51a', '0x6f6bd090') or ''), '')
    # callback 0x6f335140 (Ghidra not_in_procedure; PE bytes call 6f324c90 @5151 & 6f339390 @515b)
    check('a7c_335140_not_in_proc', (get_resolve('ev51a', '0x6f335140') or {}).get('found') is False, '')
    check('a7d_335140_calls', data[va2fo(0x6f335151)] == 0xe8 and (0x6f335156 + struct.unpack_from('<i', data, va2fo(0x6f335152))[0]) == 0x6f324c90
          and data[va2fo(0x6f33515b)] == 0xe8 and (0x6f335160 + struct.unpack_from('<i', data, va2fo(0x6f33515c))[0]) == 0x6f339390, '')
    # callback 0x6f335170 -> FUN_6f6a1200 -> FUN_6f339390
    check('a7e_335170_and_6a1200', ((get_resolve('ev51a', '0x6f335170') or {}).get('procedure') or {}).get('address') == '0x6f335170'
          and 'FUN_6f339390' in (get_decompile('ev51a', '0x6f6a1200') or ''), '')
    check('a7f_36a840_calls_3393e0', 'FUN_6f3393e0' in (get_decompile('ev51a', '0x6f36a840') or ''), '')
    check('a7g_3350c0_callers', get_callers('ev51a', '0x6f3350c0') == ['0x6f209b80', '0x6f226de0', '0x6f31f1d0', '0x6f356f30']
          and sorted(h[0] for h in e8_e9_callers(0x6f3350c0)) == [0x6f209c4e, 0x6f226eab, 0x6f31f1de, 0x6f357210], '')
    check('a7h_356f30_replay_view', 'Switching replay view to %s' in (get_decompile('ev51e', '0x6f356f30') or ''), '')

    # FUN_6f3c0880 notify2 -> FUN_6f3c1420 (Ally Resource Multiboard rebuild)
    b_3c0880 = get_decompile('ev51a', '0x6f3c0880')
    b_3c1420 = get_decompile('ev51a', '0x6f3c1420')
    check('a8_3c0880_body', b_3c0880 and all(s in b_3c0880 for s in ('DAT_6fbe6e68', 'DAT_6fbe6e58', 'DAT_6fbe6e5c', 'FUN_6f3c1420')), '')
    check('a8b_3c1420_multiboard', b_3c1420 and all(s in b_3c1420 for s in ('FUN_6f24d440', 'FUN_6f3266b0', '%u/%u', '0xff00ff00', '0xffffff00', '0xffff0000')), '')
    check('a8c_3c0880_callers', get_callers('ev51a', '0x6f3c0880') == ['0x6f31f1d0'] and e8_e9_callers(0x6f3c0880) == [(0x6f31f1e3, 'jmp')], '')

    # =========================================================================
    # B. 面A·FUN_6f32df50 极性勘误终裁 + rec+0xe0/+0xf0 字段语义定谳
    # =========================================================================
    # Raw machine code + REA asm: +0xf0 JZ fail (must be != 0); +0xe0 JNZ fail (must be == 0)!
    fo_df = va2fo(0x6f32df50)
    check('b1_32df50_f0_lea', data[fo_df + 3:fo_df + 9] == b'\x8d\x8e\xf0\x00\x00\x00', data[fo_df + 3:fo_df + 9].hex())
    check('b1b_32df50_f0_jz_7416', data[fo_df + 0x10:fo_df + 0x12] == b'\x74\x16', data[fo_df + 0x10:fo_df + 0x12].hex())
    check('b1c_32df50_e0_lea', data[fo_df + 0x12:fo_df + 0x18] == b'\x8d\x8e\xe0\x00\x00\x00', data[fo_df + 0x12:fo_df + 0x18].hex())
    check('b1d_32df50_e0_jnz_7507', data[fo_df + 0x1f:fo_df + 0x21] == b'\x75\x07', data[fo_df + 0x1f:fo_df + 0x21].hex())
    asm_df = get_asm('ev51d', '0x6f32df50')
    check('b1e_32df50_rea_asm', asm_df and 'JZ 0x6f32df78' in asm_df and 'JNZ 0x6f32df78' in asm_df, (asm_df or '')[:200])
    b_df = get_decompile('ev51b', '0x6f32df50')
    check('b1f_32df50_rea_decompile', b_df and 'if (iVar1 != 0)' in b_df and 'if (iVar1 == 0)' in b_df, (b_df or '')[:200])
    check('b1g_32df50_single_caller', get_callers('ev51b', '0x6f32df50') == ['0x6f31f0d0'] and e8_e9_callers(0x6f32df50) == [(0x6f31f120, 'call')], '')

    # FUN_6f1cbea0 SetPlayerState offset formula: add ecx,4 (83 c1 04); shl ecx,4 (c1 e1 04) -> (state+4)*0x10
    # state=10 -> +0xe0 (PLAYER_STATE_OBSERVER_ON_DEATH); state=11 -> +0xf0 (PLAYER_STATE_OBSERVER)
    check('b2_1cbea0_offset_formula', data[va2fo(0x6f1cbeda):va2fo(0x6f1cbee0)] == b'\x83\xc1\x04\xc1\xe1\x04', data[va2fo(0x6f1cbeda):va2fo(0x6f1cbee0)].hex())
    check('b2b_state_10_11_math', ((10 + 4) << 4) == 0xe0 and ((11 + 4) << 4) == 0xf0, '')
    # IsPlayerObserver (0x6f1e8170) reads +0xf0; FUN_6f1c4fa0 reads +0xf0; FUN_6f249320 reads +0xe0
    check('b2c_observer_f0', data[va2fo(0x6f1e8181):va2fo(0x6f1e8187)] == b'\x8d\x88\xf0\x00\x00\x00', data[va2fo(0x6f1e8181):va2fo(0x6f1e8187)].hex())
    check('b2d_1c4fa0_f0_wrapper', data[va2fo(0x6f1c4fa0):va2fo(0x6f1c4fa7)] == b'\x81\xc1\xf0\x00\x00\x00\xe9', data[va2fo(0x6f1c4fa0):va2fo(0x6f1c4fa7)].hex())
    check('b2e_249320_e0_wrapper', data[va2fo(0x6f249320):va2fo(0x6f249327)] == b'\x81\xc1\xe0\x00\x00\x00\xe9', data[va2fo(0x6f249320):va2fo(0x6f249327)].hex())

    # Single FUN_6f039900 write site near +0xf0 = 0x6f24cf45 in FUN_6f24cf30
    hits_39900 = []
    for i in range(len(t_bytes) - 5):
        if t_bytes[i] in (0xe8, 0xe9):
            rel = struct.unpack_from('<i', t_bytes, i + 1)[0]
            if (t_va + i + 5 + rel) & 0xffffffff == 0x6f039900:
                if b'\xf0\x00\x00\x00' in t_bytes[max(0, i - 24):i]:
                    hits_39900.append(t_va + i)
    check('b3_single_39900_f0', hits_39900 == [0x6f24cf45], [hex(x) for x in hits_39900])
    check('b3b_24cf30_callers', get_callers('ev51d', '0x6f24cf30') == ['0x6f24a7c0', '0x6f24bee0', '0x6f282510'], str(get_callers('ev51d', '0x6f24cf30')))

    # =========================================================================
    # C. 面A·FUN_6f187220 -> FUN_6f134be0 -> 0x6f7784c0 ([+0x54]&0x10 动画混合旗)
    # =========================================================================
    check('c1_187220_chain', '0x20' in (get_decompile('ev51b', '0x6f187220') or '') and '0x98' in (get_decompile('ev51b', '0x6f187220') or '') and '0x54' in (get_decompile('ev51b', '0x6f187220') or ''), '')
    res_84c0 = get_resolve('ev51b', '0x6f7784c0')
    proc_84c0 = (res_84c0 or {}).get('procedure') or {}
    rngs_84c0 = (proc_84c0.get('body') or {}).get('ranges') or []
    check('c2_7784c0_noncontig', proc_84c0.get('address') == '0x6f134be0' and any(r['start'] == '0x6f7784c0' for r in rngs_84c0), str(rngs_84c0))
    check('c2b_7784c0_bytes', data[va2fo(0x6f7784c0):va2fo(0x6f7784c7)] == b'\x8b\x41\x54\x83\xe0\x10\xc3', data[va2fo(0x6f7784c0):va2fo(0x6f7784c7)].hex())
    check('c2c_7784c0_jcc_only', e8_e9_callers(0x6f7784c0) == [] and jcc_callers(0x6f7784c0) == [(0x6f134be8, 'jcc')], str(jcc_callers(0x6f7784c0)))

    # Two writers of [+0x54] |= 0x10: FUN_6f1330d0 (non-contig tail 0x6f777b50..bf6) + FUN_6f774a60
    b_1330d0 = get_decompile('ev51f', '0x6f1330d0')
    check('c3_1330d0_blend_toggle', b_1330d0 and 'uVar2 | 0x10' in b_1330d0 and 'uVar2 & 0xffffffef' in b_1330d0 and 'AUCAnimObjBlendStatus' in b_1330d0, '')
    check('c3b_blend_rtti_str', rstr(0x6fbb4b90) == '.?AUCAnimObjBlendStatus@@', repr(rstr(0x6fbb4b90)))
    check('c3c_1330d0_callers', get_callers('ev51f', '0x6f1330d0') == ['0x6f183a30', '0x6f185d80'], str(get_callers('ev51f', '0x6f1330d0')))
    b_774a60 = get_decompile('ev51f', '0x6f774a60')
    check('c4_774a60_init_bit8_to_10', b_774a60 and '(param_1 & 8) != 0' in b_774a60 and 'in_EDX[0x15] | 0x10' in b_774a60 and 'in_ECX + 0x3a4' in b_774a60, '')
    check('c4b_774a60_caller', get_callers('ev51f', '0x6f774a60') == ['0x6f774c20'], str(get_callers('ev51f', '0x6f774a60')))
    # Consumers: serializer FUN_6f186330 / deserializer FUN_6f185d80 / pose blenders FUN_6f777a60, 6f778100, 6f77b560, 6f77c7f0
    check('c5_save_load_pair', 'FUN_6f134be0()' in (get_decompile('ev51d', '0x6f186330') or '') and 'FUN_6f1330d0()' in (get_decompile('ev51f', '0x6f185d80') or ''), '')
    check('c5b_pose_consumers', all('0x10' in (get_decompile(k, a) or '') for k, a in (
        ('ev51d', '0x6f777a60'), ('ev51d', '0x6f778100'), ('e235al', '0x6f77b560'), ('e235al', '0x6f77c7f0')
    )), '')

    # =========================================================================
    # D. 面B1·UI 投影矩阵 z 映射全链 + [CSimpleRegion+0x80] & [+0x7c]&2 极性勘正
    # =========================================================================
    asm_190000 = get_asm('ev51c', '0x6f190000')
    check('d1_190000_asm', asm_190000 and all(s in asm_190000 for s in ('CALL 0x6f0d30f0', 'CALL 0x6f1add40', 'CALL 0x6f0e3940', 'CALL 0x6f1ab2d0', 'CALL 0x6f0e3970')), '')
    # 0x6f190096: mov [esp+0x14], 0x43fa0000 (+500.0f); 0x6f19009e: mov [esp+0x10], 0xc3fa0000 (-500.0f)
    check('d1b_190000_z_bounds', data[va2fo(0x6f190096):va2fo(0x6f19009e)] == b'\xc7\x44\x24\x14\x00\x00\xfa\x43'
          and data[va2fo(0x6f19009e):va2fo(0x6f1900a6)] == b'\xc7\x44\x24\x10\x00\x00\xfa\xc3', '')
    # 0x6f1900e9: mov [ebp-4], 0xbf800000 (-1.0f) for col2 scale
    check('d1c_190000_col2_neg1', data[va2fo(0x6f1900e9):va2fo(0x6f1900f0)] == b'\xc7\x45\xfc\x00\x00\x80\xbf', data[va2fo(0x6f1900e9):va2fo(0x6f1900f0)].hex())

    asm_d30f0 = get_asm('ev51c', '0x6f0d30f0')
    check('d2_d30f0_asm', asm_d30f0 and 'MOVSS dword ptr [ECX + 0x28], XMM5' in asm_d30f0 and 'MOVSS dword ptr [ECX + 0x38], XMM2' in asm_d30f0 and 'RET 0x18' in asm_d30f0, '')
    check('d2b_d30f0_const_2f', struct.unpack_from('<f', data, va2fo(0x6f95ad98))[0] == 2.0, '')
    check('d2c_d30f0_ret18', data[va2fo(0x6f0d31c9):va2fo(0x6f0d31cc)] == b'\xc2\x18\x00', '')

    b_f1010 = get_decompile('glmat', '0x6f0f1010')
    b_f0f30 = get_decompile('e0231w', '0x6f0f0f30')
    check('d3_gl_dual_negate', b_f1010 and 'param_1[10] ^ 0x80000000' in b_f1010 and 'glMatrixMode(0x1701)' in b_f1010
          and b_f0f30 and 'param_1[8] ^ 0x80000000' in b_f0f30 and 'glMatrixMode(0x1700)' in b_f0f30, '')

    # CSimpleTop slot11 FUN_6f0b7e50 calls FUN_6f190000 right before slot12 FUN_6f0b7c90 -> FUN_6f0c0260
    asm_7e50 = get_asm('ev51c', '0x6f0b7e50')
    check('d4_7e50_calls_190000', asm_7e50 and 'CALL 0x6f190000' in asm_7e50 and '[EBX + 0xfc]' in asm_7e50 and '[EBX + 0xf8]' in asm_7e50, '')
    check('d4b_190000_callers', get_callers('ev51c', '0x6f190000') == ['0x6f0a27a0', '0x6f0b7e50', '0x6f2d7cc0']
          and sorted(h[0] for h in e8_e9_callers(0x6f190000)) == [0x6f0a27f0, 0x6f0b7eca, 0x6f2d7d2c], '')

    # FUN_6f0c0260 z = rec+0x18 * (-500.0f) @ 0x6f95ce5c
    check('d5_neg500_const', struct.unpack_from('<I', data, va2fo(0x6f95ce5c))[0] == 0xc3fa0000
          and struct.unpack_from('<f', data, va2fo(0x6f95ce5c))[0] == -500.0, hex(struct.unpack_from('<I', data, va2fo(0x6f95ce5c))[0]))
    check('d5b_ev34g_has_neg500', '0x6f95ce5c' in open(os.path.join(RAW, RAWS['ev34g']), encoding='utf-8').read().lower(), '')

    # CSimpleRegion +0x80: ctor init 1.0f (0x6f0bf7a5), slot10 setter FUN_6f0bf980, slot11 getter FUN_6f0bf890
    check('d6_bf980_bf890', '0x80' in (get_decompile('ev51c', '0x6f0bf980') or '') and '0x80' in (get_decompile('e0223a', '0x6f0bf890') or ''), '')
    for vt, exp_s9 in ((0x6f95cd88, 0x6f0bf8f0), (0x6f95cdc4, 0x6f0bf8f0), (0x6f95ce00, 0x6f0c0790)):
        check(f'd6b_vt_{vt:x}_slots_9_11', [r32(vt + k * 4) for k in (9, 10, 11)] == [exp_s9, 0x6f0bf980, 0x6f0bf890], '')
    check('d6c_bf980_vtable_only', data_dword_refs(0x6f0bf980) == [('.rdata', 0x6f95cdb0), ('.rdata', 0x6f95cdec), ('.rdata', 0x6f95ce28)] and e8_e9_callers(0x6f0bf980) == [], '')

    # World-space 3D overlay depth writers:
    # CStatBar / CHeroLevelBar slot 31 = FUN_6f3b06a0: sets [region+0x7c] |= 2 AND calls region->vt+0x28(depth)!!
    # CUnitTip slot 28 = FUN_6f3b0700: calls FUN_6f0c3580(depth) [5 regions vt+0x28] + 3 child regions vt+0x28!
    check('d7_statbar_herobar_slot31', r32(0x6f98f52c + 31 * 4) == 0x6f3b06a0 and r32(0x6f991010 + 31 * 4) == 0x6f3b06a0, '')
    check('d7b_3b06a0_sets_7c_bit1', data[va2fo(0x6f3b06b0):va2fo(0x6f3b06b4)] == b'\x83\x48\x7c\x02'
          and data[va2fo(0x6f3b06d4):va2fo(0x6f3b06d8)] == b'\x83\x48\x7c\x02', '')
    check('d7c_unittip_slot28', r32(0x6f9949a0 + 28 * 4) == 0x6f3b0700 and get_callers('ev51d', '0x6f0c3580') == ['0x6f3b0700'], '')
    check('d7d_0c3580_five_slot10', (get_decompile('ev51d', '0x6f0c3580') or '').count('+ 0x28') == 5, '')

    # Closed-form z-mapping verification across all 3 UI projection paths + record[0] bit2 polarity
    # Path 1 (FUN_6f175550): ortho(0, 500) -> z_ndc = +z/250 - 1, z_depth = z/500
    # Path 2 (FUN_6f190000): ortho(-500,+500) * diag(1,1,-1) -> z_ndc = -z/500, z_depth = (1 - z/500)/2
    #   With FUN_6f0c0260 batch z = d * (-500): z_ndc = +d, z_depth = (d + 1)/2
    # Path 3 (FUN_6f0d6990 / FUN_6f0e0740): ortho(-1,+1) -> z_ndc = +z, z_depth = (z + 1)/2
    check('d8_path1_175550', 'FUN_6f0d30f0(fVar5,uVar6,uVar8,uVar10,0,0x43fa0000)' in (get_decompile('e0268n', '0x6f175550') or ''), '')
    check('d8b_path3_d6990_e0740', '0xbf800000' in (get_decompile('e0234f', '0x6f0d6990') or '') and '0x3f800000' in (get_decompile('e0234f', '0x6f0d6990') or '')
          and 'FUN_6f0d6990(' in (get_decompile('ev50d', '0x6f0e0740') or ''), '')
    # record[0] polarity (e0234:300 eff = (1<<bit) & ~block & 0x7f):
    eff_bit2_0xf = ((1 << 2) & (~0xf) & 0x7f) != 0   # False -> GL_ALWAYS (0x207)
    eff_bit2_0xb = ((1 << 2) & (~0xb) & 0x7f) != 0   # True  -> GL_LEQUAL (0x203)
    check('d8c_bit2_polarity_math', (eff_bit2_0xf is False) and (eff_bit2_0xb is True), f'0xf={eff_bit2_0xf} 0xb={eff_bit2_0xb}')
    # Batch z algebra under Path 2:
    z_ndc_p2 = lambda d: -((d * -500.0) / 500.0)
    z_dep_p2 = lambda d: (z_ndc_p2(d) + 1.0) / 2.0
    check('d8d_batch_z_algebra', abs(z_dep_p2(1.0) - 1.0) < 1e-9 and abs(z_dep_p2(0.0) - 0.5) < 1e-9 and abs(z_dep_p2(-1.0) - 0.0) < 1e-9, '')

    # =========================================================================
    # E. 面B2·(e′) CLayoutFrame 域（ctor / 槽面 / 与 CFrame 关系 + e0140 未决4）
    # =========================================================================
    b_bc420 = get_decompile('e235n', '0x6f0bc420')
    check('e1_bc420_body', b_bc420 and 'CLayoutFrame::vftable' in b_bc420 and 'in_ECX[1] = 9;' in b_bc420 and '0x3f800000' in b_bc420, '')
    check('e2_bc420_callers_3', get_callers('ev51c', '0x6f0bc420') == ['0x6f0a0b80', '0x6f0b8c00', '0x6f0bf740']
          and sorted(h[0] for h in e8_e9_callers(0x6f0bc420)) == [0x6f0a0bc5, 0x6f0b8c29, 0x6f0bf769], '')
    # CFrame ctor 0x6f0a0b80: lea ecx,[esi+0xb4] @a0bb8 -> call 6f0bc420 @a0bc5 -> dual vtable 6f95a760/6f95a848
    check('e3_cframe_ctor_sub_b4', data[va2fo(0x6f0a0bb8):va2fo(0x6f0a0bbe)] == b'\x8d\x8e\xb4\x00\x00\x00'
          and data[va2fo(0x6f0a0bca):va2fo(0x6f0a0bd0)] == b'\xc7\x06' + struct.pack('<I', 0x6f95a760)
          and data[va2fo(0x6f0a0bd0):va2fo(0x6f0a0bda)] == b'\xc7\x86\xb4\x00\x00\x00' + struct.pack('<I', 0x6f95a848), '')
    # CSimpleTop ctor 0x6f0b6a00: calls 6f0a0b80, writes 6f95c768 (+0) and 6f95c850 (+0xb4)
    check('e4_csimpletop_dual_vt', data[va2fo(0x6f0b6a38):va2fo(0x6f0b6a3e)] == b'\xc7\x06' + struct.pack('<I', 0x6f95c768)
          and data[va2fo(0x6f0b6a44):va2fo(0x6f0b6a4e)] == b'\xc7\x86\xb4\x00\x00\x00' + struct.pack('<I', 0x6f95c850), '')

    # Full RTTI COL->CHD->BaseClassArray verification across 10 vtables
    expected_rtti = {
        0x6f95cb54: (0x00, '.?AVCLayoutFrame@@', [('.?AVCLayoutFrame@@', (0, -1, 0))]),
        0x6f95a760: (0x00, '.?AVCFrame@@', [('.?AVCFrame@@', (0, -1, 0)), ('.?AVCLayer@@', (0, -1, 0)), ('.?AVCObserver@@', (0, -1, 0)), ('.?AVTRefCnt@@', (0, -1, 0)), ('.?AVCLayoutFrame@@', (0xb4, -1, 0))]),
        0x6f95a848: (0xb4, '.?AVCFrame@@', [('.?AVCFrame@@', (0, -1, 0)), ('.?AVCLayer@@', (0, -1, 0)), ('.?AVCObserver@@', (0, -1, 0)), ('.?AVTRefCnt@@', (0, -1, 0)), ('.?AVCLayoutFrame@@', (0xb4, -1, 0))]),
        0x6f95c768: (0x00, '.?AVCSimpleTop@@', [('.?AVCSimpleTop@@', (0, -1, 0)), ('.?AVCFrame@@', (0, -1, 0)), ('.?AVCLayer@@', (0, -1, 0)), ('.?AVCObserver@@', (0, -1, 0)), ('.?AVTRefCnt@@', (0, -1, 0)), ('.?AVCLayoutFrame@@', (0xb4, -1, 0))]),
        0x6f95c850: (0xb4, '.?AVCSimpleTop@@', [('.?AVCSimpleTop@@', (0, -1, 0)), ('.?AVCFrame@@', (0, -1, 0)), ('.?AVCLayer@@', (0, -1, 0)), ('.?AVCObserver@@', (0, -1, 0)), ('.?AVTRefCnt@@', (0, -1, 0)), ('.?AVCLayoutFrame@@', (0xb4, -1, 0))]),
        0x6f95c8a4: (0x00, '.?AVCSimpleFrame@@', [('.?AVCSimpleFrame@@', (0, -1, 0)), ('.?AVCLayoutFrame@@', (0, -1, 0))]),
        0x6f95cd88: (0x00, '.?AVCSimpleRegion@@', [('.?AVCSimpleRegion@@', (0, -1, 0)), ('.?AVCLayoutFrame@@', (0, -1, 0))]),
        0x6f95cdc4: (0x00, '.?AVCSimpleTexture@@', [('.?AVCSimpleTexture@@', (0, -1, 0)), ('.?AVCSimpleRegion@@', (0, -1, 0)), ('.?AVCLayoutFrame@@', (0, -1, 0))]),
        0x6f95ce00: (0x00, '.?AVCSimpleFontString@@', [('.?AVCSimpleFontString@@', (0, -1, 0)), ('.?AVCSimpleRegion@@', (0, -1, 0)), ('.?AVCLayoutFrame@@', (0, -1, 0))]),
        0x6f9949a0: (0x00, '.?AVCUnitTip@@', [('.?AVCUnitTip@@', (0, -1, 0)), ('.?AVCSimpleFrame@@', (0, -1, 0)), ('.?AVCLayoutFrame@@', (0, -1, 0))]),
    }
    for vt, (exp_off, exp_td, exp_bases) in expected_rtti.items():
        sig, off, td_name, nb, bases = read_rtti(vt)
        check(f'e5_rtti_{vt:x}', sig == 0 and off == exp_off and td_name == exp_td and bases == exp_bases, f'got off=0x{off:x} td={td_name} bases={bases}')

    # 9-slot CLayoutFrame vs CFrame_sub vs CSimpleTop_sub comparison
    check('e6_vt_cb54', [r32(0x6f95cb54 + k * 4) for k in range(9)] == [0x6f0bd310, 0x6f0bd240, 0x6f0bc7a0, 0x6f0bd920, 0x6f0bce10, 0x6f0bd7e0, 0x6f0bce40, 0x6f0bcdf0, 0x6f0b9740], '')
    check('e6b_vt_a848', [r32(0x6f95a848 + k * 4) for k in range(9)] == [0x6f0a1f00, 0x6f0bd240, 0x6f0a118a, 0x6f0a2730, 0x6f0bce10, 0x6f0a26b0, 0x6f0bce40, 0x6f0bcdf0, 0x6f0a1b70], '')
    check('e6c_vt_c850', [r32(0x6f95c850 + k * 4) for k in range(9)] == [0x6f0a1f00, 0x6f0bd240, 0x6f0b6fc0, 0x6f0a2730, 0x6f0bce10, 0x6f0a26b0, 0x6f0bce40, 0x6f0bcdf0, 0x6f0a1b70], '')
    # Adjustor thunks: 0x6f0a118a (sub ecx,0xb4; jmp 6f0a11a0), 0x6f0b6fc0 (sub ecx,0xb4; jmp 6f0b7050)
    check('e6d_adjustor_thunks', data[va2fo(0x6f0a118a):va2fo(0x6f0a1190)] == b'\x81\xe9\xb4\x00\x00\x00'
          and data[va2fo(0x6f0b6fc0):va2fo(0x6f0b6fc6)] == b'\x81\xe9\xb4\x00\x00\x00', '')
    # CFrame_sub slot8 FUN_6f0a1b70 = ([ecx - 0xa8] >> 3) & 1 == ([CFrame+0x0c] >> 3) & 1 (closes e0140 未决4!)
    check('e7_a1b70_slot8_bytes', data[va2fo(0x6f0a1b70):va2fo(0x6f0a1b7d)] == b'\x8b\x81\x58\xff\xff\xff\xc1\xe8\x03\x83\xe0\x01\xc3', data[va2fo(0x6f0a1b70):va2fo(0x6f0a1b7d)].hex())
    check('e7b_a1b70_rea', '>> 3 & 1' in (get_decompile('ev51c', '0x6f0a1b70') or '') and '-0xa8' in (get_decompile('ev51c', '0x6f0a1b70') or ''), '')

    # =========================================================================
    # F. e0279:674 跨轨勘正素材（FUN_6f174d50 -> FUN_6f178060 E8 直呼）
    # =========================================================================
    check('f1_174d50_calls_178060', data[va2fo(0x6f174d59)] == 0xe8
          and (0x6f174d5e + struct.unpack_from('<i', data, va2fo(0x6f174d5a))[0]) == 0x6f178060, '')
    check('f2_174d50_single_e8', [h[0] for h in e8_e9_callers(0x6f174d50)] == [0x6f02773d], '')

    print(f'PASS={len(PASS)} FAIL={len(FAILS)}')
    if FAILS:
        for f in FAILS:
            print('  ERR:', f)
        sys.exit(1)

    lines = [
        'render-ev95 — RENDER-EV-95 零桥＋REA 双通道取证摘要（render 台账第 95 轮）',
        f'Game.dll sha256={DLL_SHA}',
        f'checks={len(PASS)}/{len(PASS)} PASS (fails=0); REA ev51-a..f 6 jobs / {total_calls} calls / 0 isError',
        '',
        '== 0. REA raw 哈希表（ev51-a..f 六件）==',
    ]
    for fn, h in raw_hashes:
        lines.append(f'  {fn}  sha256={h}')
    lines += [
        '',
        '== A. 面A·[0x6fbe61ec] 语义链 + 0x6f2ef09b 宿主回溯 + 两通知体（落 e0279 增补㉘）==',
        'A1 FUN_6f31f1d0（job18x1 在库）：if (in_ECX != DAT_6fbe61ec) { DAT_6fbe61ec = in_ECX; FUN_6f3350c0(); FUN_6f3c0880(); }；callers 恰 2 宿主 3 站 {0x6f2ef09b∈FUN_6f2ef090, 0x6f34d4a2+0x6f34d4bf∈FUN_6f34d480}（REA≡E8 1:1）。',
        'A2 0x6f2ef09b 宿主回溯定谳：resolve=FUN_6f2ef090（[0x6f2ef090,0x6f2ef0ca) 58B，首四字节 56 57 8b f9 无 push ebp 序言→解释 UPRES-EV2 零桥回扫失败）。体序：FUN_6f33e1b0()（DAT_6fbe61ec==0）→mov ecx,eax→FUN_6f31f1d0（0↔1 翻转）→循环 FUN_6f2e13b0×[this+0x184]→尾跳 JMP FUN_6f2e9e70。E-0194「DAT_6fbe61ec=TeamColor 面板当前对象 / case0xe=关闭面板」定谳勘误：实为队色过滤 0/1 旗，结算屏点击 ScoreScreenTeamColorButton 翻转 0↔1 并重绘玩家行色。',
        'A3 FUN_6f34d480（allyFilter 偏好 0x38 施加体，E-0127:36 在档；唯一 caller 0x6f0237ea∈FUN_6f023310）：ECX=[CGameUI+0x3c0]（小地图对象）；三档映射：param==0/默认→FUN_6f3b4fb0(1)+FUN_6f31f1d0(1)（全原色，MiniMapAllyButtonOff*）；param==1→FUN_6f3b4fb0(0)+FUN_6f31f1d0(1)（仅小地图盟友色，MiniMapAllyButtonInactive*）；param==2→FUN_6f3b4fb0(0)+FUN_6f31f1d0(0)（小地图+单位皆关系色，MiniMapAllyButtonActive*）；三臂均尾调 FUN_6f355a20 换装按钮三态贴图（八官方串 @0x6f98c73c..0x6f985fe4 字节直读）。FUN_6f3b4fb0=[minimap+0x638]=arg+[+0x620]=1+[+0x61c]=1，callers={FUN_6f34d480, FUN_6f382140}。',
        'A4 notify1 FUN_6f3350c0（123B；callers 恰 4={FUN_6f209b80/FUN_6f226de0 SetPlayerAlliance PASSIVE 臂, FUN_6f31f1d0 61ec 切换器, FUN_6f356f30 "Switching replay view to %s" 录像切视角}）：①枚举全部 CUnit（FUN_6f667470()=0x2b773375=\'u3w+\'）→回调 FUN_6f335170(28B)→FUN_6f6a1200→FUN_6f339390 重刷队色；②枚举全部迷雾幽灵影像（FUN_6f6bd090()=0x2b776768=\'hgw+\'）→回调 0x6f335140（Ghidra not_in_procedure，PE 直读 40B：FUN_6f324c90→FUN_6f339390）；③CGameUI（FUN_6f34f3a0）四刷新站：FUN_6f355080(1)（+0x3f4 vt+0x110）/FUN_6f34f630→FUN_6f3abb30（+0x178 vt+0x12c）/FUN_6f355620→FUN_6f3be5c0(0)（12 槽表重填）/[+0x3bc]→FUN_6f36a840（三精灵数组逐项 FUN_6f3393e0）。',
        'A5 notify2 FUN_6f3c0880（29B；唯一 caller=FUN_6f31f1d0 尾跳 0x6f31f1e3）：DAT_6fbe6e68≠0→清 DAT_6fbe6e58(u16)/DAT_6fbe6e5c(u32)→尾跳 FUN_6f3c1420（盟友资源多栏面板重建：FUN_6f24d440 盟友掩码→12 玩家环→四列 名称色 FUN_6f3266b0 / 金÷10 / 木÷10 / 人口 "%u/%u"+维持费绿黄红 0xff00ff00/0xffffff00/0xffff0000）。',
        '',
        '== B. 面A·FUN_6f32df50 极性勘误终裁 + rec+0xe0/+0xf0 字段语义定谳（落 e0279 增补㉘，互指 e0264）==',
        'B1 FUN_6f32df50（44B [0x6f32df50,0x6f32df7c)；唯一 caller 0x6f31f120∈FUN_6f31f0d0）机器码＋REA asm 双通道：0x6f32df53 LEA ECX,[ESI+0xf0]→CALL 6f039860→0x6f32df60 JZ(74 16) 返 0；0x6f32df62 LEA ECX,[ESI+0xe0]→CALL 6f039860→0x6f32df6f JNZ(75 07) 返 0；否则返 1。定谳勘误 e0264:154（及 e0279:1034 转引）：原「两格皆返 0 才返 1，任一非零→返 0」把 +0xf0 分支极性读反，真值为 (+0xf0 != 0) && (+0xe0 == 0)。',
        'B2 SetPlayerState 内层 FUN_6f1cbea0 字节钉 0x6f1cbeda `add ecx,4; shl ecx,4`（83 c1 04 c1 e1 04）＝`CPlayerWar3 + (state + 4) * 0x10`；对合 common.j（在档 ev-p2-initbase-closure/ev-r3-verdict_blizzardj）：state=10 ⇒ +0xe0 = PLAYER_STATE_OBSERVER_ON_DEATH（败后观察者旗，独立读包装 0x6f249320）；state=11 ⇒ +0xf0 = PLAYER_STATE_OBSERVER（观察者旗，IsPlayerObserver 0x6f1e8170 与 0x6f1c4fa0 直读，唯一 6f039900 写站 0x6f24cf45∈FUN_6f24cf30，callers={6f24a7c0,6f24bee0,6f282510}）。',
        'B3 语义合成：FUN_6f32df50(local_player) = `PLAYER_STATE_OBSERVER(+0xf0)!=0 && PLAYER_STATE_OBSERVER_ON_DEATH(+0xe0)==0`＝纯初始观察者谓词（排除败后观战者），解释 FUN_6f31f0d0 为何仅在此支扫描互盟玩家借用队色。',
        '',
        '== C. 面A·FUN_6f187220→FUN_6f134be0→0x6f7784c0（[+0x54]&0x10 动画混合使能旗）==',
        'C1 0x6f7784c0（7B `8b 41 54 83 e0 10 c3`）无 E8/E9 caller，仅 0x6f134be8 Jcc(0f 85) 尾跳（Ghidra 归为 FUN_6f134be0 非连续体第二段）。',
        'C2 位 0x10 唯二置位方：①FUN_6f1330d0（非连续体含 0x6f777b50..bf6；callers={FUN_6f183a30, FUN_6f185d80}）：非零支 `|=0x10` 分配逐节点混合状态数组 +0x6c 与剩余过渡时间数组 +0x70 并清零；零支 `&=~0x10` 并以官方 RTTI tag `.?AUCAnimObjBlendStatus@@`@0x6fbb4b90（Ordinal_403）释放 +0x6c 与 "delete[]" 释放 +0x70；②FUN_6f774a60（caller=FUN_6f774c20，CAnimData 初始化）：`(param_1 & 8) != 0` 时 `|=0x10` 同分配，并存 `[+0xe4] = [model+0x3a4]`（MODL BlendTime）。',
        'C3 消费方闭合：姿态求值 FUN_6f77b560/6f77c7f0（slerp 过渡 FUN_6f789780）、节点重置 FUN_6f777a60/6f778100（写 [+0x70][node]=[+0xe4]）、CSpriteUber 存档序列化/反序列化对 FUN_6f186330/6f185d80、及单位切换链 FUN_6f6a0b10→FUN_6f187220→FUN_6f35a2f0（经偏好 7 门控产位 8 喂给 FUN_6f774a60）。',
        '',
        '== D. 面B1·UI 投影矩阵 z 映射全链 + [CSimpleRegion+0x80]/[+0x7c]&2 极性勘正（落 e0223 增补节）==',
        'D1 三条 UI 正交投影链闭式汇总（全经 FUN_6f0d30f0 `m[10]=+2/(f-n), m[14]=-(f+n)/(f-n)`＋GL 上传 FUN_6f0f1010/6f0f0f30 双负相消⇒GL 裁剪坐标≡引擎裁剪坐标，glDepthRange(0,1)）：',
        '   - 链 1（合成层遍历二 FUN_6f175550，e0268n 在库）：ortho(rect, 0.0, +500.0) → z_ndc = +z/250 - 1, z_depth = z/500（z∈[0,500]→[0,1]）。',
        '   - 链 2（帧站 FUN_6f190000，callers 恰 3={FUN_6f0a27a0 CSpriteFrame, FUN_6f0b7e50 CSimpleTop 槽11, FUN_6f2d7cc0 菜单场景}，REA≡E8 1:1）：ortho(rect-center, -500.0, +500.0) 再 FUN_6f1add40 第 2 列×-1 → P[10]=-1/500, P[14]=0 → z_ndc = -z/500, z_depth = (1 - z/500)/2。',
        '   - 链 3（文本管线 FUN_6f0d6990 / FUN_6f0e0740，e0234f/ev50d 在库）：ortho(floor_rect, -1.0, +1.0) → z_ndc = +z, z_depth = (z+1)/2。',
        'D2 CSimpleTop 槽11 FUN_6f0b7e50（在槽12 FUN_6f0b7c90→FUN_6f0c0260 之前）无条件调用 FUN_6f190000 覆盖链 1 投影为链 2；批 flush FUN_6f0c0260 发射顶点 z_engine = rec+0x18 × (-500.0f)（[0x6f95ce5c]=0xc3fa0000=-500.0f）⇒ 代入链 2 得 z_ndc = +rec+0x18、z_depth = (rec+0x18 + 1)/2（rec+0x18=1.0→z_depth=1.0 远面；0.0→0.5；-1.0→0.0 近面）。',
        'D3 rec+0x18 源字段定谳（勘正 EV84a「尺度 scale」误名）：=[CSimpleRegion+0x80] 归一化 NDC 深度（ctor 0x6f0bf7a5 初值 1.0f；slot10 setter FUN_6f0bf980 / slot11 getter FUN_6f0bf890，三张 SIMPLE 表 0x6f95cd88/cdc4/ce00 共用；世界空间覆盖件写入方＝CStatBar/CHeroLevelBar slot31 FUN_6f3b06a0 与 CUnitTip slot28 FUN_6f3b0700→FUN_6f0c3580）。',
        'D4 [CSimpleRegion+0x7c]&2 与 record[0] bit2 极性勘正（勘正 EV84a「平铺位」误名与 EV87 e0223:461 bit2 极性反转）：FUN_6f3b06a0 在写 [+0x80] 深度前同时执行 `or dword [region+0x7c], 2`（0x6f3b06b0/d4）；按 e0234:300 已证公式 `eff_bit = ((1<<bit) & ~block & 0x7f) != 0`（block=强制关掩码）：常态 2D UI（[+0x7c]&2==0）→record[0]=0xf（bit2=1 强制关）→eff_bit2=0→GL_ALWAYS(0x207)（无视 z_depth=1.0 恒画在 3D 场景之上）；3D 血条/状态条（[+0x7c]&2≠0）→FUN_6f0c0260 `AND ~4`→record[0]=0xb（bit2=0 不关）→eff_bit2=1→GL_LEQUAL(0x203)（按 [+0x80] 深度与 3D 场景深度缓冲遮挡测试）。四层机制完全自洽。',
        '',
        '== E. 面B2·(e′) CLayoutFrame 域闭合 + e0140 未决 4 收口（落 e0223 增补节）==',
        'E1 ctor FUN_6f0bc420（155B，e235n 在库）全镜像 callers 恰 3（REA≡E8 1:1）：{FUN_6f0a0b80 CFrame ctor (`lea ecx,[esi+0xb4]`), FUN_6f0b8c00 CSimpleFrame ctor (`+0`), FUN_6f0bf740 CSimpleRegion ctor (`+0`)}；9 槽主表 0x6f95cb54 与 dtor FUN_6f0bc680 均已在 e0140/e235n 闭合。',
        'E2 CFrame / CSimpleTop 与 CLayoutFrame 关系（10 张 vtable RTTI COL→CHD→BaseClassArray 全验）：CFrame 多重继承 `CLayer(0)→CObserver(0)→TRefCnt(0)` ＋ **次基 `CLayoutFrame` 于偏移 `+0xb4`（PMD=(180,-1,0)）**，双表主 0x6f95a760 / 副 0x6f95a848（CSimpleTop 派生自 CFrame，主 0x6f95c768 / 副 0x6f95c850）；SIMPLE 族（CSimpleFrame / CSimpleRegion / CSimpleTexture / CSimpleFontString / CUnitTip）单继承 CLayoutFrame 于 `+0`（PMD=(0,-1,0)）。',
        'E3 CFrame_sub(0x6f95a848) 9 槽覆写对照：继承 [1,4,6,7] 四槽，覆写 [0]0x6f0a1f00(事件派发+OnRect)、[2]0x6f0a118a(sub ecx,0xb4 adjustor thunk→6f0a11a0；CSimpleTop_sub 为 0x6f0b6fc0→6f0b7050)、[3]0x6f0a2730(SetRect 含 -0xa8 bit0x40 门)、[5]0x6f0a26b0(SetAlpha)、[8]0x6f0a1b70。',
        'E4 e0140 未决 4（vt+0x20 Y 基线门非基线实现）收口：CFrame_sub slot8 FUN_6f0a1b70 字节直证 `mov eax,[ecx-0xa8]; shr eax,3; and eax,1; ret`（8b 81 58 ff ff ff c1 e8 03 83 e0 01 c3）＝`([CFrame+0x0c] >> 3) & 1`（CLayer+0x0c 旗标 bit3）。',
        '',
        '== F. e0279:674 跨轨勘正素材收口（7f926637 移交④）==',
        'F1 FUN_6f174d50（0x6f174d59 字节直证 E8 rel32→FUN_6f178060，唯一 caller=0x6f02773d∈FUN_6f027700）：e0279:674 旧「FUN_6f178060 非 E8 直调进入形态」勘正成立（实为 E8 直调，系 Ghidra 未划 6f027700 函数边界导致假阴性）。',
    ]
    return lines


def main_cli():
    lines = main()
    content = '\n'.join(lines) + '\n'
    if '--write' in sys.argv:
        with open(SUMMARY, 'w', encoding='utf-8', newline='\n') as f:
            f.write(content)
        h = hashlib.sha256(content.encode('utf-8')).hexdigest()
        print(f'WROTE {SUMMARY} ({len(content)} bytes, sha256={h})')
    elif '--check' in sys.argv:
        existing = open(SUMMARY, 'rb').read()
        if existing == content.encode('utf-8'):
            h = hashlib.sha256(existing).hexdigest()
            print(f'CHECK OK {SUMMARY} (sha256={h})')
        else:
            print('CHECK FAILED: mismatch')
            sys.exit(1)
    else:
        print(content)


if __name__ == '__main__':
    main_cli()
