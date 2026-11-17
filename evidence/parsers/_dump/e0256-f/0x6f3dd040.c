
undefined4 FUN_6f3dd040(undefined4 param_1,int param_2)

{
  uint uVar1;
  int iVar2;
  int *piVar3;
  uint uVar4;
  
  iVar2 = FUN_6f326000();
  uVar1 = *(uint *)(iVar2 + 4);
  if (uVar1 == 0) {
    return 1;
  }
  uVar4 = 0;
  if (uVar1 != 0) {
    piVar3 = *(int **)(iVar2 + 8);
    do {
      if (*piVar3 == param_2) {
        return 1;
      }
      uVar4 = uVar4 + 1;
      piVar3 = piVar3 + 1;
    } while (uVar4 < uVar1);
  }
  return 0;
}

