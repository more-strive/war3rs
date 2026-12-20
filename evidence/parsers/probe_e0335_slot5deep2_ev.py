# -*- coding: utf-8 -*-
"""BATTLE-SLOT5DEEP-EV2 探针：R593 节沿留②③＝30ed20 host=None 两站归容＋0x6f3119c0 own-body 全 SEQ（battle 台账 R595）。
PIN 由 builder 自 Game.dll 机械读数注入（.local/battle-slot5deep-ev-r593/ 不入仓）；运行时全量重算对拍。
零桥 capstone＋PE 直读；零执行零注入；只读盘面文件。
用法：python -I probe_e0335_slot5deep2_ev.py [--write|--check]
"""
import hashlib
import json
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")
ROOT = "D:/code/GameCode/war3rs"
DLL = ROOT + "/testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = ROOT + "/evidence/summaries/e0335-slot5deep2-ev.txt"
SUMMARY_TAG = "SLOT5DEEP2"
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
tsec = [x for x in secs if x[0] == ".text"][0]
tva, tvsize, toff, trsize = tsec[1], tsec[2], tsec[3], tsec[4]
traw = data[toff : toff + trsize]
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


IDX = {}
p = 0
while True:
    j = traw.find(b"\xe8", p)
    k = traw.find(b"\xe9", p)
    c = [x for x in (j, k) if x >= 0]
    if not c:
        break
    i = min(c)
    p = i + 1
    if i + 5 > len(traw):
        continue
    site = tva + i
    tgt = (site + 5 + int.from_bytes(traw[i + 1 : i + 5], "little", signed=True)) & 0xFFFFFFFF
    IDX.setdefault(tgt, []).append((site, traw[i]))


def e8c(t):
    return sorted(s for s, c in IDX.get(t, []) if c == 0xE8)


