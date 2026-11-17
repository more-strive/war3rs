
void FUN_6f471b90(undefined4 param_1)

{
  uint uVar1;
  int *piVar2;
  int iVar3;
  int *piVar4;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f8f5140;
  local_10 = ExceptionList;
  uVar1 = DAT_6fb6a774 ^ (uint)&stack0xfffffffc;
  ExceptionList = &local_10;
  piVar2 = (int *)FUN_6f46f440(0x41556e50,0,0,1,1);
  local_8 = 0;
  piVar4 = (int *)0x0;
  if (piVar2 != (int *)0x0) {
    FUN_6f57b710(uVar1);
    (**(code **)(*piVar2 + 0x1c))();
    iVar3 = FUN_6f02fbf0();
    if (iVar3 != 0) {
      piVar2[1] = piVar2[1] + 1;
      piVar4 = piVar2;
    }
  }
  local_8 = 1;
  if (piVar4 != (int *)0x0) {
    (**(code **)(*piVar4 + 0x2fc))(param_1);
  }
  local_8 = 0xffffffff;
  if (piVar4 != (int *)0x0) {
    piVar2 = piVar4 + 1;
    *piVar2 = *piVar2 + -1;
    if (*piVar2 == 0) {
      (**(code **)*piVar4)();
    }
  }
  ExceptionList = local_10;
  return;
}

