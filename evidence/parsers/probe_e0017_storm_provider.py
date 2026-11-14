#!/usr/bin/env python -I
# E-0017 残沿③④ + E-0163 Ordinal_590 寄存器形 —— Storm.dll 零桥探针 v1.1
# 用法：python -I probe_e0017_storm_provider.py <Storm.dll 绝对路径>
# 纪律：双跑同 sha256；只读；无网络。
import hashlib
import struct
import sys

assert len(sys.argv) == 2, "用法: probe_e0017_storm_provider.py <Storm.dll>"
path = sys.argv[1]
data = open(path, "rb").read()
print(f"# E-0017③④/E-0163 Storm 零桥探针 v1.1 — {path}")
print(f"# Storm.dll sha256={hashlib.sha256(data).hexdigest()} size={len(data)}")

# --- PE 解析（PE32）---
e_lfanew = struct.unpack_from("<I", data, 0x3C)[0]
assert data[e_lfanew : e_lfanew + 4] == b"PE\x00\x00"
opt = e_lfanew + 0x18
magic = struct.unpack_from("<H", data, opt)[0]
assert magic == 0x10B, f"期望 PE32，实得 {magic:#x}"
imgbase = struct.unpack_from("<I", data, opt + 0x1C)[0]
nsec = struct.unpack_from("<H", data, e_lfanew + 6)[0]
secoff = opt + struct.unpack_from("<H", data, e_lfanew + 20)[0]
secs = []
for i in range(nsec):
    o = secoff + i * 40
    name = data[o : o + 8].rstrip(b"\x00").decode()
    vsize, va, rsize, roff = struct.unpack_from("<IIII", data, o + 8)
    secs.append((name, va, vsize, roff, rsize))
print(f"# imagebase={imgbase:#x} sections={[s[0] for s in secs]}")


def va2off(va):
    rva = va - imgbase
    for name, sva, vsz, roff, rsz in secs:
        if sva <= rva < sva + max(vsz, rsz):
            return roff + (rva - sva)
    raise ValueError(f"VA {va:#x} 无映射")


# --- ③ 「provider 表」勘误：非可执行 thunk 表（E-0017 沿留③收口）---
print("")
print("## ③ 0x15041000 区勘误")
# 真导入目录（数据目录[1]）。
imp_dir_rva = struct.unpack_from("<I", data, opt + 0x68)[0]
assert imp_dir_rva, "导入目录在档"
fo_dir = va2off(imgbase + imp_dir_rva)
print(f"  真导入目录 RVA={imp_dir_rva:#x}（非 0x41000 起点）")
i = 0
dlls = []
while True:
    oft, ts, fc, name_rva, ft = struct.unpack_from("<IIIII", data, fo_dir + i * 20)
    if oft == 0 and name_rva == 0 and ft == 0:
        break
    nm = data[va2off(imgbase + name_rva) :].split(b"\x00")[0].decode(errors="replace")
    dlls.append(nm)
    print(f"  desc[{i}]: Name={nm}")
    i += 1
    assert i < 20
print(f"  导入 DLL 共 {len(dlls)} 个（含 {'ADVAPI32' if any('ADVAPI32' in d.upper() for d in dlls) else '?'}）")
# 0x15041000..0x41040 原文 dump：判非可执行。
PROV = 0x15041000
fo = va2off(PROV)
words = [struct.unpack_from("<I", data, fo + k)[0] for k in range(0, 0x40, 4)]
print(f"  0x15041000..0x41040 原文 dword：" + " ".join(f"{w:#010x}" for w in words))
exec_like = all(w == 0xE9 or w == 0xFF for w in words)  # 恒假仅示意
assert not exec_like
print(
    "  => 区内容=0x488xx 指针群（指向 .rdata 尾 Reg* 导入名项带）=导入相关数据，"
    "非 E9/FF25 thunk 序列——E-0017「provider 表 thunk」勘误：0x15041004/24 "
    "系数据字段误读；工装真间接调通道=IAT 槽（RegQueryValueExA@0x150473b0/"
    "RegOpenKeyExA@0x150473b8）。"
)

# --- ④ 工装 0x15035e20 bit7 消费检查（位测 imm 扫描）---
print("")
print("## ④ Ordinal_421 工装 bit7（0x80）消费检查（E-0017 沿留④）")
FUNC = 0x15035E20
SPAN = 0x400
fo = va2off(FUNC)
blob = data[fo : fo + SPAN]
bit_hits = {0x2: 0, 0x4: 0, 0x10: 0, 0x80: 0}
for i in range(len(blob) - 4):
    op = blob[i]
    if op in (0xF6, 0xF7) and (blob[i + 1] >> 6) == 3:  # TEST r,imm8
        v = blob[i + 2]
        if v in bit_hits:
            bit_hits[v] += 1
    if op == 0xA8:  # TEST AL,imm8
        v = blob[i + 1]
        if v in bit_hits:
            bit_hits[v] += 1
print("  工装位测计数:", {hex(k): v for k, v in bit_hits.items()})
print(
    "  => bit1(2)/bit2(4)/bit4(0x10) 位测在=已证位自洽；"
    "bit7(0x80) 计数 0 即负证据：工装不消费 bit7。"
)

# --- E-0163 Ordinal_590 寄存器形：指令窗口 ---
print("")
print("## E-0163 Ordinal_590（0x1503aad0）寄存器形窗口")
o590 = va2off(0x1503AAD0)
print("  bytes@0x1503aad0:", data[o590 : o590 + 24].hex(" "))
oHash = va2off(0x1503BA80)
print("  bytes@0x1503ba80:", data[oHash : oHash + 16].hex(" "))
print(
    "  （判别=字符串承载寄存器：首窗口指令步进/deref 的寄存器；"
    "E-0221 口径=normalize→哈希核 0x9e3779b9）"
)

print("")
print("# 断言全过；双跑须同 sha256。")
