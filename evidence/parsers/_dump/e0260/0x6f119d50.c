
undefined4 FUN_6f119d50(undefined4 param_1)

{
  int iVar1;
  int in_ECX;
  
  iVar1 = FUN_6f117e50(param_1);
  if (iVar1 == -1) {
    return 0;
  }
  *(undefined4 *)(in_ECX + 0x20 + iVar1 * 0xc) = 0xffffffff;
  *(undefined4 *)(in_ECX + 0x1c + iVar1 * 0xc) = 0xffffffff;
  *(undefined4 *)(in_ECX + 0xac + iVar1 * 4) = 0xffffffff;
  return 1;
}

