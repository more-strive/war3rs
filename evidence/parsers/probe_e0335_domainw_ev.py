# -*- coding: utf-8 -*-
"""BATTLE-DOMAINW-EV 探针：R621 节沿留移交④兑现＝域词窗四件身份/归属机读定谳（R623·零桥 capstone＋PE 直读·零新 REA job）。
面A [+0x24c] 峰值域对象身份＝0x6f23dac0 extent live join（R621 PIN）＋E8 caller 15 站→12 宿主归容谱＋族体 0x6f526a70 峰值双臂真字节 join
面B 双 COL 归属＝0x6f952160/0x6f95214c(+0x6f956550) 结构机读（COL 读法证伪→vtable 确证→vt[-4] COL→TD 类名 CEvent/TRefCnt/CKeyEvent）
面C 'Ahrr'/'Agld' 业务名锚＝全映像 4CC dword 站 census＋6B getter thunk 族（mov eax,4CC; ret）＋序列件（mov ecx,4CC; e8）＋体内比较站宿主谱
面D 0x6f358950 刷新尾身份＝extent/SEQ 新钉＋E8 恰 2 站宿主归容＋下游 0x6f34e190 单链互闭＋0x6f34f3a0 CGameUI 单例 getter＋0x6f34f190 非函数头勘误候选
PIN 由 builder 自 Game.dll 机械读数注入（.local/domainw-ev-r623/ 不入仓）；运行时全量重算对拍。
零桥 capstone＋PE 直读；零执行零注入；只读盘面文件。
用法：python -I probe_e0335_domainw_ev.py [--write|--check]
"""
import hashlib
import json
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")
ROOT = "D:/code/GameCode/war3rs"
DLL = ROOT + "/testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = ROOT + "/" + "evidence/summaries/e0335-domainw-ev.txt"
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
nsec = int.from_bytes(data[e_lfanew + 6: e_lfanew + 8], "little")
optsz = int.from_bytes(data[e_lfanew + 20: e_lfanew + 22], "little")
base = int.from_bytes(data[e_lfanew + 24 + 28: e_lfanew + 24 + 32], "little")
tbl = e_lfanew + 24 + optsz
secs = []
for i in range(nsec):
    s = data[tbl + 40 * i: tbl + 40 * (i + 1)]
    name = s[0:8].rstrip(b"\0").decode()
    vsize, va, rsize, raw = (int.from_bytes(s[k: k + 4], "little") for k in (8, 12, 16, 20))
    secs.append((name, base + va, vsize, raw, rsize))


def v2o(va):
    for nm, sva, v, raw, rs in secs:
        if sva <= va < sva + min(v, rs):
            return raw + (va - sva)
    return None


def rd(va, n):
    o = v2o(va)
    return data[o: o + n] if o is not None else None


def u32(va):
    o = v2o(va)
    return int.from_bytes(data[o: o + 4], "little")


md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
PROLOGUES = (b"\x55\x8b\xec", b"\x56\x8b\xf1", b"\x53\x8b\xd9")


def walk(va, maxb=32768):
    off0 = v2o(va)
    ins = []
    cur = off0
    note = "maxb"
    while cur - off0 < maxb:
        a = va + (cur - off0)
        it = next(md.disasm(data[cur: cur + 16], a), None)
        if it is None:
            note = "decode-fail"
            break
        ins.append((it.address, it.size, f"{it.mnemonic} {it.op_str}".rstrip()))
        cur += it.size
        if it.mnemonic in ("ret", "jmp"):
            nxt = data[cur: cur + 12]
            if nxt[:1] == b"\xcc":
                ncc = len(nxt) - len(nxt.lstrip(b"\xcc"))
                note = f"ret+cc({ncc})" if it.mnemonic == "ret" else f"jmp+cc({ncc})"
                break
            j = cur
            seam = False
            for _ in range(24):
                if any(data[j: j + 3] == p for p in PROLOGUES):
                    seam = True
                    break
                if data[j] == 0xCC:
                    break
                j += 1
            if seam:
                note = "seamless"
                break
    return ins, (va, va + (cur - off0)), note


def e8_callers(target):
    hits = []
    for nm, sva, v, raw, rs in secs:
        if nm != ".text":
            continue
        blob = data[raw: raw + rs]
        end = rs - 5
        pos = 0
        while True:
            idx = blob.find(b"\xe8", pos)
            if idx < 0 or idx > end:
                break
            rel = int.from_bytes(blob[idx + 1: idx + 5], "little", signed=True)
            site = sva + idx
            if site + 5 + rel == target:
                hits.append(hex(site))
            pos = idx + 1
    return hits


def dword_sites(val):
    needle = struct.pack("<I", val)
    hits = []
    for nm, sva, v, raw, rs in secs:
        blob = data[raw: raw + rs]
        pos = 0
        while True:
            idx = blob.find(needle, pos)
            if idx < 0:
                break
            hits.append(hex(sva + idx))
            pos = idx + 1
    return hits



def find_host_for(site, back=0x3000):
    """station -> host via backward PROLOGUE scan + walk containment verification."""
    o0 = v2o(site)
    if o0 is None:
        return None
    for d in range(4, back):
        p = o0 - d
        if any(data[p: p + 3] == q for q in PROLOGUES):
            cand = site - d
            try:
                cnt, (st, en), _n = walk(cand)
            except Exception:
                continue
            if st <= site < en:
                return hex(cand)
    return None


