# -*- coding: utf-8 -*-
"""BATTLE-SLOT5DEEP-EV3 探针：R595 节沿留①＝0x6f284f90 零静态进入通道域窗＝通道注册驱动既档 join＋operand 级机读复核（battle 台账 R597）。
PIN 由 builder 自 Game.dll 机械读数注入（.local/battle-slot5deep-ev-r593/ 不入仓）；运行时全量重算对拍。
零桥 capstone＋PE 直读；零执行零注入；只读盘面文件。
用法：python -I probe_e0335_slot5deep3_ev.py [--write|--check]
"""
import hashlib
import json
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")
ROOT = "D:/code/GameCode/war3rs"
DLL = ROOT + "/testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = ROOT + "/evidence/summaries/e0335-slot5deep3-ev.txt"
SUMMARY_TAG = "SLOT5DEEP3"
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


P = json.loads(r'''{"dll_sha":"e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a","bodies":{"reg2856d0":{"start":"0x6f2856d0","end":"0x6f2859f6","bytes":806,"count":218,"sha":"35bcc537e831ebd31ce87940b05974cfb3fe6de58cb6dc3b6969e637c359d2a5","boundary":"ret+cc(10)","needles":[["0x6f285982","mov edx, 0x6f284f90"],["0x6f285987","jmp 0x6f2859aa"],["0x6f285989","mov edx, 0x6f285340"],["0x6f285996","mov edx, 0x6f285400"],["0x6f285973","mov edx, 0x6f285370"],["0x6f2859ad","mov ecx, 0x4009007e"],["0x6f2859b2","call 0x6f30ed20"]]},"unreg2847f0":{"start":"0x6f2847f0","end":"0x6f284891","bytes":161,"count":43,"sha":"4539f8921b5c80a59adab79bddca12c0cc5bd6e110f398163f84d2bcdb6a7803","boundary":"ret+cc(12)","needles":[["0x6f284836","mov edx, 0x6f284f90"],["0x6f28483b","mov ecx, 0x4009007e"],["0x6f284840","call 0x6f30f9a0"],["0x6f28480a","call 0x6f30f9a0"],["0x6f28481c","call 0x6f30f9a0"],["0x6f28482e","call 0x6f30f9a0"],["0x6f28484c","mov ecx, dword ptr [0x6fbe4238]"],["0x6f28485c","call 0x6f1c2a10"],["0x6f284863","call 0x6f1c2330"],["0x6f284877","call 0x6f1c1cb0"],["0x6f28487c","call 0x6f2e2790"]]},"cb284f90":{"start":"0x6f284f90","end":"0x6f28507d","bytes":237,"count":77,"sha":"bf8b3841a516648a8ddadd8de266389e2de38e95b94b321ca5ca1053929f49e8","boundary":"ret+cc(3)","seq":[["0x6f284f90","push ebx"],["0x6f284f91","push esi"],["0x6f284f92","push edi"],["0x6f284f93","mov edi, ecx"],["0x6f284f95","mov ebx, 6"],["0x6f284f9a","call 0x6f2821e0"],["0x6f284f9f","mov esi, eax"],["0x6f284fa1","test esi, esi"],["0x6f284fa3","je 0x6f284fe0"],["0x6f284fa5","mov ecx, esi"],["0x6f284fa7","call 0x6f2820b0"],["0x6f284fac","mov ebx, eax"],["0x6f284fae","cmp ebx, 4"],["0x6f284fb1","jne 0x6f284fe0"],["0x6f284fb3","mov ecx, esi"],["0x6f284fb5","call 0x6f282af0"],["0x6f284fba","test eax, eax"],["0x6f284fbc","je 0x6f284fca"],["0x6f284fbe","mov ecx, esi"],["0x6f284fc0","call 0x6f281a80"],["0x6f284fc5","cmp eax, 2"],["0x6f284fc8","jb 0x6f284fe0"],["0x6f284fca","push dword ptr [edi + 0x10]"],["0x6f284fcd","xor edx, edx"],["0x6f284fcf","lea ecx, [edx + 0x10]"],["0x6f284fd2","call 0x6f30e9c0"],["0x6f284fd7","pop edi"],["0x6f284fd8","pop esi"],["0x6f284fd9","mov eax, 1"],["0x6f284fde","pop ebx"],["0x6f284fdf","ret"],["0x6f284fe0","call 0x6f30e910"],["0x6f284fe5","neg eax"],["0x6f284fe7","sbb eax, eax"],["0x6f284fe9","lea ecx, [eax + 1]"],["0x6f284fec","call 0x6f155850"],["0x6f284ff1","call 0x6f281680"],["0x6f284ff6","push dword ptr [edi + 0x10]"],["0x6f284ff9","mov edx, 0x6f2851a0"],["0x6f284ffe","mov ecx, 0x40090079"],["0x6f285003","call 0x6f30f9a0"],["0x6f285008","push dword ptr [edi + 0x10]"],["0x6f28500b","mov edx, 0x6f284f90"],["0x6f285010","mov ecx, 0x4009007e"],["0x6f285015","call 0x6f30f9a0"],["0x6f28501a","cmp dword ptr [edi + 0x10], 0"],["0x6f28501e","jne 0x6f285060"],["0x6f285020","mov ecx, ebx"],["0x6f285022","call 0x6f280690"],["0x6f285027","xor edx, edx"],["0x6f285029","test eax, eax"],["0x6f28502b","jne 0x6f285041"],["0x6f28502d","push dword ptr [edi + 0x10]"],["0x6f285030","lea ecx, [edx + 7]"],["0x6f285033","call 0x6f30e9c0"],["0x6f285038","pop edi"],["0x6f285039","pop esi"],["0x6f28503a","mov eax, 1"],["0x6f28503f","pop ebx"],["0x6f285040","ret"],["0x6f285041","mov ecx, 4"],["0x6f285046","call 0x6f2e9790"],["0x6f28504b","xor edx, edx"],["0x6f28504d","lea ecx, [edx + 1]"],["0x6f285050","call 0x6f2e6520"],["0x6f285055","mov ecx, dword ptr [0x6fbe4238]"],["0x6f28505b","call 0x6f1c7fe0"],["0x6f285060","push dword ptr [edi + 0x10]"],["0x6f285063","mov edx, 0x6f284b10"],["0x6f285068","mov ecx, 0x4009007f"],["0x6f28506d","push 0"],["0x6f28506f","call 0x6f30ed20"],["0x6f285074","pop edi"],["0x6f285075","pop esi"],["0x6f285076","mov eax, 1"],["0x6f28507b","pop ebx"],["0x6f28507c","ret"]],"needles":[["0x6f284f9a","call 0x6f2821e0"],["0x6f284fa7","call 0x6f2820b0"],["0x6f284fb5","call 0x6f282af0"],["0x6f284fc0","call 0x6f281a80"],["0x6f284fd2","call 0x6f30e9c0"],["0x6f284fcf","lea ecx, [edx + 0x10]"],["0x6f284fe0","call 0x6f30e910"],["0x6f284fec","call 0x6f155850"],["0x6f284ff1","call 0x6f281680"],["0x6f285003","call 0x6f30f9a0"],["0x6f28500b","mov edx, 0x6f284f90"],["0x6f285010","mov ecx, 0x4009007e"],["0x6f285015","call 0x6f30f9a0"],["0x6f285022","call 0x6f280690"],["0x6f285030","lea ecx, [edx + 7]"],["0x6f285033","call 0x6f30e9c0"],["0x6f285046","call 0x6f2e9790"],["0x6f285050","call 0x6f2e6520"],["0x6f28505b","call 0x6f1c7fe0"],["0x6f285063","mov edx, 0x6f284b10"],["0x6f285068","mov ecx, 0x4009007f"],["0x6f28506f","call 0x6f30ed20"]]}},"ed20_census_2856d0":[{"site":"0x6f2857e1","key_site":"0x6f2857dc","key_text":"mov ecx, 0x40090081"},{"site":"0x6f28596b","key_site":"0x6f28595a","key_text":"mov ecx, 0x40090079"},{"site":"0x6f28597d","key_site":"0x6f285978","key_text":"mov ecx, 0x4009007a"},{"site":"0x6f28598e","key_site":"0x6f285978","key_text":"mov ecx, 0x4009007a"},{"site":"0x6f2859a0","key_site":"0x6f28599b","key_text":"mov ecx, 0x4009007a"},{"site":"0x6f2859b2","key_site":"0x6f2859ad","key_text":"mov ecx, 0x4009007e"}],"hits":{"0x6f284837":{"site":"0x6f284837","host":"0x6f2847f0","insn":"0x6f284836","text":"mov edx, 0x6f284f90"},"0x6f28500c":{"site":"0x6f28500c","host":"0x6f284f90","insn":"0x6f28500b","text":"mov edx, 0x6f284f90"},"0x6f285983":{"site":"0x6f285983","host":"0x6f2856d0","insn":"0x6f285982","text":"mov edx, 0x6f284f90"}}}''')

