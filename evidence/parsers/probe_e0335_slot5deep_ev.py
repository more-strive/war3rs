# -*- coding: utf-8 -*-
"""BATTLE-SLOT5DEEP-EV 探针：R591 沿留③④⑤＝观察者挂接站 record+4/+0x10 写站与四体上溯（会话构造族）＋CUnitSet 全布局读站域＋302460/30c410 表项驱动通道判零（battle 台账 R593）。
PIN 由 builder 自 Game.dll 机械读数注入（.local/battle-slot5deep-ev-r593/ 不入仓）；运行时全量重算对拍。
零桥 capstone＋PE 直读；零执行零注入；只读盘面文件。
用法：python -I probe_e0335_slot5deep_ev.py [--write|--check]
"""
import hashlib
import json
import re
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")
ROOT = "D:/code/GameCode/war3rs"
DLL = ROOT + "/testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = ROOT + "/evidence/summaries/e0335-slot5deep-ev.txt"
SUMMARY_TAG = "SLOT5DEEP"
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
PROLOGUES = (b"\x55\x8b\xec", b"\x56\x8b\xf1", b"\x53\x8b\xd9", b"\x56\x8b\xf2", b"\x8b\x4c\x24", b"\x6a\xff\x68")


def v2o(va):
    for nm, sva, v, raw, rs in secs:
        if sva <= va < sva + min(v, rs):
            return raw + (va - sva)
    raise SystemExit(f"VA {va:#x} not mapped")


def rd(va, n):
    o = v2o(va)
    return data[o : o + n]


def starts_prologue(b):
    return any(b.startswith(p) for p in PROLOGUES)


def is_termin_before(k):
    if k < 1:
        return False
    if data[k - 1] == 0xCC or data[k - 1] == 0xC3:
        return True
    if k >= 3 and data[k - 3] == 0xC2:
        return True
    if data[k - 1] == 0xE9 or (k >= 2 and data[k - 2] == 0xEB):
        return True
    return False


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
            if starts_prologue(nxt):
                note = "prologue"
                break
            j = cur
            seam = False
            for _ in range(24):
                if starts_prologue(data[j : j + 12]):
                    seam = True
                    break
                if data[j] == 0xCC:
                    break
                j += 1
            if seam:
                note = "seamless"
                break
    return ins, (va, va + (cur - off0)), note


def host_of(site):
    k = v2o(site)
    if k is None:
        return None
    t0 = v2o(tva)
    back = 0
    while k > t0 and back < 0x20000:
        if is_termin_before(k) and starts_prologue(data[k : k + 12]):
            cand = tva + (k - t0)
            ins, ext, _ = walk(cand)
            if ext[0] <= site < ext[1]:
                return {"host": cand, "extent": ext, "bytes": ext[1] - ext[0]}
        k -= 1
        back += 1
    return None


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


def e9c(t):
    return sorted(s for s, c in IDX.get(t, []) if c == 0xE9)


def caller_list(t, fixup=None):
    out = []
    for s in e8c(t):
        h = host_of(s)
        host = h["host"] if h else None
        if host is None and fixup and s in fixup:
            ins, ext, _ = walk(fixup[s])
            if ext[0] <= s < ext[1]:
                host = fixup[s]
        out.append([hex(s), hex(host) if host else None, h["bytes"] if h else None])
    return out


DW_RX = re.compile(r"\[(?!ebp|esp|bp|sp)(?:e?)?[a-z]{1,3}(?: \+ (0x[0-9a-f]+|\d))?\]")


def field_catalog(seq, maxdisp=0x10):
    out = []
    for site, text in seq:
        if "fs:" in text:
            continue
        m = DW_RX.search(text)
        if not m:
            continue
        d = m.group(1)
        disp = 0 if d is None else (int(d, 16) if d.startswith("0x") else int(d))
        if disp <= maxdisp:
            out.append([site, text])
    return out


