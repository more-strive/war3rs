
int * FUN_6f3fa8a0(void)

{
  int iVar1;
  int in_ECX;
  int *piVar2;
  int *piVar3;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f8e86d8;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  if ((*(uint *)(in_ECX + 0x38) & *(uint *)(in_ECX + 0x34)) == 0xffffffff) {
    piVar2 = (int *)0x0;
  }
  else {
    piVar2 = (int *)FUN_6f044150(DAT_6fb6a774 ^ (uint)&stack0xfffffffc);
  }
  local_8 = 0;
  piVar3 = (int *)0x0;
  if (piVar2 != (int *)0x0) {
    FUN_6f667470();
    (**(code **)(*piVar2 + 0x1c))();
    iVar1 = FUN_6f02fbf0();
    if (iVar1 != 0) {
      piVar2[1] = piVar2[1] + 1;
      piVar3 = piVar2;
    }
  }
  local_8 = 0xffffffff;
  if (piVar3 != (int *)0x0) {
    piVar2 = piVar3 + 1;
    *piVar2 = *piVar2 + -1;
    if (*piVar2 == 0) {
      (**(code **)*piVar3)();
    }
  }
  ExceptionList = local_10;
  return piVar3;
}