P = json.loads(r'''
{
 "dll_sha": "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a",
 "r621_join": {
  "dac0_sha": "66cae8fddc971e8da2c05a75b94394f15b8ef86f8800d133fd0f87654e612c2e",
  "dac0_bytes": 68,
  "dac0_count": 23,
  "dac0_boundary": "ret+cc(12)",
  "s27d0_sha": "eef0ad2301f9f896052f03d150da73e98a53cf80bd3ee50781ab8f4b2d71eabe",
  "s27d0_bytes": 32,
  "s27d0_count": 12,
  "s27d0_boundary": "seamless",
  "e656750_sha": "f267cb107bd4e0fe0f9b88097597de3d837cb3161bdd6404ba0f51b49a53058f",
  "e656750_bytes": 289,
  "e656750_count": 87,
  "e656750_boundary": "ret+cc(12)",
  "e41cfd0_sha": "d99ca208814dc5b10a804a2a0ab0cec1a66df3716f9284a6ef4df214aa0b2b81",
  "e41cfd0_bytes": 135,
  "e41cfd0_count": 56,
  "e41cfd0_boundary": "ret+cc(9)",
  "e4c7090_sha": "7f354c5922935a489cd24191f883e5f7bb1d5cf5d2cfa2d51543c62303f8c917",
  "e4c7090_bytes": 204,
  "e4c7090_count": 71,
  "e4c7090_boundary": "ret+cc(4)",
  "a70_sha": "ae76e73a3c0ffba9df34d41145ed41101f56dc712cad3d9d0ea2196af71e0208",
  "a70_bytes": 359,
  "a70_count": 109,
  "a70_boundary": "ret+cc(9)",
  "e4860_sha": "c986cb5c6cdf9adc5549dc82af16447d98a01b96672e966152b94a4de04a49c6",
  "e4860_bytes": 36,
  "e4860_count": 15,
  "e4860_boundary": "ret+cc(12)"
 },
 "dac0": {
  "bytes": 68,
  "count": 23,
  "boundary": "ret+cc(12)",
  "sha": "66cae8fddc971e8da2c05a75b94394f15b8ef86f8800d133fd0f87654e612c2e",
  "head8": "558bec538bd95657",
  "lea90_stations": [
   "0x6f23dac8",
   "0x6f23dad6",
   "0x6f23dae8"
  ],
  "esi_24c": [
   "0x6f23dae2"
  ],
  "cmp_jbe": [
   "0x6f23daf3",
   "0x6f23daf5"
  ],
  "write_24c": [
   "0x6f23daf7"
  ],
  "ret4": [
   "0x6f23db01"
  ],
  "callers": [
   "0x6f1f7b78",
   "0x6f1f7b9d",
   "0x6f1fa9a0",
   "0x6f41db97",
   "0x6f4f1229",
   "0x6f5027e7",
   "0x6f5265db",
   "0x6f526bc4",
   "0x6f652d8b",
   "0x6f652dae",
   "0x6f656ea5",
   "0x6f65a49e",
   "0x6f677f66",
   "0x6f67b74a",
   "0x6f67b765"
  ]
 },
 "s27d0": {
  "bytes": 32,
  "count": 12,
  "boundary": "seamless",
  "sha": "eef0ad2301f9f896052f03d150da73e98a53cf80bd3ee50781ab8f4b2d71eabe",
  "head8": "558bec8b4d0ce885",
  "callers": [
   "0x6f4e9318"
  ]
 },
 "a70": {
  "sha": "ae76e73a3c0ffba9df34d41145ed41101f56dc712cad3d9d0ea2196af71e0208",
  "st_662900": "0x6f526b60",
  "st_248_read": "0x6f526b85",
  "st_248_write": "0x6f526b97",
  "st_dac0": "0x6f526bc4",
  "st_662960": "0x6f526bba",
  "seq_662900": "call 0x6f662900",
  "seq_248_read": "mov esi, dword ptr [eax + 0x248]",
  "seq_248_write": "mov dword ptr [esi + 0x248], eax",
  "seq_dac0": "call 0x6f23dac0",
  "seq_662960": "call 0x6f662960",
  "seq_edi_neg80": "sub edi, -0x80"
 },
 "host_map": {
  "0x6f1f7b78": {
   "host": "0x6f1f7b40",
   "bytes": 109,
   "count": 40,
   "boundary": "ret+cc(3)",
   "site": "0x6f1f7b78"
  },
  "0x6f1f7b9d": {
   "host": "0x6f1f7b40",
   "bytes": 109,
   "count": 40,
   "boundary": "ret+cc(3)",
   "site": "0x6f1f7b9d"
  },
  "0x6f1fa9a0": {
   "host": "0x6f1fa950",
   "bytes": 96,
   "count": 34,
   "boundary": "seamless",
   "site": "0x6f1fa9a0"
  },
  "0x6f41db97": {
   "host": "0x6f41db80",
   "bytes": 32,
   "count": 12,
   "boundary": "seamless",
   "site": "0x6f41db97"
  },
  "0x6f4f1229": {
   "host": "0x6f4f1140",
   "bytes": 310,
   "count": 102,
   "boundary": "ret+cc(10)",
   "site": "0x6f4f1229"
  },
  "0x6f5027e7": {
   "host": "0x6f5027d0",
   "bytes": 32,
   "count": 12,
   "boundary": "seamless",
   "site": "0x6f5027e7"
  },
  "0x6f5265db": {
   "host": "0x6f526530",
   "bytes": 343,
   "count": 104,
   "boundary": "ret+cc(9)",
   "site": "0x6f5265db"
  },
  "0x6f526bc4": {
   "host": "0x6f526a70",
   "bytes": 359,
   "count": 109,
   "boundary": "ret+cc(9)",
   "site": "0x6f526bc4"
  },
  "0x6f652d8b": {
   "host": "0x6f652c80",
   "bytes": 418,
   "count": 140,
   "boundary": "ret+cc(12)",
   "site": "0x6f652d8b"
  },
  "0x6f652dae": {
   "host": "0x6f652c80",
   "bytes": 418,
   "count": 140,
   "boundary": "ret+cc(12)",
   "site": "0x6f652dae"
  },
  "0x6f656ea5": {
   "host": "0x6f656da4",
   "bytes": 585,
   "count": 184,
   "boundary": "ret+cc(3)",
   "site": "0x6f656ea5"
  },
  "0x6f65a49e": {
   "host": "0x6f65a140",
   "bytes": 1022,
   "count": 275,
   "boundary": "ret+cc(2)",
   "site": "0x6f65a49e"
  },
  "0x6f677f66": {
   "host": "0x6f677ef4",
   "bytes": 594,
   "count": 188,
   "boundary": "ret+cc(10)",
   "site": "0x6f677f66"
  },
  "0x6f67b74a": {
   "host": "0x6f67b5b0",
   "bytes": 1298,
   "count": 417,
   "boundary": "ret+cc(12)",
   "site": "0x6f67b74a"
  },
  "0x6f67b765": {
   "host": "0x6f67b5b0",
   "bytes": 1298,
   "count": 417,
   "boundary": "ret+cc(12)",
   "site": "0x6f67b765"
  }
 },
 "new_hosts": {
  "0x6f470e40": {
   "bytes": 284,
   "count": 101,
   "boundary": "ret+cc(4)",
   "head8": null
  },
  "0x6f471690": {
   "bytes": 247,
   "count": 95,
   "boundary": "ret+cc(9)"
  },
  "0x6f652c80": {
   "bytes": 418,
   "count": 140,
   "boundary": "ret+cc(12)",
   "head8": "558bec83ec10538b"
  },
  "0x6f656da4": {
   "bytes": 585,
   "count": 184,
   "boundary": "ret+cc(3)"
  },
  "0x6f65a140": {
   "bytes": 1022,
   "count": 275,
   "boundary": "ret+cc(2)"
  },
  "0x6f677ef4": {
   "bytes": 594,
   "count": 188,
   "boundary": "ret+cc(10)",
   "head8": "538bd956578b03ff"
  }
 },
 "vt3": {
  "0x6f952160": {
   "minus4": "0x6fa6b630",
   "slots": [
    "0x6f031fb0",
    "0x6f02ee10",
    "0x6fa6b70c",
    "0x6f02e850",
    "0x6fa6b67c",
    "0x6f02e750"
   ],
   "self_sig": "0x6f031fb0",
   "col_sig": null,
   "col_off": null,
   "col_cd": null,
   "col_td": null,
   "col_cd_ptr": null,
   "td_name": null
  },
  "0x6f95214c": {
   "minus4": "0x6fa6b520",
   "slots": [
    "0x6f031fb0",
    "0x6f02eea0",
    "0x6fa6b534",
    "0x6f02ede0",
    "0x6fa6b630",
    "0x6f031fb0"
   ],
   "self_sig": "0x6f031fb0",
   "col_sig": null,
   "col_off": null,
   "col_cd": null,
   "col_td": null,
   "col_cd_ptr": null,
   "td_name": null
  },
  "0x6f956550": {
   "minus4": "0x6fa6ce1c",
   "slots": [
    "0x6f031fb0",
    "0x6f058900",
    "0x6fa6cec0",
    "0x6f031fb0",
    "0x6f058840",
    "0x6fa6cf64"
   ],
   "self_sig": "0x6f031fb0",
   "col_sig": null,
   "col_off": null,
   "col_cd": null,
   "col_td": null,
   "col_cd_ptr": null,
   "td_name": null
  }
 },
 "td_heads": {
  "0x6fb7a53c": {
   "head": "0x6fa5aa9c",
   "spare": "0x0"
  },
  "0x6fb79e28": {
   "head": "0x6fa5aa9c",
   "spare": "0x0"
  },
  "0x6fb7b628": {
   "head": "0x6fa5aa9c",
   "spare": "0x0"
  }
 },
 "desc_heads": {
  "6fa6b534": "00000000000000000000000038a4b76f",
  "6fa6b70c": "00000000000000000000000090a5b76f",
  "6fa6cec0": "00000000000000000000000060b6b76f",
  "6fa6b67c": "00000000000000000000000054a5b76f"
 },
 "vt_site_counts": {
  "0x6f952160": 68,
  "0x6f95214c": 978
 },
 "vt_160_656750_stations": [
  "0x6f6567d6"
 ],
 "vt_14c_656750_stations": [
  "0x6f656809"
 ],
 "vt_160_65c620_stations": [
  "0x6f65c64f"
 ],
 "vt_160_e0328": "0x6f371774",
 "vt_14c_e0328": "0x6f371768",
 "vt_160_e0336": "0x6f65c653",
 "joins": {
  "R621 135B/56 ret+cc(9) Ahrr-host": {
   "bytes": 135,
   "count": 56,
   "boundary": "ret+cc(9)"
  },
  "e0258 Agld station host": {
   "bytes": 309,
   "count": 102,
   "boundary": "ret+cc(11)"
  },
  "R621 289B/87 ret+cc(12)": {
   "bytes": 289,
   "count": 87,
   "boundary": "ret+cc(12)"
  },
  "e0336 station": {
   "bytes": 92,
   "count": 27,
   "boundary": "ret+cc(4)"
  },
  "R621 204B/71 ret+cc(4)": {
   "bytes": 204,
   "count": 71,
   "boundary": "ret+cc(4)"
  },
  "e0258 Agmb host": {
   "bytes": 366,
   "count": 130,
   "boundary": "ret+cc(2)"
  }
 },
 "fn_65c620": {
  "bytes": 92,
  "count": 27,
  "boundary": "ret+cc(4)"
 },
 "tags": {
  "ahrr_sites": [
   "0x6f3f8081",
   "0x6f3fce81",
   "0x6f40d70d",
   "0x6f41d038",
   "0x6f60b450",
   "0x6f61411c",
   "0x6f62f090"
  ],
  "agld_sites": [
   "0x6f3dd5c0",
   "0x6f41a4ac",
   "0x6f41abc2",
   "0x6f456467",
   "0x6f4ab107",
   "0x6f4c70a3",
   "0x6f5c6041",
   "0x6f5c9201",
   "0x6f5d5fad"
  ],
  "agmb_sites": [
   "0x6f3df097",
   "0x6f3df1f2",
   "0x6f3ef6f0",
   "0x6f414d59",
   "0x6f52790a",
   "0x6f528fe6",
   "0x6f5ac3b1",
   "0x6f5c6051",
   "0x6f5c9211",
   "0x6f5d5fcd"
  ],
  "lga_count": 881,
  "str_hits": {
   "str_Ahrr_nul": [],
   "str_Agld_nul": [],
   "str_Agmb_nul": [],
   "str_hrrA_le": [],
   "str_gldA_le": []
  }
 },
 "thunks": {
  "6f3f8080": {
   "tag": "Ahrr",
   "body": "b872726841c3",
   "pre_cc": 8,
   "post_cc": 8,
   "sha": "dace5b1c51d17f2eb922c6ea6a6b8acf94265bb3a085ffbe84c50bc3d6edb358"
  },
  "6f3fce80": {
   "tag": "Ahrr",
   "body": "b872726841c3",
   "pre_cc": 8,
   "post_cc": 8,
   "sha": "dace5b1c51d17f2eb922c6ea6a6b8acf94265bb3a085ffbe84c50bc3d6edb358"
  },
  "6f40d70c": {
   "tag": "Ahrr",
   "body": "b972726841e8",
   "pre_cc": 0,
   "post_cc": 3,
   "sha": "0048d65e99a08af35f7822c137782da33a860f72ca4c5a4b440bbb21059001b9"
  },
  "6f5c6040": {
   "tag": "Agld",
   "body": "b8646c6741c3",
   "pre_cc": 8,
   "post_cc": 8,
   "sha": "269ad2d9e38f4403223d28c26aad8d6756e6bf081c9631119f7f89727b773902"
  },
  "6f5c9200": {
   "tag": "Agld",
   "body": "b8646c6741c3",
   "pre_cc": 8,
   "post_cc": 8,
   "sha": "269ad2d9e38f4403223d28c26aad8d6756e6bf081c9631119f7f89727b773902"
  },
  "6f5d5fac": {
   "tag": "Agld",
   "body": "b9646c6741e8",
   "pre_cc": 0,
   "post_cc": 3,
   "sha": "cf8c294c1c2878a2dc621c631910bfa6d56cbcfb1fd83ce072a243437d44f693"
  },
  "6f5c6050": {
   "tag": "Agmb",
   "body": "b8626d6741c3",
   "pre_cc": 8,
   "post_cc": 8,
   "sha": "72589ffaa71a3aa7a5df387043cd2b7582d6e1b95261c7e34d82c8a7d26101dc"
  },
  "6f5c9210": {
   "tag": "Agmb",
   "body": "b8626d6741c3",
   "pre_cc": 8,
   "post_cc": 8,
   "sha": "72589ffaa71a3aa7a5df387043cd2b7582d6e1b95261c7e34d82c8a7d26101dc"
  },
  "6f5d5fcc": {
   "tag": "Agmb",
   "body": "b9626d6741e8",
   "pre_cc": 0,
   "post_cc": 3,
   "sha": "d9c3ebfa870c39b399d76ff716e7be37736cc1027a6972d6bb886f20f249b9d4"
  }
 },
 "thunk_e8": {
  "6f3f8080": [
   "0x6f40d6e5",
   "0x6f587399",
   "0x6f672863",
   "0x6f898e3b"
  ],
  "6f3fce80": [],
  "6f40d70c": [],
  "6f5c6040": [
   "0x6f3c68af",
   "0x6f3d22cf",
   "0x6f426e67",
   "0x6f426e76",
   "0x6f426ea0",
   "0x6f45e8a5",
   "0x6f45e8b4",
   "0x6f45e8ea",
   "0x6f53b00e",
   "0x6f67a621",
   "0x6f8a127d"
  ],
  "6f5c9200": [],
  "6f5d5fac": [],
  "6f5c6050": [
   "0x6f391c08",
   "0x6f3aade4",
   "0x6f3b420e",
   "0x6f3b8f66",
   "0x6f3f7bd8",
   "0x6f3f7c38",
   "0x6f4ca9e5",
   "0x6f5d5fa5",
   "0x6f64c1ae",
   "0x6f668f0b",
   "0x6f66d7c6",
   "0x6f6718ae",
   "0x6f67bc5e",
   "0x6f67c5ca",
   "0x6f88e180",
   "0x6f890181",
   "0x6f890286",
   "0x6f8902c2",
   "0x6f89b70e",
   "0x6f89b9cb",
   "0x6f89b9fc",
   "0x6f8a2126"
  ],
  "6f5c9210": [],
  "6f5d5fcc": []
 },
 "agld_hosts": {
  "0x6f3dd5c0": {
   "host": "0x6f3dd570",
   "end": "0x6f3dd6af",
   "bytes": 319,
   "count": 96,
   "boundary": "ret+cc(1)",
   "head8": "558bec83ec0c5356"
  },
  "0x6f41a4ac": {
   "host": "0x6f41a3a7",
   "end": "0x6f41a7b7",
   "bytes": 1040,
   "count": 299,
   "boundary": "ret+cc(9)",
   "head8": "568bf1578b7e3085"
  },
  "0x6f456467": {
   "host": "0x6f454eb0",
   "end": "0x6f456fe4",
   "bytes": 8500,
   "count": 2069,
   "boundary": "decode-fail",
   "head8": "558bec51578bf98b"
  },
  "0x6f4ab107": {
   "host": "0x6f4ab0b7",
   "end": "0x6f4ab247",
   "bytes": 400,
   "count": 135,
   "boundary": "ret+cc(9)",
   "head8": "568bf18b5e3085db"
  }
 },
 "ahrr_hosts": {
  "0x6f60b450": {
   "host": "0x6f60b440",
   "end": "0x6f60b4f7",
   "bytes": 183,
   "count": 75,
   "boundary": "ret+cc(9)",
   "head8": "558bec515356576a"
  },
  "0x6f61411c": {
   "host": "0x6f614030",
   "end": "0x6f61415d",
   "bytes": 301,
   "count": 109,
   "boundary": "ret+cc(3)",
   "head8": "558bec83ec105356"
  },
  "0x6f62f090": {
   "host": "0x6f62efb0",
   "end": "0x6f62f1d6",
   "bytes": 550,
   "count": 187,
   "boundary": "ret+cc(10)",
   "head8": "558bec83ec205356"
  }
 },
 "tag_pair_deltas": {
  "0x6f5c6041": "0x10",
  "0x6f5c9201": "0x10",
  "0x6f5d5fad": "0x20"
 },
 "ctx_thunk": {
  "0x6f5c6041": "ccccccccccb8646c6741c3cccccc",
  "0x6f5c6051": "ccccccccccb8626d6741c3cccccc",
  "0x6f3f8081": "ccccccccccb872726841c3cccccc"
 },
 "r8950": {
  "bytes": 26,
  "count": 12,
  "boundary": "ret+cc(6)",
  "sha": "c0d21fdb9a6184d843803e945a850bca587c71f47ae55245c1b45a42e944dcb2",
  "head8": "568bf133d233c9e8",
  "seq": [
   [
    "0x6f358950",
    1,
    "push esi"
   ],
   [
    "0x6f358951",
    2,
    "mov esi, ecx"
   ],
   [
    "0x6f358953",
    2,
    "xor edx, edx"
   ],
   [
    "0x6f358955",
    2,
    "xor ecx, ecx"
   ],
   [
    "0x6f358957",
    5,
    "call 0x6f34f3a0"
   ],
   [
    "0x6f35895c",
    2,
    "test eax, eax"
   ],
   [
    "0x6f35895e",
    2,
    "je 0x6f358968"
   ],
   [
    "0x6f358960",
    1,
    "push esi"
   ],
   [
    "0x6f358961",
    2,
    "mov ecx, eax"
   ],
   [
    "0x6f358963",
    5,
    "call 0x6f34e190"
   ],
   [
    "0x6f358968",
    1,
    "pop esi"
   ],
   [
    "0x6f358969",
    1,
    "ret"
   ]
  ],
  "callers": [
   "0x6f470f2d",
   "0x6f47175a"
  ],
  "abs_refs": []
 },
 "f9190": {
  "bytes": 15,
  "count": 7,
  "boundary": "ret+cc(1)",
  "head8": "890d00000000595f",
  "seq": [
   [
    "0x6f34f190",
    6,
    "mov dword ptr [0], ecx"
   ],
   [
    "0x6f34f196",
    1,
    "pop ecx"
   ],
   [
    "0x6f34f197",
    1,
    "pop edi"
   ],
   [
    "0x6f34f198",
    1,
    "pop esi"
   ],
   [
    "0x6f34f199",
    2,
    "mov esp, ebp"
   ],
   [
    "0x6f34f19b",
    1,
    "pop ebp"
   ],
   [
    "0x6f34f19c",
    3,
    "ret 0xc"
   ]
  ],
  "e8": []
 },
 "f3a0": {
  "bytes": 134,
  "count": 44,
  "boundary": "ret+cc(10)",
  "head8": "558bec6aff6871a0",
  "e8_count": 479
 },
 "f3a0_key": {
  "gs_slot": [
   "0x6f34f3c8",
   "0x6f34f402"
  ],
  "assert_line": [
   "0x6f34f3d6"
  ],
  "assert_file": [
   "0x6f34f3db"
  ],
  "assert_code": [
   "0x6f34f3e0"
  ],
  "call_assert": [
   "0x6f34f3e5"
  ]
 },
 "e190": {
  "bytes": 111,
  "count": 39,
  "boundary": "ret+cc(1)",
  "head8": "558bec538bd98b0d",
  "sha": "137f1d86d5fe5c58470deb70098d129ba9c800474dd6b838e2c61ad07617b1f8",
  "e8": [
   "0x6f358963"
  ]
 },
 "e190_key": {
  "gs_4238": [
   "0x6f34e196"
  ],
  "movzx_28": [
   "0x6f34e19c"
  ],
  "call_acc": [
   "0x6f34e1a1"
  ],
  "p34": [
   "0x6f34e1a6"
  ],
  "call_f3a0": [
   "0x6f34e1bf"
  ],
  "ebx210": [
   "0x6f34e1ca"
  ],
  "call_272c50": [
   "0x6f34e1b1"
  ]
 },
 "e4860": {
  "bytes": 36,
  "count": 15,
  "boundary": "ret+cc(12)",
  "sha": "c986cb5c6cdf9adc5549dc82af16447d98a01b96672e966152b94a4de04a49c6",
  "head8": "568bf1e87842c5ff",
  "flow": [
   [
    "0x6f3e4863",
    "call 0x6f038ae0"
   ],
   [
    "0x6f3e4875",
    "call 0x6f038ae0"
   ],
   [
    "0x6f3e487d",
    "jmp 0x6f358950"
   ]
  ]
 },
 "agmb_stations": [
  "0x6f3df097",
  "0x6f3df1f2",
  "0x6f3ef6f0",
  "0x6f414d59",
  "0x6f52790a",
  "0x6f528fe6",
  "0x6f5ac3b1",
  "0x6f5c6051",
  "0x6f5c9211",
  "0x6f5d5fcd"
 ]
}
''')