P = json.loads(r'''{"dll_sha":"e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a","bodies":{"f3_ctor_3020b0":{"start":"0x6f3020b0","end":"0x6f302144","bytes":148,"count":49,"sha":"9c4395a0f9889d300bb727b46c185de60cd979291fd81bc2e233b58b92a4cd6d","boundary":"ret+cc(12)","seq":[["0x6f3020b0","push ebp"],["0x6f3020b1","mov ebp, esp"],["0x6f3020b3","push -1"],["0x6f3020b5","push 0x6f8d6871"],["0x6f3020ba","mov eax, dword ptr fs:[0]"],["0x6f3020c0","push eax"],["0x6f3020c1","push ecx"],["0x6f3020c2","push ebx"],["0x6f3020c3","push esi"],["0x6f3020c4","push edi"],["0x6f3020c5","mov eax, dword ptr [0x6fb6a774]"],["0x6f3020ca","xor eax, ebp"],["0x6f3020cc","push eax"],["0x6f3020cd","lea eax, [ebp - 0xc]"],["0x6f3020d0","mov dword ptr fs:[0], eax"],["0x6f3020d6","mov ebx, ecx"],["0x6f3020d8","mov dword ptr [ebp - 0x10], ebx"],["0x6f3020db","lea ecx, [ebx + 4]"],["0x6f3020de","mov dword ptr [ebx], 0x6f987010"],["0x6f3020e4","call 0x6f055c90"],["0x6f3020e9","lea ecx, [ebx + 0x10]"],["0x6f3020ec","mov dword ptr [ebp - 4], 0"],["0x6f3020f3","call 0x6f055c90"],["0x6f3020f8","push 8"],["0x6f3020fa","lea ecx, [ebx + 0x1c]"],["0x6f3020fd","mov byte ptr [ebp - 4], 1"],["0x6f302101","push 0x1c"],["0x6f302103","call 0x6f04d0a0"],["0x6f302108","push 0x6f303050"],["0x6f30210d","push 0x6f2ff7c0"],["0x6f302112","push 0x40"],["0x6f302114","push 4"],["0x6f302116","lea eax, [ebx + 0x34]"],["0x6f302119","mov byte ptr [ebp - 4], 2"],["0x6f30211d","push eax"],["0x6f30211e","mov dword ptr [ebx + 0x30], 0x40"],["0x6f302125","call 0x6f771ab4"],["0x6f30212a","inc dword ptr [ebx + 8]"],["0x6f30212d","mov eax, ebx"],["0x6f30212f","inc dword ptr [ebx + 0x14]"],["0x6f302132","mov ecx, dword ptr [ebp - 0xc]"],["0x6f302135","mov dword ptr fs:[0], ecx"],["0x6f30213c","pop ecx"],["0x6f30213d","pop edi"],["0x6f30213e","pop esi"],["0x6f30213f","pop ebx"],["0x6f302140","mov esp, ebp"],["0x6f302142","pop ebp"],["0x6f302143","ret"]]},"f3_elemctor_302160":{"start":"0x6f302160","end":"0x6f30227a","bytes":282,"count":57,"sha":"10854c91216872879d5b74362888a39fc6227d72626ea289e8f6aa42ecb266fc","boundary":"ret+cc(6)","seq":[["0x6f302160","push ebp"],["0x6f302161","mov ebp, esp"],["0x6f302163","push -1"],["0x6f302165","push 0x6f8d68c2"],["0x6f30216a","mov eax, dword ptr fs:[0]"],["0x6f302170","push eax"],["0x6f302171","push ecx"],["0x6f302172","push esi"],["0x6f302173","push edi"],["0x6f302174","mov eax, dword ptr [0x6fb6a774]"],["0x6f302179","xor eax, ebp"],["0x6f30217b","push eax"],["0x6f30217c","lea eax, [ebp - 0xc]"],["0x6f30217f","mov dword ptr fs:[0], eax"],["0x6f302185","mov edi, ecx"],["0x6f302187","mov dword ptr [ebp - 0x10], edi"],["0x6f30218a","call 0x6f3020b0"],["0x6f30218f","mov byte ptr [edi + 0x134], 0"],["0x6f302196","lea esi, [edi + 0x288]"],["0x6f30219c","mov byte ptr [edi + 0x154], 0"],["0x6f3021a3","xor eax, eax"],["0x6f3021a5","mov byte ptr [edi + 0x164], 0"],["0x6f3021ac","mov ecx, esi"],["0x6f3021ae","mov word ptr [edi + 0x1ec], ax"],["0x6f3021b5","mov dword ptr [ebp - 4], 0"],["0x6f3021bc","mov dword ptr [edi + 0x270], eax"],["0x6f3021c2","mov dword ptr [edi + 0x274], eax"],["0x6f3021c8","mov dword ptr [edi + 0x278], 1"],["0x6f3021d2","call 0x6f2ff6a0"],["0x6f3021d7","mov dword ptr [esi + 0x28], 0"],["0x6f3021de","mov dword ptr [esi + 0x2c], 0"],["0x6f3021e5","mov dword ptr [esi + 0x30], 0"],["0x6f3021ec","mov dword ptr [esi + 0x34], 0"],["0x6f3021f3","mov dword ptr [esi + 0x38], 0"],["0x6f3021fa","mov dword ptr [esi + 0x3c], 0"],["0x6f302201","mov dword ptr [esi + 0x40], 0"],["0x6f302208","mov dword ptr [esi + 0x44], 0"],["0x6f30220f","mov dword ptr [esi + 0x48], 0"],["0x6f302216","mov dword ptr [edi + 0x2e0], 0"],["0x6f302220","mov dword ptr [edi + 0x2e4], 0"],["0x6f30222a","mov dword ptr [edi + 0x2e8], 0"],["0x6f302234","mov dword ptr [edi + 0x2f4], 0"],["0x6f30223e","mov dword ptr [edi + 0x2f8], 0"],["0x6f302248","mov dword ptr [edi + 0x2fc], 0"],["0x6f302252","mov dword ptr [edi + 0x300], 0"],["0x6f30225c","mov ecx, edi"],["0x6f30225e","mov byte ptr [ebp - 4], 3"],["0x6f302262","call 0x6f311d30"],["0x6f302267","mov eax, edi"],["0x6f302269","mov ecx, dword ptr [ebp - 0xc]"],["0x6f30226c","mov dword ptr fs:[0], ecx"],["0x6f302273","pop ecx"],["0x6f302274","pop edi"],["0x6f302275","pop esi"],["0x6f302276","mov esp, ebp"],["0x6f302278","pop ebp"],["0x6f302279","ret"]]},"f3_elemdtor_303fb0":{"start":"0x6f303fb0","end":"0x6f304044","bytes":148,"count":46,"sha":"ca1cb7c42851d252264baaf5bb10ef571c25b180031816190b383f751d66b81c","boundary":"ret+cc(12)","seq":[["0x6f303fb0","push ebp"],["0x6f303fb1","mov ebp, esp"],["0x6f303fb3","push -1"],["0x6f303fb5","push 0x6f8d6b02"],["0x6f303fba","mov eax, dword ptr fs:[0]"],["0x6f303fc0","push eax"],["0x6f303fc1","push ecx"],["0x6f303fc2","push esi"],["0x6f303fc3","mov eax, dword ptr [0x6fb6a774]"],["0x6f303fc8","xor eax, ebp"],["0x6f303fca","push eax"],["0x6f303fcb","lea eax, [ebp - 0xc]"],["0x6f303fce","mov dword ptr fs:[0], eax"],["0x6f303fd4","mov esi, ecx"],["0x6f303fd6","mov dword ptr [ebp - 0x10], esi"],["0x6f303fd9","mov dword ptr [ebp - 4], 3"],["0x6f303fe0","call 0x6f311d30"],["0x6f303fe5","mov eax, dword ptr [esi + 0x2fc]"],["0x6f303feb","test eax, eax"],["0x6f303fed","je 0x6f303ffe"],["0x6f303fef","push 0"],["0x6f303ff1","push -2"],["0x6f303ff3","push 0x6fb8c38c"],["0x6f303ff8","push eax"],["0x6f303ff9","call 0x6f1205ce"],["0x6f303ffe","mov eax, dword ptr [esi + 0x2e8]"],["0x6f304004","test eax, eax"],["0x6f304006","je 0x6f304017"],["0x6f304008","push 0"],["0x6f30400a","push -2"],["0x6f30400c","push 0x6fb8a938"],["0x6f304011","push eax"],["0x6f304012","call 0x6f1205ce"],["0x6f304017","lea ecx, [esi + 0x288]"],["0x6f30401d","mov byte ptr [ebp - 4], 0"],["0x6f304021","call 0x6f304060"],["0x6f304026","mov ecx, esi"],["0x6f304028","mov dword ptr [ebp - 4], 0xffffffff"],["0x6f30402f","call 0x6f303ea0"],["0x6f304034","mov ecx, dword ptr [ebp - 0xc]"],["0x6f304037","mov dword ptr fs:[0], ecx"],["0x6f30403e","pop ecx"],["0x6f30403f","pop esi"],["0x6f304040","mov esp, ebp"],["0x6f304042","pop ebp"],["0x6f304043","ret"]]},"f3_fire_30ada0":{"start":"0x6f30ada0","end":"0x6f30addd","bytes":61,"count":25,"sha":"3939e89e5783518191f4629576fbfbe46caefa1d7456386698c35984d9f0428a","boundary":"ret+cc(3)","seq":[["0x6f30ada0","push ebp"],["0x6f30ada1","mov ebp, esp"],["0x6f30ada3","push ebx"],["0x6f30ada4","push edi"],["0x6f30ada5","push dword ptr [ebp + 8]"],["0x6f30ada8","mov edi, ecx"],["0x6f30adaa","xor ebx, ebx"],["0x6f30adac","mov eax, dword ptr [edi + 4]"],["0x6f30adaf","lea ecx, [edi + 4]"],["0x6f30adb2","call dword ptr [eax + 0x10]"],["0x6f30adb5","mov edx, dword ptr [edi + 0x10]"],["0x6f30adb8","test eax, eax"],["0x6f30adba","push dword ptr [ebp + 8]"],["0x6f30adbd","mov ecx, 1"],["0x6f30adc2","cmovne ebx, ecx"],["0x6f30adc5","lea ecx, [edi + 0x10]"],["0x6f30adc8","call dword ptr [edx + 0x10]"],["0x6f30adcb","test eax, eax"],["0x6f30adcd","mov eax, 1"],["0x6f30add2","pop edi"],["0x6f30add3","cmovne ebx, eax"],["0x6f30add6","mov eax, ebx"],["0x6f30add8","pop ebx"],["0x6f30add9","pop ebp"],["0x6f30adda","ret 4"]]},"f3_boottail_30e540":{"start":"0x6f30e540","end":"0x6f30e605","bytes":197,"count":58,"sha":"34038b3067ddbc6aeaa571429f670c78edaf704bf3423ccc62c0c979319fab06","boundary":"ret+cc(11)","seq":[["0x6f30e540","push ebp"],["0x6f30e541","mov ebp, esp"],["0x6f30e543","push ecx"],["0x6f30e544","push esi"],["0x6f30e545","mov edx, 2"],["0x6f30e54a","xor ecx, ecx"],["0x6f30e54c","call 0x6f164890"],["0x6f30e551","call 0x6f30fb20"],["0x6f30e556","push ecx"],["0x6f30e557","mov dword ptr [esp], 0x3f800000"],["0x6f30e55e","mov edx, 0x6f30c8c0"],["0x6f30e563","push 0"],["0x6f30e565","mov ecx, 5"],["0x6f30e56a","call 0x6f057a90"],["0x6f30e56f","push ecx"],["0x6f30e570","mov dword ptr [esp], 0x3f800000"],["0x6f30e577","mov edx, 0x6f30b8c0"],["0x6f30e57c","push 0"],["0x6f30e57e","mov ecx, 0x18"],["0x6f30e583","call 0x6f057a90"],["0x6f30e588","push ecx"],["0x6f30e589","mov dword ptr [esp], 0"],["0x6f30e590","mov edx, 0x6f306fd0"],["0x6f30e595","push 0"],["0x6f30e597","mov ecx, 0x19"],["0x6f30e59c","call 0x6f057a90"],["0x6f30e5a1","mov dword ptr [ebp - 4], 0x656e5553"],["0x6f30e5a8","call 0x6f18ae80"],["0x6f30e5ad","mov esi, eax"],["0x6f30e5af","test esi, esi"],["0x6f30e5b1","je 0x6f30e5e3"],["0x6f30e5b3","push 0"],["0x6f30e5b5","mov edx, 0x6f951c2c"],["0x6f30e5ba","mov ecx, esi"],["0x6f30e5bc","call 0x6f18b1d0"],["0x6f30e5c1","test eax, eax"],["0x6f30e5c3","je 0x6f30e5dc"],["0x6f30e5c5","push 0"],["0x6f30e5c7","lea eax, [ebp - 4]"],["0x6f30e5ca","mov edx, 0x6f987f30"],["0x6f30e5cf","push eax"],["0x6f30e5d0","push 0x6f951c38"],["0x6f30e5d5","mov ecx, esi"],["0x6f30e5d7","call 0x6f18aff0"],["0x6f30e5dc","mov ecx, esi"],["0x6f30e5de","call 0x6f04f1a0"],["0x6f30e5e3","mov ecx, 0xd"],["0x6f30e5e8","call 0x6f04efb0"],["0x6f30e5ed","pop esi"],["0x6f30e5ee","mov eax, dword ptr [eax + 0x10]"],["0x6f30e5f1","mov ecx, dword ptr [eax + 8]"],["0x6f30e5f4","test ecx, ecx"],["0x6f30e5f6","je 0x6f30e601"],["0x6f30e5f8","mov eax, dword ptr [ebp - 4]"],["0x6f30e5fb","mov dword ptr [ecx + 0x22c4], eax"],["0x6f30e601","mov esp, ebp"],["0x6f30e603","pop ebp"],["0x6f30e604","ret"]]},"f3_slot8_30fb20":{"start":"0x6f30fb20","end":"0x6f30fbad","bytes":141,"count":46,"sha":"b122fd8a89253cf817bc9a3fc8ef53660cd8617623eca71fef80c8639befd510","boundary":"ret+cc(3)","seq":[["0x6f30fb20","push ebp"],["0x6f30fb21","mov ebp, esp"],["0x6f30fb23","push -1"],["0x6f30fb25","push 0x6f8d6fb1"],["0x6f30fb2a","mov eax, dword ptr fs:[0]"],["0x6f30fb30","push eax"],["0x6f30fb31","sub esp, 8"],["0x6f30fb34","push esi"],["0x6f30fb35","mov eax, dword ptr [0x6fb6a774]"],["0x6f30fb3a","xor eax, ebp"],["0x6f30fb3c","push eax"],["0x6f30fb3d","lea eax, [ebp - 0xc]"],["0x6f30fb40","mov dword ptr fs:[0], eax"],["0x6f30fb46","mov ecx, 0xd"],["0x6f30fb4b","call 0x6f04efb0"],["0x6f30fb50","push 0"],["0x6f30fb52","push 0x74"],["0x6f30fb54","push 0x6f987f50"],["0x6f30fb59","push 0x23c8"],["0x6f30fb5e","mov esi, eax"],["0x6f30fb60","call 0x6f120628"],["0x6f30fb65","mov dword ptr [ebp - 0x10], eax"],["0x6f30fb68","mov dword ptr [ebp - 0x14], eax"],["0x6f30fb6b","mov dword ptr [ebp - 4], 0"],["0x6f30fb72","test eax, eax"],["0x6f30fb74","je 0x6f30fb93"],["0x6f30fb76","mov ecx, eax"],["0x6f30fb78","call 0x6f3011e0"],["0x6f30fb7d","mov ecx, dword ptr [esi + 0x10]"],["0x6f30fb80","mov dword ptr [ecx + 8], eax"],["0x6f30fb83","mov ecx, dword ptr [ebp - 0xc]"],["0x6f30fb86","mov dword ptr fs:[0], ecx"],["0x6f30fb8d","pop ecx"],["0x6f30fb8e","pop esi"],["0x6f30fb8f","mov esp, ebp"],["0x6f30fb91","pop ebp"],["0x6f30fb92","ret"],["0x6f30fb93","mov eax, dword ptr [esi + 0x10]"],["0x6f30fb96","mov dword ptr [eax + 8], 0"],["0x6f30fb9d","mov ecx, dword ptr [ebp - 0xc]"],["0x6f30fba0","mov dword ptr fs:[0], ecx"],["0x6f30fba7","pop ecx"],["0x6f30fba8","pop esi"],["0x6f30fba9","mov esp, ebp"],["0x6f30fbab","pop ebp"],["0x6f30fbac","ret"]]},"f3_lazy_2ff190":{"start":"0x6f2ff190","end":"0x6f2ff211","bytes":129,"count":44,"sha":"813c7cb8b16b996cbf39139587f73ed49a79e092e47fa22092283415a80cccaa","boundary":"ret+cc(12)","seq":[["0x6f2ff190","push ebp"],["0x6f2ff191","mov ebp, esp"],["0x6f2ff193","push -1"],["0x6f2ff195","push 0x6f8d6761"],["0x6f2ff19a","mov eax, dword ptr fs:[0]"],["0x6f2ff1a0","push eax"],["0x6f2ff1a1","sub esp, 8"],["0x6f2ff1a4","push esi"],["0x6f2ff1a5","push edi"],["0x6f2ff1a6","mov eax, dword ptr [0x6fb6a774]"],["0x6f2ff1ab","xor eax, ebp"],["0x6f2ff1ad","push eax"],["0x6f2ff1ae","lea eax, [ebp - 0xc]"],["0x6f2ff1b1","mov dword ptr fs:[0], eax"],["0x6f2ff1b7","mov edi, ecx"],["0x6f2ff1b9","mov ecx, 0xd"],["0x6f2ff1be","call 0x6f04efb0"],["0x6f2ff1c3","push 0"],["0x6f2ff1c5","push 0x74"],["0x6f2ff1c7","push 0x6f987f50"],["0x6f2ff1cc","push 0x23c8"],["0x6f2ff1d1","mov esi, eax"],["0x6f2ff1d3","call 0x6f120628"],["0x6f2ff1d8","mov dword ptr [ebp - 0x10], eax"],["0x6f2ff1db","mov dword ptr [ebp - 0x14], eax"],["0x6f2ff1de","mov dword ptr [ebp - 4], 0"],["0x6f2ff1e5","test eax, eax"],["0x6f2ff1e7","je 0x6f2ff1f2"],["0x6f2ff1e9","mov ecx, eax"],["0x6f2ff1eb","call 0x6f3011e0"],["0x6f2ff1f0","jmp 0x6f2ff1f4"],["0x6f2ff1f2","xor eax, eax"],["0x6f2ff1f4","mov ecx, dword ptr [esi + 0x10]"],["0x6f2ff1f7","mov dword ptr [ecx + edi*4], eax"],["0x6f2ff1fa","mov eax, dword ptr [esi + 0x10]"],["0x6f2ff1fd","mov eax, dword ptr [eax + edi*4]"],["0x6f2ff200","mov ecx, dword ptr [ebp - 0xc]"],["0x6f2ff203","mov dword ptr fs:[0], ecx"],["0x6f2ff20a","pop ecx"],["0x6f2ff20b","pop edi"],["0x6f2ff20c","pop esi"],["0x6f2ff20d","mov esp, ebp"],["0x6f2ff20f","pop ebp"],["0x6f2ff210","ret"]]},"f3_xctor_301c60":{"start":"0x6f301c60","end":"0x6f301c97","bytes":55,"count":18,"sha":"f034c361ee165f8d89430613ad9614f597e9dace4dd9452db7c8e34f94a2b7fe","boundary":"ret+cc(9)","seq":[["0x6f301c60","push esi"],["0x6f301c61","mov esi, ecx"],["0x6f301c63","lea eax, [esi + 4]"],["0x6f301c66","mov dword ptr [eax], 0"],["0x6f301c6c","mov dword ptr [eax + 4], 0"],["0x6f301c73","mov dword ptr [eax], eax"],["0x6f301c75","not eax"],["0x6f301c77","push 0x7f8"],["0x6f301c7c","mov dword ptr [esi + 8], eax"],["0x6f301c7f","lea eax, [esi + 0xc]"],["0x6f301c82","push 0"],["0x6f301c84","push eax"],["0x6f301c85","mov dword ptr [esi], 0"],["0x6f301c8b","call 0x6f7716ba"],["0x6f301c90","add esp, 0xc"],["0x6f301c93","mov eax, esi"],["0x6f301c95","pop esi"],["0x6f301c96","ret"]]},"f3_cnetdata_3011e0":{"start":"0x6f3011e0","end":"0x6f30153f","bytes":863,"count":140,"sha":"b916e5d0da9f29f2eb194e51f7e4c4383feac6b237ad3c5783fae853ff348d6d","boundary":"ret+cc(1)","seq":[["0x6f3011e0","push ebp"],["0x6f3011e1","mov ebp, esp"],["0x6f3011e3","push -1"],["0x6f3011e5","push 0x6f8d682b"],["0x6f3011ea","mov eax, dword ptr fs:[0]"],["0x6f3011f0","push eax"],["0x6f3011f1","push ecx"],["0x6f3011f2","push esi"],["0x6f3011f3","push edi"],["0x6f3011f4","mov eax, dword ptr [0x6fb6a774]"],["0x6f3011f9","xor eax, ebp"],["0x6f3011fb","push eax"],["0x6f3011fc","lea eax, [ebp - 0xc]"],["0x6f3011ff","mov dword ptr fs:[0], eax"],["0x6f301205","mov edi, ecx"],["0x6f301207","mov dword ptr [ebp - 0x10], edi"],["0x6f30120a","push 0x6f303fb0"],["0x6f30120f","push 0x6f302160"],["0x6f301214","push 2"],["0x6f301216","push 0x304"],["0x6f30121b","lea eax, [edi + 8]"],["0x6f30121e","mov dword ptr [edi], 0x6f987044"],["0x6f301224","push eax"],["0x6f301225","mov dword ptr [edi + 4], 2"],["0x6f30122c","call 0x6f771ab4"],["0x6f301231","push 1"],["0x6f301233","push 0x2000"],["0x6f301238","lea ecx, [edi + 0x618]"],["0x6f30123e","mov dword ptr [ebp - 4], 0"],["0x6f301245","mov dword ptr [edi + 0x614], 0"],["0x6f30124f","call 0x6f2f1980"],["0x6f301254","mov byte ptr [edi + 0x96c], 0"],["0x6f30125b","xor eax, eax"],["0x6f30125d","mov byte ptr [edi + 0x98c], 0"],["0x6f301264","mov byte ptr [edi + 0x99c], 0"],["0x6f30126b","mov word ptr [edi + 0xa24], ax"],["0x6f301272","mov dword ptr [edi + 0xaa8], eax"],["0x6f301278","mov dword ptr [edi + 0xaac], eax"],["0x6f30127e","mov dword ptr [edi + 0xab0], eax"],["0x6f301284","mov dword ptr [edi + 0xab4], eax"],["0x6f30128a","push 1"],["0x6f30128c","push 0x2000"],["0x6f301291","lea ecx, [edi + 0xbe8]"],["0x6f301297","mov byte ptr [ebp - 4], 2"],["0x6f30129b","mov dword ptr [edi + 0xac0], eax"],["0x6f3012a1","mov dword ptr [edi + 0xac4], eax"],["0x6f3012a7","mov dword ptr [edi + 0xac8], eax"],["0x6f3012ad","mov dword ptr [edi + 0xacc], eax"],["0x6f3012b3","mov dword ptr [edi + 0xad0], eax"],["0x6f3012b9","mov dword ptr [edi + 0xad4], eax"],["0x6f3012bf","mov dword ptr [edi + 0xbdc], eax"],["0x6f3012c5","mov dword ptr [edi + 0xbe0], eax"],["0x6f3012cb","mov dword ptr [edi + 0xbe4], eax"],["0x6f3012d1","call 0x6f2f1980"],["0x6f3012d6","lea ecx, [edi + 0xf38]"],["0x6f3012dc","mov dword ptr [edi + 0xf30], 0"],["0x6f3012e6","mov dword ptr [edi + 0xf34], 0"],["0x6f3012f0","call 0x6f301c60"],["0x6f3012f5","mov dword ptr [edi + 0x173c], 0"],["0x6f3012ff","mov dword ptr [edi + 0x1740], 0xff"],["0x6f301309","mov dword ptr [edi + 0x1b40], 0"],["0x6f301313","mov dword ptr [edi + 0x1b44], 0"],["0x6f30131d","mov dword ptr [edi + 0x1b4c], 0"],["0x6f301327","mov dword ptr [edi + 0x1b50], 0xa0006"],["0x6f301331","mov dword ptr [edi + 0x1b54], 0"],["0x6f30133b","mov dword ptr [edi + 0x1b58], 2"],["0x6f301345","mov word ptr [edi + 0x1b5c], 6"],["0x6f30134e","mov dword ptr [edi + 0x1b48], 0x6f973258"],["0x6f301358","mov byte ptr [edi + 0x1b60], 0"],["0x6f30135f","lea ecx, [edi + 0x1c78]"],["0x6f301365","mov byte ptr [ebp - 4], 5"],["0x6f301369","mov dword ptr [edi + 0x1c68], 0"],["0x6f301373","mov dword ptr [edi + 0x1c6c], 0"],["0x6f30137d","mov dword ptr [edi + 0x1c70], 0"],["0x6f301387","mov dword ptr [edi + 0x1c74], 0"],["0x6f301391","call 0x6f302320"],["0x6f301396","mov dword ptr [edi + 0x2248], 1"],["0x6f3013a0","mov dword ptr [edi + 0x224c], 0"],["0x6f3013aa","mov dword ptr [edi + 0x2250], 0"],["0x6f3013b4","mov dword ptr [edi + 0x2254], 0"],["0x6f3013be","mov dword ptr [edi + 0x2258], 0"],["0x6f3013c8","mov dword ptr [edi + 0x225c], 0"],["0x6f3013d2","mov dword ptr [edi + 0x2260], 0"],["0x6f3013dc","mov dword ptr [edi + 0x2264], 0"],["0x6f3013e6","mov dword ptr [edi + 0x2268], 1"],["0x6f3013f0","mov dword ptr [edi + 0x226c], 0"],["0x6f3013fa","mov dword ptr [edi + 0x2270], 0"],["0x6f301404","mov dword ptr [edi + 0x2274], 0"],["0x6f30140e","mov dword ptr [edi + 0x2278], 0x6f986fb0"],["0x6f301418","mov dword ptr [edi + 0x227c], 0"],["0x6f301422","mov dword ptr [edi + 0x2280], 0"],["0x6f30142c","mov dword ptr [edi + 0x2284], 0x6f950d90"],["0x6f301436","push 0x40"],["0x6f301438","push 0x10"],["0x6f30143a","lea ecx, [edi + 0x2290]"],["0x6f301440","mov byte ptr [ebp - 4], 7"],["0x6f301444","mov dword ptr [edi + 0x2288], 0x4e4f4e45"],["0x6f30144e","mov dword ptr [edi + 0x228c], 0"],["0x6f301458","call 0x6f78a330"],["0x6f30145d","mov dword ptr [edi + 0x2290], 0x6f98702c"],["0x6f301467","mov dword ptr [edi + 0x22a8], 1"],["0x6f301471","mov eax, dword ptr [0x6fb69464]"],["0x6f301476","mov dword ptr [edi + 0x22b0], 0x3f800000"],["0x6f301480","mov dword ptr [edi + 0x22b4], 1"],["0x6f30148a","mov dword ptr [edi + 0x22b8], 1"],["0x6f301494","movd xmm0, eax"],["0x6f301498","cvtdq2pd xmm0, xmm0"],["0x6f30149c","shr eax, 0x1f"],["0x6f30149f","mov dword ptr [edi + 0x22bc], 0"],["0x6f3014a9","mov dword ptr [edi + 0x22c0], 0"],["0x6f3014b3","mov byte ptr [ebp - 4], 8"],["0x6f3014b7","addsd xmm0, qword ptr [eax*8 + 0x6f9517c0]"],["0x6f3014c0","cvtpd2ps xmm0, xmm0"],["0x6f3014c4","divss xmm0, dword ptr [0x6f95fe80]"],["0x6f3014cc","movss dword ptr [edi + 0x22ac], xmm0"],["0x6f3014d4","mov eax, dword ptr [edi + 0x1740]"],["0x6f3014da","shl eax, 2"],["0x6f3014dd","push eax"],["0x6f3014de","lea eax, [edi + 0x1744]"],["0x6f3014e4","push 0"],["0x6f3014e6","push eax"],["0x6f3014e7","call 0x6f7716ba"],["0x6f3014ec","mov eax, dword ptr [edi + 0x1c88]"],["0x6f3014f2","add esp, 0xc"],["0x6f3014f5","mov dword ptr [edi + 4], 2"],["0x6f3014fc","mov dword ptr [edi + 0x610], 0"],["0x6f301506","mov dword ptr [edi + 0x2244], eax"],["0x6f30150c","mov byte ptr [edi + 0xad8], 0"],["0x6f301513","mov dword ptr [edi + 0x1c64], 0"],["0x6f30151d","mov dword ptr [edi + 0x2284], 0x6f98728c"],["0x6f301527","call 0x6f844720"],["0x6f30152c","mov eax, edi"],["0x6f30152e","mov ecx, dword ptr [ebp - 0xc]"],["0x6f301531","mov dword ptr fs:[0], ecx"],["0x6f301538","pop ecx"],["0x6f301539","pop edi"],["0x6f30153a","pop esi"],["0x6f30153b","mov esp, ebp"],["0x6f30153d","pop ebp"],["0x6f30153e","ret"]],"needles":[["0x6f301216","push 0x304"],["0x6f30122c","call 0x6f771ab4"],["0x6f3012f0","call 0x6f301c60"]]},"f3_regwrap_30ed20":{"start":"0x6f30ed20","end":"0x6f30ed55","bytes":53,"count":21,"sha":"23a494442c55990069ca90148ddc8841faaaab3441ca623d3706f2dacd569d01","boundary":"ret+cc(11)","seq":[["0x6f30ed20","push ebp"],["0x6f30ed21","mov ebp, esp"],["0x6f30ed23","push esi"],["0x6f30ed24","push edi"],["0x6f30ed25","mov edi, ecx"],["0x6f30ed27","mov esi, edx"],["0x6f30ed29","mov ecx, 0xd"],["0x6f30ed2e","call 0x6f04efb0"],["0x6f30ed33","imul ecx, dword ptr [ebp + 0xc], 0x304"],["0x6f30ed3a","push dword ptr [ebp + 8]"],["0x6f30ed3d","mov eax, dword ptr [eax + 0x10]"],["0x6f30ed40","push esi"],["0x6f30ed41","add ecx, 8"],["0x6f30ed44","push edi"],["0x6f30ed45","mov eax, dword ptr [eax + 8]"],["0x6f30ed48","add ecx, eax"],["0x6f30ed4a","call 0x6f3119c0"],["0x6f30ed4f","pop edi"],["0x6f30ed50","pop esi"],["0x6f30ed51","pop ebp"],["0x6f30ed52","ret 8"]]},"f3_modearm_356480":{"start":"0x6f356480","end":"0x6f3568ed","bytes":1133,"count":262,"sha":"640bfcd344928afd47f1d71dc385c61527abd1e83868724d0d3f4a33efacd48c","boundary":"ret+cc(3)","needles":[["0x6f356486","mov eax, dword ptr [esi + 0x180]"],["0x6f3564db","call 0x6f34ebd0"]]},"f4_s0del_209240":{"start":"0x6f209240","end":"0x6f20926b","bytes":43,"count":18,"sha":"1b8ac333e60d95980d27a8e33514d0b734218b0f19dd62f02c4932b8624ba505","boundary":"ret+cc(5)","seq":[["0x6f209240","push ebp"],["0x6f209241","mov ebp, esp"],["0x6f209243","push esi"],["0x6f209244","mov esi, ecx"],["0x6f209246","call 0x6f26f3f0"],["0x6f20924b","test byte ptr [ebp + 8], 1"],["0x6f20924f","je 0x6f209264"],["0x6f209251","test esi, esi"],["0x6f209253","je 0x6f209264"],["0x6f209255","push 0"],["0x6f209257","push -1"],["0x6f209259","push 0x6f950b70"],["0x6f20925e","push esi"],["0x6f20925f","call 0x6f1205ce"],["0x6f209264","mov eax, esi"],["0x6f209266","pop esi"],["0x6f209267","pop ebp"],["0x6f209268","ret 4"]]},"f4_s1add_26fb60":{"start":"0x6f26fb60","end":"0x6f26ff02","bytes":930,"count":318,"sha":"f61f718309ed80e552d08d43381f51dbac020451d82c9b7fac4e7a382973781d","boundary":"ret+cc(12)","seq":[["0x6f26fb60","push ebp"],["0x6f26fb61","mov ebp, esp"],["0x6f26fb63","push -1"],["0x6f26fb65","push 0x6f8ccf1b"],["0x6f26fb6a","mov eax, dword ptr fs:[0]"],["0x6f26fb70","push eax"],["0x6f26fb71","sub esp, 0x2c"],["0x6f26fb74","push ebx"],["0x6f26fb75","push esi"],["0x6f26fb76","push edi"],["0x6f26fb77","mov eax, dword ptr [0x6fb6a774]"],["0x6f26fb7c","xor eax, ebp"],["0x6f26fb7e","push eax"],["0x6f26fb7f","lea eax, [ebp - 0xc]"],["0x6f26fb82","mov dword ptr fs:[0], eax"],["0x6f26fb88","mov ebx, ecx"],["0x6f26fb8a","mov dword ptr [ebp - 0x10], ebx"],["0x6f26fb8d","mov ecx, dword ptr [ebp + 8]"],["0x6f26fb90","test ecx, ecx"],["0x6f26fb92","jne 0x6f26fbaa"],["0x6f26fb94","xor eax, eax"],["0x6f26fb96","mov ecx, dword ptr [ebp - 0xc]"],["0x6f26fb99","mov dword ptr fs:[0], ecx"],["0x6f26fba0","pop ecx"],["0x6f26fba1","pop edi"],["0x6f26fba2","pop esi"],["0x6f26fba3","pop ebx"],["0x6f26fba4","mov esp, ebp"],["0x6f26fba6","pop ebp"],["0x6f26fba7","ret 0xc"],["0x6f26fbaa","cmp dword ptr [ebp + 0xc], 0"],["0x6f26fbae","jne 0x6f26fbc3"],["0x6f26fbb0","mov eax, dword ptr [ebx + 0xc]"],["0x6f26fbb3","test eax, eax"],["0x6f26fbb5","jle 0x6f26fbc3"],["0x6f26fbb7","cmp ecx, dword ptr [eax + 8]"],["0x6f26fbba","je 0x6f26fb94"],["0x6f26fbbc","mov eax, dword ptr [eax + 4]"],["0x6f26fbbf","test eax, eax"],["0x6f26fbc1","jg 0x6f26fbb7"],["0x6f26fbc3","cmp dword ptr [ebp + 0x10], 0"],["0x6f26fbc7","je 0x6f26fe25"],["0x6f26fbcd","mov ebx, dword ptr [ebx + 0xc]"],["0x6f26fbd0","test ebx, ebx"],["0x6f26fbd2","jle 0x6f26fd6d"],["0x6f26fbd8","mov edx, dword ptr [0x6fbe40a8]"],["0x6f26fbde","mov edi, edi"],["0x6f26fbe0","mov esi, dword ptr [ebx + 8]"],["0x6f26fbe3","test esi, esi"],["0x6f26fbe5","je 0x6f26fbf0"],["0x6f26fbe7","inc dword ptr [esi + 4]"],["0x6f26fbea","mov edx, dword ptr [0x6fbe40a8]"],["0x6f26fbf0","test esi, esi"],["0x6f26fbf2","je 0x6f26fc0e"],["0x6f26fbf4","mov edi, dword ptr [esi + 0xc]"],["0x6f26fbf7","mov ecx, edi"],["0x6f26fbf9","shr ecx, 0x1f"],["0x6f26fbfc","test ecx, ecx"],["0x6f26fbfe","jne 0x6f26fc36"],["0x6f26fc00","cmp edi, dword ptr [edx + 0x1c]"],["0x6f26fc03","jae 0x6f26fc0e"],["0x6f26fc05","mov eax, dword ptr [edx + 0xc]"],["0x6f26fc08","cmp dword ptr [eax + edi*8], -2"],["0x6f26fc0c","je 0x6f26fc54"],["0x6f26fc0e","mov dword ptr [ebp - 4], 0xffffffff"],["0x6f26fc15","test esi, esi"],["0x6f26fc17","je 0x6f26fc2a"],["0x6f26fc19","dec dword ptr [esi + 4]"],["0x6f26fc1c","jne 0x6f26fc24"],["0x6f26fc1e","mov eax, dword ptr [esi]"],["0x6f26fc20","mov ecx, esi"],["0x6f26fc22","call dword ptr [eax]"],["0x6f26fc24","mov edx, dword ptr [0x6fbe40a8]"],["0x6f26fc2a","mov ebx, dword ptr [ebx + 4]"],["0x6f26fc2d","test ebx, ebx"],["0x6f26fc2f","jg 0x6f26fbe0"],["0x6f26fc31","jmp 0x6f26fd6a"],["0x6f26fc36","mov eax, edi"],["0x6f26fc38","and eax, 0x7fffffff"],["0x6f26fc3d","mov dword ptr [ebp + 0xc], eax"],["0x6f26fc40","cmp eax, dword ptr [edx + 0x3c]"],["0x6f26fc43","jae 0x6f26fc0e"],["0x6f26fc45","mov edi, dword ptr [ebp + 0xc]"],["0x6f26fc48","mov eax, dword ptr [edx + 0x2c]"],["0x6f26fc4b","cmp dword ptr [eax + edi*8], -2"],["0x6f26fc4f","mov edi, dword ptr [esi + 0xc]"],["0x6f26fc52","jne 0x6f26fc0e"],["0x6f26fc54","test ecx, ecx"],["0x6f26fc56","je 0x6f26fc69"],["0x6f26fc58","mov eax, dword ptr [edx + 0x2c]"],["0x6f26fc5b","mov ecx, edi"],["0x6f26fc5d","and ecx, 0x7fffffff"],["0x6f26fc63","mov eax, dword ptr [eax + ecx*8 + 4]"],["0x6f26fc67","jmp 0x6f26fc70"],["0x6f26fc69","mov eax, dword ptr [edx + 0xc]"],["0x6f26fc6c","mov eax, dword ptr [eax + edi*8 + 4]"],["0x6f26fc70","mov dword ptr [ebp + 0xc], eax"],["0x6f26fc73","xor ecx, ecx"],["0x6f26fc75","mov eax, dword ptr [eax + 0x18]"],["0x6f26fc78","cmp eax, dword ptr [esi + 0x10]"],["0x6f26fc7b","cmove ecx, dword ptr [ebp + 0xc]"],["0x6f26fc7f","test ecx, ecx"],["0x6f26fc81","je 0x6f26fc0e"],["0x6f26fc83","xor eax, eax"],["0x6f26fc85","mov dword ptr [ebp + 0xc], 0"],["0x6f26fc8c","cmp dword ptr [ecx + 0xc], 0x2b61676c"],["0x6f26fc93","sete al"],["0x6f26fc96","test eax, eax"],["0x6f26fc98","mov eax, dword ptr [ebp + 0xc]"],["0x6f26fc9b","cmovne eax, ecx"],["0x6f26fc9e","test eax, eax"],["0x6f26fca0","je 0x6f26fc0e"],["0x6f26fca6","cmp dword ptr [eax + 0x20], 0"],["0x6f26fcaa","jne 0x6f26fc0e"],["0x6f26fcb0","mov ecx, dword ptr [ebp + 8]"],["0x6f26fcb3","mov eax, dword ptr [ecx + 0x30]"],["0x6f26fcb6","cmp eax, dword ptr [esi + 0x30]"],["0x6f26fcb9","jne 0x6f26fcc0"],["0x6f26fcbb","cmp dword ptr [ecx + 0xc], edi"],["0x6f26fcbe","jb 0x6f26fccc"],["0x6f26fcc0","mov dword ptr [ebp - 4], 0xffffffff"],["0x6f26fcc7","jmp 0x6f26fc19"],["0x6f26fccc","push 8"],["0x6f26fcce","push -2"],["0x6f26fcd0","push 0x6fb88774"],["0x6f26fcd5","push 0xc"],["0x6f26fcd7","call 0x6f120628"],["0x6f26fcdc","mov edi, eax"],["0x6f26fcde","test edi, edi"],["0x6f26fce0","je 0x6f26fcf8"],["0x6f26fce2","mov dword ptr [edi], 0"],["0x6f26fce8","mov dword ptr [edi + 4], 0"],["0x6f26fcef","mov dword ptr [edi + 8], 0"],["0x6f26fcf6","jmp 0x6f26fcfa"],["0x6f26fcf8","xor edi, edi"],["0x6f26fcfa","test edi, edi"],["0x6f26fcfc","je 0x6f26fd02"],["0x6f26fcfe","mov edx, edi"],["0x6f26fd00","jmp 0x6f26fd08"],["0x6f26fd02","mov edx, dword ptr [ebp - 0x10]"],["0x6f26fd05","add edx, 8"],["0x6f26fd08","mov eax, dword ptr [edx]"],["0x6f26fd0a","test eax, eax"],["0x6f26fd0c","je 0x6f26fd41"],["0x6f26fd0e","mov ecx, dword ptr [edx + 4]"],["0x6f26fd11","mov dword ptr [ebp + 0x10], ecx"],["0x6f26fd14","test ecx, ecx"],["0x6f26fd16","jg 0x6f26fd1c"],["0x6f26fd18","not ecx"],["0x6f26fd1a","jmp 0x6f26fd2a"],["0x6f26fd1c","mov ecx, dword ptr [edx]"],["0x6f26fd1e","mov eax, edx"],["0x6f26fd20","sub eax, dword ptr [ecx + 4]"],["0x6f26fd23","mov ecx, dword ptr [ebp + 0x10]"],["0x6f26fd26","add ecx, eax"],["0x6f26fd28","mov eax, dword ptr [edx]"],["0x6f26fd2a","mov dword ptr [ecx], eax"],["0x6f26fd2c","mov ecx, dword ptr [edx]"],["0x6f26fd2e","mov eax, dword ptr [edx + 4]"],["0x6f26fd31","mov dword ptr [ecx + 4], eax"],["0x6f26fd34","mov dword ptr [edx], 0"],["0x6f26fd3a","mov dword ptr [edx + 4], 0"],["0x6f26fd41","mov ecx, dword ptr [ebx]"],["0x6f26fd43","mov dword ptr [edx], ecx"],["0x6f26fd45","mov dword ptr [ebp - 4], 0xffffffff"],["0x6f26fd4c","mov eax, dword ptr [ecx + 4]"],["0x6f26fd4f","mov dword ptr [edx + 4], eax"],["0x6f26fd52","mov dword ptr [ecx + 4], edi"],["0x6f26fd55","mov dword ptr [ebx], edx"],["0x6f26fd57","dec dword ptr [esi + 4]"],["0x6f26fd5a","jne 0x6f26fd62"],["0x6f26fd5c","mov eax, dword ptr [esi]"],["0x6f26fd5e","mov ecx, esi"],["0x6f26fd60","call dword ptr [eax]"],["0x6f26fd62","test edi, edi"],["0x6f26fd64","jne 0x6f26fea3"],["0x6f26fd6a","mov ecx, dword ptr [ebp + 8]"],["0x6f26fd6d","mov eax, dword ptr [ecx + 0x30]"],["0x6f26fd70","shr eax, 0x18"],["0x6f26fd73","add eax, -0x41"],["0x6f26fd76","cmp eax, 0x19"],["0x6f26fd79","ja 0x6f26fe22"],["0x6f26fd7f","push 8"],["0x6f26fd81","push -2"],["0x6f26fd83","push 0x6fb88774"],["0x6f26fd88","push 0xc"],["0x6f26fd8a","call 0x6f120628"],["0x6f26fd8f","mov edi, eax"],["0x6f26fd91","test edi, edi"],["0x6f26fd93","je 0x6f26fdab"],["0x6f26fd95","mov dword ptr [edi], 0"],["0x6f26fd9b","mov dword ptr [edi + 4], 0"],["0x6f26fda2","mov dword ptr [edi + 8], 0"],["0x6f26fda9","jmp 0x6f26fdad"],["0x6f26fdab","xor edi, edi"],["0x6f26fdad","mov ebx, dword ptr [ebp - 0x10]"],["0x6f26fdb0","mov edx, edi"],["0x6f26fdb2","mov dword ptr [ebp - 4], 0xffffffff"],["0x6f26fdb9","test edi, edi"],["0x6f26fdbb","jne 0x6f26fdc0"],["0x6f26fdbd","lea edx, [ebx + 8]"],["0x6f26fdc0","mov esi, dword ptr [edx]"],["0x6f26fdc2","test esi, esi"],["0x6f26fdc4","je 0x6f26fdef"],["0x6f26fdc6","mov ecx, dword ptr [edx + 4]"],["0x6f26fdc9","test ecx, ecx"],["0x6f26fdcb","jg 0x6f26fdd1"],["0x6f26fdcd","not ecx"],["0x6f26fdcf","jmp 0x6f26fdd8"],["0x6f26fdd1","mov eax, edx"],["0x6f26fdd3","sub eax, dword ptr [esi + 4]"],["0x6f26fdd6","add ecx, eax"],["0x6f26fdd8","mov dword ptr [ecx], esi"],["0x6f26fdda","mov ecx, dword ptr [edx]"],["0x6f26fddc","mov eax, dword ptr [edx + 4]"],["0x6f26fddf","mov dword ptr [ecx + 4], eax"],["0x6f26fde2","mov dword ptr [edx], 0"],["0x6f26fde8","mov dword ptr [edx + 4], 0"],["0x6f26fdef","lea esi, [ebx + 8]"],["0x6f26fdf2","mov dword ptr [edx], esi"],["0x6f26fdf4","mov eax, dword ptr [esi + 4]"],["0x6f26fdf7","mov dword ptr [edx + 4], eax"],["0x6f26fdfa","mov ecx, dword ptr [esi + 4]"],["0x6f26fdfd","mov ebx, dword ptr [ebx + 4]"],["0x6f26fe00","test ecx, ecx"],["0x6f26fe02","jg 0x6f26fe08"],["0x6f26fe04","not ecx"],["0x6f26fe06","jmp 0x6f26fe15"],["0x6f26fe08","test ebx, ebx"],["0x6f26fe0a","jns 0x6f26fe13"],["0x6f26fe0c","mov eax, dword ptr [esi]"],["0x6f26fe0e","mov ebx, esi"],["0x6f26fe10","sub ebx, dword ptr [eax + 4]"],["0x6f26fe13","add ecx, ebx"],["0x6f26fe15","mov dword ptr [ecx], edx"],["0x6f26fe17","mov dword ptr [esi + 4], edi"],["0x6f26fe1a","test edi, edi"],["0x6f26fe1c","jne 0x6f26fea3"],["0x6f26fe22","mov ebx, dword ptr [ebp - 0x10]"],["0x6f26fe25","push 8"],["0x6f26fe27","push -2"],["0x6f26fe29","push 0x6fb88774"],["0x6f26fe2e","push 0xc"],["0x6f26fe30","call 0x6f120628"],["0x6f26fe35","mov edi, eax"],["0x6f26fe37","test edi, edi"],["0x6f26fe39","je 0x6f26fe51"],["0x6f26fe3b","mov dword ptr [edi], 0"],["0x6f26fe41","mov dword ptr [edi + 4], 0"],["0x6f26fe48","mov dword ptr [edi + 8], 0"],["0x6f26fe4f","jmp 0x6f26fe53"],["0x6f26fe51","xor edi, edi"],["0x6f26fe53","mov dword ptr [ebp - 4], 0xffffffff"],["0x6f26fe5a","mov edx, edi"],["0x6f26fe5c","test edi, edi"],["0x6f26fe5e","jne 0x6f26fe63"],["0x6f26fe60","lea edx, [ebx + 8]"],["0x6f26fe63","mov esi, dword ptr [edx]"],["0x6f26fe65","test esi, esi"],["0x6f26fe67","je 0x6f26fe92"],["0x6f26fe69","mov ecx, dword ptr [edx + 4]"],["0x6f26fe6c","test ecx, ecx"],["0x6f26fe6e","jg 0x6f26fe74"],["0x6f26fe70","not ecx"],["0x6f26fe72","jmp 0x6f26fe7b"],["0x6f26fe74","mov eax, edx"],["0x6f26fe76","sub eax, dword ptr [esi + 4]"],["0x6f26fe79","add ecx, eax"],["0x6f26fe7b","mov dword ptr [ecx], esi"],["0x6f26fe7d","mov ecx, dword ptr [edx]"],["0x6f26fe7f","mov eax, dword ptr [edx + 4]"],["0x6f26fe82","mov dword ptr [ecx + 4], eax"],["0x6f26fe85","mov dword ptr [edx], 0"],["0x6f26fe8b","mov dword ptr [edx + 4], 0"],["0x6f26fe92","mov ecx, dword ptr [ebx + 8]"],["0x6f26fe95","mov dword ptr [edx], ecx"],["0x6f26fe97","mov eax, dword ptr [ecx + 4]"],["0x6f26fe9a","mov dword ptr [edx + 4], eax"],["0x6f26fe9d","mov dword ptr [ecx + 4], edi"],["0x6f26fea0","mov dword ptr [ebx + 8], edx"],["0x6f26fea3","call 0x6f667470"],["0x6f26fea8","mov ebx, dword ptr [ebp + 8]"],["0x6f26feab","mov esi, eax"],["0x6f26fead","mov ecx, ebx"],["0x6f26feaf","mov edx, dword ptr [ebx]"],["0x6f26feb1","call dword ptr [edx + 0x1c]"],["0x6f26feb4","mov edx, esi"],["0x6f26feb6","mov ecx, eax"],["0x6f26feb8","call 0x6f02fbf0"],["0x6f26febd","mov ecx, dword ptr [edi + 8]"],["0x6f26fec0","mov esi, eax"],["0x6f26fec2","neg esi"],["0x6f26fec4","sbb esi, esi"],["0x6f26fec6","and esi, ebx"],["0x6f26fec8","cmp ecx, esi"],["0x6f26feca","je 0x6f26fee3"],["0x6f26fecc","test ecx, ecx"],["0x6f26fece","je 0x6f26fed9"],["0x6f26fed0","dec dword ptr [ecx + 4]"],["0x6f26fed3","jne 0x6f26fed9"],["0x6f26fed5","mov eax, dword ptr [ecx]"],["0x6f26fed7","call dword ptr [eax]"],["0x6f26fed9","test esi, esi"],["0x6f26fedb","je 0x6f26fee0"],["0x6f26fedd","inc dword ptr [ebx + 4]"],["0x6f26fee0","mov dword ptr [edi + 8], esi"],["0x6f26fee3","mov eax, dword ptr [ebp - 0x10]"],["0x6f26fee6","inc dword ptr [eax + 0x10]"],["0x6f26fee9","mov eax, 1"],["0x6f26feee","mov ecx, dword ptr [ebp - 0xc]"],["0x6f26fef1","mov dword ptr fs:[0], ecx"],["0x6f26fef8","pop ecx"],["0x6f26fef9","pop edi"],["0x6f26fefa","pop esi"],["0x6f26fefb","pop ebx"],["0x6f26fefc","mov esp, ebp"],["0x6f26fefe","pop ebp"],["0x6f26feff","ret 0xc"]]},"f4_s2rem_2748e0":{"start":"0x6f2748e0","end":"0x6f2749a5","bytes":197,"count":72,"sha":"3de57a1a5c48d245e278043defeeb843c907c3c54fb9e52ba285c1a09015bf2a","boundary":"ret+cc(11)","seq":[["0x6f2748e0","push ebp"],["0x6f2748e1","mov ebp, esp"],["0x6f2748e3","push -1"],["0x6f2748e5","push 0x6f8cd428"],["0x6f2748ea","mov eax, dword ptr fs:[0]"],["0x6f2748f0","push eax"],["0x6f2748f1","push ecx"],["0x6f2748f2","push esi"],["0x6f2748f3","mov eax, dword ptr [0x6fb6a774]"],["0x6f2748f8","xor eax, ebp"],["0x6f2748fa","push eax"],["0x6f2748fb","lea eax, [ebp - 0xc]"],["0x6f2748fe","mov dword ptr fs:[0], eax"],["0x6f274904","mov edx, ecx"],["0x6f274906","mov esi, dword ptr [edx + 0xc]"],["0x6f274909","test esi, esi"],["0x6f27490b","jle 0x6f274922"],["0x6f27490d","mov ecx, dword ptr [ebp + 8]"],["0x6f274910","mov dword ptr [ebp - 0x10], esi"],["0x6f274913","cmp ecx, dword ptr [esi + 8]"],["0x6f274916","je 0x6f274936"],["0x6f274918","mov esi, dword ptr [esi + 4]"],["0x6f27491b","mov dword ptr [ebp - 0x10], esi"],["0x6f27491e","test esi, esi"],["0x6f274920","jg 0x6f274913"],["0x6f274922","xor eax, eax"],["0x6f274924","mov ecx, dword ptr [ebp - 0xc]"],["0x6f274927","mov dword ptr fs:[0], ecx"],["0x6f27492e","pop ecx"],["0x6f27492f","pop esi"],["0x6f274930","mov esp, ebp"],["0x6f274932","pop ebp"],["0x6f274933","ret 4"],["0x6f274936","dec dword ptr [edx + 0x10]"],["0x6f274939","mov ecx, dword ptr [esi + 8]"],["0x6f27493c","mov dword ptr [ebp - 4], 0"],["0x6f274943","test ecx, ecx"],["0x6f274945","je 0x6f274950"],["0x6f274947","dec dword ptr [ecx + 4]"],["0x6f27494a","jne 0x6f274950"],["0x6f27494c","mov eax, dword ptr [ecx]"],["0x6f27494e","call dword ptr [eax]"],["0x6f274950","mov edx, dword ptr [esi]"],["0x6f274952","test edx, edx"],["0x6f274954","je 0x6f27497f"],["0x6f274956","mov ecx, dword ptr [esi + 4]"],["0x6f274959","test ecx, ecx"],["0x6f27495b","jg 0x6f274961"],["0x6f27495d","not ecx"],["0x6f27495f","jmp 0x6f274968"],["0x6f274961","mov eax, esi"],["0x6f274963","sub eax, dword ptr [edx + 4]"],["0x6f274966","add ecx, eax"],["0x6f274968","mov dword ptr [ecx], edx"],["0x6f27496a","mov ecx, dword ptr [esi]"],["0x6f27496c","mov eax, dword ptr [esi + 4]"],["0x6f27496f","mov dword ptr [ecx + 4], eax"],["0x6f274972","mov dword ptr [esi], 0"],["0x6f274978","mov dword ptr [esi + 4], 0"],["0x6f27497f","push 0"],["0x6f274981","push -2"],["0x6f274983","push 0x6fb88774"],["0x6f274988","push esi"],["0x6f274989","call 0x6f1205ce"],["0x6f27498e","mov eax, 1"],["0x6f274993","mov ecx, dword ptr [ebp - 0xc]"],["0x6f274996","mov dword ptr fs:[0], ecx"],["0x6f27499d","pop ecx"],["0x6f27499e","pop esi"],["0x6f27499f","mov esp, ebp"],["0x6f2749a1","pop ebp"],["0x6f2749a2","ret 4"]]},"f4_s3clr_271890":{"start":"0x6f271890","end":"0x6f2718a4","bytes":20,"count":7,"sha":"3541a49b3c79e971e6c9ec45658748897ff3d0b25fcc692b99b7095d3e69e10a","boundary":"ret+cc(12)","seq":[["0x6f271890","push esi"],["0x6f271891","mov esi, ecx"],["0x6f271893","lea ecx, [esi + 4]"],["0x6f271896","call 0x6f2717f0"],["0x6f27189b","mov dword ptr [esi + 0x10], 0"],["0x6f2718a2","pop esi"],["0x6f2718a3","ret"]]},"f4_drain_2717f0":{"start":"0x6f2717f0","end":"0x6f27187f","bytes":143,"count":51,"sha":"28a899a17113641cf1650807d92c9f90349561de6961bf8d694c21c3f5758b7e","boundary":"seamless","seq":[["0x6f2717f0","push ebp"],["0x6f2717f1","mov ebp, esp"],["0x6f2717f3","push -1"],["0x6f2717f5","push 0x6f8cd068"],["0x6f2717fa","mov eax, dword ptr fs:[0]"],["0x6f271800","push eax"],["0x6f271801","push ecx"],["0x6f271802","push esi"],["0x6f271803","push edi"],["0x6f271804","mov eax, dword ptr [0x6fb6a774]"],["0x6f271809","xor eax, ebp"],["0x6f27180b","push eax"],["0x6f27180c","lea eax, [ebp - 0xc]"],["0x6f27180f","mov dword ptr fs:[0], eax"],["0x6f271815","mov edi, ecx"],["0x6f271817","mov esi, dword ptr [edi + 8]"],["0x6f27181a","test esi, esi"],["0x6f27181c","jle 0x6f27187f"],["0x6f27181e","mov dword ptr [ebp - 0x10], esi"],["0x6f271821","mov ecx, dword ptr [esi + 8]"],["0x6f271824","mov dword ptr [ebp - 4], 0"],["0x6f27182b","test ecx, ecx"],["0x6f27182d","je 0x6f271838"],["0x6f27182f","dec dword ptr [ecx + 4]"],["0x6f271832","jne 0x6f271838"],["0x6f271834","mov eax, dword ptr [ecx]"],["0x6f271836","call dword ptr [eax]"],["0x6f271838","mov edx, dword ptr [esi]"],["0x6f27183a","mov dword ptr [ebp - 4], 0xffffffff"],["0x6f271841","test edx, edx"],["0x6f271843","je 0x6f27186e"],["0x6f271845","mov ecx, dword ptr [esi + 4]"],["0x6f271848","test ecx, ecx"],["0x6f27184a","jg 0x6f271850"],["0x6f27184c","not ecx"],["0x6f27184e","jmp 0x6f271857"],["0x6f271850","mov eax, esi"],["0x6f271852","sub eax, dword ptr [edx + 4]"],["0x6f271855","add ecx, eax"],["0x6f271857","mov dword ptr [ecx], edx"],["0x6f271859","mov ecx, dword ptr [esi]"],["0x6f27185b","mov eax, dword ptr [esi + 4]"],["0x6f27185e","mov dword ptr [ecx + 4], eax"],["0x6f271861","mov dword ptr [esi], 0"],["0x6f271867","mov dword ptr [esi + 4], 0"],["0x6f27186e","push 0"],["0x6f271870","push -2"],["0x6f271872","push 0x6fb88774"],["0x6f271877","push esi"],["0x6f271878","call 0x6f1205ce"],["0x6f27187d","jmp 0x6f271817"]]},"f4_drain2_22e580":{"start":"0x6f22e580","end":"0x6f22e5bf","bytes":63,"count":27,"sha":"d4f27db7afd8151fec24d6def8a1194311142ec908e30a1af65e9d3b9fa22861","boundary":"ret+cc(1)","seq":[["0x6f22e580","push esi"],["0x6f22e581","push edi"],["0x6f22e582","mov edi, ecx"],["0x6f22e584","mov eax, dword ptr [edi + 8]"],["0x6f22e587","test eax, eax"],["0x6f22e589","jle 0x6f22e5bc"],["0x6f22e58b","mov esi, dword ptr [eax]"],["0x6f22e58d","test esi, esi"],["0x6f22e58f","je 0x6f22e584"],["0x6f22e591","mov edx, dword ptr [eax + 4]"],["0x6f22e594","test edx, edx"],["0x6f22e596","jg 0x6f22e59c"],["0x6f22e598","not edx"],["0x6f22e59a","jmp 0x6f22e5a3"],["0x6f22e59c","mov ecx, eax"],["0x6f22e59e","sub ecx, dword ptr [esi + 4]"],["0x6f22e5a1","add edx, ecx"],["0x6f22e5a3","mov dword ptr [edx], esi"],["0x6f22e5a5","mov edx, dword ptr [eax]"],["0x6f22e5a7","mov ecx, dword ptr [eax + 4]"],["0x6f22e5aa","mov dword ptr [edx + 4], ecx"],["0x6f22e5ad","mov dword ptr [eax], 0"],["0x6f22e5b3","mov dword ptr [eax + 4], 0"],["0x6f22e5ba","jmp 0x6f22e584"],["0x6f22e5bc","pop edi"],["0x6f22e5bd","pop esi"],["0x6f22e5be","ret"]]},"f5_302460":{"start":"0x6f302460","end":"0x6f30248e","bytes":46,"count":11,"sha":"1da7fc4fca740e5fe1405de875a181d4ba9e5c3103fdc5ee81608ae5362e5abd","boundary":"ret+cc(2)","seq":[["0x6f302460","push esi"],["0x6f302461","mov esi, ecx"],["0x6f302463","call 0x6f055c90"],["0x6f302468","mov dword ptr [esi], 0x6f986ff4"],["0x6f30246e","mov eax, esi"],["0x6f302470","mov dword ptr [esi + 0xc], 0"],["0x6f302477","mov dword ptr [esi + 0x10], 0"],["0x6f30247e","mov dword ptr [esi + 0x14], 0"],["0x6f302485","mov dword ptr [esi + 0x18], 0"],["0x6f30248c","pop esi"],["0x6f30248d","ret"]]},"f5_30c410":{"start":"0x6f30c410","end":"0x6f30c493","bytes":131,"count":38,"sha":"8f17479105146ed5ed3e516d8ab7e8bbf6833d4b0f897f8c5914fbbbefa9d061","boundary":"ret+cc(12)","seq":[["0x6f30c410","push ebp"],["0x6f30c411","mov ebp, esp"],["0x6f30c413","push -1"],["0x6f30c415","push 0x6f8d6ea1"],["0x6f30c41a","mov eax, dword ptr fs:[0]"],["0x6f30c420","push eax"],["0x6f30c421","push ecx"],["0x6f30c422","push esi"],["0x6f30c423","mov eax, dword ptr [0x6fb6a774]"],["0x6f30c428","xor eax, ebp"],["0x6f30c42a","push eax"],["0x6f30c42b","lea eax, [ebp - 0xc]"],["0x6f30c42e","mov dword ptr fs:[0], eax"],["0x6f30c434","push -2"],["0x6f30c436","push 0x6fb8c2fc"],["0x6f30c43b","push dword ptr [ebp + 8]"],["0x6f30c43e","call 0x6f04d150"],["0x6f30c443","mov esi, eax"],["0x6f30c445","mov dword ptr [ebp + 8], esi"],["0x6f30c448","mov dword ptr [ebp - 0x10], esi"],["0x6f30c44b","mov dword ptr [ebp - 4], 0"],["0x6f30c452","test esi, esi"],["0x6f30c454","je 0x6f30c47f"],["0x6f30c456","mov ecx, esi"],["0x6f30c458","call 0x6f055c90"],["0x6f30c45d","mov dword ptr [esi], 0x6f986ff4"],["0x6f30c463","mov dword ptr [esi + 0xc], 0"],["0x6f30c46a","mov dword ptr [esi + 0x10], 0"],["0x6f30c471","mov dword ptr [esi + 0x14], 0"],["0x6f30c478","mov dword ptr [esi + 0x18], 0"],["0x6f30c47f","mov eax, esi"],["0x6f30c481","mov ecx, dword ptr [ebp - 0xc]"],["0x6f30c484","mov dword ptr fs:[0], ecx"],["0x6f30c48b","pop ecx"],["0x6f30c48c","pop esi"],["0x6f30c48d","mov esp, ebp"],["0x6f30c48f","pop ebp"],["0x6f30c490","ret 4"]]},"base_055c90":{"start":"0x6f055c90","end":"0x6f055ca7","bytes":23,"count":5,"sha":"5d87c2b62a7a4c071d71da4788c709295c00770546dec9341879b10ba04ac2e1","boundary":"ret+cc(9)","seq":[["0x6f055c90","mov dword ptr [ecx + 4], 0"],["0x6f055c97","mov eax, ecx"],["0x6f055c99","mov dword ptr [ecx], 0x6f95651c"],["0x6f055c9f","mov dword ptr [ecx + 8], 0"],["0x6f055ca6","ret"]]}},"census":{"cnetdata_3011e0":[["0x6f2ff1eb","0x6f2ff190",129],["0x6f30fb78","0x6f30fb20",141]],"slot8_30fb20":[["0x6f30e551","0x6f30e540",197]],"boottail_30e540":[["0x6f028409","0x6f0280e0",948]],"lazy_2ff190":[],"elemctor_302160":[],"elemdtor_303fb0":[],"ctor_3020b0":[["0x6f30218a","0x6f302160",282]],"xctor_301c60":[["0x6f3012f0","0x6f3011e0",863]],"regwrap_30ed20":[["0x6f25397e",null,null],["0x6f26c497","0x6f26c480",55],["0x6f2833a7","0x6f283320",194],["0x6f2833ba","0x6f283320",194],["0x6f283459","0x6f283430",133],["0x6f28346c","0x6f283430",133],["0x6f2838a0","0x6f283860",349],["0x6f2839e8","0x6f2839c0",95],["0x6f283ab4","0x6f283a90",87],["0x6f283b34","0x6f283af0",360],["0x6f283daa","0x6f283d80",54],["0x6f283dea","0x6f283dc0",53],["0x6f284a93","0x6f2848d0",561],["0x6f28506f",null,null],["0x6f2855a8","0x6f285570",68],["0x6f2855f8","0x6f2855c0",68],["0x6f2857e1","0x6f2856d0",806],["0x6f28596b","0x6f2856d0",806],["0x6f28597d","0x6f2856d0",806],["0x6f28598e","0x6f2856d0",806],["0x6f2859a0","0x6f2856d0",806],["0x6f2859b2","0x6f2856d0",806],["0x6f3551b2","0x6f3551a0",null],["0x6f3551c5","0x6f3551a0",null],["0x6f3551d8","0x6f3551a0",null]],"modearm_356480":[["0x6f1c5f5a","0x6f1c5bb0",1249],["0x6f1f7e43","0x6f1f7e20",42]],"armhost_6f1c5bb0":[["0x6f284a31","0x6f2848d0",561]],"armwrap_6f1f7e20":[],"f4_s0del_209240":[],"f4_s1add_26fb60":[["0x6f26fa48","0x6f26fa00",349]],"f4_s2rem_2748e0":[],"f4_s3clr_271890":[["0x6f26f426","0x6f26f3f0",134]],"f4_drain_2717f0":[["0x6f271896","0x6f271890",20]],"f4_drain2_22e580":[["0x6f204293","0x6f204290",61],["0x6f26f42e","0x6f26f3f0",134]],"fire_30ada0":{"stations":172,"unique_hosts":170,"stub59_hosts":71,"stub59_stations":71,"big_hosts":[["0x6f2f35d0",311,1],["0x6f2f3710",282,1],["0x6f2f3830",213,1],["0x6f2f3910",246,1],["0x6f2f3a10",275,1],["0x6f2f3b30",275,1],["0x6f2f3c50",213,1],["0x6f2f3d30",213,1],["0x6f2f3e10",223,1],["0x6f2f3ef0",223,1],["0x6f2f3fd0",213,1],["0x6f2f40b0",213,1],["0x6f2f4190",297,1],["0x6f2f42c0",239,1],["0x6f2f43b0",268,1],["0x6f2f44c0",223,1],["0x6f2f45a0",213,1],["0x6f2f4680",213,1],["0x6f2f4760",275,1],["0x6f2f4880",213,1],["0x6f2f4960",227,1],["0x6f2f4a50",213,1],["0x6f2f4b30",213,1],["0x6f2f4c10",223,1],["0x6f2f4cf0",213,1],["0x6f2f4dd0",279,1],["0x6f2f4ef0",213,1],["0x6f2f4fd0",213,1],["0x6f2f50b0",268,1],["0x6f2f51c0",279,1],["0x6f2f52e0",275,1],["0x6f2f5400",213,1],["0x6f2f54e0",213,1],["0x6f2f55c0",213,1],["0x6f2f56a0",213,1],["0x6f2f5780",268,1],["0x6f2f5890",239,1],["0x6f2f5980",268,1],["0x6f2f5a90",213,1],["0x6f2f5b70",275,1],["0x6f2f5c90",268,1],["0x6f2f5da0",213,1],["0x6f2f5e80",213,1],["0x6f2f5f60",275,1],["0x6f2f6080",268,1],["0x6f2f6190",239,1],["0x6f2f6280",348,1],["0x6f2f63e0",239,1],["0x6f2f64d0",246,1],["0x6f2f65d0",213,1],["0x6f2f66b0",213,1],["0x6f2f6790",213,1],["0x6f2f6870",213,1],["0x6f2f6950",213,1],["0x6f2f6a30",275,1],["0x6f2f6b50",239,1],["0x6f2f6c40",268,1],["0x6f2f6d50",282,1],["0x6f2f6e70",213,1],["0x6f2f6f50",296,1],["0x6f2f7080",282,1],["0x6f2f71a0",296,1],["0x6f2f72d0",282,1],["0x6f2f73f0",213,1],["0x6f2f74d0",213,1],["0x6f2f75b0",213,1],["0x6f2f7690",213,1],["0x6f2f7770",219,1],["0x6f2f7850",213,1],["0x6f2f7930",266,1],["0x6f2f7a40",213,1],["0x6f2f7b20",239,1],["0x6f2f7c10",239,1],["0x6f2f7d00",227,1],["0x6f2f7df0",219,1],["0x6f2f7ed0",213,1],["0x6f2f7fb0",213,1],["0x6f2f8090",213,1],["0x6f2f8170",213,1],["0x6f2f8250",213,1],["0x6f2f8330",213,1],["0x6f2f8410",213,1],["0x6f2f84f0",213,1],["0x6f2f85d0",213,1],["0x6f2f86b0",223,1],["0x6f2f8790",262,1],["0x6f2f88a0",213,1],["0x6f2f8980",213,1],["0x6f2f8a60",213,1],["0x6f2f8b40",262,1],["0x6f2f8c50",219,1],["0x6f2f8d30",213,1],["0x6f2f8e10",300,1],["0x6f2f8f40",271,1],["0x6f307b50",7225,1],["0x6f30b460",177,1],["0x6f30ff00",1148,3],["0x6f310380",854,1],["0x6f3106e0",161,1]],"null_host_stations":0},"base_055c90_total":319,"base_055c90_net5":[["0x6f3020e4","0x6f3020b0"],["0x6f3020f3","0x6f3020b0"],["0x6f302463","0x6f302460"],["0x6f30c458","0x6f30c410"],["0x6f311a2a","0x6f3119c0"]]},"zeroref":{"0x6f302460":{"e8":0,"e9":0,"dwords":[]},"0x6f30c410":{"e8":0,"e9":0,"dwords":[]}},"vtslots":{"0x6f95651c":["0x6f031fb0","0x6f055f10","0x6f056af0","0x6f021bb0","0x6f0562e0","0x6f056300"],"0x6f986ff4":["0x6f031fb0","0x6f306d70","0x6f056af0","0x6f30fee0","0x6f0562e0","0x6f056300"],"0x6f987010":["0x6f306ba0","0x6fa853ec","0x6f30ca60","0x6f30cba0","0x6f304cb0","0x6f3079b0"],"after_cbobs":"0x6fa85354","after_cnetobs":"0x6fa85434","tail_6f956534_8":["0x0","0x7f800000"]},"count_stations":[["0x6f26fee6","inc dword ptr [eax + 0x10]","f4_s1add_26fb60"],["0x6f274936","dec dword ptr [edx + 0x10]","f4_s2rem_2748e0"],["0x6f27189b","mov dword ptr [esi + 0x10], 0","f4_s3clr_271890"]],"field_catalog":{"f4_s1add_26fb60":[["0x6f26fbb0","mov eax, dword ptr [ebx + 0xc]"],["0x6f26fbb7","cmp ecx, dword ptr [eax + 8]"],["0x6f26fbbc","mov eax, dword ptr [eax + 4]"],["0x6f26fbcd","mov ebx, dword ptr [ebx + 0xc]"],["0x6f26fbe0","mov esi, dword ptr [ebx + 8]"],["0x6f26fbe7","inc dword ptr [esi + 4]"],["0x6f26fbf4","mov edi, dword ptr [esi + 0xc]"],["0x6f26fc05","mov eax, dword ptr [edx + 0xc]"],["0x6f26fc19","dec dword ptr [esi + 4]"],["0x6f26fc1e","mov eax, dword ptr [esi]"],["0x6f26fc22","call dword ptr [eax]"],["0x6f26fc2a","mov ebx, dword ptr [ebx + 4]"],["0x6f26fc4f","mov edi, dword ptr [esi + 0xc]"],["0x6f26fc69","mov eax, dword ptr [edx + 0xc]"],["0x6f26fc78","cmp eax, dword ptr [esi + 0x10]"],["0x6f26fc8c","cmp dword ptr [ecx + 0xc], 0x2b61676c"],["0x6f26fcbb","cmp dword ptr [ecx + 0xc], edi"],["0x6f26fce2","mov dword ptr [edi], 0"],["0x6f26fce8","mov dword ptr [edi + 4], 0"],["0x6f26fcef","mov dword ptr [edi + 8], 0"],["0x6f26fd08","mov eax, dword ptr [edx]"],["0x6f26fd0e","mov ecx, dword ptr [edx + 4]"],["0x6f26fd1c","mov ecx, dword ptr [edx]"],["0x6f26fd20","sub eax, dword ptr [ecx + 4]"],["0x6f26fd28","mov eax, dword ptr [edx]"],["0x6f26fd2a","mov dword ptr [ecx], eax"],["0x6f26fd2c","mov ecx, dword ptr [edx]"],["0x6f26fd2e","mov eax, dword ptr [edx + 4]"],["0x6f26fd31","mov dword ptr [ecx + 4], eax"],["0x6f26fd34","mov dword ptr [edx], 0"],["0x6f26fd3a","mov dword ptr [edx + 4], 0"],["0x6f26fd41","mov ecx, dword ptr [ebx]"],["0x6f26fd43","mov dword ptr [edx], ecx"],["0x6f26fd4c","mov eax, dword ptr [ecx + 4]"],["0x6f26fd4f","mov dword ptr [edx + 4], eax"],["0x6f26fd52","mov dword ptr [ecx + 4], edi"],["0x6f26fd55","mov dword ptr [ebx], edx"],["0x6f26fd57","dec dword ptr [esi + 4]"],["0x6f26fd5c","mov eax, dword ptr [esi]"],["0x6f26fd60","call dword ptr [eax]"],["0x6f26fd95","mov dword ptr [edi], 0"],["0x6f26fd9b","mov dword ptr [edi + 4], 0"],["0x6f26fda2","mov dword ptr [edi + 8], 0"],["0x6f26fdbd","lea edx, [ebx + 8]"],["0x6f26fdc0","mov esi, dword ptr [edx]"],["0x6f26fdc6","mov ecx, dword ptr [edx + 4]"],["0x6f26fdd3","sub eax, dword ptr [esi + 4]"],["0x6f26fdd8","mov dword ptr [ecx], esi"],["0x6f26fdda","mov ecx, dword ptr [edx]"],["0x6f26fddc","mov eax, dword ptr [edx + 4]"],["0x6f26fddf","mov dword ptr [ecx + 4], eax"],["0x6f26fde2","mov dword ptr [edx], 0"],["0x6f26fde8","mov dword ptr [edx + 4], 0"],["0x6f26fdef","lea esi, [ebx + 8]"],["0x6f26fdf2","mov dword ptr [edx], esi"],["0x6f26fdf4","mov eax, dword ptr [esi + 4]"],["0x6f26fdf7","mov dword ptr [edx + 4], eax"],["0x6f26fdfa","mov ecx, dword ptr [esi + 4]"],["0x6f26fdfd","mov ebx, dword ptr [ebx + 4]"],["0x6f26fe0c","mov eax, dword ptr [esi]"],["0x6f26fe10","sub ebx, dword ptr [eax + 4]"],["0x6f26fe15","mov dword ptr [ecx], edx"],["0x6f26fe17","mov dword ptr [esi + 4], edi"],["0x6f26fe3b","mov dword ptr [edi], 0"],["0x6f26fe41","mov dword ptr [edi + 4], 0"],["0x6f26fe48","mov dword ptr [edi + 8], 0"],["0x6f26fe60","lea edx, [ebx + 8]"],["0x6f26fe63","mov esi, dword ptr [edx]"],["0x6f26fe69","mov ecx, dword ptr [edx + 4]"],["0x6f26fe76","sub eax, dword ptr [esi + 4]"],["0x6f26fe7b","mov dword ptr [ecx], esi"],["0x6f26fe7d","mov ecx, dword ptr [edx]"],["0x6f26fe7f","mov eax, dword ptr [edx + 4]"],["0x6f26fe82","mov dword ptr [ecx + 4], eax"],["0x6f26fe85","mov dword ptr [edx], 0"],["0x6f26fe8b","mov dword ptr [edx + 4], 0"],["0x6f26fe92","mov ecx, dword ptr [ebx + 8]"],["0x6f26fe95","mov dword ptr [edx], ecx"],["0x6f26fe97","mov eax, dword ptr [ecx + 4]"],["0x6f26fe9a","mov dword ptr [edx + 4], eax"],["0x6f26fe9d","mov dword ptr [ecx + 4], edi"],["0x6f26fea0","mov dword ptr [ebx + 8], edx"],["0x6f26feaf","mov edx, dword ptr [ebx]"],["0x6f26febd","mov ecx, dword ptr [edi + 8]"],["0x6f26fed0","dec dword ptr [ecx + 4]"],["0x6f26fed5","mov eax, dword ptr [ecx]"],["0x6f26fed7","call dword ptr [eax]"],["0x6f26fedd","inc dword ptr [ebx + 4]"],["0x6f26fee0","mov dword ptr [edi + 8], esi"],["0x6f26fee6","inc dword ptr [eax + 0x10]"]],"f4_s2rem_2748e0":[["0x6f274906","mov esi, dword ptr [edx + 0xc]"],["0x6f274913","cmp ecx, dword ptr [esi + 8]"],["0x6f274918","mov esi, dword ptr [esi + 4]"],["0x6f274936","dec dword ptr [edx + 0x10]"],["0x6f274939","mov ecx, dword ptr [esi + 8]"],["0x6f274947","dec dword ptr [ecx + 4]"],["0x6f27494c","mov eax, dword ptr [ecx]"],["0x6f27494e","call dword ptr [eax]"],["0x6f274950","mov edx, dword ptr [esi]"],["0x6f274956","mov ecx, dword ptr [esi + 4]"],["0x6f274963","sub eax, dword ptr [edx + 4]"],["0x6f274968","mov dword ptr [ecx], edx"],["0x6f27496a","mov ecx, dword ptr [esi]"],["0x6f27496c","mov eax, dword ptr [esi + 4]"],["0x6f27496f","mov dword ptr [ecx + 4], eax"],["0x6f274972","mov dword ptr [esi], 0"],["0x6f274978","mov dword ptr [esi + 4], 0"]],"f4_s3clr_271890":[["0x6f271893","lea ecx, [esi + 4]"],["0x6f27189b","mov dword ptr [esi + 0x10], 0"]],"f4_drain_2717f0":[["0x6f271817","mov esi, dword ptr [edi + 8]"],["0x6f271821","mov ecx, dword ptr [esi + 8]"],["0x6f27182f","dec dword ptr [ecx + 4]"],["0x6f271834","mov eax, dword ptr [ecx]"],["0x6f271836","call dword ptr [eax]"],["0x6f271838","mov edx, dword ptr [esi]"],["0x6f271845","mov ecx, dword ptr [esi + 4]"],["0x6f271852","sub eax, dword ptr [edx + 4]"],["0x6f271857","mov dword ptr [ecx], edx"],["0x6f271859","mov ecx, dword ptr [esi]"],["0x6f27185b","mov eax, dword ptr [esi + 4]"],["0x6f27185e","mov dword ptr [ecx + 4], eax"],["0x6f271861","mov dword ptr [esi], 0"],["0x6f271867","mov dword ptr [esi + 4], 0"]],"f4_drain2_22e580":[["0x6f22e584","mov eax, dword ptr [edi + 8]"],["0x6f22e58b","mov esi, dword ptr [eax]"],["0x6f22e591","mov edx, dword ptr [eax + 4]"],["0x6f22e59e","sub ecx, dword ptr [esi + 4]"],["0x6f22e5a3","mov dword ptr [edx], esi"],["0x6f22e5a5","mov edx, dword ptr [eax]"],["0x6f22e5a7","mov ecx, dword ptr [eax + 4]"],["0x6f22e5aa","mov dword ptr [edx + 4], ecx"],["0x6f22e5ad","mov dword ptr [eax], 0"],["0x6f22e5b3","mov dword ptr [eax + 4], 0"]]},"regwrap3551":{"start":"0x6f3551a0","end":"0x6f355206","bytes":102,"count":28,"boundary":"ret+cc(10)","reg_stations":[["0x6f3551b2","call 0x6f30ed20"],["0x6f3551c5","call 0x6f30ed20"],["0x6f3551d8","call 0x6f30ed20"]],"unreg_stations":[["0x6f3551de","call 0x6f30f9a0"],["0x6f3551ef","call 0x6f30f9a0"],["0x6f355200","call 0x6f30f9a0"]]}}''')

