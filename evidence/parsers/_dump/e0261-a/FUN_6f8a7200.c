
int FUN_6f8a7200(void)

{
  int iVar1;
  int in_ECX;
  
  iVar1 = FUN_6f1c3330(*(undefined4 *)(in_ECX + 0x68));
  if ((*(uint *)(iVar1 + 0x2d8) & *(uint *)(iVar1 + 0x2d4)) == 0xffffffff) {
    iVar1 = 0;
  }
  else {
    iVar1 = FUN_6f044150();
  }
  if ((((*(uint *)(iVar1 + 0x2d0) & 0x4000) != 0) &&
      ((*(uint *)(iVar1 + 0x168) & *(uint *)(iVar1 + 0x164)) != 0xffffffff)) &&
     (iVar1 = FUN_6f044150(), iVar1 != 0)) {
    return iVar1;
  }
  if ((*(uint *)(in_ECX + 0x10c) & *(uint *)(in_ECX + 0x108)) == 0xffffffff) {
    return 0;
  }
  iVar1 = FUN_6f044150();
  return iVar1;
}