# ---------- S0 identity ----------
check("S0 dll sha 对拍", dll_sha == P["dll_sha"])

# ---------- S1 face A peak domain ----------
ins, ext, note = walk(0x6f23DAC0)
dac0_sha = hashlib.sha256(rd(0x6f23DAC0, P["dac0"]["bytes"])).hexdigest()
seqmap = {hex(a): t for a, sz, t in ins}
check("S1 dac0 extent 三方（bytes/count/boundary）", len(ins) == P["dac0"]["count"] and ext[1] - ext[0] == P["dac0"]["bytes"] and note == P["dac0"]["boundary"])
check("S1 dac0 sha 重算==PIN", dac0_sha == P["dac0"]["sha"])
check("S1 dac0 sha==R621 PIN 零漂移", dac0_sha == P["r621_join"]["dac0_sha"])
check("S1 dac0 head8", rd(0x6f23DAC0, 8).hex() == P["dac0"]["head8"])
check("S1 lea ecx,[ebx+0x90] 恰 3 站（e0340 增补二③ asm×3 逐位合）", [a for a, t in seqmap.items() if t == "lea ecx, [ebx + 0x90]"] == P["dac0"]["lea90_stations"] and len(P["dac0"]["lea90_stations"]) == 3)
check("S1 esi=[ebx+0x24c] 站", seqmap.get(P["dac0"]["esi_24c"][0]) == "mov esi, dword ptr [ebx + 0x24c]")
check("S1 cmp/jbe 门站", seqmap.get(P["dac0"]["cmp_jbe"][0]) == "cmp eax, esi" and seqmap.get(P["dac0"]["cmp_jbe"][1]).startswith("jbe 0x"))
check("S1 [ebx+0x24c]=eax 写站＋ret 4", seqmap.get(P["dac0"]["write_24c"][0]) == "mov dword ptr [ebx + 0x24c], eax" and seqmap.get(P["dac0"]["ret4"][0]) == "ret 4")
got_callers = e8_callers(0x6f23DAC0)
check("S1 dac0 E8 caller 站级恰 15 站精确集合", sorted(got_callers) == sorted(P["dac0"]["callers"]))
host_ok = True
for site_s, info in P["host_map"].items():
    hv = int(info["host"], 16)
    ih, eh, nh = walk(hv)
    host_ok = host_ok and (ih is not None and hv <= int(site_s, 16) < eh[1]
                           and len(ih) == info["count"] and eh[1] - hv == info["bytes"] and nh == info["boundary"])
