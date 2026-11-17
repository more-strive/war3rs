
void FUN_6f673b30(void)

{
  int *piVar1;
  int iVar2;
  int in_ECX;
  int iVar3;
  
  if ((*(uint *)(in_ECX + 0x178) & *(uint *)(in_ECX + 0x174)) == 0xffffffff) {
LAB_6f673c12:
    FUN_6f18cb00();
    return;
  }
  piVar1 = (int *)FUN_6f044150();
  if (piVar1 == (int *)0x0) goto LAB_6f673c12;
  if ((piVar1[10] & piVar1[9]) != 0xffffffff) {
    iVar2 = FUN_6f044150();
    if (iVar2 != 0) {
      iVar2 = FUN_6f037350();
      if (iVar2 != 0) {
        iVar3 = 0;
        if (*(int *)(iVar2 + 0xc) == 0x2b61676c) {
          iVar3 = iVar2;
        }
        if (iVar3 != 0) {
          *(undefined4 *)(in_ECX + 0x174) = *(undefined4 *)(iVar3 + 0x14);
          *(undefined4 *)(in_ECX + 0x178) = *(undefined4 *)(iVar3 + 0x18);
          goto LAB_6f673bb1;
        }
      }
    }
  }
  *(undefined4 *)(in_ECX + 0x178) = 0xffffffff;
  *(undefined4 *)(in_ECX + 0x174) = 0xffffffff;
LAB_6f673bb1:
  iVar2 = piVar1[0xc];
  if ((((((iVar2 == 0xd016b) || (iVar2 == 0xd016c)) || (iVar2 == 0xd016d)) ||
       ((iVar2 == 0xd016e || (iVar2 == 0xd016f)))) ||
      ((iVar2 == 0xd0171 || ((iVar2 == 0xd0170 || (iVar2 == 0xd0172)))))) ||
     ((iVar2 == 0xd0174 || (iVar2 == 0xd0173)))) {
    FUN_6f656a50();
  }
  (**(code **)(*piVar1 + 0x5c))();
  FUN_6f660a00();
  return;
}

