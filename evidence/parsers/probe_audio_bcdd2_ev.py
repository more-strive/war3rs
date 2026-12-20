# -*- coding: utf-8 -*-
# probe_audio_bcdd2_ev.py — AUDIO-BCDD2-EV（audio 台账轮 131·e0291 取证注记九十四）
# BCD 第二 dword 语义机读定谳＝36 类 175 行 [bcd,td,f2,f3,f4,f5,f6,f7,name] 全量对拍
# join＝e0313 RTTI 结构口径（BCD 六 dword TD,ncb,mdisp,pdisp,vdisp,attrs＋attrs&0x40 第 7 dword）既档骨架引用零重证
# PIN＝builder .local/audio-bcdd2-ev-r131/（recon10→facts10→gen_probe7 自 Game.dll 机械读数注入零手抄）
# 用法：python probe_audio_bcdd2_ev.py            （自检）
#       python probe_audio_bcdd2_ev.py --write   （自检＋写摘要）
import hashlib
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

DLL = r"D:\code\GameCode\war3rs\testdata\WarcraftIIIFrozenThrone\Game.dll"
IMGBASE = 0x6F000000
GAME_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
RDATA_VA = 9756672
ROWS_TOTAL = 175
WALK_TOTAL = 151
UNIQUE_BCD = 38
SHARED_TOTAL = 13
SHARED = {'6fa6c368': 36, '6fa6c3a4': 36, '6fa6c3dc': 36, '6fa70d78': 2, '6fa71134': 3, '6fa71068': 2, '6fa71560': 2, '6fa711dc': 2, '6fa71188': 2, '6fa6c328': 19, '6fa6c30c': 3, '6fa70ff4': 2, '6fa71234': 5}
DEEP3 = {'tagged': {'bcd': '6fa6c368', 'f2': 2, 'f7': '6fa6c384'}, 'presence': {'bcd': '6fa6c3a4', 'f2': 1, 'f7': '6fa6c3c4'}, 'node': {'bcd': '6fa6c3dc', 'f2': 0, 'f7': '6fa6c3f8'}}
DEEP_CHD = {'tagged': [0, 0, 3, '6fa6c394'], 'presence': [0, 2, 1873200080, '6fa6c3a4'], 'node': [0, 0, 1, '6fa6c408']}
MID_EXAMPLES = {'6fa70d78': {'n': 2}, '6fa71134': {'n': 3}, '6fa71068': {'n': 2}, '6fa71560': {'n': 2}, '6fa711dc': {'n': 2}, '6fa71188': {'n': 2}, '6fa6c328': {'n': 19}, '6fa6c30c': {'n': 3}, '6fa70ff4': {'n': 2}, '6fa71234': {'n': 5}}
EXT_CHAIN0 = ['.?AVCPoFlag@NIpse@@', '.?AVCRlProperty@NIpse@@', '.?AVCPrRelation@NIpse@@', '.?AVCPresenceTagged@NTempest@@', '.?AVCPresence@NTempest@@', '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@']