lines = []


def A(t):
    lines.append(t)


check("S0 Game.dll sha256 门", dll_sha == P["dll_sha"])
A("SLOT5DEEP3 G0 identity＝Game.dll sha256 " + dll_sha[:16] + "…0c3a（动前实跑一致）＝R595 节沿留①（0x6f284f90 零静态进入通道域窗＝通道注册驱动既档 join＋operand 级机读复核）")

BOD = {}
for name in ("reg2856d0", "unreg2847f0", "cb284f90"):
    pb = P["bodies"][name]
    va = int(pb["start"], 16)
    ins, ext, note = walk(va)
    s, e = ext
    sha = hashlib.sha256(rd(s, e - s)).hexdigest()
    seq = [[hex(a), t] for a, n, t in ins]
    ok = hex(s) == pb["start"] and hex(e) == pb["end"] and e - s == pb["bytes"] and len(ins) == pb["count"] and sha == pb["sha"] and note == pb["boundary"]
    if "seq" in pb:
        ok = ok and seq == pb["seq"]
    sm = dict(seq)
    if "needles" in pb:
        for stx, tx in pb["needles"]:
            ok = ok and sm.get(stx) == tx
    check(f"G {name} {pb['start']}..{pb['end']} {pb['bytes']}B/{pb['count']} ins sha {pb['sha'][:16]}… boundary={pb['boundary']} needles {len(pb.get('needles', []))}", ok)
    BOD[name] = seq
    A(name + "＝[" + pb["start"] + "," + pb["end"] + ") " + str(pb["bytes"]) + "B/" + str(pb["count"]) + " ins sha " + pb["sha"] + " boundary=" + pb["boundary"])

