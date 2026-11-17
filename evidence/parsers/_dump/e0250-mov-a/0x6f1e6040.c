
undefined4 FUN_6f1e6040(void)

{
  int iVar1;
  int iVar2;
  undefined4 uVar3;
  undefined4 *puVar4;
  int iVar5;
  undefined1 local_c [4];
  undefined4 local_8;
  
  iVar1 = FUN_6f1d1550();
  if (iVar1 != 0) {
    iVar2 = FUN_6f037350();
    if (iVar2 != 0) {
      iVar5 = 0;
      if (*(int *)(iVar2 + 0xc) == 0x2b61676c) {
        iVar5 = iVar2;
      }
      if ((iVar5 != 0) && (*(int *)(iVar5 + 0x20) == 0)) {
        FUN_6f64d5f0();
        if ((*(byte *)(iVar1 + 0x33) - 0x41 < 0x1a) && ((*(uint *)(iVar1 + 0x5c) & 0x40000000) == 0)
           ) {
          uVar3 = FUN_6f667bc0(local_c);
          puVar4 = (undefined4 *)FUN_6f0529d0(uVar3);
          return *puVar4;
        }
        return local_8;
      }
    }
  }
  return DAT_6fbb81d4;
}

