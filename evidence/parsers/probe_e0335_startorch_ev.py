# -*- coding: utf-8 -*-
"""BATTLE-STARTORCH-EV 探针：R597 节沿留移交②＝FUN_6f2856d0 806B 逐句＝启动编排宿主 own-body 全 SEQ＋station operand 级表（battle 台账 R599）。
PIN 由 builder 自 Game.dll 机械读数注入（.local/battle-startorch-ev-r599/ 不入仓）；运行时全量重算对拍。
零桥 capstone＋PE 直读；零执行零注入；只读盘面文件。
用法：python -I probe_e0335_startorch_ev.py [--write|--check]
"""
import hashlib
import json
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")
ROOT = "D:/code/GameCode/war3rs"
DLL = ROOT + "/testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = ROOT + "/evidence/summaries/e0335-startorch-ev.txt"
SUMMARY_TAG = "STARTORCH"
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


data = open(DLL, "rb").read()
dll_sha = hashlib.sha256(data).hexdigest()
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
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)


def v2o(va):
    for nm, sva, v, raw, rs in secs:
        if sva <= va < sva + min(v, rs):
            return raw + (va - sva)
    raise SystemExit(f"VA {va:#x} not mapped")


def rd(va, n):
    o = v2o(va)
    return data[o : o + n]


def walk(va, maxb=16384):
    off0 = v2o(va)
    ins = []
    cur = off0
    note = "maxb"
    while cur - off0 < maxb:
        a = va + (cur - off0)
        it = next(md.disasm(data[cur : cur + 16], a), None)
        if it is None:
            note = "decode-fail"
            break
        ins.append((it.address, it.size, f"{it.mnemonic} {it.op_str}".rstrip()))
        cur += it.size
        if it.mnemonic in ("ret", "jmp"):
            nxt = data[cur : cur + 12]
            if nxt[:1] == b"\xcc":
                ncc = len(nxt) - len(nxt.lstrip(b"\xcc"))
                note = f"ret+cc({ncc})" if it.mnemonic == "ret" else f"jmp+cc({ncc})"
                break
            j = cur
            seam = False
            for _ in range(24):
                if data[j : j + 3] in (b"\x55\x8b\xec", b"\x56\x8b\xf1", b"\x53\x8b\xd9"):
                    seam = True
                    break
                if data[j] == 0xCC:
                    break
                j += 1
            if seam:
                note = "seamless"
                break
    return ins, (va, va + (cur - off0)), note