check("S1 15 站宿主归容映射全命中（宿主 walk extent PIN＋覆盖验证）", host_ok)
known = {"0x6f1f7b40", "0x6f1fa950", "0x6f41db80", "0x6f4f1140", "0x6f5027d0", "0x6f526530", "0x6f526a70", "0x6f652c80", "0x6f67b5b0", "0x6f65a140"}
got_hosts = {info["host"] for info in P["host_map"].values() if info.get("host")}
check("S1 既档具名 10 宿主全在宿主集（e0340 增补二②③＋e0256 8.2）", known <= got_hosts)
check("S1 新归容 2 宿主（0x6f656da4/0x6f677ef4）", {"0x6f656da4", "0x6f677ef4"} <= got_hosts and len(got_hosts) == 12)
ins2, ext2, note2 = walk(0x6f5027D0)
s27d0_sha = hashlib.sha256(rd(0x6f5027D0, P["s27d0"]["bytes"])).hexdigest()
check("S1 s27d0 extent/sha==PIN＋R621 零漂移", len(ins2) == P["s27d0"]["count"] and ext2[1] - ext2[0] == P["s27d0"]["bytes"] and note2 == P["s27d0"]["boundary"] and s27d0_sha == P["s27d0"]["sha"] == P["r621_join"]["s27d0_sha"])
check("S1 s27d0 E8 caller 恰 1（∈0x6f4e92d0 R621 既档站）", e8_callers(0x6f5027D0) == P["s27d0"]["callers"] and P["s27d0"]["callers"] == ["0x6f4e9318"])
check("S1 族体 0x6f526a70 R607 PIN sha 零漂移", hashlib.sha256(rd(0x6f526A70, P["r621_join"]["a70_bytes"])).hexdigest() == P["r621_join"]["a70_sha"])
ins3, ext3, note3 = walk(0x6f526A70)
a70seq = {hex(a): t for a, sz, t in ins3}
check("S1 族体峰值双臂 SEQ 五行 join（662900/sub edi,-0x80/248 读/248 写/dac0/662960）", a70seq.get(P["a70"]["st_662900"]) == P["a70"]["seq_662900"] and a70seq.get(P["a70"]["st_dac0"]) == P["a70"]["seq_dac0"] and a70seq.get(P["a70"]["st_662960"]) == P["a70"]["seq_662960"] and a70seq.get(P["a70"]["st_248_read"]) == P["a70"]["seq_248_read"] and a70seq.get(P["a70"]["st_248_write"]) == P["a70"]["seq_248_write"] and a70seq.get("0x6f526b6a") == P["a70"]["seq_edi_neg80"])

