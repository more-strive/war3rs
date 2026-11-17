
void FUN_6f41b640(int param_1)

{
  int *piVar1;
  int iVar2;
  int *in_ECX;
  int *piVar3;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  puStack_c = &LAB_6f8e9210;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  piVar1 = *(int **)(param_1 + 0xc);
  local_8 = 0;
  piVar3 = (int *)0x0;
  if (piVar1 != (int *)0x0) {
    FUN_6f6673f0(DAT_6fb6a774 ^ (uint)&stack0xfffffffc);
    (**(code **)(*piVar1 + 0x1c))();
    iVar2 = FUN_6f02fbf0();
    if (iVar2 != 0) {
      piVar1[1] = piVar1[1] + 1;
      piVar3 = piVar1;
    }
  }
  local_8 = 1;
  if ((piVar3 == (int *)0x0) || (piVar3[0xd] != 0xd0032)) {
    FUN_6f3e7dd0();
    in_ECX[8] = in_ECX[8] & 0xfffffffb;
    (**(code **)(*in_ECX + 0x318))();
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