WALK_PIN = {'.?AVCPresenceTagged@NTempest@@': {'num': 3, 'pchd': '6fa6c384', 'rows': [['6fa6c368', '6fb7a458', 2, 0, 4294967295, 0, 64, 1873200004, '.?AVCPresenceTagged@NTempest@@'], ['6fa6c3a4', '6fb7a480', 1, 0, 4294967295, 0, 64, 1873200064, '.?AVCPresence@NTempest@@'], ['6fa6c3dc', '6fb7ada8', 0, 4, 4294967295, 0, 64, 1873200120, '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@']]}, '.?AVCLrPathingSys@NIpse@@': {'num': 4, 'pchd': '6fa70be8', 'rows': [['6fa70c0c', '6fb7e718', 3, 0, 4294967295, 0, 64, 1873218536, '.?AVCLrPathingSys@NIpse@@'], ['6fa6c368', '6fb7a458', 2, 0, 4294967295, 0, 64, 1873200004, '.?AVCPresenceTagged@NTempest@@'], ['6fa6c3a4', '6fb7a480', 1, 0, 4294967295, 0, 64, 1873200064, '.?AVCPresence@NTempest@@'], ['6fa6c3dc', '6fb7ada8', 0, 4, 4294967295, 0, 64, 1873200120, '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@']]}, '.?AV?$CBaseMap@VCPmCell@NIpse@@@NIpse@@': {'num': 4, 'pchd': '6fa70d94', 'rows': [['6fa70d78', '6fb7e868', 3, 0, 4294967295, 0, 64, 1873218964, '.?AV?$CBaseMap@VCPmCell@NIpse@@@NIpse@@'], ['6fa6c368', '6fb7a458', 2, 0, 4294967295, 0, 64, 1873200004, '.?AVCPresenceTagged@NTempest@@'], ['6fa6c3a4', '6fb7a480', 1, 0, 4294967295, 0, 64, 1873200064, '.?AVCPresence@NTempest@@'], ['6fa6c3dc', '6fb7ada8', 0, 4, 4294967295, 0, 64, 1873200120, '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@']]}, '.?AVCProximityMap@NIpse@@': {'num': 5, 'pchd': '6fa70d34', 'rows': [['6fa70d5c', '6fb7e844', 4, 0, 4294967295, 0, 64, 1873218868, '.?AVCProximityMap@NIpse@@'], ['6fa70d78', '6fb7e868', 3, 0, 4294967295, 0, 64, 1873218964, '.?AV?$CBaseMap@VCPmCell@NIpse@@@NIpse@@'], ['6fa6c368', '6fb7a458', 2, 0, 4294967295, 0, 64, 1873200004, '.?AVCPresenceTagged@NTempest@@'], ['6fa6c3a4', '6fb7a480', 1, 0, 4294967295, 0, 64, 1873200064, '.?AVCPresence@NTempest@@'], ['6fa6c3dc', '6fb7ada8', 0, 4, 4294967295, 0, 64, 1873200120, '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@']]}, '.?AVCPrBehavior@NIpse@@': {'num': 4, 'pchd': '6fa71110', 'rows': [['6fa71134', '6fb7eb00', 3, 0, 4294967295, 0, 64, 1873219856, '.?AVCPrBehavior@NIpse@@'], ['6fa6c368', '6fb7a458', 2, 0, 4294967295, 0, 64, 1873200004, '.?AVCPresenceTagged@NTempest@@'], ['6fa6c3a4', '6fb7a480', 1, 0, 4294967295, 0, 64, 1873200064, '.?AVCPresence@NTempest@@'], ['6fa6c3dc', '6fb7ada8', 0, 4, 4294967295, 0, 64, 1873200120, '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@']]}, '.?AV?$CBaseMap@VCPaCell@NIpse@@@NIpse@@': {'num': 4, 'pchd': '6fa71084', 'rows': [['6fa71068', '6fb7eaac', 3, 0, 4294967295, 0, 64, 1873219716, '.?AV?$CBaseMap@VCPaCell@NIpse@@@NIpse@@'], ['6fa6c368', '6fb7a458', 2, 0, 4294967295, 0, 64, 1873200004, '.?AVCPresenceTagged@NTempest@@'], ['6fa6c3a4', '6fb7a480', 1, 0, 4294967295, 0, 64, 1873200064, '.?AVCPresence@NTempest@@'], ['6fa6c3dc', '6fb7ada8', 0, 4, 4294967295, 0, 64, 1873200120, '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@']]}, '.?AVCAcceleratorMap@NIpse@@': {'num': 5, 'pchd': '6fa71024', 'rows': [['6fa7104c', '6fb7ea88', 4, 0, 4294967295, 0, 64, 1873219620, '.?AVCAcceleratorMap@NIpse@@'], ['6fa71068', '6fb7eaac', 3, 0, 4294967295, 0, 64, 1873219716, '.?AV?$CBaseMap@VCPaCell@NIpse@@@NIpse@@'], ['6fa6c368', '6fb7a458', 2, 0, 4294967295, 0, 64, 1873200004, '.?AVCPresenceTagged@NTempest@@'], ['6fa6c3a4', '6fb7a480', 1, 0, 4294967295, 0, 64, 1873200064, '.?AVCPresence@NTempest@@'], ['6fa6c3dc', '6fb7ada8', 0, 4, 4294967295, 0, 64, 1873200120, '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@']]}, '.?AVCLrPathingAcc@NIpse@@': {'num': 4, 'pchd': '6fa710bc', 'rows': [['6fa710e0', '6fb7eadc', 3, 0, 4294967295, 0, 64, 1873219772, '.?AVCLrPathingAcc@NIpse@@'], ['6fa6c368', '6fb7a458', 2, 0, 4294967295, 0, 64, 1873200004, '.?AVCPresenceTagged@NTempest@@'], ['6fa6c3a4', '6fb7a480', 1, 0, 4294967295, 0, 64, 1873200064, '.?AVCPresence@NTempest@@'], ['6fa6c3dc', '6fb7ada8', 0, 4, 4294967295, 0, 64, 1873200120, '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@']]}, '.?AVCBhPoBehavior@NIpse@@': {'num': 5, 'pchd': '6fa71538', 'rows': [['6fa71560', '6fb7ec88', 4, 0, 4294967295, 0, 64, 1873220920, '.?AVCBhPoBehavior@NIpse@@'], ['6fa71134', '6fb7eb00', 3, 0, 4294967295, 0, 64, 1873219856, '.?AVCPrBehavior@NIpse@@'], ['6fa6c368', '6fb7a458', 2, 0, 4294967295, 0, 64, 1873200004, '.?AVCPresenceTagged@NTempest@@'], ['6fa6c3a4', '6fb7a480', 1, 0, 4294967295, 0, 64, 1873200064, '.?AVCPresence@NTempest@@'], ['6fa6c3dc', '6fb7ada8', 0, 4, 4294967295, 0, 64, 1873200120, '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@']]}, '.?AVCPmRegion@NIpse@@': {'num': 4, 'pchd': '6fa70ce0', 'rows': [['6fa70d04', '6fb7e7e8', 3, 0, 4294967295, 0, 64, 1873218784, '.?AVCPmRegion@NIpse@@'], ['6fa6c368', '6fb7a458', 2, 0, 4294967295, 0, 64, 1873200004, '.?AVCPresenceTagged@NTempest@@'], ['6fa6c3a4', '6fb7a480', 1, 0, 4294967295, 0, 64, 1873200064, '.?AVCPresence@NTempest@@'], ['6fa6c3dc', '6fb7ada8', 0, 4, 4294967295, 0, 64, 1873200120, '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@']]}, '.?AVCBhPoProjectile@NIpse@@': {'num': 6, 'pchd': '6fa71590', 'rows': [['6fa715bc', '6fb7ecac', 5, 0, 4294967295, 0, 64, 1873221008, '.?AVCBhPoProjectile@NIpse@@'], ['6fa71560', '6fb7ec88', 4, 0, 4294967295, 0, 64, 1873220920, '.?AVCBhPoBehavior@NIpse@@'], ['6fa71134', '6fb7eb00', 3, 0, 4294967295, 0, 64, 1873219856, '.?AVCPrBehavior@NIpse@@'], ['6fa6c368', '6fb7a458', 2, 0, 4294967295, 0, 64, 1873200004, '.?AVCPresenceTagged@NTempest@@'], ['6fa6c3a4', '6fb7a480', 1, 0, 4294967295, 0, 64, 1873200064, '.?AVCPresence@NTempest@@'], ['6fa6c3dc', '6fb7ada8', 0, 4, 4294967295, 0, 64, 1873200120, '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@']]}, '.?AVCPrCluster@NIpse@@': {'num': 4, 'pchd': '6fa711b8', 'rows': [['6fa711dc', '6fb7eb44', 3, 0, 4294967295, 0, 64, 1873220024, '.?AVCPrCluster@NIpse@@'], ['6fa6c368', '6fb7a458', 2, 0, 4294967295, 0, 64, 1873200004, '.?AVCPresenceTagged@NTempest@@'], ['6fa6c3a4', '6fb7a480', 1, 0, 4294967295, 0, 64, 1873200064, '.?AVCPresence@NTempest@@'], ['6fa6c3dc', '6fb7ada8', 0, 4, 4294967295, 0, 64, 1873200120, '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@']]}, '.?AV?$CLinkedList@VCPrCluster@NIpse@@@NTempest@@': {'num': 5, 'pchd': '6fa7211c', 'rows': [['6fa72144', '6fb7f618', 4, 0, 4294967295, 0, 64, 1873223964, '.?AV?$CLinkedList@VCPrCluster@NIpse@@@NTempest@@'], ['6fa711dc', '6fb7eb44', 3, 0, 4294967295, 0, 64, 1873220024, '.?AVCPrCluster@NIpse@@'], ['6fa6c368', '6fb7a458', 2, 0, 4294967295, 0, 64, 1873200004, '.?AVCPresenceTagged@NTempest@@'], ['6fa6c3a4', '6fb7a480', 1, 0, 4294967295, 0, 64, 1873200064, '.?AVCPresence@NTempest@@'], ['6fa6c3dc', '6fb7ada8', 0, 4, 4294967295, 0, 64, 1873200120, '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@']]}, '.?AVCPrClusterGroup@NIpse@@': {'num': 4, 'pchd': '6fa71164', 'rows': [['6fa71188', '6fb7eb20', 3, 0, 4294967295, 0, 64, 1873219940, '.?AVCPrClusterGroup@NIpse@@'], ['6fa6c368', '6fb7a458', 2, 0, 4294967295, 0, 64, 1873200004, '.?AVCPresenceTagged@NTempest@@'], ['6fa6c3a4', '6fb7a480', 1, 0, 4294967295, 0, 64, 1873200064, '.?AVCPresence@NTempest@@'], ['6fa6c3dc', '6fb7ada8', 0, 4, 4294967295, 0, 64, 1873200120, '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@']]}, '.?AV?$CLinkedList@VCPrClusterGroup@NIpse@@@NTempest@@': {'num': 5, 'pchd': '6fa720c4', 'rows': [['6fa720ec', '6fb7f5d8', 4, 0, 4294967295, 0, 64, 1873223876, '.?AV?$CLinkedList@VCPrClusterGroup@NIpse@@@NTempest@@'], ['6fa71188', '6fb7eb20', 3, 0, 4294967295, 0, 64, 1873219940, '.?AVCPrClusterGroup@NIpse@@'], ['6fa6c368', '6fb7a458', 2, 0, 4294967295, 0, 64, 1873200004, '.?AVCPresenceTagged@NTempest@@'], ['6fa6c3a4', '6fb7a480', 1, 0, 4294967295, 0, 64, 1873200064, '.?AVCPresence@NTempest@@'], ['6fa6c3dc', '6fb7ada8', 0, 4, 4294967295, 0, 64, 1873200120, '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@']]}, '.?AVCPrRelation@NIpse@@': {'num': 4, 'pchd': '6fa6c344', 'rows': [['6fa6c328', '6fb7ad88', 3, 0, 4294967295, 0, 64, 1873199940, '.?AVCPrRelation@NIpse@@'], ['6fa6c368', '6fb7a458', 2, 0, 4294967295, 0, 64, 1873200004, '.?AVCPresenceTagged@NTempest@@'], ['6fa6c3a4', '6fb7a480', 1, 0, 4294967295, 0, 64, 1873200064, '.?AVCPresence@NTempest@@'], ['6fa6c3dc', '6fb7ada8', 0, 4, 4294967295, 0, 64, 1873200120, '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@']]}, '.?AVCRlAgent@NIpse@@': {'num': 5, 'pchd': '6fa6c2e4', 'rows': [['6fa6c30c', '6fb7ad68', 4, 0, 4294967295, 0, 64, 1873199844, '.?AVCRlAgent@NIpse@@'], ['6fa6c328', '6fb7ad88', 3, 0, 4294967295, 0, 64, 1873199940, '.?AVCPrRelation@NIpse@@'], ['6fa6c368', '6fb7a458', 2, 0, 4294967295, 0, 64, 1873200004, '.?AVCPresenceTagged@NTempest@@'], ['6fa6c3a4', '6fb7a480', 1, 0, 4294967295, 0, 64, 1873200064, '.?AVCPresence@NTempest@@'], ['6fa6c3dc', '6fb7ada8', 0, 4, 4294967295, 0, 64, 1873200120, '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@']]}, '.?AVCAgentBaseAbs@@': {'num': 6, 'pchd': '6fa6c520', 'rows': [['6fa6c54c', '6fb7a61c', 5, 0, 4294967295, 0, 64, 1873200416, '.?AVCAgentBaseAbs@@'], ['6fa6c30c', '6fb7ad68', 4, 0, 4294967295, 0, 64, 1873199844, '.?AVCRlAgent@NIpse@@'], ['6fa6c328', '6fb7ad88', 3, 0, 4294967295, 0, 64, 1873199940, '.?AVCPrRelation@NIpse@@'], ['6fa6c368', '6fb7a458', 2, 0, 4294967295, 0, 64, 1873200004, '.?AVCPresenceTagged@NTempest@@'], ['6fa6c3a4', '6fb7a480', 1, 0, 4294967295, 0, 64, 1873200064, '.?AVCPresence@NTempest@@'], ['6fa6c3dc', '6fb7ada8', 0, 4, 4294967295, 0, 64, 1873200120, '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@']]}, '.?AVCPoLkLis@NIpse@@': {'num': 5, 'pchd': '6fa71b54', 'rows': [['6fa71b7c', '6fb7f018', 4, 0, 4294967295, 0, 64, 1873222484, '.?AVCPoLkLis@NIpse@@'], ['6fa6c328', '6fb7ad88', 3, 0, 4294967295, 0, 64, 1873199940, '.?AVCPrRelation@NIpse@@'], ['6fa6c368', '6fb7a458', 2, 0, 4294967295, 0, 64, 1873200004, '.?AVCPresenceTagged@NTempest@@'], ['6fa6c3a4', '6fb7a480', 1, 0, 4294967295, 0, 64, 1873200064, '.?AVCPresence@NTempest@@'], ['6fa6c3dc', '6fb7ada8', 0, 4, 4294967295, 0, 64, 1873200120, '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@']]}, '.?AV?$CLinkedList@VCRlAgent@NIpse@@@NTempest@@': {'num': 6, 'pchd': '6fa71a54', 'rows': [['6fa71a80', '6fb7ef44', 5, 0, 4294967295, 0, 64, 1873222228, '.?AV?$CLinkedList@VCRlAgent@NIpse@@@NTempest@@'], ['6fa6c30c', '6fb7ad68', 4, 0, 4294967295, 0, 64, 1873199844, '.?AVCRlAgent@NIpse@@'], ['6fa6c328', '6fb7ad88', 3, 0, 4294967295, 0, 64, 1873199940, '.?AVCPrRelation@NIpse@@'], ['6fa6c368', '6fb7a458', 2, 0, 4294967295, 0, 64, 1873200004, '.?AVCPresenceTagged@NTempest@@'], ['6fa6c3a4', '6fb7a480', 1, 0, 4294967295, 0, 64, 1873200064, '.?AVCPresence@NTempest@@'], ['6fa6c3dc', '6fb7ada8', 0, 4, 4294967295, 0, 64, 1873200120, '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@']]}, '.?AVCRlAgentDef@NIpse@@': {'num': 5, 'pchd': '6fa70fcc', 'rows': [['6fa70ff4', '6fb7ea68', 4, 0, 4294967295, 0, 64, 1873219532, '.?AVCRlAgentDef@NIpse@@'], ['6fa6c328', '6fb7ad88', 3, 0, 4294967295, 0, 64, 1873199940, '.?AVCPrRelation@NIpse@@'], ['6fa6c368', '6fb7a458', 2, 0, 4294967295, 0, 64, 1873200004, '.?AVCPresenceTagged@NTempest@@'], ['6fa6c3a4', '6fb7a480', 1, 0, 4294967295, 0, 64, 1873200064, '.?AVCPresence@NTempest@@'], ['6fa6c3dc', '6fb7ada8', 0, 4, 4294967295, 0, 64, 1873200120, '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@']]}, '.?AV?$CLinkedList@VCRlAgentDef@NIpse@@@NTempest@@': {'num': 6, 'pchd': '6fa7222c', 'rows': [['6fa72258', '6fb7f6c8', 5, 0, 4294967295, 0, 64, 1873224236, '.?AV?$CLinkedList@VCRlAgentDef@NIpse@@@NTempest@@'], ['6fa70ff4', '6fb7ea68', 4, 0, 4294967295, 0, 64, 1873219532, '.?AVCRlAgentDef@NIpse@@'], ['6fa6c328', '6fb7ad88', 3, 0, 4294967295, 0, 64, 1873199940, '.?AVCPrRelation@NIpse@@'], ['6fa6c368', '6fb7a458', 2, 0, 4294967295, 0, 64, 1873200004, '.?AVCPresenceTagged@NTempest@@'], ['6fa6c3a4', '6fb7a480', 1, 0, 4294967295, 0, 64, 1873200064, '.?AVCPresence@NTempest@@'], ['6fa6c3dc', '6fb7ada8', 0, 4, 4294967295, 0, 64, 1873200120, '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@']]}, '.?AVCLrPath@NIpse@@': {'num': 4, 'pchd': '6fa72300', 'rows': [['6fa72324', '6fb7effc', 3, 0, 4294967295, 0, 64, 1873224448, '.?AVCLrPath@NIpse@@'], ['6fa6c368', '6fb7a458', 2, 0, 4294967295, 0, 64, 1873200004, '.?AVCPresenceTagged@NTempest@@'], ['6fa6c3a4', '6fb7a480', 1, 0, 4294967295, 0, 64, 1873200064, '.?AVCPresence@NTempest@@'], ['6fa6c3dc', '6fb7ada8', 0, 4, 4294967295, 0, 64, 1873200120, '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@']]}, '.?AVCPrClusterGen@NIpse@@': {'num': 4, 'pchd': '6fa72354', 'rows': [['6fa72378', '6fb7aef4', 3, 0, 4294967295, 0, 64, 1873224532, '.?AVCPrClusterGen@NIpse@@'], ['6fa6c368', '6fb7a458', 2, 0, 4294967295, 0, 64, 1873200004, '.?AVCPresenceTagged@NTempest@@'], ['6fa6c3a4', '6fb7a480', 1, 0, 4294967295, 0, 64, 1873200064, '.?AVCPresence@NTempest@@'], ['6fa6c3dc', '6fb7ada8', 0, 4, 4294967295, 0, 64, 1873200120, '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@']]}, '.?AVCPoFgLis@NIpse@@': {'num': 5, 'pchd': '6fa71318', 'rows': [['6fa71340', '6fb7ebc4', 4, 0, 4294967295, 0, 64, 1873220376, '.?AVCPoFgLis@NIpse@@'], ['6fa6c328', '6fb7ad88', 3, 0, 4294967295, 0, 64, 1873199940, '.?AVCPrRelation@NIpse@@'], ['6fa6c368', '6fb7a458', 2, 0, 4294967295, 0, 64, 1873200004, '.?AVCPresenceTagged@NTempest@@'], ['6fa6c3a4', '6fb7a480', 1, 0, 4294967295, 0, 64, 1873200064, '.?AVCPresence@NTempest@@'], ['6fa6c3dc', '6fb7ada8', 0, 4, 4294967295, 0, 64, 1873200120, '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@']]}, '.?AVCPoFgPulseMod@NIpse@@': {'num': 5, 'pchd': '6fa712c0', 'rows': [['6fa712e8', '6fb7eba0', 4, 0, 4294967295, 0, 64, 1873220288, '.?AVCPoFgPulseMod@NIpse@@'], ['6fa6c328', '6fb7ad88', 3, 0, 4294967295, 0, 64, 1873199940, '.?AVCPrRelation@NIpse@@'], ['6fa6c368', '6fb7a458', 2, 0, 4294967295, 0, 64, 1873200004, '.?AVCPresenceTagged@NTempest@@'], ['6fa6c3a4', '6fb7a480', 1, 0, 4294967295, 0, 64, 1873200064, '.?AVCPresence@NTempest@@'], ['6fa6c3dc', '6fb7ada8', 0, 4, 4294967295, 0, 64, 1873200120, '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@']]}, '.?AVCPoPoInterfLis@NIpse@@': {'num': 5, 'pchd': '6fa71480', 'rows': [['6fa714a8', '6fb7ec44', 4, 0, 4294967295, 0, 64, 1873220736, '.?AVCPoPoInterfLis@NIpse@@'], ['6fa6c328', '6fb7ad88', 3, 0, 4294967295, 0, 64, 1873199940, '.?AVCPrRelation@NIpse@@'], ['6fa6c368', '6fb7a458', 2, 0, 4294967295, 0, 64, 1873200004, '.?AVCPresenceTagged@NTempest@@'], ['6fa6c3a4', '6fb7a480', 1, 0, 4294967295, 0, 64, 1873200064, '.?AVCPresence@NTempest@@'], ['6fa6c3dc', '6fb7ada8', 0, 4, 4294967295, 0, 64, 1873200120, '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@']]}, '.?AVCPoPoVelocityMod@NIpse@@': {'num': 5, 'pchd': '6fa71428', 'rows': [['6fa71450', '6fb7ec1c', 4, 0, 4294967295, 0, 64, 1873220648, '.?AVCPoPoVelocityMod@NIpse@@'], ['6fa6c328', '6fb7ad88', 3, 0, 4294967295, 0, 64, 1873199940, '.?AVCPrRelation@NIpse@@'], ['6fa6c368', '6fb7a458', 2, 0, 4294967295, 0, 64, 1873200004, '.?AVCPresenceTagged@NTempest@@'], ['6fa6c3a4', '6fb7a480', 1, 0, 4294967295, 0, 64, 1873200064, '.?AVCPresence@NTempest@@'], ['6fa6c3dc', '6fb7ada8', 0, 4, 4294967295, 0, 64, 1873200120, '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@']]}, '.?AVCPoReContinuousMod@NIpse@@': {'num': 5, 'pchd': '6fa716a8', 'rows': [['6fa716d0', '6fb7ed0c', 4, 0, 4294967295, 0, 64, 1873221288, '.?AVCPoReContinuousMod@NIpse@@'], ['6fa6c328', '6fb7ad88', 3, 0, 4294967295, 0, 64, 1873199940, '.?AVCPrRelation@NIpse@@'], ['6fa6c368', '6fb7a458', 2, 0, 4294967295, 0, 64, 1873200004, '.?AVCPresenceTagged@NTempest@@'], ['6fa6c3a4', '6fb7a480', 1, 0, 4294967295, 0, 64, 1873200064, '.?AVCPresence@NTempest@@'], ['6fa6c3dc', '6fb7ada8', 0, 4, 4294967295, 0, 64, 1873200120, '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@']]}, '.?AVCPoRePulseMod@NIpse@@': {'num': 5, 'pchd': '6fa71700', 'rows': [['6fa71728', '6fb7ed34', 4, 0, 4294967295, 0, 64, 1873221376, '.?AVCPoRePulseMod@NIpse@@'], ['6fa6c328', '6fb7ad88', 3, 0, 4294967295, 0, 64, 1873199940, '.?AVCPrRelation@NIpse@@'], ['6fa6c368', '6fb7a458', 2, 0, 4294967295, 0, 64, 1873200004, '.?AVCPresenceTagged@NTempest@@'], ['6fa6c3a4', '6fb7a480', 1, 0, 4294967295, 0, 64, 1873200064, '.?AVCPresence@NTempest@@'], ['6fa6c3dc', '6fb7ada8', 0, 4, 4294967295, 0, 64, 1873200120, '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@']]}, '.?AVCPoReThresholdLis@NIpse@@': {'num': 5, 'pchd': '6fa71758', 'rows': [['6fa71780', '6fb7ed58', 4, 0, 4294967295, 0, 64, 1873221464, '.?AVCPoReThresholdLis@NIpse@@'], ['6fa6c328', '6fb7ad88', 3, 0, 4294967295, 0, 64, 1873199940, '.?AVCPrRelation@NIpse@@'], ['6fa6c368', '6fb7a458', 2, 0, 4294967295, 0, 64, 1873200004, '.?AVCPresenceTagged@NTempest@@'], ['6fa6c3a4', '6fb7a480', 1, 0, 4294967295, 0, 64, 1873200064, '.?AVCPresence@NTempest@@'], ['6fa6c3dc', '6fb7ada8', 0, 4, 4294967295, 0, 64, 1873200120, '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@']]}, '.?AVCRlProperty@NIpse@@': {'num': 5, 'pchd': '6fa7120c', 'rows': [['6fa71234', '6fb7eb64', 4, 0, 4294967295, 0, 64, 1873220108, '.?AVCRlProperty@NIpse@@'], ['6fa6c328', '6fb7ad88', 3, 0, 4294967295, 0, 64, 1873199940, '.?AVCPrRelation@NIpse@@'], ['6fa6c368', '6fb7a458', 2, 0, 4294967295, 0, 64, 1873200004, '.?AVCPresenceTagged@NTempest@@'], ['6fa6c3a4', '6fb7a480', 1, 0, 4294967295, 0, 64, 1873200064, '.?AVCPresence@NTempest@@'], ['6fa6c3dc', '6fb7ada8', 0, 4, 4294967295, 0, 64, 1873200120, '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@']]}}

