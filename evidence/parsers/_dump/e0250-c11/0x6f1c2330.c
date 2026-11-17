
undefined4 FUN_6f1c2330(void)

{
  undefined4 uVar1;
  undefined4 uVar2;
  undefined4 uVar3;
  int iVar4;
  undefined4 uVar5;
  undefined4 uVar6;
  int in_ECX;
  undefined4 uVar7;
  uint uVar8;
  undefined4 uVar9;
  uint uVar10;
  undefined4 local_44;
  undefined4 local_40;
  int local_3c;
  undefined **local_30;
  undefined4 local_2c;
  undefined4 local_28;
  undefined **local_24;
  undefined4 local_20;
  undefined4 local_1c;
  uint local_18;
  uint local_14;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f8bda48;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  if (*(int *)(in_ECX + 800) == 0) {
    FUN_6f1cb4e0(DAT_6fb6a774 ^ (uint)&stack0xfffffffc);
    ExceptionList = local_10;
    return 1;
  }
  iVar4 = *(int *)(in_ECX + 0x30);
  local_18 = (uint)*(byte *)(iVar4 + 0x47);
  if (*(int *)(in_ECX + 0x32c) == 0) {
    uVar7 = *(undefined4 *)(iVar4 + 0x34);
  }
  else {
    uVar7 = 0x200;
  }
  local_14 = 0x1000000 << (*(byte *)(iVar4 + 0x46) & 0x1f) | *(uint *)(iVar4 + 0x38) & 0xf0ffffff;
  local_2c = 0;
  local_30 = RCString::vftable;
  local_28 = 0;
  local_8 = 1;
  FUN_6f0512e0(in_ECX + 0x2f0);
  local_8 = 2;
  FUN_6f1c3330(*(undefined2 *)(in_ECX + 0x28));
  uVar1 = FUN_6f24a890(1);
  local_20 = 0;
  local_24 = RCString::vftable;
  local_1c = 0;
  local_8._0_1_ = 4;
  FUN_6f051310(uVar1);
  local_8._0_1_ = 5;
  FUN_6f1c1f20(0,0);
  FUN_6f30d6f0();
  if (*(int *)(in_ECX + 0x3c8) == 0) {
    if (*(int *)(in_ECX + 0x328) != 0) {
      local_44 = 0;
      local_40 = 0;
      local_3c = 0;
      local_8._0_1_ = 6;
      FUN_6f2834c0();
      FUN_6f281460();
      FUN_6f2821e0();
      FUN_6f281ec0(&local_44,0xc);
      local_8._0_1_ = 5;
      if (local_3c != 0) {
        Ordinal_403(local_3c,s___AUSLOT_GAMESETUP_WAR3_0003_Net_6fb8278c,0xfffffffe,0);
      }
    }
    uVar1 = *(undefined4 *)(in_ECX + 0x330);
    iVar4 = in_ECX + 0x33c;
    uVar5 = *(undefined4 *)(in_ECX + 0x328);
    uVar6 = *(undefined4 *)(in_ECX + 0x32c);
    uVar9 = *(undefined4 *)(in_ECX + 0x324);
    uVar2 = thunk_FUN_6f0516f0(iVar4,uVar9,uVar6,uVar5,uVar1);
    uVar8 = local_18;
    uVar10 = local_14;
    uVar3 = thunk_FUN_6f0516f0(local_18,uVar7,local_14,uVar2);
    FUN_6f1cd600(uVar3,uVar8,uVar7,uVar10,uVar2,iVar4,uVar9,uVar6,uVar5,uVar1);
    uVar7 = *(undefined4 *)(in_ECX + 0x3c8);
    *(undefined4 *)(in_ECX + 800) = 0;
  }
  else {
    if (*(int *)(in_ECX + 0x328) != 0) {
      iVar4 = thunk_FUN_6f0516f0();
      if (iVar4 != 0) {
        iVar4 = in_ECX + 0x33c;
        uVar3 = 0;
        uVar7 = *(undefined4 *)(in_ECX + 0x328);
        uVar2 = 0;
        uVar1 = *(undefined4 *)(in_ECX + 0x324);
        uVar5 = thunk_FUN_6f0516f0(iVar4,uVar1,0,uVar7,0);
        uVar9 = 0x100;
        uVar8 = local_18;
        uVar10 = local_14;
        uVar6 = thunk_FUN_6f0516f0(local_18,0x100,local_14,uVar5);
        FUN_6f1cd600(uVar6,uVar8,uVar9,uVar10,uVar5,iVar4,uVar1,uVar2,uVar7,uVar3);
        uVar7 = 0;
        goto LAB_6f1c254d;
      }
    }
    uVar7 = 1;
  }
LAB_6f1c254d:
  local_8 = CONCAT31(local_8._1_3_,2);
  FUN_6f050a40();
  local_8 = 0xffffffff;
  FUN_6f050a40();
  ExceptionList = local_10;
  return uVar7;
}

