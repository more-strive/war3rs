# -*- coding: utf-8 -*-
"""probe_e0328_smfwrite_ev37.py -- E-0328 R575 取证窗（BATTLE-CINEWIRE-EV5 续棒）：
R573 沿留移交①-⑤域窗清账＝①0x6f2ee020＝CModelCinematic::入场登记 own-body 98 条（e0124 join·
PrefetchList/Sounds 双列表格式化）②0x6f3b23a0 五帧业务名全破案（12 建帧站全串实读＋五模式按钮帧槽
{SaveOnly/LoadOnly/SaveAndLoad/OverwriteOnly/DeleteOnly}＋五臂 edi 源定谳＝0x6f0bd7c0/0x6f09c760）
③[0x6fbc5420]＝图形设备单例类名定谳（CGxDeviceOpenGl COL 坐实＋双工厂＋总装写站＋getter/thunk 复钉）
④CGluePopupMenuWar3＝e0108 跨线 join＋主表 68 槽对拍覆写集 {1/34/35}＋次表槽2＋ctor A/dtor 前奏 B 全形
⑤0x6f74f630＝声音发射器族数组元素派发链＋caller 恰 1＝0x6f74f2d0（e0298 join）＋元素类名静态不收敛登记。
零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针。
--write 双跑 + --check 复跑同哈希；摘要落 evidence/summaries/e0328-smfwrite-ev37.txt。
"""
import hashlib
import json
import struct
import sys
import re

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = "evidence/summaries/e0328-smfwrite-ev37.txt"
EXPECT_GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

PASS = 0
FAIL = 0


def check(name, ok):
    global PASS, FAIL
    if ok:
        PASS += 1
        print(f"[PASS] {name}")
    else:
        FAIL += 1
        print(f"[FAIL] {name}")


def eq(name, got, want):
    check(f"{name} = {got!r} (want {want!r})", got == want)


def seq_check(ins, want, name):
    if len(ins) != len(want):
        check(f"{name} 条数 {len(ins)} vs {len(want)}", False)
        return
    bad = [
        (i, g, w)
        for i, (g, w) in enumerate(zip(ins, want))
        if (g[0], g[1], g[2]) != (w[0], w[1], w[2])
    ]
    check(f"{name} 全元组对拍（{len(ins)} 条·首错@{bad[0][0] if bad else '无'}）", not bad)


# ── PE 直读基建 ──
data = open(GAME, "rb").read()
e_lfanew = int.from_bytes(data[0x3C:0x40], "little")
nsec = int.from_bytes(data[e_lfanew + 6 : e_lfanew + 8], "little")
optsz = int.from_bytes(data[e_lfanew + 20 : e_lfanew + 22], "little")
base = int.from_bytes(data[e_lfanew + 24 + 28 : e_lfanew + 24 + 32], "little")
tbl = e_lfanew + 24 + optsz
secs = []
for i in range(nsec):
    s = data[tbl + 40 * i : tbl + 40 * (i + 1)]
    name = s[0:8].rstrip(b"\0").decode()
    vsize, va, rsize, raw = (int.from_bytes(s[k : k + 4], "little") for k in (8, 12, 16, 20))
    secs.append((name, base + va, vsize, raw, rsize))


def va2off(va):
    for _, sva, vsize, raw, rsize in secs:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    raise SystemExit(f"VA {va:#x} not in section")


def rd(va, n):
    o = va2off(va)
    return data[o : o + n]


def dword(va):
    return struct.unpack("<I", rd(va, 4))[0]


def cstr(va, maxn=96):
    b = rd(va, maxn)
    i = b.find(b"\0")
    return b[: i if i >= 0 else maxn].decode("utf-8", "replace")


tva = next(sv for nm, sv, _, _, _ in secs if nm == ".text")
traw_off = next(r for nm, sv, vs, r, rs in secs if nm == ".text")
traw = data[traw_off:]
trsize = next(rs for nm, sv, vs, r, rs in secs if nm == ".text")

md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
PROLOGUES = (b"\x55\x8b\xec", b"\x56\x8b\xf1", b"\x53\x8b\xd9", b"\x57\x8b\xf9", b"\x56\x8b\xf2")


def disasm(va, maxb=24576):
    off = va2off(va)
    ins = []
    for it in md.disasm(data[off : off + maxb], va):
        ins.append((it.address, it.size, f"{it.mnemonic} {it.op_str}"))
        if it.mnemonic in ("ret", "jmp"):
            k = off + it.address - va + it.size
            nxt = data[k : k + 3]
            if nxt[:1] == b"\xcc" or nxt[:3] in PROLOGUES:
                break
    return ins


def rel_callers(target):
    e8, e9 = [], []
    for op, sink in ((b"\xe8", e8), (b"\xe9", e9)):
        off = 0
        while True:
            k = traw.find(op, off)
            if k < 0 or k >= trsize - 5:
                break
            rel = struct.unpack_from("<i", traw, k + 1)[0]
            if tva + k + 5 + rel == target:
                sink.append(tva + k)
            off = k + 1
    return e8, e9


def dword_refs_all(va):
    out = []
    needle = struct.pack("<I", va)
    for nm, sva, vs, raw, rs in secs:
        blob = data[raw : raw + rs]
        p = blob.find(needle)
        while p >= 0:
            out.append((nm, sva + p))
            p = blob.find(needle, p + 1)
    return out


def col_name(vtbase):
    try:
        colp = dword(vtbase - 4)
        if dword(colp) != 0:
            return None
        td = dword(colp + 12)
        return cstr(td + 8)
    except SystemExit:
        return None


def host_entry(st, back=0x800):
    off = va2off(st)
    for p in range(off - 1, max(traw_off, off - back), -1):
        if data[p : p + 3] in PROLOGUES:
            return tva + (p - traw_off)
    return None


def one(va, n=16):
    o = va2off(va)
    it = next(md.disasm(data[o : o + n], va))
    return (it.address, it.size, f"{it.mnemonic} {it.op_str}")


eq("S0 Game.dll sha256", hashlib.sha256(data).hexdigest(), EXPECT_GAME_SHA)