P = json.loads(r'''{"dll_sha": "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a", "b2856d0": {"start": "0x6f2856d0", "end": "0x6f2859f6", "bytes": 806, "count": 218, "sha": "35bcc537e831ebd31ce87940b05974cfb3fe6de58cb6dc3b6969e637c359d2a5", "boundary": "ret+cc(10)", "prev": "0xcc", "seq": [["0x6f2856d0", "push ebp"], ["0x6f2856d1", "mov ebp, esp"], ["0x6f2856d3", "push -1"], ["0x6f2856d5", "push 0x6f8cecc8"], ["0x6f2856da", "mov eax, dword ptr fs:[0]"], ["0x6f2856e0", "push eax"], ["0x6f2856e1", "sub esp, 0x17c"], ["0x6f2856e7", "mov eax, dword ptr [0x6fb6a774]"], ["0x6f2856ec", "xor eax, ebp"], ["0x6f2856ee", "mov dword ptr [ebp - 0x10], eax"], ["0x6f2856f1", "push ebx"], ["0x6f2856f2", "push esi"], ["0x6f2856f3", "push edi"], ["0x6f2856f4", "push eax"], ["0x6f2856f5", "lea eax, [ebp - 0xc]"], ["0x6f2856f8", "mov dword ptr fs:[0], eax"], ["0x6f2856fe", "mov byte ptr [ebp - 0x181], dl"], ["0x6f285704", "mov esi, ecx"], ["0x6f285706", "mov edx, esi"], ["0x6f285708", "mov byte ptr [ebp - 0xc8], 0"], ["0x6f28570f", "lea ecx, [ebp - 0xc8]"], ["0x6f285715", "mov byte ptr [ebp - 0xa8], 0"], ["0x6f28571c", "mov byte ptr [ebp - 0x74], 0"], ["0x6f285720", "mov byte ptr [ebp - 0x3e], 0"], ["0x6f285724", "call 0x6f283400"], ["0x6f285729", "mov edi, dword ptr [ebp + 0xc]"], ["0x6f28572c", "mov ebx, eax"], ["0x6f28572e", "test ebx, ebx"], ["0x6f285730", "je 0x6f2857d1"], ["0x6f285736", "mov eax, dword ptr [esi + 0xb4]"], ["0x6f28573c", "test eax, 0x200"], ["0x6f285741", "je 0x6f28574a"], ["0x6f285743", "xor esi, esi"], ["0x6f285745", "jmp 0x6f2857d4"], ["0x6f28574a", "test eax, 0x100"], ["0x6f28574f", "je 0x6f285758"], ["0x6f285751", "mov esi, 1"], ["0x6f285756", "jmp 0x6f2857d4"], ["0x6f285758", "call 0x6f30e2d0"], ["0x6f28575d", "mov esi, dword ptr [ebp + 0x10]"], ["0x6f285760", "cmp eax, 0x424e4554"], ["0x6f285765", "jne 0x6f285773"], ["0x6f285767", "cmp esi, 5"], ["0x6f28576a", "je 0x6f285778"], ["0x6f28576c", "mov esi, 4"], ["0x6f285771", "jmp 0x6f2857d4"], ["0x6f285773", "cmp esi, 5"], ["0x6f285776", "jne 0x6f2857d4"], ["0x6f285778", "push 0"], ["0x6f28577a", "push 1"], ["0x6f28577c", "lea edx, [ebp - 0x24]"], ["0x6f28577f", "lea ecx, [ebp - 0x74]"], ["0x6f285782", "call 0x6f1cccc0"], ["0x6f285787", "movdqu xmm0, xmmword ptr [ebp - 0x24]"], ["0x6f28578c", "mov eax, dword ptr [ebp - 0x14]"], ["0x6f28578f", "lea edx, [ebp - 0xc8]"], ["0x6f285795", "lea ecx, [ebp - 0x180]"], ["0x6f28579b", "mov dword ptr [ebp - 0x78], eax"], ["0x6f28579e", "movdqu xmmword ptr [ebp - 0x88], xmm0"], ["0x6f2857a6", "mov byte ptr [ebp - 0x180], 0"], ["0x6f2857ad", "mov byte ptr [ebp - 0x160], 0"], ["0x6f2857b4", "mov byte ptr [ebp - 0x150], 0"], ["0x6f2857bb", "call 0x6f2833f0"], ["0x6f2857c0", "mov edx, edi"], ["0x6f2857c2", "lea ecx, [ebp - 0x180]"], ["0x6f2857c8", "mov ebx, eax"], ["0x6f2857ca", "call 0x6f30f630"], ["0x6f2857cf", "jmp 0x6f2857d4"], ["0x6f2857d1", "mov esi, dword ptr [ebp + 0x10]"], ["0x6f2857d4", "push edi"], ["0x6f2857d5", "push 0"], ["0x6f2857d7", "mov edx, 0x6f2847f0"], ["0x6f2857dc", "mov ecx, 0x40090081"], ["0x6f2857e1", "call 0x6f30ed20"], ["0x6f2857e6", "test ebx, ebx"], ["0x6f2857e8", "je 0x6f2859c8"], ["0x6f2857ee", "test esi, esi"], ["0x6f2857f0", "je 0x6f2858a5"], ["0x6f2857f6", "test edi, edi"], ["0x6f2857f8", "jne 0x6f28588f"], ["0x6f2857fe", "call 0x6f30e9a0"], ["0x6f285803", "test eax, eax"], ["0x6f285805", "je 0x6f28584a"], ["0x6f285807", "call 0x6f30e300"], ["0x6f28580c", "test eax, eax"], ["0x6f28580e", "je 0x6f28584a"], ["0x6f285810", "or byte ptr [ebp - 0x98], 1"], ["0x6f285817", "lea edx, [ebp - 0xc8]"], ["0x6f28581d", "lea ecx, [ebp - 0x180]"], ["0x6f285823", "mov byte ptr [ebp - 0x180], 0"], ["0x6f28582a", "mov byte ptr [ebp - 0x160], 0"], ["0x6f285831", "mov byte ptr [ebp - 0x150], 0"], ["0x6f285838", "call 0x6f2833f0"], ["0x6f28583d", "xor edx, edx"], ["0x6f28583f", "lea ecx, [ebp - 0x180]"], ["0x6f285845", "call 0x6f30f630"], ["0x6f28584a", "call 0x6f2821e0"], ["0x6f28584f", "test eax, eax"], ["0x6f285851", "jne 0x6f28586c"], ["0x6f285853", "mov edx, esi"], ["0x6f285855", "xor ecx, ecx"], ["0x6f285857", "call 0x6f281460"], ["0x6f28585c", "cmp dword ptr [ebp + 0x14], 0"], ["0x6f285860", "je 0x6f285873"], ["0x6f285862", "lea ecx, [ebp - 0x74]"], ["0x6f285865", "call 0x6f83fca0"], ["0x6f28586a", "jmp 0x6f285873"], ["0x6f28586c", "mov ecx, eax"], ["0x6f28586e", "call 0x6f286a90"], ["0x6f285873", "cmp dword ptr [ebp + 0x18], 0"], ["0x6f285877", "je 0x6f285956"], ["0x6f28587d", "lea ecx, [ebp - 0xc8]"], ["0x6f285883", "call 0x6f282fc0"], ["0x6f285888", "mov ebx, eax"], ["0x6f28588a", "jmp 0x6f285956"], ["0x6f28588f", "movzx ecx, byte ptr [ebp - 0x98]"], ["0x6f285896", "shr ecx, 1"], ["0x6f285898", "and ecx, 1"], ["0x6f28589b", "call 0x6f30f8e0"], ["0x6f2858a0", "jmp 0x6f285956"], ["0x6f2858a5", "lea ecx, [ebp - 0x74]"], ["0x6f2858a8", "call 0x6f287160"], ["0x6f2858ad", "test eax, eax"], ["0x6f2858af", "je 0x6f2859c8"], ["0x6f2858b5", "lea ecx, [ebp - 0xc8]"], ["0x6f2858bb", "call 0x6f282fc0"], ["0x6f2858c0", "xor edx, edx"], ["0x6f2858c2", "mov ecx, edi"], ["0x6f2858c4", "mov ebx, eax"], ["0x6f2858c6", "call 0x6f281460"], ["0x6f2858cb", "call 0x6f2821f0"], ["0x6f2858d0", "cmp dword ptr [ebp + 0x14], 0"], ["0x6f2858d4", "mov dword ptr [ebp - 0x188], eax"], ["0x6f2858da", "je 0x6f2858f0"], ["0x6f2858dc", "mov ecx, eax"], ["0x6f2858de", "call 0x6f1c62b0"], ["0x6f2858e3", "mov ecx, eax"], ["0x6f2858e5", "call 0x6f83fca0"], ["0x6f2858ea", "mov eax, dword ptr [ebp - 0x188]"], ["0x6f2858f0", "test ebx, ebx"], ["0x6f2858f2", "je 0x6f2859c8"], ["0x6f2858f8", "add eax, 0x3ec"], ["0x6f2858fd", "lea ecx, [ebp - 0x24]"], ["0x6f285900", "push eax"], ["0x6f285901", "call 0x6f27f070"], ["0x6f285906", "mov dword ptr [ebp - 4], 0"], ["0x6f28590d", "call 0x6f2821e0"], ["0x6f285912", "mov edx, eax"], ["0x6f285914", "mov eax, dword ptr [ebp - 0x188]"], ["0x6f28591a", "cmp dword ptr [eax + 0x400], 0"], ["0x6f285921", "jne 0x6f285927"], ["0x6f285923", "xor ecx, ecx"], ["0x6f285925", "jmp 0x6f28592d"], ["0x6f285927", "mov ecx, dword ptr [eax + 0x3e4]"], ["0x6f28592d", "push ecx"], ["0x6f28592e", "lea eax, [ebp - 0x24]"], ["0x6f285931", "mov ecx, edx"], ["0x6f285933", "push eax"], ["0x6f285934", "call 0x6f281ec0"], ["0x6f285939", "mov eax, dword ptr [ebp - 0x1c]"], ["0x6f28593c", "mov dword ptr [ebp - 4], 0xffffffff"], ["0x6f285943", "test eax, eax"], ["0x6f285945", "je 0x6f285956"], ["0x6f285947", "push 0"], ["0x6f285949", "push -2"], ["0x6f28594b", "push 0x6fb8278c"], ["0x6f285950", "push eax"], ["0x6f285951", "call 0x6f1205ce"], ["0x6f285956", "test ebx, ebx"], ["0x6f285958", "je 0x6f2859c8"], ["0x6f28595a", "mov ecx, 0x40090079"], ["0x6f28595f", "push edi"], ["0x6f285960", "push 0"], ["0x6f285962", "test esi, esi"], ["0x6f285964", "je 0x6f285989"], ["0x6f285966", "mov edx, 0x6f2851a0"], ["0x6f28596b", "call 0x6f30ed20"], ["0x6f285970", "push edi"], ["0x6f285971", "push 0"], ["0x6f285973", "mov edx, 0x6f285370"], ["0x6f285978", "mov ecx, 0x4009007a"], ["0x6f28597d", "call 0x6f30ed20"], ["0x6f285982", "mov edx, 0x6f284f90"], ["0x6f285987", "jmp 0x6f2859aa"], ["0x6f285989", "mov edx, 0x6f285340"], ["0x6f28598e", "call 0x6f30ed20"], ["0x6f285993", "push edi"], ["0x6f285994", "push 0"], ["0x6f285996", "mov edx, 0x6f285400"], ["0x6f28599b", "mov ecx, 0x4009007a"], ["0x6f2859a0", "call 0x6f30ed20"], ["0x6f2859a5", "mov edx, 0x6f2848d0"], ["0x6f2859aa", "push edi"], ["0x6f2859ab", "push 0"], ["0x6f2859ad", "mov ecx, 0x4009007e"], ["0x6f2859b2", "call 0x6f30ed20"], ["0x6f2859b7", "mov edx, dword ptr [ebp + 8]"], ["0x6f2859ba", "mov cl, byte ptr [ebp - 0x181]"], ["0x6f2859c0", "push edi"], ["0x6f2859c1", "call 0x6f2832f0"], ["0x6f2859c6", "jmp 0x6f2859d8"], ["0x6f2859c8", "call 0x6f30f560"], ["0x6f2859cd", "xor edx, edx"], ["0x6f2859cf", "push eax"], ["0x6f2859d0", "lea ecx, [edx + 7]"], ["0x6f2859d3", "call 0x6f30e9c0"], ["0x6f2859d8", "mov ecx, dword ptr [ebp - 0xc]"], ["0x6f2859db", "mov dword ptr fs:[0], ecx"], ["0x6f2859e2", "pop ecx"], ["0x6f2859e3", "pop edi"], ["0x6f2859e4", "pop esi"], ["0x6f2859e5", "pop ebx"], ["0x6f2859e6", "mov ecx, dword ptr [ebp - 0x10]"], ["0x6f2859e9", "xor ecx, ebp"], ["0x6f2859eb", "call 0x6f771125"], ["0x6f2859f0", "mov esp, ebp"], ["0x6f2859f2", "pop ebp"], ["0x6f2859f3", "ret 0x14"]]}, "b284f90": {"start": "0x6f284f90", "end": "0x6f28507d", "bytes": 237, "sha": "bf8b3841a516648a8ddadd8de266389e2de38e95b94b321ca5ca1053929f49e8", "boundary": "ret+cc(3)"}, "needles": [["0x6f2856fe", "mov byte ptr [ebp - 0x181], dl"], ["0x6f285704", "mov esi, ecx"], ["0x6f285708", "mov byte ptr [ebp - 0xc8], 0"], ["0x6f285724", "call 0x6f283400"], ["0x6f285729", "mov edi, dword ptr [ebp + 0xc]"], ["0x6f28572e", "test ebx, ebx"], ["0x6f285736", "mov eax, dword ptr [esi + 0xb4]"], ["0x6f285741", "je 0x6f28574a"], ["0x6f285743", "xor esi, esi"], ["0x6f28574a", "test eax, 0x100"], ["0x6f285751", "mov esi, 1"], ["0x6f285758", "call 0x6f30e2d0"], ["0x6f28575d", "mov esi, dword ptr [ebp + 0x10]"], ["0x6f285760", "cmp eax, 0x424e4554"], ["0x6f285765", "jne 0x6f285773"], ["0x6f285767", "cmp esi, 5"], ["0x6f28576a", "je 0x6f285778"], ["0x6f28576c", "mov esi, 4"], ["0x6f285773", "cmp esi, 5"], ["0x6f285776", "jne 0x6f2857d4"], ["0x6f285778", "push 0"], ["0x6f285782", "call 0x6f1cccc0"], ["0x6f2857bb", "call 0x6f2833f0"], ["0x6f2857ca", "call 0x6f30f630"], ["0x6f2857d4", "push edi"], ["0x6f2857d7", "mov edx, 0x6f2847f0"], ["0x6f2857dc", "mov ecx, 0x40090081"], ["0x6f2857e1", "call 0x6f30ed20"], ["0x6f2857e6", "test ebx, ebx"], ["0x6f2857fe", "call 0x6f30e9a0"], ["0x6f285807", "call 0x6f30e300"], ["0x6f285810", "or byte ptr [ebp - 0x98], 1"], ["0x6f285838", "call 0x6f2833f0"], ["0x6f285845", "call 0x6f30f630"], ["0x6f28584a", "call 0x6f2821e0"], ["0x6f285857", "call 0x6f281460"], ["0x6f285865", "call 0x6f83fca0"], ["0x6f28586e", "call 0x6f286a90"], ["0x6f285877", "je 0x6f285956"], ["0x6f285883", "call 0x6f282fc0"], ["0x6f28588f", "movzx ecx, byte ptr [ebp - 0x98]"], ["0x6f28589b", "call 0x6f30f8e0"], ["0x6f2858a5", "lea ecx, [ebp - 0x74]"], ["0x6f2858a8", "call 0x6f287160"], ["0x6f2858bb", "call 0x6f282fc0"], ["0x6f2858c6", "call 0x6f281460"], ["0x6f2858cb", "call 0x6f2821f0"], ["0x6f2858de", "call 0x6f1c62b0"], ["0x6f2858f8", "add eax, 0x3ec"], ["0x6f285901", "call 0x6f27f070"], ["0x6f28590d", "call 0x6f2821e0"], ["0x6f28591a", "cmp dword ptr [eax + 0x400], 0"], ["0x6f285927", "mov ecx, dword ptr [eax + 0x3e4]"], ["0x6f285934", "call 0x6f281ec0"], ["0x6f28593c", "mov dword ptr [ebp - 4], 0xffffffff"], ["0x6f28594b", "push 0x6fb8278c"], ["0x6f285951", "call 0x6f1205ce"], ["0x6f28595a", "mov ecx, 0x40090079"], ["0x6f285962", "test esi, esi"], ["0x6f285966", "mov edx, 0x6f2851a0"], ["0x6f28596b", "call 0x6f30ed20"], ["0x6f285973", "mov edx, 0x6f285370"], ["0x6f28597d", "call 0x6f30ed20"], ["0x6f285982", "mov edx, 0x6f284f90"], ["0x6f285987", "jmp 0x6f2859aa"], ["0x6f285989", "mov edx, 0x6f285340"], ["0x6f28598e", "call 0x6f30ed20"], ["0x6f285996", "mov edx, 0x6f285400"], ["0x6f2859a0", "call 0x6f30ed20"], ["0x6f2859a5", "mov edx, 0x6f2848d0"], ["0x6f2859ad", "mov ecx, 0x4009007e"], ["0x6f2859b2", "call 0x6f30ed20"], ["0x6f2859b7", "mov edx, dword ptr [ebp + 8]"], ["0x6f2859ba", "mov cl, byte ptr [ebp - 0x181]"], ["0x6f2859c1", "call 0x6f2832f0"], ["0x6f2859c8", "call 0x6f30f560"], ["0x6f2859d0", "lea ecx, [edx + 7]"], ["0x6f2859d3", "call 0x6f30e9c0"], ["0x6f2859eb", "call 0x6f771125"], ["0x6f2859f3", "ret 0x14"]], "ed20_census": [{"site": "0x6f2857e1", "key": ["0x6f2857dc", "mov ecx, 0x40090081"], "edx": ["0x6f2857d7", "mov edx, 0x6f2847f0"]}, {"site": "0x6f28596b", "key": ["0x6f28595a", "mov ecx, 0x40090079"], "edx": ["0x6f285966", "mov edx, 0x6f2851a0"]}, {"site": "0x6f28597d", "key": ["0x6f285978", "mov ecx, 0x4009007a"], "edx": ["0x6f285973", "mov edx, 0x6f285370"]}, {"site": "0x6f28598e", "key": ["0x6f285978", "mov ecx, 0x4009007a"], "edx": ["0x6f285989", "mov edx, 0x6f285340"]}, {"site": "0x6f2859a0", "key": ["0x6f28599b", "mov ecx, 0x4009007a"], "edx": ["0x6f285996", "mov edx, 0x6f285400"]}, {"site": "0x6f2859b2", "key": ["0x6f2859ad", "mov ecx, 0x4009007e"], "edx": ["0x6f2859a5", "mov edx, 0x6f2848d0"]}], "callers": ["0x6f2846d0", "0x6f284780", "0x6f2847e0"], "hits": [], "callees": {"sites": 35, "unique": ["0x6f1205ce", "0x6f1c62b0", "0x6f1cccc0", "0x6f27f070", "0x6f281460", "0x6f281ec0", "0x6f2821e0", "0x6f2821f0", "0x6f282fc0", "0x6f2832f0", "0x6f2833f0", "0x6f283400", "0x6f286a90", "0x6f287160", "0x6f30e2d0", "0x6f30e300", "0x6f30e9a0", "0x6f30e9c0", "0x6f30ed20", "0x6f30f560", "0x6f30f630", "0x6f30f8e0", "0x6f771125", "0x6f83fca0"], "unique_count": 24}}''')

