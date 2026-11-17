
undefined4 FUN_6f39f970(int param_1)

{
  undefined4 uVar1;
  
  if (*(uint *)(param_1 + 8) < 2) {
    FUN_6f398520();
    FUN_6f356e50();
    return 1;
  }
  if (*(uint *)(param_1 + 8) == 0x40060064) {
    uVar1 = FUN_6f3a1c10();
    return uVar1;
  }
  return 0;
}