lines = []


def A(t):
    lines.append(t)


check("S0 Game.dll sha256 门", dll_sha == P["dll_sha"])
A("SLOT5DEEP G0 identity＝Game.dll sha256 " + dll_sha[:16] + "…0c3a（动前实跑一致）＝R591 沿留③④⑤（观察者挂接站 record+4/+0x10 写站与四体上溯／CUnitSet 全布局读站域／302460/30c410 表项驱动通道判零）")

# ---------- G1 体界（19 体） ----------
A("")
A("== G1 体界 ==")
BOD = {}
ORDER = [
    ("f3_ctor_3020b0", True),
    ("f3_elemctor_302160", True),
    ("f3_elemdtor_303fb0", True),
    ("f3_fire_30ada0", True),
    ("f3_boottail_30e540", True),
    ("f3_slot8_30fb20", True),
    ("f3_lazy_2ff190", True),
    ("f3_xctor_301c60", True),
    ("f3_cnetdata_3011e0", True),
    ("f3_regwrap_30ed20", True),
    ("f3_modearm_356480", False),
    ("f4_s0del_209240", True),
    ("f4_s1add_26fb60", True),
    ("f4_s2rem_2748e0", True),
    ("f4_s3clr_271890", True),
    ("f4_drain_2717f0", True),
    ("f4_drain2_22e580", True),
    ("f5_302460", True),
    ("f5_30c410", True),
    ("base_055c90", True),
]
for name, want_seq in ORDER:
    pb = P["bodies"][name]
    va = int(pb["start"], 16)
    ins, ext, note = walk(va)
    s, e = ext
    sha = hashlib.sha256(rd(s, e - s)).hexdigest()
    seq = [[hex(a), t] for a, n, t in ins]
    ok = hex(s) == pb["start"] and hex(e) == pb["end"] and e - s == pb["bytes"] and len(ins) == pb["count"] and sha == pb["sha"] and note == pb["boundary"]
    if want_seq:
        ok = ok and seq == pb["seq"]
    extra = ""
    if "needles" in pb:
        sm = dict(seq)
        for st, tx in pb["needles"]:
            ok = ok and sm.get(st) == tx
        extra = f" needles {len(pb['needles'])}"
    check(f"G1 {name} {pb['start']}..{pb['end']} {pb['bytes']}B/{pb['count']} ins sha {pb['sha'][:16]}… boundary={pb['boundary']}{extra}", ok)
    BOD[name] = seq
    A(name + "＝[" + pb["start"] + "," + pb["end"] + ") " + str(pb["bytes"]) + "B/" + str(pb["count"]) + " ins sha " + pb["sha"] + " boundary=" + pb["boundary"])