REG98_SEQ = [
    (0x6f2ee020, 1, 'push ebp'),
    (0x6f2ee021, 2, 'mov ebp, esp'),
    (0x6f2ee023, 6, 'sub esp, 0x210'),
    (0x6f2ee029, 5, 'mov eax, dword ptr [0x6fb6a774]'),
    (0x6f2ee02e, 2, 'xor eax, ebp'),
    (0x6f2ee030, 3, 'mov dword ptr [ebp - 4], eax'),
    (0x6f2ee033, 1, 'push ebx'),
    (0x6f2ee034, 3, 'mov ebx, dword ptr [ebp + 8]'),
    (0x6f2ee037, 1, 'push esi'),
    (0x6f2ee038, 2, 'mov esi, ecx'),
    (0x6f2ee03a, 10, 'mov dword ptr [esi + 0x1bc], 0'),
    (0x6f2ee044, 2, 'test ebx, ebx'),
    (0x6f2ee046, 2, 'jne 0x6f2ee05c'),
    (0x6f2ee048, 1, 'pop esi'),
    (0x6f2ee049, 2, 'xor eax, eax'),
    (0x6f2ee04b, 1, 'pop ebx'),
    (0x6f2ee04c, 3, 'mov ecx, dword ptr [ebp - 4]'),
    (0x6f2ee04f, 2, 'xor ecx, ebp'),
    (0x6f2ee051, 5, 'call 0x6f771125'),
    (0x6f2ee056, 2, 'mov esp, ebp'),
    (0x6f2ee058, 1, 'pop ebp'),
    (0x6f2ee059, 3, 'ret 8'),
    (0x6f2ee05c, 1, 'push ebx'),
    (0x6f2ee05d, 5, 'call 0x6f2b07b0'),
    (0x6f2ee062, 6, 'mov dword ptr [ebp - 0x210], eax'),
    (0x6f2ee068, 2, 'test eax, eax'),
    (0x6f2ee06a, 2, 'je 0x6f2ee048'),
    (0x6f2ee06c, 5, 'push 0x104'),
    (0x6f2ee071, 6, 'lea edx, [ebp - 0x108]'),
    (0x6f2ee077, 2, 'mov ecx, ebx'),
    (0x6f2ee079, 5, 'call 0x6f154050'),
    (0x6f2ee07e, 6, 'lea eax, [ebp - 0x108]'),
    (0x6f2ee084, 1, 'push eax'),
    (0x6f2ee085, 5, 'call 0x6f1206e2'),
    (0x6f2ee08a, 1, 'dec eax'),
    (0x6f2ee08b, 2, 'js 0x6f2ee0ae'),
    (0x6f2ee08d, 3, 'lea ecx, [ecx]'),
    (0x6f2ee090, 7, 'mov cl, byte ptr [ebp + eax - 0x108]'),
    (0x6f2ee097, 3, 'cmp cl, 0x2e'),
    (0x6f2ee09a, 2, 'je 0x6f2ee0a6'),
    (0x6f2ee09c, 3, 'cmp cl, 0x5c'),
    (0x6f2ee09f, 2, 'je 0x6f2ee0ae'),
    (0x6f2ee0a1, 1, 'dec eax'),
    (0x6f2ee0a2, 2, 'jns 0x6f2ee090'),
    (0x6f2ee0a4, 2, 'jmp 0x6f2ee0ae'),
    (0x6f2ee0a6, 8, 'mov byte ptr [ebp + eax - 0x108], 0'),
    (0x6f2ee0ae, 5, 'push 0x6f97bbc0'),
    (0x6f2ee0b3, 6, 'lea eax, [ebp - 0x108]'),
    (0x6f2ee0b9, 1, 'push eax'),
    (0x6f2ee0ba, 5, 'push 0x6f952d1c'),
    (0x6f2ee0bf, 6, 'lea eax, [ebp - 0x20c]'),
    (0x6f2ee0c5, 5, 'push 0x104'),
    (0x6f2ee0ca, 1, 'push eax'),
    (0x6f2ee0cb, 5, 'call 0x6f1205d4'),
    (0x6f2ee0d0, 3, 'add esp, 0x14'),
    (0x6f2ee0d3, 6, 'lea ecx, [ebp - 0x20c]'),
    (0x6f2ee0d9, 5, 'call 0x6f02a650'),
    (0x6f2ee0de, 2, 'test eax, eax'),
    (0x6f2ee0e0, 2, 'je 0x6f2ee0f3'),
    (0x6f2ee0e2, 1, 'push esi'),
    (0x6f2ee0e3, 5, 'mov edx, 0x6f2b07e0'),
    (0x6f2ee0e8, 6, 'lea ecx, [ebp - 0x20c]'),
    (0x6f2ee0ee, 5, 'call 0x6f02a100'),
    (0x6f2ee0f3, 1, 'push edi'),
    (0x6f2ee0f4, 5, 'push 0x6f97bbe0'),
    (0x6f2ee0f9, 6, 'lea eax, [ebp - 0x108]'),
    (0x6f2ee0ff, 1, 'push eax'),
    (0x6f2ee100, 5, 'push 0x6f952d1c'),
    (0x6f2ee105, 6, 'lea edi, [esi + 0x1d8]'),
    (0x6f2ee10b, 5, 'push 0x104'),
    (0x6f2ee110, 1, 'push edi'),
    (0x6f2ee111, 5, 'call 0x6f1205d4'),
    (0x6f2ee116, 3, 'add esp, 0x14'),
    (0x6f2ee119, 2, 'mov ecx, edi'),
    (0x6f2ee11b, 5, 'call 0x6f02a650'),
    (0x6f2ee120, 2, 'test eax, eax'),
    (0x6f2ee122, 2, 'jne 0x6f2ee126'),
    (0x6f2ee124, 2, 'mov byte ptr [edi], al'),
    (0x6f2ee126, 5, 'push 0x104'),
    (0x6f2ee12b, 1, 'push ebx'),
    (0x6f2ee12c, 6, 'lea eax, [esi + 0x2dc]'),
    (0x6f2ee132, 1, 'push eax'),
    (0x6f2ee133, 5, 'call 0x6f120634'),
    (0x6f2ee138, 3, 'mov eax, dword ptr [ebp + 0xc]'),
    (0x6f2ee13b, 6, 'mov dword ptr [esi + 0x1cc], eax'),
    (0x6f2ee141, 5, 'call 0x6f154d30'),
    (0x6f2ee146, 3, 'mov ecx, dword ptr [ebp - 4]'),
    (0x6f2ee149, 1, 'pop edi'),
    (0x6f2ee14a, 6, 'mov dword ptr [esi + 0x1b4], eax'),
    (0x6f2ee150, 2, 'xor ecx, ebp'),
    (0x6f2ee152, 6, 'mov dword ptr [esi + 0x1b0], eax'),
    (0x6f2ee158, 6, 'mov eax, dword ptr [ebp - 0x210]'),
    (0x6f2ee15e, 1, 'pop esi'),
    (0x6f2ee15f, 1, 'pop ebx'),
    (0x6f2ee160, 5, 'call 0x6f771125'),
    (0x6f2ee165, 2, 'mov esp, ebp'),
    (0x6f2ee167, 1, 'pop ebp'),
    (0x6f2ee168, 3, 'ret 8'),
]

FACT39_SEQ = [
    (0x6f0e8900, 1, 'push ebp'),
    (0x6f0e8901, 2, 'mov ebp, esp'),
    (0x6f0e8903, 2, 'push -1'),
    (0x6f0e8905, 5, 'push 0x6f8b71b1'),
    (0x6f0e890a, 6, 'mov eax, dword ptr fs:[0]'),
    (0x6f0e8910, 1, 'push eax'),
    (0x6f0e8911, 3, 'sub esp, 8'),
    (0x6f0e8914, 5, 'mov eax, dword ptr [0x6fb6a774]'),
    (0x6f0e8919, 2, 'xor eax, ebp'),
    (0x6f0e891b, 1, 'push eax'),
    (0x6f0e891c, 3, 'lea eax, [ebp - 0xc]'),
    (0x6f0e891f, 6, 'mov dword ptr fs:[0], eax'),
    (0x6f0e8925, 2, 'push 0'),
    (0x6f0e8927, 2, 'push 9'),
    (0x6f0e8929, 5, 'push 0x6f95da14'),
    (0x6f0e892e, 5, 'push 0xbfc'),
    (0x6f0e8933, 5, 'call 0x6f120628'),
    (0x6f0e8938, 3, 'mov dword ptr [ebp - 0x10], eax'),
    (0x6f0e893b, 3, 'mov dword ptr [ebp - 0x14], eax'),
    (0x6f0e893e, 7, 'mov dword ptr [ebp - 4], 0'),
    (0x6f0e8945, 2, 'test eax, eax'),
    (0x6f0e8947, 2, 'je 0x6f0e895f'),
    (0x6f0e8949, 2, 'mov ecx, eax'),
    (0x6f0e894b, 5, 'call 0x6f0e8630'),
    (0x6f0e8950, 3, 'mov ecx, dword ptr [ebp - 0xc]'),
    (0x6f0e8953, 7, 'mov dword ptr fs:[0], ecx'),
    (0x6f0e895a, 1, 'pop ecx'),
    (0x6f0e895b, 2, 'mov esp, ebp'),
    (0x6f0e895d, 1, 'pop ebp'),
    (0x6f0e895e, 1, 'ret '),
    (0x6f0e895f, 2, 'xor eax, eax'),
    (0x6f0e8961, 3, 'mov ecx, dword ptr [ebp - 0xc]'),
    (0x6f0e8964, 7, 'mov dword ptr fs:[0], ecx'),
    (0x6f0e896b, 1, 'pop ecx'),
    (0x6f0e896c, 2, 'mov esp, ebp'),
    (0x6f0e896e, 1, 'pop ebp'),
    (0x6f0e896f, 1, 'ret '),
    (0x6f0e8970, 6, 'mov eax, dword ptr [ecx + 0x578]'),
    (0x6f0e8976, 1, 'ret '),
]

CTOR42_SEQ = [
    (0x6f0e8630, 1, 'push esi'),
    (0x6f0e8631, 2, 'mov esi, ecx'),
    (0x6f0e8633, 5, 'call 0x6f0e3ee0'),
    (0x6f0e8638, 6, 'mov dword ptr [esi], 0x6f95d960'),
    (0x6f0e863e, 2, 'mov eax, esi'),
    (0x6f0e8640, 10, 'mov dword ptr [esi + 0xb84], 0'),
    (0x6f0e864a, 10, 'mov dword ptr [esi + 0xb88], 0'),
    (0x6f0e8654, 10, 'mov dword ptr [esi + 0xb8c], 0'),
    (0x6f0e865e, 10, 'mov dword ptr [esi + 0xb90], 0'),
    (0x6f0e8668, 10, 'mov dword ptr [esi + 0xb94], 0'),
    (0x6f0e8672, 10, 'mov dword ptr [esi + 0xb98], 0'),
    (0x6f0e867c, 10, 'mov dword ptr [esi + 0xb9c], 0'),
    (0x6f0e8686, 10, 'mov dword ptr [esi + 0xba0], 0'),
    (0x6f0e8690, 10, 'mov dword ptr [esi + 0xba4], 0'),
    (0x6f0e869a, 10, 'mov dword ptr [esi + 0xba8], 0'),
    (0x6f0e86a4, 10, 'mov dword ptr [esi + 0xbac], 0'),
    (0x6f0e86ae, 10, 'mov dword ptr [esi + 0xbb0], 0'),
    (0x6f0e86b8, 10, 'mov dword ptr [esi + 0xbb4], 0'),
    (0x6f0e86c2, 10, 'mov dword ptr [esi + 0xbb8], 0'),
    (0x6f0e86cc, 10, 'mov dword ptr [esi + 0xbbc], 0'),
    (0x6f0e86d6, 10, 'mov dword ptr [esi + 0xbd4], 0'),
    (0x6f0e86e0, 10, 'mov dword ptr [esi + 0xbd8], 0'),
    (0x6f0e86ea, 10, 'mov dword ptr [esi + 0xbdc], 0'),
    (0x6f0e86f4, 10, 'mov dword ptr [esi + 0xbe4], 0'),
    (0x6f0e86fe, 10, 'mov dword ptr [esi + 0xbe8], 0'),
    (0x6f0e8708, 10, 'mov dword ptr [esi + 0xbec], 0'),
    (0x6f0e8712, 10, 'mov dword ptr [esi + 0xbf0], 0'),
    (0x6f0e871c, 10, 'mov dword ptr [esi + 0x8c], 0'),
    (0x6f0e8726, 10, 'mov dword ptr [esi + 0x574], 1'),
    (0x6f0e8730, 10, 'mov dword ptr [esi + 0x578], 0'),
    (0x6f0e873a, 10, 'mov dword ptr [esi + 0x57c], 0'),
    (0x6f0e8744, 10, 'mov dword ptr [esi + 0x580], 0'),
    (0x6f0e874e, 10, 'mov dword ptr [esi + 0xbc0], 6'),
    (0x6f0e8758, 10, 'mov dword ptr [esi + 0xbc4], 0'),
    (0x6f0e8762, 10, 'mov dword ptr [esi + 0xbc8], 0'),
    (0x6f0e876c, 10, 'mov dword ptr [esi + 0xbcc], 0'),
    (0x6f0e8776, 10, 'mov dword ptr [esi + 0xbd0], 0'),
    (0x6f0e8780, 10, 'mov dword ptr [esi + 0xbe0], 0'),
    (0x6f0e878a, 10, 'mov dword ptr [esi + 0xbf4], 0'),
    (0x6f0e8794, 10, 'mov dword ptr [esi + 0xbf8], 0'),
    (0x6f0e879e, 1, 'pop esi'),
    (0x6f0e879f, 1, 'ret '),
]

