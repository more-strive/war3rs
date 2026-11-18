
void FUN_6f52d670(void)

{
  int *piVar1;
  int iVar2;
  int *piVar3;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f909650;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  piVar1 = (int *)FUN_6f6b4aa0(DAT_6fb6a774 ^ (uint)&stack0xfffffffc);
  local_8 = 0;
  piVar3 = (int *)0x0;
  if (piVar1 != (int *)0x0) {
    FUN_6f667470();
    (**(code **)(*piVar1 + 0x1c))();
    iVar2 = FUN_6f02fbf0();
    if (iVar2 != 0) {
      piVar1[1] = piVar1[1] + 1;
      piVar3 = piVar1;
    }
  }
  local_8 = 1;
  FUN_6f6b2480();
  if (piVar3 != (int *)0x0) {
    FUN_6f52ef50(piVar3);
  }
  local_8 = 0xffffffff;
  if (piVar3 != (int *)0x0) {
    piVar1 = piVar3 + 1;
    *piVar1 = *piVar1 + -1;
    if (*piVar1 == 0) {
      (**(code **)*piVar3)();
    }
  }
  ExceptionList = local_10;
  return;
}