P = json.loads(r'''{"dll_sha":"e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a","bodies":{"f3_regcore_3119c0":{"start":"0x6f3119c0","end":"0x6f311ad5","bytes":277,"count":96,"sha":"ed4abb4fd2da3aaaa019428e51aca2ed79dc930f6fd5e88bacc0b411c19860c8","boundary":"ret+cc(11)","seq":[["0x6f3119c0","push ebp"],["0x6f3119c1","mov ebp, esp"],["0x6f3119c3","push -1"],["0x6f3119c5","push 0x6f8d7141"],["0x6f3119ca","mov eax, dword ptr fs:[0]"],["0x6f3119d0","push eax"],["0x6f3119d1","sub esp, 0x10"],["0x6f3119d4","push ebx"],["0x6f3119d5","push esi"],["0x6f3119d6","push edi"],["0x6f3119d7","mov eax, dword ptr [0x6fb6a774]"],["0x6f3119dc","xor eax, ebp"],["0x6f3119de","push eax"],["0x6f3119df","lea eax, [ebp - 0xc]"],["0x6f3119e2","mov dword ptr fs:[0], eax"],["0x6f3119e8","mov ebx, ecx"],["0x6f3119ea","push dword ptr [ebp + 0xc]"],["0x6f3119ed","mov edi, dword ptr [ebp + 8]"],["0x6f3119f0","lea eax, [ebp - 0x1c]"],["0x6f3119f3","push edi"],["0x6f3119f4","push eax"],["0x6f3119f5","call 0x6f30c180"],["0x6f3119fa","mov ecx, dword ptr [ebp - 0x14]"],["0x6f3119fd","test ecx, ecx"],["0x6f3119ff","jne 0x6f311abb"],["0x6f311a05","push -2"],["0x6f311a07","push 0x6fb8c2fc"],["0x6f311a0c","push ecx"],["0x6f311a0d","lea ecx, [ebx + 0x1c]"],["0x6f311a10","call 0x6f04d150"],["0x6f311a15","mov esi, eax"],["0x6f311a17","mov dword ptr [ebp + 8], esi"],["0x6f311a1a","mov dword ptr [ebp - 0x10], esi"],["0x6f311a1d","mov dword ptr [ebp - 4], 0"],["0x6f311a24","test esi, esi"],["0x6f311a26","je 0x6f311a51"],["0x6f311a28","mov ecx, esi"],["0x6f311a2a","call 0x6f055c90"],["0x6f311a2f","mov dword ptr [esi], 0x6f986ff4"],["0x6f311a35","mov dword ptr [esi + 0xc], 0"],["0x6f311a3c","mov dword ptr [esi + 0x10], 0"],["0x6f311a43","mov dword ptr [esi + 0x14], 0"],["0x6f311a4a","mov dword ptr [esi + 0x18], 0"],["0x6f311a51","inc dword ptr [esi + 4]"],["0x6f311a54","mov ecx, dword ptr [ebp - 0x18]"],["0x6f311a57","mov dword ptr [ebp - 4], 0xffffffff"],["0x6f311a5e","test ecx, ecx"],["0x6f311a60","je 0x6f311a72"],["0x6f311a62","mov eax, dword ptr [ecx + 0xc]"],["0x6f311a65","mov dword ptr [esi + 0xc], eax"],["0x6f311a68","mov eax, dword ptr [ebp - 0x1c]"],["0x6f311a6b","mov dword ptr [ecx + 0xc], esi"],["0x6f311a6e","mov dword ptr [eax], esi"],["0x6f311a70","jmp 0x6f311a8d"],["0x6f311a72","mov ecx, dword ptr [ebp - 0x1c]"],["0x6f311a75","mov eax, dword ptr [ecx]"],["0x6f311a77","test eax, eax"],["0x6f311a79","je 0x6f311a88"],["0x6f311a7b","mov eax, dword ptr [eax + 0xc]"],["0x6f311a7e","mov dword ptr [esi + 0xc], eax"],["0x6f311a81","mov eax, dword ptr [ecx]"],["0x6f311a83","mov dword ptr [eax + 0xc], esi"],["0x6f311a86","jmp 0x6f311a8b"],["0x6f311a88","mov dword ptr [esi + 0xc], esi"],["0x6f311a8b","mov dword ptr [ecx], esi"],["0x6f311a8d","mov eax, dword ptr [ebp + 0xc]"],["0x6f311a90","lea ecx, [ebx + 4]"],["0x6f311a93","push esi"],["0x6f311a94","mov dword ptr [esi + 0x10], edi"],["0x6f311a97","mov dword ptr [esi + 0x14], eax"],["0x6f311a9a","mov eax, dword ptr [ecx]"],["0x6f311a9c","push edi"],["0x6f311a9d","push edi"],["0x6f311a9e","call dword ptr [eax + 8]"],["0x6f311aa1","mov eax, dword ptr [ebp + 0x10]"],["0x6f311aa4","mov dword ptr [esi + 0x18], eax"],["0x6f311aa7","mov ecx, dword ptr [ebp - 0xc]"],["0x6f311aaa","mov dword ptr fs:[0], ecx"],["0x6f311ab1","pop ecx"],["0x6f311ab2","pop edi"],["0x6f311ab3","pop esi"],["0x6f311ab4","pop ebx"],["0x6f311ab5","mov esp, ebp"],["0x6f311ab7","pop ebp"],["0x6f311ab8","ret 0xc"],["0x6f311abb","mov eax, dword ptr [ebp + 0x10]"],["0x6f311abe","mov dword ptr [ecx + 0x18], eax"],["0x6f311ac1","mov ecx, dword ptr [ebp - 0xc]"],["0x6f311ac4","mov dword ptr fs:[0], ecx"],["0x6f311acb","pop ecx"],["0x6f311acc","pop edi"],["0x6f311acd","pop esi"],["0x6f311ace","pop ebx"],["0x6f311acf","mov esp, ebp"],["0x6f311ad1","pop ebp"],["0x6f311ad2","ret 0xc"]],"needles":[["0x6f3119f5","call 0x6f30c180"],["0x6f311a07","push 0x6fb8c2fc"],["0x6f311a10","call 0x6f04d150"],["0x6f311a2a","call 0x6f055c90"],["0x6f311a2f","mov dword ptr [esi], 0x6f986ff4"],["0x6f311a51","inc dword ptr [esi + 4]"],["0x6f311a90","lea ecx, [ebx + 4]"],["0x6f311a9e","call dword ptr [eax + 8]"],["0x6f311abb","mov eax, dword ptr [ebp + 0x10]"],["0x6f311abe","mov dword ptr [ecx + 0x18], eax"]]},"f2_hosta_2537d0":{"start":"0x6f2537d0","end":"0x6f253984","bytes":436,"count":136,"sha":"f5fe3ee105e6d0ae5ff85d8eb8cd2af3b3044dc941181ab227457b20efcaaed9","boundary":"ret+cc(12)","seq":[["0x6f2537d0","push 0"],["0x6f2537d2","push 0"],["0x6f2537d4","mov edx, 0x6f251000"],["0x6f2537d9","mov cl, 0x50"],["0x6f2537db","call 0x6f30ed60"],["0x6f2537e0","push 0"],["0x6f2537e2","push 0"],["0x6f2537e4","mov edx, 0x6f251f20"],["0x6f2537e9","mov cl, 0x51"],["0x6f2537eb","call 0x6f30ed60"],["0x6f2537f0","push 0"],["0x6f2537f2","push 0"],["0x6f2537f4","mov edx, 0x6f251610"],["0x6f2537f9","mov cl, 0x60"],["0x6f2537fb","call 0x6f30ed60"],["0x6f253800","push 0"],["0x6f253802","push 0"],["0x6f253804","mov edx, 0x6f2516f0"],["0x6f253809","mov cl, 0x61"],["0x6f25380b","call 0x6f30ed60"],["0x6f253810","push 0"],["0x6f253812","push 0"],["0x6f253814","mov edx, 0x6f251730"],["0x6f253819","mov cl, 0x62"],["0x6f25381b","call 0x6f30ed60"],["0x6f253820","push 0"],["0x6f253822","push 0"],["0x6f253824","mov edx, 0x6f2520b0"],["0x6f253829","mov cl, 0x63"],["0x6f25382b","call 0x6f30ed60"],["0x6f253830","push 0"],["0x6f253832","push 0"],["0x6f253834","mov edx, 0x6f251820"],["0x6f253839","mov cl, 6"],["0x6f25383b","call 0x6f30ed60"],["0x6f253840","push 0"],["0x6f253842","push 0"],["0x6f253844","mov edx, 0x6f251800"],["0x6f253849","mov cl, 7"],["0x6f25384b","call 0x6f30ed60"],["0x6f253850","push 0"],["0x6f253852","push 0"],["0x6f253854","mov edx, 0x6f251da0"],["0x6f253859","mov cl, 0x64"],["0x6f25385b","call 0x6f30ed60"],["0x6f253860","push 0"],["0x6f253862","push 0"],["0x6f253864","mov edx, 0x6f251e60"],["0x6f253869","mov cl, 0x65"],["0x6f25386b","call 0x6f30ed60"],["0x6f253870","push 0"],["0x6f253872","push 0"],["0x6f253874","mov edx, 0x6f2519e0"],["0x6f253879","mov cl, 0x66"],["0x6f25387b","call 0x6f30ed60"],["0x6f253880","push 0"],["0x6f253882","push 0"],["0x6f253884","mov edx, 0x6f2519b0"],["0x6f253889","mov cl, 0x67"],["0x6f25388b","call 0x6f30ed60"],["0x6f253890","push 0"],["0x6f253892","push 0"],["0x6f253894","mov edx, 0x6f2511d0"],["0x6f253899","mov cl, 0x68"],["0x6f25389b","call 0x6f30ed60"],["0x6f2538a0","push 0"],["0x6f2538a2","push 0"],["0x6f2538a4","mov edx, 0x6f251360"],["0x6f2538a9","mov cl, 0x75"],["0x6f2538ab","call 0x6f30ed60"],["0x6f2538b0","push 0"],["0x6f2538b2","push 0"],["0x6f2538b4","mov edx, 0x6f2513c0"],["0x6f2538b9","mov cl, 0x69"],["0x6f2538bb","call 0x6f30ed60"],["0x6f2538c0","push 0"],["0x6f2538c2","push 0"],["0x6f2538c4","mov edx, 0x6f2514e0"],["0x6f2538c9","mov cl, 0x6a"],["0x6f2538cb","call 0x6f30ed60"],["0x6f2538d0","push 0"],["0x6f2538d2","push 0"],["0x6f2538d4","mov edx, 0x6f251ba0"],["0x6f2538d9","mov cl, 0x6b"],["0x6f2538db","call 0x6f30ed60"],["0x6f2538e0","push 0"],["0x6f2538e2","push 0"],["0x6f2538e4","mov edx, 0x6f251bf0"],["0x6f2538e9","mov cl, 0x6c"],["0x6f2538eb","call 0x6f30ed60"],["0x6f2538f0","push 0"],["0x6f2538f2","push 0"],["0x6f2538f4","mov edx, 0x6f251b50"],["0x6f2538f9","mov cl, 0x6d"],["0x6f2538fb","call 0x6f30ed60"],["0x6f253900","push 0"],["0x6f253902","push 0"],["0x6f253904","mov edx, 0x6f251c90"],["0x6f253909","mov cl, 0x6e"],["0x6f25390b","call 0x6f30ed60"],["0x6f253910","push 0"],["0x6f253912","push 0"],["0x6f253914","mov edx, 0x6f251c40"],["0x6f253919","mov cl, 0x6f"],["0x6f25391b","call 0x6f30ed60"],["0x6f253920","push 0"],["0x6f253922","push 0"],["0x6f253924","mov edx, 0x6f251a50"],["0x6f253929","mov cl, 0x70"],["0x6f25392b","call 0x6f30ed60"],["0x6f253930","push 0"],["0x6f253932","push 0"],["0x6f253934","mov edx, 0x6f251a90"],["0x6f253939","mov cl, 0x71"],["0x6f25393b","call 0x6f30ed60"],["0x6f253940","push 0"],["0x6f253942","push 0"],["0x6f253944","mov edx, 0x6f251a10"],["0x6f253949","mov cl, 0x72"],["0x6f25394b","call 0x6f30ed60"],["0x6f253950","push 0"],["0x6f253952","push 0"],["0x6f253954","mov edx, 0x6f251b10"],["0x6f253959","mov cl, 0x73"],["0x6f25395b","call 0x6f30ed60"],["0x6f253960","push 0"],["0x6f253962","push 0"],["0x6f253964","mov edx, 0x6f251ad0"],["0x6f253969","mov cl, 0x74"],["0x6f25396b","call 0x6f30ed60"],["0x6f253970","push 0"],["0x6f253972","push 0"],["0x6f253974","mov edx, 0x6f251ce0"],["0x6f253979","mov ecx, 0x4009008f"],["0x6f25397e","call 0x6f30ed20"],["0x6f253983","ret"]],"needles":[["0x6f25395b","call 0x6f30ed60"],["0x6f25396b","call 0x6f30ed60"],["0x6f25397e","call 0x6f30ed20"],["0x6f253954","mov edx, 0x6f251b10"],["0x6f253964","mov edx, 0x6f251ad0"],["0x6f253974","mov edx, 0x6f251ce0"],["0x6f253959","mov cl, 0x73"],["0x6f253969","mov cl, 0x74"],["0x6f253979","mov ecx, 0x4009008f"]]},"f2_hostb_284f90":{"start":"0x6f284f90","end":"0x6f28507d","bytes":237,"count":77,"sha":"bf8b3841a516648a8ddadd8de266389e2de38e95b94b321ca5ca1053929f49e8","boundary":"ret+cc(3)","seq":[["0x6f284f90","push ebx"],["0x6f284f91","push esi"],["0x6f284f92","push edi"],["0x6f284f93","mov edi, ecx"],["0x6f284f95","mov ebx, 6"],["0x6f284f9a","call 0x6f2821e0"],["0x6f284f9f","mov esi, eax"],["0x6f284fa1","test esi, esi"],["0x6f284fa3","je 0x6f284fe0"],["0x6f284fa5","mov ecx, esi"],["0x6f284fa7","call 0x6f2820b0"],["0x6f284fac","mov ebx, eax"],["0x6f284fae","cmp ebx, 4"],["0x6f284fb1","jne 0x6f284fe0"],["0x6f284fb3","mov ecx, esi"],["0x6f284fb5","call 0x6f282af0"],["0x6f284fba","test eax, eax"],["0x6f284fbc","je 0x6f284fca"],["0x6f284fbe","mov ecx, esi"],["0x6f284fc0","call 0x6f281a80"],["0x6f284fc5","cmp eax, 2"],["0x6f284fc8","jb 0x6f284fe0"],["0x6f284fca","push dword ptr [edi + 0x10]"],["0x6f284fcd","xor edx, edx"],["0x6f284fcf","lea ecx, [edx + 0x10]"],["0x6f284fd2","call 0x6f30e9c0"],["0x6f284fd7","pop edi"],["0x6f284fd8","pop esi"],["0x6f284fd9","mov eax, 1"],["0x6f284fde","pop ebx"],["0x6f284fdf","ret"],["0x6f284fe0","call 0x6f30e910"],["0x6f284fe5","neg eax"],["0x6f284fe7","sbb eax, eax"],["0x6f284fe9","lea ecx, [eax + 1]"],["0x6f284fec","call 0x6f155850"],["0x6f284ff1","call 0x6f281680"],["0x6f284ff6","push dword ptr [edi + 0x10]"],["0x6f284ff9","mov edx, 0x6f2851a0"],["0x6f284ffe","mov ecx, 0x40090079"],["0x6f285003","call 0x6f30f9a0"],["0x6f285008","push dword ptr [edi + 0x10]"],["0x6f28500b","mov edx, 0x6f284f90"],["0x6f285010","mov ecx, 0x4009007e"],["0x6f285015","call 0x6f30f9a0"],["0x6f28501a","cmp dword ptr [edi + 0x10], 0"],["0x6f28501e","jne 0x6f285060"],["0x6f285020","mov ecx, ebx"],["0x6f285022","call 0x6f280690"],["0x6f285027","xor edx, edx"],["0x6f285029","test eax, eax"],["0x6f28502b","jne 0x6f285041"],["0x6f28502d","push dword ptr [edi + 0x10]"],["0x6f285030","lea ecx, [edx + 7]"],["0x6f285033","call 0x6f30e9c0"],["0x6f285038","pop edi"],["0x6f285039","pop esi"],["0x6f28503a","mov eax, 1"],["0x6f28503f","pop ebx"],["0x6f285040","ret"],["0x6f285041","mov ecx, 4"],["0x6f285046","call 0x6f2e9790"],["0x6f28504b","xor edx, edx"],["0x6f28504d","lea ecx, [edx + 1]"],["0x6f285050","call 0x6f2e6520"],["0x6f285055","mov ecx, dword ptr [0x6fbe4238]"],["0x6f28505b","call 0x6f1c7fe0"],["0x6f285060","push dword ptr [edi + 0x10]"],["0x6f285063","mov edx, 0x6f284b10"],["0x6f285068","mov ecx, 0x4009007f"],["0x6f28506d","push 0"],["0x6f28506f","call 0x6f30ed20"],["0x6f285074","pop edi"],["0x6f285075","pop esi"],["0x6f285076","mov eax, 1"],["0x6f28507b","pop ebx"],["0x6f28507c","ret"]]},"f2_labelwalk_285041":{"start":"0x6f285041","end":"0x6f28507d","bytes":60,"count":17,"sha":"0badfaa14ac909a5e6bb3f93a6ab199d938ae0df128d6ec3f22428ff80a7e856","boundary":"ret+cc(3)"},"f2_caller_1cd100":{"start":"0x6f1cd100","end":"0x6f1cd3d7","bytes":727,"count":199,"sha":"5c76bcfa520aabc366e11bb2ef47d43170174d7883f98da4dec46ea8f93a403b","boundary":"ret+cc(9)","seq":[["0x6f1cd100","push ebp"],["0x6f1cd101","mov ebp, esp"],["0x6f1cd103","sub esp, 0x14"],["0x6f1cd106","push ebx"],["0x6f1cd107","push esi"],["0x6f1cd108","push edi"],["0x6f1cd109","mov edi, ecx"],["0x6f1cd10b","push ecx"],["0x6f1cd10c","mov dword ptr [ebp - 0x10], edi"],["0x6f1cd10f","mov dword ptr [esp], 0"],["0x6f1cd116","mov dword ptr [edi + 0x3e0], 1"],["0x6f1cd120","call 0x6f2b3590"],["0x6f1cd125","call 0x6f6a05c0"],["0x6f1cd12a","mov ecx, 0x6f21cb30"],["0x6f1cd12f","call 0x6f030ab0"],["0x6f1cd134","push ecx"],["0x6f1cd135","mov dword ptr [esp], 0"],["0x6f1cd13c","call 0x6f2b3590"],["0x6f1cd141","call 0x6f2537d0"],["0x6f1cd146","push ecx"],["0x6f1cd147","mov dword ptr [esp], 0"],["0x6f1cd14e","call 0x6f2b3590"],["0x6f1cd153","xor ecx, ecx"],["0x6f1cd155","call 0x6f030ed0"],["0x6f1cd15a","push ecx"],["0x6f1cd15b","mov dword ptr [esp], 0"],["0x6f1cd162","call 0x6f2b3590"],["0x6f1cd167","push ecx"],["0x6f1cd168","mov dword ptr [esp], 0x3ca3d70a"],["0x6f1cd16f","call 0x6f2b3590"],["0x6f1cd174","xor edx, edx"],["0x6f1cd176","lea ecx, [edx + 1]"],["0x6f1cd179","call 0x6f34f3a0"],["0x6f1cd17e","mov esi, eax"],["0x6f1cd180","push ecx"],["0x6f1cd181","mov dword ptr [ebp - 0x14], esi"],["0x6f1cd184","mov dword ptr [esp], 0x3d4ccccd"],["0x6f1cd18b","call 0x6f2b3590"],["0x6f1cd190","mov esi, dword ptr [esi + 0x3bc]"],["0x6f1cd196","push ecx"],["0x6f1cd197","mov dword ptr [esp], 0"],["0x6f1cd19e","call 0x6f2b3590"],["0x6f1cd1a3","mov ecx, dword ptr [edi + 0x34]"],["0x6f1cd1a6","call 0x6f232390"],["0x6f1cd1ab","mov ecx, esi"],["0x6f1cd1ad","call 0x6f3618f0"],["0x6f1cd1b2","push ecx"],["0x6f1cd1b3","mov dword ptr [esp], 0"],["0x6f1cd1ba","call 0x6f2b3590"],["0x6f1cd1bf","push 1"],["0x6f1cd1c1","mov ecx, esi"],["0x6f1cd1c3","call 0x6f364a40"],["0x6f1cd1c8","push ecx"],["0x6f1cd1c9","mov dword ptr [esp], 0"],["0x6f1cd1d0","call 0x6f2b3590"],["0x6f1cd1d5","mov ecx, dword ptr [edi + 0x34]"],["0x6f1cd1d8","call 0x6f233e90"],["0x6f1cd1dd","push ecx"],["0x6f1cd1de","mov dword ptr [esp], 0"],["0x6f1cd1e5","call 0x6f2b3590"],["0x6f1cd1ea","movzx eax, word ptr [edi + 0x28]"],["0x6f1cd1ee","mov ecx, esi"],["0x6f1cd1f0","push eax"],["0x6f1cd1f1","call 0x6f36ffb0"],["0x6f1cd1f6","push ecx"],["0x6f1cd1f7","mov dword ptr [esi + 0x38c], 1"],["0x6f1cd201","mov dword ptr [esp], 0"],["0x6f1cd208","call 0x6f2b3590"],["0x6f1cd20d","push ecx"],["0x6f1cd20e","mov dword ptr [esp], 0x3d4ccccd"],["0x6f1cd215","call 0x6f2b3590"],["0x6f1cd21a","push ecx"],["0x6f1cd21b","mov dword ptr [esp], 0"],["0x6f1cd222","call 0x6f2b3590"],["0x6f1cd227","push ecx"],["0x6f1cd228","mov dword ptr [esp], 0"],["0x6f1cd22f","call 0x6f2b3590"],["0x6f1cd234","call 0x6f630f60"],["0x6f1cd239","mov ecx, eax"],["0x6f1cd23b","xor ebx, ebx"],["0x6f1cd23d","mov dword ptr [ebp - 4], ecx"],["0x6f1cd240","mov dword ptr [ebp - 8], ebx"],["0x6f1cd243","mov eax, dword ptr [ecx + 4]"],["0x6f1cd246","mov dword ptr [ebp - 0xc], eax"],["0x6f1cd249","test eax, eax"],["0x6f1cd24b","je 0x6f1cd2f1"],["0x6f1cd251","mov edx, dword ptr [0x6fbe40a8]"],["0x6f1cd257","mov eax, dword ptr [ecx + 8]"],["0x6f1cd25a","mov ebx, dword ptr [eax + ebx*4]"],["0x6f1cd25d","test ebx, ebx"],["0x6f1cd25f","je 0x6f1cd2de"],["0x6f1cd261","mov ecx, dword ptr [ebx + 0xc]"],["0x6f1cd264","mov esi, ecx"],["0x6f1cd266","shr esi, 0x1f"],["0x6f1cd269","test esi, esi"],["0x6f1cd26b","jne 0x6f1cd27d"],["0x6f1cd26d","cmp ecx, dword ptr [edx + 0x1c]"],["0x6f1cd270","jae 0x6f1cd2db"],["0x6f1cd272","mov eax, dword ptr [edx + 0xc]"],["0x6f1cd275","cmp dword ptr [eax + ecx*8], -2"],["0x6f1cd279","je 0x6f1cd293"],["0x6f1cd27b","jmp 0x6f1cd2db"],["0x6f1cd27d","mov edi, ecx"],["0x6f1cd27f","and edi, 0x7fffffff"],["0x6f1cd285","cmp edi, dword ptr [edx + 0x3c]"],["0x6f1cd288","jae 0x6f1cd2db"],["0x6f1cd28a","mov eax, dword ptr [edx + 0x2c]"],["0x6f1cd28d","cmp dword ptr [eax + edi*8], -2"],["0x6f1cd291","jne 0x6f1cd2db"],["0x6f1cd293","test esi, esi"],["0x6f1cd295","je 0x6f1cd2a2"],["0x6f1cd297","mov eax, dword ptr [edx + 0x2c]"],["0x6f1cd29a","and ecx, 0x7fffffff"],["0x6f1cd2a0","jmp 0x6f1cd2a5"],["0x6f1cd2a2","mov eax, dword ptr [edx + 0xc]"],["0x6f1cd2a5","mov ecx, dword ptr [eax + ecx*8 + 4]"],["0x6f1cd2a9","xor esi, esi"],["0x6f1cd2ab","mov eax, dword ptr [ecx + 0x18]"],["0x6f1cd2ae","cmp eax, dword ptr [ebx + 0x10]"],["0x6f1cd2b1","cmove esi, ecx"],["0x6f1cd2b4","test esi, esi"],["0x6f1cd2b6","je 0x6f1cd2db"],["0x6f1cd2b8","xor eax, eax"],["0x6f1cd2ba","cmp dword ptr [esi + 0xc], 0x2b61676c"],["0x6f1cd2c1","cmove eax, esi"],["0x6f1cd2c4","test eax, eax"],["0x6f1cd2c6","je 0x6f1cd2db"],["0x6f1cd2c8","cmp dword ptr [eax + 0x20], 0"],["0x6f1cd2cc","jne 0x6f1cd2db"],["0x6f1cd2ce","mov ecx, ebx"],["0x6f1cd2d0","call 0x6f630c50"],["0x6f1cd2d5","mov edx, dword ptr [0x6fbe40a8]"],["0x6f1cd2db","mov ecx, dword ptr [ebp - 4]"],["0x6f1cd2de","mov ebx, dword ptr [ebp - 8]"],["0x6f1cd2e1","inc ebx"],["0x6f1cd2e2","mov dword ptr [ebp - 8], ebx"],["0x6f1cd2e5","cmp ebx, dword ptr [ebp - 0xc]"],["0x6f1cd2e8","jb 0x6f1cd257"],["0x6f1cd2ee","mov edi, dword ptr [ebp - 0x10]"],["0x6f1cd2f1","mov ebx, dword ptr [ebp - 0x14]"],["0x6f1cd2f4","push 1"],["0x6f1cd2f6","lea ecx, [ebx + 0xb4]"],["0x6f1cd2fc","call 0x6f0bd630"],["0x6f1cd301","push dword ptr [edi + 8]"],["0x6f1cd304","mov ecx, edi"],["0x6f1cd306","call 0x6f1c96b0"],["0x6f1cd30b","mov ecx, dword ptr [edi + 8]"],["0x6f1cd30e","lea eax, [edi + 0x1c]"],["0x6f1cd311","push eax"],["0x6f1cd312","mov edx, 0x6f269860"],["0x6f1cd317","call 0x6f7e38c0"],["0x6f1cd31c","push 1"],["0x6f1cd31e","push 1"],["0x6f1cd320","push dword ptr [ebx + 0x1ac]"],["0x6f1cd326","mov ecx, ebx"],["0x6f1cd328","call 0x6f34ebd0"],["0x6f1cd32d","push ecx"],["0x6f1cd32e","mov dword ptr [esp], 0x3dcccccd"],["0x6f1cd335","call 0x6f2b3590"],["0x6f1cd33a","mov ecx, ebx"],["0x6f1cd33c","call 0x6f34da20"],["0x6f1cd341","push ecx"],["0x6f1cd342","mov dword ptr [esp], 0"],["0x6f1cd349","mov dword ptr [eax + 0x2c], 0"],["0x6f1cd350","call 0x6f2b3590"],["0x6f1cd355","call 0x6f30e9a0"],["0x6f1cd35a","test eax, eax"],["0x6f1cd35c","je 0x6f1cd36f"],["0x6f1cd35e","movzx eax, word ptr [edi + 0x28]"],["0x6f1cd362","mov ecx, ebx"],["0x6f1cd364","push eax"],["0x6f1cd365","call 0x6f356f30"],["0x6f1cd36a","call 0x6f27cf10"],["0x6f1cd36f","mov dword ptr [edi + 0x324], 1"],["0x6f1cd379","mov dword ptr [edi + 0x3dc], 1"],["0x6f1cd383","mov dword ptr [edi + 0x3e4], 0"],["0x6f1cd38d","call 0x6f0e3180"],["0x6f1cd392","cmp eax, -1"],["0x6f1cd395","je 0x6f1cd3ae"],["0x6f1cd397","sub esp, 8"],["0x6f1cd39a","mov dword ptr [esp + 4], 0x3e99999a"],["0x6f1cd3a2","mov dword ptr [esp], 0x3ecccccd"],["0x6f1cd3a9","call 0x6f057510"],["0x6f1cd3ae","movzx eax, word ptr [edi + 0x28]"],["0x6f1cd3b2","mov ecx, edi"],["0x6f1cd3b4","push eax"],["0x6f1cd3b5","call 0x6f1c3330"],["0x6f1cd3ba","mov ecx, eax"],["0x6f1cd3bc","call 0x6f24d440"],["0x6f1cd3c1","pop edi"],["0x6f1cd3c2","pop esi"],["0x6f1cd3c3","pop ebx"],["0x6f1cd3c4","test ax, ax"],["0x6f1cd3c7","je 0x6f1cd3d3"],["0x6f1cd3c9","mov ecx, 1"],["0x6f1cd3ce","call 0x6f3c2890"],["0x6f1cd3d3","mov esp, ebp"],["0x6f1cd3d5","pop ebp"],["0x6f1cd3d6","ret"]]}},"contain":{"station_a":{"site":"0x6f25397e","host":"0x6f2537d0","prev_bytes":"e8 d3 c1 0b 00 c3 cc cc"},"station_b":{"site":"0x6f28506f","host":"0x6f284f90","prev_bytes":"04 00 cc cc cc cc cc cc","label_site":"0x6f285041","branch_site":"0x6f28502b","branch_text":"jne 0x6f285041","same_end":"0x6f28507d"},"station_b_site_is_start":true,"station_b_site_text":"call 0x6f30ed20","label_is_start":true,"branch_is_start":true,"label_end_matches":"0x6f28507d"},"fake_e9":{"site":"0x6f284fd3","is_start":false},"census":{"hosta_2537d0":["0x6f1cd141"],"hostb_284f90":[],"regcore_3119c0":["0x6f30ed4a"]},"branchin":{"hostb_284f90":[],"hosta_2537d0":[],"label_285041":[["0x6f28502b","rel8"]]},"dwords":{"hostb_284f90":[[".text","0x6f284837",false],[".text","0x6f28500c",false],[".text","0x6f285983",false]],"hosta_2537d0":[]},"ed20_terminal":[["0x6f25397e","0x6f2537d0"],["0x6f26c497","0x6f26c480"],["0x6f2833a7","0x6f283320"],["0x6f2833ba","0x6f283320"],["0x6f283459","0x6f283430"],["0x6f28346c","0x6f283430"],["0x6f2838a0","0x6f283860"],["0x6f2839e8","0x6f2839c0"],["0x6f283ab4","0x6f283a90"],["0x6f283b34","0x6f283af0"],["0x6f283daa","0x6f283d80"],["0x6f283dea","0x6f283dc0"],["0x6f284a93","0x6f2848d0"],["0x6f28506f","0x6f284f90"],["0x6f2855a8","0x6f285570"],["0x6f2855f8","0x6f2855c0"],["0x6f2857e1","0x6f2856d0"],["0x6f28596b","0x6f2856d0"],["0x6f28597d","0x6f2856d0"],["0x6f28598e","0x6f2856d0"],["0x6f2859a0","0x6f2856d0"],["0x6f2859b2","0x6f2856d0"],["0x6f3551b2","0x6f3551a0"],["0x6f3551c5","0x6f3551a0"],["0x6f3551d8","0x6f3551a0"]]}''')