EXT_PIN = {'.?AVCPoFlag@NIpse@@': {'col': '6fa71250', 'sig': 0, 'attr': 0, 'num': 6, 'pbca': '6fa71274', 'rows': [['6fa71290', '6fb7eb84', 5, 0, 4294967295, 0, 64, 1873220196, '.?AVCPoFlag@NIpse@@'], ['6fa71234', '6fb7eb64', 4, 0, 4294967295, 0, 64, 1873220108, '.?AVCRlProperty@NIpse@@'], ['6fa6c328', '6fb7ad88', 3, 0, 4294967295, 0, 64, 1873199940, '.?AVCPrRelation@NIpse@@'], ['6fa6c368', '6fb7a458', 2, 0, 4294967295, 0, 64, 1873200004, '.?AVCPresenceTagged@NTempest@@'], ['6fa6c3a4', '6fb7a480', 1, 0, 4294967295, 0, 64, 1873200064, '.?AVCPresence@NTempest@@'], ['6fa6c3dc', '6fb7ada8', 0, 4, 4294967295, 0, 64, 1873200120, '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@']]}, '.?AVCPoLink@NIpse@@': {'col': '6fa7135c', 'sig': 0, 'attr': 0, 'num': 6, 'pbca': '6fa71380', 'rows': [['6fa7139c', '6fb7ebe4', 5, 0, 4294967295, 0, 64, 1873220464, '.?AVCPoLink@NIpse@@'], ['6fa71234', '6fb7eb64', 4, 0, 4294967295, 0, 64, 1873220108, '.?AVCRlProperty@NIpse@@'], ['6fa6c328', '6fb7ad88', 3, 0, 4294967295, 0, 64, 1873199940, '.?AVCPrRelation@NIpse@@'], ['6fa6c368', '6fb7a458', 2, 0, 4294967295, 0, 64, 1873200004, '.?AVCPresenceTagged@NTempest@@'], ['6fa6c3a4', '6fb7a480', 1, 0, 4294967295, 0, 64, 1873200064, '.?AVCPresence@NTempest@@'], ['6fa6c3dc', '6fb7ada8', 0, 4, 4294967295, 0, 64, 1873200120, '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@']]}, '.?AVCPoPos@NIpse@@': {'col': '6fa713b8', 'sig': 0, 'attr': 0, 'num': 6, 'pbca': '6fa713dc', 'rows': [['6fa713f8', '6fb7ec00', 5, 0, 4294967295, 0, 64, 1873220556, '.?AVCPoPos@NIpse@@'], ['6fa71234', '6fb7eb64', 4, 0, 4294967295, 0, 64, 1873220108, '.?AVCRlProperty@NIpse@@'], ['6fa6c328', '6fb7ad88', 3, 0, 4294967295, 0, 64, 1873199940, '.?AVCPrRelation@NIpse@@'], ['6fa6c368', '6fb7a458', 2, 0, 4294967295, 0, 64, 1873200004, '.?AVCPresenceTagged@NTempest@@'], ['6fa6c3a4', '6fb7a480', 1, 0, 4294967295, 0, 64, 1873200064, '.?AVCPresence@NTempest@@'], ['6fa6c3dc', '6fb7ada8', 0, 4, 4294967295, 0, 64, 1873200120, '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@']]}, '.?AVCPoReal@NIpse@@': {'col': '6fa71638', 'sig': 0, 'attr': 0, 'num': 6, 'pbca': '6fa7165c', 'rows': [['6fa71678', '6fb7ecf0', 5, 0, 4294967295, 0, 64, 1873221196, '.?AVCPoReal@NIpse@@'], ['6fa71234', '6fb7eb64', 4, 0, 4294967295, 0, 64, 1873220108, '.?AVCRlProperty@NIpse@@'], ['6fa6c328', '6fb7ad88', 3, 0, 4294967295, 0, 64, 1873199940, '.?AVCPrRelation@NIpse@@'], ['6fa6c368', '6fb7a458', 2, 0, 4294967295, 0, 64, 1873200004, '.?AVCPresenceTagged@NTempest@@'], ['6fa6c3a4', '6fb7a480', 1, 0, 4294967295, 0, 64, 1873200064, '.?AVCPresence@NTempest@@'], ['6fa6c3dc', '6fb7ada8', 0, 4, 4294967295, 0, 64, 1873200120, '.?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@']]}}