CTORA15_SEQ = [
    (0x6f2887c0, 1, 'push ebp'),
    (0x6f2887c1, 2, 'mov ebp, esp'),
    (0x6f2887c3, 1, 'push esi'),
    (0x6f2887c4, 2, 'push 0'),
    (0x6f2887c6, 2, 'push 0'),
    (0x6f2887c8, 3, 'push dword ptr [ebp + 8]'),
    (0x6f2887cb, 2, 'mov esi, ecx'),
    (0x6f2887cd, 5, 'call 0x6f0b37d0'),
    (0x6f2887d2, 6, 'mov dword ptr [esi], 0x6f975fb8'),
    (0x6f2887d8, 2, 'mov eax, esi'),
    (0x6f2887da, 10, 'mov dword ptr [esi + 0xb4], 0x6f9760cc'),
    (0x6f2887e4, 10, 'mov dword ptr [esi + 0x1f8], 0'),
    (0x6f2887ee, 1, 'pop esi'),
    (0x6f2887ef, 1, 'pop ebp'),
    (0x6f2887f0, 3, 'ret 4'),
]

CTORB16_SEQ = [
    (0x6f2899f0, 1, 'push esi'),
    (0x6f2899f1, 2, 'mov esi, ecx'),
    (0x6f2899f3, 6, 'mov eax, dword ptr [esi + 0x1f8]'),
    (0x6f2899f9, 6, 'mov dword ptr [esi], 0x6f975fb8'),
    (0x6f2899ff, 10, 'mov dword ptr [esi + 0xb4], 0x6f9760cc'),
    (0x6f289a09, 2, 'test eax, eax'),
    (0x6f289a0b, 2, 'je 0x6f289a1c'),
    (0x6f289a0d, 2, 'push 0'),
    (0x6f289a0f, 2, 'push -1'),
    (0x6f289a11, 5, 'push 0x6f950b70'),
    (0x6f289a16, 1, 'push eax'),
    (0x6f289a17, 5, 'call 0x6f1205ce'),
    (0x6f289a1c, 10, 'mov dword ptr [esi + 0x1f8], 0'),
    (0x6f289a26, 2, 'mov ecx, esi'),
    (0x6f289a28, 1, 'pop esi'),
    (0x6f289a29, 5, 'jmp 0x6f0b3aa0'),
]

BD7C07_SEQ = [
    (0x6f0bd7c0, 1, 'push ebp'),
    (0x6f0bd7c1, 2, 'mov ebp, esp'),
    (0x6f0bd7c3, 5, 'movss xmm0, dword ptr [ebp + 8]'),
    (0x6f0bd7c8, 5, 'movss dword ptr [ecx + 0x5c], xmm0'),
    (0x6f0bd7cd, 7, 'mov dword ptr [ebp + 8], 0'),
    (0x6f0bd7d4, 1, 'pop ebp'),
    (0x6f0bd7d5, 5, 'jmp 0x6f0bd630'),
]

C760_SEQ = [
    (0x6f09c760, 1, 'push esi'),
    (0x6f09c761, 1, 'push edi'),
    (0x6f09c762, 2, 'mov edi, edx'),
    (0x6f09c764, 2, 'mov esi, ecx'),
    (0x6f09c766, 2, 'test edi, edi'),
    (0x6f09c768, 2, 'je 0x6f09c7bc'),
    (0x6f09c76a, 2, 'test esi, esi'),
    (0x6f09c76c, 2, 'je 0x6f09c7bc'),
    (0x6f09c76e, 5, 'call 0x6f09de10'),
    (0x6f09c773, 5, 'mov eax, dword ptr [0x6fb66344]'),
    (0x6f09c778, 2, 'test eax, eax'),
    (0x6f09c77a, 2, 'jle 0x6f09c7bc'),
    (0x6f09c77c, 5, 'mov eax, dword ptr [0x6fb66340]'),
    (0x6f09c781, 2, 'xor ecx, ecx'),
    (0x6f09c783, 1, 'push ebx'),
    (0x6f09c784, 5, 'push 0x6fbb9e24'),
    (0x6f09c789, 1, 'push edi'),
    (0x6f09c78a, 2, 'mov eax, dword ptr [eax]'),
    (0x6f09c78c, 3, 'mov eax, dword ptr [eax + 4]'),
    (0x6f09c78f, 2, 'test eax, eax'),
    (0x6f09c791, 3, 'cmovle eax, ecx'),
    (0x6f09c794, 3, 'lea ebx, [eax + 0x14]'),
    (0x6f09c797, 2, 'mov ecx, ebx'),
    (0x6f09c799, 5, 'call 0x6f09c130'),
    (0x6f09c79e, 2, 'test eax, eax'),
    (0x6f09c7a0, 2, 'je 0x6f09c7aa'),
    (0x6f09c7a2, 1, 'push eax'),
    (0x6f09c7a3, 2, 'mov ecx, ebx'),
    (0x6f09c7a5, 5, 'call 0x6f09d7d0'),
    (0x6f09c7aa, 3, 'mov dword ptr [esi + 0x64], edi'),
    (0x6f09c7ad, 2, 'mov ecx, ebx'),
    (0x6f09c7af, 3, 'add esi, 0x4c'),
    (0x6f09c7b2, 1, 'push edi'),
    (0x6f09c7b3, 1, 'push esi'),
    (0x6f09c7b4, 5, 'call 0x6f09a670'),
    (0x6f09c7b9, 2, 'mov dword ptr [esi], edi'),
    (0x6f09c7bb, 1, 'pop ebx'),
    (0x6f09c7bc, 1, 'pop edi'),
    (0x6f09c7bd, 1, 'pop esi'),
    (0x6f09c7be, 1, 'ret '),
]

GETTER5_SEQ = [
    (0x6f0e3160, 2, 'xor ecx, ecx'),
    (0x6f0e3162, 5, 'call 0x6f0e2e90'),
    (0x6f0e3167, 6, 'mov ecx, dword ptr [0x6fbc5420]'),
    (0x6f0e316d, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f0e316f, 3, 'jmp dword ptr [eax + 0x10]'),
]

THUNK11_SEQ = [
    (0x6f0e3310, 1, 'push ebp'),
    (0x6f0e3311, 2, 'mov ebp, esp'),
    (0x6f0e3313, 6, 'mov ecx, dword ptr [0x6fbc5420]'),
    (0x6f0e3319, 5, 'movss xmm0, dword ptr [ebp + 8]'),
    (0x6f0e331e, 2, 'push 0'),
    (0x6f0e3320, 1, 'push ecx'),
    (0x6f0e3321, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f0e3323, 5, 'movss dword ptr [esp], xmm0'),
    (0x6f0e3328, 3, 'call dword ptr [eax + 0x1c]'),
    (0x6f0e332b, 1, 'pop ebp'),
    (0x6f0e332c, 3, 'ret 4'),
]