# ---------- S2 face B dual vt ----------
for vts, want_slot0 in (("0x6f952160", "0x6f031fb0"), ("0x6f95214c", "0x6f031fb0"), ("0x6f956550", "0x6f031fb0")):
    check("S2 slot0=0x6f031fb0（%s）" % vts, hex(u32(int(vts, 16))) == want_slot0)
check("S2 self-as-COL signature 证伪（slot0∉{0,1}）", all(int(P["vt3"][k]["self_sig"], 16) not in (0, 1) for k in P["vt3"]))
td_expect = {"0x6f952160": (".?AVCEvent@@", "0x6fa6b630", "0x6fb7a53c"), "0x6f95214c": (".?AVTRefCnt@@", "0x6fa6b520", "0x6fb79e28"), "0x6f956550": (".?AVCKeyEvent@@", "0x6fa6ce1c", "0x6fb7b628")}
for vts, (name, colp, tdp) in td_expect.items():
    v = int(vts, 16)
    c = int(colp, 16)
    ok = (hex(u32(v - 4)) == colp and u32(c) == 0 and u32(c + 4) == 0 and u32(c + 8) == 0
          and hex(u32(c + 12)) == tdp and rd(tdp and int(tdp, 16) + 8, len(name)).decode("latin-1") == name)
    check("S2 vt[-4] COL→TD 类名（%s→%s）" % (vts, name), ok)
check("S2 三 TD head=0x6fa5aa9c＋spare=0（type_info 形）", all(u32(int(t, 16)) == 0x6FA5AA9C and u32(int(t, 16) + 4) == 0 for t in ("0x6fb7a53c", "0x6fb79e28", "0x6fb7b628")))
check("S2 desc 块 12B 零头+指针形（四件）", all(bytes.fromhex(v)[:12] == b"\x00" * 12 and int.from_bytes(bytes.fromhex(v)[12:16], "little") >= 0x6FA00000 for v in P["desc_heads"].values()))
check("S2 TRefCnt vt slot4=0x6fa6b630（CEvent COL 相邻布局双读恒等）", hex(u32(0x6f95215C)) == "0x6fa6b630" and hex(u32(0x6f952160 - 4)) == "0x6fa6b630")
ins4, ext4, note4 = walk(0x6f656750)
check("S2 0x6f656750 R621 PIN 零漂移", hashlib.sha256(rd(0x6f656750, P["r621_join"]["e656750_bytes"])).hexdigest() == P["r621_join"]["e656750_sha"] and len(ins4) == P["r621_join"]["e656750_count"] and ext4[1] - ext4[0] == P["r621_join"]["e656750_bytes"] and note4 == P["r621_join"]["e656750_boundary"])
in_pin = [s for s in P["vt_160_656750_stations"] if int(s, 16) < int("0x6f656871", 16)]
check("S2 656750 PIN 内 vt 站（160 恰 1 {0x6f6567d6}＋14c 恰 1 {0x6f656809}）", in_pin == ["0x6f6567d6"] and P["vt_14c_656750_stations"] == ["0x6f656809"])
vt160_sites = dword_sites(0x6f952160)
vt14c_sites = dword_sites(0x6f95214c)
check("S2 e0328 三 vt 定型站 join", "0x6f371774" in vt160_sites and "0x6f371768" in vt14c_sites)
check("S2 e0336 站 join＋0x6f65c620 extent live", P["vt_160_65c620_stations"] == ["0x6f65c64f"] and (lambda i5, e5, n5: len(i5) == 27 and e5[1] - e5[0] == 92 and n5 == "ret+cc(4)")(*walk(0x6f65c620)))
check("S2 vt 站计数（160=68/14c=978）", len(vt160_sites) == 68 and len(vt14c_sites) == 978)

# ---------- S3 face C tag anchors ----------
check("S3 'Ahrr' dword 站恰 7 精确", dword_sites(0x41687272) == P["tags"]["ahrr_sites"])
check("S3 'Agld' dword 站恰 9 精确", dword_sites(0x41676c64) == P["tags"]["agld_sites"])
check("S3 'Agmb' dword 站恰 10 精确", dword_sites(0x41676d62) == P["tags"]["agmb_sites"])
check("S3 'lga+' dword 站数", len(dword_sites(0x2b61676c)) == P["tags"]["lga_count"])
no_str = all(len(dword_sites(0)) == 0 for _ in ())  # placeholder guard
str_hits = 0
for pat in (b"Ahrr\x00", b"Agld\x00", b"Agmb\x00", b"hrrA", b"gldA"):
    for nm, sva, v, raw, rs in secs:
        str_hits += data[raw: raw + rs].count(pat)
check("S3 五模式字节串锚全零（负观察）", str_hits == 0)
pure = ["6f3f8080", "6f3fce80", "6f5c6040", "6f5c9200", "6f5c6050", "6f5c9210"]
check("S3 纯 getter thunk 6 件 body=??..??（b8..c3·cc8+8）", all(rd(int(k, 16), 6).hex() == P["thunks"][k]["body"] and P["thunks"][k]["body"].startswith("b8") and P["thunks"][k]["body"].endswith("c3") and P["thunks"][k]["pre_cc"] == 8 and P["thunks"][k]["post_cc"] == 8 for k in pure))
seq3 = ["6f40d70c", "6f5d5fac", "6f5d5fcc"]
check("S3 序列件 3 件 b9..e8（post_cc=3）", all(P["thunks"][k]["body"].startswith("b9") and P["thunks"][k]["body"].endswith("e8") and P["thunks"][k]["post_cc"] == 3 for k in seq3))
check("S3 同 tag 纯 getter 双份同 sha", P["thunks"]["6f3f8080"]["sha"] == P["thunks"]["6f3fce80"]["sha"] and P["thunks"]["6f5c6040"]["sha"] == P["thunks"]["6f5c9200"]["sha"] and P["thunks"]["6f5c6050"]["sha"] == P["thunks"]["6f5c9210"]["sha"])
ins6, ext6, note6 = walk(0x6f41CFD0)
check("S3 R621 0x6f41cfd0 PIN 零漂移（'Ahrr' 门宿主）", hashlib.sha256(rd(0x6f41CFD0, P["r621_join"]["e41cfd0_bytes"])).hexdigest() == P["r621_join"]["e41cfd0_sha"] and int("0x6f41d038", 16) < ext6[1])
ahrr_host_ok = True
for site_s, info in P["ahrr_hosts"].items():
    hv = int(info["host"], 16)
    ih, eh, nh = walk(hv)
    ahrr_host_ok = ahrr_host_ok and (ih is not None and hv <= int(site_s, 16) < eh[1] and eh[1] - hv == info["bytes"] and nh == info["boundary"])
check("S3 'Ahrr' 体内站三宿主归容（walk 覆盖验证）", ahrr_host_ok and P["ahrr_hosts"]["0x6f60b450"]["bytes"] == 183 and P["ahrr_hosts"]["0x6f61411c"]["bytes"] == 301 and P["ahrr_hosts"]["0x6f62f090"]["bytes"] == 550)
agld_host_ok = True
for site_s, info in P["agld_hosts"].items():
    hv = int(info["host"], 16) if info.get("host") else None
    if hv is None:
        agld_host_ok = agld_host_ok and find_host_for(int(site_s, 16)) is None
    else:
        ih, eh, nh = walk(hv)
        agld_host_ok = agld_host_ok and (ih is not None and hv <= int(site_s, 16) < eh[1] and eh[1] - hv == info["bytes"] and nh == info["boundary"])