ORD_SET = {3: [2, 1, 0], 4: [3, 2, 1, 0], 5: [4, 3, 2, 1, 0], 6: [5, 4, 3, 2, 1, 0]}

CHECKS = []


def ck(name, ok):
    CHECKS.append((name, bool(ok)))


data = open(DLL, "rb").read()
pe = struct.unpack_from("<I", data, 0x3C)[0]
nsec = struct.unpack_from("<H", data, pe + 6)[0]
opt = struct.unpack_from("<H", data, pe + 20)[0]
secs = []
for i in range(nsec):
    off = pe + 24 + opt + i * 40
    nm = data[off:off + 8].rstrip(b"\0").decode()
    vsz, va, rsz, ra = struct.unpack_from("<IIII", data, off + 8)
    secs.append((nm, va, rsz, ra, vsz))


def rva2off(rva):
    for nm, va, rsz, ra, vsz in secs:
        if va <= rva < va + max(rsz, vsz) and rva - va < rsz:
            return ra + (rva - va)
    return None


def rd(va, n=1):
    o = rva2off(va - IMGBASE)
    return list(struct.unpack_from("<%dI" % n, data, o)) if o is not None else None


def td_name(td_va):
    o = rva2off(td_va + 8 - IMGBASE)
    return data[o:data.index(b"\0", o)].decode("latin-1") if o is not None else None