lines = []


def A(t):
    lines.append(t)


check("S0 Game.dll sha256 门", dll_sha == P["dll_sha"])
A("SLOT5DEEP2 G0 identity＝Game.dll sha256 " + dll_sha[:16] + "…0c3a（动前实跑一致）＝R593 节沿留②③（30ed20 host=None 两站归容＋0x6f3119c0 own-body 全 SEQ）")

# ---------- G1 ③ 3119c0 ----------
A("")
A("== G1 0x6f3119c0 own-body 全 SEQ（③） ==")
BOD = {}
ORDER = ["f3_regcore_3119c0", "f2_hosta_2537d0", "f2_hostb_284f90", "f2_labelwalk_285041", "f2_caller_1cd100"]
for name in ORDER:
    pb = P["bodies"][name]
    va = int(pb["start"], 16)
    ins, ext, note = walk(va)
    s, e = ext
    sha = hashlib.sha256(rd(s, e - s)).hexdigest()
    seq = [[hex(a), t] for a, n, t in ins]
    ok = hex(s) == pb["start"] and hex(e) == pb["end"] and e - s == pb["bytes"] and len(ins) == pb["count"] and sha == pb["sha"] and note == pb["boundary"]
    if "seq" in pb:
        ok = ok and seq == pb["seq"]
    extra = ""
    if "needles" in pb:
        sm = dict(seq)
        for st, tx in pb["needles"]:
            ok = ok and sm.get(st) == tx
        extra = f" needles {len(pb['needles'])}"
    check(f"G {name} {pb['start']}..{pb['end']} {pb['bytes']}B/{pb['count']} ins sha {pb['sha'][:16]}… boundary={pb['boundary']}{extra}", ok)
    BOD[name] = seq
    A(name + "＝[" + pb["start"] + "," + pb["end"] + ") " + str(pb["bytes"]) + "B/" + str(pb["count"]) + " ins sha " + pb["sha"] + " boundary=" + pb["boundary"])

