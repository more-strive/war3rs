
undefined4 FUN_6f39fc60(int param_1)

{
  undefined4 uVar1;
  
  if (*(int *)(param_1 + 8) == 0) {
    FUN_6f398520();
    FUN_6f356e50();
    return 1;
  }
  if (*(int *)(param_1 + 8) != 0x40060064) {
    return 0;
  }
  uVar1 = FUN_6f3a1c60();
  return uVar1;
}