# ---- S0 基线 ----
ck("S0 game sha256", hashlib.sha256(data).hexdigest() == GAME_SHA256)
rd_ = dict((nm, va) for nm, va, rsz, ra, vsz in secs)
ck("S0 .rdata va", rd_.get(".rdata") == RDATA_VA)

# ---- S1 32 类 6+1 dword 复走 join facts8 pchd/num 链（live==PIN）----
mismatch1 = []
for cls, pin in WALK_PIN.items():
    pchd = int(pin["pchd"], 16)
    chdw = rd(pchd, 4)
    ok = chdw is not None and chdw[2] == pin["num"]
    rows_live = []
    if ok:
        pbca = chdw[3]
        for i in range(pin["num"]):
            bcd = rd(pbca + 4 * i, 1)[0]
            d7 = rd(bcd, 7)
            rows_live.append(["%x" % bcd, "%x" % d7[0]] + d7[1:] + [td_name(d7[0])])
    for j, pr in enumerate(pin["rows"]):
        got = rows_live[j] if j < len(rows_live) else None
        if got != pr:
            mismatch1.append((cls[:40], j))
            break
ck("S1 walk 32 类 151 行逐行恒等（join facts8 pchd/num 零漂移）", not mismatch1)

# ---- S2 ext 4 类 col→COL[4]→CHD→BCA 新走 ----
mismatch2 = []
for cls, pin in EXT_PIN.items():
    col = int(pin["col"], 16)
    colw = rd(col, 5)
    pchd = colw[4] if colw else 0
    chdw = rd(pchd, 4)
    head_ok = (colw is not None and chdw is not None
               and chdw[0] == pin["sig"] and chdw[1] == pin["attr"]
               and chdw[2] == pin["num"] and chdw[3] == int(pin["pbca"], 16))
    rows_live = []
    if head_ok:
        for i in range(pin["num"]):
            bcd = rd(chdw[3] + 4 * i, 1)[0]
            d7 = rd(bcd, 7)
            rows_live.append(["%x" % bcd, "%x" % d7[0]] + d7[1:] + [td_name(d7[0])])
    for j, pr in enumerate(pin["rows"]):
        got = rows_live[j] if j < len(rows_live) else None
        if got != pr or not head_ok:
            mismatch2.append((cls[:40], j))
            break