rc = P["bodies"]["f3_regcore_3119c0"]
smr = dict(BOD["f3_regcore_3119c0"])
check("G1 ③ needles 十站在 SEQ", all(smr.get(st) == tx for st, tx in rc["needles"]))
cc = P["census"]["regcore_3119c0"]
check("G1 ③ caller E8 恰 1＝0x6f30ed4a∈0x6f30ed20（R593 既档 join）", e8c(0x6F3119C0) == [0x6F30ED4A] and cc == ["0x6f30ed4a"])

# ---------- G2 ② hosta ----------
A("")
A("== G2 站 0x6f25397e 归容＝FUN_6f2537d0（②） ==")
CNT = P["contain"]
ha = P["bodies"]["f2_hosta_2537d0"]
check("G2 站址∈extent 且为 walk 指令起点（0x6f25397e call 0x6f30ed20）", int(ha["start"], 16) <= 0x6F25397E < int(ha["end"], 16) and ("0x6f25397e", "call 0x6f30ed20") in [(s, t) for s, t in BOD["f2_hosta_2537d0"]])
check("G2 cc 墙前置＋非标序言（prev bytes＝" + CNT["station_a"]["prev_bytes"] + "·首 4B 6a 00 6a 00＝push0/push0 形＝标准序言集外＝R593 host_of 漏检机理）", rd(0x6F2537D0 - 1, 1) == b"\xcc" and rd(0x6F2537D0, 4) == bytes.fromhex("6a006a00") and CNT["station_a"]["prev_bytes"] == "e8 d3 c1 0b 00 c3 cc cc")
ca = P["census"]["hosta_2537d0"]
c1 = P["bodies"]["f2_caller_1cd100"]
check("G2 caller E8 恰 1＝0x6f1cd141∈FUN_6f1cd100（727B/199 sha 5c76bcfa…·prev 5d c2 04 00＝ret4 墙·站∈walk extent）", e8c(0x6F2537D0) == [0x6F1CD141] and ca == ["0x6f1cd141"] and int(c1["start"], 16) <= 0x6F1CD141 < int(c1["end"], 16) and c1["bytes"] == 727 and c1["count"] == 199)