# ---------- G2 挂接站（③） ----------
A("")
A("== G2 挂接站 record+4/+0x10（③） ==")
seq20 = BOD["f3_ctor_3020b0"]
sm = dict(seq20)
ok_pair = (
    sm.get("0x6f3020db") == "lea ecx, [ebx + 4]"
    and sm.get("0x6f3020e4") == "call 0x6f055c90"
    and sm.get("0x6f3020e9") == "lea ecx, [ebx + 0x10]"
    and sm.get("0x6f3020f3") == "call 0x6f055c90"
)
check("G2 内联构造对（0x6f3020db lea ecx,[ebx+4]→站 0x6f3020e4 call 0x6f055c90＋0x6f3020e9 lea ecx,[ebx+0x10]→站 0x6f3020f3 call 0x6f055c90）＝record+4/+0x10 唯一写站（vt write 0x6f3020de R591 join）", ok_pair)
check("G2 两构造站 0x6f3020e4/0x6f3020f3＝record+4/+0x10 唯一写站（vt write 0x6f3020de 在档 join）", ok_pair)
check(
    "G2 深度域预置（inc [ebx+8] 站 0x6f30212a＋inc [ebx+0x14] 站 0x6f30212f＝slot5 走查深度对合）",
    sm.get("0x6f30212a") == "inc dword ptr [ebx + 8]" and sm.get("0x6f30212f") == "inc dword ptr [ebx + 0x14]",
)
check(
    "G2 base_055c90 形（[ecx]=0x6f95651c＋+4/+8 零清＝23B/5 ret+cc(9)）",
    BOD["base_055c90"] == P["bodies"]["base_055c90"]["seq"] and any(t == "mov dword ptr [ecx], 0x6f95651c" for _, t in BOD["base_055c90"]),
)
seqada = BOD["f3_fire_30ada0"]
sma = dict(seqada)
check(
    "G2 fire 终端纯读形（lea ecx,[edi+4]→call [eax+0x10]＋lea ecx,[edi+0x10]→call [edx+0x10]＝内联 thiscall·cmovne OR 累积）",
    sma.get("0x6f30adac") == "mov eax, dword ptr [edi + 4]"
    and sma.get("0x6f30adaf") in ("lea ecx, dword ptr [edi + 4]", "lea ecx, [edi + 4]")
    and sma.get("0x6f30adb2") == "call dword ptr [eax + 0x10]"
    and sma.get("0x6f30adb5") == "mov edx, dword ptr [edi + 0x10]"
    and sma.get("0x6f30adc5") in ("lea ecx, dword ptr [edi + 0x10]", "lea ecx, [edi + 0x10]")
    and sma.get("0x6f30adc8") == "call dword ptr [edx + 0x10]"
    and sma.get("0x6f30adc2") == "cmovne ebx, ecx"
    and sma.get("0x6f30add3") == "cmovne ebx, eax",
)