lines = []


def A(t):
    lines.append(t)


check("S0 Game.dll sha256 门", dll_sha == P["dll_sha"])
A("STARTORCH G0 identity＝Game.dll sha256 " + dll_sha[:16] + "…0c3a（动前实跑一致）＝R597 节沿留移交②（FUN_6f2856d0 806B 逐句＝启动编排宿主 own-body 全 SEQ＋station operand 级表）")

pb = P["b2856d0"]
va = int(pb["start"], 16)
ins, ext, note = walk(va)
s, e2 = ext
sha = hashlib.sha256(rd(s, e2 - s)).hexdigest()
seq = [[hex(a), t] for a, n, t in ins]
ok0 = (hex(s) == pb["start"] and hex(e2) == pb["end"] and e2 - s == pb["bytes"] and len(ins) == pb["count"]
       and sha == pb["sha"] and note == pb["boundary"] and hex(rd(s - 1, 1)[0]) == pb["prev"] and seq == pb["seq"])
check(f"G0 b2856d0 {pb['start']}..{pb['end']} {pb['bytes']}B/{pb['count']} ins sha {pb['sha'][:16]}… boundary={pb['boundary']} prev={pb['prev']}（全 SEQ 恒等）", ok0)
A("b2856d0＝[" + pb["start"] + "," + pb["end"] + ") " + str(pb["bytes"]) + "B/" + str(pb["count"]) + " ins sha " + pb["sha"] + " boundary=" + pb["boundary"])