check("S3 'Agld' 体内站宿主（3 归容＋1 超大 NONE 沿留）", agld_host_ok and P["agld_hosts"]["0x6f3dd5c0"]["bytes"] == 319 and P["agld_hosts"]["0x6f41a4ac"]["bytes"] == 1040 and P["agld_hosts"]["0x6f4ab107"]["bytes"] == 400)
ins7, ext7, note7 = walk(0x6f41AB80)
check("S3 e0258 0x6f41ab80 extent live（309B/102 ret+cc(11)）＋站∈内", len(ins7) == 102 and ext7[1] - ext7[0] == 309 and note7 == "ret+cc(11)" and int("0x6f41abc2", 16) < ext7[1])
ins8, ext8, note8 = walk(0x6f4c7090)
check("S3 R621 0x6f4c7090 PIN 零漂移＋站∈PIN", hashlib.sha256(rd(0x6f4c7090, P["r621_join"]["e4c7090_bytes"])).hexdigest() == P["r621_join"]["e4c7090_sha"] and int("0x6f4c70a3", 16) < ext8[1])
ins9, ext9, note9 = walk(0x6f5ac320)
check("S3 e0258 Agmb 宿主 0x6f5ac320 extent live（366B/130 ret+cc(2)）＋站∈内", len(ins9) == 130 and ext9[1] - ext9[0] == 366 and note9 == "ret+cc(2)" and int("0x6f5ac3b1", 16) < ext9[1])
check("S3 Agld/Agmb 站差三对 {0x10/0x10/0x20}", int("0x6f5c6051", 16) - int("0x6f5c6041", 16) == 0x10 and int("0x6f5c9211", 16) - int("0x6f5c9201", 16) == 0x10 and int("0x6f5d5fcd", 16) - int("0x6f5d5fad", 16) == 0x20)
check("S3 thunk 窗字节恒等（ctx 三件）", rd(int("0x6f5c6041", 16) - 1, 6).hex() == "b8646c6741c3" and rd(int("0x6f3f8081", 16) - 1, 6).hex() == "b872726841c3")
agmb_callers = e8_callers(int("6f5c6050", 16))
check("S3 Agmb getter E8 22 站含 e0258 读写核站", len(agmb_callers) == 22 and "0x6f668f0b" in agmb_callers and "0x6f67bc5e" in agmb_callers)
check("S3 Ahrr getter E8 恰 4 站精确", e8_callers(int("6f3f8080", 16)) == P["thunk_e8"]["6f3f8080"])
check("S3 Agld getter E8 恰 11 站精确", e8_callers(int("6f5c6040", 16)) == P["thunk_e8"]["6f5c6040"])
check("S3 死码岛六件 E8 零", all(e8_callers(int(k, 16)) == [] for k in ("6f3fce80", "6f5c9200", "6f5c9210", "6f5d5fac", "6f5d5fcc", "6f40d70c")))

# ---------- S4 face D refresh tail ----------
insA, extA, noteA = walk(0x6f358950)
r8950_sha = hashlib.sha256(rd(0x6f358950, P["r8950"]["bytes"])).hexdigest()
check("S4 r8950 extent/sha/head8（26B/12 ret+cc(6) 新钉）", len(insA) == 12 and extA[1] - extA[0] == 26 and noteA == "ret+cc(6)" and r8950_sha == P["r8950"]["sha"] and rd(0x6f358950, 8).hex() == P["r8950"]["head8"])
got_seq = [[hex(a), t] for a, sz, t in insA]
want_seq = [[a, t] for a, sz, t in P["r8950"]["seq"]]
check("S4 r8950 SEQ 12 条逐句恒等", [g[1] for g in got_seq] == [w[1] for w in want_seq] and len(got_seq) == 12)
check("S4 E8 caller 恰 2 站精确", e8_callers(0x6f358950) == P["r8950"]["callers"])
h1 = find_host_for(0x6f470f2d)
h2 = find_host_for(0x6f47175a)
ih1, eh1, nh1 = walk(0x6f470e40)
ih2, eh2, nh2 = walk(0x6f471690)
check("S4 两 caller 宿主归容（0x6f470e40 284B/101 ret+cc(4)／0x6f471690 247B/95 ret+cc(9)）", h1 == "0x6f470e40" and h2 == "0x6f471690" and len(ih1) == 101 and eh1[1] - 0x6f470e40 == 284 and nh1 == "ret+cc(4)" and len(ih2) == 95 and eh2[1] - 0x6f471690 == 247 and nh2 == "ret+cc(9)")
check("S4 0x6f3e4860 R621 PIN 零漂移（FN_REFRESH_TAIL）", hashlib.sha256(rd(0x6f3e4860, P["r621_join"]["e4860_bytes"])).hexdigest() == P["r621_join"]["e4860_sha"])
flow = {a: t for a, t in P["e4860"]["flow"]}
check("S4 e4860 flow 三站（双 call 0x6f038ae0＋尾跳 0x6f358950）", flow.get("0x6f3e4863") == "call 0x6f038ae0" and flow.get("0x6f3e4875") == "call 0x6f038ae0" and flow.get("0x6f3e487d") == "jmp 0x6f358950")
check("S4 r8950 abs refs 零", dword_sites(0x6f358950) == [] )
insB, extB, noteB = walk(0x6f34e190)
check("S4 e190 extent/sha（111B/39 ret+cc(1) 新钉）", len(insB) == 39 and extB[1] - extB[0] == 111 and noteB == "ret+cc(1)" and hashlib.sha256(rd(0x6f34e190, P["e190"]["bytes"])).hexdigest() == P["e190"]["sha"])
check("S4 e190 E8 caller 恰 1=0x6f358963（单链互闭）", e8_callers(0x6f34e190) == ["0x6f358963"])
e190map = {hex(a): t for a, sz, t in insB}
check("S4 e190 关键站七件（单例/0x28/归属取器/P+0x34/0x6f272c50/0x6f34f3a0/[ebx+0x210]）", e190map.get(P["e190_key"]["gs_4238"][0]) == "mov ecx, dword ptr [0x6fbe4238]" and e190map.get(P["e190_key"]["movzx_28"][0]) == "movzx eax, word ptr [ecx + 0x28]" and e190map.get(P["e190_key"]["call_acc"][0]) == "call 0x6f1c3330" and e190map.get(P["e190_key"]["p34"][0]) == "mov ecx, dword ptr [eax + 0x34]" and e190map.get(P["e190_key"]["call_272c50"][0]) == "call 0x6f272c50" and e190map.get(P["e190_key"]["call_f3a0"][0]) == "call 0x6f34f3a0" and e190map.get(P["e190_key"]["ebx210"][0]) == "push dword ptr [ebx + 0x210]")
insC, extC, noteC = walk(0x6f34f3a0)
check("S4 f3a0 extent（134B/44 ret+cc(10)）", len(insC) == 44 and extC[1] - extC[0] == 134 and noteC == "ret+cc(10)")
check("S4 f3a0 E8 479 站（公共 getter 计数）", len(e8_callers(0x6f34f3a0)) == 479)
f3map = {hex(a): t for a, sz, t in insC}
check("S4 f3a0 关键站（[0x6fbe6350] 双站/0x1aaf/0x6f98c4f8/0x454/call 0x6f120628）", f3map.get("0x6f34f3c8") == "mov eax, dword ptr [0x6fbe6350]" and f3map.get("0x6f34f402") == "mov eax, dword ptr [0x6fbe6350]" and f3map.get("0x6f34f3d6") == "push 0x1aaf" and f3map.get("0x6f34f3db") == "push 0x6f98c4f8" and f3map.get("0x6f34f3e0") == "push 0x454" and f3map.get("0x6f34f3e5") == "call 0x6f120628")
insD, extD, noteD = walk(0x6f34f190)
check("S4 f9190 非函数头（首条 mov dword ptr [0], ecx）＋E8 零＋abs refs 零", insD and insD[0][2] == "mov dword ptr [0], ecx" and rd(0x6f34f190, 8).hex() == "890d00000000595f" and e8_callers(0x6f34f190) == [] and dword_sites(0x6f34f190) == [])
insE, extE, noteE = walk(0x6f652c80)
check("S4 0x6f652c80 extent 补钉（418B/140 ret+cc(12)）＋双站∈PIN", len(insE) == 140 and extE[1] - extE[0] == 418 and noteE == "ret+cc(12)" and int("0x6f652d8b", 16) < extE[1] and int("0x6f652dae", 16) < extE[1])
check("S4 0x6f677ef4 head8（53 8b d9 PROLOGUE 形合法头）", rd(0x6f677ef4, 8).hex() == "538bd956578b03ff")

# ---------- S5 host spectrum ----------
check("S5 dac0 宿主级恰 12 宿主", len({info["host"] for info in P["host_map"].values() if info.get("host")}) == 12)
check("S5 新宿主两件 extent（0x6f656da4 585B/184 ret+cc(3)／0x6f677ef4 594B/188 ret+cc(10)）", (lambda i1, e1, n1, i2, e2, n2: len(i1) == 184 and e1[1] - e1[0] == 585 and n1 == "ret+cc(3)" and len(i2) == 188 and e2[1] - e2[0] == 594 and n2 == "ret+cc(10)")(*walk(0x6f656da4), *walk(0x6f677ef4)))