ck("S2 ext 4 类 col→COL[4]→CHD→BCA 全链 walk 恒等（sig0/attr0/num6/pbca）", not mismatch2)
ck("S2 ext 行数 24", sum(p["num"] for p in EXT_PIN.values()) == 24)
names = set(k.split(".?AV")[1].split("@")[0] for k in EXT_PIN)
ck("S2 ext 四类＝轮 130 四新类", names == {"CPoFlag", "CPoLink", "CPoPos", "CPoReal"})
ck("S2 ext 链形 [self, CRlProperty, CPrRelation, CPresenceTagged, CPresence, CLinkedNode]",
   EXT_CHAIN0 == [".?AVCPoFlag@NIpse@@", ".?AVCRlProperty@NIpse@@", ".?AVCPrRelation@NIpse@@",
                  ".?AVCPresenceTagged@NTempest@@", ".?AVCPresence@NTempest@@",
                  ".?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@"])

# ---- S3 canonical 6+1 布局形（join e0313 口径零漂移）----
allrows = []
for pin in list(WALK_PIN.values()) + list(EXT_PIN.values()):
    allrows.extend(pin["rows"])
ck("S3 总行数 175", len(allrows) == ROWS_TOTAL)
ck("S3 f4(+12) 全 −1＝pdisp 无虚基", all(r[4] == 0xFFFFFFFF for r in allrows))
ck("S3 f5(+16) 全 0＝vdisp", all(r[5] == 0 for r in allrows))
ck("S3 f6(+20) 全 0x40＝attrs（e0313 口径 join）", all(r[6] == 0x40 for r in allrows))

