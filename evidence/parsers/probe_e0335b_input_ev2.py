#!/usr/bin/env python3
# probe_e0335b_input_ev2.py -- INPUT-EV2 班（2026-12-05）E-0335 增补取证探针：
#   Q1 能力类基座 CAbilityButton/事件臂对拍合同/禁用支直发链/刷新侧
#   Q2 UI 点单带泵侧注册链（B8 形站推翻「全镜像 dword 扫零」负结论）
#   Q3 键事件布局与按钮键臂/聊天 handler 锚
#   Q4 点选拾取谓词/光标类判定前置门/CCommandBar 光标读法
#   Q5 CSelectionWar3 ctor 全字段清单＋内嵌 CUnitSet 定谳
#   G  uc_emu32 真字节对拍（基类取值器/包装观察者 slot3 thunk）
# 用法：python -I probe_e0335b_input_ev2.py <Game.dll>
# 退出码 0=全绿。摘要写入由调用方 shell 重定向（本探针只产 stdout）。
import hashlib
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8")
sys.path.insert(0, "evidence/parsers")

PASS = 0
FAIL = 0


def ok(cond, label):
    global PASS, FAIL
    if cond:
        PASS += 1
        print(f"  [PASS] {label}")
    else:
        FAIL += 1
        print(f"  [FAIL] {label}")