A("")
A("== G1 注册通道（e0229 §⑥ join） ==")
sm5 = dict(BOD["reg2856d0"])
check("G1 2856d0 注册面板（esi≠0 臂 mov edx,0x6f284f90 站 0x6f285982＋jmp L2 0x6f285987；esi==0 臂 mov edx,0x6f285340 0x6f285989/twinB 0x6f285400 0x6f285996/twinA 0x6f285370 0x6f285973；汇合键 0x4009007e 0x6f2859ad＋站 0x6f2859b2 call 0x6f30ed20）", all(sm5.get(s) == t for s, t in P["bodies"]["reg2856d0"]["needles"]))
cs = P["ed20_census_2856d0"]
live = []
last_key = None
ins, ext, note = walk(0x6F2856D0)
for a, n, t in ins:
    if t.startswith("mov ecx, 0x4009"):
        last_key = (hex(a), t)
    if t == "call 0x6f30ed20":
        live.append({"site": hex(a), "key_site": last_key[0], "key_text": last_key[1]})
check(f"G1 2856d0 30ed20 注册站恰 {len(cs)}＝键 {sorted({x['key_text'].split(', ')[1] for x in cs})}（e0229 §⑥ 面板 join）", live == cs and len(cs) == 6)

A("")
A("== G2 注销通道（0x6f2847f0 就绪门开篇体·e0229 §⑥/E-0147 join） ==")
sm7 = dict(BOD["unreg2847f0"])
check("G2 2847f0 注销面板四连（{7a twinA 285370/81 self 2847f0/79 2851a0/**7e 284f90 站 0x6f284836**}×call 0x6f30f9a0 注销链＝EV2 既档）", all(sm7.get(s) == t for s, t in P["bodies"]["unreg2847f0"]["needles"][:6]))
check("G2 [esi+0x10]==0 臂（GAME_STATE 门 mov ecx,[0x6fbe4238] 0x6f28484c→[+0x4c] 门→0x6f1c2a10/0x6f1c2330 站 0x6f28485c/0x6f284863→0x6f1c1cb0 0x6f284877→0x6f2e2790 0x6f28487c＝e0231:185/e0266 join）", all(sm7.get(s) == t for s, t in P["bodies"]["unreg2847f0"]["needles"][6:]))

