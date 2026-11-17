
undefined4 FUN_6f8a9fa0(void)

{
  int iVar1;
  undefined4 uVar2;
  int in_ECX;
  
  iVar1 = FUN_6f1c3330(*(undefined4 *)(in_ECX + 0x68));
  if ((*(uint *)(iVar1 + 0x2d8) & *(uint *)(iVar1 + 0x2d4)) != 0xffffffff) {
    iVar1 = FUN_6f044150();
    if (iVar1 != 0) {
      uVar2 = FUN_6f89e780();
      return uVar2;
    }
  }
  return 0;
}

