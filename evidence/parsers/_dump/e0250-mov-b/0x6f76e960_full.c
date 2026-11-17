
/* WARNING: Function: __alloca_probe replaced with injection: alloca_probe */

void FUN_6f76e960(int param_1,int param_2)

{
  uint *puVar1;
  int iVar2;
  uint uVar3;
  int in_EDX;
  undefined1 *puVar4;
  undefined4 uVar5;
  code *pcVar6;
  undefined4 local_3a8c;
  undefined1 local_3680 [48];
  uint local_3650;
  undefined1 local_210 [260];
  undefined1 local_10c [260];
  uint local_8;
  
  local_8 = DAT_6fb6a774 ^ (uint)&stack0xfffffffc;
  iVar2 = FUN_6f76ed90();
  if (iVar2 != 0) {
    FUN_6f1bb730();
    iVar2 = FUN_6f76e060(0,0,0);
    if (iVar2 != 0) {
      FUN_6f76ee40();
      Ordinal_501(local_210,"war3map",0x7fffffff);
      FUN_6f22f710();
      puVar4 = local_210;
      FUN_6f771060(puVar4);
      FUN_6f72f180(puVar4);
      FUN_6f2b3590(0);
      iVar2 = FUN_6f771060();
      *(uint *)(iVar2 + 0x93c) = (uint)(param_1 == 0);
      FUN_6f2b3590(0);
      uVar3 = local_3650 >> 4 & 1;
      FUN_6f771060(uVar3);
      FUN_6f73d890(uVar3);
      uVar3 = local_3650 >> 0xb & 1;
      FUN_6f771060(uVar3);
      FUN_6f722100(uVar3);
      uVar3 = local_3650 >> 0xc & 1;
      FUN_6f771060(uVar3);
      FUN_6f7221e0(uVar3);
      uVar5 = 0;
      puVar4 = local_3680;
      FUN_6f771060(puVar4,0);
      FUN_6f73d720(puVar4,uVar5);
      iVar2 = FUN_6f771060();
      puVar1 = (uint *)(iVar2 + 0x950);
      *puVar1 = *puVar1 | 1;
      if (*puVar1 == 0) {
        *(uint *)(iVar2 + 0x970) = *(uint *)(iVar2 + 0x970) & 0xfffffffd;
      }
      else {
        *(uint *)(iVar2 + 0x970) = *(uint *)(iVar2 + 0x970) | 2;
      }
      FUN_6f732820(2);
      iVar2 = FUN_6f771060();
      puVar1 = (uint *)(iVar2 + 0x950);
      *puVar1 = *puVar1 | 2;
      if (*puVar1 == 0) {
        *(uint *)(iVar2 + 0x970) = *(uint *)(iVar2 + 0x970) & 0xfffffffd;
      }
      else {
        *(uint *)(iVar2 + 0x970) = *(uint *)(iVar2 + 0x970) | 2;
      }
      FUN_6f732820(2);
      iVar2 = FUN_6f771060();
      puVar1 = (uint *)(iVar2 + 0x950);
      *puVar1 = *puVar1 | 4;
      if (*puVar1 == 0) {
        *(uint *)(iVar2 + 0x970) = *(uint *)(iVar2 + 0x970) & 0xfffffffd;
      }
      else {
        *(uint *)(iVar2 + 0x970) = *(uint *)(iVar2 + 0x970) | 2;
      }
      FUN_6f732820(2);
      iVar2 = FUN_6f771060();
      *(uint *)(iVar2 + 0x970) = *(uint *)(iVar2 + 0x970) & 0xfffffffd;
      FUN_6f732820(2);
      iVar2 = FUN_6f771060();
      *(uint *)(iVar2 + 0x970) = *(uint *)(iVar2 + 0x970) | 0x200;
      FUN_6f732820(0x200);
      FUN_6f2b3590(0);
      if (in_EDX != 0) {
        FUN_6f771060();
        FUN_6f715bd0();
      }
      FUN_6f2b3590(0);
      if (param_2 != 0) {
        Ordinal_501(local_10c,local_210,0x7fffffff);
        FUN_6f22f710();
        iVar2 = Ordinal_288(local_10c);
        if (iVar2 == 0) {
          Ordinal_501(local_10c,local_210,0x7fffffff);
          FUN_6f22f710();
        }
        FUN_6f76d960();
        FUN_6f02f680(&DAT_6fbede80,&DAT_6fbb82c4);
      }
      FUN_6f2b3590(0);
      pcVar6 = FUN_6f770be0;
      FUN_6f771060(FUN_6f770be0);
      FUN_6f73ced0(pcVar6);
      FUN_6f76da70();
      FUN_6f2b3590(0);
      iVar2 = FUN_6f771060();
      uVar5 = 0x7fffffff;
      *(code **)(iVar2 + 0x22ec) = FUN_6f770d70;
      iVar2 = FUN_6f770f50();
      Ordinal_501(iVar2 + 0x38);
      iVar2 = FUN_6f770f50();
      *(undefined4 *)(iVar2 + 0x13c) = local_3a8c;
      iVar2 = FUN_6f770f50();
      *(uint *)(iVar2 + 0x140) = local_3650;
      FUN_6f771125(uVar5);
      return;
    }
  }
  FUN_6f771125();
  return;
}