MODESET241_SEQ = [
    (0x6f3b23a0, 1, 'push ebp'),
    (0x6f3b23a1, 2, 'mov ebp, esp'),
    (0x6f3b23a3, 1, 'push esi'),
    (0x6f3b23a4, 2, 'mov esi, ecx'),
    (0x6f3b23a6, 1, 'push edi'),
    (0x6f3b23a7, 3, 'mov edi, dword ptr [ebp + 8]'),
    (0x6f3b23aa, 6, 'mov eax, dword ptr [esi + 0x730]'),
    (0x6f3b23b0, 2, 'cmp edi, eax'),
    (0x6f3b23b2, 6, 'je 0x6f3b2738'),
    (0x6f3b23b8, 2, 'test eax, eax'),
    (0x6f3b23ba, 2, 'jne 0x6f3b23ee'),
    (0x6f3b23bc, 6, 'mov ecx, dword ptr [esi + 0x5a0]'),
    (0x6f3b23c2, 6, 'add ecx, 0xb4'),
    (0x6f3b23c8, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f3b23ca, 3, 'mov eax, dword ptr [eax + 0x18]'),
    (0x6f3b23cd, 2, 'call eax'),
    (0x6f3b23cf, 6, 'mov ecx, dword ptr [esi + 0x5a0]'),
    (0x6f3b23d5, 6, 'add ecx, 0xb4'),
    (0x6f3b23db, 6, 'fstp dword ptr [esi + 0x5b8]'),
    (0x6f3b23e1, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f3b23e3, 3, 'mov eax, dword ptr [eax + 0x1c]'),
    (0x6f3b23e6, 2, 'call eax'),
    (0x6f3b23e8, 6, 'fstp dword ptr [esi + 0x5bc]'),
    (0x6f3b23ee, 6, 'mov ecx, dword ptr [esi + 0x5a4]'),
    (0x6f3b23f4, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f3b23f6, 6, 'call dword ptr [eax + 0xd0]'),
    (0x6f3b23fc, 6, 'mov ecx, dword ptr [esi + 0x5a8]'),
    (0x6f3b2402, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f3b2404, 6, 'call dword ptr [eax + 0xd0]'),
    (0x6f3b240a, 6, 'mov ecx, dword ptr [esi + 0x5ac]'),
    (0x6f3b2410, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f3b2412, 6, 'call dword ptr [eax + 0xd0]'),
    (0x6f3b2418, 6, 'mov ecx, dword ptr [esi + 0x5b0]'),
    (0x6f3b241e, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f3b2420, 6, 'call dword ptr [eax + 0xd0]'),
    (0x6f3b2426, 6, 'mov ecx, dword ptr [esi + 0x5b4]'),
    (0x6f3b242c, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f3b242e, 6, 'call dword ptr [eax + 0xd0]'),
    (0x6f3b2434, 6, 'mov ecx, dword ptr [esi + 0x5f0]'),
    (0x6f3b243a, 2, 'push 1'),
    (0x6f3b243c, 2, 'push -1'),
    (0x6f3b243e, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f3b2440, 6, 'call dword ptr [eax + 0x14c]'),
    (0x6f3b2446, 3, 'cmp edi, 4'),
    (0x6f3b2449, 6, 'ja 0x6f3b2732'),
    (0x6f3b244f, 7, 'jmp dword ptr [edi*4 + 0x6f3b2740]'),
    (0x6f3b2456, 8, 'movss xmm0, dword ptr [esi + 0x5b8]'),
    (0x6f3b245e, 1, 'push ecx'),
    (0x6f3b245f, 6, 'mov ecx, dword ptr [esi + 0x5a0]'),
    (0x6f3b2465, 6, 'add ecx, 0xb4'),
    (0x6f3b246b, 5, 'movss dword ptr [esp], xmm0'),
    (0x6f3b2470, 5, 'call 0x6f0bd960'),
    (0x6f3b2475, 8, 'movss xmm0, dword ptr [esi + 0x5bc]'),
    (0x6f3b247d, 1, 'push ecx'),
    (0x6f3b247e, 6, 'mov ecx, dword ptr [esi + 0x5a0]'),
    (0x6f3b2484, 6, 'add ecx, 0xb4'),
    (0x6f3b248a, 5, 'movss dword ptr [esp], xmm0'),
    (0x6f3b248f, 5, 'call 0x6f0bd7c0'),
    (0x6f3b2494, 6, 'mov dword ptr [esi + 0x730], edi'),
    (0x6f3b249a, 1, 'pop edi'),
    (0x6f3b249b, 1, 'pop esi'),
    (0x6f3b249c, 1, 'pop ebp'),
    (0x6f3b249d, 3, 'ret 4'),
    (0x6f3b24a0, 6, 'mov ecx, dword ptr [esi + 0x5f0]'),
    (0x6f3b24a6, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f3b24a8, 6, 'call dword ptr [eax + 0x12c]'),
    (0x6f3b24ae, 8, 'movss xmm0, dword ptr [0x6fbe6e14]'),
    (0x6f3b24b6, 1, 'push ecx'),
    (0x6f3b24b7, 6, 'mov ecx, dword ptr [esi + 0x5a0]'),
    (0x6f3b24bd, 6, 'add ecx, 0xb4'),
    (0x6f3b24c3, 5, 'movss dword ptr [esp], xmm0'),
    (0x6f3b24c8, 5, 'call 0x6f0bd960'),
    (0x6f3b24cd, 8, 'movss xmm0, dword ptr [0x6fbe6e18]'),
    (0x6f3b24d5, 1, 'push ecx'),
    (0x6f3b24d6, 6, 'mov ecx, dword ptr [esi + 0x5a0]'),
    (0x6f3b24dc, 6, 'add ecx, 0xb4'),
    (0x6f3b24e2, 5, 'movss dword ptr [esp], xmm0'),
    (0x6f3b24e7, 5, 'call 0x6f0bd7c0'),
    (0x6f3b24ec, 6, 'mov ecx, dword ptr [esi + 0x5ac]'),
    (0x6f3b24f2, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f3b24f4, 6, 'call dword ptr [eax + 0xd4]'),
    (0x6f3b24fa, 6, 'mov ecx, dword ptr [esi + 0x5a4]'),
    (0x6f3b2500, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f3b2502, 6, 'call dword ptr [eax + 0xd4]'),
    (0x6f3b2508, 6, 'mov ecx, dword ptr [esi + 0x5ec]'),
    (0x6f3b250e, 2, 'push 1'),
    (0x6f3b2510, 5, 'push 0x6f950d90'),
    (0x6f3b2515, 5, 'call 0x6f0b0450'),
    (0x6f3b251a, 2, 'push 0'),
    (0x6f3b251c, 1, 'push esi'),
    (0x6f3b251d, 2, 'push 0xf'),
    (0x6f3b251f, 1, 'push ecx'),
    (0x6f3b2520, 6, 'lea ecx, [esi + 0x584]'),
    (0x6f3b2526, 7, 'mov dword ptr [esp], 0x3c23d70a'),
    (0x6f3b252d, 5, 'call 0x6f7c0480'),
    (0x6f3b2532, 6, 'mov ecx, dword ptr [0x6f951e3c]'),
    (0x6f3b2538, 5, 'mov edx, 0x6f9909e4'),
    (0x6f3b253d, 2, 'push 0'),
    (0x6f3b253f, 5, 'call 0x6f02a380'),
    (0x6f3b2544, 6, 'mov ecx, dword ptr [esi + 0x5c4]'),
    (0x6f3b254a, 2, 'mov edx, eax'),
    (0x6f3b254c, 5, 'call 0x6f09c760'),
    (0x6f3b2551, 6, 'mov ecx, dword ptr [0x6f951e3c]'),
    (0x6f3b2557, 5, 'mov edx, 0x6f9909f0'),
    (0x6f3b255c, 2, 'push 0'),
    (0x6f3b255e, 5, 'call 0x6f02a380'),
    (0x6f3b2563, 6, 'mov ecx, dword ptr [esi + 0x5c8]'),
    (0x6f3b2569, 2, 'mov edx, eax'),
    (0x6f3b256b, 5, 'call 0x6f09c760'),
    (0x6f3b2570, 6, 'mov dword ptr [esi + 0x730], edi'),
    (0x6f3b2576, 1, 'pop edi'),
    (0x6f3b2577, 1, 'pop esi'),
    (0x6f3b2578, 1, 'pop ebp'),
    (0x6f3b2579, 3, 'ret 4'),
    (0x6f3b257c, 6, 'mov ecx, dword ptr [esi + 0x5f0]'),
    (0x6f3b2582, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f3b2584, 6, 'call dword ptr [eax + 0x12c]'),
    (0x6f3b258a, 6, 'mov ecx, dword ptr [esi + 0x5f0]'),
    (0x6f3b2590, 2, 'push 0'),
    (0x6f3b2592, 2, 'push -1'),
    (0x6f3b2594, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f3b2596, 6, 'call dword ptr [eax + 0x14c]'),
    (0x6f3b259c, 6, 'mov ecx, dword ptr [esi + 0x5cc]'),
    (0x6f3b25a2, 2, 'push 0'),
    (0x6f3b25a4, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f3b25a6, 6, 'call dword ptr [eax + 0x10c]'),
    (0x6f3b25ac, 8, 'movss xmm0, dword ptr [0x6fbe6e14]'),
    (0x6f3b25b4, 1, 'push ecx'),
    (0x6f3b25b5, 6, 'mov ecx, dword ptr [esi + 0x5a0]'),
    (0x6f3b25bb, 6, 'add ecx, 0xb4'),
    (0x6f3b25c1, 5, 'movss dword ptr [esp], xmm0'),
    (0x6f3b25c6, 5, 'call 0x6f0bd960'),
    (0x6f3b25cb, 8, 'movss xmm0, dword ptr [0x6fbe6e18]'),
    (0x6f3b25d3, 1, 'push ecx'),
    (0x6f3b25d4, 6, 'mov ecx, dword ptr [esi + 0x5a0]'),
    (0x6f3b25da, 6, 'add ecx, 0xb4'),
    (0x6f3b25e0, 5, 'movss dword ptr [esp], xmm0'),
    (0x6f3b25e5, 5, 'call 0x6f0bd7c0'),
    (0x6f3b25ea, 6, 'mov ecx, dword ptr [esi + 0x5ac]'),
    (0x6f3b25f0, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f3b25f2, 6, 'call dword ptr [eax + 0xd4]'),
    (0x6f3b25f8, 6, 'mov ecx, dword ptr [esi + 0x5a8]'),
    (0x6f3b25fe, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f3b2600, 6, 'call dword ptr [eax + 0xd4]'),
    (0x6f3b2606, 6, 'mov ecx, dword ptr [0x6f951e3c]'),
    (0x6f3b260c, 5, 'mov edx, 0x6f9909f0'),
    (0x6f3b2611, 2, 'push 0'),
    (0x6f3b2613, 5, 'call 0x6f02a380'),
    (0x6f3b2618, 6, 'mov ecx, dword ptr [esi + 0x5d0]'),
    (0x6f3b261e, 2, 'mov edx, eax'),
    (0x6f3b2620, 5, 'call 0x6f09c760'),
    (0x6f3b2625, 6, 'mov dword ptr [esi + 0x730], edi'),
    (0x6f3b262b, 1, 'pop edi'),
    (0x6f3b262c, 1, 'pop esi'),
    (0x6f3b262d, 1, 'pop ebp'),
    (0x6f3b262e, 3, 'ret 4'),
    (0x6f3b2631, 8, 'movss xmm0, dword ptr [0x6fbe6e24]'),
    (0x6f3b2639, 1, 'push ecx'),
    (0x6f3b263a, 6, 'mov ecx, dword ptr [esi + 0x5a0]'),
    (0x6f3b2640, 6, 'add ecx, 0xb4'),
    (0x6f3b2646, 5, 'movss dword ptr [esp], xmm0'),
    (0x6f3b264b, 5, 'call 0x6f0bd960'),
    (0x6f3b2650, 8, 'movss xmm0, dword ptr [0x6fbe6e28]'),
    (0x6f3b2658, 1, 'push ecx'),
    (0x6f3b2659, 6, 'mov ecx, dword ptr [esi + 0x5a0]'),
    (0x6f3b265f, 6, 'add ecx, 0xb4'),
    (0x6f3b2665, 5, 'movss dword ptr [esp], xmm0'),
    (0x6f3b266a, 5, 'call 0x6f0bd7c0'),
    (0x6f3b266f, 6, 'mov ecx, dword ptr [esi + 0x5b4]'),
    (0x6f3b2675, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f3b2677, 6, 'call dword ptr [eax + 0xd4]'),
    (0x6f3b267d, 6, 'mov ecx, dword ptr [0x6f951e3c]'),
    (0x6f3b2683, 5, 'mov edx, 0x6f9909e4'),
    (0x6f3b2688, 2, 'push 0'),
    (0x6f3b268a, 5, 'call 0x6f02a380'),
    (0x6f3b268f, 6, 'mov ecx, dword ptr [esi + 0x5dc]'),
    (0x6f3b2695, 2, 'mov edx, eax'),
    (0x6f3b2697, 5, 'call 0x6f09c760'),
    (0x6f3b269c, 6, 'mov ecx, dword ptr [0x6f951e3c]'),
    (0x6f3b26a2, 5, 'mov edx, 0x6f9909f0'),
    (0x6f3b26a7, 2, 'push 0'),
    (0x6f3b26a9, 5, 'call 0x6f02a380'),
    (0x6f3b26ae, 6, 'mov ecx, dword ptr [esi + 0x5e0]'),
    (0x6f3b26b4, 2, 'mov edx, eax'),
    (0x6f3b26b6, 5, 'call 0x6f09c760'),
    (0x6f3b26bb, 6, 'mov dword ptr [esi + 0x730], edi'),
    (0x6f3b26c1, 1, 'pop edi'),
    (0x6f3b26c2, 1, 'pop esi'),
    (0x6f3b26c3, 1, 'pop ebp'),
    (0x6f3b26c4, 3, 'ret 4'),
    (0x6f3b26c7, 8, 'movss xmm0, dword ptr [0x6fbe6e1c]'),
    (0x6f3b26cf, 1, 'push ecx'),
    (0x6f3b26d0, 6, 'mov ecx, dword ptr [esi + 0x5a0]'),
    (0x6f3b26d6, 6, 'add ecx, 0xb4'),
    (0x6f3b26dc, 5, 'movss dword ptr [esp], xmm0'),
    (0x6f3b26e1, 5, 'call 0x6f0bd960'),
    (0x6f3b26e6, 8, 'movss xmm0, dword ptr [0x6fbe6e20]'),
    (0x6f3b26ee, 1, 'push ecx'),
    (0x6f3b26ef, 6, 'mov ecx, dword ptr [esi + 0x5a0]'),
    (0x6f3b26f5, 6, 'add ecx, 0xb4'),
    (0x6f3b26fb, 5, 'movss dword ptr [esp], xmm0'),
    (0x6f3b2700, 5, 'call 0x6f0bd7c0'),
    (0x6f3b2705, 6, 'mov ecx, dword ptr [esi + 0x5b0]'),
    (0x6f3b270b, 2, 'mov eax, dword ptr [ecx]'),
    (0x6f3b270d, 6, 'call dword ptr [eax + 0xd4]'),
    (0x6f3b2713, 6, 'mov ecx, dword ptr [0x6f951e3c]'),
    (0x6f3b2719, 5, 'mov edx, 0x6f9909f0'),
    (0x6f3b271e, 2, 'push 0'),
    (0x6f3b2720, 5, 'call 0x6f02a380'),
    (0x6f3b2725, 6, 'mov ecx, dword ptr [esi + 0x5d8]'),
    (0x6f3b272b, 2, 'mov edx, eax'),
    (0x6f3b272d, 5, 'call 0x6f09c760'),
    (0x6f3b2732, 6, 'mov dword ptr [esi + 0x730], edi'),
    (0x6f3b2738, 1, 'pop edi'),
    (0x6f3b2739, 1, 'pop esi'),
    (0x6f3b273a, 1, 'pop ebp'),
    (0x6f3b273b, 3, 'ret 4'),
    (0x6f3b273e, 2, 'mov edi, edi'),
    (0x6f3b2740, 1, 'push esi'),
    (0x6f3b2741, 2, 'and al, 0x3b'),
    (0x6f3b2743, 1, 'outsd dx, dword ptr [esi]'),
    (0x6f3b2744, 5, 'mov al, byte ptr [0x7c6f3b24]'),
    (0x6f3b2749, 5, 'and eax, 0x26316f3b'),
    (0x6f3b274e, 3, 'cmp ebp, dword ptr [edi - 0x39]'),
    (0x6f3b2751, 4, 'cmp ebp, dword ptr es:[edi - 0x34]'),
    (0x6f3b2755, 1, 'int3 '),
    (0x6f3b2756, 1, 'int3 '),
    (0x6f3b2757, 1, 'int3 '),
    (0x6f3b2758, 1, 'int3 '),
    (0x6f3b2759, 1, 'int3 '),
    (0x6f3b275a, 1, 'int3 '),
    (0x6f3b275b, 1, 'int3 '),
    (0x6f3b275c, 1, 'int3 '),
    (0x6f3b275d, 1, 'int3 '),
    (0x6f3b275e, 1, 'int3 '),
    (0x6f3b275f, 1, 'int3 '),
    (0x6f3b2760, 1, 'push ebp'),
    (0x6f3b2761, 2, 'mov ebp, esp'),
    (0x6f3b2763, 3, 'mov ecx, dword ptr [ecx + 0x18]'),
    (0x6f3b2766, 1, 'pop ebp'),
    (0x6f3b2767, 5, 'jmp 0x6f3b2770'),
]

