
void FUN_6f41cbd0(int param_1,int param_2)

{
  int *piVar1;
  int iVar2;
  undefined4 uVar3;
  undefined4 *puVar4;
  float *pfVar5;
  float *pfVar6;
  int *in_ECX;
  int *piVar7;
  bool bVar8;
  undefined4 *puVar9;
  undefined4 uVar10;
  undefined4 uVar11;
  undefined4 uVar12;
  undefined4 uVar13;
  uint local_18;
  float local_14;
  int *local_10;
  undefined4 local_c;
  int *local_8;
  
  piVar1 = (int *)in_ECX[0xc];
  if (piVar1 == (int *)0x0) {
    piVar1 = (int *)FUN_6f038ae0();
  }
  if (((in_ECX[8] & 0x200000U) != 0) && ((in_ECX[8] & 0x80000U) == 0)) {
    FUN_6f4196d0(0);
    return;
  }
  if ((in_ECX[0x4f] & in_ECX[0x4e]) == 0xffffffff) {
    local_10 = (int *)0x0;
  }
  else {
    local_10 = (int *)FUN_6f044150();
  }
  piVar7 = local_10;
  if ((in_ECX[0x52] & in_ECX[0x51]) == 0xffffffff) {
    local_8 = (int *)0x0;
  }
  else {
    local_8 = (int *)FUN_6f044150();
  }
  local_14 = (float)FUN_6f3dbd90(piVar7);
  if ((local_8 == (int *)0x0) ||
     ((iVar2 = (**(code **)(*in_ECX + 0x3f4))(local_8), iVar2 != 0 && (iVar2 != 0xaf)))) {
    bVar8 = false;
  }
  else {
    iVar2 = FUN_6f654a10(local_8,in_ECX[0x13]);
    bVar8 = iVar2 == 0;
  }
  if ((local_14 == 0.0) && (!bVar8)) {
    FUN_6f4196d0(0);
    if ((*(byte *)(piVar1 + 0x17) & 4) == 0) {
      return;
    }
    FUN_6f662bc0(1);
    return;
  }
  (**(code **)(*in_ECX + 0x408))(&local_c,piVar7,0);
  if (piVar7 != (int *)0x0) {
    uVar13 = 1;
    uVar3 = (**(code **)(*piVar7 + 0xb8))(1);
    iVar2 = FUN_6f03e3a0(&local_c,uVar3,uVar13);
    if ((iVar2 != 0) || (iVar2 = FUN_6f66eb20(piVar7), iVar2 != 0)) goto LAB_6f41cd0e;
    FUN_6f4196d0(0);
LAB_6f41cd64:
    iVar2 = (**(code **)(*in_ECX + 0x3ec))(piVar7);
joined_r0x6f41cd71:
    if (iVar2 != 0) {
      return;
    }
    uVar10 = 0;
    uVar12 = 1;
    uVar11 = 1;
    puVar9 = &DAT_6fbb81d4;
    puVar4 = &DAT_6fbb81d4;
    uVar13 = 0;
    uVar3 = uVar10;
    (**(code **)(*piVar1 + 0xec))(0,piVar7,&DAT_6fbb81d4,&DAT_6fbb81d4,0,0,1,1);
    (**(code **)(*in_ECX + 0x348))();
    uVar3 = FUN_6f67e640(uVar13,piVar7,puVar4,puVar9,uVar10,uVar3);
    FUN_6f674540(uVar3,uVar11,uVar12);
    return;
  }
LAB_6f41cd0e:
  puVar4 = (undefined4 *)(**(code **)(*in_ECX + 0x408))(&local_18,local_8,0);
  local_c = *puVar4;
  if (local_8 != (int *)0x0) {
    uVar13 = 1;
    uVar3 = (**(code **)(*local_8 + 0xb8))(1);
    iVar2 = FUN_6f03e3a0(&local_c,uVar3,uVar13);
    if ((iVar2 == 0) && (iVar2 = FUN_6f66eb20(local_8), iVar2 == 0)) {
      FUN_6f4196d0(0);
      piVar7 = local_8;
      goto LAB_6f41cd64;
    }
  }
  local_14 = DAT_6fbb81d4;
  local_8 = (int *)in_ECX[0x55];
  pfVar5 = (float *)FUN_6f0528b0(&local_14);
  local_14 = ABS(*pfVar5);
  local_18 = (uint)(DAT_6fb59398 <= local_14);
  if (((in_ECX[8] & 0x800000U) != 0) || (local_8 = (int *)0x0, local_18 != 0)) {
    local_8 = (int *)0x1;
  }
  if (piVar7 == (int *)0x0) goto LAB_6f41cef2;
  local_14 = (float)FUN_6f46f440(0x41426e50,0,0,1,1);
  if ((local_14 != 0.0) && (iVar2 = FUN_6f3fc020(), iVar2 == 0)) {
    FUN_6f4196d0(0);
    iVar2 = (**(code **)(*in_ECX + 0x3ec))(piVar7);
    if (iVar2 != 0) {
      return;
    }
    iVar2 = *in_ECX;
    uVar3 = (**(code **)(iVar2 + 0x348))();
    iVar2 = (**(code **)(iVar2 + 0x26c))(uVar3);
    piVar7 = local_10;
    goto joined_r0x6f41cd71;
  }
  if (local_18 == 0) {
LAB_6f41ceae:
    if (local_14 != 0.0) goto LAB_6f41cef2;
  }
  else if (local_14 != 0.0) {
    if ((*(uint *)((int)local_14 + 0x20) & 0x100) != 0) goto LAB_6f41cee0;
    goto LAB_6f41ceae;
  }
  if (local_8 != (int *)0x0) {
    pfVar5 = (float *)(**(code **)(*piVar7 + 0x130))(&local_18);
    pfVar6 = (float *)(**(code **)(*local_10 + 300))(&local_14);
    if (*pfVar6 <= *pfVar5 && *pfVar5 != *pfVar6) {
LAB_6f41cee0:
      FUN_6f4196d0(0);
      return;
    }
  }
LAB_6f41cef2:
  uVar3 = (**(code **)(*in_ECX + 0x348))();
  FUN_6f673ae0(uVar3);
  if (local_8 == (int *)0x0) {
    FUN_6f668890();
    if (param_1 != 0) {
      FUN_6f23db10(0xffffffff,0,0,0);
    }
    if (param_2 != 0) {
      FUN_6f23db50(0xffffffff,0,0,0);
    }
  }
  return;
}