# ---------- G3 上溯 caller 谱（③） ----------
A("")
A("== G3 四体上溯＝会话构造族 caller 谱（③） ==")
C = P["census"]


def got_callers(t, fixup=None):
    return caller_list(t, fixup)


FX = {0x6F3551B2: 0x6F3551A0, 0x6F3551C5: 0x6F3551A0, 0x6F3551D8: 0x6F3551A0}
censuses = [
    ("cnetdata_3011e0", 0x6F3011E0, None),
    ("slot8_30fb20", 0x6F30FB20, None),
    ("boottail_30e540", 0x6F30E540, None),
    ("lazy_2ff190", 0x6F2FF190, None),
    ("elemctor_302160", 0x6F302160, None),
    ("elemdtor_303fb0", 0x6F303FB0, None),
    ("ctor_3020b0", 0x6F3020B0, None),
    ("xctor_301c60", 0x6F301C60, None),
    ("modearm_356480", 0x6F356480, None),
    ("armhost_6f1c5bb0", 0x6F1C5BB0, None),
    ("armwrap_6f1f7e20", 0x6F1F7E20, None),
    ("f4_s0del_209240", 0x6F209240, None),
    ("f4_s1add_26fb60", 0x6F26FB60, None),
    ("f4_s2rem_2748e0", 0x6F2748E0, None),
    ("f4_s3clr_271890", 0x6F271890, None),
    ("f4_drain_2717f0", 0x6F2717F0, None),
    ("f4_drain2_22e580", 0x6F22E580, None),
]
ok_all = True
for nm, t, fx in censuses:
    got = got_callers(t, fx)
    if got != C[nm]:
        ok_all = False
        print(f"  [census mismatch] {nm}: got {got} want {C[nm]}")
