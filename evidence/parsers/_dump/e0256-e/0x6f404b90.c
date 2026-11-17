
undefined4 FUN_6f404b90(int param_1)

{
  undefined4 uVar1;
  int iVar2;
  int *piVar3;
  int iVar4;
  int in_ECX;
  int iVar5;
  
  iVar2 = *(int *)(in_ECX + 0x30);
  if (iVar2 == 0) {
    iVar2 = FUN_6f038ae0();
  }
  uVar1 = *(undefined4 *)(iVar2 + 0x30);
  iVar5 = 0;
  iVar2 = FUN_6f6ace60();
  if (iVar2 != 0) {
    iVar5 = FUN_6f325fc0();
  }
  iVar2 = FUN_6f66ec30();
  if (iVar2 != 0) {
    iVar5 = FUN_6f3267d0();
  }
  if (iVar5 != 0) {
    iVar2 = 0;
    if (0 < *(int *)(iVar5 + 4)) {
      piVar3 = *(int **)(iVar5 + 8);
      do {
        if (param_1 == *piVar3) {
          return 1;
        }
        iVar2 = iVar2 + 1;
        piVar3 = piVar3 + 1;
      } while (iVar2 < *(int *)(iVar5 + 4));
    }
    iVar2 = thunk_FUN_6f31f800();
    if ((iVar2 != 0) && (iVar2 = FUN_6f3dd040(param_1,uVar1), iVar2 != 0)) {
      if (*(int *)(in_ECX + 0x30) == 0) {
        FUN_6f038ae0();
      }
      iVar2 = FUN_6f668890();
      iVar5 = 0;
      iVar2 = *(int *)(iVar2 + 0x2b0);
      if (0 < iVar2) {
        do {
          iVar4 = FUN_6f247c30(iVar5);
          if ((iVar4 != 0) && (*(int *)(iVar4 + 0x30) == param_1)) {
            return 1;
          }
          iVar5 = iVar5 + 1;
        } while (iVar5 < iVar2);
      }
    }
  }
  return 0;
}