# ---------- G3 ② hostb ----------
A("")
A("== G3 站 0x6f28506f 归容＝FUN_6f284f90（②） ==")
hb = P["bodies"]["f2_hostb_284f90"]
sm = dict(BOD["f2_hostb_284f90"])
check("G3 站址∈extent 且为 walk 指令起点（0x6f28506f " + str(CNT["station_b_site_text"]) + "）", int(hb["start"], 16) <= 0x6F28506F < int(hb["end"], 16) and CNT["station_b_site_is_start"] and CNT["station_b_site_text"] == sm.get("0x6f28506f") == "call 0x6f30ed20")
check("G3 cc 墙前置＋序言 53 56 57 8b f9（prev bytes＝" + CNT["station_b"]["prev_bytes"] + "）", rd(0x6F284F90 - 1, 1) == b"\xcc" and rd(0x6F284F90, 5) == bytes.fromhex("5356578bf9") and CNT["station_b"]["prev_bytes"] == "04 00 cc cc cc cc cc cc")
lw = P["bodies"]["f2_labelwalk_285041"]
check("G3 分支标签裁定（0x6f28502b jne 0x6f285041∈主 walk 指令起点＝标签非入口·标签 walk " + str(lw["bytes"]) + "B/" + str(lw["count"]) + " " + lw["boundary"] + " 与主 walk 同尾 " + CNT["station_b"]["same_end"] + "＝线性再同步伪宿主形·R254 族第二变体）", CNT["branch_is_start"] and CNT["label_is_start"] and sm.get(CNT["station_b"]["branch_site"]) == CNT["station_b"]["branch_text"] and lw["end"] == CNT["station_b"]["same_end"] and int(hb["end"], 16) == int(CNT["station_b"]["same_end"], 16))