_vt_hits = [(a, s, t) for a, s, t in [(1864927186, 6, 'mov dword ptr [esi], 0x6f975fb8'), (1864931833, 6, 'mov dword ptr [esi], 0x6f975fb8')]]
_ov1 = disasm(0x6f28abf0)
_ov34 = disasm(0x6f297220)
_ov35 = disasm(0x6f2973f0)


# ═══ F1 0x6f2ee020＝CModelCinematic::入场登记（e0124 e124a join）═══
ins = disasm(0x6F2EE020)
seq_check(ins, REG98_SEQ, "F1 REG98 SEQ")
eq("F1 extent 尾", ins[-1][0] + ins[-1][1], 0x6f2ee16b)
eq("F1 尾 ret 8", ins[-1][2], 'ret 8')
e8c, e9c = rel_callers(0x6F2EE020)
eq("F1 callers E8 恰 1", e8c, [1865317120])
eq("F1 callers E9 零", e9c, [])
eq("F1 caller 站 ∈0x6f2e7a00 线性包含（R573 装载站复钉）", any(a == 0x6F2E7B00 for a, _, _ in disasm(0x6F2E7A00)), True)
eq("F1 串1 PrefetchList", one(0x6F2EE0AE), (0x6F2EE0AE, 5, "push 0x6f97bbc0"))
eq("F1 串1 实读", cstr(0x6F97BBC0), 'PrefetchList')
eq("F1 串2 Sounds", one(0x6F2EE0F4), (0x6F2EE0F4, 5, "push 0x6f97bbe0"))
eq("F1 串2 实读", cstr(0x6F97BBE0), 'Sounds')
eq("F1 格式串站1", one(0x6F2EE0BA), (0x6F2EE0BA, 5, "push 0x6f952d1c"))
eq("F1 格式串站2", one(0x6F2EE100), (0x6F2EE100, 5, "push 0x6f952d1c"))
eq("F1 格式串实读", cstr(0x6F952D1C), '%s%s')