check("G3 caller 谱 17 体全对拍（3011e0←2·30fb20←30e540·30e540←0x6f0280e0〔boot 零 caller〕·2ff190/302160/303fb0 零 E8＝eh_vector/thunk 驱动·3020b0←302160·301c60←3012f0∈3011e0·356480←{6f1c5bb0,6f1f7e20}·f4 槽域五体）", ok_all)
got20 = got_callers(0x6F30ED20, FX)
check("G3 30ed20 caller 恰 25 站（含 0x6f3551a0 三站 e0231:185 join 归容＋host=None 2 站登记）", got20 == C["regwrap_30ed20"] and len(got20) == 25)
fb = C["fire_30ada0"]
fsites = e8c(0x6F30ADA0)
fhosts = []
for s in fsites:
    h = host_of(s)
    fhosts.append((s, h["host"] if h else None, h["bytes"] if h else None))
uq = {}
for s, h, b in fhosts:
    uq.setdefault(h, set()).add(s)
stub_hosts = [h for h in uq if h is not None and next(x for x in fhosts if x[1] == h)[2] == 59]
big_hosts = sorted(h for h in uq if h is not None and next(x for x in fhosts if x[1] == h)[2] != 59)
big_pin = [[hex(h), next(x[2] for x in fhosts if x[1] == h), len(uq[h])] for h in big_hosts]
check(
    f"G3 fire 终端 0x6f30ada0 caller 谱＝站 {len(fsites)}/宿主 {len(uq)}（59B 桩宿主 {len(stub_hosts)}·大体宿主 {len(big_hosts)}·null 站 {len(uq.get(None, ()))}）",
    len(fsites) == fb["stations"] and len(uq) == fb["unique_hosts"] and len(stub_hosts) == fb["stub59_hosts"] and sum(len(uq[h]) for h in stub_hosts) == fb["stub59_stations"] and big_pin == fb["big_hosts"] and len(uq.get(None, ())) == fb["null_host_stations"],
)
A(f"fire 0x6f30ada0 caller 谱＝E8 站 {fb['stations']}/宿主 {fb['unique_hosts']}＝59B 桩族 {fb['stub59_hosts']} 宿主 {fb['stub59_stations']} 站＋大体宿主族 {len(fb['big_hosts'])} 体＋null 站 {fb['null_host_stations']}；大体清单＝" + "；".join(f"{h} {b}B×{n}站" for h, b, n in fb["big_hosts"]))
t90 = e8c(0x6F055C90)
net5 = [s for s in t90 if s in (0x6F3020E4, 0x6F3020F3, 0x6F302463, 0x6F30C458, 0x6F311A2A)]
check("G3 6f055c90 caller 普查恰 319 站＋net 域五站全谱", len(t90) == C["base_055c90_total"] and [[hex(s), hex(host_of(s)["host"])] for s in net5] == C["base_055c90_net5"])

