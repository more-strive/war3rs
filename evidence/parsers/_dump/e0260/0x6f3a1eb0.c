
undefined4 FUN_6f3a1eb0(int param_1)

{
  int iVar1;
  
  iVar1 = *(int *)(param_1 + 0x10);
  if ((0x1ff < iVar1) && ((iVar1 < 0x202 || (iVar1 == 0x308)))) {
    FUN_6f33b500();
    FUN_6f398520();
    FUN_6f356e50();
    return 1;
  }
  return 0;
}