eq("REG98 join 站 mov dword ptr [esi + 0x1cc], eax", one(0x6f2ee13b), (0x6f2ee13b, 6, 'mov dword ptr [esi + 0x1cc], eax'))
eq("REG98 join 站 call 0x6f154d30", one(0x6f2ee141), (0x6f2ee141, 5, 'call 0x6f154d30'))
eq("REG98 join 站 mov dword ptr [esi + 0x1b0], eax", one(0x6f2ee152), (0x6f2ee152, 6, 'mov dword ptr [esi + 0x1b0], eax'))
eq("REG98 join 站 mov dword ptr [esi + 0x1b4], eax", one(0x6f2ee14a), (0x6f2ee14a, 6, 'mov dword ptr [esi + 0x1b4], eax'))

# ═══ F2 模式 setter 五帧业务名全破案＋五臂 edi 源定谳 ═══
ins = disasm(0x6F395481)
eq("F2 清零写方体 379 条", len(ins), 379)
eq("F2 清零写方 extent 尾", ins[-1][0] + ins[-1][1], 0x6f39593d)
builds = [t for _, _, t in ins if t == "call 0x6f09ef40"]
eq("F2 按名建帧恰 12 站", len(builds), 12)
ins = disasm(0x6F3B23A0)
seq_check(ins, MODESET241_SEQ, "F2 MODESET241 SEQ（R573 provenance 复钉）")
eq("F2 modeset extent 尾", ins[-1][0] + ins[-1][1], 0x6f3b276c)
eq("F2 臂1 edi=call 0x6f0bd7c0 站", one(0x6F3B248F), (0x6F3B248F, 5, "call 0x6f0bd7c0"))
eq("F2 臂1 store 站", one(0x6F3B2494), (0x6F3B2494, 6, "mov dword ptr [esi + 0x730], edi"))
eq("F2 臂2 call 站", one(0x6F3B256B), (0x6F3B256B, 5, "call 0x6f09c760"))
eq("F2 臂3 call 站", one(0x6F3B2620), (0x6F3B2620, 5, "call 0x6f09c760"))
eq("F2 臂4 call 站", one(0x6F3B26B6), (0x6F3B26B6, 5, "call 0x6f09c760"))
eq("F2 臂5 call 站", one(0x6F3B272D), (0x6F3B272D, 5, "call 0x6f09c760"))
ins = disasm(0x6F0BD7C0)
seq_check(ins, BD7C07_SEQ, "F2 BD7C07 SEQ")
eq("F2 wrapper 尾跳", ins[-1][2], 'jmp 0x6f0bd630')
ins = disasm(0x6F09C760)
seq_check(ins, C760_SEQ, "F2 C760 SEQ")
eq("F2 C760 extent 尾", ins[-1][0] + ins[-1][1], 0x6f09c7bf)


# ═══ F2 名串站 12 枚 one() 复钉＋名串实读 12 串 ═══
eq("F2 名串站 0x6f395486", one(0x6f395486), (0x6f395486, 5, 'mov ecx, 0x6f990a58'))
eq("F2 名串站 0x6f3954ba", one(0x6f3954ba), (0x6f3954ba, 5, 'mov ecx, 0x6f990a74'))
eq("F2 名串站 0x6f3954ea", one(0x6f3954ea), (0x6f3954ea, 5, 'mov ecx, 0x6f990a90'))
eq("F2 名串站 0x6f39551a", one(0x6f39551a), (0x6f39551a, 5, 'mov ecx, 0x6f990aa8'))
eq("F2 名串站 0x6f39554e", one(0x6f39554e), (0x6f39554e, 5, 'mov ecx, 0x6f990ab4'))
eq("F2 名串站 0x6f39557c", one(0x6f39557c), (0x6f39557c, 5, 'mov ecx, 0x6f990ac0'))
eq("F2 名串站 0x6f3955aa", one(0x6f3955aa), (0x6f3955aa, 5, 'mov ecx, 0x6f990acc'))
eq("F2 名串站 0x6f3955d8", one(0x6f3955d8), (0x6f3955d8, 5, 'mov ecx, 0x6f990adc'))
eq("F2 名串站 0x6f3957fc", one(0x6f3957fc), (0x6f3957fc, 5, 'mov ecx, 0x6f990bb4'))
eq("F2 名串站 0x6f395866", one(0x6f395866), (0x6f395866, 5, 'mov ecx, 0x6f990bc8'))
eq("F2 名串站 0x6f395894", one(0x6f395894), (0x6f395894, 5, 'mov ecx, 0x6f990be0'))
eq("F2 名串站 0x6f3958c2", one(0x6f3958c2), (0x6f3958c2, 5, 'mov ecx, 0x6f980808'))
eq("F2 名串实读 'EscMenuSaveLoadContainer'", cstr(1872300632), 'EscMenuSaveLoadContainer')
eq("F2 名串实读 'EscMenuOverwriteContainer'", cstr(1872300660), 'EscMenuOverwriteContainer')
eq("F2 名串实读 'EscMenuDeleteContainer'", cstr(1872300688), 'EscMenuDeleteContainer')
eq("F2 名串实读 'SaveOnly'", cstr(1872300712), 'SaveOnly')
eq("F2 名串实读 'LoadOnly'", cstr(1872300724), 'LoadOnly')
eq("F2 名串实读 'SaveAndLoad'", cstr(1872300736), 'SaveAndLoad')
eq("F2 名串实读 'OverwriteOnly'", cstr(1872300748), 'OverwriteOnly')
eq("F2 名串实读 'DeleteOnly'", cstr(1872300764), 'DeleteOnly')
eq("F2 名串实读 'SaveGameFileEditBox'", cstr(1872300980), 'SaveGameFileEditBox')
eq("F2 名串实读 'OverwriteMessageText'", cstr(1872301000), 'OverwriteMessageText')
eq("F2 名串实读 'DeleteMessageText'", cstr(1872301024), 'DeleteMessageText')
eq("F2 名串实读 'FileListFrame'", cstr(1872234504), 'FileListFrame')
eq("F2 五帧存站 0x5a4", one(0x6f395548), (0x6f395548, 6, "mov dword ptr [edi + 0x5a4], esi"))
eq("F2 五帧存站 0x5a8", one(0x6f395576), (0x6f395576, 6, "mov dword ptr [edi + 0x5a8], esi"))
eq("F2 五帧存站 0x5ac", one(0x6f3955a4), (0x6f3955a4, 6, "mov dword ptr [edi + 0x5ac], esi"))
eq("F2 五帧存站 0x5b0", one(0x6f3955d2), (0x6f3955d2, 6, "mov dword ptr [edi + 0x5b0], esi"))
eq("F2 五帧存站 0x5b4", one(0x6f3955fe), (0x6f3955fe, 6, "mov dword ptr [edi + 0x5b4], esi"))