ab = P["b284f90"]
ia, iext, inode = walk(int(ab["start"], 16))
asha = hashlib.sha256(rd(iext[0], iext[1] - iext[0])).hexdigest()
check(f"G1 锚 cb284f90 {ab['bytes']}B sha {ab['sha'][:16]}… boundary={ab['boundary']}（R597 PIN join·零漂移）",
      hex(iext[0]) == ab["start"] and hex(iext[1]) == ab["end"] and asha == ab["sha"] and inode == ab["boundary"])

sm = dict(seq)
ok2 = all(sm.get(a) == t for a, t in P["needles"])
check(f"G2 站级针表恰 {len(P['needles'])} 针全中（序言/门/模式阶梯/BNET 魔数/mode5 支/81 站/三分臂/尾面板六站/尾站/失败尾）", ok2)

A("")
A("== G3 30ed20 注册站 census（operand 级·站/键/edx 机械 derive） ==")
cens = []
lk = le = None
for a, n, t in [(int(x[0], 16), 0, x[1]) for x in pb["seq"]]:
    if t.startswith("mov ecx, 0x4009"):
        lk = [hex(a), t]
    if t.startswith("mov edx, 0x6f"):
        le = [hex(a), t]
    if t == "call 0x6f30ed20":
        cens.append({"site": hex(a), "key": lk, "edx": le})
