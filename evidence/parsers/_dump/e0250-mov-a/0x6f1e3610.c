
undefined4 FUN_6f1e3610(void)

{
  int iVar1;
  undefined4 *puVar2;
  undefined1 local_8 [4];
  
  iVar1 = FUN_6f1e5d90();
  if (iVar1 == 0x27) {
    iVar1 = FUN_6f1e42d0();
    if (iVar1 == 0) {
      return DAT_6fbb81d4;
    }
    iVar1 = FUN_6f248370();
  }
  else {
    if (iVar1 != 0x4c) {
      return DAT_6fbb81d4;
    }
    iVar1 = FUN_6f1e34f0();
  }
  if (iVar1 == 0) {
    return DAT_6fbb81d4;
  }
  puVar2 = (undefined4 *)FUN_6f668600(local_8);
  return *puVar2;
}