# ═══ F3 [0x6fbc5420]＝图形设备单例类名定谳（e0139/e0056/e0022/e0106 join）═══
ins = disasm(0x6F0E8630)
seq_check(ins, CTOR42_SEQ, "F3 后端 ctor CTOR42 SEQ")
eq("F3 ctor extent 尾", ins[-1][0] + ins[-1][1], 0x6f0e87a0)
eq("F3 vt 写站", one(0x6F0E8638), (0x6F0E8638, 6, "mov dword ptr [esi], 0x6f95d960"))
eq("F3 COL 走查＝类名定谳", col_name(0x6F95D960), '.?AVCGxDeviceOpenGl@@')
ins = disasm(0x6F0E8900)
seq_check(ins, FACT39_SEQ, "F3 OpenGL 工厂 FACT39 SEQ")
eq("F3 工厂 extent 尾", ins[-1][0] + ins[-1][1], 0x6f0e8977)
eq("F3 工厂 alloc 参1", one(0x6F0E8925), (0x6F0E8925, 2, "push 0"))
eq("F3 工厂 alloc 参2", one(0x6F0E8927), (0x6F0E8927, 2, "push 9"))
eq("F3 工厂 alloc 参3 串", one(0x6F0E8929), (0x6F0E8929, 5, "push 0x6f95da14"))
eq("F3 工厂 alloc 参4", one(0x6F0E892E), (0x6F0E892E, 5, "push 0xbfc"))
eq("F3 工厂 alloc 站", one(0x6F0E8933), (0x6F0E8933, 5, "call 0x6f120628"))
eq("F3 工厂 ctor 站", one(0x6F0E894B), (0x6F0E894B, 5, "call 0x6f0e8630"))
eq("F3 工厂串实读", cstr(0x6F95DA14), 'CGxDeviceOpenGL\\CGxDeviceOpenGl.cpp')
eq("F3 工厂2 参带", (one(0x6F0E85D5), one(0x6F0E85D7), one(0x6F0E85D9), one(0x6F0E85DE)), ((0x6F0E85D5, 2, "push 0"), (0x6F0E85D7, 2, "push 0x5c"), (0x6F0E85D9, 5, "push 0x6f95d93c"), (0x6F0E85DE, 5, "push 0x1ef8")))
eq("F3 工厂2 alloc 站", one(0x6F0E85E3), (0x6F0E85E3, 5, "call 0x6f120628"))
eq("F3 工厂2 ctor 站", one(0x6F0E85FB), (0x6F0E85FB, 5, "call 0x6f0e80f0"))
eq("F3 工厂2 串实读", cstr(0x6F95D93C), 'CGxDeviceD3d\\CGxDeviceD3d.cpp')
ins = disasm(0x6F0E2F70)
eq("F3 总装 74 条", len(ins), 74)
eq("F3 总装 extent 尾", ins[-1][0] + ins[-1][1], 0x6f0e3047)
eq("F3 总装单例读站1", one(0x6F0E2FAE), (0x6F0E2FAE, 6, "mov ecx, dword ptr [0x6fbc5420]"))
eq("F3 总装单例写站（安装站）", one(0x6F0E2FBD), (0x6F0E2FBD, 6, "mov dword ptr [0x6fbc5420], ecx"))
eq("F3 总装单例读站2", one(0x6F0E301D), (0x6F0E301D, 5, "mov eax, dword ptr [0x6fbc5420]"))
eq("F3 总装单例读站3", one(0x6F0E302B), (0x6F0E302B, 6, "mov ecx, dword ptr [0x6fbc5420]"))
eq("F3 总装模式数组站（e0139 join）", one(0x6F0E2F88), (0x6F0E2F88, 5, "mov eax, dword ptr [0x6fbc542c]"))
ins = disasm(0x6F0E2DA0)
eq("F3 caps 宿主 46 条", len(ins), 46)
eq("F3 caps 宿主 extent 尾", ins[-1][0] + ins[-1][1], 0x6f0e2e23)
eq("F3 caps 读站1", one(0x6F0E2DB0), (0x6F0E2DB0, 6, "mov ecx, dword ptr [0x6fbc5420]"))
eq("F3 caps 读站2", one(0x6F0E2DF0), (0x6F0E2DF0, 6, "mov ecx, dword ptr [0x6fbc5420]"))
eq("F3 caps 读站3", one(0x6F0E2E12), (0x6F0E2E12, 6, "mov ecx, dword ptr [0x6fbc5420]"))
eq("F3 caps 调用站", one(0x6F0E2DBA), (0x6F0E2DBA, 5, "call 0x6f0e4d00"))
eq("F3 GLOBAL 通道站复钉（R573 面①join）", one(0x6F0E2E1F), (0x6F0E2E1F, 3, "call dword ptr [eax + 0x34]"))
ins = disasm(0x6F0E3160)
seq_check(ins, GETTER5_SEQ, "F3 单例 getter SEQ（e0056 join）")
eq("F3 getter extent 尾", ins[-1][0] + ins[-1][1], 0x6f0e3172)
ins = disasm(0x6F0E3310)
seq_check(ins, THUNK11_SEQ, "F3 gamma thunk SEQ（e0022/e0106 join）")
eq("F3 thunk extent 尾", ins[-1][0] + ins[-1][1], 0x6f0e332f)
refs = dword_refs_all(0x6FBC5420)
eq("F3 单例 refs 恰 90", len(refs), 90)
eq("F3 refs 全 .text", sorted(set(nm for nm, _ in refs)), ['.text'])


# ═══ F4 CGluePopupMenuWar3＝e0108 跨线 join＋68 槽对拍覆写集（勘正 R573 新类注记）═══
p68 = [dword(0x6F95C358 + 4 * i) for i in range(68)]
g68 = [dword(0x6F975FB8 + 4 * i) for i in range(68)]
diff = [(i, p68[i], g68[i]) for i in range(68) if p68[i] != g68[i]]
eq("F4 主表 68 槽 diff 恰三槽", diff, [(1, 1863006912, 1864936432), (34, 1863051968, 1864987168), (35, 1863052048, 1864987632)])
eq("F4 same 槽 65/68", 68 - len(diff), 65)
eq("F4 glue COL", col_name(0x6F975FB8), '.?AVCGluePopupMenuWar3@@')
eq("F4 popup COL", col_name(0x6F95C358), '.?AVCPopupMenu@@')
eq("F4 slot3 同值（e0325 ㉝ join）", (p68[3], g68[3]), (0x6F0B3C40, 0x6F0B3C40))
eq("F4 slot66 同值（R573 join）", (p68[66], g68[66]), (0x6F0B4230, 0x6F0B4230))
gs2 = [dword(0x6F9760CC + 4 * i) for i in range(9)]
ps2 = [dword(0x6F95C46C + 4 * i) for i in range(9)]
eq("F4 次表 9 槽 glue", gs2, [1863051920, 1863045696, 1864934181, 1862936368, 1863044624, 1862941088, 1862939424, 1862939232, 1862933360])
eq("F4 次表 9 槽 popup", ps2, [1863051920, 1863045696, 1863006901, 1862936368, 1863044624, 1862941088, 1862939424, 1862939232, 1862933360])
eq("F4 次表 diff 恰槽2", [i for i in range(9) if gs2[i] != ps2[i]], [2])
eq("F4 vt 写站恰 2", [(a, s, t) for a, s, t in _vt_hits], [(1864927186, 6, 'mov dword ptr [esi], 0x6f975fb8'), (1864931833, 6, 'mov dword ptr [esi], 0x6f975fb8')])
ins = disasm(0x6F2887C0)
seq_check(ins, CTORA15_SEQ, "F4 ctor A SEQ")
eq("F4 ctorA extent 尾", ins[-1][0] + ins[-1][1], 0x6f2887f3)
eq("F4 ctorA 基构造站（e0315④ join＝CPopupMenu ctor）", one(0x6F2887CD), (0x6F2887CD, 5, "call 0x6f0b37d0"))
eq("F4 ctorA 主表覆写站", one(0x6F2887D2), (0x6F2887D2, 6, "mov dword ptr [esi], 0x6f975fb8"))
eq("F4 ctorA 次表覆写站", one(0x6F2887DA), (0x6F2887DA, 10, "mov dword ptr [esi + 0xb4], 0x6f9760cc"))
eq("F4 ctorA +0x1f8 清零站", one(0x6F2887E4), (0x6F2887E4, 10, "mov dword ptr [esi + 0x1f8], 0"))
ins = disasm(0x6F2899F0)
seq_check(ins, CTORB16_SEQ, "F4 dtor 前奏 B SEQ")
eq("F4 ctorB extent 尾", ins[-1][0] + ins[-1][1], 0x6f289a2e)
eq("F4 ctorB vt 站", one(0x6F2899F9), (0x6F2899F9, 6, "mov dword ptr [esi], 0x6f975fb8"))
eq("F4 ctorB 次表站", one(0x6F2899FF), (0x6F2899FF, 10, "mov dword ptr [esi + 0xb4], 0x6f9760cc"))
eq("F4 ctorB 释放串站", one(0x6F289A11), (0x6F289A11, 5, "push 0x6f950b70"))
eq("F4 ctorB 'delete' 释放站（R569 join）", one(0x6F289A17), (0x6F289A17, 5, "call 0x6f1205ce"))
eq("F4 ctorB 尾跳基 dtor 站", one(0x6F289A29), (0x6F289A29, 5, "jmp 0x6f0b3aa0"))
eq("F4 slot1 覆写体 extent", _ov1[-1][0] + _ov1[-1][1], 0x6f28ac1b)
eq("F4 slot34 覆写体 extent", _ov34[-1][0] + _ov34[-1][1], 0x6f297241)
eq("F4 slot35 覆写体 extent", _ov35[-1][0] + _ov35[-1][1], 0x6f297400)


# ═══ F5 0x6f74f630＝声音发射器族数组元素派发链（e0298 join）═══
ins = disasm(0x6F74F630)
eq("F5 own-body 115 条", len(ins), 115)
eq("F5 extent 尾", ins[-1][0] + ins[-1][1], 0x6f74f7b6)
eq("F5 尾 ret 0x10", ins[-1][2], 'ret 0x10')
eq("F5 dword refs 零＝非 vt 成员", dword_refs_all(0x6F74F630), [])
eq("F5 数组基站", one(0x6F74F721), (0x6F74F721, 3, "mov eax, dword ptr [edi + 0x34]"))
eq("F5 计数站", one(0x6F74F71C), (0x6F74F71C, 3, "cmp dword ptr [edi + 0x30], esi"))
eq("F5 元素载存站", one(0x6F74F724), (0x6F74F724, 3, "mov ebx, dword ptr [eax + esi*4]"))
eq("F5 元素 vt 读站", one(0x6F74F729), (0x6F74F729, 2, "mov eax, dword ptr [ebx]"))
eq("F5 元素 slot13 派发站", one(0x6F74F72B), (0x6F74F72B, 3, "call dword ptr [eax + 0x34]"))
eq("F5 vt+0xb8 前置站", one(0x6F74F707), (0x6F74F707, 6, "call dword ptr [eax + 0xb8]"))
e8f, e9f = rel_callers(0x6F74F630)
eq("F5 caller E8 恰 1", e8f, [1869935846])
eq("F5 caller E9 零", e9f, [])
eq("F5 caller ∈0x6f74f2d0 线性包含（e0298 放置行申请 join）", any(a == 0x6F74F4E6 for a, _, _ in disasm(0x6F74F2D0)), True)