# ---------- G4 zeroref（⑤） ----------
A("")
A("== G5 302460/30c410 全镜像引用判零（⑤） ==")
for tgt in (0x6F302460, 0x6F30C410):
    pat = struct.pack("<I", tgt)
    hits = []
    for nm, sva, v, raw, rs in secs:
        blob = data[raw : raw + rs]
        q = 0
        while True:
            j = blob.find(pat, q)
            if j < 0:
                break
            q = j + 1
            hits.append([nm, hex(sva + j)])
    z = P["zeroref"][hex(tgt)]
    check(f"G5 {hex(tgt)} E8={z['e8']} E9={z['e9']}＋全节区 imm32 dword 恰 {len(z['dwords'])}＝零静态引用", len(e8c(tgt)) == z["e8"] and len(e9c(tgt)) == z["e9"] and hits == z["dwords"] and len(hits) == 0)

# ---------- G5 vt 形态 ----------
A("")
A("== G6 vt 形态（⑤/③共用） ==")
V = P["vtslots"]
for vt in ("0x6f95651c", "0x6f986ff4", "0x6f987010"):
    slots = [hex(x) for x in struct.unpack("<6I", rd(int(vt, 16), 24))]
    check(f"G6 vt {vt} slots[0..5]＝{slots}", slots == V[vt])
