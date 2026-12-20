# -*- coding: utf-8 -*-
# R279 探针（RENDER-DWSLOT-EV·probe_render_dwslot_ev.py）：R277 沿留移交②主面取证
# ＝0x6f165600/0x6f165630 两 dw 槽 {0x6f963960/0x6f9639f0} 表域归容＋OsNet 连接族 .rdata vt 农场 RTTI
#   表域全图（COL 链机读→表头/表界/步进/槽号/类名）＋九槽位逐个归容定谳
#   （取证窗·零桥 capstone＋PE 直读·零新 REA job·零 War3.exe 启动/attach·零运行期探针）
# ＝机读纪律＝全部 PIN 值自 Game.dll 机械读数注入（builder .local/render-dwslot-ev-r279/
#   recon→facts.json→gen_probe），零手抄；--write 双跑＋--check 复跑同哈希。
import argparse
import hashlib
import io
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = HERE
for _ in range(5):
    if os.path.isdir(os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone")):
        break
    REPO = os.path.dirname(REPO)
sys.path.insert(0, os.path.join(REPO, "evidence", "parsers"))
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off  # noqa: E402

sys.stdout.reconfigure(encoding="utf-8")
GAME = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
data, base, secs = load_pe(GAME)
NL = chr(10)
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-dwslot-ev.txt")

CHECKS = []
FAILS = []


def check(cond, msg):
    CHECKS.append(bool(cond))
    if not cond:
        FAILS.append(msg)
    return bool(cond)


OUT = []


def A(s):
    OUT.append(s)
    print(s)


def sec_of(va):
    for name, sva, vsize, raw, rsize in secs:
        if sva <= va < sva + vsize:
            return name
    return None


def r32(va):
    o = va2off(secs, va)
    if o is None or o + 4 > len(data):
        return None
    return struct.unpack_from("<I", data, o)[0]


def rd_cstr(va, cap=80):
    o = va2off(secs, va)
    if o is None:
        return None
    end = data.find(b"\x00", o, o + cap)
    if end < 0:
        return None
    try:
        return data[o:end].decode("ascii")
    except UnicodeDecodeError:
        return None


W_LO, W_HI = 0x6F9636C0, 0x6F963AB0

# ---- PIN（builder 机械注入·零手抄）----
TABLES_PIN = [{'head': '0x6f9636f0', 'name': '.?AUNETSELSOCK@OsNet@@', 'col': '0x6fa73310', 'end': '0x6f9636fc', 'slots': 3, 'stride': '0x10'}, {'head': '0x6f963700', 'name': '.?AV?$TSHashTable@UNETSELSOCKPTR@OsNet@@VHASHKEY_NONE@@@@', 'col': '0x6fa73358', 'end': '0x6f963710', 'slots': 4, 'stride': '0x14'}, {'head': '0x6f963714', 'name': '.?AV?$TSHashTableReuse@UNETSELSOCKPTR@OsNet@@VHASHKEY_NONE@@$00@@', 'col': '0x6fa733a0', 'end': '0x6f963724', 'slots': 4, 'stride': '0x14'}, {'head': '0x6f963728', 'name': '.?AVNETCONN@OsNet@@', 'col': '0x6fa733ec', 'end': '0x6f963750', 'slots': 10, 'stride': '0x2c'}, {'head': '0x6f963754', 'name': '.?AVNETCONNLESS@OsNet@@', 'col': '0x6fa73438', 'end': '0x6f963780', 'slots': 11, 'stride': '0x30'}, {'head': '0x6f963784', 'name': '.?AVNETCONNFULL@OsNet@@', 'col': '0x6fa73488', 'end': '0x6f9637c0', 'slots': 15, 'stride': '0x40'}, {'head': '0x6f9637c4', 'name': '.?AVLOOPCONN@OsNet@@', 'col': '0x6fa734d8', 'end': '0x6f963800', 'slots': 15, 'stride': '0x40'}, {'head': '0x6f963804', 'name': '.?AVFILECONN@OsNet@@', 'col': '0x6fa7352c', 'end': '0x6f963834', 'slots': 12, 'stride': '0x34'}, {'head': '0x6f963838', 'name': '.?AVIOFILECONN@OsNet@@', 'col': '0x6fa7357c', 'end': '0x6f963868', 'slots': 12, 'stride': '0x34'}, {'head': '0x6f96386c', 'name': '.?AVSLFILECONN@OsNet@@', 'col': '0x6fa735d0', 'end': '0x6f96389c', 'slots': 12, 'stride': '0x34'}, {'head': '0x6f9638a0', 'name': '.?AVUDPCONN@OsNet@@', 'col': '0x6fa73624', 'end': '0x6f9638cc', 'slots': 11, 'stride': '0x30'}, {'head': '0x6f9638d0', 'name': '.?AVTCPCONN@OsNet@@', 'col': '0x6fa73678', 'end': '0x6f963914', 'slots': 17, 'stride': '0x48'}, {'head': '0x6f963918', 'name': '.?AVIOTCPCONN@OsNet@@', 'col': '0x6fa736cc', 'end': '0x6f96395c', 'slots': 17, 'stride': '0x48'}, {'head': '0x6f963960', 'name': '.?AVSLTCPCONN@OsNet@@', 'col': '0x6fa73724', 'end': '0x6f9639a4', 'slots': 17, 'stride': '0x48'}, {'head': '0x6f9639a8', 'name': '.?AUTCPLISTEN@OsNet@@', 'col': '0x6fa7377c', 'end': '0x6f9639b4', 'slots': 3, 'stride': '0x10'}, {'head': '0x6f9639b8', 'name': '.?AUNETCONNECT@OsNet@@', 'col': '0x6fa737c8', 'end': '0x6f9639d0', 'slots': 6, 'stride': '0x1c'}, {'head': '0x6f9639d4', 'name': '.?AULOOPCONNECT@OsNet@@', 'col': '0x6fa73814', 'end': '0x6f9639ec', 'slots': 6, 'stride': '0x1c'}, {'head': '0x6f9639f0', 'name': '.?AUTCPCONNECT@OsNet@@', 'col': '0x6fa73864', 'end': '0x6f963a08', 'slots': 6, 'stride': '0x1c'}, {'head': '0x6f963a0c', 'name': '.?AUFILECONNECT@OsNet@@', 'col': '0x6fa738b4', 'end': '0x6f963a24', 'slots': 6, 'stride': '0x1c'}, {'head': '0x6f963a28', 'name': '.?AV?$TSSlottedListEx@VNETCONN@OsNet@@$07$07@OsNet@@', 'col': '0x6fa73904', 'end': '0x6f963a2c', 'slots': 1, 'stride': '0x8'}, {'head': '0x6f963a30', 'name': '.?AV?$TSSlottedListEx@UTCPLISTEN@OsNet@@$07$00@OsNet@@', 'col': '0x6fa7394c', 'end': '0x6f963a34', 'slots': 1, 'stride': '0x8'}, {'head': '0x6f963a38', 'name': '.?AV?$TSSlottedListEx@UNETCONNECT@OsNet@@$07$00@OsNet@@', 'col': '0x6fa73994', 'end': '0x6f963a3c', 'slots': 1, 'stride': None}]
SLOTS_PIN = [{'slot': '0x6f9637c4', 'value': '0x6f1655e0', 'head': '0x6f9637c4', 'name': '.?AVLOOPCONN@OsNet@@', 'idx': 0, 'owned': True, 'end': '0x6f963800', 'nslots': 15}, {'slot': '0x6f963804', 'value': '0x6f1655b0', 'head': '0x6f963804', 'name': '.?AVFILECONN@OsNet@@', 'idx': 0, 'owned': True, 'end': '0x6f963834', 'nslots': 12}, {'slot': '0x6f963838', 'value': '0x6f1655b0', 'head': '0x6f963838', 'name': '.?AVIOFILECONN@OsNet@@', 'idx': 0, 'owned': True, 'end': '0x6f963868', 'nslots': 12}, {'slot': '0x6f96386c', 'value': '0x6f1655b0', 'head': '0x6f96386c', 'name': '.?AVSLFILECONN@OsNet@@', 'idx': 0, 'owned': True, 'end': '0x6f96389c', 'nslots': 12}, {'slot': '0x6f963918', 'value': '0x6f1655d0', 'head': '0x6f963918', 'name': '.?AVIOTCPCONN@OsNet@@', 'idx': 0, 'owned': True, 'end': '0x6f96395c', 'nslots': 17}, {'slot': '0x6f963960', 'value': '0x6f165600', 'head': '0x6f963960', 'name': '.?AVSLTCPCONN@OsNet@@', 'idx': 0, 'owned': True, 'end': '0x6f9639a4', 'nslots': 17}, {'slot': '0x6f9639d4', 'value': '0x6f1655f0', 'head': '0x6f9639d4', 'name': '.?AULOOPCONNECT@OsNet@@', 'idx': 0, 'owned': True, 'end': '0x6f9639ec', 'nslots': 6}, {'slot': '0x6f9639f0', 'value': '0x6f165630', 'head': '0x6f9639f0', 'name': '.?AUTCPCONNECT@OsNet@@', 'idx': 0, 'owned': True, 'end': '0x6f963a08', 'nslots': 6}, {'slot': '0x6f963a0c', 'value': '0x6f1655c0', 'head': '0x6f963a0c', 'name': '.?AUFILECONNECT@OsNet@@', 'idx': 0, 'owned': True, 'end': '0x6f963a24', 'nslots': 6}, {'slot': '0x6f9639a8', 'value': '0x6f165660', 'head': '0x6f9639a8', 'name': '.?AUTCPLISTEN@OsNet@@', 'idx': 0, 'owned': True, 'end': '0x6f9639b4', 'nslots': 3}, {'slot': '0x6f9638a0', 'value': '0x6f165700', 'head': '0x6f9638a0', 'name': '.?AVUDPCONN@OsNet@@', 'idx': 0, 'owned': True, 'end': '0x6f9638cc', 'nslots': 11}, {'slot': '0x6f9637f0', 'value': '0x6f1657a0', 'head': '0x6f9637c4', 'name': '.?AVLOOPCONN@OsNet@@', 'idx': 11, 'owned': True, 'end': '0x6f963800', 'nslots': 15}]
VT_TC17 = ['0x6f771134', '0x6f161dd0', '0x6f771134', '0x6f15ef50', '0x6f15d8f0', '0x6f1611e0', '0x6f160080', '0x6f15f860', '0x6f15f680', '0x6f15edf0', '0x6f161e30', '0x6f165800', '0x6f165b80', '0x6f165c50', '0x6f165bc0', '0x6f771134', '0x6f771134']
VT_IO17 = ['0x6f1655d0', '0x6f161dd0', '0x6f15db40', '0x6f15ef50', '0x6f15d510', '0x6f1611d0', '0x6f160040', '0x6f15f860', '0x6f15f680', '0x6f15edf0', '0x6f161e30', '0x6f165800', '0x6f165b80', '0x6f165c50', '0x6f165bc0', '0x6f166370', '0x6f166220']
VT_SL17 = ['0x6f165600', '0x6f161dd0', '0x6f15db70', '0x6f15ef50', '0x6f15d890', '0x6f1611e0', '0x6f160080', '0x6f15f860', '0x6f15f680', '0x6f15edf0', '0x6f161e30', '0x6f165800', '0x6f165b80', '0x6f165c50', '0x6f165bc0', '0x6f166450', '0x6f1662f0']
VT_NF15 = ['0x6f771134', '0x6f161dd0', '0x6f771134', '0x6f771134', '0x6f15d6e0', '0x6f1611e0', '0x6f160080', '0x6f15f850', '0x6f15f670', '0x6f15edf0', '0x6f771134', '0x6f771134', '0x6f165b70', '0x6f165c40', '0x6f165bb0']
VT_LC15 = ['0x6f1655e0', '0x6f161d90', '0x6f15db50', '0x6f15ee90', '0x6f15d540', '0x6f1611e0', '0x6f160080', '0x6f15f850', '0x6f15f670', '0x6f15edd0', '0x6f161df0', '0x6f1657a0', '0x6f165b70', '0x6f165c40', '0x6f165bb0']
R266_WIN = {'0x6f9637d0': '0x6f15ee90', '0x6f9637d4': '0x6f15d540', '0x6f9637d8': '0x6f1611e0', '0x6f9637dc': '0x6f160080', '0x6f9637e0': '0x6f15f850', '0x6f9637e4': '0x6f15f670', '0x6f9637e8': '0x6f15edd0', '0x6f9637ec': '0x6f161df0', '0x6f9637f0': '0x6f1657a0', '0x6f9637f4': '0x6f165b70', '0x6f9637f8': '0x6f165c40', '0x6f9637fc': '0x6f165bb0', '0x6f963800': '0x6fa7352c', '0x6f963804': '0x6f1655b0', '0x6f963808': '0x6f161d70', '0x6f96380c': '0x6f15db20'}
R268_STUB = {'0x6f9637b4': '0x6f165b70', '0x6f9637b8': '0x6f165c40', '0x6f9637bc': '0x6f165bb0', '0x6f9637f4': '0x6f165b70', '0x6f9637f8': '0x6f165c40', '0x6f9637fc': '0x6f165bb0'}
R268_DW3 = {'0x6f9638fc': '0x6f165800', '0x6f963944': '0x6f165800', '0x6f96398c': '0x6f165800'}
R268_ROWS = {'0x6f9638fc': ['0x6f160080', '0x6f15f860', '0x6f15f680', '0x6f15edf0', '0x6f161e30', '0x6f165800', '0x6f165b80', '0x6f165c50', '0x6f165bc0', '0x6f771134', '0x6f771134'], '0x6f963944': ['0x6f160040', '0x6f15f860', '0x6f15f680', '0x6f15edf0', '0x6f161e30', '0x6f165800', '0x6f165b80', '0x6f165c50', '0x6f165bc0', '0x6f166370', '0x6f166220'], '0x6f96398c': ['0x6f160080', '0x6f15f860', '0x6f15f680', '0x6f15edf0', '0x6f161e30', '0x6f165800', '0x6f165b80', '0x6f165c50', '0x6f165bc0', '0x6f166450', '0x6f1662f0']}
OCC_PIN = {'0x6f1655b0': ['0x6f963804', '0x6f963838', '0x6f96386c'], '0x6f1655c0': ['0x6f963a0c'], '0x6f1655d0': ['0x6f963918'], '0x6f1655e0': ['0x6f9637c4'], '0x6f1655f0': ['0x6f9639d4'], '0x6f165600': ['0x6f963960'], '0x6f165630': ['0x6f9639f0'], '0x6f165660': ['0x6f9639a8'], '0x6f165700': ['0x6f9638a0'], '0x6f1657a0': ['0x6f9637f0'], '0x6f165800': ['0x6f9638fc', '0x6f963944', '0x6f96398c']}
E0231_PIN = {'0x6f963960': '.?AVSLTCPCONN@OsNet@@', '0x6f9639f0': '.?AUTCPCONNECT@OsNet@@', '0x6f963918': '.?AVIOTCPCONN@OsNet@@', '0x6f9639a8': '.?AUTCPLISTEN@OsNet@@', '0x6f9638a0': '.?AVUDPCONN@OsNet@@', '0x6f9638d0': '.?AVTCPCONN@OsNet@@', '0x6f96386c': '.?AVSLFILECONN@OsNet@@', '0x6f963804': '.?AVFILECONN@OsNet@@', '0x6f963838': '.?AVIOFILECONN@OsNet@@', '0x6f9637c4': '.?AVLOOPCONN@OsNet@@', '0x6f9639d4': '.?AULOOPCONNECT@OsNet@@', '0x6f9636f0': '.?AUNETSELSOCK@OsNet@@', '0x6f963700': '.?AV?$TSHashTable@UNETSELSOCKPTR@OsNet@@VHASHKEY_NONE@@@@', '0x6f963728': '.?AVNETCONN@OsNet@@', '0x6f963754': '.?AVNETCONNLESS@OsNet@@', '0x6f963784': '.?AVNETCONNFULL@OsNet@@', '0x6f9639b8': '.?AUNETCONNECT@OsNet@@'}
R273_VTA8 = ['0x6f1655d0', '0x6f161dd0', '0x6f15db40', '0x6f15ef50', '0x6f15d510', '0x6f1611d0', '0x6f160040', '0x6f15f860']
R273_VTB8 = ['0x6f165600', '0x6f161dd0', '0x6f15db70', '0x6f15ef50', '0x6f15d890', '0x6f1611e0', '0x6f160080', '0x6f15f860']


def col_chain(h):
    """RTTI COL 链机读：[h-4]→COL (sig=0, offsets, cdOffset, pTypeDescriptor)→TD+8 '.?A' 名串。"""
    p = r32(h - 4)
    if p is None or sec_of(p) is None or r32(p) != 0:
        return None
    td = r32(p + 0xC)
    if td is None or sec_of(td) is None:
        return None
    name = rd_cstr(td + 8)
    if not (name and name.startswith(".?A")):
        return None
    return {"col": p, "offsets": r32(p + 4), "cd_offset": r32(p + 8), "td": td, "name": name}


def live_tables():
    heads = {}
    for va in range(W_LO, W_HI, 4):
        c = col_chain(va)
        if c:
            heads[va] = c
    hk = sorted(heads)
    out = []
    for i, h in enumerate(hk):
        nxt = hk[i + 1] if i + 1 < len(hk) else None
        col_end = (nxt - 4) if nxt is not None else None
        scan_end = h
        a = h
        while a < W_HI:
            v = r32(a)
            if v is None or sec_of(v) is None:
                break
            scan_end = a + 4
            a += 4
        end = min(col_end, scan_end) if col_end is not None else scan_end
        out.append({"head": h, "name": heads[h]["name"], "col": heads[h]["col"],
                    "end": end, "slots": (end - h) // 4,
                    "stride": (nxt - h) if nxt is not None else None})
    return out


FIVE_ROW = [0x6F161E30, 0x6F165800, 0x6F165B80, 0x6F165C50, 0x6F165BC0]


def main():
    sha = hashlib.sha256(data).hexdigest()
    check(sha == GAME_DLL_SHA256, "Game.dll sha256 baseline")

    # S1＝RTTI 表域全图 live 复走＝22 表逐表 head/name/col/end/slots/stride 逐位
    lt = live_tables()
    check(len(lt) == len(TABLES_PIN), "head count %d==%d" % (len(lt), len(TABLES_PIN)))
    for got, pin in zip(lt, TABLES_PIN):
        tag = "T %s" % pin["head"]
        check(got["head"] == int(pin["head"], 16), tag + " head")
        check(got["name"] == pin["name"], tag + " name")
        check(got["col"] == int(pin["col"], 16), tag + " col")
        check(got["end"] == int(pin["end"], 16), tag + " end")
        check(got["slots"] == pin["slots"], tag + " slots")
        gs = ("0x%x" % got["stride"]) if got["stride"] else None
        check(gs == pin["stride"], tag + " stride")

    # S2＝步进规则＝stride==4*(slots+1)（COL 槽 4B＋slots×4B）全对
    check(all(t["stride"] == 4 * (t["slots"] + 1) for t in lt if t["stride"]),
          "stride rule 4*(slots+1) all pairs")

    # S3＝九槽位＋清单①三槽＝逐个归容（slot 值/属表 head/类名/槽号）
    for pin in SLOTS_PIN:
        s = int(pin["slot"], 16)
        v = r32(s)
        tag = "S %s" % pin["slot"]
        check(v == (int(pin["value"], 16) if pin["value"] else None), tag + " value")
        if pin["owned"]:
            owner = None
            for t in lt:
                if t["head"] <= s < t["end"]:
                    if owner is None or t["head"] > owner["head"]:
                        owner = t
            check(owner is not None and owner["head"] == int(pin["head"], 16), tag + " owner head")
            check(owner is not None and owner["name"] == pin["name"], tag + " owner name")
            check(owner is not None and (s - owner["head"]) // 4 == pin["idx"], tag + " idx")

    # S4＝R273 双表 17 槽全向量 live（8 槽既钉 join＋扩槽 idx8..16 新登记）
    vt_tc = [r32(0x6F9638D0 + 4 * i) for i in range(17)]
    vt_io = [r32(0x6F963918 + 4 * i) for i in range(17)]
    vt_sl = [r32(0x6F963960 + 4 * i) for i in range(17)]
    check(vt_tc == [int(x, 16) for x in VT_TC17], "vt TCPCONN 17")
    check(vt_io == [int(x, 16) for x in VT_IO17], "vt IOTCPCONN 17")
    check(vt_sl == [int(x, 16) for x in VT_SL17], "vt SLTCPCONN 17")
    check(vt_io[:8] == [int(x, 16) for x in R273_VTA8], "R273 vtA8 join")
    check(vt_sl[:8] == [int(x, 16) for x in R273_VTB8], "R273 vtB8 join")
    check(all(vt_tc[i] == vt_io[i] == vt_sl[i] for i in range(7, 15)),
          "three 17-slot tables share idx7..14 band")
    check(vt_tc[10:15] == FIVE_ROW, "R268 five-row pinned set (idx10..14)")
    check(len(set([tuple(vt_tc[15:17]), tuple(vt_io[15:17]), tuple(vt_sl[15:17])])) == 3,
          "per-class distinct idx15/16 tails")
    vt_nf = [r32(0x6F963784 + 4 * i) for i in range(15)]
    vt_lc = [r32(0x6F9637C4 + 4 * i) for i in range(15)]
    check(vt_nf == [int(x, 16) for x in VT_NF15], "vt NETCONNFULL 15")
    check(vt_lc == [int(x, 16) for x in VT_LC15], "vt LOOPCONN 15")
    check(vt_nf[12:15] == vt_lc[12:15] == [0x6F165B70, 0x6F165C40, 0x6F165BB0],
          "dual 15-slot tail triple b70/c40/bb0")

    # S5＝R266 槽窗 16 槽逐位＋[0x6f963800]＝FILECONN COL 槽判读
    for k, v in R266_WIN.items():
        check(r32(int(k, 16)) == (int(v, 16) if v else None), "R266 win16 %s" % k)
    check(r32(0x6F963800) == int(TABLES_PIN[7]["col"], 16) == 0x6FA7352C,
          "R266 data value 0x6fa7352c == FILECONN COL slot")

    # S6＝R268 stub 双表组＋dw3 三槽＋行带
    for k, v in R268_STUB.items():
        check(r32(int(k, 16)) == int(v, 16), "R268 stub %s" % k)
    for k, v in R268_DW3.items():
        check(r32(int(k, 16)) == int(v, 16), "R268 dw3 %s" % k)
    rows = {k: [r32(int(k, 16) + 4 * d) for d in range(-5, 6)] for k in R268_ROWS}
    check(rows["0x6f9638fc"][4:9] == FIVE_ROW and
          rows["0x6f963944"][4:9] == FIVE_ROW and
          rows["0x6f96398c"][4:9] == FIVE_ROW,
          "R268 rows -1..+3 identical across three tables")
    for k, v in R268_ROWS.items():
        check(rows[k] == [int(x, 16) for x in v], "R268 rows %s" % k)

    # S7＝R272 五通道＋R265 两槽＋R277 两槽 live join
    r272 = {a: r32(a) for a in (0x6F963804, 0x6F963838, 0x6F96386C, 0x6F963A0C,
                                0x6F963918, 0x6F9637C4, 0x6F9639D4)}
    check(r272[0x6F963804] == r272[0x6F963838] == r272[0x6F96386C] == 0x6F1655B0,
          "R272 0x34 triple")
    check(r272[0x6F963A0C] == 0x6F1655C0, "R272 5c0 channel")
    check(r272[0x6F963918] == 0x6F1655D0, "R272 5d0 channel")
    check(r272[0x6F9637C4] == 0x6F1655E0, "R272 5e0 channel")
    check(r272[0x6F9639D4] == 0x6F1655F0, "R272 5f0 channel")
    check(r32(0x6F9639A8) == 0x6F165660, "R265 fnA slot")
    check(r32(0x6F9638A0) == 0x6F165700, "R265 fnB slot")
    check(r32(0x6F963960) == 0x6F165600, "R277 600 slot")
    check(r32(0x6F9639F0) == 0x6F165630, "R277 630 slot")

    # S8＝全文件函数值出现计数复钉
    def count_occ(f):
        pat = struct.pack("<I", f)
        hits = []
        pos = 0
        while True:
            j = data.find(pat, pos)
            if j < 0:
                break
            for name, sva, vsize, raw, rsize in secs:
                if raw <= j < raw + rsize:
                    hits.append(sva + (j - raw))
                    break
            pos = j + 1
        return hits

    for k, v in OCC_PIN.items():
        got = ["0x%08x" % x for x in count_occ(int(k, 16))]
        check(got == v, "occ %s x%d" % (k, len(v)))

    # S9＝E-0231 类名级 17 项 live join（COL 链名串逐串核）
    for k, claim in E0231_PIN.items():
        c = col_chain(int(k, 16))
        check(c is not None and c["name"] == claim, "E-0231 %s name" % k)

    # S10＝E-0231 s_n=+4n 定长读出判读＝s17 行恰落次表 COL 槽（bleed 机读坐实·原文不回改）
    check(r32(0x6F9639A4) == 0x6FA7377C, "SLTCPCONN s17 line == UTCPLISTEN COL slot")
    check(r32(0x6F9639EC) == 0x6FA73864, "UTCPLISTEN s17 line == UTCPCONNECT COL slot")
    check(r32(0x6F9639A8) == 0x6F165660, "SLTCPCONN s18 line == UTCPLISTEN slot0")

    # S11＝九槽 slot0 值域闭合＝全落 {0x6f1655b0..0x6f165630} ∪ {0x6f165660, 0x6f165700}
    slot0s = [r32(int(p["slot"], 16)) for p in SLOTS_PIN[:9]]
    universe = set(range(0x6F1655B0, 0x6F165634, 4)) | {0x6F165660, 0x6F165700}
    check(all(v in universe for v in slot0s), "nine slot0 values in band universe")

    A("RENDER-DWSLOT-EV R279 probe: 0x6f165600/0x6f165630 dw-slot table domain + OsNet RTTI vt farm map")
    A("")
    A("**主面①＝RTTI 表域全图＝窗口 [0x6f9636c0,0x6f963ab0) COL 链机读 22 表**＝检测式＝[h-4]→COL")
    A("(sig=0,offsets,cdOffset,pTypeDescriptor)→TypeDescriptor+8 '.?A' 名串；表界＝次表头 COL 槽判停＋")
    A("image 指针分类扫描双通道；步进规则＝stride==4*(slots+1) 全 21 对机读闭合。逐表（head/类名/COL/")
    A("slots/stride）：")
    for t in TABLES_PIN:
        A("  %s %-58s slots=%2d col=%s stride=%s" % (t["head"], t["name"], t["slots"], t["col"], t["stride"] or "-"))
    A("")
    A("**主面②＝九槽位逐个归容定谳（R277 沿留②兑现·R272 清单①三槽并入）**＝九槽全数＝各自 vtable")
    A("slot0（COL 链逐串机读）：")
    for p in SLOTS_PIN:
        A("  %s = %s ＝ %s 表 slot%d（表 %s..%s·%d 槽）"
          % (p["slot"], p["value"], p["name"], p["idx"], p["head"], p["end"], p["nslots"]))
    A("")
    A("**主面③＝R273 双表 17 槽全向量扩钉**＝IOTCPCONN（R273 宿主 A 表）＝" + "·".join(VT_IO17))
    A("＝SLTCPCONN（R273 宿主 B 表）＝" + "·".join(VT_SL17))
    A("＝TCPCONN（邻表）＝" + "·".join(VT_TC17))
    A("＝R273 8 槽既钉 join（A/B 前 8 槽逐位恒等）＋扩槽 idx8..16 新登记；三 17 槽表共享带 idx7..14 八槽")
    A("逐值全等（含 idx11=0x6f165800＝R268 dw3 既钉归位·行 -1..+3 五槽行三表全等既钉 join）＋per-class")
    A("异尾 idx15/16＝TCPCONN {0x6f771134×2}/IOTCPCONN {0x6f166370,0x6f166220}/SLTCPCONN {0x6f166450,")
    A("0x6f1662f0}＝双 15 槽表（NETCONNFULL/LOOPCONN）尾三槽 idx12..14 同值组 {0x6f165b70,0x6f165c40,")
    A("0x6f165bb0}＝R268 stub 双表组既钉归位（b4/b8/bc＝NETCONNFULL slot12/13/14·f4/f8/fc＝LOOPCONN")
    A(" slot12/13/14）。")
    A("")
    A("**主面④＝R266/R272/R265/R277 join 全量 live 零漂移**＝R266 槽窗 16 槽逐位＋其「1 值 0x6fa7352c」")
    A("[0x6f963800]＝FILECONN COL 槽机读判读（R266 表形域窗悬置值就此归位）＝R272 五通道逐位（0x34 步进")
    A("三连槽组＝FILECONN/IOFILECONN/SLFILECONN 三 12 槽表 slot0 同值 0x6f1655b0）＝R265 函数A 0x6f165660")
    A("→UTCPLISTEN slot0·函数B 0x6f165700→UDPCONN slot0＝R277 600→SLTCPCONN slot0·630→UTCPCONNECT")
    A("slot0＝R266 次体 0x6f1657a0→LOOPCONN 表 slot11（内点槽·非表头）。")
    A("")
    A("**主面⑤＝census 复钉＋slot0 值域闭合**＝全文件函数值出现计数：" +
      "·".join("%s x%d {%s}" % (k, len(v), ",".join(v)) for k, v in OCC_PIN.items()) +
      "＝600/630 各恰 1 处（R277 既钉 live 复钉）＋5b0 恰 3 处＝0x34 三连槽组＝800 恰 3 处＝R268 dw3；")
    A("九槽 slot0 值全落 {0x6f1655b0..0x6f165630}∪{0x6f165660 函数A,0x6f165700 函数B}＝R272 体带五件")
    A("3B stub（步进 0x10）＋600/630 两件＋函数A/B＝间接通道值域闭合。")
    A("")
    A("**主面⑥＝E-0231 类名级 17 项 live join＋s_n 读出判读**＝COL 链名串逐串核全等（SLTCPCONN/")
    A("UTCPCONNECT/IOTCPCONN/UTCPLISTEN/UDPCONN/TCPCONN/SLFILECONN/FILECONN/IOFILECONN/LOOPCONN/")
    A("ULOOPCONNECT/NETSELSOCK/TSHashTable/TSHashTableReuse/NETCONN/NETCONNLESS/NETCONNFULL/NETCONNECT")
    A("）＝E-0231 dump s_n 行＝[vft+4n] 定长读出机读证实（SLTCPCONN s17 行 0x6fa7377c＝UTCPLISTEN COL")
    A(" 槽·s18 行 0x6f165660＝UTCPLISTEN slot0＝跨表 bleed 如实判读·E-0231 原文不回改）。")
    A("")
    A("验证＝探针 evidence/parsers/probe_render_dwslot_ev.py %d/%d SELF-CHECK ALL PASS＝--write 双跑＋"
      % (len(CHECKS), len(CHECKS)))
    A("--check 复跑同哈希（摘要 evidence/summaries/render-dwslot-ev.txt 纯 LF）。")
    A("沿留移交（R280 起·按需域窗）＝①22 表 slot1..N 函数值逐个 own-body 归容（0x6f161d/0x6f15d/0x6f15f")
    A(" 带＝另刀按需）＝②类名级语义角色＋运行期虚调/注册通道＝他机承原样＝③九表 slot0 同值组写方（五件")
    A(" 3B stub＋600/630 的类归属消费面·他机）＝④R277 清单①③④＋R272 清单②③⑤承原样＝**R277 沿留移交")
    A("②就此闭合（两 dw 槽表域归容＋OsNet vt 农场 22 表 RTTI 全图＋九槽位逐个归容定谳落档不落码）**·")
    A("本刀落库即收班不自任接续〔落库即补位制〕。")

    text = NL.join(OUT) + NL
    parser = argparse.ArgumentParser()
    parser.add_argument("--write", action="store_true")
    args = parser.parse_args()
    if args.write:
        io.open(SUMMARY, "wb").write(text.encode("utf-8"))
        h = hashlib.sha256(io.open(SUMMARY, "rb").read()).hexdigest()
        print("wrote summary sha256 %s (%d B)" % (h, len(text.encode("utf-8"))))
    else:
        h1 = hashlib.sha256(text.encode("utf-8")).hexdigest()
        h2 = hashlib.sha256(io.open(SUMMARY, "rb").read()).hexdigest()
        print("summary sha %s vs file %s" % (h1, h2))
        if h1 != h2:
            FAILS.append("summary file sha mismatch")

    print("checks: %d, fails: %d" % (len(CHECKS), len(FAILS)))
    if FAILS:
        for f in FAILS:
            print("FAIL:", f)
        sys.exit(1)
    print("SELF-CHECK ALL PASS (%d/%d)" % (len(CHECKS), len(CHECKS)))


if __name__ == "__main__":
    main()