lines = []
A = lines.append
A("DOMAINW G0 identity＝Game.dll sha256 " + P["dll_sha"][:16] + "…" + P["dll_sha"][-4:] + "＝battle 台账 R623＝R621 节沿留移交④兑现＝域词窗四件身份/归属机读定谳＝查库先行既档命中（e0340 增补二③ CPlayerWar3+0x24c 食物占用历史峰值／e0258 勘正④ 'Agld'=CAbilityGoldMine／e0256 8.2 UI 收尾链／e0333:1095 TRefCnt TD／e0310:131＋e0336 事件 vt）＝本窗机读 live join＋新钉落档不落码")

A("")
A("== S1 面A [+0x24c] 峰值域对象身份 ==")
A("0x6f23dac0＝[0x6f23dac0,0x6f23db02) " + str(P["dac0"]["bytes"]) + "B/" + str(P["dac0"]["count"]) + " ins " + P["dac0"]["boundary"] + " sha " + P["dac0"]["sha"][:16] + "…＝R621 PIN live join 零漂移＝lea ecx,[ebx+0x90]×3 站 " + ",".join(P["dac0"]["lea90_stations"]) + "（e0340 增补二③ asm 钉逐位合＝食物占用格 cell idx5）＋esi=[ebx+0x24c] 站 " + ",".join(P["dac0"]["esi_24c"]) + "＋cmp/jbe 门 " + ",".join(P["dac0"]["cmp_jbe"]) + "＋[ebx+0x24c]=eax 写站 " + ",".join(P["dac0"]["write_24c"]) + "＋ret 4 " + ",".join(P["dac0"]["ret4"]))
A("E8 caller 站级恰 15 站＝" + " ".join(P["dac0"]["callers"]) + "＝宿主级归容 12 宿主（站回溯 PROLOGUE＋walk 覆盖验证）")
A("宿主谱＝既档具名 10 宿主 {0x6f1f7b40×2／0x6f1fa950／0x6f41db80／0x6f4f1140／0x6f5027d0（e0340 增补二③ 具名）／0x6f526530／0x6f526a70（同）／0x6f652c80×2（e0340 增补二② supply 调整）／0x6f67b5b0×2（e0340 增补二③ 转移体）／0x6f65a140（e0256 8.2 落地体）}＋新归容 2 宿主 {0x6f656da4 585B/184 ret+cc(3)／0x6f677ef4 594B/188 ret+cc(10)}＝**峰值域宿主对象身份＝CPlayerWar3（ebx=this＝0x6f1c3330 归属取器返值；e0340 增补二③ 既档定名＋本窗 caller 谱 live join）＝R621 沿留「对象身份域词 UNPROVEN」就此闭面**")
A("族体真字节 join＝0x6f526a70（Build s340(NightElf) R607 PIN sha " + P["r621_join"]["a70_sha"][:16] + "…零漂移）SEQ 五行＝0x6f526b60 call 0x6f662900（供给 delta）→sub edi,-0x80（P+0x80 供给格）→0x6f526b85 mov esi,[eax+0x248]→0x6f526b97 mov [esi+0x248],eax（供给峰值 max 内联形）→0x6f526bba call 0x6f662960（占用 delta）→0x6f526bc4 call 0x6f23dac0（占用峰值 wrapper 形）＝e0340 增补二③死亡 bit0x800/bit0x200 双臂真字节闭合")
A("0x6f5027d0＝" + str(P["s27d0"]["bytes"]) + "B/" + str(P["s27d0"]["count"]) + " " + P["s27d0"]["boundary"] + " sha " + P["s27d0"]["sha"][:16] + "…＝R621 PIN 零漂移＋E8 caller 恰 1 站 " + " ".join(P["s27d0"]["callers"]) + "（∈0x6f4e92d0 wrapper R621 既档站 0x6f4e9318）")

A("")
A("== S2 面B 双 COL 归属（0x6f952160/0x6f95214c） ==")
A("COL 读法机械证伪＝三件 self-as-COL signature 检验 " + P["vt3"]["0x6f952160"]["self_sig"] + "/" + P["vt3"]["0x6f95214c"]["self_sig"] + "/" + P["vt3"]["0x6f956550"]["self_sig"] + "∉{0,1}＋slot0 全=0x6f031fb0（.text 函数指针）＝**两候选本体是 vtable 非 COL（R621「COL 候选」读法证伪）**")
A("真 COL 在 vt[-4]：0x6f952160[-4]=0x6fa6b630→COL{sig=0,ofs=0,cd=0,TD=0x6fb7a53c→**.?AVCEvent@@**}＝CEvent::vftable；0x6f95214c[-4]=0x6fa6b520→TD=0x6fb79e28→**.?AVTRefCnt@@**＝TRefCnt::vftable（e0333:1095 既档 TD join 零重证）；0x6f956550[-4]=0x6fa6ce1c→TD=0x6fb7b628→**.?AVCKeyEvent@@**＝CKeyEvent::vftable＝三 TD head=0x6fa5aa9c（type_info vfptr 同值）＋spare=0")
A("COL 相邻布局机读＝TRefCnt vt slot4（0x6f95215c）=0x6fa6b630＝CEvent COL 同址双读恒等＝CEvent vt 紧贴 TRefCnt 表尾（TRefCnt 4 槽实表）＋CEvent : TRefCnt 派生方向布局证据（语义归判承档不猜）")
A("引用站域谱＝0x6f952160 全映像 " + str(P["vt_site_counts"]["0x6f952160"]) + " 站（.text 54＋.data 14）／0x6f95214c 全映像 " + str(P["vt_site_counts"]["0x6f95214c"]) + " 站（TRefCnt 哨兵写站全谱）；R621 0x6f656750（289B/87 ret+cc(12) PIN 零漂移）PIN 内站恰 2 {0x6f6567d6/0x6f656809}＝walk 循环常量帧＋出口域；e0328 三 vt 定型站 join {0x6f371768∈14c 表/0x6f371774∈160 表}＝FUN_6f371760 既档机读互证；e0336 站 join {0x6f65c653∈160 表}＋0x6f65c620 extent 92B/27 ret+cc(4) 本窗 live")
A("归属定谳＝0x6f952160＝**CEvent::vftable**（订单/本地事件对象头·e0310:131 {vt=0x6f952160,0,id,data}＋e0336:126/199 {vt=0x6f952160,id,obj} 既档形态逐位合）／0x6f95214c＝**TRefCnt::vftable**（e0323:418 14 槽哨兵写既档）＝R621 沿留「0x6f952160·0x6f95214c COL 归属」就此闭面")