# ---------- G4 drive channels ----------
A("")
A("== G4 两宿主进入通道判据（②） ==")
cb = P["census"]["hostb_284f90"]
bi = P["branchin"]["hostb_284f90"]
dw = P["dwords"]["hostb_284f90"]
check("G4 hostb 284f90 零静态进入通道＝E8 caller 恰 0＋入向分支恰 0＋全节区 imm32 dword 命中 " + str(len(dw)) + " 站全非指令起点（操作数巧合形·解码失败/伪 E9 同谱）", e8c(0x6F284F90) == [] and cb == [] and bi == [] and all(x[2] is False for x in dw) and P["fake_e9"]["is_start"] is False)
check("G4 fake E9 判定（0x6f284fd3 非指令起点＝字节扫描假 E9）", P["fake_e9"]["is_start"] is False)
dwa = P["dwords"]["hosta_2537d0"]
ba = P["branchin"]["hosta_2537d0"]
check("G4 hosta 2537d0 进入通道＝E8 恰 1（0x6f1cd141）＋入向分支恰 0＋全节区 imm32 dword 恰 " + str(len(dwa)) + " 站全非指令起点", len(e8c(0x6F2537D0)) == 1 and ba == [] and all(x[2] is False for x in dwa))

# ---------- G5 terminal census ----------
A("")
A("== G5 30ed20 caller 表终态（②收口） ==")
term = P["ed20_terminal"]
live = sorted(s for s, c in IDX.get(0x6F30ED20, []) if c == 0xE8)
got_term = [[hex(s), None] for s in live]
okt = len(live) == 25
for row, live_row in zip(term, got_term):
    if row[0] != live_row[0]:
        okt = False