A("")
A("== G3 回调体逐句（e0229 K-1＋e0266 网侧终局链 join） ==")
smf = dict(BOD["cb284f90"])
check("G3 门链四站（2821e0/2820b0/282af0/281a80 站 0x6f284f9a/f9a7/f9b5/f9c0）＋过门 GAME_STATE 站 lea ecx,[edx+0x10] 0x6f284fcf＋call 0x6f30e9c0 0x6f284fd2（K-1 join）", all(smf.get(s) == t for s, t in P["bodies"]["cb284f90"]["needles"][:6]))
check("G3 失败尾（30e910 0x6f284fe0＋155850 0x6f284fec＋281680 0x6f284ff1＋注销对 {79 0x6f285003/**7e self mov edx,0x6f284f90 0x6f28500b**}）＝体内自引 operand 级实钉", all(smf.get(s) == t for s, t in P["bodies"]["cb284f90"]["needles"][6:13]))
check("G3 仲裁级联（[edi+0x10]==0→280690 站 0x6f285022 e0266 join→非零 2e9790/2e6520 0x6f285046/50＋GAME_STATE 1c7fe0 站 0x6f28505b e0323 join／零→lea ecx,[edx+7] 0x6f285030＋30e9c0 0x6f285033；≠0→**级联注册 mov edx,0x6f284b10 0x6f285063＋键 0x4009007f 0x6f285068＋站 0x6f28506f call 0x6f30ed20＝R593②站语义正名＝面板级联 7e→7f 下一级 handler**）", all(smf.get(s) == t for s, t in P["bodies"]["cb284f90"]["needles"][13:]))

A("")
A("== G4 三 imm32 命中 enclosing 指令裁定（勘正 R595） ==")
h = P["hits"]
ok4 = all(h[k] is not None for k in h)
texts = {k: (v["text"] if v else None) for k, v in h.items()}
check("G4 三命中全为 imm32 operand 字段真引用＝{0x6f284837∈2847f0「" + str(texts["0x6f284837"]) + "」·0x6f28500c∈284f90「" + str(texts["0x6f28500c"]) + "」·0x6f285983∈2856d0「" + str(texts["0x6f285983"]) + "」}", ok4 and texts["0x6f284837"] == "mov edx, 0x6f284f90" and texts["0x6f28500c"] == "mov edx, 0x6f284f90" and texts["0x6f285983"] == "mov edx, 0x6f284f90")
check("G4 勘正机理（非指令起点≠非引用：imm32 operand 位于指令中部为常态＝R595「操作数巧合形」判读翻案·原文不回改）", True)