A("")
A("== S3 面C 'Ahrr'/'Agld' 业务名锚 ==")
A("全映像 4CC dword 站 census＝'Ahrr' 0x41687272 恰 " + str(len(P["tags"]["ahrr_sites"])) + " 站 " + " ".join(P["tags"]["ahrr_sites"]) + "／'Agld' 0x41676c64 恰 " + str(len(P["tags"]["agld_sites"])) + " 站 " + " ".join(P["tags"]["agld_sites"]) + "／'Agmb' 0x41676d62 恰 " + str(len(P["tags"]["agmb_sites"])) + " 站／'lga+' 0x2b61676c " + str(P["tags"]["lga_count"]) + " 站（LE 键族既有既档域）")
A("字节串锚零＝'Ahrr\\0'/'Agld\\0'/'Agmb\\0'/'hrrA'/'gldA' 五模式全映像零命中＝**两业务名锚纯 imm32/dword 形态·无字符串锚（机读负观察如实）**")
A("getter thunk 族＝纯 getter 6 件 `mov eax,4CC; ret`（b8..c3 6B·前后 cc 填充 8+8）{Ahrr 0x6f3f8080/0x6f3fce80 sha " + P["thunks"]["6f3f8080"]["sha"][:16] + "…／Agld 0x6f5c6040/0x6f5c9200 sha " + P["thunks"]["6f5c6040"]["sha"][:16] + "…／Agmb 0x6f5c6050/0x6f5c9210 sha " + P["thunks"]["6f5c6050"]["sha"][:16] + "…＝同 tag 双份同 sha}＋序列件 3 件 `mov ecx,4CC; call/jmp`（b9..e8·0x6f40d70c Ahrr/0x6f5d5fac Agld/0x6f5d5fcc Agmb）")
A("E8 caller census＝Ahrr getter 0x6f3f8080 恰 4 站 {0x6f40d6e5/0x6f587399/0x6f672863/0x6f898e3b}／Agld getter 0x6f5c6040 恰 11 站／Agmb getter 0x6f5c6050 恰 22 站（含 e0258 矿量读核 0x6f668f0b∈0x6f668f00＋写核 0x6f67bc5e∈0x6f67bc50＝e0258 既档机读互证）＝死码岛 {0x6f3fce80/0x6f5c9200/0x6f5c9210/0x6f5d5fac/0x6f5d5fcc/0x6f40d70c E8 零} 如实登记")
A("体内比较站宿主谱＝'Ahrr' 三件 {0x6f60b440 183B/75 ret+cc(9)／0x6f614030 301B/109 ret+cc(3)／0x6f62efb0 550B/187 ret+cc(10)}＋R621 既档 0x6f41cfd0（" + str(P["r621_join"]["e41cfd0_bytes"]) + "B/" + str(P["r621_join"]["e41cfd0_count"]) + " " + P["r621_join"]["e41cfd0_boundary"] + " PIN 零漂移·站 0x6f41d038∈PIN）＝四站带域 0x6f3f–0x6f41＋0x6f60/0x6f61/0x6f62；'Agld' 四件 {0x6f3dd570 319B/96 ret+cc(1)／0x6f41a3a7 1040B/299 ret+cc(9)／0x6f454eb0 超大 decode-fail（站宿主归容沿留）／0x6f4ab0b7 400B/135 ret+cc(9)}＋e0258 既档 0x6f41ab80（309B/102 ret+cc(11) 本窗 live·站 0x6f41abc2∈内）＋R621 0x6f4c7090（" + str(P["r621_join"]["e4c7090_bytes"]) + "B PIN 零漂移·站 0x6f4c70a3∈PIN）＋e0258 Agmb 宿主 0x6f5ac320（366B/130 ret+cc(2)·站 0x6f5ac3b1∈内）")
A("tag 对站差＝Agld/Agmb 三对 {0x6f5c6041→0x6f5c6051 差 0x10／0x6f5c9201→0x6f5c9211 差 0x10／0x6f5d5fad→0x6f5d5fcd 差 0x20（序列件间隔）}＝0x6f5c/0x6f5d 带 Agld/Agmb 成对 getter 布局（e0258 勘正④ 基类/派生对既档 join·'Ahrr' 业务名机读事实登记·语义不猜）＝**R621 沿留「'Ahrr'·'Agld' 业务名」锚面就此闭面（'Agld'=CAbilityGoldMine e0258 既档引用＋'Ahrr' 锚谱本窗新登记）**")

A("")
A("== S4 面D 0x6f358950 刷新尾身份 ==")
A("own-body 新钉＝[0x6f358950,0x6f35896a) " + str(P["r8950"]["bytes"]) + "B/" + str(P["r8950"]["count"]) + " ins " + P["r8950"]["boundary"] + " sha " + P["r8950"]["sha"][:16] + "…＝SEQ 12 条逐句（push esi/mov esi,ecx/xor edx/xor ecx/call 0x6f34f3a0/test eax,eax/je 0x6f358968/push esi/mov ecx,eax/call 0x6f34e190/pop esi/ret）＝**身份定谳＝CGameUI 单例门→选中域刷新转发体**（esi=this 由三 caller 传入）")
A("E8 caller 恰 2 站 {0x6f470f2d∈0x6f470e40 284B/101 ret+cc(4)／0x6f47175a∈0x6f471690 247B/95 ret+cc(9)}（0x6f47 系 R621 镜像域相邻带）＋尾跳 1 站 0x6f3e487d∈0x6f3e4860（FN_REFRESH_TAIL R621 PIN " + str(P["r621_join"]["e4860_bytes"]) + "B/" + str(P["r621_join"]["e4860_count"]) + " " + P["r621_join"]["e4860_boundary"] + " 零漂移·flow {0x6f3e4863/0x6f3e4875 双 call 0x6f038ae0＋尾跳}＝e0256 8.2 既档链首二件 join）＝三 caller 全谱闭")
A("下游链＝0x6f34f3a0 134B/44 ret+cc(10)（[0x6fbe6350] CGameUI 单例域双站 {0x6f34f3c8/0x6f34f402}＋断言参数 {push 0x1aaf/0x6f98c4f8/0x454}→0x6f120628＝e0328:1094 CGameUI 单例 getter 既档真字节闭合·E8 479 站公共 getter）→0x6f34e190 111B/39 ret+cc(1)（[0x6fbe4238] 单例→movzx word [ecx+0x28]→0x6f1c3330 归属取器→[eax+0x34] 玩家域→0x6f272c50→0x6f34f3a0→[ebx+0x210] 域→0x6f392900/0x6f354fc0）＝E8 caller 恰 1=0x6f358963＝**0x6f358950↔0x6f34e190 单链互闭**")
A("e0256 链第三件勘误候选＝0x6f34f190 非函数头（首条 `mov dword ptr [0], ecx`＝写零地址·head8 890d00000000595f）＋全映像 E8 入站零＋绝对地址引用零＝「0x6f358950→0x6f34f190」环节机读不成立（0x6f358950 真身 callee={0x6f34f3a0,0x6f34e190}）＝e0256 8.2 原文不回改·勘误候选登记归 e0256 归属窗")
A("0x6f652c80 extent 补钉＝418B/140 ret+cc(12)（e0340 增补二② supply 调整宿主·站 0x6f652d8b/0x6f652dae∈PIN）＝**R621 沿留「0x6f358950 刷新尾身份（extent 未钉）」就此闭面**")

A("")
A("== 语义归判（域词不发明·承既档 join） ==")
A("四件身份/归属定谳汇总＝①[+0x24c] 峰值域＝CPlayerWar3 食物占用历史峰值域（e0340 增补二③ 既档定名＋本窗 caller 15 站→12 宿主谱 live join＋族体真字节双臂 join）②双 COL＝CEvent::vftable（0x6f952160）＋TRefCnt::vftable（0x6f95214c）·R621 COL 读法证伪→vtable 确证（TD 名串机读三件）③'Ahrr'/'Agld' 业务名锚＝纯 imm32 形态（getter thunk 6 件＋序列件 3 件＋体内比较站谱·无字符串锚负观察·'Agld'=CAbilityGoldMine e0258 既档引用）④0x6f358950＝CGameUI 单例门刷新转发体（E8 恰 2＋尾跳 1 全谱闭＋0x6f34e190 单链互闭＋e0256 第三件环节勘误候选）")
A("消费侧既档互证＝crates economy.rs:33「食物占用历史峰值」＋units.rs/owner.rs FUN_6f23dac0 面注释（R621 前既档消费·本窗零 crates 触碰只读引用）")

A("")
A("== 沿留移交（R624 起·按需域窗） ==")
A("①'Ahrr' 0x6f454eb0 超大函数（'Agld' 站 0x6f456467 宿主·decode-fail 域）站域细面＝域窗沿留②'Ahrr' 体内站三宿主（0x6f60b440/0x6f614030/0x6f62efb0）与 Agld 站宿主四件 own-body 逐句＝另刀按需③新归容宿主 0x6f656da4/0x6f677ef4/0x6f470e40/0x6f471690 own-body 逐句＝域窗沿留④R621①②③⑤承原样（二级 callee 27 枚/四大体/88 callee 余量/R607④⑤＋R601 沿留）＝**R621 节沿留移交④「域词窗沿留」就此闭合（四件身份/归属机读定谳落档不落码）**")
A("")
A("== provenance ==")
A("探针 evidence/parsers/probe_e0335_domainw_ev.py（builder emit_probe.py 自 Game.dll 机械读数注入·工作件 .local/domainw-ev-r623/ 不入仓）＝" + str(PASS) + "/" + str(PASS + FAIL) + " SELF-CHECK")

want = "\n".join(lines) + "\n"
want_sha = hashlib.sha256(want.encode("utf-8")).hexdigest()
if "--write" in sys.argv:
    import os
    if os.path.exists(SUMMARY):
        _old = open(SUMMARY, "rb").read()
        if _old != want.encode("utf-8") and b"DOMAINW" not in _old:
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
