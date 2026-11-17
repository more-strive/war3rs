
undefined4 FUN_6f1e42d0(void)

{
  int iVar1;
  undefined4 uVar2;
  
  uVar2 = 0;
  iVar1 = FUN_6f1e5d90();
  if (iVar1 - 0x26U < 3) {
    iVar1 = FUN_6f1e5db0();
    if (iVar1 == 0) {
      return 0;
    }
    if ((*(uint *)(iVar1 + 0x28) & *(uint *)(iVar1 + 0x24)) == 0xffffffff) {
      return 0;
    }
    uVar2 = FUN_6f044150();
  }
  return uVar2;
}