check(f"G3 30ed20 站恰 {len(cens)}（R597 census join）且站/键/edx 全字段机械等", cens == P["ed20_census"] and len(cens) == 6)
for c in P["ed20_census"]:
    A("站 " + c["site"] + "＝" + c["key"][1] + "（站 " + c["key"][0] + "）＋" + c["edx"][1] + "（站 " + c["edx"][0] + "）")

A("")
A("== G4/G5 进入通道与取址复核 ==")
tsc = [x for x in secs if x[0] == ".text"][0]
rawb = data[tsc[3]: tsc[3] + tsc[4]]
callers = []
for i in range(len(rawb) - 5):
    if rawb[i] != 0xE8:
        continue
    rel = int.from_bytes(rawb[i + 1: i + 5], "little", signed=True)
    if tsc[1] + i + 5 + rel == 0x6F2856D0:
        callers.append(hex(tsc[1] + i))
check(f"G4 E8 raw 全 .text 恰 {len(callers)}＝cb 三体直呼（e0229 §C3 join）", callers == P["callers"] and len(callers) == 3)
import struct as _s
hits = []
for nm, sva, v, r0, rs in secs:
    pat = _s.pack("<I", 0x6F2856D0)
    r = data[r0: r0 + rs]
    st = 0
    while True:
        i = r.find(pat, st)
        if i < 0:
            break
        hits.append({"va": hex(sva + i), "sec": nm})
        st = i + 1
