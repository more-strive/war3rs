
void FUN_6f414620(int param_1,int param_2)

{
  int iVar1;
  int in_ECX;
  int iVar2;
  
  if ((*(int *)(in_ECX + 0x180) == *(int *)(param_1 + 0xc)) &&
     (*(int *)(in_ECX + 0x184) == *(int *)(param_1 + 0x10))) {
    return;
  }
  iVar1 = FUN_6f037350();
  if (iVar1 != 0) {
    iVar2 = 0;
    if (*(int *)(iVar1 + 0xc) == 0x2b61676c) {
      iVar2 = iVar1;
    }
    if (iVar2 != 0) {
      *(undefined4 *)(in_ECX + 0x180) = *(undefined4 *)(iVar2 + 0x14);
      *(undefined4 *)(in_ECX + 0x184) = *(undefined4 *)(iVar2 + 0x18);
      goto LAB_6f414683;
    }
  }
  *(undefined4 *)(in_ECX + 0x184) = 0xffffffff;
  *(undefined4 *)(in_ECX + 0x180) = 0xffffffff;
LAB_6f414683:
  if (param_2 == 0) {
    *(uint *)(in_ECX + 0x20) = *(uint *)(in_ECX + 0x20) & 0xffffff7f;
    FUN_6f3e4860();
    return;
  }
  *(uint *)(in_ECX + 0x20) = *(uint *)(in_ECX + 0x20) | 0x80;
  FUN_6f3e4860();
  return;
}

