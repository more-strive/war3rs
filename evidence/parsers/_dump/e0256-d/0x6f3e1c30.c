
undefined4 FUN_6f3e1c30(int param_1)

{
  int iVar1;
  int *piVar2;
  undefined4 uVar3;
  int iVar4;
  uint uVar5;
  uint uVar6;
  int *in_ECX;
  int iVar7;
  
  piVar2 = (int *)in_ECX[0xc];
  if (piVar2 == (int *)0x0) {
    piVar2 = (int *)FUN_6f038ae0();
  }
  uVar3 = (**(code **)(*piVar2 + 0xec))();
  FUN_6f668890();
  iVar4 = FUN_6f325fc0();
  iVar7 = 0;
  if (0 < *(int *)(iVar4 + 4)) {
    piVar2 = *(int **)(iVar4 + 8);
    do {
      iVar1 = *piVar2;
      if (param_1 == iVar1) {
        uVar5 = FUN_6f6ac3c0();
        uVar6 = FUN_6f6ad2e0();
        if (uVar6 <= uVar5) {
          return 0xdd;
        }
        iVar4 = FUN_6f248ab0(iVar1,2,1);
        if (iVar4 != 0) {
          return 0xdd;
        }
        iVar4 = (**(code **)(*in_ECX + 0x308))(iVar1);
        if (iVar4 == 0) {
          return 0xdd;
        }
        iVar4 = (**(code **)(*in_ECX + 0x304))(iVar1);
        if (iVar4 != 0) {
          uVar3 = (**(code **)(*in_ECX + 0x300))(uVar3,iVar1);
          return uVar3;
        }
        return 0xb7;
      }
      iVar7 = iVar7 + 1;
      piVar2 = piVar2 + 1;
    } while (iVar7 < *(int *)(iVar4 + 4));
  }
  return 0xdd;
}

