
undefined4 FUN_6f1e3660(void)

{
  int iVar1;
  undefined4 uVar2;
  int iVar3;
  int *piVar4;
  int *piVar5;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f8c0890;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  iVar1 = FUN_6f1e5d90(DAT_6fb6a774 ^ (uint)&stack0xfffffffc);
  if (iVar1 == 0x28) {
    iVar1 = FUN_6f1e42d0();
    if (iVar1 != 0) {
      iVar1 = FUN_6f248370();
      goto LAB_6f1e36bb;
    }
    piVar4 = (int *)0x0;
  }
  else if (iVar1 == 0x4d) {
    iVar1 = FUN_6f1e34f0();
LAB_6f1e36bb:
    if (iVar1 == 0) {
      piVar4 = (int *)0x0;
    }
    else {
      piVar4 = (int *)FUN_6f669100();
    }
  }
  else {
    piVar4 = (int *)0x0;
  }
  local_8 = 0;
  piVar5 = (int *)0x0;
  if (piVar4 != (int *)0x0) {
    FUN_6f634dd0();
    (**(code **)(*piVar4 + 0x1c))();
    iVar1 = FUN_6f02fbf0();
    if (iVar1 != 0) {
      piVar4[1] = piVar4[1] + 1;
      piVar5 = piVar4;
    }
  }
  local_8 = 1;
  if (piVar5 != (int *)0x0) {
    iVar1 = FUN_6f037350();
    if (iVar1 != 0) {
      iVar3 = 0;
      if (*(int *)(iVar1 + 0xc) == 0x2b61676c) {
        iVar3 = iVar1;
      }
      if ((iVar3 != 0) && (*(int *)(iVar3 + 0x20) == 0)) {
        FUN_6f1c3200();
        uVar2 = FUN_6f2651d0(piVar5,0);
        goto LAB_6f1e374d;
      }
    }
  }
  uVar2 = 0;
LAB_6f1e374d:
  local_8 = 0xffffffff;
  if (piVar5 != (int *)0x0) {
    piVar4 = piVar5 + 1;
    *piVar4 = *piVar4 + -1;
    if (*piVar4 == 0) {
      (**(code **)*piVar5)();
    }
  }
  ExceptionList = local_10;
  return uVar2;
}