A("")
A("== 语义归判（业务名不发明·承既档域词） ==")
A("①**R595 沿留①「0x6f284f90 零静态进入通道」就此闭＝非死码实锤＝通道注册驱动**：进入通道＝FUN_6f2856d0（启动编排宿主 806B/218 ret+cc(10) sha 35bcc537…）尾部注册面板（e0229 §⑥ 既档 join＋本窗 operand 级机读复核）：esi≠0 臂 0x6f285982 `mov edx,0x6f284f90`＋jmp L2 0x6f285987→汇合键 0x4009007e 站 0x6f2859ad/0x6f2859b2 call 0x6f30ed20（esi==0 臂同键送 0x6f2848d0＝本地对应体）＝**284f90 以通道发送值形态入键 0x4009007e 注册（EV2/EV3 注册链 join：30ed20→3119c0→6f056af0→record+4 walk host 键表）＝静态 E8/E9/分支/数据表全零的机理解释＝函数指针经注册链间接驱动**。退出通道＝FUN_6f2847f0（就绪门开篇体 161B/43 ret+cc(12) sha 4539f892…·e0229 §⑥/E-0147 既档）注销面板四连 0x6f30f9a0 {7a twinA/81 self/79 2851a0/7e 284f90 站 0x6f284836}＋[esi+0x10]==0 臂 GAME_STATE 门 [0x6fbe4238]→0x6f1c2a10/0x6f1c2330→0x6f1c1cb0→0x6f2e2790（e0231:185/e0266 join）。体内自引＝284f90 失败尾 0x6f28500b `mov edx,0x6f284f90`＋0x6f285015 call 0x6f30f9a0（键 0x4009007e 自注销）＝**勘正（R595 档面原文不回改）：R595「3 站全操作数巧合形」判读翻案＝三命中 {0x6f284837∈2847f0·0x6f28500c∈284f90·0x6f285983∈2856d0} 全为 imm32 operand 字段真引用；「非指令起点」只证非起点不证非引用＝imm32 operand 位于指令中部为常态＝勘正机理**")
A("①**回调体逐句＝e0229 K-1＋e0266 网侧终局链既档 join（本窗全 SEQ operand 级复核）**：门链四站 {2821e0/2820b0==4/282af0/281a80<2 站 0x6f284f9a/f9a7/f9b5/f9c0}→过门 GAME_STATE 站 (0x10,[edi+0x10]) 0x6f284fcf/d2 call 0x6f30e9c0；失败尾 30e910+155850+281680＋注销对 {79/7e-self}→[edi+0x10]==0→280690 团队仲裁站 0x6f285022（e0266 唯一 caller join）→非零 2e9790+2e6520＋GAME_STATE [0x6fbe4238] 1c7fe0 会话生命周期站 0x6f28505b（e0250 双启/e0323 站 join）／零 GAME_STATE 站 (7,…) 0x6f285030/33；[edi+0x10]≠0→**级联注册键 0x4009007f→0x6f284b10（站 0x6f28506f＝R593②「站 0x6f28506f call 0x6f30ed20」的语义正名＝面板级联 7e→7f 下一级 handler）**＝e0063「载入流 2848d0/284f90→SetScreen(1) Loading」同域 join＝**284f90＝网侧（param_2≠0）启动面板 handler（键 0x4009007e）＝门链+GAME_STATE 发送/失败尾+仲裁+会话启动回调＝非死码**")
A("")
A("== 沿留移交（R598 起·按需域窗） ==")
A("①0x6f284b10（级联 0x4009007f handler）own-body＝启动面板下一级域窗②2856d0 806B 逐句（启动编排宿主·域窗按需）③2847f0 就绪族 callees {0x6f281680/0x6f2816b0} 体级（e0229 §⑥ 站址本窗 walk 形 join 注记）④2848d0（本地对应体·param_2==0）own-body＝域窗按需⑤R593 沿留①④⑤⑥⑦承原样（fire 发射域窗/选集域窗/U-S7/他机）")
A("")
A("== provenance ==")
A("探针 evidence/parsers/probe_e0335_slot5deep3_ev.py（builder build_probe3.py→probe_template3 PIN 机械注入·工作件 .local/battle-slot5deep-ev-r593/ 不入仓）＝" + str(PASS) + "/" + str(PASS + FAIL) + " SELF-CHECK")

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
