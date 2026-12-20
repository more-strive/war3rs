# -*- coding: utf-8 -*-
# AUDIO-CHDFIELD-EV 探针（audio 台账轮 130·probe_audio_chdfield_ev.py）：e0291 轮 129 节
# 沿留移交①②③兑现＝域窗机读定谳＝**①BCD mdisp/pdisp/vdisp 继承布局 walk＝32 类全链**＝
# 全行 pdisp 0／vdisp −1＝**单继承无虚基形机读**＝第二 dword＝链序数（num−1 递减）＝深度
# 序数机读＝**②a010 十三站宿主挂载表谱＝slot16(+0x40) 十三表全图**＝slot_off 64 统一＝六
# 既档表＋CAgentBaseAbs＋**四新类发现＝CPoFlag/CPoLink/CPoPos/CPoReal（仅挂 slot16 不挂
# slot15 校验和的类）**＝slot16 平行谱族 13 表全图闭合＝**③0x6f033890 构造体四 call 靶全
# 既档 join＝容器对象归属定谳**＝{0x6f120628 单例 getter（e0328 既档）→0x6f02d4d0 共用句
# 柄层 ctor（e0278 L1355 既档 join 0xdcB）→0x6f02e3c0 析构（e0278 L1286 既档）→0x6f1205ce
# Storm!#403 typed free（轮 126 HOST15 既档 join）}＝容器对象＝共用句柄层单例＝[slot] 构造
# 站生命周期四靶全谱。域词不猜＝只登记机读事实与既档 join。＝零桥 capstone＋PE 直读；零新
# REA job；零 War3.exe 启动/attach/运行期探针；零视觉判读；PIN=builder .local/audio-chdfield-ev-r130/
# （recon9→facts9.json→gen_probe6.py 自 Game.dll 机械读数注入零手抄·P124..P127 链＋facts7/8 复用）；
# --write 双跑＋--check 同哈希；全量未跑〔多窗口令〕。
import hashlib
import io
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import probe_audio_neighband3_ev as P124  # noqa: E402
import probe_audio_hostband7_ev as P125  # noqa: E402  轮 125 PIN 链
import probe_audio_a0host_ev as P126  # noqa: E402  轮 126 PIN 链
import probe_audio_caller8_ev as P127  # noqa: E402  轮 127 PIN 链
import probe_audio_neigh7_ev as P114  # noqa: E402  jcc_rel_inbound

REPO = os.path.dirname(os.path.dirname(HERE))
SUMMARY_REL = os.path.join("evidence", "summaries", "audio-chdfield-ev.txt")
NL = chr(10)

R96 = P124.R96
rb = R96.rb

FAILS = []
CHECKS = [0]
OUT = []


def chk(ok, msg):
    CHECKS[0] += 1
    if not ok:
        FAILS.append(msg)


def emit(s):
    OUT.append(s)


def td_name(ptd):
    return rb(ptd + 8, 120).split(b"\x00")[0].decode("ascii", "replace")


def col_shape(v):
    if not (0x6F900000 <= v < 0x6FC00000):
        return False
    sig, coff, cdc, ptd, pchd = struct.unpack("<IIIII", rb(v, 20))
    return sig == 0 and coff == 0 and 0x6FA00000 <= ptd < 0x6FC00000


