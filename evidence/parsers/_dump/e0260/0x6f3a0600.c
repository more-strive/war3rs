
undefined4 FUN_6f3a0600(int param_1)

{
  undefined4 uVar1;
  int iVar2;
  undefined4 extraout_var;
  
  if (*(int *)(param_1 + 8) == 0x1a00cb) {
    FUN_6f398520();
    iVar2 = FUN_6f350bb0(extraout_var);
    if (iVar2 != 0) {
      FUN_6f398520();
      FUN_6f356e50();
    }
    return 1;
  }
  if (*(int *)(param_1 + 8) != 0x40060064) {
    return 0;
  }
  uVar1 = FUN_6f3a1eb0(param_1);
  return uVar1;
}