check(f"G5 imm32 dword 全节区恰 {len(hits)}＝零取址（e0229「全段零取址 dword」join·面板以通道发送值形态）", hits == P["hits"] and len(hits) == 0)

A("")
A("== G6 callee census ==")
calls = [t for a, t in seq if t.startswith("call ")]
uniq = sorted(set(t.split()[1] for t in calls))
check(f"G6 callee 恰 {len(calls)} 站/{len(uniq)} 体（机读表全等·e0338 §5 链 join）",
      len(calls) == P["callees"]["sites"] and uniq == P["callees"]["unique"] and len(uniq) == P["callees"]["unique_count"])

A("")
A("== 语义归判（逐句·业务名不发明·承既档域词 E-0212⑨／e0338 §5／e0287 ㊜㊝㊱／e0229 §⑥K-1／e0149 孪生） ==")
A("①**序言/签名**＝SEH 帧（scope 0x6f8cecc8＋GS cookie [0x6fb6a774]→[ebp-0x10]）＋sub esp,0x17c＋**入口 dl 字节参→[ebp-0x181]（尾站 0x6f2859ba `mov cl,[ebp-0x181]` 转发）**＋esi=ecx（this）＝**ret 0x14＝五栈参 {arg1=[ebp+8]→尾站 edx／arg2=[ebp+0xc]=edi（尾面板六站 push edi 值）／arg3=[ebp+0x10]=mode 分流位（E-0212 param_3·cb 三体第三 push {3,3,5}）／arg4=[ebp+0x14]／arg5=[ebp+0x18]}**＝②**预备与门**＝四字节局部清零 {[ebp-0xc8]/[ebp-0xa8]/[ebp-0x74]/[ebp-0x3e]}→**call 0x6f283400（ecx=&[ebp-0xc8]·edx=this）→ebx＝门**（e0338 §5「283400() 门」join·e0287:297 槽55 行带构造同体）→edi=arg2→败→0x6f2857d1（esi=arg3 直落 81 站）")
A("③**模式阶梯**＝[esi+0xb4] 位门 {test 0x200→esi=0（站 0x6f285741/43）／test 0x100→esi=1（0x6f28574a/51）}（e0212⑨「旗标归一」join）→**call 0x6f30e2d0（站 0x6f285758·e0229「BN 魔数门」）→`cmp eax,0x424e4554`（站 0x6f285760＝'BNET' 四字节魔数·E-0212/e0338/E-0162 同值 join）**→BNET：mode==5→专用序支／mode≠5→**esi=4 强制归一（站 0x6f28576c）**→面板；非 BNET：mode==5→专用序支（0x6f285776 `jne 面板` 不跳落穿）；mode∈{3,4}→面板原值＝④**mode5 专用序支（0x6f285778..0x6f2857cf）**＝call 0x6f1cccc0（push {0,1}·站 0x6f285782）＝**8 文件 SHA-1 编排（e0212:57 caller 表含 2856d0 join）**→16B 拷贝（movdqu [ebp-0x24]→[ebp-0x88]）→三字节清→**call 0x6f2833f0（站 0x6f2857bb＝尾跳 thunk→0x6f842600 请求记录验证器·e0287 事实㊱ join·其 caller 表 2856d0×2 join）**→edx=edi→**call 0x6f30f630（站 0x6f2857ca）**→jmp 面板")
A("⑤**81 站（0x6f2857d4..0x6f2857e6·两路汇合恒装）**＝push edi／push 0／**mov edx,0x6f2847f0（站 0x6f2857d7＝就绪门开篇体·R597 退出通道体·handler 值本窗新钉）**／mov ecx,0x40090081／call 0x6f30ed20（站 0x6f2857e1）＝键 81→2847f0 注册站（e0229 键族普查 81×29 join）＝⑥**ebx 门与主径三分**＝test ebx→败→失败尾；**esi==0 臂（0x6f2858a5）**＝call 0x6f287160（站 0x6f2858a8）→败支失败尾→call 0x6f282fc0（站 0x6f2858bb＝**装载核内联·e0338 §5 join**）→ebx→call 0x6f281460（站 0x6f2858c6·ecx=edi·edx=0＝**CNetGlueGameSetup 装载器·e0287 事实㊜ join**）→call 0x6f2821f0（站 0x6f2858cb→[ebp-0x188]＝setup 对象）→arg4≠0→**call 0x6f1c62b0（站 0x6f2858de·当前地图路径 getter·e0212⑨ 域词）＋call 0x6f83fca0（站 0x6f2858e5）**→test ebx→败支失败尾→**add eax,0x3ec→call 0x6f27f070（站 0x6f285901·e0338「27f070(setup+0x3ec)」join）**→[ebp-4]=0→call 0x6f2821e0（站 0x6f28590d＝**CNetGlueGameSetup getter [0x6fbe4fe0]·e0287 ㊜**）→edx→**[setup+0x400]==0→ecx=0／else→ecx=[setup+0x3e4]（站 0x6f28591a/27）**→push ecx→push &[ebp-0x24]→ecx=edx→**call 0x6f281ec0（站 0x6f285934·e0287 事实㊝「地图装载完成」GS+0x28 word 站体 join）**→eax=[ebp-0x1c]→非零→**push {0,-2,0x6fb8278c}→call 0x6f1205ce（站 0x6f285951＝Storm SMemFree·tag 0x6fb8278c＝'AUSLOT_GAMESETUP_WAR3_0003_Net'·e0338 §5 join）**")
A("⑦**esi≠0∧edi==0 臂（0x6f2857fe..0x6f28588a）**＝call 0x6f30e9a0（站 0x6f2857fe）→门→call 0x6f30e300（站 0x6f285807）→门→`or byte [ebp-0x98],1`（站 0x6f285810）→重建 [ebp-0x180] 三字节清→call 0x6f2833f0（站 0x6f285838·edx=&[ebp-0xc8]）→xor edx→call 0x6f30f630（站 0x6f285845）→**call 0x6f2821e0（站 0x6f28584a＝门链站一·e0229 K-1 join）**→非零→call 0x6f286a90（站 0x6f28586e·ecx=eax）；零→edx=esi(mode)·ecx=0→call 0x6f281460（站 0x6f285857）→arg4≠0→call 0x6f83fca0（站 0x6f285865·ecx=&[ebp-0x74]）→arg5≠0→call 0x6f282fc0（站 0x6f285883）→ebx＝**edi≠0 臂（0x6f28588f）**＝movzx ecx,[ebp-0x98]→shr 1→and 1→**call 0x6f30f8e0（站 0x6f28589b）**→jmp 尾面板")
A("⑧**尾注册面板（0x6f285956..0x6f2859b6）双臂机读**＝test ebx→败支失败尾→`mov ecx,0x40090079`（站 0x6f28595a）→push edi/push 0→test esi：**esi≠0 臂装 4 站 {79→0x6f2851a0（站 0x6f28596b·e0229 §C4 join）／7a→twinA 0x6f285370（站 0x6f28597d·e0149 孪生A xref join）／7a→twinB 0x6f285400（站 0x6f2859a0·e0149 孪生B xref join）／7e→0x6f284f90（站 0x6f2859b2·R597 join·站 0x6f285982 mov edx 后 `jmp 0x6f2859aa` 越过 esi==0 臂）}；esi==0 臂装 3 站 {7a→0x6f285340（站 0x6f28598e·e0229 §C4 join）/7a→twinB（站 0x6f2859a0）/7e→0x6f2848d0（站 0x6f2859b2·R597 join·站 0x6f2859a5 默认 edx 被 esi≠0 臂覆写形）}＝无 79 无 twinA＝e0338 §5「尾 ed20 ×3~5」机读收口（3/4 站＋前段 81 恒装）**＝面板 push edi/push 0 双参恒形（arg2 透传）＝⑨**尾站与失败尾**＝**call 0x6f2832f0（站 0x6f2859c1·edx=[ebp+8]=arg1·cl=[ebp-0x181]=入口 dl·push edi）**→epilogue（SEH 卸链＋call 0x6f771125＝__security_check_cookie＋ret 0x14）；失败尾（0x6f2859c8）＝call 0x6f30f560（站 0x6f2859c8）→push eax→lea ecx,[edx+7]（站 0x6f2859d0）→**call 0x6f30e9c0（站 0x6f2859d3）＝GAME_STATE(7,…)（284f90 零臂同形 join·e0229 K-1）**＝**R597 节沿留移交②就此闭合（全 SEQ 机读层＋station operand 级表落档·E-0212⑨/e0338 §5 散文链之上机读化）**")
A("")
A("== 勘误候选（原文不回改·归属窗复核） ==")
A("①e0147:72「FUN_6f2847f0←0x6f2857d7（FUN_6f2856d0 806B 体内）」列 E8 caller——机读＝站 0x6f2857d7 为 `mov edx,0x6f2847f0` 的 imm32 operand（键 81 通道注册值形态·非指令起点非 E8·2856d0 体内零 2847f0 直调）＝R597 勘正机理第三变体（「非指令起点只证非起点不证非引用」之逆用：operand 引用≠caller）②E-0212:197 ⑨「BN∧param_3==5 走 SHA-1 编排」措辞收窄——机读＝**mode==5 单独门**（0x6f285773 `cmp esi,5; jne 面板` 落穿＝非 BNET∧5 同走专用序支）；e0338 §5「（非 BNET∧5 同）」既档正确＝两档措辞差归 E-0212 归属窗核")
A("")
A("== 沿留移交（R600 起·按需域窗） ==")
A("①283400/287160/281ec0/286a90/30f8e0/30f560 callee own-body（e0338/e0287 既档域窗按需·本窗零直读）②mode5 支 0x6f30f630 own-body（e0212/e0338 既档·按需）③esi==0 臂 setup 对象身份（2821f0 getter·+0x3ec/+0x3e4/+0x400 域·e0287 域窗）④cb 三体逐句（e0229 §C3 未定义区 0x6f284680/740/7a0·域窗按需）⑤R593/R597/R598 沿留承原样＝**R597 节沿留移交②就此闭合（落档不落码）**")
A("")
A("== provenance ==")
A("探针 evidence/parsers/probe_e0335_startorch_ev.py（builder build_probe.py→probe_template PIN 机械注入·工作件 .local/battle-startorch-ev-r599/ 不入仓）＝" + str(PASS) + "/" + str(PASS + FAIL) + " SELF-CHECK")

want = "\n".join(lines) + "\n"
want_sha = hashlib.sha256(want.encode("utf-8")).hexdigest()
if "--write" in sys.argv:
    import os
    if os.path.exists(SUMMARY):
        _old = open(SUMMARY, "rb").read()
        if _old != want.encode("utf-8") and SUMMARY_TAG.encode("utf-8") not in _old:
            print(f"[REFUSE] {SUMMARY} 已存在且非本探针产出（摘要守卫）")
            sys.exit(2)
    with open(SUMMARY, "wb") as f:
        f.write(want.encode("utf-8"))
    print(f"[WRITE] {SUMMARY} 落盘 sha256 {want_sha}")
elif "--check" in sys.argv:
    got = open(SUMMARY, "rb").read()
    got_sha = hashlib.sha256(got).hexdigest()
    check(f"摘要哈希对拍（盘面 {got_sha[:16]}… vs 现算 {want_sha[:16]}…）", got_sha == want_sha)

print(f"\nTOTAL: {PASS} PASS / {FAIL} FAIL")
probe_self = open(__file__, "rb").read()
print(f"probe sha256 {hashlib.sha256(probe_self).hexdigest()} {len(probe_self)}B")
if FAIL:
    sys.exit(1)
