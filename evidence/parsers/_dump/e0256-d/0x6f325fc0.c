
undefined * FUN_6f325fc0(void)

{
  int iVar1;
  uint uVar2;
  uint in_EDX;
  
  iVar1 = FUN_6f327020();
  if ((iVar1 != 0) && (*(int *)(iVar1 + 0x1c0) != 0)) {
    uVar2 = *(int *)(iVar1 + 0x1c0) - 1;
    if (uVar2 < in_EDX) {
      in_EDX = uVar2;
    }
    return (undefined *)(*(int *)(iVar1 + 0x1c4) + in_EDX * 0xc);
  }
  return &DAT_6fbe6170;
}