# ── 摘要 ──
SUMMARY_LINES = json.loads('[\n "E-0328 R575 BATTLE-CINEWIRE-EV5 续棒（R573 沿留移交①-⑤域窗清账）探针摘要",\n "Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a",\n "F1 面①FUN_6f2ee020＝CModelCinematic::入场登记 own-body 98 条 [0x6f2ee020,0x6f2ee16b) ret 8 全 SEQ＝e0124 e124a 既档语义全形机读坐实 {模型路径剥扩展名→\'%s%s\' 格式化双列表 {0x6f97bbc0=\'PrefetchList\'@0x6f2ee0ae＋0x6f97bbe0=\'Sounds\'@0x6f2ee0f4·格式串 0x6f952d1c 双站}＋基名存 [this+0x2dc]＋参数→[this+0x1cc]＋GetTickCount→[+0x1b0/1b4]}＝callers E8 恰 1 {0x6f2e7b00∈0x6f2e7a00}＝R573 装载尾调站复钉闭环（0x6f2e7a00→ctor 0x6f2a81b0→0x6f2ee020 装载链两级全机读）",\n "F2 面②模式 setter 五帧业务名全破案＝0x6f395481 体 379 条内按名建帧 0x6f09ef40 恰 12 站·ecx 传名 12 串全实读 {0x6f990a58=\'EscMenuSaveLoadContainer\'/0x6f990a74=\'EscMenuOverwriteContainer\'/0x6f990a90=\'EscMenuDeleteContainer\'/0x6f990aa8=\'SaveOnly\'/0x6f990ab4=\'LoadOnly\'/0x6f990ac0=\'SaveAndLoad\'/0x6f990acc=\'OverwriteOnly\'/0x6f990adc=\'DeleteOnly\'/0x6f990bb4=\'SaveGameFileEditBox\'/0x6f990bc8=\'OverwriteMessageText\'/0x6f990be0=\'DeleteMessageText\'/0x6f980808=\'FileListFrame\'}＝五模式按钮帧槽机读 {+0x5a4=SaveOnly@0x6f395548/+0x5a8=LoadOnly@0x6f395576/+0x5ac=SaveAndLoad@0x6f3955a4/+0x5b0=OverwriteOnly@0x6f3955d2/+0x5b4=DeleteOnly@0x6f3955fe}＋辅助帧带 {+0x5e0=SaveGameFileEditBox/+0x5e4=OverwriteMessageText/+0x5e8=DeleteMessageText/+0x5ec=FileListFrame}＝五 store 臂 edi 源定谳＝{臂1 call 0x6f0bd7c0（7 条 wrapper＝movss [ecx+0x5c] SetPoint 变体尾跳 0x6f0bd630）＋臂2-5 call 0x6f09c760×4（40 条按名查帧原语·0x6f09de10＋计数域 [0x6fb66340/44]）}＝[this+0x730]=帧查找返回值非 imm 枚举＝语义精化『模式→帧绑定切换器』（R573『模式 setter』注记精化·e0192 case0『模式 FUN_6f3b23a0(0)』join）",\n "F3 面③[0x6fbc5420]＝图形设备单例类名机读定谳＝e0139/e0056/e0022/e0106 既档 join（设备单例/总装 FUN_6f0e2f70/单例 getter/gamma thunk）＝**OpenGL 后端真 ctor 0x6f0e8630 42 条 [0x6f0e8630,0x6f0e87a0) SEQ 全钉 {基构造 0x6f0e3ee0→[esi]=0x6f95d960→+0xb84..+0xbe4 清零带}＋COL 走查 \'.?AVCGxDeviceOpenGl@@\'＝类名坐实**＝双工厂对机读 {FUN_6f0e8900 SEQ 39＝alloc(0xbfc,0x6f95da14,9,0)→0x6f120628→ctor 0x6f0e8630；FUN_6f0e85b0＝alloc(0x1ef8,0x6f95d93c,0x5c,0)→ctor 0x6f0e80f0（D3D 后端族）}＝总装 FUN_6f0e2f70 74 条 ret 0x10 {singleton 站四枚 {读 0x6f0e2fae/**写 0x6f0e2fbd mov [0x6fbc5420],ecx＝单例安装站**/读 0x6f0e301d/0x6f0e302b}＋模式数组 [0x6fbc542c] 站 0x6f0e2f88·e0139 join}＝GLOBAL 通道站宿主 0x6f0e2da0 46 条＝设备 caps 查询包装 {三读站 {0x6f0e2db0/0x6f0e2df0/0x6f0e2e12}＋call 0x6f0e4d00（device this）＋movdqu 40B 拷贝}＝单例 getter 0x6f0e3160 5 条 SEQ（e0056 join）＋gamma thunk 0x6f0e3310 11 条 SEQ（e0022/e0106 join·call [eax+0x1c]）＝refs 恰 90 全 .text＝R573 面①GLOBAL 通道站接收者类=CGxDevice 后端族（OpenGL 熟＝CGxDeviceOpenGl 机读·D3D 族 ctor 0x6f0e80f0 沿留）",\n "F4 面④CGluePopupMenuWar3＝e0108 事实①家族总表跨线 join（主 vt 0x6f975fb8/次 0x6f9760cc/大小 0x1fc 既档·**勘正 R573『新类名首钉』＝battle 线视角·menu 线 e0108 既档在先·本节登记承载**）＋e0325 事实㉝ slot3 join＝机读增量＝主表 68 槽对拍 {diff 恰三槽 {slot1: 0x6f0b3ac0→0x6f28abf0/slot34: 0x6f0beac0→0x6f297220/slot35: 0x6f0beb10→0x6f2973f0}＋same 65/68＋slot3=0x6f0b3c40 同值（e0325 join）/slot66=0x6f0b4230 同值（R573 join）}＝次表 9 槽对拍 {diff 恰次[2]: 0x6f0b3ab5→0x6f28a325＝第四覆写体}＝vt 写站恰 2 {0x6f2887d2∈0x6f2887c0/0x6f2899f9∈0x6f2899f0}＝ctor A 0x6f2887c0 15 条 ret 4 SEQ（call 0x6f0b37d0＝CPopupMenu ctor 基构造站·e0315④ join→主表覆写→次表覆写→[esi+0x1f8]=0）＝dtor 前奏 B 0x6f2899f0 16 条尾跳 0x6f0b3aa0 SEQ（读 [esi+0x1f8]→双表覆写→非零 \'delete\' tag 释放站 0x6f289a17 call 0x6f1205ce（R569 join）→尾跳基 dtor）＝三覆写体 extent {slot1=18 条/slot34=13 条/slot35=6 条·0x6f29 带 glue 屏域}",\n "F5 面⑤0x6f74f630＝世界域声音发射器族（e0298 既档 join『声音发射器 FUN_6f74d050/6f74f630』＋『FUN_6f74e120 13 宿主紧带 footprint 域族业务名未定谳=沿留』）＝own-body 115 条 [0x6f74f630,0x6f74f7b6) ret 0x10 复钉＋dword refs 恰 0＝非 vt 成员＝数组元素派发链机读 {数组基 [edi+0x34] 站 0x6f74f721＋计数 [edi+0x30] 站 0x6f74f71c＋界门 jbe＋元素载存 mov ebx,[eax+esi*4] 站 0x6f74f724＋元素 slot13 派发 {mov eax,[ebx]@0x6f74f729/call [eax+0x34]@0x6f74f72b}＋vt+0xb8 前置调用站 0x6f74f707}＝caller E8 恰 1 {0x6f74f4e6∈0x6f74f2d0＝e0298 既档『vt+0x15c=FUN_6f74f2d0 放置行申请』宿主 join}＝**元素类名静态不收敛登记**（元素经 slot13 vt 派发·数组构造点域窗沿留·域归属=世界域声音发射器族 e0298 既档承载）＝R573 面①ARRAY-INDEX 列表项通道站域窗就此闭合（通道+域+caller 链机读全·类名静态面不收敛如实登记）",\n "PASS {PASS} FAIL {FAIL}"\n]')
lines = [ln.format(PASS=PASS, FAIL=FAIL) if "{PASS}" in ln else ln for ln in SUMMARY_LINES]
summary = chr(10).join(lines) + chr(10)

mode = sys.argv[1] if len(sys.argv) > 1 else ""
if mode == "--write":
    open(SUMMARY, "wb").write(summary.encode("utf-8"))
    print(f"--write: {SUMMARY} ({len(summary.encode('utf-8'))}B)")
    print(f"summary sha256 {hashlib.sha256(summary.encode()).hexdigest()}")
elif mode == "--check":
    import os
    if os.path.exists(SUMMARY):
        old = open(SUMMARY, "rb").read()
        same = hashlib.sha256(old).digest() == hashlib.sha256(summary.encode()).digest()
        print(f"--check: {'SAME' if same else 'DIFFER'} ({len(summary.encode('utf-8'))}B)")
        if not same:
            sys.exit(2)
    else:
        print("--check: summary missing")
        sys.exit(2)
print(summary)
print(f"TOTAL {PASS} PASS / {FAIL} FAIL")
sys.exit(1 if FAIL else 0)