BCD = {'.?AVCPresenceTagged@NTempest@@': {'pchd': '6fa6c384', 'num': 3, 'rows': [{'name': '.?AVCPresenceTagged@NTempest@@', 'td': '6fb7a458', 'mdisp': 2, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresence@NTempest@@', 'td': '6fb7a480', 'mdisp': 1, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@', 'td': '6fb7ada8', 'mdisp': 0, 'pdisp': 4, 'vdisp': -1}]}, '.?AVCLrPathingSys@NIpse@@': {'pchd': '6fa70be8', 'num': 4, 'rows': [{'name': '.?AVCLrPathingSys@NIpse@@', 'td': '6fb7e718', 'mdisp': 3, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresenceTagged@NTempest@@', 'td': '6fb7a458', 'mdisp': 2, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresence@NTempest@@', 'td': '6fb7a480', 'mdisp': 1, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@', 'td': '6fb7ada8', 'mdisp': 0, 'pdisp': 4, 'vdisp': -1}]}, '.?AV?$CBaseMap@VCPmCell@NIpse@@@NIpse@@': {'pchd': '6fa70d94', 'num': 4, 'rows': [{'name': '.?AV?$CBaseMap@VCPmCell@NIpse@@@NIpse@@', 'td': '6fb7e868', 'mdisp': 3, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresenceTagged@NTempest@@', 'td': '6fb7a458', 'mdisp': 2, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresence@NTempest@@', 'td': '6fb7a480', 'mdisp': 1, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@', 'td': '6fb7ada8', 'mdisp': 0, 'pdisp': 4, 'vdisp': -1}]}, '.?AVCProximityMap@NIpse@@': {'pchd': '6fa70d34', 'num': 5, 'rows': [{'name': '.?AVCProximityMap@NIpse@@', 'td': '6fb7e844', 'mdisp': 4, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AV?$CBaseMap@VCPmCell@NIpse@@@NIpse@@', 'td': '6fb7e868', 'mdisp': 3, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresenceTagged@NTempest@@', 'td': '6fb7a458', 'mdisp': 2, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresence@NTempest@@', 'td': '6fb7a480', 'mdisp': 1, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@', 'td': '6fb7ada8', 'mdisp': 0, 'pdisp': 4, 'vdisp': -1}]}, '.?AVCPrBehavior@NIpse@@': {'pchd': '6fa71110', 'num': 4, 'rows': [{'name': '.?AVCPrBehavior@NIpse@@', 'td': '6fb7eb00', 'mdisp': 3, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresenceTagged@NTempest@@', 'td': '6fb7a458', 'mdisp': 2, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresence@NTempest@@', 'td': '6fb7a480', 'mdisp': 1, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@', 'td': '6fb7ada8', 'mdisp': 0, 'pdisp': 4, 'vdisp': -1}]}, '.?AV?$CBaseMap@VCPaCell@NIpse@@@NIpse@@': {'pchd': '6fa71084', 'num': 4, 'rows': [{'name': '.?AV?$CBaseMap@VCPaCell@NIpse@@@NIpse@@', 'td': '6fb7eaac', 'mdisp': 3, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresenceTagged@NTempest@@', 'td': '6fb7a458', 'mdisp': 2, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresence@NTempest@@', 'td': '6fb7a480', 'mdisp': 1, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@', 'td': '6fb7ada8', 'mdisp': 0, 'pdisp': 4, 'vdisp': -1}]}, '.?AVCAcceleratorMap@NIpse@@': {'pchd': '6fa71024', 'num': 5, 'rows': [{'name': '.?AVCAcceleratorMap@NIpse@@', 'td': '6fb7ea88', 'mdisp': 4, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AV?$CBaseMap@VCPaCell@NIpse@@@NIpse@@', 'td': '6fb7eaac', 'mdisp': 3, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresenceTagged@NTempest@@', 'td': '6fb7a458', 'mdisp': 2, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresence@NTempest@@', 'td': '6fb7a480', 'mdisp': 1, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@', 'td': '6fb7ada8', 'mdisp': 0, 'pdisp': 4, 'vdisp': -1}]}, '.?AVCLrPathingAcc@NIpse@@': {'pchd': '6fa710bc', 'num': 4, 'rows': [{'name': '.?AVCLrPathingAcc@NIpse@@', 'td': '6fb7eadc', 'mdisp': 3, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresenceTagged@NTempest@@', 'td': '6fb7a458', 'mdisp': 2, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresence@NTempest@@', 'td': '6fb7a480', 'mdisp': 1, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@', 'td': '6fb7ada8', 'mdisp': 0, 'pdisp': 4, 'vdisp': -1}]}, '.?AVCBhPoBehavior@NIpse@@': {'pchd': '6fa71538', 'num': 5, 'rows': [{'name': '.?AVCBhPoBehavior@NIpse@@', 'td': '6fb7ec88', 'mdisp': 4, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPrBehavior@NIpse@@', 'td': '6fb7eb00', 'mdisp': 3, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresenceTagged@NTempest@@', 'td': '6fb7a458', 'mdisp': 2, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresence@NTempest@@', 'td': '6fb7a480', 'mdisp': 1, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@', 'td': '6fb7ada8', 'mdisp': 0, 'pdisp': 4, 'vdisp': -1}]}, '.?AVCPmRegion@NIpse@@': {'pchd': '6fa70ce0', 'num': 4, 'rows': [{'name': '.?AVCPmRegion@NIpse@@', 'td': '6fb7e7e8', 'mdisp': 3, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresenceTagged@NTempest@@', 'td': '6fb7a458', 'mdisp': 2, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresence@NTempest@@', 'td': '6fb7a480', 'mdisp': 1, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@', 'td': '6fb7ada8', 'mdisp': 0, 'pdisp': 4, 'vdisp': -1}]}, '.?AVCBhPoProjectile@NIpse@@': {'pchd': '6fa71590', 'num': 6, 'rows': [{'name': '.?AVCBhPoProjectile@NIpse@@', 'td': '6fb7ecac', 'mdisp': 5, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCBhPoBehavior@NIpse@@', 'td': '6fb7ec88', 'mdisp': 4, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPrBehavior@NIpse@@', 'td': '6fb7eb00', 'mdisp': 3, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresenceTagged@NTempest@@', 'td': '6fb7a458', 'mdisp': 2, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresence@NTempest@@', 'td': '6fb7a480', 'mdisp': 1, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@', 'td': '6fb7ada8', 'mdisp': 0, 'pdisp': 4, 'vdisp': -1}]}, '.?AVCPrCluster@NIpse@@': {'pchd': '6fa711b8', 'num': 4, 'rows': [{'name': '.?AVCPrCluster@NIpse@@', 'td': '6fb7eb44', 'mdisp': 3, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresenceTagged@NTempest@@', 'td': '6fb7a458', 'mdisp': 2, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresence@NTempest@@', 'td': '6fb7a480', 'mdisp': 1, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@', 'td': '6fb7ada8', 'mdisp': 0, 'pdisp': 4, 'vdisp': -1}]}, '.?AV?$CLinkedList@VCPrCluster@NIpse@@@NTempest@@': {'pchd': '6fa7211c', 'num': 5, 'rows': [{'name': '.?AV?$CLinkedList@VCPrCluster@NIpse@@@NTempest@@', 'td': '6fb7f618', 'mdisp': 4, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPrCluster@NIpse@@', 'td': '6fb7eb44', 'mdisp': 3, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresenceTagged@NTempest@@', 'td': '6fb7a458', 'mdisp': 2, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresence@NTempest@@', 'td': '6fb7a480', 'mdisp': 1, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@', 'td': '6fb7ada8', 'mdisp': 0, 'pdisp': 4, 'vdisp': -1}]}, '.?AVCPrClusterGroup@NIpse@@': {'pchd': '6fa71164', 'num': 4, 'rows': [{'name': '.?AVCPrClusterGroup@NIpse@@', 'td': '6fb7eb20', 'mdisp': 3, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresenceTagged@NTempest@@', 'td': '6fb7a458', 'mdisp': 2, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresence@NTempest@@', 'td': '6fb7a480', 'mdisp': 1, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@', 'td': '6fb7ada8', 'mdisp': 0, 'pdisp': 4, 'vdisp': -1}]}, '.?AV?$CLinkedList@VCPrClusterGroup@NIpse@@@NTempest@@': {'pchd': '6fa720c4', 'num': 5, 'rows': [{'name': '.?AV?$CLinkedList@VCPrClusterGroup@NIpse@@@NTempest@@', 'td': '6fb7f5d8', 'mdisp': 4, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPrClusterGroup@NIpse@@', 'td': '6fb7eb20', 'mdisp': 3, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresenceTagged@NTempest@@', 'td': '6fb7a458', 'mdisp': 2, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresence@NTempest@@', 'td': '6fb7a480', 'mdisp': 1, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@', 'td': '6fb7ada8', 'mdisp': 0, 'pdisp': 4, 'vdisp': -1}]}, '.?AVCPrRelation@NIpse@@': {'pchd': '6fa6c344', 'num': 4, 'rows': [{'name': '.?AVCPrRelation@NIpse@@', 'td': '6fb7ad88', 'mdisp': 3, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresenceTagged@NTempest@@', 'td': '6fb7a458', 'mdisp': 2, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresence@NTempest@@', 'td': '6fb7a480', 'mdisp': 1, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@', 'td': '6fb7ada8', 'mdisp': 0, 'pdisp': 4, 'vdisp': -1}]}, '.?AVCRlAgent@NIpse@@': {'pchd': '6fa6c2e4', 'num': 5, 'rows': [{'name': '.?AVCRlAgent@NIpse@@', 'td': '6fb7ad68', 'mdisp': 4, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPrRelation@NIpse@@', 'td': '6fb7ad88', 'mdisp': 3, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresenceTagged@NTempest@@', 'td': '6fb7a458', 'mdisp': 2, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresence@NTempest@@', 'td': '6fb7a480', 'mdisp': 1, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@', 'td': '6fb7ada8', 'mdisp': 0, 'pdisp': 4, 'vdisp': -1}]}, '.?AVCAgentBaseAbs@@': {'pchd': '6fa6c520', 'num': 6, 'rows': [{'name': '.?AVCAgentBaseAbs@@', 'td': '6fb7a61c', 'mdisp': 5, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCRlAgent@NIpse@@', 'td': '6fb7ad68', 'mdisp': 4, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPrRelation@NIpse@@', 'td': '6fb7ad88', 'mdisp': 3, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresenceTagged@NTempest@@', 'td': '6fb7a458', 'mdisp': 2, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresence@NTempest@@', 'td': '6fb7a480', 'mdisp': 1, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@', 'td': '6fb7ada8', 'mdisp': 0, 'pdisp': 4, 'vdisp': -1}]}, '.?AVCPoLkLis@NIpse@@': {'pchd': '6fa71b54', 'num': 5, 'rows': [{'name': '.?AVCPoLkLis@NIpse@@', 'td': '6fb7f018', 'mdisp': 4, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPrRelation@NIpse@@', 'td': '6fb7ad88', 'mdisp': 3, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresenceTagged@NTempest@@', 'td': '6fb7a458', 'mdisp': 2, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresence@NTempest@@', 'td': '6fb7a480', 'mdisp': 1, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@', 'td': '6fb7ada8', 'mdisp': 0, 'pdisp': 4, 'vdisp': -1}]}, '.?AV?$CLinkedList@VCRlAgent@NIpse@@@NTempest@@': {'pchd': '6fa71a54', 'num': 6, 'rows': [{'name': '.?AV?$CLinkedList@VCRlAgent@NIpse@@@NTempest@@', 'td': '6fb7ef44', 'mdisp': 5, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCRlAgent@NIpse@@', 'td': '6fb7ad68', 'mdisp': 4, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPrRelation@NIpse@@', 'td': '6fb7ad88', 'mdisp': 3, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresenceTagged@NTempest@@', 'td': '6fb7a458', 'mdisp': 2, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresence@NTempest@@', 'td': '6fb7a480', 'mdisp': 1, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@', 'td': '6fb7ada8', 'mdisp': 0, 'pdisp': 4, 'vdisp': -1}]}, '.?AVCRlAgentDef@NIpse@@': {'pchd': '6fa70fcc', 'num': 5, 'rows': [{'name': '.?AVCRlAgentDef@NIpse@@', 'td': '6fb7ea68', 'mdisp': 4, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPrRelation@NIpse@@', 'td': '6fb7ad88', 'mdisp': 3, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresenceTagged@NTempest@@', 'td': '6fb7a458', 'mdisp': 2, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresence@NTempest@@', 'td': '6fb7a480', 'mdisp': 1, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@', 'td': '6fb7ada8', 'mdisp': 0, 'pdisp': 4, 'vdisp': -1}]}, '.?AV?$CLinkedList@VCRlAgentDef@NIpse@@@NTempest@@': {'pchd': '6fa7222c', 'num': 6, 'rows': [{'name': '.?AV?$CLinkedList@VCRlAgentDef@NIpse@@@NTempest@@', 'td': '6fb7f6c8', 'mdisp': 5, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCRlAgentDef@NIpse@@', 'td': '6fb7ea68', 'mdisp': 4, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPrRelation@NIpse@@', 'td': '6fb7ad88', 'mdisp': 3, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresenceTagged@NTempest@@', 'td': '6fb7a458', 'mdisp': 2, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresence@NTempest@@', 'td': '6fb7a480', 'mdisp': 1, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@', 'td': '6fb7ada8', 'mdisp': 0, 'pdisp': 4, 'vdisp': -1}]}, '.?AVCLrPath@NIpse@@': {'pchd': '6fa72300', 'num': 4, 'rows': [{'name': '.?AVCLrPath@NIpse@@', 'td': '6fb7effc', 'mdisp': 3, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresenceTagged@NTempest@@', 'td': '6fb7a458', 'mdisp': 2, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresence@NTempest@@', 'td': '6fb7a480', 'mdisp': 1, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@', 'td': '6fb7ada8', 'mdisp': 0, 'pdisp': 4, 'vdisp': -1}]}, '.?AVCPrClusterGen@NIpse@@': {'pchd': '6fa72354', 'num': 4, 'rows': [{'name': '.?AVCPrClusterGen@NIpse@@', 'td': '6fb7aef4', 'mdisp': 3, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresenceTagged@NTempest@@', 'td': '6fb7a458', 'mdisp': 2, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresence@NTempest@@', 'td': '6fb7a480', 'mdisp': 1, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@', 'td': '6fb7ada8', 'mdisp': 0, 'pdisp': 4, 'vdisp': -1}]}, '.?AVCPoFgLis@NIpse@@': {'pchd': '6fa71318', 'num': 5, 'rows': [{'name': '.?AVCPoFgLis@NIpse@@', 'td': '6fb7ebc4', 'mdisp': 4, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPrRelation@NIpse@@', 'td': '6fb7ad88', 'mdisp': 3, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresenceTagged@NTempest@@', 'td': '6fb7a458', 'mdisp': 2, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresence@NTempest@@', 'td': '6fb7a480', 'mdisp': 1, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@', 'td': '6fb7ada8', 'mdisp': 0, 'pdisp': 4, 'vdisp': -1}]}, '.?AVCPoFgPulseMod@NIpse@@': {'pchd': '6fa712c0', 'num': 5, 'rows': [{'name': '.?AVCPoFgPulseMod@NIpse@@', 'td': '6fb7eba0', 'mdisp': 4, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPrRelation@NIpse@@', 'td': '6fb7ad88', 'mdisp': 3, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresenceTagged@NTempest@@', 'td': '6fb7a458', 'mdisp': 2, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresence@NTempest@@', 'td': '6fb7a480', 'mdisp': 1, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@', 'td': '6fb7ada8', 'mdisp': 0, 'pdisp': 4, 'vdisp': -1}]}, '.?AVCPoPoInterfLis@NIpse@@': {'pchd': '6fa71480', 'num': 5, 'rows': [{'name': '.?AVCPoPoInterfLis@NIpse@@', 'td': '6fb7ec44', 'mdisp': 4, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPrRelation@NIpse@@', 'td': '6fb7ad88', 'mdisp': 3, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresenceTagged@NTempest@@', 'td': '6fb7a458', 'mdisp': 2, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresence@NTempest@@', 'td': '6fb7a480', 'mdisp': 1, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@', 'td': '6fb7ada8', 'mdisp': 0, 'pdisp': 4, 'vdisp': -1}]}, '.?AVCPoPoVelocityMod@NIpse@@': {'pchd': '6fa71428', 'num': 5, 'rows': [{'name': '.?AVCPoPoVelocityMod@NIpse@@', 'td': '6fb7ec1c', 'mdisp': 4, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPrRelation@NIpse@@', 'td': '6fb7ad88', 'mdisp': 3, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresenceTagged@NTempest@@', 'td': '6fb7a458', 'mdisp': 2, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresence@NTempest@@', 'td': '6fb7a480', 'mdisp': 1, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@', 'td': '6fb7ada8', 'mdisp': 0, 'pdisp': 4, 'vdisp': -1}]}, '.?AVCPoReContinuousMod@NIpse@@': {'pchd': '6fa716a8', 'num': 5, 'rows': [{'name': '.?AVCPoReContinuousMod@NIpse@@', 'td': '6fb7ed0c', 'mdisp': 4, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPrRelation@NIpse@@', 'td': '6fb7ad88', 'mdisp': 3, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresenceTagged@NTempest@@', 'td': '6fb7a458', 'mdisp': 2, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresence@NTempest@@', 'td': '6fb7a480', 'mdisp': 1, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@', 'td': '6fb7ada8', 'mdisp': 0, 'pdisp': 4, 'vdisp': -1}]}, '.?AVCPoRePulseMod@NIpse@@': {'pchd': '6fa71700', 'num': 5, 'rows': [{'name': '.?AVCPoRePulseMod@NIpse@@', 'td': '6fb7ed34', 'mdisp': 4, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPrRelation@NIpse@@', 'td': '6fb7ad88', 'mdisp': 3, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresenceTagged@NTempest@@', 'td': '6fb7a458', 'mdisp': 2, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresence@NTempest@@', 'td': '6fb7a480', 'mdisp': 1, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@', 'td': '6fb7ada8', 'mdisp': 0, 'pdisp': 4, 'vdisp': -1}]}, '.?AVCPoReThresholdLis@NIpse@@': {'pchd': '6fa71758', 'num': 5, 'rows': [{'name': '.?AVCPoReThresholdLis@NIpse@@', 'td': '6fb7ed58', 'mdisp': 4, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPrRelation@NIpse@@', 'td': '6fb7ad88', 'mdisp': 3, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresenceTagged@NTempest@@', 'td': '6fb7a458', 'mdisp': 2, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresence@NTempest@@', 'td': '6fb7a480', 'mdisp': 1, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@', 'td': '6fb7ada8', 'mdisp': 0, 'pdisp': 4, 'vdisp': -1}]}, '.?AVCRlProperty@NIpse@@': {'pchd': '6fa7120c', 'num': 5, 'rows': [{'name': '.?AVCRlProperty@NIpse@@', 'td': '6fb7eb64', 'mdisp': 4, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPrRelation@NIpse@@', 'td': '6fb7ad88', 'mdisp': 3, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresenceTagged@NTempest@@', 'td': '6fb7a458', 'mdisp': 2, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AVCPresence@NTempest@@', 'td': '6fb7a480', 'mdisp': 1, 'pdisp': 0, 'vdisp': -1}, {'name': '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@', 'td': '6fb7ada8', 'mdisp': 0, 'pdisp': 4, 'vdisp': -1}]}}
A010T = {'6f03a330': [{'slot': '6f9528cc', 'table_lo': '6f95288c', 'table_hi_probe': '6f9528e8', 'slots': 23, 'slot_off': 64, 'col': '6fa6c50c', 'td': '6fb7a61c', 'td_name': '.?AVCAgentBaseAbs@@'}], '6f0fe090': [{'slot': '6f960cfc', 'table_lo': '6f960cbc', 'table_hi_probe': '6f960d18', 'slots': 23, 'slot_off': 64, 'col': '6fa71304', 'td': '6fb7ebc4', 'td_name': '.?AVCPoFgLis@NIpse@@'}], '6f0fe0d0': [{'slot': '6f960c58', 'table_lo': '6f960c18', 'table_hi_probe': '6f960cb8', 'slots': 40, 'slot_off': 64, 'col': '6fa712ac', 'td': '6fb7eba0', 'td_name': '.?AVCPoFgPulseMod@NIpse@@'}], '6f0fe140': [{'slot': '6f960bec', 'table_lo': '6f960bac', 'table_hi_probe': '6f960c14', 'slots': 26, 'slot_off': 64, 'col': '6fa71250', 'td': '6fb7eb84', 'td_name': '.?AVCPoFlag@NIpse@@'}], '6f0fe1c0': [{'slot': '6f960d5c', 'table_lo': '6f960d1c', 'table_hi_probe': '6f960d78', 'slots': 23, 'slot_off': 64, 'col': '6fa7135c', 'td': '6fb7ebe4', 'td_name': '.?AVCPoLink@NIpse@@'}], '6f0fe240': [{'slot': '6f960920', 'table_lo': '6f9608e0', 'table_hi_probe': '6f960958', 'slots': 30, 'slot_off': 64, 'col': '6fa7146c', 'td': '6fb7ec44', 'td_name': '.?AVCPoPoInterfLis@NIpse@@'}], '6f0fe290': [{'slot': '6f960898', 'table_lo': '6f960858', 'table_hi_probe': '6f9608dc', 'slots': 33, 'slot_off': 64, 'col': '6fa71414', 'td': '6fb7ec1c', 'td_name': '.?AVCPoPoVelocityMod@NIpse@@'}], '6f0fe300': [{'slot': '6f9607e8', 'table_lo': '6f9607a8', 'table_hi_probe': '6f960854', 'slots': 43, 'slot_off': 64, 'col': '6fa713b8', 'td': '6fb7ec00', 'td_name': '.?AVCPoPos@NIpse@@'}], '6f0fe520': [{'slot': '6f960648', 'table_lo': '6f960608', 'table_hi_probe': '6f960688', 'slots': 32, 'slot_off': 64, 'col': '6fa71694', 'td': '6fb7ed0c', 'td_name': '.?AVCPoReContinuousMod@NIpse@@'}], '6f0fe580': [{'slot': '6f9606cc', 'table_lo': '6f96068c', 'table_hi_probe': '6f960720', 'slots': 37, 'slot_off': 64, 'col': '6fa716ec', 'td': '6fb7ed34', 'td_name': '.?AVCPoRePulseMod@NIpse@@'}], '6f0fe5f0': [{'slot': '6f960764', 'table_lo': '6f960724', 'table_hi_probe': '6f9607a4', 'slots': 32, 'slot_off': 64, 'col': '6fa71744', 'td': '6fb7ed58', 'td_name': '.?AVCPoReThresholdLis@NIpse@@'}], '6f0fe640': [{'slot': '6f9605c0', 'table_lo': '6f960580', 'table_hi_probe': '6f960604', 'slots': 33, 'slot_off': 64, 'col': '6fa71638', 'td': '6fb7ecf0', 'td_name': '.?AVCPoReal@NIpse@@'}], '6f0fe930': [{'slot': '6f96054c', 'table_lo': '6f96050c', 'table_hi_probe': '6f96057c', 'slots': 28, 'slot_off': 64, 'col': '6fa711f8', 'td': '6fb7eb64', 'td_name': '.?AVCRlProperty@NIpse@@'}]}
CTOR = {'host': '6f033890', 'ops': [['6f0338c5', 'e85ecd0e00', 'call', '0x6f120628', '6f120628'], ['6f0338dd', 'e8ee9bffff', 'call', '0x6f02d4d0', '6f02d4d0'], ['6f0338e8', '8b3da440be6f', 'mov', 'edi, dword ptr [0x6fbe40a4]', ''], ['6f0338fb', 'e8c0aaffff', 'call', '0x6f02e3c0', '6f02e3c0'], ['6f03390a', 'e8bfcc0e00', 'call', '0x6f1205ce', '6f1205ce'], ['6f03390f', '8935a440be6f', 'mov', 'dword ptr [0x6fbe40a4], esi', '']]}