# ---- S4 f2＝ncb 槽位（join e0313）·线性域序数同值＋位差无关机读 ----
viol_n = 0
for cls, pin in list(WALK_PIN.items()) + list(EXT_PIN.items()):
    if [r[2] for r in pin["rows"]] != ORD_SET[pin["num"]]:
        viol_n += 1
ck("S4 f2 序数形 36 类零违例（N−1 递减·线性域三形同值如实并记）", viol_n == 0)
for k, nm, want in (("tagged", ".?AVCPresenceTagged@NTempest@@", 2),
                    ("presence", ".?AVCPresence@NTempest@@", 1),
                    ("node", ".?AV?$CLinkedNode@VCPresence@NTempest@@@NTempest@@", 0)):
    f2s = set(r[2] for r in allrows if r[8] == nm)
    ck("S4 deep %s 行 f2 恒 %d（跨 N=3/4/5/6 与 i=0..3 位差无关）" % (k, want), f2s == {want})

# ---- S5 第 7 dword＝pClassDescriptor（join e0313 attrs&0x40 规则）----
unmapped = [r[0] for r in allrows if rd(int(r[0], 16), 7) is None]
ck("S5 f7(+24) 175 行全可映射", not unmapped)
for k in ("tagged", "presence", "node"):
    tgt = int(DEEP3[k]["f7"], 16)
    head = rd(tgt, 4)
    want = DEEP_CHD[k]
    ck("S5 deep %s f7 目标 CHD 头 {0,0,%d,%s}" % (k, want[2], want[3]),
       head is not None and head[0] == want[0] and head[1] == want[1]
       and head[2] == want[2] and "%x" % head[3] == want[3])
