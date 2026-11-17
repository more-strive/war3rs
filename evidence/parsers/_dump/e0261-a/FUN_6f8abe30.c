
void FUN_6f8abe30(int param_1)

{
  int iVar1;
  int in_ECX;
  int iVar2;
  
  if (param_1 != 0) {
    if ((*(uint *)(in_ECX + 0x118) & *(uint *)(in_ECX + 0x114)) == 0xffffffff) {
      iVar1 = 0;
    }
    else {
      iVar1 = FUN_6f044150();
    }
    if (param_1 != iVar1) {
      FUN_6f206680(param_1);
      FUN_6f206680(iVar1);
    }
    return;
  }
  if ((*(uint *)(in_ECX + 0x124) & *(uint *)(in_ECX + 0x120)) != 0xffffffff) {
    iVar1 = FUN_6f044150();
    if (iVar1 != 0) {
      iVar1 = FUN_6f037350();
      if (iVar1 != 0) {
        iVar2 = 0;
        if (*(int *)(iVar1 + 0xc) == 0x2b61676c) {
          iVar2 = iVar1;
        }
        if (iVar2 != 0) {
          *(undefined4 *)(in_ECX + 0x114) = *(undefined4 *)(iVar2 + 0x14);
          *(undefined4 *)(in_ECX + 0x118) = *(undefined4 *)(iVar2 + 0x18);
          goto LAB_6f8abeaa;
        }
      }
    }
  }
  *(undefined4 *)(in_ECX + 0x118) = 0xffffffff;
  *(undefined4 *)(in_ECX + 0x114) = 0xffffffff;
LAB_6f8abeaa:
  *(undefined4 *)(in_ECX + 0x124) = 0xffffffff;
  *(undefined4 *)(in_ECX + 0x120) = 0xffffffff;
  return;
}

