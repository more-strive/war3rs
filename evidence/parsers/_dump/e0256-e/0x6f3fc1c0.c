
undefined4 FUN_6f3fc1c0(int param_1)

{
  int iVar1;
  undefined4 uVar2;
  int in_ECX;
  
  if (param_1 != 0) {
    iVar1 = FUN_6f6ace60();
    if (iVar1 == 0) {
      iVar1 = FUN_6f63bb40();
      if (iVar1 == 0) {
        iVar1 = FUN_6f66ec30();
        if (iVar1 == 0) {
          return 0;
        }
      }
    }
    iVar1 = FUN_6f04efb0();
    if ((**(int **)(iVar1 + 0x10) == 0) || ((*(uint *)(**(int **)(iVar1 + 0x10) + 4) & 0x400) == 0))
    {
      if (*(int *)(in_ECX + 0x30) == 0) {
        FUN_6f038ae0();
      }
      FUN_6f668890();
      uVar2 = FUN_6f248960(param_1,0,0,0);
      return uVar2;
    }
  }
  return 1;
}

