
int FUN_6f5ac320(int *param_1)

{
  int iVar1;
  int iVar2;
  int iVar3;
  int in_ECX;
  int *piVar4;
  int *piVar5;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f9185c0;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  if ((*(uint *)(in_ECX + 0xd0) & *(uint *)(in_ECX + 0xcc)) == 0xffffffff) {
    piVar4 = (int *)0x0;
  }
  else {
    piVar4 = (int *)FUN_6f044150(DAT_6fb6a774 ^ (uint)&stack0xfffffffc);
  }
  local_8 = 0;
  piVar5 = (int *)0x0;
  if (piVar4 != (int *)0x0) {
    FUN_6f667470();
    (**(code **)(*piVar4 + 0x1c))();
    iVar1 = FUN_6f02fbf0();
    if (iVar1 != 0) {
      piVar4[1] = piVar4[1] + 1;
      piVar5 = piVar4;
    }
  }
  local_8 = 1;
  if (piVar5 != (int *)0x0) {
    piVar4 = (int *)FUN_6f46f440(0x41676d62,1,0,1,1);
    if (piVar4 != (int *)0x0) {
      iVar1 = (**(code **)(*piVar4 + 0x2f4))(param_1);
      goto LAB_6f5ac462;
    }
  }
  iVar1 = *(int *)(in_ECX + 0x30);
  if (iVar1 == 0) {
    iVar1 = FUN_6f038ae0();
  }
  if ((*(uint *)(iVar1 + 0x5c) & 0x2000000) != 0) {
    iVar1 = 0x31;
    goto LAB_6f5ac462;
  }
  if (0 < *(int *)(in_ECX + 0x3c)) {
    iVar1 = 0xdd;
    goto LAB_6f5ac462;
  }
  iVar1 = FUN_6f5ac4c0(param_1);
  if (iVar1 != 0) goto LAB_6f5ac462;
  iVar1 = *(int *)(in_ECX + 0xac);
  iVar2 = (**(code **)(*param_1 + 0xec))();
  if ((iVar1 == 0xf) || (iVar2 == 0xf)) {
LAB_6f5ac460:
    iVar1 = 0;
  }
  else {
    iVar3 = FUN_6f1cce70(iVar1,iVar2);
    if (iVar3 != 0) {
      iVar1 = FUN_6f1cce70(iVar2,iVar1);
      if (iVar1 != 0) goto LAB_6f5ac460;
    }
    iVar1 = 0x2b;
  }
LAB_6f5ac462:
  local_8 = 0xffffffff;
  if (piVar5 != (int *)0x0) {
    piVar4 = piVar5 + 1;
    *piVar4 = *piVar4 + -1;
    if (*piVar4 == 0) {
      (**(code **)*piVar5)();
    }
  }
  ExceptionList = local_10;
  return iVar1;
}