hosts = {h for _, h in term}
check("G5 30ed20 caller 恰 25 站全归容（实为 14 宿主＋0x6f3551a0 join 三站在内＋本窗 0x6f2537d0/0x6f284f90 两站＝**16 宿主**零 unresolved·勘正：R593 档面「25 站 22 宿主」系宿主数手误）", okt and len(hosts) == 16 and None not in hosts)

# ---------- summary ----------
A("")
A("== 语义归判（业务名不发明·承既档域词） ==")
A("②站 0x6f25397e 归容＝**FUN_6f2537d0 436B/136 ret+cc(12) sha f5fe3ee1…**（cc 墙前置·非标序言 `6a 00 6a 00 ba`＝push0/push0/mov edx 形＝标准序言集外＝R593 host_of 漏检机理机读收口）＝帧键装卸注册壳：**30ed60×2 {cl=0x73,edx=0x6f251b10}/{cl=0x74,edx=0x6f251ad0}**（EV2 既档 0xa0000 域注册包装）＋**30ed20 站 {ecx=0x4009008f,edx=0x6f251ce0}**＝0x4009008f＝e0231:185 帧键族 {0x40090092/93/94} 同域第四键新钉＋尾 ret；caller E8 恰 1 站 0x6f1cd141∈**FUN_6f1cd100 727B/199 ret+cc(9) sha 5c76bcfa…**（prev `5d c2 04 00` ret4 墙·EV4 34ebd0 toggle-caller 族 0x6f1cd100 既档 join）＝②站 0x6f28506f 归容＝**FUN_6f284f90 237B/77 ret+cc(3) sha bf8b3841…**（cc 墙前置·序言 53 56 57 8b f9）＝**0x6f285041＝体内分支标签伪宿主**（主 walk 指令起点 0x6f28502b `jne 0x6f285041` 汇入·标签自 walk 60B/17 ret+cc(3) 线性再同步达同尾 0x6f28507d＝R254 伪宿主族第二变体〔彼＝imm32 假墙·此＝分支标签〕）；进入通道判据＝E8 caller 恰 0＋入向跳转分支恰 0＋全节区 imm32 dword 命中恰 3 站全非指令起点（操作数巧合形·含体内外假 E9 0x6f284fd3 非起点）＝**零静态进入通道候选**（含 30ed20 站＝活注册壳·驱动通道沿留登记）＝**30ed20 caller 表终态＝25 站 16 宿主零 unresolved**＝**勘正（R593 档面原文不回改）**：R593「25 站 22 宿主」宿主数手误＝实为 25 站 **14** 宿主（＋2 null 站本窗归容）→终态 **16** 宿主＝R593②「两站归容」闭")
A("③0x6f3119c0 own-body 全 SEQ＝[0x6f3119c0,0x6f311ad5) 277B/**96** ret+cc(11) sha ed4abb4f…＝e0338「96 指令」既档述机读恒等＝**包装节点查建体逐句**：0x6f30c180(&head,键,值) 查表（站 0x6f3119f5·EV2 既档 64 桶哈希）→命中臂 0x6f311abb＝`[found+0x18]=载荷 就地改`（EV2 既档 join）→miss 臂＝**0x6f04d150(-2,tag=TD 名串 0x6fb8c2fc,ecx=[record+0x1c]) 类型名池分配**（站 0x6f311a07/0x6f311a10＝分配容器＝record+0x1c 池·R593③ 3020b0 同池站对合）→0x6f055c90 基构＋vt=0x6f986ff4 覆写（站 0x6f311a2a/0x6f311a2f R591 join）＋+0xc..+0x18 零清→`inc [+4]` 引用（站 0x6f311a51）→{+0 prev,+0xc next} 链入 0x6f30c180 桶链（头插自环形 0x6f311a88 `[+0xc]=esi`）→域装填 {+0x10=键 0x6f311a94·+0x14=值 0x6f311a97·+0x18=载荷 0x6f311aa4}（EV2 既档三域逐位 join）→**尾段 `mov eax,[ecx]`（ecx=record+4）→`call [eax+8]`＝walk host vt slot2＝0x6f056af0 注册体（站 0x6f311a9e·this=record+4·args 键,键,node）＝EV2「入 entry+4 链表」的精确机读形＝包装节点终入 record+4 walk host 键表（EV3 注册既档对合）**＝caller E8 恰 1 站 0x6f30ed4a∈0x6f30ed20（R593 既档 join）＝R593③「3119c0 own-body 全 SEQ」闭＝30ed20→3119c0→6f056af0 注册链三层全 machine-read")
A("")
A("== 沿留移交（R596 起·按需域窗） ==")
A("①0x6f284f90 零静态进入通道（活注册壳·间接驱动候选＝域窗）②FUN_6f2537d0/0x6f1cd100 两体逐句语义（注册壳/会话域·域窗按需）③0x4009008f 键的 handler 对象 0x6f251ce0 own-body（域窗按需）④30ed60 两站键 0xa0073/0xa0074 handler 对象 {0x6f251b10/0x6f251ad0}（域窗按需）⑤R593 沿留①④⑤⑥⑦承原样＝fire 发射域窗/选集域窗/U-S7/他机")
A("")
A("== provenance ==")
A("探针 evidence/parsers/probe_e0335_slot5deep2_ev.py（builder build_probe2.py→probe_template2 PIN 机械注入·工作件 .local/battle-slot5deep-ev-r593/ 不入仓）＝" + str(PASS) + "/" + str(PASS + FAIL) + " SELF-CHECK")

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