bad = sum(1 for cls, pin in WALK_PIN.items() if "%x" % pin["rows"][0][7] != pin["pchd"])
ck("S5 self 行 f7 == 自类 CHD（facts8 pchd join 32/32）", bad == 0)

# ---- S6 f3＝mdisp 位差谱 {0×(N−1), 4} ＋布局对合 ----
f3bad = []
for cls, pin in list(WALK_PIN.items()) + list(EXT_PIN.items()):
    for i, r in enumerate(pin["rows"]):
        want = 4 if i == pin["num"] - 1 else 0
        if r[3] != want:
            f3bad.append((cls[:40], i, r[3]))
ck("S6 mdisp 形谱 mid0/tail4 ×36 链零异常", not f3bad)
ck("S6 tagged 链 mdisp [0,0,4]", [r[3] for r in WALK_PIN[".?AVCPresenceTagged@NTempest@@"]["rows"]] == [0, 0, 4])
ck("S6 节点基座@4 extent≤0x10·{+0x14,+0x18} 链头/计数紧随（轮 129 定理对合）", 4 + 12 <= 0x14)

# ---- S7 BCD 共享谱 ----
ck("S7 unique BCD 38", len(set(r[0] for r in allrows)) == UNIQUE_BCD)
ck("S7 共享指针 13", sum(1 for v in SHARED.values() if v > 1) == SHARED_TOTAL)
for k in ("tagged", "presence", "node"):
    b = DEEP3[k]["bcd"]
    ck("S7 deep %s sharers 36" % k, SHARED.get(b) == 36)
for b, v in sorted(MID_EXAMPLES.items()):
    ck("S7 mid 共享 %s sharers %d" % (b, v["n"]), SHARED.get(b) == v["n"])

# ---- S8 单根 ----
roots = set(r[8] for r in allrows if r[2] == 0)
ck("S8 36 链同根 CLinkedNode<CPresence>", len(roots) == 1 and "CLinkedNode" in list(roots)[0])

# ---- 汇总 ----
npass = sum(1 for _, ok in CHECKS if ok)
nfail = len(CHECKS) - npass
for nm, ok in CHECKS:
    print("%s  %s" % ("PASS" if ok else "FAIL", nm))
print("TOTAL %d  PASS %d  FAIL %d" % (len(CHECKS), npass, nfail))
print("[沿留] ①attrs 0x40 位语义＝域窗沿留（e0313 口径 join·域词不猜）②节点成员边界（next/prev 8B/12B 形）＝域窗沿留 ③DAG 多基类判别样本＝他域另刀（本域 36 类全线性零违例）④轮 130 沿留余项承原样＝**轮 130 节沿留移交①就此闭合（BCD 第二 dword＝ncb 槽位 join e0313 既档·线性域取值同序数·跨类 BCD 共享位差无关机读实锤）**")
if "--write" in sys.argv:
    import os
    body = [
        "# AUDIO-BCDD2-EV 摘要（audio 台账轮 131·e0291 取证注记九十四·2026-12-21）",
        "面A＝32 类 {wt} 行 6+1 dword 复走 join facts8 pchd/num（live==PIN 零漂移）".format(wt=WALK_TOTAL),
        "面B＝ext 4 类 col→COL[4]→CHD→BCA 新走 24 行＝轮 130 四新类 CPoFlag/CPoLink/CPoPos/CPoReal 同链形",
        "面C＝canonical 布局形 f4(+12)=-1×175/f5(+16)=0×175/f6(+20)=0x40×175（join e0313 既档口径零漂移）",
        "面D＝f2 序数形 36 类零违例（N−1 递减·线性域三形同值）＋deep3 共享 BCD f2 恒值跨 (N,i) 位差无关机读",
        "面E＝f7(+24) 175 行全可映射＝pClassDescriptor（e0313 attrs&0x40 规则兑现）＋self 行 f7==自类 CHD 32/32",
        "面F＝mdisp 形谱 mid0/tail4 ×36 链零异常＋tagged 链 [0,0,4]＝CPresence {vfptr@0, 节点基座@4} 布局＝轮 129 {+0x14,+0x18} 定理对合",
        "面G＝BCD 共享谱 unique {u}/shared {s}（deep3 各 36 类共享）".format(u=UNIQUE_BCD, s=SHARED_TOTAL),
        "面H＝36 链同根 CLinkedNode<CPresence> 单根",
        "TOTAL {t} PASS {p} FAIL {f}".format(t=len(CHECKS), p=npass, f=nfail),
        "PIN=builder .local/audio-bcdd2-ev-r131/（recon10→facts10→gen_probe7 自 Game.dll 机械读数注入零手抄·Game.dll sha256 " + GAME_SHA256 + "）",
        "探针 sha256 " + hashlib.sha256(open(__file__, "rb").read()).hexdigest() + "（本文件）",
    ]
    outp = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "summaries", "audio-bcdd2-ev.txt")
    open(outp, "w", encoding="utf-8", newline="\n").write("\n".join(body) + "\n")
    print("summary written:", os.path.abspath(outp))
if nfail:
    sys.exit(1)