check("G6 连排边界（0x6f98700c=0x6f987010 CNetObserver vt·0x6f987028=0x6fa85434 次类 COL·0x6f95651c 表尾接浮点常量域）", hex(int.from_bytes(rd(0x6F98700C, 4), "little")) == V["after_cbobs"] and hex(int.from_bytes(rd(0x6F987028, 4), "little")) == V["after_cnetobs"] and [hex(x) for x in struct.unpack("<2I", rd(0x6F956534, 8))] == V["tail_6f956534_8"])

# ---------- G7 CUnitSet 布局读站域（④） ----------
A("")
A("== G7 CUnitSet 全布局读站域（④） ==")
cs = dict(BOD["f4_s1add_26fb60"])
cr = dict(BOD["f4_s2rem_2748e0"])
cc = dict(BOD["f4_s3clr_271890"])
check(
    "G7 计数域三站（slot1 inc [eax+0x10]@0x6f26fee6·slot2 dec [edx+0x10]@0x6f274936·slot3 mov 0@0x6f27189b）",
    cs.get("0x6f26fee6") == "inc dword ptr [eax + 0x10]" and cr.get("0x6f274936") == "dec dword ptr [edx + 0x10]" and cc.get("0x6f27189b") == "mov dword ptr [esi + 0x10], 0",
)
check("G7 slot1 'lga+' 门站（0x6f26fc8c cmp [ecx+0xc],0x2b61676c）＋slot2 节点 0xc 分配/释放 tag 0x6fb88774 在 SEQ", cs.get("0x6f26fc8c") == "cmp dword ptr [ecx + 0xc], 0x2b61676c" and any(t == "push 0x6fb88774" for _, t in BOD["f4_s1add_26fb60"]) and any(t == "push 0x6fb88774" for _, t in BOD["f4_s2rem_2748e0"]))
okc = True
for nm in ("f4_s1add_26fb60", "f4_s2rem_2748e0", "f4_s3clr_271890", "f4_drain_2717f0", "f4_drain2_22e580"):
    got = field_catalog(BOD[nm])
    if got != P["field_catalog"][nm]:
        okc = False
        print(f"  [catalog mismatch] {nm}: got {len(got)} want {len(P['field_catalog'][nm])}")
check("G7 disp≤0x10 读站目录五体全对拍（站数：" + "，".join(f"{nm}={len(P['field_catalog'][nm])}" for nm in ("f4_s1add_26fb60", "f4_s2rem_2748e0", "f4_s3clr_271890", "f4_drain_2717f0", "f4_drain2_22e580")) + "）", okc)

# ---------- G8 3551a0 join ----------
A("")
A("== G8 0x6f3551a0 帧键装卸体（e0231:185 join） ==")
ins, ext, note = walk(0x6F3551A0)
rg = P["regwrap3551"]
reg_st = [[hex(a), t] for a, n, t in ins if t == "call 0x6f30ed20"]
unreg_st = [[hex(a), t] for a, n, t in ins if t == "call 0x6f30f9a0"]
check(f"G8 3551a0 直走 {ext[1]-ext[0]}B/{len(ins)} ins {note}＝三注册站 30ed20×3＋三注销站 30f9a0×3", hex(ext[0]) == rg["start"] and hex(ext[1]) == rg["end"] and ext[1] - ext[0] == rg["bytes"] and len(ins) == rg["count"] and note == rg["boundary"] and reg_st == rg["reg_stations"] and unreg_st == rg["unreg_stations"])

# ---------- summary ----------
A("")
A("== 语义归判（业务名不发明·承既档域词） ==")
A("③挂接站＝record+4/+0x10 写站机读闭合＝CNetObserver 基构 FUN_6f3020b0 148B/49 体内**内联构造两 walk-host 子对象**（站 0x6f3020e4＝lea ecx,[ebx+4]→call 0x6f055c90·站 0x6f3020f3＝lea ecx,[ebx+0x10]→call 0x6f055c90·vt 写站 0x6f3020de R591 join）；0x6f055c90 23B/5＝`[ecx]=0x6f95651c;[ecx+4]=0;[ecx+8]=0`＝**子对象 vt＝基模式类 0x6f95651c**（6 槽 {slot1=0x6f055f10 dtor·slot2=0x6f056af0 注册体·slot3=0x6f021bb0·slot4/5=0x6f0562e0/0x6f056300 walk 对}·表尾接浮点常量域＝非 COL 连排）＝**勘正候选：观察者对类归属＝基模式类实例（无 RTTI 名）而非 CallbackObserver**（CallbackObserver vt 0x6f986ff4＝3119c0 经 0x6f30c180 哈希建的堆上包装节点·slot3=0x6f30fee0 thunk；两 vt slot2/4/5 三槽同函数＝EV3 注册/走查体系共用·R591 机器面 join 不变·类归属措辞精化登记不代改）；深度域＝构造期预置（inc [ebx+8]/[ebx+0x14] 站 0x6f30212a/0x6f30212f＝slot5 包装 `inc [this+4]` 深度对合）；外部安装站＝**零**（机读链：record 唯经 CNetData ctor 表内 eh_vector 构造＝e0231:455 join；fire 终端 0x6f30ada0 61B/25 全 SEQ＝纯读形 lea ecx,[edi+4]/[edi+0x10] 内联 thiscall→call [vt+0x10]＝slot4 walk 转发·返 OR 累积 cmovne ebx）")
A("③上溯＝会话构造族全链机读：boot 0x6f0280e0（948B·E8 caller 恰 0＝boot 表驱动形）→0x6f30e540（197B/58 boot 尾·E8 恰 1 站 0x6f028409·内含三连 0x6f057a90 通道注册 {5,0x6f30c8c0,1.0f}/{0x18,0x6f30b8c0,1.0f}/{0x19,0x6f306fd0,0}＋TLS 会话 [X+0x22c4] 4B 常量 0x656e5553 写站 0x6f30e5fb）→0x6f30fb20（141B/46 槽 8 记录构建：0x6f04efb0(0xd)→0x6f120628(0x23c8,tag 0x6f987f50,0x74,0)→call 0x6f3011e0→`[[esi+0x10]+8]=eax`·分配败支 [[esi+0x10]+8]=0）与 0x6f2ff190（129B/44 per-slot 惰性工厂：同形 `[X+idx*4]=eax`·E8 零＝36B thunk 间接·e0231:477 join）→CNetData ctor 0x6f3011e0（[0x6f3011e0,0x6f30153f) 863B/140 ret+cc(1)·caller 恰 2＝e0231:455 join·0x6f301216 push 0x304＋0x6f30122c call 0x6f771ab4 玩家记录表 join＋0x6f3012f0 call 0x6f301c60＝e0335 EV3 Q7 join）→元素 ctor 0x6f302160（282B/57·E8 零＝eh_vector 驱动·e0231:455 join）→基构 0x6f3020b0（挂接站）＝**会话构造族闭合**；注册包装 0x6f30ed20 53B/21 全 SEQ＝记录寻址式机读（`imul ecx,[ebp+0xc],0x304`＋`add ecx,8`＋`eax=[[session+0x10]+8]`＋`ecx+=eax`＝&CNetData+8+slot·0x304→call 0x6f3119c0〔E8 恰 1 站 0x6f30ed4a〕）＋caller 恰 25 站 22 宿主（0x6f3551a0 三站 0x6f3551b2/c5/d8＝e0231:185 帧键装卸注册/注销对逐字 join〔本窗直走包含复核 102B/28·三 0x6f30f9a0 注销站同体〕＋host=None 2 站 0x6f25397e/0x6f28506f 登记）；0x6f356480 1133B/262 ret+cc(3)（EV4 模式进出臂 join 站 0x6f3564db call 0x6f34ebd0 在档）caller 恰 2 {0x6f1c5f5a∈0x6f1c5bb0 1249B〔二跳 0x6f284a31∈0x6f2848d0 561B＝30ed20 宿主同体＝会话域汇合〕·0x6f1f7e43∈0x6f1f7e20 42B〔零 caller＝间接驱动〕}＝**R591③「上溯会话构造族＋挂接站写站」闭**")
A("④CUnitSet 全布局读站域＝vt 四槽全 SEQ＋drain 两体全 SEQ：{slot0=0x6f209240 43B/18 删除析构（call 0x6f26f3f0＋flag&1→0x6f1205ce tag 0x6f950b70·E8 零＝纯虚）｜slot1=0x6f26fb60 930B/318 加员（走 [+0xc] 链·'lga+' 门站 0x6f26fc8c·[+0x20]==0 门·[+0x30] 对·节点 0xcB 分配 tag 0x6fb88774·`inc [this+0x10]` 站 0x6f26fee6·尾 0x6f667470/0x6f02fbf0 TRefCnt 对·E8 恰 1 0x6f26fa48∈0x6f26fa00 349B）｜slot2=0x6f2748e0 197B/72 移除（走链比对 [ebp+8]·命中 `dec [edx+0x10]` 站 0x6f274936·TRefCnt 释放＋摘链＋节点释放·E8 零＝纯虚）｜slot3=0x6f271890 20B/7 清空（call 0x6f2717f0(&+4)＋[+0x10]=0 站 0x6f27189b·E8 恰 1 0x6f26f426∈0x6f26f3f0 R591 join）}＋drain {0x6f2717f0 143B/51 seamless（[edi+8] 门·逐节点 TRefCnt 释放＋摘链＋0x6f1205ce tag 0x6fb88774）·0x6f22e580 63B/27（同构·E8 恰 2 {0x6f204293∈0x6f204290 61B·0x6f26f42e∈0x6f26f3f0}）}＝布局域机读定谳 {+0 vt｜+4 drain 基址槽（独立 ctor 零清·dtor 族以 &X+4 为基经 2717f0/22e580）｜+8/+0xc 入侵式双链头对 {first 自环 &+8·last ~&+8 编码形}｜+0x10 元素计数（ctor 0/inc 0x6f26fee6/dec 0x6f274936/归零 0x6f27189b）}＋节点形 {+0/+4 编码 next/prev·+8 载荷 TRefCnt 句柄（dec [载荷+4]→归零 call [载荷 vt+0]）·节点体 0xcB 分配 tag 0x6fb88774}＝**R591④「全布局读站域」闭（读站＝vt 四槽域＋disp≤0x10 站目录五体在 PIN）**")
A("⑤302460/30c410 表项驱动通道＝**零通道翻案**：E8/E9 全 .text 恰 0＋全节区原始字节场（.text/.rdata/.data/_RDATA/.rsrc/.reloc）imm32 dword 恰 0〔两址同判〕＝**全镜像零静态引用**＝R591「表项驱动沿留」假设翻案为负（勘正候选登记：候选＝编译器残余未引用发射体）；两体全 SEQ {0x6f302460 46B/11（0x6f055c90→vt 0x6f986ff4 就地覆写形·+0xc..+0x18 零清·ret+cc(2)）·0x6f30c410 131B/38（0x6f04d150(-2,tag=TD 名串 0x6fb8c2fc,arg) 分配形·同覆写族·ret+cc(12)）}＝在链构造路径唯一＝0x6f3119c0（←0x6f30ed20·0x6f30c180 查建·EV2/EV3 既档）＋record 对＝0x6f055c90 基构（0x6f3020b0 内联）不经 0x6f302460；0x6f055c90 caller 普查恰 319 站＝net 域五站 {0x6f3020e4/0x6f3020f3（0x6f3020b0 record 对）·0x6f302463（0x6f302460）·0x6f30c458（0x6f30c410）·0x6f311a2a（0x6f3119c0）}；vt 形态 {0x6f986ff4 恰 6 槽（+0x18=0x6f987010 CNetObserver vt 连排·e0335 Q3 读法 join）·0x6f987010 恰 6 槽（+0x18=0x6fa85434 次类 COL 连排）·0x6f95651c 恰 6 槽（表尾浮点常量域）}＝**R591⑤「表项驱动通道」闭＝负定谳**")
A("")
A("== 沿留移交（R594 起·按需域窗） ==")
A("①fire 终端 0x6f30ada0 caller 逐宿主语义（本窗谱面＝59B 桩族＋大体宿主族清单在摘要·fire 发射域窗）②30ed20 host=None 2 站归容（0x6f25397e/0x6f28506f）③0x6f3119c0 own-body 全 SEQ（e0338「96 指令」既档述·extent 本窗未钉）④CUnitSet 节点载荷域业务名（tag 0x6fb88774 分配域·选集域窗）⑤0x6f356480 1133B 逐句（模式进出臂语义·域窗）⑥[vt+0x378] 槽体＝e0310 U-S7 维持⑦运行期件＝R585 UNPROVEN②③承原样（他机）")
A("")
A("== provenance ==")
A("探针 evidence/parsers/probe_e0335_slot5deep_ev.py（builder build_probe.py→PIN 机械注入·工作件 .local/battle-slot5deep-ev-r593/ 不入仓）＝" + str(PASS) + "/" + str(PASS + FAIL) + " SELF-CHECK")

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
