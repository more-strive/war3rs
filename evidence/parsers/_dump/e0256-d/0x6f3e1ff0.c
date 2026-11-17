
int FUN_6f3e1ff0(int param_1)

{
  int *piVar1;
  undefined4 uVar2;
  undefined4 uVar3;
  int iVar4;
  int iVar5;
  int iVar6;
  int iVar7;
  int *in_ECX;
  int iVar8;
  
  piVar1 = (int *)in_ECX[0xc];
  if (piVar1 == (int *)0x0) {
    piVar1 = (int *)FUN_6f038ae0();
  }
  uVar2 = (**(code **)(*piVar1 + 0xec))();
  uVar3 = FUN_6f668890();
  iVar4 = FUN_6f3267d0();
  iVar6 = *(int *)(iVar4 + 4);
  iVar5 = (**(code **)(*in_ECX + 0x324))();
  iVar8 = 0;
  if (0 < iVar6) {
    piVar1 = *(int **)(iVar4 + 8);
    do {
      iVar4 = *piVar1;
      if (param_1 == iVar4) {
        iVar6 = (**(code **)(*in_ECX + 0x308))(iVar4);
        if (iVar6 == 0) {
          return 0xdd;
        }
        iVar6 = (**(code **)(*in_ECX + 0x304))(iVar4);
        if (iVar6 == 0) {
          return 0xb7;
        }
        iVar6 = (**(code **)(*in_ECX + 0x300))(uVar2,iVar4);
        if (iVar6 != 0) {
          return iVar6;
        }
        iVar6 = FUN_6f662960();
        if (iVar6 != 0) {
          iVar8 = FUN_6f247d20();
          iVar7 = FUN_6f029ec0();
          if (iVar7 < iVar6 + iVar8) {
            return 7;
          }
        }
        if ((iVar5 == 0) && (iVar6 = (**(code **)(*in_ECX + 0x310))(uVar3,iVar4), iVar6 == 0)) {
          return 3;
        }
        return 0;
      }
      iVar8 = iVar8 + 1;
      piVar1 = piVar1 + 1;
    } while (iVar8 < iVar6);
  }
  return 0xdd;
}