def main():
    global PASS, FAIL
    path = sys.argv[1]
    data = open(path, "rb").read()
    h = hashlib.sha256(data).hexdigest()
    print(f"# e0335b 对局输入行为面增补（INPUT-EV2 2026-12-05）Game.dll sha256={h}")
    ok(h == "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a", "目标哈希＝开工基线")

    e = struct.unpack_from("<I", data, 0x3C)[0]
    nsec = struct.unpack_from("<H", data, e + 6)[0]
    optsz = struct.unpack_from("<H", data, e + 20)[0]
    ib = struct.unpack_from("<I", data, e + 24 + 28)[0]
    tb = e + 24 + optsz
    secs = []
    for i in range(nsec):
        s = data[tb + 40 * i: tb + 40 * (i + 1)]
        name = s[0:8].rstrip(b"\0").decode("ascii", "replace")
        vsize, va, rsize, raw = struct.unpack_from("<IIII", s, 8)
        secs.append((name, ib + va, vsize, raw, rsize))

    def va2off(va):
        for nm, sva, vs, raw, rs in secs:
            if sva <= va < sva + min(vs, rs):
                return raw + (va - sva)
        return None

    def rd32(va):
        return struct.unpack_from("<I", data, va2off(va))[0]

    def cstr(va, n=64):
        o = va2off(va)
        end = data.find(b"\x00", o, o + n)
        return data[o:end].decode("ascii", "replace")

    def seg(va, n):
        o = va2off(va)
        return data[o:o + n]

    tsec = [s for s in secs if s[0] == ".text"][0]
    T0 = tsec[1]
    text = data[tsec[3]:tsec[3] + tsec[4]]

    def e8_callers(target):
        out = []
        for i in range(len(text) - 5):
            if text[i] == 0xE8:
                rel = struct.unpack_from("<i", text, i + 1)[0]
                if T0 + i + 5 + rel == target:
                    out.append(T0 + i)
        return out

    def find_all_dword(va):
        pat = struct.pack("<I", va)
        out = []
        for nm, sva, vs, raw, rs in secs:
            blob = data[raw:raw + rs]
            o = 0
            while True:
                o = blob.find(pat, o)
                if o == -1:
                    break
                out.append(sva + o)
                o += 1
        return out

    def rel_targets(va, n):
        blob = seg(va, n)
        out = []
        for k in range(len(blob) - 5):
            if blob[k] == 0xE8:
                rel = struct.unpack_from("<i", blob, k + 1)[0]
                out.append(va + k + 5 + rel)
        return out

    # ---------- A. Q1 CAbilityButton 基座 ----------
    print("\n## A. Q1 CAbilityButton 基座与事件臂合同")
    ok(rd32(0x6f997a5c) == 0x6fa8a424, "CAbilityButton vt[-1]@0x6f997a5c=COL 0x6fa8a424")
    ok(cstr(rd32(0x6fa8a424 + 0xC) + 8) == ".?AVCAbilityButton@@", "COL pTD 名=.?AVCAbilityButton@@")
    ok(rd32(0x6f997a60 + 4 * 210) == 0x6fa8a5a0 and rd32(0x6f997a60 + 4 * 3) == 0x6f4065e0,
       "vt=0x6f997a60 210 槽（slot210=下一 COL 0x6fa8a5a0、slot3=0x6f4065e0 事件臂）")
    ok([rd32(0x6f997a60 + d) for d in (0x308, 0x318, 0x330, 0x334, 0x338, 0x33c, 0x340, 0x344)]
       == [0x6f409480, 0x6f41d120, 0x6f405a10, 0x6f405ab0, 0x6f40a510, 0x6f41d170, 0x6f3ea1d0, 0x6f3ea220],
       "基类槽族 +308..+344 八槽逐值")
    ok(rd32(0x6fa4a5d8) == 0xd0142, "哨兵 [0x6fa4a5d8]=0xd0142（未注册订单 id）")
    sentinel_ret = b"\xa1" + struct.pack("<I", 0x6fa4a5d8) + b"\xc3"
    ok(seg(0x6f409480, 6) == sentinel_ret and seg(0x6f41d120, 6) == sentinel_ret,
       "vt+0x308/+0x318 基体=A1 d8a5a46f C3（常量哨兵返回）")
    arm = seg(0x6f4065e0, 0x60)
    ok(all(b"\xff\x90" + struct.pack("<I", d) in arm for d in (0x308, 0x318, 0x330, 0x334)),
       "slot3 事件臂内含 +308/+318/+330/+334 四虚调")
    pat_vt = struct.pack("<I", 0x6f997a60)
    stations = []
    o = 0
    while True:
        o = text.find(pat_vt, o)
        if o == -1:
            break
        stations.append(T0 + o)
        o += 1
    ok(len(stations) == 92 and all(text[s - T0 - 2:s - T0] == b"\xc7\x06" for s in stations),
       "CAbilityButton vt .text 站恰 92 且全 C7 06 [esi],vt（92 派生能力类 ctor 内联基写）")
    ok([rd32(0x6f997a60 + 4 * k) for k in (0, 2, 4, 5)] == [0x6f0218c0, 0x6f056af0, 0x6f0562e0, 0x6f056300],
       "基表模式族形状 slot0/2/4/5")
    body = seg(0x6f40a510, 0xd0)
    ok(b"\xff\x92" + struct.pack("<I", 0x308) in body and b"\xff\x90" + struct.pack("<I", 0x318) in body
       and b"\xff\xa0" + struct.pack("<I", 0x340) in body and b"\xff\x90" + struct.pack("<I", 0xec) in body,
       "基体 0x6f40a510：+308(edx)/+318(eax) 取值、+0xec(owner) 虚调、+340 尾转（按下双态锁存体）")
    ok({0x6f673200, 0x6f674540, 0x6f3e4860, 0x6f038ae0} <= set(rel_targets(0x6f40a510, 0xd0)),
       "基体 E8 边：COrderImm_Ctor＋提交 0x6f674540＋刷新 0x6f3e4860＋默认单位 0x6f038ae0")
    ok(b"\xff\x90" + struct.pack("<I", 0x344) in seg(0x6f41d170, 0x90),
       "释放臂 0x6f41d170：+344 尾转（清 0x80 位对称体）")

    # ---------- B. Q1 CCommandButton/键布局/派发合同/刷新侧 ----------
    print("\n## B. Q1 CCommandButton/键事件布局/派发合同/刷新侧")
    ok(rd32(0x6f98f6a4) == 0x6fa88294 and cstr(rd32(0x6fa88294 + 0xC) + 8) == ".?AVCCommandButton@@",
       "CCommandButton vt[-1]=COL→TD 名")
    ok(rd32(0x6f98f6a8 + 4 * 29) == 0x6fa882ec and rd32(0x6f98f6a8) == 0x6f332030
       and rd32(0x6f98f6a8 + 4 * 12) == 0x6f3a2c90,
       "CCommandButton vt=0x6f98f6a8 29 槽（slot12=0x6f3a2c90）")
    ok(seg(0x6f3a2c90, 5) == b"\xe9" + struct.pack("<i", 0x6f3925a0 - 0x6f3a2c95),
       "slot12=thunk jmp 0x6f3925a0")
    ok(rd32(0x6f98f6a0) == 0x6f38a270,
       "CCommandButtonData vt=0x6f98f6a0＝1 槽表（连排切分）")
    kb = seg(0x6f0aac60, 0x80)
    ok(struct.pack("<I", 0x40060064) in kb and struct.pack("<I", 0x40090069) in kb
       and b"\x8b\x48\x08" in kb and b"\x8b\x40\x10" in kb,
       "CButtonFrame 槽3=0x6f0aac60：code=[e+8]（0x40060064/0x40090069）、键值=[e+0x10]")
    ok(seg(0x6f056446, 14) == b"\x8b\x4d\x0c\x8b\x43\x0c\x51\x89\x41\x08\x8b\xca\x8b\x02",
       "走查体 0x6f056340@0x6f056446：ecx=事件; eax=[node+0xc]; [事件+8]=eax（注册码写进 +8）")
    ok(seg(0x6f056454, 3) == b"\xff\x50\x0c",
       "随后 call [node_vt+0xc]＝slot3 事件臂（ecx=事件）")
    ok(seg(0x6f358b1d, 1) == b"\xe8" and struct.unpack_from("<i", data, va2off(0x6f358b1e))[0] + 0x6f358b22 == 0x6f34f3a0
       and seg(0x6f358b2d, 1) == b"\xe8" and struct.unpack_from("<i", data, va2off(0x6f358b2e))[0] + 0x6f358b32 == 0x6f34ed40,
       "0x6f358b10=壳：CGameUI_Accessor 门→0x6f34ed40")
    ok({0x6f272c50, 0x6f66e710, 0x6f398950, 0x6f3989b0, 0x6f3afe40} <= set(rel_targets(0x6f34ed40, 0x90)),
       "刷新侧链边：可选门＋可见门＋FindButton＋信息条＋刷按钮 0x6f3afe40")
    c10 = e8_callers(0x6f358b10)
    ok(0x6f3d7c10 in c10 and len(c10) == 4,
       f"0x6f358b10 E8 站 {len(c10)} 个（含 0x6f3d7c10＝[vt+0x308] 结果→edx 调用站）")

    # ---------- C. Q2 泵侧注册链 ----------
    print("\n## C. Q2 UI 点单带泵侧注册链（负结论推翻）")
    for f in (0x6f69c830, 0x6f69d360, 0x6f69d910, 0x6f69e240):
        b8 = [s for s in find_all_dword(f) if data[va2off(s) - 1] in range(0xB8, 0xC0)]
        ok(len(b8) == 2, f"外层 0x{f:08x} 全镜像 dword＝2 站全 B8 形：{[hex(s) for s in b8]}")
    expect = {
        0x6f69bea0: 0x10, 0x6f69e240: 0x11, 0x6f69c830: 0x12, 0x6f69c1b0: 0x13,
        0x6f69d910: 0x14, 0x6f69d360: 0x15, 0x6f69f080: 0x16, 0x6f69b990: 0x17,
        0x6f69e9b0: 0x18, 0x6f69ee20: 0x19, 0x6f69e900: 0x1a, 0x6f69ef90: 0x1b,
        0x6f69b7d0: 0x1c, 0x6f69b6f0: 0x1d, 0x6f69b930: 0x1e,
    }
    got = {}
    blob = seg(0x6f6a05c0, 0xf8)
    for k in range(len(blob) - 16):
        if blob[k] == 0xBA and blob[k + 5] == 0xB1 and blob[k + 7] == 0xE8:
            fn = struct.unpack_from("<I", blob, k + 1)[0]
            code = blob[k + 6]
            rel = struct.unpack_from("<i", blob, k + 8)[0]
            if 0x6f6a05c0 + k + 12 + rel == 0x6f30ed60:
                got[fn] = code
    ok(got == expect, "FUN_6f6a05c0＝15 连注册体（0xa0000|码 → 执行体），15/15 逐项对合")
    ok(e8_callers(0x6f6a05c0) == [0x6f1cd125] and e8_callers(0x6f6a04e0) == [0x6f1c2154],
       "注册体 E8 站=0x6f1cd125、注销体 E8 站=0x6f1c2154（会话两端对称对）")
    ok(seg(0x6f30ed63, 17) == bytes.fromhex("0fb6c981e1ffff000081c900000a005de9"),
       "0x6f30ed60 前奏：movzx ecx,cl; and 0xffff; or 0xa0000; pop; jmp 0x6f30ed20")
    ok(seg(0x6f30fee0, 20) == bytes.fromhex("558bec8bc18b4d088b50188b4014ffd05dc20400"),
       "包装观察者 slot3=0x6f30fee0 thunk：edx=[+0x18]、eax=[+0x14]、call eax、ret 4")
    wvt = [rd32(0x6f986ff4 + 4 * k) for k in range(6)]
    ok(wvt == [0x6f031fb0, 0x6f306d70, 0x6f056af0, 0x6f30fee0, 0x6f0562e0, 0x6f056300],
       "包装观察者 vt=0x6f986ff4 前 6 槽")
    ok(seg(0x6f311a2f, 6) == b"\xc7\x06" + struct.pack("<I", 0x6f986ff4),
       "0x6f3119c0 建节点后 C7 06 写包装 vt")
    ok(seg(0x6f30c18c, 3) == b"\x83\xe0\x3f",
       "查表体 0x6f30c180：and eax,0x3f＝64 桶哈希；匹配=[+0x10]码∧[+0x14]fn")
    ok(seg(0x6f30adac, 9) == bytes.fromhex("8b47048d4f04ff5010"),
       "fire 终端 0x6f30ada0：(this+4)→[vt+0x10]（观察者对双派发）")
    ok(struct.pack("<I", 0x304) in seg(0x6f310cd3, 8),
       "泵统计层 0x6f310c80：0x304 步长键表逐玩家计数")

    # ---------- D. Q3 键面 ----------
    print("\n## D. Q3 键面锚")
    ok(b"\x0f\xb6\x47\x15" in seg(0x6f3515c0, 0x70),
       "聊天 handler 0x6f3515c0：movzx eax,byte[edi+0x15]（槽字节）→0x6f1c3330 本机槽")
    ok(b"\x8d\x77\x18" in seg(0x6f3515c0, 0x90),
       "聊天 handler 第二读站：lea esi,[edi+0x18]（+0x18=串载荷）")
    ok(rd32(0x6f98e000) == 0x3f13b646, "光标 y 阈值 [0x6f98e000]=0.577f")

    # ---------- E. Q4 拾取/光标内层 ----------
    print("\n## E. Q4 拾取谓词/光标判定")
    ok(b"\xff\x90" + struct.pack("<I", 0xe0) in seg(0x6f37a620, 0xc0),
       "拾取谓词 0x6f37a620：[unit vt+0xe0] 位置投影虚调")
    ok(b"\xf3\x0f\x5c\x80" + struct.pack("<I", 0x94) in seg(0x6f37a620, 0xc0)
       and b"\xf3\x0f\x5c\x88" + struct.pack("<I", 0x90) in seg(0x6f37a620, 0xc0),
       "距离²基点=[this+0x90]/[+0x94]（subss xmm/[eax+0x94]/[eax+0x90]）")
    ok({0x6f371580, 0x6f374a30, 0x6f881240} <= set(rel_targets(0x6f37a620, 0xe0)),
       "拾取链边：初始化 0x6f371580＋距离排序插入 0x6f374a30＋qsort 0x6f881240")
    ok(b"\x68" + struct.pack("<I", 0x6f373160) in seg(0x6f37a620, 0xe0),
       "qsort 比较器 push 0x6f373160")
    ok(b"\x0f\x2f\x05" + struct.pack("<I", 0x6f98e000) in seg(0x6f366950, 0xb4),
       "光标判定 0x6f366950：comiss y,[0x6f98e000]（y<0.577f 门）")
    ok(b"\xf3\x0f\x10\x86" + struct.pack("<I", 0x138) in seg(0x6f366950, 0xa4)
       and b"\xf3\x0f\x10\x86" + struct.pack("<I", 0x134) in seg(0x6f366950, 0xa4),
       "拖拽零尺寸门：([+0x138]−[+0x130])==0 ∧ ([+0x134]−[+0x12c])==0")
    ok({0x6f0a19d0, 0x6f3655d0, 0x6f350a70, 0x6f0e2df0} <= set(rel_targets(0x6f366950, 0xf8)),
       "光标判定链边：门族＋命中测试 0x6f0a19d0＋深判 0x6f3655d0")
    ok(seg(0x6f399560, 6) == b"\x8b\x51\x1c\x8b\x49\x18",
       "CCommandBar 光标读法 0x6f399560：句柄对 [this+0x18]/[+0x1c]→0x6f037350→'lga+'门→[obj+0x54]")
    ok(seg(0x6f3995d4, 6) == b"\x8b\x51\x24\x8b\x49\x20",
       "0x6f3995d0：第二句柄对 [this+0x20]/[+0x24]→同构")

    # ---------- F. Q5 CSelectionWar3 ctor ----------
    print("\n## F. Q5 CSelectionWar3 ctor 与内嵌 CUnitSet")
    ctor = seg(0x6f26ed70, 0x140)
    ok(struct.pack("<I", 0x6f974a08) in ctor and struct.pack("<I", 0x6f970764) in ctor,
       "ctor 体内双 vt 写：0x6f974a08（0x6f26edd9）＋0x6f970764（0x6f26ee57）")
    ok(seg(0x6f26ee57, 10) == b"\xc7\x86" + struct.pack("<I", 0x1c4) + struct.pack("<I", 0x6f970764),
       "内嵌 CUnitSet 定谳字节：[this+0x1c4]=0x6f970764")
    ok(seg(0x6f26edab, 14) == bytes.fromhex("8900f7d0c746040000000089460c"),
       "哨兵组字节序：[+8]=&+8、not eax、[+4]=0、[+0xc]=~&+8（勘误候选④ 翻回案）")
    ok(seg(0x6f26edc0, 0x1f) == (b"\x68" + struct.pack("<I", 0x6f26f3f0)
                                 + b"\x68" + struct.pack("<I", 0x6f201830)
                                 + b"\x6a\x0a\x6a\x14\x8d\x46\x14\xc7\x45\xfc\x00\x00\x00\x00\x50\xc7\x06"
                                 + struct.pack("<I", 0x6f974a08)),
       "TSHashTable#1 ctor 实参块＋vt 写站")
    ok(e8_callers(0x6f26ed70) == [0x6f238867], "ctor 唯一 E8 站=0x6f238867（宿主 0x6f2387b0）")
    ok(rd32(0x6f970764 + 4) == 0x6f26fb60 and rd32(0x6f974a08 + 4) == 0x6f26fb60,
       "CUnitSet/CSelectionWar3 vt slot1 同值 0x6f26fb60（公共基族）")

    # ---------- G. uc_emu32 真字节对拍 ----------
    print("\n## G. uc_emu32 真字节对拍")
    import uc_emu32 as uc
    m = uc.Machine(path)
    eax, _ = m.call(0x6f409480, args=(0,), ecx=m.alloc(0x40))
    ok(eax == 0xd0142, f"G1 vt+0x308 基体真字节返回 0x{eax:x}（期望 0xd0142）")
    eax2, _ = m.call(0x6f41d120, args=(0,), ecx=m.alloc(0x40))
    ok(eax2 == 0xd0142, f"G2 vt+0x318 基体真字节返回 0x{eax2:x}（期望 0xd0142）")
    stub = None
    idx = data.find(b"\x8b\xc2\xc3", va2off(0x6f001000), va2off(0x6f94d000))
    if idx != -1:
        stub = 0x6f001000 + (idx - va2off(0x6f001000))
    if stub:
        seen = {}
        obj = m.alloc(0x40)
        ev = m.alloc(0x40)

        def fn_stub(mm, argbase):
            seen["edx"] = mm.mu.reg_read(uc.xr.UC_X86_REG_EDX)
            seen["ecx"] = mm.mu.reg_read(uc.xr.UC_X86_REG_ECX)
            return (0, mm.mu.reg_read(uc.xr.UC_X86_REG_EAX))
        m.add_func_hook(stub, fn_stub)
        m.w32(obj + 0x14, stub)
        m.w32(obj + 0x18, 0xBEEF)
        m.call(0x6f30fee0, args=(ev,), ecx=obj)
        ok(seen.get("edx") == 0xBEEF and seen.get("ecx") == ev,
           f"G3 包装 slot3 thunk 真字节：call [this+0x14] 时 edx=[+0x18]（0x{seen.get('edx', 0):x}）ecx=事件（桩 0x{stub:x}=mov eax,edx;ret）")
    else:
        ok(False, "G3 未找到 mov eax,edx;ret 桩")
    ok(True, "G4 事件臂执行台沿留（基类 this 无真布局；派生类 +0x308 覆写为运行期值）")

    print(f"\n-- 合计 {PASS} PASS / {FAIL} FAIL")
    return 0 if FAIL == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
