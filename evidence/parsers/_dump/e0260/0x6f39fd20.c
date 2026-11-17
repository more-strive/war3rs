
undefined4 FUN_6f39fd20(int param_1)

{
  int iVar1;
  undefined4 uVar2;
  
  iVar1 = *(int *)(param_1 + 8);
  if (iVar1 == 0x1a0068) {
    uVar2 = FUN_6f3a6a70();
    return uVar2;
  }
  if (iVar1 != 0x400500c9) {
    if (iVar1 != 0x40060064) {
      return 0;
    }
    uVar2 = FUN_6f3a1cb0();
    return uVar2;
  }
  uVar2 = FUN_6f3a4fe0();
  return uVar2;
}

