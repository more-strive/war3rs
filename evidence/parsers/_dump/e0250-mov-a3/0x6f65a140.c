
void FUN_6f65a140(undefined4 *param_1,undefined4 *param_2,undefined4 *param_3,uint param_4)

{
  int *piVar1;
  uint uVar2;
  ushort uVar3;
  int iVar4;
  float *pfVar5;
  int iVar6;
  undefined4 uVar7;
  uint uVar8;
  undefined4 in_ECX;
  undefined4 in_EDX;
  int *piVar9;
  float10 fVar10;
  undefined4 local_1f8;
  undefined4 local_1f4 [2];
  undefined4 *local_1ec;
  int *local_1e8;
  float local_1e4;
  undefined4 local_1e0;
  undefined4 local_1dc;
  float local_1d8;
  undefined4 local_1d4;
  undefined4 local_1c8;
  undefined4 local_164;
  undefined4 local_160;
  undefined4 local_15c;
  undefined4 local_1c;
  uint local_14;
  void *local_10;
  undefined1 *puStack_c;
  uint local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f927dd1;
  local_10 = ExceptionList;
  local_14 = DAT_6fb6a774 ^ (uint)&stack0xfffffffc;
  ExceptionList = &local_10;
  local_1ec = param_3;
  local_1f4[0] = *param_1;
  local_1f8 = *param_2;
  FUN_6f638010(local_14);
  local_15c = 0;
  local_160 = 0;
  local_164 = 0;
  local_8 = 0;
  iVar4 = FUN_6f65aea0(&local_1e0);
  if (iVar4 == 0) goto LAB_6f65a50c;
  iVar4 = FUN_6f324b90();
  FUN_6f20a720();
  pfVar5 = (float *)FUN_6f0528b0(&DAT_6fbb81d4);
  local_1e4 = ABS(*pfVar5);
  if (DAT_6fb59468 <= local_1e4) {
    pfVar5 = (float *)FUN_6f0528b0(&DAT_6fbb8244);
    local_1e4 = ABS(*pfVar5);
    if (DAT_6fb59468 <= local_1e4) {
      pfVar5 = (float *)FUN_6f0528b0(&DAT_6fbb8254);
      local_1e4 = ABS(*pfVar5);
      iVar6 = 3 - (uint)(local_1e4 < DAT_6fb59468);
    }
    else {
      iVar6 = 1;
    }
  }
  else {
    iVar6 = 0;
  }
  if (iVar4 != 0) {
    FUN_6f211780(local_1f4,&local_1f8,iVar6);
  }
  local_1e0 = local_1f4[0];
  local_1dc = local_1f8;
  fVar10 = (float10)FUN_6f76fab0(local_1f4[0],local_1f8,0);
  local_1d8 = (float)fVar10;
  local_1c8 = 1;
  local_1e8 = (int *)0x0;
  local_1d4 = *local_1ec;
  local_8 = CONCAT31(local_8._1_3_,2);
  local_1e4 = (float)FUN_6f667470();
  iVar4 = FUN_6f0219f0();
  FUN_6f038b20(*(undefined4 *)(iVar4 + 0x70));
  local_1c = 0xffffffff;
  iVar4 = FUN_6f1012b0(1);
  piVar1 = *(int **)(iVar4 + 0x54);
  piVar9 = (int *)0x0;
  if (piVar1 != (int *)0x0) {
    (**(code **)(*piVar1 + 0x1c))();
    iVar4 = FUN_6f02fbf0();
    if (iVar4 != 0) {
      piVar1[1] = piVar1[1] + 1;
      piVar9 = piVar1;
      local_1e8 = piVar1;
    }
  }
  if ((param_4 & 0x10000) != 0) {
    piVar9[0x17] = piVar9[0x17] | 0x40000000;
  }
  if ((param_4 & 0x20000) != 0) {
    piVar9[0x17] = piVar9[0x17] | 0x2000000;
  }
  (**(code **)(*piVar9 + 0x1ac))();
  local_1e4 = (float)FUN_6f1c3330(in_ECX);
  uVar3 = FUN_6f2412c0();
  local_1ec = (undefined4 *)(uint)uVar3;
  if ((uVar3 != 0) && (iVar4 = FUN_6f66ea60(1), iVar4 != 0)) {
    FUN_6f234710(piVar9,local_1ec,1,1);
    FUN_6f6781a0(local_1ec);
  }
  FUN_6f88e130();
  iVar4 = FUN_6f66e5f0();
  if (iVar4 != 0) {
    FUN_6f67ff30(0);
  }
  if ((*(byte *)(piVar9 + 0x92) & 0x40) != 0) {
    FUN_6f680380(0);
  }
  if ((param_4 & 1) == 0) {
    if ((param_4 & 2) == 0) {
      if ((param_4 & 4) == 0) goto LAB_6f65a48d;
      FUN_6f245300(in_EDX,0);
    }
    else {
      FUN_6f23ddd0(in_EDX,0);
    }
    piVar9[0x19] = piVar9[0x19] | 0x12;
  }
  else {
    FUN_6f24d520(in_EDX,0);
    piVar9[0x19] = piVar9[0x19] | 9;
  }
LAB_6f65a48d:
  if ((param_4 & 0x100) != 0) {
    uVar7 = FUN_6f662960();
    FUN_6f23dac0(uVar7);
    piVar9[0x19] = piVar9[0x19] | 0x300;
  }
  if ((param_4 & 0x400) != 0) {
    iVar4 = FUN_6f662900();
    iVar6 = FUN_6f039860();
    FUN_6f039900(iVar6 + iVar4);
    uVar2 = *(uint *)((int)local_1e4 + 0x248);
    uVar8 = FUN_6f039860();
    if (uVar2 < uVar8) {
      *(uint *)((int)local_1e4 + 0x248) = uVar8;
    }
    piVar9[0x19] = piVar9[0x19] | 0xc00;
  }
  piVar1 = piVar9 + 1;
  *piVar1 = *piVar1 + -1;
  local_8 = local_8 & 0xffffff00;
  if (*piVar1 == 0) {
    (**(code **)*piVar9)();
  }
LAB_6f65a50c:
  local_8 = 0xffffffff;
  FUN_6f050a40();
  ExceptionList = local_10;
  FUN_6f771125();
  return;
}

