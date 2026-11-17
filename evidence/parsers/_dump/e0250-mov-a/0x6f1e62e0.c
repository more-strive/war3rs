
undefined4 FUN_6f1e62e0(void)

{
  int iVar1;
  undefined4 *puVar2;
  int iVar3;
  undefined1 local_8 [4];
  
  iVar1 = FUN_6f1d1550();
  if (iVar1 != 0) {
    iVar1 = FUN_6f037350();
    if (iVar1 != 0) {
      iVar3 = 0;
      if (*(int *)(iVar1 + 0xc) == 0x2b61676c) {
        iVar3 = iVar1;
      }
      if ((iVar3 != 0) && (*(int *)(iVar3 + 0x20) == 0)) {
        puVar2 = (undefined4 *)FUN_6f667be0(local_8);
        return *puVar2;
      }
    }
  }
  return DAT_6fbb81d4;
}