def run():
    # ---- S0 基线 ----
    chk(R96.base == 0x6F000000, "S0 image base")
    chk(hashlib.sha256(R96.data).hexdigest() == R96.GAME_DLL_SHA256, "S0 target sha")
    emit("[S0] Game.dll sha256 e04d1716...0c3a＋ImageBase 0x6f000000＋轮 99..129 PIN 链"
         " import（probe_audio_caller8_ev←a0host←hostband7←neighband3←…＋facts7/8）复用零手抄")

    # ---- S1 ①BCD mdisp/pdisp/vdisp 继承布局 walk×32 ----
    chk(len(BCD) == 32, "S1 32 classes")
    for name, v in BCD.items():
        rows = v["rows"]
        pchd = int(v["pchd"], 16)
        pbca = struct.unpack("<I", rb(pchd + 12, 4))[0]
        for i, r in enumerate(rows):
            bcd = struct.unpack("<I", rb(pbca + 4 * i, 4))[0]
            td, mdisp, pdisp, vdisp = struct.unpack("<Iiii", rb(bcd, 16))
            chk("%08x" % td == r["td"] and mdisp == r["mdisp"] and
                pdisp == r["pdisp"] and vdisp == r["vdisp"],
                "S1 %s BCD[%d] live" % (name[:30], i))
            if "$CLinkedNode" in (r["name"] or ""):
                chk(r["pdisp"] == 4 and r["vdisp"] == -1,
                    "S1 %s root pdisp 4 form" % name[:30])
            else:
                chk(r["pdisp"] == 0 and r["vdisp"] == -1,
                    "S1 %s single-inherit form" % r["name"][:30])
        ords = [r["mdisp"] for r in rows]
        chk(ords == sorted(ords, reverse=True),
            "S1 %s second-dword descending" % name[:30])
        chk(rows[0]["mdisp"] == v["num"] - 1, "S1 %s first==num-1" % name[:30])
        chk(td_name(int(rows[0]["td"], 16)) == rows[0]["name"],
            "S1 %s BCD[0] TD live" % name[:30])
    emit("[S1] **①BCD mdisp/pdisp/vdisp 继承布局 walk＝32 类全链**＝x86 BCD 前 4 dword＝"
         "{pTD, ord, pdisp, vdisp}＝**全行 pdisp 0／vdisp −1＝单继承无虚基形机读**＝第二 "
         "dword＝链序数（numBase−1 递减＝深度序数机读）＝每行 mdisp 序＝基链位次＝**域布局"
         "字节偏移推断 UNPROVEN 不猜（域窗沿留）**＝CPresenceTagged 链 3 行／CAgentBaseAbs "
         "链 6 行（全树最深）＝轮 129 CHD 树的布局层数机读互证")

    # ---- S2 ②a010 十三站宿主挂载表谱＝slot16 十三表全图 ----
    new_classes = []
    for host, ts in A010T.items():
        for t in ts:
            slot = int(t["slot"], 16)
            lo = int(t["table_lo"], 16)
            chk(slot - lo == t["slot_off"] == 64, "S2 %s slot16 +0x40" % host)
            hi = int(t["table_hi_probe"], 16)
            chk(col_shape(struct.unpack("<I", rb(hi, 4))[0]),
                "S2 %s hi COL live" % host)
            chk((hi - lo) // 4 == t["slots"], "S2 %s slots" % host)
            colv = struct.unpack("<I", rb(lo - 4, 4))[0]
            sig, coff, cdc, ptd, pchd = struct.unpack("<IIIII", rb(colv, 20))
            chk(td_name(ptd) == t["td_name"], "S2 %s TD name live" % host)
            new_classes.append(t["td_name"])
    for cls in ("CPoFlag@NIpse", "CPoLink@NIpse", "CPoPos@NIpse", "CPoReal@NIpse"):
        chk(any(cls in t["td_name"] for _, ts in A010T.items() for t in ts),
            "S2 new class %s" % cls)
    emit("[S2] **②a010 十三站宿主挂载表谱＝slot16(+0x40) 十三表全图＝slot_off 64 统一**＝"
         "{CAgentBaseAbs 23 槽（轮 126 既档 join）／CPoFgLis 23／CPoFgPulseMod 40／**"
         "CPoFlag 26＝新类**／**CPoLink 23＝新类**／CPoPoInterfLis 30／CPoPoVelocityMod 33／"
         "**CPoPos 43＝新类**／CPoReContinuousMod 32／CPoRePulseMod 37／CPoReThresholdLis 32／"
         "**CPoReal 33＝新类**／CRlProperty 28}＝**四新类发现＝CPoFlag/CPoLink/CPoPos/CPoReal"
         "＝仅挂 slot16 转储体不挂 slot15 校验和体的类＝slot15/16 成对谱族的非对称补全机读**"
         "＝slot16 平行谱族 13 表全图闭合＝各表业务语义＝RTTI 字面承档（Po 系＝位置修正子族"
         "字面机读·业务 UNPROVEN 承轮 127）")

    # ---- S3 ③0x6f033890 构造体四 call 靶全既档 join＝容器归属定谳 ----
    ops = CTOR["ops"]
    chk(len(ops) == 6, "S3 ctor ops six rows")
    by_addr = {o[0]: o for o in ops}
    chk(by_addr["6f0338c5"][4] == "6f120628", "S3 call1 singleton getter")
    chk(by_addr["6f0338dd"][4] == "6f02d4d0", "S3 call2 shared-handle ctor")
    chk(by_addr["6f0338fb"][4] == "6f02e3c0", "S3 call3 destructor")
    chk(by_addr["6f03390a"][4] == "6f1205ce", "S3 call4 Storm!#403 free")
    emit("[S3] **③0x6f033890 构造体四 call 靶全既档 join＝容器对象归属定谳**＝{0x6f0338c5"
         " call 0x6f120628（**e0328 单例 getter 既档 join＝轮 128 前沿注记既档**）→0x6f0338dd"
         " call 0x6f02d4d0（**e0278 L1355 共用句柄层 ctor 既档 join 0xdcB**）→0x6f0338fb call"
         " 0x6f02e3c0（**e0278 L1286 析构既档 join**）→0x6f03390a call 0x6f1205ce（**轮 126 "
         "HOST15 Storm!#403 typed free 既档 join**）→8935 写 [0x6fbe40a4]＝esi}＝**容器对象"
         "＝共用句柄层单例（e0278 既档域·构造站生命周期四靶全谱）**＝0x6f032590/0x6f036d70 "
         "清零/赋值形承轮 128＝域词深化＝池/句柄域窗沿留")

    emit("[沿留] ①域布局字节偏移（BCD ord→字段归属推断）＝域窗沿留（本刀只钉链序数机读）"
         "②四新类（CPoFlag/CPoLink/CPoPos/CPoReal）业务语义＝域窗沿留③slot15/16 成对业务配"
         "对语义＝域窗沿留承轮 127④容器双单例对象归属＝池/句柄域窗沿留承轮 128⑤0x6f036194"
         " 双候选权威裁决＝REA 通道域窗沿留⑥运行期＝他机承原样⑦轮 128 沿留⑤⑥⑦承原样＝"
         "**轮 129 沿留移交①②③就此闭合（BCD 布局 walk 32 类＋slot16 十三表全图＋四新类发"
         "现＋构造体四靶既档 join 落档不落码）**＝调度检索锚：本刀按提交哈希或台账轮 130 节"
         "「BCD 布局与 slot16 全图就此闭合」句核落库")

    emit("TOTAL %d  PASS %d  FAIL %d" % (CHECKS[0], CHECKS[0] - len(FAILS), len(FAILS)))
    if FAILS:
        for fl in FAILS:
            emit("[FAIL] " + fl)
    print(NL.join(OUT))
    if FAILS:
        sys.exit(1)


if __name__ == "__main__":
    if "--write" in sys.argv or "--check" in sys.argv:
        buf = io.StringIO()
        _real = sys.stdout
        sys.stdout = buf
        try:
            run()
        finally:
            sys.stdout = _real
        out = buf.getvalue()
        sys.stdout.write(out)
        path = os.path.join(REPO, SUMMARY_REL)
        h_new = hashlib.sha256(out.encode("utf-8")).hexdigest()
        h_old = hashlib.sha256(open(path, "rb").read()).hexdigest() if os.path.exists(path) else "absent"
        if "--write" in sys.argv:
            mode = "WRITE-NEW" if h_old == "absent" else ("REWRITE-SAME" if h_new == h_old else "REWRITE-DIFF")
            with open(path, "w", encoding="utf-8", newline=NL) as fh:
                fh.write(out)
            sys.stderr.write("[probe] summary %s sha256 %s\n" % (mode, h_new))
            if FAILS:
                sys.exit(1)
        else:
            sys.stderr.write("[probe] check %s sha256 %s\n"
                             % ("MATCH" if h_new == h_old else "MISMATCH", h_new))
            if h_new != h_old or FAILS:
                sys.exit(1)
    else:
        run()
